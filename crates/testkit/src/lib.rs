//! What Involve's tests share: where the reference set is, where the
//! committed smoke subset is, and the one rule for a test that needs the
//! reference set when it is not there.
//!
//! The reference set (`reference/` at the repository's root, git-ignored)
//! holds the scenes and meshes of the T1, T2 and L5 runs with the frozen
//! figures mk2's design code gave (`expected.json`), the viewer's runs and
//! frozen responses (`V`), the level T and level 5 fixtures, and the oracle
//! dumps the tests compare with (`oracles/scene`, `geom`, `check`, and the
//! scenes and meshes they were made from under `oracles/sources`).  The T1,
//! T2 and L5 runs' outputs left it in rung C.3 of goal-v1.4.0: the golden
//! digests stand for them, run from the committed `tests/golden/`.  `tests/reference_manifest.json`
//! (committed) lists every file's size and sha256;
//! `crates/involve/tests/reference_set.rs` and `tools/check_reference.sh`
//! refuse a folder that does not match it.
//!
//! Two tiers (rung V.6).  The **fast tier** is plain `cargo test --all`: the
//! unit tests, the format fixtures, the smoke subset under `tests/smoke/`
//! and, from rung C.3, the 58 golden runs under `tests/golden/` against
//! their digests: the binary's outputs checked for bit equality.  A test that needs the reference set prints `SKIPPED` and
//! passes, whether the folder is there or not, so the tier takes seconds on
//! a machine that holds the set.  The **full tier** is
//! `cargo test --all --features reference`: this crate's `reference`
//! feature (one crate has it, and Cargo unifies a test-support crate's
//! features across the workspace, so every test crate sees it) turns each
//! such test on, and a missing folder is then a failure, never a skip, so
//! a mistyped path can never pass the full tier by skipping.  A cargo
//! feature rather than an environment flag: the tier is in the command
//! line Cargo prints and CI runs, `INVOLVE_REFERENCE` already names the
//! folder, and a flag left set in a shell would make every `cargo test`
//! the slow one without saying so.  One crate's tests alone:
//! `cargo test -p <crate> --features involve-testkit/reference`.

use std::path::{Path, PathBuf};

/// The repository's root (the workspace's `Cargo.toml` is there): two
/// folders above this crate.
#[must_use]
pub fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Where the reference set is: `INVOLVE_REFERENCE`, or `reference/` at the
/// repository's root.
pub fn reference_dir() -> PathBuf {
    std::env::var_os("INVOLVE_REFERENCE")
        .map_or_else(|| repo_root().join("reference"), PathBuf::from)
}

/// Whether this build is the full tier (the `reference` feature).
#[must_use]
pub const fn full_tier() -> bool {
    cfg!(feature = "reference")
}

/// The reference set's root in the full tier, or `None` in the fast tier
/// (the caller returns, and the test passes having printed `SKIPPED`).
/// `what` names the test's need in the message.
///
/// # Panics
///
/// In the full tier (the `reference` feature) when the reference set is not
/// there: the tier that needs it must not pass by skipping.
#[must_use]
pub fn reference(what: &str) -> Option<PathBuf> {
    if !full_tier() {
        println!(
            "SKIPPED: {what} needs the reference set: the full tier, \
             `cargo test --all --features reference` (CONTRIBUTING.md, 'Test tiers')"
        );
        return None;
    }
    let root = reference_dir();
    assert!(
        root.join("T1").is_dir(),
        "no reference set at {} for {what}: fetch it (tools/fetch_reference.sh ASSETS, then \
         tools/check_reference.sh --from ASSETS; CONTRIBUTING.md, 'The reference set') or set \
         INVOLVE_REFERENCE (the full tier, the `reference` feature, never skips)",
        root.display()
    );
    Some(root)
}

/// `tests/reference_manifest.json`: every file of the reference set with
/// its size and sha256, the content digests and the set's provenance.
#[must_use]
pub fn manifest_path() -> PathBuf {
    repo_root().join("tests/reference_manifest.json")
}

/// `tests/smoke/`: the committed smoke subset (T1 and T2 runs with the
/// binary's own outputs, written by `regen-golden`), checked without
/// `reference/`.
#[must_use]
pub fn smoke_dir() -> PathBuf {
    repo_root().join("tests/smoke")
}

/// A fresh, empty scratch folder for one test's outputs, under Cargo's
/// target folder for integration tests when the caller passes
/// `env!("CARGO_TARGET_TMPDIR")`, named by the process and `name` so tests
/// running at once never share one.
///
/// # Panics
///
/// When the folder cannot be made: the test that asked for it fails.
#[must_use]
#[expect(
    clippy::panic,
    reason = "test support: a scratch folder that cannot be made fails the test that asked for it"
)]
pub fn scratch(tmp: &str, name: &str) -> PathBuf {
    let d = Path::new(tmp).join(format!("involve-{}-{name}", std::process::id()));
    // a leftover of an earlier process with the same id: start empty
    let _ = std::fs::remove_dir_all(&d);
    if let Err(e) = std::fs::create_dir_all(&d) {
        panic!("{}: {e}", d.display());
    }
    d
}

/// SHA-256 (moved to `involve-atomic` in rung V.5, where the viewer's
/// cache entries are verified with it; re-exported so the tests' paths stay).
pub use involve_atomic::sha256::{Sha256, sha256};

pub mod meshgen;
pub mod scalegen;
pub mod scenegen;
