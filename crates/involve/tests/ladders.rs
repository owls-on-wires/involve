//! The ladder harness (goal-v1.4.0's item 4, rung C.4a): cases with known
//! answers, run by the binary, each case's error held against a tolerance
//! derived from the method and the step, in tiers the rest of the suite
//! lacks.  It is what a new capability's cases plug into (springs next).
//!
//! A case is a folder `tests/ladders/<name>/` holding `scene.json` (boxes
//! and cords, no meshes: the whole harness runs in the fast tier, under 30
//! s) and `flags` (the `involve run` flags, one line), and a value in
//! [`CASES`] implementing [`Case`]:
//!
//! - `name`: the folder;
//! - `tier`: which tier runs it ([`Tier`]);
//! - `derive(scene, h)`: the derivation, each quantity's expected value
//!   computed from the scene's own numbers (read back from `scene.json`,
//!   never typed) at the step h, with its tolerance derived from the
//!   method's order and the step, the derivation written in the function's
//!   doc;
//! - `read(run)`: the reader, the same quantities from what the run wrote,
//!   in the same order.
//!
//! An invariance case needs neither `derive` nor `read`: its expectation is
//! its own run, the transform undone, and its tolerance comes from the
//! solve's residual (below).  Every folder must have its case and every case
//! its folder, so a scene cannot sit unrun.
//!
//! The tiers:
//!
//! - [`Tier::Convergence`]: the case runs at its scene's step h, at h / 2
//!   and at h / 4 (`tendons.settings.step` rewritten, nothing else), each
//!   quantity is held to its closed form within its tolerance at that
//!   step, and the ratio of successive errors err(h) / err(h/2) and
//!   err(h/2) / err(h/4) is held within [`ORDER_BAND`] of 2: backward Euler
//!   is first order, so its error is C h + D h^2 + ..., and the ratio is 2
//!   (1 + D h / (2 C)) to first order in h.  The band is set before
//!   measuring at 2 +- 10 %: every case below derives D h / C at its
//!   coarsest step as at most a few hundredths (the hang's decay -2 h
//!   sigma, about -0.013, to leading order in sigma / `omega_d`; its period
//!   h `omega_d`^2 / (3 sigma), about 0.051; the capstan's travel, whose
//!   acceleration is constant, none: the error is exactly a h t / 2), so a ratio off 2 by more than 10 % is a change of
//!   order, not of constant.  A case whose error is not the step's (a model
//!   error, a transient, a measurement's own) would show here as a ratio
//!   off 2; each case says what else enters its error and how small it is.
//!   The case is also run once at h moved by the invariance tier's third
//!   motion (turned and translated): its derivation on the moved scene must
//!   equal the scene's own to [`MOVED_DERIVATION`], and the moved run must
//!   meet it within the step's tolerance, so a derivation that reads a
//!   body-frame quantity as a world one fails (C.4b).
//! - [`Tier::Invariance`]: the case runs as written, then translated,
//!   rotated, and translated and rotated together (a rigid motion of the
//!   world: every body's `position`, `quaternion` and joint `axis`, gravity
//!   and each row of a load's force table, which is in the world frame
//!   (`docs/scene-format.md`, "scenario.loads[]"); a node's point and axis
//!   and a load's point are in their body's frame and move with it; any
//!   other field the motion meets fails the case, so a scene is never
//!   compared half moved), and every frame of the transformed runs, the
//!   transform undone, equals the run as written within a tolerance derived
//!   from the scene's `newton_tol` (the scene's, else the binary's default
//!   read from `involve limits --json`); and the case run twice writes its
//!   four files identical to the byte, summary.md's wall time and route
//!   checks' CPU seconds aside (determinism: the suite's one check of it
//!   since C.4b removed `calibrations.rs`'s in-process twin,
//!   `runs_are_deterministic`, which compared two runs' q, tension, s,
//!   energy and counters to the bit on a hang and a seated stop).
//!   A rescale in units (mm for m) waits on a scene field for units: the
//!   format is SI throughout (`docs/scene-format.md`, "Units are SI
//!   throughout") and goal-v1.4.0's rule 2 forbids a new field this batch.
//! - [`Tier::Energy`] is C.4b's, after C.3 regenerates the goldens: at
//!   every frame of every golden run, docs example and ladder case,
//!   `summary.md`'s balance line and `tendon.npz`'s energy record within a
//!   bound the record states, and `node` nonnegative.  No case declares it
//!   yet; the harness fails one that does.
//!
//! The invariance tolerance.  A step is accepted with every residual under
//! `newton_tol` (N), so a solve is exact only to a force of that size.  On
//! a body of mass m over a step h that is a velocity of `newton_tol` h / m
//! a step, and over the run's T / h steps at most T `newton_tol` / m when
//! nothing amplifies it (these cases are damped and slip; nothing chaotic);
//! a cord's own row is exact to a stretch of `newton_tol` L / `EA` (L the
//! longest segment, `EA` the least), a velocity of that over h.  So, with
//! m the least mass that moves:
//!
//! - velocity: dv = T `newton_tol` / m + `newton_tol` L / (`EA` h);
//! - position (a coordinate, a slide, a length, a body's or a cord point's
//!   place): dq = T dv + `newton_tol` L / `EA`;
//! - tension: dT = `newton_tol` + k dq, k the stiffest segment's, `EA` /
//!   L0 (1 + `damping` / h) (its rest length L0, its damper's pull at the
//!   step);
//! - a node's turn theta: dq / r, r the least wrap radius.
//!
//! These are bounds, loose by design: the transformed runs differ from the
//! run as written by the rounding of the rotated geometry, and the measured
//! differences (the record's table) are orders of magnitude inside them.
//!
//! Prior art.  The runner and the readers are `common/mod.rs`'s, which
//! `level_t.rs` and `level_5.rs` use (`read_run`: tendon.npz's arrays and
//! meta, events.csv, summary.md's counts; the scene's JSON helpers); this
//! file runs the binary itself rather than through `run_scenes` because it
//! keeps the four files' bytes for the determinism check and reads
//! trajectory.npz too, as `docs_examples.rs` does with `Npz`.  What
//! differs: `level_t.rs` holds each answer to a fixed share (0.1 %) at one
//! step and asks whether its derivation equals a frozen figure; here the
//! tolerance is the method's error at the step and the step is varied, so
//! a case cannot pass by a tolerance loosened until backward Euler's
//! damping fits.  The capstan's derivation is `level_t.rs`'s
//! (`capstan_expect`, `tangent_turn`, copied: that file is not this rung's
//! to change), with the wrap's centre and axis taken into the world by the
//! post's position and quaternion (C.4b), which `level_t.rs`'s scenes,
//! posts at the origin unturned, never needed.
//!
//! The table on stdout (`cargo test -p involve --test ladders --
//! --nocapture`) has a row per quantity: case, quantity, expected, got,
//! error, tolerance, pass.  Telemetry: with `INVOLVE_LADDERS_TELEMETRY`
//! naming a file, one JSON line a run is appended to it (`t`, `name`,
//! `kind`, `value`: the case, the variant, the run's wall time, its steps,
//! halvings and Newton iterations, and its rows' errors).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]
#![expect(
    clippy::cast_precision_loss,
    reason = "a test's counts and indices, well inside each type's range"
)]

