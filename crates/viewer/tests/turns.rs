//! The turns of a run's cords (GOAL.md, rung N.3): `/api/turns` gives each
//! wrap's angle and each drum's wound length a frame, read from the run's
//! `tendon.npz`, and `/api/nodes?bends=1` each via's bend radius.
//!
//! - `/api/turns` is the file's own columns, every frame, number for
//!   number (the float64 of the file through Python's float repr and back
//!   is the same float), for every smoke run (fast tier) and for every
//!   chunk of the reference set's mk2 cycle (full tier); a chunk is the
//!   same rows as the whole; a container's answer is its folder's; the
//!   answer is bounded whatever `count` asks.
//! - Refusals by name: a scene alone has no frames (404), a run with no
//!   `tendon.npz` (404), a frame past the end (416), a `tendon.npz` that is
//!   not a zip or whose columns are another scene's (422, naming the file).
//! - `/api/nodes` without `bends` (or with `bends=0`) is the answer rung
//!   N.4 gave, byte for byte; with `bends=1` the same but for a
//!   `bend_radius` on every via: null where the scene gives none, an edge
//!   guide's radius plus the cord's where it gives one (the design check's
//!   `via_radius`).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::float_cmp,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::path::{Path, PathBuf};

use involve_scene::Scene;
use involve_scene::json::{Json, loads};
use involve_viewer::app::{App, TURNS_VALUES_MAX};
use involve_viewer::npz::Npz;

fn smoke_t1() -> PathBuf {
    involve_testkit::smoke_dir().join("T1")
}

fn enc(id: &str) -> String {
    id.replace('/', "%2F")
}

fn answer(app: &App, path: &str, query: &str) -> (u16, String) {
    let r = app.handle("GET", path, query);
    (r.status, String::from_utf8_lossy(&r.body).into_owned())
}

fn get(app: &App, path: &str, query: &str) -> Json {
    let (status, body) = answer(app, path, query);
    assert_eq!(status, 200, "{path}?{query}: {body}");
    loads(&body).unwrap()
}

fn arr(j: &Json) -> &[Json] {
    match j {
        Json::Array(a) => a,
        other => panic!("not an array: {other:?}"),
    }
}

/// A float64 array of an npz, with its shape.
fn npz_f64(p: &Path, k: &str) -> (Vec<f64>, Vec<usize>) {
    let mut z = Npz::open(p).unwrap();
    let a = z.array(k).unwrap();
    (a.to_f64().unwrap(), a.shape.clone())
}

/// Every run id of an app whose kind is a trajectory.
fn run_ids(app: &App) -> Vec<String> {
    let runs = get(app, "/api/runs", "");
    arr(runs.get("runs").unwrap())
        .iter()
        .filter(|r| r.get("kind").and_then(Json::as_str) == Some("trajectory"))
        .map(|r| r.get("id").and_then(Json::as_str).unwrap().to_string())
        .collect()
}

