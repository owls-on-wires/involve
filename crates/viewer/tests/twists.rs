//! A scene's twisted segments in the viewer (rung J.5, 1.9.0):
//! `/api/nodes?twists=1` and `/api/turns?twists=1`, as `springs.rs` holds
//! the springs.
//!
//! The scene is written here: a ring on a hinge turned by an angle table
//! and a tip on a slide pushed out by another, a sleeve from the ring to
//! the tip twisted 5 turns at 10 mm about the hinge's axis and laid at a
//! pretension (`tests/ladders/twist_stroke`'s numbers, run for a fraction
//! of its stroke).  The test runs it with the tendon mode and writes its
//! trajectory.npz and tendon.npz with the run's own writers beside a copy
//! of the scene; a second root holds the scene alone.
//!
//! - `twists=1` on `/api/nodes` adds a last field, `twists`, the same for
//!   the scene alone and for its run: each twisted segment by its
//!   `tendon.npz` name (`cable:0`), its cord, its two bodies, its surface
//!   (`point`, `axis`, `radius`), its laid `turns`, its `max_stretch`, its
//!   rest length at the lay (the solver's: the helix at the lay less the
//!   pretension's stretch, from the scene's own numbers) and its cord's
//!   `color`;
//! - on `/api/turns` it adds a last field, `twists`: each twisted
//!   segment's `twist_angle` and `twist_length` columns, matched by
//!   `meta.twists`; a mismatch with the file is refused naming it;
//! - without it, or with `twists=0`, each answer is what it was, byte for
//!   byte, and the answer with it is that answer with the field added;
//! - `twists` is read as `bends` is: `-1`, `x`, empty or a fraction is 422
//!   naming it;
//! - each answer is bounded: the nodes' answer at the turns' cap of values
//!   (at its edge, and through `App::handle` one twisted segment past it),
//!   the series' two arrays within `VIEW_FIELDS_MAX` bytes
//!   (at its edge).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::float_cmp,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::path::{Path, PathBuf};

use involve_scene::Scene;
use involve_scene::json::{Json, loads};
use involve_viewer::app::{App, TURNS_VALUES_MAX};
use involve_viewer::turns::{Src, Twists};

/// The scene: `TWIST` and `SPRINGS` are replaced to make its
/// variants (`VERSION` by the version the variant needs).
const SCENE: &str = r##"{
 "involve_scene": VERSION,
 "bodies": [
  {"name": "Ring", "kind": "hinge", "axis": [0, 0, 1], "mass": 0.05,
   "inertia": [[1e-5, 0, 0], [0, 1e-5, 0], [0, 0, 1e-5]]},
  {"name": "Tip", "kind": "slide", "position": [0, 0, 0.05], "axis": [0, 0, 1], "mass": 0.01}
 ],
 "drives": [
  {"body": "Ring", "type": "angle", "angle": [[0, 0], [0.1, 0], [0.9, -30], [1, -30]]},
  {"body": "Tip", "type": "angle", "angle": [[0, 0], [0.1, 0], [0.9, 0.35], [1, 0.35]]}
 ],
 "scenario": {"gravity": [0, 0, -9.81], "duration": 0.2, "output_rate": 100},
 "solver": {"mode": "tendon"},
 "tendons": {
  "cables": [
   {"name": "sleeve", "EA": 100, "diameter": 0.0004, "pretension": 6, "color": "#a0c0e0",
    "nodes": [
     {"type": "end", "body": "Ring", "point": [0.01, 0, 0]TWIST},
     {"type": "end", "body": "Tip", "point": [0.01, 0, 0]}
    ]}
  ]SPRINGS,
  "settings": {"step": 0.001}
 }
}
"##;

const TWIST: &str = r#",
      "twist": {"radius": 0.01, "turns": 5, "axis": [0, 0, 1], "max_stretch": 1.4}"#;

const SPRINGS: &str = r#",
  "springs": [
   {"name": "push", "body_a": "Tip", "point_a": [0, 0, 0], "point_b": [0, 0, 0],
    "stiffness": 5, "rest_length": 0.06}
  ]"#;

