//! A body's `shape` from its fitted patches (rung AK.7 of 1.25.0, the
//! batch's decision "a body's `shape` from the fitter"): where the whole
//! mesh is one cylinder (one `cylinder` patch and two full discs of its
//! radius at its ends) or one box (six rectangles, pairwise parallel or
//! perpendicular, each a whole face of their box), the solid the scene's
//! `bodies[].shape` draws, its sizes and its offset derived from the
//! patches.
//!
//! Recognised, never bounded: the ROS tools that put a primitive on a
//! link's mesh (a bounding box, a bounding cylinder) give one for any
//! part, and a bracket's bounding box drawn in its place would be a lie;
//! here, as in CAD primitive recognition (a B-rep whose faces are a
//! cylindrical face and two discs closing it is a cylinder), a shape is
//! offered only when every facet of the mesh is in the recognised patches
//! and each patch closes the solid where it should: a disc's centre at an
//! end of the axis, a rectangle's four corners at the box's corners.
//!
//! Those tests bound where the facets lie, not that they cover: a lone
//! triangle's least rectangle is its whole face (AK.7 attempt 2's
//! verifier: a box missing a triangle, a cylinder missing a side facet,
//! each offered whole).  So the mesh must also be closed ([`Cover`]): a
//! closed surface lying within a solid's boundary, which is a topological
//! sphere, is either empty or the whole boundary, as a B-rep's closed shell
//! is in CAD's recognition.

use super::{Count, Patch, Shape};
use crate::num::{M3, V3, add, cross, dot, mat_quat, norm, scale, sub};

/// The solid: the scene format's `shape` types.
#[derive(Clone, Debug, PartialEq)]
pub enum Solid {
    /// `box`: its three sides along the shape's x, y and z (full lengths).
    Box {
        /// The sides.
        size: V3,
    },
    /// `cylinder`: its radius and its length along the shape's z.
    Cylinder {
        /// The radius.
        radius: f64,
        /// The length along its axis.
        length: f64,
    },
}

/// A whole-mesh solid placed in the mesh's frame: the scene's `shape` with
/// its `offset`.
#[derive(Clone, Debug, PartialEq)]
pub struct BodyShape {
    /// The solid.
    pub solid: Solid,
    /// Its centre (`offset.position`).
    pub position: V3,
    /// Its orientation, x y z w (`offset.quaternion`), unit.
    pub quaternion: [f64; 4],
}

/// What the mesh's facets cover: their count, which the patches used must
/// hold whole, and whether they close (rung AK.7, attempt 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cover {
    /// The mesh's facet count.
    pub facets: usize,
    /// Whether every directed edge is used once and its reverse once: a
    /// closed, consistently wound 2-manifold (the half-edge pairing; trimesh's
    /// `is_watertight` and `is_winding_consistent` together).  A missing
    /// facet leaves its edges unpaired; a duplicated facet uses one twice.
    pub closed: bool,
}

impl Cover {
    /// The cover of an indexed mesh's `faces`.
    #[must_use]
    pub fn of(faces: &[[u32; 3]]) -> Self {
        let mut directed: Vec<(u32, u32)> = faces
            .iter()
            .flat_map(|f| [(f[0], f[1]), (f[1], f[2]), (f[2], f[0])])
            .collect();
        directed.sort_unstable();
        // each directed edge once (a repeat is a duplicated or inverted
        // facet), no degenerate edge, and its reverse present
        let once = directed.windows(2).all(|w| w[0] != w[1]);
        let closed = !faces.is_empty()
            && once
            && directed
                .iter()
                .all(|&(a, b)| a != b && directed.binary_search(&(b, a)).is_ok());
        Self {
            facets: faces.len(),
            closed,
        }
    }
}

/// The tolerance's multiple of the deflection: a recognised patch's
/// numbers differ from the solid's by its chords' sagitta at most (a disc's
/// facetted rim is from `r cos(phi / 2)` to `r`), and from each other by
/// two such (the cylinder's and the disc's fits), plus each vertex's f32
/// term, which the float32 floor `2 U32 |p|max` already is; twice that for
/// the fitted numbers' own arithmetic.
const TOL_DEFLECTIONS: f64 = 4.0;

