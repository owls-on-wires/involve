//! A scene's linear springs in the viewer (rung E.3, 1.6.0):
//! `/api/nodes?springs=1`.
//!
//! The scene is written here: a weight on a vertical slide hung from the
//! world by a preloaded, damped spring with a travel, and held sideways to
//! a fixed frame by a second spring given its rest length, and a cord
//! between the two fixed bodies, which a tendon section needed before
//! 2.0.0 (rung AN.4) and which nothing moves.  The test runs
//! it with the tendon mode and writes its trajectory.npz with the run's own
//! writer beside a copy of the scene; a second root holds the scene alone.
//!
//! - `springs=1` adds a last field, `springs`, the same for the scene alone
//!   and for its run: each spring by name in the scene's order, its bodies
//!   by name and index (null for the world), its points, stiffness,
//!   damping and travel as written, and its rest length at the lay, the
//!   preloaded one's `L - P / k` from the scene's own numbers;
//! - without it, or with `springs=0`, the answer is what it was, byte for
//!   byte, and the answer with it is that answer with the field added;
//! - `springs` is read as `bends` is: `-1`, `x` or empty is 422 naming it;
//! - a scene with no springs answers an empty list, and a scene the tendon
//!   model refuses (a moving body with no mass) still answers its springs,
//!   a given rest length as written and a preload's as null.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::float_cmp,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::path::PathBuf;

use involve_scene::Scene;
use involve_scene::json::{Json, loads};
use involve_viewer::app::App;

/// The scene: `MASS` and `SPRINGS` are replaced to make its variants.
const SCENE: &str = r#"{
 "involve_scene": 4,
 "bodies": [
  {"name": "Top", "kind": "fixed"},
  {"name": "Frame", "kind": "fixed", "position": [0.05, 0, 0]},
  {"name": "Weight", "kind": "slide", "position": [0, 0, -0.1], "axis": [0, 0, -1]MASS}
 ],
 "scenario": {"gravity": [0, 0, -9.81], "duration": 0.3, "output_rate": 100},
 "solver": {"mode": "tendon"},
 "tendons": {
  "cables": [
   {"name": "frame", "EA": 2000, "diameter": 0.001,
    "nodes": [
     {"type": "end", "body": "Top", "point": [0, 0, 0]},
     {"type": "end", "body": "Frame", "point": [0, 0, 0]}
    ]}
  ]SPRINGS,
  "settings": {"step": 0.001}
 }
}
"#;

const SPRINGS: &str = r#",
  "springs": [
   {"name": "hang", "body_a": "Weight", "point_a": [0, 0, 0], "point_b": [0, 0, 0],
    "stiffness": 50, "damping": 3, "preload": 0.5, "min_length": 0.02, "max_length": 0.3},
   {"name": "side", "body_a": "Weight", "point_a": [0.01, 0, 0], "body_b": "Frame",
    "point_b": [0, 0, -0.1], "stiffness": 20, "rest_length": 0.05}
  ]"#;

/// The rest length's agreement with the scene's own numbers (m): the lay
/// is the scene's pose (the slide at 0), so only the subtraction rounds.
const TOL: f64 = 1e-15;

