//! The tendon mode's own checks, without the Python reference (they run in
//! CI too): T.1's static hang against m g L / EA; a seated stop with its
//! slide friction stuck, the statically indeterminate pair `GAP_HOLD` and
//! `SINGULAR_PIVOT` exist for (rung 5.2, attempt 3); the motor
//! with its no-back (two-way and one-way), duty table, duty cap, torque
//! limit, hinge drag and thrust bearing, and a slide's drag, against
//! Involve's own numbers: rung R.4's were the Python engine's, and each
//! change since moved them to Involve's run, checked at S.2 and P.1 against
//! a copy of that engine patched with the same change (a second
//! implementation of the algorithm, agreeing to 1e-9); since rung C.2's
//! locate they are Involve's alone (Newton 5469, where the patched copy,
//! last ported at P.3, gives 5470: `PY_MOTOR`'s comments, and
//! `docs/model.md`, "Cords"); and the model's refusals of what a scene may
//! not ask for.  The comparison with the frozen
//! reference was the Python engine's `tools/compare_reference.py`'s until
//! goal-v1.4.0; since rung C.3 the runs are held by the golden digests
//! (`crates/involve/tests/golden.rs`) and reference.rs's step counts.
//!
//! Determinism, held here in process until goal-v1.4.0's rung C.4b, is the
//! ladder harness's now (`crates/involve/tests/ladders.rs`: each
//! invariance case run twice writes its four files identical to the byte).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::fmt::Write as _;

use involve_geom::consts::NEWTON_TOL;
use involve_scene::Scene;
use involve_tendon::{Error, run};

/// levelT.hang((0, 0, -1)) as its scene file has it (the fields the tendon
/// mode reads; the reader fills the rest with the format's defaults): a
/// 0.2 kg load on a vertical slide 0.4 m under a fixed end, a cord of EA
/// 2000 N damped at the scene's zeta 0.5.
const HANG: &str = r#"{"involve_scene": 3,
 "bodies": [{"name": "Top", "kind": "fixed"},
            {"name": "Load", "kind": "slide", "position": [0.0, 0.0, -0.4], "mass": 0.2, "axis": [0.0, 0.0, -1.0]}],
 "scenario": {"gravity": [0.0, 0.0, -9.81], "duration": 0.3, "output_rate": 200.0},
 "solver": {"mode": "tendon"},
 "tendons": {"cables": [{"name": "hanger", "EA": 2000.0, "diameter": 0.0005, "material": "cord",
                         "damping": 0.00632455532033676,
                         "nodes": [{"type": "end", "body": "Top", "point": [0, 0, 0]},
                                   {"type": "end", "body": "Load", "point": [0, 0, 0]}]}],
             "settings": {"step": 0.0001}}}"#;

/// B (0.05 kg) on a vertical slide with rail friction (mu 0.3 against its
/// parent A, the normal force from a 0.5 N side load) falls 2 mm onto its
/// stop, 0.9 m from the origin (so the seated gap is float64's roundoff,
/// not zero), pushed by gravity and a 0.2 N load; a slack tether.  Seated,
/// the stop's row and the stuck friction's row fix the same motion: the
/// Jacobian is singular and the split of the load between the stop's force
/// and the friction's is undetermined.  Built at rung R.3 (0.2.0) with the
/// Python engine's level T scene helpers (the probe script was not kept);
/// there the Python engine and this one agreed on it within phase R's
/// tolerances.
const SEATED: &str = r#"{"involve_scene": 3, "friction": [["slider", "rail", 0.3]], "bodies": [{"name": "A", "kind": "fixed", "material": "rail", "position": [0.31, -0.27, 0.9], "mass": null, "axis": null, "guides": [{"kind": "face", "name": "land", "point": [0, 0, 0], "normal": [0, 0, 1], "u": [1, 0, 0], "u0": -0.01, "u1": 0.01, "v0": -0.01, "v1": 0.01}]}, {"name": "B", "kind": "slide", "material": "slider", "position": [0.31, -0.27, 0.902], "mass": 0.05, "axis": [0, 0, 1], "guides": [{"kind": "face", "name": "collar", "point": [0, 0, 0], "normal": [0, 0, -1], "u": [1, 0, 0], "u0": -0.005, "u1": 0.005, "v0": -0.005, "v1": 0.005}]}, {"name": "Top", "kind": "fixed", "material": "default", "position": [0.0, 0.0, 0.0], "mass": null, "axis": null, "guides": []}], "scenario": {"gravity": [0.0, 0.0, -9.81], "duration": 0.3, "output_rate": 200.0, "loads": [{"body": "B", "point": [0, 0, 0], "force": [[0.0, 0.5, 0, -0.2], [1.0, 0.5, 0, -0.2]]}], "stops": [{"body_a": "A", "face_a": "land", "body_b": "B", "face_b": "collar"}]}, "solver": {"mode": "tendon"}, "mesh_deflection": 1e-06, "tendons": {"cables": [{"name": "tether", "EA": 2000.0, "diameter": 0.0005, "material": "cord", "nodes": [{"type": "end", "body": "Top", "point": [0.31, -0.27, 1.1]}, {"type": "end", "body": "B", "point": [0, 0, 0.01]}], "slack": 0.01}], "joints": [{"body": "B", "parent": "A"}], "settings": {"step": 0.0001}}}"#;

#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "a test's quantities, named as in its derivation"
)]
fn hang_static_stretch() {
    let sc = Scene::parse(HANG, None).unwrap();
    let r = run(&sc, None, None).unwrap();
    assert!(r.error.is_none());
    let (m, g, l, ea) = (0.2, 9.81, 0.4, 2000.0);
    let expect = m * g * l / ea;
    let last = r.frames.last().unwrap();
    let q = last.q[0];
    // test_T_1_hang's tolerance: 10 Newton residuals' worth of stretch
    let tol = 10.0 * NEWTON_TOL * l / ea;
    assert!(
        (q - expect).abs() <= tol,
        "stretch {q:e}, expected {expect:e}"
    );
    assert!((last.tension[0] - m * g).abs() <= 10.0 * NEWTON_TOL);
    assert_eq!(r.frames.len(), 61);
    let c = r.solver.counters;
    assert_eq!((c.steps, c.halvings), (3000, 0));
}

#[test]
fn seated_stop_with_stuck_friction() {
    let sc = Scene::parse(SEATED, None).unwrap();
    let r = run(&sc, None, None).unwrap();
    assert!(r.error.is_none(), "{:?}", r.error);
    let c = r.solver.counters;
    // the seated pair is met, by the least-norm direction, and never by halving the step
    assert_eq!(c.halvings, 0);
    assert!(
        c.least_norm > 0,
        "SINGULAR_PIVOT's direction never taken: {c:?}"
    );
    let last = r.frames.last().unwrap();
    // seated: the gap held at roundoff (GAP_HOLD's scale), not driven open or shut
    assert!(
        last.stop_gap[0].abs() <= 1e-11,
        "gap {:e}",
        last.stop_gap[0]
    );
    assert!(last.v[0].abs() < 1e-9, "v {:e}", last.v[0]);
    // however the load splits, stop and friction together carry B's weight and the 0.2 N
    // (the friction's force on B is +f along the axis, the stop's +lam)
    let want = 0.05 * 9.81 + 0.2;
    let carried = last.stop_force[0] + last.friction[0];
    assert!(
        (carried - want).abs() < 1e-6,
        "lam {} + f {} against {want}",
        last.stop_force[0],
        last.friction[0]
    );
    // the friction within its bound mu N (0.3 x 0.5 N)
    assert!(last.friction[0].abs() <= 0.3 * 0.5 * (1.0 + 1e-9));
}

/// `T1/drum_p0mm`'s drum and hanging mass with the drum made a free hinge on
/// a motor (rung R.4's scratch scene, made by phase R's
/// `motor_scenes.py`): duty 1 (to 0.04 s), 0 (the no-back's hold), -0.6, 0;
/// a duty cap by the drum's angle (active: the duty 1 is capped to 0.8 -
/// 0.5 x 0.25 rad^-1 q), the driver's torque limit 0.045 N m (active at the
/// start: 0.06 x 0.8 > 0.045); the hinge's drag 0.0005 N m and thrust
/// bearing (mu 0.2 at 4 mm, the axial pull a 2 - 3 N side load on the
/// drum); the mass's slide drag 0.05 N without a parent.  No reference
/// scene has a one-way no-back, a slide drag without a parent or a duty
/// that changes sign, so at rung R.4 these were checked against the Python
/// engine's run of the same scene (`python3 -m involve.run scene.json --out DIR
/// --no-check`, BLAS at one thread; both engines' tendon.npz compared with
/// `tools/compare_reference.py`'s tolerances: every array equal or within
/// 5e-10 of its tolerance).
const MOTOR: &str = r#"{"involve_scene": 3, "friction": [],
 "bodies": [{"name": "Drum", "kind": "hinge", "material": "default", "position": [0, 0, 0], "quaternion": [0.0, 0.0, 0.0, 1.0], "mass": 0.02, "inertia": [[2e-06, 0.0, 0.0], [0.0, 2e-06, 0.0], [0.0, 0.0, 2e-06]], "axis": [-0.0, -1.0, -0.0]},
            {"name": "Mass", "kind": "slide", "material": "default", "position": [-0.006, -0.0, -0.15], "quaternion": [0.0, 0.0, 0.0, 1.0], "mass": 0.3, "inertia": null, "axis": [0, 0, -1]}],
 "drives": [{"body": "Drum", "type": "motor", "stall_torque": 0.06, "noload_speed": 40.0, "torque_limit": 0.045, "duty": [[0.0, 1.0], [0.04, 1.0], [0.05, 0.0], [0.12, 0.0], [0.13, -0.6], [0.2, -0.6], [0.21, 0.0], [0.3, 0.0]]}],
 "scenario": {"gravity": [0.0, 0.0, -9.81], "duration": 0.3, "output_rate": 200.0, "loads": [{"body": "Drum", "point": [0.0, 0.0, 0.0], "force": [[0.0, 0.0, -2.0, 0.0], [0.3, 0.0, -3.0, 0.0]]}]},
 "solver": {"mode": "tendon"},
 "tendons": {"cables": [{"name": "line", "EA": 2000.0, "diameter": 0.0005, "material": "cord", "damping": 0.004743416490252569, "pretension": 2.943,
                         "nodes": [{"type": "drum", "body": "Drum", "point": [0, 0, 0], "axis": [-0.0, -1.0, -0.0], "ref": [-1, 0, 0], "radius": 0.006, "pitch": 0.0, "anchor": 0.0, "z": 0.0, "wound": 25.132741228718345},
                                   {"type": "end", "body": "Mass", "point": [0, 0, 0]}]}],
             "settings": {"step": 0.0001},
             "joints": [{"body": "Drum", "noback": true, "mu": 0.2, "radius": 0.004, "drag": 0.0005, "duty_cap": [[-1.0, 0.9, 0.9], [0.0, 0.8, 0.5], [2.0, 0.3, 0.7]]},
                        {"body": "Mass", "drag": 0.05}]}}"#;

