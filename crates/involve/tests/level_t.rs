//! Level T (the Python ladder's `tests/test_levelT.py`, rungs T.1 and T.2)
//! as Rust tests over the binary's outputs: the same thirty tests, one Rust
//! test each (a parametrised Python test is one Rust test per parameter),
//! the same tolerances and the same derivations (rung V.0 of GOAL.md).
//!
//! Each test runs `involve run` on the frozen scene the Python test built
//! (`reference/T1/<run>/scene.json`, `reference/T2/r4_*`: the scene the
//! freeze wrote from the same builder), reads tendon.npz, events.csv and
//! summary.md, derives its expected value from the scene exactly as the
//! Python test did (the geometry, masses, stiffness and friction table, the
//! analytic hang, capstan, tackle, drum and stop answers), checks that
//! derivation equals the figure the freeze recorded from the Python test
//! (`expected.json`, 1e-12 relative) and that each tolerance is the one the
//! freeze recorded, and asserts the run against it.  T.2's figures from
//! mk2's `mechanics` (the routes' lengths at f 0 and 1, `windings_at`,
//! `_solve_cascade`'s tensions) cannot be derived without that design code:
//! they are read from `reference/T2/r4_stroke/expected.json`, where the
//! freeze wrote them from it, with the Python test's derivation around
//! them carried here.
//!
//! Where the Python test called into the Python engine instead of reading
//! a run (`TendonSolver.tstate()` every output frame, `sol.energy()`), the
//! same quantity is read from the binary's tendon.npz, which holds that
//! state at every output frame (`trajectory` format 1).  Where it ran
//! `run.run` (the start checks first: stop, work, faults) the binary runs
//! as `involve run`; where it ran `run_tendon` (T.2) as `involve run
//! --no-check`.  CPU budgets are held on the binary's wall time, which is
//! no less than its CPU for one serial run.
//!
//! Skipped in the fast tier (no `reference/`).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

mod common;

use std::f64::consts::PI;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use common::{
    NEWTON_TOL, Run, add, amax, argmax, arr, body, cable0, cross, dot, least_squares_ratio, mean,
    mu, norm, num, obj, path, pick, polyfit, read_json, reference, run_once, same, scale, st, sub,
    tolerance_is, v3, vmax,
};
use involve_scene::json::{Json, loads};

// -- tolerances (test_levelT.py's, each with its reason; checked against the freeze's table) ----------
/// A static answer within 10 Newton residuals' worth of stretch: "exact".
const STATIC_STRETCHES: f64 = 10.0;
/// The tension ratio across a slipping node: the bound itself, to the residual.
const SLIP_RATIO_TOL: f64 = 1e-6;
/// The capstan Atwood's acceleration (0.1 %, the ladder's analytic-case tolerance).
const ACC_TOL: f64 = 1e-3;
/// 0.1 %: rung 1.1 / calibration 2's motion tolerance.
const RATE_TOL: f64 = 1e-3;
/// 0.1 %: calibration 2's tension tolerance.
const FORCE_TOL: f64 = 1e-3;
/// 0.1 %: calibration 3's payout tolerance.
const PAYOUT_TOL: f64 = 1e-3;
/// 0.1 % of the energy put in.
const WORK_TOL: f64 = 1e-3;
/// 0.1 %: an answer between half and double the step.
const STEP_TOL: f64 = 1e-3;
/// m: the stop's face to the step's resolution (`NEWTON_TOL` over the stop's scale).
const STOP_SETTLE: f64 = 1e-9;
/// m: A.1 / rung 4.4 - every section in step within 1 mm at every output.
const T2_IN_STEP: f64 = 1e-3;
/// m: rung 4.4's payout / intake tolerance.
const T2_WINDING_TOL: f64 = 0.5e-3;
/// The cruise's tensions against _`solve_cascade` (rung T.2's bound).
const T2_TENSION_TOL: f64 = 0.04;
/// Of L.travel: a gap to 4.4a's particle stroke past this is investigated (fails).
const T2_PARTICLE_GAP: f64 = 0.05;
/// Of `L.run_hub_tension`: rung 4.4's 'strings slack during the extension'.
const T2_STRING_SLACK: f64 = 0.01;
/// s: the stroke's solve, the rung's 'a stroke in under a minute'.
const T2_CPU: f64 = 60.0;

// -- the scene builder's constants (levelT.py) the tests read windows with ------------------------
/// The cord's material in every friction pair (levelT.CORD).
const CORD: &str = "cord";
/// s: the calibrations' step (levelT.STEP; `test_T_1_step` halves and doubles it).
const STEP: f64 = 1e-4;
/// s: the tackle's drum ramp (`levelT.TK_RAMP`).
const TK_RAMP: f64 = 0.05;
/// s: the drum's ramp and its still end (`levelT.DR_RAMP`, `DR_SETTLE`).
const DR_RAMP: f64 = 0.05;
/// s: the drum still at the end this long (`levelT.DR_SETTLE`).
const DR_SETTLE: f64 = 0.1;
/// s: the work scene's drum ramp (`levelT.WK_RAMP`).
const WK_RAMP: f64 = 0.08;

fn t1(name: &str) -> Option<(PathBuf, Json)> {
    let root = reference()?;
    let dir = root.join("T1").join(name);
    let expected = read_json(&dir.join("expected.json"));
    for (k, v) in [
        ("STATIC_STRETCHES", STATIC_STRETCHES),
        ("SLIP_RATIO_TOL", SLIP_RATIO_TOL),
        ("ACC_TOL", ACC_TOL),
        ("RATE_TOL", RATE_TOL),
        ("FORCE_TOL", FORCE_TOL),
        ("PAYOUT_TOL", PAYOUT_TOL),
        ("WORK_TOL", WORK_TOL),
        ("STEP_TOL", STEP_TOL),
        ("STOP_SETTLE", STOP_SETTLE),
        ("NEWTON_TOL", NEWTON_TOL),
        ("T2_IN_STEP", T2_IN_STEP),
        ("T2_WINDING_TOL", T2_WINDING_TOL),
        ("T2_TENSION_TOL", T2_TENSION_TOL),
        ("T2_PARTICLE_GAP", T2_PARTICLE_GAP),
        ("T2_STRING_SLACK", T2_STRING_SLACK),
        ("T2_CPU", T2_CPU),
    ] {
        tolerance_is(&expected, k, v);
    }
    Some((dir.join("scene.json"), expected))
}

/// `simulate(sc, step)`'s frames, or `run.run`'s: the binary's run of the scene.
fn sim(scene: &Path) -> Arc<Run> {
    run_once(scene, &[])
}

