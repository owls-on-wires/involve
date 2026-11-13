//! The route classes of GOAL.md's V.7 scope, node by node at rest and
//! along the stroke: `bend_radius` (2), `wrap_angle` (3), `via_angle` (4),
//! `capstan` (5) and `drum_capacity` (6).
//!
//! The angles are the route's own, as the solver lays it at each pose
//! (`involve_geom::route`): a wrap's `dth` is its arc plus 2 pi a whole
//! turn, positive turning about its axis from the route's first node to its
//! last; a via's bend is the angle between its two spans' directions; a
//! drum's take-off angle psi is measured about its axis from its `ref`, the
//! wound angle psi - anchor positive while cord is on the drum.  A drum's
//! axial coordinate is along its axis from its centre, in its body's
//! frame.

use std::f64::consts::{PI, TAU};

use involve_geom::consts::{FOLD_MARGIN, TANGENT_TOL};
use involve_geom::mesh::MeshQuery;
use involve_geom::num::{V3, cross, dot, norm, py_hypot, scale, sub};
use involve_geom::route::{Circle, NodeGeom, Winding};
use involve_scene::Scene;
use involve_scene::guides::{RimSurface, Shape};
use involve_scene::tendons::NodeKind;

use crate::stroke::Stroke;
use crate::{Class, Finding, Findings, Level, deg, mm};

/// An angle near the end of a route's range (rad): 5 deg.  A wrap's arc
/// under it, or within it of a whole turn, a via's bend within it of pi or
/// (without turns) under it: GOAL.md's V.7 scope, classes 3 and 4.
pub const ANGLE_NEAR: f64 = 5.0 * PI / 180.0;

/// The capstan's holding ratio past which friction is not known well
/// enough to hold it (class 5): 10^4 to one.  At mu theta = ln 10^4 a 10 %
/// error in mu moves the ratio by e^0.92, two and a half times.
pub const CAPSTAN_RATIO: f64 = 1e4;

/// The default least bend radius of a cord's centre line, in diameters,
/// for a cable that declares no `min_bend_radius` (class 2): a pin of three
/// cord diameters, the bend at which braided synthetic cords are commonly
/// rated to keep roughly two thirds of their strength.  A default is a
/// guess, so a bend under it warns and never refuses.
pub const DEFAULT_BEND_DIAMETERS: f64 = 2.0;

/// Two directions are parallel, or a point is on a line, within this
/// (unit vectors; metres): the same axis written twice in a scene.
pub const COAXIAL: f64 = 1e-6;

