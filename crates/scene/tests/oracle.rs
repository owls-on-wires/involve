//! The scene oracle: every scene in the oracle's workspace loads, and
//! written back it is byte-identical to the oracle's written form; every
//! scene the oracle refuses is refused, naming the field the oracle's
//! refusal names; every distinct STL loads into the very arrays the oracle
//! holds for it (the vertex and face counts and their digests).
//!
//! Provenance: the oracle (`reference/oracles/scene`, frozen) was made by
//! the first engine on 2026-11-10, from its reader and writer and its STL
//! loader run over every file; its `index.orig.json` names the tool,
//! commit and date.  The sources were frozen with it under
//! `reference/oracles/sources` and the reference set's own runs (since
//! 1.0.0 the index's paths are relative to `reference/`).  The test refuses
//! an oracle that does not describe its sources (a size or mtime changed
//! and the bytes with it, a scene under the roots the oracle does not list)
//! rather than pass on other answers.  Without the reference set (the fast
//! tier) it is skipped.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

mod common;
use common::OldWriter;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::{Instant, UNIX_EPOCH};

use involve_scene::json::{self, Json};
use involve_scene::{Scene, load_stl};

/// The reference root, the oracle's folder and its index, or `None` in the
/// fast tier.
fn index() -> Option<(PathBuf, PathBuf, Json)> {
    let (root, dir) = common::oracle()?;
    let p = dir.join("index.json");
    let text = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    Some((
        root,
        dir,
        json::loads(&text).expect("the oracle's index is JSON"),
    ))
}

fn s<'a>(v: &'a Json, k: &str) -> &'a str {
    v.get(k)
        .and_then(Json::as_str)
        .unwrap_or_else(|| panic!("index field {k}"))
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
#[expect(
    clippy::cast_sign_loss,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
fn n(v: &Json, k: &str) -> u64 {
    v.get(k)
        .and_then(Json::as_f64)
        .unwrap_or_else(|| panic!("index field {k}")) as u64
}

/// The oracle was made from this very file: same size and mtime, or, when
/// the mtime moved, the same bytes (sha256).  A scene builder run again
/// rewrites the same scene with a new mtime; that is not a stale oracle, a
/// re-export with other content is.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
#[expect(
    clippy::cast_sign_loss,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
fn fresh(root: &Path, row: &Json) -> Result<(), String> {
    let p = root.join(s(row, "source"));
    let p = p.to_str().expect("a UTF-8 path");
    let m = std::fs::metadata(p).map_err(|e| format!("{p}: gone ({e})"))?;
    let mtime = m
        .modified()
        .unwrap()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos() as u64;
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
            return Err(format!(
                "{p}: changed since the oracle was made (its content)"
            ));
        }
    }
    Ok(())
}

fn walk(dir: &Path, ext: &str, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        let p = e.path();
        let ft = e.file_type().unwrap();
        if ft.is_dir() {
            walk(&p, ext, out);
        } else if p.extension().is_some_and(|x| x == ext) {
            out.push(p);
        }
    }
}

/// The field an oracle refusal names, from its message (the oracle keeps
/// the first engine's error kind and words): Involve's refusal must name it
/// too.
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
        let k: String = msg[i + 8..]
            .chars()
            .take_while(char::is_ascii_digit)
            .collect();
        return format!("guides[{k}]");
    }
    if msg.starts_with("tendon ") {
        return "tendons".to_string();
    }
    panic!("an oracle refusal this test has no field for: {kind}: {msg} (add it to python_field)")
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one test, its checks in the order its derivation makes them"
)]
#[expect(
    clippy::cast_precision_loss,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
