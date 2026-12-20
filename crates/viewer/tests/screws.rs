//! A scene's screws and joint springs in the viewer (rung X.6, 1.14.0,
//! goal-v1.14.0's item 6, its server half): `/api/nodes?screws=1` and
//! `&joint_springs=1`, `/api/turns?screws=1` and `&joint_springs=1`, and
//! the summary's `kind_colours`, as `pins.rs` holds the pins.
//!
//! The scenes are the ladder's (`tests/cases/`, X.1): `screw_lift` (a
//! motor lifting a nut on a right-hand lead screw through its thread's
//! friction), run a quarter of its duration with a joint spring of its own
//! added on the screw (`lift_spring`, so one run holds both kinds, in their
//! order), and `torsion_lid` (a lid on a hinge with a torsion spring and
//! its damper, its rest given).  The test runs each with the tendon mode
//! and writes trajectory.npz and tendon.npz with the run's own writers
//! beside a copy of the scene (X.5's `screw_turn` and `screw_torque` named
//! by `meta.screws`, `joint_spring_moment` and `joint_spring_q` by
//! `meta.joint_springs`).
//!
//! - `/api/nodes?screws=1` adds, in a scene with a screw, a last field
//!   `screws`: each by its body's name and index, its axis (unit) and a
//!   point of it in the body's frame, its pitch, hand and thread radius;
//!   `joint_springs=1` a last field `joint_springs`: each one's body, joint,
//!   axis, stiffness, damping, rest and travel, and its coil's looks;
//! - `/api/turns?screws=1` adds `screws`, each one's `turn` and `torque`,
//!   and `joint_springs=1` adds `joint_springs`, each one's `moment` and
//!   `q`: tendon.npz's own columns number for number (bit for bit);
//! - without them, with `=0`, or in a scene or run with none, each answer
//!   is what it was, byte for byte, and the answer with one is that answer
//!   with the field added;
//! - each is read as `springs` is: `-1`, `x`, empty or a fraction is 422
//!   naming it, on both endpoints;
//! - each is bounded: the scene's answer within 1,048,576 values (at its
//!   edge, on the lay's function), the series' arrays within
//!   `VIEW_FIELDS_MAX` bytes (at its edge); a scene whose screws or joint
//!   springs are not the file's is refused naming the file;
//! - `kind_colours` lists `screw` (last) only in a scene with one, and a
//!   screw body's `colour` is it.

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
use involve_viewer::app::{App, KIND_COLOURS, TURNS_VALUES_MAX};
use involve_viewer::turns::{JointSprings, Screws, Src};

/// A ladder case's scene text (`tests/cases/<name>/scene.json`).
fn ladder(name: &str) -> String {
    let p = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/cases")
        .join(name)
        .join("scene.json");
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// The scene's `scenario.duration` replaced by `over` of it.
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

/// The joint spring added on `screw_lift`'s screw: its name, stiffness
/// (N/m), damping (N s/m) and rest (m).
const LIFT_SPRING: (&str, f64, f64, f64) = ("lift_spring", 40.0, 0.5, 0.002);

/// `screw_lift`, a quarter of its duration, with [`LIFT_SPRING`] on its
/// screw `Nut`.
fn screw_spring() -> String {
    let (name, k, c, rest) = LIFT_SPRING;
    let text = ladder("screw_lift");
    let from = "\"joints\":";
    assert_eq!(text.matches(from).count(), 1);
    let text = text.replace(
        from,
        &format!(
            "\"springs\": [{{\"name\": \"{name}\", \"joint\": \"Nut\", \"stiffness\": {k}, \
             \"damping\": {c}, \"rest\": {rest}, \"max_deflection\": 0.01}}], {from}"
        ),
    );
    shortened(&text, 4.0)
}

/// A case's scene text by its name here.
fn case_text(case: &str) -> String {
    match case {
        "screw_spring" => screw_spring(),
        "torsion_lid" => ladder("torsion_lid"),
        other => panic!("{other}: not a case of this file"),
    }
}

/// A root holding the scene (`scene.json`) alone.
fn root(name: &str, text: &str) -> PathBuf {
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), name);
    std::fs::write(dir.join("scene.json"), text).unwrap();
    dir
}

