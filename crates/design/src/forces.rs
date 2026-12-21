//! The force laws in the `spring` class (rung AD.5, goal-v1.20.0's item 4):
//! a magnet that does not alone hold its part at rest (WARN), a bumper laid
//! compressed without `preload` (REFUSE).  The force laws are the spring's siblings,
//! each a force along the line between two points (`forces[]`), so
//! their findings join the spring's class, each in its own region, `force
//! <name>`, as a spring's sizes have theirs.
//!
//! **A magnet that cannot hold.**  At rest (the stroke's first pose: the
//! run's start, `crate::stroke`) the rest of the scene puts a generalized
//! force `Q` on the joints no drive gives: gravity on each body at its
//! centre of mass, each load at t = 0, each spring at its pose and its rest
//! length as the run lays it (no damper: nothing moves), each joint spring,
//! each cord at the tension the run lays it with (its pretension, exactly
//! the run's first instant; `pin_load`'s set, [`crate::pin_loads`]), and
//! every other force law (a magnet's pull, a bumper's push where it is laid
//! pressed, a damper nothing).  `Q_i` is that set's virtual work per unit of
//! coordinate i, and `G_i = dL/dq_i = u . d(x_b - x_a)/dq_i` the magnet's
//! line's (`u` its unit direction at rest), each a central difference of the
//! pose map over [`FD_STEP`] (so a chain's joints and a joint of more than
//! one coordinate read the same as a lone slide, and a gap under the step as
//! any other).  The
//! pull that keeps the gap from starting to open is
//!
//! ```text
//! P* = (G^T M^-1 Q) / (G^T M^-1 G)
//! ```
//!
//! (the line's acceleration `G^T M^-1 (Q - P G)` at zero), `M` the model's
//! generalized masses, one a coordinate (`Model::m`): exact off a chain and
//! for a lone coordinate, where `P* = Q_i / G_i`; for a chained coordinate
//! its own body's alone, as a stop's compliance reads it, an approximation
//! of the chain's coupled inertia.  WARN when the magnet's pull at its gap at
//! rest, `F(L)`, is under `P*` by more than [`MAGNET_HOLD_RTOL`] of itself:
//! the magnet alone does not hold the part there.  `P*` at or under zero
//! (the rest pushes the line shut, or moves it not at all) is no finding.
//! Stops, contacts, pins and slots, laws between joints and couplings need the solve's
//! multipliers and are left out, as `pin_load` leaves them: a seat that
//! holds the door shut takes the closing push, not the opening pull, so the
//! opening load the magnet faces is the one counted.  A bumper is counted at
//! its push as laid, a fixed load, though its push eases as soon as the gap
//! opens (a seat on the magnet's own points, laid at the balance).
//!
//! **What the WARN says** (rung AJ.6, GitHub #30, triage 0034).  Until
//! 1.23.0 it said the magnet "cannot hold at rest, and lets go at the run's
//! start": a prediction the rule cannot make, since a contact, a stop or a
//! seat it leaves out may carry what the magnet does not (#30's gate resting
//! on a face, scene 83's boom on its seat: each run holds).  It now says the
//! magnet alone does not hold the part, and names what is not counted: what
//! the stops, contacts, pins, slots, laws between joints (`laws[]`,
//! not the force laws) and couplings carry, and a bumper's push easing as
//! the gap opens.
//!
//! **A force law's point off its part** (rung AN.13, 2.0.0's item 5): a
//! NOTED row (`crate::Finding::note`), `force <name>: point_a` (or
//! `point_b`), for an end whose point lies outside its body's mesh by more
//! than the touch tolerance (the clearance class's: the scene's
//! `mesh_deflection`, else `crate::clearance::TOUCH_TOL`), with the
//! distance ([`point_off`]): the viewer draws a bumper's disc or a magnet's
//! mark there, floating in space beside the part.  The run is not wrong
//! (the force acts at the point as written), only the picture, so a note.
//! An end on the world, or on a body with no mesh, is not judged; a point
//! inside the mesh or on its surface is on the part.
//!
//! **A bumper laid compressed without `preload`.**  Judged by the run's own
//! lay (`Solver::new`, AD.4's `lay_forces`, its laid length's rounding
//! allowance included), so the check and a run refuse one bumper by one
//! rule: a bumper whose `rest_length` is longer than the length it is laid
//! at, beyond that rounding.  `involve run` refuses it at the lay (exit 65);
//! the design check names it before (AD.4's documented limit: `check` did
//! not), with the `preload` that lays it as stated.

