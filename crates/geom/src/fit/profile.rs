//! A smooth region that is neither one plane nor one cylinder, reduced to
//! its 2-D profile (rung AK.3 of 1.25.0: the fillet, the torus and the
//! faces tangent to them).
//!
//! A CAD part's smooth region is, in the parts Involve's guides describe,
//! an **extrusion** (every normal perpendicular to one direction: a
//! fillet and the faces it blends) or a **surface of revolution** (every
//! normal line meeting one axis: a cylinder, a rounded rim and the annulus
//! beside it), and either is its profile: a chain of lines and arcs (the
//! translational and rotational tests of reverse engineering, Benkő and
//! Várady 2004).  The axis of revolution is the least-squares line every
//! flat's normal line meets, a condition linear in the axis's Plücker
//! coordinates (Pottmann and Randrup 1998), here with the moment
//! eliminated so the existing 3 x 3 eigen solver finds it.  Flats (facets
//! joined across coplanar mesh edges) stand for the surface, not facets: a
//! facetted surface of revolution's flat is a trapezoid symmetric about a
//! meridian plane, so its centroid and normal lie in that plane and its
//! normal line meets the axis exactly, which a single triangle's does not.
//!
//! The profile's nodes are the vertices welded within the fitter's
//! vertex tolerance; a flat is a segment between two (or more, collinear)
//! nodes; the segments form chains; on each chain the arcs are the runs of
//! at least [`MIN_ARC_CHORDS`] chords on one circle (Kasa's fit, every node
//! within the tolerance), longest first, and the rest are lines.  Any
//! step that does not hold (a flat that is not a segment, a node joining
//! three others, more nodes than half the vertices) refuses the map: the
//! region stays unfitted rather than guessed.

use super::{
    CURVE_DIHEDRAL, MIN_ARC_CHORDS, Mesh, circle_2d, default_ref, jacobi, least_eigenvector,
    radial, range_of, unit,
};
use crate::num::{V3, add, cross, dot, norm, scale, sub};

/// How a region's vertices map to its profile.
#[derive(Clone, Copy, Debug)]
enum Frame {
    /// An extrusion: the section's coordinates from `o` along `e1`, `e2`.
    Section { o: V3, e1: V3, e2: V3 },
    /// A surface of revolution about `point + t axis`: the distance from
    /// the axis and the height along it.
    Revolution { point: V3, axis: V3 },
}

impl Frame {
    fn map(&self, v: V3) -> [f64; 2] {
        match *self {
            Self::Section { o, e1, e2 } => {
                let d = sub(v, o);
                [dot(d, e1), dot(d, e2)]
            }
            Self::Revolution { point, axis } => {
                let d = sub(v, point);
                [norm(radial(d, axis)), dot(d, axis)]
            }
        }
    }

    /// A flat's normal in the profile's plane, at the flat's centroid.
    fn normal(&self, n: V3, at: V3) -> [f64; 2] {
        match *self {
            Self::Section { e1, e2, .. } => [dot(n, e1), dot(n, e2)],
            Self::Revolution { point, axis } => {
                let out = unit(radial(sub(at, point), axis));
                [dot(n, out), dot(n, axis)]
            }
        }
    }
}

/// A torus found on a profile: the tube of `radius_minor` round the circle
/// of `radius_major` about `axis` through `point`.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Torus {
    pub point: V3,
    pub axis: V3,
    pub radius_major: f64,
    pub radius_minor: f64,
    /// The range round the tube, from the outward radial toward +axis;
    /// None for the whole tube.
    pub b: Option<(f64, f64)>,
    /// The largest vertex distance from it (m).
    pub residual: f64,
    /// Its chordal sagitta: the larger of its arc chords' and its ring
    /// chords' (m).
    pub sag: f64,
    /// The largest angle a ring chord spans about the axis (rad).
    pub ring_step: f64,
}