/// A case's run, made once a case for the file's tests.
fn case_run(case: &'static str) -> &'static PathBuf {
    static SCREW: OnceLock<PathBuf> = OnceLock::new();
    static LID: OnceLock<PathBuf> = OnceLock::new();
    let cell = match case {
        "screw_spring" => &SCREW,
        "torsion_lid" => &LID,
        other => panic!("{other}: not a case of this file's runs"),
    };
    cell.get_or_init(|| {
        let dir =
            involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), &format!("screws-{case}-run"));
        std::fs::write(dir.join("scene.json"), case_text(case)).unwrap();
        let sc = Scene::load(dir.join("scene.json")).unwrap();
        let r = involve_tendon::run(&sc, None, None).unwrap();
        assert!(r.error.is_none(), "{:?}", r.error);
        involve_output::trajectory::write_trajectory_npz(&dir.join("trajectory.npz"), &r).unwrap();
        involve_output::tendon::write_tendon_npz(&dir.join("tendon.npz"), &r).unwrap();
        dir
    })
}

/// A root of its own holding a copy of a case's run, the scene's text
/// replaced by `text` when given.
fn case_root(case: &'static str, name: &str, text: Option<&str>) -> PathBuf {
    let src = case_run(case);
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), name);
    for f in ["scene.json", "trajectory.npz", "tendon.npz"] {
        std::fs::copy(src.join(f), dir.join(f)).unwrap();
    }
    if let Some(t) = text {
        std::fs::write(dir.join("scene.json"), t).unwrap();
    }
    dir
}

/// The id `/api/runs` lists of a kind ("scene" or "trajectory"), escaped.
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

