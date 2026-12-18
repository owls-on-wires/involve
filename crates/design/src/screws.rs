//! `screw` (rung X.5, 1.14.0's item 5): each screw (`bodies[]` of kind
//! `screw`) judged on its thread from the scene alone, before any stroke is
//! posed, as the couplings' self-locking is (a screw the model refuses
//! leaves no stroke to pose, and the lock is the thread's numbers, not a
//! pose's).
//!
//! The thread's lead angle lambda, `tan(lambda) = p / (2 pi r)` (its body's
//! `pitch` p, its `tendons.joints[]` entry's mean `radius` r), against its
//! friction angle phi, `tan(phi) = mu_eff = mu / cos(alpha_n)` (the entry's
//! `mu`, or the friction table's between the screw and the fixed body its
//! entry names as its nut, over the cosine of its `flank_angle`: the
//! owner's ruling 2 (a), the model's `thread_fric`).  A screw whose lead
//! angle is at or under its friction angle, `mu_eff >= tan(lambda)`,
//! self-locks: a load along its axis presses the thread with a friction
//! bound at least the load itself, so it holds the load with no torque
//! (X.0-derive section d.4; the model is held to this edge by
//! `a_screw_self_locks_at_mu_eff_tan_lambda_on_either_side`, so the check
//! and the run agree on it).  Its raising efficiency is then `tan(lambda)
//! / tan(lambda + phi)`, at most a half.
//!
//! - **note** (the report's notes, never a finding): a self-locking screw
//!   with a drive on its body.  The drive turns it; with the drive off (a
//!   motor's duty at zero) it holds its load where it stands: the lead
//!   screw that lifts and holds.  The note gives the angles and the
//!   efficiency, the motor's price for the holding.
//! - **WARN** a self-locking screw with no drive on its body: nothing
//!   turns it, and whatever drives it, along its axis (its weight, a cord,
//!   a spring, a load), drives it in the direction it self-locks in, so it
//!   stays where it is laid.  A WARN, not a REFUSE: a screw laid as a lock
//!   (a jack's screw read at rest) may be the design, and the run says what
//!   happens.  Its adjustment names the two ways out: a motor on the screw,
//!   or a pitch whose lead angle clears the friction angle, `p > 2 pi r
//!   mu_eff`.
//!
//! - **WARN** (rung AM.10, 1.27.0; GitHub #35, triage 0040) a screw loaded
//!   through a contact by a body of one coordinate on the world (a ram on a
//!   slide, an arm on a hinge) past its thread's Painleve bound with that
//!   body's mass in it.  Since 1.27.0 the contact's push is in the thread's
//!   normal within the step (a column on the contact's multiplier), and
//!   while the contact is closed the push carries the body's momentum, so
//!   the thread is a screw of mass m + M, M the body's generalised mass
//!   carried onto the screw's travel by the contact's rates at the lay,
//!   `gmass (rate_screw / rate_body)^2` (the ram's mass for a push along
//!   the axis).  The model refuses a screw alone outside its Painleve bound
//!   (`involve_tendon::model`'s `thread_fric`, `mu_eff tan(lambda) |m r^2 -
//!   I| < tan(lambda)^2 m r^2 + I`); with m + M in it the bound fails past
//!   `M* = I (1 + mu_eff tan(lambda)) / (r^2 tan(lambda) (mu_eff -
//!   tan(lambda))) - m`, and lowered with the contact closed (the thread's
//!   friction against the push, whose net force on the travel then points
//!   back at the load) the closed pair's mass on the travel is negative:
//!   the step has no single answer and the contact closes and opens
//!   (`a_screw_lowering_through_a_contact_holds_inside_its_painleve_bound`),
//!   and at a fine step the steps the halving's floor cannot solve are
//!   solved on the push of the step before, counted on the run's line
//!   (rung AM.10, attempt 3: they stopped the run before).
//!   Raising, the push and its friction both resist the travel and the run
//!   is steady (`tests/ladders/screw_contact_heavy`).  A WARN, not a
//!   REFUSE: the check cannot tell a raise from a lowering, and a coarse
//!   step's own damping may carry a lowering through.  Its adjustment is a
//!   bumper with damping in the contact's place (its push a force of the
//!   gap, so the load's mass leaves the thread's normal), or the load under
//!   M*.  A body in a chain, or one the push reaches through others, is not
//!   followed.  Region `screw NAME: contact CONTACT`.
//!
//! A `pitch` of zero and a `hand` not named are refused by the scene's
//! reader (rung X.2, `bodies[i].pitch` and `.hand`) before any check runs,
//! so no rule here repeats them.  A frictionless thread (no `mu`, or a zero
//! one) never self-locks.  Regions: `screw <name>: self-locking`.  Angles in
//! degrees.

