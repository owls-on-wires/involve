//! Rung AJ.9's tests of the law's step-side fixes (goal-v1.23.1's item 8), each on its report's
//! scene: a law the step holds seated, its multiplier carrying its load, is closed though Newton
//! leaves its gap past `GAP_HOLD` within the step's reach on the row (GitHub #13, triage 0017);
//! and a periodic table whose seam lies in a face, read as no knot, runs past the stop its
//! roundoff knot made (GitHub #12, triage 0016).

use super::{GAP_HOLD, Solver, law_open, law_reach};
use crate::model::Model;

/// GitHub #13's minimal scene (triage 0017, its meshes dropped: they decide nothing here): a
/// motor turns the Shaft, whose spline law `drive` (781 rows, a Geneva-like step with a dwell
/// of slope 2e-4) carries the Units drum against its 0.0005 N m drag; a stay cable between two
/// fixed bodies, which a tendon scene needed before 2.0.0 (rung AN.4).  `newton_tol` is the
/// default.
const TRIAGE_0017: &str = include_str!("../../tests/laws/triage-0017-minimal.json");

/// Rung AJ.9 (GitHub #13): the drive law, pushed all the while, never opens.  Over the
/// minimal's run (its `duration`, 3 s, where 1.23.0 wrote 2127 spurious pairs) its gap passes `GAP_HOLD` with its multiplier at its load (the case: counted at each
/// step, the test fails if it never does), each such step within the step's reach on the row;
/// the watch writes no spell.  The rule itself: a gap past the reach is open whatever the
/// multiplier, and a gap past `GAP_HOLD` with the multiplier zero is open.
#[test]
fn a_held_law_at_its_reach_writes_no_law_spell() {
    let sc = involve_scene::Scene::parse(TRIAGE_0017, None).unwrap();
    let mut sol = Solver::new(Model::new(&sc, None).unwrap()).unwrap();
    let tol = sol.model.newton_tol;
    // the law's own rows' gam (rung AI.6), as the watch reads it; the step's h is the model's
    // on this run (no halving: the test's case)
    let reach = law_reach(tol, sol.law_gam(0, sol.model.h));
    println!("newton_tol {tol:e}, reach {reach:.3e} (GAP_HOLD {GAP_HOLD:e})");
    assert!(reach > GAP_HOLD, "the case needs a reach past GAP_HOLD");
    let (mut past, mut widest, mut least) = (0usize, 0.0f64, f64::INFINITY);
    sol.advance_until(sc.scenario.duration, &mut |s: &Solver| {
        let gap = s.last.law[0].gap;
        let lam = s.ll[0] + s.ll[1];
        if gap > GAP_HOLD {
            past += 1;
            widest = widest.max(gap);
            least = least.min(lam);
        }
        None
    })
    .unwrap();
    println!(
        "{past} steps with the gap past GAP_HOLD, the widest {widest:.3e}, the least multiplier \
         there {least:.3e}; opens {:?}, closes {:?}",
        sol.law_watch.opens, sol.law_watch.closes
    );
    assert!(
        past > 0,
        "no step left the gap past GAP_HOLD: the case is not #13's"
    );
    assert!(widest <= reach, "a gap {widest:e} past the reach {reach:e}");
    assert!(
        least > tol,
        "the law unloaded at a gap past GAP_HOLD: {least:e}"
    );
    assert_eq!(sol.law_watch.opens, [0]);
    assert_eq!(sol.law_watch.closes, [0]);
    assert!(sol.law_watch.spells.is_empty());
    // the rule at its edges: open past the reach at any load, and past GAP_HOLD unloaded
    let gap = 0.5 * (GAP_HOLD + reach);
    assert!(!law_open(gap, 5e-4, reach, tol));
    assert!(law_open(gap, 0.0, reach, tol));
    assert!(law_open(gap, tol, reach, tol));
    assert!(law_open(2.0 * reach, 5e-4, reach, tol));
    assert!(!law_open(GAP_HOLD, 0.0, reach, tol));
}

/// GitHub #12's probe (triage 0016, its meshes dropped): a pendulum escapement whose `entry`
/// law's periodic table has its seam in the middle of its slope-20 lock face, its last row
/// written to 12 digits; `newton_tol` 1e-6.
const TRIAGE_0016_PROBE: &str = include_str!("../../tests/laws/triage-0016-probe.json");