/// What a piece of a decomposed region is.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Kind {
    /// A line of the profile: a plane, or about an axis a cylinder (or a
    /// cone, which no kind names); fitted as any region is.
    Line,
    /// An extrusion's arc: a cylinder fitted as any region is, printed as
    /// a straight `edge` when convex (a band tangent to a face).
    Arc,
    /// A surface of revolution's convex arc off its axis.
    Torus(Torus),
    /// No kind: why.
    Unfit(String),
}

/// A piece of a decomposed region: its facets (ascending) and its kind.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Piece {
    pub facets: Vec<u32>,
    pub kind: Kind,
}

/// Coplanar facets of a region: their facets, area-weighted normal and
/// centroid, area and vertices.
struct Flat {
    facets: Vec<u32>,
    normal: V3,
    centroid: V3,
    area: f64,
    verts: Vec<u32>,
}

/// A segment of the profile between nodes `a` < `b`, and the flats on it.
struct Seg {
    a: usize,
    b: usize,
    flats: Vec<usize>,
}

/// A chain of segments: its nodes in order and the segments between
/// (segment `j` joins nodes `j` and `j + 1`, the last back to the first
/// when closed).
pub(super) struct Chain {
    pub nodes: Vec<usize>,
    pub segs: Vec<usize>,
    pub closed: bool,
}

/// The profile of a region under a frame.
struct Profile {
    /// Each region vertex's node (by its place in the sorted vertices).
    node_of: Vec<usize>,
    nodes: Vec<[f64; 2]>,
    segs: Vec<Seg>,
    chains: Vec<Chain>,
}

fn d2(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// The turn at `b` from `a` (z of the 2-D cross product).
fn cross2(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> f64 {
    (b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0])
}

/// The distance of `q` from the line through `a` and `b`.
fn off_line(a: [f64; 2], b: [f64; 2], q: [f64; 2]) -> f64 {
    let l = d2(a, b);
    ((b[0] - a[0]) * (q[1] - a[1]) - (b[1] - a[1]) * (q[0] - a[0])).abs() / l
}

/// The circle through 2-D points by Kasa's fit, and the largest distance
/// of a point from it.
fn circle_res(pts: &[[f64; 2]]) -> Option<([f64; 2], f64, f64)> {
    let (c, r) = circle_2d(pts)?;
    let res = pts
        .iter()
        .map(|p| (d2(*p, c) - r).abs())
        .fold(0.0, f64::max);
    res.is_finite().then_some((c, r, res))
}

/// The region's facets grouped by their flat (`flat_of`, a facet's flat's
/// root), each flat's sums.
fn flats(m: &Mesh, facets: &[u32], flat_of: &[u32]) -> Vec<Flat> {
    let mut by: Vec<(u32, u32)> = facets.iter().map(|&f| (flat_of[f as usize], f)).collect();
    by.sort_unstable();
    let mut out: Vec<Flat> = Vec::new();
    let mut i = 0;
    while i < by.len() {
        let j = i + by[i..].partition_point(|x| x.0 == by[i].0);
        let fs: Vec<u32> = by[i..j].iter().map(|x| x.1).collect();
        let (mut n, mut c, mut a) = ([0.0; 3], [0.0; 3], 0.0);
        for &f in &fs {
            let w = m.a2[f as usize];
            let t = m.f[f as usize];
            let cf = scale(1.0 / 3.0, add(add(m.vtx(t[0]), m.vtx(t[1])), m.vtx(t[2])));
            n = add(n, scale(w, m.n[f as usize]));
            c = add(c, scale(w, cf));
            a += w;
        }
        let verts = m.vertices_of(&fs);
        out.push(Flat {
            facets: fs,
            normal: unit(n),
            centroid: scale(1.0 / a, c),
            area: a,
            verts,
        });
        i = j;
    }
    out
}

/// The axis every flat's normal line meets, least squares (Pottmann and
/// Randrup 1998): a line (a, m), m its moment, meets the line through c
/// along n when `a . (c x n) + n . m = 0`; with `A = sum w u u^T`, `B = sum
/// w u n^T`, `C = sum w n n^T` (u = c x n, about the flats' centroid) the
/// moment for a given a is `-C+ B^T a` (C+ the pseudo-inverse), and a is
/// the least eigenvector of `A - B C+ B^T`.  A point of the axis is `a x m`.
fn revolution_axis(fl: &[Flat]) -> Option<(V3, V3)> {
    let w: f64 = fl.iter().map(|f| f.area).sum();
    let o = scale(
        1.0 / w,
        fl.iter()
            .fold([0.0; 3], |acc, f| add(acc, scale(f.area, f.centroid))),
    );
    let (mut a, mut b, mut c) = ([[0.0; 3]; 3], [[0.0; 3]; 3], [[0.0; 3]; 3]);
    for f in fl {
        let u = cross(sub(f.centroid, o), f.normal);
        let n = f.normal;
        for i in 0..3 {
            for j in 0..3 {
                a[i][j] += f.area * u[i] * u[j];
                b[i][j] += f.area * u[i] * n[j];
                c[i][j] += f.area * n[i] * n[j];
            }
        }
    }
    let (lc, vc) = jacobi(c);
    let lmax = lc.iter().copied().fold(0.0, f64::max);
    if lmax.is_nan() || lmax <= 0.0 {
        return None;
    }
    // the pseudo-inverse: directions the normals do not span (a cylinder's
    // axis) are left out
    let mut cp = [[0.0; 3]; 3];
    for k in 0..3 {
        if lc[k] > 1e-9 * lmax {
            for i in 0..3 {
                for j in 0..3 {
                    cp[i][j] += vc[i][k] * vc[j][k] / lc[k];
                }
            }
        }
    }
    // B C+ B^T
    let mut bc = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            bc[i][j] = (0..3).map(|k| b[i][k] * cp[k][j]).sum();
        }
    }
    let mut s = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            let bcb: f64 = (0..3).map(|k| bc[i][k] * b[j][k]).sum();
            s[i][j] = a[i][j] - bcb;
        }
    }
    let t = s;
    for (i, row) in s.iter_mut().enumerate() {
        for (j, x) in row.iter_mut().enumerate() {
            *x = 0.5 * (t[i][j] + t[j][i]);
        }
    }
    let axis = least_eigenvector(s);
    // m = -C+ B^T a
    let bta: V3 = [0, 1, 2].map(|j| (0..3).map(|i| b[i][j] * axis[i]).sum::<f64>());
    let mom: V3 = [0, 1, 2].map(|i| -(0..3).map(|k| cp[i][k] * bta[k]).sum::<f64>());
    let p = add(o, cross(axis, mom));
    (axis.iter().chain(p.iter()).all(|x| x.is_finite())).then_some((p, axis))
}