fn num(j: &Json, k: &str) -> f64 {
    j.get(k)
        .and_then(Json::as_f64)
        .unwrap_or_else(|| panic!("{k}: {j:?}"))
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

/// The protocol's fields of a screw in `/api/nodes`, in order.
const SCREW_KEYS: [&str; 7] = ["name", "index", "axis", "point", "pitch", "hand", "radius"];

/// The protocol's fields of a joint spring in `/api/nodes`, in order.
const JOINT_SPRING_KEYS: [&str; 14] = [
    "name",
    "body",
    "body_index",
    "joint",
    "axis",
    "point",
    "stiffness",
    "damping",
    "rest",
    "travel",
    "diameter",
    "wire_diameter",
    "turns",
    "color",
];

/// `/api/nodes`' screws and joint springs checked against the scene's own
/// fields, every number derived from the scene.
fn check_against_scene(case: &str, body: &str) {
    let sc = Scene::parse(&case_text(case), None).unwrap();
    let td = sc.tendons.as_ref().unwrap();
    let screws: Vec<_> = sc
        .bodies
        .iter()
        .enumerate()
        .filter(|(_, b)| b.kind == involve_scene::Kind::Screw)
        .collect();
    let answer_json = loads(body).unwrap();
    if screws.is_empty() {
        assert!(
            answer_json.get("screws").is_none(),
            "{case}: no screws field"
        );
    } else {
        let got = list(body, "screws");
        assert_eq!(got.len(), screws.len());
        for (g, (i, b)) in got.iter().zip(&screws) {
            assert_eq!(keys(g), SCREW_KEYS);
            assert_eq!(text(g, "name"), b.name);
            assert_eq!(int(g, "index"), *i);
            // the scenes here are at the identity's pose: the body's frame
            // is the world's, so its axis is the scene's made unit
            let a = b.axis.unwrap();
            let n = a.iter().map(|x| x * x).sum::<f64>().sqrt();
            assert_eq!(v3(g.get("axis")), a.map(|x| x / n));
            assert_eq!(v3(g.get("point")), [0.0; 3]);
            assert_eq!(num(g, "pitch"), b.pitch.unwrap());
            assert_eq!(text(g, "hand"), b.hand.unwrap().name());
            let r = td.joints.iter().find(|t| t.body == b.name).unwrap().radius;
            assert_eq!(num(g, "radius"), r);
        }
    }
    if td.joint_springs.is_empty() {
        assert!(
            answer_json.get("joint_springs").is_none(),
            "{case}: no joint_springs"
        );
    } else {
        let md = involve_tendon::Model::new(&sc, None).unwrap();
        let got = list(body, "joint_springs");
        assert_eq!(got.len(), td.joint_springs.len());
        for (g, js) in got.iter().zip(&td.joint_springs) {
            assert_eq!(keys(g), JOINT_SPRING_KEYS);
            assert_eq!(text(g, "name"), js.name);
            assert_eq!(text(g, "body"), js.joint);
            let at = sc.bodies.iter().position(|b| b.name == js.joint).unwrap();
            assert_eq!(int(g, "body_index"), at);
            let kind = sc.bodies[at].kind.name();
            let joint = if kind == "driven" { "hinge" } else { kind };
            assert_eq!(text(g, "joint"), joint);
            let ax = sc.bodies[at].axis.unwrap();
            let n = ax.iter().map(|x| x * x).sum::<f64>().sqrt();
            assert_eq!(v3(g.get("axis")), ax.map(|x| x / n));
            assert_eq!(num(g, "stiffness"), js.stiffness);
            assert_eq!(num(g, "damping"), js.damping);
            let m = md.joint_springs.iter().find(|m| m.name == js.name).unwrap();
            assert_eq!(num(g, "rest").to_bits(), m.q0.to_bits(), "the model's q0");
            match js.max_deflection {
                Some(t) => assert_eq!(num(g, "travel"), t),
                None => assert_eq!(g.get("travel"), Some(&Json::Null)),
            }
        }
    }
}

/// `/api/nodes?screws=1&joint_springs=1` on each case, the scene alone and
/// its run: the same answer, the scene's fields, the screws before the
/// joint springs, each the last field asked.
#[test]
fn a_screw_scene_alone_and_its_run_answer_the_same_screws_and_joint_springs() {
    for (case, last) in [
        ("screw_spring", ["screws", "joint_springs"]),
        ("torsion_lid", ["pins", "joint_springs"]),
    ] {
        let mut answers = Vec::new();
        for kind in ["scene", "trajectory"] {
            let dir = if kind == "scene" {
                root(&format!("screws-{case}-nodes-alone"), &case_text(case))
            } else {
                case_root(case, &format!("screws-{case}-nodes-run"), None)
            };
            let app = App::new(std::slice::from_ref(&dir), None);
            let id = id_of(&app, kind);
            let body = ok(
                &app,
                "/api/nodes",
                &format!("run={id}&pins=1&screws=1&joint_springs=1"),
            );
            check_against_scene(case, &body);
            let order = keys(&loads(&body).unwrap());
            let tail = &order[order.len() - 2..];
            if case == "torsion_lid" {
                // no pin, no screw: the joint springs alone are added
                assert_eq!(tail[1], last[1], "{order:?}");
                assert!(!order.iter().any(|k| k == "screws" || k == "pins"));
            } else {
                assert_eq!(tail, last, "{order:?}");
            }
            answers.push(body);
        }
        assert_eq!(
            answers[0], answers[1],
            "{case}: the scene alone and its run"
        );
        println!(
            "{case}: {}",
            &answers[0][answers[0]
                .find(",\"screws\"")
                .or(answers[0].find(",\"joint_springs\""))
                .unwrap()
                + 1..]
        );
    }
}

/// A screw body turned at the scene's pose: its axis answered in its own
/// frame, `R0^T a` (a quarter turn about x takes the world's z to the
/// body's y), a left hand named, and a screw with no `joints[]`
/// entry answers a null radius.
#[test]
fn a_turned_screws_axis_is_its_own_frames() {
    let h = std::f64::consts::FRAC_1_SQRT_2;
    // the document edited (rung AN.6: the scene is version 19, each body
    // written with its `quaternion`, `joints` a top-level section)
    let scene = common::edited(&ladder("screw_lift"), |doc| {
        let nut = "bodies.Nut";
        assert_eq!(
            common::at(doc, nut).get("position"),
            Some(&common::json("[0, 0, 0.1]"))
        );
        common::put(
            doc,
            nut,
            "quaternion",
            common::json(&format!("[{h}, 0, 0, {h}]")),
        );
        assert_eq!(
            common::at(doc, nut).get("hand"),
            Some(&common::json("\"right\""))
        );
        common::put(doc, nut, "hand", common::json("\"left\""));
        assert_eq!(
            common::take(doc, "", "joints"),
            common::json("[{\"body\": \"Nut\", \"mu\": 0.2, \"radius\": 0.004}]")
        );
    });
    assert!(
        scene.contains("quaternion") && !scene.contains("\"joints\""),
        "{scene}"
    );
    let dir = root("screws-turned", &scene);
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "scene");
    let s = &list(
        &ok(&app, "/api/nodes", &format!("run={id}&screws=1")),
        "screws",
    )[0];
    let a = v3(s.get("axis"));
    for (got, want) in a.iter().zip([0.0, 1.0, 0.0]) {
        assert!((got - want).abs() < 1e-15, "{a:?}");
    }
    assert_eq!(text(s, "hand"), "left");
    assert_eq!(s.get("radius"), Some(&Json::Null));
    println!("turned: axis {a:?}, hand left, radius null");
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
fn series(j: Option<&Json>) -> Vec<f64> {
    let Some(Json::Array(v)) = j else {
        panic!("{j:?}")
    };
    v.iter().map(|x| x.as_f64().unwrap()).collect()
}

/// A series' fields, each with the tendon.npz array it is.
type Fields = [(&'static str, &'static str); 2];

/// The series each parameter adds: its key, the meta's list, and each
/// field with the tendon.npz array it is.
const SERIES: [(&str, &str, Fields); 2] = [
    (
        "screws",
        "screws",
        [("turn", "screw_turn"), ("torque", "screw_torque")],
    ),
    (
        "joint_springs",
        "joint_springs",
        [("moment", "joint_spring_moment"), ("q", "joint_spring_q")],
    ),
];

/// `/api/turns?screws=1&joint_springs=1` on each case's run: each item by
/// its meta name, each field the file's own column number for number (bit
/// for bit), the screws before the joint springs, after every other
/// series asked; a window of the run its frames; the cap counting their
/// values; the scene alone has no frames (404).
#[test]
fn the_screws_and_joint_springs_series_are_the_files_columns_number_for_number() {
    for case in ["screw_spring", "torsion_lid"] {
        let dir = case_root(case, &format!("screws-{case}-series"), None);
        let app = App::new(std::slice::from_ref(&dir), None);
        let id = id_of(&app, "trajectory");
        let tendon = dir.join("tendon.npz");
        let meta = npz_meta(&tendon);
        let body = loads(&ok(
            &app,
            "/api/turns",
            &format!("run={id}&springs=1&pins=1&screws=1&joint_springs=1"),
        ))
        .unwrap();
        let order = keys(&body);
        let frames = int(&body, "count");
        assert_eq!(npz_f64(&tendon, "t").1, [frames], "the whole run");
        let mut present = Vec::new();
        for (key, mkey, fields) in SERIES {
            let Some(Json::Array(names)) = meta.get(mkey) else {
                assert!(
                    body.get(key).is_none(),
                    "{case}: no {key} without meta.{mkey}"
                );
                continue;
            };
            present.push(key);
            let Some(Json::Array(entries)) = body.get(key) else {
                panic!("{case}: {key}")
            };
            assert_eq!(entries.len(), names.len());
            let mut compared = 0;
            for (j, (e, n)) in entries.iter().zip(names).enumerate() {
                assert_eq!(keys(e), ["name", fields[0].0, fields[1].0]);
                assert_eq!(e.get("name"), Some(n), "meta.{mkey}'s name");
                for (field, array) in fields {
                    let (file, shape) = npz_f64(&tendon, array);
                    assert_eq!(shape, [frames, names.len()], "{array}");
                    let s = series(e.get(field));
                    assert_eq!(s.len(), frames);
                    for (f, x) in s.iter().enumerate() {
                        assert_eq!(
                            x.to_bits(),
                            file[f * names.len() + j].to_bits(),
                            "{case} {key}[{j}].{field} frame {f}"
                        );
                        compared += 1;
                    }
                }
            }
            let last = series(entries[0].get(fields[0].0));
            println!(
                "{case}: {key}: {frames} frames x {} x 2 fields, {compared} values bit for bit; \
                 {} at the end {}",
                names.len(),
                fields[0].0,
                last[frames - 1]
            );
        }
        assert_eq!(&order[order.len() - present.len()..], present, "{order:?}");
        let want: &[&str] = if case == "screw_spring" {
            &["screws", "joint_springs"]
        } else {
            &["joint_springs"]
        };
        assert_eq!(present, want, "{case}");
        // a window of the run: the file's frames from `first`
        let first = 3;
        let win = loads(&ok(
            &app,
            "/api/turns",
            &format!("run={id}&start={first}&count=5&joint_springs=1"),
        ))
        .unwrap();
        let Some(Json::Array(w)) = win.get("joint_springs") else {
            panic!()
        };
        let (file, shape) = npz_f64(&tendon, "joint_spring_q");
        let got = series(w[0].get("q"));
        assert_eq!(got.len(), 5);
        for (i, x) in got.iter().enumerate() {
            assert_eq!(x.to_bits(), file[(first + i) * shape[1]].to_bits());
        }
        // the cap counts the values a frame: a count past it is clamped
        let all = loads(&ok(
            &app,
            "/api/turns",
            &format!("run={id}&count=1000000000&screws=1&joint_springs=1"),
        ))
        .unwrap();
        let clamped = int(&all, "count");
        assert!(
            clamped * 4 <= TURNS_VALUES_MAX && clamped == frames,
            "{clamped}"
        );
    }
    let alone = root("screws-series-alone", &screw_spring());
    let app = App::new(std::slice::from_ref(&alone), None);
    let sid = id_of(&app, "scene");
    for p in ["screws", "joint_springs"] {
        let (s, b) = answer(&app, "/api/turns", &format!("run={sid}&{p}=1"));
        assert_eq!(s, 404, "{b}");
    }
}

/// The fields added at the end, and nothing else moved: for each base
/// query of both endpoints, `=0` and no parameter answer the same bytes,
/// `=7` the same as `=1`, and that answer is the plain one with its last
/// field added (one a case and parameter; none where the case has none).
#[test]
fn without_them_the_answer_is_what_it_was_and_with_them_the_fields_are_added() {
    for (case, params) in [
        ("screw_spring", [("screws", 1), ("joint_springs", 1)]),
        ("torsion_lid", [("screws", 0), ("joint_springs", 1)]),
    ] {
        let dir = case_root(case, &format!("screws-{case}-bytes"), None);
        let app = App::new(std::slice::from_ref(&dir), None);
        let id = id_of(&app, "trajectory");
        let cases = [
            ("/api/turns", ""),
            ("/api/turns", "&joints=1&rates=1"),
            (
                "/api/turns",
                "&springs=1&twists=1&runners=1&couplings=1&pins=1",
            ),
            ("/api/nodes", ""),
            ("/api/nodes", "&bends=1"),
            (
                "/api/nodes",
                "&springs=1&looks=1&twists=1&couplings=1&pins=1",
            ),
        ];
        for (path, base) in cases {
            for (p, added) in params {
                let q = format!("run={id}{base}");
                let plain = ok(&app, path, &q);
                assert_eq!(plain, ok(&app, path, &format!("{q}&{p}=0")), "{path}?{q}");
                assert!(!plain.contains(&format!("\"{p}\"")), "{plain}");
                let with = ok(&app, path, &format!("{q}&{p}=1"));
                assert_eq!(with, ok(&app, path, &format!("{q}&{p}=7")), "{path}?{q}");
                if added == 0 {
                    assert_eq!(with, plain, "{case}: no {p}, the same bytes");
                    continue;
                }
                let open = plain.trim_end().strip_suffix('}').unwrap();
                assert!(with.starts_with(open), "{plain}\n{with}");
                let o = keys(&loads(&with).unwrap());
                assert_eq!(o.last().map(String::as_str), Some(p), "last");
                assert_eq!(o.len(), keys(&loads(&plain).unwrap()).len() + 1);
            }
        }
    }
}

#[test]
fn screws_and_joint_springs_are_refused_by_name_as_springs_is() {
    let dir = case_root("screw_spring", "screws-refused", None);
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "trajectory");
    for p in ["screws", "joint_springs"] {
        for path in ["/api/nodes", "/api/turns"] {
            for bad in ["-1", "x", "", "1.5"] {
                let (status, body) = answer(&app, path, &format!("run={id}&{p}={bad}"));
                assert_eq!(status, 422, "{path} {p}={bad}: {body}");
                assert!(
                    body.contains(&format!("\"{p}\"")),
                    "{path} {p}={bad}: {body}"
                );
                let (s2, b2) = answer(&app, path, &format!("run={id}&springs={bad}"));
                assert_eq!(s2, 422);
                assert_eq!(body, b2.replace("springs", p), "{path} {bad}");
            }
        }
    }
}

