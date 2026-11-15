//! Level 5 (the Python ladder's `tests/test_level5.py`: mk2 in the tendon
//! mode, rungs 5.1 - 5.5, 5.2r and 5.D) as Rust tests over the binary's
//! outputs: the same forty-two tests, the same tolerances and the same
//! derivations (rung V.0 of GOAL.md).
//!
//! Each test runs the binary on the frozen L5 scene its Python fixture
//! built (`reference/L5/<run>/scene.json`, the scene the freeze wrote from
//! the same exporter call) and reads the exporter's answer, mk2's layout
//! and mechanics' figures from the freeze's `expected.json` beside it
//! (written there from the design by the freeze; the layout is the
//! design's `mechanics.layout`).  What the Python tests computed from mk2's
//! design code at test time and the freeze did not carry (mechanics'
//! `windings_at` at f 0.5, the drum's stroke angle, the blade strings' laid
//! points, the firmware's config.h and values, mechanics' cruise torque on
//! a fine grid of lip frictions) was computed once from that design into
//! `reference/fixtures/level_5/design.json` (its maker beside it, which
//! first compares the design's layout with the freeze's field by field).
//! The design's winding geometry (`level5.drum_path`) is ported here and
//! run on the exporter's lay scenes (`reference/fixtures/level_5/lay_f*`),
//! and checked against the figures the freeze recorded from the Python one.
//!
//! Every L5 scene runs as `involve run`, its start checks first (they pass
//! since rung V.F; the Python tests ran `run_tendon`, without them) - but
//! the two `lock_shim` variants, which keep `--no-check`: the owner's ruling
//! 3 of 2026-11-11 (GOAL.md) - their `collar_top` guides are moved off the
//! meshes by the exporter's shim and the guide check refuses them, as it
//! should.  CPU budgets are held on the binary's wall time (no less than
//! its CPU for one serial run; a batch's wall for the side-by-side runs,
//! as the Python's).
//!
//! What it proves and what it cannot (rung P.3, GOAL.md v1.5 item 5): it
//! holds Involve's mk2 to the figures mk2's design code gives and the
//! Python tests asserted, so it is the Python reference's comparison where
//! the two engines still do the same thing.  Involve differs from the
//! Python engine by design at three places, none of which a level 5 run
//! meets: a damped segment coming taut from slack (Python stops there;
//! Involve runs it from 1.3.0 and, from 1.3.1, also splits the step at the
//! contact, which Python has no notion of); a node between two stretched
//! segments carrying nothing (Involve runs cord over it at the drag's pull
//! and, from 1.3.1, books its slide's energy as the friction loss with the
//! stored energy carried over it under `damp`, where Python holds it and
//! books nothing; 1.3.0 slid it and booked the whole flux as `node`); and a wrap that has come off (from 1.3.1 its
//! angle reads as zero in the capstan law, where Python used the negative
//! angle).  mk2's cords are undamped, so no segment's catch is split and
//! no node between two damped segments relaxes, and no mk2 wrap comes off.
//! The energy array's move at rung P.2 (`node` up, `balance` down, at most
//! 2.2e-13 J on all 22 runs) is the rule that leaves a term within the node
//! row's resolution to the balance, which these tests do not read.  Where
//! the differences are exercised: `crates/tendon/tests/calibrations.rs`
//! (the catches, the split, the wrap come off, and the motor calibration
//! against a copy of the Python engine patched with Involve's own changes)
//! and `docs/model.md`, "Cords".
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
use std::sync::{Arc, OnceLock};

use common::{
    Event, NEWTON_TOL, Run, add, amax, argmax, arr, body, cable0, cross, dot, interp, mean, norm,
    num, nums, obj, path, pick, read_json, reference, richardson, run_once, run_scenes, same,
    scale, searchsorted, st, sub, tolerance_is, v3, vmax,
};
use involve_geom::consts::ROUTE_CLEARANCE_RADII;
use involve_scene::json::{DumpOptions, Json, dumps};

// -- tolerances (test_level5.py's, each with its reason; checked against the freeze's table) --------
/// m: A.1 "within 1 mm".
const IN_STEP: f64 = 1e-3;
/// m: A.2 "within 0.5 mm".
const WINDING_TOL: f64 = 0.5e-3;
/// m: `test_5_D_winding_fit` - mechanics' winding fit against the exported
/// routes' geometry, the same construction since rung 5.D: two
/// computations' agreement, not a model allowance.
const FIT_GEOM_TOL: f64 = 1e-6;
/// m: A.2 "`L.string_bias` slack within 2 mm".
const BIAS_TOL: f64 = 2e-3;
/// Of `L.run_hub_tension`: rung 4.4's "the strings carry no tension during extension".
const STRING_SLACK: f64 = 0.01;
/// m: a stop closed - `tendon.STOP_PAST`, the stop's own resolution.
const SEAT_GAP: f64 = 1e-6;
/// N: a stop "carries no load" - under the solver's own force resolution
/// (a step is accepted at a `NEWTON_TOL` residual).
const NO_LOAD: f64 = NEWTON_TOL;
/// Of `lock_take_up`'s S: A.1's seat clause as restated (rung 5.D), "within 20 %".
const SEAT_TAKEUP_TOL: f64 = 0.2;
/// Of `lock_take_up`'s S: rung 5.1's angle-driven lock (the ruling of
/// 2026-11-09) - the play never larger than predicted, one-sided.
const SEAT_PLAY_MAX: f64 = 1.0 + SEAT_TAKEUP_TOL;
/// s: the rung's "target under 5 min CPU".
const RUNTIME_CPU: f64 = 300.0;
/// A.3: "within 20 %".
const STAT_TOL: f64 = 0.2;
/// A.4: "within 20 %" (`level5.TIME_WINDOW`: the same number sizes the scene's windows).
const TIME_TOL: f64 = 0.2;
/// m: A.6 "B's base on the foot lip within 0.1 mm".
const HOME_LIP_TOL: f64 = 0.1e-3;
/// m: A.6 "every other section flush with B's top within 0.2 mm".
const HOME_FLUSH_TOL: f64 = 0.2e-3;
/// Motor time constants after a ramp before the cruise is read (e^-5 of the transient).
const SETTLE_TAU: f64 = 5.0;
/// `test_5_2_step`: the step's effect, relative.
const STEP_TOL: f64 = 1e-3;
/// s: `test_5_2_step`'s run - the ramp, the motor's transient and the cruise's start.
const STEP_WINDOW: f64 = 0.4;
/// m: `test_5_2_half_step` - half A.6's tightest band.
const HOME_STEP_TOL: f64 = 0.5 * HOME_LIP_TOL;
/// Relative: `test_5_2_half_step` - a twentieth of A.4's band (the ruling of 2026-11-09).
const TIME_STEP_TOL: f64 = TIME_TOL / 20.0;
/// s: the cycle's CPU, the tendon mode's "a stroke in a few minutes".
const RUNTIME_CPU_52: f64 = 300.0;
/// A.5: "moves it by `L.tip_hit_give` within 20 %" (A.3's band).
const GIVE_TOL: f64 = STAT_TOL;
/// Relative: the play's cost to the give - a twentieth of A.5's band.
const PLAY_GIVE_TOL: f64 = GIVE_TOL / 20.0;
/// m: "the blade returns" - to A.6's resolution.
const RETURN_TOL: f64 = HOME_LIP_TOL;
/// m/s (rad/s on the drum): the stack at rest where a give is read.
const SETTLED_SPEED: f64 = 1e-4;
/// rad: the drum unmoved through the push (roundoff).
const DRUM_HELD: f64 = 1e-9;
/// m: A.7 - each cable's per-segment rest lengths cycle to cycle.
const DRIFT_TOL: f64 = 0.1e-3;
/// counts: the firmware's re-zero lands within the encoder's resolution.
const ENCODER_COUNTS: f64 = 1.0;
/// s: rung 5.4's budget, both runs at once.
const RUNTIME_WALL_54: f64 = 900.0;
/// counts: the firmware's stall test - no encoder progress for `STALL_MS`.
const STALL_COUNTS: f64 = ENCODER_COUNTS;
/// Runs at once: the container's 20 GiB against a sweep run's peak RSS.
const SWEEP_WORKERS: usize = 8;
/// s: rung 5.5's budget for the fourteen runs at once.
const RUNTIME_WALL_55: f64 = 1200.0;

// -- level5.py's constants the tests read ---------------------------------------------------------
/// s: the cycle's step (`level5.CYCLE_STEP`).
const CYCLE_STEP: f64 = 1e-3;
/// level5.CYCLES.
const CYCLES: usize = 3;
/// `level5.SWEEP_MU` and `SWEEP_STEP`: B.1's lip frictions, 0.05 - 0.15 by 0.01.
const SWEEP_MU: (f64, f64) = (0.05, 0.15);
/// `level5.SWEEP_STEP`.
const SWEEP_STEP: f64 = 0.01;
/// B.2's three orientations (the exporter's scene.BLADE keys) and their runs.
const BLADES: [(&str, &str); 3] = [
    ("up", "cycle"),
    ("down", "cycle_down"),
    ("horizontal", "cycle_horizontal"),
];
/// The exporter's variant that seats every collar.
const LOCK_SHIM: &str = "lock_shim";

// == the runs ======================================================================================

/// One L5 run: the binary's outputs and the freeze's expected.json.
struct R5 {
    run: Arc<Run>,
    ex: Json,
}

impl R5 {
    fn l(&self, k: &str) -> f64 {
        num(path(&self.ex, &["layout", k]))
    }
    fn p(&self, k: &str) -> f64 {
        num(path(&self.ex, &["layout", "p", k]))
    }
    fn ans(&self) -> &Json {
        path(&self.ex, &["exporter"])
    }
    fn motor(&self, k: &str) -> f64 {
        num(path(&self.ex, &["exporter", "motor", k]))
    }
    /// The sections' letters, A first (L.secs).
    fn secs(&self) -> Vec<String> {
        arr(path(&self.ex, &["layout", "secs"]))
            .iter()
            .map(|s| st(s, "letter").to_string())
            .collect()
    }
}

fn l5_dir(name: &str) -> Option<PathBuf> {
    Some(reference()?.join("L5").join(name))
}

/// The tolerance table the freeze recorded from `test_level5.py`, against these constants.
#[expect(
    clippy::cast_precision_loss,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
fn check_tolerances(ex: &Json) {
    for (k, v) in [
        ("IN_STEP", IN_STEP),
        ("WINDING_TOL", WINDING_TOL),
        ("FIT_GEOM_TOL", FIT_GEOM_TOL),
        ("BIAS_TOL", BIAS_TOL),
        ("STRING_SLACK", STRING_SLACK),
        ("SEAT_GAP", SEAT_GAP),
        ("NO_LOAD", NO_LOAD),
        ("NEWTON_TOL", NEWTON_TOL),
        ("SEAT_TAKEUP_TOL", SEAT_TAKEUP_TOL),
        ("SEAT_PLAY_MAX", SEAT_PLAY_MAX),
        ("RUNTIME_CPU", RUNTIME_CPU),
        ("STAT_TOL", STAT_TOL),
        ("TIME_TOL", TIME_TOL),
        ("HOME_LIP_TOL", HOME_LIP_TOL),
        ("HOME_FLUSH_TOL", HOME_FLUSH_TOL),
        ("SETTLE_TAU", SETTLE_TAU),
        ("STEP_TOL", STEP_TOL),
        ("STEP_WINDOW", STEP_WINDOW),
        ("HOME_STEP_TOL", HOME_STEP_TOL),
        ("TIME_STEP_TOL", TIME_STEP_TOL),
        ("RUNTIME_CPU_52", RUNTIME_CPU_52),
        ("GIVE_TOL", GIVE_TOL),
        ("PLAY_GIVE_TOL", PLAY_GIVE_TOL),
        ("RETURN_TOL", RETURN_TOL),
        ("SETTLED_SPEED", SETTLED_SPEED),
        ("DRUM_HELD", DRUM_HELD),
        ("DRIFT_TOL", DRIFT_TOL),
        ("ENCODER_COUNTS", ENCODER_COUNTS),
        ("RUNTIME_WALL_54", RUNTIME_WALL_54),
        ("STALL_COUNTS", STALL_COUNTS),
        ("SWEEP_WORKERS", SWEEP_WORKERS as f64),
        ("RUNTIME_WALL_55", RUNTIME_WALL_55),
    ] {
        tolerance_is(ex, k, v);
    }
}

/// The binary's arguments for an L5 scene: the `lock_shim` pair without its
/// start checks (ruling 3 of 2026-11-11: refused by the guide check, by
/// construction), every other scene with them.
fn extra(name: &str) -> &'static [&'static str] {
    if name.contains(LOCK_SHIM) {
        &["--no-check"]
    } else {
        &[]
    }
}

/// The L5 run `name`, run once per test binary.
fn single(name: &str) -> Option<R5> {
    let dir = l5_dir(name)?;
    let ex = read_json(&dir.join("expected.json"));
    check_tolerances(&ex);
    Some(R5 {
        run: run_once(&dir.join("scene.json"), extra(name)),
        ex,
    })
}

/// The L5 runs `names` side by side (`involve run ... --jobs N`, as the
/// Python fixtures' process pools), once per test binary: the runs and the
/// batch's wall time.
fn batch(
    cell: &'static OnceLock<(Vec<Arc<R5>>, f64)>,
    tag: &str,
    names: &[String],
    jobs: usize,
) -> &'static (Vec<Arc<R5>>, f64) {
    cell.get_or_init(|| {
        let dirs: Vec<PathBuf> = names.iter().map(|n| l5_dir(n).unwrap()).collect();
        let scenes: Vec<PathBuf> = dirs.iter().map(|d| d.join("scene.json")).collect();
        let (runs, wall) = run_scenes(tag, &scenes, &[], jobs);
        let out = runs
            .into_iter()
            .zip(&dirs)
            .map(|(r, d)| {
                let ex = read_json(&d.join("expected.json"));
                check_tolerances(&ex);
                Arc::new(R5 {
                    run: Arc::new(r),
                    ex,
                })
            })
            .collect();
        (out, wall)
    })
}

/// design.json: mk2's design figures the freeze did not carry.
fn design() -> Json {
    read_json(&reference().unwrap().join("fixtures/level_5/design.json"))
}

/// The exporter's lay scene at f ("0", "0.5", "1").
fn lay(f: &str) -> PathBuf {
    reference()
        .unwrap()
        .join(format!("fixtures/level_5/lay_f{f}/scene.json"))
}

// -- shared readings ----------------------------------------------------------------------------------

/// m: a collar on its stop - under the route check's clearance
/// (`ROUTE_CLEARANCE_RADII` cord radii).
fn seat_gap(r: &Run) -> f64 {
    ROUTE_CLEARANCE_RADII * num(path(cable0(&r.scene), &["diameter"])) / 2.0
}

/// A column of `array` by the metadata list `key`'s entry `name`.
fn colv(r: &Run, array: &str, key: &str, name: &str) -> Vec<f64> {
    r.a(array).col(r.idx(key, name))
}

/// {section: its rise along its slide (q), per frame}, B first (_rise).
fn rise(x: &R5) -> Vec<(String, Vec<f64>)> {
    x.secs()[1..]
        .iter()
        .map(|s| (s.clone(), x.run.dof("q", s)))
        .collect()
}

fn zof<'a>(z: &'a [(String, Vec<f64>)], k: &str) -> &'a [f64] {
    &z.iter()
        .find(|(n, _)| n == k)
        .unwrap_or_else(|| panic!("no section {k}"))
        .1
}

