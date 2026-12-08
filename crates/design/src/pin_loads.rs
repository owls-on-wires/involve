//! `pin_load` (rung AA.5, 1.17.0; goal-v1.17.0's item 5, `.external` rung
//! AA.0's derivation, section 7): each joint's pin against the load across
//! it, at rest and at each pose of the stroke.
//!
//! A joint whose `tendons.joints[]` entry declares a `pin` with a
//! `break_load` (the owner's rulings 3 (a) and 4 (a)) is judged; its limit is
//! `break_load / safety_factor`, as a cord's overload limit is.  The load is
//! the quasi-static reaction's part across the joint's free direction: a
//! hinge's radial load `|R - (R . a) a|` (a its world axis), a slide's load
//! across its travel (a its world direction), `R` the force its parent or the
//! world exerts on the body through the joint.  It is the run's own pass
//! (`involve_tendon`'s `solver/reaction.rs`, the statics it lays with) from
//! the leaves of each chain inward, with the bodies at rest at the pose
//! (dp = dl = 0): a body's force is minus every force on it and on the bodies
//! it carries,
//!
//! ```text
//! R_i = - sum over b carried by i (and i) of [ m_b g + loads_b(t) + springs on b + cords on b ]
//! ```
//!
//! the springs `k (L - L0)` at the pose (no damper: nothing moves), `L0` as
//! the run lays it (the private `laws::rest_lengths`), and the cords at rest
//! only: there the run lays each segment's rest length from its
//! pretension, so its tension is `EA max(ell / l0 - 1, 0)`, the
//! pretension, exactly the run's first instant.  At a pose of the stroke a
//! segment's rest length is where the cord has slid through its guides,
//! which the step solves and the check does not, so the cords' share there
//! is left out and a note says so.  Stops, contacts, pins and slots, laws,
//! couplings and the joints' friction need the solve's multipliers, and the
//! bodies' inertia the run's motion: they are left out too, in the same
//! note.  The dynamic peak is the run's `reaction_force`
//! (`docs/outputs.md`).
//!
//! REFUSE when the load is past the limit, WARN when it is past
//! [`PIN_LOAD_SHARE`] of it (the owner's ruling 3 (a)): a pin loaded past
//! half its rated load has no margin left for the dynamics the check does not
//! see.  Region `body B/pin`, the finding at the pose of the largest load.

use involve_geom::num::{V3, add, dot, norm, scale, sub};
use involve_scene::Scene;
use involve_scene::tendons::TendonPretension;

use crate::stroke::Stroke;
use crate::{Class, Finding, Findings, Level, mm};

/// The share of a pin's limit, `break_load / safety_factor`, past which its
/// load is warned (the owner's ruling 3 (a), 1.17.0): half, the cords'
/// "working load" convention of a rated load over two.
pub const PIN_LOAD_SHARE: f64 = 0.5;

/// A force in newtons as a finding prints it (four decimals: a tenth of a
/// millinewton, below what a printed pin's rating says).
#[must_use]
pub fn newtons(x: f64) -> String {
    format!("{x:.4} N")
}

