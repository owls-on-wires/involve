//! Rung AI.1's tests of the soft mode (`soft`): the regularized friction law `f + B v /
//! sqrt(v^2 + v_t^2)` in every box-form friction row, each row kind's analytic Jacobian
//! against the central difference of the step's residual, the three closed forms the law
//! gives (a stuck slide's creep, a slipping slide's deceleration, a stuck hinge's creep), and
//! the guard that no run reaches the mode.

#![expect(
    clippy::many_single_char_names,
    reason = "the derivation's symbols: m a mass, g gravity, h a step, v a rate, s a load ratio"
)]

use super::soft::{SOFT_CREEP, phi};
use super::{Ctx, Solver};
use crate::model::Model;

/// Gravity's size (m/s^2).
const G: f64 = 9.81;

/// The solver of a scene that must build.
fn built(text: &str) -> Solver {
    let sc = involve_scene::Scene::parse(text, None).unwrap_or_else(|e| panic!("{e}"));
    sc.validate().unwrap_or_else(|e| panic!("{e}"));
    let md = Model::new(&sc, None).unwrap_or_else(|e| panic!("{e}"));
    Solver::new(md).unwrap_or_else(|e| panic!("{e}"))
}

/// A step of `h` from the solver's state with every coordinate free but `given`, each given
/// one moving at its rate in `vp`.
fn step_ctx(sol: &Solver, h: f64, given: &[(usize, f64)]) -> Ctx {
    let nq = sol.model.nq();
    let mut vp = vec![0.0; nq];
    for &(i, v) in given {
        vp[i] = v;
    }
    Ctx {
        free: (0..nq)
            .filter(|i| given.iter().all(|g| g.0 != *i))
            .collect(),
        presi: given.iter().map(|g| g.0).collect(),
        qp: given.iter().map(|&(i, v)| sol.q[i] + h * v).collect(),
        vp,
        h,
        t1: sol.t + h,
        gref: Vec::new(),
        mom0: Vec::new(),
    }
}

/// Rows `rows` of the system at `x` against their central difference over every unknown,
/// each column stepped by `max(1e-4 |x|, 1e-9)`: a rate inside the transition by 1e-9 m/s, a
/// ten-thousandth of the smallest `v_t` here (1e-5 m/s), so the difference resolves the law's
/// bend (its truncation `(dx / v_t)^2`, 1e-8), and no smaller, so a residual's roundoff over
/// it (`ulp(r) / 2e-9`) stays under 1e-6 of a row's scale; a rate far past `v_t`, or a force,
/// by 1e-4 of itself, where the law is flat to `(dx / x)^2` and a bound read through a
/// cord's geometry moves q1 by `h dx`, far above the length's roundoff.  Each entry within
/// `1e-6` of its row's scale (its largest column or its residual), plus `allow`: a term the
/// row's Jacobian leaves out by design, named where it is passed.  Returns the worst.
fn central(
    sol: &mut Solver,
    x: &[f64],
    ctx: &Ctx,
    (rows, allow): (&[usize], f64),
    what: &str,
) -> f64 {
    let (r0, jm, _) = sol.system(x, ctx).unwrap_or_else(|e| panic!("{e}"));
    let n = x.len();
    let (mut worst, mut raw) = (0.0_f64, 0.0_f64);
    for col in 0..n {
        let dx = (1e-4 * x[col].abs()).max(1e-9);
        let (mut xp, mut xm) = (x.to_vec(), x.to_vec());
        xp[col] += dx;
        xm[col] -= dx;
        let (rp, ..) = sol.system(&xp, ctx).unwrap_or_else(|e| panic!("{e}"));
        let (rm, ..) = sol.system(&xm, ctx).unwrap_or_else(|e| panic!("{e}"));
        for &row in rows {
            let fd = (rp[row] - rm[row]) / (2.0 * dx);
            let an = jm[row * n + col];
            let scale = (0..n)
                .map(|c| jm[row * n + c].abs())
                .fold(r0[row].abs(), f64::max);
            let e = ((fd - an).abs() - allow).max(0.0) / scale;
            worst = worst.max(e);
            raw = raw.max((fd - an).abs() / scale);
            assert!(
                e < 1e-6,
                "{what}: row {row}, column {col}: the Jacobian {an}, the central difference {fd} \
                 (row scale {scale})"
            );
        }
    }
    println!(
        "{what}: worst {worst:e} of each row's scale against the central difference ({raw:e} \
         before the allowance {allow:e})"
    );
    worst
}

/// The run's duration every test here sets the mode with (s): `v_t` = `SOFT_CREEP` / (lever
/// T), 1e-5 m/s on a point's rate.
const T: f64 = 0.1;

/// The soft rows' rates the Jacobian is tested at, in units of the row's `v_t`: inside the
/// transition, at its knee, and far into the slip where the bound's own columns dominate.
const AT: [f64; 4] = [0.3, -1.0, 2.5, 1e3];

/// Rung AI.1's guard, as rung AI.2 left it (the fallback is the one way a run reaches the
/// mode): the mode is set in two places alone, `Solver::regularize`'s body (on for its one
/// solve, then off) and `Solver::soft_for_test`'s, the hook compiled only into the unit tests
/// (`#[cfg(test)]` the line above it).  Every source file of the crate is read; a line that
/// assigns the field (`soft =`, `soft.insert`, `soft.replace`, `soft.get_or_insert`) or
/// initialises it (`soft:` followed by anything but the constructor's `None` or the field's
/// type, `Option<`: so `soft: Some(`, `soft: Option::Some(` and `soft: mode,` alike, AI.1's
/// verifier's minor note 9) anywhere else fails, and so does `soft: None` other than once.
/// The field's name must stand alone (`soft_armed` is another field).  The patterns are
/// built at run time so this file's own text does not match them.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one guard over the crate's sources: its two places, the hook's and the fallback's, read together"
)]
fn only_the_fallback_and_the_test_hook_set_the_soft_mode() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    let mut stack = vec![root];
    while let Some(dir) = stack.pop() {
        for e in std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
            let p = e.unwrap_or_else(|e| panic!("{e}")).path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "rs") {
                files.push(p);
            }
        }
    }
    assert!(files.len() > 10, "the crate's sources: {files:?}");
    let field = ["so", "ft"].concat();
    // each place the field's name stands alone in a line's code, and what follows it
    let alone = |code: &str| -> Vec<String> {
        let mut out = Vec::new();
        let mut from = 0;
        while let Some(i) = code[from..].find(field.as_str()) {
            let at = from + i;
            let end = at + field.len();
            let before = code[..at].chars().next_back();
            let after = code[end..].chars().next();
            let word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
            if !word(before) && !word(after) {
                out.push(code[end..].to_string());
            }
            from = end;
        }
        out
    };
    let sets = |rest: &str| {
        rest.starts_with(" = ")
            || rest.starts_with(".insert(")
            || rest.starts_with(".replace(")
            || rest.starts_with(".get_or_insert")
            || (rest.starts_with(':')
                && !rest.starts_with("::")
                && !rest.starts_with(": None")
                && !rest.starts_with(": Option<"))
    };
    let hook = format!("fn {field}_for_test(");
    let fallback = ["fn regu", "larize("].concat();
    let (mut hits, mut nones, mut hooks, mut fallbacks) = (Vec::new(), 0, Vec::new(), Vec::new());
    for f in &files {
        let text = std::fs::read_to_string(f).unwrap_or_else(|e| panic!("{}: {e}", f.display()));
        let lines: Vec<&str> = text.lines().collect();
        for (i, l) in lines.iter().enumerate() {
            let code = l.split("//").next().unwrap_or("");
            for rest in alone(code) {
                if sets(&rest) {
                    hits.push((f.clone(), i, rest.clone()));
                }
                if rest.starts_with(": None") {
                    nones += 1;
                }
            }
            if code.contains(hook.as_str()) {
                hooks.push((f.clone(), i, i > 0 && lines[i - 1].trim() == "#[cfg(test)]"));
            }
            if code.contains(fallback.as_str()) {
                // the function's body: to the next line that closes at its indentation
                let indent = l.len() - l.trim_start().len();
                let close = format!("{}}}", " ".repeat(indent));
                let end = (i + 1..lines.len())
                    .find(|&k| lines[k] == close)
                    .unwrap_or(lines.len());
                fallbacks.push((f.clone(), i, end));
            }
        }
    }
    assert_eq!(hooks.len(), 1, "one hook: {hooks:?}");
    let (hf, hl, cfg_test) = &hooks[0];
    assert!(
        cfg_test,
        "the hook is compiled only into the tests: {hooks:?}"
    );
    assert!(
        hf.ends_with("solver/soft.rs"),
        "the hook is in the soft module: {hooks:?}"
    );
    assert_eq!(fallbacks.len(), 1, "one fallback: {fallbacks:?}");
    let (ff, f0, f1) = &fallbacks[0];
    assert!(
        ff.ends_with("solver/soft.rs"),
        "the fallback is in the soft module: {fallbacks:?}"
    );
    let in_hook =
        |h: &(std::path::PathBuf, usize, String)| h.0 == *hf && h.1 > *hl && h.1 <= hl + 2;
    let in_fallback =
        |h: &(std::path::PathBuf, usize, String)| h.0 == *ff && h.1 > *f0 && h.1 < *f1;
    let stray: Vec<_> = hits
        .iter()
        .filter(|h| !in_hook(h) && !in_fallback(h))
        .collect();
    assert!(
        stray.is_empty(),
        "the mode set outside the fallback and the hook: {stray:?}"
    );
    assert_eq!(
        hits.iter().filter(|h| in_hook(h)).count(),
        1,
        "the hook sets the mode once: {hits:?}"
    );
    // the fallback sets it on, once, and off, once, after
    let fb: Vec<_> = hits.iter().filter(|h| in_fallback(h)).collect();
    assert_eq!(fb.len(), 2, "the fallback's on and off: {fb:?}");
    assert!(
        fb[0].2.starts_with(" = Some(") && fb[1].2.starts_with(" = None"),
        "the fallback sets the mode on, then off: {fb:?}"
    );
    assert_eq!(nones, 1, "the constructor leaves the mode off, once");
    println!(
        "{} sources read; the mode set in the fallback ({}:{}..{}) and the #[cfg(test)] hook \
         ({}:{}) alone",
        files.len(),
        ff.display(),
        f0 + 1,
        f1 + 1,
        hf.display(),
        hl + 1
    );
}