/// The turn (rad) a cord makes round the cylinder (centre C, axis, radius
/// R) coming from `P_in` and leaving for `P_out`, turning positively about the
/// axis: each point's tangent direction, then the angle from the arriving
/// direction to the leaving one about the axis, in [0, 2 pi)
/// (`test_levelT.tangent_turn`, written from the construction).
#[expect(
    clippy::many_single_char_names,
    reason = "a test's quantities, named as in its derivation"
)]
fn tangent_turn(c: [f64; 3], axis: [f64; 3], r: f64, p_in: [f64; 3], p_out: [f64; 3]) -> f64 {
    let a = scale(1.0 / norm(axis), axis);
    let tangent = |p: [f64; 3], arriving: bool| -> [f64; 3] {
        let d = sub(p, c);
        let d = sub(d, scale(dot(d, a), a));
        let rho = norm(d);
        for sgn in [1.0, -1.0] {
            let ang = sgn * (r / rho).acos();
            let dh = scale(1.0 / rho, d);
            let t = scale(r, add(scale(ang.cos(), dh), scale(ang.sin(), cross(a, dh))));
            let u = if arriving { sub(t, d) } else { sub(d, t) };
            let u = scale(1.0 / norm(u), u);
            if dot(cross(a, t), u) > 0.0 {
                return u;
            }
        }
        panic!("no tangent");
    };
    let (ui, uo) = (tangent(p_in, true), tangent(p_out, false));
    dot(cross(ui, uo), a)
        .atan2(dot(ui, uo))
        .rem_euclid(2.0 * PI)
}

fn gravity(sc: &Json) -> [f64; 3] {
    v3(path(sc, &["scenario", "gravity"]))
}

fn mass(sc: &Json, b: &str) -> f64 {
    num(path(body(sc, b), &["mass"]))
}

// -- (1) hang ---------------------------------------------------------------------------------------

fn hang(gname: &str) {
    let Some((scene, ex)) = t1(&format!("hang_{gname}")) else {
        return;
    };
    let r = sim(&scene);
    let sc = &r.scene;
    let load = body(sc, "Load");
    let cab = cable0(sc);
    let nodes = arr(path(cab, &["nodes"]));
    let l = norm(sub(
        v3(path(load, &["position"])),
        v3(path(&nodes[0], &["point"])),
    ));
    let g = norm(gravity(sc));
    let ea = num(path(cab, &["EA"]));
    let expect = mass(sc, "Load") * g * l / ea;
    same("laid length", l, num(path(&ex, &["laid_length"])));
    same("stretch", expect, num(path(&ex, &["stretch"])));
    let q = *r.dof("q", "Load").last().unwrap();
    let tol = STATIC_STRETCHES * NEWTON_TOL * l / ea;
    println!(
        "hang {gname}: stretch {q:.12e} m, expected {expect:.12e}, err {:.3e} (tol {tol:.1e})",
        q - expect
    );
    assert!((q - expect).abs() <= tol);
    assert!(
        (r.a("tension").last()[0] - mass(sc, "Load") * g).abs() <= STATIC_STRETCHES * NEWTON_TOL
    );
}

#[test]
fn t_1_hang_down() {
    hang("down");
}
#[test]
fn t_1_hang_sideways() {
    hang("sideways");
}
#[test]
fn t_1_hang_oblique() {
    hang("oblique");
}

// -- (2) capstan -----------------------------------------------------------------------------------

/// The wrap angle from the scene's geometry: the post's centre, axis and
/// radius, the masses' cord ends, the extra turns.
fn capstan_theta(sc: &Json) -> f64 {
    let nodes = arr(path(cable0(sc), &["nodes"]));
    let w = &nodes[1];
    let p1 = add(
        v3(path(body(sc, "M1"), &["position"])),
        v3(path(&nodes[0], &["point"])),
    );
    let p2 = add(
        v3(path(body(sc, "M2"), &["position"])),
        v3(path(&nodes[2], &["point"])),
    );
    let turns = w.get("turns").map_or(0.0, num);
    tangent_turn(
        v3(path(w, &["point"])),
        v3(path(w, &["axis"])),
        num(path(w, &["radius"])),
        p1,
        p2,
    ) + 2.0 * PI * turns
}

/// (theta, e^(mu theta), mass 1's acceleration while it slips): the capstan
/// Atwood's for an extensible cord, by fixed point from the inextensible
/// answer (`test_levelT.capstan_expect`, its docstring's derivation).
fn capstan_expect(sc: &Json) -> (f64, f64, f64) {
    let th = capstan_theta(sc);
    let post = st(body(sc, "Post"), "material");
    let e = (mu(sc, CORD, post) * th).exp();
    let (m1, m2) = (mass(sc, "M1"), mass(sc, "M2"));
    let ea = num(path(cable0(sc), &["EA"]));
    let g = -gravity(sc)[2];
    let gs = g * dot(v3(path(body(sc, "M2"), &["axis"])), [0.0, 0.0, -1.0]);
    let (mut e1, mut e2, mut w) = (0.0, 0.0, 0.0);
    for _ in 0..100 {
        w = (m1 * g - e * m2 * gs) / (m1 * (1.0 + e1) + e * m2 * (1.0 + e2));
        let t2 = m2 * (gs + (1.0 + e2) * w);
        e1 = e * t2 / ea;
        e2 = t2 / ea;
    }
    (th, e, w * (1.0 + e1))
}

/// 2 x the leading coefficient of a quadratic fit of M1's travel over the
/// run's second half.
fn capstan_answer(r: &Run) -> f64 {
    let t = r.frame_times();
    let dur = num(path(&r.scene, &["scenario", "duration"]));
    let k: Vec<bool> = t.iter().map(|&x| x >= 0.5 * dur).collect();
    let q1 = r.dof("q", "M1");
    2.0 * polyfit(&pick(&t, &k), &pick(&q1, &k), 2)[0]
}

