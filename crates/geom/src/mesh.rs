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

/// How many piece lengths ([`MeshQuery::piece`]) a kept list's skin is by
/// default (rung AL.9): none, so a list stands while its segment's ends
/// have not moved at all and is rebuilt by one walk of the whole segment
/// at any motion.  Chosen by measurement (the rung's rule D4, mk2's cycle
/// to 2.6 s under callgrind): a skin of 0, 0.05, 0.25 and 1 piece gave
/// 19.77, 20.03, 20.49 and 22.47 G instructions against the walk a piece's
/// 21.00 G.  The cords there run through the bodies' holes: a segment grown
/// by a skin meets the boxes of hundreds of the hole's faces (768 at one
/// piece, on average), its own slab about one, and each check moves most
/// spans, so a list kept through motion costs more to narrow than a walk
/// costs to rebuild it.
pub const KEPT_SKIN_PIECES: f64 = 0.0;

/// A segment's kept candidate faces (rung AL.9,
/// [`MeshQuery::segment_hits_kept`]): the faces whose box, grown by the
/// skin, the segment it was built for may meet, the ends it was built for
/// and the mesh it was built on.  Empty until its first use; the route
/// monitor keeps one a span and a mesh between its checks.
#[derive(Clone, Debug)]
pub struct KeptFaces {
    /// The skin, in piece lengths.
    pieces: f64,
    ends: Option<(V3, V3)>,
    /// The mesh the list was built on: its face count and a hash of the
    /// bits of its box and of its first and last faces' corners (rung
    /// AL.13, AL.9's verifier's note 3: the box alone could not tell a mesh
    /// from its mirror image through the box's centre, whose face count
    /// and box are the same).  A list asked of a mesh that differs in any
    /// of those is rebuilt, never read; two meshes equal in all of them
    /// and different elsewhere (a face between the first and the last
    /// moved inside the box) are not told apart, so a caller keeps one
    /// list a mesh, as the route monitor does (one `Vec` of lists a
    /// body's mesh, made once): the signature guards a list handed the
    /// wrong mesh, it is no proof of the same one.
    mesh: (usize, u64),
    faces: Vec<u32>,
    /// How many times the list has been built (its first build counted).
    pub builds: usize,
}

impl Default for KeptFaces {
    /// An empty list with the default skin, [`KEPT_SKIN_PIECES`].
    fn default() -> KeptFaces {
        KeptFaces::with_skin(KEPT_SKIN_PIECES)
    }
}

impl KeptFaces {
    /// An empty list whose skin is `pieces` piece lengths (a test's, to
    /// hold a list kept through motion to a fresh query).
    #[must_use]
    pub fn with_skin(pieces: f64) -> KeptFaces {
        KeptFaces {
            pieces,
            ends: None,
            mesh: (0, 0),
            faces: Vec::new(),
            builds: 0,
        }
    }

    /// The list's skin on `mq` (m): its pieces times `mq`'s piece length.
    #[must_use]
    pub fn skin(&self, mq: &MeshQuery) -> f64 {
        self.pieces * mq.piece()
    }

    /// The kept faces, in increasing order (empty before the first use).
    #[must_use]
    pub fn faces(&self) -> &[u32] {
        &self.faces
    }
}

