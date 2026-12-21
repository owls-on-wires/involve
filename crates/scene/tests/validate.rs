//! The input rules (rung V.3, `involve_scene::validate`): every scene the
//! reference set and the smoke subset hold passes them, and each rule
//! refuses its case with a message naming the field.  The table of
//! refusals here is the one 1.0.0's V.3 record quotes.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

mod common;
use common::OldWriter;
use std::path::{Path, PathBuf};

use involve_scene::Scene;
use involve_scene::json::{self, DumpOptions, Json};

/// Every `*.json` under `dir` that the reader takes as a scene.
fn scenes_under(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = rd.flatten().map(|e| e.path()).collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            scenes_under(&p, out);
        } else if p.extension().is_some_and(|e| e == "json") {
            out.push(p);
        }
    }
}

/// Validates every file under `dir` the reader takes as a scene with
/// bodies; returns how many.
fn all_valid(dir: &Path) -> usize {
    let mut files = Vec::new();
    scenes_under(dir, &mut files);
    let mut n = 0;
    let mut bad = Vec::new();
    for f in files {
        let Ok(text) = std::fs::read_to_string(&f) else {
            continue;
        };
        // only documents that are scenes: an object with a bodies list
        let Ok(doc) = json::loads(&text) else {
            continue;
        };
        if !matches!(doc.get("bodies"), Some(Json::Array(_))) {
            continue;
        }
        let Ok(s) = Scene::parse(&text, Some(f.clone())) else {
            continue;
        };
        n += 1;
        if let Err(e) = s.validate() {
            bad.push(format!("{}: {e}", f.display()));
        }
    }
    assert!(bad.is_empty(), "{} refused:\n{}", bad.len(), bad.join("\n"));
    n
}

#[test]
fn the_smoke_scenes_pass_the_rules() {
    let n = all_valid(&involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")));
    assert!(n >= 6, "{n} scenes");
}

#[test]
fn every_reference_scene_passes_the_rules() {
    let Some(dir) = involve_testkit::reference("every_reference_scene_passes_the_rules") else {
        return;
    };
    let n = all_valid(&dir);
    // the oracle's 303 scene files and every run's scene.json
    assert!(n > 900, "{n} scenes");
}

// -- the refusals -------------------------------------------------------------

/// T1's stop scene from the smoke subset: guides, a stop, a tendon, a
/// driven body; every refusal below breaks one field of it.
fn base() -> String {
    std::fs::read_to_string(
        involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1/stop/scene.json"),
    )
    .unwrap()
}

/// The value at `path` (object keys, array indices as numbers).
fn at<'a>(v: &'a mut Json, path: &[&str]) -> &'a mut Json {
    let mut v = v;
    for k in path {
        v = match v {
            Json::Object(kv) => {
                if !kv.iter().any(|(x, _)| x == k) {
                    kv.push(((*k).to_string(), Json::Null));
                }
                &mut kv.iter_mut().find(|(x, _)| x == k).unwrap().1
            }
            Json::Array(a) => &mut a[k.parse::<usize>().unwrap()],
            _ => panic!("{path:?}: {k} is not inside an object or array"),
        };
    }
    v
}

/// The scene with `path` set to the JSON text `value`, as text (so the
/// non-JSON words NaN and Infinity reach the reader as a file holds them).
fn with(path: &[&str], value: &str) -> String {
    let mut d = json::loads(&base()).unwrap();
    *at(&mut d, path) = Json::Str("\u{1}MARK\u{1}".into());
    json::dumps(&d, &DumpOptions::compact()).replace("\"\\u0001MARK\\u0001\"", value)
}

/// The scene text read and validated: the error's text, which must name
/// `field` and say `says`.
fn refused_text(text: &str, field: &str, says: &str) -> String {
    let dir = involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1/stop/scene.json");
    let e = match Scene::parse(text, Some(dir)) {
        Err(e) => e,
        Ok(s) => s.validate().expect_err("the scene was not refused"),
    };
    let msg = e.to_string();
    assert_eq!(e.field, field, "{msg}");
    assert!(msg.contains(says), "{msg:?} does not say {says:?}");
    msg
}

fn refused(path: &[&str], value: &str, field: &str, says: &str) -> String {
    refused_text(&with(path, value), field, says)
}

#[test]
fn the_base_scene_passes() {
    let s = Scene::parse(&base(), None).unwrap();
    s.validate().unwrap();
}

/// The table: (what is broken, the JSON text, the field named, the words
/// the message must hold).  Each row a refusal 1.0.0's record quotes (V.3),
/// its path in version 19's layout since rung AN.6 rewrote the base as
/// version 19 (`cords[0]` where the record says `tendons.cables[0]`,
/// `solver.step` for `tendons.settings.step`, `joints` at the top level).
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "the table of refusals, one row a case, read down"
)]
fn each_value_refused_by_name() {
    let finite = "a finite number";
    let rows: &[(&[&str], &str, &str, &str)] = &[
        // non-finite numbers, as Python's json writes them and past a double
        (&["bodies", "1", "mass"], "NaN", "bodies[1](B).mass", finite),
        (
            &["bodies", "1", "mass"],
            "Infinity",
            "bodies[1](B).mass",
            finite,
        ),
        (
            &["bodies", "1", "mass"],
            "-Infinity",
            "bodies[1](B).mass",
            finite,
        ),
        (
            &["bodies", "1", "mass"],
            "1e999",
            "bodies[1](B).mass",
            finite,
        ),
        (
            &["bodies", "1", "position", "2"],
            "NaN",
            "bodies[1](B).position[2]",
            finite,
        ),
        (
            &["scenario", "duration"],
            "Infinity",
            "scenario.duration",
            finite,
        ),
        (
            &["cords", "0", "EA"],
            "NaN",
            "cords[0](tether).EA",
            // the reader's own rule (tendon.validate's `not EA > 0`) meets it first
            "expected EA > 0; found NaN",
        ),
        // negative and zero
        (
            &["bodies", "1", "mass"],
            "0",
            "bodies[1](B).mass",
            "a mass >= 1e-6 and <= 10000 kg",
        ),
        (
            &["bodies", "1", "mass"],
            "-1.0",
            "bodies[1](B).mass",
            "a mass >= 1e-6",
        ),
        (
            &["bodies", "1", "inertia"],
            "[[-1e-6, 0, 0], [0, 1e-6, 0], [0, 0, 1e-6]]",
            "bodies[1](B).inertia[0][0]",
            "an inertia's diagonal >= 1e-15",
        ),
        (
            &["bodies", "1", "inertia"],
            "[[0, 0, 0], [0, 0, 0], [0, 0, 0]]",
            "bodies[1](B).inertia[0][0]",
            "an inertia's diagonal",
        ),
        (
            &["cords", "0", "diameter"],
            "1e-9",
            "cords[0](tether).diameter",
            "a diameter >= 1e-6",
        ),
        (
            &["scenario", "duration"],
            "0",
            "scenario.duration",
            "a duration > 0 and <= 3600 s",
        ),
        (
            &["scenario", "duration"],
            "-0.5",
            "scenario.duration",
            "a duration > 0",
        ),
        (
            &["scenario", "output_rate"],
            "0",
            "scenario.output_rate",
            "an output rate > 0",
        ),
        (
            &["scenario", "output_rate"],
            "-100",
            "scenario.output_rate",
            "an output rate > 0",
        ),
        (
            &["solver", "step"],
            "0.0",
            "solver.step",
            "a step >= 1e-7 and <= 1 s",
        ),
        (
            &["solver", "step"],
            "-0.001",
            "solver.step",
            "a step >= 1e-7",
        ),
        (
            &["cords", "0", "damping"],
            "-0.01",
            "cords[0](tether).damping",
            "a cord's damping >= 0",
        ),
        (
            &["cords", "0", "slack"],
            "-0.01",
            "cords[0](tether).slack",
            "a slack >= 0",
        ),
        (
            &["joints"],
            "[{\"body\": \"B\", \"mu\": -0.1}]",
            "joints[0](B).mu",
            "a friction coefficient >= 0",
        ),
        (
            &["mesh_deflection"],
            "1e-12",
            "mesh_deflection",
            "a mesh deflection >= 1e-9",
        ),
        // absurd magnitudes
        (
            &["bodies", "1", "mass"],
            "1e30",
            "bodies[1](B).mass",
            "<= 10000 kg",
        ),
        (
            &["solver", "step"],
            "1e-30",
            "solver.step",
            "a step >= 1e-7",
        ),
        (
            &["bodies", "1", "position", "0"],
            "1e308",
            "bodies[1](B).position[0]",
            "a coordinate >= -1000 and <= 1000 m",
        ),
        (
            &["scenario", "duration"],
            "1e300",
            "scenario.duration",
            "<= 3600 s",
        ),
        (
            &["scenario", "output_rate"],
            "1e308",
            "scenario.output_rate",
            "<= 1e6 frames/s",
        ),
        (
            &["cords", "0", "EA"],
            "1e300",
            "cords[0](tether).EA",
            "an axial stiffness EA >= 1e-3 and <= 1e9 N",
        ),
        (
            &["scenario", "gravity", "2"],
            "-1e6",
            "scenario.gravity[2]",
            "gravity >= -1000",
        ),
        (
            &["bodies", "1", "quaternion"],
            "[0, 0, 0, 0]",
            "bodies[1](B).quaternion",
            "a quaternion's length >= 0.5 and <= 2",
        ),
        (
            &["bodies", "1", "axis"],
            "[0, 0, 0]",
            "bodies[1](B).axis",
            "a direction's length >= 1e-6",
        ),
        (
            &["bodies", "1", "axis"],
            "[1e-300, 0, 0]",
            "bodies[1](B).axis",
            "a direction's length >= 1e-6",
        ),
    ];
    let mut n = 0;
    for (path, value, field, says) in rows {
        let msg = refused(path, value, field, says);
        n += 1;
        println!("{path:?} = {value}: {msg}");
    }
    assert_eq!(n, rows.len());
}

#[test]
fn the_structure_refused_by_name() {
    // an empty bodies list (no stop, cord or guide left to name one)
    let mut d = json::loads(&base()).unwrap();
    *at(&mut d, &["bodies"]) = Json::Array(Vec::new());
    // rung AN.6: the base is version 19 now, its elements at the top level and no
    // `solver.mode` (version 19 has one mode, and refuses the field by name).  The old layout's
    // `tendons`, drives and stops went and the mode was set to the particle solver's, which ran
    // bodies alone; version 19 refuses a scene of bodies alone as it reads (nothing to run), so
    // the base's load stays, the one element the reader leaves to the rules to check the body it
    // names, which they check after the bodies' count, and the cords, drives and stops go
    for k in ["cords", "drives", "stops"] {
        if let Json::Object(kv) = &mut d {
            kv.retain(|(x, _)| x != k);
        }
    }
    let text = json::dumps(&d, &DumpOptions::compact());
    refused_text(&text, "bodies", "at least one body");

    // duplicate body names
    let b0 = {
        let d = json::loads(&base()).unwrap();
        d.get("bodies").unwrap().clone()
    };
    let Json::Array(mut bodies) = b0 else {
        panic!()
    };
    let mut copy = bodies[1].clone();
    *at(&mut copy, &["guides"]) = Json::Array(Vec::new());
    bodies.push(copy);
    let mut d = json::loads(&base()).unwrap();
    *at(&mut d, &["bodies"]) = Json::Array(bodies);
    let text = json::dumps(&d, &DumpOptions::compact());
    refused_text(&text, "bodies[3](B).name", "a name no other body has");

    // a tendon cable with no segments: one node (the reader's rule, kept)
    refused(
        &["cords", "0", "nodes"],
        "[{\"type\": \"end\", \"body\": \"A\", \"point\": [0, 0, 0]}]",
        "cords[0](tether).nodes",
        "a route of at least two nodes",
    );

    // two tendon cables of one name
    let mut d = json::loads(&base()).unwrap();
    let c = at(&mut d, &["cords", "0"]).clone();
    if let Json::Array(a) = at(&mut d, &["cords"]) {
        a.push(c);
    }
    let text = json::dumps(&d, &DumpOptions::compact());
    refused_text(&text, "cords[1](tether).name", "a name no other cord has");

    // a joint whose parent is missing, itself, or round a cycle
    refused(
        &["joints"],
        "[{\"body\": \"B\", \"parent\": \"Z\"}]",
        "joints[0](B).parent",
        "the name of a body of the scene",
    );
    refused(
        &["joints"],
        "[{\"body\": \"B\", \"parent\": \"B\"}]",
        "joints[0](B).parent",
        "B -> B",
    );
    refused(
        &["joints"],
        "[{\"body\": \"B\", \"parent\": \"A\"}, {\"body\": \"A\", \"parent\": \"B\"}]",
        "joints[0](B).parent",
        "B -> A -> B",
    );
    // two joints for one body
    refused(
        &["joints"],
        "[{\"body\": \"B\"}, {\"body\": \"B\", \"mu\": 0.1}]",
        "joints[1](B).body",
        "one joint entry for each body",
    );

    // a stop naming a body or a guide the scene does not have (the reader's
    // rule, kept)
    refused(
        &["stops", "0", "body_a"],
        "\"Z\"",
        "stops[0].body_a",
        "the name of a body of the scene",
    );
    refused(
        &["stops", "0", "face_a"],
        "\"nowhere\"",
        "stops[0].face_a",
        "the name of a face guide",
    );
    // a node, a load, a drive naming a body that is not there
    refused(
        &["cords", "0", "nodes", "0", "body"],
        "\"Z\"",
        "cords[0](tether).nodes[0](Z).body",
        "the name of a body of the scene",
    );
    refused(
        &["loads"],
        "[{\"body\": \"Z\", \"force\": [[0, 0, 0, -1]]}]",
        "loads[0](Z).body",
        "the name of a body of the scene",
    );
    refused(
        &["drives"],
        "[{\"body\": \"Z\", \"type\": \"velocity\", \"velocity\": 1.0, \"stall_fraction\": 0.05}]",
        "drives[0](Z).body",
        "the name of a body of the scene",
    );
}

#[test]
fn a_negative_pretension_is_refused() {
    let mut d = json::loads(&base()).unwrap();
    *at(&mut d, &["cords", "0", "slack"]) = Json::Int(0);
    *at(&mut d, &["cords", "0", "pretension"]) = Json::Float(-2.0);
    let text = json::dumps(&d, &DumpOptions::compact());
    refused_text(&text, "cords[0](tether).pretension", "a tension >= 0");
}

#[test]
fn a_guide_number_past_its_bound_is_refused() {
    // A's guide (bodies[0]), its point's first component 5 km out
    refused(
        &["bodies", "0", "guides", "0", "point", "0"],
        "5e3",
        "bodies[0](A).guides[0](land).point[0]",
        "a guide's number >= -1000 and <= 1000",
    );
}

/// A body's `parent` (rung M.4b, serial joints): another body of the scene, not itself, its
/// chain ending at the world within CHAIN; refused by name otherwise.  Written only when given,
/// so a scene without it writes the bytes it always did.
#[test]
fn a_bodys_parent_is_another_body_and_its_chain_ends() {
    // B (a slide) carried by A (fixed): read, valid, the parent kept and written
    let text = with(&["bodies", "1", "parent"], "\"A\"");
    let s = Scene::parse(&text, None).unwrap();
    s.validate().unwrap();
    assert_eq!(s.bodies[1].parent.as_deref(), Some("A"));
    assert_eq!(s.bodies[0].parent, None);
    let written = s.old_json();
    assert_eq!(written.matches("\"parent\": \"A\"").count(), 1, "{written}");
    let again = Scene::parse(&written, None).unwrap();
    assert_eq!(again.old_json(), written);
    // without it, or null: nothing written, the bytes of before
    let plain = Scene::parse(&base(), None).unwrap().old_json();
    assert!(!plain.contains("\"parent\": \"A\""));
    let nulled = Scene::parse(&with(&["bodies", "1", "parent"], "null"), None).unwrap();
    assert_eq!(nulled.bodies[1].parent, None);
    assert_eq!(nulled.old_json(), plain);
    // the joint parent of a `joints` entry (the old form's `tendons.joints`) is another field
    assert_eq!(
        plain.matches("\"parent\"").count(),
        base().matches("\"parent\"").count()
    );

    refused(
        &["bodies", "1", "parent"],
        "\"Z\"",
        "bodies[1](B).parent",
        "the name of a body of the scene",
    );
    refused(
        &["bodies", "1", "parent"],
        "\"B\"",
        "bodies[1](B).parent",
        "the name of another body",
    );
    refused(
        &["bodies", "1", "parent"],
        "7",
        "bodies[1](B).parent",
        "a string",
    );
    // A -> B -> A
    let mut d = json::loads(&with(&["bodies", "1", "parent"], "\"A\"")).unwrap();
    *at(&mut d, &["bodies", "0", "parent"]) = Json::Str("B".into());
    refused_text(
        &json::dumps(&d, &DumpOptions::compact()),
        "bodies[0](A).parent",
        "A -> B -> A",
    );
    // a chain of CHAIN.hi parents is read; one more is refused by CHAIN, naming the deepest body
    let most = involve_scene::validate::CHAIN.hi;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "CHAIN's bound, 16, a whole number"
    )]
    let most = most as usize;
    let chain = |links: usize| {
        let mut d = json::loads(&base()).unwrap();
        let Json::Array(bodies) = at(&mut d, &["bodies"]) else {
            unreachable!()
        };
        for k in 0..links {
            bodies.push(Json::Object(vec![
                ("name".into(), Json::Str(format!("L{k}"))),
                (
                    "parent".into(),
                    Json::Str(if k == 0 {
                        "A".into()
                    } else {
                        format!("L{}", k - 1)
                    }),
                ),
            ]));
        }
        json::dumps(&d, &DumpOptions::compact())
    };
    let s = Scene::parse(&chain(most), None).unwrap();
    s.validate().unwrap();
    let last = format!("L{most}");
    refused_text(
        &chain(most + 1),
        &format!("bodies[{}]({last}).parent", 3 + most),
        "expected a chain's depth (the parents above a body) >= 0 and <= 16",
    );
}

/// A slide's `mu` with no `parent` (rung M.6, walk 4's finding 1): the joint slides on the
/// world, its `mu` acting against it, with a `drag` or without.  Fix round 3 refused the
/// stranger's block on a 30 deg incline with no parent, but took the same joint with a drag
/// of 1e-9 and applied its mu in full; the refusal is gone, and every form of the joint is
/// taken (the tendon crate's calibrations read the same run with the parent and without).
#[test]
fn a_slides_mu_without_its_parent_is_taken() {
    let fixture =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/walk4_slide_mu.json");
    let text = std::fs::read_to_string(&fixture).unwrap();
    Scene::parse(&text, Some(fixture.clone()))
        .unwrap()
        .validate()
        .unwrap();
    Scene::load_valid(&fixture).unwrap();

    let edited = |path: &[&str], value: Json| {
        let mut d = json::loads(&text).unwrap();
        *at(&mut d, path) = value;
        let t = json::dumps(&d, &DumpOptions::compact());
        Scene::parse(&t, None).unwrap().validate()
    };
    let joint = ["joints", "0"];
    let key = |k: &'static str| [joint[0], joint[1], k];
    // the parent named, a drag beside the mu, no friction asked for: each taken as before
    edited(&key("parent"), Json::Str("Anchor".into())).unwrap();
    edited(&key("drag"), Json::Float(1e-9)).unwrap();
    edited(&key("mu"), Json::Float(0.0)).unwrap();
    edited(&key("friction"), Json::Bool(false)).unwrap();
    // a hinge's mu is its thrust bearing's and needs no parent
    let mut d = json::loads(&text).unwrap();
    *at(&mut d, &["bodies", "1", "kind"]) = Json::Str("hinge".into());
    *at(&mut d, &["joints", "0", "radius"]) = Json::Float(0.005);
    let t = json::dumps(&d, &DumpOptions::compact());
    Scene::parse(&t, None).unwrap().validate().unwrap();
}

// -- the runner and the bears_on (rung K.2, 1.10.0) ----------------------------------------------

/// A sleeve to break (rung K.2): twisted from an end on the fixed `Core`
/// over a runner on Core's cylinder guide `core` to an end on the `Tip`,
/// the first twist bearing on the strings' via and the runner on their
/// wrap, both on Core.  Core also has a `bore` and a `face` guide, and the
/// Tip a cylinder guide of its own, for the refusals to name.
const SHEATH: &str = r#"{"involve_scene": 7, "mesh_deflection": 1e-6,
 "friction": [["fabric", "rough", 0.3]],
 "bodies": [
  {"name": "Core", "kind": "fixed", "material": "rough",
   "guides": [
    {"kind": "cylinder", "name": "core", "axis": [0, 0, 1], "radius": 0.01, "z0": 0, "z1": 0.3},
    {"kind": "bore", "name": "bore", "axis": [0, 0, 1], "radius": 0.02, "z0": 0, "z1": 0.01},
    {"kind": "face", "name": "seat", "normal": [0, 0, 1], "radius_out": 0.01}]},
  {"name": "Tip", "kind": "slide", "position": [0, 0, 0.3], "axis": [0, 0, 1], "mass": 0.01,
   "guides": [
    {"kind": "cylinder", "name": "tipcore", "axis": [0, 0, 1], "radius": 0.01, "z0": 0, "z1": 0.01}]}
 ],
 "solver": {"mode": "tendon"},
 "tendons": {"cables": [
  {"name": "sleeve", "EA": 500, "diameter": 0.0004, "material": "fabric",
   "nodes": [
    {"type": "end", "body": "Core", "point": [0.01, 0, 0],
     "twist": {"radius": 0.01, "axis": [0, 0, 1], "turns": 1,
               "bears_on": [{"cable": "strings", "node": 1}]}},
    {"type": "runner", "body": "Core", "guide": "core", "point": [0.01, 0, 0.15],
     "twist": {"turns": 1}, "bears_on": [{"cable": "strings", "node": 2}]},
    {"type": "end", "body": "Tip", "point": [0.01, 0, 0]}]},
  {"name": "strings", "EA": 2000, "diameter": 0.001,
   "nodes": [
    {"type": "end", "body": "Tip", "point": [0, 0, 0]},
    {"type": "via", "body": "Core", "point": [0, 0, 0.05]},
    {"type": "wrap", "body": "Core", "point": [0, 0, 0.2], "axis": [0, 1, 0], "radius": 0.005},
    {"type": "end", "body": "Tip", "point": [0, 0, 0.01]}]}]}}"#;

/// The sleeve's runner and its cord's nodes, by path.
const RUNNER: [&str; 5] = ["tendons", "cables", "0", "nodes", "1"];
const NODES: [&str; 4] = ["tendons", "cables", "0", "nodes"];

