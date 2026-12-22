//! `regen-golden` end to end on this repository: on a clean tree whose release binary is HEAD's, a dry run and
//! then a real run leave `git status` clean when nothing moved.  An earlier
//! version rewrote every smoke file and each summary.md's wall time with it, and a
//! real run that moved nothing still wrote the digests file (its
//! `binary_commit`) and a bookkeeping line.
//!
//! Ignored: it needs `target/release/involve` built from a clean HEAD and a
//! clean tree, which `cargo test` neither has nor makes, and it runs the 58
//! golden runs twice (about 40 s).  Run it after `cargo build --release` on
//! a committed tree:
//! `cargo test -p involve-golden --test regen -- --ignored`.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "a test: a failed unwrap is a failed test"
)]

use std::process::Command;

fn git_status() -> String {
    let o = Command::new("git")
        .args(["status", "--porcelain"])
        .current_dir(involve_golden::repo_root())
        .output()
        .expect("git runs");
    String::from_utf8(o.stdout).unwrap()
}

/// The flag's name before 2.0.2 is refused by name, before any check of
/// the tree or the binary, and is not taken as `--change`.  Spelt in two
/// pieces as `main.rs`'s `OLD_FLAG` is, for the source scan.
#[test]
fn the_old_flag_is_refused_by_name() {
    let old = concat!("--r", "ung");
    let o = Command::new(env!("CARGO_BIN_EXE_regen-golden"))
        .args([old, "x", "--cause", "c"])
        .output()
        .expect("regen-golden runs");
    let err = String::from_utf8_lossy(&o.stderr);
    assert_eq!(o.status.code(), Some(2), "refused as a usage error: {err}");
    assert!(
        err.starts_with(&format!("{old} is now --change\n")),
        "names the new flag: {err}"
    );
    assert!(err.contains("usage: regen-golden (--change NAME"), "{err}");
    assert!(
        o.stdout.is_empty(),
        "nothing run: {}",
        String::from_utf8_lossy(&o.stdout)
    );
}

/// `--change` without `--cause` (and not a dry run) is refused naming both.
#[test]
fn a_run_needs_change_and_cause() {
    let o = Command::new(env!("CARGO_BIN_EXE_regen-golden"))
        .args(["--change", "x"])
        .output()
        .expect("regen-golden runs");
    let err = String::from_utf8_lossy(&o.stderr);
    assert_eq!(o.status.code(), Some(2), "{err}");
    assert!(
        err.starts_with("--change and --cause are required"),
        "{err}"
    );
}

#[test]
#[ignore = "needs the release binary of a clean HEAD and a clean tree; about 40 s"]
fn a_regeneration_that_moves_nothing_leaves_the_tree_clean() {
    assert_eq!(git_status(), "", "the tree is clean before the runs");
    for dry in [true, false] {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_regen-golden"));
        cmd.args(["--change", "test", "--cause", "nothing moves"]);
        if dry {
            cmd.arg("--dry-run");
        }
        let o = cmd.output().expect("regen-golden runs");
        let text = String::from_utf8_lossy(&o.stdout);
        assert!(
            o.status.success(),
            "regen-golden{}: {}\n{text}",
            if dry { " --dry-run" } else { "" },
            String::from_utf8_lossy(&o.stderr)
        );
        assert!(
            text.contains("the digests file's entries that change: 0 of")
                && text.contains("  moved: 0 of"),
            "nothing moved:\n{text}"
        );
        assert!(
            text.contains(if dry {
                "dry run: nothing written"
            } else {
                "nothing moved: nothing written"
            }),
            "{text}"
        );
        assert_eq!(git_status(), "", "the tree is clean after the run");
    }
}