/// The shape the whole mesh is, if it is one cylinder or one box, from the
/// fitter's `patches` on a mesh whose facets `cover` (closed, every one in
/// a patch used) at `deflection`: within
/// `4 deflection` plus the largest residual of the patches used, lengths;
/// directions within that over the solid's shortest side.
#[must_use]
pub fn body_shape(patches: &[Patch], cover: Cover, deflection: f64) -> Option<BodyShape> {
    if !cover.closed {
        return None;
    }
    // every facet in a surface patch, every curve patch a sharp edge (a
    // circle or a line): no unfitted region, no aperture, rim or helix
    let mut surfaces: Vec<&Patch> = Vec::new();
    let mut covered = 0usize;
    for p in patches {
        match (&p.shape, p.count) {
            (_, Count::Facets(n)) => {
                surfaces.push(p);
                covered += n;
            }
            (Shape::Circle { .. } | Shape::Line { .. }, Count::Edges(_)) => {}
            _ => return None,
        }
    }
    if covered != cover.facets || !deflection.is_finite() {
        return None;
    }
    let residual = surfaces.iter().map(|p| p.residual).fold(0.0, f64::max);
    let tol = TOL_DEFLECTIONS * deflection + residual;
    if !tol.is_finite() {
        return None;
    }
    match surfaces.as_slice() {
        [a, b, c] => cylinder([a, b, c], tol),
        [_, _, _, _, _, _] => block(&surfaces, tol),
        _ => None,
    }
    .map(rounded)
}

/// The arithmetic's dust cleared, so a part on an axis prints 0 there and
/// an unturned one the identity: a quaternion's component under a few ulps
/// of 1 is 0 (its sign made `w >= 0`, the same turn), a position's
/// component under a few ulps of the solid's reach is 0.  Each moves the
/// solid by under 1e-15 of its size, far inside the tolerance it was
/// recognised at.
fn rounded(mut s: BodyShape) -> BodyShape {
    const ULPS: f64 = 16.0 * f64::EPSILON;
    let q = &mut s.quaternion;
    if q[3] < 0.0 {
        *q = q.map(|c| -c);
    }
    *q = unit4(q.map(|c| if c.abs() < ULPS { 0.0 } else { c }));
    let reach = match s.solid {
        Solid::Box { size } => size.into_iter().fold(0.0, f64::max),
        Solid::Cylinder { radius, length } => radius.max(length),
    }
    .max(norm(s.position));
    s.position = s
        .position
        .map(|c| if c.abs() < ULPS * reach { 0.0 } else { c });
    s
}

/// One `cylinder` (outside, the whole turn) and two discs closing it.
fn cylinder(three: [&Patch; 3], tol: f64) -> Option<BodyShape> {
    let mut cyl = None;
    let mut discs = Vec::new();
    for p in three {
        match &p.shape {
            Shape::Cylinder {
                inside: false,
                point,
                axis,
                radius,
                length,
                a: None,
                ..
            } => {
                if cyl.replace((*point, *axis, *radius, *length)).is_some() {
                    return None;
                }
            }
            Shape::Annulus {
                point,
                normal,
                radius_in,
                radius_out,
                ..
            } if radius_in.abs() <= tol => discs.push((*point, *normal, *radius_out)),
            _ => return None,
        }
    }
    let (point, axis, radius, length) = cyl?;
    if discs.len() != 2 || !over(radius, tol) || !over(length, tol) {
        return None;
    }
    let ang = tol / radius.min(length);
    let top = add(point, scale(length, axis));
    // one disc at each end, its outward normal the axis away from the other
    let mut ends = [false; 2];
    for (c, n, r) in discs {
        if (r - radius).abs() > tol {
            return None;
        }
        let end = if norm(sub(c, point)) <= tol && norm(add(n, axis)) <= ang {
            0
        } else if norm(sub(c, top)) <= tol && norm(sub(n, axis)) <= ang {
            1
        } else {
            return None;
        };
        if std::mem::replace(&mut ends[end], true) {
            return None;
        }
    }
    let z = signed(axis);
    // the least turn of +z onto the axis: q = (z x a, 1 + z . a), and the
    // axis's sign keeps 1 + a_z away from 0 (`signed`: its largest
    // component positive, so a_z >= -1/sqrt(3) when it is z's)
    let q = [-z[1], z[0], 0.0, 1.0 + z[2]];
    let quaternion = if q[3] > 0.5 {
        unit4(q)
    } else {
        // an axis near -z cannot be `signed`'s; a turn about x keeps the
        // arithmetic general
        mat_quat(&frame_of(z))
    };
    Some(BodyShape {
        solid: Solid::Cylinder { radius, length },
        position: add(point, scale(0.5 * length, axis)),
        quaternion,
    })
}

