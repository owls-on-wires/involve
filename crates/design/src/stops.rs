//! `stop` (GOAL.md's V.7 scope, class 7): each stop's gap at rest and
//! along the stroke, whether any joint closes it, and whether its faces
//! meet where it closes.
//!
//! A stop's gap is the solver's: face a's normal (world) dotted with face
//! b's point less face a's, positive open (`Solver::stop_gap`), so it is
//! measured at the first patch of each face name, as the model measures it;
//! its rate per coordinate is both bodies' velocity at face b's point along
//! that normal.  Whether the faces meet is judged over every patch of each
//! face's name: face b's patches sampled, carried with the joint that
//! closes the gap (a slide's travel along its axis by the gap over its
//! rate), and tested against face a's patches in face a's plane.

use std::f64::consts::TAU;

use involve_geom::consts::STOP_PAST;
use involve_geom::num::{V3, add, dot, norm, rowmat, scale, sub};
use involve_geom::pose::{Joint, Pose};
use involve_monitors::guides::{Code, Compiled, FULL, compile};
use involve_scene::Scene;
use involve_scene::guides::HUGE;

use crate::stroke::Stroke;
use crate::{Class, Finding, Findings, Level, mm};

/// A rate of the gap below this (m per m, or m per rad) is none: the
/// coordinate moves the faces along their plane, not toward each other.
pub const RATE_NONE: f64 = 1e-12;

/// A sample of face b counts as on face a within this of its edges (m).
pub const ON_FACE: f64 = 1e-6;

/// An unbounded face's samples reach this far from its inner edge (m):
/// far enough to meet any bounded face across from it in a maker's part.
pub const UNBOUNDED_REACH: f64 = 1.0;

/// The stop's gap at a pose.
fn gap(st: &involve_tendon::model::Stop, poses: &[Pose]) -> f64 {
    let (pa, pb) = (&poses[st.a], &poses[st.b]);
    dot(pa.dir(st.na), sub(pb.point(st.pb), pa.point(st.pa)))
}

