//! A scene's pins and slots in the viewer (rung W.6, 1.13.0, goal-v1.13.0's
//! item 6, its server half): `/api/nodes?pins=1` and `/api/turns?pins=1`,
//! as `couplings.rs` holds the couplings.
//!
//! The scenes are the ladder's loop cases (`tests/cases/`, W.1): the
//! `fourbar` (a crank-rocker closed by one pin, `coupler_rocker`), and the
//! `crank_slider` with its pin made a slot (the slider's point held on the
//! rod's line through the rod's end, the slot's line along the rod: rung
//! W.4's own variant in `crates/involve/tests/outputs.rs`).  The test runs
//! each with the tendon mode (the four-bar its whole turn, the slotted
//! crank an eighth of its stroke, as W.4's variant runs a part of it), and
//! writes their trajectory.npz
//! and tendon.npz with the run's own writers beside a copy of the scene
//! (W.4's `pin_reaction` and `slot_reaction`, named by `meta.pins` and
//! `meta.slots`, each entry `{name, normals}`); a second root holds the
//! scene alone.
//!
//! - `/api/nodes?pins=1` adds, in a scene with a pin, a last field `pins`,
//!   and in a scene with a slot a last field `slots`: each one by name in
//!   the scene's order, its bodies by name and index, its points in their
//!   bodies' frames as the scene writes them, its axis (and a slot's line)
//!   made unit; the same for the scene alone and its run;
//! - `/api/turns?pins=1` adds the same keys: each one's `normals` (the
//!   meta's) and its `reaction`, a series a normal, tendon.npz's own
//!   columns number for number (and the run's own values as the solver
//!   kept them);
//! - without it, with `pins=0`, or in a scene or a run with neither, each
//!   answer is what it was, byte for byte, and the answer with it is that
//!   answer with the fields added;
//! - `pins` is read as `springs` is: `-1`, `x`, empty or a fraction is 422
//!   naming it, on both endpoints;
//! - both are bounded: the scene's answer within 1,048,576 values (at its
//!   edge), the series' arrays within `VIEW_FIELDS_MAX` bytes (at its edge)
//!   and its values counted in the turns' cap; a scene whose pins or slots
//!   are not the file's, and a meta entry that is not `{name, normals}` as
//!   its kind has them, are refused naming the file.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::float_cmp,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

mod common;

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use involve_scene::Scene;
use involve_scene::json::{DumpOptions, Json, dumps, loads};
use involve_viewer::app::{App, TURNS_VALUES_MAX};
use involve_viewer::turns::{Pins, Src};

/// A ladder case's scene text (`tests/cases/<name>/scene.json`).
fn ladder(name: &str) -> String {
    let p = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/cases")
        .join(name)
        .join("scene.json");
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// The scene's `scenario.duration` replaced by `over` of it (the runs here
/// are shortened: the comparison holds on any run).
fn shortened(text: &str, over: f64) -> String {
    let sc = loads(text).unwrap();
    let d = sc
        .get("scenario")
        .and_then(|s| s.get("duration"))
        .and_then(Json::as_f64)
        .unwrap();
    let from = format!("\"duration\": {d},");
    assert_eq!(text.matches(&from).count(), 1, "{from}");
    text.replace(&from, &format!("\"duration\": {},", d / over))
}

/// The four-bar, its whole turn as the ladder runs it.
fn fourbar() -> String {
    ladder("fourbar")
}

/// The crank-slider with its pin made a slot (W.4's variant, outputs.rs'
/// `a_slot_run_writes_its_reaction_named_by_the_meta`): the slider's origin
/// held on the rod's line through the rod's end, along the rod, an eighth
/// of its stroke.
fn slotted() -> String {
    let text = ladder("crank_slider");
    let sc = loads(&text).unwrap();
    let Some(Json::Array(pins)) = sc.get("pins") else {
        panic!("crank_slider's pins")
    };
    let rod_end = pins[0]
        .get("point_a")
        .and_then(|p| match p {
            Json::Array(a) => a[0].as_f64(),
            _ => None,
        })
        .unwrap();
    let slot = format!(
        "{{\"name\": \"rod_slot\", \"body_a\": \"Slider\", \"point_a\": [0, 0, 0], \
         \"body_b\": \"Rod\", \"line_point\": [{rod_end}, 0, 0], \"line_dir\": [2, 0, 0], \
         \"axis\": [0, -3, 0]}}"
    );
    // the pin swapped for the slot in the document, in the section's own
    // place (rung AN.6: `pins` and `slots` are top-level sections of
    // version 19, the scene written one item a line)
    let text = common::edited(&text, |doc| {
        let Json::Object(top) = doc else {
            panic!("a scene is an object")
        };
        let pins = top.iter_mut().find(|(k, _)| k == "pins").unwrap();
        assert!(matches!(&pins.1, Json::Array(a) if a.len() == 1), "one pin");
        *pins = ("slots".to_string(), Json::Array(vec![common::json(&slot)]));
    });
    assert!(
        text.contains("rod_slot") && !text.contains("rod_slider"),
        "{text}"
    );
    shortened(&text, 8.0)
}

/// A case's scene text by its name here.
fn case_text(case: &str) -> String {
    match case {
        "fourbar" => fourbar(),
        "slotted" => slotted(),
        other => panic!("{other}: not a case of this file"),
    }
}

/// A root holding the scene (`scene.json`) alone.
fn root(name: &str, text: &str) -> PathBuf {
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), name);
    std::fs::write(dir.join("scene.json"), text).unwrap();
    dir
}

