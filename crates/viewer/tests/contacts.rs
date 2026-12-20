//! A scene's contacts in the viewer (rung Y.7, 1.15.0, goal-v1.15.0's item
//! 5, its server half): `/api/nodes?contacts=1` and `/api/turns?contacts=1`,
//! as `screws.rs` holds the screws.
//!
//! The scenes are the ladder's (`tests/cases/`, Y.1): `contact_latch` (a
//! bar's nose, a face's point, on a hinged hook's tooth face: the point on a
//! face) and `contact_lever_drag` (a lever's cylinder tip on a sliding
//! block's top face: the cylinder on a face), each run in the test with the
//! tendon mode and written with the run's own writers beside a copy of the
//! scene (Y.3 to Y.6's `contact_normal`, `contact_gap`, `contact_friction`
//! and `contact_point`, named by `meta.contacts`); and the packed
//! `contact_pin_slot.isim` (a cylinder in a bore; run from its case into a
//! temp folder since rung AN.2, `common::case_isim`), served
//! from its container.
//!
//! - `/api/nodes?contacts=1` adds a last field `contacts`: each pair's name,
//!   its bodies by name and index, both guides as data (kind, shape and the
//!   shape's parameters in the body's own frame) and its `mu` as the run
//!   reads it, with `mu_given`;
//! - `/api/turns?contacts=1` adds `contacts`, each one's `normal`,
//!   `friction` (a world vector a frame), `gap` and `point` (a world point a
//!   frame): tendon.npz's own arrays number for number (bit for bit);
//! - without it, or with `=0`, each answer is what it was, byte for byte,
//!   and the answer with it is that answer with the field added; a scene
//!   or run with none answers `contacts: []`;
//! - it is read as `springs` is: `-1`, `x`, empty or a fraction is 422
//!   naming it, on both endpoints;
//! - it is bounded: the scene's answer within 1,048,576 values (at its
//!   edge, on the lay's function), the series' four arrays within
//!   `VIEW_FIELDS_MAX` bytes (at its edge); a scene whose contacts are not
//!   the file's is refused naming the file.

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
use involve_scene::guides::Shape;
use involve_scene::json::{Json, loads};
use involve_viewer::app::{App, TURNS_VALUES_MAX};
use involve_viewer::turns::{Contacts, Src};