#[expect(
    clippy::many_single_char_names,
    reason = "a test's quantities, named as in its derivation"
)]
fn capstan(case: &str, m: &str) {
    for factor in ["0.99", "1.01"] {
        let Some((scene, ex)) = t1(&format!("capstan_{case}_mu{m}_x{factor}")) else {
            return;
        };
        let r = sim(&scene);
        let (th, e, a) = capstan_expect(&r.scene);
        same("theta", th, num(path(&ex, &["theta"])));
        same("capacity", e, num(path(&ex, &["capacity"])));
        if factor == "1.01" {
            // the freeze recorded the slipping case's acceleration only (holding, there is none)
            same("acceleration", a, num(path(&ex, &["acceleration"])));
        }
        let acc = capstan_answer(&r);
        let (t1_, t2_) = (r.a("tension").col(0), r.a("tension").col(1));
        let slide = r.a("slide").col(0);
        let theta = r.a("theta").last()[1];
        let n = t1_.len() - 1;
        println!(
            "capstan {case} mu {m} x{factor}: theta {:.6} deg (solver {:.6}), e {e:.6}, ratio end {:.8}, slide {:.3e} m, \
             acc {acc:.6} expected {a:.6}",
            th.to_degrees(),
            theta.to_degrees(),
            t1_[n] / t2_[n],
            slide[n]
        );
        assert!((theta - th).abs() < 1e-9);
        if factor == "0.99" {
            assert!(amax(&slide) < 1e-12);
            assert!(
                t1_.iter()
                    .zip(&t2_)
                    .all(|(a, b)| *a <= e * b * (1.0 + SLIP_RATIO_TOL))
            );
        } else {
            assert!(slide[n] > 1e-3);
            assert!((t1_[n] / t2_[n] / e - 1.0).abs() < SLIP_RATIO_TOL);
            assert!((acc / a - 1.0).abs() < ACC_TOL);
        }
    }
}

#[test]
fn t_1_capstan_120_0_1() {
    capstan("120", "0.1");
}
#[test]
fn t_1_capstan_120_0_3() {
    capstan("120", "0.3");
}
#[test]
fn t_1_capstan_180_0_1() {
    capstan("180", "0.1");
}
#[test]
fn t_1_capstan_180_0_3() {
    capstan("180", "0.3");
}
#[test]
fn t_1_capstan_540_0_1() {
    capstan("540", "0.1");
}
#[test]
fn t_1_capstan_540_0_3() {
    capstan("540", "0.3");
}

// -- (3) tackle -------------------------------------------------------------------------------------

/// (rate, `T_fixed`, `T_drum`): the drum's intake over the block's rise
/// (least-squares slope) and the strands' mean tensions, past the ramp.
fn tackle_answer(r: &Run) -> (f64, f64, f64) {
    let t = r.frame_times();
    let k: Vec<bool> = t.iter().map(|&x| x >= TK_RAMP + 0.1).collect();
    let qb = pick(&r.dof("q", "Block"), &k);
    let taken = pick(&r.a("wound").col(0), &k);
    let rate = least_squares_ratio(&qb, &taken);
    let tf = mean(&pick(&r.a("tension").col(0), &k));
    let td = mean(&pick(&r.a("tension").col(1), &k));
    (rate, tf, td)
}

fn tackle(m: &str) {
    let Some((scene, ex)) = t1(&format!("tackle_mu{m}")) else {
        return;
    };
    let r = sim(&scene);
    let sc = &r.scene;
    let nodes = arr(path(cable0(sc), &["nodes"]));
    let w = &nodes[1];
    let take = add(
        v3(path(body(sc, "Drum"), &["position"])),
        [-num(path(&nodes[2], &["radius"])), 0.0, 0.0],
    );
    let th = tangent_turn(
        v3(path(w, &["point"])),
        v3(path(w, &["axis"])),
        num(path(w, &["radius"])),
        v3(path(&nodes[0], &["point"])),
        take,
    );
    let e = (mu(sc, CORD, st(body(sc, "Block"), "material")) * th).exp();
    let wgt = mass(sc, "Block") * -gravity(sc)[2];
    let (rate, tf, td) = tackle_answer(&r);
    // rate 2 for an inextensible cord; this one's strands are at eps = T / EA, the drum's winding at
    // the strain it was laid at (the drum strand's): exactly rate = 2 + (eps_d - eps_f) / (1 + eps_f)
    let ea = num(path(cable0(sc), &["EA"]));
    let (ef, ed) = (wgt / (1.0 + e) / ea, wgt * e / (1.0 + e) / ea);
    let rate_x = 2.0 + (ed - ef) / (1.0 + ef);
    same("theta", th, num(path(&ex, &["theta"])));
    same("capacity", e, num(path(&ex, &["capacity"])));
    same("rate", rate_x, num(path(&ex, &["rate"])));
    same(
        "W / T_drum",
        1.0 + 1.0 / e,
        num(path(&ex, &["weight_over_drum_tension"])),
    );
    println!(
        "tackle mu {m}: theta {:.6} deg, rate {rate:.7} expected {rate_x:.7}, W / T_drum {:.7} expected {:.7}, \
         T_drum / T_fixed {:.7} expected {e:.7}",
        th.to_degrees(),
        wgt / td,
        1.0 + 1.0 / e,
        td / tf
    );
    assert!((rate / rate_x - 1.0).abs() < RATE_TOL);
    assert!(((wgt / td) / (1.0 + 1.0 / e) - 1.0).abs() < FORCE_TOL);
    assert!(((td / tf) / e - 1.0).abs() < FORCE_TOL);
}

#[test]
fn t_1_tackle_mu0() {
    tackle("0");
}
#[test]
fn t_1_tackle_mu0_2() {
    tackle("0.2");
}

// -- (4) drum ---------------------------------------------------------------------------------------

/// (payout: rest length off the drum from the mass's place and the
/// groove's walk; the window's drive torque; the tension's moment about the
/// axis) - `test_levelT.drum_answer`.
#[expect(
    clippy::many_single_char_names,
    reason = "a test's quantities, named as in its derivation"
)]
fn drum_answer(r: &Run) -> (f64, Vec<f64>, Vec<f64>) {
    let sc = &r.scene;
    let cab = cable0(sc);
    let dn = &arr(path(cab, &["nodes"]))[0];
    let a = v3(path(dn, &["axis"]));
    let c = num(path(dn, &["pitch"])) / (2.0 * PI);
    let rad = num(path(dn, &["radius"]));
    let m = body(sc, "Mass");
    let phi = r.dof("q", "Drum");
    let drum_pos = v3(path(body(sc, "Drum"), &["position"]));
    // the take-off: where the mass's vertical line touches the drum's circle, walked along the axis
    // by the groove as the drum pays out (the wound helix's axial place falls by c per radian)
    let x0 = add(
        add(drum_pos, scale(rad, v3(path(dn, &["ref"])))),
        scale(num(path(dn, &["z"])) + c * num(path(dn, &["wound"])), a),
    );
    let qm = r.dof("q", "Mass");
    let (mpos, maxis) = (v3(path(m, &["position"])), v3(path(m, &["axis"])));
    let ea = num(path(cab, &["EA"]));
    let tension = r.a("tension").col(0);
    let n = phi.len();
    let mut xt = Vec::with_capacity(n);
    let mut span = Vec::with_capacity(n);
    let mut ell = Vec::with_capacity(n);
    for i in 0..n {
        let x = sub(x0, scale(c * phi[i], a));
        let p = add(mpos, scale(qm[i], maxis));
        let s = sub(p, x);
        xt.push(x);
        ell.push(norm(s));
        span.push(s);
    }
    let l0: Vec<f64> = (0..n).map(|i| ell[i] / (1.0 + tension[i] / ea)).collect();
    let payout = l0[n - 1] - l0[0];
    let t = r.frame_times();
    let dur = num(path(sc, &["scenario", "duration"]));
    let tau_all = r.dof("drive", "Drum");
    let (mut tau, mut moment) = (Vec::new(), Vec::new());
    for i in 0..n {
        if t[i] > DR_RAMP + 0.05 && t[i] < dur - DR_SETTLE - DR_RAMP - 0.02 {
            let u = scale(1.0 / ell[i], span[i]);
            let lever = sub(xt[i], drum_pos);
            moment.push(dot(cross(lever, scale(tension[i], u)), a));
            tau.push(tau_all[i]);
        }
    }
    (payout, tau, moment)
}

