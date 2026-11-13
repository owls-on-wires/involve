//! The tendon mode's own checks, without the Python reference (they run in
//! CI too): T.1's static hang against m g L / EA; a seated stop with its
//! slide friction stuck, the statically indeterminate pair `GAP_HOLD` and
//! `SINGULAR_PIVOT` exist for (rung 5.2, attempt 3); determinism; the motor
//! with its no-back (two-way and one-way), duty table, duty cap, torque
//! limit, hinge drag and thrust bearing, and a slide's drag, against the
//! Python engine's numbers (rung R.4); and the model's refusals of what a
//! scene may not ask for.  The comparison with the frozen
//! reference is the Python engine's `tools/compare_reference.py`'s (and reference.rs's
//! step counts).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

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
/// and the friction's is undetermined.  Built with scenes/levelT.py's
/// helpers (rung R.3's scratch out/rust/R.3/seated.py); the Python engine
/// and this one agree on it within RUST-GOAL.md's tolerances (RUST-GOAL.md,
/// R.3's design record).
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

#[test]
fn runs_are_deterministic() {
    for text in [HANG, SEATED] {
        let sc = Scene::parse(text, None).unwrap();
        let (a, b) = (run(&sc, None, None).unwrap(), run(&sc, None, None).unwrap());
        assert_eq!(a.frames.len(), b.frames.len());
        for (x, y) in a.frames.iter().zip(&b.frames) {
            for (u, v) in [
                (&x.q, &y.q),
                (&x.tension, &y.tension),
                (&x.s, &y.s),
                (&x.energy, &y.energy),
            ] {
                assert!(u.iter().zip(v).all(|(p, q)| p.to_bits() == q.to_bits()));
            }
        }
        assert_eq!(a.solver.counters, b.solver.counters);
    }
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
/// that changes sign, so these are held against the Python engine's run of
/// the same scene (`python3 -m involve.run scene.json --out DIR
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

/// The Python engine's answers on MOTOR with `noback` as given: (Newton
/// iterations; at the last frame q of the drum and the mass, the tension,
/// the drum's and the mass's friction forces, the drum's motor torque; the
/// drum's angle at 0.1 s).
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
    // two-way: held while the duty is 0 (0.05 - 0.12 s and from 0.21 s)
    PyAnswer {
        noback: "true",
        newton: 5457,
        q: [0.7830459396649646, 0.004699978965576422],
        tension: 2.965053691628139,
        friction: [0.0, 0.022053691620865373],
        drive: -0.017790322878244853,
        q_hold: 1.4751999482425755,
    },
    // one-way +1: the mass's weight turns the drum on, the way it lets it
    PyAnswer {
        noback: "1",
        newton: 6094,
        q: [2.489951886933206, 0.01493584878378768],
        tension: 2.8960740969305467,
        friction: [-0.002899466666666616, -0.05],
        drive: -0.014480473352226771,
        q_hold: 2.1390018751309796,
    },
    // one-way -1: solved free, turned the other way, solved again held - the two-way's answer
    PyAnswer {
        noback: "-1",
        newton: 13899,
        q: [0.7830459396649646, 0.004699978965576422],
        tension: 2.965053691628139,
        friction: [0.0, 0.022053691620865373],
        drive: -0.017790322878244853,
        q_hold: 1.4751999482425755,
    },
];

/// RUST-GOAL.md's comparison: within 1e-6 relative or `abs` absolute.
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

#[test]
fn the_counterweight_pushed_at_0_7_s_runs_to_its_end() {
    let sc = Scene::parse(COUNTERWEIGHT, None).unwrap();
    let r = run(&sc, None, None).unwrap();
    assert!(r.error.is_none(), "{:?}", r.error);
    let c = r.solver.counters;
    // it reached the halving's floor and was accepted there, once or more, and no more steps
    // than the halvings below it could make (a step at the floor is 2^-HALVINGS of one)
    assert!(c.at_floor >= 1, "{c:?}");
    assert!(c.at_floor <= c.halvings + 1, "{c:?}");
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
#[test]
fn the_counterweight_900_m_out_runs_to_its_end() {
    let text = COUNTERWEIGHT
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
    assert!(c.at_floor >= 1, "{c:?}");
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
