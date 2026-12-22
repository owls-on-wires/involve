//! The scene crate against its committed fixtures (`tests/fixtures/`, made
//! by the Python engine's `tools/scene_oracle.py --fixtures` from the Python code
//! itself), and the malformed-scene suite: each fault a scene can carry,
//! the field its refusal must name, and what it must say.
//!
//! `stop_scene.json` is not made by `--fixtures`: it is T.1's stop scene
//! as Python's `Scene.save` wrote it (`scenes/levelT.py`, copied from
//! the Python ladder's level T stop scene), a version-3 scene with guides,
//! a stop and a tendon, which the malformed-scene suite breaks field by
//! field.  Rung AN.6 rewrote it (and every scene of the repository but the
//! old reader's own fixtures, `scene_v*` and `scene_unicode*`) as version
//! 19 with `involve migrate`: the suite breaks the version-19 file, and the
//! old reader and writer are held on the old written form it means
//! (`common::old_form`, `common::old_doc`), Python's file's text again.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

mod common;
use common::{OldWriter, own_text};

use involve_scene::json::{self, DumpOptions, Json, py_float_repr};
use involve_scene::tendons::{NoBack, NodeKind, TendonPretension};
use involve_scene::{Kind, Mode, Scene, load_stl};

/// `tests/cases/`, the ladder's cases, from the repository's root: the one
/// place this file names the folder (AN.1's verifier's minor note 5, fixed
/// at rung AN.2).
const CASES_DIR: &str = "tests/cases";

fn fixture(name: &str) -> String {
    std::fs::read_to_string(common::fixtures().join(name)).unwrap()
}

#[test]
fn float_text_is_python_repr() {
    let text = fixture("float_repr.txt");
    let mut n = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let (bits, want) = line.split_once(' ').unwrap();
        let x = f64::from_bits(u64::from_str_radix(bits, 16).unwrap());
        assert_eq!(py_float_repr(x), want, "bits {bits}");
        // and the text reads back to the same double
        assert_eq!(
            json::loads(want).unwrap().as_f64().unwrap().to_bits(),
            x.to_bits()
        );
        n += 1;
    }
    assert!(n > 5000, "{n} floats");
}

#[test]
#[expect(
    clippy::cast_possible_truncation,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
#[expect(
    clippy::cast_sign_loss,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
fn stl_as_trimesh_loads_it() {
    let want = json::loads(&fixture("stl_expected.json")).unwrap();
    let Json::Object(cases) = want else { panic!() };
    assert_eq!(cases.len(), 7);
    for (name, w) in &cases {
        let m = load_stl(common::fixtures().join(name)).unwrap_or_else(|e| panic!("{e}"));
        let wv: Vec<[f64; 3]> = match w.get("vertices").unwrap() {
            Json::Array(a) => a.iter().map(|r| match r {
                Json::Array(x) => [
                    x[0].as_f64().unwrap(),
                    x[1].as_f64().unwrap(),
                    x[2].as_f64().unwrap(),
                ],
                _ => panic!(),
            }),
            _ => panic!(),
        }
        .collect();
        let wf: Vec<[u32; 3]> = match w.get("faces").unwrap() {
            Json::Array(a) => a.iter().map(|r| match r {
                Json::Array(x) => [0, 1, 2].map(|k| x[k].as_f64().unwrap() as u32),
                _ => panic!(),
            }),
            _ => panic!(),
        }
        .collect();
        assert_eq!(m.faces, wf, "{name}: faces");
        let same = m.vertices.len() == wv.len()
            && m.vertices
                .iter()
                .zip(&wv)
                .all(|(a, b)| a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits()));
        assert!(
            same,
            "{name}: vertices\n rust {:?}\n trimesh {:?}",
            m.vertices, wv
        );
    }
}

#[test]
#[expect(
    clippy::float_cmp,
    reason = "a value read back or computed by the same arithmetic must equal its expectation to the bit"
)]
fn small_scenes_written_as_python_writes_them() {
    for name in [
        "v1_empty",
        "v1_float_version",
        "v_true",
        "v2_body",
        "v3_tendons_null",
        "unicode",
    ] {
        let p = common::fixtures().join(format!("scene_{name}.json"));
        let s = Scene::load(&p).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(
            s.old_json(),
            fixture(&format!("scene_{name}.written.json")),
            "{name}"
        );
    }
    // The Python oracle's v2_tendons fixture carries an unlisted node key
    // (`z_extra`) that Python kept and wrote back.  Since rung M.6 the
    // tendons section refuses such a key by name (the stranger's walk 1:
    // a misspelled `slak` was read as no slack), so the fixture is refused
    // naming it, and without it the scene is written as Python wrote the
    // rest.  The committed fixture files stay as the oracle made them.
    let input = fixture("scene_v2_tendons.json");
    let e = Scene::parse(&input, None).unwrap_err();
    assert_eq!(e.field, "tendons.cables[0](c).nodes[0](w).z_extra", "{e}");
    assert!(e.to_string().contains("one of node's fields"), "{e}");
    let strip = |text: &str, indent: &str| {
        let with = format!("],\n{indent}\"z_extra\": \"kept\"\n");
        assert!(text.contains(&with), "the fixture's z_extra moved");
        text.replace(&with, "]\n")
    };
    let s = Scene::parse(&strip(&input, "            "), None).unwrap();
    assert_eq!(
        s.old_json(),
        strip(&fixture("scene_v2_tendons.written.json"), "      "),
        "v2_tendons"
    );
    assert_eq!(
        (s.read_version, s.old_version()),
        (2, 3),
        "a scene with tendons is written as version 3"
    );
    let s = Scene::load(common::fixtures().join("scene_v3_tendons_null.json")).unwrap();
    assert_eq!(
        (s.read_version, s.old_version()),
        (3, 2),
        "tendons: null is no tendons: version 2"
    );
    assert_eq!(s.mu("cord", "steel"), 0.1);
    assert_eq!(s.mu("cord", "cord"), 1e-7);
    assert_eq!(s.mu("cord", "resin"), 0.0);
}

#[test]
#[expect(
    clippy::float_cmp,
    reason = "a value read back or computed by the same arithmetic must equal its expectation to the bit"
)]
fn a_python_scene_round_trips_and_reads_typed() {
    let text = fixture("stop_scene.json");
    let mut s = Scene::parse(&text, None).unwrap();
    // rung AN.6: `involve migrate` rewrote the file as version 19, which the version-19 writer
    // writes back byte for byte; Python's own file (version 3, as `Scene.save` wrote it, the
    // file's text before the rewrite) is the old writer's text of the scene's old form, byte for
    // byte, held by its SHA-256 (`git show 44a2e752:crates/scene/tests/fixtures/stop_scene.json
    // | sha256sum`), the text itself being in no file of the tree any more
    assert_eq!(s.read_version, involve_scene::FORMAT_VERSION);
    assert_eq!(
        s.to_json(),
        text,
        "the version-19 file writes back byte for byte"
    );
    assert_eq!(
        common::sha256(s.old_json().as_bytes()),
        "623a7eede6c5804b3cb16f2ef4069d60d3719a674118853a34ec08150e65fadc",
        "Python's own file writes back byte for byte"
    );
    // ints stay ints: the node points are written [0, 0, 0.2]
    assert!(text.contains("  0,\n") && s.old_json().contains("  0,\n"));
    assert_eq!(s.old_version(), 3);
    assert_eq!(s.solver.mode, Mode::Tendon);
    assert_eq!(
        s.bodies.iter().map(|b| b.kind).collect::<Vec<_>>(),
        [Kind::Fixed, Kind::Slide, Kind::Fixed]
    );
    let b = s.body("B").unwrap();
    assert!(b.guides[0].is_face() && b.guides[0].name.as_deref() == Some("collar"));
    assert_eq!(s.scenario.stops[0].face_a, "land");
    let t = s.tendons.as_ref().unwrap();
    assert_eq!(t.cables[0].nodes[0].point, [0.0, 0.0, 0.2]);
    assert_eq!(t.cables[0].slack, 0.008);
    assert_eq!(t.settings.step, Some(1e-4));
    // saved as Scene.save saves it
    let dir = std::env::temp_dir().join(format!("involve-scene-test-{}", std::process::id()));
    let p = dir.join("sub/scene.json");
    s.save(&p).unwrap();
    // rung AN.5: saved in version 19's layout (rung AN.6: the file's own bytes), the old
    // writer's text Python's file's
    assert_eq!(std::fs::read_to_string(&p).unwrap(), s.to_json());
    assert_eq!(s.to_json(), text);
    assert!(s.to_json().contains("\"involve_scene\": 19") && s.to_json().contains("\"cords\""));
    assert_eq!(
        common::sha256(s.old_json().as_bytes()),
        "623a7eede6c5804b3cb16f2ef4069d60d3719a674118853a34ec08150e65fadc"
    );
    assert_eq!(
        s.mesh_path(s.body("A").unwrap()).unwrap(),
        involve_scene::absolute(&dir.join("sub/A.stl"))
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

// -- the malformed-scene suite --------------------------------------------------

/// The value at a path of keys and indices, for editing.
fn at<'a>(v: &'a mut Json, path: &[&str]) -> &'a mut Json {
    let mut cur = v;
    for k in path {
        cur = match cur {
            Json::Object(kv) => {
                if !kv.iter().any(|(q, _)| q == k) {
                    kv.push((k.to_string(), Json::Null));
                }
                &mut kv.iter_mut().find(|(q, _)| q == k).unwrap().1
            }
            Json::Array(a) => &mut a[k.parse::<usize>().unwrap()],
            _ => panic!("no {k} in {path:?}"),
        };
    }
    cur
}

fn remove(v: &mut Json, path: &[&str]) {
    let (last, head) = path.split_last().unwrap();
    match at(v, head) {
        Json::Object(kv) => kv.retain(|(k, _)| k != last),
        Json::Array(a) => {
            a.remove(last.parse().unwrap());
        }
        _ => panic!(),
    }
}

fn j(text: &str) -> Json {
    json::loads(text).unwrap()
}

/// The fixture scene with `edit` applied must be refused, the refusal's
/// field path containing `field` and its text `says`.  Since rung AN.6 the
/// fixture is version 19 (`involve migrate` rewrote it), so an edit is made
/// in the new layout (`cords`, `stops`, `solver`...) and the path refused
/// is the new layout's.
fn refused(edit: impl FnOnce(&mut Json), field: &str, says: &str) {
    refused_in(j(&fixture("stop_scene.json")), edit, field, says);
}

/// [`refused`] on the fixture's old written form (rung AN.6:
/// `Scene::legacy_doc` of the version-19 file, at version 3 as the file
/// was before the rewrite), for a refusal only the reader of versions 1 to
/// 18 makes (its `solver.mode`, its `tendons` section), which every run's
/// scene of an earlier version is still read by.
fn refused_old(edit: impl FnOnce(&mut Json), field: &str, says: &str) {
    let d = common::old_doc(&j(&fixture("stop_scene.json")));
    assert_eq!(d.get("involve_scene"), Some(&Json::Int(3)), "the old form");
    refused_in(d, edit, field, says);
}

/// `d` with `edit` applied must be refused as [`refused`] says.
fn refused_in(mut d: Json, edit: impl FnOnce(&mut Json), field: &str, says: &str) {
    edit(&mut d);
    let text = json::dumps(&d, &DumpOptions::scene());
    match Scene::parse(&text, None) {
        Ok(_) => panic!("accepted, but should be refused at {field}"),
        Err(e) => {
            let msg = e.to_string();
            assert!(
                e.field.contains(field),
                "refused at {:?}, expected {field:?}: {msg}",
                e.field
            );
            assert!(msg.contains(says), "{msg:?} does not say {says:?}");
            assert!(!e.expected.is_empty() && !e.found.is_empty(), "{msg}");
        }
    }
}