/// Per frame: the largest |own travel - B's| over the sections (A.1's in step).
fn in_step(z: &[(String, Vec<f64>)]) -> Vec<f64> {
    let n = z[0].1.len();
    let zb = &z[0].1;
    (0..n)
        .map(|i| {
            let mut w: f64 = 0.0;
            for (j, (_, v)) in z.iter().enumerate() {
                let own = v[i] - if j > 0 { z[j - 1].1[i] } else { 0.0 };
                w = w.max((own - zb[i]).abs());
            }
            w
        })
        .collect()
}

/// [(stop name, the moving section, stop index)] of every collar's stop.
fn collar_stops(r: &Run) -> Vec<(String, String, usize)> {
    let stops = arr(path(&r.scene, &["scenario", "stops"]));
    r.names("stops")
        .into_iter()
        .enumerate()
        .filter(|(_, n)| n.contains("collar_top"))
        .map(|(j, n)| (n, st(&stops[j], "body_b").to_string(), j))
        .collect()
}

/// The segments' indices whose name starts with `prefix`.
fn segs_with(r: &Run, prefix: &str) -> Vec<usize> {
    r.names("segments")
        .iter()
        .enumerate()
        .filter(|(_, s)| s.starts_with(prefix))
        .map(|(j, _)| j)
        .collect()
}

/// The blade strings' cable names, sorted.
fn string_cables(r: &Run) -> Vec<String> {
    let mut c: Vec<String> = r
        .names("segments")
        .iter()
        .filter(|s| s.starts_with("S_"))
        .map(|s| s.split(':').next().unwrap().to_string())
        .collect();
    c.sort();
    c.dedup();
    c
}

/// Each drum cable's path (m, per frame): its drum node's wound length plus
/// its first two segments (_`drum_paths`).
fn drum_paths(r: &Run) -> Vec<(String, Vec<f64>)> {
    let wound = r.a("wound");
    r.names("drums")
        .iter()
        .enumerate()
        .map(|(i, dn)| {
            let cab = dn.split(':').next().unwrap().to_string();
            let l0 = colv(r, "length", "segments", &format!("{cab}:0"));
            let l1 = colv(r, "length", "segments", &format!("{cab}:1"));
            let p = (0..wound.rows)
                .map(|k| wound.at(k, i) + l0[k] + l1[k])
                .collect();
            (cab, p)
        })
        .collect()
}

/// The sum of a row's columns `ks` of `array`.
fn row_sum(r: &Run, array: &str, i: usize, ks: &[usize]) -> f64 {
    ks.iter().map(|&j| r.a(array).at(i, j)).sum()
}

/// The largest of `array`'s columns `ks` over the frames where `mask` holds.
fn max_masked(r: &Run, array: &str, mask: &[bool], ks: &[usize]) -> f64 {
    r.a(array).max_over(mask, ks)
}

fn all_cols(r: &Run, array: &str) -> Vec<usize> {
    (0..r.a(array).cols).collect()
}

/// `level5.drum_path`: the design's own geometry of a winding, in the scene
/// at `scene` (an export at one extension), worked from the exported nodes
/// and poses alone - the take-off on the drum's helix, the free span to the
/// fairlead round's tangent point, the round's arc unrolled straight
/// across the cylinder, the span on to node 2, the two tangent points
/// found together by alternating them to 1e-12 m.  (wound, free, xs): the
/// helix from the anchor to the take-off, the rest to node 2 (m), the
/// helix's length a radian (m).
#[expect(
    clippy::many_single_char_names,
    reason = "a test's quantities, named as in its derivation"
)]
#[expect(
    clippy::too_many_lines,
    reason = "one procedure in the order of the original it ports; split, its parts would pass most of its locals between them"
)]
fn drum_path(scene: &Json, cable: &str) -> (f64, f64, f64) {
    let pose = |name: &str| -> ([[f64; 3]; 3], [f64; 3]) {
        let b = body(scene, name);
        let q = nums(path(b, &["quaternion"]));
        let (x, y, z, w) = (q[0], q[1], q[2], q[3]);
        let m = [
            [
                1.0 - 2.0 * (y * y + z * z),
                2.0 * (x * y - z * w),
                2.0 * (x * z + y * w),
            ],
            [
                2.0 * (x * y + z * w),
                1.0 - 2.0 * (x * x + z * z),
                2.0 * (y * z - x * w),
            ],
            [
                2.0 * (x * z - y * w),
                2.0 * (y * z + x * w),
                1.0 - 2.0 * (x * x + y * y),
            ],
        ];
        (m, v3(path(b, &["position"])))
    };
    let mv = |m: &[[f64; 3]; 3], v: [f64; 3]| [dot(m[0], v), dot(m[1], v), dot(m[2], v)];
    let cab = arr(path(scene, &["tendons", "cables"]))
        .iter()
        .find(|c| st(c, "name") == cable)
        .unwrap_or_else(|| panic!("no cable {cable}"));
    let nodes = arr(path(cab, &["nodes"]));
    let (dn, wn, n2) = (&nodes[0], &nodes[1], &nodes[2]);
    assert!(
        st(dn, "type") == "drum"
            && st(wn, "type") == "wrap"
            && ["via", "end"].contains(&st(n2, "type")),
        "{cable}"
    );
    let (rd, pd) = pose(st(dn, "body"));
    let a = mv(&rd, v3(path(dn, &["axis"])));
    let e1 = mv(&rd, v3(path(dn, &["ref"])));
    let e2 = cross(a, e1);
    let c = add(pd, mv(&rd, v3(path(dn, &["point"]))));
    let (r, cz) = (
        num(path(dn, &["radius"])),
        num(path(dn, &["pitch"])) / (2.0 * PI),
    );
    let xs = r.hypot(cz);
    let (anchor, wound, z0) = (
        num(path(dn, &["anchor"])),
        num(path(dn, &["wound"])),
        num(path(dn, &["z"])),
    );
    let (rw, pw) = pose(st(wn, "body"));
    let cw = add(pw, mv(&rw, v3(path(wn, &["point"]))));
    let aw = mv(&rw, v3(path(wn, &["axis"])));
    let rr = num(path(wn, &["radius"]));
    let f1 = cross(
        aw,
        if aw[2].abs() < 0.9 {
            [0.0, 0.0, 1.0]
        } else {
            [1.0, 0.0, 0.0]
        },
    );
    let f1 = scale(1.0 / norm(f1), f1);
    let f2 = cross(aw, f1);
    let (r2, p2) = pose(st(n2, "body"));
    let bpt = add(p2, mv(&r2, v3(path(n2, &["point"]))));
    let takeoff = |p: [f64; 3]| -> (f64, [f64; 3]) {
        let d = sub(p, c);
        let (x, y) = (dot(d, e1), dot(d, e2));
        let rho = x.hypot(y);
        let mut psi = y.atan2(x) - (r / rho).acos(); // the span leaves along +d/dpsi
        // the turn: the one nearest the exporter's wound hint (the format's `wound`)
        let k = ((anchor + wound - psi) / (2.0 * PI)).round_ties_even();
        psi += 2.0 * PI * k;
        let xp = add(
            add(c, scale(r, add(scale(psi.cos(), e1), scale(psi.sin(), e2)))),
            scale(z0 + cz * (psi - anchor), a),
        );
        (psi, xp)
    };
    let wrap = |p: [f64; 3]| -> ([f64; 3], f64) {
        let (da, db) = (sub(p, cw), sub(bpt, cw));
        let (xa, ya, za) = (dot(da, f1), dot(da, f2), dot(da, aw));
        let (xb, yb, zb) = (dot(db, f1), dot(db, f2), dot(db, aw));
        let (ra, rb) = (xa.hypot(ya), xb.hypot(yb));
        let tin = ya.atan2(xa) + (rr / ra).acos();
        let tout = yb.atan2(xb) - (rr / rb).acos();
        let dth = (tout - tin).rem_euclid(2.0 * PI);
        let (ha, hb) = ((ra * ra - rr * rr).sqrt(), (rb * rb - rr * rr).sqrt());
        let flat = ha + rr * dth + hb;
        let zi = za + (zb - za) * ha / flat;
        let t = add(
            add(
                cw,
                scale(rr, add(scale(tin.cos(), f1), scale(tin.sin(), f2))),
            ),
            scale(zi, aw),
        );
        (t, flat.hypot(zb - za))
    };
    let mut p = cw;
    for _ in 0..200 {
        let (psi, x) = takeoff(p);
        let (t, rest) = wrap(x);
        let done = norm(sub(t, p)) < 1e-12;
        p = t;
        if done {
            return (xs * (psi - anchor), rest, xs);
        }
    }
    panic!("{cable}: the tangent points did not converge");
}

/// The design's geometric payout (barrel, +) / intake (hub, -) of `cab`
/// from f0's lay to f1's: sg ((wound + free) at f0 - at f1).
fn geo_of(lay0: &Json, lay1: &Json, cab: &str) -> f64 {
    let (w0, f0, _) = drum_path(lay0, cab);
    let (w1, f1, _) = drum_path(lay1, cab);
    (w0 + f0) - (w1 + f1)
}

/// The freeze's `drum_path` figures (at f 0 and 1) against this port's, on
/// the lay scenes: 1e-12 m (the two computations in floating point).
fn check_drum_paths(x: &R5) {
    for f in ["0", "1"] {
        let sc = read_json(&lay(f));
        for (cab, v) in obj(path(&x.ex, &["drum_path", f])) {
            let (w, fr, xs) = drum_path(&sc, cab);
            for (k, a) in [("wound", w), ("free", fr), ("xs", xs)] {
                let b = num(path(v, &[k]));
                assert!(
                    (a - b).abs() < 1e-12,
                    "drum_path f {f} {cab} {k}: {a:e} here, {b:e} as frozen"
                );
            }
        }
    }
}

/// The first time from frame i0 on that g closes to tol (linear between
/// the frames that straddle it), or None (_cross).
fn cross_time(t: &[f64], g: &[f64], i0: usize, tol: f64) -> Option<f64> {
    let k = (i0..g.len()).find(|&k| g[k] < tol)?;
    if k == 0 || g[k - 1] < tol {
        return Some(t[k]);
    }
    Some(t[k - 1] + (t[k] - t[k - 1]) * (g[k - 1] - tol) / (g[k - 1] - g[k]))
}

/// The push's frames (just before it, the last under the whole push, after).
#[derive(Clone, Copy, Debug)]
struct PushFr {
    pre: usize,
    held: usize,
    after: usize,
}

/// A cycle's phases (_phases / _`cycle_phases`).
#[derive(Clone, Debug)]
struct Ph {
    t_on: f64,
    off1: f64,
    press: f64,
    off2: f64,
    t_lock: Option<f64>,
    t_home: Option<f64>,
    t_slow: Option<f64>,
    ext: Vec<bool>,
    ret: Vec<bool>,
    drum: usize,
    way: f64,
    i_on: usize,
    i_off1: usize,
    i_end: usize,
    lock_i: usize,
    home_i: [usize; 2],
    push: Option<PushFr>,
}

/// The phases of one cycle from the scene's schedule (the motor's start
/// `t_on`, its power-offs, the press) and the run's stops: the lock's and
/// home's arrivals, the cruises, the slow approach's start.
fn phases(x: &R5, t_on: f64, off1: f64, press: f64, off2: f64, t_end: Option<f64>) -> Ph {
    let r = &x.run;
    let t = &r.t;
    let tol = seat_gap(r);
    let lock_i = r.idx("stops", "A.land_bottom|B.collar_top");
    let home_i = [
        r.idx("stops", "Foot.lip_top|B.base"),
        r.idx("stops", "A.top|F.tip_under"),
    ];
    let i_on = searchsorted(t, t_on);
    let i_press = searchsorted(t, press);
    let gap = |j: usize| r.a("stop_gap").col(j);
    let t_lock = cross_time(t, &gap(lock_i), i_on, tol);
    let homes: Vec<f64> = home_i
        .iter()
        .filter_map(|&j| cross_time(t, &gap(j), i_press, tol))
        .collect();
    let t_home = homes.iter().copied().reduce(f64::min);
    let drum = body(&r.scene, "Drum");
    let jz = nums(&arr(path(drum, &["inertia"]))[2])[2];
    let mot = arr(path(&r.scene, &["drives"]))
        .iter()
        .find(|d| st(d, "type") == "motor")
        .expect("a motor");
    let tau_m = jz * num(path(mot, &["noload_speed"])) / num(path(mot, &["stall_torque"]));
    let k = r.idx("dofs", "Drum");
    let pos: Vec<f64> = r
        .dof("q", "Drum")
        .iter()
        .map(|q| q / x.motor("rad_per_count"))
        .collect();
    let (accel, full, ledge, ramp) = (
        x.motor("accel"),
        x.motor("FULL_TRAVEL_COUNTS"),
        x.motor("LEDGE_WINDOW_COUNTS"),
        x.motor("RAMP_COUNTS"),
    );
    let ext = (0..t.len())
        .map(|i| {
            t[i] > t_on + accel + SETTLE_TAU * tau_m
                && pos[i] < full - ledge - ramp
                && t[i] < t_lock.unwrap_or(off1)
        })
        .collect();
    let ret = (0..t.len())
        .map(|i| {
            t[i] > press + accel + SETTLE_TAU * tau_m
                && pos[i] > 2.0 * ramp
                && t[i] < t_home.unwrap_or(off2)
        })
        .collect();
    let approach: Vec<f64> = pos
        .iter()
        .map(|p| p - x.motor("HOME_APPROACH_COUNTS"))
        .collect();
    let t_slow = cross_time(t, &approach, i_press, 0.0);
    let last = |v: f64| searchsorted(t, v - 1e-12) - 1;
    let i_end = t_end.map_or(t.len() - 1, last);
    Ph {
        t_on,
        off1,
        press,
        off2,
        t_lock,
        t_home,
        t_slow,
        ext,
        ret,
        drum: k,
        way: x.motor("way"),
        i_on,
        i_off1: searchsorted(t, off1) - 1,
        i_end,
        lock_i,
        home_i,
        push: None,
    }
}

/// _phases: one cycle's, from the exporter's motor schedule.
fn cycle_phases(x: &R5) -> Ph {
    let off = nums(path(x.ans(), &["motor", "power_off"]));
    phases(x, x.motor("settle"), off[0], x.motor("press"), off[1], None)
}

/// _`cycle_phases`: each cycle's of a rung 5.4 run, with its push's frames.
fn cycles_phases(x: &R5) -> Vec<Ph> {
    let cyc = arr(path(x.ans(), &["cycles"]));
    let t = &x.run.t;
    let last = |v: f64| searchsorted(t, v - 1e-12) - 1;
    (0..cyc.len())
        .map(|n| {
            let c = &cyc[n];
            let g = |k: &str| num(path(c, &[k]));
            let t_end = (n + 1 < cyc.len()).then(|| num(path(&cyc[n + 1], &["t_on"])));
            let mut ph = phases(x, g("t_on"), g("off1"), g("press"), g("off2"), t_end);
            let pz = path(c, &["push"]);
            ph.push = Some(PushFr {
                pre: last(num(path(pz, &["t_on"]))),
                held: last(num(path(pz, &["t_off"]))),
                after: last(g("press")),
            });
            ph
        })
        .collect()
}

/// (home at the run's frame i): {gap: per stop, force: per stop, rise:
/// per section, T: per segment}.
struct Home {
    gap: Vec<f64>,
    force: Vec<f64>,
    rise: Vec<(String, f64)>,
    tension: Vec<f64>,
}