mod common;

use std::collections::BTreeMap;
use std::f64::consts::PI;
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use common::{
    Run, add, arr, body, cable0, cross, dot, mu, norm, num, path, read_json, read_run, scale, st,
    sub, v3,
};
use involve_scene::json::{DumpOptions, Json, dumps, loads};

const BIN: &str = env!("CARGO_BIN_EXE_involve");

/// The ratio of successive errors at h, h / 2, h / 4 is held within this of
/// 2 (first order); the module's doc says why 10 %.
const ORDER_BAND: f64 = 0.2;

/// A derivation on the moved scene equals the scene's own to this share of
/// its value.  Moving the geometry rounds each coordinate to a few units of
/// `f64::EPSILON` (2.2e-16); a derivation's few dozen operations after it
/// (a tangent construction, `acos`, `exp`, a converging fixed point) carry
/// that at most some hundreds of times, so 1e4 epsilons (2.2e-12) is a
/// bound with margin, while a body-frame point read as a world one moves a
/// wrap angle by a share of order one.
const MOVED_DERIVATION: f64 = 1e4 * f64::EPSILON;

/// The tiers (the module's doc).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tier {
    /// Run at h, h / 2, h / 4 against a closed form, the error first order.
    Convergence,
    /// The same trajectory under a rigid motion of the world, and the same
    /// bytes run twice.
    Invariance,
    /// C.4b's: the energy record's balance within a stated bound at every
    /// frame.  No case declares it yet.
    #[expect(
        dead_code,
        reason = "C.4b's tier: its place is kept so the harness has one"
    )]
    Energy,
}

/// One quantity a case derives: its name, its closed-form value and its
/// tolerance, both at the step the case was derived for.
struct Expected {
    quantity: &'static str,
    value: f64,
    tol: f64,
}

/// A ladder case (the module's doc): a folder under `tests/ladders/`, a
/// tier, and for a convergence case its derivation and its reader.
trait Case: Sync {
    /// The folder's name under `tests/ladders/`.
    fn name(&self) -> &'static str;
    /// The tier that runs it.
    fn tier(&self) -> Tier;
    /// Each quantity's expected value from the scene at step `h`, with its
    /// tolerance there.  An invariance case has none.
    fn derive(&self, _scene: &Json, _h: f64) -> Vec<Expected> {
        Vec::new()
    }
    /// The same quantities, in the same order, read from the run.
    fn read(&self, _run: &Out) -> Vec<f64> {
        Vec::new()
    }
}

/// Every case.  A folder under `tests/ladders/` without one here fails.
const CASES: &[&dyn Case] = &[
    &DampedHang,
    &CapstanSlip,
    &Rigid("tackle"),
    &Rigid("post_wrap"),
    &Rigid("loaded_wrap"),
];

// -- a run ---------------------------------------------------------------------------------------------

/// What one run wrote: `common`'s reading of it, trajectory.npz's arrays,
/// the four files' bytes.
struct Out {
    run: Run,
    /// trajectory.npz's f64 arrays by name, with their shapes.
    traj: BTreeMap<String, (Vec<usize>, Vec<f64>)>,
    /// tendon.npz, trajectory.npz, events.csv as written, and summary.md
    /// with what a run cannot repeat masked ([`masked`]).
    bytes: Vec<(&'static str, Vec<u8>)>,
}

/// summary.md with what a run cannot repeat masked: the wall time and the
/// route checks' CPU seconds (`outputs.rs`'s `masked`, copied, less the
/// scene's path: both runs read the one file).
fn masked(text: &str) -> String {
    text.lines()
        .map(|l| {
            if l.starts_with("- wall time ") {
                "- wall time *".to_string()
            } else if let (true, Some(i)) = (l.starts_with("- route checks: "), l.find(" (")) {
                format!("{} (* CPU)", &l[..i])
            } else {
                l.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

const FILES: [&str; 4] = ["tendon.npz", "trajectory.npz", "events.csv", "summary.md"];

/// `involve run SCENE --out DIR FLAGS`, read back, the folder removed.
fn run(scene: &Path, flags: &[String], tag: &str) -> Out {
    let out = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), &format!("ladders-{tag}"));
    let t0 = Instant::now();
    let o = Command::new(BIN)
        .arg("run")
        .arg(scene)
        .arg("--out")
        .arg(&out)
        .args(flags)
        .output()
        .expect("the binary runs");
    let wall = t0.elapsed().as_secs_f64();
    assert!(
        o.status.success(),
        "{tag}: involve run exit {:?}\n{}\n{}",
        o.status.code(),
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
    let run = read_run(scene, &out, wall);
    let mut z = involve_viewer::npz::Npz::open(&out.join("trajectory.npz")).unwrap();
    let mut traj = BTreeMap::new();
    for n in ["X", "V", "x"] {
        let a = z.array(n).unwrap();
        traj.insert(n.to_string(), (a.shape.clone(), a.to_f64().unwrap()));
    }
    let bytes = FILES
        .iter()
        .map(|f| {
            let b = std::fs::read(out.join(f)).unwrap();
            if *f == "summary.md" {
                (*f, masked(&String::from_utf8(b).unwrap()).into_bytes())
            } else {
                (*f, b)
            }
        })
        .collect();
    let _ = std::fs::remove_dir_all(&out);
    Out { run, traj, bytes }
}

/// The case's folder.
fn folder(name: &str) -> PathBuf {
    involve_testkit::repo_root()
        .join("tests/ladders")
        .join(name)
}

/// The case's flags, one line, split on blanks.
fn flags(name: &str) -> Vec<String> {
    let p = folder(name).join("flags");
    let t = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    assert_eq!(t.lines().count(), 1, "{}: one line", p.display());
    t.split_whitespace().map(str::to_string).collect()
}

/// A scene written into a scratch folder (a variant of a case's).
fn write_scene(scene: &Json, tag: &str) -> PathBuf {
    let d = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), &format!("ladders-scene-{tag}"));
    let p = d.join("scene.json");
    std::fs::write(&p, dumps(scene, &DumpOptions::scene())).unwrap();
    p
}

/// `v[k0][k1]...`, mutable; a missing key is made, an empty object.
fn path_mut<'a>(v: &'a mut Json, keys: &[&str]) -> &'a mut Json {
    let mut x = v;
    for k in keys {
        let Json::Object(kv) = x else {
            panic!("not an object at {k} (of {keys:?})")
        };
        let i = if let Some(i) = kv.iter().position(|(a, _)| a == k) {
            i
        } else {
            kv.push(((*k).to_string(), Json::Object(Vec::new())));
            kv.len() - 1
        };
        x = &mut kv[i].1;
    }
    x
}

