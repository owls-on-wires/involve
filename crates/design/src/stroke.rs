//! The poses the design check judges, and the routes laid at them.
//!
//! Rest is the run's own start: every prescribed coordinate at its drive's
//! value at t = 0, every other at 0 (the scene's pose), the routes laid
//! from scratch as `Solver::new` lays them (no committed branch).  The
//! stroke is the scene's drives sampled without solving (GOAL.md's V.7
//! scope): [`STROKE_POSES`] instants evenly over [0, duration] and each
//! angle table's extreme times; a prescribed coordinate at its drive's
//! value then (an `angle` table clamped at its ends, `velocity` v t, a
//! joint whose table hands it to a motor holding the table's last value),
//! every other at 0.  A motor alone prescribes no angle, so its joint is
//! held, and a note says so.
//!
//! Between two poses the routes are re-laid in sub-steps of at most
//! [`HINGE_SUBSTEP`] on any hinge, each committing its branches
//! (`CableGeometry::commit_refs`) as the solver commits them after a step:
//! a wrap's or a drum's angle is found nearest its last, so a jump of more
//! than half a turn between two evaluations would land on the wrong turn.

use involve_geom::pose::{Joint, Pose};
use involve_geom::route::{CableGeometry, Refs, Warm, cable_geometry};
use involve_scene::{DriveKind, Scene};
use involve_tendon::Model;
use involve_tendon::model::Prescribed;

/// The stroke's evenly spaced instants after rest (GOAL.md's V.7 scope:
/// K = 16).  Sixteen is a pose every 6 % of the run - finer than a
/// drive's ramps in the reference set - at a cost that keeps the largest
/// tendon scene there under a quarter second (GOAL.md's V.7 record); a
/// drive table's turning points are added to them,
/// so no extreme is missed between two.
pub const STROKE_POSES: usize = 16;

/// The largest hinge rotation between two route evaluations (rad): an
/// eighth of a turn, a quarter of the half turn at which a wrap's or a
/// drum's nearest-angle branch would jump.
pub const HINGE_SUBSTEP: f64 = std::f64::consts::PI / 8.0;

/// The most sub-steps between two poses: past it the joint turns more
/// than 2,500 times between poses, which no maker's mechanism does in a
/// sixteenth of its run (a validated scene cannot ask for more).
pub const MAX_SUBSTEPS: usize = 20_000;

/// One judged pose: its time, coordinates, body poses and routes.
#[derive(Clone, Debug)]
pub struct PoseRoutes {
    /// The stroke's time (s; 0 at rest).
    pub t: f64,
    /// The coordinates.
    pub q: Vec<f64>,
    /// Every body's pose, by body index.
    pub poses: Vec<Pose>,
    /// Every cable's route, in the model's cable order.
    pub geo: Vec<CableGeometry>,
}

/// The model and the poses the check judges.
#[derive(Clone, Debug)]
pub struct Stroke {
    /// The tendon model of the scene.
    pub model: Model,
    /// Rest first, then the stroke's poses in time order.
    pub poses: Vec<PoseRoutes>,
    /// Whether each coordinate is prescribed over the stroke.
    pub prescribed: Vec<bool>,
    /// How the stroke was posed (for the report).
    pub notes: Vec<String>,
}

/// The coordinates at the stroke's time t: the prescribed ones from their
/// drives, the rest 0.
#[must_use]
pub fn q_at(model: &Model, t: f64) -> Vec<f64> {
    (0..model.nq())
        .map(|i| match &model.pres[i] {
            None => 0.0,
            Some(p) => {
                // a table handed to a motor at its last time holds there
                let te = model.pres_end[i];
                match te {
                    Some(te) if model.motor[i].is_some() && t > te => p.at(te),
                    _ => p.at(t),
                }
            }
        })
        .collect()
}

/// The stroke's times: 0, [`STROKE_POSES`] evenly to the duration, and
/// each angle table's extreme times within it; sorted, each once.
#[must_use]
#[expect(
    clippy::cast_precision_loss,
    reason = "a pose's index, at most STROKE_POSES: exact in f64"
)]
pub fn times(model: &Model, duration: f64) -> Vec<f64> {
    let mut ts: Vec<f64> = (0..=STROKE_POSES)
        .map(|k| duration * k as f64 / STROKE_POSES as f64)
        .collect();
    for p in model.pres.iter().flatten() {
        if let Prescribed::Table { t, q } = p {
            let mut lo = 0;
            let mut hi = 0;
            for (k, v) in q.iter().enumerate() {
                if *v < q[lo] {
                    lo = k;
                }
                if *v > q[hi] {
                    hi = k;
                }
            }
            for k in [lo, hi] {
                if let Some(&tk) = t.get(k)
                    && tk > 0.0
                    && tk < duration
                {
                    ts.push(tk);
                }
            }
        }
    }
    ts.sort_by(f64::total_cmp);
    ts.dedup();
    ts
}

