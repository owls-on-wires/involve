//! The platforms (rung V.8): a binary run on reference scenes and its
//! outputs judged by phase R's tolerances (1.0.0's plan, "Acceptance"), the
//! comparison phase R made with its Python tool, written here so that every
//! platform's CI job can make it with nothing but this repository.
//!
//! The binary is this build's, or the one `INVOLVE_PLATFORM_BIN` names
//! (a release binary, another target's); `INVOLVE_PLATFORM_RUNNER` is put in
//! front of it (`qemu-aarch64` runs the arm64 binary on an x86-64 machine).
//! Its `involve version` names its target, and the target decides what is
//! asked: **x86-64 Linux (glibc) to the bit** on the smoke subset, where
//! the reference is this machine's own arithmetic; **every other target
//! within the tolerances** (another libm, another CPU's FMA: the same
//! equations, a different last bit).
//!
//! The tolerances, each with phase R's reason (phase R's plan, 0.2.0, "Acceptance
//! against the reference"; the Python tool's documentation, kept here):
//!
//! - `q` (m, rad) and `tension` (N) at every output frame: |got - ref| <=
//!   max(abs, 1e-6 |ref|), abs 1e-9 for coordinates and `NEWTON_TOL` (taken
//!   from the engine's constants, never copied) for tensions. Both solve the
//!   same equations to `NEWTON_TOL`, so two correct implementations agree to
//!   well under 1e-6; a near-slack tension is known only to the residual its
//!   step was accepted at.
//! - trajectory.npz: `t`, `X`, `Q`, `angle`, `x` at the coordinate
//!   tolerance and `tension` at the tension one; the fields the tendon mode
//!   fills with constants (`ctype`, `cbody`, `reaction`, `bb_depth_end`,
//!   `motor_current`) equal, NaN for NaN.
//! - every array the reference has, with its dtype and shape (the same
//!   frames, coordinates, segments, nodes, drums, stops), and no other; the
//!   metadata key for key, the scene's path and the writer's version aside,
//!   its text and integers equal and its numbers (the cables' rest arc
//!   lengths `s`, the duration) at the coordinate tolerance: they are
//!   computed from the geometry by the platform's libm like `x` is (rung
//!   C.1: Windows's CRT put another last bit into r4's `s`).
//! - the steps: the same frames and steps; a reference with no halving
//!   needs none, else the halvings within 1 % of the reference's over the
//!   run (the reference records totals only, so the per-step rule "within
//!   one" is judged through them).
//! - events.csv: the same rows (time, kind, place) in the same order; a
//!   value that differs in its text must be a number within the
//!   coordinate tolerance (`depth=0.000349977`).
//! - summary.md line for line with the scene's path, the wall time and the
//!   CPU masked; where the run is not the reference's to the bit, the
//!   Newton count and the energy line are reported instead of held (two
//!   correct engines may take another iteration to the same tolerance).
//!
//! The other tendon arrays (`v`, `s`, `slide`, ...) are reported with their
//! worst difference in units of the tolerance, as phase R reported them.
//!
//! Two tests: the smoke subset (fast tier, committed: the T1 hang, capstan,
//! drum, stop, faults and (since rung E.5) spring scenes, r4's stroke and
//! its broken route), and the
//! 38 runs R.8 ran under qemu (T1's 34, T2's two, L5's `push_mu0` and
//! `stroke`), against this build's own outputs held to the golden digests,
//! when `INVOLVE_PLATFORM_BIN` names another binary (rung C.3).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

use involve_scene::json::{Json, loads};