/// A case's run, made once a case for the file's tests, and the reactions
/// the run kept (`Run::reactions`, a frame each: two a pin, then one a
/// slot), which `write_tendon_npz` wrote.
type Kept = (PathBuf, Vec<Vec<f64>>);

fn case_run(case: &'static str) -> &'static Kept {
    static FOURBAR: OnceLock<Kept> = OnceLock::new();
    static SLOTTED: OnceLock<Kept> = OnceLock::new();
    let cell = match case {
        "fourbar" => &FOURBAR,
        "slotted" => &SLOTTED,
        other => panic!("{other}: not a case of this file's runs"),
    };
    cell.get_or_init(|| {
        let dir =
            involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), &format!("pins-{case}-run"));
        std::fs::write(dir.join("scene.json"), case_text(case)).unwrap();
        let sc = Scene::load(dir.join("scene.json")).unwrap();
        let r = involve_tendon::run(&sc, None, None).unwrap();
        assert!(r.error.is_none(), "{:?}", r.error);
        involve_output::trajectory::write_trajectory_npz(&dir.join("trajectory.npz"), &r).unwrap();
        involve_output::tendon::write_tendon_npz(&dir.join("tendon.npz"), &r).unwrap();
        (dir, r.reactions.clone())
    })
}

/// A root of its own holding a copy of a case's run (its scene,
/// trajectory and tendon file), the scene's text replaced by `text` when
/// given.
fn case_root(case: &'static str, name: &str, text: Option<&str>) -> PathBuf {
    let (src, _) = case_run(case);
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), name);
    for f in ["scene.json", "trajectory.npz", "tendon.npz"] {
        std::fs::copy(src.join(f), dir.join(f)).unwrap();
    }
    if let Some(t) = text {
        std::fs::write(dir.join("scene.json"), t).unwrap();
    }
    dir
}

/// The ids `/api/runs` lists of a kind ("scene" or "trajectory"), escaped
/// for a query.
fn id_of(app: &App, kind: &str) -> String {
    let r = app.handle("GET", "/api/runs", "");
    let runs = loads(&String::from_utf8_lossy(&r.body)).unwrap();
    let Some(Json::Array(list)) = runs.get("runs") else {
        panic!("{runs:?}")
    };
    list.iter()
        .filter(|r| r.get("kind").and_then(Json::as_str) == Some(kind))
        .find_map(|r| r.get("id").and_then(Json::as_str))
        .unwrap_or_else(|| panic!("no {kind} in {runs:?}"))
        .replace('/', "%2F")
}

fn answer(app: &App, path: &str, query: &str) -> (u16, String) {
    let r = app.handle("GET", path, query);
    (r.status, String::from_utf8_lossy(&r.body).into_owned())
}

fn ok(app: &App, path: &str, query: &str) -> String {
    let (status, body) = answer(app, path, query);
    assert_eq!(status, 200, "{path}?{query}: {body}");
    body
}

fn list(body: &str, key: &str) -> Vec<Json> {
    match loads(body).unwrap().get(key) {
        Some(Json::Array(s)) => s.clone(),
        other => panic!("no {key} list: {other:?} in {body}"),
    }
}

fn v3(j: Option<&Json>) -> [f64; 3] {
    let Some(Json::Array(a)) = j else {
        panic!("{j:?}")
    };
    assert_eq!(a.len(), 3, "{a:?}");
    [0, 1, 2].map(|k| a[k].as_f64().unwrap())
}

fn int(j: &Json, k: &str) -> usize {
    match j.get(k) {
        Some(Json::Int(n)) => usize::try_from(*n).unwrap(),
        other => panic!("{k}: {other:?}"),
    }
}

fn text<'a>(j: &'a Json, k: &str) -> &'a str {
    j.get(k)
        .and_then(Json::as_str)
        .unwrap_or_else(|| panic!("{k}: {j:?}"))
}

fn keys(j: &Json) -> Vec<String> {
    let Json::Object(o) = j else { panic!("{j:?}") };
    o.iter().map(|(k, _)| k.clone()).collect()
}

