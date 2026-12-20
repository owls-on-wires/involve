//! Rung AC.4's tests of the joints of more than one coordinate in the step (1.19.0's item 1;
//! AC.0's derivation, sections 4 to 6): the multi-coordinate momentum rows' Jacobian against
//! their central difference (Kane's mass matrix over the new columns, and the turn's columns
//! through `J_l`), and the Newton iterations a step takes with `J_l` and with the identity in
//! its place on the ladder's cases (AC.0's decision rule 3, the record's measurement).

use involve_geom::num::{V3, norm, sub};
use involve_geom::pose::Rotation;

use super::{Ctx, Solver, TurnJac, spring_ends};
use crate::model::Model;

/// A ladder case's scene text.
fn ladder_text(name: &str) -> String {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/cases");
    std::fs::read_to_string(dir.join(name).join("scene.json")).unwrap()
}

fn solver(text: &str) -> Solver {
    let sc = involve_scene::Scene::parse(text, None).unwrap();
    Solver::new(Model::new(&sc, None).unwrap()).unwrap()
}

/// A scene of `bodies` around the slack tie every tendon scene needed before 2.0.0 (rung AN.4),
/// with no gravity, and
/// `springs`.
fn scene(bodies: &str, springs: &str) -> String {
    format!(
        r#"{{"involve_scene": 19,
         "bodies": [{{"name": "Frame", "kind": "fixed"}},
                    {{"name": "Anchor", "kind": "fixed", "position": [0, 0.5, 0]}},
                    {bodies}],
         "scenario": {{"gravity": [0, 0, 0], "duration": 0.01, "output_rate": 1000}},
         "cords": [
           {{"name": "tie", "EA": 2000, "diameter": 0.001, "slack": 0.05,
             "nodes": [{{"type": "end", "body": "Frame", "point": [0, 0, 0.9]}},
                       {{"type": "end", "body": "Anchor", "point": [0, 0, 0.9]}}]}}],
         "springs": [{springs}],
         "solver": {{"step": 0.001}}}}"#
    )
}

/// Every kind at once, off the world's axes: a hinge `Arm` carrying a ball `Bob` (its point off
/// its position, its turn not the identity), a free `Part` (its com off its origin, turned), a
/// universal `Plat` on tilted axes and a cylindrical `Shaft` on a tilted axis, each with a com
/// off its joint and an inertia of three moments.
const EVERY_KIND: &str = r#"
  {"name": "Arm", "kind": "hinge", "axis": [0, 1, 0], "position": [0, 0, 0.3], "mass": 0.05,
   "com": [0.05, 0, 0], "inertia": [[1e-5, 0, 0], [0, 2e-5, 0], [0, 0, 3e-5]]},
  {"name": "Bob", "kind": "ball", "parent": "Arm", "point": [0.1, 0, 0.3],
   "position": [0.12, 0.01, 0.28], "quaternion": [0.1, 0.2, 0.3, 0.9273618495495703],
   "mass": 0.02, "com": [0, 0.01, -0.05], "inertia": [[2e-6, 0, 0], [0, 3e-6, 0], [0, 0, 4e-6]]},
  {"name": "Part", "kind": "free", "position": [0.3, 0, 0], "quaternion": [0.5, 0.5, 0.5, 0.5],
   "mass": 0.12, "com": [0.02, 0, 0], "inertia": [[1e-5, 0, 0], [0, 2e-5, 0], [0, 0, 3e-5]]},
  {"name": "Plat", "kind": "universal", "point": [0, 0.3, 0], "position": [0.01, 0.3, 0.02],
   "axis_a": [0, 0.6, 0.8], "axis_b": [1, 0, 0], "mass": 0.02, "com": [0, 0.01, 0.005],
   "inertia": [[1e-6, 0, 0], [0, 1.5e-6, 0], [0, 0, 2e-6]]},
  {"name": "Shaft", "kind": "cylindrical", "axis": [0.6, 0.8, 0], "position": [0, -0.3, 0],
   "mass": 0.03, "com": [0.01, 0, 0.02], "inertia": [[3e-6, 0, 0], [0, 2e-6, 0], [0, 0, 1e-6]]}
"#;

/// The step's context with every coordinate free, from the solver's state.
pub(super) fn ctx(sol: &Solver, h: f64) -> Ctx {
    let nq = sol.model.nq();
    Ctx {
        free: (0..nq).collect(),
        presi: Vec::new(),
        qp: Vec::new(),
        vp: vec![0.0; nq],
        h,
        t1: h,
        gref: Vec::new(),
        mom0: sol.momenta(&sol.last.joints, &sol.v),
    }
}