/// `stop` over the stroke.
#[expect(
    clippy::too_many_lines,
    reason = "one stop's rules in the order the scope states them"
)]
pub fn check(scene: &Scene, s: &Stroke, found: &mut Findings) {
    let md = &s.model;
    let Some(rest) = s.poses.first() else { return };
    for (k, sm) in md.stops.iter().enumerate() {
        let Some(sc) = scene.scenario.stops.get(k) else {
            continue;
        };
        let region = format!("stop {}", sm.name);
        let body_b = md.bodies[sm.b].name.as_str();
        let g0 = gap(sm, &rest.poses);
        // the gap's rate per coordinate at rest, as the solver's Jacobian
        let xb = rest.poses[sm.b].point(sm.pb);
        let na = rest.poses[sm.a].dir(sm.na);
        // (through every coordinate that moves each face, its parents' with serial joints, rung
        // M.4b: a stop between a body and its parent closes by the child's coordinate alone)
        let mut rate = vec![0.0; md.nq()];
        let joints = md.tree.at(&rest.q);
        let kin = md.tree.kin(&joints);
        kin.each_col(sm.b, xb, &mut |i, c| rate[i] += dot(na, c));
        kin.each_col(sm.a, xb, &mut |i, c| rate[i] -= dot(na, c));
        let mk = |level, reason: String| {
            Finding::new(level, Class::Stop, region.clone(), reason).body(body_b)
        };
        // the coordinate that closes it best: a slide's, the largest rate
        let closer = (0..md.nq())
            .filter(|&i| rate[i].abs() > RATE_NONE)
            .max_by(|&i, &j| {
                let slide = |q: usize| md.tree.frames()[md.dofs[q]].joint == Joint::Slide;
                (slide(i), rate[i].abs())
                    .partial_cmp(&(slide(j), rate[j].abs()))
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
        let seat = closer.map(|i| {
            let b = &md.bodies[md.dofs[i]];
            let dq = -g0 / rate[i];
            let unit = if b.is_slide() { "mm" } else { "deg" };
            let v = if b.is_slide() {
                dq * 1e3
            } else {
                dq.to_degrees()
            };
            format!("move {} {v:+.3} {unit} along its joint to seat it", b.name)
        });
        if g0 < -STOP_PAST {
            let mut f = mk(
                Level::Refuse,
                format!(
                    "past at rest: the gap is {} (the run would start with joint_past_stop)",
                    mm(g0)
                ),
            )
            .severity(-g0);
            if let Some(a) = &seat {
                f = f.adjust(a.clone());
            }
            found.add(f);
        }
        if closer.is_none() {
            found.add(
                mk(
                    Level::Warn,
                    format!(
                        "the gap ({}) cannot close: no joint moves {} toward {}",
                        mm(g0),
                        sc.face_b,
                        sc.face_a
                    ),
                )
                .adjust(
                    "give one of its bodies a joint along the faces' normal, or remove the stop"
                        .into(),
                ),
            );
        }
        // both bodies prescribed or fixed: the stroke alone moves the gap
        let fixed_or_driven = |bi: usize| md.bodies[bi].dof().is_none_or(|i| s.prescribed[i]);
        let moving = md.bodies[sm.a].dof().is_some() || md.bodies[sm.b].dof().is_some();
        if moving && closer.is_some() && fixed_or_driven(sm.a) && fixed_or_driven(sm.b) {
            let (mut worst, mut t_worst) = (f64::INFINITY, 0.0);
            for p in &s.poses {
                let g = gap(sm, &p.poses);
                if g < worst {
                    worst = g;
                    t_worst = p.t;
                }
            }
            if worst < -STOP_PAST && g0 >= -STOP_PAST {
                found.add(
                    mk(
                        Level::Refuse,
                        format!(
                            "the drives move it past: the gap reaches {} (the prescribed motion \
                             runs through the stop)",
                            mm(worst)
                        ),
                    )
                    .at(t_worst)
                    .adjust("end the drive's table before the stop, or move the stop".into())
                    .severity(-worst),
                );
            } else if worst > STOP_PAST {
                found.add(
                    mk(
                        Level::Warn,
                        format!(
                            "the stroke never closes it: its least gap is {} (the drives move \
                             both bodies, so nothing else will)",
                            mm(worst)
                        ),
                    )
                    .at(t_worst),
                );
            }
        }
        // do the faces meet where the gap closes?
        let q_close = match closer {
            Some(i) if md.tree.frames()[md.dofs[i]].joint == Joint::Slide => {
                let mut q = rest.q.clone();
                q[i] += -g0 / rate[i];
                Some(q)
            }
            _ if g0.abs() <= STOP_PAST => Some(rest.q.clone()),
            _ => None,
        };
        if let Some(q) = q_close {
            let poses: Vec<Pose> = md.tree.at(&q).poses;
            let faces = |bi: usize, name: &str| -> Vec<Compiled> {
                scene.bodies[bi]
                    .guides
                    .iter()
                    .filter(|g| g.is_face() && g.name.as_deref() == Some(name))
                    .map(compile)
                    .collect()
            };
            let (fa, fb) = (faces(sm.a, &sc.face_a), faces(sm.b, &sc.face_b));
            let (pa, pb) = (&poses[sm.a], &poses[sm.b]);
            let meets = fb.iter().flat_map(samples).any(|x| {
                // face b's sample into face a's frame
                let w = pb.point(x);
                let xa = rowmat(sub(w, pa.p), &pa.r);
                fa.iter().any(|g| on_face(g, xa))
            });
            if !meets && !fa.is_empty() && !fb.is_empty() {
                found.add(
                    mk(
                        Level::Refuse,
                        format!(
                            "the faces do not meet where the gap closes: no part of {}.{} lies \
                             across from {}.{} (the model would stop a joint the parts do not)",
                            body_b, sc.face_b, md.bodies[sm.a].name, sc.face_a
                        ),
                    )
                    .adjust("move or widen a face so that the two overlap across the gap".into())
                    .severity(1.0),
                );
            }
        }
    }
}

/// Points of a face patch (its own body's frame): an annulus at its inner,
/// middle and outer radii every 10 degrees of its span (and its centre when
/// it has no hole), a rectangle on a 5 x 5 grid; an unbounded annulus out
/// to [`UNBOUNDED_REACH`].
#[expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a small count of samples from a span of at most a turn"
)]
fn samples(g: &Compiled) -> Vec<V3> {
    let mut out = Vec::new();
    match g.code {
        Code::Annulus => {
            let rout = if g.rout >= HUGE / 2.0 {
                g.rin + UNBOUNDED_REACH
            } else {
                g.rout
            };
            if g.rin <= 0.0 {
                out.push(g.p);
            }
            let n = ((g.aspan / 10f64.to_radians()).ceil() as usize).max(2);
            for rr in [g.rin, 0.5 * (g.rin + rout), rout] {
                if rr <= 0.0 {
                    continue;
                }
                for k in 0..=n {
                    let a = g.a0 + g.aspan * k as f64 / n as f64;
                    out.push(add(
                        g.p,
                        add(scale(rr * a.cos(), g.e1), scale(rr * a.sin(), g.e2)),
                    ));
                }
            }
        }
        Code::Rect => {
            for i in 0..5 {
                for j in 0..5 {
                    let u = g.u0 + (g.u1 - g.u0) * f64::from(i) / 4.0;
                    let v = g.v0 + (g.v1 - g.v0) * f64::from(j) / 4.0;
                    out.push(add(g.p, add(scale(u, g.e1), scale(v, g.e2))));
                }
            }
        }
        _ => {}
    }
    out
}

/// Whether point x (the patch's body frame), projected along the patch's
/// normal, lies on it (within [`ON_FACE`]).
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the geometry it computes (points, radii, coordinates as the formulas name them)"
)]
fn on_face(g: &Compiled, x: V3) -> bool {
    let rel = sub(x, g.p);
    let (u, v) = (dot(rel, g.e1), dot(rel, g.e2));
    match g.code {
        Code::Annulus => {
            let rho = norm([u, v, 0.0]);
            if rho < g.rin - ON_FACE || rho > g.rout + ON_FACE {
                return false;
            }
            if g.aspan >= FULL || rho <= ON_FACE {
                return true;
            }
            let a = v.atan2(u);
            let off = (a - g.a0).rem_euclid(TAU);
            // within the span, or within ON_FACE of either end along the arc
            off <= g.aspan || (TAU - off) * rho <= ON_FACE || (off - g.aspan) * rho <= ON_FACE
        }
        Code::Rect => {
            u >= g.u0 - ON_FACE && u <= g.u1 + ON_FACE && v >= g.v0 - ON_FACE && v <= g.v1 + ON_FACE
        }
        _ => false,
    }
}