/// `path` and then `key`, as one path.
fn under<'a>(path: &[&'a str], key: &[&'a str]) -> Vec<&'a str> {
    path.iter().chain(key).copied().collect()
}

/// The sleeve edited by `edit`, as text.
fn sheath(edit: impl FnOnce(&mut Json)) -> String {
    let mut d = json::loads(SHEATH).unwrap();
    edit(&mut d);
    json::dumps(&d, &DumpOptions::compact())
}

/// `v` without its `key` (an object's).
fn without(v: &mut Json, key: &str) {
    if let Json::Object(kv) = v {
        kv.retain(|(k, _)| k != key);
    }
}

/// The JSON text `t`.
fn j(t: &str) -> Json {
    json::loads(t).unwrap()
}

/// Rung K.2: the sleeve reads, with its runner's track from its guide, its
/// twist's cylinder the guide's, and its two `bears_on`.
#[test]
fn the_sheath_passes_with_its_runner_read() {
    let s = Scene::parse(SHEATH, None).unwrap();
    s.validate().unwrap();
    let n = &s.tendons.as_ref().unwrap().cables[0].nodes[1];
    assert_eq!(n.type_name(), "runner");
    let r = n.runner.as_ref().unwrap();
    assert_eq!(r.guide, "core");
    assert_eq!(
        (
            r.track.axis,
            r.track.point,
            r.track.radius,
            r.track.z0,
            r.track.z1
        ),
        ([0.0, 0.0, 1.0], [0.0; 3], 0.01, 0.0, 0.3)
    );
    let w = n.twist.as_ref().unwrap();
    assert_eq!(
        (w.radius, w.axis, w.point),
        (0.01, [0.0, 0.0, 1.0], [0.0; 3])
    );
    let on = |c: &str, k: usize| involve_scene::tendons::BearsOn {
        cable: c.into(),
        node: k,
    };
    assert_eq!(r.bears_on, [on("strings", 2)]);
    let first = s.tendons.as_ref().unwrap().cables[0].nodes[0]
        .twist
        .as_ref();
    assert_eq!(first.unwrap().bears_on, [on("strings", 1)]);
}

/// Rung K.2's pass line: a runner whose guide is missing, not a `cylinder`
/// or on another body; a runner that is not an inner node between twisted
/// segments or between a twisted segment and an `end`; a `bears_on` naming
/// a node that is missing or not on the same body.  Each refused by name:
/// the field's path, and the words the message holds.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "the table of refusals, one row a case, read down"
)]
fn a_runner_and_a_bears_on_are_refused_by_name() {
    let runner = "tendons.cables[0](sleeve).nodes[1](Core)";
    let guide = format!("{runner}.guide");
    let set =
        |path: Vec<&'static str>, value: &'static str| sheath(move |d| *at(d, &path) = j(value));
    // the runner's guide: missing, named nowhere, not a cylinder, on another body
    let gone = sheath(|d| without(at(d, &RUNNER), "guide"));
    refused_text(&gone, &guide, "the name of a cylinder guide of body Core");
    let g = under(&RUNNER, &["guide"]);
    let msg = refused_text(
        &set(g.clone(), "\"nowhere\""),
        &guide,
        "which no guide is named",
    );
    assert!(
        msg.contains("Core's guides: \"core\" (cylinder), \"bore\" (bore), \"seat\" (face)"),
        "{msg}"
    );
    for (name, kind) in [("bore", "bore"), ("seat", "face")] {
        let text = sheath(|d| *at(d, &g) = Json::Str(name.into()));
        let msg = refused_text(
            &text,
            &guide,
            "a cylinder guide (a runner slides along a cylinder",
        );
        assert!(
            msg.contains(&format!("found \"{name}\", a {kind} guide")),
            "{msg}"
        );
    }
    refused_text(
        &set(g.clone(), "\"tipcore\""),
        &guide,
        "a guide of body Tip, another body",
    );
    refused_text(&set(g.clone(), "3"), &guide, "the name of a cylinder guide");
    // (one guide of the body has the name: a runner's track is one cylinder)
    let twice = sheath(|d| {
        let Json::Array(gs) = at(d, &["bodies", "0", "guides"]) else {
            panic!("guides")
        };
        let mut copy = gs[0].clone();
        *at(&mut copy, &["z0"]) = Json::Float(0.3);
        *at(&mut copy, &["z1"]) = Json::Float(0.4);
        gs.push(copy);
    });
    refused_text(&twice, &guide, "the name of one cylinder guide");

    // the runner's place: not an inner node (the route's first, its last)
    let first = sheath(|d| {
        let Json::Array(ns) = at(d, &NODES) else {
            panic!("nodes")
        };
        let r = ns.remove(1);
        ns[0] = r;
    });
    let msg = refused_text(
        &first,
        "tendons.cables[0](sleeve).nodes[0](Core).type",
        "'end' or 'drum' at a route's end",
    );
    assert!(msg.contains("\"runner\" at an end of the route"), "{msg}");
    let last = sheath(|d| {
        let Json::Array(ns) = at(d, &NODES) else {
            panic!("nodes")
        };
        let mut r = ns.remove(1);
        without(&mut r, "twist");
        ns[1] = r;
    });
    refused_text(
        &last,
        "tendons.cables[0](sleeve).nodes[1](Core).type",
        "'end' or 'drum' at a route's end",
    );
    let place = "a runner between two twisted segments, or between a twisted segment and an 'end'";
    // beside an untwisted segment to a via
    let via = sheath(|d| {
        let Json::Array(ns) = at(d, &NODES) else {
            panic!("nodes")
        };
        without(&mut ns[1], "twist");
        ns.insert(
            2,
            j(r#"{"type": "via", "body": "Core", "point": [0, 0.01, 0.25]}"#),
        );
    });
    let msg = refused_text(&via, &format!("{runner}.type"), place);
    assert!(
        msg.contains(
            "a runner between a twisted segment and an untwisted segment to its via neighbour"
        ),
        "{msg}"
    );
    // between two untwisted segments to ends: no twisted segment beside it
    let bare = sheath(|d| {
        without(at(d, &under(&NODES, &["0"])), "twist");
        without(at(d, &RUNNER), "twist");
    });
    let msg = refused_text(&bare, &format!("{runner}.type"), place);
    assert!(
        msg.contains("of a route of 3 nodes (end, runner, end)"),
        "{msg}"
    );
    // between two twisted segments, and between a twisted segment and an end, either side: read
    for edit in [
        |_: &mut Json| {},
        |d: &mut Json| without(at(d, &RUNNER), "twist"),
        |d: &mut Json| {
            without(at(d, &under(&NODES, &["0"])), "twist");
            *at(d, &under(&RUNNER, &["twist", "bears_on"])) =
                j(r#"[{"cable": "strings", "node": 1}]"#);
        },
    ] {
        let text = sheath(edit);
        Scene::parse(&text, None).unwrap().validate().unwrap();
    }
    // a twisted segment from the runner to a via (the twist's place, refused at the twist)
    let to_via = sheath(|d| {
        let Json::Array(ns) = at(d, &NODES) else {
            panic!("nodes")
        };
        ns.insert(
            2,
            j(r#"{"type": "via", "body": "Core", "point": [0, 0.01, 0.25]}"#),
        );
    });
    let msg = refused_text(
        &to_via,
        &format!("{runner}.twist"),
        "a twist on a segment whose two nodes are each an 'end' or a 'runner'",
    );
    assert!(msg.contains("a twist on node 1 to node 2, a via"), "{msg}");
    // a runner's twist does not give the cylinder: its guide's
    for (key, value) in [
        ("radius", "0.01"),
        ("axis", "[0, 0, 1]"),
        ("point", "[0, 0, 0]"),
    ] {
        let text = sheath(|d| *at(d, &under(&RUNNER, &["twist", key])) = j(value));
        refused_text(
            &text,
            &format!("{runner}.twist.{key}"),
            "a runner's twist without a radius, an axis or a point",
        );
    }
    // a runner's fields on another node
    refused_text(
        &set(
            vec!["tendons", "cables", "1", "nodes", "1", "guide"],
            "\"core\"",
        ),
        "tendons.cables[1](strings).nodes[1](Core).guide",
        "a `guide` on a runner only",
    );
    refused_text(
        &set(
            vec!["tendons", "cables", "0", "nodes", "0", "bears_on"],
            r#"[{"cable": "strings", "node": 1}]"#,
        ),
        "tendons.cables[0](sleeve).nodes[0](Core).bears_on",
        "a node's `bears_on` on a runner only (a twisted segment gives it in its `twist`)",
    );

    // a bears_on: a node that is missing (no such cord, past its route), not on the same body
    let item = format!("{runner}.bears_on[0]");
    let twist_item = "tendons.cables[0](sleeve).nodes[0](Core).twist.bears_on[0]";
    let on = |t: &'static str| set(under(&RUNNER, &["bears_on"]), t);
    let twist_on = |t: &'static str| {
        set(
            vec!["tendons", "cables", "0", "nodes", "0", "twist", "bears_on"],
            t,
        )
    };
    let msg = refused_text(
        &on(r#"[{"cable": "strands", "node": 1}]"#),
        &format!("{item}.cable"),
        "the name of another cord of the scene (strings)",
    );
    assert!(
        msg.contains("found \"strands\", which no cord is named"),
        "{msg}"
    );
    refused_text(
        &twist_on(r#"[{"cable": "strands", "node": 1}]"#),
        &format!("{twist_item}.cable"),
        "the name of another cord",
    );
    let msg = refused_text(
        &on(r#"[{"cable": "strings", "node": 4}]"#),
        &format!("{item}.node"),
        "a node of cord strings, by its index in the route: 0 to 3",
    );
    assert!(
        msg.contains("found 4, past the 4 nodes of cord strings"),
        "{msg}"
    );
    refused_text(
        &twist_on(r#"[{"cable": "strings", "node": 9}]"#),
        &format!("{twist_item}.node"),
        "a node of cord strings",
    );
    let msg = refused_text(
        &on(r#"[{"cable": "strings", "node": 0}]"#),
        &format!("{item}.node"),
        "a node on body Core, the body the pressure is on",
    );
    assert!(
        msg.contains("found node 0 of cord strings, on body Tip"),
        "{msg}"
    );
    refused_text(
        &twist_on(r#"[{"cable": "strings", "node": 3}]"#),
        &format!("{twist_item}.node"),
        "a node on body Core",
    );
    // and the rest of what it names: the cord's own route, a node without friction, one twice
    refused_text(
        &on(r#"[{"cable": "sleeve", "node": 1}]"#),
        &format!("{item}.cable"),
        "another cord's node",
    );
    let end_on_core = sheath(|d| {
        *at(d, &["tendons", "cables", "1", "nodes", "3", "body"]) = Json::Str("Core".into());
        *at(d, &under(&RUNNER, &["bears_on"])) = j(r#"[{"cable": "strings", "node": 3}]"#);
    });
    let msg = refused_text(
        &end_on_core,
        &format!("{item}.node"),
        "a via or a wrap (a node whose friction the pressure adds to)",
    );
    assert!(
        msg.contains("found node 3 of cord strings, an end"),
        "{msg}"
    );
    refused_text(
        &on(r#"[{"cable": "strings", "node": 2}, {"cable": "strings", "node": 2}]"#),
        "tendons.cables[0](sleeve).nodes[1](Core).bears_on[1]",
        "each node once in a bears_on",
    );
    // its items' shape: a negative index, a field missing, one it does not have, not a list
    refused_text(
        &on(r#"[{"cable": "strings", "node": -1}]"#),
        &format!("{item}.node"),
        "the node's index in the cord's route, from 0",
    );
    refused_text(&on(r#"[{"node": 1}]"#), &format!("{item}.cable"), "missing");
    refused_text(
        &on(r#"[{"cable": "strings"}]"#),
        &format!("{item}.node"),
        "the node's index in the cord's route, from 0",
    );
    refused_text(
        &on(r#"[{"cable": "strings", "node": 1, "mu": 0.3}]"#),
        &format!("{item}.mu"),
        "one of bears_on item's fields: cable, node",
    );
    refused_text(
        &on(r#"{"cable": "strings", "node": 1}"#),
        &format!("{runner}.bears_on"),
        "a list",
    );
    refused_text(&on("null"), &format!("{runner}.bears_on"), "left out");
}

// -- the coupling (rung U.2, 1.12.0) ------------------------------------------------------------

/// Bodies to couple (rung U.2): two hinges (`Pinion`, `Gear`), a third
/// (`Idler`), a slide (`Rack`), two slides (`Bar`, `Rod`), a carrier on
/// the world with a planet on it (`Carrier`, `Planet`: a planetary train's
/// parts), and the fixed `Frame` a cord hangs from.  One coupling, a spur
/// from the pinion to the gear by a ratio; every refusal below edits it or
/// adds one.
const GEARS: &str = r#"{"involve_scene": 8,
 "bodies": [
  {"name": "Frame", "kind": "fixed"},
  {"name": "Pinion", "kind": "hinge", "position": [0, 0, 0.1], "axis": [1, 0, 0], "mass": 0.01},
  {"name": "Gear", "kind": "hinge", "position": [0, 0.03, 0.1], "axis": [1, 0, 0], "mass": 0.03},
  {"name": "Idler", "kind": "hinge", "position": [0, 0.06, 0.1], "axis": [1, 0, 0], "mass": 0.01},
  {"name": "Rack", "kind": "slide", "position": [0, 0, 0.09], "axis": [0, 1, 0], "mass": 0.1},
  {"name": "Bar", "kind": "slide", "position": [0, 0.1, 0], "axis": [0, 0, 1], "mass": 0.1},
  {"name": "Rod", "kind": "slide", "position": [0, 0.2, 0], "axis": [0, 0, 1], "mass": 0.1},
  {"name": "Carrier", "kind": "hinge", "position": [0, 0.3, 0], "axis": [1, 0, 0], "mass": 0.05},
  {"name": "Planet", "kind": "hinge", "position": [0, 0.33, 0], "axis": [1, 0, 0], "mass": 0.01,
   "parent": "Carrier"}
 ],
 "solver": {"mode": "tendon"},
 "tendons": {
  "cables": [{"name": "cord", "EA": 2000, "diameter": 0.001,
              "nodes": [{"type": "end", "body": "Frame", "point": [0, 0, 0.3]},
                        {"type": "end", "body": "Frame", "point": [0, 0, 0.2]}]}],
  "couplings": [{"name": "spur", "body_a": "Pinion", "body_b": "Gear", "ratio": -0.5}]}}"#;

/// The first coupling's path, and the couplings' list.
const SPUR: [&str; 3] = ["tendons", "couplings", "0"];
const COUPLINGS: [&str; 2] = ["tendons", "couplings"];

/// [`GEARS`] edited by `edit`, as text.
fn gears(edit: impl FnOnce(&mut Json)) -> String {
    let mut d = json::loads(GEARS).unwrap();
    edit(&mut d);
    json::dumps(&d, &DumpOptions::compact())
}

/// [`GEARS`] with its couplings the JSON list `list`, as text.
fn coupled(list: &str) -> String {
    gears(|d| *at(d, &COUPLINGS) = j(list))
}

/// [`GEARS`] with the spur's `key` set to the JSON text `value` (as text,
/// so `1e999` reaches the reader as a file holds it).
fn spur_with(key: &str, value: &str) -> String {
    let mut d = json::loads(GEARS).unwrap();
    *at(&mut d, &under(&SPUR, &[key])) = Json::Str("\u{1}MARK\u{1}".into());
    json::dumps(&d, &DumpOptions::compact()).replace("\"\\u0001MARK\\u0001\"", value)
}

/// Rung U.2: the gears read, the spur typed with its defaults (an
/// efficiency of 1, no backlash), and each form of the ratio the pair
/// takes reads: a ratio or both radii on two hinges, the hinge's radius on
/// a rack either way round, a ratio on two slides, and a chain of
/// couplings that closes no cycle.
#[test]
fn the_gears_pass_with_their_couplings_read() {
    use involve_scene::tendons::CouplingRatio;
    let s = Scene::parse(GEARS, None).unwrap();
    s.validate().unwrap();
    let c = &s.tendons.as_ref().unwrap().couplings;
    assert_eq!(c.len(), 1);
    assert_eq!(
        (
            c[0].name.as_str(),
            c[0].body_a.as_str(),
            c[0].body_b.as_str(),
            c[0].ratio,
            c[0].efficiency,
            c[0].backlash
        ),
        (
            "spur",
            "Pinion",
            "Gear",
            CouplingRatio::Given(-0.5),
            1.0,
            0.0
        )
    );
    let read = |list: &str| {
        let s = Scene::parse(&coupled(list), None).unwrap_or_else(|e| panic!("{list}: {e}"));
        s.validate().unwrap_or_else(|e| panic!("{list}: {e}"));
        s.tendons.unwrap().couplings
    };
    let radii = read(
        r#"[{"name": "mesh", "body_a": "Pinion", "body_b": "Gear", "pitch_radius_a": 0.01,
             "pitch_radius_b": 0.02, "efficiency": 0.95, "backlash": 0.002}]"#,
    );
    assert_eq!(
        (radii[0].ratio, radii[0].efficiency, radii[0].backlash),
        (
            CouplingRatio::Radii {
                a: Some(0.01),
                b: Some(0.02)
            },
            0.95,
            0.002
        )
    );
    let rack =
        read(r#"[{"name": "rack", "body_a": "Pinion", "body_b": "Rack", "pitch_radius_a": 0.01}]"#);
    assert_eq!(
        rack[0].ratio,
        CouplingRatio::Radii {
            a: Some(0.01),
            b: None
        }
    );
    let back =
        read(r#"[{"name": "rack", "body_a": "Rack", "body_b": "Pinion", "pitch_radius_b": 0.01}]"#);
    assert_eq!(
        back[0].ratio,
        CouplingRatio::Radii {
            a: None,
            b: Some(0.01)
        }
    );
    let slides = read(r#"[{"name": "lever", "body_a": "Bar", "body_b": "Rod", "ratio": 2}]"#);
    assert_eq!(slides[0].ratio, CouplingRatio::Given(2.0));
    // a train: pinion to gear to idler to the rack, and the planet on its own carrier's chain
    // would be refused (below); three couplings in a chain close no cycle
    let train = read(
        r#"[{"name": "first", "body_a": "Pinion", "body_b": "Gear", "ratio": 0.5},
            {"name": "second", "body_a": "Gear", "body_b": "Idler", "ratio": -1},
            {"name": "out", "body_a": "Idler", "body_b": "Rack", "pitch_radius_a": 0.005}]"#,
    );
    assert_eq!(train.len(), 3);
    // a driven hinge is a hinge: an angle table on one side of the coupling
    let driven = gears(|d| {
        *at(d, &["bodies", "1", "kind"]) = j("\"driven\"");
        *at(d, &["drives"]) =
            j(r#"[{"body": "Pinion", "type": "angle", "angle": [[0, 0], [1, 1]]}]"#);
    });
    Scene::parse(&driven, None).unwrap().validate().unwrap();
}

/// Rung U.2's pass line: a coupling refused by name, each at its field's
/// path with the words that say why: a body with no coordinate (fixed) or
/// not of the scene; both on one body; a cycle of couplings (and a second
/// coupling on one pair); a ratio of zero or not finite; an efficiency
/// outside (0, 1]; a negative backlash; a pitch radius on a pair that is
/// not a hinge and a slide or two hinges (two slides), on a rack's slide,
/// alone on two hinges, or beside a ratio on two slides (beside one on two
/// hinges it is read since rung AH.3); a ratio on a hinge and a slide;
/// both coordinates given by a drive's table; bodies on different parents
/// (a planetary train's moving carrier); a name twice; a field the format
/// does not list.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "the table of refusals, one row a case, read down"
)]
fn a_coupling_is_refused_by_name() {
    let spur = "tendons.couplings[0](spur)";
    let at_spur = |k: &str| format!("{spur}.{k}");
    let set = |key: &'static str, value: &'static str| {
        gears(move |d| *at(d, &under(&SPUR, &[key])) = j(value))
    };
    // no coordinate: a fixed body, either side; a body the scene does not have
    let msg = refused_text(
        &set("body_a", "\"Frame\""),
        &at_spur("body_a"),
        "the name of a body with one joint coordinate (a hinge, a driven hinge or a slide)",
    );
    assert!(
        msg.contains("\"Frame\", fixed (it has no joint coordinate)"),
        "{msg}"
    );
    refused_text(
        &set("body_b", "\"Frame\""),
        &at_spur("body_b"),
        "fixed (it has no joint coordinate)",
    );
    refused_text(
        &set("body_b", "\"Nowhere\""),
        &at_spur("body_b"),
        "the name of a body with one joint coordinate",
    );
    let gone = gears(|d| {
        if let Json::Object(kv) = at(d, &SPUR) {
            kv.retain(|(k, _)| k != "body_a");
        }
    });
    refused_text(&gone, &at_spur("body_a"), "the name of a body");
    // both on one body
    refused_text(
        &set("body_b", "\"Pinion\""),
        &at_spur("body_b"),
        "a body other than body_a",
    );
    // a cycle: three couplings round three hinges, named at the one that closes it, with the
    // couplings that already join its bodies
    let msg = refused_text(
        &coupled(
            r#"[{"name": "first", "body_a": "Pinion", "body_b": "Gear", "ratio": 0.5},
                {"name": "second", "body_a": "Gear", "body_b": "Idler", "ratio": -1},
                {"name": "third", "body_a": "Idler", "body_b": "Pinion", "ratio": 2}]"#,
        ),
        "tendons.couplings[2](third).body_b",
        "a coupling that closes no cycle of couplings",
    );
    assert!(
        msg.contains("\"Pinion\", joined to body_a Idler already by \"second\", \"first\""),
        "{msg}"
    );
    // a second coupling on one pair is a cycle of two
    refused_text(
        &coupled(
            r#"[{"name": "first", "body_a": "Pinion", "body_b": "Gear", "ratio": 0.5},
                {"name": "again", "body_a": "Gear", "body_b": "Pinion", "ratio": 2}]"#,
        ),
        "tendons.couplings[1](again).body_b",
        "a coupling that closes no cycle of couplings",
    );
    // a ratio of zero, or not finite (1e999 is past float64's range: infinite)
    for bad in ["0", "-0.0", "1e999", "-1e999"] {
        refused_text(
            &spur_with("ratio", bad),
            &at_spur("ratio"),
            "a ratio other than 0 and finite",
        );
    }
    // an efficiency outside (0, 1]
    for bad in ["0", "-0.5", "1.0001", "2"] {
        refused_text(
            &set("efficiency", bad),
            &at_spur("efficiency"),
            "an efficiency in (0, 1]",
        );
    }
    // a negative backlash
    refused_text(
        &set("backlash", "-0.001"),
        &at_spur("backlash"),
        "a backlash >= 0",
    );
    // a pitch radius on two slides; a ratio's absence there
    let msg = refused_text(
        &coupled(
            r#"[{"name": "lever", "body_a": "Bar", "body_b": "Rod", "pitch_radius_a": 0.01}]"#,
        ),
        "tendons.couplings[0](lever).pitch_radius_a",
        "a pitch radius on a hinge only: two slides are coupled by a ratio",
    );
    assert!(msg.contains("a pitch radius on two slides"), "{msg}");
    refused_text(
        &coupled(r#"[{"name": "lever", "body_a": "Bar", "body_b": "Rod"}]"#),
        "tendons.couplings[0](lever).ratio",
        "a ratio (q_b per q_a) on two slides",
    );
    // a ratio on a hinge and a slide (a rack), either way round; the slide's radius; no radius
    for (a, b) in [("Pinion", "Rack"), ("Rack", "Pinion")] {
        refused_text(
            &coupled(&format!(
                r#"[{{"name": "rack", "body_a": "{a}", "body_b": "{b}", "ratio": 0.01}}]"#
            )),
            "tendons.couplings[0](rack).ratio",
            "no ratio on a hinge and a slide (a rack)",
        );
    }
    refused_text(
        &coupled(
            r#"[{"name": "rack", "body_a": "Pinion", "body_b": "Rack", "pitch_radius_a": 0.01,
                 "pitch_radius_b": 0.01}]"#,
        ),
        "tendons.couplings[0](rack).pitch_radius_b",
        "a pitch radius on the hinge only (a rack has a pitch line, not a circle)",
    );
    refused_text(
        &coupled(r#"[{"name": "rack", "body_a": "Pinion", "body_b": "Rack"}]"#),
        "tendons.couplings[0](rack).pitch_radius_a",
        "the hinge's pitch radius (m), which gives a rack's ratio",
    );
    // two hinges: one radius alone, a radius beside a ratio, neither, a radius not > 0
    refused_text(
        &coupled(
            r#"[{"name": "mesh", "body_a": "Pinion", "body_b": "Gear", "pitch_radius_a": 0.01}]"#,
        ),
        "tendons.couplings[0](mesh).pitch_radius_b",
        "both pitch radii on two hinges",
    );
    refused_text(
        &coupled(
            r#"[{"name": "mesh", "body_a": "Pinion", "body_b": "Gear", "pitch_radius_b": 0.01}]"#,
        ),
        "tendons.couplings[0](mesh).pitch_radius_a",
        "both pitch radii on two hinges",
    );
    // a radius beside a ratio on two hinges is read since rung AH.3 (1.23.0, the owner's ruling
    // Q2 (a)), drawn and not read by the solver: the ratio stays the typed one; beside a ratio
    // on two slides it is refused as without one
    let beside = Scene::parse(&set("pitch_radius_a", "0.01"), None).unwrap();
    beside.validate().unwrap();
    let c = &beside.tendons.as_ref().unwrap().couplings[0];
    assert!(
        matches!(c.ratio, involve_scene::tendons::CouplingRatio::Given(_)),
        "{:?}",
        c.ratio
    );
    assert_eq!(
        (c.looks.pitch_radius_a, c.looks.pitch_radius_b),
        (Some(0.01), None)
    );
    let msg = refused_text(
        &coupled(
            r#"[{"name": "lever", "body_a": "Bar", "body_b": "Rod", "ratio": 2,
                 "pitch_radius_b": 0.01}]"#,
        ),
        "tendons.couplings[0](lever).pitch_radius_b",
        "a pitch radius on a hinge only: two slides are coupled by a ratio",
    );
    assert!(msg.contains("a pitch radius on two slides"), "{msg}");
    let bare = gears(|d| {
        if let Json::Object(kv) = at(d, &SPUR) {
            kv.retain(|(k, _)| k != "ratio");
        }
    });
    refused_text(
        &bare,
        &at_spur("ratio"),
        "a ratio (q_b per q_a), or both pitch radii, on two hinges",
    );
    refused_text(
        &coupled(
            r#"[{"name": "mesh", "body_a": "Pinion", "body_b": "Gear", "pitch_radius_a": 0,
                 "pitch_radius_b": 0.02}]"#,
        ),
        "tendons.couplings[0](mesh).pitch_radius_a",
        "a pitch radius > 0 (m), finite",
    );
    // both coordinates given by a drive's table: nothing left for the coupling to hold
    let tables = gears(|d| {
        *at(d, &["bodies", "1", "kind"]) = j("\"driven\"");
        *at(d, &["bodies", "2", "kind"]) = j("\"driven\"");
        *at(d, &["drives"]) = j(r#"[
            {"body": "Pinion", "type": "angle", "angle": [[0, 0], [1, 1]]},
            {"body": "Gear", "type": "angle", "angle": [[0, 0], [1, -0.5]]}]"#);
    });
    let msg = refused_text(
        &tables,
        &at_spur("body_b"),
        "at most one of the two coordinates given by a drive (an angle table or a velocity)",
    );
    assert!(
        msg.contains("\"Gear\", whose coordinate a drive gives, as it gives body_a Pinion's"),
        "{msg}"
    );
    // different parents: the planet on its carrier against a gear on the world, the planetary case
    let msg = refused_text(
        &set("body_b", "\"Planet\""),
        &at_spur("body_b"),
        "a planetary train's, is not one ratio between two coordinates",
    );
    assert!(
        msg.contains(
            "\"Planet\", whose joint is on body Carrier, where body_a Pinion's is on the world"
        ),
        "{msg}"
    );
    // a name twice, a field the format does not list
    refused_text(
        &coupled(
            r#"[{"name": "spur", "body_a": "Pinion", "body_b": "Gear", "ratio": 0.5},
                {"name": "spur", "body_a": "Bar", "body_b": "Rod", "ratio": 1}]"#,
        ),
        "tendons.couplings[1](spur).name",
        "a name unique among the couplings",
    );
    refused_text(
        &set("ratoi", "2"),
        &at_spur("ratoi"),
        "one of coupling's fields: name, body_a, body_b, ratio, pitch_radius_a, pitch_radius_b, \
         efficiency, backlash",
    );
}

/// A number as a scene's JSON writes it (`1e+300`, `0.0001`).
fn written(x: f64) -> String {
    json::dumps(&Json::Float(x), &DumpOptions::compact())
}

/// Rung U.2, attempt 2 (its verifier's finding: the reader held the coupling's numbers to
/// their form only, so a ratio of 1e-300, a coupling that holds nothing, was read): the ratio's
/// size held to `RATIO`, either sign; each pitch radius to `PITCH_RADIUS`; the backlash to
/// `BACKLASH`.  Each refused at its field with the bound's words, each bound's edge read, and a
/// ratio derived from two radii at their extremes inside `RATIO` (the bound is their quotient).
#[test]
fn a_couplings_numbers_are_held_to_their_bounds() {
    use involve_scene::validate::{BACKLASH, PITCH_RADIUS, RATIO};
    let spur = "tendons.couplings[0](spur)";
    let reads = |text: &str| {
        let dir =
            involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1/stop/scene.json");
        let s = Scene::parse(text, Some(dir)).unwrap();
        s.validate().unwrap();
    };
    // the ratio: past either end, either sign, refused; at each end, either sign, read
    for bad in [RATIO.hi * 2.0, RATIO.lo / 2.0, 1e300, 1e-300] {
        for x in [bad, -bad] {
            let msg = refused_text(
                &spur_with("ratio", &written(x)),
                &format!("{spur}.ratio"),
                &RATIO.expected(),
            );
            assert!(msg.contains(&written(x)), "{msg}");
        }
    }
    for x in [RATIO.hi, -RATIO.hi, RATIO.lo, -RATIO.lo] {
        reads(&spur_with("ratio", &written(x)));
    }
    // the pitch radii, on two hinges and on a rack
    let mesh = |a: f64, b: f64| {
        coupled(&format!(
            r#"[{{"name": "mesh", "body_a": "Pinion", "body_b": "Gear", "pitch_radius_a": {},
                 "pitch_radius_b": {}}}]"#,
            written(a),
            written(b)
        ))
    };
    let ok = 0.01;
    for bad in [PITCH_RADIUS.hi * 2.0, PITCH_RADIUS.lo / 2.0, 1e300, 1e-300] {
        refused_text(
            &mesh(bad, ok),
            "tendons.couplings[0](mesh).pitch_radius_a",
            &PITCH_RADIUS.expected(),
        );
        refused_text(
            &mesh(ok, bad),
            "tendons.couplings[0](mesh).pitch_radius_b",
            &PITCH_RADIUS.expected(),
        );
        refused_text(
            &coupled(&format!(
                r#"[{{"name": "rack", "body_a": "Pinion", "body_b": "Rack",
                     "pitch_radius_a": {}}}]"#,
                written(bad)
            )),
            "tendons.couplings[0](rack).pitch_radius_a",
            &PITCH_RADIUS.expected(),
        );
    }
    // the radii's quotient at their extremes is RATIO's ends, so a derived ratio is inside
    reads(&mesh(PITCH_RADIUS.hi, PITCH_RADIUS.lo));
    reads(&mesh(PITCH_RADIUS.lo, PITCH_RADIUS.hi));
    assert!(RATIO.admits(PITCH_RADIUS.hi / PITCH_RADIUS.lo));
    assert!(RATIO.admits(PITCH_RADIUS.lo / PITCH_RADIUS.hi));
    // the backlash: past its top refused (a negative one is the reader's, above); its top read
    for bad in [BACKLASH.hi * 2.0, 1e300] {
        refused_text(
            &spur_with("backlash", &written(bad)),
            &format!("{spur}.backlash"),
            &BACKLASH.expected(),
        );
    }
    reads(&spur_with("backlash", &written(BACKLASH.hi)));
}

// -- the pin and the slot (rung W.2, 1.13.0) ----------------------------------------------------

/// A linkage to refuse pins and slots on: a crank and a rocker on the world
/// whose links meet at the pose (the world's [0.03, 0, 0.04]) under one pin,
/// `knee`, and a slider whose origin rides on the rocker's line through the
/// world's x = 0.03 along z under one slot, `guide`; a fixed plate on the
/// world and a fixed bracket on the plate (no joint coordinate on either's
/// chain), a fixed tab on the crank (one on its chain), and the fixed
/// `Frame` a cord hangs from.
const LINKAGE: &str = r#"{"involve_scene": 9,
 "bodies": [
  {"name": "Frame", "kind": "fixed"},
  {"name": "Crank", "kind": "hinge", "position": [0, 0, 0], "axis": [0, -1, 0], "mass": 0.01},
  {"name": "Rocker", "kind": "hinge", "position": [0.06, 0, 0], "axis": [0, -1, 0],
   "mass": 0.01},
  {"name": "Slider", "kind": "slide", "position": [0.03, 0, 0.1], "axis": [1, 0, 0],
   "mass": 0.01},
  {"name": "Plate", "kind": "fixed", "position": [0, 0, 0.2]},
  {"name": "Bracket", "kind": "fixed", "position": [0, 0, 0.3], "parent": "Plate"},
  {"name": "Tab", "kind": "fixed", "position": [0.03, 0, 0.04], "parent": "Crank"}
 ],
 "solver": {"mode": "tendon"},
 "tendons": {
  "cables": [{"name": "cord", "EA": 2000, "diameter": 0.001,
              "nodes": [{"type": "end", "body": "Frame", "point": [0, 0, 0.3]},
                        {"type": "end", "body": "Frame", "point": [0, 0, 0.2]}]}],
  "pins": [{"name": "knee", "body_a": "Crank", "point_a": [0.03, 0, 0.04], "body_b": "Rocker",
            "point_b": [-0.03, 0, 0.04], "axis": [0, -1, 0]}],
  "slots": [{"name": "guide", "body_a": "Slider", "point_a": [0, 0, 0], "body_b": "Rocker",
             "line_point": [-0.03, 0, 0], "line_dir": [0, 0, 1], "axis": [0, -1, 0]}]}}"#;

/// The pin's and the slot's paths.
const KNEE: [&str; 3] = ["tendons", "pins", "0"];
const GUIDE: [&str; 3] = ["tendons", "slots", "0"];

/// [`LINKAGE`] edited by `edit`, as text.
fn linkage(edit: impl FnOnce(&mut Json)) -> String {
    let mut d = json::loads(LINKAGE).unwrap();
    edit(&mut d);
    json::dumps(&d, &DumpOptions::compact())
}

/// The distance a refusal names, "open by D m" or "off its line by D m".
fn named_gap(msg: &str) -> f64 {
    let at = msg.find(" by ").unwrap() + 4;
    msg[at..].split(" m").next().unwrap().parse().unwrap()
}

/// Rung W.2: the linkage reads, its pin and its slot typed as written (each
/// point and direction in its body's frame); a body with a coordinate up
/// its chain (the tab, fixed on the crank) is a loop's body; and a pin
/// drawn on a turned body (the rocker turned a quarter about y, its point
/// written in its own frame) closes at the pose as written.
#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "s the scene, t its tendons, p its pin and g its slot, as the scene names them"
)]
fn the_linkage_passes_with_its_loops_read() {
    let s = Scene::parse(LINKAGE, None).unwrap();
    s.validate().unwrap();
    let t = s.tendons.as_ref().unwrap();
    let p = &t.pins[0];
    assert_eq!(
        (
            p.name.as_str(),
            p.body_a.as_str(),
            p.point_a,
            p.body_b.as_str(),
            p.point_b,
            p.axis
        ),
        (
            "knee",
            "Crank",
            [0.03, 0.0, 0.04],
            "Rocker",
            [-0.03, 0.0, 0.04],
            [0.0, -1.0, 0.0]
        )
    );
    let g = &t.slots[0];
    assert_eq!(
        (
            g.name.as_str(),
            g.body_a.as_str(),
            g.point_a,
            g.body_b.as_str(),
            g.line_point,
            g.line_dir,
            g.axis
        ),
        (
            "guide",
            "Slider",
            [0.0, 0.0, 0.0],
            "Rocker",
            [-0.03, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            [0.0, -1.0, 0.0]
        )
    );
    // the tab, fixed on the crank: its chain has the crank's hinge
    let tab = linkage(|d| {
        *at(d, &under(&KNEE, &["body_a"])) = j("\"Tab\"");
        *at(d, &under(&KNEE, &["point_a"])) = j("[0, 0, 0]");
    });
    Scene::parse(&tab, None).unwrap().validate().unwrap();
    // the rocker turned a quarter about y: R [-0.04, 0, -0.03] = [-0.03, 0, 0.04], its point
    // written in its own frame (the slot, on the rocker too, left out)
    let h = std::f64::consts::FRAC_PI_4;
    let turned = linkage(|d| {
        *at(d, &["bodies", "2", "quaternion"]) = Json::Array(
            [0.0, h.sin(), 0.0, h.cos()]
                .into_iter()
                .map(Json::Float)
                .collect(),
        );
        *at(d, &under(&KNEE, &["point_b"])) = j("[-0.04, 0, -0.03]");
        *at(d, &["tendons", "slots"]) = j("[]");
    });
    Scene::parse(&turned, None).unwrap().validate().unwrap();
    // and the same point unturned is open by the distance it lies off
    let msg = refused_text(
        &linkage(|d| {
            *at(d, &under(&KNEE, &["point_b"])) = j("[-0.04, 0, -0.03]");
        }),
        "tendons.pins[0](knee).point_b",
        "open by",
    );
    let off = (0.01_f64.powi(2) + 0.07_f64.powi(2)).sqrt();
    assert!((named_gap(&msg) - off).abs() <= 1e-15, "{msg}");
}

/// Rung W.2's pass line: a pin or a slot refused by name, each at its
/// field's path with the words that say why: a body missing (not of the
/// scene, or not given); a body with no joint coordinate on its chain to
/// the world (fixed on the world, or fixed on a fixed body); the two bodies
/// one body; a zero axis or line direction; a name twice (in one list, and
/// across the pins and the slots); the points not meeting at the scene's
/// pose within `PIN_GAP` (the message carrying the distance); more than
/// `PINS` loops; a field the format does not list.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "the table of refusals, one row a case, read down"
)]
fn a_pin_or_a_slot_is_refused_by_name() {
    use involve_scene::validate::{DIRECTION, PIN_GAP, PINS};
    let knee = "tendons.pins[0](knee)";
    let guide = "tendons.slots[0](guide)";
    let at_knee = |k: &str| format!("{knee}.{k}");
    let at_guide = |k: &str| format!("{guide}.{k}");
    let set = |path: [&'static str; 3], key: &'static str, value: &'static str| {
        linkage(move |d| *at(d, &under(&path, &[key])) = j(value))
    };
    // a missing body: not of the scene, or not given
    refused_text(
        &set(KNEE, "body_a", "\"Nowhere\""),
        &at_knee("body_a"),
        "the name of a body of the scene",
    );
    refused_text(
        &set(GUIDE, "body_b", "\"Nowhere\""),
        &at_guide("body_b"),
        "the name of a body of the scene",
    );
    refused_text(
        &linkage(|d| without(at(d, &KNEE), "body_b")),
        &at_knee("body_b"),
        "the name of a body of the scene",
    );
    // no joint coordinate on its chain to the world: fixed on the world, fixed on a fixed body
    let msg = refused_text(
        &set(KNEE, "body_b", "\"Plate\""),
        &at_knee("body_b"),
        "a body with a joint coordinate on its chain to the world",
    );
    assert!(
        msg.contains("\"Plate\", with no joint coordinate on its chain Plate -> the world"),
        "{msg}"
    );
    let msg = refused_text(
        &set(GUIDE, "body_a", "\"Bracket\""),
        &at_guide("body_a"),
        "a body with a joint coordinate on its chain to the world",
    );
    assert!(
        msg.contains("on its chain Bracket -> Plate -> the world"),
        "{msg}"
    );
    refused_text(
        &set(KNEE, "body_a", "\"Frame\""),
        &at_knee("body_a"),
        "closes its loop on the world",
    );
    // the two bodies one body
    refused_text(
        &set(KNEE, "body_b", "\"Crank\""),
        &at_knee("body_b"),
        "a body other than body_a",
    );
    refused_text(
        &set(GUIDE, "body_b", "\"Slider\""),
        &at_guide("body_b"),
        "a body other than body_a",
    );
    // a zero axis or line direction, by the reader's words; a length past DIRECTION by its bound
    let msg = refused_text(
        &set(KNEE, "axis", "[0, 0, 0]"),
        &at_knee("axis"),
        "the pin's axis in body_a's frame, not zero",
    );
    assert!(msg.contains("the zero vector"), "{msg}");
    refused_text(
        &set(GUIDE, "line_dir", "[0, 0, 0.0]"),
        &at_guide("line_dir"),
        "the slot's line direction in body_b's frame, not zero",
    );
    refused_text(
        &set(GUIDE, "axis", "[-0.0, 0, 0]"),
        &at_guide("axis"),
        "the slot's axis in body_b's frame, not zero",
    );
    refused_text(
        &set(KNEE, "axis", "[0, -1e-9, 0]"),
        &at_knee("axis"),
        &DIRECTION.expected(),
    );
    // a name twice: in the pins, and across the pins and the slots
    let pin_again = r#"{"name": "knee", "body_a": "Crank", "point_a": [0.03, 0, 0.04],
                        "body_b": "Rocker", "point_b": [-0.03, 0, 0.04], "axis": [0, -1, 0]}"#;
    let twice = linkage(|d| {
        if let Json::Array(a) = at(d, &["tendons", "pins"]) {
            a.push(j(pin_again));
        }
    });
    refused_text(
        &twice,
        "tendons.pins[1](knee).name",
        "a name unique among the pins and the slots",
    );
    let msg = refused_text(
        &set(GUIDE, "name", "\"knee\""),
        "tendons.slots[0](knee).name",
        "a name unique among the pins and the slots",
    );
    assert!(msg.contains("(the first among the pins)"), "{msg}");
    // the points not meeting at the pose: refused past PIN_GAP, the distance named; read within
    let gap = |dz: f64| {
        linkage(move |d| {
            *at(d, &under(&KNEE, &["point_b"])) = Json::Array(
                [-0.03, 0.0, 0.04 + dz]
                    .into_iter()
                    .map(Json::Float)
                    .collect(),
            );
        })
    };
    let past = PIN_GAP.hi * 1.1;
    let msg = refused_text(&gap(past), &at_knee("point_b"), &PIN_GAP.expected());
    assert!(
        msg.contains("open by ") && msg.contains("the reader does not move a body to close a pin"),
        "{msg}"
    );
    assert!(
        (named_gap(&msg) - past).abs() <= 1e-15,
        "{msg}: the distance {past}"
    );
    let reads = |text: &str| Scene::parse(text, None).unwrap().validate().unwrap();
    reads(&gap(PIN_GAP.hi * 0.9));
    // the slot's point off its line, in the plane and along the axis
    for off in [[past, 0.0, 0.0], [0.0, past, 0.0]] {
        let text = linkage(move |d| {
            *at(d, &under(&GUIDE, &["point_a"])) =
                Json::Array(off.into_iter().map(Json::Float).collect());
        });
        let msg = refused_text(&text, &at_guide("point_a"), &PIN_GAP.expected());
        assert!(msg.contains("off its line by "), "{msg}");
        assert!((named_gap(&msg) - past).abs() <= 1e-15, "{msg}");
    }
    // along its line the slot's point is anywhere
    reads(&set(GUIDE, "point_a", "[0, 0, 0.5]"));
    // more than PINS loops: refused at the first past the bound, pins counted before slots
    let pins = |n: usize| -> String {
        let list: Vec<String> = (0..n)
            .map(|i| pin_again.replacen("\"knee\"", &format!("\"knee{i}\""), 1))
            .collect();
        format!("[{}]", list.join(", "))
    };
    // PINS' top as a count: the largest count it admits
    let bound = (0..100).take_while(|n| PINS.admits(f64::from(*n))).count() - 1;
    assert!((f64::from(u32::try_from(bound).unwrap()) - PINS.hi).abs() <= 0.0);
    let all_pins = pins(bound + 1);
    let msg = refused_text(
        &linkage(|d| {
            *at(d, &["tendons", "pins"]) = j(&all_pins);
            *at(d, &["tendons", "slots"]) = j("[]");
        }),
        &format!("tendons.pins[{bound}](knee{bound})"),
        &PINS.expected(),
    );
    assert!(
        msg.contains(&format!(
            "{} loops ({} pins and 0 slots)",
            bound + 1,
            bound + 1
        )),
        "{msg}"
    );
    let at_bound = pins(bound - 1);
    reads(&linkage(|d| *at(d, &["tendons", "pins"]) = j(&at_bound)));
    let full = pins(bound);
    refused_text(
        &linkage(|d| *at(d, &["tendons", "pins"]) = j(&full)),
        "tendons.slots[0](guide)",
        &PINS.expected(),
    );
    // a field the format does not list
    refused_text(
        &set(KNEE, "radius", "0.002"),
        &at_knee("radius"),
        "one of pin's fields",
    );
    refused_text(
        &set(GUIDE, "line", "[0, 0, 1]"),
        &at_guide("line"),
        "one of slot's fields",
    );
}

