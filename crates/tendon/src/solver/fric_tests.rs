//! Rung AC.6's tests of the friction on the joints of more than one coordinate (1.19.0's
//! boundary, "friction on these joints where the normal force is known"; the owner's ruling
//! 2 (a), AC.0's derivation section 9): a cylindrical joint's slide row on its travel and
//! hinge row on its turn, a universal's hinge row on each axis, a ball's moment bound on its
//! reaction on each of its three coordinates (`model::multi_fric`), each row's bound read
//! after a step from the joint's reaction and held to the value written from the scene's
//! constants; a weighted shaft on a cylindrical joint held by its friction, then slipping past
//! `mu m g`, its rate against the closed form and its friction's work booked as `slide`; a
//! ball and a universal held under their threshold and turning past it; and each refusal by
//! name.

#![expect(
    clippy::many_single_char_names,
    reason = "the derivation's symbols: m a mass, g gravity, k a rate, h a step, t a time"
)]

use super::Solver;
use crate::model::Model;

/// Gravity's size in every scene here (m/s^2).
const G: f64 = 9.81;

/// A tendon scene with gravity `-G` along z, a slack tie between two fixed bodies (a tendon
/// scene needed a cord before 2.0.0, rung AN.4), the body `b`, the joints' entries `joints`
/// and the scenario's `loads`, for `duration` s at the step `h`.
fn scene(b: &str, joints: &str, loads: &str, duration: f64, h: f64) -> String {
    scene_down(b, joints, loads, duration, h, [0.0, 0.0, -1.0])
}

/// [`scene`] with gravity `G` along the unit vector `down`.
fn scene_down(b: &str, joints: &str, loads: &str, duration: f64, h: f64, down: [f64; 3]) -> String {
    let [gx, gy, gz] = down.map(|x| G * x);
    format!(
        r#"{{"involve_scene": 15,
         "bodies": [{{"name": "Frame", "kind": "fixed"}},
                    {{"name": "Anchor", "kind": "fixed", "position": [0, 0.5, 0]}},
                    {b}],
         "scenario": {{"gravity": [{gx}, {gy}, {gz}], "duration": {duration}, "output_rate": 100,
                       "loads": [{loads}]}},
         "solver": {{"mode": "tendon"}},
         "tendons": {{"cables": [
           {{"name": "tie", "EA": 2000, "diameter": 0.001, "slack": 0.05,
             "nodes": [{{"type": "end", "body": "Frame", "point": [0, 0, 0.9]}},
                       {{"type": "end", "body": "Anchor", "point": [0, 0, 0.9]}}]}}],
           "joints": [{joints}],
           "settings": {{"step": {h}}}}}}}"#
    )
}

/// The solver of a scene, or the words that refused it (the reader's, the validator's or the
/// model's).
fn built(text: &str) -> Result<Solver, String> {
    let sc = involve_scene::Scene::parse(text, None).map_err(|e| e.to_string())?;
    sc.validate().map_err(|e| e.to_string())?;
    let md = Model::new(&sc, None).map_err(|e| e.to_string())?;
    Solver::new(md).map_err(|e| e.to_string())
}

/// [`built`], which must build.
fn solver(text: &str) -> Solver {
    built(text).unwrap_or_else(|e| panic!("{e}"))
}

/// The solver stepped `n` steps of `h` from its time `t0`, each ending at `t0 + (i + 1) h` on
/// the clock.
fn stepped(mut sol: Solver, h: f64, n: usize) -> Solver {
    let t0 = sol.t;
    for i in 0..n {
        #[expect(clippy::cast_precision_loss, reason = "a step count under 2^52")]
        let t1 = t0 + (i + 1) as f64 * h;
        sol.step(h, t1, 0)
            .unwrap_or_else(|e| panic!("step {i} to {t1}: {e}"));
    }
    sol
}

/// The bodies' mass and inertia every test here gives `B` (kg, kg m^2): an inertia about its
/// com of three equal moments, so a turn's inertia about the joint is `I + m L^2` on any axis
/// across the arm.
const M: f64 = 0.2;
const I_C: f64 = 1e-4;

/// The rows' friction coefficient, pin radius, thrust bearing radius and drag (N m).
const MU: f64 = 0.3;
const PIN_R: f64 = 0.005;
const THRUST_R: f64 = 0.008;
const DRAG: f64 = 0.002;

