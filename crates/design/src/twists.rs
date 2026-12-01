//! `twist` (rung J.4, 1.9.0): each twisted segment's stretch, its helix's
//! length over its rest length, at rest and at every pose of the stroke,
//! against the `max_stretch` its twist declares
//! (`tendons.cables[].nodes[0].twist`).  The model holds a twisted segment
//! to the cord's law and nothing more: a fabric sleeve or a twisted string
//! has an elongation it breaks or creeps at, which is the part's, not the
//! step's, so a design that poses one past its `max_stretch` cannot work as
//! the model says: REFUSE, at the pose where it is stretched most, as
//! `spring` refuses a spring beyond its travel.
//!
//! Its slack is noted, not refused: a sleeve whose path is shorter than its
//! relaxed length mid-stroke bunches by design (goal-v1.9.0's sheath, slack
//! over about half its stroke), so the report says where the judged poses
//! find it slack and how deep, and a run's `twist_slack` event says when.
//!
//! The length and the rest length are the run's own: the solver lays the
//! model (`Solver::new`, the rest length from the route at the lay and the
//! cable's pretension or slack, the twist's turns counted from the lay's
//! coordinates) and the segment's helix at a pose is its
//! [`involve_geom::twist::Twist::eval`] there, so the check and a run judge
//! one length by one law.  The solver is built only for a scene with a
//! twisted segment: no other scene's check changes.  The stroke poses only
//! the scene's drives (`crate::stroke`): a slack spell or a stretch between
//! two judged poses is the run's to find.

use involve_tendon::Solver;

use crate::stroke::Stroke;
use crate::{Class, Finding, Findings, Level, mm};

/// One twisted segment's stretch at one judged pose.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TwistPose {
    /// The stroke's time (s; 0 at rest).
    pub t: f64,
    /// The helix's length P there (m).
    pub len: f64,
    /// Its rest length L0 (m), the lay's.
    pub rest: f64,
}

impl TwistPose {
    /// The stretch, P / L0.
    #[must_use]
    pub fn stretch(&self) -> f64 {
        self.len / self.rest
    }
}

/// Each twisted segment over the stroke's poses: its cable's index and
/// name, its first node's body, its `max_stretch` and its stretch at
/// each pose (rest first).  Empty for a scene without one.
///
/// # Errors
///
/// The run's lay cannot be made from the model (the solver's message):
/// a run of the scene would stop there too.
pub fn poses(s: &Stroke) -> Result<Vec<TwistSeries>, String> {
    if s.model.cables.iter().all(|c| c.twist.is_none()) {
        return Ok(Vec::new());
    }
    let sol = Solver::new(s.model.clone()).map_err(|e| e.to_string())?;
    let md = &sol.model;
    let nq = md.nq();
    let mut out = Vec::new();
    for (ci, c) in md.cables.iter().enumerate() {
        let Some(st) = &c.twist else { continue };
        let rest = sol.last.segs[ci].l0[0];
        let [a, b] = st.twist.bodies;
        let at = s
            .poses
            .iter()
            .map(|pr| {
                let joints = md.tree.at(&pr.q);
                let kin = md.tree.kin(&joints);
                let tw = st.twist.eval(
                    &st.surface,
                    [&kin, &kin],
                    [&joints.poses[a], &joints.poses[b]],
                    [&pr.q, &pr.q],
                    nq,
                );
                TwistPose {
                    t: pr.t,
                    len: tw.len,
                    rest,
                }
            })
            .collect();
        out.push(TwistSeries {
            cable: c.name.clone(),
            body: md.bodies[a].name.clone(),
            max_stretch: st.max_stretch,
            at,
        });
    }
    Ok(out)
}

/// One twisted segment over the stroke ([`poses`]).
#[derive(Clone, Debug, PartialEq)]
pub struct TwistSeries {
    /// Its cable's name.
    pub cable: String,
    /// Its first node's body (the one the twist's axis is in).
    pub body: String,
    /// The largest stretch its twist allows, if declared.
    pub max_stretch: Option<f64>,
    /// Its stretch at each judged pose, rest first.
    pub at: Vec<TwistPose>,
}