use std::f64::consts::PI;

use involve_scene::tendons::TendonJoint;
use involve_scene::{DriveKind, Kind, Scene};

use crate::stops::RATE_NONE;
use crate::stroke::Stroke;
use crate::{Class, Finding, Findings, Level, contacts, deg, mm};

/// A screw's thread as the check reads it: `tan(lambda)` and `mu_eff`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Thread {
    /// tan(lambda) = p / (2 pi r).
    pub tan_lead: f64,
    /// `mu_eff` = mu / cos(`alpha_n`), tan(phi).
    pub mu_eff: f64,
    /// The thread's mean radius r (m).
    pub radius: f64,
    /// The pitch p (m a turn).
    pub pitch: f64,
}

impl Thread {
    /// Whether the thread self-locks: `mu_eff >= tan(lambda)`, the lead
    /// angle at or under the friction angle (module doc).
    #[must_use]
    pub fn self_locking(&self) -> bool {
        self.mu_eff >= self.tan_lead
    }

    /// The raising efficiency tan(lambda) / tan(lambda + phi).
    #[must_use]
    pub fn efficiency(&self) -> f64 {
        self.tan_lead / (self.lead() + self.friction()).tan()
    }

    /// The lead angle lambda (rad).
    #[must_use]
    pub fn lead(&self) -> f64 {
        self.tan_lead.atan()
    }

    /// The friction angle phi (rad).
    #[must_use]
    pub fn friction(&self) -> f64 {
        self.mu_eff.atan()
    }
}

/// The thread of the screw `body` from its `tendons.joints[]` entry `j`, as
/// the model reads it (`involve_tendon::model`'s `thread_fric`): None where
/// the entry switches friction off, gives no mu (nor a nut the table has
/// one for), or gives no mean radius (the model refuses that by name).
#[must_use]
pub fn thread(scene: &Scene, body: &involve_scene::Body, j: &TendonJoint) -> Option<Thread> {
    if !j.friction {
        return None;
    }
    let pitch = body.pitch.filter(|p| *p > 0.0 && p.is_finite())?;
    let mu = match (j.mu, j.parent.as_deref().and_then(|p| scene.body(p))) {
        (Some(mu), _) => mu,
        (None, Some(nut)) => scene.mu(&body.material, &nut.material),
        (None, None) => 0.0,
    };
    let r = j.radius;
    if !(mu > 0.0 && r > 0.0 && r.is_finite()) {
        return None;
    }
    Some(Thread {
        tan_lead: pitch / (2.0 * PI * r),
        mu_eff: mu / j.flank_angle.unwrap_or(0.0).cos(),
        radius: r,
        pitch,
    })
}

/// What a self-locking screw's drives leave it doing with its load (rung
/// X.5): a motor is a torque, so the thread holds the load with the motor
/// off; an angle table or a velocity prescribes the turn whatever the
/// thread's friction, so it is only undriven that the thread would hold it
/// (X.5's verifier's minor note 4: "its velocity off" read as a motor's
/// words).
fn holds(drives: &[&str]) -> String {
    if drives.contains(&"motor") {
        "it holds its load with its motor off".into()
    } else {
        format!(
            "it would hold its load undriven (its {} turns it whatever the thread's friction)",
            drives.join(", ")
        )
    }
}