/// `B`'s mass and inertia fields.
fn mass_fields(com: [f64; 3]) -> String {
    format!(
        r#""mass": {M}, "com": [{}, {}, {}],
           "inertia": [[{I_C}, 0, 0], [0, {I_C}, 0], [0, 0, {I_C}]]"#,
        com[0], com[1], com[2]
    )
}

/// Each row's bound after one step from rest, by row: the solver's own `nf` at the step it
/// accepted, which read the lay's statics (the reaction at rest is the weight, `m g` up).
fn bounds_after_one_step(text: &str) -> (Solver, Vec<f64>) {
    let h = 1e-3;
    let sol = stepped(solver(text), h, 1);
    let nf = sol.last.nf.clone();
    (sol, nf)
}

/// A bound test's case: its kind, `B`'s body, its joint's entry, gravity's direction, and
/// each row's coordinate with its derived bound.
type Case = (&'static str, String, String, [f64; 3], Vec<(usize, f64)>);

/// Rung AC.6's first pass-line item: each row's bound derived from its scene's constants.
///
/// - A ball on the world hanging still under gravity along (-0.6, 0, -0.8) (its com straight
///   down from its point along it), its reaction the weight, `|F| = m g`: each of its three
///   rows `drag + mu pin_radius m g`, the whole force bearing, not its part across the
///   ball's first axis (x), 0.8 of it, which a hinge's reading would give.
/// - A cylindrical joint on a level axis, its com on the axis: the reaction across the axis
///   `m g` and none along it, so its turn's row `mu (pin_radius m g + radius 0)` and its
///   travel's `mu m g`.
/// - A universal on `axis_a` = (0, 0.6, 0.8) and `axis_b` = x, hanging still: the reaction
///   `m g` up, across `a` its 0.6 share and along it its 0.8, across `b` all of it: row `a`
///   `drag + mu (pin_radius 0.6 m g + radius 0.8 m g)` and row `b` `drag + mu pin_radius m
///   g`.
///
/// Each within 1e-9 of its size (the reaction's statics are a sum of a few products), each row
/// on its own coordinate, named `B:<coordinate>|` in the meta.
#[test]
fn each_rows_bound_is_derived_from_its_scenes_constants() {
    let mg = M * G;
    let cases: [Case; 3] = [
        (
            "ball",
            format!(
                r#"{{"name": "B", "kind": "ball", "point": [0, 0, 0], {}}}"#,
                mass_fields([-0.06, 0.0, -0.08])
            ),
            format!(r#"{{"body": "B", "mu": {MU}, "pin_radius": {PIN_R}, "drag": {DRAG}}}"#),
            [-0.6, 0.0, -0.8],
            (0..3).map(|k| (k, DRAG + MU * PIN_R * mg)).collect(),
        ),
        (
            "cylindrical",
            format!(
                r#"{{"name": "B", "kind": "cylindrical", "axis": [1, 0, 0], {}}}"#,
                mass_fields([0.0; 3])
            ),
            format!(r#"{{"body": "B", "mu": {MU}, "pin_radius": {PIN_R}, "radius": {THRUST_R}}}"#),
            [0.0, 0.0, -1.0],
            vec![(0, MU * PIN_R * mg), (1, MU * mg)],
        ),
        (
            "universal",
            format!(
                r#"{{"name": "B", "kind": "universal", "point": [0, 0, 0],
                    "axis_a": [0, 0.6, 0.8], "axis_b": [1, 0, 0], {}}}"#,
                mass_fields([0.0, 0.0, -0.1])
            ),
            format!(
                r#"{{"body": "B", "mu": {MU}, "pin_radius": {PIN_R}, "radius": {THRUST_R},
                    "drag": {DRAG}}}"#
            ),
            [0.0, 0.0, -1.0],
            vec![
                (0, DRAG + MU * (PIN_R * 0.6 * mg + THRUST_R * 0.8 * mg)),
                (1, DRAG + MU * PIN_R * mg),
            ],
        ),
    ];
    for (kind, body, joints, down, want) in cases {
        let (sol, nf) = bounds_after_one_step(&scene_down(&body, &joints, "", 0.01, 1e-3, down));
        let md = &sol.model;
        let b = md.bodies.iter().find(|b| b.name == "B").unwrap();
        assert_eq!(md.fric.len(), want.len(), "{kind}: one row a coordinate");
        let names = crate::run::meta_friction_names(md);
        for ((fr, (k, bound)), got) in md.fric.iter().zip(&want).zip(&nf) {
            assert_eq!(fr.coord, Some(*k), "{kind}: the row's coordinate");
            assert_eq!(fr.col(b), b.frame.coords.start + k, "{kind}: its column");
            let gap = (got - bound).abs() / bound;
            println!("{kind} row {k}: bound {got:.12e} N (m), derived {bound:.12e}, gap {gap:.1e}");
            assert!(gap <= 1e-9, "{kind} row {k}: {got} against {bound}");
        }
        let coords = b.frame.joint.coord_names();
        let want_names: Vec<String> = want
            .iter()
            .map(|(k, _)| format!("B:{}|", coords[*k]))
            .collect();
        assert_eq!(names, want_names, "{kind}: meta.friction");
        // at rest under its bound it is still: the step moved nothing
        let moved = sol
            .q
            .iter()
            .chain(&sol.v)
            .fold(0.0_f64, |a, x| a.max(x.abs()));
        assert!(moved <= 1e-12, "{kind}: moved {moved:e} at rest");
    }
}