/// Where 1.23.0 stopped the probe: "the step does not converge" at t = 0.688030 s.
const PROBE_STOP: f64 = 0.688_030;

/// Rung AJ.9 (GitHub #12): the probe runs past its stop, a tenth of a second on, with no
/// halved step: the seam a roundoff knot no longer gives the face a second row
/// (`a_law_knot_whose_slope_changes_by_roundoff_is_no_knot`, in `law.rs`).
#[test]
fn a_law_seam_on_a_face_runs_past_its_stop() {
    let sc = involve_scene::Scene::parse(TRIAGE_0016_PROBE, None).unwrap();
    let mut sol = Solver::new(Model::new(&sc, None).unwrap()).unwrap();
    let entry = &sol.model.laws[0];
    assert_eq!(entry.name, "entry");
    let n = i64::try_from(entry.pieces()).unwrap();
    assert!(!entry.convex(0) && !entry.convex(n), "the seam is no knot");
    let t_end = PROBE_STOP + 0.1;
    sol.advance(t_end)
        .unwrap_or_else(|e| panic!("the probe stopped: {e}"));
    println!(
        "the probe at t = {:.6} s: {} steps, {} halved",
        sol.t, sol.counters.steps, sol.counters.halvings
    );
    assert!(sol.t >= t_end - 1e-9);
    assert_eq!(sol.counters.halvings, 0);
}

/// Issue 0006's escapement cut to a case (rung AM.6, the ladder's `law_fine_step`):
/// `escapement_strike`'s wheel and pallet, the wheel's inertia and its motor's torque a hundred
/// times the exhibit's, at a step under the law row's crossover `sqrt(I (face + back) ulp(P) /
/// newton_tol)` (the ladder's derive asserts it).
const FINE_STEP: &str = include_str!("../../../../tests/cases/law_fine_step/scene.json");

/// Rung AM.6 (issue 0006): the escapement under its crossover runs to its end with no step
/// halved (1.26.0 halved its first foot's step to the floor and stopped there, at 0.11 s), and
/// wherever a committed step leaves both of the law's rows engaged (the wheel in a foot, the
/// face's line and the next back's across the period's wrap) each row's reach is both lines'
/// together, `d_0 + d_1`, `d_j = ulp(q_b) + |f'_j| ulp(q_a) + ulp(f_j)`: the back's own `d_1`
/// is under a hundredth of the face's, and its row stood at 21 times a floor counted from it.
#[test]
fn a_law_held_in_its_foot_under_its_crossover_reads_both_lines_reach() {
    let sc = involve_scene::Scene::parse(FINE_STEP, None).unwrap();
    let mut sol = Solver::new(Model::new(&sc, None).unwrap()).unwrap();
    let u = crate::linalg::ulp;
    let (mut both, mut checked) = (0usize, 0usize);
    sol.advance_until(sc.scenario.duration, &mut |s: &Solver| {
        let (lw, at, ev) = (&s.model.laws[0], &s.last.law[0], &s.last);
        let gam = s.law_gam(0, s.model.h);
        let reach = s.law_reaches(ev, 0, gam);
        if let [Some(r0), Some(r1)] = reach {
            both += 1;
            let d = |j: usize| {
                at.rows[j].map_or(0.0, |l| {
                    u(ev.q1[lw.b]) + l.fp.abs() * u(ev.q1[lw.a]) + u(l.f)
                })
            };
            let (d0, d1) = (d(0), d(1));
            assert!(
                r0.to_bits() == r1.to_bits() && (r0 - (d0 + d1)).abs() <= f64::EPSILON * (d0 + d1),
                "t = {}: the rows' reaches {r0:e} and {r1:e}, both lines' {:e}",
                s.t,
                d0 + d1
            );
            if d0.min(d1) > 0.0 {
                checked += 1;
            }
        }
        None
    })
    .unwrap_or_else(|e| panic!("the escapement under its crossover stopped: {e}"));
    println!(
        "the escapement under its crossover at t = {:.6} s: {} steps, {} halved, {} at the \
         floor; {both} committed steps with both rows engaged ({checked} with both lines)",
        sol.t, sol.counters.steps, sol.counters.halvings, sol.counters.at_floor
    );
    assert!(sol.t >= sc.scenario.duration - 1e-9);
    assert_eq!(sol.counters.halvings, 0);
    assert!(
        sol.counters.at_floor > 0,
        "no step at its floor: not the case"
    );
    assert!(checked > 0, "no step with both rows engaged: not the case");
}