/// `/api/turns` of a run against its tendon.npz and scene, from `start`
/// on, `count` frames as the answer gives them: each wrap's theta and
/// each drum's wound, bit for bit.
fn check_turns(app: &App, id: &str, folder: &Path, start: usize, count: Option<usize>) -> usize {
    let q = match count {
        Some(n) => format!("run={}&start={start}&count={n}", enc(id)),
        None => format!("run={}&start={start}", enc(id)),
    };
    let a = get(app, "/api/turns", &q);
    let sc = Scene::load(folder.join("scene.json")).unwrap();
    let td = sc.tendons.as_ref().unwrap();
    let (theta, tsh) = npz_f64(&folder.join("tendon.npz"), "theta");
    let (wound, wsh) = npz_f64(&folder.join("tendon.npz"), "wound");
    let frames = tsh[0];
    assert_eq!(
        a.get("frames").and_then(Json::as_f64).map(|x| x as usize),
        Some(frames),
        "{id}"
    );
    assert_eq!(
        a.get("first").and_then(Json::as_f64).map(|x| x as usize),
        Some(start),
        "{id}"
    );
    let got = a.get("count").and_then(Json::as_f64).unwrap() as usize;
    let want = count.unwrap_or(usize::MAX).min(frames - start);
    assert_eq!(got, want, "{id}: count");
    let cables = arr(a.get("cables").unwrap());
    assert_eq!(cables.len(), td.cables.len(), "{id}: one entry a cord");
    let (mut col, mut dcol) = (0, 0);
    for (c, j) in td.cables.iter().zip(cables) {
        assert_eq!(j.get("name").and_then(Json::as_str), Some(c.name.as_str()));
        let wraps: Vec<usize> = (0..c.nodes.len())
            .filter(|&k| c.nodes[k].kind.name() == "wrap")
            .collect();
        let drums: Vec<usize> = (0..c.nodes.len())
            .filter(|&k| c.nodes[k].kind.name() == "drum")
            .collect();
        let ints = |k: &str| -> Vec<usize> {
            arr(j.get(k).unwrap())
                .iter()
                .map(|v| v.as_f64().unwrap() as usize)
                .collect()
        };
        assert_eq!(ints("wraps"), wraps, "{id} {}", c.name);
        assert_eq!(ints("drums"), drums, "{id} {}", c.name);
        let th = arr(j.get("theta").unwrap());
        let wd = arr(j.get("wound").unwrap());
        assert_eq!(
            th.len(),
            if wraps.is_empty() { 0 } else { got },
            "{id} {}",
            c.name
        );
        assert_eq!(
            wd.len(),
            if drums.is_empty() { 0 } else { got },
            "{id} {}",
            c.name
        );
        for i in 0..got {
            let f = start + i;
            for (w, &k) in wraps.iter().enumerate() {
                let v = arr(&th[i])[w].as_f64().unwrap();
                assert_eq!(
                    v,
                    theta[f * tsh[1] + col + k],
                    "{id} {} frame {f} wrap {k}",
                    c.name
                );
            }
            for d in 0..drums.len() {
                let v = arr(&wd[i])[d].as_f64().unwrap();
                assert_eq!(
                    v,
                    wound[f * wsh[1] + dcol + d],
                    "{id} {} frame {f} drum {d}",
                    c.name
                );
            }
        }
        col += c.nodes.len();
        dcol += drums.len();
    }
    got
}

#[test]
fn turns_are_the_files_columns() {
    let app = App::new(&[smoke_t1()], None);
    let ids = run_ids(&app);
    assert!(ids.len() >= 5, "{ids:?}");
    let mut wraps_and_drums = 0;
    for id in &ids {
        let folder = smoke_t1().join(id.split('/').nth(1).unwrap());
        let n = check_turns(&app, id, &folder, 0, None);
        // a chunk is the same rows as the whole
        if n > 4 {
            check_turns(&app, id, &folder, 2, Some(3));
            check_turns(&app, id, &folder, n - 1, Some(10));
        }
        let a = get(&app, "/api/turns", &format!("run={}", enc(id)));
        for c in arr(a.get("cables").unwrap()) {
            wraps_and_drums +=
                arr(c.get("wraps").unwrap()).len() + arr(c.get("drums").unwrap()).len();
        }
    }
    // the smoke subset has wraps (capstan, faults) and a drum (drum_p1.2mm)
    assert!(wraps_and_drums >= 3, "{wraps_and_drums}");
}