/// A scene and a run with neither (the smoke subset's spring run): both
/// answer what they did without the parameters, byte for byte, and the
/// summary's `kind_colours` is the five kinds' without the screw.
#[test]
fn a_scene_and_a_run_without_a_screw_or_joint_spring_answer_what_they_did() {
    let src = involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1/spring");
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "screws-none");
    for e in std::fs::read_dir(&src).unwrap().flatten() {
        std::fs::copy(e.path(), dir.join(e.file_name())).unwrap();
    }
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "trajectory");
    for path in ["/api/turns", "/api/nodes"] {
        let plain = ok(&app, path, &format!("run={id}&springs=1"));
        let with = ok(
            &app,
            path,
            &format!("run={id}&springs=1&screws=1&joint_springs=1"),
        );
        assert_eq!(plain, with, "{path}");
    }
}

/// `kind_colours` on a screw's scene lists every kind of [`KIND_COLOURS`]
/// up to the screw in its order, the screw last, and the screw body's
/// `colour` is the screw's; on a scene without one (the lid's) it lists
/// every kind but the screw, as every answer before rung X.6 did.  (The
/// kinds after the screw, rung AC.8's joints of more than one coordinate,
/// are listed only in a scene with one: `coords.rs` holds them.)
#[test]
fn kind_colours_gains_the_screw_only_in_a_scene_with_one() {
    // every kind up to and including the screw, found by its name rather
    // than stopped at the kind after it (AC.8's verifier's minor note 5,
    // rung AC.11): a kind added after the screw cannot shift it
    let screw_at = KIND_COLOURS
        .iter()
        .position(|(k, _)| *k == "screw")
        .unwrap();
    let all: Vec<String> = KIND_COLOURS[..=screw_at]
        .iter()
        .map(|(k, _)| (*k).to_string())
        .collect();
    assert_eq!(all.last().map(String::as_str), Some("screw"));
    for (case, screw) in [("screw_spring", true), ("torsion_lid", false)] {
        let dir = root(&format!("screws-{case}-colours"), &case_text(case));
        let app = App::new(std::slice::from_ref(&dir), None);
        let id = id_of(&app, "scene");
        let run = loads(&ok(&app, "/api/run", &format!("run={id}"))).unwrap();
        let kc = run.get("kind_colours").unwrap();
        let want = if screw {
            &all[..]
        } else {
            &all[..all.len() - 1]
        };
        assert_eq!(keys(kc), want, "{case}");
        for (k, c) in KIND_COLOURS.iter().take(want.len()) {
            assert_eq!(kc.get(k).and_then(Json::as_str), Some(*c));
        }
        let Some(Json::Array(bodies)) = run.get("bodies") else {
            panic!()
        };
        for b in bodies {
            let kind = text(b, "kind");
            assert_eq!(
                b.get("colour").and_then(Json::as_str),
                kc.get(kind).and_then(Json::as_str),
                "{case}: {kind}'s colour"
            );
        }
        println!("{case}: kind_colours {}", keys(kc).join(", "));
    }
}