/// The route classes over the stroke.
#[expect(
    clippy::too_many_lines,
    reason = "each node's five classes in the order the scope states them, over one pass of the poses"
)]
pub fn check(
    scene: &Scene,
    st: &Stroke,
    meshes: &[Option<MeshQuery>],
    found: &mut Findings,
    notes: &mut Vec<String>,
) {
    let Some(td) = &scene.tendons else { return };
    let md = &st.model;
    let mut vias_unjudged = 0;
    let mut drums_unjudged = Vec::new();
    for (ci, (sc, mc)) in td.cables.iter().zip(&md.cables).enumerate() {
        let (d, r) = (sc.diameter, sc.diameter / 2.0);
        let (rmin, declared) = match sc.min_bend_radius {
            Some(x) => (x, true),
            None => (DEFAULT_BEND_DIAMETERS * d, false),
        };
        for (k, n) in sc.nodes.iter().enumerate() {
            let body = n.body.as_str();
            let region = format!("{}/node {k}", sc.name);
            // 2. bend radius
            let radius = match &n.kind {
                NodeKind::Wrap { radius, .. } => Some(("wrap", *radius)),
                NodeKind::Drum { radius, .. } => Some(("drum", *radius)),
                NodeKind::Via { .. } => {
                    let bends = st
                        .poses
                        .iter()
                        .map(|p| p.geo[ci].w[k].bend)
                        .fold(0.0, f64::max);
                    match via_radius(scene, body, n.point, r, d) {
                        Some(rv) if bends >= ANGLE_NEAR => Some(("via", rv)),
                        Some(_) => None,
                        None => {
                            vias_unjudged += 1;
                            None
                        }
                    }
                }
                NodeKind::End { .. } => None,
            };
            if let Some((what, rr)) = radius
                && rr < rmin
            {
                let level = if declared { Level::Refuse } else { Level::Warn };
                let whose = if declared {
                    "its min_bend_radius".to_string()
                } else {
                    format!(
                        "the default, {DEFAULT_BEND_DIAMETERS} x its diameter (the cable declares \
                         no min_bend_radius)"
                    )
                };
                let adj = if what == "via" {
                    format!("round the hole's edge to radius {}", mm(rmin - r))
                } else {
                    format!("raise the {what}'s radius to {}", mm(rmin))
                };
                found.add(
                    Finding::new(
                        level,
                        Class::BendRadius,
                        region.clone(),
                        format!(
                            "the {what} bends the cord's centre line at radius {}, under {} \
                             ({whose})",
                            mm(rr),
                            mm(rmin)
                        ),
                    )
                    .cable(&sc.name)
                    .body(body)
                    .adjust(adj)
                    .severity(rmin - rr),
                );
            }
            // 3-6, pose by pose
            for pose in &st.poses {
                let w = &pose.geo[ci].w[k];
                let t = pose.t;
                let mk = |level, class, reason: String| {
                    Finding::new(level, class, region.clone(), reason)
                        .cable(&sc.name)
                        .body(body)
                        .at(t)
                };
                match &n.kind {
                    NodeKind::Wrap { turns, .. } => {
                        #[expect(
                            clippy::cast_precision_loss,
                            reason = "whole turns, validated to at most 10^4: exact in f64"
                        )]
                        let arc = w.dth - TAU * *turns as f64;
                        if w.dth < 0.0 || w.inside {
                            found.add(
                                mk(
                                    Level::Refuse,
                                    Class::WrapAngle,
                                    format!(
                                        "the cord is off the wrap: its arc {}{}",
                                        deg(arc),
                                        if w.inside {
                                            ", a neighbour on or inside its circle"
                                        } else {
                                            ""
                                        }
                                    ),
                                )
                                .adjust(
                                    "move the wrap or its neighbours so that the cord turns \
                                     round it"
                                        .into(),
                                )
                                .severity(1.0 - w.dth),
                            );
                        } else if !(ANGLE_NEAR..=TAU - ANGLE_NEAR).contains(&arc) {
                            let why = if arc < ANGLE_NEAR {
                                "a small motion takes the cord off it"
                            } else {
                                "its spans nearly cross, and the model has no self-contact"
                            };
                            found.add(
                                mk(
                                    Level::Warn,
                                    Class::WrapAngle,
                                    format!(
                                        "the wrap's arc is {} (within {} of {}): {why}",
                                        deg(arc),
                                        deg(ANGLE_NEAR),
                                        if arc < ANGLE_NEAR { "0" } else { "a turn" }
                                    ),
                                )
                                .severity(ANGLE_NEAR - arc.min(TAU - arc)),
                            );
                        }
                    }
                    NodeKind::Via { turns, .. } => {
                        let wrong = w
                            .normal
                            .is_some_and(|nn| dot(w.ui, nn) <= 0.0 || dot(w.uo, nn) <= 0.0);
                        if w.bend > PI - FOLD_MARGIN || wrong {
                            let why = if wrong {
                                "a span reaches it from the wrong side of its normal".to_string()
                            } else {
                                format!(
                                    "it folds the cord back on itself: bend {} (within {} of 180)",
                                    deg(w.bend),
                                    deg(FOLD_MARGIN)
                                )
                            };
                            found.add(
                                mk(Level::Refuse, Class::ViaAngle, why)
                                    .adjust(
                                        "move the via or its neighbours so the cord passes \
                                         through it"
                                            .into(),
                                    )
                                    .severity(w.bend),
                            );
                        } else if w.bend > PI - ANGLE_NEAR {
                            found.add(
                                mk(
                                    Level::Warn,
                                    Class::ViaAngle,
                                    format!(
                                        "the via bends the cord by {} (within {} of 180): a \
                                         hairpin whose bearing side flips with a small motion",
                                        deg(w.bend),
                                        deg(ANGLE_NEAR)
                                    ),
                                )
                                .severity(w.bend),
                            );
                        } else if *turns == 0 && w.bend < ANGLE_NEAR {
                            found.add(
                                mk(
                                    Level::Warn,
                                    Class::ViaAngle,
                                    format!(
                                        "the via bends the cord by only {} (under {}): it may \
                                         not bear, while the model applies its friction as if \
                                         it did",
                                        deg(w.bend),
                                        deg(ANGLE_NEAR)
                                    ),
                                )
                                .severity(ANGLE_NEAR - w.bend),
                            );
                        }
                    }
                    NodeKind::Drum { .. } | NodeKind::End { .. } => {}
                }
                // 5. capstan
                if matches!(n.kind, NodeKind::Via { .. } | NodeKind::Wrap { .. }) {
                    let mu = mc.mu[k];
                    let theta = pose.geo[ci].theta[k];
                    let lim = CAPSTAN_RATIO.ln();
                    if mu * theta > lim {
                        #[expect(
                            clippy::cast_possible_truncation,
                            reason = "a count of whole turns, small and non-negative here"
                        )]
                        let max_turns = ((lim / mu - (theta % TAU)) / TAU).floor().max(0.0) as i64;
                        found.add(
                            mk(
                                Level::Warn,
                                Class::CapstanRatio,
                                format!(
                                    "mu x theta = {mu} x {:.3} rad = {:.2}: the capstan holds \
                                     {:.3e} to one, past {CAPSTAN_RATIO:e} (10 % on mu moves \
                                     it by x{:.2})",
                                    theta,
                                    mu * theta,
                                    (mu * theta).exp(),
                                    (0.1 * mu * theta).exp()
                                ),
                            )
                            .adjust(format!(
                                "at most {max_turns} whole turns at mu {mu}, or a lower mu"
                            ))
                            .severity(mu * theta),
                        );
                    }
                }
            }
            // 6. drum capacity
            if let NodeGeom::Drum { circle, winding } = &mc.nodes[k].geom {
                let bi = mc.nodes[k].body;
                match groove(scene, bi, circle, meshes[bi].as_ref(), d) {
                    None => drums_unjudged.push(region.clone()),
                    Some((g0, g1, src)) => {
                        for pose in &st.poses {
                            let w = &pose.geo[ci].w[k];
                            let (lo, hi) = band(winding, w.psi, r);
                            let over = (g0 - lo).max(hi - g1);
                            if over > 1e-9 {
                                let turns_over = over / winding.cz.abs().max(1e-300) / TAU;
                                found.add(
                                    Finding::new(
                                        Level::Refuse,
                                        Class::DrumCapacity,
                                        region.clone(),
                                        format!(
                                            "the winding occupies {} to {} along the drum's axis, \
                                             past its grooved length {} to {} ({src}) by {}",
                                            mm(lo),
                                            mm(hi),
                                            mm(g0),
                                            mm(g1),
                                            mm(over)
                                        ),
                                    )
                                    .cable(&sc.name)
                                    .body(body)
                                    .at(pose.t)
                                    .adjust(format!(
                                        "{turns_over:.2} turns too many at its pitch: move the \
                                         anchor or shorten the payout by {}",
                                        mm(over)
                                    ))
                                    .severity(over),
                                );
                            }
                        }
                    }
                }
                for pose in &st.poses {
                    let w = &pose.geo[ci].w[k];
                    let ang = w.psi - winding.psi_a;
                    let wound = winding.xs * ang;
                    if wound < -TANGENT_TOL {
                        found.add(
                            Finding::new(
                                Level::Refuse,
                                Class::DrumCapacity,
                                region.clone(),
                                format!(
                                    "the stroke pays out past the anchor: {} more than is wound \
                                     ({:.3} rad)",
                                    mm(-wound),
                                    -ang
                                ),
                            )
                            .cable(&sc.name)
                            .body(body)
                            .at(pose.t)
                            .adjust(format!(
                                "wind {:.3} rad more at the lay (the drum's `wound`)",
                                -ang
                            ))
                            .severity(-wound),
                        );
                    } else if winding.cz.abs() * TAU < d && ang > TAU {
                        found.add(
                            Finding::new(
                                Level::Refuse,
                                Class::DrumCapacity,
                                region.clone(),
                                format!(
                                    "{:.2} turns wound at a pitch of {}, under the cord's \
                                     diameter {}: the turns lie on each other, and the model \
                                     winds one layer at the drum's radius",
                                    ang / TAU,
                                    mm(winding.cz.abs() * TAU),
                                    mm(d)
                                ),
                            )
                            .cable(&sc.name)
                            .body(body)
                            .at(pose.t)
                            .adjust(format!("a pitch of at least {}", mm(d)))
                            .severity(ang),
                        );
                    }
                }
            }
        }
    }
    overlaps(scene, st, found);
    if vias_unjudged > 0 {
        notes.push(format!(
            "bend_radius: {vias_unjudged} via(s) have no edge or rim guide at them, so the scene \
             gives no radius there: not judged"
        ));
    }
    if !drums_unjudged.is_empty() {
        notes.push(format!(
            "drum_capacity: no helix guide and no mesh on the drum of {}: the grooved length is \
             not judged",
            drums_unjudged.join(", ")
        ));
    }
}