/// Every body's quasi-static joint reaction force at the stroke's pose k
/// (N, world; the module doc's pass): minus the forces on it and on every
/// body it carries.  `cords` adds the cords' spans at the pretension the
/// run lays them with (exact at rest, pose 0, only).
#[must_use]
pub fn reactions(st: &Stroke, k: usize, cords: bool) -> Vec<V3> {
    let md = &st.model;
    let nb = md.bodies.len();
    let mut fe = vec![[0.0; 3]; nb];
    let Some(pose) = st.poses.get(k) else {
        return fe;
    };
    let poses = &pose.poses;
    let mut on = |b: usize, f: V3| {
        if let Some(x) = fe.get_mut(b) {
            *x = add(*x, f);
        }
    };
    for b in &md.bodies {
        if b.mass != 0.0 {
            on(b.i, scale(b.mass, md.g));
        }
    }
    for ld in &md.loads {
        on(ld.body, ld.at(pose.t));
    }
    // the springs at the pose, their rest lengths the run's lay at rest (`laws::rest_lengths`)
    let rest = st
        .poses
        .first()
        .map_or(poses.as_slice(), |r| r.poses.as_slice());
    let l0 = crate::laws::rest_lengths(st, rest);
    for (sp, l0) in md.springs.iter().zip(&l0) {
        let xa = poses[sp.a].point(sp.pa);
        let xb = sp.b.map_or(sp.pb, |b| poses[b].point(sp.pb));
        let d = sub(xb, xa);
        let len = norm(d);
        if len > 0.0 {
            // the tension pulls the two ends together: +T dir on a's end, -T dir on b's
            let f = scale(sp.k * (len - l0) / len, d);
            on(sp.a, f);
            if let Some(b) = sp.b {
                on(b, scale(-1.0, f));
            }
        }
    }
    if cords {
        for (c, gc) in md.cables.iter().zip(&pose.geo) {
            for (j, p) in lay_tensions(c, &gc.ell).into_iter().enumerate() {
                if p == 0.0 {
                    continue;
                }
                for sp in gc.spans.iter().filter(|s| s.j == j) {
                    let w = scale(p, gc.pull(sp));
                    on(sp.body_a, w);
                    on(sp.body_b, scale(-1.0, w));
                }
            }
        }
    }
    // from the leaves inward: a body's reaction holds its own forces and its children's
    let mut fr = vec![[0.0; 3]; nb];
    for &b in md.tree.order().iter().rev() {
        fr[b] = sub(fr[b], fe[b]);
        if let Some(p) = md.tree.parent(b) {
            fr[p] = add(fr[p], fr[b]);
        }
    }
    fr
}

/// Each segment's tension as the run lays the cord `c` on its segments'
/// lengths `ell` (`Solver::lay`): rest lengths `ell / (1 + t0 / EA)` from
/// its pretension t0, or its slack's spread over its length, and the
/// tension `EA max(ell / l0 - 1, 0)`.  The force laws' magnet check reads
/// them too (rung AD.5, `crate::forces`).
pub(crate) fn lay_tensions(c: &involve_tendon::model::Cable, ell: &[f64]) -> Vec<f64> {
    let t0: Vec<f64> = match &c.pre {
        TendonPretension::Uniform(p) => vec![*p; ell.len()],
        TendonPretension::PerSegment(v) => v.clone(),
    };
    let tot: f64 = ell.iter().sum();
    ell.iter()
        .enumerate()
        .map(|(j, l)| {
            let l0 = if c.slack == 0.0 {
                l / (1.0 + t0.get(j).copied().unwrap_or(0.0) / c.ea)
            } else {
                l * (1.0 + c.slack / tot)
            };
            c.ea * (l / l0 - 1.0).max(0.0)
        })
        .collect()
}

/// The load across body b's pin from its reaction force `f` at the
/// stroke's pose k (N): the part of `f` across the joint's world axis (a
/// hinge's) or direction (a slide's), `|f - (f . a) a|`, as the run's
/// `pin_loads` reads it; the whole of `f` on a body with no coordinate.
#[must_use]
pub fn across(st: &Stroke, k: usize, b: usize, f: V3) -> f64 {
    let md = &st.model;
    let Some(pose) = st.poses.get(k) else {
        return norm(f);
    };
    let joints = md.tree.at(&pose.q);
    let kin = md.tree.kin(&joints);
    let a = match md.bodies.get(b) {
        Some(body) if body.dof().is_some() => {
            if body.is_slide() {
                kin.col(b, joints.poses[b].p)
            } else {
                kin.spin(b)
            }
        }
        _ => [0.0; 3],
    };
    let na = norm(a);
    if na > 0.0 {
        let a = scale(1.0 / na, a);
        norm(sub(f, scale(dot(f, a), a)))
    } else {
        norm(f)
    }
}

/// A judged pin: its body, its radius and its limit's parts.
struct Judged {
    body: usize,
    name: String,
    slide: bool,
    radius: f64,
    break_load: f64,
    safety_factor: f64,
}

