//! Two meshes overlapping (rung AN.12, 2.0.0's item 5): the design
//! check's `interference` class asks, at a pose, whether two bodies' parts
//! pass into each other, and how deep.
//!
//! **The triangle test** ([`tri_tri`]) is Moller's (1997): each triangle's
//! vertices' signed distances to the other's plane reject a pair wholly on
//! one side; otherwise each triangle cuts the other's plane along the two
//! planes' common line, and the triangles meet where the two cut intervals
//! on that line overlap.  Every sign and the overlap are read against an
//! `eps` (the design check passes the scene's `mesh_deflection`, else its
//! 1 um touch tolerance), so a pair is [`TriContact::Apart`],
//! [`TriContact::Touch`] or [`TriContact::Cross`], and only a crossing - each
//! triangle straddling the other's plane by more than `eps`, the cuts
//! overlapping by more than `eps` - is an overlap.  Two faces flat on each
//! other (coplanar within `eps`), an edge lying on a face, two faces meeting
//! at an edge: those touch, which parts at rest on each other do.
//!
//! **The meshes** ([`overlap`]) are walked together, each by its own
//! bounding-volume hierarchy (`MeshQuery`'s, built once): a pair of nodes is
//! skipped when their boxes are more than `eps` apart, the second mesh's
//! box taken into the first's frame as the box of its eight turned corners
//! (larger than the turned box, so it only adds pairs to test).  The walk
//! stops at the first crossing.  With none, one mesh may still lie wholly
//! inside the other (no surface crosses): one vertex of each is tested.
//!
//! **The depth** is the largest penetration of a vertex of one mesh into
//! the other: inside by [`MeshQuery::contains`] (the ray's parity), how far
//! by [`MeshQuery::nearest`] (the distance to the nearest face).  Its limit:
//! where no vertex is inside (two thin shells, or two long faces, passing
//! through each other between their vertices) the crossing is found but
//! its depth is not measured, and the depth found is never more than the
//! overlap's true depth.

use crate::mesh::{MeshQuery, NodeKids, closest_on_triangle, segment_triangle};
use crate::num::{V3, add, cross, dot, norm, rowmat, scale, sub};
use crate::pose::Pose;

/// How two triangles meet ([`tri_tri`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TriContact {
    /// More than `eps` apart.
    Apart,
    /// Within `eps` of each other but not crossing: an edge on a face, two
    /// faces flat on each other, a vertex on a face.
    Touch,
    /// Each passes through the other by more than `eps`.
    Cross,
}

/// The side of a plane a signed distance is on, `eps` its band.
fn side(d: f64, eps: f64) -> i8 {
    if d > eps {
        1
    } else if d < -eps {
        -1
    } else {
        0
    }
}

/// A triangle's unit normal (None for a degenerate one: no plane).
fn normal(t: &[V3; 3]) -> Option<V3> {
    let n = cross(sub(t[1], t[0]), sub(t[2], t[0]));
    let l = norm(n);
    (l > 0.0 && l.is_finite()).then(|| scale(1.0 / l, n))
}

