//! The crank-slider's pin reaction converges at first order through two
//! turns (1.13.0; the slider's place is exact at every step, so what converges is the pin
//! reaction, not the position): the ladder's `crank_slider` scene (`tests/cases/`), run
//! in process at its step h, h / 2 and h / 4, its pin `rod_slider`'s
//! reaction on the rod along the slider's line (the multipliers through
//! `Loop::force`) read at the crank's every 15 degrees over its two turns.
//!
//! The derivation (the ladder's `CrankSlider` doc):
//! the crank is the table's at every step end and the pin closes the loop
//! there, so each slider place `x_n` is exact, and the slider (alone on a
//! frictionless slide, gravity across it) is held along its line by the pin
//! alone: the reaction is its momentum row over exact places, `-m_s (x_n -
//! 2 x_(n-1) + x_(n-2)) / h^2`, whose error against `-m_s x''(t)` is
//!
//! ```text
//! e(h) = C h + D h^2 + E h^3,  C = m_s x''',  D = -(7/12) m_s x'''',
//! E = (1/4) m_s x^(5)
//! ```
//!
//! (x's time derivatives, `omega^k d^k x / d th^k` with x(th) = r cos(th) +
//! sqrt(l^2 - r^2 sin^2(th)), by Taylor-mode arithmetic: no finite
//! difference).  So the ratio of successive errors is
//!
//! ```text
//! e(h) / e(h/2) = 2 (1 + a) / (1 + a / 2) = 2 (1 + a / 2) - a^2 / 2 + ...,
//! a = D h / C,
//! ```
//!
//! and with the E term, `2 (1 + D h / (2 C))` within `a^2 / 2 + (3 / 2) |E|
//! h^2 / |C|` of it.  The solve adds at most eps = 5 `newton_tol` to a read (the
//! slider's row within `newton_tol`, and the three places it differences each
//! within `newton_tol gam` of closed, `gam = h^2 / mmax`, `mmax` the slider's
//! mass: 4 `newton_tol` through the second difference), so a ratio moves by at
//! most 2 eps (1 / |e(h)| + 1 / |e(h/2)|).  Each ratio is held to `2 (1 + D h /
//! (2 C))` within twice the sum of those terms (the next terms' size, with as
//! much again), at every read where the step's error is the read's, |C| h at
//! least a hundred `newton_tol` (the ladder's rule: not at a dead centre,
//! where x''' = 0 and the error is second order); the reads it leaves out are
//! named.  Each is also held within the ladder harness's `ORDER_BAND` of
//! `2 (1 + D h / (2 C))`, the pass line's words: the constant read from
//! `crates/involve/tests/ladders.rs` itself ([`order_band`]), so the two
//! cannot drift apart.  The print gives the worst `|ratio - 2 (1 + D h / (2
//! C))|` against both.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::f64::consts::PI;

use involve_geom::num::{dot, norm, sub};
use involve_tendon::model::Prescribed;
use involve_tendon::{Model, Solver};

/// The ladder harness's `ORDER_BAND`, read from its source (the one place
/// it is written): the line `const ORDER_BAND: f64 = ...;`.
fn order_band() -> f64 {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../involve/tests/ladders.rs");
    let text = std::fs::read_to_string(path).unwrap();
    let line = text
        .lines()
        .find(|l| l.starts_with("const ORDER_BAND: f64 = "))
        .unwrap();
    line["const ORDER_BAND: f64 = ".len()..]
        .trim_end_matches(';')
        .parse()
        .unwrap()
}

/// A truncated Taylor series, the coefficients of e^0 to e^5.
type Jet = [f64; 6];

fn mul(a: Jet, b: Jet) -> Jet {
    std::array::from_fn(|k| (0..=k).map(|i| a[i] * b[k - i]).sum())
}

/// sqrt of a series whose constant is positive.
fn sqrt(a: Jet) -> Jet {
    let mut s = [0.0; 6];
    s[0] = a[0].sqrt();
    for k in 1..6 {
        let cross: f64 = (1..k).map(|j| s[j] * s[k - j]).sum();
        s[k] = (a[k] - cross) / (2.0 * s[0]);
    }
    s
}

/// x(th) and its derivatives in th to the fifth.
#[expect(
    clippy::many_single_char_names,
    reason = "the crank-slider's lengths and the series, named as in the doc"
)]
fn place(r: f64, l: f64, th: f64) -> [f64; 6] {
    let (c, s) = (th.cos(), th.sin());
    let cos: Jet = [c, -s, -c / 2.0, s / 6.0, c / 24.0, -s / 120.0];
    let sin: Jet = [s, c, -s / 2.0, -c / 6.0, s / 24.0, c / 120.0];
    let mut g: Jet = mul(sin, sin).map(|x| -r * r * x);
    g[0] += l * l;
    let root = sqrt(g);
    let x: Jet = std::array::from_fn(|k| r * cos[k] + root[k]);
    let fact = [1.0, 1.0, 2.0, 6.0, 24.0, 120.0];
    std::array::from_fn(|k| x[k] * fact[k])
}

/// The scene's setting: r, l, the slider's mass and unit axis, omega, the
/// table's end, the step.
struct Setting {
    r: f64,
    l: f64,
    m: f64,
    u: [f64; 3],
    omega: f64,
    end: f64,
    h: f64,
    tol: f64,
}

