//! Rung R.5's outputs as the binary writes them, against frozen outputs
//! (rung C.3: every frozen file the binary's own; the reference set holds
//! the scenes and the refusals' check/ files, `reference/`, through
//! `involve-testkit`, skipped in the fast tier):
//!
//! - T.1's faults scene (every route and load monitor fires on it):
//!   events.csv equal to the smoke subset's to the byte, summary.md equal
//!   but for the lines a run cannot repeat (the scene's path, the wall time,
//!   the CPU seconds);
//! - every start-check refusal the set holds (since rung V.F of 1.0.0 the
//!   two L5 `lock_shim` runs, `guide_off_mesh`): `involve check --out` and
//!   `involve run` exit 2 and write the reference's check/events.csv to the
//!   byte, summary.md equal but for the scene's path;
//! - rung V.F: every other scene's start checks pass, as the manifest says
//!   (the mk2 and r4 scenes with one `guide_uncovered` warning), and a run
//!   without --no-check writes the bytes of one with it, which are the
//!   golden digests';
//! - determinism: the same run twice gives the same four files to the byte
//!   (summary.md as above).
//! - rung F.6 (1.7.0), in the fast tier: every array tendon.npz holds (the
//!   output crate's `FIELDS`, `SPRING_FIELDS` and, since rung J.4,
//!   `TWIST_FIELDS`) is plotted by the viewer or listed with the reason it
//!   is not (`ui/src/plotted.ts`).
//! - rung K.6 (1.10.0), in the fast tier: a runner run's columns
//!   (`RUNNER_FIELDS`, named by `meta.runners`) are the K.0 §4 laws on the
//!   columns beside them, and a runner at its track's end is one
//!   `runner_end` event a spell.
//! - rung W.3 (1.13.0), in the fast tier: a pin run's column (`PIN_FIELDS`,
//!   `pin_force`, named by `meta.pins`) is the pin's reaction, in the plane
//!   normal to its axis and the crank-slider's at its dead centre.
//! - rung W.4 (1.13.0's item 5), in the fast tier: the reactions'
//!   components (`REACTION_FIELDS`: `pin_reaction` for a run with a pin,
//!   `slot_reaction` for one with a slot) after every earlier array, named
//!   by `meta.pins` and `meta.slots` with their normals, `pin_force` their
//!   sum along them; a loop run without a singular pose writes no
//!   `loop_singular`, and one driven through a change point writes one.
//! - rung X.5 (1.14.0's item 5), in the fast tier: a screw run's columns
//!   (`SCREW_FIELDS`, named by `meta.screws`) are its turn and its friction
//!   row's torque, the lifting torque split as the textbook's, and a joint
//!   spring run's (`JOINT_SPRING_FIELDS`, `meta.joint_springs`) its law on
//!   the columns beside them, each pair after the fifteen fields alone.
//! - rung AC.7 (1.19.0's item 4), in the fast tier: a body of more than one
//!   coordinate's adjacent columns of `q`, `v` and `drive`, named by
//!   `meta.dofs` and `meta.coords`, against the poses and rates trajectory.npz
//!   draws for each kind; a ball's `q` the `log` of its turn through the
//!   branch at pi; and the stop's events on such a body.
//!
//! The arrays of trajectory.npz and tendon.npz are held to the bit by
//! `golden.rs` (the 58 golden runs' digests) and `smoke.rs` (the committed
//! subset).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

mod common;

use std::path::{Path, PathBuf};
use std::process::Command;

use involve_scene::json::{Json, loads};

/// `tests/cases/`, the ladder's cases: the one place this file names the
/// folder (AN.1's verifier's minor note, fixed at rung AN.2).
fn cases_dir() -> std::path::PathBuf {
    involve_testkit::repo_root().join("tests/cases")
}

/// `tests/cases/<case>/scene.json`, a case's one copy.
fn case_scene(case: &str) -> std::path::PathBuf {
    cases_dir().join(case).join("scene.json")
}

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

