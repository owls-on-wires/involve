//! Rung AM.4's tests of a seated row's held gap (goal-v1.27.0's item 1, GitHub #38, triage
//! 0043): `Solver::law_gref`, `Solver::contact_gref` and the stops' `Solver::stop_gref` never
//! snap a loaded row's gap past `GAP_HOLD` to 0 in one step where the row is in a hold (its
//! rate fixed by the other rows holding a rate, `seat::Seat`).  Each brings it back toward the
//! band's edge by at most the step's reach on its row (`SEAT_SHARE` of `newton_tol` times the
//! row's own gam, [`seated_gref`]), a move whose residual is past `newton_tol`, so the step makes
//! it, and small enough that the stuck rows take it.  Until
//! 1.26.0 each snapped it to 0: on the lock's hold, a gap of 1e-12 m over a gam of about 2e-5
//! at the case's step, a residual some five times `newton_tol`, growing as 1/h^2 with each
//! halving.  Outside a hold the rule is as before (a row Newton closes by moving its body).
//! And `law_reach` is past the band, so `law_open`'s force test decides a loaded law just past
//! it (`law_open_reach_halved`).

use super::seat::SEAT_SHARE;
use super::{GAP_HOLD, Solver, law_open, law_reach, seated_gref};
use crate::model::Model;

/// GitHub #38's minimal scene, the ladder's `law_seated_drift` (its meshes dropped): a plug held
/// by a bow spring against a pin's shoulder (the contact `block`), the pin on its cut (the law
/// `bitting3`, friction stuck), nothing moving from 1.2 s.
const LOCK: &str = include_str!("../../../../tests/cases/law_seated_drift/scene.json");

/// A block resting on a seat under its weight: one stop, loaded, and the slide's drag (0.5 N),
/// stuck at rest, holding the same rate: a hold.  A stay
/// cable between two points of the frame, which a tendon scene needed before 2.0.0 (rung
/// AN.4).  `DRAG` is replaced by the drag's entry, or by nothing for the block on its stop
/// alone.
const SEATED: &str = r#"{"involve_scene": 17, "mesh_deflection": 1e-6,
 "bodies": [
  {"name": "Frame", "kind": "fixed", "guides": [
    {"kind": "face", "name": "seat", "point": [0, 0, 0], "normal": [0, 0, 1], "u": [1, 0, 0],
     "u0": -0.05, "u1": 0.05, "v0": -0.05, "v1": 0.05}]},
  {"name": "Block", "kind": "slide", "position": [0, 0, 0], "axis": [0, 0, 1], "mass": 0.1,
   "guides": [{"kind": "face", "name": "pad", "point": [0, 0, 0], "normal": [0, 0, -1],
               "u": [1, 0, 0], "u0": -0.01, "u1": 0.01, "v0": -0.01, "v1": 0.01}]}
 ],
 "scenario": {"gravity": [0, 0, -9.81], "duration": 0.05, "output_rate": 100,
  "stops": [{"body_a": "Frame", "face_a": "seat", "body_b": "Block", "face_b": "pad"}]},
 "solver": {"mode": "tendon"},
 "tendons": {DRAG"cables": [{"name": "tie", "EA": 2000, "diameter": 0.001, "slack": 0.05,
  "nodes": [{"type": "end", "body": "Frame", "point": [0, 0.1, 0.02]},
            {"type": "end", "body": "Frame", "point": [0, 0.11, 0.02]}]}]}}"#;

/// The drag's entry for [`SEATED`].
const DRAG: &str = r#""joints": [{"body": "Block", "drag": 0.5}], "#;

/// The solver of `text` run to `t`.
fn run_to(text: &str, t: f64) -> Solver {
    let sc = involve_scene::Scene::parse(text, None).unwrap_or_else(|e| panic!("reads: {e}"));
    let md = Model::new(&sc, None).unwrap_or_else(|e| panic!("the model builds: {e}"));
    let mut sol = Solver::new(md).unwrap_or_else(|e| panic!("the solver builds: {e}"));
    sol.advance_until(t, &mut |_: &Solver| None)
        .unwrap_or_else(|e| panic!("runs to {t}: {e}"));
    // the references are read at the case's own step, as an attempt of the next step sets them
    let h = sol.model.h;
    sol.seat_h = h;
    sol
}