/// A 3-vector as JSON.
fn jv3(a: [f64; 3]) -> Json {
    Json::Array(a.iter().map(|&x| Json::Float(x)).collect())
}

/// The binary's limit `solver.<key>` (`involve limits --json`), read once.
fn limit(key: &str) -> f64 {
    static LIMITS: std::sync::OnceLock<Json> = std::sync::OnceLock::new();
    let j = LIMITS.get_or_init(|| {
        let o = Command::new(BIN)
            .args(["limits", "--json"])
            .output()
            .unwrap();
        assert!(o.status.success(), "involve limits --json");
        loads(&String::from_utf8(o.stdout).unwrap()).unwrap()
    });
    num(path(j, &["solver", key, "value"]))
}

/// The scene's step (`tendons.settings.step`, else the binary's default).
fn step_of(scene: &Json) -> f64 {
    scene
        .get("tendons")
        .and_then(|t| t.get("settings"))
        .and_then(|s| s.get("step"))
        .map_or_else(|| limit("step_default"), num)
}

/// The scene's `newton_tol` (`tendons.settings.newton_tol`, else the
/// binary's default).
fn newton_tol_of(scene: &Json) -> f64 {
    scene
        .get("tendons")
        .and_then(|t| t.get("settings"))
        .and_then(|s| s.get("newton_tol"))
        .map_or_else(|| limit("newton_tol_default"), num)
}

// -- the table -------------------------------------------------------------------------------------------

/// One row of the table.
struct Row {
    case: &'static str,
    quantity: String,
    expected: f64,
    got: f64,
    tol: f64,
}

impl Row {
    fn error(&self) -> f64 {
        self.got - self.expected
    }
    fn pass(&self) -> bool {
        self.error().abs() <= self.tol
    }
}

/// The telemetry's sink: one JSON line a run, to `INVOLVE_LADDERS_TELEMETRY`
/// when it names a file; nothing otherwise.
fn telemetry(case: &str, variant: &str, out: &Out, rows: &[Row]) {
    let Some(p) = std::env::var_os("INVOLVE_LADDERS_TELEMETRY") else {
        return;
    };
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64());
    let mut errs = String::new();
    for (i, r) in rows.iter().enumerate() {
        let _ = write!(
            errs,
            "{}{{\"quantity\": \"{}\", \"error\": {:e}, \"tol\": {:e}}}",
            if i > 0 { ", " } else { "" },
            r.quantity,
            r.error(),
            r.tol
        );
    }
    let line = format!(
        "{{\"t\": {t}, \"name\": \"ladders.run\", \"kind\": \"case\", \"value\": {{\"case\": \"{case}\", \
         \"variant\": \"{variant}\", \"wall\": {}, \"steps\": {}, \"halvings\": {}, \"newton\": {}, \
         \"rows\": [{errs}]}}}}\n",
        out.run.wall, out.run.steps, out.run.halvings, out.run.newton
    );
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(p)
    {
        let _ = f.write_all(line.as_bytes());
    }
}

// -- the tiers -------------------------------------------------------------------------------------------

