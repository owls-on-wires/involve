//! Rung R.5's outputs as the binary writes them, against the frozen
//! reference set (involve-py/out/reference; INVOLVE_REFERENCE elsewhere,
//! INVOLVE_NO_ORACLE skips where there is no Python):
//!
//! - T.1's faults scene (every route and load monitor fires on it):
//!   events.csv equal to the byte, summary.md equal but for the lines a run
//!   cannot repeat (the scene's path, the wall time, the CPU seconds);
//! - every start-check refusal the set holds (T.2's, L5's and V's: all
//!   `guide_off_mesh`): `involve check --out` and `involve run` exit 2 and
//!   write the reference's check/events.csv to the byte, summary.md equal
//!   but for the scene's path (`compare_reference.py --set L5
//!   --checks-only` checks the same from Python);
//! - determinism: the same run twice gives the same four files to the byte
//!   (summary.md as above).
//!
//! The arrays of trajectory.npz and tendon.npz against the reference's
//! are held by `compare_reference.py --rung R.5`, which reads them with
//! NumPy.

use std::path::{Path, PathBuf};
use std::process::Command;

fn reference_root() -> Option<PathBuf> {
    if std::env::var_os("INVOLVE_NO_ORACLE").is_some() {
        println!("SKIPPED: INVOLVE_NO_ORACLE is set");
        return None;
    }
    let root = std::env::var_os("INVOLVE_REFERENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../involve-py/out/reference"));
    assert!(
        root.join("T1").is_dir() && root.join("T2").is_dir(),
        "no reference set at {}: cd involve-py && python3 tools/freeze_reference.py --only T1,T2 (or set \
         INVOLVE_REFERENCE; INVOLVE_NO_ORACLE=1 skips)",
        root.display()
    );
    Some(root)
}