fn scene_text(mass: bool, springs: bool) -> String {
    SCENE
        .replace("MASS", if mass { r#", "mass": 0.1"# } else { "" })
        .replace("SPRINGS", if springs { SPRINGS } else { "" })
}

/// A root holding the scene (`scene.json`) and, with `run`, its
/// trajectory.npz beside it.
fn root(name: &str, text: &str, run: bool) -> PathBuf {
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), name);
    std::fs::write(dir.join("scene.json"), text).unwrap();
    if run {
        let sc = Scene::load(dir.join("scene.json")).unwrap();
        let r = involve_tendon::run(&sc, None, None).unwrap();
        assert!(r.error.is_none(), "{:?}", r.error);
        involve_output::trajectory::write_trajectory_npz(&dir.join("trajectory.npz"), &r).unwrap();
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

fn nodes(app: &App, query: &str) -> (u16, String) {
    let r = app.handle("GET", "/api/nodes", query);
    (r.status, String::from_utf8_lossy(&r.body).into_owned())
}

fn ok(app: &App, query: &str) -> String {
    let (status, body) = nodes(app, query);
    assert_eq!(status, 200, "{query}: {body}");
    body
}

fn springs(body: &str) -> Vec<Json> {
    match loads(body).unwrap().get("springs") {
        Some(Json::Array(s)) => s.clone(),
        other => panic!("no springs list: {other:?} in {body}"),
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

/// The springs as the scene writes them, each checked field by field and
/// in the protocol's order; the rest lengths returned.
fn check_springs(list: &[Json]) -> Vec<Option<f64>> {
    let keys = [
        "name",
        "body_a",
        "body_a_index",
        "point_a",
        "body_b",
        "body_b_index",
        "point_b",
        "stiffness",
        "damping",
        "rest_length",
        "min_length",
        "max_length",
    ];
    for s in list {
        let Json::Object(o) = s else { panic!("{s:?}") };
        let got: Vec<&str> = o.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(got, keys, "the fields in order");
    }
    let names: Vec<_> = list
        .iter()
        .map(|s| s.get("name").and_then(Json::as_str).unwrap())
        .collect();
    assert_eq!(names, ["hang", "side"], "the scene's order");
    let (hang, side) = (&list[0], &list[1]);
    assert_eq!(hang.get("body_a").and_then(Json::as_str), Some("Weight"));
    assert_eq!(hang.get("body_a_index"), Some(&Json::Int(2)));
    assert_eq!(hang.get("body_b"), Some(&Json::Null), "the world");
    assert_eq!(hang.get("body_b_index"), Some(&Json::Null), "the world");
    assert_eq!(v3(hang.get("point_b")), [0.0, 0.0, 0.0]);
    assert_eq!(num(hang, "stiffness"), Some(50.0));
    assert_eq!(num(hang, "damping"), Some(3.0));
    assert_eq!(num(hang, "min_length"), Some(0.02));
    assert_eq!(num(hang, "max_length"), Some(0.3));
    assert_eq!(side.get("body_b").and_then(Json::as_str), Some("Frame"));
    assert_eq!(side.get("body_b_index"), Some(&Json::Int(1)));
    assert_eq!(v3(side.get("point_a")), [0.01, 0.0, 0.0]);
    assert_eq!(v3(side.get("point_b")), [0.0, 0.0, -0.1]);
    assert_eq!(num(side, "damping"), Some(0.0), "the default");
    assert_eq!(num(side, "min_length"), None, "no travel given");
    assert_eq!(num(side, "max_length"), None, "no travel given");
    list.iter().map(|s| num(s, "rest_length")).collect()
}

#[test]
fn a_spring_scene_alone_and_its_run_answer_the_same_springs() {
    let mut answers = Vec::new();
    for kind in ["scene", "trajectory"] {
        let dir = root(
            &format!("springs-{kind}"),
            &scene_text(true, true),
            kind != "scene",
        );
        let app = App::new(std::slice::from_ref(&dir), None);
        let id = id_of(&app, kind);
        let body = ok(&app, &format!("run={id}&bends=1&springs=1"));
        let rest = check_springs(&springs(&body));
        // the preloaded one: its length at the lay (the slide at 0: the
        // weight's point 0.1 m under the world's) less P / k = 0.5 / 50
        let sc = Scene::load(dir.join("scene.json")).unwrap();
        let w = sc.body("Weight").unwrap().position;
        let lay = (w[0] * w[0] + w[1] * w[1] + w[2] * w[2]).sqrt();
        let hang = rest[0].expect("the model's lay value");
        assert!((hang - (lay - 0.5 / 50.0)).abs() <= TOL, "{kind}: {hang}");
        assert_eq!(rest[1], Some(0.05), "{kind}: the scene's rest_length");
        answers.push(body);
    }
    assert_eq!(answers[0], answers[1], "the scene alone and its run");
}

#[test]
fn without_springs_the_answer_is_what_it_was_and_with_it_the_field_is_added() {
    let dir = root("springs-bytes", &scene_text(true, true), false);
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "scene");
    for bends in ["", "&bends=1"] {
        let plain = ok(&app, &format!("run={id}{bends}"));
        assert_eq!(plain, ok(&app, &format!("run={id}{bends}&springs=0")));
        assert!(!plain.contains("\"springs\""), "{plain}");
        let with = ok(&app, &format!("run={id}{bends}&springs=1"));
        // any value above 0 is 1, as bends reads it
        assert_eq!(with, ok(&app, &format!("run={id}{bends}&springs=7")));
        let open = plain.trim_end().strip_suffix('}').unwrap();
        assert!(with.starts_with(open), "{plain}\n{with}");
        let Json::Object(o) = loads(&with).unwrap() else {
            panic!()
        };
        assert_eq!(o.last().map(|(k, _)| k.as_str()), Some("springs"), "last");
    }
}

#[test]
fn springs_is_refused_by_name_as_bends_is() {
    let dir = root("springs-refused", &scene_text(true, true), false);
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "scene");
    for bad in ["-1", "x", "", "1.5"] {
        let (status, body) = nodes(&app, &format!("run={id}&springs={bad}"));
        assert_eq!(status, 422, "springs={bad}: {body}");
        assert!(body.contains("\"springs\""), "springs={bad}: {body}");
    }
}

#[test]
fn no_springs_is_an_empty_list_and_a_refused_model_still_lists_them() {
    let dir = root("springs-none", &scene_text(true, false), false);
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "scene");
    assert!(springs(&ok(&app, &format!("run={id}&springs=1"))).is_empty());
    // the smoke subset's runs: each answers its scene's springs, none for
    // the tendon scenes before E.5 and the spring run's own (E.5 added it,
    // so the first run listed is no longer the only kind to ask)
    let t1 = involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1");
    if t1.is_dir() {
        let app = App::new(std::slice::from_ref(&t1), None);
        let r = app.handle("GET", "/api/runs", "");
        let runs = loads(&String::from_utf8_lossy(&r.body)).unwrap();
        let Some(Json::Array(list)) = runs.get("runs") else {
            panic!("{runs:?}")
        };
        let (mut none, mut some) = (0, 0);
        for e in list {
            if e.get("kind").and_then(Json::as_str) != Some("trajectory") {
                continue;
            }
            let id = e.get("id").and_then(Json::as_str).unwrap();
            let rel = id.strip_prefix("0/").unwrap();
            let folder = t1.join(std::path::Path::new(rel).parent().unwrap());
            let sc = Scene::load(folder.join("scene.json")).unwrap();
            let want = sc.tendons.as_ref().map_or(0, |t| t.springs.len());
            let got = springs(&ok(
                &app,
                &format!("run={}&springs=1", id.replace('/', "%2F")),
            ));
            assert_eq!(got.len(), want, "{id}: its scene's springs");
            if want == 0 { none += 1 } else { some += 1 }
        }
        assert!(
            none > 0 && some > 0,
            "{none} runs without springs, {some} with"
        );
    }
    // the weight with no mass: the tendon model refuses it, the viewer
    // still shows it (lay.rs), its springs as the scene gives them
    let dir = root("springs-sketch", &scene_text(false, true), false);
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "scene");
    let body = ok(&app, &format!("run={id}&springs=1"));
    assert!(body.contains("\"exact\":false"), "{body}");
    let rest = check_springs(&springs(&body));
    assert_eq!(rest, [None, Some(0.05)], "a preload's needs the model");
}