/// Rung W.2, attempt 2: the fuzz seed `tests/fixtures/loop_scene.json`
/// (`fuzz/src/lib.rs`'s `seeds()`, the `scene_mutate` target's) reads and
/// passes the rules, and holds `PINS`' bound of loops exactly. The corpus
/// inputs that choose it reach each loop refusal through one or two edits,
/// and one of them repeats a pin and renames it to make the loop past the
/// bound. If the fixture stopped passing, or held fewer loops than the
/// bound, those inputs would land on another refusal and nothing would say
/// so. This test fails instead.
#[test]
fn the_loop_fuzz_seed_passes_at_the_loops_bound() {
    use involve_scene::validate::PINS;
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/loop_scene.json");
    let s = Scene::load(&path).unwrap();
    s.validate().unwrap();
    let t = s.tendons.as_ref().unwrap();
    let loops = t.pins.len() + t.slots.len();
    // PINS' top as a count: the largest count it admits
    let bound = (0..100).take_while(|n| PINS.admits(f64::from(*n))).count() - 1;
    assert_eq!(
        (loops, t.slots.is_empty()),
        (bound, false),
        "the seed's pins and slots"
    );
    // a fixed body on the world, for the no-chain refusal's edit.  Rung AN.6: `involve migrate`
    // dropped the seed's stay (a cord from Frame to Frame) and with it Frame, a bare fixed body
    // only the stay named; Frame is put back in the fixture as `bodies[0]`, its index before, in
    // the writer's form (the fuzz root's doc says "with a fixed body beside them", and the
    // corpus inputs that choose the seed name its bodies by their index), which a version-19
    // scene may hold with no cord
    assert!(
        s.bodies.iter().any(|b| b.name == "Frame"),
        "loop_scene.json has no fixed body Frame on the world for the no-chain refusal's edit"
    );
}

// -- the screw and the joint spring (rung X.2, 1.14.0) ------------------------------------------