fn home_at(x: &R5, i: usize) -> Home {
    let r = &x.run;
    Home {
        gap: r.a("stop_gap").row(i).to_vec(),
        force: r.a("stop_force").row(i).to_vec(),
        rise: rise(x).into_iter().map(|(k, v)| (k, v[i])).collect(),
        tension: r.a("tension").row(i).to_vec(),
    }
}

impl Home {
    fn flush(&self) -> Vec<(String, f64)> {
        let b = self.rise[0].1;
        self.rise[1..]
            .iter()
            .map(|(k, v)| (format!("flush_{k}"), v - b))
            .collect()
    }
}

/// An ordered reading {name: value}.
type Reading = Vec<(String, f64)>;

fn rv(r: &Reading, k: &str) -> f64 {
    r.iter()
        .find(|(n, _)| n == k)
        .unwrap_or_else(|| panic!("no reading {k}"))
        .1
}

/// _reading: the cycle's readings that a step can move.
fn reading(x: &R5, ph: &Ph) -> Reading {
    let r = &x.run;
    let t = &r.t;
    let h = home_at(x, r.t.len() - 1);
    let tau: Vec<f64> = r
        .a("drive")
        .col(ph.drum)
        .iter()
        .map(|v| v * ph.way)
        .collect();
    let (t_lock, t_home, t_slow) = (ph.t_lock.unwrap(), ph.t_home.unwrap(), ph.t_slow.unwrap());
    let lock: Vec<bool> = t.iter().map(|&v| v >= t_lock && v <= ph.off1).collect();
    let home: Vec<bool> = t.iter().map(|&v| v >= t_home).collect();
    let tc = all_cols(r, "tension");
    let mut out: Reading = vec![
        ("extension".into(), t_lock - ph.t_on),
        ("retraction".into(), t_home - ph.press),
        ("to_slow".into(), t_slow - ph.press),
        ("slow".into(), t_home - t_slow),
        ("tau_run".into(), mean(&pick(&tau, &ph.ext))),
        ("tau_retract".into(), -mean(&pick(&tau, &ph.ret))),
        ("lip".into(), h.gap[ph.home_i[0]]),
        ("tip_force".into(), h.force[ph.home_i[1]]),
        ("peak_lock".into(), max_masked(r, "tension", &lock, &tc)),
        ("peak_home".into(), max_masked(r, "tension", &home, &tc)),
    ];
    out.extend(h.flush());
    out
}

/// _`cycle_reading`: one cycle's of a rung 5.4 run.
#[expect(
    clippy::many_single_char_names,
    reason = "a test's quantities, named as in its derivation"
)]
fn cycle_reading(x: &R5, c: &Ph) -> Reading {
    let r = &x.run;
    let i = c.i_end;
    let h = home_at(x, i);
    let tau: Vec<f64> = r.a("drive").col(c.drum).iter().map(|v| v * c.way).collect();
    let mut out: Reading = vec![
        ("extension".into(), c.t_lock.unwrap() - c.t_on),
        ("retraction".into(), c.t_home.unwrap() - c.press),
        ("tau_run".into(), mean(&pick(&tau, &c.ext))),
        ("tau_retract".into(), -mean(&pick(&tau, &c.ret))),
        ("lip".into(), h.gap[c.home_i[0]]),
        ("tip_force".into(), h.force[c.home_i[1]]),
    ];
    out.extend(h.flush());
    out
}

/// The explained hub unwrap (`test_5_2_routes`): `route_unwrap` on an `ACE_i`
/// drum node 0 on the Drum, inside a retraction, by under the cord's diameter.
fn explained_unwrap(e: &Event, d_cord: f64, in_retraction: impl Fn(f64) -> bool) -> bool {
    e.monitor == "route_unwrap"
        && e.cable.as_deref().is_some_and(|c| c.starts_with("ACE_"))
        && e.body.as_deref() == Some("Drum")
        && e.num("node") == Some(0.0)
        && in_retraction(e.t)
        && e.num("wound").unwrap_or(1.0).abs() < d_cord
}

fn d_cord(r: &Run) -> f64 {
    num(path(cable0(&r.scene), &["diameter"]))
}

/// The lock at frame k: B on its land within `tol` and loaded; every
/// collar above off its land by `lock_take_up`'s S (`tk`) within
/// `SEAT_TAKEUP_TOL`, carrying nothing.  The failures' names.
#[expect(
    clippy::many_single_char_names,
    reason = "a test's quantities, named as in its derivation"
)]
fn lock_two_sided(x: &R5, k: usize, tk: &Json, label: &str) -> Vec<String> {
    let r = &x.run;
    let tol = seat_gap(r);
    let mut bad = Vec::new();
    for (name, sec, j) in collar_stops(r) {
        let (g, f) = (r.a("stop_gap").at(k, j), r.a("stop_force").at(k, j));
        if sec == "B" {
            println!(
                "  {label} lock (t {:.3} s): {name} gap {:.4} mm, force {f:.3} N (seated)",
                r.t[k],
                g * 1e3
            );
            if !(g < tol && f > 0.0) {
                bad.push(name);
            }
            continue;
        }
        let s = num(path(tk, &[&sec, "S"]));
        println!(
            "  {label} lock: {name} gap {:.4} mm, force {f:.3} N; predicted S {:.4}: {:+.1} %",
            g * 1e3,
            s * 1e3,
            (g / s - 1.0) * 100.0
        );
        if !((g - s).abs() < SEAT_TAKEUP_TOL * s && f.abs() < NO_LOAD) {
            bad.push(name);
        }
    }
    bad
}

/// The drum's stroke angle (rad): `routes.drum_angle(L, 1)` less `(L, 0)`.
fn stroke_angle() -> f64 {
    let d = design();
    (num(path(&d, &["drum_angle_deg", "1"])) - num(path(&d, &["drum_angle_deg", "0"]))).to_radians()
}

/// (i, w): the frame in `range` before the drum has turned `ang`, and the
/// weight to it (_`f1_frame`).
fn f1_frame(q: &[f64], way: f64, ang: f64, range: std::ops::Range<usize>) -> (usize, f64) {
    let i = range
        .clone()
        .find(|&k| way * q[k] >= ang.abs())
        .expect("the drum turns the stroke")
        - 1;
    (i, (ang.abs() - way * q[i]) / (way * (q[i + 1] - q[i])))
}

fn at(v: &[f64], i: usize, w: f64) -> f64 {
    v[i] + w * (v[i + 1] - v[i])
}

/// The A.2 windings at the drum's stroke angle (frame i, weight w) from
/// frame i0: each winding against mechanics' and the geometry's.  Failures.
fn windings_check(x: &R5, i0: usize, i: usize, w: f64, label: &str) -> Vec<String> {
    let r = &x.run;
    let (lay0, lay1) = (read_json(&lay("0")), read_json(&lay("1")));
    let mut bad = Vec::new();
    for (cab, p) in drum_paths(r) {
        let kind = cab.split('_').next().unwrap();
        let sg = if kind == "S" { 1.0 } else { -1.0 };
        let geo = sg * geo_of(&lay0, &lay1, &cab);
        let got = sg * (p[i0] - at(&p, i, w));
        let mech = if kind == "S" {
            x.l("drum_payout")
        } else {
            x.l("drive_intake")
        } * 1e-3;
        println!(
            "  {label}{cab}: run {:.4} mm; mechanics {:.4} ({:+.4}); geometry {:.4} ({:+.4})",
            got * 1e3,
            mech * 1e3,
            (got - mech) * 1e3,
            geo * 1e3,
            (got - geo) * 1e3
        );
        if (got - mech).abs() >= WINDING_TOL {
            bad.push(format!("{cab} mechanics"));
        }
        if (got - geo).abs() >= WINDING_TOL {
            bad.push(format!("{cab} geometry"));
        }
    }
    bad
}

/// Each string's slack (rest less length over its segments) at (i, w).
#[expect(
    clippy::many_single_char_names,
    reason = "a test's quantities, named as in its derivation"
)]
fn string_slacks(r: &Run, i: usize, w: f64) -> Vec<(String, f64)> {
    string_cables(r)
        .into_iter()
        .map(|cab| {
            let ks = segs_with(r, &format!("{cab}:"));
            let s: Vec<f64> = (0..r.t.len())
                .map(|k| row_sum(r, "rest", k, &ks) - row_sum(r, "length", k, &ks))
                .collect();
            let v = if w == 0.0 { s[i] } else { at(&s, i, w) };
            (cab, v)
        })
        .collect()
}

/// mechanics' `chain_peak` against the run's chains at frame i: {chain: got / want - 1}.
fn chains_at(x: &R5, i: usize) -> Vec<(String, f64, f64)> {
    let r = &x.run;
    let ans = x.ans();
    obj(path(&x.ex, &["layout", "chain_peak"]))
        .iter()
        .map(|(ch, want)| {
            let mut got: f64 = 0.0;
            for (cab, runs) in obj(path(ans, &["runs"])) {
                for (j, u) in arr(runs).iter().enumerate() {
                    if u.as_str().unwrap().split('#').next() == Some(ch.as_str()) {
                        got = got.max(colv(r, "tension", "segments", &format!("{cab}:{j}"))[i]);
                    }
                }
            }
            (ch.clone(), got, num(want))
        })
        .collect()
}

/// The largest |v| of frame i (_settled).
fn settled(r: &Run, i: usize) -> f64 {
    amax(r.a("v").row(i))
}

/// The cords' working strength (`string_break_strength` / safety factor).
fn working_strength(x: &R5) -> f64 {
    x.p("string_break_strength") / x.p("string_safety_factor")
}

// == rung 5.1 =========================================================================================

fn mk2_run() -> Option<R5> {
    single("stroke")
}

/// The index of the last frame of the prescribed stroke.
fn stroke_end(x: &R5) -> usize {
    let te = num(path(x.ans(), &["stroke", "t_end"]));
    x.run.t.iter().rposition(|&t| t <= te + 1e-12).unwrap()
}

/// {cable: {role: span length (m)}} at f (the freeze's `lengths_f0` / _f1).
fn lengths<'a>(ex: &'a Json, f: &str) -> impl Fn(&str, &str) -> f64 + 'a {
    let l = path(ex, &[&format!("lengths_f{f}")]);
    move |cab, role| num(path(l, &[cab, role]))
}

#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "a test's quantities, named as in its derivation"
)]
#[expect(
    clippy::too_many_lines,
    reason = "one procedure in the order of the original it ports; split, its parts would pass most of its locals between them"
)]
fn test_5_1_cascade() {
    let Some(x) = mk2_run() else { return };
    let r = &x.run;
    let ans = x.ans();
    let z = rise(&x);
    let off = in_step(&z);
    let i = argmax(&off);
    println!(
        "\n  in step: worst {:.4} mm at t {:.4} s",
        off[i] * 1e3,
        r.t[i]
    );
    assert!(vmax(&off) < IN_STEP);
    let e = stroke_end(&x);
    let (l0, l1) = (lengths(&x.ex, "0"), lengths(&x.ex, "1"));
    let ea = num(path(cable0(&r.scene), &["EA"]));
    let secs = x.secs();
    let cruise: Vec<bool> = (0..r.t.len()).map(|k| k <= e).collect();
    let roles = |cab: &str| -> Vec<String> {
        arr(path(ans, &["roles", cab]))
            .iter()
            .map(|v| v.as_str().unwrap().to_string())
            .collect()
    };
    let run_of = |cab: &str| -> Vec<(String, String)> {
        roles(cab)
            .into_iter()
            .zip(
                arr(path(ans, &["runs", cab]))
                    .iter()
                    .map(|v| v.as_str().unwrap().to_string()),
            )
            .collect()
    };
    let tmax = |cab: &str, rl: &[String]| -> f64 {
        let all = roles(cab);
        rl.iter()
            .map(|ro| {
                let j = all.iter().position(|a| a == ro).unwrap();
                max_masked(
                    r,
                    "tension",
                    &cruise,
                    &[r.idx("segments", &format!("{cab}:{j}"))],
                )
            })
            .fold(f64::NEG_INFINITY, f64::max)
    };
    let drive: Vec<String> = run_of("ACE_0")
        .into_iter()
        .filter(|(_, u)| u == "drive#0")
        .map(|(ro, _)| ro)
        .collect();
    let mut want: Vec<(String, f64)> = vec![("B".into(), x.l("travel") * 1e-3)];
    let mut tol: Vec<(String, f64)> = vec![(
        "B".into(),
        tmax("ACE_0", &drive) / ea * drive.iter().map(|d| l0("ACE_0", d)).sum::<f64>() / 2.0,
    )];
    let mut take: Vec<(String, f64)> = Vec::new();
    let g = |v: &[(String, f64)], k: &str| v.iter().find(|(n, _)| n == k).unwrap().1;
    for k in 2..secs.len() {
        let (lo, hi) = (&secs[k - 2], &secs[k]);
        let cab = if k % 2 == 0 { "ACE_0" } else { "BDF_0" };
        let rl: Vec<String> = run_of(cab)
            .into_iter()
            .filter(|(_, u)| *u == format!("{lo}{hi}#0"))
            .map(|(ro, _)| ro)
            .collect();
        let tk = rl.iter().map(|ro| l0(cab, ro)).sum::<f64>()
            - rl.iter().map(|ro| l1(cab, ro)).sum::<f64>();
        take.push((hi.clone(), tk));
        let prev = if k == 2 {
            "B".to_string()
        } else {
            format!("{}-{}", secs[k - 1], secs[k - 2])
        };
        let key = format!("{hi}-{}", secs[k - 1]);
        let w = g(&want, &prev) - tk;
        let t = g(&tol, &prev) + tmax(cab, &rl) / ea * rl.iter().map(|ro| l0(cab, ro)).sum::<f64>();
        want.push((key.clone(), w));
        tol.push((key, t));
    }
    let mut got: Vec<(String, f64)> = vec![("B".into(), zof(&z, "B")[e])];
    for k in 2..secs.len() {
        got.push((
            format!("{}-{}", secs[k], secs[k - 1]),
            zof(&z, &secs[k])[e] - zof(&z, &secs[k - 1])[e],
        ));
    }
    for (k, w) in &want {
        let tk = take
            .iter()
            .find(|(n, _)| Some(n.as_str()) == k.split('-').next())
            .map_or(0.0, |v| v.1);
        println!(
            "  stroke's end {k}: {:.4} mm, predicted {:.4} (take-up {:.4}), within {:.4}: {:+.4}",
            g(&got, k) * 1e3,
            w * 1e3,
            tk * 1e3,
            g(&tol, k) * 1e3,
            (g(&got, k) - w) * 1e3
        );
    }
    for (k, w) in &want {
        assert!((g(&got, k) - w).abs() < g(&tol, k), "{k}");
    }
    let t0 = num(path(ans, &["stroke", "t0"]));
    let pre: Vec<bool> = r.t.iter().map(|&t| t < t0 - 1e-12).collect();
    let moved = z
        .iter()
        .map(|(_, v)| amax(&pick(v, &pre)))
        .fold(0.0, f64::max);
    assert!(moved < 1e-9);
}

