//! A step whose Newton stalls at float64's floor, end to end (rung C.2b, C.2's verifier's
//! fault 4): the path through `Solver::step_in`, `floor_may` and `accept_stalled` that a run
//! takes there, which the unit tests of `at_float_floor` and `fixed_reach` hold only as
//! arithmetic.  Until rung AI.11b this scene's stop stalled at every depth and only the
//! halving's floor (`floor_ok`, depth `HALVINGS`, rung M.4a) took it; since AI.11b its row is a
//! coarse gap row (`Solver::coarse_gap_rows`: its gap's resolution over its own gam over
//! `newton_tol`, more so at each halving), taken where it stalls, at the scene's step.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::path::Path;
use std::process::Command;

use involve_geom::consts::HALVINGS;
use involve_scene::Scene;
use involve_tendon::run;

/// A 100 kg block on a slide tilted off every world axis (its axis
/// (0.3, 0.2, 0.93) made a unit vector) falls 2 mm onto its stop, 100 m from
/// the origin in z; a tether 5 cm slack and staying so.  The step from
/// 20.8 ms closes the stop.  1e-4 s steps, a frame each, to 20.9 ms: that
/// step is the run's only stall.
///
/// Why it stalls at every depth.  The stop's row is `(g - g_ref) / gam` with
/// `gam = h^2 / m` (the block's 100 kg, the one mass the row moves): an error in the gap
/// of `e` is `e mmax / h^2` newtons, 1e10 e at the scene's step and four
/// times that at each halving.  The gap is a dot product of the tilted unit
/// normal with the difference of two world points 100 m out, whose
/// components resolve to ulp(100 m) = 1.4e-14 m, so the gap nearest zero a
/// solve can reach is where the three components' multiples nearly cancel,
/// not zero: 4.5e-17 m at the scene's step (the telemetry's first stall,
/// 4.45e-7 N, 45 times `newton_tol`).  Halving the step does not refine
/// the gap's grid and multiplies its weight by four, so a part converges
/// only where its own gap happens to land nearer; most do not.  Until rung
/// AI.11b the floor took it, and only at the last halving: with the tether
/// slack no segment is taut, so neither of `floor_may`'s doors but depth
/// opened (a damped cord's step, rung S.3; a coarse segment, rung C.2), and
/// the first stall's residual was already within the float floor's reach (its
/// ratio 3.9e-4), refused above the floor by depth alone, and the step went
/// down all `HALVINGS` halvings for it.  Since AI.11b the stop's own door
/// opens: one double of its two points 100 m out over its gam is about
/// 1.4e-14 m x 100 kg / (1e-4 s)^2 = 1.4e-4 N, over `newton_tol`, so the step
/// is taken at its size where it stalls (`Solver::coarse_gap_rows`).  The same block
/// tilted at 0.9 m, or on an axis-aligned slide at 0.9 m and 10 m,
/// converges at the step: the gap can reach zero there
/// (C.2b's probe's sweep, not kept).
const SCENE: &str = r#"{"involve_scene": 3,
 "bodies": [{"name": "A", "kind": "fixed", "position": [0.31, -0.27, 100.0],
             "guides": [{"kind": "face", "name": "land", "point": [0, 0, 0],
                         "normal": [0.30076793861678297, 0.20051195907785532, 0.9323806097120272],
                         "u": [0.5547001962252291, -0.8320502943378437, 0.0],
                         "u0": -0.01, "u1": 0.01, "v0": -0.01, "v1": 0.01}]},
            {"name": "B", "kind": "slide", "mass": 100,
             "position": [0.31060153587723355, -0.2695989760818443, 100.00186476121942],
             "axis": [0.30076793861678297, 0.20051195907785532, 0.9323806097120272],
             "guides": [{"kind": "face", "name": "collar", "point": [0, 0, 0],
                         "normal": [-0.30076793861678297, -0.20051195907785532, -0.9323806097120272],
                         "u": [0.5547001962252291, -0.8320502943378437, 0.0],
                         "u0": -0.005, "u1": 0.005, "v0": -0.005, "v1": 0.005}]},
            {"name": "Top", "kind": "fixed", "position": [0, 0, 0]}],
 "scenario": {"gravity": [0, 0, -9.81], "duration": 0.0209, "output_rate": 10000.0,
              "stops": [{"body_a": "A", "face_a": "land", "body_b": "B", "face_b": "collar"}]},
 "solver": {"mode": "tendon"}, "mesh_deflection": 1e-06,
 "tendons": {"cables": [{"name": "tether", "EA": 2000.0, "diameter": 0.0005, "material": "cord",
                         "nodes": [{"type": "end", "body": "Top", "point": [0.31, -0.27, 100.2]},
                                   {"type": "end", "body": "B", "point": [0, 0, 0.01]}],
                         "slack": 0.05}],
             "settings": {"step": 0.0001}}}"#;

