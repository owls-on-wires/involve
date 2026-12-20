//! The invariant tester (rung AI.10, 1.24.0's item 9): random valid scenes
//! from the format's grammar, run, and held to invariants that need no known
//! answer.  A gate step independent of the ladder: the ladder's cases are
//! closed forms a person derived, these are scenes nobody looked at, and the
//! invariants are what any run of the model must keep.
//!
//! The scenes are `involve_testkit::scenegen`'s: splitmix64 from [`SEED`],
//! [`SCENES`] of them, each a pure function of its own seed (printed, and the
//! name of its exhibit's folder), each checked with `Scene::validate` before
//! it runs (a scene the generator makes that the reader refuses is the
//! generator's fault, and fails here by name).  Each is run four times: at
//! its step h, at h / 2 and at h / 4, and at h with a load of
//! [`PERTURB_SHARE`] times `newton_tol` on one moving body of each module,
//! where it has a lever on the body's coordinate (`scenegen::Perturb`); a
//! scene one of whose first three runs spent more than [`HALVED_MAX`] of its
//! time at halved steps is also run at h / 8 ([`refinement`]).  The
//! invariants:
//!
//! 1. **The energy balance** (`docs/model.md`, "The energy balance"): the
//!    record closes (`balance` is `in` less the change of kinetic plus
//!    elastic less the losses, to the rounding), the balance is never below
//!    minus the floor (backward Euler makes no energy), and its part that
//!    does not move with the step, R, extrapolated from h, h/2 and h/4
//!    through its first and second orders ([`energy`] says why three), is
//!    within the ladder walk's bound with no named jump: `RHO` |B(h)| (or a
//!    lightly damped cord's larger share, [`share`], and the halved steps'
//!    term) plus
//!    the runs' floors ([`floor`]: `newton_tol` times the travel, the steps'
//!    rounding, the strain rounding, gravity's work rounding, the held
//!    contacts' creep, each as `ladders.rs`'s `scale_and_floor` derives it).
//! 2. **A closed cord's rest length and material coordinate**: at every
//!    frame its segments' rest lengths sum to the first frame's L, and each
//!    segment's rest length is the next node's `s` less its own, round the
//!    circle (`docs/model.md`, "Cords", "The circle of `s`"), to the
//!    rounding of a sum of `s` values.
//! 3. **Every loss term shrinking under step refinement**: each loss the
//!    record books (`node`, `damp`, `slide`, each coupling's
//!    `coupling_loss`) and the balance itself at the run's end: its change
//!    from h / 2 to h / 4 no larger than from h to h / 2, to the three runs'
//!    floors and a located onset's lag ([`losses`]).  A loss that converges
//!    with the step shrinks; one that carries a step-dependent jump (a catch
//!    booked as its impulse, 1.21.1's #9) does not.
//! 4. **Events consistent with the gaps, within `newton_tol`**: at every
//!    frame a contact pushing has its gap within the row's reach (`newton_tol`
//!    h^2 over the lighter body's mass, the distance a solve at the
//!    tolerance leaves) of closed, plus `solver.gap_hold`; an open one is not
//!    past by more than that; every `contact_close` is at a frame pushing,
//!    its `gap` the frame's and within the reach; every `contact_open` at a
//!    gap not past it; every `contact_past` at a gap below minus
//!    `solver.stop_past`, and a gap below it has its event; each contact's
//!    events alternate, close first.
//! 5. **No exact-zero threshold on a solver quantity** (metamorphic): the
//!    perturbed run's events (time, kind, where and the element they name)
//!    are the unperturbed run's, and its frames are not (a load that moves
//!    nothing checks nothing).
//!
//! A scene that fails is written whole as an exhibit under
//! `out/invariants/<seed>/` (its four scenes and what failed, the numbers
//! beside each), and fails the test unless its seed is on [`ALLOWLIST`],
//! which names the issue the owner's delegate filed for it (the owner's
//! ruling Q4 (b) of 1.24.0): the list is printed and counted, a listed seed
//! that passes fails the test until it leaves the list, and a release with
//! a non-empty list names it in its CHANGELOG section.
//!
//! The full tier only (`cargo test --all --features reference`), its solver
//! steps under `tests/budgets.toml`'s `[steps.invariants]` (a count: no test
//! here reads the clock but to print the wall time).  The seed, the count
//! and the steps go to stderr past libtest's capture and to
//! `out/invariants/<seed>/summary.txt`; `INVOLVE_INVARIANTS_SEED` and
//! `INVOLVE_INVARIANTS_SCENES` run a probe on another seed or count.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]
#![allow(
    clippy::cast_precision_loss,
    reason = "a test's counts and indices, well inside f64's exact range"
)]
#![allow(
    clippy::many_single_char_names,
    reason = "the derivations' quantities, named as in their formulas (h, n, g, k, f)"
)]
#![allow(
    clippy::neg_cmp_op_on_partial_ord,
    reason = "a bound written `!(x <= bound)` fails a NaN too, as a check must"
)]

mod common;

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use common::{Run, arr, num, path, read_run, st};
use involve_geom::consts::{GAP_HOLD, NEWTON_TOL, STOP_PAST};
use involve_scene::json::Json;
use involve_testkit::scenegen::{self, Generated, Perturb, STEP, Variant};

const BIN: &str = env!("CARGO_BIN_EXE_involve");

/// The run's seed: the scenes are splitmix64's from it (the date the tester
/// landed, 2026-12-14).  The record quotes it with [`SCENES`].
const SEED: u64 = 20_261_214;

/// How many scenes a run draws.
const SCENES: u64 = 500;

/// The metamorphic load's size, as a share of `newton_tol` (N): half the
/// force the solve resolves, so no event may move for it.
const PERTURB_SHARE: f64 = 0.5;

/// The ladder walk's second-order share (`ladders.rs`'s `RHO`, from its
/// `ORDER_BAND` 0.2: 0.2 / (2 (1 - 0.2))): what a first-order method's loss
/// leaves in R = 2 B(h/2) - B(h).
const RHO: f64 = 0.2 / (2.0 * (1.0 - 0.2));

/// The ladder walk's rounding count (`ladders.rs`'s `FLOOR_ULPS`): ulps of
/// the energy scale a step's arithmetic may leave.
const FLOOR_ULPS: f64 = 16.0;

/// The seeds that fail at landing, each with the issue the owner's delegate
/// filed for it (the owner's ruling Q4 (b)): skipped, counted and printed.
/// Empty at rung AI.10: every scene of [`SEED`]'s [`SCENES`] held.
const ALLOWLIST: &[(u64, &str)] = &[];

/// Every generated point lies within this distance of the origin (m): the
/// modules' lines are at most `MAX_MODULES` `SPACING` along y, each a few
/// centimetres across.  The springs' length rounding's scale.
const REACH_OF_POINTS: f64 = 1.0;

/// The four runs of a scene, by their folder names.
const RUNS: [(&str, Variant); 4] = [
    ("h", Variant::Base),
    ("h2", Variant::Refined(2)),
    ("h4", Variant::Refined(4)),
    ("perturbed", Variant::Perturbed(PERTURB_SHARE * NEWTON_TOL)),
];

/// What one scene's run gave: the run read back with its trajectory's body
/// positions, or the binary's refusal.
struct Done {
    run: Run,
    /// trajectory.npz's `X`, F x bodies x 3, flattened.
    x: Vec<f64>,
    /// The steps the regularized fallback solved (summary.md's `N steps
    /// solved with friction regularized`, `docs/outputs.md`; 0 without it).
    soft: usize,
}

/// Runs `scene` into `out` (`--no-check`: the generated guides have no
/// mesh, as the ladder's contact cases; `--no-pack`, read back loose).
fn run_one(scene: &Path, out: &Path) -> Result<(), String> {
    let o = Command::new(BIN)
        .env("INVOLVE_NO_BROWSER", "1")
        .arg("run")
        .arg(scene)
        .arg("--out")
        .arg(out)
        .args(["--no-pack", "--quiet", "--no-check"])
        .output()
        .expect("the binary runs");
    if !o.status.success() {
        return Err(format!(
            "involve run exit {:?}: {}",
            o.status.code(),
            String::from_utf8_lossy(&o.stderr).trim()
        ));
    }
    Ok(())
}

/// What `run_one` wrote for `scene` into `out`, read back.
fn read_one(scene: &Path, out: &Path) -> Done {
    let run = read_run(scene, out, 0.0);
    let mut z = involve_viewer::npz::Npz::open(&out.join("trajectory.npz")).unwrap();
    let x = z.array("X").unwrap().to_f64().unwrap();
    let summary = std::fs::read_to_string(out.join("summary.md")).unwrap();
    let soft = summary
        .lines()
        .find(|l| l.contains("steps solved with friction regularized"))
        .and_then(|l| {
            l.trim_start_matches(['-', ' '])
                .split(' ')
                .next()
                .and_then(|w| w.parse().ok())
        })
        .unwrap_or(0);
    Done { run, x, soft }
}

/// Scene `g`'s `variant` as version 19 writes it (rung AN.6): the generator
/// writes the old layout (version 16), which `involve run` refuses, so the
/// text is read by the library's legacy reader and written by
/// `Scene::to_json`, which drops nothing but the particle solver's fields (a
/// stay is kept, so the cords are the generator's, index for index; its
/// scenes have no mesh, so no path moves).  `scenegen` should write version
/// 19 itself.
fn scene_text(g: &Generated, variant: Variant) -> String {
    involve_scene::Scene::parse(&g.json(variant), None)
        .unwrap_or_else(|e| {
            panic!(
                "the generator wrote an unreadable scene (seed {}): {e}\n{}",
                g.seed,
                g.json(variant)
            )
        })
        .to_json()
}