/// The faults scene's events and summary are the smoke subset's (its
/// frozen T1/faults, written by this binary's version; rung C.3).
#[test]
fn faults_events_and_summary_equal_the_reference() {
    let r = involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1/faults");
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
        // the reference scene (versions 1 to 18, never rewritten) given to the binary as its
        // in-memory migration (rung AN.6, `common::current`)
        let scene = common::current(&r.join("scene.json"));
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
        // rung AG.2: and DIR/NAME.isim holding the refusal's two files
        let isim = run.join(format!("{}.isim", involve_container::default_name(&scene)));
        let c = involve_container::Container::open(&isim)
            .unwrap_or_else(|e| panic!("{name}: the refusal's .isim: {e:?}"));
        assert!(c.manifest().refused, "{name}: the .isim is a refusal's");
        for f in ["events.csv", "summary.md"] {
            assert!(
                c.read(f).unwrap() == bytes(&run.join(f)),
                "{name}: the .isim's {f} is the folder's"
            );
        }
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
        // the binary is given the reference scene's in-memory migration (rung AN.6)
        let scene = common::current(&root.join(name).join("scene.json"));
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

/// Rung V.F: runs that Python's rule refused now start without
/// `--no-check`, and passing the checks moves no byte: r4's broken route
/// (`T2/r4_broken`: its start checks pass, A's top warned, and the run
/// reports its `route_through_body` as before), r4's stroke and two mk2 L5
/// runs.  Each writes the bytes the same binary writes with --no-check,
/// and those are the golden digests' (rung C.3: events.csv, tendon.npz and
/// trajectory.npz by `involve_golden::digest`, each run from
/// `tests/golden/` by its relative path as the digests are made; summary.md
/// is held between the two runs, its scene line included).
#[test]
fn checked_runs_are_the_unchecked_bytes() {
    let root = involve_golden::golden_dir();
    let want = involve_golden::Digests::read(&involve_golden::digests_path()).unwrap();
    let run_in_root = |args: &[&str]| {
        let o = Command::new(env!("CARGO_BIN_EXE_involve"))
            .current_dir(&root)
            .args(args)
            .output()
            .expect("the binary runs");
        (
            o.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&o.stdout).into_owned(),
        )
    };
    for name in ["T2/r4_broken", "T2/r4_stroke", "L5/push_mu0", "L5/stroke"] {
        let scene = format!("{name}/scene.json");
        let tag = name.replace('/', "_");
        let (with, without) = (
            scratch(&format!("checked-{tag}")),
            scratch(&format!("unchecked-{tag}")),
        );
        let (code, stdout) = run_in_root(&["run", &scene, "--out", with.to_str().unwrap()]);
        assert_eq!(code, 0, "{name}: runs without --no-check: {stdout}");
        let (code, stdout) = run_in_root(&[
            "run",
            &scene,
            "--out",
            without.to_str().unwrap(),
            "--no-check",
        ]);
        assert_eq!(code, 0, "{name}: {stdout}");
        for f in ["trajectory.npz", "tendon.npz", "events.csv", "summary.md"] {
            assert_eq!(
                involve_golden::digest(&with, f).unwrap(),
                involve_golden::digest(&without, f).unwrap(),
                "{name}: {f} moved by the checks"
            );
        }
        let (_, _, digests, _) = want
            .run(name)
            .unwrap_or_else(|| panic!("{name}: no digests"));
        for (i, f) in involve_golden::FILES.iter().enumerate() {
            if *f == "summary.md" {
                continue;
            }
            assert_eq!(
                involve_golden::digest(&with, f).unwrap(),
                digests[i],
                "{name}: {f} is not the golden digests'"
            );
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
        // the binary is given the reference scene's in-memory migration (rung AN.6)
        let scene = common::current(&root.join("T1").join(name).join("scene.json"));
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
/// "parallel == serial bit for bit" phase R's ground rule 5 asks of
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
            // the reference scene's in-memory migration (rung AN.6), in a folder of its name
            common::current(&root.join("T1").join(n).join("scene.json"))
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
/// by absolute path and `edit` applied to body `body`'s guide `guide`: the
/// scene's in-memory migration (rung AN.6, `common::current`: version 19,
/// nothing dropped, its meshes absolute already) edited.
fn edited_scene(
    scene: &Path,
    dir: &Path,
    body: &str,
    guide: usize,
    edit: impl Fn(&mut Json),
) -> PathBuf {
    let scene = &common::current(scene);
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

// ---- rung F.6 (1.7.0): every tendon.npz array has its place in the viewer ----

/// A `pub const NAME: [&str; N] = [...];` list of `crates/output/src/
/// tendon.rs`, read from the crate's own source (`involve-output` is not
/// this crate's dev-dependency): its names, and the N its type states, so
/// a parse that dropped a name fails rather than passing on fewer.
fn output_list(src: &str, name: &str) -> (Vec<String>, usize) {
    let head = format!("pub const {name}: [&str; ");
    let at = src
        .find(&head)
        .unwrap_or_else(|| panic!("tendon.rs: no `{head}`"));
    let rest = &src[at + head.len()..];
    let n: usize = rest[..rest.find(']').unwrap()].trim().parse().unwrap();
    let open = rest.find("= [").unwrap() + 3;
    let body = &rest[open..open + rest[open..].find("];").unwrap()];
    let names = body
        .split(',')
        .map(|s| s.trim().trim_matches('"').to_string())
        .filter(|s| !s.is_empty())
        .collect();
    (names, n)
}

/// One of `ui/src/plotted.ts`'s tables: its `name: value,` lines between
/// `export const <table>` and the `}` that closes it at a line's start
/// (the file's own comment states the form).
fn plotted_table(ts: &str, table: &str) -> Vec<(String, String)> {
    let head = format!("export const {table}");
    let at = ts
        .find(&head)
        .unwrap_or_else(|| panic!("plotted.ts: no `{head}`"));
    let mut out = Vec::new();
    for line in ts[at..].lines().skip(1) {
        if line.starts_with('}') {
            return out;
        }
        let Some((k, v)) = line.trim().split_once(": ") else {
            continue;
        };
        let k = k.trim_matches('"');
        if k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            out.push((
                k.to_string(),
                v.trim_end_matches(',').trim_matches('"').to_string(),
            ));
        }
    }
    panic!("plotted.ts: {table} is not closed by a `}}` at a line's start");
}

/// Test (b) of 1.7.0's peer rule: every array `involve_output::tendon`
/// writes (`FIELDS`, `SPRING_FIELDS` for a run with a spring and
/// `TWIST_FIELDS` for one with a twisted segment, rung J.4; the
/// same names `docs/outputs.md` lists under tendon.npz) is a quantity the
/// viewer plots (`ui/src/plotted.ts`, `PLOTTED`) or on its short list of
/// arrays it does not plot, each with its reason (`NOT_PLOTTED`); and
/// neither table names an array the file does not hold.  Red on 1.6.0's
/// viewer naming `spring_force` and `spring_length`.
#[test]
fn every_tendon_array_is_plotted_or_listed_with_its_reason() {
    let root = involve_testkit::repo_root();
    let read =
        |p: &str| std::fs::read_to_string(root.join(p)).unwrap_or_else(|e| panic!("{p}: {e}"));
    let src = read("crates/output/src/tendon.rs");
    let mut arrays = Vec::new();
    // rung J.4 (1.9.0): the twisted segments' arrays, which the viewer plots since rung J.7
    for list in ["FIELDS", "SPRING_FIELDS", "TWIST_FIELDS"] {
        let (names, n) = output_list(&src, list);
        assert_eq!(names.len(), n, "tendon.rs {list}: {names:?}");
        arrays.extend(names);
    }
    // the page that documents them lists each (a name the page dropped is
    // a reader's miss too)
    let docs = read("docs/outputs.md");
    let section = &docs[docs.find("## tendon.npz").unwrap()..];
    let section = &section[..section[3..].find("\n## ").map_or(section.len(), |i| i + 3)];
    for a in &arrays {
        assert!(
            section.contains(&format!("`{a}`")),
            "docs/outputs.md's tendon.npz section does not list `{a}`"
        );
    }
    let ts = read("ui/src/plotted.ts");
    let plotted = plotted_table(&ts, "PLOTTED");
    let not_plotted = plotted_table(&ts, "NOT_PLOTTED");
    let has = |t: &[(String, String)], a: &str| t.iter().any(|(k, _)| k == a);
    let missing: Vec<&String> = arrays
        .iter()
        .filter(|a| !has(&plotted, a) && !has(&not_plotted, a))
        .collect();
    let both: Vec<&String> = arrays
        .iter()
        .filter(|a| has(&plotted, a) && has(&not_plotted, a))
        .collect();
    let stale: Vec<&String> = plotted
        .iter()
        .chain(&not_plotted)
        .map(|(k, _)| k)
        .filter(|k| !arrays.contains(k))
        .collect();
    let bare: Vec<&String> = not_plotted
        .iter()
        .filter(|(_, why)| why.trim().len() < 12)
        .map(|(k, _)| k)
        .collect();
    // a twisted segment's arrays (rung J.4) are plotted since rung J.7, each as its own
    // quantity (plot.ts `twist_angle`, `twist_length`), the peer rule's output half: the
    // twist is not listed as unplotted again
    let (twists, _) = output_list(&src, "TWIST_FIELDS");
    for a in &twists {
        assert!(
            plotted.iter().any(|(k, q)| k == a && q == a),
            "plotted.ts: the twisted segment's {a} is not PLOTTED as its own quantity: {plotted:?}"
        );
    }
    assert!(
        missing.is_empty() && both.is_empty() && stale.is_empty() && bare.is_empty(),
        "tendon.npz's arrays against ui/src/plotted.ts:\n  \
         neither plotted nor listed with a reason: {missing:?}\n  \
         in both tables: {both:?}\n  \
         in a table but no array of tendon.npz: {stale:?}\n  \
         listed without a reason: {bare:?}"
    );
    println!(
        "{} arrays: {} plotted, {} listed with their reasons",
        arrays.len(),
        plotted.len(),
        not_plotted.len()
    );
}

/// Rung H.2 (1.7.2's item 4): a run the rescue solved steps of says so,
/// in summary.md (the steps it solved and how many of those its third pass
/// did) and in `, N rescued` on its stdout line, both N the count of
/// `solver.rescue` events with `solved` 1 in that run's telemetry and the
/// third pass's the count of those with `passes` 3 (none taken from a
/// literal).  `handover_corner` rescues at its handover (G.3's case for the
/// rescue); it runs in its own child with `INVOLVE_TELEMETRY` naming a file
/// in the scratch folder, since telemetry is opened once a process.  A run
/// that never rescues prints neither (`the_rescue_line_is_said_only_when_a_
/// step_was_rescued` in the output crate; no golden summary.md moves).
#[test]
fn a_rescued_run_counts_its_rescues_in_summary_and_on_stdout() {
    let dir = scratch("rescued");
    let out = dir.join("out");
    let tele = dir.join("telemetry.jsonl");
    let scene = case_scene("handover_corner");
    let o = Command::new(env!("CARGO_BIN_EXE_involve"))
        .args(["run", "--no-check"])
        .arg(&scene)
        .arg("--out")
        .arg(&out)
        .env("INVOLVE_TELEMETRY", &tele)
        .output()
        .expect("the binary runs");
    let stdout = String::from_utf8_lossy(&o.stdout).into_owned();
    assert_eq!(
        o.status.code(),
        Some(0),
        "{stdout}{}",
        String::from_utf8_lossy(&o.stderr)
    );
    let (mut solved, mut third) = (0usize, 0usize);
    let text = std::fs::read_to_string(&tele).unwrap();
    for line in text.lines() {
        let ev = loads(line).unwrap();
        if ev.get("name").and_then(Json::as_str) != Some("solver.rescue") {
            continue;
        }
        let v = ev.get("value").unwrap();
        let int = |k: &str| v.get(k).and_then(Json::as_f64).unwrap();
        // the counts are of the steps the rescue solved: an unsolved one at
        // the halving's floor stops the run, and since rung H.3 an unsolved
        // one above it, in an armed run, leaves the step to be halved again
        // and is not counted
        if (int("solved") - 1.0).abs() >= f64::EPSILON {
            continue;
        }
        solved += 1;
        if (int("passes") - 3.0).abs() < f64::EPSILON {
            third += 1;
        }
    }
    assert!(
        solved > 0,
        "handover_corner no longer rescues: the test needs a case that does"
    );
    // the counts, without the output path (the scratch folder's name says
    // "rescued" too)
    let line = stdout.lines().last().unwrap().split(" -> ").next().unwrap();
    assert!(line.contains(&format!(", {solved} rescued), ")), "{line}");
    assert_eq!(line.matches("rescued").count(), 1, "{line}");
    let summary = std::fs::read_to_string(out.join("summary.md")).unwrap();
    let want = format!(
        "- {} solved by the rescue ({third} of them by its third pass)",
        involve_cli::counted(solved, "step")
    );
    assert_eq!(
        summary
            .lines()
            .filter(|l| l.contains("rescue"))
            .collect::<Vec<_>>(),
        vec![want.as_str()],
        "{summary}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

// ---- rung J.4 (1.9.0): a twisted segment's columns and its slack event ----

/// The keys of a path named in the old layout (`tendons.cables`,
/// `tendons.<list>`, `tendons.settings`, `scenario.loads`, `.stops`,
/// `.contacts`) as a version-19 scene `j` holds the field (rung AN.6: the
/// repository's scenes rewritten by `involve migrate`; `cords`, `<list>`,
/// `solver`, the risen lists at the top level); the keys unchanged for a
/// scene in the old layout.  A body's index moved where `involve migrate`
/// dropped a stay's bodies, so the tests read those by name
/// ([`body_index`]).
fn now<'k>(j: &Json, path: &[&'k str]) -> Vec<&'k str> {
    if !involve_scene::migrate::is_current(j) || path.len() < 2 {
        return path.to_vec();
    }
    let head: &'k str = match (path[0], path[1]) {
        ("tendons", "settings") => "solver",
        ("tendons", list) => involve_scene::migrate::ELEMENTS
            .iter()
            .find(|(_, old)| *old == list)
            .map_or(list, |(new, _)| new),
        ("scenario", risen) if involve_scene::migrate::RISEN.contains(&risen) => risen,
        _ => return path.to_vec(),
    };
    std::iter::once(head)
        .chain(path[2..].iter().copied())
        .collect()
}

/// The index in `sc`'s `bodies` of the body named `name`, as a path key.
/// Rung AN.6: `involve migrate` dropped the cases' stays (a `tie` from
/// Frame to an `Anchor`) and the bodies only they named, so a body's index
/// is read from its name rather than written.
fn body_index(sc: &Json, name: &str) -> String {
    let Some(Json::Array(bodies)) = sc.get("bodies") else {
        panic!("bodies")
    };
    bodies
        .iter()
        .position(|b| b.get("name").and_then(Json::as_str) == Some(name))
        .unwrap_or_else(|| panic!("no body {name}"))
        .to_string()
}

/// The scene file at `p` as one line (rung AN.6: the repository's scenes
/// are written by version 19's writer, one item a line; the tests' text
/// edits are made on the compact form, `", "` and `": "` between items).
fn compact_text(p: &Path) -> String {
    involve_scene::json::dumps(
        &loads(&std::fs::read_to_string(p).unwrap()).unwrap(),
        &involve_scene::json::DumpOptions::compact(),
    )
}

/// The number at `path` in a scene's JSON (an index for an array), the
/// path named in the old layout ([`now`]).
fn number_at(j: &Json, path: &[&str]) -> f64 {
    let path = &now(j, path)[..];
    let mut x = j;
    for k in path {
        x = match (k.parse::<usize>(), x) {
            (Ok(i), Json::Array(v)) => &v[i],
            _ => x.get(k).unwrap_or_else(|| panic!("{k} in {path:?}")),
        };
    }
    x.as_f64().unwrap_or_else(|| panic!("{path:?}: a number"))
}

/// Rung J.4's outputs through the binary, on `twist_stroke` (the ladder's
/// sleeve: untwisted by its ring's table while its tip's draws it out,
/// slack mid-stroke).  tendon.npz ends with `twist_angle` and
/// `twist_length`, one column each, named `sleeve:0` by `meta.twists`, the
/// meta's last key; the angle at the lay is 2 pi n0 and at the end 2 pi n0
/// plus the ring's table's turn (each from the scene), and the length is
/// the segment's `length` column to the bit.  `twist_slack` fires once a
/// spell: as many events as the frames show spells (a frame slack, its
/// helix under its rest length, after one that is not), each at its
/// spell's first frame with its `slack` that frame's rest less length;
/// summary.md lists it as it lists every event; and the row
/// `docs/outputs.md` shows is this run's, to the byte.
/// `twist_stroke`'s slack onset in closed form from the scene, and its
/// first `twist_slack` event's `row` held within one output interval of it (rung J.4,
/// the owner's ruling: the monitors look only at output frames,
/// docs/model.md, so the event is frame-resolved; the step is not its
/// resolution).  Both tables move linearly over the same rows [`t_a`, `t_b`]
/// (rows 1 and 2), so with s the stroke's share the twist is theta0 + phi1 s
/// and the reach S0 + x1 s, and P(s)^2 - L0^2 = A s^2 + B s + C is negative
/// between its roots: the onset is the lower one.  L0 is the lay at the
/// pretension, P0 / (1 + T0 / EA), held first against the run's own lay
/// (`len0`, `rest0`).  The same derivation as the ladder's `TwistStroke::window`.
fn twist_slack_within_one_interval(sc: &Json, row: &str, len0: f64, rest0: f64) {
    let num = |path: &[&str]| number_at(sc, path);
    let radius = num(&["tendons", "cables", "0", "nodes", "0", "twist", "radius"]);
    let theta0 =
        std::f64::consts::TAU * num(&["tendons", "cables", "0", "nodes", "0", "twist", "turns"]);
    let reach0 = num(&["bodies", "1", "position", "2"]);
    let (t_a, t_b) = (
        num(&["drives", "0", "angle", "1", "0"]),
        num(&["drives", "0", "angle", "2", "0"]),
    );
    let phi1 = num(&["drives", "0", "angle", "2", "1"]) - num(&["drives", "0", "angle", "1", "1"]);
    let x1 = num(&["drives", "1", "angle", "2", "1"]) - num(&["drives", "1", "angle", "1", "1"]);
    let p0 = reach0.hypot(radius * theta0);
    let l0 = p0
        / (1.0
            + num(&["tendons", "cables", "0", "pretension"])
                / num(&["tendons", "cables", "0", "EA"]));
    let quad_a = x1 * x1 + (radius * phi1).powi(2);
    let quad_b = 2.0 * (reach0 * x1 + radius * radius * theta0 * phi1);
    let quad_c = p0 * p0 - l0 * l0;
    let root = (-quad_b - (quad_b * quad_b - 4.0 * quad_a * quad_c).sqrt()) / (2.0 * quad_a);
    let onset = t_a + (t_b - t_a) * root;
    assert!((len0 - p0).abs() < 1e-12 && (rest0 - l0).abs() < 1e-12);
    let interval = 1.0 / num(&["scenario", "output_rate"]);
    let first: f64 = row.split(',').next().unwrap().parse().unwrap();
    assert!(
        (0.0..interval).contains(&(first - onset)),
        "twist_slack at {first} s against the derived onset {onset} s, one interval {interval} s"
    );
    println!(
        "twist_slack's first event at {first} s, the derived onset {onset:.7} s: {:.3e} s after it, under one output interval {interval} s",
        first - onset
    );
}

#[test]
fn a_twisted_run_writes_its_columns_and_one_slack_event_a_spell() {
    let root = involve_testkit::repo_root();
    let scene = case_scene("twist_stroke");
    let out = scratch("twist-stroke");
    let (code, _) = involve(&[
        "run",
        "--quiet",
        scene.to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(code, 0);
    let sc = loads(&std::fs::read_to_string(&scene).unwrap()).unwrap();
    let num = |path: &[&str]| number_at(&sc, path);
    let mut z = involve_viewer::npz::Npz::open(&out.join("tendon.npz")).unwrap();
    let files = z.files();
    assert_eq!(
        files[files.len() - 2..],
        ["twist_angle".to_string(), "twist_length".to_string()],
        "{files:?}"
    );
    let meta = loads(&z.array("meta").unwrap().to_str().unwrap()).unwrap();
    let Json::Object(kv) = &meta else {
        panic!("{meta:?}")
    };
    assert_eq!(
        kv.last(),
        Some(&(
            "twists".to_string(),
            Json::Array(vec![Json::Str("sleeve:0".into())])
        ))
    );
    let mut col = |k: &str| {
        let a = z.array(k).unwrap();
        (a.shape.clone(), a.to_f64().unwrap())
    };
    let (shape, angle) = col("twist_angle");
    let (_, len) = col("twist_length");
    let (lshape, length) = col("length");
    let (_, rest) = col("rest");
    let (_, t) = col("t");
    assert_eq!(shape, [t.len(), 1]);
    let tw = ["tendons", "cables", "0", "nodes", "0", "twist", "turns"];
    let theta0 = std::f64::consts::TAU * num(&tw);
    let turn = num(&["drives", "0", "angle", "3", "1"]) - num(&["drives", "0", "angle", "0", "1"]);
    assert!((angle[0] - theta0).abs() < 1e-12, "{}", angle[0]);
    assert!(
        (angle[angle.len() - 1] - (theta0 + turn)).abs() < 1e-9,
        "{}",
        angle[angle.len() - 1]
    );
    let segs = lshape[1];
    for (f, l) in len.iter().enumerate() {
        assert_eq!(l.to_bits(), length[f * segs].to_bits(), "frame {f}");
    }
    // the spells, from the frames
    let slack: Vec<bool> = (0..t.len()).map(|f| len[f] < rest[f * segs]).collect();
    let starts: Vec<usize> = (0..t.len())
        .filter(|&f| slack[f] && (f == 0 || !slack[f - 1]))
        .collect();
    assert!(!starts.is_empty(), "the sleeve goes slack mid-stroke");
    let events = std::fs::read_to_string(out.join("events.csv")).unwrap();
    let rows: Vec<&str> = events
        .lines()
        .filter(|l| l.split(',').nth(1) == Some("twist_slack"))
        .collect();
    assert_eq!(rows.len(), starts.len(), "{events}");
    for (row, &f) in rows.iter().zip(&starts) {
        assert!(row.starts_with(&format!("{:.6},twist_slack,sleeve/Ring,segment=0 ", t[f])));
        let slack_at = |k: &str| -> f64 {
            let v = row.split(' ').find_map(|p| p.strip_prefix(k)).unwrap();
            v.parse().unwrap()
        };
        let want = rest[f * segs] - len[f];
        assert!(
            (slack_at("slack=") - want).abs() <= 1e-5 * want,
            "{row} against {want}"
        );
    }
    twist_slack_within_one_interval(&sc, rows[0], len[0], rest[0]);
    let summary = std::fs::read_to_string(out.join("summary.md")).unwrap();
    assert!(
        summary.contains(&format!("twist_slack x {}", rows.len()))
            && summary.contains("\n## twist_slack\n"),
        "{summary}"
    );
    let docs = std::fs::read_to_string(root.join("docs/outputs.md")).unwrap();
    assert!(
        docs.contains(&format!("\n{}\n", rows[0])),
        "docs/outputs.md's twist_slack row is not this run's: {}",
        rows[0]
    );
    println!(
        "{} spell(s); the first at t = {} s (frame {}): {}",
        starts.len(),
        t[starts[0]],
        starts[0],
        rows[0]
    );
    let _ = std::fs::remove_dir_all(&out);
}

// ---- rung K.6 (1.10.0's item 5): a runner's columns and its track-end event ----

/// One npz's float array as (shape, values).
fn npz_col(z: &mut involve_viewer::npz::Npz, k: &str) -> (Vec<usize>, Vec<f64>) {
    let a = z.array(k).unwrap_or_else(|e| panic!("{k}: {e:?}"));
    (a.shape.clone(), a.to_f64().unwrap())
}

/// `involve run --no-check` of `scene` into `out` (a sleeve's guide sits
/// on a meshless core, which the start checks refuse:
/// `docs/examples.md`), its exit status 0.
fn run_unchecked(scene: &Path, out: &Path) {
    let (code, stdout) = involve(&[
        "run",
        "--quiet",
        "--no-check",
        scene.to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(code, 0, "{stdout}");
}

/// Rung K.6's columns through the binary, on `sleeve_friction` (four
/// twisted segments over three runners on a fixed core's guide, the tip
/// drawn out 2 mm by its table, no runner reaching its track's end).
/// tendon.npz ends with `twist_angle`, `twist_length` (a column a segment,
/// four, named `sleeve:j`), then `runner_z`, `runner_friction` and
/// `runner_normal`, F x 3, named by `meta.runners` (`cord:k:body:guide`),
/// the meta's last key.  Every column of the arrays before them is where it
/// was: the runners are the cord's inner nodes in `s` and `slide`
/// (`meta.inner_nodes`), each held at its laid material coordinate (slide
/// 0).  Each runner's columns are the K.0 §4 laws on the columns the run
/// writes beside them, every frame: its place the end's (z = 0 on the
/// guide) plus its segments' reaches `S_j = sqrt(P_j^2 - (r phi_j)^2)`, its
/// normal force `T_{k-1} th_{k-1} + T_k th_k` (th = r phi^2 / (2 P)) and its
/// friction along the axis `T_{k-1} S_{k-1} / P_{k-1} - T_k S_k / P_k` (the
/// massless runner's balance), r the guide's radius from the scene.
#[test]
#[expect(
    clippy::many_single_char_names,
    clippy::similar_names,
    clippy::too_many_lines,
    reason = "the symbols of the laws the doc states, beside the arrays' own names, in one \
              reading of one run"
)]
fn a_runner_run_writes_its_columns_named_by_the_meta() {
    let root = involve_testkit::repo_root();
    let scene = case_scene("sleeve_friction");
    let out = scratch("runner-columns");
    run_unchecked(&scene, &out);
    let sc = loads(&std::fs::read_to_string(&scene).unwrap()).unwrap();
    let r = number_at(&sc, &["bodies", "0", "guides", "0", "radius"]);
    let mut z = involve_viewer::npz::Npz::open(&out.join("tendon.npz")).unwrap();
    let files = z.files();
    let n = files.len();
    assert_eq!(
        files[n - 5..],
        [
            "twist_angle",
            "twist_length",
            "runner_z",
            "runner_friction",
            "runner_normal"
        ]
        .map(String::from),
        "{files:?}"
    );
    let meta = loads(&z.array("meta").unwrap().to_str().unwrap()).unwrap();
    let Json::Object(kv) = &meta else {
        panic!("{meta:?}")
    };
    let names = |k: &str| -> Vec<String> {
        match meta.get(k) {
            Some(Json::Array(a)) => a.iter().map(|x| x.as_str().unwrap().to_string()).collect(),
            _ => panic!("meta.{k}"),
        }
    };
    assert_eq!(kv.last().map(|x| x.0.as_str()), Some("runners"));
    assert_eq!(
        names("runners"),
        [
            "sleeve:1:Core:sleeve",
            "sleeve:2:Core:sleeve",
            "sleeve:3:Core:sleeve"
        ]
    );
    assert_eq!(
        names("twists"),
        ["sleeve:0", "sleeve:1", "sleeve:2", "sleeve:3"]
    );
    assert_eq!(names("inner_nodes"), ["sleeve:1", "sleeve:2", "sleeve:3"]);
    let (_, t) = npz_col(&mut z, "t");
    let nf = t.len();
    let (sshape, s) = npz_col(&mut z, "s");
    let (_, slide) = npz_col(&mut z, "slide");
    assert_eq!(sshape, [nf, 3]);
    for f in 0..nf {
        for k in 0..3 {
            assert_eq!(s[f * 3 + k].to_bits(), s[k].to_bits(), "a runner's s holds");
            assert_eq!(
                slide[f * 3 + k].to_bits(),
                0,
                "a runner does not slide its cord"
            );
        }
    }
    let (_, ten) = npz_col(&mut z, "tension");
    let (_, phi) = npz_col(&mut z, "twist_angle");
    let (_, p) = npz_col(&mut z, "twist_length");
    let mut cols = Vec::new();
    for k in ["runner_z", "runner_friction", "runner_normal"] {
        let (shape, v) = npz_col(&mut z, k);
        assert_eq!(shape, [nf, 3], "{k}");
        cols.push(v);
    }
    let mut worst = [0.0_f64; 3];
    for f in 0..nf {
        let at = |j: usize| (ten[f * 4 + j], phi[f * 4 + j], p[f * 4 + j]);
        let reach = |j: usize| {
            let (_, ph, pp) = at(j);
            (pp * pp - (r * ph).powi(2)).sqrt()
        };
        let pull = |j: usize| at(j).0 * reach(j) / at(j).2;
        let th = |j: usize| at(j).0 * r * at(j).1 * at(j).1 / (2.0 * at(j).2);
        for k in 1..4 {
            let want = [
                (0..k).map(reach).sum::<f64>(),
                pull(k - 1) - pull(k),
                th(k - 1) + th(k),
            ];
            for (c, w) in want.iter().enumerate() {
                let got = cols[c][f * 3 + k - 1];
                let e = (got - w).abs() / w.abs().max(1.0);
                worst[c] = worst[c].max(e);
                assert!(
                    e <= 1e-9,
                    "frame {f}, runner {k}, column {c}: {got} against {w}"
                );
            }
        }
    }
    println!(
        "{nf} frames x 3 runners; worst relative difference z {:.1e}, friction {:.1e}, normal {:.1e}; at the end z {:?} m, friction {:?} N, normal {:?} N",
        worst[0],
        worst[1],
        worst[2],
        &cols[0][(nf - 1) * 3..],
        &cols[1][(nf - 1) * 3..],
        &cols[2][(nf - 1) * 3..]
    );
    // no event: no runner reaches its track's end, and the sleeve laid at rest is not slack at
    // its lay (its rest lengths' rounding is not slack: `sleeve_slack_tol`)
    let events = std::fs::read_to_string(out.join("events.csv")).unwrap();
    assert_eq!(events, "time,kind,where,value\r\n", "{events}");
    // the names are the output crate's `RUNNER_FIELDS`, and the page that documents tendon.npz
    // lists each (the peer test's first half: the viewer reads them from item 6 on, when they
    // join its list)
    let src = std::fs::read_to_string(root.join("crates/output/src/tendon.rs")).unwrap();
    let (fields, count) = output_list(&src, "RUNNER_FIELDS");
    assert_eq!(fields.len(), count);
    assert_eq!(fields, files[n - 3..]);
    let docs = std::fs::read_to_string(root.join("docs/outputs.md")).unwrap();
    let section = &docs[docs.find("## tendon.npz").unwrap()..docs.find("## events.csv").unwrap()];
    for a in &fields {
        assert!(
            section.contains(&format!("`{a}`")),
            "docs/outputs.md does not list `{a}`"
        );
    }
    let _ = std::fs::remove_dir_all(&out);
}

/// Rung K.6's `runner_end` through the binary: `sleeve_friction` with its
/// guide's track cut short 0.1 mm past the tip-side runner's laid place
/// (K.3's `a_runner_stops_at_its_tracks_end_and_the_end_carries_the_rest`:
/// short of the 0.32 mm that runner slides on the open track).  That
/// runner reaches z1 and stays: events.csv has one `runner_end` row, at the
/// first frame whose `runner_z` is z1 (within a micrometre's millionth),
/// on the sleeve and the core, naming the runner as `meta.runners` does;
/// from that frame on its friction is its bound, `-mu N` (mu the table's for
/// fabric on rough, from the scene), the end carrying the rest; summary.md
/// lists it; and the row `docs/outputs.md` shows is this run's, to the
/// byte.
#[test]
fn a_runner_at_its_tracks_end_is_one_event_a_spell() {
    let root = involve_testkit::repo_root();
    // the case's compact text (rung AN.6: the file is written one item a line)
    let text = compact_text(&case_scene("sleeve_friction"));
    let sc = loads(&text).unwrap();
    let laid = number_at(&sc, &["tendons", "cables", "0", "nodes", "3", "point", "2"]);
    let mu = number_at(&sc, &["friction", "0", "2"]);
    let z1 = laid + 1e-4;
    let out = scratch("runner-end");
    let scene = out.join("cut.json");
    let cut = text.replace(r#""z1": 0.5"#, &format!(r#""z1": {z1}"#));
    assert_ne!(cut, text);
    std::fs::create_dir_all(&out).unwrap();
    std::fs::write(&scene, cut).unwrap();
    let runs = out.join("run");
    run_unchecked(&scene, &runs);
    let mut z = involve_viewer::npz::Npz::open(&runs.join("tendon.npz")).unwrap();
    let (_, t) = npz_col(&mut z, "t");
    let (_, rz) = npz_col(&mut z, "runner_z");
    let (_, fr) = npz_col(&mut z, "runner_friction");
    let (_, nn) = npz_col(&mut z, "runner_normal");
    let at: Vec<usize> = (0..t.len())
        .filter(|&f| (rz[f * 3 + 2] - z1).abs() <= 1e-12)
        .collect();
    let first = *at.first().expect("the tip-side runner reaches z1");
    assert_eq!(at.len(), t.len() - first, "it stays");
    for &f in &at {
        let (got, bound) = (fr[f * 3 + 2], mu * nn[f * 3 + 2]);
        assert!(
            (got + bound).abs() <= 1e-12 * bound,
            "frame {f}: {got} against -{bound}"
        );
    }
    let events = std::fs::read_to_string(runs.join("events.csv")).unwrap();
    let rows: Vec<&str> = events
        .lines()
        .filter(|l| l.split(',').nth(1) == Some("runner_end"))
        .collect();
    assert_eq!(rows.len(), 1, "{events}");
    let row = rows[0];
    println!("{row}");
    assert!(
        row.starts_with(&format!(
            "{:.6},runner_end,sleeve/Core,node=3 runner=sleeve:3:Core:sleeve end=z1 ",
            t[first]
        )),
        "{row}"
    );
    let summary = std::fs::read_to_string(runs.join("summary.md")).unwrap();
    assert!(
        summary.contains("runner_end x 1") && summary.contains("\n## runner_end\n"),
        "{summary}"
    );
    let docs = std::fs::read_to_string(root.join("docs/outputs.md")).unwrap();
    assert!(
        docs.contains(&format!("\n{row}\n")),
        "docs/outputs.md's runner_end row is not this run's: {row}"
    );
    let _ = std::fs::remove_dir_all(&out);
}

// ---- rung U.5 (1.12.0's item 4): a coupling's columns and its band event ----

/// Rung U.5's columns through the binary, on `coupling_worm` (a motor on a
/// worm of efficiency 0.4 into a wheel, the wheel's pitch radius a rack to a
/// 1 kg load: lifting at full duty, then the motor off and the load held
/// by the worm's lock).  tendon.npz ends with `coupling_force`,
/// `coupling_d` and `coupling_loss` (the output crate's
/// `COUPLING_FIELDS`), F x 2, named `worm` and `rack` by `meta.couplings`,
/// the meta's last key, each in the page that documents tendon.npz.  Each
/// column against what the run holds of it:
///
/// - `coupling_d`: both meshes have no backlash, so d is held at 0 to the
///   row's convergence, `newton_tol gam` with gam = h^2 / mmax, mmax the
///   load's mass (the largest generalized mass: every inertia the scene
///   gives is under it, asserted);
/// - `coupling_force` at the last frame, the load held still: the rack
///   holds the load's weight, M g, to the load row's tolerance and its
///   rate's change (2 `newton_tol`), and the worm holds the wheel's, the
///   rack's force at its pitch radius, to the wheel row's (each printed);
/// - `coupling_loss`: the ideal rack's is 0 at every frame; the worm's never
///   falls, and with the only lossy mesh and no joint friction it is the
///   energy record's `slide` at every frame to the bit (the same terms the
///   solver books, in the same order: the guard that the column and the
///   record cannot part on a step the solver does not halve); no step was
///   halved, so summary.md has no line of split steps.
#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the laws the doc states (h, g, r, d, t, z), beside the arrays' own names"
)]
fn a_coupling_run_writes_its_columns_named_by_the_meta() {
    use involve_geom::consts::NEWTON_TOL;
    let root = involve_testkit::repo_root();
    let scene = case_scene("coupling_worm");
    let out = scratch("coupling-columns");
    run_unchecked(&scene, &out);
    let sc = loads(&std::fs::read_to_string(&scene).unwrap()).unwrap();
    let h = number_at(&sc, &["tendons", "settings", "step"]);
    let mass = number_at(&sc, &["bodies", &body_index(&sc, "Load"), "mass"]);
    let g = -number_at(&sc, &["scenario", "gravity", "2"]);
    let r = number_at(&sc, &["tendons", "couplings", "1", "pitch_radius_a"]);
    for b in [body_index(&sc, "Worm"), body_index(&sc, "Wheel")] {
        let b = b.as_str();
        for k in 0..3 {
            let i = number_at(
                &sc,
                &["bodies", b, "inertia", &k.to_string(), &k.to_string()],
            );
            assert!(i < mass, "the load's mass is the largest generalized mass");
        }
    }
    let src = std::fs::read_to_string(root.join("crates/output/src/tendon.rs")).unwrap();
    let (fields, count) = output_list(&src, "COUPLING_FIELDS");
    assert_eq!(fields.len(), count);
    let mut z = involve_viewer::npz::Npz::open(&out.join("tendon.npz")).unwrap();
    let files = z.files();
    let n = files.len();
    assert_eq!(files[n - 3..], fields[..], "{files:?}");
    assert_eq!(
        files[n - 4],
        "energy",
        "after the fifteen fields, no other element"
    );
    let meta = loads(&z.array("meta").unwrap().to_str().unwrap()).unwrap();
    let Json::Object(kv) = &meta else {
        panic!("{meta:?}")
    };
    assert_eq!(kv.last().map(|x| x.0.as_str()), Some("couplings"));
    assert_eq!(
        meta.get("couplings"),
        Some(&Json::Array(vec![
            Json::Str("worm".into()),
            Json::Str("rack".into())
        ]))
    );
    let docs = std::fs::read_to_string(root.join("docs/outputs.md")).unwrap();
    let section = &docs[docs.find("## tendon.npz").unwrap()..docs.find("## events.csv").unwrap()];
    for a in &fields {
        assert!(
            section.contains(&format!("`{a}`")),
            "docs/outputs.md does not list `{a}`"
        );
    }
    let (_, t) = npz_col(&mut z, "t");
    let nf = t.len();
    let (fshape, force) = npz_col(&mut z, "coupling_force");
    let (dshape, d) = npz_col(&mut z, "coupling_d");
    let (lshape, loss) = npz_col(&mut z, "coupling_loss");
    let (eshape, energy) = npz_col(&mut z, "energy");
    for s in [&fshape, &dshape, &lshape] {
        assert_eq!(s, &[nf, 2]);
    }
    let slide = 3;
    assert_eq!(eshape, [nf, 8]);
    let tol_d = NEWTON_TOL * h * h / mass;
    let worst_d = d.iter().fold(0.0_f64, |m, x| m.max(x.abs()));
    println!("|d| at most {worst_d:e} against newton_tol h^2 / M {tol_d:e}");
    assert!(worst_d <= tol_d, "{worst_d:e} against {tol_d:e}");
    let last = (nf - 1) * 2;
    let (worm, rack) = (force[last], force[last + 1]);
    println!(
        "held: the rack's force {rack} N against M g {}, the worm's {worm} N m against r M g {}",
        mass * g,
        r * mass * g
    );
    assert!((rack - mass * g).abs() <= 2.0 * NEWTON_TOL, "{rack}");
    assert!((worm - r * rack).abs() <= 2.0 * NEWTON_TOL, "{worm}");
    let mut prev = 0.0;
    for f in 0..nf {
        let (lw, lr) = (loss[f * 2], loss[f * 2 + 1]);
        assert_eq!(lr.to_bits(), 0, "the ideal rack loses nothing, frame {f}");
        assert!(
            lw >= prev,
            "frame {f}: the worm's loss falls, {lw} after {prev}"
        );
        prev = lw;
        let rec = energy[f * 8 + slide];
        assert_eq!(
            lw.to_bits(),
            rec.to_bits(),
            "frame {f}: the worm's loss {lw} against the record's slide {rec}"
        );
    }
    println!("the worm's loss {prev} J at the end, the record's slide to the bit at every frame");
    assert!(prev > 0.0);
    let summary = std::fs::read_to_string(out.join("summary.md")).unwrap();
    assert!(!summary.contains("lossy coupling"), "{summary}");
    let _ = std::fs::remove_dir_all(&out);
}

/// Rung U.5's `coupling_band` through the binary: `coupling_backlash` (a
/// driven hinge on an angle table through a mesh of backlash 0.05 rad,
/// forward then back: one reversal) writes one `coupling_band` row, on the
/// driven body, naming the coupling at the band's upper edge; summary.md
/// lists it; and the row `docs/outputs.md` shows is this run's, to the
/// byte.  (`crates/monitors`' route tests hold the event's rule: one a
/// reversal, none at backlash 0.)
#[test]
fn a_coupling_band_crossing_is_one_event_row() {
    let root = involve_testkit::repo_root();
    let scene = case_scene("coupling_backlash");
    let out = scratch("coupling-band");
    run_unchecked(&scene, &out);
    let events = std::fs::read_to_string(out.join("events.csv")).unwrap();
    let rows: Vec<&str> = events
        .lines()
        .filter(|l| l.split(',').nth(1) == Some("coupling_band"))
        .collect();
    assert_eq!(rows.len(), 1, "{events}");
    let row = rows[0];
    println!("{row}");
    assert!(
        row.contains(",coupling_band,Driven,coupling=mesh edge=upper d="),
        "{row}"
    );
    let summary = std::fs::read_to_string(out.join("summary.md")).unwrap();
    assert!(
        summary.contains("coupling_band x 1") && summary.contains("\n## coupling_band\n"),
        "{summary}"
    );
    let docs = std::fs::read_to_string(root.join("docs/outputs.md")).unwrap();
    assert!(
        docs.contains(&format!("\n{row}\n")),
        "docs/outputs.md's coupling_band row is not this run's: {row}"
    );
    let _ = std::fs::remove_dir_all(&out);
}

// ---- rung W.3 (1.13.0's item 5, by the owner's ruling on W.3's first attempt): a pin's column ----

/// Rung W.3's column through the binary, on `crank_slider` (a crank turned
/// two turns at the steady rate omega by its angle table, a rod on its end
/// pinned to a slider on a frictionless line through the crank's axis).
/// tendon.npz ends with `pin_force` (the output crate's `PIN_FIELDS`), F x 3,
/// after `energy` and nothing else, then (rung W.4) `pin_reaction` alone of
/// `REACTION_FIELDS` (the run has a pin and no slot), its triple named
/// `rod_slider` by `meta.pins`, the meta's last key, and the page that
/// documents tendon.npz lists them.  The column against what the run holds
/// of it:
///
/// - frame 0 is 0: no step has solved the multipliers yet;
/// - at every frame the force lies in the plane normal to the pin's axis
///   (the pin's two rows are the only directions it has): its component
///   along the axis is rounding, at most 4 eps of its size;
/// - at the last frame the crank is at its top dead centre (the table's
///   end, 2 turns, asserted from the scene), where the slider, alone on its
///   line, is pushed back by the pin alone: the force on the rod along the
///   line is -`m_s` x'' = `m_s` omega^2 r (1 + r / l) (the slider's place r
///   cos(th) + sqrt(l^2 - r^2 sin^2(th)) twice differentiated at th = 0),
///   within twice the step's first-order scale `m_s` omega^3 r (1 + r / l)
///   h (the ladder's `CrankSlider` holds the order itself; x''' is 0 at the
///   dead centre, so the error there is smaller still).
///
/// And (rung W.4) the reactions' components: `pin_reaction` F x 2, the
/// meta's entry's two `normals` unit, normal to each other and to the
/// pin's axis, and `pin_force` their sum along them at every frame, to
/// rounding (4 eps of the force's size); events.csv has no `loop_singular`
/// (the crank-slider's least scaled sigma over its turn is 178 times its
/// bound, W.0-derive's section 9).
#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the laws the doc states (h, r, l, t, f, z), beside the arrays' own names"
)]
#[expect(
    clippy::too_many_lines,
    reason = "one run read in the order its doc states: W.3's column, then W.4's reactions beside it"
)]
fn a_pin_run_writes_its_column_named_by_the_meta() {
    let root = involve_testkit::repo_root();
    let scene = case_scene("crank_slider");
    let out = scratch("pin-column");
    run_unchecked(&scene, &out);
    let sc = loads(&std::fs::read_to_string(&scene).unwrap()).unwrap();
    let h = number_at(&sc, &["tendons", "settings", "step"]);
    let (rod, slider) = (body_index(&sc, "Rod"), body_index(&sc, "Slider"));
    let r = number_at(&sc, &["bodies", &rod, "position", "0"]);
    let l = number_at(&sc, &["tendons", "pins", "0", "point_a", "0"]);
    let ms = number_at(&sc, &["bodies", &slider, "mass"]);
    let (t1, th1) = (
        number_at(&sc, &["drives", "0", "angle", "1", "0"]),
        number_at(&sc, &["drives", "0", "angle", "1", "1"]),
    );
    let omega = th1 / t1;
    let turns = th1 / std::f64::consts::TAU;
    assert!(
        (turns - turns.round()).abs() <= 1e-12,
        "the table ends at a dead centre: {turns} turns"
    );
    let axis: Vec<f64> = (0..3)
        .map(|k| number_at(&sc, &["tendons", "pins", "0", "axis", &k.to_string()]))
        .collect();
    let line: Vec<f64> = (0..3)
        .map(|k| number_at(&sc, &["bodies", &slider, "axis", &k.to_string()]))
        .collect();
    let src = std::fs::read_to_string(root.join("crates/output/src/tendon.rs")).unwrap();
    let (fields, count) = output_list(&src, "PIN_FIELDS");
    assert_eq!(fields.len(), count);
    let (reactions, _) = output_list(&src, "REACTION_FIELDS");
    let mut z = involve_viewer::npz::Npz::open(&out.join("tendon.npz")).unwrap();
    let files = z.files();
    // (rung AA.3) the crank-slider is a chain: its joints' reactions after every other array,
    // named by the meta's last key, and the arrays before them where they were
    let files = joint_reactions_last(&src, &files);
    let n = files.len();
    // W.3's arrays where they were (no array moves), then the pin's reaction alone
    assert_eq!(files[n - 1], reactions[0], "{files:?}");
    assert_eq!(files[n - 1 - count..n - 1], fields[..], "{files:?}");
    assert_eq!(
        files[n - count - 2],
        "energy",
        "after the fifteen fields, no other element"
    );
    let meta = loads(&z.array("meta").unwrap().to_str().unwrap()).unwrap();
    let Json::Object(kv) = &meta else {
        panic!("{meta:?}")
    };
    assert_eq!(kv[kv.len() - 2].0, "pins");
    assert_eq!(kv.last().map(|x| x.0.as_str()), Some("reactions"));
    assert!(meta.get("slots").is_none());
    let normals = loop_entry(&meta, "pins", "rod_slider");
    assert_eq!(normals.len(), 2);
    let docs = std::fs::read_to_string(root.join("docs/outputs.md")).unwrap();
    let section = &docs[docs.find("## tendon.npz").unwrap()..docs.find("## events.csv").unwrap()];
    for a in fields.iter().chain(&reactions) {
        assert!(
            section.contains(&format!("`{a}`")),
            "docs/outputs.md does not list `{a}`"
        );
    }
    let (_, t) = npz_col(&mut z, "t");
    let nf = t.len();
    let (shape, f) = npz_col(&mut z, "pin_force");
    assert_eq!(shape, [nf, 3]);
    assert!(
        f[..3].iter().all(|x| x.to_bits() == 0),
        "frame 0: {:?}",
        &f[..3]
    );
    let dot = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f64>();
    let worst = (0..nf)
        .map(|i| {
            let fi = &f[i * 3..i * 3 + 3];
            let size = dot(fi, fi).sqrt();
            if size > 0.0 {
                dot(fi, &axis).abs() / size
            } else {
                0.0
            }
        })
        .fold(0.0_f64, f64::max);
    println!("the force along the pin's axis: at most {worst:e} of its size");
    assert!(worst <= 4.0 * f64::EPSILON, "{worst:e}");
    let along = dot(&f[(nf - 1) * 3..], &line);
    let want = ms * omega * omega * r * (1.0 + r / l);
    let tol = 2.0 * ms * omega.powi(3) * r * (1.0 + r / l) * h;
    println!(
        "at the top dead centre (t = {}): the force on the rod along the line {along} N against \
         m_s omega^2 r (1 + r / l) = {want} N, within {tol:e}",
        t[nf - 1]
    );
    assert!((along - want).abs() <= tol, "{along} against {want}");
    // rung W.4: the normals an orthonormal pair across the axis, and the force their components'
    // sum along them
    for (j, a) in normals.iter().enumerate() {
        assert!((dot(a, a) - 1.0).abs() <= 4.0 * f64::EPSILON, "{a:?}");
        assert!(dot(a, &axis).abs() <= 4.0 * f64::EPSILON, "{a:?}");
        for b in &normals[j + 1..] {
            assert!(dot(a, b).abs() <= 4.0 * f64::EPSILON, "{a:?} {b:?}");
        }
    }
    let (shape, rc) = npz_col(&mut z, "pin_reaction");
    assert_eq!(shape, [nf, 2]);
    let worst = sum_along(&f, &rc, &normals, 2);
    println!("pin_force against pin_reaction along the normals: at most {worst:e} of its size");
    assert!(worst <= 4.0 * f64::EPSILON, "{worst:e}");
    let events = std::fs::read_to_string(out.join("events.csv")).unwrap();
    assert!(!events.contains(",loop_singular,"), "{events}");
    let _ = std::fs::remove_dir_all(&out);
}