/// The answers on MOTOR with `noback` as given: (Newton iterations; at the
/// last frame q of the drum and the mass, the tension, the drum's and the
/// mass's friction forces, the drum's motor torque; the drum's angle at 0.1
/// s).  Rung R.4's were the Python engine's; each move since (S.1, S.2,
/// P.1, C.2) made them Involve's own, and the comments below record what a
/// copy of the Python engine patched with the same change gave then.
struct PyAnswer {
    noback: &'static str,
    newton: usize,
    q: [f64; 2],
    tension: f64,
    friction: [f64; 2],
    drive: f64,
    q_hold: f64,
}

const PY_MOTOR: [PyAnswer; 3] = [
    // two-way: held while the duty is 0 (0.05 - 0.12 s and from 0.21 s).  Corrected at rung S.1
    // (1.3.0's rule 5): the step ending at 0.21 s is now held, its duty there 0 exactly; on
    // the summed clock (Python's and Involve's before S.1) that step ended at 0.20999999999999996
    // s, where the table's ramp from -0.6 still gave -2.4e-15, and the drum turned one more step.
    //
    // Moved at rung S.2 (1.3.0's item 1): the cord goes slack while the no-back holds and
    // comes taut again, and the damping's rate is now the cord's own stretch's, counted from zero
    // where the segment was slack (S.1's values, q 0.7830418242328825, tension 2.965058965338496,
    // drive -0.01779035452085544, q at 0.1 s 1.4751999482425755, were the old law's).  The Python
    // engine with the same two changes made to a copy of it (the rate from max(eps_prev, 0); a
    // node holds where both tensions are zero and a segment is slack; S.2's probe, not kept),
    // with the knot at 0.2099999999 s as S.1 held it, gives q 0.7831003894525314 and Newton 5457
    // (13907 for -1): these to 4.2e-10.
    //
    // Moved at rung P.1 (1.3.1's item 1): the cord comes taut again at 0.0305 s within a
    // step, and the step is now split at that instant (2.2037417806611847e-5 s into it), so the
    // damper pulls c v from the contact (S.2's values, q 0.7831003890280099, tension
    // 2.9650580359676937, drive -0.017790348944569212, q at 0.1 s 1.4752616885650371, Newton 5457,
    // were the ramped catch's).  The Python engine with S.2's two changes and the same split
    // ported to it (P.1's probe, not kept: the instant located to the same double in the
    // same 4 solves) gives q 0.7831012816741751 and Newton 5470 (13920 for -1): these to 4.2e-10,
    // the knot's difference as before.
    //
    // Newton 5469 since rung C.2 (v1.5's deferred locate fix): the locate's third solve, after a
    // taut one, aims by the taut side's secant, and its four solves land the instant 8.2e-12 s
    // earlier (2.2037396673690452e-5 s), within `SPLIT_TOL` of the step as before, one Newton
    // iteration fewer over the run (q at the end 7.5e-11 rad from P.1's; the Python port's locate
    // is P.3's, so 5470 there).
    PyAnswer {
        noback: "true",
        newton: 5469,
        q: [0.7831012812496794, 0.004700311353185132],
        tension: 2.9650580218092415,
        friction: [0.0, 0.02205802180488709],
        drive: -0.017790348859617562,
        q_hold: 1.4752626291446174,
    },
    // one-way +1: the mass's weight turns the drum on, the way it lets it (moved at rung S.2 as
    // the two-way's above, from q 2.489951886933206; the patched Python engine's q
    // 2.4899607518738986, Newton 6094: these to 9.1e-10, written 9e-13 until rung S.3 corrected
    // the record; and moved at rung P.1 as the two-way's,
    // from q 2.489960750959804, Newton 6094; the Python engine with the split ported gives q
    // 2.4899613413759614, Newton 6107: these to 9.2e-10)
    PyAnswer {
        noback: "1",
        newton: 6107,
        q: [2.4899613404618846, 0.014935905503608852],
        tension: 2.896074096719295,
        friction: [-0.002899466666666667, -0.05],
        drive: -0.014480473350825793,
        q_hold: 2.1390110412964605,
    },
    // one-way -1: solved free, turned the other way, solved again held - the two-way's answer
    // (corrected at rung S.1 as the two-way's above; Python's Newton count was 13899, 13907 with
    // rung S.2's law, 13920 with rung P.1's split; Involve's 13919 since rung C.2's locate, as the
    // two-way's 5469)
    PyAnswer {
        noback: "-1",
        newton: 13919,
        q: [0.7831012812496794, 0.004700311353185132],
        tension: 2.9650580218092415,
        friction: [0.0, 0.02205802180488709],
        drive: -0.017790348859617562,
        q_hold: 1.4752626291446174,
    },
];

/// phase R's comparison: within 1e-6 relative or `abs` absolute.
fn close(got: f64, want: f64, abs: f64) -> bool {
    (got - want).abs() <= abs.max(1e-6 * want.abs())
}

