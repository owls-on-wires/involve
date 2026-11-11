//! Build script: the git commit and target triple `involve version` prints.
//!
//! The commit is read from git at build time (`git rev-parse --short=12
//! HEAD`).  A build from a source tarball, or a CI job that wants to name the
//! commit itself, sets `INVOLVE_GIT_COMMIT`, which wins; with neither the
//! binary says "unknown".  Cargo re-runs this script when HEAD moves (the
//! HEAD file, the branch's ref and packed-refs), so a rebuild after a commit
//! never reports the previous one.

use std::path::{Path, PathBuf};
use std::process::Command;

fn git(dir: &Path, args: &[&str]) -> Option<String> {
    // safe.directory=*: the workspace's repository is owned by another user
    // in the container (git refuses it otherwise); reading HEAD is harmless.
    let out = Command::new("git")
        .arg("-c")
        .arg("safe.directory=*")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8(out.stdout).ok()?.trim().to_string();
    if s.is_empty() { None } else { Some(s) }
}

#[expect(
    clippy::expect_used,
    reason = "a build script fails by panicking: cargo prints the message and stops the build"
)]
fn main() {
    println!("cargo:rerun-if-env-changed=INVOLVE_GIT_COMMIT");

    let dir =
        PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR"));
    let commit = match std::env::var("INVOLVE_GIT_COMMIT") {
        Ok(c) if !c.trim().is_empty() => c.trim().to_string(),
        _ => {
            git(&dir, &["rev-parse", "--short=12", "HEAD"]).unwrap_or_else(|| "unknown".to_string())
        }
    };
    if let Some(gd) = git(&dir, &["rev-parse", "--absolute-git-dir"]) {
        let gd = PathBuf::from(gd);
        println!("cargo:rerun-if-changed={}", gd.join("HEAD").display());
        println!(
            "cargo:rerun-if-changed={}",
            gd.join("packed-refs").display()
        );
        if let Some(r) = git(&dir, &["symbolic-ref", "-q", "HEAD"]) {
            println!("cargo:rerun-if-changed={}", gd.join(r).display());
        }
    }
    println!("cargo:rustc-env=INVOLVE_GIT_COMMIT={commit}");
    // The target triple, so `involve version` says which of the release
    // binaries it is (a musl build reports x86_64-unknown-linux-musl).
    let target = std::env::var("TARGET").unwrap_or_else(|_| "unknown".to_string());
    println!("cargo:rustc-env=INVOLVE_TARGET={target}");
}
