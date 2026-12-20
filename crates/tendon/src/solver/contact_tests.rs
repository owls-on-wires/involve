//! Rung Y.3's tests of the contacts' normal row (1.15.0; Y.0's derivation,
//! sections 3 and 5): each pair's gap at its scene's pose and moved, against
//! a closed form computed from the scene's constants; each pair's gap row
//! (Danskin's) against the gap's central difference, on bodies on the world
//! and in a chain; and a point on a face with `mu` 0 against the same scene's
//! stop, frame by frame.

#![expect(
    clippy::many_single_char_names,
    reason = "the derivation's symbols (a, n, p, q, g, j, c) as Y.0 names them"
)]
#![expect(
    clippy::float_cmp,
    reason = "a normal that is a face's own, exactly, is compared to the bit"
)]

use involve_geom::num::{V3, cross, dot, sub};

use super::{ContactEval, STRICT_LAG, STRICT_STOP, Solver};
use crate::Error;
use crate::model::Model;

/// A tendon scene around `bodies` and `scenario` (its `contacts`, `stops`,
/// `loads`), with the one cable every tendon scene needed before 2.0.0 (rung
/// AN.4), slack between two fixed points far from everything.
fn scene(bodies: &str, scenario: &str, drives: &str) -> involve_scene::Scene {
    let text = format!(
        r#"{{"involve_scene": 11, "mesh_deflection": 1e-6,
         "bodies": [{{"name": "Frame", "kind": "fixed"}},
                    {{"name": "Anchor", "kind": "fixed", "position": [0, 0.5, 0]}},
                    {bodies}],
         "drives": [{drives}],
         "scenario": {{"gravity": [0, 0, 0], "duration": 0.1, "output_rate": 1000, {scenario}}},
         "solver": {{"mode": "tendon"}},
         "tendons": {{"cables": [
           {{"name": "tie", "EA": 2000, "diameter": 0.001, "slack": 0.05,
             "nodes": [{{"type": "end", "body": "Frame", "point": [0, 0, 0.3]}},
                       {{"type": "end", "body": "Anchor", "point": [0, 0, 0.3]}}]}}],
           "settings": {{"step": 0.0001}}}}}}"#
    );
    let s = involve_scene::Scene::parse(&text, None).unwrap();
    s.validate().unwrap();
    s
}

fn solver(sc: &involve_scene::Scene) -> Solver {
    Solver::new(Model::new(sc, None).unwrap()).unwrap()
}

/// The contacts at the coordinates q.
fn at(sol: &Solver, q: &[f64]) -> Vec<ContactEval> {
    let joints = sol.model.tree.at(q);
    sol.contact_evals(&joints)
}

/// Contact 0's gap row against its central difference at q, each
/// coordinate stepped by `d` (m or rad): the difference's truncation is
/// `d^2 g''' / 6`, and its rounding `ulp(g) / d`, both under `1e-7` of a
/// row entry of order one at the scenes' millimetre scale.
fn central(sol: &Solver, q: &[f64], d: f64) -> (Vec<f64>, Vec<f64>) {
    let j = at(sol, q)[0].j.clone();
    let fd = (0..q.len())
        .map(|i| {
            let (mut qp, mut qm) = (q.to_vec(), q.to_vec());
            qp[i] += d;
            qm[i] -= d;
            (at(sol, &qp)[0].gap.g - at(sol, &qm)[0].gap.g) / (2.0 * d)
        })
        .collect();
    (j, fd)
}

fn close(a: &[f64], b: &[f64], tol: f64) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() <= tol)
}

// The latch's (Y.0 5.1): the hook a hinge about -y through the origin, its tooth a face through
// TOOTH with normal -x; the bar a slide along x, its nose a face's point at NOSE in its frame,
// placed so the nose touches the tooth at the pose.
const TOOTH: V3 = [0.01, 0.0, 0.002];
const NOSE: V3 = [0.002, 0.0, 0.0];
const HOOK_AXIS: V3 = [0.0, -1.0, 0.0];

fn latch(contacts: &str, stops: &str, loads: &str, back: f64) -> involve_scene::Scene {
    let bar_at = sub(sub(TOOTH, NOSE), [back, 0.0, 0.0]);
    scene(
        &format!(
            r#"{{"name": "Hook", "kind": "hinge", "axis": {HOOK_AXIS:?}, "mass": 0.02,
                 "inertia": [[1e-6, 0, 0], [0, 1e-6, 0], [0, 0, 1e-6]],
                 "guides": [{{"kind": "face", "name": "tooth", "point": {TOOTH:?},
                              "normal": [-1, 0, 0], "u": [0, 0, 1], "u0": -0.002, "u1": 0.002,
                              "v0": -0.003, "v1": 0.003}},
                            {{"kind": "face", "name": "under", "point": [0.005, 0, -0.003],
                              "normal": [0, 0, -1], "u": [1, 0, 0], "u0": -0.002, "u1": 0.002,
                              "v0": -0.003, "v1": 0.003}}]}},
               {{"name": "Seat", "kind": "fixed",
                 "guides": [{{"kind": "face", "name": "seat", "point": [0.005, 0, -0.003],
                              "normal": [0, 0, 1], "u": [1, 0, 0], "u0": -0.002, "u1": 0.002,
                              "v0": -0.003, "v1": 0.003}}]}},
               {{"name": "Bar", "kind": "slide", "axis": [1, 0, 0], "mass": 0.1,
                 "position": {bar_at:?},
                 "guides": [{{"kind": "face", "name": "nose", "point": {NOSE:?},
                              "normal": [1, 0, 0], "u": [0, 0, 1], "u0": -0.001, "u1": 0.001,
                              "v0": -0.001, "v1": 0.001}}]}}"#
        ),
        &format!(r#""contacts": [{contacts}], "stops": [{stops}], "loads": [{loads}]"#),
        "",
    )
}

const NOSE_ON_TOOTH: &str = r#"{"name": "nose_on_tooth", "body_a": "Bar", "guide_a": "nose",
    "body_b": "Hook", "guide_b": "tooth", "mu": 0}"#;

/// A point on a face (Y.0 5.1's worked number): touching at the pose, nu =
/// the tooth's normal, the row `(hook: -nu . (axis x p), bar: nu . x)`
/// (Y.0's (-0.002, -1)), each from the scene's constants; moved (the hook
/// 0.05 rad, the bar -0.3 mm), the gap the plane's height of the nose, the
/// row its central difference.
#[test]
fn a_point_on_a_faces_gap_and_row_are_its_closed_form_and_central_difference() {
    let sol = solver(&latch(NOSE_ON_TOOTH, "", "", 0.0));
    let nq = sol.model.nq();
    let (hook, bar) = (
        sol.model.bodies[2].dof().unwrap(),
        sol.model.bodies[4].dof().unwrap(),
    );
    let c = &at(&sol, &vec![0.0; nq])[0];
    let nu = [-1.0, 0.0, 0.0];
    assert!(
        c.gap.inside && c.gap.g.abs() <= 0.0 && c.gap.nu == nu,
        "{c:?}"
    );
    let mut want = vec![0.0; nq];
    want[hook] = -dot(nu, cross(HOOK_AXIS, TOOTH));
    want[bar] = dot(nu, [1.0, 0.0, 0.0]);
    assert!(close(&c.j, &want, 1e-18), "{:?} against {want:?}", c.j);
    let mut q = vec![0.0; nq];
    q[hook] = 0.05;
    q[bar] = -0.3e-3;
    let c = &at(&sol, &q)[0];
    // the tooth's plane at q: turned th about -y (x' = x cos + ... as the right-hand rule gives)
    let (s, co) = (0.05f64.sin(), 0.05f64.cos());
    let turn = |p: V3| [p[0] * co - p[2] * s, p[1], p[0] * s + p[2] * co];
    let (o, n) = (turn(TOOTH), turn(nu));
    let x = [TOOTH[0] - 0.3e-3, TOOTH[1], TOOTH[2]];
    assert!((c.gap.g - dot(n, sub(x, o))).abs() <= 1e-18, "{c:?}");
    let (j, fd) = central(&sol, &q, 1e-7);
    assert!(close(&j, &fd, 1e-8), "{j:?} against {fd:?}");
}

/// A cylinder on a face (Y.0 5.2's worked number): the lever's tip, a
/// cylinder of `TIP_R` about y at `TIP`, on the block's top (normal z, through
/// the tip's lowest line): touching, its row `(lever: z . (axis x p),
/// block: 0)` (Y.0's (0.06, 0)); turned 0.2 rad and the block moved 10 mm,
/// the gap the tip centre's height less r and the row its central
/// difference.  And the same pair in a chain: the lever a hinge carried by a
/// slide along z, its row through both coordinates.
#[test]
fn a_cylinder_on_a_faces_gap_and_row_are_its_closed_form_and_central_difference() {
    const TIP: V3 = [0.06, 0.0, 0.004];
    const TIP_R: f64 = 0.004;
    let axis: V3 = [0.0, -1.0, 0.0];
    let bodies = |parent: &str| {
        format!(
            r#"{{"name": "Carrier", "kind": "slide", "axis": [0, 0, 1], "mass": 0.3}},
               {{"name": "Lever", "kind": "hinge", "axis": {axis:?}, "mass": 0.1{parent},
                 "inertia": [[1e-5, 0, 0], [0, 1e-4, 0], [0, 0, 1e-4]],
                 "guides": [{{"kind": "cylinder", "name": "tip", "point": {TIP:?},
                              "axis": [0, 1, 0], "radius": {TIP_R}, "z0": -0.005, "z1": 0.005}}]}},
               {{"name": "Block", "kind": "slide", "axis": [1, 0, 0], "mass": 0.2,
                 "position": [{}, 0, 0],
                 "guides": [{{"kind": "face", "name": "top", "normal": [0, 0, 1],
                              "u": [1, 0, 0], "u0": -0.05, "u1": 0.05,
                              "v0": -0.05, "v1": 0.05}}]}}"#,
            TIP[0]
        )
    };
    let contact = r#""contacts": [{"name": "tip_on_block", "body_a": "Lever", "guide_a": "tip",
        "body_b": "Block", "guide_b": "top"}]"#;
    for parent in ["", r#", "parent": "Carrier""#] {
        let sol = solver(&scene(&bodies(parent), contact, ""));
        let nq = sol.model.nq();
        let dof = |b: usize| sol.model.bodies[b].dof().unwrap();
        let (carrier, lever, block) = (dof(2), dof(3), dof(4));
        let c = &at(&sol, &vec![0.0; nq])[0];
        assert!(c.gap.inside && c.gap.g.abs() <= 1e-18, "{c:?}");
        let p = [TIP[0], 0.0, TIP[2] - TIP_R];
        assert!(
            dot(sub(c.gap.p, p), sub(c.gap.p, p)) <= 1e-36,
            "{:?}",
            c.gap.p
        );
        let mut want = vec![0.0; nq];
        want[lever] = dot([0.0, 0.0, 1.0], cross(axis, p));
        if !parent.is_empty() {
            // the carrier lifts the lever with it: its column the normal's z, 1
            want[carrier] = 1.0;
        }
        assert!(
            close(&c.j, &want, 1e-17),
            "{parent}: {:?} against {want:?}",
            c.j
        );
        let mut q = vec![0.0; nq];
        q[lever] = 0.2;
        q[block] = 0.01;
        q[carrier] = 0.001;
        let c = &at(&sol, &q)[0];
        let (s, co) = (0.2f64.sin(), 0.2f64.cos());
        let lift = if parent.is_empty() { 0.0 } else { 0.001 };
        let centre_z = TIP[0] * s + TIP[2] * co + lift;
        assert!(
            (c.gap.g - (centre_z - TIP_R)).abs() <= 1e-17,
            "{parent}: {c:?}"
        );
        let (j, fd) = central(&sol, &q, 1e-7);
        assert!(close(&j, &fd, 1e-8), "{parent}: {j:?} against {fd:?}");
    }
}

