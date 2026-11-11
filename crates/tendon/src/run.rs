//! A run: the solver stepped to each output frame at the scene's rate,
//! the tendon arrays read at every frame (`run_tendon`'s loop), and
//! tendon.npz's meta (`tendon_meta` with the format version and the scene
//! path).  Writing the files is the `involve-output` crate's.
//!
//! The frames are at `f / output_rate` for f = 0 .. round(duration x
//! `output_rate`) (Python's `round`, half to even), the solver advancing to
//! each with the step shortened to land on it.  A run that stops (no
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
    /// The trajectory's frames (`state()`), one an output frame.
    pub traj: Vec<TrajFrame>,
    /// The trajectory's meta as `run_tendon` builds it before the first
    /// step (`traj_meta()` with `output_rate` and `duration`), without the
    /// writer's version key.
    pub traj_meta: Vec<(String, Json)>,
    /// What stopped the run before its end, if anything.
    pub error: Option<Error>,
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
#[expect(
    clippy::cast_sign_loss,
    reason = "a frame count from round, finite and positive (checked): `as` saturates; its size is V.4's cap; frame indices exact in f64"
)]
#[expect(
    clippy::cast_precision_loss,
    reason = "a frame count from round, finite and positive (checked): `as` saturates; its size is V.4's cap; frame indices exact in f64"
)]
#[expect(
    clippy::cast_possible_truncation,
    reason = "a frame count from round, finite and positive (checked): `as` saturates; its size is V.4's cap; frame indices exact in f64"
)]
pub fn run_with(
    sc: &Scene,
    duration: Option<f64>,
    step: Option<f64>,
    on_frame: &mut dyn FnMut(&Solver, bool),
) -> Result<Run, Error> {
    let model = Model::new(sc, step)?;
    let mut solver = Solver::new(model)?;
    let t_end = duration.unwrap_or(sc.scenario.duration);
    let dt_out = 1.0 / sc.scenario.output_rate;
    let nfr = involve_geom::num::py_round(t_end / dt_out);
    let nfr = if nfr.is_finite() && nfr > 0.0 {
        nfr as usize
    } else {
        0
    };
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
    on_frame(&solver, false);
    let mut traj = vec![solver.traj_frame()];
    let mut frames = vec![solver.tstate()];
    let mut error = None;
    for f in 1..=nfr {
        if let Err(e) = solver.advance(f as f64 * dt_out) {
            error = Some(e);
            break;
        }
        on_frame(&solver, f == nfr);
        traj.push(solver.traj_frame());
        frames.push(solver.tstate());
    }
    Ok(Run {
        solver,
        frames,
        traj,
        traj_meta,
        error,
    })
}

/// tendon.npz's meta (`dict(sol.tendon_meta(), tendon=TENDON_VERSION,
/// scene=sc.path)`), its keys in the Python's order.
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
    Json::Object(vec![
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
    ])
}