/// The largest gap between the momentum rows' Jacobian at x and the rows' central difference,
/// over every row and column of the free coordinates, as a share of the largest entry, with
/// where it is.
pub(super) fn worst_gap(
    sol: &mut Solver,
    x: &[f64],
    c: &Ctx,
    rows: &[usize],
    cols: &[usize],
) -> (f64, String) {
    let (_, jm, _) = sol.system(x, c).unwrap();
    let n = x.len();
    let big = rows
        .iter()
        .flat_map(|&a| cols.iter().map(move |&b| (a, b)))
        .map(|(a, b)| jm[a * n + b].abs())
        .fold(0.0, f64::max);
    let mut worst = (0.0, String::new());
    for &b in cols {
        let d = 1e-6 * x[b].abs().max(1.0);
        let (mut up, mut down) = (x.to_vec(), x.to_vec());
        up[b] += d;
        down[b] -= d;
        let (ru, _, _) = sol.system(&up, c).unwrap();
        let (rd, _, _) = sol.system(&down, c).unwrap();
        for &a in rows {
            let cd = (ru[a] - rd[a]) / (2.0 * d);
            let gap = (jm[a * n + b] - cd).abs() / big;
            if gap > worst.0 {
                worst = (
                    gap,
                    format!("row {a} column {b}: {} against {cd}", jm[a * n + b]),
                );
            }
        }
    }
    worst
}

/// Kane's mass matrix over the new columns (rung AC.4; AC.0's decision rule 2): at rest, where
/// the momentum rows' derivative in v1 is exactly the mass matrix over h (a row is `v1 g(v1)`,
/// whose central difference is `g(0)` to the second order), every multi-coordinate row's
/// Jacobian, and the hinge's beside the ball it carries, is its central difference, each kind
/// at a pose off the world's axes.  The coupling of a chain (the hinge's column in the ball's
/// rows) and each kind's own block are read, so a column pushed at the wrong index, a
/// cylindrical's travel given a spin or a universal's second axis not turned by the first
/// would show here.
#[test]
fn the_multi_coordinate_rows_jacobian_at_rest_is_its_central_difference() {
    let mut sol = solver(&scene(EVERY_KIND, ""));
    let nq = sol.model.nq();
    // Arm 1, Bob 3, Part 6, Plat 2, Shaft 2
    assert_eq!(nq, 1 + 3 + 6 + 2 + 2, "every coordinate a column");
    assert!(
        sol.model.coupled.iter().all(|&c| c),
        "every body on the chain's path"
    );
    let h = 1e-3;
    let c = ctx(&sol, h);
    let x = vec![0.0; nq];
    let all: Vec<usize> = (0..nq).collect();
    let (gap, at) = worst_gap(&mut sol, &x, &c, &all, &all);
    println!("at rest: the worst gap {gap:.3e} of the largest entry, {at}");
    assert!(
        gap <= 1e-7,
        "the mass matrix over h against the rows' difference: {at}"
    );
}

/// The free body's state for the turn's test: its coordinates q0 (a travel and a turn off
/// zero), and the rates x (a travel and a turn of `h |w|` = 0.054 rad a step).
const Q0: [f64; 6] = [0.01, -0.02, 0.015, 0.4, -0.3, 0.2];
const X: [f64; 6] = [0.2, -0.1, 0.3, 30.0, -20.0, 40.0];