/// A cylinder in a bore (Y.0 5.3's worked number): a shaft of r about z at
/// the origin, a hinge on its own axis, in the bore of R of a slide along x
/// whose centre is `-(R - r)` off: touching, nu = -x, the row `(shaft: 0,
/// bushing: 1)`; the bushing moved -0.2 mm, the gap `-0.2 mm`; and the row
/// its central difference off the axis of symmetry.
#[test]
fn a_cylinder_in_a_bores_gap_and_row_are_its_closed_form_and_central_difference() {
    const R_PIN: f64 = 0.0025;
    const R_BORE: f64 = 0.003;
    let sol = solver(&scene(
        &format!(
            r#"{{"name": "Shaft", "kind": "hinge", "axis": [0, 0, 1], "mass": 0.01,
                 "inertia": [[1e-7, 0, 0], [0, 1e-7, 0], [0, 0, 1e-7]],
                 "guides": [{{"kind": "cylinder", "name": "journal", "axis": [0, 0, 1],
                              "radius": {R_PIN}, "z0": -0.003, "z1": 0.003}}]}},
               {{"name": "Bushing", "kind": "slide", "axis": [1, 0, 0], "mass": 0.02,
                 "position": [{}, 0, 0],
                 "guides": [{{"kind": "bore", "name": "bearing", "axis": [0, 0, 1],
                              "radius": {R_BORE}, "z0": -0.003, "z1": 0.003}}]}}"#,
            -(R_BORE - R_PIN)
        ),
        r#""contacts": [{"name": "journal_in_bearing", "body_a": "Shaft", "guide_a": "journal",
            "body_b": "Bushing", "guide_b": "bearing", "mu": 0}]"#,
        "",
    ));
    let nq = sol.model.nq();
    let (shaft, bushing) = (
        sol.model.bodies[2].dof().unwrap(),
        sol.model.bodies[3].dof().unwrap(),
    );
    let c = &at(&sol, &vec![0.0; nq])[0];
    assert!(
        c.gap.g.abs() <= 1e-18 && c.gap.nu == [-1.0, 0.0, 0.0],
        "{c:?}"
    );
    let mut want = vec![0.0; nq];
    want[bushing] = 1.0;
    want[shaft] = 0.0;
    assert!(close(&c.j, &want, 1e-18), "{:?}", c.j);
    let mut q = vec![0.0; nq];
    q[bushing] = -0.2e-3;
    assert!((at(&sol, &q)[0].gap.g + 0.2e-3).abs() <= 1e-18);
    q[shaft] = 0.3;
    let (j, fd) = central(&sol, &q, 1e-7);
    assert!(close(&j, &fd, 1e-8), "{j:?} against {fd:?}");
}

/// An edge on a face (Y.0 5.4's worked number): the detent's nose, a torus
/// of RM and RHO about z on a slide along z, seated on the flank (normal at
/// 30 degrees from z, through the origin, on a slide along x) at the height
/// `(RM sin a + RHO) / cos a`: touching, the row `(plunger: n . z,
/// carriage: -n . x)`; moved, the gap against the closed form and the row
/// its central difference; and the tube's range clamped (its upper half
/// only) read against the range's end.
#[test]
fn an_edge_on_a_faces_gap_and_row_are_its_closed_form_and_central_difference() {
    const RM: f64 = 0.001;
    const RHO: f64 = 0.0015;
    let a = std::f64::consts::PI / 6.0;
    let n: V3 = [a.sin(), 0.0, a.cos()];
    let seat = (RM * a.sin() + RHO) / a.cos();
    let detent = |b: &str| {
        scene(
            &format!(
                r#"{{"name": "Plunger", "kind": "slide", "axis": [0, 0, 1], "mass": 0.005,
                     "position": [0, 0, {seat}],
                     "guides": [{{"kind": "edge", "name": "nose", "axis": [0, 0, 1],
                                  "radius_major": {RM}, "radius_minor": {RHO}{b}}}]}},
                   {{"name": "Carriage", "kind": "slide", "axis": [1, 0, 0], "mass": 0.05,
                     "guides": [{{"kind": "face", "name": "flank", "normal": {n:?},
                                  "u": [0, 1, 0], "u0": -0.005, "u1": 0.005,
                                  "v0": -0.005, "v1": 0.005}}]}}"#
            ),
            r#""contacts": [{"name": "nose_on_flank", "body_a": "Plunger", "guide_a": "nose",
                "body_b": "Carriage", "guide_b": "flank", "mu": 0}]"#,
            "",
        )
    };
    let sol = solver(&detent(""));
    let nq = sol.model.nq();
    let (plunger, carriage) = (
        sol.model.bodies[2].dof().unwrap(),
        sol.model.bodies[3].dof().unwrap(),
    );
    let c = &at(&sol, &vec![0.0; nq])[0];
    assert!(c.gap.inside && c.gap.g.abs() <= 1e-18, "{c:?}");
    let mut want = vec![0.0; nq];
    want[plunger] = n[2];
    want[carriage] = -n[0];
    assert!(close(&c.j, &want, 1e-15), "{:?} against {want:?}", c.j);
    let mut q = vec![0.0; nq];
    q[plunger] = 0.4e-3;
    q[carriage] = 0.2e-3;
    let g = at(&sol, &q)[0].gap.g;
    // the rim's lowest point along -n, then the tube's: the centre's height less RM sin a, RHO
    let centre: V3 = [-0.2e-3, 0.0, seat + 0.4e-3];
    assert!(
        (g - (dot(n, centre) - RM * a.sin() - RHO)).abs() <= 1e-18,
        "{g}"
    );
    let (j, fd) = central(&sol, &q, 1e-7);
    assert!(close(&j, &fd, 1e-8), "{j:?} against {fd:?}");
    // the tube's upper half only (b in [0, pi], from the outward radial toward +z): the point of
    // the range nearest the plane is its inward end (b = pi: the rim point less RHO toward the
    // axis), whose height over the plane is the rim point's less RHO times the radial's part
    let sol = solver(&detent(r#", "b0": 0, "b1": 3.141592653589793"#));
    let g = at(&sol, &vec![0.0; nq])[0].gap.g;
    let rim: V3 = [-RM, 0.0, seat];
    let ends = [
        dot(n, [rim[0] - RHO, 0.0, rim[2]]),
        dot(n, [rim[0] + RHO, 0.0, rim[2]]),
    ];
    assert!(
        (g - ends[0].min(ends[1])).abs() <= 1e-18,
        "{g} against {ends:?}"
    );
}

/// The point on the face with `mu` 0 against the same scene's stop (rung
/// Y.3's pass line; Y.0 section 3: the stop is the frictionless point on a
/// face, its twin): the latch's bar pulled onto the tooth from 0.1 mm off,
/// caught, the hook pressed onto its seat (a stop in both), then pulled
/// back off by the load's reversal, so that the pair closes, holds and
/// opens.  At every frame the coordinates, the rates and the force agree
/// within `newton_tol` (a force, N; the coordinates' and rates' bound the
/// drift it makes over the run, `newton_tol` T^2 / m and `newton_tol` T /
/// m, m the bar's mass); the frames where they agree to the byte are
/// counted and printed for the record.
#[test]
fn a_point_on_a_face_with_mu_0_is_the_stop() {
    let seat = r#"{"body_a": "Seat", "face_a": "seat", "body_b": "Hook", "face_b": "under"}"#;
    let twin = r#"{"body_a": "Hook", "face_a": "tooth", "body_b": "Bar", "face_b": "nose"}"#;
    let loads = r#"{"body": "Bar", "force": [[0, 20, 0, 0], [0.05, 20, 0, 0],
                                              [0.0501, -5, 0, 0], [0.1, -5, 0, 0]]}"#;
    // the bar 0.1 mm back from the tooth at the start, in both
    let with_contact = latch(NOSE_ON_TOOTH, seat, loads, 1e-4);
    let with_stop = latch("", &format!("{seat}, {twin}"), loads, 1e-4);
    let run = |mut sol: Solver, contact: bool| {
        let mut frames = Vec::new();
        for f in 1..=100 {
            let t = f64::from(f) / 1000.0;
            sol.advance_until(t, &mut |_: &Solver| None).unwrap();
            let force = if contact {
                sol.contact_force()[0]
            } else {
                sol.lam[1]
            };
            frames.push((sol.q.clone(), sol.v.clone(), force));
        }
        frames
    };
    let (a, b) = (
        run(solver(&with_contact), true),
        run(solver(&with_stop), false),
    );
    let tol = Model::new(&with_contact, None).unwrap().newton_tol;
    let (t, m) = (0.1, 0.1);
    let (mut same, mut held, mut most) = (0, 0, [0.0f64; 3]);
    for (fa, fb) in a.iter().zip(&b) {
        let dq =
            fa.0.iter()
                .zip(&fb.0)
                .map(|(x, y)| (x - y).abs())
                .fold(0.0, f64::max);
        let dv =
            fa.1.iter()
                .zip(&fb.1)
                .map(|(x, y)| (x - y).abs())
                .fold(0.0, f64::max);
        let df = (fa.2 - fb.2).abs();
        most = [most[0].max(dq), most[1].max(dv), most[2].max(df)];
        same += usize::from(fa == fb);
        held += usize::from(fa.2 > 0.0);
    }
    println!(
        "contact against stop: {same} of {} frames to the byte, the contact holding at {held}; \
         largest differences q {:.3e}, v {:.3e}, force {:.3e} N (newton_tol {tol:e})",
        a.len(),
        most[0],
        most[1],
        most[2]
    );
    assert!(
        held > 10 && held < a.len(),
        "the pair closes, holds and opens: {held}"
    );
    assert!(
        most[0] <= tol * t * t / m && most[1] <= tol * t / m && most[2] <= tol,
        "{most:?}"
    );
}

// Rung Y.4's tests of the contacts' friction rows (Y.0's section 6).

/// The lever's tip on the block (the lever cases' pair), turned by `turn`
/// rad about z with the whole scene: the lever a hinge about `-y`, its tip
/// a cylinder of `LEVER_R` about y at `(LEVER_X, 0, tip_z)`, on the top face
/// (normal z) of a block sliding along x through the tip's lowest line, so
/// the pair touches at the pose; `mu` on the contact.  At `turn` 0 its
/// first tangent is the tip's axis y, which moves nothing (the null row),
/// and its second `z x y = -x`; turned, the same, with every zero by
/// geometry now a roundoff.
const LEVER_X: f64 = 0.06;
const LEVER_R: f64 = 0.004;
const LEVER_I: f64 = 1e-4;
const BLOCK_M: f64 = 0.2;