/// The `normals` of the meta's `key` (`pins` or `slots`) entry `name`
/// (rung W.4): each a world direction, at the scene's pose.
fn loop_entry(meta: &Json, key: &str, name: &str) -> Vec<Vec<f64>> {
    let Some(Json::Array(entries)) = meta.get(key) else {
        panic!("meta has no {key}: {meta:?}")
    };
    let entry = entries
        .iter()
        .find(|e| e.get("name") == Some(&Json::Str(name.into())))
        .unwrap_or_else(|| panic!("{key} has no {name}: {entries:?}"));
    let Some(Json::Array(normals)) = entry.get("normals") else {
        panic!("{entry:?}")
    };
    normals
        .iter()
        .map(|v| {
            let Json::Array(xs) = v else { panic!("{v:?}") };
            xs.iter().map(|x| x.as_f64().unwrap()).collect()
        })
        .collect()
}

/// The largest gap, over the frames, between a one-loop run's `pin_force`
/// (`f`, F x 3) and its reaction's `width` components (`rc`) along
/// `normals` summed, as a share of the force's size (0 where it is 0).
fn sum_along(f: &[f64], rc: &[f64], normals: &[Vec<f64>], width: usize) -> f64 {
    let nf = f.len() / 3;
    (0..nf)
        .map(|i| {
            let fi = &f[i * 3..i * 3 + 3];
            let size = fi.iter().map(|x| x * x).sum::<f64>().sqrt();
            let gap = (0..3)
                .map(|c| {
                    let s: f64 = (0..width).map(|j| rc[i * width + j] * normals[j][c]).sum();
                    (s - fi[c]).abs()
                })
                .fold(0.0_f64, f64::max);
            if size > 0.0 { gap / size } else { gap }
        })
        .fold(0.0_f64, f64::max)
}

/// Rung W.4's `slot_reaction` through the binary: `crank_slider` with its
/// pin made a slot (the slider's point held on the rod's line through the
/// rod's end, the slot's line along the rod), run a quarter of its stroke.
/// tendon.npz ends with `pin_force` then `slot_reaction` alone (no pin, so
/// no `pin_reaction`), F x 1; `meta.slots` names it with its one normal, a
/// unit vector across the axis, and the meta has no `pins`.  Frame 0 is 0;
/// at every frame `pin_force` is the reaction along the slot's normal as it
/// has turned with the rod: its size is the reaction's to rounding, and it
/// lies across the axis.
#[test]
fn a_slot_run_writes_its_reaction_named_by_the_meta() {
    let root = involve_testkit::repo_root();
    // the case's compact text (rung AN.6: the file is written one item a line, the pins at
    // the top level)
    let text = compact_text(&case_scene("crank_slider"));
    let sc = loads(&text).unwrap();
    let rod_end = number_at(&sc, &["tendons", "pins", "0", "point_a", "0"]);
    let pin = &text[text.find("{\"name\": \"rod_slider\"").unwrap()..];
    let pin = &pin[..=pin.find('}').unwrap()];
    let slot = format!(
        "{{\"name\": \"rod_slot\", \"body_a\": \"Slider\", \"point_a\": [0, 0, 0], \
         \"body_b\": \"Rod\", \"line_point\": [{rod_end}, 0, 0], \"line_dir\": [1, 0, 0], \
         \"axis\": [0, -1, 0]}}"
    );
    let t_end = number_at(&sc, &["scenario", "duration"]) / 8.0;
    assert!(text.contains(&format!("\"pins\": [{pin}]")) && text.contains("\"duration\": 4,"));
    let text = text
        .replace(
            &format!("\"pins\": [{pin}]"),
            &format!("\"slots\": [{slot}]"),
        )
        .replace("\"duration\": 4,", &format!("\"duration\": {t_end},"));
    assert!(
        text.contains("rod_slot") && !text.contains("rod_slider"),
        "{text}"
    );
    let out = scratch("slot-column");
    std::fs::create_dir_all(&out).unwrap();
    let scene = out.join("slotted.json");
    std::fs::write(&scene, &text).unwrap();
    run_unchecked(&scene, &out.join("run"));
    let mut z = involve_viewer::npz::Npz::open(&out.join("run/tendon.npz")).unwrap();
    let src = std::fs::read_to_string(root.join("crates/output/src/tendon.rs")).unwrap();
    let files = joint_reactions_last(&src, &z.files());
    let count = files.len();
    assert_eq!(
        files[count - 2..],
        ["pin_force", "slot_reaction"],
        "{files:?}"
    );
    let meta = loads(&z.array("meta").unwrap().to_str().unwrap()).unwrap();
    let Json::Object(kv) = &meta else {
        panic!("{meta:?}")
    };
    assert_eq!(kv[kv.len() - 2].0, "slots");
    assert_eq!(kv.last().map(|x| x.0.as_str()), Some("reactions"));
    assert!(meta.get("pins").is_none());
    let normals = loop_entry(&meta, "slots", "rod_slot");
    assert_eq!(normals.len(), 1);
    let axis = [0.0, -1.0, 0.0];
    let dot = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f64>();
    assert!((dot(&normals[0], &normals[0]) - 1.0).abs() <= 4.0 * f64::EPSILON);
    assert!(dot(&normals[0], &axis).abs() <= 4.0 * f64::EPSILON);
    let (_, t) = npz_col(&mut z, "t");
    let nf = t.len();
    let (shape, rc) = npz_col(&mut z, "slot_reaction");
    assert_eq!(shape, [nf, 1]);
    let (_, f) = npz_col(&mut z, "pin_force");
    assert!(rc[0].to_bits() == 0 && f[..3].iter().all(|x| x.to_bits() == 0));
    // at frame 0 the slot's normal is the meta's: the sum along it holds there (both 0) and the
    // size at every frame
    let mut worst = 0.0_f64;
    for i in 0..nf {
        let fi = &f[i * 3..i * 3 + 3];
        let size = dot(fi, fi).sqrt();
        worst = worst.max((size - rc[i].abs()) / size.max(f64::MIN_POSITIVE));
        assert!(dot(fi, &axis).abs() <= 4.0 * f64::EPSILON * size, "{fi:?}");
    }
    let peak = rc.iter().fold(0.0_f64, |m, x| m.max(x.abs()));
    println!(
        "{nf} frames to {} s: |pin_force| against |slot_reaction| at most {worst:e} of its size, \
         the reaction's peak {peak:e} N",
        t[nf - 1]
    );
    assert!(peak > 0.0);
    assert!(worst <= 4.0 * f64::EPSILON, "{worst:e}");
    let _ = std::fs::remove_dir_all(&out);
}

