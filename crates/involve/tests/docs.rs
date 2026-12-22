//! The published documentation and examples held to the code (rung V.9),
//! in the fast tier:
//!
//! - `docs/scene-format.md` is what `involve_scene::format::reference`
//!   writes from the scene crate's own tables, byte for byte
//!   (`INVOLVE_WRITE_DOCS=1` rewrites it: `tools/gen_format_docs.sh`), and
//!   (rung AN.7) `docs/migrating.md` what `involve_scene::migrate::page`
//!   writes;
//! - the format's defaults for the step are the solver's constants;
//! - each scene 1.27.0 shipped as `examples/*.iscene`, a smoke scene
//!   packed by this binary (`involve pack`), runs, and gives the smoke
//!   run's events; or (rung J.8, 1.9.0) its docs example packed, which runs
//!   and gives the events the example's `claims.json` lists (since rung
//!   AN.2 packed here alone: the committed folder is gone);
//! - (rung D.1 of 1.2.1) `docs/viewer.md` and `docs/protocol.md` are
//!   `ui/README.md`'s "Using the viewer" and `ui/PROTOCOL.md` copied in,
//!   `docs/README.md` names every page of the folder, and (rung AN.15b)
//!   `tools/pack_release.sh`'s archive is one folder holding the binary,
//!   the docs folder file for file and the examples, and (rung AN.15c)
//!   README's Download section and `docs/install.md` name its assets
//!   and nothing else, with no version number in the README's commands;
//! - (rung D.2) `docs/cli.md` is what the binary writes: its help, the
//!   flags' numbers from `involve limits --json`, the exit statuses, the
//!   environment variables the crates read, and a session on the docs
//!   folder's capstan (step 3).
//! - (rung AO.1) no public page (the README, the notes beside it, the
//!   `docs/` folder, the viewer's README and protocol, the VS Code
//!   extension's README) cites the development record: no rung's name and
//!   none of its words, the pages still to be scrubbed listed with why;
//! - (2.0.2) nor does the source: `crates/`, `ui/src/`, `ui/e2e/`,
//!   `fuzz/`, `tools/`, `.github/` and the prose under `tests/`, with the
//!   workshop's own words besides, its exclusions and the paths still to
//!   be scrubbed listed with why.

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

/// Rung AN.7: `docs/migrating.md`, the one page that names the layout of
/// versions 1 to 18, is what `involve_scene::migrate::page` writes from
/// `involve migrate`'s own tables, byte for byte (`INVOLVE_WRITE_DOCS=1`
/// rewrites it: `tools/gen_format_docs.sh`).
#[test]
fn the_migration_page_is_what_the_code_writes() {
    let p = root().join("docs/migrating.md");
    let want = involve_scene::migrate::page();
    if std::env::var_os("INVOLVE_WRITE_DOCS").is_some() {
        std::fs::write(&p, &want).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
        println!("wrote {}", p.display());
        return;
    }
    let have = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    assert!(
        have == want,
        "{} is not what crates/scene/src/migrate.rs writes: run tools/gen_format_docs.sh",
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
        ("solver.step", format!("{:e}", involve_geom::consts::STEP)),
        (
            "solver.newton_tol",
            format!("{:e}", involve_geom::consts::NEWTON_TOL),
        ),
        (
            "solver.newton_max",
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
/// for byte; the folder is gone, and the release folder's `examples/` is built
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

/// What the release's folder holds at its root (rung AN.15b, 2.0.0's item
/// 6b): the binary, the four files beside it, and the two folders.  The
/// list is the rule `tools/pack_release.sh` is held to, written here and
/// not read from the script, so a file the script adds to the root fails
/// `the_release_archive_is_one_folder` until this list (and the pages
/// that say what the folder holds) say so too.
const RELEASE_ROOT: [&str; 7] = [
    "CHANGELOG.md",
    "LICENSE",
    "NOTICE",
    "README.md",
    "docs",
    "examples",
    "involve",
];

/// `tools/pack_release.sh SHIPPED TARGET 0.0.0-test OUT`, the examples
/// packed by this binary (`INVOLVE_BIN`): the archive's path (its name the
/// script's `--name`).  `SHIPPED` is a small stand-in for the binary that
/// ships: the script copies it and runs it not, and this test binary is a
/// debug build of 200 MB, whose four packs took 97 s of the test's time
/// on this host, where a stand-in leaves the examples' packing alone.
fn pack_release(shipped: &Path, target: &str, out: &Path) -> PathBuf {
    let script = root().join("tools/pack_release.sh");
    let o = Command::new("bash")
        .arg(&script)
        .args(["--name", target])
        .output()
        .expect("bash runs");
    ok(&o, "tools/pack_release.sh --name");
    let name = String::from_utf8(o.stdout).unwrap().trim().to_string();
    let o = Command::new("bash")
        .arg(&script)
        .arg(shipped)
        .args([target, "0.0.0-test"])
        .arg(out)
        .env("INVOLVE_BIN", BIN)
        .env_remove("INVOLVE_EXAMPLES_MAX_BYTES")
        .output()
        .expect("bash runs");
    ok(&o, "tools/pack_release.sh");
    let f = out.join(&name);
    let line = String::from_utf8_lossy(&o.stdout).trim().to_string();
    assert!(
        line.starts_with(&format!("{} ", f.display())),
        "pack_release.sh prints the archive's path first: {line}"
    );
    println!("{line}");
    f
}

/// An archive's member files (not its folders), in its own order: `tar
/// -tzf` for a `.tar.gz`, Python's zipfile for a `.zip` (the writer
/// `tools/pack_release.sh` uses).
fn members(archive: &Path) -> Vec<String> {
    let o = if archive.extension().is_some_and(|e| e == "zip") {
        Command::new("python3")
            .args([
                "-I",
                "-c",
                "import sys, zipfile; print('\\n'.join(zipfile.ZipFile(sys.argv[1]).namelist()))",
            ])
            .arg(archive)
            .output()
            .expect("python3 runs")
    } else {
        Command::new("tar")
            .arg("-tzf")
            .arg(archive)
            .output()
            .expect("tar runs")
    };
    ok(&o, "listing the archive");
    String::from_utf8(o.stdout)
        .unwrap()
        .lines()
        .filter(|l| !l.is_empty() && !l.ends_with('/'))
        .map(str::to_string)
        .collect()
}

/// Rung AN.15b (2.0.0's item 6b; until then rung D.1's docs tarball): the
/// release of a platform is one archive, `tools/pack_release.sh`'s, which
/// unpacks to one folder `involve-<version>/` holding the binary as
/// `involve` (`involve.exe` on Windows), `README.md`, `CHANGELOG.md`,
/// `LICENSE`, `NOTICE`, `docs/` (the folder's files, file for file, each
/// the same bytes) and `examples/` (what `tools/pack_examples.sh` writes,
/// file for file), and nothing else at its root; two packs of one tree
/// are the same bytes, the `.tar.gz` and the `.zip`; and `--names` prints
/// the four assets' names, one a line, and nothing else.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one walk over the archive: its names, its bytes twice, its root, its two folders"
)]
fn the_release_archive_is_one_folder() {
    let tmp = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "release-archive");
    let o = Command::new("bash")
        .arg(root().join("tools/pack_release.sh"))
        .arg("--names")
        .output()
        .expect("bash runs");
    ok(&o, "tools/pack_release.sh --names");
    assert_eq!(
        String::from_utf8(o.stdout).unwrap(),
        "involve-linux-x86_64.tar.gz\ninvolve-linux-arm64.tar.gz\n\
         involve-macos-arm64.tar.gz\ninvolve-windows-x86_64.zip\n",
        "--names prints the four assets, one a line, and nothing else"
    );
    let shipped = tmp.join("shipped");
    std::fs::write(
        &shipped,
        b"#!/bin/sh\necho \"a stand-in for the binary that ships, run with: $*\"\n",
    )
    .unwrap();
    let linux = "x86_64-unknown-linux-gnu";
    let windows = "x86_64-pc-windows-msvc";
    let (a, b) = (
        pack_release(&shipped, linux, &tmp.join("a")),
        pack_release(&shipped, linux, &tmp.join("b")),
    );
    assert!(
        std::fs::read(&a).unwrap() == std::fs::read(&b).unwrap(),
        "two packs of one tree differ: the archive is not reproducible"
    );
    let (za, zb) = (
        pack_release(&shipped, windows, &tmp.join("a")),
        pack_release(&shipped, windows, &tmp.join("b")),
    );
    assert!(
        std::fs::read(&za).unwrap() == std::fs::read(&zb).unwrap(),
        "two packs of one tree differ: the zip is not reproducible"
    );
    let folder = "involve-0.0.0-test/";
    let listing = members(&a);
    let mut sorted = listing.clone();
    sorted.sort_by(|x, y| by_name(x, y));
    assert_eq!(
        listing, sorted,
        "the archive's members are not in name order"
    );
    // the root: one folder, and in it the rule's names alone
    let mut top: Vec<&str> = listing
        .iter()
        .map(|m| {
            m.strip_prefix(folder)
                .unwrap_or_else(|| panic!("{m} is not under {folder}"))
                .split('/')
                .next()
                .unwrap()
        })
        .collect();
    top.dedup();
    assert_eq!(
        top, RELEASE_ROOT,
        "the folder's root holds what the release's rule says, and nothing else"
    );
    // the Windows archive: the same files, the binary named involve.exe
    let zip: Vec<String> = members(&za)
        .into_iter()
        .map(|m| m.replace("involve.exe", "involve"))
        .collect();
    assert_eq!(
        zip, listing,
        "the zip holds what the tar.gz holds, the binary as involve.exe"
    );
    // rung AN.15c: README's Linux block, run as written in a fresh folder
    // with its first command (the download) replaced by a copy of the
    // archive, runs the binary it unpacked with `version`
    let block = &download_blocks()[0];
    assert!(
        block[0].contains(&format!("{DOWNLOAD}involve-linux-x86_64.tar.gz")),
        "README's first block is the x86-64 Linux one: {block:?}"
    );
    let fresh = tmp.join("readme-linux");
    std::fs::create_dir_all(&fresh).unwrap();
    std::fs::copy(&a, fresh.join(a.file_name().unwrap())).unwrap();
    let o = Command::new("bash")
        .args(["-euc", &block[1..].join("\n")])
        .current_dir(&fresh)
        .output()
        .expect("bash runs");
    ok(&o, "README's Linux block");
    assert_eq!(
        String::from_utf8(o.stdout).unwrap(),
        "a stand-in for the binary that ships, run with: version\n",
        "README's Linux block does not end running the unpacked binary's `version`"
    );
    let un = tmp.join("unpacked");
    std::fs::create_dir_all(&un).unwrap();
    let o = Command::new("tar")
        .arg("-xzf")
        .arg(&a)
        .arg("-C")
        .arg(&un)
        .output()
        .expect("tar runs");
    ok(&o, "tar -xzf");
    let got = un.join(folder);
    assert!(
        std::fs::read(got.join("involve")).unwrap() == std::fs::read(&shipped).unwrap(),
        "the folder's involve is the binary packed"
    );
    for f in ["README.md", "CHANGELOG.md", "LICENSE", "NOTICE"] {
        assert!(
            std::fs::read(got.join(f)).unwrap() == std::fs::read(root().join(f)).unwrap(),
            "the folder's {f} is the tree's"
        );
    }
    // docs/: the folder's files, file for file
    let docs = root().join("docs");
    let want = tree(&docs, &docs);
    assert_eq!(
        tree(&got.join("docs"), &got.join("docs")),
        want,
        "the archive's docs/ files are not the folder's"
    );
    for f in &want {
        assert!(
            std::fs::read(got.join("docs").join(f)).unwrap()
                == std::fs::read(docs.join(f)).unwrap(),
            "the archive's docs/{f} is not the folder's bytes"
        );
    }
    // examples/: what tools/pack_examples.sh writes, file for file
    let ex = tmp.join("examples-alone");
    let o = Command::new("bash")
        .arg(root().join("tools/pack_examples.sh"))
        .arg(&ex)
        .env("INVOLVE_BIN", BIN)
        .env_remove("INVOLVE_EXAMPLES_MAX_BYTES")
        .output()
        .expect("bash runs");
    ok(&o, "tools/pack_examples.sh");
    let (alone, packed) = (ex.join("examples"), got.join("examples"));
    let files = tree(&alone, &alone);
    assert!(
        files.iter().any(|f| f == "README.md"),
        "pack_examples.sh writes the page"
    );
    assert_eq!(
        tree(&packed, &packed),
        files,
        "the archive's examples/ is not what pack_examples.sh writes"
    );
    for f in &files {
        assert!(
            std::fs::read(packed.join(f)).unwrap() == std::fs::read(alone.join(f)).unwrap(),
            "the archive's examples/{f} is not pack_examples.sh's bytes"
        );
    }
    println!(
        "{} files in the archive, {} under docs/, {} under examples/",
        listing.len(),
        want.len(),
        files.len()
    );
    let _ = std::fs::remove_dir_all(&tmp);
}

