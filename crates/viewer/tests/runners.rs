//! A sleeve's runners in the viewer (rung K.7, 1.10.0, goal-v1.10.0's item
//! 6, its server half): `/api/nodes` and `/api/turns?runners=1`, as
//! `twists.rs` holds the twisted segments.
//!
//! The scene is the ladder's `sleeve_friction` (`tests/cases/`, K.1): four
//! twisted segments over three runners on a fixed core's `cylinder` guide,
//! the tip end on a slide.  The test runs it with the tendon mode and writes
//! its trajectory.npz and tendon.npz with the run's own writers beside a copy
//! of the scene (K.6's `runner_z`, `runner_friction` and `runner_normal`,
//! named by `meta.runners`); a second root holds the scene alone.
//!
//! - `/api/nodes`: a runner node answers `type: "runner"` with its
//!   `guide` (`name`, `axis`, `point`, `radius`, `z0`, `z1`, as the scene's
//!   guide gives them) and its laid place `z` (the model's, the node's point
//!   projected on the guide's axis), the same for the scene alone and its
//!   run; `twists=1` lists the sleeve's every twisted segment by its
//!   `tendon.npz` name (`sleeve:0` to `sleeve:3`);
//! - `bears_on` appears on its twisted segment or its runner, and only in a
//!   scene that names one (`sleeve_strings`' twist; a runner's in a variant);
//! - `/api/turns?runners=1` adds a last field, `runners`: each runner's
//!   `z`, `normal` and `friction` a frame, the file's own columns number for
//!   number (and the run's own values as the solver kept them);
//! - without it, or with `runners=0`, each answer is what it was, byte for
//!   byte, and the answer with it is that answer with the field added;
//! - `runners` is read as `bends` is: `-1`, `x`, empty or a fraction is 422
//!   naming it;
//! - the series is bounded: its three arrays within `VIEW_FIELDS_MAX`
//!   bytes (at its edge), its values counted in the turns' cap; a scene
//!   whose runners are not the file's is refused naming the file.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::float_cmp,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

mod common;

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use involve_scene::Scene;
use involve_scene::json::{Json, loads};
use involve_viewer::app::{App, TURNS_VALUES_MAX};
use involve_viewer::turns::{Runners, Src};

/// A ladder case's scene text (`tests/cases/<name>/scene.json`).
fn ladder(name: &str) -> String {
    let p = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/cases")
        .join(name)
        .join("scene.json");
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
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

/// `sleeve_friction`'s run, made once for the file's tests, and the
/// runners' values the run kept (`Run::runners`, a frame each: z, friction,
/// normal), which `write_tendon_npz` wrote.
fn sleeve_run() -> &'static (PathBuf, Vec<involve_tendon::run::RunnerFrame>) {
    static RUN: OnceLock<(PathBuf, Vec<involve_tendon::run::RunnerFrame>)> = OnceLock::new();
    RUN.get_or_init(|| {
        let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "runners-run");
        std::fs::write(dir.join("scene.json"), ladder("sleeve_friction")).unwrap();
        let sc = Scene::load(dir.join("scene.json")).unwrap();
        let r = involve_tendon::run(&sc, None, None).unwrap();
        assert!(r.error.is_none(), "{:?}", r.error);
        involve_output::trajectory::write_trajectory_npz(&dir.join("trajectory.npz"), &r).unwrap();
        involve_output::tendon::write_tendon_npz(&dir.join("tendon.npz"), &r).unwrap();
        (dir, r.runners.clone())
    })
}

/// A root of its own holding a copy of the sleeve's run (its scene,
/// trajectory and tendon file), the scene's text replaced by `text` when
/// given.
fn sleeve_root(name: &str, text: Option<&str>) -> PathBuf {
    let (src, _) = sleeve_run();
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
    [0, 1, 2].map(|k| a[k].as_f64().unwrap())
}

fn num(s: &Json, k: &str) -> Option<f64> {
    match s.get(k) {
        Some(Json::Null) => None,
        Some(v) => Some(v.as_f64().unwrap_or_else(|| panic!("{k}: {v:?}"))),
        None => panic!("no {k} in {s:?}"),
    }
}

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

/// Each cord's nodes of an `/api/nodes` answer.
fn nodes(body: &str) -> Vec<Vec<Json>> {
    list(body, "cables")
        .iter()
        .map(|c| match c.get("nodes") {
            Some(Json::Array(n)) => n.clone(),
            other => panic!("{other:?}"),
        })
        .collect()
}