/// Sets row `what`'s committed gap through `set`, prepares the step's holds at the case's step
/// (as an attempt does) and reads its reference through `get`.
fn at(sol: &mut Solver, set: &mut dyn FnMut(&mut Solver), get: &dyn Fn(&Solver) -> f64) -> f64 {
    set(sol);
    let h = sol.model.h;
    sol.seat_prepare(h);
    get(sol)
}

/// What each test holds of one row's reference `gref(g0)`, its gap set to `g0`, at the row's own
/// gam `gam` (as the step's rows read it): within the band, the gap; past the band and past the
/// reach, moved toward the band by the reach exactly and not to 0, its residual on the row past
/// Newton's tolerance and within `SEAT_SHARE` of it; past the band within the reach, at the
/// band's edge, not 0; and the
/// old snap's residual past `newton_tol` (the case's: the step could not take it).  `slack` is
/// how finely the test can set the gap (m): a law's through its follower's coordinate, to a few
/// of that coordinate's ulps; a stop's or a contact's exactly.
fn holds(what: &str, (tol, gam, slack): (f64, f64, f64), gref: &mut dyn FnMut(f64) -> f64) {
    let reach = SEAT_SHARE * tol * gam;
    println!("{what}: newton_tol {tol:e}, gam {gam:.4e}, reach {reach:.4e} m");
    assert!(
        reach < GAP_HOLD,
        "{what}: the case is one whose step resolves less than GAP_HOLD"
    );
    // within the band: held where it is, as before
    let inside = 0.5 * GAP_HOLD;
    assert!((gref(inside) - inside).abs() <= slack);
    assert!((gref(-inside) + inside).abs() <= slack);
    for g0 in [2.0 * GAP_HOLD, GAP_HOLD + 10.0 * reach, -2.0 * GAP_HOLD] {
        let r = gref(g0);
        println!(
            "  g0 {g0:.6e} -> g_ref {r:.6e} (the old snap: 0, residual {:.3e})",
            g0 / gam
        );
        assert!(r.abs() > 0.0, "{what}: g0 {g0:e} snapped to 0");
        assert!(
            r.abs() >= GAP_HOLD,
            "{what}: g0 {g0:e} moved inside the band: {r:e}"
        );
        assert!(
            r.signum() * g0.signum() > 0.0,
            "{what}: g0 {g0:e} moved past zero: {r:e}"
        );
        // the move is the reach: a residual on the row of `SEAT_SHARE` times Newton's
        // tolerance, past it, so the step that takes it moves the body by at least the rest
        // (rung AM.4's attempt 2: at half the tolerance the step accepted the move unmade and
        // the gap drifted on, to 9.5e-11 m over the lock's hold held to 6 s)
        let moved = (g0 - r).abs();
        assert!(
            (moved - reach).abs() <= slack,
            "{what}: g0 {g0:e} moved {moved:e}, not the reach {reach:e}"
        );
        assert!(
            (moved - slack) / gam > tol,
            "{what}: g0 {g0:e} moved {moved:e}, a residual the step accepts unmade"
        );
        assert!((moved - slack) / gam <= SEAT_SHARE * tol * (1.0 + 1e-9));
        // the old rule: snapped to 0, a residual the step does not resolve
        assert!(
            g0.abs() / gam > tol,
            "{what}: the old snap was within the step's reach"
        );
    }
    // past the band by less than the reach: to the band's edge, not to 0; within `tol gam` of
    // the edge (the gap a converged step leaves the row at, `law_reach`) a residual the step
    // accepts as it stands, and past that one it must take, to within `tol gam` of the edge
    for near in [GAP_HOLD + 0.25 * reach, GAP_HOLD + 0.75 * reach] {
        let r = gref(near);
        assert!(
            (r - GAP_HOLD).abs() <= slack,
            "{what}: {near:e} -> {r:e}, not the band's edge"
        );
    }
}