/// A free body of a negligible mass (its Kane rows' parts the mass matrix leaves out, of the
/// order `m L |w|`, under 1e-9 of the spring's) on a spring from a world point to a point off
/// its centre of mass, at `Q0`, the spring's rest length its length at the step's end at `X`
/// (so its force is zero there and its geometric stiffness, which the Jacobian leaves out as
/// the cords' is, drops out of the difference).  The step's turn and its `J_l` are what is left.
fn sprung_free(turn_jac: TurnJac) -> (Solver, Ctx) {
    let part = r#"{"name": "Part", "kind": "free", "position": [0.3, 0, 0],
       "quaternion": [0.5, 0.5, 0.5, 0.5], "mass": 1e-12, "com": [0.02, 0, 0],
       "inertia": [[1e-15, 0, 0], [0, 2e-15, 0], [0, 0, 3e-15]]}"#;
    let spring = r#"{"name": "s", "body_a": "Part", "point_a": [0.03, 0.01, 0.0],
       "point_b": [0.25, 0.05, 0.1], "stiffness": 100}"#;
    let mut sol = solver(&scene(part, spring));
    sol.turn_jac = turn_jac;
    let h = 1e-3;
    sol.q.copy_from_slice(&Q0);
    sol.last.joints = sol.model.tree.at(&sol.q);
    let mut q1: Vec<f64> = (0..6).map(|i| Q0[i] + h * X[i]).collect();
    let r0 = Rotation {
        phi: [Q0[3], Q0[4], Q0[5]],
    };
    q1[3..6].copy_from_slice(&r0.turned([h * X[3], h * X[4], h * X[5]]).phi);
    let (xa, xb): (V3, V3) = spring_ends(&sol.model.springs[0], &sol.model.tree.at(&q1));
    sol.model.springs[0].l0 = norm(sub(xb, xa));
    let c = ctx(&sol, h);
    (sol, c)
}

/// The turn's columns through `J_l` (rung AC.4; AC.0-derive section 5): with its rotation
/// vector stepped by `exp(h w1) exp(phi0)`, a change of the rate `dw1` turns the body by `h
/// J_l(h w1) dw1`, so the momentum rows' turn columns are `-h kqq J_l`.  On the sprung free
/// body every one of its six rows against its central difference: within `BOUND` of the largest
/// entry (the travel's, `h k G^2`) with `J_l`; with the identity in its place (the decision
/// rule's other arm) the turn's columns miss by their own share `h |w| / 2` = 2.7 %, which the
/// test holds over ten times the bound, so it bites (measured: 3.1e-9 against 9.4e-5).
#[test]
fn the_turns_momentum_rows_jacobian_is_its_central_difference_through_jl() {
    const BOUND: f64 = 1e-6;
    let all: Vec<usize> = (0..6).collect();
    let (mut sol, c) = sprung_free(TurnJac::Jl);
    let (gap, at) = worst_gap(&mut sol, &X, &c, &all, &all);
    println!("J_l: the worst gap {gap:.3e} of the largest entry, {at}");
    assert!(gap <= BOUND, "the turn's columns through J_l: {at}");
    let (mut sol, c) = sprung_free(TurnJac::Identity);
    let (gap_i, at_i) = worst_gap(&mut sol, &X, &c, &all, &all);
    println!("the identity: the worst gap {gap_i:.3e} of the largest entry, {at_i}");
    assert!(
        gap_i > 10.0 * BOUND,
        "the identity in J_l's place misses: {at_i}"
    );
}

/// The conical pendulum's bob's turn's first coordinate.
fn bob_turn(sol: &Solver) -> usize {
    let bob = sol
        .model
        .bodies
        .iter()
        .position(|b| b.name == "Bob")
        .unwrap();
    sol.model.bodies[bob].frame.turn_coords().unwrap().start
}

/// The conical pendulum's scene without its ball's `joints[]` entry (`tendons.joints[]` before
/// version 19, rung AN.6): its bob undamped, swinging about the cone the whole run.
fn cone_undamped_text() -> String {
    let cone = ladder_text("conical_pendulum").replace(
        "\"joints\": [\n  {\n   \"body\": \"Bob\",\n   \"damping\": 0.01\n  }\n ],",
        "",
    );
    assert!(!cone.contains("\"joints\""), "the ball's entry taken out");
    cone
}

/// A ladder case run to its end with `turn_jac`: its steps, Newton iterations and halvings.
fn iterations(text: &str, turn_jac: TurnJac, end: f64) -> (usize, usize, usize) {
    let mut sol = solver(text);
    sol.turn_jac = turn_jac;
    sol.advance(end).unwrap();
    (
        sol.counters.steps,
        sol.counters.newton_iters,
        sol.counters.halvings,
    )
}

