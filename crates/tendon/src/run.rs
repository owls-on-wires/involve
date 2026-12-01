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
    /// The runners at every frame (rung K.6, goal-v1.10.0's item 5;
    /// [`runner_frame`]), one a frame beside `frames`; empty for a run
    /// whose model has no runner, so such a run holds and writes what it
    /// did before.
    pub runners: Vec<RunnerFrame>,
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

/// One frame's runners (rung K.6, goal-v1.10.0's item 5), in the model's
/// runner order (`Model::runners`: cable by cable, each sleeve's in route
/// order): each one's place `z` along its guide's axis from the guide's
/// point (m, the solver's committed unknown), its friction force along the
/// axis (N: the force the surface puts on the runner, `-F_z` by the
/// massless runner's balance, so positive towards the axis's direction)
/// and its normal force (N: the pressure its two half-segments put on the
/// core, K.0 §4's `N_k`), at the solver's last evaluation (the one its
/// `tstate` reads, so a frame's runner and its tensions are one state).
/// tendon.npz's `runner_z`, `runner_friction` and `runner_normal`, their
/// columns named by the meta's `runners` ([`tendon_meta`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RunnerFrame {
    /// Each runner's place along its guide's axis (m).
    pub z: Vec<f64>,
    /// Each runner's friction force along the axis (N).
    pub friction: Vec<f64>,
    /// Each runner's normal force on the core (N).
    pub normal: Vec<f64>,
}

/// The runners at the solver's committed state and last evaluation (rung
/// K.6): `z` the runner block's, the forces the evaluation's `runner_f`
/// (`[F_z, F_t, N]` a runner).  The friction is `-F_z`, the massless
/// runner's balance, but at its track's end ([`runner_end`]), where the
/// end carries the rest (K.3's row: the slide stops there and the force
/// past the bound is the end's), it is that bound, `mu N` against the
/// pull, and only a pull within it is the friction's whole.
#[must_use]
pub fn runner_frame(sol: &Solver) -> RunnerFrame {
    let mut out = RunnerFrame::default();
    for (ri, rr) in sol.model.runners.iter().enumerate() {
        out.z.push(sol.rz[2 * ri]);
        let [fz, _, n] = sol.last.runner_f.get(ri).copied().unwrap_or([0.0; 3]);
        let bound = rr.mu * n;
        let f = if runner_end(sol, ri).is_some() && fz.abs() > bound {
            -bound.copysign(fz)
        } else {
            -fz
        };
        out.friction.push(f);
        out.normal.push(n);
    }
    out
}

/// How near a runner's track end its place is when the solver holds it
/// there (rung K.6, [`runner_end`]; m), runner node `node` of cable `c`.
/// The runner's row at an end reads `(dz - room) / gam`
/// (`Solver::runner_rows`, K.3: the slide capped at the room left), so a
/// step converged to `newton_tol` (N) leaves the runner within `newton_tol
/// gam` of the end, `gam = min(L0) / EA` of its two segments at the lay
/// (the row's own scale); and the room is `z1 - z0'` added back to `z0'`,
/// two roundings of at most half an ulp of the larger place each, so `2
/// eps max(|z0|, |z1|)` more.  A runner nearer than that is at the end; one
/// sliding towards it is farther until the step that reaches it.
#[must_use]
pub fn runner_end_tol(c: &crate::model::Cable, node: usize, newton_tol: f64) -> f64 {
    let lay = |j: usize| c.s_lay[j + 1] - c.s_lay[j];
    let gam = lay(node - 1).min(lay(node)) / c.ea;
    let track = c.sleeve.as_ref().map_or((0.0, 0.0), |sl| sl.track);
    newton_tol * gam + 2.0 * f64::EPSILON * track.0.abs().max(track.1.abs())
}