/// The pure rule at its edges: an unloaded row past the band is open (0, as before), a gap that
/// is not a number is 0, a reach that is not a positive number holds the gap.
#[test]
fn seated_gref_at_its_edges() {
    let g0 = 3.0 * GAP_HOLD;
    assert!(seated_gref(g0, false, 1e-13).abs() <= 0.0);
    assert!(seated_gref(f64::NAN, true, 1e-13).abs() <= 0.0);
    assert!(seated_gref(f64::INFINITY, true, 1e-13).abs() <= 0.0);
    assert!((seated_gref(g0, true, f64::NAN) - g0).abs() <= f64::EPSILON * g0);
    assert!((seated_gref(g0, true, -1.0) - g0).abs() <= f64::EPSILON * g0);
    assert!((seated_gref(g0, true, 0.0) - g0).abs() <= f64::EPSILON * g0);
    // a reach past the gap's excess: the band's edge, never past it
    assert!((seated_gref(g0, true, 1.0) - GAP_HOLD).abs() <= f64::EPSILON * GAP_HOLD);
    assert!((seated_gref(-g0, true, 1.0) + GAP_HOLD).abs() <= f64::EPSILON * GAP_HOLD);
}

/// The lock's `block` contact on its hold (1.3 s, the plug held against the pin's shoulder by
/// its bow, the pin's law and its stuck friction fixing the same two rates): its reference
/// never snaps a gap past `GAP_HOLD` to 0, and an unloaded contact's is 0.
#[test]
fn contact_gref_never_snaps_a_seated_gap_past_gap_hold() {
    let mut sol = run_to(LOCK, 1.3);
    let tol = sol.model.newton_tol;
    assert!(
        sol.last.lk[0] > tol,
        "the block is loaded on the hold: {:e}",
        sol.last.lk[0]
    );
    let free = sol.free.clone();
    let gam = sol.geometric_gams(&sol.last.clone(), sol.seat_h, &free).1[0];
    holds(
        "contact block",
        (tol, gam, 4.0 * f64::EPSILON * GAP_HOLD),
        &mut |g0| {
            at(&mut sol, &mut |s| s.last.ck[0].gap.g = g0, &|s| {
                s.contact_gref(0)
            })
        },
    );
    // unloaded: an open row's target, 0, as before
    sol.last.lk[0] = 0.0;
    let r = at(
        &mut sol,
        &mut |s| s.last.ck[0].gap.g = 2.0 * GAP_HOLD,
        &|s| s.contact_gref(0),
    );
    assert!(r.abs() <= 0.0);
}

/// The lock's `bitting3` law on its hold: its loaded row's reference never snaps a gap past
/// `GAP_HOLD` to 0, and an unloaded row's is 0.
#[test]
fn law_gref_never_snaps_a_seated_gap_past_gap_hold() {
    let mut sol = run_to(LOCK, 1.3);
    let tol = sol.model.newton_tol;
    // the row that carries the pin
    let j = usize::from(sol.last.ll[1] > sol.last.ll[0]);
    assert!(
        sol.last.ll[j] > tol,
        "the law is loaded on the hold: {:?}",
        sol.last.ll
    );
    assert!(
        !sol.last.law_cycle.get(j).copied().unwrap_or(false),
        "not AM.3b's cycle"
    );
    let free = sol.free.clone();
    let gam = sol.law_gams(sol.seat_h, &free)[0];
    let (b, s) = (sol.model.laws[0].b, sol.model.laws[0].s);
    let qb = sol.q[b];
    let gc = sol.last.law[0]
        .row(j, s, qb)
        .unwrap_or_else(|| panic!("row {j} has a line"))
        .0;
    // the gap set through q_b, to its ulps (q_b's and the line's value at q_a, both about 8e-4)
    let slack = 8.0 * f64::EPSILON * qb.abs().max(1e-3);
    holds("law bitting3", (tol, gam, slack), &mut |g0| {
        // the row's gap s (q_b - L_j(q_a)) set to g0 through the follower's coordinate
        at(&mut sol, &mut |x| x.q[b] = qb + s * (g0 - gc), &|x| {
            x.law_gref(0, j)
        })
    });
    sol.last.ll[j] = 0.0;
    let r = at(
        &mut sol,
        &mut |x| x.q[b] = qb + s * (2.0 * GAP_HOLD - gc),
        &|x| x.law_gref(0, j),
    );
    assert!(r.abs() <= 0.0);
}