/// Where a release's assets are fetched from: the newest release's, by
/// the asset's name (rung AN.15c), so the README's links never go stale.
const DOWNLOAD: &str = "https://github.com/owls-on-wires/involve/releases/latest/download/";

/// `tools/pack_release.sh --names`: the four assets' names, the one place
/// they live (decision 14 of 2.0.0).
fn release_names() -> Vec<String> {
    let o = Command::new("bash")
        .arg(root().join("tools/pack_release.sh"))
        .arg("--names")
        .output()
        .expect("bash runs");
    ok(&o, "tools/pack_release.sh --names");
    String::from_utf8(o.stdout)
        .unwrap()
        .lines()
        .map(str::to_string)
        .collect()
}

/// README.md's `## Download` section, from its heading to the next
/// level-2 heading.
fn readme_download() -> String {
    let text = read("README.md");
    let at = text
        .find("\n## Download\n")
        .expect("README.md has \"## Download\"");
    let rest = &text[at + 1..];
    let end = rest[3..].find("\n## ").map_or(rest.len(), |e| e + 4);
    rest[..end].to_string()
}

/// The commands of each fenced block of README's Download section, in
/// order: a block's non-empty lines.
fn download_blocks() -> Vec<Vec<String>> {
    let mut blocks = Vec::new();
    let mut open: Option<Vec<String>> = None;
    for line in readme_download().lines() {
        if line.starts_with("```") {
            match open.take() {
                Some(b) => blocks.push(b),
                None => open = Some(Vec::new()),
            }
        } else if let Some(b) = open.as_mut()
            && !line.trim().is_empty()
        {
            b.push(line.to_string());
        }
    }
    assert!(
        open.is_none(),
        "README's Download section has an unclosed block"
    );
    blocks
}

/// The asset names a text holds: each `involve-` followed by letters,
/// digits, `_`, `.` and `-` that ends `.tar.gz` or `.zip` (a sentence's
/// full stop after it trimmed). A placeholder (`involve-<version>/`) or a
/// pattern (`involve-*`) is not a name.
fn asset_names(text: &str) -> std::collections::BTreeSet<String> {
    let mut out = std::collections::BTreeSet::new();
    for (at, _) in text.match_indices("involve-") {
        let tail = &text[at..];
        let len = tail
            .find(|c: char| !(c.is_ascii_alphanumeric() || "_.-".contains(c)))
            .unwrap_or(tail.len());
        let name = tail[..len].trim_end_matches('.');
        // the suffixes as written: an asset's name is lower case, its own rule
        if [".tar.gz", ".zip"].iter().any(|s| name.ends_with(s)) {
            out.insert(name.to_string());
        }
    }
    out
}

/// The version numbers (three dot-separated integers, `2.0.0`) a text holds.
fn version_numbers(text: &str) -> Vec<String> {
    text.split(|c: char| !(c.is_ascii_digit() || c == '.'))
        .filter_map(|run| {
            let parts: Vec<&str> = run.split('.').collect();
            parts
                .windows(3)
                .find(|w| w.iter().all(|p| !p.is_empty()))
                .map(|w| w.join("."))
        })
        .collect()
}

/// Rung AN.15c (2.0.0's item 6b, part 2): README's Download section is the
/// four badges, each linking to its asset under `releases/latest/download/`,
/// and three blocks (Linux, macOS, Windows) of three commands each (fetch,
/// unpack, `involve version`) with no version number anywhere in the
/// section; it and `docs/install.md` name each of `tools/pack_release.sh`'s
/// assets and no other; and the page's listing of the folder is the
/// release's rule. That the Linux block runs is
/// `the_release_archive_is_one_folder`'s.
#[test]
fn the_download_names_the_release_s_assets() {
    let names = release_names();
    let want: std::collections::BTreeSet<String> = names.iter().cloned().collect();
    assert_eq!(want.len(), 4, "pack_release.sh --names: {names:?}");
    let section = readme_download();
    let install = read("docs/install.md");
    for (what, text) in [
        ("README.md's Download section", section.as_str()),
        ("docs/install.md", install.as_str()),
    ] {
        assert_eq!(
            asset_names(text),
            want,
            "{what} names the release's assets, each of tools/pack_release.sh --names and no other"
        );
    }
    assert_eq!(
        version_numbers(&section),
        Vec::<String>::new(),
        "README's Download section carries a version number, which goes stale at the next release"
    );
    // the badges: one a line, each an image linking to its asset
    let badges: Vec<&str> = section.lines().filter(|l| l.starts_with("[![")).collect();
    let linked: Vec<String> = badges
        .iter()
        .map(|b| {
            let url = b
                .rsplit_once("](")
                .and_then(|(_, u)| u.strip_suffix(')'))
                .unwrap_or_else(|| panic!("a badge with no link: {b}"));
            url.strip_prefix(DOWNLOAD)
                .unwrap_or_else(|| panic!("a badge links elsewhere than {DOWNLOAD}: {b}"))
                .to_string()
        })
        .collect();
    assert_eq!(
        linked, names,
        "the four badges link to the four assets, in --names' order"
    );
    // three blocks of three commands: fetch, unpack, `involve version`
    let blocks = download_blocks();
    let [linux, mac, windows] = [&names[0], &names[2], &names[3]];
    assert_eq!(blocks.len(), 3, "Linux, macOS and Windows: {blocks:?}");
    for (block, asset) in blocks.iter().zip([linux, mac, windows]) {
        assert_eq!(block.len(), 3, "fetch, unpack, version: {block:?}");
        assert!(
            block[0].ends_with(&format!("{DOWNLOAD}{asset}")),
            "the first command fetches {asset}: {block:?}"
        );
        assert!(
            block[1].contains(asset.as_str()),
            "the second command unpacks {asset}: {block:?}"
        );
        assert!(
            block[2].ends_with(" version") && block[2].contains("involve"),
            "the third command is `involve version`: {block:?}"
        );
    }
    assert!(
        section.contains("(docs/install.md)"),
        "README's Download section links to docs/install.md"
    );
    // the page's listing of the folder is the release's rule
    let listing = install
        .split("```\n")
        .find(|b| b.starts_with("involve-<version>/\n"))
        .expect("docs/install.md lists the folder in a block starting `involve-<version>/`");
    let mut entries: Vec<&str> = listing
        .lines()
        .skip(1)
        .filter(|l| l.starts_with("  ") && !l.starts_with("   "))
        .filter_map(|l| l.split_whitespace().next())
        .map(|e| e.trim_end_matches('/'))
        .collect();
    entries.sort_unstable();
    assert_eq!(
        entries, RELEASE_ROOT,
        "docs/install.md's listing of the folder and the release's rule differ"
    );
}