fn lever_on_block(mu: f64, tip_z: f64, turn: f64, loads: &str) -> involve_scene::Scene {
    let (s, c) = turn.sin_cos();
    let r = |v: V3| [c * v[0] - s * v[1], s * v[0] + c * v[1], v[2]];
    let (hinge, tip_axis, slide) = (r([0.0, -1.0, 0.0]), r([0.0, 1.0, 0.0]), r([1.0, 0.0, 0.0]));
    let tip = r([LEVER_X, 0.0, tip_z]);
    let block = r([LEVER_X, 0.0, tip_z - LEVER_R]);
    scene(
        &format!(
            r#"{{"name": "Lever", "kind": "hinge", "axis": {hinge:?}, "mass": 0.1,
                 "inertia": [[{LEVER_I}, 0, 0], [0, {LEVER_I}, 0], [0, 0, {LEVER_I}]],
                 "guides": [{{"kind": "cylinder", "name": "tip", "point": {tip:?},
                              "axis": {tip_axis:?}, "radius": {LEVER_R},
                              "z0": -0.005, "z1": 0.005}}]}},
               {{"name": "Block", "kind": "slide", "axis": {slide:?}, "mass": {BLOCK_M},
                 "position": {block:?},
                 "guides": [{{"kind": "face", "name": "top", "normal": [0, 0, 1],
                              "u": {slide:?}, "u0": -0.05, "u1": 0.05,
                              "v0": -0.05, "v1": 0.05}}]}}"#
        ),
        &format!(
            r#""contacts": [{{"name": "tip_on_block", "body_a": "Lever", "guide_a": "tip",
                "body_b": "Block", "guide_b": "top", "mu": {mu}}}], "loads": [{loads}]"#
        ),
        "",
    )
}

/// A step's context at the solver's state: every coordinate free (the
/// lever's scenes prescribe none and have no chain or stop).
fn free_ctx(sol: &Solver, h: f64) -> super::Ctx {
    let nq = sol.model.nq();
    super::Ctx {
        free: (0..nq).collect(),
        presi: Vec::new(),
        qp: Vec::new(),
        vp: vec![0.0; nq],
        h,
        t1: sol.t + h,
        gref: Vec::new(),
        mom0: Vec::new(),
    }
}

/// The friction rows' blocks against the central difference of the
/// residual (rung Y.4's pass line; Y.0's section 6), every column of the
/// three rows (the normal's and the two friction rows) and the momentum
/// rows' friction columns, on the lever's tip raised so that its slip row
/// reaches both coordinates: the tip's contact point `p = (LEVER_X, 0,
/// tip_z - r)`, the hinge about -y, so `J_t2 = (-x . (-y x p), block's -(-x
/// . x)) = (p_z, 1)`, and `k = 1 / (h (p_z^2 / I + 1 / m))`, each from the
/// scene's constants.  At three states of the unknowns (`v_lever`,
/// `v_block`, lk, f1, f2):
///
/// - **stick**, at rest pressed (lk 5 N, f2 0.3 N under mu lk): the row `k
///   J_t2 . v`, its columns `k J_t2` (the frame's turn and k's left out:
///   their terms carry v, zero here);
/// - **slip**, f2 10 N over mu lk: `f2 - mu lk`, its columns 1 on f2 and
///   **-mu on lk, the bound's own derivative**;
/// - **open**, the lever lifting off at 0.01 rad/s (the gap `h J_g v` open,
///   lk 0): `f`, 1 on each f.
///
/// The first tangent, the tip's axis, moves nothing: its row is `f1` in all
/// three (the null row).
#[test]
fn the_friction_rows_blocks_are_their_central_difference() {
    let (mu, tip_z, h) = (0.25, 0.02, 1e-4);
    let mut sol = solver(&lever_on_block(mu, tip_z, 0.0, ""));
    let ctx = free_ctx(&sol, h);
    let (lever, block) = (0, 1);
    assert_eq!(
        (sol.model.bodies[2].dof(), sol.model.bodies[3].dof()),
        (Some(lever), Some(block))
    );
    assert_eq!(sol.model.m, vec![LEVER_I, BLOCK_M]);
    let pz = tip_z - LEVER_R;
    let jt2 = [pz, 1.0];
    let k = 1.0 / (h * (pz * pz / LEVER_I + 1.0 / BLOCK_M));
    let (lk, f1, f2) = (2, 3, 4);
    let n = 5;
    let d = 1e-6;
    for (state, x) in [
        ("stick", [0.0, 0.0, 5.0, 0.0, 0.3]),
        ("slip", [0.0, 0.0, 5.0, 0.0, 10.0]),
        ("open", [0.01, 0.0, 0.0, 0.0, 0.3]),
    ] {
        let (r, jm, ev) = sol.system(&x, &ctx).unwrap();
        assert_eq!(r.len(), n);
        let c = &ev.ck[0];
        assert!(close(&c.jt[0], &[0.0, 0.0], 1e-18), "{state}: {:?}", c.jt);
        // (the open state's lever turned h v = 1e-6 rad by q1: its row moved by that)
        assert!(
            close(&c.jt[1], &jt2, 1e-15 + x[0] * h),
            "{state}: {:?}",
            c.jt
        );
        let fd: Vec<Vec<f64>> = (0..n)
            .map(|col| {
                let (mut xp, mut xm) = (x, x);
                xp[col] += d;
                xm[col] -= d;
                let (rp, ..) = sol.system(&xp, &ctx).unwrap();
                let (rm, ..) = sol.system(&xm, &ctx).unwrap();
                (0..n).map(|row| (rp[row] - rm[row]) / (2.0 * d)).collect()
            })
            .collect();
        for row in [lk, f1, f2] {
            for col in 0..n {
                let (a, b) = (jm[row * n + col], fd[col][row]);
                assert!(
                    (a - b).abs() <= 1e-6 * a.abs().max(1.0),
                    "{state}: d r[{row}] / d x[{col}]: {a} against its difference {b}"
                );
            }
        }
        // the momentum rows' friction columns, -J_t, and the null row's own
        for row in [lever, block] {
            assert_eq!(jm[row * n + f1], -c.jt[0][row]);
            assert_eq!(jm[row * n + f2], -c.jt[1][row]);
        }
        assert_eq!(r[f1], x[f1], "{state}: the null row is f1");
        assert_eq!(&jm[f1 * n..f1 * n + n], &[0.0, 0.0, 0.0, 1.0, 0.0]);
        let row2 = &jm[f2 * n..f2 * n + n];
        match state {
            "stick" => {
                assert!(r[f2].abs() <= 0.0, "{state}: at rest, k J v = 0");
                assert!(
                    (row2[lever] - k * jt2[0]).abs() <= 1e-9 * k
                        && (row2[block] - k * jt2[1]).abs() <= 1e-9 * k
                        && row2[2..] == [0.0; 3],
                    "{state}: {row2:?} against k J_t2 = {:?}",
                    [k * jt2[0], k * jt2[1]]
                );
            }
            "slip" => {
                assert_eq!(r[f2], x[f2] - mu * x[lk]);
                assert_eq!(row2, &[0.0, 0.0, -mu, 0.0, 1.0], "{state}: d(mu lk)/dlk");
            }
            _ => {
                assert_eq!(r[f2], x[f2]);
                assert_eq!(row2, &[0.0, 0.0, 0.0, 0.0, 1.0]);
            }
        }
        println!(
            "{state}: the friction rows' blocks and their central differences agree (k = {k:.6e}, \
             J_t2 = {jt2:?})"
        );
    }
}

/// The null row on a planar pair (rung Y.4; Y.0's section 6): the lever's
/// tip on the block is planar, every motion in the plane across the tip's
/// axis, so the first tangent (the axis) moves no coordinate and its row is
/// `f = 0`, never undetermined.  Turned about z with the whole scene, that
/// row's columns may carry a roundoff of the turned axes (measured,
/// printed: 0 at 30 degrees and at 0.7 rad, the turned axes' products
/// cancelling to the bit), held under `NULL_ROW` of the normal row's scale,
/// so the turned scene takes the null branch the unturned one takes:
/// its row is `f1` with the one column 1 on f1, in both.
#[test]
fn a_planar_pairs_out_of_plane_row_is_null() {
    for turn in [0.0, std::f64::consts::PI / 6.0, 0.7] {
        let mut sol = solver(&lever_on_block(0.25, 0.0, turn, ""));
        let ctx = free_ctx(&sol, sol.model.h);
        let (_, jm, ev) = sol.system(&[0.0, 0.0, 5.0, 0.0, 0.3], &ctx).unwrap();
        let c = &ev.ck[0];
        let col = c.jt[0].iter().fold(0.0f64, |m, x| m.max(x.abs()));
        let scale = c.j.iter().fold(1.0f64, |m, x| m.max(x.abs()));
        println!("turned {turn:.4} rad: the axis row's largest column {col:e}");
        assert!(col <= super::NULL_ROW * scale, "{col:e}");
        assert_eq!(&jm[3 * 5..4 * 5], &[0.0, 0.0, 0.0, 1.0, 0.0]);
    }
}

/// A contact's friction books its work as `slide` (rung Y.4; Y.0's section
/// 11): the block dragged under the still tip (the lever case's drag, the
/// pull F over mu N) loses `mu N` times its travel to friction, and the
/// solver's `e_slide` is that, each step's `-f (J_t dq)` summed, within the
/// sum's rounding; the run's energy balance holds.
#[test]
fn a_contacts_friction_is_booked_as_slide() {
    let (mu, n, f) = (0.25, 5.0, 2.0);
    // the lever pressed down by a load at its tip's centre, so N = n (its moment about the
    // hinge, at the arm LEVER_X, the contact's); the block pulled along x over mu N
    let loads = format!(
        r#"{{"body": "Lever", "point": [{LEVER_X}, 0, {LEVER_R}], "force": [[0, 0, 0, {m}], [1, 0, 0, {m}]]}},
           {{"body": "Block", "force": [[0, {f}, 0, 0], [1, {f}, 0, 0]]}}"#,
        m = -n
    );
    let sc = lever_on_block(mu, LEVER_R, 0.0, &loads);
    let mut sol = solver(&sc);
    sol.advance_until(0.02, &mut |_: &Solver| None).unwrap();
    let travel = sol.q[1];
    let want = mu * n * travel;
    println!(
        "slide booked {:.12e} J, mu N x = {want:.12e} J, travel {travel:e} m",
        sol.e_slide
    );
    assert!(travel > 0.0);
    assert!(
        (sol.e_slide - want).abs() <= 1e-9 * want,
        "{} {want}",
        sol.e_slide
    );
}

