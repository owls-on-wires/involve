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

use involve_scene::json::Json;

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

/// Every run the guard reads: each ladder case with its `flags` (as `ladders.rs` runs it at
/// its step), each docs example and each smoke run as their tests run them (no flags).
fn guarded() -> Vec<Guarded> {
    let root = involve_testkit::repo_root();
    let mut out = Vec::new();
    for d in scene_folders(&root.join("tests/ladders")) {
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
    assert!(soft.len() >= 2, "the fallback's cases: {soft:?}");
    assert!(faults.is_empty(), "{faults:#?}");
}

/// GitHub #19's jam (rung AI.2's third case, `soft_jam`, the ladder's red rung): its minimal
/// scene (`tests/stall/triage-0023-minimal.json`, the triage of 2026-12-12's folder 0023, its
/// meshes left out), a ratchet's wheel turned by a constant load into a holding face past the
/// jam angle `90 deg - atan(mu)`, its light pawl on a spring.  What should happen (model.md,
/// "Laws between joints"; the design check's note): the face holds the wheel, which stops at
/// the face's top knot, the second row of the law's table, and stays there: its angle at the
/// run's end within the creep bound `stop_past` over the law's point's radius (the regularized
/// fallback's δ at the farthest point the row carries), and at least one step regularized.
///
/// Ignored: the step cannot answer it yet.  The wheel arrives at the face at 24.6 rad/s, and
/// stopping it takes an impulse; the stall is in the law's normal rows at the knot (a period-4
/// cycle between the crest's row and the face's), which the smooth law, on friction rows only,
/// does not reach.  Rung AI.2's three attempts (its record): the soft solve with the rescue's
/// breakpoint search and four times the iterations; continuation in `v_t` from a million times
/// its value down (by tens, twos and square roots of two: each folds at about 0.02 m/s, 2^10
/// times the derived `v_t`); and a start with every free rate at rest; each at every depth of
/// the halving.  Both attempts' stop is `fail_well.rs`'s
/// `a_stop_that_does_not_converge_names_its_worst_row`.
#[test]
#[ignore = "GitHub #19's jam: its stop takes an impulse in the law's normal rows, which the regularized step does not reach (rung AI.2's ceiling)"]
fn soft_jam_holds_the_wheel_at_its_face() {
    let scene = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/stall/triage-0023-minimal.json");
    let g = Guarded {
        label: "soft_jam".into(),
        scene: scene.clone(),
        flags: vec!["--quiet".into()],
    };
    assert!(regularized(&g, usize::MAX) > 0, "a step regularized");
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "regularized-jam");
    let o = Command::new(BIN)
        .arg("run")
        .arg(&scene)
        .arg("--out")
        .arg(dir.join("out"))
        .arg("--no-pack")
        .arg("--quiet")
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let sc = involve_scene::json::loads(&std::fs::read_to_string(&scene).unwrap()).unwrap();
    let items = |j: &Json| match j {
        Json::Array(v) => v.clone(),
        _ => panic!("not an array"),
    };
    let law = items(sc.get("tendons").and_then(|t| t.get("laws")).unwrap())[0].clone();
    let knot = items(&items(law.get("profile").unwrap())[1])[0]
        .as_f64()
        .unwrap();
    let radius = items(law.get("point").unwrap())
        .iter()
        .map(|x| x.as_f64().unwrap().powi(2))
        .sum::<f64>()
        .sqrt();
    let o = Command::new(BIN)
        .args(["limits", "--json"])
        .output()
        .unwrap();
    let limits = involve_scene::json::loads(&String::from_utf8(o.stdout).unwrap()).unwrap();
    let delta = limits
        .get("solver")
        .and_then(|s| s.get("stop_past"))
        .and_then(|s| s.get("value"))
        .and_then(Json::as_f64)
        .unwrap();
    let mut z = involve_viewer::npz::Npz::open(&dir.join("out/tendon.npz")).unwrap();
    let q = z.array("q").unwrap();
    let cols = q.shape[1];
    let q = q.to_f64().unwrap();
    // the wheel is the scene's first moving body, its coordinate the first
    let end = q[q.len() - cols];
    assert!(
        (end - knot).abs() <= delta / radius,
        "the wheel at {end} rad, against the face's top {knot} within {} rad",
        delta / radius
    );
}