#[test]
fn the_download_scan_finds_what_it_looks_for() {
    let names = asset_names(
        "fetch involve-linux-x86_64.tar.gz. Then involve-<version>/ and involve-*/involve, \
         `involve-windows-x86_64.zip`, involve-v2 and owls-on-wires/involve/x.",
    );
    assert_eq!(
        names.into_iter().collect::<Vec<_>>(),
        ["involve-linux-x86_64.tar.gz", "involve-windows-x86_64.zip"]
    );
    assert_eq!(
        version_numbers("v2.0.0, x86_64, 1.2, 10.20.30.4"),
        ["2.0.0", "10.20.30"]
    );
    assert_eq!(version_numbers("2ea44f x86__64 2013"), Vec::<String>::new());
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
         steps after a rescue solved one, at half the step or below, where a rescue \
         that fails leaves the step to be halved again (`solver.rescue`: \
         the step's start and length, whether it was `solved`, the `passes` (3 where its \
         third pass rounded the corners of the equations its first two could not \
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

// ---------------------------------------------------------------------------
// The exemplar (rung AN.15, 2.0.0's item 6): `docs/examples/24-trigger`, a
// rifle's trigger group built as its parts, its meshes written by the
// `make.py` in its folder and quoted by building-scenes.md ("A trigger
// group, whole", and "The scene as the parts"'s housing).  docs_examples.rs
// checks it, runs it and holds its claims to the run, as every example; the
// two tests here hold what that walk takes as given: that the meshes are the
// script's, the scene's masses and coils the meshes' and the coil formula's,
// and each claim's number the scene's own statics, not a run's transcript.

/// The exemplar's folder.
fn trigger_dir() -> PathBuf {
    root().join("docs/examples/24-trigger")
}

/// The meshes `make.py` writes, the body each is drawn for.
const TRIGGER_MESHES: [(&str, &str); 5] = [
    ("Frame", "frame.stl"),
    ("Hammer", "hammer.stl"),
    ("Sear", "sear.stl"),
    ("Trigger", "trigger.stl"),
    ("FiringPin", "pin.stl"),
];

/// `NAME = VALUE` in the script, the value a number (a trailing comment
/// dropped).
fn py_number(script: &str, name: &str) -> f64 {
    script
        .lines()
        .find_map(|l| {
            let (n, v) = l.split_once(" = ")?;
            (n.trim() == name).then(|| v.split('#').next()?.trim().parse().ok())?
        })
        .unwrap_or_else(|| panic!("make.py gives no {name} = <number>"))
}

/// `KEY` of the script's `NAME = dict(KEY=VALUE, ...)`, a number.
fn py_dict(script: &str, name: &str, key: &str) -> f64 {
    let line = script
        .lines()
        .find(|l| l.starts_with(&format!("{name} = dict(")))
        .unwrap_or_else(|| panic!("make.py gives no {name} = dict(...)"));
    let inner = &line[line.find('(').unwrap() + 1..];
    inner
        .split(", ")
        .find_map(|kv| {
            let (k, v) = kv.split_once('=')?;
            (k.trim() == key).then(|| v.trim_end_matches([')', ' ']).parse().ok())?
        })
        .unwrap_or_else(|| panic!("make.py's {name} gives no {key}"))
}

/// The solid's mass, centre of mass and inertia about it, at `density`: the
/// closed mesh's facets each a signed tetrahedron with the origin, as
/// make.py's `mass_props` (and `docs_model.rs`' `mass_properties`) take them.
#[expect(
    clippy::many_single_char_names,
    reason = "the statics' and the solid's formulas in their own letters, as the page and make.py write them"
)]
fn solid_of(mesh: &involve_scene::stl::Mesh, density: f64) -> (f64, [f64; 3], [[f64; 3]; 3]) {
    let mut vol = 0.0;
    let mut first = [0.0; 3];
    let mut second = [[0.0; 3]; 3];
    for f in &mesh.faces {
        let [a, b, c] = f.map(|i| mesh.vertices[i as usize]);
        let v = (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0])
            + a[2] * (b[0] * c[1] - b[1] * c[0]))
            / 6.0;
        vol += v;
        for i in 0..3 {
            first[i] += v * (a[i] + b[i] + c[i]) / 4.0;
            for j in 0..3 {
                let s = 2.0 * (a[i] * a[j] + b[i] * b[j] + c[i] * c[j])
                    + a[i] * b[j]
                    + a[i] * c[j]
                    + b[i] * a[j]
                    + b[i] * c[j]
                    + c[i] * a[j]
                    + c[i] * b[j];
                second[i][j] += v * s / 20.0;
            }
        }
    }
    let com = first.map(|x| x / vol);
    let mut inertia = [[0.0; 3]; 3];
    let s = |i: usize, j: usize| density * (second[i][j] - vol * com[i] * com[j]);
    let tr = s(0, 0) + s(1, 1) + s(2, 2);
    for (i, row) in inertia.iter_mut().enumerate() {
        for (j, x) in row.iter_mut().enumerate() {
            *x = if i == j { tr - s(i, i) } else { -s(i, j) };
        }
    }
    (density * vol, com, inertia)
}

/// `written` is `x` to `figures` significant figures (as make.py's `%.6g`
/// and `%.5g` print it), or 0 where `x` is under `zero` (a product of
/// inertia across the parts' mirror plane, a centre on it).
fn to_figures(what: &str, x: f64, written: f64, figures: i32, zero: f64) {
    if written == 0.0 {
        assert!(x.abs() <= zero, "{what}: written 0, the mesh gives {x:e}");
        return;
    }
    let e = x.abs().log10().floor();
    let half = 0.5 * 10f64.powf(e - f64::from(figures - 1));
    assert!(
        (written - x).abs() <= half * (1.0 + 1e-6),
        "{what}: written {written:e}, the mesh gives {x:e} ({figures} figures)"
    );
}

/// `x` as `s` writes it: to `s`'s decimals, the same digits.
fn rounds_to(what: &str, x: f64, s: &str) {
    let d = s.split_once('.').map_or(0, |(_, frac)| frac.len());
    assert_eq!(
        format!("{x:.d$}")
            .trim_end_matches('0')
            .trim_end_matches('.'),
        s.trim_end_matches('0').trim_end_matches('.'),
        "{what}: derived {x}, written {s} (to {d} decimals)"
    );
}

/// The exemplar's parts: `python3 -I make.py OUT` run twice writes the five
/// meshes, each time the committed files' bytes (the meshes are the
/// script's, regenerated, not edited); the script imports nothing from
/// outside the standard library; the folder holds the script, the scene,
/// its claims and the five meshes, nothing else; each moving body's `mass`,
/// `com` and `inertia` are its mesh's at the script's density, to the
/// figures the script prints; and each coil spring's `turns` and
/// `min_length` are the coil formula's from its stiffness and sizes, with
/// the script's shear modulus.  The page's numbers for them are these.
#[test]
#[expect(
    clippy::many_single_char_names,
    clippy::too_many_lines,
    reason = "the coil formula in its own letters, as the page and make.py write it; the folder, the \
              meshes, the masses and the coils held in turn, one part a paragraph"
)]
fn the_trigger_groups_parts_are_what_make_py_writes() {
    use involve_scene::json::{Json, loads};
    let dir = trigger_dir();
    let script = std::fs::read_to_string(dir.join("make.py")).unwrap();
    // nothing but the standard library: no path put on sys.path, no import of a sibling
    for l in script
        .lines()
        .filter(|l| l.starts_with("import ") || l.starts_with("from "))
    {
        let module = l.split_whitespace().nth(1).unwrap();
        assert!(
            ["json", "math", "os", "struct", "sys"].contains(&module),
            "make.py imports {module}: the script stands alone in its folder"
        );
    }
    assert!(!script.contains("sys.path"), "make.py edits sys.path");
    // the folder: the script's five meshes, the scene and its claims
    let mut have: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    have.sort();
    let mut want: Vec<String> = ["claims.json", "make.py", "scene.json"]
        .iter()
        .map(ToString::to_string)
        .chain(TRIGGER_MESHES.iter().map(|(_, m)| (*m).to_string()))
        .collect();
    want.sort();
    assert_eq!(have, want, "docs/examples/24-trigger holds");
    // twice, each the committed bytes
    let scratch = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "docs-trigger-make");
    for k in 0..2 {
        let out = scratch.join(format!("run{k}"));
        let o = Command::new("python3")
            .arg("-I")
            .arg(dir.join("make.py"))
            .arg(&out)
            .output()
            .unwrap_or_else(|e| {
                panic!("python3 -I make.py (python3 is the gate's, shell.nix): {e}")
            });
        assert!(
            o.status.success(),
            "make.py: {}",
            String::from_utf8_lossy(&o.stderr)
        );
        let mut wrote: Vec<String> = std::fs::read_dir(&out)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        wrote.sort();
        let mut meshes: Vec<String> = TRIGGER_MESHES
            .iter()
            .map(|(_, m)| (*m).to_string())
            .collect();
        meshes.sort();
        assert_eq!(
            wrote, meshes,
            "make.py writes the five meshes, nothing else"
        );
        for m in &meshes {
            assert!(
                std::fs::read(out.join(m)).unwrap() == std::fs::read(dir.join(m)).unwrap(),
                "run {k} of make.py: {m} is not the committed file's bytes (regenerate: python3 -I make.py)"
            );
        }
        println!("make.py run {k}: the five meshes byte-identical to the committed ones");
    }
    let _ = std::fs::remove_dir_all(&scratch);

    let scene = loads(&std::fs::read_to_string(dir.join("scene.json")).unwrap()).unwrap();
    let Some(Json::Array(bodies)) = scene.get("bodies") else {
        panic!("the scene's bodies")
    };
    let page = std::fs::read_to_string(root().join("docs/building-scenes.md")).unwrap();
    let flat_page = page.split_whitespace().collect::<Vec<_>>().join(" ");
    let steel = py_number(&script, "STEEL");
    assert!(
        flat_page.contains(&format!("`STEEL = {steel:.1}`")),
        "the page names the script's density"
    );
    let names: Vec<&str> = bodies
        .iter()
        .map(|b| b.get("name").and_then(Json::as_str).unwrap())
        .collect();
    assert_eq!(
        names,
        TRIGGER_MESHES.iter().map(|(b, _)| *b).collect::<Vec<_>>(),
        "the scene's bodies, each drawn by its part"
    );
    for (b, (name, mesh)) in bodies.iter().zip(TRIGGER_MESHES) {
        assert_eq!(
            b.get("mesh").and_then(Json::as_str),
            Some(mesh),
            "{name}'s mesh"
        );
        if b.get("kind").and_then(Json::as_str) == Some("fixed") {
            continue;
        }
        let m = involve_scene::stl::load_stl(dir.join(mesh)).unwrap();
        let (mass, com, inertia) = solid_of(&m, steel);
        let num = |v: &Json| v.as_f64().unwrap();
        let written = num(b.get("mass").unwrap());
        to_figures(&format!("{name}.mass"), mass, written, 6, 0.0);
        let Some(Json::Array(c)) = b.get("com") else {
            panic!("{name}.com")
        };
        for (i, x) in c.iter().enumerate() {
            to_figures(&format!("{name}.com[{i}]"), com[i], num(x), 6, 1e-12);
        }
        let Some(Json::Array(rows)) = b.get("inertia") else {
            panic!("{name}.inertia")
        };
        for (i, row) in rows.iter().enumerate() {
            let Json::Array(xs) = row else {
                panic!("{name}.inertia[{i}]")
            };
            for (j, x) in xs.iter().enumerate() {
                to_figures(
                    &format!("{name}.inertia[{i}][{j}]"),
                    inertia[i][j],
                    num(x),
                    5,
                    1e-14,
                );
            }
        }
        if name == "Hammer" {
            assert!(
                flat_page.contains(&format!("mass {written} kg")),
                "the page's hammer mass"
            );
        }
    }

    // the coils: n = G d^4 / (8 D^3 k), D the outer less the wire, to the hundredth; the solid
    // height (n + 2) d rounded up to the hundredth of a millimetre, the `min_length`
    let g = py_number(&script, "G_WIRE");
    let mm = py_number(&script, "MM");
    let Some(Json::Array(springs)) = scene.get("springs") else {
        panic!("the scene's springs")
    };
    for (name, spec) in [
        ("mainspring", "MAIN"),
        ("sear_spring", "SEARSP"),
        ("trigger_return", "TRET"),
        ("pin_return", "PINRET"),
    ] {
        let s = springs
            .iter()
            .find(|s| s.get("name").and_then(Json::as_str) == Some(name))
            .unwrap_or_else(|| panic!("no spring {name}"));
        let field = |k: &str| s.get(k).and_then(Json::as_f64).unwrap();
        let (k, d_mm, od_mm) = (
            py_dict(&script, spec, "k"),
            py_dict(&script, spec, "d"),
            py_dict(&script, spec, "OD"),
        );
        let (d, od) = (d_mm * mm, od_mm * mm);
        assert!(
            (field("stiffness") - k).abs() <= f64::EPSILON * k,
            "{name}'s stiffness"
        );
        assert!((field("wire_diameter") - d).abs() < 1e-12, "{name}'s wire");
        assert!((field("diameter") - od).abs() < 1e-12, "{name}'s diameter");
        let n = g * d.powi(4) / (8.0 * (od - d).powi(3) * k);
        rounds_to(
            &format!("{name}'s turns"),
            n,
            &format!("{}", field("turns")),
        );
        let solid_mm = (n + 2.0) * d / mm;
        let min_mm = (solid_mm * 100.0).ceil() / 100.0;
        assert!(
            (field("min_length") - min_mm * mm).abs() < 1e-12,
            "{name}'s min_length: {} for a solid height of {solid_mm} mm",
            field("min_length")
        );
        if name == "mainspring" {
            for said in [
                format!("is {k} N/m in steel spring wire {d_mm} mm across"),
                format!("(G {:.1} GPa) on a coil {od_mm} mm outside", g / 1e9),
                format!("= {n:.2} active turns"),
                format!("its `min_length`, {}", field("min_length")),
                format!("(n + 2) d = {solid_mm:.3} mm"),
            ] {
                assert!(flat_page.contains(&said), "the page does not say {said:?}");
            }
        }
    }
}