/// The values (leaves) a JSON value holds, as the cap counts them.
fn leaves(j: &Json) -> usize {
    match j {
        Json::Array(a) => a.iter().map(leaves).sum(),
        Json::Object(o) => o.iter().map(|(_, v)| leaves(v)).sum(),
        _ => 1,
    }
}

/// The cap at its edge, on `springs_json` itself: three springs answer
/// within a cap of their own values and are refused one value under it,
/// naming their count, their values and the cap.
#[test]
fn the_springs_answer_holds_to_its_cap_at_its_edge() {
    let sc = Scene::parse(&scene_text(true, true), None).unwrap();
    let all = involve_viewer::lay::springs_json(&sc, usize::MAX).unwrap();
    let held = leaves(&all);
    assert_eq!(involve_viewer::lay::springs_json(&sc, held), Ok(all));
    let e = involve_viewer::lay::springs_json(&sc, held - 1).unwrap_err();
    assert_eq!((e.springs, e.values, e.cap), (2, held, held - 1));
}

/// The real path, through `App::handle` at the viewer's cap: a scene with
/// one spring more than the cap holds (some 60,000; its reading takes a
/// minute or more here, so the full tier runs it).
#[test]
fn springs_past_the_answers_cap_are_refused_by_name() {
    if !involve_testkit::full_tier() {
        println!("SKIPPED: a scene of 60,000 springs: the full tier (`--features reference`)");
        return;
    }
    // a spring's values as an answer holds them (one spring of the
    // scene's shape), and the fewest springs past the cap
    let one = r#",
  "springs": [
   {"name": "sNAME", "body_a": "Weight", "point_a": [0, 0, 0], "point_b": [0, 0, 0],
    "stiffness": 50, "preload": 0.5}
  ]"#;
    let dir = root(
        "springs-one",
        &SCENE
            .replace("MASS", r#", "mass": 0.1"#)
            .replace("SPRINGS", &one.replace("NAME", "0")),
        false,
    );
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "scene");
    let per = leaves(&springs(&ok(&app, &format!("run={id}&springs=1")))[0]);
    let cap = involve_viewer::app::TURNS_VALUES_MAX;
    let n = cap / per + 1;
    let item = &one[one.find('{').unwrap()..=one.rfind('}').unwrap()];
    let list: Vec<String> = (0..n)
        .map(|i| item.replace("NAME", &i.to_string()))
        .collect();
    let many = format!(",\n  \"springs\": [\n{}\n  ]", list.join(",\n"));
    let dir = root(
        "springs-many",
        &SCENE
            .replace("MASS", r#", "mass": 0.1"#)
            .replace("SPRINGS", &many),
        false,
    );
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "scene");
    let (status, body) = nodes(&app, &format!("run={id}&springs=1"));
    assert_eq!(status, 422, "{n} springs: {}", &body[..body.len().min(400)]);
    for word in [
        "springs",
        &n.to_string(),
        &(n * per).to_string(),
        &cap.to_string(),
    ] {
        assert!(body.contains(word), "{word} in {body}");
    }
    // without the springs the answer is the cords', as before
    let plain = ok(&app, &format!("run={id}"));
    assert!(!plain.contains("\"springs\""));
}

