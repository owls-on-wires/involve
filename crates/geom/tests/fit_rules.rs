//! The fitter's rules for edges, apertures and rims (rung AK.3 of 1.25.0),
//! each on a part `involve-testkit`'s `meshgen` writes from its parameters,
//! its vertices rounded to float32 as an STL stores them:
//!
//! - a band tangent to two faces is a straight `edge` (`radius_major` 0,
//!   `radius_minor` the fillet's), not a cylinder, and the faces beside it
//!   are faces of their own;
//! - a dihedral above [`CURVE_DIHEDRAL`] is a sharp edge (`radius_minor` 0),
//!   one under it a curve's chord;
//! - a round hole in a face that is not round is an `aperture` beside the
//!   face's rectangle, its `radius_out` the nearest outer boundary;
//! - where a bore meets a face there is a `rim`, in the face's plane;
//! - a rounded rim about an axis is a torus `edge`.
//!
//! Tolerances are derived as the fit ladder's are: a length within the
//! part's largest chord sagitta plus `2 U32 |p|max`.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    reason = "a test crate: a failed test is a panic"
)]

use std::f64::consts::PI;

use involve_geom::V3;
use involve_geom::fit::{CURVE_DIHEDRAL, Count, Fit, Shape, U32, fit};
use involve_testkit::meshgen::{Pose, Shape as Part, generate};

/// The part's mesh as an STL stores it (each coordinate rounded to f32).
#[expect(
    clippy::cast_possible_truncation,
    reason = "the rounding to float32 is the point"
)]
fn fitted(part: &Part, deflection: Option<f64>) -> (Fit, f64) {
    let g = generate(part, &Pose::IDENTITY).unwrap();
    let v: Vec<V3> = g
        .vertices
        .iter()
        .map(|p| p.map(|x| f64::from(x as f32)))
        .collect();
    let p_max = v.iter().map(|p| norm(*p)).fold(0.0, f64::max);
    (fit(&v, &g.faces, deflection), p_max)
}

fn norm(a: V3) -> f64 {
    a.iter().map(|x| x * x).sum::<f64>().sqrt()
}

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn sagitta(r: f64, phi: f64) -> f64 {
    r * (1.0 - (phi / 2.0).cos())
}

const BLOCK: Part = Part::FilletedBlock {
    size: [0.03, 0.02, 0.015],
    fillet: 0.004,
    segments: 8,
};

const PLATE: Part = Part::HoledPlate {
    half_width: 0.02,
    thickness: 0.003,
    hole_radius: 0.005,
    segments: 48,
};

#[test]
fn a_band_tangent_to_two_faces_is_a_straight_edge_not_a_cylinder() {
    let Part::FilletedBlock {
        size,
        fillet,
        segments,
    } = BLOCK
    else {
        unreachable!()
    };
    let (f, p_max) = fitted(&BLOCK, None);
    let tol = sagitta(fillet, PI / 2.0 / f64::from(segments)) + 2.0 * U32 * p_max;
    assert!(
        f.patches
            .iter()
            .all(|p| !matches!(p.shape, Shape::Cylinder { .. })),
        "no cylinder: {f:#?}"
    );
    let fillets: Vec<_> = f
        .patches
        .iter()
        .filter_map(|p| match p.shape {
            Shape::Fillet {
                point,
                axis,
                radius,
                length,
                b,
                ..
            } => Some((point, axis, radius, length, b, p.count)),
            _ => None,
        })
        .collect();
    let [(point, axis, radius, length, b, count)] = fillets[..] else {
        panic!("one fillet: {f:#?}")
    };
    println!("the fillet: radius {radius} (want {fillet}), length {length}, b {b:?}, {count:?}");
    assert!((radius - fillet).abs() <= tol);
    assert!((length - size[1]).abs() <= tol);
    assert!((axis[1].abs() - 1.0).abs() <= tol / fillet);
    // its axis is the fillet's centre line, x = a - rho, z = c - rho
    assert!((point[0] - (size[0] - fillet)).abs() <= tol);
    assert!((point[2] - (size[2] - fillet)).abs() <= tol);
    let (b0, b1) = b.expect("a quarter turn, not the whole");
    assert!((b1 - b0 - PI / 2.0).abs() <= tol / fillet, "{b0} {b1}");
    assert_eq!(count, Count::Facets(2 * segments as usize));
    // the faces tangent to it are faces of their own: six rectangles, the
    // two beside the fillet two facets each
    let faces: Vec<_> = f
        .patches
        .iter()
        .filter(|p| matches!(p.shape, Shape::Rectangle { .. }))
        .map(|p| p.count)
        .collect();
    assert_eq!(faces.len(), 6, "{faces:?}");
    assert!(f.unfitted.is_empty(), "{:#?}", f.unfitted);
    // its sagitta is the mesh's deflection
    assert!((f.deflection - sagitta(fillet, PI / 2.0 / f64::from(segments))).abs() <= 1e-3 * tol);
}