/// The convergence tier: the case at h, h / 2, h / 4, each quantity against
/// its derivation, then the ratios of successive errors against 2.
fn convergence(case: &dyn Case) -> Vec<Row> {
    let name = case.name();
    let dir = folder(name);
    let scene = read_json(&dir.join("scene.json"));
    let fl = flags(name);
    let h0 = step_of(&scene);
    let mut rows = Vec::new();
    let mut errs: Vec<Vec<f64>> = Vec::new();
    for (k, div) in [1.0, 2.0, 4.0].into_iter().enumerate() {
        let h = h0 / div;
        let mut sc = scene.clone();
        *path_mut(&mut sc, &["tendons", "settings", "step"]) = Json::Float(h);
        let p = write_scene(&sc, &format!("{name}-{k}"));
        let out = run(&p, &fl, &format!("{name}-{k}"));
        let _ = std::fs::remove_dir_all(p.parent().unwrap());
        assert!(
            (out.run.meta.get("step").map_or(f64::NAN, num) - h).abs() <= 1e-15 * h,
            "{name}: the run's step is not {h}"
        );
        let ex = case.derive(&out.run.scene, h);
        let got = case.read(&out);
        assert_eq!(
            ex.len(),
            got.len(),
            "{name}: derive and read disagree on the quantities"
        );
        let mine: Vec<Row> = ex
            .iter()
            .zip(&got)
            .map(|(e, g)| Row {
                case: case.name(),
                quantity: format!("{} at h/{div}", e.quantity),
                expected: e.value,
                got: *g,
                tol: e.tol,
            })
            .collect();
        telemetry(name, &format!("h/{div}"), &out, &mine);
        errs.push(mine.iter().map(Row::error).collect());
        rows.extend(mine);
    }
    // the case moved (C.4b, after C.4a's verifier's fault 2): the scene under
    // the rigid motion the invariance tier uses, run at h; its derivation must
    // give what the scene's own gives, to the rounding of the moved geometry
    // ([`MOVED_DERIVATION`]), and its run must meet that derivation within
    // the step's tolerance.  A derivation that read a body-frame quantity as
    // a world one would give another value here.
    let m = motions()[2];
    let tag = format!("{name}-moved");
    let p = write_scene(&moved(&scene, &m), &tag);
    let out = run(&p, &fl, &tag);
    let _ = std::fs::remove_dir_all(p.parent().unwrap());
    let (ex0, exm, got) = (
        case.derive(&scene, h0),
        case.derive(&out.run.scene, h0),
        case.read(&out),
    );
    let mut mine = Vec::new();
    for ((e0, em), g) in ex0.iter().zip(&exm).zip(&got) {
        mine.push(Row {
            case: case.name(),
            quantity: format!("{}: derivation of {}", m.label, e0.quantity),
            expected: e0.value,
            got: em.value,
            tol: MOVED_DERIVATION * e0.value.abs(),
        });
        mine.push(Row {
            case: case.name(),
            quantity: format!("{}: {} at h/1", m.label, em.quantity),
            expected: em.value,
            got: *g,
            tol: em.tol,
        });
    }
    telemetry(name, m.label, &out, &mine);
    rows.extend(mine);
    let quantities: Vec<&str> = ex0.iter().map(|e| e.quantity).collect();
    for (i, q) in quantities.iter().enumerate() {
        for (a, b, label) in [(0, 1, "h / (h/2)"), (1, 2, "(h/2) / (h/4)")] {
            rows.push(Row {
                case: case.name(),
                quantity: format!("{q}: error ratio {label}"),
                expected: 2.0,
                got: errs[a][i] / errs[b][i],
                tol: ORDER_BAND,
            });
        }
    }
    rows
}

/// A rigid motion: x -> R x + t, R the unit quaternion `r` (x, y, z, w).
#[derive(Clone, Copy)]
struct Motion {
    label: &'static str,
    r: [f64; 4],
    t: [f64; 3],
}

/// The quaternion product a b (x, y, z, w).
fn qmul(a: [f64; 4], b: [f64; 4]) -> [f64; 4] {
    let (av, bv) = ([a[0], a[1], a[2]], [b[0], b[1], b[2]]);
    let v = add(add(scale(a[3], bv), scale(b[3], av)), cross(av, bv));
    [v[0], v[1], v[2], a[3] * b[3] - dot(av, bv)]
}

/// The vector v turned by the unit quaternion q.
fn qrot(q: [f64; 4], v: [f64; 3]) -> [f64; 3] {
    let u = [q[0], q[1], q[2]];
    let t = scale(2.0, cross(u, v));
    add(add(v, scale(q[3], t)), cross(u, t))
}

/// The inverse of a unit quaternion.
fn qinv(q: [f64; 4]) -> [f64; 4] {
    [-q[0], -q[1], -q[2], q[3]]
}

impl Motion {
    fn point(&self, p: [f64; 3]) -> [f64; 3] {
        add(qrot(self.r, p), self.t)
    }
    fn undo_point(&self, p: [f64; 3]) -> [f64; 3] {
        qrot(qinv(self.r), sub(p, self.t))
    }
    fn undo_vector(&self, v: [f64; 3]) -> [f64; 3] {
        qrot(qinv(self.r), v)
    }
}

/// The three motions: a translation, a turn about an oblique axis through
/// the origin, and the two together.
fn motions() -> [Motion; 3] {
    let axis = [1.0, 2.0, 3.0];
    let half: f64 = 0.7 / 2.0; // a 0.7 rad turn
    let a = scale(half.sin() / norm(axis), axis);
    let r = [a[0], a[1], a[2], half.cos()];
    let id = [0.0, 0.0, 0.0, 1.0];
    let t = [0.31, -0.47, 0.83];
    [
        Motion {
            label: "translated",
            r: id,
            t,
        },
        Motion {
            label: "rotated",
            r,
            t: [0.0; 3],
        },
        Motion {
            label: "rotated and translated",
            r,
            t,
        },
    ]
}