/// The record (rung Y.4's pass line; Y.0's sections 6 and 7): each contact
/// case of the ladder (`tests/cases/contact_*`), run whole with the point
/// re-found at every evaluation (the solver's) and frozen at each step's
/// start (`frozen_contacts`, `MuJoCo`'s practice), prints its Newton
/// iterations a step, its halvings, rescues and least-norm directions, and
/// each contact's tangent rows' largest Jacobian entry over the run (`|J_t1|`,
/// `|J_t2|`, m/m or m/rad).  The re-found runs end every case without a
/// rescue (the stop condition "stick-slip stalls Newton" is a run that
/// stops, or one the rescue had to finish); the frozen runs are recorded as
/// they end.  The counts are this test's runs through
/// [`Solver::advance_until`], one call to the scene's duration; `involve
/// run` advances frame by frame, so its counts differ by a few (Y.4's
/// verifier: the detent's 17023 Newton iterations from the binary, against
/// 17067 here).
///
/// Rung Y.5 adds each case's friction dissipation (the re-found run's), three
/// sums over the committed steps (h each step's length, `t - t_prev`, v the
/// rates at its end, the step's `dq / h` for a free coordinate):
///
/// - `booked`, the friction's own work, `sum_k -f_k . (J_t,k v) h` (each
///   row's force times its slip, what `e_slide` books for a contact);
/// - `coulomb`, Coulomb's loss on the cone, `sum_k mu_k lam_k |J_t,k v| h`
///   (the slip's length in the tangent plane), which a slipping contact's
///   friction dissipates and a stuck one (`v_t = 0`) does not: the identity
///   `-f . v_t = mu lam |v_t|` of maximal dissipation;
/// - `box`, the box law's bound `sum_k mu_k lam_k (|v_1| + |v_2|) h`, which
///   exceeds `coulomb` only on a slip diagonal to the frame (ruling 4 (a)'s
///   anisotropy; every case slips along one tangent, the other a null row,
///   but those named in [`DIAGONAL`]).
///
/// `booked` is held to `coulomb` within [`DISSIPATION_AGREE`] of the
/// larger of the case's loss and, where the loss is nil (the stuck cases),
/// the work the Newton tolerance leaves, `newton_tol` (a slip's, m/s) times
/// the run's length times `mu lam`'s largest, plus, since rung AI.7, the
/// determined rows' rest band: a tangent whose rate the other active rows fix
/// is `f = 0` while `|k v| < newton_tol` (k its stick's `m_eff / h`), its rate
/// there the fixers' to their tolerance, not 0 (`contact_latch_trip`'s latch
/// creeps under 3e-9 m/s while its lever's stop holds its gap within
/// `newton_tol gam`), so Coulomb's sum counts `mu lam min(|v_t|, newton_tol /
/// k) h` a step that the booking does not;
/// `box` to `coulomb` within the same (a case in [`DIAGONAL`]: `booked` to
/// `box`, the law's own loss, and `box` above `coulomb` by more than the
/// same, so the list names only cases that slip diagonally), and the solver's `e_slide` to
/// `booked` where the scene has no other friction (no joint friction, no
/// lossy coupling), within [`DISSIPATION_AGREE`] too: the booking uses each
/// coordinate's `dq`, the record `v h`, equal on a free coordinate.
/// How closely the record's friction dissipations agree (rung Y.5's notes,
/// decision rule 1), a share of their scale: the stick row holds the slip at
/// zero to Newton's tolerance and the slip row the force at `mu lam` to it,
/// so the identity is a few `newton_tol`'s off in a share; a millionth is
/// the rule's bound, far above that and far below any branch's error (a
/// stuck row booked as slipping is the whole loss).
const DISSIPATION_AGREE: f64 = 1e-6;

/// The contact cases with a step split at a loaded point's border (rung AI.9, `border`), each
/// with where: the record reads each clock step at its end (`Solver::advance_until`'s callback),
/// so a split step's first part, the point still sliding on its face with its friction at the
/// bound, is booked by the solver's `e_slide` and not by the record, which reads the second
/// part's let-go contact, its force 0.  There the record holds `e_slide` to the friction's work
/// within the largest work a whole step booked (`mu lam |v_slip| h`), which the part's, a share
/// of a step at the same force and slip, does not exceed.
const BORDER_SPLIT: &[(&str, &str)] = &[(
    "contact_border_drop",
    "#18's pin let go at its ramp's top border, 0.254 of the way into the step at 0.866 s: the \
     first part's 3.45e-7 J of friction booked by the step alone",
)];

/// The contact cases whose slip is diagonal to their frames (rung AI.8's attempt 2), each with
/// where: the box law (each tangent its own `mu lam`, ruling 4 (a)) books `|v_1| + |v_2|`
/// there, more than Coulomb's circle, and the record holds `booked` to `box` in place of
/// `coulomb` ([`the_contact_cases_record`]'s doc).
const DIAGONAL: &[(&str, &str)] = &[
    (
        "contact_coplanar_frames",
        "contact_coplanar_mixed_mu's tote with tote_c1's frame turned 45 degrees (rung AI.8's \
         attempt 3): the tote's slip at the table's steps runs along the turned pad's diagonal",
    ),
    (
        "contact_coplanar_mixed_mu",
        "the tote's pads at mu 0.1 and 0.4, the tray's table stopping at 2.3 s: the tote, riding \
         it at 6 mm/s, slips for a few steps with a twist the unequal pads put in it",
    ),
    (
        "contact_coplanar_twist",
        "the tote spun on its four pads by a couple above their friction torque: each pad slides \
         on a circle about the tote's centre, along its frame's diagonal",
    ),
];

/// A contact's share of the determined rows' rest band over a step (rung AI.7, the record's
/// doc): each tangent's `|v_t|` up to `newton_tol / k`, k its stick's `m_eff / h` over the
/// model's coordinates, times `mu lam h` (`bound_h`).
fn rest_band(s: &Solver, jts: &[Vec<f64>; 2], vt: [f64; 2], bound_h: f64) -> f64 {
    jts.iter()
        .zip(vt)
        .map(|(jt, v)| {
            let inv: f64 = jt
                .iter()
                .zip(&s.model.m)
                .map(|(j, m)| j * j / m.max(1e-12))
                .sum();
            let h = s.model.h;
            if inv > 0.0 {
                bound_h.abs() * v.abs().min(s.model.newton_tol * inv * h)
            } else {
                0.0
            }
        })
        .sum()
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "the record's runs and its three agreements, with the diagonal cases' (rung AI.8), in one place"
)]
fn the_contact_cases_record() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/cases");
    let mut names: Vec<String> = std::fs::read_dir(&root)
        .unwrap()
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| n.starts_with("contact_"))
        .collect();
    names.sort();
    assert!(names.len() >= 7, "{names:?}");
    for name in &names {
        let sc = involve_scene::Scene::load(root.join(name).join("scene.json")).unwrap();
        sc.validate().unwrap();
        let t_end = sc.scenario.duration;
        for frozen in [false, true] {
            let mut sol = solver(&sc);
            sol.frozen_contacts = frozen;
            let nk = sol.model.contacts.len();
            let mut most = vec![[0.0f64; 2]; nk];
            // the friction's dissipation (rung Y.5): booked, coulomb, box; the largest mu lam and
            // slip seen, for the agreement's scale
            let mut diss = [0.0f64; 3];
            let (mut most_bound, mut most_slip) = (0.0f64, 0.0f64);
            // the largest work one step booked (rung AI.9, `BORDER_SPLIT`)
            let mut most_step = 0.0f64;
            // the determined rows' rest band (rung AI.7): mu lam min(|v_t|, newton_tol / k) h
            let mut band = 0.0f64;
            let mut t_prev = sol.t;
            let end = sol.advance_until(t_end, &mut |s: &Solver| {
                let h = s.t - t_prev;
                t_prev = s.t;
                for (k, c) in s.contacts_at().iter().enumerate() {
                    for (mj, jt) in most[k].iter_mut().zip(&c.jt) {
                        *mj = jt.iter().fold(*mj, |a, x| a.max(x.abs()));
                    }
                    let slip = |jt: &[f64]| jt.iter().zip(&s.v).map(|(j, v)| j * v).sum::<f64>();
                    let vt = [slip(&c.jt[0]), slip(&c.jt[1])];
                    let f = [s.last.fk[2 * k], s.last.fk[2 * k + 1]];
                    let bound = c.mu * s.last.lk[k];
                    diss[0] -= (f[0] * vt[0] + f[1] * vt[1]) * h;
                    diss[1] += bound * vt[0].hypot(vt[1]) * h;
                    diss[2] += bound * (vt[0].abs() + vt[1].abs()) * h;
                    most_bound = most_bound.max(bound.abs());
                    most_slip = most_slip.max(vt[0].hypot(vt[1]));
                    most_step = most_step.max(bound.abs() * vt[0].hypot(vt[1]) * h);
                    band += rest_band(s, &c.jt, vt, bound * h);
                }
                None
            });
            let c = &sol.counters;
            // (counts under 2^52, exact as doubles)
            #[expect(clippy::cast_precision_loss, reason = "counts under 2^52, exact")]
            let per = c.newton_iters as f64 / c.steps.max(1) as f64;
            let norms: Vec<String> = sol
                .model
                .contacts
                .iter()
                .zip(&most)
                .map(|(k, m)| format!("{} |J_t1| {:.4e} |J_t2| {:.4e}", k.name, m[0], m[1]))
                .collect();
            println!(
                "record {name} {}: t {:.4} of {t_end}, {} steps, {per:.4} Newton iterations a \
                 step, {} halved, {} rescued, {} least-norm; {}{}",
                if frozen { "frozen" } else { "re-found" },
                sol.t,
                c.steps,
                c.halvings,
                c.rescued,
                c.least_norm,
                norms.join(", "),
                match &end {
                    Ok(None) => String::new(),
                    Ok(Some(why)) => format!("; stopped: {why}"),
                    Err(e) => format!("; failed: {e}"),
                }
            );
            if !frozen {
                assert!(
                    matches!(end, Ok(None)) && c.rescued == 0 && sol.t >= t_end - 1e-9,
                    "{name}: the re-found run ends without a rescue"
                );
                let [booked, coulomb, boxed] = diss;
                let other = !sol.model.fric.is_empty() || !sol.model.lossy.is_empty();
                let scale = coulomb.abs().max(most_bound * sol.model.newton_tol * t_end);
                println!(
                    "dissipation {name}: friction booked {booked:.10e} J, coulomb sum mu lam \
                     |v_slip| h {coulomb:.10e} J (differs {:.3e}), box {boxed:.10e} J (differs \
                     {:.3e}), e_slide {:.10e} J{}; scale {scale:.3e} J (mu lam up to \
                     {most_bound:.4e} N, slip up to {most_slip:.4e} m/s)",
                    booked - coulomb,
                    boxed - coulomb,
                    sol.e_slide,
                    if other { " (with other friction)" } else { "" },
                );
                if DIAGONAL.iter().any(|(n, _)| n == name) {
                    let scale = boxed.abs().max(scale);
                    assert!(
                        (booked - boxed).abs() <= DISSIPATION_AGREE * scale + band,
                        "{name}: the friction's work is the box law's loss (rest band {band:.3e} J)"
                    );
                    assert!(
                        boxed - coulomb > DISSIPATION_AGREE * scale,
                        "{name}: named in DIAGONAL, a slip diagonal to the frame"
                    );
                } else {
                    assert!(
                        (booked - coulomb).abs() <= DISSIPATION_AGREE * scale + band,
                        "{name}: the friction's work is Coulomb's loss (rest band {band:.3e} J)"
                    );
                    assert!(
                        (boxed - coulomb).abs() <= DISSIPATION_AGREE * scale,
                        "{name}: no slip diagonal to the frame"
                    );
                }
                let split = if BORDER_SPLIT.iter().any(|(n, _)| n == name) {
                    most_step
                } else {
                    0.0
                };
                assert!(
                    other || (sol.e_slide - booked).abs() <= DISSIPATION_AGREE * scale + split,
                    "{name}: e_slide is the friction's work"
                );
            }
        }
    }
}