#[test]
fn a_dihedral_above_the_threshold_is_a_sharp_edge() {
    // the block's right angles: eleven straight lines and the fillet's two
    // quarter circles, every one of radius_minor 0
    let (f, _) = fitted(&BLOCK, None);
    let lines = f
        .patches
        .iter()
        .filter(|p| matches!(p.shape, Shape::Line { .. }))
        .count();
    let quarters = f
        .patches
        .iter()
        .filter(|p| matches!(p.shape, Shape::Circle { a: Some(_), .. }))
        .count();
    assert_eq!((lines, quarters), (11, 2), "{f:#?}");
    // the threshold itself: the most sides whose turn is still above it
    // are faces and lines, one more side is a curve
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a small whole count of sides"
    )]
    let sharp = (2.0 * PI / CURVE_DIHEDRAL).floor() as u32;
    assert!(2.0 * PI / f64::from(sharp) > CURVE_DIHEDRAL);
    assert!(2.0 * PI / f64::from(sharp + 1) < CURVE_DIHEDRAL);
    let prism = |sides| Part::Prism {
        sides,
        radius: 0.01,
        height: 0.02,
    };
    let (coarse, _) = fitted(&prism(sharp), None);
    let n = sharp as usize;
    let coarse_lines = coarse
        .patches
        .iter()
        .filter(|p| matches!(p.shape, Shape::Line { .. }))
        .count();
    assert_eq!(coarse_lines, 3 * n, "{sharp} sides: {coarse:#?}");
    assert!(
        coarse
            .patches
            .iter()
            .all(|p| !matches!(p.shape, Shape::Cylinder { .. }))
    );
    let (fine, _) = fitted(&prism(sharp + 1), None);
    assert_eq!(
        fine.patches
            .iter()
            .filter(|p| matches!(p.shape, Shape::Cylinder { .. }))
            .count(),
        1,
        "{} sides: {fine:#?}",
        sharp + 1
    );
    println!(
        "{sharp} sides (turn {:.4} rad): {coarse_lines} sharp lines; {} sides (turn {:.4} rad): a \
         cylinder",
        2.0 * PI / f64::from(sharp),
        sharp + 1,
        2.0 * PI / f64::from(sharp + 1)
    );
}

#[test]
fn a_round_hole_in_a_square_face_is_an_aperture_out_to_the_nearest_side() {
    let Part::HoledPlate {
        half_width,
        thickness,
        hole_radius,
        segments,
    } = PLATE
    else {
        unreachable!()
    };
    let (f, p_max) = fitted(&PLATE, None);
    let tol = sagitta(hole_radius, 2.0 * PI / f64::from(segments)) + 2.0 * U32 * p_max;
    let mut seen = Vec::new();
    for (i, p) in f.patches.iter().enumerate() {
        let Shape::Aperture {
            point,
            normal,
            radius,
            radius_out,
        } = p.shape
        else {
            continue;
        };
        println!(
            "aperture at z {:.6}: radius {radius} (want {hole_radius}), radius_out {radius_out} \
             (want {half_width})",
            point[2]
        );
        assert!((radius - hole_radius).abs() <= tol);
        assert!((radius_out - half_width).abs() <= tol);
        assert!(point[0].abs() <= tol && point[1].abs() <= tol);
        assert!((normal[2].abs() - 1.0).abs() <= tol / hole_radius);
        // beside the face's rectangle, on the same facets
        let face = &f.patches[i - 1];
        assert!(
            matches!(face.shape, Shape::Rectangle { normal: n, .. } if dot(n, normal) > 0.5),
            "{face:?}"
        );
        assert_eq!(face.count, p.count);
        assert_eq!(p.count, Count::Facets(2 * segments as usize));
        seen.push(point[2]);
    }
    seen.sort_by(f64::total_cmp);
    assert_eq!(seen.len(), 2, "{f:#?}");
    assert!(seen[0].abs() <= tol && (seen[1] - thickness).abs() <= tol);
}