fn drum(tag: &str) {
    let Some((scene, ex)) = t1(&format!("drum_{tag}")) else {
        return;
    };
    let r = sim(&scene);
    let sc = &r.scene;
    let cab = cable0(sc);
    let dn = &arr(path(cab, &["nodes"]))[0];
    let drives = arr(path(sc, &["drives"]));
    let tab = arr(path(&drives[0], &["angle"]));
    let n = (num(&arr(&tab[tab.len() - 1])[1]) - num(&arr(&tab[0])[1])) / (2.0 * PI);
    let expect = n * (2.0 * PI * num(path(dn, &["radius"]))).hypot(num(path(dn, &["pitch"])))
        / (1.0 + num(path(cab, &["pretension"])) / num(path(cab, &["EA"])));
    same("turns", n, num(path(&ex, &["turns"])));
    same("payout", expect, num(path(&ex, &["payout"])));
    let (payout, tau, moment) = drum_answer(&r);
    let worst = amax(
        &tau.iter()
            .zip(&moment)
            .map(|(t, m)| t / -m - 1.0)
            .collect::<Vec<_>>(),
    );
    println!(
        "drum {tag}: payout {payout:.9} m, expected {expect:.9} ({:.2e}); torque {:.9} N m, moment {:.9} ({worst:.2e})",
        payout / expect - 1.0,
        mean(&tau),
        mean(&moment)
    );
    assert!((payout / expect - 1.0).abs() < PAYOUT_TOL);
    // the drive holds the cord: its torque is minus the moment the tension makes
    assert!(worst < FORCE_TOL);
}

#[test]
fn t_1_drum_p0() {
    drum("p0mm");
}
#[test]
fn t_1_drum_p1_2mm() {
    drum("p1.2mm");
}

// -- (5) stop ---------------------------------------------------------------------------------------

/// The gap between the stop's faces at t = 0, from the faces' geometry:
/// face a's normal dotted with face b's point less face a's (world).
fn stop_gap0(sc: &Json) -> f64 {
    let s = &arr(path(sc, &["scenario", "stops"]))[0];
    let face = |b: &str, f: &str| -> Json {
        arr(path(body(sc, st(s, b)), &["guides"]))
            .iter()
            .find(|g| g.get("name").and_then(Json::as_str) == Some(st(s, f)))
            .expect("the stop's face")
            .clone()
    };
    let (fa, fb) = (face("body_a", "face_a"), face("body_b", "face_b"));
    let pa = add(
        v3(path(body(sc, st(s, "body_a")), &["position"])),
        v3(path(&fa, &["point"])),
    );
    let pb = add(
        v3(path(body(sc, st(s, "body_b")), &["position"])),
        v3(path(&fb, &["point"])),
    );
    dot(v3(path(&fa, &["normal"])), sub(pb, pa))
}

#[test]
fn t_1_stop() {
    let Some((scene, ex)) = t1("stop") else {
        return;
    };
    let r = sim(&scene);
    let sc = &r.scene;
    let g0 = stop_gap0(sc);
    let f = -num(&arr(&arr(path(&arr(path(sc, &["scenario", "loads"]))[0], &["force"]))[0])[3]);
    let load = mass(sc, "B") * -gravity(sc)[2] + f;
    same("gap0", g0, num(path(&ex, &["gap0"])));
    same("stop force", load, num(path(&ex, &["stop_force"])));
    let q = *r.dof("q", "B").last().unwrap();
    let (gap, force) = (r.a("stop_gap").last()[0], r.a("stop_force").last()[0]);
    println!(
        "stop: gap {g0:.9} m, travel {q:.12} m, err {:.3e}; force {force:.9} expected {load:.9}; events {:?}",
        q + g0,
        r.events
            .iter()
            .map(|e| e.monitor.as_str())
            .collect::<Vec<_>>()
    );
    assert!((q + g0).abs() < STOP_SETTLE);
    assert!(gap.abs() < STOP_SETTLE);
    assert!((force / load - 1.0).abs() < FORCE_TOL);
    assert!(r.a("tension").last()[0] == 0.0);
    assert!(
        !r.events
            .iter()
            .any(|e| e.monitor.starts_with("route_") || e.monitor.starts_with("joint_past"))
    );
}

// -- (6) work ---------------------------------------------------------------------------------------

/// The energy record's last frame by name (`sol.energy()` at the end).
fn energy(r: &Run) -> Vec<(String, f64)> {
    r.names("energy")
        .into_iter()
        .zip(r.a("energy").last().iter().copied())
        .collect()
}

fn e_of(e: &[(String, f64)], k: &str) -> f64 {
    e.iter()
        .find(|(n, _)| n == k)
        .unwrap_or_else(|| panic!("no energy {k}"))
        .1
}