/// Rung AC.6's second pass-line item: a weighted shaft on a level cylindrical joint, pulled
/// along its axis by a load rising at k N/s, is held by its slide row while the pull is under
/// `mu m g` (its reaction across the axis, the weight) and slides past it: from
/// `t* = mu m g / k` its rate is `k (t - t*)^2 / (2 m)`.  At the end, `T` = 1.2 s, the rate
/// is held to that within `k (T - t*) h / m` (one step of the pull's rise over the slide's
/// time, backward Euler's first-order lag) at h = 1 ms; at `t*` less two steps the shaft has
/// not moved (its travel under 1e-12 m).  Its friction's work is booked as `slide`: the
/// record's `slide` is `mu m g` times the travel (the bound is constant, the slide one way),
/// and the balance stays within the step's share of the work put in.
#[test]
fn a_weighted_shaft_holds_then_slips_past_mu_m_g() {
    let (m, k, h, t_end) = (0.5_f64, 2.0_f64, 1e-3_f64, 1.2_f64);
    let t_star = MU * m * G / k;
    let body = format!(
        r#"{{"name": "B", "kind": "cylindrical", "axis": [1, 0, 0], "mass": {m},
            "com": [0, 0, 0], "inertia": [[1e-4, 0, 0], [0, 1e-4, 0], [0, 0, 1e-4]]}}"#
    );
    let joints = format!(r#"{{"body": "B", "mu": {MU}, "pin_radius": {PIN_R}}}"#);
    // the pull: along the axis through the com, k t
    let loads = format!(
        r#"{{"body": "B", "point": [0, 0, 0], "force": [[0, 0, 0, 0], [2, {}, 0, 0]]}}"#,
        2.0 * k
    );
    let text = scene(&body, &joints, &loads, t_end, h);
    let sol = solver(&text);
    let travel = sol
        .model
        .bodies
        .iter()
        .find(|b| b.name == "B")
        .unwrap()
        .frame
        .coords
        .start
        + 1;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a positive step count"
    )]
    let n_hold = ((t_star / h).floor() as usize).saturating_sub(2);
    let sol = stepped(sol, h, n_hold);
    let held = sol.q[travel].abs().max(sol.v[travel].abs());
    println!(
        "at t = {:.3} s (t* = {t_star:.5} s): travel {:.3e} m, rate {:.3e} m/s",
        sol.t, sol.q[travel], sol.v[travel]
    );
    assert!(held <= 1e-12, "the shaft moved before t*: {held:e}");
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a positive step count"
    )]
    let n_end = (t_end / h).round() as usize;
    let sol = stepped(sol, h, n_end - n_hold);
    let t = sol.t;
    let want = k * (t - t_star).powi(2) / (2.0 * m);
    let tol = k * (t - t_star) * h / m;
    let got = sol.v[travel];
    println!(
        "at t = {t:.3} s: rate {got:.6e} m/s, closed form {want:.6e}, gap {:.3e} (tolerance {tol:.3e})",
        (got - want).abs()
    );
    assert!(
        (got - want).abs() <= tol,
        "rate {got} against {want} +- {tol}"
    );
    // the turn's row held it: no torque about the axis
    assert!(
        sol.q[travel - 1].abs() <= 1e-12,
        "the shaft turned: {}",
        sol.q[travel - 1]
    );
    let e = sol.energy();
    let x = sol.q[travel];
    let slide = MU * m * G * x;
    println!(
        "energy: in {:.6e} J, slide {:.6e} J (mu m g x = {slide:.6e}), kinetic {:.6e} J, balance {:.3e} J",
        e[0], e[3], e[4], e[7]
    );
    assert!(
        (e[3] - slide).abs() <= 1e-9 * slide,
        "slide {} against mu m g x {slide}",
        e[3]
    );
    assert!(
        e[7].abs() <= e[0] * h / (t - t_star),
        "balance {} of {}",
        e[7],
        e[0]
    );
}