/// A point or a direction in the plane the exemplar moves in, (x, z).
type Xz = [f64; 2];

/// The exemplar's scene read for its statics: every hinge about +y at its
/// `position`, the pin a slide along its `axis`, the receiver fixed at the
/// origin; each spring a point spring from a moving body to the receiver.
struct Trigger {
    scene: involve_scene::json::Json,
}

#[expect(
    clippy::many_single_char_names,
    reason = "the statics' and the solid's formulas in their own letters, as the page and make.py write them"
)]
impl Trigger {
    fn body(&self, name: &str) -> &involve_scene::json::Json {
        let Some(involve_scene::json::Json::Array(bs)) = self.scene.get("bodies") else {
            panic!("the scene's bodies")
        };
        bs.iter()
            .find(|b| b.get("name").and_then(involve_scene::json::Json::as_str) == Some(name))
            .unwrap_or_else(|| panic!("no body {name}"))
    }

    fn item(&self, list: &str, key: &str, value: &str) -> &involve_scene::json::Json {
        let Some(involve_scene::json::Json::Array(xs)) = self.scene.get(list) else {
            panic!("the scene's {list}")
        };
        xs.iter()
            .find(|x| x.get(key).and_then(involve_scene::json::Json::as_str) == Some(value))
            .unwrap_or_else(|| panic!("no {list} entry with {key} {value}"))
    }

    fn num(v: &involve_scene::json::Json, key: &str) -> f64 {
        v.get(key)
            .and_then(involve_scene::json::Json::as_f64)
            .unwrap_or_else(|| panic!("{key} is not a number"))
    }

    fn str(v: &involve_scene::json::Json, key: &str) -> String {
        v.get(key)
            .and_then(involve_scene::json::Json::as_str)
            .unwrap_or_else(|| panic!("{key} is not a string"))
            .to_string()
    }

    /// A vector field's x and z (the parts' plane; every y is 0, held below).
    fn xz(v: &involve_scene::json::Json, key: &str) -> Xz {
        let Some(involve_scene::json::Json::Array(c)) = v.get(key) else {
            panic!("{key} is not a vector")
        };
        let c: Vec<f64> = c.iter().map(|x| x.as_f64().unwrap()).collect();
        assert!(c[1].abs() < 1e-15, "{key}: {c:?} leaves the plane y = 0");
        [c[0], c[2]]
    }

    fn origin(&self, body: &str) -> Xz {
        if body == "Frame" {
            return [0.0, 0.0];
        }
        Self::xz(self.body(body), "position")
    }

    /// A body point `p` turned by q about +y: (x cos q + z sin q, -x sin q + z cos q).
    fn rot(p: Xz, q: f64) -> Xz {
        let (s, c) = q.sin_cos();
        [p[0] * c + p[1] * s, -p[0] * s + p[1] * c]
    }

    /// The y part of r x f: a moment about +y.
    fn cross(r: Xz, f: Xz) -> f64 {
        r[1] * f[0] - r[0] * f[1]
    }

    fn world(&self, body: &str, p: Xz, q: f64) -> Xz {
        let o = self.origin(body);
        match body {
            "Frame" => p,
            "FiringPin" => {
                let a = Self::xz(self.body(body), "axis");
                [o[0] + q * a[0] + p[0], o[1] + q * a[1] + p[1]]
            }
            _ => {
                let r = Self::rot(p, q);
                [o[0] + r[0], o[1] + r[1]]
            }
        }
    }

    fn dir(body: &str, d: Xz, q: f64) -> Xz {
        if body == "Frame" || body == "FiringPin" {
            d
        } else {
            Self::rot(d, q)
        }
    }

    fn guide(&self, body: &str, name: &str) -> &involve_scene::json::Json {
        let Some(involve_scene::json::Json::Array(gs)) = self.body(body).get("guides") else {
            panic!("{body}'s guides")
        };
        gs.iter()
            .find(|g| g.get("name").and_then(involve_scene::json::Json::as_str) == Some(name))
            .unwrap_or_else(|| panic!("no guide {body}.{name}"))
    }

    /// The spring on `body` at its coordinate q: its length, its force
    /// k (L - L0) (a pull positive), and that force's generalized force on q
    /// (its moment about a hinge's pivot, its part along a slide's axis).
    fn spring(&self, body: &str, q: f64) -> (f64, f64, f64) {
        let s = self.item("springs", "body_a", body);
        assert_eq!(
            Self::str(s, "body_b"),
            "Frame",
            "{body}'s spring is to the receiver"
        );
        let a = self.world(body, Self::xz(s, "point_a"), q);
        let b = Self::xz(s, "point_b");
        let d = [b[0] - a[0], b[1] - a[1]];
        let l = d[0].hypot(d[1]);
        let p = Self::num(s, "stiffness") * (l - Self::num(s, "rest_length"));
        let f = [p * d[0] / l, p * d[1] / l];
        let o = self.origin(body);
        let along = if body == "FiringPin" {
            let ax = Self::xz(self.body(body), "axis");
            f[0] * ax[0] + f[1] * ax[1]
        } else {
            Self::cross([a[0] - o[0], a[1] - o[1]], f)
        };
        (l, p, along)
    }

    /// The springs' and the weight's generalized force on a hinge at q.
    fn applied(&self, body: &str, q: f64) -> f64 {
        let b = self.body(body);
        let g = Self::xz(&self.scene.get("scenario").unwrap().clone(), "gravity");
        let m = Self::num(b, "mass");
        self.spring(body, q).2 + Self::cross(Self::rot(Self::xz(b, "com"), q), [m * g[0], m * g[1]])
    }

    /// The contact `name` at its bodies' coordinates: its gap, its point
    /// (`body_a`'s guide's) and its face's normal and u in the world.
    fn contact(&self, name: &str, qa: f64, qb: f64) -> (f64, Xz, Xz, Xz) {
        let c = self.item("contacts", "name", name);
        let (ba, bb) = (Self::str(c, "body_a"), Self::str(c, "body_b"));
        let ga = self.guide(&ba, &Self::str(c, "guide_a"));
        let gb = self.guide(&bb, &Self::str(c, "guide_b"));
        let p = self.world(&ba, Self::xz(ga, "point"), qa);
        let f = self.world(&bb, Self::xz(gb, "point"), qb);
        let n = Self::dir(&bb, Self::xz(gb, "normal"), qb);
        let u = Self::dir(&bb, Self::xz(gb, "u"), qb);
        let gap = (p[0] - f[0]) * n[0] + (p[1] - f[1]) * n[1];
        (gap, p, n, u)
    }

    /// The moment about `body`'s pivot of a force f at the world point p.
    fn moment(&self, body: &str, p: Xz, f: Xz) -> f64 {
        let o = self.origin(body);
        Self::cross([p[0] - o[0], p[1] - o[1]], f)
    }
}