/// The squared distance between the segments p0p1 and q0q1 (Ericson's
/// "Real-Time Collision Detection", 5.1.9), clamped to both.
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the method it implements, as Ericson names them"
)]
fn seg_seg2(p0: V3, p1: V3, q0: V3, q1: V3) -> f64 {
    let (d1, d2, r) = (sub(p1, p0), sub(q1, q0), sub(p0, q0));
    let (a, e, f) = (dot(d1, d1), dot(d2, d2), dot(d2, r));
    let (s, t) = if a <= f64::MIN_POSITIVE && e <= f64::MIN_POSITIVE {
        (0.0, 0.0)
    } else if a <= f64::MIN_POSITIVE {
        (0.0, (f / e).clamp(0.0, 1.0))
    } else {
        let c = dot(d1, r);
        if e <= f64::MIN_POSITIVE {
            ((-c / a).clamp(0.0, 1.0), 0.0)
        } else {
            let b = dot(d1, d2);
            let den = a * e - b * b;
            let mut s = if den > 0.0 {
                ((b * f - c * e) / den).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let mut t = (b * s + f) / e;
            if t < 0.0 {
                t = 0.0;
                s = (-c / a).clamp(0.0, 1.0);
            } else if t > 1.0 {
                t = 1.0;
                s = ((b - c) / a).clamp(0.0, 1.0);
            }
            (s, t)
        }
    };
    let d = sub(add(p0, scale(s, d1)), add(q0, scale(t, d2)));
    dot(d, d)
}

/// The distance between two triangles that do not cross: 0 when an edge of
/// one passes through the other, else the least of the vertices' distances
/// to the other triangle and the edges' distances to each other.
fn tri_dist(a: &[V3; 3], b: &[V3; 3]) -> f64 {
    let edges = [(0, 1), (1, 2), (2, 0)];
    for (s, t) in [(a, b), (b, a)] {
        for &(i, j) in &edges {
            if segment_triangle(s[i], sub(s[j], s[i]), t, 1e-12).is_some() {
                return 0.0;
            }
        }
    }
    let mut d2 = f64::INFINITY;
    for (s, t) in [(a, b), (b, a)] {
        for &p in s {
            let (c, _) = closest_on_triangle(p, t[0], t[1], t[2]);
            let v = sub(p, c);
            d2 = d2.min(dot(v, v));
        }
    }
    for &(i, j) in &edges {
        for &(k, l) in &edges {
            d2 = d2.min(seg_seg2(a[i], a[j], b[k], b[l]));
        }
    }
    d2.sqrt()
}

/// Where triangle t, its vertices' signed distances d to a plane, cuts that
/// plane, as an interval along the unit direction `l`: the crossings of
/// the edges whose ends lie on opposite sides, and the vertices within
/// `eps` of it.
fn cut(t: &[V3; 3], d: [f64; 3], l: V3, eps: f64) -> (f64, f64) {
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    let mut put = |p: V3| {
        let s = dot(p, l);
        lo = lo.min(s);
        hi = hi.max(s);
    };
    for (i, j) in [(0, 1), (1, 2), (2, 0)] {
        if d[i] * d[j] < 0.0 {
            put(add(t[i], scale(d[i] / (d[i] - d[j]), sub(t[j], t[i]))));
        }
    }
    for k in 0..3 {
        if d[k].abs() <= eps {
            put(t[k]);
        }
    }
    (lo, hi)
}

/// Whether two triangles cross, touch or are apart, `eps` the band within
/// which a distance is 0 (module docs).
#[must_use]
pub fn tri_tri(a: &[V3; 3], b: &[V3; 3], eps: f64) -> TriContact {
    let near = |a: &[V3; 3], b: &[V3; 3]| {
        if tri_dist(a, b) <= eps {
            TriContact::Touch
        } else {
            TriContact::Apart
        }
    };
    let (Some(na), Some(nb)) = (normal(a), normal(b)) else {
        // a degenerate face has no inside to pass through
        return near(a, b);
    };
    let da: [f64; 3] = std::array::from_fn(|k| dot(nb, sub(a[k], b[0])));
    let db: [f64; 3] = std::array::from_fn(|k| dot(na, sub(b[k], a[0])));
    let sa = da.map(|d| side(d, eps));
    let sb = db.map(|d| side(d, eps));
    let apart = |s: [i8; 3]| s.iter().all(|&x| x > 0) || s.iter().all(|&x| x < 0);
    if apart(sa) || apart(sb) {
        return TriContact::Apart;
    }
    let straddles = |s: [i8; 3]| s.contains(&1) && s.contains(&-1);
    if !(straddles(sa) && straddles(sb)) {
        // on one side, touching at most: a vertex or an edge on the other's
        // plane, or the two coplanar
        return near(a, b);
    }
    let l = cross(na, nb);
    let ll = norm(l);
    if ll <= f64::EPSILON {
        return near(a, b);
    }
    let l = scale(1.0 / ll, l);
    let (a0, a1) = cut(a, da, l, eps);
    let (b0, b1) = cut(b, db, l, eps);
    let over = a1.min(b1) - a0.max(b0);
    if over > eps {
        TriContact::Cross
    } else if over >= -eps {
        TriContact::Touch
    } else {
        TriContact::Apart
    }
}

/// The deepest vertex of an overlap ([`Overlap::deepest`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Deepest {
    /// Whether it is the second mesh's vertex (inside the first), not the
    /// first's (inside the second).
    pub of_b: bool,
    /// Its index in its mesh's vertices.
    pub vertex: usize,
    /// It, in its own mesh's frame.
    pub point: V3,
    /// How far inside the other mesh it is (m).
    pub depth: f64,
}

