//! A run: the solver stepped to each output frame at the scene's rate,
//! the tendon arrays read at every frame (`run_tendon`'s loop), and
//! tendon.npz's meta (`tendon_meta` with the format version and the scene
//! path).  Writing the files is the `involve-output` crate's.
//!
//! The frames are at `f / output_rate` for f = 0 .. round(duration x
//! `output_rate`) (Python's `round`, half to even), each frame's time that
//! quotient computed from its index, and the solver advancing to each by
//! a count of steps that lands on it (rung S.1: `Solver::advance_until`;
//! before it the frame time was `f x (1 / output_rate)` and the solver's
//! clock a running sum of its steps).  A run that stops (no
//! convergence at the last halving) keeps the frames it has; the caller
//! writes them and reports the error, as `run_tendon` writes and then
//! re-raises.

use involve_scene::Scene;
use involve_scene::json::Json;

use crate::Error;
use crate::model::Model;
use crate::solver::{ENERGY_KEYS, Solver, TState};
use crate::traj::TrajFrame;

/// tendon.npz's format version (`TENDON_VERSION`).
pub const TENDON_VERSION: i64 = 1;

/// A run's result: the solver as it ended, its frames, and the error that
/// stopped it, if any.
pub struct Run {
    /// The solver.
    pub solver: Solver,
    /// The tendon arrays at every frame.
    pub frames: Vec<TState>,
    /// The twisted segments at every frame (rung J.4, 1.9.0;
    /// [`twist_frame`]), one a frame beside `frames`; empty for a run
    /// whose model has no twisted segment, so such a run holds and writes
    /// what it did before.
    pub twists: Vec<TwistFrame>,
    /// The trajectory's frames (`state()`), one an output frame.
    pub traj: Vec<TrajFrame>,
    /// The trajectory's meta as `run_tendon` builds it before the first
    /// step (`traj_meta()` with `output_rate` and `duration`), without the
    /// writer's version key.
    pub traj_meta: Vec<(String, Json)>,
    /// What stopped the run before its end, if anything.
    pub error: Option<Error>,
    /// Why the run was stopped from outside before its end (rung V.4: an
    /// interruption, a cap), if it was: the reason as the step hook gave
    /// it, and the solver's time when it stopped (after the step that was
    /// in progress; the frames end at the last output frame before it).
    pub stopped: Option<Stopped>,
}

/// One frame's twisted segments (rung J.4, 1.9.0): each one's twist angle
/// theta (rad: 2 pi n0 plus the first body's turn about the axis since the
/// lay, less the second's) and its helix's length P = sqrt(S^2 + (r
/// theta)^2) (m), in the model's cable order, a value a cable with a twist
/// (its segment 0), and since rung K.3 a value a segment of a sleeve (its
/// segments in route order, a runner's turn psi in theta).  tendon.npz's
/// `twist_angle` and `twist_length`, their columns named by the meta's
/// `twists` ([`tendon_meta`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TwistFrame {
    /// Each twisted segment's twist angle (rad).
    pub angle: Vec<f64>,
    /// Each twisted segment's helix length (m).
    pub length: Vec<f64>,
}

/// The twisted segments at the solver's last evaluation (the one its
/// `tstate` reads, so a frame's twist and its tension are one state): each
/// cable's `TwistEval`, which the route of a cable without one has not.
#[must_use]
pub fn twist_frame(sol: &Solver) -> TwistFrame {
    let mut out = TwistFrame::default();
    for (ci, g) in sol.last.geo.iter().enumerate() {
        if let Some(t) = &g.twist {
            out.angle.push(t.theta);
            out.length.push(t.len);
        }
        if let Some(Some(sev)) = sol.last.sleeves.get(ci) {
            out.angle.extend(sev.segs.iter().map(|sg| sg.phi));
            out.length.extend(sev.segs.iter().map(|sg| sg.p));
        }
    }
    out
}

/// Whether the model has a twisted segment (rung J.4): the twist's arrays
/// and meta key are written only then.
#[must_use]
pub fn has_twist(sol: &Solver) -> bool {
    sol.model
        .cables
        .iter()
        .any(|c| c.twist.is_some() || c.sleeve.is_some())
}