/// The protocol's fields of a pin in `/api/nodes`, in order.
const PIN_KEYS: [&str; 8] = [
    "name",
    "body_a",
    "body_a_index",
    "point_a",
    "body_b",
    "body_b_index",
    "point_b",
    "axis",
];

/// The protocol's fields of a slot in `/api/nodes`, in order.
const SLOT_KEYS: [&str; 9] = [
    "name",
    "body_a",
    "body_a_index",
    "point_a",
    "body_b",
    "body_b_index",
    "line_point",
    "line_dir",
    "axis",
];

/// `v` made unit, as the answer gives a direction.
fn unit(v: [f64; 3]) -> [f64; 3] {
    let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    v.map(|x| x / n)
}

/// A body's index in the scene.
fn index_of(sc: &Scene, name: &str) -> usize {
    sc.bodies.iter().position(|b| b.name == name).unwrap()
}

/// The pins and slots of a case as `/api/nodes?pins=1` answers them: every
/// field in the protocol's order, the points bit for bit as the scene
/// writes them, the bodies' indices the scene's, the directions the
/// scene's made unit (each within an ulp a component of the quotient here).
fn check_against_scene(case: &str, body: &str) {
    let sc = Scene::parse(&case_text(case), None).unwrap();
    let td = sc.tendons.as_ref().unwrap();
    let doc = loads(body).unwrap();
    assert_eq!(
        doc.get("pins").is_some(),
        !td.pins.is_empty(),
        "{case}: pins only with one"
    );
    assert_eq!(
        doc.get("slots").is_some(),
        !td.slots.is_empty(),
        "{case}: slots only with one"
    );
    let close = |a: [f64; 3], b: [f64; 3]| {
        a.iter()
            .zip(b)
            .all(|(x, y)| (x - y).abs() <= f64::EPSILON * y.abs().max(1.0))
    };
    if !td.pins.is_empty() {
        let ps = list(body, "pins");
        assert_eq!(ps.len(), td.pins.len());
        for (j, p) in ps.iter().zip(&td.pins) {
            assert_eq!(keys(j), PIN_KEYS, "{case}: the fields in order");
            assert_eq!(text(j, "name"), p.name);
            assert_eq!(text(j, "body_a"), p.body_a);
            assert_eq!(text(j, "body_b"), p.body_b);
            assert_eq!(int(j, "body_a_index"), index_of(&sc, &p.body_a));
            assert_eq!(int(j, "body_b_index"), index_of(&sc, &p.body_b));
            assert_eq!(
                v3(j.get("point_a")).map(f64::to_bits),
                p.point_a.map(f64::to_bits)
            );
            assert_eq!(
                v3(j.get("point_b")).map(f64::to_bits),
                p.point_b.map(f64::to_bits)
            );
            let axis = v3(j.get("axis"));
            assert!(close(axis, unit(p.axis)), "{axis:?} against {:?}", p.axis);
        }
    }
    if !td.slots.is_empty() {
        let ss = list(body, "slots");
        assert_eq!(ss.len(), td.slots.len());
        for (j, s) in ss.iter().zip(&td.slots) {
            assert_eq!(keys(j), SLOT_KEYS, "{case}: the fields in order");
            assert_eq!(text(j, "name"), s.name);
            assert_eq!(int(j, "body_a_index"), index_of(&sc, &s.body_a));
            assert_eq!(int(j, "body_b_index"), index_of(&sc, &s.body_b));
            assert_eq!(
                v3(j.get("point_a")).map(f64::to_bits),
                s.point_a.map(f64::to_bits)
            );
            assert_eq!(
                v3(j.get("line_point")).map(f64::to_bits),
                s.line_point.map(f64::to_bits)
            );
            assert!(close(v3(j.get("line_dir")), unit(s.line_dir)));
            assert!(close(v3(j.get("axis")), unit(s.axis)));
        }
    }
}

/// `/api/nodes?pins=1` on each case's scene alone and its run: the same
/// answer, its pins and slots the scene's.  The slot's scene gives its
/// line as `[2, 0, 0]` and its axis as `[0, -3, 0]`: the answer makes them
/// unit, `[1, 0, 0]` and `[0, -1, 0]` exactly.
#[test]
fn a_pin_scene_alone_and_its_run_answer_the_same_pins_and_slots() {
    for case in ["fourbar", "slotted"] {
        let mut answers = Vec::new();
        for kind in ["scene", "trajectory"] {
            let dir = if kind == "scene" {
                root(&format!("pins-{case}-nodes-alone"), &case_text(case))
            } else {
                case_root(case, &format!("pins-{case}-nodes-run"), None)
            };
            let app = App::new(std::slice::from_ref(&dir), None);
            let id = id_of(&app, kind);
            let body = ok(&app, "/api/nodes", &format!("run={id}&pins=1"));
            check_against_scene(case, &body);
            answers.push(body);
        }
        assert_eq!(
            answers[0], answers[1],
            "{case}: the scene alone and its run"
        );
        println!(
            "{case}: {}",
            &answers[0][answers[0].rfind(",\"").map_or(0, |i| i + 1)..]
        );
    }
    let dir = root("pins-slotted-unit", &slotted());
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "scene");
    let s = &list(
        &ok(&app, "/api/nodes", &format!("run={id}&pins=1")),
        "slots",
    )[0];
    assert_eq!(v3(s.get("line_dir")), [1.0, 0.0, 0.0]);
    assert_eq!(v3(s.get("axis")), [0.0, -1.0, 0.0]);
}