/// `pin_load` on the stroke `st` of `scene` (the module doc): nothing for a
/// scene with no `pin` that gives a `break_load`.
pub fn check(scene: &Scene, st: &Stroke, found: &mut Findings, notes: &mut Vec<String>) {
    let md = &st.model;
    let judged: Vec<Judged> = scene
        .tendons
        .iter()
        .flat_map(|t| &t.joints)
        .filter_map(|j| {
            let pin = j.pin.as_ref()?;
            let break_load = pin.break_load?;
            let b = md.bodies.iter().find(|b| b.name == j.body)?;
            Some(Judged {
                body: b.i,
                name: b.name.clone(),
                slide: b.is_slide(),
                radius: pin.radius,
                break_load,
                safety_factor: pin.safety_factor,
            })
        })
        .collect();
    if judged.is_empty() {
        return;
    }
    let cords = !md.cables.is_empty();
    notes.push(format!(
        "pin_load: each pin's load is the quasi-static reaction across its joint: the weights, \
         the loads and the springs at each pose{}; stops, contacts, pins and slots, laws, \
         couplings, the joints' friction and the bodies' inertia are left out (the run's \
         reaction_force has them, and its dynamic peak)",
        if cords {
            ", the cords at their laid pretension at rest only (a cord's tension at a pose of \
             the stroke is where it has slid through its guides, which the run solves)"
        } else {
            ""
        }
    ));
    for k in 0..st.poses.len() {
        let fr = reactions(st, k, k == 0);
        let t = st.poses[k].t;
        for p in &judged {
            if let Some(f) = judge(p, across(st, k, p.body, fr[p.body]), t) {
                found.add(f);
            }
        }
    }
}

/// The finding of pin `p` carrying `load` (N) across it at the stroke's
/// time t: REFUSE past its limit, WARN past [`PIN_LOAD_SHARE`] of it (a
/// NaN load is past), None within.
fn judge(p: &Judged, load: f64, t: f64) -> Option<Finding> {
    let limit = p.break_load / p.safety_factor;
    let what = if p.slide {
        "the load across its slide"
    } else {
        "the radial load on its pin"
    };
    let rated = format!(
        "its limit {} (break_load {} / safety_factor {}) on a {} radius pin",
        newtons(limit),
        newtons(p.break_load),
        p.safety_factor,
        mm(p.radius)
    );
    let warn_need = load * p.safety_factor / PIN_LOAD_SHARE;
    let within = load <= limit;
    let (level, reason, adjust) = if !within {
        (
            Level::Refuse,
            format!("{what} is {} at t = {t:.4} s, past {rated}", newtons(load)),
            format!(
                "a pin whose break_load is over {} at safety_factor {}, over {} to clear the \
                 warning too (a thicker pin or a stronger material), or less load across it",
                newtons(load * p.safety_factor),
                p.safety_factor,
                newtons(warn_need)
            ),
        )
    } else if load > PIN_LOAD_SHARE * limit {
        (
            Level::Warn,
            format!(
                "{what} is {} at t = {t:.4} s, over design.pin_load_share ({PIN_LOAD_SHARE}) of \
                 {rated}",
                newtons(load)
            ),
            format!(
                "a pin whose break_load is over {} at safety_factor {} (a thicker pin or a \
                 stronger material), or less load across it",
                newtons(warn_need),
                p.safety_factor
            ),
        )
    } else {
        return None;
    };
    Some(
        Finding::new(
            level,
            Class::PinLoad,
            format!("body {}/pin", p.name),
            reason,
        )
        .body(&p.name)
        .at(t)
        .severity(load / limit)
        .adjust(adjust),
    )
}

#[cfg(test)]
mod tests {
    use super::{across, reactions};
    use crate::stroke::Stroke;
    use involve_scene::Scene;