/// The scene with its looks (rung F.3's optional fields, rung F.4's
/// `looks=1`): the hanging spring sized and coloured, the side one left
/// bare, a body and the cord coloured.  Version 5 is the one that reads
/// them (`APPEARANCE_SCENE_VERSION`).
fn looks_text() -> String {
    scene_text(true, true)
        .replace(
            "\"involve_scene\": 4",
            &format!(
                "\"involve_scene\": {}",
                involve_scene::APPEARANCE_SCENE_VERSION
            ),
        )
        .replace(
            r#""max_length": 0.3}"#,
            r##""max_length": 0.3,
    "diameter": 0.006, "wire_diameter": 0.0008, "turns": 7.5, "color": "#c0ffee"}"##,
        )
        .replace(
            r#""axis": [0, 0, -1], "mass": 0.1}"#,
            r##""axis": [0, 0, -1], "mass": 0.1, "color": "#a01020"}"##,
        )
        .replace(
            r#""diameter": 0.001,"#,
            r##""diameter": 0.001, "color": "#2040ff","##,
        )
}

/// A root holding the scene and, with `run`, its run's trajectory.npz and
/// tendon.npz, each by the run's own writer.
fn root_with_tendon(name: &str, text: &str, run: bool) -> PathBuf {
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

fn answer(app: &App, path: &str, query: &str) -> (u16, String) {
    let r = app.handle("GET", path, query);
    (r.status, String::from_utf8_lossy(&r.body).into_owned())
}

fn keys(j: &Json) -> Vec<String> {
    let Json::Object(o) = j else { panic!("{j:?}") };
    o.iter().map(|(k, _)| k.clone()).collect()
}

/// `/api/nodes?springs=1&looks=1` (rung F.4): each spring gains, after
/// `max_length`, its `diameter`, `wire_diameter`, `turns` and `color` as
/// the scene gives them, null for each it leaves out; the same for the
/// scene alone and its run.  Without `looks`, or with `looks=0`, the answer
/// is what it was byte for byte; `looks` without `springs` adds nothing
/// (it has no spring to add to); any value above 0 is 1.
#[test]
fn looks_adds_each_springs_sizes_and_colour_the_same_for_the_scene_alone_and_its_run() {
    let mut answers = Vec::new();
    for kind in ["scene", "trajectory"] {
        let dir = root_with_tendon(&format!("looks-{kind}"), &looks_text(), kind != "scene");
        let app = App::new(std::slice::from_ref(&dir), None);
        let id = id_of(&app, kind);
        for base in [
            format!("run={id}"),
            format!("run={id}&bends=1"),
            format!("run={id}&springs=1"),
            format!("run={id}&bends=1&springs=1"),
        ] {
            let plain = ok(&app, &base);
            assert_eq!(plain, ok(&app, &format!("{base}&looks=0")), "{kind} {base}");
            if !base.contains("springs") {
                assert_eq!(plain, ok(&app, &format!("{base}&looks=1")), "{kind} {base}");
            }
        }
        let plain = ok(&app, &format!("run={id}&springs=1"));
        let with = ok(&app, &format!("run={id}&springs=1&looks=1"));
        assert_eq!(with, ok(&app, &format!("run={id}&springs=1&looks=3")));
        // the four fields appended to each spring, nothing else moved
        let (p, w) = (springs(&plain), springs(&with));
        assert_eq!(p.len(), w.len());
        for (a, b) in p.iter().zip(&w) {
            let mut want = keys(a);
            want.extend(["diameter", "wire_diameter", "turns", "color"].map(String::from));
            assert_eq!(keys(b), want, "{kind}");
            let Json::Object(bo) = b else { panic!() };
            assert_eq!(&Json::Object(bo[..bo.len() - 4].to_vec()), a, "{kind}");
        }
        let (hang, side) = (&w[0], &w[1]);
        assert_eq!(num(hang, "diameter"), Some(0.006));
        assert_eq!(num(hang, "wire_diameter"), Some(0.0008));
        assert_eq!(num(hang, "turns"), Some(7.5));
        assert_eq!(hang.get("color").and_then(Json::as_str), Some("#c0ffee"));
        for k in ["diameter", "wire_diameter", "turns", "color"] {
            assert_eq!(side.get(k), Some(&Json::Null), "{kind}: {k} not given");
        }
        answers.push(with);
    }
    assert_eq!(answers[0], answers[1], "the scene alone and its run");
}

/// `/api/run?looks=1` (rung F.4): each body and each cable gains a last
/// field, `color`, the scene's own (`bodies[].color`,
/// `tendons.cables[].color`) or null; the protocol's `colour` (the kind's)
/// is unchanged.  With `chain=1` too, `color` comes after `parent`.  The
/// scene alone and its run give the same colours; without `looks` the
/// answer is what it was byte for byte.
#[test]
fn looks_adds_each_bodys_and_cables_colour() {
    let mut colours = Vec::new();
    for kind in ["scene", "trajectory"] {
        let dir = root_with_tendon(&format!("looks-run-{kind}"), &looks_text(), kind != "scene");
        let app = App::new(std::slice::from_ref(&dir), None);
        let id = id_of(&app, kind);
        for chain in ["", "&chain=1"] {
            let (s, plain) = answer(&app, "/api/run", &format!("run={id}{chain}"));
            assert_eq!(s, 200, "{plain}");
            let (_, zero) = answer(&app, "/api/run", &format!("run={id}{chain}&looks=0"));
            assert_eq!(plain, zero, "{kind}{chain}: looks=0 is the plain answer");
            let (s, with) = answer(&app, "/api/run", &format!("run={id}{chain}&looks=1"));
            assert_eq!(s, 200, "{with}");
            let (p, w) = (loads(&plain).unwrap(), loads(&with).unwrap());
            assert_eq!(keys(&p), keys(&w), "{kind}: only the items grow");
            let mut got = Vec::new();
            for list in ["bodies", "cables"] {
                let (Some(Json::Array(pa)), Some(Json::Array(wa))) = (p.get(list), w.get(list))
                else {
                    panic!("{list}")
                };
                assert_eq!(pa.len(), wa.len());
                for (a, b) in pa.iter().zip(wa) {
                    let mut want = keys(a);
                    want.push("color".into());
                    assert_eq!(keys(b), want, "{kind}{chain}: {list}");
                    let Json::Object(bo) = b else { panic!() };
                    assert_eq!(&Json::Object(bo[..bo.len() - 1].to_vec()), a);
                    got.push(b.get("color").cloned().unwrap());
                }
            }
            let s = |x: &str| Json::Str(x.into());
            // Top, Frame, Weight; the one cord
            assert_eq!(
                got,
                [Json::Null, Json::Null, s("#a01020"), s("#2040ff")],
                "{kind}{chain}"
            );
            colours.push(got);
        }
    }
    assert!(colours.windows(2).all(|w| w[0] == w[1]), "{colours:?}");
}

/// `looks` is read as `bends` is on both endpoints: `-1`, `x`, empty or a
/// fraction is 422 naming it.
#[test]
fn looks_is_refused_by_name_as_bends_is() {
    let dir = root_with_tendon("looks-refused", &looks_text(), false);
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "scene");
    for path in ["/api/run", "/api/nodes"] {
        for bad in ["-1", "x", "", "1.5"] {
            let (status, body) = answer(&app, path, &format!("run={id}&springs=1&looks={bad}"));
            assert_eq!(status, 422, "{path} looks={bad}: {body}");
            assert!(body.contains("\"looks\""), "{path} looks={bad}: {body}");
        }
    }
}