/// A ball and a universal hanging off true, the weight's moment `m g L sin(th0)` about one
/// row's axis (x), the bound there `B = mu pin_radius m g` (the reaction at rest the weight):
/// held while `L sin(th0)` is under `mu pin_radius`, at 0.9 of it, and turning past it, at
/// 1.1, from rest, over `T` = 0.1 s.  Turning by phi toward hanging, its moment falls by
/// `K phi`, `K = m g L cos(th0)`, so with the excess `E = 0.1 B` it moves as
/// `phi = (E / K) (1 - cos(w t))`, `w^2 = K / I`, I its inertia about x through its point
/// (`I_C + m L^2`): its rate at T is `(E / K) w sin(w T)`, held within `w^2 h T`, twice
/// backward Euler's damping of an oscillation over T (its amplitude falls by `w^2 h t / 2`).
/// Its friction's work is booked as `slide`, positive, and the balance stays within
/// `w h` of the work put in (backward Euler's loss, a share `w h` a radian of the swing).
#[test]
fn a_ball_and_a_universal_hold_under_mu_r_m_g_and_turn_past_it() {
    let (h, n) = (1e-3, 100);
    let arm = 0.1_f64;
    for kind in ["ball", "universal"] {
        for share in [0.9, 1.1] {
            // L sin(th) = share mu pin_radius, the com in the y-z plane: its moment about x
            let s = share * MU * PIN_R / arm;
            let com = [0.0, arm * s, -arm * (1.0 - s * s).sqrt()];
            let body = if kind == "ball" {
                format!(
                    r#"{{"name": "B", "kind": "ball", "point": [0, 0, 0], {}}}"#,
                    mass_fields(com)
                )
            } else {
                format!(
                    r#"{{"name": "B", "kind": "universal", "point": [0, 0, 0], "axis_a": [1, 0, 0],
                        "axis_b": [0, 1, 0], {}}}"#,
                    mass_fields(com)
                )
            };
            let joints = format!(r#"{{"body": "B", "mu": {MU}, "pin_radius": {PIN_R}}}"#);
            let sol = stepped(solver(&scene(&body, &joints, "", 0.2, h)), h, n);
            let rate = sol.v.iter().fold(0.0_f64, |a, x| a.max(x.abs()));
            let e = sol.energy();
            println!(
                "{kind} at {share} of its bound: largest rate {rate:.3e} rad/s, slide {:.3e} J, kinetic {:.3e} J, balance {:.3e} J",
                e[3], e[4], e[7]
            );
            if share < 1.0 {
                assert!(rate <= 1e-12, "{kind} at {share}: turned at {rate:e}");
            } else {
                #[expect(clippy::cast_precision_loss, reason = "a step count under 2^52")]
                let t = n as f64 * h;
                let excess = (share - 1.0) * MU * PIN_R * M * G;
                let k = M * G * arm * (1.0 - s * s).sqrt();
                let w = (k / (I_C + M * arm * arm)).sqrt();
                let want = excess / k * w * (w * t).sin();
                let tol = w * w * h * t * want;
                println!(
                    "{kind}: rate {rate:.6e} rad/s against (E / K) w sin(w T) = {want:.6e}, gap \
                     {:.3e} (tolerance {tol:.3e})",
                    (rate - want).abs()
                );
                assert!(
                    (rate - want).abs() <= tol,
                    "{kind} at {share}: rate {rate} against {want} +- {tol}"
                );
                assert!(e[3] > 0.0, "{kind}: its friction's work booked as slide");
                assert!(
                    e[7].abs() <= e[0] * w * h,
                    "{kind}: balance {} of {} put in",
                    e[7],
                    e[0]
                );
            }
        }
    }
}

