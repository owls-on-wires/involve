//! 1.25.0, the refusal audit: the start checks' refusals (a
//! `CheckError`, the checks could not be made) take the scene reader's form,
//! `field: expected X; found Y; adjust: Z`, the field's path the document's
//! (`bodies[1](Load).mesh`, `mesh_deflection`,
//! `bodies[1](Load).guides[0](hole).radius_out`).  Two guards: check.rs
//! makes its messages through `CheckError::refuse` (or the tendon model's
//! stop refusal) and no other way; and each refusal, from a scene the reader
//! passes, holds the form at its path.  The refusing events
//! (`path_invalid`, `guide_off_mesh`) are not these: their detail is
//! events.csv's, which does not move.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::path::Path;

use involve_monitors::start_checks;
use involve_scene::Scene;

/// check.rs builds a message by `CheckError::refuse` and nowhere else: the
/// only other constructions are `refuse`'s own and `data`'s, and the one
/// `CheckError::data` the stops' check calls, with the tendon model's
/// `SceneError` (one text, two places).
#[test]
fn every_check_error_is_a_refusal() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/check.rs");
    let text = std::fs::read_to_string(src).unwrap();
    let made: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|l| l.contains("CheckError(") || l.contains("CheckError::data("))
        .filter(|l| !l.starts_with("//") && !l.starts_with("pub struct"))
        .collect();
    assert_eq!(
        made,
        [
            "CheckError(message, Cause::Data)",
            "CheckError(",
            "return Err(CheckError::data(",
        ],
        "a CheckError made other than by CheckError::refuse in check.rs"
    );
    assert!(text.contains("involve_tendon::model::stop_not_opposed(scene, i).to_string()"));
}

/// A slide `Load` with one guide (`guide`), its mesh `mesh` (a path under a
/// folder that holds no file), the scene's `extra` fields.
fn scene(guide: &str, mesh: &str, extra: &str) -> Scene {
    let dir = std::env::temp_dir().join("involve-ak10-no-such-folder");
    let text = format!(
        r#"{{"involve_scene": 19, {extra}
 "bodies": [{{"name": "Top", "kind": "fixed"}},
            {{"name": "Load", "kind": "slide", "position": [0.0, 0.0, -0.4], "mass": 0.2,
              "axis": [0.0, 0.0, -1.0], {mesh} "guides": [{guide}]}}],
 "cords": [{{"name": "hanger", "EA": 2000.0, "diameter": 0.0005,
            "nodes": [{{"type": "end", "body": "Top", "point": [0, 0, 0]}},
                      {{"type": "end", "body": "Load", "point": [0, 0, 0]}}]}}]}}"#
    );
    Scene::parse(&text, Some(dir.join("scene.json"))).unwrap_or_else(|e| panic!("{e}"))
}

/// The form at `path`: `: expected `, `; found `, `; adjust: `, none empty.
fn holds_the_form(m: &str, path: &str) {
    let rest = m
        .strip_prefix(path)
        .and_then(|r| r.strip_prefix(": expected "))
        .unwrap_or_else(|| panic!("not at {path}: {m}"));
    let (expected, rest) = rest.split_once("; found ").unwrap_or_else(|| panic!("{m}"));
    let (found, adjust) = rest
        .split_once("; adjust: ")
        .unwrap_or_else(|| panic!("{m}"));
    assert!(
        !expected.is_empty() && !found.is_empty() && !adjust.is_empty(),
        "{m}"
    );
}

#[test]
fn each_start_check_refusal_names_its_field_and_an_adjustment() {
    let face = r#"{"kind": "face", "name": "top", "point": [0, 0, 0], "normal": [0, 0, 1],
                   "u": [1, 0, 0], "u0": -0.01, "u1": 0.01, "v0": -0.01, "v1": 0.01}"#;
    let cases = [
        // guides and no mesh_deflection (the reader refuses it first: a scene built in code)
        (
            {
                let mut sc = scene(face, "", r#""mesh_deflection": 1e-6,"#);
                sc.mesh_deflection = None;
                sc
            },
            "mesh_deflection",
        ),
        // guides and no mesh
        (
            scene(face, "", r#""mesh_deflection": 1e-6,"#),
            "bodies[1](Load).mesh",
        ),
        // a mesh that does not exist
        (
            scene(
                face,
                r#""mesh": "load.stl","#,
                r#""mesh_deflection": 1e-6,"#,
            ),
            "bodies[1](Load).mesh",
        ),
    ];
    for (sc, path) in &cases {
        let e = match start_checks(sc) {
            Err(e) => e,
            Ok(c) => panic!("{path}: not refused: {c:?}"),
        };
        println!("{path}: {e}");
        holds_the_form(&e.0, path);
        if *path == "mesh_deflection" {
            // the rule itself (2.0.2): a missing field is no number, said
            // in the format's own words
            assert!(
                e.0.contains(
                    "guides_on_mesh: the scene has guides but no mesh_deflection, and a \
                     missing field is no number to judge against"
                ),
                "{e}"
            );
        }
    }
}

/// The particle cap's refusal (`check.particles`) names the spacing once,
/// in its `found` (it read "1e-7 m: cable rope's points at solver.spacing
/// 1e-7 m are ...", the spacing twice, until 1.25.0 dropped the lead): a
/// particle cable a
/// kilometre long at the least spacing is more than
/// `involve_monitors::guides::MAX_COUNT` particles.
#[test]
fn the_particle_caps_refusal_names_the_spacing_once() {
    let spacing = involve_scene::validate::SPACING.lo;
    let length = -involve_scene::validate::LENGTH.lo;
    let text = format!(
        r#"{{"involve_scene": 3, "solver": {{"spacing": {spacing:e}}},
 "bodies": [{{"name": "Top", "kind": "fixed"}}],
 "cables": [{{"name": "rope", "EA": 2000, "diameter": 0.001, "points": [[0, 0, 0], [0, 0, -{length}]]}}]}}"#
    );
    let sc = Scene::parse(&text, None).unwrap();
    sc.validate().unwrap();
    #[expect(clippy::cast_precision_loss, reason = "2^32 is exact in f64")]
    let cap = involve_monitors::guides::MAX_COUNT as f64;
    assert!(length / spacing > cap, "the cable is past the cap");
    let e = involve_monitors::check::particles(&sc, &sc.cables[0])
        .map(|_| ())
        .expect_err("refused past the cap")
        .to_string();
    println!("{e}");
    let shown = format!("{spacing:e} m");
    assert_eq!(e.matches(&shown).count(), 1, "the spacing once: {e}");
    assert!(
        e.contains(&format!(
            "; found cable rope's points at solver.spacing {shown} are more than "
        )),
        "{e}"
    );
    assert!(e.starts_with("solver.spacing: expected "), "{e}");
}
