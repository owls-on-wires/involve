//! The golden digests (GOAL.md, ground rule 1; the owner's ruling after
//! V.0): `tests/golden_digests.json` holds the binary's own sha256 of every
//! output file of the 58 golden runs (T1 34, T2 2, L5 22), and this test
//! runs all 58 and compares.  It is the gate's "no byte moved" check from
//! rung V.2 on; skipped in the fast tier (the scenes are in `reference/`).
//!
//! How the digests are made, so that they depend on nothing but the
//! binary's arithmetic:
//!
//! - every scene is run from the reference set's root with its relative
//!   path (`L5/cycle/scene.json`), so the scene path the npz meta and
//!   summary.md carry is the same wherever the set is: the path is taken
//!   out of the digest by making it a constant, and the npz digest is then
//!   the sha256 of the file itself, its deflate included;
//! - summary.md is digested with the two things a run cannot repeat masked:
//!   the wall time and the route checks' CPU seconds;
//! - the start checks run as the manifest says each run's do: every run
//!   plainly (`involve run`), the two runs the set holds as refusals with
//!   `--no-check` (GOAL.md, V.F ruling 3).
//!
//! `INVOLVE_GOLDEN_BIN` names another binary, `INVOLVE_GOLDEN_RUNNER` a
//! program to start it through (`qemu-aarch64`).
//!
//! `INVOLVE_GOLDEN_WRITE=1` writes the file instead of comparing (once, with
//! the release binary: `INVOLVE_GOLDEN_BIN=target/release/involve`); a
//! change to the file is a design decision with its record (GOAL.md, "The
//! golden set"), never a side effect.
//!
//! Reading a move (rung P.3, GOAL.md v1.5 item 6): level 5's stick-slip
//! sweeps (`L5/sweep_mu*`) are chaotic to their step's rounding: v1.4's
//! rung S.1 shifted their step ends by 1e-13 s and they moved 0.0136 rad
//! mid-run against a linear response of 4.6e-3 rad, back within 1.4e-4 rad
//! by the last frame, so a large mid-run move of those runs alone is the
//! mechanism's sensitivity, not by itself a solver change.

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

/// The four files a run writes, in the order the digests list them.
const FILES: [&str; 4] = ["events.csv", "summary.md", "tendon.npz", "trajectory.npz"];

/// `tests/golden_digests.json`.
fn digests_path() -> PathBuf {
    involve_testkit::repo_root().join("tests/golden_digests.json")
}

/// The binary under test: `INVOLVE_GOLDEN_BIN`, or the one Cargo built.
fn binary() -> PathBuf {
    std::env::var_os("INVOLVE_GOLDEN_BIN").map_or_else(
        || PathBuf::from(env!("CARGO_BIN_EXE_involve")),
        PathBuf::from,
    )
}

/// The version the golden digests' binary stamped into each
/// trajectory.npz's meta (`"involve"`).  From rung V.9 the binary is 1.0.0
/// (1.3.0 from rung S.4) and stamps its own; the test sets the stamp back with the hidden hook
/// `INVOLVE_TEST_WRITER_VERSION` (`involve_cli::runctl::writer_version`), so
/// the comparison still covers every byte of every file - the stamp is the
/// one field that names the program, not the physics.
const DIGESTS_WRITER_VERSION: &str = "0.2.0";

/// A command starting the binary, through `INVOLVE_GOLDEN_RUNNER` when it
/// is set (rung V.8: `qemu-aarch64` runs the arm64 binary here, which
/// matched 192 of the 232 files to the bit; another platform's binary is held to the
/// tolerances, `platform.rs`, and this test only says whether it is also
/// to the bit), with the stamp of [`DIGESTS_WRITER_VERSION`].
fn command() -> Command {
    let runner = std::env::var("INVOLVE_GOLDEN_RUNNER").unwrap_or_default();
    let mut words = runner.split_whitespace();
    let mut c = match words.next() {
        Some(first) => {
            let mut c = Command::new(first);
            c.args(words).arg(binary());
            c
        }
        None => Command::new(binary()),
    };
    c.env("INVOLVE_TEST_WRITER_VERSION", DIGESTS_WRITER_VERSION);
    c
}

