//! Involve's command line: `involve run`, `check`, `serve` and `version`
//! (phase R's plan, 0.2.0, "Boundary": the CLI).
//!
//! ```text
//! involve run scene.json --out DIR [--duration S] [--no-check]   (rungs R.3 - R.6)
//! involve run a.json b.json ... --out DIR [--jobs N] [...]       (rung R.8: runs side by side)
//! involve check scene.json [--out DIR]                            (rung R.5)
//! involve serve [--port P] [--root DIR|FILE ...] [--cache DIR] [--host H] [--decimate-jobs N]   (rung R.7; files: V.1; bounds: V.5)
//! involve version                                                 (rung R.0)
//! involve pack SCENE_DIR_OR_JSON -o x.iscene|x.isim [--name N]    (rung V.1)
//! involve unpack x.iscene|x.isim -o DIR                           (rung V.1)
//! involve view FILE [--port P]                                    (rung V.1)
//! involve export RUN [--table T] [--columns a,b] [--frames F..T] -o x.csv   (rung AG.4)
//! involve guides MESH.stl [--deflection D] [--kinds K,...] [--json]   (rung AK.2: the fitter; AK.4: --kinds)
//! involve run ... [--force] [--max-steps N] [--max-wall S] [--max-memory SIZE]
//!                 [--dry-run] [-q|--quiet] [--progress]            (rung V.4: runctl)
//! ```
//!
//! Wherever a scene is taken (`run`, `check`), it may be a loose scene file
//! or a one-file container (`.iscene`, `.isim`: the `involve-container`
//! crate), read in memory, never extracted.  `involve run x.iscene` writes
//! `x.isim` beside it, and a loose scene `<name>.isim` in its folder (rung
//! B.1); `--out y.isim` writes that file, `--out DIR` the four loose files
//! as before.
//!
//! The arguments are parsed here by hand: four commands and a handful of
//! flags do not need a parser crate, and every crate the binary links is one
//! phase R's table names.
//!
//! Exit statuses (rung V.2; `involve --help` lists them): the Python
//! runner's where it has one (the Python engine's `involve/run.py`: 0 ran,
//! 1 the run stopped, 2 refused to start), and sysexits.h's for the rest,
//! so a script can tell whose fault a failure is: 64 the command line
//! (`EX_USAGE`), 65 the input read and not valid (`EX_DATAERR`: a scene, a
//! container, a mesh), 70 a bug in Involve (`EX_SOFTWARE`: the panic
//! hook, [`install_panic_hook`]), 74 the system refused to read or write
//! (`EX_IOERR`: a file not there or not readable, a folder not writable, a
//! port taken), 69 this CPU cannot run this build (`EX_UNAVAILABLE`: an
//! x86-64 binary built for x86-64-v3 on a CPU without AVX2 and FMA, rung
//! V.8, [`cpu`]); and 130 a run ended by a second interrupt (rung V.4,
//! [`runctl::EXIT_KILLED`]).

use std::io::Write;

pub mod cpu;
pub mod export;
pub mod files;
pub mod gpu;
pub mod guides;
pub mod help;
pub mod lay;
pub mod limits;
pub mod migrate;
pub mod runctl;

/// The version of this binary (the workspace's `version`).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// The git commit the binary was built from (12 hex digits; `-dirty` after
/// them when its sources differed from that commit, rung S.2), or
/// "unknown".
pub const COMMIT: &str = env!("INVOLVE_GIT_COMMIT");
/// The target triple the binary was built for.
pub const TARGET: &str = env!("INVOLVE_TARGET");

/// Exit status of a run that stopped (the step failed, an interrupt, a
/// cap: rung V.4; its frames up to then are written): `involve.run`'s 1.
pub const EXIT_STOPPED: i32 = 1;
/// Exit status of a run refused to start (`involve.run`'s 2): the start
/// checks refused the scene, or its frames would pass `--max-frames` or
/// `--max-memory` (rungs V.4, V.9).
pub const EXIT_REFUSED: i32 = 2;
/// Exit status of a usage error (sysexits.h's `EX_USAGE`).
pub const EXIT_USAGE: i32 = 64;
/// Exit status of an input that was read and is not valid: a scene, a
/// container, a mesh (sysexits.h's `EX_DATAERR`).
pub const EXIT_DATA: i32 = 65;
/// Exit status of a binary this CPU cannot run (sysexits.h's
/// `EX_UNAVAILABLE`, rung V.8): built for CPU features this one lacks
/// (x86-64-v3's AVX2 and FMA); [`cpu::refuse`] names them and the
/// build-from-source route. Checked by `main` before anything else.
pub const EXIT_UNAVAILABLE: i32 = 69;
/// Exit status of a bug: a panic, reported by the hook (sysexits.h's
/// `EX_SOFTWARE`).
pub const EXIT_BUG: i32 = 70;
/// Exit status of a failure to read or write: an input not there or not
/// readable, an output not writable, a port that cannot be bound
/// (sysexits.h's `EX_IOERR`).
pub const EXIT_IO: i32 = 74;

/// What a command could not do: the message (naming the file, the field
/// or the request) and the exit status that says whose fault it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
    /// One of the `EXIT_` statuses.
    pub status: i32,
    /// The message, without the command's prefix.
    pub message: String,
}

impl Failure {
    /// An input read and not valid ([`EXIT_DATA`]).
    pub fn data(message: impl Into<String>) -> Self {
        Failure {
            status: EXIT_DATA,
            message: message.into(),
        }
    }

    /// A failure to read or write ([`EXIT_IO`]).
    pub fn io(message: impl Into<String>) -> Self {
        Failure {
            status: EXIT_IO,
            message: message.into(),
        }
    }
}

impl From<involve_container::ContainerError> for Failure {
    fn from(e: involve_container::ContainerError) -> Self {
        match e.1 {
            involve_container::Cause::Io => Failure::io(e.0),
            involve_container::Cause::Data => Failure::data(e.0),
        }
    }
}

/// A writer that remembers the first error a write or flush met: the
/// commands write their reports with `let _ = write!(..)` (a report that
/// cannot be printed is no reason to stop a run half-way), and
/// [`main_os`] asks this afterwards so that an unwritable standard output
/// still ends in [`EXIT_IO`] (`involve check s.json > /dev/full`).
struct Tracked<W: Write> {
    inner: W,
    failed: Option<std::io::Error>,
}

impl<W: Write> Tracked<W> {
    /// Keeps the first error, passes every result on.
    fn note<T>(&mut self, r: std::io::Result<T>) -> std::io::Result<T> {
        if let Err(e) = &r
            && self.failed.is_none()
        {
            self.failed = Some(std::io::Error::new(e.kind(), e.to_string()));
        }
        r
    }
}

impl<W: Write> Write for Tracked<W> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let r = self.inner.write(buf);
        self.note(r)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        let r = self.inner.flush();
        self.note(r)
    }
}

/// Runs the process's command line `args` (without the program name) on
/// the process's standard output and error: the binary's `main`.
///
/// Two things [`main_with`] cannot see are settled here.  An argument that
/// is not UTF-8 is a usage error ([`EXIT_USAGE`], the argument named
/// lossily): Involve's paths, flags and scene files are UTF-8 throughout
/// (a scene names its meshes in JSON, which is UTF-8).  And standard output
/// that could not be written (a full disk, a closed pipe) turns a status 0
/// into [`EXIT_IO`]; a command that failed keeps its own status, the more
/// specific one, and the write's failure is printed beside its message.
pub fn main_os(args: impl IntoIterator<Item = std::ffi::OsString>) -> i32 {
    let mut stderr = std::io::stderr();
    let mut utf8 = Vec::new();
    for (k, a) in args.into_iter().enumerate() {
        match a.into_string() {
            Ok(s) => utf8.push(s),
            Err(a) => {
                let _ = writeln!(
                    stderr,
                    "involve: argument {} {:?} is not valid UTF-8 (Involve reads UTF-8 paths and flags)",
                    k + 1,
                    a.to_string_lossy()
                );
                return EXIT_USAGE;
            }
        }
    }
    // stdout and stderr unlocked: a lock held here for the whole command
    // would leave a pool thread's panic hook waiting on stderr for ever
    let mut out = Tracked {
        inner: std::io::stdout(),
        failed: None,
    };
    let code = main_with(&utf8, &mut out, &mut stderr);
    let _ = out.flush();
    match out.failed {
        Some(e) => {
            let _ = writeln!(stderr, "involve: standard output could not be written: {e}");
            if code == 0 { EXIT_IO } else { code }
        }
        None => code,
    }
}

/// Runs the command line `args` (without the program name), writing to
/// `out` and `err`; returns the process's exit status.
pub fn main_with(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let Some(cmd) = args.first() else {
        let _ = write!(err, "{}", help::OVERVIEW);
        return EXIT_USAGE;
    };
    // `involve COMMAND --help` (or -h), wherever it stands: the command's
    // documentation on stdout, and nothing run (rung V.9)
    if let Some(text) = help::of(cmd.as_str())
        && help::asked(&args[1..])
    {
        let _ = write!(out, "{text}");
        return 0;
    }
    match cmd.as_str() {
        "version" | "--version" | "-V" => version_cmd(&args[1..], out, err),
        "limits" => limits_cmd(&args[1..], out, err),
        "schema" => schema_cmd(&args[1..], out, err),
        "help" | "--help" | "-h" => match args.get(1..).unwrap_or_default() {
            [] => {
                let _ = write!(out, "{}", help::OVERVIEW);
                0
            }
            [c] => {
                if let Some(text) = help::of(c) {
                    let _ = write!(out, "{text}");
                    0
                } else {
                    let _ = writeln!(
                        err,
                        "involve help: no command {c:?}; the commands: {}",
                        help::COMMANDS.map(|(c, _)| c).join(", ")
                    );
                    EXIT_USAGE
                }
            }
            more => {
                let _ = writeln!(err, "involve help: one command at most, got {more:?}");
                EXIT_USAGE
            }
        },
        "run" => run_cmd(&args[1..], out, err),
        "check" => check_cmd(&args[1..], out, err),
        "guides" => guides::guides_cmd(&args[1..], out, err),
        "serve" => serve_cmd(&args[1..], out, err),
        "view" => files::view_cmd(&args[1..], out, err),
        "pack" => files::pack_cmd(&args[1..], out, err),
        "unpack" => files::unpack_cmd(&args[1..], out, err),
        "export" => export::export_cmd(&args[1..], out, err),
        "migrate" => migrate::migrate_cmd(&args[1..], out, err),
        other => {
            let _ = writeln!(
                err,
                "involve: unknown command {other:?} (involve --help lists the commands)"
            );
            EXIT_USAGE
        }
    }
}

/// `involve limits [--json]` (rung M.4a): the binary's constants as text,
/// or as one JSON document ([`limits`]).
fn limits_cmd(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let mut json = false;
    for a in args {
        match a.as_str() {
            "--json" => json = true,
            other => {
                let _ = writeln!(
                    err,
                    "involve limits: unknown argument {other:?}\nusage: involve limits [--json]"
                );
                return EXIT_USAGE;
            }
        }
    }
    let text = if json {
        limits::json_text()
    } else {
        limits::text()
    };
    let _ = write!(out, "{text}");
    0
}

/// `involve schema` (rung AK.8 of 1.25.0): the scene format as a JSON
/// Schema 2020-12 document, written from the format's own tables
/// (`involve_scene::schema::text`), as `docs/scene.schema.json` holds it.
/// It takes no argument; a table the schema's generator cannot map is a bug
/// (exit 70), which the scene crate's tests catch before a release.
fn schema_cmd(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    if let Some(a) = args.first() {
        let _ = writeln!(
            err,
            "involve schema: unknown argument {a:?}\nusage: involve schema"
        );
        return EXIT_USAGE;
    }
    match involve_scene::schema::text(involve_geom::consts::ref_fallback_deg()) {
        Ok(text) => {
            // `main` says why stdout failed, once (attempt 2 of AK.8: a
            // line of the command's own beside it said it twice, where
            // `involve limits` says it once)
            if write!(out, "{text}").and_then(|()| out.flush()).is_err() {
                return EXIT_IO;
            }
            0
        }
        Err(e) => {
            let _ = writeln!(err, "involve schema: a bug in Involve: {e}");
            EXIT_BUG
        }
    }
}

/// `involve version [--json]`: the version, the commit, the target and
/// the GPU probe's line ([`version_text`]), or the same as a JSON document
/// ([`version_json`], rung V.9).
fn version_cmd(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let usage = |err: &mut dyn Write, msg: &str| {
        let _ = writeln!(
            err,
            "involve version: {msg}\nusage: involve version [--json]"
        );
        EXIT_USAGE
    };
    let mut json = false;
    for a in args {
        match a.as_str() {
            "--json" => json = true,
            "--panic-for-test" if args.len() == 1 => return panic_for_test(),
            s => return usage(err, &format!("unknown argument {s:?}")),
        }
    }
    let probe = gpu::probe();
    if json {
        let _ = write!(out, "{}", version_json(&probe));
    } else {
        let _ = write!(out, "{}", version_text(&probe));
    }
    0
}

