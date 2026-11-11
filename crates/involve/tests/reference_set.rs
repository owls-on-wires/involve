//! The golden check (GOAL.md, ground rule 1 and "The golden set"): the
//! reference set under `reference/` is exactly the one
//! `tests/reference_manifest.json` lists - the same files, none missing,
//! none extra, each with the manifest's size and sha256.  Every rung ends
//! with it passing; a byte moved anywhere in the set fails it.
//! `tools/check_reference.sh` is the same check with coreutils, for a
//! machine without the toolchain.  Skipped in the fast tier (no set).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::collections::BTreeMap;
use std::path::Path;

use involve_scene::json::{Json, loads};

/// Every file under `dir`, as paths relative to `root` with `/` separators.
fn walk(root: &Path, dir: &Path, out: &mut Vec<String>) {
    let rd = std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    for e in rd {
        let e = e.unwrap_or_else(|err| panic!("{}: {err}", dir.display()));
        let p = e.path();
        let ft = e
            .file_type()
            .unwrap_or_else(|err| panic!("{}: {err}", p.display()));
        if ft.is_dir() {
            walk(root, &p, out);
        } else {
            let rel = p.strip_prefix(root).expect("under the root");
            out.push(
                rel.components()
                    .map(|c| c.as_os_str().to_string_lossy())
                    .collect::<Vec<_>>()
                    .join("/"),
            );
        }
    }
}

#[test]
#[expect(
    clippy::cast_possible_truncation,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
#[expect(
    clippy::cast_sign_loss,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
fn the_reference_set_is_the_manifests() {
    let Some(root) = involve_testkit::reference("the golden check") else {
        return;
    };
    let text = std::fs::read_to_string(involve_testkit::manifest_path())
        .expect("tests/reference_manifest.json");
    let m = loads(&text).expect("the manifest is JSON");
    let Some(Json::Object(files)) = m.get("files") else {
        panic!("the manifest has no files")
    };
    let want: BTreeMap<&str, (u64, &str)> = files
        .iter()
        .map(|(k, v)| {
            let size = v.get("size").and_then(Json::as_f64).expect("size") as u64;
            (
                k.as_str(),
                (
                    size,
                    v.get("sha256").and_then(Json::as_str).expect("sha256"),
                ),
            )
        })
        .collect();
    let mut have = Vec::new();
    walk(&root, &root, &mut have);
    have.sort();
    let missing: Vec<&&str> = want
        .keys()
        .filter(|k| have.binary_search(&k.to_string()).is_err())
        .collect();
    let extra: Vec<&String> = have
        .iter()
        .filter(|k| !want.contains_key(k.as_str()))
        .collect();
    assert!(
        missing.is_empty(),
        "{} files of the manifest missing, first {:?}",
        missing.len(),
        &missing[..missing.len().min(5)]
    );
    assert!(
        extra.is_empty(),
        "{} files not in the manifest, first {:?}",
        extra.len(),
        &extra[..extra.len().min(5)]
    );
    // digested on every core: 3 GB, seconds
    let names: Vec<&str> = want.keys().copied().collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let bad = std::sync::Mutex::new(Vec::new());
    let threads = std::thread::available_parallelism().map_or(4, std::num::NonZero::get);
    std::thread::scope(|sc| {
        for _ in 0..threads {
            sc.spawn(|| {
                loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some(name) = names.get(i) else { break };
                    let (size, sha) = want[name];
                    let data =
                        std::fs::read(root.join(name)).unwrap_or_else(|e| panic!("{name}: {e}"));
                    if data.len() as u64 != size || involve_testkit::sha256(&data) != sha {
                        bad.lock()
                            .expect("no panic holds it")
                            .push((*name).to_string());
                    }
                }
            });
        }
    });
    let bad = bad.into_inner().expect("no panic holds it");
    assert!(
        bad.is_empty(),
        "{} files differ from the manifest (size or sha256): {bad:?}",
        bad.len()
    );
    println!(
        "the reference set is the manifest's: {} files, every size and sha256 equal",
        names.len()
    );
}