/// The smooth sign and its slope against their closed forms and a difference: `phi(0) = 0`,
/// odd, `|phi| < 1`, `phi(v_t) = 1 / sqrt(2)`, the slope at 0 `1 / v_t`, and the deficit
/// `1 - phi(v) <= (v_t / v)^2 / 2` the deceleration case reads.
#[test]
fn the_smooth_sign_is_its_closed_form() {
    let vt = SOFT_CREEP / T;
    assert!((vt - 1e-5).abs() <= 1e-20, "v_t = 1e-6 m / 0.1 s: {vt}");
    assert_eq!(phi(0.0, vt), (0.0, 1.0 / vt));
    assert!((phi(vt, vt).0 - std::f64::consts::FRAC_1_SQRT_2).abs() <= 1e-15);
    for x in [0.1, 1.0, 3.0, 10.0, 100.0, 1e4] {
        let (p, dp) = phi(x * vt, vt);
        assert_eq!(phi(-x * vt, vt), (-p, dp), "odd");
        assert!(p < 1.0 && p > 0.0);
        assert!(
            1.0 - p <= 0.5 / (x * x),
            "the deficit at {x} v_t: {}",
            1.0 - p
        );
        let d = 1e-4 * x * vt;
        let fd = (phi(x * vt + d, vt).0 - phi(x * vt - d, vt).0) / (2.0 * d);
        assert!(
            (fd - dp).abs() <= 1e-6 * dp.max(1e-9 / vt),
            "{x}: {dp} {fd}"
        );
    }
}

/// A 0.2 kg slide (mu 0.5 against the world) hung on a damped cord from a post across it,
/// rung E.1's scene: the bound moves with the slide's travel (`dnf`).
const SLIDE_ACROSS: &str = r#"{"involve_scene": 3,
     "bodies": [{"name": "Top", "kind": "fixed", "position": [0.2, 0, 0]},
                {"name": "Load", "kind": "slide", "position": [0, 0, -0.4], "mass": 0.2, "axis": [0, 0, -1]}],
     "solver": {"mode": "tendon"},
     "tendons": {"cables": [{"name": "c", "EA": 2000.0, "diameter": 0.0005, "damping": 0.002,
                             "nodes": [{"type": "end", "body": "Top", "point": [0, 0, 0]},
                                       {"type": "end", "body": "Load", "point": [0, 0, 0]}]}],
                 "joints": [{"body": "Load", "mu": 0.5}]}}"#;

/// A 0.1 kg nut on a lead screw (pitch 4 mm, mean radius 5 mm), mu 0.2 on its thread: the
/// bound reads its own rate (`dnfv`, rung X.3).
const NUT: &str = r#"{"involve_scene": 10,
     "bodies": [{"name": "Frame", "kind": "fixed"},
                {"name": "Anchor", "kind": "fixed", "position": [0, 0.5, 0]},
                {"name": "Nut", "kind": "screw", "position": [0, 0, 0.1], "axis": [0, 0, 1],
                 "pitch": 0.004, "hand": "right", "mass": 0.1,
                 "inertia": [[1e-4, 0, 0], [0, 1e-4, 0], [0, 0, 2e-6]]}],
     "scenario": {"gravity": [0, 0, -9.81], "duration": 1},
     "solver": {"mode": "tendon"},
     "tendons": {"cables": [{"name": "tie", "EA": 2000, "diameter": 0.001, "slack": 0.05,
                             "nodes": [{"type": "end", "body": "Frame", "point": [0, 0, 0.1]},
                                       {"type": "end", "body": "Anchor", "point": [0, 0, 0.1]}]}],
                 "joints": [{"body": "Nut", "mu": 0.2, "radius": 0.005}]}}"#;

/// The pass line's joint rows: the soft row `ff + B phi(v)` against the central difference of
/// the system, on a slide whose bound moves with its travel (rung E.1's cord across it: the
/// bound's q column, `h dnf`) and on a screw whose bound reads its own rate (`dnfv`), each at
/// rates inside the transition and far past it, with a friction force off the law.  Each
/// row's residual is also held to `ff + B phi(v)` from the solver's own bound and rate.
#[test]
fn soft_joint_rows_jacobian_is_its_central_difference() {
    for (what, text) in [("slide across", SLIDE_ACROSS), ("screw", NUT)] {
        let mut sol = built(text);
        // the slide 0.1 mm down its axis from the lay, so the cord is taut at about 1 N: laid
        // slack, its bound is proportional to v and its difference over a rate step of 1e-9
        // m/s (q1 by 1e-13 m) is the cord length's roundoff (ulp(0.45 m) = 5.6e-17 m), 5e-4 of
        // it
        if what == "slide across" {
            sol.q[0] = 1e-4;
        }
        sol.soft_for_test(T);
        let h = sol.model.h;
        let vt = sol.soft.map_or(0.0, |s| s.vt(sol.coord_lever(0)));
        assert!(vt > 0.0, "{what}: the mode is on");
        // a slide's lever is 1; the screw's travel's `max(1, r_g 2 pi / p)`, its turn's radius
        // of gyration r_g = sqrt(I_axis / m) = sqrt(2e-6 / 0.1) m times its turn a metre
        let lever = if what == "screw" {
            1.0f64.max((2e-6_f64 / 0.1).sqrt() * 2.0 * std::f64::consts::PI / 0.004)
        } else {
            1.0
        };
        assert!(
            (sol.coord_lever(0) - lever).abs() <= 1e-12 * lever,
            "{what}: the lever {} against {lever}",
            sol.coord_lever(0)
        );
        println!("{what}: lever {lever} m, v_t {vt:e} m/s");
        let ctx = step_ctx(&sol, h, &[]);
        let row = 1 + sol.model.ns;
        for a in AT {
            let mut x = vec![0.0; 2 + sol.model.ns];
            x[0] = a * vt;
            x[row] = 0.1;
            let (r, _, ev) = sol.system(&x, &ctx).unwrap_or_else(|e| panic!("{e}"));
            let b = ev.nf[0];
            assert!(b > 0.0, "{what}: a bound to soften: {b}");
            if what == "screw" {
                assert!(ev.dnfv[0] != 0.0, "the screw's bound reads its rate");
            } else {
                assert!(ev.dnf[0] != 0.0, "the slide's bound moves with its travel");
            }
            // rung E.1's turn the bound's q column leaves out (the cord's direction turning with
            // q, `mu P |du/dq| h`, |du/dq| <= 1 / L), times |phi| <= 1: the slip row's own
            // omission, which `a_slipping_slides_friction_row_carries_its_bounds_derivative`
            // allows the same way; no cord presses the screw's thread
            let turn = if what == "screw" {
                0.0
            } else {
                0.5 * ev.segs[0].p[0] * h / ev.segs[0].ell[0]
            };
            let want = 0.1 + b * phi(ev.jf[0] * x[0], vt).0;
            assert!(
                (r[row] - want).abs() <= 1e-12 * want.abs().max(b),
                "{what} at {a} v_t: the row {} against ff + B phi(v) = {want}",
                r[row]
            );
            central(
                &mut sol,
                &x,
                &ctx,
                (&[row], turn),
                &format!("{what}, v = {a} v_t"),
            );
        }
    }
}