/// Two meshes overlapping at a pose ([`overlap`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Overlap {
    /// The first crossing found: a face of the first mesh and one of the
    /// second.  None when one mesh lies wholly inside the other.
    pub crossing: Option<(u32, u32)>,
    /// The deepest vertex of either mesh inside the other, by more than
    /// `eps`; None where no vertex is (the module's limit).
    pub deepest: Option<Deepest>,
}

impl Overlap {
    /// The overlap's depth as measured: the deepest vertex's, 0 where none
    /// is inside.
    #[must_use]
    pub fn depth(&self) -> f64 {
        self.deepest.map_or(0.0, |d| d.depth)
    }
}

/// The box (lo, hi) of the eight corners of the box (lo, hi) turned by
/// `pose` (padded by nothing: every corner is in it).
fn turned_box(lo: V3, hi: V3, pose: &Pose) -> (V3, V3) {
    let mut blo = [f64::INFINITY; 3];
    let mut bhi = [f64::NEG_INFINITY; 3];
    for c in 0..8 {
        let x = std::array::from_fn(|k| if c >> k & 1 == 0 { lo[k] } else { hi[k] });
        let p = pose.point(x);
        for k in 0..3 {
            blo[k] = blo[k].min(p[k]);
            bhi[k] = bhi[k].max(p[k]);
        }
    }
    (blo, bhi)
}

/// Whether two boxes are within `pad` of each other on every axis.
fn boxes_meet(alo: V3, ahi: V3, blo: V3, bhi: V3, pad: f64) -> bool {
    (0..3).all(|k| alo[k] <= bhi[k] + pad && blo[k] <= ahi[k] + pad)
}

/// Whether p is in the box (lo, hi) grown by `pad`.
fn in_box(p: V3, (lo, hi): (V3, V3), pad: f64) -> bool {
    (0..3).all(|k| p[k] >= lo[k] - pad && p[k] <= hi[k] + pad)
}

/// A box's diagonal.
fn diag((lo, hi): (V3, V3)) -> f64 {
    norm(sub(hi, lo))
}

/// The first crossing of a face of `a` and one of `b`, `b`'s faces turned
/// into `a`'s frame by `b_in_a` (the module's dual descent).
fn first_crossing(a: &MeshQuery, b: &MeshQuery, b_in_a: &Pose, eps: f64) -> Option<(u32, u32)> {
    let turned = |f: u32| -> [V3; 3] { b.tri[f as usize].map(|v| b_in_a.point(v)) };
    let mut stack = vec![(0u32, 0u32)];
    while let Some((i, j)) = stack.pop() {
        let (Some((alo, ahi, ak)), Some((blo, bhi, bk))) = (a.node(i), b.node(j)) else {
            continue;
        };
        let (tlo, thi) = turned_box(blo, bhi, b_in_a);
        if !boxes_meet(alo, ahi, tlo, thi, eps) {
            continue;
        }
        match (ak, bk) {
            (NodeKids::Faces(fa), NodeKids::Faces(fb)) => {
                for &g in fb {
                    let tb = turned(g);
                    let glo = std::array::from_fn(|k| tb[0][k].min(tb[1][k]).min(tb[2][k]));
                    let ghi = std::array::from_fn(|k| tb[0][k].max(tb[1][k]).max(tb[2][k]));
                    for &f in fa {
                        let (flo, fhi) = (a.lo[f as usize], a.hi[f as usize]);
                        if boxes_meet(flo, fhi, glo, ghi, eps)
                            && tri_tri(&a.tri[f as usize], &tb, eps) == TriContact::Cross
                        {
                            return Some((f, g));
                        }
                    }
                }
            }
            (NodeKids::Inner(l, r), NodeKids::Faces(_)) => {
                stack.push((r, j));
                stack.push((l, j));
            }
            (NodeKids::Faces(_), NodeKids::Inner(l, r)) => {
                stack.push((i, r));
                stack.push((i, l));
            }
            (NodeKids::Inner(al, ar), NodeKids::Inner(bl, br)) => {
                // the larger node is split first (the usual dual descent)
                if diag((alo, ahi)) >= diag((tlo, thi)) {
                    stack.push((ar, j));
                    stack.push((al, j));
                } else {
                    stack.push((i, br));
                    stack.push((i, bl));
                }
            }
        }
    }
    None
}