/// Where a bug is reported: the workspace's `repository` (Cargo.toml),
/// or, while it has none, ISSUES.md.
fn report_to() -> &'static str {
    match env!("CARGO_PKG_REPOSITORY") {
        "" => "the maintainers (ISSUES.md)",
        r => r,
    }
}

/// The report the panic hook prints: that this is a bug, the version, the
/// commit and the target, the command line, the panic's message and
/// place, and where to report it.
#[must_use]
pub fn bug_report(message: &str, location: &str, args: &[String]) -> String {
    format!(
        "involve: this is a bug in Involve, not a fault of the scene or the command line.\n  \
         involve {VERSION}, commit {COMMIT}, target {TARGET}\n  \
         command: involve {}\n  \
         panic: {message}\n  \
         at: {location}\n\
         Please report it to {} with this message and, if you can, the scene.\n",
        args.join(" "),
        report_to()
    )
}

/// Installs the panic hook (rung V.2): a panic is a bug, and the hook
/// says so on stderr ([`bug_report`]) and ends the process with
/// [`EXIT_BUG`] (70), whatever thread it was on (a run on a pool thread
/// included), but the GPU probe's ([`gpu::in_probe`]): there a driver's
/// panic unwinds to the probe, which reports "none".  On a viewer thread answering a request the report is
/// printed and the panic unwinds to the request's boundary, which answers
/// 500 and serves on ([`involve_viewer::server::in_handler`]).
pub fn install_panic_hook() {
    std::panic::set_hook(Box::new(|info| {
        // the GPU probe's thread: a driver's panic (code Involve does not
        // own) unwinds to the probe's boundary, which reports "none" with
        // its message; no bug report (the ruling during rung V.2, 1.0.0)
        if gpu::in_probe() {
            return;
        }
        let payload = info.payload();
        let message = payload
            .downcast_ref::<&str>()
            .map(|s| (*s).to_string())
            .or_else(|| payload.downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "(a panic with no message)".into());
        let location = info.location().map_or_else(
            || "(no location)".into(),
            |l| format!("{}:{}:{}", l.file(), l.line(), l.column()),
        );
        // `args_os`, lossily: `std::env::args` panics on an argument that is
        // not UTF-8, and a panic inside the hook aborts with no report
        let args: Vec<String> = std::env::args_os()
            .skip(1)
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        let mut stderr = std::io::stderr();
        let _ = stderr.write_all(bug_report(&message, &location, &args).as_bytes());
        if involve_viewer::server::in_handler() {
            let _ = stderr.write_all(b"  (the request was answered 500; the server goes on)\n");
            return;
        }
        let _ = stderr.flush();
        std::process::exit(EXIT_BUG);
    }));
}

/// The deliberate panic of `involve version --panic-for-test` (hidden: the
/// test of the panic hook).
#[expect(
    clippy::panic,
    reason = "the test of the panic hook: a panic on purpose, behind a hidden flag"
)]
fn panic_for_test() -> i32 {
    panic!("a deliberate panic for the test of the hook (involve version --panic-for-test)");
}

/// What `involve version` prints, given the GPU probe's result.
#[must_use]
pub fn version_text(probe: &gpu::Probe) -> String {
    format!(
        "involve {VERSION}\ncommit {COMMIT}\ntarget {TARGET}\ngpu: {}\n",
        probe.line()
    )
}

/// What `involve version --json` prints (rung V.9), given the GPU probe's
/// result: one JSON object, indented, a newline after it -
///
/// - `version`, `commit`, `target`: as the text's first three lines;
/// - `features`: `gpu_probe` (whether the GPU probe is built in: false in
///   the static Linux release binaries) and `cpu` (the CPU features the
///   build was compiled to use among x86-64-v2's and v3's, which the
///   binary asks the CPU for before anything else, [`cpu`]; empty on
///   other architectures);
/// - `gpu`: `probe` (`"adapter"`, `"none"` or `"not built"`), `line` (the
///   text's), and the adapter's `name`, `backend`, `device_type` and
///   `driver`, or `reason` for none.
#[must_use]
pub fn version_json(probe: &gpu::Probe) -> String {
    use involve_scene::json::{DumpOptions, Json, dumps};
    let s = |x: &str| Json::Str(x.to_string());
    let mut g = Vec::new();
    match probe {
        gpu::Probe::Adapter {
            name,
            backend,
            device_type,
            driver,
        } => {
            g.push(("probe".to_string(), s("adapter")));
            g.push(("name".to_string(), s(name)));
            g.push(("backend".to_string(), s(backend)));
            g.push(("device_type".to_string(), s(device_type)));
            g.push(("driver".to_string(), s(driver)));
        }
        gpu::Probe::None { reason } => {
            g.push(("probe".to_string(), s("none")));
            g.push(("reason".to_string(), s(reason)));
        }
        gpu::Probe::NotBuilt => g.push(("probe".to_string(), s("not built"))),
    }
    g.push(("line".to_string(), s(&probe.line())));
    let cpu: Vec<Json> = cpu::FEATURES
        .iter()
        .filter(|f| f.compiled)
        .map(|f| s(f.name))
        .collect();
    let doc = Json::Object(vec![
        ("version".to_string(), s(VERSION)),
        ("commit".to_string(), s(COMMIT)),
        ("target".to_string(), s(TARGET)),
        (
            "features".to_string(),
            Json::Object(vec![
                ("gpu_probe".to_string(), Json::Bool(cfg!(feature = "gpu"))),
                ("cpu".to_string(), Json::Array(cpu)),
            ]),
        ),
        ("gpu".to_string(), Json::Object(g)),
    ]);
    let mut opts = DumpOptions::scene();
    opts.indent = Some(2);
    dumps(&doc, &opts) + "\n"
}