/// The twisted segment's numbers as [`SCENE`] and [`TWIST`] write them.
const RADIUS: f64 = 0.01;
const TURNS: f64 = 5.0;
const PRETENSION: f64 = 6.0;
const EA: f64 = 100.0;

/// The rest length's agreement with the scene's own numbers (m): the lay
/// is the scene's pose, so only a square root and a quotient round.
const TOL: f64 = 1e-15;

fn scene_text(twist: bool, springs: bool) -> String {
    let version = if twist {
        involve_scene::TWIST_SCENE_VERSION
    } else {
        // a spring's version reads a scene with none as well
        involve_scene::SPRING_SCENE_VERSION
    };
    SCENE
        .replace("VERSION", &version.to_string())
        .replace("TWIST", if twist { TWIST } else { "" })
        .replace("SPRINGS", if springs { SPRINGS } else { "" })
        // a colour needs version 5; the variant without a twist drops it
        .replace(
            r##", "color": "#a0c0e0""##,
            if twist {
                r##", "color": "#a0c0e0""##
            } else {
                ""
            },
        )
}

/// A root holding the scene (`scene.json`) and, with `run`, its
/// trajectory.npz and tendon.npz beside it, by the run's own writers.
fn root(name: &str, text: &str, run: bool) -> PathBuf {
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), name);
    std::fs::write(dir.join("scene.json"), text).unwrap();
    if run {
        let sc = Scene::load(dir.join("scene.json")).unwrap();
        let r = involve_tendon::run(&sc, None, None).unwrap();
        assert!(r.error.is_none(), "{:?}", r.error);
        involve_output::trajectory::write_trajectory_npz(&dir.join("trajectory.npz"), &r).unwrap();
        involve_output::tendon::write_tendon_npz(&dir.join("tendon.npz"), &r).unwrap();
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

fn twists(body: &str) -> Vec<Json> {
    match loads(body).unwrap().get("twists") {
        Some(Json::Array(s)) => s.clone(),
        other => panic!("no twists list: {other:?} in {body}"),
    }
}

fn v3(j: Option<&Json>) -> [f64; 3] {
    let Some(Json::Array(a)) = j else {
        panic!("{j:?}")
    };
    [0, 1, 2].map(|k| a[k].as_f64().unwrap())
}

fn num(s: &Json, k: &str) -> Option<f64> {
    match s.get(k) {
        Some(Json::Null) => None,
        Some(v) => Some(v.as_f64().unwrap_or_else(|| panic!("{k}: {v:?}"))),
        None => panic!("no {k} in {s:?}"),
    }
}

/// A whole-number field as a count.
fn int(j: &Json, k: &str) -> usize {
    match j.get(k) {
        Some(Json::Int(n)) => usize::try_from(*n).unwrap(),
        other => panic!("{k}: {other:?}"),
    }
}

fn keys(j: &Json) -> Vec<String> {
    let Json::Object(o) = j else { panic!("{j:?}") };
    o.iter().map(|(k, _)| k.clone()).collect()
}

/// The twisted segments as the scene writes them, each checked field by
/// field and in the protocol's order; the rest lengths returned.
fn check_twists(list: &[Json]) -> Vec<Option<f64>> {
    let want = [
        "name",
        "cable",
        "cable_index",
        "segment",
        "body",
        "body_index",
        "body_b",
        "body_b_index",
        "point",
        "axis",
        "radius",
        "turns",
        "max_stretch",
        "rest_length",
        "color",
    ];
    assert_eq!(list.len(), 1, "{list:?}");
    for s in list {
        assert_eq!(keys(s), want, "the fields in order");
    }
    let t = &list[0];
    let s = |k: &str| t.get(k).and_then(Json::as_str);
    assert_eq!(s("name"), Some("sleeve:0"), "tendon.npz's meta.twists name");
    assert_eq!(s("cable"), Some("sleeve"));
    assert_eq!(t.get("cable_index"), Some(&Json::Int(0)));
    assert_eq!(t.get("segment"), Some(&Json::Int(0)));
    assert_eq!(s("body"), Some("Ring"));
    assert_eq!(t.get("body_index"), Some(&Json::Int(0)));
    assert_eq!(s("body_b"), Some("Tip"));
    assert_eq!(t.get("body_b_index"), Some(&Json::Int(1)));
    assert_eq!(v3(t.get("point")), [0.0, 0.0, 0.0], "the body's origin");
    assert_eq!(v3(t.get("axis")), [0.0, 0.0, 1.0]);
    assert_eq!(num(t, "radius"), Some(RADIUS));
    assert_eq!(num(t, "turns"), Some(TURNS));
    assert_eq!(num(t, "max_stretch"), Some(1.4));
    assert_eq!(s("color"), Some("#a0c0e0"), "its cord's colour");
    list.iter().map(|s| num(s, "rest_length")).collect()
}

/// The rest length at the lay from the scene's own numbers: the helix
/// P0 = sqrt(S^2 + (r 2 pi n0)^2) over the reach S between the two nodes
/// along the axis (the tip's position, the ends' points level), less the
/// pretension's stretch, L0 = P0 / (1 + T0 / EA).
fn rest_from_the_scene(sc: &Scene) -> f64 {
    let s = sc.body("Tip").unwrap().position[2] - sc.body("Ring").unwrap().position[2];
    let p0 = (s * s + (RADIUS * std::f64::consts::TAU * TURNS).powi(2)).sqrt();
    p0 / (1.0 + PRETENSION / EA)
}

#[test]
fn a_twist_scene_alone_and_its_run_answer_the_same_twists() {
    let mut answers = Vec::new();
    for kind in ["scene", "trajectory"] {
        let dir = root(
            &format!("twists-{kind}"),
            &scene_text(true, false),
            kind != "scene",
        );
        let app = App::new(std::slice::from_ref(&dir), None);
        let id = id_of(&app, kind);
        let body = ok(&app, "/api/nodes", &format!("run={id}&bends=1&twists=1"));
        let rest = check_twists(&twists(&body));
        let sc = Scene::load(dir.join("scene.json")).unwrap();
        let want = rest_from_the_scene(&sc);
        let got = rest[0].expect("the model's lay value");
        assert!((got - want).abs() <= TOL, "{kind}: {got} against {want}");
        println!("{kind}: rest_length {got} m, from the scene's numbers {want} m");
        answers.push(body);
    }
    assert_eq!(answers[0], answers[1], "the scene alone and its run");
}

#[test]
fn without_twists_the_answer_is_what_it_was_and_with_it_the_field_is_added() {
    let dir = root("twists-bytes", &scene_text(true, true), true);
    // a root with a run lists the run alone (its scene beside it): both
    // endpoints are asked of it
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "trajectory");
    for (path, base) in [
        ("/api/nodes", ""),
        ("/api/nodes", "&bends=1"),
        ("/api/nodes", "&springs=1"),
        ("/api/nodes", "&springs=1&looks=1"),
        ("/api/turns", ""),
        ("/api/turns", "&joints=1&rates=1"),
        ("/api/turns", "&springs=1"),
        ("/api/turns", "&joints=1&springs=1"),
    ] {
        let q = format!("run={id}{base}");
        let plain = ok(&app, path, &q);
        assert_eq!(
            plain,
            ok(&app, path, &format!("{q}&twists=0")),
            "{path}?{q}"
        );
        assert!(!plain.contains("\"twists\""), "{plain}");
        let with = ok(&app, path, &format!("{q}&twists=1"));
        // any value above 0 is 1, as bends reads it
        assert_eq!(with, ok(&app, path, &format!("{q}&twists=7")), "{path}?{q}");
        let open = plain.trim_end().strip_suffix('}').unwrap();
        assert!(with.starts_with(open), "{plain}\n{with}");
        let Json::Object(o) = loads(&with).unwrap() else {
            panic!()
        };
        assert_eq!(o.last().map(|(k, _)| k.as_str()), Some("twists"), "last");
        assert_eq!(twists(&with).len(), 1, "{path}?{q}");
    }
}

