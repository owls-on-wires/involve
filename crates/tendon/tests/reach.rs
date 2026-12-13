//! Rung AJ.10's tests of #14's stiff side (goal-v1.23.1's item 8; GitHub #14, triage 0018), on
//! the report's two scenes through `involve_tendon::run`, the path `involve run` takes (the
//! solver alone, `Solver::advance`, neither stalls nor rescues there, so it would not show the
//! change): the springs, dampers and force laws counted in `Solver::fixed_reach`
//! (`fixed_reach_is_one_double_of_a_force_elements_ends` holds the arithmetic), so a row they
//! move by one double of their ends is at float64's floor.  The scenes' meshes are dropped: they
//! decide nothing in the step (the release binary's runs of the meshed and the meshless scenes
//! stop at the same instant on the same row, rung AJ.10's record).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use involve_scene::Scene;
use involve_tendon::run;

/// GitHub #14's scene (triage 0018's `scene.json`, scene 74's hand drill): a feed screw pushes a
/// table through the bumper `cutting` (2000 N/m, 1e5 N s/m) against a spindle backed by the
/// bumper `thrust` (2e6 N/m, 200 N s/m), the two carrying 100 to 160 N, the lip's contact `cut`
/// between them.  `newton_tol` the default.
const TRIAGE_0018_SCENE: &str = include_str!("reach/triage-0018-scene.json");

/// GitHub #14's minimal (triage 0018's `minimal.json`, scene 75's bicycle drivetrain, the
/// report's Coulomb side): a wheel comes to rest under a brake and four joint drags at
/// `newton_tol` 1e-12.
const TRIAGE_0018_MINIMAL: &str = include_str!("reach/triage-0018-minimal.json");

/// Where the binary before rung AJ.10 (41166f94) stopped the scene: "the step does not converge"
/// at t = 0.485150 s, its worst row the contact row of `cut`, at float64's floor by the reach
/// then counted (0.0312 times it) yet refused.
const SCENE_STOP: f64 = 0.485_150;

/// Where the binary before rung AJ.10 stopped the minimal: t = 2.647939 s (1.23.0's stop to
/// the digit), its worst row the friction row of `Odometer`.
const MINIMAL_STOP: f64 = 2.647_939;

/// Rung AJ.10 (GitHub #14's stiff side): the scene runs past its stop.  The damper's stiffness
/// in the step at the floor's h, 1e5 / 3.91e-7 = 2.6e11 N/m, times one double of the table's
/// end is a force no row's reach counted; counted, the floor's acceptance and the rescue's
/// Newton see those rows at float64's floor and the run goes on (its whole 2 s on AJ.10's
/// release binary: 17162 halved steps, 13344 at the floor, 13385 rescued; at AI.6's, 25510
/// halved, 10313 at the floor, 10401 rescued).  Here to 0.5 s, past the stop, to keep the fast
/// tier fast.
///
/// What the test holds is the outcome, the run reaching its end with no stop, not the path it
/// took there.  Until rung AI.6 that path was the floor and the rescue, and the test asserted
/// both counts above zero.  AI.6 (goal-v1.24.0's bin a, GitHub #17) gives each row its own gam,
/// `h^2` over the row's own coordinate mass in place of the largest body's, so the contact row
/// of `cut` is judged in its own units: to 0.5 s the run no longer visits float64's floor, and
/// reaches it with 0 steps at the floor and 0 rescued (its whole 2 s still visits it, above) (11856 steps, 6856 halved, the owner's ruling on
/// AI.6's attempt 3).  The improvement bin (a) promised drops both counts to zero, so they are
/// printed, not asserted.
#[test]
fn a_damped_bumpers_reach_runs_14s_scene_past_its_stop() {
    let mut sc = Scene::parse(TRIAGE_0018_SCENE, None).unwrap();
    assert!(
        TRIAGE_0018_SCENE.contains(r#""name": "cutting""#),
        "the scene's damped bumper"
    );
    // the step's grid (1e-4 s) is where a run ends: 0.5 s, 14.85 ms past the stop
    let t_end = 0.5;
    assert!(t_end > SCENE_STOP + 0.01);
    sc.scenario.duration = t_end;
    let r = run(&sc, None, None).unwrap();
    let c = &r.solver.counters;
    println!(
        "the scene to t = {:.6} s: {} steps, {} halved, {} at float64's floor, {} rescued; {:?}",
        r.solver.t,
        c.steps,
        c.halvings,
        c.at_floor,
        c.rescued,
        r.error.as_ref().map(ToString::to_string)
    );
    assert!(r.error.is_none(), "the scene stopped: {:?}", r.error);
    assert!(
        (r.solver.t - t_end).abs() < 1e-9,
        "the clock at {} s",
        r.solver.t
    );
}

/// Rung AJ.10 on the minimal (the Coulomb side, which the triage puts with #10 and #20, for
/// goal-v1.24.0): the reach does not decide its stop, which is a friction row's at the wheel's
/// rest.  The run either reaches its end or stops past the stop before the change, its worst row
/// a friction row and no spring's or force law's; at rung AJ.10 it stops at 2.648307 s on the
/// contact friction row of `brake`.
#[test]
fn fourteens_minimal_stops_on_a_friction_row_past_its_stop() {
    let sc = Scene::parse(TRIAGE_0018_MINIMAL, None).unwrap();
    let r = run(&sc, None, None).unwrap();
    let t = r.solver.t;
    match &r.error {
        None => println!("the minimal ran to its end, {} s", sc.scenario.duration),
        Some(e) => {
            let msg = e.to_string();
            println!("the minimal stopped at t = {t:.6} s: {msg}");
            assert!(t > MINIMAL_STOP, "stopped at {t} s");
            assert!(msg.contains("friction row"), "{msg}");
        }
    }
}