/// Writes scene `g`'s four variants under `dir` (`dir/<run>/scene.json`),
/// each checked with `Scene::validate`: a refusal is the generator's fault
/// (the notes' D1), never a scene's, and fails at once.
fn write_four(g: &Generated, dir: &Path) {
    for (name, variant) in RUNS {
        let d = dir.join(name);
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("scene.json");
        std::fs::write(&p, scene_text(g, variant)).unwrap();
        if let Err(e) = involve_scene::Scene::load_valid(&p) {
            panic!(
                "the generator wrote an invalid scene (seed {}, {name}): {e}\n{}",
                g.seed,
                g.json(variant)
            );
        }
    }
}

/// Runs the four variants [`write_four`] wrote under `dir`: each one's
/// refusal or failure, none when all four ran.
fn run_four(dir: &Path) -> Vec<String> {
    RUNS.iter()
        .filter_map(|(name, _)| {
            let sub = dir.join(name);
            run_one(&sub.join("scene.json"), &sub.join("out"))
                .err()
                .map(|e| format!("{name}: {e}"))
        })
        .collect()
}

/// The four runs under `dir`, read back.
fn read_four(dir: &Path) -> Vec<Done> {
    RUNS.iter()
        .map(|(name, _)| {
            let sub = dir.join(name);
            read_one(&sub.join("scene.json"), &sub.join("out"))
        })
        .collect()
}

/// The steps of a loss's rate its comparison allows a located onset
/// ([`losses`]): the lags of h and h / 2 differ by up to h, of h / 2 and
/// h / 4 by up to h / 2, so h + h / 2.
const ONSET_LAG: f64 = 1.0 + 0.5;

/// The share a cord's damping `tau` passes `RHO` below, as a share of the
/// step: 1 / z where z^2 / ((2 + z)(4 + z)) = `RHO` = 1/8, i.e.
/// 7 z^2 - 6 z - 8 = 0 ([`share`]), so 7 / (3 + 65^(1/2)).
fn tau_crossing() -> f64 {
    7.0 / (3.0 + 65f64.sqrt())
}

/// The refinement's fourth step, h / 8: run only for a scene one of whose
/// runs at h, h / 2 and h / 4 halved a step ([`refinement`]).
const FINER: (&str, Variant) = ("h8", Variant::Refined(8));

/// The share of a run's time its halved steps took, at most: each halving
/// re-solves at most one of its steps, so the halved time is at most the
/// halvings times its step, over its duration.
fn halved_share(d: &Done) -> f64 {
    let t_end = d.run.t[d.run.t.len() - 1];
    if t_end > 0.0 {
        d.run.halvings as f64 * step(&d.run) / t_end
    } else {
        0.0
    }
}

/// The largest halved share ([`halved_share`]) a run of the refinement may
/// have: `RHO` / 4, where its term in the energy bound,
/// (s(h) / 3 + s(h/2) + 2 s(h/4) / 3) |B(h)| at most 2 s |B(h)| ([`energy`]),
/// is half the walk's own share `RHO`.
const HALVED_MAX: f64 = RHO / 4.0;

/// The three runs the refinement invariants (1's extrapolation, 3) read,
/// as indices into `done`: h, h / 2 and h / 4, or h / 2, h / 4 and h / 8
/// when one of the first three spent more than [`HALVED_MAX`] of its time
/// at halved steps; `Err` when the finer three do as well.
///
/// Why (seed 1's scene 10046329060777484927, a press, a hang and a belt,
/// 2026-12-14): its run at h halved every step from t = 0.066 s on (516
/// halved, the step at h not converging while the belt slips; its runs at
/// h / 2 and h / 4 halved none), so from there it ran at h / 2: the
/// balance's change from h to h / 2 stopped at 2.925e-5 J while the change
/// from h / 2 to h / 4 grew on (to 4.56e-5 J at the end), and the energy's
/// R and the node and balance losses read the frozen change as a
/// refinement that did not converge.  The extrapolation's weights and the
/// losses' comparison hold for runs each at its nominal step; a run that
/// halved was at half of it for a part nobody records frame by frame
/// (summary.md's count is the run's), which shortens its first-order part
/// there by up to half, so up to its halved share s of it.  A few halvings
/// (a press's first steps, 8 at each step, s 0.4 % at h) enter the bounds
/// as that term; a share past [`HALVED_MAX`] moves the refinement a halving
/// finer (that scene's s at h is 0.44; at h / 8 it halves none).
fn refinement(g: &Generated, dir: &Path, done: &mut Vec<Done>) -> Result<[usize; 3], String> {
    let over =
        |done: &[Done], tri: [usize; 3]| tri.iter().any(|&i| halved_share(&done[i]) > HALVED_MAX);
    if !over(done, [0, 1, 2]) {
        return Ok([0, 1, 2]);
    }
    let sub = dir.join(FINER.0);
    std::fs::create_dir_all(&sub).unwrap();
    let p = sub.join("scene.json");
    std::fs::write(&p, scene_text(g, FINER.1)).unwrap();
    if let Err(e) = involve_scene::Scene::load_valid(&p) {
        panic!(
            "the generator wrote an invalid scene (seed {}, {}): {e}",
            g.seed, FINER.0
        );
    }
    run_one(&p, &sub.join("out")).map_err(|e| format!("{}: {e}", FINER.0))?;
    done.push(read_one(&p, &sub.join("out")));
    let tri = [1, 2, done.len() - 1];
    if over(done, tri) {
        return Err(format!(
            "refinement: the runs at h, h/2 and h/4 spent {:?} of their time at halved steps, and \
             at h/2, h/4 and h/8 {:?}, past {HALVED_MAX} each: no three runs at their own steps \
             to read the refinement on",
            [0, 1, 2].map(|i| halved_share(&done[i])),
            tri.map(|i| halved_share(&done[i]))
        ));
    }
    Ok(tri)
}

/// The share of |B(h)| the three-run extrapolation may leave of the
/// balance's step-dependent part: the ladder walk's `RHO`, or more where a
/// cord's own damping is light beside the method's.
///
/// The term (seed 2's scene 16971083396956400870, a weight on a cord of
/// `damping` 5.40e-5 s, R/bound 1.0005 under `RHO` alone).  Backward Euler
/// takes a mode's energy at a damping ratio of w h / 2 (`docs/model.md`,
/// "The energy balance"; `the_steps_own_damping_is_backward_eulers_rate`),
/// and a cord's material damping tau (tension EA (strain + tau strain
/// rate)) at w tau / 2: of the energy the mode loses, the method books the
/// share z / (1 + z) in the balance, z = h / tau, whatever w is.  That is
/// rational in h, not a polynomial: B = E z / (1 + z) at h, E z / (2 + z) at
/// h / 2, E z / (4 + z) at h / 4, and R = (8 B(h/4) - 6 B(h/2) + B(h)) / 3
/// = E z^3 / ((1 + z)(2 + z)(4 + z)) (the numerator's z and z^2 terms
/// cancel: 8 (2 + z)(1 + z) - 6 (4 + z)(1 + z) + (4 + z)(2 + z) = 3 z^2), so
/// R / B(h) = z^2 / ((2 + z)(4 + z)), which passes `RHO` = 1/8 at
/// 7 z^2 - 6 z - 8 = 0, z = (3 + 65^(1/2)) / 7, about 1.58: a cord damped
/// less than about 0.63 h.  The mode's energy decays only in part when
/// w^2 (h + tau) T is not large, B = E h / (h + tau) (1 - exp(-w^2 (h + tau)
/// T)); swept over w^2 tau T from 1e-6 to 1e6 (the notes), the share's
/// largest is its fully decayed limit above.  An undamped cord (tau 0) has
/// z infinite and the share 1: its whole loss is the method's.  The cords
/// counted are those that carry a moving body (the stand-in `tie` between
/// two fixed bodies has no mode).  A spring's mode needs no term: the
/// generator's springs have w^2 = k / m at most 1e4 s^-2 (1000 N/m on the
/// press's 0.1 kg block), so its undamped exponent w^2 h T is at most 0.3,
/// where the three-run R leaves under a hundredth of B (the exponential's
/// third order, x^3 / 48 of x).
fn share(d: &Done) -> f64 {
    let sc = &d.run.scene;
    let h = step(&d.run);
    let moving = |name: &str| {
        body(sc, name)
            .and_then(|b| b.get("kind"))
            .and_then(Json::as_str)
            .is_some_and(|k| k != "fixed")
    };
    let z = list(sc, &["tendons", "cables"])
        .iter()
        .filter(|c| list(c, &["nodes"]).iter().any(|n| moving(st(n, "body"))))
        .map(|c| {
            let tau = c.get("damping").map_or(0.0, num);
            if tau > 0.0 { h / tau } else { f64::INFINITY }
        })
        .fold(0.0_f64, f64::max);
    let g = if z.is_finite() {
        z * z / ((2.0 + z) * (4.0 + z))
    } else {
        1.0
    };
    RHO.max(g)
}

/// The energy record's column `key`.
fn ecol(run: &Run, key: &str) -> Vec<f64> {
    run.a("energy").col(run.idx("energy", key))
}

/// The run's step (s), from its metadata.
fn step(run: &Run) -> f64 {
    num(path(&run.meta, &["step"]))
}

/// A body of the scene by name.
fn body<'a>(scene: &'a Json, name: &str) -> Option<&'a Json> {
    arr(path(scene, &["bodies"]))
        .iter()
        .find(|b| st(b, "name") == name)
}