#[test]
fn twists_is_refused_by_name_as_bends_is() {
    let dir = root("twists-refused", &scene_text(true, false), true);
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "trajectory");
    for path in ["/api/nodes", "/api/turns"] {
        for bad in ["-1", "x", "", "1.5"] {
            let (status, body) = answer(&app, path, &format!("run={id}&twists={bad}"));
            assert_eq!(status, 422, "{path} twists={bad}: {body}");
            assert!(body.contains("\"twists\""), "{path} twists={bad}: {body}");
        }
    }
}

#[test]
fn no_twists_is_an_empty_list_and_a_refused_model_still_lists_them() {
    let dir = root("twists-none", &scene_text(false, false), true);
    let app = App::new(std::slice::from_ref(&dir), None);
    let tid = id_of(&app, "trajectory");
    assert!(twists(&ok(&app, "/api/nodes", &format!("run={tid}&twists=1"))).is_empty());
    // a run without one writes no meta.twists: its series is an empty list
    let b = ok(&app, "/api/turns", &format!("run={tid}&twists=1"));
    assert!(b.ends_with(",\"twists\":[]}"), "{b}");
    // the twist's axis off the ring's hinge: the tendon model refuses it
    // (rung J.3, past TWIST_PARALLEL), the viewer still shows it (lay.rs),
    // its twist as the scene gives it, the rest length the model's alone
    let skew = scene_text(true, false).replace(
        r#""axis": [0, 0, 1], "max_stretch""#,
        r#""axis": [0, 0.01, 1], "max_stretch""#,
    );
    let sc = Scene::parse(&skew, None).unwrap();
    let refused = involve_tendon::Model::new(&sc, None).expect_err("the model refuses it");
    println!("the model: {refused}");
    let dir = root("twists-sketch", &skew, false);
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "scene");
    let body = ok(&app, "/api/nodes", &format!("run={id}&twists=1"));
    assert!(body.contains("\"exact\":false"), "{body}");
    let list = twists(&body);
    assert_eq!(
        v3(list[0].get("axis")),
        [0.0, 0.01, 1.0],
        "as the scene writes it"
    );
    assert_eq!(num(&list[0], "rest_length"), None, "a lay needs the model");
    assert_eq!(num(&list[0], "radius"), Some(RADIUS));
}