/// An npz's float64 array, with its shape.
fn npz_f64(p: &Path, k: &str) -> (Vec<f64>, Vec<usize>) {
    let mut z = involve_viewer::npz::Npz::open(p).unwrap();
    let a = z.array(k).unwrap();
    (a.to_f64().unwrap(), a.shape.clone())
}

/// A tendon.npz's meta.
fn npz_meta(p: &Path) -> Json {
    let mut z = involve_viewer::npz::Npz::open(p).unwrap();
    loads(&z.array("meta").unwrap().to_str().unwrap()).unwrap()
}

/// A series' values.
fn series(j: &Json) -> Vec<f64> {
    let Json::Array(v) = j else { panic!("{j:?}") };
    v.iter().map(|x| x.as_f64().unwrap()).collect()
}

/// An entry's `reaction` series.
fn reaction(r: &Json) -> Vec<Vec<f64>> {
    let Some(Json::Array(s)) = r.get("reaction") else {
        panic!("{r:?}")
    };
    s.iter().map(series).collect()
}

/// `/api/turns?pins=1` on the four-bar's and the slotted crank's runs:
/// each pin and slot by its meta name, its `normals` the meta's bit for
/// bit, its `reaction` a series a normal, the file's own `pin_reaction`
/// (two columns a pin, side by side) and `slot_reaction` number for number
/// (bit for bit), and the run's own values as the solver kept them; after
/// the couplings' series when both are asked; a window of the run its
/// frames; the values counted in the answer's cap; the scene alone has no
/// frames (404).
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one test, its checks in the order the protocol states them"
)]
fn the_pins_series_is_the_files_columns_number_for_number() {
    for (case, key, array, k) in [
        ("fourbar", "pins", "pin_reaction", 2),
        ("slotted", "slots", "slot_reaction", 1),
    ] {
        let (_, kept) = case_run(case);
        let dir = case_root(case, &format!("pins-{case}-series"), None);
        let app = App::new(std::slice::from_ref(&dir), None);
        let id = id_of(&app, "trajectory");
        let tendon = dir.join("tendon.npz");
        let (file, shape) = npz_f64(&tendon, array);
        let (frames, width) = (shape[0], shape[1]);
        assert_eq!(width, k, "{case}: one {key} of {k} components");
        assert_eq!(kept.len(), frames, "a frame of the run's own a frame");
        let meta = npz_meta(&tendon);
        let other = if key == "pins" { "slots" } else { "pins" };
        assert!(meta.get(other).is_none(), "{case}: no meta.{other}");
        let body = loads(&ok(
            &app,
            "/api/turns",
            &format!("run={id}&couplings=1&pins=1"),
        ))
        .unwrap();
        let Json::Object(items) = &body else { panic!() };
        let order: Vec<&str> = items.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(&order[order.len() - 2..], ["couplings", key], "{order:?}");
        assert!(
            body.get(other).is_none(),
            "{case}: no {other} in the answer"
        );
        assert_eq!(int(&body, "first"), 0);
        let count = int(&body, "count");
        assert_eq!(count, frames, "the whole run within the cap");
        let Some(Json::Array(entries)) = body.get(key) else {
            panic!()
        };
        let Some(Json::Array(meta_entries)) = meta.get(key) else {
            panic!("meta.{key}")
        };
        assert_eq!(entries.len(), meta_entries.len());
        let mut compared = 0;
        for (j, (r, m)) in entries.iter().zip(meta_entries).enumerate() {
            assert_eq!(keys(r), ["name", "normals", "reaction"]);
            assert_eq!(r.get("name"), m.get("name"), "meta.{key}'s name");
            let Some(Json::Array(normals)) = r.get("normals") else {
                panic!()
            };
            let Some(Json::Array(mn)) = m.get("normals") else {
                panic!()
            };
            assert_eq!(normals.len(), k);
            for (a, b) in normals.iter().zip(mn) {
                assert_eq!(v3(Some(a)).map(f64::to_bits), v3(Some(b)).map(f64::to_bits));
            }
            let rs = reaction(r);
            assert_eq!(rs.len(), k, "a series a normal");
            for (c, s) in rs.iter().enumerate() {
                assert_eq!(s.len(), frames);
                for (f, x) in s.iter().enumerate() {
                    let col = j * k + c;
                    assert_eq!(
                        x.to_bits(),
                        file[f * width + col].to_bits(),
                        "{case} {key}[{j}] component {c} frame {f}"
                    );
                    // the run kept a frame's pins then slots: each case has
                    // one kind, so its columns are the kept row's
                    assert_eq!(x.to_bits(), kept[f][col].to_bits(), "the run's own");
                    compared += 1;
                }
            }
        }
        let peak = entries
            .iter()
            .flat_map(reaction)
            .flatten()
            .fold(0.0_f64, |m, x| m.max(x.abs()));
        assert!(peak > 0.0, "{case}: a loop under load holds by a force");
        println!(
            "{case}: {frames} frames x {width} {array} columns, {compared} values bit for bit; \
             peak |component| {peak} N"
        );
        // a window of the run: the file's frames from `first`
        let first = 3;
        let win = loads(&ok(
            &app,
            "/api/turns",
            &format!("run={id}&start={first}&count=5&pins=1"),
        ))
        .unwrap();
        let Some(Json::Array(window)) = win.get(key) else {
            panic!()
        };
        let got = &reaction(&window[0])[k - 1];
        assert_eq!(got.len(), 5);
        for (i, x) in got.iter().enumerate() {
            assert_eq!(x.to_bits(), file[(first + i) * width + k - 1].to_bits());
        }
        // the cap counts the components a frame: a count past it is clamped
        // to as many frames as fit
        let all = loads(&ok(
            &app,
            "/api/turns",
            &format!("run={id}&count=1000000000&pins=1"),
        ))
        .unwrap();
        let clamped = int(&all, "count");
        assert!(
            clamped * width <= TURNS_VALUES_MAX && clamped == frames,
            "{clamped}"
        );
    }
    // the scene alone, in a root of its own
    let alone = root("pins-series-alone", &fourbar());
    let app = App::new(std::slice::from_ref(&alone), None);
    let sid = id_of(&app, "scene");
    let (s, b) = answer(&app, "/api/turns", &format!("run={sid}&pins=1"));
    assert_eq!(s, 404, "{b}");
}