/// Rung W.4's `loop_singular` through the binary: the `parallelogram`
/// ladder case with its crank turned at a steady 2 rad/s for a second,
/// through the flat pose at a quarter turn where its branch and the
/// antiparallelogram's meet (a change point): events.csv has one
/// `loop_singular` row, on the coupler, naming the pin; summary.md lists
/// it; the row `docs/outputs.md` shows is this run's, to the byte.
/// (`crates/monitors`' route tests hold the rule: at the first step under
/// the bound, one a spell, none on the ladder's own stroke.)
#[test]
fn a_change_point_is_one_loop_singular_row() {
    const TABLE: &str = r#""angle": [[0, 0], [1, -0.7853981633974483], [2, 0.39269908169872414], [3, 0.7853981633974483]]"#;
    let root = involve_testkit::repo_root();
    // the case's compact text (rung AN.6: the file is written one item a line)
    let text = compact_text(&case_scene("parallelogram"));
    assert!(text.contains(TABLE) && text.contains(r#""duration": 3,"#));
    let text = text
        .replace(TABLE, r#""angle": [[0, 0], [1, 2]]"#)
        .replace(r#""duration": 3"#, r#""duration": 1"#);
    let out = scratch("loop-singular");
    std::fs::create_dir_all(&out).unwrap();
    let scene = out.join("through.json");
    std::fs::write(&scene, &text).unwrap();
    run_unchecked(&scene, &out.join("run"));
    let events = std::fs::read_to_string(out.join("run/events.csv")).unwrap();
    let rows: Vec<&str> = events
        .lines()
        .filter(|l| l.split(',').nth(1) == Some("loop_singular"))
        .collect();
    assert_eq!(rows.len(), 1, "{events}");
    let row = rows[0];
    println!("{row}");
    assert!(
        row.contains(",loop_singular,Coupler,pins=coupler_rocker sigma=")
            && row.ends_with(" least_norm=False"),
        "{row}"
    );
    let summary = std::fs::read_to_string(out.join("run/summary.md")).unwrap();
    assert!(
        summary.contains("loop_singular x 1") && summary.contains("\n## loop_singular\n"),
        "{summary}"
    );
    let docs = std::fs::read_to_string(root.join("docs/outputs.md")).unwrap();
    assert!(
        docs.contains(&format!("\n{row}\n")),
        "docs/outputs.md's loop_singular row is not this run's: {row}"
    );
    let _ = std::fs::remove_dir_all(&out);
}

/// Rung AI.8 (the owner's ruling 3 on its second attempt, "no silent fallbacks"): a coplanar
/// patch's steps solved again are said in summary.md and on stdout, not only in telemetry.
///
/// - `contact_coplanar_handover` (#29's can, handed from a shelf to a coplanar plate): its
///   shelf's member carried past the shelf's border and held open, a solve again with a
///   member released;
/// - `contact_coplanar_four` (#23's tote, lifted off its tray by the table's rate step and
///   landing on an edge): solves again with each contact on its own rows;
///
/// each run's summary.md line (`N solves again of a step with coplanar contacts on one
/// patch: R with a member past its face's border held open, S with each contact on its own
/// rows`, N = R + S, at least one solve again of the case's kind) and its stdout's
/// `, N patch re-solve(s)` with the same N; and the `parallelogram` ladder case (no contact)
/// neither.  `docs/outputs.md` quotes both forms.
#[test]
fn a_patchs_solves_again_are_said_in_the_summary_and_on_stdout() {
    let root = involve_testkit::repo_root();
    let docs = std::fs::read_to_string(root.join("docs/outputs.md")).unwrap();
    let docs = docs.split_whitespace().collect::<Vec<_>>().join(" ");
    for quoted in [
        "`N solves again of a step with coplanar contacts on one patch: R with a member past its \
         face's border held open, S with each contact on its own rows`",
        "`, N patch re-solves`",
    ] {
        assert!(
            docs.contains(quoted),
            "docs/outputs.md does not quote {quoted}"
        );
    }
    let out = scratch("patch-solves");
    let _ = std::fs::remove_dir_all(&out);
    for (case, released) in [
        ("contact_coplanar_handover", true),
        ("contact_coplanar_four", false),
        ("parallelogram", false),
    ] {
        let scene = case_scene(case);
        let dir = out.join(case);
        let (code, stdout) = involve(&[
            "run",
            "--no-check",
            scene.to_str().unwrap(),
            "--out",
            dir.to_str().unwrap(),
        ]);
        assert_eq!(code, 0, "{stdout}");
        let summary = std::fs::read_to_string(dir.join("summary.md")).unwrap();
        let line = summary
            .lines()
            .filter_map(|l| l.strip_prefix("- "))
            .find(|l| l.contains(" of a step with coplanar contacts on one patch: "));
        if case == "parallelogram" {
            assert!(line.is_none(), "{case}: {summary}");
            assert!(!stdout.contains("patch re-solve"), "{case}: {stdout}");
            continue;
        }
        let line = line.unwrap_or_else(|| panic!("{case}: no patch line: {summary}"));
        println!("{case}: {line}");
        let num = |s: &str| -> usize { s.parse().unwrap_or_else(|_| panic!("{case}: {line}")) };
        let (n, rest) = line.split_once(' ').unwrap();
        let (_, counts) = rest.split_once("one patch: ").unwrap();
        let (r, rest) = counts
            .split_once(" with a member past its face's border held open, ")
            .unwrap();
        let (sp, _) = rest
            .split_once(" with each contact on its own rows")
            .unwrap();
        let (n, r, sp) = (num(n), num(r), num(sp));
        assert_eq!(n, r + sp, "{case}: {line}");
        assert!(if released { r > 0 } else { sp > 0 }, "{case}: {line}");
        let noun = if n == 1 { "re-solve" } else { "re-solves" };
        assert!(
            stdout.contains(&format!(", {n} patch {noun}), ")),
            "{case}: stdout: {stdout}"
        );
    }
}

/// Rung AI.9 (the owner's ruling Q5 (a): the record says how often each path was taken): a
/// loaded point let go at its face's border is said in summary.md and on stdout, beside the
/// split that located it.
///
/// - `contact_border_drop` (#18's pin, carried past its ramp's top border): summary.md's split
///   line `1 step split at the instant a loaded point reached its face's border (each counted
///   once above)` and its let-go line `N loaded point(s) let go at its/their face's border: C at
///   the crossing located, R over a whole step at the halving's floor`, N = C + R, one let go
///   at the crossing located; stdout's `, 1 split` and `, N let go at a border` with the same N;
/// - the `parallelogram` ladder case (no contact): neither.
///
/// `docs/outputs.md` quotes the let-go line and stdout's form.
#[test]
fn a_point_let_go_at_its_border_is_said_in_the_summary_and_on_stdout() {
    let root = involve_testkit::repo_root();
    let docs = std::fs::read_to_string(root.join("docs/outputs.md")).unwrap();
    let docs = docs.split_whitespace().collect::<Vec<_>>().join(" ");
    for quoted in [
        "`N loaded points let go at their face's border: C at the crossing located, R over a \
         whole step at the halving's floor`",
        "`, N let go at a border`",
        "`N steps split at the instant a loaded point reached its face's border (each counted \
         once above)`",
    ] {
        assert!(
            docs.contains(quoted),
            "docs/outputs.md does not quote {quoted}"
        );
    }
    let out = scratch("border-let-go");
    let _ = std::fs::remove_dir_all(&out);
    for case in ["contact_border_drop", "parallelogram"] {
        let scene = case_scene(case);
        let dir = out.join(case);
        let (code, stdout) = involve(&[
            "run",
            "--no-check",
            scene.to_str().unwrap(),
            "--out",
            dir.to_str().unwrap(),
        ]);
        assert_eq!(code, 0, "{stdout}");
        let summary = std::fs::read_to_string(dir.join("summary.md")).unwrap();
        let lines: Vec<&str> = summary
            .lines()
            .filter_map(|l| l.strip_prefix("- "))
            .collect();
        let line = lines.iter().find(|l| l.contains(" let go at "));
        if case == "parallelogram" {
            assert!(line.is_none(), "{case}: {summary}");
            assert!(!stdout.contains("let go"), "{case}: {stdout}");
            continue;
        }
        assert!(
            lines.contains(
                &"1 step split at the instant a loaded point reached its face's border (each \
                  counted once above)"
            ),
            "{case}: {summary}"
        );
        let line = line.unwrap_or_else(|| panic!("{case}: no let-go line: {summary}"));
        println!("{case}: {line}");
        let num = |s: &str| -> usize { s.parse().unwrap_or_else(|_| panic!("{case}: {line}")) };
        let (n, rest) = line.split_once(' ').unwrap();
        let (_, counts) = rest.split_once(" face's border: ").unwrap();
        let (c, rest) = counts.split_once(" at the crossing located, ").unwrap();
        let (r, _) = rest
            .split_once(" over a whole step at the halving's floor")
            .unwrap();
        let (n, c, r) = (num(n), num(c), num(r));
        assert_eq!(n, c + r, "{case}: {line}");
        assert!(c > 0, "{case}: {line}");
        assert!(stdout.contains(", 1 split"), "{case}: stdout: {stdout}");
        assert!(
            stdout.contains(&format!(", {n} let go at a border), ")),
            "{case}: stdout: {stdout}"
        );
    }
}

/// Rung AI.4 (1.24.0's item 2, "counted, shown, never silent") through the binary: a run with
/// regularized steps says them in four places, and a run without writes none of them.
///
/// - `soft_cup` (GitHub #21's cup, AI.2's ladder case): summary.md's lines after the
///   rescue's place, `N steps solved with friction regularized at v_t = SOFT_CREEP / T m/s`
///   (T the scene's duration) with (rung AM.13) the first step's end and the rigid attempt's
///   worst row, the largest creep with its row, within the bound `soft_creep` (`involve
///   limits`), and (AM.13) a line per softened row with no more steps than the run's;
///   stdout's `, N regularized` with the same N; one `friction_regularized` row in
///   events.csv, in time order, naming the contact friction row it softened, its `v_t` the
///   summary's and (AM.13) the summary's rigid worst row, at the summary's first step's end,
///   and summary.md lists it; the row `docs/outputs.md` shows is this run's, to the byte.
/// - `soft_dead_point` (#22's dead point) was the second run, the same lines on a contact's
///   friction on a loop, until rung AI.7: the determined-row rule settles its dead point
///   rigidly (`dead_point_rub`, no regularized step), so `soft_cup` is the run this reads.
/// - the `parallelogram` ladder case (no regularized step): none of the lines, no
///   `regularized` on stdout and no `friction_regularized` row.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "the four places a regularized step is said, on a regularized run and a rigid one, in one pass over the files"
)]
fn a_regularized_run_counts_shows_and_names_its_softened_row() {
    let root = involve_testkit::repo_root();
    let out = scratch("soft-steps");
    let _ = std::fs::remove_dir_all(&out);
    let g = |v: f64| involve_scene::json::py_format_g(v, 3);
    let delta = {
        let (code, text) = involve(&["limits", "--json"]);
        assert_eq!(code, 0);
        let j = involve_scene::json::loads(&text).unwrap();
        j.get("solver")
            .and_then(|c| c.get("soft_creep"))
            .and_then(|k| k.get("value"))
            .and_then(involve_scene::json::Json::as_f64)
            .unwrap_or_else(|| panic!("no soft_creep in involve limits: {text}"))
    };
    let mut docs_row = None;
    {
        let (case, rescued) = ("soft_cup", false);
        let scene = case_scene(case);
        let dir = out.join(case);
        let (code, stdout) = involve(&[
            "run",
            "--no-check",
            scene.to_str().unwrap(),
            "--out",
            dir.to_str().unwrap(),
        ]);
        assert_eq!(code, 0, "{stdout}");
        let sc = involve_scene::Scene::load(&scene).unwrap();
        let span = sc.scenario.duration;
        let summary = std::fs::read_to_string(dir.join("summary.md")).unwrap();
        let notes: Vec<&str> = summary
            .lines()
            .filter_map(|l| l.strip_prefix("- "))
            .collect();
        let at = notes
            .iter()
            .position(|l| l.contains(" solved with friction regularized at v_t = "))
            .unwrap_or_else(|| panic!("{case}: no regularized line: {summary}"));
        let n: usize = notes[at].split(' ').next().unwrap().parse().unwrap();
        println!("{case}: {}\n{case}: {}", notes[at], notes[at + 1]);
        assert!(n > 0);
        // the count, then (rung AM.13, GitHub #41) the first step's end and the rigid attempt's
        // worst row there, the time the event's
        let (count, first) = notes[at].split_once("; the first at t = ").unwrap();
        assert_eq!(
            count,
            format!(
                "{n} step{} solved with friction regularized at v_t = {} m/s (at a row's farthest \
                 point: {} m over the run's {} s, each row's v_t that over its lever)",
                if n == 1 { "" } else { "s" },
                g(delta / span),
                g(delta),
                g(span)
            )
        );
        let (t1, rigid) = first
            .split_once(" s, where the rigid step's worst row was the ")
            .unwrap_or_else(|| panic!("{case}: {}", notes[at]));
        let t1: f64 = t1.parse().unwrap();
        let (rigid_kind, rigid_element) = rigid.split_once(" row of ").unwrap();
        // (rung AM.13) one line per softened row, after the creep's (no creep past the bound
        // here), each with its steps, no more than the run's, and its slip and creep
        let books: Vec<&str> = notes[at + 2..]
            .iter()
            .take_while(|l| l.starts_with("regularized the "))
            .copied()
            .collect();
        assert!(!books.is_empty(), "{case}: {summary}");
        for b in &books {
            let (_, tail) = b.split_once(": ").unwrap();
            let k: usize = tail.split(' ').next().unwrap().parse().unwrap();
            assert!(k > 0 && k <= n, "{case}: {b}");
            assert!(
                tail.contains(" m, creep below it ") && tail.contains(", slip at its bound "),
                "{b}"
            );
        }
        // the rescue's line, where the run has one, right before
        assert_eq!(
            notes[at - 1].contains(" solved by the rescue ("),
            rescued,
            "{case}: {summary}"
        );
        let creep = notes[at + 1]
            .strip_prefix("largest creep under the regularized friction: ")
            .unwrap_or_else(|| panic!("{case}: {}", notes[at + 1]));
        let (c, rest) = creep
            .split_once(" m at the farthest point of the ")
            .unwrap();
        let c: f64 = c.parse().unwrap();
        assert!(c > 0.0 && c <= delta, "{case}: creep {c} past {delta}");
        assert!(
            rest.starts_with("contact friction row of contact \""),
            "{rest}"
        );
        assert!(
            rest.ends_with(&format!(
                "(bounded by {} m while a row's load is within 1/sqrt(2) of its bound)",
                g(delta)
            )),
            "{rest}"
        );
        assert!(
            stdout.contains(&format!(", {n} regularized), ")),
            "{case}: stdout: {stdout}"
        );
        let events = std::fs::read_to_string(dir.join("events.csv")).unwrap();
        let times: Vec<f64> = events
            .lines()
            .skip(1)
            .map(|l| l.split(',').next().unwrap().parse().unwrap())
            .collect();
        assert!(times.windows(2).all(|w| w[0] <= w[1]), "{events}");
        let rows: Vec<&str> = events
            .lines()
            .filter(|l| l.split(',').nth(1) == Some("friction_regularized"))
            .collect();
        assert_eq!(rows.len(), 1, "{events}");
        println!("{case}: {}", rows[0]);
        // on the disc (the cup), its contact named, its v_t
        // the summary's (events.csv's %.6g)
        let v_t = involve_scene::json::py_format_g(delta / span, 6);
        let (_, place) = rows[0].split_once(",friction_regularized,").unwrap();
        let (body, values) = place.split_once(',').unwrap();
        assert!(["Disc", "Arm"].contains(&body), "{}", rows[0]);
        assert!(
            values.starts_with("row=contact_friction contact="),
            "{}",
            rows[0]
        );
        // its v_t, then (rung AM.13) the rigid attempt's worst row, the summary's, in words
        // joined by `_`, at the summary's first step's end
        let word = |s: &str| s.replace('"', "").replace(' ', "_");
        assert!(
            values.ends_with(&format!(
                " v_t={v_t} rigid_row={} rigid_element={}",
                word(rigid_kind),
                word(rigid_element)
            )),
            "{}",
            rows[0]
        );
        let t_event: f64 = rows[0].split(',').next().unwrap().parse().unwrap();
        assert!((t_event - t1).abs() <= 5e-7, "{} against {t1}", rows[0]);
        assert!(
            summary.contains("friction_regularized x 1")
                && summary.contains("\n## friction_regularized\n"),
            "{summary}"
        );
        if case == "soft_cup" {
            docs_row = Some(rows[0].to_string());
        }
    }
    let row = docs_row.unwrap();
    let docs = std::fs::read_to_string(root.join("docs/outputs.md")).unwrap();
    assert!(
        docs.contains(&format!("\n{row}\n")),
        "docs/outputs.md's friction_regularized row is not this run's: {row}"
    );
    // a run without a regularized step: none of it
    let scene = case_scene("parallelogram");
    let dir = out.join("plain");
    let (code, stdout) = involve(&[
        "run",
        "--no-check",
        scene.to_str().unwrap(),
        "--out",
        dir.to_str().unwrap(),
    ]);
    assert_eq!(code, 0, "{stdout}");
    let summary = std::fs::read_to_string(dir.join("summary.md")).unwrap();
    let events = std::fs::read_to_string(dir.join("events.csv")).unwrap();
    assert!(!summary.contains("regularized"), "{summary}");
    assert!(!stdout.contains("regularized"), "{stdout}");
    assert!(!events.contains("friction_regularized"), "{events}");
    let _ = std::fs::remove_dir_all(&out);
}

/// The `screw_contact_heavy` case's scene (its compact text, rung AN.6) with its screw
/// lowering the ram (the duty -1 from 0.06 s), at the step `h` (version 19's `solver`, which
/// the case leaves out), to 0.08 s (rung AM.10, attempt 5).
fn lowered_at(text: &str, h: f64) -> String {
    assert!(!text.contains("\"solver\""), "the case sets no step");
    let lowered = text
        .replace("[0.06, 1]", "[0.06, -1]")
        .replace("[0.3, 1]", "[0.3, -1]")
        .replace("\"duration\": 0.15,", "\"duration\": 0.08,")
        .replacen('{', &format!("{{\"solver\": {{\"step\": {h:?}}}, "), 1);
    assert_eq!(
        lowered.matches(", -1]").count(),
        text.matches(", -1]").count() + 2,
        "the duty reversed"
    );
    assert!(lowered.contains("\"duration\": 0.08,") && lowered.contains("\"step\": "));
    lowered
}

/// A scene with a fixed body Far a metre above the screw's tip and a contact `spare` from the
/// tip to Far's face listed before `lift` (rung AM.10, attempt 6: attempt 5's verifier's defect
/// 1): it never closes (the screw lowers away from it), and a lagged push's line and row name
/// `lift`, the contact pushing the screw, where attempt 5 named `spare`.
fn with_spare(scene: &str) -> String {
    let spared = scene
        .replacen(
            "\"bodies\": [",
            "\"bodies\": [{\"name\": \"Far\", \"kind\": \"fixed\", \"position\": [0, 0, 1.04], \
             \"guides\": [{\"kind\": \"face\", \"name\": \"roof\", \"point\": [0, 0, 0], \
             \"normal\": [0, 0, -1], \"u\": [1, 0, 0], \"u0\": -0.008, \"u1\": 0.008, \"v0\": \
             -0.008, \"v1\": 0.008}]},",
            1,
        )
        .replacen(
            "\"contacts\": [",
            "\"contacts\": [{\"name\": \"spare\", \"body_a\": \"Screw\", \"guide_a\": \"tip\", \
             \"body_b\": \"Far\", \"guide_b\": \"roof\", \"mu\": 0.0},",
            1,
        );
    assert!(spared.contains("\"spare\"") && spared.contains("\"Far\""));
    spared
}

/// Rung AM.10, attempt 5 (attempt 4's verifier's defect 1: the floor's lagged push said on
/// stdout and in telemetry only) through the binary: the `screw_contact_heavy` ladder case
/// with its screw lowering the 50 kg ram (the duty -1 from 0.06 s, as the solver's
/// `lowering` test reverses it), past its thread's Painleve bound with the ram's mass in it,
/// at the scene's step over 8 to 0.08 s, where the halving floor's last try solves steps on
/// the push of the step before (`Solver::lag_push`).  The run says them in the places a
/// regularized step is said: stdout's `, N on a thread's push of the step before`,
/// summary.md's line with the same N and the first step's screw and contact, and one
/// `push_lagged` row in events.csv, in time order, on the screw, naming the contact and the
/// step, which summary.md's event list counts.  The case as it is (raising, at its own step)
/// takes no such step: none of it.  Attempt 6: the same lowered with an open contact listed
/// before `lift` (`with_spare`) names `lift`.
#[test]
fn a_run_on_a_threads_push_of_the_step_before_says_it_in_summary_and_events() {
    let out = scratch("push-lagged");
    std::fs::create_dir_all(&out).unwrap();
    let case = case_scene("screw_contact_heavy");
    let text = compact_text(&case);
    let h = involve_geom::consts::STEP / 8.0;
    let lowered = lowered_at(&text, h);
    let scene = out.join("lowered.json");
    std::fs::write(&scene, &lowered).unwrap();
    let spare = out.join("spare.json");
    std::fs::write(&spare, with_spare(&lowered)).unwrap();
    for (name, path) in [("lowered", &scene), ("spare", &spare), ("case", &case)] {
        let dir = out.join(name);
        let (code, stdout) = involve(&[
            "run",
            "--no-check",
            path.to_str().unwrap(),
            "--out",
            dir.to_str().unwrap(),
        ]);
        assert_eq!(code, 0, "{name}: {stdout}");
        let summary = std::fs::read_to_string(dir.join("summary.md")).unwrap();
        let events = std::fs::read_to_string(dir.join("events.csv")).unwrap();
        let rows: Vec<&str> = events
            .lines()
            .filter(|l| l.split(',').nth(1) == Some("push_lagged"))
            .collect();
        if name == "case" {
            assert!(!stdout.contains("push of the step before"), "{stdout}");
            assert!(!summary.contains("push of the step before"), "{summary}");
            assert!(rows.is_empty(), "{events}");
            continue;
        }
        // stdout's count, and summary.md's line with the same N
        let n: usize = stdout
            .split(" on a thread's push of the step before")
            .next()
            .and_then(|a| a.rsplit_once(", "))
            .and_then(|(_, n)| n.parse().ok())
            .unwrap_or_else(|| panic!("no lagged count on stdout: {stdout}"));
        assert!(n > 0, "{stdout}");
        let line = summary
            .lines()
            .find(|l| l.contains("solved on a thread's push of the step before"))
            .unwrap_or_else(|| panic!("no lagged line in summary.md: {summary}"));
        assert!(
            line.contains(&format!(
                "{n} step{} at the halving's floor",
                if n == 1 { "" } else { "s" }
            )) && line.contains("screw Screw pushed by contact lift"),
            "{line}"
        );
        // events.csv: one row, in time order, on the screw, the contact and the floor's step
        let times: Vec<f64> = events
            .lines()
            .skip(1)
            .map(|l| l.split(',').next().unwrap().parse().unwrap())
            .collect();
        assert!(times.windows(2).all(|w| w[0] <= w[1]), "{events}");
        assert_eq!(rows.len(), 1, "{events}");
        let (t, place) = rows[0].split_once(",push_lagged,").unwrap();
        let t: f64 = t.parse().unwrap();
        // past the duty's ramp's start (0.05 s), at the thread's breakaway, within the run
        assert!(t > 0.05 && t <= 0.08, "{}", rows[0]);
        // its step the halving's floor, the scene's over 2^HALVINGS (events.csv's %.6g)
        let floor = h / f64::from(1u32 << involve_geom::consts::HALVINGS);
        assert!(
            place.starts_with(&format!(
                "Screw,contact=lift h={} how=",
                involve_scene::json::py_format_g(floor, 6)
            )),
            "{}",
            rows[0]
        );
        // the summary's first step is the event's (summary.md's %.6g, events.csv's 6 decimals)
        let first: f64 = line
            .split_once("the first at t = ")
            .and_then(|(_, r)| r.split_once(" s,"))
            .and_then(|(v, _)| v.parse().ok())
            .unwrap_or_else(|| panic!("no first step in {line}"));
        assert_eq!(
            format!("{first:.6}"),
            rows[0].split(',').next().unwrap(),
            "{line}"
        );
        assert!(
            summary.contains("push_lagged x 1") && summary.contains("\n## push_lagged\n"),
            "{summary}"
        );
        // `spare` never closes, so no contact row names it
        if name == "spare" {
            assert!(
                events
                    .lines()
                    .filter(|l| l.contains("contact_"))
                    .all(|l| !l.contains("spare")),
                "{events}"
            );
            assert!(
                !line.contains("spare") && !rows[0].contains("spare"),
                "{line}"
            );
        }
        println!("{name}: {n} on stdout; {line}; {}", rows[0]);
    }
    let _ = std::fs::remove_dir_all(&out);
}

/// Rung W.4, attempt 4 (its verifier's defect 1) through the binary: the
/// `toggle_clamp` ladder case with its jaw driven past the straight pose
/// (two links of length l from the hinge at the origin, the jaw laid at x0:
/// straight at 2 l - x0, read from the scene) in a second, at an output
/// rate of 10.  The step fails just past the dead point, between two
/// frames; events.csv still has its one `loop_singular` row, on Link2
/// naming the jaw's pin, between two frames (the second never reached), and
/// the row is the same, to the byte, as the run's at an output rate of
/// 1000, whose frame on the spell's own step (t = 0.869 s) is written
/// before the step fails (at 0.8696 s), so one row comes through the
/// closing call and the other through the frame's path: the spell is the
/// step's, not the frame's.  (Rung W.9, W.4's verifier's minor note 4: at
/// 400 the run failed before its 0.870 s frame, so both rows came through
/// the closing call; the summary's frame count now holds the fine run to
/// the frame path.)
#[test]
fn a_spell_found_after_the_last_frame_is_written_when_the_run_fails() {
    const TABLE: &str = r#""angle": [[0, 0], [1, 0], [2, 0.0022773890159075052], [3, 0.0022773890159075052], [4, 0.002848093713929956], [5, 0.002848093713929956]]"#;
    const COARSE: u32 = 10;
    const FINE: u32 = 1000;
    // how far past the straight pose the table drives the jaw, a share of its travel there
    const PAST: f64 = 1.15;
    // the case's compact text (rung AN.6: the file is written one item a line)
    let text = compact_text(&case_scene("toggle_clamp"));
    assert!(
        text.contains(TABLE)
            && text.contains(r#""output_rate": 100}"#)
            && text.contains(r#""duration": 5,"#)
    );
    let d = loads(&text).unwrap();
    let l = (0..3)
        .map(|i| {
            number_at(
                &d,
                &[
                    "bodies",
                    &body_index(&d, "Link2"),
                    "position",
                    &i.to_string(),
                ],
            )
            .powi(2)
        })
        .sum::<f64>()
        .sqrt();
    let x0 = number_at(&d, &["bodies", &body_index(&d, "Jaw"), "position", "0"]);
    let straight = 2.0 * l - x0;
    println!("links {l} m, jaw at {x0} m: straight at a travel of {straight} m");
    let out = scratch("loop-singular-fails");
    std::fs::create_dir_all(&out).unwrap();
    let row = |rate: u32| {
        let t = text
            .replace(
                TABLE,
                &format!(r#""angle": [[0, 0], [1, {}]]"#, PAST * straight),
            )
            .replace(r#""duration": 5"#, r#""duration": 1"#)
            .replace(
                r#""output_rate": 100"#,
                &format!(r#""output_rate": {rate}"#),
            );
        let scene = out.join(format!("past-{rate}.json"));
        std::fs::write(&scene, &t).unwrap();
        let dir = out.join(format!("run-{rate}"));
        let (code, stdout) = involve(&[
            "run",
            "--quiet",
            "--no-check",
            scene.to_str().unwrap(),
            "--out",
            dir.to_str().unwrap(),
        ]);
        assert_ne!(code, 0, "the step past the dead point fails: {stdout}");
        let events = std::fs::read_to_string(dir.join("events.csv")).unwrap();
        let rows: Vec<String> = events
            .lines()
            .filter(|l| l.split(',').nth(1) == Some("loop_singular"))
            .map(String::from)
            .collect();
        assert_eq!(rows.len(), 1, "rate {rate}: {events}");
        let summary = std::fs::read_to_string(dir.join("summary.md")).unwrap();
        (rows[0].clone(), summary)
    };
    let (coarse, summary) = row(COARSE);
    let t: f64 = coarse.split(',').next().unwrap().parse().unwrap();
    // the last frame before the spell, and the next, which the run never reached
    let last = (t * f64::from(COARSE)).floor() / f64::from(COARSE);
    println!("rate {COARSE}: {coarse} (frames at {last} s and every 1/{COARSE} s)");
    assert!(
        coarse.contains(",loop_singular,Link2,pins=jaw sigma=") && t > last + 1e-9,
        "{coarse}"
    );
    assert!(summary.contains("loop_singular x 1"), "{summary}");
    let (fine, fine_summary) = row(FINE);
    println!("rate {FINE}: {fine}");
    // at the fine rate the run reached the frame on the spell's own step
    // (frames 0, 1/FINE, ..., t: t FINE + 1 of them), so its row came
    // through the frame's path, not the closing call's
    let frames = format!(" {} frames", (t * f64::from(FINE)).round() + 1.0);
    assert!(fine_summary.contains(&frames), "{frames}: {fine_summary}");
    assert_eq!(coarse, fine);
    let _ = std::fs::remove_dir_all(&out);
}

/// Rung X.5: the run of the ladder case `case` (into a scratch folder,
/// `out`), its tendon.npz's members held to the fifteen fields untouched
/// and then `pair` (the output crate's list of that name) alone, its meta's
/// last key `key`, naming `names`, and neither `springs` nor `other` in it
/// (the owner's ruling 8 (a): a joint spring's arrays are its own); the
/// pair is listed by `docs/outputs.md`.  The scene's JSON and the open
/// file.
fn x5_columns(
    case: &str,
    out: &Path,
    pair: &str,
    key: &str,
    names: &[&str],
    other: &str,
) -> (Json, involve_viewer::npz::Npz) {
    let root = involve_testkit::repo_root();
    let src = std::fs::read_to_string(root.join("crates/output/src/tendon.rs")).unwrap();
    let (fields, _) = output_list(&src, "FIELDS");
    let (arrays, n) = output_list(&src, pair);
    assert_eq!(arrays.len(), n);
    let docs = std::fs::read_to_string(root.join("docs/outputs.md")).unwrap();
    let section = &docs[docs.find("## tendon.npz").unwrap()..docs.find("## events.csv").unwrap()];
    for a in &arrays {
        assert!(
            section.contains(&format!("`{a}`")),
            "docs/outputs.md does not list `{a}`"
        );
    }
    let scene = case_scene(case);
    run_unchecked(&scene, out);
    let sc = loads(&std::fs::read_to_string(&scene).unwrap()).unwrap();
    let mut z = involve_viewer::npz::Npz::open(&out.join("tendon.npz")).unwrap();
    let mut want: Vec<String> = vec!["meta".into()];
    want.extend(fields);
    want.extend(arrays);
    assert_eq!(z.files(), want, "{case}");
    let meta = loads(&z.array("meta").unwrap().to_str().unwrap()).unwrap();
    let Json::Object(kv) = &meta else {
        panic!("{meta:?}")
    };
    assert_eq!(kv.last().map(|x| x.0.as_str()), Some(key), "{case}");
    // each entry its name, or (rung AD.5's `meta.forces`, as `meta.pins`) an object whose
    // `name` it is
    let Some(Json::Array(entries)) = meta.get(key) else {
        panic!("{case}: meta has no list {key}: {meta:?}")
    };
    let got: Vec<&str> = entries
        .iter()
        .map(|e| {
            e.as_str()
                .or_else(|| e.get("name").and_then(Json::as_str))
                .unwrap_or("")
        })
        .collect();
    assert_eq!(got, names, "{case}");
    assert!(
        meta.get("springs").is_none() && meta.get(other).is_none(),
        "{meta:?}"
    );
    (sc, z)
}

/// Rung X.5's screw columns through the binary, on the ladder's
/// `screw_lift` (a motor lifting a 2 kg nut through a right-hand thread of
/// p 2 mm on r 4 mm, mu 0.2): the fifteen fields untouched, then
/// `screw_turn` and `screw_torque`, named by the meta's last key, `screws`
/// (`["Nut"]`), and no joint spring's arrays (`x5_columns`).  Every frame
/// the turn is 2 pi q / p of the `q` column and the torque the `friction`
/// column's row over the turn per metre, 2 pi / p; 0 at frame 0.  And the
/// lifting torque splits as the textbook's: once the motor has come to its
/// speed, its torque (trajectory.npz's `motor_torque`) less the load's own,
/// W p / (2 pi), is the thread's friction torque, so the friction torque is
/// W r tan(lambda + phi) - W p / (2 pi), each from the scene.
#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "the screw's symbols as the doc names them (m, g, p, r, w, k)"
)]
fn a_screw_run_writes_its_turn_and_friction_torque_named_by_the_meta() {
    use std::f64::consts::PI;
    let out = scratch("screw-columns");
    let (sc, mut z) = x5_columns(
        "screw_lift",
        &out,
        "SCREW_FIELDS",
        "screws",
        &["Nut"],
        "joint_springs",
    );
    let nut = body_index(&sc, "Nut");
    let (m, p) = (
        number_at(&sc, &["bodies", &nut, "mass"]),
        number_at(&sc, &["bodies", &nut, "pitch"]),
    );
    let g = -number_at(&sc, &["scenario", "gravity", "2"]);
    let (mu, r) = (
        number_at(&sc, &["tendons", "joints", "0", "mu"]),
        number_at(&sc, &["tendons", "joints", "0", "radius"]),
    );
    let (_, t) = npz_col(&mut z, "t");
    let nf = t.len();
    let (_, q) = npz_col(&mut z, "q");
    let (_, fr) = npz_col(&mut z, "friction");
    let (ts, turn) = npz_col(&mut z, "screw_turn");
    let (tq, torque) = npz_col(&mut z, "screw_torque");
    assert_eq!((ts, tq), (vec![nf, 1], vec![nf, 1]));
    let k = 2.0 * PI / p;
    for f in 0..nf {
        assert!(
            (turn[f] - k * q[f]).abs() <= 1e-12 * k * q[f].abs().max(1e-3),
            "frame {f}"
        );
        assert!(
            (torque[f] * k - fr[f]).abs() <= 1e-12 * fr[f].abs().max(1.0),
            "frame {f}"
        );
    }
    assert_eq!(torque[0].to_bits(), 0, "no step at frame 0");
    let mut tz = involve_viewer::npz::Npz::open(&out.join("trajectory.npz")).unwrap();
    let (mshape, motor) = npz_col(&mut tz, "motor_torque");
    let nut = mshape[1] - 1;
    let w = m * g;
    let tan_l = p / (2.0 * PI * r);
    let lift = w * r * (tan_l.atan() + mu.atan()).tan();
    let (tau, fric) = (motor[(nf - 1) * mshape[1] + nut], torque[nf - 1]);
    println!(
        "lifting: motor {tau:e} N m = load W p / (2 pi) {:e} + friction {:e} (the textbook's \
         W r tan(lambda + phi) {lift:e}); turned {:e} rad",
        w / k,
        -fric,
        turn[nf - 1]
    );
    // the nut at its speed: the motor's line has settled (its time constant J_g w0 / T_s a few
    // milliseconds against the run's second), so the split holds to the solve's tolerance;
    // 1e-9 N m is a part in twenty million of the torque
    assert!(
        (tau - w / k + fric).abs() <= 1e-9,
        "{tau} against {} + {}",
        w / k,
        -fric
    );
    assert!(
        (-fric - (lift - w / k)).abs() <= 1e-9,
        "{fric} against {}",
        lift - w / k
    );
    let _ = std::fs::remove_dir_all(&out);
}

/// A chained run's tendon.npz members (rung AA.3): its last two the joints'
/// reactions, `JOINT_REACTION_FIELDS` in order, and the meta's last key
/// `reactions` (held where the meta is read); the members before them,
/// which the run wrote as before.
fn joint_reactions_last(src: &str, files: &[String]) -> Vec<String> {
    let (joint, count) = output_list(src, "JOINT_REACTION_FIELDS");
    assert_eq!(joint.len(), count);
    let n = files.len();
    assert_eq!(files[n - count..], joint[..], "{files:?}");
    files[..n - count].to_vec()
}

/// Rung X.5's joint spring columns through the binary, on the ladder's
/// `torsion_lid` (a lid on a damped torsion spring, rest 1.2 rad): the
/// fifteen fields untouched, then `joint_spring_moment` and
/// `joint_spring_q`, named by the meta's last key, `joint_springs`
/// (`["torsion"]`), and no screw's arrays, `spring_force` or
/// `meta.springs` (`x5_columns`).  Every frame its q is the lid's `q`
/// column to the bit and its moment the law k (q - q0) + c dq/dt on the
/// columns beside it, the rate the step's own (q1 - q) / h, which is the
/// `v` column (backward Euler's q1 = q + h v1), to the rounding of that
/// difference (1e-16 rad over h 5e-4 s, times c, far under 1e-12 N m); at
/// frame 0, no rate, k (0 - q0).
#[test]
fn a_joint_spring_run_writes_its_moment_and_coordinate_named_by_the_meta() {
    let out = scratch("joint-spring-columns");
    let (sc, mut z) = x5_columns(
        "torsion_lid",
        &out,
        "JOINT_SPRING_FIELDS",
        "joint_springs",
        &["torsion"],
        "screws",
    );
    let (ks, q0, damping) = (
        number_at(&sc, &["tendons", "springs", "0", "stiffness"]),
        number_at(&sc, &["tendons", "springs", "0", "rest"]),
        number_at(&sc, &["tendons", "springs", "0", "damping"]),
    );
    let (_, q) = npz_col(&mut z, "q");
    let (_, v) = npz_col(&mut z, "v");
    let (ms, moment) = npz_col(&mut z, "joint_spring_moment");
    let (qs, jq) = npz_col(&mut z, "joint_spring_q");
    assert_eq!(ms, qs);
    assert_eq!(ms[1], 1);
    for (f, (a, b)) in q.iter().zip(&jq).enumerate() {
        assert_eq!(a.to_bits(), b.to_bits(), "frame {f}");
        let rate = if f == 0 { 0.0 } else { v[f] };
        let law = ks * (b - q0) + damping * rate;
        assert!(
            (moment[f] - law).abs() <= 1e-12,
            "frame {f}: {} against {law}",
            moment[f]
        );
    }
    assert!(
        (moment[0] - ks * (0.0 - q0)).abs() <= 1e-15,
        "{}",
        moment[0]
    );
    let n = moment.len();
    println!(
        "the lid: moment {} N m at the lay, {} at the end (k (q - q0) {} + c v {}), q {}",
        moment[0],
        moment[n - 1],
        ks * (jq[n - 1] - q0),
        damping * v[n - 1],
        jq[n - 1]
    );
    let _ = std::fs::remove_dir_all(&out);
}

// ---- rung Y.6 (goal-v1.15.0's item 4): a contact's columns and its events ----

/// Rung Y.6's columns and events through the binary, on the ladder's
/// `contact_pin_slot` (a driver's pin in a follower's bore, its clearance
/// 0.5 mm, the driver turned on an angle table that reverses at 0.5 s,
/// the follower held by a drag): the fifteen fields untouched, then
/// `contact_normal` and `contact_gap` (F x 1) and `contact_friction` and
/// `contact_point` (F x 1 x 3), named by the meta's last key, `contacts`
/// (`["pin_in_slot"]`), no screw's or joint spring's arrays (`x5_columns`).
/// The columns against the law: the normal force never negative and 0 at
/// frame 0, the gap held within a nanometre wherever the force is above
/// zero (the row holds it to `GAP_HOLD`), and the friction zero at every
/// frame (the pin's two friction rows are null rows, Y.4: neither slide
/// moves along them).  events.csv holds `contact_close`, `contact_open`,
/// `contact_close` (the pin on the forward wall, let go at the reversal,
/// across the dead travel 2 (R - r) onto the other), on the driver, each
/// close's `normal` the `contact_normal` of its frame to the row's six
/// digits; summary.md counts them; and `docs/outputs.md` shows these rows,
/// to the byte.
#[test]
fn a_contact_run_writes_its_columns_and_its_close_and_open_rows() {
    let out = scratch("contact-columns");
    let (sc, mut z) = x5_columns(
        "contact_pin_slot",
        &out,
        "CONTACT_FIELDS",
        "contacts",
        &["pin_in_slot"],
        "screws",
    );
    assert!(z.files().iter().all(|f| !f.starts_with("joint_spring")));
    let rate = number_at(&sc, &["scenario", "output_rate"]);
    let (_, t) = npz_col(&mut z, "t");
    let nf = t.len();
    let (ns, normal) = npz_col(&mut z, "contact_normal");
    let (gs, gap) = npz_col(&mut z, "contact_gap");
    let (fs, friction) = npz_col(&mut z, "contact_friction");
    let (ps, point) = npz_col(&mut z, "contact_point");
    assert_eq!((ns, gs), (vec![nf, 1], vec![nf, 1]));
    assert_eq!((fs, ps), (vec![nf, 1, 3], vec![nf, 1, 3]));
    assert_eq!(point.len(), 3 * nf);
    assert_eq!(normal[0].to_bits(), 0, "no step at frame 0");
    for f in 0..nf {
        assert!(normal[f] >= 0.0, "frame {f}: {}", normal[f]);
        if normal[f] > 0.0 {
            assert!(gap[f].abs() <= 1e-9, "frame {f}: {}", gap[f]);
        }
    }
    assert!(friction.iter().all(|&x| x == 0.0), "the null rows");
    let events = std::fs::read_to_string(out.join("events.csv")).unwrap();
    let rows: Vec<&str> = events.lines().skip(1).collect();
    let kinds: Vec<&str> = rows.iter().filter_map(|r| r.split(',').nth(1)).collect();
    assert_eq!(
        kinds,
        ["contact_close", "contact_open", "contact_close"],
        "{events}"
    );
    for row in &rows {
        println!("{row}");
        assert!(row.contains(",Driver,contact=pin_in_slot gap="), "{row}");
        let at: f64 = row.split(',').next().unwrap().parse().unwrap();
        let f = (at * rate).round();
        assert!((f / rate - at).abs() <= 1e-9, "{row}: at a frame");
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a frame index, a small whole number"
        )]
        let f = f as usize;
        if let Some((_, n)) = row.split_once(" normal=") {
            let n: f64 = n.split(' ').next().unwrap().parse().unwrap();
            assert!(
                (n - normal[f]).abs() <= 1e-5 * normal[f],
                "{row}: contact_normal {}",
                normal[f]
            );
        } else {
            assert!(normal[f] == 0.0 && normal[f - 1] > 0.0, "{row}");
        }
    }
    let summary = std::fs::read_to_string(out.join("summary.md")).unwrap();
    assert!(
        summary.contains("contact_close x 2, contact_open x 1")
            && summary.contains("\n## contact_close\n")
            && summary.contains("\n## contact_open\n"),
        "{summary}"
    );
    let docs =
        std::fs::read_to_string(involve_testkit::repo_root().join("docs/outputs.md")).unwrap();
    let block = rows.join("\n");
    assert!(
        docs.contains(&format!("\n{block}\n")),
        "docs/outputs.md's contact rows are not this run's:\n{block}"
    );
    let _ = std::fs::remove_dir_all(&out);
}

/// Rung Y.6's `contact_past` through the binary, on the design check's
/// `tests/design/contact/past` (a collar's point on a land, 1.5 um past it
/// at the scene's pose, which the check refuses and a run not enforcing it
/// starts): one row at time 0 with its gap, on the collar's body (`body_a`),
/// as `joint_past_stop` is on the stop's twin `tests/design/stop/past`;
/// and the row `docs/outputs.md` shows is this run's, to the byte.
#[test]
fn a_contact_past_at_the_start_is_one_contact_past_row() {
    let root = involve_testkit::repo_root();
    let out = scratch("contact-past");
    let (code, stdout) = involve(&[
        "run",
        "--quiet",
        root.join("tests/design/contact/past/scene.json")
            .to_str()
            .unwrap(),
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(code, 0, "{stdout}");
    let events = std::fs::read_to_string(out.join("events.csv")).unwrap();
    let rows: Vec<&str> = events
        .lines()
        .filter(|l| l.split(',').nth(1) == Some("contact_past"))
        .collect();
    assert_eq!(
        rows,
        ["0.000000,contact_past,B,contact=collar_on_land gap=-1.5e-06"],
        "{events}"
    );
    let docs = std::fs::read_to_string(root.join("docs/outputs.md")).unwrap();
    assert!(
        docs.contains(&format!("\n{}\n", rows[0])),
        "docs/outputs.md's contact_past row is not this run's: {}",
        rows[0]
    );
    let _ = std::fs::remove_dir_all(&out);
}

// ---- rung Z.3 (goal-v1.16.0's item 1): a law's force and reaction ----

/// Rung Z.3's columns through the binary, on the ladder's `ratchet_hold`
/// (two wheels each loaded back into a pawl's tooth, one under the
/// holding moment and one over it): the fifteen fields untouched, then
/// `law_force` and `law_reaction` (F x 2, the output crate's `LAW_FIELDS`),
/// named by the meta's last key, `laws` (`["hold", "slip"]`), no
/// contact's arrays (`x5_columns`).  Both laws are `">="`, so each frame's
/// force on the pawl is never negative, and 0 at frame 0 (no step); a
/// pawl pressed on its tooth turns its wheel forward through the tooth's
/// slope, so wherever the force is above zero the reaction is too (the
/// load turns each wheel back into a face, `-f'` > 0 there, and the foot's
/// two rows share it); and the holding wheel's reaction at the end is its
/// load's moment, which `ladders.rs` holds to the closed form.
///
/// Rung Z.4: `law_gap`, `law_opens` and `law_closes` after them (F x 2
/// each): wherever a pawl is pressed (its force above zero) its gap is held
/// within `solver.gap_hold`; the counts are whole, never fall, and each
/// law's closes trail its opens by none or one (both pawls seated at the
/// lay, so a spell starts with an open); and the slipping pawl, which
/// rides over its tooth and lands at the next foot, opens and closes.
///
/// Rung Z.5: the laws are frictionless (no `mu`, and the friction table
/// none), so the run writes no `law_friction` (`x5_columns` holds the
/// arrays to `LAW_FIELDS` alone).
#[test]
fn a_law_run_writes_its_force_and_reaction_named_by_the_meta() {
    let out = scratch("law-columns");
    let (_, mut z) = x5_columns(
        "ratchet_hold",
        &out,
        "LAW_FIELDS",
        "laws",
        &["hold", "slip"],
        "contacts",
    );
    assert!(z.files().iter().all(|f| !f.starts_with("contact_")));
    let (_, t) = npz_col(&mut z, "t");
    let nf = t.len();
    let (fs, force) = npz_col(&mut z, "law_force");
    let (rs, reaction) = npz_col(&mut z, "law_reaction");
    assert_eq!((fs, rs), (vec![nf, 2], vec![nf, 2]));
    assert_eq!(
        (force[0].to_bits(), force[1].to_bits()),
        (0, 0),
        "no step at frame 0"
    );
    for (f, (&a, &b)) in force.iter().zip(&reaction).enumerate() {
        assert!(a >= 0.0, "frame {}, law {}: {a}", f / 2, f % 2);
        if a > 0.0 {
            assert!(
                b > 0.0,
                "frame {}, law {}: {a} on the pawl, {b} on the wheel",
                f / 2,
                f % 2
            );
        }
    }
    assert!(force.iter().any(|&x| x > 0.0), "the pawls pressed");
    let (gs, gap) = npz_col(&mut z, "law_gap");
    let (os, opens) = npz_col(&mut z, "law_opens");
    let (cs, closes) = npz_col(&mut z, "law_closes");
    assert_eq!((gs, os, cs), (vec![nf, 2], vec![nf, 2], vec![nf, 2]));
    let hold = 1e-12;
    for (f, (&a, &g)) in force.iter().zip(&gap).enumerate() {
        assert!(
            a <= 0.0 || g <= hold,
            "frame {}, law {}: pressed with {a} at a gap of {g}",
            f / 2,
            f % 2
        );
    }
    for k in 0..2 {
        let col = |x: &[f64]| x.iter().skip(k).step_by(2).copied().collect::<Vec<f64>>();
        let (o, c) = (col(&opens), col(&closes));
        for f in 0..nf {
            assert!(
                o[f].fract() == 0.0 && c[f].fract() == 0.0 && (0.0..=1.0).contains(&(o[f] - c[f])),
                "frame {f}, law {k}: {} opens, {} closes",
                o[f],
                c[f]
            );
            assert!(
                f == 0 || (o[f] >= o[f - 1] && c[f] >= c[f - 1]),
                "frame {f}, law {k}"
            );
        }
        println!("law {k}: {} opens, {} closes", o[nf - 1], c[nf - 1]);
    }
    let slip = |x: &[f64]| x[2 * (nf - 1) + 1];
    assert!(
        slip(&opens) >= 1.0 && slip(&closes) >= 1.0,
        "the slipping pawl rides over its tooth and lands"
    );
    println!(
        "the hold: force {} N m on its pawl and {} N m on its wheel at the end",
        force[2 * (nf - 1)],
        reaction[2 * (nf - 1)]
    );
    let _ = std::fs::remove_dir_all(&out);
}

// ---- rung Z.5 (goal-v1.16.0's item 4): a law's events, and its friction where it has a mu ----

/// The frame a time at a frame of `rate` frames a second is (a small whole
/// number).
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a frame index, a small whole number"
)]
fn frame_of(t: f64, rate: f64) -> usize {
    (t * rate).round() as usize
}

/// The value of `key=` in an events.csv row's last field.
fn row_value<'a>(row: &'a str, key: &str) -> Option<&'a str> {
    row.splitn(4, ',')
        .nth(3)?
        .split(' ')
        .find_map(|kv| kv.strip_prefix(key)?.strip_prefix('='))
}

/// A law case's run (rung Z.5): tendon.npz's arrays are the fifteen fields
/// then each of `lists` (`crates/output/src/tendon.rs`'s, in order), each
/// array named under docs/outputs.md's tendon.npz, and `meta.laws` its
/// laws' names, the meta's last key.
fn law_columns(
    case: &str,
    out: &Path,
    lists: &[&str],
    names: &[&str],
) -> (Json, involve_viewer::npz::Npz) {
    let root = involve_testkit::repo_root();
    let src = std::fs::read_to_string(root.join("crates/output/src/tendon.rs")).unwrap();
    let docs = std::fs::read_to_string(root.join("docs/outputs.md")).unwrap();
    let section = &docs[docs.find("## tendon.npz").unwrap()..docs.find("## events.csv").unwrap()];
    let mut want: Vec<String> = vec!["meta".into()];
    for list in std::iter::once(&"FIELDS").chain(lists) {
        let (arrays, n) = output_list(&src, list);
        assert_eq!(arrays.len(), n, "{list}");
        for a in &arrays {
            assert!(
                section.contains(&format!("`{a}`")),
                "docs/outputs.md: `{a}`"
            );
        }
        want.extend(arrays);
    }
    let scene = case_scene(case);
    run_unchecked(&scene, out);
    let sc = loads(&std::fs::read_to_string(&scene).unwrap()).unwrap();
    let mut z = involve_viewer::npz::Npz::open(&out.join("tendon.npz")).unwrap();
    assert_eq!(z.files(), want, "{case}");
    let meta = loads(&z.array("meta").unwrap().to_str().unwrap()).unwrap();
    let Json::Object(kv) = &meta else {
        panic!("{meta:?}")
    };
    assert_eq!(kv.last().map(|x| x.0.as_str()), Some("laws"), "{case}");
    assert_eq!(
        meta.get("laws"),
        Some(&Json::Array(
            names.iter().map(|x| Json::Str((*x).into())).collect()
        ))
    );
    (sc, z)
}

/// Rung Z.5's `law_open` and `law_close` through the binary, on the
/// ladder's `cam_liftoff` (two cams on one table at `(1 -+ eps) omega*`,
/// each with its spring-returned follower): tendon.npz's arrays are the
/// fifteen fields and `LAW_FIELDS` (both laws frictionless: no
/// `law_friction`), named by `meta.laws` (`["slow", "fast"]`); events.csv
/// holds the fast follower's lift-off near the rise's top and its landing,
/// on `Fast`, each naming its law, at a step's time (a whole number of the
/// scene's steps) and not a frame's, between the two frames whose
/// `law_opens` (and `law_closes`) differ by one, and the close's `tooth`
/// None (a table without a period); summary.md counts them; and
/// `docs/outputs.md` shows these rows, to the byte.
#[test]
fn a_law_run_writes_its_open_and_close_rows_at_the_step() {
    let out = scratch("law-events");
    let (sc, mut z) = law_columns(
        "cam_liftoff",
        &out,
        &["SPRING_FIELDS", "LAW_FIELDS"],
        &["slow", "fast"],
    );
    let rate = number_at(&sc, &["scenario", "output_rate"]);
    let step = number_at(&sc, &["tendons", "settings", "step"]);
    let (_, opens) = npz_col(&mut z, "law_opens");
    let (_, closes) = npz_col(&mut z, "law_closes");
    let events = std::fs::read_to_string(out.join("events.csv")).unwrap();
    let rows: Vec<&str> = events
        .lines()
        .skip(1)
        .filter(|r| r.split(',').nth(1).is_some_and(|k| k.starts_with("law_")))
        .collect();
    let kinds: Vec<&str> = rows.iter().filter_map(|r| r.split(',').nth(1)).collect();
    assert_eq!(kinds, ["law_open", "law_close"], "{events}");
    for (row, col) in rows.iter().zip([&opens, &closes]) {
        println!("{row}");
        assert!(row.contains(",Fast,law=fast q_a="), "{row}");
        let at: f64 = row.split(',').next().unwrap().parse().unwrap();
        // at a step (six decimals: the step 1e-4 s is exact in them)
        assert!(((at / step).round() * step - at).abs() <= 1e-9, "{row}");
        // the count of the fast law (column 1) steps by one between the frames either side
        let f = frame_of((at * rate).ceil() / rate, rate);
        assert!(
            (col[2 * f + 1] - col[2 * (f - 1) + 1]).to_bits() == 1f64.to_bits()
                && col[2 * (f - 1)].to_bits() == 0,
            "{row}: frames {} and {f}",
            f - 1
        );
    }
    assert_eq!(row_value(rows[1], "tooth"), Some("None"), "{}", rows[1]);
    assert_eq!(row_value(rows[0], "tooth"), None, "{}", rows[0]);
    let first: f64 = row_value(rows[0], "q_a").unwrap().parse().unwrap();
    assert!(first < std::f64::consts::FRAC_PI_2, "{}", rows[0]);
    let summary = std::fs::read_to_string(out.join("summary.md")).unwrap();
    assert!(
        summary.contains("law_open x 1, law_close x 1")
            && summary.contains("\n## law_open\n")
            && summary.contains("\n## law_close\n"),
        "{summary}"
    );
    let docs =
        std::fs::read_to_string(involve_testkit::repo_root().join("docs/outputs.md")).unwrap();
    let block = rows.join("\n");
    assert!(
        docs.contains(&format!("\n{block}\n")),
        "docs/outputs.md's law rows are not this run's:\n{block}"
    );
    let _ = std::fs::remove_dir_all(&out);
}

/// Rung Z.5's `law_friction` where a law has a `mu`, and the clicks as
/// rows: the ladder's `ratchet_clicks_mu` (a wheel of 12 teeth driven two
/// whole turns under a pawl with mu 0.2 at its tip) writes the fifteen
/// fields, `LAW_FIELDS`, then `LAW_FRICTION_FIELDS` last, named by
/// `meta.laws` (`["pawl"]`); its friction is nonzero where the pawl rides
/// a back.  events.csv holds n z = 24 `law_close` rows, each after a
/// `law_open`, on the pawl, their `tooth`s 24 consecutive whole numbers
/// (each click on the next tooth), and as many as the run's last
/// `law_closes`.
#[test]
fn a_rough_law_run_writes_law_friction_and_a_close_a_tooth() {
    let out = scratch("law-friction");
    let (_, mut z) = law_columns(
        "ratchet_clicks_mu",
        &out,
        &["JOINT_SPRING_FIELDS", "LAW_FIELDS", "LAW_FRICTION_FIELDS"],
        &["pawl"],
    );
    let (_, t) = npz_col(&mut z, "t");
    let nf = t.len();
    let (fs, friction) = npz_col(&mut z, "law_friction");
    assert_eq!(fs, vec![nf, 1]);
    assert!(friction.iter().any(|&x| x != 0.0), "the pawl's tip rubs");
    let (_, closes) = npz_col(&mut z, "law_closes");
    let events = std::fs::read_to_string(out.join("events.csv")).unwrap();
    let rows: Vec<&str> = events
        .lines()
        .skip(1)
        .filter(|r| r.split(',').nth(1).is_some_and(|k| k.starts_with("law_")))
        .collect();
    let (z_teeth, turns) = (12, 2);
    assert_eq!(rows.len(), 2 * z_teeth * turns, "{events}");
    let mut teeth = Vec::new();
    for pair in rows.chunks(2) {
        assert!(pair[0].contains(",law_open,"), "{pair:?}");
        assert!(pair[1].contains(",law_close,"), "{pair:?}");
        for r in pair {
            assert!(r.contains(",law=pawl q_a="), "{r}");
        }
        let n: i64 = row_value(pair[1], "tooth").unwrap().parse().unwrap();
        teeth.push(n);
    }
    for w in teeth.windows(2) {
        assert_eq!(w[1], w[0] + 1, "{teeth:?}");
    }
    #[expect(clippy::cast_precision_loss, reason = "24 clicks, exact")]
    let clicks = teeth.len() as f64;
    assert!((closes[nf - 1] - clicks).abs() == 0.0, "{}", closes[nf - 1]);
    println!(
        "{} clicks, teeth {} to {}; law_friction from {} to {} N",
        teeth.len(),
        teeth[0],
        teeth[teeth.len() - 1],
        friction.iter().copied().fold(f64::INFINITY, f64::min),
        friction.iter().copied().fold(f64::NEG_INFINITY, f64::max)
    );
    let _ = std::fs::remove_dir_all(&out);
}

// ---- rung AA.3 (goal-v1.17.0's item 5): the joints' reactions ----

/// Rung AA.3's arrays through the binary, on the ladder's `chain_reactions`
/// (a two-link chain held level by two cords from the frame): the fifteen
/// fields untouched, then `reaction_force` and `reaction_moment`, F x
/// bodies x 3, every body of the scene in its order named by the meta's
/// last key, `reactions`, and no `reaction_omits` (nothing in the scene
/// acts but through a point the pass resolves).  The arrays against the
/// force balance: the cords are internal to the scene's bodies, so what the
/// world's joints carry together (`Frame`'s and `Link1`'s, the bodies
/// without a parent) is the bodies' weight less their momentum's rate,
/// `(m1 + m2) g` up exactly at frame 0, the lay's statics, and to the
/// settled chain's `newton_tol` scale at the run's end; `Link2`'s is
/// `Link1`'s on it, internal to the sum, so it is not in it.  `docs/outputs.md`
/// lists both arrays and the meta's two keys.  A run with neither a chain
/// nor a pin writes neither array nor key: every other columns test here
/// holds its file's members and meta whole (`x5_columns`, the laws').
#[test]
fn a_chained_run_writes_its_joints_reactions_named_by_the_meta() {
    let root = involve_testkit::repo_root();
    let out = scratch("joint-reactions");
    let (sc, mut z) = x5_columns(
        "chain_reactions",
        &out,
        "JOINT_REACTION_FIELDS",
        "reactions",
        &["Frame", "Link1", "Link2"],
        "reaction_omits",
    );
    let docs = std::fs::read_to_string(root.join("docs/outputs.md")).unwrap();
    for key in ["`meta.reactions`", "`meta.reaction_omits`"] {
        assert!(docs.contains(key), "docs/outputs.md does not name {key}");
    }
    let g = -number_at(&sc, &["scenario", "gravity", "2"]);
    let weight =
        (number_at(&sc, &["bodies", "1", "mass"]) + number_at(&sc, &["bodies", "2", "mass"])) * g;
    let (_, t) = npz_col(&mut z, "t");
    let nf = t.len();
    let (fs, force) = npz_col(&mut z, "reaction_force");
    let (ms, moment) = npz_col(&mut z, "reaction_moment");
    assert_eq!((fs.clone(), ms), (vec![nf, 3, 3], vec![nf, 3, 3]));
    assert!(force.iter().chain(&moment).all(|x| x.is_finite()));
    // the world's joints together at frame f: Frame's (body 0) and Link1's (body 1)
    let world = |f: usize, k: usize| force[9 * f + k] + force[9 * f + 3 + k];
    let lay = [world(0, 0), world(0, 1), world(0, 2)];
    println!("the world's joints at the lay: {lay:?} N, (m1 + m2) g = {weight} N");
    // the statics to rounding: a sum of a few forces of the weight's size, four doubles of it
    let ulps = 4.0 * f64::EPSILON * weight;
    assert!(
        lay[0].abs() <= ulps && lay[1].abs() <= ulps && (lay[2] - weight).abs() <= ulps,
        "{lay:?}"
    );
    // settled: the ladder case holds each of the three terms (Link1's reaction and the two
    // cords' pulls on Frame) to `newton_tol` plus the cords' tilt, 1.6e-6 N there, about a
    // millionth of the weight; the sum to that millionth
    let end = [world(nf - 1, 0), world(nf - 1, 1), world(nf - 1, 2)];
    println!("at the end, settled: {end:?} N");
    assert!(
        end[0].abs() <= 1e-6 * weight
            && end[1].abs() <= 1e-6 * weight
            && (end[2] - weight).abs() <= 1e-6 * weight,
        "{end:?}"
    );
    let _ = std::fs::remove_dir_all(&out);
}

// ---- rung AB.5 (1.18.0's item 4): a closed cord's outputs and its slip event ----

/// A meta's string list under `k`, or None where the meta has no `k`.
fn meta_names(meta: &Json, k: &str) -> Option<Vec<String>> {
    match meta.get(k)? {
        Json::Array(a) => Some(a.iter().map(|x| x.as_str().unwrap().to_string()).collect()),
        other => panic!("meta.{k}: {other:?}"),
    }
}

/// Rung AB.5 (goal-v1.18.0's item 4), through the binary on `belt_slip`
/// (two belts, `hold` and `slip`, each two wraps on fixed centres at
/// `pretension` T0, Small's motor ramped under and over the capstan limit):
///
/// - tendon.npz writes the fifteen `FIELDS` alone, a closed cord's n
///   segments' `tension`, `length`, `rest` and n nodes' `theta`, `s`,
///   `slide`, named by `meta.segments` (`cord:j`, j < n), `meta.nodes` and
///   `meta.inner_nodes` (every node from 0), and `meta.closed` naming both
///   belts; each belt's two sides are its two segments, and on fixed
///   centres with equal spans their tensions sum to 2 T0 at every frame
///   (AB.0-derive section 6, `sum L0_j T_j = T0 L`) to the stretch's
///   share of the step's resolution;
/// - trajectory.npz's meta marks each belt `closed`, and its points close
///   the loop: a belt's last point is its first's place at every frame;
/// - events.csv holds one `route_slip` row, the slip belt's, at Small, and
///   the row `docs/outputs.md` shows is this run's to the byte; summary.md
///   counts it; `hold` slides 0 m and `slip` its event's slide and more;
/// - an open cord's run (`capstan_slip`, its cord running over its post)
///   has no `closed` in either meta and no `route_slip`.
#[test]
#[expect(
    clippy::too_many_lines,
    clippy::many_single_char_names,
    clippy::similar_names,
    reason = "one reading of one run's three files, then the open run's, in the arrays' own \
              names and the laws' symbols"
)]
fn a_closed_cord_run_writes_n_segments_and_nodes_and_one_slip_event() {
    let root = involve_testkit::repo_root();
    let scene = case_scene("belt_slip");
    let out = scratch("belt-slip");
    run_unchecked(&scene, &out);
    let sc = loads(&std::fs::read_to_string(&scene).unwrap()).unwrap();
    let t0 = number_at(&sc, &["tendons", "cables", "0", "pretension"]);
    let src = std::fs::read_to_string(root.join("crates/output/src/tendon.rs")).unwrap();
    let (fields, _) = output_list(&src, "FIELDS");
    let mut z = involve_viewer::npz::Npz::open(&out.join("tendon.npz")).unwrap();
    let mut files = z.files();
    files.retain(|f| f != "meta");
    assert_eq!(files, fields, "a belt adds no array");
    let meta = loads(&z.array("meta").unwrap().to_str().unwrap()).unwrap();
    let names = |k: &str| meta_names(&meta, k).unwrap();
    assert_eq!(names("closed"), ["hold", "slip"]);
    assert_eq!(names("segments"), ["hold:0", "hold:1", "slip:0", "slip:1"]);
    assert_eq!(
        names("nodes"),
        [
            "hold:0:wrap:SmallHold",
            "hold:1:wrap:LargeHold",
            "slip:0:wrap:SmallSlip",
            "slip:1:wrap:LargeSlip"
        ]
    );
    assert_eq!(
        names("inner_nodes"),
        ["hold:0", "hold:1", "slip:0", "slip:1"]
    );
    let (_, t) = npz_col(&mut z, "t");
    let nf = t.len();
    for k in ["tension", "length", "rest", "theta", "s", "slide"] {
        let (shape, v) = npz_col(&mut z, k);
        assert_eq!(shape, [nf, 4], "{k}");
        assert!(v.iter().all(|x| x.is_finite()), "{k}");
    }
    let (_, tension) = npz_col(&mut z, "tension");
    let (_, slide) = npz_col(&mut z, "slide");
    // the two sides: T1 + T2 = 2 T0 on fixed centres while the two segments' rest lengths are
    // equal, both taut: the held belt at every frame, the slip belt until it slides (its rest
    // lengths then part, and the relation is the weighted sum L0_j T_j = T0 L)
    let (_, rest) = npz_col(&mut z, "rest");
    let equal = |f: usize, j: usize| rest[4 * f + j].to_bits() == rest[4 * f + j + 1].to_bits();
    let side = |f: usize, j: usize| (tension[4 * f + j] + tension[4 * f + j + 1] - 2.0 * t0).abs();
    let held = (0..nf).map(|f| side(f, 0)).fold(0.0f64, f64::max);
    let before: Vec<usize> = (0..nf).take_while(|&f| equal(f, 2)).collect();
    let slip = before.iter().map(|&f| side(f, 2)).fold(0.0f64, f64::max);
    println!(
        "T1 + T2 - 2 T0: hold's worst {held:e} N over {nf} frames, slip's {slip:e} N over the {} \
         frames before it slides",
        before.len()
    );
    assert!(
        (0..nf).all(|f| equal(f, 0)),
        "the held belt's rest lengths stay equal"
    );
    // the solve's resolution: each tension to newton_tol-sized residuals, far under a
    // billionth of 2 T0
    assert!(held <= 1e-9 * t0 && slip <= 1e-9 * t0, "{held:e} {slip:e}");
    assert!(
        before.len() > nf / 4 && before.len() < nf,
        "the slip belt slides mid-run"
    );
    let last = |j: usize| slide[4 * (nf - 1) + j];
    println!(
        "slide at the end: hold {:e} {:e} m, slip {:e} {:e} m",
        last(0),
        last(1),
        last(2),
        last(3)
    );
    assert!(last(0).abs() < 1e-9 && last(1).abs() < 1e-9 && last(3).abs() < 1e-9);
    assert!(last(2) > 1e-4, "Small slips under the slip belt");
    // trajectory.npz: each belt `closed`, its points closing the loop
    let mut tr = involve_viewer::npz::Npz::open(&out.join("trajectory.npz")).unwrap();
    let tmeta = loads(&tr.array("meta").unwrap().to_str().unwrap()).unwrap();
    let Some(Json::Array(cables)) = tmeta.get("cables") else {
        panic!("{tmeta:?}")
    };
    let (xs, x) = npz_col(&mut tr, "x");
    let np = xs[1];
    for c in cables {
        assert_eq!(c.get("closed"), Some(&Json::Bool(true)), "{c:?}");
        let index = |k: &str| match c.get(k) {
            Some(Json::Int(i)) => usize::try_from(*i).unwrap(),
            other => panic!("{k}: {other:?}"),
        };
        let (a, b) = (index("start"), index("end"));
        for f in 0..nf {
            let p = |i: usize| &x[3 * (np * f + i)..3 * (np * f + i) + 3];
            assert_eq!(p(a), p(b - 1), "frame {f}: {c:?} closes");
        }
    }
    // events.csv: one route_slip, the slip belt's, at Small
    let events = std::fs::read_to_string(out.join("events.csv")).unwrap();
    let rows: Vec<&str> = events
        .lines()
        .filter(|l| l.split(',').nth(1) == Some("route_slip"))
        .collect();
    assert_eq!(rows.len(), 1, "{events}");
    let row = rows[0];
    println!("{row}");
    assert!(
        row.contains(",route_slip,slip/SmallSlip,node=0 ratio="),
        "{row}"
    );
    let summary = std::fs::read_to_string(out.join("summary.md")).unwrap();
    assert!(
        summary.contains("route_slip x 1") && summary.contains("\n## route_slip\n"),
        "{summary}"
    );
    let docs = std::fs::read_to_string(root.join("docs/outputs.md")).unwrap();
    assert!(
        docs.contains(&format!("\n{row}\n")),
        "docs/outputs.md's route_slip row is not this run's: {row}"
    );
    let _ = std::fs::remove_dir_all(&out);
    // an open cord slipping over its post: no `closed`, no route_slip
    let open = scratch("capstan-slip");
    run_unchecked(&case_scene("capstan_slip"), &open);
    let mut z = involve_viewer::npz::Npz::open(&open.join("tendon.npz")).unwrap();
    let meta = loads(&z.array("meta").unwrap().to_str().unwrap()).unwrap();
    assert_eq!(meta_names(&meta, "closed"), None);
    let (_, slide) = npz_col(&mut z, "slide");
    assert!(slide.iter().any(|s| s.abs() > 1e-4), "the open cord runs");
    let mut tr = involve_viewer::npz::Npz::open(&open.join("trajectory.npz")).unwrap();
    let tmeta = loads(&tr.array("meta").unwrap().to_str().unwrap()).unwrap();
    let Some(Json::Array(cables)) = tmeta.get("cables") else {
        panic!("{tmeta:?}")
    };
    assert!(cables.iter().all(|c| c.get("closed").is_none()));
    let events = std::fs::read_to_string(open.join("events.csv")).unwrap();
    assert!(!events.contains("route_slip"), "{events}");
    let _ = std::fs::remove_dir_all(&open);
}

