//! The measured runs' one copy of the binary (rung AL.5, the owner's
//! ruling on its first attempt), shared by `budgets.rs`' stages and
//! `scale.rs`' stress stages.  A test module rather than the testkit's:
//! AL.5's pass line keeps every file under `crates/*/src` as it was.

use std::path::{Path, PathBuf};

/// The one copy of the binary `bin` a measuring test process stages its
/// runs from (rung AL.5, the owner's ruling on AL.5's first attempt):
/// `/tmp/` + `prefix` + ten digits + `/involve`, the digits this process's
/// id times 1000 plus 999, so the folder's name has the length of the
/// stages' (`prefix` and ten digits, none of a stage's ending in 999).  The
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
/// A `/tmp` mounted `noexec` is refused here, by name (rung AL.13; AL.2's
/// verifier's note 6): every measured run executes its stage's link to
/// this copy, which such a mount refuses at the exec ("Permission denied"
/// from valgrind or the spawn, naming `./involve` and not the mount).  So
/// the mount's options are read from `/proc/self/mountinfo` first and the
/// refusal names the mount, its options and the reason.
///
/// # Panics
///
/// When `/tmp` is mounted `noexec` (or `/proc/self/mountinfo` cannot be
/// read to say), or the folder cannot be made or the binary copied: the
/// test that asked for it fails, naming the mount or the path.
#[must_use]
#[allow(
    clippy::panic,
    reason = "test support: a staged binary that cannot be made fails the test that asked for it"
)]
pub fn staged_binary(bin: &Path, prefix: &str) -> PathBuf {
    let tmp = Path::new("/tmp");
    let mountinfo = std::fs::read_to_string("/proc/self/mountinfo").unwrap_or_else(|e| {
        panic!("/proc/self/mountinfo: {e} (read to know whether /tmp is mounted noexec)")
    });
    if let Some((mount, options)) = noexec_mount(&mountinfo, tmp) {
        panic!(
            "/tmp is mounted noexec (the mount {mount}, options {options}): the measured runs \
             execute their staged binary from /tmp, which the kernel refuses there; run them \
             on a host whose /tmp allows exec"
        );
    }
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

/// The mount holding `path` (the longest mount point that is `path` or an
/// ancestor of it, the last listed of that point, which is the one on
/// top), as `(mount point, its options)`, when its per-mount options
/// (`/proc/self/mountinfo`'s sixth field) hold `noexec`; `None` when they
/// do not (rung AL.13).  `path` is taken as written: `/tmp`, which the
/// stages name, is no link.
fn noexec_mount<'a>(mountinfo: &'a str, path: &Path) -> Option<(&'a str, &'a str)> {
    let mut best: Option<(&str, &str)> = None;
    for line in mountinfo.lines() {
        let mut fields = line.split(' ');
        let (Some(point), Some(options)) = (fields.nth(4), fields.next()) else {
            continue;
        };
        // a mount point with a space is written with `\040`: such a point
        // is no ancestor of /tmp, and is compared as written
        if path.starts_with(point) && best.is_none_or(|(b, _)| point.len() >= b.len()) {
            best = Some((point, options));
        }
    }
    best.filter(|(_, options)| options.split(',').any(|o| o == "noexec"))
}