/// A body's mass (kg; 0 for a fixed body, which gives none).
fn mass(scene: &Json, name: &str) -> f64 {
    body(scene, name)
        .and_then(|b| b.get("mass"))
        .map_or(0.0, num)
}

/// The inverse mass along a contact's normal of one of its bodies: a slide's
/// 1 / m, a fixed body's 0 (the generator puts contacts on slides and fixed
/// bodies only).
fn inverse_mass(scene: &Json, name: &str) -> f64 {
    let m = mass(scene, name);
    if m > 0.0 { 1.0 / m } else { 0.0 }
}

/// A list of the scene's at `keys`, empty where it is not given.  The keys
/// name the old layout (`tendons.cables`, `scenario.contacts`); on a scene
/// of version 19 (rung AN.6: the runs' scenes, [`scene_text`]) `path` finds
/// the list where version 19 holds it, an absent list section empty.
fn list<'a>(scene: &'a Json, keys: &[&str]) -> &'a [Json] {
    if involve_scene::migrate::is_current(scene) {
        return arr(path(scene, keys));
    }
    let mut v = scene;
    for k in keys {
        match v.get(k) {
            Some(x) => v = x,
            None => return &[],
        }
    }
    match v {
        Json::Array(a) => a,
        _ => &[],
    }
}

/// The steps the run took up to each frame, spread over its frames as
/// `ladders.rs`'s `scale_and_floor` spreads them (steps x t / `t_end`).
fn steps_at(run: &Run, i: usize) -> f64 {
    let t_end = run.t[run.t.len() - 1];
    if t_end > 0.0 {
        run.steps as f64 * run.t[i] / t_end
    } else {
        0.0
    }
}

/// The run's energy scale S and floor F at each frame, as `ladders.rs`'s
/// `scale_and_floor` and `weight_rounding` derive them for the generator's
/// productions (slides, hinges, fixed bodies; springs given a rest length;
/// contacts between slides and fixed bodies): S the largest of |in|, start,
/// kinetic + elastic and the losses so far; F = `newton_tol` times the
/// travel so far + `FLOOR_ULPS` eps n S + the strain rounding (the cords'
/// EA |e| L and the springs' k |x| times their lengths' scale, `FLOOR_ULPS` /
/// 4 eps of it) + gravity's work rounding (eps m g |X| a body a step) + the
/// held contacts' creep (their push times `newton_tol` h^2 / m a step).
fn floor(d: &Done) -> (Vec<f64>, Vec<f64>) {
    let run = &d.run;
    let sc = &run.scene;
    let n = run.t.len();
    let tol = NEWTON_TOL;
    let h = step(run);
    let cables = list(sc, &["tendons", "cables"]);
    let ea: Vec<f64> = run
        .names("segments")
        .iter()
        .map(|s| {
            let cable = s.rsplit_once(':').map_or(s.as_str(), |(c, _)| c);
            cables
                .iter()
                .find(|c| st(c, "name") == cable)
                .map_or(0.0, |c| num(path(c, &["EA"])))
        })
        .collect();
    let (len, rest) = (run.a("length"), run.a("rest"));
    let springs = list(sc, &["tendons", "springs"]);
    let spring_len = run.arrays.get("spring_length");
    let strain = |i: usize| -> f64 {
        let cords: f64 = (0..ea.len())
            .map(|j| {
                let (l, l0) = (len.at(i, j), rest.at(i, j));
                ea[j] * (l / l0 - 1.0).abs() * l.max(l0)
            })
            .sum();
        let sps: f64 = springs
            .iter()
            .enumerate()
            .map(|(j, sp)| {
                let l0 = num(path(sp, &["rest_length"]));
                let l = spring_len.map_or(l0, |m| m.at(i, j));
                num(path(sp, &["stiffness"])) * (l - l0).abs() * (l + l0 + 2.0 * REACH_OF_POINTS)
            })
            .sum();
        (cords + sps) * FLOOR_ULPS / 4.0 * f64::EPSILON
    };
    let at_start = strain(0);
    let bodies = list(sc, &["bodies"]);
    let g = scenegen::GRAVITY;
    let contacts = list(sc, &["scenario", "contacts"]);
    let normal = run.arrays.get("contact_normal");
    let [inn, kin, el, start, nd, dp, sl] =
        ["in", "kinetic", "elastic", "start", "node", "damp", "slide"].map(|k| ecol(run, k));
    let (mut s, mut p, mut weight, mut creep) = (0.0_f64, 0.0_f64, 0.0_f64, 0.0_f64);
    let (mut out_s, mut out_f) = (Vec::with_capacity(n), Vec::with_capacity(n));
    for i in 0..n {
        s = s
            .max(inn[i].abs())
            .max(start[i])
            .max(kin[i] + el[i])
            .max(nd[i] + dp[i] + sl[i]);
        if i > 0 {
            for name in ["q", "slide", "length"] {
                if let Some(m) = run.arrays.get(name) {
                    for j in 0..m.cols {
                        p += (m.at(i, j) - m.at(i - 1, j)).abs();
                    }
                }
            }
            let frame_steps = steps_at(run, i) - steps_at(run, i - 1);
            let w: f64 = bodies
                .iter()
                .enumerate()
                .map(|(b, body)| {
                    let k = 3 * (i * bodies.len() + b);
                    let x = (d.x[k].powi(2) + d.x[k + 1].powi(2) + d.x[k + 2].powi(2)).sqrt();
                    body.get("mass").map_or(0.0, num) * g * x
                })
                .sum();
            weight += f64::EPSILON * frame_steps * w;
            if let Some(nm) = normal {
                for (k, ct) in contacts.iter().enumerate() {
                    let reach =
                        inverse_mass(sc, st(ct, "body_a")).max(inverse_mass(sc, st(ct, "body_b")));
                    creep += nm.at(i, k).abs() * tol * h * h * reach * frame_steps;
                }
            }
        }
        out_s.push(s);
        out_f.push(
            tol * p
                + FLOOR_ULPS * f64::EPSILON * steps_at(run, i) * s
                + strain(i)
                + at_start
                + weight
                + creep,
        );
    }
    (out_s, out_f)
}

/// Invariant 1: the record closes, the balance is never below minus the
/// floor, and its step-free part R, extrapolated from the three runs, is
/// within the walk's share of B(h) ([`share`]: `RHO`, or a lightly damped
/// cord's), the halved steps' term ([`refinement`]) and the floors.  `runs` are three runs at h', h' / 2 and h' / 4
/// ([`refinement`]; h' is h but for a scene whose runs halved).  Returns
/// the worst share of the bound and the faults.
///
/// The extrapolation.  The ladder walk reads R = 2 B(h/2) - B(h), which is
/// the step-free part where the balance is first order, B = C h + R, and
/// carries -D h^2 / 2 of a second-order part D h^2.  A generated scene
/// whose load meets a stuck friction row at t = 0 books such a part at its
/// first step (the notes' D2, seed 10987258444295522501: the first frame's
/// excess over the following frames' rate 4.2e-8, 1.07e-8 and 2.8e-9 J at
/// h, h/2 and h/4, a factor 4 a halving), which is as large as the first
/// order part there (x = D h / C about 2, the walk's `ORDER_BAND` 0.2), so
/// the two-run R read a vanishing loss as step-free.  With three runs both
/// orders go: B = C h + D h^2 + R at h, h/2 and h/4 gives
/// R = (8 B(h/4) - 6 B(h/2) + B(h)) / 3, exactly, and a third-order part
/// E h^3 leaves (8 / 64 - 6 / 8 + 1) / 3 = 1/8 of it.  The floors enter with
/// the same weights' sizes, (8 F(h/4) + 6 F(h/2) + F(h)) / 3.  A loss that
/// does not vanish with the step (an unbooked catch, energy made) is R
/// itself in both forms.
fn energy(runs: [&Done; 3]) -> (f64, Vec<String>) {
    let mut faults = Vec::new();
    let rho = share(runs[0]);
    // the halved steps' term ([`refinement`]): each run's first-order part
    // short by up to its halved share s, weighted as the extrapolation
    // weighs the runs (1/3, 6/3 of a half, 8/3 of a quarter of B(h))
    let halved =
        halved_share(runs[0]) / 3.0 + halved_share(runs[1]) + 2.0 * halved_share(runs[2]) / 3.0;
    let (sa, fa) = floor(runs[0]);
    let (_, fb) = floor(runs[1]);
    let (_, fc) = floor(runs[2]);
    for (d, f, label) in [
        (runs[0], &fa, "h'"),
        (runs[1], &fb, "h'/2"),
        (runs[2], &fc, "h'/4"),
    ] {
        let r = &d.run;
        let [inn, kin, el, start, nd, dp, sl, bal] = [
            "in", "kinetic", "elastic", "start", "node", "damp", "slide", "balance",
        ]
        .map(|k| ecol(r, k));
        for i in 0..r.t.len() {
            let closes = inn[i] - (kin[i] + el[i] - start[i]) - (nd[i] + dp[i] + sl[i]);
            let scale = inn[i].abs() + kin[i] + el[i] + start[i] + nd[i] + dp[i] + sl[i].abs();
            if (closes - bal[i]).abs() > FLOOR_ULPS * f64::EPSILON * scale {
                faults.push(format!(
                    "energy: at {label} t = {} s the record does not close: balance {:e}, \
                     in - change - losses {closes:e}",
                    r.t[i], bal[i]
                ));
                break;
            }
            if bal[i] < -f[i] {
                faults.push(format!(
                    "energy: at {label} t = {} s the balance {:e} J is below minus the floor {:e} J \
                     (energy made)",
                    r.t[i], bal[i], f[i]
                ));
                break;
            }
        }
    }
    let [ba, bb, bc] = runs.map(|d| ecol(&d.run, "balance"));
    let n = ba.len().min(bb.len()).min(bc.len());
    let mut worst = 0.0_f64;
    for i in 0..n {
        let r = (8.0 * bc[i] - 6.0 * bb[i] + ba[i]) / 3.0;
        let rhs = (rho + halved) * ba[i].abs() + (8.0 * fc[i] + 6.0 * fb[i] + fa[i]) / 3.0;
        let share = if r == 0.0 { 0.0 } else { r.abs() / rhs };
        if share > worst || share.is_nan() {
            worst = share;
        }
        if !(share <= 1.0) {
            faults.push(format!(
                "energy: at t = {} s the balance's step-free part R = (8 B(h'/4) - 6 B(h'/2) + \
                 B(h')) / 3 = {r:e} J is outside its bound {rhs:e} J (h' {} s; B(h') {:e}, B(h'/2) \
                 {:e}, B(h'/4) {:e}, scale {:e}, share {rho})",
                runs[0].run.t[i],
                step(&runs[0].run),
                ba[i],
                bb[i],
                bc[i],
                sa[i]
            ));
            break;
        }
    }
    (worst, faults)
}