/// A hinged lever's cylindrical tip (radius 4 mm, its axis along `tip_axis` in the face's
/// plane) resting on a 0.2 kg block's top face, the block a slide along x: the lever's tip
/// and the block's face as `contact_tests`' `lever_on_block`, mu 0.25.
fn lever_on_block(tip_axis: [f64; 3]) -> String {
    format!(
        r#"{{"involve_scene": 11, "mesh_deflection": 1e-6,
         "bodies": [{{"name": "Frame", "kind": "fixed"}},
                    {{"name": "Anchor", "kind": "fixed", "position": [0, 0.5, 0]}},
                    {{"name": "Lever", "kind": "hinge", "axis": [0, -1, 0], "mass": 0.1,
                      "inertia": [[1e-4, 0, 0], [0, 1e-4, 0], [0, 0, 1e-4]],
                      "guides": [{{"kind": "cylinder", "name": "tip", "point": [0.06, 0, 0.02],
                                   "axis": {tip_axis:?}, "radius": 0.004,
                                   "z0": -0.005, "z1": 0.005}}]}},
                    {{"name": "Block", "kind": "slide", "axis": [1, 0, 0], "mass": 0.2,
                      "position": [0.06, 0, 0.016],
                      "guides": [{{"kind": "face", "name": "top", "normal": [0, 0, 1],
                                   "u": [1, 0, 0], "u0": -0.05, "u1": 0.05,
                                   "v0": -0.05, "v1": 0.05}}]}}],
         "scenario": {{"gravity": [0, 0, 0], "duration": 0.1, "output_rate": 1000,
                       "contacts": [{{"name": "tip_on_block", "body_a": "Lever", "guide_a": "tip",
                                      "body_b": "Block", "guide_b": "top", "mu": 0.25}}]}},
         "solver": {{"mode": "tendon"}},
         "tendons": {{"cables": [
           {{"name": "tie", "EA": 2000, "diameter": 0.001, "slack": 0.05,
             "nodes": [{{"type": "end", "body": "Frame", "point": [0, 0, 0.3]}},
                       {{"type": "end", "body": "Anchor", "point": [0, 0, 0.3]}}]}}],
           "settings": {{"step": 0.0001}}}}}}"#
    )
}

/// The pass line's contact rows: the tangent pair's disc `f_j + B v_j / sqrt(|v|^2 + v_t^2)`,
/// `B = mu lk`, against the central difference of the system.  The tip's axis is turned in
/// the face's plane to (0.6, 0.8, 0), so both tangents reach the block's travel and the
/// lever's turn (both rows live, each reading the other's rate through the disc's norm);
/// along y, the lever case's own, the first tangent is null and stays `r = f`.  x = (`v_lever`,
/// `v_block`, lk, f1, f2), pressed (lk 5 N), the block's rate set so the pair's speed is each
/// of the `AT` multiples of `v_t`.
#[test]
fn soft_contact_rows_jacobian_is_its_central_difference() {
    for (what, axis, live) in [
        ("turned tip", [0.6, 0.8, 0.0], [true, true]),
        ("lever's tip", [0.0, 1.0, 0.0], [false, true]),
    ] {
        let mut sol = built(&lever_on_block(axis));
        sol.soft_for_test(T);
        let vt = SOFT_CREEP / T;
        let ctx = step_ctx(&sol, 1e-4, &[]);
        let (lk, f1, f2) = (2, 3, 4);
        for a in AT {
            // the block alone moving: its rate along each tangent is J_t[block] v_block
            let mut x = [0.0, 0.0, 5.0, 0.2, -0.3];
            let (_, _, ev) = sol.system(&x, &ctx).unwrap_or_else(|e| panic!("{e}"));
            let jt = [ev.ck[0].jt[0][1], ev.ck[0].jt[1][1]];
            let reach = jt[0].hypot(jt[1]);
            x[1] = a * vt / reach;
            let (r, _, ev) = sol.system(&x, &ctx).unwrap_or_else(|e| panic!("{e}"));
            let c = &ev.ck[0];
            assert!(!c.open, "{what}: the tip touches the face");
            let v: Vec<f64> =
                c.jt.iter()
                    .map(|j| j[0] * ev.v1[0] + j[1] * ev.v1[1])
                    .collect();
            let lv = [0, 1].map(|j| if live[j] { v[j] } else { 0.0 });
            let s = (lv[0] * lv[0] + lv[1] * lv[1] + vt * vt).sqrt();
            for (j, row) in [f1, f2].into_iter().enumerate() {
                let want = x[row]
                    + if live[j] {
                        0.25 * x[lk] * v[j] / s
                    } else {
                        0.0
                    };
                assert!(
                    (r[row] - want).abs() <= 1e-12,
                    "{what} at {a} v_t, tangent {j}: {} against {want}",
                    r[row]
                );
                if live[j] {
                    assert!(v[j].abs() > 0.1 * vt.min(a.abs() * vt), "{what}: {v:?}");
                }
            }
            central(
                &mut sol,
                &x,
                &ctx,
                (&[f1, f2], 0.0),
                &format!("{what}, |v| = {a} v_t"),
            );
        }
    }
}

/// A wheel (hinge a) and a pawl (hinge b) on parallel axes, a spline law between them with
/// mu 0.3 at the pawl's point: the law's friction case of rung Z.4 (`pawl_cam`), every
/// derivative of the slip in play (`J_t` and kappa both turn with q).
fn pawl_cam() -> Solver {
    let rows: Vec<String> = (0..=8)
        .map(|i| {
            let th = f64::from(i) * std::f64::consts::FRAC_PI_8;
            format!("[{th}, {}]", 0.05 * (1.0 - (2.0 * th).cos()))
        })
        .collect();
    let text = format!(
        r#"{{"involve_scene": 12,
         "bodies": [{{"name": "Frame", "kind": "fixed"}},
                    {{"name": "Anchor", "kind": "fixed", "position": [0, 0.5, 0]}},
                    {{"name": "Wheel", "kind": "hinge", "axis": [0, -1, 0], "mass": 0.05,
                      "inertia": [[2e-5, 0, 0], [0, 2e-5, 0], [0, 0, 2e-5]]}},
                    {{"name": "Pawl", "kind": "hinge", "position": [-0.03, 0, 0.03],
                      "axis": [0, -1, 0], "mass": 0.01, "com": [0.02, 0, 0],
                      "inertia": [[1e-7, 0, 0], [0, 1e-6, 0], [0, 0, 1e-6]]}}],
         "scenario": {{"gravity": [0, 0, 0]}},
         "solver": {{"mode": "tendon"}},
         "tendons": {{"cables": [{{"name": "tie", "EA": 2000, "diameter": 0.001, "slack": 0.05,
                                 "nodes": [{{"type": "end", "body": "Frame", "point": [0, 0, 0.1]}},
                                           {{"type": "end", "body": "Anchor", "point": [0, 0, 0.1]}}]}}],
                      "laws": [{{"name": "cam", "body_a": "Wheel", "body_b": "Pawl",
                                "sense": ">=", "interp": "spline", "mu": 0.3,
                                "point": [0.03, 0, -0.01], "profile": [{}]}}]}}}}"#,
        rows.join(", ")
    );
    built(&text)
}

