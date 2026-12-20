//! The smoke subset (`tests/golden/smoke/README.md`): eight runs committed with
//! their outputs, run by the binary and compared for bit equality without
//! `reference/` - the fast tier's, and CI's on every push.  The outputs are
//! the binary's own, written by `regen-golden` with the goldens (rung C.3
//! of goal-v1.4.0: one writer for every frozen file).
//!
//! - `events.csv` to the byte;
//! - `summary.md` equal but for the lines a run cannot repeat (the scene's
//!   path, the wall time, the route checks' CPU);
//! - `tendon.npz` and `trajectory.npz`: the same members, each the same
//!   array (dtype, shape and bytes), the metadata's `scene` path and
//!   `involve` version aside (the version names the writer, not the
//!   physics: a version bump moves no frozen output).
//!
//! The npz files' own bytes are not compared here: the golden digests
//! (`golden.rs`) hold tendon.npz's to the byte, its deflate included.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::path::{Path, PathBuf};
use std::process::Command;

use involve_scene::json::{DumpOptions, Json, dumps, loads};

/// summary.md with what a run cannot repeat masked.
fn masked(p: &Path) -> String {
    let t = std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    t.lines()
        .map(|l| {
            if l.starts_with("- scene: ") {
                "- scene: *".to_string()
            } else if l.starts_with("- wall time ") {
                "- wall time *".to_string()
            } else if let (true, Some(i)) = (l.starts_with("- route checks: "), l.find(" (")) {
                format!("{} (* CPU)", &l[..i])
            } else {
                l.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The npz's members: name -> (dtype, shape, bytes); a `meta` member as
/// its JSON with `scene` and `involve` removed, written back.
fn members(p: &Path) -> Vec<(String, String, Vec<usize>, Vec<u8>)> {
    let mut z =
        involve_viewer::npz::Npz::open(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    let mut names = z.files();
    names.sort();
    names
        .into_iter()
        .map(|n| {
            let a = z
                .array(&n)
                .unwrap_or_else(|e| panic!("{}: {n}: {e}", p.display()));
            if n.trim_end_matches(".npy") == "meta" {
                let text = a
                    .to_str()
                    .unwrap_or_else(|| panic!("{}: meta is a string", p.display()));
                let Ok(Json::Object(mut kv)) = loads(&text) else {
                    panic!("{}: meta is a JSON object", p.display())
                };
                kv.retain(|(k, _)| k != "scene" && k != "involve");
                let text = dumps(&Json::Object(kv), &DumpOptions::scene());
                return (n, "meta".to_string(), Vec::new(), text.into_bytes());
            }
            (n, a.dtype.name(), a.shape, a.data)
        })
        .collect()
}

/// The trajectory meta's `"involve"`: the version of the program that
/// wrote the file.
fn stamp(p: &Path) -> String {
    let mut z =
        involve_viewer::npz::Npz::open(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    let a = z
        .array("meta")
        .unwrap_or_else(|e| panic!("{}: meta: {e}", p.display()));
    let text = a
        .to_str()
        .unwrap_or_else(|| panic!("{}: meta is a string", p.display()));
    let m = loads(&text).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    m.get("involve")
        .and_then(Json::as_str)
        .unwrap_or_else(|| panic!("{}: no \"involve\" in the meta", p.display()))
        .to_string()
}

fn runs() -> Vec<PathBuf> {
    let mut out = Vec::new();
    for set in ["T1", "T2"] {
        let dir = involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join(set);
        for e in std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
            let p = e.expect("a folder entry").path();
            if p.join("scene.json").is_file() {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

#[test]
fn the_smoke_runs_are_the_references_bits() {
    let runs = runs();
    let names: Vec<String> = runs
        .iter()
        .map(|r| r.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        names,
        [
            "capstan_180_mu0.3_x1.01",
            "drum_p1.2mm",
            "faults",
            "hang_down",
            // rung E.5 (1.6.0): the spring's run, docs/examples/10-spring's
            // scene (a written-form copy until rung AN.3, the example since)
            "spring",
            "stop",
            "r4_broken",
            "r4_stroke"
        ],
        "the smoke subset is the eight runs tests/golden/smoke/README.md lists"
    );
    for r in &runs {
        let name = r.file_name().unwrap().to_string_lossy().into_owned();
        let out = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), &format!("smoke-{name}"));
        let o = Command::new(env!("CARGO_BIN_EXE_involve"))
            .arg("run")
            .arg(r.join("scene.json"))
            .arg("--out")
            .arg(&out)
            .output()
            .expect("the binary runs");
        assert!(
            o.status.success(),
            "{name}: {}\n{}",
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
        );
        let ev = |d: &Path| {
            std::fs::read(d.join("events.csv")).unwrap_or_else(|e| panic!("{name}: {e}"))
        };
        assert!(
            ev(&out) == ev(r),
            "{name}: events.csv differs from the reference's"
        );
        assert_eq!(
            masked(&out.join("summary.md")),
            masked(&r.join("summary.md")),
            "{name}: summary.md"
        );
        for f in ["tendon.npz", "trajectory.npz"] {
            let (got, want) = (members(&out.join(f)), members(&r.join(f)));
            let gn: Vec<&String> = got.iter().map(|m| &m.0).collect();
            let wn: Vec<&String> = want.iter().map(|m| &m.0).collect();
            assert_eq!(gn, wn, "{name}: {f}'s members");
            for (g, w) in got.iter().zip(&want) {
                assert!(g == w, "{name}: {f}: {} differs from the reference's", g.0);
            }
        }
        // the one field the comparison above sets aside that this binary
        // writes: the meta's stamp is its own version (rung V.9: 1.0.0; rung N.7: 1.1.0)
        assert_eq!(
            stamp(&out.join("trajectory.npz")),
            env!("CARGO_PKG_VERSION"),
            "{name}: the trajectory's \"involve\""
        );
        if name == "r4_broken" {
            let text = String::from_utf8(ev(&out)).expect("UTF-8");
            assert!(
                text.contains(",route_through_body,BD_0/C,"),
                "{name}: {text}"
            );
        }
        let _ = std::fs::remove_dir_all(&out);
        println!("{name}: events.csv, summary.md and every npz array the reference's");
    }
}

/// What two runs of one scene cannot share when one ran from a folder and
/// one from its `.iscene` (rung V.1): the scene's file, which the summary
/// names in its title and its `- scene:` line, and the npz metadata in its
/// `scene` field.  Everything else is compared to the byte.
fn masked_title(p: &Path) -> String {
    masked(p)
        .lines()
        .map(|l| {
            if l.starts_with("# Involve ") {
                "# Involve *"
            } else {
                l
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The npz's members, the metadata's `scene` aside (its `involve` kept:
/// both runs are this binary's).
fn members_but_scene(p: &Path) -> Vec<(String, Vec<u8>)> {
    let mut z =
        involve_viewer::npz::Npz::open(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    let mut names = z.files();
    names.sort();
    names
        .into_iter()
        .map(|n| {
            let a = z
                .array(&n)
                .unwrap_or_else(|e| panic!("{}: {n}: {e}", p.display()));
            if n == "meta" {
                let Ok(Json::Object(mut kv)) = loads(&a.to_str().expect("meta")) else {
                    panic!("meta")
                };
                kv.retain(|(k, _)| k != "scene");
                return (
                    n,
                    dumps(&Json::Object(kv), &DumpOptions::scene()).into_bytes(),
                );
            }
            let mut b = format!("{} {:?} ", a.dtype.name(), a.shape).into_bytes();
            b.extend(a.data);
            (n, b)
        })
        .collect()
}

/// Rung V.1: each smoke run packed into an `.iscene` and run from it
/// (`involve run x.iscene`, which writes `x.isim` beside it) gives the
/// outputs the folder run gives - `events.csv` to the byte, every npz
/// member the same array (the metadata's `scene` path aside), summary.md
/// the same but for the scene's name and the times - and so the
/// reference's bits.
#[test]
fn the_smoke_runs_from_their_iscene_are_the_folder_runs() {
    let bin = env!("CARGO_BIN_EXE_involve");
    for r in &runs() {
        let name = r.file_name().unwrap().to_string_lossy().into_owned();
        let d =
            involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), &format!("smoke-iscene-{name}"));
        let folder = d.join("folder");
        let o = Command::new(bin)
            .arg("run")
            .arg(r.join("scene.json"))
            .arg("--out")
            .arg(&folder)
            .output()
            .unwrap();
        assert!(
            o.status.success(),
            "{name}: {}",
            String::from_utf8_lossy(&o.stderr)
        );
        let iscene = d.join(format!("{name}.iscene"));
        let o = Command::new(bin)
            .arg("pack")
            .arg(r)
            .arg("-o")
            .arg(&iscene)
            .output()
            .unwrap();
        assert!(
            o.status.success(),
            "{name}: {}",
            String::from_utf8_lossy(&o.stderr)
        );
        let o = Command::new(bin).arg("run").arg(&iscene).output().unwrap();
        assert!(
            o.status.success(),
            "{name}: {}",
            String::from_utf8_lossy(&o.stderr)
        );
        let isim = d.join(format!("{name}.isim"));
        assert!(
            String::from_utf8_lossy(&o.stdout).contains(&format!("-> {}", isim.display())),
            "{name}"
        );
        let unpacked = d.join("unpacked");
        let o = Command::new(bin)
            .arg("unpack")
            .arg(&isim)
            .arg("-o")
            .arg(&unpacked)
            .output()
            .unwrap();
        assert!(
            o.status.success(),
            "{name}: {}",
            String::from_utf8_lossy(&o.stderr)
        );
        // the .isim carries the .iscene's scene and meshes unchanged
        let c = involve_container::Container::open(&iscene).unwrap();
        for m in c.members().iter().skip(1) {
            assert!(
                std::fs::read(unpacked.join(m)).unwrap() == c.read(m).unwrap(),
                "{name}: {m}"
            );
        }
        let read =
            |p: PathBuf| std::fs::read(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
        assert!(
            read(unpacked.join("events.csv")) == read(folder.join("events.csv")),
            "{name}: events.csv"
        );
        assert_eq!(
            masked_title(&unpacked.join("summary.md")),
            masked_title(&folder.join("summary.md")),
            "{name}: summary.md"
        );
        let summary = std::fs::read_to_string(unpacked.join("summary.md")).unwrap();
        assert!(
            summary.starts_with(&format!("# Involve tendon run: {name}.iscene\n")),
            "{name}: {summary}"
        );
        for f in ["tendon.npz", "trajectory.npz"] {
            assert!(
                members_but_scene(&unpacked.join(f)) == members_but_scene(&folder.join(f)),
                "{name}: {f} from the .iscene differs from the folder run's"
            );
            // and the reference's, as the folder run's are
            let (got, want) = (members(&unpacked.join(f)), members(&r.join(f)));
            assert!(
                got == want,
                "{name}: {f} from the .iscene is not the reference's"
            );
        }
        let _ = std::fs::remove_dir_all(&d);
        println!("{name}: the .iscene's run is the folder run's");
    }
}

/// Rung E.5 (1.6.0): every text that states the smoke set's size in words
/// states the number of runs on the disk. E.5's spring run made eight where
/// seven had stood since V.8, and one sentence (README.md's fast tier) kept
/// "seven" into a tagged release: a count in prose is a literal that goes
/// stale, so this test derives it from `runs()` and asks each sentence for it.
#[test]
fn every_text_that_counts_the_smoke_runs_counts_the_disk() {
    const WORDS: [&str; 13] = [
        "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
        "eleven", "twelve",
    ];
    let n = runs().len();
    let word = WORDS
        .get(n)
        .unwrap_or_else(|| panic!("{n} smoke runs: WORDS stops at {}", WORDS.len() - 1));
    // (file, the sentence with `{}` where the count stands)
    let sentences = [
        ("CONTRIBUTING.md", "`tests/golden/smoke/` ({} small runs"),
        ("CONTRIBUTING.md", "golden runs and the {} smoke runs"),
        ("tests/golden/smoke/README.md", "runs the same {} with"),
        ("tools/platform-check.sh", "smoke subset ({} runs"),
        ("crates/golden/src/main.rs", "the {} smoke runs"),
        (
            "crates/involve/tests/smoke.rs",
            "`tests/golden/smoke/README.md`): {} runs",
        ),
    ];
    let root = involve_testkit::repo_root();
    for (file, sentence) in sentences {
        let text =
            std::fs::read_to_string(root.join(file)).unwrap_or_else(|e| panic!("{file}: {e}"));
        let want = sentence.replace("{}", word);
        assert!(
            text.contains(&want),
            "{file} does not say \"{want}\": the smoke set is {n} runs on the disk"
        );
        println!("{file}: \"{want}\"");
    }
}