/// The scene moved by `m`: every world-frame field the cases have.  A field
/// in the world frame this does not move fails, so a case cannot be
/// compared with half its scene moved.
fn moved(scene: &Json, m: &Motion) -> Json {
    let mut sc = scene.clone();
    let Json::Object(top) = &mut sc else {
        panic!("a scene is an object")
    };
    for (k, v) in top.iter_mut() {
        match k.as_str() {
            "involve_scene" | "friction" | "solver" | "tendons" => {}
            "bodies" => {
                let Json::Array(bs) = v else { panic!("bodies") };
                for b in bs {
                    let Json::Object(kv) = b else {
                        panic!("a body")
                    };
                    let has_q = kv.iter().any(|(a, _)| a == "quaternion");
                    for (bk, bv) in kv.iter_mut() {
                        match bk.as_str() {
                            "name" | "kind" | "material" | "mass" | "com" | "inertia" => {}
                            "position" => *bv = jv3(m.point(v3(bv))),
                            "axis" => *bv = jv3(qrot(m.r, v3(bv))),
                            "quaternion" => {
                                let q = common::nums(bv);
                                let q = qmul(m.r, [q[0], q[1], q[2], q[3]]);
                                *bv = Json::Array(q.iter().map(|&x| Json::Float(x)).collect());
                            }
                            other => panic!("the motion does not move a body's {other}"),
                        }
                    }
                    if !has_q {
                        kv.push((
                            "quaternion".into(),
                            Json::Array(m.r.iter().map(|&x| Json::Float(x)).collect()),
                        ));
                    }
                    if !kv.iter().any(|(a, _)| a == "position") {
                        kv.push(("position".into(), jv3(m.t)));
                    }
                }
            }
            "scenario" => {
                let Json::Object(kv) = v else {
                    panic!("scenario")
                };
                for (sk, sv) in kv.iter_mut() {
                    match sk.as_str() {
                        "duration" | "output_rate" => {}
                        "gravity" => *sv = jv3(qrot(m.r, v3(sv))),
                        // a load's force is a world-frame table, [t, fx, fy, fz] a row: each row's
                        // force turns with the motion (a direction: the translation leaves it);
                        // its body and its point, in the body's frame, move with the body
                        "loads" => {
                            let Json::Array(ls) = sv else { panic!("loads") };
                            for l in ls {
                                let Json::Object(lk) = l else {
                                    panic!("a load")
                                };
                                for (lk, lv) in lk.iter_mut() {
                                    match lk.as_str() {
                                        "body" | "point" => {}
                                        "force" => {
                                            let Json::Array(rows) = lv else {
                                                panic!("a load's force table")
                                            };
                                            for row in rows {
                                                let x = common::nums(row);
                                                assert_eq!(
                                                    x.len(),
                                                    4,
                                                    "a force row is [t, fx, fy, fz]"
                                                );
                                                let f = qrot(m.r, [x[1], x[2], x[3]]);
                                                *row = Json::Array(
                                                    [x[0], f[0], f[1], f[2]]
                                                        .iter()
                                                        .map(|&v| Json::Float(v))
                                                        .collect(),
                                                );
                                            }
                                        }
                                        other => {
                                            panic!("the motion does not move a load's {other}")
                                        }
                                    }
                                }
                            }
                        }
                        other => panic!("the motion does not move the scenario's {other}"),
                    }
                }
                assert!(
                    kv.iter().any(|(a, _)| a == "gravity"),
                    "an invariance scene writes its gravity"
                );
            }
            other => panic!("the motion does not move a scene's {other}"),
        }
    }
    sc
}

/// The invariance tolerances (the module's doc): velocity, position,
/// tension, turn, from the scene's `newton_tol` and what the run laid.
struct Bounds {
    dv: f64,
    dq: f64,
    dt: f64,
    dth: f64,
}

fn bounds(out: &Out) -> Bounds {
    let sc = &out.run.scene;
    let tol = newton_tol_of(sc);
    let h = step_of(sc);
    let dur = num(path(sc, &["scenario", "duration"]));
    let masses: Vec<f64> = arr(path(sc, &["bodies"]))
        .iter()
        .filter(|b| matches!(b.get("kind").and_then(Json::as_str), Some("slide")))
        .map(|b| num(path(b, &["mass"])))
        .collect();
    assert!(
        arr(path(sc, &["bodies"])).iter().all(|b| matches!(
            b.get("kind").and_then(Json::as_str),
            Some("slide" | "fixed")
        )),
        "the invariance bound is written for slides; a hinge's case writes its inertia's into it"
    );
    let m = masses.iter().copied().fold(f64::INFINITY, f64::min);
    let cables = arr(path(sc, &["tendons", "cables"]));
    let ea_min = cables
        .iter()
        .map(|c| num(path(c, &["EA"])))
        .fold(f64::INFINITY, f64::min);
    let ea_max = cables
        .iter()
        .map(|c| num(path(c, &["EA"])))
        .fold(0.0, f64::max);
    let damp = cables
        .iter()
        .map(|c| c.get("damping").map_or(0.0, num))
        .fold(0.0, f64::max);
    let length = out.run.a("length").max();
    // the least rest length over the whole run, not frame 0's: cord slips
    // over the nodes, so a segment's rest length changes as it runs, and the
    // stiffest moment is the shortest (C.4a's verifier's note; on these
    // cases the run's least is frame 0's, but nothing makes it so)
    let l0 = out
        .run
        .a("rest")
        .data
        .iter()
        .copied()
        .fold(f64::INFINITY, f64::min);
    assert!(
        l0 > 0.0 && l0.is_finite(),
        "a segment's rest length reached {l0}: the tension bound has no stiffness to take"
    );
    let r_min = cables
        .iter()
        .flat_map(|c| arr(path(c, &["nodes"])))
        .filter(|n| n.get("type").and_then(Json::as_str) == Some("wrap"))
        .map(|n| num(path(n, &["radius"])))
        .fold(f64::INFINITY, f64::min);
    let stretch = tol * length / ea_min;
    let dv = dur * tol / m + stretch / h;
    let dq = dur * dv + stretch;
    let k = ea_max / l0 * (1.0 + damp / h);
    Bounds {
        dv,
        dq,
        dt: tol + k * dq,
        dth: dq / r_min,
    }
}

/// The largest difference between the run as written and a moved run, the
/// motion undone: (positions, velocities, tensions, turns).
#[expect(
    clippy::many_single_char_names,
    reason = "the two runs and the motion, a, b, m"
)]
fn differences(a: &Out, b: &Out, m: &Motion) -> (f64, f64, f64, f64) {
    let worst = |x: &[f64], y: &[f64]| {
        assert_eq!(x.len(), y.len(), "the runs have the same shape");
        x.iter()
            .zip(y)
            .map(|(p, q)| (p - q).abs())
            .fold(0.0, f64::max)
    };
    let both = |n: &str| (&a.run.a(n).data, &b.run.a(n).data);
    let mut pos = 0.0_f64;
    for n in ["q", "s", "slide", "length", "rest"] {
        let (x, y) = both(n);
        pos = pos.max(worst(x, y));
    }
    let (x, y) = both("v");
    let mut vel = worst(x, y);
    for (n, is_point) in [("X", true), ("x", true), ("V", false)] {
        let (sa, xa) = &a.traj[n];
        let (sb, xb) = &b.traj[n];
        assert_eq!(sa, sb, "{n}: the runs have the same shape");
        let undone: Vec<f64> = xb
            .chunks(3)
            .flat_map(|c| {
                let p = [c[0], c[1], c[2]];
                if is_point {
                    m.undo_point(p)
                } else {
                    m.undo_vector(p)
                }
            })
            .collect();
        let d = worst(xa, &undone);
        if is_point {
            pos = pos.max(d);
        } else {
            vel = vel.max(d);
        }
    }
    let (x, y) = both("tension");
    let ten = worst(x, y);
    let (x, y) = both("theta");
    let th = worst(x, y);
    (pos, vel, ten, th)
}