/// The title a run's summary.md carries (`run.run`'s `name`, or
/// `run_tendon`'s with `tendon`): the scene file's base name.
fn title(scene: &str, tendon: bool) -> String {
    let base = std::path::Path::new(scene)
        .file_name()
        .map(|f| f.to_string_lossy().into_owned());
    format!(
        "Involve {}run: {}",
        if tendon { "tendon " } else { "" },
        base.unwrap_or_else(|| "scene".into())
    )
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

/// The start checks' warnings (rung V.F's `guide_uncovered`), one line
/// each on stderr, `WARN ` before the event as [`print_events`] prints
/// one: a warning does not refuse a start and is not written into the
/// run's files (they are the physics' alone, and bit-equal to the golden
/// set's).
fn print_warnings(err: &mut dyn Write, events: &[involve_monitors::Event]) {
    for e in events {
        let _ = write!(err, "WARN ");
        print_events(err, std::slice::from_ref(e));
    }
}

/// The start checks on `sc` (`check.start_checks`): Ok(None) when it may
/// start (its warnings printed); Ok(Some(events)) when refused, the refusal written into `dir`
/// (events.csv, summary.md: `check.write_refusal`) when one is given;
/// Err(status) when the checks could not be made.
fn checks(
    sc: &involve_scene::Scene,
    scene: &str,
    dir: Option<&std::path::Path>,
    cmd: &str,
    err: &mut dyn Write,
) -> Result<Option<Vec<involve_monitors::Event>>, i32> {
    Ok(checks_hinted(sc, scene, dir, cmd, false, err)?.map(|(events, _)| events))
}

/// A refusal's events and, under `involve check`, each one's hint
/// (`involve_monitors::fit::hints`; `None` for an event that has none).
type Hinted = (
    Vec<involve_monitors::Event>,
    Vec<Option<involve_monitors::fit::Hint>>,
);

/// [`checks`], and with `hint` (`involve check`'s, rung AK.5 of 1.25.0)
/// each `guide_off_mesh` event's line followed by its hint: the patch of
/// the guide's kind the fitter finds nearest it on its mesh, or that none
/// is near, and that patch as a guides[] entry named as the guide.  The
/// event's line, events.csv and summary.md do not move.  `involve pack`
/// prints it too (its lines are check's); `involve run` does not (the
/// owner's Q6 (a): the hint is check's, and a run's start is not slowed by
/// a fit).
fn checks_hinted(
    sc: &involve_scene::Scene,
    scene: &str,
    dir: Option<&std::path::Path>,
    cmd: &str,
    hint: bool,
    err: &mut dyn Write,
) -> Result<Option<Hinted>, i32> {
    match involve_monitors::start_checks(sc) {
        Err(e) => {
            // a mesh not valid, a guide that cannot be sampled: the
            // scene's fault, found while checking it
            // (65); a mesh file the system would not read (a folder, no
            // permission): 74.  The scene file first, then what in it.
            let _ = writeln!(err, "involve {cmd}: {scene}: {e}");
            Err(match e.1 {
                involve_scene::stl::Cause::Data => EXIT_DATA,
                involve_scene::stl::Cause::Io => EXIT_IO,
            })
        }
        Ok(involve_monitors::Checked {
            refusal: None,
            warnings,
        }) => {
            print_warnings(err, &warnings);
            Ok(None)
        }
        Ok(involve_monitors::Checked {
            refusal: Some((events, _)),
            warnings,
        }) => {
            print_warnings(err, &warnings);
            if let Some(dir) = dir {
                let notes = vec![format!("scene: {}", scene_path(sc))];
                // whole or not at all (rung V.4); the error names the file
                if let Err(e) = involve_output::events::write_refusal(
                    &events,
                    dir,
                    &title(scene, false),
                    &notes,
                    involve_output::events::RefusedBy::StartChecks,
                ) {
                    let _ = writeln!(err, "involve {cmd}: {e}");
                    return Err(EXIT_IO);
                }
            }
            let hints = if hint {
                involve_monitors::fit::hints(sc, &events)
            } else {
                vec![None; events.len()]
            };
            for (e, h) in events.iter().zip(&hints) {
                print_events(err, std::slice::from_ref(e));
                if let Some(h) = h {
                    let _ = writeln!(err, "{}", h.line());
                    if let Some(k) = &h.fitted {
                        let _ = writeln!(err, "  as a guide: {}", k.entry);
                    }
                }
            }
            Ok(Some((events, hints)))
        }
    }
}

/// Whether the design check is enforced on `sc` (rung V.7): the scene's
/// `design_check: true`, or `--design`.
fn design_enforced(sc: &involve_scene::Scene, flag: bool) -> bool {
    flag || sc.design_check
}

/// The design check of `sc` (rung V.7); Err(status) when it could not be
/// made (a mesh that exists and does not read: 65, or 74 for the system's
/// refusal), the message naming the scene.
fn design_report(
    sc: &involve_scene::Scene,
    scene: &str,
    cmd: &str,
    err: &mut dyn Write,
) -> Result<involve_design::Report, i32> {
    involve_design::design_check(sc).map_err(|e| {
        let _ = writeln!(err, "involve {cmd}: {scene}: {e}");
        match e.1 {
            involve_scene::stl::Cause::Data => EXIT_DATA,
            involve_scene::stl::Cause::Io => EXIT_IO,
        }
    })
}

/// `involve check` on a scene the tendon model cannot be built from (rung
/// U.5): when the design report refuses (its `coupling` class judges from
/// the scene alone, so a rack not across its pinion, which the model
/// refuses by name too, is reached here), the whole report is written to
/// `out` first, as `check` writes it on a scene that builds.  Then, as
/// `involve run` would (N.6's rule: what run refuses, check refuses with
/// run's words and status; U.5 attempt 1's verifier's defect 1): enforced
/// (`--design` or the scene's `design_check`), run's design gate refuses
/// before the model is built, so check gives `Some(2)`, its refusal's
/// events.csv and summary.md written into `dir` when given; not enforced,
/// run reaches the model and refuses with it (65), so `None` and the
/// caller writes the model's refusal.  A report with no REFUSE writes
/// nothing and gives `None`.
fn unbuilt_design_refusals(
    sc: &involve_scene::Scene,
    scene: &str,
    dir: Option<&std::path::Path>,
    enforced: bool,
    json: bool,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Option<i32> {
    let report = involve_design::design_check(sc).ok()?;
    let refusing = report.refusals().count();
    if refusing == 0 {
        return None;
    }
    if json {
        let _ = write!(out, "{}", report.json(enforced));
    } else {
        let _ = write!(out, "{}", report.table(enforced));
    }
    if !enforced {
        return None;
    }
    Some(design_refused(sc, scene, dir, refusing, err))
}

/// `involve check`'s status for an enforced design REFUSE (rung V.7):
/// the refusal written into `dir` as `involve run` writes it (when given),
/// the count on stderr, and 2 - or the status of a refusal that could not
/// be written.
fn design_refused(
    sc: &involve_scene::Scene,
    scene: &str,
    dir: Option<&std::path::Path>,
    refusing: usize,
    err: &mut dyn Write,
) -> i32 {
    if dir.is_some() {
        // the refusal written as involve run writes it
        let mut quiet = std::io::sink();
        if let Err(code) = design_gate(sc, scene, dir, &mut quiet)
            && code != EXIT_REFUSED
        {
            return code;
        }
    }
    let _ = writeln!(
        err,
        "refused to start: the design check found {refusing} REFUSE finding(s)"
    );
    EXIT_REFUSED
}

/// A design finding as one line (stderr's, summary.md's note): `design
/// LEVEL class:region at t = ..: reason -> adjustment`.
fn design_line(f: &involve_design::Finding) -> String {
    let level = if f.noted.is_some() {
        "NOTED"
    } else {
        f.level.name()
    };
    let mut s = format!(
        "design {level} {} at t = {:.4} s: {}",
        f.key(),
        f.t,
        f.reason
    );
    if let Some(a) = &f.adjustment {
        s.push_str(" -> ");
        s.push_str(a);
    }
    if let Some(n) = &f.noted {
        s.push_str(" [acknowledged: ");
        s.push_str(n);
        s.push(']');
    }
    s
}

/// The enforced design check before a run (rung V.7): Ok(lines) when it
/// may start (its WARN and NOTED findings as summary.md's notes, printed
/// on stderr too); Err(status) when it refuses (2, the refusal written
/// into `dir` as the start checks write theirs) or cannot be made.
fn design_gate(
    sc: &involve_scene::Scene,
    scene: &str,
    dir: Option<&std::path::Path>,
    err: &mut dyn Write,
) -> Result<Vec<String>, i32> {
    let report = design_report(sc, scene, "run", err)?;
    let refusals: Vec<&involve_design::Finding> = report.refusals().collect();
    if !refusals.is_empty() {
        for f in &refusals {
            let _ = writeln!(err, "{}", design_line(f));
        }
        if let Some(dir) = dir {
            let events = report.events();
            let notes = vec![
                format!("scene: {}", scene_path(sc)),
                format!(
                    "design check: {} refuse, {} warn, {} noted ({} poses)",
                    refusals.len(),
                    report.warnings().count(),
                    report.noted().count(),
                    report.poses
                ),
            ];
            if let Err(e) = involve_output::events::write_refusal(
                &events,
                dir,
                &title(scene, false),
                &notes,
                involve_output::events::RefusedBy::DesignCheck,
            ) {
                let _ = writeln!(err, "involve run: {e}");
                return Err(EXIT_IO);
            }
        }
        return Err(EXIT_REFUSED);
    }
    let lines: Vec<String> = report
        .warnings()
        .chain(report.noted())
        .map(design_line)
        .collect();
    for l in &lines {
        let _ = writeln!(err, "{l}");
    }
    Ok(lines)
}

/// The scene's path as Python prints `sc.path` (as given; None without
/// one).
fn scene_path(sc: &involve_scene::Scene) -> String {
    sc.path
        .as_ref()
        .map_or_else(|| "None".into(), |p| p.to_string_lossy().into_owned())
}

/// `involve run scene.json --out DIR [--duration S] [--no-check]`: the
/// tendon mode's run into DIR (`python3 -m involve.run`, its dispatch to
/// `run_tendon`).  The start checks first (`path_invalid`,
/// `guides_on_mesh`; `--no-check` skips them): any event and the run
/// refuses to start, DIR getting events.csv and summary.md naming each
/// (exit 2).  Then the run, the route monitors checked at every output
/// frame, and DIR gets trajectory.npz, tendon.npz, events.csv and
/// summary.md.  Exit 0 ran, 1 the run stopped (its frames written first),
/// 2 refused to start, 64 a usage error, 65 the scene is not valid (or
/// not one the tendon mode runs), 74 a file not read or written.
///
/// Several scenes (`involve run a.json b.json ... --out DIR [--jobs N]`,
/// rung R.8: phase R's sweeps, "parallelism is across runs") are run
/// side by side on a pool of N threads (default: one per core), each run
/// on one thread from start to end, exactly as it runs alone: nothing is
/// shared between runs but the read-only command line, so each run's files
/// are the bytes its run alone writes (bar summary.md's measured wall
/// time), whatever N is and whatever else runs (the rung's bench holds
/// that, `tools/bench.py --sweep`).  Each run writes into its own folder
/// under DIR, named [`run_folders`]' way.  What each run prints is printed
/// after all have finished, in the order the scenes were given, so the
/// output does not depend on which finished first.  The exit status is the
/// largest of the runs'.
///
/// The scene may be a container (rung V.1): `involve run x.iscene` writes
/// `x.isim` beside it, `--out y.isim` writes that file, `--out DIR` the
/// loose files as for a scene file ([`target_of`]); a loose scene with no
/// `--out` writes `<name>.isim` in its folder (rung B.1).  A run into an
/// `.isim` runs into a hidden folder beside it, which is packed and
/// removed; a refusal is packed the same way.  Several scenes with no
/// `--out` each get their `.isim`, two that would write one file refused.
/// `--duration S`: a time within the scene's own bound (rung V.3: a
/// duration of 1e300 s ran until it was killed), or the usage message.
fn duration_arg(raw: Option<&String>) -> Result<f64, String> {
    let bound = &involve_scene::validate::DURATION;
    match raw.map(|d| d.parse::<f64>()) {
        Some(Ok(d)) if bound.admits(d) => Ok(d),
        _ => Err(format!(
            "--duration needs a time in seconds: {}",
            bound.expected()
        )),
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "the flags of one command, parsed in one place, then the dispatch to one run or several"
)]
fn run_cmd(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let usage = |err: &mut dyn Write, msg: &str| {
        let _ = writeln!(
            err,
            "involve run: {msg}\nusage: involve run scene.json|x.iscene [...] [--out DIR|x.isim] [--duration S] \
             [--no-pack] [--no-check] [--design] [--jobs N] [--force] [--max-steps N] [--max-wall S] \
             [--max-memory SIZE] [--max-frames N] [--dry-run] [-q|--quiet] [--progress]\n(involve help run \
             says what each does)"
        );
        EXIT_USAGE
    };
    let (mut scenes, mut dir, mut jobs) = (Vec::new(), None, None);
    let mut opts = RunOpts::default();
    let (mut quiet, mut progress) = (false, false);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--out" => match it.next() {
                // the next option, not a folder (rung AK.13b, as check's --out)
                Some(d) if d.starts_with('-') => {
                    return usage(err, &format!("--out needs a folder, not the option {d:?}"));
                }
                Some(d) => dir = Some(d.clone()),
                None => return usage(err, "--out needs a folder"),
            },
            "--duration" => match duration_arg(it.next()) {
                Ok(d) => opts.duration = Some(d),
                Err(msg) => return usage(err, &msg),
            },
            "--jobs" => match it.next().map(|d| d.parse::<usize>()) {
                Some(Ok(n)) if n >= 1 => jobs = Some(n),
                _ => return usage(err, "--jobs needs a number of threads, 1 or more"),
            },
            "--max-steps" => match it.next().map(|d| d.parse::<usize>()) {
                Some(Ok(n)) if n >= 1 => opts.max_steps = Some(n),
                _ => return usage(err, "--max-steps needs a number of steps, 1 or more"),
            },
            "--max-wall" => match it.next().map(|d| (d, d.parse::<f64>())) {
                Some((raw, Ok(w))) if w.is_finite() && w > 0.0 && w <= runctl::MAX_WALL_MOST => {
                    opts.max_wall = Some((raw.clone(), std::time::Duration::from_secs_f64(w)));
                }
                _ => {
                    return usage(
                        err,
                        &format!(
                            "--max-wall needs a time in seconds, > 0 and <= {}",
                            involve_scene::json::py_format_g(runctl::MAX_WALL_MOST, 17)
                        ),
                    );
                }
            },
            "--max-memory" => match it.next().map(|d| runctl::parse_size(d)) {
                Some(Ok(b)) => opts.max_memory = b,
                Some(Err(msg)) => return usage(err, &msg),
                None => return usage(err, "--max-memory needs a size such as 4G or 512M"),
            },
            "--max-frames" => match it.next().map(|d| d.parse::<usize>()) {
                Some(Ok(n)) if (1..=runctl::MAX_FRAMES_LIMIT).contains(&n) => opts.max_frames = n,
                _ => {
                    return usage(
                        err,
                        &format!(
                            "--max-frames needs a number of frames, 1 to {}",
                            runctl::MAX_FRAMES_LIMIT
                        ),
                    );
                }
            },
            "--no-check" => opts.no_check = true,
            "--no-pack" => opts.no_pack = true,
            "--design" => opts.design = true,
            "--force" => opts.force = true,
            "--dry-run" => opts.dry_run = true,
            "-q" | "--quiet" => quiet = true,
            "--progress" => progress = true,
            s if s.starts_with('-') => return usage(err, &format!("unknown option {s:?}")),
            s => scenes.push(s.to_string()),
        }
    }
    if scenes.is_empty() {
        return usage(err, "a scene");
    }
    if quiet && progress {
        return usage(err, "--quiet and --progress ask for opposite things");
    }
    // the progress line (rung V.4): one run's, on a terminal unless
    // --quiet, or wherever with --progress; several runs print theirs after
    // all have finished, so no line is drawn for them
    {
        use std::io::IsTerminal;
        opts.progress =
            scenes.len() == 1 && (progress || (!quiet && std::io::stderr().is_terminal()));
    }
    if !opts.dry_run
        && let Err(e) = runctl::install_interrupt_handler()
    {
        let _ = writeln!(
            err,
            "involve run: no interrupt handler ({e}): an interrupt ends the run at once"
        );
    }
    runctl::test_disk_budget();
    if scenes.len() == 1 {
        if jobs.is_some() {
            return usage(err, "--jobs is for several scenes; one run is serial");
        }
        return match target_of(&scenes[0], dir.as_deref()) {
            Ok(Target::Sim(f)) if opts.no_pack => usage(err, &no_pack_for(&f)),
            Ok(t) => run_one(&scenes[0], &t, &opts, out, err),
            // a dry run writes nothing: it needs no --out
            Err(_) if opts.dry_run => run_one(
                &scenes[0],
                &Target::Folder(std::path::PathBuf::new()),
                &opts,
                out,
                err,
            ),
            Err(msg) => usage(err, &msg),
        };
    }
    // several: into folders under --out DIR as before, or, without --out,
    // each its .isim (rung V.1; a loose scene's in its folder, rung B.1)
    let targets: Vec<Target> = if let Some(dir) = &dir {
        let folders = match run_folders(&scenes) {
            Ok(f) => f,
            Err(msg) => return usage(err, &msg),
        };
        let base = std::path::PathBuf::from(dir);
        folders
            .iter()
            .map(|f| Target::Folder(base.join(f)))
            .collect()
    } else {
        let mut t: Vec<Target> = Vec::with_capacity(scenes.len());
        for s in &scenes {
            match target_of(s, None) {
                // a dry run writes nothing: it needs no --out
                Err(_) if opts.dry_run => t.push(Target::Folder(std::path::PathBuf::new())),
                Ok(x) if t.contains(&x) => {
                    return usage(err, &format!("two runs would write {x}"));
                }
                Ok(Target::Sim(f)) if opts.no_pack => return usage(err, &no_pack_for(&f)),
                Ok(x) => t.push(x),
                Err(msg) => return usage(err, &msg),
            }
        }
        t
    };
    let mut pool = rayon::ThreadPoolBuilder::new().stack_size(RUN_STACK);
    if let Some(n) = jobs {
        pool = pool.num_threads(n);
    }
    let pool = match pool.build() {
        Ok(p) => p,
        Err(e) => {
            let _ = writeln!(err, "involve run: no thread pool: {e}");
            return EXIT_IO;
        }
    };
    let results: Vec<(i32, Vec<u8>, Vec<u8>)> = pool.install(|| {
        // the traits by name, not rayon's prelude (the style guide: no
        // wildcard imports; traits imported where they are used)
        use rayon::iter::{IndexedParallelIterator, IntoParallelRefIterator, ParallelIterator};
        scenes
            .par_iter()
            .zip(targets.par_iter())
            .map(|(scene, target)| {
                let (mut o, mut e) = (Vec::new(), Vec::new());
                let code = run_one(scene, target, &opts, &mut o, &mut e);
                (code, o, e)
            })
            .collect()
    });
    let mut worst = 0;
    for (code, o, e) in results {
        let _ = out.write_all(&o);
        let _ = err.write_all(&e);
        worst = worst.max(code);
    }
    worst
}

/// `--no-pack`'s usage error when the run would write the `.isim` `f`:
/// the flag keeps a folder run's `NAME.isim` out of `--out DIR` (rung
/// AG.2), and a run into an `.isim` is nothing but the pack.
fn no_pack_for(f: &std::path::Path) -> String {
    format!(
        "--no-pack is for --out DIR (it leaves the four files alone); this run writes {}",
        f.display()
    )
}

/// A run thread's stack: the main thread's 8 MiB on Linux, and then some.
/// The step's recursion (the blocked LU's halving, the BVH's build and
/// descent) is shallow, but a pool thread's default 2 MiB is not the stack
/// a lone run was measured with, and a run must not depend on where it ran.
const RUN_STACK: usize = 16 << 20;