/// A via's bend radius as the scene gives it, if it does (class 2): an
/// `edge` guide of its body (torus or fillet) or a `rim` within reach of
/// it - the cord's centre within a cord diameter of where it would bear,
/// or the via inside the hole the guide rounds - the least of those found.
/// An edge bends the cord's centre at its radius plus the cord's; a rim
/// (a sharp exit) at the cord's own radius.
///
/// `x` is the via's point in its body's frame, `r` the cord's radius and
/// `d` its diameter.  Public for the viewer (rung N.3 of the viewer
/// batch): it rounds a drawn cord's corner at a via with this radius, the
/// one the check judges, so the picture and the check never disagree.
#[must_use]
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the geometry it computes (points, radii, coordinates as the formulas name them)"
)]
pub fn via_radius(scene: &Scene, body: &str, x: V3, r: f64, d: f64) -> Option<f64> {
    let b = scene.body(body)?;
    let mut best: Option<f64> = None;
    for g in &b.guides {
        let rel = sub(x, g.point);
        let near = match &g.shape {
            Shape::Torus {
                axis,
                radius_major,
                radius_minor,
                ..
            } => {
                let ax = unit(*axis);
                let z = dot(rel, ax);
                let rho = norm(sub(rel, scale(z, ax)));
                let dist = py_hypot(rho - radius_major, z);
                (dist <= radius_minor.max(*radius_major) + r + d).then_some(radius_minor + r)
            }
            Shape::Fillet {
                axis,
                radius_minor,
                z0,
                z1,
                ..
            } => {
                let ax = unit(*axis);
                let h = dot(rel, ax).clamp(*z0, *z1);
                let dist = norm(sub(rel, scale(h, ax)));
                (dist <= radius_minor + r + d).then_some(radius_minor + r)
            }
            Shape::Rim {
                axis,
                radius,
                surface,
                ..
            } => {
                let ax = unit(*axis);
                // the hole's centre where it exits (a plane), else the via's own level
                let z = match surface {
                    RimSurface::Plane { point, normal } => {
                        let den = dot(ax, *normal);
                        if den.abs() > COAXIAL {
                            dot(sub(*point, g.point), *normal) / den
                        } else {
                            dot(rel, ax)
                        }
                    }
                    RimSurface::Cylinder { .. } => dot(rel, ax),
                };
                let c = scale(z, ax);
                let dist = norm(sub(rel, c));
                (dist <= radius + d).then_some(r)
            }
            _ => None,
        };
        if let Some(v) = near {
            best = Some(best.map_or(v, |b0: f64| b0.min(v)));
        }
    }
    best
}