#[test]
fn t_1_work() {
    let Some((scene, ex)) = t1("work") else {
        return;
    };
    let r = sim(&scene);
    let sc = &r.scene;
    let e = energy(&r);
    let diss = e_of(&e, "node") + e_of(&e, "damp") + e_of(&e, "slide");
    let out = diss + e_of(&e, "kinetic") + e_of(&e, "elastic") - e_of(&e, "start");
    let ein = e_of(&e, "in");
    println!(
        "work: {}; out {out:.9}, balance {:.2e} of the input",
        e.iter()
            .map(|(k, v)| format!("{k} {v:.9}"))
            .collect::<Vec<_>>()
            .join(", "),
        e_of(&e, "balance") / ein
    );
    assert!(ein > 0.0 && e_of(&e, "node") > 0.0 && e_of(&e, "slide") > 0.0);
    assert!((ein - out).abs() <= WORK_TOL * ein);
    // while it slides at steady speed: the fairlead's ratio and the rail's friction
    let t = r.frame_times();
    let dur = num(path(sc, &["scenario", "duration"]));
    let k: Vec<bool> = t
        .iter()
        .map(|&x| x > WK_RAMP + 0.1 && x < dur - WK_RAMP - 0.05)
        .collect();
    let mu_v = mu(sc, CORD, "fairlead");
    let cap = (mu_v * PI / 2.0).exp(); // the cord turns 90 deg at the via (block, via, drum side)
    same("via capacity", cap, num(path(&ex, &["via_capacity"])));
    let (tb, td) = (
        pick(&r.a("tension").col(0), &k),
        pick(&r.a("tension").col(1), &k),
    );
    assert!(
        amax(
            &td.iter()
                .zip(&tb)
                .map(|(d, b)| d / b / cap - 1.0)
                .collect::<Vec<_>>()
        ) < SLIP_RATIO_TOL
    );
    let fnorm = mu(sc, "slider", "rail") * mass(sc, "Block") * -gravity(sc)[2];
    same("rail friction", fnorm, num(path(&ex, &["rail_friction"])));
    let fr = pick(&r.a("friction").col(0), &k);
    assert!(amax(&fr.iter().map(|f| f.abs() / fnorm - 1.0).collect::<Vec<_>>()) < FORCE_TOL);
    assert!(!r.events.iter().any(|e| {
        ["route_", "joint_past", "cable_over"]
            .iter()
            .any(|p| e.monitor.starts_with(p))
    }));
}

// -- (7) the step ----------------------------------------------------------------------------------

/// Each case's answers from one run of its scene (`_answers`).
fn answers(case: &str, scene: &Path) -> Vec<f64> {
    let r = sim(scene);
    match case {
        "hang" => vec![*r.dof("q", "Load").last().unwrap()],
        "capstan" => vec![capstan_answer(&r), r.a("tension").last()[0]],
        "tackle" => {
            let (rate, tf, td) = tackle_answer(&r);
            vec![rate, td, tf]
        }
        "drum" => {
            let (payout, tau, _) = drum_answer(&r);
            vec![payout, mean(&tau)]
        }
        "stop" => vec![
            *r.dof("q", "B").last().unwrap(),
            r.a("stop_force").last()[0],
        ],
        "work" => {
            let e = energy(&r);
            vec![e_of(&e, "in"), e_of(&e, "node"), e_of(&e, "slide")]
        }
        _ => panic!("{case}"),
    }
}

/// Every calibration's answers at half and at double the step within 0.1 %
/// of the step's own: the base scene (levelT's at STEP) and the freeze's
/// step_<case>_x0.5 / _x2 scenes, the same scene at STEP x f.
fn step(case: &str, base: &str) {
    let Some((scene, _)) = t1(base) else { return };
    let st0 = num(path(cable_settings(&read_json(&scene)), &["step"]));
    assert!(st0 == STEP, "{base}: the scene's step {st0} is levelT.STEP");
    let b = answers(case, &scene);
    for f in ["0.5", "2"] {
        let Some((other, ex)) = t1(&format!("step_{case}_x{f}")) else {
            return;
        };
        let h = num(path(cable_settings(&read_json(&other)), &["step"]));
        let fac: f64 = f.parse().unwrap();
        same("the step", h, STEP * fac);
        same("the step (frozen)", h, num(path(&ex, &["step"])));
        let o = answers(case, &other);
        let rel: Vec<f64> = o.iter().zip(&b).map(|(o, b)| (o / b - 1.0).abs()).collect();
        println!("step x{f} {case}: {b:?} -> {o:?}, worst {:.2e}", vmax(&rel));
        assert!(vmax(&rel) < STEP_TOL);
    }
}

fn cable_settings(sc: &Json) -> &Json {
    path(sc, &["tendons", "settings"])
}

#[test]
fn t_1_step_hang() {
    step("hang", "hang_oblique");
}
#[test]
fn t_1_step_capstan() {
    step("capstan", "capstan_180_mu0.3_x1.01");
}
#[test]
fn t_1_step_tackle() {
    step("tackle", "tackle_mu0.2");
}
#[test]
fn t_1_step_drum() {
    step("drum", "drum_p1.2mm");
}
#[test]
fn t_1_step_stop() {
    step("stop", "stop");
}
#[test]
fn t_1_step_work() {
    step("work", "work");
}

// -- route monitors and the format ----------------------------------------------------------------

#[test]
fn t_1_route_events() {
    let Some((scene, ex)) = t1("faults") else {
        return;
    };
    let r = sim(&scene);
    let mut got: Vec<(String, String)> = r
        .events
        .iter()
        .map(|e| {
            (
                e.monitor.clone(),
                e.cable.clone().or(e.body.clone()).unwrap_or_default(),
            )
        })
        .collect();
    got.sort();
    got.dedup();
    println!("{got:?}");
    let mut want: Vec<(String, String)> = [
        ("route_through_body", "through"),
        ("route_unwrap", "unwrap"),
        ("route_fold", "fold"),
        ("cable_overload", "strong"),
        ("joint_past_stop", "B"),
    ]
    .iter()
    .map(|(a, b)| (a.to_string(), b.to_string()))
    .collect();
    want.sort();
    let frozen: Vec<(String, String)> = arr(path(&ex, &["events"]))
        .iter()
        .map(|p| {
            (
                arr(p)[0].as_str().unwrap().to_string(),
                arr(p)[1].as_str().unwrap().to_string(),
            )
        })
        .collect();
    assert_eq!(
        want, frozen,
        "the test's set is the one the freeze recorded"
    );
    assert_eq!(got, want);
    let th = r
        .events
        .iter()
        .find(|e| e.monitor == "route_through_body")
        .expect("route_through_body");
    assert!(
        th.body.as_deref() == Some("Wall")
            && th.t == 0.0
            && th.num("depth").expect("depth") > 0.009
    );
}

