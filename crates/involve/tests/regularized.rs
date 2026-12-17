//! The regularized fallback's guard (rung AI.2, 1.24.0's item 1): the fallback
//! (`Solver::regularize`, counted in `Counters::regularized`) replaces every friction row's
//! Coulomb box with a smooth law on a step whose rigid solve and rescue both failed at the
//! halving's floor, and what that step gives up is a creep of up to `stop_past` at the
//! farthest point a stuck row carries.  The ladder's closed forms, the docs examples' claims
//! and the smoke subset's bytes are the rigid model's, to `newton_tol` (AI.0's derivation,
//! section 5.5: the ladder's holding tolerances are 2000 times under that creep), so none of
//! them may take a regularized step: each is run here once, as its own test runs it, with
//! `INVOLVE_TELEMETRY` naming a file, and its `solver.regularized` events (tried, solved or
//! not) are counted.  The fallback's own cases, the ladder's `soft_*` folders, must take at
//! least one, so the count is read where it is non-zero too.
//!
//! The ladder's own runs are guarded as well, every variant of every case (`ladders.rs`'s
//! `run`); this test is the one place that also walks the docs examples and the smoke subset,
//! which their own tests run without telemetry.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::path::{Path, PathBuf};
use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_involve");

/// One run to guard: its label, its scene, the flags it runs with.
struct Guarded {
    label: String,
    scene: PathBuf,
    flags: Vec<String>,
}

/// The folders under `dir` holding a `scene.json`, sorted.
fn scene_folders(dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|e| e.unwrap().path())
        .filter(|p| p.join("scene.json").is_file())
        .collect();
    out.sort();
    out
}

/// The cases on `ladders.rs`'s `RED` (its rows one a line, each `("case", "capability",
/// "field"),`, the first string of each), as `fixtures.rs` reads them (rung AM.2): a red case
/// is held by its own row there (#33's gear misses its count), so the guard leaves it out until
/// the commit that takes it off `RED`, which brings it here.
fn red_cases() -> Vec<String> {
    let harness = std::fs::read_to_string(
        involve_testkit::repo_root().join("crates/involve/tests/ladders.rs"),
    )
    .unwrap();
    let at = harness
        .find("const RED: &[(&str, &str, &str)] = &[")
        .expect("ladders.rs's RED, of three columns");
    let list = &harness[at..at + harness[at..].find("\n];").unwrap()];
    list.lines()
        .skip(1)
        .filter_map(|l| l.trim().strip_prefix("(\""))
        .map(|l| l[..l.find('"').unwrap()].to_string())
        .collect()
}

/// Every run the guard reads: each ladder case with its `flags` (as `ladders.rs` runs it at
/// its step) but those on `RED`, each docs example and each smoke run as their tests run them
/// (no flags).
fn guarded() -> Vec<Guarded> {
    let root = involve_testkit::repo_root();
    let mut out = Vec::new();
    let red = red_cases();
    for d in scene_folders(&root.join("tests/ladders")) {
        let name = d.file_name().unwrap().to_string_lossy().into_owned();
        if red.contains(&name) {
            println!("left out, on RED: ladder {name}");
            continue;
        }
        let flags = std::fs::read_to_string(d.join("flags")).unwrap();
        out.push(Guarded {
            label: format!("ladder {}", d.file_name().unwrap().to_string_lossy()),
            scene: d.join("scene.json"),
            flags: flags.split_whitespace().map(str::to_string).collect(),
        });
    }
    for d in scene_folders(&root.join("docs/examples")) {
        out.push(Guarded {
            label: format!("docs example {}", d.file_name().unwrap().to_string_lossy()),
            scene: d.join("scene.json"),
            flags: Vec::new(),
        });
    }
    for tier in ["T1", "T2"] {
        for d in scene_folders(&root.join("tests/smoke").join(tier)) {
            out.push(Guarded {
                label: format!("smoke {tier}/{}", d.file_name().unwrap().to_string_lossy()),
                scene: d.join("scene.json"),
                flags: Vec::new(),
            });
        }
    }
    out
}

/// Runs `g` with telemetry on and returns its `solver.regularized` events' count.
fn regularized(g: &Guarded, k: usize) -> usize {
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), &format!("regularized-{k}"));
    let tel = dir.join("telemetry.jsonl");
    let o = Command::new(BIN)
        .env("INVOLVE_TELEMETRY", &tel)
        .env("INVOLVE_NO_BROWSER", "1")
        .arg("run")
        .arg(&g.scene)
        .arg("--out")
        .arg(dir.join("out"))
        .arg("--no-pack")
        .args(&g.flags)
        .output()
        .expect("the binary runs");
    assert!(
        o.status.success(),
        "{}: involve run exit {:?}\n{}",
        g.label,
        o.status.code(),
        String::from_utf8_lossy(&o.stderr)
    );
    let text = std::fs::read_to_string(&tel).unwrap_or_default();
    let n = text
        .lines()
        .filter(|l| l.contains("\"name\": \"solver.regularized\""))
        .count();
    let _ = std::fs::remove_dir_all(&dir);
    n
}

/// The pass line's guard (rung AI.2): every ladder case, every docs example and every smoke
/// run takes no regularized step, and each of the fallback's own cases (`tests/ladders/soft_*`)
/// takes at least one.  Run side by side, as many at once as the machine has threads.
#[test]
fn no_run_but_the_fallbacks_cases_regularizes_a_step() {
    let runs = guarded();
    let jobs = std::thread::available_parallelism().map_or(4, std::num::NonZeroUsize::get);
    let next = std::sync::atomic::AtomicUsize::new(0);
    let counts: Vec<(usize, usize)> = std::thread::scope(|s| {
        let hs: Vec<_> = (0..jobs.min(runs.len()))
            .map(|_| {
                s.spawn(|| {
                    let mut mine = Vec::new();
                    loop {
                        let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        if k >= runs.len() {
                            break mine;
                        }
                        mine.push((k, regularized(&runs[k], k)));
                    }
                })
            })
            .collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    let mut by = vec![0; runs.len()];
    for (k, n) in counts {
        by[k] = n;
    }
    let (mut soft, mut rest) = (Vec::new(), 0);
    let mut faults = Vec::new();
    for (g, &n) in runs.iter().zip(&by) {
        if g.label.starts_with("ladder soft_") {
            soft.push((g.label.clone(), n));
            if n == 0 {
                faults.push(format!(
                    "{}: the fallback's case regularized no step",
                    g.label
                ));
            }
        } else {
            rest += 1;
            if n > 0 {
                faults.push(format!("{}: {n} regularized steps tried", g.label));
            }
        }
    }
    println!(
        "{rest} runs regularized none (every ladder case, docs example and smoke run but the \
         fallback's); the fallback's cases: {soft:?}"
    );
    // the pass line's bin-c cases (rung AI.2): #21's cup and #19's jam; #22's dead point was
    // the third until rung AI.7's determined-row rule settled it rigidly (`dead_point_rub`,
    // which regularizes none, as the rest)
    assert!(soft.len() >= 2, "the fallback's cases: {soft:?}");
    assert!(faults.is_empty(), "{faults:#?}");
}
