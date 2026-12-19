//! `tools/release.sh`'s last line (rung AM.18, 1.26.0's carried note): a
//! release is built twice and the two runs' logs compared, and 1.26.0's
//! second log ended at the script's `release: OUT` with no line saying
//! how its run ended (the first had one only because its caller wrote
//! it).  The script now writes `release.sh: exit N` as its last line
//! from an `EXIT` trap set before anything in it can fail, so every log
//! ends with it, with the status the run returned.  A whole release takes
//! minutes and the network for the app's packages, so the test runs the
//! script where it ends early (a ref that names no commit, twice: both
//! logs), and the trap itself on a clean and a failed end.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::process::{Command, Output};

fn script() -> String {
    let path = involve_testkit::repo_root().join("tools/release.sh");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

/// The words of the last line, for a status.
fn exit_line(code: i32) -> String {
    format!("release.sh: exit {code}")
}

/// stdout and stderr as one log, as `> log 2>&1` writes it (each stream's
/// order kept; the exit line is stdout's last).
fn log(o: &Output) -> String {
    format!("{}{}", text(&o.stderr), text(&o.stdout))
}

#[test]
fn both_runs_logs_end_with_the_exit_line() {
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "release-exit-line");
    let root = involve_testkit::repo_root();
    // a ref no repository has: `git rev-parse` refuses it (128) before the
    // archive, the app or a build
    let bad = "involve-v0.0.0-no-such-ref";
    let mut statuses = Vec::new();
    for run in ["a", "b"] {
        let o = Command::new("bash")
            .arg(root.join("tools/release.sh"))
            .arg(bad)
            .arg(dir.join(run))
            .output()
            .expect("bash runs");
        let code = o.status.code().expect("an exit status, not a signal");
        let last = text(&o.stdout).lines().last().unwrap_or("").to_string();
        println!("run {run}: status {code}, last line {last:?}");
        assert_ne!(code, 0, "run {run}: {bad} is refused\n{}", log(&o));
        assert_eq!(last, exit_line(code), "run {run}'s log:\n{}", log(&o));
        // nothing was made: the refusal comes before OUT and the work folder
        assert!(!dir.join(run).exists(), "run {run} made its OUT");
        statuses.push(code);
    }
    assert_eq!(statuses[0], statuses[1], "the two runs end alike");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_trap_writes_the_runs_own_status_on_a_clean_and_a_failed_end() {
    let s = script();
    let lines: Vec<&str> = s.lines().collect();
    let at = |pred: &dyn Fn(&str) -> bool| lines.iter().position(|l| pred(l.trim_start()));
    // the handler: from its name to its closing brace, writing the line
    let from = at(&|l| l.starts_with("on_exit() {")).expect("the exit handler, on_exit");
    let to = from
        + lines[from..]
            .iter()
            .position(|l| *l == "}")
            .expect("on_exit's closing brace");
    let handler = lines[from..=to].join("\n");
    assert!(
        handler.contains("echo \"release.sh: exit $code\""),
        "{handler}"
    );
    let trap = at(&|l| l == "trap on_exit EXIT").expect("trap on_exit EXIT");
    // set before the first command that can fail: after `set -e`'s line,
    // the work folder's empty name and the handler, before any git, cd or
    // mktemp
    let set = at(&|l| l.starts_with("set -euo pipefail")).expect("set -euo pipefail");
    let work = at(&|l| l == "work=\"\"").expect("the work folder's empty name");
    let first = at(&|l| {
        !l.starts_with('#') && (l.contains("git ") || l.contains("mktemp") || l.contains("cd "))
    })
    .expect("a command");
    assert!(
        set < work && work < from && to < trap && trap < first,
        "set -e (line {}), work (line {}), on_exit (lines {} to {}), the trap (line {}), then \
         the first command that can fail (line {}: {})",
        set + 1,
        work + 1,
        from + 1,
        to + 1,
        trap + 1,
        first + 1,
        lines[first]
    );
    // the handler and its trap, on the script's own shell options, at a
    // clean end and at failed ones: its line, and the status kept
    for (end, want) in [("true", 0), ("false", 1), ("exit 3", 3)] {
        let body = format!(
            "{}\n{}\n{handler}\n{}\n{end}\n",
            lines[set], lines[work], lines[trap]
        );
        let o = Command::new("bash")
            .arg("-c")
            .arg(&body)
            .output()
            .expect("bash runs");
        assert_eq!(o.status.code(), Some(want), "{body}\n{}", log(&o));
        assert_eq!(
            text(&o.stdout).lines().last(),
            Some(exit_line(want).as_str()),
            "{body}"
        );
    }
}