/// summary.md with the wall time and the route checks' CPU masked.
fn masked_summary(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for l in text.split_inclusive('\n') {
        let (body, nl) = l.strip_suffix('\n').map_or((l, ""), |b| (b, "\n"));
        if body.starts_with("- wall time ") {
            out.push_str("- wall time *");
        } else if let (true, Some(i)) = (body.starts_with("- route checks: "), body.find(" (")) {
            out.push_str(&body[..i]);
            out.push_str(" (* CPU)");
        } else {
            out.push_str(body);
        }
        out.push_str(nl);
    }
    out
}

/// The digest of one output file, as the golden digests define it.
fn digest(dir: &Path, file: &str) -> String {
    let p = dir.join(file);
    let bytes = std::fs::read(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    if file == "summary.md" {
        let text = String::from_utf8(bytes).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
        return involve_testkit::sha256(masked_summary(&text).as_bytes());
    }
    involve_testkit::sha256(&bytes)
}

/// The golden runs: (`<set>/<run>`, whether its start checks are skipped),
/// from the reference manifest's T1, T2 and L5 sets.
fn golden_runs() -> Vec<(String, bool)> {
    let p = involve_testkit::manifest_path();
    let text = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    let m = loads(&text).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    let Some(Json::Object(sets)) = m.get("sets") else {
        panic!("{}: no sets", p.display())
    };
    let mut runs = Vec::new();
    for (set, v) in sets {
        if !["T1", "T2", "L5"].contains(&set.as_str()) {
            continue;
        }
        let Json::Object(rs) = v else {
            panic!("{}: sets.{set} is not an object", p.display())
        };
        for (run, r) in rs {
            let sc = r
                .get("start_checks")
                .and_then(Json::as_str)
                .unwrap_or_else(|| panic!("{run}: no start_checks"));
            runs.push((run.clone(), sc.starts_with("refused")));
        }
    }
    runs.sort();
    runs
}

/// Runs `runs` (relative scene folders under `root`) with `involve run
/// ... --jobs`, `extra` flags added, into folders under `out`; panics on a
/// status other than 0.
fn run_all(root: &Path, runs: &[&str], extra: &[&str], out: &Path) {
    if runs.is_empty() {
        return;
    }
    let jobs = std::thread::available_parallelism()
        .map_or(4, std::num::NonZero::get)
        .min(8)
        .to_string();
    let scenes: Vec<String> = runs.iter().map(|r| format!("{r}/scene.json")).collect();
    let o = command()
        .current_dir(root)
        .arg("run")
        .args(&scenes)
        .args(extra)
        .args([
            "--out",
            out.to_str().expect("a UTF-8 scratch path"),
            "--jobs",
            &jobs,
        ])
        .output()
        .expect("the binary runs");
    assert_eq!(
        o.status.code(),
        Some(0),
        "involve run {extra:?}: {}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
}

/// The binary's commit, from `involve version`'s second line: the commit
/// the digests are written at, `-dirty` after it when the binary's sources
/// differed from it (rung S.2, S.1's verifier's fault 4: written with the
/// change they record, before its commit, they named the commit before as
/// if it held it).
fn binary_commit() -> String {
    let o = command().arg("version").output().expect("the binary runs");
    let text = String::from_utf8_lossy(&o.stdout).into_owned();
    text.lines()
        .find_map(|l| l.strip_prefix("commit "))
        .unwrap_or("unknown")
        .to_string()
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one test, its checks in the order its derivation makes them"
)]
fn the_golden_runs_are_the_golden_digests() {
    let Some(root) = involve_testkit::reference("the golden digests") else {
        return;
    };
    let runs = golden_runs();
    assert_eq!(
        runs.len(),
        58,
        "the golden set is 58 runs (T1 34, T2 2, L5 22)"
    );
    let out = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "golden");
    // one folder per set: the scenes are all `scene.json`, so each run
    // goes into its folder's name (`involve run`'s rule for shared stems)
    let t0 = std::time::Instant::now();
    for set in ["T1", "T2", "L5"] {
        let of = |skip: bool| -> Vec<&str> {
            runs.iter()
                .filter(|(r, s)| r.starts_with(&format!("{set}/")) && *s == skip)
                .map(|(r, _)| r.as_str())
                .collect()
        };
        run_all(&root, &of(false), &[], &out.join(set).join("checked"));
        run_all(
            &root,
            &of(true),
            &["--no-check"],
            &out.join(set).join("unchecked"),
        );
    }
    let wall = t0.elapsed().as_secs_f64();
    let mut have: Vec<(String, Json)> = Vec::new();
    for (run, skip) in &runs {
        let (set, name) = run.split_once('/').expect("<set>/<run>");
        let dir = out
            .join(set)
            .join(if *skip { "unchecked" } else { "checked" })
            .join(name);
        let files: Vec<(String, Json)> = FILES
            .iter()
            .map(|f| ((*f).to_string(), Json::Str(digest(&dir, f))))
            .collect();
        let command = format!(
            "involve run {run}/scene.json --out DIR{}",
            if *skip { " --no-check" } else { "" }
        );
        have.push((
            run.clone(),
            Json::Object(vec![
                ("command".into(), Json::Str(command)),
                ("files".into(), Json::Object(files)),
            ]),
        ));
    }
    let path = digests_path();
    if std::env::var_os("INVOLVE_GOLDEN_WRITE").is_some() {
        let doc = Json::Object(vec![
            (
                "what".into(),
                Json::Str(
                    "Involve's golden digests (GOAL.md, ground rule 1; the owner's ruling after V.0): the binary's \
                     sha256 of every output file of the 58 golden runs, each scene run from the reference set's \
                     root by its relative path (so the scene path in the npz meta and summary.md is a constant), \
                     summary.md with its wall time and route-check CPU masked. crates/involve/tests/golden.rs \
                     runs them and compares."
                        .into(),
                ),
            ),
            ("binary_commit".into(), Json::Str(binary_commit())),
            ("runs".into(), Json::Object(have)),
        ]);
        let text = dumps(&doc, &DumpOptions::scene()) + "\n";
        std::fs::write(&path, text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        println!("wrote {} ({wall:.1} s of runs)", path.display());
        let _ = std::fs::remove_dir_all(&out);
        return;
    }
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let want = loads(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let Some(Json::Object(want_runs)) = want.get("runs") else {
        panic!("{}: no runs", path.display())
    };
    let names = |v: &[(String, Json)]| v.iter().map(|(k, _)| k.clone()).collect::<Vec<_>>();
    assert_eq!(names(want_runs), names(&have), "the golden runs");
    let mut moved = Vec::new();
    for ((run, w), (_, h)) in want_runs.iter().zip(&have) {
        for f in FILES {
            let wd = w.get("files").and_then(|x| x.get(f)).and_then(Json::as_str);
            let hd = h.get("files").and_then(|x| x.get(f)).and_then(Json::as_str);
            if wd != hd {
                moved.push(format!("{run}/{f}: {wd:?} -> {hd:?}"));
            }
        }
        assert_eq!(w.get("command"), h.get("command"), "{run}: the command");
    }
    println!(
        "golden: {} runs, {} files, {wall:.1} s of runs, {} moved",
        have.len(),
        have.len() * 4,
        moved.len()
    );
    assert!(
        moved.is_empty(),
        "{} golden files moved (GOAL.md, ground rule 1):\n{}",
        moved.len(),
        moved.join("\n")
    );
    let _ = std::fs::remove_dir_all(&out);
}
