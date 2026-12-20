//! The published documentation and examples held to the code (rung V.9),
//! in the fast tier:
//!
//! - `docs/scene-format.md` is what `involve_scene::format::reference`
//!   writes from the scene crate's own tables, byte for byte
//!   (`INVOLVE_WRITE_DOCS=1` rewrites it: `tools/gen_format_docs.sh`);
//! - the format's defaults for the step are the solver's constants;
//! - each scene 1.27.0 shipped as `examples/*.iscene`, a smoke scene
//!   packed by this binary (`involve pack`), runs, and gives the smoke
//!   run's events; or (rung J.8, 1.9.0) its docs example packed, which runs
//!   and gives the events the example's `claims.json` lists (since rung
//!   AN.2 packed here alone: the committed folder is gone);
//! - (rung D.1 of 1.2.1) `docs/viewer.md` and `docs/protocol.md` are
//!   `ui/README.md`'s "Using the viewer" and `ui/PROTOCOL.md` copied in,
//!   `docs/README.md` names every page of the folder, and
//!   `tools/pack_docs.sh`'s tarball is the folder, file for file;
//! - (rung D.2) `docs/cli.md` is what the binary writes: its help, the
//!   flags' numbers from `involve limits --json`, the exit statuses, the
//!   environment variables the crates read, and a session on the docs
//!   folder's capstan (step 3).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::path::{Path, PathBuf};
use std::process::Command;

use involve_scene::format::{FIELDS, Need};

const BIN: &str = env!("CARGO_BIN_EXE_involve");

/// The examples 1.27.0 shipped packed: (name, the smoke run it is packed from).
const EXAMPLES: [(&str, &str); 5] = [
    ("capstan", "T1/capstan_180_mu0.3_x1.01"),
    ("drum", "T1/drum_p1.2mm"),
    ("faults", "T1/faults"),
    ("hang", "T1/hang_down"),
    ("stop", "T1/stop"),
];

/// The examples packed from a docs example (rung J.8, 1.9.0): (name, its
/// folder under `docs/examples/`).  The twisted segment's two, a
/// twisted-string actuator and a sheath's stroke, ship as runs a reader
/// opens without running anything, as the five smoke scenes do; rung AH.9
/// (1.23.0) adds a mechanism from shapes alone, no mesh file.
const DOCS_EXAMPLES: [(&str, &str); 3] = [
    ("shapes", "23-shapes"),
    ("sheath", "12-sheath"),
    ("twisted-string", "11-twisted-string"),
];

fn root() -> PathBuf {
    involve_testkit::repo_root()
}

#[test]
fn the_scene_format_reference_is_what_the_code_writes() {
    let p = root().join("docs/scene-format.md");
    let want = involve_scene::format::reference(involve_geom::consts::ref_fallback_deg());
    if std::env::var_os("INVOLVE_WRITE_DOCS").is_some() {
        std::fs::write(&p, &want).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
        println!("wrote {}", p.display());
        return;
    }
    let have = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    assert!(
        have == want,
        "{} is not what crates/scene/src/format.rs writes: run tools/gen_format_docs.sh",
        p.display()
    );
}

/// Rung P.3 (1.3.1's item 7): the angle within which an axis takes y
/// as its default `ref` is printed from its rule, `REF_FALLBACK_X` (0.9, an
/// axis's x part), as `acos` of it to one decimal: the scene format's page
/// says it twice (a guide's angles, a node's `ref`) and the model page once
/// beside the share, each that figure (25.8; they said 26 and 25.8, typed).
#[test]
fn the_refs_fallback_angle_is_acos_of_its_share() {
    use involve_geom::consts::{REF_FALLBACK_X, ref_fallback_deg};
    let deg = format!("{:.1}", REF_FALLBACK_X.acos().to_degrees());
    assert_eq!(deg, format!("{:.1}", ref_fallback_deg()));
    let format = std::fs::read_to_string(root().join("docs/scene-format.md")).unwrap();
    assert_eq!(
        format.matches(&format!("within {deg} deg of x")).count(),
        2,
        "docs/scene-format.md: the fallback's angle, {deg}"
    );
    assert!(!format.contains(involve_scene::format::REF_FALLBACK_DEG));
    let model = std::fs::read_to_string(root().join("docs/model.md")).unwrap();
    let model = model.split_whitespace().collect::<Vec<_>>().join(" ");
    let said = format!(
        "within {deg} degrees of x (its x part `solver.ref_fallback_x` ({REF_FALLBACK_X}) of its length or more)"
    );
    assert!(model.contains(&said), "docs/model.md does not say {said:?}");
}

/// `docs/limits.md` (rung M.4a) is what `involve_cli::limits::reference`
/// writes from the command's table, byte for byte, as the scene format's
/// page is (`INVOLVE_WRITE_DOCS=1`, `tools/gen_format_docs.sh`).
#[test]
fn the_limits_reference_is_what_the_code_writes() {
    let p = root().join("docs/limits.md");
    let want = involve_cli::limits::reference();
    if std::env::var_os("INVOLVE_WRITE_DOCS").is_some() {
        std::fs::write(&p, &want).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
        println!("wrote {}", p.display());
        return;
    }
    let have = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    assert!(
        have == want,
        "{} is not what crates/cli/src/limits.rs writes: run tools/gen_format_docs.sh",
        p.display()
    );
}

/// `docs/scene.schema.json` (rung AK.8 of 1.25.0) is what `involve schema`
/// prints, byte for byte, and that is what the scene crate's generator
/// writes (`involve_scene::schema::text`) from the tables the format's
/// page is written from (`INVOLVE_WRITE_DOCS=1`, `tools/gen_format_docs.sh`).
#[test]
fn the_scene_schema_is_what_the_code_writes() {
    let p = root().join("docs/scene.schema.json");
    let want = involve_scene::schema::text(involve_geom::consts::ref_fallback_deg())
        .unwrap_or_else(|e| panic!("the schema: {e}"));
    let printed = Command::new(BIN).arg("schema").output().unwrap();
    assert_eq!(printed.status.code(), Some(0), "involve schema");
    assert!(printed.stderr.is_empty(), "involve schema wrote on stderr");
    assert!(
        printed.stdout == want.as_bytes(),
        "involve schema does not print involve_scene::schema::text"
    );
    let usage = Command::new(BIN)
        .args(["schema", "--frob"])
        .output()
        .unwrap();
    assert_eq!(usage.status.code(), Some(64), "involve schema --frob");
    if std::env::var_os("INVOLVE_WRITE_DOCS").is_some() {
        std::fs::write(&p, &want).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
        println!("wrote {}", p.display());
        return;
    }
    let have = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    assert!(
        have == want,
        "{} is not what involve schema prints: run tools/gen_format_docs.sh",
        p.display()
    );
}

/// The defaults the reference states for `tendons.settings` are the
/// solver's own (the scene crate cannot name them: the solver depends on
/// it, not the other way round).
#[test]
fn the_step_defaults_are_the_solvers() {
    let want = [
        (
            "tendons.settings.step",
            format!("{:e}", involve_geom::consts::STEP),
        ),
        (
            "tendons.settings.newton_tol",
            format!("{:e}", involve_geom::consts::NEWTON_TOL),
        ),
        (
            "tendons.settings.newton_max",
            involve_geom::consts::NEWTON_MAX.to_string(),
        ),
    ];
    for (path, value) in want {
        let f = FIELDS.iter().find(|f| f.path == path).unwrap();
        let Need::Default(d) = f.need else {
            panic!("{path}: {:?}", f.need)
        };
        assert_eq!(d, value, "{path}");
    }
}

fn run(args: &[&dyn AsRef<std::ffi::OsStr>]) -> std::process::Output {
    let mut c = Command::new(BIN);
    for a in args {
        c.arg(a);
    }
    c.output().expect("the binary runs")
}