/// A box corner moved by g on each axis.
fn grow(v: V3, g: f64) -> V3 {
    [v[0] + g, v[1] + g, v[2] + g]
}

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
    pub fn nearest(&self, p: V3, reach: f64) -> Nearest {
        self.nearest_in(p, reach, &mut Vec::new())
    }

    /// [`MeshQuery::nearest`] with the walk's stack the caller's (rung
    /// AL.9): emptied and refilled here, so one stack serves a caller's
    /// every point instead of one allocated a point (`inside`'s 26,021
    /// on mk2's cycle to 2.6 s).  The answer does not depend on it.
    ///
    /// Inlined always: in [`MeshQuery::nearest`], whose stack is its own
    /// local, the walk then keeps the stack in registers as it did before
    /// this rung; called through a reference it was 46.7 M instructions
    /// (0.095 %) more on `involve guides`' budget (mk2's B, the fitter's
    /// nearest points), the measurement in the rung's record.
    #[expect(
        clippy::float_cmp,
        reason = "equal distances compare exactly: the tie goes to the lower face, as the Python's argmin"
    )]
    #[expect(
        clippy::inline_always,
        reason = "the walk's stack stays a local in `nearest` only when inlined (the guides budget's count)"
    )]
    #[inline(always)]
    fn nearest_in(&self, p: V3, reach: f64, stack: &mut Vec<(u32, f64)>) -> Nearest {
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
        stack.clear();
        stack.push((0u32, self.box_dist(0, p)));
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
        let mut stack = Vec::new();
        pts.iter()
            .map(|&p| self.nearest_in(p, reach, &mut stack))
            .collect()
    }

    /// The faces whose boxes the segment from o along `dirn` (t in [0, 1])
    /// may meet, in increasing order: a superset of the faces it crosses.
    ///
    /// The walk's stack is the caller's (rung AL.9: one a call of
    /// `segment_hits_chunked`, where it was one a piece, 988 k of mk2's
    /// 4.71 M blocks); it is emptied first and its contents decide nothing.
    fn segment_faces(&self, o: V3, dirn: V3, out: &mut Vec<u32>, stack: &mut Vec<u32>) {
        out.clear();
        if self.nodes.is_empty() {
            return;
        }
        stack.clear();
        stack.push(0);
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
        let (mut faces, mut stack) = (Vec::new(), Vec::new());
        for (i, (&a, &b)) in p0.iter().zip(p1).enumerate() {
            let dirn = sub(b, a);
            self.segment_faces(a, dirn, &mut faces, &mut stack);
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
    pub fn segment_hits_chunked(&self, p0: &[V3], p1: &[V3]) -> Vec<Hit> {
        let mut out = Vec::new();
        let (mut faces, mut stack) = (Vec::new(), Vec::new());
        for (i, (&a0, &b0)) in p0.iter().zip(p1).enumerate() {
            self.chunk_hits(i, a0, b0, &mut faces, &mut out, |a, dirn, faces| {
                self.segment_faces(a, dirn, faces, &mut stack);
            });
        }
        out
    }

    /// The length of [`MeshQuery::segment_hits_chunked`]'s pieces: `2
    /// r_small` (m), at least 2e-9.
    #[must_use]
    pub fn piece(&self) -> f64 {
        2.0 * py_max(self.r_small, 1e-9)
    }

    /// Segment i's crossings, piece by piece, as `segment_hits_chunked`
    /// makes them; `faces_of(a, dirn, faces)` fills a piece's candidate
    /// faces in increasing order (the BVH's walk, or a kept list's).
    #[expect(
        clippy::many_single_char_names,
        reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
    )]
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
    fn chunk_hits(
        &self,
        i: usize,
        a0: V3,
        b0: V3,
        faces: &mut Vec<u32>,
        out: &mut Vec<Hit>,
        mut faces_of: impl FnMut(V3, V3, &mut Vec<u32>),
    ) {
        let piece = self.piece();
        let d = sub(b0, a0);
        let m = py_max(1.0, (norm(d) / piece).ceil());
        let m_int = m as u64;
        let mm = m_int as f64;
        for j in 0..m_int {
            let jf = j as f64;
            let a = add(a0, scale(jf / mm, d));
            let b = add(a0, scale((jf + 1.0) / mm, d));
            let dirn = sub(b, a);
            faces_of(a, dirn, faces);
            for &f in faces.iter() {
                if let Some(t) = segment_triangle(a, dirn, &self.tri[f as usize], HIT_EPS) {
                    out.push((i, f, (jf + t) / mm));
                }
            }
        }
    }

    /// Each piece's candidate faces for the segment a -> b, as
    /// `segment_hits_chunked` walks them: the faces whose box the piece's
    /// slab test passes, in increasing order (a fresh query, for a test to
    /// hold [`MeshQuery::kept_piece_faces`] to).
    #[must_use]
    pub fn piece_faces(&self, a: V3, b: V3) -> Vec<Vec<u32>> {
        let mut all = Vec::new();
        let mut stack = Vec::new();
        self.chunk_hits(
            0,
            a,
            b,
            &mut Vec::new(),
            &mut Vec::new(),
            |p, dirn, faces| {
                self.segment_faces(p, dirn, faces, &mut stack);
                all.push(faces.clone());
            },
        );
        all
    }

    /// [`MeshQuery::piece_faces`] from the segment's kept list (rung AL.9),
    /// which is refreshed first as [`MeshQuery::segment_hits_kept`] does.
    #[must_use]
    pub fn kept_piece_faces(&self, a: V3, b: V3, kept: &mut KeptFaces) -> Vec<Vec<u32>> {
        let mut all = Vec::new();
        let mut stack = Vec::new();
        let mut narrow = Vec::new();
        let ok = self.keep(a, b, kept, &mut stack, &mut narrow);
        self.chunk_hits(
            0,
            a,
            b,
            &mut Vec::new(),
            &mut Vec::new(),
            |p, dirn, faces| {
                if ok {
                    self.narrow_piece(&narrow, p, dirn, faces);
                } else {
                    self.segment_faces(p, dirn, faces, &mut stack);
                }
                all.push(faces.clone());
            },
        );
        all
    }

    /// [`MeshQuery::segment_hits_chunked`] with each segment's candidate
    /// faces taken from its kept list, `kept[i]` (rung AL.9): the same
    /// crossings, bit for bit and in the same order.
    ///
    /// A route check asks the same spans against the same body's mesh at
    /// every check.  The walk a piece starts from the root once a piece (2
    /// `r_small`; 475 pieces a call on mk2's cycle); here a segment's list
    /// is the faces whose box, grown by the list's skin and the margin, its
    /// slab meets, built by one walk of the whole segment and kept while
    /// both its ends stay within the skin of where they were then (the
    /// Verlet list's rule; with the default skin, none, while the span has
    /// not moved in the body's frame: a quarter of mk2's).  At each call the list is narrowed to the faces
    /// the whole segment's slab meets, and each piece takes from that the
    /// faces its own slab test passes, which are exactly the faces the walk
    /// gives it (`slab` is monotone in the box, and a node's box holds its
    /// faces', so the walk prunes no face that passes): the candidates are
    /// a fresh query's, only found without the walk.  A segment with a
    /// coordinate that is not finite is walked as today.
    ///
    /// One exception to "exactly" (rung AL.13, AL.9's verifier's note 2):
    /// where a piece's direction has a subnormal component, `slab`'s
    /// reciprocal of it overflows to infinity, the `inf - inf` of a box
    /// edge at the piece's own coordinate is a NaN that `max` and `min`
    /// drop, and the walk's test then ignores that axis, admitting faces on
    /// the box's far side along it; the kept path, narrowed from the whole
    /// segment's slab (whose component there is normal, or zero when the
    /// list was built), does not.  The kept candidates are then a subset of
    /// the walk's, never a superset, and the crossings are the same, bit
    /// for bit: the faces only the walk admits lie off the piece, and
    /// `segment_triangle` rejects each (71,684 crossings over six
    /// adversarial meshes and five skins measured equal at AL.9).
    ///
    /// `kept` holds one list a segment; a segment past its end is walked as
    /// today.
    #[must_use]
    pub fn segment_hits_kept(&self, p0: &[V3], p1: &[V3], kept: &mut [KeptFaces]) -> Vec<Hit> {
        let mut out = Vec::new();
        let (mut faces, mut stack, mut narrow) = (Vec::new(), Vec::new(), Vec::new());
        for (i, (&a0, &b0)) in p0.iter().zip(p1).enumerate() {
            let ok = kept
                .get_mut(i)
                .is_some_and(|k| self.keep(a0, b0, k, &mut stack, &mut narrow));
            if ok {
                self.chunk_hits(i, a0, b0, &mut faces, &mut out, |a, dirn, faces| {
                    self.narrow_piece(&narrow, a, dirn, faces);
                });
            } else {
                self.chunk_hits(i, a0, b0, &mut faces, &mut out, |a, dirn, faces| {
                    self.segment_faces(a, dirn, faces, &mut stack);
                });
            }
        }
        out
    }

    /// A piece's candidates from a segment's narrowed list: the faces whose
    /// own box the piece's slab meets, in increasing order (`segment_faces`'
    /// test and order).
    fn narrow_piece(&self, narrow: &[u32], a: V3, dirn: V3, out: &mut Vec<u32>) {
        out.clear();
        for &f in narrow {
            if slab(a, dirn, self.lo[f as usize], self.hi[f as usize]) {
                out.push(f);
            }
        }
    }

    /// The margin (m) a box is grown by so that a test on one segment holds
    /// every face a test on a piece of it, or on a segment it was moved
    /// from, could pass: [`SLAB_PAD`] plus 1e-8 of (1 + 3 C), C the largest
    /// coordinate of the mesh's box and the segment's ends.  `slab` passes a
    /// piece's box only where a point of the piece, at t within 1e-9 of [0,
    /// 1], lies within `SLAB_PAD` plus 1e-9 (|l - o| + |h - o| + |dirn|) of
    /// it on each axis, under 1e-9 (1 + 5 C) in all (|l - o| and |h - o| at
    /// most 2 C, |dirn| at most 2 C on a segment of ends within C); the
    /// pieces' ends carry a few ulps of C besides.  1e-8 (1 + 3 C) is above
    /// that with room (1e-8 m on a body of a metre).
    fn margin(&self, a: V3, b: V3) -> f64 {
        let (lo, hi) = self.bbox;
        let mut c = 0.0f64;
        for v in [lo, hi, a, b] {
            for x in v {
                c = c.max(x.abs());
            }
        }
        SLAB_PAD + 1e-8 * (1.0 + 3.0 * c)
    }

    /// Refreshes segment a -> b's kept list (rebuilt if either end has left
    /// the skin of the ends it was built for) and narrows it to the faces
    /// whose box, grown by the margin, the segment's slab meets (into
    /// `narrow`, the caller's: one a call, not one a list).  False for
    /// a segment with a coordinate that is not finite (walked as today), or
    /// a mesh with no face.
    #[expect(
        clippy::many_single_char_names,
        reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
    )]
    fn keep(
        &self,
        a: V3,
        b: V3,
        kept: &mut KeptFaces,
        stack: &mut Vec<u32>,
        narrow: &mut Vec<u32>,
    ) -> bool {
        if self.nodes.is_empty() || !a.iter().chain(&b).all(|x| x.is_finite()) {
            return false;
        }
        let skin = kept.skin(self);
        let (lo, hi) = self.bbox;
        // FNV-1a over the box's six words and the first and last faces'
        // nine each (`KeptFaces`' `mesh`: a mirror image through the box's
        // centre has the box, not the corners)
        let (first, last) = (self.tri[0], self.tri[self.tri.len() - 1]);
        let hash = [lo, hi]
            .iter()
            .chain(&first)
            .chain(&last)
            .flatten()
            .fold(0xcbf2_9ce4_8422_2325_u64, |h, x| {
                (h ^ x.to_bits()).wrapping_mul(0x0100_0000_01b3)
            });
        let mesh = (self.faces.len(), hash);
        let within = |p: V3, q: V3| (0..3).all(|k| (p[k] - q[k]).abs() <= skin);
        let stands = kept.mesh == mesh
            && kept
                .ends
                .is_some_and(|(ka, kb)| within(a, ka) && within(b, kb));
        if !stands {
            // the list holds every face whose box, grown by g, the built
            // segment's slab meets: a segment whose ends are each within
            // `skin` of the built one's lies, at each t, within `skin` (1 +
            // 2e-9) of it, so any face a test on it passes with the margin
            // is passed here too, with the margin of either segment (each
            // at most 1e-8 * 3 skin apart) and a part in 1e6 of the skin
            // to spare
            let g = skin * (1.0 + 1e-6) + 2.0 * self.margin(a, b) + 6e-8 * skin;
            self.grown_faces(a, sub(b, a), g, &mut kept.faces, stack);
            kept.ends = Some((a, b));
            kept.mesh = mesh;
            kept.builds += 1;
        }
        let m = self.margin(a, b);
        let dirn = sub(b, a);
        narrow.clear();
        for &f in &kept.faces {
            let (l, h) = (self.lo[f as usize], self.hi[f as usize]);
            if slab(a, dirn, grow(l, -m), grow(h, m)) {
                narrow.push(f);
            }
        }
        true
    }

    /// Every face whose box, grown by g on each side, the segment from o
    /// along `dirn` may meet (slab's test on the grown boxes), in
    /// increasing order: one walk with every node's box grown alike.
    fn grown_faces(&self, o: V3, dirn: V3, g: f64, out: &mut Vec<u32>, stack: &mut Vec<u32>) {
        out.clear();
        stack.clear();
        stack.push(0);
        while let Some(i) = stack.pop() {
            let nd = &self.nodes[i as usize];
            if !slab(o, dirn, grow(nd.lo, -g), grow(nd.hi, g)) {
                continue;
            }
            if nd.n > 0 {
                for &f in &self.order[nd.a as usize..(nd.a + nd.n) as usize] {
                    let (l, h) = (self.lo[f as usize], self.hi[f as usize]);
                    if slab(o, dirn, grow(l, -g), grow(h, g)) {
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

    /// The hierarchy's node i (rung AN.12, the interference test's dual
    /// descent, [`crate::interference`]): its box, and either its two
    /// children or its faces.  None for a mesh with no face (no node).
    pub(crate) fn node(&self, i: u32) -> Option<(V3, V3, NodeKids<'_>)> {
        let nd = self.nodes.get(i as usize)?;
        let kids = if nd.n > 0 {
            NodeKids::Faces(&self.order[nd.a as usize..(nd.a + nd.n) as usize])
        } else {
            NodeKids::Inner(nd.a, nd.b)
        };
        Some((nd.lo, nd.hi, kids))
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
    /// without a ray (1.1.0's N.1 finding 1, fixed in N.6): the ray is the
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
        let mut stack = Vec::new();
        for (i, &p) in pts.iter().enumerate() {
            let sd = self.nearest_in(p, reach, &mut stack).sd;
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

/// What a node of the hierarchy holds (rung AN.12): two children, or (a
/// leaf) its faces.
pub(crate) enum NodeKids<'a> {
    /// An inner node's two children.
    Inner(u32, u32),
    /// A leaf's faces.
    Faces(&'a [u32]),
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

#[cfg(test)]
mod tests {
    use super::{KeptFaces, MeshQuery};

    /// A kept list built on a mesh is rebuilt, never read, when asked of
    /// that mesh's mirror image through its box's centre (rung AL.13,
    /// AL.9's verifier's note 3: the face count and the box, all the old
    /// signature hashed, are the same, and the list read for the mirror
    /// missed its crossing).  A tetrahedron of the unit box's corner and
    /// its mirror in x about 0.5; the segment at (0.2, 0.6) crosses the
    /// first (x + y < 1 under its slope) and misses the mirror (y + z <=
    /// x).
    #[test]
    fn a_kept_list_is_rebuilt_for_a_mirror_image_through_the_box_centre() {
        let v = [
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
        ];
        let f = [[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]];
        let mirrored: Vec<[f64; 3]> = v.iter().map(|p| [1.0 - p[0], p[1], p[2]]).collect();
        let (one, two) = (
            MeshQuery::from_arrays(&v, &f),
            MeshQuery::from_arrays(&mirrored, &f),
        );
        assert_eq!(one.bbox, two.bbox);
        let (p0, p1) = ([[0.2, 0.6, -0.5]], [[0.2, 0.6, 0.5]]);
        let mut kept = vec![KeptFaces::default()];
        let hits_one = one.segment_hits_kept(&p0, &p1, &mut kept);
        assert_eq!(hits_one, one.segment_hits_chunked(&p0, &p1));
        assert_eq!(
            hits_one.len(),
            2,
            "in through the base, out through the slope"
        );
        let hits_two = two.segment_hits_kept(&p0, &p1, &mut kept);
        assert_eq!(kept[0].builds, 2, "the mirror's list is built anew");
        assert_eq!(hits_two, two.segment_hits_chunked(&p0, &p1));
        assert!(hits_two.is_empty());
    }
}
