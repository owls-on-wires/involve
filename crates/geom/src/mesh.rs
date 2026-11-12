//! Exact point-to-mesh and segment-to-mesh queries in float64:
//! the Python engine's `involve/proximity.py`'s `MeshQuery` (closest point, signed
//! distance by angle-weighted pseudo-normals, ray-parity containment,
//! Moller-Trumbore segment crossings), `design.segment_hits_chunked` and
//! `tendon.RouteMonitor._inside`, the queries the tendon mode's start
//! checks and route monitor use.
//!
//! The mesh is in whatever frame its vertices are given in (the tendon mode
//! queries each body's mesh in the body's own frame).  Its faces are wound
//! outward: a mesh whose signed volume is negative is turned inside out
//! first (each face reversed), as `MeshQuery` does, and every sign is read
//! against that winding.  A signed distance is positive outside.
//!
//! **Equal to `MeshQuery`, answer for answer.**  Python finds a point's
//! candidate faces with a k-d tree of the small faces' centres (every face
//! whose centre is within `reach + r_small`, `r_small` the largest small
//! face's bounding radius) and the big faces' boxes (every face whose box,
//! grown by `reach`, holds the point); the answer is the nearest
//! candidate, a tie to the lowest face index.  A point with no face within
//! reach can still have candidates, and then its answer is the nearest of
//! them, not the nearest face of the mesh: that is part of what `MeshQuery`
//! returns (a caller compares the distance with its reach), so the port
//! keeps the very same candidate rule and finds the nearest candidate by a
//! bounding-volume hierarchy over the faces' boxes, pruning only what
//! cannot be a candidate or cannot be nearer.  The closest point on a
//! triangle and the crossings are computed in NumPy's own order of
//! operations ([`crate::num`]), so ties between faces sharing an edge fall
//! the same way.  A segment's crossings do not depend on the candidates
//! (every face a segment crosses is one of Python's candidates for it), so
//! the hierarchy finds them by the segment's slab test.

use std::collections::HashMap;

use crate::num::{
    V3, add, cross, div, dot_ein, norm, np_maximum, np_round15, pairwise_sum, py_max, scale, sub,
};

/// Faces a leaf of the hierarchy holds at most.
const LEAF: usize = 4;

/// The relative margin the hierarchy's pruning keeps: a node is skipped
/// only when its box is farther than the reach (or the best distance so far)
/// by more than this, so a face its rounding puts exactly at the boundary is
/// still examined.  Generous against the ~1e-16 the box distance carries.
const PRUNE_REL: f64 = 1e-9;

/// m: the absolute margin a segment's slab test grows each box by (1e7 ulps
/// at 0.1 m); it only adds faces to test, never takes one away.
const SLAB_PAD: f64 = 1e-9;

#[derive(Clone, Debug)]
struct Node {
    lo: V3,
    hi: V3,
    /// Leaf: the first index into `order`; inner: the left child.
    a: u32,
    /// Leaf: the number of faces; inner: 0.
    n: u32,
    /// Inner: the right child.
    b: u32,
}

/// A watertight triangle mesh ready for exact queries (`proximity.MeshQuery`).
#[derive(Clone, Debug)]
pub struct MeshQuery {
    /// The vertices, as given.
    pub vertices: Vec<V3>,
    /// The faces, wound outward (reversed if the mesh came inside out).
    pub faces: Vec<[u32; 3]>,
    /// Whether the faces were reversed.
    pub flipped: bool,
    /// Each face's seven feature normals: its vertices a b c, its edges ab
    /// ac bc (angle-weighted pseudo-normals), then the face's own normal.
    pub pn: Vec<[V3; 7]>,
    /// Each face's corners.
    pub tri: Vec<[V3; 3]>,
    /// Each face's box.
    pub lo: Vec<V3>,
    /// Each face's box.
    pub hi: Vec<V3>,
    /// Each face's box centre.
    pub centre: Vec<V3>,
    /// Each face's box's bounding radius (half its diagonal).
    pub rad: Vec<f64>,
    /// Faces whose radius is at most 4 x the median (found by their centres).
    pub small: Vec<u32>,
    /// The others (found by their boxes).
    pub big: Vec<u32>,
    is_small: Vec<bool>,
    /// The largest small face's radius.
    pub r_small: f64,
    /// The vertices' box (lo, hi).
    pub bbox: (V3, V3),
    nodes: Vec<Node>,
    order: Vec<u32>,
}

