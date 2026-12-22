//! The loads in the viewer (rung AN.11, 2.0.0's item 4, its transport): one
//! new parameter, `loads=1`, on `/api/nodes`, as `stops` (rung AH.1) was
//! added.
//!
//! The scenes are the fuzz root that gives every display field
//! (`fuzz/scenes/every_display/scene.json`, which since AN.11 gives a load's
//! `draw` and `color`) and the loads fixture (`ui/e2e/fixtures/loads.json`,
//! the one the app's e2e spec draws: two loads, one coloured, and a modelled
//! drum whose node says `draw: true`).
//!
//! - without it, or with `loads=0`, every answer is what it was, byte for
//!   byte;
//! - with it, the answer gains a last list `loads`: each load's name by its
//!   place, its body by name and index, its point (the scene's, or the
//!   body's centre of mass, `at_com` saying which) and its force table as
//!   given; with `display` its `color`, with `draw` its `draw` last;
//! - it is read as `stops` is: `-1`, `x`, empty or a fraction is 422 naming
//!   it, the words `stops`' with the name swapped;
//! - it is bounded as every list of the endpoint is;
//! - the app's fixture (`ui/src/fixtures/loads.json`) is the answer for the
//!   loads fixture.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::path::{Path, PathBuf};

use involve_scene::Scene;
use involve_scene::json::{DumpOptions, Json, dumps, loads};
use involve_viewer::app::App;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(rel: &str) -> String {
    let p = repo().join(rel);
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// The fuzz root's every-display scene's text.
fn every_display() -> String {
    read("fuzz/scenes/every_display/scene.json")
}

/// The loads fixture's folder (its scene and its drum's mesh).
const FIXTURES: &str = "ui/e2e/fixtures";

/// The loads fixture (rung AN.11): a weight hung from a modelled drum, a
/// load on each, the drum's node `draw: true`.
fn loads_scene() -> String {
    read(&format!("{FIXTURES}/loads.json"))
}

/// A root holding the scene alone (with the loads fixture's drum mesh
/// beside it), and the app over it with the scene's id.
fn served(name: &str, text: &str) -> (App, String) {
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), name);
    std::fs::write(dir.join("scene.json"), text).unwrap();
    std::fs::copy(repo().join(FIXTURES).join("drum.stl"), dir.join("drum.stl")).unwrap();
    let app = App::new(std::slice::from_ref(&dir), None);
    (app, "0%2Fscene.json".to_string())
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

/// Every kind `/api/nodes` answers but the twisted segments, asked at once
/// with the display fields and the draws: with `run` and `loads`,
/// `QUERY_PARAMS_MAX` parameters, the request's bound (`config.rs`), which
/// this test does not move.
const EVERY_KIND: &str = "&bends=1&springs=1&looks=1&couplings=1&pins=1&screws=1&joint_springs=1\
                          &contacts=1&laws=1&forces=1&stops=1&display=1&draw=1&sizes=1";

/// The answer with its last list `loads` taken off (so a field anywhere
/// else would stay and differ).
fn without_loads(answer: &Json) -> Json {
    let Json::Object(kv) = answer else {
        panic!("an object")
    };
    assert_eq!(
        kv.last().map(|(k, _)| k.as_str()),
        Some("loads"),
        "loads last"
    );
    Json::Object(kv[..kv.len() - 1].to_vec())
}

#[test]
fn without_it_every_answer_is_what_it_was() {
    // the most parameters this test asks: its kinds, `run` and `loads`
    assert_eq!(
        EVERY_KIND.matches('&').count() + 2,
        involve_viewer::config::QUERY_PARAMS_MAX
    );
    for (name, text) in [("every_display", every_display()), ("loads", loads_scene())] {
        let (app, id) = served(&format!("loads-without-{name}"), &text);
        let plain = ok(&app, "/api/nodes", &format!("run={id}{EVERY_KIND}"));
        let zero = ok(&app, "/api/nodes", &format!("run={id}{EVERY_KIND}&loads=0"));
        assert_eq!(plain, zero, "{name}");
        let with = loads(&ok(
            &app,
            "/api/nodes",
            &format!("run={id}{EVERY_KIND}&loads=1"),
        ))
        .unwrap();
        assert_eq!(without_loads(&with), loads(&plain).unwrap(), "{name}");
        // no kind asked: the answer is the cords' and the loads' alone
        let bare = loads(&ok(&app, "/api/nodes", &format!("run={id}"))).unwrap();
        let alone = loads(&ok(&app, "/api/nodes", &format!("run={id}&loads=1"))).unwrap();
        assert_eq!(without_loads(&alone), bare, "{name}");
        println!(
            "{name}: {} bytes with loads, the same less them",
            dumps(&with, &DumpOptions::compact()).len()
        );
    }
}