/// The `screw` class (module doc): each screw's self-locking against
/// whether a drive turns it, a WARN or a note.
pub fn check(scene: &Scene, found: &mut Findings, notes: &mut Vec<String>) {
    let Some(t) = &scene.tendons else { return };
    for b in scene.bodies.iter().filter(|b| b.kind == Kind::Screw) {
        let Some(th) = t
            .joints
            .iter()
            .filter(|j| j.body == b.name)
            .find_map(|j| thread(scene, b, j))
        else {
            continue;
        };
        if !th.self_locking() {
            continue;
        }
        let angles = format!(
            "its lead angle {} is at or under its friction angle {} (mu_eff {} >= tan(lambda) \
             = p / (2 pi r) = {:.4})",
            deg(th.lead()),
            deg(th.friction()),
            th.mu_eff,
            th.tan_lead
        );
        let drives: Vec<&str> = scene
            .drives
            .iter()
            .filter(|d| d.body == b.name)
            .map(|d| match d.kind {
                DriveKind::Motor => "motor",
                DriveKind::Angle => "angle table",
                DriveKind::Velocity => "velocity",
            })
            .collect();
        if !drives.is_empty() {
            notes.push(format!(
                "screw {} self-locks: {angles}, so {}; its raising efficiency tan(lambda) / \
                 tan(lambda + phi) is {:.1} %",
                b.name,
                holds(&drives),
                100.0 * th.efficiency()
            ));
            continue;
        }
        found.add(
            Finding::new(
                Level::Warn,
                Class::Screw,
                format!("screw {}: self-locking", b.name),
                format!(
                    "screw {} self-locks: {angles}, and no drive turns it: whatever drives it \
                     along its axis (its weight, a cord, a spring, a load) drives it the way \
                     it locks, so it stays where it is laid",
                    b.name
                ),
            )
            .body(&b.name)
            .adjust(format!(
                "put a motor on {} to turn it, or a pitch over 2 pi r mu_eff = {} (now {}) so \
                 its lead angle clears the friction angle",
                b.name,
                mm(2.0 * PI * th.radius * th.mu_eff),
                mm(th.pitch)
            ))
            .severity(th.mu_eff / th.tan_lead),
        );
    }
}