#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "a test's quantities, named as in its derivation"
)]
fn test_5_1_seat() {
    let Some(x) = mk2_run() else { return };
    let r = &x.run;
    let tk = path(&x.ex, &["lock_take_up"]);
    let n = r.t.len() - 1;
    let mut bad = Vec::new();
    for (name, sec, j) in collar_stops(r) {
        let (g, f) = (r.a("stop_gap").at(n, j), r.a("stop_force").at(n, j));
        if sec == "B" {
            println!("\n  {name}: gap {:.4} mm, force {f:.3} N (seated)", g * 1e3);
            if !(g < SEAT_GAP && f > 0.0) {
                bad.push(name);
            }
            continue;
        }
        let s = num(path(tk, &[&sec, "S"]));
        println!(
            "  {name}: gap {:.4} mm, force {f:.3} N; predicted S {:.4} (hop {:.4} + stretch {:.4} a stage): {:+.1} %",
            g * 1e3,
            s * 1e3,
            num(path(tk, &[&sec, "hop"])) * 1e3,
            num(path(tk, &[&sec, "stretch"])) * 1e3,
            (g / s - 1.0) * 100.0
        );
        // one-sided (SEAT_PLAY_MAX): standing off and the play never larger than predicted
        if !((0.0..=SEAT_PLAY_MAX * s).contains(&g) && f.abs() < NO_LOAD) {
            bad.push(name);
        }
    }
    assert!(bad.is_empty(), "the lock not as designed: {bad:?}");
}

/// Variant `lock_shim` (run with `--no-check`: ruling 3, the module's doc).
#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "a test's quantities, named as in its derivation"
)]
fn test_5_1_lock_shim() {
    let Some(x) = single("stroke_lock_shim") else {
        return;
    };
    let r = &x.run;
    let tol = seat_gap(r);
    let n = r.t.len() - 1;
    println!(
        "\n  {LOCK_SHIM} (run with --no-check: its collar_top guides are off the meshes, refused by design)"
    );
    let mut bad = Vec::new();
    for (name, _, j) in collar_stops(r) {
        let (g, f) = (r.a("stop_gap").at(n, j), r.a("stop_force").at(n, j));
        println!("  {name}: gap {:.4} mm, force {f:.3} N", g * 1e3);
        if g >= tol {
            bad.push(name);
        }
    }
    assert!(
        bad.is_empty(),
        "collars off their stops at the lock (gap over {:.4} mm): {bad:?}",
        tol * 1e3
    );
}

#[test]
fn test_5_1_windings() {
    let Some(x) = mk2_run() else { return };
    check_drum_paths(&x);
    let e = stroke_end(&x);
    let bad = windings_check(&x, 0, e, 0.0, "");
    assert!(bad.is_empty(), "{bad:?}");
}

#[test]
fn test_5_1_string_slack() {
    let Some(x) = mk2_run() else { return };
    let r = &x.run;
    let e = stroke_end(&x);
    let st_ = path(x.ans(), &["stroke"]);
    let (t0, te) = (num(path(st_, &["t0"])), num(path(st_, &["t_end"])));
    // the extension's frames after its start (rung S.1, GOAL.md v1.4 rule 5): the frame at t0
    // is the strings at their lay, run_hub_tension x STRING_SLACK to 4e-10 N (by the exporter's
    // design), before the stroke has moved; the summed clock put that frame at
    // 0.019999999999999976 s and so outside `t >= t0` by its roundoff, the counted one at
    // 0.02 s exactly.  As the lock's window below, from its start exclusive.
    let ext: Vec<bool> = r.t.iter().map(|&t| t > t0 && t <= te).collect();
    let ts = max_masked(r, "tension", &ext, &segs_with(r, "S_"));
    let hub = x.l("run_hub_tension");
    println!(
        "\n  strings through the extension: at most {:.3} mN (bound {:.3})",
        ts * 1e3,
        STRING_SLACK * hub * 1e3
    );
    let z = rise(&x);
    let secs = x.secs();
    let short = (x.l("n") - 1.0) * x.l("travel") * 1e-3 - zof(&z, secs.last().unwrap())[e];
    let bias = x.l("string_bias");
    let mut bad = Vec::new();
    for (cab, slack) in string_slacks(r, e, 0.0) {
        println!(
            "  {cab} slack at the stroke's end {:.4} mm, L.string_bias {bias:.4} ({:+.4}; the tip short of 5 x L.travel {:.4})",
            slack * 1e3,
            (slack - bias * 1e-3) * 1e3,
            short * 1e3
        );
        if (slack - bias * 1e-3).abs() >= BIAS_TOL {
            bad.push(cab);
        }
    }
    assert!(ts < STRING_SLACK * hub);
    assert!(bad.is_empty(), "{bad:?}");
}

#[test]
fn test_5_1_routes() {
    let Some(x) = mk2_run() else { return };
    for e in x.run.events.iter().take(12) {
        println!("  {e:?}");
    }
    assert!(x.run.events.is_empty());
}

#[test]
fn test_5_1_runtime() {
    let Some(x) = mk2_run() else { return };
    let r = &x.run;
    println!(
        "\n  mk2 as designed: {} steps, {} frames; wall {:.1} s (start checks and span checks included), span checks {} in {:.1} s; \
         Newton {}, halvings {}",
        r.steps, r.frames, r.wall, r.route_checks, r.route_cpu, r.newton, r.halvings
    );
    assert!(r.wall < RUNTIME_CPU);
}

// == rung 5.2 =========================================================================================

fn cycle_run() -> Option<(R5, Ph)> {
    let x = single("cycle")?;
    let ph = cycle_phases(&x);
    Some((x, ph))
}

fn cycle_half_run() -> Option<(R5, Ph)> {
    let x = single("cycle_h0.5ms")?;
    let ph = cycle_phases(&x);
    Some((x, ph))
}

/// The scene's step (tendons.settings.step).
fn scene_step(r: &Run) -> f64 {
    num(path(&r.scene, &["tendons", "settings", "step"]))
}

#[test]
#[expect(
    clippy::float_cmp,
    reason = "a value read back or computed by the same arithmetic must equal its expectation to the bit"
)]
fn test_5_2_cascade() {
    let Some((x, ph)) = cycle_run() else { return };
    assert_eq!(scene_step(&x.run), CYCLE_STEP);
    let z = rise(&x);
    let off = in_step(&z);
    let i = argmax(&off);
    println!(
        "\n  in step: worst {:.4} mm at t {:.4} s",
        off[i] * 1e3,
        x.run.t[i]
    );
    let bad = lock_two_sided(&x, ph.i_off1, path(&x.ex, &["lock_take_up_joint_drag"]), "");
    assert!(vmax(&off) < IN_STEP);
    assert!(bad.is_empty(), "the lock not as designed: {bad:?}");
}

#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "a test's quantities, named as in its derivation"
)]
fn test_5_2_windings() {
    let Some((x, ph)) = cycle_run() else { return };
    let r = &x.run;
    check_drum_paths(&x);
    let q = r.dof("q", "Drum");
    let (i, w) = f1_frame(&q, ph.way, stroke_angle(), 0..q.len());
    let mut bad = windings_check(&x, 0, i, w, "");
    let ext: Vec<bool> =
        r.t.iter()
            .map(|&t| t > ph.t_on && t <= ph.t_lock.unwrap())
            .collect();
    let ts = max_masked(r, "tension", &ext, &segs_with(r, "S_"));
    let hub = x.l("run_hub_tension");
    println!(
        "  strings from the motor's start to the lock's arrival: at most {:.3} mN (bound {:.3})",
        ts * 1e3,
        STRING_SLACK * hub * 1e3
    );
    let bias = x.l("string_bias");
    for (cab, slack) in string_slacks(r, i, w) {
        println!(
            "  {cab} slack at L.turns {:.4} mm, L.string_bias {bias:.4} ({:+.4})",
            slack * 1e3,
            (slack - bias * 1e-3) * 1e3
        );
        if (slack - bias * 1e-3).abs() >= BIAS_TOL {
            bad.push(format!("{cab} bias"));
        }
    }
    assert!(ts < STRING_SLACK * hub);
    assert!(bad.is_empty(), "{bad:?}");
}

#[test]
fn test_5_2_statics() {
    let Some((x, ph)) = cycle_run() else { return };
    let r = &x.run;
    let tau: Vec<f64> = r
        .a("drive")
        .col(ph.drum)
        .iter()
        .map(|v| v * ph.way)
        .collect();
    let t_ext = mean(&pick(&tau, &ph.ext));
    let t_ret = -mean(&pick(&tau, &ph.ret));
    let tc = all_cols(r, "tension");
    let peak_run = max_masked(r, "tension", &ph.ext, &tc);
    let want_peak = x.l("run_chain_tension").max(x.l("run_hub_tension"));
    let peak = r.a("tension").max();
    let (jr, jc) = r.a("tension").argmax();
    let lim = x.l("motor_torque_limit");
    let (run_t, ret_t) = (x.l("drum_torque_run"), x.l("drum_torque_retract"));
    println!(
        "\n  extension cruise {} frames: torque {t_ext:.5} N m; mechanics' L.drum_torque_run {run_t:.5} ({:+.1} %)",
        ph.ext.iter().filter(|b| **b).count(),
        (t_ext / run_t - 1.0) * 100.0
    );
    println!(
        "  retraction cruise: torque {t_ret:+.5} N m; L.drum_torque_retract {ret_t:+.5} ({:+.1} %)",
        (t_ret / ret_t - 1.0) * 100.0
    );
    println!(
        "  cruise peak cord {peak_run:.3} N, mechanics' running peak {want_peak:.3} ({:+.1} %); the run's peak {peak:.3} N ({} at t {:.3} s) \
         against L.cord_peak {:.3}",
        (peak_run / want_peak - 1.0) * 100.0,
        r.names("segments")[jc],
        r.t[jr],
        x.l("cord_peak")
    );
    // the motor's own torque only while it is powered (with the power cut the drum's drive is the no-back's)
    let t = &r.t;
    let on: Vec<bool> = t
        .iter()
        .map(|&v| (v > ph.t_on && v <= ph.off1) || (v > ph.press && v <= ph.off2))
        .collect();
    let drive = r.a("drive").col(ph.drum);
    let mpk = amax(&pick(&drive, &on));
    let hold = amax(&pick(&drive, &on.iter().map(|b| !b).collect::<Vec<_>>()));
    println!(
        "  the motor's peak {mpk:.5} N m ({:.1} % of its limit {lim:.5}); the no-back holding {hold:.5} N m",
        mpk / lim * 100.0
    );
    assert!((t_ext / run_t - 1.0).abs() < STAT_TOL);
    assert!((t_ret - ret_t).abs() < STAT_TOL * ret_t.abs());
    assert!((peak_run / want_peak - 1.0).abs() < STAT_TOL);
    assert!(peak < x.l("cord_peak"));
    assert!(mpk <= lim * (1.0 + 1e-12));
}

/// richardson's first order at ratio 2 (the Python's defaults).
fn rich(a: f64, b: f64) -> f64 {
    richardson(a, b, 2.0, 1)
}

#[test]
#[expect(
    clippy::float_cmp,
    reason = "a value read back or computed by the same arithmetic must equal its expectation to the bit"
)]
fn test_5_2_timing() {
    let (Some((x, ph)), Some((y, phy))) = (cycle_run(), cycle_half_run()) else {
        return;
    };
    assert_eq!(scene_step(&y.run), CYCLE_STEP / 2.0);
    let (a, b) = (reading(&x, &ph), reading(&y, &phy));
    let t_ext = rich(rv(&a, "extension"), rv(&b, "extension"));
    let t_ret = rich(rv(&a, "retraction"), rv(&b, "retraction"));
    let (le, lr) = (x.l("extension_time"), x.l("retraction_time"));
    println!(
        "\n  at 1 / 0.5 ms: extension {:.5} / {:.5} s, retraction {:.5} / {:.5} s; converged: extension {t_ext:.4} against \
         {le:.4} ({:+.1} %), retraction {t_ret:.4} against {lr:.4} ({:+.1} %)",
        rv(&a, "extension"),
        rv(&b, "extension"),
        rv(&a, "retraction"),
        rv(&b, "retraction"),
        (t_ext / le - 1.0) * 100.0,
        (t_ret / lr - 1.0) * 100.0
    );
    assert!((t_ext / le - 1.0).abs() < TIME_TOL);
    assert!((t_ret / lr - 1.0).abs() < TIME_TOL);
}

/// The stack's own in-pull at frame i: the exporter's tip loads (their
/// force tables' z at t) and the moving sections' weights.
fn inpull(r: &Run, i: usize, first_row: bool) -> f64 {
    let sc = &r.scene;
    let g = -gravity_z(sc);
    let loads: f64 = arr(path(sc, &["scenario", "loads"]))
        .iter()
        .map(|ld| {
            let rows = arr(path(ld, &["force"]));
            if first_row {
                num(&arr(&rows[0])[3])
            } else {
                let ts: Vec<f64> = rows.iter().map(|row| num(&arr(row)[0])).collect();
                let fz: Vec<f64> = rows.iter().map(|row| num(&arr(row)[3])).collect();
                interp(r.t[i], &ts, &fz)
            }
        })
        .sum();
    let w: f64 = arr(path(sc, &["bodies"]))
        .iter()
        .filter(|b| st(b, "kind") == "slide")
        .map(|b| num(path(b, &["mass"])) * g)
        .sum();
    -loads + w
}

fn gravity_z(sc: &Json) -> f64 {
    v3(path(sc, &["scenario", "gravity"]))[2]
}

#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "a test's quantities, named as in its derivation"
)]
fn test_5_2_home() {
    let (Some((x, ph)), Some((y, phy))) = (cycle_run(), cycle_half_run()) else {
        return;
    };
    let (a, b) = (reading(&x, &ph), reading(&y, &phy));
    let keys: Vec<String> = std::iter::once("lip".to_string())
        .chain(
            a.iter()
                .filter(|(k, _)| k.starts_with("flush"))
                .map(|(k, _)| k.clone()),
        )
        .collect();
    let conv: Vec<(String, f64)> = keys
        .iter()
        .map(|k| (k.clone(), rich(rv(&a, k), rv(&b, k))))
        .collect();
    println!("\n  home (mm)    1 ms    0.5 ms   converged");
    for k in &keys {
        println!(
            "  {k:10} {:9.4} {:9.4} {:9.4}",
            rv(&a, k) * 1e3,
            rv(&b, k) * 1e3,
            rv(&conv, k) * 1e3
        );
    }
    let worst = keys[1..]
        .iter()
        .max_by(|p, q| rv(&conv, p).abs().total_cmp(&rv(&conv, q).abs()))
        .unwrap();
    let mut bad = Vec::new();
    for (z, p) in [(&x, &ph), (&y, &phy)] {
        let r = &z.run;
        let h = home_at(z, r.t.len() - 1);
        let sk = segs_with(r, "S_");
        let ts = sk
            .iter()
            .map(|&j| h.tension[j])
            .fold(f64::NEG_INFINITY, f64::max);
        let held = h.force[p.home_i[0]] + h.force[p.home_i[1]];
        let ip = inpull(r, r.t.len() - 1, true);
        println!(
            "  {} steps: the tip {:.4} mm off A's top ({:.3} N); strings at most {ts:.4} N (LED spring {:.4}); the home stops carry \
             {held:.4} N against the in-pull {ip:.4}",
            r.steps,
            h.gap[p.home_i[1]] * 1e3,
            h.force[p.home_i[1]],
            z.l("spring_force")
        );
        if !(ts < z.l("spring_force") && held <= ip) {
            bad.push(r.steps);
        }
    }
    assert!(rv(&conv, "lip") < HOME_LIP_TOL && rv(&conv, worst).abs() < HOME_FLUSH_TOL);
    assert!(bad.is_empty(), "{bad:?}");
}

