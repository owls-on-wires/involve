//! Build script: the git commit and target triple `involve version` prints.
//!
//! The commit is read from git at build time (`git rev-parse --short=12
//! HEAD`), with `-dirty` after it when a tracked file of the sources the
//! binary is built from (`crates/`, the workspace's `Cargo.toml` and
//! `Cargo.lock`, the web app's `ui/src/`) differs from that commit (rung
//! S.2, S.1's verifier's fault 4: S.1's golden digests named the commit
//! before the change they were written with, as clean).  A build from a
//! source tarball, or a CI job that wants to name the commit itself, sets
//! `INVOLVE_GIT_COMMIT`, which wins; with neither the binary says "unknown".
//! Cargo re-runs this script when HEAD moves (the HEAD file, the branch's
//! ref and packed-refs), when the index changes, and when a file under
//! those sources changes, so a rebuild after a commit or an edit never
//! reports the previous state.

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
    // the workspace's root: crates/cli's grandparent
    let root = dir.join("../..");
    let sources = ["crates", "Cargo.toml", "Cargo.lock", "ui/src"];
    let commit = match std::env::var("INVOLVE_GIT_COMMIT") {
        Ok(c) if !c.trim().is_empty() => c.trim().to_string(),
        _ => match git(&dir, &["rev-parse", "--short=12", "HEAD"]) {
            Some(c) => {
                // `git status` names a changed tracked file: the sources differ from the commit
                let mut args = vec!["status", "--porcelain", "--untracked-files=no", "--"];
                args.extend(sources);
                let dirty = git(&root, &args).is_some();
                if dirty { format!("{c}-dirty") } else { c }
            }
            None => "unknown".to_string(),
        },
    };
    for s in sources {
        println!("cargo:rerun-if-changed={}", root.join(s).display());
    }
    if let Some(gd) = git(&dir, &["rev-parse", "--absolute-git-dir"]) {
        let gd = PathBuf::from(gd);
        println!("cargo:rerun-if-changed={}", gd.join("index").display());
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