use involve_geom::mesh::MeshQuery;
use involve_geom::num::{V3, dot, norm, rowmat, scale, sub};
use involve_geom::pose::Pose;
use involve_scene::tendons::BumperLay;
use involve_tendon::model::{PairForce, PairLaw};

use crate::pin_loads::newtons;
use crate::stroke::Stroke;
use crate::{Class, Finding, Findings, Level, at_mm, mm};

/// The central difference's step on a coordinate (m on a slide, rad on a
/// hinge) for `Q` and `G` (module doc): its truncation error is of order
/// `FD_STEP^2` times the pose map's third derivative (1e-12 of a lever's
/// length, a part's at most a metre), its rounding eps |x| / `FD_STEP`
/// (2e-10 of the place); both far under the margin a magnet is warned
/// across.  `G` differences the line's two ends, not its length, and
/// projects on the line's direction at rest, so a gap under the step (a
/// magnet laid touching) reads as any other (rung AD.5's attempt 2).
pub const FD_STEP: f64 = 1e-6;

/// The magnet WARN's relative tolerance (rung AJ.6, GitHub #30): a magnet
/// is warned only where the pull it needs, `P*`, is over its pull at its
/// gap, `F(L)`, by more than this share of `F(L)`.  Until 1.23.0 the
/// comparison was exact, so a seat laid at the balance was warned "1.3223 N
/// under 1.3223 N" (#30's `balance.iscene`, scene 83: `P*` over `F(L)` by
/// 7.5e-6 of it, a balance worked to the digits its maker wrote; scene 100,
/// written at full precision, by the sums' rounding).  Within 1e-4 the two
/// agree to the four significant figures the WARN prints, so a finding there
/// would read as a pull equal to its load; the check's own error is far
/// under it ([`FD_STEP`]'s rounding, 2e-10 of the place) and the fixtures'
/// 1 % margins far over it (`tests/design/force/`: `magnet_balance` at 1 +
/// this / 2, none, and `magnet_past_balance` at 1 + 2 this, WARN).
pub const MAGNET_HOLD_RTOL: f64 = 1e-4;

/// A force on a body at a point of its own frame (N, world).
struct PointForce {
    body: usize,
    local: V3,
    f: V3,
}

/// A world point of the pose `pose` in its body's own frame, `R^T (x - p)`.
fn local(pose: &Pose, x: V3) -> V3 {
    rowmat(sub(x, pose.p), &pose.r)
}

/// A force law's two ends in the world at `poses`.
fn ends(f: &PairForce, poses: &[Pose]) -> (V3, V3) {
    let xa = poses[f.a].point(f.pa);
    let xb = f.b.map_or(f.pb, |b| poses[b].point(f.pb));
    (xa, xb)
}

/// A force law's value at rest at the length `len` (N, the spring's sign: a
/// pull positive): a magnet's pull, a bumper's push where it is laid
/// pressed (its free length as the run lays it), a damper's nothing.
fn at_rest(law: &PairLaw, len: f64) -> f64 {
    match law {
        PairLaw::Magnet(m) => m.at(len).0,
        PairLaw::Damper { .. } => 0.0,
        PairLaw::Bumper { k, lay, .. } => {
            let l0 = match *lay {
                BumperLay::Preload(p) => len + p / k,
                BumperLay::RestLength(r) => r,
            };
            if len < l0 { k * (len - l0) } else { 0.0 }
        }
    }
}