fn ok(o: &std::process::Output, what: &str) {
    assert!(
        o.status.success(),
        "{what}: {:?}\n{}{}",
        o.status,
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
}

/// The files of a folder (not its subfolders), sorted, with their bytes.
fn files(d: &Path) -> Vec<(String, Vec<u8>)> {
    let mut v: Vec<(String, Vec<u8>)> = std::fs::read_dir(d)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.is_file())
        .map(|p| {
            (
                p.file_name().unwrap().to_string_lossy().into_owned(),
                std::fs::read(&p).unwrap(),
            )
        })
        .collect();
    v.sort();
    v
}

/// A run's events as `kind where`, from its `events.csv` bytes.
fn event_rows(csv: &[u8]) -> Vec<String> {
    String::from_utf8_lossy(csv)
        .lines()
        .skip(1)
        .map(|l| {
            let f: Vec<&str> = l.splitn(4, ',').collect();
            format!("{} {}", f[1], f[2])
        })
        .collect()
}

/// Each scene 1.27.0 shipped as `examples/<name>.iscene`, packed by this
/// binary from its source (a smoke scene, or since rung J.8 a docs
/// example), runs from the folder it is in and gives its source's events:
/// the smoke run's `events.csv`, or the docs example's `claims.json` list.
/// Until rung AN.2 the committed file was also held to be that pack byte
/// for byte; the folder is gone, and the release's examples asset is built
/// from the sources (`files.rs`, `the_examples_asset_is_built_from_its_sources`).
#[test]
fn the_shipped_scenes_packed_run_and_give_their_sources_events() {
    let tmp = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "examples");
    // (name, its source folder, the source as the message names it, its events)
    let mut sources: Vec<(&str, PathBuf, String, Vec<String>)> = Vec::new();
    for (name, smoke) in EXAMPLES {
        let src = involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join(smoke);
        let events = event_rows(&std::fs::read(src.join("events.csv")).unwrap());
        sources.push((name, src, format!("the smoke run {smoke}"), events));
    }
    for (name, folder) in DOCS_EXAMPLES {
        let src = root().join("docs/examples").join(folder);
        let claims =
            involve_scene::json::loads(&std::fs::read_to_string(src.join("claims.json")).unwrap())
                .unwrap();
        let events = match claims.get("events") {
            Some(involve_scene::json::Json::Array(xs)) => {
                xs.iter().map(|x| x.as_str().unwrap().to_string()).collect()
            }
            _ => panic!("docs/examples/{folder}/claims.json lists no events"),
        };
        sources.push((name, src, format!("docs/examples/{folder}"), events));
    }
    for (name, src, what, events) in &sources {
        // packed by this binary from its source
        let packed = tmp.join(format!("{name}.iscene"));
        let o = run(&[
            &"pack",
            &src.join("scene.json"),
            &"-o",
            &packed,
            &"--name",
            name,
        ]);
        ok(&o, "pack");
        // runs from the folder it is in, its .isim beside it, and gives
        // its source's events
        let at = tmp.join(name);
        std::fs::create_dir_all(&at).unwrap();
        std::fs::copy(&packed, at.join(format!("{name}.iscene"))).unwrap();
        let o = Command::new(BIN)
            .current_dir(&at)
            .args(["run", &format!("{name}.iscene"), "-q"])
            .output()
            .unwrap();
        ok(&o, &format!("involve run {name}.iscene"));
        let sim = at.join(format!("{name}.isim"));
        let out = at.join("unpacked");
        ok(&run(&[&"unpack", &sim, &"-o", &out]), "unpack");
        let got = files(&out);
        let csv = got
            .iter()
            .find(|(n, _)| n == "events.csv")
            .map(|(_, b)| b.clone())
            .unwrap();
        assert_eq!(
            &event_rows(&csv),
            events,
            "{name}: its events are not {what}'s"
        );
        for f in ["summary.md", "tendon.npz", "trajectory.npz"] {
            assert!(
                got.iter().any(|(n, _)| n == f),
                "{name}: no {f} in the .isim"
            );
        }
    }
    let _ = std::fs::remove_dir_all(&tmp);
}

// ---------------------------------------------------------------------------
// rungs D.1 and D.2 of 1.2.1: the folder `docs/` whole on its own, its
// index, its tarball, and the command line's page.  Each generated page is
// written by its test with `INVOLVE_WRITE_DOCS=1` (tools/gen_format_docs.sh)
// and compared byte for byte otherwise, as the scene format's page is.

/// The text of a file under the repository.
fn read(rel: &str) -> String {
    let p = root().join(rel);
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// With `INVOLVE_WRITE_DOCS` set, writes `want` to `rel`; otherwise fails
/// unless the committed file is `want`, byte for byte, naming `by`.
fn generated(rel: &str, want: &str, by: &str) {
    let p = root().join(rel);
    if std::env::var_os("INVOLVE_WRITE_DOCS").is_some() {
        std::fs::write(&p, want).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
        println!("wrote {}", p.display());
        return;
    }
    let have = read(rel);
    assert!(
        have == want,
        "{rel} is not what {by} writes: run tools/gen_format_docs.sh"
    );
}

/// `docs/viewer.md`: `ui/README.md`'s "Using the viewer" (its level-2
/// section, to the next level-2 heading) word for word under a title and a
/// line saying where it comes from (rung D.1).
fn viewer_page() -> String {
    let src = read("ui/README.md");
    let head = "\n## Using the viewer\n";
    let start = src
        .find(head)
        .expect("ui/README.md has \"## Using the viewer\"")
        + 1;
    let rest = &src[start..];
    let end = rest[1..].find("\n## ").map_or(rest.len(), |e| e + 1);
    format!(
        "# The viewer\n\n<!-- Copied by tools/gen_format_docs.sh (crates/involve/tests/docs.rs) \
         from ui/README.md's \"Using the viewer\", word for word (the PROTOCOL.md it names is \
         protocol.md in this folder). Do not edit: edit ui/README.md and run the script; a test \
         compares this file with its source. -->\n\n{}\n",
        rest[..end].trim_end()
    )
}

/// `docs/protocol.md`: `ui/PROTOCOL.md` word for word, a line under its
/// title saying where it comes from (rung D.1).
fn protocol_page() -> String {
    let src = read("ui/PROTOCOL.md");
    let (title, rest) = src
        .split_once('\n')
        .expect("ui/PROTOCOL.md has a title line");
    format!(
        "{title}\n\n<!-- Copied by tools/gen_format_docs.sh (crates/involve/tests/docs.rs) from \
         ui/PROTOCOL.md, word for word. Do not edit: edit ui/PROTOCOL.md and run the script; a \
         test compares this file with its source. -->\n{rest}"
    )
}

#[test]
fn the_viewer_page_is_ui_readmes_using_the_viewer() {
    generated(
        "docs/viewer.md",
        &viewer_page(),
        "ui/README.md's \"Using the viewer\"",
    );
}

#[test]
fn the_protocol_page_is_ui_protocol_md() {
    generated("docs/protocol.md", &protocol_page(), "ui/PROTOCOL.md");
}

/// The files under a folder, recursively, as paths relative to `base`
/// with `/` between components, sorted.
fn tree(base: &Path, dir: &Path) -> Vec<String> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            out.extend(tree(base, &p));
        } else {
            let rel = p.strip_prefix(base).unwrap();
            let parts: Vec<String> = rel
                .components()
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .collect();
            out.push(parts.join("/"));
        }
    }
    out.sort_by(|a, b| by_name(a, b));
    out
}

/// Two paths in the order `tar --sort=name` lists them: name by name down
/// the folders, so a folder's files come before a sibling whose name
/// extends the folder's (`examples/...` before `examples.md`, rung AN.2),
/// where the strings' own order puts `.` before `/`.
fn by_name(a: &str, b: &str) -> std::cmp::Ordering {
    a.split('/').cmp(b.split('/'))
}