/// Invariant 2: each closed cord's rest length and material coordinate at
/// every frame.  Returns the closed cords' count and the faults.
fn closed_cords(d: &Done) -> (usize, Vec<String>) {
    let run = &d.run;
    let Some(Json::Array(closed)) = run.meta.get("closed") else {
        return (0, Vec::new());
    };
    let (segments, inner) = (run.names("segments"), run.names("inner_nodes"));
    let (rest, s) = (run.a("rest"), run.a("s"));
    let mut faults = Vec::new();
    for c in closed {
        let name = c.as_str().unwrap();
        let cols = |names: &[String]| -> Vec<usize> {
            names
                .iter()
                .enumerate()
                .filter(|(_, x)| x.rsplit_once(':').is_some_and(|(cord, _)| cord == name))
                .map(|(j, _)| j)
                .collect()
        };
        let (seg, nodes) = (cols(&segments), cols(&inner));
        assert_eq!(
            seg.len(),
            nodes.len(),
            "{name}: a closed cord's segments and nodes"
        );
        let total0: f64 = seg.iter().map(|&j| rest.at(0, j)).sum();
        // a sum of len(seg) rest lengths, each a difference of two `s`
        // values of the circle's size: FLOOR_ULPS ulps of L each
        let tol = FLOOR_ULPS * f64::EPSILON * total0 * seg.len() as f64;
        for i in 0..run.t.len() {
            let total: f64 = seg.iter().map(|&j| rest.at(i, j)).sum();
            if (total - total0).abs() > tol {
                faults.push(format!(
                    "closed cord {name}: at t = {} s its rest length is {total:e} m, \
                     {total0:e} m at the lay (off by {:e}, the bound {tol:e})",
                    run.t[i],
                    total - total0
                ));
                break;
            }
            let mut bad = None;
            for k in 0..seg.len() {
                let (s0, s1) = (s.at(i, nodes[k]), s.at(i, nodes[(k + 1) % seg.len()]));
                let along = (s1 - s0).rem_euclid(total0);
                let r = rest.at(i, seg[k]);
                if (along - r).abs() > tol {
                    bad = Some((k, along, r));
                    break;
                }
            }
            if let Some((k, along, r)) = bad {
                faults.push(format!(
                    "closed cord {name}: at t = {} s segment {k}'s rest length {r:e} m is not \
                     its nodes' s apart, {along:e} m (the bound {tol:e})",
                    run.t[i]
                ));
                break;
            }
        }
    }
    (closed.len(), faults)
}

/// Invariant 3: each loss term's change from h / 2 to h / 4 no larger than
/// from h to h / 2, each measured as its largest over the run's frames (the
/// three runs' frames are at the same times), to the three runs' floors.
/// Returns each term's (name, d1, d2, the floors) and the faults.
///
/// Why the largest over the frames, not the run's end (the notes' D2, seeds
/// 4431876771779618868 and 9649507119016120294 of a 500-scene probe): a
/// block that slides and sticks converges first order while it slides (the
/// slide loss's change halves, 0.502 a halving), and the stick's place
/// fixes the loss from then on, its first-order part cancelled to a few
/// parts in 1e4 of the loss by where the spring holds it; what is left at
/// the end is the stick's own quantization at the step, the same size at
/// h / 2 as at h (1.63 times it there).  The end is one point of the loss's
/// history; the largest change over the run is the history's.
///
/// The onset's lag (seed 1's scene 14081734840272072245, a belt that slips
/// from 0.088 s on: the node loss's change at the end 1.90e-6 J from h to
/// h / 2 and 2.63e-6 J from h / 2 to h / 4; at h / 8 and h / 16, 0.69e-6 and
/// 0.50e-6 J, converging).  A loss that starts at a threshold the step
/// locates at its end (a capstan's slip, `route_slip`; a joint's or a
/// contact's stick released) starts a lag in [0, h) late, so its history
/// at h is shifted by that lag, and its value at a frame by the lag times
/// its rate there: the belt's changes are 14 and 19 microseconds of its
/// 0.136 W at the end.  The lags of h and h / 2 differ by -h / 2 to h, of
/// h / 2 and h / 4 by -h / 4 to h / 2, so the later change can exceed the
/// earlier by the rate P times h + h / 2 with the regular part shrinking:
/// the comparison at a frame allows 1.5 h' P, P the coarsest run's largest
/// rate of the term up to that frame (the coarsest run's, so a defect
/// written into the finer runs is not allowed for by its own rate).
fn losses(runs: [&Done; 3]) -> (Vec<LossRow>, Vec<String>) {
    let ends: Vec<f64> = runs.iter().map(|d| *floor(d).1.last().unwrap()).collect();
    let allowance: f64 = ends.iter().sum();
    let mut terms: Vec<(String, [Vec<f64>; 3])> = ["node", "damp", "slide", "balance"]
        .iter()
        .map(|k| ((*k).to_string(), runs.map(|d| ecol(&d.run, k))))
        .collect();
    if runs[0].run.arrays.contains_key("coupling_loss") {
        for (j, c) in runs[0].run.names("couplings").iter().enumerate() {
            terms.push((
                format!("coupling_loss {c}"),
                runs.map(|d| d.run.a("coupling_loss").col(j)),
            ));
        }
    }
    let mut table = Vec::new();
    let mut faults = Vec::new();
    let (t, h) = (&runs[0].run.t, step(&runs[0].run));
    for (name, [l1, l2, l4]) in terms {
        let n = l1.len().min(l2.len()).min(l4.len());
        // the largest change of each refinement over the frames, and where
        let most = |a: &[f64], b: &[f64]| {
            (0..n).fold((0.0_f64, 0), |(m, at), i| {
                let d = (a[i] - b[i]).abs();
                if d > m { (d, i) } else { (m, at) }
            })
        };
        let ((d1, i1), (d2, i2)) = (most(&l1, &l2), most(&l2, &l4));
        // the onset's lag at each frame: 1.5 h' times the largest rate so far
        let mut rate = 0.0_f64;
        let lag: Vec<f64> = (0..n)
            .map(|i| {
                if i > 0 {
                    let dt = t[i] - t[i - 1];
                    rate = rate.max((l1[i] - l1[i - 1]).abs() / dt);
                }
                ONSET_LAG * h * rate
            })
            .collect();
        // the halved steps' term ([`refinement`]): each run's first-order
        // part, at most 2 d1 at h' (it halves a halving), short by its share
        let halved = 2.0 * d1 * runs.iter().map(|d| halved_share(d)).sum::<f64>();
        let over = (0..n).find(|&i| !((l2[i] - l4[i]).abs() - lag[i] <= d1 + allowance + halved));
        if let Some(i) = over {
            faults.push(format!(
                "loss {name}: its change under refinement grows: at most {d1:e} J from h' to h'/2 \
                 (t = {} s: {:e}, {:e}), {:e} J from h'/2 to h'/4 at t = {} s ({:e}, {:e}; its \
                 largest {d2:e} J at {} s), past the onset's lag {:e} J (h' {h} s); the floors \
                 {allowance:e} J",
                t[i1],
                l1[i1],
                l2[i1],
                (l2[i] - l4[i]).abs(),
                t[i],
                l2[i],
                l4[i],
                t[i2],
                lag[i]
            ));
        }
        table.push((name, d1, d2, allowance));
    }
    (table, faults)
}

/// The frame of an event's time (its six decimals) at the run's rate.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a frame index, rounded and held non-negative above"
)]
fn frame_of(run: &Run, t: f64) -> usize {
    let rate = num(path(&run.scene, &["scenario", "output_rate"]));
    let i = (t * rate).round();
    assert!(i >= 0.0, "an event before the run: {t}");
    (i as usize).min(run.t.len() - 1)
}

