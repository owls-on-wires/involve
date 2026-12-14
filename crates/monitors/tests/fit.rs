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

use involve_geom::fit::{Count, Shape, U32, fit};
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
    let g = guides(&m, None);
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
