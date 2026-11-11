//! What Involve's tests share: where the reference set is, where the
//! committed smoke subset is, and the one rule for a test that needs the
//! reference set when it is not there.
//!
//! The reference set (`reference/` at the repository's root, git-ignored;
//! GOAL.md, "The golden set") holds the frozen outputs phase R was accepted
//! against (`T1`, `T2`, `L5`, `V`) and the oracle dumps the tests compare
//! with (`oracles/scene`, `geom`, `check`, `lu`, and the scenes and meshes
//! they were made from under `oracles/sources`).  `tests/reference_manifest.json`
//! (committed) lists every file's size and sha256;
//! `crates/involve/tests/reference_set.rs` and `tools/check_reference.sh`
//! refuse a folder that does not match it.
//!
//! Two tiers.  The fast tier is `cargo test` without the folder: a test that
//! needs it prints `SKIPPED` and passes, and the smoke subset under
//! `tests/smoke/` (committed, kilobytes) still checks the binary's outputs
//! for bit equality.  The full tier is `cargo test` with the folder present,
//! and `INVOLVE_REQUIRE_REFERENCE=1` turns a missing folder into a failure
//! (the gate and CI's scheduled job set it, so a mistyped path can never
//! pass by skipping).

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

/// The reference set's root, or `None` when it is not there (the fast
/// tier: the caller returns, and the test passes having printed
/// `SKIPPED`).  With `INVOLVE_REQUIRE_REFERENCE` set a missing folder
/// panics instead.  `what` names the test's need in the message.
///
/// # Panics
///
/// With `INVOLVE_REQUIRE_REFERENCE` set and no reference set: the tier
/// that needs it must not pass by skipping.
#[must_use]
pub fn reference(what: &str) -> Option<PathBuf> {
    let root = reference_dir();
    if root.join("T1").is_dir() {
        return Some(root);
    }
    let msg = format!(
        "no reference set at {} for {what}: fetch it (tools/pack_reference.sh says how the release asset \
         is made; README.md, 'Testing') or set INVOLVE_REFERENCE",
        root.display()
    );
    assert!(
        std::env::var_os("INVOLVE_REQUIRE_REFERENCE").is_none(),
        "{msg} (INVOLVE_REQUIRE_REFERENCE is set)"
    );
    println!("SKIPPED: {msg}");
    None
}

/// `tests/reference_manifest.json`: every file of the reference set with
/// its size and sha256, the content digests and the set's provenance.
#[must_use]
pub fn manifest_path() -> PathBuf {
    repo_root().join("tests/reference_manifest.json")
}

/// `tests/smoke/`: the committed smoke subset (T1 and T2 runs with the
/// reference's outputs, kilobytes each), checked without `reference/`.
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
