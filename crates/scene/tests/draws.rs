//! The `draw` switch (2.0.0: one set of defaults for what the viewer draws,
//! no separate presentation mode, and a switch on each element): every
//! element that draws a symbol may say whether the viewer draws it, `true`
//! or `false`; left out, the viewer's default for its kind holds
//! (`docs/viewer.md`, "What the scene controls").
//!
//! - each element's `draw` is read into the model as given, `None` where
//!   the scene leaves it out, and written back as given;
//! - it is refused by name: null, a number, a string, on a node that draws
//!   no sheave or barrel, on a joint entry that is not a screw's;
//! - every committed scene, none of which gives one, reads with no `draw`
//!   set and is written to the same bytes (ground rule 2's spirit for a
//!   field added inside a version: a scene without it means what it did).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test crate: a failed test is a panic"
)]

mod common;
use common::own_text;
use std::path::{Path, PathBuf};

use involve_scene::json::{self, DumpOptions, Json};
use involve_scene::{FORMAT_VERSION, Scene};

/// The repository's root.
fn root() -> PathBuf {
    involve_testkit::repo_root()
}

/// The fuzz root that holds every display field, `draw` on every kind
/// among them (`crates/scene/src/format.rs` writes it: its test
/// `the_fuzz_roots_display_scene_is_every_field` holds it to the table).
const EVERY_DISPLAY: &str = "fuzz/scenes/every_display/scene.json";