/// A direction made unit (the scene's reader refused a zero one).
fn unit(v: V3) -> V3 {
    let n = norm(v);
    scale(1.0 / n, v)
}

/// A drum's grooved length along its axis, in its circle's axial
/// coordinate (body frame), and where it came from: a coaxial `helix`
/// guide whose centre line is within a cord diameter of the winding's
/// radius, else the axial extent of the body mesh's vertices within the
/// winding's radius plus a diameter of the axis (the barrel, not the
/// flanges); None with neither.
fn groove(
    scene: &Scene,
    bi: usize,
    c: &Circle,
    mesh: Option<&MeshQuery>,
    d: f64,
) -> Option<(f64, f64, &'static str)> {
    let b = &scene.bodies[bi];
    for g in &b.guides {
        if let Shape::Helix {
            axis,
            radius,
            z0,
            z1,
            ..
        } = &g.shape
        {
            let ax = unit(*axis);
            let off = sub(g.point, c.c);
            let lateral = norm(sub(off, scale(dot(off, c.a), c.a)));
            if norm(cross(ax, c.a)) < COAXIAL && lateral < COAXIAL && (radius - c.r).abs() <= d {
                let base = dot(off, c.a);
                let s = dot(ax, c.a);
                let (a0, a1) = (base + z0 * s, base + z1 * s);
                return Some((a0.min(a1), a0.max(a1), "its helix guide"));
            }
        }
    }
    let mq = mesh?;
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for v in &mq.vertices {
        let rel = sub(*v, c.c);
        let z = dot(rel, c.a);
        let rho = norm(sub(rel, scale(z, c.a)));
        if rho <= c.r + d {
            lo = lo.min(z);
            hi = hi.max(z);
        }
    }
    (lo <= hi).then_some((lo, hi, "its mesh's barrel"))
}