/// `/api/turns?springs=1` (rung F.4) on this scene's run: both springs in
/// the scene's order, a value a frame each, the file's own columns; its
/// scene alone has no frames to give them (404), and a run of the scene
/// with no springs answers an empty list.
#[test]
fn a_spring_runs_series_and_its_scene_alone() {
    let dir = root_with_tendon("springs-series", &looks_text(), true);
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "trajectory");
    let body = {
        let (s, b) = answer(
            &app,
            "/api/turns",
            &format!("run={id}&count=1000&springs=1"),
        );
        assert_eq!(s, 200, "{b}");
        loads(&b).unwrap()
    };
    let Some(Json::Int(frames)) = body.get("frames").cloned() else {
        panic!("{body:?}")
    };
    let Some(Json::Array(list)) = body.get("springs") else {
        panic!("{body:?}")
    };
    let names: Vec<_> = list
        .iter()
        .map(|s| s.get("name").and_then(Json::as_str).unwrap())
        .collect();
    assert_eq!(names, ["hang", "side"]);
    let mut z = involve_viewer::npz::Npz::open(&dir.join("tendon.npz")).unwrap();
    let force = z.array("spring_force").unwrap().to_f64().unwrap();
    let length = z.array("spring_length").unwrap().to_f64().unwrap();
    for (k, s) in list.iter().enumerate() {
        for (key, file) in [("force", &force), ("length", &length)] {
            let Some(Json::Array(v)) = s.get(key) else {
                panic!()
            };
            assert_eq!(i64::try_from(v.len()).unwrap(), frames, "{key}");
            for (f, x) in v.iter().enumerate() {
                assert_eq!(x.as_f64().unwrap(), file[f * 2 + k], "{key} {k} {f}");
            }
        }
    }
    // the scene alone, beside it in a root of its own
    let alone = root_with_tendon("springs-series-alone", &looks_text(), false);
    let app = App::new(std::slice::from_ref(&alone), None);
    let sid = id_of(&app, "scene");
    let (s, b) = answer(&app, "/api/turns", &format!("run={sid}&springs=1"));
    assert_eq!(s, 404, "{b}");
    // the run of the scene with no springs
    let none = root_with_tendon("springs-series-none", &scene_text(true, false), true);
    let app = App::new(std::slice::from_ref(&none), None);
    let nid = id_of(&app, "trajectory");
    let (s, b) = answer(&app, "/api/turns", &format!("run={nid}&springs=1"));
    assert_eq!(s, 200, "{b}");
    assert!(b.ends_with(",\"springs\":[]}"), "{b}");
}