/// The runner nodes: their guide's numbers are the scene's guide's, their
/// fields in the protocol's order, their laid `z` the node's point
/// projected on the guide's axis from its point, and every other node
/// answers as before (no `guide`, no `z`).  Returns the laid places.
fn check_runners(sc: &Scene, cords: &[Vec<Json>]) -> Vec<Option<f64>> {
    let td = sc.tendons.as_ref().unwrap();
    let mut places = Vec::new();
    for (c, got) in td.cables.iter().zip(cords) {
        assert_eq!(c.nodes.len(), got.len());
        for (n, j) in c.nodes.iter().zip(got) {
            let Some(r) = &n.runner else {
                assert_ne!(j.get("type").and_then(Json::as_str), Some("runner"));
                assert!(j.get("guide").is_none() && j.get("z").is_none(), "{j:?}");
                continue;
            };
            assert_eq!(
                keys(j),
                ["type", "body", "body_index", "point", "guide", "z"],
                "the runner's fields in order (no bears_on in a scene without one)"
            );
            assert_eq!(j.get("type").and_then(Json::as_str), Some("runner"));
            assert_eq!(j.get("body").and_then(Json::as_str), Some(n.body.as_str()));
            assert_eq!(v3(j.get("point")), n.point);
            let g = j.get("guide").unwrap();
            assert_eq!(
                keys(g),
                ["name", "axis", "point", "radius", "z0", "z1"],
                "the guide's fields in order"
            );
            // the scene's guide itself, as the body lists it
            let guide = sc
                .body(&n.body)
                .unwrap()
                .guides
                .iter()
                .find(|x| x.name.as_deref() == Some(r.guide.as_str()))
                .unwrap();
            println!("the guide as the scene gives it: {guide:?}");
            assert_eq!(g.get("name").and_then(Json::as_str), Some(r.guide.as_str()));
            let norm = r.track.axis.iter().map(|x| x * x).sum::<f64>().sqrt();
            assert_eq!(v3(g.get("axis")), r.track.axis.map(|x| x / norm), "unit");
            assert_eq!(v3(g.get("point")), r.track.point);
            assert_eq!(num(g, "radius"), Some(r.track.radius));
            assert_eq!(num(g, "z0"), Some(r.track.z0));
            assert_eq!(num(g, "z1"), Some(r.track.z1));
            let a = r.track.axis.map(|x| x / norm);
            let want: f64 = (0..3).map(|i| (n.point[i] - r.track.point[i]) * a[i]).sum();
            let z = num(j, "z");
            if let Some(z) = z {
                assert_eq!(z, want, "the laid place: the point on the axis");
            }
            places.push(z);
        }
    }
    places
}

#[test]
fn a_sleeves_runners_are_nodes_with_their_guide_alone_and_in_its_run() {
    let text = ladder("sleeve_friction");
    let mut answers = Vec::new();
    for kind in ["scene", "trajectory"] {
        let dir = if kind == "scene" {
            root("runners-alone", &text, false)
        } else {
            sleeve_root("runners-nodes", None)
        };
        let app = App::new(std::slice::from_ref(&dir), None);
        let id = id_of(&app, kind);
        let body = ok(&app, "/api/nodes", &format!("run={id}&bends=1"));
        assert!(body.contains("\"exact\":true"), "{body}");
        assert!(!body.contains("bears_on"), "none in this scene: {body}");
        let sc = Scene::load(dir.join("scene.json")).unwrap();
        let places = check_runners(&sc, &nodes(&body));
        assert_eq!(places.len(), 3, "three runners");
        assert_eq!(
            places,
            [Some(0.1), Some(0.2), Some(0.3)],
            "laid at the scene's points 0.1, 0.2 and 0.3 m up the axis from the guide's origin"
        );
        println!("{kind}: runners laid at {places:?}");
        answers.push(body);
    }
    assert_eq!(answers[0], answers[1], "the scene alone and its run");
}