/// `test_T_1_format`: format version 3 - a scene with tendons is written as
/// version 3 and loads back the same; a scene without them is written as
/// version 2; a route with an unknown node type, a via at an end, or a
/// tendon scene not in mode 'tendon' is refused at load.  Through the
/// scene crate's reader and writer (the binary's), as the Python test went
/// through `Scene.load` / `save`.
#[test]
#[expect(
    clippy::float_cmp,
    reason = "a value read back or computed by the same arithmetic must equal its expectation to the bit"
)]
fn t_1_format() {
    type Edit = fn(&mut Json);
    let Some((scene, _)) = t1("tackle_mu0.2") else {
        return;
    };
    let src = read_json(&scene);
    let sc = involve_scene::Scene::load(&scene).expect("the tackle loads");
    let text = sc.to_json();
    let d = loads(&text).expect("written JSON");
    assert_eq!(num(path(&d, &["involve_scene"])), 3.0);
    assert!(
        json_eq(path(&d, &["tendons"]), path(&src, &["tendons"])),
        "tendons written as read"
    );
    let again = involve_scene::Scene::parse(&text, Some(scene.clone()))
        .expect("reads back")
        .to_json();
    assert!(
        json_eq(&loads(&again).unwrap(), &d),
        "written again, the same"
    );
    let plain = involve_scene::Scene::parse(
        r#"{"involve_scene": 2, "bodies": [{"name": "A", "kind": "fixed"}]}"#,
        None,
    )
    .expect("a plain scene");
    let d0 = loads(&plain.to_json()).unwrap();
    assert_eq!(num(path(&d0, &["involve_scene"])), 2.0);
    assert!(d0.get("tendons").is_none());
    let bad: [(&str, Edit); 3] = [
        ("a knot node", |d| {
            set(node_mut(d, 1), "type", Json::Str("knot".into()));
        }),
        ("a via at an end", |d| {
            set(node_mut(d, 0), "type", Json::Str("via".into()));
        }),
        ("mode dynamic", |d| {
            set(get_mut(d, "solver"), "mode", Json::Str("dynamic".into()));
        }),
    ];
    for (what, edit) in bad {
        let mut dd = d.clone();
        edit(&mut dd);
        let t = involve_scene::json::dumps(&dd, &involve_scene::json::DumpOptions::scene());
        let e = involve_scene::Scene::parse(&t, None);
        assert!(e.is_err(), "{what}: refused at load");
        println!("{what}: {}", e.err().unwrap());
    }
}

fn get_mut<'a>(d: &'a mut Json, k: &str) -> &'a mut Json {
    let Json::Object(kv) = d else {
        panic!("an object")
    };
    &mut kv
        .iter_mut()
        .find(|(kk, _)| kk == k)
        .unwrap_or_else(|| panic!("no {k}"))
        .1
}

fn node_mut(d: &mut Json, i: usize) -> &mut Json {
    let cables = get_mut(get_mut(d, "tendons"), "cables");
    let Json::Array(cs) = cables else {
        panic!("cables")
    };
    let Json::Array(nodes) = get_mut(&mut cs[0], "nodes") else {
        panic!("nodes")
    };
    &mut nodes[i]
}

fn set(d: &mut Json, k: &str, v: Json) {
    *get_mut(d, k) = v;
}

/// JSON equality as Python's `==` on loaded JSON (an int equals the float
/// of its value).
fn json_eq(a: &Json, b: &Json) -> bool {
    match (a, b) {
        (Json::Int(_) | Json::Float(_), Json::Int(_) | Json::Float(_)) => a.as_f64() == b.as_f64(),
        (Json::Array(x), Json::Array(y)) => {
            x.len() == y.len() && x.iter().zip(y).all(|(p, q)| json_eq(p, q))
        }
        (Json::Object(x), Json::Object(y)) => {
            x.len() == y.len()
                && x.iter()
                    .all(|(k, v)| y.iter().any(|(k2, v2)| k == k2 && json_eq(v, v2)))
        }
        _ => a == b,
    }
}

// == rung T.2: r4 from mk2's exporter ===============================================================

struct T2 {
    run: Arc<Run>,
    ex: Json,
}

/// `levelT.r4_stroke` run once (`run_tendon`: `--no-check`), with the freeze's
/// expected.json (the exporter's answer, the layout, mechanics' figures).
fn r4_run() -> Option<T2> {
    let root = reference()?;
    let dir = root.join("T2/r4_stroke");
    let ex = read_json(&dir.join("expected.json"));
    for (k, v) in [
        ("T2_IN_STEP", T2_IN_STEP),
        ("T2_WINDING_TOL", T2_WINDING_TOL),
        ("T2_TENSION_TOL", T2_TENSION_TOL),
        ("T2_PARTICLE_GAP", T2_PARTICLE_GAP),
        ("T2_STRING_SLACK", T2_STRING_SLACK),
        ("T2_CPU", T2_CPU),
    ] {
        tolerance_is(&ex, k, v);
    }
    Some(T2 {
        run: run_once(&dir.join("scene.json"), &["--no-check"]),
        ex,
    })
}

/// {section: its rise along z from the start (m), per frame}.
fn t2_z(r: &Run) -> Vec<(&'static str, Vec<f64>)> {
    ["B", "C", "D"]
        .iter()
        .map(|k| {
            let q = r.dof("q", k);
            (*k, q.iter().map(|x| x - q[0]).collect())
        })
        .collect()
}

fn z_of<'a>(z: &'a [(&str, Vec<f64>)], k: &str) -> &'a [f64] {
    &z.iter().find(|(n, _)| *n == k).expect("a section").1
}

/// The frames of the stroke's constant-speed part (past the acceleration,
/// before the deceleration).
fn t2_cruise(t2: &T2) -> Vec<bool> {
    let st = path(&t2.ex, &["exporter", "stroke"]);
    let (t0, tt) = (num(path(st, &["t0"])), num(path(st, &["T"])));
    let a = num(path(&t2.ex, &["layout", "p", "accel_time"]));
    t2.run
        .t
        .iter()
        .map(|&t| t >= t0 + a && t <= t0 + tt - a)
        .collect()
}

/// {cable: {role: span length (m)}} at f (the freeze's `lengths_f0` / f1:
/// the exporter's routes laid at f, measured at t = 0).
fn lengths(ex: &Json, f: &str) -> Vec<(String, Vec<(String, f64)>)> {
    obj(path(ex, &[&format!("lengths_f{f}")]))
        .iter()
        .map(|(c, roles)| {
            (
                c.clone(),
                obj(roles)
                    .iter()
                    .map(|(r, v)| (r.clone(), num(v)))
                    .collect(),
            )
        })
        .collect()
}

fn len_of(l: &[(String, Vec<(String, f64)>)], cab: &str, role: &str) -> f64 {
    l.iter()
        .find(|(c, _)| c == cab)
        .expect("a cable")
        .1
        .iter()
        .find(|(r, _)| r == role)
        .expect("a role")
        .1
}

fn roles(ex: &Json, cab: &str) -> Vec<String> {
    arr(path(ex, &["exporter", "roles", cab]))
        .iter()
        .map(|r| r.as_str().unwrap().to_string())
        .collect()
}