/// The fields added at the end, and nothing else moved: for each base query
/// of both endpoints, `pins=0` and no parameter answer the same bytes,
/// `pins=7` the same as `pins=1`, and that answer is the plain one with a
/// last field `pins` (the four-bar) or `slots` (the slotted crank).
#[test]
fn without_pins_the_answer_is_what_it_was_and_with_it_the_fields_are_added() {
    for (case, key) in [("fourbar", "pins"), ("slotted", "slots")] {
        let dir = case_root(case, &format!("pins-{case}-bytes"), None);
        let app = App::new(std::slice::from_ref(&dir), None);
        let id = id_of(&app, "trajectory");
        let cases = [
            ("/api/turns", ""),
            ("/api/turns", "&joints=1&rates=1"),
            ("/api/turns", "&springs=1&twists=1&runners=1&couplings=1"),
            ("/api/nodes", ""),
            ("/api/nodes", "&bends=1"),
            ("/api/nodes", "&springs=1&looks=1&twists=1&couplings=1"),
        ];
        for (path, base) in cases {
            let q = format!("run={id}{base}");
            let plain = ok(&app, path, &q);
            assert_eq!(plain, ok(&app, path, &format!("{q}&pins=0")), "{path}?{q}");
            assert!(
                !plain.contains("\"pins\"") && !plain.contains("\"slots\""),
                "{plain}"
            );
            let with = ok(&app, path, &format!("{q}&pins=1"));
            // any value above 0 is 1, as springs reads it
            assert_eq!(with, ok(&app, path, &format!("{q}&pins=7")), "{path}?{q}");
            let open = plain.trim_end().strip_suffix('}').unwrap();
            assert!(with.starts_with(open), "{plain}\n{with}");
            let Json::Object(o) = loads(&with).unwrap() else {
                panic!()
            };
            assert_eq!(o.last().map(|(k, _)| k.as_str()), Some(key), "last");
            assert_eq!(
                o.len(),
                keys(&loads(&plain).unwrap()).len() + 1,
                "one field"
            );
        }
    }
}

#[test]
fn pins_is_refused_by_name_as_springs_is() {
    let dir = case_root("fourbar", "pins-refused", None);
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "trajectory");
    for path in ["/api/nodes", "/api/turns"] {
        for bad in ["-1", "x", "", "1.5"] {
            let (status, body) = answer(&app, path, &format!("run={id}&pins={bad}"));
            assert_eq!(status, 422, "{path} pins={bad}: {body}");
            assert!(body.contains("\"pins\""), "{path} pins={bad}: {body}");
            // the same refusal springs gets, its name in place
            let (s2, b2) = answer(&app, path, &format!("run={id}&springs={bad}"));
            assert_eq!(s2, 422);
            assert_eq!(body, b2.replace("springs", "pins"), "{path} {bad}");
        }
    }
}

