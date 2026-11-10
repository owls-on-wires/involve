//! tendon.npz and summary.md from a run (`run_tendon`'s writing).
//!
//! tendon.npz holds `meta` (the JSON of [`involve_tendon::run::tendon_meta`]
//! as a 0-d unicode array) and one float64 array a field, a row a frame:
//! `t` (F), `q`, `v` (F x nq), `s`, `slide` (F x inner nodes), `tension`,
//! `length`, `rest` (F x segments), `theta` (F x nodes), `wound` (F x
//! drums), `drive` (F x nq), `stop_force`, `stop_gap` (F x stops),
//! `friction` (F x friction rows), `energy` (F x 8) - the order and shapes
//! `np.asarray(list_of_rows, float)` gives Python's.

use std::path::Path;

use involve_scene::json::{DumpOptions, dumps, py_format_g};
use involve_tendon::run::{Run, tendon_meta};
use involve_tendon::{ENERGY_KEYS, TState};

use crate::npy::Array;

/// The tendon arrays' names, in tendon.npz's order.
pub const FIELDS: [&str; 15] = [
    "t",
    "q",
    "v",
    "s",
    "slide",
    "tension",
    "length",
    "rest",
    "theta",
    "wound",
    "drive",
    "stop_force",
    "stop_gap",
    "friction",
    "energy",
];

fn field(ts: &TState, k: &str) -> Vec<f64> {
    match k {
        "t" => vec![ts.t],
        "q" => ts.q.clone(),
        "v" => ts.v.clone(),
        "s" => ts.s.clone(),
        "slide" => ts.slide.clone(),
        "tension" => ts.tension.clone(),
        "length" => ts.length.clone(),
        "rest" => ts.rest.clone(),
        "theta" => ts.theta.clone(),
        "wound" => ts.wound.clone(),
        "drive" => ts.drive.clone(),
        "stop_force" => ts.stop_force.clone(),
        "stop_gap" => ts.stop_gap.clone(),
        "friction" => ts.friction.clone(),
        "energy" => ts.energy.clone(),
        _ => unreachable!("{k}"),
    }
}

/// Writes `run`'s tendon.npz to `path`.
pub fn write_tendon_npz(path: &Path, run: &Run) -> std::io::Result<()> {
    let meta = dumps(&tendon_meta(&run.solver), &DumpOptions::compact());
    let nfr = run.frames.len();
    let mut cols: Vec<(Vec<usize>, Vec<f64>)> = Vec::new();
    for k in FIELDS {
        let mut data = Vec::new();
        let mut width = 0;
        for f in &run.frames {
            let row = field(f, k);
            width = row.len();
            data.extend(row);
        }
        if nfr == 0 {
            width = 0;
        }
        let shape = if k == "t" { vec![nfr] } else { vec![nfr, width] };
        cols.push((shape, data));
    }
    let mut arrays: Vec<(&str, Array)> = vec![("meta", Array::Str(&meta))];
    for (k, (shape, data)) in FIELDS.iter().zip(&cols) {
        arrays.push((k, Array::F64 { shape: shape.clone(), data }));
    }
    crate::npz::write(path, &arrays)
}

/// summary.md's lines for a tendon run as rung R.3 writes them: what the
/// run was and what it cost (`run_tendon`'s notes, Python's wording), the
/// energy accounts, and the error that stopped it.  The route monitors and
/// their events are rung R.5's: this summary says that it has none rather
/// than "No events.", which would claim a check that was not made.
pub fn write_summary(path: &Path, title: &str, run: &Run, wall: f64) -> std::io::Result<()> {
    let sol = &run.solver;
    let c = sol.counters;
    let e = sol.energy();
    let scene = sol.model.scene_path.clone().unwrap_or_else(|| "None".into());
    let mut lines = vec![format!("# {title}"), String::new()];
    let notes = [
        format!("scene: {scene}"),
        "route checks: none (the route monitors are rung R.5 of the Rust engine)".to_string(),
        format!(
            "mode tendon: {} steps of {} s ({} halved), {} Newton iterations, {} frames",
            c.steps,
            py_format_g(sol.model.h, 6),
            c.halvings,
            c.newton_iters,
            run.frames.len()
        ),
        format!("wall time {wall:.1} s"),
        format!(
            "energy (J): {}",
            ENERGY_KEYS.iter().zip(e).map(|(k, v)| format!("{k} {}", py_format_g(v, 6))).collect::<Vec<_>>().join(", ")
        ),
        format!("least-norm Newton directions (SINGULAR_PIVOT): {}", c.least_norm),
    ];
    for n in notes {
        lines.push(format!("- {n}"));
    }
    if let Some(err) = &run.error {
        lines.push(format!("- ABORTED at t = {:.6} s: {err}", sol.t));
    }
    lines.push(String::new());
    lines.push("Events: not monitored by this build (rung R.5).".into());
    std::fs::write(path, lines.join("\n") + "\n")
}