/// `docs/README.md` is the folder's index (rung D.1): every file of the
/// folder is a row of its table, every row is a file of the folder or a
/// page still to come (its row says so and names its rung), and a row says
/// "generated" exactly when its page carries the generator's line.  The
/// folder holds pages (`*.md`), the scene format's JSON Schema
/// (`scene.schema.json`, rung AK.8, its generator's line its `$comment`)
/// and, under `examples/`, the examples: nothing else ships in the tarball.
#[test]
fn the_index_names_every_page_of_the_folder() {
    let docs = root().join("docs");
    let files = tree(&docs, &docs);
    for f in &files {
        // rung AK.8: the scene format's JSON Schema, generated beside its page
        assert!(
            (Path::new(f).extension().is_some_and(|x| x == "md") && !f.contains('/'))
                || f == "scene.schema.json"
                || f.starts_with("examples/"),
            "docs/{f}: the folder holds pages (*.md), scene.schema.json and examples/ only"
        );
    }
    let index = read("docs/README.md");
    // the table's rows: | `name` | ... |
    let rows: Vec<(String, &str)> = index
        .lines()
        .filter_map(|l| {
            let rest = l.strip_prefix("| `")?;
            let (name, _) = rest.split_once('`')?;
            Some((name.to_string(), l))
        })
        .collect();
    assert!(rows.len() >= 6, "docs/README.md has no table of pages");
    for f in files.iter().filter(|f| *f != "README.md") {
        let top = f.split('/').next().unwrap();
        let name = if f.contains('/') {
            format!("{top}/")
        } else {
            f.clone()
        };
        assert!(
            rows.iter().any(|(n, _)| *n == name),
            "docs/{f} is not in docs/README.md's table"
        );
    }
    for (name, row) in &rows {
        let p = docs.join(name.trim_end_matches('/'));
        if !p.exists() {
            assert!(
                row.contains("to come"),
                "docs/README.md names {name}, which is not in the folder and not marked to come"
            );
            continue;
        }
        if p.is_file() {
            let text = std::fs::read_to_string(&p).unwrap();
            let gen_line = text.lines().take(4).any(|l| {
                l.starts_with("<!-- Generated")
                        || l.starts_with("<!-- Copied")
                        // a JSON file says it in its `$comment` (rung AK.8)
                        || l.trim_start().starts_with("\"$comment\": \"Generated")
            });
            assert_eq!(
                row.contains("generated by"),
                gen_line,
                "docs/README.md's row for {name} and the page's own first lines disagree on \
                 whether it is generated: {row}"
            );
        }
    }
}

/// `tools/pack_docs.sh` (rung D.1): the tarball holds the folder's files,
/// each once, under `docs/`, and two packs of one folder are the same bytes.
#[test]
fn the_docs_tarball_holds_the_folder() {
    let tmp = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "docs-tarball");
    let pack = |sub: &str| -> PathBuf {
        let out = tmp.join(sub);
        let o = Command::new("bash")
            .arg(root().join("tools/pack_docs.sh"))
            .arg(&out)
            .arg("0.0.0-test")
            .output()
            .expect("bash runs");
        ok(&o, "tools/pack_docs.sh");
        let f = out.join("involve-0.0.0-test-docs.tar.gz");
        assert_eq!(
            String::from_utf8_lossy(&o.stdout).trim(),
            f.display().to_string(),
            "pack_docs.sh prints the tarball's path"
        );
        f
    };
    let (a, b) = (pack("a"), pack("b"));
    assert!(
        std::fs::read(&a).unwrap() == std::fs::read(&b).unwrap(),
        "two packs of one folder differ: the tarball is not reproducible"
    );
    let o = Command::new("tar")
        .arg("-tzf")
        .arg(&a)
        .output()
        .expect("tar runs");
    ok(&o, "tar -tzf");
    let listing: Vec<String> = String::from_utf8(o.stdout)
        .unwrap()
        .lines()
        .filter(|l| !l.ends_with('/'))
        .map(str::to_string)
        .collect();
    let docs = root().join("docs");
    let want: Vec<String> = tree(&docs, &docs)
        .into_iter()
        .map(|f| format!("docs/{f}"))
        .collect();
    let mut sorted = listing.clone();
    sorted.sort_by(|a, b| by_name(a, b));
    assert_eq!(
        listing, sorted,
        "the tarball's members are not in name order"
    );
    assert_eq!(listing, want, "the tarball's files are not the folder's");
    println!("{} files in the docs tarball", listing.len());
    let _ = std::fs::remove_dir_all(&tmp);
}

// ---------------------------------------------------------------------------
// Rung D.2: `docs/cli.md`, written from what the binary prints: its help,
// `involve limits --json`, and a session run on the docs folder's capstan
// (step 3).

/// The flags whose numbers `involve limits --json` holds: (command, flag,
/// the `section.key`s).  The page shows each key with its value beside the
/// help's own words; `crates/involve/tests/limits.rs` holds each number the
/// help names to the same key.
const FLAG_LIMITS: [(&str, &str, &[&str]); 8] = [
    ("run", "--duration", &["run.duration_most"]),
    ("run", "--max-wall", &["run.max_wall_most"]),
    (
        "run",
        "--max-memory",
        &[
            "run.max_memory_default",
            "run.max_memory_least",
            "run.max_memory_below",
        ],
    ),
    (
        "run",
        "--max-frames",
        &["run.max_frames_default", "run.max_frames_most"],
    ),
    // rung AG.4: the export's cell cap, which these two narrow to
    ("export", "--columns", &["export.cells_most"]),
    ("export", "--frames", &["export.cells_most"]),
    ("serve", "--port", &["server.port_default"]),
    (
        "serve",
        "--decimate-jobs",
        &["server.decimate_jobs_default", "server.decimate_jobs_most"],
    ),
];

/// Keys of `involve limits --json` whose value is this machine's (half its
/// cores): the page shows what the key is, not the value where it was
/// generated, so it is the same page on every machine.
const MACHINE_KEYS: [&str; 1] = ["server.decimate_jobs_default"];

/// The bounds each flag's help states in its own words, beyond the limits
/// table's keys: (command, flag, the help's words).  Each is held to its
/// flag's description, so the page's column is the help's.
const FLAG_BOUNDS: [(&str, &str, &str); 10] = [
    ("run", "--duration", "0 < S <= 3600"),
    ("run", "--jobs", "N one or more"),
    ("run", "--max-steps", "N one or more"),
    ("run", "--max-wall", "0 < S <= 1000000000"),
    ("run", "--max-memory", "at least 1 byte, under 9.2e18 bytes"),
    ("run", "--max-frames", "one or more"),
    ("run", "--quiet", "Not with --progress"),
    ("view", "--port", "0 to 65535"),
    ("serve", "--port", "0 to 65535"),
    ("serve", "--decimate-jobs", "1 to 64"),
];

/// The hidden flags (`involve_cli::help::HIDDEN`): (the command line, what
/// it does, its exit status).  The page lists each, and the generator runs
/// it.
const HIDDEN_FLAGS: [(&str, &str, i32); 1] = [(
    "involve version --panic-for-test",
    "panics on purpose: the test of the hook that turns a bug into exit 70 with where to \
     report it",
    70,
)];