/// A ladder case's scene text (`tests/cases/<name>/scene.json`).
fn ladder(name: &str) -> String {
    let p = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/cases")
        .join(name)
        .join("scene.json");
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// The scene's `scenario.duration` replaced by `1 / over` of it (the test's
/// runs need frames of a closed contact, not the case's whole stroke).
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

/// The cases this file runs: the latch at half its stroke (the bar's nose
/// held on the tooth, a point on a face), the lever's drag whole (its tip
/// on the block, a cylinder on a face).
const CASES: [&str; 2] = ["contact_latch", "contact_lever_drag"];

/// A case's scene text by its name here.
fn case_text(case: &str) -> String {
    match case {
        "contact_latch" => shortened(&ladder(case), 2.0),
        "contact_lever_drag" => ladder(case),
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
fn case_run(case: &str) -> &'static PathBuf {
    static LATCH: OnceLock<PathBuf> = OnceLock::new();
    static LEVER: OnceLock<PathBuf> = OnceLock::new();
    let cell = match case {
        "contact_latch" => &LATCH,
        "contact_lever_drag" => &LEVER,
        other => panic!("{other}: not a case of this file's runs"),
    };
    cell.get_or_init(|| {
        let dir =
            involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), &format!("contacts-{case}-run"));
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
fn case_root(case: &str, name: &str, text: Option<&str>) -> PathBuf {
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

fn unit(v: [f64; 3]) -> [f64; 3] {
    let n = v.iter().map(|x| x * x).sum::<f64>().sqrt();
    v.map(|x| x / n)
}

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a.iter().zip(&b).map(|(x, y)| x * y).sum()
}

/// `v`'s part off the unit direction `k`, made unit: the solver's face `u`
/// and guide `ref` (`involve_tendon::model`, `unit(v - (v.k) k)`), written
/// out here, not taken from the viewer.
fn off(v: [f64; 3], k: [f64; 3]) -> [f64; 3] {
    let d = dot3(v, k);
    unit([v[0] - d * k[0], v[1] - d * k[1], v[2] - d * k[2]])
}

/// Two directions equal within a few roundings (the test's arithmetic is
/// its own, so the last bit may differ from the viewer's).
fn near3(got: [f64; 3], want: [f64; 3], what: &str) {
    for (g, w) in got.iter().zip(&want) {
        assert!(
            (g - w).abs() <= 4.0 * f64::EPSILON,
            "{what}: {got:?} != {want:?}"
        );
    }
}

/// A guide's angle origin as the solver takes it: the scene's `ref` off the
/// axis, else `pose::perp` (the solver's default, `arc_of`).
fn origin(k: [f64; 3], reference: Option<&[f64; 3]>) -> [f64; 3] {
    reference.map_or_else(|| involve_geom::pose::perp(k), |r| off(*r, k))
}

/// A span's end as the solver takes it: at most a turn past its start.
fn span_end(a0: f64, a1: f64) -> f64 {
    a0 + (a1 - a0).min(std::f64::consts::TAU)
}

/// The protocol's fields of a contact in `/api/nodes`, in order.
const CONTACT_KEYS: [&str; 9] = [
    "name",
    "body_a",
    "body_a_index",
    "guide_a",
    "body_b",
    "body_b_index",
    "guide_b",
    "mu",
    "mu_given",
];

/// A guide's answer checked against the reader's own guide, field by field:
/// its kind, its shape's word and parameters, its point as written, its
/// directions as the solver takes them (a normal or axis made unit, a
/// face's `u` and a guide's `ref` their part off it made unit, `ref` the
/// solver's default where the scene gives none; rung Y.7, attempt 2), its
/// span's end at most a turn past its start.
fn check_guide(g: &Json, want: &involve_scene::guides::Guide) {
    assert_eq!(g.get("name").and_then(Json::as_str), want.name.as_deref());
    assert_eq!(text(g, "kind"), want.kind());
    assert_eq!(v3(g.get("point")), want.point, "in the body's frame");
    let k = keys(g);
    assert_eq!(k[..4], ["name", "kind", "shape", "point"]);
    match &want.shape {
        Shape::Rectangle {
            normal,
            u,
            u0,
            u1,
            v0,
            v1,
        } => {
            assert_eq!(text(g, "shape"), "rectangle");
            assert_eq!(k[4..], ["normal", "u", "u0", "u1", "v0", "v1"]);
            let n = unit(*normal);
            assert_eq!(v3(g.get("normal")), n);
            let gu = v3(g.get("u"));
            near3(gu, off(*u, n), "u");
            // the page's rectangle, point + x u + y (normal x u): u unit and
            // in the face's plane, so every corner is on the face
            assert!((dot3(gu, gu) - 1.0).abs() <= 4.0 * f64::EPSILON, "{gu:?}");
            assert!(dot3(gu, n).abs() <= 4.0 * f64::EPSILON, "{gu:?} off {n:?}");
            for (key, v) in [("u0", u0), ("u1", u1), ("v0", v0), ("v1", v1)] {
                assert_eq!(num(g, key), *v, "{key}");
            }
        }
        Shape::Cylinder {
            inside,
            axis,
            reference,
            radius,
            z0,
            z1,
            a,
        } => {
            assert_eq!(text(g, "shape"), "cylinder");
            assert_eq!(text(g, "kind"), if *inside { "bore" } else { "cylinder" });
            assert_eq!(k[4..], ["axis", "ref", "radius", "z0", "z1", "a0", "a1"]);
            let k = unit(*axis);
            assert_eq!(v3(g.get("axis")), k);
            let e1 = v3(g.get("ref"));
            near3(e1, origin(k, reference.as_ref()), "ref");
            assert!(dot3(e1, k).abs() <= 4.0 * f64::EPSILON, "{e1:?} off {k:?}");
            for (key, v) in [
                ("radius", *radius),
                ("z0", *z0),
                ("z1", *z1),
                ("a0", a.a0),
                ("a1", span_end(a.a0, a.a1)),
            ] {
                assert_eq!(num(g, key), v, "{key}");
            }
        }
        other => panic!("not a shape of this file's cases: {other:?}"),
    }
}

/// `/api/nodes`' contacts checked against the scene's own fields, every
/// number derived from the scene.
fn check_against_scene(scene: &str, body: &str) {
    let sc = Scene::parse(scene, None).unwrap();
    let got = list(body, "contacts");
    assert_eq!(got.len(), sc.scenario.contacts.len());
    for (g, c) in got.iter().zip(&sc.scenario.contacts) {
        assert_eq!(keys(g), CONTACT_KEYS);
        assert_eq!(text(g, "name"), c.name);
        let (_, ga, gb) = sc.contact_pair(c).unwrap();
        for (side, b, guide) in [("a", &c.body_a, ga), ("b", &c.body_b, gb)] {
            assert_eq!(text(g, &format!("body_{side}")), b);
            let at = sc.bodies.iter().position(|x| x.name == *b).unwrap();
            assert_eq!(int(g, &format!("body_{side}_index")), at);
            check_guide(g.get(&format!("guide_{side}")).unwrap(), guide);
        }
        assert_eq!(num(g, "mu"), sc.contact_mu(c));
        assert_eq!(g.get("mu_given"), Some(&Json::Bool(c.mu.is_some())));
    }
}

/// `/api/nodes?contacts=1` on each case, the scene alone and its run: the
/// same answer, the scene's fields, the contacts the last field.
#[test]
fn a_contact_scene_alone_and_its_run_answer_the_same_contacts() {
    for case in CASES {
        let mut answers = Vec::new();
        for kind in ["scene", "trajectory"] {
            let dir = if kind == "scene" {
                root(&format!("contacts-{case}-nodes-alone"), &case_text(case))
            } else {
                case_root(case, &format!("contacts-{case}-nodes-run"), None)
            };
            let app = App::new(std::slice::from_ref(&dir), None);
            let id = id_of(&app, kind);
            let body = ok(
                &app,
                "/api/nodes",
                &format!("run={id}&springs=1&joint_springs=1&contacts=1"),
            );
            check_against_scene(&case_text(case), &body);
            let order = keys(&loads(&body).unwrap());
            assert_eq!(order.last().map(String::as_str), Some("contacts"));
            answers.push(body);
        }
        assert_eq!(
            answers[0], answers[1],
            "{case}: the scene alone and its run"
        );
        println!(
            "{case}: {}",
            &answers[0][answers[0].find(",\"contacts\"").unwrap() + 1..]
        );
    }
}

/// A body turned and moved at the scene's pose: its guide answers as the
/// scene writes it, in the body's own frame (the pose does not enter); a
/// contact without its own `mu` answers the friction table's for the two
/// bodies' materials and `mu_given` false.
#[test]
fn a_guide_is_in_its_bodys_frame_and_mu_falls_back_to_the_table() {
    let h = std::f64::consts::FRAC_1_SQRT_2;
    // the scene's document edited (rung AN.6: version 19, `contacts` a
    // top-level section, each body written with its `material` and
    // `quaternion`)
    let scene = common::edited(&case_text("contact_latch"), |doc| {
        assert_eq!(
            common::at(doc, "bodies.Bar.position"),
            &common::json("[0.008, 0, 0.002]")
        );
        common::put(doc, "bodies.Bar", "material", common::json("\"steel\""));
        common::put(
            doc,
            "bodies.Bar",
            "quaternion",
            common::json(&format!("[{h}, 0, 0, {h}]")),
        );
        common::put(doc, "bodies.Hook", "material", common::json("\"brass\""));
        assert_eq!(common::take(doc, "contacts.0", "mu"), common::json("0.2"));
        common::put(
            doc,
            "",
            "friction",
            common::json("[[\"brass\", \"steel\", 0.35]]"),
        );
    });
    let sc = Scene::parse(&scene, None).unwrap();
    assert!(sc.scenario.contacts[0].mu.is_none());
    assert_eq!(sc.contact_mu(&sc.scenario.contacts[0]), 0.35);
    let dir = root("contacts-turned", &scene);
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "scene");
    let body = ok(&app, "/api/nodes", &format!("run={id}&contacts=1"));
    check_against_scene(&scene, &body);
    let c = &list(&body, "contacts")[0];
    assert_eq!(num(c, "mu"), 0.35);
    assert_eq!(c.get("mu_given"), Some(&Json::Bool(false)));
    let nose = c.get("guide_a").unwrap();
    assert_eq!(v3(nose.get("point")), [0.002, 0.0, 0.0]);
    assert_eq!(v3(nose.get("normal")), [1.0, 0.0, 0.0]);
    println!("turned: guide_a {nose:?}, mu 0.35 from the table");
}

/// A face's `u` and a cylinder's `ref` tilted off their face and axis (the
/// reader takes any with a part off them; rung Y.7, attempt 2, the
/// verifier's probe): each answers the part the solver uses, made unit,
/// not the scene's vector made unit, so the page's rectangle puts the
/// tooth's corners on its face; and a span past a turn answers its end a
/// turn past its start, as the solver clamps it.
#[test]
fn a_tilted_u_or_ref_answers_the_direction_the_solver_takes() {
    // the scenes' documents edited (rung AN.6: version 19, written one item
    // a line)
    let latch = common::edited(&case_text("contact_latch"), |doc| {
        let tooth = "bodies.Hook.guides.tooth";
        assert_eq!(
            common::at(doc, tooth).get("u"),
            Some(&common::json("[0, 0, 1]"))
        );
        common::put(doc, tooth, "u", common::json("[1, 0, 1]"));
    });
    let lever = common::edited(&case_text("contact_lever_drag"), |doc| {
        // the lever's tip, a cylinder of axis [0, 1, 0] and radius 0.004
        let tip = common::at(doc, "bodies.Lever.guides.tip");
        assert_eq!(tip.get("axis"), Some(&common::json("[0, 1, 0]")));
        assert_eq!(tip.get("radius"), Some(&common::json("0.004")));
        for (k, v) in [("ref", "[1, 1, 0]"), ("a0", "0"), ("a1", "7")] {
            assert!(tip.get(k).is_none(), "{k}");
            tip.set(k, common::json(v));
        }
    });
    for (name, scene, side, key) in [
        ("contacts-tilted-u", &latch, "guide_b", "u"),
        ("contacts-tilted-ref", &lever, "guide_a", "ref"),
    ] {
        let dir = root(name, scene);
        let app = App::new(std::slice::from_ref(&dir), None);
        let id = id_of(&app, "scene");
        let body = ok(&app, "/api/nodes", &format!("run={id}&contacts=1"));
        check_against_scene(scene, &body);
        let g = list(&body, "contacts")[0].get(side).cloned().unwrap();
        let got = v3(g.get(key));
        // the solver's direction: the scene's [1, 0, 1] off the tooth's
        // normal [-1, 0, 0] is [0, 0, 1]; the tip's [1, 1, 0] off its axis
        // [0, 1, 0] is [1, 0, 0] (the scene's own, made unit, has a 1/sqrt 2
        // part along them)
        let want = if key == "u" {
            [0.0, 0.0, 1.0]
        } else {
            [1.0, 0.0, 0.0]
        };
        assert_eq!(got, want, "{name}: {key}");
        if key == "ref" {
            assert_eq!(
                num(&g, "a1"),
                std::f64::consts::TAU,
                "the span clamped to a turn"
            );
        }
        println!("{name}: {side}.{key} {got:?}");
    }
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

/// A series' values, a frame each: a scalar's `[v]`, a vector's `[x, y, z]`.
fn series(j: Option<&Json>) -> Vec<Vec<f64>> {
    let Some(Json::Array(v)) = j else {
        panic!("{j:?}")
    };
    v.iter()
        .map(|x| match x {
            Json::Array(c) => c.iter().map(|c| c.as_f64().unwrap()).collect(),
            other => vec![other.as_f64().unwrap()],
        })
        .collect()
}

/// The series' fields in the answer's order, each with the tendon.npz
/// array it is and its width (values an item a frame).
const FIELDS: [(&str, &str, usize); 4] = [
    ("normal", "contact_normal", 1),
    ("friction", "contact_friction", 3),
    ("gap", "contact_gap", 1),
    ("point", "contact_point", 3),
];

/// Every value of an answer's `contacts` compared with the file's arrays
/// bit for bit, frames `first ..` of the file; the count compared.
fn compare(entries: &[Json], tendon: &Path, first: usize, label: &str) -> usize {
    let meta = npz_meta(tendon);
    let Some(Json::Array(names)) = meta.get("contacts") else {
        panic!("{label}: meta.contacts")
    };
    assert_eq!(entries.len(), names.len());
    let mut compared = 0;
    for (j, (e, n)) in entries.iter().zip(names).enumerate() {
        assert_eq!(
            keys(e),
            ["name", "normal", "friction", "gap", "point"],
            "{label}"
        );
        assert_eq!(e.get("name"), Some(n), "meta.contacts' name");
        for (field, array, width) in FIELDS {
            let (file, shape) = npz_f64(tendon, array);
            let mut want = vec![shape[0], names.len()];
            if width > 1 {
                want.push(width);
            }
            assert_eq!(shape, want, "{array}");
            for (f, x) in series(e.get(field)).iter().enumerate() {
                assert_eq!(x.len(), width, "{label} {field} frame {f}");
                for (c, v) in x.iter().enumerate() {
                    let at = ((first + f) * names.len() + j) * width + c;
                    assert_eq!(
                        v.to_bits(),
                        file[at].to_bits(),
                        "{label} contacts[{j}].{field} frame {} component {c}",
                        first + f
                    );
                    compared += 1;
                }
            }
        }
    }
    compared
}

/// `/api/turns?contacts=1` on each case's run: each contact by its meta
/// name, each field the file's own array number for number (bit for bit),
/// the contacts the last field, after every other series asked; a window
/// of the run its frames; the cap counting their eight values a contact a
/// frame; the scene alone has no frames (404).
#[test]
fn the_contacts_series_are_the_files_arrays_number_for_number() {
    for case in CASES {
        let dir = case_root(case, &format!("contacts-{case}-series"), None);
        let app = App::new(std::slice::from_ref(&dir), None);
        let id = id_of(&app, "trajectory");
        let tendon = dir.join("tendon.npz");
        let body = loads(&ok(
            &app,
            "/api/turns",
            &format!("run={id}&joints=1&springs=1&joint_springs=1&contacts=1"),
        ))
        .unwrap();
        let order = keys(&body);
        assert_eq!(order.last().map(String::as_str), Some("contacts"));
        let frames = int(&body, "count");
        assert_eq!(npz_f64(&tendon, "t").1, [frames], "the whole run");
        let Some(Json::Array(entries)) = body.get("contacts") else {
            panic!("{case}")
        };
        let compared = compare(entries, &tendon, 0, case);
        assert_eq!(compared, frames * entries.len() * 8);
        let normal = series(entries[0].get("normal"));
        let closed = normal.iter().filter(|n| n[0] > 0.0).count();
        assert!(closed > 0, "{case}: the contact closes in the run");
        println!(
            "{case}: {frames} frames x {} contacts x 8 values, {compared} bit for bit; \
             closed in {closed} frames, normal at the end {} N",
            entries.len(),
            normal[frames - 1][0]
        );
        // a window of the run: the file's frames from `first`
        let first = 3;
        let win = loads(&ok(
            &app,
            "/api/turns",
            &format!("run={id}&start={first}&count=5&contacts=1"),
        ))
        .unwrap();
        let Some(Json::Array(w)) = win.get("contacts") else {
            panic!()
        };
        assert_eq!(series(w[0].get("point")).len(), 5);
        assert_eq!(compare(w, &tendon, first, case), 5 * 8);
        // the cap counts the values a frame: a count past it is clamped
        let all = loads(&ok(
            &app,
            "/api/turns",
            &format!("run={id}&count=1000000000&contacts=1"),
        ))
        .unwrap();
        let per = Contacts::read(
            Src::File(&tendon),
            &tendon,
            &Scene::load(dir.join("scene.json")).unwrap(),
            frames,
        )
        .unwrap()
        .per_frame();
        assert_eq!(per, 8 * entries.len());
        let clamped = int(&all, "count");
        assert!(clamped == frames && clamped * per <= TURNS_VALUES_MAX);
    }
    let alone = root("contacts-series-alone", &case_text("contact_latch"));
    let app = App::new(std::slice::from_ref(&alone), None);
    let sid = id_of(&app, "scene");
    let (s, b) = answer(&app, "/api/turns", &format!("run={sid}&contacts=1"));
    assert_eq!(s, 404, "{b}");
}

/// The field added at the end, and nothing else moved: for each base query
/// of both endpoints, `=0` and no parameter answer the same bytes, `=7` the
/// same as `=1`, and that answer is the plain one with its last field added.
#[test]
fn without_it_the_answer_is_what_it_was_and_with_it_the_field_is_added() {
    let dir = case_root("contact_latch", "contacts-bytes", None);
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "trajectory");
    let cases = [
        ("/api/turns", ""),
        ("/api/turns", "&joints=1&rates=1"),
        (
            "/api/turns",
            "&springs=1&twists=1&runners=1&couplings=1&pins=1&screws=1&joint_springs=1",
        ),
        ("/api/nodes", ""),
        ("/api/nodes", "&bends=1"),
        (
            "/api/nodes",
            "&springs=1&looks=1&twists=1&couplings=1&pins=1&screws=1&joint_springs=1",
        ),
    ];
    for (path, base) in cases {
        let q = format!("run={id}{base}");
        let plain = ok(&app, path, &q);
        assert_eq!(
            plain,
            ok(&app, path, &format!("{q}&contacts=0")),
            "{path}?{q}"
        );
        assert!(!plain.contains("\"contacts\""), "{plain}");
        let with = ok(&app, path, &format!("{q}&contacts=1"));
        assert_eq!(
            with,
            ok(&app, path, &format!("{q}&contacts=7")),
            "{path}?{q}"
        );
        let open = plain.trim_end().strip_suffix('}').unwrap();
        assert!(with.starts_with(open), "{plain}\n{with}");
        let o = keys(&loads(&with).unwrap());
        assert_eq!(o.last().map(String::as_str), Some("contacts"), "last");
        assert_eq!(o.len(), keys(&loads(&plain).unwrap()).len() + 1);
    }
}

#[test]
fn contacts_is_refused_by_name_as_springs_is() {
    let dir = case_root("contact_latch", "contacts-refused", None);
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "trajectory");
    for path in ["/api/nodes", "/api/turns"] {
        for bad in ["-1", "x", "", "1.5"] {
            let (status, body) = answer(&app, path, &format!("run={id}&contacts={bad}"));
            assert_eq!(status, 422, "{path} contacts={bad}: {body}");
            assert!(
                body.contains("\"contacts\""),
                "{path} contacts={bad}: {body}"
            );
            let (s2, b2) = answer(&app, path, &format!("run={id}&springs={bad}"));
            assert_eq!(s2, 422);
            assert_eq!(body, b2.replace("springs", "contacts"), "{path} {bad}");
        }
    }
}

/// A scene and a run with none (the smoke subset's spring run): asked, both
/// answer `contacts: []` as the last field, the answer without it with that
/// field added; unasked, what they did.
#[test]
fn a_scene_and_a_run_without_a_contact_answer_an_empty_list() {
    let src = involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1/spring");
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "contacts-none");
    for e in std::fs::read_dir(&src).unwrap().flatten() {
        std::fs::copy(e.path(), dir.join(e.file_name())).unwrap();
    }
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "trajectory");
    for path in ["/api/turns", "/api/nodes"] {
        let plain = ok(&app, path, &format!("run={id}&springs=1"));
        let with = ok(&app, path, &format!("run={id}&springs=1&contacts=1"));
        let open = plain.trim_end().strip_suffix('}').unwrap();
        assert_eq!(with, format!("{open},\"contacts\":[]}}"), "{path}");
    }
}

