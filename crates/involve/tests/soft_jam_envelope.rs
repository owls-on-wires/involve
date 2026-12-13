//! The regularized step's jam beyond its ladder case (rung AI.2, attempt 3): GitHub #19's
//! ratchet, the ladder's `soft_jam`, run at the loads, friction coefficients and frame grids
//! on which attempt 2's knot rule stopped the run, both attempts failing on the law's rows
//! (its verifier's probes and this attempt's): the load at 1, 2, 3, 3.5, 4.1 and 6 N
//! (`soft_jam`'s 3.92), the face's mu at 0.2 and 0.5 (its 0.15), and 50000 frames a second
//! over 0.001 and 0.005 s (its 2000 over 0.02); and (attempt 4) the face's mu from 1.05 to
//! 10, most of which attempt 3's rule stopped, and mu 1.2 at 1 N, 10 N and 100000 frames a
//! second (its verifier's probes); and (attempt 5) the neighbours attempt 4's verifier found
//! holding beside the frictions that stop (1.52 to 1.58, 1.65, 1.7, 2.8, 2.95, 3.3, 3.4, 3.6
//! and 3.75).  Each variant is the case's scene with those fields
//! changed; each jams (`mu kappa |J_t[b]|` grows with mu and does not read the
//! load), so the wheel must stop at its face's top knot and the pawl stay at the table's value
//! there, each within the creep bound at its lever, as `soft_jam` holds them.
//!
//! The pages (docs/model.md, docs/mechanisms.md, examples/README.md) say that each variant
//! here holds at the load and friction it names, and nothing more: the hold depends on the
//! phase at which the wheel arrives at the knot, so a value no variant names may stop (rung
//! AI.2, attempt 6's ruling: no page quotes a stop, a bound or a range between variants).  A
//! change to the knot rule that loses one of these variants fails here, not in a user's run.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

mod common;

use std::path::PathBuf;

use common::{arr, nums, path, read_json, run_scenes, v3};
use involve_geom::consts::STOP_PAST;

/// `soft_jam`'s scene with `from` replaced by `to` (each a field's text as the scene writes
/// it), failing where `from` is not in it so a moved scene cannot pass by changing nothing.
fn variant(base: &str, edits: &[(String, String)]) -> String {
    let mut s = base.to_string();
    for (from, to) in edits {
        assert!(s.contains(from), "soft_jam's scene has no {from:?}");
        s = s.replace(from, to);
    }
    s
}

/// The variants, each its name and its edits (a field's text in `soft_jam`'s scene, its text
/// in the variant): the loads, the face's mu and the frame grids at which attempt 2's knot
/// rule stopped the run.
fn edits() -> Vec<(String, Vec<(String, String)>)> {
    // (name, [(a field's text in the scene, its text in the variant)])
    let field = |k: &str, v: &str| format!("\"{k}\": {v}");
    let mut edits: Vec<(String, Vec<(String, String)>)> = ["1", "2", "3", "3.5", "4.1", "6"]
        .iter()
        .map(|f| {
            (
                format!("load_{f}"),
                vec![("3.92".to_string(), (*f).to_string())],
            )
        })
        .collect();
    // 0.2 and 0.5 stopped attempt 2's rule; 1.1 to 2, 4, 6 and 10 attempt 3's (its verifier's,
    // and attempt 4's sweep: the flat's contact force passing the face's at the solved knot
    // once mu kappa |J_t[b]| is large, so the friction left the face's line); 1.05, 3 and 4.75
    // ran on both.  No bound of the face's friction separates the runs that hold from those
    // that stop: the ones beside each stop of attempt 4's verifier's sweep at 0.05 steps hold
    // here; the neighbours of attempt 5's verifier's stops at 0.01 steps are listed, with every
    // stop, in `the_jam_at_some_frictions_stops_naming_both_attempts`'s comment, not run here
    for mu in [
        "0.2", "0.5", "1.05", "1.1", "1.2", "1.5", "1.52", "1.54", "1.56", "1.58", "1.65", "1.7",
        "2", "2.8", "2.95", "3", "3.3", "3.4", "3.6", "3.75", "4", "4.75", "6", "10",
    ] {
        edits.push((
            format!("mu_{mu}"),
            vec![(field("mu", "0.15"), field("mu", mu))],
        ));
    }
    // attempt 3's verifier's: mu 1.2 at 1 N and 10 N, and at 100000 frames a second
    for f in ["1", "10"] {
        edits.push((
            format!("mu_1.2_load_{f}"),
            vec![
                (field("mu", "0.15"), field("mu", "1.2")),
                ("3.92".to_string(), f.to_string()),
            ],
        ));
    }
    edits.push((
        "mu_1.2_grid_0.002_100000".to_string(),
        vec![
            (field("mu", "0.15"), field("mu", "1.2")),
            (field("duration", "0.02"), field("duration", "0.002")),
            (field("output_rate", "2000"), field("output_rate", "100000")),
        ],
    ));
    for d in ["0.001", "0.005"] {
        edits.push((
            format!("grid_{d}_50000"),
            vec![
                (field("duration", "0.02"), field("duration", d)),
                (field("output_rate", "2000"), field("output_rate", "50000")),
            ],
        ));
    }
    edits
}