/// The flags of one `involve run`.
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent switches of the command line, each read in one place"
)]
struct RunOpts {
    /// `--duration S`: the scene's duration replaced.
    duration: Option<f64>,
    /// `--no-check`: the start checks (and the design check) skipped.
    no_check: bool,
    /// `--no-pack`: a run into `--out DIR` leaves the four files (or a
    /// refusal's two) and no `DIR/NAME.isim` (rung AG.2).
    no_pack: bool,
    /// `--design`: the design check enforced, as a scene's
    /// `design_check: true` enforces it (rung V.7).
    design: bool,
    /// `--force`: a target that is not empty is written into, only the
    /// files a run writes replaced (rung V.4, [`runctl::claim`]).
    force: bool,
    /// `--max-steps N`: the run stopped after N steps.
    max_steps: Option<usize>,
    /// `--max-wall S`: the run stopped once S seconds have passed since
    /// the command started (the flag's text, for the summary, and the
    /// time).
    max_wall: Option<(String, std::time::Duration)>,
    /// `--max-memory SIZE`: the most the frames and their writing may take
    /// (bytes).
    max_memory: u64,
    /// `--max-frames N`: the most output frames a run may make (rung V.9;
    /// [`runctl::DEFAULT_MAX_FRAMES`]).
    max_frames: usize,
    /// `--dry-run`: the estimate printed, nothing run or written.
    dry_run: bool,
    /// The progress line drawn on stderr.
    progress: bool,
}

impl Default for RunOpts {
    fn default() -> Self {
        RunOpts {
            duration: None,
            no_check: false,
            no_pack: false,
            design: false,
            force: false,
            max_steps: None,
            max_wall: None,
            max_memory: runctl::DEFAULT_MAX_MEMORY,
            max_frames: runctl::DEFAULT_MAX_FRAMES,
            dry_run: false,
            progress: false,
        }
    }
}

/// The folder under `--out` each of several scenes is run into: the scene
/// file's name without `.json` (`sweep_a.json` -> `sweep_a`), or, where
/// two scenes share that name (the reference set's `<run>/scene.json`),
/// the name of the folder the scene file is in (`sweep_mu0.05`).  Two
/// scenes that still share a folder are refused rather than one run
/// overwriting the other's files.
///
/// # Errors
///
/// A scene with no folder name, or two scenes that would share a folder.
pub fn run_folders(scenes: &[String]) -> Result<Vec<String>, String> {
    use std::path::Path;
    let stem = |s: &str| {
        Path::new(s)
            .file_stem()
            .map(|f| f.to_string_lossy().into_owned())
            .unwrap_or_default()
    };
    let parent = |s: &str| {
        let abs = std::path::absolute(s).unwrap_or_else(|_| Path::new(s).to_path_buf());
        abs.parent()
            .and_then(|p| p.file_name())
            .map(|f| f.to_string_lossy().into_owned())
            .unwrap_or_default()
    };
    let stems: Vec<String> = scenes.iter().map(|s| stem(s)).collect();
    let mut folders = Vec::with_capacity(scenes.len());
    for (i, s) in scenes.iter().enumerate() {
        let shared = stems.iter().filter(|t| **t == stems[i]).count() > 1;
        folders.push(if shared { parent(s) } else { stems[i].clone() });
    }
    for (i, f) in folders.iter().enumerate() {
        if f.is_empty() || f == "." || f == ".." {
            return Err(format!("no folder name for {:?}", scenes[i]));
        }
        if let Some(j) = folders[..i].iter().position(|g| g == f) {
            return Err(format!(
                "{:?} and {:?} would both run into {f:?}; give the scenes distinct names",
                scenes[j], scenes[i]
            ));
        }
    }
    Ok(folders)
}

/// Where one run's outputs go.
#[derive(Clone, Debug, PartialEq)]
pub enum Target {
    /// The four files, loose, in this folder (as before rung V.1).
    Folder(std::path::PathBuf),
    /// One `.isim`: the scene, its meshes and the four files (or the
    /// refusal's two) in this file.
    Sim(std::path::PathBuf),
}

impl std::fmt::Display for Target {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Target::Folder(p) | Target::Sim(p) => write!(f, "{}", p.display()),
        }
    }
}

/// Where a run of `scene` goes, given `--out` (rung V.1): `--out y.isim`
/// that file; `--out DIR` that folder; no `--out`, for an `x.iscene`,
/// `x.isim` beside it, and for a loose scene (a scene file, or a folder
/// holding one) `<name>.isim` in the scene file's folder (rung B.1,
/// `loose_target`).  An `.isim`'s scene is never run over its own file,
/// so it needs `--out`.
///
/// # Errors
///
/// An `--out` that is an `.iscene` or the scene itself, or no `--out` for
/// an `.isim`.
pub fn target_of(scene: &str, out: Option<&str>) -> Result<Target, String> {
    use std::path::{Path, PathBuf};
    let format = involve_container::Format::of_path(Path::new(scene));
    match out {
        Some(o) if Path::new(o).extension().is_some_and(|e| e == "isim") => {
            if involve_scene::absolute(Path::new(o)) == involve_scene::absolute(Path::new(scene)) {
                return Err(format!(
                    "--out {o}: the run would be written over the scene it runs"
                ));
            }
            Ok(Target::Sim(PathBuf::from(o)))
        }
        Some(o) if Path::new(o).extension().is_some_and(|e| e == "iscene") => {
            Err(format!("--out {o}: a run writes an .isim or a folder"))
        }
        Some(o) => Ok(Target::Folder(PathBuf::from(o))),
        None => match format {
            Some(involve_container::Format::Scene) => {
                Ok(Target::Sim(Path::new(scene).with_extension("isim")))
            }
            Some(involve_container::Format::Sim) => Err(format!(
                "{scene}: give --out DIR or --out new.isim (a run is not written over its .isim)"
            )),
            None => Ok(Target::Sim(loose_target(Path::new(scene)))),
        },
    }
}

/// The `.isim` a loose scene runs into without `--out` (rung B.1,
/// goal-v1.5.0 item 1; 1.4.1 refused the run, 64): in the scene file's
/// folder, named as `involve pack` names the scene when `--name` is not
/// given ([`involve_container::default_name`]: the file's name without
/// `.json`, or its folder's for a `scene.json`), so the file's name and
/// its manifest's `name` (which [`files::pack_run`] takes from the same
/// rule) are one string.  A folder is read for its scene file as
/// [`load_scene`] reads it; one whose scene cannot be found keeps the
/// folder's own name, and [`load_scene`] then refuses the run, by name and
/// before the target is claimed, so nothing is written.  An existing file
/// is refused (74) unless `--force`, by [`runctl::claim`] as for any
/// `.isim`.
fn loose_target(scene: &std::path::Path) -> std::path::PathBuf {
    let file = if scene.is_dir() {
        involve_container::find_scene(scene)
            .unwrap_or_else(|_| scene.join(involve_container::SCENE))
    } else {
        scene.to_path_buf()
    };
    let name = involve_container::default_name(&file);
    file.with_file_name(format!("{name}.isim"))
}

/// A scene as `run` and `check` take it (rung V.1): a container
/// (`.iscene`, `.isim`: read in memory, its meshes members), a folder
/// holding one scene file, or a scene file.  Returns the scene, its
/// container if it came from one, and the scene's path as messages and
/// the summary's title name it.
///
/// # Errors
///
/// The scene cannot be read ([`EXIT_IO`]) or is not valid ([`EXIT_DATA`]);
/// the message names the file and the field.
pub fn load_scene(
    scene: &str,
) -> Result<
    (
        involve_scene::Scene,
        Option<std::sync::Arc<involve_container::Container>>,
        String,
    ),
    Failure,
> {
    let p = std::path::Path::new(scene);
    if involve_container::is_container(p) {
        let c = involve_container::Container::open(p)?;
        // an input command's scene (rung AN.6, decision 9): versions 1 to 18
        // refused by name, with the remedy `involve migrate`
        let sc = c.input_scene()?;
        return Ok((sc, Some(c), scene.to_string()));
    }
    let file = if p.is_dir() {
        involve_container::find_scene(p)?
            .to_string_lossy()
            .into_owned()
    } else {
        scene.to_string()
    };
    // opened first, so a file that is not there or not readable is the
    // system's failure (74) and what Scene::load refuses is the scene's (65)
    if let Err(e) = std::fs::File::open(&file) {
        return Err(Failure::io(format!("{file}: {e}")));
    }
    // the reader, then Involve's input rules (rung V.3): a NaN, a zero
    // mass or a step of 1e-30 s refused here, by field, not at t = 0; a
    // scene of versions 1 to 18 is refused first, by name, with the remedy
    // `involve migrate` (rung AN.6, decision 9)
    let sc = involve_scene::Scene::load_input(&file)
        .and_then(|s| {
            s.validate().map_err(|e| e.in_file(&file))?;
            Ok(s)
        })
        .map_err(|e| Failure::data(e.to_string()))?;
    Ok((sc, None, file))
}

/// The notes `check` and `run` print for a scene's top-level keys that the
/// format does not have and that are within two edits of a field it has
/// (`involve_scene::format::near_misses`; M.6, the stranger's walk 2: a
/// misspelled `desgin_check` was kept unread and the run went on with no
/// design check and no word of why).  A note only: the scene is read and
/// run as written, and no output file changes.  `scene` is the path
/// [`load_scene`] gave, `container` the container it came from.
#[must_use]
pub fn near_miss_notes(
    scene: &str,
    container: Option<&involve_container::Container>,
) -> Vec<String> {
    let text = match container {
        Some(c) => c
            .read(involve_container::SCENE)
            .ok()
            .and_then(|b| String::from_utf8(b).ok()),
        None => std::fs::read_to_string(scene).ok(),
    };
    text.map(|t| {
        involve_scene::format::near_misses(&t)
            .into_iter()
            .map(|(k, f)| {
                format!(
                    "note: {scene}: unknown field {k}: did you mean {f}? (a field the format does \
                     not have is kept and not read)"
                )
            })
            .collect()
    })
    .unwrap_or_default()
}

/// The exit status of a run that could not start: the model could not be
/// built from the scene ([`EXIT_DATA`]), or the first step failed before a
/// frame (the run stopped, [`EXIT_STOPPED`]).
fn setup_status(e: &involve_tendon::Error) -> i32 {
    match e {
        involve_tendon::Error::Scene(_) => EXIT_DATA,
        involve_tendon::Error::Tendon(_)
        | involve_tendon::Error::Numerical(_)
        | involve_tendon::Error::RanOut(_) => EXIT_STOPPED,
    }
}

/// One run of `involve run` (see [`run_cmd`]): `scene` to `target`.  An
/// `.isim` is made by running into a temporary folder beside it (the same
/// writers, so the same bytes as a folder run) and packing what the run
/// left there: a run's four files, or a refusal's two; nothing when the
/// run failed before writing.
///
/// Rung V.4's order: the scene read; its frame count against
/// `--max-frames`; the
/// meshes' bytes against `mesh.memory_most` (rung AL.11, sized from their
/// files: `meshes_within_cap`); the
/// target claimed under the output policy ([`runctl::claim`]); the start
/// checks; the model built and the frames' memory reckoned against
/// `--max-memory`; the run; the files, each whole or not at all.
fn run_one(
    scene: &str,
    target: &Target,
    opts: &RunOpts,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let t0 = std::time::Instant::now();
    if runctl::interrupted() {
        let _ = writeln!(err, "involve run: {scene}: not started: interrupted");
        return EXIT_STOPPED;
    }
    let (mut sc, container, scene) = match load_scene(scene) {
        Ok(x) => x,
        Err(f) => {
            let _ = writeln!(err, "involve run: {}", f.message);
            return f.status;
        }
    };
    // the scene as run (rung AG.1): a --duration other than the scene's
    // own is what the .isim records, and the run's every reader (the start
    // checks, the design check's stroke and laws, the solver) sees that
    // scene, so a rerun of the record judges what this run judged; the
    // comparison is with the scene's own duration, before it is replaced
    let as_run = opts
        .duration
        .filter(|d| d.to_bits() != sc.scenario.duration.to_bits());
    if let Some(d) = as_run {
        sc.scenario.duration = d;
    }
    for n in near_miss_notes(&scene, container.as_deref()) {
        let _ = writeln!(out, "{n}");
    }
    // the frame count from the scene alone, before anything is built
    if let Err(msg) = frames_within_cap(&sc, opts.duration, opts.max_frames) {
        let _ = writeln!(err, "involve run: {scene}: {msg}");
        return EXIT_REFUSED;
    }
    // the meshes' memory from their headers, before any mesh is read (rung AL.11)
    let meshes = sc.mesh_bytes();
    if let Err(msg) = meshes_within_cap(&sc, &meshes) {
        let _ = writeln!(err, "involve run: {scene}: {msg}");
        return EXIT_REFUSED;
    }
    // the address space they and the process need against `ulimit -v`, before any mesh is
    // read (rung AL.12, the owner's Q4 (a)): past the limit an allocation aborts (134)
    if let Err(msg) = address_within_limit(&sc, &meshes, !opts.no_check) {
        let _ = writeln!(err, "involve run: {scene}: {msg}");
        return EXIT_REFUSED;
    }
    if opts.dry_run {
        return dry_run(&sc, &scene, &meshes, opts, out, err);
    }
    // a run into --out DIR also leaves DIR/NAME.isim (rung AG.2), NAME the
    // manifest's name the .isim records, unless --no-pack
    let packed_as = match target {
        Target::Folder(_) if !opts.no_pack => {
            match files::pack_file_name(&files::run_name(&scene, container.as_deref())) {
                Ok(f) => Some(f),
                Err(msg) => {
                    let _ = writeln!(err, "involve run: {scene}: {msg}");
                    return EXIT_DATA;
                }
            }
        }
        _ => None,
    };
    if let Err(f) = runctl::claim(target, packed_as.as_deref(), opts.force, err) {
        let _ = writeln!(err, "involve run: {}", f.message);
        return f.status;
    }
    let mut wrote = false;
    let file = match target {
        Target::Folder(dir) => {
            let code = run_into(&sc, &scene, dir, None, opts, t0, &mut wrote, out, err);
            return match packed_as {
                Some(f) if wrote => pack_folder(
                    dir,
                    &dir.join(f),
                    &scene,
                    container.as_deref(),
                    as_run,
                    code,
                    err,
                ),
                _ => code,
            };
        }
        Target::Sim(file) => file,
    };
    let fname = file
        .file_name()
        .map(|f| f.to_string_lossy().into_owned())
        .unwrap_or_default();
    let work = file.with_file_name(format!(".{fname}.{}.run", std::process::id()));
    let _ = std::fs::remove_dir_all(&work);
    let code = run_into(
        &sc,
        &scene,
        &work,
        Some(file),
        opts,
        t0,
        &mut wrote,
        out,
        err,
    );
    // the scene recorded is the scene as run (rung AG.1): a --duration that
    // differs from the scene's own is written in; an equal one, or none,
    // leaves the recorded bytes as they are
    let packed = files::pack_run(&work, file, &scene, container.as_deref(), as_run);
    let _ = std::fs::remove_dir_all(&work);
    match packed {
        Ok(_) => code,
        Err(e) => {
            let f = Failure::from(e);
            let _ = writeln!(err, "involve run: {}", f.message);
            code.max(f.status)
        }
    }
}