#[test]
fn turns_refused_by_name() {
    let tmp = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "turns-refused");
    let copy = |name: &str, to: &str| {
        let dst = tmp.join(to);
        std::fs::create_dir_all(&dst).unwrap();
        for e in std::fs::read_dir(smoke_t1().join(name)).unwrap() {
            let e = e.unwrap();
            std::fs::copy(e.path(), dst.join(e.file_name())).unwrap();
        }
        dst
    };
    copy("drum_p1.2mm", "good");
    let none = copy("drum_p1.2mm", "none");
    std::fs::remove_file(none.join("tendon.npz")).unwrap();
    let junk = copy("drum_p1.2mm", "junk");
    std::fs::write(junk.join("tendon.npz"), b"not a zip: a test fixture\n").unwrap();
    let other = copy("drum_p1.2mm", "other");
    std::fs::copy(
        smoke_t1().join("faults/tendon.npz"),
        other.join("tendon.npz"),
    )
    .unwrap();
    let alone = copy("drum_p1.2mm", "alone");
    for f in ["trajectory.npz", "tendon.npz", "events.csv", "summary.md"] {
        std::fs::remove_file(alone.join(f)).unwrap();
    }
    let app = App::new(std::slice::from_ref(&tmp), None);
    let id = |d: &str| enc(&format!("0/{d}/trajectory.npz"));
    let (s, b) = answer(&app, "/api/turns", &format!("run={}", id("good")));
    assert_eq!(s, 200, "{b}");
    let (s, b) = answer(&app, "/api/turns", &format!("run={}", id("none")));
    assert_eq!(s, 404, "{b}");
    assert!(b.contains("no tendon.npz"), "{b}");
    let (s, b) = answer(&app, "/api/turns", &format!("run={}", id("junk")));
    assert_eq!(s, 422, "{b}");
    assert!(b.contains("tendon.npz") && b.contains("not an npz"), "{b}");
    let (s, b) = answer(&app, "/api/turns", &format!("run={}", id("other")));
    assert_eq!(s, 422, "{b}");
    assert!(
        b.contains("tendon.npz") && b.contains("not the scene's cords"),
        "{b}"
    );
    let (s, b) = answer(
        &app,
        "/api/turns",
        &format!("run={}&start=100000", id("good")),
    );
    assert_eq!(s, 416, "{b}");
    let (s, b) = answer(
        &app,
        "/api/turns",
        &format!("run={}", enc("0/alone/scene.json")),
    );
    assert_eq!(s, 404, "{b}");
    let (s, b) = answer(&app, "/api/turns", &format!("run={}&count=0", id("good")));
    assert_eq!(s, 422, "{b}");
}

#[test]
fn a_containers_turns_are_its_folders() {
    let tmp = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "turns-container");
    for run in ["drum_p1.2mm", "faults"] {
        involve_container::pack(
            &smoke_t1().join(run),
            &tmp.join(format!("{run}.isim")),
            None,
        )
        .unwrap();
    }
    let packed = App::new(std::slice::from_ref(&tmp), None);
    let loose = App::new(&[smoke_t1()], None);
    for run in ["drum_p1.2mm", "faults"] {
        let a = answer(
            &packed,
            "/api/turns",
            &format!("run={}", enc(&format!("0/{run}.isim"))),
        );
        let b = answer(
            &loose,
            "/api/turns",
            &format!("run={}", enc(&format!("0/{run}/trajectory.npz"))),
        );
        assert_eq!(a.0, 200, "{}", a.1);
        assert_eq!(a, b, "{run}");
    }
}

#[test]
fn nodes_bends_adds_a_radius_to_each_via_and_nothing_else() {
    let app = App::new(&[smoke_t1()], None);
    for id in run_ids(&app) {
        let plain = app.handle("GET", "/api/nodes", &format!("run={}", enc(&id)));
        let zero = app.handle("GET", "/api/nodes", &format!("run={}&bends=0", enc(&id)));
        assert_eq!(plain.body, zero.body, "{id}: bends=0 is the plain answer");
        let with = get(&app, "/api/nodes", &format!("run={}&bends=1", enc(&id)));
        // strip bend_radius: the plain answer, value for value
        let mut vias = 0;
        let strip = |j: &Json| -> Json {
            let mut cs = Vec::new();
            for c in arr(j.get("cables").unwrap()) {
                let Json::Object(co) = c else { panic!() };
                let mut co = co.clone();
                for (k, v) in &mut co {
                    if k == "nodes" {
                        let ns: Vec<Json> = arr(v)
                            .iter()
                            .map(|n| {
                                let Json::Object(o) = n else { panic!() };
                                Json::Object(
                                    o.iter()
                                        .filter(|(k, _)| k != "bend_radius")
                                        .cloned()
                                        .collect(),
                                )
                            })
                            .collect();
                        *v = Json::Array(ns);
                    }
                }
                cs.push(Json::Object(co));
            }
            Json::Object(vec![
                ("cables".into(), Json::Array(cs)),
                ("exact".into(), j.get("exact").unwrap().clone()),
            ])
        };
        let plain_j = loads(std::str::from_utf8(&plain.body).unwrap()).unwrap();
        assert_eq!(strip(&with), strip(&plain_j), "{id}");
        for c in arr(with.get("cables").unwrap()) {
            for n in arr(c.get("nodes").unwrap()) {
                let is_via = n.get("type").and_then(Json::as_str) == Some("via");
                assert_eq!(n.get("bend_radius").is_some(), is_via, "{id}");
                if is_via {
                    vias += 1;
                    // the smoke scenes give no edge or rim at a via
                    assert_eq!(n.get("bend_radius"), Some(&Json::Null), "{id}");
                }
            }
        }
        if id.contains("faults") {
            assert_eq!(vias, 1, "faults' fold has one via");
        }
    }
}

