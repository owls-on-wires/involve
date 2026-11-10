//! Involve's command line: `involve run`, `check`, `serve` and `version`
//! (RUST-GOAL.md, "Boundary": the CLI).
//!
//! ```text
//! involve run scene.json --out DIR [--duration S] [--no-check]   (rungs R.3 - R.6)
//! involve check scene.json [--out DIR]                            (rung R.5)
//! involve serve [--port P] [--root DIR ...] [--cache DIR] [--host H]   (rung R.7)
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
/// Exit status of a scene the start checks refuse (`involve.run`'s 2).
pub const EXIT_REFUSED: i32 = 2;

const USAGE: &str = "\
Involve: a mechanism simulator for makers (tendon mode).

usage:
  involve run scene.json --out DIR [--duration S] [--no-check]
  involve check scene.json [--out DIR]
  involve serve [--port P] [--root DIR ...] [--cache DIR] [--host H]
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
        "check" => check_cmd(&args[1..], out, err),
        "serve" => serve_cmd(&args[1..], out, err),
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

/// The title a run's summary.md carries (`run.run`'s `name`, or
/// `run_tendon`'s with `tendon`): the scene file's base name.
fn title(scene: &str, tendon: bool) -> String {
    let base = std::path::Path::new(scene).file_name().map(|f| f.to_string_lossy().into_owned());
    format!("Involve {}run: {}", if tendon { "tendon " } else { "" }, base.unwrap_or_else(|| "scene".into()))
}

/// Each event as `involve.run` prints a refusal's on stderr: the monitor,
/// the cable and the body, the values.
fn print_events(err: &mut dyn Write, events: &[involve_monitors::Event]) {
    for e in events {
        let _ = writeln!(
            err,
            "{}: {} / {}: {}",
            e.monitor,
            e.cable.as_deref().unwrap_or("None"),
            e.body.as_deref().unwrap_or("None"),
            e.values()
        );
    }
}

/// The start checks on `sc` (`check.start_checks`): Ok(None) when it may
/// start; Ok(Some(events)) when refused, the refusal written into `dir`
/// (events.csv, summary.md: `check.write_refusal`) when one is given;
/// Err(status) when the checks could not be made.
fn checks(
    sc: &involve_scene::Scene,
    scene: &str,
    dir: Option<&std::path::Path>,
    cmd: &str,
    err: &mut dyn Write,
) -> Result<Option<Vec<involve_monitors::Event>>, i32> {
    match involve_monitors::start_checks(sc) {
        Err(e) => {
            let _ = writeln!(err, "involve {cmd}: {e}");
            Err(1)
        }
        Ok(None) => Ok(None),
        Ok(Some((events, _))) => {
            if let Some(dir) = dir {
                let notes = vec![format!("scene: {}", scene_path(sc))];
                if let Err(e) = involve_output::events::write_refusal(&events, dir, &title(scene, false), &notes) {
                    let _ = writeln!(err, "involve {cmd}: {}: {e}", dir.display());
                    return Err(1);
                }
            }
            print_events(err, &events);
            Ok(Some(events))
        }
    }
}

/// The scene's path as Python prints `sc.path` (as given; None without
/// one).
fn scene_path(sc: &involve_scene::Scene) -> String {
    sc.path.as_ref().map_or_else(|| "None".into(), |p| p.to_string_lossy().into_owned())
}