/// Relative tolerance on `q` and the tensions.
const REL_TOL: f64 = 1e-6;
/// Absolute floor on coordinates (m, rad).
const ABS_TOL: f64 = 1e-9;
/// Absolute floor on tensions (N): the residual a step is accepted at.
const TENSION_ABS_TOL: f64 = involve_geom::consts::NEWTON_TOL;
/// The halvings over a run may differ by at most this share of the
/// reference's total.
const HALVING_SHARE: f64 = 0.01;
/// The tendon.npz arrays the tolerance is stated for.
const HELD: [&str; 2] = ["q", "tension"];
/// The trajectory.npz arrays held at the tolerances.
const TRAJ_HELD: [&str; 6] = ["t", "X", "Q", "angle", "x", "tension"];
/// The trajectory.npz arrays the tendon mode fills with constants: equal.
const TRAJ_EXACT: [&str; 5] = [
    "ctype",
    "cbody",
    "reaction",
    "bb_depth_end",
    "motor_current",
];

/// The binary under test and how it is started.
struct Bin {
    /// The runner's words (empty: none), then the binary.
    argv: Vec<OsString>,
    /// Its `involve version` target line.
    target: String,
}

impl Bin {
    fn from_env() -> Bin {
        let bin: OsString = std::env::var_os("INVOLVE_PLATFORM_BIN")
            .unwrap_or_else(|| env!("CARGO_BIN_EXE_involve").into());
        let mut argv: Vec<OsString> = std::env::var("INVOLVE_PLATFORM_RUNNER")
            .unwrap_or_default()
            .split_whitespace()
            .map(OsString::from)
            .collect();
        argv.push(bin);
        let mut b = Bin {
            argv,
            target: String::new(),
        };
        let o = b
            .command()
            .arg("version")
            .output()
            .expect("the binary runs");
        let text = String::from_utf8_lossy(&o.stdout).into_owned();
        assert!(
            o.status.success(),
            "involve version: {:?}\n{text}{}",
            o.status,
            String::from_utf8_lossy(&o.stderr)
        );
        b.target = text
            .lines()
            .find_map(|l| l.strip_prefix("target "))
            .unwrap_or_else(|| panic!("no target line in {text}"))
            .to_string();
        println!("binary {:?}\n{text}", b.argv);
        b
    }

    fn command(&self) -> Command {
        let mut c = Command::new(&self.argv[0]);
        c.args(&self.argv[1..]);
        c
    }

    /// Whether this target's outputs must be the reference's bits.
    fn bits(&self) -> bool {
        self.target == "x86_64-unknown-linux-gnu"
    }
}

/// What a comparison found: failures, reported lines, and whether the run
/// is the reference's to the bit (every npz array, events.csv, summary.md).
#[derive(Default)]
struct Verdict {
    fails: Vec<String>,
    info: Vec<String>,
    bitwise: bool,
}

/// The worst |got - ref| / max(abs, `REL_TOL` |ref|) (<= 1 passes) and its
/// flat index; NaN against NaN is 0, NaN against a number infinite.
fn worst(r: &[f64], g: &[f64], abs: f64) -> (f64, usize) {
    let mut w = (0.0_f64, 0);
    for (i, (a, b)) in r.iter().zip(g).enumerate() {
        let e = if a.is_nan() || b.is_nan() {
            if a.is_nan() && b.is_nan() {
                0.0
            } else {
                f64::INFINITY
            }
        } else if a.is_infinite() || b.is_infinite() {
            // the same infinity is equal, anything else is the worst
            if a.to_bits() == b.to_bits() {
                0.0
            } else {
                f64::INFINITY
            }
        } else {
            (b - a).abs() / abs.max(REL_TOL * a.abs())
        };
        if e > w.0 {
            w = (e, i);
        }
    }
    w
}

/// An npz's members by name: (dtype, shape, raw bytes, as f64 when numeric).
type Members = Vec<(String, involve_viewer::npz::Array)>;

