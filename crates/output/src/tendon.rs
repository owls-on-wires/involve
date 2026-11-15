//! tendon.npz and summary.md's notes from a run (`run_tendon`'s writing).
//!
//! tendon.npz holds `meta` (the JSON of [`involve_tendon::run::tendon_meta`]
//! as a 0-d unicode array) and one float64 array a field, a row a frame:
//! `t` (F), `q`, `v` (F x nq), `s`, `slide` (F x inner nodes), `tension`,
//! `length`, `rest` (F x segments), `theta` (F x nodes), `wound` (F x
//! drums), `drive` (F x nq), `stop_force`, `stop_gap` (F x stops),
//! `friction` (F x friction rows), `energy` (F x 8) - the order and shapes
//! `np.asarray(list_of_rows, float)` gives Python's.

use std::io::{Seek, Write};
use std::path::Path;

use involve_scene::json::{DumpOptions, dumps, py_format_g};
use involve_tendon::run::{Run, tendon_meta};
use involve_tendon::{ENERGY_KEYS, TState};

use crate::npy::Array;
use crate::npz::NpzWriter;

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

/// Writes `run`'s tendon.npz to `path`, straight to the file (`involve
/// run` writes through [`write_tendon`] into a `.part`).
///
/// # Errors
///
/// The file cannot be written.
pub fn write_tendon_npz(path: &Path, run: &Run) -> std::io::Result<()> {
    let file = std::io::BufWriter::new(std::fs::File::create(path)?);
    write_tendon(file, run).map(|_| ())
}