/// The region's profile under `frame`, or None when it is not one (the
/// module's rules).
#[expect(
    clippy::too_many_lines,
    reason = "nodes, segments and chains in their order, each reading the one before"
)]
fn profile(m: &Mesh, fl: &[Flat], vs: &[u32], frame: Frame, tol: f64) -> Option<Profile> {
    let pts: Vec<[f64; 2]> = vs.iter().map(|&i| frame.map(m.vtx(i))).collect();
    let mut order: Vec<usize> = (0..pts.len()).collect();
    order.sort_by(|&i, &j| pts[i][0].total_cmp(&pts[j][0]).then(i.cmp(&j)));
    // nodes: a point within tol of a node's first point is that node, the
    // latest node made when several are (the points taken by x); the
    // nodes found through a grid of tol-wide cells, the 3 x 3 about a
    // point holding every node within tol of it (rung AK.4: a sweep over
    // the nodes within tol in x was quadratic where every point has one x,
    // a cylinder's radius about its own axis, 2.6 times the largest
    // reference mesh's whole fit once its cylinders reached the profile)
    let cell = |p: [f64; 2]| {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a cell index: the cast saturates (and a NaN is 0), and the neighbours are \
                      found by saturating steps"
        )]
        let c = |x: f64| (x / tol).floor() as i64;
        (c(p[0]), c(p[1]))
    };
    let mut grid: std::collections::HashMap<(i64, i64), Vec<usize>> =
        std::collections::HashMap::new();
    let mut reps: Vec<usize> = Vec::new();
    let mut node_of = vec![0usize; pts.len()];
    for &i in &order {
        let (cx, cy) = cell(pts[i]);
        let mut found: Option<usize> = None;
        for dx in -1..=1 {
            for dy in -1..=1 {
                for &k in grid
                    .get(&(cx.saturating_add(dx), cy.saturating_add(dy)))
                    .into_iter()
                    .flatten()
                {
                    if found.is_none_or(|f| k > f) && d2(pts[reps[k]], pts[i]) <= tol {
                        found = Some(k);
                    }
                }
            }
        }
        node_of[i] = found.unwrap_or_else(|| {
            reps.push(i);
            grid.entry((cx, cy)).or_default().push(reps.len() - 1);
            reps.len() - 1
        });
        if 2 * reps.len() > pts.len() {
            return None;
        }
    }
    let mut sums = vec![([0.0; 2], 0.0); reps.len()];
    for (i, p) in pts.iter().enumerate() {
        let s = &mut sums[node_of[i]];
        s.0 = [s.0[0] + p[0], s.0[1] + p[1]];
        s.1 += 1.0;
    }
    let nodes: Vec<[f64; 2]> = sums.iter().map(|(s, k)| [s[0] / k, s[1] / k]).collect();
    let node = |v: u32| vs.binary_search(&v).ok().map(|i| node_of[i]);
    // segments: each flat's nodes on one line, consecutive ones joined
    let mut pairs: Vec<(usize, usize, usize)> = Vec::new();
    for (fi, f) in fl.iter().enumerate() {
        let mut ns: Vec<usize> = f.verts.iter().filter_map(|&v| node(v)).collect();
        ns.sort_unstable();
        ns.dedup();
        if ns.len() < 2 {
            return None;
        }
        let far = |from: usize| {
            ns.iter()
                .copied()
                .max_by(|&x, &y| d2(nodes[x], nodes[from]).total_cmp(&d2(nodes[y], nodes[from])))
                .unwrap_or(from)
        };
        let b = far(ns[0]);
        let a = far(b);
        if ns
            .iter()
            .any(|&q| off_line(nodes[a], nodes[b], nodes[q]) > tol)
        {
            return None;
        }
        let (pa, pb) = (nodes[a], nodes[b]);
        let t = |q: usize| {
            (nodes[q][0] - pa[0]) * (pb[0] - pa[0]) + (nodes[q][1] - pa[1]) * (pb[1] - pa[1])
        };
        ns.sort_by(|&x, &y| t(x).total_cmp(&t(y)).then(x.cmp(&y)));
        for w in ns.windows(2) {
            pairs.push((w[0].min(w[1]), w[0].max(w[1]), fi));
        }
    }
    pairs.sort_unstable();
    let mut segs: Vec<Seg> = Vec::new();
    for (a, b, fi) in pairs {
        match segs.last_mut() {
            Some(s) if s.a == a && s.b == b => {
                if s.flats.last() != Some(&fi) {
                    s.flats.push(fi);
                }
            }
            _ => segs.push(Seg {
                a,
                b,
                flats: vec![fi],
            }),
        }
    }
    // a chain: no node joins more than two others
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); nodes.len()];
    for (k, s) in segs.iter().enumerate() {
        adj[s.a].push(k);
        adj[s.b].push(k);
        if adj[s.a].len() > 2 || adj[s.b].len() > 2 {
            return None;
        }
    }
    let mut used = vec![false; segs.len()];
    let mut chains = Vec::new();
    let walk = |start: usize, used: &mut Vec<bool>| -> Chain {
        let mut ns = vec![start];
        let mut ss = Vec::new();
        let mut at = start;
        loop {
            let Some(&k) = adj[at].iter().find(|&&k| !used[k]) else {
                break;
            };
            used[k] = true;
            ss.push(k);
            at = if segs[k].a == at {
                segs[k].b
            } else {
                segs[k].a
            };
            if at == start {
                return Chain {
                    nodes: ns,
                    segs: ss,
                    closed: true,
                };
            }
            ns.push(at);
        }
        Chain {
            nodes: ns,
            segs: ss,
            closed: false,
        }
    };
    for n in 0..nodes.len() {
        if adj[n].len() == 1 && !used[adj[n][0]] {
            chains.push(walk(n, &mut used));
        }
    }
    for k in 0..segs.len() {
        if !used[k] {
            chains.push(walk(segs[k].a, &mut used));
        }
    }
    Some(Profile {
        node_of,
        nodes,
        segs,
        chains,
    })
}