/// The forces the rest of the scene puts on the bodies at rest, the force
/// law `skip` left out (module doc), each at its point.
fn rest_forces(st: &Stroke, skip: usize) -> Vec<PointForce> {
    let md = &st.model;
    let Some(rest) = st.poses.first() else {
        return Vec::new();
    };
    let poses = &rest.poses;
    let mut out = Vec::new();
    for b in &md.bodies {
        if b.mass != 0.0 {
            out.push(PointForce {
                body: b.i,
                local: b.com,
                f: scale(b.mass, md.g),
            });
        }
    }
    for ld in &md.loads {
        out.push(PointForce {
            body: ld.body,
            local: ld.point,
            f: ld.at(rest.t),
        });
    }
    // a pull P along the line from a's end to b's: +P dir on a's end, -P dir on b's
    let mut pair = |a: usize, pa: V3, b: Option<usize>, pb: V3, xa: V3, xb: V3, p: f64| {
        let d = sub(xb, xa);
        let len = norm(d);
        if len.is_nan() || len <= 0.0 || p == 0.0 {
            return;
        }
        let f = scale(p / len, d);
        out.push(PointForce {
            body: a,
            local: pa,
            f,
        });
        if let Some(b) = b {
            out.push(PointForce {
                body: b,
                local: pb,
                f: scale(-1.0, f),
            });
        }
    };
    let l0 = crate::laws::rest_lengths(st, poses);
    for (sp, l0) in md.springs.iter().zip(&l0) {
        let xa = poses[sp.a].point(sp.pa);
        let xb = sp.b.map_or(sp.pb, |b| poses[b].point(sp.pb));
        pair(
            sp.a,
            sp.pa,
            sp.b,
            sp.pb,
            xa,
            xb,
            sp.k * (norm(sub(xb, xa)) - l0),
        );
    }
    for (k, f) in md.forces.iter().enumerate() {
        if k == skip {
            continue;
        }
        let (xa, xb) = ends(f, poses);
        let p = at_rest(&f.law, norm(sub(xb, xa)));
        pair(f.a, f.pa, f.b, f.pb, xa, xb, p);
    }
    for (c, gc) in md.cables.iter().zip(&rest.geo) {
        for (j, p) in crate::pin_loads::lay_tensions(c, &gc.ell)
            .into_iter()
            .enumerate()
        {
            if p == 0.0 {
                continue;
            }
            for sp in gc.spans.iter().filter(|s| s.j == j) {
                let w = scale(p, gc.pull(sp));
                out.push(PointForce {
                    body: sp.body_a,
                    local: local(&poses[sp.body_a], sp.a),
                    f: w,
                });
                out.push(PointForce {
                    body: sp.body_b,
                    local: local(&poses[sp.body_b], sp.b),
                    f: scale(-1.0, w),
                });
            }
        }
    }
    out
}

/// The pull a magnet needs at rest to keep its gap from starting to open,
/// `P*` (N; module doc), and its gap there (m); None where its line moves
/// no joint the drives leave free.
fn needed(st: &Stroke, k: usize) -> Option<(f64, f64)> {
    let md = &st.model;
    let rest = st.poses.first()?;
    let f = &md.forces[k];
    // the line from a's end to b's, `d = x_b - x_a`
    let line = |poses: &[Pose]| {
        let (xa, xb) = ends(f, poses);
        sub(xb, xa)
    };
    let d0 = line(&rest.poses);
    let gap = norm(d0);
    // a gap of exactly zero has no line (the run's lay refuses it by name)
    if gap.is_nan() || gap <= 0.0 {
        return None;
    }
    // `G_i = dir . dd/dq_i`, `dir` the line's unit direction at rest (rung AD.5's attempt 2, its
    // verify's defect 1): the length's own central difference, (|d(q+h)| - |d(q-h)|) / 2h,
    // reads L / h, not 1, where the gap L is under the step h (a magnet laid touching, 1e-9 m:
    // a need 1000 times its load); the relative position's is smooth through any L > 0
    let dir = scale(1.0 / gap, d0);
    let forces = rest_forces(st, k);
    let (mut num, mut den) = (0.0, 0.0);
    for i in 0..md.nq() {
        let m = md.m.get(i).copied().unwrap_or(0.0);
        if st.prescribed.get(i).copied().unwrap_or(true) || m.is_nan() || m <= 0.0 {
            continue;
        }
        let at = |s: f64| {
            let mut q = rest.q.clone();
            q[i] += s * FD_STEP;
            md.tree.at(&q).poses
        };
        let (plus, minus) = (at(1.0), at(-1.0));
        let g_i = dot(dir, sub(line(&plus), line(&minus))) / (2.0 * FD_STEP);
        let mut q_i: f64 = forces
            .iter()
            .map(|pf| {
                let dx = sub(
                    plus[pf.body].point(pf.local),
                    minus[pf.body].point(pf.local),
                );
                dot(pf.f, dx) / (2.0 * FD_STEP)
            })
            .sum();
        for js in md.joint_springs.iter().filter(|j| j.dof == i) {
            q_i -= js.k * (rest.q[i] - js.q0);
        }
        num += g_i * q_i / m;
        den += g_i * g_i / m;
    }
    (den > 0.0).then(|| (num / den, gap))
}