#[test]
#[expect(
    clippy::float_cmp,
    reason = "a value read back or computed by the same arithmetic must equal its expectation to the bit"
)]
fn motor_noback_duty_cap_drag_thrust_as_python() {
    for a in &PY_MOTOR {
        let text = MOTOR.replace(r#""noback": true"#, &format!(r#""noback": {}"#, a.noback));
        let sc = Scene::parse(&text, None).unwrap();
        let r = run(&sc, None, None).unwrap();
        assert!(r.error.is_none(), "noback {}: {:?}", a.noback, r.error);
        let c = r.solver.counters;
        assert_eq!(
            (c.steps, c.halvings, c.newton_iters),
            (3000, 0, a.newton),
            "noback {}",
            a.noback
        );
        assert_eq!(r.frames.len(), 61);
        let last = r.frames.last().unwrap();
        for k in 0..2 {
            assert!(
                close(last.q[k], a.q[k], 1e-9),
                "noback {}: q[{k}] {} against {}",
                a.noback,
                last.q[k],
                a.q[k]
            );
            assert!(
                close(last.friction[k], a.friction[k], NEWTON_TOL),
                "noback {}: friction[{k}]",
                a.noback
            );
        }
        assert!(
            close(last.tension[0], a.tension, NEWTON_TOL),
            "noback {}: tension",
            a.noback
        );
        assert!(
            close(last.drive[0], a.drive, NEWTON_TOL),
            "noback {}: drive",
            a.noback
        );
        assert!(
            close(r.frames[20].q[0], a.q_hold, 1e-9),
            "noback {}: q at 0.1 s",
            a.noback
        );
        // the trajectory's motor torque is the drum's drive force; the mass, on a slide, has none
        assert_eq!(r.solver.motor_torque(), vec![last.drive[0], 0.0]);
        // while the duty is 0 a two-way no-back holds the drum exactly; +1 lets it turn on
        let (f6, f12) = (&r.frames[12], &r.frames[24]);
        if a.noback == "1" {
            assert!(f12.q[0] > f6.q[0] + 0.1);
        } else {
            assert_eq!(f12.q[0], f6.q[0]);
            assert_eq!(f12.v[0], 0.0);
        }
    }
}

#[test]
fn what_a_scene_may_not_ask_for_is_refused() {
    let motor = HANG.replace(
        r#""solver": {"mode": "tendon"},"#,
        r#""solver": {"mode": "tendon"}, "drives": [{"body": "Load", "type": "motor", "stall_torque": 1.0, "noload_speed": 10.0}],"#,
    );
    let sc = Scene::parse(&motor, None).unwrap();
    match run(&sc, None, None) {
        Err(Error::Scene(m)) => assert!(m.contains("motor on Load: a hinge"), "{m}"),
        other => panic!("a motor on a slide: {:?}", other.err()),
    }
    // a no-back or a duty cap names its motor's joint; without a motor it is refused
    for (j, want) in [
        (
            r#"{"body": "B", "parent": "A", "noback": true}"#,
            "noback on B: a motor-driven hinge",
        ),
        (
            r#"{"body": "B", "parent": "A", "duty_cap": [[0, 1, 1]]}"#,
            "duty_cap on B: a motor-driven joint",
        ),
    ] {
        let text = SEATED.replace(r#"{"body": "B", "parent": "A"}"#, j);
        let sc = Scene::parse(&text, None).unwrap();
        match run(&sc, None, None) {
            Err(Error::Scene(m)) => assert!(m.contains(want), "{m}"),
            other => panic!("{j}: {:?}", other.err()),
        }
    }
    // a driven body needs a drive, and the words name the three kinds that give one (1.2.1,
    // D.3's oddity 3, reworded in D.4)
    let text = HANG.replace(
        r#"{"name": "Top", "kind": "fixed"},"#,
        r#"{"name": "Top", "kind": "fixed"}, {"name": "Crank", "kind": "driven", "axis": [0, 1, 0], "mass": 0.1},"#,
    );
    match run(&Scene::parse(&text, None).unwrap(), None, None) {
        Err(Error::Scene(m)) => assert!(
            m.contains(
                "bodies[1](Crank).kind: expected a driven body with a drive; found \"driven\", \
                 driven without a drive (an angle table, a velocity or a motor); adjust: add a \
                 `drives[]` entry with `body` \"Crank\""
            ),
            "{m}"
        ),
        other => panic!("a driven body without a drive: {:?}", other.err()),
    }
    // a hinge's entry naming a parent the hinge does not have: the words say so (D.3's
    // oddity 4, reworded in D.4)
    let text = MOTOR.replace(
        r#"{"body": "Drum", "noback""#,
        r#"{"body": "Drum", "parent": "Mass", "noback""#,
    );
    match run(&Scene::parse(&text, None).unwrap(), None, None) {
        Err(Error::Scene(m)) => assert!(
            m.contains(
                "hinge friction on Drum: its entry names the parent Mass, but the hinge is on \
                 the world (no bodies[].parent)"
            ),
            "{m}"
        ),
        other => panic!(
            "a hinge's entry naming a parent it has not: {:?}",
            other.err()
        ),
    }
    // a hinge's mu is its thrust bearing's: it needs the bearing's radius
    let text = MOTOR.replace(r#""mu": 0.2, "radius": 0.004,"#, r#""mu": 0.2,"#);
    match run(&Scene::parse(&text, None).unwrap(), None, None) {
        Err(Error::Scene(m)) => assert!(
            m.contains("hinge friction on Drum: mu with a radius > 0"),
            "{m}"
        ),
        other => panic!("a thrust bearing without a radius: {:?}", other.err()),
    }
}

/// involve-examples' counterweight (N.0) without its meshes, its push from
/// below ramped on at 0.7 s instead of the example's 1.3 s: the car, a
/// 0.628 kg steel block on a slide, lands a second time on its buffer on a
/// slack cord while the 0.471 kg counterweight falls back onto the cord
/// over a frictionless sheave.  Involve 1.0 to 1.1 stopped here, "the step
/// does not converge at h = 3.91e-07 s" at t = 0.751745 s (N.0's finding
/// 4); rung M.4a found Newton standing on the nearest double to the node's
/// root (`FLOOR_ULPS`'s reason).
const COUNTERWEIGHT: &str = r#"{"involve_scene": 3, "bodies": [{"name": "Frame", "kind": "fixed", "material": "sheave", "position": [0.0, 0.0, 0.0], "guides": [{"kind": "cylinder", "name": "groove", "point": [0.0, 0.0, 0.42], "axis": [0.0, 1.0, 0.0], "radius": 0.03925, "z0": -0.002, "z1": 0.002}, {"kind": "face", "name": "buffer", "point": [-0.04, 0.0, 0.12], "normal": [0.0, 0.0, 1.0], "u": [1.0, 0.0, 0.0], "u0": -0.025, "u1": 0.025, "v0": -0.02, "v1": 0.02}, {"kind": "face", "name": "stop_left", "point": [-0.04, 0.0, 0.3], "normal": [0.0, 0.0, -1.0], "u": [1.0, 0.0, 0.0], "u0": -0.025, "u1": -0.015, "v0": -0.02, "v1": 0.02}, {"kind": "face", "name": "stop_right", "point": [-0.04, 0.0, 0.3], "normal": [0.0, 0.0, -1.0], "u": [1.0, 0.0, 0.0], "u0": 0.015, "u1": 0.025, "v0": -0.02, "v1": 0.02}]}, {"name": "Car", "kind": "slide", "material": "default", "position": [-0.04, 0.0, 0.2], "mass": 0.6279999999999999, "axis": [0.0, 0.0, 1.0], "guides": [{"kind": "face", "name": "floor", "point": [0.0, 0.0, 0.0], "normal": [0.0, 0.0, -1.0], "u": [1.0, 0.0, 0.0], "u0": -0.025, "u1": 0.025, "v0": -0.02, "v1": 0.02}, {"kind": "face", "name": "roof_left", "point": [0.0, 0.0, 0.04], "normal": [0.0, 0.0, 1.0], "u": [1.0, 0.0, 0.0], "u0": -0.025, "u1": -0.015, "v0": -0.02, "v1": 0.02}, {"kind": "face", "name": "roof_right", "point": [0.0, 0.0, 0.04], "normal": [0.0, 0.0, 1.0], "u": [1.0, 0.0, 0.0], "u0": 0.015, "u1": 0.025, "v0": -0.02, "v1": 0.02}]}, {"name": "Counterweight", "kind": "slide", "material": "default", "position": [0.04, 0.0, 0.22], "mass": 0.47100000000000003, "axis": [0.0, 0.0, 1.0]}], "scenario": {"gravity": [0.0, 0.0, -9.81], "duration": 2.7, "output_rate": 200.0, "loads": [{"body": "Car", "force": [[0.0, 0, 0, 0], [0.7, 0, 0, 0], [0.75, 0, 0, 3.0803399999999974], [2.7, 0, 0, 3.0803399999999974]]}], "stops": [{"body_a": "Frame", "face_a": "buffer", "body_b": "Car", "face_b": "floor"}, {"body_a": "Frame", "face_a": "stop_left", "body_b": "Car", "face_b": "roof_left"}, {"body_a": "Frame", "face_a": "stop_right", "body_b": "Car", "face_b": "roof_right"}]}, "solver": {"mode": "tendon"}, "tendons": {"cables": [{"name": "rope", "EA": 6000.0, "diameter": 0.0015, "material": "cord", "damping": 0.005, "pretension": 4.62051, "nodes": [{"type": "end", "body": "Car", "point": [0.0, 0.0, 0.04]}, {"type": "wrap", "body": "Frame", "point": [0.0, 0.0, 0.42], "axis": [0.0, 1.0, 0.0], "radius": 0.04}, {"type": "end", "body": "Counterweight", "point": [0.0, 0.0, 0.0]}]}], "joints": [], "settings": {"step": 0.0001}}, "design_check": false, "friction": [["cord", "sheave", 0.0]], "mesh_deflection": 1e-05}"#;

///
/// Since rung S.2 (1.3.0's item 1; rule 5) it takes no step at the halving's floor, nor
/// halves one: the floor it met was the damped catch's (the car's segment coming taut from
/// slack carried the damping's pull at its rest length, and the node's row jumped there), which
/// S.2 removed.  It held `at_floor >= 1`; it holds the run's end and its claims now, and
/// `a_residual_at_float64s_floor_is_accepted` the floor's acceptance.
#[test]
fn the_counterweight_pushed_at_0_7_s_runs_to_its_end() {
    let sc = Scene::parse(COUNTERWEIGHT, None).unwrap();
    let r = run(&sc, None, None).unwrap();
    assert!(r.error.is_none(), "{:?}", r.error);
    let c = r.solver.counters;
    // every step converged at the step (it took 17 halvings and one step at the floor before S.2)
    assert_eq!((c.steps, c.halvings, c.at_floor), (27000, 0, 0), "{c:?}");
    // the run's claim (the example's): pushed by twice the weights' difference, the car rises
    // to the two top stops, which carry the push less that difference, half each
    let (mc, mw, g) = (0.628, 0.471, 9.81);
    let push = 2.0 * (mc - mw) * g;
    let last = r.frames.last().unwrap();
    assert!((last.t - 2.7).abs() < 1e-9, "{}", last.t);
    let tension = &last.tension;
    let stops = &last.stop_force;
    let each = (push - (mc - mw) * g) / 2.0;
    assert!(stops[0].abs() < 1e-9, "the buffer {stops:?}");
    for f in &stops[1..] {
        assert!((f - each).abs() < 1e-6, "a top stop {f}, expected {each}");
    }
    // the cord at rest holds the counterweight
    for t in tension {
        assert!((t - mw * g).abs() < 1e-6, "{t}");
    }
}

/// The same scene 900 m from the origin in x (M.4a's verifier's fault 1, its
/// `probe_cw/runs/t0.700_EA6000_d0.005_o900`; within LENGTH's 1000 m).  Before rung M.4b it
/// stopped at t = 0.751745 s with a residual of 4.9e-7 N: a cord's length is a difference of
/// world points, which resolve to ulp(900 m) = 1.1e-13 m there, and that times the damped cord's
/// stiffness is the row's floor, which the unknowns' reach alone (1.8e-12 N) refused.  With the
/// positions' reach counted it runs to its end, at the analytic state of the scene at the origin.
///
/// Its push starts at 0.7075 s, not the origin's 0.7 s (rung S.1, 1.3.0's rule 5): which
/// step meets the halving's floor turns on the steps' exact times, and with the clock a count
/// of steps the 0.7 s push at 900 m no longer meets it (27015 steps, 15 halved, none at the
/// floor), so it proved nothing of the positions' reach.  At 0.7075 s it meets the floor twice
/// and runs to its end; without the positions' reach (a probe binary of S.1's, not kept) it
/// stops at t = 0.752397 s as M.4a's verifier's scene did.
///
/// Since rung S.2 (rule 5) it meets the floor nowhere either, the damped catch being what took
/// it there (no push time from 0.69 to 0.76 s, at 0 m or 900 m, meets it: S.2's
/// floor probe), so it holds the run's end at the scene's analytic state, with no step halved,
/// and no longer proves the positions' reach (1.3.0's record, S.2, Open).
#[test]
fn the_counterweight_900_m_out_runs_to_its_end() {
    let text = COUNTERWEIGHT
        .replace(
            "[0.7, 0, 0, 0], [0.75, 0, 0, 3.0803399999999974]",
            "[0.7075, 0, 0, 0], [0.7575, 0, 0, 3.0803399999999974]",
        )
        .replace(
            r#""position": [0.0, 0.0, 0.0]"#,
            r#""position": [900.0, 0.0, 0.0]"#,
        )
        .replace(
            r#""position": [-0.04, 0.0, 0.2]"#,
            r#""position": [899.96, 0.0, 0.2]"#,
        )
        .replace(
            r#""position": [0.04, 0.0, 0.22]"#,
            r#""position": [900.04, 0.0, 0.22]"#,
        );
    assert_eq!(text.matches(r#""position": [9"#).count(), 2);
    assert_eq!(text.matches(r#""position": [8"#).count(), 1);
    let sc = Scene::parse(&text, None).unwrap();
    let r = run(&sc, None, None).unwrap();
    assert!(r.error.is_none(), "{:?}", r.error);
    let c = r.solver.counters;
    assert_eq!((c.steps, c.halvings, c.at_floor), (27000, 0, 0), "{c:?}");
    let (mc, mw, g) = (0.628, 0.471, 9.81);
    let push = 2.0 * (mc - mw) * g;
    let each = (push - (mc - mw) * g) / 2.0;
    let last = r.frames.last().unwrap();
    assert!((last.t - 2.7).abs() < 1e-9, "{}", last.t);
    assert!(
        last.stop_force[0].abs() < 1e-9,
        "the buffer {:?}",
        last.stop_force
    );
    for f in &last.stop_force[1..] {
        assert!((f - each).abs() < 1e-6, "a top stop {f}, expected {each}");
    }
    for t in &last.tension {
        assert!((t - mw * g).abs() < 1e-6, "{t}");
    }
}

/// A residual at float64's resolution is accepted (rung M.4a's acceptance; since rung S.2 no
/// scene of the calibrations meets the floor of itself): the counterweight's first frame at a
/// step of 1 ms with `newton_tol` 1e-14 N, under what the residual resolves to.  Its cord
/// undamped, no step converges at its own size.  Until rung C.2 they were halved, nearly all to
/// the halving's floor (the 5 steps' 1280 parts of 3.9e-6 s but for a few that converged one
/// halving short), each accepted there.  Since C.2 (`Solver::floor_may`, the fuzz timeout C.1's
/// dispatch found) each is accepted at its own size: one double of the cord's material
/// coordinate moves its tension by `EA / L0 ulp(s)`, about 1.7e-12 N here, over the 1e-14 asked,
/// at every step size, so halving could not help; the probe of C.2 found no `newton_tol` at
/// which this scene stalls with its tension resolving finer than the tolerance (from 1.1e-12 N
/// up every step converges at its size, C.2's probe).  With its cord damped as
/// written (0.005 s, over the step), the same (rung S.3: halving a damped cord's step only
/// coarsens its tension's resolution).  S.2's probe build without the acceptance stopped the
/// damped run at its first part.
#[test]
fn a_residual_at_float64s_floor_is_accepted() {
    let text = COUNTERWEIGHT
        .replace(
            r#""settings": {"step": 0.0001}"#,
            r#""settings": {"step": 0.001, "newton_tol": 1e-14}"#,
        )
        .replace(r#""duration": 2.7"#, r#""duration": 0.005"#);
    let undamped = text.replace(r#""damping": 0.005, "#, "");
    assert_ne!(undamped, text);
    for scene in [&undamped, &text] {
        let r = run(&Scene::parse(scene, None).unwrap(), None, None).unwrap();
        assert!(r.error.is_none(), "{:?}", r.error);
        let c = r.solver.counters;
        assert_eq!((c.steps, c.halvings, c.at_floor), (5, 0, 5), "{c:?}");
        assert!((r.frames.last().unwrap().t - 0.005).abs() < 1e-15);
    }
}

/// The fuzz timeout C.1's dispatch found (CI run 43768305159, `scene_mutate`, the input
/// `fuzz/corpus/scene_mutate/24db6489...`): the smoke subset's `r4_broken` with its cord `ACE_2`'s
/// `EA` 1e6 N (5903.68 N as built), within `validate`'s bound (1e9 N) and only warned of by
/// `check`.  Its 0.14 mm segment's tension resolves to `EA / L0 ulp(s)` = 2e-7 N, twenty times
/// the default `newton_tol`, at every step size.  Before rung C.2 each of the fuzz target's 10
/// steps (2 ms) went down the whole halving tree, its 511 parts each failing 30 Newton
/// iterations on a node row standing at 3.6e-8 N at every depth, and the 256 leaves accepted at
/// the floor: 2560 steps, 2550 halved, 153,300 iterations, 61 s.  Now each step is accepted at
/// its own size where Newton stalls at the floor (`Solver::floor_may`): 0.23 s.  The bound held
/// here is the halving count, which the wall time follows (the host is shared).
#[test]
fn a_cord_too_stiff_for_newton_tol_is_not_halved_to_the_floor() {
    let path =
        involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T2/r4_broken/scene.json");
    let text = std::fs::read_to_string(&path).unwrap();
    let mut sc = Scene::parse(&text, Some(path)).unwrap();
    sc.validate().unwrap();
    let t = sc.tendons.as_mut().unwrap();
    let c = t.cables.iter_mut().find(|c| c.name == "ACE_2").unwrap();
    assert!((c.ea - 5_903.680_914_625_938).abs() < 1e-9, "{}", c.ea);
    c.ea = 1e6;
    let r = run(&sc, Some(0.002), None).unwrap();
    assert!(r.error.is_none(), "{:?}", r.error);
    let c = r.solver.counters;
    // 10 steps of 0.2 ms; the first step halves twice where a trial meets a rest length <= 0
    assert!(c.halvings <= 4, "{c:?}");
    assert_eq!(c.steps, 10 + c.halvings, "{c:?}");
    assert!(c.newton_iters <= 40 * c.steps, "{c:?}");
}

// -- serial joints (rung M.4b): a two-link arm ---------------------------------------------

/// The arm of the serial-joint calibrations (rung M.4b): two rods in the x-z plane on hinges
/// about -y, so a positive angle swings a link from hanging straight down toward +x.  The upper
/// arm (`Upper`, `M1` kg, `L1` m, its centre of mass `L1C` from the shoulder) on the world at
/// the origin, the forearm (`Fore`, `M2`, `L2`, `L2C`) on the upper arm at its end (`parent`).
/// Each is posed at its world angle from the downward vertical (`th`, `ph`); a rod's inertia
/// about its centre is `m l^2 / 12` across it.
const M1: f64 = 0.4;
const L1: f64 = 0.3;
const L1C: f64 = 0.15;
const M2: f64 = 0.25;
const L2: f64 = 0.25;
const L2C: f64 = 0.125;
const G: f64 = 9.81;

/// A turn by `a` about -y as a quaternion (x, y, z, w).
fn about_minus_y(a: f64) -> [f64; 4] {
    [0.0, -(a / 2.0).sin(), 0.0, (a / 2.0).cos()]
}

/// The arm's elbow and tip in the world (x, z) with the links at world angles th, ph.
fn elbow_tip(th: f64, ph: f64) -> ([f64; 2], [f64; 2]) {
    let e = [L1 * th.sin(), -L1 * th.cos()];
    (e, [e[0] + L2 * ph.sin(), e[1] - L2 * ph.cos()])
}

/// The arm's scene: the links posed at th and ph, kinds `kinds` (hinge or driven), `drives`,
/// `cables` and `loads` as JSON lists, its anchors (fixed bodies) at `anchors` (name, x, z).
#[expect(clippy::too_many_arguments, reason = "a scene's parts, each a test's")]
fn arm(
    th: f64,
    ph: f64,
    kinds: [&str; 2],
    anchors: &[(&str, f64, f64)],
    drives: &str,
    cables: &str,
    loads: &str,
    duration: f64,
    rate: f64,
) -> String {
    let (e, _) = elbow_tip(th, ph);
    let rod = |m: f64, l: f64| {
        let i = m * l * l / 12.0;
        format!("[[{i:?}, 0, 0], [0, {i:?}, 0], [0, 0, 1e-6]]")
    };
    let q = |a: f64| {
        let q = about_minus_y(a);
        format!("[{:?}, {:?}, {:?}, {:?}]", q[0], q[1], q[2], q[3])
    };
    let anchors: String = anchors.iter().fold(String::new(), |mut out, (n, x, z)| {
        let _ = write!(
            out,
            r#", {{"name": "{n}", "kind": "fixed", "position": [{x:?}, 0.0, {z:?}]}}"#
        );
        out
    });
    format!(
        r#"{{"involve_scene": 3,
 "bodies": [{{"name": "Upper", "kind": "{k1}", "axis": [0, -1, 0], "quaternion": {q1},
              "mass": {M1:?}, "com": [0, 0, {c1:?}], "inertia": {i1}}},
            {{"name": "Fore", "kind": "{k2}", "parent": "Upper", "axis": [0, -1, 0],
              "position": [{ex:?}, 0.0, {ez:?}], "quaternion": {q2},
              "mass": {M2:?}, "com": [0, 0, {c2:?}], "inertia": {i2}}}{anchors}],
 "drives": {drives},
 "scenario": {{"gravity": [0.0, 0.0, {mg:?}], "duration": {duration:?}, "output_rate": {rate:?}, "loads": {loads}}},
 "solver": {{"mode": "tendon"}},
 "tendons": {{"cables": {cables}, "settings": {{"step": 0.0001}}}}}}"#,
        k1 = kinds[0],
        k2 = kinds[1],
        q1 = q(th),
        q2 = q(ph),
        c1 = -L1C,
        c2 = -L2C,
        i1 = rod(M1, L1),
        i2 = rod(M2, L2),
        ex = e[0],
        ez = e[1],
        mg = -G,
    )
}

/// A cord from an anchor's origin to the forearm's tip.
fn tip_cord(name: &str, anchor: &str, ea: f64, damping: f64, lay: &str) -> String {
    format!(
        r#"{{"name": "{name}", "EA": {ea:?}, "diameter": 0.0005, "damping": {damping:?}, {lay},
            "nodes": [{{"type": "end", "body": "{anchor}", "point": [0, 0, 0]}},
                      {{"type": "end", "body": "Fore", "point": [0, 0, {t:?}]}}]}}"#,
        t = -L2
    )
}

/// The arm's static angles held by a force F = (fx, fz) at the forearm's tip (x, z; z up),
/// from the moments about the elbow (the forearm alone) and about the shoulder (both links,
/// less the elbow's): `tan ph = L2 fx / (M2 L2C g - L2 fz)` and `tan th = L1 fx / ((M1 L1C +
/// M2 L1) g - L1 fz)`.
fn arm_statics(fx: f64, fz: f64) -> (f64, f64) {
    let ph = (L2 * fx).atan2(M2 * L2C * G - L2 * fz);
    let th = (L1 * fx).atan2((M1 * L1C + M2 * L1) * G - L1 * fz);
    (th, ph)
}

/// Rung M.4b's calibration of the chain's statics: the arm held by two cords at the forearm's
/// tip, one level toward +x (`pull`, laid at FX) and one straight up (`lift`, at FZ), posed at
/// the closed form's static angles ([`arm_statics`]), so the cords are laid at the tension the
/// closed form holds it with.  A push on the tip for 20 ms swings it off (a centimetre); the
/// cords' damping brings it back, and after 3 s it stands at the closed form's angles, the
/// cords at FX and FZ.  A chain that put the forearm's weight or the cords' pull through the
/// wrong coordinate, or its joint in the world's frame, would hold it elsewhere.
///
/// The tolerance is the solver's: a residual of 10 `NEWTON_TOL` (N m) against the softest
/// restoring moment in the arm, the forearm's own weight (`M2 g L2C` per rad; the cords are
/// stiffer), 3.3e-7 rad; and the cords' tension within the same residual over the shortest
/// lever (`L2`), 4e-7 N.
#[test]
fn a_two_link_arm_stands_at_its_static_angles() {
    let (fx, fz) = (1.0, 0.5);
    let (th, ph) = arm_statics(fx, fz);
    let (_, tip) = elbow_tip(th, ph);
    let cords = format!(
        "[{}, {}]",
        tip_cord(
            "pull",
            "Ax",
            200.0,
            0.02,
            &format!(r#""pretension": {fx:?}"#)
        ),
        tip_cord(
            "lift",
            "Az",
            200.0,
            0.02,
            &format!(r#""pretension": {fz:?}"#)
        )
    );
    let push = r#"[{"body": "Fore", "point": [0, 0, -0.25], "force": [[0.0, 0, 0, 0], [0.01, 0.6, 0, 0], [0.02, 0, 0, 0], [3.0, 0, 0, 0]]}]"#;
    let anchors = [("Ax", tip[0] + 0.8, tip[1]), ("Az", tip[0], tip[1] + 0.5)];
    let text = arm(
        th,
        ph,
        ["hinge", "hinge"],
        &anchors,
        "[]",
        &cords,
        push,
        3.0,
        100.0,
    );
    let sc = Scene::parse(&text, None).unwrap();
    sc.validate().unwrap();
    let r = run(&sc, None, None).unwrap();
    assert!(r.error.is_none(), "{:?}", r.error);
    // it moved: the push swung it a few milliradians
    let swing = r
        .frames
        .iter()
        .map(|f| f.q[0].abs().max(f.q[1].abs()))
        .fold(0.0, f64::max);
    assert!(swing > 1e-3, "the push moved it {swing} rad");
    let last = r.frames.last().unwrap();
    // world angles: the upper arm's own, the forearm's its own on its parent's
    let (th1, ph1) = (th + last.q[0], ph + last.q[0] + last.q[1]);
    let tol = 10.0 * NEWTON_TOL / (M2 * G * L2C);
    println!(
        "two-link statics: swung {swing:.3e} rad; upper arm off by {:.2e} rad, forearm by {:.2e} \
         (tol {tol:.1e}); pull {:.3e} N, lift {:.3e} N off",
        th1 - th,
        ph1 - ph,
        last.tension[0] - fx,
        last.tension[1] - fz
    );
    assert!(
        (th1 - th).abs() <= tol,
        "upper arm {th1} against {th} (tol {tol:e})"
    );
    assert!(
        (ph1 - ph).abs() <= tol,
        "forearm {ph1} against {ph} (tol {tol:e})"
    );
    let tension_tol = 10.0 * NEWTON_TOL / L2;
    assert!(
        (last.tension[0] - fx).abs() <= tension_tol,
        "pull {}",
        last.tension[0]
    );
    assert!(
        (last.tension[1] - fz).abs() <= tension_tol,
        "lift {}",
        last.tension[1]
    );
    assert!(last.v.iter().all(|v| v.abs() < 1e-6), "{:?}", last.v);
    // and the test can fail: posed 0.05 rad off its angle the forearm does not stand
    let off = arm(
        th,
        ph + 0.05,
        ["hinge", "hinge"],
        &anchors,
        "[]",
        &cords,
        "[]",
        0.05,
        100.0,
    );
    let r = run(&Scene::parse(&off, None).unwrap(), None, None).unwrap();
    let moved = r.frames.last().unwrap().q[1].abs();
    assert!(moved > 1e-3, "posed off its statics it moved {moved} rad");
}

/// Rung M.4b's calibration of a drive's torque on a chain: both joints driven, the upper arm
/// held at 0.4 rad and the forearm at 0.5 rad on it (a coordinate relative to its parent, so
/// the forearm hangs at 0.9 rad in the world), its cord slack.  The drives' forces are the
/// links' weights' moments, closed form: the elbow `M2 g L2C sin(th + a)`, the shoulder `g (M1
/// L1C sin th + M2 (L1 sin th + L2C sin(th + a)))` (the forearm's weight at the shoulder through
/// the chain).  At rest from the first step, so the drive force is the weights' moment to the
/// arithmetic's rounding: within 1e-12 N m (the moments are 0.1 to 1 N m).
#[test]
fn a_drive_holds_a_two_link_arm_with_its_weights_moments() {
    let (th, a) = (0.4, 0.5);
    let (_, tip) = elbow_tip(0.0, 0.0);
    let drives = format!(
        r#"[{{"body": "Upper", "type": "angle", "angle": [[0.0, {th:?}], [1.0, {th:?}]]}},
           {{"body": "Fore", "type": "angle", "angle": [[0.0, {a:?}], [1.0, {a:?}]]}}]"#
    );
    let cords = format!(
        "[{}]",
        tip_cord("tether", "Ax", 200.0, 0.0, r#""slack": 0.5"#)
    );
    let text = arm(
        0.0,
        0.0,
        ["driven", "driven"],
        &[("Ax", tip[0] + 0.3, tip[1])],
        &drives,
        &cords,
        "[]",
        0.05,
        100.0,
    );
    let r = run(&Scene::parse(&text, None).unwrap(), None, None).unwrap();
    assert!(r.error.is_none(), "{:?}", r.error);
    let last = r.frames.last().unwrap();
    assert_eq!(last.q, vec![th, a]);
    assert!(last.tension[0] <= 0.0, "the tether is slack");
    let elbow = M2 * G * L2C * (th + a).sin();
    let shoulder = G * (M1 * L1C * th.sin() + M2 * (L1 * th.sin() + L2C * (th + a).sin()));
    println!(
        "two-link drives: elbow {} N m ({:.1e} off), shoulder {} N m ({:.1e} off)",
        last.drive[1],
        last.drive[1] - elbow,
        last.drive[0],
        last.drive[0] - shoulder
    );
    assert!(
        (last.drive[1] - elbow).abs() < 1e-12,
        "elbow {} against {elbow}",
        last.drive[1]
    );
    assert!(
        (last.drive[0] - shoulder).abs() < 1e-12,
        "shoulder {} against {shoulder}",
        last.drive[0]
    );
    // the trajectory's motor torque is the drives' force, a hinge each (the anchor has none)
    assert_eq!(
        r.solver.motor_torque(),
        vec![last.drive[0], last.drive[1], 0.0]
    );
    // the forearm's world centre of mass where the two angles put it through the chain
    let tf = r.traj.last().unwrap();
    let com = [
        L1 * th.sin() + L2C * (th + a).sin(),
        -L1 * th.cos() - L2C * (th + a).cos(),
    ];
    assert!(
        (tf.x_body[1][0] - com[0]).abs() < 1e-15,
        "{:?}",
        tf.x_body[1]
    );
    assert!(
        (tf.x_body[1][2] - com[1]).abs() < 1e-15,
        "{:?}",
        tf.x_body[1]
    );
    assert!(
        tf.angle[1].to_bits() == a.to_bits(),
        "the trajectory's angle is the joint's own"
    );
}

/// Rung M.4b's calibration of the chain's dynamics: the free arm (its cord slack) released in
/// one of its two small-oscillation modes swings at that mode's frequency.  Linearised about
/// hanging straight down, with q = (th, a) the upper arm's angle and the forearm's on it, the
/// mass matrix and the stiffness are
///
/// - `M11 = I1 + M1 L1C^2 + I2 + M2 (L1 + L2C)^2`, `M12 = I2 + M2 L2C (L1 + L2C)`,
///   `M22 = I2 + M2 L2C^2` (I the rods' inertias about their centres);
/// - `K11 = g (M1 L1C + M2 L1 + M2 L2C)`, `K12 = K22 = g M2 L2C`,
///
/// and `det(K - w^2 M) = 0` gives the two w; a mode's shape is `(K12 - w^2 M12, -(K11 - w^2
/// M11))`.  Released at 1e-3 rad in a mode's shape, from rest, the upper arm crosses hanging
/// at (k + 1/2) pi / w; the period from the first crossing to the last is held to 2 pi / w
/// within 1e-5 relative: backward Euler's frequency error is (w h)^2 / 3 (5e-7 for the fast
/// mode, 12.8 rad/s, at h = 1e-4 s), the amplitude's own shift (1e-3 rad)^2 / 16, the crossings' linear
/// interpolation between 1 ms frames far smaller.  The mass matrix's coupling term (M12, the
/// forearm's inertia at the shoulder through the chain) moves the fast mode from 8.17 to 12.78
/// rad/s: a chain without it fails by 4e4 times the tolerance.
#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "a test's quantities, named as in its derivation"
)]
fn a_two_link_arm_swings_at_its_modes_frequencies() {
    let (i1, i2) = (M1 * L1 * L1 / 12.0, M2 * L2 * L2 / 12.0);
    let m = [
        [
            i1 + M1 * L1C * L1C + i2 + M2 * (L1 + L2C).powi(2),
            i2 + M2 * L2C * (L1 + L2C),
        ],
        [i2 + M2 * L2C * (L1 + L2C), i2 + M2 * L2C * L2C],
    ];
    let k = [
        [G * (M1 * L1C + M2 * L1 + M2 * L2C), G * M2 * L2C],
        [G * M2 * L2C, G * M2 * L2C],
    ];
    let a = m[0][0] * m[1][1] - m[0][1] * m[1][0];
    let b = -(k[0][0] * m[1][1] + k[1][1] * m[0][0] - 2.0 * k[0][1] * m[0][1]);
    let c = k[0][0] * k[1][1] - k[0][1] * k[1][0];
    let disc = (b * b - 4.0 * a * c).sqrt();
    for lam in [(-b - disc) / (2.0 * a), (-b + disc) / (2.0 * a)] {
        let w = lam.sqrt();
        let shape = [k[0][1] - lam * m[0][1], -(k[0][0] - lam * m[0][0])];
        let s = 1e-3 / shape[0].abs().max(shape[1].abs());
        let (th0, a0) = (s * shape[0], s * shape[1]);
        let period = 2.0 * std::f64::consts::PI / w;
        let duration = (4.0 * period * 100.0).ceil() / 100.0;
        let (_, tip) = elbow_tip(0.0, 0.0);
        let cords = format!(
            "[{}]",
            tip_cord("tether", "Ax", 200.0, 0.0, r#""slack": 0.5"#)
        );
        let text = arm(
            th0,
            th0 + a0,
            ["hinge", "hinge"],
            &[("Ax", tip[0] + 0.3, tip[1])],
            "[]",
            &cords,
            "[]",
            duration,
            1000.0,
        );
        let r = run(&Scene::parse(&text, None).unwrap(), None, None).unwrap();
        assert!(r.error.is_none(), "{:?}", r.error);
        // the upper arm's world angle crossing hanging, linearly between frames
        let th = |f: &involve_tendon::TState| th0 + f.q[0];
        let mut cross = Vec::new();
        for p in r.frames.windows(2) {
            let (y0, y1) = (th(&p[0]), th(&p[1]));
            if y0 != 0.0 && (y0 > 0.0) != (y1 > 0.0) {
                cross.push(p[0].t + (p[1].t - p[0].t) * y0 / (y0 - y1));
            }
        }
        assert!(cross.len() >= 6, "w {w}: {} crossings", cross.len());
        let n = cross.len() - 1;
        #[expect(
            clippy::cast_precision_loss,
            reason = "a count of crossings, under ten"
        )]
        let got = 2.0 * (cross[n] - cross[0]) / n as f64;
        println!(
            "mode w = {w:.6} rad/s: period {got:.9} s against {period:.9} s ({:.2e} relative)",
            (got - period) / period
        );
        assert!(
            ((got - period) / period).abs() < 1e-5,
            "mode w = {w} rad/s: period {got} s against {period} s"
        );
        // and the forearm went with it in the mode's shape: its angle on the upper arm a0 / th0
        // of the upper arm's at the first crossing's half period
        let f = &r.frames[r.frames.len() / 2];
        let ratio = (a0 + f.q[1]) / (th0 + f.q[0]);
        assert!(
            (ratio - a0 / th0).abs() < 1e-3 * (a0 / th0).abs().max(1.0),
            "w {w}: shape {ratio} against {}",
            a0 / th0
        );
    }
}

/// What a chain may not ask for (rung M.4b): a joint entry naming a parent other than its body's.
/// A drag is taken, and since rung AA.4 (1.17.0) a friction proportional to a joint's reaction (a
/// thrust bearing's mu, here) on a joint in a chain is taken too, its normal force the joint's
/// reaction of the last accepted step, which carries the bodies beyond it (refused by name from
/// M.4b to AA.3).
#[test]
fn what_a_chain_may_not_ask_for_is_refused() {
    let (_, tip) = elbow_tip(0.0, 0.0);
    let cords = format!(
        "[{}]",
        tip_cord("tether", "Ax", 200.0, 0.0, r#""slack": 0.5"#)
    );
    let with = |joints: &str| {
        arm(
            0.0,
            0.0,
            ["hinge", "hinge"],
            &[("Ax", tip[0] + 0.3, tip[1])],
            "[]",
            &cords,
            "[]",
            0.01,
            100.0,
        )
        .replace(
            r#""settings": {"step": 0.0001}"#,
            &format!(r#""settings": {{"step": 0.0001}}, "joints": {joints}"#),
        )
    };
    let joints = r#"[{"body": "Fore", "parent": "Ax", "drag": 0.01}]"#;
    let sc = Scene::parse(&with(joints), None).unwrap();
    match run(&sc, None, None) {
        Err(Error::Scene(m)) => assert!(
            m.contains("joint on Fore: its parent is its body's, Upper"),
            "{m}"
        ),
        other => panic!("{joints}: {:?}", other.err()),
    }
    for ok in [
        r#"[{"body": "Fore", "parent": "Upper", "drag": 0.01}]"#,
        r#"[{"body": "Fore", "mu": 0.2, "radius": 0.004}]"#,
        r#"[{"body": "Upper", "mu": 0.2, "radius": 0.004}]"#,
    ] {
        let r = run(&Scene::parse(&with(ok), None).unwrap(), None, None).unwrap();
        assert!(r.error.is_none(), "{ok}: {:?}", r.error);
    }
}

/// M.4b's verifier's probe 8 (its script not kept): a world slide S
/// whose friction names Car as the body it slides on, Car a slide carried by a driven arm.  The
/// friction row reads the relative rate from Car's own coordinate, its motion on the arm, while
/// the arm's turn moves it too, so the slip it would read is wrong; refused by name (rung M.5),
/// a mu or a drag.  Named against a body on the world, the same entry runs.
const FRIC_ON_A_CHAIN: &str = r#"{"involve_scene": 3,
 "bodies": [{"name": "Top", "kind": "fixed", "position": [0, 0.0, 0.5]},
            {"name": "Arm", "kind": "driven", "axis": [0, 0, 1], "position": [0, 0, 0], "mass": 0.2, "com": [0.05, 0, 0],
             "inertia": [[0.0001, 0, 0], [0, 0.0001, 0], [0, 0, 0.0001]]},
            {"name": "Car", "kind": "slide", "parent": "Arm", "axis": [1, 0, 0], "position": [0.1, 0, 0], "mass": 0.05},
            {"name": "S", "kind": "slide", "axis": [1, 0, 0], "position": [0.1, 0, 0.05], "mass": 0.05},
            {"name": "Rail", "kind": "fixed", "position": [0.1, 0, 0.1]}],
 "drives": [{"body": "Arm", "type": "velocity", "velocity": 2.0}],
 "scenario": {"gravity": [0, 0, -9.81], "duration": 0.2, "output_rate": 50}, "solver": {"mode": "tendon"},
 "tendons": {"cables": [{"name": "a", "EA": 100.0, "diameter": 0.0005, "damping": 0.0, "slack": 0.2,
                         "nodes": [{"type": "end", "body": "Top", "point": [0, 0, 0]}, {"type": "end", "body": "S", "point": [0, 0, 0]}]},
                        {"name": "b", "EA": 100.0, "diameter": 0.0005, "damping": 0.0, "slack": 0.2,
                         "nodes": [{"type": "end", "body": "Top", "point": [0, 0, 0]}, {"type": "end", "body": "Car", "point": [0, 0, 0]}]}],
             "joints": [{"body": "S", "parent": "Car", "mu": 0.3}], "settings": {"step": 0.0001}}}"#;

#[test]
fn a_world_slides_friction_on_a_chained_body_is_refused() {
    let want = "slide friction on S: it slides on Car, a body in a chain";
    for joints in [
        r#"[{"body": "S", "parent": "Car", "mu": 0.3}]"#,
        r#"[{"body": "S", "parent": "Car", "drag": 0.01}]"#,
    ] {
        let text =
            FRIC_ON_A_CHAIN.replace(r#"[{"body": "S", "parent": "Car", "mu": 0.3}]"#, joints);
        let sc = Scene::parse(&text, None).unwrap();
        match run(&sc, None, None) {
            Err(Error::Scene(m)) => assert!(m.contains(want), "{m}"),
            other => panic!("{joints}: {:?}", other.err()),
        }
    }
    // the same friction against a body on the world runs
    let ok = FRIC_ON_A_CHAIN.replace(r#""parent": "Car", "mu""#, r#""parent": "Rail", "mu""#);
    let r = run(&Scene::parse(&ok, None).unwrap(), None, None).unwrap();
    assert!(r.error.is_none(), "{:?}", r.error);
}

/// The stranger's block of walk 4 (`crates/scene/tests/fixtures/walk4_slide_mu.json`): 0.5 kg on
/// a slide 30 deg down from level, held by a cord of EA 100 N from the fixed `Anchor`, its joint
/// `{"body": "Block", "mu": 0.3}` with no parent.
const WALK4_SLIDE_MU: &str = include_str!("../../scene/tests/fixtures/walk4_slide_mu.json");

/// A slide's `mu` with no `parent` acts against the world (rung M.6, walk 4's finding 1): the
/// joint is in the model as it is with a parent that does not move or with a drag.  Before,
/// with no parent and no drag, it was dropped (the stranger's peak 4.89 N, frictionless), and
/// with a drag of 1e-9 taken in full.  The run with no parent is the run with `parent:
/// "Anchor"` (a fixed body: no column of its own), step for step, and its peak the stranger's
/// 2.348 N; friction off, the frictionless peak.
#[test]
fn a_slides_mu_with_no_parent_acts_against_the_world() {
    let peak = |text: &str| {
        let r = run(&Scene::parse(text, None).unwrap(), None, None).unwrap();
        assert!(r.error.is_none(), "{:?}", r.error);
        let tensions: Vec<Vec<f64>> = r.frames.iter().map(|f| f.tension.clone()).collect();
        let p = tensions.iter().flatten().fold(0.0_f64, |a, &b| a.max(b));
        (p, tensions)
    };
    // the fixture on one line as `json.dumps` writes it: rung AN.6 rewrote it as version 19 an
    // item a line
    let walk4 = involve_scene::json::dumps(
        &involve_scene::json::loads(WALK4_SLIDE_MU).unwrap(),
        &involve_scene::json::DumpOptions::compact(),
    );
    let joint = r#""joints": [{"body": "Block", "mu": 0.3}]"#;
    assert!(walk4.contains(joint), "the fixture as written");
    let with = |j: &str| walk4.replace(joint, &format!(r#""joints": [{j}]"#));
    let (none, t_none) = peak(&walk4);
    let (parent, t_parent) = peak(&with(r#"{"body": "Block", "parent": "Anchor", "mu": 0.3}"#));
    let (drag, _) = peak(&with(r#"{"body": "Block", "mu": 0.3, "drag": 1e-9}"#));
    let (off, _) = peak(&with(r#"{"body": "Block", "mu": 0.3, "friction": false}"#));
    assert_eq!(
        t_none, t_parent,
        "the run with no parent is the run on the fixed Anchor"
    );
    assert!(close(none, 2.348, 5e-4), "peak {none} N with no parent");
    assert!(
        close(drag, none, 1e-6),
        "a drag of 1e-9: {drag} N against {none} N"
    );
    assert_eq!(parent.to_bits(), none.to_bits());
    assert!(close(off, 4.888, 5e-3), "friction off: {off} N");
}

/// A 0.2 kg weight on a vertical slide 0.2 m under a frictionless via, its
/// cord (EA 2000 N) running 0.1 m on to a fixed end, laid with `slack`
/// metres more than the route: the weight falls `slack` and the cord
/// catches it.  `damping` in the cord's field when given.  At a step of 1e-5 s, so that backward
/// Euler's own damping (`omega h / 2`, 0.0009 here) is under the comparisons' tolerances.
fn via_drop(slack: f64, damping: Option<f64>) -> String {
    let damp = damping.map_or(String::new(), |d| format!(r#""damping": {d}, "#));
    format!(
        r#"{{"involve_scene": 3,
 "bodies": [{{"name": "Post", "kind": "fixed"}}, {{"name": "Anchor", "kind": "fixed"}},
  {{"name": "Weight", "kind": "slide", "position": [0, 0, -0.2], "axis": [0, 0, -1], "mass": 0.2}}],
 "scenario": {{"duration": 0.3, "output_rate": 10000}}, "solver": {{"mode": "tendon"}},
 "tendons": {{"settings": {{"step": 1e-5}}, "cables": [{{"name": "c", "EA": 2000, "diameter": 0.001, {damp}"slack": {slack},
  "nodes": [{{"type": "end", "body": "Anchor", "point": [-0.1, 0, 0]}},
            {{"type": "via", "body": "Post", "point": [0, 0, 0]}},
            {{"type": "end", "body": "Weight", "point": [0, 0, 0]}}]}}]}}}}"#
    )
}

/// The Kelvin-Voigt catch's own answer: a mass `m` arriving at `v0` on a
/// cord of stiffness `k` and damping `c` (N s/m), `m x'' = m g - k x - c x'`
/// while the tension `k x + c x'` is positive, integrated (RK4, 1e-7 s):
/// the peak tension, and the tension's first two peaks above `m g` after
/// it (its ringing).
#[expect(
    clippy::many_single_char_names,
    reason = "the quantities of the equation it integrates, named as it writes them"
)]
fn kelvin_voigt(m: f64, g: f64, k: f64, c: f64, v0: f64) -> (f64, Vec<f64>) {
    let f = |x: f64, v: f64| (v, g - (k * x + c * v).max(0.0) / m);
    let (mut x, mut v, dt) = (0.0, v0, 1e-7);
    let mut peak = c * v0;
    let mut tens = vec![c * v0];
    for _ in 0..3_000_000 {
        let k1 = f(x, v);
        let k2 = f(x + dt / 2.0 * k1.0, v + dt / 2.0 * k1.1);
        let k3 = f(x + dt / 2.0 * k2.0, v + dt / 2.0 * k2.1);
        let k4 = f(x + dt * k3.0, v + dt * k3.1);
        x += dt / 6.0 * (k1.0 + 2.0 * k2.0 + 2.0 * k3.0 + k4.0);
        v += dt / 6.0 * (k1.1 + 2.0 * k2.1 + 2.0 * k3.1 + k4.1);
        let t = (k * x + c * v).max(0.0);
        peak = peak.max(t);
        tens.push(t);
    }
    (peak, local_maxima(&tens, m * g))
}

/// The local maxima of `y` above `floor`, in order.
fn local_maxima(y: &[f64], floor: f64) -> Vec<f64> {
    y.windows(3)
        .filter(|w| w[1] > w[0] && w[1] >= w[2] && w[1] > floor)
        .map(|w| w[1])
        .collect()
}

/// Rung S.2 (1.3.0's item 1): a weight dropped on a slack damped cord
/// over a via, the catch that stopped every run before S.2 (the segment to
/// the weight comes taut while the segment to the anchor is still short of
/// its rest length).  The cord slides over the frictionless via, so the
/// catch is one Kelvin-Voigt cord of the whole rest length `L0`: k = EA /
/// L0, c = EA damping / L0, damping chosen for a damping ratio of 0.2.  The
/// undamped catch's peak is the energy argument's, `m g + sqrt((m g)^2 + 2 m
/// g k slack)`, to 0.5 %; the damped one's is the Kelvin-Voigt solution's to
/// 1 % (the step ramps the damper in over the step the cord comes taut,
/// where the continuous law jumps by c v0), and under the undamped one;
/// its ringing decays at the damping ratio, 0.2 within 0.01, and settles on
/// m g.  (At the default step, 1e-4 s, backward Euler's own damping, 0.009,
/// takes 1.5 % off the undamped peak.)
#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "a test's quantities, named as in its derivation"
)]
fn a_weight_dropped_on_a_damped_cord_over_a_via_is_caught() {
    let (m, g, ea, slack): (f64, f64, f64, f64) = (0.2, 9.81, 2000.0, 0.0002);
    let l0 = 0.1 + 0.2 + slack;
    let k = ea / l0;
    let zeta = 0.2;
    let beta = 2.0 * zeta / (k / m).sqrt();
    let c = ea * beta / l0;
    let v0 = (2.0 * g * slack).sqrt();
    let tension =
        |r: &involve_tendon::Run| -> Vec<f64> { r.frames.iter().map(|f| f.tension[1]).collect() };
    // undamped: the energy argument
    let sc = Scene::parse(&via_drop(slack, None), None).unwrap();
    let r = run(&sc, None, None).unwrap();
    assert!(r.error.is_none(), "{:?}", r.error);
    let t = tension(&r);
    let w = m * g;
    let energy = w + (w * w + 2.0 * w * k * slack).sqrt();
    let undamped = t.iter().copied().fold(0.0, f64::max);
    assert!(
        (undamped / energy - 1.0).abs() < 0.005,
        "undamped peak {undamped} N, the energy argument's {energy} N"
    );
    // damped: the Kelvin-Voigt catch
    let sc = Scene::parse(&via_drop(slack, Some(beta)), None).unwrap();
    let r = run(&sc, None, None).unwrap();
    assert!(r.error.is_none(), "{:?}", r.error);
    assert_eq!(r.solver.counters.halvings, 0);
    let t = tension(&r);
    let (kv, kv_rings) = kelvin_voigt(m, g, k, c, v0);
    let peak = t.iter().copied().fold(0.0, f64::max);
    assert!(
        (peak / kv - 1.0).abs() < 0.01 && peak < undamped,
        "damped peak {peak} N, Kelvin-Voigt's {kv} N, undamped {undamped} N"
    );
    // both segments carry the same tension (the via is frictionless)
    let last = r.frames.last().unwrap();
    assert!(
        (last.tension[0] - last.tension[1]).abs() < 1e-6,
        "{:?}",
        last.tension
    );
    // the ringing: successive peaks above m g decay by exp(-2 pi zeta / sqrt(1 - zeta^2))
    let rings = local_maxima(&t, w);
    assert!(rings.len() >= 3, "{rings:?}");
    let decrement = ((rings[0] - w) / (rings[1] - w)).ln();
    let measured = decrement / (4.0 * std::f64::consts::PI.powi(2) + decrement.powi(2)).sqrt();
    let kv_dec = ((kv_rings[0] - w) / (kv_rings[1] - w)).ln();
    let kv_zeta = kv_dec / (4.0 * std::f64::consts::PI.powi(2) + kv_dec.powi(2)).sqrt();
    assert!(
        (measured - zeta).abs() < 0.01 && (kv_zeta - zeta).abs() < 0.002,
        "the ringing's damping ratio {measured} (Kelvin-Voigt's own {kv_zeta}), the cord's {zeta}"
    );
    assert!(
        (last.tension[1] - w).abs() < 1e-4,
        "settled at {} N",
        last.tension[1]
    );
    println!(
        "undamped peak {undamped} N (energy {energy}); damped {peak} N (Kelvin-Voigt {kv}); \
         ringing's damping ratio {measured} (Kelvin-Voigt's {kv_zeta}); settled {} N",
        last.tension[1]
    );
}

/// A weight `m` hanging `l` under a fixed hook on a cord laid `slack` longer than that (EA, its
/// `damping`), at the default step: it falls the slack and the cord catches it end to end.
fn hang_drop(m: f64, l: f64, ea: f64, damping: f64, slack: f64) -> String {
    format!(
        r#"{{"involve_scene": 3,
 "bodies": [{{"name": "Hook", "kind": "fixed"}},
  {{"name": "Weight", "kind": "slide", "position": [0, 0, -{l}], "axis": [0, 0, -1], "mass": {m}}}],
 "scenario": {{"duration": 0.1, "output_rate": 10000}}, "solver": {{"mode": "tendon"}},
 "tendons": {{"cables": [{{"name": "cord", "EA": {ea}, "diameter": 0.001, "damping": {damping}, "slack": {slack},
  "nodes": [{{"type": "end", "body": "Hook", "point": [0, 0, 0]}},
            {{"type": "end", "body": "Weight", "point": [0, 0, 0]}}]}}]}}}}"#
    )
}

/// S.2's verifier's one-degree-of-freedom model of the split catch (a script
/// not kept, its law 'split'), the oracle rung P.1 was built to: a mass `m` falling its slack `s`
/// onto a cord of stiffness `k` and damping `c` (N s/m) of rest length `l0`, backward Euler at
/// `h`, the step in which it reaches the cord split at the contact (free fall to `x = 0` by the
/// step's own quadratic, then the rest of the step with the damper's rate from zero): the first
/// catch's peak tension.  Each step's implicit equation is solved by bisection on the end
/// velocity, which the tension's monotone law allows.
#[expect(
    clippy::many_single_char_names,
    reason = "the quantities of the model it ports, named as it writes them"
)]
fn split_catch_peak(m: f64, k: f64, c: f64, l0: f64, s: f64, h: f64) -> f64 {
    split_catch_peak_early(m, k, c, l0, s, h, 0.0)
}

/// [`split_catch_peak`] with the first part ending `early` (s) before the contact, as a locate on
/// the slack side may (rung P.3, P.2's verifier's fault 3): free fall to there by the step's own
/// quadratic, then the remainder, `early` longer, with the damper's rate from the strain's zero (the
/// solver's `max(eps_prev, 0)`, the first part's end slack).
#[expect(
    clippy::many_single_char_names,
    reason = "the quantities of the model it ports, named as it writes them"
)]
fn split_catch_peak_early(m: f64, k: f64, c: f64, l0: f64, s: f64, h: f64, early: f64) -> f64 {
    let g = 9.81;
    let beta = c / k;
    let (mut x, mut v, mut peak, mut caught) = (-s, 0.0f64, 0.0f64, false);
    let mut t = 0.0;
    while t < 0.3 {
        let (mut xp, mut vp, mut hh, mut from_contact) = (x, v, h, false);
        if xp < 0.0 && xp + h * (vp + h * g) > 0.0 {
            // backward Euler's free fall to x = 0: g hh^2 + vp hh + xp = 0
            let h1 = (-vp + (vp * vp - 4.0 * g * xp).sqrt()) / (2.0 * g) - early;
            vp += h1 * g;
            xp = if early > 0.0 { xp + h1 * vp } else { 0.0 };
            hh = h - h1;
            from_contact = true;
        }
        let pull = |x1: f64| {
            let e = x1 / l0;
            let ep = if from_contact { 0.0 } else { xp / l0 };
            let raw = e + beta * (e - ep.max(0.0)) / hh;
            if e > 0.0 && raw > 0.0 {
                l0 * k * raw
            } else {
                0.0
            }
        };
        let (mut lo, mut hi) = (vp - 1e3, vp + 1e3);
        for _ in 0..200 {
            let v1 = 0.5 * (lo + hi);
            if m * (v1 - vp) / hh - m * g + pull(xp + hh * v1) > 0.0 {
                hi = v1;
            } else {
                lo = v1;
            }
        }
        v = 0.5 * (lo + hi);
        x = xp + hh * v;
        let tension = pull(x);
        t += h;
        if tension > 0.0 {
            caught = true;
            peak = peak.max(tension);
        }
        if caught && (tension <= 0.0 || (v < 0.0 && tension < 0.5 * peak)) {
            break;
        }
    }
    peak
}

/// The most a split catch's peak can stand off backward Euler's split at the exact contact (rung
/// P.2, P.1's verifier's fault 5), derived from the locate's tolerance and the step: the first part
/// ends up to `SPLIT_TOL` of the step `h` before the contact (on the slack side), so the remainder,
/// `rest` long, starts that much early and its damper, reading the strain's change over the
/// remainder from the contact's zero, pulls short.  P.2 took the share as `SPLIT_TOL h / rest`, the
/// remainder's first pull short by the share it started early; the peak's response is larger,
/// about 1.30 times that (P.2's verifier's fault 3: the remainder's first step both starts behind
/// the contact and reads its damper's rate over a longer step, and the catch's later steps carry
/// the shortfall), so P.2's bound failed a binary at about 0.77 of the drift the locate's contract
/// allows.  Rung P.3 takes the response from the model itself: the split model's peak with its
/// first part ending a whole `SPLIT_TOL h` early against its peak at the contact, so a binary
/// whose instant drifts the contract's whole tolerance stands exactly at the bound and one past it
/// fails.  The model's own bisection (2^-200 of its bracket) and Newton's `newton_tol` (1e-8 N on
/// hundreds) are far under it.  Returns the bound and its factor over `SPLIT_TOL h / rest`.
#[expect(
    clippy::many_single_char_names,
    reason = "the quantities of the model it ports, named as it writes them"
)]
fn locate_bound(m: f64, k: f64, c: f64, l0: f64, s: f64, h: f64, rest: f64) -> (f64, f64) {
    let tol = involve_geom::consts::SPLIT_TOL * h;
    let at = split_catch_peak(m, k, c, l0, s, h);
    let early = split_catch_peak_early(m, k, c, l0, s, h, tol);
    let bound = (early / at - 1.0).abs();
    (bound, bound / (tol / rest))
}

/// Rung P.1 (1.3.1's item 1): a heavily damped catch at the default step, the case S.2's
/// ramp under-resolved.  0.2 kg falls 5 mm onto 0.105 m of cord (EA 20000 N, damping 0.02 s):
/// its damping ratio is 9.76 (`c / (2 sqrt(k m))`, k = EA / L0, c = EA damping / L0) and `m / c`,
/// 5.25e-5 s, about half the step.  The Kelvin-Voigt law's pull jumps to `c v0` at contact, and
/// the ODE's peak is 1193 N; the step that ramped the damper in over the part of the step after
/// the contact reached 352 N, 0.29 of it (the 1.3.0 binary; `hr_36` of S.2's sixty hangs, ratio
/// 10.2: 0.28).  Split at the contact, the run's peak, 836.38 N, 0.70 of the ODE's, is S.2's
/// verifier's backward-Euler model of the split (`split_catch_peak`, which reproduced the unsplit
/// binary's peaks on the sixty hangs to four digits) to 1.5e-6 since rung P.2 lands the first part
/// on the slack side (2e-7 at P.1); held to the bound the locate's tolerance leaves
/// (`locate_bound`: the model's own response to a first part ending the whole `SPLIT_TOL` of the
/// step early, 5.8e-6 here, 1.30 times `SPLIT_TOL h / rest` with the contact at 0.776 of its step;
/// P.2 took 4.5e-6, the factor 1, P.2's verifier's fault 3; P.1 allowed 0.5 %, P.1's verifier's
/// fault 5), above 0.6 of the ODE's, the step split once and none halved.  What is left (0.30 of the ODE's peak) is
/// backward Euler's: a damper whose `m / c` is under the step is resolved only by a shorter step.
#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "a test's quantities, named as in its derivation"
)]
fn a_heavily_damped_catch_is_split_at_its_contact() {
    let (m, g, l, ea, damping, slack): (f64, f64, f64, f64, f64, f64) =
        (0.2, 9.81, 0.1, 20000.0, 0.02, 0.005);
    let l0 = l + slack;
    let (k, c) = (ea / l0, ea * damping / l0);
    let zeta = c / (2.0 * (k * m).sqrt());
    let h = involve_geom::consts::STEP;
    assert!(
        (zeta - 10.0).abs() < 0.3 && m / c < h,
        "zeta {zeta}, m / c {}",
        m / c
    );
    let sc = Scene::parse(&hang_drop(m, l, ea, damping, slack), None).unwrap();
    let r = run(&sc, None, None).unwrap();
    assert!(r.error.is_none(), "{:?}", r.error);
    let cnt = r.solver.counters;
    assert_eq!((cnt.splits, cnt.halvings), (1, 0), "{cnt:?}");
    // the first catch: from the first frame with tension to the first without
    let t: Vec<f64> = r.frames.iter().map(|f| f.tension[0]).collect();
    let i1 = t.iter().position(|&x| x > 0.0).unwrap();
    let i2 = t[i1..]
        .iter()
        .position(|&x| x <= 0.0)
        .map_or(t.len(), |d| i1 + d);
    let peak = t[i1..i2].iter().copied().fold(0.0, f64::max);
    let v0 = (2.0 * g * slack).sqrt();
    let (kv, _) = kelvin_voigt(m, g, k, c, v0);
    let model = split_catch_peak(m, k, c, l0, slack, h);
    // backward Euler's free fall from rest reaches the cord at h1 into its step after `whole` whole
    // steps (its fall after k steps g h^2 k (k + 1) / 2)
    let fall = |k: f64| g * h * h * k * (k + 1.0) / 2.0;
    let mut whole = 0.0;
    while fall(whole + 1.0) <= slack {
        whole += 1.0;
    }
    let vk = whole * h * g;
    let h1 = (-vk + (vk * vk + 4.0 * g * (slack - fall(whole))).sqrt()) / (2.0 * g);
    let (bound, factor) = locate_bound(m, k, c, l0, slack, h, h - h1);
    assert!(
        (peak / model - 1.0).abs() < bound && peak / kv > 0.6,
        "peak {peak} N, the split model's {model} N (bound {bound}), Kelvin-Voigt's {kv} N"
    );
    println!(
        "zeta {zeta}; peak {peak} N ({} of Kelvin-Voigt's {kv} N); the split model's {model} N; \
         off it {}, the bound {bound} ({factor} x SPLIT_TOL h / rest)",
        peak / kv,
        (peak / model - 1.0).abs()
    );
}

/// Rung P.2 (P.1's verifier's fault 2): a crossing at the solve's own resolution is not split.
/// `ps_0.003` of S.2's sweeps (scripts not kept): two 0.2 kg weights on one damped
/// cord (EA 2000 N, damping 0.004 s, 3 mm slack) over a frictionless via.  At 0.0156 s M1's segment
/// reaches its rest length and stays there while cord runs over the via, the unsplit end's strain
/// 1.8e-13, under `newton_tol / EA` (5e-12, `SPLIT_STRAIN`): P.1 split there, its locate spent
/// eight solves and the first part failed and was halved.  The other segment's catch at 0.0174 s
/// (strain 3.7e-5 at the unsplit end) is split: one split, no halving.
#[test]
fn a_crossing_at_the_solves_resolution_is_not_split() {
    const PS: &str = r#"{"involve_scene": 3, "friction": [["cord", "post", 0.0]],
     "bodies": [{"name": "Post", "kind": "fixed", "material": "post"},
                {"name": "M1", "kind": "slide", "position": [-0.01, 0, -0.1], "mass": 0.2, "axis": [0, 0, -1]},
                {"name": "M2", "kind": "slide", "position": [0.01, 0, -0.2], "mass": 0.2, "axis": [0, 0, -1]}],
     "scenario": {"duration": 0.3, "output_rate": 100}, "solver": {"mode": "tendon"},
     "tendons": {"cables": [{"name": "rope", "EA": 2000, "diameter": 0.0005, "material": "cord",
       "nodes": [{"type": "end", "body": "M1", "point": [0, 0, 0]},
                 {"type": "via", "body": "Post", "point": [0, 0, 0.1]},
                 {"type": "end", "body": "M2", "point": [0, 0, 0]}],
       "damping": 0.004, "slack": 0.003}]}}"#;
    let sc = Scene::parse(PS, None).unwrap();
    let r = run(&sc, None, None).unwrap();
    assert!(r.error.is_none(), "{:?}", r.error);
    let c = r.solver.counters;
    assert_eq!((c.splits, c.halvings), (1, 0), "{c:?}");
}