/// Each refusal of friction on these joints names its field, its body and its kind (rung
/// AC.6; `model::multi_fric`): a ball's `radius` (no axis for a thrust bearing), a ball's `mu`
/// without its `pin_radius`, a cylindrical's `drag` (N on one row, N m on the other), a
/// universal's `mu` with neither radius, every friction field on a free body (no joint), a
/// `noback` on a ball (a motor-driven hinge's), and a `parent` other than the body's own.
#[test]
fn friction_these_joints_cannot_take_is_refused_by_name() {
    let ball = format!(
        r#"{{"name": "B", "kind": "ball", "point": [0, 0, 0], {}}}"#,
        mass_fields([0.0, 0.0, -0.1])
    );
    let cyl = format!(
        r#"{{"name": "B", "kind": "cylindrical", "axis": [1, 0, 0], {}}}"#,
        mass_fields([0.0; 3])
    );
    let uni = format!(
        r#"{{"name": "B", "kind": "universal", "point": [0, 0, 0], "axis_a": [1, 0, 0],
            "axis_b": [0, 1, 0], {}}}"#,
        mass_fields([0.0, 0.0, -0.1])
    );
    let free = format!(
        r#"{{"name": "B", "kind": "free", {}}}"#,
        mass_fields([0.0; 3])
    );
    for (body, joint, words) in [
        (
            &ball,
            r#"{"body": "B", "mu": 0.3, "pin_radius": 0.005, "radius": 0.01}"#,
            &[
                "tendons.joints[0](B).radius: expected no radius on a ball joint",
                "found radius on body B, a ball joint",
            ][..],
        ),
        (
            &ball,
            r#"{"body": "B", "mu": 0.3}"#,
            &[
                "tendons.joints[0](B).mu: expected a ball joint's mu beside the radius it acts at (its pin_radius, the ball's)",
            ][..],
        ),
        (
            &cyl,
            r#"{"body": "B", "mu": 0.3, "drag": 0.01}"#,
            &[
                "tendons.joints[0](B).drag: expected no drag on a cylindrical joint",
                "found drag on body B, a cylindrical joint",
            ][..],
        ),
        (
            &uni,
            r#"{"body": "B", "mu": 0.3}"#,
            &[
                "tendons.joints[0](B).mu: expected a universal joint's mu beside the radius it acts at (a pin_radius or a thrust bearing's radius)",
            ][..],
        ),
        (
            &free,
            r#"{"body": "B", "drag": 0.01}"#,
            &[
                "tendons.joints[0](B).drag: expected no friction on a free body (it has no joint: its 6 coordinates",
            ][..],
        ),
        (
            &free,
            r#"{"body": "B", "mu": 0.3}"#,
            &["tendons.joints[0](B).mu: expected no friction on a free body"][..],
        ),
        (
            &ball,
            r#"{"body": "B", "noback": true}"#,
            &["tendons.joints[0](B).noback: expected no noback on a ball joint"][..],
        ),
        (
            &ball,
            r#"{"body": "B", "parent": "Anchor", "mu": 0.3, "pin_radius": 0.005}"#,
            &[
                "tendons.joints[0](B).parent: expected the body's own bodies[].parent (none: it is on the world) or none",
                "found Anchor on body B, a ball joint",
            ][..],
        ),
    ] {
        let text = scene(body, joint, "", 0.01, 1e-3);
        let Err(msg) = built(&text) else {
            panic!("{joint}: built");
        };
        for w in words {
            assert!(
                msg.contains(w),
                "{joint}: the refusal does not say {w:?}: {msg}"
            );
        }
    }
}

/// The one-coordinate rows are as they were (rung AC.6's decision rule 1): a hinge's and a
/// slide's rows carry no coordinate, are on their body's `dof`, and keep their meta names.
#[test]
fn a_body_of_one_coordinates_rows_are_as_before() {
    let body = format!(
        r#"{{"name": "B", "kind": "hinge", "axis": [1, 0, 0], {}}}"#,
        mass_fields([0.0, 0.0, -0.1])
    );
    let joints = format!(r#"{{"body": "B", "mu": {MU}, "pin_radius": {PIN_R}}}"#);
    let sol = solver(&scene(&body, &joints, "", 0.01, 1e-3));
    let md = &sol.model;
    let [fr] = md.fric.as_slice() else {
        panic!("one row")
    };
    let b = &md.bodies[fr.body];
    assert!(fr.coord.is_none() && Some(fr.col(b)) == b.dof() && !fr.slides(b));
    assert_eq!(crate::run::meta_friction_names(md), vec!["B|".to_string()]);
}