/// Each load's fields, in their order, from the scene; with `display` its
/// colour, with `draw` its switch last.
#[test]
fn with_it_each_load_is_the_scenes() {
    for (name, text) in [("loads", loads_scene()), ("every_display", every_display())] {
        let (app, id) = served(&format!("loads-with-{name}"), &text);
        let sc = Scene::parse(&text, None).unwrap();
        let j = loads(&ok(
            &app,
            "/api/nodes",
            &format!("run={id}&loads=1&display=1&draw=1"),
        ))
        .unwrap();
        let Some(Json::Array(list)) = j.get("loads") else {
            panic!("{name}: a loads list")
        };
        assert_eq!(list.len(), sc.scenario.loads.len(), "{name}");
        for (k, (got, l)) in list.iter().zip(&sc.scenario.loads).enumerate() {
            let Json::Object(o) = got else {
                panic!("an entry")
            };
            let keys: Vec<&str> = o.iter().map(|(k, _)| k.as_str()).collect();
            assert_eq!(
                keys,
                [
                    "name",
                    "body",
                    "body_index",
                    "point",
                    "at_com",
                    "force",
                    "color",
                    "draw"
                ],
                "{name}"
            );
            let f = |v: &[f64]| Json::Array(v.iter().map(|&x| Json::Float(x)).collect());
            let bi = sc.bodies.iter().position(|b| b.name == l.body).unwrap();
            assert_eq!(got.get("name"), Some(&Json::Str(format!("load {}", k + 1))));
            assert_eq!(got.get("body"), Some(&Json::Str(l.body.clone())));
            assert_eq!(
                got.get("body_index"),
                Some(&Json::Int(i64::try_from(bi).unwrap()))
            );
            assert_eq!(got.get("point"), Some(&f(&l.point.unwrap())));
            assert_eq!(got.get("at_com"), Some(&Json::Bool(false)));
            assert_eq!(
                got.get("force"),
                Some(&Json::Array(l.force.iter().map(|r| f(r)).collect()))
            );
            assert_eq!(
                got.get("color"),
                Some(
                    &l.looks
                        .color
                        .as_ref()
                        .map_or(Json::Null, |c| Json::Str(c.clone()))
                )
            );
            assert_eq!(
                got.get("draw"),
                Some(&l.looks.draw.map_or(Json::Null, Json::Bool))
            );
            println!("{name}: {}", dumps(got, &DumpOptions::compact()));
        }
    }
}

/// A load whose scene leaves `point` out is answered at its body's centre
/// of mass, as the solver applies it (the scene's `com`, else the body
/// frame's origin), with `at_com` true.
#[test]
fn a_load_left_without_a_point_is_at_its_bodys_centre_of_mass() {
    let mut d = loads(&loads_scene()).unwrap();
    let Json::Object(top) = &mut d else {
        panic!("an object")
    };
    for (k, v) in top.iter_mut() {
        if let (true, Json::Array(list)) = (k == "loads", &mut *v) {
            for l in list {
                if let Json::Object(o) = l {
                    o.retain(|(k, _)| k != "point");
                }
            }
        }
        if let (true, Json::Array(bodies)) = (k == "bodies", &mut *v)
            && let Json::Object(o) = &mut bodies[1]
        {
            o.push(("com".into(), loads("[0.0, 0.0, 0.005]").unwrap()));
        }
    }
    let text = dumps(&d, &DumpOptions::scene());
    let (app, id) = served("loads-at-com", &text);
    let j = loads(&ok(&app, "/api/nodes", &format!("run={id}&loads=1"))).unwrap();
    let Some(Json::Array(list)) = j.get("loads") else {
        panic!("a loads list")
    };
    // load 1 on the Weight, given a com; load 2 on the Drum, given none
    let points: Vec<String> = list
        .iter()
        .map(|l| {
            assert_eq!(l.get("at_com"), Some(&Json::Bool(true)));
            dumps(l.get("point").unwrap(), &DumpOptions::compact())
        })
        .collect();
    assert_eq!(points, ["[0.0, 0.0, 0.005]", "[0.0, 0.0, 0.0]"]);
    println!("at the centre of mass: {points:?}");
}