/// The environment variables Involve reads: (name, when, what it does).
/// `every_environment_variable_read_is_on_the_cli_page` finds every one the
/// crates read and fails on one missing here.
const ENVIRONMENT: [(&str, &str, &str); 16] = [
    (
        "INVOLVE_UI_PORT",
        "`involve serve`",
        "the port when `--port` is not given (default: `server.port_default` below); a value that \
         is not a port number is a command-line error (64)",
    ),
    (
        "INVOLVE_NO_BROWSER",
        "`involve view`",
        "set (to anything): print the address and open no browser, as `--no-browser` does",
    ),
    (
        "INVOLVE_TELEMETRY",
        "`involve run` (the solver)",
        "a file path: append the solver's telemetry to it, one JSON object a line (`t`, `name`, \
         `kind`, `value`): each step split at the instant a damped segment came taut \
         (`solver.split`: the step's start and length, the cable and segment, the instant \
         located, the strain there, the solves spent, the bracket's width), each crossing \
         taken whole (`solver.unsplit`: its slack point located within `solver.split_least` of \
         an end, or none found within `solver.split_iters` solves, `at` null), and \
         each of the locate's solves (`solver.locate`), and at the run's end, where any node \
         slid, the nodes' energy terms (`solver.node_terms`: `node`, the drag's work in it, the \
         stored energy damped cords carried over their nodes, booked under `damp`, losses \
         against the tension difference past the solve's resolution (`against`, in `node`), \
         terms within it left to the balance), and each step the solver's rescue was given: at \
         the halving's floor, where the run would otherwise stop, or, for 2^(halvings-1) clock \
         steps after a rescue solved one (rung H.3), at half the step or below, where a rescue \
         that fails leaves the step to be halved again (`solver.rescue`, rung G.3: \
         the step's start and length, whether it was `solved`, the `passes` (3 where its \
         third pass, rung G.3b, rounded the corners of the equations G.3's two could not \
         solve) and the `newton` iterations it spent; a run that needs no rescue has none); \
         the file is made before \
         the run's first \
         step, so it is there and empty when the run has no events; a file that cannot be made \
         or written is said once on stderr (`involve: INVOLVE_TELEMETRY: PATH cannot be opened \
         (...)`, or `written`) and the run goes on without it, exit status unchanged; unset, \
         nothing is written and no run's numbers change either way",
    ),
    (
        "INVOLVE_GIT_COMMIT",
        "building (crates/cli/build.rs)",
        "the commit `involve version` names; default: git's `HEAD` of the source, `-dirty` after \
         it when a tracked file of the binary's sources differs from it, else `unknown` \
         (tools/release.sh sets it: a release is built from `git archive`, which has no .git)",
    ),
    (
        "INVOLVE_APP_DIST",
        "building (crates/viewer/build.rs)",
        "the web app's built folder the binary carries; default: `ui/dist` (tools/build-app.sh \
         makes it; a release build refuses to go on without one)",
    ),
    (
        "INVOLVE_TEST_PAUSE_AT_STEP",
        "`involve run`, a test hook",
        "`N`: hold the run after its step N until an interrupt arrives (two minutes at most)",
    ),
    (
        "INVOLVE_TEST_PAUSE_IN_WRITE",
        "`involve run`, a test hook",
        "`1`: hold the writing after its first file until the process is signalled (two minutes \
         at most)",
    ),
    (
        "INVOLVE_TEST_DISK_BYTES",
        "`involve run`, a test hook",
        "`N`: let the outputs write N bytes, then fail them as a full disk does",
    ),
    (
        "INVOLVE_TEST_REPORT_PEAK",
        "`involve run`, a test hook",
        "`1`: print the process's peak resident memory after the run (Linux)",
    ),
    (
        "INVOLVE_TEST_NO_POSITIONS_REACH",
        "`involve run`, a test hook",
        "set: the float floor's acceptance leaves out the bodies' positions' reach (a test shows a \
         run that needs it); a run's numbers can change or the run stop",
    ),
    (
        "INVOLVE_TEST_CPU_LACKS",
        "every command, a test hook",
        "set: answer as a CPU without AVX2 and FMA would (exit 69), on a CPU that has them",
    ),
    (
        "INVOLVE_TEST_GPU_PANIC",
        "`involve version`, a test hook",
        "set: the GPU probe panics on purpose (the probe's wall answers \"none\")",
    ),
    (
        "INVOLVE_TEST_SHUTDOWN_GRACE_MS",
        "`involve serve` and `view`, a test hook",
        "`N`: the shutdown's grace for requests in flight is N ms",
    ),
    (
        "INVOLVE_TEST_PANIC",
        "`involve serve` and `view`, a test hook",
        "set: a request to `/api/__panic_for_test` panics (answered 500; the server goes on)",
    ),
    (
        "INVOLVE_TEST_SLEEP",
        "`involve serve` and `view`, a test hook",
        "set: a request to `/api/__sleep_for_test` sleeps (the response-time bound's test)",
    ),
    (
        "INVOLVE_TEST_PAUSE_IN_CACHE_WRITE",
        "`involve serve --cache`, a test hook",
        "set: a cache entry's write holds after its first half until the process is killed (two \
         minutes at most)",
    ),
];

/// The arguments the crates pass to `env::var` / `env::var_os` that are
/// not an `"INVOLVE_..."` literal: cargo's own variables in the build
/// scripts, and the names behind a constant or a parameter (each an
/// `INVOLVE_` literal found elsewhere in the same file).
const ENV_OTHER: [&str; 6] = [
    "\"CARGO_MANIFEST_DIR\"",
    "\"OUT_DIR\"",
    "\"TARGET\"",
    "\"PROFILE\"",
    "TEST_LACKS_VAR",
    "name",
];

/// `involve limits --json`, read.
fn limits_doc() -> involve_scene::json::Json {
    let o = run(&[&"limits", &"--json"]);
    ok(&o, "involve limits --json");
    involve_scene::json::loads(&String::from_utf8(o.stdout).unwrap()).unwrap()
}

/// A number as the page writes it: whole numbers in full below 10^15,
/// past that in exponent form (`9.2e18`), others as Rust prints them.
fn number(x: f64) -> String {
    if x.abs() >= 1e15 {
        format!("{x:e}")
    } else {
        format!("{x}")
    }
}

/// A key of `involve limits --json`, `section.key`, with its value and unit.
fn limit(doc: &involve_scene::json::Json, path: &str) -> String {
    let (sec, key) = path.split_once('.').unwrap();
    let e = doc
        .get(sec)
        .and_then(|s| s.get(key))
        .unwrap_or_else(|| panic!("involve limits --json has no {path}"));
    let v = e
        .get("value")
        .and_then(involve_scene::json::Json::as_f64)
        .unwrap();
    let unit = e
        .get("unit")
        .and_then(involve_scene::json::Json::as_str)
        .unwrap_or("");
    let sep = if unit.is_empty() { "" } else { " " };
    if MACHINE_KEYS.contains(&path) {
        let what = e
            .get("what")
            .and_then(involve_scene::json::Json::as_str)
            .unwrap();
        let (_, rule) = what
            .split_once(": ")
            .unwrap_or_else(|| panic!("{path}'s what has no rule after a colon: {what:?}"));
        return format!("`{path}`: {rule} (this machine's)");
    }
    format!("`{path}` = {}{sep}{unit}", number(v))
}

/// One flag of a help text: its names (`-o, --out`), what it takes
/// (`FILE`, several when the help lists the flag twice), its description.
struct Flag {
    names: String,
    long: String,
    takes: Vec<String>,
    text: String,
}

/// The column a help text's flag descriptions start at (two spaces, the
/// flag and its argument padded to 18).
const DESC_COL: usize = 20;

