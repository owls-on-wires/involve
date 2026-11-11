//! The rung R.3 reference runs (RUST-GOAL.md's ladder: T.1's hang,
//! capstan, tackle, drum and stop scenes, and `test_T_1_step`'s half- and
//! double-step runs of them) and rung R.4's (T.1's work balance with its
//! half- and double-step runs, T.2's r4 stroke) run through the library: each must run to its
//! end with the reference's step count, frame count and halvings
//! (summary.md's "N steps of h s (H halved), I Newton iterations, F
//! frames"; RUST-GOAL.md's step outcome: a reference with no halving needs
//! none).  The Newton iterations are printed beside the reference's.  The
//! arrays themselves - every q and tension at every frame within 1e-6
//! relative or 1e-9 absolute (a tension `NEWTON_TOL` absolute) - were held
//! by the port's NumPy comparison then, and are held to the bit by
//! `crates/involve/tests` now (the smoke subset and the level T tests).
//!
//! The reference set (`reference/`, git-ignored; `involve-testkit`): without
//! it (the fast tier) the test is skipped.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::path::PathBuf;

use involve_scene::Scene;

fn reference_root() -> Option<PathBuf> {
    involve_testkit::reference("the R.3 / R.4 reference runs")
}

/// (steps, halvings, Newton iterations, frames) from a summary.md.
fn counts(text: &str) -> (usize, usize, usize, usize) {
    let line = text
        .lines()
        .find(|l| l.contains("mode tendon: "))
        .expect("a mode tendon line");
    let nums: Vec<usize> = line
        .split(|c: char| !c.is_ascii_digit() && c != '.' && c != 'e' && c != '-')
        .filter_map(|w| w.parse::<usize>().ok())
        .collect();
    // "<steps> steps of <h> s (<halved> halved), <iters> Newton iterations, <frames> frames"
    (nums[0], nums[1], nums[2], nums[3])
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
    let Some(root) = reference_root() else {
        eprintln!("SKIPPED: INVOLVE_NO_ORACLE is set");
        return;
    };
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
    let Some(root) = reference_root() else {
        eprintln!("SKIPPED: INVOLVE_NO_ORACLE is set");
        return;
    };
    let names: Vec<String> = R4.iter().map(std::string::ToString::to_string).collect();
    steps_as_the_reference(&root, &names);
}

/// Each run `<set>/<name>` under `root`: run to its end with the
/// reference's frames, steps and halvings.
#[expect(
    clippy::cast_precision_loss,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
fn steps_as_the_reference(root: &std::path::Path, names: &[String]) {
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
        let (steps, halved, iters, frames) =
            counts(&std::fs::read_to_string(dir.join("summary.md")).unwrap());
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
        if halved == 0 {
            assert_eq!(
                c.halvings, 0,
                "{n}: halved where the reference accepted every step"
            );
        } else {
            assert!(
                (c.halvings as f64 - halved as f64).abs() <= 0.01 * halved as f64,
                "{n}"
            );
        }
    }
}