/// Rung AJ.11 (1.23.1's item 10; GitHub #27, triage 0031): a contact's push
/// of the step before is in a world slide's and a thread's friction bound
/// (`Solver::contact_push`), on the ladder's two scenes, read here from
/// `tests/cases/` (`slide_pressed`, `thread_pushed`).  At the lay no push
/// is read (the lay solves no contact, its `lk` zero), and none on a body
/// no contact touches.  After a run of 10 ms, every body at rest on its
/// push but the sliding ones: each contact's push on each of its ends is
/// `+-lk nu` exactly, its generalised force on the end's coordinate `lk`
/// times the contact's row there; and each held body's bound at the last
/// step is its normal force with the push in it, the slide's `mu |m g +
/// push|` across its axis, the thread's `mu_eff N / sin(lambda)`, N =
/// cos(lambda) (`m_s` g + `N_c`) at rest (its axial force and its Q the
/// same push), within a 1e-12 share (the slide's push read a step late,
/// steady; the thread's the step's own since rung AM.10,
/// `Solver::push_threads`, the same at rest).
#[test]
fn a_contacts_push_of_the_step_before_is_in_a_slides_and_a_threads_bound() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/cases");
    for case in ["slide_pressed", "thread_pushed"] {
        let sc = involve_scene::Scene::load(root.join(case).join("scene.json")).unwrap();
        let mut sol = solver(&sc);
        let md = sol.model.clone();
        let hold = md.bodies.iter().position(|b| b.name == "Hold").unwrap();
        let row = md.fric.iter().position(|f| f.body == hold).unwrap();
        let dof = md.fric[row].col(&md.bodies[hold]);
        assert!(
            sol.contact_push(hold, dof).is_none(),
            "{case}: no push at the lay"
        );
        assert!(
            sol.contact_push(0, 0).is_none(),
            "{case}: none on a body no contact touches"
        );
        sol.advance_until(0.01, &mut |_: &Solver| None).unwrap();
        for (k, c) in md.contacts.iter().enumerate() {
            let (lk, ev) = (sol.lk[k], &sol.last.ck[k]);
            assert!(lk > 0.0, "{case}: contact {k} pushes");
            for (end, sign) in [(c.a, 1.0), (c.b, -1.0)] {
                let d = md.bodies[end].dof().unwrap();
                let (f, q) = sol.contact_push(end, d).unwrap();
                for (fi, ni) in f.iter().zip(ev.gap.nu) {
                    assert_eq!(*fi, sign * lk * ni, "{case}: the push on {end}");
                }
                assert_eq!(q, lk * ev.j[d], "{case}: its generalised force on {end}");
            }
        }
        let k = md
            .contacts
            .iter()
            .position(|c| c.a == hold || c.b == hold)
            .unwrap();
        let n_c = sol.lk[k];
        let b = &md.bodies[hold];
        let g = dot(md.g, md.g).sqrt();
        let fr = &md.fric[row];
        let want = if let Some(th) = &fr.thread {
            // at rest: N = cos(lambda) (m_s g + N_c), the inertia term's acceleration 0
            fr.mu * th.per_normal() * th.cos * (b.mass * g + n_c)
        } else {
            // the push straight down, the weight's way, across a level slide's axis
            fr.mu * (b.mass * g + n_c)
        };
        let got = sol.last.nf[row];
        println!("{case}: Hold's bound {got:.12e} against {want:.12e}, its push {n_c:.9} N");
        assert!(
            (got - want).abs() <= 1e-12 * want,
            "{case}: Hold's bound {got} against {want}"
        );
    }
}

/// A puck held at one point by two pads with different friction frames (rung AI.12, AI.8's
/// verifier's probe G and minor note 2: the one-point patch's turned-member branch,
/// `turned && leaves` in `patch.rs`, which no case reached): a 0.4 kg puck on a deck at its
/// own origin, pad `c1` (`mu1` 0.25) along the deck's axes and pad `c2` (`mu2` 0.4) turned
/// 45 degrees, pulled along x at its centre by a force ramped at `RATE` = 2 N/s.  Each pad
/// carries `N = m g / 2` = 1.962 N.  On the lead's axes the turned pad's box is
/// `mu2 N / (|cos 45| + |sin 45|)` (`kappa`), so the patch's bound along x is
/// `F_in = (mu1 + mu2 / sqrt 2) N` = 1.0455 N; in its own frame the pull is its diagonal, so
/// its own box gives `mu2 N sqrt 2` along x, and the members' own rows hold to
/// `F_own = (mu1 + mu2 sqrt 2) N` = 1.6003 N.  The branch is the difference: where a member
/// is turned and the trial leaves the patch's box, each member takes its own rows, so the
/// puck holds from `F_in / RATE` = 0.523 s to `F_own / RATE` = 0.800 s (it would slide from
/// 0.523 s on the patch's box) and slides after, its friction `F_own`, so from the break
/// `x = RATE (t - t_b)^3 / (6 m)`.  Every step each pad's friction is within its own box
/// along its own tangents (`|f_a| <= mu N`, to `newton_tol`).
#[test]
fn a_one_point_patch_with_a_turned_pad_holds_to_its_members_own_boxes() {
    const RATE: f64 = 2.0;
    let text = r#"{"involve_scene": 16, "mesh_deflection": 1e-6,
      "bodies": [
        {"name": "Frame", "kind": "fixed", "guides": [
          {"kind": "face", "name": "deck", "point": [0, 0, 0], "normal": [0, 0, 1], "u": [1, 0, 0],
           "u0": -0.1, "u1": 0.1, "v0": -0.1, "v1": 0.1}]},
        {"name": "Anchor", "kind": "fixed", "position": [0, 0.5, 0]},
        {"name": "Puck", "kind": "free", "position": [0, 0, 0], "mass": 0.4, "com": [0, 0, 0],
         "inertia": [[0.00015, 0, 0], [0, 0.00015, 0], [0, 0, 0.00024]],
         "guides": [
          {"kind": "face", "name": "c1", "point": [0, 0, 0], "normal": [0, 0, -1], "u": [1, 0, 0],
           "u0": -0.002, "u1": 0.002, "v0": -0.002, "v1": 0.002},
          {"kind": "face", "name": "c2", "point": [0, 0, 0], "normal": [0, 0, -1], "u": [1, 1, 0],
           "u0": -0.002, "u1": 0.002, "v0": -0.002, "v1": 0.002}]}],
      "scenario": {"gravity": [0, 0, -9.81], "duration": 1.0, "output_rate": 1000,
        "contacts": [
          {"name": "puck_c1", "body_a": "Puck", "guide_a": "c1", "body_b": "Frame", "guide_b": "deck", "mu": 0.25},
          {"name": "puck_c2", "body_a": "Puck", "guide_a": "c2", "body_b": "Frame", "guide_b": "deck", "mu": 0.4}],
        "loads": [{"body": "Puck", "point": [0, 0, 0], "force": [[0, 0, 0, 0], [1, 2, 0, 0]]}]},
      "solver": {"mode": "tendon"},
      "tendons": {"cables": [
        {"name": "tie", "EA": 2000, "diameter": 0.001, "slack": 0.05,
         "nodes": [{"type": "end", "body": "Frame", "point": [0, 0, 0.3]},
                   {"type": "end", "body": "Anchor", "point": [0, 0, 0.3]}]}],
        "settings": {"step": 0.0001}}}"#;
    let sc = involve_scene::Scene::parse(text, None).unwrap();
    sc.validate().unwrap();
    let mut sol = solver(&sc);
    let (m, g) = (0.4, 9.81);
    let (mu1, mu2) = (0.25, 0.4);
    let n = m * g / 2.0;
    let f_in = (mu1 + mu2 / 2f64.sqrt()) * n;
    let f_own = (mu1 + mu2 * 2f64.sqrt()) * n;
    let (t_in, t_b) = (f_in / RATE, f_own / RATE);
    let tol = sol.model.newton_tol;
    let puck = 2;
    let x0 = sol.last.joints.poses[puck].p[0];
    let mut worst = 0.0f64;
    let mut held_past_in = false;
    let mut x_at = Vec::new();
    let end = sol.advance_until(1.0, &mut |s: &Solver| {
        for (k, c) in s.contacts_at().iter().enumerate() {
            let bound = c.mu * s.last.lk[k];
            for a in 0..2 {
                worst = worst.max(s.last.fk[2 * k + a].abs() - bound);
            }
        }
        let x = s.last.joints.poses[puck].p[0] - x0;
        // held well past the patch's own bound, short of the members'
        if (s.t - 0.7).abs() < 0.5e-4 {
            held_past_in = x.abs() <= tol;
        }
        if (s.t - 1.0).abs() < 0.5e-4 {
            x_at.push(x);
        }
        None
    });
    assert!(matches!(end, Ok(None)), "{end:?}");
    assert!(t_in < 0.7 && 0.7 < t_b, "{t_in} {t_b}");
    // the branch hands the members their own rows inside the same solve (no re-solve, so no
    // counter): its mark is the hold between the two bounds
    assert!(
        held_past_in,
        "the puck slid before 0.7 s, past the patch's box ({f_in} N at {t_in} s) but under its \
         members' own ({f_own} N at {t_b} s)"
    );
    assert!(
        worst <= tol,
        "a pad's friction past its own box by {worst} N"
    );
    // from the break at t_b: x = RATE (t - t_b)^3 / (6 m); implicit Euler's position lags by
    // about one step's travel at the end's speed, RATE (1 - t_b)^2 / (2 m) h, which the
    // tolerance takes twice
    let x_end = RATE * (1.0 - t_b).powi(3) / (6.0 * m);
    let lag = 2.0 * RATE * (1.0 - t_b).powi(2) / (2.0 * m) * sol.model.h;
    let x = x_at.last().copied().unwrap_or(f64::NAN);
    assert!(
        (x - x_end).abs() <= lag,
        "the puck's travel at 1 s {x} m, its closed form {x_end} m (the members' own boxes, \
         {f_own} N, from {t_b} s), within {lag} m"
    );
}