/// Six rectangles, three pairs of opposite faces mutually perpendicular,
/// each rectangle its whole face of their box.
fn block(six: &[&Patch], tol: f64) -> Option<BodyShape> {
    let mut rects: Vec<(V3, V3, V3, f64, f64)> = Vec::new();
    for p in six {
        let Shape::Rectangle {
            point,
            normal,
            u,
            u1,
            v1,
        } = &p.shape
        else {
            return None;
        };
        rects.push((*point, *normal, *u, *u1, *v1));
    }
    let shortest = rects
        .iter()
        .map(|r| r.3.min(r.4))
        .fold(f64::INFINITY, f64::min);
    if !over(shortest, tol) {
        return None;
    }
    let ang = tol / shortest;
    // three directions, each with a face either way
    let mut dirs: Vec<(V3, Option<f64>, Option<f64>)> = Vec::new();
    for &(point, normal, ..) in &rects {
        let s = dot(point, normal);
        let slot = dirs
            .iter_mut()
            .find(|(d, ..)| norm(sub(*d, normal)) <= ang || norm(add(*d, normal)) <= ang);
        match slot {
            Some((d, hi, lo)) => {
                let side = if dot(*d, normal) > 0.0 { hi } else { lo };
                // a plane's offset along d: +s on d's side, -s on the other
                let at = if dot(*d, normal) > 0.0 { s } else { -s };
                if side.replace(at).is_some() {
                    return None;
                }
            }
            None => dirs.push((normal, Some(s), None)),
        }
    }
    let [
        (d0, Some(h0), Some(l0)),
        (d1, Some(h1), Some(l1)),
        (d2, Some(h2), Some(l2)),
    ] = dirs.as_slice()
    else {
        return None;
    };
    let (d, hi, lo) = ([*d0, *d1, *d2], [*h0, *h1, *h2], [*l0, *l1, *l2]);
    for (i, j) in [(0, 1), (0, 2), (1, 2)] {
        if dot(d[i], d[j]).abs() > ang {
            return None;
        }
    }
    let size = [hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]];
    if size.iter().any(|&s| !over(s, tol)) {
        return None;
    }
    let centre = (0..3).fold([0.0; 3], |c, k| add(c, scale(0.5 * (hi[k] + lo[k]), d[k])));
    // tiling: each rectangle's four corners are box corners, so it is its
    // whole face (its sides over `tol`, so the four are distinct)
    for &(point, normal, u, u1, v1) in &rects {
        let v = cross(normal, u);
        for c in [
            point,
            add(point, scale(u1, u)),
            add(point, scale(v1, v)),
            add(add(point, scale(u1, u)), scale(v1, v)),
        ] {
            let off = sub(c, centre);
            if (0..3).any(|k| (dot(off, d[k]).abs() - 0.5 * size[k]).abs() > tol) {
                return None;
            }
        }
    }
    // the shape's x, y, z: the directions matched to the body's axes by the
    // permutation that aligns them best, each signed toward its axis, the
    // frame made right-handed and orthonormal
    let perm = PERMS
        .iter()
        .copied()
        .max_by(|a, b| {
            let score = |p: [usize; 3]| (0..3).map(|k| d[p[k]][k].abs()).sum::<f64>();
            score(*a).total_cmp(&score(*b))
        })
        .unwrap_or([0, 1, 2]);
    let toward = |v: V3, k: usize| if v[k] < 0.0 { scale(-1.0, v) } else { v };
    let x = unit(toward(d[perm[0]], 0))?;
    let y0 = toward(d[perm[1]], 1);
    let y = unit(sub(y0, scale(dot(y0, x), x)))?;
    let z = cross(x, y);
    let m: M3 = [[x[0], y[0], z[0]], [x[1], y[1], z[1]], [x[2], y[2], z[2]]];
    Some(BodyShape {
        solid: Solid::Box {
            size: [size[perm[0]], size[perm[1]], size[perm[2]]],
        },
        position: centre,
        quaternion: mat_quat(&m),
    })
}

/// Whether a length is past the tolerance (false for a NaN, which no solid
/// is).
fn over(x: f64, tol: f64) -> bool {
    x.partial_cmp(&tol) == Some(std::cmp::Ordering::Greater)
}

/// The six orders of three axes.
const PERMS: [[usize; 3]; 6] = [
    [0, 1, 2],
    [0, 2, 1],
    [1, 0, 2],
    [1, 2, 0],
    [2, 0, 1],
    [2, 1, 0],
];

fn unit(v: V3) -> Option<V3> {
    let n = norm(v);
    (n > 0.0 && n.is_finite()).then(|| scale(1.0 / n, v))
}

fn unit4(q: [f64; 4]) -> [f64; 4] {
    let n = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    [q[0] / n, q[1] / n, q[2] / n, q[3] / n]
}

