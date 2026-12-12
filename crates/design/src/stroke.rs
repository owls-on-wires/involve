//! The poses the design check judges, and the routes laid at them.
//!
//! Rest is the run's own start: every prescribed coordinate at its drive's
//! value at t = 0, every other at 0 (the scene's pose), the routes laid
//! from scratch as `Solver::new` lays them (no committed branch).  The
//! stroke is the scene's drives sampled without solving (1.0.0's V.7
//! scope): [`STROKE_POSES`] instants evenly over [0, duration] and each
//! angle table's extreme times; a prescribed coordinate at its drive's
//! value then (an `angle` table clamped at its ends, `velocity` v t, a
//! joint whose table hands it to a motor holding the table's last value),
//! every other at 0.  A motor alone prescribes no angle, so its joint is
//! held, and a note says so.
//!
//! Between two poses the routes are re-laid in sub-steps of at most
//! [`HINGE_SUBSTEP`] of any body's turn (a chained body's summed up its
//! chain, [`chain_turn`]), each committing its branches
//! (`CableGeometry::commit_refs`) as the solver commits them after a step:
//! a wrap's or a drum's angle is found nearest its last, so a jump of more
//! than half a turn between two evaluations would land on the wrong turn.
//!
//! A closed loop (rung W.5) is closed at every pose: a pin or slot's rows
//! read joints no drive gives, and the stroke's 0 for them would open the
//! loop at every pose but rest.  [`crate::loops::Closer`] moves them, by
//! Newton on the loop's rows, continued from the last sub-step; a sub-step
//! Newton cannot close, or over which any body turns ([`chain_turn`]) more
//! than the larger of [`HINGE_SUBSTEP`] and the drives' own turn over it
//! (a drive may itself turn a hinge further in one sub-step), is halved, at most
//! `HALVINGS` times (the solver's), and past that the gap it leaves is
//! recorded for the `pin` class ([`Stroke::gaps`]).  Rest is reached the
//! same way from the scene's pose (where the reader has every pin closed),
//! its routes then laid from scratch as before.  A scene with no pin or
//! slot takes the path it took before, untouched.

use involve_geom::consts::HALVINGS;
use involve_geom::pose::{Joint, Pose};
use involve_geom::route::{CableGeometry, Refs, Warm, cable_geometry};
use involve_scene::validate::PIN_GAP;
use involve_scene::{DriveKind, Scene};
use involve_tendon::Model;
use involve_tendon::model::Prescribed;

use crate::loops::Closer;

/// The stroke's evenly spaced instants after rest (1.0.0's V.7 scope:
/// K = 16).  Sixteen is a pose every 6 % of the run - finer than a
/// drive's ramps in the reference set - at a cost that keeps the largest
/// tendon scene there under a quarter second (1.0.0's V.7 record); a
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
    /// The closure of the scene's loops (rung W.5); None without a pin or
    /// slot.
    pub closer: Option<Closer>,
    /// Each pose's loops' gaps (m), by pose then by loop (`Model::loops`'
    /// order): the largest a closed sub-step left on the way to the pose
    /// and at it.  Empty for a scene with no pin or slot.
    pub gaps: Vec<Vec<f64>>,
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
        let closer = Closer::new(&model, &prescribed);
        // a motor's joint a driven loop moves follows the loop, so it is not held (rung W.5)
        let held: Vec<&str> = (0..nq)
            .filter(|&i| model.pres[i].is_none() && model.motor[i].is_some())
            .filter(|&i| !closer.as_ref().is_some_and(|c| c.follows(i)))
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
        let mut gaps = Vec::new();
        let mut turned = false;
        let mut q0 = q_at(&model, 0.0);
        if let Some(c) = &closer {
            // rest reached from the scene's pose, its loops closed on the way (no routes laid)
            let w = walk(&model, c, &vec![0.0; nq], &q0, &mut |_| {});
            turned |= w.turned;
            q0 = w.q;
            gaps.push(w.gaps);
        }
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
            let mut last = None;
            let mut each = |qs: &[f64]| {
                let (poses, geo) = lay(qs, Some(&refs), Some(&warm));
                refs = geo
                    .iter()
                    .zip(&model.cables)
                    .map(|(g, c)| g.commit_refs(&c.nodes))
                    .collect();
                warm = geo.iter().map(|g| g.warm.clone()).collect();
                last = Some((qs.to_vec(), poses, geo));
            };
            if let Some(c) = &closer {
                let w = walk(&model, c, &q_prev, &q, &mut each);
                jumped |= w.jumped;
                turned |= w.turned;
                gaps.push(w.gaps);
            } else {
                let n = substeps(chain_turn(&model, &q_prev, &q));
                if n == MAX_SUBSTEPS {
                    jumped = true;
                }
                for s in 1..=n {
                    let qs: Vec<f64> = (0..nq).map(|i| lerp(q_prev[i], q[i], s, n)).collect();
                    each(&qs);
                }
            }
            if let Some((q, poses, geo)) = last {
                q_prev.clone_from(&q);
                out.push(PoseRoutes { t, q, poses, geo });
            }
        }
        if turned {
            notes.push(format!(
                "a closed loop's joint turned more than {HINGE_SUBSTEP} rad within a sub-step \
                 halved {HALVINGS} times: its wraps and drums may have changed turn there"
            ));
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
            closer,
            gaps,
        }))
    }
}