/// Invariant 4: the contacts' events against their gaps and pushes.
/// Returns the contacts' events checked and the faults.
fn events_and_gaps(d: &Done) -> (usize, Vec<String>) {
    let run = &d.run;
    let sc = &run.scene;
    let contacts = list(sc, &["scenario", "contacts"]);
    if contacts.is_empty() {
        return (0, Vec::new());
    }
    let (normal, gap) = (run.a("contact_normal"), run.a("contact_gap"));
    let h = step(run);
    let mut faults = Vec::new();
    let mut checked = 0;
    for (k, ct) in contacts.iter().enumerate() {
        let name = st(ct, "name");
        // the distance a solve at newton_tol leaves the row from closed: the
        // tolerance times h^2 over the lighter of its bodies' masses along it
        let reach = NEWTON_TOL
            * h
            * h
            * inverse_mass(sc, st(ct, "body_a")).max(inverse_mass(sc, st(ct, "body_b")))
            + GAP_HOLD;
        for i in 1..run.t.len() {
            let (f, g) = (normal.at(i, k), gap.at(i, k));
            // pushing: above the solver's zero, `newton_tol` on the open
            // branch's row, which is the force itself (docs/model.md, "The
            // events"); a force at or under it is open (the first attempt
            // read 0 here, and failed seed 17281666458309235429's lifted pin
            // at 4.1e-25 N: this check's own exact-zero threshold)
            let pushing = f > NEWTON_TOL;
            if pushing && g > reach {
                faults.push(format!(
                    "contact {name}: at t = {} s it pushes {f:e} N at a gap of {g:e} m, open past \
                     its reach {reach:e} m",
                    run.t[i]
                ));
                break;
            }
            if !pushing && g < -reach {
                faults.push(format!(
                    "contact {name}: at t = {} s it pushes nothing at a gap of {g:e} m, past by \
                     more than its reach {reach:e} m",
                    run.t[i]
                ));
                break;
            }
        }
        let ev: Vec<&common::Event> = run
            .events
            .iter()
            .filter(|e| {
                e.monitor.starts_with("contact_")
                    && e.detail.iter().any(|(a, b)| a == "contact" && b == name)
            })
            .collect();
        let mut last = "contact_open";
        for e in &ev {
            checked += 1;
            let i = frame_of(run, e.t);
            let (f, g) = (normal.at(i, k), gap.at(i, k));
            let said = e.num("gap").unwrap_or(f64::NAN);
            // the event prints the gap to six significant figures
            let printed = (said - g).abs() <= 1e-5 * g.abs() + f64::MIN_POSITIVE;
            let before = last;
            let fault = match e.monitor.as_str() {
                "contact_close" => {
                    let ok = last == "contact_open" && f > NEWTON_TOL && g <= reach && printed;
                    last = "contact_close";
                    !ok
                }
                "contact_open" => {
                    let ok = last == "contact_close" && g >= -reach && printed;
                    last = "contact_open";
                    !ok
                }
                "contact_past" => !(g < -STOP_PAST && printed),
                _ => false,
            };
            if fault {
                faults.push(format!(
                    "contact {name}: its {} at t = {} s (gap {said:e} m) against the frame's gap \
                     {g:e} m and push {f:e} N (reach {reach:e} m, the event before it a {before})",
                    e.monitor, e.t
                ));
            }
        }
        let past = (1..run.t.len()).find(|&i| gap.at(i, k) < -STOP_PAST);
        if let Some(i) = past
            && !ev.iter().any(|e| e.monitor == "contact_past")
        {
            faults.push(format!(
                "contact {name}: its gap {:e} m at t = {} s is past stop_past {STOP_PAST:e} m \
                 with no contact_past",
                gap.at(i, k),
                run.t[i]
            ));
        }
    }
    (checked, faults)
}

/// An event as the metamorphic check compares it: its time, kind, where and
/// the element it names (its values are the run's numbers, which move).
fn key(e: &common::Event) -> String {
    let named: Vec<&str> = e
        .detail
        .iter()
        .filter(|(k, _)| {
            matches!(
                k.as_str(),
                "contact" | "coupling" | "law" | "force_law" | "node" | "segment" | "edge"
            )
        })
        .map(|(_, v)| v.as_str())
        .collect();
    format!(
        "{:.6} {} {}/{} {}",
        e.t,
        e.monitor,
        e.cable.as_deref().unwrap_or(""),
        e.body.as_deref().unwrap_or(""),
        named.join(" ")
    )
}

/// The loads as the messages print them: each body, point and direction.
fn loads(perturb: &[Perturb]) -> String {
    perturb
        .iter()
        .map(|p| format!("{} at {:?} along {:?}", p.body, p.point, p.dir))
        .collect::<Vec<_>>()
        .join("; ")
}

/// Whether two runs of a scene wrote the same frames: every array of
/// tendon.npz and the trajectory's positions equal to the bit.
fn same_frames(a: &Done, p: &Done) -> bool {
    let bits = |x: &[f64], y: &[f64]| {
        x.len() == y.len() && x.iter().zip(y).all(|(u, v)| u.to_bits() == v.to_bits())
    };
    bits(&a.x, &p.x)
        && a.run.arrays.len() == p.run.arrays.len()
        && a.run.arrays.iter().all(|(name, m)| {
            p.run
                .arrays
                .get(name)
                .is_some_and(|q| m.rows == q.rows && m.cols == q.cols && bits(&m.data, &q.data))
        })
}

/// Invariant 5: the perturbed run's events are the run's, and its frames
/// are not (a load that moves nothing perturbs nothing: the verifier's
/// defect 1 of attempt 1, 128 of 500 runs their base runs to the bit).
fn metamorphic(a: &Done, p: &Done, perturb: &[Perturb]) -> Vec<String> {
    let mut faults = Vec::new();
    if same_frames(a, p) {
        faults.push(format!(
            "metamorphic: the loads of {} N ({}) moved nothing: the perturbed run's frames are the \
             run's to the bit, so its events are under no check",
            PERTURB_SHARE * NEWTON_TOL,
            loads(perturb)
        ));
    }
    let (ka, kp): (Vec<String>, Vec<String>) = (
        a.run.events.iter().map(key).collect(),
        p.run.events.iter().map(key).collect(),
    );
    if ka != kp {
        faults.push(format!(
            "metamorphic: the loads of {} N ({}) changed the events:\n      unperturbed {ka:?}\n      \
             perturbed   {kp:?}",
            PERTURB_SHARE * NEWTON_TOL,
            loads(perturb)
        ));
    }
    faults
}

/// The module an event belongs to: the `k` of the `M<k>` prefix the
/// generator gives every body, cord, contact and coupling of module `k`
/// (`None` for the stand-in cord's and the scene's own).
fn module_of(e: &common::Event) -> Option<usize> {
    let mut names = e
        .cable
        .iter()
        .chain(e.body.iter())
        .chain(e.detail.iter().map(|(_, v)| v));
    names.find_map(|x| {
        let rest = x.strip_prefix('M')?;
        let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
        let tail = &rest[digits.len()..];
        (!digits.is_empty() && tail.starts_with(char::is_alphabetic))
            .then(|| digits.parse().ok())
            .flatten()
    })
}

/// A loss term's row: its name, its largest change from h to h/2 and from
/// h/2 to h/4 (J), and the three runs' floors (J).
type LossRow = (String, f64, f64, f64);

/// One scene's verdict.
struct Verdict {
    seed: u64,
    kinds: Vec<&'static str>,
    faults: Vec<String>,
    /// The energy bound's worst share, the closed cords, the contact events
    /// checked, the loss table.
    worst: f64,
    /// The run at h's halved steps and regularized steps.
    halved: usize,
    soft: usize,
    closed: usize,
    events: usize,
    losses: Vec<LossRow>,
    /// The solver steps the four runs took together (summary.md's).
    steps: usize,
    /// The run at h's events of each module, by its production's name
    /// (each under the metamorphic check, its module loaded), and whether
    /// the module's bodies' positions moved under the load.
    module_events: Vec<(&'static str, usize, bool)>,
    /// Whether the perturbed run's frames differ from the run's.
    perturbed_moved: bool,
    /// 1 where the refinement was read one halving finer ([`refinement`]),
    /// else 0.
    refined: usize,
}

/// The four runs of scene `g` in `dir` ([`write_four`] wrote them), and
/// the verdict.
fn check(g: &Generated, dir: &Path) -> Verdict {
    let faults = run_four(dir);
    if !faults.is_empty() {
        return Verdict {
            seed: g.seed,
            kinds: g.kinds(),
            faults,
            worst: f64::NAN,
            halved: 0,
            soft: 0,
            closed: 0,
            events: 0,
            losses: Vec::new(),
            steps: 0,
            module_events: Vec::new(),
            perturbed_moved: false,
            refined: 0,
        };
    }
    let mut done = read_four(dir);
    let tri = refinement(g, dir, &mut done);
    judge(g, &done, tri)
}

/// The five invariants on scene `g`'s four runs, read back (and its run at
/// h / 8 where [`refinement`] ran one): the refinement's on the three runs
/// `tri` names, or its fault.
fn judge(g: &Generated, done: &[Done], tri: Result<[usize; 3], String>) -> Verdict {
    let mut v = Verdict {
        seed: g.seed,
        kinds: g.kinds(),
        faults: Vec::new(),
        worst: f64::NAN,
        halved: 0,
        soft: 0,
        closed: 0,
        events: 0,
        losses: Vec::new(),
        steps: done.iter().map(|d| d.run.steps).sum(),
        refined: tri.as_ref().map_or(0, |t| t[0]),
        module_events: Vec::new(),
        perturbed_moved: !same_frames(&done[0], &done[3]),
    };
    let kinds = g.kinds();
    let (a, p) = (&done[0], &done[3]);
    // a module moved: one of its bodies' joint coordinates or speeds
    // (tendon.npz's `q` and `v`, a column a dof) differs to the bit (a
    // hinge's position is its origin, on its axis, so `X` would not say)
    let dofs = a.run.names("dofs");
    v.module_events = kinds
        .iter()
        .enumerate()
        .map(|(m, k)| {
            let prefix = format!("M{m}");
            let moved = dofs.iter().enumerate().any(|(j, name)| {
                name.strip_prefix(&prefix)
                    .is_some_and(|r| r.starts_with(char::is_alphabetic))
                    && ["q", "v"].iter().any(|arr| {
                        let (x, y) = (a.run.a(arr), p.run.a(arr));
                        (0..x.rows.min(y.rows))
                            .any(|i| x.at(i, j).to_bits() != y.at(i, j).to_bits())
                    })
            });
            (*k, 0, moved)
        })
        .collect();
    for e in &done[0].run.events {
        if let Some(m) = module_of(e)
            && let Some(slot) = v.module_events.get_mut(m)
        {
            slot.1 += 1;
        }
    }
    let ((worst, f1), (table, f3)) = match tri {
        Ok([a, b, c]) => (
            energy([&done[a], &done[b], &done[c]]),
            losses([&done[a], &done[b], &done[c]]),
        ),
        Err(e) => ((f64::NAN, vec![e]), (Vec::new(), Vec::new())),
    };
    let (closed, f2) = closed_cords(&done[0]);
    let (_, f2b) = closed_cords(&done[1]);
    let (events, f4) = events_and_gaps(&done[0]);
    let (_, f4b) = events_and_gaps(&done[3]);
    let f4b: Vec<String> = f4b.into_iter().map(|f| format!("perturbed: {f}")).collect();
    let f5 = metamorphic(&done[0], &done[3], &g.perturb);
    v.worst = worst;
    v.halved = done[0].run.halvings;
    v.soft = done[0].soft;
    v.closed = closed;
    v.events = events;
    v.losses = table;
    for f in [f1, f2, f2b, f3, f4, f4b, f5] {
        v.faults.extend(f);
    }
    v
}

/// `tests/budgets.toml`'s `[steps.invariants]` key `key`: the tester's
/// step budget, a count the test reads and fails over (the owner's
/// direction of 2026-12-12: nothing in a test depends on the clock).
fn budget(key: &str) -> u64 {
    let p = involve_testkit::repo_root().join("tests/budgets.toml");
    let text = std::fs::read_to_string(&p).unwrap();
    let mut inside = false;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            inside = line == "[steps.invariants]";
        } else if inside
            && let Some((k, v)) = line.split_once('=')
            && k.trim() == key
        {
            return v.trim().parse().unwrap();
        }
    }
    panic!("tests/budgets.toml: no [steps.invariants] {key}");
}