// ---- rung AC.7 (goal-v1.19.0's item 4): the coordinates of a joint of more than one ----

/// The quaternion (x, y, z, w) of frame f's body b in trajectory.npz's `Q` (F x nb x 4).
fn quat_at(q: &[f64], nb: usize, f: usize, b: usize) -> [f64; 4] {
    let i = (f * nb + b) * 4;
    [q[i], q[i + 1], q[i + 2], q[i + 3]]
}

/// Frame f's body b's vector in a F x nb x 3 array (`X`, `V`, `W`).
fn vec_at(a: &[f64], nb: usize, f: usize, b: usize) -> [f64; 3] {
    let i = (f * nb + b) * 3;
    [a[i], a[i + 1], a[i + 2]]
}

/// A quaternion's conjugate, its inverse for a unit one.
fn conj(u: [f64; 4]) -> [f64; 4] {
    [-u[0], -u[1], -u[2], u[3]]
}

/// v turned by the unit quaternion u, `u (v, 0) u*`.
fn rotate(u: [f64; 4], v: [f64; 3]) -> [f64; 3] {
    let r = involve_geom::pose::quat_mul(
        involve_geom::pose::quat_mul(u, [v[0], v[1], v[2], 0.0]),
        conj(u),
    );
    [r[0], r[1], r[2]]
}

