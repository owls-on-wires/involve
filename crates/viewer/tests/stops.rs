//! A scene's stops in the viewer (rung AH.1, 1.23.0, goal-v1.23.0's item
//! 1, its server half): `/api/nodes?stops=1`, as `contacts.rs` holds the
//! contacts.  Before it a stop had no drawing (`CONTRIBUTING.md`'s peer
//! table called it a finding for a later batch): its force was served
//! (`/api/turns?joints=1`'s `joints.stops`, rung N.6) but not its faces.
//!
//! The scenes are the ladder's (`tests/cases/`): `drawer_slide` (a
//! drawer's front face on a cabinet's end face, two rectangles), served as
//! its run packed (`drawer_slide.isim`, run from the case into a temp folder
//! since rung AN.2, `common::case_isim`) and as its scene
//! alone, and `spring_stop` with its two rectangles replaced by annuli (one
//! bounded with a hole and a span past a turn, one unbounded), a scene
//! alone.
//!
//! - `/api/nodes?stops=1` adds a last field `stops`: each stop's name as
//!   the run names it (`A.fa|B.fb`, the joints series' name, which carries
//!   its force), its bodies by name and index, and both faces as data in
//!   their bodies' frames (the contact's guide data: an annulus's `point`,
//!   `normal`, `ref`, `radius_in`, `radius_out` and span, a rectangle's
//!   `point`, `normal`, `u` and spans);
//! - without it, or with `=0`, the answer is what it was, byte for byte,
//!   and the answer with it is that answer with the field added; a scene
//!   with none answers `stops: []`;
//! - it is read as `springs` is: `-1`, `x`, empty or a fraction is 422
//!   naming it;
//! - it is bounded: within 1,048,576 values (at its edge, on the lay's
//!   function), a scene past it 422 naming `stops`.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::float_cmp,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

mod common;

use std::path::{Path, PathBuf};

use involve_scene::Scene;
use involve_scene::guides::{HUGE, Shape};
use involve_scene::json::{Json, loads};
use involve_viewer::app::{App, TURNS_VALUES_MAX};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A ladder case's scene text (`tests/cases/<name>/scene.json`).
fn ladder(name: &str) -> String {
    let p = repo().join("tests/cases").join(name).join("scene.json");
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// A root holding the scene (`scene.json`) alone.
fn root(name: &str, text: &str) -> PathBuf {
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), name);
    std::fs::write(dir.join("scene.json"), text).unwrap();
    dir
}

/// A root holding the ladder's `drawer_slide` run, packed (since rung AN.2
/// run here from its case into a temp folder, removed when the `Temp`
/// drops; `common::case_isim`).
fn drawer_run(name: &str) -> common::Temp {
    let tmp = common::Temp::new(name);
    common::case_isim("drawer_slide", tmp.path());
    tmp
}

/// The packed run's id.
const DRAWER_ID: &str = "0%2Fdrawer_slide.isim";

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

/// A stop's fields, in the answer's order.
const STOP_KEYS: [&str; 7] = [
    "name",
    "body_a",
    "body_a_index",
    "face_a",
    "body_b",
    "body_b_index",
    "face_b",
];

/// A face's answer against the reader's guide: the shape's word and its
/// parameters, in the body's frame, as the solver takes them.
fn check_face(f: &Json, want: &involve_scene::guides::Guide) {
    assert_eq!(text(f, "name"), want.name.as_deref().unwrap());
    assert_eq!(text(f, "kind"), "face");
    assert_eq!(v3(f.get("point")), want.point);
    match &want.shape {
        Shape::Rectangle {
            normal,
            u,
            u0,
            u1,
            v0,
            v1,
        } => {
            assert_eq!(
                keys(f),
                [
                    "name", "kind", "shape", "point", "normal", "u", "u0", "u1", "v0", "v1"
                ]
            );
            assert_eq!(text(f, "shape"), "rectangle");
            assert_eq!(v3(f.get("normal")), unit(*normal));
            // the ladder's u lies in the plane already: its unit is the answer's
            assert_eq!(v3(f.get("u")), unit(*u));
            for (k, w) in [("u0", u0), ("u1", u1), ("v0", v0), ("v1", v1)] {
                assert_eq!(num(f, k), *w, "{k}");
            }
        }
        Shape::Annulus {
            normal,
            radius_in,
            radius_out,
            a,
            ..
        } => {
            assert_eq!(
                keys(f),
                [
                    "name",
                    "kind",
                    "shape",
                    "point",
                    "normal",
                    "ref",
                    "radius_in",
                    "radius_out",
                    "a0",
                    "a1"
                ]
            );
            assert_eq!(text(f, "shape"), "annulus");
            assert_eq!(v3(f.get("normal")), unit(*normal));
            assert_eq!(num(f, "radius_in"), *radius_in);
            assert_eq!(num(f, "radius_out"), *radius_out);
            assert_eq!(num(f, "a0"), a.a0);
            assert_eq!(
                num(f, "a1"),
                a.a0 + (a.a1 - a.a0).min(2.0 * std::f64::consts::PI)
            );
        }
        other => panic!("not a face: {other:?}"),
    }
}

