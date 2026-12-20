//! Rung AK.10 (1.25.0's item 8, part 2): the tendon model's refusals take
//! the scene reader's form, `field: expected X; found Y; adjust: Z`, the
//! field's path the document's as the reader writes it
//! (`tendons.cables[0](rope).nodes[2](Core)`, `bodies[1](Load).mass`) and
//! the adjustment an imperative.  Two guards: every `Error::Scene` the
//! crate's source makes goes through its one helper (`refuse`, which builds
//! an `involve_scene::SceneError` and keeps its text), so a refusal written
//! the old way fails here; and a refusal of each of the model's sections,
//! made from a scene the reader passes, holds the form with its path.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::path::Path;

use involve_scene::Scene;
use involve_tendon::{Error, Model, Solver};

/// Every `.rs` file under `dir`, recursively.
fn sources(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            sources(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// The source makes an `Error::Scene` in one place, lib.rs's `scene` (which
/// `refuse` calls): any other `Error::Scene(` must be a pattern binding a
/// name (`Error::Scene(msg) =>`, `Err(Error::Scene(_))`), never a message
/// built in place.
#[test]
fn every_scene_error_is_a_refusal() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    sources(&src, &mut files);
    files.sort();
    let mut made = Vec::new();
    for f in &files {
        let text = std::fs::read_to_string(f).unwrap();
        for (n, line) in text.lines().enumerate() {
            let mut rest = line;
            while let Some(i) = rest.find("Error::Scene(") {
                rest = &rest[i + "Error::Scene(".len()..];
                let arg: String = rest
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .collect();
                let binds = !arg.is_empty() && rest[arg.len()..].starts_with(')');
                if !binds {
                    made.push(format!(
                        "{}: {}",
                        f.strip_prefix(&src).unwrap().display(),
                        line.trim()
                    ));
                    println!("made at {}:{}", f.display(), n + 1);
                }
            }
        }
    }
    assert_eq!(
        made,
        ["lib.rs: Error::Scene(e.to_string())"],
        "an Error::Scene made other than by `refuse` (lib.rs): write it with \
         crate::refuse(path, found, expected, adjust)"
    );
}

/// A 0.2 kg load on a slide hung by a cord from a fixed top, with `edit`
/// applied to its text: the base every case below edits.
const HANG: &str = r#"{"involve_scene": 19,
 "bodies": [{"name": "Top", "kind": "fixed",
             "guides": [{"kind": "face", "name": "land", "point": [0, 0, 0], "normal": [0, 0, 1],
                         "u": [1, 0, 0], "u0": -0.01, "u1": 0.01, "v0": -0.01, "v1": 0.01}]},
            {"name": "Load", "kind": "slide", "position": [0.0, 0.0, -0.4], "mass": 0.2,
             "axis": [0.0, 0.0, -1.0],
             "guides": [{"kind": "face", "name": "collar", "point": [0, 0, 0], "normal": [0, 0, -1],
                         "u": [1, 0, 0], "u0": -0.01, "u1": 0.01, "v0": -0.01, "v1": 0.01}]}],
 "scenario": {"gravity": [0.0, 0.0, -9.81], "duration": 0.3, "output_rate": 200.0},
 "mesh_deflection": 1e-06,
 "cords": [{"name": "hanger", "EA": 2000.0, "diameter": 0.0005,
             "nodes": [{"type": "end", "body": "Top", "point": [0, 0, 0]},
                       {"type": "end", "body": "Load", "point": [0, 0, 0]}]}],
 "solver": {"step": 0.0001}}"#;

/// The model's (or the lay's) refusal of HANG with each `(from, to)` of
/// `edits` applied.
fn refusal(edits: &[(&str, &str)]) -> String {
    let mut text = HANG.to_string();
    for (from, to) in edits {
        assert!(text.contains(from), "HANG holds {from}");
        text = text.replacen(from, to, 1);
    }
    let sc = Scene::parse(&text, None).unwrap_or_else(|e| panic!("{edits:?}: the reader: {e}"));
    match Model::new(&sc, None).and_then(Solver::new) {
        Err(Error::Scene(m)) => m,
        Err(e) => panic!("{edits:?}: {e}"),
        Ok(_) => panic!("{edits:?}: built"),
    }
}