/// The axial band a winding occupies with its take-off at psi: from the
/// anchor's place to the take-off's, widened by the cord's radius.
fn band(w: &Winding, psi: f64, r: f64) -> (f64, f64) {
    let z_t = w.z_a + w.cz * (psi - w.psi_a);
    (w.z_a.min(z_t) - r, w.z_a.max(z_t) + r)
}

/// Two windings on one drum body, coaxial, at radii within their cords'
/// half diameters of each other, whose bands overlap at a pose (class 6):
/// the cords would wind over each other.
fn overlaps(scene: &Scene, st: &Stroke, found: &mut Findings) {
    let Some(td) = &scene.tendons else { return };
    let md = &st.model;
    // (cable index, node index, body, circle, winding, cord radius)
    let mut drums = Vec::new();
    for (ci, mc) in md.cables.iter().enumerate() {
        for (k, n) in mc.nodes.iter().enumerate() {
            if let NodeGeom::Drum { circle, winding } = &n.geom {
                drums.push((ci, k, n.body, *circle, *winding, mc.r));
            }
        }
    }
    for i in 0..drums.len() {
        for j in i + 1..drums.len() {
            let (c1, k1, b1, ref o1, ref w1, r1) = drums[i];
            let (c2, k2, b2, ref o2, ref w2, r2) = drums[j];
            if b1 != b2 || (o1.r - o2.r).abs() >= r1 + r2 {
                continue;
            }
            let off = sub(o2.c, o1.c);
            let lateral = norm(sub(off, scale(dot(off, o1.a), o1.a)));
            if norm(cross(o1.a, o2.a)) >= COAXIAL || lateral >= COAXIAL {
                continue;
            }
            let (base, s) = (dot(off, o1.a), dot(o2.a, o1.a));
            for pose in &st.poses {
                let (l1, h1) = band(w1, pose.geo[c1].w[k1].psi, r1);
                let (l2, h2) = band(w2, pose.geo[c2].w[k2].psi, r2);
                let (a, b) = (base + l2 * s, base + h2 * s);
                let (l2, h2) = (a.min(b), a.max(b));
                let over = h1.min(h2) - l1.max(l2);
                if over > 1e-9 {
                    let (n1, n2) = (&td.cables[c1].name, &td.cables[c2].name);
                    let body = md.bodies[b1].name.as_str();
                    found.add(
                        Finding::new(
                            Level::Refuse,
                            Class::DrumCapacity,
                            format!("{n1}+{n2}/{body}"),
                            format!(
                                "the windings of {n1} (node {k1}) and {n2} (node {k2}) on \
                                 {body} overlap by {} along its axis: the cords would wind over \
                                 each other",
                                mm(over)
                            ),
                        )
                        .body(body)
                        .at(pose.t)
                        .adjust(format!("move one anchor {} along the axis", mm(over)))
                        .severity(over),
                    );
                }
            }
        }
    }
}