#[test]
fn test_5_2_routes() {
    let Some((x, ph)) = cycle_run() else { return };
    let dc = d_cord(&x.run);
    for e in x.run.events.iter().take(12) {
        println!("  {e:?}");
    }
    let other: Vec<&Event> = x
        .run
        .events
        .iter()
        .filter(|e| !explained_unwrap(e, dc, |t| t > ph.press))
        .collect();
    assert!(other.is_empty(), "{other:?}");
}

/// A copy of the L5 scene `name` at step `h`, its mesh paths made absolute,
/// in `dir`.
fn scene_at_step(name: &str, h: f64, dir: &Path) -> PathBuf {
    let src = l5_dir(name).unwrap();
    let mut sc = read_json(&src.join("scene.json"));
    let Json::Object(top) = &mut sc else {
        panic!("a scene")
    };
    for (k, v) in top.iter_mut() {
        if k == "bodies" {
            let Json::Array(bs) = v else { panic!("bodies") };
            for b in bs {
                let Json::Object(kv) = b else {
                    panic!("a body")
                };
                for (bk, bv) in kv.iter_mut() {
                    if let (true, Json::Str(m)) = (bk == "mesh", &*bv) {
                        *bv = Json::Str(src.join(m).canonicalize().unwrap().display().to_string());
                    }
                }
            }
        }
        if k == "tendons" {
            let Json::Object(tk) = v else {
                panic!("tendons")
            };
            let (_, s) = tk
                .iter_mut()
                .find(|(n, _)| n == "settings")
                .expect("settings");
            let Json::Object(sk) = s else {
                panic!("settings")
            };
            sk.iter_mut().find(|(n, _)| n == "step").expect("step").1 = Json::Float(h);
        }
    }
    std::fs::create_dir_all(dir).unwrap();
    let p = dir.join("scene.json");
    std::fs::write(&p, dumps(&sc, &DumpOptions::scene())).unwrap();
    p
}

/// `test_5_2_step`: the design's first `STEP_WINDOW` s at `CYCLE_STEP` and at a
/// fifth of it.  The Python test stepped a solver for `STEP_WINDOW` s; here
/// the binary runs the cycle's scene for `--duration STEP_WINDOW` at each
/// step (the same scene, its step set) and the last frame is read.  (The
/// Python test also turned the route checks off - a speed setting; the
/// checks only read the state.)
#[test]
fn test_5_2_step() {
    let Some(_) = l5_dir("cycle") else { return };
    let tmp = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("l5_step_scenes");
    let dur = STEP_WINDOW.to_string();
    let mut out = Vec::new();
    for (k, h) in [CYCLE_STEP, CYCLE_STEP / 5.0].into_iter().enumerate() {
        let sc = scene_at_step("cycle", h, &tmp.join(k.to_string()));
        let (mut runs, _) = run_scenes(&format!("l5_step_{k}"), &[sc], &["--duration", &dur], 1);
        let r = runs.remove(0);
        let n = r.t.len() - 1;
        assert!(
            (r.t[n] - STEP_WINDOW).abs() < 1e-12,
            "the run ends at STEP_WINDOW"
        );
        let q = r.a("q").row(n).to_vec();
        let tq = r.a("drive").at(n, r.idx("dofs", "Drum"));
        assert_eq!(r.names("dofs").last().map(String::as_str), Some("Drum"));
        out.push((q, tq));
    }
    let ((q1, t1), (q2, t2)) = (&out[0], &out[1]);
    let m = q1.len() - 1;
    let rel: Vec<f64> = (0..m).map(|i| q1[i] / q2[i] - 1.0).collect();
    println!(
        "\n  at {STEP_WINDOW} s: sections {:?} mm (relative {rel:?}), drum {:+.2e}, torque {:+.2e}",
        (0..m).map(|i| (q1[i] - q2[i]) * 1e3).collect::<Vec<_>>(),
        q1[m] / q2[m] - 1.0,
        t1 / t2 - 1.0
    );
    assert!(amax(&rel) < STEP_TOL);
    assert!((q1[m] / q2[m] - 1.0).abs() < STEP_TOL && (t1 / t2 - 1.0).abs() < STEP_TOL);
}

#[test]
fn test_5_2_half_step() {
    let (Some((x, ph)), Some((y, phy))) = (cycle_run(), cycle_half_run()) else {
        return;
    };
    let (a, b) = (reading(&x, &ph), reading(&y, &phy));
    for (k, v) in &a {
        println!(
            "  {k:12} {v:12.6e} {:12.6e} ({:+.3e})",
            rv(&b, k),
            rv(&b, k) - v
        );
    }
    for k in ["to_slow", "slow"] {
        println!(
            "  {k}: {:+.3} % a halving",
            (rv(&b, k) / rv(&a, k) - 1.0) * 100.0
        );
    }
    println!(
        "  half step: {} steps, wall {:.1} s, events {}",
        y.run.steps,
        y.run.wall,
        y.run.events.len()
    );
    for k in ["extension", "retraction"] {
        assert!((rv(&b, k) / rv(&a, k) - 1.0).abs() < TIME_STEP_TOL, "{k}");
    }
    for k in ["tau_run", "tau_retract"] {
        assert!((rv(&b, k) / rv(&a, k) - 1.0).abs() < STEP_TOL, "{k}");
    }
    for (k, v) in &a {
        if k.starts_with("lip") || k.starts_with("flush") {
            assert!((rv(&b, k) - v).abs() < HOME_STEP_TOL, "{k}");
        }
    }
}

#[test]
fn test_5_2_runtime() {
    let (Some((x, _)), Some((y, _))) = (cycle_run(), cycle_half_run()) else {
        return;
    };
    for (nm, z) in [("design 1 ms", &x), ("design 0.5 ms", &y)] {
        let r = &z.run;
        println!(
            "\n  mk2 {nm}: {} steps, {} frames; wall {:.1} s, span checks {} in {:.1} s; Newton {}, halvings {}",
            r.steps, r.frames, r.wall, r.route_checks, r.route_cpu, r.newton, r.halvings
        );
    }
    assert!(x.run.wall < RUNTIME_CPU_52);
}

#[test]
#[expect(
    clippy::cast_possible_truncation,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
fn test_5_2r_richardson() {
    // the extrapolation's error (h = 0.01, 0.005) against the 0.005 run's own: second order leaves
    // ~h / 2 of it, so 0.1 is loose and a sign or factor slip fails
    const RICH_GAIN: f64 = 0.1;
    let euler = |h: f64| (1.0 - h).powi((1.0 / h).round() as i32);
    let exact = (-1.0f64).exp();
    let mut errs = Vec::new();
    for h in [0.02, 0.01, 0.005] {
        let g = rich(euler(h), euler(h / 2.0));
        errs.push((g - exact).abs());
        println!(
            "  h {h}: Euler {:+.3e} / {:+.3e}, extrapolated {:+.3e}",
            euler(h) - exact,
            euler(h / 2.0) - exact,
            g - exact
        );
    }
    assert!(errs[1] < RICH_GAIN * (euler(0.005) - exact).abs());
    assert!(
        3.0 < errs[0] / errs[1]
            && errs[0] / errs[1] < 5.0
            && 3.0 < errs[1] / errs[2]
            && errs[1] / errs[2] < 5.0
    );
    let c = 0.3;
    assert!((rich(exact + c * 0.01, exact + c * 0.005) - exact).abs() < 1e-15);
    assert!(
        (richardson(
            exact + c * 0.01f64.powi(2),
            exact + c * 0.005f64.powi(2),
            2.0,
            2
        ) - exact)
            .abs()
            < 1e-15
    );
    // the Python helper took dicts and arrays elementwise: here each element is a scalar call
    let d: Vec<f64> = [(1.0, 0.5), (1.0, 0.5), (2.0, 1.0)]
        .iter()
        .map(|(a, b)| rich(*a, *b))
        .collect();
    assert!(d[0] == 0.0 && d[1..].iter().all(|v| v.abs() < 1e-8));
}

// == rung 5.D =========================================================================================

/// The layout (expected.json's, the design's mechanics.layout).
fn design_layout() -> Option<R5> {
    let dir = l5_dir("cycle")?;
    let ex = read_json(&dir.join("expected.json"));
    check_tolerances(&ex);
    // no run: the 5.D checks read the design alone; the run handle is the cached cycle's when one exists
    Some(R5 {
        run: Arc::new(empty_run()),
        ex,
    })
}

fn empty_run() -> Run {
    Run {
        name: String::new(),
        scene: Json::Null,
        meta: Json::Null,
        t: Vec::new(),
        arrays: std::collections::BTreeMap::new(),
        events: Vec::new(),
        steps: 0,
        halvings: 0,
        newton: 0,
        frames: 0,
        route_checks: 0,
        route_cpu: 0.0,
        wall: 0.0,
    }
}

#[test]
#[expect(
    clippy::similar_names,
    reason = "the Python test's own names (lay, layf)"
)]
fn test_5_d_winding_fit() {
    let Some(x) = design_layout() else { return };
    check_drum_paths(&x);
    let d = design();
    let lay0 = read_json(&lay("0"));
    let cabs: Vec<String> = arr(path(&lay0, &["tendons", "cables"]))
        .iter()
        .map(|c| st(c, "name").to_string())
        .filter(|n| n.starts_with("S_") || n.starts_with("ACE_"))
        .collect();
    let mut bad = Vec::new();
    for f in ["0.5", "1"] {
        let layf = read_json(&lay(f));
        let w = path(&d, &["windings_at", f]);
        for cab in &cabs {
            let sg = if cab.starts_with("S_") { 1.0 } else { -1.0 };
            let geo = sg * geo_of(&lay0, &layf, cab);
            let m = num(path(w, &[if sg > 0.0 { "payout" } else { "intake" }])) * 1e-3;
            println!(
                "  f {f} {cab}: mechanics {:.5} mm, geometry {:.5} ({:+.3} um)",
                m * 1e3,
                geo * 1e3,
                (m - geo) * 1e6
            );
            if (m - geo).abs() >= FIT_GEOM_TOL {
                bad.push(format!("{f} {cab}"));
            }
        }
    }
    // mechanics' windings_at at f 1 is the layout's own drum_payout / drive_intake (the freeze's)
    same(
        "payout at f 1",
        num(path(&d, &["windings_at", "1", "payout"])),
        x.l("drum_payout"),
    );
    same(
        "intake at f 1",
        num(path(&d, &["windings_at", "1", "intake"])),
        x.l("drive_intake"),
    );
    assert!(bad.is_empty(), "{bad:?}");
}

/// np.unwrap: each step of the angle brought into [-pi, pi].
#[expect(
    clippy::float_cmp,
    reason = "a value read back or computed by the same arithmetic must equal its expectation to the bit"
)]
fn unwrap(a: &[f64]) -> Vec<f64> {
    let mut out = vec![a[0]];
    let mut off = 0.0;
    for k in 1..a.len() {
        let d = a[k] - a[k - 1];
        let mut dd = (d + PI).rem_euclid(2.0 * PI) - PI;
        if dd == -PI && d > 0.0 {
            dd = PI;
        }
        off += dd - d;
        out.push(a[k] + off);
    }
    out
}