/// The flags of a help text: each line starting `  -` begins one, the
/// lines indented to [`DESC_COL`] continue it.
fn flags(cmd: &str, help: &str) -> Vec<Flag> {
    let mut v: Vec<Flag> = Vec::new();
    let mut open = false;
    for line in help.lines() {
        if line.starts_with("  -") {
            let (spec, desc) = if line.len() > DESC_COL {
                assert!(
                    line.as_bytes()[DESC_COL - 1] == b' ' && line.as_bytes()[DESC_COL] != b' ',
                    "involve {cmd} --help: a flag's description does not start at column \
                     {DESC_COL}: {line:?}"
                );
                (line[2..DESC_COL].trim(), line[DESC_COL..].trim())
            } else {
                (line[2..].trim(), "")
            };
            let (names, takes) = if let Some((short, long)) = spec.rsplit_once(", ") {
                let (l, t) = long.split_once(' ').unwrap_or((long, ""));
                (format!("{short}, {l}"), t.to_string())
            } else {
                let (l, t) = spec.split_once(' ').unwrap_or((spec, ""));
                (l.to_string(), t.to_string())
            };
            let long = names.rsplit(", ").next().unwrap().to_string();
            if let Some(last) = v.last_mut().filter(|f| f.long == long) {
                // the same flag listed again with another argument (run's --out)
                last.takes.push(takes);
                last.text.push(' ');
                last.text.push_str(desc);
            } else {
                v.push(Flag {
                    names,
                    long,
                    takes: if takes.is_empty() {
                        vec![]
                    } else {
                        vec![takes]
                    },
                    text: desc.to_string(),
                });
            }
            open = true;
        } else if open && line.starts_with(&" ".repeat(DESC_COL)) {
            let last = v.last_mut().unwrap();
            last.text.push(' ');
            last.text.push_str(line.trim());
        } else {
            open = false;
        }
    }
    for f in &mut v {
        f.text = f.text.split_whitespace().collect::<Vec<_>>().join(" ");
    }
    v
}

/// A flag's default in its help's own words: the sentence after
/// "Default:", to the first full stop that ends a sentence; "required" or
/// "off" where the help states none.
fn default_of(f: &Flag) -> String {
    if let Some(i) = f.text.find("Default:") {
        let rest = &f.text[i + "Default:".len()..];
        let b = rest.as_bytes();
        let mut end = rest.len();
        for (j, w) in rest.char_indices() {
            if w == '.'
                && (j + 1 == rest.len()
                    || (b[j + 1] == b' ' && b.get(j + 2).is_some_and(u8::is_ascii_uppercase)))
            {
                end = j;
                break;
            }
        }
        return rest[..end].trim().to_string();
    }
    if f.text.contains("(required)") {
        "required".to_string()
    } else if f.takes.is_empty() {
        "off (a switch: given, it is on)".to_string()
    } else {
        "(the help states none)".to_string()
    }
}

/// A table cell: `|` escaped.
fn cell(s: &str) -> String {
    s.replace('|', "\\|")
}

/// The binary run in `dir` with stdout and stderr into one pipe, as a
/// terminal shows them: (what it printed, its exit status).
fn merged(dir: &Path, args: &[&str]) -> (String, i32) {
    use std::io::Read;
    let (mut r, w) = std::io::pipe().unwrap();
    let mut child = {
        let mut c = Command::new(BIN);
        c.current_dir(dir)
            .args(args)
            .env_remove("INVOLVE_NO_BROWSER")
            .env_remove("INVOLVE_UI_PORT")
            .stdout(w.try_clone().unwrap())
            .stderr(w);
        c.spawn().unwrap()
    };
    let mut s = String::new();
    r.read_to_string(&mut s).unwrap();
    let st = child.wait().unwrap();
    (s, st.code().unwrap())
}

/// Each `before` + a decimal number + `after` in `text` with the number
/// replaced by `token`.
fn stable(text: &str, before: &str, after: &str, token: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(i) = rest.find(before) {
        let s = i + before.len();
        let n = rest[s..]
            .find(|c: char| !(c.is_ascii_digit() || c == '.'))
            .unwrap_or(rest.len() - s);
        if n > 0 && rest[s + n..].starts_with(after) {
            out.push_str(&rest[..s]);
            out.push_str(token);
            rest = &rest[s + n..];
        } else {
            out.push_str(&rest[..s]);
            rest = &rest[s..];
        }
    }
    out.push_str(rest);
    out
}

/// A step of the session: the command as typed, what it printed and its
/// exit status, as a block.
fn shown(cmd: &str, printed: &str, code: i32) -> String {
    format!("```\n$ {cmd}\n{printed}```\n\nExit status {code}.\n")
}