/// `involve run scene.json --out DIR [--duration S] [--no-check]`: the
/// tendon mode's run into DIR (`python3 -m involve.run`, its dispatch to
/// `run_tendon`).  The start checks first (`path_invalid`,
/// `guides_on_mesh`; `--no-check` skips them): any event and the run
/// refuses to start, DIR getting events.csv and summary.md naming each
/// (exit 2).  Then the run, the route monitors checked at every output
/// frame, and DIR gets trajectory.npz, tendon.npz, events.csv and
/// summary.md.  Exit 0 ran, 1 the scene could not be read, checked or run,
/// or the run stopped (its frames written first), 2 refused to start, 64 a
/// usage error.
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
    let t0 = std::time::Instant::now();
    let sc = match involve_scene::Scene::load(&scene) {
        Ok(sc) => sc,
        Err(e) => {
            let _ = writeln!(err, "involve run: {e}");
            return 1;
        }
    };
    let dir = std::path::PathBuf::from(dir);
    if let Err(e) = std::fs::create_dir_all(&dir) {
        let _ = writeln!(err, "involve run: {}: {e}", dir.display());
        return 1;
    }
    if !no_check {
        match checks(&sc, &scene, Some(&dir), "run", err) {
            Err(code) => return code,
            Ok(Some(_)) => {
                let _ = writeln!(err, "refused to start; see {}", dir.join("summary.md").display());
                return EXIT_REFUSED;
            }
            Ok(None) => {}
        }
    }
    if sc.tendons.is_none() {
        let _ = writeln!(
            err,
            "involve run: {scene} has no tendons section: the particle solver is phase R.P (not ported); \
             the Python engine runs it"
        );
        return 1;
    }
    let mut mon = match involve_monitors::RouteMonitor::new(&sc) {
        Ok(m) => m,
        Err(e) => {
            let _ = writeln!(err, "involve run: {e}");
            return 1;
        }
    };
    let interval = sc.tendons.as_ref().map_or(0.0, |t| t.settings.route_interval);
    let run = match involve_tendon::run_with(&sc, duration, None, &mut |sol, last| {
        mon.check(sol, interval, last);
    }) {
        Ok(r) => r,
        Err(e) => {
            let _ = writeln!(err, "involve run: {e}");
            return 1;
        }
    };
    let paths = [dir.join("trajectory.npz"), dir.join("tendon.npz"), dir.join("events.csv"), dir.join("summary.md")];
    let written = involve_output::trajectory::write_trajectory_npz(&paths[0], &run)
        .and_then(|_| involve_output::tendon::write_tendon_npz(&paths[1], &run));
    let wall = t0.elapsed().as_secs_f64();
    let route = involve_output::tendon::RouteNotes { checks: mon.route_checks, cpu: mon.cpu, worst: &mon.worst };
    let notes = involve_output::tendon::run_notes(&run, &route, wall);
    let written = written
        .and_then(|_| involve_output::events::write_events_csv(&mon.events, &paths[2]))
        .and_then(|_| involve_output::events::write_summary(&mon.events, &paths[3], &title(&scene, true), &notes));
    if let Err(e) = written {
        let _ = writeln!(err, "involve run: {}: {e}", dir.display());
        return 1;
    }
    let c = run.solver.counters;
    if let Some(e) = &run.error {
        let _ = writeln!(err, "involve run: stopped at t = {:.6} s: {e}", run.solver.t);
        return 1;
    }
    let _ = writeln!(
        out,
        "{} frames, {} events, {} steps ({} halved, {} Newton iterations, {} least-norm directions), {wall:.2} s -> {}",
        run.traj.len(),
        mon.events.len(),
        c.steps,
        c.halvings,
        c.newton_iters,
        c.least_norm,
        paths[0].display()
    );
    0
}

/// `involve check scene.json [--out DIR]`: the start checks alone
/// (`check.start_checks`: `path_invalid`, then `guides_on_mesh`), as
/// `involve run` makes them before a start.  Each event is printed on
/// stderr; with `--out`, a refusal's events.csv and summary.md are written
/// into DIR as `involve run` leaves them.  Exit 0 the scene may start, 1 it
/// could not be read or checked, 2 refused, 64 a usage error.
fn check_cmd(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let usage = |err: &mut dyn Write, msg: &str| {
        let _ = writeln!(err, "involve check: {msg}\nusage: involve check scene.json [--out DIR]");
        EXIT_USAGE
    };
    let (mut scene, mut dir) = (None, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--out" => match it.next() {
                Some(d) => dir = Some(std::path::PathBuf::from(d)),
                None => return usage(err, "--out needs a folder"),
            },
            s if s.starts_with('-') => return usage(err, &format!("unknown option {s:?}")),
            s => {
                if scene.is_some() {
                    return usage(err, &format!("one scene, got a second: {s:?}"));
                }
                scene = Some(s.to_string());
            }
        }
    }
    let Some(scene) = scene else { return usage(err, "a scene") };
    let sc = match involve_scene::Scene::load(&scene) {
        Ok(sc) => sc,
        Err(e) => {
            let _ = writeln!(err, "involve check: {e}");
            return 1;
        }
    };
    match checks(&sc, &scene, dir.as_deref(), "check", err) {
        Err(code) => code,
        Ok(Some(events)) => {
            let _ = writeln!(err, "refused to start: {} event(s)", events.len());
            EXIT_REFUSED
        }
        Ok(None) => {
            let _ = writeln!(out, "{scene}: the start checks pass (path_invalid, guides_on_mesh)");
            0
        }
    }
}