/// One point's answer (`MeshQuery.query`'s row): the signed distance
/// (positive outside; +inf with no candidate), the closest point, the
/// outward unit direction there and the face (-1 with no candidate).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nearest {
    /// Signed distance (m).
    pub sd: f64,
    /// The closest point.
    pub cp: V3,
    /// Outward unit direction: from the closest point toward a point
    /// outside, away from one inside, the feature's pseudo-normal for one on
    /// the surface.
    pub u: V3,
    /// The face, or -1.
    pub face: i64,
}

/// A segment's crossing of a face: (segment index, face, t along it in
/// [0, 1]).
pub type Hit = (usize, u32, f64);

fn np_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a <= b {
        a
    } else {
        b
    }
}

/// `pseudo_normals(V, F)`: each face's seven unit feature normals, summed
/// in Python's order (`np.add.at` over the faces, vertex slots a b c in
/// turn; edges ab of every face, then ac, then bc).
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
)]
#[expect(
    clippy::cast_possible_truncation,
    reason = "a mesh's face, vertex and node indices fit u32 below V.4's size cap (4 G faces is 200 GB of STL)"
)]
fn pseudo_normals(v: &[V3], f: &[[u32; 3]]) -> Vec<[V3; 7]> {
    let fnorm: Vec<V3> = f
        .iter()
        .map(|t| {
            let (a, b, c) = (v[t[0] as usize], v[t[1] as usize], v[t[2] as usize]);
            let n = cross(sub(b, a), sub(c, a));
            div(n, np_maximum(norm(n), 1e-300))
        })
        .collect();
    let angle = |p: V3, q: V3, r: V3| {
        let (u, w) = (sub(q, p), sub(r, p));
        let c = dot_ein(u, w) / np_maximum(norm(u) * norm(w), 1e-300);
        // np.clip keeps a NaN
        let c = if c.is_nan() { c } else { c.clamp(-1.0, 1.0) };
        c.acos()
    };
    let ang: Vec<[f64; 3]> = f
        .iter()
        .map(|t| {
            let (a, b, c) = (v[t[0] as usize], v[t[1] as usize], v[t[2] as usize]);
            [angle(a, b, c), angle(b, c, a), angle(c, a, b)]
        })
        .collect();
    let mut vn = vec![[0.0; 3]; v.len()];
    for k in 0..3 {
        for (i, t) in f.iter().enumerate() {
            let s = &mut vn[t[k] as usize];
            *s = add(*s, scale(ang[i][k], fnorm[i]));
        }
    }
    // edges: ab, ac, bc of every face, numbered by their sorted vertex pair
    let pairs = [(0usize, 1usize), (0, 2), (1, 2)];
    let mut id: HashMap<(u32, u32), u32> = HashMap::with_capacity(f.len() * 2);
    let mut eid = vec![[0u32; 3]; f.len()];
    for (e, &(p, q)) in pairs.iter().enumerate() {
        for (i, t) in f.iter().enumerate() {
            let key = if t[p] <= t[q] {
                (t[p], t[q])
            } else {
                (t[q], t[p])
            };
            let n = id.len() as u32;
            eid[i][e] = *id.entry(key).or_insert(n);
        }
    }
    let mut en = vec![[0.0; 3]; id.len()];
    for e in 0..3 {
        for (i, ids) in eid.iter().enumerate() {
            let s = &mut en[ids[e] as usize];
            *s = add(*s, fnorm[i]);
        }
    }
    f.iter()
        .enumerate()
        .map(|(i, t)| {
            let raw = [
                vn[t[0] as usize],
                vn[t[1] as usize],
                vn[t[2] as usize],
                en[eid[i][0] as usize],
                en[eid[i][1] as usize],
                en[eid[i][2] as usize],
                fnorm[i],
            ];
            raw.map(|n| div(n, np_maximum(norm(n), 1e-300)))
        })
        .collect()
}

