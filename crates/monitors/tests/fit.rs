//! The fitter judged by the start check (rung AK.2 of 1.25.0): the
//! manual's post (`docs/examples/8-mesh/post.stl`, a 128-sided prism of
//! radius 0.015 m drawn by its `make_post.py`) fits as one cylinder of the
//! scene's guide's radius and two faces, at the deflection its own dihedral
//! gives; every guide printed is one the start check's core passes, and a
//! wrong candidate planted among the fitter's is withheld.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]
#![expect(
    clippy::many_single_char_names,
    reason = "the geometry's symbols (a mesh m, radius r, sides n, the guides g)"
)]

use std::f64::consts::PI;
use std::path::PathBuf;

use involve_geom::fit::{CURVE_DIHEDRAL, Count, Shape, U32, fit};
use involve_monitors::fit::{guides, judge};
use involve_scene::Scene;
use involve_scene::stl::{Mesh, load_stl_valid};

fn example(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(rel)
}

fn post() -> Mesh {
    load_stl_valid(example("docs/examples/8-mesh/post.stl")).unwrap()
}

/// The scene's own guide `bar` (its radius and axis), read by the reader.
fn scene_bar() -> (f64, [f64; 3]) {
    let sc = Scene::load(example("docs/examples/8-mesh/scene.json")).unwrap();
    let g = sc.bodies[0]
        .guides
        .iter()
        .find(|g| g.name.as_deref() == Some("bar"))
        .unwrap()
        .clone();
    match g.shape {
        involve_scene::guides::Shape::Cylinder { radius, axis, .. } => (radius, axis),
        other => panic!("{other:?}"),
    }
}

/// The post's sides: `make_post.py`'s SIDES, counted from the mesh (the
/// cylinder's facets are two a side).
fn sides(m: &Mesh) -> usize {
    // every facet is a side's half or an end's fan triangle: 4 a side
    m.faces.len() / 4
}

#[test]
fn the_post_is_one_cylinder_of_the_scenes_radius_and_two_faces() {
    let m = post();
    let (r, axis) = scene_bar();
    let n = sides(&m);
    let g = guides(&m, None, &[]).unwrap();
    for k in &g.kept {
        println!(
            "{}: {} {} residual {:.3e} m: {}",
            k.name,
            k.patch.shape.kind(),
            involve_monitors::fit::count_words(k.patch.count),
            k.patch.residual,
            k.entry
        );
    }
    for w in &g.withheld {
        println!("withheld: {} ({})", w.entry, w.why);
    }
    let cyl: Vec<_> = g
        .kept
        .iter()
        .filter(|k| k.patch.shape.kind() == "cylinder")
        .collect();
    let faces: Vec<_> = g
        .kept
        .iter()
        .filter(|k| k.patch.shape.kind() == "face")
        .collect();
    assert_eq!((cyl.len(), faces.len()), (1, 2), "{g:#?}");
    assert!(g.withheld.is_empty() && g.unfitted.is_empty(), "{g:#?}");
    let Shape::Cylinder {
        radius,
        axis: a,
        inside,
        length,
        ..
    } = cyl[0].patch.shape
    else {
        unreachable!()
    };
    // the f32 bound: each stored vertex within U32 |p| of the circle, |p|
    // at most the corner's reach hypot(r, half length)
    let p_max = m
        .vertices
        .iter()
        .map(|v| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt())
        .fold(0.0, f64::max);
    let f32_bound = 2.0 * U32 * p_max;
    println!(
        "radius {radius} against the scene's {r}: {:.3e} m, bound {f32_bound:.3e}",
        (radius - r).abs()
    );
    assert!((radius - r).abs() <= f32_bound, "{radius} vs {r}");
    assert!(!inside);
    let cross = [
        a[1] * axis[2] - a[2] * axis[1],
        a[2] * axis[0] - a[0] * axis[2],
        a[0] * axis[1] - a[1] * axis[0],
    ];
    assert!(cross.iter().map(|c| c * c).sum::<f64>().sqrt() <= f32_bound / r);
    assert_eq!(cyl[0].patch.count, Count::Facets(2 * n));
    println!("length {length}");
    // the deflection: the dihedral between sides is 2 pi / n, so
    // R (1 - cos(pi / n)); with n = 128, R (1 - cos(pi / 128))
    #[expect(clippy::cast_precision_loss, reason = "a side count")]
    let want = r * (1.0 - (PI / n as f64).cos());
    assert_eq!(n, 128, "make_post.py's SIDES");
    println!(
        "mesh_deflection {:.9e}, R (1 - cos(pi / 128)) {want:.9e}",
        g.deflection
    );
    assert!(g.inferred);
    // the dihedral read from f32 vertices: within the direction's f32
    // term over the shortest edge, times R
    let chord = 2.0 * r * (PI / 128.0).sin();
    assert!(
        (g.deflection - want).abs() <= r * f32_bound / chord,
        "{} vs {want}",
        g.deflection
    );
    for k in &g.kept {
        assert!(k.verdict.on_mesh);
    }
}