/// The pack of a folder run (rung AG.2): the four files (or a refusal's
/// two) this run just wrote into `dir`, packed into `file`
/// (`DIR/NAME.isim`) as `--out x.isim` packs them, the last write.  A
/// `NAME.isim` already there (`--force`) is removed first, so a pack that
/// fails or is killed leaves no `.isim` that disagrees with the folder,
/// only the `.part` the next claim names.  The status is the run's, or the
/// pack's failure's when larger.
fn pack_folder(
    dir: &std::path::Path,
    file: &std::path::Path,
    scene: &str,
    container: Option<&involve_container::Container>,
    as_run: Option<f64>,
    code: i32,
    err: &mut dyn Write,
) -> i32 {
    if let Err(e) = std::fs::remove_file(file)
        && e.kind() != std::io::ErrorKind::NotFound
    {
        let _ = writeln!(err, "involve run: {}: {e}", file.display());
        return code.max(EXIT_IO);
    }
    match files::pack_run(dir, file, scene, container, as_run) {
        Ok(_) => code,
        Err(e) => {
            let f = Failure::from(e);
            let _ = writeln!(err, "involve run: {}", f.message);
            code.max(f.status)
        }
    }
}

/// Refuses a run of more than `--max-frames` frames (`max_frames`,
/// [`runctl::DEFAULT_MAX_FRAMES`]; or a count that is not finite), naming
/// the count, what sets it and the flag that raises the cap.
fn frames_within_cap(
    sc: &involve_scene::Scene,
    duration: Option<f64>,
    max_frames: usize,
) -> Result<(), String> {
    let t_end = duration.unwrap_or(sc.scenario.duration);
    let rate = sc.scenario.output_rate;
    // frame_count is the frames after the first: the run makes one more
    match involve_tendon::frame_count(sc, duration) {
        Some(n) if n < max_frames => Ok(()),
        n => Err(format!(
            "{t_end} s at {rate} frames/s is {} frames, more than --max-frames {max_frames} \
             allows; lower scenario.duration (or --duration) or scenario.output_rate, or raise \
             --max-frames (at most {})",
            n.map_or_else(|| "a number of".into(), |n| (n + 1).to_string()),
            runctl::MAX_FRAMES_LIMIT
        )),
    }
}

/// Refuses a scene whose meshes would take more than
/// [`involve_scene::stl::MESHES_MOST`] read and indexed (rung AL.11,
/// 1.26.0's item 4; the owner's Q2 (a): a fixed cap, no flag), naming the
/// total, the cap, the largest mesh and what to do.  `meshes` is
/// [`involve_scene::Scene::mesh_bytes`]: sized from the files' headers (an
/// ASCII STL's text), so a scene past the cap is refused before any of its
/// meshes is read.
pub(crate) fn meshes_within_cap(
    sc: &involve_scene::Scene,
    meshes: &[involve_scene::MeshSize],
) -> Result<(), String> {
    let total = involve_scene::MeshSize::total(meshes);
    let cap = involve_scene::stl::MESHES_MOST;
    if total <= cap {
        return Ok(());
    }
    let largest = meshes
        .iter()
        .max_by_key(|m| m.bytes)
        .and_then(|m| {
            let b = sc.bodies.get(m.body)?;
            Some(format!(
                "; the largest, bodies[{}]({}).mesh {}, {} facets",
                m.body,
                b.name,
                sc.mesh_label(b)?,
                m.facets
            ))
        })
        .unwrap_or_default();
    Err(format!(
        "refused: its meshes would take more than the cap: {}{largest}; decimate the largest \
         meshes (fewer facets), or leave a mesh out of a body the run does not need it on",
        meshes_text(meshes)
    ))
}

/// The meshes' memory, as `--dry-run` prints it and a refusal names it
/// ("1 mesh", "2 meshes": rung AL.13, AL.11's verifier's note 4).
pub(crate) fn meshes_text(meshes: &[involve_scene::MeshSize]) -> String {
    use involve_output::estimate::human;
    let facets = meshes.iter().fold(0u64, |t, m| t.saturating_add(m.facets));
    let (total, cap) = (
        involve_scene::MeshSize::total(meshes),
        involve_scene::stl::MESHES_MOST,
    );
    // the bytes beside the rounded sizes: a total just past the cap rounds to the cap's own
    // figure (4.3 GB both)
    format!(
        "meshes {} ({total} B: {} {}, {facets} facets x {} B, each facet with its tree) \
         against the cap {} ({cap} B, involve limits: mesh.memory_most)",
        human(total),
        meshes.len(),
        if meshes.len() == 1 { "mesh" } else { "meshes" },
        involve_scene::stl::FACET_BYTES,
        human(cap)
    )
}

/// Refuses a run whose meshes and floor would need more address space than
/// the process may map (rung AL.12, 1.26.0's item 5; the owner's Q4 (a)):
/// [`involve_output::address::need`] against the soft limit `ulimit -v`
/// sets, read from `/proc/self/limits`.  `checks` is whether the start
/// checks will be made, whose guide judgment holds more a facet than the
/// run, and the largest guide's samples beside it.  No limit, or one not
/// known (not Linux), passes; `--dry-run` says which.  `--no-check` is
/// offered only where its own need is within the limit (attempt 2's
/// verifier's note 4).
fn address_within_limit(
    sc: &involve_scene::Scene,
    meshes: &[involve_scene::MeshSize],
    checks: bool,
) -> Result<(), String> {
    use involve_output::address::{Limit, need};
    let facets = meshes.iter().fold(0u64, |t, m| t.saturating_add(m.facets));
    let limit = involve_output::address::limit();
    let samples = if checks {
        involve_output::address::guide_samples(sc)
    } else {
        0
    };
    let b = match limit {
        Limit::Bytes(b) if need(facets, samples, checks) > b => b,
        Limit::Bytes(_) | Limit::Unlimited | Limit::Unknown => return Ok(()),
    };
    let without = need(facets, 0, false);
    let no_check = if checks && without <= b {
        format!(
            ", or run with --no-check (without the start checks it would need about {})",
            involve_output::estimate::human(without)
        )
    } else {
        String::new()
    };
    Err(format!(
        "refused: the process's address space is limited and the run would need more: {}; \
         raise ulimit -v{no_check}",
        address_text(sc, meshes, checks, limit)
    ))
}

/// The address space a run needs and the process's limit, as `--dry-run`
/// prints them and a refusal names them (rung AL.12).
fn address_text(
    sc: &involve_scene::Scene,
    meshes: &[involve_scene::MeshSize],
    checks: bool,
    limit: involve_output::address::Limit,
) -> String {
    use involve_output::address::{
        ADDRESS_FLOOR, FACET_ADDRESS_CHECKS, FACET_ADDRESS_RUN, Limit, SAMPLE_ADDRESS,
        guide_samples, need,
    };
    use involve_output::estimate::human;
    let facets = meshes.iter().fold(0u64, |t, m| t.saturating_add(m.facets));
    let against = match limit {
        Limit::Bytes(b) => format!("against the limit {} ({b} B, ulimit -v)", human(b)),
        Limit::Unlimited => "against no limit (ulimit -v unlimited)".to_string(),
        Limit::Unknown => "the process's limit is not known on this platform (Linux reads \
                           /proc/self/limits)"
            .to_string(),
    };
    if checks {
        let samples = guide_samples(sc);
        let n = need(facets, samples, true);
        format!(
            "address space {} ({n} B: the floor {ADDRESS_FLOOR} B, {facets} facets x \
             {FACET_ADDRESS_CHECKS} B and the largest guide's {samples} samples x \
             {SAMPLE_ADDRESS} B, with the start checks) {against}",
            human(n)
        )
    } else {
        let n = need(facets, 0, false);
        format!(
            "address space {} ({n} B: the floor {ADDRESS_FLOOR} B and {facets} facets x \
             {FACET_ADDRESS_RUN} B, without the start checks) {against}",
            human(n)
        )
    }
}

/// The frames' memory, as `--dry-run` prints it and a refusal names it.
fn estimate_text(e: &involve_output::estimate::Estimate, limit: u64) -> String {
    use involve_output::estimate::human;
    format!(
        "frame buffers {} ({} frames x ({} trajectory + {} tendon arrays)), writing {} (the \
         largest array, {}, gathered and encoded): {} against --max-memory {}",
        human(e.buffers()),
        e.frames,
        human(e.traj_frame as u64),
        human(e.tendon_frame as u64),
        human(e.writing()),
        human(e.largest_array),
        human(e.total()),
        human(limit)
    )
}

/// `--dry-run`: the start checks made (unless `--no-check`), the route
/// monitor and the model built, as a run makes them, and the frames'
/// memory printed beside what the process holds then; nothing stepped or
/// written.  0, or 2 when the checks refuse the scene or the run would be
/// refused for its memory.  The meshes' total (`meshes`, already held
/// under their cap by `run_one`) is printed beside the frames' (rung
/// AL.11).
fn dry_run(
    sc: &involve_scene::Scene,
    scene: &str,
    meshes: &[involve_scene::MeshSize],
    opts: &RunOpts,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    // the start checks and the route monitor as the run makes them, so
    // that what the process holds now is what the run's would
    if !opts.no_check {
        match checks(sc, scene, None, "run", err) {
            Err(code) => return code,
            Ok(Some(_)) => {
                let _ = writeln!(err, "involve run: {scene}: the start checks refuse it");
                return EXIT_REFUSED;
            }
            Ok(None) => {}
        }
        if design_enforced(sc, opts.design)
            && let Err(code) = design_gate(sc, scene, None, err)
        {
            if code == EXIT_REFUSED {
                let _ = writeln!(err, "involve run: {scene}: the design check refuses it");
            }
            return code;
        }
    }
    let monitor = match involve_monitors::RouteMonitor::new(sc) {
        Ok(m) => m,
        Err(e) => {
            let _ = writeln!(err, "involve run: {scene}: {e}");
            return EXIT_DATA;
        }
    };
    let prepared = match involve_tendon::prepare(sc, opts.duration, None) {
        Ok(p) => p,
        Err(e) => {
            let _ = writeln!(err, "involve run: {scene}: {e}");
            return setup_status(&e);
        }
    };
    let e = involve_output::estimate::estimate(&prepared);
    let _ = writeln!(out, "{scene}: {}", estimate_text(&e, opts.max_memory));
    let _ = writeln!(out, "{scene}: {}", meshes_text(meshes));
    let _ = writeln!(
        out,
        "{scene}: {}",
        address_text(sc, meshes, !opts.no_check, involve_output::address::limit())
    );
    match runctl::resident() {
        Some((now, _)) => {
            let _ = writeln!(
                out,
                "{scene}: the model, built, holds {} now: the run's peak is about {}",
                involve_output::estimate::human(now),
                involve_output::estimate::human(now.saturating_add(e.total()))
            );
        }
        None => {
            let _ = writeln!(
                out,
                "{scene}: the model's own memory is not measured on this platform"
            );
        }
    }
    drop(monitor);
    if e.total() > opts.max_memory {
        let _ = writeln!(
            out,
            "{scene}: a run would be refused: raise --max-memory to run it"
        );
        return EXIT_REFUSED;
    }
    0
}

