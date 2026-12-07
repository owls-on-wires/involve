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
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/ladders");
    std::fs::read_to_string(dir.join(name).join("scene.json")).unwrap()
}

fn solver(text: &str) -> Solver {
    let sc = involve_scene::Scene::parse(text, None).unwrap();
    Solver::new(Model::new(&sc, None).unwrap()).unwrap()
}

/// A scene of `bodies` around the slack tie every tendon scene needs, with no gravity, and
/// `springs`.
fn scene(bodies: &str, springs: &str) -> String {
    format!(
        r#"{{"involve_scene": 3,
         "bodies": [{{"name": "Frame", "kind": "fixed"}},
                    {{"name": "Anchor", "kind": "fixed", "position": [0, 0.5, 0]}},
                    {bodies}],
         "scenario": {{"gravity": [0, 0, 0], "duration": 0.01, "output_rate": 1000}},
         "solver": {{"mode": "tendon"}},
         "tendons": {{"cables": [
           {{"name": "tie", "EA": 2000, "diameter": 0.001, "slack": 0.05,
             "nodes": [{{"type": "end", "body": "Frame", "point": [0, 0, 0.9]}},
                       {{"type": "end", "body": "Anchor", "point": [0, 0, 0.9]}}]}}],
           "springs": [{springs}],
           "settings": {{"step": 0.001}}}}}}"#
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
fn ctx(sol: &Solver, h: f64) -> Ctx {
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
fn worst_gap(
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

/// The conical pendulum's scene without its ball's `tendons.joints[]` entry, whose `damping`
/// the reader does not read (the case is on `RED` for it); the tests set it on the model.
fn cone_text() -> String {
    let cone = ladder_text("conical_pendulum")
        .replace(r#""joints": [{"body": "Bob", "damping": 0.01}],"#, "");
    assert!(!cone.contains("\"joints\""), "the ball's entry taken out");
    cone
}

/// The conical pendulum's ball's damping, its scene's (N m s/rad).
const CONE_DAMPING: f64 = 0.01;

/// A ladder case run to its end with `turn_jac`, the conical pendulum's bob's turn damped by
/// `damping` if given: its steps, Newton iterations and halvings.
fn iterations(
    text: &str,
    turn_jac: TurnJac,
    end: f64,
    damping: Option<f64>,
) -> (usize, usize, usize) {
    let mut sol = solver(text);
    sol.turn_jac = turn_jac;
    if let Some(c) = damping {
        sol.model.turn_damping = vec![(bob_turn(&sol), c)];
    }
    sol.advance(end).unwrap();
    (
        sol.counters.steps,
        sol.counters.newton_iters,
        sol.counters.halvings,
    )
}

/// AC.0's decision rule 3, measured (rung AC.4's record): each case with a turn or a joint of
/// more than one coordinate run to its end with `J_l` and with the identity in its place, the
/// Newton iterations a step printed.  The conical pendulum is run with its ball's damping set
/// on the model (its scene's 0.01 N m s, which the reader does not read) and without it (its
/// bob swinging about the cone the whole run).  Held: `J_l`'s count is not over the identity's
/// by more than the rule's 1 %.
#[test]
fn jl_against_the_identity_in_newton_on_the_ladders_cases() {
    let cases = [
        ("conical_pendulum", cone_text(), 3.0, Some(CONE_DAMPING)),
        ("conical_pendulum (undamped)", cone_text(), 3.0, None),
        ("gimbal", ladder_text("gimbal"), 2.0, None),
        ("dropped_part", ladder_text("dropped_part"), 0.15, None),
    ];
    for (name, text, end, damping) in &cases {
        let (s, jl, hj) = iterations(text, TurnJac::Jl, *end, *damping);
        let (si, id, hi) = iterations(text, TurnJac::Identity, *end, *damping);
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

/// The conical pendulum with its ball's damping set on the model (rung AC.4: the reader does not
/// read the scene's `tendons.joints[].damping`, so the case is on `RED`; here the step's own
/// arithmetic is run with it), at its step h, h / 2 and h / 4: the bob's cone angle and its
/// rate about the vertical at the run's end against AC.0's closed form, cos th* = g / (w^2 L)
/// and w.  Backward Euler's steady turn is not the cone itself: a step's momentum difference
/// is the chord of the bob's turn `w h`, not its tangent, which drags the bob by a share `w h /
/// 2` of its centripetal force, held by the damper at a lag, so both errors are first order in
/// h (measured: -2.726e-3, -1.364e-3, -6.823e-4 rad and -3.379e-2, -1.699e-2, -8.518e-3
/// rad/s).  Held: each error's ratio from step to step within 10 % of 2, the case's answer the
/// closed form's as h goes to zero; the Static tier the case is written for (at `newton_tol`)
/// cannot hold it at any step a run takes (the report's question).
#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "the derivation's symbols (h, l, w, th) as AC.0 names them"
)]
fn the_conical_pendulum_with_its_damping_set_on_the_model_converges_to_the_cone() {
    let sc = involve_scene::Scene::parse(&cone_text(), None).unwrap();
    let h0 = sc.tendons.as_ref().unwrap().settings.step.unwrap();
    // cos th* = g / (w^2 L): w the spindle's table's rate (45 rad in 3 s), L the bob's com's
    // distance from its point (0.1 m), g the scene's
    let w0 = 45.0 / 3.0;
    let l = 0.1;
    let star = (9.81_f64 / (w0 * w0 * l)).acos();
    let mut errs = Vec::new();
    for k in 0..3 {
        let h = h0 / f64::from(1 << k);
        let mut sol = Solver::new(Model::new(&sc, Some(h)).unwrap()).unwrap();
        sol.model.turn_damping = vec![(bob_turn(&sol), CONE_DAMPING)];
        sol.advance(3.0).unwrap();
        let bob = sol
            .model
            .bodies
            .iter()
            .position(|b| b.name == "Bob")
            .unwrap();
        let f = sol.traj_frame();
        let r = involve_geom::pose::quat_mat(f.q_body[bob]);
        let rod = involve_geom::num::matvec(&r, sol.model.bodies[bob].com);
        let th = (-rod[2] / norm(rod)).clamp(-1.0, 1.0).acos();
        let w = f.w_body[bob][2];
        println!(
            "h {h:e}: th {th:.12} against th* {star:.12} ({:+.3e}), rate {w:.12} against {w0} \
             ({:+.3e}); {} steps, {} Newton, {} halved",
            th - star,
            w - w0,
            sol.counters.steps,
            sol.counters.newton_iters,
            sol.counters.halvings
        );
        errs.push([th - star, w - w0]);
    }
    for (k, pair) in errs.windows(2).enumerate() {
        for (q, (a, b)) in pair[0].iter().zip(&pair[1]).enumerate() {
            let ratio = a / b;
            assert!(
                (ratio - 2.0).abs() <= 0.2,
                "quantity {q}: the error's ratio {ratio} at h / {}",
                1 << k
            );
        }
    }
}
