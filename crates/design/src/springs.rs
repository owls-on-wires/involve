//! `spring` (rung E.3, 1.6.0): each spring's length at rest and at every
//! pose of the stroke against its travel, `min_length` to `max_length`
//! (`tendons.springs[]`).  The model does not hold a spring to its travel
//! (a travel is a part's, a compression spring's solid length or an
//! extension spring's longest before it yields, not a law of the step), so
//! a spring the design poses beyond it is a design that cannot work as the
//! model says: REFUSE, at the pose where it is farthest beyond.
//!
//! The length is the solver's: the distance between the spring's two ends,
//! each its body's point at the pose (`Pose::point`) or the world's, as
//! `Solver`'s own `spring_ends` places them; the rule is the run's
//! `spring_travel` monitor's ([`involve_scene::tendons::beyond_travel`]),
//! so the check and a run judge one length by one rule.  The stroke poses
//! only the scene's drives (`crate::stroke`): a spring on a joint no drive
//! moves is judged at its lay alone, and the run's monitor says the rest.

use involve_geom::num::{norm, sub};
use involve_geom::pose::Pose;
use involve_scene::tendons::beyond_travel;
use involve_tendon::model::Spring;

use crate::stroke::Stroke;
use crate::{Class, Finding, Findings, Level, mm};

/// The spring's length at the body poses `poses` (m).
#[must_use]
pub fn length(sp: &Spring, poses: &[Pose]) -> f64 {
    let xa = poses[sp.a].point(sp.pa);
    let xb = sp.b.map_or(sp.pb, |b| poses[b].point(sp.pb));
    norm(sub(xb, xa))
}

/// How far `len` is beyond the travel (m), 0 within it.
fn beyond(len: f64, (lo, hi): (Option<f64>, Option<f64>)) -> f64 {
    let under = lo.map_or(0.0, |lo| lo - len);
    let over = hi.map_or(0.0, |hi| len - hi);
    under.max(over).max(0.0)
}

/// `spring` over the stroke: a REFUSE for each spring beyond its travel at
/// rest or at a pose, its worst pose kept (the finding's severity is how
/// far beyond, m).
pub fn check(s: &Stroke, found: &mut Findings) {
    for sp in &s.model.springs {
        if sp.travel == (None, None) {
            continue;
        }
        for pr in &s.poses {
            let len = length(sp, &pr.poses);
            if !beyond_travel(len, sp.travel) {
                continue;
            }
            let (lo, hi) = sp.travel;
            let short = lo.is_some_and(|lo| len < lo);
            let (side, bound, field) = if short {
                ("shorter than", lo, "min_length")
            } else {
                ("longer than", hi, "max_length")
            };
            let bound = bound.unwrap_or(f64::NAN);
            let at = if pr.t == 0.0 {
                "at rest".to_string()
            } else {
                format!("at t = {:.4} s of the stroke", pr.t)
            };
            let reason = format!(
                "spring {} is {} long {at}, {side} its travel's {field} {} (the model does not \
                 hold a spring to its travel: a run would go past what the part allows)",
                sp.name,
                mm(len),
                mm(bound),
            );
            let adjust = format!(
                "lay the spring within its travel, {} to {}, or give a travel that reaches {}",
                lo.map_or_else(|| "no shortest".into(), mm),
                hi.map_or_else(|| "no longest".into(), mm),
                mm(len),
            );
            found.add(
                Finding::new(
                    Level::Refuse,
                    Class::Spring,
                    format!("spring {}", sp.name),
                    reason,
                )
                .body(&s.model.bodies[sp.a].name)
                .at(pr.t)
                .adjust(adjust)
                .severity(beyond(len, sp.travel)),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::beyond;

    #[test]
    fn how_far_beyond_is_zero_within_and_the_distance_past_an_end() {
        let t = (Some(0.05), Some(0.2));
        assert!(beyond(0.1, t).abs() < f64::EPSILON);
        assert!(beyond(0.05, t).abs() < f64::EPSILON);
        assert!((beyond(0.04, t) - 0.01).abs() < 1e-15);
        assert!((beyond(0.25, t) - 0.05).abs() < 1e-15);
        assert!(beyond(1e3, (Some(0.05), None)).abs() < f64::EPSILON);
    }
}