/// The series' bound at its edge: the latch's run reads within the bytes
/// its four arrays take (eight values a contact a frame) and is refused one
/// byte under them, naming the file, the frames, the contacts and the
/// bytes; a frame count not the file's is refused by its header.
#[test]
fn the_series_hold_to_their_bound_at_its_edge() {
    let dir = case_run("contact_latch");
    let sc = Scene::load(dir.join("scene.json")).unwrap();
    let path = dir.join("tendon.npz");
    let frames = npz_f64(&path, "t").1[0];
    let bytes = (frames * 8 * 8) as u64;
    let c = Contacts::read_within(Src::File(&path), &path, &sc, frames, bytes).unwrap();
    assert_eq!(
        (c.names.clone(), c.per_frame()),
        (vec!["nose_on_tooth".to_string()], 8)
    );
    let e = Contacts::read_within(Src::File(&path), &path, &sc, frames, bytes - 1).unwrap_err();
    for word in [
        path.display().to_string(),
        format!("{frames} frames of 1 contacts' normal force, gap, friction and point"),
        format!("{bytes} bytes"),
        format!("viewer's {}", bytes - 1),
    ] {
        assert!(e.0.contains(&word), "{word} in {}", e.0);
    }
    println!("contacts: refused at {}: {}", bytes - 1, e.0);
    assert_eq!(
        Contacts::read(Src::File(&path), &path, &sc, frames).unwrap(),
        c
    );
    let e = Contacts::read(Src::File(&path), &path, &sc, frames + 1).unwrap_err();
    assert!(e.0.contains("float64"), "{}", e.0);
}