/// The steps scene `g`'s four runs take with none halved: its duration over
/// each run's step, `RUNS`' divisors 1, 2, 4 and 1 (the generator's cost).
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a duration of at most 0.3 s over a step of 1e-4 s: a count under 4,000"
)]
fn nominal_steps(g: &Generated) -> u64 {
    RUNS.iter()
        .map(|(_, v)| {
            let d = match v {
                Variant::Refined(d) => f64::from(*d),
                _ => 1.0,
            };
            (g.duration / (STEP / d)).round() as u64
        })
        .sum()
}

/// The run's seed and count: [`SEED`] and [`SCENES`], or a probe's,
/// `INVOLVE_INVARIANTS_SEED` and `INVOLVE_INVARIANTS_SCENES` (CONTRIBUTING.md:
/// how a failure on another seed is reproduced).  A probe says so, and holds
/// no step budget (the budget is [`SEED`]'s [`SCENES`]'), never silently.
fn seed_and_count() -> (u64, u64, bool) {
    let var = |k: &str| {
        std::env::var(k)
            .ok()
            .map(|v| v.parse::<u64>().unwrap_or_else(|e| panic!("{k}={v}: {e}")))
    };
    let (seed, count) = (
        var("INVOLVE_INVARIANTS_SEED"),
        var("INVOLVE_INVARIANTS_SCENES"),
    );
    let probe = seed.is_some() || count.is_some();
    (seed.unwrap_or(SEED), count.unwrap_or(SCENES), probe)
}

/// Writes scene `g`'s exhibit, its four scenes and what failed, under
/// `out/invariants/<seed>/` at the repository's root.
fn exhibit(g: &Generated, v: &Verdict) -> PathBuf {
    let dir = involve_testkit::repo_root()
        .join("out/invariants")
        .join(g.seed.to_string());
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for (name, variant) in RUNS.into_iter().chain([FINER]) {
        std::fs::write(dir.join(format!("{name}.json")), scene_text(g, variant)).unwrap();
    }
    let mut text = format!(
        "# The invariant tester's exhibit: scene seed {} (run seed {SEED}, \
         crates/involve/tests/invariants.rs)\n\nmodules: {:?}; duration {} s; step {STEP} s \
         (h.json), h / 2 (h2.json), h / 4 (h4.json), h / 8 (h8.json: read where a run of the \
         first three halved a step), and h with loads of {} N ({}) \
         (perturbed.json)\n\nRun: involve run h.json --out out --no-pack --no-check\n\n",
        g.seed,
        v.kinds,
        g.duration,
        PERTURB_SHARE * NEWTON_TOL,
        loads(&g.perturb)
    );
    for f in &v.faults {
        let _ = writeln!(text, "- {f}");
    }
    std::fs::write(dir.join("README.md"), text).unwrap();
    dir
}

/// `Some` in the full tier; in the fast tier SKIPPED, said, and `None`.  The
/// `let Some(..) else { return }` form is the one `docs_model.rs` reads as a
/// full-tier test.
fn full_tier_only() -> Option<()> {
    if involve_testkit::full_tier() {
        Some(())
    } else {
        println!("SKIPPED: the invariant tester is the full tier's (`--features reference`)");
        None
    }
}