/// How much shorter than its rest length a sleeve's segment j must be to
/// be slack (rung K.6; m), at length `ell`, the scene's `newton_tol` (N):
/// what its rest length less its length carries without the fabric
/// bunching.  Two parts:
///
/// - the rounding: its rest length is the difference of two laid material
///   coordinates (`Cable::s_lay`, each a sum rounded to half an ulp of its
///   own size) and its length a helix's, rounded to half an ulp of `ell`,
///   so `eps (|s_j| + |s_{j+1}| + ell)`: a segment laid at rest reads up to
///   that slack at its lay (`sleeve_friction`'s segment 2: 1.4e-17 m);
/// - the solve's resolution of its ends: a runner's place is converged to
///   `newton_tol gam`, `gam = min(L0) / EA` of its two segments
///   ([`runner_end_tol`]'s), so each runner end adds that (`sleeve_bunch`'s
///   smooth sleeve, its segment 3 at 2.28e-12 m under its rest length at
///   0.436 s, after its last taut frame, against 2.33e-12 m).
///
/// A sleeve's `twist_slack` and the design check's slack note count a
/// segment slack past this; a 1.9.0 twisted segment (one between two ends)
/// keeps its strict test, as 1.9.0 wrote it.
#[must_use]
pub fn sleeve_slack_tol(c: &crate::model::Cable, j: usize, ell: f64, newton_tol: f64) -> f64 {
    let s = |k: usize| c.s_lay.get(k).copied().unwrap_or(0.0).abs();
    let lay = |k: usize| s(k + 1) - s(k);
    let place = |k: usize| {
        let runner = c
            .sleeve
            .as_ref()
            .and_then(|sl| sl.runner.get(k).copied().flatten())
            .is_some();
        if runner && k >= 1 {
            newton_tol * lay(k - 1).min(lay(k)) / c.ea
        } else {
            0.0
        }
    };
    f64::EPSILON * (s(j) + s(j + 1) + ell.abs()) + place(j) + place(j + 1)
}

/// Which end of its track runner `ri` stands at (rung K.6): `"z1"` or
/// `"z0"` within [`runner_end_tol`] of it, else None.  The `runner_end`
/// event's condition and the friction's split ([`runner_frame`]).
#[must_use]
pub fn runner_end(sol: &Solver, ri: usize) -> Option<&'static str> {
    let rr = sol.model.runners.get(ri)?;
    let c = &sol.model.cables[rr.cable];
    let sl = c.sleeve.as_ref()?;
    let z = sol.rz[2 * ri];
    let tol = runner_end_tol(c, rr.node, sol.model.newton_tol);
    if z >= sl.track.1 - tol {
        Some("z1")
    } else if z <= sl.track.0 + tol {
        Some("z0")
    } else {
        None
    }
}

/// Whether the model has a runner (rung K.6): the runners' arrays and
/// meta key are written only then.
#[must_use]
pub fn has_runner(sol: &Solver) -> bool {
    !sol.model.runners.is_empty()
}

/// Each runner's name, `cord:k:body:guide` (rung K.6): its cable, its
/// node's index in the route, its guide's body and the guide's name, as
/// `meta.nodes` names a node `cord:k:type:body`; the meta's `runners` and
/// the `runner_end` event's.
#[must_use]
pub fn runner_names(sol: &Solver) -> Vec<String> {
    let md = &sol.model;
    md.runners
        .iter()
        .map(|rr| {
            let c = &md.cables[rr.cable];
            let (body, guide) = c.sleeve.as_ref().map_or(("", ""), |sl| {
                (md.bodies[sl.body].name.as_str(), sl.guide.as_str())
            });
            format!("{}:{}:{body}:{guide}", c.name, rr.node)
        })
        .collect()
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
        // the runners' frames (rung K.6) likewise only where the model has one
        let running = has_runner(&solver);
        let mut runners = Vec::with_capacity(if running { nfr + 1 } else { 0 });
        traj.push(solver.traj_frame());
        frames.push(solver.tstate());
        if twisted {
            twists.push(twist_frame(&solver));
        }
        if running {
            runners.push(runner_frame(&solver));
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
            if running {
                runners.push(runner_frame(&solver));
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
            runners,
            traj,
            traj_meta,
            error,
            stopped,
        }
    }
}

/// tendon.npz's meta (`dict(sol.tendon_meta(), tendon=TENDON_VERSION,
/// scene=sc.path)`), its keys in the Python's order, then, on a run with a
/// spring, `springs` (rung E.3), on a run with a twisted segment,
/// `twists` (rung J.4), and on a run with a runner, `runners` (rung K.6).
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
    // the runners (rung K.6, goal-v1.10.0's item 5): the names of `runner_z`'s,
    // `runner_friction`'s and `runner_normal`'s columns, after `twists` (a sleeve has twisted
    // segments, so a run with a runner has `twists` too) and only on a run with one, so every
    // other run's meta is as it was
    if has_runner(sol) {
        meta.push((
            "runners".into(),
            Json::Array(runner_names(sol).into_iter().map(Json::Str).collect()),
        ));
    }
    Json::Object(meta)
}