/// AC.0's decision rule 3, measured (rung AC.4's record): each case with a turn or a joint of
/// more than one coordinate run to its end with `J_l` and with the identity in its place, the
/// Newton iterations a step printed.  The conical pendulum is run as its scene gives it (its
/// ball's damping read from its `tendons.joints[]` entry since the owner's ruling 1 of
/// 2026-12-07) and without the entry (its bob swinging about the cone the whole run).  Held:
/// `J_l`'s count is not over the identity's by more than the rule's 1 %.
#[test]
fn jl_against_the_identity_in_newton_on_the_ladders_cases() {
    let cases = [
        ("conical_pendulum", ladder_text("conical_pendulum"), 3.0),
        ("conical_pendulum (undamped)", cone_undamped_text(), 3.0),
        ("gimbal", ladder_text("gimbal"), 2.0),
        ("dropped_part", ladder_text("dropped_part"), 0.15),
    ];
    for (name, text, end) in &cases {
        let (s, jl, hj) = iterations(text, TurnJac::Jl, *end);
        let (si, id, hi) = iterations(text, TurnJac::Identity, *end);
        #[expect(
            clippy::cast_precision_loss,
            reason = "counts far under 2^52, printed as a ratio"
        )]
        let (a, b) = (jl as f64 / s as f64, id as f64 / si as f64);
        println!(
            "{name}: J_l {jl} Newton iterations over {s} steps ({a:.4} a step, {hj} halved); \
             the identity {id} over {si} ({b:.4} a step, {hi} halved)"
        );
        assert!(
            a <= b * 1.01,
            "{name}: J_l's iterations a step over the identity's by more than 1 %"
        );
    }
}

/// The owner's ruling 1 of 2026-12-07 (rung AC.4): the conical pendulum's ball's
/// `tendons.joints[].damping` lands on the model as its turn's damping, on the bob's turn's
/// first coordinate with the scene's c; without the entry the model has none, so its step is
/// the undamped one.  (The cone's convergence under it is the ladder's `conical_pendulum`
/// case, Convergence by the same ruling's second item.)
#[test]
fn the_balls_damping_is_read_from_its_scene_onto_its_turn() {
    let sol = solver(&ladder_text("conical_pendulum"));
    let sc = involve_scene::Scene::parse(&ladder_text("conical_pendulum"), None).unwrap();
    let c = sc.tendons.as_ref().unwrap().joints[0].damping.unwrap();
    assert_eq!(sol.model.turn_damping, [(bob_turn(&sol), c)]);
    let sol = solver(&cone_undamped_text());
    assert!(sol.model.turn_damping.is_empty());
}

/// AC.4's verifier's minor note 9 (rung AC.5): the model's own guard on a joint's damping,
/// behind the reader's, refuses it on every body that is not a ball, so a model built other
/// than by the reader neither damps a free body's turn against the world nor drops a damping
/// on a body of one coordinate.  The scenes are read, then their entry given the damping the
/// reader would have refused: on the conical pendulum's spindle (a driven hinge) and on a free
/// body's entry that names nothing.
#[test]
fn a_damping_on_any_body_but_a_ball_is_refused_by_the_model_too() {
    let refused = |sc: &involve_scene::Scene| match Model::new(sc, None) {
        Err(crate::Error::Scene(msg)) => msg,
        other => panic!("not refused: {other:?}"),
    };
    let mut sc = involve_scene::Scene::parse(&ladder_text("conical_pendulum"), None).unwrap();
    let j = &mut sc.tendons.as_mut().unwrap().joints[0];
    let c = j.damping.unwrap();
    j.body = "Spindle".into();
    assert_eq!(
        refused(&sc),
        format!(
            "tendons.joints[0](Spindle).damping: expected no damping: a ball's turn only; found \
             {c} on body Spindle, a driven body; adjust: remove `damping`; a hinge's or a slide's \
             damper is a joint spring's (tendons.springs[] with `joint` and `damping`)"
        )
    );
    let free = r#"{"name": "Part", "kind": "free", "position": [0.3, 0, 0], "mass": 0.12,
       "inertia": [[1e-5, 0, 0], [0, 2e-5, 0], [0, 0, 3e-5]]}"#;
    let text = scene(free, "");
    // version 19's layout: `joints` beside `solver` at the top level (rung AN.6)
    assert!(text.contains(r#""solver": "#));
    let text = text.replacen(
        r#""solver": "#,
        r#""joints": [{"body": "Part"}], "solver": "#,
        1,
    );
    let mut sc = involve_scene::Scene::parse(&text, None).unwrap();
    Model::new(&sc, None).unwrap();
    sc.tendons.as_mut().unwrap().joints[0].damping = Some(c);
    assert_eq!(
        refused(&sc),
        format!(
            "tendons.joints[0](Part).damping: expected no damping: a ball's turn only; found {c} \
             on body Part, a free body; adjust: remove `damping`; a hinge's or a slide's damper is \
             a joint spring's (tendons.springs[] with `joint` and `damping`)"
        )
    );
}
