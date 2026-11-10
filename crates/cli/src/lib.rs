//! Involve's command line: `involve run`, `check`, `serve` and `version`
//! (RUST-GOAL.md, "Boundary": the CLI).
//!
//! ```text
//! involve run scene.json --out DIR [--duration S] [--no-check]   (rungs R.3 - R.6)
//! involve check scene.json                                        (rung R.5)
//! involve serve [--port P] [--root DIR ...]                       (rung R.7)
//! involve version                                                 (rung R.0)
//! ```
//!
//! The arguments are parsed here by hand: four commands and a handful of
//! flags do not need a parser crate, and every crate the binary links is one
//! RUST-GOAL.md's table names.  Exit statuses follow the Python runner's
//! where it has one (`involve-py/involve/run.py`: 0 ran, 1 the run failed,
//! 2 refused to start); a usage error is 64 (`EX_USAGE`), so it never reads
//! as a refusal.

use std::io::Write;

pub mod gpu;

/// The version of this binary (the workspace's `version`).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// The git commit the binary was built from (12 hex digits), or "unknown".
pub const COMMIT: &str = env!("INVOLVE_GIT_COMMIT");
/// The target triple the binary was built for.
pub const TARGET: &str = env!("INVOLVE_TARGET");

/// Exit status of a usage error (sysexits.h's `EX_USAGE`).
pub const EXIT_USAGE: i32 = 64;
/// Exit status of a command this build does not have yet.
pub const EXIT_NOT_BUILT: i32 = 1;

const USAGE: &str = "\
Involve: a mechanism simulator for makers (tendon mode).

usage:
  involve run scene.json --out DIR [--duration S] [--no-check]
  involve check scene.json
  involve serve [--port P] [--root DIR ...]
  involve version

The specification is involve-py/RUST-GOAL.md; the Python engine in
involve-py is the reference these commands reproduce.
";

/// Runs the command line `args` (without the program name), writing to
/// `out` and `err`; returns the process's exit status.
pub fn main_with(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let Some(cmd) = args.first() else {
        let _ = write!(err, "{USAGE}");
        return EXIT_USAGE;
    };
    match cmd.as_str() {
        "version" | "--version" | "-V" => {
            if args.len() > 1 {
                let _ = writeln!(err, "involve version: no arguments expected, got {:?}", &args[1..]);
                return EXIT_USAGE;
            }
            let _ = write!(out, "{}", version_text(&gpu::probe()));
            0
        }
        "help" | "--help" | "-h" => {
            let _ = write!(out, "{USAGE}");
            0
        }
        "run" => not_built(err, "run", "R.3 - R.6"),
        "check" => not_built(err, "check", "R.5"),
        "serve" => not_built(err, "serve", "R.7"),
        other => {
            let _ = writeln!(err, "involve: unknown command {other:?}\n");
            let _ = write!(err, "{USAGE}");
            EXIT_USAGE
        }
    }
}

/// What `involve version` prints, given the GPU probe's result.
pub fn version_text(probe: &gpu::Probe) -> String {
    format!("involve {VERSION}\ncommit {COMMIT}\ntarget {TARGET}\ngpu: {}\n", probe.line())
}

fn not_built(err: &mut dyn Write, cmd: &str, rung: &str) -> i32 {
    let _ = writeln!(
        err,
        "involve {cmd}: not in this build yet (rung {rung} of involve-py/RUST-GOAL.md); \
         the Python engine runs it: cd involve-py && python3 -m involve.run ..."
    );
    EXIT_NOT_BUILT
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(args: &[&str]) -> (i32, String, String) {
        let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        let (mut o, mut e) = (Vec::new(), Vec::new());
        let code = main_with(&args, &mut o, &mut e);
        (code, String::from_utf8(o).unwrap(), String::from_utf8(e).unwrap())
    }

    #[test]
    fn version_text_names_version_commit_target_and_gpu() {
        let t = version_text(&gpu::Probe::None { reason: "test".into() });
        let lines: Vec<&str> = t.lines().collect();
        assert_eq!(lines[0], format!("involve {VERSION}"));
        assert_eq!(lines[1], format!("commit {COMMIT}"));
        assert_eq!(lines[2], format!("target {TARGET}"));
        assert_eq!(lines[3], "gpu: none, CPU (test)");
        assert!(COMMIT == "unknown" || COMMIT.chars().all(|c| c.is_ascii_hexdigit()), "{COMMIT}");
    }

    #[test]
    fn usage_errors_are_not_refusals() {
        assert_eq!(run(&[]).0, EXIT_USAGE);
        assert_eq!(run(&["frobnicate"]).0, EXIT_USAGE);
        assert_eq!(run(&["version", "extra"]).0, EXIT_USAGE);
        let (code, out, _) = run(&["help"]);
        assert_eq!(code, 0);
        assert!(out.contains("involve run scene.json --out DIR"));
    }

    #[test]
    fn unbuilt_commands_say_which_rung() {
        for (cmd, rung) in [("run", "R.3"), ("check", "R.5"), ("serve", "R.7")] {
            let (code, _, err) = run(&[cmd]);
            assert_eq!(code, EXIT_NOT_BUILT);
            assert!(err.contains(rung), "{err}");
        }
    }
}
