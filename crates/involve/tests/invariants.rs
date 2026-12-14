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
//! [`PERTURB_SHARE`] times `newton_tol` on one moving body.  The invariants:
//!
//! 1. **The energy balance** (`docs/model.md`, "The energy balance"): the
//!    record closes (`balance` is `in` less the change of kinetic plus
//!    elastic less the losses, to the rounding), the balance is never below
//!    minus the floor (backward Euler makes no energy), and its part that
//!    does not move with the step, R, extrapolated from h, h/2 and h/4
//!    through its first and second orders ([`energy`] says why three), is
//!    within the ladder walk's bound with no named jump: `RHO` |B(h)| plus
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
//!    floors.  A loss that converges with the step shrinks; one that carries
//!    a step-dependent jump (a catch booked as its impulse, 1.21.1's #9)
//!    does not.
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
//!    are the unperturbed run's.
//!
//! A scene that fails is written whole as an exhibit under
//! `out/invariants/<seed>/` (its four scenes and what failed, the numbers
//! beside each), and fails the test unless its seed is on [`ALLOWLIST`],
//! which names the issue the owner's delegate filed for it (the owner's
//! ruling Q4 (b) of 1.24.0): the list is printed and counted, a listed seed
//! that passes fails the test until it leaves the list, and a release with
//! a non-empty list names it in its CHANGELOG section.
//!
//! The full tier only (`cargo test --all --features reference`), under the
//! wall-time budget `tests/budgets.toml`'s `[wall.invariants]` gives.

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
use involve_testkit::scenegen::{self, Generated, STEP, Variant};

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