/// The series' bounds at their edges: each case reads within the bytes its
/// two arrays take and is refused one byte under them, naming the file,
/// the frames, the items and the bytes.
#[test]
fn the_series_hold_to_their_bound_at_its_edge() {
    let dir = case_run("screw_spring");
    let sc = Scene::load(dir.join("scene.json")).unwrap();
    let path = dir.join("tendon.npz");
    let frames = npz_f64(&path, "t").1[0];
    let bytes = (frames * 2 * 8) as u64;
    let s = Screws::read_within(Src::File(&path), &path, &sc, frames, bytes).unwrap();
    assert_eq!(
        (s.names.clone(), s.per_frame()),
        (vec!["Nut".to_string()], 2)
    );
    let e = Screws::read_within(Src::File(&path), &path, &sc, frames, bytes - 1).unwrap_err();
    for word in [
        path.display().to_string(),
        format!("{frames} frames of 1 screws' turn and friction torque"),
        format!("{bytes} bytes"),
        format!("viewer's {}", bytes - 1),
    ] {
        assert!(e.0.contains(&word), "{word} in {}", e.0);
    }
    println!("screws: refused at {}: {}", bytes - 1, e.0);
    assert_eq!(
        Screws::read(Src::File(&path), &path, &sc, frames).unwrap(),
        s
    );
    let j = JointSprings::read_within(Src::File(&path), &path, &sc, frames, bytes).unwrap();
    assert_eq!(j.names, [LIFT_SPRING.0]);
    let e = JointSprings::read_within(Src::File(&path), &path, &sc, frames, bytes - 1).unwrap_err();
    assert!(
        e.0.contains(&format!(
            "{frames} frames of 1 joint springs' moment and coordinate"
        )),
        "{}",
        e.0
    );
    println!("joint springs: refused at {}: {}", bytes - 1, e.0);
    let e = JointSprings::read(Src::File(&path), &path, &sc, frames + 1).unwrap_err();
    assert!(e.0.contains("float64"), "{}", e.0);
}

