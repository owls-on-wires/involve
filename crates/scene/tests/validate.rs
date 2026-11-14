//! The input rules (rung V.3, `involve_scene::validate`): every scene the
//! reference set and the smoke subset hold passes them, and each rule
//! refuses its case with a message naming the field.  The table of
//! refusals here is the one GOAL.md's V.3 record quotes.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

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
    let n = all_valid(&involve_testkit::smoke_dir());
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
    std::fs::read_to_string(involve_testkit::smoke_dir().join("T1/stop/scene.json")).unwrap()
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
    let dir = involve_testkit::smoke_dir().join("T1/stop/scene.json");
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
/// the message must hold).  Each row a refusal GOAL.md's record quotes.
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
            &["tendons", "cables", "0", "EA"],
            "NaN",
            "tendons.cables[0](tether).EA",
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
            &["tendons", "cables", "0", "diameter"],
            "1e-9",
            "tendons.cables[0](tether).diameter",
            "a cord's diameter >= 1e-6",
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
            &["tendons", "settings", "step"],
            "0.0",
            "tendons.settings.step",
            "a step >= 1e-7 and <= 1 s",
        ),
        (
            &["tendons", "settings", "step"],
            "-0.001",
            "tendons.settings.step",
            "a step >= 1e-7",
        ),
        (
            &["tendons", "cables", "0", "damping"],
            "-0.01",
            "tendons.cables[0](tether).damping",
            "a cord's damping >= 0",
        ),
        (
            &["tendons", "cables", "0", "slack"],
            "-0.01",
            "tendons.cables[0](tether).slack",
            "a slack >= 0",
        ),
        (
            &["tendons", "joints"],
            "[{\"body\": \"B\", \"mu\": -0.1}]",
            "tendons.joints[0](B).mu",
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
            &["tendons", "settings", "step"],
            "1e-30",
            "tendons.settings.step",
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
            &["tendons", "cables", "0", "EA"],
            "1e300",
            "tendons.cables[0](tether).EA",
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
    // an empty bodies list (no stop, tendon or guide left to name one)
    let mut d = json::loads(&base()).unwrap();
    *at(&mut d, &["bodies"]) = Json::Array(Vec::new());
    for k in ["tendons", "drives"] {
        if let Json::Object(kv) = &mut d {
            kv.retain(|(x, _)| x != k);
        }
    }
    *at(&mut d, &["scenario", "stops"]) = Json::Array(Vec::new());
    *at(&mut d, &["solver", "mode"]) = Json::Str("dynamic".into());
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
        &["tendons", "cables", "0", "nodes"],
        "[{\"type\": \"end\", \"body\": \"A\", \"point\": [0, 0, 0]}]",
        "tendons.cables[0](tether).nodes",
        "a route of at least two nodes",
    );

    // two tendon cables of one name
    let mut d = json::loads(&base()).unwrap();
    let c = at(&mut d, &["tendons", "cables", "0"]).clone();
    if let Json::Array(a) = at(&mut d, &["tendons", "cables"]) {
        a.push(c);
    }
    let text = json::dumps(&d, &DumpOptions::compact());
    refused_text(
        &text,
        "tendons.cables[1](tether).name",
        "a name no other tendon cable has",
    );

    // a joint whose parent is missing, itself, or round a cycle
    refused(
        &["tendons", "joints"],
        "[{\"body\": \"B\", \"parent\": \"Z\"}]",
        "tendons.joints[0](B).parent",
        "the name of a body of the scene",
    );
    refused(
        &["tendons", "joints"],
        "[{\"body\": \"B\", \"parent\": \"B\"}]",
        "tendons.joints[0](B).parent",
        "B -> B",
    );
    refused(
        &["tendons", "joints"],
        "[{\"body\": \"B\", \"parent\": \"A\"}, {\"body\": \"A\", \"parent\": \"B\"}]",
        "tendons.joints[0](B).parent",
        "B -> A -> B",
    );
    // two joints for one body
    refused(
        &["tendons", "joints"],
        "[{\"body\": \"B\"}, {\"body\": \"B\", \"mu\": 0.1}]",
        "tendons.joints[1](B).body",
        "one joint entry for each body",
    );

    // a stop naming a body or a guide the scene does not have (the reader's
    // rule, kept)
    refused(
        &["scenario", "stops", "0", "body_a"],
        "\"Z\"",
        "scenario.stops[0].body_a",
        "the name of a body of the scene",
    );
    refused(
        &["scenario", "stops", "0", "face_a"],
        "\"nowhere\"",
        "scenario.stops[0].face_a",
        "the name of a face guide",
    );
    // a node, a load, a drive naming a body that is not there
    refused(
        &["tendons", "cables", "0", "nodes", "0", "body"],
        "\"Z\"",
        "tendons.cables[0](tether).nodes[0](Z).body",
        "the name of a body of the scene",
    );
    refused(
        &["scenario", "loads"],
        "[{\"body\": \"Z\", \"force\": [[0, 0, 0, -1]]}]",
        "scenario.loads[0](Z).body",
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
    *at(&mut d, &["tendons", "cables", "0", "slack"]) = Json::Int(0);
    *at(&mut d, &["tendons", "cables", "0", "pretension"]) = Json::Float(-2.0);
    let text = json::dumps(&d, &DumpOptions::compact());
    refused_text(
        &text,
        "tendons.cables[0](tether).pretension",
        "a tension >= 0",
    );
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
    let written = s.to_json();
    assert_eq!(written.matches("\"parent\": \"A\"").count(), 1, "{written}");
    let again = Scene::parse(&written, None).unwrap();
    assert_eq!(again.to_json(), written);
    // without it, or null: nothing written, the bytes of before
    let plain = Scene::parse(&base(), None).unwrap().to_json();
    assert!(!plain.contains("\"parent\": \"A\""));
    let nulled = Scene::parse(&with(&["bodies", "1", "parent"], "null"), None).unwrap();
    assert_eq!(nulled.bodies[1].parent, None);
    assert_eq!(nulled.to_json(), plain);
    // the joint parent of tendons.joints is another field: B's joint entry still names A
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

/// A slide's `mu` with no `parent` and no `drag` (rung M.6, walk 3's finding 1): the tendon
/// mode adds no friction row for it, so the stranger's block on a 30 deg incline ran
/// frictionless (6.67 N peak against 3.88 N with mu 0.3) and nothing said so.  Refused by
/// name; each way of giving the mu a meaning, or of asking for no friction, still passes.
#[test]
fn a_slides_mu_without_its_parent_is_refused() {
    let fixture =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/walk3_slide_mu.json");
    let text = std::fs::read_to_string(&fixture).unwrap();
    let s = Scene::parse(&text, Some(fixture.clone())).unwrap();
    let e = s
        .validate()
        .expect_err("the stranger's scene was not refused");
    assert_eq!(e.field, "tendons.joints[0](Block).mu");
    let msg = e.to_string();
    for says in [
        "a slide's mu takes effect against the body it slides on",
        "give the joint its parent",
        "mu 0.3 on the slide \"Block\", with no parent",
    ] {
        assert!(msg.contains(says), "{msg:?} does not say {says:?}");
    }
    // load_valid, every entry point's reader, names the file too
    let e = Scene::load_valid(&fixture).expect_err("load_valid took it");
    assert!(e.to_string().contains("walk3_slide_mu.json"), "{e}");

    let edited = |path: &[&str], value: Json| {
        let mut d = json::loads(&text).unwrap();
        *at(&mut d, path) = value;
        let t = json::dumps(&d, &DumpOptions::compact());
        Scene::parse(&t, None).unwrap().validate()
    };
    let joint = ["tendons", "joints", "0"];
    let key = |k: &'static str| [joint[0], joint[1], joint[2], k];
    // the parent named: the friction table's other body, the run the stranger's 3.84 N
    edited(&key("parent"), Json::Str("Anchor".into())).unwrap();
    // a drag: the mu is read against the world beside it
    edited(&key("drag"), Json::Float(0.1)).unwrap();
    // no friction asked for: mu 0, or friction false
    edited(&key("mu"), Json::Float(0.0)).unwrap();
    edited(&key("friction"), Json::Bool(false)).unwrap();
    // a hinge's mu is its thrust bearing's and needs no parent
    let mut d = json::loads(&text).unwrap();
    *at(&mut d, &["bodies", "1", "kind"]) = Json::Str("hinge".into());
    *at(&mut d, &["tendons", "joints", "0", "radius"]) = Json::Float(0.005);
    let t = json::dumps(&d, &DumpOptions::compact());
    Scene::parse(&t, None).unwrap().validate().unwrap();
}
