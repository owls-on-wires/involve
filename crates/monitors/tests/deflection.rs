//! Rung V.F of GOAL.md: `guides_on_mesh` judges a guide against the mesh
//! its body references, with the deflection derived from that mesh's own
//! facets and a coverage rule.  Self-contained: each case writes a closed
//! cylinder tessellated in strips (an STL of float32 vertices, as an
//! exporter writes one) and a one-body scene with guides on it into a
//! scratch folder, so no reference data is needed.
//!
//! - the derived deflection of a mesh is its chordal sag `R (1 - cos(pi /
//!   N))` within 20 %, floored at the declared `mesh_deflection`: a fine
//!   mesh (sag 0.25 um) is judged at the declared 0.5 um, a coarse one (sag
//!   8 um, the mk2 `t` meshes' order) at its own sag;
//! - guides on either mesh pass;
//! - a guide moved 0.1 mm off its mesh - out into the air or into the
//!   material - is refused on both;
//! - coverage: a face overhanging its part by a little passes with a
//!   `guide_uncovered` warning, by a lot (under 3/4 of its samples on the
//!   mesh) is refused.
//!
//! Frames: the body's own; the cylinder's axis is z, from z = 0 to H, its
//! vertices on the circle of radius R at angles 2 pi k / N from +x.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::f64::consts::PI;
use std::path::{Path, PathBuf};

use involve_monitors::check::{GuideVerdict, MIN_COVERAGE, guide_verdicts, guides_on_mesh_warned};
use involve_scene::Scene;

const R: f64 = 0.009;
const H: f64 = 0.02;
const DECLARED: f64 = 5e-7;
/// The offset a guide is moved by: GOAL.md's V.F row, 0.1 mm.
const MOVED: f64 = 1e-4;

/// A scratch folder for one case.
fn scratch(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("involve-vf-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// A closed cylinder of N sides as a binary STL (float32, outward
/// winding): one quad of two triangles per side, a fan on each cap.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
#[expect(
    clippy::cast_precision_loss,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
fn write_cylinder(path: &Path, n: usize) {
    let ring = |k: usize, z: f64| {
        let a = 2.0 * PI * (k % n) as f64 / n as f64;
        [R * a.cos(), R * a.sin(), z]
    };
    let mut tris: Vec<[[f64; 3]; 3]> = Vec::new();
    for k in 0..n {
        let (a0, a1, b0, b1) = (ring(k, 0.0), ring(k + 1, 0.0), ring(k, H), ring(k + 1, H));
        tris.push([a0, a1, b1]);
        tris.push([a0, b1, b0]);
        tris.push([[0.0, 0.0, H], b0, b1]);
        tris.push([[0.0, 0.0, 0.0], a1, a0]);
    }
    let mut b = vec![0u8; 80];
    b.extend_from_slice(&(tris.len() as u32).to_le_bytes());
    for t in &tris {
        b.extend_from_slice(&[0u8; 12]);
        for v in t {
            for c in v {
                b.extend_from_slice(&(*c as f32).to_le_bytes());
            }
        }
        b.extend_from_slice(&[0u8; 2]);
    }
    std::fs::write(path, b).unwrap();
}

/// The sides that tessellate the circle of radius R at the chordal sag
/// `sag` (the nearest whole number).
#[expect(
    clippy::cast_possible_truncation,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
#[expect(
    clippy::cast_sign_loss,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
fn sides_for(sag: f64) -> usize {
    (PI / (1.0 - sag / R).acos()).round() as usize
}

/// The sag of N sides on the circle of radius R.
#[expect(
    clippy::cast_precision_loss,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
fn sag_of(n: usize) -> f64 {
    R * (1.0 - (PI / n as f64).cos())
}

/// The outside cylinder guide (most of a turn, inside the axial range) at
/// radius `r`.
fn cylinder_guide(r: f64) -> String {
    format!(
        r#"{{"kind": "cylinder", "name": "outside", "point": [0, 0, 0], "axis": [0, 0, 1], "ref": [1, 0, 0],
            "radius": {r:e}, "z0": {z0:e}, "z1": {z1:e}, "a0": 0.3, "a1": 5.9}}"#,
        z0 = 0.2 * H,
        z1 = 0.8 * H
    )
}

/// A face guide on the top cap at height `z`: the annulus from `rin` to
/// `rout`, its normal out of the part (+z).
fn top_guide(z: f64, rin: f64, rout: f64) -> String {
    format!(
        r#"{{"kind": "face", "name": "top", "point": [0, 0, {z:e}], "normal": [0, 0, 1], "ref": [1, 0, 0],
            "radius_in": {rin:e}, "radius_out": {rout:e}}}"#
    )
}