#[test]
fn t_2_cascade() {
    let Some(t2) = r4_run() else { return };
    let r = &t2.run;
    let ex = &t2.ex;
    let z = t2_z(r);
    let tr = num(path(ex, &["layout", "travel"])) * 1e-3;
    let t0b = num(path(ex, &["exporter", "stroke", "t0"]));
    // (a) in step: each section's own travel (over its parent) against B's
    let (zb, zc, zd) = (z_of(&z, "B"), z_of(&z, "C"), z_of(&z, "D"));
    let off: Vec<f64> = (0..zb.len())
        .map(|i| {
            ((zc[i] - zb[i]) - zb[i])
                .abs()
                .max(((zd[i] - zc[i]) - zb[i]).abs())
        })
        .collect();
    let k = argmax(&off);
    println!(
        "  in step: worst {:.4} mm at t {:.1} ms",
        off[k] * 1e3,
        r.t[k] * 1e3
    );
    assert!(vmax(&off) < T2_IN_STEP);
    // (b) the final travels
    let (l0, l1) = (lengths(ex, "0"), lengths(ex, "1"));
    let sum_all = |l: &[(String, Vec<(String, f64)>)], cab: &str| -> f64 {
        l.iter()
            .find(|(c, _)| c == cab)
            .unwrap()
            .1
            .iter()
            .map(|(_, v)| v)
            .sum()
    };
    let ac = ["AC_A_side", "B_top_hole", "AC_C_side"];
    let take_ace: f64 = ac
        .iter()
        .map(|r| len_of(&l0, "ACE_0", r) - len_of(&l1, "ACE_0", r))
        .sum();
    let take_bd = sum_all(&l0, "BD_0") - sum_all(&l1, "BD_0");
    let drive: Vec<String> = roles(ex, "ACE_0")
        .into_iter()
        .filter(|r| !ac.contains(&r.as_str()))
        .collect();
    let cruise = t2_cruise(&t2);
    let ncols: Vec<usize> = (0..r.a("tension").cols).collect();
    let t_max = r.a("tension").max_over(&cruise, &ncols);
    let ea = num(path(cable0(&r.scene), &["EA"]));
    let s_drive = t_max / ea * drive.iter().map(|d| len_of(&l0, "ACE_0", d)).sum::<f64>() / 2.0;
    let s_ac = t_max / ea * ac.iter().map(|d| len_of(&l0, "ACE_0", d)).sum::<f64>();
    let s_bd = t_max / ea * sum_all(&l0, "BD_0");
    let n = zb.len() - 1;
    let rows = [
        ("B", zb[n], tr, s_drive),
        ("C-B", zc[n] - zb[n], tr - take_ace, s_ac),
        ("D-C", zd[n] - zc[n], (tr - take_ace) - take_bd, s_bd + s_ac),
    ];
    for (k, got, want, tol) in rows {
        println!(
            "  final {k}: {:.4} mm, predicted {:.4} (take-up A-C {:.4}, B-D {:.4} mm), within {:.4} mm stretch: {:+.4}",
            got * 1e3,
            want * 1e3,
            take_ace * 1e3,
            take_bd * 1e3,
            tol * 1e3,
            (got - want) * 1e3
        );
    }
    for (_, got, want, tol) in rows {
        assert!((got - want).abs() < tol);
    }
    // the drum turned from t0; nothing moved before it
    let pre: Vec<bool> = r.t.iter().map(|&t| t < t0b - 1e-12).collect();
    let moved = [zb, zc, zd]
        .iter()
        .map(|v| amax(&pick(v, &pre)))
        .fold(0.0, f64::max);
    assert!(moved < 1e-9);
}

#[test]
fn t_2_windings() {
    let Some(t2) = r4_run() else { return };
    let (r, ex) = (&t2.run, &t2.ex);
    let w = |f: &str, k: &str| num(path(ex, &["windings_at", f, k]));
    let want_s = (w("1", "payout") - w("0", "payout")) * 1e-3;
    let want_ace = (w("1", "intake") - w("0", "intake")) * 1e-3;
    let seg = r.names("segments");
    let mut worst: f64 = 0.0;
    for (i, dn) in r.names("drums").iter().enumerate() {
        let cab = dn.split(':').next().unwrap();
        let wound = r.a("wound").col(i);
        let len0 = r
            .a("length")
            .col(seg.iter().position(|s| *s == format!("{cab}:0")).unwrap());
        let p: Vec<f64> = wound.iter().zip(&len0).map(|(a, b)| a + b).collect();
        let got = (p[p.len() - 1] - p[0]).abs();
        let want = if cab.starts_with("S_") {
            want_s
        } else {
            want_ace
        };
        println!(
            "  {cab}: {:.4} mm through its fairlead, windings_at {:.4} ({:+.4})",
            got * 1e3,
            want * 1e3,
            (got - want) * 1e3
        );
        worst = worst.max((got - want).abs());
    }
    assert!(worst < T2_WINDING_TOL);
    let st = path(ex, &["exporter", "stroke"]);
    let (t0, tt) = (num(path(st, &["t0"])), num(path(st, &["T"])));
    // the extension's frames after its start (rung S.1, GOAL.md v1.4 rule 5): the frame at t0
    // is the strings at their lay, 1 % of the hub's tension by the exporter's design, before the
    // stroke has moved; the summed clock put it a roundoff before t0, outside `t >= t0`, the
    // counted one at t0 exactly (level_5.rs's test_5_1_string_slack, the same)
    let ext: Vec<bool> = r.t.iter().map(|&t| t > t0 && t <= t0 + tt).collect();
    let sk: Vec<usize> = seg
        .iter()
        .enumerate()
        .filter(|(_, s)| s.starts_with("S_"))
        .map(|(i, _)| i)
        .collect();
    let ts = r.a("tension").max_over(&ext, &sk);
    let hub = num(path(ex, &["layout", "run_hub_tension"]));
    println!(
        "  strings through the extension: at most {:.3} mN (bound {:.3} mN)",
        ts * 1e3,
        T2_STRING_SLACK * hub * 1e3
    );
    assert!(ts < T2_STRING_SLACK * hub);
}

/// mechanics._`solve_cascade`'s tensions by role (the freeze's
/// `cascade_tensions`: one column's share of the scene's loads, running,
/// at the scene's cord-on-section mu).
fn cascade_want(ex: &Json) -> Vec<(String, f64)> {
    obj(path(ex, &["cascade_tensions"]))
        .iter()
        .map(|(k, v)| (k.clone(), num(v)))
        .collect()
}