/// Every stop of an answer against its scene: its name as the run names
/// it, its bodies by name and index, both faces (the first face guide of
/// the name, the solver's).
fn check_against_scene(scene: &str, body: &str) -> usize {
    let sc = Scene::parse(scene, None).unwrap();
    let stops = list(body, "stops");
    assert_eq!(stops.len(), sc.scenario.stops.len());
    for (j, s) in stops.iter().zip(&sc.scenario.stops) {
        assert_eq!(keys(j), STOP_KEYS);
        assert_eq!(
            text(j, "name"),
            format!("{}.{}|{}.{}", s.body_a, s.face_a, s.body_b, s.face_b)
        );
        for (bk, ik, fk, b, face) in [
            ("body_a", "body_a_index", "face_a", &s.body_a, &s.face_a),
            ("body_b", "body_b_index", "face_b", &s.body_b, &s.face_b),
        ] {
            assert_eq!(text(j, bk), b);
            let i = sc.bodies.iter().position(|x| &x.name == b).unwrap();
            assert_eq!(j.get(ik), Some(&Json::Int(i64::try_from(i).unwrap())));
            let g = sc.bodies[i]
                .guides
                .iter()
                .find(|g| g.name.as_deref() == Some(face.as_str()) && g.is_face())
                .unwrap();
            check_face(j.get(fk).unwrap(), g);
        }
    }
    stops.len()
}

/// The packed drawer run and its scene alone answer the same stops, each
/// the scene's, named as the joints series names it (the series that
/// carries its force).
#[test]
fn a_stop_scene_alone_and_its_run_answer_the_same_stops() {
    let tmp = drawer_run("stops-drawer-run");
    let dir = tmp.path().to_path_buf();
    let app = App::new(std::slice::from_ref(&dir), None);
    let run = ok(&app, "/api/nodes", &format!("run={DRAWER_ID}&stops=1"));
    let c = involve_container::Container::open(dir.join("drawer_slide.isim")).unwrap();
    let scene = String::from_utf8(c.read("scene.json").unwrap()).unwrap();
    assert_eq!(check_against_scene(&scene, &run), 1);
    // the name is the joints series' (which carries `stop_force`)
    let joints = loads(&ok(
        &app,
        "/api/turns",
        &format!("run={DRAWER_ID}&joints=1&count=1"),
    ))
    .unwrap();
    let Some(Json::Array(series)) = joints.get("joints").and_then(|j| j.get("stops")) else {
        panic!("{joints:?}")
    };
    let names: Vec<&str> = series.iter().map(|s| text(s, "name")).collect();
    let stops = list(&run, "stops");
    let ours: Vec<&str> = stops.iter().map(|s| text(s, "name")).collect();
    assert_eq!(names, ours);
    println!("drawer_slide: {ours:?}, the joints series' {names:?}");
    let alone = root("stops-drawer-alone", &scene);
    let app = App::new(std::slice::from_ref(&alone), None);
    let sid = id_of(&app, "scene");
    let scene_answer = ok(&app, "/api/nodes", &format!("run={sid}&stops=1"));
    assert_eq!(list(&scene_answer, "stops"), stops);
}

/// `spring_stop`'s two rectangles made annuli: the floor's unbounded (no
/// `radius_out`: the reader's `HUGE`, 1e30, answered as it is), the
/// weight's bounded with a hole, a `ref` and a span past a turn (answered
/// at a turn, as the solver takes it).
fn annular_scene() -> String {
    use involve_scene::json::{DumpOptions, dumps};
    // the ladder's file is laid over several lines; its faces are matched
    // on the compact form of the reader's tree instead, once each, so a
    // change of the file cannot slip past
    let text = dumps(
        &loads(&ladder("spring_stop")).unwrap(),
        &DumpOptions::fastapi(),
    );
    let floor = "{\"kind\":\"face\",\"name\":\"top\",\"point\":[0,0,0],\"normal\":[0,0,1],\
                 \"u\":[1,0,0],\"u0\":-0.01,\"u1\":0.01,\"v0\":-0.01,\"v1\":0.01}";
    let weight = "{\"kind\":\"face\",\"name\":\"under\",\"point\":[0,0,-0.01],\"normal\":[0,0,-1],\
                  \"u\":[1,0,0],\"u0\":-0.01,\"u1\":0.01,\"v0\":-0.01,\"v1\":0.01}";
    assert_eq!(text.matches(floor).count(), 1, "{text}");
    assert_eq!(text.matches(weight).count(), 1, "{text}");
    text.replace(
        floor,
        "{\"kind\":\"face\",\"name\":\"top\",\"point\":[0,0,0],\"normal\":[0,0,2]}",
    )
    .replace(
        weight,
        "{\"kind\":\"face\",\"name\":\"under\",\"point\":[0,0,-0.01],\"normal\":[0,0,-1],\
         \"ref\":[1,0,0.5],\"radius_in\":0.002,\"radius_out\":0.012,\"a0\":0.5,\"a1\":9}",
    )
}