/// A run stopped by its caller between two steps ([`Prepared::run`]'s
/// `on_step` hook): an interruption or a cap (rung V.4).
#[derive(Clone, Debug, PartialEq)]
pub struct Stopped {
    /// The hook's reason ("interrupted", "--max-steps 100 reached").
    pub reason: String,
    /// The solver's time after the last step (s).
    pub t: f64,
}

/// How many output frames after the first a run of `sc` for `duration`
/// (default the scenario's) has: `round(duration x output_rate)`, Python's
/// `round`; `None` when that is not a finite count (no frame after the
/// first is then made, as before).  The count the memory estimate and the
/// frame cap (`--max-frames`) read before anything is built (rungs V.4, V.9).
#[must_use]
#[expect(
    clippy::cast_sign_loss,
    reason = "a frame count from round, finite and positive (checked): `as` saturates; capped by the CLI before a run (--max-frames, at most 2^32 - 1)"
)]
#[expect(
    clippy::cast_possible_truncation,
    reason = "a frame count from round, finite and positive (checked): `as` saturates; capped by the CLI before a run (--max-frames, at most 2^32 - 1)"
)]
pub fn frame_count(sc: &Scene, duration: Option<f64>) -> Option<usize> {
    let t_end = duration.unwrap_or(sc.scenario.duration);
    let dt_out = 1.0 / sc.scenario.output_rate;
    let nfr = involve_geom::num::py_round(t_end / dt_out);
    if nfr.is_finite() {
        Some(if nfr > 0.0 { nfr as usize } else { 0 })
    } else {
        None
    }
}

/// Runs `sc` for `duration` (default the scenario's) at the step `step`
/// (default the scene's settings, else STEP).  An error building the model
/// or the lay is returned as such: no frame exists then.
///
/// # Errors
///
/// The model or its lay cannot be built; a failure during the run is the run's `error`, not this.
pub fn run(sc: &Scene, duration: Option<f64>, step: Option<f64>) -> Result<Run, Error> {
    run_with(sc, duration, step, &mut |_: &Solver, _: bool| {})
}

/// [`run`], calling `on_frame(solver, last)` at every output frame before
/// the frame is recorded (`run_tendon`'s `frame(last)`: the route monitor's
/// `check`), `last` true at the run's last frame (never at the first, as in
/// the Python, even when the run has no other).  A run that stops keeps the
/// frames it has: the frame the step failed on is neither checked nor
/// recorded.
///
/// # Errors
///
/// As [`run`].
pub fn run_with(
    sc: &Scene,
    duration: Option<f64>,
    step: Option<f64>,
    on_frame: &mut dyn FnMut(&Solver, bool),
) -> Result<Run, Error> {
    Ok(prepare(sc, duration, step)?.run(on_frame, &mut |_: &Solver| None))
}

/// A run built and not yet stepped ([`prepare`]): the model, the solver
/// at its lay, and the frame count, so that a caller can reckon what the
/// frames will take before any is made (rung V.4's memory estimate).
pub struct Prepared {
    solver: Solver,
    nfr: usize,
    rate: f64,
    traj_meta: Vec<(String, Json)>,
}

/// Builds the run of `sc` for `duration` at `step` ([`run`]'s arguments)
/// up to its first step: the model, the solver and its lay.
///
/// # Errors
///
/// As [`run`].
pub fn prepare(sc: &Scene, duration: Option<f64>, step: Option<f64>) -> Result<Prepared, Error> {
    let model = Model::new(sc, step)?;
    let solver = Solver::new(model)?;
    let t_end = duration.unwrap_or(sc.scenario.duration);
    let nfr = frame_count(sc, duration).unwrap_or(0);
    // dict(sol.traj_meta(), output_rate=sc.scenario.output_rate, duration=T): the rate as
    // the scene holds it (an int stays an int, as Python's Scenario keeps the JSON's
    // type), the duration a float
    let mut traj_meta = solver.traj_meta();
    let rate = sc
        .doc()
        .get("scenario")
        .and_then(|s| s.get("output_rate"))
        .cloned()
        .unwrap_or(Json::Float(sc.scenario.output_rate));
    traj_meta.push(("output_rate".into(), rate));
    traj_meta.push(("duration".into(), Json::Float(t_end)));
    Ok(Prepared {
        solver,
        nfr,
        rate: sc.scenario.output_rate,
        traj_meta,
    })
}