/// `twists=1` on a sleeve: every twisted segment by its `tendon.npz` name,
/// `sleeve:k` the segment node k starts, its two nodes' bodies, its
/// surface the guide's, and its rest length the model's lay; `/api/turns`
/// matches them to the file's `meta.twists` (1.9.0's reader named
/// `cable:0` only, and refused a sleeve's run).
#[test]
fn a_sleeves_every_twisted_segment_is_listed_and_its_series_read() {
    let dir = sleeve_root("runners-twists", None);
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "trajectory");
    let tw = list(
        &ok(&app, "/api/nodes", &format!("run={id}&twists=1")),
        "twists",
    );
    let names: Vec<&str> = tw
        .iter()
        .map(|t| t.get("name").and_then(Json::as_str).unwrap())
        .collect();
    assert_eq!(names, ["sleeve:0", "sleeve:1", "sleeve:2", "sleeve:3"]);
    for (k, t) in tw.iter().enumerate() {
        assert_eq!(int(t, "segment"), k);
        assert_eq!(t.get("body").and_then(Json::as_str), Some("Core"));
        let b = if k == 3 { "Tip" } else { "Core" };
        assert_eq!(t.get("body_b").and_then(Json::as_str), Some(b));
        assert_eq!(num(t, "radius"), Some(0.01), "the guide's radius");
        assert_eq!(v3(t.get("axis")), [0.0, 0.0, 1.0]);
        assert!(num(t, "rest_length").is_some_and(|l| l > 0.0), "{t:?}");
        assert!(t.get("bears_on").is_none(), "{t:?}");
    }
    // the file's meta.twists names the same four
    let series = list(
        &ok(&app, "/api/turns", &format!("run={id}&twists=1")),
        "twists",
    );
    let got: Vec<&str> = series
        .iter()
        .map(|t| t.get("name").and_then(Json::as_str).unwrap())
        .collect();
    assert_eq!(got, names);
}

/// A `bears_on` appears on its twisted segment (`sleeve_strings`: the
/// sleeve's twist bears on the strings' via, node 1) or on its runner (a
/// variant of `sleeve_friction` whose middle runner bears on a second
/// cord's via on the core), each `{cable, cable_index, node}`; in a scene
/// that names one, every twisted segment and runner gives its list (empty
/// where it names none), and a scene that names none gives no field.
#[test]
fn bears_on_appears_on_its_segment_or_runner_only_in_a_scene_that_has_them() {
    let want = |cable: &str, ci: i64, node: i64| {
        Json::Array(vec![Json::Object(vec![
            ("cable".into(), Json::Str(cable.into())),
            ("cable_index".into(), Json::Int(ci)),
            ("node".into(), Json::Int(node)),
        ])])
    };
    // a twist's
    let dir = root("runners-bears-twist", &ladder("sleeve_strings"), false);
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "scene");
    let body = ok(&app, "/api/nodes", &format!("run={id}&twists=1"));
    let tw = list(&body, "twists");
    assert_eq!(tw.len(), 1);
    assert_eq!(keys(&tw[0]).last().map(String::as_str), Some("bears_on"));
    assert_eq!(tw[0].get("bears_on"), Some(&want("strings", 1, 1)));
    println!("sleeve_strings' twist: {:?}", tw[0].get("bears_on"));
    // no runner in it: no node answers as one
    assert!(!body.contains("\"runner\""), "{body}");
    // a runner's: a second cord through a via on the core, the middle
    // runner bearing on it
    // (in the document: rung AN.6's version 19, the cords a top-level
    // `cords`, the scene written one item a line)
    let strings = r#"{"name": "strings", "EA": 2000, "diameter": 0.001,
    "nodes": [
     {"type": "end", "body": "Tip", "point": [0, 0.005, 0]},
     {"type": "via", "body": "Core", "point": [0, 0.005, 0.2]},
     {"type": "end", "body": "Core", "point": [0, 0.005, 0.05]}
    ]}"#;
    let text = common::edited(&ladder("sleeve_friction"), |doc| {
        let middle = "cords.0.nodes.2";
        assert_eq!(
            common::at(doc, middle).get("point"),
            Some(&common::json("[0.01, 0, 0.2]"))
        );
        common::put(
            doc,
            middle,
            "bears_on",
            common::json(r#"[{"cable": "strings", "node": 1}]"#),
        );
        let Json::Array(cords) = common::at(doc, "cords") else {
            panic!("cords")
        };
        assert_eq!(cords.len(), 1);
        cords.push(common::json(strings));
    });
    assert!(
        text.contains("bears_on") && text.contains("strings"),
        "{text}"
    );
    let dir = root("runners-bears-runner", &text, false);
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "scene");
    let body = ok(&app, "/api/nodes", &format!("run={id}&twists=1"));
    let cords = nodes(&body);
    let runners: Vec<&Json> = cords[0]
        .iter()
        .filter(|n| n.get("type").and_then(Json::as_str) == Some("runner"))
        .collect();
    assert_eq!(runners.len(), 3);
    for (k, r) in runners.iter().enumerate() {
        assert_eq!(
            keys(r),
            [
                "type",
                "body",
                "body_index",
                "point",
                "guide",
                "z",
                "bears_on"
            ]
        );
        let b = r.get("bears_on").unwrap();
        if k == 1 {
            assert_eq!(b, &want("strings", 1, 1));
        } else {
            assert_eq!(b, &Json::Array(Vec::new()), "runner {k}");
        }
    }
    // every twisted segment gives its list too, each empty here
    for t in list(&body, "twists") {
        assert_eq!(t.get("bears_on"), Some(&Json::Array(Vec::new())), "{t:?}");
    }
    // the second cord's nodes answer as before
    for n in &cords[1] {
        assert!(n.get("bears_on").is_none() && n.get("guide").is_none());
    }
}