/// Rung P.2 (P.1's verifier's fault 3, its `probe/least.py`): the halving's floor (`SPLIT_LEAST`,
/// 1/256 of the step) is judged on the located instant, whatever the first estimate.  The heavy
/// catch's cord (0.2 kg, 0.1 m of EA 20000 N cord damped 0.02 s) with its slack set so backward
/// Euler's free fall from rest reaches it at a share `f` of the step after 300 whole steps: at f
/// 0.995 the crossing is 0.005 of a step from the end, past the floor, and the step is split (P.1's
/// first estimate fell past 1 - 1/256 there and left it unsplit: 387 N where the split gives 1184
/// N), its peak the split model's (`split_catch_peak`) within the bound the locate's tolerance
/// leaves (`locate_bound`, the model's response to that drift: at most its factor times
/// `SPLIT_TOL / SPLIT_LEAST` over the shortest remainder a split leaves, 2.0e-4 here, the factor
/// 1.01); at f 0.001 and 0.003, inside the floor, it is taken as at the step's start: no split.
#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "a test's quantities, named as in its derivation"
)]
fn the_splits_floor_is_judged_on_the_located_instant() {
    use involve_geom::consts::{SPLIT_LEAST, SPLIT_TOL};
    let (m, g, l, ea, damping): (f64, f64, f64, f64, f64) = (0.2, 9.81, 0.1, 20000.0, 0.02);
    let h = involve_geom::consts::STEP;
    let n = 300.0;
    for (f, split) in [(0.995, true), (0.001, false), (0.003, false)] {
        let h1 = f * h;
        let vn = n * h * g;
        let slack = g * h * h * n * (n + 1.0) / 2.0 + g * h1 * h1 + vn * h1;
        let sc = Scene::parse(&hang_drop(m, l, ea, damping, slack), None).unwrap();
        let r = run(&sc, None, None).unwrap();
        assert!(r.error.is_none(), "{:?}", r.error);
        let cnt = r.solver.counters;
        assert_eq!(cnt.splits, usize::from(split), "f {f}: {cnt:?}");
        if split {
            let t: Vec<f64> = r.frames.iter().map(|fr| fr.tension[0]).collect();
            let peak = t.iter().copied().fold(0.0, f64::max);
            let l0 = l + slack;
            let (k, c) = (ea / l0, ea * damping / l0);
            let model = split_catch_peak(m, k, c, l0, slack, h);
            let (bound, factor) = locate_bound(m, k, c, l0, slack, h, h - h1);
            assert!(bound <= factor * SPLIT_TOL / SPLIT_LEAST);
            println!("f {f}: the bound {bound} ({factor} x SPLIT_TOL h / rest)");
            assert!(
                (peak / model - 1.0).abs() < bound,
                "f {f}: peak {peak} N, the split model's {model} N"
            );
        }
    }
}