/// A lead screw's nut on the world with its thread's entry (every field
/// given), a lid on a hinge, a carriage on a slide, and four springs: one
/// between two points first, then a torsion spring on the lid laid at a
/// `rest` with its travel, a pure damper on the carriage, and a spring on
/// the screw's travel laid at a `preload`.
const LEADSCREW: &str = r#"{"involve_scene": 10,
 "bodies": [
  {"name": "Frame", "kind": "fixed"},
  {"name": "Nut", "kind": "screw", "position": [0, 0, 0.1], "axis": [0, 0, 1], "pitch": 0.002,
   "hand": "right", "mass": 2, "inertia": [[1e-4, 0, 0], [0, 1e-4, 0], [0, 0, 2e-5]]},
  {"name": "Lid", "kind": "hinge", "position": [0.1, 0, 0], "axis": [0, -1, 0], "mass": 0.1,
   "com": [0.08, 0, 0]},
  {"name": "Carriage", "kind": "slide", "position": [0.2, 0, 0], "axis": [1, 0, 0], "mass": 0.1}
 ],
 "solver": {"mode": "tendon"},
 "tendons": {
  "cables": [{"name": "cord", "EA": 2000, "diameter": 0.001,
              "nodes": [{"type": "end", "body": "Frame", "point": [0, 0, 0.3]},
                        {"type": "end", "body": "Frame", "point": [0, 0, 0.2]}]}],
  "joints": [{"body": "Nut", "mu": 0.2, "radius": 0.004, "flank_angle": 0.25, "drag": 0.01}],
  "springs": [
   {"name": "pull", "body_a": "Carriage", "point_a": [0, 0, 0], "point_b": [0.3, 0, 0],
    "stiffness": 10},
   {"name": "torsion", "joint": "Lid", "stiffness": 0.2, "damping": 0.02, "rest": 1.2,
    "max_deflection": 1.5},
   {"name": "damper", "joint": "Carriage", "stiffness": 0, "damping": 0.5},
   {"name": "lift", "joint": "Nut", "stiffness": 50, "preload": -0.5}]}}"#;

/// The nut's, its thread's entry's and the torsion spring's paths.
const NUT: [&str; 2] = ["bodies", "1"];
const THREAD: [&str; 3] = ["tendons", "joints", "0"];
const TORSION: [&str; 3] = ["tendons", "springs", "1"];

/// [`LEADSCREW`] edited by `edit`, as text.
fn leadscrew(edit: impl FnOnce(&mut Json)) -> String {
    let mut d = json::loads(LEADSCREW).unwrap();
    edit(&mut d);
    json::dumps(&d, &DumpOptions::compact())
}

/// [`LEADSCREW`] with `key` under `path` set to the JSON text `value`.
fn screw_set(path: &[&str], key: &str, value: &str) -> String {
    leadscrew(|d| *at(d, &under(path, &[key])) = j(value))
}

/// Rung X.2: the lead screw reads, the nut's pitch and hand on its body,
/// its thread's mean radius and flank angle on its entry, and the three
/// joint springs typed in their own array, each with its place in the
/// list, the spring between two points in `springs` alone.
#[test]
fn the_screw_and_the_joint_springs_pass_read_typed() {
    use involve_scene::tendons::JointSpringLay;
    use involve_scene::{Hand, Kind};
    let s = Scene::parse(LEADSCREW, None).unwrap();
    s.validate().unwrap();
    let nut = s.body("Nut").unwrap();
    assert_eq!(
        (nut.kind, nut.pitch, nut.hand),
        (Kind::Screw, Some(0.002), Some(Hand::Right))
    );
    assert!(nut.kind.has_axis() && nut.kind.has_coordinate());
    assert_eq!((Hand::Right.sign(), Hand::Left.sign()), (1.0, -1.0));
    let lid = s.body("Lid").unwrap();
    assert_eq!((lid.pitch, lid.hand), (None, None));
    let t = s.tendons.as_ref().unwrap();
    let thread = &t.joints[0];
    assert_eq!(
        (thread.mu, thread.radius, thread.flank_angle, thread.drag),
        (Some(0.2), 0.004, Some(0.25), 0.01)
    );
    assert_eq!(t.springs.len(), 1);
    assert_eq!((t.springs[0].name.as_str(), t.spring_index(0)), ("pull", 0));
    let got: Vec<_> = t
        .joint_springs
        .iter()
        .map(|x| {
            (
                x.name.as_str(),
                x.index,
                x.joint.as_str(),
                x.stiffness,
                x.damping,
                x.lay,
                x.max_deflection,
            )
        })
        .collect();
    assert_eq!(
        got,
        [
            (
                "torsion",
                1,
                "Lid",
                0.2,
                0.02,
                JointSpringLay::Rest(1.2),
                Some(1.5)
            ),
            (
                "damper",
                2,
                "Carriage",
                0.0,
                0.5,
                JointSpringLay::Preload(0.0),
                None
            ),
            (
                "lift",
                3,
                "Nut",
                50.0,
                0.0,
                JointSpringLay::Preload(-0.5),
                None
            ),
        ]
    );
    // a point spring after the joint springs is named at its own place in the list
    let last = leadscrew(|d| {
        let Json::Array(a) = at(d, &["tendons", "springs"]) else {
            panic!("the springs")
        };
        let pull = a.remove(0);
        a.push(pull);
    });
    let s = Scene::parse(&last, None).unwrap();
    s.validate().unwrap();
    assert_eq!(s.tendons.as_ref().unwrap().spring_index(0), 3);
    let past = leadscrew(|d| {
        let Json::Array(a) = at(d, &["tendons", "springs"]) else {
            panic!("the springs")
        };
        let mut pull = a.remove(0);
        *at(&mut pull, &["damping"]) = j("1e7");
        a.push(pull);
    });
    refused_text(
        &past,
        "tendons.springs[3](pull).damping",
        "a spring's damping >= 0 and <= 1e6 N s/m",
    );
}

/// Rung X.2: each misuse of the screw refused by name at its field: a
/// pitch zero, negative, not finite or missing; a hand missing or not
/// right or left; a pitch or a hand on another kind; a thread's `mu`
/// without its mean radius (absent or 0); a flank angle on a joint that is
/// not a screw's; a coupling on a screw.
#[test]
fn a_screw_is_refused_by_name() {
    let nut = |k: &str| format!("bodies[1](Nut).{k}");
    let pitch = "a screw's pitch, its travel a turn, > 0 and finite (m)";
    for value in ["0", "-0.002", "NaN", "Infinity"] {
        refused_text(&screw_set(&NUT, "pitch", value), &nut("pitch"), pitch);
    }
    refused_text(
        &leadscrew(|d| without(at(d, &NUT), "pitch")),
        &nut("pitch"),
        pitch,
    );
    let hand = "a screw's hand, \"right\" or \"left\"";
    for value in ["\"up\"", "\"Right\"", "1"] {
        refused_text(&screw_set(&NUT, "hand", value), &nut("hand"), hand);
    }
    refused_text(
        &leadscrew(|d| without(at(d, &NUT), "hand")),
        &nut("hand"),
        hand,
    );
    // a thread on a body that is no screw
    let msg = refused_text(
        &screw_set(&["bodies", "2"], "pitch", "0.002"),
        "bodies[2](Lid).pitch",
        "no pitch: a screw's thread only",
    );
    assert!(msg.contains("0.002 on a hinge body"), "{msg}");
    refused_text(
        &screw_set(&["bodies", "3"], "hand", "\"left\""),
        "bodies[3](Carriage).hand",
        "no hand: a screw's thread only",
    );
    // the thread's mu with no mean radius: absent, or 0
    let radius = "the thread's mean radius > 0 (m; half its pitch diameter) beside a screw's mu";
    let msg = refused_text(
        &leadscrew(|d| without(at(d, &THREAD), "radius")),
        "tendons.joints[0](Nut).radius",
        radius,
    );
    assert!(msg.contains("found nothing, beside mu 0.2"), "{msg}");
    refused_text(
        &screw_set(&THREAD, "radius", "0"),
        "tendons.joints[0](Nut).radius",
        radius,
    );
    // without mu the radius may be left out (a frictionless thread)
    let s = Scene::parse(
        &leadscrew(|d| {
            without(at(d, &THREAD), "mu");
            without(at(d, &THREAD), "radius");
        }),
        None,
    )
    .unwrap();
    s.validate().unwrap();
    // a flank angle on a slide's entry
    let msg = refused_text(
        &leadscrew(|d| {
            let Json::Array(a) = at(d, &["tendons", "joints"]) else {
                panic!("the joints")
            };
            a.push(j(r#"{"body": "Carriage", "mu": 0.1, "flank_angle": 0.25}"#));
        }),
        "tendons.joints[1](Carriage).flank_angle",
        "no flank_angle: a screw's thread only",
    );
    assert!(msg.contains("0.25 on body Carriage, a slide body"), "{msg}");
    // a coupling on a screw
    refused_text(
        &leadscrew(|d| {
            *at(d, &["tendons", "couplings"]) =
                j(r#"[{"name": "nut", "body_a": "Lid", "body_b": "Nut", "ratio": 1}]"#);
        }),
        "tendons.couplings[0](nut).body_b",
        "\"Nut\", a screw (a coupling on a screw's travel and turn is not read)",
    );
}

/// Rung X.2: each misuse of the joint spring refused by name at its field:
/// a joint that is no body, a fixed one or null; a point field, a rest
/// length or a point spring's travel beside `joint`; a stiffness below 0,
/// or 0 with no damping; `preload` and `rest` together; either on a pure
/// damper; a `max_deflection` not > 0; `rest` or `max_deflection` on a
/// spring between two points; a name a point spring has.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "each refusal of the joint spring, one after the other in the order the format page states them"
)]
fn a_joint_spring_is_refused_by_name() {
    let torsion = |k: &str| format!("tendons.springs[1](torsion).{k}");
    let body = "the name of a body of the scene";
    refused_text(
        &screw_set(&TORSION, "joint", "\"Nowhere\""),
        &torsion("joint"),
        body,
    );
    refused_text(&screw_set(&TORSION, "joint", "3"), &torsion("joint"), body);
    refused_text(
        &screw_set(&TORSION, "joint", "null"),
        &torsion("joint"),
        "a value, or the field left out",
    );
    let msg = refused_text(
        &screw_set(&TORSION, "joint", "\"Frame\""),
        &torsion("joint"),
        "the name of a body with one joint coordinate (a hinge, a driven hinge, a slide or a \
         screw)",
    );
    assert!(msg.contains("found \"Frame\", a fixed body"), "{msg}");
    // a point spring's field beside the joint
    for (key, value, why) in [
        ("body_a", "\"Lid\"", "not between two points"),
        ("point_a", "[0, 0, 0]", "not between two points"),
        ("body_b", "\"Frame\"", "not between two points"),
        ("point_b", "[0, 0, 0]", "not between two points"),
        ("rest_length", "0.01", "its rest is `rest`"),
        ("min_length", "0.01", "its travel is `max_deflection`"),
        ("max_length", "0.01", "its travel is `max_deflection`"),
    ] {
        let msg = refused_text(
            &screw_set(&TORSION, key, value),
            &torsion(key),
            &format!("no {key} on a joint spring: "),
        );
        assert!(
            msg.contains(why) && msg.contains("beside joint \"Lid\""),
            "{msg}"
        );
    }
    refused_text(
        &screw_set(&TORSION, "stiffness", "-0.2"),
        &torsion("stiffness"),
        "a stiffness >= 0 (N m/rad)",
    );
    refused_text(
        &screw_set(&["tendons", "springs", "3"], "stiffness", "-50"),
        "tendons.springs[3](lift).stiffness",
        "a stiffness >= 0 (N/m)",
    );
    refused_text(
        &screw_set(&["tendons", "springs", "2"], "damping", "0"),
        "tendons.springs[2](damper).stiffness",
        "a joint spring of neither holds nothing",
    );
    refused_text(
        &leadscrew(|d| {
            let x = at(d, &TORSION);
            *at(x, &["stiffness"]) = j("0");
            without(x, "damping");
            without(x, "rest");
        }),
        &torsion("stiffness"),
        "a joint spring of neither holds nothing",
    );
    refused_text(
        &screw_set(&TORSION, "damping", "-0.02"),
        &torsion("damping"),
        "a damping coefficient >= 0 (N m s/rad)",
    );
    refused_text(
        &screw_set(&TORSION, "preload", "-0.24"),
        &torsion("rest"),
        "laid either at a preload or at a rest, not both",
    );
    for (key, value) in [("preload", "0.1"), ("rest", "0.1")] {
        refused_text(
            &screw_set(&["tendons", "springs", "2"], key, value),
            &format!("tendons.springs[2](damper).{key}"),
            "no preload or rest on a pure damper (stiffness 0)",
        );
    }
    for value in ["0", "-1.5"] {
        refused_text(
            &screw_set(&TORSION, "max_deflection", value),
            &torsion("max_deflection"),
            "a largest deflection from its rest > 0 (rad)",
        );
    }
    refused_text(
        &screw_set(&["tendons", "springs", "3"], "max_deflection", "0"),
        "tendons.springs[3](lift).max_deflection",
        "a largest deflection from its rest > 0 (m)",
    );
    // a joint spring's own fields on a spring between two points
    let pull = ["tendons", "springs", "0"];
    refused_text(
        &screw_set(&pull, "rest", "0.1"),
        "tendons.springs[0](pull).rest",
        "no rest without `joint`",
    );
    refused_text(
        &screw_set(&pull, "max_deflection", "0.1"),
        "tendons.springs[0](pull).max_deflection",
        "no max_deflection without `joint`",
    );
    // one name among all the springs
    refused_text(
        &screw_set(&TORSION, "name", "\"pull\""),
        "tendons.springs[1](pull).name",
        "a name unique among the springs",
    );
}

/// Rung X.2: the screw's and the joint spring's numbers held to their
/// bounds, each refused past it at its field and read at its edge: the
/// pitch [`SCREW_PITCH`], the flank angle [`FLANK_ANGLE`], a joint spring's
/// stiffness, damping and preload, and its `rest` and `max_deflection` in
/// its joint's unit ([`ANGLE`] on a hinge, [`LENGTH`] on a slide).
///
/// [`SCREW_PITCH`]: involve_scene::validate::SCREW_PITCH
/// [`FLANK_ANGLE`]: involve_scene::validate::FLANK_ANGLE
/// [`ANGLE`]: involve_scene::validate::ANGLE
/// [`LENGTH`]: involve_scene::validate::LENGTH
#[test]
fn the_screws_and_the_joint_springs_numbers_are_held_to_their_bounds() {
    use involve_scene::validate::{
        ANGLE, FLANK_ANGLE, JOINT_DAMPING, JOINT_PRELOAD, JOINT_STIFFNESS, LENGTH, Limit,
        SCREW_PITCH,
    };
    let reads = |text: &str| {
        let s = Scene::parse(text, None).unwrap();
        s.validate().unwrap();
    };
    // (the path, the key, the field's name, its limit): past it each way it is held, at its edges
    // it reads (the reader's own refusal of a value not > 0 comes first where it has one)
    let cases: [(&[&str], &str, &str, &Limit); 7] = [
        (&NUT, "pitch", "bodies[1](Nut).pitch", &SCREW_PITCH),
        (
            &THREAD,
            "flank_angle",
            "tendons.joints[0](Nut).flank_angle",
            &FLANK_ANGLE,
        ),
        (
            &TORSION,
            "stiffness",
            "tendons.springs[1](torsion).stiffness",
            &JOINT_STIFFNESS,
        ),
        (
            &TORSION,
            "damping",
            "tendons.springs[1](torsion).damping",
            &JOINT_DAMPING,
        ),
        (&TORSION, "rest", "tendons.springs[1](torsion).rest", &ANGLE),
        (
            &TORSION,
            "max_deflection",
            "tendons.springs[1](torsion).max_deflection",
            &ANGLE,
        ),
        (
            &["tendons", "springs", "3"],
            "preload",
            "tendons.springs[3](lift).preload",
            &JOINT_PRELOAD,
        ),
    ];
    for (path, key, field, l) in cases {
        let over = l.hi * 2.0 + 1.0;
        refused_text(&screw_set(path, key, &written(over)), field, &l.expected());
        reads(&screw_set(path, key, &written(l.hi)));
        if l.lo > 0.0 {
            refused_text(
                &screw_set(path, key, &written(l.lo / 2.0)),
                field,
                &l.expected(),
            );
            reads(&screw_set(path, key, &written(l.lo)));
        } else if l.lo < 0.0 && key != "max_deflection" {
            // (a max_deflection not > 0 is the reader's own refusal, before its bound's low end)
            let under = l.lo * 2.0 - 1.0;
            refused_text(&screw_set(path, key, &written(under)), field, &l.expected());
            reads(&screw_set(path, key, &written(l.lo)));
        }
    }
    // a flank angle below 0, refused by its bound
    refused_text(
        &screw_set(&THREAD, "flank_angle", "-0.1"),
        "tendons.joints[0](Nut).flank_angle",
        &FLANK_ANGLE.expected(),
    );
    // on a slide's travel a rest and a travel are lengths: LENGTH, not ANGLE
    let carriage = ["tendons", "springs", "2"];
    let slide_rest = leadscrew(|d| {
        let x = at(d, &carriage);
        *at(x, &["stiffness"]) = j("5");
        *at(x, &["rest"]) = j(&written(LENGTH.hi * 2.0));
    });
    refused_text(
        &slide_rest,
        "tendons.springs[2](damper).rest",
        &LENGTH.expected(),
    );
    refused_text(
        &screw_set(&carriage, "max_deflection", &written(LENGTH.hi * 2.0)),
        "tendons.springs[2](damper).max_deflection",
        &LENGTH.expected(),
    );
    reads(&screw_set(&carriage, "max_deflection", &written(LENGTH.hi)));
}

/// Rung Y.2 (1.15.0): a scene with each of the four contact pairs, gravity
/// off: a lever's tip (a cylinder) on a block's top (a face), a pin (a
/// cylinder) in a bore with a clearance of 0.5 mm, a plunger's nose (an
/// edge, a torus) on a frame's face, and the plunger's end face's point on
/// the block's side face.  Every refusal below breaks one field of it.
const TOUCH: &str = r#"{"involve_scene": 11, "mesh_deflection": 1e-6,
 "friction": [["steel", "brass", 0.3]],
 "bodies": [
  {"name": "Frame", "kind": "fixed",
   "guides": [{"kind": "face", "name": "seat", "point": [0, 0, -0.01], "normal": [0, 0, 1],
               "u": [1, 0, 0], "u0": -0.02, "u1": 0.02, "v0": -0.02, "v1": 0.02},
              {"kind": "bore", "name": "bore", "point": [0.1, 0, 0], "axis": [0, 0, 1],
               "radius": 0.003, "z0": -0.003, "z1": 0.003},
              {"kind": "cylinder", "name": "post", "point": [0, 0.1, 0], "axis": [0, 0, 1],
               "radius": 0.002, "z0": -0.003, "z1": 0.003}]},
  {"name": "Lever", "kind": "hinge", "axis": [0, 1, 0], "mass": 0.1, "material": "steel",
   "guides": [{"kind": "cylinder", "name": "tip", "point": [0.05, 0, 0.004], "axis": [0, 1, 0],
               "radius": 0.004, "z0": -0.005, "z1": 0.005}]},
  {"name": "Block", "kind": "slide", "axis": [1, 0, 0], "mass": 0.2, "material": "brass",
   "position": [0.05, 0, 0],
   "guides": [{"kind": "face", "name": "top", "point": [0, 0, 0], "normal": [0, 0, 1],
               "u": [1, 0, 0], "u0": -0.01, "u1": 0.01, "v0": -0.01, "v1": 0.01},
              {"kind": "face", "name": "side", "point": [0.01, 0, 0], "normal": [1, 0, 0],
               "u": [0, 0, 1], "u0": -0.01, "u1": 0.01, "v0": -0.01, "v1": 0.01}]},
  {"name": "Pin", "kind": "slide", "axis": [1, 0, 0], "mass": 0.01, "position": [0.1, 0, 0],
   "guides": [{"kind": "cylinder", "name": "pin", "point": [0, 0, 0], "axis": [0, 0, 1],
               "radius": 0.0025, "z0": -0.003, "z1": 0.003}]},
  {"name": "Plunger", "kind": "slide", "axis": [0, 0, 1], "mass": 0.01,
   "position": [0, 0, 0.0025],
   "guides": [{"kind": "edge", "name": "nose", "point": [0, 0, 0], "axis": [0, 0, 1],
               "radius_major": 0.001, "radius_minor": 0.0015},
              {"kind": "face", "name": "end", "point": [0.08, 0, 0], "normal": [-1, 0, 0],
               "u": [0, 0, 1], "u0": -0.001, "u1": 0.001, "v0": -0.001, "v1": 0.001}]}
 ],
 "scenario": {"gravity": [0, 0, 0], "duration": 0.1,
  "contacts": [
   {"name": "tip_on_top", "body_a": "Lever", "guide_a": "tip", "body_b": "Block",
    "guide_b": "top", "mu": 0.25},
   {"name": "pin_in_bore", "body_a": "Pin", "guide_a": "pin", "body_b": "Frame",
    "guide_b": "bore", "mu": 0.2},
   {"name": "nose_on_seat", "body_a": "Plunger", "guide_a": "nose", "body_b": "Frame",
    "guide_b": "seat"},
   {"name": "end_on_side", "body_a": "Plunger", "guide_a": "end", "body_b": "Block",
    "guide_b": "side", "mu": 0}]},
 "solver": {"mode": "tendon"},
 "tendons": {"cables": [{"name": "cord", "EA": 2000, "diameter": 0.001, "slack": 0.05,
   "nodes": [{"type": "end", "body": "Frame", "point": [0, 0, 0.3]},
             {"type": "end", "body": "Frame", "point": [0, 0.5, 0.3]}]}]}}"#;

/// [`TOUCH`] edited by `edit`, as text.
fn touch(edit: impl FnOnce(&mut Json)) -> String {
    let mut d = json::loads(TOUCH).unwrap();
    edit(&mut d);
    json::dumps(&d, &DumpOptions::compact())
}

/// The path of [`TOUCH`]'s contact `i`.
fn contact(i: usize) -> [&'static str; 3] {
    const I: [&str; 4] = ["0", "1", "2", "3"];
    ["scenario", "contacts", I[i]]
}

/// [`TOUCH`] with contact `i`'s `key` set to the JSON text `value`.
fn touch_set(i: usize, key: &'static str, value: &'static str) -> String {
    touch(move |d| *at(d, &under(&contact(i), &[key])) = j(value))
}

/// Rung Y.2: the four pairs read, each contact typed as written, its pair
/// found from its guides' kinds and its coefficient its own or, left out,
/// the friction table's for its bodies' materials (0 with none: the nose
/// on the frame, whose two bodies are "default").
#[test]
fn the_four_pairs_pass_with_their_contacts_read() {
    use involve_scene::ContactPair;
    let s = Scene::parse(TOUCH, None).unwrap();
    s.validate().unwrap();
    let got: Vec<(&str, ContactPair, f64)> = s
        .scenario
        .contacts
        .iter()
        .map(|c| {
            (
                c.name.as_str(),
                s.contact_pair(c).unwrap().0,
                s.contact_mu(c),
            )
        })
        .collect();
    assert_eq!(
        got,
        [
            ("tip_on_top", ContactPair::CylinderOnFace, 0.25),
            ("pin_in_bore", ContactPair::CylinderInBore, 0.2),
            ("nose_on_seat", ContactPair::EdgeOnFace, 0.0),
            ("end_on_side", ContactPair::PointOnFace, 0.0)
        ]
    );
    // the tip's mu left out: the table's steel on brass
    let s = Scene::parse(&touch(|d| without(at(d, &contact(0)), "mu")), None).unwrap();
    s.validate().unwrap();
    assert!((s.contact_mu(&s.scenario.contacts[0]) - 0.3).abs() <= 0.0);
    // a pin and a bore both turned a quarter about x, their axes along -y: parallel still
    let q = std::f64::consts::FRAC_PI_4;
    let turned = touch(|d| {
        for b in ["0", "3"] {
            *at(d, &["bodies", b, "quaternion"]) = Json::Array(
                [q.sin(), 0.0, 0.0, q.cos()]
                    .into_iter()
                    .map(Json::Float)
                    .collect(),
            );
        }
    });
    Scene::parse(&turned, None).unwrap().validate().unwrap();
}

