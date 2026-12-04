//! `coupling` (rung U.5, 1.12.0's item 4): each coupling of
//! `tendons.couplings[]` judged as a mesh of two parts, from the scene
//! alone, before any stroke is posed (a rack the model refuses leaves no
//! tendon model to pose, so the stroke's classes would not see it):
//!
//! - **REFUSE** a rack whose slide's axis is not across its pinion's
//!   hinge axis: a coupling between a hinge and a slide is a rack and
//!   pinion, its pitch line in the plane the pinion turns in, so the two
//!   axes are perpendicular, `|u_h x e_s| = 1`.  Held within
//!   [`MESH_FIT`], the fit the tendon model holds a rack given by its pitch
//!   radius to (`involve_tendon::model`'s `rack`, which refuses such a
//!   scene by name at load; the reader refuses a typed `ratio` on a rack,
//!   so every rack's pose is the model's too).  This REFUSE always
//!   coincides with the model's refusal; it adds the angle and the
//!   adjustment, and `run --design` and `check --design` refuse with it
//!   before the model is built.
//!   A rack whose axis leans out of the pinion's plane would mesh along a
//!   helix, not the line the ratio says.
//! - **WARN** a coupling of `efficiency` at or under one half driven from
//!   `body_b`'s side alone: a drive (`drives[]`) on `body_b`, or on a body
//!   reached from it through other couplings without passing `body_a`, and
//!   none on `body_a`'s side.  Driven back from b, the mesh passes `2 - 1 /
//!   eta` of the power (`Solver::loss_rows`: a's torque `rho lam (1 - c)`, c
//!   = 1 / eta - 1), which is not positive at eta <= 1/2: the mesh locks
//!   in the drive's own direction (the worm's self-locking), and the drive
//!   stalls against it.  A WARN, not a REFUSE: a lock may be the design
//!   (a held load the drive is meant to hold, not turn), and the run says
//!   what happens.  Its adjustment names the two ways out: drive from
//!   `body_a`'s side (swap the coupling's bodies if `body_b` is the worm),
//!   or a mesh of efficiency over one half.
//!
//! Regions: `coupling <name>: rack axis`, `coupling <name>: self-locking`,
//! so the two never merge ([`Findings::add`]).  Angles in degrees.

use involve_geom::consts::MESH_FIT;
use involve_geom::num::{cross, dot, norm};
use involve_scene::tendons::TendonCoupling;
use involve_scene::{Kind, Scene};

use crate::{Class, Finding, Findings, Level, deg};

/// The efficiency at or under which a mesh cannot be driven back: the
/// loss row's back share `2 - 1 / eta` (U.0's section 5) is zero there.
/// Derived from the share, not typed: the root of `2 - 1 / eta = 0`.
#[must_use]
pub fn self_locking(efficiency: f64) -> bool {
    2.0 - 1.0 / efficiency <= 0.0
}

/// The `coupling` class (module doc): each coupling's rack axis, and its
/// self-locking against where its drives are.
pub fn check(scene: &Scene, found: &mut Findings) {
    let Some(t) = &scene.tendons else { return };
    for c in &t.couplings {
        rack_axis(scene, c, found);
        locked_drive(scene, &t.couplings, c, found);
    }
}

/// A body's kind and unit axis (world, at the scene's pose), if it has
/// one.
fn axis_of(scene: &Scene, name: &str) -> Option<(Kind, [f64; 3])> {
    let b = scene.body(name)?;
    let a = b.axis?;
    let n = norm(a);
    (n > 0.0).then(|| (b.kind, [a[0] / n, a[1] / n, a[2] / n]))
}

/// The REFUSE of a rack not across its pinion (module doc).
fn rack_axis(scene: &Scene, c: &TendonCoupling, found: &mut Findings) {
    let (Some((ka, ua)), Some((kb, ub))) = (axis_of(scene, &c.body_a), axis_of(scene, &c.body_b))
    else {
        return;
    };
    let hinge = |k: Kind| matches!(k, Kind::Hinge | Kind::Driven);
    let (pinion, rack) = match (hinge(ka), hinge(kb), ka, kb) {
        (true, false, _, Kind::Slide) => (&c.body_a, &c.body_b),
        (false, true, Kind::Slide, _) => (&c.body_b, &c.body_a),
        _ => return,
    };
    let across = norm(cross(ua, ub));
    if (across - 1.0).abs() <= MESH_FIT {
        return;
    }
    let angle = dot(ua, ub).clamp(-1.0, 1.0).acos();
    found.add(
        Finding::new(
            Level::Refuse,
            Class::Coupling,
            format!("coupling {}: rack axis", c.name),
            format!(
                "coupling {}: the rack {rack}'s axis is {} from its pinion {pinion}'s, not \
                 across it (|u_h x e_s| = {across}, 1 within {MESH_FIT:e}): the pitch line \
                 leaves the plane the pinion turns in, and the teeth would not mesh at the \
                 ratio",
                c.name,
                deg(angle)
            ),
        )
        .body(rack)
        .adjust(format!(
            "turn {rack}'s axis (or {pinion}'s) so the two are perpendicular: {} now, 90.00 \
             deg needed",
            deg(angle)
        ))
        .severity((across - 1.0).abs()),
    );
}

/// The bodies reached from `from` through the couplings without passing
/// `stop` (`from` itself included).
fn side(couplings: &[TendonCoupling], from: &str, stop: &str) -> Vec<String> {
    let mut seen = vec![from.to_string()];
    let mut i = 0;
    while i < seen.len() {
        let at = seen[i].clone();
        for c in couplings {
            let next = if c.body_a == at {
                &c.body_b
            } else if c.body_b == at {
                &c.body_a
            } else {
                continue;
            };
            if next != stop && !seen.contains(next) {
                seen.push(next.clone());
            }
        }
        i += 1;
    }
    seen
}

/// The WARN of a self-locking mesh driven from b's side (module doc).
fn locked_drive(
    scene: &Scene,
    couplings: &[TendonCoupling],
    c: &TendonCoupling,
    found: &mut Findings,
) {
    if !self_locking(c.efficiency) {
        return;
    }
    let on = |bodies: &[String]| -> Vec<String> {
        scene
            .drives
            .iter()
            .filter(|d| bodies.contains(&d.body))
            .map(|d| d.body.clone())
            .collect()
    };
    let b_side = on(&side(couplings, &c.body_b, &c.body_a));
    let a_side = on(&side(couplings, &c.body_a, &c.body_b));
    if b_side.is_empty() || !a_side.is_empty() {
        return;
    }
    found.add(
        Finding::new(
            Level::Warn,
            Class::Coupling,
            format!("coupling {}: self-locking", c.name),
            format!(
                "coupling {}: efficiency {} is at or under 1/2, and its drive is on {}'s side \
                 ({}) with none on {}'s: driven back from {} the mesh passes 2 - 1/efficiency \
                 = {} of the power, so it locks in the drive's own direction and the drive \
                 stalls against it",
                c.name,
                c.efficiency,
                c.body_b,
                b_side.join(", "),
                c.body_a,
                c.body_b,
                2.0 - 1.0 / c.efficiency
            ),
        )
        .body(&c.body_b)
        .adjust(format!(
            "drive from {}'s side (swap body_a and body_b if {} is the worm), or use a mesh of \
             efficiency over 1/2",
            c.body_a, c.body_b
        ))
        .severity(1.0 / c.efficiency),
    );
}