/// An arc of a chain: its first segment's place, its segment count, its
/// circle.
pub(super) struct Arc {
    pub start: usize,
    pub len: usize,
    pub centre: [f64; 2],
    pub radius: f64,
}

/// The arcs of a chain (the module's rule), each a run of at least
/// [`MIN_ARC_CHORDS`] chords on one circle within `tol`, turning one way,
/// each chord under `max_turn` ([`CURVE_DIHEDRAL`] for a profile; a
/// helical sweep's section passes the start check's tessellation bound,
/// rung AK.6); longest first, none sharing a segment.
#[expect(
    clippy::cast_possible_wrap,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a chain's places, far below 2^31, wrapped round a closed chain"
)]
#[expect(
    clippy::too_many_lines,
    reason = "the runs grown, then taken longest first, then merged (rung AK.4), each reading the one before"
)]
pub(super) fn arcs(ch: &Chain, nodes: &[[f64; 2]], tol: f64, max_turn: f64) -> Vec<Arc> {
    let k = ch.segs.len() as i64;
    let nn = ch.nodes.len() as i64;
    if k < 2 {
        return Vec::new();
    }
    let at = |j: i64| -> Option<[f64; 2]> {
        if ch.closed {
            Some(nodes[ch.nodes[j.rem_euclid(nn) as usize]])
        } else if (0..nn).contains(&j) {
            Some(nodes[ch.nodes[j as usize]])
        } else {
            None
        }
    };
    // the turn's sense at node j, 0 when it is on its neighbours' line
    let turn = |j: i64| -> i8 {
        match (at(j - 1), at(j), at(j + 1)) {
            (Some(a), Some(b), Some(c)) if off_line(a, c, b) > tol => {
                if cross2(a, b, c) > 0.0 {
                    1
                } else {
                    -1
                }
            }
            _ => 0,
        }
    };
    let fits = |s: i64, e: i64| -> Option<([f64; 2], f64)> {
        let pts: Vec<[f64; 2]> = (s..=e + 1).filter_map(at).collect();
        let (c, r, res) = circle_res(&pts)?;
        (res <= tol).then_some((c, r))
    };
    let mut runs: Vec<(usize, i64, i64)> = Vec::new();
    let mut covered = vec![false; k as usize];
    let last = if ch.closed { k } else { k - 1 };
    for j in 0..last {
        if covered[j as usize] && covered[((j + 1) % k) as usize] {
            continue;
        }
        let sgn = turn(j + 1);
        if sgn == 0 || fits(j, j + 1).is_none() {
            continue;
        }
        let (mut s, mut e) = (j, j + 1);
        while e - s + 1 < k
            && (ch.closed || e + 1 < k)
            && turn(e + 1) == sgn
            && fits(s, e + 1).is_some()
        {
            e += 1;
        }
        while e - s + 1 < k && (ch.closed || s > 0) && turn(s) == sgn && fits(s - 1, e).is_some() {
            s -= 1;
        }
        for q in s..=e {
            covered[q.rem_euclid(k) as usize] = true;
        }
        runs.push(((e - s + 1) as usize, s, e));
    }
    runs.sort_by(|x, y| y.0.cmp(&x.0).then(x.1.cmp(&y.1)));
    let mut taken = vec![false; k as usize];
    let mut found: Vec<(i64, i64, i8)> = Vec::new();
    for (len, s, e) in runs {
        if len < MIN_ARC_CHORDS || (s..=e).any(|q| taken[q.rem_euclid(k) as usize]) {
            continue;
        }
        let Some((_, r)) = fits(s, e) else { continue };
        // each chord under the angular deflection: a curve's, not a face's
        let chords_ok = (s..=e).all(|q| match (at(q), at(q + 1)) {
            (Some(a), Some(b)) => 2.0 * (d2(a, b) / (2.0 * r)).min(1.0).asin() < max_turn,
            _ => false,
        });
        if !chords_ok {
            continue;
        }
        for q in s..=e {
            taken[q.rem_euclid(k) as usize] = true;
        }
        found.push((s, e, turn(s + 1)));
    }
    // two arcs turning one way whose nodes, the lines between them
    // included, lie on one circle are one arc (rung AK.4, AK.3's third
    // verifier's note 4): a fine arc's run breaks wherever a node's turn
    // over its two neighbours, about r delta^2 / 2, falls within the
    // tolerance (a fillet of 512 chords split into 34 short fillets), and
    // the circle through the whole is the region-growing merge's model
    // test (Rabbani et al. 2006), the one `fits` holds each run to; only
    // arcs are merged, so a straight run is never one
    found.sort_by_key(|a| a.0.rem_euclid(k));
    let chords_ok = |s: i64, e: i64, r: f64| {
        (s..=e).all(|q| match (at(q), at(q + 1)) {
            (Some(a), Some(b)) => 2.0 * (d2(a, b) / (2.0 * r)).min(1.0).asin() < max_turn,
            _ => false,
        })
    };
    let mut merged: Vec<(i64, i64, i8)> = Vec::new();
    for (s, e, sgn) in found {
        let (s, e) = (s.rem_euclid(k), s.rem_euclid(k) + (e - s));
        if let Some(last) = merged.last_mut()
            && last.2 == sgn
            && s > last.1
            && fits(last.0, e).is_some_and(|(_, r)| chords_ok(last.0, e, r))
        {
            last.1 = e;
            continue;
        }
        merged.push((s, e, sgn));
    }
    // round a closed chain: the last and the first
    if ch.closed && merged.len() > 1 {
        let (first, last) = (merged[0], merged[merged.len() - 1]);
        let e = first.1 + k;
        if last.2 == first.2
            && e - last.0 < k
            && fits(last.0, e).is_some_and(|(_, r)| chords_ok(last.0, e, r))
        {
            merged.remove(0);
            if let Some(l) = merged.last_mut() {
                l.1 = e;
            }
        }
    }
    merged
        .into_iter()
        .filter_map(|(s, e, _)| {
            let (c, r) = fits(s, e)?;
            Some(Arc {
                start: s.rem_euclid(k) as usize,
                len: (e - s + 1) as usize,
                centre: c,
                radius: r,
            })
        })
        .collect()
}

