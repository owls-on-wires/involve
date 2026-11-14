//! The published documentation and examples held to the code (rung V.9),
//! in the fast tier:
//!
//! - `docs/scene-format.md` is what `involve_scene::format::reference`
//!   writes from the scene crate's own tables, byte for byte
//!   (`INVOLVE_WRITE_DOCS=1` rewrites it: `tools/gen_format_docs.sh`);
//! - the format's defaults for the step are the solver's constants;
//! - each of `examples/*.iscene` is its smoke scene packed by this binary
//!   (`involve pack`, byte for byte), runs, and gives the smoke run's
//!   events;
//! - (GOAL.md v1.3, rung D.1) `docs/viewer.md` and `docs/protocol.md` are
//!   `ui/README.md`'s "Using the viewer" and `ui/PROTOCOL.md` copied in,
//!   `docs/README.md` names every page of the folder, and
//!   `tools/pack_docs.sh`'s tarball is the folder, file for file.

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

/// The examples: (name, the smoke run it is packed from).
const EXAMPLES: [(&str, &str); 5] = [
    ("capstan", "T1/capstan_180_mu0.3_x1.01"),
    ("drum", "T1/drum_p1.2mm"),
    ("faults", "T1/faults"),
    ("hang", "T1/hang_down"),
    ("stop", "T1/stop"),
];

fn root() -> PathBuf {
    involve_testkit::repo_root()
}

#[test]
fn the_scene_format_reference_is_what_the_code_writes() {
    let p = root().join("docs/scene-format.md");
    let want = involve_scene::format::reference();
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

#[test]
fn the_examples_are_the_smoke_scenes_packed_and_run() {
    let ex = root().join("examples");
    let mut found: Vec<String> = std::fs::read_dir(&ex)
        .unwrap()
        .filter_map(|e| {
            let p = e.unwrap().path();
            (p.extension().is_some_and(|x| x == "iscene"))
                .then(|| p.file_stem().unwrap().to_string_lossy().into_owned())
        })
        .collect();
    found.sort();
    assert_eq!(
        found,
        EXAMPLES.map(|(n, _)| n.to_string()),
        "examples/ holds the five examples"
    );
    let tmp = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "examples");
    for (name, smoke) in EXAMPLES {
        let file = ex.join(format!("{name}.iscene"));
        let size = std::fs::metadata(&file).unwrap().len();
        assert!(
            size < 100_000,
            "{name}.iscene is {size} bytes: an example is small"
        );
        // packed by this binary from the smoke scene, byte for byte
        let src = involve_testkit::smoke_dir().join(smoke);
        let packed = tmp.join(format!("{name}.iscene"));
        let o = run(&[
            &"pack",
            &src.join("scene.json"),
            &"-o",
            &packed,
            &"--name",
            &name,
        ]);
        ok(&o, "pack");
        assert!(
            std::fs::read(&packed).unwrap() == std::fs::read(&file).unwrap(),
            "examples/{name}.iscene is not `involve pack {smoke}/scene.json --name {name}` of this \
             binary: pack it again (CONTRIBUTING.md, \"The shipped examples\")"
        );
        // runs from the folder it is in, its .isim beside it, and gives
        // the smoke run's events
        let at = tmp.join(name);
        std::fs::create_dir_all(&at).unwrap();
        std::fs::copy(&file, at.join(format!("{name}.iscene"))).unwrap();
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
        let events = |v: &[(String, Vec<u8>)]| {
            v.iter()
                .find(|(n, _)| n == "events.csv")
                .map(|(_, b)| b.clone())
                .unwrap()
        };
        assert!(
            events(&got) == std::fs::read(src.join("events.csv")).unwrap(),
            "{name}: events.csv is not the smoke run's"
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
// GOAL.md v1.3, rungs D.1 and D.2: the folder `docs/` whole on its own, its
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
    out.sort();
    out
}

/// `docs/README.md` is the folder's index (rung D.1): every file of the
/// folder is a row of its table, every row is a file of the folder or a
/// page still to come (its row says so and names its rung), and a row says
/// "generated" exactly when its page carries the generator's line.  The
/// folder holds pages (`*.md`) and, under `examples/`, the examples: nothing
/// else ships in the tarball.
#[test]
fn the_index_names_every_page_of_the_folder() {
    let docs = root().join("docs");
    let files = tree(&docs, &docs);
    for f in &files {
        assert!(
            (Path::new(f).extension().is_some_and(|x| x == "md") && !f.contains('/'))
                || f.starts_with("examples/"),
            "docs/{f}: the folder holds pages (*.md) and examples/ only"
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
            let gen_line = text
                .lines()
                .take(4)
                .any(|l| l.starts_with("<!-- Generated") || l.starts_with("<!-- Copied"));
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
    sorted.sort();
    assert_eq!(
        listing, sorted,
        "the tarball's members are not in name order"
    );
    assert_eq!(listing, want, "the tarball's files are not the folder's");
    println!("{} files in the docs tarball", listing.len());
    let _ = std::fs::remove_dir_all(&tmp);
}
