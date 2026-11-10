//! The tendon mode's own checks, without the Python reference (they run in
//! CI too): T.1's static hang against m g L / EA; a seated stop with its
//! slide friction stuck, the statically indeterminate pair GAP_HOLD and
//! SINGULAR_PIVOT exist for (rung 5.2, attempt 3); determinism; and the
//! refusal of what rung R.4 ports.  The comparison with the frozen
//! reference is involve-py/tools/compare_reference.py's (and reference.rs's
//! step counts).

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
    assert!((q - expect).abs() <= tol, "stretch {q:e}, expected {expect:e}");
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
    assert!(c.least_norm > 0, "SINGULAR_PIVOT's direction never taken: {c:?}");
    let last = r.frames.last().unwrap();
    // seated: the gap held at roundoff (GAP_HOLD's scale), not driven open or shut
    assert!(last.stop_gap[0].abs() <= 1e-11, "gap {:e}", last.stop_gap[0]);
    assert!(last.v[0].abs() < 1e-9, "v {:e}", last.v[0]);
    // however the load splits, stop and friction together carry B's weight and the 0.2 N
    // (the friction's force on B is +f along the axis, the stop's +lam)
    let want = 0.05 * 9.81 + 0.2;
    let carried = last.stop_force[0] + last.friction[0];
    assert!((carried - want).abs() < 1e-6, "lam {} + f {} against {want}", last.stop_force[0], last.friction[0]);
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
            for (u, v) in [(&x.q, &y.q), (&x.tension, &y.tension), (&x.s, &y.s), (&x.energy, &y.energy)] {
                assert!(u.iter().zip(v).all(|(p, q)| p.to_bits() == q.to_bits()));
            }
        }
        assert_eq!(a.solver.counters, b.solver.counters);
    }
}

#[test]
fn what_r4_ports_is_refused_by_name() {
    let motor = HANG.replace(
        r#""solver": {"mode": "tendon"},"#,
        r#""solver": {"mode": "tendon"}, "drives": [{"body": "Load", "type": "motor", "stall_torque": 1.0, "noload_speed": 10.0}],"#,
    );
    let sc = Scene::parse(&motor, None).unwrap();
    match run(&sc, None, None) {
        Err(Error::Scene(m)) => assert!(m.contains("motor on Load: a hinge"), "{m}"),
        other => panic!("a motor on a slide: {:?}", other.err()),
    }
    let drag = SEATED.replace(r#"{"body": "B", "parent": "A"}"#, r#"{"body": "B", "parent": "A", "drag": 0.1}"#);
    let sc = Scene::parse(&drag, None).unwrap();
    match run(&sc, None, None) {
        Err(Error::NotPorted(m)) => assert!(m.contains("R.4") && m.contains("drag on B"), "{m}"),
        other => panic!("a joint's drag: {:?}", other.err()),
    }
}