/// What [`walk`] did between two poses.
struct Walked {
    /// The pose's coordinates, its loops closed.
    q: Vec<f64>,
    /// Each loop's largest gap over the sub-steps (m).
    gaps: Vec<f64>,
    /// The sub-steps hit [`MAX_SUBSTEPS`].
    jumped: bool,
    /// A body turned more than the larger of [`HINGE_SUBSTEP`] and the
    /// drives' own turn within a sub-step halved `HALVINGS` times.
    turned: bool,
}

/// From `q_prev` (closed) to the pose whose drives `q` gives (its other
/// coordinates the stroke's 0), the loops closed at each sub-step by
/// `closer` (rung W.5; the module doc): the sub-steps as before, each
/// halved while Newton cannot close it or any body turns ([`chain_turn`])
/// more than the larger of [`HINGE_SUBSTEP`] and the drives' own turn over
/// it, at most
/// `HALVINGS` times, and once a sub-step fails at that depth the rest of
/// the way is taken without halving (its gap recorded).  `each` is called
/// with every sub-step's coordinates, the last the pose's.
#[expect(
    clippy::neg_cmp_op_on_partial_ord,
    reason = "a negated comparison keeps a NaN gap"
)]
fn walk(
    model: &Model,
    closer: &Closer,
    q_prev: &[f64],
    q: &[f64],
    each: &mut dyn FnMut(&[f64]),
) -> Walked {
    let nq = model.nq();
    // the drives' coordinates at fraction f of the way (exactly q's at 1), the closed ones where
    // the last sub-step left them
    let at = |f: f64, last: &[f64]| -> Vec<f64> {
        (0..nq)
            .map(|i| {
                if closer.follows(i) {
                    last[i]
                } else if f >= 1.0 {
                    q[i]
                } else {
                    q_prev[i] + (q[i] - q_prev[i]) * f
                }
            })
            .collect()
    };
    let n = substeps(chain_turn(model, q_prev, &at(1.0, q_prev)));
    let mut w = Walked {
        q: q_prev.to_vec(),
        gaps: vec![0.0; model.loops.len()],
        jumped: n == MAX_SUBSTEPS,
        turned: false,
    };
    let mut failed = false;
    // the pieces still to take, the next on top: (from, to, halvings)
    #[expect(
        clippy::cast_precision_loss,
        reason = "sub-step counts at most MAX_SUBSTEPS: exact in f64"
    )]
    let mut todo: Vec<(f64, f64, usize)> = (1..=n)
        .rev()
        .map(|s| ((s - 1) as f64 / n as f64, s as f64 / n as f64, 0))
        .collect();
    while let Some((lo, hi, depth)) = todo.pop() {
        let mut qs = at(hi, &w.q);
        let own = chain_turn(model, &w.q, &qs);
        let gap = closer.close(model, &mut qs);
        let turn = chain_turn(model, &w.q, &qs);
        let met = gap <= PIN_GAP.hi;
        let within = turn <= HINGE_SUBSTEP.max(own);
        if !(met && within) && depth < HALVINGS && !failed {
            let mid = lo + (hi - lo) / 2.0;
            todo.push((mid, hi, depth + 1));
            todo.push((lo, mid, depth + 1));
            continue;
        }
        failed |= !met;
        w.turned |= !within;
        for (g, x) in w.gaps.iter_mut().zip(closer.gaps(model, &qs)) {
            // a NaN gap is kept: no closure at all
            if !(x <= *g) {
                *g = x;
            }
        }
        each(&qs);
        w.q = qs;
    }
    w
}