fn members(p: &Path) -> Members {
    let mut z =
        involve_viewer::npz::Npz::open(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    let mut names = z.files();
    names.sort();
    names
        .into_iter()
        .map(|n| {
            let a = z
                .array(&n)
                .unwrap_or_else(|e| panic!("{}: {n}: {e}", p.display()));
            (n.trim_end_matches(".npy").to_string(), a)
        })
        .collect()
}

/// The metadata member as JSON key/value pairs, `except` removed.
fn meta(a: &involve_viewer::npz::Array, except: &[&str]) -> Vec<(String, Json)> {
    let text = a.to_str().expect("meta is a string");
    let Ok(Json::Object(mut kv)) = loads(&text) else {
        panic!("meta is a JSON object")
    };
    kv.retain(|(k, _)| !except.contains(&k.as_str()));
    kv
}

/// What [`meta_close`] found: whether the two are the same JSON to the
/// bit, what fails, and the worst number's difference in units of the
/// coordinate tolerance with where it is.
#[derive(Default)]
struct MetaDiff {
    same: bool,
    fails: Vec<String>,
    worst: Option<(f64, String)>,
}

/// The reference's meta `want` against this run's `got` at `at` (a path such as
/// `meta.cables[2].s[4]`): objects key for key in order, arrays item for
/// item, numbers within the coordinate tolerance (the meta's numbers are
/// lengths and times, `s` and `duration`), everything else equal.
fn meta_close(at: &str, want: &Json, got: &Json, diff: &mut MetaDiff) {
    if at == "meta" {
        diff.same = true;
    }
    match (want, got) {
        (Json::Object(wo), Json::Object(go)) => {
            let (ka, kb): (Vec<&String>, Vec<&String>) = (
                wo.iter().map(|e| &e.0).collect(),
                go.iter().map(|e| &e.0).collect(),
            );
            if ka != kb {
                diff.same = false;
                diff.fails
                    .push(format!("{at}: keys {kb:?}, the reference's {ka:?}"));
                return;
            }
            for ((k, wv), (_, gv)) in wo.iter().zip(go) {
                meta_close(&format!("{at}.{k}"), wv, gv, diff);
            }
        }
        (Json::Array(wa), Json::Array(ga)) => {
            if wa.len() != ga.len() {
                diff.same = false;
                diff.fails.push(format!(
                    "{at}: {} items, the reference's {}",
                    ga.len(),
                    wa.len()
                ));
                return;
            }
            for (i, (wv, gv)) in wa.iter().zip(ga).enumerate() {
                meta_close(&format!("{at}[{i}]"), wv, gv, diff);
            }
        }
        (Json::Float(wf), Json::Float(gf)) => {
            if wf.to_bits() == gf.to_bits() {
                return;
            }
            diff.same = false;
            let w = worst(&[*wf], &[*gf], ABS_TOL).0;
            if diff.worst.as_ref().is_none_or(|(v, _)| w > *v) {
                diff.worst = Some((w, at.to_string()));
            }
            if w > 1.0 {
                diff.fails.push(format!(
                    "{at}: {gf:e}, the reference's {wf:e} ({w:.3e} x the tolerance)"
                ));
            }
        }
        _ => {
            if want != got {
                diff.same = false;
                diff.fails.push(format!(
                    "{at}: {}, the reference's {}",
                    got.brief(),
                    want.brief()
                ));
            }
        }
    }
}

/// One npz file against the reference's: `held` at their tolerances,
/// `exact` equal, the rest reported; returns whether the held arrays are
/// the reference's bits.
fn compare_npz(
    file: &str,
    reference: &Path,
    got: &Path,
    held: &[&str],
    exact: &[&str],
    verdict: &mut Verdict,
) -> bool {
    let (rm, gm) = (members(&reference.join(file)), members(&got.join(file)));
    let rn: Vec<&String> = rm.iter().map(|m| &m.0).collect();
    let gn: Vec<&String> = gm.iter().map(|m| &m.0).collect();
    if rn != gn {
        verdict
            .fails
            .push(format!("{file}: members {gn:?}, the reference's {rn:?}"));
        return false;
    }
    let mut bits = true;
    for ((name, a), (_, b)) in rm.iter().zip(&gm) {
        if name == "meta" {
            let except = ["scene", "involve"];
            let (r, g) = (
                Json::Object(meta(a, &except)),
                Json::Object(meta(b, &except)),
            );
            let mut m = MetaDiff::default();
            meta_close("meta", &r, &g, &mut m);
            bits &= m.same;
            for f in m.fails {
                verdict.fails.push(format!(
                    "{file}: meta differs (scene and version aside): {f}"
                ));
            }
            verdict.info.push(match m.worst {
                Some((w, at)) => format!("held {file} meta {w:.3e} at {at}"),
                None => format!("held {file} meta equal"),
            });
            continue;
        }
        if a.dtype != b.dtype || a.shape != b.shape {
            verdict.fails.push(format!(
                "{file} {name}: {} {:?}, the reference's {} {:?}",
                b.dtype.name(),
                b.shape,
                a.dtype.name(),
                a.shape
            ));
            continue;
        }
        let same = a.data == b.data;
        if exact.contains(&name.as_str()) || a.to_f64().is_none() {
            // integers, strings and the constant fields: equal (NaN for
            // NaN is equal bytes: the writer has one NaN)
            if !same {
                verdict
                    .fails
                    .push(format!("{file} {name}: not equal to the reference's"));
            }
            continue;
        }
        let (x, y) = (a.to_f64().unwrap(), b.to_f64().unwrap());
        let abs = if name == "tension" {
            TENSION_ABS_TOL
        } else {
            ABS_TOL
        };
        let (w, at) = worst(&x, &y, abs);
        let line = format!("{file} {name} {w:.3e}");
        if held.contains(&name.as_str()) {
            bits &= same;
            if w > 1.0 {
                verdict.fails.push(format!(
                    "{file} {name}: worst difference {w:.3e} x the tolerance at flat index {at} \
                     (reference {:e}, this run {:e})",
                    x[at], y[at]
                ));
            }
            verdict.info.push(format!("held {line}"));
        } else {
            verdict.info.push(format!("info {line}"));
        }
    }
    bits
}

/// (steps, halvings, Newton iterations, frames) from summary.md's step line.
fn counts(summary: &str) -> Option<(u64, u64, u64, u64)> {
    let l = summary
        .lines()
        .find_map(|l| l.strip_prefix("- mode tendon: "))?;
    // "2425 steps of 0.0002 s (0 halved), 7381 Newton iterations, 486 frames"
    let w: Vec<&str> = l.split_whitespace().collect();
    let num = |i: usize| {
        w.get(i)?
            .trim_matches(|c: char| !c.is_ascii_digit())
            .parse()
            .ok()
    };
    Some((num(0)?, num(5)?, num(7)?, num(10)?))
}

/// summary.md's lines with what a run cannot repeat masked; unless `exact`,
/// the Newton count and the energy line too.
fn masked(summary: &str, exact: bool) -> Vec<String> {
    summary
        .lines()
        .map(|l| {
            if l.starts_with("- scene: ") {
                return "- scene: *".to_string();
            }
            if l.starts_with("- wall time ") {
                return "- wall time *".to_string();
            }
            if let (true, Some(i)) = (l.starts_with("- route checks: "), l.find(" (")) {
                return format!("{} (* CPU)", &l[..i]);
            }
            if !exact {
                if l.starts_with("- energy (J): ") {
                    return "- energy (J): *".to_string();
                }
                if let (Some(a), Some(b)) = (l.find("), "), l.find(" Newton iterations")) {
                    return format!("{}), * Newton{}", &l[..a], &l[b + 7..]);
                }
            }
            l.to_string()
        })
        .collect()
}

/// A `k=v` value of events.csv within the coordinate tolerance of the
/// reference's, or equal as text.
fn value_close(r: &str, g: &str) -> bool {
    let (rp, gp): (Vec<&str>, Vec<&str>) = (r.split(' ').collect(), g.split(' ').collect());
    rp.len() == gp.len()
        && rp.iter().zip(&gp).all(|(a, b)| {
            if a == b {
                return true;
            }
            let (Some((ka, va)), Some((kb, vb))) = (a.split_once('='), b.split_once('=')) else {
                return false;
            };
            match (ka == kb, va.parse::<f64>(), vb.parse::<f64>()) {
                (true, Ok(x), Ok(y)) => worst(&[x], &[y], ABS_TOL).0 <= 1.0,
                _ => false,
            }
        })
}

/// One run's four files against the reference's (the module says how).
fn compare(r: &Path, g: &Path) -> Verdict {
    let mut v = Verdict::default();
    let read = |p: PathBuf| std::fs::read(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    let tendon_bits = compare_npz("tendon.npz", r, g, &HELD, &[], &mut v);
    let traj_bits = compare_npz("trajectory.npz", r, g, &TRAJ_HELD, &TRAJ_EXACT, &mut v);
    // events
    let (re, ge) = (read(r.join("events.csv")), read(g.join("events.csv")));
    let events_bits = re == ge;
    let rows = |b: &[u8]| -> Vec<Vec<String>> {
        String::from_utf8_lossy(b)
            .lines()
            .map(|l| l.splitn(4, ',').map(str::to_string).collect())
            .collect()
    };
    let (rr, gr) = (rows(&re), rows(&ge));
    if rr.len() != gr.len()
        || rr
            .iter()
            .zip(&gr)
            .any(|(a, b)| a[..a.len().min(3)] != b[..b.len().min(3)])
    {
        v.fails.push(format!(
            "events differ: the reference's {rr:?}, this run's {gr:?}"
        ));
    } else if !events_bits {
        for (a, b) in rr.iter().zip(&gr) {
            if a != b && !(a.len() == 4 && b.len() == 4 && value_close(&a[3], &b[3])) {
                v.fails.push(format!("event values differ: {a:?} / {b:?}"));
            }
        }
        v.info.push(format!(
            "events equal ({} rows), their values within the tolerance",
            rr.len() - 1
        ));
    } else {
        v.info
            .push(format!("events.csv to the byte ({} rows)", rr.len() - 1));
    }
    // steps
    let (rs, gs) = (
        String::from_utf8_lossy(&read(r.join("summary.md"))).into_owned(),
        String::from_utf8_lossy(&read(g.join("summary.md"))).into_owned(),
    );
    match (counts(&rs), counts(&gs)) {
        (Some((st_r, hv_r, nw_r, fr_r)), Some((st_g, hv_g, nw_g, fr_g))) => {
            v.info.push(format!(
                "steps {st_g} / ref {st_r}, halved {hv_g} / {hv_r}, Newton {nw_g} / {nw_r}, \
                 frames {fr_g} / {fr_r}"
            ));
            if fr_r != fr_g {
                v.fails
                    .push(format!("frames {fr_g}, the reference's {fr_r}"));
            }
            if hv_r == 0 && hv_g != 0 {
                v.fails.push(format!(
                    "{hv_g} halvings where the reference accepted every step unhalved"
                ));
            }
            #[expect(clippy::cast_precision_loss, reason = "step counts are far below 2^52")]
            if hv_g.abs_diff(hv_r) as f64 > HALVING_SHARE * hv_r as f64 {
                v.fails.push(format!(
                    "halvings {hv_g}, the reference's {hv_r} (more than 1 % apart)"
                ));
            }
            if hv_g == hv_r && st_g != st_r {
                v.fails
                    .push(format!("steps {st_g}, the reference's {st_r}"));
            }
        }
        _ => v.fails.push("no step line in summary.md".to_string()),
    }
    let bitwise_arrays = tendon_bits && traj_bits;
    let (ml, gl) = (masked(&rs, bitwise_arrays), masked(&gs, bitwise_arrays));
    if ml != gl {
        let diff: Vec<String> = ml
            .iter()
            .zip(&gl)
            .filter(|(a, b)| a != b)
            .map(|(a, b)| format!("{a:?} / {b:?}"))
            .collect();
        v.fails.push(format!(
            "summary.md differs: {} ({} lines, the reference's {})",
            diff.join("; "),
            gl.len(),
            ml.len()
        ));
    }
    if !bitwise_arrays {
        let energy = |s: &str| {
            s.lines()
                .find(|l| l.starts_with("- energy"))
                .unwrap_or("")
                .to_string()
        };
        v.info.push(format!(
            "energy line: reference {:?}, this run {:?}",
            energy(&rs),
            energy(&gs)
        ));
    }
    v.bitwise = bitwise_arrays && events_bits && masked(&rs, true) == masked(&gs, true);
    v
}

/// Runs `scenes` (name, scene.json, the reference's folder) with `bin` into
/// `out`, several at a time, and compares each; panics naming every run
/// that fails, after printing every verdict.
fn run_and_compare(bin: &Bin, tag: &str, scenes: &[(String, PathBuf, PathBuf)], need_bits: bool) {
    let out = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), tag);
    let jobs = std::env::var("INVOLVE_PLATFORM_JOBS")
        .ok()
        .and_then(|j| j.parse().ok())
        .unwrap_or_else(|| {
            std::thread::available_parallelism()
                .map_or(2, std::num::NonZero::get)
                .min(8)
        });
    let next = Mutex::new(0_usize);
    let results: Mutex<Vec<(usize, String, Verdict, f64)>> = Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..jobs.max(1) {
            s.spawn(|| {
                loop {
                    let i = {
                        let mut n = next.lock().unwrap();
                        *n += 1;
                        *n - 1
                    };
                    let Some((name, scene, reference)) = scenes.get(i) else {
                        return;
                    };
                    let dir = out.join(name.replace('/', "_"));
                    let t0 = std::time::Instant::now();
                    let o = bin
                        .command()
                        .arg("run")
                        .arg(scene)
                        .arg("--out")
                        .arg(&dir)
                        .arg("-q")
                        .output()
                        .expect("the binary runs");
                    let wall = t0.elapsed().as_secs_f64();
                    let v = if o.status.success() {
                        compare(reference, &dir)
                    } else {
                        Verdict {
                            fails: vec![format!(
                                "exit {:?}: {}",
                                o.status.code(),
                                String::from_utf8_lossy(&o.stderr)
                            )],
                            ..Verdict::default()
                        }
                    };
                    results.lock().unwrap().push((i, name.clone(), v, wall));
                }
            });
        }
    });
    let mut results = results.into_inner().unwrap();
    results.sort_by_key(|r| r.0);
    let mut bad = Vec::new();
    let mut bitwise = 0;
    for (_, name, mut v, wall) in results {
        if need_bits && !v.bitwise {
            v.fails.push(format!(
                "not the reference's bits on {} (required there)",
                bin.target
            ));
        }
        bitwise += usize::from(v.bitwise);
        println!(
            "{} {name} ({wall:.2} s){}",
            if v.fails.is_empty() { "ok  " } else { "FAIL" },
            if v.bitwise { ", to the bit" } else { "" }
        );
        for l in v.fails.iter().map(|f| format!("FAIL {f}")).chain(v.info) {
            println!("       {l}");
        }
        if !v.fails.is_empty() {
            bad.push(name);
        }
    }
    println!(
        "{} of {} runs within the tolerances on {}, {bitwise} of them to the bit \
         (REL_TOL {REL_TOL:e}, ABS_TOL {ABS_TOL:e} on q, {TENSION_ABS_TOL:e} N on tension)",
        scenes.len() - bad.len(),
        scenes.len(),
        bin.target
    );
    assert!(bad.is_empty(), "outside the tolerances: {bad:?}");
    let _ = std::fs::remove_dir_all(&out);
}