/// A scene and a run without a pin or a slot (the smoke subset's spring
/// run, a tendon run with none, which writes no `meta.pins` or
/// `meta.slots`): both answer what they did without the parameter, byte
/// for byte (the pass line's "only in a scene with one").
#[test]
fn a_scene_and_a_run_without_a_pin_answer_what_they_did() {
    let src = involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1/spring");
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "pins-none");
    for e in std::fs::read_dir(&src).unwrap().flatten() {
        std::fs::copy(e.path(), dir.join(e.file_name())).unwrap();
    }
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "trajectory");
    for path in ["/api/turns", "/api/nodes"] {
        let plain = ok(&app, path, &format!("run={id}&springs=1"));
        let with = ok(&app, path, &format!("run={id}&springs=1&pins=1"));
        assert_eq!(plain, with, "{path}");
    }
}

/// The series' bound at its edge: the run reads within the bytes its
/// array takes, and is refused one byte under them, naming the file, the
/// frames, the pins and slots and the bytes, before any array is read.
#[test]
fn the_pins_series_holds_to_its_bound_at_its_edge() {
    for (case, width) in [("fourbar", 2), ("slotted", 1)] {
        let (dir, _) = case_run(case);
        let sc = Scene::load(dir.join("scene.json")).unwrap();
        let path = dir.join("tendon.npz");
        let (_, shape) = npz_f64(&path, "t");
        let frames = shape[0];
        let bytes = (frames * width * 8) as u64;
        let r = Pins::read_within(Src::File(&path), &path, &sc, frames, bytes).unwrap();
        assert_eq!(r.per_frame(), width);
        let e = Pins::read_within(Src::File(&path), &path, &sc, frames, bytes - 1).unwrap_err();
        let (np, ns) = (r.pins.len(), r.slots.len());
        for word in [
            path.display().to_string(),
            format!("{frames} frames of {np} pins' and {ns} slots' reactions"),
            format!("{bytes} bytes"),
            format!("viewer's {}", bytes - 1),
        ] {
            assert!(e.0.contains(&word), "{word} in {}", e.0);
        }
        println!(
            "{case}: {frames} frames read within {bytes} bytes, refused at {}: {}",
            bytes - 1,
            e.0
        );
        assert_eq!(Pins::read(Src::File(&path), &path, &sc, frames).unwrap(), r);
        let e = Pins::read(Src::File(&path), &path, &sc, frames + 1).unwrap_err();
        assert!(e.0.contains("float64"), "{}", e.0);
    }
}

/// A scene whose pins or slots are not the file's, refused naming the
/// file: the four-bar's pin renamed in the scene beside its run; the
/// slotted crank's scene beside the four-bar's run (a slot the file does
/// not have, and a pin it has that the scene does not).  The turns alone
/// still answer.
#[test]
fn a_mismatch_with_the_file_is_refused_naming_it() {
    let renamed = fourbar().replace("\"coupler_rocker\"", "\"other\"");
    assert!(renamed.contains("\"other\""));
    let dir = case_root("fourbar", "pins-mismatch", Some(&renamed));
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "trajectory");
    ok(&app, "/api/turns", &format!("run={id}"));
    let (s, b) = answer(&app, "/api/turns", &format!("run={id}&pins=1"));
    assert_eq!(s, 422, "{b}");
    for word in [
        "tendon.npz",
        "meta.pins is not the scene's pins",
        "\\\"coupler_rocker\\\", the scene's \\\"other\\\"",
    ] {
        assert!(b.contains(word), "{word} in {b}");
    }
    println!("{b}");
    // a scene with no pin beside a run with one (the four-bar with its pin
    // taken out: the same cords, so the turns still answer): meta.pins is
    // not its
    let none = without_pin();
    assert!(Scene::parse(&none, None).is_ok());
    let dir = case_root("fourbar", "pins-mismatch-none", Some(&none));
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "trajectory");
    let (s, b) = answer(&app, "/api/turns", &format!("run={id}&pins=1"));
    assert_eq!(s, 422, "{b}");
    assert!(
        b.contains("meta.pins is not the scene's pins (1 pins against the scene's 0)"),
        "{b}"
    );
    // a slot the file has no list of
    let (src, _) = case_run("fourbar");
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "pins-mismatch-slot");
    for f in ["trajectory.npz", "tendon.npz"] {
        std::fs::copy(src.join(f), dir.join(f)).unwrap();
    }
    // the four-bar's own pin kept, a slot added the run never had
    // (in the document: rung AN.6's version 19, `slots` a top-level
    // section the four-bar has none of)
    let with_slot = common::edited(&fourbar(), |doc| {
        assert!(doc.get("slots").is_none());
        common::put(
            doc,
            "",
            "slots",
            common::json(
                "[{\"name\": \"extra\", \"body_a\": \"Rocker\", \"point_a\": [0, 0, 0], \
                 \"body_b\": \"Crank\", \"line_point\": [0.06, 0, 0], \"line_dir\": [1, 0, 0], \
                 \"axis\": [0, -1, 0]}]",
            ),
        );
    });
    std::fs::write(dir.join("scene.json"), &with_slot).unwrap();
    Scene::load(dir.join("scene.json")).unwrap();
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "trajectory");
    let (s, b) = answer(&app, "/api/turns", &format!("run={id}&pins=1"));
    assert_eq!(s, 422, "{b}");
    assert!(
        b.contains(
            "meta.slots is not the scene's slots (0 slots against the scene's 1; the file has \
             no meta.slots)"
        ),
        "{b}"
    );
    println!("{b}");
}