/// Writes `run`'s tendon.npz to `w`, one field at a time: each is gathered
/// from the frames just before it is written (rung V.4; the bytes are
/// those of gathering them all first).
///
/// # Errors
///
/// The writer fails.
pub fn write_tendon<W: Write + Seek>(w: W, run: &Run) -> std::io::Result<W> {
    let meta = dumps(&tendon_meta(&run.solver), &DumpOptions::compact());
    let nfr = run.frames.len();
    let mut z = NpzWriter::new(w);
    z.add("meta", &Array::Str(&meta))?;
    for k in FIELDS {
        // sized once: the estimate counts one field, not a doubling's slack
        let mut data =
            Vec::with_capacity(nfr * run.frames.first().map_or(0, |f| field(f, k).len()));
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
        z.add(k, &Array::F64 { shape, data: &data })?;
    }
    z.finish()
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
/// span's deepest reach into a body, the error that stopped the run, and
/// (rung V.4) the interrupt or cap that stopped it: `stopped: interrupted
/// at t = ...`.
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
    // steps accepted at float64's floor (rung M.4a; since rung S.3 at the halving's floor or on a
    // step a damped cord's stiffness sets, so the line no longer says "at the smallest step
    // size"): said only when there were any, so a run with none (every golden run) writes the
    // lines it always did
    if c.at_floor > 0 {
        notes.insert(
            3,
            format!(
                "{} step{} accepted with the residual at float64's resolution (within {} times \
                 one double's reach of every quantity it depends on)",
                c.at_floor,
                if c.at_floor == 1 { "" } else { "s" },
                py_format_g(involve_tendon::linalg::FLOOR_ULPS, 6)
            ),
        );
    }
    // steps split at the instant a damped segment came taut (rung P.1, GOAL.md v1.5 item 1):
    // said only when there were any, after the floor's line, so a run with none writes the lines
    // it always did
    if c.splits > 0 {
        let at = if c.at_floor > 0 { 4 } else { 3 };
        notes.insert(
            at,
            format!(
                "{} step{} split at the instant a damped segment came taut (each counted once \
                 above)",
                c.splits,
                if c.splits == 1 { "" } else { "s" }
            ),
        );
    }
    for ((cable, j, body), d) in route.worst {
        notes.push(format!(
            "route {cable} segment {j} in {body}: deepest {} mm",
            py_format_g(d * 1e3, 4)
        ));
    }
    if let Some(err) = &run.error {
        notes.push(format!("ABORTED at t = {:.6} s: {err}", sol.t));
    }
    // a run stopped from outside (rung V.4): an interrupt or a cap, and
    // where its frames end (the last output frame before it)
    if let Some(st) = &run.stopped {
        notes.push(format!(
            "stopped: {} at t = {:.6} s; the frames end at t = {:.6} s",
            st.reason,
            st.t,
            run.traj.last().map_or(0.0, |f| f.t)
        ));
    }
    notes
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A slide hanging on a cord, the fields the tendon mode reads.
    const HANG: &str = r#"{"involve_scene": 3,
     "bodies": [{"name": "Top", "kind": "fixed"},
                {"name": "Load", "kind": "slide", "position": [0, 0, -0.4], "mass": 0.2, "axis": [0, 0, -1]}],
     "scenario": {"duration": 0.01, "output_rate": 200.0},
     "solver": {"mode": "tendon"},
     "tendons": {"cables": [{"name": "c", "EA": 2000.0, "diameter": 0.0005,
                             "nodes": [{"type": "end", "body": "Top", "point": [0, 0, 0]},
                                       {"type": "end", "body": "Load", "point": [0, 0, 0]}]}]}}"#;

    /// The floor's line (rung M.4a, its words narrowed in M.4b to what the check proves, and in
    /// S.3 to no step size, the acceptance now also on a damped cord's step at any depth): said
    /// only when a step was accepted there, after the step line, never claiming that no double
    /// is nearer the root.
    #[test]
    fn the_floor_line_says_what_the_check_proves() {
        let sc = involve_scene::Scene::parse(HANG, None).unwrap();
        let mut run = involve_tendon::run(&sc, None, None).unwrap();
        let worst = std::collections::BTreeMap::new();
        let route = RouteNotes {
            checks: 0,
            cpu: 0.0,
            worst: &worst,
        };
        let plain = run_notes(&run, &route, 0.0);
        assert!(!plain.iter().any(|n| n.contains("float64")), "{plain:?}");
        run.solver.counters.at_floor = 2;
        let notes = run_notes(&run, &route, 0.0);
        assert_eq!(notes.len(), plain.len() + 1);
        assert!(notes[2].starts_with("mode tendon:"), "{notes:?}");
        assert_eq!(
            notes[3],
            "2 steps accepted with the residual at float64's resolution (within 4 times one \
             double's reach of every quantity it depends on)"
        );
        assert!(!notes[3].contains("nearer"));
        run.solver.counters.at_floor = 1;
        assert!(run_notes(&run, &route, 0.0)[3].starts_with("1 step accepted"));
    }

    /// The split's line (rung P.1): said only when a step was split, after the floor's line.
    #[test]
    fn the_split_line_is_said_only_when_a_step_was_split() {
        let sc = involve_scene::Scene::parse(HANG, None).unwrap();
        let mut run = involve_tendon::run(&sc, None, None).unwrap();
        let worst = std::collections::BTreeMap::new();
        let route = RouteNotes {
            checks: 0,
            cpu: 0.0,
            worst: &worst,
        };
        let plain = run_notes(&run, &route, 0.0);
        assert!(!plain.iter().any(|n| n.contains("split")), "{plain:?}");
        run.solver.counters.splits = 3;
        let notes = run_notes(&run, &route, 0.0);
        assert_eq!(notes.len(), plain.len() + 1);
        assert!(
            notes[3].starts_with("3 steps split at the instant"),
            "{notes:?}"
        );
        run.solver.counters.at_floor = 1;
        run.solver.counters.splits = 1;
        let notes = run_notes(&run, &route, 0.0);
        assert!(notes[3].starts_with("1 step accepted"), "{notes:?}");
        assert!(notes[4].starts_with("1 step split at"), "{notes:?}");
    }
}