/// The largest component of a - b, two quaternions taken as the same turn
/// (u and -u are one rotation).
fn turn_diff(a: [f64; 4], b: [f64; 4]) -> f64 {
    let d = |s: f64| (0..4).map(|k| (a[k] - s * b[k]).abs()).fold(0.0, f64::max);
    d(1.0).min(d(-1.0))
}

/// The largest component of a - b.
fn vec_diff(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|k| (a[k] - b[k]).abs()).fold(0.0, f64::max)
}

/// A run's tendon.npz `q`, `v`, `drive` (each F x nq, flat), its meta, and
/// trajectory.npz's `Q`, `W`, `X`, `V`, `angle` and body names.
struct Coords {
    nq: usize,
    nb: usize,
    t: Vec<f64>,
    q: Vec<f64>,
    v: Vec<f64>,
    drive: Vec<f64>,
    meta: Json,
    tq: Vec<f64>,
    tw: Vec<f64>,
    tx: Vec<f64>,
    tv: Vec<f64>,
    angle: Vec<f64>,
    bodies: Vec<String>,
}

impl Coords {
    fn read(out: &Path) -> Coords {
        let mut z = involve_viewer::npz::Npz::open(&out.join("tendon.npz")).unwrap();
        let meta = loads(&z.array("meta").unwrap().to_str().unwrap()).unwrap();
        let (_, t) = npz_col(&mut z, "t");
        let (qs, q) = npz_col(&mut z, "q");
        let (vs, v) = npz_col(&mut z, "v");
        let (ds, drive) = npz_col(&mut z, "drive");
        let nq = qs[1];
        assert_eq!((qs.clone(), vs, ds), (qs.clone(), qs.clone(), qs));
        let mut tr = involve_viewer::npz::Npz::open(&out.join("trajectory.npz")).unwrap();
        let tmeta = loads(&tr.array("meta").unwrap().to_str().unwrap()).unwrap();
        let bodies = meta_names(&tmeta, "bodies").unwrap();
        let (_, tq) = npz_col(&mut tr, "Q");
        let (_, tw) = npz_col(&mut tr, "W");
        let (_, tx) = npz_col(&mut tr, "X");
        let (_, tv) = npz_col(&mut tr, "V");
        let (_, angle) = npz_col(&mut tr, "angle");
        Coords {
            nq,
            nb: bodies.len(),
            t,
            q,
            v,
            drive,
            meta,
            tq,
            tw,
            tx,
            tv,
            angle,
            bodies,
        }
    }

    /// The first column of `name` (`meta.coords`' index of it).
    fn col(&self, name: &str) -> usize {
        meta_names(&self.meta, "coords")
            .unwrap()
            .iter()
            .position(|c| c == name)
            .unwrap_or_else(|| panic!("{name} in meta.coords"))
    }

    fn body(&self, name: &str) -> usize {
        self.bodies.iter().position(|b| b == name).unwrap()
    }

    /// Frame f's three columns from `c`, of `q` or `v`.
    fn three(a: &[f64], nq: usize, f: usize, c: usize) -> [f64; 3] {
        [a[f * nq + c], a[f * nq + c + 1], a[f * nq + c + 2]]
    }
}

/// A body's axis (or its scene quaternion) read from the scene's JSON, by name.
fn body_field(sc: &Json, name: &str, key: &str) -> Option<Vec<f64>> {
    let Some(Json::Array(bs)) = sc.get("bodies") else {
        panic!("bodies")
    };
    let b = bs
        .iter()
        .find(|b| b.get("name").and_then(Json::as_str) == Some(name))?;
    match b.get(key)? {
        Json::Array(v) => Some(v.iter().map(|x| x.as_f64().unwrap()).collect()),
        _ => None,
    }
}