/// Rung Y.2's pass line: a contact refused by name, each at its field's
/// path with the words that say why: a pair not in the four (a face's
/// point and an edge in a bore); two guides on one body; a guide missing
/// (not on its body, or a name two patches share) or not the kind its side
/// needs (a bore as `guide_a`, a cylinder as `guide_b`); a body
/// not of the scene; a bore and a cylinder whose axes are not parallel at
/// the pose (as written, and through a body's turn) or whose clearance is
/// not positive (a pin as wide as its bore, and wider); a partial bore; a
/// duplicate name; a `mu` past `MU` or null; a field the format does not
/// list.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "the table of refusals, one row a case, read down"
)]
fn a_contact_is_refused_by_name() {
    use involve_scene::validate::{AXES_PARALLEL, CLEARANCE, MU};
    let at_c = |i: usize, name: &str, k: &str| format!("scenario.contacts[{i}]({name}).{k}");
    // a pair not in the four: each side's kind is one its side takes, but not together
    let four = "one of the four pairs: a point on a face, a cylinder on a face, a cylinder in a \
                bore, an edge on a face";
    let msg = refused_text(
        &touch(|d| {
            *at(d, &under(&contact(1), &["body_a"])) = j("\"Plunger\"");
            *at(d, &under(&contact(1), &["guide_a"])) = j("\"end\"");
        }),
        &at_c(1, "pin_in_bore", "guide_b"),
        four,
    );
    assert!(
        msg.contains("found a face in a bore, a pair not in the four"),
        "{msg}"
    );
    let msg = refused_text(
        &touch(|d| {
            *at(d, &under(&contact(1), &["body_a"])) = j("\"Plunger\"");
            *at(d, &under(&contact(1), &["guide_a"])) = j("\"nose\"");
        }),
        &at_c(1, "pin_in_bore", "guide_b"),
        four,
    );
    assert!(msg.contains("found an edge in a bore"), "{msg}");
    // two guides on one body
    let msg = refused_text(
        &touch(|d| {
            *at(d, &under(&contact(3), &["body_b"])) = j("\"Plunger\"");
        }),
        &at_c(3, "end_on_side", "body_b"),
        "a body other than body_a: a contact's two guides are on two bodies",
    );
    assert!(msg.contains("found \"Plunger\", body_a too"), "{msg}");
    // a body not of the scene, on either side
    for key in ["body_a", "body_b"] {
        refused_text(
            &touch_set(0, key, "\"Nowhere\""),
            &at_c(0, "tip_on_top", key),
            "the name of a body of the scene",
        );
    }
    // a guide missing: not on its body (the guides it has named), or not given
    let msg = refused_text(
        &touch_set(0, "guide_b", "\"bottom\""),
        &at_c(0, "tip_on_top", "guide_b"),
        "the name of a guide on body Block",
    );
    assert!(
        msg.contains("found \"bottom\" (body Block's named guides: top (face), side (face))"),
        "{msg}"
    );
    refused_text(
        &touch_set(0, "guide_a", "\"top\""),
        &at_c(0, "tip_on_top", "guide_a"),
        "the name of a guide on body Lever",
    );
    refused_text(
        &touch(|d| without(at(d, &contact(0)), "guide_a")),
        &at_c(0, "tip_on_top", "guide_a"),
        "a string",
    );
    // a name two patches of the body share
    let msg = refused_text(
        &touch(|d| {
            *at(d, &["bodies", "2", "guides", "1", "name"]) = j("\"top\"");
        }),
        &at_c(0, "tip_on_top", "guide_b"),
        "the name of one guide of its body: a contact's point is found on one patch",
    );
    assert!(msg.contains("the name of 2 guides on body Block"), "{msg}");
    // a guide not the kind its side needs
    let msg = refused_text(
        &touch(|d| {
            *at(d, &under(&contact(1), &["body_a"])) = j("\"Frame\"");
            *at(d, &under(&contact(1), &["guide_a"])) = j("\"bore\"");
            *at(d, &under(&contact(1), &["body_b"])) = j("\"Block\"");
            *at(d, &under(&contact(1), &["guide_b"])) = j("\"top\"");
        }),
        &at_c(1, "pin_in_bore", "guide_a"),
        "a `face` (its `point`), a `cylinder` or an `edge`: the convex side of a contact",
    );
    assert!(msg.contains("found \"bore\", a bore guide"), "{msg}");
    let msg = refused_text(
        &touch(|d| {
            *at(d, &under(&contact(1), &["guide_b"])) = j("\"post\"");
        }),
        &at_c(1, "pin_in_bore", "guide_b"),
        "a `face` or a `bore`: the surface a contact's `guide_a` meets",
    );
    assert!(msg.contains("found \"post\", a cylinder guide"), "{msg}");
    // the bore and its cylinder not parallel: as written, and through the pin's body's turn
    let msg = refused_text(
        &touch(|d| {
            *at(d, &["bodies", "3", "guides", "0", "axis"]) = j("[0, 1e-9, 1]");
        }),
        &at_c(1, "pin_in_bore", "guide_b"),
        &AXES_PARALLEL.expected(),
    );
    assert!(msg.contains("the sine between them 1e-09"), "{msg}");
    let q = std::f64::consts::FRAC_PI_4;
    refused_text(
        &touch(|d| {
            *at(d, &["bodies", "3", "quaternion"]) = Json::Array(
                [q.sin(), 0.0, 0.0, q.cos()]
                    .into_iter()
                    .map(Json::Float)
                    .collect(),
            );
        }),
        &at_c(1, "pin_in_bore", "guide_b"),
        &AXES_PARALLEL.expected(),
    );
    // the clearance not positive: as wide as its bore, and wider; at CLEARANCE's edge it reads
    for r in ["0.003", "0.0035"] {
        let msg = refused_text(
            &touch(|d| {
                *at(d, &["bodies", "3", "guides", "0", "radius"]) = j(r);
            }),
            &at_c(1, "pin_in_bore", "guide_b"),
            &CLEARANCE.expected(),
        );
        assert!(
            msg.contains(&format!("on a cylinder of radius {r} m")),
            "{msg}"
        );
    }
    let edge = touch(|d| {
        *at(d, &["bodies", "0", "guides", "1", "radius"]) =
            Json::Float(0.0025 + 2.0 * CLEARANCE.lo);
    });
    Scene::parse(&edge, None).unwrap().validate().unwrap();
    // a partial bore
    let msg = refused_text(
        &touch(|d| {
            *at(d, &["bodies", "0", "guides", "1", "a1"]) = j("3");
        }),
        &at_c(1, "pin_in_bore", "guide_b"),
        "a full-turn bore (a1 - a0 >= 2 pi)",
    );
    assert!(
        msg.contains("found a bore over 3.0 rad (a0 0.0, a1 3.0)"),
        "{msg}"
    );
    // a duplicate name
    let msg = refused_text(
        &touch_set(2, "name", "\"tip_on_top\""),
        "scenario.contacts[2](tip_on_top).name",
        "a name unique among the contacts",
    );
    assert!(msg.contains("a second time"), "{msg}");
    // mu past MU, below it, and null
    refused_text(
        &touch_set(0, "mu", "-0.1"),
        &at_c(0, "tip_on_top", "mu"),
        &MU.expected(),
    );
    refused_text(
        &touch_set(0, "mu", "1000"),
        &at_c(0, "tip_on_top", "mu"),
        &MU.expected(),
    );
    refused_text(
        &touch_set(0, "mu", "null"),
        &at_c(0, "tip_on_top", "mu"),
        "a value, or the field left out",
    );
    // a field the format does not list, and a contact that is no object
    let msg = refused_text(
        &touch_set(0, "restitution", "0.5"),
        &at_c(0, "tip_on_top", "restitution"),
        "one of contact's fields: name, body_a, guide_a, body_b, guide_b, mu",
    );
    assert!(
        msg.contains("a field the format's contact does not have"),
        "{msg}"
    );
    refused_text(
        &touch(|d| *at(d, &["scenario", "contacts"]) = j("[3]")),
        "scenario.contacts[0]",
        "an object (a contact",
    );
    refused_text(
        &touch(|d| *at(d, &["scenario", "contacts"]) = j("{}")),
        "scenario.contacts",
        "a list of contacts",
    );
}

// -- the laws between two joints (rung Z.2, 1.16.0) --------------------------------------------

/// A motor-turned cam lifting a slide follower and, on a wheel beside it,
/// a pawl over a ratchet's tooth: every law field given between the two
/// laws, the cam's table read as a spline, the tooth's periodic and
/// straight with its friction at the pawl's tip.
const CAMS: &str = r#"{"involve_scene": 12,
 "friction": [["steel", "brass", 0.3]],
 "bodies": [
  {"name": "Frame", "kind": "fixed"},
  {"name": "Cam", "kind": "driven", "axis": [0, 1, 0], "mass": 0.05, "material": "steel"},
  {"name": "Follower", "kind": "slide", "position": [0, 0, 0.03], "axis": [0, 0, 1],
   "mass": 0.05, "material": "brass"},
  {"name": "Wheel", "kind": "hinge", "position": [0.1, 0, 0], "axis": [0, -1, 0], "mass": 0.05},
  {"name": "Pawl", "kind": "hinge", "position": [0.07, 0, 0.02], "axis": [0, -1, 0],
   "mass": 0.01},
  {"name": "Lead", "kind": "screw", "position": [0.4, 0, 0], "axis": [0, 0, 1], "pitch": 0.002,
   "hand": "right", "mass": 0.05}
 ],
 "drives": [{"body": "Cam", "type": "angle", "angle": [[0, 0], [1, 1.5]]}],
 "scenario": {"gravity": [0, 0, -9.81], "duration": 0.1},
 "solver": {"mode": "tendon"},
 "tendons": {"cables": [{"name": "cord", "EA": 2000, "diameter": 0.001, "slack": 0.05,
   "nodes": [{"type": "end", "body": "Frame", "point": [0, 0, 0.3]},
             {"type": "end", "body": "Frame", "point": [0, 0.5, 0.3]}]}],
  "laws": [
   {"name": "lift", "body_a": "Cam", "body_b": "Follower", "sense": ">=", "interp": "spline",
    "profile": [[0, 0], [0.5, 0.002], [1, 0.006], [1.5, 0.01]], "point": [0, 0, 0]},
   {"name": "click", "body_a": "Wheel", "body_b": "Pawl", "sense": ">=", "interp": "linear",
    "period": 0.5, "profile": [[0, 0], [0.45, 0.2], [0.5, 0]], "point": [0.03, 0, 0],
    "mu": 0.2}]}}"#;

/// The path of [`CAMS`]' law `i`.
fn law_at(i: usize) -> [&'static str; 3] {
    const I: [&str; 2] = ["0", "1"];
    ["tendons", "laws", I[i]]
}

/// [`CAMS`] edited by `edit`, as text.
fn cams(edit: impl FnOnce(&mut Json)) -> String {
    let mut d = json::loads(CAMS).unwrap();
    edit(&mut d);
    json::dumps(&d, &DumpOptions::compact())
}

/// [`CAMS`] with law `i`'s `key` set to the JSON text `value`.
fn cams_set(i: usize, key: &'static str, value: &'static str) -> String {
    cams(move |d| *at(d, &under(&law_at(i), &[key])) = j(value))
}

/// Rung Z.2: the two laws read, each typed as written (the cam's spline
/// and point, the tooth's period, its straight reading and its mu), its
/// friction its own or, left out, the table's at its point (the cam's
/// steel on brass) and none without one.
#[test]
fn the_cam_and_the_ratchet_pass_with_their_laws_read() {
    use involve_scene::tendons::{LawInterp, LawSense};
    let s = Scene::parse(CAMS, None).unwrap();
    s.validate().unwrap();
    let t = s.tendons.as_ref().unwrap();
    let got: Vec<_> = t
        .laws
        .iter()
        .map(|l| {
            (
                l.name.as_str(),
                l.body_a.as_str(),
                l.body_b.as_str(),
                l.sense,
                l.interp,
                l.period,
                l.profile.len(),
                s.law_mu(l),
            )
        })
        .collect();
    assert_eq!(
        got,
        [
            (
                "lift",
                "Cam",
                "Follower",
                LawSense::AtLeast,
                LawInterp::Spline,
                None,
                4,
                0.3
            ),
            (
                "click",
                "Wheel",
                "Pawl",
                LawSense::AtLeast,
                LawInterp::Linear,
                Some(0.5),
                3,
                0.2
            )
        ]
    );
    assert!((t.laws[1].span() - 0.5).abs() <= 0.0);
    assert!((LawSense::AtMost.sign() + 1.0).abs() <= 0.0);
    // interp left out is linear; "<=" read; the cam without its point has no friction
    let s = Scene::parse(
        &cams(|d| {
            without(at(d, &law_at(1)), "interp");
            *at(d, &under(&law_at(1), &["sense"])) = j("\"<=\"");
            without(at(d, &law_at(0)), "point");
        }),
        None,
    )
    .unwrap();
    s.validate().unwrap();
    let t = s.tendons.as_ref().unwrap();
    assert_eq!(
        (t.laws[1].interp, t.laws[1].sense),
        (LawInterp::Linear, LawSense::AtMost)
    );
    assert!(s.law_mu(&t.laws[0]).abs() <= 0.0, "no point, no friction");
    // a period that is the span to its one subtraction's rounding: a table from 0.1 to 0.6
    // whose span is 0.5 in doubles only to the last bit (0.7 - 0.2 is 0.49999999999999994)
    let (q0, q1) = (0.2_f64, 0.7_f64);
    let span = q1 - q0;
    let shifted = cams(|d| {
        *at(d, &under(&law_at(1), &["profile"])) = j(&format!(
            "[[{}, 0], [{}, 0.2], [{}, 0]]",
            written(q0),
            written(q0 + 0.45),
            written(q1)
        ));
        *at(d, &under(&law_at(1), &["period"])) = j(&written(0.5));
    });
    assert!(
        (span - 0.5).abs() > 0.0,
        "the case is one whose span rounds"
    );
    Scene::parse(&shifted, None).unwrap().validate().unwrap();
}

/// Rung Z.2's pass line: a law refused by name, each at its field's path
/// with the words that say why: fewer than two rows; `q_a` not strictly
/// increasing; a period that is not the span; unequal ends under a period;
/// a fixed body; a and b the same body; both coordinates given by drives;
/// a `mu` without a `point`; an unknown `sense` or `interp`.  And beside
/// them: a screw, a body not of the scene, a sense left
/// out, a row of three numbers, a profile that is no list, a name twice and
/// a field the format does not list.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "the table of refusals, one row a case, read down"
)]
fn a_law_is_refused_by_name() {
    let at_l = |i: usize, name: &str, k: &str| format!("tendons.laws[{i}]({name}).{k}");
    // fewer than two rows: one, and none
    let msg = refused_text(
        &cams_set(0, "profile", "[[0, 0]]"),
        &at_l(0, "lift", "profile"),
        "a table of two rows or more",
    );
    assert!(msg.contains("found 1 row(s)"), "{msg}");
    refused_text(
        &cams_set(0, "profile", "[]"),
        &at_l(0, "lift", "profile"),
        "a table of two rows or more",
    );
    // q_a not strictly increasing: a q_a twice (a drop), and a q_a falling, named at its row
    let msg = refused_text(
        &cams_set(
            0,
            "profile",
            "[[0, 0], [0.5, 0.002], [0.5, 0.006], [1.5, 0.01]]",
        ),
        "tendons.laws[0](lift).profile[2][0]",
        "q_a strictly increasing down the table",
    );
    assert!(msg.contains("q_a 0.5 after the row before's 0.5"), "{msg}");
    refused_text(
        &cams_set(0, "profile", "[[0, 0], [0.5, 0.002], [0.4, 0.006]]"),
        "tendons.laws[0](lift).profile[2][0]",
        "q_a strictly increasing",
    );
    // a period that is not the span: longer, shorter, and two ulps off a span that is exact (one
    // is within the subtraction's rounding the rule allows, EPSILON times the larger end)
    let msg = refused_text(
        &cams_set(1, "period", "0.6"),
        &at_l(1, "click", "period"),
        "a period that is the table's span",
    );
    assert!(
        msg.contains("where the table's span is 0.5 (0 to 0.5)"),
        "{msg}"
    );
    refused_text(
        &cams_set(1, "period", "0.25"),
        &at_l(1, "click", "period"),
        "a period that is the table's span",
    );
    let next = written(f64::from_bits(0.5_f64.to_bits() + 2));
    refused_text(
        &cams(|d| *at(d, &under(&law_at(1), &["period"])) = j(&next)),
        &at_l(1, "click", "period"),
        "a period that is the table's span",
    );
    // unequal ends under a period, named at the last row's f
    let msg = refused_text(
        &cams_set(1, "profile", "[[0, 0], [0.45, 0.2], [0.5, 0.01]]"),
        "tendons.laws[1](click).profile[2][1]",
        "a periodic table that closes, its last row's f its first's",
    );
    assert!(
        msg.contains("f 0.01 at the last row, where the first's is 0"),
        "{msg}"
    );
    // the same table without its period is read: the ends need not meet
    Scene::parse(
        &cams(|d| {
            *at(d, &under(&law_at(1), &["profile"])) = j("[[0, 0], [0.45, 0.2], [0.5, 0.01]]");
            without(at(d, &law_at(1)), "period");
        }),
        None,
    )
    .unwrap()
    .validate()
    .unwrap();
    // a fixed body, either side; a screw; a body the scene does not have (a free body is
    // refused by the tendon mode's own rule before any law is read)
    let body = "the name of a body with one joint coordinate (a hinge, a driven hinge or a slide)";
    let msg = refused_text(
        &cams_set(0, "body_a", "\"Frame\""),
        &at_l(0, "lift", "body_a"),
        body,
    );
    assert!(
        msg.contains("\"Frame\", fixed (it has no joint coordinate)"),
        "{msg}"
    );
    refused_text(
        &cams_set(0, "body_b", "\"Frame\""),
        &at_l(0, "lift", "body_b"),
        "fixed (it has no joint coordinate)",
    );
    refused_text(
        &cams_set(0, "body_b", "\"Lead\""),
        &at_l(0, "lift", "body_b"),
        "a screw",
    );
    refused_text(
        &cams_set(0, "body_a", "\"Nowhere\""),
        &at_l(0, "lift", "body_a"),
        body,
    );
    // a and b the same body
    refused_text(
        &cams_set(0, "body_b", "\"Cam\""),
        &at_l(0, "lift", "body_b"),
        "a body other than body_a (a law is between two bodies' coordinates)",
    );
    // both coordinates given by drives: the cam's angle table and a velocity on the follower;
    // the follower alone given (the cam free) is read
    let both = cams(|d| {
        let Json::Array(drives) = at(d, &["drives"]) else {
            panic!("a list of drives")
        };
        drives.push(j(
            r#"{"body": "Follower", "type": "velocity", "velocity": 0.01}"#,
        ));
    });
    let msg = refused_text(
        &both,
        &at_l(0, "lift", "body_b"),
        "at most one of the two coordinates given by a drive",
    );
    assert!(
        msg.contains("\"Follower\", whose coordinate a drive gives, as it gives body_a Cam's"),
        "{msg}"
    );
    Scene::parse(
        &cams(|d| {
            *at(d, &["drives"]) =
                j(r#"[{"body": "Follower", "type": "velocity", "velocity": 0.01}]"#);
            *at(d, &["bodies", "1", "kind"]) = j("\"hinge\"");
        }),
        None,
    )
    .unwrap()
    .validate()
    .unwrap();
    // a mu without a point
    let msg = refused_text(
        &cams(|d| without(at(d, &law_at(1)), "point")),
        &at_l(1, "click", "mu"),
        "a mu beside a point on body_b",
    );
    assert!(msg.contains("0.2 without a point"), "{msg}");
    // an unknown sense: "both" (a two-sided law is two entries), ">" and left out
    let sense = "the law's sense, \">=\" or \"<=\" (a two-sided law is two entries)";
    refused_text(
        &cams_set(0, "sense", "\"both\""),
        &at_l(0, "lift", "sense"),
        sense,
    );
    refused_text(
        &cams_set(0, "sense", "\">\""),
        &at_l(0, "lift", "sense"),
        sense,
    );
    refused_text(
        &cams(|d| without(at(d, &law_at(0)), "sense")),
        &at_l(0, "lift", "sense"),
        sense,
    );
    // an unknown interp, and null
    let interp = "how the table is read between rows, \"linear\" or \"spline\"";
    refused_text(
        &cams_set(0, "interp", "\"cubic\""),
        &at_l(0, "lift", "interp"),
        interp,
    );
    refused_text(
        &cams_set(0, "interp", "null"),
        &at_l(0, "lift", "interp"),
        "null",
    );
    // a row of three numbers, a row that is no list, a profile that is no list
    refused_text(
        &cams_set(0, "profile", "[[0, 0, 0], [1, 0.01, 0]]"),
        "tendons.laws[0](lift).profile[0]",
        "a row [q_a, f]: two numbers",
    );
    refused_text(
        &cams_set(0, "profile", "[[0, 0], 1]"),
        "tendons.laws[0](lift).profile[1]",
        "a row [q_a, f]: two numbers",
    );
    refused_text(
        &cams_set(0, "profile", "{\"0\": 0}"),
        &at_l(0, "lift", "profile"),
        "a list of rows [q_a, f], two or more",
    );
    // a name twice; a field the format does not list
    refused_text(
        &cams_set(1, "name", "\"lift\""),
        &at_l(1, "lift", "name"),
        "a name unique among the laws",
    );
    refused_text(
        &cams_set(0, "teeth", "12"),
        &at_l(0, "lift", "teeth"),
        "one of law's fields: name, body_a, body_b, profile, sense, period, interp, point, mu",
    );
}

/// Rung Z.2: a law's numbers held to their bounds (rule 3), each named at
/// its field: the rows to `LAW_ROWS` (its upper edge read, one past it
/// refused), each `q_a` by `body_a`'s joint (`ANGLE` on the cam's hinge,
/// `LENGTH` on a slide) and each `f` by `body_b`'s, the `point` to `LENGTH`
/// and the `mu` to `MU`.
#[test]
fn a_laws_numbers_are_held_to_their_bounds() {
    use involve_scene::validate::{ANGLE, LAW_ROWS, LENGTH, MU};
    // a table of n rows on the cam, q_a 1e-3 apart and f flat (inside every bound)
    let rows = |n: usize| {
        let text: Vec<String> = (0..n)
            .map(|k| {
                format!(
                    "[{}, 0]",
                    written(f64::from(u32::try_from(k).unwrap()) * 1e-3)
                )
            })
            .collect();
        format!("[{}]", text.join(", "))
    };
    let edge = f64_to_usize(LAW_ROWS.hi);
    let at_edge = cams(|d| *at(d, &under(&law_at(0), &["profile"])) = j(&rows(edge)));
    Scene::parse(&at_edge, None).unwrap().validate().unwrap();
    let past = cams(|d| *at(d, &under(&law_at(0), &["profile"])) = j(&rows(edge + 1)));
    let msg = refused_text(&past, "tendons.laws[0](lift).profile", &LAW_ROWS.expected());
    assert!(msg.contains(&format!("found {} rows", edge + 1)), "{msg}");
    // q_a on the cam's hinge: ANGLE; f on the follower's slide: LENGTH
    let past_angle = written(ANGLE.hi * 2.0);
    refused_text(
        &cams(|d| {
            *at(d, &under(&law_at(0), &["profile"])) =
                j(&format!("[[0, 0], [{past_angle}, 0.01]]"));
        }),
        "tendons.laws[0](lift).profile[1][0]",
        &ANGLE.expected(),
    );
    let past_length = written(LENGTH.hi * 2.0);
    refused_text(
        &cams(|d| {
            *at(d, &under(&law_at(0), &["profile"])) = j(&format!("[[0, 0], [1, {past_length}]]"));
        }),
        "tendons.laws[0](lift).profile[1][1]",
        &LENGTH.expected(),
    );
    // the pawl's f on a hinge: ANGLE
    refused_text(
        &cams(|d| {
            *at(d, &under(&law_at(1), &["profile"])) =
                j(&format!("[[0, 0], [0.45, {past_angle}], [0.5, 0]]"));
        }),
        "tendons.laws[1](click).profile[1][1]",
        &ANGLE.expected(),
    );
    // the point and the mu
    let far = written(LENGTH.hi * 2.0);
    refused_text(
        &cams(|d| *at(d, &under(&law_at(1), &["point"])) = j(&format!("[{far}, 0, 0]"))),
        "tendons.laws[1](click).point[0]",
        &LENGTH.expected(),
    );
    refused_text(
        &cams(|d| *at(d, &under(&law_at(1), &["mu"])) = j(&written(MU.hi * 2.0))),
        "tendons.laws[1](click).mu",
        &MU.expected(),
    );
    refused_text(
        &cams_set(1, "mu", "-0.1"),
        "tendons.laws[1](click).mu",
        &MU.expected(),
    );
}

/// A bound's count as a length (`LAW_ROWS`' 1024), exact: a small whole
/// number.
fn f64_to_usize(x: f64) -> usize {
    (0..=1 << 20)
        .find(|n| f64::from(u32::try_from(*n).unwrap()) >= x)
        .unwrap()
}

// -- a joint's pin (rung AA.2, 1.17.0) ------------------------------------------------------------

/// A two-link printed arm to break (rung AA.2): `Shoulder`, a hinge on the
/// world, its entry giving a `pin_radius` and a `pin` of the same radius
/// with all four fields; `Elbow`, a hinge carried by the shoulder, its
/// `pin` alone; a `Carriage` on a slide with a `pin` (a slide's normal
/// load); a lead screw `Lead` with an entry (a drag) and no pin, and the
/// fixed `Frame` with an entry of its own and no pin, for the refusals to
/// name (a `free` body is the Frame's kind edited: the tendon mode's rules
/// refuse one, after the reader's refusal of its pin).
const ARM: &str = r#"{"involve_scene": 13,
 "bodies": [
  {"name": "Frame", "kind": "fixed"},
  {"name": "Shoulder", "kind": "hinge", "axis": [0, 1, 0], "mass": 0.05,
   "com": [0.05, 0, 0], "material": "pla"},
  {"name": "Elbow", "kind": "hinge", "parent": "Shoulder", "position": [0.1, 0, 0],
   "axis": [0, 1, 0], "mass": 0.03, "com": [0.05, 0, 0], "material": "pla"},
  {"name": "Carriage", "kind": "slide", "position": [0, 0.2, 0], "axis": [1, 0, 0],
   "mass": 0.02},
  {"name": "Lead", "kind": "screw", "position": [0.4, 0, 0], "axis": [0, 0, 1], "pitch": 0.002,
   "hand": "right", "mass": 0.05}
 ],
 "scenario": {"gravity": [0, 0, -9.81], "duration": 0.1},
 "solver": {"mode": "tendon"},
 "tendons": {"cables": [{"name": "cord", "EA": 2000, "diameter": 0.001, "slack": 0.05,
   "nodes": [{"type": "end", "body": "Frame", "point": [0, 0, 0.3]},
             {"type": "end", "body": "Elbow", "point": [0.1, 0, 0]}]}],
  "joints": [
   {"body": "Shoulder", "pin_radius": 0.0015,
    "pin": {"radius": 0.0015, "material": "steel", "break_load": 400, "safety_factor": 2}},
   {"body": "Elbow", "pin": {"radius": 0.001, "material": "brass", "break_load": 150}},
   {"body": "Carriage", "pin": {"radius": 0.002}},
   {"body": "Lead", "drag": 0.001},
   {"body": "Frame", "drag": 0}]}}"#;