#[test]
fn malformed_documents() {
    let e = Scene::parse("{\"involve_scene\": 3,\n \"bodies\": [}", None).unwrap_err();
    assert!(
        e.to_string().contains("not JSON") && e.to_string().contains("line 2 column 13"),
        "{e}"
    );
    let e = Scene::parse("[1, 2]", None).unwrap_err();
    assert!(e.to_string().contains("an object (a scene)"), "{e}");
    let e = Scene::load("/nonexistent/scene.json").unwrap_err();
    assert!(
        e.to_string().starts_with("/nonexistent/scene.json: ")
            && e.to_string().contains("could not be read"),
        "{e}"
    );
    // a file's refusal names the file
    let dir = std::env::temp_dir().join(format!("involve-scene-bad-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join("bad.json");
    // (the version past the newest read: 7 until rung K.2 made 7 the runner's, 8 until rung U.2
    // made 8 the coupling's, 9 until rung W.2 made 9 the loop's, 10 until rung X.2 made 10 the
    // screw's, 11 until rung Y.2 made 11 the contact's, 12 until rung Z.2 made 12 the law's, 13
    // until rung AA.2 made 13 the joint pin's, 14 until rung AB.2 made 14 the belt's, 15 until rung
    // AC.2 made 15 the joint of more than one coordinate's, 16 until rung AD.2 made 16 the force
    // law's, 17 until rung AH.3 made 17 the display fields', 18 until rung AI.3 made 18 the
    // strict setting's)
    let past = involve_scene::FORMAT_VERSION + 1;
    std::fs::write(&p, format!("{{\"involve_scene\": {past}}}")).unwrap();
    let e = Scene::load(&p).unwrap_err();
    assert_eq!(e.file.as_deref(), Some(p.display().to_string().as_str()));
    assert_eq!(e.field, "involve_scene");
    assert!(e.to_string().contains(&format!("found {past}")), "{e}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn malformed_versions_and_sections() {
    // the version just past the newest read (rung E.3's 4: 5)
    let newer = involve_scene::FORMAT_VERSION + 1;
    refused(
        |d| *at(d, &["involve_scene"]) = Json::Int(newer),
        "involve_scene",
        &format!("version, {}", involve_scene::migrate::versions_words()),
    );
    refused(
        |d| remove(d, &["involve_scene"]),
        "involve_scene",
        "missing",
    );
    refused(
        |d| *at(d, &["involve_scene"]) = j("\"3\""),
        "involve_scene",
        "found \"3\"",
    );
    refused(
        |d| *at(d, &["scenario", "wind"]) = Json::Float(3.0),
        "scenario.wind",
        "one of scenario's fields",
    );
    refused(
        |d| *at(d, &["solver", "relinearize"]) = Json::Bool(true),
        "solver.relinearize",
        "solver settings' fields",
    );
    refused(
        |d| *at(d, &["bodies"]) = j("{\"A\": 1}"),
        "bodies",
        "a list of body objects",
    );
    refused(|d| *at(d, &["scenario"]) = j("[]"), "scenario", "an object");
    refused(
        |d| *at(d, &["friction"]) = j("[[\"cord\", \"steel\"]]"),
        "friction[0]",
        "[material, material, mu]",
    );
    refused(
        |d| *at(d, &["friction"]) = j("[[\"cord\", \"steel\", \"0.1\"]]"),
        "friction[0][2]",
        "a number",
    );
    refused(
        |d| *at(d, &["acknowledged"]) = j("[\"a*\"]"),
        "acknowledged[0]",
        "{region, reason}",
    );
}

#[test]
fn malformed_bodies() {
    refused(
        |d| *at(d, &["bodies", "0", "colour"]) = j("\"red\""),
        "bodies[0](A).colour",
        "one of body's fields",
    );
    refused(
        |d| remove(d, &["bodies", "0", "name"]),
        "bodies[0].name",
        "required field name",
    );
    refused(
        |d| *at(d, &["bodies", "1", "kind"]) = j("\"rotary\""),
        "bodies[1](B).kind",
        "one of fixed, free, slide",
    );
    refused(
        |d| *at(d, &["bodies", "1", "axis"]) = Json::Null,
        "bodies[1](B).axis",
        "a slide body has one",
    );
    refused(
        |d| *at(d, &["bodies", "0", "position"]) = j("[0, 0]"),
        "bodies[0](A).position",
        "three numbers",
    );
    refused(
        |d| *at(d, &["bodies", "0", "position", "1"]) = j("\"0\""),
        "bodies[0](A).position[1]",
        "a number",
    );
    refused(
        |d| *at(d, &["bodies", "0", "quaternion"]) = j("[0, 0, 1]"),
        "bodies[0](A).quaternion",
        "four numbers",
    );
    refused(
        |d| *at(d, &["bodies", "1", "mass"]) = j("true"),
        "bodies[1](B).mass",
        "found true",
    );
    refused(
        |d| *at(d, &["bodies", "1", "inertia"]) = j("[1, 2]"),
        "bodies[1](B).inertia",
        "3x3 inertia",
    );
    // rung AC.2 (1.19.0): the tendon mode reads a free body (refused here at its kind until then,
    // "a tier-1 joint in the tendon mode"), with its mass and its inertia, which B does not give
    refused(
        |d| *at(d, &["bodies", "1", "kind"]) = j("\"free\""),
        "bodies[1](B).inertia",
        "a free body turns with it",
    );
    refused(
        |d| *at(d, &["drives"]) = j("[{\"body\": \"B\", \"type\": \"servo\"}]"),
        "drives[0](B).type",
        "angle, velocity or motor",
    );
    refused(
        |d| *at(d, &["drives"]) = j("[{\"body\": \"B\"}]"),
        "drives[0](B).type",
        "required field type",
    );
    refused(
        |d| {
            *at(d, &["drives"]) =
                j("[{\"body\": \"B\", \"type\": \"angle\", \"angle\": [[0, 1, 2]]}]");
        },
        "drives[0](B).angle[0]",
        "[[t, angle], ...]",
    );
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one test, its checks in the order its derivation makes them"
)]
fn malformed_guides_and_stops() {
    fn path(k: &str) -> impl Fn(&mut Json) -> &mut Json + '_ {
        move |d| at(d, &["bodies", "0", "guides", "0", k])
    }
    refused(
        |d| *path("kind")(d) = j("\"spline\""),
        "bodies[0](A).guides[0](land).kind",
        "one of cylinder, bore",
    );
    refused(
        |d| *path("normal")(d) = j("[0, 0, 0]"),
        "guides[0](land).normal",
        "a direction (not zero)",
    );
    refused(
        |d| *path("u0")(d) = j("\"big\""),
        "guides[0](land).u0",
        "a number",
    );
    refused(
        |d| *path("u")(d) = j("[0, 0, 2]"),
        "guides[0](land).u",
        "a direction in the face's plane",
    );
    // the fixture's faces are rectangles; an annulus face for the annulus rules
    let annulus = |k: &'static str, v: &'static str| {
        move |d: &mut Json| {
            *at(d, &["bodies", "0", "guides", "0"]) = j(
                r#"{"kind": "face", "name": "land", "point": [0, 0, 0], "normal": [0, 0, 1], "radius_out": 0.01}"#,
            );
            *path(k)(d) = j(v);
        }
    };
    refused(
        annulus("radius_out", "\"big\""),
        "guides[0](land).radius_out",
        "a number",
    );
    refused(
        annulus("radius_in", "2.0"),
        "guides[0](land)",
        "0 <= radius (in) < radius_out",
    );
    refused(annulus("a1", "-1.0"), "guides[0](land).a1", "a1 >= a0");
    refused(
        annulus("ref", "[0, 0, 5]"),
        "guides[0](land).ref",
        "perpendicular to the axis",
    );
    refused(
        |d| {
            *at(d, &["bodies", "0", "guides", "0"]) = j(
                r#"{"kind": "helix", "name": "g", "axis": [0, 0, 1], "radius": 0.01,
            "groove_radius": 0.02, "z0": 0, "z1": 0.01, "pitch": 0.001, "extent": 1.0}"#,
            );
        },
        "guides[0](g)",
        "0 < groove_radius < radius",
    );
    refused(
        |d| {
            *at(d, &["bodies", "0", "guides", "0"]) =
                j(r#"{"kind": "cylinder", "name": "g", "axis": [0, 0, 1], "z0": 0, "z1": 1}"#);
        },
        "guides[0](g).radius",
        "missing",
    );
    refused(
        |d| {
            *at(d, &["bodies", "0", "guides", "0"]) = j(
                r#"{"kind": "rim", "name": "g", "axis": [0, 0, 1], "radius": 0.001,
            "surface": {"type": "plane", "point": [0, 0, 0], "normal": [1, 0, 0]}}"#,
            );
        },
        "guides[0](g).surface.normal",
        "a plane the hole crosses",
    );
    refused(
        |d| *path("point")(d) = Json::Null,
        "guides[0](land).point",
        "left out for its default",
    );
    refused(
        annulus("a0", "null"),
        "guides[0](land).a0",
        "left out for its default",
    );
    refused(
        |d| *at(d, &["mesh_deflection"]) = Json::Null,
        "mesh_deflection",
        "a scene with guides",
    );
    refused(
        |d| *at(d, &["stops", "0", "face_a"]) = j("\"nope\""),
        "stops[0].face_a",
        "body A's face guides: land",
    );
    refused(
        |d| *at(d, &["stops", "0", "body_b"]) = j("\"Z\""),
        "stops[0].body_b",
        "a body of the scene",
    );
    refused(
        |d| *at(d, &["stops", "0", "face_b"]) = j("0"),
        "stops[0].face_b",
        "a string",
    );
    refused(
        |d| *at(d, &["scenario", "gravity"]) = j("[0, 0]"),
        "scenario.gravity",
        "three numbers",
    );
    refused(
        |d| *at(d, &["loads"]) = j(r#"[{"body": "B", "force": [[0, 1, 2]]}]"#),
        "loads[0](B).force[0]",
        "[[t, fx, fy, fz], ...]",
    );
    refused(
        |d| {
            *at(d, &["loads"]) = j(r#"[{"body": "B", "point": null, "force": [[0, 1, 2, 3]]}]"#);
        },
        "loads[0](B).point",
        "left out for its default",
    );
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one test, its checks in the order its derivation makes them"
)]
fn malformed_tendons() {
    let c = |k: &[&str]| -> Vec<String> {
        ["cords", "0"]
            .iter()
            .chain(k)
            .map(std::string::ToString::to_string)
            .collect()
    };
    let set = |k: &[&str], v: &str| {
        let p = c(k);
        let v = j(v);
        move |d: &mut Json| *at(d, &p.iter().map(String::as_str).collect::<Vec<_>>()) = v
    };
    // rung AN.6: version 19 has no mode (`migrate.rs` holds its refusal of `solver.mode`), so
    // the old reader's refusals of the mode, and of the mode with no section, are held on the
    // fixture's old form
    refused_old(
        |d| *at(d, &["solver", "mode"]) = j("\"dynamic\""),
        "solver.mode",
        "a scene with tendons runs in the tendon mode",
    );
    refused_old(
        |d| *at(d, &["solver", "mode"]) = j("\"implicit\""),
        "solver.mode",
        "one of dynamic, quasistatic, tendon",
    );
    // rung AN.4 (2.0.0's item 3): no cord reads (the fixture's stops are elements), and a scene
    // of bodies alone, its cords, stops and loads taken off and nothing driving it, is refused
    // by name (rung AN.6: at `cords`, the version-19 file's list); rung AN.7 moved that refusal
    // from the reader to the input commands (`Scene::parse_input`, `Scene::runnable`): the
    // reader takes bodies alone, as `involve guides`' own scene is; the mode with no section is
    // refused as before, in words that ask for no cable
    let mut d = j(&fixture("stop_scene.json"));
    *at(&mut d, &["cords"]) = j("[]");
    let s = Scene::parse(&json::dumps(&d, &DumpOptions::scene()), None)
        .unwrap_or_else(|e| panic!("no cord, a stop: {e}"));
    assert!(s.tendons.as_ref().is_some_and(|t| t.cables.is_empty()));
    remove(&mut d, &["cords"]);
    Scene::parse(&json::dumps(&d, &DumpOptions::scene()), None)
        .unwrap_or_else(|e| panic!("`cables` left out, a stop: {e}"));
    for (cables, found) in [("[]", "[]"), ("null", "null"), ("", "nothing")] {
        let mut d = j(&fixture("stop_scene.json"));
        if cables.is_empty() {
            remove(&mut d, &["cords"]);
        } else {
            *at(&mut d, &["cords"]) = j(cables);
        }
        *at(&mut d, &["stops"]) = j("[]");
        *at(&mut d, &["loads"]) = j("[]");
        *at(&mut d, &["drives"]) = j("[]");
        let text = json::dumps(&d, &DumpOptions::scene());
        let s = Scene::parse(&text, None)
            .unwrap_or_else(|e| panic!("bodies alone are read (cords {cables:?}): {e}"));
        let Err(e) = s.runnable() else {
            panic!("bodies alone do not run")
        };
        assert_eq!(e.field, "cords", "{e}");
        let Err(e) = Scene::parse_input(&text, None, "s.json") else {
            panic!("an input command refuses bodies alone")
        };
        let msg = e.to_string();
        assert_eq!(e.field, "cords", "{msg}");
        assert!(msg.contains(involve_scene::NOTHING_TO_RUN), "{msg}");
        assert!(msg.contains(&format!("found {found}")), "{msg}");
    }
    refused_old(
        |d| remove(d, &["tendons"]),
        "tendons",
        "a tendons section (solver.mode is 'tendon')",
    );
    refused(
        set(&["nodes", "0", "type"], "\"loop\""),
        "cords[0](tether).nodes[0](Top).type",
        "one of end, via, wrap, drum, runner",
    );
    refused(
        set(&["nodes", "1", "body"], "\"Q\""),
        "nodes[1](Q).body",
        "a body of the scene",
    );
    refused(
        set(&["nodes", "0", "type"], "\"via\""),
        "nodes[0](Top).type",
        "'end' or 'drum' at a route's end",
    );
    refused(
        set(
            &["nodes"],
            r#"[{"type": "end", "body": "Top", "point": [0, 0, 0]}]"#,
        ),
        "cords[0](tether).nodes",
        "at least two nodes",
    );
    refused(set(&["EA"], "0"), "cords[0](tether).EA", "EA > 0");
    refused(
        set(&["diameter"], "\"thin\""),
        "cords[0](tether).diameter",
        "a number",
    );
    refused(
        set(&["pretension"], "5.0"),
        "cords[0](tether).slack",
        "either at a pretension or slack",
    );
    refused(
        |d| {
            remove(d, &["cords", "0", "slack"]);
            set(&["pretension"], "[1.0, 2.0]")(d);
        },
        "cords[0](tether).pretension",
        "each of the route's 1 segments",
    );
    let wrap = r#"[{"type": "end", "body": "Top", "point": [0, 0, 0.2]},
                   {"type": "wrap", "body": "A", "point": [0, 0, 0], "axis": [0, 1, 0], "turns": 1},
                   {"type": "end", "body": "B", "point": [0, 0, 0.01]}]"#;
    refused(
        set(&["nodes"], wrap),
        "nodes[1](A).radius",
        "a wrap's radius > 0",
    );
    refused(
        set(
            &["nodes"],
            &wrap.replace("\"turns\": 1", "\"turns\": 2.5, \"radius\": 0.01"),
        ),
        "nodes[1](A).turns",
        "an integer",
    );
    refused(
        set(
            &["nodes"],
            &wrap.replace("\"turns\": 1", "\"radius\": 0.01, \"axis\": [0, 1]"),
        ),
        "nodes[1](A).axis",
        "three numbers",
    );
    let joint = |v: &str| {
        let v = j(v);
        move |d: &mut Json| *at(d, &["joints"]) = Json::Array(vec![v])
    };
    refused(
        joint(r#"{"body": "Q"}"#),
        "joints[0](Q).body",
        "a body of the scene",
    );
    refused(
        joint(r#"{"body": "B", "parent": "Q"}"#),
        "joints[0](B).parent",
        "a body of the scene",
    );
    refused(
        joint(r#"{"body": "B", "noback": 2}"#),
        "joints[0](B).noback",
        "true (held both ways) or +1 / -1",
    );
    refused(
        joint(r#"{"body": "B", "drag": -1.0}"#),
        "joints[0](B).drag",
        "a drag >= 0",
    );
    refused(
        joint(r#"{"body": "B", "duty_cap": [[1, 1, 1], [0, 1, 1]]}"#),
        "joints[0](B).duty_cap",
        "angles increasing",
    );
    refused(
        joint(r#"{"body": "B", "duty_cap": [[0, -1, 1]]}"#),
        "joints[0](B).duty_cap",
        "caps >= 0",
    );
    refused(
        |d| *at(d, &["solver", "newton_max"]) = j("\"x\""),
        "solver.newton_max",
        "an integer",
    );
    // a field Python reads as d.get(key, default) and converts: null is not the default
    // there (float(None) raises), so it is refused, naming the field
    let null = "a value, or the field left out for its default";
    refused(
        |d| *at(d, &["solver", "step"]) = Json::Null,
        "solver.step",
        null,
    );
    refused(set(&["damping"], "null"), "cords[0](tether).damping", null);
    refused(
        set(&["material"], "null"),
        "cords[0](tether).material",
        null,
    );
    refused(
        set(&["nodes", "0", "material"], "null"),
        "nodes[0](Top).material",
        null,
    );
    refused(
        joint(r#"{"body": "B", "mu": null}"#),
        "joints[0](B).mu",
        null,
    );
    refused(
        set(
            &["nodes"],
            &wrap.replace("\"turns\": 1", "\"turns\": null, \"radius\": 0.01"),
        ),
        "nodes[1](A).turns",
        null,
    );
}

/// Rung M.6 (the stranger's walk 1): a field the format does not list in
/// the tendons section is refused by name, as a body's is, at every level:
/// the section, a cable, a node, a joint, the settings.  Before, `slak`
/// and `brake_load` were kept unread and the cord was laid taut and never
/// judged, and a node's `tpye` passed beside its `type`.
#[test]
fn misspelled_tendon_fields_are_refused_by_name() {
    let rename = |path: &'static [&'static str], from: &'static str, to: &'static str| {
        move |d: &mut Json| {
            let Json::Object(kv) = at(d, path) else {
                panic!("{path:?} is not an object")
            };
            let (_, v) = kv.iter().find(|(k, _)| k == from).unwrap().clone();
            kv.retain(|(k, _)| k != from);
            kv.push((to.to_string(), v));
        }
    };
    refused(
        rename(&["cords", "0"], "slack", "slak"),
        "cords[0](tether).slak",
        "one of cord's fields: name, EA, diameter",
    );
    refused(
        |d| *at(d, &["cords", "0", "brake_load"]) = j("50"),
        "cords[0](tether).brake_load",
        "a field the format's cord does not have",
    );
    refused(
        |d| *at(d, &["cords", "0", "nodes", "1", "tpye"]) = j("\"end\""),
        "cords[0](tether).nodes[1](B).tpye",
        "one of node's fields: type, body, point",
    );
    refused(
        rename(&["cords", "0", "nodes", "0"], "type", "tpye"),
        "cords[0](tether).nodes[0](Top).tpye",
        "one of node's fields",
    );
    refused(
        |d| *at(d, &["joints"]) = j(r#"[{"body": "B", "mu": 0.2, "dragg": 1}]"#),
        "joints[0](B).dragg",
        "one of joint entry's fields: body, parent",
    );
    refused(
        rename(&["solver"], "step", "stepp"),
        "solver.stepp",
        "one of solver settings' fields: step, newton_tol",
    );
    // rung AN.6: the section's lists stand at the top level, so a misspelled list is a key of
    // the scene's (the old reader's `tendons.cable`, its section's misspelled list, is refused on
    // the fixture's old form, as every old scene a run wrote is still read)
    refused(
        |d| *at(d, &["cord"]) = j("[]"),
        "cord",
        "one of scene's fields",
    );
    refused_old(
        |d| *at(d, &["tendons", "cable"]) = j("[]"),
        "tendons.cable",
        "one of tendons section's fields: cables, joints, springs, couplings, pins, slots, \
         laws, forces, settings",
    );
}

#[test]
#[expect(
    clippy::float_cmp,
    reason = "a value read back or computed by the same arithmetic must equal its expectation to the bit"
)]
fn tendons_read_typed() {
    let mut d = j(&fixture("stop_scene.json"));
    *at(&mut d, &["cords", "0", "nodes"]) = j(r#"[
        {"type": "drum", "body": "A", "point": [0, 0, 0], "axis": [0, 0, 1], "radius": 0.01, "pitch": 0.001, "wound": 0.05},
        {"type": "via", "body": "Top", "point": [0, 0, 0.2], "normal": [0, 0, 1], "turns": 2.0, "material": "steel"},
        {"type": "wrap", "body": "A", "point": [0, 0, 0], "axis": [0, 1, 0], "radius": 0.002},
        {"type": "end", "body": "B", "point": [0, 0, 0.01]}]"#);
    remove(&mut d, &["cords", "0", "slack"]);
    *at(&mut d, &["cords", "0", "pretension"]) = j("[1.0, 2, 3.5]");
    *at(&mut d, &["joints"]) =
        j(r#"[{"body": "B", "parent": "A", "noback": -1.0, "drag": null, "friction": false}]"#);
    let s = Scene::from_json(&d, None).unwrap();
    let c = &s.tendons.as_ref().unwrap().cables[0];
    assert!(
        matches!(c.nodes[0].kind, NodeKind::Drum { wound, pitch, anchor, .. } if wound == 0.05 && pitch == 0.001 && anchor == 0.0)
    );
    assert!(matches!(
        c.nodes[1].kind,
        NodeKind::Via {
            turns: 2,
            normal: Some([0.0, 0.0, 1.0])
        }
    ));
    assert_eq!(c.nodes[1].material.as_deref(), Some("steel"));
    assert!(matches!(c.nodes[2].kind, NodeKind::Wrap { turns: 0, radius, .. } if radius == 0.002));
    assert_eq!(
        c.pretension,
        TendonPretension::PerSegment(vec![1.0, 2.0, 3.5])
    );
    let jt = &s.tendons.as_ref().unwrap().joints[0];
    assert_eq!(
        (jt.noback, jt.drag, jt.friction, jt.parent.as_deref()),
        (Some(NoBack::OneWay(-1)), 0.0, false, Some("A"))
    );
    // the document keeps the edit as written: 2 stays 2, 2.0 stays 2.0
    let out = s.old_json();
    assert!(
        out.contains("\"turns\": 2.0") && out.contains("   2,\n"),
        "{out}"
    );
}

/// The scene files under `dir` (`scene.json`), recursively, sorted.
fn scenes_under(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.file_name().is_some_and(|n| n == "scene.json") {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

// Rung AN.6 rewrote every scene of the repository as version 19, so a walk's "each file in
// Involve's written form is written back to its own bytes" (the golden runs') holds the version-19
// writer on the repository's files, and the old writer on an old file (the reference set's, in the
// full tier), through `common::own_text`; the old writer is held on each repository scene's old
// form (a fixed point at the version it wrote) beside it.  The walks' predicates below read the
// old written form (`Scene::legacy_doc`, the scene's own document for one the old reader read),
// where the old layout's `tendons` and the scenario's lists stand.

/// A scene with a twisted segment (rung J.1's field; rung J.2's ladder
/// cases the first committed ones).
fn twisted(s: &Scene) -> bool {
    s.tendons
        .iter()
        .flat_map(|t| &t.cables)
        .flat_map(|c| &c.nodes)
        .any(|x| x.twist.is_some())
}

/// A scene with a runner or a `bears_on` (rung K.2's fields; rung K.1's
/// ladder cases the first committed ones).
fn runners(s: &Scene) -> bool {
    s.tendons
        .iter()
        .flat_map(|t| &t.cables)
        .flat_map(|c| &c.nodes)
        .any(|x| x.runner.is_some() || x.twist.as_ref().is_some_and(|w| !w.bears_on.is_empty()))
}

/// A scene with a coupling (rung U.2's field; rung U.1's ladder cases the
/// first committed ones): its `tendons` gives `couplings`, not null (an
/// empty list raises the version as one coupling does).
fn coupled(s: &Scene) -> bool {
    s.legacy_doc()
        .get("tendons")
        .and_then(|t| t.get("couplings"))
        .is_some_and(|c| !matches!(c, Json::Null))
}

/// Rung U.2's skip in the walks of the rungs before it: a scene with a
/// coupling is written as the coupling's version (its own walk,
/// `couplings_leave_every_scene_before_them_byte_identical`, holds the rest);
/// true when `s` is one, so the walk goes on to the next.
fn coupled_skipped(s: &Scene, p: &std::path::Path) -> bool {
    if !coupled(s) {
        return false;
    }
    assert_eq!(
        j(&s.old_json()).get("involve_scene"),
        Some(&Json::Int(involve_scene::COUPLING_SCENE_VERSION)),
        "{}: a coupled scene written as the coupling's version",
        p.display()
    );
    true
}

/// A scene with a pin or a slot (rung W.2's fields; rung Q.3's ladder cases
/// the first committed ones): its `tendons` gives `pins` or `slots`, not
/// null (an empty list raises the version as one loop does).
fn looped(s: &Scene) -> bool {
    s.legacy_doc().get("tendons").is_some_and(|t| {
        ["pins", "slots"]
            .iter()
            .any(|k| t.get(k).is_some_and(|c| !matches!(c, Json::Null)))
    })
}

/// Rung W.2's skip in the walks of the rungs before it, as
/// [`coupled_skipped`] is rung U.2's: a scene with a pin or a slot is
/// written as the loop's version (its own walk,
/// `loops_leave_every_scene_before_them_byte_identical`, holds the rest).
fn looped_skipped(s: &Scene, p: &std::path::Path) -> bool {
    if !looped(s) {
        return false;
    }
    assert_eq!(
        j(&s.old_json()).get("involve_scene"),
        Some(&Json::Int(involve_scene::LOOP_SCENE_VERSION)),
        "{}: a looped scene written as the loop's version",
        p.display()
    );
    true
}

/// A scene with a screw or a joint spring (rung X.2's fields; rung X.1's
/// ladder cases the first committed ones): a body of kind `screw`, or a
/// spring on a joint.
fn screwed(s: &Scene) -> bool {
    s.bodies
        .iter()
        .any(|b| b.kind == involve_scene::Kind::Screw)
        || s.tendons
            .as_ref()
            .is_some_and(|t| !t.joint_springs.is_empty())
}

/// Rung X.2's skip in the walks of the rungs before it, as
/// [`looped_skipped`] is rung W.2's: a scene with a screw or a joint spring
/// is written as the screw's version (its own walk,
/// `screws_leave_every_scene_before_them_byte_identical`, holds the rest).
fn screwed_skipped(s: &Scene, p: &std::path::Path) -> bool {
    if !screwed(s) {
        return false;
    }
    assert_eq!(
        j(&s.old_json()).get("involve_scene"),
        Some(&Json::Int(involve_scene::SCREW_SCENE_VERSION)),
        "{}: a scene with a screw or a joint spring written as the screw's version",
        p.display()
    );
    true
}

/// A scene with a contact (rung Y.2's field; rung Y.1's ladder cases the
/// first committed ones): its scenario gives `contacts`, not null (an empty
/// list raises the version as one contact does).
fn contacted(s: &Scene) -> bool {
    s.legacy_doc()
        .get("scenario")
        .and_then(|x| x.get("contacts"))
        .is_some_and(|c| !matches!(c, Json::Null))
}

/// Rung Y.2's skip in the walks of the rungs before it, as
/// [`screwed_skipped`] is rung X.2's: a scene with a contact is written as
/// the contact's version (its own walk,
/// `contacts_leave_every_scene_before_them_byte_identical`, holds the rest).
fn contacted_skipped(s: &Scene, p: &std::path::Path) -> bool {
    if !contacted(s) {
        return false;
    }
    assert_eq!(
        j(&s.old_json()).get("involve_scene"),
        Some(&Json::Int(involve_scene::CONTACT_SCENE_VERSION)),
        "{}: a scene with a contact written as the contact's version",
        p.display()
    );
    true
}

/// A scene with a law (rung Z.2's field; rung Z.1's ladder cases the first
/// committed in its fields): its `tendons` gives `laws`, not null (an empty
/// list raises the version as one law does).
fn lawed(s: &Scene) -> bool {
    s.legacy_doc()
        .get("tendons")
        .and_then(|t| t.get("laws"))
        .is_some_and(|c| !matches!(c, Json::Null))
}

/// Rung Z.2's skip in the walks of the rungs before it, as
/// [`contacted_skipped`] is rung Y.2's: a scene with a law is written as the
/// law's version (its own walk,
/// `laws_leave_every_scene_before_them_byte_identical`, holds the rest).
/// Until rung Z.2 the reader refused such a scene, and each walk skipped it
/// at its parse; this skip keeps the walks over the same scenes.
fn lawed_skipped(s: &Scene, p: &std::path::Path) -> bool {
    if !lawed(s) {
        return false;
    }
    assert_eq!(
        j(&s.old_json()).get("involve_scene"),
        Some(&Json::Int(involve_scene::LAW_SCENE_VERSION)),
        "{}: a scene with a law written as the law's version",
        p.display()
    );
    true
}

/// A scene with a joint's pin (rung AA.2's fields: a `tendons.joints[]`
/// entry giving `pin_radius` or `pin`, not null; rung AA.1's
/// `chain_pendulum` the first committed in them).
fn pinned(s: &Scene) -> bool {
    matches!(
        s.legacy_doc().get("tendons").and_then(|t| t.get("joints")),
        Some(Json::Array(a)) if a.iter().any(|x| {
            ["pin_radius", "pin"]
                .iter()
                .any(|k| x.get(k).is_some_and(|v| !matches!(v, Json::Null)))
        })
    )
}

/// The skips of the rungs after X.2 (Y.2's contacts, Z.2's laws, AA.2's
/// pins, AB.2's belts, AC.2's joints of more than one coordinate, AD.2's
/// force laws), each
/// written as its own version and held by its own walk.
fn newer_skipped(s: &Scene, p: &std::path::Path) -> bool {
    since_pin_skipped(s, p) || lawed_skipped(s, p) || contacted_skipped(s, p)
}

/// The skips of rung AA.2 and after (AA.2's pins, AB.2's belts, AC.2's
/// joints of more than one coordinate, AD.2's force laws) in the walks of
/// the rungs before them, each written as its own version.
fn since_pin_skipped(s: &Scene, p: &std::path::Path) -> bool {
    forced_skipped(s, p) || jointed_skipped(s, p) || belted_skipped(s, p) || pinned_skipped(s, p)
}

/// A scene with a joint of more than one coordinate (rung AC.2's kinds and
/// fields: a `ball`, `cylindrical` or `universal` body, a body's `point`,
/// `axis_a` or `axis_b`, a drive's `on`, a `free` body beside `tendons`;
/// rung AC.1's cases, and Q.7's `conical_pendulum` and `free_drop`, the
/// first committed in them).
fn jointed(s: &Scene) -> bool {
    use involve_scene::Kind;
    s.bodies.iter().any(|b| {
        matches!(b.kind, Kind::Ball | Kind::Cylindrical | Kind::Universal)
            || (b.kind == Kind::Free && s.tendons.is_some())
            || b.point.is_some()
            || b.axis_a.is_some()
            || b.axis_b.is_some()
    }) || s.drives.iter().any(|d| d.on.is_some())
}

/// Rung AC.2's skip in the walks of the rungs before it, as
/// [`belted_skipped`] is rung AB.2's: a scene with a joint of more than one
/// coordinate is written as that version (its own walk,
/// `joints_leave_every_scene_before_them_byte_identical`, holds the rest).
/// Until rung AC.2 the reader refused such a scene, and each walk skipped it
/// at its parse; this skip keeps the walks over the same scenes.
fn jointed_skipped(s: &Scene, p: &std::path::Path) -> bool {
    if !jointed(s) {
        return false;
    }
    assert_eq!(
        j(&s.old_json()).get("involve_scene"),
        Some(&Json::Int(involve_scene::BALL_SCENE_VERSION)),
        "{}: a scene with a joint of more than one coordinate written as its version",
        p.display()
    );
    true
}

/// A scene that gives a body's `shape` (rung AH.8's display field; rung
/// AH.9's `docs/examples/23-shapes` the first committed one).
fn shaped(s: &Scene) -> bool {
    s.bodies.iter().any(|b| b.shape.is_some())
}

/// Rung AH.9's skip in the walks of the rungs before it, as
/// [`forced_skipped`] is rung AD.2's: a scene with a shape is written as
/// the display version, and `shapes.rs`'s
/// `the_committed_shapes_example_is_written_at_the_display_version` holds
/// it to that, a fixed point; the walks before it keep the same scenes.
fn shaped_skipped(s: &Scene, p: &std::path::Path) -> bool {
    if !shaped(s) {
        return false;
    }
    assert_eq!(
        j(&s.old_json()).get("involve_scene"),
        Some(&Json::Int(involve_scene::DISPLAY_SCENE_VERSION)),
        "{}: a scene with a shape written as the display version",
        p.display()
    );
    true
}

/// A scene with a force law (rung AD.2's field: its `tendons` gives
/// `forces`, not null; an empty list raises the version as one law does;
/// rung AD.1's three cases the first committed in its fields).
fn forced(s: &Scene) -> bool {
    s.legacy_doc()
        .get("tendons")
        .and_then(|t| t.get("forces"))
        .is_some_and(|c| !matches!(c, Json::Null))
}

/// Rung AD.2's skip in the walks of the rungs before it, as
/// [`jointed_skipped`] is rung AC.2's: a scene with a force law is written
/// as the force law's version (its own walk,
/// `forces_leave_every_scene_before_them_byte_identical`, holds the rest).
/// Until rung AD.2 the reader refused such a scene, and each walk skipped
/// it at its parse; this skip keeps the walks over the same scenes.
fn forced_skipped(s: &Scene, p: &std::path::Path) -> bool {
    // rung AH.9: every walk's chain of skips ends here, so a scene that
    // gives a body's shape (`docs/examples/23-shapes`, the one committed)
    // leaves every walk at this point, held by its own (`shapes.rs`)
    if shaped_skipped(s, p) {
        return true;
    }
    if !forced(s) {
        return false;
    }
    assert_eq!(
        j(&s.old_json()).get("involve_scene"),
        Some(&Json::Int(involve_scene::FORCE_SCENE_VERSION)),
        "{}: a scene with a force law written as the force law's version",
        p.display()
    );
    true
}

/// A scene with a belt (rung AB.2's fields: a cord's `closed` or a node's
/// `teeth`, not null; rung AB.1's three belt cases the first committed in
/// them).
fn belted(s: &Scene) -> bool {
    let given = |x: &Json, k: &str| x.get(k).is_some_and(|v| !matches!(v, Json::Null));
    matches!(
        s.legacy_doc().get("tendons").and_then(|t| t.get("cables")),
        Some(Json::Array(a)) if a.iter().any(|c| {
            given(c, "closed")
                || matches!(c.get("nodes"), Some(Json::Array(n)) if n.iter().any(|x| given(x, "teeth")))
        })
    )
}

/// Rung AB.2's skip in the walks of the rungs before it, as
/// [`pinned_skipped`] is rung AA.2's: a scene with a belt is written as the
/// belt's version (its own walk,
/// `belts_leave_every_scene_before_them_byte_identical`, holds the rest).
/// Until rung AB.2 the reader refused such a scene, and each walk skipped it
/// at its parse; this skip keeps the walks over the same scenes.
fn belted_skipped(s: &Scene, p: &std::path::Path) -> bool {
    if !belted(s) {
        return false;
    }
    assert_eq!(
        j(&s.old_json()).get("involve_scene"),
        Some(&Json::Int(involve_scene::BELT_SCENE_VERSION)),
        "{}: a scene with a belt written as the belt's version",
        p.display()
    );
    true
}

/// Rung AA.2's skip in the walks of the rungs before it, as
/// [`lawed_skipped`] is rung Z.2's: a scene with a joint's pin is written as
/// the pin's version (its own walk,
/// `pins_leave_every_scene_before_them_byte_identical`, holds the rest).
/// Until rung AA.2 the reader refused such a scene, and each walk skipped it
/// at its parse; this skip keeps the walks over the same scenes.
fn pinned_skipped(s: &Scene, p: &std::path::Path) -> bool {
    if !pinned(s) {
        return false;
    }
    assert_eq!(
        j(&s.old_json()).get("involve_scene"),
        Some(&Json::Int(involve_scene::PIN_SCENE_VERSION)),
        "{}: a scene with a joint's pin written as the pin's version",
        p.display()
    );
    true
}

/// The version a twisted scene is written as: the runner's with a runner
/// or a `bears_on` (rung K.2), else the twist's (rung J.1).
fn twisted_version(s: &Scene) -> i64 {
    if runners(s) {
        involve_scene::RUNNER_SCENE_VERSION
    } else {
        involve_scene::TWIST_SCENE_VERSION
    }
}

/// Rung E.2's field leaves every scene before it as it was: each scene
/// the golden runs run (Involve's written form, `tests/golden/`) reads and
/// writes back to its own bytes, as it did before `tendons.springs[]` existed (the writer writes
/// the document as read, so a scene without springs gains no key); and a
/// scene with springs (the ladder's five cases) writes a form that reads
/// back to itself, its springs as written, key for key (rung Q.1: the
/// spring's five cases and `drawer_slide`, named, so the next case to bring
/// a spring is named in the failure).  The smoke subset's spring run reads
/// `docs/examples/10-spring` since rung AN.3, so it is held here to its
/// spring and to a written form that reads back to itself.
#[test]
fn springs_leave_every_scene_before_them_byte_identical() {
    let root = involve_testkit::repo_root();
    let mut written = 0;
    for p in scenes_under(&root.join("tests/golden")) {
        let text = std::fs::read_to_string(&p).unwrap();
        let s = Scene::load(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
        // no golden scene has a spring; the smoke subset's spring run (rung
        // E.5, 1.6.0) kept a written-form copy of docs/examples/10-spring
        // here until rung AN.3, and reads the docs example since (below)
        let sprung = s.tendons.as_ref().is_some_and(|t| !t.springs.is_empty());
        assert!(
            !sprung,
            "{}: no scene under tests/golden has a spring (the smoke subset's spring run \
             reads docs/examples/10-spring since rung AN.3)",
            p.display()
        );
        assert_eq!(own_text(&s), text, "{}: read and written", p.display());
        written += 1;
    }
    assert!(written >= 58, "the golden runs: {written} scenes");
    // the smoke subset's spring run's scene (rung AN.3: the docs example):
    // it has its spring, and its written form reads back to itself
    let scene_file = involve_testkit::smoke_scene("T1/spring");
    let s = Scene::load(&scene_file).unwrap_or_else(|e| panic!("{}: {e}", scene_file.display()));
    assert!(
        s.tendons.as_ref().is_some_and(|t| !t.springs.is_empty()),
        "{}: the smoke subset's spring run has a spring",
        scene_file.display()
    );
    let w = s.old_json();
    let again = Scene::parse(&w, Some(scene_file.clone()))
        .unwrap_or_else(|e| panic!("{}: written form: {e}", scene_file.display()));
    assert_eq!(
        again.old_json(),
        w,
        "{}: written and read",
        scene_file.display()
    );
    // rung Q.2: a case on ladders.rs's RED is written in a capability's proposed fields, which the
    // reader refuses by name (the harness holds that it does), so it is skipped by name here, not
    // by its read failing: a live scene the reader refuses still fails below.  Rung AB.2: the
    // RED cases the reader takes (RED_READ, the belt's three, which the model refuses) are walked
    let red = red_ladder_cases();
    let ladders: Vec<_> = scenes_under(&root.join(CASES_DIR))
        .into_iter()
        .filter(|p| !red.contains(&case_of(p)) || RED_READ.contains(&case_of(p).as_str()))
        .collect();
    let mut sprung = std::collections::BTreeSet::new();
    for p in &ladders {
        // rung K.1's skip of its three red cases, which the reader refused by a field's name,
        // is lifted: rung K.2's reader reads every ladder scene but RED's (above)
        let s = Scene::load(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
        let n = s.tendons.as_ref().map_or(0, |t| t.springs.len());
        if n == 0 {
            continue;
        }
        sprung.insert(case_of(p));
        let once = s.old_json();
        let again = Scene::parse(&once, None).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
        assert_eq!(again.old_json(), once, "{}: a fixed point", p.display());
        assert_eq!(again.tendons, s.tendons, "{}: its tendons", p.display());
        // rung AN.6: the file is version 19, its springs a list of the top level, the old
        // written form's `tendons.springs`
        let src = json::loads(&std::fs::read_to_string(p).unwrap()).unwrap();
        let springs = |d: &Json| d.get("tendons").and_then(|t| t.get("springs")).cloned();
        assert_eq!(
            springs(again.doc()),
            src.get("springs").cloned(),
            "{}: the springs as written",
            p.display()
        );
    }
    // the ladder scenes that read with a spring (rung Q.1, 1.11.0): the spring's cases (rung
    // E.2), the folders named spring_*, and drawer_slide; a case that brings a spring later is
    // added here in the commit that turns it green: rung Y.4's contact_detent, its plunger's
    // spring between points (contact_snap's springs are on joints, typed apart from these as
    // the torsion cases' are); rung Z.3's cam_lift, its follower's return spring; rung Z.4's
    // cam_liftoff, its two followers' (off RED); rung AI.7's contact_latch_trip (#15's blade
    // spring, between a point and the world); rung AM.4's law_seated_drift and
    // law_open_reach_halved (#38's bow, between the hand and the plug); rung AM.8's
    // determined_pair_at_bound (#37's centring spring, between the shuttle and the world)
    let want: std::collections::BTreeSet<String> = ladders
        .iter()
        .map(|p| case_of(p))
        .filter(|n| n.starts_with("spring_"))
        .chain([
            "drawer_slide".to_string(),
            "contact_detent".to_string(),
            "cam_lift".to_string(),
            "cam_liftoff".to_string(),
            "contact_latch_trip".to_string(),
            "law_seated_drift".to_string(),
            "law_open_reach_halved".to_string(),
            "determined_pair_at_bound".to_string(),
        ])
        .collect();
    assert_eq!(sprung, want, "the ladder scenes with a spring");
}

/// The cases on `crates/involve/tests/ladders.rs`'s `RED` (rung Q.2): its
/// rows, one a line, each `("case", "capability", "field"),`, the first
/// string of each.  `files.rs`'s `red_ladder_cases` reads the same list the
/// same way and holds each row to its three columns; this walk needs the
/// names only, and holds that each is a folder under `tests/cases/`.
fn red_ladder_cases() -> Vec<String> {
    let root = involve_testkit::repo_root();
    let harness = std::fs::read_to_string(root.join("crates/involve/tests/ladders.rs")).unwrap();
    let at = harness
        .find("const RED: &[(&str, &str, &str)] = &[")
        .expect("ladders.rs's RED, of three columns");
    let list = &harness[at..at + harness[at..].find("\n];").unwrap()];
    let names: Vec<String> = list
        .lines()
        .skip(1)
        .filter_map(|l| l.trim().strip_prefix("(\""))
        .map(|l| l[..l.find('"').unwrap()].to_string())
        .collect();
    for n in &names {
        assert!(
            root.join(CASES_DIR).join(n).join("scene.json").is_file(),
            "ladders.rs's RED names {n}, which is no folder under tests/cases/"
        );
    }
    names
}

/// A ladder scene's case: the name of its folder under `tests/cases/`.
fn case_of(p: &std::path::Path) -> String {
    p.parent().and_then(std::path::Path::file_name).map_or_else(
        || panic!("{}: a case's folder", p.display()),
        |n| n.to_string_lossy().into_owned(),
    )
}

/// A spring scene to edit (rung E.3): the ladder's preloaded spring, its
/// travel given, as a document (rung AN.6: version 19, its springs at the
/// top level).  `involve migrate` dropped the case's stay, the cord
/// `frame` between its two fixed bodies `Top` and `Frame`, and the two
/// bodies only it named; they are restored here as 1.27.0's file had
/// them (first in `bodies`, the cord the scene's one), so the tests that
/// colour the case's cord and its first body, and take its spring off,
/// edit the scene they did.
fn spring_doc() -> Json {
    let p = involve_testkit::repo_root().join(format!("{CASES_DIR}/spring_preload/scene.json"));
    let mut d = j(&std::fs::read_to_string(p).unwrap());
    assert!(
        d.get("cords").is_none(),
        "spring_preload's stay is back in its file"
    );
    let Json::Array(bodies) = at(&mut d, &["bodies"]) else {
        panic!("a list of bodies")
    };
    bodies.splice(
        0..0,
        [
            j(r#"{"name": "Top", "kind": "fixed"}"#),
            j(r#"{"name": "Frame", "kind": "fixed", "position": [0.05, 0, 0]}"#),
        ],
    );
    *at(&mut d, &["cords"]) = j(r#"[{"name": "frame", "EA": 2000, "diameter": 0.001,
        "nodes": [{"type": "end", "body": "Top", "point": [0, 0, 0]},
                  {"type": "end", "body": "Frame", "point": [0, 0, 0]}]}]"#);
    let sp = at(&mut d, &["springs"]);
    let Json::Array(list) = sp else {
        panic!("a list of springs")
    };
    let Json::Object(kv) = &mut list[0] else {
        panic!("a spring")
    };
    kv.push(("min_length".into(), Json::Float(0.05)));
    kv.push(("max_length".into(), Json::Float(0.2)));
    d
}

/// Rung E.3 raised the version with the field: a scene with a spring is
/// written as `SPRING_SCENE_VERSION` (4), whatever version it states (the
/// ladder's scenes say 3), and one whose springs list is empty, or that has
/// none, as `TENDON_SCENE_VERSION` (3), as before; the version just past
/// the reader's is refused by its number.
#[test]
fn a_spring_raises_the_version_written() {
    // rung AN.6: the old writer's versions are held on the old written form of the version-19
    // case (`common::old_doc`), stating 3 as the case's file did before `involve migrate`
    // rewrote it (the old form states the version it is written as, 4 here)
    let mut d = common::old_doc(&spring_doc());
    *at(&mut d, &["involve_scene"]) = Json::Int(involve_scene::TENDON_SCENE_VERSION);
    let text = json::dumps(&d, &DumpOptions::scene());
    let s = Scene::parse(&text, None).unwrap();
    assert_eq!(s.read_version, 3);
    let written = j(&s.old_json());
    assert_eq!(
        written.get("involve_scene"),
        Some(&Json::Int(involve_scene::SPRING_SCENE_VERSION))
    );
    assert_eq!(involve_scene::SPRING_SCENE_VERSION, 4);
    assert!(involve_scene::READ_VERSIONS.contains(&involve_scene::SPRING_SCENE_VERSION));
    // read back as 4: the same scene
    let again = Scene::parse(&s.old_json(), None).unwrap();
    assert_eq!(again.read_version, involve_scene::SPRING_SCENE_VERSION);
    assert_eq!(again.tendons, s.tendons);
    // no spring: 3, as every tendon scene before (the stay `spring_doc` restores the element left)
    let mut none = d.clone();
    *at(&mut none, &["tendons", "springs"]) = j("[]");
    let s = Scene::parse(&json::dumps(&none, &DumpOptions::scene()), None).unwrap();
    assert_eq!(
        j(&s.old_json()).get("involve_scene"),
        Some(&Json::Int(involve_scene::TENDON_SCENE_VERSION))
    );
}

/// A spring's travel (rung E.3): read as written, each end refused by name
/// when it is not a length > 0, and the pair refused by the validator when
/// the shortest is not under the longest.
#[test]
fn a_springs_travel_is_read_and_refused_by_name() {
    let d = spring_doc();
    let s = Scene::parse(&json::dumps(&d, &DumpOptions::scene()), None).unwrap();
    s.validate().unwrap();
    let sp = &s.tendons.as_ref().unwrap().springs[0];
    assert_eq!((sp.min_length, sp.max_length), (Some(0.05), Some(0.2)));
    assert!(!sp.beyond_travel(0.05) && !sp.beyond_travel(0.2) && !sp.beyond_travel(0.1));
    assert!(sp.beyond_travel(0.049) && sp.beyond_travel(0.21) && sp.beyond_travel(f64::NAN));
    let refusal = |edit: &dyn Fn(&mut Json), field: &str, says: &str| {
        let mut e = d.clone();
        edit(&mut e);
        let text = json::dumps(&e, &DumpOptions::scene());
        let err = match Scene::parse(&text, None) {
            Err(err) => err,
            Ok(s) => s.validate().unwrap_err(),
        };
        let msg = err.to_string();
        assert!(err.field.contains(field), "{msg}: expected at {field}");
        assert!(msg.contains(says), "{msg:?} does not say {says:?}");
    };
    let set = |key: &'static str, v: &'static str| {
        move |e: &mut Json| *at(e, &["springs", "0", key]) = j(v)
    };
    refusal(
        &set("min_length", "0"),
        "springs[0](spring).min_length",
        "a length > 0",
    );
    refusal(
        &set("max_length", "-1"),
        "springs[0](spring).max_length",
        "a length > 0",
    );
    refusal(
        &set("min_length", "\"x\""),
        "springs[0](spring).min_length",
        "found \"x\"",
    );
    refusal(
        &set("min_length", "0.3"),
        "springs[0](spring).max_length",
        "a longest length over min_length",
    );
    refusal(
        &set("max_length", "1e6"),
        "springs[0](spring).max_length",
        "<= 1000 m",
    );
    refusal(&set("preload", "1e9"), "springs[0](spring).preload", "N");
}

/// A spring's stiffness and damping bounds (rung E.5, 1.6.0, closing rung
/// E.3's limit that they had none): each read within its bound and
/// refused by name past it, the words the bound's own.
#[test]
fn a_springs_stiffness_and_damping_are_bounded_by_name() {
    use involve_scene::validate::{SPRING_DAMPING, STIFFNESS};
    let d = spring_doc();
    let with = |key: &str, v: f64| {
        let mut e = d.clone();
        *at(&mut e, &["springs", "0", key]) = Json::Float(v);
        Scene::parse(&json::dumps(&e, &DumpOptions::scene()), None)
            .unwrap()
            .validate()
    };
    // at the top of each bound: read
    with("stiffness", STIFFNESS.hi).unwrap();
    with("damping", SPRING_DAMPING.hi).unwrap();
    with("damping", SPRING_DAMPING.lo).unwrap();
    // past it: refused at the field, naming the bound
    for (key, v, unit) in [
        ("stiffness", STIFFNESS.hi * 10.0, STIFFNESS.unit),
        ("damping", SPRING_DAMPING.hi * 10.0, SPRING_DAMPING.unit),
    ] {
        let err = with(key, v).unwrap_err();
        let msg = err.to_string();
        assert!(
            err.field.contains(&format!("springs[0](spring).{key}")),
            "{msg}: expected at {key}"
        );
        assert!(msg.contains(unit), "{msg:?} names the bound's unit {unit}");
    }
}

// -- rung F.3 (1.7.0): a spring's sizes and the colours ------------------------

/// The ladder's preloaded spring with rung F.3's fields: its sizes and a
/// colour, a colour on its tendon cable and on its first body (rung AN.6:
/// version 19, the cord and the spring at the top level).
fn sized_doc() -> Json {
    let mut d = spring_doc();
    for (key, v) in [
        ("diameter", "0.006"),
        ("wire_diameter", "0.0008"),
        ("turns", "7.5"),
        ("color", "\"#c0ffee\""),
    ] {
        *at(&mut d, &["springs", "0", key]) = j(v);
    }
    *at(&mut d, &["cords", "0", "color"]) = j("\"#FF8800\"");
    *at(&mut d, &["bodies", "0", "color"]) = j("\"#3366cc\"");
    d
}

/// `doc` read as a file holding its text would be, then validated: the
/// scene, or the refusal.
fn read_valid(doc: &Json) -> Result<Scene, involve_scene::SceneError> {
    let s = Scene::parse(&json::dumps(doc, &DumpOptions::scene()), None)?;
    s.validate()?;
    Ok(s)
}

/// Rung F.3: a spring's `diameter`, `wire_diameter` and `turns` and the
/// `color` of a body, a tendon cable and a spring are read as written (the
/// colour's text as given, either case), and each is refused by name: a
/// size not > 0 by the reader, past its bound by the validator in the
/// bound's words (`DIAMETER`, `TURNS`), a colour that is not `#rrggbb`, and
/// a null where the section refuses one.
#[test]
fn sizes_and_colours_are_read_and_refused_by_name() {
    use involve_scene::validate::{DIAMETER, TURNS};
    let d = sized_doc();
    let s = read_valid(&d).unwrap();
    let t = s.tendons.as_ref().unwrap();
    let sp = &t.springs[0];
    assert_eq!(
        (sp.diameter, sp.wire_diameter, sp.turns),
        (Some(0.006), Some(0.0008), Some(7.5))
    );
    assert_eq!(sp.color.as_deref(), Some("#c0ffee"));
    assert_eq!(t.cables[0].color.as_deref(), Some("#FF8800"));
    assert_eq!(s.bodies[0].color.as_deref(), Some("#3366cc"));
    assert!(s.bodies[1..].iter().all(|b| b.color.is_none()));
    // without them: none
    let plain = read_valid(&spring_doc()).unwrap();
    let sp = &plain.tendons.as_ref().unwrap().springs[0];
    assert_eq!(
        (sp.diameter, sp.wire_diameter, sp.turns, sp.color.as_deref()),
        (None, None, None, None)
    );
    let refusal = |path: &[&str], v: &str, field: &str, says: &str| {
        let mut e = d.clone();
        *at(&mut e, path) = j(v);
        let err = read_valid(&e).expect_err(&format!("{path:?} = {v} read"));
        let msg = err.to_string();
        assert!(err.field.contains(field), "{msg}: expected at {field}");
        assert!(msg.contains(says), "{msg:?} does not say {says:?}");
    };
    let spring = |key: &'static str| ["springs", "0", key];
    for key in ["diameter", "wire_diameter", "turns"] {
        let field = format!("springs[0](spring).{key}");
        refusal(&spring(key), "0", &field, "> 0");
        refusal(&spring(key), "-0.001", &field, "> 0");
        refusal(&spring(key), "\"6 mm\"", &field, "a number");
        refusal(&spring(key), "null", &field, "left out");
    }
    // the bounds, in their words, at the top and past it
    let mut top = d.clone();
    *at(&mut top, &spring("diameter")) = Json::Float(DIAMETER.hi);
    *at(&mut top, &spring("turns")) = Json::Float(TURNS.hi);
    read_valid(&top).unwrap();
    for (key, past, l) in [
        ("diameter", DIAMETER.hi * 10.0, DIAMETER),
        ("wire_diameter", DIAMETER.hi * 10.0, DIAMETER),
        ("wire_diameter", DIAMETER.lo / 10.0, DIAMETER),
        ("turns", TURNS.hi * 10.0, TURNS),
    ] {
        refusal(
            &spring(key),
            &past.to_string(),
            &format!("springs[0](spring).{key}"),
            &l.expected(),
        );
    }
    // a colour: "#" and six hexadecimal digits, nothing else
    for bad in [
        "\"red\"",
        "\"#ff880\"",
        "\"#ff88000\"",
        "\"ff8800\"",
        "\"#gg8800\"",
        "\"#ff8800 \"",
        "\"#f80\"",
        "7",
        "[255, 136, 0]",
    ] {
        refusal(&spring("color"), bad, "springs[0](spring).color", "#rrggbb");
        refusal(&["cords", "0", "color"], bad, ".color", "#rrggbb");
        refusal(&["bodies", "0", "color"], bad, "bodies[0]", "#rrggbb");
    }
    // null: refused in the tendons section (as its other optional fields), not given for a body
    refusal(
        &spring("color"),
        "null",
        "springs[0](spring).color",
        "left out",
    );
    refusal(&["cords", "0", "color"], "null", ".color", "left out");
    let mut nulled = d.clone();
    *at(&mut nulled, &["bodies", "0", "color"]) = Json::Null;
    assert_eq!(read_valid(&nulled).unwrap().bodies[0].color, None);
    // a field of that name nowhere else: a particle cable has none, and a node only a wrap's or a
    // drum's since rung AH.3 (1.23.0), refused on an end by name
    refusal(
        &["cords", "0", "nodes", "0", "color"],
        "\"#ffffff\"",
        "nodes[0]",
        "a wrap or a drum node's only",
    );
}

/// Rung F.3 raised the version with the fields, as rung E.3 did for a
/// spring: a scene that gives a spring's size, a body's colour, a tendon
/// cable's or a spring's is written as `APPEARANCE_SCENE_VERSION` (5),
/// and reads back as itself; one that gives none, or a body's colour as
/// null, is written as before, with no `color` key; 5 is read (and the
/// version after it refused by its number until rung J.1 made it the
/// twist's).
#[test]
fn a_size_or_a_colour_raises_the_version_written() {
    use involve_scene::{APPEARANCE_FIELDS, APPEARANCE_SCENE_VERSION, READ_VERSIONS};
    assert_eq!(APPEARANCE_SCENE_VERSION, 5);
    // the newest read was this one until rung J.1 added the twist's, the one after it (and
    // rung K.2 the runner's after that, rung U.2 the coupling's after that, rung W.2 the loop's
    // after that)
    assert!(READ_VERSIONS.contains(&(APPEARANCE_SCENE_VERSION + 1)));
    assert!(
        READ_VERSIONS
            .iter()
            .all(|v| *v <= involve_scene::STRICT_SCENE_VERSION)
    );
    let version = |doc: &Json| {
        let s = read_valid(doc).unwrap();
        let w = j(&s.old_json());
        // a fixed point: read back, the same scene and the same bytes
        let again = Scene::parse(&s.old_json(), None).unwrap();
        assert_eq!(again.old_json(), s.old_json());
        assert_eq!(again.tendons, s.tendons);
        assert_eq!(again.bodies, s.bodies);
        match w.get("involve_scene") {
            Some(Json::Int(v)) => *v,
            x => panic!("{x:?}"),
        }
    };
    // rung AN.6: the old writer's versions on the old written form of the version-19 case
    // (`common::old_doc`), where `APPEARANCE_FIELDS`' lists (`tendons.cables`, ...) stand
    let base = common::old_doc(&spring_doc());
    assert_eq!(version(&base), involve_scene::SPRING_SCENE_VERSION);
    assert_eq!(
        version(&common::old_doc(&sized_doc())),
        APPEARANCE_SCENE_VERSION
    );
    // each field alone raises it
    let mut alone = 0;
    for (list, keys) in APPEARANCE_FIELDS {
        for key in *keys {
            let mut d = base.clone();
            let mut path: Vec<&str> = list.split('.').collect();
            path.extend(["0", key]);
            *at(&mut d, &path) = if *key == "color" {
                j("\"#123abc\"")
            } else {
                j("0.004")
            };
            assert_eq!(version(&d), APPEARANCE_SCENE_VERSION, "{list}[0].{key}");
            alone += 1;
        }
    }
    assert_eq!(alone, 1 + 1 + 4, "a body's, a cable's, a spring's four");
    // a body's colour on a scene without tendons: 5, where it was 2
    let mut untendoned = j(&fixture("scene_v2_body.json"));
    let was = version(&untendoned);
    assert_eq!(was, involve_scene::SCENE_VERSION);
    *at(&mut untendoned, &["bodies", "0", "color"]) = j("\"#000000\"");
    assert_eq!(version(&untendoned), APPEARANCE_SCENE_VERSION);
    // null is not given: the version and the bytes of before
    let mut nulled = base.clone();
    *at(&mut nulled, &["bodies", "0", "color"]) = Json::Null;
    let a = read_valid(&base).unwrap().old_json();
    let b = read_valid(&nulled).unwrap().old_json();
    assert_eq!(a, b);
    assert!(!a.contains("\"color\""), "{a}");
    // a file stating 5 is read; the next is refused by its number
    let mut five = base.clone();
    *at(&mut five, &["involve_scene"]) = Json::Int(APPEARANCE_SCENE_VERSION);
    let s = read_valid(&five).unwrap();
    assert_eq!(s.read_version, APPEARANCE_SCENE_VERSION);
    // (no new field: written as the scene's own content says, 4)
    assert_eq!(version(&five), involve_scene::SPRING_SCENE_VERSION);
    // (since rung J.1 the version after 5 is read, and the one past the newest refused,
    // `a_twist_raises_the_version_written`)
    let mut six = base.clone();
    *at(&mut six, &["involve_scene"]) = Json::Int(APPEARANCE_SCENE_VERSION + 1);
    assert_eq!(version(&six), involve_scene::SPRING_SCENE_VERSION);
}

/// Rung F.3's fields leave every scene before them as it was (ground rule
/// 2): every scene the repository runs or ships, and in the full tier
/// every scene of the reference set, reads and is written as a fixed point
/// with no `color` key it did not have and the version 1.6.0 wrote it as
/// (4 with a spring, 3 with tendons, else 2); and each one whose file is
/// Involve's written form (the golden runs, the smoke subset) is written
/// back to its own bytes.  The before-and-after digests of every written
/// form are rung F.3's record.
#[test]
fn sizes_and_colours_leave_every_scene_before_them_byte_identical() {
    let root = involve_testkit::repo_root();
    let mut dirs = vec![
        root.join("tests/golden"),
        root.join(CASES_DIR),
        root.join("docs/examples"),
    ];
    if let Some(r) = involve_testkit::reference("every reference scene written as before") {
        dirs.push(r);
    }
    let (mut n, mut own) = (0, 0);
    for p in dirs.iter().flat_map(|d| scenes_under(d)) {
        let text = std::fs::read_to_string(&p).unwrap();
        let Ok(doc) = json::loads(&text) else {
            continue;
        };
        if !matches!(doc.get("bodies"), Some(Json::Array(_))) {
            continue;
        }
        let Ok(s) = Scene::parse(&text, Some(p.clone())) else {
            continue;
        };
        if since_pin_skipped(&s, &p)
            || lawed_skipped(&s, &p)
            || contacted_skipped(&s, &p)
            || screwed_skipped(&s, &p)
            || looped_skipped(&s, &p)
            || coupled_skipped(&s, &p)
        {
            continue;
        }
        // rung J.2's twisted ladder cases come after this rule: written as the twist's version,
        // held by their own (`a_twist_raises_the_version_written`); rung K.1's, with a runner or
        // a bears_on, as the runner's (`a_runner_raises_the_version_written`)
        if twisted(&s) {
            assert_eq!(
                j(&s.old_json()).get("involve_scene"),
                Some(&Json::Int(twisted_version(&s))),
                "{}: a twisted scene written as its fields' version",
                p.display()
            );
            continue;
        }
        let written = s.old_json();
        let again = Scene::parse(&written, None).unwrap();
        assert_eq!(again.old_json(), written, "{}: a fixed point", p.display());
        assert!(
            !written.contains("\"color\"") || text.contains("\"color\""),
            "{}: a colour written that the file does not give",
            p.display()
        );
        let t = s.tendons.as_ref();
        let before = if t.is_some_and(|t| !t.springs.is_empty()) {
            involve_scene::SPRING_SCENE_VERSION
        } else if t.is_some() {
            involve_scene::TENDON_SCENE_VERSION
        } else {
            involve_scene::SCENE_VERSION
        };
        assert_eq!(
            j(&written).get("involve_scene"),
            Some(&Json::Int(before)),
            "{}: the version 1.6.0 wrote",
            p.display()
        );
        if p.starts_with(root.join("tests/golden")) {
            assert_eq!(own_text(&s), text, "{}: read and written", p.display());
            own += 1;
        }
        n += 1;
    }
    println!("{n} scenes written as before, {own} of them to their own bytes");
    assert!(
        own >= 58 && n > own,
        "{n} scenes, {own} in the written form"
    );
}

// -- the twisted segment (rung J.1, 1.9.0) ----------------------------------------------

/// The twisted scene to edit (rung J.1): a sleeve from a ring on a hinge to
/// a tip on a slide, twisted 10.8 turns at the scene's pose, its
/// `max_stretch` given and its `point` left out.
fn twist_doc() -> Json {
    j(&fixture("twist_scene.json"))
}

/// The path of the twisted scene's first node's twist, or of a key in it.
fn twist_at(key: Option<&'static str>) -> Vec<&'static str> {
    let mut p = vec!["cords", "0", "nodes", "0", "twist"];
    p.extend(key);
    p
}

/// `doc` edited by `edit` must be refused, at a field whose path contains
/// `field`, saying `says`.
fn twist_refused(doc: &Json, edit: impl FnOnce(&mut Json), field: &str, says: &str) {
    let mut d = doc.clone();
    edit(&mut d);
    let err = read_valid(&d).expect_err(&format!("read, but should be refused at {field}"));
    let msg = err.to_string();
    assert!(err.field.contains(field), "{msg}: expected at {field}");
    assert!(msg.contains(says), "{msg:?} does not say {says:?}");
    assert!(!err.expected.is_empty() && !err.found.is_empty(), "{msg}");
}

/// Rung J.1: a node's `twist` is read with the cylinder guide's names -
/// `radius`, `axis`, `point` (the body's origin when left out) - and its
/// own `turns` (0 when left out, a fraction kept) and `max_stretch`
/// (none when left out); a scene without one reads none.  Each is refused
/// by name (`a_twists_fields_are_refused_by_name`): a `radius` not > 0 and an `axis` of zero by the reader, as a
/// wrap's radius and a guide's axis are; the cylinder's three past `GUIDE`
/// in GUIDE's words, as a cylinder guide's numbers are; `turns` past
/// `TWIST_TURNS` and `max_stretch` outside `STRETCH` in theirs; a null
/// where the section refuses one, a field the twist does not have, a
/// twist that is not an object.
#[test]
fn a_twist_is_read_with_the_cylinder_guides_names_and_bounds() {
    let d = twist_doc();
    let scene = read_valid(&d).unwrap();
    let cable = &scene.tendons.as_ref().unwrap().cables[0];
    let w = cable.nodes[0]
        .twist
        .as_ref()
        .expect("the first node's twist");
    assert_eq!(
        (w.radius, w.turns, w.axis, w.point, w.max_stretch),
        (0.0137, 10.8, [0.0, 0.0, 1.0], [0.0; 3], Some(1.3))
    );
    assert!(cable.nodes[1].twist.is_none());
    // left out: turns 0, max_stretch none; given: the point as written
    let mut e = d.clone();
    remove(&mut e, &twist_at(Some("turns")));
    remove(&mut e, &twist_at(Some("max_stretch")));
    *at(&mut e, &twist_at(Some("point"))) = j("[0, 0.001, -0.002]");
    let scene = read_valid(&e).unwrap();
    let w = scene.tendons.as_ref().unwrap().cables[0].nodes[0]
        .twist
        .clone()
        .unwrap();
    assert_eq!(
        (w.turns, w.max_stretch, w.point),
        (0.0, None, [0.0, 0.001, -0.002])
    );
    // a scene without one: no node twisted
    let spring = read_valid(&spring_doc()).unwrap();
    assert!(
        spring.tendons.as_ref().unwrap().cables[0]
            .nodes
            .iter()
            .all(|n| n.twist.is_none())
    );
}

/// Rung J.1: each of a twist's fields refused by name (the documentation of
/// [`a_twist_is_read_with_the_cylinder_guides_names_and_bounds`] lists how).
#[test]
fn a_twists_fields_are_refused_by_name() {
    use involve_scene::validate::{GUIDE, STRETCH, TWIST_TURNS};
    let d = twist_doc();
    // the cylinder guide's names and bounds: the same three fields, GUIDE on each
    let field = |k: &str| format!("nodes[0](Ring).twist.{k}");
    let set = |k: &'static str, v: &str| {
        let v = j(v);
        move |d: &mut Json| *at(d, &twist_at(Some(k))) = v
    };
    for (k, v) in [
        ("radius", "0"),
        ("radius", "-0.01"),
        ("radius", "\"13.7 mm\""),
        ("axis", "[0, 0, 0]"),
        ("axis", "[0, 1]"),
        ("point", "\"origin\""),
        ("turns", "\"ten\""),
        ("max_stretch", "\"1.3\""),
    ] {
        let says = match (k, v) {
            ("radius", "\"13.7 mm\"") | ("turns" | "max_stretch", _) => "a number",
            ("radius", _) => "a twist's radius > 0",
            ("axis", "[0, 0, 0]") => "not zero",
            _ => "found",
        };
        twist_refused(&d, set(k, v), &field(k), says);
    }
    // null where the section refuses one, for each optional field
    for k in ["turns", "point", "max_stretch"] {
        twist_refused(&d, set(k, "null"), &field(k), "left out");
    }
    // the bounds, at their edges and past them, in their words
    let mut edge = d.clone();
    *at(&mut edge, &twist_at(Some("radius"))) = Json::Float(GUIDE.hi);
    *at(&mut edge, &twist_at(Some("point"))) = Json::Array(vec![Json::Float(GUIDE.lo); 3]);
    *at(&mut edge, &twist_at(Some("axis"))) = Json::Array(vec![Json::Float(GUIDE.hi); 3]);
    *at(&mut edge, &twist_at(Some("turns"))) = Json::Float(TWIST_TURNS.lo);
    *at(&mut edge, &twist_at(Some("max_stretch"))) = Json::Float(STRETCH.hi);
    read_valid(&edge).unwrap();
    let past = |k: &'static str, v: Json, l: &involve_scene::validate::Limit| {
        let path = twist_at(Some(k));
        twist_refused(
            &d,
            move |d: &mut Json| *at(d, &path) = v,
            &field(k),
            &l.expected(),
        );
    };
    let over = GUIDE.hi * 10.0;
    past("radius", Json::Float(over), &GUIDE);
    past(
        "axis",
        Json::Array(vec![Json::Float(0.0), Json::Float(0.0), Json::Float(over)]),
        &GUIDE,
    );
    past(
        "point",
        Json::Array(vec![Json::Float(-over), Json::Float(0.0), Json::Float(0.0)]),
        &GUIDE,
    );
    past("turns", Json::Float(TWIST_TURNS.hi * 10.0), &TWIST_TURNS);
    past("turns", Json::Float(TWIST_TURNS.lo * 10.0), &TWIST_TURNS);
    past("max_stretch", Json::Float(STRETCH.lo), &STRETCH);
    past("max_stretch", Json::Float(0.5), &STRETCH);
    // a percentage written as the ratio (128 for 1.28)
    past("max_stretch", Json::Float(128.0), &STRETCH);
    // a field the twist does not have, by name; a twist that is not an object
    twist_refused(&d, set("pitch", "0.001"), "twist.pitch", "twist");
    twist_refused(
        &d,
        |d: &mut Json| *at(d, &twist_at(None)) = j("10.8"),
        "nodes[0](Ring).twist",
        "a twist {",
    );
    twist_refused(
        &d,
        |d: &mut Json| *at(d, &twist_at(None)) = Json::Null,
        "nodes[0](Ring).twist",
        "left out",
    );
    for k in ["radius", "axis"] {
        twist_refused(
            &d,
            |d: &mut Json| remove(d, &twist_at(Some(k))),
            &field(k),
            "missing",
        );
    }
}

/// Rung J.1: the first release twists a segment between two `end` nodes, so
/// a twist is refused by name, at the node's `twist`, on a via, a wrap, a
/// drum and the route's last end, and on a first end whose route is not of
/// two ends (three nodes, or an end to a drum).
#[test]
fn a_twist_is_refused_by_name_off_a_routes_first_end() {
    let d = twist_doc();
    let tw = || at(&mut twist_doc(), &twist_at(None)).clone();
    // (rung K.2 widened the place to a segment beside a runner: with no runner, still this)
    let place = "a twist on a segment whose two nodes are each an 'end' or a 'runner' (the \
                 twisted node and the next: the first node of a route of two 'end' nodes";
    // on the last end: the twist moved to node 1
    twist_refused(
        &d,
        |d: &mut Json| {
            let w = tw();
            remove(d, &twist_at(None));
            *at(d, &["cords", "0", "nodes", "1", "twist"]) = w;
        },
        "nodes[1](Tip).twist",
        "the route's last node",
    );
    // on a via, a wrap: a node between the two, the twist on it (and none on the first)
    let between = [
        (
            "via",
            r#"{"type": "via", "body": "Hilt", "point": [0.0137, 0, 0.08]}"#,
        ),
        (
            "wrap",
            r#"{"type": "wrap", "body": "Hilt", "point": [0, 0, 0.08], "axis": [0, 1, 0],
                "radius": 0.005}"#,
        ),
    ];
    for (kind, node) in between {
        let mut e = d.clone();
        let w = tw();
        remove(&mut e, &twist_at(None));
        let Json::Array(nodes) = at(&mut e, &["cords", "0", "nodes"]) else {
            panic!("nodes")
        };
        let mut n = j(node);
        let Json::Object(kv) = &mut n else { panic!() };
        kv.push(("twist".into(), w));
        nodes.insert(1, n);
        twist_refused(&e, |_| {}, "nodes[1](Hilt).twist", &format!("{kind:?}"));
        let err = read_valid(&e).unwrap_err().to_string();
        assert!(err.contains(place), "{err}");
    }
    // on a drum: the route's first node a drum, the twist on it
    let drum = r#"{"type": "drum", "body": "Ring", "point": [0, 0, 0], "axis": [0, 0, 1],
                   "radius": 0.005, "wound": 6.0}"#;
    twist_refused(
        &d,
        |d: &mut Json| {
            let w = tw();
            let mut n = j(drum);
            let Json::Object(kv) = &mut n else { panic!() };
            kv.push(("twist".into(), w));
            *at(d, &["cords", "0", "nodes", "0"]) = n;
        },
        "nodes[0](Ring).twist",
        "\"drum\"",
    );
    // on the first end of a route of three nodes, and of an end to a drum
    twist_refused(
        &d,
        |d: &mut Json| {
            let Json::Array(nodes) = at(d, &["cords", "0", "nodes"]) else {
                panic!("nodes")
            };
            nodes.insert(1, j(between[0].1));
        },
        "nodes[0](Ring).twist",
        "a route of 3 nodes (end, via, end)",
    );
    twist_refused(
        &d,
        |d: &mut Json| {
            *at(d, &["cords", "0", "nodes", "1"]) = j(&drum.replace("\"Ring\"", "\"Tip\""));
        },
        "nodes[0](Ring).twist",
        "a route of 2 nodes (end, drum)",
    );
}

/// Rung J.1 raised the version with the field, as rungs E.3 and F.3 did: a
/// scene with a twist is written as `TWIST_SCENE_VERSION`, the one after
/// `APPEARANCE_SCENE_VERSION`, whatever version it states and whatever else
/// it gives (a spring's size or a colour beside it included), and reads
/// back as itself; the version is read, and the one after it refused by its
/// number in the words of the versions read.
#[test]
fn a_twist_raises_the_version_written() {
    use involve_scene::{APPEARANCE_SCENE_VERSION, READ_VERSIONS, TWIST_SCENE_VERSION};
    assert_eq!(TWIST_SCENE_VERSION, APPEARANCE_SCENE_VERSION + 1);
    // the newest read until rung K.2 added the runner's, the one after it
    assert!(READ_VERSIONS.contains(&TWIST_SCENE_VERSION));
    let written = |doc: &Json| {
        let s = read_valid(doc).unwrap();
        let w = s.old_json();
        let again = Scene::parse(&w, None).unwrap();
        assert_eq!(again.old_json(), w, "a fixed point");
        assert_eq!(again.tendons, s.tendons);
        assert_eq!(again.read_version, TWIST_SCENE_VERSION);
        // the twist as written, key for key
        let twist = |d: &Json| {
            d.get("tendons")
                .and_then(|t| t.get("cables"))
                .and_then(|c| match c {
                    Json::Array(a) => a[0].get("nodes").cloned(),
                    _ => None,
                })
        };
        assert_eq!(twist(again.doc()), twist(doc));
        match j(&w).get("involve_scene") {
            Some(Json::Int(v)) => *v,
            x => panic!("{x:?}"),
        }
    };
    // rung AN.6: the old writer's version on the old written form of the version-19 fixture
    // (`common::old_doc`), where the twist stands in `tendons.cables`
    let d = common::old_doc(&twist_doc());
    assert_eq!(written(&d), TWIST_SCENE_VERSION);
    // stated as any version read, and beside a colour: the twist's
    for v in READ_VERSIONS {
        let mut e = d.clone();
        *at(&mut e, &["involve_scene"]) = Json::Int(v);
        *at(&mut e, &["tendons", "cables", "0", "color"]) = j("\"#a0b0c0\"");
        assert_eq!(written(&e), TWIST_SCENE_VERSION, "stated {v}");
    }
    // without it, the version of before (no spring, no colour: the tendon scene's)
    let mut plain = d.clone();
    remove(
        &mut plain,
        &["tendons", "cables", "0", "nodes", "0", "twist"],
    );
    let s = read_valid(&plain).unwrap();
    assert_eq!(
        j(&s.old_json()).get("involve_scene"),
        Some(&Json::Int(involve_scene::TENDON_SCENE_VERSION))
    );
    assert!(!s.old_json().contains("\"twist\""));
    // the version past the newest read (the twist's until rung K.2 added the runner's) is
    // refused by its number, naming the versions read
    // (past the newest read: the coupling's since rung U.2, the loop's since rung W.2, the screw's
    // since rung X.2, the contact's since rung Y.2, the law's since rung Z.2, the joint pin's since
    // rung AA.2, the belt's since rung AB.2, the joint of more than one coordinate's since rung
    // AC.2, the force law's since rung AD.2, the display fields' since rung AH.3, the strict
    // setting's since rung AI.3)
    let past = involve_scene::FORMAT_VERSION + 1;
    let mut next = d.clone();
    *at(&mut next, &["involve_scene"]) = Json::Int(past);
    let err = read_valid(&next).unwrap_err().to_string();
    assert!(
        err.contains(&format!("found {past}"))
            && err.contains(&involve_scene::migrate::versions_words()),
        "{err}"
    );
}

/// The version 1.8.0 wrote a scene as: 5 with a spring's size or a colour,
/// 4 with a spring, 3 with tendons, else 2 (its rule, from its constants).
fn version_before_twists(s: &Scene) -> i64 {
    let t = s.tendons.as_ref();
    let coloured = s.bodies.iter().any(|b| b.color.is_some())
        || t.is_some_and(|t| {
            t.cables.iter().any(|c| c.color.is_some())
                || t.springs.iter().any(|x| {
                    x.diameter.is_some()
                        || x.wire_diameter.is_some()
                        || x.turns.is_some()
                        || x.color.is_some()
                })
        });
    if coloured {
        involve_scene::APPEARANCE_SCENE_VERSION
    } else if t.is_some_and(|t| !t.springs.is_empty()) {
        involve_scene::SPRING_SCENE_VERSION
    } else if t.is_some() {
        involve_scene::TENDON_SCENE_VERSION
    } else {
        involve_scene::SCENE_VERSION
    }
}

/// Rung J.1's field leaves every scene before it as it was (ground rule 2):
/// every smoke, golden, ladder and docs scene, and in the full tier every
/// scene of the reference set, reads with no node twisted, is written as a
/// fixed point with no `twist` key and the version 1.8.0 wrote it as, and
/// each one whose file is Involve's written form (the golden runs, the
/// smoke subset, the docs examples' runs) is written back to its own bytes.
/// The digest of every written form, printed, is the rung's before-and-after
/// record (the same at the rung's parent).
#[test]
fn twists_leave_every_scene_before_them_byte_identical() {
    let root = involve_testkit::repo_root();
    let mut dirs = vec![
        root.join("tests/golden"),
        root.join(CASES_DIR),
        root.join("docs/examples"),
    ];
    if let Some(r) = involve_testkit::reference("every reference scene written as before") {
        dirs.push(r);
    }
    let (mut n, mut own) = (0, 0);
    let mut all = involve_testkit::Sha256::default();
    for p in dirs.iter().flat_map(|d| scenes_under(d)) {
        let text = std::fs::read_to_string(&p).unwrap();
        let Ok(doc) = json::loads(&text) else {
            continue;
        };
        if !matches!(doc.get("bodies"), Some(Json::Array(_))) {
            continue;
        }
        let Ok(s) = Scene::parse(&text, Some(p.clone())) else {
            continue;
        };
        if since_pin_skipped(&s, &p)
            || lawed_skipped(&s, &p)
            || contacted_skipped(&s, &p)
            || screwed_skipped(&s, &p)
            || looped_skipped(&s, &p)
            || coupled_skipped(&s, &p)
        {
            continue;
        }
        // rung J.2's twisted ladder cases come after this rule: written as the twist's version,
        // held by their own (`a_twist_raises_the_version_written`); rung K.1's, with a runner or
        // a bears_on, as the runner's (`a_runner_raises_the_version_written`)
        if twisted(&s) {
            assert_eq!(
                j(&s.old_json()).get("involve_scene"),
                Some(&Json::Int(twisted_version(&s))),
                "{}: a twisted scene written as its fields' version",
                p.display()
            );
            continue;
        }
        assert!(
            s.tendons
                .iter()
                .flat_map(|t| &t.cables)
                .flat_map(|c| &c.nodes)
                .all(|x| x.twist.is_none()),
            "{}: a twist before rung J.1",
            p.display()
        );
        let written = s.old_json();
        let again = Scene::parse(&written, None).unwrap();
        assert_eq!(again.old_json(), written, "{}: a fixed point", p.display());
        assert!(!written.contains("\"twist\""), "{}", p.display());
        assert_eq!(
            j(&written).get("involve_scene"),
            Some(&Json::Int(version_before_twists(&s))),
            "{}: the version 1.8.0 wrote",
            p.display()
        );
        // rung AN.6: every file of the repository is `involve migrate`'s version-19 text, the
        // version-19 writer's, so each is written back to its own bytes (`own_text`); a file
        // of an earlier version (the reference set's) need not be, but a golden one is
        if own_text(&s) == text {
            own += 1;
        } else {
            assert!(
                !(p.starts_with(root.join("tests/golden")))
                    && s.read_version != involve_scene::FORMAT_VERSION,
                "{}: read and written",
                p.display()
            );
        }
        all.update(
            p.strip_prefix(&root)
                .unwrap_or(&p)
                .to_string_lossy()
                .as_bytes(),
        );
        all.update(written.as_bytes());
        n += 1;
    }
    println!(
        "{n} scenes written as before, {own} of them to their own bytes; the written forms' digest {}",
        all.hex()
    );
    // (rung AN.6: `n > own` held that some scene was not in the written form, the hand-written
    // ladder and docs scenes; since the rewrite every repository scene is, so the fast tier has
    // `own == n`, and the full tier's reference scenes `n > own`)
    assert!(
        own >= 58 && n >= own,
        "{n} scenes, {own} in the written form"
    );
}

// -- the runner and the bears_on (rung K.2, 1.10.0) ---------------------------------------------

/// Ladder case `name`'s scene, read (rung AI.2: an exhibit's case's features).
fn ladder_scene(name: &str) -> Scene {
    let p = involve_testkit::repo_root().join(format!("{CASES_DIR}/{name}/scene.json"));
    Scene::load(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// A ladder case of rung K.1 as a document (`tests/cases/<name>/scene.json`).
fn ladder_doc(name: &str) -> Json {
    let p = involve_testkit::repo_root().join(format!("{CASES_DIR}/{name}/scene.json"));
    j(&std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display())))
}

/// A ladder case's old written form (rung AN.6): [`ladder_doc`], version 19
/// since `involve migrate` rewrote the case, as `common::old_doc` gives it,
/// its elements back in `tendons` and the scenario's lists in the scenario,
/// stating the least version the old writer writes it as.  The tests of the
/// old writer's versions ("X raises the version written") hold it on this,
/// so they keep editing the old layout and reading the versions 1 to 18 it
/// wrote; the case's stays, which the rewrite dropped, are not in it.
fn old_ladder_doc(name: &str) -> Json {
    common::old_doc(&ladder_doc(name))
}

/// An old written form given the stay a scene needed before 2.0.0 (rung
/// AN.6), when it has no cord: two bare fixed bodies, `StayTop` and
/// `StayFoot`, and a cord `stay` between them.  `involve migrate` dropped
/// each case's stay and the bare bodies only it named, so a case whose
/// element a test takes off ("without its couplings, the version of
/// before") would be bodies alone, which the reader refuses as having
/// nothing to run, where at 1.27.0 its stay kept it a scene; this stands
/// in for that stay.  It raises no version: a cord and bodies with none of
/// a later rung's fields are the tendon scene's (`TENDON_SCENE_VERSION`).
fn with_stay(d: &mut Json) {
    let cords = d.get("tendons").and_then(|t| t.get("cables"));
    if matches!(cords, Some(Json::Array(a)) if !a.is_empty()) {
        return;
    }
    let Json::Array(bodies) = at(d, &["bodies"]) else {
        panic!("a list of bodies")
    };
    bodies.push(j(r#"{"name": "StayTop", "kind": "fixed"}"#));
    bodies.push(j(
        r#"{"name": "StayFoot", "kind": "fixed", "position": [0, 0, -0.1]}"#,
    ));
    *at(d, &["tendons", "cables"]) = j(r#"[{"name": "stay", "EA": 2000, "diameter": 0.001,
        "slack": 0.05, "nodes": [{"type": "end", "body": "StayTop", "point": [0, 0, 0]},
                                 {"type": "end", "body": "StayFoot", "point": [0, 0, 0]}]}]"#);
}

/// Rung K.2 raised the version with its fields, as rungs E.3, F.3 and J.1
/// did: a scene with a runner (rung K.1's `sleeve_friction` and
/// `sleeve_bunch`) or a `bears_on` alone (`sleeve_strings`, a twist's; an
/// empty list included, which 1.9.0's reader would refuse as a field) is
/// written as `RUNNER_SCENE_VERSION`, the one after `TWIST_SCENE_VERSION`,
/// whatever version it states, and reads back as itself, its routes as
/// written key for key; without them, the twist's version of before.
#[test]
fn a_runner_raises_the_version_written() {
    use involve_scene::{READ_VERSIONS, RUNNER_SCENE_VERSION, TWIST_SCENE_VERSION};
    assert_eq!(RUNNER_SCENE_VERSION, TWIST_SCENE_VERSION + 1);
    // the newest read was this one until rung U.2 added the coupling's, the one after it (and
    // rung W.2 the loop's after that)
    assert!(READ_VERSIONS.contains(&RUNNER_SCENE_VERSION));
    // (the newest read the law's since rung Z.2, the joint pin's since rung AA.2, the belt's since
    // rung AB.2, the joint of more than one
    // coordinate's since rung AC.2, the force law's since rung AD.2)
    assert_eq!(
        READ_VERSIONS.iter().max(),
        Some(&involve_scene::STRICT_SCENE_VERSION)
    );
    let cables = |d: &Json| d.get("tendons").and_then(|t| t.get("cables")).cloned();
    let written = |doc: &Json| {
        let s = read_valid(doc).unwrap();
        let w = s.old_json();
        let again = Scene::parse(&w, None).unwrap();
        assert_eq!(again.old_json(), w, "a fixed point");
        assert_eq!(again.tendons, s.tendons);
        assert_eq!(cables(again.doc()), cables(doc), "the routes as written");
        match j(&w).get("involve_scene") {
            Some(Json::Int(v)) => *v,
            x => panic!("{x:?}"),
        }
    };
    // rung AN.6: the cases are version 19 since `involve migrate` rewrote them, so the old
    // writer's versions are held on their old written form (`common::old_doc`, stating the
    // version it is written as, which each stated version below replaces)
    let old = |name: &str| common::old_doc(&ladder_doc(name));
    for name in ["sleeve_friction", "sleeve_bunch", "sleeve_strings"] {
        // rung K.1 wrote them as the twist's version, before this one was the runner's; rung
        // AN.6 rewrote them as version 19
        assert_eq!(
            ladder_doc(name).get("involve_scene"),
            Some(&Json::Int(involve_scene::FORMAT_VERSION))
        );
        let d = old(name);
        for v in READ_VERSIONS {
            let mut e = d.clone();
            *at(&mut e, &["involve_scene"]) = Json::Int(v);
            assert_eq!(written(&e), RUNNER_SCENE_VERSION, "{name}, stated {v}");
        }
    }
    // the bears_on alone raises it, an empty list too; without it, the twist's version
    let strings = old("sleeve_strings");
    let bears = ["tendons", "cables", "0", "nodes", "0", "twist", "bears_on"];
    let mut empty = strings.clone();
    *at(&mut empty, &bears) = j("[]");
    assert_eq!(written(&empty), RUNNER_SCENE_VERSION);
    let mut none = strings.clone();
    remove(&mut none, &bears);
    assert_eq!(written(&none), TWIST_SCENE_VERSION);
    let s = read_valid(&none).unwrap();
    assert!(!s.old_json().contains("\"bears_on\""));
    // a runner's own bears_on alone, on a scene whose only rung K.2 field it is not (the
    // runner is there already): read, and the same version
    let mut friction = old("sleeve_friction");
    *at(
        &mut friction,
        &["tendons", "cables", "0", "nodes", "1", "bears_on"],
    ) = j("[]");
    assert_eq!(written(&friction), RUNNER_SCENE_VERSION);
    // the typed read of K.1's case: three runners on the core's guide `sleeve`, each twist the
    // guide's cylinder, and the strings' via borne on
    let s = read_valid(&ladder_doc("sleeve_friction")).unwrap();
    let c = &s.tendons.as_ref().unwrap().cables[0];
    let kinds: Vec<&str> = c
        .nodes
        .iter()
        .map(involve_scene::tendons::Node::type_name)
        .collect();
    assert_eq!(kinds, ["end", "runner", "runner", "runner", "end"]);
    for n in &c.nodes[1..4] {
        let r = n.runner.as_ref().unwrap();
        assert_eq!(
            (r.guide.as_str(), r.track.radius, r.track.z0, r.track.z1),
            ("sleeve", 0.01, 0.0, 0.5)
        );
        let w = n.twist.as_ref().unwrap();
        assert_eq!((w.radius, w.axis), (r.track.radius, r.track.axis));
    }
    let s = read_valid(&strings).unwrap();
    let w = s.tendons.as_ref().unwrap().cables[0].nodes[0]
        .twist
        .clone()
        .unwrap();
    assert_eq!(
        w.bears_on,
        [involve_scene::tendons::BearsOn {
            cable: "strings".into(),
            node: 1
        }]
    );
}

/// Rung K.2's fields leave every scene before them as it was (ground rule
/// 2): every smoke, golden, ladder and docs scene, and in the full tier
/// every scene of the reference set, that has no runner and no `bears_on`
/// is written as a fixed point with no `runner`, `guide` on a node or
/// `bears_on`, and as the version 1.9.0 wrote it (the twist's with a
/// twist, else 1.8.0's); each one whose file is Involve's written form (the
/// golden runs, the smoke subset) is written back to its own bytes.  The
/// scenes with one are rung K.1's three ladder cases, written as the
/// runner's version.  The digest of every written form, printed, is the
/// rung's before-and-after record (`twists_leave_every_scene_before_them_
/// byte_identical`'s digest, the same at the rung's parent and after it,
/// covers the untwisted ones).
#[test]
fn runners_leave_every_scene_before_them_byte_identical() {
    let root = involve_testkit::repo_root();
    let mut dirs = vec![
        root.join("tests/golden"),
        root.join(CASES_DIR),
        root.join("docs/examples"),
    ];
    if let Some(r) = involve_testkit::reference("every reference scene written as before") {
        dirs.push(r);
    }
    let (mut n, mut own) = (0, 0);
    let mut with = Vec::new();
    let mut all = involve_testkit::Sha256::default();
    for p in dirs.iter().flat_map(|d| scenes_under(d)) {
        let text = std::fs::read_to_string(&p).unwrap();
        let Ok(doc) = json::loads(&text) else {
            continue;
        };
        if !matches!(doc.get("bodies"), Some(Json::Array(_))) {
            continue;
        }
        let Ok(s) = Scene::parse(&text, Some(p.clone())) else {
            continue;
        };
        if since_pin_skipped(&s, &p)
            || lawed_skipped(&s, &p)
            || contacted_skipped(&s, &p)
            || screwed_skipped(&s, &p)
            || looped_skipped(&s, &p)
            || coupled_skipped(&s, &p)
        {
            continue;
        }
        let written = s.old_json();
        if runners(&s) {
            assert_eq!(
                j(&written).get("involve_scene"),
                Some(&Json::Int(involve_scene::RUNNER_SCENE_VERSION)),
                "{}",
                p.display()
            );
            with.push(
                p.parent()
                    .and_then(|d| d.file_name())
                    .and_then(|x| x.to_str())
                    .unwrap_or_default()
                    .to_string(),
            );
            continue;
        }
        let again = Scene::parse(&written, None).unwrap();
        assert_eq!(again.old_json(), written, "{}: a fixed point", p.display());
        for key in ["\"runner\"", "\"guide\"", "\"bears_on\""] {
            assert!(!written.contains(key), "{}: {key}", p.display());
        }
        let before = if twisted(&s) {
            involve_scene::TWIST_SCENE_VERSION
        } else {
            version_before_twists(&s)
        };
        assert_eq!(
            j(&written).get("involve_scene"),
            Some(&Json::Int(before)),
            "{}: the version 1.9.0 wrote",
            p.display()
        );
        if p.starts_with(root.join("tests/golden")) {
            assert_eq!(own_text(&s), text, "{}: read and written", p.display());
            own += 1;
        }
        all.update(
            p.strip_prefix(&root)
                .unwrap_or(&p)
                .to_string_lossy()
                .as_bytes(),
        );
        all.update(written.as_bytes());
        n += 1;
    }
    println!(
        "{n} scenes written as 1.9.0 wrote them, {own} of them to their own bytes; the written \
         forms' digest {}",
        all.hex()
    );
    with.sort();
    assert_eq!(
        with,
        [
            "13-sheath-core",
            "sleeve_bunch",
            "sleeve_friction",
            "sleeve_strings"
        ],
        "the scenes with a runner or a bears_on: rung K.1's three and K.9's docs example, the \
         sheath on its core"
    );
    assert!(
        own >= 58 && n > own,
        "{n} scenes, {own} in the written form"
    );
}

// -- the coupling (rung U.2, 1.12.0) ------------------------------------------------------------

/// The ladder cases unpacked from 1.21.0's issue exhibits (rung AF.1,
/// 1.21.1; `crates/involve/tests/ladders.rs`'s section "the fixes'
/// cases"), each written by Involve at the version its features need
/// beside its family's (a joint's friction with the coupling, a drag with
/// the pin), where each family's version walk below holds a scene of its
/// own rung's fields alone written as that rung's version: those walks
/// leave these out, while every walk of the scenes with a feature takes
/// them, and [`RED_READ`]'s and the byte-identity walks read them as every
/// scene.  On `RED` or off it, they stay out of the version walks.  Rung
/// AI.2 (1.24.0) adds the regularized fallback's two, unpacked from the
/// triage of 2026-12-12's exhibits: `soft_cup` (#21, a free body with
/// contacts) and `soft_dead_point` (#22, a pin with a contact).  Rung AI.6
/// adds bin (a)'s two, the same way: `coupling_idle_band` (#17, couplings
/// with a motor's current and a cord) and `law_pin_lay` (#25, a law with a
/// pin, a joint spring and a rack).  Rung AI.7 renames `soft_dead_point` to `dead_point_rub`
/// (the determined-row rule settles it rigidly) and adds bin (b)'s two, the same way:
/// `contact_drag_held` (#20, a contact with a coupling, a joint damper and a load) and
/// `contact_latch_trip` (#15, contacts with a stop, a cord on a drum, springs and a bumper);
/// its third attempt adds `coupling_brake_rest` (#14's Coulomb side, a contact with two
/// couplings, three drags and a damped joint spring), the same way.  Rung AI.8 adds bin (b)'s
/// coplanar pair, the same way: `contact_coplanar_four` (#23, a free body on four contacts
/// under an angle table) and `contact_coplanar_handover` (#29, a free body on two contacts and
/// a cord between two fixed bodies); its second attempt adds two more, the same way, its
/// verifier's probes written fresh rather than an exhibit's: `contact_coplanar_mixed_mu` (#23's
/// tote on pads of unequal mu) and `contact_coplanar_twist` (a free body on four contacts on a
/// fixed body under two loads); its third attempt adds one more, the same way:
/// `contact_coplanar_frames` (the mixed-mu tote with one pad's frame turned).  Rung AI.9 adds
/// the borders family's one, the same way: `contact_border_drop` (#18, a point contact on a
/// velocity-driven slide's face, a joint spring and a cord between two fixed bodies).  Rung AM.2
/// (1.27.0) adds the laws' #33, the same way, on `RED` ([`RED_READ`]): `law_gear_steady` (a
/// law with contacts, a closed belt, a coupling, a screw, bumpers and a joint spring), off it
/// since rung AM.3b.
/// Rung AM.2, attempt 3: and #32's, the same way, on `RED`: `law_pawl_recatch` (a law with a
/// contact, a cord on a drum, joint springs, a damper and bumpers), off it since rung AM.3c.
/// Rung AM.4 adds #38's two, the same way: `law_seated_drift` and `law_open_reach_halved` (a
/// law with friction beside a contact, a driven hinge, a spring between bodies, a joint spring
/// and a cord between two points of the frame; the second at half the first's step).  Rung AM.7
/// adds #34's, the same way: `determined_rest_fine_step` (a contact on a table-held slide, a
/// joint spring and a cord between two fixed bodies, at a step of 2e-5 s).  Rung AM.8 adds
/// #37's, the same way: `determined_pair_at_bound` (two contacts on a part riding a slide on a
/// sprung slide, two slots, a joint damper, a bumper and a cord between two fixed bodies).  Rung
/// AM.9 adds #36's, the same way: `contact_driven_slip` (a contact between a velocity-driven
/// slide and a slide across it, and a cord between two fixed bodies).  Rung AM.10 adds #35's,
/// the same way: `screw_contact_heavy` (a contact at a motor-turned screw's tip on a loaded
/// slide, and a cord between two fixed bodies).  Rung AM.11 adds #10's, its full scene re-cut
/// (its meshes and magnet dropped, 0.3 s), on `RED` ([`RED_READ`]): `coupling_lossy_drag_reversal`
/// (a lossy coupling at backlash, a motor with a duty table, a joint drag, a `fixed` body on a
/// hinge and a cord between two fixed bodies).  Rung AM.12 adds #29's full scene re-cut with its
/// trap on its hinge, the same way, on `RED` until its fix in the same rung:
/// `contact_handover_hinged` (a free body on two contacts, a hinge held by a magnet, a bumper
/// and a joint spring, and a cord between two fixed bodies).  Rung AM.13 adds #42's, the same
/// way: `contact_touch_no_load` (a contact between a slide's cylinder pad and a slide's face, a
/// motor with a duty table and a current line on a hinge, two couplings with backlash, and a
/// cord between two fixed bodies).
const EXHIBIT_CASES: [&str; 28] = [
    "belt_hold_slip",
    "contact_border_drop",
    "contact_coplanar_four",
    "contact_coplanar_frames",
    "contact_coplanar_handover",
    "contact_coplanar_mixed_mu",
    "contact_coplanar_twist",
    "contact_drag_held",
    "contact_driven_slip",
    "contact_handover_hinged",
    "contact_latch_trip",
    "contact_touch_no_load",
    "coupling_brake_rest",
    "coupling_catch_loss",
    "coupling_idle_band",
    "coupling_lossy_drag_reversal",
    "dead_point_rub",
    "determined_pair_at_bound",
    "determined_rest_fine_step",
    "drive_drag",
    "fourbar_drag",
    "law_gear_steady",
    "law_open_reach_halved",
    "law_pawl_recatch",
    "law_pin_lay",
    "law_seated_drift",
    "screw_contact_heavy",
    "soft_cup",
];

/// The scenes the couplings' walk leaves to a later family's (rung W.2's loops, X.2's screws,
/// Y.2's contacts, Z.2's laws and AA.2's on): each written as its own version, held by its walk.
fn coupling_walk_skips(s: &Scene, p: &std::path::Path) -> bool {
    since_pin_skipped(s, p)
        || lawed_skipped(s, p)
        || contacted_skipped(s, p)
        || screwed_skipped(s, p)
        || looped_skipped(s, p)
}

/// Whether ladder case `name` is one of [`EXHIBIT_CASES`] that a walk's skip (`skipped`, the
/// walk's own predicate) leaves out (rung AI.6): an exhibit's case is written as its latest
/// family's version, and that family's walk takes it.
fn exhibit_skipped(name: &str, skipped: impl Fn(&Scene, &std::path::Path) -> bool) -> bool {
    let p = involve_testkit::repo_root().join(format!("{CASES_DIR}/{name}/scene.json"));
    EXHIBIT_CASES.contains(&name) && skipped(&ladder_scene(name), &p)
}

/// `cases` less [`EXHIBIT_CASES`] (rung AF.1): the family's cases written
/// in its own rung's fields.
fn own_fields(cases: Vec<String>) -> Vec<String> {
    cases
        .into_iter()
        .filter(|n| !EXHIBIT_CASES.contains(&n.as_str()))
        .collect()
}

/// Rung U.1's coupling cases, the scenes committed with a coupling before
/// the reader took one: each a folder under `tests/cases/` named
/// `coupling_*`, read here from the folders, not typed.
fn coupling_cases() -> Vec<String> {
    let root = involve_testkit::repo_root().join(CASES_DIR);
    let mut out: Vec<String> = std::fs::read_dir(&root)
        .unwrap()
        .flatten()
        .filter_map(|e| e.file_name().to_str().map(str::to_string))
        .filter(|n| n.starts_with("coupling_"))
        .collect();
    out.sort();
    out
}

/// Rung U.2 raised the version with its field, as rungs E.3, F.3, J.1 and
/// K.2 did: a scene with a coupling (rung U.1's seven ladder cases, which
/// state 3) is written as `COUPLING_SCENE_VERSION`, the one after
/// `RUNNER_SCENE_VERSION`, whatever version it states, and reads back as
/// itself, its couplings as written key for key; an empty `couplings` list
/// raises it too (1.11.0's reader refuses the key); without the key, the
/// version of before.  The typed read of the hoist: a ratio and a rack's
/// pitch radius, kept in the form given.
#[test]
fn a_coupling_raises_the_version_written() {
    use involve_scene::tendons::CouplingRatio;
    use involve_scene::{COUPLING_SCENE_VERSION, READ_VERSIONS, RUNNER_SCENE_VERSION};
    assert_eq!(COUPLING_SCENE_VERSION, RUNNER_SCENE_VERSION + 1);
    // the newest read until rung W.2 added the loop's, the one after it (and rung X.2 the
    // screw's after that)
    // (the newest read the law's since rung Z.2, the joint pin's since rung AA.2, the belt's since
    // rung AB.2, the joint of more than one
    // coordinate's since rung AC.2, the force law's since rung AD.2)
    assert_eq!(
        READ_VERSIONS.iter().max(),
        Some(&involve_scene::STRICT_SCENE_VERSION)
    );
    let couplings = |d: &Json| d.get("tendons").and_then(|t| t.get("couplings")).cloned();
    let written = |doc: &Json| {
        let s = read_valid(doc).unwrap();
        let w = s.old_json();
        let again = Scene::parse(&w, None).unwrap();
        assert_eq!(again.old_json(), w, "a fixed point");
        assert_eq!(again.tendons, s.tendons);
        assert_eq!(
            couplings(again.doc()),
            couplings(doc),
            "the couplings as written"
        );
        match j(&w).get("involve_scene") {
            Some(Json::Int(v)) => *v,
            x => panic!("{x:?}"),
        }
    };
    let cases = own_fields(coupling_cases());
    assert_eq!(cases.len(), 7, "rung U.1's seven: {cases:?}");
    for name in &cases {
        let d = old_ladder_doc(name);
        assert!(couplings(&d).is_some(), "{name}: a coupling");
        for v in READ_VERSIONS {
            let mut e = d.clone();
            *at(&mut e, &["involve_scene"]) = Json::Int(v);
            assert_eq!(written(&e), COUPLING_SCENE_VERSION, "{name}, stated {v}");
        }
        // without its couplings, the version 1.11.0 wrote it as (no case has a spring, a
        // colour, a twist or a runner: the tendons' version)
        let mut none = d.clone();
        with_stay(&mut none);
        remove(&mut none, &["tendons", "couplings"]);
        let s = read_valid(&none).unwrap();
        assert!(!s.old_json().contains("\"couplings\""), "{name}");
        assert_eq!(
            j(&s.old_json()).get("involve_scene"),
            Some(&Json::Int(involve_scene::TENDON_SCENE_VERSION)),
            "{name} without its couplings"
        );
        let mut empty = d.clone();
        with_stay(&mut empty);
        *at(&mut empty, &["tendons", "couplings"]) = j("[]");
        assert_eq!(
            written(&empty),
            COUPLING_SCENE_VERSION,
            "{name}, an empty list"
        );
    }
    // the hoist's two, typed: the spur by its ratio, the rack by the gear's pitch radius
    let s = read_valid(&old_ladder_doc("coupling_hoist")).unwrap();
    let c = &s.tendons.as_ref().unwrap().couplings;
    let got: Vec<(&str, &str, &str, CouplingRatio, f64, f64)> = c
        .iter()
        .map(|x| {
            (
                x.name.as_str(),
                x.body_a.as_str(),
                x.body_b.as_str(),
                x.ratio,
                x.efficiency,
                x.backlash,
            )
        })
        .collect();
    assert_eq!(
        got,
        [
            (
                "spur",
                "Pinion",
                "Gear",
                CouplingRatio::Given(0.25),
                0.9,
                0.0
            ),
            (
                "rack",
                "Gear",
                "Load",
                CouplingRatio::Radii {
                    a: Some(0.01),
                    b: None
                },
                1.0,
                0.0
            )
        ]
    );
    // the defaults: an efficiency of 1 and no backlash when left out
    let mut bare = old_ladder_doc("coupling_backlash");
    remove(&mut bare, &["tendons", "couplings", "0", "efficiency"]);
    remove(&mut bare, &["tendons", "couplings", "0", "backlash"]);
    let s = read_valid(&bare).unwrap();
    let c = &s.tendons.as_ref().unwrap().couplings[0];
    assert_eq!((c.efficiency, c.backlash), (1.0, 0.0));
}

/// Rung U.2's field leaves every scene before it as it was (ground rule 2):
/// every smoke, golden, ladder and docs scene, and in the full tier every
/// scene of the reference set, that has no coupling is written as a fixed
/// point with no `couplings` key and as the version 1.11.0 wrote it (the
/// runner's with a runner or a `bears_on`, the twist's with a twist, else
/// 1.8.0's); each one whose file is Involve's written form (the golden
/// runs, the smoke subset) is written back to its own bytes.  The scenes
/// with one are rung U.1's seven ladder cases and rung U.8's docs example
/// `14-gearbox`, written as the coupling's version.  The digest of every written form, printed, is the rung's
/// before-and-after record (`runners_leave_every_scene_before_them_
/// byte_identical`'s digest, the same at the rung's parent and after it,
/// covers the same scenes).
#[test]
fn couplings_leave_every_scene_before_them_byte_identical() {
    let root = involve_testkit::repo_root();
    let mut dirs = vec![
        root.join("tests/golden"),
        root.join(CASES_DIR),
        root.join("docs/examples"),
    ];
    if let Some(r) = involve_testkit::reference("every reference scene written as before") {
        dirs.push(r);
    }
    let (mut n, mut own) = (0, 0);
    let mut with = Vec::new();
    let mut all = involve_testkit::Sha256::default();
    for p in dirs.iter().flat_map(|d| scenes_under(d)) {
        let text = std::fs::read_to_string(&p).unwrap();
        let Ok(doc) = json::loads(&text) else {
            continue;
        };
        if !matches!(doc.get("bodies"), Some(Json::Array(_))) {
            continue;
        }
        let Ok(s) = Scene::parse(&text, Some(p.clone())) else {
            continue;
        };
        let written = s.old_json();
        // rung W.2: a scene with a pin or a slot (the closed loop's five ladder cases, read since
        // then) is written as the loop's version, held by its own walk
        if coupling_walk_skips(&s, &p) {
            continue;
        }
        if coupled(&s) {
            assert_eq!(
                j(&written).get("involve_scene"),
                Some(&Json::Int(involve_scene::COUPLING_SCENE_VERSION)),
                "{}",
                p.display()
            );
            with.push(case_of(&p));
            continue;
        }
        let again = Scene::parse(&written, None).unwrap();
        assert_eq!(again.old_json(), written, "{}: a fixed point", p.display());
        assert!(!written.contains("\"couplings\""), "{}", p.display());
        assert!(
            s.tendons.as_ref().is_none_or(|t| t.couplings.is_empty()),
            "{}",
            p.display()
        );
        let before = if runners(&s) {
            involve_scene::RUNNER_SCENE_VERSION
        } else if twisted(&s) {
            involve_scene::TWIST_SCENE_VERSION
        } else {
            version_before_twists(&s)
        };
        assert_eq!(
            j(&written).get("involve_scene"),
            Some(&Json::Int(before)),
            "{}: the version 1.11.0 wrote",
            p.display()
        );
        if p.starts_with(root.join("tests/golden")) {
            assert_eq!(own_text(&s), text, "{}: read and written", p.display());
            own += 1;
        }
        all.update(
            p.strip_prefix(&root)
                .unwrap_or(&p)
                .to_string_lossy()
                .as_bytes(),
        );
        all.update(written.as_bytes());
        n += 1;
    }
    println!(
        "{n} scenes written as 1.11.0 wrote them, {own} of them to their own bytes; the written \
         forms' digest {}",
        all.hex()
    );
    with.sort();
    // rung U.8: the docs example 14-gearbox is the eighth, a scene written for 1.12.0
    let mut want = coupling_cases();
    want.push("14-gearbox".to_string());
    // (rung AI.6) an exhibit's case with a later family's fields (`coupling_idle_band`'s motor
    // current and cord, written as their version) is skipped above; its family's walk takes it
    want.retain(|n| !exhibit_skipped(n, coupling_walk_skips));
    want.sort();
    assert_eq!(
        with, want,
        "the scenes with a coupling: rung U.1's seven ladder cases and U.8's docs example"
    );
    assert!(
        own >= 58 && n > own,
        "{n} scenes, {own} in the written form"
    );
}

// -- the pin and the slot (rung W.2, 1.13.0) ----------------------------------------------------

/// The closed loop's ladder cases (rung Q.3, rewritten by rung W.1), the
/// scenes committed with a pin before the reader took one: each a folder
/// under `tests/cases/` whose scene gives `tendons.pins` (rung AN.6: the
/// version-19 file's top-level `pins`), read here from the folders, not
/// typed.
fn loop_cases() -> Vec<String> {
    let root = involve_testkit::repo_root().join(CASES_DIR);
    let mut out: Vec<String> = std::fs::read_dir(&root)
        .unwrap()
        .flatten()
        .filter(|e| {
            std::fs::read_to_string(e.path().join("scene.json"))
                .ok()
                .and_then(|t| json::loads(&t).ok())
                .is_some_and(|d| d.get("pins").is_some())
        })
        .filter_map(|e| e.file_name().to_str().map(str::to_string))
        .collect();
    out.sort();
    out
}

/// The docs examples whose scene gives `tendons.pins` or `tendons.slots`
/// (rung W.8, 1.13.0: the linkage; rung AN.6: the version-19 file's
/// top-level `pins` or `slots`), each a folder under `docs/examples/`,
/// read here from the folders, not typed.
fn docs_loop_examples() -> Vec<String> {
    let root = involve_testkit::repo_root().join("docs/examples");
    let mut out: Vec<String> = std::fs::read_dir(&root)
        .unwrap()
        .flatten()
        .filter(|e| {
            std::fs::read_to_string(e.path().join("scene.json"))
                .ok()
                .and_then(|t| json::loads(&t).ok())
                .is_some_and(|d| d.get("pins").is_some() || d.get("slots").is_some())
        })
        .filter_map(|e| e.file_name().to_str().map(str::to_string))
        .collect();
    out.sort();
    out
}

/// Rung W.2 raised the version with its fields, as rungs E.3, F.3, J.1, K.2
/// and U.2 did: a scene with a pin (the closed loop's five ladder cases,
/// which state 3) is written as `LOOP_SCENE_VERSION`, the one after
/// `COUPLING_SCENE_VERSION`, whatever version it states, and reads back as
/// itself, its pins as written key for key; a slot raises it alike, and an
/// empty `pins` or `slots` list too (1.12.0's reader refuses the keys);
/// without them, the version of before.  The typed read of the four-bar's
/// pin.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "the five cases, a slot alone and the typed read, one after the other"
)]
fn a_loop_raises_the_version_written() {
    use involve_scene::{COUPLING_SCENE_VERSION, LOOP_SCENE_VERSION, READ_VERSIONS};
    assert_eq!(LOOP_SCENE_VERSION, COUPLING_SCENE_VERSION + 1);
    // the newest read until rung X.2 added the screw's, the one after it (and rung Y.2 the
    // contact's after that)
    assert!(READ_VERSIONS.contains(&(LOOP_SCENE_VERSION + 1)));
    // (the newest read the law's since rung Z.2, the joint pin's since rung AA.2, the belt's since
    // rung AB.2, the joint of more than one
    // coordinate's since rung AC.2, the force law's since rung AD.2)
    assert_eq!(
        READ_VERSIONS.iter().max(),
        Some(&involve_scene::STRICT_SCENE_VERSION)
    );
    let loops = |d: &Json| {
        let t = d.get("tendons");
        (
            t.and_then(|t| t.get("pins")).cloned(),
            t.and_then(|t| t.get("slots")).cloned(),
        )
    };
    let written = |doc: &Json| {
        let s = read_valid(doc).unwrap();
        let w = s.old_json();
        let again = Scene::parse(&w, None).unwrap();
        assert_eq!(again.old_json(), w, "a fixed point");
        assert_eq!(again.tendons, s.tendons);
        assert_eq!(
            loops(again.doc()),
            loops(doc),
            "the pins and slots as written"
        );
        match j(&w).get("involve_scene") {
            Some(Json::Int(v)) => *v,
            x => panic!("{x:?}"),
        }
    };
    let cases = own_fields(loop_cases());
    assert_eq!(
        cases,
        [
            "crank_slider",
            "fourbar",
            "parallelogram",
            "scissor_lift",
            "toggle_clamp"
        ],
        "the closed loop's five"
    );
    for name in &cases {
        let d = old_ladder_doc(name);
        for v in READ_VERSIONS {
            let mut e = d.clone();
            *at(&mut e, &["involve_scene"]) = Json::Int(v);
            assert_eq!(written(&e), LOOP_SCENE_VERSION, "{name}, stated {v}");
        }
        // without its pins, the version 1.12.0 wrote it as (no case has a spring, a colour, a
        // twist, a runner or a coupling: the tendons' version)
        let mut none = d.clone();
        remove(&mut none, &["tendons", "pins"]);
        let s = read_valid(&none).unwrap();
        assert!(!s.old_json().contains("\"pins\""), "{name}");
        assert_eq!(
            j(&s.old_json()).get("involve_scene"),
            Some(&Json::Int(involve_scene::TENDON_SCENE_VERSION)),
            "{name} without its pins"
        );
        for key in ["pins", "slots"] {
            let mut empty = none.clone();
            *at(&mut empty, &["tendons", key]) = j("[]");
            assert_eq!(
                written(&empty),
                LOOP_SCENE_VERSION,
                "{name}, an empty {key} list"
            );
        }
    }
    // a slot alone raises it: the crank-slider's pin rewritten as a slot, the rod's point held on
    // the slider's line through the pin's point along z (normal to the slide, in the plane)
    let mut slotted = old_ladder_doc("crank_slider");
    let pin = at(&mut slotted, &["tendons", "pins", "0"]).clone();
    remove(&mut slotted, &["tendons", "pins"]);
    let field = |k: &str| pin.get(k).cloned().unwrap();
    *at(&mut slotted, &["tendons", "slots"]) = Json::Array(vec![Json::Object(vec![
        ("name".into(), field("name")),
        ("body_a".into(), field("body_a")),
        ("point_a".into(), field("point_a")),
        ("body_b".into(), field("body_b")),
        ("line_point".into(), field("point_b")),
        ("line_dir".into(), j("[0, 0, 1]")),
        ("axis".into(), field("axis")),
    ])]);
    assert_eq!(written(&slotted), LOOP_SCENE_VERSION, "a slot");
    // the four-bar's pin, typed: its points and its axis as written, each in its body's frame
    let s = read_valid(&old_ladder_doc("fourbar")).unwrap();
    let t = s.tendons.as_ref().unwrap();
    assert!(t.slots.is_empty());
    let p = &t.pins[0];
    assert_eq!(
        (
            p.name.as_str(),
            p.body_a.as_str(),
            p.body_b.as_str(),
            p.axis
        ),
        ("coupler_rocker", "Coupler", "Rocker", [0.0, -1.0, 0.0])
    );
    let src = old_ladder_doc("fourbar");
    let nums = |k: &str| -> [f64; 3] {
        let Some(Json::Array(a)) = src
            .get("tendons")
            .and_then(|t| t.get("pins"))
            .and_then(|p| match p {
                Json::Array(a) => a.first(),
                _ => None,
            })
            .and_then(|p| p.get(k))
        else {
            panic!("{k}")
        };
        [0, 1, 2].map(|i| a[i].as_f64().unwrap())
    };
    assert_eq!((p.point_a, p.point_b), (nums("point_a"), nums("point_b")));
}

/// Rung W.2's fields leave every scene before them as they were (ground
/// rule 2): every smoke, golden, ladder and docs scene, and in the full tier
/// every scene of the reference set, that has no pin and no slot is written
/// as a fixed point with neither key and as the version 1.12.0 wrote it (the
/// coupling's with a coupling, the runner's with a runner or a `bears_on`,
/// the twist's with a twist, else 1.8.0's); each one whose file is
/// Involve's written form (the golden runs, the smoke subset) is written
/// back to its own bytes.  The scenes with one are the closed loop's five
/// ladder cases, written as the loop's version.  The digest of every
/// written form is printed: the same scenes' digest the coupling's walk
/// (`couplings_leave_every_scene_before_them_byte_identical`) printed at
/// the rung's parent, so the two are the before and the after.
#[test]
fn loops_leave_every_scene_before_them_byte_identical() {
    let root = involve_testkit::repo_root();
    let mut dirs = vec![
        root.join("tests/golden"),
        root.join(CASES_DIR),
        root.join("docs/examples"),
    ];
    if let Some(r) = involve_testkit::reference("every reference scene written as before") {
        dirs.push(r);
    }
    let (mut n, mut own) = (0, 0);
    let mut with = Vec::new();
    let mut all = involve_testkit::Sha256::default();
    for p in dirs.iter().flat_map(|d| scenes_under(d)) {
        let text = std::fs::read_to_string(&p).unwrap();
        let Ok(doc) = json::loads(&text) else {
            continue;
        };
        if !matches!(doc.get("bodies"), Some(Json::Array(_))) {
            continue;
        }
        let Ok(s) = Scene::parse(&text, Some(p.clone())) else {
            continue;
        };
        // rung X.2's screws and joint springs: written as their own version, held by their walk
        // (and rung Y.2's contacts, Z.2's laws and AA.2's pins, by theirs)
        if newer_skipped(&s, &p) || screwed_skipped(&s, &p) {
            continue;
        }
        let written = s.old_json();
        if looped(&s) {
            assert_eq!(
                j(&written).get("involve_scene"),
                Some(&Json::Int(involve_scene::LOOP_SCENE_VERSION)),
                "{}",
                p.display()
            );
            with.push(case_of(&p));
            continue;
        }
        let again = Scene::parse(&written, None).unwrap();
        assert_eq!(again.old_json(), written, "{}: a fixed point", p.display());
        assert!(
            !written.contains("\"pins\"") && !written.contains("\"slots\""),
            "{}",
            p.display()
        );
        assert!(
            s.tendons
                .as_ref()
                .is_none_or(|t| t.pins.is_empty() && t.slots.is_empty()),
            "{}",
            p.display()
        );
        let before = if coupled(&s) {
            involve_scene::COUPLING_SCENE_VERSION
        } else if runners(&s) {
            involve_scene::RUNNER_SCENE_VERSION
        } else if twisted(&s) {
            involve_scene::TWIST_SCENE_VERSION
        } else {
            version_before_twists(&s)
        };
        assert_eq!(
            j(&written).get("involve_scene"),
            Some(&Json::Int(before)),
            "{}: the version 1.12.0 wrote",
            p.display()
        );
        if p.starts_with(root.join("tests/golden")) {
            assert_eq!(own_text(&s), text, "{}: read and written", p.display());
            own += 1;
        }
        // the coupling's walk leaves its coupled scenes out of its digest: so does this one, so
        // the two digests cover the same scenes and are the before and the after
        if coupled(&s) {
            continue;
        }
        all.update(
            p.strip_prefix(&root)
                .unwrap_or(&p)
                .to_string_lossy()
                .as_bytes(),
        );
        all.update(written.as_bytes());
        n += 1;
    }
    println!(
        "{n} scenes without a coupling written as 1.12.0 wrote them, {own} of them to their own \
         bytes; the written forms' digest {}",
        all.hex()
    );
    with.sort();
    // the ladder's loop cases and, from rung W.8 (1.13.0), the docs examples with a pin
    // (`docs/examples/15-linkage`), each read from its folder
    let mut looped_scenes = loop_cases();
    looped_scenes.extend(docs_loop_examples());
    // (rung AI.2) an exhibit's case with a contact (`dead_point_rub`'s pad) is written as the
    // contact's later version and skipped above (`newer_skipped`); the contacts' walk takes it
    looped_scenes.retain(|n| !(EXHIBIT_CASES.contains(&n.as_str()) && contacted(&ladder_scene(n))));
    // (rung AI.6) and one with a law (`law_pin_lay`'s escapement) is written as the law's version
    // and skipped above (`newer_skipped`); the laws' walk takes it
    looped_scenes
        .retain(|n| !exhibit_skipped(n, |s, p| newer_skipped(s, p) || screwed_skipped(s, p)));
    looped_scenes.sort();
    assert_eq!(with, looped_scenes, "the scenes with a pin or a slot");
    assert!(
        own >= 58 && n > own,
        "{n} scenes, {own} in the written form"
    );
}

// -- the screw and the joint spring (rung X.2, 1.14.0) ------------------------------------------

/// The ladder cases committed with a screw or a joint spring before the
/// reader took one (rung X.1's five, on `RED` until X.3 and X.4): each a
/// folder under `tests/cases/` whose scene has a body of kind `screw` or a
/// spring naming `joint`, read here from the folders, not typed.  Rung Y.1:
/// but a case on `RED` ([`red_ladder_cases`]), written in fields the reader
/// refuses (the snap-fit, `contact_snap`, its beams joint springs and its
/// contacts awaited), which the walk below skips as unreadable.  Rung Y.4
/// took the snap-fit off `RED`: a scene with a contact is written as the
/// contact's version, so it is not one of these but one of
/// [`contact_cases`], held by `a_contact_raises_the_version_written`.
fn screw_cases() -> Vec<String> {
    let red = red_ladder_cases();
    let contacts = contact_cases();
    // (rung Z.4) a law case with a joint spring is the laws' (ratchet_clicks' pawl spring,
    // written at the law's version), as a contact case's is the contacts'
    let laws = law_cases();
    // (rung AN.4) a cordless case with a joint spring is the cordless family's
    screwed_folders(CASES_DIR)
        .into_iter()
        .filter(|n| {
            !red.contains(n)
                && !contacts.contains(n)
                && !laws.contains(n)
                && !CORDLESS_CASES.contains(&n.as_str())
        })
        .collect()
}

/// Rung AN.4's cases (2.0.0's item 3), scenes with no cord: a driven arm
/// whose `tendons.cables` is empty and a spring pendulum whose section
/// leaves `cables` out.  (Rung AN.6: as 1.27.0's files had them; version 19
/// gives neither a `cords` key.)
const CORDLESS_CASES: [&str; 2] = ["cordless_driven_arm", "cordless_spring_pendulum"];

/// Rung AN.4: each cordless case reads with no cord (the empty list and the
/// list left out alike), is written as the version its other fields ask
/// (the arm's the tendon mode's, the pendulum's its joint spring's), as a
/// fixed point that keeps the file's empty list or its absence, and its
/// folder is one of `tests/cases/`'s `cordless_*`, read from the folders.
/// Rung AN.6 rewrote both as version 19, which leaves the empty list out:
/// the old writer's versions and its keeping of either form are held on
/// the old written form, and version 19's two forms read and write alike.
#[test]
fn a_cordless_case_reads_with_no_cord() {
    let root = involve_testkit::repo_root().join(CASES_DIR);
    let mut folders: Vec<String> = std::fs::read_dir(&root)
        .unwrap()
        .flatten()
        .filter_map(|e| e.file_name().to_str().map(str::to_string))
        .filter(|n| n.starts_with("cordless_"))
        .collect();
    folders.sort();
    assert_eq!(folders, CORDLESS_CASES, "tests/cases/cordless_*");
    for (name, version) in [
        ("cordless_driven_arm", involve_scene::TENDON_SCENE_VERSION),
        (
            "cordless_spring_pendulum",
            involve_scene::SCREW_SCENE_VERSION,
        ),
    ] {
        let d = ladder_doc(name);
        let s = read_valid(&d).unwrap_or_else(|e| panic!("{name}: {e}"));
        let t = s.tendons.as_ref().unwrap();
        assert!(t.cables.is_empty(), "{name}: no cord");
        let w = s.old_json();
        assert_eq!(
            Scene::parse(&w, None).unwrap().old_json(),
            w,
            "{name}: a fixed point"
        );
        let wd = j(&w);
        assert_eq!(wd.get("involve_scene"), Some(&Json::Int(version)), "{name}");
        // rung AN.6: the file is version 19, which leaves an empty list out, so neither case
        // gives `cords` (the arm gave `tendons.cables: []` at 1.27.0, the pendulum no key), and
        // the version-19 writer writes the file back to its bytes
        assert_eq!(d.get("cords"), None, "{name}: no cords' list");
        assert_eq!(
            s.to_json(),
            std::fs::read_to_string(root.join(name).join("scene.json")).unwrap(),
            "{name}: read and written"
        );
    }
    // the two forms of no cord, one each (rung AN.6: no file holds the empty list since the
    // rewrite, so both are made here): version 19's `cords: []` and no `cords` read alike, and
    // are written alike, the empty list left out; the old reader's `tendons.cables: []` and no
    // `cables`, on the arm's old written form, read alike and the old writer keeps each as given
    let mut empty = ladder_doc("cordless_driven_arm");
    *at(&mut empty, &["cords"]) = j("[]");
    let a = read_valid(&empty).unwrap();
    let b = read_valid(&ladder_doc("cordless_driven_arm")).unwrap();
    assert!(a.tendons.as_ref().unwrap().cables.is_empty());
    assert_eq!(a.tendons, b.tendons);
    assert_eq!(a.to_json(), b.to_json());
    let cables = |x: &Json| x.get("tendons").and_then(|t| t.get("cables")).cloned();
    let mut old = old_ladder_doc("cordless_driven_arm");
    for given in [Some(Json::Array(Vec::new())), None] {
        match &given {
            Some(v) => *at(&mut old, &["tendons", "cables"]) = v.clone(),
            None => remove(&mut old, &["tendons", "cables"]),
        }
        let s = read_valid(&old).unwrap();
        assert!(s.tendons.as_ref().unwrap().cables.is_empty(), "{given:?}");
        assert_eq!(
            cables(&j(&s.old_json())),
            given,
            "the cords' list as written"
        );
    }
}

/// The docs examples with a screw or a joint spring (rung X.8, 1.14.0:
/// `docs/examples/16-lead-screw`), read from their folders as the ladder's
/// are, as `docs_loop_examples` reads the ones with a pin; one with a
/// contact too is the contacts' (rung Y.9: `docs/examples/17-latch`, its
/// hook's and lid's joint springs beside its contact), as [`screw_cases`]
/// leaves the ladder's snap-fit to them.
fn docs_screw_examples() -> Vec<String> {
    let contacts = contact_folders("docs/examples");
    // rung AD.8: and none with a force law (`22-lid`'s torsion spring), which
    // `since_pin_skipped` leaves to the force laws' walk
    let forced = forced_examples();
    screwed_folders("docs/examples")
        .into_iter()
        .filter(|n| !contacts.contains(n) && !forced.contains(n))
        .collect()
}

/// The folders under `dir` (from the repository's root) whose `scene.json`
/// has a body of kind `screw` or a spring naming `joint` (rung AN.6: in
/// the version-19 file's top-level `springs`).
fn screwed_folders(dir: &str) -> Vec<String> {
    let root = involve_testkit::repo_root().join(dir);
    let mut out: Vec<String> = std::fs::read_dir(&root)
        .unwrap()
        .flatten()
        .filter(|e| {
            std::fs::read_to_string(e.path().join("scene.json"))
                .ok()
                .and_then(|t| json::loads(&t).ok())
                .is_some_and(|d| {
                    let list = |v: Option<&Json>| match v {
                        Some(Json::Array(a)) => a.clone(),
                        _ => Vec::new(),
                    };
                    list(d.get("bodies"))
                        .iter()
                        .any(|b| b.get("kind").and_then(Json::as_str) == Some("screw"))
                        || list(d.get("springs"))
                            .iter()
                            .any(|x| x.get("joint").is_some())
                })
        })
        .filter_map(|e| e.file_name().to_str().map(str::to_string))
        .collect();
    out.sort();
    out
}

/// Rung X.2 raised the version with its fields, as rungs E.3, F.3, J.1,
/// K.2, U.2 and W.2 did: a scene with a screw or a joint spring (rung X.1's
/// five ladder cases, which state 3) is written as `SCREW_SCENE_VERSION`,
/// the one after `LOOP_SCENE_VERSION`, whatever version it states, and
/// reads back as itself, its bodies and springs as written key for key;
/// without them (the screw a slide, its pitch and hand and its thread's
/// entry taken off; the joint springs taken off), the version of before.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "the five cases, each without its fields, and the typed reads, one after the other"
)]
fn a_screw_or_a_joint_spring_raises_the_version_written() {
    use involve_scene::{LOOP_SCENE_VERSION, READ_VERSIONS, SCREW_SCENE_VERSION};
    assert_eq!(SCREW_SCENE_VERSION, LOOP_SCENE_VERSION + 1);
    // the newest read until rung Y.2 added the contact's, the one after it
    assert!(READ_VERSIONS.contains(&SCREW_SCENE_VERSION));
    // (the newest read the law's since rung Z.2, the joint pin's since rung AA.2, the belt's since
    // rung AB.2, the joint of more than one
    // coordinate's since rung AC.2, the force law's since rung AD.2)
    assert_eq!(
        READ_VERSIONS.iter().max(),
        Some(&involve_scene::STRICT_SCENE_VERSION)
    );
    let parts = |d: &Json| {
        (
            d.get("bodies").cloned(),
            d.get("tendons").and_then(|t| t.get("springs")).cloned(),
        )
    };
    let written = |doc: &Json, name: &str| {
        let s = read_valid(doc).unwrap_or_else(|e| panic!("{name}: {e}"));
        let w = s.old_json();
        let again = Scene::parse(&w, None).unwrap();
        assert_eq!(again.old_json(), w, "{name}: a fixed point");
        assert_eq!(again.tendons, s.tendons, "{name}");
        assert_eq!(again.bodies, s.bodies, "{name}");
        match j(&w).get("involve_scene") {
            Some(Json::Int(v)) => *v,
            x => panic!("{x:?}"),
        }
    };
    let cases = screw_cases();
    assert_eq!(
        cases,
        [
            "living_hinge",
            "screw_lift",
            "screw_lock",
            "torsion_lid",
            "torsion_swing"
        ],
        "rung X.1's five"
    );
    for name in &cases {
        let d = old_ladder_doc(name);
        for v in READ_VERSIONS {
            let mut e = d.clone();
            *at(&mut e, &["involve_scene"]) = Json::Int(v);
            assert_eq!(written(&e, name), SCREW_SCENE_VERSION, "{name}, stated {v}");
        }
        // the written form's bodies and springs are the file's, each as the reader fills it: a
        // screw's pitch and hand where the file gives them, and no body gains either
        let s = read_valid(&d).unwrap();
        let w = j(&s.old_json());
        let (bodies, springs) = parts(&w);
        let (src_bodies, src_springs) = parts(&d);
        assert_eq!(springs, src_springs, "{name}: the springs as written");
        let (Some(Json::Array(b)), Some(Json::Array(src))) = (bodies, src_bodies) else {
            panic!("{name}: bodies")
        };
        for (x, y) in b.iter().zip(&src) {
            for k in ["pitch", "hand"] {
                assert_eq!(x.get(k), y.get(k), "{name}: a body's {k}");
            }
        }
        // without them: the screws made slides (their thread's entries and pitch and hand taken
        // off) and the joint springs taken off, the version of before
        let mut none = d.clone();
        with_stay(&mut none);
        if let Json::Array(bs) = at(&mut none, &["bodies"]) {
            for b in bs.iter_mut() {
                if b.get("kind").and_then(Json::as_str) == Some("screw") {
                    *at(b, &["kind"]) = j("\"slide\"");
                    remove(b, &["pitch"]);
                    remove(b, &["hand"]);
                }
            }
        }
        remove(&mut none, &["tendons", "springs"]);
        if name.starts_with("screw_") {
            remove(&mut none, &["tendons", "joints"]);
        }
        let s = read_valid(&none).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(!screwed(&s), "{name}");
        assert_eq!(
            j(&s.old_json()).get("involve_scene"),
            Some(&Json::Int(involve_scene::TENDON_SCENE_VERSION)),
            "{name} without its screws and joint springs"
        );
    }
    // a joint spring alone raises it, and a body giving a pitch on a screw alone too: the lid's
    // spring on its hinge, typed
    let s = read_valid(&old_ladder_doc("torsion_lid")).unwrap();
    let t = s.tendons.as_ref().unwrap();
    assert!(t.springs.is_empty());
    let x = &t.joint_springs[0];
    assert_eq!(
        (
            x.name.as_str(),
            x.index,
            x.joint.as_str(),
            x.stiffness,
            x.damping
        ),
        ("torsion", 0, "Lid", 0.2, 0.02)
    );
    assert_eq!(
        x.lay,
        involve_scene::tendons::JointSpringLay::Rest(1.2),
        "torsion_lid's rest"
    );
    let s = read_valid(&old_ladder_doc("screw_lift")).unwrap();
    let nut = s.body("Nut").unwrap();
    assert_eq!(
        (nut.kind, nut.pitch, nut.hand),
        (
            involve_scene::Kind::Screw,
            Some(0.002),
            Some(involve_scene::Hand::Right)
        )
    );
}

/// Rung X.2's fields leave every scene before them as they were (ground
/// rule 2): every smoke, golden, ladder and docs scene, and in the full tier
/// every scene of the reference set, that has no screw and no joint spring
/// is written as a fixed point with no `pitch` or `hand` on a body and no
/// `joint` on a spring, and as the version 1.13.0 wrote it (the loop's with
/// a pin or a slot, the coupling's with a coupling, the runner's with a
/// runner or a `bears_on`, the twist's with a twist, else 1.8.0's); each one
/// whose file is Involve's written form (the golden runs, the smoke subset)
/// is written back to its own bytes.  The scenes with one are rung X.1's
/// five ladder cases, written as the screw's version.  The digest of every
/// written form but the coupled ones is printed; this walk's loop run at
/// the rung's parent (where the reader refused the five, so they were
/// skipped there too) printed the same digest, so the two are the before
/// and the after (rung X.2's report: b2afa54a over 115 scenes at both).
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one walk over every scene, each assertion of the written form in turn, as the earlier walks"
)]
fn screws_leave_every_scene_before_them_byte_identical() {
    let root = involve_testkit::repo_root();
    let mut dirs = vec![
        root.join("tests/golden"),
        root.join(CASES_DIR),
        root.join("docs/examples"),
    ];
    if let Some(r) = involve_testkit::reference("every reference scene written as before") {
        dirs.push(r);
    }
    let (mut n, mut own) = (0, 0);
    let mut with = Vec::new();
    let mut all = involve_testkit::Sha256::default();
    for p in dirs.iter().flat_map(|d| scenes_under(d)) {
        let text = std::fs::read_to_string(&p).unwrap();
        let Ok(doc) = json::loads(&text) else {
            continue;
        };
        if !matches!(doc.get("bodies"), Some(Json::Array(_))) {
            continue;
        }
        let Ok(s) = Scene::parse(&text, Some(p.clone())) else {
            continue;
        };
        // rung Y.2's contacts: written as their own version, held by their walk
        if since_pin_skipped(&s, &p) || lawed_skipped(&s, &p) || contacted_skipped(&s, &p) {
            continue;
        }
        let written = s.old_json();
        if screwed(&s) {
            assert_eq!(
                j(&written).get("involve_scene"),
                Some(&Json::Int(involve_scene::SCREW_SCENE_VERSION)),
                "{}",
                p.display()
            );
            with.push(case_of(&p));
            continue;
        }
        let again = Scene::parse(&written, None).unwrap();
        assert_eq!(again.old_json(), written, "{}: a fixed point", p.display());
        assert!(
            s.bodies
                .iter()
                .all(|b| b.pitch.is_none() && b.hand.is_none()),
            "{}",
            p.display()
        );
        let w = j(&written);
        if let Some(Json::Array(bs)) = w.get("bodies") {
            for b in bs {
                assert!(
                    b.get("pitch").is_none() && b.get("hand").is_none(),
                    "{}: a body written with a pitch or a hand",
                    p.display()
                );
            }
        }
        assert!(!written.contains("\"joint\""), "{}", p.display());
        let before = if looped(&s) {
            involve_scene::LOOP_SCENE_VERSION
        } else if coupled(&s) {
            involve_scene::COUPLING_SCENE_VERSION
        } else if runners(&s) {
            involve_scene::RUNNER_SCENE_VERSION
        } else if twisted(&s) {
            involve_scene::TWIST_SCENE_VERSION
        } else {
            version_before_twists(&s)
        };
        assert_eq!(
            w.get("involve_scene"),
            Some(&Json::Int(before)),
            "{}: the version 1.13.0 wrote",
            p.display()
        );
        if p.starts_with(root.join("tests/golden")) {
            assert_eq!(own_text(&s), text, "{}: read and written", p.display());
            own += 1;
        }
        // the loop's walk leaves the coupled scenes out of its digest: so does this one, so the
        // two digests cover the same scenes
        if coupled(&s) {
            continue;
        }
        all.update(
            p.strip_prefix(&root)
                .unwrap_or(&p)
                .to_string_lossy()
                .as_bytes(),
        );
        all.update(written.as_bytes());
        n += 1;
    }
    println!(
        "{n} scenes without a coupling written as 1.13.0 wrote them, {own} of them to their own \
         bytes; the written forms' digest {}",
        all.hex()
    );
    with.sort();
    // the ladder's five and, from rung X.8, the docs examples with a screw or a joint spring
    let mut screwed_scenes = screw_cases();
    screwed_scenes.extend(docs_screw_examples());
    // (rung AN.4) and the cordless pendulum, on its joint spring
    screwed_scenes.push("cordless_spring_pendulum".into());
    screwed_scenes.sort();
    assert_eq!(
        with, screwed_scenes,
        "the scenes with a screw or a joint spring"
    );
    assert!(
        own >= 58 && n > own,
        "{n} scenes, {own} in the written form"
    );
}

/// The ladder folders whose `scene.json` gives `scenario.contacts` (rung
/// Y.1's six contact cases, the pin's journal split into a seventh at rung
/// Y.3), read from the folders, not typed.
fn contact_cases() -> Vec<String> {
    contact_folders(CASES_DIR)
}

/// The folders under `dir` (from the repository's root) whose `scene.json`
/// gives `scenario.contacts` (rung Y.9: the ladder's and the docs examples';
/// rung AN.6: the version-19 file's top-level `contacts`).
fn contact_folders(dir: &str) -> Vec<String> {
    let root = involve_testkit::repo_root().join(dir);
    let mut out: Vec<String> = std::fs::read_dir(&root)
        .unwrap()
        .flatten()
        .filter(|e| {
            std::fs::read_to_string(e.path().join("scene.json"))
                .ok()
                .and_then(|t| json::loads(&t).ok())
                .is_some_and(|d| d.get("contacts").is_some())
        })
        .filter_map(|e| e.file_name().to_str().map(str::to_string))
        .collect();
    out.sort();
    out
}

/// Rung Y.2 raised the version with its field, as rungs E.3 to X.2 did: a
/// scene with a contact (rung Y.1's six ladder cases, which state 3) is
/// written as `CONTACT_SCENE_VERSION`, the one after `SCREW_SCENE_VERSION`,
/// whatever version it states, and reads back as itself, its contacts as
/// written key for key and typed as written; an empty `contacts` list
/// raises it as one contact does; without the key, the version of before
/// (the screw's for the snap-fit, whose beams are joint springs; the
/// spring's or the tendon section's for the other five).
#[test]
fn a_contact_raises_the_version_written() {
    use involve_scene::{CONTACT_SCENE_VERSION, READ_VERSIONS, SCREW_SCENE_VERSION};
    assert_eq!(CONTACT_SCENE_VERSION, SCREW_SCENE_VERSION + 1);
    // (the newest read the law's since rung Z.2, the joint pin's since rung AA.2, the belt's since
    // rung AB.2, the joint of more than one
    // coordinate's since rung AC.2, the force law's since rung AD.2)
    assert_eq!(
        READ_VERSIONS.iter().max(),
        Some(&involve_scene::STRICT_SCENE_VERSION)
    );
    let contacts = |d: &Json| d.get("scenario").and_then(|x| x.get("contacts")).cloned();
    let written = |doc: &Json, name: &str| {
        let s = read_valid(doc).unwrap_or_else(|e| panic!("{name}: {e}"));
        let w = s.old_json();
        let again = Scene::parse(&w, None).unwrap();
        assert_eq!(again.old_json(), w, "{name}: a fixed point");
        assert_eq!(again.scenario, s.scenario, "{name}");
        match j(&w).get("involve_scene") {
            Some(Json::Int(v)) => *v,
            x => panic!("{x:?}"),
        }
    };
    // (rung AI.2) the exhibits' cases left out, as every version walk leaves them
    let cases = own_fields(contact_cases());
    assert_eq!(
        cases,
        [
            "contact_detent",
            "contact_dog_catch",
            "contact_journal",
            "contact_latch",
            "contact_lever_drag",
            "contact_lever_hold",
            "contact_pin_slot",
            "contact_snap",
            "slide_pressed",
            "thread_pushed"
        ],
        "rung Y.1's six, the pin's journal a case of its own since rung Y.3, and (rung AJ.11, \
         1.23.1) #27's pair, a contact pressing a world slide and a screw, and (rung AI.11b) #28's \
         dog clutch's catch, in the contact's fields"
    );
    for name in &cases {
        let d = old_ladder_doc(name);
        for v in READ_VERSIONS {
            let mut e = d.clone();
            *at(&mut e, &["involve_scene"]) = Json::Int(v);
            assert_eq!(
                written(&e, name),
                CONTACT_SCENE_VERSION,
                "{name}, stated {v}"
            );
        }
        let s = read_valid(&d).unwrap();
        assert_eq!(
            contacts(&j(&s.old_json())),
            contacts(&d),
            "{name}: the contacts as written"
        );
        let mut empty = d.clone();
        *at(&mut empty, &["scenario", "contacts"]) = j("[]");
        assert_eq!(written(&empty, name), CONTACT_SCENE_VERSION, "{name}: []");
        let mut none = d.clone();
        remove(&mut none, &["scenario", "contacts"]);
        let s = read_valid(&none).unwrap_or_else(|e| panic!("{name}: {e}"));
        let before = if screwed(&s) {
            SCREW_SCENE_VERSION
        } else {
            version_before_twists(&s)
        };
        let w = s.old_json();
        assert_eq!(
            j(&w).get("involve_scene"),
            Some(&Json::Int(before)),
            "{name} without its contacts"
        );
        assert!(!w.contains("\"contacts\""), "{name}");
    }
    // typed as written: the latch's nose, a face's point, on the hook's tooth, its mu given; the
    // pair and the coefficient as the scene gives them
    let s = read_valid(&old_ladder_doc("contact_latch")).unwrap();
    let c = &s.scenario.contacts[0];
    assert_eq!(
        (
            c.name.as_str(),
            c.body_a.as_str(),
            c.guide_a.as_str(),
            c.body_b.as_str(),
            c.guide_b.as_str(),
            c.mu
        ),
        ("nose_on_tooth", "Bar", "nose", "Hook", "tooth", Some(0.2))
    );
    let (pair, a, b) = s.contact_pair(c).unwrap();
    assert_eq!(
        (pair, a.kind(), b.kind()),
        (involve_scene::ContactPair::PointOnFace, "face", "face")
    );
    assert!((s.contact_mu(c) - 0.2).abs() <= 0.0);
    // each of the four pairs is among the seven
    let mut pairs = std::collections::BTreeSet::new();
    for name in &cases {
        let s = read_valid(&old_ladder_doc(name)).unwrap();
        for c in &s.scenario.contacts {
            pairs.insert(s.contact_pair(c).unwrap().0.words());
        }
    }
    assert_eq!(pairs.len(), involve_scene::CONTACT_PAIRS.len(), "{pairs:?}");
}

/// A contact's `mu` left out is the friction table's for its two bodies'
/// materials, either way round, and 0 when the table has none (Y.0's
/// derivation, section 11; the slide's rule).
#[test]
fn a_contacts_mu_left_out_is_the_tables() {
    // rung AN.6: the case is version 19, its contacts at the top level, and its stay's `Anchor`
    // (bodies[1] at 1.27.0) is gone with the stay, so the contact's two bodies, the bar and the
    // hook (bodies[3] and [2] before), are found by name
    let mut d = ladder_doc("contact_latch");
    remove(&mut d, &["contacts", "0", "mu"]);
    let s = read_valid(&d).unwrap();
    assert!(s.contact_mu(&s.scenario.contacts[0]).abs() <= 0.0, "none");
    let index = |n: &str| {
        s.bodies
            .iter()
            .position(|b| b.name == n)
            .unwrap()
            .to_string()
    };
    *at(&mut d, &["bodies", &index("Bar"), "material"]) = j("\"brass\"");
    *at(&mut d, &["bodies", &index("Hook"), "material"]) = j("\"steel\"");
    *at(&mut d, &["friction"]) = j(r#"[["steel", "brass", 0.35]]"#);
    let s = read_valid(&d).unwrap();
    assert!(
        (s.contact_mu(&s.scenario.contacts[0]) - 0.35).abs() <= 0.0,
        "the table's, the pair given the other way round"
    );
}

/// Rung Y.2's field leaves every scene before it as it was (ground rule
/// 2): every smoke, golden, ladder and docs scene, and in the full tier
/// every scene of the reference set, that has no contact is written as a
/// fixed point with no `contacts` in its scenario, and as the version
/// 1.14.0 wrote it (the screw's with a screw or a joint spring, the loop's
/// with a pin or a slot, the coupling's with a coupling, the runner's with
/// a runner or a `bears_on`, the twist's with a twist, else 1.8.0's); each
/// one whose file is Involve's written form (the golden runs, the smoke
/// subset) is written back to its own bytes.  The scenes with one are rung
/// Y.1's six ladder cases (seven since Y.3's journal) and rung Y.9's docs
/// example, `docs/examples/17-latch`, written as the contact's version.  The screws'
/// walk above prints the digest of its scenes (every one without a screw,
/// a joint spring, a coupling or a contact): the same at this rung's
/// parent, where the reader refused the six (rung Y.2's report).
#[test]
fn contacts_leave_every_scene_before_them_byte_identical() {
    let root = involve_testkit::repo_root();
    let mut dirs = vec![
        root.join("tests/golden"),
        root.join(CASES_DIR),
        root.join("docs/examples"),
    ];
    if let Some(r) = involve_testkit::reference("every reference scene written as before") {
        dirs.push(r);
    }
    let (mut n, mut own) = (0, 0);
    let mut with = Vec::new();
    for p in dirs.iter().flat_map(|d| scenes_under(d)) {
        let text = std::fs::read_to_string(&p).unwrap();
        let Ok(doc) = json::loads(&text) else {
            continue;
        };
        if !matches!(doc.get("bodies"), Some(Json::Array(_))) {
            continue;
        }
        let Ok(s) = Scene::parse(&text, Some(p.clone())) else {
            continue;
        };
        // rung Z.2's laws: written as their own version, held by their walk
        if since_pin_skipped(&s, &p) || lawed_skipped(&s, &p) {
            continue;
        }
        let written = s.old_json();
        if contacted(&s) {
            assert_eq!(
                j(&written).get("involve_scene"),
                Some(&Json::Int(involve_scene::CONTACT_SCENE_VERSION)),
                "{}",
                p.display()
            );
            with.push(case_of(&p));
            continue;
        }
        let again = Scene::parse(&written, None).unwrap();
        assert_eq!(again.old_json(), written, "{}: a fixed point", p.display());
        assert!(s.scenario.contacts.is_empty(), "{}", p.display());
        let w = j(&written);
        assert!(
            w.get("scenario")
                .is_some_and(|x| x.get("contacts").is_none()),
            "{}: a scenario written with contacts",
            p.display()
        );
        let before = if screwed(&s) {
            involve_scene::SCREW_SCENE_VERSION
        } else if looped(&s) {
            involve_scene::LOOP_SCENE_VERSION
        } else if coupled(&s) {
            involve_scene::COUPLING_SCENE_VERSION
        } else if runners(&s) {
            involve_scene::RUNNER_SCENE_VERSION
        } else if twisted(&s) {
            involve_scene::TWIST_SCENE_VERSION
        } else {
            version_before_twists(&s)
        };
        assert_eq!(
            w.get("involve_scene"),
            Some(&Json::Int(before)),
            "{}: the version 1.14.0 wrote",
            p.display()
        );
        if p.starts_with(root.join("tests/golden")) {
            assert_eq!(own_text(&s), text, "{}: read and written", p.display());
            own += 1;
        }
        n += 1;
    }
    println!(
        "{n} scenes without a contact written as 1.14.0 wrote them, {own} of them to their own bytes"
    );
    with.sort();
    // the ladder's seven and, from rung Y.9, the docs examples with a contact
    let mut contact_scenes = contact_cases();
    contact_scenes.extend(contact_folders("docs/examples"));
    // (rung AI.2) an exhibit's case with a joint of more than one coordinate (`soft_cup`'s free
    // disc) is written as that later version and skipped above (`newer_skipped`), as every walk
    // of a rung before its feature skips it; the joints' walk takes it
    contact_scenes.retain(|n| !(EXHIBIT_CASES.contains(&n.as_str()) && jointed(&ladder_scene(n))));
    // (rung AM.2) and one with a law or a force law (#33's gear) is written as the later version
    // and skipped above; the forces' walk takes it
    contact_scenes
        .retain(|n| !exhibit_skipped(n, |s, p| since_pin_skipped(s, p) || lawed_skipped(s, p)));
    // (rung AN.15) and a docs example with a force law beside its contacts (the trigger group,
    // `docs/examples/24-trigger`, its pin on the primer's bumper): written as the force law's
    // version and skipped above (`forced_skipped`); the forces' walk takes it
    let forced_docs = forced_examples();
    contact_scenes.retain(|n| !forced_docs.contains(n));
    contact_scenes.sort();
    assert_eq!(with, contact_scenes, "the scenes with a contact");
    assert!(
        own >= 58 && n > own,
        "{n} scenes, {own} in the written form"
    );
}

/// The law cases' folders (rung Z.1's five; rung Z.3's `law_wedge_smooth`,
/// `law_wedge`'s mu = 0 quantity; rung Z.4's `ratchet_clicks_tenth`, the
/// clicks at a tenth of the output rate, `ratchet_clicks_mu`, the clicks
/// with friction, and `law_wedge_lock`, the wedges left to themselves; rung
/// Z.8's `escapement_catch`, a pallet letting its wheel go a tooth a lift;
/// rung AE.1's `escapement_strike`, issue 0003's, its pallet still coming
/// down at the strike; rung AI.2's `soft_jam`, GitHub #19's ratchet jammed
/// at its face, the regularized fallback's case, its fields all the law's
/// and before; rung AI.6's `law_pin_lay`, GitHub #25's law held at gap 0
/// beside a pin laid open, an exhibit's case, [`EXHIBIT_CASES`]; rung AM.2's
/// `law_gear_steady`, GitHub #33's, an exhibit's case on `RED`, off it since rung AM.3b), in
/// the folders' order.
/// Rung AM.2, attempt 3: and `law_pawl_recatch`, GitHub #32's, on `RED`
/// (off it since rung AM.3c).  Rung AM.4: `law_seated_drift` and `law_open_reach_halved`,
/// GitHub #38's lock held still at its step and at half of it, exhibits' cases.  Rung AM.6:
/// `law_fine_step`, issue 0006's escapement at a step under its law row's crossover, its
/// fields `escapement_strike`'s.
const LAW_CASES: [&str; 18] = [
    "cam_lift",
    "cam_liftoff",
    "escapement_catch",
    "escapement_strike",
    "law_fine_step",
    "law_gear_steady",
    "law_open_reach_halved",
    "law_pawl_recatch",
    "law_pin_lay",
    "law_seated_drift",
    "law_wedge",
    "law_wedge_lock",
    "law_wedge_smooth",
    "ratchet_clicks",
    "ratchet_clicks_mu",
    "ratchet_clicks_tenth",
    "ratchet_hold",
    "soft_jam",
];

/// The ladder folders whose `scene.json` gives `tendons.laws` (rung Z.1's
/// five law cases), read from the folders, not typed.
fn law_cases() -> Vec<String> {
    law_folders(CASES_DIR)
}

/// The folders under `dir` (from the repository's root) whose `scene.json`
/// gives `tendons.laws` (rung Z.2; rung AN.6: the version-19 file's
/// top-level `laws`).
fn law_folders(dir: &str) -> Vec<String> {
    let root = involve_testkit::repo_root().join(dir);
    let mut out: Vec<String> = std::fs::read_dir(&root)
        .unwrap()
        .flatten()
        .filter(|e| {
            std::fs::read_to_string(e.path().join("scene.json"))
                .ok()
                .and_then(|t| json::loads(&t).ok())
                .is_some_and(|d| d.get("laws").is_some())
        })
        .filter_map(|e| e.file_name().to_str().map(str::to_string))
        .collect();
    out.sort();
    out
}

/// Rung Z.2 raised the version with its field, as rungs E.3 to Y.2 did: a
/// scene with a law (rung Z.1's five ladder cases, which state 3) is written
/// as `LAW_SCENE_VERSION`, the one after `CONTACT_SCENE_VERSION`, whatever
/// version it states, and reads back as itself, its laws as written key for
/// key and typed as written; an empty `laws` list raises it as one law
/// does; without the key, the version of before (the screw's for the
/// clicks, whose pawl's spring is a joint spring; the spring's or the
/// tendon section's for the other four; rung AM.4: the contact's for an
/// exhibit's case with a contact beside its law, #38's lock).
#[test]
fn a_law_raises_the_version_written() {
    use involve_scene::tendons::{LawInterp, LawSense};
    use involve_scene::{CONTACT_SCENE_VERSION, LAW_SCENE_VERSION, READ_VERSIONS};
    assert_eq!(LAW_SCENE_VERSION, CONTACT_SCENE_VERSION + 1);
    // (the newest read the joint pin's since rung AA.2, the belt's since rung AB.2, the joint of more than one
    // coordinate's since rung AC.2, the force law's since rung AD.2)
    assert_eq!(
        READ_VERSIONS.iter().max(),
        Some(&involve_scene::STRICT_SCENE_VERSION)
    );
    let laws = |d: &Json| d.get("tendons").and_then(|x| x.get("laws")).cloned();
    let written = |doc: &Json, name: &str| {
        let s = read_valid(doc).unwrap_or_else(|e| panic!("{name}: {e}"));
        let w = s.old_json();
        let again = Scene::parse(&w, None).unwrap();
        assert_eq!(again.old_json(), w, "{name}: a fixed point");
        assert_eq!(again.tendons, s.tendons, "{name}");
        match j(&w).get("involve_scene") {
            Some(Json::Int(v)) => *v,
            x => panic!("{x:?}"),
        }
    };
    let cases = law_cases();
    assert_eq!(
        cases, LAW_CASES,
        "rung Z.1's five, Z.3's one, Z.4's three, Z.8's one, AE.1's one and AI.2's one"
    );
    // (rung AM.2) an exhibit's case with a later family's fields (#33's gear, its force laws) is
    // written as that family's version and raised by its walk
    for name in cases
        .iter()
        .filter(|n| !exhibit_skipped(n, since_pin_skipped))
    {
        let d = old_ladder_doc(name);
        for v in READ_VERSIONS {
            let mut e = d.clone();
            *at(&mut e, &["involve_scene"]) = Json::Int(v);
            assert_eq!(written(&e, name), LAW_SCENE_VERSION, "{name}, stated {v}");
        }
        let s = read_valid(&d).unwrap();
        assert_eq!(
            laws(&j(&s.old_json())),
            laws(&d),
            "{name}: the laws as written"
        );
        let mut empty = d.clone();
        *at(&mut empty, &["tendons", "laws"]) = j("[]");
        assert_eq!(written(&empty, name), LAW_SCENE_VERSION, "{name}: []");
        let mut none = d.clone();
        remove(&mut none, &["tendons", "laws"]);
        let s = read_valid(&none).unwrap_or_else(|e| panic!("{name}: {e}"));
        let before = if contacted(&s) {
            CONTACT_SCENE_VERSION
        } else if screwed(&s) {
            involve_scene::SCREW_SCENE_VERSION
        } else {
            version_before_twists(&s)
        };
        let w = s.old_json();
        assert_eq!(
            j(&w).get("involve_scene"),
            Some(&Json::Int(before)),
            "{name} without its laws"
        );
        assert!(!w.contains("\"laws\""), "{name}");
    }
    // typed as written: the cam's spline, its point given and no period; the ratchet's tooth,
    // periodic and straight; the wedge's mu
    let s = read_valid(&old_ladder_doc("cam_lift")).unwrap();
    let l = &s.tendons.as_ref().unwrap().laws[0];
    assert_eq!(
        (
            l.name.as_str(),
            l.body_a.as_str(),
            l.body_b.as_str(),
            l.sense,
            l.interp,
            l.period,
            l.point,
            l.mu,
            l.profile.len()
        ),
        (
            "profile",
            "Cam",
            "Follower",
            LawSense::AtLeast,
            LawInterp::Spline,
            None,
            Some([0.0, 0.0, 0.0]),
            None,
            9
        )
    );
    let s = read_valid(&old_ladder_doc("ratchet_hold")).unwrap();
    for l in &s.tendons.as_ref().unwrap().laws {
        assert_eq!(l.interp, LawInterp::Linear, "{}: linear by default", l.name);
        assert!(
            l.period.is_some_and(|p| (p - l.span()).abs() <= 0.0),
            "{}: its period its span",
            l.name
        );
    }
    let s = read_valid(&old_ladder_doc("law_wedge")).unwrap();
    let l = &s.tendons.as_ref().unwrap().laws[0];
    assert!((s.law_mu(l) - 0.2).abs() <= 0.0, "the wedge's own mu");
}

/// A law's `mu` left out is the friction table's for its two bodies'
/// materials, as a contact's is, when it has a `point`; without a `point`
/// it has no friction, whatever the table says (the owner's ruling 4 (a):
/// friction acts at the point).
#[test]
fn a_laws_mu_left_out_is_the_tables_at_its_point() {
    // rung AN.6: the case is version 19, its laws at the top level
    let mut d = ladder_doc("law_wedge");
    remove(&mut d, &["laws", "0", "mu"]);
    let mu = |d: &Json| {
        let s = read_valid(d).unwrap();
        s.law_mu(&s.tendons.as_ref().unwrap().laws[0])
    };
    assert!(mu(&d).abs() <= 0.0, "none");
    let names: Vec<String> = match d.get("bodies") {
        Some(Json::Array(bs)) => bs
            .iter()
            .map(|b| match b.get("name") {
                Some(Json::Str(n)) => n.clone(),
                x => panic!("{x:?}"),
            })
            .collect(),
        x => panic!("{x:?}"),
    };
    let index = |n: &str| names.iter().position(|x| x == n).unwrap().to_string();
    *at(&mut d, &["bodies", &index("Wedge"), "material"]) = j("\"steel\"");
    *at(&mut d, &["bodies", &index("Follower"), "material"]) = j("\"brass\"");
    *at(&mut d, &["friction"]) = j(r#"[["brass", "steel", 0.35]]"#);
    assert!(
        (mu(&d) - 0.35).abs() <= 0.0,
        "the table's, the pair given the other way round"
    );
    remove(&mut d, &["laws", "0", "point"]);
    assert!(mu(&d).abs() <= 0.0, "no point, no friction");
}

/// Rung Z.2's field leaves every scene before it as it was (ground rule
/// 2): every smoke, golden, ladder and docs scene, and in the full tier
/// every scene of the reference set, that has no law is written as a fixed
/// point with no `laws` in its tendons, and as the version 1.15.0 wrote it
/// (the contact's with a contact, the screw's with a screw or a joint
/// spring, the loop's with a pin or a slot, the coupling's with a coupling,
/// the runner's with a runner or a `bears_on`, the twist's with a twist,
/// else 1.8.0's); each one whose file is Involve's written form (the golden
/// runs, the smoke subset) is written back to its own bytes.  The scenes
/// with one are rung Z.1's five ladder cases, written as the law's version.
/// The digest of every written form without a law is printed: the same at
/// this rung's parent, where the reader refused the five and the walk
/// skipped them at their parse (this rung's report).
#[test]
fn laws_leave_every_scene_before_them_byte_identical() {
    let root = involve_testkit::repo_root();
    let mut dirs = vec![
        root.join("tests/golden"),
        root.join(CASES_DIR),
        root.join("docs/examples"),
    ];
    if let Some(r) = involve_testkit::reference("every reference scene written as before") {
        dirs.push(r);
    }
    let (mut n, mut own) = (0, 0);
    let mut with = Vec::new();
    let mut all = involve_testkit::Sha256::default();
    for p in dirs.iter().flat_map(|d| scenes_under(d)) {
        let text = std::fs::read_to_string(&p).unwrap();
        let Ok(doc) = json::loads(&text) else {
            continue;
        };
        if !matches!(doc.get("bodies"), Some(Json::Array(_))) {
            continue;
        }
        let Ok(s) = Scene::parse(&text, Some(p.clone())) else {
            continue;
        };
        if since_pin_skipped(&s, &p) {
            continue;
        }
        let written = s.old_json();
        if lawed(&s) {
            assert_eq!(
                j(&written).get("involve_scene"),
                Some(&Json::Int(involve_scene::LAW_SCENE_VERSION)),
                "{}",
                p.display()
            );
            with.push(case_of(&p));
            continue;
        }
        let again = Scene::parse(&written, None).unwrap();
        assert_eq!(again.old_json(), written, "{}: a fixed point", p.display());
        assert!(
            s.tendons.as_ref().is_none_or(|t| t.laws.is_empty()),
            "{}",
            p.display()
        );
        let w = j(&written);
        assert!(
            w.get("tendons").is_none_or(|x| x.get("laws").is_none()),
            "{}: tendons written with laws",
            p.display()
        );
        let before = if contacted(&s) {
            involve_scene::CONTACT_SCENE_VERSION
        } else if screwed(&s) {
            involve_scene::SCREW_SCENE_VERSION
        } else if looped(&s) {
            involve_scene::LOOP_SCENE_VERSION
        } else if coupled(&s) {
            involve_scene::COUPLING_SCENE_VERSION
        } else if runners(&s) {
            involve_scene::RUNNER_SCENE_VERSION
        } else if twisted(&s) {
            involve_scene::TWIST_SCENE_VERSION
        } else {
            version_before_twists(&s)
        };
        assert_eq!(
            w.get("involve_scene"),
            Some(&Json::Int(before)),
            "{}: the version 1.15.0 wrote",
            p.display()
        );
        if p.starts_with(root.join("tests/golden")) {
            assert_eq!(own_text(&s), text, "{}: read and written", p.display());
            own += 1;
        }
        all.update(
            p.strip_prefix(&root)
                .unwrap_or(&p)
                .to_string_lossy()
                .as_bytes(),
        );
        all.update(written.as_bytes());
        n += 1;
    }
    println!(
        "{n} scenes without a law written as 1.15.0 wrote them, {own} of them to their own \
         bytes; the written forms' digest {}",
        all.hex()
    );
    with.sort();
    let mut law_scenes = law_cases();
    law_scenes.extend(law_folders("docs/examples"));
    // (rung AM.2) an exhibit's case with a later family's fields (#33's gear, its force laws
    // written as their version) is skipped above; the forces' walk takes it
    law_scenes.retain(|n| !exhibit_skipped(n, since_pin_skipped));
    law_scenes.sort();
    assert_eq!(with, law_scenes, "the scenes with a law");
    assert!(
        own >= 58 && n > own,
        "{n} scenes, {own} in the written form"
    );
}

/// The ladder folders whose `scene.json` gives a joint a pin (rung AA.2's
/// fields: rung AA.1's `chain_pendulum`, rung AA.3's `world_reactions`,
/// whose Lever's `pin` makes its run write the reactions, and since rung
/// AA.4 `pin_friction`, its hinge's `mu` at a `pin_radius` where its `pin`
/// held a `mu` the pin's reader refused by name while it was on `RED`),
/// read from the folders, not typed: the ones that read.
fn pin_cases() -> Vec<String> {
    let root = involve_testkit::repo_root().join(CASES_DIR);
    let mut out: Vec<String> = std::fs::read_dir(&root)
        .unwrap()
        .flatten()
        .filter(|e| {
            Scene::load(e.path().join("scene.json"))
                .ok()
                .is_some_and(|s| pinned(&s))
        })
        .filter_map(|e| e.file_name().to_str().map(str::to_string))
        .collect();
    out.sort();
    out
}

/// The `docs/examples` folders whose `scene.json` gives a joint a pin (rung
/// AA.8: `19-arm`, the printed arm), read from the folders as `pin_cases`
/// reads the ladder's; at least one, so the walk above is held to read them.
fn pinned_examples() -> Vec<String> {
    let root = involve_testkit::repo_root().join("docs/examples");
    let mut out: Vec<String> = std::fs::read_dir(&root)
        .unwrap()
        .flatten()
        .filter(|e| {
            Scene::load(e.path().join("scene.json"))
                .ok()
                .is_some_and(|s| pinned(&s))
        })
        .filter_map(|e| e.file_name().to_str().map(str::to_string))
        .collect();
    out.sort();
    assert!(!out.is_empty(), "a docs example with a joint's pin");
    out
}

/// Rung AA.2 raised the version with its fields, as rungs E.3 to Z.2 did: a
/// scene with a joint's `pin_radius` or `pin` (rung AA.1's `chain_pendulum`,
/// which states 3, rung AA.3's `world_reactions` and rung AA.4's
/// `pin_friction`) is written as
/// `PIN_SCENE_VERSION`, the one after `LAW_SCENE_VERSION`, whatever version it states, and reads back as
/// itself, its joints as written key for key and typed as written; a `pin`
/// alone raises it as `pin_radius` does; without either, the version of
/// before (the tendon section's for the pendulum), with no pin key written.
#[test]
fn a_joint_pin_raises_the_version_written() {
    use involve_scene::tendons::JointPin;
    use involve_scene::{LAW_SCENE_VERSION, PIN_SCENE_VERSION, READ_VERSIONS};
    assert_eq!(PIN_SCENE_VERSION, LAW_SCENE_VERSION + 1);
    // (the newest read the belt's since rung AB.2, the joint of more than one coordinate's since
    // rung AC.2, the force law's since rung AD.2)
    assert_eq!(
        READ_VERSIONS.iter().max(),
        Some(&involve_scene::STRICT_SCENE_VERSION)
    );
    let joints = |d: &Json| d.get("tendons").and_then(|x| x.get("joints")).cloned();
    let written = |doc: &Json, name: &str| {
        let s = read_valid(doc).unwrap_or_else(|e| panic!("{name}: {e}"));
        let w = s.old_json();
        let again = Scene::parse(&w, None).unwrap();
        assert_eq!(again.old_json(), w, "{name}: a fixed point");
        assert_eq!(again.tendons, s.tendons, "{name}");
        match j(&w).get("involve_scene") {
            Some(Json::Int(v)) => *v,
            x => panic!("{x:?}"),
        }
    };
    let cases = pin_cases();
    // rung AA.1's pendulum, (rung AA.3) world_reactions, whose Lever declares a design check's
    // pin so its run writes the reaction arrays under ruling 5 (a), and (rung AA.4) pin_friction,
    // rewritten in the batch's fields, a mu at its hinge's pin_radius
    assert_eq!(
        cases,
        ["chain_pendulum", "pin_friction", "world_reactions"],
        "rung AA.1's pendulum, AA.3's world_reactions and AA.4's pin_friction"
    );
    for name in &cases {
        let d = old_ladder_doc(name);
        for v in READ_VERSIONS {
            let mut e = d.clone();
            *at(&mut e, &["involve_scene"]) = Json::Int(v);
            assert_eq!(written(&e, name), PIN_SCENE_VERSION, "{name}, stated {v}");
        }
        let s = read_valid(&d).unwrap();
        assert_eq!(
            joints(&j(&s.old_json())),
            joints(&d),
            "{name}: the joints as written"
        );
        let mut none = d.clone();
        // each case's pin, whichever field it is written in (the pendulum's and
        // pin_friction's `pin_radius`, world_reactions' `pin`)
        for key in ["pin_radius", "pin"] {
            remove(&mut none, &["tendons", "joints", "0", key]);
        }
        let s = read_valid(&none).unwrap_or_else(|e| panic!("{name}: {e}"));
        let w = s.old_json();
        assert_eq!(
            j(&w).get("involve_scene"),
            Some(&Json::Int(version_before_twists(&s))),
            "{name} without its pin"
        );
        assert!(
            !w.contains("\"pin_radius\"") && !w.contains("\"pin\""),
            "{name}"
        );
    }
    // typed as written: the pendulum's pin radius, its friction radius; a `pin` in its place
    // (its radius the same, so the two may stand together), its four fields typed and its
    // friction radius the pin's
    let d = old_ladder_doc("chain_pendulum");
    let s = read_valid(&d).unwrap();
    let jt = &s.tendons.as_ref().unwrap().joints[0];
    assert_eq!(
        (jt.pin_radius, jt.pin.as_ref(), jt.friction_pin_radius()),
        (Some(0.00125), None, Some(0.00125))
    );
    let mut pinned_doc = d.clone();
    remove(&mut pinned_doc, &["tendons", "joints", "0", "pin_radius"]);
    *at(&mut pinned_doc, &["tendons", "joints", "0", "pin"]) =
        j(r#"{"radius": 0.00125, "material": "steel", "break_load": 40.0, "safety_factor": 2.0}"#);
    assert_eq!(written(&pinned_doc, "a pin alone"), PIN_SCENE_VERSION);
    let s = read_valid(&pinned_doc).unwrap();
    let jt = &s.tendons.as_ref().unwrap().joints[0];
    assert_eq!(
        (jt.pin_radius, jt.pin.as_ref(), jt.friction_pin_radius()),
        (
            None,
            Some(&JointPin {
                radius: 0.00125,
                material: Some("steel".into()),
                break_load: Some(40.0),
                safety_factor: 2.0,
            }),
            Some(0.00125)
        )
    );
    assert_eq!(
        joints(&j(&s.old_json())),
        joints(&pinned_doc),
        "the pin as written"
    );
    // the pin's defaults: no material, no break_load (not judged), a safety factor of 1
    *at(&mut pinned_doc, &["tendons", "joints", "0", "pin"]) = j(r#"{"radius": 0.00125}"#);
    let s = read_valid(&pinned_doc).unwrap();
    assert_eq!(
        s.tendons.as_ref().unwrap().joints[0].pin,
        Some(JointPin {
            radius: 0.00125,
            material: None,
            break_load: None,
            safety_factor: 1.0,
        })
    );
}

/// Rung AA.2's fields leave every scene before them as it was (ground rule
/// 2): every smoke, golden, ladder and docs scene, and in the full tier
/// every scene of the reference set, that has no joint's pin is written as
/// a fixed point with no `pin_radius` or `pin` in its joints, and as the
/// version 1.16.0 wrote it (the law's with a law, the contact's with a
/// contact, ... else 1.8.0's); each one whose file is Involve's written form
/// (the golden runs, the smoke subset) is written back to its own bytes.
/// The scenes with one are the ladder's that read with a pin (rung AA.1's
/// `chain_pendulum`, rung AA.3's `world_reactions`, rung AA.4's
/// `pin_friction`), written as the pin's version.  The digest of every written form without a pin is printed: the
/// same as the law walk's at rung AA.2's parent, where the reader refused the
/// pendulum and that walk skipped it at its parse (AA.2's report).
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one walk, read down; rung AB.2's skip of the belts took it past the limit"
)]
fn pins_leave_every_scene_before_them_byte_identical() {
    let root = involve_testkit::repo_root();
    let mut dirs = vec![
        root.join("tests/golden"),
        root.join(CASES_DIR),
        root.join("docs/examples"),
    ];
    if let Some(r) = involve_testkit::reference("every reference scene written as before") {
        dirs.push(r);
    }
    let (mut n, mut own) = (0, 0);
    let mut with = Vec::new();
    let mut all = involve_testkit::Sha256::default();
    for p in dirs.iter().flat_map(|d| scenes_under(d)) {
        let text = std::fs::read_to_string(&p).unwrap();
        let Ok(doc) = json::loads(&text) else {
            continue;
        };
        if !matches!(doc.get("bodies"), Some(Json::Array(_))) {
            continue;
        }
        let Ok(s) = Scene::parse(&text, Some(p.clone())) else {
            continue;
        };
        // rung AB.2's belts, written as the belt's version and held by their own walk
        if forced_skipped(&s, &p) || jointed_skipped(&s, &p) || belted_skipped(&s, &p) {
            continue;
        }
        let written = s.old_json();
        if pinned(&s) {
            assert_eq!(
                j(&written).get("involve_scene"),
                Some(&Json::Int(involve_scene::PIN_SCENE_VERSION)),
                "{}",
                p.display()
            );
            with.push(case_of(&p));
            continue;
        }
        let again = Scene::parse(&written, None).unwrap();
        assert_eq!(again.old_json(), written, "{}: a fixed point", p.display());
        assert!(
            s.tendons.as_ref().is_none_or(|t| t
                .joints
                .iter()
                .all(|x| x.pin_radius.is_none() && x.pin.is_none())),
            "{}",
            p.display()
        );
        assert!(
            !pinned(&again),
            "{}: joints written with a pin",
            p.display()
        );
        let before = if lawed(&s) {
            involve_scene::LAW_SCENE_VERSION
        } else if contacted(&s) {
            involve_scene::CONTACT_SCENE_VERSION
        } else if screwed(&s) {
            involve_scene::SCREW_SCENE_VERSION
        } else if looped(&s) {
            involve_scene::LOOP_SCENE_VERSION
        } else if coupled(&s) {
            involve_scene::COUPLING_SCENE_VERSION
        } else if runners(&s) {
            involve_scene::RUNNER_SCENE_VERSION
        } else if twisted(&s) {
            involve_scene::TWIST_SCENE_VERSION
        } else {
            version_before_twists(&s)
        };
        assert_eq!(
            j(&written).get("involve_scene"),
            Some(&Json::Int(before)),
            "{}: the version 1.16.0 wrote",
            p.display()
        );
        if p.starts_with(root.join("tests/golden")) {
            assert_eq!(own_text(&s), text, "{}: read and written", p.display());
            own += 1;
        }
        all.update(
            p.strip_prefix(&root)
                .unwrap_or(&p)
                .to_string_lossy()
                .as_bytes(),
        );
        all.update(written.as_bytes());
        n += 1;
    }
    println!(
        "{n} scenes without a joint's pin written as 1.16.0 wrote them, {own} of them to their \
         own bytes; the written forms' digest {}",
        all.hex()
    );
    with.sort();
    // the ladder's pinned cases, and since rung AA.8 the docs' examples that give a joint
    // a pin (`docs/examples/19-arm`, whose shoulder and elbow turn on printed pins)
    let mut want = pin_cases();
    want.extend(pinned_examples());
    want.sort();
    assert_eq!(with, want, "the scenes with a joint's pin");
    assert!(
        own >= 58 && n > own,
        "{n} scenes, {own} in the written form"
    );
}

/// The version 1.17.0 wrote a scene as: the newest whose field it gives,
/// the joint pin's down to the twist's, else [`version_before_twists`]
/// (rung AB.2: the chain `pins_leave_every_scene_before_them_byte_identical`
/// ends in, with the pin's at its head).
fn version_before_belts(s: &Scene) -> i64 {
    if pinned(s) {
        involve_scene::PIN_SCENE_VERSION
    } else if lawed(s) {
        involve_scene::LAW_SCENE_VERSION
    } else if contacted(s) {
        involve_scene::CONTACT_SCENE_VERSION
    } else if screwed(s) {
        involve_scene::SCREW_SCENE_VERSION
    } else if looped(s) {
        involve_scene::LOOP_SCENE_VERSION
    } else if coupled(s) {
        involve_scene::COUPLING_SCENE_VERSION
    } else if runners(s) {
        involve_scene::RUNNER_SCENE_VERSION
    } else if twisted(s) {
        involve_scene::TWIST_SCENE_VERSION
    } else {
        version_before_twists(s)
    }
}

/// The ladder folders whose `scene.json` gives a belt (rung AB.2's fields:
/// rung AB.1's three belt cases, each a `closed` cord), read from the
/// folders, not typed: the ones that read.
fn belt_cases() -> Vec<String> {
    let root = involve_testkit::repo_root().join(CASES_DIR);
    let mut out: Vec<String> = std::fs::read_dir(&root)
        .unwrap()
        .flatten()
        .filter(|e| {
            Scene::load(e.path().join("scene.json"))
                .ok()
                .is_some_and(|s| belted(&s))
        })
        .filter_map(|e| e.file_name().to_str().map(str::to_string))
        .collect();
    out.sort();
    out
}

/// The `docs/examples` folders whose `scene.json` has a belt (rung AB.8:
/// `20-belt`, the turntable), read from the folders as [`belt_cases`] reads
/// the ladder's; at least one, so the walk below is held to read them.
fn belted_examples() -> Vec<String> {
    let root = involve_testkit::repo_root().join("docs/examples");
    let mut out: Vec<String> = std::fs::read_dir(&root)
        .unwrap()
        .flatten()
        .filter(|e| {
            Scene::load(e.path().join("scene.json"))
                .ok()
                .is_some_and(|s| belted(&s))
        })
        .filter_map(|e| e.file_name().to_str().map(str::to_string))
        .collect();
    out.sort();
    assert!(!out.is_empty(), "a docs example with a belt");
    out
}

/// Rung AB.2 raised the version with its fields, as rungs E.3 to AA.2 did:
/// a scene with a cord's `closed` or a wrap's `teeth` (rung AB.1's three
/// belt cases, which state 3) is written as `BELT_SCENE_VERSION`, the one
/// after `PIN_SCENE_VERSION`, whatever version it states, and reads back as
/// itself, its cords as written key for key and typed as written; `teeth`
/// alone (on an open cord's wrap, ruling 3 (a)) raises it as `closed`
/// does, and either given `false` raises it too (1.17.0's reader refuses
/// the key itself); without either, the version of before, with neither
/// key written.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one walk of the cases, then the fields one at a time, read down"
)]
fn a_belt_raises_the_version_written() {
    use involve_scene::{BELT_SCENE_VERSION, PIN_SCENE_VERSION, READ_VERSIONS};
    assert_eq!(BELT_SCENE_VERSION, PIN_SCENE_VERSION + 1);
    // (the newest read the joint of more than one coordinate's since rung AC.2, the force law's
    // since rung AD.2)
    assert_eq!(
        READ_VERSIONS.iter().max(),
        Some(&involve_scene::STRICT_SCENE_VERSION)
    );
    let cables = |d: &Json| d.get("tendons").and_then(|x| x.get("cables")).cloned();
    let written = |doc: &Json, name: &str| {
        let s = read_valid(doc).unwrap_or_else(|e| panic!("{name}: {e}"));
        let w = s.old_json();
        let again = Scene::parse(&w, None).unwrap();
        assert_eq!(again.old_json(), w, "{name}: a fixed point");
        assert_eq!(again.tendons, s.tendons, "{name}");
        match j(&w).get("involve_scene") {
            Some(Json::Int(v)) => *v,
            x => panic!("{x:?}"),
        }
    };
    let cases = own_fields(belt_cases());
    assert_eq!(
        cases,
        ["belt_ratio", "belt_slip", "belt_tensioner"],
        "rung AB.1's three belt cases"
    );
    for name in &cases {
        let d = old_ladder_doc(name);
        for v in READ_VERSIONS {
            let mut e = d.clone();
            *at(&mut e, &["involve_scene"]) = Json::Int(v);
            assert_eq!(written(&e, name), BELT_SCENE_VERSION, "{name}, stated {v}");
        }
        let s = read_valid(&d).unwrap();
        assert_eq!(
            cables(&j(&s.old_json())),
            cables(&d),
            "{name}: the cords as written"
        );
        // typed as written: every cord of the case closed, round wraps alone, none toothed
        let t = s.tendons.as_ref().unwrap();
        assert!(
            t.cables.iter().all(|c| c.closed
                && c.nodes.len() >= 2
                && c.nodes.iter().all(|n| n.type_name() == "wrap" && !n.teeth)),
            "{name}"
        );
        // `closed: false` given raises it as true does (an open route needs its ends: the
        // case's first cord is given two, its wraps between them)
        let mut open = d.clone();
        *at(&mut open, &["tendons", "cables", "0", "closed"]) = Json::Bool(false);
        let first = |end: &str| {
            j(&format!(
                r#"{{"type": "end", "body": "Frame", "point": [{end}, 0, 0.3]}}"#
            ))
        };
        let Json::Array(nodes) = at(&mut open, &["tendons", "cables", "0", "nodes"]) else {
            panic!("{name}: nodes")
        };
        nodes.insert(0, first("-0.1"));
        nodes.push(first("0.3"));
        let other_closed = t.cables.len() > 1;
        assert_eq!(written(&open, name), BELT_SCENE_VERSION, "{name}, open");
        if !other_closed {
            // without the key, the version of before (the tendon section's for a lone cord)
            remove(&mut open, &["tendons", "cables", "0", "closed"]);
            let s = read_valid(&open).unwrap_or_else(|e| panic!("{name}: {e}"));
            let w = s.old_json();
            assert_eq!(
                j(&w).get("involve_scene"),
                Some(&Json::Int(version_before_belts(&s))),
                "{name} without its closed"
            );
            assert!(
                !w.contains("\"closed\"") && !w.contains("\"teeth\""),
                "{name}"
            );
        }
    }
    // a wrap's teeth alone, on an open cord's wrap, true and false: the belt's version, typed as
    // written; taken away, the version of before (the tendon section's)
    let capstan = old_ladder_doc("capstan_slip");
    let wrap = match at(&mut capstan.clone(), &["tendons", "cables", "0", "nodes"]) {
        Json::Array(n) => n
            .iter()
            .position(|x| matches!(x.get("type"), Some(Json::Str(t)) if t == "wrap"))
            .expect("capstan_slip: a wrap"),
        _ => panic!("capstan_slip: nodes"),
    };
    let at_wrap = wrap.to_string();
    for teeth in [true, false] {
        let mut toothed = capstan.clone();
        *at(
            &mut toothed,
            &["tendons", "cables", "0", "nodes", &at_wrap, "teeth"],
        ) = Json::Bool(teeth);
        assert_eq!(
            written(&toothed, "teeth"),
            BELT_SCENE_VERSION,
            "teeth {teeth}"
        );
        let s = read_valid(&toothed).unwrap();
        let cord = &s.tendons.as_ref().unwrap().cables[0];
        assert!(!cord.closed);
        assert_eq!(cord.nodes[wrap].teeth, teeth);
        assert!(
            cord.nodes
                .iter()
                .enumerate()
                .all(|(i, n)| i == wrap || !n.teeth)
        );
        assert_eq!(
            cables(&j(&s.old_json())),
            cables(&toothed),
            "the teeth as written"
        );
    }
    let s = read_valid(&capstan).unwrap();
    assert!(!belted(&s), "capstan_slip gives no belt field");
    assert_eq!(
        j(&s.old_json()).get("involve_scene"),
        Some(&Json::Int(version_before_belts(&s)))
    );
}

/// The ladder cases on `RED` whose scene the reader reads (rung AB.2): the
/// belt's three, refused by `Model::new` at their `closed` until the closed
/// route is solved.  The springs walk took no `RED` case (rung Q.2), each
/// one's scene being refused by the reader; these are walked since the
/// reader took them (AB.1's skip lifted), and each must be on `RED` and
/// read.  Rung AB.4 (1.18.0): the belt's three left `RED` (the step solves
/// a closed cord), so none is left here, and the walk takes them as it
/// takes every live case.
///
/// Rung AC.2 (1.19.0): the reader takes three cases of the joints of more
/// than one coordinate (Q.7's `free_drop`, AC.1's `gimbal` and
/// `dropped_part`), which `Model::new` refuses at their `kind` until the
/// step has their coordinates.  Q.7's `conical_pendulum` is still refused
/// by the reader, at its ball's `tendons.joints[]` entry's `damping` (a
/// field Q.7 proposed and rung AC.2's pass line does not name).
///
/// Rung AC.4 (1.19.0): the step has their coordinates and the three left
/// `RED`, so none is left here again, and the walk takes them as it takes
/// every live case.
///
/// Rung AD.2 (1.20.0): the reader takes rung AD.1's three force-law cases
/// (`tendons.forces[]`), which `Model::new` refuses at `tendons.forces`
/// until the step has their laws; each leaves this list in the commit that
/// takes it off `RED`.
///
/// Rung AD.3 (1.20.0): the step has the magnet's and the damper's laws, and
/// `magnet_latch` and `damper_terminal` left `RED` and this list; the walk
/// takes them as it takes every live case.  `bumper_settle` waited for the
/// bumper's law.
///
/// Rung AD.4 (1.20.0): the step has the bumper's law and `bumper_settle`
/// left `RED` and this list, which is empty: every ladder case is live.
///
/// Rung AE.1 (1.21.0): `escapement_strike`, issue 0003's escapement, is on
/// `RED` and runs (the owner's ruling (a): a fix's case red by its own
/// number, the wheel's turn missed), so its scene reads and is walked; it
/// leaves this list in the commit that takes it off `RED`.
///
/// Rung AE.2 (1.21.0): the step holds the strike and `escapement_strike`
/// left `RED` and this list, which is empty again: every ladder case is
/// live.
///
/// Rung AF.1 (1.21.1): the four cases unpacked from 1.21.0's issue exhibits
/// ([`EXHIBIT_CASES`]) are on `RED` and run (each a fix's case red by its
/// own number, as the escapement was), so their scenes read and are
/// walked; each leaves this list in the commit that takes it off `RED`.
/// Rung AF.3: `drive_drag` left (the given coordinate's friction booked).
/// Rung AF.4: `coupling_catch_loss` left (a catch step books the mesh's
/// slip at its load, the catch's impulse left in the balance).  Rung AF.5:
/// `belt_hold_slip` left (a slipping belt's wrap keeps its marker's place
/// on the arc, its material remapped after each step).  Rung AF.6:
/// `fourbar_drag` left (a joint's friction whose rate a loop's rows fix
/// takes the slip at that rate's sign), and the list is empty again.
/// Rung AJ.11 (1.23.1): #27's pair, `slide_pressed` and `thread_pushed`, on
/// `RED` and run until the bounds of a world slide and a thread read a
/// contact's push, and off it in the same rung: the list is empty again.
/// Rung AM.2 (1.27.0): #33's gear ([`EXHIBIT_CASES`]) is on `RED` and
/// reads (its run misses its count), so its scene is walked; it leaves
/// this list in the commit that takes it off `RED` (rung AM.3b).
/// Rung AM.2, attempt 3: and #32's pawl, which reads and stops (AM.3).
/// Rung AM.3c: `law_pawl_recatch` left (a law's friction row at a catch
/// past its jam takes its stick branch where the slip is inconsistent).
/// Rung AM.3b: `law_gear_steady` left (a closed law's follower's stuck
/// tangent kept first, a tangent at its bound clamped, a law in a cycle of
/// stuck rows holding its gap), and the list is empty again.
/// Rung AM.11 (1.27.0): #10's worm turntable ([`EXHIBIT_CASES`]) is on `RED` and reads (its run
/// stops on its mesh's loss row), so its scene is walked; it leaves this list in the commit that
/// takes it off `RED`.
/// Rung AM.12 (1.27.0): #29's hinged trap ([`EXHIBIT_CASES`]) is on `RED` and reads (its run stops
/// at the plate's back border), so its scene is walked; it leaves this list in the commit that
/// takes it off `RED`, which the same rung's fix does.
const RED_READ: [&str; 1] = ["coupling_lossy_drag_reversal"];

/// AB.1's skip lifted: each [`RED_READ`] case is on `RED`, reads, and is
/// written as a fixed point; every other `RED` case is still refused by
/// the reader (so the springs walk skips no scene that reads).
#[test]
fn the_red_cases_the_reader_takes_are_walked() {
    let root = involve_testkit::repo_root();
    let red = red_ladder_cases();
    for n in &red {
        let p = root.join(CASES_DIR).join(n).join("scene.json");
        let r = Scene::load(&p);
        if RED_READ.contains(&n.as_str()) {
            let s = r.unwrap_or_else(|e| panic!("{n}: {e}"));
            s.validate().unwrap_or_else(|e| panic!("{n}: {e}"));
            let once = s.old_json();
            let again = Scene::parse(&once, None).unwrap();
            assert_eq!(again.old_json(), once, "{n}: a fixed point");
            println!("on RED, read: {n}");
        } else {
            let e = r.and_then(|s| s.validate().map(|()| s)).err();
            assert!(e.is_some(), "{n}: on RED and read: add it to RED_READ");
            println!("on RED, refused by the reader: {n}: {}", e.unwrap().field);
        }
    }
    for n in RED_READ {
        assert!(red.iter().any(|x| x == n), "{n}: in RED_READ, not on RED");
    }
}

/// Rung AB.2's fields leave every scene before them as it was (ground rule
/// 2): every smoke, golden, ladder and docs scene, and in the full tier
/// every scene of the reference set, that has no belt is written as a fixed
/// point with no `closed` or `teeth`, and as the version 1.17.0 wrote it
/// ([`version_before_belts`]); each one whose file is Involve's written form
/// (the golden runs, the smoke subset) is written back to its own bytes.
/// The scenes with one are the ladder's that read with a belt (rung AB.1's
/// three) and the docs' (rung AB.8's `20-belt`), written as the belt's
/// version and read back from it as a fixed point.  The digest of every written form
/// without a belt is printed: the same as this walk's at rung AB.2's
/// parent, where the reader refused the three belt cases and the walk
/// skipped them at their parse (AB.2's report).
#[test]
fn belts_leave_every_scene_before_them_byte_identical() {
    let root = involve_testkit::repo_root();
    let mut dirs = vec![
        root.join("tests/golden"),
        root.join(CASES_DIR),
        root.join("docs/examples"),
    ];
    if let Some(r) = involve_testkit::reference("every reference scene written as before") {
        dirs.push(r);
    }
    let (mut n, mut own) = (0, 0);
    let mut with = Vec::new();
    let mut all = involve_testkit::Sha256::default();
    for p in dirs.iter().flat_map(|d| scenes_under(d)) {
        let text = std::fs::read_to_string(&p).unwrap();
        let Ok(doc) = json::loads(&text) else {
            continue;
        };
        if !matches!(doc.get("bodies"), Some(Json::Array(_))) {
            continue;
        }
        let Ok(s) = Scene::parse(&text, Some(p.clone())) else {
            continue;
        };
        // rung AC.2: a scene with a joint of more than one coordinate is written as its version,
        // held by its own walk (the reader refused each until then, and this walk skipped it at
        // its parse)
        // rung AD.2: and a scene with a force law
        if forced_skipped(&s, &p) || jointed_skipped(&s, &p) {
            continue;
        }
        let written = s.old_json();
        if belted(&s) {
            assert_eq!(
                j(&written).get("involve_scene"),
                Some(&Json::Int(involve_scene::BELT_SCENE_VERSION)),
                "{}",
                p.display()
            );
            let again = Scene::parse(&written, None).unwrap();
            assert_eq!(again.old_json(), written, "{}: a fixed point", p.display());
            with.push(case_of(&p));
            continue;
        }
        let again = Scene::parse(&written, None).unwrap();
        assert_eq!(again.old_json(), written, "{}: a fixed point", p.display());
        assert!(
            s.tendons.as_ref().is_none_or(|t| t
                .cables
                .iter()
                .all(|c| !c.closed && c.nodes.iter().all(|x| !x.teeth))),
            "{}",
            p.display()
        );
        assert!(!belted(&again), "{}: written with a belt", p.display());
        assert_eq!(
            j(&written).get("involve_scene"),
            Some(&Json::Int(version_before_belts(&s))),
            "{}: the version 1.17.0 wrote",
            p.display()
        );
        if p.starts_with(root.join("tests/golden")) {
            assert_eq!(own_text(&s), text, "{}: read and written", p.display());
            own += 1;
        }
        all.update(
            p.strip_prefix(&root)
                .unwrap_or(&p)
                .to_string_lossy()
                .as_bytes(),
        );
        all.update(written.as_bytes());
        n += 1;
    }
    println!(
        "{n} scenes without a belt written as 1.17.0 wrote them, {own} of them to their own \
         bytes; the written forms' digest {}",
        all.hex()
    );
    with.sort();
    let mut want = belt_cases();
    want.extend(belted_examples());
    // (rung AM.2) an exhibit's case with a later family's fields (#33's gear, its force laws
    // written as their version) is skipped above; the forces' walk takes it
    want.retain(|n| !exhibit_skipped(n, |s, p| forced_skipped(s, p) || jointed_skipped(s, p)));
    want.sort();
    assert_eq!(with, want, "the scenes with a belt");
    assert!(
        own >= 58 && n > own,
        "{n} scenes, {own} in the written form"
    );
}

/// The version 1.18.0 wrote a scene as: the belt's with a belt, else
/// [`version_before_belts`] (rung AC.2: the chain
/// `belts_leave_every_scene_before_them_byte_identical` ends in, with the
/// belt's at its head).
fn version_before_joints(s: &Scene) -> i64 {
    if belted(s) {
        involve_scene::BELT_SCENE_VERSION
    } else {
        version_before_belts(s)
    }
}

/// The ladder folders whose `scene.json` has a joint of more than one
/// coordinate (rung AC.2's kinds and fields), read from the folders, not
/// typed: the ones that read.  A scene with a force law besides is the
/// force law's walk's (rung AM.12: `contact_handover_hinged`, a free body
/// beside a magnet and a bumper, the first case with both), as the joints'
/// walk leaves it at [`forced_skipped`].
fn joint_cases() -> Vec<String> {
    let root = involve_testkit::repo_root().join(CASES_DIR);
    let mut out: Vec<String> = std::fs::read_dir(&root)
        .unwrap()
        .flatten()
        .filter(|e| {
            Scene::load(e.path().join("scene.json"))
                .ok()
                .is_some_and(|s| jointed(&s) && !forced(&s))
        })
        .filter_map(|e| e.file_name().to_str().map(str::to_string))
        .collect();
    out.sort();
    out
}

/// The `docs/examples` folders whose `scene.json` has a joint of more than
/// one coordinate (rung AC.10: `21-gimbal`, the camera on a two-axis
/// gimbal), read from the folders as [`joint_cases`] reads the ladder's; at
/// least one, so the walk below is held to read them.
fn jointed_examples() -> Vec<String> {
    let root = involve_testkit::repo_root().join("docs/examples");
    let mut out: Vec<String> = std::fs::read_dir(&root)
        .unwrap()
        .flatten()
        .filter(|e| {
            Scene::load(e.path().join("scene.json"))
                .ok()
                .is_some_and(|s| jointed(&s))
        })
        .filter_map(|e| e.file_name().to_str().map(str::to_string))
        .collect();
    out.sort();
    assert!(
        !out.is_empty(),
        "a docs example with a joint of more than one coordinate"
    );
    out
}

/// Rung AC.2 raised the version with its kinds and fields, as rungs E.3 to
/// AB.2 did: a scene with a ball, a cylindrical joint, a universal, a body's
/// `point`, `axis_a` or `axis_b`, a drive's `on`, or a free body beside
/// `tendons` (rung AC.1's two cases and Q.7's `free_drop` and
/// `conical_pendulum`, which state 3; the pendulum read whole since rung AC.4
/// reads its ball's `tendons.joints[].damping`) is written as
/// `BALL_SCENE_VERSION`, the one after `BELT_SCENE_VERSION`, whatever
/// version it states, and reads back as itself, its bodies and drives as
/// written key for key and typed as written; the particle solver's free body,
/// in a scene without `tendons`, is written as it was.  (The newest version
/// read is the force law's since rung AD.2.)
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "the joint's cases read down, kind by kind (rung AD.2's newest version took it one \
              line past the lint's 100)"
)]
fn a_joint_of_more_than_one_coordinate_raises_the_version_written() {
    use involve_scene::{BALL_SCENE_VERSION, BELT_SCENE_VERSION, Kind, READ_VERSIONS};
    assert_eq!(BALL_SCENE_VERSION, BELT_SCENE_VERSION + 1);
    let newest = involve_scene::STRICT_SCENE_VERSION;
    assert_eq!(READ_VERSIONS.iter().max(), Some(&newest));
    let written = |doc: &Json, name: &str| {
        let s = read_valid(doc).unwrap_or_else(|e| panic!("{name}: {e}"));
        let w = s.old_json();
        let again = Scene::parse(&w, None).unwrap();
        assert_eq!(again.old_json(), w, "{name}: a fixed point");
        assert_eq!(again.bodies, s.bodies, "{name}");
        assert_eq!(again.drives, s.drives, "{name}");
        match j(&w).get("involve_scene") {
            Some(Json::Int(v)) => *v,
            x => panic!("{x:?}"),
        }
    };
    // (rung AI.2) the exhibits' cases left out, as every version walk leaves them
    let cases = own_fields(joint_cases());
    let want = [
        "conical_pendulum",
        "dropped_part",
        "free_drop",
        "gimbal",
        "spun_shaft",
    ];
    assert_eq!(
        cases, want,
        "rung AC.1's two cases, Q.7's free_drop and conical_pendulum, rung AC.10's spun_shaft"
    );
    // the conical pendulum whole, its ball's `tendons.joints[].damping` read since rung AC.4
    let pendulum = || old_ladder_doc("conical_pendulum");
    let list = |d: &Json, k: &str| d.get(k).cloned();
    for name in cases.iter().map(String::as_str) {
        let d = old_ladder_doc(name);
        for v in READ_VERSIONS {
            let mut e = d.clone();
            *at(&mut e, &["involve_scene"]) = Json::Int(v);
            assert_eq!(written(&e, name), BALL_SCENE_VERSION, "{name}, stated {v}");
        }
        let s = read_valid(&d).unwrap();
        let w = j(&s.old_json());
        // the new fields as written (the bodies' and drives' other fields are the dataclasses',
        // filled with their defaults)
        for (k, keys) in [
            ("bodies", ["kind", "point", "axis_a", "axis_b"].as_slice()),
            ("drives", ["on"].as_slice()),
        ] {
            let pick = |x: &Json| -> Vec<Option<Json>> {
                match x {
                    Json::Array(a) => a
                        .iter()
                        .flat_map(|i| keys.iter().map(|k| i.get(k).cloned()))
                        .collect(),
                    _ => Vec::new(),
                }
            };
            // (a list left out is written empty)
            assert_eq!(
                list(&w, k).as_ref().map_or_else(Vec::new, pick),
                list(&d, k).as_ref().map_or_else(Vec::new, pick),
                "{name}: its {k}' {keys:?} as written"
            );
        }
    }
    // typed as written: the gimbal's universal and its two drives, the pendulum's ball
    let s = read_valid(&old_ladder_doc("gimbal")).unwrap();
    let cross = s.body("Platform").unwrap();
    assert_eq!(
        (cross.kind, cross.point, cross.axis_a, cross.axis_b),
        (
            Kind::Universal,
            Some([0.0; 3]),
            Some([0.0, 0.0, 1.0]),
            Some([1.0, 0.0, 0.0])
        )
    );
    let on: Vec<Option<&str>> = s.drives.iter().map(|d| d.on.as_deref()).collect();
    assert_eq!(on, [Some("a"), Some("b")]);
    let s = read_valid(&pendulum()).unwrap();
    let bob = s.body("Bob").unwrap();
    assert_eq!(
        (bob.kind, bob.point, bob.axis),
        (Kind::Ball, Some([0.0; 3]), None)
    );
    // its ball's damping on its turn, typed as written (rung AC.4)
    let joints = &s.tendons.as_ref().unwrap().joints;
    assert_eq!(
        joints
            .iter()
            .map(|j| (j.body.as_str(), j.damping))
            .collect::<Vec<_>>(),
        [("Bob", Some(0.01))]
    );
    // the particle solver's free body, with no tendons section: the version of before, none of
    // the new fields written
    let mut particle = old_ladder_doc("free_drop");
    if let Json::Object(kv) = &mut particle {
        kv.retain(|(k, _)| k != "tendons");
    }
    *at(&mut particle, &["solver", "mode"]) = j("\"dynamic\"");
    let s = read_valid(&particle).unwrap();
    assert!(!jointed(&s));
    let w = s.old_json();
    assert_eq!(
        j(&w).get("involve_scene"),
        Some(&Json::Int(involve_scene::SCENE_VERSION))
    );
    for k in ["\"point\"", "\"axis_a\"", "\"axis_b\"", "\"on\""] {
        assert!(!w.contains(k), "{k}: {w}");
    }
}

/// Rung AC.2's kinds and fields leave every scene before them as it was
/// (ground rule 2): every smoke, golden, ladder and docs scene, and in the
/// full tier every scene of the reference set, that has no joint of more
/// than one coordinate is written as a fixed point with none of its fields,
/// and as the version 1.18.0 wrote it ([`version_before_joints`]); each one
/// whose file is Involve's written form (the golden runs, the smoke subset)
/// is written back to its own bytes.  The scenes with one are the ladder's
/// three that read ([`joint_cases`]) and the docs' (rung AC.10's
/// `21-gimbal`, [`jointed_examples`]), written as their version and read
/// back from it as a fixed point.  The digest of every written form without
/// one is printed (AC.2's report); every earlier walk's, which now skips
/// the three ([`jointed_skipped`]), is the same as at rung AC.2's parent,
/// where the reader refused them and the walks skipped them at their parse.
#[test]
fn joints_leave_every_scene_before_them_byte_identical() {
    let root = involve_testkit::repo_root();
    let mut dirs = vec![
        root.join("tests/golden"),
        root.join(CASES_DIR),
        root.join("docs/examples"),
    ];
    if let Some(r) = involve_testkit::reference("every reference scene written as before") {
        dirs.push(r);
    }
    let (mut n, mut own) = (0, 0);
    let mut with = Vec::new();
    let mut all = involve_testkit::Sha256::default();
    for p in dirs.iter().flat_map(|d| scenes_under(d)) {
        let text = std::fs::read_to_string(&p).unwrap();
        let Ok(doc) = json::loads(&text) else {
            continue;
        };
        if !matches!(doc.get("bodies"), Some(Json::Array(_))) {
            continue;
        }
        let Ok(s) = Scene::parse(&text, Some(p.clone())) else {
            continue;
        };
        // rung AD.2: a scene with a force law is written as its version, held by its own walk (the
        // reader refused each until then, and this walk skipped it at its parse)
        if forced_skipped(&s, &p) {
            continue;
        }
        let written = s.old_json();
        if jointed(&s) {
            assert_eq!(
                j(&written).get("involve_scene"),
                Some(&Json::Int(involve_scene::BALL_SCENE_VERSION)),
                "{}",
                p.display()
            );
            let again = Scene::parse(&written, None).unwrap();
            assert_eq!(again.old_json(), written, "{}: a fixed point", p.display());
            with.push(case_of(&p));
            continue;
        }
        let again = Scene::parse(&written, None).unwrap();
        assert_eq!(again.old_json(), written, "{}: a fixed point", p.display());
        assert!(!jointed(&again), "{}: written with a joint", p.display());
        for k in ["\"axis_a\"", "\"axis_b\"", "\"on\""] {
            assert!(!written.contains(k), "{}: {k}", p.display());
        }
        assert_eq!(
            j(&written).get("involve_scene"),
            Some(&Json::Int(version_before_joints(&s))),
            "{}: the version 1.18.0 wrote",
            p.display()
        );
        if p.starts_with(root.join("tests/golden")) {
            assert_eq!(own_text(&s), text, "{}: read and written", p.display());
            own += 1;
        }
        all.update(
            p.strip_prefix(&root)
                .unwrap_or(&p)
                .to_string_lossy()
                .as_bytes(),
        );
        all.update(written.as_bytes());
        n += 1;
    }
    println!(
        "{n} scenes without a joint of more than one coordinate written as 1.18.0 wrote them, \
         {own} of them to their own bytes; the written forms' digest {}",
        all.hex()
    );
    with.sort();
    // rung AC.10: and the docs' (`21-gimbal`, a universal on a universal)
    let mut want = joint_cases();
    want.extend(jointed_examples());
    want.sort();
    assert_eq!(
        with, want,
        "the scenes with a joint of more than one coordinate"
    );
    assert!(
        own >= 58 && n > own,
        "{n} scenes, {own} in the written form"
    );
}

/// The version 1.19.0 wrote a scene as: the joint's with a joint of more
/// than one coordinate, else [`version_before_joints`] (rung AD.2: the
/// chain `joints_leave_every_scene_before_them_byte_identical` ends in,
/// with the joint's at its head).
fn version_before_forces(s: &Scene) -> i64 {
    if jointed(s) {
        involve_scene::BALL_SCENE_VERSION
    } else {
        version_before_joints(s)
    }
}

/// The ladder folders whose `scene.json` has a force law (rung AD.2's
/// field), read from the folders, not typed: the ones that read.
fn force_cases() -> Vec<String> {
    let root = involve_testkit::repo_root().join(CASES_DIR);
    let mut out: Vec<String> = std::fs::read_dir(&root)
        .unwrap()
        .flatten()
        .filter(|e| {
            Scene::load(e.path().join("scene.json"))
                .ok()
                .is_some_and(|s| forced(&s))
        })
        .filter_map(|e| e.file_name().to_str().map(str::to_string))
        .collect();
    out.sort();
    out
}

/// The `docs/examples` folders whose `scene.json` has a force law (rung
/// AD.8: `22-lid`, a lid held by a magnet and closing against a damper onto
/// a bumper), read from the folders as [`force_cases`] reads the ladder's;
/// at least one, so the walk below is held to read them.
fn forced_examples() -> Vec<String> {
    let root = involve_testkit::repo_root().join("docs/examples");
    let mut out: Vec<String> = std::fs::read_dir(&root)
        .unwrap()
        .flatten()
        .filter(|e| {
            Scene::load(e.path().join("scene.json"))
                .ok()
                .is_some_and(|s| forced(&s))
        })
        .filter_map(|e| e.file_name().to_str().map(str::to_string))
        .collect();
    out.sort();
    assert!(!out.is_empty(), "a docs example with a force law");
    out
}

/// Rung AD.2 raised the version with its field, as rungs E.3 to AC.2 did:
/// a scene with a force law (rung AD.1's three cases, which state 3) is
/// written as `FORCE_SCENE_VERSION`, the one after `BALL_SCENE_VERSION`,
/// whatever version it states, and reads back as itself, its force laws as
/// written key for key and typed as written; an empty `forces` raises it
/// too (1.19.0's reader refuses the key itself), and `forces: null` is no
/// force law, written as before.
#[test]
fn a_force_law_raises_the_version_written() {
    use involve_scene::tendons::{BumperLay, ForceLaw, MagnetLaw};
    use involve_scene::{BALL_SCENE_VERSION, FORCE_SCENE_VERSION, READ_VERSIONS};
    assert_eq!(FORCE_SCENE_VERSION, BALL_SCENE_VERSION + 1);
    assert_eq!(
        READ_VERSIONS.iter().max(),
        Some(&involve_scene::STRICT_SCENE_VERSION)
    );
    let written = |doc: &Json, name: &str| {
        let s = read_valid(doc).unwrap_or_else(|e| panic!("{name}: {e}"));
        let w = s.old_json();
        let again = Scene::parse(&w, None).unwrap();
        assert_eq!(again.old_json(), w, "{name}: a fixed point");
        assert_eq!(again.tendons, s.tendons, "{name}");
        match j(&w).get("involve_scene") {
            Some(Json::Int(v)) => *v,
            x => panic!("{x:?}"),
        }
    };
    // (rung AM.2) the exhibits' cases left out (#33's gear gives force laws beside its law), as
    // every version walk leaves them
    let cases = own_fields(force_cases());
    assert_eq!(
        cases,
        ["bumper_settle", "damper_terminal", "magnet_latch"],
        "rung AD.1's three cases"
    );
    let forces = |d: &Json| d.get("tendons").and_then(|t| t.get("forces")).cloned();
    for name in cases.iter().map(String::as_str) {
        let d = old_ladder_doc(name);
        for v in READ_VERSIONS {
            let mut e = d.clone();
            *at(&mut e, &["involve_scene"]) = Json::Int(v);
            assert_eq!(written(&e, name), FORCE_SCENE_VERSION, "{name}, stated {v}");
        }
        let s = read_valid(&d).unwrap();
        assert_eq!(
            forces(&j(&s.old_json())),
            forces(&d),
            "{name}: its force laws as written"
        );
    }
    // typed as written: the three laws
    let law = |name: &str| {
        let s = read_valid(&old_ladder_doc(name)).unwrap();
        let t = s.tendons.unwrap();
        assert_eq!(t.forces.len(), 1, "{name}");
        t.forces.into_iter().next().unwrap()
    };
    let m = law("magnet_latch");
    assert_eq!(
        (
            m.name.as_str(),
            m.body_a.as_str(),
            m.body_b.as_deref(),
            m.point_b
        ),
        ("catch", "Door", Some("Frame"), [-0.001, 0.0, 0.0])
    );
    assert_eq!(
        m.law,
        ForceLaw::Magnet(MagnetLaw::Closed {
            f0: 12.5,
            g0: 0.004
        })
    );
    assert_eq!(
        law("damper_terminal").law,
        ForceLaw::Damper { damping: 0.5 }
    );
    assert_eq!(
        law("bumper_settle").law,
        ForceLaw::Bumper {
            stiffness: 1000.0,
            damping: 20.0,
            lay: BumperLay::RestLength(0.01)
        }
    );
    // an empty list raises it too, and null is no force law
    let mut empty = old_ladder_doc("damper_terminal");
    with_stay(&mut empty);
    *at(&mut empty, &["tendons", "forces"]) = j("[]");
    assert_eq!(written(&empty, "an empty forces"), FORCE_SCENE_VERSION);
    let mut null = old_ladder_doc("damper_terminal");
    with_stay(&mut null);
    *at(&mut null, &["tendons", "forces"]) = Json::Null;
    let s = read_valid(&null).unwrap();
    assert!(!forced(&s) && s.tendons.as_ref().unwrap().forces.is_empty());
    assert_eq!(
        j(&s.old_json()).get("involve_scene"),
        Some(&Json::Int(involve_scene::TENDON_SCENE_VERSION))
    );
}

/// Rung AD.2's field leaves every scene before it as it was (ground rule
/// 2): every smoke, golden, ladder and docs scene, and in the full tier
/// every scene of the reference set, that has no force law is written as a
/// fixed point with no `forces`, and as the version 1.19.0 wrote it
/// ([`version_before_forces`]); each one whose file is Involve's written
/// form (the golden runs, the smoke subset) is written back to its own
/// bytes.  The scenes with one are the ladder's three ([`force_cases`]),
/// written as their version and read back from it as a fixed point.  The
/// digest of every written form without one is printed (AD.2's report): the
/// same as `joints_leave_every_scene_before_them_byte_identical`'s at rung
/// AD.2's parent, where the reader refused the three and the walks skipped
/// them at their parse.
#[test]
fn forces_leave_every_scene_before_them_byte_identical() {
    let root = involve_testkit::repo_root();
    let mut dirs = vec![
        root.join("tests/golden"),
        root.join(CASES_DIR),
        root.join("docs/examples"),
    ];
    if let Some(r) = involve_testkit::reference("every reference scene written as before") {
        dirs.push(r);
    }
    let (mut n, mut own) = (0, 0);
    let mut with = Vec::new();
    let mut all = involve_testkit::Sha256::default();
    for p in dirs.iter().flat_map(|d| scenes_under(d)) {
        let text = std::fs::read_to_string(&p).unwrap();
        let Ok(doc) = json::loads(&text) else {
            continue;
        };
        if !matches!(doc.get("bodies"), Some(Json::Array(_))) {
            continue;
        }
        let Ok(s) = Scene::parse(&text, Some(p.clone())) else {
            continue;
        };
        // rung AH.9: a scene with a shape is the shapes' walk's (shapes.rs)
        if shaped_skipped(&s, &p) {
            continue;
        }
        let written = s.old_json();
        if forced(&s) {
            assert_eq!(
                j(&written).get("involve_scene"),
                Some(&Json::Int(involve_scene::FORCE_SCENE_VERSION)),
                "{}",
                p.display()
            );
            let again = Scene::parse(&written, None).unwrap();
            assert_eq!(again.old_json(), written, "{}: a fixed point", p.display());
            with.push(case_of(&p));
            continue;
        }
        let again = Scene::parse(&written, None).unwrap();
        assert_eq!(again.old_json(), written, "{}: a fixed point", p.display());
        assert!(!forced(&again), "{}: written with a force law", p.display());
        assert!(!written.contains("\"forces\""), "{}", p.display());
        assert_eq!(
            j(&written).get("involve_scene"),
            Some(&Json::Int(version_before_forces(&s))),
            "{}: the version 1.19.0 wrote",
            p.display()
        );
        if p.starts_with(root.join("tests/golden")) {
            assert_eq!(own_text(&s), text, "{}: read and written", p.display());
            own += 1;
        }
        all.update(
            p.strip_prefix(&root)
                .unwrap_or(&p)
                .to_string_lossy()
                .as_bytes(),
        );
        all.update(written.as_bytes());
        n += 1;
    }
    println!(
        "{n} scenes without a force law written as 1.19.0 wrote them, {own} of them to their own \
         bytes; the written forms' digest {}",
        all.hex()
    );
    with.sort();
    // rung AD.8: and the docs' (`22-lid`, a magnet, a damper and a bumper on a lid)
    let mut want = force_cases();
    want.extend(forced_examples());
    want.sort();
    assert_eq!(with, want, "the scenes with a force law");
    assert!(
        own >= 58 && n > own,
        "{n} scenes, {own} in the written form"
    );
}