/// An annulus's fields: the bounded face's radii and span, the unbounded
/// face's `radius_out` the reader's `HUGE`, each normal made unit, the
/// `ref` its part off the normal, all in the body's frame.
#[test]
fn an_annulus_answers_its_radii_and_an_unbounded_one_huge() {
    let scene = annular_scene();
    let dir = root("stops-annulus", &scene);
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "scene");
    let body = ok(&app, "/api/nodes", &format!("run={id}&stops=1"));
    assert_eq!(check_against_scene(&scene, &body), 1);
    let s = &list(&body, "stops")[0];
    let (fa, fb) = (s.get("face_a").unwrap(), s.get("face_b").unwrap());
    assert_eq!(text(fa, "shape"), "annulus");
    assert_eq!(num(fa, "radius_in"), 0.0);
    assert_eq!(num(fa, "radius_out"), HUGE);
    assert_eq!(v3(fa.get("normal")), [0.0, 0.0, 1.0]);
    assert_eq!(
        (num(fb, "radius_in"), num(fb, "radius_out")),
        (0.002, 0.012)
    );
    assert_eq!(v3(fb.get("ref")), [1.0, 0.0, 0.0]);
    assert_eq!(num(fb, "a1"), 0.5 + 2.0 * std::f64::consts::PI);
    println!("annuli: {fa:?} {fb:?}");
}

/// The field added at the end, and nothing else moved: for each base query
/// `=0` and no parameter answer the same bytes, `=7` the same as `=1`, and
/// that answer is the plain one with its last field added.
#[test]
fn without_it_the_answer_is_what_it_was_and_with_it_the_field_is_added() {
    let tmp = drawer_run("stops-bytes");
    let dir = tmp.path().to_path_buf();
    let app = App::new(std::slice::from_ref(&dir), None);
    for base in [
        "",
        "&bends=1",
        "&springs=1&looks=1&twists=1&couplings=1&pins=1&screws=1&joint_springs=1",
        "&contacts=1&laws=1&forces=1&looks=1",
    ] {
        let q = format!("run={DRAWER_ID}{base}");
        let plain = ok(&app, "/api/nodes", &q);
        assert_eq!(
            plain,
            ok(&app, "/api/nodes", &format!("{q}&stops=0")),
            "{q}"
        );
        assert!(!plain.contains("\"stops\""), "{plain}");
        let with = ok(&app, "/api/nodes", &format!("{q}&stops=1"));
        assert_eq!(with, ok(&app, "/api/nodes", &format!("{q}&stops=7")), "{q}");
        let open = plain.trim_end().strip_suffix('}').unwrap();
        assert!(with.starts_with(open), "{plain}\n{with}");
        let o = keys(&loads(&with).unwrap());
        assert_eq!(o.last().map(String::as_str), Some("stops"), "last");
        assert_eq!(o.len(), keys(&loads(&plain).unwrap()).len() + 1);
    }
    // the other endpoints never read it: `/api/turns` has no `stops`
    // parameter (its stops' forces are `joints=1`'s), so it is refused as
    // any unknown parameter is not; the answer is the same bytes
    let t = ok(&app, "/api/turns", &format!("run={DRAWER_ID}&count=2"));
    assert_eq!(
        t,
        ok(
            &app,
            "/api/turns",
            &format!("run={DRAWER_ID}&count=2&stops=1")
        )
    );
}

#[test]
fn stops_is_refused_by_name_as_springs_is() {
    let tmp = drawer_run("stops-refused");
    let dir = tmp.path().to_path_buf();
    let app = App::new(std::slice::from_ref(&dir), None);
    for bad in ["-1", "x", "", "1.5", "99999999999999999999"] {
        let (status, body) = answer(&app, "/api/nodes", &format!("run={DRAWER_ID}&stops={bad}"));
        let (s2, b2) = answer(
            &app,
            "/api/nodes",
            &format!("run={DRAWER_ID}&springs={bad}"),
        );
        assert_eq!(status, s2, "stops={bad}: {body}");
        if status == 422 {
            assert!(body.contains("\"stops\""), "stops={bad}: {body}");
            assert_eq!(body, b2.replace("springs", "stops"), "{bad}");
        }
        println!("stops={bad:?}: {status} {body}");
    }
}