/// The pass line's law-friction rows: `f + B phi(v_s)`, `B = mu kappa (l_0 + l_1)`, against
/// the central difference of the system, both coordinates free (the box's case) and the
/// wheel given (the kinematic cap's case, which the soft row replaces too).  x = (`v_a`,
/// `v_b`, `l_0`, `l_1`, f) with the pawl pressed (`l_1` 0.4), the pawl's rate set so the slip
/// is each `AT` multiple of `v_t` (the wheel still); and the far slip of rung Z.4's own test
/// (3 rad/s, -0.5 rad/s).
#[test]
fn soft_law_friction_rows_jacobian_is_its_central_difference() {
    let mut sol = pawl_cam();
    sol.q = vec![0.5, 0.0];
    sol.last.law = sol.laws_at(&sol.q);
    sol.soft_for_test(T);
    let vt = SOFT_CREEP / T;
    let h = 1e-3;
    let both = step_ctx(&sol, h, &[]);
    for a in AT {
        let mut x = vec![0.0, 0.0, 0.0, 0.4, 0.05];
        let (_, _, ev) = sol.system(&x, &both).unwrap_or_else(|e| panic!("{e}"));
        let sl = ev.slip[0].unwrap_or_else(|| panic!("the law's friction"));
        x[1] = a * vt / sl.j[1];
        let (r, _, ev) = sol.system(&x, &both).unwrap_or_else(|e| panic!("{e}"));
        let sl = ev.slip[0].unwrap_or_else(|| panic!("the law's friction"));
        let v = sl.j[0] * ev.v1[0] + sl.j[1] * ev.v1[1];
        let b = 0.3 * sl.kappa * 0.4;
        let want = 0.05 + b * phi(v, vt).0;
        assert!(
            (r[4] - want).abs() <= 1e-12,
            "at {a} v_t: {} against {want}",
            r[4]
        );
        central(
            &mut sol,
            &x,
            &both,
            (&[4], 0.0),
            &format!("law, both free, v = {a} v_t"),
        );
    }
    let x = vec![3.0, -0.5, 0.0, 0.4, 0.05];
    central(&mut sol, &x, &both, (&[4], 0.0), "law, both free, far slip");
    // the wheel given at a rate that slips the pawl's point by a few v_t (the kinematic case)
    for a in AT {
        let x0 = [0.0, 0.0, 0.4, 0.05];
        let probe = step_ctx(&sol, h, &[(0, 1e-3)]);
        let (_, _, ev) = sol.system(&x0, &probe).unwrap_or_else(|e| panic!("{e}"));
        let sl = ev.slip[0].unwrap_or_else(|| panic!("the law's friction"));
        let given = step_ctx(&sol, h, &[(0, a * vt / sl.j[0])]);
        central(
            &mut sol,
            &x0,
            &given,
            (&[3], 0.0),
            &format!("law, wheel given, {a} v_t"),
        );
    }
}

/// A pinion (hinge, 2e-5 kg m^2) on a rack (a 0.5 kg slide), efficiency 0.7: a lossy
/// coupling with no backlash, rung U.4's `racked` with no drive.
const RACK: &str = r#"{"involve_scene": 8,
     "bodies": [{"name": "Frame", "kind": "fixed"},
                {"name": "Anchor", "kind": "fixed", "position": [0, 0.5, 0]},
                {"name": "Pinion", "kind": "hinge", "position": [0, 0, 0.3], "axis": [1, 0, 0],
                 "mass": 0.01, "inertia": [[2e-5, 0, 0], [0, 1e-5, 0], [0, 0, 1e-5]]},
                {"name": "Load", "kind": "slide", "position": [0, 0.01, 0.3], "axis": [0, 0, 1],
                 "mass": 0.5}],
     "scenario": {"gravity": [0, 0, -9.81]},
     "solver": {"mode": "tendon"},
     "tendons": {"cables": [{"name": "tie", "EA": 2000, "diameter": 0.001, "slack": 0.05,
                             "nodes": [{"type": "end", "body": "Frame", "point": [0, 0, 0.1]},
                                       {"type": "end", "body": "Anchor", "point": [0, 0, 0.1]}]}],
                  "couplings": [{"name": "rack", "body_a": "Pinion", "body_b": "Load",
                                 "pitch_radius_a": 0.01, "efficiency": 0.7}]},
     "settings": {"step": 0.0005}}"#;

/// The pass line's coupling-loss rows: `f + B phi(v_a)`, `B = loss |rho lc|`, against the
/// central difference of the system, the pinion free (x = (`v_pinion`, `v_load`, lc, f), lc
/// 2 N m, the pinion at each `AT` multiple of its `v_t`) and given (its box's `sign(rho v_a)`
/// smoothed, `f + loss |lc + f| sign(rho) phi(v_a)`; x = (`v_load`, lc, f)).  The pinion's
/// `v_t` is a turn's: `SOFT_CREEP / (lever T)`, its lever its radius of gyration
/// `sqrt(2e-5 / 0.01)` (no stop on it), which the test derives.
#[test]
fn soft_coupling_loss_rows_jacobian_is_its_central_difference() {
    let mut sol = built(RACK);
    sol.soft_for_test(T);
    assert_eq!(sol.model.lossy.len(), 1, "one lossy coupling");
    let lever = (2e-5_f64 / 0.01).sqrt();
    assert!(
        (sol.coord_lever(0) - lever).abs() <= 1e-15,
        "the pinion's lever {} against sqrt(I / m) = {lever}",
        sol.coord_lever(0)
    );
    let vt = SOFT_CREEP / (lever * T);
    let h = sol.model.h;
    let free = step_ctx(&sol, h, &[]);
    for a in AT {
        let x = [a * vt, 0.0, 2.0, 0.1];
        central(
            &mut sol,
            &x,
            &free,
            (&[3], 0.0),
            &format!("loss, a free, {a} v_t"),
        );
        let given = step_ctx(&sol, h, &[(0, a * vt)]);
        let xg = [0.0, 2.0, 0.1];
        central(
            &mut sol,
            &xg,
            &given,
            (&[2], 0.0),
            &format!("loss, a given, {a} v_t"),
        );
    }
}

/// The solver stepped `n` steps of its scene's step.
fn run(sol: &mut Solver, n: usize) {
    let (t0, h) = (sol.t, sol.model.h);
    for i in 0..n {
        #[expect(clippy::cast_precision_loss, reason = "a step count under 2^52")]
        let t1 = t0 + (i + 1) as f64 * h;
        sol.step(h, t1, 0)
            .unwrap_or_else(|e| panic!("step {i} to {t1}: {e}"));
    }
}

/// A slide of `m` kg along x on the world with a drag of `drag` N and no mu, gravity of size
/// G along `down`: its bound is the drag alone, constant.
fn slide_scene(m: f64, drag: f64, down: [f64; 3]) -> String {
    let [gx, gy, gz] = down.map(|x| G * x);
    format!(
        r#"{{"involve_scene": 15,
         "bodies": [{{"name": "Frame", "kind": "fixed"}},
                    {{"name": "Anchor", "kind": "fixed", "position": [0, 0.5, 0]}},
                    {{"name": "B", "kind": "slide", "axis": [1, 0, 0], "mass": {m}}}],
         "scenario": {{"gravity": [{gx}, {gy}, {gz}], "duration": {T}, "output_rate": 100}},
         "solver": {{"mode": "tendon"}},
         "tendons": {{"cables": [
           {{"name": "tie", "EA": 2000, "diameter": 0.001, "slack": 0.05,
             "nodes": [{{"type": "end", "body": "Frame", "point": [0, 0, 0.9]}},
                       {{"type": "end", "body": "Anchor", "point": [0, 0, 0.9]}}]}}],
           "joints": [{{"body": "B", "drag": {drag}}}],
           "settings": {{"step": 0.0001}}}}}}"#
    )
}

