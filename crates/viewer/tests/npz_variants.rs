//! The viewer reading trajectories other tools wrote (1.0.0): the npz
//! files under `tests/fixtures/npz_variants/`, each the smoke subset's
//! `T1/faults/trajectory.npz` written again another way by NumPy or a zip
//! library (`variants.json` says how; the fixture's script `make.py` made
//! them once, by hand, and nothing runs it here).
//!
//! A variant whose `expect` is `same` must be served exactly as the file
//! Involve wrote: `/api/run`, every chunk of `/api/frames` (the default
//! chunk and chunks of 7 frames), the frame past the end, `/api/events`,
//! `/api/summary` and each body's `/api/mesh` - the same status, type,
//! headers and bytes.  One whose `expect` is `422` must be refused by
//! `/api/run` with 422 naming the trajectory, never a 500 and never a
//! panic (the pickled meta is never unpickled: the reader has no pickle).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::path::Path;

use involve_scene::json::{Json, loads};
use involve_viewer::app::{App, Reply};

/// The run id of the copy in root `root`'s folder `name`.
fn id(name: &str) -> String {
    format!("0%2F{name}%2Ftrajectory.npz")
}

/// The requests a variant must answer as the original does.
fn requests(app: &App, name: &str) -> Vec<(String, Reply)> {
    let rid = id(name);
    let mut out = Vec::new();
    let mut ask = |path: &str, rest: &str| {
        let q = format!("run={rid}{rest}");
        let r = app.handle("GET", path, &q);
        out.push((format!("{path}?{q}"), r));
    };
    ask("/api/run", "");
    for start in [0usize, 7, 14, 21, 28, 35, 40] {
        ask("/api/frames", &format!("&start={start}&count=7"));
    }
    ask("/api/frames", "");
    ask("/api/frames", "&start=41");
    ask("/api/events", "");
    ask("/api/summary", "");
    for body in ["A", "B", "Wall"] {
        ask("/api/mesh", &format!("&body={body}&faces=0"));
    }
    out
}

#[test]
fn trajectories_other_tools_wrote_are_read_as_ours() {
    let repo = involve_testkit::repo_root();
    let dir = repo.join("tests/fixtures/npz_variants");
    let list = loads(&std::fs::read_to_string(dir.join("variants.json")).unwrap()).unwrap();
    let Some(Json::Array(variants)) = list.get("variants") else {
        panic!("variants.json: no variants");
    };
    assert!(variants.len() >= 15, "{} variants", variants.len());
    let src = involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1/faults");
    let tmp = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "npz-variants");
    // the original, and one folder per variant: the run's files with the
    // variant as its trajectory.npz
    let copy = |name: &str, traj: &Path| {
        let d = tmp.join(name);
        std::fs::create_dir_all(&d).unwrap();
        for e in std::fs::read_dir(&src).unwrap() {
            let p = e.unwrap().path();
            std::fs::copy(&p, d.join(p.file_name().unwrap())).unwrap();
        }
        std::fs::copy(traj, d.join("trajectory.npz")).unwrap();
    };
    copy("original", &src.join("trajectory.npz"));
    let mut names = Vec::new();
    for v in variants {
        let Some(Json::Str(file)) = v.get("file") else {
            panic!("a variant without a file: {v:?}");
        };
        let name = file.trim_end_matches(".npz").to_string();
        copy(&name, &dir.join(file));
        let expect = match v.get("expect") {
            Some(Json::Str(e)) => e.clone(),
            _ => panic!("{file}: no expect"),
        };
        names.push((name, expect));
    }
    let app = App::new(std::slice::from_ref(&tmp), None);
    let want = requests(&app, "original");
    for (_, r) in &want {
        assert!(
            r.status == 200 || r.status == 416,
            "{}",
            String::from_utf8_lossy(&r.body)
        );
    }
    let mut failures = Vec::new();
    for (name, expect) in &names {
        if expect == "same" {
            let got = requests(&app, name);
            for ((what, w), (_, g)) in want.iter().zip(&got) {
                let gbody = if g.content_type.starts_with("application/json") {
                    // the run's own id and folder name, where the answer names them
                    String::from_utf8(g.body.to_vec())
                        .unwrap()
                        .replace(&format!("0/{name}/"), "0/original/")
                        .replace(&format!("\"{name}\""), "\"original\"")
                        .replace(&format!("{name}/scene.json"), "original/scene.json")
                        .into_bytes()
                } else {
                    g.body.to_vec()
                };
                if (w.status, &w.content_type, &w.headers)
                    != (g.status, &g.content_type, &g.headers)
                    || w.body.as_slice() != gbody.as_slice()
                {
                    failures.push(format!(
                        "{name}: {what}: the answer differs\n original: {} {}\n variant:  {} {}",
                        w.status,
                        String::from_utf8_lossy(&w.body[..w.body.len().min(300)]),
                        g.status,
                        String::from_utf8_lossy(&gbody[..gbody.len().min(300)])
                    ));
                    break;
                }
            }
        } else {
            let r = app.handle("GET", "/api/run", &format!("run={}", id(name)));
            let text = String::from_utf8_lossy(&r.body).into_owned();
            if r.status != 422 || !text.contains(&format!("{name}/trajectory.npz")) {
                failures.push(format!(
                    "{name}: not refused 422 naming the file: {} {text}",
                    r.status
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    let _ = std::fs::remove_dir_all(&tmp);
}
