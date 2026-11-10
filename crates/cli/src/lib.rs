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
        "run" => run_cmd(&args[1..], out, err),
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

/// `involve run scene.json --out DIR [--duration S] [--no-check]`: the
/// tendon mode's run into DIR (`python3 -m involve.run`'s dispatch to
/// `run_tendon`).  Rung R.3 writes tendon.npz and summary.md; the start
/// checks (`path_invalid`, `guides_on_mesh`), the route monitors,
/// events.csv and trajectory.npz are rung R.5's, so until then a run needs
/// `--no-check` - said, not skipped silently.  Exit 0 ran, 1 the scene
/// could not be read or run or the run stopped (its frames written first),
/// 64 a usage error.
fn run_cmd(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let usage = |err: &mut dyn Write, msg: &str| {
        let _ =
            writeln!(err, "involve run: {msg}\nusage: involve run scene.json --out DIR [--duration S] [--no-check]");
        EXIT_USAGE
    };
    let (mut scene, mut dir, mut duration, mut no_check) = (None, None, None, false);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--out" => match it.next() {
                Some(d) => dir = Some(d.clone()),
                None => return usage(err, "--out needs a folder"),
            },
            "--duration" => match it.next().map(|d| d.parse::<f64>()) {
                Some(Ok(d)) if d.is_finite() && d >= 0.0 => duration = Some(d),
                _ => return usage(err, "--duration needs a time in seconds"),
            },
            "--no-check" => no_check = true,
            s if s.starts_with('-') => return usage(err, &format!("unknown option {s:?}")),
            s => {
                if scene.is_some() {
                    return usage(err, &format!("one scene, got a second: {s:?}"));
                }
                scene = Some(s.to_string());
            }
        }
    }
    let (Some(scene), Some(dir)) = (scene, dir) else { return usage(err, "a scene and --out DIR") };
    if !no_check {
        let _ = writeln!(
            err,
            "involve run: the start checks (path_invalid, guides_on_mesh) are not in this build yet (rung R.5 of \
             involve-py/RUST-GOAL.md); run with --no-check to start without them, or check with the Python \
             engine: cd involve-py && python3 -m involve.run {scene} --out DIR"
        );
        return EXIT_NOT_BUILT;
    }
    let t0 = std::time::Instant::now();
    let sc = match involve_scene::Scene::load(&scene) {
        Ok(sc) => sc,
        Err(e) => {
            let _ = writeln!(err, "involve run: {e}");
            return 1;
        }
    };
    if sc.tendons.is_none() {
        let _ = writeln!(
            err,
            "involve run: {scene} has no tendons section: the particle solver is phase R.P (not ported); \
             the Python engine runs it"
        );
        return 1;
    }
    let dir = std::path::PathBuf::from(dir);
    if let Err(e) = std::fs::create_dir_all(&dir) {
        let _ = writeln!(err, "involve run: {}: {e}", dir.display());
        return 1;
    }
    let run = match involve_tendon::run(&sc, duration, None) {
        Ok(r) => r,
        Err(e) => {
            let _ = writeln!(err, "involve run: {e}");
            return 1;
        }
    };
    let base = std::path::Path::new(&scene).file_name().map(|f| f.to_string_lossy().into_owned());
    let title = format!("Involve tendon run: {}", base.unwrap_or_else(|| "scene".into()));
    let tendon = dir.join("tendon.npz");
    if let Err(e) = involve_output::tendon::write_tendon_npz(&tendon, &run) {
        let _ = writeln!(err, "involve run: {}: {e}", tendon.display());
        return 1;
    }
    let wall = t0.elapsed().as_secs_f64();
    if let Err(e) = involve_output::tendon::write_summary(&dir.join("summary.md"), &title, &run, wall) {
        let _ = writeln!(err, "involve run: summary.md: {e}");
        return 1;
    }
    let c = run.solver.counters;
    if let Some(e) = &run.error {
        let _ = writeln!(err, "involve run: stopped at t = {:.6} s: {e}", run.solver.t);
        return 1;
    }
    let _ = writeln!(
        out,
        "{} frames, {} steps ({} halved, {} Newton iterations), {wall:.2} s -> {}",
        run.frames.len(),
        c.steps,
        c.halvings,
        c.newton_iters,
        tendon.display()
    );
    0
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
    fn run_needs_no_check_until_r5() {
        let (code, _, err) = run(&["run", "x.json", "--out", "/nonexistent-involve-test"]);
        assert_eq!(code, EXIT_NOT_BUILT);
        assert!(err.contains("R.5") && err.contains("--no-check"), "{err}");
        assert_eq!(run(&["run", "--out"]).0, EXIT_USAGE);
        assert_eq!(run(&["run", "a.json", "b.json", "--out", "d"]).0, EXIT_USAGE);
        assert_eq!(run(&["run", "a.json", "--out", "d", "--duration", "x"]).0, EXIT_USAGE);
    }

    #[test]
    fn unbuilt_commands_say_which_rung() {
        for (cmd, rung) in [("check", "R.5"), ("serve", "R.7")] {
            let (code, _, err) = run(&[cmd]);
            assert_eq!(code, EXIT_NOT_BUILT);
            assert!(err.contains(rung), "{err}");
        }
    }
}