/// A scene whose contacts are not the file's, refused naming the file: the
/// contact renamed in the scene beside its run, and taken out; the turns
/// alone still answer.
#[test]
fn a_mismatch_with_the_file_is_refused_naming_it() {
    let latch = case_text("contact_latch");
    assert_eq!(latch.matches("\"nose_on_tooth\"").count(), 1);
    let renamed = latch.replace("\"nose_on_tooth\"", "\"other\"");
    // the section taken out of the document (rung AN.6: `contacts` is a
    // top-level section of version 19)
    let none = common::edited(&latch, |doc| {
        common::take(doc, "", "contacts");
    });
    for (name, scene, word) in [
        (
            "renamed",
            renamed,
            "meta.contacts is not the scene's contacts (1 contacts against the scene's 1)",
        ),
        (
            "none",
            none,
            "meta.contacts is not the scene's contacts (1 contacts against the scene's 0)",
        ),
    ] {
        let sc = Scene::parse(&scene, None).unwrap();
        assert_eq!(sc.scenario.contacts.len(), usize::from(name == "renamed"));
        let dir = case_root(
            "contact_latch",
            &format!("contacts-mismatch-{name}"),
            Some(&scene),
        );
        let app = App::new(std::slice::from_ref(&dir), None);
        let id = id_of(&app, "trajectory");
        ok(&app, "/api/turns", &format!("run={id}"));
        let (s, b) = answer(&app, "/api/turns", &format!("run={id}&contacts=1"));
        assert_eq!(s, 422, "{b}");
        assert!(
            b.contains("tendon.npz") && b.contains(word),
            "{word} in {b}"
        );
        println!("{name}: {b}");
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

/// The nodes' cap at its edge, on the lay's function: the latch's contacts
/// answer within a cap of their own values and are refused one value under
/// it, naming their count, their values and the cap; a scene with none
/// answers `contacts: []` at a cap of 0.  The endpoint's own cap is
/// `TURNS_VALUES_MAX`, 2^20, and the endpoint's refusal names `contacts`.
#[test]
fn the_nodes_answer_holds_to_its_cap_at_its_edge() {
    assert_eq!(TURNS_VALUES_MAX, 1 << 20);
    let sc = Scene::parse(&case_text("contact_latch"), None).unwrap();
    let all = involve_viewer::lay::contacts_json(&sc, usize::MAX).unwrap();
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].0, "contacts");
    let held = leaves(&all[0].1);
    assert_eq!(involve_viewer::lay::contacts_json(&sc, held), Ok(all));
    let e = involve_viewer::lay::contacts_json(&sc, held - 1).unwrap_err();
    assert_eq!((e.items, e.values, e.cap), (1, held, held - 1));
    println!("contacts: {held} values, refused at a cap of {}", held - 1);
    let plain = Scene::load(
        involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1/spring/scene.json"),
    )
    .unwrap();
    assert_eq!(
        involve_viewer::lay::contacts_json(&plain, 0),
        Ok(vec![("contacts".to_string(), Json::Array(Vec::new()))])
    );
    // the endpoint past its cap: a scene of more contacts than 2^20 values
    // can answer, each the latch's, refused naming `contacts`
    let many = TURNS_VALUES_MAX / held + 1;
    let one = "{\"name\": \"c\", \"body_a\": \"Bar\", \"guide_a\": \"nose\", \"body_b\": \"Hook\", \
               \"guide_b\": \"tooth\", \"mu\": 0.2}";
    let list: Vec<String> = (0..many)
        .map(|i| one.replace("\"c\"", &format!("\"c{i}\"")))
        .collect();
    // the latch's one contact replaced in its document (rung AN.6: version
    // 19's top-level `contacts`)
    let scene = common::edited(&case_text("contact_latch"), |doc| {
        let Json::Array(had) = common::at(doc, "contacts") else {
            panic!("contacts")
        };
        assert_eq!(had.len(), 1);
        *had = list.iter().map(|c| common::json(c)).collect();
    });
    let dir = root("contacts-many", &scene);
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "scene");
    let (s, b) = answer(&app, "/api/nodes", &format!("run={id}&contacts=1"));
    assert_eq!(s, 422, "{}", &b[..b.len().min(400)]);
    assert!(
        b.contains(&format!("contacts: its {many} contacts take"))
            && b.contains(&format!("the viewer's {TURNS_VALUES_MAX}")),
        "{b}"
    );
    println!("{many} contacts: {b}");
    // asked without it, the scene answers
    ok(&app, "/api/nodes", &format!("run={id}"));
}

