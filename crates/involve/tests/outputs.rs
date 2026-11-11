//! Rung R.5's outputs as the binary writes them, against the frozen
//! reference set (`reference/`, through `involve-testkit`; skipped in the
//! fast tier):
//!
//! - T.1's faults scene (every route and load monitor fires on it):
//!   events.csv equal to the byte, summary.md equal but for the lines a run
//!   cannot repeat (the scene's path, the wall time, the CPU seconds);
//! - every start-check refusal the set holds (since rung V.F of GOAL.md the
//!   two L5 `lock_shim` runs, `guide_off_mesh`): `involve check --out` and
//!   `involve run` exit 2 and write the reference's check/events.csv to the
//!   byte, summary.md equal but for the scene's path;
//! - rung V.F: every other scene's start checks pass, as the manifest says
//!   (the mk2 and r4 scenes with one `guide_uncovered` warning), and a run
//!   without --no-check writes the bytes of one with it;
//! - determinism: the same run twice gives the same four files to the byte
//!   (summary.md as above).
//!
//! The arrays of trajectory.npz and tendon.npz against the reference's
//! are held to the bit by `smoke.rs` (the committed subset) and the level
//! T and level 5 tests (`level_t.rs`, `level_5.rs`).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::path::{Path, PathBuf};
use std::process::Command;

use involve_scene::json::{Json, loads};

fn reference_root() -> Option<PathBuf> {
    involve_testkit::reference("the R.5 / V.F output checks")
}

/// A fresh, empty folder for one test's outputs.
fn scratch(name: &str) -> PathBuf {
    involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), &format!("r5-{name}"))
}

/// `involve <args>`: its exit status and stdout.
fn involve(args: &[&str]) -> (i32, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_involve"))
        .args(args)
        .output()
        .expect("the binary runs");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).into_owned(),
    )
}

/// summary.md with what a run cannot repeat masked: the scene's path (its
/// folder differs), the wall time, and the CPU seconds of the route checks.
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