/// A region decomposed into the pieces of its profile, or None when it has
/// no profile (`flat_of`: each facet's flat; `tol`: the vertex tolerance).
pub(super) fn decompose(m: &Mesh, facets: &[u32], flat_of: &[u32], tol: f64) -> Option<Vec<Piece>> {
    let fl = flats(m, facets, flat_of);
    if fl.len() < 2 {
        return None;
    }
    let vs = m.vertices_of(facets);
    // an extrusion: its direction the normals' least eigenvector
    let mut sc = [[0.0; 3]; 3];
    for &f in facets {
        let (n, a) = (m.n[f as usize], m.a2[f as usize]);
        for i in 0..3 {
            for j in 0..3 {
                sc[i][j] += a * n[i] * n[j];
            }
        }
    }
    let d = least_eigenvector(sc);
    #[expect(clippy::cast_precision_loss, reason = "a vertex count, below 2^53")]
    let o = scale(
        1.0 / vs.len() as f64,
        vs.iter().fold([0.0; 3], |acc, &i| add(acc, m.vtx(i))),
    );
    let e1 = default_ref(d);
    let section = Frame::Section {
        o,
        e1,
        e2: cross(d, e1),
    };
    if let Some(p) = profile(m, &fl, &vs, section, tol) {
        return pieces(m, &fl, &vs, section, &p, tol);
    }
    let (point, axis) = revolution_axis(&fl)?;
    let frame = Frame::Revolution { point, axis };
    let p = profile(m, &fl, &vs, frame, tol)?;
    pieces(m, &fl, &vs, frame, &p, tol)
}