/// The pass line's `soft_incline_creep`: a 0.2 kg slide on an incline of angle alpha (gravity
/// turned so its part along the slide is `m g sin(alpha)`), its bound a drag D, at the load
/// ratio `s = m g sin(alpha) / D` = 0.6 (inside the box: the rigid row holds it still).  The
/// soft row's steady state is `D phi(v) = m g sin(alpha)`, so the slide creeps at
///
/// ```text
/// v = v_t s / sqrt(1 - s^2)       (0.75 v_t at s = 0.6)
/// ```
///
/// with `v_t` = `SOFT_CREEP / T` (a slide's lever is 1).  From rest it reaches the rate in a
/// time of order `m v_t / D` (2e-9 s here), so after 100 steps of 1e-4 s the rate is held to
/// the closed form within 1e-6 of it (the row's residual is under `newton_tol` on a slope of
/// `D / v_t`: 1e-8 N over 1e5 N s/m is 1e-13 m/s).  Over the run's T it creeps
/// `v T = s / sqrt(1 - s^2) SOFT_CREEP`.
#[test]
fn soft_incline_creep() {
    let (m, s) = (0.2, 0.6_f64);
    let alpha = 20.0_f64.to_radians();
    let drag = m * G * alpha.sin() / s;
    let mut sol = built(&slide_scene(m, drag, [alpha.sin(), 0.0, -alpha.cos()]));
    sol.soft_for_test(T);
    let vt = SOFT_CREEP / T;
    assert!(
        (sol.coord_lever(0) - 1.0).abs() <= 0.0,
        "a slide's lever: {}",
        sol.coord_lever(0)
    );
    run(&mut sol, 100);
    assert!(
        (sol.last.nf[0] - drag).abs() <= 1e-12 * drag,
        "the bound is the drag: {} against {drag}",
        sol.last.nf[0]
    );
    let want = vt * s / (1.0 - s * s).sqrt();
    let v = sol.v[0];
    println!(
        "incline s = {s}: v = {v:e} m/s against v_t s / sqrt(1 - s^2) = {want:e} m/s \
         (v_t {vt:e}), relative {:e}",
        (v - want).abs() / want
    );
    assert!(
        (v - want).abs() <= 1e-6 * want,
        "the creep {v} against {want}"
    );
    // the rigid row holds the same slide still: the mode, not the scene, is what creeps
    let mut rigid = built(&slide_scene(m, drag, [alpha.sin(), 0.0, -alpha.cos()]));
    run(&mut rigid, 100);
    assert!(
        rigid.v[0].abs() <= 1e-12,
        "the box holds it: {}",
        rigid.v[0]
    );
}

/// The pass line's `soft_slide_decel`: a 0.2 kg slide on a level way, its bound a drag D = 0.5
/// N, launched at 0.05 m/s (5000 `v_t`): the soft row's force is `D phi(v)`, so each step's
/// deceleration `(v0 - v1) / h` (backward Euler: the force at v1) is `D phi(v1) / m`, short
/// of Coulomb's `D / m` by the fraction `1 - phi(v1) <= (v_t / v1)^2 / 2` and never past it.
/// Every step while `v1 > 10 v_t` is held to that window and to `phi(v1)` itself within the
/// step's own resolution (`newton_tol / D` of the force, in its share).
#[test]
fn soft_slide_decel() {
    let (m, drag, v0) = (0.2, 0.5, 0.05);
    let mut sol = built(&slide_scene(m, drag, [0.0, 0.0, -1.0]));
    sol.soft_for_test(T);
    let vt = SOFT_CREEP / T;
    let h = sol.model.h;
    sol.v[0] = v0;
    let (mut steps, mut worst) = (0, 0.0_f64);
    let t0 = sol.t;
    loop {
        let before = sol.v[0];
        let t1 = t0 + f64::from(steps + 1) * h;
        sol.step(h, t1, 0).unwrap_or_else(|e| panic!("{e}"));
        steps += 1;
        let v1 = sol.v[0];
        if v1 <= 10.0 * vt {
            break;
        }
        let a = (before - v1) / h;
        let deficit = 1.0 - a * m / drag;
        let bound = 0.5 * (vt / v1).powi(2);
        let res = sol.model.newton_tol / drag;
        assert!(
            deficit >= -res && deficit <= bound + res,
            "step {steps} at v = {v1}: the deceleration's deficit {deficit:e} outside [0, \
             (v_t / v)^2 / 2 = {bound:e}]"
        );
        assert!(
            (deficit - (1.0 - phi(v1, vt).0)).abs() <= res,
            "step {steps}: {deficit:e} against 1 - phi(v1) = {:e}",
            1.0 - phi(v1, vt).0
        );
        worst = worst.max(deficit / bound);
        assert!(steps < 1000, "it stops within the Coulomb time v0 m / D");
    }
    println!(
        "decel: {steps} steps from {v0} m/s to {:e} m/s, the deficit at most {worst:.6} of \
         (v_t / v)^2 / 2",
        sol.v[0]
    );
    // Coulomb's stopping time, v0 m / D = 0.02 s (200 steps), within the steps the band costs
    assert!(
        (f64::from(steps) - v0 * m / drag / h).abs() <= 2.0,
        "{steps} steps against v0 m / (D h)"
    );
}

/// The pass line's `soft_hinge_hold`: a 0.2 kg arm on a hinge about y, its centre of mass 0.1
/// m out along x, held level under gravity by a drag of torque D at the load ratio `s = m g L
/// / D` = 0.5.  The turn's `v_t` is `SOFT_CREEP / (lever T)`, the lever the arm's radius of
/// gyration about the axis, `sqrt((I_c + m L^2) / m)` (no stop on it), so the arm creeps at
///
/// ```text
/// w = v_t s / sqrt(1 - s^2)     (rad/s; its centre of mass at L w)
/// ```
///
/// held to 1e-6 of it after 100 steps (the angle moves by under 1e-6 rad over them, the
/// torque by `cos` of that).
#[test]
fn soft_hinge_hold() {
    let (m, l, ic, s) = (0.2, 0.1, 1e-4, 0.5_f64);
    let drag = m * G * l / s;
    let text = format!(
        r#"{{"involve_scene": 15,
         "bodies": [{{"name": "Frame", "kind": "fixed"}},
                    {{"name": "Anchor", "kind": "fixed", "position": [0, 0.5, 0]}},
                    {{"name": "Arm", "kind": "hinge", "axis": [0, 1, 0], "mass": {m},
                      "com": [{l}, 0, 0],
                      "inertia": [[{ic}, 0, 0], [0, {ic}, 0], [0, 0, {ic}]]}}],
         "scenario": {{"gravity": [0, 0, -{G}], "duration": {T}, "output_rate": 100}},
         "solver": {{"mode": "tendon"}},
         "tendons": {{"cables": [
           {{"name": "tie", "EA": 2000, "diameter": 0.001, "slack": 0.05,
             "nodes": [{{"type": "end", "body": "Frame", "point": [0, 0, 0.9]}},
                       {{"type": "end", "body": "Anchor", "point": [0, 0, 0.9]}}]}}],
           "joints": [{{"body": "Arm", "drag": {drag}}}],
           "settings": {{"step": 0.0001}}}}}}"#
    );
    let mut sol = built(&text);
    sol.soft_for_test(T);
    let lever = ((ic + m * l * l) / m).sqrt();
    assert!(
        (sol.coord_lever(0) - lever).abs() <= 1e-15,
        "the arm's lever {} against sqrt((I_c + m L^2) / m) = {lever}",
        sol.coord_lever(0)
    );
    let vt = SOFT_CREEP / (lever * T);
    run(&mut sol, 100);
    // the arm turns about +y, which carries +x towards -z: its weight's moment on the angle is
    // +m g L cos(q), so it creeps at a positive rate
    let load = m * G * l * sol.q[0].cos();
    let s_now = load / sol.last.nf[0];
    assert!(
        (s_now - s).abs() <= 1e-9,
        "the load ratio {s_now} against {s}"
    );
    let want = vt * s_now / (1.0 - s_now * s_now).sqrt();
    let w = sol.v[0];
    println!(
        "hinge s = {s}: w = {w:e} rad/s against v_t s / sqrt(1 - s^2) = {want:e} rad/s (v_t \
         {vt:e} rad/s, lever {lever} m), relative {:e}",
        (w - want).abs() / want.abs()
    );
    assert!(
        (w - want).abs() <= 1e-6 * want.abs(),
        "the creep {w} against {want}"
    );
}