/// `closest_on_triangles` for one point and triangle (Ericson, Real-Time
/// Collision Detection 5.1.5, the regions tested in Python's order): the
/// closest point and its feature, 0 1 2 the vertices a b c, 3 4 5 the edges
/// ab ac bc, 6 the face.
#[must_use]
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
)]
pub fn closest_on_triangle(p: V3, a: V3, b: V3, c: V3) -> (V3, usize) {
    let (ab, ac, ap) = (sub(b, a), sub(c, a), sub(p, a));
    let d1 = dot_ein(ab, ap);
    let d2 = dot_ein(ac, ap);
    let bp = sub(p, b);
    let d3 = dot_ein(ab, bp);
    let d4 = dot_ein(ac, bp);
    let cp = sub(p, c);
    let d5 = dot_ein(ab, cp);
    let d6 = dot_ein(ac, cp);
    let va = d3 * d6 - d5 * d4;
    let vb = d5 * d2 - d1 * d6;
    let vc = d1 * d4 - d3 * d2;
    if d1 <= 0.0 && d2 <= 0.0 {
        return (a, 0);
    }
    if d3 >= 0.0 && d4 <= d3 {
        return (b, 1);
    }
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let t = d1 / (d1 - d3);
        return (add(a, scale(t, ab)), 3);
    }
    if d6 >= 0.0 && d5 <= d6 {
        return (c, 2);
    }
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let t = d2 / (d2 - d6);
        return (add(a, scale(t, ac)), 4);
    }
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        let t = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return (add(b, scale(t, sub(c, b))), 5);
    }
    let den = 1.0 / (va + vb + vc);
    let (v, w) = (vb * den, vc * den);
    (add(add(a, scale(v, ab)), scale(w, ac)), 6)
}

/// Moller-Trumbore as `MeshQuery.segment_hits` computes it: the segment
/// from o along `dirn` against triangle t, `Some(t)` when it crosses (t in
/// [0, 1]; a crossing exactly on an edge may count for both faces sharing
/// it).
#[inline]
#[must_use]
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
)]
pub fn segment_triangle(o: V3, dirn: V3, t: &[V3; 3], eps: f64) -> Option<f64> {
    let e1 = sub(t[1], t[0]);
    let e2 = sub(t[2], t[0]);
    let h = cross(dirn, e2);
    let a = dot_ein(e1, h);
    let ok = a.abs() > eps * norm(e1) * norm(e2) * np_maximum(norm(dirn), 1e-300);
    let f = if ok { 1.0 / a } else { 0.0 };
    let s = sub(o, t[0]);
    let uu = f * dot_ein(s, h);
    let q = cross(s, e1);
    let vv = f * dot_ein(dirn, q);
    let tt = f * dot_ein(e2, q);
    if ok && uu >= 0.0 && vv >= 0.0 && uu + vv <= 1.0 && (0.0..=1.0).contains(&tt) {
        Some(tt)
    } else {
        None
    }
}

/// `segment_hits`'s `eps`.
pub const HIT_EPS: f64 = 1e-12;

/// `contains`' ray: +x, skewed a little so it does not run along the
/// mesh's own rows of edges (normalised where used).
pub const RAY_DIR: V3 = [1.0, 1.234567e-3, 2.345678e-3];