/// What an element of the profile is: an arc (its index) or a line.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Element {
    Arc(usize),
    Line(usize),
    Free(usize),
}

/// The pieces of a profile: a piece an arc or a run of collinear lines,
/// its facets its flats'.
fn pieces(
    m: &Mesh,
    fl: &[Flat],
    vs: &[u32],
    frame: Frame,
    p: &Profile,
    tol: f64,
) -> Option<Vec<Piece>> {
    let mut elem: Vec<Option<Element>> = vec![None; p.segs.len()];
    let mut all_arcs: Vec<(Arc, bool)> = Vec::new();
    let (mut lines, mut free) = (0, 0);
    for ch in &p.chains {
        let k = ch.segs.len();
        for a in arcs(ch, &p.nodes, tol, CURVE_DIHEDRAL) {
            let whole = ch.closed && a.len == k;
            for q in 0..a.len {
                elem[ch.segs[(a.start + q) % k]] = Some(Element::Arc(all_arcs.len()));
            }
            all_arcs.push((a, whole));
        }
        // the rest: each run of segments off the arcs, split into lines
        // where it turns; a run that turns through MIN_ARC_CHORDS or more
        // lines between its bends (chords meeting at smooth bends with no
        // arc through them) is a freeform curve's chords, no face
        let node_at = |j: usize| p.nodes[ch.nodes[j % ch.nodes.len()]];
        let mut j = 0;
        while j < k {
            if elem[ch.segs[j]].is_some() {
                j += 1;
                continue;
            }
            let mut e = j;
            while e + 1 < k && elem[ch.segs[e + 1]].is_none() {
                e += 1;
            }
            let bends: Vec<usize> = (j + 1..=e)
                .filter(|&q| off_line(node_at(q - 1), node_at(q + 1), node_at(q)) > tol)
                .collect();
            // the lines between two bends are a curve's chords only when
            // there are MIN_ARC_CHORDS of them (rung AK.3's second attempt:
            // a face meeting one chord, or two chords between two faces,
            // is no evidence of a curve, the constant's rule, and stays
            // faces, split at each bend)
            if bends.len() > MIN_ARC_CHORDS {
                free += 1;
                for q in j..=e {
                    elem[ch.segs[q]] = Some(Element::Free(free - 1));
                }
            } else {
                let mut from = j;
                for to in bends.iter().copied().chain([e + 1]) {
                    lines += 1;
                    for q in from..to {
                        elem[ch.segs[q]] = Some(Element::Line(lines - 1));
                    }
                    from = to;
                }
            }
            j = e + 1;
        }
    }
    // each flat's element: one for all its segments
    let mut flat_elem: Vec<Option<Element>> = vec![None; fl.len()];
    for (si, s) in p.segs.iter().enumerate() {
        let e = elem[si]?;
        for &fi in &s.flats {
            match flat_elem[fi] {
                None => flat_elem[fi] = Some(e),
                Some(x) if x == e => {}
                Some(_) => return None,
            }
        }
    }
    let mut keys: Vec<Element> = flat_elem.iter().flatten().copied().collect();
    keys.sort_unstable_by_key(|e| match e {
        Element::Arc(i) => (0, *i),
        Element::Line(i) => (1, *i),
        Element::Free(i) => (2, *i),
    });
    keys.dedup();
    let mut out = Vec::new();
    for key in keys {
        let members: Vec<usize> = (0..fl.len())
            .filter(|&i| flat_elem[i] == Some(key))
            .collect();
        let mut facets: Vec<u32> = members
            .iter()
            .flat_map(|&i| fl[i].facets.iter().copied())
            .collect();
        facets.sort_unstable();
        let kind = match (key, frame) {
            (Element::Line(_), _) => Kind::Line,
            (Element::Free(_), _) => Kind::Unfit(
                "flats bending smoothly on no circle (a freeform curve's chords: no guide kind \
                 names one)"
                    .into(),
            ),
            (Element::Arc(_), Frame::Section { .. }) => Kind::Arc,
            (Element::Arc(ai), Frame::Revolution { point, axis }) => {
                let (arc, whole) = &all_arcs[ai];
                torus(
                    m,
                    fl,
                    &members,
                    vs,
                    p,
                    frame,
                    (point, axis),
                    arc,
                    *whole,
                    &facets,
                )
            }
        };
        out.push(Piece { facets, kind });
    }
    out.sort_by_key(|pc| pc.facets.first().copied());
    Some(out)
}