/// A scene whose screws or joint springs are not the file's, refused
/// naming the file: the screw renamed in the scene beside its run, and the
/// joint spring renamed; the turns alone still answer.
#[test]
fn a_mismatch_with_the_file_is_refused_naming_it() {
    for (from, to, p, word) in [
        (
            "\"Nut\"",
            "\"Lead\"",
            "screws",
            "meta.screws is not the scene's screws",
        ),
        (
            "\"lift_spring\"",
            "\"other\"",
            "joint_springs",
            "meta.joint_springs is not the scene's joint springs",
        ),
    ] {
        let renamed = screw_spring().replace(from, to);
        Scene::parse(&renamed, None).unwrap();
        let dir = case_root(
            "screw_spring",
            &format!("screws-mismatch-{p}"),
            Some(&renamed),
        );
        let app = App::new(std::slice::from_ref(&dir), None);
        let id = id_of(&app, "trajectory");
        ok(&app, "/api/turns", &format!("run={id}"));
        let (s, b) = answer(&app, "/api/turns", &format!("run={id}&{p}=1"));
        assert_eq!(s, 422, "{b}");
        assert!(
            b.contains("tendon.npz") && b.contains(word),
            "{word} in {b}"
        );
        println!("{b}");
    }
    // the lid's scene with its spring taken out beside its run: the file
    // has a joint spring the scene does not
    // (taken out of the document: rung AN.6's version 19, `springs` a
    // top-level section).  The lid's scene had a stay beside its spring
    // until rung AN.6, which `involve migrate` dropped; a scene of bodies
    // alone is refused (nothing to run), so a load of no force on the lid
    // stands in for it, the scene still with no joint spring.
    let none = common::edited(&ladder("torsion_lid"), |doc| {
        common::take(doc, "", "springs");
        assert!(doc.get("loads").is_none());
        common::put(
            doc,
            "",
            "loads",
            common::json(r#"[{"body": "Lid", "force": [[0, 0, 0, 0], [1, 0, 0, 0]]}]"#),
        );
    });
    Scene::parse(&none, None).unwrap();
    let dir = case_root("torsion_lid", "screws-mismatch-none", Some(&none));
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "trajectory");
    let (s, b) = answer(&app, "/api/turns", &format!("run={id}&joint_springs=1"));
    assert_eq!(s, 422, "{b}");
    assert!(
        b.contains("meta.joint_springs is not the scene's joint springs (1 joint springs against the scene's 0)"),
        "{b}"
    );
}

