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
//!
//! Its sizes (rung F.3, 1.7.0: `diameter`, `wire_diameter`, `turns`, each
//! optional and read by no solver) are judged as a part, from the scene
//! alone ([`sizes`]), each a WARN: a wire not under half the coil's outer
//! diameter leaves no bore (the spring index, mean diameter over wire, at
//! or under 1), and a `min_length` under the solid height, the coils
//! touching, is a travel the part cannot reach.  They are warnings because
//! the model does not hold a spring to its sizes (its stiffness is the
//! scene's `k`), so a run is not wrong, only the part it stands for.
//!
//! A joint spring (rung X.5, 1.14.0: a `tendons.springs[]` entry naming a
//! `joint`) has no length: its travel is its `max_deflection` from its rest
//! (the owner's ruling 9 (a)), rad on a hinge and m on a slide or a screw.
//! It is judged as the point spring is, by [`joints`]: its deflection
//! `q - q0` at rest and at every pose of the stroke, by the run's own rule
//! ([`involve_monitors::route::joint_beyond_travel`], NaN beyond), so the
//! check and a run's `spring_travel` judge one deflection by one rule; a
//! REFUSE at its worst pose, its region the point spring's `spring
//! <name>`.  A joint no drive moves is held at its lay (`crate::stroke`),
//! so a spring laid farther from its rest than its travel is refused there.

use involve_geom::num::{norm, sub};
use involve_geom::pose::{Joint, Pose};
use involve_monitors::route::joint_beyond_travel;
use involve_scene::tendons::beyond_travel;
use involve_tendon::model::Spring;

use involve_scene::Scene;

use crate::stroke::Stroke;
use crate::{Class, Finding, Findings, Level, mm};

/// The coils a compression spring has besides its active ones, closed and
/// ground at both ends: one end coil each, inactive, so the spring's total
/// coils are its active `turns` + 2 and its solid height (`Ls`) that total
/// times the wire's diameter.  The source is the squared-and-ground row of
/// Shigley's *Mechanical Engineering Design* (10th ed., Table 10-1: `Nt =
/// Na + 2`, `Ls = d Nt`), the usual end of a maker's compression spring;
/// plain ends (`Ls = d (Na + 1)`) would make it 1, squared and not ground
/// (`Ls = d (Na + 3)`) 3.  An extension spring is close-wound at rest and
/// its hooks add no length under load, so its shortest is its body's solid
/// length too, which this counts the same way.
pub const END_COILS: f64 = 2.0;

/// The share of the coil's outer diameter a wire must be under to leave a
/// bore (rung F.3): `wire_diameter >= diameter x WIRE_SHARE` is warned.  At
/// one half the coil's mean diameter, `diameter - wire_diameter`, equals the
/// wire's: a spring index of 1, a helix with no hole along its axis.
pub const WIRE_SHARE: f64 = 0.5;

/// A spring's solid height (m): its active coils and [`END_COILS`], each a
/// wire's diameter (rung F.3).
#[must_use]
pub fn solid_height(turns: f64, wire_diameter: f64) -> f64 {
    (turns + END_COILS) * wire_diameter
}

/// `spring`'s sizes (rung F.3, 1.7.0), from the scene alone: a WARN for a
/// wire not under [`WIRE_SHARE`] of the coil's outer diameter, and one for
/// a travel's `min_length` under the [`solid_height`], each judged only
/// when the sizes it needs are given.  Each has its own region (`spring
/// <name>: wire`, `spring <name>: solid height`), so neither is merged
/// with the other or with the travel's REFUSE ([`Findings::add`] keeps one
/// finding a class and region).
pub fn sizes(scene: &Scene, found: &mut Findings) {
    let Some(t) = &scene.tendons else { return };
    for sp in &t.springs {
        if let (Some(d), Some(w)) = (sp.diameter, sp.wire_diameter)
            && w >= d * WIRE_SHARE
        {
            found.add(
                Finding::new(
                    Level::Warn,
                    Class::Spring,
                    format!("spring {}: wire", sp.name),
                    format!(
                        "spring {}'s wire is {} across in a coil {} across: not under half of it, \
                         the coil has no bore (its mean diameter {} is no more than the wire)",
                        sp.name,
                        mm(w),
                        mm(d),
                        mm(d - w),
                    ),
                )
                .body(&sp.body_a)
                .adjust(format!(
                    "a wire under {} for this coil, or a coil over {} for this wire",
                    mm(d * WIRE_SHARE),
                    mm(w / WIRE_SHARE),
                ))
                .severity(w - d * WIRE_SHARE),
            );
        }
        if let (Some(n), Some(w), Some(lo)) = (sp.turns, sp.wire_diameter, sp.min_length) {
            let solid = solid_height(n, w);
            if lo < solid {
                found.add(
                    Finding::new(
                        Level::Warn,
                        Class::Spring,
                        format!("spring {}: solid height", sp.name),
                        format!(
                            "spring {}'s travel's min_length {} is under its solid height {} \
                             (({n} active + {END_COILS} end coils) x {} wire): its coils touch \
                             before it gets that short",
                            sp.name,
                            mm(lo),
                            mm(solid),
                            mm(w),
                        ),
                    )
                    .body(&sp.body_a)
                    .adjust(format!(
                        "a min_length of at least {}, or fewer turns or a thinner wire",
                        mm(solid)
                    ))
                    .severity(solid - lo),
                );
            }
        }
    }
}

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

