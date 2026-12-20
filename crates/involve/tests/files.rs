//! The one-file commands against the binary (rung V.1, 1.0.0): where a
//! run of a container goes, a refusal packed as an `.isim`, `check` on
//! containers, `pack` / `unpack`, and `serve` / `view` on a file printing
//! the URL they serve.  The smoke subset's scenes; the fast tier.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::io::{BufRead, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

fn bin() -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_involve"));
    c.env("INVOLVE_NO_BROWSER", "1");
    c
}

fn run(args: &[&dyn AsRef<std::ffi::OsStr>]) -> Output {
    let mut c = bin();
    for a in args {
        c.arg(a);
    }
    c.output().expect("the binary runs")
}

fn text(o: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

fn tmp(name: &str) -> PathBuf {
    involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), name)
}

fn stop() -> PathBuf {
    involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1/stop")
}

/// T1/stop with its land guide lifted 0.1 mm off A's top face: the start
/// checks refuse it (`guide_off_mesh`), with its meshes beside it.
fn refused_scene(d: &Path) -> PathBuf {
    let s = d.join("lifted");
    std::fs::create_dir_all(&s).unwrap();
    for f in ["A.stl", "B.stl"] {
        std::fs::copy(stop().join(f), s.join(f)).unwrap();
    }
    let text = std::fs::read_to_string(stop().join("scene.json")).unwrap();
    let old = "\"name\": \"land\",\n     \"point\": [\n      0,\n      0,\n      0\n     ]";
    assert!(text.contains(old), "T1/stop's land guide as written");
    let lifted = text.replace(
        old,
        "\"name\": \"land\",\n     \"point\": [\n      0,\n      0,\n      0.0001\n     ]",
    );
    std::fs::write(s.join("scene.json"), lifted).unwrap();
    s.join("scene.json")
}