impl Prepared {
    /// The solver at its lay, before the first step.
    #[must_use]
    pub fn solver(&self) -> &Solver {
        &self.solver
    }

    /// The solver at its lay, to change before the first step: a unit test
    /// runs a case with the rescue's arming off (rung H.3,
    /// `Solver::rescue_armed`), as 1.7.1 ran it.
    #[cfg(test)]
    pub(crate) fn solver_mut(&mut self) -> &mut Solver {
        &mut self.solver
    }

    /// The frames the run records if it runs to its end: the first and one
    /// per output interval after it.
    #[must_use]
    pub fn frames(&self) -> usize {
        self.nfr + 1
    }

    /// Steps the run to its end ([`run_with`]'s `on_frame`), calling
    /// `on_step(solver)` after every committed step; a `Some(reason)` from
    /// it stops the run there (rung V.4: an interruption, a cap), the step
    /// in progress finished and the frames recorded so far kept - the
    /// partial interval since the last output frame is not a frame; a stop
    /// on the step that lands on a frame keeps that frame, and one on the
    /// run's last step is no stop (the run is whole).  The hooks read the
    /// solver; the steps are those of a run without them.
    #[expect(
        clippy::cast_precision_loss,
        reason = "frame indices up to the CLI's --max-frames cap (at most 2^32 - 1): exact in f64"
    )]
    pub fn run(
        self,
        on_frame: &mut dyn FnMut(&Solver, bool),
        on_step: &mut dyn FnMut(&Solver) -> Option<String>,
    ) -> Run {
        // the telemetry file, where INVOLVE_TELEMETRY names one, made before the first step (rung
        // P.2): empty where the run has no events, said on stderr where it cannot be made
        crate::telemetry::open();
        let Prepared {
            mut solver,
            nfr,
            rate,
            traj_meta,
        } = self;
        on_frame(&solver, false);
        // sized once for the run to its end (the estimate's count)
        let mut traj = Vec::with_capacity(nfr + 1);
        let mut frames = Vec::with_capacity(nfr + 1);
        // the twisted segments' frames (rung J.4) only where the model has one: every other run
        // allocates and holds nothing more
        let twisted = has_twist(&solver);
        let mut twists = Vec::with_capacity(if twisted { nfr + 1 } else { 0 });
        traj.push(solver.traj_frame());
        frames.push(solver.tstate());
        if twisted {
            twists.push(twist_frame(&solver));
        }
        let mut error = None;
        let mut stopped = None;
        for f in 1..=nfr {
            // the frame's time from its index (rung S.1), which the solver's clock lands on
            let t_frame = f as f64 / rate;
            let stop = match solver.advance_until(t_frame, on_step) {
                Err(e) => {
                    error = Some(e);
                    break;
                }
                Ok(stop) => stop,
            };
            // stopped by the hook: on the step that reached this frame (the
            // loop in `advance_until` would have ended there), the frame is
            // whole and is recorded; at the run's last frame the run is
            // whole and was not stopped
            let reached = solver.t >= t_frame;
            if let Some(reason) = &stop
                && !reached
            {
                stopped = Some(Stopped {
                    reason: reason.clone(),
                    t: solver.t,
                });
                break;
            }
            on_frame(&solver, f == nfr);
            traj.push(solver.traj_frame());
            frames.push(solver.tstate());
            if twisted {
                twists.push(twist_frame(&solver));
            }
            if let Some(reason) = stop
                && f < nfr
            {
                stopped = Some(Stopped {
                    reason,
                    t: solver.t,
                });
                break;
            }
        }
        // the nodes' slides' energy terms (rung P.2), where any node slid
        let nt = solver.node_terms;
        let slid = nt.drag != 0.0 || nt.carried != 0.0 || nt.against != 0.0 || nt.unresolved != 0.0;
        if slid && crate::telemetry::on() {
            use crate::telemetry::{Val, event};
            let e = solver.energy();
            event(
                "solver.node_terms",
                "count",
                &[
                    ("node", Val::Num(e[1])),
                    ("drag", Val::Num(nt.drag)),
                    ("carried", Val::Num(nt.carried)),
                    ("against", Val::Num(nt.against)),
                    ("unresolved", Val::Num(nt.unresolved)),
                    ("damp", Val::Num(e[2])),
                    ("balance", Val::Num(e[7])),
                ],
            );
        }
        Run {
            solver,
            frames,
            twists,
            traj,
            traj_meta,
            error,
            stopped,
        }
    }
}