/// The run of `sc` (from `scene`) into the folder `dir` (see [`run_cmd`]);
/// `sim` the `.isim` it will be packed into, which the messages name
/// instead of the folder.  `wrote` is set when this run wrote its files
/// into `dir` (the four, or a refusal's two): what a folder run's pack
/// packs, never the files an earlier run left (rung AG.2).
#[expect(
    clippy::too_many_arguments,
    reason = "the run's own state, passed once from run_one; a struct would have one use"
)]
#[expect(
    clippy::too_many_lines,
    reason = "the run in the order it happens: checks, model, estimate, steps, files"
)]
fn run_into(
    sc: &involve_scene::Scene,
    scene: &str,
    dir: &std::path::Path,
    sim: Option<&std::path::Path>,
    opts: &RunOpts,
    t0: std::time::Instant,
    wrote: &mut bool,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let (duration, no_check) = (opts.duration, opts.no_check);
    let dir = dir.to_path_buf();
    if let Err(e) = std::fs::create_dir_all(&dir) {
        let _ = writeln!(err, "involve run: {}: {e}", dir.display());
        return EXIT_IO;
    }
    if !no_check {
        match checks(sc, scene, Some(&dir), "run", err) {
            Err(code) => return code,
            Ok(Some(_)) => {
                *wrote = true;
                runctl::remove_stale(&dir, &involve_container::REFUSAL_FILES);
                let shown =
                    sim.map_or_else(|| dir.join("summary.md"), std::path::Path::to_path_buf);
                let _ = writeln!(err, "refused to start; see {}", shown.display());
                return EXIT_REFUSED;
            }
            Ok(None) => {}
        }
    }
    // the design check, when enforced (rung V.7): after the start checks,
    // before anything is built; its WARNs go into summary.md's notes
    let mut design_notes = Vec::new();
    if !no_check && design_enforced(sc, opts.design) {
        match design_gate(sc, scene, Some(&dir), err) {
            Ok(lines) => design_notes = lines,
            Err(code) => {
                if code == EXIT_REFUSED {
                    *wrote = true;
                    runctl::remove_stale(&dir, &involve_container::REFUSAL_FILES);
                    let shown =
                        sim.map_or_else(|| dir.join("summary.md"), std::path::Path::to_path_buf);
                    let _ = writeln!(
                        err,
                        "refused to start (the design check); see {}",
                        shown.display()
                    );
                }
                return code;
            }
        }
    }
    if sc.tendons.is_none() {
        let _ = writeln!(
            err,
            "involve run: {scene} has no tendons section: the particle solver is phase R.P (not ported); \
             the Python engine runs it"
        );
        return EXIT_DATA;
    }
    let mut mon = match involve_monitors::RouteMonitor::new(sc) {
        Ok(m) => m,
        Err(e) => {
            let _ = writeln!(err, "involve run: {scene}: {e}");
            return EXIT_DATA;
        }
    };
    let interval = sc
        .tendons
        .as_ref()
        .map_or(0.0, |t| t.settings.route_interval);
    // an interrupt during the checks: nothing run, nothing written
    if runctl::interrupted() {
        let _ = writeln!(err, "involve run: {scene}: not started: interrupted");
        return EXIT_STOPPED;
    }
    let prepared = match involve_tendon::prepare(sc, duration, None) {
        Ok(p) => p,
        Err(e) => {
            let status = setup_status(&e);
            let _ = writeln!(err, "involve run: {scene}: {e}");
            return status;
        }
    };
    // the frames' memory, before the first frame is made (rung V.4)
    let est = involve_output::estimate::estimate(&prepared);
    if est.total() > opts.max_memory {
        let _ = writeln!(
            err,
            "involve run: {scene}: refused: the frames would take more than the limit: {}; \
             raise it with --max-memory SIZE, or lower the duration or the output rate",
            estimate_text(&est, opts.max_memory)
        );
        return EXIT_REFUSED;
    }
    let t_end = duration.unwrap_or(sc.scenario.duration);
    let mut progress = runctl::Progress::new(opts.progress, t_end);
    let pause_at = runctl::test_pause_step();
    let run = {
        let err = &mut *err;
        prepared.run(
            &mut |sol, last| {
                mon.check(sol, interval, last);
            },
            &mut |sol| {
                let steps = sol.counters.steps;
                runctl::pause_at_step(pause_at, steps);
                progress.tick(sol, err);
                if runctl::interrupted() {
                    return Some("interrupted".into());
                }
                if let Some(n) = opts.max_steps
                    && steps >= n
                {
                    return Some(format!("--max-steps {n} reached"));
                }
                if let Some((raw, w)) = &opts.max_wall
                    && t0.elapsed() >= *w
                {
                    return Some(format!("--max-wall {raw} s reached"));
                }
                None
            },
        )
    };
    progress.clear(err);
    // the run's first regularized step (rung AI.4, 1.24.0's item 2): its event, in time order
    // among the monitors' (`friction_regularized`); none in a run that took none, so its
    // events.csv is the bytes it always was
    if let Some(ev) = soft_event(&run.solver.soft_log) {
        let at = mon.events.partition_point(|e| e.t <= ev.t);
        mon.events.insert(at, ev);
    }
    // the run's first step solved on a thread's push of the step before (rung AM.10, attempt 5:
    // the halving floor's last try recorded as the regularized step is, `push_lagged`); none in
    // a run that took none, so its events.csv is the bytes it always was
    if let Some(ev) = push_lag_event(run.solver.push_lag_first.as_ref()) {
        let at = mon.events.partition_point(|e| e.t <= ev.t);
        mon.events.insert(at, ev);
    }
    // a segment run out stopped the run (rung S.1): its event, the run's last
    if let Some(involve_tendon::Error::RanOut(r)) = &run.error {
        mon.ran_out(r);
    }
    // every file to its .part, fsynced, then all renamed, summary.md last
    // (rung V.4): a kill or a full disk leaves no half file under a final
    // name
    let mut batch = involve_atomic::Batch::new(&dir);
    let mut wall = 0.0;
    let written = batch
        .write_with("trajectory.npz", |w| {
            involve_output::trajectory::write_trajectory(w, &run).map(|_| ())
        })
        .and_then(|()| {
            runctl::pause_in_write();
            batch.write_with("tendon.npz", |w| {
                involve_output::tendon::write_tendon(w, &run).map(|_| ())
            })
        })
        .and_then(|()| {
            wall = t0.elapsed().as_secs_f64();
            batch.write(
                "events.csv",
                involve_output::events::events_csv(&mon.events).as_bytes(),
            )
        })
        .and_then(|()| {
            let route = involve_output::tendon::RouteNotes {
                checks: mon.route_checks,
                cpu: mon.cpu,
                worst: &mon.worst,
            };
            let mut notes = involve_output::tendon::run_notes(&run, &route, wall);
            notes.extend(design_notes.iter().cloned());
            batch.write(
                "summary.md",
                involve_output::events::summary_text(&mon.events, &title(scene, true), &notes)
                    .as_bytes(),
            )
        })
        .and_then(|()| batch.commit());
    runctl::report_peak(err);
    if let Err(e) = written {
        let _ = writeln!(err, "involve run: {e}");
        return EXIT_IO;
    }
    *wrote = true;
    let c = run.solver.counters;
    if let Some(e) = &run.error {
        let _ = writeln!(
            err,
            "involve run: {scene}: stopped at t = {:.6} s: {e}",
            run.solver.t
        );
        return EXIT_STOPPED;
    }
    let shown = sim.map_or_else(|| dir.join("summary.md"), std::path::Path::to_path_buf);
    if let Some(st) = &run.stopped {
        let last = run.traj.last().map_or(0.0, |f| f.t);
        let _ = writeln!(
            err,
            "involve run: {scene}: stopped: {} at t = {:.6} s; every file is written, its frames \
             to t = {last:.6} s ({} frames, {} steps); see {}",
            st.reason,
            st.t,
            run.traj.len(),
            c.steps,
            shown.display()
        );
        return EXIT_STOPPED;
    }
    // Rung M.6 (the stranger's walk 1): a run whose design check did not
    // run says so, since a scene the check would refuse runs by default and
    // nothing else on the terminal tells you.  On stdout, before the run's
    // own line, so that line stays the last; no test or digest holds run's
    // stdout whole (outputs.rs and smoke.rs look for the "-> path" part).
    if no_check {
        let _ = writeln!(
            out,
            "checks skipped (--no-check): neither the start checks nor the design check ran"
        );
    } else if !design_enforced(sc, opts.design) {
        let _ = writeln!(
            out,
            "design check not enforced: the scene does not set design_check (involve run \
             --design, or check --design, runs it)"
        );
    }
    // steps accepted at float64's floor (rung M.4a), named only when there were any
    let floor = if c.at_floor > 0 {
        format!(", {} at float64's floor", c.at_floor)
    } else {
        String::new()
    };
    // steps split at a damped segment coming taut (rung P.1), named only when there were any
    let split = if c.splits > 0 {
        format!(", {} split", c.splits)
    } else {
        String::new()
    };
    // steps the rescue solved (rung H.2; G.3's rescue, and H.3's above the floor), named only when
    // there were any, so a run that never rescues prints the line it always did
    let rescued = if c.rescued > 0 {
        format!(", {} rescued", c.rescued)
    } else {
        String::new()
    };
    // steps the regularized fallback solved (rung AI.4, 1.24.0's item 2), named only when there
    // were any, after the rescued, so a run that never needs it prints the line it always did
    let regularized = if c.regularized > 0 {
        format!(", {} regularized", c.regularized)
    } else {
        String::new()
    };
    // a coplanar patch's steps solved again (rung AI.8, the owner's ruling 3 on its second
    // attempt: shown beside the other fallbacks'), named only when there were any, after the
    // regularized, so a run with no patch prints the line it always did
    let patch = if c.patch_releases + c.patch_splits > 0 {
        format!(
            ", {}",
            counted(c.patch_releases + c.patch_splits, "patch re-solve")
        )
    } else {
        String::new()
    };
    // loaded points let go at their face's border (rung AI.9), named only when there were any,
    // after the patch's, so a run that never lets one go prints the line it always did
    let border = if c.border_crossings + c.border_floor_releases > 0 {
        format!(
            ", {} let go at a border",
            c.border_crossings + c.border_floor_releases
        )
    } else {
        String::new()
    };
    // steps a screw's thread solved on its contacts' push of the step before (rung AM.10,
    // attempt 3: the halving floor's last try, `Counters::push_lagged`), named only when there
    // were any, after the border's, so a run without one prints the line it always did
    let lagged = if c.push_lagged > 0 {
        format!(", {} on a thread's push of the step before", c.push_lagged)
    } else {
        String::new()
    };
    // each count's noun as many as it counts (M.6, the stranger's walk 2:
    // "1 events"); summary.md's own line is an output file and keeps its
    // "event(s)"
    let _ = writeln!(
        out,
        "{}, {}, {} ({} halved, {}, {}{floor}{split}{rescued}{regularized}{patch}{border}{lagged}), {wall:.2} s -> {}",
        counted(run.traj.len(), "frame"),
        counted(mon.events.len(), "event"),
        counted(c.steps, "step"),
        c.halvings,
        counted(c.newton_iters, "Newton iteration"),
        counted(c.least_norm, "least-norm direction"),
        sim.map_or_else(|| dir.join("trajectory.npz"), std::path::Path::to_path_buf)
            .display()
    );
    0
}

/// The `friction_regularized` event (rung AI.4, 1.24.0's item 2: "an event marks the first
/// such step with the row it softened"), None in a run that took no regularized step.  At the
/// first regularized step's end; its `where` the body the softened row moves; its values the
/// row's kind (`row`, its words joined by `_`: `friction`, `contact_friction`,
/// `law_friction`, `coupling_loss`), the value naming its element as that element's own
/// events do (`contact`, `law` or `coupling`; none for a joint's friction, whose body is its
/// `where`), the transition velocity at a row's farthest point (`v_t`, m/s,
/// `SoftLog::vt`) and (rung AM.13) the rigid attempt's worst row at that step, its kind
/// (`rigid_row`) and its element (`rigid_element`), each its words joined by `_` with the
/// quotes dropped, left out where that attempt named none.  Made here rather than among the
/// monitors' events (`involve_monitors::RouteMonitor`), which read the frames: the solver
/// books the step (`involve_tendon::solver::SoftLog`), and the run inserts the event in time
/// order.
#[must_use]
pub fn soft_event(log: &involve_tendon::solver::SoftLog) -> Option<involve_monitors::Event> {
    use involve_monitors::Value;
    let first = log.first.as_ref()?;
    let mut detail = Vec::new();
    let mut body = None;
    if let Some(row) = &first.row {
        detail.push(("row".to_string(), Value::Str(row.kind.replace(' ', "_"))));
        if let Some((k, name)) = &row.named {
            detail.push(((*k).to_string(), Value::Str(name.clone())));
        }
        body = Some(row.body.clone());
    }
    detail.push(("v_t".to_string(), Value::Float(log.vt())));
    // the rigid attempt's worst row (rung AM.13, GitHub #41, triage 0047: booked since AI.4
    // and printed nowhere until 1.26.0), its kind and its element each one word, as `row`'s
    // kind is: spaces to `_`, quotes dropped (`rigid_row=coupling_loss
    // rigid_element=coupling_worm`); left out where that attempt named no row
    if let Some(st) = &first.stalled {
        let word = |s: &str| s.replace('"', "").replace(' ', "_");
        detail.push(("rigid_row".to_string(), Value::Str(word(st.kind))));
        detail.push(("rigid_element".to_string(), Value::Str(word(&st.element))));
    }
    Some(involve_monitors::Event {
        t: first.t,
        monitor: "friction_regularized".into(),
        cable: None,
        body,
        detail,
    })
}