#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "a test's quantities, named as in its derivation"
)]
fn a_run_of_a_container_goes_beside_it_or_where_out_says() {
    let d = tmp("targets");
    let iscene = d.join("stop.iscene");
    assert!(run(&[&"pack", &stop(), &"-o", &iscene]).status.success());
    // beside it
    let o = run(&[&"run", &iscene]);
    assert!(o.status.success(), "{}", text(&o));
    assert!(d.join("stop.isim").is_file());
    // --out DIR: the four loose files, as before, and (rung AG.2) the
    // .isim the manifest names beside them
    let o = run(&[&"run", &iscene, &"--out", &d.join("dir")]);
    assert!(o.status.success(), "{}", text(&o));
    for f in [
        "trajectory.npz",
        "tendon.npz",
        "events.csv",
        "summary.md",
        "stop.isim",
    ] {
        assert!(d.join("dir").join(f).is_file(), "{f}");
    }
    // --out y.isim, from a container and from a loose scene: the same
    // members bar the scene's name in the outputs
    let o = run(&[&"run", &iscene, &"--out", &d.join("y.isim")]);
    assert!(o.status.success(), "{}", text(&o));
    let o = run(&[
        &"run",
        &stop().join("scene.json"),
        &"--out",
        &d.join("loose.isim"),
    ]);
    assert!(o.status.success(), "{}", text(&o));
    let (y, l) = (
        involve_container::Container::open(d.join("y.isim")).unwrap(),
        involve_container::Container::open(d.join("loose.isim")).unwrap(),
    );
    assert_eq!(y.members(), l.members());
    for m in [
        "involve.json",
        "scene.json",
        "meshes/A.stl",
        "meshes/B.stl",
        "events.csv",
    ] {
        assert!(y.read(m).unwrap() == l.read(m).unwrap(), "{m}");
    }
    // no .isim written over its own scene, no .iscene as a run's output;
    // an .isim's scene still needs --out (rung B.1: a loose scene no longer
    // does, `a_loose_scene_runs_into_its_isim_in_its_folder`)
    for (args, why) in [
        (
            vec![d.join("stop.isim")],
            "give --out DIR or --out new.isim",
        ),
        (
            vec![d.join("stop.isim"), "--out".into(), d.join("stop.isim")],
            "written over the scene it runs",
        ),
        (
            vec![iscene.clone(), "--out".into(), d.join("z.iscene")],
            "a run writes an .isim or a folder",
        ),
    ] {
        let mut c = bin();
        c.arg("run").args(&args);
        let o = c.output().unwrap();
        assert_eq!(o.status.code(), Some(64), "{args:?}: {}", text(&o));
        assert!(text(&o).contains(why), "{args:?}: {}", text(&o));
    }
    // an .isim's scene runs again, to a new file
    let o = run(&[
        &"run",
        &d.join("stop.isim"),
        &"--out",
        &d.join("again.isim"),
    ]);
    assert!(o.status.success(), "{}", text(&o));
    // several containers without --out: each beside its own
    let other = d.join("sub");
    std::fs::create_dir_all(&other).unwrap();
    std::fs::copy(&iscene, other.join("stop.iscene")).unwrap();
    std::fs::remove_file(d.join("stop.isim")).unwrap();
    let o = run(&[&"run", &iscene, &other.join("stop.iscene"), &"--jobs", &"2"]);
    assert!(o.status.success(), "{}", text(&o));
    assert!(d.join("stop.isim").is_file() && other.join("stop.isim").is_file());
    // no temporary folder or file left behind
    for e in std::fs::read_dir(&d).unwrap() {
        let n = e.unwrap().file_name().to_string_lossy().into_owned();
        assert!(!n.starts_with('.'), "left behind: {n}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// A run's summary.md with the two lines that time the run (its wall
/// time and the route checks' CPU) dropped: the rest is what the run
/// computed, the same bytes every time (the golden test masks the same
/// two, `golden.rs`).
fn untimed(summary: &[u8]) -> String {
    String::from_utf8_lossy(summary)
        .lines()
        .filter(|l| !l.starts_with("- wall time") && !l.starts_with("- route checks:"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Two `.isim`s hold the same members, each the same bytes, summary.md
/// [`untimed`].
fn same_isim(left: &Path, right: &Path) {
    let (one, two) = (
        involve_container::Container::open(left).unwrap(),
        involve_container::Container::open(right).unwrap(),
    );
    let shown = format!("{} and {}", left.display(), right.display());
    assert_eq!(one.members(), two.members(), "{shown}");
    for m in one.members() {
        let (mine, theirs) = (one.read(m).unwrap(), two.read(m).unwrap());
        if m == "summary.md" {
            assert_eq!(untimed(&mine), untimed(&theirs), "{shown}: {m}");
        } else {
            assert!(mine == theirs, "{shown}: {m} differs");
        }
    }
}

/// An `.isim`'s run files are the loose files `--out DIR` writes, byte for
/// byte, summary.md [`untimed`]: every form of `--out` writes what the
/// folder run writes, and the folder run is what the golden digests hold.
fn isim_is_folder(isim: &Path, dir: &Path) {
    let c = involve_container::Container::open(isim).unwrap();
    for f in ["trajectory.npz", "tendon.npz", "events.csv", "summary.md"] {
        let (p, q) = (c.read(f).unwrap(), std::fs::read(dir.join(f)).unwrap());
        if f == "summary.md" {
            assert_eq!(untimed(&p), untimed(&q), "{f}");
        } else {
            assert!(
                p == q,
                "{}: {f} differs from {}'s",
                isim.display(),
                dir.display()
            );
        }
    }
}

/// T1/stop copied into `d/<folder>/<file>` with its meshes beside it.
fn loose_stop(d: &Path, folder: &str, file: &str) -> PathBuf {
    let s = d.join(folder);
    std::fs::create_dir_all(&s).unwrap();
    for f in ["A.stl", "B.stl"] {
        std::fs::copy(stop().join(f), s.join(f)).unwrap();
    }
    std::fs::copy(stop().join("scene.json"), s.join(file)).unwrap();
    s.join(file)
}

/// The names of what a folder holds, sorted.
fn listing(d: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(d)
        .unwrap_or_else(|e| panic!("{}: {e}", d.display()))
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    v.sort();
    v
}

/// Rung B.1 (goal-v1.5.0 item 1): `involve run` on a loose scene file, or
/// a folder holding one, with no `--out` writes `<name>.isim` in the
/// scene's folder, `<name>` as `pack --name` names it
/// (`involve_container::default_name`: the file's name without `.json`,
/// or its folder's for a `scene.json`); an existing one is refused (74)
/// and nothing is written unless `--force`; several loose scenes each get
/// theirs.  The default writes what `--out y.isim` writes for the same
/// scene, and `--out y.isim` what `--out DIR` writes.
#[test]
fn a_loose_scene_runs_into_its_isim_in_its_folder() {
    let d = tmp("loose-default");
    // a scene.json: named after its folder
    let scene = loose_stop(&d, WHEEL, "scene.json");
    let isim = d.join(WHEEL).join(format!("{WHEEL}.isim"));
    let o = run(&[&"run", &scene, &"-q"]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
    assert!(isim.is_file(), "{}", text(&o));
    let c = involve_container::Container::open(&isim).unwrap();
    assert_eq!(c.manifest().name, WHEEL);
    // the name is pack's: `pack` with no --name gives the same manifest
    let packed = d.join("packed.iscene");
    assert!(run(&[&"pack", &scene, &"-o", &packed]).status.success());
    assert_eq!(
        involve_container::Container::open(&packed)
            .unwrap()
            .manifest()
            .name,
        WHEEL
    );
    // what --out y.isim writes for the same scene, and that is --out DIR's
    let o = run(&[&"run", &scene, &"-q", &"--out", &d.join("y.isim")]);
    assert!(o.status.success(), "{}", text(&o));
    same_isim(&isim, &d.join("y.isim"));
    let o = run(&[&"run", &scene, &"-q", &"--out", &d.join("dir")]);
    assert!(o.status.success(), "{}", text(&o));
    isim_is_folder(&d.join("y.isim"), &d.join("dir"));
    // run again: refused (74), the file and the folder untouched
    let before = (std::fs::read(&isim).unwrap(), listing(&d.join(WHEEL)));
    for again in [scene.clone(), d.join(WHEEL)] {
        let o = run(&[&"run", &again, &"-q"]);
        assert_eq!(o.status.code(), Some(74), "{}", text(&o));
        assert!(
            text(&o).contains(&format!("{}: exists", isim.display())),
            "{}",
            text(&o)
        );
        assert!(text(&o).contains("--force replaces it"), "{}", text(&o));
        assert!(before.0 == std::fs::read(&isim).unwrap());
        assert_eq!(before.1, listing(&d.join(WHEEL)));
    }
    // --force replaces it; the folder given for its scene writes the same file
    std::fs::remove_file(&isim).unwrap();
    let o = run(&[&"run", &d.join(WHEEL), &"-q"]);
    assert!(o.status.success(), "{}", text(&o));
    same_isim(&isim, &d.join("y.isim"));
    let o = run(&[&"run", &d.join(WHEEL), &"-q", &"--force"]);
    assert!(o.status.success(), "{}", text(&o));
    same_isim(&isim, &d.join("y.isim"));
    // a file not named scene.json: named after the file
    let arm = loose_stop(&d, "parts", "arm.json");
    let o = run(&[&"run", &arm, &"-q"]);
    assert!(o.status.success(), "{}", text(&o));
    let c = involve_container::Container::open(d.join("parts/arm.isim")).unwrap();
    assert_eq!(c.manifest().name, "arm");
    // several loose scenes each get theirs, side by side
    std::fs::remove_file(&isim).unwrap();
    std::fs::remove_file(d.join("parts/arm.isim")).unwrap();
    let o = run(&[&"run", &scene, &arm, &"--jobs", &"2"]);
    assert!(o.status.success(), "{}", text(&o));
    assert!(isim.is_file() && d.join("parts/arm.isim").is_file());
    // two that would write one file are refused before either runs (64)
    std::fs::remove_file(&isim).unwrap();
    let o = run(&[&"run", &scene, &d.join(WHEEL)]);
    assert_eq!(o.status.code(), Some(64), "{}", text(&o));
    assert!(text(&o).contains("two runs would write"), "{}", text(&o));
    assert!(!isim.exists());
    // a scene that is not there is the read's failure (74), nothing written
    let o = run(&[&"run", &d.join(WHEEL).join("none.json")]);
    assert_eq!(o.status.code(), Some(74), "{}", text(&o));
    assert!(!d.join(WHEEL).join("none.isim").exists());
    // a dry run writes nothing
    let o = run(&[&"run", &scene, &"--dry-run"]);
    assert!(o.status.success(), "{}", text(&o));
    assert!(!isim.exists());
    // no temporary folder or file left behind
    for f in [d.clone(), d.join(WHEEL), d.join("parts")] {
        for n in listing(&f) {
            assert!(!n.starts_with('.'), "left behind: {n}");
        }
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// Rung B.1: the words that state where a run without `--out` goes say
/// the new rule, each with the example a test runs or computes, and none
/// still states 1.4.1's refusal of a loose scene.  The sentences, the
/// files that hold them and what holds each:
///
/// - `involve help run` (and so `docs/cli.md`, written from it): the
///   default for a loose scene, `wheel/scene.json -> wheel/wheel.isim`,
///   run by `a_loose_scene_runs_into_its_isim_in_its_folder`; an `x.isim`
///   still needs `--out` (64), `the_forms_that_worked_write_what_they_wrote`;
/// - README's *What a run does*: the same rule and example, and a second
///   run refused (74) writing nothing, `a_loose_scene_runs_into_...`;
/// - README's *One file per scene, one per run*: the command line
///   `./involve run wheel/scene.json  # -> wheel/wheel.isim`, the same test;
/// - `docs/outputs.md`: the `.isim` the default beside an `.iscene` and in
///   a loose scene's folder, both tests;
/// - `docs/building-scenes.md`: `docs/examples/1-hang/scene.json` into
///   `docs/examples/1-hang/1-hang.isim`, the name computed here by pack's
///   rule.
#[test]
fn the_words_say_where_a_run_goes() {
    let root = involve_testkit::repo_root();
    let flat = |t: &str| t.split_whitespace().collect::<Vec<_>>().join(" ");
    let read = |f: &str| flat(&std::fs::read_to_string(root.join(f)).unwrap());
    let help = flat(&String::from_utf8(run(&[&"help", &"run"]).stdout).unwrap());
    let example = format!("{WHEEL}/scene.json -> {WHEEL}/{WHEEL}.isim");
    for (file, text, want) in [
        (
            "involve help run",
            help.clone(),
            vec![
                "a loose scene (a scene file, or a folder holding one) into NAME.isim in the scene file's folder, NAME as involve pack names it",
                example.as_str(),
                "An x.isim needs --out, refused (64) without it",
            ],
        ),
        (
            "docs/cli.md",
            read("docs/cli.md"),
            vec![
                "into NAME.isim in the scene file's folder",
                example.as_str(),
            ],
        ),
        (
            "docs/outputs.md",
            read("docs/outputs.md"),
            vec![
                "the default: beside an `.iscene`, and in a loose scene's folder, named as `involve pack` names the scene",
            ],
        ),
        (
            "docs/building-scenes.md",
            read("docs/building-scenes.md"),
            vec!["`docs/examples/1-hang/scene.json` into `docs/examples/1-hang/1-hang.isim`"],
        ),
    ] {
        for w in want {
            assert!(text.contains(&flat(w)), "{file} does not say: {w}");
        }
        // 1.4.1's refusal, in its words
        for old in [
            "a loose scene.json, a folder or an x.isim needs --out",
            "the default for an `.iscene`, or",
        ] {
            assert!(!text.contains(old), "{file} still says: {old}");
        }
    }
    // the examples' names are pack's rule's
    assert_eq!(
        involve_container::default_name(&root.join("docs/examples/1-hang/scene.json")),
        "1-hang"
    );
    assert_eq!(
        involve_container::default_name(Path::new(&format!("{WHEEL}/scene.json"))),
        WHEEL
    );
}

/// The folder the default's example names (`involve help run`, README):
/// the loose-scene test runs a scene in a folder of this name.
const WHEEL: &str = "wheel";

/// Rung B.1: the forms 1.4.1 wrote write what they wrote.  An `x.iscene`
/// with no `--out` still writes `x.isim` beside it, the same file as
/// `--out y.isim` gives; the run inside an `.isim` (which still needs
/// `--out`) writes what its `.iscene` writes; `--out y.isim` from a
/// container writes what `--out DIR` writes.
#[test]
fn the_forms_that_worked_write_what_they_wrote() {
    let d = tmp("forms");
    let iscene = d.join("stop.iscene");
    assert!(run(&[&"pack", &stop(), &"-o", &iscene]).status.success());
    let o = run(&[&"run", &iscene, &"-q"]);
    assert!(o.status.success(), "{}", text(&o));
    let o = run(&[&"run", &iscene, &"-q", &"--out", &d.join("y.isim")]);
    assert!(o.status.success(), "{}", text(&o));
    same_isim(&d.join("stop.isim"), &d.join("y.isim"));
    let o = run(&[&"run", &iscene, &"-q", &"--out", &d.join("dir")]);
    assert!(o.status.success(), "{}", text(&o));
    isim_is_folder(&d.join("y.isim"), &d.join("dir"));
    // an .isim needs --out (64), and nothing is written
    let before = listing(&d);
    let o = run(&[&"run", &d.join("stop.isim")]);
    assert_eq!(o.status.code(), Some(64), "{}", text(&o));
    assert!(
        text(&o).contains("give --out DIR or --out new.isim"),
        "{}",
        text(&o)
    );
    assert_eq!(before, listing(&d));
    // with --out, its scene runs to the members its .iscene gives; the
    // two npz files and summary.md name the scene's path, so differ by it
    let o = run(&[
        &"run",
        &d.join("stop.isim"),
        &"-q",
        &"--out",
        &d.join("again.isim"),
    ]);
    assert!(o.status.success(), "{}", text(&o));
    let (a, s) = (
        involve_container::Container::open(d.join("again.isim")).unwrap(),
        involve_container::Container::open(d.join("stop.isim")).unwrap(),
    );
    assert_eq!(a.members(), s.members());
    for m in [
        "involve.json",
        "scene.json",
        "meshes/A.stl",
        "meshes/B.stl",
        "events.csv",
    ] {
        assert!(a.read(m).unwrap() == s.read(m).unwrap(), "{m}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_refused_start_packs_its_refusal() {
    let d = tmp("refusal");
    let scene = refused_scene(&d);
    let o = run(&[&"run", &scene, &"--out", &d.join("folder")]);
    assert_eq!(o.status.code(), Some(2), "{}", text(&o));
    let iscene = d.join("lifted.iscene");
    // rung AG.3: pack refuses what the start checks refuse; --no-check
    // packs it, since a packed scene is also how a fault is reported
    assert!(
        run(&[&"pack", &scene, &"-o", &iscene, &"--no-check"])
            .status
            .success()
    );
    let o = run(&[&"check", &iscene]);
    assert_eq!(o.status.code(), Some(2), "{}", text(&o));
    assert!(text(&o).contains("guide_off_mesh"), "{}", text(&o));
    let o = run(&[&"run", &iscene]);
    assert_eq!(o.status.code(), Some(2), "{}", text(&o));
    let isim = d.join("lifted.isim");
    assert!(
        text(&o).contains(&format!("refused to start; see {}", isim.display())),
        "{}",
        text(&o)
    );
    let c = involve_container::Container::open(&isim).unwrap();
    assert!(c.manifest().refused);
    assert_eq!(
        &c.members()[c.members().len() - 2..],
        ["events.csv", "summary.md"]
    );
    assert!(!c.has("trajectory.npz"));
    // the refusal's events are the folder run's, to the byte
    assert!(c.read("events.csv").unwrap() == std::fs::read(d.join("folder/events.csv")).unwrap());
    let ev = String::from_utf8(c.read("events.csv").unwrap()).unwrap();
    assert!(ev.contains("guide_off_mesh"), "{ev}");
    // and it is a scene to the viewer, with its events
    let s = String::from_utf8(c.read("summary.md").unwrap()).unwrap();
    assert!(s.contains(&format!("- scene: {}", iscene.display())), "{s}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn check_reads_every_kind_of_scene() {
    let d = tmp("check");
    let iscene = d.join("stop.iscene");
    assert!(run(&[&"pack", &stop(), &"-o", &iscene]).status.success());
    assert!(run(&[&"run", &iscene]).status.success());
    for s in [
        stop().join("scene.json"),
        stop(),
        iscene.clone(),
        d.join("stop.isim"),
    ] {
        let o = run(&[&"check", &s]);
        assert!(o.status.success(), "{}: {}", s.display(), text(&o));
        assert!(text(&o).contains("the start checks pass"), "{}", text(&o));
    }
    // a damaged container is an error naming it, not a crash
    std::fs::write(d.join("bad.iscene"), b"PK\x03\x04 not really").unwrap();
    let o = run(&[&"check", &d.join("bad.iscene")]);
    assert_eq!(o.status.code(), Some(65), "{}", text(&o));
    assert!(
        text(&o).contains("bad.iscene: not an Involve container"),
        "{}",
        text(&o)
    );
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn pack_and_unpack_on_the_command_line() {
    let d = tmp("pack-cli");
    let (a, b) = (d.join("a.iscene"), d.join("b.iscene"));
    let o = run(&[&"pack", &stop(), &"-o", &a]);
    assert!(o.status.success(), "{}", text(&o));
    assert!(
        text(&o).contains(".iscene of \"stop\", 4 members (2 meshes)"),
        "{}",
        text(&o)
    );
    assert!(
        run(&[
            &"pack",
            &stop().join("scene.json"),
            &"--out",
            &b,
            &"--name",
            &"stop"
        ])
        .status
        .success()
    );
    assert!(
        std::fs::read(&a).unwrap() == std::fs::read(&b).unwrap(),
        "packed twice, two files"
    );
    let o = run(&[&"unpack", &a, &"-o", &d.join("u")]);
    assert!(o.status.success(), "{}", text(&o));
    assert!(text(&o).contains("4 members from"), "{}", text(&o));
    for (args, code, why) in [
        (vec!["pack"], 64, "a scene and -o FILE"),
        (
            vec!["pack", "x", "-o", "y.zip"],
            64,
            "must end in .iscene or .isim",
        ),
        (vec!["pack", "x", "--frob"], 64, "unknown option"),
        (vec!["unpack", "x.isim"], 64, "a file and -o DIR"),
        (
            vec![
                "pack",
                "/nonexistent-involve/scene.json",
                "-o",
                "/nonexistent-involve/x.iscene",
            ],
            74,
            "could not be read",
        ),
        (
            vec![
                "unpack",
                "/nonexistent-involve/x.isim",
                "-o",
                "/nonexistent-involve/u",
            ],
            74,
            "x.isim",
        ),
    ] {
        let o = run(&args
            .iter()
            .map(|s| s as &dyn AsRef<std::ffi::OsStr>)
            .collect::<Vec<_>>());
        assert_eq!(o.status.code(), Some(code), "{args:?}: {}", text(&o));
        assert!(text(&o).contains(why), "{args:?}: {}", text(&o));
    }
    let o = run(&[&"pack", &a, &"-o", &d.join("c.iscene")]);
    assert_eq!(o.status.code(), Some(64), "{}", text(&o));
    let o = run(&[&"unpack", &a, &"-o", &d.join("u")]);
    assert_eq!(o.status.code(), Some(74), "{}", text(&o));
    assert!(text(&o).contains("not empty"), "{}", text(&o));
    let _ = std::fs::remove_dir_all(&d);
}

/// A server started by the binary, killed when dropped.
struct Served(std::process::Child, String);

impl Drop for Served {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Starts `involve args...` and reads its first line: the URL it serves.
fn serve(args: &[&dyn AsRef<std::ffi::OsStr>]) -> Served {
    let mut c = bin();
    for a in args {
        c.arg(a);
    }
    let mut child = c
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("the binary starts");
    let mut line = String::new();
    std::io::BufReader::new(child.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
    Served(child, line)
}

/// GET `path` from `host:port`: (status line, body).
fn get(addr: &str, path: &str) -> (String, String) {
    let mut s = std::net::TcpStream::connect(addr).unwrap();
    write!(
        s,
        "GET {path} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n"
    )
    .unwrap();
    let mut r = Vec::new();
    s.read_to_end(&mut r).unwrap();
    let r = String::from_utf8_lossy(&r).into_owned();
    let (head, body) = r.split_once("\r\n\r\n").unwrap_or((&r, ""));
    (
        head.lines().next().unwrap_or("").to_string(),
        body.to_string(),
    )
}

fn addr_of(line: &str) -> String {
    let i = line
        .find("http://")
        .unwrap_or_else(|| panic!("no URL in {line:?}"))
        + 7;
    line[i..].split('/').next().unwrap().to_string()
}

#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "a test's quantities, named as in its derivation"
)]
fn serve_and_view_on_a_file_print_the_url_they_serve() {
    let d = tmp("view");
    let iscene = d.join("stop.iscene");
    assert!(run(&[&"pack", &stop(), &"-o", &iscene]).status.success());
    assert!(run(&[&"run", &iscene]).status.success());
    let isim = d.join("stop.isim");
    // view: a free port, the run's id in the URL, the browser not opened here
    let v = serve(&[&"view", &isim]);
    assert!(v.1.starts_with("Involve UI: http://127.0.0.1:"), "{}", v.1);
    assert!(v.1.contains("/?run=0%2Fstop.isim"), "{}", v.1);
    let addr = addr_of(&v.1);
    assert_ne!(addr, "127.0.0.1:0");
    let (status, body) = get(&addr, "/api/runs");
    assert!(status.contains("200"), "{status}");
    let j = involve_scene::json::loads(&body).unwrap();
    let runs = match j.get("runs") {
        Some(involve_scene::json::Json::Array(a)) => a.clone(),
        _ => panic!("{body}"),
    };
    assert_eq!(runs.len(), 1, "one file, one run: {body}");
    let id = |r: &involve_scene::json::Json| {
        r.get("id")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string()
    };
    assert_eq!(id(&runs[0]), "0/stop.isim");
    assert_eq!(runs[0].get("name").and_then(|x| x.as_str()), Some("stop"));
    assert_eq!(
        runs[0].get("scene").and_then(|x| x.as_str()),
        Some("stop/scene.json")
    );
    assert_eq!(
        runs[0].get("frames"),
        Some(&involve_scene::json::Json::Int(41))
    );
    let (status, _) = get(&addr, "/api/frames?run=0%2Fstop.isim&start=0&count=2");
    assert!(status.contains("200"), "{status}");
    let (status, _) = get(&addr, "/api/mesh?run=0%2Fstop.isim&body=A");
    assert!(status.contains("200"), "{status}");
    // nothing beside the file is served
    let (status, _) = get(&addr, "/api/run?run=0%2Fstop.iscene");
    assert!(status.contains("404"), "{status}");
    drop(v);
    // serve: files and folders as roots, port 0
    let s = serve(&[&"serve", &"--port", &"0", &"--root", &isim, &"--root", &d]);
    assert!(s.1.starts_with("Involve UI: http://127.0.0.1:"), "{}", s.1);
    let (_, body) = get(&addr_of(&s.1), "/api/runs");
    for want in [
        "\"id\":\"0/stop.isim\"",
        "\"id\":\"1/stop.isim\"",
        "\"id\":\"1/stop.iscene\"",
    ] {
        assert!(body.contains(want), "{want}: {body}");
    }
    drop(s);
    // a file that is not there, or not a container
    let o = run(&[&"view", &d.join("none.isim")]);
    assert_eq!(o.status.code(), Some(74), "{}", text(&o));
    std::fs::write(d.join("bad.isim"), b"no").unwrap();
    let o = run(&[&"view", &d.join("bad.isim")]);
    assert_eq!(o.status.code(), Some(65), "{}", text(&o));
    assert!(
        text(&o).contains("not an Involve container"),
        "{}",
        text(&o)
    );
    let _ = std::fs::remove_dir_all(&d);
}

/// `involve view` asks the desktop's opener to open the address and does not wait for it (rung
/// M.6, walk 4's finding 2: in a container `xdg-open` hung, and the command waited five seconds
/// and then said "opened in the browser (xdg-open)").  A stand-in `xdg-open` first on the PATH:
/// one that hangs is not waited for and the line says what was asked; one that fails says so on
/// stderr with the address.
#[cfg(target_os = "linux")]
#[test]
fn view_asks_the_opener_and_does_not_wait_for_it() {
    use std::os::unix::fs::PermissionsExt;
    use std::sync::mpsc;
    use std::time::{Duration, Instant};
    let d = tmp("view_opener");
    let iscene = d.join("stop.iscene");
    assert!(run(&[&"pack", &stop(), &"-o", &iscene]).status.success());
    let lines = |r: Box<dyn Read + Send>| {
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            for l in std::io::BufReader::new(r).lines().map_while(Result::ok) {
                if tx.send((Instant::now(), l)).is_err() {
                    break;
                }
            }
        });
        rx
    };
    for (case, body) in [("hangs", "sleep 30"), ("fails", "exit 3")] {
        let bin_dir = d.join(case);
        std::fs::create_dir_all(&bin_dir).unwrap();
        let asked = d.join(format!("{case}.asked"));
        let opener = bin_dir.join("xdg-open");
        std::fs::write(
            &opener,
            format!("#!/bin/sh\necho \"$1\" > '{}'\n{body}\n", asked.display()),
        )
        .unwrap();
        std::fs::set_permissions(&opener, std::fs::Permissions::from_mode(0o755)).unwrap();
        let path = format!(
            "{}:{}",
            bin_dir.display(),
            std::env::var("PATH").unwrap_or_default()
        );
        let mut c = Command::new(env!("CARGO_BIN_EXE_involve"));
        c.env_remove("INVOLVE_NO_BROWSER")
            .env("PATH", path)
            .args([&"view" as &dyn AsRef<std::ffi::OsStr>, &iscene].map(AsRef::as_ref))
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = Served(c.spawn().expect("the binary starts"), String::new());
        let out = lines(Box::new(child.0.stdout.take().unwrap()));
        let err = lines(Box::new(child.0.stderr.take().unwrap()));
        let wait = Duration::from_secs(60);
        let (t0, first) = out.recv_timeout(wait).expect("the address line");
        let url = first
            .strip_prefix("Involve UI: ")
            .and_then(|r| r.split_whitespace().next())
            .unwrap_or_else(|| panic!("{first:?}"))
            .to_string();
        let (t1, second) = out.recv_timeout(wait).expect("the opener's line");
        assert_eq!(second, format!("asked xdg-open to open {url}"), "{case}");
        // not waited for: the hanging opener used to hold the line five seconds
        assert!(
            t1 - t0 < Duration::from_secs(3),
            "{case}: the line came {:?} after the address",
            t1 - t0
        );
        if case == "fails" {
            let (_, e) = err.recv_timeout(wait).expect("the failure's line");
            assert_eq!(
                e,
                format!("involve view: xdg-open ended with exit status: 3; open {url}")
            );
        }
        // the opener was given the address
        let t = Instant::now();
        while !asked.exists() && t.elapsed() < wait {
            std::thread::sleep(Duration::from_millis(20));
        }
        std::thread::sleep(Duration::from_millis(50));
        let got = std::fs::read_to_string(&asked).unwrap_or_default();
        assert_eq!(got.trim(), url, "{case}");
        // the server still answers while the opener hangs
        let (status, _) = get(&addr_of(&first), "/api/runs");
        assert!(status.contains("200"), "{case}: {status}");
        drop(child);
    }
    let _ = std::fs::remove_dir_all(&d);
}

// ---------------------------------------------------------------------------
// Rung E.4 (1.6.0, item 5; the owner, 2026-11-18): every scene in
// `examples/` has its run beside it, `<name>.isim` as `involve run
// <name>.iscene` writes it by default, so a reader opens a run in the viewer
// without running anything.  The runs are Involve's output and follow the
// goldens' rules: one writer (`tools/run_examples.sh`), and this test fails
// when a committed run is not what the current binary writes from its
// scene, so a run moves only in a named change by that command.

/// `examples/`.
fn examples_dir() -> PathBuf {
    involve_testkit::repo_root().join("examples")
}

/// The names of `examples/*.iscene`, sorted.
fn example_names() -> Vec<String> {
    scene_names(&examples_dir())
}

/// The names of a folder's `*.iscene`, sorted.
fn scene_names(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = listing(dir)
        .into_iter()
        .filter_map(|f| f.strip_suffix(".iscene").map(str::to_string))
        .collect();
    v.sort();
    v
}

// Rung F.1 (1.7.0, items 6 to 9; the owner, 2026-11-19): the ladder cases
// as examples.  Each case under `tests/cases/<case>/` (its `scene.json`
// the one copy anyone edits, its `flags` the `involve run` flags the
// harness gives it) ships as `examples/ladders/<case>.iscene`, packed from
// the case by `involve pack` (the name pack's default, the folder's), and
// its run beside it, `<case>.isim` as `involve run <case>.iscene <flags>`
// writes it from inside `examples/ladders/`.  One writer,
// `tools/run_examples.sh`, as for the five above; the lists come from the
// folders, never typed.

/// `examples/ladders/`.
fn ladder_examples_dir() -> PathBuf {
    examples_dir().join("ladders")
}

/// `tests/cases/`, the ladder's cases: the one place this file names the
/// folder (AN.1's verifier's minor note, fixed at rung AN.2).
fn cases_dir() -> PathBuf {
    involve_testkit::repo_root().join("tests/cases")
}

/// `tests/cases/<case>/`.
fn ladder_case_dir(case: &str) -> PathBuf {
    cases_dir().join(case)
}

/// The ladder cases that ship: the folders under `tests/cases/`, sorted
/// (the harness, `ladders.rs`'s `every_ladder_case_holds`, holds each
/// folder to its case), but the cases committed red ([`red_ladder_cases`]):
/// a red case's run stops (rung J.2's four, refused by the model until
/// rung J.3), so it has no run to ship, and it ships, with its README row,
/// in the change that takes it off `RED`.
fn ladder_cases() -> Vec<String> {
    let red = red_ladder_cases();
    let mut v: Vec<String> = std::fs::read_dir(cases_dir())
        .unwrap()
        .map(|e| e.unwrap())
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| !red.contains(n))
        .collect();
    v.sort();
    v
}

/// The cases `ladders.rs` commits red, read from its `RED` list (one place:
/// the harness holds each refused by name, and the change that turns one
/// green takes it off), each a folder under `tests/cases/` (rung J.2).
/// From rung Q.2 a row has three columns, (the case, the capability it
/// waits for, the field the refusal names), one row a line: each is parsed
/// as three string literals and held to be three, non-empty, so a row
/// written another way fails here rather than being skipped.
fn red_ladder_cases() -> Vec<String> {
    let harness = std::fs::read_to_string(
        involve_testkit::repo_root().join("crates/involve/tests/ladders.rs"),
    )
    .unwrap();
    let at = harness
        .find("const RED: &[(&str, &str, &str)] = &[")
        .expect("ladders.rs's RED, of three columns");
    let list = &harness[at..at + harness[at..].find("\n];").unwrap()];
    let mut names = Vec::new();
    for line in list.lines().skip(1) {
        let line = line.trim();
        if line.is_empty() || line.starts_with("//") {
            continue;
        }
        let cols = string_literals(line);
        assert!(
            line.starts_with("(\"") && cols.len() == 3 && cols.iter().all(|c| !c.is_empty()),
            "ladders.rs's RED: a row of three non-empty strings, one a line: {line}"
        );
        names.push(cols[0].clone());
    }
    for n in &names {
        assert!(
            ladder_case_dir(n).join("scene.json").is_file(),
            "ladders.rs's RED names {n}, which is no folder under tests/cases/"
        );
    }
    names
}

/// The string literals of a line of Rust, in order, their escapes (`\"`,
/// `\\`) undone.
fn string_literals(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        if c != '"' {
            continue;
        }
        let mut s = String::new();
        while let Some(c) = chars.next() {
            match c {
                '\\' => s.extend(chars.next()),
                '"' => break,
                c => s.push(c),
            }
        }
        out.push(s);
    }
    out
}

/// A case's `involve run` flags: its `flags` file's one line, split as the
/// shell splits it (`tools/run_examples.sh` reads it with `read -ra`).
fn ladder_flags(case: &str) -> Vec<String> {
    std::fs::read_to_string(ladder_case_dir(case).join("flags"))
        .unwrap()
        .split_whitespace()
        .map(str::to_string)
        .collect()
}

/// One shipped scene with its run: the folder it is in, the path the docs
/// and the failures name it by (`examples/` or `examples/ladders/`), its
/// name, and the flags its run is written with (`-q` for the five, as
/// `tools/run_examples.sh` runs them; a ladder case's own `flags`).
struct Shipped {
    dir: PathBuf,
    rel: &'static str,
    name: String,
    flags: Vec<String>,
}

/// Every shipped scene with its run: the top folder's (the five smoke
/// scenes, and since rung J.8 the two docs examples), then the ladder examples
/// (from the folder: a case without its example is the next test's
/// failure, not a silent skip here).
fn shipped() -> Vec<Shipped> {
    let top = example_names().into_iter().map(|name| Shipped {
        dir: examples_dir(),
        rel: "examples/",
        name,
        flags: vec!["-q".to_string()],
    });
    let ladders = scene_names(&ladder_examples_dir())
        .into_iter()
        .map(|name| Shipped {
            dir: ladder_examples_dir(),
            rel: "examples/ladders/",
            flags: ladder_flags(&name),
            name,
        });
    top.chain(ladders).collect()
}

/// The container manifest's text with `"involve"` (the writing binary's
/// version) masked: the golden digests' mask (`involve_golden::masked_meta`,
/// the trajectory meta's), applied to the one other field that names the
/// program.
fn masked_manifest(bytes: &[u8]) -> String {
    involve_golden::masked_meta(&String::from_utf8_lossy(bytes)).unwrap()
}

/// What of an `.isim` member the comparison holds: the bytes, except for
/// the three fields a run cannot repeat or that name the writing binary,
/// masked as the golden digests mask them (`crates/golden/src/lib.rs`):
/// `involve.json`'s `"involve"`, summary.md's wall time and route-check
/// CPU (`masked_summary`), trajectory.npz's meta `"involve"`
/// (`trajectory_digest`, over the members' bytes).  `scratch` holds the
/// npz while it is read.
fn held(member: &str, bytes: &[u8], scratch: &Path) -> Vec<u8> {
    match member {
        "involve.json" => masked_manifest(bytes).into_bytes(),
        "summary.md" => {
            involve_golden::masked_summary(&String::from_utf8_lossy(bytes)).into_bytes()
        }
        "trajectory.npz" => {
            let p = scratch.join("held-trajectory.npz");
            std::fs::write(&p, bytes).unwrap();
            let d = involve_golden::trajectory_digest(&p).unwrap();
            std::fs::remove_file(&p).unwrap();
            d.into_bytes()
        }
        _ => bytes.to_vec(),
    }
}

/// The fields [`held`] ignores, named: the failure message and
/// `examples/README.md` say the same.
const IGNORED: &str = "involve.json's \"involve\", summary.md's wall time and route-check CPU, \
                       trajectory.npz's meta \"involve\"";

/// Rung E.4: `examples/` holds `README.md`, the scenes and one run beside
/// each scene, nothing else; each committed `<name>.isim` is what this
/// binary writes running `involve run <name>.iscene` in the scene's folder
/// (the path a run records is the one given, so the test runs it as the
/// writer does, from the folder), member for member and byte for byte but
/// for [`IGNORED`].  Rung F.1: and the folder `ladders/`, holding each
/// ladder example and its run, nothing else, each run what this binary
/// writes with the case's own flags, ignoring the same fields.  (Until
/// rung AN.2 the runs were also held under two size caps here, each run's
/// and the runs' together; the caps moved to `tools/pack_examples.sh`, which
/// bounds the release's examples asset, now built from the sources, and
/// `examples/` is 1.27.0's committed folder, kept until its last readers
/// build their own.)
#[test]
fn every_example_has_its_run_beside_it_as_this_binary_writes_it() {
    let names = example_names();
    assert!(!names.is_empty(), "examples/ holds scenes");
    let beside = |names: &[String]| -> Vec<String> {
        let mut v: Vec<String> = names
            .iter()
            .flat_map(|n| [format!("{n}.iscene"), format!("{n}.isim")])
            .collect();
        v.sort();
        v
    };
    let mut want = beside(&names);
    want.extend(["README.md".to_string(), "ladders".to_string()]);
    want.sort();
    assert_eq!(
        listing(&examples_dir()),
        want,
        "examples/ holds README.md, ladders/ and, for each scene, its run beside it \
         (tools/run_examples.sh writes them)"
    );
    assert_eq!(
        listing(&ladder_examples_dir()),
        beside(&scene_names(&ladder_examples_dir())),
        "examples/ladders/ holds, for each scene, its run beside it, nothing else \
         (tools/run_examples.sh writes them)"
    );
    let all = shipped();
    let d = tmp("examples-runs");
    for (ex, n) in all.iter().map(|ex| (ex, &ex.name)) {
        let at = d.join(format!("{}{n}", ex.rel.replace('/', "-")));
        std::fs::create_dir_all(&at).unwrap();
        let scene = format!("{n}.iscene");
        std::fs::copy(ex.dir.join(&scene), at.join(&scene)).unwrap();
        let o = bin()
            .current_dir(&at)
            .arg("run")
            .arg(&scene)
            .args(&ex.flags)
            .output()
            .unwrap();
        assert!(
            o.status.success(),
            "involve run {scene} {}: {}",
            ex.flags.join(" "),
            text(&o)
        );
        let committed = ex.dir.join(format!("{n}.isim"));
        let (mine, theirs) = (
            involve_container::Container::open(&committed).unwrap(),
            involve_container::Container::open(at.join(format!("{n}.isim"))).unwrap(),
        );
        let stale = format!(
            "{rel}{n}.isim is not what this binary writes from {rel}{n}.iscene with `{flags}` \
             (ignoring {IGNORED}): a run moves only in a named change, by tools/run_examples.sh",
            rel = ex.rel,
            flags = ex.flags.join(" ")
        );
        assert_eq!(mine.members(), theirs.members(), "{stale}: its members");
        for m in mine.members() {
            let (a, b) = (mine.read(m).unwrap(), theirs.read(m).unwrap());
            assert!(held(m, &a, &d) == held(m, &b, &d), "{stale}: {m} differs");
        }
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// Rung F.1 (items 6 and 7): every ladder case has its example and every
/// example its case, the two lists read from the folders; each
/// `examples/ladders/<case>.iscene` is what `involve pack
/// tests/cases/<case>/scene.json` of this binary writes, member for
/// member and byte for byte, the manifest's `"involve"` stamp masked
/// (question 1's ruling: `every_shipped_example_names_this_release` holds
/// the stamp), and the whole file byte for byte while the stamp is this
/// release's; the manifest names the case (pack's default name, the
/// folder's).  pack writes the scene in its own layout (measured at F.1:
/// all 14 cases' unpacked `scene.json` differ from the case's bytes, the
/// cases being laid out by hand), so the scene it ships is held to the
/// case's as a JSON value: the same fields, the same numbers.
#[test]
fn every_ladder_case_is_an_example_packed_from_its_scene() {
    let cases = ladder_cases();
    assert!(!cases.is_empty(), "tests/cases/ holds cases");
    // rung U.1: the red cases the parity leaves out, named, so the record shows which wait (the
    // coupling's seven among them) rather than a silent skip
    for red in red_ladder_cases() {
        println!("not packed, on RED: {red}");
    }
    assert_eq!(
        scene_names(&ladder_examples_dir()),
        cases,
        "examples/ladders/'s scenes and tests/cases/'s cases: one example per case \
         (tools/run_examples.sh packs them)"
    );
    let d = tmp("ladder-examples-packed");
    for case in &cases {
        let source = ladder_case_dir(case).join("scene.json");
        let packed = d.join(format!("{case}.iscene"));
        // rung AG.3: a case run with --no-check (its start checks refuse
        // it) is packed with it, as tools/run_examples.sh packs it
        let mut args: Vec<&dyn AsRef<std::ffi::OsStr>> = vec![&"pack", &source, &"-o", &packed];
        if ladder_flags(case).iter().any(|f| f == "--no-check") {
            args.push(&"--no-check");
        }
        let o = run(&args);
        assert!(o.status.success(), "involve pack {case}: {}", text(&o));
        let shipped_file = ladder_examples_dir().join(format!("{case}.iscene"));
        let (shipped, fresh) = (
            involve_container::Container::open(&shipped_file).unwrap(),
            involve_container::Container::open(&packed).unwrap(),
        );
        let stale = format!(
            "examples/ladders/{case}.iscene is not what `involve pack \
             tests/cases/{case}/scene.json` of this binary writes (its \"involve\" stamp \
             aside): run tools/run_examples.sh"
        );
        assert_eq!(shipped.members(), fresh.members(), "{stale}: its members");
        for m in shipped.members() {
            let (a, b) = (shipped.read(m).unwrap(), fresh.read(m).unwrap());
            if m == "involve.json" {
                assert_eq!(masked_manifest(&a), masked_manifest(&b), "{stale}: {m}");
            } else {
                assert!(a == b, "{stale}: {m} differs");
            }
        }
        let manifest = involve_scene::json::loads(
            &String::from_utf8(shipped.read("involve.json").unwrap()).unwrap(),
        )
        .unwrap();
        assert_eq!(
            manifest
                .get("name")
                .and_then(involve_scene::json::Json::as_str),
            Some(case.as_str()),
            "examples/ladders/{case}.iscene names its case"
        );
        if manifest
            .get("involve")
            .and_then(involve_scene::json::Json::as_str)
            == Some(env!("CARGO_PKG_VERSION"))
        {
            assert!(
                std::fs::read(&shipped_file).unwrap() == std::fs::read(&packed).unwrap(),
                "{stale}: the file, its stamp this release's"
            );
        }
        let value =
            |bytes: &[u8]| involve_scene::json::loads(&String::from_utf8_lossy(bytes)).unwrap();
        assert_eq!(
            value(&shipped.read("scene.json").unwrap()),
            value(&std::fs::read(&source).unwrap()),
            "examples/ladders/{case}.iscene's scene is not tests/cases/{case}/scene.json's"
        );
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// A size as `examples/README.md` gives it: kilobytes of 1000 bytes to a
/// tenth, rounded half up (`1156` is `1.2 KB`).
fn kb(bytes: u64) -> String {
    let tenths = (bytes + 50) / 100;
    format!("{}.{} KB", tenths / 10, tenths % 10)
}

/// A run's frames and events as `examples/README.md`'s ladder rows give
/// them: summary.md's frame count, and events.csv's rows under its header.
fn frames_and_events(isim: &Path) -> String {
    let c = involve_container::Container::open(isim).unwrap();
    let summary = String::from_utf8(c.read("summary.md").unwrap()).unwrap();
    let frames = involve_golden::Counts::of_summary(&summary)
        .unwrap_or_else(|| panic!("{}: no counts in its summary.md", isim.display()))
        .frames;
    let events = String::from_utf8(c.read("events.csv").unwrap())
        .unwrap()
        .lines()
        .count()
        .saturating_sub(1);
    let events = match events {
        0 => "no events".to_string(),
        1 => "1 event".to_string(),
        n => format!("{n} events"),
    };
    format!("{frames} frames, {events}")
}

/// Rung J.8 (1.9.0): `examples/README.md`'s first table, the scenes of
/// `examples/` itself, has one row per `examples/*.iscene` (the five smoke
/// scenes and the twisted segment's two docs examples), each giving the
/// scene's size ([`kb`]) and its run's frames and events
/// ([`frames_and_events`]) as the files are, so an example added or rerun
/// fails here until its row says so, as a ladder case's does below.
#[test]
fn the_examples_readme_has_a_row_per_example_held_to_its_files() {
    let readme =
        std::fs::read_to_string(involve_testkit::repo_root().join("examples/README.md")).unwrap();
    let top = &readme[..readme
        .find("\n## The ladder cases\n")
        .expect("examples/README.md has \"## The ladder cases\"")];
    let rows: Vec<Vec<String>> = top
        .lines()
        .filter(|l| l.starts_with("| `"))
        .map(|l| {
            l.trim()
                .trim_matches('|')
                .split(" | ")
                .map(|c| c.trim().to_string())
                .collect()
        })
        .collect();
    let mut in_rows: Vec<String> = rows
        .iter()
        .map(|r| {
            r[0].trim_matches('`')
                .strip_suffix(".iscene")
                .unwrap_or_else(|| panic!("a row names a .iscene: {r:?}"))
                .to_string()
        })
        .collect();
    in_rows.sort();
    let names = example_names();
    assert_eq!(
        in_rows, names,
        "examples/README.md's first table: one row per examples/*.iscene"
    );
    for row in &rows {
        assert_eq!(row.len(), 4, "a row has four cells: {row:?}");
        let n = row[0].trim_matches('`').strip_suffix(".iscene").unwrap();
        let scene = examples_dir().join(format!("{n}.iscene"));
        assert_eq!(
            row[1],
            kb(std::fs::metadata(&scene).unwrap().len()),
            "examples/README.md: {n}.iscene's size"
        );
        let counts = frames_and_events(&examples_dir().join(format!("{n}.isim")));
        assert!(
            row[3].contains(&counts),
            "examples/README.md: {n}'s run is {counts:?}, which its row does not say: {:?}",
            row[3]
        );
    }
    println!(
        "examples/README.md: {} scenes, each row its files'",
        rows.len()
    );
}

/// Rung F.1 (item 8; question 1 ruled (a)): `examples/README.md`'s section
/// "The ladder cases" has one row per case, in the folder's order, each
/// saying in words what the mechanism is and pointing at where the harness
/// derives its answer: `Type::derive` for a case with a closed form, the
/// type whose `impl Case` has `fn derive`; or, for a case held another way
/// (the invariance tier's `Rigid`, the energy tier's `Books`), its entry in
/// `CASES` as written, whose impl has none.  No row quotes an expected
/// value (the ruling: a number there would be a copy of the derivation's).
/// The sizes (the scene's and the run's, [`kb`]) and the run's frames and
/// events ([`frames_and_events`]) are the files', so a rerun that moves
/// them fails here until the row says so (1.6.0's E.5 failed twice on a
/// stale count).
#[test]
fn the_examples_readme_has_a_row_per_ladder_case_held_to_its_files() {
    let readme =
        std::fs::read_to_string(involve_testkit::repo_root().join("examples/README.md")).unwrap();
    let head = "\n## The ladder cases\n";
    let start = readme
        .find(head)
        .expect("examples/README.md has \"## The ladder cases\"");
    let section = &readme[start + head.len()..];
    let section = &section[..section.find("\n## ").unwrap_or(section.len())];
    let rows: Vec<Vec<String>> = section
        .lines()
        .filter(|l| l.starts_with("| `"))
        .map(|l| {
            l.trim()
                .trim_matches('|')
                .split(" | ")
                .map(|c| c.trim().to_string())
                .collect()
        })
        .collect();
    let code = |cell: &str| -> String {
        cell.split('`')
            .nth(1)
            .unwrap_or_else(|| panic!("no `code` in the cell {cell:?}"))
            .to_string()
    };
    let cases = ladder_cases();
    assert_eq!(
        rows.iter().map(|r| code(&r[0])).collect::<Vec<_>>(),
        cases,
        "examples/README.md's ladder rows: one per case under tests/cases/, in its order"
    );
    let harness = std::fs::read_to_string(
        involve_testkit::repo_root().join("crates/involve/tests/ladders.rs"),
    )
    .unwrap();
    let list_at = harness
        .find("const CASES: &[&dyn Case] = &[")
        .expect("ladders.rs's CASES");
    let list = &harness[list_at..list_at + harness[list_at..].find("];").unwrap()];
    for (row, case) in rows.iter().zip(&cases) {
        assert_eq!(row.len(), 6, "{case}'s row has six cells: {row:?}");
        let what = &row[1];
        assert!(
            what.len() > 40,
            "{case}'s row says in words what the mechanism is: {what:?}"
        );
        let pointer = code(&row[2]);
        let (entry, derives) = pointer
            .strip_suffix("::derive")
            .map_or((pointer.as_str(), false), |t| (t, true));
        assert!(
            list.contains(&format!("&{entry},")),
            "{case}'s row points at `{pointer}`, not an entry of ladders.rs's CASES"
        );
        let ty = entry.split('(').next().unwrap();
        let imp_at = harness
            .find(&format!("impl Case for {ty} {{"))
            .unwrap_or_else(|| panic!("ladders.rs has no `impl Case for {ty}`"));
        let imp = &harness[imp_at..imp_at + harness[imp_at..].find("\n}\n").unwrap()];
        if entry.contains('(') {
            assert_eq!(entry, format!("{ty}(\"{case}\")"), "{case}'s row's entry");
        } else {
            assert!(
                imp.contains(&format!("\"{case}\"")),
                "{case}'s row points at `{ty}`, whose name is not {case:?}"
            );
        }
        assert_eq!(
            imp.contains("fn derive("),
            derives,
            "{case}'s row: `Type::derive` for a case whose impl derives its answer, the CASES \
             entry for one that does not"
        );
        let file = |ext: &str| ladder_examples_dir().join(format!("{case}.{ext}"));
        let size = |ext: &str| kb(std::fs::metadata(file(ext)).unwrap().len());
        assert_eq!(
            row[3..],
            [
                size("iscene"),
                size("isim"),
                frames_and_events(&file("isim"))
            ],
            "{case}'s row's sizes and counts are not its files' (the scene, the run, its frames \
             and events)"
        );
    }
}

/// Rung AN.2: `docs/examples.md`, the page the examples asset ships as its
/// README (2.0.0's item 1 folds `examples/README.md` into `docs/`), has the
/// section "The ladder cases" as `examples/README.md` has (rung F.1, item 8;
/// question 1 ruled (a)): one row per case, in the folder's order, each
/// saying in words what the mechanism is and pointing at where the harness
/// derives its answer: `Type::derive` for a case with a closed form, the
/// type whose `impl Case` has `fn derive`; or, for a case held another way
/// (the invariance tier's `Rigid`, the energy tier's `Books`), its entry in
/// `CASES` as written, whose impl has none.  No row quotes an expected
/// value (the ruling: a number there would be a copy of the derivation's).
/// Until AN.2 a row also gave the committed scene's and run's sizes and the
/// run's frames and events; nothing packed is committed now, so a row gives
/// what the case's folder says instead: the flags it runs with, its `flags`
/// file's but `--quiet` (rung AN.2), "no flags" for none.
#[test]
fn the_examples_page_has_a_row_per_ladder_case_held_to_its_folder() {
    let readme =
        std::fs::read_to_string(involve_testkit::repo_root().join("docs/examples.md")).unwrap();
    let head = "\n## The ladder cases\n";
    let start = readme
        .find(head)
        .expect("docs/examples.md has \"## The ladder cases\"");
    let section = &readme[start + head.len()..];
    let section = &section[..section.find("\n## ").unwrap_or(section.len())];
    let rows: Vec<Vec<String>> = section
        .lines()
        .filter(|l| l.starts_with("| `"))
        .map(|l| {
            l.trim()
                .trim_matches('|')
                .split(" | ")
                .map(|c| c.trim().to_string())
                .collect()
        })
        .collect();
    let code = |cell: &str| -> String {
        cell.split('`')
            .nth(1)
            .unwrap_or_else(|| panic!("no `code` in the cell {cell:?}"))
            .to_string()
    };
    let cases = ladder_cases();
    assert_eq!(
        rows.iter().map(|r| code(&r[0])).collect::<Vec<_>>(),
        cases,
        "docs/examples.md's ladder rows: one per case under tests/cases/, in its order"
    );
    let harness = std::fs::read_to_string(
        involve_testkit::repo_root().join("crates/involve/tests/ladders.rs"),
    )
    .unwrap();
    let list_at = harness
        .find("const CASES: &[&dyn Case] = &[")
        .expect("ladders.rs's CASES");
    let list = &harness[list_at..list_at + harness[list_at..].find("];").unwrap()];
    for (row, case) in rows.iter().zip(&cases) {
        assert_eq!(row.len(), 4, "{case}'s row has four cells: {row:?}");
        let what = &row[1];
        assert!(
            what.len() > 40,
            "{case}'s row says in words what the mechanism is: {what:?}"
        );
        let pointer = code(&row[2]);
        let (entry, derives) = pointer
            .strip_suffix("::derive")
            .map_or((pointer.as_str(), false), |t| (t, true));
        assert!(
            list.contains(&format!("&{entry},")),
            "{case}'s row points at `{pointer}`, not an entry of ladders.rs's CASES"
        );
        let ty = entry.split('(').next().unwrap();
        let imp_at = harness
            .find(&format!("impl Case for {ty} {{"))
            .unwrap_or_else(|| panic!("ladders.rs has no `impl Case for {ty}`"));
        let imp = &harness[imp_at..imp_at + harness[imp_at..].find("\n}\n").unwrap()];
        if entry.contains('(') {
            assert_eq!(entry, format!("{ty}(\"{case}\")"), "{case}'s row's entry");
        } else {
            assert!(
                imp.contains(&format!("\"{case}\"")),
                "{case}'s row points at `{ty}`, whose name is not {case:?}"
            );
        }
        assert_eq!(
            imp.contains("fn derive("),
            derives,
            "{case}'s row: `Type::derive` for a case whose impl derives its answer, the CASES \
             entry for one that does not"
        );
        let flags: Vec<String> = ladder_flags(case)
            .into_iter()
            .filter(|f| f != "--quiet")
            .map(|f| format!("`{f}`"))
            .collect();
        let want = if flags.is_empty() {
            "no flags".to_string()
        } else {
            flags.join(" ")
        };
        assert_eq!(
            row[3], want,
            "{case}'s row's flags are not its folder's `flags` (but --quiet)"
        );
    }
}

/// `tools/pack_examples.sh VERSION OUT` with this binary (`INVOLVE_BIN`)
/// and the cap `cap` (`INVOLVE_EXAMPLES_MAX_BYTES`, the script's own when
/// `None`): its output, and the tarball's path.
fn pack_examples(out: &Path, cap: Option<u64>) -> (Output, PathBuf) {
    let mut c = Command::new("bash");
    c.arg(involve_testkit::repo_root().join("tools/pack_examples.sh"))
        .arg("0.0.0-test")
        .arg(out)
        .env("INVOLVE_BIN", env!("CARGO_BIN_EXE_involve"))
        .env_remove("INVOLVE_EXAMPLES_MAX_BYTES");
    if let Some(cap) = cap {
        c.env("INVOLVE_EXAMPLES_MAX_BYTES", cap.to_string());
    }
    let o = c.output().unwrap();
    (o, out.join("involve-0.0.0-test-examples.tar.gz"))
}

/// Rung AN.2 (2.0.0's item 1): the release's examples asset is built from
/// the sources, nothing packed committed.  `tools/pack_examples.sh` packs
/// each step of `docs/examples/` and each case of `tests/cases/` (but the
/// RED ones) with this binary into `involve-<v>-examples.tar.gz`, which
/// holds `examples/README.md` (`docs/examples.md`, byte for byte), one
/// `examples/<step>.iscene` per docs example and one
/// `examples/cases/<case>.iscene` per case, nothing else; each case's scene
/// is its folder's as a JSON value and its manifest names it.  Two builds
/// are the same bytes, and the script prints the size and the SHA-256 the
/// record compares.  The size cap is the script's: a cap one byte under the
/// tarball's size fails the build (65) and leaves no tarball, and a cap at
/// its size passes.  The page says how to run and view a scene of it, in
/// the words checked here.
#[test]
fn the_examples_asset_is_built_from_its_sources() {
    let d = tmp("examples-asset");
    let (first, file_a) = pack_examples(&d.join("a"), None);
    assert!(first.status.success(), "{}", text(&first));
    let (second, file_b) = pack_examples(&d.join("b"), None);
    assert!(second.status.success(), "{}", text(&second));
    let bytes = std::fs::read(&file_a).unwrap();
    assert!(
        bytes == std::fs::read(&file_b).unwrap(),
        "two builds of the examples asset differ: it is not reproducible"
    );
    let size = u64::try_from(bytes.len()).unwrap();
    let line = String::from_utf8_lossy(&first.stdout).trim().to_string();
    assert!(
        line.starts_with(&format!("{} {size} bytes (cap ", file_a.display())),
        "the script prints the tarball's path and size: {line}"
    );
    println!("{line}");
    // the listing
    let o = Command::new("tar")
        .arg("-tzf")
        .arg(&file_a)
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", text(&o));
    let listing: Vec<String> = String::from_utf8(o.stdout)
        .unwrap()
        .lines()
        .filter(|l| !l.ends_with('/'))
        .map(str::to_string)
        .collect();
    let docs = involve_testkit::repo_root().join("docs/examples");
    let mut want = vec!["examples/README.md".to_string()];
    want.extend(
        listing_dirs(&docs)
            .into_iter()
            .map(|n| format!("examples/{n}.iscene")),
    );
    want.extend(
        ladder_cases()
            .into_iter()
            .map(|c| format!("examples/cases/{c}.iscene")),
    );
    want.sort();
    let mut sorted = listing.clone();
    sorted.sort();
    assert_eq!(
        listing, sorted,
        "the tarball's members are not in name order"
    );
    assert_eq!(
        listing, want,
        "the asset holds the page, each docs example and each case packed, nothing else"
    );
    // its contents: the page, and each case's scene its folder's
    let un = d.join("unpacked");
    std::fs::create_dir_all(&un).unwrap();
    let o = Command::new("tar")
        .arg("-xzf")
        .arg(&file_a)
        .arg("-C")
        .arg(&un)
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", text(&o));
    assert!(
        std::fs::read(un.join("examples/README.md")).unwrap()
            == std::fs::read(involve_testkit::repo_root().join("docs/examples.md")).unwrap(),
        "the asset's README.md is not docs/examples.md"
    );
    let value = |bytes: &[u8]| involve_scene::json::loads(&String::from_utf8_lossy(bytes)).unwrap();
    for case in ladder_cases() {
        let c =
            involve_container::Container::open(un.join(format!("examples/cases/{case}.iscene")))
                .unwrap();
        assert_eq!(c.manifest().name, case, "{case}.iscene names its case");
        assert_eq!(
            value(&c.read("scene.json").unwrap()),
            value(&std::fs::read(ladder_case_dir(&case).join("scene.json")).unwrap()),
            "examples/cases/{case}.iscene's scene is not tests/cases/{case}/scene.json's"
        );
    }
    // the cap: one byte under the size fails and writes nothing, at it passes
    let under = d.join("under");
    let (o, file) = pack_examples(&under, Some(size - 1));
    assert_eq!(o.status.code(), Some(65), "{}", text(&o));
    assert!(
        text(&o).contains(&format!("is {size} bytes, over its cap of {}", size - 1)),
        "{}",
        text(&o)
    );
    assert!(!file.exists(), "a build over its cap leaves no tarball");
    let (o, file) = pack_examples(&d.join("at"), Some(size));
    assert!(o.status.success(), "{}", text(&o));
    assert!(std::fs::read(&file).unwrap() == bytes);
    let _ = std::fs::remove_dir_all(&d);
}

/// Rung AN.2: `docs/examples.md`, the examples asset's README, says how to
/// run and view a scene of the asset, in these words, and its two commands
/// name a scene the asset holds (a docs example's, and a case's run with its
/// folder's `--no-check`).
#[test]
fn the_examples_page_says_how_to_run_a_scene_of_the_asset() {
    let flat = |t: &str| t.split_whitespace().collect::<Vec<_>>().join(" ");
    let page = flat(
        &std::fs::read_to_string(involve_testkit::repo_root().join("docs/examples.md")).unwrap(),
    );
    for w in [
        "involve-<version>-examples.tar.gz",
        "cd examples involve run 1-hang.iscene involve view 1-hang.isim",
        "names the scene `examples/NAME.iscene`",
        "cd examples/cases involve run drawer_slide.iscene --no-check",
        "involve unpack examples/NAME.iscene -o DIR",
    ] {
        assert!(
            page.contains(&flat(w)),
            "docs/examples.md does not say: {w}"
        );
    }
    assert!(
        involve_testkit::repo_root()
            .join("docs/examples/1-hang/scene.json")
            .is_file()
            && ladder_cases().contains(&"drawer_slide".to_string())
            && ladder_flags("drawer_slide")
                .iter()
                .any(|f| f == "--no-check"),
        "the page's two commands name a scene the asset holds, with its case's flags"
    );
}

/// The folders directly under `d`, sorted.
fn listing_dirs(d: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(d)
        .unwrap_or_else(|e| panic!("{}: {e}", d.display()))
        .map(|e| e.unwrap())
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    v.sort();
    v
}

/// Rung E.5 (1.6.0, the owner's ruling): the staleness test above masks
/// the writer's version, so a version bump leaves the committed runs
/// saying the last release's.  Every shipped scene and run names this
/// release, the workspace's version: each `.iscene`'s and `.isim`'s
/// manifest `"involve"` and each run's trajectory meta `"involve"`.  The
/// close reruns `tools/run_examples.sh` (and packs the scenes again, as
/// CONTRIBUTING's "The shipped examples" says) after the bump, and this
/// fails until it has.  Rung F.1: the ladder examples too, which the
/// script packs as well as runs.
#[test]
fn every_shipped_example_names_this_release() {
    let version = env!("CARGO_PKG_VERSION");
    let scratch = tmp("examples-version");
    let stamp = |what: &str, bytes: &[u8]| -> String {
        let doc = involve_scene::json::loads(&String::from_utf8_lossy(bytes))
            .unwrap_or_else(|e| panic!("{what}: not JSON: {e}"));
        doc.get("involve")
            .and_then(involve_scene::json::Json::as_str)
            .unwrap_or_else(|| panic!("{what}: no \"involve\""))
            .to_string()
    };
    let all = shipped();
    assert!(!all.is_empty(), "examples/ holds scenes");
    for ex in &all {
        let name = &ex.name;
        for kind in ["iscene", "isim"] {
            let file = format!("{}{name}.{kind}", ex.rel);
            let container =
                involve_container::Container::open(ex.dir.join(format!("{name}.{kind}"))).unwrap();
            assert_eq!(
                stamp(&file, &container.read("involve.json").unwrap()),
                version,
                "{file}'s manifest names another release: run tools/run_examples.sh (and pack the \
                 scenes, CONTRIBUTING's \"The shipped examples\") with this version's binary"
            );
            if kind == "isim" {
                let npz_path =
                    scratch.join(format!("{}{name}-trajectory.npz", ex.rel.replace('/', "-")));
                std::fs::write(&npz_path, container.read("trajectory.npz").unwrap()).unwrap();
                let mut npz = involve_viewer::npz::Npz::open(&npz_path).unwrap();
                let meta = npz.array("meta").unwrap().to_str().unwrap();
                assert_eq!(
                    stamp(&format!("{file}'s trajectory meta"), meta.as_bytes()),
                    version,
                    "{file}'s trajectory names another release: run tools/run_examples.sh"
                );
            }
        }
    }
    let _ = std::fs::remove_dir_all(&scratch);
}

/// Rung E.4 (attempt 2): the rerun the docs give is the shipped run.
/// `examples/README.md` and README's step 3 say to run a scene from inside
/// the unpacked folder, `involve run NAME.iscene --force` over the shipped
/// `.isim`, and that it writes the shipped run but for [`IGNORED`]; run
/// from the folder above, as `involve run examples/NAME.iscene --force`,
/// the scene's path is recorded as given, so they say that form names
/// `examples/NAME.iscene` instead.  Both commands are run here literally,
/// on a copy of the whole folder, so the words cannot drift from what the
/// binary does (a verifier found the earlier words false for the
/// parent-folder form).
#[test]
fn the_documented_rerun_of_an_example_is_its_shipped_run() {
    let names = example_names();
    assert!(!names.is_empty(), "examples/ holds scenes");
    let d = tmp("examples-rerun");
    let copy = d.join("examples");
    std::fs::create_dir_all(&copy).unwrap();
    // the folder's files (ladders/ is the next test's, run with each case's flags)
    for f in listing(&examples_dir()) {
        if examples_dir().join(&f).is_file() {
            std::fs::copy(examples_dir().join(&f), copy.join(&f)).unwrap();
        }
    }
    let scratch = d.join("scratch");
    std::fs::create_dir_all(&scratch).unwrap();
    for n in &names {
        let (scene, isim) = (format!("{n}.iscene"), format!("{n}.isim"));
        // Without --force the shipped run refuses the rerun (74), as both
        // pages say, and leaves it as it was.
        let o = bin()
            .current_dir(&copy)
            .args(["run", &scene])
            .output()
            .unwrap();
        assert_eq!(o.status.code(), Some(74), "{n}: {}", text(&o));
        // The form the docs give: from inside the folder, --force.
        let o = bin()
            .current_dir(&copy)
            .args(["run", &scene, "--force"])
            .output()
            .unwrap();
        assert!(
            o.status.success(),
            "involve run {scene} --force: {}",
            text(&o)
        );
        assert!(
            text(&o).contains(&format!("-> {isim}")),
            "{n}: the line README's step 3 shows: {}",
            text(&o)
        );
        let (shipped, rerun) = (
            involve_container::Container::open(examples_dir().join(&isim)).unwrap(),
            involve_container::Container::open(copy.join(&isim)).unwrap(),
        );
        assert_eq!(shipped.members(), rerun.members(), "{n}");
        for m in shipped.members() {
            let (a, b) = (shipped.read(m).unwrap(), rerun.read(m).unwrap());
            assert!(
                held(m, &a, &scratch) == held(m, &b, &scratch),
                "{n}: `involve run {scene} --force` in examples/ is not the shipped run but for \
                 {IGNORED}, as the docs say: {m} differs"
            );
        }
        // The parent-folder form: the same frames and events, the scene
        // named by the path given.
        let o = bin()
            .current_dir(&d)
            .args(["run", &format!("examples/{scene}"), "--force"])
            .output()
            .unwrap();
        assert!(o.status.success(), "{n}: {}", text(&o));
        let parent = involve_container::Container::open(copy.join(&isim)).unwrap();
        let summary = String::from_utf8(parent.read("summary.md").unwrap()).unwrap();
        assert!(
            summary.contains(&format!("- scene: examples/{scene}\n")),
            "{n}: the parent-folder form names the scene as given: {summary}"
        );
        let shipped_summary = String::from_utf8(shipped.read("summary.md").unwrap()).unwrap();
        assert_eq!(
            involve_golden::masked_summary(&summary.replace(&format!("examples/{scene}"), &scene)),
            involve_golden::masked_summary(&shipped_summary),
            "{n}: the parent-folder form differs from the shipped run's summary.md only in the \
             scene's path"
        );
        assert!(
            parent.read("events.csv").unwrap() == shipped.read("events.csv").unwrap(),
            "{n}: the same events"
        );
        assert!(
            parent.read("trajectory.npz").unwrap() != shipped.read("trajectory.npz").unwrap(),
            "{n}: the trajectory meta names the scene as given"
        );
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// Rung E.4: the masks hold what they say.  A run's manifest differing
/// only in the version is held the same, in anything else it is not;
/// summary.md differing in its wall time is held the same, in a count it
/// is not.  (A mask that swallowed the whole member would pass the test
/// above on any bytes.)
#[test]
fn the_example_runs_ignore_only_the_named_fields() {
    let d = tmp("examples-masks");
    let manifest = |v: &str, name: &str| {
        format!(
            "{{\n \"format\": \"isim\",\n \"version\": 1,\n \"name\": \"{name}\",\n \"involve\": \
             \"{v}\",\n \"refused\": false\n}}\n"
        )
        .into_bytes()
    };
    let m = "involve.json";
    assert_eq!(
        held(m, &manifest("1.5.0", "hang"), &d),
        held(m, &manifest("1.6.0", "hang"), &d)
    );
    assert_ne!(
        held(m, &manifest("1.5.0", "hang"), &d),
        held(m, &manifest("1.5.0", "drum"), &d)
    );
    let summary = |wall: &str, frames: u32| {
        format!(
            "- route checks: 0 (0.0 s CPU)\n- mode tendon: 3000 steps of 0.0001 s (0 halved), 4915 \
             Newton iterations, {frames} frames\n- wall time {wall} s\n"
        )
        .into_bytes()
    };
    let s = "summary.md";
    assert_eq!(
        held(s, &summary("0.0", 61), &d),
        held(s, &summary("0.3", 61), &d)
    );
    assert_ne!(
        held(s, &summary("0.0", 61), &d),
        held(s, &summary("0.0", 62), &d)
    );
    assert_ne!(held("events.csv", b"a", &d), held("events.csv", b"b", &d));
    let _ = std::fs::remove_dir_all(&d);
}

/// Rung E.4: each committed run opens in the viewer without running it, as
/// `examples/README.md` says (the words checked
/// here, with the writer and the fields [`held`] ignores): `involve view
/// examples/<name>.isim` serves it, `/api/runs` lists the one run with the
/// frames its summary.md counts, and its first and last frames are served.
/// Rung F.1: the ladder examples' runs too, `involve view
/// examples/ladders/<case>.isim`, and the ladder section's words.
#[test]
fn every_committed_example_run_opens_in_the_viewer() {
    let names = example_names();
    assert!(!names.is_empty(), "examples/ holds scenes");
    let flat = |t: &str| t.split_whitespace().collect::<Vec<_>>().join(" ");
    let read =
        |f: &str| flat(&std::fs::read_to_string(involve_testkit::repo_root().join(f)).unwrap());
    for (file, want) in [(
        "examples/README.md",
        vec![
            "A run opens in the viewer without running anything",
            "involve view examples/NAME.isim",
            "cd examples involve run NAME.iscene --force",
            "the same bytes but for its timing (summary.md's wall time and route-check CPU)",
            "names the scene `examples/NAME.iscene`",
            "`tools/run_examples.sh`",
            "`involve.json`'s `\"involve\"`, summary.md's wall time and route-check CPU, \
                 trajectory.npz's meta `\"involve\"`",
            "involve view examples/ladders/CASE.isim",
            "cd examples/ladders involve run CASE.iscene --force",
            "ignoring the same fields",
        ],
    )] {
        let text = read(file);
        for w in want {
            assert!(text.contains(&flat(w)), "{file} does not say: {w}");
        }
    }
    for (ex, n) in shipped().iter().map(|ex| (ex, ex.name.clone())) {
        let isim = ex.dir.join(format!("{n}.isim"));
        let c = involve_container::Container::open(&isim).unwrap();
        let summary = String::from_utf8(c.read("summary.md").unwrap()).unwrap();
        let frames = involve_golden::Counts::of_summary(&summary)
            .unwrap_or_else(|| panic!("{}{n}.isim: no counts in its summary.md", ex.rel))
            .frames;
        let v = serve(&[&"view", &isim, &"--no-browser"]);
        let id = format!("0/{n}.isim");
        assert!(
            v.1.starts_with("Involve UI: http://127.0.0.1:"),
            "{n}: {}",
            v.1
        );
        assert!(v.1.contains(&format!("/?run=0%2F{n}.isim")), "{n}: {}", v.1);
        let addr = addr_of(&v.1);
        let (status, body) = get(&addr, "/api/runs");
        assert!(status.contains("200"), "{n}: {status}");
        let j = involve_scene::json::loads(&body).unwrap();
        let Some(involve_scene::json::Json::Array(runs)) = j.get("runs") else {
            panic!("{n}: {body}")
        };
        assert_eq!(runs.len(), 1, "{n}: one file, one run: {body}");
        assert_eq!(
            runs[0].get("id").and_then(|x| x.as_str()),
            Some(id.as_str())
        );
        assert_eq!(
            runs[0].get("name").and_then(|x| x.as_str()),
            Some(n.as_str())
        );
        assert_eq!(
            runs[0].get("frames"),
            Some(&involve_scene::json::Json::Int(
                i64::try_from(frames).unwrap()
            )),
            "{n}: the frames its summary.md counts"
        );
        let q = id.replace('/', "%2F");
        for start in [0, frames - 1] {
            let (status, _) = get(&addr, &format!("/api/frames?run={q}&start={start}&count=1"));
            assert!(status.contains("200"), "{n}: frame {start}: {status}");
        }
        drop(v);
    }
}

/// T1/stop as a loose scene with a top-level field the format does not
/// have (kept and not read; inside `scenario` one is refused), packed as
/// `d/x.iscene`: the scene item 4's tests run, its unknown field one the
/// record must keep.
fn stop_with_unknowns(d: &Path) -> PathBuf {
    let scene = loose_stop(d, "x", "scene.json");
    let written = std::fs::read_to_string(&scene).unwrap();
    let mut doc = involve_scene::json::loads(&written).unwrap();
    doc.set("zz_note", involve_scene::json::Json::Str("kept".into()));
    std::fs::write(
        &scene,
        involve_scene::json::dumps(&doc, &involve_scene::json::DumpOptions::scene()),
    )
    .unwrap();
    let iscene = d.join("x.iscene");
    let o = run(&[&"pack", &scene, &"-o", &iscene]);
    assert!(o.status.success(), "{}", text(&o));
    iscene
}

/// The `scene.json` member of a container.
fn scene_member(file: &Path) -> Vec<u8> {
    involve_container::Container::open(file)
        .unwrap()
        .read(involve_container::SCENE)
        .unwrap()
}

/// A run folder's four files under `involve_golden::content_digest` (the
/// scene's path and the writer's version masked, as regen-golden compares
/// runs made from different places), summary.md's `# ` title line masked
/// too: the title names the scene's file (`a.isim`'s `a`, `x.iscene`'s
/// `x`), which is where the run was read from, not what it computed.
fn reproduced_digests(dir: &Path, scratch: &Path) -> Vec<String> {
    std::fs::create_dir_all(scratch).unwrap();
    for f in involve_container::RUN_FILES {
        let bytes = std::fs::read(dir.join(f)).unwrap();
        let bytes = if f == "summary.md" {
            String::from_utf8(bytes)
                .unwrap()
                .split_inclusive('\n')
                .map(|l| if l.starts_with("# ") { "# *\n" } else { l })
                .collect::<String>()
                .into_bytes()
        } else {
            bytes
        };
        std::fs::write(scratch.join(f), bytes).unwrap();
    }
    involve_container::RUN_FILES
        .iter()
        .map(|f| {
            format!(
                "{f} {}",
                involve_golden::content_digest(scratch, f).unwrap()
            )
        })
        .collect()
}

/// Rung AG.1 (goal-v1.22.0 item 4): a run given `--duration D` other than
/// the scene's own records the scene as run, `scenario.duration` D and
/// every other field (unknown ones too) in its place, written as `pack`
/// writes a scene; and running that `.isim` writes what the command line
/// wrote: `run x.iscene --duration D --out a.isim`, `run a.isim --out b`
/// and `run x.iscene --duration D --out c` give the same four files.
#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "the files named as item 4 names them: a.isim, b, c"
)]
fn a_run_records_its_duration_and_its_isim_reruns_it() {
    let d = tmp("as-run");
    let iscene = stop_with_unknowns(&d);
    let own = involve_container::Container::open(&iscene)
        .unwrap()
        .scene()
        .unwrap()
        .scenario
        .duration;
    // half the scene's own: a different number of frames, so a record
    // that kept the scene's duration could not reproduce the run
    let dur = own / 2.0;
    let shown = involve_scene::json::py_float_repr(dur);
    let a = d.join("a.isim");
    let o = run(&[&"run", &iscene, &"--duration", &shown, &"--out", &a, &"-q"]);
    assert!(o.status.success(), "{}", text(&o));

    // the record: the packed scene with the duration set, nothing else moved
    let mut want =
        involve_scene::json::loads(std::str::from_utf8(&scene_member(&iscene)).unwrap()).unwrap();
    let involve_scene::json::Json::Object(kv) = &mut want else {
        panic!("a scene is an object")
    };
    let (_, scenario) = kv.iter_mut().find(|(k, _)| k == "scenario").unwrap();
    assert!(scenario.set("duration", involve_scene::json::Json::Float(dur)));
    let recorded = String::from_utf8(scene_member(&a)).unwrap();
    assert_eq!(
        recorded,
        involve_scene::json::dumps(&want, &involve_scene::json::DumpOptions::scene())
    );
    assert!(recorded.contains("\"zz_note\": \"kept\""), "{recorded}");
    // it reads back as a scene, its meshes beside it
    let un = d.join("a-unpacked");
    let o = run(&[&"unpack", &a, &"-o", &un]);
    assert!(o.status.success(), "{}", text(&o));
    let back = involve_scene::Scene::load_valid(un.join("scene.json")).unwrap();
    assert_eq!(back.scenario.duration.to_bits(), dur.to_bits());

    // the record reruns the run
    let (b, c) = (d.join("b"), d.join("c"));
    let o = run(&[&"run", &a, &"--out", &b, &"-q"]);
    assert!(o.status.success(), "{}", text(&o));
    let o = run(&[&"run", &iscene, &"--duration", &shown, &"--out", &c, &"-q"]);
    assert!(o.status.success(), "{}", text(&o));
    let (from_isim, from_cli) = (
        reproduced_digests(&b, &d.join("b-masked")),
        reproduced_digests(&c, &d.join("c-masked")),
    );
    assert_eq!(from_isim, from_cli);
    // and the duration was the override's, not the scene's own
    let summary = std::fs::read_to_string(c.join("summary.md")).unwrap();
    let full = d.join("full");
    let o = run(&[&"run", &iscene, &"--out", &full, &"-q"]);
    assert!(o.status.success(), "{}", text(&o));
    assert_ne!(
        reproduced_digests(&full, &d.join("full-masked")),
        from_cli,
        "the scene's own duration runs differently: {summary}"
    );
}

/// Rung AG.1: a run with no override, an override equal to the scene's
/// own duration, or only a cap records the scene's bytes as they are (a
/// container's member unchanged; a loose scene as `pack` packs it): the
/// caps and `--jobs` describe the host and are not recorded.
#[test]
fn a_run_without_an_override_records_the_scene_unchanged() {
    let d = tmp("as-run-unchanged");
    let iscene = stop_with_unknowns(&d);
    let packed = scene_member(&iscene);
    let own = involve_container::Container::open(&iscene)
        .unwrap()
        .scene()
        .unwrap()
        .scenario
        .duration;
    let own = involve_scene::json::py_float_repr(own);
    let cases: [(&str, &[&str]); 3] = [
        ("plain", &[]),
        ("equal", &["--duration", &own]),
        ("capped", &["--max-steps", "5"]),
    ];
    for (name, flags) in cases {
        let isim = d.join(format!("{name}.isim"));
        let mut c = bin();
        c.arg("run")
            .arg(&iscene)
            .args(flags)
            .arg("--out")
            .arg(&isim)
            .arg("-q");
        let o = c.output().unwrap();
        assert!(isim.is_file(), "{name}: {}", text(&o));
        assert!(
            scene_member(&isim) == packed,
            "{name}: the recorded scene's bytes moved"
        );
    }
    // a loose scene: the record is the scene `pack` makes of it
    let loose = d.join("x").join("scene.json");
    let isim = d.join("loose.isim");
    let o = run(&[&"run", &loose, &"--out", &isim, &"-q"]);
    assert!(o.status.success(), "{}", text(&o));
    assert!(
        scene_member(&isim) == packed,
        "loose: the recorded scene's bytes moved"
    );
}

/// Rung AL.7 (the owner's note of 2026-12-10, ruling Q8 (b)): `involve
/// run X.iscene` copies the scene's deflated members into `X.isim` raw
/// (`involve_container::write_run_entries`), and the file is byte for byte
/// the one the writer before the copy gave: `write_run`, every member
/// deflated anew from its content, which a loose scene's run still uses.
/// For every `examples/*.iscene` run as `examples/` ships it, and for
/// `stop.iscene` with a `--duration` that rewrites its `scene.json` (that
/// member deflated anew, its meshes copied); each `.isim`'s scene members
/// are the `.iscene`'s, byte for byte.  `crates/container/tests/format.rs`
/// holds that the copy is taken, and a member of another level is not.
#[test]
fn a_run_of_an_iscene_packs_what_the_deflating_writer_packs() {
    let d = tmp("copied-isim");
    let mut runs: Vec<(String, Vec<String>)> = shipped()
        .into_iter()
        .filter(|ex| ex.rel == "examples/")
        .map(|ex| (ex.name, ex.flags))
        .collect();
    assert!(runs.len() > 1, "examples/ holds scenes: {runs:?}");
    let stop = "stop".to_string();
    assert!(runs.iter().any(|(n, _)| *n == stop), "{runs:?}");
    runs.push((
        stop,
        ["-q", "--duration", "0.05"].map(String::from).to_vec(),
    ));
    for (i, (n, flags)) in runs.iter().enumerate() {
        let at = d.join(format!("{i}-{n}"));
        std::fs::create_dir_all(&at).unwrap();
        let scene = at.join(format!("{n}.iscene"));
        std::fs::copy(examples_dir().join(format!("{n}.iscene")), &scene).unwrap();
        let o = bin().arg("run").arg(&scene).args(flags).output().unwrap();
        let isim = at.join(format!("{n}.isim"));
        assert!(isim.is_file(), "{n} {flags:?}: {}", text(&o));
        let packed = involve_container::Container::open(&isim).unwrap();
        let again = at.join("deflated.isim");
        involve_container::write_run(&again, &packed.all_members().unwrap()).unwrap();
        assert!(
            std::fs::read(&isim).unwrap() == std::fs::read(&again).unwrap(),
            "{n} {flags:?}: the .isim is not the deflating writer's bytes"
        );
        let source = involve_container::Container::open(&scene).unwrap();
        let rewritten = flags.iter().any(|f| f == "--duration");
        for m in source.scene_member_names() {
            let same = packed.read(&m).unwrap() == source.read(&m).unwrap();
            let want = !(rewritten && m == involve_container::SCENE);
            assert_eq!(same, want, "{n} {flags:?}: {m} as the .iscene holds it");
        }
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// A zip's members as (name, local header offset, compressed size), from
/// its central directory (no zip64, no archive comment: Involve writes
/// neither).
fn zip_entries(z: &[u8]) -> Vec<(String, usize, usize)> {
    let u16_at = |i: usize| usize::from(u16::from_le_bytes([z[i], z[i + 1]]));
    let u32_at = |i: usize| u32::from_le_bytes([z[i], z[i + 1], z[i + 2], z[i + 3]]) as usize;
    let end = z.len() - 22;
    assert_eq!(u32_at(end), 0x0605_4b50, "the end record, no comment");
    let (count, mut at) = (u16_at(end + 10), u32_at(end + 16));
    (0..count)
        .map(|_| {
            assert_eq!(u32_at(at), 0x0201_4b50);
            let n = u16_at(at + 28);
            let name = String::from_utf8(z[at + 46..at + 46 + n].to_vec()).unwrap();
            let e = (name, u32_at(at + 42), u32_at(at + 20));
            at += 46 + n + u16_at(at + 30) + u16_at(at + 32);
            e
        })
        .collect()
}

/// A member's compressed bytes as the zip holds them.
fn raw_member(z: &[u8], off: usize, size: usize) -> &[u8] {
    let n = usize::from(u16::from_le_bytes([z[off + 26], z[off + 27]]));
    let e = usize::from(u16::from_le_bytes([z[off + 28], z[off + 29]]));
    &z[off + 30 + n + e..off + 30 + n + e + size]
}

/// `data` as a deflate stream of stored blocks (RFC 1951 section 3.2.4:
/// BTYPE 00, LEN and its complement, the bytes as they are), which a
/// deflater at any level would compress, so no writer of Involve's gives it.
fn stored_deflate(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut chunks: Vec<&[u8]> = data.chunks(0xffff).collect();
    if chunks.is_empty() {
        chunks.push(&[]);
    }
    let last = chunks.len() - 1;
    for (i, c) in chunks.iter().enumerate() {
        let len = u16::try_from(c.len()).unwrap();
        out.push(u8::from(i == last));
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&(!len).to_le_bytes());
        out.extend_from_slice(c);
    }
    out
}

/// AL.7's verifier's note 3 (minor; fixed at AL.8): the binary's own run
/// of an `.iscene` takes the raw copy, which
/// `a_run_of_an_iscene_packs_what_the_deflating_writer_packs` cannot see
/// (the copy and the deflating writer give the same bytes for a member
/// Involve deflated).  `stop.iscene`'s members are written again as
/// stored-block deflate streams, every header field but the sizes and
/// offsets the original's, so the copy's header test passes them; the
/// `.isim` of `involve run` holds the scene members' streams byte for
/// byte, which only a copy can put there (a deflate of their content
/// compresses it), and each reads as the `.iscene`'s.
#[test]
fn a_run_of_an_iscene_copies_its_members_as_they_are_compressed() {
    let d = tmp("copied-raw");
    let src = std::fs::read(examples_dir().join("stop.iscene")).unwrap();
    let source = involve_container::Container::open(examples_dir().join("stop.iscene")).unwrap();
    let (mut zip, mut dir) = (Vec::new(), Vec::new());
    let mut cd_at = src.len() - 22;
    cd_at = u32::from_le_bytes(src[cd_at + 16..cd_at + 20].try_into().unwrap()) as usize;
    let entries = zip_entries(&src);
    let mut streams = Vec::new();
    for (name, off, _) in &entries {
        let data = stored_deflate(&source.read(name).unwrap());
        let n = usize::from(u16::from_le_bytes([src[off + 26], src[off + 27]]));
        assert_eq!(&src[off + 28..off + 30], &[0, 0], "{name}: no extra field");
        let size = u32::try_from(data.len()).unwrap().to_le_bytes();
        let here = u32::try_from(zip.len()).unwrap().to_le_bytes();
        let mut local = src[*off..off + 30 + n].to_vec();
        local[18..22].copy_from_slice(&size);
        zip.extend_from_slice(&local);
        zip.extend_from_slice(&data);
        // the member's directory entry, found by its name, with the new size and offset
        let mut at = cd_at;
        loop {
            let nn = usize::from(u16::from_le_bytes([src[at + 28], src[at + 29]]));
            let ex = usize::from(u16::from_le_bytes([src[at + 30], src[at + 31]]));
            let cm = usize::from(u16::from_le_bytes([src[at + 32], src[at + 33]]));
            if &src[at + 46..at + 46 + nn] == name.as_bytes() {
                let mut e = src[at..at + 46 + nn + ex + cm].to_vec();
                e[20..24].copy_from_slice(&size);
                e[42..46].copy_from_slice(&here);
                dir.extend_from_slice(&e);
                break;
            }
            at += 46 + nn + ex + cm;
        }
        streams.push((name.clone(), data));
    }
    let mut end = src[src.len() - 22..].to_vec();
    end[12..16].copy_from_slice(&u32::try_from(dir.len()).unwrap().to_le_bytes());
    end[16..20].copy_from_slice(&u32::try_from(zip.len()).unwrap().to_le_bytes());
    zip.extend_from_slice(&dir);
    zip.extend_from_slice(&end);
    let scene = d.join("stop.iscene");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(&scene, &zip).unwrap();
    let o = bin().arg("run").arg(&scene).arg("-q").output().unwrap();
    assert!(o.status.success(), "{}", text(&o));
    let isim = std::fs::read(d.join("stop.isim")).unwrap();
    let packed = zip_entries(&isim);
    let read = involve_container::Container::open(d.join("stop.isim")).unwrap();
    // the scene's members (the manifest, involve.json, is the run's own and written anew)
    let members = source.scene_member_names();
    assert!(members.len() > 1, "{members:?}");
    streams.retain(|(n, _)| members.contains(n));
    assert_eq!(streams.len(), members.len(), "{members:?}");
    for (name, data) in &streams {
        let &(_, off, size) = packed
            .iter()
            .find(|(n, _, _)| n == name)
            .unwrap_or_else(|| panic!("{name}: not in the .isim"));
        assert!(
            raw_member(&isim, off, size) == data.as_slice(),
            "{name}: deflated anew, not copied"
        );
        assert!(
            read.read(name).unwrap() == source.read(name).unwrap(),
            "{name}: reads other than the .iscene's"
        );
    }
    println!(
        "{} members copied as stored-block streams: {:?}",
        streams.len(),
        streams.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>()
    );
    let _ = std::fs::remove_dir_all(&d);
}

/// Rung AG.1, attempt 2 (the verifier's defect 1): the checks judge the
/// scene as run.  The ladder case `cam_liftoff` with `design_check: true`
/// (enforced, its WARNs written into summary.md's notes) has a design
/// finding at a time inside the scene's own duration and past a shorter
/// `--duration`; the command-line run, which once judged the scene's own
/// stroke and reported that finding, and the rerun of its `.isim`, which
/// judges the recorded one, write the same four files, and neither names
/// a finding past the run's end.
#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "the files named as item 4 names them: a.isim, b, c"
)]
fn a_design_checked_run_records_what_its_checks_judged() {
    use involve_scene::json::{DumpOptions, Json, dumps, loads};
    let d = tmp("as-run-design");
    let case = ladder_case_dir("cam_liftoff");
    let mut doc = loads(&std::fs::read_to_string(case.join("scene.json")).unwrap()).unwrap();
    doc.set("design_check", Json::Bool(true));
    let loose = d.join("x").join("scene.json");
    std::fs::create_dir_all(loose.parent().unwrap()).unwrap();
    std::fs::write(&loose, dumps(&doc, &DumpOptions::scene())).unwrap();
    let iscene = d.join("x.iscene");
    let o = run(&[&"pack", &loose, &"-o", &iscene]);
    assert!(o.status.success(), "{}", text(&o));

    // the design findings over the scene's own duration: the latest time
    // one names, and the override a quarter of the way short of it, so
    // the finding falls between the run's end and the scene's
    let own = involve_container::Container::open(&iscene)
        .unwrap()
        .scene()
        .unwrap()
        .scenario
        .duration;
    let full = d.join("full");
    let o = run(&[&"run", &iscene, &"--out", &full, &"-q"]);
    assert!(o.status.success(), "{}", text(&o));
    let at = |s: &str| -> Vec<f64> {
        s.lines()
            .filter(|l| l.contains("design WARN") || l.contains("design NOTED"))
            .filter_map(|l| l.split("at t = ").nth(1)?.split(' ').next()?.parse().ok())
            .collect()
    };
    let whole = std::fs::read_to_string(full.join("summary.md")).unwrap();
    let last = at(&whole).into_iter().fold(f64::NAN, f64::max);
    assert!(
        last > 0.0 && last < own,
        "a design finding inside the scene's own duration: {whole}"
    );
    let dur = last * 0.75;
    let shown = involve_scene::json::py_float_repr(dur);

    let (a, b, c) = (d.join("a.isim"), d.join("b"), d.join("c"));
    let o = run(&[&"run", &iscene, &"--duration", &shown, &"--out", &a, &"-q"]);
    assert!(o.status.success(), "{}", text(&o));
    let o = run(&[&"run", &a, &"--out", &b, &"-q"]);
    assert!(o.status.success(), "{}", text(&o));
    let o = run(&[&"run", &iscene, &"--duration", &shown, &"--out", &c, &"-q"]);
    assert!(o.status.success(), "{}", text(&o));
    assert_eq!(
        reproduced_digests(&b, &d.join("b-masked")),
        reproduced_digests(&c, &d.join("c-masked"))
    );
    let short = std::fs::read_to_string(c.join("summary.md")).unwrap();
    assert!(
        at(&short).iter().all(|&t| t <= dur),
        "no finding past the run's end ({shown} s): {short}"
    );
}

/// `files`, sorted as [`listing`] lists them.
fn sorted(files: &[&str]) -> Vec<String> {
    let mut v: Vec<String> = files.iter().map(|f| (*f).to_string()).collect();
    v.sort();
    v
}

/// Every member of `isim` but the manifest, unpacked by `involve unpack`,
/// is the file of that name in `dir`, byte for byte: the run's files,
/// and besides them only the scene (`scene.json`, `meshes/`).
fn unpacks_to(isim: &Path, dir: &Path, files: &[&str], scratch: &Path) {
    let u = scratch.join("unpacked");
    let _ = std::fs::remove_dir_all(&u);
    let o = run(&[&"unpack", &isim, &"-o", &u]);
    assert!(o.status.success(), "{}", text(&o));
    let mut want = sorted(files);
    want.extend(["involve.json".to_string(), "scene.json".to_string()]);
    want.sort();
    let mut got = listing(&u);
    got.retain(|n| n != "meshes");
    assert_eq!(got, want, "{}", isim.display());
    for f in files {
        assert!(
            std::fs::read(u.join(f)).unwrap() == std::fs::read(dir.join(f)).unwrap(),
            "{}: {f} unpacked differs from {}'s",
            isim.display(),
            dir.display()
        );
    }
    std::fs::remove_dir_all(&u).unwrap();
}

const RUN4: [&str; 4] = ["trajectory.npz", "tendon.npz", "events.csv", "summary.md"];

/// Rung AG.2, item 1: `involve run SCENE --out DIR` leaves the four files
/// and `DIR/NAME.isim` (NAME `default_name`'s, or an `.iscene`'s manifest
/// name), which `involve unpack` opens into the same four files byte for
/// byte; several scenes each their own; a refusal its two files and an
/// `.isim` of them; `--no-pack` the four files alone (and refused, 64,
/// for a run into an `.isim`); `--force` replaces `NAME.isim`, and
/// `--force --no-pack` leaves it and names it in a note.
#[test]
#[expect(
    clippy::too_many_lines,
    clippy::many_single_char_names,
    reason = "one folder's story, case by case, each against the one before; the folder, the \
              output and the container named as the file's other tests name them"
)]
fn a_folder_run_leaves_its_isim_beside_its_files() {
    let d = tmp("ag2-folder");
    let root = involve_testkit::repo_root();
    let hang = root.join("docs/examples/1-hang/scene.json");
    let name = involve_container::default_name(&hang);
    // the pass line's own command: --out d, from the folder above it
    let o = bin()
        .current_dir(&d)
        .args(["run", hang.to_str().unwrap(), "--out", "d", "-q"])
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", text(&o));
    let out = d.join("d");
    let isim = out.join(format!("{name}.isim"));
    let mut want: Vec<&str> = RUN4.to_vec();
    let packed = format!("{name}.isim");
    want.push(&packed);
    assert_eq!(listing(&out), sorted(&want));
    unpacks_to(&isim, &out, &RUN4, &d);
    let c = involve_container::Container::open(&isim).unwrap();
    assert_eq!(c.manifest().name, name);
    assert!(
        c.read("scene.json").unwrap()
            == involve_container::scene_members_of_file(&hang).unwrap()[0].1,
        "the recorded scene is the scene packed as involve pack packs it"
    );
    println!("{}: {:?}", out.display(), listing(&out));

    // --no-pack: the four files, nothing else
    let bare = d.join("bare");
    let o = run(&[&"run", &hang, &"--out", &bare, &"--no-pack", &"-q"]);
    assert!(o.status.success(), "{}", text(&o));
    assert_eq!(listing(&bare), sorted(&RUN4));
    // and refused for a run into an .isim, where the pack is the run's file
    for args in [
        vec![
            hang.to_str().unwrap().to_string(),
            "--out".into(),
            d.join("x.isim").display().to_string(),
        ],
        vec![
            root.join("docs/examples/1-hang/1-hang.iscene")
                .display()
                .to_string(),
        ],
    ] {
        let o = bin()
            .arg("run")
            .args(&args)
            .arg("--no-pack")
            .output()
            .unwrap();
        assert_eq!(o.status.code(), Some(64), "{args:?}: {}", text(&o));
        assert!(
            text(&o).contains("--no-pack is for --out DIR"),
            "{}",
            text(&o)
        );
    }
    assert!(!d.join("x.isim").exists());

    // --force replaces DIR/NAME.isim: a shorter run over the folder packs
    // its own files, not the earlier run's
    let o = run(&[
        &"run",
        &hang,
        &"--out",
        &out,
        &"--force",
        &"--duration",
        &"0.1",
        &"-q",
    ]);
    assert!(o.status.success(), "{}", text(&o));
    assert_eq!(listing(&out), sorted(&want));
    unpacks_to(&isim, &out, &RUN4, &d);
    assert!(
        std::fs::read(out.join("trajectory.npz")).unwrap()
            != std::fs::read(bare.join("trajectory.npz")).unwrap(),
        "the forced run is the 0.1 s one"
    );

    // --force --no-pack over that folder (AG.2 attempt 3, the verifier's
    // defect 1): the four files are this run's, NAME.isim is left (the
    // run writes no .isim) and named in the claim's note, since it holds
    // the 0.1 s run and not this one
    let before = std::fs::read(&isim).unwrap();
    let o = run(&[
        &"run",
        &hang,
        &"--out",
        &out,
        &"--force",
        &"--no-pack",
        &"-q",
    ]);
    assert!(o.status.success(), "{}", text(&o));
    let note = format!(
        "involve run: note: {} is left as it is; --no-pack packs none, so it does not hold \
         this run's files\n",
        isim.display()
    );
    assert!(text(&o).contains(&note), "{}", text(&o));
    println!("--force --no-pack: {}", note.trim_end());
    assert_eq!(listing(&out), sorted(&want));
    assert!(
        std::fs::read(&isim).unwrap() == before,
        "the .isim is left as it was"
    );
    assert!(
        std::fs::read(out.join("trajectory.npz")).unwrap()
            == std::fs::read(bare.join("trajectory.npz")).unwrap(),
        "the folder holds the --no-pack run's files, the scene's own duration"
    );

    // several scenes: each folder its own .isim, named by its scene
    let many = d.join("many");
    let a = loose_stop(&d, "sa", "alpha.json");
    let b = loose_stop(&d, "sb", "beta.json");
    let o = run(&[&"run", &a, &b, &"--out", &many, &"-q", &"--jobs", &"2"]);
    assert!(o.status.success(), "{}", text(&o));
    assert_eq!(listing(&many), sorted(&["alpha", "beta"]));
    for n in ["alpha", "beta"] {
        let isim = format!("{n}.isim");
        let mut w: Vec<&str> = RUN4.to_vec();
        w.push(&isim);
        assert_eq!(listing(&many.join(n)), sorted(&w));
        unpacks_to(&many.join(n).join(&isim), &many.join(n), &RUN4, &d);
    }

    // an .iscene with --out DIR: DIR/NAME.isim, NAME its manifest's
    let iscene = d.join("file-stem.iscene");
    let o = run(&[&"pack", &stop(), &"-o", &iscene, &"--name", &"given"]);
    assert!(o.status.success(), "{}", text(&o));
    let to = d.join("from-iscene");
    let o = run(&[&"run", &iscene, &"--out", &to, &"-q"]);
    assert!(o.status.success(), "{}", text(&o));
    let mut w: Vec<&str> = RUN4.to_vec();
    w.push("given.isim");
    assert_eq!(listing(&to), sorted(&w));
    unpacks_to(&to.join("given.isim"), &to, &RUN4, &d);
    assert!(
        !d.join("file-stem.isim").exists(),
        "nothing beside the .iscene"
    );

    // a manifest name that is not a file name: refused by name (65), nothing written
    let odd = d.join("odd.iscene");
    let o = run(&[&"pack", &stop(), &"-o", &odd, &"--name", &"../up"]);
    assert!(o.status.success(), "{}", text(&o));
    let o = run(&[&"run", &odd, &"--out", &d.join("odd"), &"-q"]);
    assert_eq!(o.status.code(), Some(65), "{}", text(&o));
    assert!(
        text(&o).contains("\"../up\" is not a file name"),
        "{}",
        text(&o)
    );
    assert!(!d.join("odd").exists() && !d.join("up.isim").exists());

    // a refusal (2): its two files and an .isim holding them
    let refused = refused_scene(&d);
    let to = d.join("refused");
    let o = run(&[&"run", &refused, &"--out", &to, &"-q"]);
    assert_eq!(o.status.code(), Some(2), "{}", text(&o));
    assert_eq!(
        listing(&to),
        sorted(&["events.csv", "summary.md", "lifted.isim"])
    );
    unpacks_to(
        &to.join("lifted.isim"),
        &to,
        &["events.csv", "summary.md"],
        &d,
    );
    assert!(
        involve_container::Container::open(to.join("lifted.isim"))
            .unwrap()
            .manifest()
            .refused
    );
    // and --no-pack: the two alone
    let to = d.join("refused-bare");
    let o = run(&[&"run", &refused, &"--out", &to, &"-q", &"--no-pack"]);
    assert_eq!(o.status.code(), Some(2), "{}", text(&o));
    assert_eq!(listing(&to), sorted(&["events.csv", "summary.md"]));
    let _ = std::fs::remove_dir_all(&d);
}

/// Rung AG.2, item 1: `involve pack SCENE -o x.isim --run DIR` packs a
/// run folder that is not beside the scene (the four files, or a
/// refusal's two), the same members as the `.isim` `run --out DIR` left;
/// refused (64) with an `.iscene` output, and (65, the file named) when
/// DIR does not hold the files.
#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "the folder, the output and the files named as the file's other tests name them"
)]
fn pack_takes_a_run_folder_from_anywhere() {
    let d = tmp("ag2-pack-run");
    let scene = stop().join("scene.json");
    let out = d.join("out");
    let o = run(&[&"run", &scene, &"--out", &out, &"-q"]);
    assert!(o.status.success(), "{}", text(&o));
    let x = d.join("x.isim");
    let o = run(&[&"pack", &scene, &"-o", &x, &"--run", &out]);
    assert!(o.status.success(), "{}", text(&o));
    unpacks_to(&x, &out, &RUN4, &d);
    // the members are the run's own .isim's, each the same bytes
    let (p, q) = (
        involve_container::Container::open(&x).unwrap(),
        involve_container::Container::open(out.join("stop.isim")).unwrap(),
    );
    assert_eq!(p.members(), q.members());
    for m in p.members() {
        assert!(p.read(m).unwrap() == q.read(m).unwrap(), "{m}");
    }
    // a refusal's folder: its two files
    let refused = refused_scene(&d);
    let r = d.join("refused");
    let o = run(&[&"run", &refused, &"--out", &r, &"-q", &"--no-pack"]);
    assert_eq!(o.status.code(), Some(2), "{}", text(&o));
    let y = d.join("y.isim");
    // the start checks refuse the scene, so pack does too (rung AG.3) but
    // under --no-check: a packed scene is also how a fault is reported
    let o = run(&[&"pack", &refused, &"-o", &y, &"--run", &r]);
    assert_eq!(o.status.code(), Some(2), "{}", text(&o));
    assert!(!y.exists());
    let o = run(&[&"pack", &refused, &"-o", &y, &"--run", &r, &"--no-check"]);
    assert!(o.status.success(), "{}", text(&o));
    unpacks_to(&y, &r, &["events.csv", "summary.md"], &d);
    // an .iscene holds no run: 64
    let o = run(&[&"pack", &scene, &"-o", &d.join("z.iscene"), &"--run", &out]);
    assert_eq!(o.status.code(), Some(64), "{}", text(&o));
    assert!(text(&o).contains("an .iscene holds no run"), "{}", text(&o));
    assert!(!d.join("z.iscene").exists());
    // a folder missing a file: 65, the file named
    let half = d.join("half");
    std::fs::create_dir_all(&half).unwrap();
    for f in ["trajectory.npz", "tendon.npz", "events.csv"] {
        std::fs::copy(out.join(f), half.join(f)).unwrap();
    }
    let o = run(&[&"pack", &scene, &"-o", &d.join("w.isim"), &"--run", &half]);
    assert_eq!(o.status.code(), Some(65), "{}", text(&o));
    assert!(
        text(&o).contains(&format!(
            "{}: no summary.md in the run folder",
            half.display()
        )),
        "{}",
        text(&o)
    );
    assert!(!d.join("w.isim").exists());
    let _ = std::fs::remove_dir_all(&d);
}

/// Rung AG.3 (the batch's item 5): `involve pack` prints on stderr the
/// lines `involve check` prints for the start checks and the design
/// check, from the same functions: on `docs/examples/7-design-check` (a
/// NOTED finding, the check not enforced) pack's stderr is check's
/// stderr and stdout, and so with `--design`; the file written, exit 0.
/// A start-check event refuses the pack (2, question 5's ruling (b)),
/// check's lines then a last line naming `--no-check`, no file written;
/// `--no-check` packs the scene and says nothing on stderr.
#[test]
fn pack_prints_the_checks_lines_and_refuses_a_start_check_event() {
    let d = tmp("ag3-pack-checks");
    std::fs::create_dir_all(&d).unwrap();
    let example = involve_testkit::repo_root().join("docs/examples/7-design-check/scene.json");
    for extra in [&[][..], &["--design"][..]] {
        let mut args: Vec<&dyn AsRef<std::ffi::OsStr>> = vec![&"check", &example];
        args.extend(extra.iter().map(|e| e as &dyn AsRef<std::ffi::OsStr>));
        let check = run(&args);
        assert_eq!(
            check.status.code(),
            Some(0),
            "check {extra:?}: {}",
            text(&check)
        );
        let packed = d.join("design-check.iscene");
        let _ = std::fs::remove_file(&packed);
        let mut args: Vec<&dyn AsRef<std::ffi::OsStr>> = vec![&"pack", &example, &"-o", &packed];
        args.extend(extra.iter().map(|e| e as &dyn AsRef<std::ffi::OsStr>));
        let o = run(&args);
        assert_eq!(o.status.code(), Some(0), "pack {extra:?}: {}", text(&o));
        let (said, want) = (
            String::from_utf8_lossy(&o.stderr).into_owned(),
            format!(
                "{}{}",
                String::from_utf8_lossy(&check.stderr),
                String::from_utf8_lossy(&check.stdout)
            ),
        );
        println!("involve pack {extra:?}'s stderr:\n{said}");
        assert_eq!(said, want, "pack {extra:?}'s stderr is check's lines");
        assert!(
            said.contains("design check: 0 refuse, 0 warn, 1 noted"),
            "{said}"
        );
        assert!(packed.exists());
    }
    // a start-check event: refused as run refuses its start
    let refused = refused_scene(&d);
    let check = run(&[&"check", &refused]);
    assert_eq!(check.status.code(), Some(2), "{}", text(&check));
    let x = d.join("x.iscene");
    let o = run(&[&"pack", &refused, &"-o", &x]);
    assert_eq!(o.status.code(), Some(2), "{}", text(&o));
    assert!(!x.exists(), "a refused pack writes no file");
    let e = String::from_utf8_lossy(&o.stderr).into_owned();
    let (body, last) = e.trim_end().rsplit_once('\n').unwrap();
    assert_eq!(
        format!("{body}\n"),
        format!(
            "{}{}",
            String::from_utf8_lossy(&check.stdout),
            String::from_utf8_lossy(&check.stderr)
        ),
        "the refusal's lines are check's"
    );
    assert!(body.contains("guide_off_mesh"), "{body}");
    assert!(
        last.starts_with("involve pack: not packed, no file written; --no-check packs"),
        "{last}"
    );
    // --no-check: packed, silently
    let o = run(&[&"pack", &refused, &"-o", &x, &"--no-check"]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
    assert_eq!(String::from_utf8_lossy(&o.stderr), "");
    assert!(x.exists());
    let _ = std::fs::remove_dir_all(&d);
}

/// Rung AG.4: `involve export` reads an `.isim` and a run folder alike
/// (the folder run's `DIR/NAME.isim` and `DIR` give the same bytes), the
/// file is RFC 4180's with CRLF ends and the header `t (s),frame,NAME...`,
/// a row a frame of the run, and every cell reads back to the npz's own
/// double: `tendon.npz`'s `tension` by segment, `trajectory.npz`'s `X` by
/// body and component, the frames and columns asked in their order; `-o -`
/// writes to stdout what `-o FILE` writes.
#[test]
#[expect(
    clippy::too_many_lines,
    clippy::many_single_char_names,
    reason = "one run read three ways, each table against its npz; t, the times, as the files name them"
)]
fn export_reads_an_isim_and_its_run_folder_alike() {
    use involve_scene::json::{Json, loads};
    use involve_viewer::npz::Npz;
    let d = tmp("export");
    let sc =
        involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1/hang_down/scene.json");
    let dir = d.join("out");
    let o = run(&[&"run", &sc, &"--out", &dir]);
    assert!(o.status.success(), "{}", text(&o));
    let isim = dir.join("hang_down.isim");
    assert!(isim.exists(), "the folder run's .isim");
    let export = |src: &Path, args: &[&str]| -> Vec<u8> {
        let mut c = bin();
        c.arg("export").arg(src).args(args).args(["-o", "-"]);
        let o = c.output().unwrap();
        assert!(o.status.success(), "export {args:?}: {}", text(&o));
        o.stdout
    };
    // the npz's own numbers
    let mut tz = Npz::open(&dir.join("tendon.npz")).unwrap();
    let t = tz.array("t").unwrap().to_f64().unwrap();
    let tension = tz.array("tension").unwrap();
    let tmeta = loads(&tz.array("meta").unwrap().to_str().unwrap()).unwrap();
    let segments: Vec<String> = match tmeta.get("segments") {
        Some(Json::Array(xs)) => xs.iter().map(|x| x.as_str().unwrap().to_string()).collect(),
        other => panic!("meta.segments: {other:?}"),
    };
    let mut xz = Npz::open(&dir.join("trajectory.npz")).unwrap();
    let x = xz.array("X").unwrap();
    let xmeta = loads(&xz.array("meta").unwrap().to_str().unwrap()).unwrap();
    let bodies: Vec<String> = match xmeta.get("bodies") {
        Some(Json::Array(xs)) => xs.iter().map(|x| x.as_str().unwrap().to_string()).collect(),
        other => panic!("meta.bodies: {other:?}"),
    };
    // a table's text: its CRLF lines, each split at its commas (the names
    // here hold none)
    let rows = |bytes: &[u8]| -> Vec<Vec<String>> {
        let s = String::from_utf8(bytes.to_vec()).unwrap();
        assert!(s.ends_with("\r\n"), "CRLF ends");
        assert!(
            !s.replace("\r\n", "").contains('\n'),
            "every line ends CRLF"
        );
        s.trim_end_matches("\r\n")
            .split("\r\n")
            .map(|l| l.split(',').map(str::to_string).collect())
            .collect()
    };
    let num = |cell: &str| -> f64 { cell.parse().unwrap_or_else(|e| panic!("{cell:?}: {e}")) };
    // tension, every column and frame, the default table aside
    let a = export(&isim, &["--table", "tension"]);
    assert!(
        a == export(&dir, &["--table", "tension"]),
        "the .isim and its folder export the same bytes"
    );
    let r = rows(&a);
    let mut want = vec!["t (s)".to_string(), "frame".to_string()];
    want.extend(segments.iter().cloned());
    assert_eq!(r[0], want, "the header");
    assert_eq!(r.len() - 1, t.len(), "a row a frame");
    let tv = tension.to_f64().unwrap();
    let width = segments.len();
    for (k, row) in r[1..].iter().enumerate() {
        assert_eq!(num(&row[0]).to_bits(), t[k].to_bits(), "t at frame {k}");
        assert_eq!(row[1], k.to_string());
        for (j, cell) in row[2..].iter().enumerate() {
            assert_eq!(num(cell).to_bits(), tv[k * width + j].to_bits(), "{k} {j}");
        }
    }
    // X: two named components in the order asked, frames 2 to 5
    let (b, z) = (&bodies[bodies.len() - 1], "z");
    let cols = format!("{b}.{z},{}.x", bodies[0]);
    let a = export(
        &isim,
        &["--table", "X", "--columns", &cols, "--frames", "2..5"],
    );
    assert!(
        a == export(
            &dir,
            &["--table", "X", "--columns", &cols, "--frames", "2..5"]
        )
    );
    let r = rows(&a);
    assert_eq!(
        r[0],
        [
            "t (s)",
            "frame",
            &format!("{b}.z"),
            &format!("{}.x", bodies[0])
        ]
    );
    assert_eq!(r.len() - 1, 4, "frames 2..5, both written");
    let xv = x.to_f64().unwrap();
    let nb = bodies.len();
    for (i, row) in r[1..].iter().enumerate() {
        let k = 2 + i;
        assert_eq!(row[1], k.to_string());
        assert_eq!(num(&row[0]).to_bits(), t[k].to_bits());
        assert_eq!(
            num(&row[2]).to_bits(),
            xv[(k * nb + nb - 1) * 3 + 2].to_bits()
        );
        assert_eq!(num(&row[3]).to_bits(), xv[(k * nb) * 3].to_bits());
    }
    // the default table is q; -o FILE writes what -o - writes, and says
    // the rows and columns on stderr
    let csv = d.join("q.csv");
    let o = run(&[&"export", &isim, &"-o", &csv]);
    assert!(o.status.success(), "{}", text(&o));
    assert!(
        String::from_utf8_lossy(&o.stderr).contains(&format!("{} rows (0..", t.len())),
        "{}",
        text(&o)
    );
    assert!(std::fs::read(&csv).unwrap() == export(&isim, &[]));
    assert!(export(&isim, &[]) == export(&isim, &["--table", "q"]));
    let _ = std::fs::remove_dir_all(&d);
}
