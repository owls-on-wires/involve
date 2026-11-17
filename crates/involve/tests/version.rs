//! `involve version` as a process: it prints the version, the commit, the
//! target and the GPU probe's line, and exits 0 whatever the machine has -
//! here, and with every GPU loader out of reach (the clean-machine case).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::process::Command;

fn involve() -> Command {
    Command::new(env!("CARGO_BIN_EXE_involve"))
}

fn check(out: std::process::Output) -> String {
    assert!(
        out.status.success(),
        "exit {:?}, stderr {}",
        out.status,
        String::from_utf8_lossy(&out.stderr)
    );
    let s = String::from_utf8(out.stdout).expect("utf-8");
    let lines: Vec<&str> = s.lines().collect();
    assert_eq!(lines.len(), 4, "{s}");
    assert_eq!(lines[0], format!("involve {}", env!("CARGO_PKG_VERSION")));
    assert!(lines[1].starts_with("commit "), "{s}");
    assert!(lines[2].starts_with("target "), "{s}");
    assert!(lines[3].starts_with("gpu: "), "{s}");
    s
}

#[test]
fn version_runs() {
    let s = check(involve().arg("version").output().expect("the binary runs"));
    println!("{s}");
}

#[test]
fn version_without_any_loader_reports_cpu() {
    // No library path, no Vulkan ICDs or layers, no home: a loader that is
    // not found, or finds no driver, must give "none, CPU", not a failure.
    // (On a machine whose system loader and driver are in the default
    // search path the probe may still find the GPU; the exit status and the
    // four lines are what is required.)
    let out = involve()
        .arg("version")
        .env_clear()
        .env("LD_LIBRARY_PATH", "/nonexistent")
        .env("VK_ICD_FILENAMES", "/nonexistent/icd.json")
        .env("VK_DRIVER_FILES", "/nonexistent/icd.json")
        .env("VK_LAYER_PATH", "/nonexistent")
        .output()
        .expect("the binary runs");
    let s = check(out);
    println!("{s}");
}

/// A driver that panics inside the probe (stood in for by
/// `INVOLVE_TEST_GPU_PANIC`): the probe's boundary reports "none" with the
/// panic's message and the command succeeds, as R.8 designed it; the panic
/// hook, which ends any other thread's panic with 70, lets this one unwind
/// to the probe and prints no bug report (the ruling during rung V.2, 1.0.0).
#[cfg(feature = "gpu")]
#[test]
fn a_driver_that_panics_is_reported_as_none() {
    let out = involve()
        .arg("version")
        .env("INVOLVE_TEST_GPU_PANIC", "1")
        .output()
        .expect("the binary runs");
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    let s = check(out);
    assert!(
        s.contains("gpu: none, CPU (the driver probe failed: a deliberate panic in the GPU probe"),
        "{s}"
    );
    assert!(!err.contains("this is a bug"), "no bug report: {err}");
}
