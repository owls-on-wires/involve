//! Rung R.1's pass criterion against the Python reference (RUST-GOAL.md):
//! every scene in the repository loads, and written back it is byte-
//! identical to Python's writer; every scene Python refuses is refused,
//! naming the field Python's refusal names; every distinct STL loads into
//! the very arrays trimesh gives the engine.
//!
//! The oracle is what Python made of each file, recorded by
//! `involve-py/tools/scene_oracle.py` into `involve-py/out/rust/oracle`
//! (git-ignored, like the scenes and meshes it covers; about 65 s to
//! regenerate).  The test refuses a stale oracle (a source whose size or
//! mtime changed, a scene on disk the oracle does not list) rather than
//! pass on old answers; it needs the oracle, and says how to make it.

mod common;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::{Instant, UNIX_EPOCH};

use involve_scene::json::{self, Json};
use involve_scene::{Scene, load_stl};

/// The oracle's index.  Missing, it fails the test with how to make it -
/// unless `INVOLVE_NO_ORACLE` is set, as on CI, which has neither the
/// Python engine nor the scenes (all git-ignored): there the test says it
/// was skipped and passes.  On this workspace the oracle is a pass
/// criterion of rung R.1, so a missing one is never a silent pass.
fn index() -> Option<Json> {
    let dir = common::oracle_dir();
    let p = dir.join("index.json");
    let text = match std::fs::read_to_string(&p) {
        Ok(t) => t,
        Err(e) if std::env::var_os("INVOLVE_NO_ORACLE").is_some() => {
            println!("SKIPPED: no scene oracle at {} ({e}) and INVOLVE_NO_ORACLE is set", p.display());
            return None;
        }
        Err(e) => panic!(
            "no scene oracle at {} ({e}).  Make it with\n    cd involve-py && python3 tools/scene_oracle.py\n\
             (Python's Scene.load + writer on every scene, trimesh on every STL; ~65 s), or set\n\
             INVOLVE_NO_ORACLE=1 where there is no Python reference (CI)",
            p.display()
        ),
    };
    Some(json::loads(&text).expect("the oracle's index is JSON"))
}

fn s<'a>(v: &'a Json, k: &str) -> &'a str {
    v.get(k).and_then(Json::as_str).unwrap_or_else(|| panic!("index field {k}"))
}

fn n(v: &Json, k: &str) -> u64 {
    v.get(k).and_then(Json::as_f64).unwrap_or_else(|| panic!("index field {k}")) as u64
}

/// The oracle was made from this very file: same size and mtime, or, when
/// the mtime moved, the same bytes (sha256).  A Python test that re-runs a
/// scene builder rewrites the same scene with a new mtime; that is not a
/// stale oracle, a re-export with other content is.
fn fresh(row: &Json) -> Result<(), String> {
    let p = s(row, "source");
    let m = std::fs::metadata(p).map_err(|e| format!("{p}: gone ({e})"))?;
    let mtime = m.modified().unwrap().duration_since(UNIX_EPOCH).unwrap().as_nanos() as u64;
    // mtime_ns as a JSON int: exact in i64; compared to the microsecond, as f64 would round it
    let want = match row.get("mtime_ns") {
        Some(Json::Int(i)) => *i as u64,
        _ => n(row, "mtime_ns"),
    };
    if m.len() != n(row, "size") {
        return Err(format!("{p}: changed since the oracle was made (its size)"));
    }
    if mtime / 1000 != want / 1000 {
        let bytes = std::fs::read(p).map_err(|e| format!("{p}: unreadable ({e})"))?;
        let mut h = common::Sha256::default();
        h.update(&bytes);
        if row.get("sha256").and_then(Json::as_str) != Some(h.hex().as_str()) {
            return Err(format!("{p}: changed since the oracle was made (its content)"));
        }
    }
    Ok(())
}

fn walk(dir: &Path, skip: &Path, ext: &str, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.starts_with(skip) {
            continue;
        }
        let ft = e.file_type().unwrap();
        if ft.is_dir() {
            walk(&p, skip, ext, out);
        } else if p.extension().is_some_and(|x| x == ext) {
            out.push(p);
        }
    }
}

/// The field a Python refusal names, from its message: the Rust refusal
/// must name it too.
fn python_field(kind: &str, msg: &str) -> String {
    if kind == "TypeError" {
        if let Some(i) = msg.find("unexpected keyword argument '") {
            let rest = &msg[i + 29..];
            return rest[..rest.find('\'').unwrap()].to_string();
        }
        if let Some(i) = msg.find("required positional argument: '") {
            let rest = &msg[i + 31..];
            return rest[..rest.find('\'').unwrap()].to_string();
        }
    }
    for (needle, field) in [
        ("declares mesh_deflection", "mesh_deflection"),
        ("solver.mode", "solver.mode"),
        ("has no face guide named", "scenario.stops"),
        ("scene version", "involve_scene"),
    ] {
        if msg.contains(needle) {
            return field.to_string();
        }
    }
    if let Some(i) = msg.find(": guide ")
        && msg.contains(": kind ")
    {
        let k: String = msg[i + 8..].chars().take_while(char::is_ascii_digit).collect();
        return format!("guides[{k}]");
    }
    if msg.starts_with("tendon ") {
        return "tendons".to_string();
    }
    panic!("a Python refusal this test has no field for: {kind}: {msg} (add it to python_field)")
}