#[test]
#[expect(
    clippy::similar_names,
    reason = "the Python test's own names (zin, zmin)"
)]
fn test_5_d_spare_groove() {
    let Some(x) = design_layout() else { return };
    let (dia, pitch, spare) = (
        x.p("string_diameter"),
        x.p("drum_groove_pitch"),
        x.p("drum_spare_turns"),
    );
    let turns = x.l("turns");
    let rw = x.l("r_w");
    let mut bad = Vec::new();
    let zones: Vec<(f64, f64)> = arr(path(&x.ex, &["layout", "blade_zones"]))
        .iter()
        .map(|z| {
            let v = nums(z);
            (v[0], v[1])
        })
        .collect();
    for &(z0, z1) in &zones {
        if ((z1 - z0) - (turns + spare + 0.5) * pitch).abs() >= 1e-9 {
            bad.push(format!("zone {z0} {z1}"));
        }
    }
    let d = design();
    let w1 = arr(path(&d, &["blade_windings_f1"]));
    for (i, (&(z0, z1), pts)) in zones.iter().zip(w1).enumerate() {
        let coil: Vec<[f64; 3]> = arr(pts)
            .iter()
            .map(v3)
            .filter(|p| (p[0].hypot(p[1]) - rw).abs() < 1e-9)
            .collect();
        let ang = unwrap(&coil.iter().map(|p| p[1].atan2(p[0])).collect::<Vec<_>>());
        let turned = (ang[ang.len() - 1] - ang[0]).abs() / (2.0 * PI);
        let zs: Vec<f64> = coil.iter().map(|p| p[2]).collect();
        let (zmin, zmax) = (zs.iter().copied().fold(f64::INFINITY, f64::min), vmax(&zs));
        let zin = zmin >= z0 + dia / 2.0 - 1e-9 && zmax <= z1 - dia / 2.0 + 1e-9;
        println!(
            "  S_{i}: zone {z0:.4} - {z1:.4} mm; at f 1 the coil turns {turned:.6} (spare {spare}), z {zmin:.4} - {zmax:.4}"
        );
        if !((turned - spare).abs() < 1e-6 && zin) {
            bad.push(format!("coil {i}"));
        }
    }
    for (f, want) in [("1", spare), ("0", turns + spare)] {
        let sc = read_json(&lay(f));
        for c in arr(path(&sc, &["tendons", "cables"])) {
            if st(c, "name").starts_with("S_") {
                let got = num(path(&arr(path(c, &["nodes"]))[0], &["wound"])).abs() / (2.0 * PI);
                println!(
                    "  f {f} {}: drum node wound {got:.6} turns (want {want:.6})",
                    st(c, "name")
                );
                if (got - want).abs() >= 1e-6 {
                    bad.push(format!("node {f} {}", st(c, "name")));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}

/// `test_5_D_home_faces`: the exported scene at f 0, its stops' gaps as the
/// solver reads them at t = 0 - the binary's first frame of the lay scene
/// (the Python test built a solver on it and read its state).
#[test]
fn test_5_d_home_faces() {
    let Some(x) = design_layout() else { return };
    let r = run_once(&lay("0"), &[]);
    let secs = x.secs();
    let lip = r.a("stop_gap").at(0, r.idx("stops", "Foot.lip_top|B.base"));
    let tip = r.a("stop_gap").at(
        0,
        r.idx(
            "stops",
            &format!("A.top|{}.tip_under", secs.last().unwrap()),
        ),
    );
    let want_tip = (x.l("n") - 1.0) * x.l("home_overtravel") + x.p("home_flush_tolerance");
    println!(
        "\n  f 0: B's base {:.6} mm over the lip (L.home_overtravel {}); the tip {:.6} mm over A's top (L.tip_clearance {}, derived {want_tip})",
        lip * 1e3,
        x.l("home_overtravel"),
        tip * 1e3,
        x.l("tip_clearance")
    );
    assert!((x.l("tip_clearance") - want_tip).abs() < 1e-12);
    assert!((lip - x.l("home_overtravel") * 1e-3).abs() < SEAT_GAP);
    assert!((tip - x.l("tip_clearance") * 1e-3).abs() < SEAT_GAP);
}

#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "a test's quantities, named as in its derivation"
)]
fn test_5_d_firmware() {
    let Some(x) = design_layout() else { return };
    let d = design();
    let have = path(&d, &["config_h"]);
    let stale: Vec<String> = arr(path(&d, &["firmware_values"]))
        .iter()
        .filter_map(|nv| {
            let (n, v) = (arr(nv)[0].as_str().unwrap(), arr(nv)[1].as_str().unwrap());
            (have.get(n).and_then(Json::as_str) != Some(v)).then(|| format!("{n} {v}"))
        })
        .collect();
    let fv = |k: &str| num(path(&d, &["firmware_value", k]));
    // the firmware's values as the exporter's motor schedule carries them (the frozen scene's)
    for k in [
        "HOME_PWM",
        "LOCK_PWM",
        "HOME_BACKOFF_COUNTS",
        "HOME_APPROACH_COUNTS",
        "RAMP_COUNTS",
    ] {
        same(k, fv(k), num(path(&x.ex, &["exporter", "motor", k])));
    }
    let (w0, ts) = (x.l("motor_noload_speed"), x.l("motor_tau_stall"));
    let u = fv("HOME_PWM") / fv("LOCK_PWM");
    let w = w0 * (u - x.l("noback_drag") / ts);
    let e = 0.5 * x.l("motor_inertia") * w * w;
    let e_max =
        x.p("joint_friction") * x.p("home_impact_share") * x.p("home_seat_tolerance") * 1e-3;
    let rad = 2.0 * PI / x.p("motor_encoder_counts_per_rev");
    let floor = 2.0 * rad / (x.p("stall_ms") * 1e-3);
    let t_stall = u * ts / (x.l("r_w") * 1e-3) / x.p("blade_string_count");
    let t_held =
        t_stall - fv("HOME_BACKOFF_COUNTS") * rad * x.l("r_w") * 1e-3 * x.l("string_stiffness");
    println!(
        "\n  config.h stale: {stale:?}\n  HOME_PWM {}: {w:.4} rad/s, landing energy {:.3} uJ against {:.3} uJ; stall test floor {floor:.4} \
         rad/s; strings at the slow stall {t_stall:.4} N, held {t_held:.4} N against the LED spring {:.4} N",
        fv("HOME_PWM"),
        e * 1e6,
        e_max * 1e6,
        x.l("spring_force")
    );
    assert!(stale.is_empty());
    assert!(e <= e_max);
    assert!(w >= floor);
    assert!(t_held < x.l("spring_force"));
    assert!(0.0 < fv("HOME_APPROACH_COUNTS") && fv("HOME_APPROACH_COUNTS") < fv("RAMP_COUNTS"));
}

// == rung 5.3 =========================================================================================

fn push_frames(x: &R5) -> PushFr {
    let t = &x.run.t;
    let p = path(x.ans(), &["push"]);
    PushFr {
        pre: searchsorted(t, num(path(p, &["t_on"])) - 1e-12) - 1,
        held: searchsorted(t, num(path(p, &["t_off"])) - 1e-12) - 1,
        after: t.len() - 1,
    }
}

/// (give, residual, frames): the tip's travel down its slide under the push
/// and where it ends after.
fn give(x: &R5) -> (f64, f64, PushFr) {
    let fr = push_frames(x);
    let q = x.run.dof("q", st(path(x.ans(), &["push"]), "body"));
    (q[fr.pre] - q[fr.held], q[fr.after] - q[fr.pre], fr)
}

#[test]
fn test_5_3_give_model() {
    let Some(x) = single("push_mu0") else { return };
    let (g, back, fr) = give(&x);
    let want = x.l("tip_hit_give") * 1e-3;
    println!(
        "\n  frictionless: give {:.4} mm, L.tip_hit_give {:.4} ({:+.1} %); after {:+.4} mm; speeds held {:.2e}, after {:.2e}",
        g * 1e3,
        want * 1e3,
        (g / want - 1.0) * 100.0,
        back * 1e3,
        settled(&x.run, fr.held),
        settled(&x.run, fr.after)
    );
    assert!(settled(&x.run, fr.held) < SETTLED_SPEED && settled(&x.run, fr.after) < SETTLED_SPEED);
    assert!((g / want - 1.0).abs() < GIVE_TOL);
    assert!(back.abs() < RETURN_TOL);
}

#[test]
fn test_5_3_give() {
    let (Some(x), Some(s)) = (single("push"), single("push_lock_shim")) else {
        return;
    };
    let want = x.l("tip_hit_give") * 1e-3;
    let mut gv = Vec::new();
    for (nm, z) in [("design", &x), (LOCK_SHIM, &s)] {
        let (g, _, fr) = give(z);
        gv.push(g);
        println!(
            "\n  {nm}: give {:.4} mm against {:.4} ({:+.1} %); speed held {:.2e}",
            g * 1e3,
            want * 1e3,
            (g / want - 1.0) * 100.0,
            settled(&z.run, fr.held)
        );
        assert!(settled(&z.run, fr.held) < SETTLED_SPEED);
        assert!(0.0 < g && g < (1.0 + GIVE_TOL) * want);
    }
    let rel = gv[0] / gv[1] - 1.0;
    println!(
        "  the play's cost: {:+.3} % (bound {:.0} %)",
        rel * 100.0,
        PLAY_GIVE_TOL * 100.0
    );
    assert!(rel.abs() < PLAY_GIVE_TOL);
}

#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "a test's quantities, named as in its derivation"
)]
fn test_5_3_return() {
    let (Some(x), Some(s)) = (single("push"), single("push_lock_shim")) else {
        return;
    };
    for (nm, z) in [("design", &x), (LOCK_SHIM, &s)] {
        let r = &z.run;
        let (_, back, fr) = give(z);
        let lock = r.idx("stops", "A.land_bottom|B.collar_top");
        let qd = r.dof("q", "Drum");
        let moved = amax(
            &qd[fr.pre..]
                .iter()
                .map(|v| v - qd[fr.pre])
                .collect::<Vec<_>>(),
        );
        let n = r.t.len() - 1;
        let (g, f) = (r.a("stop_gap").at(n, lock), r.a("stop_force").at(n, lock));
        println!(
            "\n  {nm}: after {:+.4} mm (bound {:.2}); B's land gap {:.2e} mm, {f:.3} N; the drum moved {moved:.2e} rad; speed {:.2e}",
            back * 1e3,
            RETURN_TOL * 1e3,
            g * 1e3,
            settled(r, fr.after)
        );
        assert!(settled(r, fr.after) < SETTLED_SPEED);
        assert!(back.abs() < RETURN_TOL);
        assert!(g < SEAT_GAP && f > 0.0);
        assert!(moved < DRUM_HELD);
    }
}

#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "a test's quantities, named as in its derivation"
)]
fn test_5_3_load_path() {
    let Some(x) = single("push") else { return };
    let r = &x.run;
    let i = push_frames(&x).held;
    let mut bad = Vec::new();
    for (j, nm) in r.names("stops").iter().enumerate() {
        let (g, f) = (r.a("stop_gap").at(i, j), r.a("stop_force").at(i, j));
        println!("  {nm}: gap {:.4} mm, {f:.3e} N", g * 1e3);
        if !(g > SEAT_GAP && f.abs() < NO_LOAD) {
            bad.push(nm.clone());
        }
    }
    let ts = segs_with(r, "S_")
        .iter()
        .map(|&j| r.a("tension").at(i, j))
        .fold(f64::NEG_INFINITY, f64::max);
    println!("  strings: at most {ts:.3e} N");
    if ts >= NO_LOAD {
        bad.push("strings".into());
    }
    let tau = r.a("drive").at(i, r.idx("dofs", "Drum")).abs();
    println!(
        "  the no-back holds {tau:.4} N m; L.noback_torque {:.4} ({:+.1} %)",
        x.l("noback_torque"),
        (tau / x.l("noback_torque") - 1.0) * 100.0
    );
    if tau <= 0.0 {
        bad.push("no-back".into());
    }
    for (ch, got, want) in chains_at(&x, i) {
        println!(
            "  chain {ch}: peak {got:.3} N, L.chain_peak {want:.3} ({:+.1} %)",
            (got / want - 1.0) * 100.0
        );
        if (got / want - 1.0).abs() >= STAT_TOL {
            bad.push(ch);
        }
    }
    let lim = working_strength(&x);
    let tpk = r.a("tension").max();
    println!("  every cord's peak {tpk:.3} N against its strength's working share {lim:.3} N");
    if tpk >= lim {
        bad.push("strength".into());
    }
    assert!(bad.is_empty(), "{bad:?}");
}

#[test]
fn test_5_3_routes() {
    let (Some(x), Some(s), Some(m)) =
        (single("push"), single("push_lock_shim"), single("push_mu0"))
    else {
        return;
    };
    for (nm, z) in [("design", &x), (LOCK_SHIM, &s), ("frictionless", &m)] {
        for e in z.run.events.iter().take(6) {
            println!("  {nm}: {e:?}");
        }
        assert!(z.run.events.is_empty(), "{nm}");
    }
}

#[test]
fn test_5_3_runtime() {
    let (Some(x), Some(s), Some(m)) =
        (single("push"), single("push_lock_shim"), single("push_mu0"))
    else {
        return;
    };
    for (nm, z) in [("design", &x), (LOCK_SHIM, &s), ("frictionless", &m)] {
        let r = &z.run;
        println!(
            "\n  {nm}: {} steps; wall {:.1} s; Newton {}, halvings {}",
            r.steps, r.wall, r.newton, r.halvings
        );
        assert!(r.wall < RUNTIME_CPU, "{nm}");
    }
}

// == rung 5.4 =========================================================================================

/// The rung's two runs (the scene's step and half of it), side by side:
/// (full, half), each with its cycles' phases, and the wall of both.
struct Cycles {
    full: (Arc<R5>, Vec<Ph>),
    half: (Arc<R5>, Vec<Ph>),
    wall: f64,
}

#[expect(
    clippy::float_cmp,
    reason = "a value read back or computed by the same arithmetic must equal its expectation to the bit"
)]
fn cycles_runs() -> Option<Cycles> {
    static CELL: OnceLock<(Vec<Arc<R5>>, f64)> = OnceLock::new();
    reference()?;
    let names = [format!("cycles{CYCLES}"), format!("cycles{CYCLES}_h0.5ms")];
    let (runs, wall) = batch(&CELL, "l5_cycles", &names, 2);
    let full = runs[0].clone();
    let half = runs[1].clone();
    assert_eq!(scene_step(&full.run), CYCLE_STEP);
    assert_eq!(scene_step(&half.run), CYCLE_STEP / 2.0);
    assert_eq!(arr(path(full.ans(), &["cycles"])).len(), CYCLES);
    let (pf, ph) = (cycles_phases(&full), cycles_phases(&half));
    Some(Cycles {
        full: (full, pf),
        half: (half, ph),
        wall: *wall,
    })
}

/// The frames under a push (its ramp in to the end of its hold after).
#[expect(
    clippy::many_single_char_names,
    reason = "a test's quantities, named as in its derivation"
)]
fn pushing(x: &R5) -> Vec<bool> {
    let t = &x.run.t;
    let mut m = vec![false; t.len()];
    for c in arr(path(x.ans(), &["cycles"])) {
        let p = path(c, &["push"]);
        let (a, b) = (num(path(p, &["t_on"])), num(path(p, &["t_end"])));
        for (k, &v) in t.iter().enumerate() {
            m[k] |= v >= a && v <= b;
        }
    }
    m
}

#[test]
fn test_5_4_cascade() {
    let Some(c) = cycles_runs() else { return };
    let mut bad = Vec::new();
    for (key, (x, cyc)) in [("full", &c.full), ("half", &c.half)] {
        let off_all = in_step(&rise(x));
        let p = pushing(x);
        let off: Vec<f64> = off_all
            .iter()
            .zip(&p)
            .map(|(o, &q)| if q { 0.0 } else { *o })
            .collect();
        let i = argmax(&off);
        println!(
            "\n  {key}: in step worst {:.4} mm at t {:.4} s (under the pushes {:.4} mm, A.5's)",
            off[i] * 1e3,
            x.run.t[i],
            vmax(&pick(&off_all, &p)) * 1e3
        );
        if vmax(&off) >= IN_STEP {
            bad.push(format!("{key} in step"));
        }
        for (n, ph) in cyc.iter().enumerate() {
            for b in lock_two_sided(
                x,
                ph.i_off1,
                path(&x.ex, &["lock_take_up_joint_drag"]),
                &format!("{key} cycle {}", n + 1),
            ) {
                bad.push(format!("{key} {} {b}", n + 1));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}

#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "a test's quantities, named as in its derivation"
)]
fn test_5_4_windings() {
    let Some(c) = cycles_runs() else { return };
    let (x, cyc) = &c.full;
    let r = &x.run;
    check_drum_paths(x);
    let ang = stroke_angle();
    let sk = segs_with(r, "S_");
    let drums = r.names("drums");
    let sdr: Vec<usize> = drums
        .iter()
        .enumerate()
        .filter(|(_, d)| d.starts_with("S_"))
        .map(|(m, _)| m)
        .collect();
    let hub = x.l("run_hub_tension");
    let bias = x.l("string_bias");
    let mut bad = Vec::new();
    for (n, ph) in cyc.iter().enumerate() {
        let q = r.dof("q", "Drum");
        let (i, w) = f1_frame(&q, ph.way, ang, ph.i_on..ph.i_off1);
        let label = format!("cycle {}: ", n + 1);
        bad.extend(
            windings_check(x, ph.i_on, i, w, &label)
                .into_iter()
                .map(|b| format!("{} {b}", n + 1)),
        );
        // the strings' window: from where the drum has paid out the stretch the previous home left
        // in them (test_level5.py's comment: the home's pull, not the extension's)
        let i_pre = ph.i_on - 1;
        let stretch = string_cables(r)
            .iter()
            .map(|cab| {
                let ks = segs_with(r, &format!("{cab}:"));
                row_sum(r, "length", i_pre, &ks) - row_sum(r, "rest", i_pre, &ks)
            })
            .fold(f64::NEG_INFINITY, f64::max)
            .max(0.0);
        let wound = r.a("wound");
        let paid: Vec<f64> = (0..r.t.len())
            .map(|k| {
                sdr.iter()
                    .map(|&m| (wound.at(k, m) - wound.at(i_pre, m)).abs())
                    .fold(f64::INFINITY, f64::min)
            })
            .collect();
        let t_lock = ph.t_lock.unwrap();
        let ext_all: Vec<bool> = r.t.iter().map(|&t| t > ph.t_on && t <= t_lock).collect();
        let ext: Vec<bool> = ext_all
            .iter()
            .zip(&paid)
            .map(|(e, p)| *e && *p > stretch)
            .collect();
        let ts = max_masked(r, "tension", &ext, &sk);
        let t0 = sk
            .iter()
            .map(|&j| r.a("tension").at(i_pre, j))
            .fold(f64::NEG_INFINITY, f64::max);
        if max_masked(r, "tension", &ext_all, &sk) > t0 + NO_LOAD {
            bad.push(format!("{} strings tightened", n + 1));
        }
        let sl = string_slacks(r, i, w);
        for (cab, slack) in &sl {
            if (slack - bias * 1e-3).abs() >= BIAS_TOL {
                bad.push(format!("{} {cab} bias", n + 1));
            }
        }
        if ts >= STRING_SLACK * hub {
            bad.push(format!("{} strings loaded", n + 1));
        }
        println!(
            "  cycle {}: strings {:.4} mN at the start (stretch {:.4} mm), at most {:.3} mN after (bound {:.3}); slack {:?} mm",
            n + 1,
            t0 * 1e3,
            stretch * 1e3,
            ts * 1e3,
            STRING_SLACK * hub * 1e3,
            sl.iter().map(|(_, s)| s * 1e3).collect::<Vec<_>>()
        );
    }
    assert!(bad.is_empty(), "{bad:?}");
}

#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "a test's quantities, named as in its derivation"
)]
fn test_5_4_statics() {
    let Some(c) = cycles_runs() else { return };
    let (x, cyc) = &c.full;
    let r = &x.run;
    let want_peak = x.l("run_chain_tension").max(x.l("run_hub_tension"));
    let p = pushing(x);
    let tc = all_cols(r, "tension");
    let (run_t, ret_t) = (x.l("drum_torque_run"), x.l("drum_torque_retract"));
    let mut bad = Vec::new();
    for (n, ph) in cyc.iter().enumerate() {
        let tau: Vec<f64> = r
            .a("drive")
            .col(ph.drum)
            .iter()
            .map(|v| v * ph.way)
            .collect();
        let (t_ext, t_ret) = (mean(&pick(&tau, &ph.ext)), -mean(&pick(&tau, &ph.ret)));
        let pk = max_masked(r, "tension", &ph.ext, &tc);
        let held = ph.push.unwrap().held;
        let chains = chains_at(x, held);
        for (ch, got, want) in &chains {
            if (got / want - 1.0).abs() >= STAT_TOL {
                bad.push(format!("{} {ch}", n + 1));
            }
        }
        println!(
            "\n  cycle {}: cruise {t_ext:.5} N m ({:+.1} %), retraction {t_ret:+.5} ({:+.1} %); cruise peak {pk:.3} N ({:+.1} %); chains {:?}",
            n + 1,
            (t_ext / run_t - 1.0) * 100.0,
            (t_ret / ret_t - 1.0) * 100.0,
            (pk / want_peak - 1.0) * 100.0,
            chains
                .iter()
                .map(|(k, g, w)| format!("{k} {:+.1} %", (g / w - 1.0) * 100.0))
                .collect::<Vec<_>>()
        );
        if (t_ext / run_t - 1.0).abs() >= STAT_TOL {
            bad.push(format!("{} run torque", n + 1));
        }
        if (t_ret - ret_t).abs() >= STAT_TOL * ret_t.abs() {
            bad.push(format!("{} retract torque", n + 1));
        }
        if (pk / want_peak - 1.0).abs() >= STAT_TOL {
            bad.push(format!("{} cruise peak", n + 1));
        }
    }
    let notp: Vec<bool> = p.iter().map(|b| !b).collect();
    let peak = max_masked(r, "tension", &notp, &tc);
    let lim = working_strength(x);
    let tpk = r.a("tension").max();
    let t = &r.t;
    let on: Vec<bool> = (0..t.len())
        .map(|k| {
            cyc.iter()
                .any(|c| (t[k] > c.t_on && t[k] <= c.off1) || (t[k] > c.press && t[k] <= c.off2))
        })
        .collect();
    let mpk = amax(&pick(&r.a("drive").col(cyc[0].drum), &on));
    println!(
        "  outside the pushes the peak {peak:.3} N (L.cord_peak {:.3}); every cord's peak {tpk:.3} N ({lim:.3}); the motor's peak {mpk:.5} N m",
        x.l("cord_peak")
    );
    assert!(
        peak < x.l("cord_peak") && tpk < lim && mpk <= x.l("motor_torque_limit") * (1.0 + 1e-12)
    );
    assert!(bad.is_empty(), "{bad:?}");
}