/// Rung P.3 (P.2's verifier's fault 1, its `p7/sc_9.json`): once a wrap has come off its circle,
/// the node carries the tension through unchanged.  The verifier's stress cord 9: a damped cord
/// (EA 20000 N, damping 0.02 s) from M1 over a via on P1 and a wrap on P2 (radius 10 mm) to M3,
/// M3 flung up by a 14 N load from 0.1 s, the step 1e-5 s, read at 10 kHz.  At 0.1368 s the wrap
/// comes off (`route_unwrap`, its angle negative); the verifier's via shares the wrap's friction
/// (mu 0.1), so its losses would hide the wrap's, and here P1 is of a material with no pair (mu 0)
/// so `node` after the event is the wrap's and the via's drag alone.  Before P.3 the law ran with
/// the negative angle (`e^(mu theta)` 0.87 there): the tensions either side of the wrap 2.1 N apart,
/// `against` -2.5e-3 J and `node` down from 1.57e-3 to -9.7e-4 J.  Now, every frame the wrap is
/// off: the tensions either side equal within the drag's tension at the frame's slide
/// (`NODE_DRAG ds / h`, ds the whole frame's slide: generous), nothing booked `against`, and
/// `node` grown by no more than the drag's work over the run.
#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "a test's quantities, named as in its derivation"
)]
fn a_wrap_come_off_carries_the_tension_through() {
    use involve_geom::consts::NODE_DRAG;
    const SC9: &str = r#"{"involve_scene": 3, "friction": [["cord", "post", 0.1]],
     "bodies": [{"name": "P1", "kind": "fixed", "material": "pin", "position": [-0.1, 0, 0]},
                {"name": "P2", "kind": "fixed", "material": "post", "position": [0.1, 0, 0]},
                {"name": "M1", "kind": "slide", "position": [-0.13, 0, -0.18914590636434278], "axis": [0, 0, -1], "mass": 0.11234273563150485},
                {"name": "M3", "kind": "slide", "position": [0.13, 0, -0.1766699914632763], "axis": [0, 0, -1], "mass": 0.0528957743365055}],
     "scenario": {"duration": 0.5, "output_rate": 10000,
                  "loads": [{"body": "M3", "force": [[0, 0, 0, 0], [0.1, 0, 0, 0], [0.101, 0, 0, 14.070482337565867],
                                                     [0.13, 0, 0, 14.070482337565867], [0.131, 0, 0, 0]]}]},
     "solver": {"mode": "tendon"},
     "tendons": {"cables": [{"name": "c", "EA": 20000, "diameter": 0.001, "material": "cord",
       "nodes": [{"type": "end", "body": "M1", "point": [0, 0, 0]},
                 {"type": "via", "body": "P1", "point": [0, 0, 0]},
                 {"type": "wrap", "body": "P2", "point": [0, 0, 0], "axis": [0, 1, 0], "radius": 0.01},
                 {"type": "end", "body": "M3", "point": [0, 0, 0]}],
       "damping": 0.02}], "settings": {"step": 1e-05}}}"#;
    let sc = Scene::parse(SC9, None).unwrap();
    let r = run(&sc, None, None).unwrap();
    assert!(r.error.is_none(), "{:?}", r.error);
    // the wrap is node 2: its angle theta[2], the tensions either side segments 1 and 2, its
    // material coordinate s[1]; `node` is energy[1]
    let off: Vec<usize> = (1..r.frames.len())
        .filter(|&i| r.frames[i].theta[2] < 0.0)
        .collect();
    let first = *off.first().expect("the wrap comes off");
    assert!(off.len() > 1000, "{} frames off", off.len());
    let h = r.solver.model.h;
    for &i in &off {
        let (a, b) = (&r.frames[i - 1], &r.frames[i]);
        let drag = NODE_DRAG / h * (b.s[1] - a.s[1]).abs();
        let d = (b.tension[1] - b.tension[2]).abs();
        assert!(
            d <= drag,
            "t {}: tensions {:?}, drag {drag} N",
            b.t,
            b.tension
        );
    }
    let nt = r.solver.node_terms;
    assert!(nt.against == 0.0, "{nt:?}");
    let grown = r.frames[*off.last().unwrap()].energy[1] - r.frames[first - 1].energy[1];
    assert!(
        grown <= nt.drag,
        "node grew {grown} J, the drag's work {} J",
        nt.drag
    );
}
