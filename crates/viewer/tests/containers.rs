//! The viewer on one-file runs (1.0.0): every response for a
//! run served from its `.isim` is the response for the same run served
//! from its folder, the run id aside.
//!
//! Each run's folder is packed (`involve_container::pack`) into an `.isim`
//! in a scratch folder; one [`App`] serves the folders' root, one the
//! scratch folder, and each request is asked of both, the folder's id in
//! the one and the `.isim`'s in the other: `/api/run`, every chunk of
//! `/api/frames`, `/api/events`, `/api/summary`, each body's `/api/mesh`
//! as written and at the default budget where that is the mesh as written
//! (and one decimated level of the run's smallest mesh over 1,000 faces), the
//! errors of a frame past the end and an unknown body, and the run's entry in
//! `/api/runs` (its `id`, `root` and `path` aside: they name the file).  The
//! bodies must be the same bytes once the folder's id is replaced by the
//! `.isim`'s, with the same status, type and headers.
//!
//! Fast tier: the smoke subset's runs with meshes.  Full tier: the V
//! reference's runs that have the four files of a run (`faults`,
//! `mk2_cycle`; `capstan` and `cascade` are the first engine's particle
//! solver's runs and `r4` an earlier tendon run, written without `tendon.npz`, so
//! they are not `.isim` material).  A decimated level is a
//! function of the welded mesh, which the as-written response shows to be
//! the same bytes from either source; the levels of the 0.2 M-face drum are
//! left to the V test.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::path::{Path, PathBuf};

use involve_scene::json::{Json, loads};
use involve_viewer::app::{App, Reply};

/// `/api/...?run=ID&...`, the id escaped as the app escapes it.
fn ask(app: &App, path: &str, id: &str, rest: &str) -> Reply {
    let q = id.replace('/', "%2F");
    app.handle("GET", path, &format!("run={q}{rest}"))
}

fn same(what: &str, folder: &Reply, sim: &Reply, fid: &str, sid: &str) {
    assert_eq!(folder.status, sim.status, "{what}: status");
    assert_eq!(folder.content_type, sim.content_type, "{what}: type");
    assert_eq!(folder.headers, sim.headers, "{what}: headers");
    let fb = folder.body.as_slice();
    let sb = sim.body.as_slice();
    if folder.content_type.starts_with("application/json") {
        let f = String::from_utf8(fb.to_vec()).unwrap().replace(fid, sid);
        let s = String::from_utf8(sb.to_vec()).unwrap();
        assert!(
            f == s,
            "{what}: the .isim's answer differs\n folder: {}\n .isim:  {}",
            short(&f),
            short(&s)
        );
    } else {
        assert!(
            fb == sb,
            "{what}: the .isim's answer differs ({} / {} bytes)",
            fb.len(),
            sb.len()
        );
    }
}

fn short(s: &str) -> &str {
    &s[..s.len().min(600)]
}