/// The four-bar with its pin taken out (its rocker then hangs on its own
/// hinge, the crank and coupler on theirs: a tree, no loop), the section
/// taken out of the document (rung AN.6: version 19's top-level `pins`).
fn without_pin() -> String {
    let out = common::edited(&fourbar(), |doc| {
        common::take(doc, "", "pins");
    });
    assert!(!out.contains("pins"), "{out}");
    out
}

/// A 0-d `<U` npy holding `text` (as the writer writes a tendon.npz's meta).
fn unicode_npy(text: &str) -> Vec<u8> {
    let units: Vec<u32> = text.chars().map(u32::from).collect();
    let mut h = format!(
        "{{'descr': '<U{}', 'fortran_order': False, 'shape': (), }}",
        units.len()
    );
    while (10 + h.len() + 1) % 64 != 0 {
        h.push(' ');
    }
    h.push('\n');
    let mut b = b"\x93NUMPY\x01\x00".to_vec();
    b.extend(u16::try_from(h.len()).unwrap().to_le_bytes());
    b.extend(h.as_bytes());
    for u in units {
        b.extend(u.to_le_bytes());
    }
    b
}

/// The four-bar's run copied to a root of its own, its tendon.npz's
/// `meta.pins` replaced by `pins`.
fn forged(name: &str, pins: &str) -> PathBuf {
    let (src, _) = case_run("fourbar");
    let dir = case_root("fourbar", name, None);
    let f = std::fs::File::open(src.join("tendon.npz")).unwrap();
    let mut z = zip::ZipArchive::new(f).unwrap();
    let mut out = zip::ZipWriter::new(std::fs::File::create(dir.join("tendon.npz")).unwrap());
    for i in 0..z.len() {
        let m = z.by_index(i).unwrap();
        if m.name().unwrap() == "meta.npy" {
            drop(m);
            let Json::Object(mut meta) = npz_meta(&src.join("tendon.npz")) else {
                panic!()
            };
            for (k, v) in &mut meta {
                if k == "pins" {
                    *v = loads(pins).unwrap();
                }
            }
            out.start_file("meta.npy", zip::write::SimpleFileOptions::default())
                .unwrap();
            out.write_all(&unicode_npy(&dumps(
                &Json::Object(meta),
                &DumpOptions::compact(),
            )))
            .unwrap();
        } else {
            out.raw_copy_file(m).unwrap();
        }
    }
    out.finish().unwrap();
    dir
}

/// A meta entry that is not `{name, normals}` as a pin has them, refused
/// naming the file and the entry, never a panic: a string in place of the
/// object (every earlier meta list's form), one normal, a normal of two
/// numbers, a normal holding a string, a non-finite number (the writer's
/// JSON has none; `1e999` reads as infinity), and the list not a list.
#[test]
fn a_forged_meta_entry_is_refused_naming_the_file() {
    let n = "[0.0, 0.0, 1.0]";
    for (k, (forgery, word)) in
        [
            (
                "[\"coupler_rocker\"]",
                "meta.pins[0] is not an object with a string name",
            ),
            (
                &format!("[{{\"name\": \"coupler_rocker\", \"normals\": [{n}]}}]")[..],
                "meta.pins[0] (coupler_rocker): its normals are not 2 triples of finite numbers",
            ),
            (
                &format!("[{{\"name\": \"coupler_rocker\", \"normals\": [{n}, [1.0, 0.0]]}}]")[..],
                "its normals are not 2 triples",
            ),
            (
                &format!(
                    "[{{\"name\": \"coupler_rocker\", \"normals\": [{n}, [1.0, 0.0, \"x\"]]}}]"
                )[..],
                "its normals are not 2 triples",
            ),
            (
                &format!(
                    "[{{\"name\": \"coupler_rocker\", \"normals\": [{n}, [1e999, 0.0, 0.0]]}}]"
                )[..],
                "its normals are not 2 triples",
            ),
            (
                "{\"coupler_rocker\": 1}",
                "meta.pins is an object, not a list",
            ),
        ]
        .into_iter()
        .enumerate()
    {
        let dir = forged(&format!("pins-forged-{k}"), forgery);
        let app = App::new(std::slice::from_ref(&dir), None);
        let id = id_of(&app, "trajectory");
        ok(&app, "/api/turns", &format!("run={id}"));
        let (s, b) = answer(&app, "/api/turns", &format!("run={id}&pins=1"));
        assert_eq!(s, 422, "{forgery}: {b}");
        assert!(
            b.contains("tendon.npz") && b.contains(word),
            "{word} in {b}"
        );
    }
}