#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "a test's quantities, named as in its derivation"
)]
fn test_5_4_timing() {
    let Some(c) = cycles_runs() else { return };
    let a: Vec<Reading> = c
        .full
        .1
        .iter()
        .map(|p| cycle_reading(&c.full.0, p))
        .collect();
    let b: Vec<Reading> = c
        .half
        .1
        .iter()
        .map(|p| cycle_reading(&c.half.0, p))
        .collect();
    let x = &c.full.0;
    let mut bad = Vec::new();
    for (n, (p, q)) in a.iter().zip(&b).enumerate() {
        for (k, want) in [
            ("extension", x.l("extension_time")),
            ("retraction", x.l("retraction_time")),
        ] {
            let v = rich(rv(p, k), rv(q, k));
            println!(
                "  cycle {}: {k} {:.5} / {:.5} s -> {v:.4} ({:+.1} % of {want:.4})",
                n + 1,
                rv(p, k),
                rv(q, k),
                (v / want - 1.0) * 100.0
            );
            if (v / want - 1.0).abs() >= TIME_TOL {
                bad.push(format!("{} {k}", n + 1));
            }
            if (rv(q, k) / rv(p, k) - 1.0).abs() >= TIME_STEP_TOL {
                bad.push(format!("{} {k} step", n + 1));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}

#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "a test's quantities, named as in its derivation"
)]
fn test_5_4_push() {
    let Some(c) = cycles_runs() else { return };
    let mut bad = Vec::new();
    for (key, (x, cyc)) in [("full", &c.full), ("half", &c.half)] {
        let r = &x.run;
        let want = x.l("tip_hit_give") * 1e-3;
        let pb = st(path(&arr(path(x.ans(), &["cycles"]))[0], &["push"]), "body");
        let q = r.dof("q", pb);
        let qd = r.dof("q", "Drum");
        let lock = r.idx("stops", "A.land_bottom|B.collar_top");
        let mut g1 = None;
        for (n, ph) in cyc.iter().enumerate() {
            let fr = ph.push.unwrap();
            let (g, back) = (q[fr.pre] - q[fr.held], q[fr.after] - q[fr.pre]);
            let g1v = *g1.get_or_insert(g);
            let moved = amax(
                &qd[fr.pre..=fr.after]
                    .iter()
                    .map(|v| v - qd[fr.pre])
                    .collect::<Vec<_>>(),
            );
            let (gp, f) = (
                r.a("stop_gap").at(fr.after, lock),
                r.a("stop_force").at(fr.after, lock),
            );
            let (vh, va) = (settled(r, fr.held), settled(r, fr.after));
            println!(
                "\n  {key} cycle {}: give {:.4} mm ({:+.1} % of L.tip_hit_give; {:+.3} % of cycle 1's); after {:+.4} mm; B {:.2e} mm {f:.2} N; \
                 drum moved {moved:.2e} rad; speeds {vh:.2e} / {va:.2e}",
                n + 1,
                g * 1e3,
                (g / want - 1.0) * 100.0,
                (g / g1v - 1.0) * 100.0,
                back * 1e3,
                gp * 1e3
            );
            if !(vh < SETTLED_SPEED
                && va < SETTLED_SPEED
                && 0.0 < g
                && g < (1.0 + GIVE_TOL) * want
                && back.abs() < RETURN_TOL
                && gp < SEAT_GAP
                && f > 0.0
                && moved < DRUM_HELD
                && (g / g1v - 1.0).abs() < PLAY_GIVE_TOL)
            {
                bad.push(format!("{key} {}", n + 1));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}

#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "a test's quantities, named as in its derivation"
)]
fn test_5_4_home() {
    let Some(c) = cycles_runs() else { return };
    let (full, half) = (&c.full, &c.half);
    let mut bad = Vec::new();
    for (n, (cf, ch)) in full.1.iter().zip(&half.1).enumerate() {
        let (a, b) = (cycle_reading(&full.0, cf), cycle_reading(&half.0, ch));
        let keys: Vec<String> = std::iter::once("lip".to_string())
            .chain(
                a.iter()
                    .filter(|(k, _)| k.starts_with("flush"))
                    .map(|(k, _)| k.clone()),
            )
            .collect();
        let conv: Reading = keys
            .iter()
            .map(|k| (k.clone(), rich(rv(&a, k), rv(&b, k))))
            .collect();
        let worst = keys[1..]
            .iter()
            .max_by(|p, q| rv(&conv, p).abs().total_cmp(&rv(&conv, q).abs()))
            .unwrap();
        println!(
            "\n  cycle {}: lip {:.4} / {:.4} -> {:.4} mm; worst top {worst} {:+.4} / {:+.4} -> {:+.4} mm",
            n + 1,
            rv(&a, "lip") * 1e3,
            rv(&b, "lip") * 1e3,
            rv(&conv, "lip") * 1e3,
            rv(&a, worst) * 1e3,
            rv(&b, worst) * 1e3,
            rv(&conv, worst) * 1e3
        );
        if !(rv(&conv, "lip") < HOME_LIP_TOL && rv(&conv, worst).abs() < HOME_FLUSH_TOL) {
            bad.push(format!("{} A.6", n + 1));
        }
        for (key, x, c) in [("full", &full.0, cf), ("half", &half.0, ch)] {
            let r = &x.run;
            let i = c.i_end;
            let ts = segs_with(r, "S_")
                .iter()
                .map(|&j| r.a("tension").at(i, j))
                .fold(f64::NEG_INFINITY, f64::max);
            let ip = inpull(r, i, false);
            let held = r.a("stop_force").at(i, c.home_i[0]) + r.a("stop_force").at(i, c.home_i[1]);
            println!(
                "    {key}: strings at most {ts:.4} N (LED spring {:.4}); home stops {held:.4} N against the in-pull {ip:.4}",
                x.l("spring_force")
            );
            if !(ts < x.l("spring_force") && held <= ip + NO_LOAD) {
                bad.push(format!("{} {key}", n + 1));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}

#[test]
fn test_5_4_drift() {
    type State = (Vec<f64>, Vec<f64>, Vec<f64>, f64);
    let Some(c) = cycles_runs() else { return };
    let mut bad = Vec::new();
    for (key, (x, cyc)) in [("full", &c.full), ("half", &c.half)] {
        let r = &x.run;
        let cpr = x.motor("rad_per_count").abs();
        let (seg, nodes) = (r.names("segments"), r.names("inner_nodes"));
        let qd = r.dof("q", "Drum");
        let state = |i: usize| -> State {
            (
                r.a("rest").row(i).to_vec(),
                r.a("s").row(i).to_vec(),
                r.a("wound").row(i).to_vec(),
                qd[i],
            )
        };
        for (stn, pick_i) in [
            ("lock", (|p: &Ph| p.i_off1) as fn(&Ph) -> usize),
            ("pushed", |p: &Ph| p.push.unwrap().held),
            ("home", |p: &Ph| p.i_end),
        ] {
            let rows: Vec<State> = cyc.iter().map(|p| state(pick_i(p))).collect();
            for n in 1..rows.len() {
                let d = |a: &[f64], b: &[f64]| {
                    a.iter()
                        .zip(b)
                        .map(|(p, q)| (p - q).abs())
                        .collect::<Vec<_>>()
                };
                let (dr, ds, dw) = (
                    d(&rows[n].0, &rows[0].0),
                    d(&rows[n].1, &rows[0].1),
                    d(&rows[n].2, &rows[0].2),
                );
                let dq = (rows[n].3 - rows[0].3).abs() / cpr;
                println!(
                    "  {key} {stn} cycle {} - 1: rest {:.5} mm ({}), slides {:.5} mm ({}), wound {:.5} mm, drum {dq:.4} counts",
                    n + 1,
                    vmax(&dr) * 1e3,
                    seg[argmax(&dr)],
                    vmax(&ds) * 1e3,
                    nodes[argmax(&ds)],
                    vmax(&dw) * 1e3
                );
                if !(vmax(&dr) < DRIFT_TOL && vmax(&ds) < DRIFT_TOL && vmax(&dw) < DRIFT_TOL) {
                    bad.push(format!("{key} {stn} {}", n + 1));
                }
                if stn == "home" && dq >= ENCODER_COUNTS {
                    bad.push(format!("{key} re-zero {}", n + 1));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}

#[test]
fn test_5_4_routes() {
    let Some(c) = cycles_runs() else { return };
    let mut bad = Vec::new();
    for (key, (x, cyc)) in [("full", &c.full), ("half", &c.half)] {
        let r = &x.run;
        let dc = d_cord(r);
        let t_last = *r.t.last().unwrap();
        let rets: Vec<(f64, f64)> = cyc
            .iter()
            .enumerate()
            .map(|(n, p)| {
                (
                    p.press,
                    if n + 1 < cyc.len() {
                        cyc[n + 1].t_on
                    } else {
                        t_last + 1.0
                    },
                )
            })
            .collect();
        for e in r.events.iter().take(12) {
            println!("  {key}: {e:?}");
        }
        let other: Vec<&Event> = r
            .events
            .iter()
            .filter(|e| !explained_unwrap(e, dc, |t| rets.iter().any(|(a, b)| *a < t && t <= *b)))
            .collect();
        println!(
            "  {key}: {} events, {} the explained hub unwrap",
            r.events.len(),
            r.events.len() - other.len()
        );
        bad.extend(other.into_iter().map(|e| format!("{key} {e:?}")));
    }
    assert!(bad.is_empty(), "{bad:?}");
}

#[test]
fn test_5_4_runtime() {
    let Some(c) = cycles_runs() else { return };
    for (key, (x, _)) in [("full", &c.full), ("half", &c.half)] {
        let r = &x.run;
        println!(
            "\n  {key}: {} steps, {} frames; span checks {} in {:.1} s; Newton {}, halvings {}",
            r.steps, r.frames, r.route_checks, r.route_cpu, r.newton, r.halvings
        );
    }
    println!("  both at once: wall {:.1} s", c.wall);
    assert!(c.wall < RUNTIME_WALL_54);
}

// == rung 5.5 =========================================================================================

/// B.1's grid (`level5.sweep_mus`): 0.05, 0.06, ..., 0.15, rounded to 10 digits.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
#[expect(
    clippy::cast_precision_loss,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
#[expect(
    clippy::cast_sign_loss,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
fn sweep_mus() -> Vec<f64> {
    let n = ((SWEEP_MU.1 - SWEEP_MU.0) / SWEEP_STEP).round() as usize;
    (0..=n)
        .map(|k| ((SWEEP_MU.0 + k as f64 * SWEEP_STEP) * 1e10).round() / 1e10)
        .collect()
}

/// The sweep run's folder: `f"sweep_mu{mu:g}"`.
fn sweep_name(mu: f64) -> String {
    let s = format!("{mu}");
    format!("sweep_mu{s}")
}

/// One sweep or blade run with its phases and its reading.
struct SRun {
    x: Arc<R5>,
    ph: Ph,
    rd: SweepRd,
}

/// _`sweep_reading`'s fields.
struct SweepRd {
    in_step: f64,
    gap_b: f64,
    f_b: f64,
    collars: Vec<(String, f64)>,
    locked: bool,
    stall: Option<f64>,
    outcome: &'static str,
    cruise: Option<f64>,
    peak_before: Option<f64>,
    drum_speed_cut: f64,
    rise_cut: f64,
    home: Home,
}

#[expect(
    clippy::many_single_char_names,
    reason = "a test's quantities, named as in its derivation"
)]
fn sweep_reading(x: &R5, ph: &Ph) -> SweepRd {
    let r = &x.run;
    let t = &r.t;
    let z = rise(x);
    let in_step = vmax(&in_step(&z));
    let tol = seat_gap(r);
    let i = ph.i_off1;
    let (gap_b, f_b) = (
        r.a("stop_gap").at(i, ph.lock_i),
        r.a("stop_force").at(i, ph.lock_i),
    );
    let collars = collar_stops(r)
        .into_iter()
        .filter(|(_, _, j)| *j != ph.lock_i)
        .map(|(_, s, j)| (s, r.a("stop_force").at(i, j)))
        .collect();
    let locked = gap_b < tol && f_b > 0.0;
    // the firmware's stall test before B lands: from the ramp's end to the power cut
    let cnt: Vec<f64> = r
        .dof("q", "Drum")
        .iter()
        .map(|q| q / x.motor("rad_per_count"))
        .collect();
    let win = x.p("stall_ms") * 1e-3;
    let t0 = ph.t_on + x.motor("accel");
    let lg = r.a("stop_gap").col(ph.lock_i);
    let mut stall = None;
    for k in 0..t.len() {
        if t[k] >= t0 + win && t[k] <= ph.off1 && lg[k] >= tol {
            let j = searchsorted(t, t[k] - win - 1e-12);
            if (cnt[k] - cnt[j]).abs() < STALL_COUNTS {
                stall = Some(t[k]);
                break;
            }
        }
    }
    let tau: Vec<f64> = r
        .a("drive")
        .col(ph.drum)
        .iter()
        .map(|v| v * ph.way)
        .collect();
    let before: Vec<bool> = (0..t.len())
        .map(|k| t[k] > ph.t_on && t[k] <= ph.off1 && lg[k] >= tol)
        .collect();
    let cruise = ph
        .ext
        .iter()
        .any(|b| *b)
        .then(|| mean(&pick(&tau, &ph.ext)));
    let outcome = if locked {
        "locked"
    } else if stall.is_some() {
        "stalled"
    } else {
        "timed out"
    };
    let pb = pick(&tau, &before);
    SweepRd {
        in_step,
        gap_b,
        f_b,
        collars,
        locked,
        stall,
        outcome,
        cruise,
        peak_before: (!pb.is_empty()).then(|| vmax(&pb)),
        drum_speed_cut: r.a("v").at(i, ph.drum).abs(),
        rise_cut: zof(&z, "B")[i],
        home: home_at(x, t.len() - 1),
    }
}

#[expect(
    clippy::struct_field_names,
    reason = "the friction sweep's runs, named as the Python test names them"
)]
struct Sweep {
    sweep: Vec<(f64, SRun)>,
    blade: Vec<(&'static str, SRun)>,
    wall: f64,
}

/// Rung 5.5's fourteen runs, `SWEEP_WORKERS` at once.
fn sweep_runs() -> Option<&'static Sweep> {
    static CELL: OnceLock<(Vec<Arc<R5>>, f64)> = OnceLock::new();
    static SW: OnceLock<Sweep> = OnceLock::new();
    reference()?;
    Some(SW.get_or_init(|| {
        let mus = sweep_mus();
        let names: Vec<String> = mus
            .iter()
            .map(|&m| sweep_name(m))
            .chain(BLADES.iter().map(|(_, n)| n.to_string()))
            .collect();
        let (runs, wall) = batch(&CELL, "l5_sweep", &names, SWEEP_WORKERS);
        let mk = |x: &Arc<R5>| {
            let ph = cycle_phases(x);
            let rd = sweep_reading(x, &ph);
            SRun {
                x: x.clone(),
                ph,
                rd,
            }
        };
        let sweep = mus
            .iter()
            .zip(runs.iter())
            .map(|(&m, x)| {
                same("the sweep's friction", num(path(x.ans(), &["mu"])), m);
                (m, mk(x))
            })
            .collect();
        let blade = BLADES
            .iter()
            .zip(&runs[mus.len()..])
            .map(|((b, _), x)| (*b, mk(x)))
            .collect();
        Sweep {
            sweep,
            blade,
            wall: *wall,
        }
    }))
}

/// mechanics at lip friction mu (`_mech_at`): at a sweep point the freeze's
/// `mechanics_at_mu`; between, design.json's 201-point grid, linearly (its
/// interpolation error recorded there, 7e-6 relative).
fn mech_grid() -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let d = design();
    let g = path(&d, &["mech_at_mu"]);
    (
        nums(path(g, &["mu"])),
        nums(path(g, &["drum_torque_run"])),
        nums(path(g, &["motor_current_run"])),
    )
}

/// A: mechanics' motor line at drum torque tau (_amps).
fn amps(x: &R5, tau: f64) -> f64 {
    x.l("motor_i0") + (x.l("motor_i_stall") - x.l("motor_i0")) * tau / x.l("motor_tau_stall")
}

fn unsaturated(rd: &SweepRd, x: &R5) -> bool {
    rd.cruise.is_some()
        && rd.stall.is_none()
        && rd.cruise.unwrap() < x.l("motor_torque_limit") * (1.0 - STEP_TOL)
}

#[test]
fn test_5_5_sweep_statics() {
    let Some(sw) = sweep_runs() else { return };
    let x0 = &sw.sweep[0].1.x;
    let (gmu, gtau, gamp) = mech_grid();
    println!(
        "\n  driver limit {:.3} A = {:.5} N m at the drum",
        x0.l("driver_limit"),
        x0.l("motor_torque_limit")
    );
    let mut bad = Vec::new();
    let mut prev: Option<f64> = None;
    for (mu, s) in &sw.sweep {
        let lm = |k: &str| num(path(&s.x.ex, &["mechanics_at_mu", k]));
        // the grid at its node is the freeze's mechanics at the sweep's friction
        let k = gmu
            .iter()
            .position(|g| (g - mu).abs() < 1e-12)
            .expect("a grid node at each sweep friction");
        same("grid torque", gtau[k], lm("drum_torque_run"));
        same("grid current", gamp[k], lm("motor_current_run"));
        let ok = unsaturated(&s.rd, x0);
        let c = s.rd.cruise;
        println!(
            "  {mu:.2}  {}   {:.5} ({:.3})   {}   {:9}  B short at cut {:.4} mm",
            c.map_or("-".into(), |c| format!("{c:.5} ({:.3})", amps(x0, c))),
            lm("drum_torque_run"),
            lm("motor_current_run"),
            if ok {
                format!(
                    "{:+5.1} %",
                    (c.unwrap() / lm("drum_torque_run") - 1.0) * 100.0
                )
            } else {
                "limit".into()
            },
            s.rd.outcome,
            s.rd.gap_b * 1e3
        );
        if ok {
            let c = c.unwrap();
            if (c / lm("drum_torque_run") - 1.0).abs() >= STAT_TOL || prev.is_some_and(|p| c <= p) {
                bad.push(*mu);
            }
            prev = Some(c);
        }
    }
    assert!(
        prev.is_some(),
        "no friction cruised under the motor's limit"
    );
    assert!(bad.is_empty(), "{bad:?}");
}

#[test]
fn test_5_5_sweep_limit() {
    let Some(sw) = sweep_runs() else { return };
    let x0 = &sw.sweep[0].1.x;
    let lim = x0.l("motor_torque_limit");
    let (gmu, gtau, _) = mech_grid();
    let mech = |m: f64| interp(m, &gmu, &gtau);
    let under: Vec<&(f64, SRun)> = sw
        .sweep
        .iter()
        .filter(|(_, s)| unsaturated(&s.rd, x0))
        .collect();
    let (m_hi, s_hi) = under.last().expect("a friction under the limit");
    let ratio =
        s_hi.rd.cruise.unwrap() / num(path(&s_hi.x.ex, &["mechanics_at_mu", "drum_torque_run"]));
    // mu at which k x mechanics' cruise torque meets the limit, bisected (40 halvings, as the Python)
    let cross = |k: f64| {
        let (mut lo, mut hi) = SWEEP_MU;
        for _ in 0..40 {
            let mid = 0.5 * (lo + hi);
            if k * mech(mid) < lim {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        0.5 * (lo + hi)
    };
    let (mu_run, mu_mech) = (cross(ratio), cross(1.0));
    let band = (cross(1.0 + STAT_TOL), cross(1.0 - STAT_TOL));
    let d = design();
    let py = path(&d, &["python_cross"]);
    println!(
        "\n  the run current meets the driver's limit ({lim:.5} N m) at lip friction {mu_run:.4} (the run's cruise {ratio:.4} x mechanics' at \
         {m_hi:.2}); mechanics at {mu_mech:.4} (A.3's band {:.4} - {:.4}); the Python's (on mechanics itself) {:.6}, band {:?}",
        band.0,
        band.1,
        num(path(py, &["mechanics"])),
        nums(path(py, &["band"]))
    );
    // the grid's crossings against the Python's on mechanics itself: the interpolation's error
    // (7e-6 relative in torque, a few 1e-7 in friction) far inside 1e-5
    assert!((mu_mech - num(path(py, &["mechanics"]))).abs() < 1e-5);
    assert!(
        (band.0 - nums(path(py, &["band"]))[0]).abs() < 1e-5
            && (band.1 - nums(path(py, &["band"]))[1]).abs() < 1e-5
    );
    for (m, s) in &sw.sweep {
        let rd = &s.rd;
        println!(
            "  {m:.2}: {:9} stall {}; motor's peak before B lands {:.5} N m ({:.1} % of the limit); B {:.2} mm at the cut",
            rd.outcome,
            rd.stall.map_or("-".into(), |v| format!("{v:.3} s")),
            rd.peak_before.unwrap(),
            rd.peak_before.unwrap() / lim * 100.0,
            rd.rise_cut * 1e3
        );
    }
    let wrong: Vec<f64> = sw
        .sweep
        .iter()
        .filter(|(m, s)| (*m > mu_run) != s.rd.stall.is_some())
        .map(|(m, _)| *m)
        .collect();
    let at_limit: Vec<f64> = sw
        .sweep
        .iter()
        .filter(|(_, s)| s.rd.stall.is_some() && s.rd.peak_before.unwrap() < lim * (1.0 - STEP_TOL))
        .map(|(m, _)| *m)
        .collect();
    assert!(band.0 < mu_run && mu_run < band.1);
    assert!(
        wrong.is_empty(),
        "a stall that is not the motor's limit, or a friction over the limit that ran: {wrong:?}"
    );
    assert!(
        at_limit.is_empty(),
        "stalled under the motor's limit: {at_limit:?}"
    );
}

/// (lip gap, worst top, strings) at a run's home.
fn home_figures(s: &SRun) -> (f64, f64, f64) {
    let h = &s.rd.home;
    let lip = h.gap[s.ph.home_i[0]];
    let flush = h
        .flush()
        .iter()
        .map(|(_, v)| v.abs())
        .fold(f64::NEG_INFINITY, f64::max);
    let ts = segs_with(&s.x.run, "S_")
        .iter()
        .map(|&j| h.tension[j])
        .fold(f64::NEG_INFINITY, f64::max);
    (lip, flush, ts)
}

#[test]
fn test_5_5_sweep_jam() {
    let Some(sw) = sweep_runs() else { return };
    let x0 = &sw.sweep[0].1.x;
    let mut bad = Vec::new();
    let mut seen_fail = false;
    for (m, s) in &sw.sweep {
        let rd = &s.rd;
        let (lip, flush, ts) = home_figures(s);
        println!(
            "  {m:.2}: {:9} in step {:.3} mm; at the cut B {:.4} mm off its land ({:.2} N), drum {:.3} rad/s; home: lip {:.4} mm, worst top \
             {:.4} mm, strings {ts:.3} N",
            rd.outcome,
            rd.in_step * 1e3,
            rd.gap_b * 1e3,
            rd.f_b,
            rd.drum_speed_cut,
            lip * 1e3,
            flush * 1e3
        );
        if rd.in_step >= IN_STEP || lip >= HOME_LIP_TOL || s.ph.t_home.is_none() {
            bad.push(*m);
        }
        if seen_fail && rd.locked {
            bad.push(*m);
        }
        seen_fail |= !rd.locked;
    }
    let lf = x0.p("lip_friction");
    let design_mu = sw
        .sweep
        .iter()
        .min_by(|a, b| (a.0 - lf).abs().total_cmp(&(b.0 - lf).abs()))
        .unwrap();
    println!(
        "  the design's lip friction {lf} locks; the first that does not lock {:?}; the first that stalls {:?}",
        sw.sweep.iter().find(|(_, s)| !s.rd.locked).map(|v| v.0),
        sw.sweep
            .iter()
            .find(|(_, s)| s.rd.stall.is_some())
            .map(|v| v.0)
    );
    assert!(design_mu.1.rd.locked);
    assert!(bad.is_empty(), "{bad:?}");
}

#[test]
fn test_5_5_sweep_routes() {
    let Some(sw) = sweep_runs() else { return };
    let mut bad = Vec::new();
    let all = sw
        .sweep
        .iter()
        .map(|(m, s)| (format!("{m}"), s))
        .chain(sw.blade.iter().map(|(b, s)| (b.to_string(), s)));
    for (key, s) in all {
        let r = &s.x.run;
        let dc = d_cord(r);
        let other: Vec<&Event> = r
            .events
            .iter()
            .filter(|e| !explained_unwrap(e, dc, |t| t > s.ph.press))
            .collect();
        println!(
            "  {key}: {} events, {} the explained hub unwrap",
            r.events.len(),
            r.events.len() - other.len()
        );
        bad.extend(other.into_iter().map(|e| format!("{key} {e:?}")));
    }
    assert!(bad.is_empty(), "{bad:?}");
}

#[test]
fn test_5_5_orientation() {
    let Some(sw) = sweep_runs() else { return };
    let up = &sw.blade.iter().find(|(b, _)| *b == "up").unwrap().1;
    let mut bad = Vec::new();
    for (b, s) in &sw.blade {
        let (rd, ph) = (&s.rd, &s.ph);
        let (lip, flush, ts) = home_figures(s);
        let cmax = rd
            .collars
            .iter()
            .map(|(_, v)| v.abs())
            .fold(f64::NEG_INFINITY, f64::max);
        let ext = ph.t_lock.map_or(f64::NAN, |v| v - ph.t_on);
        let ret = ph.t_home.map_or(f64::NAN, |v| v - ph.press);
        println!(
            "\n  blade {b} (gravity {:?}): in step {:.3} mm; lock B {:.5} mm, {:.2} N, C - F max |F| {cmax:.2e} N; extension {ext:.4} s, \
             retraction {ret:.4} s (blade up {:.4} / {:.4}); cruise {:.5} N m (up {:.5}); home lip {:.4} mm, worst top {:.4} mm, strings \
             {ts:.3} N (LED spring {:.3})",
            v3(path(&s.x.run.scene, &["scenario", "gravity"])),
            rd.in_step * 1e3,
            rd.gap_b * 1e3,
            rd.f_b,
            up.ph.t_lock.unwrap() - up.ph.t_on,
            up.ph.t_home.unwrap() - up.ph.press,
            rd.cruise.unwrap(),
            up.rd.cruise.unwrap(),
            lip * 1e3,
            flush * 1e3,
            up.x.l("spring_force")
        );
        if !(rd.locked
            && cmax < NO_LOAD
            && rd.in_step < IN_STEP
            && ph.t_home.is_some()
            && lip < HOME_LIP_TOL
            && flush < HOME_FLUSH_TOL
            && ts < up.x.l("spring_force"))
        {
            bad.push(*b);
        }
    }
    let mut got: Vec<&str> = sw.blade.iter().map(|(b, _)| *b).collect();
    got.sort_unstable();
    let mut want: Vec<&str> = BLADES.iter().map(|(b, _)| *b).collect();
    want.sort_unstable();
    assert_eq!(got, want);
    assert!(bad.is_empty(), "{bad:?}");
}

#[test]
fn test_5_5_runtime() {
    let Some(sw) = sweep_runs() else { return };
    for (key, s) in sw
        .sweep
        .iter()
        .map(|(m, s)| (format!("sweep {m}"), s))
        .chain(sw.blade.iter().map(|(b, s)| (format!("blade {b}"), s)))
    {
        let r = &s.x.run;
        println!(
            "  {key}: {} steps; Newton {}, halvings {}; span checks {:.1} s",
            r.steps, r.newton, r.halvings, r.route_cpu
        );
    }
    println!(
        "  all at once ({SWEEP_WORKERS} jobs): wall {:.1} s",
        sw.wall
    );
    assert!(sw.wall < RUNTIME_WALL_55);
}
