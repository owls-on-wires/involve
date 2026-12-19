//! A tendon event's cord in `/api/events` (rung M.4a, 1.2.0): with
//! `cords=1` each event gains `cord`, the tendon cord its `where` names
//! (events.csv's `cable/body`), or null; without the parameter, or with
//! `cords=0`, the answer is what it was, byte for byte (the 150 frozen
//! responses hold it in the full tier: `v_reference.rs`).  Read on the
//! faults smoke run, whose events name four of its cords.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use involve_scene::Scene;
use involve_scene::json::{Json, loads};
use involve_viewer::app::App;
use involve_viewer::events::csv_rows;

fn faults() -> std::path::PathBuf {
    involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR"))
        .join("T1")
        .join("faults")
}

fn answer(app: &App, query: &str) -> (u16, String) {
    let r = app.handle("GET", "/api/events", query);
    (r.status, String::from_utf8_lossy(&r.body).into_owned())
}

fn faults_id(app: &App) -> String {
    let r = app.handle("GET", "/api/runs", "");
    let runs = loads(&String::from_utf8_lossy(&r.body)).unwrap();
    let Some(Json::Array(list)) = runs.get("runs") else {
        panic!("{runs:?}")
    };
    list.iter()
        .filter(|r| r.get("kind").and_then(Json::as_str) == Some("trajectory"))
        .filter_map(|r| r.get("id").and_then(Json::as_str))
        .find(|id| id.contains("faults"))
        .unwrap()
        .replace('/', "%2F")
}

#[test]
fn a_tendon_events_cord_is_in_the_answer() {
    let app = App::new(
        &[involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1")],
        None,
    );
    let id = faults_id(&app);
    let (s0, plain) = answer(&app, &format!("run={id}"));
    let (s1, zero) = answer(&app, &format!("run={id}&cords=0"));
    let (s2, with) = answer(&app, &format!("run={id}&cords=1"));
    let (s3, many) = answer(&app, &format!("run={id}&cords=7"));
    assert_eq!((s0, s1, s2, s3), (200, 200, 200, 200), "{with}");
    assert_eq!(zero, plain, "cords=0 is the plain answer");
    assert_eq!(many, with, "any whole number above 0 is 1, as bends");
    // the cords named, row by row, against events.csv's own `where` and the scene's cords
    let sc = Scene::load(faults().join("scene.json")).unwrap();
    let cords: Vec<String> = sc
        .tendons
        .as_ref()
        .unwrap()
        .cables
        .iter()
        .map(|c| c.name.clone())
        .collect();
    let text = std::fs::read_to_string(faults().join("events.csv")).unwrap();
    let rows = csv_rows(&text);
    let want: Vec<Option<String>> = rows[1..]
        .iter()
        .filter(|r| !r.is_empty())
        .map(|r| {
            r[2].split('/')
                .find(|p| cords.iter().any(|c| c == p))
                .map(str::to_string)
        })
        .collect();
    let got = loads(&with).unwrap();
    let plain = loads(&plain).unwrap();
    let (Some(Json::Array(evs)), Some(Json::Array(old))) = (got.get("events"), plain.get("events"))
    else {
        panic!("{with}")
    };
    assert_eq!(evs.len(), want.len());
    let named: Vec<Option<String>> = evs
        .iter()
        .map(|e| e.get("cord").unwrap().as_str().map(str::to_string))
        .collect();
    assert_eq!(named, want);
    let n = named.iter().flatten().count();
    println!("faults: {n} of {} events name a cord", evs.len());
    assert!(n >= 4, "the faults run's events name its cords: {named:?}");
    // the plain answer's events had none of them in `cable` (a tendon run's cords are not the
    // scene's top-level cables): the reason for the field
    assert!(old.iter().all(|e| e.get("cable") == Some(&Json::Null)));
    // every other field as it was
    for (e, o) in evs.iter().zip(old) {
        let (Json::Object(e), Json::Object(o)) = (e, o) else {
            panic!("{e:?}")
        };
        assert_eq!(&e[..e.len() - 1], &o[..]);
    }
}

#[test]
fn cords_refused_by_name() {
    let app = App::new(
        &[involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1")],
        None,
    );
    let id = faults_id(&app);
    for bad in ["-1", "x", "", "1.5"] {
        let (status, body) = answer(&app, &format!("run={id}&cords={bad}"));
        assert_eq!(status, 422, "cords={bad}: {body}");
        assert!(body.contains("cords"), "cords={bad}: {body}");
    }
}