fn every_scene_as_python_reads_and_writes_it() {
    let Some((root, dir, idx)) = index() else {
        return;
    };
    let Some(Json::Array(rows)) = idx.get("scenes") else {
        panic!("index: scenes");
    };
    // the oracle describes its sources, and completely: every scene under its roots is in it
    let stale: Vec<String> = rows.iter().filter_map(|r| fresh(&root, r).err()).collect();
    assert!(
        stale.is_empty(),
        "the oracle does not describe its sources (tools/check_reference.sh):\n{}",
        stale.join("\n")
    );
    let mut found = Vec::new();
    for r in match idx.get("roots") {
        Some(Json::Array(a)) => a,
        _ => panic!("index: roots"),
    } {
        walk(&root.join(r.as_str().unwrap()), "json", &mut found);
    }
    let on_disk: BTreeSet<String> = found
        .iter()
        .filter(|p| {
            let Ok(text) = std::fs::read_to_string(p) else { return false };
            matches!(json::loads(&text), Ok(Json::Object(kv)) if kv.iter().any(|(k, _)| k == "involve_scene"))
        })
        .map(|p| p.strip_prefix(&root).unwrap().display().to_string())
        .collect();
    let listed: BTreeSet<String> = rows.iter().map(|r| s(r, "source").to_string()).collect();
    assert_eq!(
        on_disk, listed,
        "the scenes under the oracle's roots are not the ones it lists"
    );

    let t0 = Instant::now();
    let (mut same, mut refused, mut bytes) = (0, 0, 0usize);
    let mut failures = Vec::new();
    for r in rows {
        let src = root.join(s(r, "source"));
        let src = src.to_str().expect("a UTF-8 path");
        let got = Scene::load(src);
        match (r.get("written"), got) {
            (Some(Json::Str(w)), Ok(scene)) => {
                let want = std::fs::read_to_string(dir.join(w)).unwrap();
                let text = scene.old_json();
                bytes += text.len();
                if text != want {
                    let at = text
                        .bytes()
                        .zip(want.bytes())
                        .position(|(a, b)| a != b)
                        .unwrap_or(text.len().min(want.len()));
                    let lo = at.saturating_sub(80);
                    failures.push(format!(
                        "{src}: written differently from the oracle at byte {at}:\n  involve: {:?}\n  oracle:  {:?}",
                        &text[lo..(at + 80).min(text.len())],
                        &want[lo..(at + 80).min(want.len())]
                    ));
                    continue;
                }
                // the oracle's written form reads back to itself (a fixed point)
                match Scene::parse(&want, Some(PathBuf::from(src))) {
                    Ok(again) if again.old_json() == want => {}
                    Ok(_) => failures.push(format!(
                        "{src}: the oracle's written form does not write back to itself"
                    )),
                    Err(e) => {
                        failures.push(format!("{src}: the oracle's written form is refused: {e}"));
                    }
                }
                same += 1;
            }
            (Some(Json::Str(_)), Err(e)) => {
                failures.push(format!("{src}: the oracle loads it, Involve refuses: {e}"));
            }
            (_, Ok(_)) => failures.push(format!(
                "{src}: the oracle refuses it ({}), Involve loads it",
                r.get("error").unwrap().brief()
            )),
            (_, Err(e)) => {
                let er = r.get("error").unwrap();
                let field = python_field(s(er, "type"), s(er, "message"));
                if !e.field.contains(&field) {
                    failures.push(format!(
                        "{src}: the oracle refuses {field} ({}), Involve refuses another field: {e}",
                        s(er, "message")
                    ));
                }
                println!("refused as the oracle refuses it: {e}");
                refused += 1;
            }
        }
    }
    println!(
        "{} scenes: {same} written byte-identical to the oracle ({:.1} MB), {refused} refused as the oracle refuses them, in {:.2} s",
        rows.len(),
        bytes as f64 / 1e6,
        t0.elapsed().as_secs_f64()
    );
    assert!(
        failures.is_empty(),
        "{} scene(s) differ from the oracle:\n{}",
        failures.len(),
        failures.join("\n")
    );
    assert!(
        same > 400 && refused > 0,
        "the oracle covers too little: {same} loaded, {refused} refused"
    );
}

#[test]
#[expect(
    clippy::cast_precision_loss,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
fn every_mesh_as_trimesh_loads_it() {
    let Some((root, _, idx)) = index() else {
        return;
    };
    let rows = match idx.get("meshes") {
        Some(Json::Array(a)) if !a.is_empty() => a,
        _ => panic!("the oracle has no meshes"),
    };
    let stale: Vec<String> = rows.iter().filter_map(|r| fresh(&root, r).err()).collect();
    assert!(
        stale.is_empty(),
        "the oracle does not describe its sources (tools/check_reference.sh):\n{}",
        stale.join("\n")
    );
    let t0 = Instant::now();
    let (mut faces, mut bytes) = (0usize, 0u64);
    let mut failures = Vec::new();
    for r in rows {
        let src = root.join(s(r, "source"));
        bytes += n(r, "size");
        let m = match load_stl(&src) {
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
                hf.update(&i64::from(*i).to_le_bytes());
            }
        }
        let got = (
            m.vertices.len() as u64,
            m.faces.len() as u64,
            hv.hex(),
            hf.hex(),
        );
        let want = (
            n(r, "vertices"),
            n(r, "faces"),
            s(r, "vertices_sha256").to_string(),
            s(r, "faces_sha256").to_string(),
        );
        if got != want {
            failures.push(format!(
                "{}: involve {got:?}, oracle {want:?}",
                src.display()
            ));
        }
    }
    println!(
        "{} distinct STLs ({:.0} MB, {faces} faces) loaded into the oracle's very arrays in {:.1} s",
        rows.len(),
        bytes as f64 / 1e6,
        t0.elapsed().as_secs_f64()
    );
    assert!(
        failures.is_empty(),
        "{} mesh(es) differ from the oracle:\n{}",
        failures.len(),
        failures.join("\n")
    );
}