/// A direction signed so its largest component is positive.
fn signed(a: V3) -> V3 {
    let k = (0..3)
        .max_by(|&i, &j| a[i].abs().total_cmp(&a[j].abs()))
        .unwrap_or(2);
    if a[k] < 0.0 { scale(-1.0, a) } else { a }
}

/// A rotation whose third column is the unit `z`.
fn frame_of(z: V3) -> M3 {
    let e = if z[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let x0 = sub(e, scale(dot(e, z), z));
    let x = scale(1.0 / norm(x0), x0);
    let y = cross(z, x);
    [[x[0], y[0], z[0]], [x[1], y[1], z[1]], [x[2], y[2], z[2]]]
}

#[cfg(test)]
mod tests {
    use super::{BodyShape, Cover, Solid, body_shape};
    use crate::fit::{Count, Patch, Shape};
    use crate::num::{V3, cross};

    fn rect(point: V3, normal: V3, u: V3, u1: f64, v1: f64) -> Patch {
        Patch {
            shape: Shape::Rectangle {
                point,
                normal,
                u,
                u1,
                v1,
            },
            count: Count::Facets(2),
            residual: 0.0,
        }
    }

    /// The box from the origin to (a, b, c), its faces as the fitter gives
    /// them (a corner, the outward normal, a side).
    fn faces(a: f64, b: f64, c: f64) -> Vec<Patch> {
        let (x, y, z) = ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
        let n = |v: V3| [-v[0], -v[1], -v[2]];
        // v = normal x u: (z, x) gives y; (x, y) gives z; (y, z) gives x
        vec![
            rect([0.0, 0.0, 0.0], n(z), y, b, a),
            rect([0.0, 0.0, c], z, x, a, b),
            rect([0.0, 0.0, 0.0], n(y), x, a, c),
            rect([0.0, b, 0.0], y, z, c, a),
            rect([0.0, 0.0, 0.0], n(x), z, c, b),
            rect([a, 0.0, 0.0], x, y, b, c),
        ]
    }

    #[test]
    fn six_faces_of_a_box_are_its_shape_and_five_are_none() {
        let f = faces(0.03, 0.02, 0.01);
        for p in &f {
            if let Shape::Rectangle { normal, u, .. } = p.shape {
                let v = cross(normal, u);
                assert!(v.iter().all(|c| c.is_finite()));
            }
        }
        let whole = Cover {
            facets: 12,
            closed: true,
        };
        let got = body_shape(&f, whole, 1e-9);
        assert_eq!(
            got,
            Some(BodyShape {
                solid: Solid::Box {
                    size: [0.03, 0.02, 0.01]
                },
                position: [0.015, 0.01, 0.005],
                quaternion: [0.0, 0.0, 0.0, 1.0],
            })
        );
        let ten = Cover {
            facets: 10,
            closed: true,
        };
        assert_eq!(body_shape(&f[..5], ten, 1e-9), None);
        // a facet more than the patches hold: not the whole mesh
        let more = Cover {
            facets: 13,
            closed: true,
        };
        assert_eq!(body_shape(&f, more, 1e-9), None);
        // every facet in a patch, but the mesh open (attempt 2's verifier:
        // a face's lone triangle has its whole face for least rectangle)
        let open = Cover {
            facets: 12,
            closed: false,
        };
        assert_eq!(body_shape(&f, open, 1e-9), None);
        // a face short of its box's: not a tiling
        let mut short = f.clone();
        short[1] = rect(
            [0.0, 0.0, 0.01],
            [0.0, 0.0, 1.0],
            [1.0, 0.0, 0.0],
            0.02,
            0.02,
        );
        assert_eq!(body_shape(&short, whole, 1e-9), None);
    }
}

#[cfg(test)]
mod cover {
    use super::Cover;

    /// A tetrahedron, wound outward.
    const TET: [[u32; 3]; 4] = [[0, 2, 1], [0, 1, 3], [1, 2, 3], [2, 0, 3]];

    #[test]
    fn a_closed_mesh_covers_and_a_missing_duplicated_or_flipped_facet_does_not() {
        assert!(Cover::of(&TET).closed);
        assert_eq!(Cover::of(&TET).facets, TET.len());
        assert!(!Cover::of(&TET[1..]).closed, "missing a facet");
        let mut twice = TET.to_vec();
        twice.push(TET[0]);
        assert!(!Cover::of(&twice).closed, "a facet twice");
        let mut flipped = TET;
        flipped[0] = [0, 1, 2];
        assert!(!Cover::of(&flipped).closed, "a facet wound inward");
        assert!(!Cover::of(&[]).closed, "no facet");
    }
}