/// Rung AI.2 (AI.1's verifier's minor note 10): the fallback's T, which turns `SOFT_CREEP`
/// into each row's `v_t`, is the run's duration as `run::prepare` sets it, and never under one
/// scene step: a solver built without a duration (0), a negative one or a NaN takes the step,
/// so `v_t` is never infinite (a T of 0) nor over `SOFT_CREEP / (lever h)`.
#[test]
fn the_fallbacks_span_is_the_runs_duration_and_never_under_a_step() {
    let mut sol = built(&slide_scene(0.2, 0.5, [0.0, 0.0, -1.0]));
    let h = sol.model.h;
    assert!(h > 0.0, "the scene's step {h}");
    assert_eq!(
        sol.span.to_bits(),
        0.0_f64.to_bits(),
        "a solver built without a duration"
    );
    for (span, want) in [
        (0.0, h),
        (-1.0, h),
        (f64::NAN, h),
        (0.5 * h, h),
        (3.0 * h, 3.0 * h),
        (T, T),
    ] {
        sol.span = span;
        assert_eq!(sol.soft_span().to_bits(), want.to_bits(), "span {span}");
    }
    // run::prepare sets it from the run's duration, the scenario's or the one asked for
    let sc = involve_scene::Scene::parse(&slide_scene(0.2, 0.5, [0.0, 0.0, -1.0]), None)
        .unwrap_or_else(|e| panic!("{e}"));
    let r = crate::run::run(&sc, None, None).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(r.solver.span.to_bits(), sc.scenario.duration.to_bits());
    let r = crate::run::run(&sc, Some(10.0 * h), None).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(r.solver.span.to_bits(), (10.0 * h).to_bits());
}

/// GitHub #21's minimal scene, the ladder's `soft_cup` (rung AI.2): a free disc seated in a
/// right-angle cup on an arm a table turns, against two faces with friction.  It replaced #22's
/// dead point (`soft_dead_point`) here at rung AI.7, whose determined-row rule settles that
/// one rigidly: the pad's stuck row repeated a rate the loop and its normal fix.
const CUP: &str = include_str!("../../../../tests/ladders/soft_cup/scene.json");

/// The time #21's cup is run to here (s): past its first regularized step (0.057682 s, the
/// faces trading the disc's load after the arm's table turns it at 0.05 s), within its 0.1 s.
const CUP_TO: f64 = 0.06;

/// Rung AI.2: a run whose rigid step fails at the halving's floor, and whose rescue fails
/// there too, regularizes the step and goes on, and `Counters::regularized` counts each step
/// the fallback solved.  #21's cup, run to [`CUP_TO`] (its rigid step stopped at 0.057682 s on
/// 1.23.1): it finishes, with at least one regularized step; and a run that never needs the
/// fallback (the slide of `soft_slide_decel`'s scene, rigid) counts none.
#[test]
fn a_regularized_step_is_counted() {
    let sc = involve_scene::Scene::parse(CUP, None).unwrap_or_else(|e| panic!("{e}"));
    let run = crate::run::run(&sc, Some(CUP_TO), None).unwrap_or_else(|e| panic!("{e}"));
    let c = run.solver.counters;
    assert!(c.regularized > 0, "no step regularized: {c:?}");
    assert_eq!(run.solver.span.to_bits(), CUP_TO.to_bits());
    println!(
        "#21's cup to {CUP_TO} s: {} steps, {} halved, {} regularized, {} rescued",
        c.steps, c.halvings, c.regularized, c.rescued
    );
    let sc = involve_scene::Scene::parse(&slide_scene(0.2, 0.5, [0.0, 0.0, -1.0]), None)
        .unwrap_or_else(|e| panic!("{e}"));
    let run = crate::run::run(&sc, None, None).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        run.solver.counters.regularized, 0,
        "a rigid run regularizes none"
    );
}

/// Rung AI.4 (1.24.0's item 2): the fallback's log, which summary.md and the run's
/// `friction_regularized` event read.  #21's cup to [`CUP_TO`] (#22's dead point before rung
/// AI.7): its first regularized step ends after the run's start and within it, softens a
/// friction row of the disc's two faces (`cup_wall`, the contact's, on the disc), the rigid
/// attempt's worst row beside it; the T is the run's, so the point's `v_t` is `SOFT_CREEP /
/// T`; every creep booked is positive and its largest within the bound.  A rigid run's log is
/// empty.
#[test]
fn the_fallback_logs_its_first_step_its_row_and_its_creep() {
    let sc = involve_scene::Scene::parse(CUP, None).unwrap_or_else(|e| panic!("{e}"));
    let run = crate::run::run(&sc, Some(CUP_TO), None).unwrap_or_else(|e| panic!("{e}"));
    let log = &run.solver.soft_log;
    let first = log
        .first
        .as_ref()
        .unwrap_or_else(|| panic!("no first step: {log:?}"));
    println!("#21's cup to {CUP_TO} s: {first:?}, rows {:?}", log.rows);
    assert!(first.t > 0.0 && first.t <= CUP_TO, "{first:?}");
    let row = first
        .row
        .as_ref()
        .unwrap_or_else(|| panic!("no row: {first:?}"));
    assert_eq!(row.kind, "contact friction");
    assert_eq!(row.element, "contact \"cup_wall\"");
    assert_eq!(row.body, "Disc");
    assert_eq!(row.named, Some(("contact", "cup_wall".to_string())));
    assert_eq!(
        row.said(),
        "the contact friction row of contact \"cup_wall\""
    );
    assert!(
        first
            .stalled
            .as_ref()
            .is_some_and(|s| s.said().starts_with("the ") && !s.element.is_empty()),
        "{first:?}"
    );
    assert_eq!(log.span.to_bits(), CUP_TO.to_bits());
    assert_eq!(log.vt().to_bits(), (SOFT_CREEP / CUP_TO).to_bits());
    // (rung AM.13) each softened row took part in at least one regularized step and no more
    // than the run took, and travelled (slip or creep) a length that is a number
    let n = run.solver.counters.regularized;
    assert!(!log.rows.is_empty(), "{log:?}");
    for b in &log.rows {
        assert!(b.steps > 0 && b.steps <= n, "{b:?} of {n}");
        assert!(b.slip >= 0.0 && b.creep >= 0.0 && b.share < 1.0, "{b:?}");
    }
    if let Some(b) = log.largest() {
        assert!(b.creep > 0.0 && b.creep <= SOFT_CREEP, "{log:?}");
    }
    let sc = involve_scene::Scene::parse(&slide_scene(0.2, 0.5, [0.0, 0.0, -1.0]), None)
        .unwrap_or_else(|e| panic!("{e}"));
    let run = crate::run::run(&sc, None, None).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        run.solver.soft_log,
        super::SoftLog::default(),
        "a rigid run logs none"
    );
    assert_eq!(run.solver.soft_log.vt().to_bits(), 0.0_f64.to_bits());
}

/// GitHub #19's minimal scene, the ladder's `soft_jam` (rung AI.2): a ratchet's wheel driven by
/// a constant load into its law's holding face past the jam angle, its light pawl on a spring.
const JAM: &str = include_str!("../../../../tests/ladders/soft_jam/scene.json");