/// tendon.npz's meta (`dict(sol.tendon_meta(), tendon=TENDON_VERSION,
/// scene=sc.path)`), its keys in the Python's order, then, on a run with a
/// spring, `springs` (rung E.3), and on a run with a twisted segment,
/// `twists` (rung J.4).
pub fn tendon_meta(sol: &Solver) -> Json {
    let md = &sol.model;
    let s = |v: String| Json::Str(v);
    let mut segs = Vec::new();
    let mut nodes = Vec::new();
    let mut drums = Vec::new();
    let mut inner = Vec::new();
    for c in &md.cables {
        for j in 0..c.k {
            segs.push(s(format!("{}:{j}", c.name)));
        }
        for (k, n) in c.nodes.iter().enumerate() {
            nodes.push(s(format!(
                "{}:{k}:{}:{}",
                c.name, c.types[k], md.bodies[n.body].name
            )));
            if c.types[k] == "drum" {
                drums.push(s(format!("{}:{k}", c.name)));
            }
        }
        for k in 1..c.k {
            inner.push(s(format!("{}:{k}", c.name)));
        }
    }
    let fric = md
        .fric
        .iter()
        .map(|f| {
            s(format!(
                "{}|{}",
                md.bodies[f.body].name,
                f.parent.map_or("", |p| md.bodies[p].name.as_str())
            ))
        })
        .collect();
    let mut meta = vec![
        (
            "dofs".into(),
            Json::Array(
                md.dofs
                    .iter()
                    .map(|&i| s(md.bodies[i].name.clone()))
                    .collect(),
            ),
        ),
        ("segments".into(), Json::Array(segs)),
        ("nodes".into(), Json::Array(nodes)),
        ("drums".into(), Json::Array(drums)),
        ("inner_nodes".into(), Json::Array(inner)),
        (
            "stops".into(),
            Json::Array(md.stops.iter().map(|st| s(st.name.clone())).collect()),
        ),
        ("friction".into(), Json::Array(fric)),
        (
            "energy".into(),
            Json::Array(ENERGY_KEYS.iter().map(|k| s(k.to_string())).collect()),
        ),
        ("step".into(), Json::Float(md.h)),
        ("tendon".into(), Json::Int(TENDON_VERSION)),
        (
            "scene".into(),
            md.scene_path.clone().map_or(Json::Null, Json::Str),
        ),
    ];
    // the springs (rung E.3): the names of `spring_force`'s and `spring_length`'s columns, the
    // meta's last key, and only on a run with a spring, so every other run's meta is as it was
    if !md.springs.is_empty() {
        meta.push((
            "springs".into(),
            Json::Array(md.springs.iter().map(|sp| s(sp.name.clone())).collect()),
        ));
    }
    // the twisted segments (rung J.4, 1.9.0): the names of `twist_angle`'s and `twist_length`'s
    // columns, `cable:0` as `segments` names the segment (a twist is its cable's segment 0),
    // after `springs` and only on a run with one, so every other run's meta is as it was; a
    // sleeve's (rung K.3) each of its segments, `cable:j` (`twist_frame`'s order)
    if has_twist(sol) {
        let mut names = Vec::new();
        for c in &md.cables {
            if c.twist.is_some() {
                names.push(s(format!("{}:0", c.name)));
            }
            if c.sleeve.is_some() {
                names.extend((0..c.k).map(|j| s(format!("{}:{j}", c.name))));
            }
        }
        meta.push(("twists".into(), Json::Array(names)));
    }
    Json::Object(meta)
}