/// The invariance tier: the case as written, under each motion, and again.
fn invariance(case: &dyn Case) -> Vec<Row> {
    let name = case.name();
    let dir = folder(name);
    let scene_path = dir.join("scene.json");
    let scene = read_json(&scene_path);
    let fl = flags(name);
    let base = run(&scene_path, &fl, &format!("{name}-base"));
    telemetry(name, "as written", &base, &[]);
    let b = bounds(&base);
    let mut rows = Vec::new();
    for m in motions() {
        let p = write_scene(
            &moved(&scene, &m),
            &format!("{name}-{}", m.label.replace(' ', "_")),
        );
        let o = run(&p, &fl, &format!("{name}-{}", m.label.replace(' ', "_")));
        let _ = std::fs::remove_dir_all(p.parent().unwrap());
        let (dp, dv, dt, dth) = differences(&base, &o, &m);
        let mine = vec![
            Row {
                case: case.name(),
                quantity: format!("{}: positions (m)", m.label),
                expected: 0.0,
                got: dp,
                tol: b.dq,
            },
            Row {
                case: case.name(),
                quantity: format!("{}: velocities (m/s)", m.label),
                expected: 0.0,
                got: dv,
                tol: b.dv,
            },
            Row {
                case: case.name(),
                quantity: format!("{}: tensions (N)", m.label),
                expected: 0.0,
                got: dt,
                tol: b.dt,
            },
            Row {
                case: case.name(),
                quantity: format!("{}: turns (rad)", m.label),
                expected: 0.0,
                got: dth,
                tol: b.dth,
            },
        ];
        telemetry(name, m.label, &o, &mine);
        rows.extend(mine);
    }
    let again = run(&scene_path, &fl, &format!("{name}-again"));
    let mut mine = Vec::new();
    for ((f, x), (_, y)) in base.bytes.iter().zip(&again.bytes) {
        let differ = x.len().abs_diff(y.len()) + x.iter().zip(y).filter(|(p, q)| p != q).count();
        mine.push(Row {
            case: case.name(),
            quantity: format!("run twice: {f} bytes differing"),
            expected: 0.0,
            got: differ as f64,
            tol: 0.0,
        });
    }
    telemetry(name, "again", &again, &mine);
    rows.extend(mine);
    rows
}

// -- the cases -------------------------------------------------------------------------------------------

/// The world position of a node's `point` on its body (the body's
/// `position` and `quaternion`, identity when left out).
fn node_world(scene: &Json, node: &Json) -> [f64; 3] {
    let b = body(scene, st(node, "body"));
    let pos = b.get("position").map_or([0.0; 3], v3);
    add(pos, qrot(body_turn(b), v3(path(node, &["point"]))))
}

/// A body's `quaternion` (x, y, z, w), the identity when left out: what
/// turns a vector in its frame (a node's point or axis) into the world.
fn body_turn(b: &Json) -> [f64; 4] {
    b.get("quaternion").map_or([0.0, 0.0, 0.0, 1.0], |q| {
        let a = common::nums(q);
        [a[0], a[1], a[2], a[3]]
    })
}

/// A slide's unit axis.
fn axis_of(scene: &Json, name: &str) -> [f64; 3] {
    let a = v3(path(body(scene, name), &["axis"]));
    scale(1.0 / norm(a), a)
}

fn mass(scene: &Json, name: &str) -> f64 {
    num(path(body(scene, name), &["mass"]))
}

fn gravity(scene: &Json) -> [f64; 3] {
    v3(path(scene, &["scenario", "gravity"]))
}

/// The damped hang: a weight on a slide, hung on one damped cord whose
/// `pretension` T0 is above its weight, released from rest.  The cord
/// pulls `EA` (e + `damping` e'), e = L / L0 - 1, L0 = L / (1 + T0 /
/// `EA`) its rest length (`docs/model.md`, "Cords"); along the cord, which
/// lies along the slide, that is linear in the slide's travel x: m x'' = m
/// g - k (x - `x_eq`) - c x', k = `EA` / L0, c = `EA` `damping` / L0 (the
/// Kelvin-Voigt cord the page names).  Released from rest its travel is an
/// envelope e^(-sigma t), sigma = c / (2 m), on a ringing of period 2 pi /
/// `omega_d`, `omega_d` = sqrt(k / m - sigma^2).  The cord stays taut (the
/// pull above zero) throughout: the scene's T0 is 1.5 m g and its damping
/// ratio about 0.2, so the first overshoot leaves half the weight on it.
///
/// The step.  Backward Euler maps a mode e^(lambda t) to (1 - h
/// lambda)^-(t / h), the rate `lambda_h` = -ln(1 - h lambda) / h = lambda + h
/// lambda^2 / 2 + O(h^2).  With lambda = -sigma + i `omega_d`: the run's
/// decay is sigma + h (`omega_d`^2 - sigma^2) / 2 and its period P (1 + h
/// sigma), P = 2 pi / `omega_d`, to first order.  The tolerance is twice
/// each leading term: h (`omega_d`^2 - sigma^2) for the decay, 2 h sigma P
/// for the period.  The second-order terms are under a twentieth of the
/// first at the scene's step (the module's doc), so the error ratio is 2
/// within the band.  They come from the rate's next term, h^2 lambda^3 / 3:
/// the decay sigma + h (`omega_d`^2 - sigma^2) / 2 + h^2 sigma (sigma^2 - 3
/// `omega_d`^2) / 3 and the period P (1 + h sigma + h^2 `omega_d`^2 / 3), so
/// D h / C is 2 h sigma (sigma^2 - 3 `omega_d`^2) / (3 (`omega_d`^2 -
/// sigma^2)) for the decay (-0.0129 at the scene's step: the ratio 1.9871
/// against the run's 1.9865) and h `omega_d`^2 / (3 sigma) for the period
/// (0.0512: 2 (1 + x) / (1 + x / 2) = 2.0500 against the run's 2.0495, the
/// rest third order).  C.4a's verifier wrote the period's term as h
/// (omega^2 / 3 + sigma^2) / sigma (0.0575, a ratio of 2.056); the exact
/// eigenvalue's period, 2 pi over the imaginary part of -ln(1 - h lambda) /
/// h, gives 2.0495 and bears out the form here (C.4b; the check is
/// `out/next/C.4b/period_term.py`).
///
/// The reader fits the run's travel, frame to frame (differences, which
/// drop `x_eq`), to the two-term recurrence a sampled damped ringing obeys
/// exactly, d[j + 2] = p d[j + 1] + r d[j], by least squares (Prony's
/// method); the recurrence's roots are e^(`lambda_h` dt), dt the frames'
/// spacing, so the decay and the period come out without interpolating
/// between frames.  A step's solve is exact to `newton_tol`, a travel of
/// about `newton_tol` / k = 1e-12 m against a ringing of 5e-5 m: the fit's
/// own error is millions of times under the step's.
struct DampedHang;