impl MeshQuery {
    /// `MeshQuery(vertices, faces)`: the outward winding, the pseudo-normals,
    /// the faces' boxes and radii, the small / big split at 4 x the median
    /// radius, and the hierarchy.
    #[must_use]
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a mesh's face, vertex and node indices fit u32 below V.4's size cap (4 G faces is 200 GB of STL)"
    )]
    pub fn new(vertices: Vec<V3>, faces: Vec<[u32; 3]>) -> MeshQuery {
        let v = vertices;
        let vol: Vec<f64> = faces
            .iter()
            .map(|t| {
                let (a, b, c) = (v[t[0] as usize], v[t[1] as usize], v[t[2] as usize]);
                dot_ein(a, cross(b, c))
            })
            .collect();
        let flipped = pairwise_sum(&vol) < 0.0;
        let f: Vec<[u32; 3]> = if flipped {
            faces.iter().map(|t| [t[2], t[1], t[0]]).collect()
        } else {
            faces
        };
        let pn = pseudo_normals(&v, &f);
        let tri: Vec<[V3; 3]> = f
            .iter()
            .map(|t| [v[t[0] as usize], v[t[1] as usize], v[t[2] as usize]])
            .collect();
        let lo: Vec<V3> = tri
            .iter()
            .map(|t| std::array::from_fn(|k| np_min(np_min(t[0][k], t[1][k]), t[2][k])))
            .collect();
        let hi: Vec<V3> = tri
            .iter()
            .map(|t| std::array::from_fn(|k| np_maximum(np_maximum(t[0][k], t[1][k]), t[2][k])))
            .collect();
        let centre: Vec<V3> = lo
            .iter()
            .zip(&hi)
            .map(|(l, h)| scale(0.5, add(*l, *h)))
            .collect();
        let rad: Vec<f64> = lo
            .iter()
            .zip(&hi)
            .map(|(l, h)| norm(sub(*h, *l)) / 2.0)
            .collect();
        let med = median(&rad);
        let is_small: Vec<bool> = rad.iter().map(|&r| r <= 4.0 * med).collect();
        let small: Vec<u32> = (0..f.len() as u32)
            .filter(|&i| is_small[i as usize])
            .collect();
        let big: Vec<u32> = (0..f.len() as u32)
            .filter(|&i| !is_small[i as usize])
            .collect();
        let mut r_small = 0.0f64;
        let mut first = true;
        for &i in &small {
            // np.max: NaN wins
            let r = rad[i as usize];
            if first || r.is_nan() || r > r_small {
                r_small = r;
            }
            first = false;
        }
        let mut blo = [f64::INFINITY; 3];
        let mut bhi = [f64::NEG_INFINITY; 3];
        for p in &v {
            for k in 0..3 {
                blo[k] = np_min(blo[k], p[k]);
                bhi[k] = np_maximum(bhi[k], p[k]);
            }
        }
        let mut mq = MeshQuery {
            vertices: v,
            faces: f,
            flipped,
            pn,
            tri,
            lo,
            hi,
            centre,
            rad,
            small,
            big,
            is_small,
            r_small,
            bbox: (blo, bhi),
            nodes: Vec::new(),
            order: Vec::new(),
        };
        mq.build();
        mq
    }

    /// The mesh as `MeshQuery.from_trimesh(tm)` makes it from a loaded STL's
    /// arrays.
    #[must_use]
    pub fn from_arrays(vertices: &[[f64; 3]], faces: &[[u32; 3]]) -> MeshQuery {
        MeshQuery::new(vertices.to_vec(), faces.to_vec())
    }

    // -- the hierarchy -------------------------------------------------------------------
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a mesh's face, vertex and node indices fit u32 below V.4's size cap (4 G faces is 200 GB of STL)"
    )]
    fn build(&mut self) {
        let n = self.faces.len();
        self.order = (0..n as u32).collect();
        self.nodes.clear();
        if n == 0 {
            return;
        }
        let mut order = std::mem::take(&mut self.order);
        self.build_node(&mut order, 0);
        self.order = order;
    }

    #[expect(
        clippy::cast_possible_truncation,
        reason = "a mesh's face, vertex and node indices fit u32 below V.4's size cap (4 G faces is 200 GB of STL)"
    )]
    fn build_node(&mut self, idx: &mut [u32], start: usize) -> u32 {
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        let mut clo = [f64::INFINITY; 3];
        let mut chi = [f64::NEG_INFINITY; 3];
        for &i in idx.iter() {
            let (l, h, c) = (
                self.lo[i as usize],
                self.hi[i as usize],
                self.centre[i as usize],
            );
            for k in 0..3 {
                lo[k] = lo[k].min(l[k]);
                hi[k] = hi[k].max(h[k]);
                clo[k] = clo[k].min(c[k]);
                chi[k] = chi[k].max(c[k]);
            }
        }
        let me = self.nodes.len() as u32;
        self.nodes.push(Node {
            lo,
            hi,
            a: start as u32,
            n: idx.len() as u32,
            b: 0,
        });
        if idx.len() <= LEAF {
            return me;
        }
        let ext = sub(chi, clo);
        let axis = if ext[0] >= ext[1] && ext[0] >= ext[2] {
            0
        } else if ext[1] >= ext[2] {
            1
        } else {
            2
        };
        let mid = idx.len() / 2;
        let cen = &self.centre;
        // a total order (the centre, then the index) so the build is the
        // same on every run and platform
        idx.select_nth_unstable_by(mid, |&p, &q| {
            cen[p as usize][axis]
                .total_cmp(&cen[q as usize][axis])
                .then(p.cmp(&q))
        });
        let (left, right) = idx.split_at_mut(mid);
        let l = self.build_node(left, start);
        let r = self.build_node(right, start + mid);
        let node = &mut self.nodes[me as usize];
        node.a = l;
        node.b = r;
        node.n = 0;
        me
    }

    /// The distance from p to node i's box (0 inside).
    #[inline]
    fn box_dist(&self, i: u32, p: V3) -> f64 {
        let nd = &self.nodes[i as usize];
        let mut s = 0.0;
        for (k, x) in p.iter().enumerate() {
            let d = py_max(py_max(nd.lo[k] - x, 0.0), x - nd.hi[k]);
            s += d * d;
        }
        s.sqrt()
    }

    /// Whether face f is one of `MeshQuery`'s candidates for p at `reach`: a
    /// small face whose centre is within `reach + r_small` (cKDTree's test,
    /// the squared distance summed in order against the squared radius), a
    /// big face whose box grown by `reach` holds p.
    #[inline]
    #[must_use]
    pub fn is_candidate(&self, f: u32, p: V3, reach: f64) -> bool {
        let f = f as usize;
        if self.is_small[f] {
            let rb = reach + self.r_small;
            let c = self.centre[f];
            let (dx, dy, dz) = (c[0] - p[0], c[1] - p[1], c[2] - p[2]);
            ((0.0 + dx * dx) + dy * dy) + dz * dz <= rb * rb
        } else {
            let (l, h) = (self.lo[f], self.hi[f]);
            (0..3).all(|k| p[k] >= l[k] - reach && p[k] <= h[k] + reach)
        }
    }

    /// The farthest a candidate's box can be from the point: a small face's
    /// centre within `reach + r_small`, a big face's box within `reach` on
    /// each axis (so within `reach sqrt 3`).
    fn cand_reach(&self, reach: f64) -> f64 {
        let r = py_max(reach + self.r_small, reach * 3f64.sqrt());
        r * (1.0 + PRUNE_REL)
    }

    /// `MeshQuery.candidates` for one point: every candidate face, in
    /// increasing order.
    #[must_use]
    pub fn candidates(&self, p: V3, reach: f64) -> Vec<u32> {
        let mut out = Vec::new();
        if self.nodes.is_empty() {
            return out;
        }
        let lim = self.cand_reach(reach);
        let mut stack = vec![0u32];
        while let Some(i) = stack.pop() {
            if self.box_dist(i, p) > lim {
                continue;
            }
            let nd = &self.nodes[i as usize];
            if nd.n > 0 {
                for &f in &self.order[nd.a as usize..(nd.a + nd.n) as usize] {
                    if self.is_candidate(f, p, reach) {
                        out.push(f);
                    }
                }
            } else {
                stack.push(nd.a);
                stack.push(nd.b);
            }
        }
        out.sort_unstable();
        out
    }

    /// `MeshQuery.query` for one point: the nearest of its candidates at
    /// `reach` (a tie to the lowest face index), as a signed distance, the
    /// closest point, the outward direction and the face.
    #[must_use]
    #[expect(
        clippy::float_cmp,
        reason = "equal distances compare exactly: the tie goes to the lower face, as the Python's argmin"
    )]
    pub fn nearest(&self, p: V3, reach: f64) -> Nearest {
        let none = Nearest {
            sd: f64::INFINITY,
            cp: [f64::NAN; 3],
            u: [f64::NAN; 3],
            face: -1,
        };
        if self.nodes.is_empty() {
            return none;
        }
        let lim = self.cand_reach(reach);
        // (d, face, closest point, feature); NaN distances (a degenerate
        // face's) sort last in Python's lexsort: kept apart, the lowest face
        let mut best: Option<(f64, u32, V3, usize)> = None;
        let mut nan: Option<(u32, V3, usize)> = None;
        let mut stack = vec![(0u32, self.box_dist(0, p))];
        while let Some((i, bd)) = stack.pop() {
            if bd > lim {
                continue;
            }
            if let Some((d, ..)) = best
                && bd * (1.0 - PRUNE_REL) > d
            {
                continue;
            }
            let nd = &self.nodes[i as usize];
            if nd.n > 0 {
                for &f in &self.order[nd.a as usize..(nd.a + nd.n) as usize] {
                    if !self.is_candidate(f, p, reach) {
                        continue;
                    }
                    let t = &self.tri[f as usize];
                    let (c, feat) = closest_on_triangle(p, t[0], t[1], t[2]);
                    let d = norm(sub(p, c));
                    if d.is_nan() {
                        if nan.is_none_or(|(g, ..)| f < g) {
                            nan = Some((f, c, feat));
                        }
                    } else if best.is_none_or(|(bd_, bf, ..)| d < bd_ || (d == bd_ && f < bf)) {
                        best = Some((d, f, c, feat));
                    }
                }
            } else {
                let (da, db) = (self.box_dist(nd.a, p), self.box_dist(nd.b, p));
                // the nearer child is popped first
                if da <= db {
                    stack.push((nd.b, db));
                    stack.push((nd.a, da));
                } else {
                    stack.push((nd.a, da));
                    stack.push((nd.b, db));
                }
            }
        }
        match (best, nan) {
            (Some((_, f, c, feat)), _) | (None, Some((f, c, feat))) => self.answer(p, f, c, feat),
            (None, None) => none,
        }
    }

    /// The answer for p on face f at its closest point c (feature `feat`):
    /// the signed distance by the feature's pseudo-normal, the outward
    /// direction.
    #[expect(
        clippy::many_single_char_names,
        reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
    )]
    fn answer(&self, p: V3, f: u32, c: V3, feat: usize) -> Nearest {
        let dv = sub(p, c);
        let d = norm(dv);
        let nrm = self.pn[f as usize][feat];
        let side = if dot_ein(dv, nrm) >= 0.0 { 1.0 } else { -1.0 };
        let u = if d > 1e-15 {
            scale(side, div(dv, d))
        } else {
            nrm
        };
        Nearest {
            sd: d * side,
            cp: c,
            u,
            face: i64::from(f),
        }
    }

    /// `MeshQuery.query(P, reach, pairs)` for one point whose candidate
    /// faces are given (a caller's own candidate rule, as
    /// `check._FacePoints` gives `guides_on_mesh`): the nearest of `faces`
    /// whatever its distance, a tie to the lowest face index (a NaN
    /// distance, a degenerate face's, only when no other is finite), or no
    /// answer (+inf, face -1) when `faces` is empty.
    #[must_use]
    #[expect(
        clippy::float_cmp,
        reason = "equal distances compare exactly: the tie goes to the lower face, as the Python's argmin"
    )]
    pub fn nearest_of(&self, p: V3, faces: &[u32]) -> Nearest {
        let mut best: Option<(f64, u32, V3, usize)> = None;
        let mut nan: Option<(u32, V3, usize)> = None;
        for &f in faces {
            let t = &self.tri[f as usize];
            let (c, feat) = closest_on_triangle(p, t[0], t[1], t[2]);
            let d = norm(sub(p, c));
            if d.is_nan() {
                if nan.is_none_or(|(g, ..)| f < g) {
                    nan = Some((f, c, feat));
                }
            } else if best.is_none_or(|(bd, bf, ..)| d < bd || (d == bd && f < bf)) {
                best = Some((d, f, c, feat));
            }
        }
        match (best, nan) {
            (Some((_, f, c, feat)), _) | (None, Some((f, c, feat))) => self.answer(p, f, c, feat),
            (None, None) => Nearest {
                sd: f64::INFINITY,
                cp: [f64::NAN; 3],
                u: [f64::NAN; 3],
                face: -1,
            },
        }
    }

    /// Every face whose box comes within `dist` of p (its box's distance,
    /// at most `dist` grown by a part in 1e9 for the rounding), in
    /// increasing order: a superset of the faces with a point within
    /// `dist`.
    #[must_use]
    #[expect(
        clippy::many_single_char_names,
        reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
    )]
    pub fn faces_within(&self, p: V3, dist: f64) -> Vec<u32> {
        let mut out = Vec::new();
        if self.nodes.is_empty() {
            return out;
        }
        let lim = dist * (1.0 + PRUNE_REL) + 1e-300;
        let mut stack = vec![0u32];
        while let Some(i) = stack.pop() {
            if self.box_dist(i, p) > lim {
                continue;
            }
            let nd = &self.nodes[i as usize];
            if nd.n > 0 {
                for &f in &self.order[nd.a as usize..(nd.a + nd.n) as usize] {
                    let (l, h) = (self.lo[f as usize], self.hi[f as usize]);
                    let mut s = 0.0;
                    for k in 0..3 {
                        let d = py_max(py_max(l[k] - p[k], 0.0), p[k] - h[k]);
                        s += d * d;
                    }
                    if s.sqrt() <= lim {
                        out.push(f);
                    }
                }
            } else {
                stack.push(nd.a);
                stack.push(nd.b);
            }
        }
        out.sort_unstable();
        out
    }

    /// `MeshQuery.query(P, reach)` over points.
    #[must_use]
    pub fn query(&self, pts: &[V3], reach: f64) -> Vec<Nearest> {
        pts.iter().map(|&p| self.nearest(p, reach)).collect()
    }

    /// The faces whose boxes the segment from o along `dirn` (t in [0, 1])
    /// may meet, in increasing order: a superset of the faces it crosses.
    fn segment_faces(&self, o: V3, dirn: V3, out: &mut Vec<u32>) {
        out.clear();
        if self.nodes.is_empty() {
            return;
        }
        let mut stack = vec![0u32];
        while let Some(i) = stack.pop() {
            let nd = &self.nodes[i as usize];
            if !slab(o, dirn, nd.lo, nd.hi) {
                continue;
            }
            if nd.n > 0 {
                for &f in &self.order[nd.a as usize..(nd.a + nd.n) as usize] {
                    if slab(o, dirn, self.lo[f as usize], self.hi[f as usize]) {
                        out.push(f);
                    }
                }
            } else {
                stack.push(nd.a);
                stack.push(nd.b);
            }
        }
        out.sort_unstable();
    }

    /// `MeshQuery.segment_hits(P0, P1)`: every (segment, face, t) where
    /// segment i, `P0[i] -> P1[i]`, crosses a face, by segment and then face.
    #[must_use]
    pub fn segment_hits(&self, p0: &[V3], p1: &[V3]) -> Vec<Hit> {
        let mut out = Vec::new();
        let mut faces = Vec::new();
        for (i, (&a, &b)) in p0.iter().zip(p1).enumerate() {
            let dirn = sub(b, a);
            self.segment_faces(a, dirn, &mut faces);
            for &f in &faces {
                if let Some(t) = segment_triangle(a, dirn, &self.tri[f as usize], HIT_EPS) {
                    out.push((i, f, t));
                }
            }
        }
        out
    }

    /// `design.segment_hits_chunked(mq, P0, P1)`: the same crossings, each
    /// segment cut into pieces of at most `2 r_small` and each piece tested
    /// on its own, t mapped back along the whole segment (the pieces'
    /// arithmetic, and so their t, are Python's).  A crossing exactly at a
    /// piece's end can be counted twice, as in Python.
    #[must_use]
    #[expect(
        clippy::cast_sign_loss,
        reason = "a segment's piece count: ceil of a finite length over a positive piece, at least 1; exact in f64"
    )]
    #[expect(
        clippy::cast_precision_loss,
        reason = "a segment's piece count: ceil of a finite length over a positive piece, at least 1; exact in f64"
    )]
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a segment's piece count: ceil of a finite length over a positive piece, at least 1; exact in f64"
    )]
    pub fn segment_hits_chunked(&self, p0: &[V3], p1: &[V3]) -> Vec<Hit> {
        let piece = 2.0 * py_max(self.r_small, 1e-9);
        let mut out = Vec::new();
        let mut faces = Vec::new();
        for (i, (&a0, &b0)) in p0.iter().zip(p1).enumerate() {
            let d = sub(b0, a0);
            let m = py_max(1.0, (norm(d) / piece).ceil());
            let m_int = m as u64;
            let mm = m_int as f64;
            for j in 0..m_int {
                let jf = j as f64;
                let a = add(a0, scale(jf / mm, d));
                let b = add(a0, scale((jf + 1.0) / mm, d));
                let dirn = sub(b, a);
                self.segment_faces(a, dirn, &mut faces);
                for &f in &faces {
                    if let Some(t) = segment_triangle(a, dirn, &self.tri[f as usize], HIT_EPS) {
                        out.push((i, f, (jf + t) / mm));
                    }
                }
            }
        }
        out
    }

    /// `MeshQuery.contains(P)`: inside by the parity of the faces a ray from
    /// the point crosses (`RAY_DIR`, twice the box's diagonal plus a metre
    /// long), every crossing counted.
    #[must_use]
    pub fn contains(&self, pts: &[V3]) -> Vec<bool> {
        let d = div(RAY_DIR, norm(RAY_DIR));
        let far = norm(sub(self.bbox.1, self.bbox.0)) * 2.0 + 1.0;
        let q: Vec<V3> = pts.iter().map(|&p| add(p, scale(far, d))).collect();
        let mut cnt = vec![0usize; pts.len()];
        for (i, ..) in self.segment_hits(pts, &q) {
            cnt[i] += 1;
        }
        cnt.iter().map(|c| c % 2 == 1).collect()
    }

    /// `RouteMonitor._inside(mq, P)`: whether each point is inside the mesh -
    /// the side of its nearest face where one is within `reach` (the route
    /// monitor's `ROUTE_REACH`), else the parity of the distinct crossings
    /// (t rounded to 1e-15, as `np.unique(np.round(t, 15))` counts them) of
    /// the ray `RAY_DIR` cut where it leaves the box, tested in pieces.
    ///
    /// A point outside the mesh's box with no face within reach is outside,
    /// without a ray (GOAL.md N.1 finding 1, fixed in N.6): the ray is the
    /// box's diagonal plus 1 mm long, which reaches past the box only from
    /// a point inside it.  From a point outside, it could end inside the
    /// mesh and count one crossing, odd parity, "inside" - a
    /// `route_through_body` on a span that was 20 mm clear (involve-examples'
    /// relay, its drag cord past the drum).  Every face lies in the box, so
    /// outside it nothing can be inside; a point in the box is tested as
    /// before, bit for bit.
    pub fn inside(&self, pts: &[V3], reach: f64) -> Vec<bool> {
        let mut out = vec![false; pts.len()];
        let mut far = Vec::new();
        let (lo, hi) = self.bbox;
        for (i, &p) in pts.iter().enumerate() {
            let sd = self.nearest(p, reach).sd;
            let near = sd.is_finite() && sd.abs() <= reach;
            out[i] = near && sd < 0.0;
            let in_box = (0..3).all(|k| p[k] >= lo[k] && p[k] <= hi[k]);
            if !near && in_box {
                far.push(i);
            }
        }
        if !far.is_empty() {
            let d = div(RAY_DIR, norm(RAY_DIR));
            let len = norm(sub(self.bbox.1, self.bbox.0)) + 1e-3;
            let p0: Vec<V3> = far.iter().map(|&i| pts[i]).collect();
            let p1: Vec<V3> = p0.iter().map(|&p| add(p, scale(len, d))).collect();
            let mut ts: Vec<Vec<f64>> = vec![Vec::new(); far.len()];
            for (m, _, t) in self.segment_hits_chunked(&p0, &p1) {
                ts[m].push(np_round15(t));
            }
            for (m, &i) in far.iter().enumerate() {
                let t = &mut ts[m];
                t.sort_by(f64::total_cmp);
                t.dedup();
                out[i] = t.len() % 2 == 1;
            }
        }
        out
    }
}