/// The pass line's test (rung AI.10): [`SCENES`] scenes from [`SEED`], each
/// valid, run four times and held to the five invariants; a failing scene
/// written as an exhibit and failing the test unless listed; the four runs'
/// solver steps together within `tests/budgets.toml`'s `[steps.invariants]`,
/// so the generator's cost cannot grow silently.  The seed, the count, the
/// steps and the wall time (recorded, never asserted) go to stderr past
/// libtest's capture and to `out/invariants/<seed>/summary.txt`, pass or
/// fail.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "the run, its table and its verdicts, read top to bottom as the record quotes them"
)]
fn random_scenes_keep_the_invariants() {
    let Some(()) = full_tier_only() else {
        return;
    };
    let t0 = Instant::now();
    let (seed, count, probe) = seed_and_count();
    let root = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "invariants");
    let scenes: Vec<Generated> = (0..count)
        .map(|k| Generated::new(scenegen::scene_seed(seed, k)))
        .collect();
    // every scene written and valid before any runs
    for g in &scenes {
        write_four(g, &root.join(g.seed.to_string()));
    }
    let jobs = std::thread::available_parallelism().map_or(4, std::num::NonZeroUsize::get);
    let next = std::sync::atomic::AtomicUsize::new(0);
    let mut verdicts: Vec<(usize, Verdict)> = std::thread::scope(|s| {
        let hs: Vec<_> = (0..jobs.min(scenes.len()))
            .map(|_| {
                s.spawn(|| {
                    let mut mine = Vec::new();
                    loop {
                        let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        if k >= scenes.len() {
                            break mine;
                        }
                        let g = &scenes[k];
                        mine.push((k, check(g, &root.join(g.seed.to_string()))));
                    }
                })
            })
            .collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    verdicts.sort_by_key(|(k, _)| *k);
    let _ = std::fs::remove_dir_all(&root);
    let wall = t0.elapsed().as_secs_f64();

    let mut table = format!(
        "{:<22} {:<34} {:>9} {:>6} {:>4} {:>6} {:>6} {:>7}  {}\n",
        "scene seed", "modules", "R/bound", "halved", "soft", "belts", "events", "steps", "verdict"
    );
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    let mut under_check: BTreeMap<&str, (usize, usize, usize)> = BTreeMap::new();
    let mut failed = Vec::new();
    let mut listed = Vec::new();
    let mut ratios: Vec<(String, f64)> = Vec::new();
    for (k, v) in &verdicts {
        for kind in &v.kinds {
            *counts.entry(kind).or_default() += 1;
        }
        for (kind, n, moved) in &v.module_events {
            let e = under_check.entry(kind).or_default();
            e.0 += usize::from(*moved);
            e.1 += usize::from(*n > 0);
            e.2 += n;
        }
        for (name, d1, d2, floors) in &v.losses {
            // a change within the floors is the arithmetic's: its ratio says nothing
            if *d1 > *floors {
                ratios.push((name.clone(), d2 / d1));
            }
        }
        let allowed = ALLOWLIST.iter().find(|(s, _)| *s == v.seed);
        let verdict = match (v.faults.is_empty(), allowed) {
            (true, None) => "holds".to_string(),
            (true, Some((_, issue))) => {
                failed.push(format!(
                    "scene seed {}: listed for {issue} and holds: take it off ALLOWLIST",
                    v.seed
                ));
                "holds (listed: leave the list)".to_string()
            }
            (false, listed_for) => {
                let dir = exhibit(&scenes[*k], v);
                if let Some((_, issue)) = listed_for {
                    listed.push(format!("{} ({issue})", v.seed));
                    format!("fails, listed for {issue}: {}", dir.display())
                } else {
                    failed.push(format!(
                        "scene seed {} {:?}: exhibit {}\n    {}",
                        v.seed,
                        v.kinds,
                        dir.display(),
                        v.faults.join("\n    ")
                    ));
                    format!("FAILS: {}", dir.display())
                }
            }
        };
        let _ = writeln!(
            table,
            "{:<22} {:<34} {:>9.3e} {:>6} {:>4} {:>6} {:>6} {:>7}  {verdict}",
            v.seed,
            v.kinds.join(","),
            v.worst,
            v.halved,
            v.soft,
            v.closed,
            v.events,
            v.steps
        );
    }
    let total = |f: fn(&Verdict) -> usize| -> (usize, usize) {
        let n: Vec<usize> = verdicts.iter().map(|(_, v)| f(v)).collect();
        (n.iter().filter(|&&x| x > 0).count(), n.iter().sum())
    };
    let mut by: BTreeMap<String, (f64, f64)> = BTreeMap::new();
    for (name, r) in &ratios {
        let term = name.split(' ').next().unwrap_or(name).to_string();
        let e = by.entry(term).or_insert((f64::INFINITY, f64::NEG_INFINITY));
        e.0 = e.0.min(*r);
        e.1 = e.1.max(*r);
    }
    let steps: u64 = verdicts.iter().map(|(_, v)| v.steps as u64).sum();
    let nominal: u64 = scenes.iter().map(nominal_steps).sum();
    let unmoved = verdicts.iter().filter(|(_, v)| !v.perturbed_moved).count();
    let mut head = format!(
        "the invariant tester: seed {seed}, {count} scenes{}, each at h = {STEP} s, h/2, h/4 and \
         perturbed by {} N a module\n",
        if probe {
            " (a probe: INVOLVE_INVARIANTS_SEED or _SCENES set; no step budget held)"
        } else {
            ""
        },
        PERTURB_SHARE * NEWTON_TOL,
    );
    let _ = writeln!(head, "productions drawn: {counts:?}");
    let _ = writeln!(
        head,
        "the metamorphic check, a production's (modules whose bodies the loads moved, modules \
         with events, their events at h): \
         {under_check:?}; perturbed runs equal to their base runs: {unmoved}"
    );
    let _ = writeln!(
        head,
        "at h, (scenes with any, their sum): halved steps {:?}, regularized steps {:?}, \
         belts {:?}, contact events {:?}; the refinement read at h/2, h/4 and h/8 (a run halved): \
         {}",
        total(|v| v.halved),
        total(|v| v.soft),
        total(|v| v.closed),
        total(|v| v.events),
        total(|v| v.refined).0
    );
    let _ = writeln!(
        head,
        "the losses' refinement, the largest change h/2 to h/4 over the largest h to h/2, least \
         and most over the scenes where the latter is over the floors: {by:?}"
    );
    let _ = writeln!(
        head,
        "allowlist: {} listed, {} failing and listed {listed:?}; {} failing and not listed",
        ALLOWLIST.len(),
        listed.len(),
        failed.len()
    );
    let (limit, file_nominal) = (budget("fail_at_steps"), budget("nominal_steps"));
    // the record's measured count, printed beside this run's so that a move
    // shows in the log (AI.10's verifier's minor note 6, at AI.12: a key no
    // code read went stale silently); a record, not held
    let measured = budget("measured_steps");
    let _ = writeln!(
        head,
        "solver steps, the four runs of every scene and the h/8 runs: {steps}, of which the \
         durations over the steps give {nominal} (budget {limit}, tests/budgets.toml \
         [steps.invariants]{}; its measured_steps {measured}, {} by this run); wall time \
         {wall:.1} s on {jobs} threads (recorded, not held)",
        if probe { ", not held by a probe" } else { "" },
        if steps == measured {
            "unmoved".to_string()
        } else {
            format!("moved {:+}", i128::from(steps) - i128::from(measured))
        }
    );
    // past libtest's capture (println! and eprintln! are captured on a pass,
    // a write to the handle is not), and into the run's folder, pass or fail
    let _ = std::io::Write::write_all(&mut std::io::stderr(), head.as_bytes());
    let dir = involve_testkit::repo_root()
        .join("out/invariants")
        .join(seed.to_string());
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("summary.txt"), format!("{head}\n{table}")).unwrap();
    println!("{table}");
    if !probe {
        for (s, _) in ALLOWLIST {
            assert!(
                verdicts.iter().any(|(_, v)| v.seed == *s),
                "ALLOWLIST names scene seed {s}, which seed {SEED}'s {SCENES} scenes do not draw"
            );
        }
    }
    assert!(
        failed.is_empty(),
        "{} scenes fail the invariants:\n{}",
        failed.len(),
        failed.join("\n")
    );
    // the budget is its expression: the nominal count with the halvings'
    // margin the refinement accepts, HALVED_MAX of each run's steps
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss,
        reason = "a step count near 1e7, exact in f64, rounded up"
    )]
    let derived = (file_nominal as f64 * (1.0 + HALVED_MAX)).ceil() as u64;
    assert_eq!(
        limit, derived,
        "tests/budgets.toml [steps.invariants]: fail_at_steps is nominal_steps x (1 + HALVED_MAX)"
    );
    assert!(
        probe || nominal == file_nominal,
        "the generator's scenes take {nominal} steps at their nominal steps, tests/budgets.toml's \
         nominal_steps {file_nominal}: a change to the generator's cost is a named change there"
    );
    assert!(
        probe || steps <= limit,
        "the invariant tester's scenes took {steps} solver steps, over their budget of {limit} \
         (tests/budgets.toml [steps.invariants]): the generator's cost grew"
    );
}