/// `twist` over the stroke: a REFUSE for each twisted segment stretched
/// past its `max_stretch` at rest or at a pose, its worst pose kept (the
/// severity is how far past, in stretch); a note for each that is slack
/// at a judged pose (its helix shorter than its rest length): the first
/// and last such pose and the deepest slack.
pub fn check(s: &Stroke, found: &mut Findings, notes: &mut Vec<String>) {
    let series = match poses(s) {
        Ok(v) => v,
        Err(e) => {
            notes.push(format!(
                "the twisted segments are not judged: the run's lay cannot be made ({e})"
            ));
            return;
        }
    };
    for sr in &series {
        let region = format!("{}/segment 0", sr.cable);
        if let Some(m) = sr.max_stretch {
            for p in &sr.at {
                let x = p.stretch();
                // a NaN stretch (a zero rest length cannot be laid) is past any bound
                if x <= m {
                    continue;
                }
                let at = if p.t == 0.0 {
                    "at rest".to_string()
                } else {
                    format!("at t = {:.4} s of the stroke", p.t)
                };
                let reason = format!(
                    "cable {}'s twisted segment is stretched {x:.4} {at} (its helix {} over its \
                     rest length {}), past its max_stretch {m} (the model does not hold a cord \
                     to its stretch: a run would go past what the fabric or string allows)",
                    sr.cable,
                    mm(p.len),
                    mm(p.rest),
                );
                let adjust = format!(
                    "a rest length of at least {} (less pretension, or slack, at the lay), fewer \
                     turns or less reach there, or a max_stretch of at least {x:.4}",
                    mm(p.len / m),
                );
                found.add(
                    Finding::new(Level::Refuse, Class::Twist, region.clone(), reason)
                        .cable(&sr.cable)
                        .body(&sr.body)
                        .at(p.t)
                        .adjust(adjust)
                        .severity(x - m),
                );
            }
        }
        if let Some(note) = slack_note(sr, s.poses.len()) {
            notes.push(note);
        }
    }
}

/// The note for a twisted segment slack at a judged pose (its helix
/// shorter than its rest length), or None: the first and last slack pose,
/// how many of the `judged` poses, and the deepest slack and where.
#[must_use]
pub fn slack_note(sr: &TwistSeries, judged: usize) -> Option<String> {
    let slack: Vec<&TwistPose> = sr.at.iter().filter(|p| p.len < p.rest).collect();
    let (first, last) = (slack.first()?, slack.last()?);
    let deepest = slack
        .iter()
        .copied()
        .max_by(|x, y| (x.rest - x.len).total_cmp(&(y.rest - y.len)))?;
    Some(format!(
        "twist {}/segment 0 is slack at {} of the {judged} poses judged, t = {:.4} to {:.4} s: \
         its helix shorter than its rest length {}, by up to {} at t = {:.4} s (the fabric or \
         string bunches there; a run's twist_slack event says when)",
        sr.cable,
        slack.len(),
        first.t,
        last.t,
        mm(first.rest),
        mm(deepest.rest - deepest.len),
        deepest.t,
    ))
}

#[cfg(test)]
mod tests {
    use super::{TwistPose, TwistSeries, slack_note};

    fn series(lens: &[(f64, f64)]) -> TwistSeries {
        TwistSeries {
            cable: "sleeve".into(),
            body: "Ring".into(),
            max_stretch: None,
            at: lens
                .iter()
                .map(|&(t, len)| TwistPose { t, len, rest: 0.3 })
                .collect(),
        }
    }

    /// The slack note names the first and last slack pose and the deepest
    /// slack; a segment at its rest length is not slack (the run's
    /// `twist_slack` is strict too: a cord laid at rest is not slack at its
    /// lay), and one never shorter has no note.
    #[test]
    fn the_slack_note_names_the_slack_poses_and_the_deepest() {
        assert!(slack_note(&series(&[(0.0, 0.3), (0.5, 0.31)]), 2).is_none());
        let n = slack_note(
            &series(&[
                (0.0, 0.3),
                (0.25, 0.29),
                (0.5, 0.27),
                (0.75, 0.295),
                (1.0, 0.33),
            ]),
            5,
        )
        .unwrap();
        assert!(
            n.starts_with(
                "twist sleeve/segment 0 is slack at 3 of the 5 poses judged, t = 0.2500 to \
                 0.7500 s: its helix shorter than its rest length 300.000 mm, by up to 30.000 mm \
                 at t = 0.5000 s"
            ),
            "{n}"
        );
        let p = TwistPose {
            t: 1.0,
            len: 0.33,
            rest: 0.3,
        };
        assert!((p.stretch() - 1.1).abs() < 1e-15);
    }
}