fn text(rel: &str) -> String {
    let p = root().join(rel);
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// `d` with `draw` set to the JSON text `value` on the object at `path`
/// (object keys, or list indices as numbers), or taken off it with `None`.
fn with_draw(d: &Json, path: &[&str], value: Option<&str>) -> Json {
    let mut d = d.clone();
    let mut v = &mut d;
    for k in path {
        v = match v {
            Json::Object(kv) => &mut kv.iter_mut().find(|(x, _)| x == k).unwrap().1,
            Json::Array(a) => &mut a[k.parse::<usize>().unwrap()],
            _ => panic!("{k}: not a list or an object"),
        };
    }
    let Json::Object(kv) = v else {
        panic!("{path:?}: not an object")
    };
    kv.retain(|(k, _)| k != "draw");
    if let Some(value) = value {
        kv.push(("draw".into(), json::loads(value).unwrap()));
    }
    d
}

/// `d` with every `draw` taken off, anywhere in it.
fn without_draws(d: &Json) -> Json {
    match d {
        Json::Object(kv) => Json::Object(
            kv.iter()
                .filter(|(k, _)| k != "draw")
                .map(|(k, v)| (k.clone(), without_draws(v)))
                .collect(),
        ),
        Json::Array(a) => Json::Array(a.iter().map(without_draws).collect()),
        x => x.clone(),
    }
}

fn read(d: &Json) -> Result<Scene, involve_scene::SceneError> {
    let s = Scene::parse(&json::dumps(d, &DumpOptions::scene()), None)?;
    s.validate()?;
    Ok(s)
}

/// Each kind's `draw` as the model holds it, in one list: the cords, their
/// wrap and drum nodes, the joint entries, the point springs, the joint
/// springs, the couplings, the pins, the slots, the laws, the force laws,
/// the stops, the contacts and the loads (2.0.0).
fn draws(s: &Scene) -> Vec<(String, Option<bool>)> {
    let mut out = Vec::new();
    let t = s.tendons.as_ref().unwrap();
    for (i, c) in t.cables.iter().enumerate() {
        out.push((format!("cords[{i}]"), c.looks.draw));
        for (k, n) in c.nodes.iter().enumerate() {
            out.push((format!("cords[{i}].nodes[{k}]"), n.looks.draw));
        }
    }
    for (i, x) in t.joints.iter().enumerate() {
        out.push((format!("joints[{i}]"), x.looks.draw));
    }
    for x in &t.springs {
        out.push((format!("springs {}", x.name), x.draw));
    }
    for x in &t.joint_springs {
        out.push((format!("springs {}", x.name), x.draw));
    }
    for x in &t.couplings {
        out.push((format!("couplings {}", x.name), x.looks.draw));
    }
    for x in &t.pins {
        out.push((format!("pins {}", x.name), x.looks.draw));
    }
    for x in &t.slots {
        out.push((format!("slots {}", x.name), x.looks.draw));
    }
    assert_eq!(t.laws.len(), t.law_looks.len(), "a draw for each law");
    for (x, d) in t.laws.iter().zip(&t.law_looks) {
        out.push((format!("laws {}", x.name), d.draw));
    }
    for x in &t.forces {
        out.push((format!("forces {}", x.name), x.looks.draw));
    }
    for (i, x) in s.scenario.stops.iter().enumerate() {
        out.push((format!("stops[{i}]"), x.looks.draw));
    }
    for x in &s.scenario.contacts {
        out.push((format!("contacts {}", x.name), x.looks.draw));
    }
    // a load's arrow (2.0.0)
    for (i, x) in s.scenario.loads.iter().enumerate() {
        out.push((format!("loads[{i}]"), x.looks.draw));
    }
    out
}

/// Each kind's `draw` is read as given (both values among them), and the
/// scene is written back to its own bytes; with every `draw` taken off,
/// each is `None` and the scene is written to the same bytes less them.
#[test]
fn each_kinds_draw_is_read_and_written_as_given() {
    let t = text(EVERY_DISPLAY);
    let s = Scene::parse(&t, None).unwrap();
    s.validate().unwrap();
    assert_eq!(s.to_json(), t, "{EVERY_DISPLAY}: written to its own bytes");
    let got: Vec<(String, Option<bool>)> =
        draws(&s).into_iter().filter(|(_, d)| d.is_some()).collect();
    let want = [
        ("cords[0]", true),
        ("cords[0].nodes[2]", false),
        ("cords[0].nodes[3]", true),
        ("joints[2]", true),
        ("springs return", true),
        ("springs lid", false),
        ("couplings mesh", false),
        ("pins knuckle", true),
        ("slots slot", false),
        ("laws lift", false),
        ("forces catch", true),
        ("stops[0]", true),
        ("contacts touch", true),
        ("loads[0]", true),
    ];
    let want: Vec<(String, Option<bool>)> = want
        .iter()
        .map(|(k, d)| ((*k).to_string(), Some(*d)))
        .collect();
    assert_eq!(got, want);
    for (k, d) in &got {
        println!("{k}: draw {d:?}");
    }
    let bare = without_draws(&json::loads(&t).unwrap());
    let s = read(&bare).unwrap();
    assert!(draws(&s).iter().all(|(_, d)| d.is_none()));
    assert_eq!(
        s.to_json(),
        json::dumps(&bare, &DumpOptions::scene()),
        "the scene less its draws, written as given"
    );
}

/// `draw` is refused by name where it is not a boolean, and where the
/// element draws nothing it could switch: a `via` or an `end` node (no
/// sheave or barrel), a joint entry on a body that is not a screw (no
/// thread).
#[test]
fn draw_is_refused_by_name() {
    let d = json::loads(&text(EVERY_DISPLAY)).unwrap();
    for (path, value, says) in [
        (&["stops", "0"][..], "null", "stops[0]"),
        (&["stops", "0"][..], "1", "true or false"),
        (&["contacts", "0"][..], "\"yes\"", "true or false"),
        (&["cords", "0"][..], "0", "true or false"),
        (&["springs", "0"][..], "null", "springs[0]"),
        (&["laws", "0"][..], "\"false\"", "true or false"),
        (&["forces", "0"][..], "[]", "true or false"),
        (&["couplings", "0"][..], "{}", "true or false"),
        (&["pins", "0"][..], "null", "pins[0]"),
        (&["slots", "0"][..], "2", "true or false"),
        (&["loads", "0"][..], "null", "loads[0]"),
        (&["loads", "0"][..], "\"no\"", "true or false"),
        (
            &["cords", "0", "nodes", "0"][..],
            "true",
            "no draw on an end node",
        ),
        (
            &["cords", "0", "nodes", "1"][..],
            "false",
            "no draw on a via node",
        ),
        (
            &["joints", "0"][..],
            "true",
            "no draw: a screw's thread only",
        ),
    ] {
        let e = read(&with_draw(&d, path, Some(value)))
            .err()
            .unwrap_or_else(|| panic!("{path:?}: draw {value} read"))
            .to_string();
        assert!(e.contains(says), "{path:?} draw {value}: {e}");
        assert!(e.contains("draw"), "{path:?} draw {value}: {e}");
        println!("{path:?} draw {value}: {}", e.lines().next().unwrap_or(""));
    }
}

/// A load's `color` (2.0.0): read as given (its arrow's colour), written
/// back as given, and refused by name where it is not a `#rrggbb` colour,
/// as every other element's `color` is.
#[test]
fn a_loads_colour_is_read_and_refused_by_name() {
    let d = json::loads(&text(EVERY_DISPLAY)).unwrap();
    let s = read(&d).unwrap();
    assert_eq!(s.scenario.loads[0].looks.color.as_deref(), Some("#aa6600"));
    assert_eq!(s.scenario.loads[0].looks.draw, Some(true));
    let set = |value: &str| {
        let mut d = d.clone();
        let Json::Object(top) = &mut d else {
            panic!("an object")
        };
        let (_, Json::Array(loads)) = top.iter_mut().find(|(k, _)| k == "loads").unwrap() else {
            panic!("a loads list")
        };
        let Json::Object(kv) = &mut loads[0] else {
            panic!("a load")
        };
        kv.retain(|(k, _)| k != "color");
        kv.push(("color".into(), json::loads(value).unwrap()));
        d
    };
    for bad in ["\"#aa660\"", "\"orange\"", "null", "3"] {
        let e = read(&set(bad))
            .err()
            .unwrap_or_else(|| panic!("color {bad} read"))
            .to_string();
        assert!(e.contains("loads[0]"), "color {bad}: {e}");
        assert!(e.contains("color"), "color {bad}: {e}");
        println!("loads[0].color {bad}: {}", e.lines().next().unwrap_or(""));
    }
}

/// Every scene under the root that `rel` names, recursively.
fn scenes_under(d: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![d.to_path_buf()];
    while let Some(x) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&x) else {
            continue;
        };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "json") {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

/// "Scenes with draw absent stay byte-identical through a read and a
/// write": every committed version-19 scene (the golden runs,
/// the cases, the design scenes, the fixtures, the examples, the e2e
/// fixtures, the fuzz roots) but the one that gives `draw` on purpose
/// reads with no `draw` set, and its written form is a fixed point; each
/// in Involve's written form (the golden runs, the fuzz roots) is written
/// to its own bytes.  The digest of every written form is printed: the
/// same on the tree before `draw` was added (`e2e3e54c`, the test run on
/// that tree) and after it.
#[test]
fn draw_absent_leaves_every_scene_byte_identical() {
    let root = root();
    let dirs = [
        "tests/golden",
        "tests/cases",
        "tests/design",
        "tests/fixtures",
        "docs/examples",
        "ui/e2e",
        "fuzz/scenes",
        "crates/scene/tests/fixtures",
    ];
    let (mut n, mut own) = (0, 0);
    let mut all = involve_testkit::Sha256::default();
    for p in dirs.iter().flat_map(|d| scenes_under(&root.join(d))) {
        let t = std::fs::read_to_string(&p).unwrap();
        let Ok(d) = json::loads(&t) else { continue };
        if !matches!(d.get("involve_scene"), Some(Json::Int(v)) if *v == FORMAT_VERSION) {
            continue;
        }
        let Ok(s) = Scene::parse(&t, Some(p.clone())) else {
            continue;
        };
        let rel = p.strip_prefix(&root).unwrap_or(&p).to_path_buf();
        // the fuzz root that gives every display field gives `draw` on purpose (the test
        // above), and so does the e2e showing fixture's latch stop (2.0.0): neither is in
        // the digest, so the digest is the same on the tree before `draw` was added
        if rel.ends_with("every_display/scene.json") {
            continue;
        }
        if t.contains("\"draw\"") {
            assert!(rel.starts_with("ui/e2e"), "{}: gives draw", rel.display());
            continue;
        }
        if s.tendons.is_some() {
            assert!(
                draws(&s).iter().all(|(_, d)| d.is_none()),
                "{}: a draw set",
                rel.display()
            );
        }
        let written = own_text(&s);
        assert!(!written.contains("\"draw\""), "{}", rel.display());
        let again = Scene::parse(&written, None).unwrap();
        assert_eq!(
            own_text(&again),
            written,
            "{}: a fixed point",
            rel.display()
        );
        if rel.starts_with("tests/golden") || rel.starts_with("fuzz/scenes") {
            assert_eq!(written, t, "{}: read and written", rel.display());
            own += 1;
        }
        all.update(rel.to_string_lossy().as_bytes());
        all.update(written.as_bytes());
        n += 1;
    }
    println!(
        "{n} version-19 scenes with no draw written as before, {own} of them to their own bytes; \
         the written forms' digest {}",
        all.hex()
    );
    assert!(n > 100 && own > 10, "{n} scenes, {own} in the written form");
}