/// The root of `f` between `lo` and `hi`, where it changes sign, by halving.
fn halve(f: impl Fn(f64) -> f64, mut lo: f64, mut hi: f64) -> f64 {
    let up = f(lo) < 0.0;
    assert!((f(hi) < 0.0) != up, "no change of sign over [{lo}, {hi}]");
    for _ in 0..200 {
        let mid = f64::midpoint(lo, hi);
        if (f(mid) < 0.0) == up {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    f64::midpoint(lo, hi)
}

/// `docs/examples/24-trigger`'s claims, each derived from its scene.
///
/// - The hold at the lay: the hook's face is a radial plane through the
///   hammer's pivot (its point and its normal held so below), so the nose's
///   friction has no moment about it and the nose's push is
///   `N = Q_H / a`, `Q_H` the mainspring's and the weight's moment and `a`
///   the push's arm; the trigger's return spring is `k (L - L0)` at the lay.
/// - The pull: with the trigger's stop open the trigger alone gives the
///   bar's push, `P = (F m_F + Q_T) / m_P` (`m_F`, `m_P` the load's and the
///   push's arms), and the sear's balance the nose's stuck friction; the
///   stop opens at `F1` where the push the sear needs to hold, from its own
///   balance with no friction, is the trigger's, and the sear breaks at
///   `F_b` where the friction reaches `mu N` against the slip (the sear
///   turning on, the hammer following the nose).  The claims' times and
///   pulls are the load's table's.
/// - The sear on its overtravel stop: the tail's top face's point on the
///   lug's face, a halving of the stop's gap over the sear's turn.
/// - The rest: the hammer on the pin (the strike face through the pin's
///   rear point: the pin's travel `s(q)` along its axis for the hammer's
///   angle) and the pin on the primer (the bumper's push `k (L0 - L)` while
///   pressed): `Q_H(q) + s'(q) (the pin's spring's force - the push) = 0`,
///   halved between the angle the pin is met and a third of a radian on.
#[test]
#[expect(
    clippy::similar_names,
    clippy::many_single_char_names,
    clippy::too_many_lines,
    reason = "the statics' moments named by their force and body, and its quantities by their letters, \
              as the page and model write them"
)]
fn the_trigger_groups_hold_and_rest_are_derived_from_its_scene() {
    use involve_scene::json::{Json, loads};
    let dir = trigger_dir();
    let t = Trigger {
        scene: loads(&std::fs::read_to_string(dir.join("scene.json")).unwrap()).unwrap(),
    };
    let claims = loads(&std::fs::read_to_string(dir.join("claims.json")).unwrap()).unwrap();
    let Some(Json::Array(cs)) = claims.get("claims") else {
        panic!("claims.json's claims")
    };
    let expect = |i: usize| {
        cs[i]
            .get("expect")
            .and_then(Json::as_str)
            .unwrap()
            .to_string()
    };
    let says = |i: usize| {
        cs[i]
            .get("says")
            .and_then(Json::as_str)
            .unwrap()
            .to_string()
    };
    let said = |i: usize, x: String| {
        assert!(
            says(i).contains(&x),
            "claim {i} does not say {x:?}: {}",
            says(i)
        );
    };

    // the hold
    let (_, c, n_nose, u_nose) = t.contact("sear_nose", 0.0, 0.0);
    let (_, pb, n_bar, _) = t.contact("trigger_bar", 0.0, 0.0);
    let hook = t.guide("Hammer", "hook");
    let hp = Trigger::xz(hook, "point");
    let hn = Trigger::xz(hook, "normal");
    assert!(
        (hp[0] * hn[0] + hp[1] * hn[1]).abs() < 1e-15
            && Trigger::cross(hp, Trigger::xz(hook, "u")).abs() < 1e-15,
        "the hook's face is a radial plane through the hammer's pivot"
    );
    let m_hn = t.moment("Hammer", c, [-n_nose[0], -n_nose[1]]);
    let m_sn = t.moment("Sear", c, n_nose);
    let m_sp = t.moment("Sear", pb, [-n_bar[0], -n_bar[1]]);
    let m_tp = t.moment("Trigger", pb, n_bar);
    let (qh, qs, qt) = (
        t.applied("Hammer", 0.0),
        t.applied("Sear", 0.0),
        t.applied("Trigger", 0.0),
    );
    let n0 = -qh / m_hn;
    rounds_to("the hold's N", n0, &expect(0));
    rounds_to("the return spring", t.spring("Trigger", 0.0).1, &expect(1));

    // the load: its table's rows (t, F along its direction), its point on the trigger
    let load = &t.scene.get("loads").and_then(|l| match l {
        Json::Array(xs) => xs.first().cloned(),
        _ => None,
    });
    let load = load.as_ref().expect("the finger's load");
    assert_eq!(Trigger::str(load, "body"), "Trigger");
    let Some(Json::Array(rows)) = load.get("force") else {
        panic!("the load's table")
    };
    let rows: Vec<[f64; 4]> = rows
        .iter()
        .map(|r| match r {
            Json::Array(xs) => {
                let v: Vec<f64> = xs.iter().map(|x| x.as_f64().unwrap()).collect();
                [v[0], v[1], v[2], v[3]]
            }
            _ => panic!("a load row"),
        })
        .collect();
    let last = rows[rows.len() - 1];
    let size = last[1].hypot(last[3]);
    let fdir = [last[1] / size, last[3] / size];
    let pull = |time: f64| -> f64 {
        let k = rows
            .windows(2)
            .position(|w| w[0][0] <= time && time <= w[1][0])
            .unwrap();
        let (a, b) = (rows[k], rows[k + 1]);
        let (fa, fb) = (a[1].hypot(a[3]), b[1].hypot(b[3]));
        fa + (fb - fa) * (time - a[0]) / (b[0] - a[0])
    };
    let m_f = Trigger::cross(Trigger::xz(load, "point"), fdir);
    let mu = Trigger::num(t.item("contacts", "name", "sear_nose"), "mu");
    // the stop opens: the push the sear needs with no friction, from the trigger's balance
    let p_hold = -(qs + n0 * m_sn) / m_sp;
    let f1 = -(qt + p_hold * m_tp) / m_f;
    // the slip the break starts: the sear turning on, the hammer following the nose's gap
    let e = 1e-7;
    let gap = |a: f64, b: f64| t.contact("sear_nose", a, b).0;
    let dg_s = (gap(e, 0.0) - gap(-e, 0.0)) / (2.0 * e);
    let dg_h = (gap(0.0, e) - gap(0.0, -e)) / (2.0 * e);
    let wh = -dg_s / dg_h;
    let (os, oh) = (t.origin("Sear"), t.origin("Hammer"));
    let rs = [c[0] - os[0], c[1] - os[1]];
    let rh = [c[0] - oh[0], c[1] - oh[1]];
    let vrel = [rs[1] - wh * rh[1], -rs[0] + wh * rh[0]];
    let vt = vrel[0] * u_nose[0] + vrel[1] * u_nose[1];
    let against = [-vt.signum() * u_nose[0], -vt.signum() * u_nose[1]];
    let m_sf = t.moment("Sear", c, against);
    let p_break = -(qs + n0 * m_sn + mu * n0 * m_sf) / m_sp;
    let f_break = -(qt + p_break * m_tp) / m_f;
    // the frame the pull reads: claims 2 and 3 at one time, between the stop and the break
    let at = |i: usize| -> f64 {
        let of = cs[i].get("of").and_then(Json::as_str).unwrap();
        of.split("@t=")
            .nth(1)
            .unwrap()
            .split_whitespace()
            .next()
            .unwrap()
            .parse()
            .unwrap()
    };
    let (t2, t3, t4) = (at(2), at(3), at(4));
    assert!(
        (t2 - t3).abs() < f64::EPSILON,
        "the push and the friction at one frame"
    );
    let f = pull(t2);
    assert!(
        f1 < f && f < f_break,
        "{f} N: past the stop's {f1} N and under the break's {f_break} N"
    );
    let p = -(qt + f * m_f) / m_tp;
    let fr = -(qs + n0 * m_sn + p * m_sp) / m_sf;
    rounds_to("the bar's push", p, &expect(2));
    rounds_to("the nose's friction", fr.abs(), &expect(3));
    assert!(fr.abs() < mu * n0, "the friction under its bound");
    said(2, format!("Pulled with {} N", trimmed(f, 2)));
    said(2, format!("{f1:.6} N"));
    said(2, format!("at {t2} s"));
    said(3, format!("mu N = {:.6} N", mu * n0));
    // held before the break: the claim's time a pull under F_b
    let f4 = pull(t4);
    assert!(
        f4 < f_break,
        "{f4} N at {t4} s: under the break's {f_break} N"
    );
    said(4, format!("at {t4} s the pull, {} N", trimmed(f4, 2)));
    said(4, format!("{f_break:.6} N"));
    rounds_to("held", 0.0, &expect(4));

    // the sear on its overtravel stop
    let stop = t.item("stops", "body_b", "Sear");
    let face = t.guide("Frame", &Trigger::str(stop, "face_a"));
    let top = Trigger::xz(t.guide("Sear", &Trigger::str(stop, "face_b")), "point");
    let (fp, fnrm) = (Trigger::xz(face, "point"), Trigger::xz(face, "normal"));
    let stop_gap = |q: f64| {
        let w = t.world("Sear", top, q);
        fnrm[0] * (w[0] - fp[0]) + fnrm[1] * (w[1] - fp[1])
    };
    rounds_to("the sear's stop", halve(stop_gap, 0.0, 0.5), &expect(5));

    // the rest on the primer
    let strike = t.guide("Hammer", "strike");
    let (sp, sn) = (Trigger::xz(strike, "point"), Trigger::xz(strike, "normal"));
    let rear = Trigger::xz(t.guide("FiringPin", "rear"), "point");
    let pin_o = t.origin("FiringPin");
    let ax = Trigger::xz(t.body("FiringPin"), "axis");
    // the pin's travel s for the hammer's angle q: the rear point on the strike face
    let s_of = |q: f64| {
        let f = t.world("Hammer", sp, q);
        let n = Trigger::rot(sn, q);
        let base = [pin_o[0] + rear[0] - f[0], pin_o[1] + rear[1] - f[1]];
        -(n[0] * base[0] + n[1] * base[1]) / (n[0] * ax[0] + n[1] * ax[1])
    };
    let ds = |q: f64| (s_of(q + 1e-6) - s_of(q - 1e-6)) / 2e-6;
    let pad = t.item("forces", "name", "primer");
    assert_eq!(Trigger::str(pad, "body_b"), "FiringPin");
    let (kpad, l0) = (
        Trigger::num(pad, "stiffness"),
        Trigger::num(pad, "rest_length"),
    );
    let (pa, pbp) = (Trigger::xz(pad, "point_a"), Trigger::xz(pad, "point_b"));
    let pad_len = |s: f64| {
        let w = t.world("FiringPin", pbp, s);
        (w[0] - pa[0]).hypot(w[1] - pa[1])
    };
    let push = |s: f64| {
        if pad_len(s) < l0 {
            kpad * (l0 - pad_len(s))
        } else {
            0.0
        }
    };
    let resid = |q: f64| {
        let s = s_of(q);
        t.applied("Hammer", q) + ds(q) * (t.spring("FiringPin", s).2 - push(s))
    };
    let met = halve(s_of, 0.0, 1.0);
    let q_rest = halve(resid, met, met + 1.0 / 3.0);
    let s_rest = s_of(q_rest);
    rounds_to("the pin's travel", s_rest, &expect(6));
    rounds_to("the primer's push", -push(s_rest), &expect(7));
    said(7, format!("pressed with {:.6} N", push(s_rest)));
    rounds_to(
        "the mainspring at rest",
        t.spring("Hammer", q_rest).1,
        &expect(8),
    );
    println!(
        "24-trigger: N {n0:.6} N, stop open at {f1:.6} N, P {p:.6} N and f {:.6} N at {f} N, break at {f_break:.6} N, \
         sear stop {:.6} rad, rest: hammer {q_rest:.6} rad, pin {s_rest:.9} m, primer {:.6} N, mainspring {:.6} N",
        fr.abs(),
        halve(stop_gap, 0.0, 0.5),
        push(s_rest),
        t.spring("Hammer", q_rest).1
    );
}