#[test]
fn every_scene_as_python_reads_and_writes_it() {
    let Some(idx) = index() else { return };
    let dir = common::oracle_dir();
    let rows = match idx.get("scenes") {
        Some(Json::Array(a)) => a,
        _ => panic!("index: scenes"),
    };
    // the oracle is current and complete: every scene on disk is in it
    let stale: Vec<String> = rows.iter().filter_map(|r| fresh(r).err()).collect();
    assert!(stale.is_empty(), "the oracle is stale; rerun tools/scene_oracle.py:\n{}", stale.join("\n"));
    let skip = PathBuf::from(s(&idx, "skip"));
    let mut found = Vec::new();
    for r in match idx.get("roots") {
        Some(Json::Array(a)) => a,
        _ => panic!("index: roots"),
    } {
        walk(Path::new(r.as_str().unwrap()), &skip, "json", &mut found);
    }
    let on_disk: BTreeSet<String> = found
        .iter()
        .filter(|p| {
            let Ok(text) = std::fs::read_to_string(p) else { return false };
            matches!(json::loads(&text), Ok(Json::Object(kv)) if kv.iter().any(|(k, _)| k == "involve_scene"))
        })
        .map(|p| p.display().to_string())
        .collect();
    let listed: BTreeSet<String> = rows.iter().map(|r| s(r, "source").to_string()).collect();
    assert_eq!(on_disk, listed, "the scenes on disk are not the oracle's; rerun tools/scene_oracle.py");

    let t0 = Instant::now();
    let (mut same, mut refused, mut bytes) = (0, 0, 0usize);
    let mut failures = Vec::new();
    for r in rows {
        let src = s(r, "source");
        let got = Scene::load(src);
        match (r.get("written"), got) {
            (Some(Json::Str(w)), Ok(scene)) => {
                let want = std::fs::read_to_string(dir.join(w)).unwrap();
                let text = scene.to_json();
                bytes += text.len();
                if text != want {
                    let at =
                        text.bytes().zip(want.bytes()).position(|(a, b)| a != b).unwrap_or(text.len().min(want.len()));
                    let lo = at.saturating_sub(80);
                    failures.push(format!(
                        "{src}: written differently from Python at byte {at}:\n  rust:   {:?}\n  python: {:?}",
                        &text[lo..(at + 80).min(text.len())],
                        &want[lo..(at + 80).min(want.len())]
                    ));
                    continue;
                }
                // what Python wrote reads back to itself (the written form is a fixed point)
                match Scene::parse(&want, Some(PathBuf::from(src))) {
                    Ok(again) if again.to_json() == want => {}
                    Ok(_) => failures.push(format!("{src}: Python's written form does not write back to itself")),
                    Err(e) => failures.push(format!("{src}: Python's written form is refused: {e}")),
                }
                same += 1;
            }
            (Some(Json::Str(_)), Err(e)) => failures.push(format!("{src}: Python loads it, Rust refuses: {e}")),
            (_, Ok(_)) => {
                failures.push(format!("{src}: Python refuses it ({}), Rust loads it", r.get("error").unwrap().brief()))
            }
            (_, Err(e)) => {
                let er = r.get("error").unwrap();
                let field = python_field(s(er, "type"), s(er, "message"));
                if !e.field.contains(&field) {
                    failures.push(format!(
                        "{src}: Python refuses {field} ({}), Rust refuses another field: {e}",
                        s(er, "message")
                    ));
                }
                println!("refused as Python refuses it: {e}");
                refused += 1;
            }
        }
    }
    println!(
        "{} scenes: {same} written byte-identical to Python's writer ({:.1} MB), {refused} refused as Python refuses them, in {:.2} s",
        rows.len(),
        bytes as f64 / 1e6,
        t0.elapsed().as_secs_f64()
    );
    assert!(failures.is_empty(), "{} scene(s) differ from Python:\n{}", failures.len(), failures.join("\n"));
    assert!(same > 400 && refused > 0, "the oracle covers too little: {same} loaded, {refused} refused");
}

#[test]
fn every_mesh_as_trimesh_loads_it() {
    let Some(idx) = index() else { return };
    let rows = match idx.get("meshes") {
        Some(Json::Array(a)) if !a.is_empty() => a,
        _ => panic!("the oracle has no meshes (made with --no-meshes?); rerun tools/scene_oracle.py"),
    };
    let stale: Vec<String> = rows.iter().filter_map(|r| fresh(r).err()).collect();
    assert!(stale.is_empty(), "the oracle is stale; rerun tools/scene_oracle.py:\n{}", stale.join("\n"));
    let t0 = Instant::now();
    let (mut faces, mut bytes) = (0usize, 0u64);
    let mut failures = Vec::new();
    for r in rows {
        let src = s(r, "source");
        bytes += n(r, "size");
        let m = match load_stl(src) {
            Ok(m) => m,
            Err(e) => {
                failures.push(format!("{e}"));
                continue;
            }
        };
        faces += m.faces.len();
        let mut hv = common::Sha256::default();
        for v in &m.vertices {
            for x in v {
                hv.update(&x.to_le_bytes());
            }
        }
        let mut hf = common::Sha256::default();
        for f in &m.faces {
            for i in f {
                hf.update(&(*i as i64).to_le_bytes());
            }
        }
        let got = (m.vertices.len() as u64, m.faces.len() as u64, hv.hex(), hf.hex());
        let want =
            (n(r, "vertices"), n(r, "faces"), s(r, "vertices_sha256").to_string(), s(r, "faces_sha256").to_string());
        if got != want {
            failures.push(format!("{src}: rust {got:?}, trimesh {want:?}"));
        }
    }
    println!(
        "{} distinct STLs ({:.0} MB, {faces} faces) loaded into trimesh's very arrays in {:.1} s",
        rows.len(),
        bytes as f64 / 1e6,
        t0.elapsed().as_secs_f64()
    );
    assert!(failures.is_empty(), "{} mesh(es) differ from trimesh:\n{}", failures.len(), failures.join("\n"));
}