/// A block resting on its seat under its weight, its slide's drag stuck: the stop's reference
/// never snaps a gap past `GAP_HOLD` to 0, and an unloaded stop's is 0.
#[test]
fn stop_gref_never_snaps_a_seated_gap_past_gap_hold() {
    let mut sol = run_to(&SEATED.replace("DRAG", DRAG), 0.01);
    let tol = sol.model.newton_tol;
    assert!(
        sol.last.lam[0] > tol,
        "the block rests on its stop: {:e}",
        sol.last.lam[0]
    );
    let free = sol.free.clone();
    let gam = sol.geometric_gams(&sol.last.clone(), sol.seat_h, &free).0[0];
    holds(
        "stop Frame.seat|Block.pad",
        (tol, gam, 4.0 * f64::EPSILON * GAP_HOLD),
        &mut |g0| at(&mut sol, &mut |s| s.last.g[0] = g0, &|s| s.stop_gref(0)),
    );
    sol.last.lam[0] = 0.0;
    let r = at(&mut sol, &mut |s| s.last.g[0] = 2.0 * GAP_HOLD, &|s| {
        s.stop_gref(0)
    });
    assert!(r.abs() <= 0.0);
}

/// Outside a hold the rule is as before (rung AM.4's probe: `escapement_strike` at half its
/// step moved where any loaded row was relaxed): the block on its stop alone, nothing else
/// fixing its rate, has a gap past `GAP_HOLD` snapped to 0, a move Newton makes by moving the
/// block.
#[test]
fn a_seated_gap_outside_a_hold_snaps_as_before() {
    let mut sol = run_to(&SEATED.replace("DRAG", ""), 0.01);
    let tol = sol.model.newton_tol;
    assert!(
        sol.last.lam[0] > tol,
        "the block rests on its stop: {:e}",
        sol.last.lam[0]
    );
    let r = at(&mut sol, &mut |s| s.last.g[0] = 2.0 * GAP_HOLD, &|s| {
        s.stop_gref(0)
    });
    assert!(r.abs() <= 0.0, "the stop alone is no hold: {r:e}");
    let inside = 0.5 * GAP_HOLD;
    let r = at(&mut sol, &mut |s| s.last.g[0] = inside, &|s| s.stop_gref(0));
    assert!((r - inside).abs() <= f64::EPSILON * GAP_HOLD);
}

/// `law_open`'s force test where the step's reach on the row is under `GAP_HOLD` (the lock's pin
/// at half its step, `law_open_reach_halved`): a law carrying its load just past the band is
/// closed, as it is unloaded open; until 1.26.0 the reach was `max(GAP_HOLD, newton_tol gam)`,
/// `GAP_HOLD` itself here, and the same gap read open at any load (1.26.0 wrote the pair at
/// 1.552400 s on the pin pressed at 1.48 N, its gap 1.0000135e-12 m).
#[test]
fn law_open_keeps_its_force_test_where_the_reach_is_under_gap_hold() {
    let sc = involve_scene::Scene::parse(LOCK, None).unwrap_or_else(|e| panic!("reads: {e}"));
    let md = Model::new(&sc, None).unwrap_or_else(|e| panic!("the model builds: {e}"));
    let sol = Solver::new(md).unwrap_or_else(|e| panic!("the solver builds: {e}"));
    let tol = sol.model.newton_tol;
    let h = 0.5 * sol.model.h;
    let gam = sol.law_gam(0, h);
    let reach = law_reach(tol, gam);
    println!(
        "half the step {h:e}: tol gam {:.4e}, reach {reach:.6e}",
        tol * gam
    );
    assert!(
        tol * gam < GAP_HOLD,
        "the case's step resolves less than GAP_HOLD"
    );
    // the reach is strictly past the band: the force test has room, and the old larger did not
    assert!(reach > GAP_HOLD);
    assert!(GAP_HOLD.max(tol * gam) <= GAP_HOLD);
    let gap = GAP_HOLD + 0.5 * tol * gam;
    let load = 1.48;
    assert!(
        !law_open(gap, load, reach, tol),
        "a loaded law just past the band read open"
    );
    assert!(
        law_open(gap, 0.0, reach, tol),
        "an unloaded law past the band reads open"
    );
    // the old reach read it open at its load
    assert!(law_open(gap, load, GAP_HOLD.max(tol * gam), tol));
    // past the reach it is open at any load, as before
    assert!(law_open(2.0 * reach, load, reach, tol));
    assert!(!law_open(GAP_HOLD, 0.0, reach, tol));
}