/// A joint spring's deflection or travel as a finding prints it: degrees
/// on a hinge, millimetres on a slide or a screw (rung X.5).
fn deflection_text(hinge: bool, x: f64) -> String {
    if hinge {
        format!("{x:.4} rad ({})", crate::deg(x))
    } else {
        mm(x)
    }
}

/// `spring` over the stroke for the joint springs (rung X.5): a REFUSE for
/// each whose scene gives a `max_deflection` and whose deflection from its
/// rest is beyond it at rest or at a pose, its worst pose kept (the
/// finding's severity is how far beyond, rad or m).  The travel is the
/// scene's (the model's `JointSpring` carries the law, not the travel), read
/// by the spring's name as the run's monitor reads it.
pub fn joints(scene: &Scene, s: &Stroke, found: &mut Findings) {
    let Some(t) = &scene.tendons else { return };
    for js in &s.model.joint_springs {
        let Some(max) = t
            .joint_springs
            .iter()
            .find(|j| j.name == js.name)
            .and_then(|j| j.max_deflection)
        else {
            continue;
        };
        let body = &s.model.bodies[js.body];
        let hinge = matches!(body.frame.joint, Joint::Hinge);
        for pr in &s.poses {
            let q = pr.q.get(js.dof).copied().unwrap_or(f64::NAN);
            let d = q - js.q0;
            if !joint_beyond_travel(d, max) {
                continue;
            }
            let at = if pr.t == 0.0 {
                "at rest".to_string()
            } else {
                format!("at t = {:.4} s of the stroke", pr.t)
            };
            let reason = format!(
                "spring {} on {}'s joint is {} from its rest {at} (q {}, its rest {}), past its \
                 travel's max_deflection {} (the model does not hold a spring to its travel: a \
                 run would go past what the part allows)",
                js.name,
                body.name,
                deflection_text(hinge, d),
                deflection_text(hinge, q),
                deflection_text(hinge, js.q0),
                deflection_text(hinge, max),
            );
            let adjust = format!(
                "lay the joint within {} of the spring's rest, or give a max_deflection that \
                 reaches {}",
                deflection_text(hinge, max),
                deflection_text(hinge, d.abs()),
            );
            found.add(
                Finding::new(
                    Level::Refuse,
                    Class::Spring,
                    format!("spring {}", js.name),
                    reason,
                )
                .body(&body.name)
                .at(pr.t)
                .adjust(adjust)
                .severity((d.abs() - max).max(0.0)),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{END_COILS, beyond, deflection_text, solid_height};

    /// A joint spring's deflection prints in its joint's unit (rung X.5):
    /// rad beside degrees on a hinge, millimetres on a slide or a screw.
    #[test]
    fn a_joint_springs_deflection_prints_in_its_joints_unit() {
        let half = std::f64::consts::FRAC_PI_2;
        assert_eq!(
            deflection_text(true, half),
            format!("{half:.4} rad ({:.2} deg)", half.to_degrees())
        );
        assert_eq!(deflection_text(false, 0.015), crate::mm(0.015));
    }

    /// The solid height is (active + end coils) x wire, `END_COILS` the
    /// squared-and-ground ends' 2 (rung F.3).
    #[test]
    fn the_solid_height_counts_the_end_coils() {
        assert!((END_COILS - 2.0).abs() < f64::EPSILON);
        assert!((solid_height(10.0, 1e-3) - 12e-3).abs() < 1e-15);
        assert!((solid_height(7.5, 0.8e-3) - (7.5 + END_COILS) * 0.8e-3).abs() < 1e-15);
    }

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