impl DampedHang {
    /// (sigma, `omega_d`) of the scene's cord and weight.
    fn modes(scene: &Json) -> (f64, f64) {
        let cab = cable0(scene);
        let nodes = arr(path(cab, &["nodes"]));
        let (top, end) = (node_world(scene, &nodes[0]), node_world(scene, &nodes[1]));
        let along = sub(end, top);
        let l = norm(along);
        let axis = axis_of(scene, "Load");
        assert!(
            (dot(along, axis) / l - 1.0).abs() < 1e-12,
            "the derivation needs the cord along the slide"
        );
        let (ea, damping, t0) = (
            num(path(cab, &["EA"])),
            num(path(cab, &["damping"])),
            num(path(cab, &["pretension"])),
        );
        let m = mass(scene, "Load");
        let l0 = l / (1.0 + t0 / ea);
        let (k, c) = (ea / l0, ea * damping / l0);
        let sigma = c / (2.0 * m);
        let wd = (k / m - sigma * sigma).sqrt();
        // released from a stretch: the weight's pull along the cord below the cord's
        assert!(
            t0 > m * dot(gravity(scene), axis),
            "the cord starts stretched past the weight"
        );
        (sigma, wd)
    }
}

impl Case for DampedHang {
    fn name(&self) -> &'static str {
        "damped_hang"
    }
    fn tier(&self) -> Tier {
        Tier::Convergence
    }
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let (sigma, wd) = Self::modes(scene);
        let period = 2.0 * PI / wd;
        vec![
            Expected {
                quantity: "decay rate sigma (1/s)",
                value: sigma,
                tol: h * (wd * wd - sigma * sigma).abs(),
            },
            Expected {
                quantity: "period (s)",
                value: period,
                tol: 2.0 * h * sigma * period,
            },
        ]
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let q = out.run.dof("q", "Load");
        let d: Vec<f64> = q.windows(2).map(|w| w[1] - w[0]).collect();
        // least squares for d[j+2] = p d[j+1] + r d[j]: the 2 x 2 normal equations
        let (mut a11, mut a12, mut a22, mut b1, mut b2) = (0.0, 0.0, 0.0, 0.0, 0.0);
        for w in d.windows(3) {
            let (x1, x0, y) = (w[1], w[0], w[2]);
            a11 += x1 * x1;
            a12 += x1 * x0;
            a22 += x0 * x0;
            b1 += x1 * y;
            b2 += x0 * y;
        }
        let det = a11 * a22 - a12 * a12;
        let p = (b1 * a22 - b2 * a12) / det;
        let r = (a11 * b2 - a12 * b1) / det;
        // the roots of z^2 - p z - r: complex for a ringing
        let disc = p * p + 4.0 * r;
        assert!(
            disc < 0.0,
            "the travel rings (the recurrence's roots are complex)"
        );
        let (re, im) = (p / 2.0, (-disc).sqrt() / 2.0);
        let dt = 1.0 / out.run.rate();
        let sigma = -(re.hypot(im)).ln() / dt;
        let omega = im.atan2(re) / dt;
        vec![sigma, 2.0 * PI / omega]
    }
}

/// The turn (rad) a cord makes round the cylinder (centre C, axis, radius
/// R) coming from `p_in` and leaving for `p_out`, turning positively about
/// the axis (`level_t.rs`'s `tangent_turn`, copied).
#[expect(
    clippy::many_single_char_names,
    reason = "the construction's quantities"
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

/// The capstan's slip: a load M and a lighter tail m hung either side of a
/// post on one cord, M > m e (e = e^(mu theta), mu the friction table's
/// for the cord and the post, theta the turn the geometry gives), so the
/// cord slips over the post and the load falls.  For a cord that does not
/// stretch, a = g (M - m e) / (M + m e).  The model's cord keeps its strain
/// on each side, e1 = T1 / `EA` and e2 = T2 / `EA`, so the load moves k =
/// (1 + e1) / (1 + e2) times as fast as the tail; with the tensions steady,
/// T2 = m (g + a2), M g - e T2 = M k a2, solved by fixed point
/// (`docs/building-scenes.md`'s third step; `level_t.rs`'s
/// `capstan_expect`): the tail rises at a2 and the load falls at k a2.  The
/// strands hang straight along their slides, so theta holds while they
/// move.  From rest at t = 0 the load has travelled k a2 T^2 / 2 at T (the
/// last frame) and the tail -a2 T^2 / 2 (its axis is down).
///
/// The step.  Under a constant acceleration a backward Euler's velocity is
/// exact, `v_n` = n h a, and its travel h (`v_1` + ... + `v_n`) = a t^2 / 2 + a h
/// t / 2: the error is exactly a h T / 2, first order, the ratio 2 with no
/// second-order term.  The tolerance is twice it, a h T.  What else enters:
/// the cord is laid at the inextensible answer's tensions (the scene's
/// `pretension`), a few parts in a million from the steady ones, a
/// transient of that share of a newton over the cord's stiffness, 1e-8 m
/// against the step's 1e-5 m at h / 4, damped within milliseconds.
struct CapstanSlip;