/// The form: the path, `: expected `, `; found `, `; adjust: `, each part
/// not empty.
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
fn each_section_s_refusal_names_its_field_and_an_adjustment() {
    // the edits are on version 19's layout: the elements, `stops` and `solver` at the top level
    // (rung AN.6); the paths are the model's, which names the old ones
    let settings = r#""solver": {"step": 0.0001}"#;
    let cases: [(&[(&str, &str)], &str); 6] = [
        // a body that moves with no mass (bodies[].mass)
        (
            &[(r#""mass": 0.2,"#, r#""mass": 0.0,"#)],
            "bodies[1](Load).mass",
        ),
        // a driven body with no drive (bodies[].kind)
        (
            &[(r#""kind": "slide","#, r#""kind": "driven","#)],
            "bodies[1](Load).kind",
        ),
        // a motor on a slide (drives[].body)
        (
            &[(
                r#""cords": ["#,
                r#""drives": [{"body": "Load", "type": "motor",
                    "stall_torque": 1.0, "noload_speed": 10.0}], "cords": ["#,
            )],
            "drives[0](Load).body",
        ),
        // a no-back with no motor (tendons.joints[].noback)
        (
            &[(
                settings,
                r#""joints": [{"body": "Load", "drag": 0.1, "noback": true}],
                    "solver": {"step": 0.0001}"#,
            )],
            "tendons.joints[0](Load).noback",
        ),
        // two faces that do not face each other (scenario.stops[].face_b): Load's face turned
        // to point the way Top's does
        (
            &[
                (
                    r#""name": "collar", "point": [0, 0, 0], "normal": [0, 0, -1]"#,
                    r#""name": "collar", "point": [0, 0, 0], "normal": [0, 0, 1]"#,
                ),
                (
                    r#""output_rate": 200.0},"#,
                    r#""output_rate": 200.0}, "stops": [{"body_a": "Top", "face_a": "land",
                        "body_b": "Load", "face_b": "collar"}],"#,
                ),
            ],
            "scenario.stops[0].face_b",
        ),
        // a spring laid at one point (tendons.springs[])
        (
            &[(
                settings,
                r#""springs": [{"name": "s", "body_a": "Top", "point_a": [0, 0, -0.4],
                    "body_b": "Load", "point_b": [0, 0, 0], "stiffness": 10,
                    "rest_length": 0.1}], "solver": {"step": 0.0001}"#,
            )],
            "tendons.springs[0](s)",
        ),
    ];
    for (edits, path) in cases {
        let m = refusal(edits);
        println!("{path}: {m}");
        holds_the_form(&m, path);
    }
}

/// A point spring's place in `springs` (the list that holds the joint
/// springs too) is the scene crate's `Tendons::spring_index`, called by
/// model.rs's `spring_at`, and model.rs counts it no other way (AK.10's
/// verifier's note 2: one fact, one place; AK.11 made the call, rung
/// AK.13b holds it).
#[test]
fn a_point_springs_place_is_the_scene_crates_spring_index() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/model.rs");
    let text = std::fs::read_to_string(src).unwrap();
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        flat.contains(
            "let spring_at = |p: usize, name: &str| crate::at::tendons(\"springs\", \
             td.spring_index(p), name);"
        ),
        "spring_at calls Tendons::spring_index"
    );
    // every other path into springs[] is a joint spring's, at the index
    // the scene crate stored with it
    for (i, _) in flat.match_indices("crate::at::tendons(\"springs\", ") {
        let arg = &flat[i + "crate::at::tendons(\"springs\", ".len()..];
        assert!(
            arg.starts_with("td.spring_index(p),") || arg.starts_with("x.index,"),
            "springs[] named at a place counted in model.rs: {}",
            &arg[..arg.len().min(60)]
        );
    }
}