/// A one-body scene in `dir` over `n` sides with these guides, its
/// verdicts and its (refusals, warnings).
fn judge(dir: &Path, n: usize, guides: &[String]) -> (Vec<GuideVerdict>, usize, usize) {
    write_cylinder(&dir.join("part.stl"), n);
    let scene = format!(
        r#"{{"involve_scene": 3, "mesh_deflection": {DECLARED:e},
            "bodies": [{{"name": "P", "kind": "fixed", "mesh": "part.stl", "guides": [{}]}}],
            "solver": {{"spacing": 0.0003}}}}"#,
        guides.join(", ")
    );
    let path = dir.join("scene.json");
    std::fs::write(&path, scene).unwrap();
    let sc = Scene::load(&path).unwrap_or_else(|e| panic!("{e}"));
    let v = guide_verdicts(&sc).unwrap();
    let (refused, warned) = guides_on_mesh_warned(&sc).unwrap();
    (v, refused.len(), warned.len())
}

/// The two meshes: (name, sides, its sag).
fn meshes() -> [(&'static str, usize, f64); 2] {
    let (fine, coarse) = (sides_for(2.5e-7), sides_for(8e-6));
    [
        ("fine", fine, sag_of(fine)),
        ("coarse", coarse, sag_of(coarse)),
    ]
}

#[test]
fn the_derived_deflection_is_the_mesh_sag_floored_at_the_declared() {
    for (name, n, sag) in meshes() {
        let dir = scratch(&format!("derive-{name}"));
        let (v, refused, warned) = judge(&dir, n, &[cylinder_guide(R), top_guide(H, 0.3 * R, R)]);
        for g in &v {
            println!(
                "{name} ({n} sides, sag {sag:.3e}): guide {} facets {:.4e} D {:.4e} on {}/{} least {:.2e} worst {:.2e}",
                g.guide, g.facets, g.deflection, g.samples_on, g.samples, g.least, g.worst
            );
            assert!(
                (g.facets - sag).abs() <= 0.2 * sag,
                "{name} guide {}: facets {:e} vs sag {sag:e}",
                g.guide,
                g.facets
            );
            let want = sag.max(DECLARED);
            assert!(
                (g.deflection - want).abs() <= 0.2 * want,
                "{name} guide {}: D {:e}",
                g.guide,
                g.deflection
            );
            assert!(
                g.deflection >= DECLARED,
                "the declared deflection is the floor"
            );
            assert!(
                g.on_mesh && g.uncovered.is_none(),
                "{name}: guide {} on its mesh passes: {g:?}",
                g.guide
            );
        }
        assert_eq!((refused, warned), (0, 0), "{name}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[test]
fn a_guide_moved_a_tenth_of_a_millimetre_off_is_refused_on_fine_and_coarse() {
    for (name, n, _) in meshes() {
        let cases = [
            ("cylinder out", cylinder_guide(R + MOVED)),
            ("cylinder in", cylinder_guide(R - MOVED)),
            ("face out", top_guide(H + MOVED, 0.3 * R, R)),
            ("face in", top_guide(H - MOVED, 0.3 * R, R)),
        ];
        for (what, g) in cases {
            let dir = scratch(&format!("moved-{name}-{}", what.replace(' ', "-")));
            let (v, refused, _) = judge(&dir, n, &[g]);
            let g = &v[0];
            println!(
                "{name} {what}: on {}/{} inside {} least {:.3e} D {:.3e} -> {}",
                g.samples_on,
                g.samples,
                g.samples_inside,
                g.least,
                g.deflection,
                if g.on_mesh { "passed" } else { "refused" }
            );
            assert!(
                !g.on_mesh,
                "{name} {what}: a guide 0.1 mm off its mesh must be refused: {g:?}"
            );
            assert_eq!(refused, 1, "{name} {what}");
            let _ = std::fs::remove_dir_all(&dir);
        }
    }
}

#[test]
#[expect(
    clippy::cast_precision_loss,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
fn coverage_a_small_overhang_warns_and_a_large_one_refuses() {
    for (name, n, _) in meshes() {
        // radial rings from 0.3 R: to 1.1 R about 1/8 of them hang off the part, to
        // 1.5 R over 1/3
        let dir = scratch(&format!("cover-{name}"));
        let (v, refused, warned) = judge(
            &dir,
            n,
            &[
                top_guide(H, 0.3 * R, 1.1 * R),
                top_guide(H, 0.3 * R, 1.5 * R),
            ],
        );
        let (small, large) = (&v[0], &v[1]);
        println!(
            "{name}: small overhang {:?} on {}/{}",
            small.uncovered, small.samples_on, small.samples
        );
        println!(
            "{name}: large overhang {:?} on {}/{}",
            large.uncovered, large.samples_on, large.samples
        );
        assert!(small.on_mesh, "{name}: {small:?}");
        assert!(small.samples_on as f64 >= MIN_COVERAGE * small.samples as f64);
        let extent = small
            .uncovered
            .as_deref()
            .expect("the overhang is reported");
        // every azimuth of the full-turn face has an overhanging ring
        assert!(
            extent.starts_with("the whole turn (") && extent.ends_with("% of the patch)"),
            "{extent}"
        );
        assert!(!large.on_mesh, "{name}: {large:?}");
        assert!((large.samples_on as f64) < MIN_COVERAGE * large.samples as f64);
        assert_eq!((refused, warned), (1, 1), "{name}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