/// The leaves of an answer, as the cap counts them.
fn leaves(j: &Json) -> usize {
    match j {
        Json::Array(a) => a.iter().map(leaves).sum(),
        Json::Object(o) => o.iter().map(|(_, v)| leaves(v)).sum(),
        _ => 1,
    }
}

/// The cap at its edge, on `pins_json` itself: the slotted crank's slot and
/// the four-bar's pin each answer within a cap of their own values and are
/// refused one value under it, naming their counts, their values and the
/// cap; a scene with neither answers no field at any cap.
#[test]
fn the_pins_answer_holds_to_its_cap_at_its_edge() {
    for (case, pins, slots) in [("fourbar", 1, 0), ("slotted", 0, 1)] {
        let sc = Scene::parse(&case_text(case), None).unwrap();
        let all = involve_viewer::lay::pins_json(&sc, usize::MAX).unwrap();
        let held: usize = all.iter().map(|(_, v)| leaves(v)).sum();
        assert_eq!(involve_viewer::lay::pins_json(&sc, held), Ok(all));
        let e = involve_viewer::lay::pins_json(&sc, held - 1).unwrap_err();
        assert_eq!(
            (e.pins, e.slots, e.values, e.cap),
            (pins, slots, held, held - 1)
        );
        println!("{case}: {held} values, refused at a cap of {}", held - 1);
    }
    let sc = Scene::parse(&without_pin(), None).unwrap();
    assert_eq!(involve_viewer::lay::pins_json(&sc, 0), Ok(Vec::new()));
}

/// The ladder's four-bar run packed (`fourbar.isim`, rung W.4's files, the
/// `api` fuzz target's looped run since rung W.6; since rung AN.2 run here
/// from its case into a temp folder, `common::case_isim`), served from
/// its container: `/api/turns?pins=1` answers its pin, its `reaction` its
/// member `tendon.npz`'s `pin_reaction` bit for bit, its `normals` the
/// member's meta's; `/api/nodes?pins=1` answers the scene's pin as the
/// ladder's scene alone does.
#[test]
fn the_packed_ladder_run_answers_its_pin_from_its_container() {
    let tmp = common::Temp::new("pins-packed");
    let dir = tmp.path().to_path_buf();
    common::case_isim("fourbar", &dir);
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = "0%2Ffourbar.isim";
    let c = involve_container::Container::open(dir.join("fourbar.isim")).unwrap();
    let bytes = std::sync::Arc::new(c.read("tendon.npz").unwrap());
    let label = Path::new("fourbar.isim[tendon.npz]");
    let mut z =
        involve_viewer::npz::Npz::from_bytes(involve_viewer::npz::Shared(bytes), label).unwrap();
    let a = z.array("pin_reaction").unwrap();
    let (file, shape) = (a.to_f64().unwrap(), a.shape.clone());
    let meta = loads(&z.array("meta").unwrap().to_str().unwrap()).unwrap();
    let body = loads(&ok(&app, "/api/turns", &format!("run={id}&pins=1"))).unwrap();
    assert_eq!(int(&body, "count"), shape[0], "the whole run");
    let Some(Json::Array(pins)) = body.get("pins") else {
        panic!("{body:?}")
    };
    let Some(Json::Array(mp)) = meta.get("pins") else {
        panic!("{meta:?}")
    };
    assert_eq!((pins.len(), shape[1]), (1, 2));
    assert_eq!(pins[0].get("normals"), mp[0].get("normals"));
    for (c, s) in reaction(&pins[0]).iter().enumerate() {
        for (f, x) in s.iter().enumerate() {
            assert_eq!(
                x.to_bits(),
                file[f * 2 + c].to_bits(),
                "component {c} frame {f}"
            );
        }
    }
    let nodes = ok(&app, "/api/nodes", &format!("run={id}&pins=1"));
    check_against_scene("fourbar", &nodes);
    println!(
        "fourbar.isim: {} frames x 2 components bit for bit, the scene's pin {}",
        shape[0],
        text(&list(&nodes, "pins")[0], "name")
    );
}