#[test]
fn where_a_bore_meets_a_face_there_is_a_rim_in_the_faces_plane() {
    let Part::HoledPlate {
        hole_radius,
        segments,
        ..
    } = PLATE
    else {
        unreachable!()
    };
    let (f, p_max) = fitted(&PLATE, None);
    let tol = sagitta(hole_radius, 2.0 * PI / f64::from(segments)) + 2.0 * U32 * p_max;
    let faces: Vec<(V3, V3)> = f
        .patches
        .iter()
        .filter_map(|p| match p.shape {
            Shape::Rectangle { point, normal, .. } => Some((point, normal)),
            _ => None,
        })
        .collect();
    let mut rims = 0;
    for p in &f.patches {
        let Shape::Rim {
            point,
            radius,
            plane_point,
            plane_normal,
            a,
            ..
        } = p.shape
        else {
            continue;
        };
        rims += 1;
        assert!((radius - hole_radius).abs() <= tol && a.is_none());
        // the plane is the face's: a face of that normal holds the rim's
        // circle and its plane's point
        let face = faces
            .iter()
            .find(|(_, n)| dot(*n, plane_normal) > 1.0 - tol / hole_radius)
            .unwrap_or_else(|| panic!("no face of the rim's normal {plane_normal:?}"));
        let off = |q: V3| {
            dot(
                [q[0] - face.0[0], q[1] - face.0[1], q[2] - face.0[2]],
                face.1,
            )
        };
        println!(
            "rim: its plane {:.3e} m and its centre {:.3e} m off the face's",
            off(plane_point),
            off(point)
        );
        assert!(off(plane_point).abs() <= tol && off(point).abs() <= tol);
        assert_eq!(p.count, Count::Edges(segments as usize));
    }
    assert_eq!(rims, 2, "{f:#?}");
}

#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "the ring's symbols as the fit ladder's derivation names them"
)]
fn a_rounded_rim_about_an_axis_is_a_torus_edge() {
    let (n, m, ri, ro, h, rho) = (48, 8, 0.008, 0.015, 0.006, 0.002);
    let part = Part::RoundedRing {
        segments: n,
        rounding_segments: m,
        radius_in: ri,
        radius_out: ro,
        height: h,
        rounding: rho,
    };
    let (f, p_max) = fitted(&part, None);
    let tol = sagitta(ro, 2.0 * PI / f64::from(n)) + 2.0 * U32 * p_max;
    let tori: Vec<_> = f
        .patches
        .iter()
        .filter_map(|p| match p.shape {
            Shape::Torus {
                point,
                radius_major,
                radius_minor,
                a,
                b,
                ..
            } => Some((point, radius_major, radius_minor, a, b, p.count)),
            _ => None,
        })
        .collect();
    let [(point, big, small, a, b, count)] = tori[..] else {
        panic!("one torus: {f:#?}")
    };
    println!(
        "the torus: R {big} (want {}), r {small} (want {rho}), b {b:?}",
        ro - rho
    );
    assert!((big - (ro - rho)).abs() <= tol && (small - rho).abs() <= tol);
    assert!((point[2] - (h - rho)).abs() <= tol && a.is_none());
    let (b0, b1) = b.expect("a quarter of the tube");
    assert!((b1 - b0 - PI / 2.0).abs() <= tol / rho);
    assert_eq!(count, Count::Facets(2 * (n * m) as usize));
    // the cylinder and the top annulus beside it are their own patches
    assert!(f.patches.iter().any(
        |p| matches!(p.shape, Shape::Cylinder { inside: false, length, .. } if (length - (h - rho)).abs() <= tol)
    ));
    assert!(f.patches.iter().any(
        |p| matches!(p.shape, Shape::Annulus { radius_out, .. } if (radius_out - (ro - rho)).abs() <= tol)
    ));
    assert!(f.unfitted.is_empty(), "{:#?}", f.unfitted);
}

/// The block whose fillet is cut into `segments` chords, each turning a
/// quarter turn over `segments` (rung AK.3's second attempt: 2 and 3 turn
/// 45 and 30 degrees, both above [`CURVE_DIHEDRAL`], so each chord is its
/// own region or shares one with the face it meets at half its turn).
fn coarse_block(segments: u32) -> Part {
    let Part::FilletedBlock { size, fillet, .. } = BLOCK else {
        unreachable!()
    };
    Part::FilletedBlock {
        size,
        fillet,
        segments,
    }
}