/// A block pressed by a load `n` (N) along -x onto a pad's face, the pad a slide along z on a
/// `velocity` drive of `w` (m/s), the contact `rub` with `mu` (rung AM.9, GitHub #36, triage
/// 0041's `minimal-velocity`): the block moves along x only, so the tangent along z reaches no
/// free coordinate and its rate is the drive's alone.
fn pad_under_block(mu: f64, n: f64, w: f64) -> involve_scene::Scene {
    scene(
        r#"{"name": "Pad", "kind": "slide", "axis": [0, 0, 1], "mass": 0.01, "com": [-0.005, 0, 0],
            "inertia": [[1.667e-6, 0, 0], [0, 1.417e-6, 0], [0, 0, 4.17e-7]],
            "guides": [{"kind": "face", "name": "plate", "point": [0, 0, 0], "normal": [1, 0, 0],
                        "u": [0, 1, 0], "u0": -0.01, "u1": 0.01, "v0": -0.02, "v1": 0.02}]},
           {"name": "Block", "kind": "slide", "axis": [1, 0, 0], "mass": 0.02, "com": [0.01, 0, 0],
            "inertia": [[3.33e-7, 0, 0], [0, 8.33e-7, 0], [0, 0, 8.33e-7]],
            "guides": [{"kind": "face", "name": "tip", "point": [0, 0, 0], "normal": [-1, 0, 0],
                        "u": [0, 1, 0], "u0": -0.001, "u1": 0.001, "v0": -0.001, "v1": 0.001}]}"#,
        &format!(
            r#""contacts": [{{"name": "rub", "body_a": "Block", "guide_a": "tip", "body_b": "Pad",
                             "guide_b": "plate", "mu": {mu}}}],
               "loads": [{{"body": "Block", "force": [[0, {m}, 0, 0], [1, {m}, 0, 0]]}}]"#,
            m = -n
        ),
        &format!(r#"{{"body": "Pad", "type": "velocity", "velocity": {w}}}"#),
    )
}

/// The pad's coordinate in [`pad_under_block`]'s model.
fn pad_dof(sol: &Solver) -> usize {
    let b = sol
        .model
        .bodies
        .iter()
        .position(|b| b.name == "Pad")
        .unwrap();
    sol.model.bodies[b].dof().unwrap()
}

/// A contact's friction against a driven body's own slip (rung AM.9, GitHub #36, triage 0041):
/// the pad's drive gives the slip along the tangent, which reaches no free coordinate, so the
/// row is the slip at the given rate's sign, as a joint's friction on a given coordinate (rung
/// AF.3): on the block (body a) `mu N` along the pad's motion, the pad's drive supplying `mu N`,
/// and the energy's `slide` and `in` its work, `mu N w t`.  On 1.26.0 the row was null and its
/// force zero (9e-22 N on #36's scene).
#[test]
fn a_tangent_on_a_given_rate_slips_at_its_bound_against_the_drive() {
    let (mu, n, w, t) = (0.3, 0.1962, 0.1, 0.02);
    let mut sol = solver(&pad_under_block(mu, n, w));
    sol.advance_until(t, &mut |_: &Solver| None).unwrap();
    let tol = sol.model.newton_tol;
    let fr = sol.contact_friction()[0];
    let pad = pad_dof(&sol);
    let drive = sol.drive_force.as_ref().unwrap()[pad];
    let travel = sol.q[pad];
    println!(
        "normal {:.12} N, friction {fr:?} N, drive {drive:.12} N, slide {:.12e} J against mu N x \
         = {:.12e} J, travel {travel:e} m",
        sol.contact_force()[0],
        sol.e_slide,
        mu * n * travel
    );
    assert!((sol.contact_force()[0] - n).abs() <= tol);
    assert!(fr[0].abs() <= tol && fr[1].abs() <= tol, "{fr:?}");
    assert!((fr[2] - mu * n).abs() <= tol, "{fr:?}");
    assert!((drive - mu * n).abs() <= tol, "{drive}");
    assert!((travel - w * t).abs() <= 1e-12, "{travel}");
    let want = mu * n * travel;
    assert!((sol.e_slide - want).abs() <= 1e-9 * want, "{}", sol.e_slide);
}

/// The same row at a given rate of exactly 0 (rung AM.9): the drive holds the pad still, so the
/// row's force is zero, as a joint's at a no-back's hold (rung AF.3), and nothing is booked.
#[test]
fn a_tangent_on_a_given_rate_of_zero_carries_nothing() {
    let mut sol = solver(&pad_under_block(0.3, 0.1962, 0.0));
    sol.advance_until(0.01, &mut |_: &Solver| None).unwrap();
    let fr = sol.contact_friction()[0];
    assert_eq!(fr, [0.0; 3]);
    assert_eq!(sol.e_slide, 0.0);
}

/// The same row in the soft mode (rung AM.9; rung AI.1's disc): live at the rate the drive
/// gives it, its force the disc's `B w / sqrt(w^2 + v_t^2)`, `v_t` the point's (lever 1), so the
/// regularized step keeps the friction the rigid one gives within `B (v_t / w)^2 / 2`.
#[test]
fn a_tangent_on_a_given_rate_is_live_in_the_soft_mode() {
    let (mu, n, w, span) = (0.3, 0.1962, 0.1, 0.1);
    let mut sol = solver(&pad_under_block(mu, n, w));
    sol.soft_for_test(span);
    sol.advance_until(0.01, &mut |_: &Solver| None).unwrap();
    let vt = super::soft::SOFT_CREEP / span;
    let want = mu * n * w / (w * w + vt * vt).sqrt();
    let fr = sol.contact_friction()[0];
    println!("soft friction {fr:?} N against B w / S = {want:.12} N (v_t {vt:e} m/s)");
    assert!((fr[2] - want).abs() <= sol.model.newton_tol, "{fr:?}");
}

/// `given_rate` (rung AM.9): a row no prescribed column moves above the zero is not given, and
/// the free columns never enter the rate.
#[test]
fn a_given_rate_reads_the_prescribed_columns_alone() {
    let jt = [1e-13, 1.0, 1e-20];
    let v = [5.0, 0.1, 3.0];
    assert_eq!(super::given_rate(&jt, &[1], &v, 1e-12), Some(0.1));
    assert_eq!(super::given_rate(&jt, &[2], &v, 1e-12), None);
    assert_eq!(super::given_rate(&jt, &[], &v, 1e-12), None);
}

/// [`pad_under_block`] with the block on coplanar tips at `tips` (m, its face's (y, z)), each
/// its own contact `r{i}` on the pad's plate with `mu`, the load `n` (N) on the block (rung
/// AM.9's attempt 2): the tips make one patch (rung AI.8), whose pair at the load's centre and
/// whose twist reach no free coordinate, every member's slip the drive's.
fn pad_under_tips(mu: f64, n: f64, w: f64, tips: &[[f64; 2]]) -> involve_scene::Scene {
    pad_kind_under_tips(r#""kind": "slide", "axis": [0, 0, 1]"#, mu, n, w, tips)
}

/// [`pad_under_tips`] with the pad's joint `joint` (its `kind` and `axis` keys), its drive's
/// `velocity` `w` in that joint's rate (m/s, rad/s).
fn pad_kind_under_tips(
    joint: &str,
    mu: f64,
    n: f64,
    w: f64,
    tips: &[[f64; 2]],
) -> involve_scene::Scene {
    let guides: Vec<String> = tips
        .iter()
        .enumerate()
        .map(|(i, [y, z])| {
            format!(
                r#"{{"kind": "face", "name": "t{i}", "point": [0, {y}, {z}], "normal": [-1, 0, 0],
                    "u": [0, 1, 0], "u0": -0.001, "u1": 0.001, "v0": -0.001, "v1": 0.001}}"#
            )
        })
        .collect();
    let contacts: Vec<String> = (0..tips.len())
        .map(|i| {
            format!(
                r#"{{"name": "r{i}", "body_a": "Block", "guide_a": "t{i}", "body_b": "Pad",
                     "guide_b": "plate", "mu": {mu}}}"#
            )
        })
        .collect();
    scene(
        &format!(
            r#"{{"name": "Pad", {joint}, "mass": 0.01, "com": [-0.005, 0, 0],
                "inertia": [[1.667e-6, 0, 0], [0, 1.417e-6, 0], [0, 0, 4.17e-7]],
                "guides": [{{"kind": "face", "name": "plate", "point": [0, 0, 0], "normal": [1, 0, 0],
                            "u": [0, 1, 0], "u0": -0.01, "u1": 0.01, "v0": -0.02, "v1": 0.02}}]}},
               {{"name": "Block", "kind": "slide", "axis": [1, 0, 0], "mass": 0.02, "com": [0.01, 0, 0],
                "inertia": [[3.33e-7, 0, 0], [0, 8.33e-7, 0], [0, 0, 8.33e-7]],
                "guides": [{}]}}"#,
            guides.join(", ")
        ),
        &format!(
            r#""contacts": [{}],
               "loads": [{{"body": "Block", "force": [[0, {m}, 0, 0], [1, {m}, 0, 0]]}}]"#,
            contacts.join(", "),
            m = -n
        ),
        &format!(r#"{{"body": "Pad", "type": "velocity", "velocity": {w}}}"#),
    )
}

/// A coplanar patch on a given rate (rung AM.9's attempt 2, its verifier's defect 1): two, three
/// and four tips of one block on a driven pad, every member's slip the drive's.  The patch's pair
/// and twist reach no free coordinate, so the patch slides and each member's row is its own
/// contact's at its given rate (`patch_friction_rows`): the friction on the block sums to
/// `mu N` along the pad's motion, the drive supplies it and `slide` books `mu N x`, with no
/// step solved again and Newton no costlier than on the one-tip block.  On attempt 1 the pair kept its null rule: four tips carried no friction, and
/// two and three got it only from the patch's failing on every step and each contact's own rows.
#[test]
fn a_patch_on_a_given_rate_slides_at_its_members_bounds() {
    let (mu, n, w, t) = (0.3, 0.1962, 0.1, 0.02);
    let (a, b) = (0.004, -0.004);
    let mut lone = solver(&pad_under_block(mu, n, w));
    lone.advance_until(t, &mut |_: &Solver| None).unwrap();
    let one = lone.counters;
    println!(
        "one tip: {} Newton, {} least-norm",
        one.newton_iters, one.least_norm
    );
    for tips in [
        vec![[b, b], [a, a]],
        vec![[b, b], [a, b], [a, a]],
        vec![[b, b], [a, b], [a, a], [b, a]],
    ] {
        let mut sol = solver(&pad_under_tips(mu, n, w, &tips));
        sol.advance_until(t, &mut |_: &Solver| None).unwrap();
        let tol = sol.model.newton_tol;
        let fr = sol.contact_friction();
        let along: f64 = fr.iter().map(|f| f[2]).sum();
        let normal: f64 = sol.contact_force().iter().sum();
        let pad = pad_dof(&sol);
        let drive = sol.drive_force.as_ref().unwrap()[pad];
        let travel = sol.q[pad];
        let c = sol.counters;
        println!(
            "{} tips: normal {normal:.12} N, friction along {along:.12} N, drive {drive:.12} N, \
             slide {:.12e} J against mu N x = {:.12e} J, {} steps, {} Newton, {} least-norm, \
             {} patch re-solves",
            tips.len(),
            sol.e_slide,
            mu * n * travel,
            c.steps,
            c.newton_iters,
            c.least_norm,
            c.patch_splits
        );
        assert!((normal - n).abs() <= tol, "{normal}");
        assert!((along - mu * n).abs() <= tol, "{} tips: {fr:?}", tips.len());
        assert!((drive - mu * n).abs() <= tol, "{drive}");
        let want = mu * n * travel;
        assert!((sol.e_slide - want).abs() <= 1e-9 * want, "{}", sol.e_slide);
        // no step solved again (on attempt 1: every step on two and three tips; the third
        // tip's 9 first steps, once the pair slid, the tilt rows' gam read from roundoff)
        assert_eq!(c.patch_splits, 0, "{} tips", tips.len());
        // and the patch's Newton no costlier than the one-tip block's (`pad_under_block`): one
        // iteration a step past the close's few (attempt 1: 31 a step on two and three tips,
        // 30 of them least-norm)
        assert!(
            c.newton_iters <= one.newton_iters,
            "{} tips: {c:?} against one tip's {one:?}",
            tips.len()
        );
    }
}

