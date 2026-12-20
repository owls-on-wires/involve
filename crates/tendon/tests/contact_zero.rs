//! Rung AM.13 (GitHub #42, triage 0048): a contact's zero, the force the step's rate resolution
//! puts through the touch, `law_reach(newton_tol, gam) / gam` (`Solver::contact_zero`), on the
//! ladder's `contact_touch_no_load` (#42's gripper pad, its minimal scene as written by Involve).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use involve_geom::consts::GAP_HOLD;
use involve_tendon::solver::{contact_force_tol, law_reach};

/// The case's frames, each its time, `gripA`'s normal force and its zero at the frame, from a
/// run through `run_with`, as the route monitor reads them.
fn frames() -> (Vec<(f64, f64, f64)>, f64) {
    let path = involve_testkit::repo_root().join("tests/cases/contact_touch_no_load/scene.json");
    let sc = involve_scene::Scene::load(&path).unwrap_or_else(|e| panic!("{e}"));
    let mut out = Vec::new();
    let mut tol = f64::NAN;
    let run = involve_tendon::run::run_with(&sc, None, None, &mut |sol, _| {
        tol = sol.model.newton_tol;
        let (zero, gam) = (sol.contact_zero(0), sol.contact_gam(0, sol.model.h));
        let want = law_reach(tol, gam) / gam;
        // the monitor's batch form (1.27.0's close, `Solver::contact_zeros`) is the same
        // number to the bit
        let each: Vec<u64> = (0..sol.model.contacts.len())
            .map(|k| sol.contact_zero(k).to_bits())
            .collect();
        let all: Vec<u64> = sol.contact_zeros().iter().map(|z| z.to_bits()).collect();
        assert_eq!(all, each, "at {} s", sol.t);
        assert!(
            (zero - want).abs() <= 1e-15 * want,
            "at {} s: {zero:e} against law_reach / gam = {want:e}",
            sol.t
        );
        assert!(
            zero - tol >= 0.5 * GAP_HOLD / gam,
            "at {} s: {zero:e}",
            sol.t
        );
        out.push((sol.t, sol.contact_force()[0], zero));
    })
    .unwrap();
    assert!(run.error.is_none(), "{:?}", run.error);
    (out, tol)
}

/// The zero at every frame is `law_reach(newton_tol, gam) / gam`, `gam` the contact's row's at
/// the scene's step (`Solver::contact_gam`), so at least the open row's, `newton_tol /
/// CONTACT_OPEN_SCALE` (`contact_force_tol`), by `GAP_HOLD / gam`; at the catch's frame (the first whose force passes the open row's
/// zero) the force is over its zero, a close; at every frame after the catch's next, the block
/// riding with the jaw under no load, the force is under its zero, and at least one such frame
/// is over the open row's zero (on the batch's base the frame at 0.273 s read 3.95247e-08 N
/// against the open row's 1e-8 N and wrote a close and an open): the zero there is the
/// engaged row's, past that force.
#[test]
fn an_engaged_touch_under_no_load_is_under_its_zero_and_the_catch_over_it() {
    let (f, tol) = frames();
    let open = contact_force_tol(tol);
    assert!(
        f.iter().all(|&(_, _, z)| z >= open),
        "a zero under the open row's"
    );
    let catch = f
        .iter()
        .position(|&(_, n, _)| n > open)
        .expect("the pad catches the block");
    let (t, n, z) = f[catch];
    println!("the catch at {t} s: normal {n:e} N, zero {z:e} N (open row's {open:e})");
    assert!(n > z, "the catch is a close");
    // the frames after the catch's next whose force passes the open row's zero: the base's
    // close (one, at 0.273 s, 3.95247e-08 N) is among them, each under its own zero now
    let mut noisy = 0;
    for &(t, n, z) in &f[catch + 2..] {
        assert!(n <= z, "at {t} s: {n:e} N over its zero {z:e} N");
        if n > open {
            noisy += 1;
            println!("at {t} s: normal {n:e} N over the open row's zero, under its own {z:e} N");
        }
    }
    assert!(
        noisy >= 1,
        "no frame of noise over the open row's zero: the case tests nothing"
    );
}

/// `contact_driven_slip`'s block (0.02 kg on a slide, pressed onto the driven pad's plate by its
/// weight alone, gravity along the slide) at the scene step `h`, to 2 ms at 5000 frames a
/// second: at each frame its normal force and its zero.
fn resting(h: f64) -> Vec<(f64, f64)> {
    let path = involve_testkit::repo_root().join("tests/cases/contact_driven_slip/scene.json");
    let text = std::fs::read_to_string(&path).unwrap();
    // version 19 (rung AN.6): the scenario's last field closes it, and the step is the
    // top-level `solver` section's
    for key in [
        "\"duration\": 0.1,",
        "\"output_rate\": 1000\n",
        "\"scenario\": {",
    ] {
        assert_eq!(
            text.matches(key).count(),
            1,
            "contact_driven_slip's scene has one {key}"
        );
    }
    assert!(
        !text.contains("\"solver\""),
        "contact_driven_slip states no solver settings"
    );
    let text = text
        .replace("\"duration\": 0.1,", "\"duration\": 0.002,")
        .replace("\"output_rate\": 1000\n", "\"output_rate\": 5000\n")
        .replace(
            "\"scenario\": {",
            &format!("\"solver\": {{\"step\": {h:e}}},\n \"scenario\": {{"),
        );
    let sc = involve_scene::Scene::parse(&text, Some(path)).unwrap_or_else(|e| panic!("{e}"));
    let mut out = Vec::new();
    let run = involve_tendon::run::run_with(&sc, None, None, &mut |sol, _| {
        if sol.t > 0.0 {
            out.push((sol.contact_force()[0], sol.contact_zero(0)));
        }
    })
    .unwrap();
    assert!(run.error.is_none(), "{:?}", run.error);
    out
}

/// The zero's stated bound (rung AM.13; `docs/model.md`, "The events"): a contact whose steady
/// load is under `GAP_HOLD m / h^2` reads open, so a body resting by its weight alone reads
/// open at a scene step under `h* = sqrt(GAP_HOLD / g)` (3.19e-7 s) and closed over it.  Held at
/// `1.25 h*` (its weight over its zero at every frame) and `0.8 h*` (under it at every frame),
/// the weight `m g` read to `newton_tol` at both.
#[test]
fn a_body_resting_by_its_weight_reads_open_under_the_step_sqrt_gap_hold_over_g() {
    let g = 9.81;
    let star = (GAP_HOLD / g).sqrt();
    let weight = 0.02 * g;
    for (k, closed) in [(1.25, true), (0.8, false)] {
        let f = resting(k * star);
        assert!(!f.is_empty());
        for &(n, z) in &f {
            assert!(
                (n - weight).abs() <= 1e-8,
                "at {k} h*: the weight {weight}, read {n}"
            );
            assert_eq!(
                n > z,
                closed,
                "at {k} h* = {:e} s: {n:e} N against {z:e} N",
                k * star
            );
        }
        println!(
            "at {k} h* = {:e} s: the weight {weight} N, the zero {:e} N",
            k * star,
            f[0].1
        );
    }
}