/// The deepest of `pts` (vertices of one mesh, in `inside`'s frame) inside
/// the mesh `inside` by more than `eps`: (its index in `idx`'s order, its
/// depth).
fn deepest_of(inside: &MeshQuery, pts: &[V3], eps: f64) -> Option<(usize, f64)> {
    if pts.is_empty() {
        return None;
    }
    let reach = diag(inside.bbox);
    let mut best: Option<(usize, f64)> = None;
    for (k, ins) in inside.contains(pts).into_iter().enumerate() {
        if !ins {
            continue;
        }
        let depth = inside.nearest(pts[k], reach).sd.abs();
        if depth > eps && best.is_none_or(|(_, d)| depth > d) {
            best = Some((k, depth));
        }
    }
    best
}

/// The deepest vertex of `a` inside `b`, or of `b` inside `a` (by more
/// than `eps`; the larger), `b_in_a` taking `b`'s frame into `a`'s.
fn deepest(a: &MeshQuery, b: &MeshQuery, b_in_a: &Pose, eps: f64) -> Option<Deepest> {
    let b_box = turned_box(b.bbox.0, b.bbox.1, b_in_a);
    // a's vertices in b's box (in a's frame), taken into b's frame
    let (ia, pa): (Vec<usize>, Vec<V3>) = a
        .vertices
        .iter()
        .enumerate()
        .filter(|(_, v)| in_box(**v, b_box, eps))
        .map(|(k, v)| (k, rowmat(sub(*v, b_in_a.p), &b_in_a.r)))
        .unzip();
    // b's vertices taken into a's frame, those in a's box
    let (ib, pb): (Vec<usize>, Vec<V3>) = b
        .vertices
        .iter()
        .enumerate()
        .map(|(k, v)| (k, b_in_a.point(*v)))
        .filter(|(_, p)| in_box(*p, a.bbox, eps))
        .unzip();
    let da = deepest_of(b, &pa, eps).map(|(k, d)| Deepest {
        of_b: false,
        vertex: ia[k],
        point: a.vertices[ia[k]],
        depth: d,
    });
    let db = deepest_of(a, &pb, eps).map(|(k, d)| Deepest {
        of_b: true,
        vertex: ib[k],
        point: b.vertices[ib[k]],
        depth: d,
    });
    match (da, db) {
        (Some(x), Some(y)) => Some(if y.depth > x.depth { y } else { x }),
        (x, y) => x.or(y),
    }
}

/// Whether one vertex of `a` is inside `b` by more than `eps` (`b_in_a`
/// taking `b`'s frame into `a`'s): with no crossing, all of `a` is then.
fn one_inside(a: &MeshQuery, b: &MeshQuery, b_in_a: &Pose, eps: f64) -> bool {
    let Some(&v) = a.vertices.first() else {
        return false;
    };
    let p = rowmat(sub(v, b_in_a.p), &b_in_a.r);
    if !in_box(p, b.bbox, 0.0) {
        return false;
    }
    deepest_of(b, &[p], eps).is_some()
}