/// An npz's float64 array, with its shape (the viewer's npz reader, which
/// the series' reader shares, read here array by array by its name).
fn npz_f64(p: &Path, k: &str) -> (Vec<f64>, Vec<usize>) {
    let mut z = involve_viewer::npz::Npz::open(p).unwrap();
    let a = z.array(k).unwrap();
    (a.to_f64().unwrap(), a.shape.clone())
}

/// A field's values of a runner's series.
fn series(r: &Json, k: &str) -> Vec<f64> {
    let Some(Json::Array(v)) = r.get(k) else {
        panic!("{k}: {r:?}")
    };
    v.iter().map(|x| x.as_f64().unwrap()).collect()
}

/// `/api/turns?runners=1` on the sleeve's run: each runner by its
/// `meta.runners` name, its `z`, `normal` and `friction` a frame, the
/// file's own `runner_z`, `runner_normal` and `runner_friction` number for
/// number (bit for bit), and the run's own values as the solver kept them;
/// after the twisted segments' series when both are asked; the values
/// count in the answer's cap; its scene alone has no frames (404).
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one test, its checks in the order the protocol states them"
)]
fn the_runners_series_is_the_files_columns_number_for_number() {
    let (_, kept) = sleeve_run();
    let dir = sleeve_root("runners-series", None);
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "trajectory");
    let tendon = dir.join("tendon.npz");
    let (z, zsh) = npz_f64(&tendon, "runner_z");
    let (normal, nsh) = npz_f64(&tendon, "runner_normal");
    let (friction, fsh) = npz_f64(&tendon, "runner_friction");
    assert_eq!((zsh.clone(), nsh), (fsh.clone(), fsh));
    let (frames, n) = (zsh[0], zsh[1]);
    assert_eq!(n, 3);
    assert_eq!(kept.len(), frames, "a frame of the run's own a frame");
    let body = loads(&ok(
        &app,
        "/api/turns",
        &format!("run={id}&twists=1&runners=1"),
    ))
    .unwrap();
    let Json::Object(items) = &body else { panic!() };
    let order: Vec<&str> = items.iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(&order[order.len() - 2..], ["twists", "runners"]);
    assert_eq!(int(&body, "first"), 0);
    let count = int(&body, "count");
    assert_eq!(count, frames, "the whole run within the cap");
    let Some(Json::Array(list)) = body.get("runners") else {
        panic!()
    };
    let names: Vec<&str> = list
        .iter()
        .map(|r| r.get("name").and_then(Json::as_str).unwrap())
        .collect();
    assert_eq!(
        names,
        [
            "sleeve:1:Core:sleeve",
            "sleeve:2:Core:sleeve",
            "sleeve:3:Core:sleeve"
        ],
        "meta.runners, cord:k:body:guide"
    );
    let mut compared = 0;
    for (k, r) in list.iter().enumerate() {
        assert_eq!(keys(r), ["name", "z", "normal", "friction"]);
        for (key, file) in [("z", &z), ("normal", &normal), ("friction", &friction)] {
            let got = series(r, key);
            assert_eq!(got.len(), frames, "{key}");
            for (f, x) in got.iter().enumerate() {
                let want = file[f * n + k];
                assert_eq!(x.to_bits(), want.to_bits(), "{key} runner {k} frame {f}");
                let run = match key {
                    "z" => kept[f].z[k],
                    "normal" => kept[f].normal[k],
                    _ => kept[f].friction[k],
                };
                assert_eq!(x.to_bits(), run.to_bits(), "{key} the run's own");
                compared += 1;
            }
        }
    }
    let at_end = |key: &str| -> Vec<f64> {
        list.iter()
            .map(|r| *series(r, key).last().unwrap())
            .collect()
    };
    println!(
        "{frames} frames x {n} runners, {compared} values bit for bit; at the end z {:?} m, \
         normal {:?} N, friction {:?} N",
        at_end("z"),
        at_end("normal"),
        at_end("friction")
    );
    // a window of the run: the file's frames from `first`
    let first = 7;
    let win = loads(&ok(
        &app,
        "/api/turns",
        &format!("run={id}&start={first}&count=5&runners=1"),
    ))
    .unwrap();
    let Some(Json::Array(window)) = win.get("runners") else {
        panic!()
    };
    let got = series(&window[2], "friction");
    assert_eq!(got.len(), 5);
    for (i, x) in got.iter().enumerate() {
        assert_eq!(x.to_bits(), friction[(first + i) * n + 2].to_bits());
    }
    // the cap counts the runners' three values a frame: a count past it is
    // clamped to as many frames as fit
    let all = loads(&ok(
        &app,
        "/api/turns",
        &format!("run={id}&count=1000000000&runners=1"),
    ))
    .unwrap();
    let clamped = int(&all, "count");
    assert!(
        clamped * 3 * n <= TURNS_VALUES_MAX && clamped == frames,
        "{clamped}"
    );
    // the scene alone, in a root of its own
    let alone = root("runners-series-alone", &ladder("sleeve_friction"), false);
    let app = App::new(std::slice::from_ref(&alone), None);
    let sid = id_of(&app, "scene");
    let (s, b) = answer(&app, "/api/turns", &format!("run={sid}&runners=1"));
    assert_eq!(s, 404, "{b}");
}

