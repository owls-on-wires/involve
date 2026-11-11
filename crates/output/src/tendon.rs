//! tendon.npz and summary.md's notes from a run (`run_tendon`'s writing).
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
        #[expect(
            clippy::unreachable,
            reason = "k is one of FIELDS: the only caller, write_tendon_npz, iterates them"
        )]
        _ => unreachable!("{k}"),
    }
}

/// Writes `run`'s tendon.npz to `path`.
///
/// # Errors
///
/// The file cannot be written.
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
        let shape = if k == "t" {
            vec![nfr]
        } else {
            vec![nfr, width]
        };
        cols.push((shape, data));
    }
    let mut arrays: Vec<(&str, Array)> = vec![("meta", Array::Str(&meta))];
    for (k, (shape, data)) in FIELDS.iter().zip(&cols) {
        arrays.push((
            k,
            Array::F64 {
                shape: shape.clone(),
                data,
            },
        ));
    }
    crate::npz::write(path, &arrays)
}

/// What the route monitor measured, for the run's notes.
pub struct RouteNotes<'a> {
    /// How many times the spans were checked against the meshes.
    pub checks: usize,
    /// Seconds those checks took.
    pub cpu: f64,
    /// Each (cable, segment, body)'s deepest reach into the body (m), in
    /// key order.
    pub worst: &'a std::collections::BTreeMap<(String, usize, String), f64>,
}

/// summary.md's notes for a tendon run (`run_tendon`'s `notes`, in its
/// words): the scene, the span checks and their time, the steps, halvings,
/// Newton iterations and frames, the wall time, the energy accounts, each
/// span's deepest reach into a body, and the error that stopped the run.
#[must_use]
pub fn run_notes(run: &Run, route: &RouteNotes, wall: f64) -> Vec<String> {
    let sol = &run.solver;
    let c = sol.counters;
    let e = sol.energy();
    let scene = sol
        .model
        .scene_path
        .clone()
        .unwrap_or_else(|| "None".into());
    let mut notes = vec![
        format!("scene: {scene}"),
        format!("route checks: {} ({:.1} s CPU)", route.checks, route.cpu),
        format!(
            "mode tendon: {} steps of {} s ({} halved), {} Newton iterations, {} frames",
            c.steps,
            py_format_g(sol.model.h, 6),
            c.halvings,
            c.newton_iters,
            run.traj.len()
        ),
        format!("wall time {wall:.1} s"),
        format!(
            "energy (J): {}",
            ENERGY_KEYS
                .iter()
                .zip(e)
                .map(|(k, v)| format!("{k} {}", py_format_g(v, 6)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    ];
    for ((cable, j, body), d) in route.worst {
        notes.push(format!(
            "route {cable} segment {j} in {body}: deepest {} mm",
            py_format_g(d * 1e3, 4)
        ));
    }
    if let Some(err) = &run.error {
        notes.push(format!("ABORTED at t = {:.6} s: {err}", sol.t));
    }
    notes
}
