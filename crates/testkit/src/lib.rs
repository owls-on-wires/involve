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
//! unit tests, the format fixtures, the smoke subset under `tests/golden/smoke/`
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

/// `tests/golden/`: the golden runs' scenes and meshes (`involve_golden`'s
/// `golden_dir` is this one).
#[must_use]
pub fn golden_dir() -> PathBuf {
    repo_root().join("tests/golden")
}

/// `tests/golden/smoke/`: the committed smoke subset's frozen outputs (T1
/// and T2 runs, the binary's own four files a run, written by
/// `regen-golden`), checked without `reference/`.  Since rung AN.1 (2.0.0's
/// item 1) a run here keeps no copy of its scene: it is the golden run of
/// the same name (`tests/golden/<set>/<run>/`), and since rung AN.3 the one
/// run with no golden twin reads its docs example ([`smoke_scene`]).  A test that
/// wants a run's folder as the binary left it (scene, meshes and outputs
/// together) takes [`smoke_tree`].
#[must_use]
pub fn smoke_dir() -> PathBuf {
    golden_dir().join("smoke")
}

/// The smoke subset's runs, `<set>/<run>` (`T1/hang_down`), sorted: every
/// folder under [`smoke_dir`]'s `T1/` and `T2/`.
///
/// # Panics
///
/// When a set's folder cannot be read: the test that asked fails.
#[must_use]
#[expect(
    clippy::panic,
    reason = "test support: an unreadable smoke folder fails the test that asked for it"
)]
pub fn smoke_runs() -> Vec<String> {
    let mut out = Vec::new();
    for set in ["T1", "T2"] {
        let dir = smoke_dir().join(set);
        let rd = std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
        for e in rd.flatten() {
            if e.path().is_dir() {
                out.push(format!("{set}/{}", e.file_name().to_string_lossy()));
            }
        }
    }
    out.sort();
    out
}

/// The smoke runs whose scene is a docs example, `(run, folder)` (rung
/// AN.3, 2.0.0's item 1): the golden index's rows that point outside
/// `tests/golden/`.  `T1/spring` has no golden twin (no golden scene has a
/// spring), and its scene was a second, written-form copy of
/// `docs/examples/10-spring`'s; the copy went, and the run reads the docs
/// example, staged at its old relative path (`T1/spring/scene.json`) so its
/// frozen outputs' `- scene:` line and npz `scene` field do not move
/// (`regen-golden --dry-run`: 0 of 32).
pub const SMOKE_DOCS_SCENES: &[(&str, &str)] = &[("T1/spring", "docs/examples/10-spring")];

/// The docs example a smoke run's scene is ([`SMOKE_DOCS_SCENES`]), or
/// `None` for a run whose scene is the golden run's of its name.
#[must_use]
pub fn smoke_docs_example(run: &str) -> Option<PathBuf> {
    SMOKE_DOCS_SCENES
        .iter()
        .find(|(r, _)| *r == run)
        .map(|(_, d)| repo_root().join(d))
}

/// A smoke run's scene file: its docs example's ([`SMOKE_DOCS_SCENES`]),
/// else the golden run's of its name (`tests/golden/<set>/<run>/`, rung
/// AN.1).  Either way the binary is given the run's relative path
/// (`T1/hang_down/scene.json`) from a root ([`smoke_tree`], `regen-golden`).
///
/// # Panics
///
/// When the run has neither: a smoke run's scene is never silently absent.
#[must_use]
pub fn smoke_scene(run: &str) -> PathBuf {
    let p = smoke_docs_example(run).map_or_else(
        || golden_dir().join(run).join("scene.json"),
        |d| d.join("scene.json"),
    );
    assert!(
        p.is_file(),
        "the smoke run {run} has no scene: {} is not a file (a smoke run's scene is the \
         golden run's of its name or a docs example SMOKE_DOCS_SCENES names)",
        p.display()
    );
    p
}

/// The smoke subset as run folders (rung AN.1): `<tmp>/involve-<pid>-smoke/
/// <set>/<run>/` holding the run's scene and meshes and its four frozen
/// outputs, and `<set>/meshes/` where the golden set has one (T2's scenes
/// name `../meshes/`): the layout the smoke folder had before its scene copies
/// went.  The viewer finds a run's scene beside its trajectory and only
/// under the roots it serves, so a test that serves smoke runs or copies a
/// whole run needs the two halves in one folder.  Built once a process,
/// each file hard-linked from the committed one (copied where a link
/// cannot be made); a test never writes into it, as it never wrote into
/// the committed folder.
///
/// # Panics
///
/// When the folder cannot be made or a file linked or copied.
#[must_use]
#[expect(
    clippy::panic,
    reason = "test support: a smoke tree that cannot be made fails the test that asked for it"
)]
pub fn smoke_tree(tmp: &str) -> PathBuf {
    static TREE: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    TREE.get_or_init(|| {
        let root = scratch(tmp, "smoke");
        let place = |from: &Path, to: &Path| {
            if let Err(e) = std::fs::create_dir_all(to) {
                panic!("{}: {e}", to.display());
            }
            let rd = std::fs::read_dir(from).unwrap_or_else(|e| panic!("{}: {e}", from.display()));
            for e in rd.flatten() {
                let (src, dst) = (e.path(), to.join(e.file_name()));
                if src.is_file()
                    && std::fs::hard_link(&src, &dst).is_err()
                    && let Err(e) = std::fs::copy(&src, &dst)
                {
                    panic!("{} -> {}: {e}", src.display(), dst.display());
                }
            }
        };
        for run in smoke_runs() {
            // the run's scene: the golden run's folder (scene and meshes),
            // or a docs example's scene.json alone (rung AN.3: the one such
            // run, T1/spring, has no mesh), then its frozen outputs
            let scene = smoke_scene(&run);
            match smoke_docs_example(&run) {
                Some(_) => {
                    let dst = root.join(&run);
                    if let Err(e) = std::fs::create_dir_all(&dst)
                        .and_then(|()| std::fs::copy(&scene, dst.join("scene.json")))
                    {
                        panic!("{} -> {}: {e}", scene.display(), dst.display());
                    }
                }
                None => place(&golden_dir().join(&run), &root.join(&run)),
            }
            place(&smoke_dir().join(&run), &root.join(&run));
            if let Some(set) = run.split('/').next() {
                let meshes = golden_dir().join(set).join("meshes");
                if meshes.is_dir() && !root.join(set).join("meshes").is_dir() {
                    place(&meshes, &root.join(set).join("meshes"));
                }
            }
        }
        root
    })
    .clone()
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