/// `np.median` of the radii (NaN if any is NaN; the mean of the middle two
/// of an even count).
fn median(x: &[f64]) -> f64 {
    if x.is_empty() || x.iter().any(|v| v.is_nan()) {
        return f64::NAN;
    }
    let mut s = x.to_vec();
    s.sort_by(f64::total_cmp);
    let n = s.len();
    if n % 2 == 1 {
        s[n / 2]
    } else {
        f64::midpoint(s[n / 2 - 1], s[n / 2])
    }
}

/// Whether the segment o + t dirn, t in [0, 1], may meet the box (lo, hi):
/// a slab test with the box grown by `SLAB_PAD` and t by 1e-9 at either
/// end, so rounding never drops a face that is crossed.
#[inline]
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
)]
fn slab(o: V3, dirn: V3, lo: V3, hi: V3) -> bool {
    let (mut t0, mut t1) = (-1e-9f64, 1.0f64 + 1e-9);
    for k in 0..3 {
        let (l, h) = (lo[k] - SLAB_PAD, hi[k] + SLAB_PAD);
        if dirn[k] == 0.0 {
            if o[k] < l || o[k] > h {
                return false;
            }
        } else {
            let inv = 1.0 / dirn[k];
            let (mut a, mut b) = ((l - o[k]) * inv, (h - o[k]) * inv);
            if a > b {
                std::mem::swap(&mut a, &mut b);
            }
            // the t's carry the division's rounding: widen them by a part in 1e9
            let pad = 1e-9 * (a.abs().max(b.abs()) + 1.0);
            t0 = t0.max(a - pad);
            t1 = t1.min(b + pad);
            if t0 > t1 {
                return false;
            }
        }
    }
    true
}