/// The ladder's run packed (`contact_pin_slot.isim`, rung Y.6's file: a
/// cylinder in a bore; since rung AN.2 run here from its case into a temp
/// folder, `common::case_isim`), served from its container: its guides
/// a cylinder and a bore, its series its member tendon.npz's arrays bit for
/// bit.
#[test]
fn the_packed_pin_in_its_slot_answers_from_its_container() {
    let file = "contact_pin_slot.isim";
    let tmp = common::Temp::new("contacts-pin-slot");
    let dir = tmp.path().to_path_buf();
    common::case_isim("contact_pin_slot", &dir);
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = format!("0%2F{file}");
    let c = involve_container::Container::open(dir.join(file)).unwrap();
    let tendon = dir.join("member-tendon.npz");
    std::fs::write(&tendon, c.read("tendon.npz").unwrap()).unwrap();
    let body = loads(&ok(&app, "/api/turns", &format!("run={id}&contacts=1"))).unwrap();
    let Some(Json::Array(entries)) = body.get("contacts") else {
        panic!("{body:?}")
    };
    let frames = int(&body, "count");
    assert_eq!(npz_f64(&tendon, "t").1, [frames], "the whole run");
    let compared = compare(entries, &tendon, 0, file);
    assert_eq!(compared, frames * 8);
    let nodes = ok(&app, "/api/nodes", &format!("run={id}&contacts=1"));
    let scene = String::from_utf8(c.read("scene.json").unwrap()).unwrap();
    check_against_scene(&scene, &nodes);
    let pair = &list(&nodes, "contacts")[0];
    assert_eq!(
        (
            text(pair.get("guide_a").unwrap(), "kind"),
            text(pair.get("guide_b").unwrap(), "kind")
        ),
        ("cylinder", "bore")
    );
    println!("{file}: {frames} frames x 8 values, {compared} bit for bit");
}
