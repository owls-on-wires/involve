//! The published documentation and examples held to the code (rung V.9),
//! in the fast tier:
//!
//! - `docs/scene-format.md` is what `involve_scene::format::reference`
//!   writes from the scene crate's own tables, byte for byte
//!   (`INVOLVE_WRITE_DOCS=1` rewrites it: `tools/gen_format_docs.sh`);
//! - the format's defaults for the step are the solver's constants;
//! - each of `examples/*.iscene` is its smoke scene packed by this binary
//!   (`involve pack`, byte for byte), runs, and gives the smoke run's
//!   events.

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