/// Whether a fit has a curve in it: a cylinder, a bore, a fillet or a
/// torus (every kind whose sagitta enters the inferred deflection).
fn curved(f: &Fit) -> Vec<&'static str> {
    f.patches
        .iter()
        .filter(|p| {
            matches!(
                p.shape,
                Shape::Cylinder { .. } | Shape::Fillet { .. } | Shape::Torus { .. }
            )
        })
        .map(|p| p.shape.kind())
        .collect()
}

#[test]
fn a_bend_of_fewer_chords_than_an_arc_needs_stays_faces() {
    // rung AK.3's second attempt (attempt 1's verifier, defect 1): a face
    // and the chord it meets at 15 degrees (the 3-chord block), or at
    // 22.5 (the 2-chord one), are two flats, whose profile's three points
    // always lie on some circle; they are no evidence of a curve and stay
    // faces, and the deflection inferred is the float32 floor's, no
    // curve's
    for segments in [2, 3] {
        let (f, p_max) = fitted(&coarse_block(segments), None);
        let faces = f
            .patches
            .iter()
            .filter(|p| matches!(p.shape, Shape::Rectangle { .. }))
            .count();
        println!(
            "{segments} chords: {faces} rectangles, curves {:?}, deflection {:.3e} m (inferred \
             {}, curved {}), {} unfitted",
            curved(&f),
            f.deflection,
            f.inferred,
            f.curved,
            f.unfitted.len()
        );
        assert!(curved(&f).is_empty(), "{segments} chords: {f:#?}");
        // the four sides, the chords, the two ends
        assert_eq!(faces, 6 + segments as usize, "{segments} chords: {f:#?}");
        assert!(f.unfitted.is_empty(), "{:#?}", f.unfitted);
        assert!(f.inferred && !f.curved);
        assert!(f.deflection <= 2.0 * U32 * p_max * (1.0 + 1e-12));
    }
}

/// An open strip along y (`width`) whose section is a face of `flat`
/// along +x to the origin, then `chords` chords of an arc of radius `r`
/// turning `turn` in all, then a face of `flat` again; wound so its
/// normals point away from the arc's centre (a convex blend), its
/// vertices rounded to float32.
#[expect(
    clippy::cast_possible_truncation,
    reason = "the rounding to float32 is the point"
)]
#[expect(
    clippy::many_single_char_names,
    reason = "a quad's corners a, b, c, d, as the generators name them"
)]
fn strip(flat: f64, r: f64, turn: f64, chords: u32, width: f64) -> (Vec<V3>, Vec<[u32; 3]>) {
    let mut sec: Vec<[f64; 2]> = vec![[-flat, 0.0]];
    for k in 0..=chords {
        let phi = turn * f64::from(k) / f64::from(chords);
        sec.push([r * phi.sin(), r * (1.0 - phi.cos())]);
    }
    let end = sec[sec.len() - 1];
    sec.push([end[0] + flat * turn.cos(), end[1] + flat * turn.sin()]);
    let mut v = Vec::new();
    for y in [0.0, width] {
        for p in &sec {
            v.push([p[0], y, p[1]].map(|x| f64::from(x as f32)));
        }
    }
    let n = u32::try_from(sec.len()).unwrap();
    let mut f = Vec::new();
    for i in 0..n - 1 {
        let (a, b, c, d) = (i, i + 1, n + i + 1, n + i);
        f.push([a, c, b]);
        f.push([a, d, c]);
    }
    (v, f)
}