/// The values (leaves) a JSON value holds, as the cap counts them.
fn leaves(j: &Json) -> usize {
    match j {
        Json::Array(a) => a.iter().map(leaves).sum(),
        Json::Object(o) => o.iter().map(|(_, v)| leaves(v)).sum(),
        _ => 1,
    }
}

/// The cap at its edge, on `twists_json` itself: the twisted segment
/// answers within a cap of its own values and is refused one value under
/// it, naming its count, its values and the cap.
#[test]
fn the_twists_answer_holds_to_its_cap_at_its_edge() {
    let sc = Scene::parse(&scene_text(true, false), None).unwrap();
    let all = involve_viewer::lay::twists_json(&sc, usize::MAX).unwrap();
    let held = leaves(&all);
    // the count the past-the-cap test's comment quotes: a field added to
    // the protocol moves it, and this says so
    assert_eq!(held, 19, "one twisted segment's values");
    assert_eq!(involve_viewer::lay::twists_json(&sc, held), Ok(all));
    let e = involve_viewer::lay::twists_json(&sc, held - 1).unwrap_err();
    assert_eq!((e.twists, e.values, e.cap), (1, held, held - 1));
    println!(
        "one twisted segment: {held} values; refused at a cap of {}",
        held - 1
    );
}

/// The real path, through `App::handle` at the viewer's cap: a scene with
/// one twisted segment more than the cap holds (`TURNS_VALUES_MAX` over
/// one segment's values, plus one).  Unlike the springs' (a minute or more,
/// the full tier's), it runs in the fast tier: its cords (`TURNS_VALUES_MAX
/// / 19 + 1` = 55,189 at 1.9.0's 19 values a segment) read in
/// 3.6 s here (rung J.5's measure, on a contended host).
#[test]
fn twists_past_the_answers_cap_are_refused_by_name() {
    let text = scene_text(true, false);
    let dir = root("twists-one", &text, false);
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "scene");
    let per = leaves(&twists(&ok(&app, "/api/nodes", &format!("run={id}&twists=1")))[0]);
    let n = TURNS_VALUES_MAX / per + 1;
    // the one cord, repeated under new names
    let from = text.find("   {\"name\": \"sleeve\"").unwrap();
    let to = text[from..].find("    ]}").unwrap() + from + "    ]}".len();
    let cord = &text[from..to];
    let list: Vec<String> = (0..n)
        .map(|i| cord.replace("\"sleeve\"", &format!("\"s{i}\"")))
        .collect();
    let many = format!("{}{}{}", &text[..from], list.join(",\n"), &text[to..]);
    let dir = root("twists-many", &many, false);
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "scene");
    let (status, body) = answer(&app, "/api/nodes", &format!("run={id}&twists=1"));
    assert_eq!(status, 422, "{n} twists: {}", &body[..body.len().min(400)]);
    for word in [
        "twists",
        &n.to_string(),
        &(n * per).to_string(),
        &TURNS_VALUES_MAX.to_string(),
    ] {
        assert!(body.contains(word), "{word} in {body}");
    }
    println!("{n} twisted segments of {per} values: {body}");
}