/// The smoke subset (fast tier, committed): every run within the
/// tolerances, and on x86-64 Linux to the bit.
#[test]
fn the_smoke_runs_within_the_tolerances() {
    let bin = Bin::from_env();
    let mut scenes = Vec::new();
    for set in ["T1", "T2"] {
        let dir = involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join(set);
        for e in std::fs::read_dir(&dir).unwrap() {
            let p = e.unwrap().path();
            if p.join("scene.json").is_file() {
                let name = format!("{set}/{}", p.file_name().unwrap().to_string_lossy());
                scenes.push((name, p.join("scene.json"), p));
            }
        }
    }
    scenes.sort();
    // eight since rung E.5 (1.6.0) added T1/spring
    assert_eq!(scenes.len(), 8, "the smoke subset's eight runs");
    let bits = bin.bits();
    run_and_compare(&bin, "platform-smoke", &scenes, bits);
}

/// The 38 runs R.8 ran on arm64: T1's 34, T2's two, L5's `push_mu0` and
/// `stroke`, each started as the manifest says its start checks pass
/// (plainly, the checks run), within the tolerances.  From rung C.3 the
/// scenes are the committed golden ones (`tests/golden/`) and the outputs
/// the binary is held to are this build's own (one writer for every frozen
/// output: the reference set no longer holds T1's, T2's and L5's), first
/// held to the golden digests to the bit, so the reference is the digests'.
/// Run when `INVOLVE_PLATFORM_BIN` names another binary (`tools/
/// platform-check.sh` with `PLATFORM_CHECK_FULL=1`); this build against
/// itself is `golden.rs`'s comparison, to the bit.
#[test]
fn the_reference_runs_within_the_tolerances() {
    if std::env::var_os("INVOLVE_PLATFORM_BIN").is_none() {
        println!(
            "SKIPPED: the platform comparison's 38 runs compare another binary \
             (INVOLVE_PLATFORM_BIN) with this build's; this build's own are golden.rs's"
        );
        return;
    }
    let bin = Bin::from_env();
    let runs: Vec<involve_golden::GoldenRun> =
        involve_golden::golden_runs(&involve_testkit::manifest_path())
            .unwrap()
            .into_iter()
            .filter(|r| {
                r.name.starts_with("T1/")
                    || r.name.starts_with("T2/")
                    || r.name == "L5/push_mu0"
                    || r.name == "L5/stroke"
            })
            .collect();
    assert_eq!(runs.len(), 38, "R.8's 38 runs");
    assert!(
        runs.iter().all(|r| !r.no_check),
        "the 38 runs' start checks pass"
    );
    // the reference outputs: this build's binary, from the golden root as
    // the digests are made, and the digests' to the bit
    let root = involve_golden::golden_dir();
    let refs = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "platform-references");
    involve_golden::run_golden(
        &|| Command::new(env!("CARGO_BIN_EXE_involve")),
        &root,
        &runs,
        &refs,
        involve_golden::jobs(),
    )
    .unwrap();
    let want = involve_golden::Digests::read(&involve_golden::digests_path()).unwrap();
    for r in &runs {
        let (_, _, digests, _) = want.run(&r.name).unwrap();
        for (i, f) in involve_golden::FILES.iter().enumerate() {
            assert_eq!(
                involve_golden::digest(&refs.join(&r.name), f).unwrap(),
                digests[i],
                "{}: this build's {f} is not the golden digests' (golden.rs says more)",
                r.name
            );
        }
    }
    let scenes: Vec<(String, PathBuf, PathBuf)> = runs
        .iter()
        .map(|r| {
            (
                r.name.clone(),
                root.join(&r.name).join("scene.json"),
                refs.join(&r.name),
            )
        })
        .collect();
    run_and_compare(&bin, "platform-reference", &scenes, false);
    let _ = std::fs::remove_dir_all(&refs);
}