/// The patch's twist on a given spin (rung AM.9's attempt 2): the four-tip block of
/// [`a_patch_on_a_given_rate_slides_at_its_members_bounds`] on a pad turned about the plate's
/// normal through the tips' centre at `w` rad/s.  The pair's rate at the load's centre is zero,
/// the twist's spin the drive's, so the patch slides and each tip takes its own box's answer
/// against its own slip, `w r` along its circle at 45 degrees to the face's axes: each axis at
/// its bound `mu N / 4` (the box's corner, `docs/model.md`'s known limit, as the tote spun on its
/// four pads), their moment `sum mu lam (|r_y| + |r_z|)` = `mu N 2a`, which the pad's drive
/// supplies and `slide` books over the turn, `mu N 2a theta`, with no step solved again.
#[test]
fn a_patch_on_a_given_spin_slides_at_its_members_bounds() {
    let (mu, n, w, t) = (0.3, 0.1962, 1.0, 0.02);
    let a = 0.004;
    let tips = [[-a, -a], [a, -a], [a, a], [-a, a]];
    let sc = pad_kind_under_tips(r#""kind": "hinge", "axis": [1, 0, 0]"#, mu, n, w, &tips);
    let mut sol = solver(&sc);
    sol.advance_until(t, &mut |_: &Solver| None).unwrap();
    let tol = sol.model.newton_tol;
    let pad = pad_dof(&sol);
    let drive = sol.drive_force.as_ref().unwrap()[pad];
    let turn = sol.q[pad];
    let fr = sol.contact_friction();
    let moment = mu * n * 2.0 * a;
    println!(
        "spin: normal {:?} N, friction {fr:?} N, drive {drive:.12} N m against mu N 2a = \
         {moment:.12} N m, slide {:.12e} J against mu N 2a theta = {:.12e} J, turn {turn:e} rad, \
         {:?}",
        sol.contact_force(),
        sol.e_slide,
        moment * turn,
        sol.counters
    );
    for f in &fr {
        for x in [f[1], f[2]] {
            assert!((x.abs() - mu * n / 4.0).abs() <= tol, "{fr:?}");
        }
    }
    let sum: [f64; 3] = [0, 1, 2].map(|i| fr.iter().map(|f| f[i]).sum::<f64>());
    assert!(sum.iter().all(|x| x.abs() <= tol), "{sum:?}");
    assert!((drive.abs() - moment).abs() <= tol * a, "{drive}");
    assert!((turn - w * t).abs() <= 1e-12, "{turn}");
    let want = moment * turn;
    assert!((sol.e_slide - want).abs() <= 1e-9 * want, "{}", sol.e_slide);
    assert_eq!(sol.counters.patch_splits, 0);
}

/// Rung AM.10 (1.27.0's item 3; GitHub #35, triage 0040): a contact's push
/// on a screw is in its thread's bound at the step's own normal force, a
/// column on the contact's multiplier (`Solver::push_threads`, 1.17.0's
/// ruling 2 (a) revisited).  On `tests/cases/screw_contact_heavy` (a
/// motor raising a 50 kg ram through a frictionless contact at the screw's
/// tip) mid-raise, its thread sliding at its bound, the step's system at
/// the committed state:
///
/// - the bound is `mu_eff |N| / sin(lambda)` with N = `n0` + `lk` dN/dlk,
///   dN/dlk = cos(lambda) for a push along the axis at a point on it (`F_z`
///   = -`lk`, Q = -`lk`: `lk` / cos - `lk` sin tan), within 1e-12 of it;
/// - the slip row's column on `lk` is its central difference (a step of
///   1e-6 of `lk`) within 1e-6 of it, and both are -sgn `mu_eff`
///   cos(lambda) / sin(lambda), sgn the slip's (-1, raising), within 1e-9.
#[test]
fn a_contacts_push_on_a_thread_is_a_column_on_its_normal() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/cases");
    let sc = involve_scene::Scene::load(root.join("screw_contact_heavy/scene.json")).unwrap();
    let mut sol = solver(&sc);
    sol.advance_until(0.15, &mut |_: &Solver| None).unwrap();
    let md = sol.model.clone();
    let (nq, h) = (md.nq(), md.h);
    let screw = md.bodies.iter().position(|b| b.name == "Screw").unwrap();
    let fi = md.fric.iter().position(|f| f.body == screw).unwrap();
    let fr = &md.fric[fi];
    let th = fr.thread.as_ref().unwrap();
    let ctx = super::Ctx {
        free: (0..nq).collect(),
        presi: Vec::new(),
        qp: Vec::new(),
        vp: vec![0.0; nq],
        h,
        t1: sol.t + h,
        gref: Vec::new(),
        mom0: Vec::new(),
    };
    let mut x = sol.v.clone();
    for block in [
        &sol.s, &sol.lam, &sol.ff, &sol.rz, &sol.lc, &sol.fl, &sol.lp, &sol.lk, &sol.fk, &sol.ll,
        &sol.lf,
    ] {
        x.extend_from_slice(block);
    }
    let n = x.len();
    let row = nq + md.ns + md.stops.len() + fi;
    let kb = n - 3 * md.laws.len() - 3 * md.contacts.len();
    let (_, jm, ev) = sol.system(&x, &ctx).unwrap();
    assert_eq!(ev.tpush.len(), 1, "the screw's thread is pushed");
    let tp = &ev.tpush[0];
    let lk = x[kb];
    assert!(lk > 0.0, "the tip pushes");
    let per = fr.mu * th.per_normal();
    let want_nf = fr.drag + per * (tp.n0 + lk * th.cos).abs();
    println!(
        "the bound {:.12e} against mu_eff |n0 + lk cos(lambda)| / sin(lambda) = {want_nf:.12e} \
         (n0 {:.9}, lk {lk:.9})",
        ev.nf[fi], tp.n0
    );
    assert!(
        (ev.nf[fi] - want_nf).abs() <= 1e-12 * want_nf,
        "the bound {} against {want_nf}",
        ev.nf[fi]
    );
    // the slip raising: ff at -bound, the row r = ff - nmax sgn with sgn -1
    assert!(
        (x[row] + ev.nf[fi]).abs() <= 1e-6 * ev.nf[fi],
        "the thread slides at its bound: ff {} against -{}",
        x[row],
        ev.nf[fi]
    );
    let col = jm[row * n + kb];
    let d = 1e-6 * lk;
    let at = |sol: &mut Solver, l: f64| {
        let mut y = x.clone();
        y[kb] = l;
        sol.system(&y, &ctx).unwrap().0[row]
    };
    let fd = (at(&mut sol, lk + d) - at(&mut sol, lk - d)) / (2.0 * d);
    let want = fr.mu * th.cos / th.sin;
    println!(
        "the slip row's column on lk {col:.12e}, its central difference {fd:.12e}, mu_eff \
         cos(lambda) / sin(lambda) = {want:.12e}"
    );
    assert!(
        (col - fd).abs() <= 1e-6 * fd.abs(),
        "the column {col} against its difference {fd}"
    );
    assert!(
        (col - want).abs() <= 1e-9 * want && (fd - want).abs() <= 1e-9 * want,
        "the column {col} and its difference {fd} against mu_eff cot(lambda) = {want}"
    );
}

/// `tests/cases/screw_contact_heavy`'s text with the motor's duty from
/// 0.06 s reversed (the screw lowering its ram), the ram's mass `mass`, and,
/// with `bumper` (N s/m), its contact replaced by a bumper of the exhibit's
/// control's form: 2e7 N/m from inside the screw's tip to the ram's foot,
/// laid at the load's push.
fn lowering(mass: f64, bumper: Option<f64>) -> involve_scene::Scene {
    involve_scene::Scene::parse(&lowering_text(mass, bumper), None).unwrap()
}

/// `lowering`'s scene with a fixed body `Far` and a contact `spare` from the screw's tip to
/// Far's face a metre above it, listed before `lift`: it never closes, the screw lowering away
/// from it (rung AM.10, attempt 6).
fn lowering_with_spare(mass: f64) -> involve_scene::Scene {
    let t = lowering_text(mass, None)
        .replacen(
            "\"bodies\": [",
            "\"bodies\": [{\"name\": \"Far\", \"kind\": \"fixed\", \"position\": [0, 0, 1.04], \
             \"guides\": [{\"kind\": \"face\", \"name\": \"roof\", \"point\": [0, 0, 0], \
             \"normal\": [0, 0, -1], \"u\": [1, 0, 0], \"u0\": -0.008, \"u1\": 0.008, \"v0\": \
             -0.008, \"v1\": 0.008}]},",
            1,
        )
        .replacen(
            "\"contacts\": [",
            "\"contacts\": [{\"name\": \"spare\", \"body_a\": \"Screw\", \"guide_a\": \"tip\", \
             \"body_b\": \"Far\", \"guide_b\": \"roof\", \"mu\": 0.0},",
            1,
        );
    involve_scene::Scene::parse(&t, None).unwrap()
}

fn lowering_text(mass: f64, bumper: Option<f64>) -> String {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/cases");
    let text = std::fs::read_to_string(root.join("screw_contact_heavy/scene.json")).unwrap();
    let mut t = text
        .replace("0.06,\n     1\n", "0.06,\n     -1\n")
        .replace("0.3,\n     1\n", "0.3,\n     -1\n")
        .replace("\"mass\": 50.0", &format!("\"mass\": {mass:?}"));
    assert_eq!(
        t.matches("-1\n").count(),
        text.matches("-1\n").count() + 2,
        "the duty reversed"
    );
    if let Some(c) = bumper {
        // version 19 (rung AN.6): the contacts and the forces are top-level
        // sections, the contacts' list closed at the top level's indent
        let at = t.find("\"contacts\": [").unwrap();
        let end = at + t[at..].find("\n ]").unwrap() + "\n ]".len();
        t.replace_range(at..end, "\"contacts\": []");
        assert!(t.contains("\"scenario\": {") && !t.contains("\"forces\""));
        t = t.replacen(
            "\"scenario\": {",
            &format!(
                "\"forces\": [{{\"name\": \"lift\", \"kind\": \"bumper\", \
                 \"body_a\": \"Screw\", \"point_a\": [0, 0, 0.03], \"body_b\": \"Ram\", \
                 \"point_b\": [0, 0, 0], \"stiffness\": 2e7, \"damping\": {c:?}, \"preload\": \
                 360.0, \"size\": 0.008}}],\n \"scenario\": {{"
            ),
            1,
        );
    }
    t
}