/// A float64 array of an npz, with its shape.
fn npz_f64(p: &Path, k: &str) -> (Vec<f64>, Vec<usize>) {
    let mut z = involve_viewer::npz::Npz::open(p).unwrap();
    let a = z.array(k).unwrap();
    (a.to_f64().unwrap(), a.shape.clone())
}

/// `/api/turns?twists=1` on this scene's run: the twisted segment by its
/// meta name, a value a frame each, the file's own columns number for
/// number, after the springs' series when both are asked; the values
/// count in the answer's cap; its scene alone has no frames (404).
#[test]
fn a_twisted_runs_series_and_its_scene_alone() {
    let dir = root("twists-series", &scene_text(true, true), true);
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "trajectory");
    let tendon = dir.join("tendon.npz");
    let (angle, ash) = npz_f64(&tendon, "twist_angle");
    let (length, lsh) = npz_f64(&tendon, "twist_length");
    assert_eq!(ash, lsh);
    assert_eq!(ash[1], 1);
    let first = 2;
    let body = loads(&ok(
        &app,
        "/api/turns",
        &format!("run={id}&start={first}&count=9&springs=1&twists=1"),
    ))
    .unwrap();
    let Json::Object(items) = &body else { panic!() };
    let order: Vec<&str> = items.iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(&order[order.len() - 2..], ["springs", "twists"]);
    let count = int(&body, "count");
    assert_eq!(count, 9);
    let list = twists(&dumps(&body));
    assert_eq!(list.len(), 1);
    assert_eq!(keys(&list[0]), ["name", "angle", "length"]);
    assert_eq!(list[0].get("name").and_then(Json::as_str), Some("sleeve:0"));
    for (key, file) in [("angle", &angle), ("length", &length)] {
        let Some(Json::Array(v)) = list[0].get(key) else {
            panic!()
        };
        assert_eq!(v.len(), count, "{key}");
        for (i, x) in v.iter().enumerate() {
            assert_eq!(
                x.as_f64().unwrap(),
                file[first + i],
                "{key} frame {}",
                first + i
            );
        }
    }
    // the laid angle is 2 pi n0 at frame 0 (the drives hold until 0.1 s)
    assert!(
        (angle[0] - std::f64::consts::TAU * TURNS).abs() < 1e-12,
        "{}",
        angle[0]
    );
    // the cap counts the twists' two values a frame: a count past it is
    // clamped to as many frames as fit
    let all = loads(&ok(
        &app,
        "/api/turns",
        &format!("run={id}&count=1000000000&twists=1"),
    ))
    .unwrap();
    let n = int(&all, "count");
    let frames = int(&all, "frames");
    assert!(n * 2 <= TURNS_VALUES_MAX && n == frames && frames == ash[0]);
    // the scene alone, in a root of its own
    let alone = root("twists-series-alone", &scene_text(true, false), false);
    let app = App::new(std::slice::from_ref(&alone), None);
    let sid = id_of(&app, "scene");
    let (s, b) = answer(&app, "/api/turns", &format!("run={sid}&twists=1"));
    assert_eq!(s, 404, "{b}");
}