/// The NOTED row's reason for a force law's end off its part (module doc;
/// rung AN.13): which end, its body and how far outside its mesh.
#[must_use]
pub fn point_off(end: &str, body: &str, d: f64) -> String {
    format!(
        "its {end} is outside every mesh of {body}, {} from it: the end is drawn floating off \
         the part",
        mm(d)
    )
}

/// The force laws' ends against their bodies' meshes (module doc; rung
/// AN.13): a NOTED row an end outside its body's mesh by more than `tol`.
pub fn points(st: &Stroke, meshes: &[Option<MeshQuery>], tol: f64, found: &mut Findings) {
    let md = &st.model;
    for f in &md.forces {
        for (end, body, p) in [("point_a", Some(f.a), f.pa), ("point_b", f.b, f.pb)] {
            let Some(b) = body else { continue };
            let Some(Some(mq)) = meshes.get(b) else {
                continue;
            };
            let near = mq.nearest(p, f64::INFINITY);
            if !near.sd.is_finite() || near.sd <= tol {
                continue;
            }
            let name = &md.bodies[b].name;
            found.add(
                Finding::new(
                    Level::Warn,
                    Class::Spring,
                    format!("force {}: {end}", f.name),
                    point_off(end, name, near.sd),
                )
                .body(name)
                .adjust(format!(
                    "put {end} on {name}'s mesh: its nearest point there is {}",
                    at_mm(near.cp)
                ))
                .note(),
            );
        }
    }
}

/// The force laws' findings (module doc): each magnet that alone does not
/// hold at rest a WARN, each bumper laid compressed without `preload` a
/// REFUSE.
pub fn check(st: &Stroke, found: &mut Findings) {
    let md = &st.model;
    for (k, f) in md.forces.iter().enumerate() {
        let PairLaw::Magnet(m) = &f.law else {
            continue;
        };
        let Some((need, gap)) = needed(st, k) else {
            continue;
        };
        let hold = m.at(gap).0;
        // within the relative tolerance, a balance (MAGNET_HOLD_RTOL's doc)
        if hold.is_nan() || need.is_nan() || hold * (1.0 + MAGNET_HOLD_RTOL) >= need {
            continue;
        }
        let scaled = match m {
            involve_tendon::model::Magnet::Closed { f0, .. } => {
                format!("its F0 at least {}", newtons(f0 * need / hold))
            }
            involve_tendon::model::Magnet::Table { .. } => {
                format!("its table's forces scaled by {:.4}", need / hold)
            }
        };
        found.add(
            Finding::new(
                Level::Warn,
                Class::Spring,
                format!("force {}", f.name),
                format!(
                    "magnet {} pulls {} at its gap {} at rest, under the {} along its line that \
                     the rest of the scene puts on it there (gravity, the loads at t = 0, the \
                     springs, the cords at their lay's tension and the other force laws, on the \
                     joints no drive gives): the magnet alone does not hold it there. Not \
                     counted: what the stops, contacts, pins, slots, laws between joints and \
                     couplings carry, nor a bumper's push easing as the gap opens (it is taken as laid); the run \
                     solves them all",
                    f.name,
                    newtons(hold),
                    mm(gap),
                    newtons(need),
                ),
            )
            .body(&md.bodies[f.a].name)
            .adjust(format!(
                "a magnet pulling at least {} at {} ({scaled}), a smaller gap, or less load \
                 opening it",
                newtons(need),
                mm(gap),
            ))
            .severity(need - hold),
        );
    }
    bumpers(st, found);
}