#[test]
fn a_planted_wrong_candidate_is_withheld() {
    let m = post();
    let f = fit(&m.vertices, &m.faces, None);
    let mut planted = f.patches.clone();
    let mut wrong = f.patches[0].clone();
    if let Shape::Cylinder { radius, .. } = &mut wrong.shape {
        *radius += 1e-3;
    } else {
        panic!("{f:#?}");
    }
    planted.insert(1, wrong);
    let (kept, withheld) = judge(&m, &planted, f.deflection);
    for w in &withheld {
        println!("withheld: {} ({})", w.entry, w.why);
    }
    assert_eq!(kept.len(), f.patches.len(), "every true patch kept");
    assert_eq!(withheld.len(), 1, "the planted one withheld");
    let Shape::Cylinder { radius, .. } = withheld[0].patch.shape else {
        unreachable!()
    };
    let Shape::Cylinder { radius: true_r, .. } = f.patches[0].shape else {
        unreachable!()
    };
    assert!((radius - true_r - 1e-3).abs() < 1e-12);
    assert!(withheld[0].why.contains("start check"));
    // the names run over the kept ones only
    let names: Vec<&str> = kept.iter().map(|k| k.name.as_str()).collect();
    assert_eq!(names[0], "cylinder-1");
    assert_eq!(names[1], "face-2");
}

#[test]
fn a_fillet_of_too_few_chords_prints_faces_the_start_check_passes() {
    // rung AK.3's second attempt (attempt 1's verifier, defect 1): the
    // block's 4 mm fillet in 2 or 3 chords (each turning more than
    // CURVE_DIHEDRAL) had a face and its neighbouring chord printed as a
    // cylinder through three points, its radius inflating the deflection;
    // now every guide is a face or a sharp edge, each one the start check
    // passes at the float32 floor's deflection, and in 8 chords the
    // fillet's own sagitta is the deflection
    use involve_testkit::meshgen::{Pose, Shape as Part, generate};
    for segments in [2_u32, 3, 8] {
        let part = Part::FilletedBlock {
            size: [0.03, 0.02, 0.015],
            fillet: 0.004,
            segments,
        };
        let stl = generate(&part, &Pose::IDENTITY).unwrap().stl();
        let m = involve_scene::stl::read_stl_valid(&stl).unwrap();
        let g = guides(&m, None, &[]).unwrap();
        let kinds: Vec<&str> = g.kept.iter().map(|k| k.patch.shape.kind()).collect();
        let fillets = g
            .kept
            .iter()
            .filter(|k| matches!(k.patch.shape, Shape::Fillet { .. }))
            .count();
        println!(
            "{segments} chords: {} kept, {} withheld, {} unfitted, {fillets} fillet, deflection \
             {:.3e} m (curved {})",
            g.kept.len(),
            g.withheld.len(),
            g.unfitted.len(),
            g.deflection,
            g.curved
        );
        assert!(g.withheld.is_empty() && g.unfitted.is_empty(), "{kinds:?}");
        assert!(g.kept.iter().all(|k| k.verdict.on_mesh));
        assert!(!kinds.contains(&"cylinder"), "{kinds:?}");
        if PI / 2.0 / f64::from(segments) >= CURVE_DIHEDRAL {
            // a quarter round in so few chords turns each by more than
            // CURVE_DIHEDRAL: no curve, the float32 floor's deflection
            assert!(!g.curved && fillets == 0, "{kinds:?}");
        } else {
            let want = 0.004 * (1.0 - (PI / 4.0 / f64::from(segments)).cos());
            assert!(g.curved && fillets == 1, "{kinds:?}");
            assert!(
                (g.deflection - want).abs() <= 1e-3 * want,
                "{}",
                g.deflection
            );
        }
    }
}