/// `x` to `d` decimals with its trailing zeros dropped (15.29, 17.5).
fn trimmed(x: f64, d: usize) -> String {
    format!("{x:.d$}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_string()
}

// The record scans: the public pages' (2.0.1) and the source's (2.0.2).
// Their word lists and their self-tests quote what they look for, so this
// section, down to its closing line, is on `SOURCE_EXCLUDED`.

/// The record's categories a public page must not name (2.0.1): the
/// development record's words, its goal files, the rulings and the goals'
/// items and decisions, and a rung's name.
const RECORD_WORDS: [&str; 6] = ["rung", "rungs", "batch", "batches", "ruling", "rulings"];

/// The pages that still cite the record, each with the rung that scrubs it
/// and why it waits.  A page listed here with no hit fails, so the list
/// empties as those rungs land and never goes stale.  Empty since 2.0.1
/// scrubbed the scene format's pages at their source: every public page is
/// held to no citation.
const PENDING: [(&str, &str); 0] = [];

/// A byte of a word: ASCII alphanumeric or `_`.
fn word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// Whether `s[..i]` ends a word (true at the start of the line).
fn word_before(s: &[u8], i: usize) -> bool {
    i > 0 && word_byte(s[i - 1])
}

/// The record's citations in one line: (category, the text matched), in the
/// order found.  Hand-written, with no regex dependency:
///
/// - `word`: rung, rungs, batch, batches, ruling, rulings, whole words in
///   any case;
/// - `goal`: `goal-v` and a digit, at a word's start;
/// - `item`: a version `x.y.z`, `'s item ` (or `’s item `) and a number;
/// - `decision`: `decision ` and a number, at a word's start;
/// - `name`: a rung's name, one or two capitals, a dot, one or two digits
///   starting 1 to 9 and an optional lower-case letter, with no word byte
///   or dot before it and no word byte after it, nor a dot that a word byte
///   follows (`A.1.2` is a figure's number; `AN.5.` ends a sentence).
fn record_hits(line: &str) -> Vec<(&'static str, String)> {
    let raw = line.as_bytes();
    let lower = line.to_ascii_lowercase();
    let low = lower.as_bytes();
    let mut hits = Vec::new();
    let mut i = 0;
    while i < raw.len() {
        if !word_byte(raw[i]) {
            i += 1;
            continue;
        }
        let start = i;
        while i < raw.len() && word_byte(raw[i]) {
            i += 1;
        }
        let w = &lower[start..i];
        if RECORD_WORDS.contains(&w) {
            hits.push(("word", line[start..i].to_string()));
        }
    }
    for (at, _) in lower.match_indices("goal-v") {
        if !word_before(low, at) && low.get(at + 6).is_some_and(u8::is_ascii_digit) {
            let end = at
                + 6
                + low[at + 6..]
                    .iter()
                    .take_while(|b| b.is_ascii_digit())
                    .count();
            hits.push(("goal", line[at..end].to_string()));
        }
    }
    for quote in ["'s item ", "’s item "] {
        for (at, _) in lower.match_indices(quote) {
            let after = at + quote.len();
            let n = low[after..]
                .iter()
                .take_while(|b| b.is_ascii_digit())
                .count();
            // the version before it: three dotted runs of digits
            let mut from = at;
            let mut runs = 0;
            loop {
                let digits = low[..from]
                    .iter()
                    .rev()
                    .take_while(|c| c.is_ascii_digit())
                    .count();
                if digits == 0 {
                    break;
                }
                from -= digits;
                runs += 1;
                if runs == 3 || from == 0 || low[from - 1] != b'.' {
                    break;
                }
                from -= 1;
            }
            if n > 0 && runs == 3 && !word_before(low, from) {
                hits.push(("item", line[from..after + n].to_string()));
            }
        }
    }
    for (at, _) in lower.match_indices("decision ") {
        let after = at + "decision ".len();
        let n = low[after..]
            .iter()
            .take_while(|b| b.is_ascii_digit())
            .count();
        if n > 0 && !word_before(low, at) {
            hits.push(("decision", line[at..after + n].to_string()));
        }
    }
    name_hits(line, &mut hits);
    hits
}

/// The `name` hits of [`record_hits`]: a rung's name in `line`, pushed on
/// `hits`.
fn name_hits(line: &str, hits: &mut Vec<(&'static str, String)>) {
    for (a, b) in name_spans(line, false) {
        hits.push(("name", line[a..b].to_string()));
    }
}

/// The byte spans of the rung names in `line`, in order: one or two
/// capitals, a dot, one or two digits and an optional lower-case letter,
/// with no word byte or dot before and no word byte (nor a dot and a word
/// byte) after.  The first digit is 1 to 9, or (`zero`, the source's scan)
/// 0 too: a batch's plan was its `.0` (`V.0`, `Y.0`), cited across the
/// source, where the public pages' scan leaves `AN.0` alone.
fn name_spans(line: &str, zero: bool) -> Vec<(usize, usize)> {
    let raw = line.as_bytes();
    let mut spans = Vec::new();
    let mut i = 0;
    while i < raw.len() {
        if !raw[i].is_ascii_uppercase() || (i > 0 && (word_byte(raw[i - 1]) || raw[i - 1] == b'.'))
        {
            i += 1;
            continue;
        }
        let caps = raw[i..]
            .iter()
            .take_while(|b| b.is_ascii_uppercase())
            .count();
        let mut j = i + caps;
        let ok = (1..=2).contains(&caps) && raw.get(j) == Some(&b'.') && {
            j += 1;
            let digits = raw[j..].iter().take_while(|b| b.is_ascii_digit()).count();
            let first = raw.get(j).copied().unwrap_or(b'0');
            j += digits;
            if raw.get(j).is_some_and(u8::is_ascii_lowercase) {
                j += 1;
            }
            let next = raw.get(j).copied();
            (1..=2).contains(&digits)
                && (zero || first != b'0')
                && !next.is_some_and(word_byte)
                && !(next == Some(b'.') && raw.get(j + 1).is_some_and(|b| word_byte(*b)))
        };
        if ok {
            spans.push((i, j));
            i = j;
        } else {
            i += caps;
        }
    }
    spans
}

/// The public pages (2.0.1): the README, the three notes beside it, every
/// page under `docs/` (the generated ones and the examples' READMEs; an
/// example's scene, script and mesh are its files, not pages), the viewer's
/// README and protocol and the VS Code extension's README.  The source (`crates/`, `ui/src/`, `tests/`
/// and the rest) has its own scan, [`source_hits`], since 2.0.2.
fn public_pages() -> Vec<String> {
    let mut pages: Vec<String> = [
        "README.md",
        "CONTRIBUTING.md",
        "ISSUES.md",
        "SECURITY.md",
        "ui/README.md",
        "ui/PROTOCOL.md",
        "clients/vscode/README.md",
    ]
    .iter()
    .map(ToString::to_string)
    .collect();
    let docs = root().join("docs");
    pages.extend(
        tree(&docs, &docs)
            .into_iter()
            .filter(|f| !f.starts_with("examples/") || f.ends_with("/README.md"))
            .map(|f| format!("docs/{f}")),
    );
    pages
}

/// Every hit on `pages` as `file:line (category): text`.
fn record_citations(pages: &[String]) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for page in pages {
        for (n, line) in read(page).lines().enumerate() {
            for (cat, text) in record_hits(line) {
                out.push((page.clone(), format!("{page}:{} ({cat}): {text}", n + 1)));
            }
        }
    }
    out
}

/// No public page cites the development record (2.0.1): no rung's
/// name, no goal file, ruling, goal item or decision, and none of the
/// record's words.  Every hit is printed; one on a page outside `PENDING`
/// fails, and so does a `PENDING` page with none.
#[test]
fn no_public_page_cites_the_record() {
    let pages = public_pages();
    for (p, why) in PENDING {
        assert!(
            pages.iter().any(|q| q == p),
            "PENDING names {p}, not a public page ({why})"
        );
    }
    let hits = record_citations(&pages);
    for (_, h) in &hits {
        println!("{h}");
    }
    let bad: Vec<&str> = hits
        .iter()
        .filter(|(p, _)| !PENDING.iter().any(|(q, _)| q == p))
        .map(|(_, h)| h.as_str())
        .collect();
    assert!(
        bad.is_empty(),
        "{} citation(s) of the development record on public pages; a release number stays \
         (\"since 2.0.0\"), the rung goes:\n{}",
        bad.len(),
        bad.join("\n")
    );
    for (p, why) in PENDING {
        assert!(
            hits.iter().any(|(q, _)| q == p),
            "{p} is in PENDING ({why}) but cites nothing: take it off the list"
        );
    }
}

/// The scan's own cases (2.0.1): what it finds and what it leaves.
#[test]
fn the_record_scan_finds_what_it_looks_for() {
    let hit: [(&str, &str, &str); 16] = [
        ("since rung AN.5, 2.0.0", "word", "rung"),
        ("since rung AN.5, 2.0.0", "name", "AN.5"),
        ("Rungs of the ladder", "word", "Rungs"),
        ("the batch's record", "word", "batch"),
        ("two batches", "word", "batches"),
        ("the owner's ruling Q2 (a)", "word", "ruling"),
        ("see GOAL-v1.2.md", "goal", "GOAL-v1"),
        ("ruling 5 (a) of goal-v1.19.0", "goal", "goal-v1"),
        ("since 2.0.0's item 4", "item", "2.0.0's item 4"),
        ("as decision 12 of 2.0.0 says", "decision", "decision 12"),
        ("Decision 3's notes", "decision", "Decision 3"),
        ("(H.3)", "name", "H.3"),
        ("its third pass, G.3b, rounded", "name", "G.3b"),
        ("what G.3's two could not", "name", "G.3"),
        ("ends with AK.13b.", "name", "AK.13b"),
        ("rows `AN.15c`", "name", "AN.15c"),
    ];
    for (line, cat, text) in hit {
        let got = record_hits(line);
        assert!(
            got.iter().any(|(c, t)| *c == cat && t == text),
            "{line:?}: wants ({cat}) {text:?}, found {got:?}"
        );
    }
    let miss = [
        "figure A.1.2 of the paper",
        "x86-64-v3, v1.2 and 1.24.0",
        "e.g. the cam, i.e. its law",
        "AN.0 and AN.123 and ABC.1",
        "AN.5xy and xAN.5 and .AN.5",
        "brung, batched, ruled, rungless",
        "decisions 3 and the decision. 4",
        "a goal-version and goal-vx",
        "1.2.3 item 4 and 1.2's item 4",
        "N.B. the U.S. mesh",
    ];
    for line in miss {
        let got = record_hits(line);
        assert!(got.is_empty(), "{line:?}: wants nothing, found {got:?}");
    }
}

/// The letters of the rungs a line of the source may cite: the 37 of the
/// pre-launch CHANGELOG's table (`git show involve-v2.0.0:CHANGELOG.md`,
/// each batch's letter beside its release, R's 0.2.0 to AN's 2.0.0) and
/// AO, 2.0.1's.  Written out rather than read: the table left the tree
/// with 2.0.1 and a fast test reads no history (a source archive has
/// none).  The scan is narrowed to them because the source holds the rung
/// shape where it is no rung: a coefficient's name (`MU.1`), the earlier
/// engine's steps (`T.1`, `T.2`; T is not in the table), an appendix's
/// section ("appendix A.5", left alone by [`source_hits`]).
const RUNG_LETTERS: [&str; 38] = [
    "A", "AA", "AB", "AC", "AD", "AE", "AF", "AG", "AH", "AI", "AJ", "AK", "AL", "AM", "AN", "AO",
    "B", "C", "D", "E", "F", "G", "H", "J", "K", "L", "M", "N", "P", "Q", "R", "S", "U", "V", "W",
    "X", "Y", "Z",
];

/// The source's folders the scan walks; besides them, the `.md` and `.txt`
/// files under `tests/` and `tests/reference_manifest.json`
/// ([`source_files`]).
const SOURCE_ROOTS: [&str; 6] = ["crates", "ui/src", "ui/e2e", "fuzz", "tools", ".github"];

/// What the walk does not read, a folder or a file, with why.  A file that
/// is not UTF-8 is skipped too, and counted: a mesh, an archive, an image,
/// a packed scene.
const SOURCE_SKIPPED: [(&str, &str); 5] = [
    (
        "fuzz/corpus",
        "the fuzzers' inputs: bytes a fuzzer kept, not words anyone wrote",
    ),
    (
        "fuzz/target",
        "cargo's build folder for the fuzzers (git-ignored)",
    ),
    (
        "fuzz/artifacts",
        "the crashes and timeouts a fuzz run leaves (git-ignored)",
    ),
    ("fuzz/coverage", "a coverage run's output (git-ignored)"),
    (
        "ui/src/vendor/THREE-LICENSE",
        "three.js's licence, word for word as its authors wrote it",
    ),
];

/// The lines of a file an exclusion covers: those holding the text, or a
/// region, from the first line whose text (leading space trimmed) starts
/// with the first string to the next that starts with the second, both
/// included.
#[derive(Clone, Copy)]
enum Span {
    Line(&'static str),
    Region(&'static str, &'static str),
}

/// The source's lines that may name the record, each with why.  An entry
/// that covers no hit fails, so the list never goes stale.
const SOURCE_EXCLUDED: [(&str, Span, &str); 4] = [
    (
        "crates/involve/tests/docs.rs",
        Span::Region(
            "// The record scans: the public pages'",
            "// End of the record scans.",
        ),
        "the scans' word lists, letters, lists and self-tests: what they look for, quoted",
    ),
    (
        "ui/src/readme.test.ts",
        Span::Region("[\"rung\", /", "[\"the record\", /"),
        "the viewer README test's own patterns: what it refuses on a README, quoted",
    ),
    (
        "crates/involve/tests/exit_codes.rs",
        Span::Line("for stale in [\"rung\""),
        "the words a refused migration must not print, quoted to test that it does not",
    ),
    (
        "tools/migrate_meaning.sh",
        Span::Line("subject='^involve: rung AN.6"),
        "the subject of the history's commits that rewrote every scene, which `git log --grep` \
         finds them by: the history keeps its rung names",
    ),
];

/// The source still to be scrubbed, a folder or a file with the rung that
/// scrubs it; a path under two entries is the longer one's.  Its hits are
/// printed, not failed; an entry with none prints "clean".  The rung of
/// 2.0.2 that holds the whole scope deletes the list.
const PENDING_SOURCE: [(&str, &str); 17] = [
    ("crates/golden", "AP.2"),
    ("crates/involve/tests/golden.rs", "AP.2"),
    ("crates/involve/tests/limits.rs", "AP.2"),
    ("crates/involve/tests/outputs.rs", "AP.2"),
    ("tests", "AP.2"),
    ("crates/tendon", "AP.3"),
    ("crates/output", "AP.3"),
    ("crates/scene", "AP.4"),
    ("crates/geom", "AP.4"),
    ("crates/involve/tests/ladders.rs", "AP.5"),
    ("crates/involve", "AP.6"),
    ("crates/viewer", "AP.7"),
    ("crates/cli", "AP.7"),
    ("crates/design", "AP.7"),
    ("crates/monitors", "AP.7"),
    ("ui/src", "AP.8"),
    ("ui/e2e", "AP.9"),
];

/// The hits a rung could not resolve to what they stood for (path, the
/// line's text, why), printed for the owner to rule; an entry with no hit
/// fails.
const UNRESOLVED: [(&str, &str, &str); 0] = [];

/// The words in `line` with their byte offsets.
fn words_at(line: &str) -> Vec<(usize, &str)> {
    let raw = line.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < raw.len() {
        if word_byte(raw[i]) {
            let start = i;
            while i < raw.len() && word_byte(raw[i]) {
                i += 1;
            }
            out.push((start, &line[start..i]));
        } else {
            i += 1;
        }
    }
    out
}

/// Whether `batch` on this line of `path` is the code's and not the
/// record's: anywhere in `crates/atomic/` (an `involve_atomic` batch is the
/// files of one result), on a line naming the type `Batch`, or on a line
/// where `batch` is a binding (`let [mut] batch`, `fn batch`, `&batch`,
/// `batch.` and a name, `batch(`, or the line's only word).
fn batch_is_code(path: &str, line: &str) -> bool {
    let words = words_at(line);
    if path.starts_with("crates/atomic/") || words.iter().any(|(_, w)| *w == "Batch") {
        return true;
    }
    if line.trim() == "batch" {
        return true;
    }
    words.iter().enumerate().any(|(k, &(at, w))| {
        if w != "batch" {
            return false;
        }
        let before = line[..at].trim_end();
        let after = &line.as_bytes()[at + w.len()..];
        let prev = k.checked_sub(1).map(|p| words[p].1);
        matches!(prev, Some("let" | "mut" | "fn")) && before.ends_with(prev.unwrap_or(""))
            || before.ends_with('&')
            || after.first() == Some(&b'(')
            || (after.first() == Some(&b'.') && after.get(1).is_some_and(|b| word_byte(*b)))
    })
}

/// The development workshop's words in `line`, pushed on `hits`:
///
/// - `pointer`: `.external/` (a folder outside the repository) and the
///   word handoff;
/// - `role`: the owner, the verifier, the builder, the delegate (or their
///   plurals), at a word's start;
/// - `attempt`: the word and a number;
/// - `engine`: the earlier engine by name (`Python engine`, `involve-py`)
///   or by its files (`involve/` and a `.py` name).
fn workshop_hits(line: &str, hits: &mut Vec<(&'static str, String)>) {
    let lower = line.to_ascii_lowercase();
    let low = lower.as_bytes();
    let ends_word = |at: usize| !low.get(at).is_some_and(|b| word_byte(*b));
    for (at, _) in lower.match_indices(".external/") {
        hits.push(("pointer", line[at..at + ".external/".len()].to_string()));
    }
    for (at, w) in words_at(&lower) {
        if w == "handoff" || w == "handoffs" {
            hits.push(("pointer", line[at..at + w.len()].to_string()));
        }
    }
    for who in ["the owner", "the verifier", "the builder", "the delegate"] {
        for (at, _) in lower.match_indices(who) {
            let mut end = at + who.len();
            if low.get(end) == Some(&b's') {
                end += 1;
            }
            if !word_before(low, at) && ends_word(end) {
                hits.push(("role", line[at..at + who.len()].to_string()));
            }
        }
    }
    for (at, _) in lower.match_indices("attempt ") {
        let after = at + "attempt ".len();
        let n = low[after..]
            .iter()
            .take_while(|b| b.is_ascii_digit())
            .count();
        if n > 0 && !word_before(low, at) {
            hits.push(("attempt", line[at..after + n].to_string()));
        }
    }
    for name in ["python engine", "involve-py"] {
        for (at, _) in lower.match_indices(name) {
            if !word_before(low, at) && ends_word(at + name.len()) {
                hits.push(("engine", line[at..at + name.len()].to_string()));
            }
        }
    }
    for (at, _) in lower.match_indices("involve/") {
        let from = at + "involve/".len();
        let stem = low[from..].iter().take_while(|b| word_byte(**b)).count();
        let end = from + stem + ".py".len();
        if stem > 0 && lower[from + stem..].starts_with(".py") && ends_word(end) {
            hits.push(("engine", line[at..end].to_string()));
        }
    }
}

/// The record's citations in a line of the source at `path`: (category,
/// the text matched).  The public pages' [`record_hits`], with `name`
/// narrowed to [`RUNG_LETTERS`] (a plan's `.0` included, an appendix's
/// section not), `batch` left to the code where [`batch_is_code`] says it
/// is the code's, and the workshop's words of [`workshop_hits`].
fn source_hits(path: &str, line: &str) -> Vec<(&'static str, String)> {
    let mut hits: Vec<(&'static str, String)> = record_hits(line)
        .into_iter()
        .filter(|(cat, text)| {
            *cat != "name"
                && !(*cat == "word"
                    && ["batch", "batches"].contains(&text.to_ascii_lowercase().as_str())
                    && batch_is_code(path, line))
        })
        .collect();
    let lower = line.to_ascii_lowercase();
    for (a, b) in name_spans(line, true) {
        let letters = line[a..b].split('.').next().unwrap_or("");
        if RUNG_LETTERS.contains(&letters) && !lower[..a].ends_with("appendix ") {
            hits.push(("name", line[a..b].to_string()));
        }
    }
    workshop_hits(line, &mut hits);
    hits
}

/// Whether `path` is `prefix` or under it.
fn under(path: &str, prefix: &str) -> bool {
    path == prefix
        || path
            .strip_prefix(prefix)
            .is_some_and(|r| r.starts_with('/'))
}

/// The files under `rel` (a folder of the repository), recursively, with
/// [`SOURCE_SKIPPED`]'s paths left out; a file that is not UTF-8 goes on
/// `unread`.
fn walk(rel: &str, out: &mut Vec<(String, String)>, unread: &mut Vec<String>) {
    let mut entries: Vec<_> = std::fs::read_dir(root().join(rel))
        .unwrap_or_else(|e| panic!("{rel}: {e}"))
        .map(|e| e.unwrap().path())
        .collect();
    entries.sort();
    for p in entries {
        let name = p.file_name().unwrap().to_string_lossy().into_owned();
        let sub = format!("{rel}/{name}");
        if SOURCE_SKIPPED.iter().any(|(s, _)| *s == sub) {
            continue;
        }
        if p.is_dir() {
            walk(&sub, out, unread);
        } else {
            match String::from_utf8(std::fs::read(&p).unwrap()) {
                Ok(text) => out.push((sub, text)),
                Err(_) => unread.push(sub),
            }
        }
    }
}

/// The source the scan reads, (path, text), and the files it could not
/// read as text: [`SOURCE_ROOTS`]' folders, and under `tests/` its `.md`
/// and `.txt` files and `reference_manifest.json`.
fn source_files() -> (Vec<(String, String)>, Vec<String>) {
    let (mut files, mut unread) = (Vec::new(), Vec::new());
    for r in SOURCE_ROOTS {
        walk(r, &mut files, &mut unread);
    }
    let (mut tests, mut tests_unread) = (Vec::new(), Vec::new());
    walk("tests", &mut tests, &mut tests_unread);
    files.extend(
        tests
            .into_iter()
            .filter(|(p, _)| prose(p) || p == "tests/reference_manifest.json"),
    );
    unread.extend(tests_unread.into_iter().filter(|p| prose(p)));
    (files, unread)
}

/// Whether `path` is a `.md` or `.txt` file.
fn prose(path: &str) -> bool {
    Path::new(path)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("md") || e.eq_ignore_ascii_case("txt"))
}

/// The lines of `text` (by index) the exclusion `span` covers.
fn covered(path: &str, text: &str, span: Span) -> Vec<usize> {
    let lines: Vec<&str> = text.lines().collect();
    match span {
        Span::Line(t) => (0..lines.len()).filter(|&n| lines[n].contains(t)).collect(),
        Span::Region(from, to) => {
            let starts = |n: usize, t: &str| lines[n].trim_start().starts_with(t);
            let a = (0..lines.len())
                .find(|&n| starts(n, from))
                .unwrap_or_else(|| panic!("{path}: no line starts with {from:?}"));
            let b = (a..lines.len())
                .find(|&n| starts(n, to))
                .unwrap_or_else(|| panic!("{path}: no line after {from:?} starts with {to:?}"));
            (a..=b).collect()
        }
    }
}

/// The source cites no development record (2.0.2): no rung's name, goal
/// file, ruling, goal item or decision, none of the record's words, no
/// pointer into a folder outside the repository, no role of the workshop
/// that made it and no earlier engine by name.  Every hit is printed under
/// its pending path; one outside [`PENDING_SOURCE`], [`SOURCE_EXCLUDED`]
/// and [`UNRESOLVED`] fails, and so does an exclusion or an unresolved
/// entry that covers nothing.
#[test]
fn the_source_cites_no_record() {
    let (files, unread) = source_files();
    for (p, why) in SOURCE_SKIPPED {
        println!("skipped {p}: {why}");
    }
    println!(
        "skipped {} file(s) that are not UTF-8 (meshes, archives, images, packed scenes)",
        unread.len()
    );
    for (p, _) in PENDING_SOURCE {
        assert!(
            root().join(p).exists(),
            "PENDING_SOURCE names {p}, not a path"
        );
    }
    let mut excluded = [0usize; SOURCE_EXCLUDED.len()];
    let mut unresolved = [0usize; UNRESOLVED.len()];
    let mut unresolved_hits = Vec::new();
    let mut pending: Vec<Vec<String>> = vec![Vec::new(); PENDING_SOURCE.len()];
    let mut bad = Vec::new();
    for (path, text) in &files {
        let mut cover: Vec<Option<usize>> = vec![None; text.lines().count()];
        for (k, (p, span, _)) in SOURCE_EXCLUDED.iter().enumerate() {
            if p == path {
                for n in covered(path, text, *span) {
                    cover[n] = Some(k);
                }
            }
        }
        let home = PENDING_SOURCE
            .iter()
            .enumerate()
            .filter(|(_, (p, _))| under(path, p))
            .max_by_key(|(_, (p, _))| p.len())
            .map(|(k, _)| k);
        for (n, line) in text.lines().enumerate() {
            let hits = source_hits(path, line);
            if hits.is_empty() {
                continue;
            }
            if let Some(k) = cover[n] {
                excluded[k] += hits.len();
                continue;
            }
            for (cat, t) in hits {
                let h = format!("{path}:{} ({cat}): {t}", n + 1);
                if let Some(k) = UNRESOLVED
                    .iter()
                    .position(|(p, t, _)| p == path && line.contains(t))
                {
                    unresolved[k] += 1;
                    unresolved_hits.push(h);
                } else if let Some(k) = home {
                    pending[k].push(h);
                } else {
                    bad.push(h);
                }
            }
        }
    }
    for (k, (p, rung)) in PENDING_SOURCE.iter().enumerate() {
        if pending[k].is_empty() {
            println!("{p} ({rung}): clean");
        } else {
            println!("{p} ({rung}): {} hit(s)", pending[k].len());
            for h in &pending[k] {
                println!("  {h}");
            }
        }
    }
    for h in &unresolved_hits {
        println!("unresolved: {h}");
    }
    assert!(
        bad.is_empty(),
        "{} citation(s) of the development record in the source; say what was decided, \
         measured or found, and a release (\"since 1.23.0\") where the rung was:\n{}",
        bad.len(),
        bad.join("\n")
    );
    for (k, (p, _, why)) in SOURCE_EXCLUDED.iter().enumerate() {
        assert!(
            excluded[k] > 0,
            "{p} is excluded ({why}) but its lines cite nothing: take it off the list"
        );
    }
    for (k, (p, t, why)) in UNRESOLVED.iter().enumerate() {
        assert!(
            unresolved[k] > 0,
            "{p}'s {t:?} is unresolved ({why}) but cites nothing: take it off the list"
        );
    }
}

/// The source scan's own cases (2.0.2): what it finds and what it leaves,
/// the public pages' categories with the source's narrowing and every word
/// it adds.
#[test]
fn the_source_scan_finds_what_it_looks_for() {
    let src = "crates/x/src/lib.rs";
    let hit: [(&str, &str, &str, &str); 23] = [
        (src, "the batch's item 5", "word", "batch"),
        (src, "two batches of runs", "word", "batches"),
        (src, "as goal-v1.23.0's item 2 says", "goal", "goal-v1"),
        (src, "rung AH.3 drew them", "word", "rung"),
        (src, "rung AH.3 drew them", "name", "AH.3"),
        (src, "since AO.3, 2.0.1", "name", "AO.3"),
        (src, "Y.0's plan, rule 3", "name", "Y.0"),
        (src, "criterion A.6 of level 5", "name", "A.6"),
        (src, "(rung F.9)", "name", "F.9"),
        (
            src,
            "in .external/handoff/notes.md",
            "pointer",
            ".external/",
        ),
        (src, "in .external/handoff/notes.md", "pointer", "handoff"),
        (src, "the Handoff's report", "pointer", "Handoff"),
        (src, "the owner's ruling Q2 (a)", "role", "the owner"),
        (src, "as the verifier found", "role", "the verifier"),
        (src, "The builder measured it", "role", "The builder"),
        (src, "the delegate's ruling", "role", "the delegate"),
        (src, "the verifiers' faults", "role", "the verifier"),
        (src, "attempt 2 failed", "attempt", "attempt 2"),
        (src, "its Attempt 3", "attempt", "Attempt 3"),
        (
            src,
            "as the Python engine's argmin",
            "engine",
            "Python engine",
        ),
        (
            src,
            "what involve-py's monitors did",
            "engine",
            "involve-py",
        ),
        (
            src,
            "ported from involve/scene.py",
            "engine",
            "involve/scene.py",
        ),
        (
            "crates/atomic/src/lib.rs",
            "the batch's ruling",
            "word",
            "ruling",
        ),
    ];
    for (path, line, cat, text) in hit {
        let got = source_hits(path, line);
        assert!(
            got.iter().any(|(c, t)| *c == cat && t == text),
            "{path}: {line:?}: wants ({cat}) {text:?}, found {got:?}"
        );
    }
    let miss: [(&str, &str); 14] = [
        (
            src,
            "a coefficient MU.1, the steps T.1 and T.2, I.2 and O.4",
        ),
        (src, "AP.1 is no letter of the table, nor ABC.1"),
        (src, "Batch::new(dir)"),
        (src, "let mut batch = involve_atomic::Batch::new(dir);"),
        (src, "let mut batch = Vec::new();"),
        (src, "        batch.commit()?;"),
        (src, "        batch"),
        (src, "let (runs, wall) = batch(&CELL, \"l5\", &names, 2);"),
        (
            "crates/atomic/src/lib.rs",
            "a batch of files, renamed in order",
        ),
        (src, "appendix A.5 of the plan"),
        (
            src,
            "the ownership, a builder, the delegated work, re-verified",
        ),
        (src, "an attempted fit, attempts 3 and attempt. 2"),
        (
            src,
            "python3 tools/bench.py, involve/src/lib.rs, involve-python",
        ),
        (src, "an external/ folder and a handoffish word"),
    ];
    for (path, line) in miss {
        let got = source_hits(path, line);
        assert!(
            got.is_empty(),
            "{path}: {line:?}: wants nothing, found {got:?}"
        );
    }
    assert!(
        RUNG_LETTERS.windows(2).all(|w| w[0] < w[1])
            && RUNG_LETTERS
                .iter()
                .all(|l| (1..=2).contains(&l.len()) && l.bytes().all(|b| b.is_ascii_uppercase())),
        "RUNG_LETTERS holds one or two capitals each, sorted and once"
    );
}

// End of the record scans.
