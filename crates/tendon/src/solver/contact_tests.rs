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

use super::{ContactEval, Solver};
use crate::model::Model;

/// A tendon scene around `bodies` and `scenario` (its `contacts`, `stops`,
/// `loads`), with the one cable every tendon scene needs, slack between two
/// fixed points far from everything.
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