fn json(r: &Reply) -> Json {
    loads(std::str::from_utf8(&r.body).unwrap()).unwrap()
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
#[expect(
    clippy::cast_sign_loss,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
fn int(j: Option<&Json>) -> usize {
    match j {
        Some(Json::Int(i)) => *i as usize,
        _ => 0,
    }
}

/// Every response for the run in `folder` (under `root`) and for its
/// `.isim`; returns the requests compared.
#[expect(
    clippy::many_single_char_names,
    reason = "a test's quantities, named as in its derivation"
)]
#[expect(
    clippy::too_many_lines,
    reason = "one procedure, each request asked of both servers in turn; split, its parts would pass most of its locals between them"
)]
fn compare(root: &Path, folder: &str, scratch: &Path) -> usize {
    let isim = scratch.join(format!("{folder}.isim"));
    involve_container::pack(&root.join(folder), &isim, None)
        .unwrap_or_else(|e| panic!("{folder}: {e}"));
    let (fa, sa) = (
        App::new(&[root.to_path_buf()], None),
        App::new(&[scratch.to_path_buf()], None),
    );
    let (fid, sid) = (
        format!("0/{folder}/trajectory.npz"),
        format!("0/{folder}.isim"),
    );
    let mut n = 0;
    let mut check = |what: &str, f: Reply, s: Reply| {
        same(&format!("{folder}: {what}"), &f, &s, &fid, &sid);
        n += 1;
    };
    let run = ask(&fa, "/api/run", &fid, "");
    assert_eq!(
        run.status,
        200,
        "{folder}: {}",
        String::from_utf8_lossy(&run.body)
    );
    check("/api/run", run.clone(), ask(&sa, "/api/run", &sid, ""));
    let j = json(&run);
    let frames = int(j.get("time").and_then(|t| t.get("frames")));
    let chunk = int(j.get("frames").and_then(|f| f.get("chunk_frames"))).max(1);
    assert!(frames > 0, "{folder}");
    for start in (0..frames).step_by(chunk) {
        let rest = format!("&start={start}");
        check(
            &format!("/api/frames{rest}"),
            ask(&fa, "/api/frames", &fid, &rest),
            ask(&sa, "/api/frames", &sid, &rest),
        );
    }
    let rest = "&start=3&count=7";
    check(
        "/api/frames, a window",
        ask(&fa, "/api/frames", &fid, rest),
        ask(&sa, "/api/frames", &sid, rest),
    );
    let rest = format!("&start={frames}");
    let past = ask(&fa, "/api/frames", &fid, &rest);
    assert_eq!(past.status, 416);
    check(
        "/api/frames past the end",
        past,
        ask(&sa, "/api/frames", &sid, &rest),
    );
    check(
        "/api/events",
        ask(&fa, "/api/events", &fid, ""),
        ask(&sa, "/api/events", &sid, ""),
    );
    check(
        "/api/summary",
        ask(&fa, "/api/summary", &fid, ""),
        ask(&sa, "/api/summary", &sid, ""),
    );
    let mut smallest: Option<(usize, String)> = None;
    let Some(Json::Array(bodies)) = j.get("bodies") else {
        panic!("{folder}: bodies")
    };
    let mut meshes = 0;
    for b in bodies {
        let name = b.get("name").and_then(Json::as_str).unwrap().to_string();
        let faces = int(b.get("mesh").and_then(|m| m.get("faces")));
        let body = format!("&body={name}");
        if faces <= involve_viewer::meshes::DISPLAY_FACES {
            // the default level; over it, a decimation (the drum's: the V test's)
            check(
                &format!("/api/mesh {name}"),
                ask(&fa, "/api/mesh", &fid, &body),
                ask(&sa, "/api/mesh", &sid, &body),
            );
        }
        if faces == 0 {
            continue;
        }
        meshes += 1;
        let r0 = format!("{body}&faces=0");
        check(
            &format!("/api/mesh {name} as written"),
            ask(&fa, "/api/mesh", &fid, &r0),
            ask(&sa, "/api/mesh", &sid, &r0),
        );
        if faces > 1000 && smallest.as_ref().is_none_or(|(f, _)| faces < *f) {
            smallest = Some((faces, name));
        }
    }
    assert!(meshes >= 2, "{folder}: {meshes} meshes");
    if let Some((faces, name)) = smallest {
        let r = format!("&body={name}&faces={}", faces / 3);
        let f = ask(&fa, "/api/mesh", &fid, &r);
        assert_eq!(f.status, 200);
        check(
            &format!("/api/mesh {name} at {} faces", faces / 3),
            f,
            ask(&sa, "/api/mesh", &sid, &r),
        );
    }
    let r = "&body=no%20such%20body";
    check(
        "/api/mesh of an unknown body",
        ask(&fa, "/api/mesh", &fid, r),
        ask(&sa, "/api/mesh", &sid, r),
    );
    // the listing's entry: the same, but where the file is
    let entry = |app: &App, id: &str| -> Vec<(String, Json)> {
        let l = json(&app.handle("GET", "/api/runs", ""));
        let Some(Json::Array(runs)) = l.get("runs") else {
            panic!("runs")
        };
        let e = runs
            .iter()
            .find(|r| r.get("id").and_then(Json::as_str) == Some(id))
            .expect("listed");
        let Json::Object(kv) = e else {
            panic!("an object")
        };
        kv.iter()
            .filter(|(k, _)| !["id", "root", "path"].contains(&k.as_str()))
            .cloned()
            .collect()
    };
    assert!(
        entry(&fa, &fid) == entry(&sa, &sid),
        "{folder}: the listing's entry"
    );
    n + 1
}

fn smoke_compare(set: &str, runs: &[&str], name: &str) {
    let root = involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR"))
        .join(set)
        .canonicalize()
        .unwrap();
    let scratch = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), name)
        .canonicalize()
        .unwrap();
    for run in runs {
        let n = compare(&root, run, &scratch);
        println!("{set}/{run}: {n} answers, the .isim's equal to the folder's");
    }
    let _ = std::fs::remove_dir_all(&scratch);
}

#[test]
fn the_smoke_runs_answer_the_same_from_their_isim() {
    smoke_compare("T1", &["stop", "faults"], "viewer-isim-t1");
    smoke_compare("T2", &["r4_broken"], "viewer-isim-t2");
}

#[test]
fn the_v_runs_answer_the_same_from_their_isim() {
    let Some(refd) = involve_testkit::reference("the V runs packed as .isim") else {
        return;
    };
    let root: PathBuf = refd.join("V/runs").canonicalize().unwrap();
    let scratch = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "viewer-isim-v")
        .canonicalize()
        .unwrap();
    for run in ["faults", "mk2_cycle"] {
        let n = compare(&root, run, &scratch);
        println!("V/{run}: {n} answers, the .isim's equal to the folder's");
    }
    let _ = std::fs::remove_dir_all(&scratch);
}