/// The path of [`ARM`]'s joint entry `i` (0 Shoulder, 1 Elbow, 2 Carriage,
/// 3 Lead, 4 Frame).
fn arm_joint(i: usize) -> [&'static str; 3] {
    const I: [&str; 5] = ["0", "1", "2", "3", "4"];
    ["tendons", "joints", I[i]]
}

/// [`ARM`] edited by `edit`, as text.
fn arm(edit: impl FnOnce(&mut Json)) -> String {
    let mut d = json::loads(ARM).unwrap();
    edit(&mut d);
    json::dumps(&d, &DumpOptions::compact())
}

/// [`ARM`] with joint `i`'s `key` (a path under the entry) set to the JSON
/// text `value`.
fn arm_set(i: usize, key: &[&'static str], value: &str) -> String {
    let path = under(&arm_joint(i), key);
    let v = j(value);
    arm(move |d| *at(d, &path) = v)
}

/// Rung AA.2: the arm reads and passes the rules, each joint's pin typed as
/// written (the shoulder's four fields and its pin radius, the elbow's
/// defaulted safety factor, the carriage's radius alone), each hinge's
/// friction radius its `pin_radius` or its pin's.
#[test]
fn the_pinned_arm_passes_with_its_pins_read() {
    use involve_scene::tendons::JointPin;
    let s = Scene::parse(ARM, None).unwrap();
    s.validate().unwrap();
    let t = s.tendons.as_ref().unwrap();
    let got: Vec<_> = t
        .joints
        .iter()
        .map(|x| {
            (
                x.body.as_str(),
                x.pin_radius,
                x.pin.clone(),
                x.friction_pin_radius(),
            )
        })
        .collect();
    let pin = |radius: f64, material: Option<&str>, break_load: Option<f64>, sf: f64| JointPin {
        radius,
        material: material.map(str::to_string),
        break_load,
        safety_factor: sf,
    };
    assert_eq!(
        got,
        [
            (
                "Shoulder",
                Some(0.0015),
                Some(pin(0.0015, Some("steel"), Some(400.0), 2.0)),
                Some(0.0015)
            ),
            (
                "Elbow",
                None,
                Some(pin(0.001, Some("brass"), Some(150.0), 1.0)),
                Some(0.001)
            ),
            (
                "Carriage",
                None,
                Some(pin(0.002, None, None, 1.0)),
                Some(0.002)
            ),
            ("Lead", None, None, None),
            ("Frame", None, None, None),
        ]
    );
    // a driven hinge takes a pin radius; a safety factor of exactly 1 is taken
    let mut d = json::loads(ARM).unwrap();
    *at(&mut d, &["bodies", "1", "kind"]) = j("\"driven\"");
    *at(&mut d, &["drives"]) =
        j(r#"[{"body": "Shoulder", "type": "angle", "angle": [[0, 0], [1, 1]]}]"#);
    *at(&mut d, &under(&arm_joint(0), &["pin", "safety_factor"])) = j("1");
    let t = json::dumps(&d, &DumpOptions::compact());
    Scene::parse(&t, None).unwrap().validate().unwrap();
}

/// Rung AA.2's pass line: a joint's pin refused by name, each at its
/// field's path with the words that say why: a pin radius at or below 0
/// (`pin_radius` and the pin's `radius`), a `break_load` at or below 0, a
/// `safety_factor` below 1, a pin on a body with no joint (a `fixed` body,
/// a `free` one).  And beside them: a pin on a screw, a `pin_radius` on a
/// slide and on a fixed body, the two radii unequal, the pin's `radius`
/// left out, a field the pin does not list (`pin_friction`'s `mu`), a pin
/// that is no object, and null for either.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "the table of refusals, one row a case, read down"
)]
fn a_joint_pin_is_refused_by_name() {
    // a pin radius at or below 0: pin_radius, then the pin's radius
    for v in ["0", "-0.001", "0.0"] {
        refused_text(
            &arm_set(0, &["pin_radius"], v),
            "tendons.joints[0](Shoulder).pin_radius",
            "a pin radius > 0 (m)",
        );
        refused_text(
            &arm_set(1, &["pin", "radius"], v),
            "tendons.joints[1](Elbow).pin.radius",
            "a pin radius > 0 (m)",
        );
    }
    // a break_load at or below 0
    for v in ["0", "-5"] {
        refused_text(
            &arm_set(0, &["pin", "break_load"], v),
            "tendons.joints[0](Shoulder).pin.break_load",
            "a breaking load > 0 (N)",
        );
    }
    // a safety_factor below 1 (0.5, 0.999, 0, negative)
    for v in ["0.5", "0.999", "0", "-2"] {
        let msg = refused_text(
            &arm_set(0, &["pin", "safety_factor"], v),
            "tendons.joints[0](Shoulder).pin.safety_factor",
            "a safety factor >= 1",
        );
        assert!(msg.contains("past the load it breaks at"), "{msg}");
    }
    // a pin on a body with no joint: the fixed Frame, and the Frame made free
    let msg = refused_text(
        &arm_set(4, &["pin"], r#"{"radius": 0.001}"#),
        "tendons.joints[4](Frame).pin",
        "a fixed or free body has no joint",
    );
    assert!(msg.contains("a pin on body Frame, a fixed body"), "{msg}");
    let msg = refused_text(
        &arm(|d| {
            *at(d, &["bodies", "0", "kind"]) = j("\"free\"");
            *at(d, &under(&arm_joint(4), &["pin"])) = j(r#"{"radius": 0.001}"#);
        }),
        "tendons.joints[4](Frame).pin",
        "a fixed or free body has no joint",
    );
    assert!(msg.contains("a pin on body Frame, a free body"), "{msg}");
    // a pin on a screw
    let msg = refused_text(
        &arm_set(3, &["pin"], r#"{"radius": 0.001}"#),
        "tendons.joints[3](Lead).pin",
        "a screw's reaction is neither",
    );
    assert!(msg.contains("a screw body"), "{msg}");
    // a pin_radius on a body that is not a hinge: the slide, the fixed body, the screw
    for (i, name, kind) in [
        (2, "Carriage", "slide"),
        (4, "Frame", "fixed"),
        (3, "Lead", "screw"),
    ] {
        let msg = refused_text(
            &arm_set(i, &["pin_radius"], "0.001"),
            &format!("tendons.joints[{i}]({name}).pin_radius"),
            "no pin_radius: a hinge's",
        );
        assert!(
            msg.contains(&format!("on body {name}, a {kind} body")),
            "{msg}"
        );
    }
    // the two radii unequal: one pin
    let msg = refused_text(
        &arm_set(0, &["pin_radius"], "0.002"),
        "tendons.joints[0](Shoulder).pin_radius",
        "the pin's radius once",
    );
    assert!(
        msg.contains("0.002, beside the pin's radius 0.0015"),
        "{msg}"
    );
    // the pin's radius left out
    refused_text(
        &arm(|d| without(at(d, &under(&arm_joint(1), &["pin"])), "radius")),
        "tendons.joints[1](Elbow).pin.radius",
        "a number",
    );
    // a field the pin does not list: pin_friction's (rung Q.7) mu inside the pin
    let msg = refused_text(
        &arm_set(2, &["pin", "mu"], "0.3"),
        "tendons.joints[2](Carriage).pin.mu",
        "radius",
    );
    assert!(msg.contains("safety_factor"), "{msg}");
    // a pin that is no object; null for either
    refused_text(
        &arm_set(2, &["pin"], "0.002"),
        "tendons.joints[2](Carriage).pin",
        "an object (a pin {radius, material, break_load, safety_factor})",
    );
    refused_text(
        &arm_set(2, &["pin"], "null"),
        "tendons.joints[2](Carriage).pin",
        "a value, or the field left out",
    );
    refused_text(
        &arm_set(0, &["pin_radius"], "null"),
        "tendons.joints[0](Shoulder).pin_radius",
        "a value, or the field left out",
    );
    // a material that is no string
    refused_text(
        &arm_set(0, &["pin", "material"], "3"),
        "tendons.joints[0](Shoulder).pin.material",
        "a string",
    );
}

/// Rule 3 for a joint's pin (rung AA.2): each radius held to `RADIUS`, the
/// `break_load` to `BREAK_LOAD` and the `safety_factor` to `SAFETY_FACTOR`, at
/// the edge taken and past it refused.
#[test]
fn a_joint_pins_numbers_are_held_to_their_bounds() {
    use involve_scene::validate::{BREAK_LOAD, RADIUS, SAFETY_FACTOR};
    let edge = written(RADIUS.hi);
    let past = written(RADIUS.hi * 2.0);
    // pin_radius alone on the shoulder (its pin taken off, so the two radii do not meet)
    let lone = |v: &str| {
        let v = j(v);
        arm(move |d| {
            without(at(d, &arm_joint(0)), "pin");
            *at(d, &under(&arm_joint(0), &["pin_radius"])) = v;
        })
    };
    Scene::parse(&lone(&edge), None)
        .unwrap()
        .validate()
        .unwrap();
    refused_text(
        &lone(&past),
        "tendons.joints[0](Shoulder).pin_radius",
        &RADIUS.expected(),
    );
    // under RADIUS' low edge (1e-6 m): > 0, refused by the bound
    refused_text(
        &lone(&written(RADIUS.lo / 2.0)),
        "tendons.joints[0](Shoulder).pin_radius",
        &RADIUS.expected(),
    );
    Scene::parse(&arm_set(1, &["pin", "radius"], &edge), None)
        .unwrap()
        .validate()
        .unwrap();
    refused_text(
        &arm_set(1, &["pin", "radius"], &past),
        "tendons.joints[1](Elbow).pin.radius",
        &RADIUS.expected(),
    );
    Scene::parse(
        &arm_set(1, &["pin", "break_load"], &written(BREAK_LOAD.hi)),
        None,
    )
    .unwrap()
    .validate()
    .unwrap();
    refused_text(
        &arm_set(1, &["pin", "break_load"], &written(BREAK_LOAD.hi * 2.0)),
        "tendons.joints[1](Elbow).pin.break_load",
        &BREAK_LOAD.expected(),
    );
    Scene::parse(
        &arm_set(0, &["pin", "safety_factor"], &written(SAFETY_FACTOR.hi)),
        None,
    )
    .unwrap()
    .validate()
    .unwrap();
    refused_text(
        &arm_set(
            0,
            &["pin", "safety_factor"],
            &written(SAFETY_FACTOR.hi * 2.0),
        ),
        "tendons.joints[0](Shoulder).pin.safety_factor",
        &SAFETY_FACTOR.expected(),
    );
}

// -- a belt (rung AB.2, 1.18.0) -------------------------------------------------------------------

/// A belt to break (rung AB.2): `belt`, a closed cord round a toothed wrap
/// on the hinge `Small`, a via on the frame and a plain wrap on the hinge
/// `Large`, laid at a pretension; and `cord`, an open cord from an end over
/// a wrap given `teeth: false` and a via to a drum on `Large`, for the
/// refusals of `teeth` on an end, a via and a drum to name.  The file is
/// one of `fuzz/src/lib.rs`'s `scene_mutate` seeds too (rung AB.2), so an
/// edit reaches the belt's reader from a scene that passes it.
const BELT: &str = include_str!("fixtures/belt_scene.json");

/// The path of [`BELT`]'s cord `c` (0 the belt, 1 the open cord).
fn belt_cord(c: usize) -> [&'static str; 2] {
    const C: [&str; 2] = ["0", "1"];
    ["cords", C[c]]
}

/// [`BELT`] edited by `edit`, as text.
fn belt(edit: impl FnOnce(&mut Json)) -> String {
    let mut d = json::loads(BELT).unwrap();
    edit(&mut d);
    json::dumps(&d, &DumpOptions::compact())
}

/// [`BELT`] with cord `c`'s `key` (a path under the cord) set to the JSON
/// text `value`.
fn belt_set(c: usize, key: &[&'static str], value: &str) -> String {
    let path = under(&belt_cord(c), key);
    let v = j(value);
    belt(move |d| *at(d, &path) = v)
}

/// Rung AB.2: the belt reads and passes the rules, typed as written (the
/// belt closed, its first wrap toothed; the open cord open, its wrap's
/// `teeth: false` read as given, every other node untoothed); a closed
/// cord laid at `"slack": 0`, at a pretension of 0, and at a pretension
/// given for each of its three segments (one for each node) passes too.
#[test]
fn the_belt_passes_with_its_fields_read() {
    let s = Scene::parse(BELT, None).unwrap();
    s.validate().unwrap();
    let t = s.tendons.as_ref().unwrap();
    let got: Vec<(bool, Vec<bool>)> = t
        .cables
        .iter()
        .map(|c| (c.closed, c.nodes.iter().map(|n| n.teeth).collect()))
        .collect();
    assert_eq!(
        got,
        [
            (true, vec![true, false, false]),
            (false, vec![false, false, false, false])
        ]
    );
    let passes = |text: &str| {
        Scene::parse(text, None)
            .unwrap_or_else(|e| panic!("{e}"))
            .validate()
            .unwrap_or_else(|e| panic!("{e}"));
    };
    passes(&belt(|d| {
        without(at(d, &belt_cord(0)), "pretension");
        *at(d, &under(&belt_cord(0), &["slack"])) = j("0");
    }));
    passes(&belt_set(0, &["pretension"], "0"));
    passes(&belt_set(0, &["pretension"], "[10, 9.5, 10]"));
    // `closed: false` is an open cord: the cord's own closed given false reads
    passes(&belt_set(1, &["closed"], "false"));
}

/// Rung AB.2's pass line: a closed cord refused by name, each at its
/// field's path with the words that say why: with an `end` node, with a
/// `drum`, with fewer than two nodes, with neither `pretension` nor
/// `slack` in the document (null is neither), and with a twist, a runner or
/// a `bears_on`, and named by another cord's `bears_on`; and `teeth` on a
/// via, an end or a drum (false or true), with `closed` and `teeth` given
/// as no boolean or null, and a per-segment pretension that counts an open
/// route's segments.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "the table of refusals, one row a case, read down"
)]
fn a_closed_cord_is_refused_by_name() {
    const CLOSED_TYPES: &str = "'via' or 'wrap' on a closed cord";
    // an end or a drum on a closed cord: at the node's type, first, last and between
    for (k, body, t) in [
        ("0", "Small", "end"),
        ("2", "Large", "end"),
        ("1", "Frame", "drum"),
        ("2", "Large", "drum"),
    ] {
        let msg = refused_text(
            &belt_set(0, &["nodes", k, "type"], &format!("\"{t}\"")),
            &format!("cords[0](belt).nodes[{k}]({body}).type"),
            CLOSED_TYPES,
        );
        assert!(msg.contains(&format!("{t:?} on a closed cord")), "{msg}");
        assert!(msg.contains("a closed cord has no ends"), "{msg}");
    }
    // a runner on a closed cord: at its type, in the sleeve's words
    let msg = refused_text(
        &belt_set(0, &["nodes", "1", "type"], "\"runner\""),
        "cords[0](belt).nodes[1](Frame).type",
        CLOSED_TYPES,
    );
    assert!(
        msg.contains("a runner is a point of a twisted sleeve"),
        "{msg}"
    );
    // fewer than two nodes: one, none
    for nodes in [
        r#"[{"type": "wrap", "body": "Small", "point": [0, 0, 0], "axis": [0, 1, 0],
             "radius": 0.01}]"#,
        "[]",
    ] {
        refused_text(
            &belt_set(0, &["nodes"], nodes),
            "cords[0](belt).nodes",
            "a closed cord's route of at least two nodes",
        );
    }
    // neither pretension nor slack: left out, or null (neither is given)
    for edit in [
        (|d: &mut Json| without(at(d, &belt_cord(0)), "pretension")) as fn(&mut Json),
        |d| *at(d, &under(&belt_cord(0), &["pretension"])) = Json::Null,
        |d| {
            *at(d, &under(&belt_cord(0), &["pretension"])) = Json::Null;
            *at(d, &under(&belt_cord(0), &["slack"])) = Json::Null;
        },
    ] {
        let msg = refused_text(
            &belt(edit),
            "cords[0](belt).closed",
            "a closed cord laid at a `pretension` (N) or a `slack` (m)",
        );
        assert!(msg.contains("`\"slack\": 0`"), "{msg}");
        assert!(
            msg.contains("a closed cord with neither pretension nor slack"),
            "{msg}"
        );
    }
    // a twist and a node's bears_on on a closed cord: at the field
    let msg = refused_text(
        &belt_set(
            0,
            &["nodes", "1", "twist"],
            r#"{"radius": 0.01, "axis": [0, 0, 1], "turns": 1}"#,
        ),
        "cords[0](belt).nodes[1](Frame).twist",
        "no `twist` on a closed cord",
    );
    assert!(msg.contains("on a closed cord"), "{msg}");
    refused_text(
        &belt_set(
            0,
            &["nodes", "2", "bears_on"],
            r#"[{"cable": "cord", "node": 1}]"#,
        ),
        "cords[0](belt).nodes[2](Large).bears_on",
        "no `bears_on` on a closed cord",
    );
    // named by another cord's bears_on: the sleeve's strings made a closed loop of three
    // nodes on the core, laid at its length; the sleeve's first twist bears on its node 1
    let text = sheath(|d| {
        let strings = ["tendons", "cables", "1"];
        *at(d, &under(&strings, &["closed"])) = Json::Bool(true);
        *at(d, &under(&strings, &["slack"])) = j("0");
        *at(d, &under(&strings, &["nodes"])) = j(r#"[
            {"type": "via", "body": "Core", "point": [0, 0, 0.02]},
            {"type": "via", "body": "Core", "point": [0, 0, 0.05]},
            {"type": "wrap", "body": "Core", "point": [0, 0, 0.2], "axis": [0, 1, 0],
             "radius": 0.005}]"#);
    });
    let msg = refused_text(
        &text,
        "tendons.cables[0](sleeve).nodes[0](Core).twist.bears_on[0].cable",
        "no `bears_on` on a closed cord",
    );
    assert!(msg.contains("\"strings\", a closed cord"), "{msg}");
    // teeth on a via, an end and a drum, true or false: at the node's teeth
    for (c, k, body, t) in [
        (0, "1", "Frame", "via"),
        (1, "0", "Frame", "end"),
        (1, "2", "Frame", "via"),
        (1, "3", "Large", "drum"),
    ] {
        for v in ["true", "false"] {
            let name = ["belt", "cord"][c];
            let msg = refused_text(
                &belt_set(c, &["nodes", k, "teeth"], v),
                &format!("cords[{c}]({name}).nodes[{k}]({body}).teeth"),
                "`teeth` on a 'wrap' only",
            );
            assert!(msg.contains(&format!("{v}, on a")), "{msg}");
            assert!(msg.contains(&format!("{t:?}")), "{msg}");
        }
    }
    // closed and teeth as no boolean, and null
    for v in ["1", "\"yes\"", "[true]"] {
        refused_text(
            &belt_set(0, &["closed"], v),
            "cords[0](belt).closed",
            "true or false",
        );
        refused_text(
            &belt_set(0, &["nodes", "0", "teeth"], v),
            "cords[0](belt).nodes[0](Small).teeth",
            "true or false",
        );
    }
    refused_text(
        &belt_set(0, &["closed"], "null"),
        "cords[0](belt).closed",
        "the field left out for its default",
    );
    refused_text(
        &belt_set(0, &["nodes", "0", "teeth"], "null"),
        "cords[0](belt).nodes[0](Small).teeth",
        "the field left out for its default",
    );
    // a pretension for each segment counts the closed route's segments, one for each node
    refused_text(
        &belt_set(0, &["pretension"], "[10, 10]"),
        "cords[0](belt).pretension",
        "a tension for each of the route's 3 segments",
    );
}