/// The `push_lagged` event (rung AM.10, attempt 5; `docs/model.md`'s screw section): the
/// run's first step that the halving floor's last try solved with a screw's thread reading its
/// contacts' push of the step before (`involve_tendon::solver::PushLagFirst`), None in a run
/// that took none.  At that step's end, on the screw's body, its values the contact pushing it
/// (`contact`), the step (`h`, s, the halving's floor) and how it solved (`how`, `rigid` or
/// `regularized`); made here, beside [`soft_event`], for the same reason.  The screw and the
/// contact are `PushLagFirst::pushed`'s (rung AM.10, attempt 6): the largest push on a thread,
/// never a contact that carried none; where no contact pushed a screw, the event has no body
/// and no `contact`.
#[must_use]
pub fn push_lag_event(
    first: Option<&involve_tendon::solver::PushLagFirst>,
) -> Option<involve_monitors::Event> {
    use involve_monitors::Value;
    let f = first?;
    Some(involve_monitors::Event {
        t: f.t,
        monitor: "push_lagged".into(),
        cable: None,
        body: f.pushed.as_ref().map(|(body, _)| body.clone()),
        // the contact left out where none pushed a screw (rung AM.10, attempt 6), as
        // `contact_open` leaves out its normal
        detail: f
            .pushed
            .as_ref()
            .map(|(_, contact)| ("contact".to_string(), Value::Str(contact.clone())))
            .into_iter()
            .chain([
                ("h".to_string(), Value::Float(f.h)),
                ("how".to_string(), Value::Str(f.how.to_string())),
            ])
            .collect(),
    })
}

/// `n` and its noun, plural but for one: "1 event", "0 events", "6 events".
#[must_use]
pub fn counted(n: usize, noun: &str) -> String {
    if n == 1 {
        format!("1 {noun}")
    } else {
        format!("{n} {noun}s")
    }
}

/// `involve check --json`'s document when the start checks refuse (rung
/// AK.5 of 1.25.0): the count of events, and each guide off its mesh with
/// the patch the fitter finds nearest it (`Hint::json`).
fn refusal_json(events: usize, hints: &[Option<involve_monitors::fit::Hint>]) -> String {
    let list: Vec<String> = hints
        .iter()
        .flatten()
        .map(|h| format!("    {}", h.json()))
        .collect();
    let body = if list.is_empty() {
        "[]".to_string()
    } else {
        format!("[\n{}\n  ]", list.join(",\n"))
    };
    format!("{{\n  \"refused\": {events},\n  \"guide_off_mesh\": {body}\n}}")
}

/// `involve check scene.json [--out DIR] [--design] [--json]`: the start
/// checks (`check.start_checks`: `path_invalid`, then `guides_on_mesh`), as
/// `involve run` makes them before a start, then the design check (rung
/// V.7), its findings a table on stdout (`--json`: a JSON document, and the
/// start checks' line goes to stderr).  Each start-check event is printed on
/// stderr; with `--out`, a refusal's events.csv and summary.md are written
/// into DIR as `involve run` leaves them.  The exit status says what
/// `involve run` would do: 0 the scene may start, 2 refused (by the start
/// checks, or by a design REFUSE when the design check is enforced: the
/// scene's `design_check`, or `--design`), 64 a usage error, 65 the scene
/// is not valid, 74 a file not read or written.
///
/// `--lay` (rung AK.11 of 1.25.0) prints the scene at the lay in place of
/// the design check's findings ([`lay`]): a table, or under `--json` one
/// document; a scene with no `tendons` section says so and exits 0.
#[expect(
    clippy::too_many_lines,
    reason = "one command's flow in its order: the arguments, the scene, the start checks, the \
              lay's refusals, then the lay (rung AK.11) or the design check"
)]
fn check_cmd(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let usage = |err: &mut dyn Write, msg: &str| {
        let _ = writeln!(
            err,
            "involve check: {msg}\nusage: involve check scene.json|x.iscene|x.isim [--out DIR] \
             [--design] [--json] [--lay] [--lay-svg FILE]"
        );
        EXIT_USAGE
    };
    let (mut scene, mut dir) = (None, None);
    let (mut design, mut json, mut lay) = (false, false, false);
    let mut svg: Option<std::path::PathBuf> = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            // a value that starts with `-` is the next option, not a file or a folder
            // (AK.12's verifier's note 2: `--lay-svg --json` wrote a file named
            // `--json`), refused by name (rung AK.13b)
            "--out" => match it.next() {
                Some(d) if d.starts_with('-') => {
                    return usage(err, &format!("--out needs a folder, not the option {d:?}"));
                }
                Some(d) => dir = Some(std::path::PathBuf::from(d)),
                None => return usage(err, "--out needs a folder"),
            },
            "--design" => design = true,
            "--json" => json = true,
            "--lay" => lay = true,
            // rung AK.12: the lay's picture beside it, so --lay-svg is --lay too
            "--lay-svg" => match it.next() {
                Some(f) if f.starts_with('-') => {
                    return usage(
                        err,
                        &format!("--lay-svg needs a file, not the option {f:?}"),
                    );
                }
                Some(f) => {
                    svg = Some(std::path::PathBuf::from(f));
                    lay = true;
                }
                None => return usage(err, "--lay-svg needs a file"),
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
    let Some(scene) = scene else {
        return usage(err, "a scene");
    };
    // rung AK.11 (attempt 1's verifier's note 2): --lay does not run the design check,
    // so a --design beside it would be dropped without a word; refused by name instead
    if lay && design {
        return usage(
            err,
            "--lay does not run the design check, so --design has nothing to judge; \
             drop one of them",
        );
    }
    let (sc, container, scene) = match load_scene(&scene) {
        Ok(x) => x,
        Err(f) => {
            let _ = writeln!(err, "involve check: {}", f.message);
            return f.status;
        }
    };
    // the start checks read every mesh as a run does: held to the same cap first (rung AL.11)
    let meshes = sc.mesh_bytes();
    if let Err(msg) = meshes_within_cap(&sc, &meshes) {
        let _ = writeln!(err, "involve check: {scene}: {msg}");
        return EXIT_REFUSED;
    }
    // and against the process's address-space limit, the checks' figure (rung AL.12)
    if let Err(msg) = address_within_limit(&sc, &meshes, true) {
        let _ = writeln!(err, "involve check: {scene}: {msg}");
        return EXIT_REFUSED;
    }
    // rung AK.11: a scene with no cords lays nothing; said, and not an error (the start
    // checks are a particle scene's own, which `--lay` does not ask for)
    if lay && sc.tendons.is_none() {
        // rung AK.12: the picture is written still, its three views empty, so a
        // status of 0 always means the file is there
        if let Some(file) = &svg
            && let Err(code) = lay::write_svg(&lay::Lay::default(), &scene, file, err)
        {
            return code;
        }
        let _ = write!(out, "{}", lay::untendoned(&scene, json));
        return 0;
    }
    // on stdout, or on stderr beside the start checks' line under --json (and under --lay,
    // whose stdout is the lay)
    for n in near_miss_notes(&scene, container.as_deref()) {
        if json || lay {
            let _ = writeln!(err, "{n}");
        } else {
            let _ = writeln!(out, "{n}");
        }
    }
    match checks_hinted(&sc, &scene, dir.as_deref(), "check", true, err) {
        Err(code) => code,
        Ok(Some((events, hints))) => {
            let _ = writeln!(err, "refused to start: {} event(s)", events.len());
            // under --lay, stdout is the lay's document or nothing (rung AK.11): the
            // events and their hints are on stderr already
            if json && !lay {
                let _ = writeln!(out, "{}", refusal_json(events.len(), &hints));
            }
            EXIT_REFUSED
        }
        Ok(None) => {
            // What `involve run` would refuse before its first step, refused
            // here with run's own words and status (1.1.0, the viewer
            // batch: N.0's finding 2, ruled in N.6).  The case seen: a driven
            // drum with no `inertia`, which the tendon mode takes as zero
            // (not the mesh's, as the particle mode does), so it "moves on
            // its joint with no mass" - check passed it and run refused it
            // (65).  Only a scene the tendon model cannot be built from (its
            // Scene errors, among them since rung S.3 a body's mass from its
            // mesh and density, which check passed and run refused: 1.3.0's
            // item 4): a scene with no `tendons` section is the
            // particle mode's, which check has always judged without one.
            //
            // Rung AJ.4 (GitHub #24, triage 0028): the lay's own refusals
            // too (`involve_tendon::lay_refusals`, the checks `Solver::new`
            // makes as it lays: a pretension count, a spring or force law
            // laid with its ends at one point, a spring whose preload over
            // its stiffness leaves no rest length), which check passed and
            // run refused (65).  They lay no route, so check does not lay
            // twice.
            if sc.tendons.is_some()
                && let Err(e @ involve_tendon::Error::Scene(_)) =
                    involve_tendon::Model::new(&sc, None)
                        .and_then(|m| involve_tendon::lay_refusals(&m))
            {
                // rung AK.11 (attempt 1's verifier's defect 1): under --lay the design
                // check is not run, refused or not, so stdout holds the lay or nothing;
                // the lay's refusal on stderr with its status
                if lay {
                    let _ = writeln!(err, "involve check: {scene}: {e}");
                    return EXIT_DATA;
                }
                if let Some(code) = unbuilt_design_refusals(
                    &sc,
                    &scene,
                    dir.as_deref(),
                    design_enforced(&sc, design),
                    json,
                    out,
                    err,
                ) {
                    return code;
                }
                let _ = writeln!(err, "involve check: {scene}: {e}");
                return EXIT_DATA;
            }
            let pass = format!("{scene}: the start checks pass (path_invalid, guides_on_mesh)");
            if lay {
                // rung AK.11: the lay in place of the design check, its line on stderr
                let _ = writeln!(err, "{pass}");
                return lay::print(&sc, &scene, json, svg.as_deref(), out, err);
            }
            if json {
                let _ = writeln!(err, "{pass}");
            } else {
                let _ = writeln!(out, "{pass}");
            }
            let report = match design_report(&sc, &scene, "check", err) {
                Ok(r) => r,
                Err(code) => return code,
            };
            let enforced = design_enforced(&sc, design);
            if json {
                let _ = write!(out, "{}", report.json(enforced));
            } else {
                let _ = write!(out, "{}", report.table(enforced));
            }
            if enforced && report.refusals().next().is_some() {
                return design_refused(&sc, &scene, dir.as_deref(), report.refusals().count(), err);
            }
            0
        }
    }
}

/// `involve serve`: the viewer's server (the Python server's `serve.py`) on a
/// loopback address, over the roots given - folders, or `.isim` / `.iscene`
/// files, each served alone (rung V.1); a root that is not there is refused
/// (default: the working directory; the Python server's defaults are this workspace's folders,
/// which a design-blind binary does not know).  `--cache DIR` keeps the run
/// index and decimated meshes on disk across restarts (in memory only
/// without it).  The port defaults to `INVOLVE_UI_PORT` or 8790, as
/// serve.py's does.  `--decimate-jobs N` (1 to [`MAX_DECIMATE_JOBS`]) sets
/// how many meshes are decimated at once (default: half the cores, rung
/// V.5).  Serves until SIGINT or SIGTERM, then shuts down gracefully
/// ([`serve_until_signalled`]).
fn serve_cmd(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let usage = |err: &mut dyn Write, msg: &str| {
        let _ = writeln!(
            err,
            "involve serve: {msg}\nusage: involve serve [--port P] [--root DIR|FILE ...] [--cache DIR] [--host H] [--decimate-jobs N]"
        );
        EXIT_USAGE
    };
    let mut port: Option<u16> = None;
    let mut host = "127.0.0.1".to_string();
    let mut roots: Vec<std::path::PathBuf> = Vec::new();
    let mut cache: Option<std::path::PathBuf> = None;
    // the commit for /api/status (the app's title names it, rung N.7)
    let mut config = involve_viewer::config::Config {
        commit: COMMIT.to_string(),
        ..involve_viewer::config::Config::default()
    };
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
            "--host" => host.clone_from(val),
            "--root" => roots.push(val.into()),
            "--cache" => cache = Some(val.into()),
            "--decimate-jobs" => match val.parse::<usize>() {
                Ok(n) if (1..=MAX_DECIMATE_JOBS).contains(&n) => {
                    config.decimation.jobs = n;
                    // the queue follows the slots, as its default does
                    config.decimation.queue = involve_viewer::meshes::Decimation::queue_for(n);
                }
                _ => {
                    return usage(
                        err,
                        &format!("--decimate-jobs {val:?}: a number from 1 to {MAX_DECIMATE_JOBS}"),
                    );
                }
            },
            _ => return usage(err, &format!("unknown argument {flag:?}")),
        }
        i += 2;
    }
    let port = match port.map_or_else(env_port, Ok) {
        Ok(p) => p,
        Err(m) => return usage(err, &m),
    };
    if roots.is_empty() {
        roots.push(".".into());
    }
    // a root is a folder or a container file (rung V.1); anything else
    // would serve nothing, silently
    for r in &roots {
        if r.is_file() && !involve_container::is_container(r) {
            let _ = writeln!(
                err,
                "involve serve: --root {}: a folder or an .isim / .iscene file",
                r.display()
            );
            return EXIT_USAGE;
        }
        if !r.exists() {
            let _ = writeln!(
                err,
                "involve serve: --root {}: no such file or folder",
                r.display()
            );
            return EXIT_IO;
        }
    }
    if !involve_viewer::server::loopback(&host) {
        return usage(
            err,
            &format!("--host {host}: the server has no authentication and binds loopback only"),
        );
    }
    test_shutdown_grace(&mut config);
    let server = match involve_viewer::server::Server::bind_with(&host, port, &roots, cache, config)
    {
        Ok(s) => s,
        Err(e) => {
            let _ = writeln!(err, "involve serve: {e}");
            return EXIT_IO;
        }
    };
    let shown: Vec<String> = roots.iter().map(|r| r.display().to_string()).collect();
    let app = if involve_viewer::assets::built() {
        ""
    } else {
        " [the web app is not built: a placeholder at /]"
    };
    let _ = writeln!(
        out,
        "Involve UI: http://{host}:{}/  (roots: {}){app}",
        server.port,
        shown.join(", ")
    );
    let _ = out.flush();
    serve_until_signalled(&server, "involve serve", err)
}