/// The worked session on step 3's scene of `docs/building-scenes.md`,
/// `docs/examples/3-capstan/scene.json` (the folder ships it; the fix
/// round after D.4's verification, F4), run by this test in a scratch
/// folder holding a copy of it under `docs/examples/3-capstan/`.  Rung
/// AG.6 put the path first and the loose folder after it: the folder,
/// pack, run, view's address line, export; then check, run --out DIR,
/// unpack, the summary; pack again, limits (`docs_workflow.rs` runs every
/// line again from a copy of `docs/` and holds that order).  Wall times, the port and the build's commit and target are
/// replaced by tokens (the page says so).
#[expect(
    clippy::too_many_lines,
    reason = "the session's steps, in the page's order"
)]
fn session(doc: &involve_scene::json::Json) -> String {
    use std::fmt::Write as _;
    use std::io::BufRead;
    let tmp = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "cli-session");
    let ex = tmp.join("docs/examples/3-capstan");
    std::fs::create_dir_all(&ex).unwrap();
    std::fs::copy(
        root().join("docs/examples/3-capstan/scene.json"),
        ex.join("scene.json"),
    )
    .unwrap();
    let mut s = String::new();
    let step = |s: &mut String, title: &str, words: &str, cmd: &str, args: &[&str]| {
        let (printed, code) = merged(&tmp, args);
        // the export's CSV ends its lines CRLF (RFC 4180): the page shows
        // them as its own lines (rung AG.4)
        let printed = printed.replace("\r\n", "\n");
        let printed = stable(&printed, ", ", " s -> ", "<seconds>");
        let printed = stable(&printed, "wall time ", " s", "<seconds>");
        let printed = stable(&printed, "(", " s CPU)", "<seconds>");
        write!(
            s,
            "### {title}\n\n{words}\n\n{}\n",
            shown(cmd, &printed, code)
        )
        .unwrap();
    };
    // rung AG.6: the path first (the folder, pack, run, view, export),
    // then the loose folder (check, run --out DIR, unpack, the summary)
    let ls = |s: &mut String, dir: &str, words: &str| {
        let names: Vec<String> = files(&tmp.join(dir)).into_iter().map(|(n, _)| n).collect();
        write!(
            s,
            "{words}\n\n```\n$ ls {dir}\n{}\n```\n\n",
            names.join("\n")
        )
        .unwrap();
    };
    s.push_str("### the folder\n\n");
    ls(
        &mut s,
        "docs/examples/3-capstan",
        "A scene's assets are one folder: the scene file and the meshes it names (this one \
         names none).",
    );
    step(
        &mut s,
        "pack",
        "Pack the folder (the scene and every mesh it names) into one file, named `capstan` for \
         the viewer. pack checks the scene first and prints, on stderr, the lines `involve \
         check` prints: the start checks, then the design check's report. The file is written \
         whatever the report says unless the design check is enforced (`--design`, or the \
         scene's `design_check: true`); a start-check event refuses the pack (exit status 2, no \
         file), and `--no-check` packs the scene anyway.",
        "involve pack docs/examples/3-capstan -o capstan.iscene --name capstan",
        &[
            "pack",
            "docs/examples/3-capstan",
            "-o",
            "capstan.iscene",
            "--name",
            "capstan",
        ],
    );
    step(
        &mut s,
        "run",
        "Run it. An `.iscene` runs into the `.isim` of its name beside it, which holds the scene \
         as it ran and the run's four files; the last line counts the frames, events, steps and \
         the wall time.",
        "involve run capstan.iscene",
        &["run", "capstan.iscene"],
    );
    // view: the first line, the address; then the server is stopped
    {
        let (r, w) = std::io::pipe().unwrap();
        let mut child = {
            let mut c = Command::new(BIN);
            c.current_dir(&tmp)
                .args(["view", "capstan.isim", "--no-browser"])
                .stdout(w.try_clone().unwrap())
                .stderr(w);
            c.spawn().unwrap()
        };
        let mut line = String::new();
        std::io::BufReader::new(r).read_line(&mut line).unwrap();
        let _ = child.kill();
        let _ = child.wait();
        assert!(
            line.starts_with("Involve UI: http://127.0.0.1:"),
            "{line:?}"
        );
        let line = stable(&line, "127.0.0.1:", "/", "<port>");
        write!(
            s,
            "### view\n\nServe the run on the loopback address and print it (`--no-browser`: \
             open no browser). The page is at the address; Ctrl-C stops the server.\n\n\
             ```\n$ involve view capstan.isim --no-browser\n{line}```\n\n"
        )
        .unwrap();
    }
    // rung AG.4: a number out of the run without NumPy, the first frames
    // of the cords' tensions as CSV on stdout
    step(
        &mut s,
        "export",
        "Write a table of the run as CSV, here each cord segment's tension (`tendon.npz`'s \
         `tension`, its columns named as `meta.segments` names them) at the first four \
         frames, to standard output (`-o -`; `-o FILE` writes a file). The tables and \
         columns are named as `building-scenes.md`'s claims name them; the numbers are \
         written in full, the line on stderr says what was written. The file's lines end CRLF; \
         they are shown here as lines.",
        "involve export capstan.isim --table tension --frames 0..3 -o -",
        &[
            "export",
            "capstan.isim",
            "--table",
            "tension",
            "--frames",
            "0..3",
            "-o",
            "-",
        ],
    );
    step(
        &mut s,
        "the loose folder: check",
        "While a scene is written, its folder is its authoring form. Judge it without running \
         it: the start checks, then the design check (not enforced here: the scene does not \
         set `design_check`).",
        "involve check docs/examples/3-capstan/scene.json",
        &["check", "docs/examples/3-capstan/scene.json"],
    );
    step(
        &mut s,
        "the loose folder: run --out DIR",
        "Run the loose scene into a folder: the four files loose, and beside them the same run \
         in one file, named as pack names the scene (`--no-pack`: the four files alone).",
        "involve run docs/examples/3-capstan/scene.json --out capstan-run",
        &[
            "run",
            "docs/examples/3-capstan/scene.json",
            "--out",
            "capstan-run",
        ],
    );
    ls(&mut s, "capstan-run", "The folder holds:");
    step(
        &mut s,
        "the loose folder: unpack",
        "Unpack the packed run into a folder to read its files (docs/outputs.md says what each \
         holds): the scene as it ran, to edit, and the run's four files.",
        "involve unpack capstan.isim -o capstan",
        &["unpack", "capstan.isim", "-o", "capstan"],
    );
    ls(&mut s, "capstan", "The folder holds:");
    let summary = std::fs::read_to_string(tmp.join("capstan/summary.md")).unwrap();
    let summary = stable(&summary, "wall time ", " s", "<seconds>");
    let summary = stable(&summary, "(", " s CPU)", "<seconds>");
    write!(
        s,
        "### the summary\n\n`summary.md` is the run in words: the steps, the energy balance, \
         the events (none here).\n\n```\n$ cat capstan/summary.md\n{summary}```\n\n"
    )
    .unwrap();
    step(
        &mut s,
        "pack again",
        "Pack the unpacked scene into one file again. The generator checks that it is the \
         `capstan.iscene` packed first, byte for byte.",
        "involve pack capstan/scene.json -o capstan-again.iscene --name capstan",
        &[
            "pack",
            "capstan/scene.json",
            "-o",
            "capstan-again.iscene",
            "--name",
            "capstan",
        ],
    );
    assert!(
        std::fs::read(tmp.join("capstan-again.iscene")).unwrap()
            == std::fs::read(tmp.join("capstan.iscene")).unwrap(),
        "the capstan unpacked and packed again is not the file packed first"
    );
    // limits: its first block and the run's section (the rest is
    // docs/limits.md)
    let (printed, code) = merged(&tmp, &["limits"]);
    assert_eq!(code, 0);
    let v = doc.get("version").unwrap();
    let commit = v
        .get("commit")
        .and_then(involve_scene::json::Json::as_str)
        .unwrap();
    let target = v
        .get("target")
        .and_then(involve_scene::json::Json::as_str)
        .unwrap();
    let printed = printed
        .replacen(commit, "<commit>", 1)
        .replacen(target, "<target>", 1);
    let blocks: Vec<&str> = printed.trim_end().split("\n\n").collect();
    let at = blocks
        .iter()
        .position(|b| b.starts_with("run:"))
        .expect("involve limits prints a run: block");
    // the sections left out, by name (each block starts `name: ...`)
    let names = |bs: &[&str]| -> String {
        bs.iter()
            .map(|b| b.split(':').next().unwrap())
            .collect::<Vec<_>>()
            .join(", ")
    };
    write!(
        s,
        "### limits\n\nEvery bound and default the binary holds, as text (`--json`: one \
         document). Its first lines and the section on `involve run` are shown here, the \
         other sections left out by name; [limits.md](limits.md) says what every key is.\n\n\
         ```\n$ involve limits\n{}\n\n[... {} ...]\n\n{}\n\n[... {} ...]\n```\n\n\
         Exit status {code}.\n",
        blocks[0],
        names(&blocks[1..at]),
        blocks[at],
        names(&blocks[at + 1..]),
    )
    .unwrap();
    let _ = std::fs::remove_dir_all(&tmp);
    s
}