fn dumps(j: &Json) -> String {
    involve_scene::json::dumps(j, &involve_scene::json::DumpOptions::compact())
}

/// The series' bound at its edge: the run reads within the bytes its two
/// arrays take, and is refused one byte under them, naming the file, the
/// frames, the twisted segments and the bytes, before any array is read.
#[test]
fn the_twists_series_holds_to_its_bound_at_its_edge() {
    let dir = root("twists-bound", &scene_text(true, false), true);
    let sc = Scene::load(dir.join("scene.json")).unwrap();
    let path = dir.join("tendon.npz");
    let (_, shape) = npz_f64(&path, "t");
    let frames = shape[0];
    let bytes = (frames * 2 * 8) as u64;
    let t = Twists::read_within(Src::File(&path), &path, &sc, frames, bytes).unwrap();
    assert_eq!(t.names, ["sleeve:0"]);
    assert_eq!((t.angle.len(), t.length.len()), (frames, frames));
    assert_eq!(t.per_frame(), 2);
    let e = Twists::read_within(Src::File(&path), &path, &sc, frames, bytes - 1).unwrap_err();
    for word in [
        path.display().to_string(),
        format!("{frames} frames of 1 twisted segments"),
        format!("{bytes} bytes"),
        format!("viewer's {}", bytes - 1),
    ] {
        assert!(e.0.contains(&word), "{word} in {}", e.0);
    }
    println!(
        "{frames} frames: read within {bytes} bytes, refused at {}: {}",
        bytes - 1,
        e.0
    );
    // the viewer's own bound takes it
    assert_eq!(
        Twists::read(Src::File(&path), &path, &sc, frames).unwrap(),
        t
    );
    // a frame count the file does not hold is refused by name
    let e = Twists::read(Src::File(&path), &path, &sc, frames + 1).unwrap_err();
    assert!(e.0.contains("float64"), "{}", e.0);
}