// -- the joints of more than one coordinate (rung AC.2, 1.19.0) ---------------------------------

/// A universal on the world under two angle tables, a ball on it, a
/// cylindrical shaft driven along its travel, a hinged lid beside them, and
/// a free part on a cord: every kind and field of rung AC.2, as given.
const JOINTS: &str = include_str!("fixtures/joints_scene.json");

/// The bodies' paths in [`JOINTS`]: the universal, the ball, the shaft,
/// the lid (a hinge) and the free part.
const CROSS: [&str; 2] = ["bodies", "1"];
const SOCKET: [&str; 2] = ["bodies", "2"];
const SHAFT: [&str; 2] = ["bodies", "3"];
const LID: [&str; 2] = ["bodies", "4"];
const PART: [&str; 2] = ["bodies", "5"];

/// [`JOINTS`] edited by `edit`, as text.
fn joints(edit: impl FnOnce(&mut Json)) -> String {
    let mut d = json::loads(JOINTS).unwrap();
    edit(&mut d);
    json::dumps(&d, &DumpOptions::compact())
}

/// [`JOINTS`]'s old written form (rung AN.6: the fixture is version 19
/// since `involve migrate` rewrote it, and version 19 has one mode and no
/// particle field, refusing `density` and `solver.mode` by name as it
/// reads), edited by `edit`, as text: what the old reader read of the
/// fixture at 1.27.0, `tendons` its section and `solver.mode` the tendon
/// mode's, for the refusals and reads of the old reader's particle solver
/// (a mass from a density, a joint of more than one coordinate with no
/// `tendons` section, the particle solver's free body).
fn old_joints(edit: impl FnOnce(&mut Json)) -> String {
    let mut d = common::old_doc(&json::loads(JOINTS).unwrap());
    edit(&mut d);
    json::dumps(&d, &DumpOptions::compact())
}

/// [`JOINTS`] with `key` under `path` set to the JSON text `value`.
fn joints_set(path: &[&str], key: &str, value: &str) -> String {
    joints(|d| *at(d, &under(path, &[key])) = j(value))
}

/// Rung AC.2: the scene reads, each kind typed with its fields and its
/// coordinates, each drive with the coordinate it names; written, it is
/// the joint's version and reads back as itself.
#[test]
fn the_joints_of_more_than_one_coordinate_pass_read_typed() {
    use involve_scene::Kind;
    let s = Scene::parse(JOINTS, None).unwrap();
    s.validate().unwrap();
    let got: Vec<_> = s
        .bodies
        .iter()
        .map(|b| (b.name.as_str(), b.kind, b.point, b.axis_a, b.axis_b))
        .collect();
    assert_eq!(
        got[1..4],
        [
            (
                "Cross",
                Kind::Universal,
                Some([0.0, 0.0, 0.1]),
                Some([0.0, 0.0, 1.0]),
                Some([1.0, 0.0, 0.0])
            ),
            ("Socket", Kind::Ball, Some([0.1, 0.0, 0.1]), None, None),
            ("Shaft", Kind::Cylindrical, None, None, None),
        ]
    );
    assert_eq!(s.body("Shaft").unwrap().axis, Some([0.0, 1.0, 0.0]));
    assert_eq!(s.body("Part").unwrap().kind, Kind::Free);
    let coords: Vec<&[&str]> = s.bodies.iter().map(|b| b.kind.coordinates()).collect();
    assert_eq!(
        coords,
        [
            &[][..],
            &["a", "b"],
            &["rx", "ry", "rz"],
            &["turn", "travel"],
            &["angle"],
            &["x", "y", "z", "rx", "ry", "rz"],
        ]
    );
    for b in &s.bodies {
        assert_eq!(b.kind.has_coordinate(), b.kind.coordinates().len() == 1);
        assert_eq!(b.kind.is_multi(), b.kind.coordinates().len() > 1);
    }
    let on: Vec<Option<&str>> = s.drives.iter().map(|d| d.on.as_deref()).collect();
    assert_eq!(on, [Some("a"), Some("b"), Some("travel")]);
    let w = s.old_json();
    assert_eq!(
        j(&w).get("involve_scene"),
        Some(&Json::Int(involve_scene::BALL_SCENE_VERSION))
    );
    let again = Scene::parse(&w, None).unwrap();
    assert_eq!(again.old_json(), w);
    assert_eq!((again.bodies, again.drives), (s.bodies, s.drives));
    // the universal's axes across each other to the reader's tolerance on a unit axis pass
    let s = Scene::parse(&joints_set(&CROSS, "axis_b", "[1, 0, 1e-13]"), None).unwrap();
    s.validate().unwrap();
}