/// `involve serve`'s port when `--port` is not given: `INVOLVE_UI_PORT`,
/// or [`involve_viewer::server::DEFAULT_PORT`].
fn env_port() -> Result<u16, String> {
    match std::env::var("INVOLVE_UI_PORT") {
        Ok(v) => v
            .parse::<u16>()
            .map_err(|_| format!("INVOLVE_UI_PORT={v:?} is not a port number")),
        Err(std::env::VarError::NotUnicode(v)) => Err(format!(
            "INVOLVE_UI_PORT={:?} is not a port number",
            v.to_string_lossy()
        )),
        Err(std::env::VarError::NotPresent) => Ok(involve_viewer::server::DEFAULT_PORT),
    }
}

/// The most decimations `--decimate-jobs` may run at once: each takes
/// about [`involve_viewer::meshes::BYTES_PER_FACE`] bytes a face, and past
/// the cores more slots only share them.
pub const MAX_DECIMATE_JOBS: usize = 64;

/// `INVOLVE_TEST_SHUTDOWN_GRACE_MS=N`, a hidden test hook (as
/// `INVOLVE_TEST_PANIC` is): the shutdown's grace shortened to N ms, so a
/// test of a request that outlasts it does not wait ten seconds.
fn test_shutdown_grace(config: &mut involve_viewer::config::Config) {
    if let Some(ms) = std::env::var("INVOLVE_TEST_SHUTDOWN_GRACE_MS")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
    {
        config.shutdown_grace = std::time::Duration::from_millis(ms);
    }
}

/// Serves until the first SIGINT or SIGTERM (Windows: Ctrl-C, Ctrl-Break),
/// then shuts down gracefully (rung V.5): the listening socket closed, the
/// requests received answered within the grace
/// ([`involve_viewer::config::SHUTDOWN_GRACE`]), a line on stderr saying
/// so, exit 0 (1 when requests were still being answered at the end of
/// the grace).  A second signal ends the process at once with
/// [`runctl::EXIT_KILLED`] (130).  Without a handler (the platform
/// refused one) the server runs until killed, as before.
pub fn serve_until_signalled(
    server: &involve_viewer::server::Server,
    name: &'static str,
    err: &mut dyn Write,
) -> i32 {
    let handle = server.shutdown_handle();
    let signals = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let seen = signals.clone();
    if let Err(e) = ctrlc::set_handler(move || {
        let n = seen.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
        let mut e = std::io::stderr();
        if n == 1 {
            let _ = writeln!(
                e,
                "{name}: shutting down: answering the requests received (signal again to stop at once)"
            );
            handle.shutdown();
        } else {
            let _ = writeln!(e, "{name}: stopped at once");
            let _ = e.flush();
            std::process::exit(runctl::EXIT_KILLED);
        }
    }) {
        let _ = writeln!(
            err,
            "{name}: no signal handler ({e}): stop it by killing it"
        );
    }
    let stopped = server.run();
    if stopped.abandoned == 0 {
        let _ = writeln!(err, "{name}: stopped: every request received was answered");
        0
    } else {
        let _ = writeln!(
            err,
            "{name}: stopped: {} request(s) still being answered when the grace ({} ms) ran out",
            stopped.abandoned,
            server.app.config().shutdown_grace.as_millis()
        );
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(args: &[&str]) -> (i32, String, String) {
        let args: Vec<String> = args.iter().map(std::string::ToString::to_string).collect();
        let (mut o, mut e) = (Vec::new(), Vec::new());
        let code = main_with(&args, &mut o, &mut e);
        (
            code,
            String::from_utf8(o).unwrap(),
            String::from_utf8(e).unwrap(),
        )
    }

    /// Rung AM.10, attempt 6: the `push_lagged` event names the screw and the contact
    /// `PushLagFirst::pushed` names, and where it names none, no body and no `contact`, rather
    /// than a contact that pushed nothing.
    #[test]
    fn the_push_lagged_event_names_the_pushing_contact_or_none() {
        let mut first = involve_tendon::solver::PushLagFirst {
            t: 0.05,
            h: 4.8828125e-8,
            pushed: Some(("Screw".into(), "lift".into())),
            how: "rigid",
        };
        let e = push_lag_event(Some(&first)).unwrap();
        assert_eq!(
            (e.place(), e.values()),
            (
                "Screw".into(),
                "contact=lift h=4.88281e-08 how=rigid".into()
            )
        );
        first.pushed = None;
        let e = push_lag_event(Some(&first)).unwrap();
        assert_eq!(
            (e.place(), e.values()),
            (String::new(), "h=4.88281e-08 how=rigid".into())
        );
        assert!(push_lag_event(None).is_none());
    }

    #[test]
    fn version_text_names_version_commit_target_and_gpu() {
        let t = version_text(&gpu::Probe::None {
            reason: "test".into(),
        });
        let lines: Vec<&str> = t.lines().collect();
        assert_eq!(lines[0], format!("involve {VERSION}"));
        assert_eq!(lines[1], format!("commit {COMMIT}"));
        assert_eq!(lines[2], format!("target {TARGET}"));
        assert_eq!(lines[3], "gpu: none, CPU (test)");
        // a commit's 12 hex digits, `-dirty` after them when the sources differed from it
        // (rung S.2), or unknown
        let hex = COMMIT.strip_suffix("-dirty").unwrap_or(COMMIT);
        assert!(
            COMMIT == "unknown" || hex.chars().all(|c| c.is_ascii_hexdigit()),
            "{COMMIT}"
        );
    }

    #[test]
    fn usage_errors_are_not_refusals() {
        assert_eq!(run(&[]).0, EXIT_USAGE);
        assert_eq!(run(&["frobnicate"]).0, EXIT_USAGE);
        assert_eq!(run(&["version", "extra"]).0, EXIT_USAGE);
        let (code, out, _) = run(&["help"]);
        assert_eq!(code, 0);
        assert_eq!(out, help::OVERVIEW);
        assert_eq!(run(&["help", "nothing"]).0, EXIT_USAGE);
        assert_eq!(run(&["help", "run", "check"]).0, EXIT_USAGE);
    }

    /// `involve help COMMAND`, `involve COMMAND --help` and `-h` anywhere
    /// among a command's arguments print that command's text, exit 0 and
    /// run nothing (rung V.9: `involve serve --help` used to answer
    /// "--help needs a value").
    #[test]
    fn every_command_answers_help() {
        for (cmd, text) in help::COMMANDS {
            for args in [
                vec!["help", cmd],
                vec![cmd, "--help"],
                vec![cmd, "-h"],
                vec![
                    cmd,
                    "/nonexistent-involve-test/x.json",
                    "--out",
                    "d",
                    "--help",
                ],
            ] {
                let (code, out, err) = run(&args);
                assert_eq!(code, 0, "{args:?}: {err}");
                assert_eq!(out, text, "{args:?}");
                assert!(err.is_empty(), "{args:?}: {err}");
            }
        }
        let (code, out, _) = run(&["--help"]);
        assert_eq!((code, out.as_str()), (0, help::OVERVIEW));
        // no command: the overview on stderr, a usage error
        let (code, out, err) = run(&[]);
        assert_eq!(
            (code, out.as_str(), err.as_str()),
            (EXIT_USAGE, "", help::OVERVIEW)
        );
    }

    /// `involve version --json`: one object with the version, the commit,
    /// the target, the features and the probe; anything else is a usage
    /// error.
    #[test]
    fn version_json_is_a_document() {
        use involve_scene::json::{Json, loads};
        let probe = gpu::Probe::None {
            reason: "test".into(),
        };
        let doc = loads(&version_json(&probe)).unwrap();
        assert_eq!(doc.get("version").and_then(Json::as_str), Some(VERSION));
        assert_eq!(doc.get("commit").and_then(Json::as_str), Some(COMMIT));
        assert_eq!(doc.get("target").and_then(Json::as_str), Some(TARGET));
        let f = doc.get("features").unwrap();
        assert_eq!(f.get("gpu_probe"), Some(&Json::Bool(cfg!(feature = "gpu"))));
        let Some(Json::Array(cpu)) = f.get("cpu") else {
            panic!("features.cpu: {f:?}")
        };
        if cfg!(all(target_arch = "x86_64", target_feature = "avx2")) {
            assert!(cpu.contains(&Json::Str("AVX2".into())), "{cpu:?}");
            assert!(cpu.contains(&Json::Str("FMA".into())), "{cpu:?}");
        }
        let g = doc.get("gpu").unwrap();
        assert_eq!(g.get("probe").and_then(Json::as_str), Some("none"));
        assert_eq!(g.get("reason").and_then(Json::as_str), Some("test"));
        assert_eq!(
            g.get("line").and_then(Json::as_str),
            Some("none, CPU (test)")
        );
        let doc = loads(&version_json(&gpu::Probe::NotBuilt)).unwrap();
        assert_eq!(
            doc.get("gpu")
                .and_then(|g| g.get("probe"))
                .and_then(Json::as_str),
            Some("not built")
        );
        assert_eq!(run(&["version", "--jsn"]).0, EXIT_USAGE);
        assert_eq!(run(&["version", "--json", "x"]).0, EXIT_USAGE);
    }

    /// `--max-frames` takes 1 to 2^32 - 1; anything else is a usage error.
    #[test]
    fn max_frames_is_bounded() {
        for bad in ["0", "-1", "x", "4294967296", "1e3"] {
            let (code, _, err) = run(&["run", "a.json", "--out", "d", "--max-frames", bad]);
            assert_eq!(code, EXIT_USAGE, "{bad}: {err}");
            assert!(
                err.contains("--max-frames needs a number of frames, 1 to 4294967295"),
                "{err}"
            );
        }
        assert_eq!(
            run(&["run", "a.json", "--out", "d", "--max-frames"]).0,
            EXIT_USAGE
        );
    }

    #[test]
    fn run_and_check_usage() {
        assert_eq!(run(&["run", "--out"]).0, EXIT_USAGE);
        assert_eq!(
            run(&["run", "a.json", "--out", "d", "--jobs", "2"]).0,
            EXIT_USAGE
        );
        assert_eq!(
            run(&["run", "a.json", "b.json", "--out", "d", "--jobs", "0"]).0,
            EXIT_USAGE
        );
        assert_eq!(
            run(&[
                "run", "x/a.json", "y/a.json", "x/b.json", "--out", "d", "--jobs", "x"
            ])
            .0,
            EXIT_USAGE
        );
        assert_eq!(
            run(&["run", "a.json", "--out", "d", "--duration", "x"]).0,
            EXIT_USAGE
        );
        assert_eq!(run(&["check"]).0, EXIT_USAGE);
        assert_eq!(run(&["check", "a.json", "--frob"]).0, EXIT_USAGE);
        let (code, _, err) = run(&["check", "/nonexistent-involve-test/scene.json"]);
        assert_eq!(code, EXIT_IO, "{err}");
    }

    #[test]
    fn several_scenes_run_into_named_folders() {
        let v = |a: &[&str]| {
            run_folders(
                &a.iter()
                    .map(std::string::ToString::to_string)
                    .collect::<Vec<_>>(),
            )
        };
        assert_eq!(
            v(&["a/sweep_a.json", "a/sweep_b.json"]).unwrap(),
            ["sweep_a", "sweep_b"]
        );
        assert_eq!(
            v(&["r/mu0.05/scene.json", "r/mu0.06/scene.json", "x.json"]).unwrap(),
            ["mu0.05", "mu0.06", "x"]
        );
        assert!(
            v(&["p/scene.json", "q/p/scene.json"])
                .unwrap_err()
                .contains("both run into")
        );
        assert!(
            v(&["a/x.json", "b/x.json", "c/a.json"])
                .unwrap_err()
                .contains("both run into")
        );
        // two missing scenes: each fails on its own, in the order given, and
        // the status is the worst (74: could not be read)
        let (code, _, err) = run(&[
            "run",
            "/nonexistent-involve-test/a.json",
            "/nonexistent-involve-test/b.json",
            "--out",
            "/nonexistent-involve-test/out",
            "--jobs",
            "2",
        ]);
        assert_eq!(code, EXIT_IO, "{err}");
        let (a, b) = (err.find("a.json").unwrap(), err.find("b.json").unwrap());
        assert!(a < b, "{err}");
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