/// The answers `ui/src/api.ts`'s decoders are tested on (rung F.4,
/// `ui/src/decode.test.ts`): each fixture under `ui/src/fixtures/` is this
/// server's answer to its request, byte for byte, so the app's decoder and
/// the server cannot drift apart unseen (ground rule 5: a file a test
/// compares against was written by Involve).  The scene with looks is the
/// design fixture `tests/design/spring/above_solid` (a sized, coloured
/// spring, a coloured body and cord), alone; the series is the smoke
/// spring run's first frames.  `INVOLVE_WRITE_FIXTURES=1` writes them
/// (their command, after a protocol growth); otherwise a difference fails.
#[test]
fn the_apps_fixtures_are_this_servers_answers() {
    let repo = involve_testkit::repo_root();
    let fixtures = repo.join("ui/src/fixtures");
    let design = repo.join("tests/design/spring/above_solid");
    let spring = involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1/spring");
    let asks: [(&str, &PathBuf, &str, &str); 3] = [
        (
            "looks_run.json",
            &design,
            "/api/run",
            "run=0%2Fscene.json&chain=1&looks=1",
        ),
        (
            "looks_nodes.json",
            &design,
            "/api/nodes",
            "run=0%2Fscene.json&bends=1&springs=1&looks=1",
        ),
        (
            "springs_turns.json",
            &spring,
            "/api/turns",
            "run=0%2Ftrajectory.npz&start=0&count=3&joints=1&rates=1&springs=1",
        ),
    ];
    let write = std::env::var_os("INVOLVE_WRITE_FIXTURES").is_some();
    for (file, root, path, query) in asks {
        let app = App::new(std::slice::from_ref(root), None);
        let (status, body) = answer(&app, path, query);
        assert_eq!(status, 200, "{path}?{query}: {body}");
        let at = fixtures.join(file);
        if write {
            std::fs::write(&at, &body).unwrap();
            println!("wrote {} ({} bytes)", at.display(), body.len());
        }
        let held = std::fs::read_to_string(&at).unwrap_or_default();
        assert_eq!(
            held, body,
            "{file} is not this server's answer to {path}?{query}: \
             INVOLVE_WRITE_FIXTURES=1 cargo test -p involve-viewer --test springs writes it"
        );
    }
}