impl Stroke {
    /// The stroke of `scene`: None when it has no `tendons` section.
    ///
    /// # Errors
    ///
    /// The tendon model cannot be built from the scene (the message is
    /// the model's).
    #[expect(
        clippy::too_many_lines,
        reason = "the model, the note on the drives, then rest and the poses in time order"
    )]
    pub fn new(scene: &Scene) -> Result<Option<Stroke>, String> {
        if scene.tendons.is_none() {
            return Ok(None);
        }
        let model = Model::new(scene, None).map_err(|e| e.to_string())?;
        let mut notes = Vec::new();
        let nq = model.nq();
        let prescribed: Vec<bool> = (0..nq).map(|i| model.pres[i].is_some()).collect();
        let drives: Vec<String> = scene
            .drives
            .iter()
            .map(|d| {
                format!(
                    "{} ({})",
                    d.body,
                    match d.kind {
                        DriveKind::Angle => "angle",
                        DriveKind::Velocity => "velocity",
                        DriveKind::Motor => "motor",
                    }
                )
            })
            .collect();
        let held: Vec<&str> = (0..nq)
            .filter(|&i| model.pres[i].is_none() && model.motor[i].is_some())
            .map(|i| model.bodies[model.dofs[i]].name.as_str())
            .collect();
        let duration = scene.scenario.duration;
        let ts = times(&model, duration);
        notes.push(format!(
            "stroke: rest and {} poses over 0 - {duration} s; drives: {}{}",
            ts.len() - 1,
            if drives.is_empty() {
                "none (every joint held at rest)".to_string()
            } else {
                drives.join(", ")
            },
            if held.is_empty() {
                String::new()
            } else {
                format!(
                    "; a motor alone prescribes no angle, so {} held at rest",
                    held.join(", ")
                )
            }
        ));
        let lay = |q: &[f64], refs: Option<&[Refs]>, warm: Option<&[Warm]>| {
            // a chain's poses composed with its parents' (rung M.4b)
            let joints = model.tree.at(q);
            let kin = model.tree.kin(&joints);
            let geo: Vec<CableGeometry> = model
                .cables
                .iter()
                .enumerate()
                .map(|(c, cab)| {
                    cable_geometry(
                        &cab.nodes,
                        &kin,
                        &joints.poses,
                        nq,
                        refs.map(|r| r[c].as_slice()),
                        warm.map(|w| w[c].as_slice()),
                    )
                })
                .collect();
            (joints.poses, geo)
        };
        let mut out = Vec::with_capacity(ts.len());
        let q0 = q_at(&model, 0.0);
        let (p0, g0) = lay(&q0, None, None);
        let mut refs: Vec<Refs> = g0.iter().map(|g| g.refs.clone()).collect();
        let mut warm: Vec<Warm> = g0.iter().map(|g| g.warm.clone()).collect();
        out.push(PoseRoutes {
            t: 0.0,
            q: q0.clone(),
            poses: p0,
            geo: g0,
        });
        let mut q_prev = q0;
        let mut jumped = false;
        for &t in ts.iter().skip(1) {
            let q = q_at(&model, t);
            let turn = (0..nq)
                .filter(|&i| model.tree.frames()[model.dofs[i]].joint == Joint::Hinge)
                .map(|i| (q[i] - q_prev[i]).abs())
                .fold(0.0, f64::max);
            let n = substeps(turn);
            if n == MAX_SUBSTEPS {
                jumped = true;
            }
            let mut last = None;
            for s in 1..=n {
                let qs: Vec<f64> = (0..nq).map(|i| lerp(q_prev[i], q[i], s, n)).collect();
                let (poses, geo) = lay(&qs, Some(&refs), Some(&warm));
                refs = geo
                    .iter()
                    .zip(&model.cables)
                    .map(|(g, c)| g.commit_refs(&c.nodes))
                    .collect();
                warm = geo.iter().map(|g| g.warm.clone()).collect();
                last = Some((poses, geo));
            }
            if let Some((poses, geo)) = last {
                out.push(PoseRoutes {
                    t,
                    q: q.clone(),
                    poses,
                    geo,
                });
            }
            q_prev = q;
        }
        if jumped {
            notes.push(format!(
                "a hinge turns more than {MAX_SUBSTEPS} eighths of a turn between two poses: \
                 its wraps and drums may have changed turn between them"
            ));
        }
        Ok(Some(Stroke {
            model,
            poses: out,
            prescribed,
            notes,
        }))
    }
}

/// The sub-steps for a hinge turn of `turn` rad: at most
/// [`HINGE_SUBSTEP`] each, at least one, at most [`MAX_SUBSTEPS`].
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the ceiling of a finite, non-negative ratio capped at MAX_SUBSTEPS"
)]
#[expect(clippy::cast_precision_loss, reason = "MAX_SUBSTEPS is exact in f64")]
fn substeps(turn: f64) -> usize {
    let n = (turn / HINGE_SUBSTEP).ceil();
    if n.is_nan() || n < 1.0 {
        1
    } else if n >= MAX_SUBSTEPS as f64 {
        MAX_SUBSTEPS
    } else {
        n as usize
    }
}

/// a + (b - a) s / n, exactly b at s = n.
#[expect(
    clippy::cast_precision_loss,
    reason = "sub-step counts at most MAX_SUBSTEPS: exact in f64"
)]
fn lerp(a: f64, b: f64, s: usize, n: usize) -> f64 {
    if s == n {
        b
    } else {
        a + (b - a) * (s as f64 / n as f64)
    }
}

#[cfg(test)]
mod tests {
    use super::{HINGE_SUBSTEP, MAX_SUBSTEPS, lerp, substeps};

    #[test]
    fn sub_steps_keep_each_hinge_turn_within_an_eighth() {
        assert_eq!(substeps(0.0), 1);
        assert_eq!(substeps(f64::NAN), 1);
        assert_eq!(substeps(HINGE_SUBSTEP), 1);
        assert_eq!(substeps(HINGE_SUBSTEP * 1.000_001), 2);
        assert_eq!(substeps(10.0 * std::f64::consts::TAU), 160);
        assert_eq!(substeps(f64::INFINITY), MAX_SUBSTEPS);
        // the last sub-step lands on the pose exactly
        assert_eq!(lerp(0.1, 0.7, 3, 3).to_bits(), 0.7f64.to_bits());
        assert!((lerp(0.0, 1.0, 1, 4) - 0.25).abs() < f64::EPSILON);
    }
}