fn bytes(p: &Path) -> Vec<u8> {
    std::fs::read(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

#[test]
fn faults_events_and_summary_equal_the_reference() {
    let Some(root) = reference_root() else { return };
    let r = root.join("T1/faults");
    let out = scratch("faults");
    let (code, stdout) = involve(&[
        "run",
        r.join("scene.json").to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(code, 0, "{stdout}");
    assert_eq!(
        String::from_utf8(bytes(&out.join("events.csv"))).unwrap(),
        String::from_utf8(bytes(&r.join("events.csv"))).unwrap(),
        "events.csv"
    );
    assert_eq!(
        masked(&out.join("summary.md")),
        masked(&r.join("summary.md")),
        "summary.md"
    );
    for f in ["trajectory.npz", "tendon.npz"] {
        assert!(out.join(f).is_file(), "{f} written");
    }
    let _ = std::fs::remove_dir_all(&out);
}

/// The reference manifest (`tests/reference_manifest.json`, committed):
/// its `sets` say how each run was made and what its start checks give
/// (rung V.F's bookkeeping).
fn manifest() -> Json {
    let p = involve_testkit::manifest_path();
    let t = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    loads(&t).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// Every run of the T1, T2 and L5 sets with what the manifest says its
/// start checks give (`passed ...` or `refused: check/events.csv ...`),
/// and V's runs that are copies of one of them, with that run's.
fn start_check_verdicts() -> Vec<(String, String)> {
    let m = manifest();
    let Some(Json::Object(sets)) = m.get("sets") else {
        panic!("the manifest has no sets")
    };
    let mut out: Vec<(String, String)> = Vec::new();
    for (set, runs) in sets {
        let Json::Object(runs) = runs else { continue };
        for (run, v) in runs {
            if let Some(sc) = v.get("start_checks").and_then(Json::as_str) {
                out.push((run.clone(), sc.to_string()));
            } else if set == "V"
                && let Some(from) = v.get("copied_from").and_then(Json::as_str)
                && let Some(sc) = runs_start_checks(sets, from)
            {
                out.push((run.clone(), sc));
            }
        }
    }
    out.sort();
    out
}

/// The `start_checks` of run `name` (`<set>/<run>`) in the manifest's sets.
fn runs_start_checks(sets: &[(String, Json)], name: &str) -> Option<String> {
    let set = name.split('/').next()?;
    let runs = sets.iter().find(|(s, _)| s == set)?.1.get(name)?;
    runs.get("start_checks")
        .and_then(Json::as_str)
        .map(str::to_string)
}

/// The start-check refusals the set holds (rung V.F: the two `lock_shim`
/// runs of L5, whose exporter moves the `collar_top` guides 0.08 - 0.19 mm off
/// their meshes - refused by construction, the owner's ruling of
/// 2026-11-11 - their runs made with --no-check): `involve check --out`
/// and `involve run` without --no-check exit 2 and write the reference's
/// check/events.csv to the byte, summary.md equal but for the scene's path.
/// Before V.F the set held 25 refusals (every mk2 and r4 scene, Python's
/// rule against the declared deflection); the 20 other L5 runs now pass
/// ([`start_checks_pass_where_the_manifest_says`]).
#[test]
fn refusals_equal_the_reference() {
    let Some(root) = reference_root() else { return };
    let refused: Vec<String> = start_check_verdicts()
        .into_iter()
        .filter(|(_, sc)| sc.starts_with("refused"))
        .map(|(r, _)| r)
        .collect();
    assert_eq!(
        refused,
        ["L5/push_lock_shim", "L5/stroke_lock_shim"],
        "the refusals the set holds"
    );
    for name in &refused {
        let r = root.join(name);
        let tag = name.replace('/', "_");
        let scene = r.join("scene.json");
        let want_ev = String::from_utf8(bytes(&r.join("check/events.csv"))).unwrap();
        let want_md = masked(&r.join("check/summary.md"));
        assert!(
            want_ev
                .lines()
                .skip(1)
                .all(|l| l.contains(",guide_off_mesh,")),
            "{name}: {want_ev}"
        );
        // `involve check --out`, then `involve run` without --no-check: the same refusal
        let out = scratch(&format!("check-{tag}"));
        let (code, _) = involve(&[
            "check",
            scene.to_str().unwrap(),
            "--out",
            out.to_str().unwrap(),
        ]);
        assert_eq!(code, 2, "{name}: involve check refuses");
        assert_eq!(
            String::from_utf8(bytes(&out.join("events.csv"))).unwrap(),
            want_ev,
            "{name}: check events.csv"
        );
        assert_eq!(
            masked(&out.join("summary.md")),
            want_md,
            "{name}: check summary.md"
        );
        let run = scratch(&format!("run-{tag}"));
        let (code, _) = involve(&[
            "run",
            scene.to_str().unwrap(),
            "--out",
            run.to_str().unwrap(),
        ]);
        assert_eq!(code, 2, "{name}: involve run refuses to start");
        assert_eq!(
            bytes(&run.join("events.csv")),
            bytes(&out.join("events.csv")),
            "{name}: run's refusal"
        );
        assert!(
            !run.join("trajectory.npz").exists(),
            "{name}: a refused run writes no trajectory"
        );
        let _ = std::fs::remove_dir_all(&out);
        let _ = std::fs::remove_dir_all(&run);
    }
    println!("{} refusals equal the reference's", refused.len());
}

/// `involve check` (stdout, stderr and status) on a scene.
fn check(scene: &Path) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_involve"))
        .arg("check")
        .arg(scene)
        .output()
        .expect("the binary runs");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

/// Rung V.F: every scene of the set whose start checks the manifest says
/// pass does pass (`involve check` exit 0), the 20 mk2 L5 runs and r4's two
/// T2 runs among them, which Python's rule refused.  Each of those (and
/// each refused `lock_shim` run) warns exactly once, `guide_uncovered` on
/// A's full-turn `top` face: six arcs (the part's three notches under it
/// and its three cord holes), under a quarter of the patch.
#[test]
fn start_checks_pass_where_the_manifest_says() {
    let Some(root) = reference_root() else { return };
    let verdicts = start_check_verdicts();
    let (mut passed, mut warned) = (0, 0);
    for (name, sc) in &verdicts {
        let scene = root.join(name).join("scene.json");
        let (code, stdout, stderr) = check(&scene);
        let warns: Vec<&str> = stderr.lines().filter(|l| l.starts_with("WARN ")).collect();
        if sc.starts_with("passed") {
            assert_eq!(code, 0, "{name}: the start checks pass\n{stderr}");
            assert!(stdout.contains("the start checks pass"), "{name}: {stdout}");
            passed += 1;
        } else {
            assert_eq!(code, 2, "{name}: refused\n{stderr}");
        }
        if !sc.contains("Involve rung V.F") {
            assert!(warns.is_empty(), "{name}: no warning: {warns:?}");
            continue;
        }
        assert_eq!(warns.len(), 1, "{name}: one warning\n{stderr}");
        let w = warns[0];
        assert!(
            w.starts_with("WARN guide_uncovered: None / A: guide=6 name=top kind=face "),
            "{name}: {w}"
        );
        let at = w.find("where=").expect("where") + 6;
        let arcs = &w[at..w.find(" (").expect("the share")];
        assert_eq!(arcs.split(", ").count(), 6, "{name}: six arcs: {arcs}");
        let share: f64 = w[w.find(" (").unwrap() + 2..]
            .split(' ')
            .next()
            .unwrap()
            .parse()
            .unwrap();
        assert!(share < 25.0, "{name}: {share} % uncovered");
        warned += 1;
    }
    assert!(passed >= 56, "{passed} runs pass");
    println!(
        "{} runs: {passed} pass their start checks, {warned} with A's top warned",
        verdicts.len()
    );
}

/// npz members as arrays: (name, dtype, shape, data).
fn arrays(p: &Path) -> Vec<(String, String, Vec<usize>, Vec<u8>)> {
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
            (n, a.dtype.name(), a.shape, a.data)
        })
        .collect()
}

/// Rung V.F: runs that Python's rule refused now start without
/// `--no-check`, and passing the checks moves no byte: r4's broken route
/// (`T2/r4_broken`: its start checks pass, A's top warned, and the run
/// reports its `route_through_body` as before), r4's stroke and two mk2 L5
/// runs.  Each writes the bytes the same binary writes with --no-check,
/// events.csv is the reference's to the byte, and every tendon.npz and
/// trajectory.npz array (dtype, shape, data; the metadata's version and
/// paths aside) is the reference's - these four runs are the Python
/// reference to the bit (RUST-GOAL.md, R.6).  The other L5 runs are held
/// by the rung's sweep against R.8's digests (GOAL.md's record).
#[test]
fn checked_runs_are_the_unchecked_bytes() {
    let Some(root) = reference_root() else { return };
    for name in ["T2/r4_broken", "T2/r4_stroke", "L5/push_mu0", "L5/stroke"] {
        let r = root.join(name);
        let scene = r.join("scene.json");
        let tag = name.replace('/', "_");
        let (with, without) = (
            scratch(&format!("checked-{tag}")),
            scratch(&format!("unchecked-{tag}")),
        );
        let (code, stdout) = involve(&[
            "run",
            scene.to_str().unwrap(),
            "--out",
            with.to_str().unwrap(),
        ]);
        assert_eq!(code, 0, "{name}: runs without --no-check: {stdout}");
        let (code, stdout) = involve(&[
            "run",
            scene.to_str().unwrap(),
            "--out",
            without.to_str().unwrap(),
            "--no-check",
        ]);
        assert_eq!(code, 0, "{name}: {stdout}");
        for f in ["trajectory.npz", "tendon.npz", "events.csv"] {
            assert!(
                bytes(&with.join(f)) == bytes(&without.join(f)),
                "{name}: {f} moved by the checks"
            );
        }
        assert_eq!(
            masked(&with.join("summary.md")),
            masked(&without.join("summary.md")),
            "{name}: summary.md"
        );
        assert_eq!(
            bytes(&with.join("events.csv")),
            bytes(&r.join("events.csv")),
            "{name}: events.csv"
        );
        for f in ["trajectory.npz", "tendon.npz"] {
            let (got, want) = (arrays(&with.join(f)), arrays(&r.join(f)));
            assert_eq!(got.len(), want.len(), "{name}: {f} members");
            for (g, w) in got.iter().zip(&want) {
                if g.0 == "meta" || g.0 == "meta.npy" {
                    continue;
                }
                assert!(g == w, "{name}: {f} {} differs from the reference", g.0);
            }
        }
        if name == "T2/r4_broken" {
            let ev = String::from_utf8(bytes(&with.join("events.csv"))).unwrap();
            assert!(ev.contains(",route_through_body,BD_0/C,"), "{name}: {ev}");
        }
        let _ = std::fs::remove_dir_all(&with);
        let _ = std::fs::remove_dir_all(&without);
    }
}

#[test]
fn a_run_repeats_to_the_byte() {
    let Some(root) = reference_root() else { return };
    for name in ["faults", "drum_p1.2mm"] {
        let scene = root.join("T1").join(name).join("scene.json");
        let dirs: Vec<PathBuf> = (0..2)
            .map(|i| scratch(&format!("repeat-{name}-{i}")))
            .collect();
        for d in &dirs {
            let (code, stdout) =
                involve(&["run", scene.to_str().unwrap(), "--out", d.to_str().unwrap()]);
            assert_eq!(code, 0, "{name}: {stdout}");
        }
        for f in ["trajectory.npz", "tendon.npz", "events.csv"] {
            assert!(
                bytes(&dirs[0].join(f)) == bytes(&dirs[1].join(f)),
                "{name}: {f} differs run to run"
            );
        }
        assert_eq!(
            masked(&dirs[0].join("summary.md")),
            masked(&dirs[1].join("summary.md")),
            "{name}: summary.md"
        );
        for d in &dirs {
            let _ = std::fs::remove_dir_all(d);
        }
    }
}

/// Rung R.8: several runs side by side (`involve run a b ... --jobs N`, one
/// run per thread) write the very bytes each writes alone - the
/// "parallel == serial bit for bit" RUST-GOAL.md's ground rule 5 asks of
/// parallelism across runs.  Six T.1 scenes on three threads, so threads
/// are shared and runs finish out of order.
#[test]
fn side_by_side_runs_are_the_lone_runs_bytes() {
    let Some(root) = reference_root() else { return };
    let names = [
        "faults",
        "drum_p1.2mm",
        "tackle_mu0.2",
        "work",
        "capstan_540_mu0.3_x1.01",
        "step_work_x0.5",
    ];
    let scenes: Vec<String> = names
        .iter()
        .map(|n| {
            root.join("T1")
                .join(n)
                .join("scene.json")
                .to_str()
                .unwrap()
                .to_string()
        })
        .collect();
    let together = scratch("together");
    let mut args = vec!["run"];
    args.extend(scenes.iter().map(std::string::String::as_str));
    args.extend(["--out", together.to_str().unwrap(), "--jobs", "3"]);
    let (code, stdout) = involve(&args);
    assert_eq!(code, 0, "{stdout}");
    // what each run prints, in the order the scenes were given
    let order: Vec<usize> = names
        .iter()
        .map(|n| stdout.find(&format!("/{n}/trajectory.npz")).unwrap())
        .collect();
    assert!(order.windows(2).all(|w| w[0] < w[1]), "{stdout}");
    for (name, scene) in names.iter().zip(&scenes) {
        let alone = scratch(&format!("alone-{name}"));
        let (code, out) = involve(&["run", scene, "--out", alone.to_str().unwrap()]);
        assert_eq!(code, 0, "{name}: {out}");
        let side = together.join(name);
        for f in ["trajectory.npz", "tendon.npz", "events.csv"] {
            assert!(
                bytes(&alone.join(f)) == bytes(&side.join(f)),
                "{name}: {f} differs side by side"
            );
        }
        assert_eq!(
            masked(&alone.join("summary.md")),
            masked(&side.join("summary.md")),
            "{name}: summary.md"
        );
        let _ = std::fs::remove_dir_all(&alone);
    }
    let _ = std::fs::remove_dir_all(&together);
}

/// `scene` (an L5 reference scene) written into `dir` with its meshes named
/// by absolute path and `edit` applied to body `body`'s guide `guide`.
fn edited_scene(
    scene: &Path,
    dir: &Path,
    body: &str,
    guide: usize,
    edit: impl Fn(&mut Json),
) -> PathBuf {
    let mut d = loads(&std::fs::read_to_string(scene).unwrap()).unwrap();
    let base = scene.parent().unwrap();
    let Json::Object(top) = &mut d else {
        panic!("a scene")
    };
    let Some((_, Json::Array(bodies))) = top.iter_mut().find(|(k, _)| k == "bodies") else {
        panic!("bodies")
    };
    for b in bodies.iter_mut() {
        let Json::Object(kv) = b else { continue };
        let is = kv
            .iter()
            .any(|(k, v)| k == "name" && v.as_str() == Some(body));
        for (k, v) in kv.iter_mut() {
            if k == "mesh"
                && let Json::Str(m) = v
            {
                *m = base
                    .join(&*m)
                    .canonicalize()
                    .unwrap()
                    .to_string_lossy()
                    .into_owned();
            }
            if k == "guides" && is {
                let Json::Array(gs) = v else { panic!("guides") };
                edit(&mut gs[guide]);
            }
        }
    }
    let p = dir.join("scene.json");
    std::fs::write(
        &p,
        involve_scene::json::dumps(&d, &involve_scene::json::DumpOptions::scene()),
    )
    .unwrap();
    p
}

/// Rung V.F: a guide moved 0.1 mm off its mesh is refused, on the coarse
/// `t` meshes the L5 scenes reference (D ~ 8 um there, so the tolerance is
/// ~17 um, still far under 0.1 mm): A's first `land_bottom` face (normal
/// -z, an arc of the annulus under A's lands) moved along its normal out
/// of the part and into it, from L5/stroke.  The unedited copy passes, so
/// the refusal is the move's.  The face's inner ring lies where the land
/// meets its bore's wall, so it stays on the mesh when the face moves along
/// its normal: a third of the samples are on, and the coverage rule (3/4)
/// is what refuses it.  (The fine meshes' case, D the declared
/// 0.5 um, is `involve-monitors`' deflection test and the rung's record.)
#[test]
fn a_guide_moved_off_its_mesh_is_refused() {
    let Some(root) = reference_root() else { return };
    let scene = root.join("L5/stroke/scene.json");
    for (what, dz) in [("unmoved", 0.0), ("out", -1e-4), ("in", 1e-4)] {
        let dir = scratch(&format!("moved-{what}"));
        let p = edited_scene(&scene, &dir, "A", 0, |g| {
            let Json::Object(kv) = g else {
                panic!("a guide")
            };
            assert!(
                kv.iter()
                    .any(|(k, v)| k == "name" && v.as_str() == Some("land_bottom"))
            );
            let Some((_, Json::Array(pt))) = kv.iter_mut().find(|(k, _)| k == "point") else {
                panic!("point")
            };
            let Json::Float(z) = &mut pt[2] else {
                panic!("z")
            };
            *z += dz;
        });
        let (code, _, stderr) = check(&p);
        let off: Vec<&str> = stderr
            .lines()
            .filter(|l| l.starts_with("guide_off_mesh: "))
            .collect();
        println!("{what}: exit {code}, {off:?}");
        if dz == 0.0 {
            assert_eq!(code, 0, "{what}: {stderr}");
        } else {
            assert_eq!(
                code, 2,
                "{what}: a guide 0.1 mm off its mesh is refused\n{stderr}"
            );
            assert_eq!(off.len(), 1, "{what}: {stderr}");
            assert!(
                off[0].starts_with("guide_off_mesh: None / A: guide=0 name=land_bottom kind=face "),
                "{}",
                off[0]
            );
            // the face's inner ring lies on the bore wall it meets, moved or not, so a few
            // samples stay on the mesh: the move is refused by coverage (under 3/4 on)
            let field = |k: &str| -> usize {
                let at = off[0].find(&format!(" {k}=")).expect(k) + k.len() + 2;
                off[0][at..].split(' ').next().unwrap().parse().unwrap()
            };
            assert!(
                4 * field("samples_on") < 3 * field("samples"),
                "{what}: too few samples on: {}",
                off[0]
            );
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