    /// Two links in a chain on horizontal hinges (rung AA.5): at rest the
    /// shoulder carries both weights, the elbow the fore link's, each
    /// across its axis, as statics says (`chain_reactions`' (m1 + m2) g at
    /// rest, AA.0-derive section 7); a load on the fore link adds to both,
    /// and a load along the axes is no pin's.
    #[test]
    fn the_quasi_static_reactions_are_the_carried_weights_and_loads() {
        let text = r#"{"involve_scene": 3, "bodies": [
            {"name": "Frame", "kind": "fixed"},
            {"name": "Upper", "kind": "hinge", "axis": [0, 1, 0], "mass": 0.1,
             "com": [0.05, 0, 0], "inertia": [[1e-6, 0, 0], [0, 1e-4, 0], [0, 0, 1e-4]]},
            {"name": "Fore", "kind": "hinge", "axis": [0, 1, 0], "parent": "Upper",
             "position": [0.1, 0, 0], "mass": 0.05, "com": [0.05, 0, 0],
             "inertia": [[1e-6, 0, 0], [0, 5e-5, 0], [0, 0, 5e-5]]},
            {"name": "Anchor", "kind": "fixed", "position": [0.2, 0, 0.3]}],
            "scenario": {"gravity": [0, 0, -9.81], "duration": 0.1, "output_rate": 100,
              "loads": [{"body": "Fore", "force": [[0, 0, 0.5, 0.2], [1, 0, 0.5, 0.2]]}]},
            "solver": {"mode": "tendon"}, "tendons": {"cables": [
              {"name": "lift", "EA": 500.0, "diameter": 0.0005, "pretension": 0.1,
               "nodes": [{"type": "end", "body": "Anchor", "point": [0, 0, 0]},
                         {"type": "end", "body": "Fore", "point": [0.1, 0, 0]}]}]}}"#;
        let st = Stroke::new(&Scene::parse(text, None).unwrap())
            .unwrap()
            .unwrap();
        let (upper, fore) = (1, 2);
        let g = 9.81;
        // without the cord: the load lifts 0.2 N and pulls 0.5 N along the axes, so the shoulder
        // holds (m1 + m2) g - 0.2 across and -0.5 along, the elbow m2 g - 0.2 across
        let fr = reactions(&st, 0, false);
        let want_upper = (0.1 + 0.05) * g - 0.2;
        let want_fore = 0.05 * g - 0.2;
        assert!((fr[upper][2] - want_upper).abs() < 1e-12, "{:?}", fr[upper]);
        assert!((fr[upper][1] + 0.5).abs() < 1e-12, "{:?}", fr[upper]);
        assert!((across(&st, 0, upper, fr[upper]) - want_upper).abs() < 1e-12);
        assert!((across(&st, 0, fore, fr[fore]) - want_fore).abs() < 1e-12);
        // the cord, straight up from Fore's tip, laid at its pretension: 0.1 N more lifted off
        // each (the run's lay, exact at rest; EA times the rounding of ell / l0, 500 x 1e-16, is
        // under 1e-12 but not 1e-14)
        let fr = reactions(&st, 0, true);
        let want_upper = want_upper - 0.1;
        let want_fore = want_fore - 0.1;
        assert!((fr[upper][2] - want_upper).abs() < 1e-12, "{:?}", fr[upper]);
        assert!((fr[upper][1] + 0.5).abs() < 1e-12, "{:?}", fr[upper]);
        assert!((across(&st, 0, upper, fr[upper]) - want_upper).abs() < 1e-12);
        let got = across(&st, 0, fore, fr[fore]);
        assert!(
            (got - want_fore).abs() < 1e-12,
            "{got} {want_fore} {:?}",
            fr[fore]
        );
    }

    /// A slide's pin load is the part of its reaction across its travel
    /// (rung AA.5): a carriage on a level slide (x) under its weight and a
    /// load along and across its travel carries its weight and the load's
    /// part across, not the part along (which its cord or drive takes).
    #[test]
    fn a_slides_pin_load_is_the_part_across_its_travel() {
        let text = r#"{"involve_scene": 3, "bodies": [
            {"name": "Frame", "kind": "fixed"},
            {"name": "Carriage", "kind": "slide", "axis": [1, 0, 0], "mass": 0.3},
            {"name": "Anchor", "kind": "fixed", "position": [0.2, 0, 0]}],
            "scenario": {"gravity": [0, 0, -9.81], "duration": 0.1, "output_rate": 100,
              "loads": [{"body": "Carriage", "force": [[0, 4, 0, -1], [1, 4, 0, -1]]}]},
            "solver": {"mode": "tendon"}, "tendons": {"cables": [
              {"name": "c", "EA": 500.0, "diameter": 0.0005,
               "nodes": [{"type": "end", "body": "Frame", "point": [0, 0, 0.1]},
                         {"type": "end", "body": "Anchor", "point": [0, 0, 0.1]}]}]}}"#;
        let st = Stroke::new(&Scene::parse(text, None).unwrap())
            .unwrap()
            .unwrap();
        let fr = reactions(&st, 0, true);
        let want = 0.3 * 9.81 + 1.0;
        assert!((fr[1][0] + 4.0).abs() < 1e-12, "{:?}", fr[1]);
        assert!(
            (across(&st, 0, 1, fr[1]) - want).abs() < 1e-12,
            "{:?}",
            fr[1]
        );
    }
}