/// The most any body turns in the world between coordinates `q0` and `q1`, bounded by the
/// hinges' turns summed up its chain (rad): a body on a hinge carried by hinges turns by its own
/// joint's turn composed with every parent's, and a rotation composed of several turns no
/// further than their sum (rung M.5, M.4b's verifier's fault 3: the largest single hinge's turn,
/// as before, let five links turning the same way an eighth each carry the last by five
/// eighths, over [`HINGE_SUBSTEP`]).  A body on the world takes its own hinge's turn alone, so a
/// scene without a chain is sub-stepped as it was.
#[must_use]
pub fn chain_turn(model: &Model, q0: &[f64], q1: &[f64]) -> f64 {
    let frames = model.tree.frames();
    let own: Vec<f64> = (0..model.nq())
        .map(|i| {
            if frames[model.dofs[i]].joint == Joint::Hinge {
                (q1[i] - q0[i]).abs()
            } else {
                0.0
            }
        })
        .collect();
    (0..model.bodies.len())
        .map(|b| {
            // a chain's depth is bounded (`CHAIN`) and its cycles refused at load
            let mut sum = 0.0;
            let mut at = Some(b);
            while let Some(k) = at {
                if let Some(i) = model.bodies[k].dof() {
                    sum += own[i];
                }
                at = model.tree.parent(k);
            }
            sum
        })
        .fold(0.0, f64::max)
}

/// The sub-steps for a hinge turn of `turn` rad: at most
/// [`HINGE_SUBSTEP`] each, at least one, at most [`MAX_SUBSTEPS`].
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the ceiling of a finite, non-negative ratio capped at MAX_SUBSTEPS"
)]
#[expect(clippy::cast_precision_loss, reason = "MAX_SUBSTEPS is exact in f64")]
pub(crate) fn substeps(turn: f64) -> usize {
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
pub(crate) fn lerp(a: f64, b: f64, s: usize, n: usize) -> f64 {
    if s == n {
        b
    } else {
        a + (b - a) * (s as f64 / n as f64)
    }
}

#[cfg(test)]
mod tests {
    use super::{HINGE_SUBSTEP, MAX_SUBSTEPS, chain_turn, lerp, substeps};
    use involve_scene::Scene;
    use involve_tendon::Model;

    /// Five hinges in a chain about one axis, each on the last, and a cord to the tip.
    fn five_links() -> Model {
        let mut bodies = vec![r#"{"name": "Frame", "kind": "fixed"}"#.to_string()];
        for k in 0..5 {
            let parent = if k == 0 {
                String::new()
            } else {
                format!(r#", "parent": "L{}""#, k - 1)
            };
            bodies.push(format!(
                r#"{{"name": "L{k}", "kind": "hinge", "axis": [0, -1, 0]{parent},
                  "position": [0, 0, {z}], "mass": 0.1, "com": [0, 0, -0.05],
                  "inertia": [[1e-4, 0, 0], [0, 1e-4, 0], [0, 0, 1e-6]]}}"#,
                z = -0.1 * f64::from(k)
            ));
        }
        bodies.push(r#"{"name": "Anchor", "kind": "fixed", "position": [1, 0, -0.5]}"#.into());
        let text = format!(
            r#"{{"involve_scene": 3, "bodies": [{}],
              "scenario": {{"duration": 0.05, "output_rate": 200.0}}, "solver": {{"mode": "tendon"}},
              "tendons": {{"cables": [{{"name": "pull", "EA": 500.0, "diameter": 0.0005,
                "nodes": [{{"type": "end", "body": "Anchor", "point": [0, 0, 0]}},
                          {{"type": "end", "body": "L4", "point": [0, 0, -0.1]}}]}}],
                "settings": {{"step": 0.0001}}}}}}"#,
            bodies.join(",")
        );
        Model::new(&Scene::parse(&text, None).unwrap(), None).unwrap()
    }

    /// M.4b's verifier's fault 3: at depth 5, every link turning the same way 0.9 of an eighth
    /// of a turn turns the last link 4.5 eighths in the world, so the routes are laid in five
    /// sub-steps, not the one the largest single hinge's turn asked for.
    #[test]
    fn a_chains_turn_is_summed_up_its_chain() {
        let model = five_links();
        assert_eq!(model.nq(), 5);
        let d = 0.9 * HINGE_SUBSTEP;
        let q0 = vec![0.0; 5];
        let q1 = vec![d; 5];
        let turn = chain_turn(&model, &q0, &q1);
        assert!((turn - 5.0 * d).abs() < 1e-15, "{turn}");
        assert_eq!(substeps(turn), 5);
        assert_eq!(substeps(d), 1, "the largest single hinge's turn alone");
        // one link turning: its own turn and the links it carries, no more
        let mut q2 = q0.clone();
        q2[2] = -d;
        assert!((chain_turn(&model, &q0, &q2) - d).abs() < 1e-15);
    }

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