#[test]
fn without_runners_the_answer_is_what_it_was_and_with_it_the_field_is_added() {
    let dir = sleeve_root("runners-bytes", None);
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "trajectory");
    for base in ["", "&joints=1&rates=1", "&twists=1", "&joints=1&twists=1"] {
        let q = format!("run={id}{base}");
        let plain = ok(&app, "/api/turns", &q);
        assert_eq!(
            plain,
            ok(&app, "/api/turns", &format!("{q}&runners=0")),
            "{q}"
        );
        assert!(!plain.contains("\"runners\""), "{plain}");
        let with = ok(&app, "/api/turns", &format!("{q}&runners=1"));
        // any value above 0 is 1, as bends reads it
        assert_eq!(
            with,
            ok(&app, "/api/turns", &format!("{q}&runners=7")),
            "{q}"
        );
        let open = plain.trim_end().strip_suffix('}').unwrap();
        assert!(with.starts_with(open), "{plain}\n{with}");
        let Json::Object(o) = loads(&with).unwrap() else {
            panic!()
        };
        assert_eq!(o.last().map(|(k, _)| k.as_str()), Some("runners"), "last");
    }
    // /api/nodes has no such parameter: its answer is the scene's either way
    let n = ok(&app, "/api/nodes", &format!("run={id}"));
    assert_eq!(n, ok(&app, "/api/nodes", &format!("run={id}&runners=1")));
}

#[test]
fn runners_is_refused_by_name_as_bends_is() {
    let dir = sleeve_root("runners-refused", None);
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "trajectory");
    for bad in ["-1", "x", "", "1.5"] {
        let (status, body) = answer(&app, "/api/turns", &format!("run={id}&runners={bad}"));
        assert_eq!(status, 422, "runners={bad}: {body}");
        assert!(body.contains("\"runners\""), "runners={bad}: {body}");
    }
}

/// A run without a runner writes no `meta.runners`: its series is an
/// empty list (the smoke subset's spring run, a tendon run with none).
#[test]
fn a_run_without_a_runner_answers_an_empty_list() {
    let src = involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1/spring");
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "runners-none");
    for e in std::fs::read_dir(&src).unwrap().flatten() {
        std::fs::copy(e.path(), dir.join(e.file_name())).unwrap();
    }
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "trajectory");
    let b = ok(&app, "/api/turns", &format!("run={id}&runners=1"));
    assert!(b.ends_with(",\"runners\":[]}"), "{b}");
}