/// Set in the child this test starts to write the run's telemetry (the
/// sink is one per process, opened from `INVOLVE_TELEMETRY` at its first
/// event, so the parent cannot turn it on for itself).
const CHILD: &str = "INVOLVE_TEST_FLOOR_CHILD";

/// A number field of a telemetry line (`"key": value`), the format
/// `involve_tendon::telemetry` writes.
fn field(line: &str, key: &str) -> f64 {
    let at = line.find(&format!("\"{key}\": ")).expect(key) + key.len() + 4;
    let rest = &line[at..];
    let end = rest.find([',', '}']).unwrap();
    rest[..end].parse().unwrap()
}

/// The run completes with its stall taken at float64's floor at the scene's
/// step, never halved, the tether slack throughout; and its telemetry, from a
/// child process, has its stalls (`solver.stall`, rung C.2) at the scene's
/// step only, none with `floor_ok` (the halving's floor is not what takes
/// it), within the floor's reach, and as many as the steps at the floor:
/// each one taken where it stalled.  The steps to 20.8 ms converge at their
/// size.
#[test]
fn a_stop_closing_far_out_is_taken_at_its_step_as_a_coarse_gap_row() {
    let sc = Scene::parse(SCENE, None).unwrap();
    if std::env::var_os(CHILD).is_some() {
        run(&sc, None, None).unwrap();
        return;
    }
    let r = run(&sc, None, None).unwrap();
    assert!(r.error.is_none(), "{:?}", r.error);
    let c = r.solver.counters;
    let h = 1e-4;
    // 0.0209 s of 1e-4 s steps
    let steps = 209;
    assert!((r.frames.last().unwrap().t - 0.0209).abs() < 1e-12);
    assert_eq!(c.steps, steps, "{c:?}");
    assert!(c.halvings == 0 && c.at_floor > 0, "{c:?}");
    // the tether slack in every frame: no segment taut, so the stop's is `floor_may`'s door
    for f in &r.frames {
        assert!(
            f.tension.iter().all(|&p| p <= 0.0),
            "{}: {:?}",
            f.t,
            f.tension
        );
    }
    // the block on its stop, held there by it
    assert!(r.frames.last().unwrap().stop_force[0] > 0.0);

    let tel = Path::new(env!("CARGO_TARGET_TMPDIR")).join("floor_stall.jsonl");
    let _ = std::fs::remove_file(&tel);
    let name = "a_stop_closing_far_out_is_taken_at_its_step_as_a_coarse_gap_row";
    let child = Command::new(std::env::current_exe().unwrap())
        .args([name, "--exact", "--test-threads", "1"])
        .env(CHILD, "1")
        .env("INVOLVE_TELEMETRY", &tel)
        .output()
        .unwrap();
    assert!(child.status.success(), "{child:?}");
    let text = std::fs::read_to_string(&tel).unwrap();
    let stalls: Vec<(usize, f64, f64)> = text
        .lines()
        .filter(|l| l.contains("\"name\": \"solver.stall\""))
        .map(|l| {
            let depth = (h / field(l, "h")).log2().round();
            assert!((0.0..=64.0).contains(&depth), "{l}");
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "a rounded depth, checked nonnegative and small above"
            )]
            let depth = depth as usize;
            assert!(depth <= HALVINGS, "{l}");
            (depth, field(l, "floor_ok"), field(l, "floor_ratio"))
        })
        .collect();
    // every stall at the scene's step, within the floor's reach, not the halving's floor's,
    // and each taken there: the steps at the floor are the stalls
    assert!(!stalls.is_empty());
    for s in &stalls {
        assert!(s.0 == 0 && s.1 < 0.5 && s.2 < 1.0, "{s:?}");
    }
    assert_eq!(stalls.len(), c.at_floor, "{c:?}");
    let _ = std::fs::remove_file(&tel);
}