/// A mismatch with the file, refused naming it: the twist moved in the
/// scene to a second cord (the file's `sleeve:0` is no longer the scene's
/// `tether:0`; the cords' own nodes are as the file has them), the twist taken
/// off the scene (the file names one the scene has not), and a twist given
/// to the scene of a run that had none (the file has no `meta.twists`).
/// Each is 422 naming the file; the turns, the joints and the springs
/// alone still answer.
#[test]
fn a_mismatch_with_the_file_is_refused_naming_it() {
    let tmp = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "twists-mismatch");
    let run_into = |to: &str, text: &str| {
        let src = root(&format!("twists-mismatch-{to}"), text, true);
        let dst = tmp.join(to);
        std::fs::create_dir_all(&dst).unwrap();
        for f in ["scene.json", "trajectory.npz", "tendon.npz"] {
            std::fs::copy(src.join(f), dst.join(f)).unwrap();
        }
        dst
    };
    // a second cord, untwisted, beside the sleeve
    let tether = r#",
   {"name": "tether", "EA": 100, "diameter": 0.0004,
    "nodes": [
     {"type": "end", "body": "Ring", "point": [-0.01, 0, 0]},
     {"type": "end", "body": "Tip", "point": [-0.01, 0, 0]}
    ]}
  ]"#;
    let two = |t: &str| t.replacen("    ]}\n  ]", &format!("    ]}}{tether}"), 1);
    let twisted = two(&scene_text(true, true));
    assert!(twisted.contains("tether"), "{twisted}");
    run_into("good", &twisted);
    let moved = run_into("moved", &twisted);
    std::fs::write(
        moved.join("scene.json"),
        twisted.replace(TWIST, "").replace(
            "\"point\": [-0.01, 0, 0]},\n     {\"type\": \"end\", \"body\": \"Tip\"",
            &format!(
                "\"point\": [-0.01, 0, 0]{TWIST}}},\n     {{\"type\": \"end\", \"body\": \"Tip\""
            ),
        ),
    )
    .unwrap();
    let untwisted = run_into("untwisted", &twisted);
    std::fs::write(untwisted.join("scene.json"), twisted.replace(TWIST, "")).unwrap();
    let added = run_into("added", &two(&scene_text(false, true)));
    std::fs::write(added.join("scene.json"), &twisted).unwrap();
    let app = App::new(std::slice::from_ref(&tmp), None);
    let id = |d: &str| format!("0%2F{d}%2Ftrajectory.npz");
    ok(&app, "/api/turns", &format!("run={}&twists=1", id("good")));
    for (dir, why) in [
        ("moved", ""),
        ("untwisted", ""),
        ("added", "; the file has no meta.twists"),
    ] {
        let (s, b) = answer(
            &app,
            "/api/turns",
            &format!("run={}&joints=1&springs=1", id(dir)),
        );
        assert_eq!(
            s, 200,
            "{dir}: the turns, joints and springs alone still read: {b}"
        );
        let (s, b) = answer(&app, "/api/turns", &format!("run={}&twists=1", id(dir)));
        assert_eq!(s, 422, "{dir}: {b}");
        let file = tmp.join(dir).join("tendon.npz");
        for word in [
            file.display().to_string(),
            format!("not the scene's twisted segments{}", ""),
            why.to_string(),
        ] {
            assert!(b.contains(&word), "{dir}: {word} in {b}");
        }
        println!("{dir}: {b}");
    }
}

/// A packed run answers as its folder would (the fuzz target's root holds
/// one, rung J.5): the ladder's `twist_statics.isim` (`examples/ladders/`,
/// written by `tools/run_examples.sh`), its `tendon.npz` a member, answers
/// `/api/turns?twists=1` with its one twisted segment, laid at 2 pi times
/// its scene's 3 turns, and `/api/nodes?twists=1` with its surface.
#[test]
fn a_containers_twists_are_its_members() {
    let isim = involve_testkit::repo_root().join("examples/ladders/twist_statics.isim");
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "twists-isim");
    std::fs::copy(&isim, dir.join("twist_statics.isim")).unwrap();
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "trajectory");
    let body = loads(&ok(&app, "/api/turns", &format!("run={id}&twists=1"))).unwrap();
    let list = twists(&dumps(&body));
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].get("name").and_then(Json::as_str), Some("string:0"));
    let Some(Json::Array(angle)) = list[0].get("angle") else {
        panic!("{list:?}")
    };
    assert_eq!(angle.len(), int(&body, "count"));
    let sc = Scene::parse(
        &std::fs::read_to_string(
            involve_testkit::repo_root().join("tests/ladders/twist_statics/scene.json"),
        )
        .unwrap(),
        None,
    )
    .unwrap();
    let turns = sc.tendons.as_ref().unwrap().cables[0].nodes[0]
        .twist
        .as_ref()
        .unwrap()
        .turns;
    let first = angle[0].as_f64().unwrap();
    assert!(
        (first - std::f64::consts::TAU * turns).abs() < 1e-12,
        "{first}"
    );
    let nodes = twists(&ok(&app, "/api/nodes", &format!("run={id}&twists=1")));
    assert_eq!(nodes.len(), 1);
    assert_eq!(num(&nodes[0], "radius"), Some(0.005));
    assert!(num(&nodes[0], "rest_length").is_some(), "{nodes:?}");
}