/// A scene and a run with none (the smoke subset's spring run): asked, both
/// answer `stops: []` as the last field, the answer without it with that
/// field added.
#[test]
fn a_scene_and_a_run_without_a_stop_answer_an_empty_list() {
    let src = involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1/spring");
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "stops-none");
    for e in std::fs::read_dir(&src).unwrap().flatten() {
        std::fs::copy(e.path(), dir.join(e.file_name())).unwrap();
    }
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "trajectory");
    let plain = ok(&app, "/api/nodes", &format!("run={id}&springs=1"));
    let with = ok(&app, "/api/nodes", &format!("run={id}&springs=1&stops=1"));
    let open = plain.trim_end().strip_suffix('}').unwrap();
    assert_eq!(with, format!("{open},\"stops\":[]}}"));
}

/// The leaves of an answer, as the cap counts them.
fn leaves(j: &Json) -> usize {
    match j {
        Json::Array(a) => a.iter().map(leaves).sum(),
        Json::Object(o) => o.iter().map(|(_, v)| leaves(v)).sum(),
        _ => 1,
    }
}

/// The cap at its edge, on the lay's function: the drawer's stop answers
/// within a cap of its own values and is refused one value under it,
/// naming its count, its values and the cap; a scene with none answers
/// `stops: []` at a cap of 0.  The endpoint's own cap is
/// `TURNS_VALUES_MAX`, 2^20 (1,048,576), and a scene past it is refused
/// naming `stops`, its count, the values and the cap.
#[test]
fn the_answer_holds_to_its_cap_at_its_edge() {
    assert_eq!(TURNS_VALUES_MAX, 1 << 20);
    assert_eq!(TURNS_VALUES_MAX, 1_048_576);
    let text = ladder("drawer_slide");
    let sc = Scene::parse(&text, None).unwrap();
    let all = involve_viewer::lay::stops_json(&sc, usize::MAX).unwrap();
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].0, "stops");
    let held = leaves(&all[0].1);
    assert_eq!(involve_viewer::lay::stops_json(&sc, held), Ok(all));
    let e = involve_viewer::lay::stops_json(&sc, held - 1).unwrap_err();
    assert_eq!((e.items, e.values, e.cap), (1, held, held - 1));
    println!("stops: {held} values, refused at a cap of {}", held - 1);
    let plain = Scene::load(
        involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1/spring/scene.json"),
    )
    .unwrap();
    assert_eq!(
        involve_viewer::lay::stops_json(&plain, 0),
        Ok(vec![("stops".to_string(), Json::Array(Vec::new()))])
    );
    // the endpoint past its cap: a scene of more stops than 2^20 values can
    // answer, each the drawer's own (the reader takes a stop repeated)
    let many = TURNS_VALUES_MAX / held + 1;
    // (repeated in the document: rung AN.6's version 19, `stops` a
    // top-level section, the scene written one item a line)
    let one = "{\"body_a\": \"Cabinet\", \"face_a\": \"end\", \"body_b\": \"Drawer\", \"face_b\": \"front\"}";
    let scene = common::edited(&text, |doc| {
        let Json::Array(stops) = common::at(doc, "stops") else {
            panic!("stops")
        };
        assert_eq!(stops, &[common::json(one)], "{text}");
        *stops = vec![common::json(one); many];
    });
    let dir = root("stops-many", &scene);
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "scene");
    let (s, b) = answer(&app, "/api/nodes", &format!("run={id}&stops=1"));
    assert_eq!(s, 422, "{}", &b[..b.len().min(400)]);
    for word in [
        format!("stops: its {many} stops take {} values", many * held),
        format!("the viewer's {TURNS_VALUES_MAX}"),
    ] {
        assert!(b.contains(&word), "{word} in {b}");
    }
    println!("{many} stops: {b}");
    // asked without it, the scene answers
    ok(&app, "/api/nodes", &format!("run={id}"));
}

/// The protocol's words are the reader's (ground rule 4: the parameter is
/// written into `ui/PROTOCOL.md` in the same commit): the page names it on
/// the nodes endpoint's line after `forces`, its fields, its empty answer
/// and its bound.
#[test]
fn the_protocol_names_the_parameter() {
    let page = std::fs::read_to_string(repo().join("ui/PROTOCOL.md")).unwrap();
    for word in [
        "[&forces=1][&stops=1]",
        "`stops=1` (rung AH.1, 1.23.0",
        "a scene with none answers `stops: []`",
        "422 naming `stops`",
        "### The stops (`/api/nodes?stops=1`, rung AH.1)",
        "face_a,",
        "radius_in",
        "radius_out",
    ] {
        assert!(page.contains(word), "{word}");
    }
}