#[test]
fn t_2_tensions() {
    let Some(t2) = r4_run() else { return };
    let (r, ex) = (&t2.run, &t2.ex);
    let want = cascade_want(ex);
    let cr = t2_cruise(&t2);
    let seg = r.names("segments");
    let mut worst: f64 = 0.0;
    for (cab, _) in obj(path(ex, &["exporter", "roles"])) {
        for (j, role) in roles(ex, cab).iter().enumerate() {
            if let Some((_, w)) = want.iter().find(|(k, _)| k == role) {
                let col = r
                    .a("tension")
                    .col(seg.iter().position(|s| *s == format!("{cab}:{j}")).unwrap());
                let m = mean(&pick(&col, &cr));
                let e = m / w - 1.0;
                worst = worst.max(e.abs());
                println!(
                    "  {cab} {role:15} {m:.5} N against {w:.5} ({:+.2} %)",
                    e * 100.0
                );
            }
        }
    }
    assert!(worst < T2_TENSION_TOL);
}

#[test]
fn t_2_particle() {
    let Some(t2) = r4_run() else { return };
    let (r, ex) = (&t2.run, &t2.ex);
    let z = t2_z(r);
    let frames = read_json(
        &reference()
            .unwrap()
            .join("fixtures/level_t/rung4.4a_frames.json"),
    );
    let mut gap: f64 = 0.0;
    for f in arr(path(&frames, &["frames"])) {
        let ft = num(path(f, &["t"]));
        let k = argmax(&r.t.iter().map(|t| -(t - ft).abs()).collect::<Vec<_>>());
        let g = ["B", "C", "D"]
            .iter()
            .map(|s| (z_of(&z, s)[k] * 1e3 - num(path(f, &["z", s]))).abs())
            .fold(0.0, f64::max);
        gap = gap.max(g);
    }
    let travel = num(path(ex, &["layout", "travel"]));
    println!(
        "  largest gap {gap:.4} mm ({:.2} % of the travel)",
        gap / travel * 100.0
    );
    assert!(gap < T2_PARTICLE_GAP * travel);
}

#[test]
#[expect(
    clippy::cast_possible_truncation,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
#[expect(
    clippy::cast_sign_loss,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
fn t_2_pin() {
    let Some(t2) = r4_run() else { return };
    let (r, ex) = (&t2.run, &t2.ex);
    let want = cascade_want(ex);
    let wv = |k: &str| want.iter().find(|(n, _)| n == k).unwrap().1;
    let r_want =
        wv("drive_anchored").max(wv("AC_A_side")) / wv("drive_anchored").min(wv("AC_A_side"));
    let m = arr(path(&r.scene, &["friction"]))
        .iter()
        .find(|row| {
            let a = arr(row);
            let (x, y) = (a[0].as_str().unwrap(), a[1].as_str().unwrap());
            (x == "cord" && y == "capstan") || (x == "capstan" && y == "cord")
        })
        .map(|row| num(&arr(row)[2]))
        .expect("a cord-on-capstan friction");
    let cr = t2_cruise(&t2);
    let (seg, nodes, inner) = (
        r.names("segments"),
        r.names("nodes"),
        r.names("inner_nodes"),
    );
    let collapsed = num(path(ex, &["anchor_ratio_collapsed"]));
    let mut n_ace = 0;
    for c in arr(path(&r.scene, &["tendons", "cables"])) {
        let cab = st(c, "name");
        if !cab.starts_with("ACE") {
            continue;
        }
        n_ace += 1;
        let k = num(path(ex, &["exporter", "at", cab, "A_anchor"])) as usize;
        let col = |name: String| {
            r.a("tension")
                .col(seg.iter().position(|s| *s == name).unwrap())
        };
        let (ta, t1_) = (col(format!("{cab}:{}", k - 1)), col(format!("{cab}:{k}")));
        let ratio: Vec<f64> = ta
            .iter()
            .zip(&t1_)
            .map(|(a, b)| a.max(*b) / a.min(*b))
            .collect();
        let ni = nodes
            .iter()
            .position(|n| n.starts_with(&format!("{cab}:{k}:")))
            .unwrap();
        let theta = r.a("theta").col(ni);
        let cap: Vec<f64> = theta.iter().map(|th| (m * th).exp()).collect();
        let slide = r.a("slide").col(
            inner
                .iter()
                .position(|n| *n == format!("{cab}:{k}"))
                .unwrap(),
        );
        let rc = mean(&pick(&ratio, &cr));
        println!(
            "  {cab}: cruise ratio {rc:.4} against {r_want:.4} ({:+.2} %); at rest {:.4} (mechanics' collapsed anchor ratio \
             {collapsed:.4}); largest {:.4}, capacity {:.1} (theta {:.3} turns); slide {:.3} um",
            (rc / r_want - 1.0) * 100.0,
            ratio[0],
            vmax(&ratio),
            cap.iter().copied().fold(f64::INFINITY, f64::min),
            theta[0] / (2.0 * PI),
            amax(&slide) * 1e6
        );
        assert!((rc / r_want - 1.0).abs() < T2_TENSION_TOL);
        assert!(ratio.iter().zip(&cap).all(|(a, b)| a < b));
        assert!(amax(&slide) < 1e-6);
    }
    assert!(n_ace > 0);
}

#[test]
fn t_2_routes() {
    let Some(t2) = r4_run() else { return };
    for e in t2.run.events.iter().take(10) {
        println!("  r4: {e:?}");
    }
    assert!(t2.run.events.is_empty());
    let root = reference().unwrap();
    let broken = run_once(&root.join("T2/r4_broken/scene.json"), &["--no-check"]);
    for e in &broken.events {
        println!("  broken: {e:?}");
    }
    assert!(!broken.events.is_empty());
    let mut kinds: Vec<(String, Option<String>, Option<String>)> = broken
        .events
        .iter()
        .map(|e| (e.monitor.clone(), e.cable.clone(), e.body.clone()))
        .collect();
    kinds.sort();
    kinds.dedup();
    assert_eq!(
        kinds,
        [(
            "route_through_body".to_string(),
            Some("BD_0".to_string()),
            Some("C".to_string())
        )]
    );
    assert!(
        broken
            .events
            .iter()
            .map(|e| e.t)
            .fold(f64::INFINITY, f64::min)
            == 0.0
    );
}

#[test]
fn t_2_runtime() {
    let Some(t2) = r4_run() else { return };
    let r = &t2.run;
    println!(
        "  r4 stroke: {} steps, {} frames; wall {:.1} s (the binary's, route checks included), span checks {} in {:.1} s CPU",
        r.steps, r.frames, r.wall, r.route_checks, r.route_cpu
    );
    // the Python test bounded the solve's CPU (the run's less the span checks); the binary's wall
    // time is no less than the whole run's CPU (one serial run), so this bound is the stricter
    assert!(r.wall < T2_CPU);
}