/// The series' bound at its edge: the run reads within the bytes its
/// three arrays take, and is refused one byte under them, naming the file,
/// the frames, the runners and the bytes, before any array is read.
#[test]
fn the_runners_series_holds_to_its_bound_at_its_edge() {
    let (dir, _) = sleeve_run();
    let sc = Scene::load(dir.join("scene.json")).unwrap();
    let path = dir.join("tendon.npz");
    let (_, shape) = npz_f64(&path, "t");
    let frames = shape[0];
    let n = 3;
    let bytes = (frames * 3 * n * 8) as u64;
    let r = Runners::read_within(Src::File(&path), &path, &sc, frames, bytes).unwrap();
    assert_eq!(r.names.len(), n);
    assert_eq!(r.per_frame(), 3 * n);
    let e = Runners::read_within(Src::File(&path), &path, &sc, frames, bytes - 1).unwrap_err();
    for word in [
        path.display().to_string(),
        format!("{frames} frames of {n} runners"),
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
    assert_eq!(
        Runners::read(Src::File(&path), &path, &sc, frames).unwrap(),
        r
    );
    let e = Runners::read(Src::File(&path), &path, &sc, frames + 1).unwrap_err();
    assert!(e.0.contains("float64"), "{}", e.0);
}

/// A scene whose runners are not the file's, refused naming the file: the
/// guide renamed in the scene beside the run (`meta.runners` names
/// `sleeve:k:Core:sleeve`, the scene `sleeve:k:Core:core`).  The turns and
/// the twisted segments alone still answer.
#[test]
fn a_mismatch_with_the_file_is_refused_naming_it() {
    // the guide renamed in the document (rung AN.6: the scene is version
    // 19, written one item a line), and each runner's name for it
    let renamed = common::edited(&ladder("sleeve_friction"), |doc| {
        common::put(
            doc,
            "bodies.Core.guides.sleeve",
            "name",
            common::json(r#""core""#),
        );
    })
    .replace(r#""guide": "sleeve""#, r#""guide": "core""#);
    assert_eq!(renamed.matches(r#""guide": "core""#).count(), 3);
    let dir = sleeve_root("runners-mismatch", Some(&renamed));
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "trajectory");
    ok(&app, "/api/turns", &format!("run={id}&twists=1"));
    let (s, b) = answer(&app, "/api/turns", &format!("run={id}&runners=1"));
    assert_eq!(s, 422, "{b}");
    for word in ["tendon.npz", "meta.runners is not the scene's runners"] {
        assert!(b.contains(word), "{word} in {b}");
    }
    println!("{b}");
}

/// The ladder's run, a container (`sleeve_friction.isim`, packed and run by
/// `tools/run_examples.sh` at K.6; since rung AN.2 run here from its case
/// into a temp folder, `common::case_isim`): its member
/// `tendon.npz` answers the runners' series as a loose file does, the same
/// three runners by name, a value a frame of the run.
#[test]
fn the_packed_sleeve_run_answers_its_runners() {
    let tmp = common::Temp::new("runners-isim");
    let dir = tmp.path().to_path_buf();
    common::case_isim("sleeve_friction", &dir);
    let app = App::new(std::slice::from_ref(&dir), None);
    let r = app.handle("GET", "/api/runs", "");
    let runs = loads(&String::from_utf8_lossy(&r.body)).unwrap();
    let Some(Json::Array(listed)) = runs.get("runs") else {
        panic!("{runs:?}")
    };
    let id = listed[0]
        .get("id")
        .and_then(Json::as_str)
        .unwrap()
        .replace('/', "%2F");
    let body = loads(&ok(&app, "/api/turns", &format!("run={id}&runners=1"))).unwrap();
    let frames = int(&body, "frames");
    let Some(Json::Array(list)) = body.get("runners") else {
        panic!()
    };
    let names: Vec<&str> = list
        .iter()
        .map(|r| r.get("name").and_then(Json::as_str).unwrap())
        .collect();
    assert_eq!(
        names,
        [
            "sleeve:1:Core:sleeve",
            "sleeve:2:Core:sleeve",
            "sleeve:3:Core:sleeve"
        ]
    );
    for r in list {
        assert_eq!(series(r, "z").len(), frames);
    }
    println!("{id}: {frames} frames of {} runners", list.len());
}