/// The inverse of a pose: `a`'s frame into `b`'s, given `b`'s into `a`'s.
fn inverse(p: &Pose) -> Pose {
    let r: crate::num::M3 = std::array::from_fn(|i| std::array::from_fn(|j| p.r[j][i]));
    Pose {
        p: scale(-1.0, rowmat(p.p, &p.r)),
        r,
    }
}

/// Whether the meshes `a` and `b` overlap, `b_in_a` taking `b`'s frame
/// into `a`'s, `eps` the band within which they only touch (module docs):
/// None when they do not; else the first crossing found and the deepest
/// vertex inside the other.
#[must_use]
pub fn overlap(a: &MeshQuery, b: &MeshQuery, b_in_a: &Pose, eps: f64) -> Option<Overlap> {
    let b_box = turned_box(b.bbox.0, b.bbox.1, b_in_a);
    if a.faces.is_empty()
        || b.faces.is_empty()
        || !boxes_meet(a.bbox.0, a.bbox.1, b_box.0, b_box.1, eps)
    {
        return None;
    }
    let crossing = first_crossing(a, b, b_in_a, eps);
    if crossing.is_none()
        && !one_inside(a, b, b_in_a, eps)
        && !one_inside(b, a, &inverse(b_in_a), eps)
    {
        return None;
    }
    Some(Overlap {
        crossing,
        deepest: deepest(a, b, b_in_a, eps),
    })
}

#[cfg(test)]
mod tests {
    use super::{TriContact, overlap, tri_tri};
    use crate::mesh::MeshQuery;
    use crate::num::V3;
    use crate::pose::Pose;