/// `docs/cli.md`, as the binary writes it (rung D.2).
#[expect(clippy::too_many_lines, reason = "the page's sections, in its order")]
fn cli_page() -> String {
    use std::fmt::Write as _;
    let doc = limits_doc();
    let mut p = String::new();
    p.push_str(
        "# The command line\n\n<!-- Generated by tools/gen_format_docs.sh \
         (crates/involve/tests/docs.rs) from the binary itself: its help \
         (crates/cli/src/help.rs), `involve limits --json` and a session it runs on \
         docs/examples/3-capstan/scene.json. Do not edit: a test compares this file with what the binary \
         writes. -->\n\n",
    );
    p.push_str(
        "Involve is one program, `involve`, with a command for each thing it does. This page \
         is its help, every command's in full, then a table of every flag with its default \
         and the numbers `involve limits --json` holds for it, the exit statuses, the \
         environment variables it reads, and a worked session with the real output. The \
         help is the source: the page is written from what the binary prints, so the two \
         cannot differ.\n\n",
    );
    p.push_str(
        "Contents: [involve](#involve), then each command ([run](#involve-run), \
         [check](#involve-check), [guides](#involve-guides), [view](#involve-view), \
         [serve](#involve-serve), \
         [pack](#involve-pack), [unpack](#involve-unpack), [export](#involve-export), \
         [migrate](#involve-migrate), [version](#involve-version), \
         [limits](#involve-limits), [schema](#involve-schema), [help](#involve-help)), \
         [Flags](#flags), [Exit \
         statuses](#exit-statuses), [Environment](#environment), [A worked \
         session](#a-worked-session).\n\n",
    );
    let top = run(&[&"help"]);
    ok(&top, "involve help");
    // `involve` alone: the same text on stderr, exit 64 (the fix round's F6)
    let bare = run(&[]);
    assert_eq!(bare.status.code(), Some(64), "involve alone");
    assert_eq!(bare.stderr, top.stdout, "involve alone prints the overview");
    write!(
        p,
        "## involve\n\n`involve --help` and `involve help` print this and exit 0; `involve` \
         alone prints it on stderr and exits 64 (no command given).\n\n```\n{}```\n\n",
        String::from_utf8(top.stdout).unwrap()
    )
    .unwrap();
    let mut all: Vec<(&str, Flag)> = Vec::new();
    for (cmd, _) in involve_cli::help::COMMANDS {
        let o = run(&[&"help", &cmd]);
        ok(&o, &format!("involve help {cmd}"));
        let text = String::from_utf8(o.stdout).unwrap();
        let again = run(&[&cmd, &"--help"]);
        assert_eq!(
            String::from_utf8(again.stdout).unwrap(),
            text,
            "involve {cmd} --help is not involve help {cmd}"
        );
        write!(
            p,
            "## involve {cmd}\n\n`involve help {cmd}` (or `involve {cmd} --help`):\n\n```\n{text}```\n\n"
        )
        .unwrap();
        all.extend(flags(cmd, &text).into_iter().map(|f| (cmd, f)));
    }
    for (cmd, flag, _) in FLAG_LIMITS {
        assert!(
            all.iter().any(|(c, f)| *c == cmd && f.long == flag),
            "FLAG_LIMITS names involve {cmd} {flag}, which its help does not list"
        );
    }
    for (cmd, flag, words) in FLAG_BOUNDS {
        assert!(
            all.iter()
                .any(|(c, f)| *c == cmd && f.long == flag && f.text.contains(words)),
            "FLAG_BOUNDS: involve {cmd} {flag}'s help does not say {words:?}"
        );
    }
    p.push_str(
        "## Flags\n\nEvery flag of every command: what it takes, its default in its help's own \
         words, the bounds its help states, and the keys of `involve limits --json` that hold \
         its default and its bounds, with their values (a key whose value is the machine's, \
         its rule). A value out of a flag's bounds is a command-line error (64). Every \
         command also takes `--help` (or `-h`).\n\n\
         | Command | Flag | Takes | Default | Bounds | In `involve limits --json` |\n\
         |---|---|---|---|---|---|\n",
    );
    for (cmd, f) in &all {
        let keys = FLAG_LIMITS
            .iter()
            .find(|(c, l, _)| c == cmd && *l == f.long)
            .map_or_else(String::new, |(_, _, ks)| {
                ks.iter()
                    .map(|k| limit(&doc, k))
                    .collect::<Vec<_>>()
                    .join("; ")
            });
        let takes = f
            .takes
            .iter()
            .map(|t| format!("`{t}`"))
            .collect::<Vec<_>>()
            .join(" or ");
        let bounds = FLAG_BOUNDS
            .iter()
            .find(|(c, l, _)| c == cmd && *l == f.long)
            .map_or("", |(_, _, w)| *w);
        writeln!(
            p,
            "| {cmd} | `{}` | {} | {} | {} | {} |",
            cell(&f.names),
            cell(&takes),
            cell(&default_of(f)),
            cell(bounds),
            cell(&keys)
        )
        .unwrap();
    }
    p.push_str(
        "\n## Exit statuses\n\nThe statuses every command exits with, each with when, as \
         `involve limits --json` lists them (`exit_statuses`); each command's help says which \
         of them it gives.\n\n| Status | When |\n|---|---|\n",
    );
    let Some(involve_scene::json::Json::Object(codes)) = doc.get("exit_statuses") else {
        panic!("involve limits --json has no exit_statuses")
    };
    for (code, when) in codes {
        writeln!(p, "| {code} | {} |", cell(when.as_str().unwrap())).unwrap();
    }
    p.push_str(
        "\n## Environment\n\nThe environment variables Involve reads. The first three are \
         for use; the next two are read when the binary is built from source; the rest are \
         hidden hooks for Involve's own tests, which only make the binary pause, fail or \
         refuse on purpose: never set them in use.\n\n| Variable | Read by | What it does |\n\
         |---|---|---|\n",
    );
    for (name, when, what) in ENVIRONMENT {
        let what = what.replace(
            "`server.port_default` below",
            &limit(&doc, "server.port_default"),
        );
        writeln!(p, "| `{name}` | {when} | {} |", cell(&what)).unwrap();
    }
    p.push_str(
        "\nThe hidden flags, test hooks as those variables are, which no help lists: never \
         use them.\n\n| Command line | What it does | Exit status |\n|---|---|---|\n",
    );
    assert_eq!(
        HIDDEN_FLAGS.len(),
        involve_cli::help::HIDDEN.len(),
        "a hidden flag is not on the page"
    );
    for (line, what, code) in HIDDEN_FLAGS {
        assert!(
            involve_cli::help::HIDDEN.iter().any(|h| line.ends_with(h)),
            "{line} is not a hidden flag"
        );
        let words: Vec<&str> = line.split(' ').skip(1).collect();
        let args: Vec<&dyn AsRef<std::ffi::OsStr>> = words
            .iter()
            .map(|w| w as &dyn AsRef<std::ffi::OsStr>)
            .collect();
        assert_eq!(run(&args).status.code(), Some(code), "{line}");
        writeln!(p, "| `{line}` | {what} | {code} |").unwrap();
    }
    p.push_str(
        "\n## A worked session\n\nStep 3's scene of `building-scenes.md`, \
         `examples/3-capstan/scene.json` of this folder (two cords, each over a fixed round \
         post between two weights, one post rough enough to hold and one too smooth), its \
         folder packed into one file, run, viewed and a table exported: the path a scene \
         takes. Then the loose folder, the authoring form: the scene checked and run into a \
         folder, the packed run unpacked and read, the scene packed again; and the limits \
         printed. The \
         session runs in a folder holding a copy of this folder's \
         `examples/3-capstan/scene.json` as `docs/examples/3-capstan/scene.json`, as the \
         folder that holds `docs/` does: repeat it there. Every line below is what the binary printed when this page \
         was generated, except four kinds of value that change from one run or one build to \
         the next, each replaced by a token: a wall-clock time by `<seconds>`, the port the \
         system picked by `<port>`, the commit and the target the binary was built from by \
         `<commit>` and `<target>`.\n\n",
    );
    p.push_str(&session(&doc));
    p
}

#[test]
fn the_cli_page_is_what_the_binary_writes() {
    generated(
        "docs/cli.md",
        &cli_page(),
        "the binary's help, involve limits --json and the session (crates/involve/tests/docs.rs)",
    );
}