/// A surface of revolution's arc as a torus, or why it is none (a concave
/// blend, a sphere).
#[expect(
    clippy::too_many_arguments,
    reason = "the profile's parts the torus reads, each named"
)]
fn torus(
    m: &Mesh,
    fl: &[Flat],
    members: &[usize],
    vs: &[u32],
    p: &Profile,
    frame: Frame,
    (point, axis): (V3, V3),
    arc: &Arc,
    whole: bool,
    facets: &[u32],
) -> Kind {
    let (c, r) = (arc.centre, arc.radius);
    // convex: the flats' normals point away from the arc's centre
    let out: f64 = members
        .iter()
        .map(|&i| {
            let f = &fl[i];
            let n2 = frame.normal(f.normal, f.centroid);
            let q = frame.map(f.centroid);
            f.area * (n2[0] * (q[0] - c[0]) + n2[1] * (q[1] - c[1]))
        })
        .sum();
    if out <= 0.0 {
        return Kind::Unfit("a concave blend about an axis (no guide kind names one)".into());
    }
    if c[0] <= r {
        return Kind::Unfit(format!(
            "a round about an axis whose centre is {:.3e} m from it, within its radius {r:.3e} m \
             (a sphere or a spindle: no guide kind names one)",
            c[0]
        ));
    }
    let node = |v: u32| vs.binary_search(&v).ok().map(|i| p.node_of[i]);
    let mut b: Vec<f64> = Vec::new();
    let mut sag: f64 = 0.0;
    let mut residual: f64 = 0.0;
    let mut ring_step: f64 = 0.0;
    let fv = m.vertices_of(facets);
    for &v in &fv {
        let q = frame.map(m.vtx(v));
        residual = residual.max((d2(q, c) - r).abs());
        if let Some(n) = node(v) {
            let nq = p.nodes[n];
            b.push((nq[1] - c[1]).atan2(nq[0] - c[0]));
        }
    }
    b.sort_by(f64::total_cmp);
    b.dedup_by(|x, y| (*x - *y).abs() <= f64::EPSILON);
    // the arc's chords
    for w in b.windows(2) {
        let theta = w[1] - w[0];
        if theta < CURVE_DIHEDRAL {
            sag = sag.max(r * (1.0 - (theta / 2.0).cos()));
        }
    }
    // its ring chords: mesh edges whose ends are one node
    for &f in facets {
        let t = m.f[f as usize];
        for k in 0..3 {
            let (u, v) = (t[k], t[(k + 1) % 3]);
            if node(u).is_some() && node(u) == node(v) {
                let (du, dv) = (
                    radial(sub(m.vtx(u), point), axis),
                    radial(sub(m.vtx(v), point), axis),
                );
                let phi = norm(cross(du, dv)).atan2(dot(du, dv));
                ring_step = ring_step.max(phi);
                sag = sag.max(norm(du).max(norm(dv)) * (1.0 - (phi / 2.0).cos()));
            }
        }
    }
    let b = if whole { None } else { range_of(&mut b, 0.0) };
    Kind::Torus(Torus {
        point: add(point, scale(c[1], axis)),
        axis,
        radius_major: c[0],
        radius_minor: r,
        b,
        residual,
        sag,
        ring_step,
    })
}