/// Each bumper laid compressed without `preload`, by the run's own lay
/// (module doc): a REFUSE naming it, with the lay's own words.
fn bumpers(st: &Stroke, found: &mut Findings) {
    let md = &st.model;
    let Some(rest) = st.poses.first() else {
        return;
    };
    for f in &md.forces {
        let PairLaw::Bumper {
            k: stiff,
            lay: BumperLay::RestLength(r),
            ..
        } = &f.law
        else {
            continue;
        };
        let (xa, xb) = ends(f, &rest.poses);
        let len = norm(sub(xb, xa));
        // laid at or past its rest length: nothing to ask the lay (the rounding allowance only
        // ever lets a shorter one build)
        if len.is_nan() || len >= *r {
            continue;
        }
        // the run's lay of this one law alone, so another law's refusal does not hide it
        let mut one = md.clone();
        one.forces = vec![f.clone()];
        let head = format!(
            "force law {}: a bumper laid compressed without preload",
            f.name
        );
        let Err(involve_tendon::Error::Scene(msg)) = involve_tendon::Solver::new(one) else {
            continue;
        };
        // since rung AK.10 the lay's refusal is in the reader's form, `forces[i](pad)
        // .rest_length: expected ...; found <these words>; adjust: ...`: the finding keeps the
        // words it had (its own adjustment follows), the part from the head to the adjustment
        let Some(at) = msg.find(&head) else {
            continue;
        };
        let msg = msg[at..]
            .split_once("; adjust: ")
            .map_or(&msg[at..], |(words, _)| words)
            .to_string();
        found.add(
            Finding::new(
                Level::Refuse,
                Class::Spring,
                format!("force {}", f.name),
                msg,
            )
            .body(&md.bodies[f.a].name)
            .adjust(format!(
                "lay it at its rest length {}, or give its push there as preload, k \
                     (rest_length - laid) = {}, in place of its rest_length",
                mm(*r),
                newtons(stiff * (r - len)),
            ))
            .severity(r - len),
        );
    }
}

#[cfg(test)]
mod tests {
    use crate::stroke::Stroke;

    /// GitHub #31's item 22 (rung AJ.13): a magnet whose line lies square
    /// to every motion the drives leave free (G = dL/dq zero at the lay) has
    /// no pull to compare with its need, so `needed` reads none and the
    /// class says nothing, neither a WARN nor a note, though nothing holds
    /// the joint (model.md's design check states it).  `force/magnet_weak`
    /// (the door on its x slide under 1.01 times the catch's pull) warns;
    /// the same door with the catch's Frame end moved from x to y, the line
    /// across the slide, is not judged at all.
    #[test]
    fn a_magnet_square_to_its_joints_motion_is_not_judged() {
        let text = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../tests/design/force/magnet_weak/scene.json"),
        )
        .unwrap();
        let judged = |text: &str| {
            let sc = involve_scene::Scene::parse(text, None).unwrap();
            let st = Stroke::new(&sc).unwrap().unwrap();
            let mut found = crate::Findings::default();
            super::check(&st, &mut found);
            (super::needed(&st, 0), found.list().len())
        };
        let along = judged(&text);
        // the catch's `point_b` as rung AN.6 wrote it, `forces` a top-level section
        let square = text.replace(
            "\"point_b\": [\n    -0.001,\n    0,\n    0\n   ]",
            "\"point_b\": [\n    0,\n    -0.001,\n    0\n   ]",
        );
        assert_ne!(square, text, "the catch's end moved");
        let across = judged(&square);
        println!(
            "along the slide: need and gap {:?}, {} finding(s); square to it: {:?}, {}",
            along.0, along.1, across.0, across.1
        );
        assert!(along.0.is_some() && along.1 == 1, "{along:?}");
        assert_eq!(across, (None, 0));
    }
}