/// The `screw` class's contact rule (module doc, rung AM.10): each contact
/// between a screw no drive prescribes and a body of one coordinate on the
/// world no drive prescribes, the body's generalised mass carried onto the
/// screw's travel by the contact's rates at the lay, and the screw's
/// Painleve bound with it; a WARN past it.
pub fn contacts(scene: &Scene, st: &Stroke, found: &mut Findings) {
    let (md, Some(t)) = (&st.model, &scene.tendons) else {
        return;
    };
    let Some(rest) = st.poses.first() else { return };
    let moves = |bi: usize| {
        md.bodies[bi]
            .dof()
            .filter(|&q| !st.prescribed.get(q).copied().unwrap_or(true))
    };
    for c in &md.contacts {
        for (si, oi) in [(c.a, c.b), (c.b, c.a)] {
            let (sb, ob) = (&md.bodies[si], &md.bodies[oi]);
            let (screw, load) = (&scene.bodies[sb.i], &scene.bodies[ob.i]);
            if screw.kind != Kind::Screw
                || !matches!(load.kind, Kind::Slide | Kind::Hinge | Kind::Screw)
                || load.parent.is_some()
                || ob.gmass <= 0.0
            {
                continue;
            }
            let (Some(qs), Some(qo)) = (moves(si), moves(oi)) else {
                continue;
            };
            let Some(th) = t
                .joints
                .iter()
                .filter(|j| j.body == screw.name)
                .find_map(|j| thread(scene, screw, j))
            else {
                continue;
            };
            let Some(g0) = contacts::gap_at(c, &rest.poses) else {
                continue;
            };
            let rate = contacts::rates(md, c, &rest.q, &g0);
            let (rs, ro) = (rate[qs], rate[qo]);
            if !(rs.abs() > RATE_NONE && ro.abs() > RATE_NONE) {
                continue;
            }
            // the load's mass on the screw's travel, and the screw's own: its mass m and its
            // inertia I about the axis, from its gmass m + I (2 pi / p)^2
            let big_m = ob.gmass * (rs / ro).powi(2);
            let (m, r, tan, mu) = (sb.mass, th.radius, th.tan_lead, th.mu_eff);
            let i = (sb.gmass - m) * (th.pitch / (2.0 * PI)).powi(2);
            let mr2 = (m + big_m) * r * r;
            let (lhs, rhs) = (mu * tan * (mr2 - i).abs(), tan * tan * mr2 + i);
            if lhs < rhs {
                continue;
            }
            let star = i * (1.0 + mu * tan) / (r * r * tan * (mu - tan)) - m;
            found.add(
                Finding::new(
                    Level::Warn,
                    Class::Screw,
                    format!("screw {}: contact {}", screw.name, c.name),
                    format!(
                        "screw {} carries {}'s mass through contact {} while it is closed, M = \
                         {big_m:.4} kg on its travel, and with m + M = {:.4} kg its thread is \
                         past its Painleve bound: mu_eff tan(lambda) |(m + M) r^2 - I| = {lhs:.4e} \
                         >= tan(lambda)^2 (m + M) r^2 + I = {rhs:.4e}; when it lowers with the \
                         contact closed (the thread's friction against the push) the step has \
                         no single answer and the contact closes and opens (at a fine step \
                         the steps the halving's floor cannot solve are solved on the push of \
                         the step before, counted on the run's line); raising it is steady",
                        screw.name,
                        load.name,
                        c.name,
                        m + big_m
                    ),
                )
                .body(&screw.name)
                .adjust(format!(
                    "put a bumper with damping in contact {}'s place (its push a force of the \
                     gap, so {}'s mass leaves the thread's normal), or keep the mass on the \
                     screw's travel under M* = I (1 + mu_eff tan(lambda)) / (r^2 tan(lambda) \
                     (mu_eff - tan(lambda))) - m = {star:.3} kg",
                    c.name, load.name
                ))
                .severity(lhs / rhs),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Thread, holds};

    /// A motor's screw holds its load with the motor off; a prescribed
    /// drive's is said to turn it, never to be "off" (X.5's verifier's
    /// minor note 4).
    #[test]
    fn a_self_locking_screws_note_names_what_its_drive_does() {
        assert_eq!(holds(&["motor"]), "it holds its load with its motor off");
        assert_eq!(
            holds(&["angle table", "motor"]),
            "it holds its load with its motor off"
        );
        let v = holds(&["velocity"]);
        assert!(
            v.contains("undriven") && v.contains("its velocity turns it"),
            "{v}"
        );
        assert!(!v.contains(" off"), "{v}");
    }

    /// The lock's edge is `mu_eff = tan(lambda)` and the efficiency the
    /// textbook's: `screw_lock`'s `Hold` (p 2 mm, r 4 mm, mu 0.2) locks at
    /// an efficiency of tan(lambda) / tan(lambda + phi), 0.2801 (X.2's
    /// verifier's figure, computed apart), and its `Slip` (p 8 mm) does not;
    /// a part in a million either side of the edge decides it.
    #[test]
    fn a_thread_self_locks_at_and_under_its_friction_angle() {
        let at = |p: f64, mu: f64| Thread {
            tan_lead: p / (2.0 * std::f64::consts::PI * 0.004),
            mu_eff: mu,
            radius: 0.004,
            pitch: p,
        };
        let hold = at(0.002, 0.2);
        assert!(hold.self_locking());
        assert!(
            (hold.efficiency() - 0.280_104_674_9).abs() < 1e-10,
            "{hold:?}"
        );
        assert!(!at(0.008, 0.2).self_locking());
        let edge = at(0.002, 0.2).tan_lead;
        assert!(at(0.002, edge).self_locking());
        assert!(at(0.002, edge * (1.0 + 1e-6)).self_locking());
        assert!(!at(0.002, edge * (1.0 - 1e-6)).self_locking());
        // at the edge the efficiency is tan(l) / tan(2 l), under a half
        assert!(at(0.002, edge).efficiency() < 0.5);
    }
}
