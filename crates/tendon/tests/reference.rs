//! The rung R.3 reference runs (RUST-GOAL.md's ladder: T.1's hang,
//! capstan, tackle, drum and stop scenes, and `test_T_1_step`'s half- and
//! double-step runs of them) and rung R.4's (T.1's work balance with its
//! half- and double-step runs, T.2's r4 stroke) run through the library: each must run to its
//! end with the binary's step count, frame count and halvings as the golden
//! digests record them (`tests/golden_digests.json`'s `counts`, from each
//! run's summary.md: "N steps of h s (H halved), I Newton iterations, F
//! frames"; RUST-GOAL.md's step outcome: a run with no halving needs
//! none; from C.3 every count equal, the binary running this library).  Until
//! rung C.3 the counts were the reference set's summary.md files (the
//! Python engine's, then Involve's from S.1 on); from C.3 the scenes are the
//! committed golden ones (`tests/golden/`) and the counts the digests', so
//! the test runs in the fast tier.  The arrays themselves are held to the
//! bit by `crates/involve/tests/golden.rs` (the digests) and the smoke
//! subset.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::path::PathBuf;

use involve_scene::Scene;
use involve_scene::json::{Json, loads};

/// The golden runs' scenes, committed (rung C.3).
fn golden_root() -> PathBuf {
    involve_testkit::repo_root().join("tests/golden")
}

/// (steps, halvings, Newton iterations, frames) of the golden run `name`
/// (`<set>/<run>`), as `tests/golden_digests.json` records them.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "counts written as non-negative integers far below 2^53"
)]
fn counts(digests: &Json, name: &str) -> (usize, usize, usize, usize) {
    let c = digests
        .get("runs")
        .and_then(|r| r.get(name))
        .and_then(|r| r.get("counts"))
        .unwrap_or_else(|| panic!("{name}: no counts in the golden digests"));
    let n = |k: &str| {
        c.get(k)
            .and_then(Json::as_f64)
            .unwrap_or_else(|| panic!("{name}: no {k}")) as usize
    };
    (n("steps"), n("halved"), n("newton"), n("frames"))
}

const R3: [&str; 10] = [
    "hang_",
    "capstan_",
    "tackle_",
    "drum_",
    "stop",
    "step_hang_",
    "step_capstan_",
    "step_tackle_",
    "step_drum_",
    "step_stop_",
];

/// Rung R.4's runs, `<set>/<name>`.
const R4: [&str; 4] = [
    "T1/work",
    "T1/step_work_x0.5",
    "T1/step_work_x2",
    "T2/r4_stroke",
];

#[test]
fn r3_reference_runs_step_as_the_reference() {
    let root = golden_root();
    let mut names: Vec<String> = std::fs::read_dir(root.join("T1"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|n| {
            R3.iter().any(|p| {
                if p.ends_with('_') {
                    n.starts_with(p)
                } else {
                    n == p
                }
            })
        })
        .collect();
    names.sort();
    assert_eq!(names.len(), 30, "{names:?}");
    let names: Vec<String> = names.iter().map(|n| format!("T1/{n}")).collect();
    steps_as_the_reference(&root, &names);
}

#[test]
fn r4_reference_runs_step_as_the_reference() {
    let root = golden_root();
    let names: Vec<String> = R4.iter().map(std::string::ToString::to_string).collect();
    steps_as_the_reference(&root, &names);
}

/// Each run `<set>/<name>` under `root`: run to its end with the golden
/// digests' frames, steps, halvings and Newton iterations.
fn steps_as_the_reference(root: &std::path::Path, names: &[String]) {
    let p = involve_testkit::repo_root().join("tests/golden_digests.json");
    let digests = loads(&std::fs::read_to_string(&p).unwrap()).unwrap();
    for n in names {
        let dir = root.join(n);
        assert!(
            dir.join("scene.json").is_file(),
            "no reference run {}",
            dir.display()
        );
        let sc = Scene::load(dir.join("scene.json")).unwrap();
        let r = involve_tendon::run(&sc, None, None).unwrap();
        assert!(r.error.is_none(), "{n}: {:?}", r.error);
        let (steps, halved, iters, frames) = counts(&digests, n);
        let c = r.solver.counters;
        println!(
            "{n}: steps {} / {steps}, halved {} / {halved}, Newton {} / {iters}, frames {} / {frames}",
            c.steps,
            c.halvings,
            c.newton_iters,
            r.frames.len()
        );
        assert_eq!(r.frames.len(), frames, "{n}");
        assert_eq!(c.steps, steps, "{n}");
        // the binary runs this library: the same arithmetic, the same
        // counts (rung C.3; against the Python reference, phase R allowed
        // the halvings 1 %)
        assert_eq!(c.halvings, halved, "{n}: halvings");
        assert_eq!(c.newton_iters, iters, "{n}: Newton iterations");
    }
}