/// Read as `stops` is: `-1`, `x`, empty and a fraction are 422 naming
/// `loads`, the words `stops`' with the name swapped.
#[test]
fn loads_is_refused_by_name_as_stops_is() {
    let (app, id) = served("loads-refused", &loads_scene());
    for bad in ["-1", "x", "", "1.5", "99999999999999999999"] {
        let (status, body) = answer(&app, "/api/nodes", &format!("run={id}&loads={bad}"));
        let (s2, b2) = answer(&app, "/api/nodes", &format!("run={id}&stops={bad}"));
        assert_eq!(status, s2, "loads={bad}: {body}");
        if status == 422 {
            assert!(body.contains("\"loads\""), "{bad}: {body}");
            assert_eq!(body, b2.replace("stops", "loads"), "{bad}");
        }
        println!("loads={bad:?}: {status} {body}");
    }
}

/// The leaves of an answer, as the caps count them.
fn leaves(j: &Json) -> usize {
    match j {
        Json::Array(a) => a.iter().map(leaves).sum(),
        Json::Object(o) => o.iter().map(|(_, v)| leaves(v)).sum(),
        _ => 1,
    }
}

/// The loads' list is bounded: at a cap of its own values it answers, one
/// under it is refused with the count; past the server's cap the endpoint
/// answers 422 naming `loads`.
#[test]
fn the_loads_are_bounded() {
    use involve_viewer::lay;
    let sc = Scene::parse(&loads_scene(), None).unwrap();
    let list = lay::loads_json_with(&sc, usize::MAX, true).unwrap();
    let n = leaves(&list[0].1);
    assert!(lay::loads_json_with(&sc, n, true).is_ok());
    let e = lay::loads_json_with(&sc, n - 1, true).unwrap_err();
    assert_eq!((e.items, e.values, e.cap), (2, n, n - 1));
    // a table long enough to pass the server's own cap
    let mut d = loads(&loads_scene()).unwrap();
    let Json::Object(top) = &mut d else {
        panic!("an object")
    };
    let rows = involve_viewer::app::TURNS_VALUES_MAX / 4 + 1;
    let table: Vec<String> = (0..rows)
        .map(|i| format!("[{i}e-3, 0.0, 0.0, -1.0]"))
        .collect();
    for (k, v) in top.iter_mut() {
        if let (true, Json::Array(list)) = (k == "loads", &mut *v)
            && let Json::Object(o) = &mut list[0]
        {
            for (f, t) in o.iter_mut() {
                if f == "force" {
                    *t = loads(&format!("[{}]", table.join(", "))).unwrap();
                }
            }
        }
    }
    let (app, id) = served("loads-capped", &dumps(&d, &DumpOptions::scene()));
    let (status, body) = answer(&app, "/api/nodes", &format!("run={id}&loads=1"));
    assert_eq!(status, 422, "{body}");
    assert!(body.contains("loads: its 2 loads take"), "{body}");
    assert!(body.contains("(ask without loads)"), "{body}");
    println!("{rows} rows: {status} {body}");
}

/// The protocol's words are the reader's (ground rule 4: the parameter is
/// written into `ui/PROTOCOL.md` in the same commit).
#[test]
fn the_protocol_names_the_parameter() {
    let page = read("ui/PROTOCOL.md");
    for word in [
        "[&sizes=1][&loads=1]`",
        "`loads=1` (since 2.0.0, an addition within protocol 1)",
        "422 naming `loads`",
        "### The loads (`loads=1`, since 2.0.0)",
    ] {
        assert!(page.contains(word), "{word}");
    }
}

/// The app's fixture (`ui/src/fixtures/loads.json`, which
/// `ui/src/loads.test.ts` decodes) is this server's own answer for the loads
/// fixture, its cords' nodes with their display fields and draws and its
/// loads, so the two sides cannot drift.  `INVOLVE_WRITE_DOCS=1` writes it.
#[test]
fn the_apps_fixture_is_the_servers_answer() {
    let (app, id) = served("loads-fixture", &loads_scene());
    let with = loads(&ok(
        &app,
        "/api/nodes",
        &format!("run={id}&display=1&draw=1&loads=1"),
    ))
    .unwrap();
    let mut opts = DumpOptions::compact();
    opts.indent = Some(1);
    opts.item_sep = ",".into();
    let text = format!("{}\n", dumps(&with, &opts));
    let path = repo().join("ui/src/fixtures/loads.json");
    if std::env::var_os("INVOLVE_WRITE_DOCS").is_some() {
        std::fs::write(&path, &text).unwrap();
    }
    assert_eq!(
        std::fs::read_to_string(&path).unwrap_or_default(),
        text,
        "ui/src/fixtures/loads.json is not the server's answer: INVOLVE_WRITE_DOCS=1 cargo test \
         -p involve-viewer --test loads the_apps_fixture_is_the_servers_answer"
    );
}