/// Every environment variable the crates read is a row of the page's
/// table, and every row is one they read (rung D.2): each `"INVOLVE_..."`
/// literal in the crates' sources and build scripts (the test kit aside: the
/// tests' own), and every `env::var` / `env::var_os` call's argument either
/// such a literal or one of [`ENV_OTHER`].
#[test]
fn every_environment_variable_read_is_on_the_cli_page() {
    let crates = root().join("crates");
    let mut sources = Vec::new();
    for e in std::fs::read_dir(&crates).unwrap() {
        let c = e.unwrap().path();
        if c.file_name().is_some_and(|n| n == "testkit") {
            continue;
        }
        if c.join("build.rs").is_file() {
            sources.push(c.join("build.rs"));
        }
        if c.join("src").is_dir() {
            sources.extend(
                tree(&c.join("src"), &c.join("src"))
                    .into_iter()
                    .filter(|f| Path::new(f).extension().is_some_and(|x| x == "rs"))
                    .map(|f| c.join("src").join(f)),
            );
        }
    }
    let mut found: Vec<String> = Vec::new();
    for f in &sources {
        let text = std::fs::read_to_string(f).unwrap();
        let mut rest = text.as_str();
        while let Some(i) = rest.find("\"INVOLVE_") {
            let tail = &rest[i + 1..];
            let end = tail
                .find(|c: char| !(c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'))
                .unwrap_or(tail.len());
            let compile_time = rest[..i].ends_with("env!(");
            if tail[end..].starts_with('"') && !compile_time {
                found.push(tail[..end].to_string());
            }
            rest = &tail[end..];
        }
        for call in ["env::var(", "env::var_os("] {
            let mut rest = text.as_str();
            while let Some(i) = rest.find(call) {
                let arg = &rest[i + call.len()..];
                let arg = &arg[..arg.find(')').unwrap()];
                assert!(
                    arg.starts_with("\"INVOLVE_") || ENV_OTHER.contains(&arg),
                    "{}: {call}{arg}): an environment variable docs/cli.md does not know",
                    f.display()
                );
                rest = &rest[i + call.len()..];
            }
        }
    }
    found.sort();
    found.dedup();
    let mut table: Vec<String> = ENVIRONMENT.iter().map(|(n, _, _)| n.to_string()).collect();
    table.sort();
    assert_eq!(
        found, table,
        "the INVOLVE_ variables the crates read are not the page's table (docs.rs, ENVIRONMENT)"
    );
}

/// The paths `git ls-files` lists, `/`-separated (the tree a checkout
/// holds, not what a build or a fetch left beside it: `target/`, `out/`,
/// `reference/`).
fn tracked() -> Vec<String> {
    let o = std::process::Command::new("git")
        .arg("-C")
        .arg(root())
        .args(["ls-files", "-z"])
        .output()
        .expect("git runs");
    assert!(
        o.status.success(),
        "git ls-files: {}",
        String::from_utf8_lossy(&o.stderr)
    );
    String::from_utf8(o.stdout)
        .unwrap()
        .split('\0')
        .filter(|p| !p.is_empty())
        .map(str::to_owned)
        .collect()
}

/// The entries `tracked` holds at `depth` (1: `README.md`, `crates`; 2:
/// `crates/scene`), each a folder's name with a trailing `/`.
fn tracked_at(paths: &[String], depth: usize) -> std::collections::BTreeSet<String> {
    paths
        .iter()
        .filter_map(|p| {
            let parts: Vec<&str> = p.split('/').collect();
            (parts.len() >= depth).then(|| {
                let name = parts[..depth].join("/");
                if parts.len() > depth {
                    format!("{name}/")
                } else {
                    name
                }
            })
        })
        .collect()
}

/// A layout block's rows: each line that does not start with a space,
/// its first column (up to two spaces) split at `, `, and the row's text
/// with its continuation lines.
fn layout_rows(block: &str) -> Vec<(Vec<String>, String)> {
    let mut rows: Vec<(Vec<String>, String)> = Vec::new();
    for line in block.lines() {
        if line.starts_with(' ') {
            if let Some(r) = rows.last_mut() {
                r.1.push(' ');
                r.1.push_str(line.trim());
            }
            continue;
        }
        let (names, rest) = line.split_once("  ").unwrap_or((line, ""));
        rows.push((
            names.split(", ").map(str::to_owned).collect(),
            rest.trim().to_owned(),
        ));
    }
    rows
}

/// Rung AN.3 (2.0.0's item 1): CONTRIBUTING's "Layout" is the tree.  Every
/// crate, every top-level entry (dot-entries aside), every entry of
/// `tests/` and of `clients/` has a row; every row names an entry the tree
/// tracks (a crate as `crates/<name>`, a folder with its `/`), but a row
/// that says it is git-ignored; and the `tools/` row names every script in
/// `tools/`.  A folder moved or a script added without its row fails here.
#[test]
fn the_layout_is_the_tree() {
    let text = read("CONTRIBUTING.md");
    let section = text
        .split("\n## Layout\n")
        .nth(1)
        .expect("CONTRIBUTING.md: a \"## Layout\" section");
    let block = section
        .split("```\n")
        .nth(1)
        .expect("the Layout section's code block");
    let rows = layout_rows(block);
    let named: std::collections::BTreeSet<String> =
        rows.iter().flat_map(|(n, _)| n.iter().cloned()).collect();
    let paths = tracked();
    let top = tracked_at(&paths, 1);
    let second = tracked_at(&paths, 2);
    let mut want = std::collections::BTreeSet::new();
    for e in &top {
        if e.starts_with('.') || ["crates/", "tests/", "clients/"].contains(&e.as_str()) {
            continue;
        }
        want.insert(e.clone());
    }
    for e in &second {
        if let Some(c) = e.strip_prefix("crates/") {
            want.insert(format!("crates/{}", c.trim_end_matches('/')));
        } else if e.starts_with("tests/") || e.starts_with("clients/") {
            want.insert(e.clone());
        }
    }
    let missing: Vec<&String> = want.iter().filter(|e| !named.contains(*e)).collect();
    assert!(
        missing.is_empty(),
        "CONTRIBUTING.md's Layout has no row for {missing:?}"
    );
    let mut unknown = Vec::new();
    for (names, what) in &rows {
        if what.starts_with("(git-ignored)") {
            continue;
        }
        for n in names {
            let there = if let Some(c) = n.strip_prefix("crates/") {
                second.contains(&format!("crates/{c}/"))
            } else if n.ends_with('/') {
                top.contains(n) || second.contains(n)
            } else {
                paths.contains(n)
            };
            if !there {
                unknown.push(n.clone());
            }
        }
    }
    assert!(
        unknown.is_empty(),
        "CONTRIBUTING.md's Layout names what the tree does not hold: {unknown:?}"
    );
    let tools = rows
        .iter()
        .find(|(n, _)| n.iter().any(|x| x == "tools/"))
        .map(|(_, w)| w.clone())
        .expect("a tools/ row");
    // the row's script names as a set of whole words (rung AN.4, AN.3's verifier's note 9): a
    // substring match let a script whose name is part of another's (`pack.sh` in `pack_docs.sh`)
    // pass unlisted, so the row is split on what cannot be in a file name and its words ending in
    // a script's extension are compared, both ways, with the scripts the tree tracks in `tools/`
    let named_scripts: std::collections::BTreeSet<&str> = tools
        .split(|c: char| !(c.is_ascii_alphanumeric() || "._-".contains(c)))
        .filter(|w| {
            std::path::Path::new(w)
                .extension()
                .is_some_and(|e| e == "sh" || e == "py")
        })
        .collect();
    let scripts: std::collections::BTreeSet<&str> = paths
        .iter()
        .filter(|p| p.starts_with("tools/") && p.matches('/').count() == 1)
        .map(|p| p.trim_start_matches("tools/"))
        .collect();
    let unnamed: Vec<&&str> = scripts.difference(&named_scripts).collect();
    assert!(
        unnamed.is_empty(),
        "the Layout's tools/ row does not name {unnamed:?}"
    );
    let stray: Vec<&&str> = named_scripts.difference(&scripts).collect();
    assert!(
        stray.is_empty(),
        "the Layout's tools/ row names scripts tools/ does not hold: {stray:?}"
    );
}

/// Rung AN.3: README's map of the repository has a row for each top-level
/// folder the tree tracks (dot-folders aside) and names no other.
#[test]
fn the_readmes_map_is_the_trees_folders() {
    let text = read("README.md");
    let section = text
        .split("\n## The repository\n")
        .nth(1)
        .expect("README.md: a \"## The repository\" section");
    let section = section.split("\n## ").next().unwrap();
    let rows: std::collections::BTreeSet<String> = section
        .lines()
        .filter_map(|l| l.strip_prefix("| `"))
        .filter_map(|l| l.split_once('`').map(|(n, _)| n.to_owned()))
        .collect();
    let folders: std::collections::BTreeSet<String> = tracked_at(&tracked(), 1)
        .into_iter()
        .filter(|e| e.ends_with('/') && !e.starts_with('.'))
        .collect();
    assert_eq!(
        rows, folders,
        "README.md's map against the tree's top-level folders"
    );
}