#[test]
fn a_via_on_an_edge_guide_bends_at_its_radius() {
    // faults' scene with a rounded edge (a straight fillet of 4 mm along x)
    // on the plate at its fold's via, and a rim guide that does not reach
    let text = std::fs::read_to_string(smoke_t1().join("faults/scene.json")).unwrap();
    let mut doc = loads(&text).unwrap();
    let guide = loads(
        r#"{"kind": "edge", "name": "lip", "point": [0, 0.2, 0], "axis": [1, 0, 0],
            "radius_major": 0, "radius_minor": 0.004, "z0": -0.01, "z1": 0.01}"#,
    )
    .unwrap();
    if let Json::Object(o) = &mut doc {
        for (k, v) in o.iter_mut() {
            if k == "bodies"
                && let Json::Array(bs) = v
            {
                for b in bs.iter_mut() {
                    if b.get("name").and_then(Json::as_str) == Some("Plate")
                        && let Json::Object(bo) = b
                    {
                        for (bk, bv) in bo.iter_mut() {
                            if bk == "guides" {
                                *bv = Json::Array(vec![guide.clone()]);
                            }
                        }
                    }
                }
            }
        }
    }
    let sc = Scene::from_json(&doc, None).unwrap();
    let j = involve_viewer::lay::nodes_json(&sc, involve_viewer::lay::Bends::Radii);
    let fold = arr(j.get("cables").unwrap())
        .iter()
        .find(|c| c.get("name").and_then(Json::as_str) == Some("fold"))
        .unwrap();
    let via = &arr(fold.get("nodes").unwrap())[1];
    let d = fold.get("diameter").and_then(Json::as_f64).unwrap();
    // the edge's rounding plus the cord's radius: where its centre line bends
    assert_eq!(
        via.get("bend_radius").and_then(Json::as_f64),
        Some(0.004 + d / 2.0)
    );
    // and without asking, no field at all
    let plain = involve_viewer::lay::nodes_json(&sc, involve_viewer::lay::Bends::Left);
    let fold = arr(plain.get("cables").unwrap())
        .iter()
        .find(|c| c.get("name").and_then(Json::as_str) == Some("fold"))
        .unwrap();
    assert!(
        arr(fold.get("nodes").unwrap())[1]
            .get("bend_radius")
            .is_none()
    );
}

#[test]
fn mk2_cycle_turns_every_chunk() {
    let Some(root) = involve_testkit::reference("mk2's cycle turns") else {
        return;
    };
    let runs = root.join("V/runs");
    let app = App::new(std::slice::from_ref(&runs), None);
    let id = "0/mk2_cycle/trajectory.npz";
    let s = get(&app, "/api/run", &format!("run={}", enc(id)));
    let frames = s
        .get("time")
        .unwrap()
        .get("frames")
        .and_then(Json::as_f64)
        .unwrap() as usize;
    let chunk = s
        .get("frames")
        .unwrap()
        .get("chunk_frames")
        .and_then(Json::as_f64)
        .unwrap() as usize;
    assert!(frames > 4000, "{frames}");
    let mut start = 0;
    while start < frames {
        start += check_turns(&app, id, &runs.join("mk2_cycle"), start, Some(chunk));
    }
    // the answer is bounded whatever count asks: mk2 has 18 numbers a frame
    let a = get(
        &app,
        "/api/turns",
        &format!("run={}&count=1000000000", enc(id)),
    );
    let n = a.get("count").and_then(Json::as_f64).unwrap() as usize;
    assert!(
        n * 18 <= TURNS_VALUES_MAX && n == frames.min(TURNS_VALUES_MAX / 18),
        "{n}"
    );
}