/// Rung AC.7's columns through the binary, on the scene crate's fixture of every
/// kind (`crates/scene/tests/fixtures/joints_scene.json`: a universal, `Cross`, under two
/// angle tables; a ball, `Socket`, on it; a cylindrical, `Shaft`, driven along its travel; a
/// hinge, `Lid`; a free part, `Part`, on a cord):
///
/// - `q`, `v` and `drive` give each body as many adjacent columns as its joint has
///   coordinates, `meta.dofs` repeating its name and `meta.coords` (right after `dofs`) naming
///   each, `body:coordinate`, as the joint's own list;
/// - each kind's columns against the pose and rate the solver drew in trajectory.npz:
///   the universal's `Q = q(a, alpha) q(b, beta)` and `W = alpha' a + beta' (b turned by
///   alpha)`; the ball's `Q` its parent's carry times `exp(q)` times its scene quaternion and
///   `W` its parent's plus `v` carried (the rate relative to the parent, in the parent's
///   frame); the cylindrical's turn about and travel along its axis (`X`, `V`, `W`); the
///   free part's `X` its laid place plus its travel, `V` its first three rates, `W` its last
///   three, `Q` `exp` of its rotation vector; and the hinge's `angle` its one column, while
///   `angle` reads 0 for every body of more than one coordinate (the owner's ruling 5 (a));
/// - the drives' columns: each table's coordinate at its table (alpha = t, beta = t / 2, the
///   shaft's travel 0.01 t), `drive` nonzero on a held coordinate after frame 0 and 0 on
///   every free one.
#[test]
#[expect(
    clippy::too_many_lines,
    clippy::many_single_char_names,
    reason = "one run read against each kind's kinematic map in turn, in its symbols (a, b \
              the universal's axes, t the time)"
)]
fn a_run_of_each_joint_kind_writes_its_coordinates_against_its_poses() {
    use involve_geom::num::exp_quat;
    use involve_geom::pose::quat_mul;
    let root = involve_testkit::repo_root();
    let scene = root.join("crates/scene/tests/fixtures/joints_scene.json");
    let sc = loads(&std::fs::read_to_string(&scene).unwrap()).unwrap();
    let out = scratch("joint-coords");
    run_unchecked(&scene, &out);
    let c = Coords::read(&out);
    let Json::Object(kv) = &c.meta else {
        panic!("{:?}", c.meta)
    };
    let keys: Vec<&str> = kv.iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(keys[..2], ["dofs", "coords"], "{keys:?}");
    let want: [(&str, &[&str]); 5] = [
        ("Cross", &["a", "b"]),
        ("Socket", &["rx", "ry", "rz"]),
        ("Shaft", &["turn", "travel"]),
        ("Lid", &["angle"]),
        ("Part", &["x", "y", "z", "rx", "ry", "rz"]),
    ];
    let dofs: Vec<String> = want
        .iter()
        .flat_map(|(b, cs)| cs.iter().map(|_| (*b).to_string()))
        .collect();
    let coords: Vec<String> = want
        .iter()
        .flat_map(|(b, cs)| cs.iter().map(move |k| format!("{b}:{k}")))
        .collect();
    assert_eq!(meta_names(&c.meta, "dofs").unwrap(), dofs);
    assert_eq!(meta_names(&c.meta, "coords").unwrap(), coords);
    assert_eq!(c.nq, coords.len());
    // docs/outputs.md's table of the columns names each kind's as the run does
    let page = std::fs::read_to_string(root.join("docs/outputs.md")).unwrap();
    for (kind, body) in [
        ("cylindrical", "Shaft"),
        ("universal", "Cross"),
        ("ball", "Socket"),
        ("free", "Part"),
    ] {
        let names: Vec<String> = want
            .iter()
            .find(|(b, _)| *b == body)
            .unwrap()
            .1
            .iter()
            .map(|k| format!("`{k}`"))
            .collect();
        let row = format!("| `{kind}` | {} |", names.join(", "));
        assert!(page.contains(&row), "docs/outputs.md: {row}");
    }
    let (nq, nb) = (c.nq, c.nb);
    let ax = |b: &str, k: &str| {
        let v = body_field(&sc, b, k).unwrap();
        [v[0], v[1], v[2]]
    };
    let turn = |a: [f64; 3], th: f64| {
        let (s, co) = ((th / 2.0).sin(), (th / 2.0).cos());
        [a[0] * s, a[1] * s, a[2] * s, co]
    };
    let (ia, ib) = (c.col("Cross:a"), c.col("Cross:b"));
    let isock = c.col("Socket:rx");
    let (iturn, itravel) = (c.col("Shaft:turn"), c.col("Shaft:travel"));
    let ilid = c.col("Lid:angle");
    let ipart = c.col("Part:x");
    let (bc, bs, bsh, bl, bp) = (
        c.body("Cross"),
        c.body("Socket"),
        c.body("Shaft"),
        c.body("Lid"),
        c.body("Part"),
    );
    let (a, b) = (ax("Cross", "axis_a"), ax("Cross", "axis_b"));
    let shaft_axis = ax("Shaft", "axis");
    let shaft_at = ax("Shaft", "position");
    let part_at = ax("Part", "position");
    let tol = 1e-12;
    let mut held = [false; 3];
    for f in 0..c.t.len() {
        let (qf, vf) = (&c.q[f * nq..(f + 1) * nq], &c.v[f * nq..(f + 1) * nq]);
        let t = c.t[f];
        // the tables: alpha = t, beta = t / 2 (their rows [0, 0], [1, 1] and [1, 0.5]); the
        // shaft's travel at 0.01 m/s from 0
        assert!((qf[ia] - t).abs() <= tol, "frame {f}: alpha {}", qf[ia]);
        assert!(
            (qf[ib] - t / 2.0).abs() <= tol,
            "frame {f}: beta {}",
            qf[ib]
        );
        assert!((qf[itravel] - 0.01 * t).abs() <= tol, "frame {f}");
        // the universal: Q = q(a, alpha) q(b, beta) (its scene quaternion the identity)
        let own = quat_mul(turn(a, qf[ia]), turn(b, qf[ib]));
        let qc = quat_at(&c.tq, nb, f, bc);
        assert!(turn_diff(qc, own) <= tol, "frame {f}: {qc:?} {own:?}");
        let b_turned = rotate(turn(a, qf[ia]), b);
        let wc: [f64; 3] = std::array::from_fn(|k| vf[ia] * a[k] + vf[ib] * b_turned[k]);
        let w_cross = vec_at(&c.tw, nb, f, bc);
        assert!(
            vec_diff(w_cross, wc) <= tol,
            "frame {f}: {w_cross:?} {wc:?}"
        );
        // the ball on it: Q = carry exp(q) q0 (q0 and the cross's scene quaternion identity),
        // W = W_cross + carry v
        let phi = Coords::three(&c.q, nq, f, isock);
        let ws = Coords::three(&c.v, nq, f, isock);
        assert!(
            phi.iter().map(|x| x * x).sum::<f64>().sqrt() <= std::f64::consts::PI,
            "{phi:?}"
        );
        let qs = quat_at(&c.tq, nb, f, bs);
        let want = quat_mul(qc, exp_quat(phi));
        assert!(turn_diff(qs, want) <= tol, "frame {f}: {qs:?} {want:?}");
        let carried = rotate(qc, ws);
        let w_sock: [f64; 3] = std::array::from_fn(|k| w_cross[k] + carried[k]);
        let w_s = vec_at(&c.tw, nb, f, bs);
        assert!(
            vec_diff(w_s, w_sock) <= tol,
            "frame {f}: {w_s:?} {w_sock:?}"
        );
        // the cylindrical: turned about its axis, carried along it (its com its origin)
        let qsh = quat_at(&c.tq, nb, f, bsh);
        assert!(
            turn_diff(qsh, turn(shaft_axis, qf[iturn])) <= tol,
            "frame {f}"
        );
        let x_sh: [f64; 3] = std::array::from_fn(|k| shaft_at[k] + qf[itravel] * shaft_axis[k]);
        assert!(
            vec_diff(vec_at(&c.tx, nb, f, bsh), x_sh) <= tol,
            "frame {f}"
        );
        let v_sh: [f64; 3] = std::array::from_fn(|k| vf[itravel] * shaft_axis[k]);
        let w_sh: [f64; 3] = std::array::from_fn(|k| vf[iturn] * shaft_axis[k]);
        assert!(
            vec_diff(vec_at(&c.tv, nb, f, bsh), v_sh) <= tol,
            "frame {f}"
        );
        assert!(
            vec_diff(vec_at(&c.tw, nb, f, bsh), w_sh) <= tol,
            "frame {f}"
        );
        // the hinge: `angle` is its one column; the bodies of more than one read 0 there
        assert_eq!(
            c.angle[f * nb + bl].to_bits(),
            qf[ilid].to_bits(),
            "frame {f}"
        );
        for bi in [bc, bs, bsh, bp] {
            assert_eq!(c.angle[f * nb + bi].to_bits(), 0, "frame {f}: body {bi}");
        }
        // the free part: its com (its origin) laid plus its travel; its rates the com's and
        // the angular velocity; its turn exp of its rotation vector (its scene quaternion the
        // identity)
        let travel = Coords::three(&c.q, nq, f, ipart);
        let x_p: [f64; 3] = std::array::from_fn(|k| part_at[k] + travel[k]);
        assert!(vec_diff(vec_at(&c.tx, nb, f, bp), x_p) <= tol, "frame {f}");
        let vp = Coords::three(&c.v, nq, f, ipart);
        assert!(vec_diff(vec_at(&c.tv, nb, f, bp), vp) <= tol, "frame {f}");
        let wp = Coords::three(&c.v, nq, f, ipart + 3);
        assert!(vec_diff(vec_at(&c.tw, nb, f, bp), wp) <= tol, "frame {f}");
        let qp = quat_at(&c.tq, nb, f, bp);
        let rp = exp_quat(Coords::three(&c.q, nq, f, ipart + 3));
        assert!(turn_diff(qp, rp) <= tol, "frame {f}");
        // drive: nonzero only on a held coordinate (never at frame 0), 0 on every free one
        let df = &c.drive[f * nq..(f + 1) * nq];
        for (i, d) in df.iter().enumerate() {
            match [ia, ib, itravel].iter().position(|&h| h == i) {
                Some(k) => held[k] |= f > 0 && *d != 0.0,
                None => assert_eq!(d.to_bits(), 0, "frame {f}: {} drive {d}", coords[i]),
            }
            if f == 0 {
                assert_eq!(d.to_bits(), 0, "frame 0: {}", coords[i]);
            }
        }
    }
    // gravity on the cross's offset com and the socket it carries is held on both its tables
    assert!(held[0] && held[1], "{held:?}");
    // the part falls onto its slack cord and the shaft travels: something moved
    let last = c.t.len() - 1;
    assert!(c.q[last * nq + ipart + 2] < -0.01, "the part fell");
    let _ = std::fs::remove_dir_all(&out);
}

/// A ball swung through more than half a turn from its scene's pose: a bob on a ball at the
/// origin (no parent), its com 0.1 m out along x and 0.05 rad above the level, with a small
/// sideways offset so it turns about an axis that is none of the frame's, falls through the
/// bottom and rises past the level on the far side, a turn of more than pi from its pose. Its
/// `q` is the rotation vector `log` of its turn, so it stays within `|q| <= pi` and crosses
/// the branch (the vector's sense flips as `|q|` passes pi) while trajectory.npz's `Q`,
/// `exp(q)` times its scene quaternion, turns on continuously; its `v` is trajectory.npz's
/// `W` (a ball on the world: its parent's frame is the world).  In version 19's layout (rung
/// AN.6: `involve run` refuses an earlier version), its tie kept.
const BALL_SWING: &str = r#"{"involve_scene": 19,
 "bodies": [
  {"name": "Frame", "kind": "fixed"},
  {"name": "Anchor", "kind": "fixed", "position": [0, 0.5, 0]},
  {"name": "Bob", "kind": "ball", "point": [0, 0, 0],
   "quaternion": [0, -0.024997395914712332, 0, 0.9996875162757026],
   "mass": 0.05, "com": [0.1, 0.002, 0],
   "inertia": [[2e-6, 0, 0], [0, 2e-6, 0], [0, 0, 2e-6]]}
 ],
 "scenario": {"gravity": [0, 0, -9.81], "duration": 0.6, "output_rate": 500},
 "cords": [
  {"name": "tie", "EA": 2000, "diameter": 0.001, "slack": 0.05,
   "nodes": [
    {"type": "end", "body": "Frame", "point": [0, 0, 0.1]},
    {"type": "end", "body": "Anchor", "point": [0, 0, 0.1]}
   ]}
 ],
 "solver": {"step": 0.0001}
}"#;

/// Rung AC.7's ball output across its `log` branch (`BALL_SWING`): every frame's `q`
/// within pi, `exp(q)` the turn trajectory.npz's `Q` holds (to 1e-12, its sign aside), `v`
/// its `W`; and the run passes a turn of pi, where `q` jumps from near +pi to near -pi
/// along its axis (one frame's `q` against the last's: their dot product negative at
/// `|q|` over 3 rad), the bob's `Q` and `X` continuous through it.
#[test]
fn a_balls_q_is_its_turns_log_through_the_branch() {
    use involve_geom::num::exp_quat;
    use involve_geom::pose::quat_mul;
    let out = scratch("ball-swing");
    let scene = out.with_extension("json");
    std::fs::write(&scene, BALL_SWING).unwrap();
    run_unchecked(&scene, &out);
    let c = Coords::read(&out);
    assert_eq!(
        meta_names(&c.meta, "coords").unwrap(),
        ["Bob:rx", "Bob:ry", "Bob:rz"]
    );
    assert_eq!(meta_names(&c.meta, "dofs").unwrap(), ["Bob"; 3]);
    let sc = loads(BALL_SWING).unwrap();
    let q0 = body_field(&sc, "Bob", "quaternion").unwrap();
    let q0 = [q0[0], q0[1], q0[2], q0[3]];
    let (nq, nb, bob) = (c.nq, c.nb, c.body("Bob"));
    let norm = |v: [f64; 3]| v.iter().map(|x| x * x).sum::<f64>().sqrt();
    let mut top: f64 = 0.0;
    let mut flips = 0;
    for f in 0..c.t.len() {
        let phi = Coords::three(&c.q, nq, f, 0);
        assert!(norm(phi) <= std::f64::consts::PI, "frame {f}: {phi:?}");
        top = top.max(norm(phi));
        let want = quat_mul(exp_quat(phi), q0);
        let got = quat_at(&c.tq, nb, f, bob);
        assert!(turn_diff(got, want) <= 1e-12, "frame {f}: {got:?} {want:?}");
        let w = Coords::three(&c.v, nq, f, 0);
        assert!(vec_diff(vec_at(&c.tw, nb, f, bob), w) <= 1e-12, "frame {f}");
        if f > 0 {
            let prev = Coords::three(&c.q, nq, f - 1, 0);
            let dot: f64 = (0..3).map(|k| prev[k] * phi[k]).sum();
            if dot < 0.0 && norm(phi) > 3.0 {
                flips += 1;
                // the turn itself is continuous: Q and X move by what one frame's rate moves
                // them, a fraction of a radian, not the 2 pi the vector's jump would read
                let qa = quat_at(&c.tq, nb, f - 1, bob);
                let qb = quat_at(&c.tq, nb, f, bob);
                assert!(turn_diff(qa, qb) < 0.1, "frame {f}: {qa:?} {qb:?}");
            }
        }
    }
    println!(
        "{} frames, the largest |q| {top} rad, {flips} branch crossing(s)",
        c.t.len()
    );
    assert!(top > 3.0, "the swing passed near pi: {top}");
    assert!(flips >= 1, "the swing crossed the branch: top {top}");
    let _ = std::fs::remove_dir_all(&out);
    let _ = std::fs::remove_file(&scene);
}

/// A part on a joint of more than one coordinate against a stop it declares (rung AC.7):
/// its land a fixed face at the origin, normal up; its foot a face at its origin, normal
/// down; a tie between two fixed bodies so the scene has its cord. `{kind}` and `{at}` are
/// the part's joint and height, `{g}` the gravity.  In version 19's layout (rung AN.6:
/// `involve run` refuses an earlier version), the stop at the top level.
const STOPPED: &str = r#"{"involve_scene": 19,
 "bodies": [
  {"name": "Land", "kind": "fixed",
   "guides": [{"kind": "face", "name": "land", "point": [0, 0, 0], "normal": [0, 0, 1],
               "u": [1, 0, 0], "u0": -0.01, "u1": 0.01, "v0": -0.01, "v1": 0.01}]},
  {"name": "Anchor", "kind": "fixed", "position": [0, 0.5, 0]},
  {"name": "Part", {kind}, "position": [0, 0, {at}], "mass": 0.1,
   "inertia": [[1e-5, 0, 0], [0, 1e-5, 0], [0, 0, 1e-5]],
   "guides": [{"kind": "face", "name": "foot", "point": [0, 0, 0], "normal": [0, 0, -1],
               "u": [1, 0, 0], "u0": -0.005, "u1": 0.005, "v0": -0.005, "v1": 0.005}]}
 ],
 "stops": [{"body_a": "Land", "face_a": "land", "body_b": "Part", "face_b": "foot"}],
 "scenario": {"gravity": [0, 0, {g}], "duration": 0.1, "output_rate": 1000},
 "mesh_deflection": 1e-06,
 "cords": [
  {"name": "tie", "EA": 2000, "diameter": 0.001, "slack": 0.05,
   "nodes": [
    {"type": "end", "body": "Land", "point": [0, 0, 0.1]},
    {"type": "end", "body": "Anchor", "point": [0, 0, 0.1]}
   ]}
 ],
 "solver": {"step": 0.0001}
}"#;

/// Rung AC.7's events: none new, and the stop's on a body of more than one coordinate.
///
/// - A free part laid 1 mm over the land falls onto it and stays: no `joint_past_stop`
///   (its gap never under `-solver.stop_past`, the geom crate's `STOP_PAST`), its
///   `stop_force` at the end its weight m g to 1e-9 of it, its travel down the 1 mm, its
///   turn none (the foot is under its com);
/// - a part on a cylindrical joint along z laid 1.5 um past the land (`STOP_PAST` is 1 um;
///   the design check's `tests/design/stop/past` on a slide) writes one `joint_past_stop`
///   row at time 0 on its body, the row the slide's twin writes; laid 0.5 um into it, none.
#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the doc's numbers: g, m g's w, the run's c, q and z"
)]
fn a_stop_on_a_body_of_several_coordinates_holds_it_and_fires_past() {
    let past = involve_geom::consts::STOP_PAST;
    let scene = |name: &str, kind: &str, at: f64, g: f64| {
        let p = scratch(name).with_extension("json");
        let txt = STOPPED
            .replace("{kind}", kind)
            .replace("{at}", &format!("{at:e}"))
            .replace("{g}", &format!("{g}"));
        std::fs::write(&p, txt).unwrap();
        p
    };
    let g = -9.81;
    let drop = scene("stop-free-drop", r#""kind": "free""#, 1e-3, g);
    let out = scratch("stop-free-drop");
    run_unchecked(&drop, &out);
    let events = std::fs::read_to_string(out.join("events.csv")).unwrap();
    assert!(!events.contains("joint_past_stop"), "{events}");
    let c = Coords::read(&out);
    let mut z = involve_viewer::npz::Npz::open(&out.join("tendon.npz")).unwrap();
    let (_, gap) = npz_col(&mut z, "stop_gap");
    let (_, force) = npz_col(&mut z, "stop_force");
    assert!(gap.iter().all(|x| *x >= -past), "{gap:?}");
    let w = 0.1 * -g;
    let last = *force.last().unwrap();
    assert!((last - w).abs() <= 1e-9 * w, "{last} against m g {w}");
    let f = c.t.len() - 1;
    let q = &c.q[f * c.nq..(f + 1) * c.nq];
    assert!((q[2] + 1e-3).abs() <= past, "{q:?}");
    assert!(q[3..].iter().all(|x| x.abs() <= 1e-12), "{q:?}");
    let _ = std::fs::remove_dir_all(&out);
    let _ = std::fs::remove_file(&drop);
    let cyl = r#""kind": "cylindrical", "axis": [0, 0, 1]"#;
    for (name, at, want) in [
        (
            "stop-cyl-past",
            -1.5 * past,
            vec!["0.000000,joint_past_stop,Part,stop=Land.land|Part.foot gap=-1.5e-06"],
        ),
        ("stop-cyl-seated", -0.5 * past, vec![]),
    ] {
        let sc = scene(name, cyl, at, 0.0);
        let out = scratch(name);
        run_unchecked(&sc, &out);
        let events = std::fs::read_to_string(out.join("events.csv")).unwrap();
        let rows: Vec<&str> = events
            .lines()
            .filter(|l| l.split(',').nth(1) == Some("joint_past_stop"))
            .collect();
        assert_eq!(rows, want, "{name}: {events}");
        let _ = std::fs::remove_dir_all(&out);
        let _ = std::fs::remove_file(&sc);
    }
}

/// Rung AD.4 (1.20.0; goal-v1.20.0's item 4's columns, pulled forward for
/// the ladder's `bumper_settle`; rung AD.5 their names, the item's): a run
/// with a force law writes `force_law_force` and `force_law_length` after
/// the fifteen fields (the case has no spring, no law and no chain), named
/// by the meta's last key, `forces` (`[{"name": "pad", "kind": "bumper"}]`;
/// `x5_columns` reads the names), and no `laws`.  The case's bumper
/// is laid along the part's slide from a point of `Frame` below it, so
/// every frame its length is the lay's 11 mm less the part's travel q,
/// and its force the law from the `q` and `v` columns: 0 at L >= L0, else
/// k (L - L0) + c dL/dt held at or below 0, dL/dt = -v (backward Euler's
/// q1 = q + h v1, so the step's rate is the `v` column to the rounding of
/// the difference, eps L / h, times c: under 1e-12 N), and at frame 0 no
/// rate.  It never pulls, it is open before the strike, and at the end it
/// carries the part's weight m g, to the solve's tolerance (`NEWTON_TOL`:
/// the scene sets none).
#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "the law's quantities, named as in the doc"
)]
fn a_force_law_run_writes_its_force_and_length_named_by_the_meta() {
    let out = scratch("force-law-columns");
    let (sc, mut z) = x5_columns(
        "bumper_settle",
        &out,
        "FORCE_FIELDS",
        "forces",
        &["pad"],
        "laws",
    );
    let at = |p: &str| number_at(&sc, &["tendons", "forces", "0", p]);
    let (k, c, l0) = (at("stiffness"), at("damping"), at("rest_length"));
    let lay = -number_at(&sc, &["tendons", "forces", "0", "point_b", "2"]);
    let (m, g) = (
        number_at(&sc, &["bodies", &body_index(&sc, "Part"), "mass"]),
        -number_at(&sc, &["scenario", "gravity", "2"]),
    );
    let (_, q) = npz_col(&mut z, "q");
    let (_, v) = npz_col(&mut z, "v");
    let meta = loads(&z.array("meta").unwrap().to_str().unwrap()).unwrap();
    assert_eq!(
        meta.get("forces"),
        Some(&Json::Array(vec![Json::Object(vec![
            ("name".into(), Json::Str("pad".into())),
            ("kind".into(), Json::Str("bumper".into())),
        ])])),
        "meta.forces: each its name and kind"
    );
    let (fs, force) = npz_col(&mut z, "force_law_force");
    let (ls, length) = npz_col(&mut z, "force_law_length");
    assert_eq!(fs, ls);
    assert_eq!(fs[1], 1);
    let mut closed = 0;
    for f in 0..q.len() {
        let l = lay - q[f];
        assert!(
            (length[f] - l).abs() <= 1e-15,
            "frame {f}: length {} against {l}",
            length[f]
        );
        let rate = if f == 0 { 0.0 } else { -v[f] };
        let law = if length[f] >= l0 {
            0.0
        } else {
            (k * (length[f] - l0) + c * rate).min(0.0)
        };
        assert!(
            (force[f] - law).abs() <= 1e-12 && force[f] <= 0.0,
            "frame {f}: {} against {law}",
            force[f]
        );
        if length[f] < l0 {
            closed += 1;
        }
    }
    assert!(force[0] == 0.0 && closed > 0, "laid open, then struck");
    let end = force.len() - 1;
    assert!(
        (force[end] + m * g).abs() <= involve_geom::consts::NEWTON_TOL,
        "at rest it carries the weight: {} against {}",
        force[end],
        -m * g
    );
    let _ = std::fs::remove_dir_all(&out);
}