/// Rung AI.2: at a convex knot of a law's table, both its rows engaged, the regularized step
/// keeps the law's friction on (the rigid step's box opens it there: a third constraint on
/// two coordinates), along the line of the row carrying the larger contact force (`kappa_j`
/// times its margin, `Solver::knot_on`) and bounded by that row's alone, `f + mu kappa l_on
/// phi(v_s)`; the other row's multiplier has no column in it.  The jam's wheel at its face's
/// top knot (`q_a` 0.01 rad), the pawl on the crest, the face's row (odd, 1) carrying 0.5 and
/// the flat's 0.2: the slip along the face (f' = -15), the row's value and its Jacobian
/// against the central difference at each `AT` multiple of `v_t`; and the rigid step's row
/// there is `r = f`.
#[test]
fn soft_law_friction_at_a_knot_rides_the_row_of_the_larger_force() {
    let mut sol = built(JAM);
    sol.q = vec![0.01, 0.0];
    sol.last.law = sol.laws_at(&sol.q);
    let h = 1e-4;
    let ctx = step_ctx(&sol, h, &[]);
    let mu = sol.model.laws[0].mu;
    let x0 = vec![0.0, 0.0, 0.2, 0.5, 0.05];
    let (r, ..) = sol.system(&x0, &ctx).unwrap_or_else(|e| panic!("{e}"));
    assert!(
        (r[4] - x0[4]).abs() <= 0.0,
        "the rigid step's friction at the knot is open: {}",
        r[4]
    );
    sol.soft_for_test(T);
    let vt = SOFT_CREEP / T;
    for a in AT {
        let mut x = x0.clone();
        let (_, _, ev) = sol.system(&x, &ctx).unwrap_or_else(|e| panic!("{e}"));
        assert!(
            ev.law[0].rows.iter().all(Option::is_some),
            "both rows at the knot"
        );
        let sl = ev.slip[0].unwrap_or_else(|| panic!("the law's friction"));
        assert!(
            (sl.fp + 15.0).abs() <= 1e-9,
            "the slip along the face: {}",
            sl.fp
        );
        x[1] = a * vt / sl.j[1];
        let (r, jm, ev) = sol.system(&x, &ctx).unwrap_or_else(|e| panic!("{e}"));
        let sl = ev.slip[0].unwrap_or_else(|| panic!("the law's friction"));
        let v = sl.j[0] * ev.v1[0] + sl.j[1] * ev.v1[1];
        let want = x[4] + mu * sl.kappa * x[3] * phi(v, vt).0;
        assert!(
            (r[4] - want).abs() <= 1e-12 * want.abs().max(1.0),
            "at {a} v_t: {} against {want}",
            r[4]
        );
        assert!(
            jm[4 * x.len() + 2].abs() <= 0.0,
            "the flat's multiplier has no column"
        );
        central(
            &mut sol,
            &x,
            &ctx,
            (&[4], 0.0),
            &format!("law at a knot, v = {a} v_t"),
        );
    }
}

/// Rung AI.2, attempt 3: the line the knot's friction rides is the row carrying the larger
/// contact force, `kappa_j l_j` (a solved knot's gaps at their `g_ref`, so each row's margin
/// is `gam l_j`), not the larger multiplier.  The jam's face is steep (f' = -15), its kappa
/// the flat's times `|f' e - u| / |u|`, so the face carries the contact at multipliers where
/// the flat's is the larger: GitHub #19's jam with mu 0.2 to 0.8, and at 1 to 6 N with mu
/// 0.15, stopped with the friction on the flat's line.  Derived from the two lines' kappa,
/// each read off the slip the step builds where its row is the only one loaded: the face's
/// below `l_0 / l_1 = kappa_1 / kappa_0`, the flat's above it, each side at one part in 1e6;
/// and the flat's multiplier at 0.5 against the face's 0.2 (the old rule's flat) on the
/// face's side.
#[test]
fn soft_law_friction_at_a_knot_rides_the_larger_contact_force() {
    let mut sol = built(JAM);
    sol.q = vec![0.01, 0.0];
    sol.last.law = sol.laws_at(&sol.q);
    let h = 1e-4;
    let ctx = step_ctx(&sol, h, &[]);
    sol.soft_for_test(T);
    // the slip the step builds at the knot at rest, the law's multipliers (l_0, l_1)
    let mut slip = |l0: f64, l1: f64| {
        let x = vec![0.0, 0.0, l0, l1, 0.0];
        let (_, _, ev) = sol.system(&x, &ctx).unwrap_or_else(|e| panic!("{e}"));
        ev.slip[0].unwrap_or_else(|| panic!("the law's friction"))
    };
    let face = slip(0.0, 1.0);
    let flat = slip(1.0, 0.0);
    assert!(
        (face.fp + 15.0).abs() <= 1e-9,
        "the face's line: {}",
        face.fp
    );
    assert!(flat.fp.abs() <= 1e-9, "the flat's line: {}", flat.fp);
    let ratio = face.kappa / flat.kappa;
    println!(
        "kappa: the face's {} and the flat's {}, the switch at l_0 / l_1 = {ratio}",
        face.kappa, flat.kappa
    );
    assert!(
        ratio > 0.5 / 0.2,
        "the face's kappa over the flat's: {ratio}"
    );
    let l1 = 0.2;
    for (l0, want, what) in [
        (0.5, -15.0, "the flat's multiplier the larger"),
        (l1 * ratio * (1.0 - 1e-6), -15.0, "just below the switch"),
        (l1 * ratio * (1.0 + 1e-6), 0.0, "just above the switch"),
    ] {
        let fp = slip(l0, l1).fp;
        assert!(
            (fp - want).abs() <= 1e-9,
            "{what} (l_0 {l0}, l_1 {l1}): the friction on f' {fp}, not {want}"
        );
    }
}

/// Rung AI.2, attempt 4: at a convex knot the step enters (one row open at the step's start,
/// its line extended to the start's `q_a` more than `GAP_HOLD` from b's start, the other
/// seated), the friction rides the row the step enters, whatever the contact forces; the
/// force rule (`soft_law_friction_at_a_knot_rides_the_larger_contact_force`) is for a knot
/// the step starts on.  GitHub #19's jam with mu 1.1 to 2: the wheel arriving from the crest
/// into the face, the face's friction (`mu kappa |J_t[b]|` = mu x 10.71) pulls the pawl so hard
/// that the flat's push balancing it, `kappa_0 l_0`, passes the face's `kappa_1 l_1` at the
/// solved knot (100 x 40 against 1076 x 2.66 at mu 1.5): the force rule put the friction on
/// the flat's line there, and on the face's line one iterate short of it, so Newton's full
/// step was refused every iterate and the regularized step stopped.  The start on the crest
/// a millionth of a radian short of the knot, the iterate at the knot: the friction on the
/// face's line at multipliers on both sides of the force rule's switch.
#[test]
fn soft_law_friction_at_a_knot_rides_the_row_the_step_enters() {
    let mut sol = built(JAM);
    let d = 1e-6;
    sol.q = vec![0.01 - d, 0.0];
    sol.last.law = sol.laws_at(&sol.q);
    let h = 1e-4;
    let ctx = step_ctx(&sol, h, &[]);
    sol.soft_for_test(T);
    let mut slip = |l0: f64, l1: f64| {
        let x = vec![d / h, 0.0, l0, l1, 0.0];
        let (_, _, ev) = sol.system(&x, &ctx).unwrap_or_else(|e| panic!("{e}"));
        assert!(
            ev.law[0].rows.iter().all(Option::is_some),
            "both rows at the knot: q_a {}",
            ev.q1[0]
        );
        ev.slip[0].unwrap_or_else(|| panic!("the law's friction"))
    };
    // the force rule's switch, kappa_1 / kappa_0, each read where the step starts on the knot
    // and only its row is loaded (as the force rule's test reads them)
    let ratio = {
        let mut on = built(JAM);
        on.q = vec![0.01, 0.0];
        on.last.law = on.laws_at(&on.q);
        let ctx = step_ctx(&on, h, &[]);
        on.soft_for_test(T);
        let mut kappa = |l0: f64, l1: f64| {
            let (_, _, ev) = on
                .system(&[0.0, 0.0, l0, l1, 0.0], &ctx)
                .unwrap_or_else(|e| panic!("{e}"));
            ev.slip[0]
                .unwrap_or_else(|| panic!("the law's friction"))
                .kappa
        };
        kappa(0.0, 1.0) / kappa(1.0, 0.0)
    };
    assert!(ratio > 1.0, "the face's kappa over the flat's: {ratio}");
    let l1 = 2.66;
    for (l0, what) in [
        (0.5 * l1 * ratio, "below the force rule's switch"),
        (2.0 * l1 * ratio, "above it (the jam's knot at mu 1.5)"),
    ] {
        let fp = slip(l0, l1).fp;
        assert!(
            (fp + 15.0).abs() <= 1e-9,
            "{what} (l_0 {l0}, l_1 {l1}): the friction on f' {fp}, not the face's -15"
        );
    }
}