/// A fresh, empty folder for one test's outputs.
fn scratch(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("involve-r5-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// `involve <args>`: its exit status and stdout.
fn involve(args: &[&str]) -> (i32, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_involve")).args(args).output().expect("the binary runs");
    (o.status.code().unwrap_or(-1), String::from_utf8_lossy(&o.stdout).into_owned())
}

/// summary.md with what a run cannot repeat masked: the scene's path (its
/// folder differs), the wall time, and the CPU seconds of the route checks.
fn masked(p: &Path) -> String {
    let t = std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    t.lines()
        .map(|l| {
            if l.starts_with("- scene: ") {
                "- scene: *".to_string()
            } else if l.starts_with("- wall time ") {
                "- wall time *".to_string()
            } else if let (true, Some(i)) = (l.starts_with("- route checks: "), l.find(" (")) {
                format!("{} (* CPU)", &l[..i])
            } else {
                l.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn bytes(p: &Path) -> Vec<u8> {
    std::fs::read(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

#[test]
fn faults_events_and_summary_equal_the_reference() {
    let Some(root) = reference_root() else { return };
    let r = root.join("T1/faults");
    let out = scratch("faults");
    let (code, stdout) = involve(&["run", r.join("scene.json").to_str().unwrap(), "--out", out.to_str().unwrap()]);
    assert_eq!(code, 0, "{stdout}");
    assert_eq!(
        String::from_utf8(bytes(&out.join("events.csv"))).unwrap(),
        String::from_utf8(bytes(&r.join("events.csv"))).unwrap(),
        "events.csv"
    );
    assert_eq!(masked(&out.join("summary.md")), masked(&r.join("summary.md")), "summary.md");
    for f in ["trajectory.npz", "tendon.npz"] {
        assert!(out.join(f).is_file(), "{f} written");
    }
    let _ = std::fs::remove_dir_all(&out);
}

#[test]
fn refusals_equal_the_reference() {
    let Some(root) = reference_root() else { return };
    // every run folder of the set with a check/ (a refusal the reference recorded)
    let mut runs = Vec::new();
    for set in ["T1", "T2", "L5", "V/runs"] {
        let Ok(rd) = std::fs::read_dir(root.join(set)) else { continue };
        let mut v: Vec<PathBuf> =
            rd.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.join("check").is_dir()).collect();
        v.sort();
        runs.extend(v);
    }
    let mut n = 0;
    for r in &runs {
        let name = r.strip_prefix(&root).unwrap().display().to_string().replace('/', "_");
        let scene = r.join("scene.json");
        let want_ev = String::from_utf8(bytes(&r.join("check/events.csv"))).unwrap();
        let want_md = masked(&r.join("check/summary.md"));
        // `involve check --out`, then `involve run` without --no-check: the same refusal
        let out = scratch(&format!("check-{name}"));
        let (code, _) = involve(&["check", scene.to_str().unwrap(), "--out", out.to_str().unwrap()]);
        assert_eq!(code, 2, "{name}: involve check refuses");
        assert_eq!(String::from_utf8(bytes(&out.join("events.csv"))).unwrap(), want_ev, "{name}: check events.csv");
        assert_eq!(masked(&out.join("summary.md")), want_md, "{name}: check summary.md");
        let run = scratch(&format!("run-{name}"));
        let (code, _) = involve(&["run", scene.to_str().unwrap(), "--out", run.to_str().unwrap()]);
        assert_eq!(code, 2, "{name}: involve run refuses to start");
        assert_eq!(bytes(&run.join("events.csv")), bytes(&out.join("events.csv")), "{name}: run's refusal");
        assert!(!run.join("trajectory.npz").exists(), "{name}: a refused run writes no trajectory");
        let _ = std::fs::remove_dir_all(&out);
        let _ = std::fs::remove_dir_all(&run);
        n += 1;
    }
    assert!(n >= 2, "T.2's refusals missing from the reference set ({n} found)");
    println!("{n} refusals equal the reference's");
}

#[test]
fn a_run_repeats_to_the_byte() {
    let Some(root) = reference_root() else { return };
    for name in ["faults", "drum_p1.2mm"] {
        let scene = root.join("T1").join(name).join("scene.json");
        let dirs: Vec<PathBuf> = (0..2).map(|i| scratch(&format!("repeat-{name}-{i}"))).collect();
        for d in &dirs {
            let (code, stdout) = involve(&["run", scene.to_str().unwrap(), "--out", d.to_str().unwrap()]);
            assert_eq!(code, 0, "{name}: {stdout}");
        }
        for f in ["trajectory.npz", "tendon.npz", "events.csv"] {
            assert!(bytes(&dirs[0].join(f)) == bytes(&dirs[1].join(f)), "{name}: {f} differs run to run");
        }
        assert_eq!(masked(&dirs[0].join("summary.md")), masked(&dirs[1].join("summary.md")), "{name}: summary.md");
        for d in &dirs {
            let _ = std::fs::remove_dir_all(d);
        }
    }
}

/// Rung R.8: several runs side by side (`involve run a b ... --jobs N`, one
/// run per thread) write the very bytes each writes alone - the
/// "parallel == serial bit for bit" RUST-GOAL.md's ground rule 5 asks of
/// parallelism across runs.  Six T.1 scenes on three threads, so threads
/// are shared and runs finish out of order.
#[test]
fn side_by_side_runs_are_the_lone_runs_bytes() {
    let Some(root) = reference_root() else { return };
    let names = ["faults", "drum_p1.2mm", "tackle_mu0.2", "work", "capstan_540_mu0.3_x1.01", "step_work_x0.5"];
    let scenes: Vec<String> =
        names.iter().map(|n| root.join("T1").join(n).join("scene.json").to_str().unwrap().to_string()).collect();
    let together = scratch("together");
    let mut args = vec!["run"];
    args.extend(scenes.iter().map(|s| s.as_str()));
    args.extend(["--out", together.to_str().unwrap(), "--jobs", "3"]);
    let (code, stdout) = involve(&args);
    assert_eq!(code, 0, "{stdout}");
    // what each run prints, in the order the scenes were given
    let order: Vec<usize> = names.iter().map(|n| stdout.find(&format!("/{n}/trajectory.npz")).unwrap()).collect();
    assert!(order.windows(2).all(|w| w[0] < w[1]), "{stdout}");
    for (name, scene) in names.iter().zip(&scenes) {
        let alone = scratch(&format!("alone-{name}"));
        let (code, out) = involve(&["run", scene, "--out", alone.to_str().unwrap()]);
        assert_eq!(code, 0, "{name}: {out}");
        let side = together.join(name);
        for f in ["trajectory.npz", "tendon.npz", "events.csv"] {
            assert!(bytes(&alone.join(f)) == bytes(&side.join(f)), "{name}: {f} differs side by side");
        }
        assert_eq!(masked(&alone.join("summary.md")), masked(&side.join("summary.md")), "{name}: summary.md");
        let _ = std::fs::remove_dir_all(&alone);
    }
    let _ = std::fs::remove_dir_all(&together);
}