/// Rung AD.5's events through the binary (goal-v1.20.0's item 4): the
/// ladder's `magnet_latch` (F0 12.5 N, g0 4 mm, seated at a 1 mm gap, so
/// its hold `F(L_s)` = 8 N, pulled open by a load rising at r = 4 N/s) writes
/// one `magnet_release` row, on the door, after the hold is passed at `F(L_s)`
/// / r = 2 s, its pull under half of F0 and its gap past g0 (sqrt(2) - 1);
/// `bumper_settle` (0.1 kg dropped d = 1 mm onto a bumper, critically
/// damped, never reopened: AD.0-derive's section 4.3) one `bumper_strike`
/// row, on the part, at the first frame after sqrt(2 d / g), its `speed` the
/// step's free fall at the frame before, g t exactly (backward Euler's v
/// after n steps under g alone is n h g); `damper_terminal` none.  summary.md
/// counts them, and `docs/outputs.md` shows these rows, to the byte.
#[test]
fn a_force_law_run_writes_its_release_and_strike_rows() {
    let root = involve_testkit::repo_root();
    let docs = std::fs::read_to_string(root.join("docs/outputs.md")).unwrap();
    let rows_of = |case: &str| {
        let out = scratch(&format!("force-events-{case}"));
        let scene = case_scene(case);
        run_unchecked(&scene, &out);
        let sc = loads(&std::fs::read_to_string(&scene).unwrap()).unwrap();
        let events = std::fs::read_to_string(out.join("events.csv")).unwrap();
        let summary = std::fs::read_to_string(out.join("summary.md")).unwrap();
        let _ = std::fs::remove_dir_all(&out);
        let rows: Vec<String> = events.lines().skip(1).map(str::to_string).collect();
        (sc, rows, summary)
    };
    let field = |row: &str, k: &str| -> f64 {
        let (_, v) = row
            .split_once(&format!(" {k}="))
            .or_else(|| row.split_once(&format!(",{k}=")))
            .unwrap_or_else(|| panic!("{row}: no {k}"));
        v.split(' ').next().unwrap().parse().unwrap()
    };
    let time = |row: &str| -> f64 { row.split(',').next().unwrap().parse().unwrap() };
    // the magnet
    let (sc, rows, summary) = rows_of("magnet_latch");
    assert_eq!(rows.len(), 1, "{rows:?}");
    let row = &rows[0];
    println!("{row}");
    assert!(
        row.contains(",magnet_release,Door,force_law=catch pull="),
        "{row}"
    );
    let at = |p: &str| number_at(&sc, &["tendons", "forces", "0", p]);
    let (f0, g0) = (at("F0"), at("g0"));
    let seat = -number_at(&sc, &["tendons", "forces", "0", "point_b", "0"]);
    let rate = number_at(&sc, &["scenario", "loads", "0", "force", "1", "1"])
        / number_at(&sc, &["scenario", "loads", "0", "force", "1", "0"]);
    let hold = f0 * (g0 / (g0 + seat)).powi(2);
    assert!(
        time(row) >= hold / rate,
        "{row}: before the hold {hold} N is passed"
    );
    // the share, read from the monitor's own constant (this crate does not depend on it)
    let src = std::fs::read_to_string(root.join("crates/monitors/src/route.rs")).unwrap();
    let share: f64 = src
        .split_once("pub const MAGNET_RELEASE_SHARE: f64 = ")
        .and_then(|(_, r)| r.split_once(';'))
        .map(|(v, _)| v.trim().parse().unwrap())
        .unwrap();
    assert!((field(row, "threshold") - share * f0).abs() <= 1e-12);
    assert!(field(row, "pull") < field(row, "threshold"), "{row}");
    assert!(field(row, "gap") > g0 * (2f64.sqrt() - 1.0), "{row}");
    assert!(summary.contains("magnet_release x 1") && summary.contains("\n## magnet_release\n"));
    assert!(
        docs.contains(&format!("\n{row}\n")),
        "docs/outputs.md's magnet row is not this run's: {row}"
    );
    // the bumper
    let (sc, rows, summary) = rows_of("bumper_settle");
    assert_eq!(rows.len(), 1, "{rows:?}");
    let row = &rows[0];
    println!("{row}");
    assert!(
        row.contains(",bumper_strike,Part,force_law=pad speed="),
        "{row}"
    );
    let g = -number_at(&sc, &["scenario", "gravity", "2"]);
    let fps = number_at(&sc, &["scenario", "output_rate"]);
    let lay = -number_at(&sc, &["tendons", "forces", "0", "point_b", "2"]);
    let l0 = number_at(&sc, &["tendons", "forces", "0", "rest_length"]);
    let t_s = (2.0 * (lay - l0) / g).sqrt();
    let t = time(row);
    assert!(
        t > t_s && t <= t_s + 1.0 / fps,
        "{row}: the first frame after {t_s}"
    );
    // six digits, as events.csv writes a float
    let fall = g * (t - 1.0 / fps);
    assert!(
        (field(row, "speed") - fall).abs() <= 1e-5 * fall,
        "{row}: g t = {fall}"
    );
    assert!(field(row, "length") < l0 && (field(row, "rest_length") - l0).abs() <= 1e-12);
    assert!(summary.contains("bumper_strike x 1") && summary.contains("\n## bumper_strike\n"));
    assert!(
        docs.contains(&format!("\n{row}\n")),
        "docs/outputs.md's bumper row is not this run's: {row}"
    );
    // the damper raises none
    let (_, rows, _) = rows_of("damper_terminal");
    assert!(rows.is_empty(), "{rows:?}");
}

// ---- rung AF.3 (1.21.1's item 2): a given coordinate's friction in the outputs ----

/// Rung AF.3 (issue 0008, the owner's ruling Q1 (b)), through the binary on
/// `tests/cases/drive_drag` (a hinge on a velocity drive w, its joint's
/// `drag` `M_f`, gravity along its axis): the joint's friction at the given
/// rate is the slip's, `-M_f sign(w)`, and the drive supplies it.  So at
/// every frame after the first (the laid state, all three zero: "Drives"):
///
/// - `friction`, its row named `Arm|` by `meta.friction`, is `-M_f sign(w)`
///   within `newton_tol` (the row's acceptance; the scene sets none, so
///   `NEWTON_TOL`);
/// - `drive` on its column is `M_f sign(w)` within the same, from the second
///   frame on (the first step's `m dv / h`, the start from rest, is over by
///   then);
/// - the energy's `slide` (`meta.energy`'s) is `M_f |w| t`, the drag's work,
///   within `newton_tol |w| t` and the sum's rounding over its t / h steps;
///   `in` gains the same work, so `balance` is the kinetic energy's alone,
///   as it was with the friction left out.
///
/// 1.21.0 wrote 0 in all three (`drive` 3.9e-12 at most, AF.0-derive's
/// section 2): a given coordinate's friction entered no row.
#[test]
fn a_given_coordinates_friction_is_its_rows_its_drives_and_slides_at_every_frame() {
    use involve_geom::consts::{NEWTON_TOL, STEP};
    let scene = case_scene("drive_drag");
    let out = scratch("given-friction");
    let (code, stdout) = involve(&[
        "run",
        "--quiet",
        scene.to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(code, 0, "{stdout}");
    let sc = loads(&std::fs::read_to_string(&scene).unwrap()).unwrap();
    let m_f = number_at(&sc, &["tendons", "joints", "0", "drag"]);
    let w = number_at(&sc, &["drives", "0", "velocity"]);
    // the scene sets no solver settings (so no `newton_tol` and no `step`): the defaults'
    // (version 19's `solver`, the old `tendons.settings`, rung AN.6)
    assert!(sc.get("solver").is_none());
    let mut z = involve_viewer::npz::Npz::open(&out.join("tendon.npz")).unwrap();
    let meta = loads(&z.array("meta").unwrap().to_str().unwrap()).unwrap();
    let dofs = meta_names(&meta, "dofs").unwrap();
    let fric = meta_names(&meta, "friction").unwrap();
    let energy = meta_names(&meta, "energy").unwrap();
    let (nq, nfr, ne) = (dofs.len(), fric.len(), energy.len());
    let col = |names: &[String], n: &str| names.iter().position(|x| x == n).unwrap();
    let (i_d, i_f) = (col(&dofs, "Arm"), col(&fric, "Arm|"));
    let (i_slide, i_in, i_kinetic, i_bal) = (
        col(&energy, "slide"),
        col(&energy, "in"),
        col(&energy, "kinetic"),
        col(&energy, "balance"),
    );
    let (_, t) = npz_col(&mut z, "t");
    let (_, drive) = npz_col(&mut z, "drive");
    let (_, fr) = npz_col(&mut z, "friction");
    let (_, e) = npz_col(&mut z, "energy");
    let nf = t.len();
    assert!(nf > 2, "{nf} frames");
    assert_eq!(
        (drive[i_d], fr[i_f], e[i_slide]),
        (0.0, 0.0, 0.0),
        "the laid frame"
    );
    let mut worst = [0.0_f64; 3];
    for f in 1..nf {
        let df = (fr[f * nfr + i_f] + m_f * w.signum()).abs();
        let dd = (drive[f * nq + i_d] - m_f * w.signum()).abs();
        let work = m_f * w.abs() * t[f];
        // the sum's rounding: one ulp of the work a step, over t / STEP steps
        let steps = t[f] / STEP;
        let ds = (e[f * ne + i_slide] - work).abs();
        let tol_s = NEWTON_TOL * w.abs() * t[f] + steps * f64::EPSILON * work;
        assert!(
            df <= NEWTON_TOL,
            "frame {f}: friction {}",
            fr[f * nfr + i_f]
        );
        assert!(dd <= NEWTON_TOL, "frame {f}: drive {}", drive[f * nq + i_d]);
        assert!(
            ds <= tol_s,
            "frame {f}: slide {} against {work}",
            e[f * ne + i_slide]
        );
        // the start from rest's step books I w^2 in `in`, its half the kinetic energy and its
        // other half the backward Euler step's loss (`balance`), as in 1.21.0: the drag's work
        // is in `in` and `slide` alike
        let bal = e[f * ne + i_bal] - e[f * ne + i_kinetic];
        let e_in = e[f * ne + i_in] - work - 2.0 * e[f * ne + i_kinetic];
        assert!(
            bal.abs() <= tol_s + f64::EPSILON * e[f * ne + i_in] && e_in.abs() <= tol_s * 2.0,
            "frame {f}: balance {} kinetic {} in {}",
            e[f * ne + i_bal],
            e[f * ne + i_kinetic],
            e[f * ne + i_in]
        );
        worst = [worst[0].max(df), worst[1].max(dd), worst[2].max(ds)];
    }
    println!(
        "{} frames after the first: |friction + M_f sign(w)| at most {:e}, |drive - M_f sign(w)| \
         {:e}, |slide - M_f |w| t| {:e} (newton_tol {NEWTON_TOL:e}); at the end friction {} N m, \
         drive {} N m, slide {} J, in {} J, balance {} J",
        nf - 1,
        worst[0],
        worst[1],
        worst[2],
        fr[(nf - 1) * nfr + i_f],
        drive[(nf - 1) * nq + i_d],
        e[(nf - 1) * ne + i_slide],
        e[(nf - 1) * ne + i_in],
        e[(nf - 1) * ne + i_bal],
    );
    let _ = std::fs::remove_dir_all(&out);
}

// ---- rung AM.13 (1.27.0): a stall with no current line writes no `current` ----

/// Rung AM.13 (GitHub #43, triage 0049; the batch's named output change): an arm on a hinge
/// whose motor winds a cord taut and stalls against it, judged with a `stall_window`, run by
/// the binary with no current line and with one.  Without the line `events.csv`'s
/// `motor_stall` row ends at `torque` (1.26.0 wrote `current=nan` after it, the line's NaN
/// column); with it the row ends at `current=`, a number.  `summary.md` counts the events by
/// kind and writes no values, so it holds no `nan` either way.
#[test]
fn a_stall_without_a_current_line_writes_no_current_key() {
    // version 19's layout (rung AN.6: `involve run` refuses an earlier version)
    let scene = |extra: &str| {
        r#"{"involve_scene": 19,
 "bodies": [{"name": "Hook", "kind": "fixed"},
  {"name": "Arm", "kind": "hinge", "axis": [0, 1, 0], "mass": 0.1, "com": [0.1, 0, 0],
    "inertia": [[1e-5, 0, 0], [0, 1e-5, 0], [0, 0, 1e-5]]}],
 "drives": [{"body": "Arm", "type": "motor", "stall_torque": 0.5, "noload_speed": 10,
   "duty": [[0, 0], [0.1, 0], [0.11, 1]], "stall_window": 0.05 EXTRA}],
 "scenario": {"duration": 0.5, "output_rate": 100, "gravity": [0, 0, 0]},
 "cords": [{"name": "c", "EA": 2000, "diameter": 0.001, "slack": 0.002,
  "nodes": [{"type": "end", "body": "Arm", "point": [0.1, 0, 0]},
            {"type": "end", "body": "Hook", "point": [0.1, 0, 0.1]}]}]}"#
            .replace("EXTRA", extra)
    };
    let dir = scratch("stall-current");
    let stall_rows = |name: &str, extra: &str| -> (Vec<String>, String) {
        let path = dir.join(format!("{name}.json"));
        std::fs::write(&path, scene(extra)).unwrap();
        let out = dir.join(name);
        let (code, stdout) = involve(&[
            "run",
            "--no-check",
            path.to_str().unwrap(),
            "--out",
            out.to_str().unwrap(),
        ]);
        assert_eq!(code, 0, "{name}: {stdout}");
        let csv = std::fs::read_to_string(out.join("events.csv")).unwrap();
        let rows = csv
            .lines()
            .filter(|l| l.contains("motor_stall"))
            .map(str::to_string)
            .collect();
        (
            rows,
            std::fs::read_to_string(out.join("summary.md")).unwrap(),
        )
    };
    let (csv, summary) = stall_rows("bare", "");
    assert_eq!(csv.len(), 1, "{csv:?}");
    assert!(summary.contains("motor_stall x 1"), "{summary}");
    assert!(!summary.contains("nan"), "{summary}");
    let row = &csv[0];
    assert!(!row.contains("current"), "{row}");
    assert!(!row.contains("nan"), "{row}");
    assert!(row.contains(" torque="), "{row}");
    println!("no current line: {}", csv[0]);
    let (csv, _) = stall_rows("lined", r#", "current": {"i0": 0.1, "i_stall": 2.0}"#);
    assert_eq!(csv.len(), 1, "{csv:?}");
    for row in &csv {
        let cur: f64 = row
            .split(" current=")
            .nth(1)
            .and_then(|v| v.split([' ', '|', '`']).next())
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or_else(|| panic!("{row}"));
        assert!(cur.is_finite(), "{row}");
    }
    println!("a current line: {}", csv[0]);
    let _ = std::fs::remove_dir_all(&dir);
}

// ---- rung AN.4 (2.0.0's item 3): a run with no cord ----

/// summary.md's line for a run with no cord, read from the output crate's
/// `NO_CORDS` (this crate does not depend on it: one text, read where it is).
fn no_cords_line() -> String {
    let src =
        std::fs::read_to_string(involve_testkit::repo_root().join("crates/output/src/tendon.rs"))
            .unwrap();
    let head = "pub const NO_CORDS: &str = \"";
    let at = src.find(head).expect("tendon.rs: NO_CORDS") + head.len();
    src[at..at + src[at..].find("\";").unwrap()].to_string()
}

/// Rung AN.4 (2.0.0's item 3): a run of a scene with no cord, the two
/// forms the reader takes (`cordless_driven_arm`'s empty `tendons.cables`,
/// `cordless_spring_pendulum`'s left out), writes tendon.npz's cord tables
/// with a row a frame and no column (`tension`, `length` and `rest` a
/// segment's, `theta` a node's, `s` and `slide` an inner node's, `wound` a
/// drum's: `docs/outputs.md`'s table), their meta lists empty, and
/// trajectory.npz's cord points (`x`) and tensions the same; summary.md
/// says "no cords" once.
#[test]
fn a_cordless_run_writes_empty_cord_tables_and_says_no_cords() {
    let line = format!("- {}", no_cords_line());
    // the page quotes the line as the code writes it
    let squash = |t: &str| t.split_whitespace().collect::<Vec<_>>().join(" ");
    let page = squash(
        &std::fs::read_to_string(involve_testkit::repo_root().join("docs/outputs.md")).unwrap(),
    );
    assert!(
        page.contains(&format!("`{}`", no_cords_line())),
        "docs/outputs.md quotes summary.md's line {:?}",
        no_cords_line()
    );
    let cord_tables = [
        ("tension", "segments"),
        ("length", "segments"),
        ("rest", "segments"),
        ("theta", "nodes"),
        ("s", "inner_nodes"),
        ("slide", "inner_nodes"),
        ("wound", "drums"),
    ];
    for case in ["cordless_driven_arm", "cordless_spring_pendulum"] {
        let out = scratch(&format!("cordless-{case}"));
        run_unchecked(&case_scene(case), &out);
        let mut z = involve_viewer::npz::Npz::open(&out.join("tendon.npz")).unwrap();
        let frames = npz_col(&mut z, "t").0[0];
        assert!(frames > 1, "{case}: frames");
        assert_eq!(
            npz_col(&mut z, "q").0,
            [frames, 1],
            "{case}: one coordinate"
        );
        let meta = loads(&z.array("meta").unwrap().to_str().unwrap()).unwrap();
        for (array, key) in cord_tables {
            let (shape, values) = npz_col(&mut z, array);
            assert_eq!(shape, [frames, 0], "{case}: {array}");
            assert!(values.is_empty(), "{case}: {array}");
            assert_eq!(
                meta.get(key),
                Some(&Json::Array(Vec::new())),
                "{case}: meta.{key}"
            );
        }
        let mut tr = involve_viewer::npz::Npz::open(&out.join("trajectory.npz")).unwrap();
        assert_eq!(
            npz_col(&mut tr, "x").0,
            [frames, 0, 3],
            "{case}: trajectory x"
        );
        assert_eq!(
            npz_col(&mut tr, "tension").0,
            [frames, 0],
            "{case}: trajectory tension"
        );
        let summary = std::fs::read_to_string(out.join("summary.md")).unwrap();
        assert_eq!(
            summary.lines().filter(|l| *l == line).count(),
            1,
            "{case}: summary.md says {line:?} once:\n{summary}"
        );
        assert_eq!(
            std::fs::read_to_string(out.join("events.csv"))
                .unwrap()
                .lines()
                .collect::<Vec<_>>(),
            ["time,kind,where,value"],
            "{case}: no events"
        );
        let _ = std::fs::remove_dir_all(&out);
    }
}

/// Rung AN.4 (2.0.0's item 3): `torsion_swing`, a lid on its joint spring
/// carrying the slack stay between two fixed bodies a scene needed until
/// AN.4, and the same lid with the stay and the stay's `Anchor` taken off,
/// run to the bit of each other's coordinates, rates, drive, spring moment
/// and energy record: the stay changed nothing (`docs/model.md`, "Cords"),
/// and the run without it says "no cords" where the stay's does not.  Since
/// rung AN.6 the case is the lid without its stay (`involve migrate` dropped
/// it, and the `Frame` and `Anchor` only it named), so the stayed lid is the
/// case with them given back as the case had them before: `Frame` and
/// `Anchor` (fixed, 0.5 m along y) first, and the slack `tie` between them.
#[test]
fn a_lid_without_its_stay_runs_to_the_bit_of_the_lid_with_it() {
    let line = format!("- {}", no_cords_line());
    let without = scratch("cordless-unstayed");
    let out = without.join("out");
    run_unchecked(&case_scene("torsion_swing"), &out);
    let summary = std::fs::read_to_string(out.join("summary.md")).unwrap();
    assert!(
        summary.contains(&line),
        "the run without the stay: {summary}"
    );
    let mut sc = loads(&std::fs::read_to_string(case_scene("torsion_swing")).unwrap()).unwrap();
    let Json::Object(top) = &mut sc else { panic!() };
    assert!(
        !top.iter().any(|(k, _)| k == "cords"),
        "torsion_swing has no cord since rung AN.6"
    );
    for (k, v) in top.iter_mut() {
        if let ("bodies", Json::Array(bs)) = (k.as_str(), v) {
            assert!(
                bs.iter().all(|b| !matches!(
                    b.get("name").and_then(Json::as_str),
                    Some("Frame" | "Anchor")
                )),
                "torsion_swing has no Frame and no Anchor since rung AN.6"
            );
            let given = loads(
                r#"[{"name": "Frame", "kind": "fixed"},
                    {"name": "Anchor", "kind": "fixed", "position": [0, 0.5, 0]}]"#,
            )
            .unwrap();
            let Json::Array(given) = given else { panic!() };
            bs.splice(0..0, given);
        }
    }
    top.push((
        "cords".into(),
        loads(
            r#"[{"name": "tie", "EA": 2000, "diameter": 0.001, "damping": 0.002, "slack": 0.05,
                "nodes": [{"type": "end", "body": "Frame", "point": [0, 0, 0.1]},
                          {"type": "end", "body": "Anchor", "point": [0, 0, 0.1]}]}]"#,
        )
        .unwrap(),
    ));
    let stayed = scratch("cordless-stayed");
    std::fs::create_dir_all(&stayed).unwrap();
    let scene = stayed.join("scene.json");
    std::fs::write(
        &scene,
        involve_scene::json::dumps(&sc, &involve_scene::json::DumpOptions::scene()),
    )
    .unwrap();
    let with = stayed.join("out");
    run_unchecked(&scene, &with);
    let summary = std::fs::read_to_string(with.join("summary.md")).unwrap();
    assert!(!summary.contains(&line), "a run with a cord: {summary}");
    let mut a = involve_viewer::npz::Npz::open(&with.join("tendon.npz")).unwrap();
    let mut b = involve_viewer::npz::Npz::open(&out.join("tendon.npz")).unwrap();
    for k in ["t", "q", "v", "drive", "joint_spring_moment", "energy"] {
        let (x, y) = (npz_col(&mut a, k), npz_col(&mut b, k));
        assert_eq!(x.0, y.0, "{k}: shape");
        assert!(
            x.1.iter()
                .zip(&y.1)
                .all(|(p, q)| p.to_bits() == q.to_bits()),
            "{k}: the stay's run and the run without it differ"
        );
    }
    let _ = std::fs::remove_dir_all(&stayed);
    let _ = std::fs::remove_dir_all(&without);
}