/// Rung AM.13 (GitHub #41, triage 0047): [`super::SoftLog::book`] on three rows over two
/// steps, by hand: a row at its bound within `newton_tol` books its travel as slip, one below
/// it as creep with its load share, one with no bound is not booked, and each row counts the
/// steps it carried a bound in.  Until 1.26.0 only the creep was booked, and a row at its
/// bound (0047's worm's loss row at 57 band catches) was in no line of the summary.
#[test]
fn the_log_books_slip_at_the_bound_creep_below_it_and_each_rows_steps() {
    use super::soft::{SoftSeen, SoftStalled};
    use super::{SoftLog, SoftRow};
    let tol = 1e-8;
    let row = |name: &str| SoftRow {
        kind: "law friction",
        element: format!("law {name:?}"),
        body: "Wheel".into(),
        named: Some(("law", name.into())),
    };
    let seen = |name: &str, travel: f64, bound: f64, force: f64| SoftSeen {
        row: row(name),
        travel,
        bound,
        force,
    };
    let stalled = SoftStalled {
        kind: "coupling loss",
        element: "coupling \"worm\"".into(),
    };
    let mut log = SoftLog::default();
    // step 1: "flank" at its bound (short of it by half the tolerance), "hold" at 0.6 of it,
    // "idle" carrying none
    log.book(
        (0.25, tol),
        vec![
            seen("flank", 3e-6, 2.0, 2.0 - 0.5 * tol),
            seen("hold", 2e-7, 1.0, 0.6),
            seen("idle", 5e-6, 0.0, 0.0),
        ],
        Some(stalled.clone()),
    );
    // step 2: "flank" below its bound by twice the tolerance, "hold" at it; the stalled row of
    // a later step is not the first's
    log.book(
        (0.5, tol),
        vec![
            seen("flank", 4e-7, 2.0, 2.0 - 2.0 * tol),
            seen("hold", 1e-6, 1.0, 1.0),
            seen("idle", 5e-6, 0.0, 0.0),
        ],
        None,
    );
    println!("{log:#?}");
    let first = log.first.as_ref().unwrap();
    assert_eq!(first.t.to_bits(), 0.25_f64.to_bits());
    assert_eq!(
        first.row,
        Some(row("hold")),
        "the first step's creep is hold's"
    );
    assert_eq!(first.stalled, Some(stalled));
    assert_eq!(
        first.stalled.as_ref().unwrap().said(),
        "the coupling loss row of coupling \"worm\""
    );
    let names: Vec<&str> = log.rows.iter().map(|b| b.row.element.as_str()).collect();
    assert_eq!(
        names,
        ["law \"flank\"", "law \"hold\""],
        "idle carries no bound"
    );
    let (flank, hold) = (&log.rows[0], &log.rows[1]);
    assert_eq!(
        (flank.steps, flank.slip, flank.creep),
        (2, 3e-6, 4e-7),
        "{flank:?}"
    );
    assert_eq!(flank.share.to_bits(), ((2.0 - 2.0 * tol) / 2.0).to_bits());
    assert_eq!(
        (hold.steps, hold.slip, hold.creep),
        (2, 1e-6, 2e-7),
        "{hold:?}"
    );
    assert_eq!(hold.share.to_bits(), 0.6_f64.to_bits());
    let largest = log.largest().unwrap();
    assert_eq!(largest.row, row("flank"), "4e-7 m over 2e-7 m");
}

/// A regularized step of the solver's own step from its state, through the fallback
/// (`Solver::regularize`, the step's warm start as `step_in` passes it), committed as a step
/// is: its log books it.
fn regularized_step(sol: &mut Solver, stalled: Option<super::soft::SoftStalled>) {
    let h = sol.model.h;
    let t1 = sol.t + h;
    let warm0 = sol.warm.clone();
    let (res, _) = sol
        .regularize(h, t1, &warm0, stalled)
        .unwrap_or_else(|e| panic!("{e}"));
    let (ev, ctx) = res.unwrap_or_else(|| panic!("the regularized step at {t1} did not solve"));
    sol.commit(ev, &ctx, h);
}

/// Rung AM.13 (GitHub #41, triage 0047): the fallback's log over real regularized steps.  A
/// slide launched at 0.5 m/s on a level way against a drag D of 0.5 N (50000 times `v_t`,
/// 1e-5 m/s; at 50 steps of 2.5 m/s^2 still over 0.48 m/s) is at its bound to `newton_tol`
/// (the smooth law's shortfall `D (v_t / v)^2 / 2`, 1.1e-10 N at most; at 0.05 m/s it would be
/// 1e-8 N, the tolerance itself, and a slower slide is creep by the rule): each step
/// books its travel `|v1| h` as slip and none as creep, and the row counts every step.  The
/// slide on `soft_incline_creep`'s incline at the load share s = 0.6 is held below its bound:
/// each step books creep and no slip, its share settling at s (within 1e-6, the creep's own
/// test), and the run's largest creep is its row's.
#[test]
fn a_regularized_slide_books_its_slip_at_the_bound_and_its_creep_below_it() {
    let n = 50;
    let (m, drag, v0) = (0.2, 0.5, 0.5);
    let mut sol = built(&slide_scene(m, drag, [0.0, 0.0, -1.0]));
    sol.span = T;
    sol.v[0] = v0;
    let mut travel = 0.0;
    for _ in 0..n {
        regularized_step(&mut sol, None);
        travel += sol.v[0].abs() * sol.model.h;
    }
    let log = &sol.soft_log;
    println!("sliding: {:?}, travel {travel:e} m", log.rows);
    assert_eq!(log.rows.len(), 1, "{log:?}");
    let b = &log.rows[0];
    assert_eq!((b.row.kind, b.row.body.as_str()), ("friction", "B"));
    assert_eq!(b.steps, n);
    assert!(
        b.creep.to_bits() == 0.0_f64.to_bits() && b.share.to_bits() == 0.0_f64.to_bits(),
        "{b:?}"
    );
    assert!(
        (b.slip - travel).abs() <= 1e-12 * travel,
        "{} against {travel}",
        b.slip
    );
    assert!(log.largest().is_none(), "nothing crept");
    let first = log.first.as_ref().unwrap();
    assert_eq!(
        first.row.as_ref(),
        Some(&b.row),
        "the row farthest below its bound"
    );
    assert_eq!(first.stalled, None);

    let s = 0.6_f64;
    let alpha = 20.0_f64.to_radians();
    let drag = m * G * alpha.sin() / s;
    let mut sol = built(&slide_scene(m, drag, [alpha.sin(), 0.0, -alpha.cos()]));
    sol.span = T;
    let stalled = super::soft::SoftStalled {
        kind: "friction",
        element: "body \"B\"".into(),
    };
    regularized_step(&mut sol, Some(stalled.clone()));
    for _ in 1..n {
        regularized_step(&mut sol, None);
    }
    let log = &sol.soft_log;
    println!("held at s = {s}: {:?}", log.rows);
    let b = &log.rows[0];
    assert_eq!(b.steps, n);
    assert!(
        b.slip.to_bits() == 0.0_f64.to_bits() && b.creep > 0.0,
        "{b:?}"
    );
    assert!((b.share - s).abs() <= 1e-6 * s, "{} against {s}", b.share);
    assert_eq!(log.largest().map(|b| &b.row), Some(&b.row));
    assert_eq!(
        log.first.as_ref().and_then(|f| f.stalled.clone()),
        Some(stalled)
    );
}