/// Rung AK.4, attempt 2 (its first attempt's verifier, defect 1): a guide's
/// numbers are bounded by the format (`validate::GUIDE`, ±1000 m) and the
/// STL reader takes vertices far past it, so a patch on a mesh that
/// straddles the bound is withheld, the validator's refusal its reason, and
/// every printed guide is one the format holds: the kept entries, read back
/// as one scene at the printed deflection, validate.  A box from 999 to
/// 1001 m keeps the faces and edges inside the bound; a pin at 3000 m keeps
/// none.
#[test]
fn a_patch_past_the_formats_bound_is_withheld_and_the_printed_set_validates() {
    use involve_monitors::fit::scene_with;
    use involve_scene::validate::GUIDE;
    use involve_testkit::meshgen::{Pose, Shape as Part, generate};
    // a square prism 2 m long along z, its middle at z = GUIDE.hi: half its
    // faces' numbers inside the bound, half past it
    let cases = [
        (
            "box from 999 to 1001 m",
            Part::Prism {
                sides: 4,
                radius: 0.007,
                height: 2.0,
            },
            [0.0, 0.0, GUIDE.hi - 1.0],
            true,
        ),
        (
            "16-sided 5 mm pin at 3000 m",
            Part::Prism {
                sides: 16,
                radius: 0.005,
                height: 0.01,
            },
            [3.0 * GUIDE.hi, 0.0, 0.0],
            false,
        ),
    ];
    for (name, part, at, some_kept) in cases {
        let pose = Pose {
            position: at,
            quaternion: [0.0, 0.0, 0.0, 1.0],
        };
        let stl = generate(&part, &pose).unwrap().stl();
        let m = involve_scene::stl::read_stl_valid(&stl).unwrap();
        let g = guides(&m, None, &[]).unwrap();
        println!(
            "{name}: {} kept, {} withheld, deflection {:.3e} m",
            g.kept.len(),
            g.withheld.len(),
            g.deflection
        );
        for w in &g.withheld {
            println!("  withheld: {}", w.why);
        }
        assert!(!g.withheld.is_empty(), "{name}: nothing withheld");
        assert!(
            g.withheld
                .iter()
                .all(|w| w.why.contains("the scene format refuses it") && w.why.contains("guide")),
            "{name}: a withheld patch's reason is not the format's bound"
        );
        assert_eq!(!g.kept.is_empty(), some_kept, "{name}");
        let entries: Vec<&str> = g.kept.iter().map(|k| k.entry.as_str()).collect();
        if let Err(e) = scene_with(&entries, g.deflection) {
            panic!("{name}: the printed guides do not validate: {e}");
        }
    }
}

/// AK.4 attempt 1's verifier, notes 2 and 3: a count of one is singular,
/// and the refusal of an inferred deflection past the format's bound names
/// only the remedy that moves its source (a mesh nearer its origin lowers
/// the float32 floor, not a coarse curve's sagitta).
#[test]
fn one_facet_is_singular_and_the_unbounded_refusal_names_its_own_remedy() {
    use involve_monitors::fit::{Unbounded, count_words};
    assert_eq!(count_words(Count::Facets(1)), "1 facet");
    assert_eq!(count_words(Count::Edges(1)), "1 edge");
    assert_eq!(count_words(Count::Facets(2)), "2 facets");
    assert_eq!(count_words(Count::Edges(48)), "48 edges");
    let floor = Unbounded {
        deflection: 2e-2,
        floor: true,
    }
    .to_string();
    let sagitta = Unbounded {
        deflection: 1.711e-2,
        floor: false,
    }
    .to_string();
    println!("{floor}\n{sagitta}");
    assert!(floor.contains("--deflection D") && floor.contains("nearer its body's origin"));
    assert!(sagitta.contains("--deflection D") && !sagitta.contains("origin"));
    assert!(sagitta.contains("finer chordal tolerance"));
}