/// The jam's variants run to their end, the wheel stopped at the face's top knot and the
/// pawl at the table's value there, each within `STOP_PAST` at its lever (`r_a`, the law's
/// point's distance from the wheel's axis; `r_b`, from the pawl's), every frame from the
/// first at or past the knot to the last.
#[test]
fn the_jam_holds_across_its_loads_friction_and_grids() {
    let root = involve_testkit::repo_root();
    let case = root.join("tests/ladders/soft_jam/scene.json");
    let base = std::fs::read_to_string(&case).unwrap();
    let scene = read_json(&case);
    // the law's point p in the world at the lay, and the two levers (both axes along x)
    let law = &arr(path(&scene, &["tendons", "laws"]))[0];
    let bodies = arr(path(&scene, &["bodies"]));
    let pawl = bodies
        .iter()
        .find(|b| b.get("name").and_then(|n| n.as_str()) == Some("Pawl"))
        .unwrap();
    let wheel = bodies
        .iter()
        .find(|b| b.get("name").and_then(|n| n.as_str()) == Some("Wheel"))
        .unwrap();
    let pt = v3(path(law, &["point"]));
    let (ob, oa) = (
        v3(path(pawl, &["position"])),
        v3(path(wheel, &["position"])),
    );
    let p = [ob[0] + pt[0], ob[1] + pt[1], ob[2] + pt[2]];
    let off_x = |a: [f64; 3], b: [f64; 3]| (a[1] - b[1]).hypot(a[2] - b[2]);
    let (r_a, r_b) = (off_x(p, oa), off_x(p, ob));
    // the face's top knot: the table's second row
    let knot = nums(&arr(path(law, &["profile"]))[1]);
    let (wheel_at, pawl_at) = (knot[0], knot[1]);
    let edits = edits();
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "soft-jam-envelope-scenes");
    let scenes: Vec<PathBuf> = edits
        .iter()
        .map(|(name, e)| {
            let d = dir.join(name);
            std::fs::create_dir_all(&d).unwrap();
            std::fs::write(d.join("scene.json"), variant(&base, e)).unwrap();
            d.join("scene.json")
        })
        .collect();
    let jobs = std::thread::available_parallelism().map_or(4, std::num::NonZeroUsize::get);
    let (runs, _) = run_scenes(
        "soft-jam-envelope",
        &scenes,
        &["--no-pack", "--quiet", "--no-check"],
        jobs,
    );
    let (tol_a, tol_b) = (STOP_PAST / r_a, STOP_PAST / r_b);
    let mut faults = Vec::new();
    for (run, (name, _)) in runs.iter().zip(&edits) {
        let q = run.a("q");
        let (ia, ib) = (run.idx("dofs", "Wheel"), run.idx("dofs", "Pawl"));
        let at: Vec<usize> = (0..q.rows)
            .filter(|&i| q.at(i, ia) >= wheel_at - tol_a)
            .collect();
        if at.is_empty() {
            faults.push(format!("{name}: the wheel never reached its knot"));
            continue;
        }
        let worst_a = at
            .iter()
            .map(|&i| (q.at(i, ia) - wheel_at).abs())
            .fold(0.0, f64::max);
        let worst_b = at
            .iter()
            .map(|&i| (q.at(i, ib) - pawl_at).abs())
            .fold(0.0, f64::max);
        let end = q.last()[ia];
        println!(
            "{name}: {} frames, {} at the knot; the wheel within {worst_a:.3e} rad of it \
             (tolerance {tol_a:.3e}), the pawl within {worst_b:.3e} (tolerance {tol_b:.3e}); \
             {} steps, {} halved",
            q.rows,
            at.len(),
            run.steps,
            run.halvings
        );
        if worst_a > tol_a || worst_b > tol_b || (end - wheel_at).abs() > tol_a {
            faults.push(format!(
                "{name}: wheel {worst_a:.3e} past its {tol_a:.3e}, pawl {worst_b:.3e} past its \
                 {tol_b:.3e}, the wheel's last {end}"
            ));
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert!(faults.is_empty(), "{faults:#?}");
}

/// The face's friction at which the jam stops (rung AI.2, attempts 4 to 6): `soft_jam`'s
/// scene with only the face's mu changed stops, both attempts named, at each of `STOPS`, the
/// values sweeps found stopping: at 0.05 steps from 0.1 to 4.75 and at 1 from 5 to 10
/// (attempt 4's verifier's and attempt 5's, the release binary at 47b159cc), and at 0.01 steps
/// from 0.1 to 1.6 (attempt 5's verifier's, at e6002c90: 1.28, 1.29, 1.33, 1.48 and 1.49, with
/// 1.27, 1.3, 1.32, 1.34, 1.47 and 1.5 holding).  Values that hold sit on both sides of each
/// stop, at every step a sweep tried: the hold depends on the phase at which the wheel arrives
/// at the knot, so no interval of the face's friction holds and no stop is the lowest.  At mu
/// 5, traced: the arrival's step is regularized and solved (the friction on the face's line,
/// the row the step enters); the next step starts on the knot with both rows seated, the rigid
/// step fails and so does the regularized one: the smooth law asks no friction of a wheel the
/// two rows lock, while the hold needs the face's alone with the flat a creep open, a branch
/// its Newton does not reach from the knot.  A documented limit (#19's ceiling: an impulse in
/// the law's normal rows; docs/model.md, "Where the step cannot settle them yet"), held here in
/// both directions: a change that makes one of them run fails this test, so the limit moves
/// with it; one that stops it otherwise (a panic, another message) fails it too.  The stops are
/// listed here and nowhere else: the pages quote none (attempt 6's ruling), which the end of
/// this test checks.
#[test]
fn the_jam_at_some_frictions_stops_naming_both_attempts() {
    const STOPS: [&str; 17] = [
        "1.28", "1.29", "1.33", "1.48", "1.49", "1.55", "1.6", "2.85", "2.9", "3.25", "3.35",
        "3.65", "3.7", "5", "7", "8", "9",
    ];
    let root = involve_testkit::repo_root();
    let base = std::fs::read_to_string(root.join("tests/ladders/soft_jam/scene.json")).unwrap();
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "soft-jam-stops");
    let mut faults = Vec::new();
    for mu in STOPS {
        let scene = variant(
            &base,
            &[("\"mu\": 0.15".to_string(), format!("\"mu\": {mu}"))],
        );
        let sub = dir.join(mu);
        std::fs::create_dir_all(&sub).unwrap();
        let path = sub.join("scene.json");
        std::fs::write(&path, scene).unwrap();
        let o = std::process::Command::new(env!("CARGO_BIN_EXE_involve"))
            .arg("run")
            .arg(&path)
            .arg("--out")
            .arg(sub.join("out"))
            .args(["--no-pack", "--quiet", "--no-check"])
            .output()
            .unwrap();
        let e = String::from_utf8_lossy(&o.stderr);
        println!("mu {mu}: exit {:?}: {}", o.status.code(), e.trim_end());
        if o.status.code() != Some(1) {
            faults.push(format!("mu {mu}: exit {:?}, not 1: {e}", o.status.code()));
            continue;
        }
        let Some((first, second)) = e
            .split_once("; nor does its regularized step (every friction row on the smooth law): ")
        else {
            faults.push(format!("mu {mu}: both attempts not named: {e}"));
            continue;
        };
        if !(first.contains("the step does not converge at h = ")
            && first.contains("its worst row is the law"))
        {
            faults.push(format!(
                "mu {mu}: the rigid attempt, not on the law's rows: {first}"
            ));
        }
        if !second.contains("its worst row is the law friction row of law \"click\"") {
            faults.push(format!(
                "mu {mu}: the regularized attempt, not on the law's friction: {second}"
            ));
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    // the pages quote no stop and no bound (rung AI.2, attempt 6's ruling): no value of
    // `STOPS` written as a friction, and none of the phrases that ordered a stop against a
    // value that holds or bounded the face's friction in attempts 2 to 5
    for page in ["docs/model.md", "docs/mechanisms.md", "examples/README.md"] {
        let text = std::fs::read_to_string(root.join(page)).unwrap();
        for mu in STOPS {
            for quote in [
                format!("`mu` {mu} "),
                format!("`mu` {mu},"),
                format!("mu {mu} "),
                format!("mu {mu},"),
                format!("mu_{mu}`"),
            ] {
                if text.contains(&quote) {
                    faults.push(format!("{page} quotes a stop: {quote:?}"));
                }
            }
        }
        for phrase in [
            "between frictions that hold",
            "between those that hold",
            "and others above",
            "bound of its face's friction",
            "bound of the face's friction",
            "the lowest stop",
        ] {
            if text.contains(phrase) {
                faults.push(format!("{page} bounds or orders the stops: {phrase:?}"));
            }
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
}