/// The leaves of an answer, as the cap counts them.
fn leaves(j: &Json) -> usize {
    match j {
        Json::Array(a) => a.iter().map(leaves).sum(),
        Json::Object(o) => o.iter().map(|(_, v)| leaves(v)).sum(),
        _ => 1,
    }
}

/// The nodes' cap at its edge, on the lay's functions: each answers within
/// a cap of its own values and is refused one value under it, naming its
/// count, its values and the cap; a scene with none answers no field at
/// any cap.  The endpoint's own cap is `TURNS_VALUES_MAX`, 2^20.
#[test]
fn the_nodes_answers_hold_to_their_cap_at_its_edge() {
    type Lay = fn(&Scene, usize) -> Result<Vec<(String, Json)>, involve_viewer::lay::TooManyItems>;
    assert_eq!(TURNS_VALUES_MAX, 1 << 20);
    let sc = Scene::parse(&screw_spring(), None).unwrap();
    let lays: [(&str, Lay); 2] = [
        ("screws", involve_viewer::lay::screws_json),
        ("joint_springs", involve_viewer::lay::joint_springs_json),
    ];
    for (key, lay) in lays {
        let all = lay(&sc, usize::MAX).unwrap();
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].0, key);
        let held = leaves(&all[0].1);
        assert_eq!(lay(&sc, held), Ok(all));
        let e = lay(&sc, held - 1).unwrap_err();
        assert_eq!((e.items, e.values, e.cap), (1, held, held - 1));
        println!("{key}: {held} values, refused at a cap of {}", held - 1);
        let plain = Scene::load(
            involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1/spring/scene.json"),
        )
        .unwrap();
        assert_eq!(lay(&plain, 0), Ok(Vec::new()));
    }
}