/// Rung AC.2: each misuse of a joint of more than one coordinate refused by
/// name at its field: a missing field (a ball's or a universal's `point`, a
/// universal's `axis_a` or `axis_b`, a cylindrical joint's `axis`); a
/// universal's axes not across each other; a drive's `on` missing on a
/// cylindrical joint or a universal, naming no coordinate of its joint, or
/// given on a one-coordinate joint; a drive on a ball or a free body; each
/// kind's `mass` and `inertia` left out; a `point` or an axis on another
/// kind, an `axis` on a ball or a universal, a free body's `parent`; a ball
/// in a scene with no tendons section; a coupling, a law and a joint spring
/// on one.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "each refusal of the joints of more than one coordinate, one after the other in the order the format page states them"
)]
fn each_joint_of_more_than_one_coordinate_is_read_and_refused_by_name() {
    // a missing field
    for (path, name, key, says) in [
        (CROSS, "Cross", "point", "a ball's or a universal's point"),
        (CROSS, "Cross", "axis_a", "a universal's first axis"),
        (CROSS, "Cross", "axis_b", "a universal's second axis"),
        (SOCKET, "Socket", "point", "a ball's or a universal's point"),
        (SHAFT, "Shaft", "axis", "a cylindrical body has one"),
    ] {
        let msg = refused_text(
            &joints(|d| without(at(d, &path), key)),
            &format!("bodies[{}]({name}).{key}", path[1]),
            says,
        );
        assert!(msg.contains("missing"), "{msg}");
    }
    // the universal's axes not across each other: by a degree, and by AXES_PARALLEL's bound and
    // past it
    let across = "axis_b across axis_a: the cosine of the angle between the two, made unit, at \
                  most 1e-12";
    for v in ["[1, 0, 0.0175]", "[1, 0, 1e-11]", "[0, 0, -2]"] {
        refused_text(
            &joints_set(&CROSS, "axis_b", v),
            "bodies[1](Cross).axis_b",
            across,
        );
    }
    // a zero axis is refused by its length first, not as across
    refused_text(
        &joints_set(&CROSS, "axis_a", "[0, 0, 0]"),
        "bodies[1](Cross).axis_a",
        "a direction's length",
    );
    // a drive's `on`: missing on a universal and on a cylindrical joint, naming no coordinate of
    // its joint (a universal's on the shaft, the shaft's on the universal, a ball's), given on a
    // one-coordinate joint
    let msg = refused_text(
        &joints(|d| without(at(d, &["drives", "1"]), "on")),
        "drives[1](Cross).on",
        "the coordinate it drives, \"a\" or \"b\": a universal body has 2",
    );
    assert!(msg.contains("missing"), "{msg}");
    refused_text(
        &joints(|d| without(at(d, &["drives", "2"]), "on")),
        "drives[2](Shaft).on",
        "the coordinate it drives, \"turn\" or \"travel\": a cylindrical body has 2",
    );
    for (i, name, v, says) in [
        (
            2,
            "Shaft",
            "\"a\"",
            "\"turn\" or \"travel\" (a cylindrical's)",
        ),
        (0, "Cross", "\"turn\"", "\"a\" or \"b\" (a universal's)"),
        (0, "Cross", "\"rx\"", "\"a\" or \"b\" (a universal's)"),
        (0, "Cross", "\"A\"", "\"a\" or \"b\" (a universal's)"),
    ] {
        refused_text(
            &joints_set(&["drives", &i.to_string()], "on", v),
            &format!("drives[{i}]({name}).on"),
            says,
        );
    }
    refused_text(
        &joints_set(&["drives", "0"], "on", "1"),
        "drives[0](Cross).on",
        "a string",
    );
    let msg = refused_text(
        &joints(|d| {
            let Json::Array(a) = at(d, &["drives"]) else {
                panic!("the drives")
            };
            a.push(j(
                r#"{"body": "Lid", "type": "angle", "on": "angle", "angle": [[0, 0], [1, 1]]}"#,
            ));
        }),
        "drives[3](Lid).on",
        "no on: a drive names its coordinate on a cylindrical joint",
    );
    assert!(msg.contains("\"angle\" on body Lid, a hinge body"), "{msg}");
    // a drive on a ball or a free body: an angle table, a velocity, a motor
    for (body, drive) in [
        ("Socket", r#""type": "angle", "angle": [[0, 0], [1, 1]]"#),
        (
            "Socket",
            r#""type": "angle", "on": "rx", "angle": [[0, 0], [1, 1]]"#,
        ),
        ("Part", r#""type": "angle", "angle": [[0, 0], [1, 1]]"#),
        ("Part", r#""type": "velocity", "velocity": 0.1"#),
        (
            "Socket",
            r#""type": "motor", "stall_torque": 0.1, "noload_speed": 10, "duty": [[0, 1]]"#,
        ),
    ] {
        let msg = refused_text(
            &joints(|d| {
                let Json::Array(a) = at(d, &["drives"]) else {
                    panic!("the drives")
                };
                a.push(j(&format!(r#"{{"body": "{body}", {drive}}}"#)));
            }),
            &format!("drives[3]({body}).type"),
            "a ball's and a free body's turn is a rotation vector, not an angle",
        );
        assert!(msg.contains(&format!("on body {body}")), "{msg}");
    }
    // each kind's mass and inertia
    for (path, name, kind) in [
        (CROSS, "Cross", "universal"),
        (SOCKET, "Socket", "ball"),
        (SHAFT, "Shaft", "cylindrical"),
        (PART, "Part", "free"),
    ] {
        refused_text(
            &joints(|d| without(at(d, &path), "mass")),
            &format!("bodies[{}]({name}).mass", path[1]),
            &format!("a mass (kg): a {kind} body moves on its"),
        );
        refused_text(
            &joints(|d| without(at(d, &path), "inertia")),
            &format!("bodies[{}]({name}).inertia", path[1]),
            &format!("a {kind} body turns with it"),
        );
        // a mass from a density is no mass given (the old reader's rule: version 19 refuses the
        // `density` itself as the particle solver's, so the old form is broken, rung AN.6)
        refused_text(
            &old_joints(|d| {
                without(at(d, &path), "mass");
                *at(d, &under(&path, &["density"])) = j("1000");
            }),
            &format!("bodies[{}]({name}).mass", path[1]),
            "the solver takes no mass from a mesh",
        );
    }
    // a field on a kind that does not have it
    for (path, name, key, v, says) in [
        (
            LID,
            "Lid",
            "point",
            "[0.5, 0, 0]",
            "no point: a ball's or a universal's only",
        ),
        (
            SHAFT,
            "Shaft",
            "point",
            "[0.3, 0, 0]",
            "no point: a ball's or a universal's only",
        ),
        (
            SOCKET,
            "Socket",
            "axis_a",
            "[0, 0, 1]",
            "no axis_a: a universal's only",
        ),
        (
            PART,
            "Part",
            "axis_b",
            "[1, 0, 0]",
            "no axis_b: a universal's only",
        ),
        (SOCKET, "Socket", "axis", "[0, 0, 1]", "no axis on a ball"),
        (CROSS, "Cross", "axis", "[0, 0, 1]", "no axis on a ball"),
        (
            PART,
            "Part",
            "parent",
            "\"Frame\"",
            "no parent: a free body is on the world",
        ),
    ] {
        let msg = refused_text(
            &joints_set(&path, key, v),
            &format!("bodies[{}]({name}).{key}", path[1]),
            says,
        );
        assert!(msg.contains(" on a "), "{msg}");
    }
    // a ball, a cylindrical joint and a universal in a scene with no tendons section (the
    // particle solver's free body reads there as it did): the old reader's rule, on the old
    // form (rung AN.6: version 19 has no such scene, one mode and no `solver.mode`)
    for (path, name, kind) in [
        (CROSS, "Cross", "universal"),
        (SOCKET, "Socket", "ball"),
        (SHAFT, "Shaft", "cylindrical"),
    ] {
        let text = old_joints(|d| {
            without(d, "tendons");
            *at(d, &["solver", "mode"]) = j("\"dynamic\"");
            let Json::Array(bodies) = at(d, &["bodies"]) else {
                panic!("the bodies")
            };
            let keep = path[1].parse::<usize>().unwrap();
            // the one kind kept, the others made fixed, so each is the first refused
            for (i, b) in bodies.iter_mut().enumerate() {
                if i != keep && i != 5 {
                    *at(b, &["kind"]) = j("\"fixed\"");
                    for k in ["point", "axis_a", "axis_b", "parent"] {
                        without(b, k);
                    }
                }
            }
            *at(d, &["drives"]) = j("[]");
            if keep != 1 {
                without(at(d, &["bodies", &keep.to_string()]), "parent");
            }
        });
        let msg = refused_text(
            &text,
            &format!("bodies[{}]({name}).kind", path[1]),
            "in the tendon mode only",
        );
        assert!(
            msg.contains(&format!("\"{kind}\" in a scene with no tendons")),
            "{msg}"
        );
    }
    // a coupling, a law and a joint spring on a ball (each the one coordinate's)
    refused_text(
        &joints_set(
            &[],
            "couplings",
            r#"[{"name": "gear", "body_a": "Lid", "body_b": "Socket", "ratio": 1}]"#,
        ),
        "couplings[0](gear).body_b",
        "\"Socket\", a ball (three coordinates, not one)",
    );
    refused_text(
        &joints_set(
            &[],
            "laws",
            r#"[{"name": "cam", "body_a": "Shaft", "body_b": "Lid", "sense": ">=",
                 "profile": [[0, 0], [1, 1]]}]"#,
        ),
        "laws[0](cam).body_a",
        "\"Shaft\", a cylindrical joint (two coordinates, not one)",
    );
    refused_text(
        &joints_set(
            &[],
            "springs",
            r#"[{"name": "torsion", "joint": "Cross", "stiffness": 0.1}]"#,
        ),
        "springs[0](torsion).joint",
        "the name of a body with one joint coordinate",
    );
}

/// Rung AC.4 (1.19.0, the owner's ruling 1 of 2026-12-07): a ball's
/// `tendons.joints[].damping`, its viscous damping on its turn, is read on
/// the ball and typed as written; on every other kind (the universal, the
/// cylindrical shaft, the hinge, the free part) it is refused by name at
/// the field, its value and the body's kind quoted; a negative one and one
/// past the top are refused by `JOINT_DAMPING`, the joint spring's damper's
/// range; and a scene with one is written as itself, a fixed point.
#[test]
fn a_balls_damping_is_read_and_refused_on_any_other_kind_by_name() {
    use involve_scene::validate::JOINT_DAMPING;
    let with_damping = |body: &str, c: &str| {
        joints_set(
            &[],
            "joints",
            &format!(r#"[{{"body": "{body}", "damping": {c}}}]"#),
        )
    };
    let text = with_damping("Socket", "0.01");
    let s = Scene::parse(&text, None).unwrap();
    s.validate().unwrap();
    let js = &s.tendons.as_ref().unwrap().joints;
    assert_eq!(js.len(), 1);
    assert_eq!((js[0].body.as_str(), js[0].damping), ("Socket", Some(0.01)));
    let once = s.old_json();
    let again = Scene::parse(&once, None).unwrap();
    assert_eq!(again.old_json(), once, "a fixed point");
    assert_eq!(again.tendons, s.tendons);
    // left out, none: JOINTS itself has no `joints` entry, and a ball's entry without it
    let s = Scene::parse(&joints_set(&[], "joints", r#"[{"body": "Socket"}]"#), None).unwrap();
    assert_eq!(s.tendons.as_ref().unwrap().joints[0].damping, None);
    for (name, kind) in [
        ("Cross", "universal"),
        ("Shaft", "cylindrical"),
        ("Lid", "hinge"),
        ("Part", "free"),
        ("Frame", "fixed"),
    ] {
        let msg = refused_text(
            &with_damping(name, "0.01"),
            &format!("joints[0]({name}).damping"),
            "no damping: a ball's turn only",
        );
        assert!(
            msg.contains(&format!("0.01 on body {name}, a {kind} body")),
            "{msg}"
        );
    }
    // its bound, the joint spring's damper's (derived from the limit, not typed)
    for c in [-1e-3, JOINT_DAMPING.hi * 2.0] {
        let msg = refused_text(
            &with_damping("Socket", &c.to_string()),
            "joints[0](Socket).damping",
            &JOINT_DAMPING.expected(),
        );
        assert!(msg.contains(&c.to_string()), "{msg}");
    }
}

/// Rung AC.2 (attempt 3, the verifier's defect 1): the particle solver's
/// `free` body reads as 1.18.0 read it.  In a scene with no `tendons`
/// section a free body with a `parent`, a velocity drive or an angle drive
/// is read and valid, and written below the joints' version; the free
/// body's `parent` and its drives are refused in the tendon mode only
/// (`each_joint_of_more_than_one_coordinate_is_read_and_refused_by_name`).
#[test]
fn the_particle_solvers_free_body_reads_as_it_did() {
    // JOINTS made a particle scene: no tendons, the dynamic mode, every body but the free part
    // fixed with its joint's fields taken out, no drive.  Rung AN.6: on JOINTS' old form, read
    // by the old reader (version 19 has no particle solver, so no such scene), which is what
    // this test holds: the scenes 1.18.0 read still read as it read them
    let particle = |edit: &dyn Fn(&mut Json)| {
        old_joints(|d| {
            without(d, "tendons");
            *at(d, &["solver", "mode"]) = j("\"dynamic\"");
            let Json::Array(bodies) = at(d, &["bodies"]) else {
                panic!("the bodies")
            };
            for b in bodies.iter_mut().take(5) {
                *at(b, &["kind"]) = j("\"fixed\"");
                for k in ["point", "axis_a", "axis_b", "parent"] {
                    without(b, k);
                }
            }
            *at(d, &["drives"]) = j("[]");
            edit(d);
        })
    };
    let parent = |d: &mut Json| *at(d, &under(&PART, &["parent"])) = j("\"Frame\"");
    let velocity = |d: &mut Json| {
        *at(d, &["drives"]) = j(r#"[{"body": "Part", "type": "velocity", "velocity": 0.01}]"#);
    };
    let angle = |d: &mut Json| {
        *at(d, &["drives"]) =
            j(r#"[{"body": "Part", "type": "angle", "angle": [[0, 0], [1, 1]]}]"#);
    };
    for (what, edit) in [
        ("nothing", &(|_: &mut Json| {}) as &dyn Fn(&mut Json)),
        ("a parent", &parent),
        ("a velocity drive", &velocity),
        ("an angle drive", &angle),
    ] {
        let text = particle(edit);
        let s = Scene::parse(&text, None).unwrap_or_else(|e| panic!("{what}: {e}"));
        s.validate().unwrap_or_else(|e| panic!("{what}: {e}"));
        assert_eq!(s.bodies[5].kind, involve_scene::Kind::Free, "{what}");
        let w = s.old_json();
        let Some(Json::Int(v)) = j(&w).get("involve_scene").cloned() else {
            panic!("{what}: no version written")
        };
        assert!(
            v < involve_scene::BALL_SCENE_VERSION,
            "{what}: written as {v}"
        );
        assert_eq!(Scene::parse(&w, None).unwrap().old_json(), w, "{what}");
    }
}

/// Rung AC.2: a joint's `point` is held to `LENGTH`, its `axis_a` and
/// `axis_b` to `DIRECTION`, as a body's other points and axes are.
#[test]
fn the_joints_numbers_are_held_to_their_bounds() {
    refused_text(
        &joints_set(&SOCKET, "point", "[0, 0, 1e4]"),
        "bodies[2](Socket).point[2]",
        "a coordinate >= -1000 and <= 1000 m",
    );
    for key in ["axis_a", "axis_b"] {
        refused_text(
            &joints_set(&CROSS, key, "[0, 0, 1e7]"),
            &format!("bodies[1](Cross).{key}"),
            "a direction's length",
        );
    }
}

/// The force laws' scene (rung AD.2, 1.20.0): a magnet by its closed form
/// and one by a table, a damper to the world, a bumper at a rest length and
/// one at a preload, each kind's every field given once (also a fuzz seed,
/// `fuzz/src/lib.rs`'s `seeds`).
const FORCES: &str = include_str!("fixtures/forces_scene.json");

/// The path of [`FORCES`]' force law `i`.
fn force_at(i: usize) -> [&'static str; 2] {
    const I: [&str; 5] = ["0", "1", "2", "3", "4"];
    ["forces", I[i]]
}

/// [`FORCES`] edited by `edit`, as text.
fn forces(edit: impl FnOnce(&mut Json)) -> String {
    let mut d = json::loads(FORCES).unwrap();
    edit(&mut d);
    json::dumps(&d, &DumpOptions::compact())
}

/// [`FORCES`] with force law `i`'s `key` set to the JSON text `value`.
fn forces_set(i: usize, key: &'static str, value: &str) -> String {
    let value = value.to_string();
    forces(move |d| *at(d, &under(&force_at(i), &[key])) = j(&value))
}

/// [`FORCES`] without force law `i`'s `key`.
fn forces_without(i: usize, key: &'static str) -> String {
    forces(move |d| without(at(d, &force_at(i)), key))
}

/// Rung AD.2: the five force laws read, each typed as written: the closed
/// magnet's F0 and g0, the table's rows, the damper's coefficient on the
/// world, the bumper's stiffness, damping and rest length, and the other's
/// preload with its damping left out (0); a bumper with neither `preload`
/// nor `rest_length` is laid at a preload of 0.
#[test]
fn the_force_laws_pass_read_typed() {
    use involve_scene::tendons::{BumperLay, ForceLaw, MagnetLaw};
    let s = Scene::parse(FORCES, None).unwrap();
    s.validate().unwrap();
    let t = s.tendons.as_ref().unwrap();
    let got: Vec<_> = t
        .forces
        .iter()
        .map(|f| {
            (
                f.name.as_str(),
                f.law.kind(),
                f.body_a.as_str(),
                f.body_b.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        got,
        [
            ("catch", "magnet", "Door", Some("Frame")),
            ("latch", "magnet", "Lid", Some("Frame")),
            ("air", "damper", "Lid", None),
            ("pad", "bumper", "Lid", Some("Frame")),
            ("stop", "bumper", "Door", None)
        ]
    );
    let laws: Vec<&ForceLaw> = t.forces.iter().map(|f| &f.law).collect();
    assert_eq!(
        laws,
        [
            &ForceLaw::Magnet(MagnetLaw::Closed {
                f0: 12.5,
                g0: 0.004
            }),
            &ForceLaw::Magnet(MagnetLaw::Table(vec![
                [0.0, 8.0],
                [0.001, 4.0],
                [0.003, 1.0],
                [0.006, 0.0]
            ])),
            &ForceLaw::Damper { damping: 0.5 },
            &ForceLaw::Bumper {
                stiffness: 1000.0,
                damping: 20.0,
                lay: BumperLay::RestLength(0.01)
            },
            &ForceLaw::Bumper {
                stiffness: 500.0,
                damping: 0.0,
                lay: BumperLay::Preload(0.5)
            }
        ]
    );
    assert!(
        t.forces[3]
            .point_b
            .iter()
            .zip([0.0, 0.0, -0.011])
            .all(|(a, b)| (a - b).abs() <= 0.0)
    );
    // neither preload nor rest_length: laid just touching, a preload of 0
    let s = Scene::parse(&forces_without(4, "preload"), None).unwrap();
    s.validate().unwrap();
    assert!(matches!(
        s.tendons.as_ref().unwrap().forces[4].law,
        ForceLaw::Bumper {
            lay: BumperLay::Preload(p),
            ..
        } if p.abs() <= 0.0
    ));
    // a table of two rows, the least: a pull at contact falling straight to 0
    Scene::parse(&forces_set(1, "table", "[[0, 3], [0.002, 0]]"), None)
        .unwrap()
        .validate()
        .unwrap();
    // a flat run of rows is not a rise
    Scene::parse(
        &forces_set(1, "table", "[[0, 3], [0.001, 3], [0.002, 0]]"),
        None,
    )
    .unwrap()
    .validate()
    .unwrap();
}

/// Rung AD.2's pass line: a force law refused by name, each at its field's
/// path with the words that say why: a magnet with `F0` and `table` both,
/// or with neither; a table whose gaps do not increase from 0 (its first
/// gap not 0, a gap twice, a gap falling), whose forces rise or are
/// negative, or whose last force is not 0; a damper with no damping, or a
/// damping <= 0; a bumper with a stiffness <= 0, a damping < 0, or both
/// `preload` and `rest_length`; an unknown kind, and a field of another
/// kind.  And beside them: a kind left out, `g0` missing beside `F0` or
/// given beside `table`, `F0` <= 0, a table row of three numbers, a table
/// that is no list, a bumper's `rest_length` <= 0 and `preload` < 0, a body
/// not of the scene, a name twice, a field the format does not list.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "the table of refusals, one row a case, read down"
)]
fn a_force_law_is_refused_by_name() {
    let at_f = |i: usize, name: &str, k: &str| format!("forces[{i}]({name}).{k}");
    // a magnet with F0 and table both, and with neither
    refused_text(
        &forces_set(0, "table", "[[0, 8], [0.002, 0]]"),
        &at_f(0, "catch", "table"),
        "a magnet given either by F0 and g0 or by a table, not both",
    );
    refused_text(
        &forces(|d| {
            without(at(d, &force_at(0)), "F0");
            without(at(d, &force_at(0)), "g0");
        }),
        &at_f(0, "catch", "F0"),
        "a magnet's pull: F0 and g0",
    );
    // the closed form's g0 missing, and given beside a table; F0 not above 0
    refused_text(
        &forces_without(0, "g0"),
        &at_f(0, "catch", "g0"),
        "the gap at which the pull falls to a quarter of F0",
    );
    refused_text(
        &forces_set(1, "g0", "0.004"),
        &at_f(1, "latch", "g0"),
        "no g0 beside a table",
    );
    for f0 in ["0", "-12.5"] {
        refused_text(
            &forces_set(0, "F0", f0),
            &at_f(0, "catch", "F0"),
            "a magnet's pull at no gap > 0 (N)",
        );
    }
    refused_text(
        &forces_set(0, "g0", "0"),
        &at_f(0, "catch", "g0"),
        "a gap scale > 0 (m)",
    );
    // a table's gaps that do not increase from 0: its first gap not 0, a gap twice, a gap falling
    let msg = refused_text(
        &forces_set(1, "table", "[[0.0005, 8], [0.001, 4], [0.006, 0]]"),
        "forces[1](latch).table[0][0]",
        "a first gap of 0 (the table starts at contact)",
    );
    assert!(msg.contains("found 0.0005"), "{msg}");
    let msg = refused_text(
        &forces_set(1, "table", "[[0, 8], [0.001, 4], [0.001, 1], [0.006, 0]]"),
        "forces[1](latch).table[2][0]",
        "gaps strictly increasing down the table",
    );
    assert!(
        msg.contains("gap 0.001 after the row before's 0.001"),
        "{msg}"
    );
    refused_text(
        &forces_set(1, "table", "[[0, 8], [0.003, 4], [0.001, 1], [0.006, 0]]"),
        "forces[1](latch).table[2][0]",
        "gaps strictly increasing down the table",
    );
    // its forces rising, or negative
    let msg = refused_text(
        &forces_set(1, "table", "[[0, 8], [0.001, 4], [0.003, 5], [0.006, 0]]"),
        "forces[1](latch).table[2][1]",
        "forces never rising down the table",
    );
    assert!(msg.contains("force 5 after the row before's 4"), "{msg}");
    refused_text(
        &forces_set(1, "table", "[[0, 8], [0.001, 4], [0.003, -1], [0.006, 0]]"),
        "forces[1](latch).table[2][1]",
        &involve_scene::validate::MAGNET_FORCE.expected(),
    );
    // its last force not 0 (a pull past the table), and a last force below 0 (the bound first)
    let msg = refused_text(
        &forces_set(1, "table", "[[0, 8], [0.001, 4], [0.006, 0.5]]"),
        "forces[1](latch).table[2][1]",
        "a last force of 0 (the pull meets the zero past the table)",
    );
    assert!(msg.contains("found 0.5"), "{msg}");
    refused_text(
        &forces_set(1, "table", "[[0, 8], [0.006, -0.5]]"),
        "forces[1](latch).table[1][1]",
        &involve_scene::validate::MAGNET_FORCE.expected(),
    );
    // a row of three numbers, a table that is no list, one row (FORCE_TABLE_ROWS)
    refused_text(
        &forces_set(1, "table", "[[0, 8, 1], [0.006, 0]]"),
        "forces[1](latch).table[0]",
        "a row [gap, force]: two numbers",
    );
    refused_text(
        &forces_set(1, "table", "8"),
        &at_f(1, "latch", "table"),
        "a list of rows [gap, force]",
    );
    refused_text(
        &forces_set(1, "table", "[[0, 0]]"),
        &at_f(1, "latch", "table"),
        &involve_scene::validate::FORCE_TABLE_ROWS.expected(),
    );
    // a damper with no damping, or damping <= 0 (and null, refused as every optional field is)
    refused_text(
        &forces_without(2, "damping"),
        &at_f(2, "air", "damping"),
        "a damper's coefficient > 0 (N s/m)",
    );
    for c in ["0", "-0.5"] {
        refused_text(
            &forces_set(2, "damping", c),
            &at_f(2, "air", "damping"),
            "a damping coefficient > 0 (N s/m): a damper of none resists nothing",
        );
    }
    refused_text(
        &forces_set(2, "damping", "null"),
        &at_f(2, "air", "damping"),
        "",
    );
    // a bumper with stiffness <= 0 (and none), damping < 0, both preload and rest_length
    for k in ["0", "-1000"] {
        refused_text(
            &forces_set(3, "stiffness", k),
            &at_f(3, "pad", "stiffness"),
            "a stiffness > 0 (N/m)",
        );
    }
    refused_text(
        &forces_without(3, "stiffness"),
        &at_f(3, "pad", "stiffness"),
        "a bumper's stiffness > 0 (N/m)",
    );
    refused_text(
        &forces_set(3, "damping", "-20"),
        &at_f(3, "pad", "damping"),
        "a damping coefficient >= 0 (N s/m)",
    );
    refused_text(
        &forces_set(3, "preload", "0.5"),
        &at_f(3, "pad", "rest_length"),
        "laid either at a preload or at a rest length, not both",
    );
    // its rest length not above 0, its preload a pull
    refused_text(
        &forces_set(3, "rest_length", "0"),
        &at_f(3, "pad", "rest_length"),
        "a rest length > 0 (m)",
    );
    refused_text(
        &forces_set(4, "preload", "-0.5"),
        &at_f(4, "stop", "preload"),
        "a bumper's push at the lay >= 0 (N): a bumper never pulls",
    );
    // an unknown kind, and a kind left out (the kinds named in both)
    let msg = refused_text(
        &forces_set(2, "kind", "\"dashpot\""),
        &at_f(2, "air", "kind"),
        "a force law's kind, \"magnet\", \"damper\" or \"bumper\"",
    );
    assert!(msg.contains("found \"dashpot\""), "{msg}");
    refused_text(
        &forces_without(2, "kind"),
        &at_f(2, "air", "kind"),
        "a force law's kind, \"magnet\", \"damper\" or \"bumper\"",
    );
    // a field of another kind: a bumper's on a magnet and on a damper, a magnet's on a bumper
    // and on a damper
    for (i, name, key, value, kind, other) in [
        (0, "catch", "stiffness", "1000", "magnet", "bumper"),
        (
            0,
            "catch",
            "damping",
            "0.5",
            "magnet",
            "damper's and a bumper",
        ),
        (2, "air", "rest_length", "0.01", "damper", "bumper"),
        (2, "air", "F0", "12.5", "damper", "magnet"),
        (
            3,
            "pad",
            "table",
            "[[0, 8], [0.002, 0]]",
            "bumper",
            "magnet",
        ),
        (4, "stop", "g0", "0.004", "bumper", "magnet"),
    ] {
        let msg = refused_text(
            &forces_set(i, key, value),
            &at_f(i, name, key),
            &format!("no {key} on a {kind}: it is a {other}'s field"),
        );
        assert!(msg.contains(&format!(", on a {kind}")), "{msg}");
    }
    // a body not of the scene, a name twice, a field the format does not list
    refused_text(
        &forces_set(2, "body_a", "\"Hinge\""),
        &at_f(2, "air", "body_a"),
        "the name of a body of the scene",
    );
    refused_text(
        &forces_set(2, "name", "\"catch\""),
        "forces[2](catch).name",
        "a name unique among the force laws",
    );
    refused_text(
        &forces_set(2, "axis", "[0, 0, 1]"),
        &at_f(2, "air", "axis"),
        "one of force law's fields: name, kind, body_a",
    );
    // the list itself: no list
    refused_text(
        &forces(|d| *at(d, &["forces"]) = j("{}")),
        "forces",
        "a list of force laws",
    );
}

/// Rung AD.2: the force laws' numbers held to their bounds, each refused at
/// its field with the bound's words and each bound's edge read: a magnet's
/// `F0` and its table's forces `MAGNET_FORCE`, its `g0` `MAGNET_GAP`, its
/// table's rows `FORCE_TABLE_ROWS` and gaps `LENGTH`; a damper's and a
/// bumper's damping `SPRING_DAMPING`, a bumper's stiffness `STIFFNESS`, its
/// preload `FORCE` and its rest length `LENGTH`; the points `LENGTH`.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "the table of bounds, one row a field, read down"
)]
fn the_force_laws_numbers_are_held_to_their_bounds() {
    use involve_scene::validate::{
        FORCE, FORCE_TABLE_ROWS, LENGTH, MAGNET_FORCE, MAGNET_GAP, SPRING_DAMPING, STIFFNESS,
    };
    let reads = |text: &str| {
        Scene::parse(text, None)
            .and_then(|s| s.validate())
            .unwrap_or_else(|e| panic!("{e}"));
    };
    let at_f = |i: usize, name: &str, k: &str| format!("forces[{i}]({name}).{k}");
    // the closed magnet: F0 to MAGNET_FORCE's top, g0 at both of MAGNET_GAP's edges
    reads(&forces_set(0, "F0", &written(MAGNET_FORCE.hi)));
    refused_text(
        &forces_set(0, "F0", &written(MAGNET_FORCE.hi * 2.0)),
        &at_f(0, "catch", "F0"),
        &MAGNET_FORCE.expected(),
    );
    reads(&forces_set(0, "g0", &written(MAGNET_GAP.lo)));
    reads(&forces_set(0, "g0", &written(MAGNET_GAP.hi)));
    for g0 in [MAGNET_GAP.lo / 2.0, MAGNET_GAP.hi * 2.0] {
        refused_text(
            &forces_set(0, "g0", &written(g0)),
            &at_f(0, "catch", "g0"),
            &MAGNET_GAP.expected(),
        );
    }
    // the table: FORCE_TABLE_ROWS' top read and one past it refused; a force past MAGNET_FORCE;
    // a gap past LENGTH
    let rows = |n: usize| {
        let mut text: Vec<String> = (0..n - 1)
            .map(|k| {
                format!(
                    "[{}, 1]",
                    written(f64::from(u32::try_from(k).unwrap()) * 1e-4)
                )
            })
            .collect();
        text.push(format!(
            "[{}, 0]",
            written(f64::from(u32::try_from(n).unwrap()) * 1e-4)
        ));
        format!("[{}]", text.join(", "))
    };
    let edge = f64_to_usize(FORCE_TABLE_ROWS.hi);
    reads(&forces_set(1, "table", &rows(edge)));
    let msg = refused_text(
        &forces_set(1, "table", &rows(edge + 1)),
        &at_f(1, "latch", "table"),
        &FORCE_TABLE_ROWS.expected(),
    );
    assert!(msg.contains(&format!("found {} rows", edge + 1)), "{msg}");
    refused_text(
        &forces_set(
            1,
            "table",
            &format!("[[0, {}], [0.006, 0]]", written(MAGNET_FORCE.hi * 2.0)),
        ),
        "forces[1](latch).table[0][1]",
        &MAGNET_FORCE.expected(),
    );
    refused_text(
        &forces_set(
            1,
            "table",
            &format!("[[0, 8], [{}, 0]]", written(LENGTH.hi * 2.0)),
        ),
        "forces[1](latch).table[1][0]",
        &LENGTH.expected(),
    );
    // the damper's and the bumpers' numbers
    refused_text(
        &forces_set(2, "damping", &written(SPRING_DAMPING.hi * 2.0)),
        &at_f(2, "air", "damping"),
        &SPRING_DAMPING.expected(),
    );
    refused_text(
        &forces_set(3, "damping", &written(SPRING_DAMPING.hi * 2.0)),
        &at_f(3, "pad", "damping"),
        &SPRING_DAMPING.expected(),
    );
    refused_text(
        &forces_set(3, "stiffness", &written(STIFFNESS.hi * 2.0)),
        &at_f(3, "pad", "stiffness"),
        &STIFFNESS.expected(),
    );
    refused_text(
        &forces_set(3, "rest_length", &written(LENGTH.hi * 2.0)),
        &at_f(3, "pad", "rest_length"),
        &LENGTH.expected(),
    );
    refused_text(
        &forces_set(4, "preload", &written(FORCE.hi * 2.0)),
        &at_f(4, "stop", "preload"),
        &FORCE.expected(),
    );
    // the points
    let far = written(LENGTH.hi * 2.0);
    refused_text(
        &forces_set(2, "point_b", &format!("[0, 0, {far}]")),
        "forces[2](air).point_b[2]",
        &LENGTH.expected(),
    );
    refused_text(
        &forces_set(0, "point_a", &format!("[{far}, 0, 0]")),
        "forces[0](catch).point_a[0]",
        &LENGTH.expected(),
    );
}

// -- the real spring's drawn form (rung AN.9, 2.0.0's item 4) ---------------------------------

/// The springs' places in [`LEADSCREW`]: the spring between two points, the
/// torsion spring on the lid and the pure damper on the carriage.
const PULL: [&str; 3] = ["tendons", "springs", "0"];
const DAMPER: [&str; 3] = ["tendons", "springs", "2"];

/// [`LEADSCREW`] with the fields `kv` (each a key and its JSON text) set on
/// the spring at `path`.
fn spring_with(path: &[&str], kv: &[(&str, &str)]) -> String {
    leadscrew(|d| {
        for (k, v) in kv {
            *at(d, &under(path, &[k])) = j(v);
        }
    })
}

/// A spring's place, the fields set on it and the form it reads as.
type FormCase<'a> = (
    &'a [&'a str],
    &'a [(&'a str, &'a str)],
    Option<involve_scene::tendons::SpringForm>,
);

/// Rung AN.9: every form reads where it is drawn, its sizes kept as given
/// and written back as given; a scene that gives none reads with none.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one case a form, each written out with its sizes"
)]
fn each_springs_form_reads_where_it_is_drawn() {
    use involve_scene::tendons::SpringForm;
    let read = |t: &str| {
        let s = Scene::parse(t, None).unwrap();
        s.validate().unwrap();
        let w = s.to_json();
        assert_eq!(Scene::parse(&w, None).unwrap().to_json(), w);
        s
    };
    let s = read(LEADSCREW);
    let t = s.tendons.as_ref().unwrap();
    assert!(
        t.springs
            .iter()
            .all(|x| x.shape == involve_scene::tendons::SpringShape::default())
    );
    assert!(
        t.joint_springs
            .iter()
            .all(|x| x.shape == involve_scene::tendons::SpringShape::default())
    );
    let cases: [FormCase; 7] = [
        (
            &TORSION,
            &[("form", "\"helical\""), ("length", "0.012")],
            Some(SpringForm::Helical),
        ),
        (&TORSION, &[("length", "0.012")], None),
        (
            &TORSION,
            &[("form", "\"spiral\""), ("diameter", "0.04"), ("turns", "5")],
            Some(SpringForm::Spiral),
        ),
        (
            &TORSION,
            &[("form", "\"leaf\""), ("length", "0.03"), ("width", "0.004")],
            Some(SpringForm::Leaf),
        ),
        (
            &TORSION,
            &[
                ("form", "\"strut\""),
                ("diameter", "0.02"),
                ("rod", "0.008"),
                ("length", "0.06"),
            ],
            Some(SpringForm::Strut),
        ),
        (
            &DAMPER,
            &[("diameter", "0.02"), ("rod", "0.008"), ("length", "0.06")],
            None,
        ),
        (
            &PULL,
            &[
                ("form", "\"strut\""),
                ("diameter", "0.02"),
                ("rod", "0.008"),
                ("length", "0.06"),
            ],
            Some(SpringForm::Strut),
        ),
    ];
    for (path, kv, form) in cases {
        let s = read(&spring_with(path, kv));
        let t = s.tendons.as_ref().unwrap();
        let shape = if path == PULL {
            t.springs[0].shape.clone()
        } else {
            let i: usize = path[2].parse().unwrap();
            t.joint_springs
                .iter()
                .find(|x| x.index == i)
                .unwrap()
                .shape
                .clone()
        };
        assert_eq!(shape.form, form, "{kv:?}");
        let given = |k: &str| {
            kv.iter()
                .find(|(x, _)| *x == k)
                .map(|(_, v)| v.parse::<f64>().unwrap())
        };
        assert_eq!(
            (shape.length, shape.width, shape.rod),
            (given("length"), given("width"), given("rod")),
            "{kv:?}"
        );
    }
    // a leaf between two points: its width, its thickness the wire's
    let s = read(&spring_with(
        &PULL,
        &[
            ("form", "\"leaf\""),
            ("width", "0.005"),
            ("wire_diameter", "0.0005"),
        ],
    ));
    assert_eq!(
        s.tendons.as_ref().unwrap().springs[0].shape.width,
        Some(0.005)
    );
}

/// Rung AN.9: each misuse of a spring's form refused by name at its field:
/// a form not one of the four; a spiral between two points; a form other
/// than `strut` on a pure damper; `length` where nothing drawn reads it (a
/// helical coil or a leaf between two points, a spiral); `width` off a leaf;
/// `rod` off a strut or a damper; each size not > 0 or past its bound
/// (`length` and `width` `DISPLAY_LENGTH`, `rod` `DIAMETER`); a rod not under its
/// barrel's diameter.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one refusal a rule, read down in the order the format page states them"
)]
fn a_springs_form_is_refused_by_name() {
    let pull = |k: &str| format!("tendons.springs[0](pull).{k}");
    let torsion = |k: &str| format!("tendons.springs[1](torsion).{k}");
    let damper = |k: &str| format!("tendons.springs[2](damper).{k}");
    for v in ["\"coil\"", "\"Helical\"", "1", "true"] {
        refused_text(
            &spring_with(&TORSION, &[("form", v)]),
            &torsion("form"),
            "one of \"helical\", \"spiral\", \"leaf\", \"strut\"",
        );
    }
    refused_text(
        &spring_with(&TORSION, &[("form", "null")]),
        &torsion("form"),
        "a value, or the field left out",
    );
    refused_text(
        &spring_with(&PULL, &[("form", "\"spiral\"")]),
        &pull("form"),
        "a spiral on a joint spring only",
    );
    for f in ["\"helical\"", "\"spiral\"", "\"leaf\""] {
        refused_text(
            &spring_with(&DAMPER, &[("form", f)]),
            &damper("form"),
            "a pure damper (stiffness 0) is drawn as a damper",
        );
    }
    // a size where nothing drawn reads it
    let msg = refused_text(
        &spring_with(&PULL, &[("length", "0.05")]),
        &pull("length"),
        "no length here: a spring between two points is drawn between its ends",
    );
    assert!(msg.contains("0.05, on a helical spring"), "{msg}");
    refused_text(
        &spring_with(&PULL, &[("form", "\"leaf\""), ("length", "0.05")]),
        &pull("length"),
        "no length here",
    );
    refused_text(
        &spring_with(&TORSION, &[("form", "\"spiral\""), ("length", "0.05")]),
        &torsion("length"),
        "no length here: a spiral is sized by `diameter`, `wire_diameter` and `turns`",
    );
    for (path, name, form) in [
        (&TORSION, torsion("width"), "\"helical\""),
        (&PULL, pull("width"), "\"strut\""),
    ] {
        refused_text(
            &spring_with(path, &[("form", form), ("width", "0.004")]),
            &name,
            "no width here: a leaf's blade alone",
        );
    }
    refused_text(
        &spring_with(&TORSION, &[("width", "0.004")]),
        &torsion("width"),
        "no width here",
    );
    for form in ["\"helical\"", "\"leaf\"", "\"spiral\""] {
        refused_text(
            &spring_with(&TORSION, &[("form", form), ("rod", "0.004")]),
            &torsion("rod"),
            "no rod here: a strut's or a damper's rod alone",
        );
    }
    // each size not > 0, or past its bound
    for v in ["0", "-0.01", "NaN"] {
        refused_text(
            &spring_with(&TORSION, &[("length", v)]),
            &torsion("length"),
            "a drawn length > 0 (m)",
        );
        refused_text(
            &spring_with(&DAMPER, &[("rod", v)]),
            &damper("rod"),
            "a rod's diameter > 0 (m)",
        );
        refused_text(
            &spring_with(&TORSION, &[("form", "\"leaf\""), ("width", v)]),
            &torsion("width"),
            "a blade's width > 0 (m)",
        );
    }
    let display = involve_scene::validate::DISPLAY_LENGTH.expected();
    refused_text(
        &spring_with(&TORSION, &[("length", "2000")]),
        &torsion("length"),
        &display,
    );
    refused_text(
        &spring_with(&DAMPER, &[("length", "1e9")]),
        &damper("length"),
        &display,
    );
    refused_text(
        &spring_with(&TORSION, &[("form", "\"leaf\""), ("width", "5000")]),
        &torsion("width"),
        &display,
    );
    refused_text(
        &spring_with(&DAMPER, &[("rod", "0.5")]),
        &damper("rod"),
        &involve_scene::validate::DIAMETER.expected(),
    );
    // a rod not under its barrel
    for rod in ["0.02", "0.03"] {
        let msg = refused_text(
            &spring_with(&DAMPER, &[("diameter", "0.02"), ("rod", rod)]),
            &damper("rod"),
            "a rod's diameter under the barrel's `diameter`",
        );
        assert!(msg.contains("with diameter 0.02"), "{msg}");
    }
}