#[test]
fn a_smooth_bend_is_a_fillet_from_three_chords_and_faces_under_three() {
    // a smooth region (every turn 0.3 rad, under CURVE_DIHEDRAL): two
    // chords between two faces are four faces; three chords are a fillet
    // of the arc's radius between two faces, and its sagitta the
    // deflection
    let (r, step) = (0.005, 0.3);
    for chords in [2_u32, 3] {
        let (v, faces) = strip(0.01, r, step * f64::from(chords), chords, 0.02);
        let p_max = v.iter().map(|p| norm(*p)).fold(0.0, f64::max);
        let f = fit(&v, &faces, None);
        let rects = f
            .patches
            .iter()
            .filter(|p| matches!(p.shape, Shape::Rectangle { .. }))
            .count();
        println!(
            "{chords} chords of {step} rad: {rects} rectangles, curves {:?}, deflection {:.3e} m",
            curved(&f),
            f.deflection
        );
        assert!(f.unfitted.is_empty(), "{:#?}", f.unfitted);
        if chords < 3 {
            assert!(curved(&f).is_empty(), "{f:#?}");
            assert_eq!(rects, 2 + chords as usize, "{f:#?}");
            assert!(!f.curved);
        } else {
            assert_eq!(curved(&f), ["edge"], "{f:#?}");
            assert_eq!(rects, 2, "{f:#?}");
            let sag = sagitta(r, step);
            let tol = 8.0 * U32 * p_max;
            let radius = f
                .patches
                .iter()
                .find_map(|p| match p.shape {
                    Shape::Fillet { radius, .. } => Some(radius),
                    _ => None,
                })
                .unwrap();
            assert!((radius - r).abs() <= tol, "{radius}");
            assert!((f.deflection - sag).abs() <= tol, "{} {sag}", f.deflection);
        }
    }
}

#[test]
fn an_off_centre_hole_is_an_aperture_out_to_its_nearest_side() {
    // the plate's hole moved to (6, 3) mm (each vertex on the hole's
    // circle and the bore moved with it): the sides are 20 - 6, 20 - 3,
    // 20 + 3 and 20 + 6 mm away, so the nearest, x = 20 mm, is told from
    // any other
    let Part::HoledPlate {
        half_width,
        hole_radius,
        segments,
        ..
    } = PLATE
    else {
        unreachable!()
    };
    let (dx, dy) = (0.006, 0.003);
    let g = generate(&PLATE, &Pose::IDENTITY).unwrap();
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the rounding to float32 is the point"
    )]
    let v: Vec<V3> = g
        .vertices
        .iter()
        .map(|p| {
            let on_hole = ((p[0] * p[0] + p[1] * p[1]).sqrt() - hole_radius).abs() < 1e-9;
            let q = if on_hole {
                [p[0] + dx, p[1] + dy, p[2]]
            } else {
                *p
            };
            q.map(|x| f64::from(x as f32))
        })
        .collect();
    let p_max = v.iter().map(|p| norm(*p)).fold(0.0, f64::max);
    let f = fit(&v, &g.faces, None);
    let tol = sagitta(hole_radius, 2.0 * PI / f64::from(segments)) + 2.0 * U32 * p_max;
    let want = half_width - dx;
    let mut seen = 0;
    for p in &f.patches {
        let Shape::Aperture {
            point, radius_out, ..
        } = p.shape
        else {
            continue;
        };
        println!(
            "aperture at ({:.6}, {:.6}): radius_out {radius_out} (want {want}; the others {}, \
             {}, {})",
            point[0],
            point[1],
            half_width - dy,
            half_width + dy,
            half_width + dx
        );
        assert!((point[0] - dx).abs() <= tol && (point[1] - dy).abs() <= tol);
        assert!((radius_out - want).abs() <= tol, "{radius_out}");
        seen += 1;
    }
    assert_eq!(seen, 2, "{f:#?}");
}

#[test]
fn a_fine_fillet_is_one_straight_edge_while_its_chords_sagitta_clears_the_tolerance() {
    // rung AK.3's third attempt (attempt 2's verifier, defect 1): flats
    // are grown on their seed's plane, so a fine curve's chords no longer
    // chain into one flat; this guards the fillets that held before it.
    // The profile's arc has a ceiling of its own, recorded in the
    // `fit.arc_chords_least` row: each node's turn is told from its two
    // neighbours, off their line by about r δ² / 2, so once that nears the
    // vertex tolerance the arc split (this block at 512 chords, until rung
    // AK.4 merged the arcs one circle holds whole:
    // `a_fillet_past_the_fine_arc_ceiling_is_no_run_of_short_fillets_and_sets_no_deflection`)
    // or stays unfitted (1024)
    let Part::FilletedBlock { fillet, .. } = BLOCK else {
        unreachable!()
    };
    for segments in [64, 256] {
        let (f, _) = fitted(&coarse_block(segments), None);
        let fillets: Vec<f64> = f
            .patches
            .iter()
            .filter_map(|p| match p.shape {
                Shape::Fillet { radius, .. } => Some(radius),
                _ => None,
            })
            .collect();
        println!(
            "{segments} chords: fillets {fillets:?}, {} unfitted",
            f.unfitted.len()
        );
        assert_eq!(fillets.len(), 1, "{segments} chords: {f:#?}");
        assert!(
            (fillets[0] - fillet).abs() < 1e-6 * fillet,
            "{segments} chords: {fillets:?}"
        );
        assert!(
            f.unfitted.is_empty(),
            "{segments} chords: {:#?}",
            f.unfitted
        );
    }
}