/// Writes scene `g`'s four variants under `dir` (`dir/<run>/scene.json`),
/// each checked with `Scene::validate`: a refusal is the generator's fault
/// (the notes' D1), never a scene's, and fails at once.
fn write_four(g: &Generated, dir: &Path) {
    for (name, variant) in RUNS {
        let d = dir.join(name);
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("scene.json");
        std::fs::write(&p, g.json(variant)).unwrap();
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

/// A list of the scene's at `keys`, empty where it is not given.
fn list<'a>(scene: &'a Json, keys: &[&str]) -> &'a [Json] {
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
/// within the walk's share of B(h) and the floors.  Returns the worst share
/// of the bound and the faults.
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
    let (sa, fa) = floor(runs[0]);
    let (_, fb) = floor(runs[1]);
    let (_, fc) = floor(runs[2]);
    for (d, f, label) in [
        (runs[0], &fa, "h"),
        (runs[1], &fb, "h/2"),
        (runs[2], &fc, "h/4"),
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
        let rhs = RHO * ba[i].abs() + (8.0 * fc[i] + 6.0 * fb[i] + fa[i]) / 3.0;
        let share = if r == 0.0 { 0.0 } else { r.abs() / rhs };
        if share > worst || share.is_nan() {
            worst = share;
        }
        if !(share <= 1.0) {
            faults.push(format!(
                "energy: at t = {} s the balance's step-free part R = (8 B(h/4) - 6 B(h/2) + B(h)) \
                 / 3 = {r:e} J is outside its bound {rhs:e} J (B(h) {:e}, B(h/2) {:e}, B(h/4) {:e}, \
                 scale {:e})",
                runs[0].run.t[i], ba[i], bb[i], bc[i], sa[i]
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
        if !(d2 <= d1 + allowance) {
            faults.push(format!(
                "loss {name}: its change under refinement grows: at most {d1:e} J from h to h/2 \
                 (t = {} s: {:e}, {:e}), {d2:e} J from h/2 to h/4 (t = {} s: {:e}, {:e}); the \
                 floors {allowance:e} J",
                runs[0].run.t[i1], l1[i1], l2[i1], runs[0].run.t[i2], l2[i2], l4[i2]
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

/// Invariant 5: the perturbed run's events are the run's.
fn metamorphic(a: &Done, p: &Done, perturb: &(String, [f64; 3])) -> Vec<String> {
    let (ka, kp): (Vec<String>, Vec<String>) = (
        a.run.events.iter().map(key).collect(),
        p.run.events.iter().map(key).collect(),
    );
    if ka == kp {
        return Vec::new();
    }
    vec![format!(
        "metamorphic: a load of {} N on {} along {:?} changed the events:\n      unperturbed {ka:?}\n      \
         perturbed   {kp:?}",
        PERTURB_SHARE * NEWTON_TOL,
        perturb.0,
        perturb.1
    )]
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
        };
    }
    judge(g, &read_four(dir))
}

/// The five invariants on scene `g`'s four runs, read back.
fn judge(g: &Generated, done: &[Done]) -> Verdict {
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
    };
    let (worst, f1) = energy([&done[0], &done[1], &done[2]]);
    let (closed, f2) = closed_cords(&done[0]);
    let (_, f2b) = closed_cords(&done[1]);
    let (table, f3) = losses([&done[0], &done[1], &done[2]]);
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

/// `tests/budgets.toml`'s `[wall.invariants]` `fail_at_s`: the test's wall
/// time budget (s).
fn budget() -> f64 {
    let p = involve_testkit::repo_root().join("tests/budgets.toml");
    let text = std::fs::read_to_string(&p).unwrap();
    let mut inside = false;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            inside = line == "[wall.invariants]";
        } else if inside && let Some(v) = line.strip_prefix("fail_at_s") {
            return v.trim_start_matches([' ', '=']).trim().parse().unwrap();
        }
    }
    panic!("tests/budgets.toml: no [wall.invariants] fail_at_s");
}

/// Writes scene `g`'s exhibit, its four scenes and what failed, under
/// `out/invariants/<seed>/` at the repository's root.
fn exhibit(g: &Generated, v: &Verdict) -> PathBuf {
    let dir = involve_testkit::repo_root()
        .join("out/invariants")
        .join(g.seed.to_string());
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for (name, variant) in RUNS {
        std::fs::write(dir.join(format!("{name}.json")), g.json(variant)).unwrap();
    }
    let mut text = format!(
        "# The invariant tester's exhibit: scene seed {} (run seed {SEED}, \
         crates/involve/tests/invariants.rs)\n\nmodules: {:?}; duration {} s; step {STEP} s \
         (h.json), h / 2 (h2.json), h / 4 (h4.json), and h with a load of {} N on {} along {:?} \
         (perturbed.json)\n\nRun: involve run h.json --out out --no-pack --no-check\n\n",
        g.seed,
        v.kinds,
        g.duration,
        PERTURB_SHARE * NEWTON_TOL,
        g.perturb.0,
        g.perturb.1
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
/// written as an exhibit and failing the test unless listed; the whole
/// within its wall-time budget.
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
    let root = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "invariants");
    let scenes: Vec<Generated> = (0..SCENES)
        .map(|k| Generated::new(scenegen::scene_seed(SEED, k)))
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
        "the invariant tester: seed {SEED}, {SCENES} scenes, each at h = {STEP} s, h/2, h/4 and \
         perturbed by {} N\n{:<22} {:<34} {:>9} {:>6} {:>4} {:>6} {:>6}  {}\n",
        PERTURB_SHARE * NEWTON_TOL,
        "scene seed",
        "modules",
        "R/bound",
        "halved",
        "soft",
        "belts",
        "events",
        "verdict"
    );
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    let mut failed = Vec::new();
    let mut listed = Vec::new();
    let mut ratios: Vec<(String, f64)> = Vec::new();
    for (k, v) in &verdicts {
        for kind in &v.kinds {
            *counts.entry(kind).or_default() += 1;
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
            "{:<22} {:<34} {:>9.3e} {:>6} {:>4} {:>6} {:>6}  {verdict}",
            v.seed,
            v.kinds.join(","),
            v.worst,
            v.halved,
            v.soft,
            v.closed,
            v.events
        );
    }
    let _ = writeln!(table, "productions drawn: {counts:?}");
    let total = |f: fn(&Verdict) -> usize| -> (usize, usize) {
        let n: Vec<usize> = verdicts.iter().map(|(_, v)| f(v)).collect();
        (n.iter().filter(|&&x| x > 0).count(), n.iter().sum())
    };
    let _ = writeln!(
        table,
        "at h, (scenes with any, their sum): halved steps {:?}, regularized steps {:?}, \
         belts {:?}, contact events {:?}",
        total(|v| v.halved),
        total(|v| v.soft),
        total(|v| v.closed),
        total(|v| v.events)
    );
    let mut by: BTreeMap<String, (f64, f64)> = BTreeMap::new();
    for (name, r) in &ratios {
        let term = name.split(' ').next().unwrap_or(name).to_string();
        let e = by.entry(term).or_insert((f64::INFINITY, f64::NEG_INFINITY));
        e.0 = e.0.min(*r);
        e.1 = e.1.max(*r);
    }
    let _ = writeln!(
        table,
        "the losses' refinement, the largest change h/2 to h/4 over the largest h to h/2, least \
         and most over the scenes where the latter is over the floors: {by:?}"
    );
    let _ = writeln!(
        table,
        "allowlist: {} listed, {} failing and listed {listed:?}",
        ALLOWLIST.len(),
        listed.len()
    );
    let limit = budget();
    let _ = writeln!(
        table,
        "wall time {wall:.1} s on {jobs} threads (budget {limit} s, tests/budgets.toml [wall.invariants])"
    );
    println!("{table}");
    for (s, _) in ALLOWLIST {
        assert!(
            verdicts.iter().any(|(_, v)| v.seed == *s),
            "ALLOWLIST names scene seed {s}, which seed {SEED}'s {SCENES} scenes do not draw"
        );
    }
    assert!(
        failed.is_empty(),
        "{} scenes fail the invariants:\n{}",
        failed.len(),
        failed.join("\n")
    );
    assert!(
        wall <= limit,
        "the invariant tester took {wall:.1} s, over its budget of {limit} s"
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
/// scene with a belt, a press and a lift, run four times, holds all five;
/// then each run read back again with one defect of the kind its invariant
/// is for written into it, and that invariant, and only it, says so.  The
/// fast tier's proof that the tester's checks are live (the scene's four
/// runs take about a second); the full tier's 500 scenes are
/// [`random_scenes_keep_the_invariants`].
#[test]
fn each_invariant_fails_on_its_defect() {
    let g = guard_scene();
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "invariants-guard");
    write_four(&g, &dir);
    let ran = run_four(&dir);
    assert!(ran.is_empty(), "seed {}: {ran:?}", g.seed);
    let clean = judge(&g, &read_four(&dir));
    assert!(
        clean.faults.is_empty(),
        "seed {}: {:#?}",
        g.seed,
        clean.faults
    );
    assert!(
        clean.closed >= 1 && clean.events >= 2,
        "seed {}: {} belts, {} events",
        g.seed,
        clean.closed,
        clean.events
    );
    let mutated = |what: &str, f: &dyn Fn(&mut [Done])| -> Vec<String> {
        let mut done = read_four(&dir);
        f(&mut done);
        let v = judge(&g, &done);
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
        let b = run.idx("energy", "balance");
        bump(run, "energy", j, n - 1, 1e-3 * scale);
        // the record still closes: the balance carries it back
        bump(run, "energy", b, n - 1, -1e-3 * scale);
    });
    assert!(f.iter().any(|x| x.starts_with("loss slide")), "{f:?}");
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
    let _ = std::fs::remove_dir_all(&dir);
}

/// `docs/model.md`'s paragraph on the tester ("The energy balance", "On
/// scenes nobody wrote") states the generator's numbers as the code has them
/// (ground rule 9): the modules a scene holds, one to
/// `scenegen::MAX_MODULES`, and the metamorphic load, [`PERTURB_SHARE`] of
/// `newton_tol`, each read here from its constant and written as the page
/// words it.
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
    let load = format!("a load of {share} `newton_tol` on one body");
    assert!(flat.contains(&load), "docs/model.md: no {load:?}");
    let changes = format!("the {share}-`newton_tol` load changes no event");
    assert!(flat.contains(&changes), "docs/model.md: no {changes:?}");
}