impl CapstanSlip {
    /// (`a_load`, `a_tail`): the load's fall and the tail's rise.
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn accelerations(scene: &Json) -> (f64, f64) {
        let cab = cable0(scene);
        let nodes = arr(path(cab, &["nodes"]));
        let w = &nodes[1];
        // the wrap's centre and axis are in the post's frame: into the world by
        // the post's position and quaternion (C.4a's verifier's fault 2: they
        // were read as world quantities, right only for a post at the origin
        // unturned; the convergence tier's moved run holds this)
        let th = tangent_turn(
            node_world(scene, w),
            qrot(
                body_turn(body(scene, st(w, "body"))),
                v3(path(w, &["axis"])),
            ),
            num(path(w, &["radius"])),
            node_world(scene, &nodes[0]),
            node_world(scene, &nodes[2]),
        ) + 2.0 * PI * w.get("turns").map_or(0.0, num);
        let post = st(body(scene, st(w, "body")), "material");
        let e = (mu(scene, st(cab, "material"), post) * th).exp();
        let (mm, m) = (mass(scene, "Load"), mass(scene, "Tail"));
        let ea = num(path(cab, &["EA"]));
        let g = gravity(scene);
        let (gl, gt) = (
            dot(g, axis_of(scene, "Load")),
            dot(g, axis_of(scene, "Tail")),
        );
        assert!(
            mm * gl > m * gt * e,
            "the load outweighs the post's hold: it slips"
        );
        let mut a2 = (mm * gl - m * e * gt) / (mm + m * e);
        let mut k = 1.0;
        for _ in 0..100 {
            let t2 = m * (gt + a2);
            k = (1.0 + e * t2 / ea) / (1.0 + t2 / ea);
            a2 = (mm * gl - m * e * gt) / (mm * k + m * e);
        }
        (k * a2, a2)
    }
}

impl Case for CapstanSlip {
    fn name(&self) -> &'static str {
        "capstan_slip"
    }
    fn tier(&self) -> Tier {
        Tier::Convergence
    }
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let (al, at) = Self::accelerations(scene);
        let t = num(path(scene, &["scenario", "duration"]));
        vec![
            Expected {
                quantity: "load's travel at the end (m)",
                value: al * t * t / 2.0,
                tol: al * h * t,
            },
            Expected {
                quantity: "tail's travel at the end (m)",
                value: -at * t * t / 2.0,
                tol: at * h * t,
            },
        ]
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        assert!(
            (out.run.t[out.run.t.len() - 1] - num(path(&out.run.scene, &["scenario", "duration"])))
                .abs()
                < 1e-12,
            "the last frame is at the duration"
        );
        vec![
            *out.run.dof("q", "Load").last().unwrap(),
            *out.run.dof("q", "Tail").last().unwrap(),
        ]
    }
}

/// An invariance case by its folder: the tackle (a block on a sheave hung
/// from the ceiling, a weight over a second sheave, both with friction, the
/// cord laid at rest so it drops and rings), the wrap over a post (a load
/// on an oblique slide, a tail hung straight, slipping over a rough post),
/// and the same wrap with an external load on the load's body (C.4b: a
/// force table in the world frame with components across the slide as well
/// as along it, applied off the centre of mass, so the motion's turn of
/// each row is what keeps the runs equal).
struct Rigid(&'static str);

impl Case for Rigid {
    fn name(&self) -> &'static str {
        self.0
    }
    fn tier(&self) -> Tier {
        Tier::Invariance
    }
}

// -- the harness -----------------------------------------------------------------------------------------

#[test]
fn every_ladder_case_holds() {
    // every folder has its case, every case its folder
    let mut folders: Vec<String> =
        std::fs::read_dir(involve_testkit::repo_root().join("tests/ladders"))
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
    folders.sort();
    let mut names: Vec<String> = CASES.iter().map(|c| c.name().to_string()).collect();
    names.sort();
    assert_eq!(
        folders, names,
        "tests/ladders/'s folders and the harness's cases"
    );
    for n in &names {
        for f in ["scene.json", "flags"] {
            assert!(folder(n).join(f).is_file(), "tests/ladders/{n}/{f}");
        }
    }
    let t0 = Instant::now();
    let results: Vec<Vec<Row>> = std::thread::scope(|s| {
        let hs: Vec<_> = CASES
            .iter()
            .map(|c| {
                s.spawn(move || match c.tier() {
                    Tier::Convergence => convergence(*c),
                    Tier::Invariance => invariance(*c),
                    Tier::Energy => vec![Row {
                        case: c.name(),
                        quantity: "the energy tier is C.4b's, not built".into(),
                        expected: 0.0,
                        got: f64::NAN,
                        tol: 0.0,
                    }],
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let rows: Vec<&Row> = results.iter().flatten().collect();
    let mut table = String::new();
    let _ = writeln!(
        table,
        "{:<13} {:<70} {:>16} {:>16} {:>11} {:>10}  pass",
        "case", "quantity", "expected", "got", "error", "tolerance"
    );
    for r in &rows {
        let _ = writeln!(
            table,
            "{:<13} {:<70} {:>16.10e} {:>16.10e} {:>11.3e} {:>10.3e}  {}",
            r.case,
            r.quantity,
            r.expected,
            r.got,
            r.error(),
            r.tol,
            if r.pass() { "yes" } else { "NO" }
        );
    }
    let _ = writeln!(
        table,
        "{} rows, {:.2} s",
        rows.len(),
        t0.elapsed().as_secs_f64()
    );
    println!("{table}");
    let failed: Vec<String> = rows
        .iter()
        .filter(|r| !r.pass())
        .map(|r| format!("{} {}", r.case, r.quantity))
        .collect();
    assert!(
        failed.is_empty(),
        "ladder rows outside their tolerance: {failed:?}"
    );
}