/// The part's mesh placed by `pose`, as an STL stores it.
#[expect(
    clippy::cast_possible_truncation,
    reason = "the rounding to float32 is the point"
)]
fn fitted_at(part: &Part, pose: &Pose) -> (Fit, f64) {
    let g = generate(part, pose).unwrap();
    let v: Vec<V3> = g
        .vertices
        .iter()
        .map(|p| p.map(|x| f64::from(x as f32)))
        .collect();
    let p_max = v.iter().map(|p| norm(*p)).fold(0.0, f64::max);
    (fit(&v, &g.faces, None), p_max)
}

/// The float32 floor of an inferred deflection, `2 U32 |p|max` (the
/// fitter's `Fit::deflection` on a mesh with no curve above it).
fn floor(p_max: f64) -> f64 {
    2.0 * U32 * p_max
}

/// How far an inferred deflection may stand from a mesh's true chordal
/// sagitta (rung AK.4, AK.3's third verifier's notes 4 and 5): within
/// this factor of it, or at the float32 floor when the sagitta is under
/// the floor.
const SAG_FACTOR: f64 = 4.0;

/// Whether `d`, inferred, is the true sagitta `sag` within [`SAG_FACTOR`]
/// or the float32 floor of a mesh reaching `p_max`.
fn deflection_holds(d: f64, sag: f64, p_max: f64) -> bool {
    let fl = floor(p_max);
    let hi = (SAG_FACTOR * sag).max(fl) * (1.0 + 1e-12);
    let lo = (sag / SAG_FACTOR).min(fl);
    lo <= d && d <= hi
}

#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "a quad's corners a, b, c, d and the strip's radius r, as the generators name them"
)]
fn a_four_flat_bend_on_no_circle_is_no_cylinder_and_moves_no_deflection() {
    // rung AK.4 (AK.3's second verifier, note 2; the owner's ruling 1):
    // the acceptance tolerance of a cylinder was `tol_v.max(sag / 4)`, its
    // sag from the very radius being judged, so four flats on no circle
    // were a cylinder whose sagitta then set the mesh's deflection.  Here
    // an open strip of four chords of a 20 mm circle, 0.2 rad each, its
    // middle node pushed 10 µm off the circle: no circle holds its five
    // profile points within the vertex tolerance, so it is four faces (or
    // withheld), and the deflection stays the float32 floor
    let (r, step, bump, width) = (0.02, 0.2, 1e-5, 0.01);
    let sec: Vec<[f64; 2]> = (0..5)
        .map(|k| {
            let phi = step * f64::from(k);
            let rr = if k == 2 { r + bump } else { r };
            [rr * phi.sin(), r - rr * phi.cos()]
        })
        .collect();
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the rounding to float32 is the point"
    )]
    let v: Vec<V3> = [0.0, width]
        .iter()
        .flat_map(|&y| {
            sec.iter()
                .map(move |p| [p[0], y, p[1]].map(|x| f64::from(x as f32)))
        })
        .collect();
    let mut faces = Vec::new();
    for i in 0..4_u32 {
        let (a, b, c, d) = (i, i + 1, 5 + i + 1, 5 + i);
        faces.push([a, c, b]);
        faces.push([a, d, c]);
    }
    let p_max = v.iter().map(|p| norm(*p)).fold(0.0, f64::max);
    let f = fit(&v, &faces, None);
    println!(
        "a four-flat bend {bump} m off its circle: curves {:?}, {} faces, deflection {:.3e} m \
         (floor {:.3e}), {} unfitted",
        curved(&f),
        f.patches
            .iter()
            .filter(|p| p.shape.kind() == "face")
            .count(),
        f.deflection,
        floor(p_max),
        f.unfitted.len()
    );
    assert!(curved(&f).is_empty(), "{f:#?}");
    assert!(f.inferred && !f.curved, "{f:#?}");
    assert!(f.deflection <= floor(p_max) * (1.0 + 1e-12), "{f:#?}");
}