/// `involve serve`: the viewer's server (`involve-py/ui/serve.py`) on a
/// loopback address, over the roots given (default: the working
/// directory; the Python server's defaults are this workspace's folders,
/// which a design-blind binary does not know).  `--cache DIR` keeps the run
/// index and decimated meshes on disk across restarts (in memory only
/// without it).  The port defaults to `INVOLVE_UI_PORT` or 8790, as
/// serve.py's does.  Serves until killed.
fn serve_cmd(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let usage = |err: &mut dyn Write, msg: &str| {
        let _ = writeln!(
            err,
            "involve serve: {msg}\nusage: involve serve [--port P] [--root DIR ...] [--cache DIR] [--host H]"
        );
        EXIT_USAGE
    };
    let mut port: Option<u16> = None;
    let mut host = "127.0.0.1".to_string();
    let mut roots: Vec<std::path::PathBuf> = Vec::new();
    let mut cache: Option<std::path::PathBuf> = None;
    let mut i = 0;
    while i < args.len() {
        let flag = args[i].as_str();
        let Some(val) = args.get(i + 1) else {
            return usage(err, &format!("{flag} needs a value"));
        };
        match flag {
            "--port" => match val.parse::<u16>() {
                Ok(p) => port = Some(p),
                Err(_) => return usage(err, &format!("--port {val:?} is not a port number")),
            },
            "--host" => host = val.clone(),
            "--root" => roots.push(val.into()),
            "--cache" => cache = Some(val.into()),
            _ => return usage(err, &format!("unknown argument {flag:?}")),
        }
        i += 2;
    }
    let port = match port {
        Some(p) => p,
        None => match std::env::var("INVOLVE_UI_PORT") {
            Ok(v) => match v.parse::<u16>() {
                Ok(p) => p,
                Err(_) => return usage(err, &format!("INVOLVE_UI_PORT={v:?} is not a port number")),
            },
            Err(_) => involve_viewer::server::DEFAULT_PORT,
        },
    };
    if roots.is_empty() {
        roots.push(".".into());
    }
    if !involve_viewer::server::loopback(&host) {
        return usage(err, &format!("--host {host}: the server has no authentication and binds loopback only"));
    }
    let server = match involve_viewer::server::Server::bind(&host, port, &roots, cache) {
        Ok(s) => s,
        Err(e) => {
            let _ = writeln!(err, "involve serve: {e}");
            return 1;
        }
    };
    let shown: Vec<String> = roots.iter().map(|r| r.display().to_string()).collect();
    let app = if involve_viewer::assets::built() { "" } else { " [the web app is not built: a placeholder at /]" };
    let _ = writeln!(out, "Involve UI: http://{host}:{}/  (roots: {}){app}", server.port, shown.join(", "));
    let _ = out.flush();
    server.run();
    0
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
    fn run_and_check_usage() {
        assert_eq!(run(&["run", "--out"]).0, EXIT_USAGE);
        assert_eq!(run(&["run", "a.json", "b.json", "--out", "d"]).0, EXIT_USAGE);
        assert_eq!(run(&["run", "a.json", "--out", "d", "--duration", "x"]).0, EXIT_USAGE);
        assert_eq!(run(&["check"]).0, EXIT_USAGE);
        assert_eq!(run(&["check", "a.json", "--frob"]).0, EXIT_USAGE);
        let (code, _, err) = run(&["check", "/nonexistent-involve-test/scene.json"]);
        assert_eq!(code, 1, "{err}");
    }

    #[test]
    fn serve_usage() {
        assert_eq!(run(&["serve", "--port"]).0, EXIT_USAGE);
        assert_eq!(run(&["serve", "--port", "x"]).0, EXIT_USAGE);
        assert_eq!(run(&["serve", "--frob", "1"]).0, EXIT_USAGE);
        let (code, _, err) = run(&["serve", "--host", "0.0.0.0", "--port", "0"]);
        assert_eq!(code, EXIT_USAGE);
        assert!(err.contains("loopback only"), "{err}");
    }
}