/// The ladder's runs packed (`screw_lift.isim` and `torsion_lid.isim`, rung
/// X.5's files; since rung AN.2 run here from their cases into a temp folder,
/// `common::case_isim`), served from their containers:
/// each series its member tendon.npz's columns bit for bit.
#[test]
fn the_packed_ladder_runs_answer_from_their_containers() {
    for (name, key, mkey, field, array) in [
        ("screw_lift", "screws", "screws", "torque", "screw_torque"),
        (
            "torsion_lid",
            "joint_springs",
            "joint_springs",
            "moment",
            "joint_spring_moment",
        ),
    ] {
        let file = format!("{name}.isim");
        let tmp = common::Temp::new(&format!("screws-{name}"));
        let dir = tmp.path().to_path_buf();
        common::case_isim(name, &dir);
        let app = App::new(std::slice::from_ref(&dir), None);
        let id = format!("0%2F{file}");
        let c = involve_container::Container::open(dir.join(&file)).unwrap();
        let bytes = std::sync::Arc::new(c.read("tendon.npz").unwrap());
        let label = PathBuf::from(format!("{file}[tendon.npz]"));
        let mut z =
            involve_viewer::npz::Npz::from_bytes(involve_viewer::npz::Shared(bytes), &label)
                .unwrap();
        let a = z.array(array).unwrap();
        let (col, shape) = (a.to_f64().unwrap(), a.shape.clone());
        let meta = loads(&z.array("meta").unwrap().to_str().unwrap()).unwrap();
        let body = loads(&ok(&app, "/api/turns", &format!("run={id}&{key}=1"))).unwrap();
        assert_eq!(int(&body, "count"), shape[0], "the whole run");
        let Some(Json::Array(items)) = body.get(key) else {
            panic!("{body:?}")
        };
        assert_eq!(
            Some(&Json::Array(
                items
                    .iter()
                    .map(|i| i.get("name").unwrap().clone())
                    .collect()
            )),
            meta.get(mkey)
        );
        let s = series(items[0].get(field));
        for (f, x) in s.iter().enumerate() {
            assert_eq!(x.to_bits(), col[f * shape[1]].to_bits(), "{name} frame {f}");
        }
        let nodes = ok(&app, "/api/nodes", &format!("run={id}&{key}=1"));
        assert_eq!(list(&nodes, key).len(), shape[1]);
        println!("{file}: {} frames of {array} bit for bit", shape[0]);
    }
}