#[test]
fn a_fine_cylinders_deflection_is_its_sagitta_or_the_floor_and_falls_with_its_sides() {
    // rung AK.4 (AK.3's third verifier, note 5; the owner's ruling 3): the
    // inferred deflection was R (1 - cos(delta / 2)), delta the region's
    // largest dihedral, which on chords a few ulp wide is float32 noise
    // (1.21e-6 m at 32768 sides and 0.5 m against a true 4.6e-11 m), and
    // not monotone in the side count; it is now the fitted radius's
    // sagitta over the measured chord, within SAG_FACTOR of the true one or
    // the floor, and never rises as the sides double
    let cases: [(u32, f64, f64); 4] = [
        (65_536, 0.01, 0.0),
        (32_768, 0.01, 0.5),
        (16_384, 0.001, 1.0),
        (4096, 0.006, 0.3),
    ];
    for (sides, radius, x) in cases {
        let part = Part::Prism {
            sides,
            radius,
            height: 2.0 * radius,
        };
        let pose = Pose {
            position: [x, 0.0, 0.0],
            quaternion: [0.0, 0.0, 0.0, 1.0],
        };
        let (f, p_max) = fitted_at(&part, &pose);
        let sag = sagitta(radius, 2.0 * PI / f64::from(sides));
        println!(
            "{sides} sides of {radius} m at x {x}: deflection {:.3e} m, true sagitta {sag:.3e}, \
             floor {:.3e}, curves {:?}",
            f.deflection,
            floor(p_max),
            curved(&f)
        );
        assert_eq!(curved(&f), ["cylinder"], "{sides} sides: {:#?}", f.unfitted);
        assert!(
            deflection_holds(f.deflection, sag, p_max),
            "{sides} sides at {x}: {:.3e} against {sag:.3e} (floor {:.3e})",
            f.deflection,
            floor(p_max)
        );
    }
    let mut last = f64::INFINITY;
    for k in 6..=16 {
        let sides = 1_u32 << k;
        let part = Part::Prism {
            sides,
            radius: 0.01,
            height: 0.02,
        };
        let (f, p_max) = fitted_at(&part, &Pose::IDENTITY);
        let sag = sagitta(0.01, 2.0 * PI / f64::from(sides));
        println!(
            "{sides} sides: deflection {:.3e} m (true {sag:.3e}, floor {:.3e})",
            f.deflection,
            floor(p_max)
        );
        assert!(deflection_holds(f.deflection, sag, p_max), "{sides} sides");
        // never above the value at half the sides, but where both are the
        // floor (2 U32 |p|max, whose |p|max moves by an ulp with the
        // vertices)
        assert!(
            f.deflection <= last.max(floor(p_max)) * (1.0 + 1e-12),
            "{sides} sides: {:.3e} above {last:.3e} at half the sides",
            f.deflection
        );
        last = f.deflection;
    }
}

#[test]
fn a_fillet_past_the_fine_arc_ceiling_is_no_run_of_short_fillets_and_sets_no_deflection() {
    // rung AK.4 (AK.3's third verifier, note 4; the owner's ruling 3): at
    // 512 chords the profile's arc split into 53 fillets of 3.93 to 3.99
    // mm and the deflection inferred was 4.56e-6 m against a true sagitta
    // of 4.7e-9; one fillet now, or faces with no short fillets, and the
    // deflection within SAG_FACTOR of the true one or the floor
    let Part::FilletedBlock { fillet, .. } = BLOCK else {
        unreachable!()
    };
    for segments in [64, 256, 512, 1024, 2048] {
        let (f, p_max) = fitted(&coarse_block(segments), None);
        let fillets: Vec<f64> = f
            .patches
            .iter()
            .filter_map(|p| match p.shape {
                Shape::Fillet { radius, .. } => Some(radius),
                _ => None,
            })
            .collect();
        let sag = sagitta(fillet, PI / 2.0 / f64::from(segments));
        println!(
            "{segments} chords: {} fillets {fillets:?}, deflection {:.3e} m (true {sag:.3e}, \
             floor {:.3e}), {} unfitted",
            fillets.len(),
            f.deflection,
            floor(p_max),
            f.unfitted.len()
        );
        assert!(fillets.len() <= 1, "{segments} chords: {fillets:?}");
        assert!(
            deflection_holds(f.deflection, sag, p_max),
            "{segments} chords: {:.3e} against {sag:.3e}",
            f.deflection
        );
    }
}