/// Rung AM.10, attempt 2 (attempt 1's verifier's defect 1): the bound of a
/// contact's push in a thread's normal.  With the push a column of the step,
/// the ram's mass is in the thread's normal while the contact is closed, so
/// the thread is a screw of mass m + M inside or outside the model's
/// Painleve bound (`thread_fric`), which fails past
/// `M* = I (1 + mu_eff tan(lambda)) / (r^2 tan(lambda) (mu_eff - tan(lambda))) - m`
/// (3.365 kg on the case's screw; the design check's WARN,
/// `a_screw_loaded_through_a_contact_past_its_painleve_bound_is_warned`).
/// The case's screw lowering its ram (the duty -1 from 0.06 s), at every
/// step from 0.105 s:
///
/// - a ram of M* / 2 (inside the bound) lowers steady: the tip's normal W,
///   the thread's friction on the travel `mu_eff N / sin(lambda)` with N = W
///   / (cos(lambda) (1 + `mu_eff` tan(lambda))) (611.159584 N), the rate the
///   motor's line at the lowering torque W r tan(phi - lambda);
/// - the case's 50 kg (outside) does not: the contact opens, the WARN's
///   prediction (should the step ever settle it, this fails and the WARN
///   and the page are to be changed with it);
/// - a bumper with the exhibit's control's damping in the contact's place
///   lowers the 50 kg steady at the same friction and rate: its push a
///   force of the gap, the ram's mass is not in the thread's normal.
#[test]
fn a_screw_lowering_through_a_contact_holds_inside_its_painleve_bound() {
    use std::f64::consts::PI;
    let sc = lowering(50.0, None);
    let md = Model::new(&sc, None).unwrap();
    let screw = md.bodies.iter().position(|b| b.name == "Screw").unwrap();
    let fi = md.fric.iter().position(|f| f.body == screw).unwrap();
    let th = md.fric[fi].thread.unwrap();
    let mu = md.fric[fi].mu;
    let qs = md.bodies[screw].dof().unwrap();
    let b = &md.bodies[screw];
    let p = 2.0 * PI / md.bodies[screw].turn().unwrap().abs();
    let r = p / (2.0 * PI * th.tan);
    let i = (b.gmass - b.mass) * (p / (2.0 * PI)).powi(2);
    let star = i * (1.0 + mu * th.tan) / (r * r * th.tan * (mu - th.tan)) - b.mass;
    let w = 360.0;
    let friction = mu * w / (th.cos * (1.0 + mu * th.tan)) / th.sin;
    let torque = w * r * (mu.atan() - th.tan.atan()).tan();
    let motor = md.motor[qs].as_ref().unwrap();
    let (stall, w0) = (motor.stall, motor.w0);
    let rate = -w0 * (1.0 - torque / stall) * p / (2.0 * PI);
    println!(
        "M* {star:.6} kg; lowering: friction {friction:.9} N, torque {torque:.9} N m, rate \
         {rate:.12} m/s"
    );
    assert!((star - 3.365_187).abs() < 1e-6, "{star}");
    // every step from 0.105 s: (the tip's normal, or none for a bumper; the thread's
    // friction; the screw's rate)
    let walk = |sc: &involve_scene::Scene| {
        let mut sol = solver(sc);
        let mut rows: Vec<(Option<f64>, f64, f64)> = Vec::new();
        sol.advance_until(0.15, &mut |s: &Solver| {
            if s.t >= 0.105 {
                rows.push((s.lk.first().copied(), s.ff[fi], s.v[qs]));
            }
            None
        })
        .unwrap();
        rows
    };
    let inside = walk(&lowering(star / 2.0, None));
    let worst = |rows: &[(Option<f64>, f64, f64)], k: usize, want: f64| {
        rows.iter()
            .map(|x| [x.0.unwrap_or(f64::NAN), x.1, x.2][k] - want)
            .fold(0.0_f64, |a, d| if d.abs() > a.abs() { d } else { a })
    };
    let (dn, df, dv) = (
        worst(&inside, 0, w),
        worst(&inside, 1, friction),
        worst(&inside, 2, rate),
    );
    println!(
        "inside, {:.4} kg: {} steps, the normal off by {dn:.3e} N, the friction by {df:.3e} N, \
         the rate by {dv:.3e} m/s",
        star / 2.0,
        inside.len()
    );
    assert!(inside.len() > 400);
    assert!(
        dn.abs() <= 1e-9 * w && df.abs() <= 1e-9 * friction && dv.abs() <= 1e-12,
        "{dn} {df} {dv}"
    );
    let outside = walk(&sc);
    let opens = outside
        .windows(2)
        .filter(|x| x[0].0.unwrap_or(0.0) > 0.0 && x[1].0.unwrap_or(0.0) <= 0.0)
        .count();
    let far = worst(&outside, 0, w);
    println!(
        "outside, 50 kg: {opens} opens over {} steps, the normal off by up to {far:.3e} N",
        outside.len()
    );
    assert!(opens > 0 && far.abs() > w / 2.0, "{opens} {far}");
    let bumped = walk(&lowering(50.0, Some(4e4)));
    let (df, dv) = (worst(&bumped, 1, friction), worst(&bumped, 2, rate));
    println!(
        "a damped bumper, 50 kg: {} steps, the friction off by {df:.3e} N, the rate by {dv:.3e} \
         m/s",
        bumped.len()
    );
    assert!(
        df.abs() <= 1e-8 * friction && dv.abs() <= 1e-12,
        "{df} {dv}"
    );
}

/// Rung AM.10, attempt 3 (attempt 2's verifier's defect 1): past its
/// Painleve bound with the ram's mass in it (`M*`, the test above), a screw
/// lowering its ram through a closed contact has no rigid step at a fine
/// step: at the scene's step over 8 the step with the push a column of its
/// own, its rescue and its regularized step all failed at the halving's
/// floor at the thread's breakaway (0.0509 s), and the run stopped where
/// 1.26.0, reading the push a step late, ran it.  The floor's last try
/// (`Solver::lag_push`) solves such a step with the push of the step
/// before: the case's 50 kg and a 20 kg ram, both past `M*`, at
/// `STEP / 8`, run past the breakaway to 0.08 s, each with at least one
/// step counted in `push_lagged` (red with the try taken out: the stop,
/// "the step does not converge ... the friction row of body \"Screw\"").
/// Inside the bound and at the scene's step none is (the test above's
/// runs and `screw_contact_heavy`'s, which never reach the floor's stop).
#[test]
fn a_screw_lowering_past_its_bound_at_a_fine_step_runs_on_the_push_of_the_step_before() {
    for mass in [50.0, 20.0] {
        let mut sc = lowering(mass, None);
        let h = involve_geom::consts::STEP / 8.0;
        sc.tendons.as_mut().unwrap().settings.step = Some(h);
        // as the binary runs it: the regularized step's transition rates over the scenario's
        // duration (`run::prepare`'s span), which decides whether that step solves at the floor
        let mut sol = solver(&sc);
        sol.span = sc.scenario.duration;
        let r = sol.advance_until(0.08, &mut |_: &Solver| None);
        let c = sol.counters;
        println!(
            "{mass} kg at h = {h:e} s: t = {:.6} s, {} steps, {} halved, {} regularized, {} on the \
             push of the step before, {:?}",
            sol.t,
            c.steps,
            c.halvings,
            c.regularized,
            c.push_lagged,
            r.as_ref().err()
        );
        assert!(r.is_ok() && sol.t >= 0.08 - h, "{mass} kg: {r:?}");
        assert!(c.push_lagged > 0, "{mass} kg: no step on the lagged push");
        // the first such step booked for the run's summary.md line and `push_lagged` event
        // (attempt 5): within the run, at the halving's floor, on the screw and its contact
        let first = sol.push_lag_first.as_ref().unwrap();
        let floor = h / f64::from(1u32 << involve_geom::consts::HALVINGS);
        assert!(first.t > 0.0 && first.t <= 0.08, "{first:?}");
        assert!((first.h - floor).abs() <= 1e-12 * floor, "{first:?}");
        assert_eq!(
            first.pushed,
            Some(("Screw".to_string(), "lift".to_string()))
        );
    }
}

/// Rung AM.10, attempt 6 (attempt 5's verifier's defect 1): the lagged push's first step names
/// the contact `contact_push` summed on the thread's body, not the first contact with an end on
/// it.  The test above's 50 kg lowering at `STEP / 8` with an open contact `spare` on the
/// screw's tip listed before `lift` (`lowering_with_spare`): `spare` never closes (no normal
/// force at any committed step), the run takes the lagged try as without it, and the first step
/// names `lift` (attempt 5 named `spare`, the verifier's probe through the binary).
#[test]
fn the_lagged_push_names_the_contact_pushing_the_screw_not_an_open_one_listed_first() {
    let sc = lowering_with_spare(50.0);
    let h = involve_geom::consts::STEP / 8.0;
    let mut sc = sc;
    sc.tendons.as_mut().unwrap().settings.step = Some(h);
    let mut sol = solver(&sc);
    sol.span = sc.scenario.duration;
    let names: Vec<&str> = sol.model.contacts.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names, ["spare", "lift"], "spare listed first");
    let spare = 0;
    let mut spare_max = 0.0_f64;
    let r = sol.advance_until(0.08, &mut |s: &Solver| {
        spare_max = spare_max.max(s.lk.get(spare).copied().unwrap_or(0.0).abs());
        None
    });
    let c = sol.counters;
    let first = sol.push_lag_first.clone();
    println!(
        "with spare: t = {:.6} s, {} on the push of the step before, spare's largest normal {} N, \
         first {first:?}",
        sol.t, c.push_lagged, spare_max
    );
    assert!(r.is_ok() && sol.t >= 0.08 - h, "{r:?}");
    assert!(c.push_lagged > 0, "no step on the lagged push");
    assert!(spare_max == 0.0, "spare closed: {spare_max} N");
    let first = first.unwrap();
    assert_eq!(
        first.pushed,
        Some(("Screw".to_string(), "lift".to_string()))
    );
}

/// Rung AM.10, attempt 6 (attempt 5's verifier's note 6): under `strict` the halving floor's
/// last try is withheld as the regularized step is, and the stop says so where the try was
/// reachable: the 50 kg lowering at `STEP / 8` stops at the thread's breakaway with
/// `STRICT_STOP` and then `STRICT_LAG` (a stop on a scene with no contact on a screw has
/// `STRICT_STOP` alone, `pushes_thread` false there), and no step on the lagged push.
#[test]
fn a_strict_stop_where_the_lagged_push_was_reachable_says_it_was_withheld() {
    let mut sc = lowering(50.0, None);
    let h = involve_geom::consts::STEP / 8.0;
    let st = &mut sc.tendons.as_mut().unwrap().settings;
    st.step = Some(h);
    st.strict = true;
    let mut sol = solver(&sc);
    sol.span = sc.scenario.duration;
    let r = sol.advance_until(0.08, &mut |_: &Solver| None);
    let msg = match r {
        Err(Error::Tendon(m)) => m,
        other => panic!("no stop under strict: {other:?}"),
    };
    println!("strict: {msg}");
    assert_eq!(sol.counters.push_lagged, 0);
    let at = msg.find(STRICT_STOP).unwrap_or_else(|| panic!("{msg}"));
    assert!(
        msg[at + STRICT_STOP.len()..].starts_with(STRICT_LAG),
        "{msg}"
    );
}