/// The comparison's own rules, on numbers whose verdict is known: a
/// comparison that passed everything would pass the platform test too.
#[test]
fn the_tolerances_judge_what_they_should() {
    // within: 1e-6 relative, or the absolute floor near zero
    assert!(worst(&[1.0], &[1.0 + 0.9e-6], ABS_TOL).0 <= 1.0);
    assert!(worst(&[1.0], &[1.0 + 1.1e-6], ABS_TOL).0 > 1.0);
    assert!(worst(&[0.0], &[0.9e-9], ABS_TOL).0 <= 1.0);
    assert!(worst(&[0.0], &[1.1e-9], ABS_TOL).0 > 1.0);
    assert!(worst(&[0.0], &[0.9e-8], TENSION_ABS_TOL).0 <= 1.0);
    // NaN against NaN equal, against a number the worst; the index found
    assert_eq!(
        worst(&[f64::NAN, 2.0], &[f64::NAN, 2.0], ABS_TOL)
            .0
            .to_bits(),
        0
    );
    assert_eq!(
        worst(&[1.0, f64::NAN], &[1.0, 0.0], ABS_TOL),
        (f64::INFINITY, 1)
    );
    assert_eq!(
        worst(&[f64::INFINITY], &[f64::INFINITY], ABS_TOL)
            .0
            .to_bits(),
        0
    );
    assert!(
        worst(&[f64::INFINITY], &[f64::NEG_INFINITY], ABS_TOL)
            .0
            .is_infinite()
    );
    // the meta: numbers at the coordinate tolerance, the rest equal, a
    // number's last bit making it not the reference's bits (rung C.1)
    let meta_of = |s: &str| loads(s).unwrap();
    let judge = |r: &str, g: &str| {
        let mut m = MetaDiff::default();
        meta_close("meta", &meta_of(r), &meta_of(g), &mut m);
        (m.same, m.fails.len())
    };
    let r = r#"{"cables": [{"name": "c", "s": [8.112056042130692e-19, 0.0046955595149217565]}], "samples": 0}"#;
    assert_eq!(judge(r, r), (true, 0));
    let last_bit = r#"{"cables": [{"name": "c", "s": [9.73446725055683e-18, 0.00469555951492176]}], "samples": 0}"#;
    assert_eq!(judge(r, last_bit), (false, 0));
    let far = r#"{"cables": [{"name": "c", "s": [8.112056042130692e-19, 0.0047]}], "samples": 0}"#;
    assert_eq!(judge(r, far), (false, 1));
    let renamed = r#"{"cables": [{"name": "d", "s": [8.112056042130692e-19, 0.0046955595149217565]}], "samples": 0}"#;
    assert_eq!(judge(r, renamed), (false, 1));
    let shorter = r#"{"cables": [{"name": "c", "s": [8.112056042130692e-19]}], "samples": 0}"#;
    assert_eq!(judge(r, shorter), (false, 1));
    let rekeyed = r#"{"cables": [{"name": "c", "s": [8.112056042130692e-19, 0.0046955595149217565]}], "samples": 1}"#;
    assert_eq!(judge(r, rekeyed), (false, 1));
    // event values: numbers within the tolerance, everything else as text
    assert!(value_close(
        "segment=1 depth=0.000349977",
        "segment=1 depth=0.000349977"
    ));
    assert!(value_close("depth=0.000349977", "depth=0.0003499770001"));
    assert!(!value_close("depth=0.000349977", "depth=0.00034998"));
    assert!(!value_close("segment=1", "segment=2"));
    assert!(!value_close("stop=A.land|B.collar", "stop=A.land|C.collar"));
    assert!(!value_close("node=1 in_deg=0", "node=1"));
    // the step line
    assert_eq!(
        counts(
            "x\n- mode tendon: 2425 steps of 0.0002 s (3 halved), 7381 Newton iterations, 486 frames\n"
        ),
        Some((2425, 3, 7381, 486))
    );
    assert_eq!(counts("- mode tendon: 12 steps"), None);
    // what a run cannot repeat, and what a run not to the bit may differ in
    let a = "- scene: a\n- route checks: 6 (0.3 s CPU)\n- mode tendon: 25 steps of 0.0002 s (0 halved), 42 Newton iterations, 6 frames\n- wall time 0.7 s\n- energy (J): in 1";
    let b = "- scene: b\n- route checks: 6 (0.9 s CPU)\n- mode tendon: 25 steps of 0.0002 s (0 halved), 43 Newton iterations, 6 frames\n- wall time 0.2 s\n- energy (J): in 2";
    assert_ne!(masked(a, true), masked(b, true));
    assert_eq!(masked(a, false), masked(b, false));
}