    const EPS: f64 = 1e-9;
    const I: [[f64; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

    /// A unit right triangle in z = 0.
    fn base() -> [V3; 3] {
        [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]
    }

    /// Rung AN.12: the four ways two triangles meet, each also with the
    /// triangles swapped (the test is symmetric).
    #[test]
    fn two_triangles_cross_touch_or_are_apart() {
        let a = base();
        let cases: [(&str, [V3; 3], TriContact); 7] = [
            // a vertical triangle through the base's interior
            (
                "crossing",
                [[0.2, 0.2, -0.5], [0.2, 0.2, 0.5], [0.3, 0.25, 0.5]],
                TriContact::Cross,
            ),
            // a vertical triangle standing on the base, its edge on the base's face
            (
                "an edge on the face",
                [[0.1, 0.2, 0.0], [0.4, 0.2, 0.0], [0.25, 0.2, 0.5]],
                TriContact::Touch,
            ),
            // a triangle sharing the base's edge from (0,0) to (1,0), folded up
            (
                "a shared edge",
                [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.5, -0.5, 0.5]],
                TriContact::Touch,
            ),
            // above the base, every vertex 1e-3 over it
            (
                "disjoint",
                [[0.2, 0.2, 1e-3], [0.6, 0.2, 1e-3], [0.2, 0.6, 0.2]],
                TriContact::Apart,
            ),
            // beside the base, straddling its plane but not meeting it
            (
                "disjoint, across its plane",
                [[2.0, 2.0, -0.5], [2.0, 2.0, 0.5], [2.5, 2.0, 0.0]],
                TriContact::Apart,
            ),
            // in the base's plane, overlapping it: flat on each other, a touch
            (
                "coplanar, overlapping",
                [[0.2, 0.2, 0.0], [1.0, 0.2, 0.0], [0.2, 1.0, 0.0]],
                TriContact::Touch,
            ),
            // in the base's plane, beside it
            (
                "coplanar, apart",
                [[2.0, 0.0, 0.0], [3.0, 0.0, 0.0], [2.0, 1.0, 0.0]],
                TriContact::Apart,
            ),
        ];
        for (name, b, want) in cases {
            assert_eq!(tri_tri(&a, &b, EPS), want, "{name}");
            assert_eq!(tri_tri(&b, &a, EPS), want, "{name}, swapped");
        }
        // within eps: a triangle through the base by less than eps only touches it
        let shallow = [[0.2, 0.2, -0.5 * EPS], [0.4, 0.2, 0.5], [0.2, 0.4, 0.5]];
        assert_eq!(tri_tri(&a, &shallow, EPS), TriContact::Touch);
        assert_eq!(tri_tri(&a, &shallow, 0.0), TriContact::Cross);
    }

    /// A box mesh of half-sizes h about c (12 faces, wound outward).
    fn cube(c: V3, h: V3) -> MeshQuery {
        let v: Vec<V3> = (0..8)
            .map(|k: usize| {
                std::array::from_fn(|i| c[i] + if k >> i & 1 == 0 { -h[i] } else { h[i] })
            })
            .collect();
        let f = vec![
            [0, 2, 1],
            [1, 2, 3],
            [4, 5, 6],
            [5, 7, 6],
            [0, 1, 4],
            [1, 5, 4],
            [2, 6, 3],
            [3, 6, 7],
            [0, 4, 2],
            [2, 4, 6],
            [1, 3, 5],
            [3, 7, 5],
        ];
        MeshQuery::new(v, f)
    }

    fn at(p: V3) -> Pose {
        Pose { r: I, p }
    }

    /// Rung AN.12: two cubes overlapping by a known depth, touching
    /// face to face, apart, and one inside the other.
    #[test]
    #[expect(
        clippy::many_single_char_names,
        reason = "the two meshes a and b, the overlap o, its deepest vertex d and a pose q"
    )]
    fn two_meshes_overlap_by_their_deepest_vertex() {
        let a = cube([0.0; 3], [1.0; 3]);
        let b = cube([0.0; 3], [0.5; 3]);
        // b's face pushed 0.2 into a's: b centred at (1.3, 0, 0) puts its four
        // corners at x = 0.8 inside a, 0.2 from a's face at x = 1, and none of a's
        // corners inside b
        let o = overlap(&a, &b, &at([1.3, 0.0, 0.0]), EPS).unwrap();
        assert!(o.crossing.is_some());
        let d = o.deepest.unwrap();
        assert!(d.of_b && (d.depth - 0.2).abs() < 1e-12, "{d:?}");
        // and the other way round, the large cube given second: the small one's
        // vertex, now the first mesh's
        let o = overlap(&b, &a, &at([-1.3, 0.0, 0.0]), EPS).unwrap();
        let d = o.deepest.unwrap();
        assert!(!d.of_b && (d.depth - 0.2).abs() < 1e-12, "{d:?}");
        // face to face: b's face on a's at x = 1
        assert!(overlap(&a, &b, &at([1.5, 0.0, 0.0]), EPS).is_none());
        // apart by 1 mm
        assert!(overlap(&a, &b, &at([1.501, 0.0, 0.0]), EPS).is_none());
        // b wholly inside a: no face crosses, every vertex 0.5 deep
        let o = overlap(&a, &b, &at([0.0; 3]), EPS).unwrap();
        assert!(o.crossing.is_none());
        assert!((o.depth() - 0.5).abs() < 1e-12, "{o:?}");
        let o = overlap(&b, &a, &at([0.0; 3]), EPS).unwrap();
        assert!((o.depth() - 0.5).abs() < 1e-12, "{o:?}");
        // turned: b about z by a quarter turn, its centre 1.3 along x; its
        // face at x = 0.8 is 0.2 inside a's face at x = 1
        let q = Pose {
            r: [[0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]],
            p: [1.3, 0.0, 0.0],
        };
        let o = overlap(&a, &b, &q, EPS).unwrap();
        assert!((o.depth() - 0.2).abs() < 1e-12, "{o:?}");
    }

    /// Rung AN.12, the module's limit: a thin plate through a thin plate
    /// as a cross, no vertex of either inside the other, is found by its
    /// crossing faces with its depth unmeasured.
    #[test]
    fn two_thin_shells_crossing_have_no_depth() {
        let a = cube([0.0; 3], [1.0, 1.0, 0.01]);
        let b = cube([0.0; 3], [0.01, 1.0, 1.0]);
        let o = overlap(&a, &b, &at([0.0; 3]), EPS).unwrap();
        assert!(o.crossing.is_some());
        assert!(o.deepest.is_none(), "{o:?}");
        assert!(o.depth() == 0.0);
    }
}