fn setting(sc: &involve_scene::Scene) -> Setting {
    let md = Model::new(sc, None).unwrap();
    let body = |n: &str| md.bodies.iter().find(|b| b.name == n).unwrap();
    let (crank, rod, slider) = (body("Crank"), body("Rod"), body("Slider"));
    assert_eq!(md.loops.len(), 1, "one pin");
    let pin = &md.loops[0];
    assert_eq!(
        (pin.a, pin.b),
        (rod.i, slider.i),
        "the pin on the rod and the slider"
    );
    let Some(Some(Prescribed::Table { t, q })) = crank.dof().map(|i| md.pres[i].clone()) else {
        panic!("the crank on an angle table")
    };
    assert!(
        t.len() == 2 && t[0] == 0.0 && q[0] == 0.0,
        "one stretch from rest at 0"
    );
    let omega = (q[1] - q[0]) / (t[1] - t[0]);
    assert!(
        (q[1] - 4.0 * PI).abs() <= 1e-12,
        "two turns of the crank: {} rad",
        q[1]
    );
    assert!(
        dot(md.g, slider.frame.axis).abs() <= 0.0,
        "gravity across the slide: the pin holds the slider alone along it"
    );
    Setting {
        r: norm(sub(rod.frame.p0, crank.frame.p0)),
        l: norm(pin.pa),
        m: slider.mass,
        u: slider.frame.axis,
        omega,
        end: t[1],
        h: md.h,
        tol: md.newton_tol,
    }
}

/// The reaction on the rod along the line at each of `times`, the scene run
/// at the step `h`.
fn reactions(sc: &involve_scene::Scene, h: f64, u: [f64; 3], times: &[f64]) -> Vec<f64> {
    let mut sol = Solver::new(Model::new(sc, Some(h)).unwrap()).unwrap();
    times
        .iter()
        .map(|&t| {
            sol.advance(t).unwrap();
            let joints = sol.model.tree.at(&sol.q);
            dot(sol.model.loops[0].force(&joints, &sol.lp), u)
        })
        .collect()
}

#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "the derivation's quantities, named as in the doc"
)]
#[expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a read's index, a few dozen, and the count of them, a positive whole number: exact in f64"
)]
fn the_crank_sliders_pin_reaction_converges_at_first_order_through_two_turns() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/cases/crank_slider/scene.json"
    );
    let text = std::fs::read_to_string(path).unwrap();
    let sc = involve_scene::Scene::parse(&text, None).unwrap();
    sc.validate().unwrap();
    let s = setting(&sc);
    let eps = 5.0 * s.tol;
    let order = order_band();
    // every 15 degrees of the crank over its two turns, each a whole number of steps at h / 4
    let per = (s.end * s.omega / (PI / 12.0)).round() as usize;
    let reads: Vec<(f64, f64)> = (1..per)
        .map(|k| {
            let th = k as f64 * PI / 12.0;
            (th, th / s.omega)
        })
        .collect();
    for &(_, t) in &reads {
        let n = t / (s.h / 4.0);
        assert!(
            (n - n.round()).abs() <= 1e-9 * n,
            "a read at {t} s on a step's end"
        );
    }
    let times: Vec<f64> = reads.iter().map(|r| r.1).collect();
    let runs: Vec<Vec<f64>> = [1.0, 2.0, 4.0]
        .iter()
        .map(|d| reactions(&sc, s.h / d, s.u, &times))
        .collect();
    let (mut held, mut left, mut worst) = (0, Vec::new(), (0.0_f64, 0.0_f64, 0.0_f64));
    for (k, &(th, _)) in reads.iter().enumerate() {
        let x = place(s.r, s.l, th);
        let w = s.omega;
        let want = -s.m * x[2] * w * w;
        let (c, d, e) = (
            s.m * x[3] * w.powi(3),
            -7.0 / 12.0 * s.m * x[4] * w.powi(4),
            0.25 * s.m * x[5] * w.powi(5),
        );
        if (c * s.h).abs() < 100.0 * s.tol {
            left.push(format!(
                "{:.0} deg (C h = {:.2e} N)",
                th.to_degrees(),
                c * s.h
            ));
            continue;
        }
        held += 1;
        let err: Vec<f64> = runs.iter().map(|r| r[k] - want).collect();
        assert!(
            err[0].abs() <= 2.0 * c.abs() * s.h + eps,
            "{:.0} deg: the reaction {} N against -m_s x'' = {want} N",
            th.to_degrees(),
            runs[0][k]
        );
        for (j, hj) in [s.h, s.h / 2.0].into_iter().enumerate() {
            let ratio = err[j] / err[j + 1];
            let a = d * hj / c;
            let predicted = 2.0 * (1.0 + a / 2.0);
            let band = 2.0
                * (a * a / 2.0
                    + 1.5 * e.abs() * hj * hj / c.abs()
                    + 2.0 * eps * (1.0 / err[j].abs() + 1.0 / err[j + 1].abs()));
            let off = (ratio - predicted).abs();
            assert!(
                off <= band && off <= order,
                "{:.0} deg, h / {}: the ratio {ratio} against 2 (1 + D h / 2 C) = {predicted}, \
                 off by {off:e} past {band:e} or ORDER_BAND {order}",
                th.to_degrees(),
                1 << j
            );
            if off > worst.0 {
                worst = (off, band, th.to_degrees());
            }
        }
    }
    println!(
        "crank_slider: {held} reads of {} held over two turns, the worst ratio {:.3e} off 2 (1 + \
         D h / 2 C) at {:.0} deg against its band {:.3e} and ORDER_BAND {order}; left out (|C| h under \
         a hundred newton_tol: the dead centres, and where x''' changes sign): {}",
        reads.len(),
        worst.0,
        worst.2,
        worst.1,
        left.join(", ")
    );
    assert!(held >= reads.len() / 2, "most of the turn is held");
}
