//! The tendon settings' `strict` in a run (rung AI.3, 1.24.0's item 4, the
//! decision "`strict` restores the stop"): the rigid verdict.
//!
//! - `soft_cup` (#21's cup, whose run the regularized fallback finishes)
//!   stops under `strict`, exit 1, the message naming the setting and the
//!   fallback it did not try, at the step whose rigid solve and rescue fail;
//! - with `strict` false it runs as the ladder case does;
//! - a scene that never needs the fallback runs the same to the byte with
//!   `strict` on as with it left out (the setting gates the fallback only,
//!   never the rigid attempt).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::path::{Path, PathBuf};
use std::process::Output;

use involve_scene::json::{self, DumpOptions, Json};

/// The ladder case the fallback finishes (rung AI.2).
const CUP: &str = "tests/cases/soft_cup";
/// A ladder case no step of which needs the fallback (`regularized.rs` holds
/// every such case to none): the counterweight lid.
const LID: &str = "tests/cases/counterweight_lid";

/// `dir`'s scene with `strict` given as `value` (JSON text) in its solver
/// settings (`solver`, version 19's place for the old tendon settings), or
/// as written where `value` is None, written to `to/scene.json` beside links
/// to `dir`'s other files (its meshes).
fn scene_with(dir: &Path, value: Option<&str>, to: &Path) -> PathBuf {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let name = e.file_name();
        if name != "scene.json" && name != "flags" {
            std::os::unix::fs::symlink(e.path(), to.join(&name)).unwrap();
        }
    }
    let mut d = json::loads(&std::fs::read_to_string(dir.join("scene.json")).unwrap()).unwrap();
    if let Some(v) = value {
        let Json::Object(top) = &mut d else {
            panic!("an object")
        };
        // version 19's `solver` (rung AN.6: the old `tendons.settings`), at the
        // top level, added where the scene leaves it out
        if !top.iter().any(|(k, _)| k == "solver") {
            top.push(("solver".into(), Json::Object(Vec::new())));
        }
        let Some((_, Json::Object(s))) = top.iter_mut().find(|(k, _)| k == "solver") else {
            panic!("{}: solver", dir.display())
        };
        s.push(("strict".into(), json::loads(v).unwrap()));
    }
    let p = to.join("scene.json");
    std::fs::write(&p, json::dumps(&d, &DumpOptions::scene())).unwrap();
    p
}

/// `involve run scene.json --out out` in `dir` (relative paths, so two
/// folders' runs write the same names into their outputs).
fn run_in(dir: &Path) -> Output {
    std::process::Command::new(env!("CARGO_BIN_EXE_involve"))
        .current_dir(dir)
        .args([
            "run",
            "scene.json",
            "--out",
            "out",
            "--no-pack",
            "--quiet",
            "--no-check",
        ])
        .output()
        .unwrap()
}

/// `soft_cup` under `strict` stops, exit 1, and the message names the
/// setting and the regularized fallback, after the rigid step's own words
/// ("the step does not converge"); with `strict` false the run finishes, as
/// the ladder case's does.
#[test]
fn the_cup_under_strict_stops_naming_the_setting_and_the_fallback() {
    let root = involve_testkit::repo_root();
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "strict-cup");
    let on = dir.join("on");
    scene_with(&root.join(CUP), Some("true"), &on);
    let o = run_in(&on);
    let e = String::from_utf8_lossy(&o.stderr);
    println!(
        "soft_cup, strict true: exit {:?}: {}",
        o.status.code(),
        e.trim_end()
    );
    assert_eq!(o.status.code(), Some(1), "{e}");
    for words in [
        "the step does not converge",
        "`strict`",
        "regularized fallback",
        "not tried",
    ] {
        assert!(e.contains(words), "the stop does not say {words:?}: {e}");
    }
    // docs/model.md ("The step") quotes the stop's words up to the setting, as the binary
    // writes them (the solver's `STRICT_STOP`)
    let from = e.find("the regularized fallback was not tried").unwrap();
    let quoted = &e[from..from + e[from..].find(" is true").unwrap()];
    let page = std::fs::read_to_string(root.join("docs/model.md"))
        .unwrap()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    assert!(
        page.contains(quoted),
        "docs/model.md does not quote {quoted:?}"
    );
    let off = dir.join("off");
    scene_with(&root.join(CUP), Some("false"), &off);
    let o = run_in(&off);
    let e = String::from_utf8_lossy(&o.stderr);
    println!("soft_cup, strict false: exit {:?}", o.status.code());
    assert_eq!(o.status.code(), Some(0), "{e}");
}

/// A scene that never needs the fallback runs the same to the byte with
/// `strict` on as with it left out: every output file but the scene's own
/// copy, whose version and settings differ.
#[test]
fn strict_moves_nothing_where_the_fallback_is_not_needed() {
    let root = involve_testkit::repo_root();
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "strict-lid");
    let (plain, on) = (dir.join("plain"), dir.join("on"));
    scene_with(&root.join(LID), None, &plain);
    scene_with(&root.join(LID), Some("true"), &on);
    for d in [&plain, &on] {
        let o = run_in(d);
        assert_eq!(
            o.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&o.stderr)
        );
    }
    let mut n = 0;
    for name in ["tendon.npz", "trajectory.npz", "events.json"] {
        let (a, b) = (plain.join("out").join(name), on.join("out").join(name));
        if !a.exists() {
            continue;
        }
        assert_eq!(
            std::fs::read(&a).unwrap(),
            std::fs::read(&b).unwrap(),
            "{name}: strict moved a run that never needs the fallback"
        );
        n += 1;
    }
    assert!(n >= 2, "{n} outputs compared");
    println!("{LID}: {n} outputs the same to the byte with strict on");
}
