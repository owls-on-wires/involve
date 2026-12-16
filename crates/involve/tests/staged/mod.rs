//! The measured runs' one copy of the binary (rung AL.5, the owner's
//! ruling on its first attempt), shared by `budgets.rs`' stages and
//! `scale.rs`' stress stages.  A test module rather than the testkit's:
//! AL.5's pass line keeps every file under `crates/*/src` as it was.

use std::path::{Path, PathBuf};

/// The one copy of the binary `bin` a measuring test process stages its
/// runs from (rung AL.5, the owner's ruling on AL.5's first attempt):
/// `/tmp/` + `prefix` + ten digits + `/involve`, the digits this process's
/// id times 1000 plus 999, so the folder's name has the length of the
/// stages' (`prefix`, then `pid * 1000 + k` for the stage `k < 999`).  The
/// caller makes it once, in a `OnceLock` its first stage fills, before any
/// stage exists, and each stage hard-links it: nothing is then open for
/// writing while the process spawns.
///
/// The race this closes (`budgets.rs`' `startup_to_the_first_frame_within_its_budget`,
/// "Text file busy" at AL.5's first gate, one run in five): each stage
/// copied the binary while the other tests' threads spawned their
/// processes; a child forked during a copy inherits the copy's write
/// descriptor until it execs (a descriptor closes on exec, not on fork),
/// and when the copying thread closed its copy and ran it before that
/// child's exec, the kernel refused to run a file open for writing
/// (ETXTBSY).
///
/// The folder outlives the process (nothing runs at a test process's
/// exit), so each call first removes the folders of this shape whose
/// process is gone (no `/proc/<pid>`): at most one per live test process
/// remains.
///
/// # Panics
///
/// When the folder cannot be made or the binary copied: the test that
/// asked for it fails, naming the path.
#[must_use]
#[allow(
    clippy::panic,
    reason = "test support: a staged binary that cannot be made fails the test that asked for it"
)]
pub fn staged_binary(bin: &Path, prefix: &str) -> PathBuf {
    let tmp = Path::new("/tmp");
    // the folders of earlier processes, gone: `prefix`, ten digits, the
    // last three 999
    for e in std::fs::read_dir(tmp).into_iter().flatten().flatten() {
        let name = e.file_name();
        let Some(digits) = name.to_str().and_then(|n| n.strip_prefix(prefix)) else {
            continue;
        };
        let Ok(n) = digits.parse::<u64>() else {
            continue;
        };
        if digits.len() == 10
            && n % 1000 == 999
            && !Path::new(&format!("/proc/{}", n / 1000)).exists()
        {
            let _ = std::fs::remove_dir_all(e.path());
        }
    }
    let n = u64::from(std::process::id()) * 1000 + 999;
    let dir = tmp.join(format!("{prefix}{:010}", n % 10_000_000_000));
    let _ = std::fs::remove_dir_all(&dir);
    if let Err(e) = std::fs::create_dir_all(&dir) {
        panic!(
            "{}: {e} (the measured runs are staged in /tmp)",
            dir.display()
        );
    }
    let to = dir.join("involve");
    if let Err(e) = std::fs::copy(bin, &to) {
        panic!("{} to {}: {e}", bin.display(), to.display());
    }
    to
}