/// A press with no law keeps its contacts' box rows (rung AM.6, the AM.6
/// checkpoint's full tier): each of [`SEED`]'s [`SCENES`] scenes that draws
/// presses and nothing else, run at h, h / 2 and h / 4 (and perturbed),
/// spends at most [`HALVED_MAX`] of its time at halved steps at each, as on
/// 1.26.0 (a press's first steps, 8 halvings at each step, are under it).
///
/// Why: AM.3b's second pass of the determined rule (a contact's tangent at
/// its bound judged again after every contact's first turn, the first on
/// its stick holding the rate and the others clamped at their bounds) ran
/// on every iterate with a contact.  On a press, the nose's rows on the
/// block's one rate went round between kept, clamped and determined: scene
/// 8901712992214112357 (two presses) halved 76,181 of its 77,191 steps at
/// h (1.26.0: 1,010 steps, none halved), and 17 of the full tier's 500
/// scenes, each with a press, spent past `HALVED_MAX` of their time at
/// halved steps at every refinement.  The pass is the wringer's (GitHub
/// #33: a law's follower and leader each stuck on one rate of a cycle), so
/// it runs only on an iterate with an engaged law row.  This is its
/// fast-tier guard; the 500 scenes are the full tier's.
#[test]
fn a_press_with_no_law_keeps_its_box_rows() {
    let presses: Vec<Generated> = (0..SCENES)
        .map(|k| Generated::new(scenegen::scene_seed(SEED, k)))
        .filter(|g| g.kinds().iter().all(|k| *k == "press"))
        .collect();
    assert!(
        presses.iter().any(|g| g.kinds().len() > 1),
        "no scene of two presses among the tester's scenes"
    );
    let root = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "invariants-press");
    let mut halved = Vec::new();
    for g in &presses {
        let dir = root.join(g.seed.to_string());
        write_four(g, &dir);
        let ran = run_four(&dir);
        assert!(ran.is_empty(), "seed {}: {ran:?}", g.seed);
        for ((name, _), d) in RUNS.iter().zip(&read_four(&dir)) {
            println!(
                "seed {} {:?} at {name}: {} steps, {} halved",
                g.seed,
                g.kinds(),
                d.run.steps,
                d.run.halvings
            );
            if halved_share(d) > HALVED_MAX {
                halved.push(format!(
                    "{} at {name}: {} of {} steps, {} of its time",
                    g.seed,
                    d.run.halvings,
                    d.run.steps,
                    halved_share(d)
                ));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&root);
    assert!(
        halved.is_empty(),
        "presses with no law past {HALVED_MAX} of their time at halved steps (1.26.0: none): \
         the determined rule's second pass ran without a law: {halved:#?}"
    );
}

/// The first of [`SEED`]'s scenes that draws a belt, a press and a lift: a
/// closed cord, a contact that slides and one that opens, so each check
/// below has its quantity.
fn guard_scene() -> Generated {
    (0..10_000)
        .map(|k| Generated::new(scenegen::scene_seed(SEED, k)))
        .find(|g| {
            let kinds = g.kinds();
            ["belt", "press", "lift"].iter().all(|k| kinds.contains(k))
        })
        .expect("a scene with a belt, a press and a lift among the first 10,000")
}

/// Adds `by` to `run`'s array `name` at column `col` from frame `from` on.
fn bump(run: &mut Run, name: &str, col: usize, from: usize, by: f64) {
    let m = run.arrays.get_mut(name).unwrap();
    for i in from..m.rows {
        m.data[i * m.cols + col] += by;
    }
}

/// Each invariant can fail (rung AI.10's guard on the guard): one generated
/// scene with a belt, a press and a lift, run four times, holds all five,
/// its perturbed run moved by its loads; then the runs read back again with
/// one defect written in, and each defect raises its own invariant's
/// faults and no other's: an unbooked loss (`in` and the balance up at
/// h, h/2 and h/4) the energy balance's; a belt's rest length moved the
/// closed cord's; a slide loss that jumps at h/4 alone (booked against
/// `in`, so the balance and the record are untouched: attempt 1 booked it
/// against the balance, which raised the energy balance and the balance's
/// loss beside it) the loss's, `loss slide`; a close at an open gap the
/// events'; the perturbed run's first event a frame late the metamorphic
/// check's; the perturbed run replaced by the run itself (a load that moves
/// nothing, attempt 1's defect) the metamorphic check's "moved nothing".
/// The fast tier's proof that the tester's checks are live (the scene's
/// four runs take about a second); the full tier's 500 scenes are
/// [`random_scenes_keep_the_invariants`].
#[test]
fn each_invariant_fails_on_its_defect() {
    let g = guard_scene();
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "invariants-guard");
    write_four(&g, &dir);
    let ran = run_four(&dir);
    assert!(ran.is_empty(), "seed {}: {ran:?}", g.seed);
    let clean = judge(&g, &read_four(&dir), Ok([0, 1, 2]));
    assert!(
        clean.faults.is_empty(),
        "seed {}: {:#?}",
        g.seed,
        clean.faults
    );
    assert!(
        clean.closed >= 1 && clean.events >= 2 && clean.perturbed_moved && clean.halved == 0,
        "seed {}: {} belts, {} events, perturbed run moved {}, {} halved",
        g.seed,
        clean.closed,
        clean.events,
        clean.perturbed_moved,
        clean.halved
    );
    let mutated = |what: &str, f: &dyn Fn(&mut [Done])| -> Vec<String> {
        let mut done = read_four(&dir);
        f(&mut done);
        let v = judge(&g, &done, Ok([0, 1, 2]));
        println!("{what}: {:?}", v.faults);
        v.faults
    };
    let only = |faults: &[String], prefix: &str| {
        !faults.is_empty() && faults.iter().all(|f| f.starts_with(prefix))
    };
    // 1. an unbooked loss (a catch nothing books): `in` and the balance up by
    // a share of the energy scale from the middle frame on, at every step
    let scale = *floor(&read_four(&dir)[0]).0.last().unwrap();
    let f = mutated("an unbooked loss", &|d| {
        for run in d.iter_mut().take(3).map(|x| &mut x.run) {
            let (n, e) = (run.t.len(), run.idx("energy", "in"));
            let b = run.idx("energy", "balance");
            bump(run, "energy", e, n / 2, 1e-3 * scale);
            bump(run, "energy", b, n / 2, 1e-3 * scale);
        }
    });
    assert!(only(&f, "energy:"), "{f:?}");
    // 2. a closed cord's rest length moved: one segment's at h, from the
    // middle frame on, by a millionth of a millimetre
    let f = mutated("a belt's rest length moved", &|d| {
        let run = &mut d[0].run;
        let n = run.t.len();
        let closed = run.meta.get("closed").and_then(|c| match c {
            Json::Array(a) => a.first().and_then(Json::as_str).map(str::to_string),
            _ => None,
        });
        let j = run.idx("segments", &format!("{}:0", closed.unwrap()));
        bump(run, "rest", j, n / 2, 1e-9);
    });
    assert!(only(&f, "closed cord"), "{f:?}");
    // 3. a loss that jumps by a step-dependent amount: slide at h/4 alone
    // up by a share of the scale at the last frame
    let f = mutated("a loss that does not converge", &|d| {
        let run = &mut d[2].run;
        let (n, j) = (run.t.len(), run.idx("energy", "slide"));
        let i = run.idx("energy", "in");
        bump(run, "energy", j, n - 1, 1e-3 * scale);
        // the record still closes and the balance is untouched: `in` books it
        bump(run, "energy", i, n - 1, 1e-3 * scale);
    });
    assert!(only(&f, "loss slide"), "{f:?}");
    // 4. a close event at a frame whose gap is open by a micrometre
    let f = mutated("a close at an open gap", &|d| {
        let run = &mut d[0].run;
        let e = run
            .events
            .iter()
            .find(|e| e.monitor == "contact_close")
            .unwrap()
            .clone();
        let name = e
            .detail
            .iter()
            .find(|(k, _)| k == "contact")
            .unwrap()
            .1
            .clone();
        let k = run.idx("contacts", &name);
        let i = frame_of(run, e.t);
        let m = run.arrays.get_mut("contact_gap").unwrap();
        m.data[i * m.cols + k] = 1e-6;
    });
    assert!(only(&f, "contact "), "{f:?}");
    // 5. the perturbed run's first event a frame late
    let f = mutated("an event moved by the perturbation", &|d| {
        let run = &mut d[3].run;
        run.events[0].t += 1e-3;
    });
    assert!(only(&f, "metamorphic:"), "{f:?}");
    // 6. a load that moves nothing: the perturbed run is the run itself
    let f = mutated("a perturbation that moves nothing", &|d| {
        let h = dir.join(RUNS[0].0);
        d[3] = read_one(&h.join("scene.json"), &h.join("out"));
    });
    assert!(
        only(&f, "metamorphic:") && f.iter().any(|x| x.contains("moved nothing")),
        "{f:?}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// The refinement's terms are their derivations ([`share`], [`losses`]): the
/// three-run extrapolation of a loss rational in the step, E z / (k + z) at
/// h / k, leaves z^2 / ((2 + z)(4 + z)) of B(h), which meets `RHO` at
/// z = (3 + 65^(1/2)) / 7; with the mode's decay partial,
/// B = h / (h + tau) (1 - exp(-w^2 (h + tau) T)), the share over w^2 tau T
/// from 1e-6 to 1e6 is never past that limit; and `share` gives it for a
/// cord of damping tau beside a moving body, `RHO` for a cord well damped.
#[test]
fn the_refinements_terms_are_their_derivations() {
    let three = |b: &dyn Fn(f64) -> f64| (8.0 * b(4.0) - 6.0 * b(2.0) + b(1.0)) / 3.0;
    let limit = |z: f64| z * z / ((2.0 + z) * (4.0 + z));
    for z in [0.05, 0.3, 1.0, 1.85, 4.0, 30.0] {
        let r = three(&|k| z / (k + z));
        assert!((r / (z / (1.0 + z)) - limit(z)).abs() < 1e-12, "z {z}");
        for e in -60..=60 {
            let y = 10f64.powf(f64::from(e) / 10.0);
            // tau 1, h z: w^2 T = y
            let b = |k: f64| z / k / (z / k + 1.0) * (1.0 - (-y * (z / k + 1.0)).exp());
            let partial = three(&b) / b(1.0);
            assert!(
                partial.abs() <= limit(z) * (1.0 + 1e-9),
                "z {z}, w^2 tau T {y}"
            );
        }
    }
    let crossing = 1.0 / tau_crossing();
    assert!((limit(crossing) - RHO).abs() < 1e-15, "{}", limit(crossing));
    // `share` on a one-hang scene: its cord's damping given by hand
    let g = (0..10_000)
        .map(|k| Generated::new(scenegen::scene_seed(SEED, k)))
        .find(|g| g.kinds() == ["hang"])
        .expect("a scene of one hang among the first 10,000");
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "invariants-share");
    write_four(&g, &dir);
    let ran = run_four(&dir);
    assert!(ran.is_empty(), "seed {}: {ran:?}", g.seed);
    let mut d = read_four(&dir).swap_remove(0);
    let cord = |sc: &mut Json, tau: f64| {
        let Json::Object(top) = sc else {
            panic!("the scene")
        };
        // version 19's `cords` (rung AN.6: the run's scene is the generator's
        // written as version 19 by `scene_text`)
        let cords = top.iter_mut().find(|(k, _)| k == "cords").unwrap();
        let Json::Array(cs) = &mut cords.1 else {
            panic!("cords")
        };
        let Json::Object(c) = &mut cs[1] else {
            panic!("the hang's cord")
        };
        c.retain(|(k, _)| k != "damping");
        c.push(("damping".to_string(), Json::Float(tau)));
    };
    let h = STEP;
    for (tau, want) in [
        (1.0, RHO),
        (h / 1.85, limit(1.85)),
        (h / 30.0, limit(30.0)),
        (0.0, 1.0),
    ] {
        cord(&mut d.run.scene, tau);
        let got = share(&d);
        assert!((got - want).abs() < 1e-12, "tau {tau}: {got}, want {want}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// `docs/model.md`'s paragraph on the tester ("The energy balance", "On
/// scenes nobody wrote") states the generator's numbers as the code has them
/// (ground rule 9): the modules a scene holds, one to
/// `scenegen::MAX_MODULES`, the metamorphic load, [`PERTURB_SHARE`] of
/// `newton_tol` on a body of each module, and the halved share past which
/// the refinement reads a halving finer, [`HALVED_MAX`], a quarter of `RHO`,
/// each read here from its constant and written as the page words it.
#[test]
fn the_model_page_states_the_testers_numbers() {
    let page = std::fs::read_to_string(involve_testkit::repo_root().join("docs/model.md")).unwrap();
    let flat = page.split_whitespace().collect::<Vec<_>>().join(" ");
    let words = [
        "no", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine",
    ];
    let most = words[scenegen::MAX_MODULES];
    let modules = format!("one to {most} in a scene");
    assert!(flat.contains(&modules), "docs/model.md: no {modules:?}");
    let share = match PERTURB_SHARE {
        0.5 => "half",
        0.25 => "a quarter of",
        x => panic!("PERTURB_SHARE {x}: say it on docs/model.md and here"),
    };
    let load = format!("a load of {share} `newton_tol` on one body of each module");
    assert!(flat.contains(&load), "docs/model.md: no {load:?}");
    let changes = format!("the {share}-`newton_tol` load changes no event");
    assert!(flat.contains(&changes), "docs/model.md: no {changes:?}");
    let quarter = match RHO / HALVED_MAX {
        4.0 => "a quarter of the walk's share",
        x => panic!("RHO / HALVED_MAX {x}: say it on docs/model.md and here"),
    };
    let halved = format!("more than {quarter} of its time at halved steps");
    assert!(flat.contains(&halved), "docs/model.md: no {halved:?}");
    let tau = format!("below `tau` of about {:.2} h", tau_crossing());
    assert!(flat.contains(&tau), "docs/model.md: no {tau:?}");
    let lag = match ONSET_LAG {
        1.5 => "one and a half steps of its rate",
        x => panic!("ONSET_LAG {x}: say it on docs/model.md and here"),
    };
    assert!(flat.contains(lag), "docs/model.md: no {lag:?}");
}
