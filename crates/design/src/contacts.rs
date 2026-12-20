//! `stop`, extended to the contacts (rung Y.6, goal-v1.15.0's item 4; Y.0's
//! section 10): each contact's gap at rest and along the stroke, whether
//! any joint closes it, whether its patches meet where it closes, and
//! whether a line contact's one point stands for its line under the joints
//! that move it.
//!
//! [`crate::stops`] is the template, rule for rule, with a contact's own gap
//! in place of the stop's: the pair's closed form (`involve_geom::contact::gap`,
//! the solver's), found at each pose, its rate per coordinate its Danskin
//! row (both found points' velocities along its normal, through a chain's
//! columns as the solver takes them).  The findings are the `stop` class's,
//! each region `contact <name>` and its body the contact's `body_a` (the
//! convex patch's, the stop's `body_b` peer: the point's), so the classes'
//! list does not grow.
//!
//! - REFUSE past at rest: the gap under `-STOP_PAST`, the pair not open by
//!   its behind flag (Y.0 5.0, rule 3: a core beyond the face's extent more
//!   than `STOP_PAST` behind its plane starts flagged, and its column never
//!   reads past).
//! - WARN cannot close: no coordinate moves the gap.
//! - REFUSE the drives move it past, WARN the stroke never closes it: both
//!   bodies fixed or prescribed, as a stop's (a free body may be brought to
//!   its contact by the dynamics, which the check does not solve).
//! - REFUSE the patches do not meet where the gap closes: at the pose where
//!   it closes (for a pair whose bodies are both fixed or prescribed, each
//!   its own joint, or whose closer is a drive's coordinate, the first pose
//!   along the stroke where the gap is within `STOP_PAST`, the run's behind
//!   flag carried along it, rung AJ.5 and GitHub #28's dog clutch; else, or
//!   where the stroke never closes it, the lay's linear closing, a slide's
//!   travel by the gap over its rate, or rest where the gap is within
//!   `STOP_PAST`), the found point inside the face's
//!   extent (`Gap::inside`; a bore's: the two axial ranges overlap) and a's
//!   patch facing b there ([`facing`]: an arc or a tube range that leaves
//!   the direction toward b off the patch bears with its patch's edge,
//!   which is no pair of the four).
//! - WARN a line contact's middle point is not exact (Y.0 5.2's documented
//!   limit): at that pose, a cylinder whose axis lies in the face's plane
//!   or a rim square to it touches along a line (a circle), and the model
//!   bears it at one point of it; a joint that turns a against b about an
//!   axis that tilts the line puts the bearing elsewhere than that point,
//!   so the moment the one point gives about it is not the parts'.  A pin
//!   in a bore is never warned: the model refuses a pin its joints would
//!   tilt (rung Y.3).

use std::collections::BTreeMap;
use std::f64::consts::TAU;

use involve_geom::consts::STOP_PAST;
use involve_geom::contact::{Convex, Gap, LINE, Surface, gap as pair_gap};
use involve_geom::num::{V3, cross, dot, norm, scale, sub};
use involve_geom::pose::{Joint, Pose};
use involve_scene::{Kind, Scene};
use involve_tendon::model::{Contact, Model};

use crate::fallback::{self, Reach};
use crate::stops::RATE_NONE;
use crate::stroke::{PoseRoutes, Stroke, chain_turn, lerp, substeps};
use crate::{Class, Finding, Findings, Level, mm};

/// An angle (rad) within which the direction toward b counts as on a's
/// patch's range ([`facing`]): a scene's seven digits of an angle near a
/// radian, so a range drawn to end exactly where its patch faces the
/// surface is met.
pub const FACING: f64 = 1e-6;

/// The angle (rad) within which two contacts' normals, or two faces', are
/// one direction to the rules on several contacts ([`several`], rung AJ.7):
/// [`FACING`], a scene's seven digits of an angle near a radian, so two
/// faces a maker meant coplanar and wrote with rounded digits (GitHub
/// #29's probe: a 4.5e-9 rad tilt at rest) are coplanar here, and the
/// triage's workaround (the second face tilted 1e-4 rad, so the two planes
/// cross inside both faces) is clear of it by two orders.
pub const COPLANAR_ANGLE: f64 = FACING;

/// The offset (m) within which two planes are one to the rules on several
/// contacts ([`several`], rung AJ.7): `STOP_PAST`, the gap the run takes
/// before it calls a contact past, so a step between two faces under it is
/// one the run cannot tell from flush (GitHub #25's plate 3.955e-10 m below
/// its shelf, #29's at 0); a micrometre is also under what a printed part
/// holds.
pub const COPLANAR_OFFSET: f64 = STOP_PAST;

/// The directions the normal rows of contacts on one plane between two
/// bodies hold (rung AJ.7, GitHub #23): the plane's normal force and its
/// moments about two lines in it.  A contact past these is a row the others
/// already fix: warned at `COPLANAR_ROWS + 1` (four pads), and three run
/// (the triage's workaround).
pub const COPLANAR_ROWS: usize = 3;

/// The contact's gap at a pose: its two patches carried by their bodies'
/// poses, the pair's closed form.  `None` for a pair not of the four,
/// which the reader refuses.
#[must_use]
pub fn gap_at(c: &Contact, poses: &[Pose]) -> Option<Gap> {
    pair_gap(&c.pa.at(&poses[c.a]), &c.pb.at(&poses[c.b]))
}

/// Whether angle `th` lies in the range `[a0, a0 + da]` (mod a turn), within
/// [`FACING`] of either end; a range of a turn or more holds every angle.
fn in_range(th: f64, a0: f64, da: f64) -> bool {
    if da >= TAU {
        return true;
    }
    let t = (th - a0).rem_euclid(TAU);
    t <= da + FACING || TAU - t <= FACING
}

/// Whether a's patch (in the world) faces the surface at its found point:
/// the direction `-nu` (from a toward b) is among the directions its patch
/// bears with.  A point bears every way.  A cylinder: `-nu`'s part across
/// its axis within its arc (an axis along nu, an end on the face, holds).
/// A torus: that part within its arc, and `-nu` within its tube's range
/// round the rim, from the outward radial toward its axis.  Off it, the
/// pair's closed form clamps to the range's end, and the patch's edge
/// bears: a corner, not the pair the scene declares.
#[must_use]
pub fn facing(a: &Convex, nu: V3) -> bool {
    let d = scale(-1.0, nu);
    match *a {
        Convex::Point { .. } => true,
        Convex::Cylinder { k, arc, .. } => {
            let dp = sub(d, scale(dot(d, k), k));
            norm(dp) <= LINE || in_range(dot(dp, arc.e2).atan2(dot(dp, arc.e1)), arc.a0, arc.da)
        }
        Convex::Torus { k, arc, b0, db, .. } => {
            let dp = sub(d, scale(dot(d, k), k));
            if norm(dp) <= LINE {
                // square to the face: the rim's every point faces it, the tube's toward -k
                return in_range(dot(d, k).atan2(0.0), b0, db);
            }
            let th = dot(dp, arc.e2).atan2(dot(dp, arc.e1));
            let er = scale(1.0 / norm(dp), dp);
            in_range(th, arc.a0, arc.da) && in_range(dot(d, k).atan2(dot(d, er)), b0, db)
        }
    }
}

/// How a pair touching along more than a point does (a line contact,
/// Y.0 5.2 and 5.4), and so what tilts it.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Line {
    /// A cylinder whose axis lies in the face's plane: a line, tilted by a
    /// turn about `k x nu` (the axis the line would turn about to bring
    /// one end down).
    Along(V3),
    /// A rim square to the face: a circle, tilted by a turn about any axis
    /// across nu.
    Circle,
}

/// Whether the pair at `gp` touches along a line or a circle (inside the
/// face's extent), and which; `None` where it touches at a point.
fn line_of(a: &Convex, gp: &Gap) -> Option<Line> {
    if !gp.inside {
        return None;
    }
    match *a {
        Convex::Cylinder { k, .. } if dot(gp.nu, k).abs() <= LINE => {
            Some(Line::Along(cross(k, gp.nu)))
        }
        Convex::Torus { k, .. } if norm(sub(gp.nu, scale(dot(gp.nu, k), k))) <= LINE => {
            Some(Line::Circle)
        }
        _ => None,
    }
}

/// The first coordinate that turns a against b so as to tilt a line
/// contact: its relative spin (a's less b's, per unit rate) along the
/// cylinder's tilt axis, or across nu for a rim, above [`RATE_NONE`].
fn tilting(md: &Model, c: &Contact, q: &[f64], gp: &Gap, line: Line) -> Option<usize> {
    let joints = md.tree.at(q);
    let kin = md.tree.kin(&joints);
    (0..md.nq()).find(|&i| {
        let mut e = vec![0.0; md.nq()];
        e[i] = 1.0;
        let w = sub(kin.omega(c.a, &e), kin.omega(c.b, &e));
        let tilt = match line {
            Line::Along(ax) => dot(w, ax).abs(),
            Line::Circle => norm(cross(w, gp.nu)),
        };
        tilt > RATE_NONE
    })
}

/// The gap's rate per coordinate at `poses` (q its coordinates): the
/// pair's Danskin row, a's found point's velocity less b's along nu.
pub(crate) fn rates(md: &Model, c: &Contact, q: &[f64], gp: &Gap) -> Vec<f64> {
    let mut rate = vec![0.0; md.nq()];
    let joints = md.tree.at(q);
    let kin = md.tree.kin(&joints);
    kin.each_col(c.a, gp.pa, &mut |i, col| rate[i] += dot(gp.nu, col));
    kin.each_col(c.b, gp.pb, &mut |i, col| rate[i] -= dot(gp.nu, col));
    rate
}

/// The first pose along the stroke where the contact's gap comes within
/// `STOP_PAST` (rung AJ.5, GitHub #28), as `(Some(t), q)`.
///
/// The contact is walked in the stroke's own sub-steps between two poses
/// (`stroke::substeps` of `stroke::chain_turn`, the coordinates lerped, as
/// the routes are laid), so no body turns more than `HINGE_SUBSTEP` between
/// two samples: the stroke's poses are a sixteenth of the run apart, and a
/// dog turning faster than the face's extent's window at its lug's radius
/// in a sixteenth (the fixture's ±0.72 rad, the verifier's probe at attempt
/// 2: 11 rad/s over 3 s) steps from in front of the face to beyond its
/// extent with no pose past between.
///
/// A sample within `STOP_PAST` is the pose.  Else, from the last open
/// sample (its flag unset) to the next on the far side (past by more than
/// `STOP_PAST`, or its core beyond the extent more than `STOP_PAST` behind
/// the plane, where the run sets its flag), the pose between them where the
/// gap reaches `STOP_PAST` is found by halving on that side: a dog turning
/// at 6 rad/s passes through its lug by 0.19 mm between two stroke poses
/// (the minimal's, 0.675 s to 0.75 s), and a face that sweeps past and out
/// of its extent in one interval leaves the lug behind its plane.
///
/// The run's behind flag (Y.0 5.0, rule 3; the solver sets it where the core
/// lies beyond the face's extent more than `STOP_PAST` behind its plane, keeps
/// it while the core is more than that behind the plane or the gap past by
/// more, and holds the pair open where it is set and the core inside the
/// extent or the gap past) is carried sample to sample from rest: a sample
/// it holds open neither closes the pair nor starts a halving.  A halving
/// that ends with no pose within `STOP_PAST` (the halvings stop at
/// `f64::MANTISSA_DIGITS`, where the step along the segment is under an ulp
/// of its unit length) found a jump, not a closing: between the near side
/// and the far the closed form jumps only where the core crosses the plane
/// beyond the extent (rule 2's unsigned distance, open on both sides),
/// which is where the run sets the flag, so the walk sets it and goes on
/// (the verifier's probe at attempt 1: a lug carried into the extent behind
/// the face, judged 6.4 mm past, where the run never meets the pair).
///
/// `None` where the gap is never within `STOP_PAST` at or after the first
/// pose, or a sample is past with no open sample before it (rest already
/// past, which the past-at-rest rule refuses on its own).  A gap that comes
/// within and goes out again between two open samples is not seen; a
/// sub-step turns no body more than `HINGE_SUBSTEP`.  A loop's coordinates
/// (rung W.5) between two poses are lerped too, not closed.
fn stroke_close(md: &Model, c: &Contact, s: &Stroke) -> Option<(Option<f64>, Vec<f64>)> {
    let mut behind = false;
    // the last open sample, its flag unset: (t, q)
    let mut last: Option<(f64, Vec<f64>)> = None;
    let mut prev: Option<&PoseRoutes> = None;
    for pose in &s.poses {
        let count = prev.map_or(1, |from| substeps(chain_turn(md, &from.q, &pose.q)));
        for step in 1..=count {
            let (t, q, gp) = match prev {
                Some(from) if step < count => {
                    let q: Vec<f64> = from
                        .q
                        .iter()
                        .zip(&pose.q)
                        .map(|(&x0, &x1)| lerp(x0, x1, step, count))
                        .collect();
                    let gp = gap_at(c, &md.tree.at(&q).poses)?;
                    (lerp(from.t, pose.t, step, count), q, gp)
                }
                _ => (pose.t, pose.q.clone(), gap_at(c, &pose.poses)?),
            };
            if far(&gp)
                && let Some(open) = last.take()
            {
                match halve(md, c, open, (t, &q))? {
                    Halved::Close(tc, qc) => return Some((Some(tc), qc)),
                    // the core across the plane beyond the extent: the run's flag
                    Halved::Jump => behind = true,
                }
            }
            // the solver's rule (solver.rs's commit): set beyond the extent and behind the
            // plane, kept while behind the plane or past; at rest the first clause alone
            behind = (!gp.inside && gp.h < -STOP_PAST)
                || (behind && (gp.h < -STOP_PAST || gp.g < -STOP_PAST));
            if behind && (gp.inside || gp.g < -STOP_PAST) {
                // held open by the flag (the solver's `F and (S or inside)`)
                last = None;
                continue;
            }
            if gp.g.abs() <= STOP_PAST {
                return Some((Some(t), q));
            }
            if gp.g < -STOP_PAST {
                // past with no open sample before it (rest, or after a stretch the flag held)
                return None;
            }
            last = (!behind).then_some((t, q));
        }
        prev = Some(pose);
    }
    None
}

/// The far side of a contact's closing for [`stroke_close`]: past by more
/// than `STOP_PAST`, or the core beyond the face's extent more than
/// `STOP_PAST` behind its plane (where the run sets its behind flag).
fn far(gp: &Gap) -> bool {
    gp.g < -STOP_PAST || (!gp.inside && gp.h < -STOP_PAST)
}

/// What [`halve`] found between an open sample and a far one.
enum Halved {
    /// The pose where the gap is within `STOP_PAST`: its time and coordinates.
    Close(f64, Vec<f64>),
    /// No such pose: a jump, the core across the plane beyond the extent.
    Jump,
}

/// Between an open sample `open` and a far one `to` (each `(t, q)`), the
/// pose on the lerp of their coordinates where the gap is within
/// `STOP_PAST`, found by halving on [`far`]; `None` for a pair not of the
/// four.
fn halve(md: &Model, c: &Contact, open: (f64, Vec<f64>), to: (f64, &[f64])) -> Option<Halved> {
    let (t0, q0) = open;
    let at = |u: f64| -> Vec<f64> {
        q0.iter()
            .zip(to.1)
            .map(|(x0, x1)| x0 + u * (x1 - x0))
            .collect()
    };
    // [0, 1] along q0 -> to's q, the open end lo, the far end hi
    let (mut lo, mut hi) = (0.0_f64, 1.0_f64);
    for _ in 0..f64::MANTISSA_DIGITS {
        let mid = 0.5 * (lo + hi);
        let q = at(mid);
        let gm = gap_at(c, &md.tree.at(&q).poses)?;
        if gm.g.abs() <= STOP_PAST {
            return Some(Halved::Close(t0 + mid * (to.0 - t0), q));
        }
        if far(&gm) {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    Some(Halved::Jump)
}

/// The `stop` class's rules on each contact over the stroke (the module
/// docs).
#[expect(
    clippy::too_many_lines,
    reason = "one contact's rules in the order the stop's scope states them"
)]
pub fn check(scene: &Scene, s: &Stroke, found: &mut Findings) {
    let md = &s.model;
    let Some(rest) = s.poses.first() else { return };
    for (k, c) in md.contacts.iter().enumerate() {
        let Some(sc) = scene.scenario.contacts.get(k) else {
            continue;
        };
        let Some(g0) = gap_at(c, &rest.poses) else {
            continue;
        };
        let region = format!("contact {}", c.name);
        let (body_a, body_b) = (md.bodies[c.a].name.as_str(), md.bodies[c.b].name.as_str());
        let mk = |level, reason: String| {
            Finding::new(level, Class::Stop, region.clone(), reason).body(body_a)
        };
        // open by its behind flag at the start (Y.0 5.0, rule 3): never past
        let flagged = !g0.inside && g0.h < -STOP_PAST;
        let rate = rates(md, c, &rest.q, &g0);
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
            let dq = -g0.g / rate[i];
            let (v, unit) = if b.is_slide() {
                (dq * 1e3, "mm")
            } else {
                (dq.to_degrees(), "deg")
            };
            format!("move {} {v:+.3} {unit} along its joint to seat it", b.name)
        });
        if g0.g < -STOP_PAST && !flagged {
            let mut f = mk(
                Level::Refuse,
                format!(
                    "past at rest: the gap is {} (the run would start with contact_past)",
                    mm(g0.g)
                ),
            )
            .severity(-g0.g);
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
                        "the gap ({}) cannot close: no joint moves {body_a}.{} toward \
                         {body_b}.{}",
                        mm(g0.g),
                        sc.guide_a,
                        sc.guide_b
                    ),
                )
                .adjust(
                    "give one of its bodies a joint that moves the patches together, or remove \
                     the contact"
                        .into(),
                ),
            );
        }
        // both bodies prescribed or fixed: the stroke alone moves the gap
        let fixed_or_driven = |bi: usize| md.bodies[bi].dof().is_none_or(|i| s.prescribed[i]);
        let moving = md.bodies[c.a].dof().is_some() || md.bodies[c.b].dof().is_some();
        if moving && closer.is_some() && fixed_or_driven(c.a) && fixed_or_driven(c.b) {
            let (mut worst, mut t_worst) = (f64::INFINITY, 0.0);
            for p in &s.poses {
                if let Some(gp) = gap_at(c, &p.poses)
                    && gp.g < worst
                {
                    worst = gp.g;
                    t_worst = p.t;
                }
            }
            if worst < -STOP_PAST && g0.g >= -STOP_PAST {
                found.add(
                    mk(
                        Level::Refuse,
                        format!(
                            "the drives move it past: the gap reaches {} (the prescribed motion \
                             runs through the contact)",
                            mm(worst)
                        ),
                    )
                    .at(t_worst)
                    .adjust("end the drive's table before the contact, or move a patch".into())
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
        // do the patches meet where the gap closes?  A pair whose bodies are both fixed or
        // prescribed (each its own joint, as the rule above reads them), or one its closer a
        // drive's coordinate, is judged where the stroke closes it (rung AJ.5, GitHub #28: a dog
        // the Shifter's table carries in from beside its face was judged at the lay's linear
        // closing, the lug still beside it; its Output a free hinge, its closer the Shifter): the
        // stroke moves a drive's coordinate and holds a free one, so for both kinds the drives
        // bring the patches together.  A pair a free coordinate closes, its bodies not both
        // fixed or prescribed, or one the stroke never closes, where the lay's linear closing
        // puts it, as before
        let both_driven = fixed_or_driven(c.a) && fixed_or_driven(c.b);
        let on_stroke = closer
            .filter(|&i| both_driven || s.prescribed[i])
            .and_then(|_| stroke_close(md, c, s));
        let q_close = match (on_stroke, closer) {
            (Some(tq), _) => Some(tq),
            (None, Some(i)) if md.tree.frames()[md.dofs[i]].joint == Joint::Slide => {
                let mut q = rest.q.clone();
                q[i] += -g0.g / rate[i];
                Some((None, q))
            }
            _ if g0.g.abs() <= STOP_PAST => Some((None, rest.q.clone())),
            _ => None,
        };
        let Some((t_close, q)) = q_close else {
            continue;
        };
        let mk = |level, reason: String| {
            let f = mk(level, reason);
            match t_close {
                Some(t) => f.at(t),
                None => f,
            }
        };
        let poses = md.tree.at(&q).poses;
        let Some(gc) = gap_at(c, &poses) else {
            continue;
        };
        let a_world = c.pa.at(&poses[c.a]);
        let (patch, surface) = (
            format!("{body_a}.{}", sc.guide_a),
            format!("{body_b}.{}", sc.guide_b),
        );
        let miss = if !gc.inside {
            Some(if matches!(c.pb, Surface::Bore { .. }) {
                format!("{patch} lies outside {surface}'s length along its axis")
            } else {
                format!("the point {patch} would bear at lies beyond {surface}'s extent")
            })
        } else if !facing(&a_world, gc.nu) {
            Some(format!(
                "{patch} does not face {surface} there: the side it would bear with is off \
                 its range, so an edge of the patch bears"
            ))
        } else {
            None
        };
        if let Some(why) = miss {
            found.add(
                mk(
                    Level::Refuse,
                    format!(
                        "the patches do not meet where the gap closes: {why} (the model would \
                         hold a joint the parts do not)"
                    ),
                )
                .adjust("move or widen a patch so that the two meet across the gap".into())
                .severity(1.0),
            );
            continue;
        }
        if let Some(line) = line_of(&a_world, &gc)
            && let Some(i) = tilting(md, c, &q, &gc, line)
        {
            let shape = if matches!(line, Line::Along(_)) {
                "a line, borne at its middle"
            } else {
                "a circle, borne at one point of it"
            };
            found.add(
                mk(
                    Level::Warn,
                    format!(
                        "a line contact not exact: {patch} touches {surface} along {shape}, and \
                     {}'s joint tilts it, so the moment the one point gives about that tilt is \
                     not the parts' (Y.0's documented limit)",
                        md.bodies[md.dofs[i]].name
                    ),
                )
                .adjust(
                    "keep the line's tilt out of the joints, or give the contact two point \
                 contacts at the line's ends"
                        .into(),
                ),
            );
        }
    }
}

/// The angle between two unit directions (rad, in [0, pi]), from both
/// its sine and its cosine, so two nearly parallel ones read to an ulp.
fn angle(a: V3, b: V3) -> f64 {
    norm(cross(a, b)).atan2(dot(a, b))
}

/// A face's plane in the world, its point and unit normal; None for a bore.
fn plane(sf: &Surface) -> Option<(V3, V3)> {
    match *sf {
        Surface::Rect { o, n, .. } | Surface::Annulus { o, n, .. } => Some((o, n)),
        Surface::Bore { .. } => None,
    }
}

/// A count as a finding's severity (a handful of contacts: exact in an f64).
fn count(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

/// A face contact at the lay for the coplanar rule: its index, its normal
/// (from the lower-numbered body's side), its found point on the surface
/// and its gap.
type OnPlane = (usize, V3, V3, f64);

/// Whether body `b` moves: a coordinate on its chain (its own joint or a
/// parent's).
fn moves(md: &Model, b: usize) -> bool {
    md.tree
        .chain(b)
        .iter()
        .any(|&x| md.bodies[x].dof().is_some())
}

/// The rules on several contacts at once, at the lay (rung AJ.7, 1.23.1's
/// item 7: the WARNs before goal-v1.24.0's fallback), each a configuration
/// the triage of 2026-12-12 found the rigid step cannot settle, each in the
/// `stop` class (the contacts' class) with its own region, so it never
/// meets a single contact's finding:
///
/// - `contacts <names>: friction faces` (GitHub #21): a free body seated at
///   the lay (its gap within `STOP_PAST`) on two or more faces (guides) of
///   one part that moves, each with friction: as the part moves the faces
///   trade the body's load and each face's friction sticks or slips on its
///   own rows, and the states can flip from one Newton iterate to the next.
///   Faces, not contacts: four pads on one deck are one face (the
///   coplanar rule's case).
/// - `contacts <names>: coplanar` (GitHub #23): more than [`COPLANAR_ROWS`]
///   face contacts between the same two bodies whose normals are within
///   [`COPLANAR_ANGLE`], whose found points on the surface lie within
///   [`COPLANAR_OFFSET`] of one plane and whose gaps are within it of each
///   other: the fourth normal row is one the others fix, the split among
///   them is the least-norm step's, and a pad's share through zero flips
///   its branch (mu 0 stops too).  Since 1.24.0 (rung AI.8) the step solves
///   contacts on one body pair whose normals are parallel and whose faces
///   are coplanar as one patch (`involve_tendon::solver::patch::one_patch`,
///   the step's own predicate), and #23's tote runs: a set it takes as one
///   patch is not warned, and the rule warns only of a set the patch's
///   tighter tolerances leave apart (normals within [`COPLANAR_ANGLE`] but
///   not within the patch's, pads off one plane of their body by more than
///   `GAP_HOLD`, or contacts written each way round between the two bodies).
/// - `contacts <a>|<b>: handover` (GitHub #29, #25's faces side; `handover`): one patch
///   (`body_a` and `guide_a`) in contact with two different faces whose normals are within
///   [`COPLANAR_ANGLE`] and whose planes are within [`COPLANAR_OFFSET`], their rectangles
///   parted in the plane at the lay by more than `STOP_PAST` (`border_gap`): where the patch
///   passes from one to the other it rounds the leaving face's corner toward a face not yet
///   under it, and the step may not converge there.  Until rung AM.12 the rule judged the
///   planes alone and warned of every handover the step did not take (on two bodies that
///   move apart, #25's plate on its hinged trap); since AM.12 the step takes a handover on any
///   pair where the faces meet or overlap (`involve_tendon::solver::patch::handed_over`, whose
///   tolerances are the rule's, `the_coplanar_tolerances_are_the_steps_handover_tolerances`),
///   so a WARN there predicts a stop the step no longer makes (the owner's rule since AI.6),
///   and the rule is left for faces parted by more than the drawn mechanism resolves (AM.12's
///   attempt 1's verifier: #25's faces with a 0.5 mm gap still stop).
///
/// None judges whether the configuration comes to pass in the run (the
/// part moving enough, the patch reaching the border): each WARN says so.
#[expect(
    clippy::too_many_lines,
    reason = "two rules over the same contacts at the lay, in the order the module doc states them"
)]
pub fn several(scene: &Scene, s: &Stroke, found: &mut Findings) {
    let md = &s.model;
    let Some(rest) = s.poses.first() else { return };
    let n = md.contacts.len().min(scene.scenario.contacts.len());
    let gaps: Vec<Option<Gap>> = md.contacts[..n]
        .iter()
        .map(|c| gap_at(c, &rest.poses))
        .collect();
    let guides = |k: usize| {
        let sc = &scene.scenario.contacts[k];
        (sc.guide_a.as_str(), sc.guide_b.as_str())
    };
    let names = |ks: &[usize]| {
        ks.iter()
            .map(|&k| md.contacts[k].name.as_str())
            .collect::<Vec<_>>()
            .join("|")
    };
    let body = |b: usize| md.bodies[b].name.as_str();

    // friction faces (#21): by free body, then by the part its faces are on
    for f in (0..md.bodies.len()).filter(|&b| md.bodies[b].kind == Kind::Free) {
        let mut by_part: BTreeMap<usize, Vec<(usize, &str)>> = BTreeMap::new();
        for (k, c) in md.contacts[..n].iter().enumerate() {
            let (ga, gb) = guides(k);
            let (part, face) = if c.a == f {
                (c.b, gb)
            } else if c.b == f {
                (c.a, ga)
            } else {
                continue;
            };
            let seated = gaps[k].as_ref().is_some_and(|g| g.g.abs() <= STOP_PAST);
            if part != f && c.mu > 0.0 && seated && moves(md, part) {
                by_part.entry(part).or_default().push((k, face));
            }
        }
        for (part, list) in by_part {
            let mut faces: Vec<&str> = list.iter().map(|x| x.1).collect();
            faces.sort_unstable();
            faces.dedup();
            if faces.len() < 2 {
                continue;
            }
            let ks: Vec<usize> = list.iter().map(|x| x.0).collect();
            let on = list
                .iter()
                .map(|&(k, face)| format!("{}.{face} (mu {})", body(part), md.contacts[k].mu))
                .collect::<Vec<_>>()
                .join(", ");
            found.add(
                Finding::new(
                    Level::Warn,
                    Class::Stop,
                    format!("contacts {}: friction faces", names(&ks)),
                    format!(
                        "a free body on {} friction faces of a moving part: {} is seated at the \
                         lay on {on}, and {} moves on its joint; as it moves the faces trade \
                         the load and each face's friction sticks or slips on its own rows, \
                         which the rigid step may not settle (GitHub #21). Not judged: whether \
                         the part moves enough to trade it. {}",
                        faces.len(),
                        body(f),
                        body(part),
                        fallback::words(Reach::Friction, md.strict)
                    ),
                )
                .body(body(f))
                .adjust(format!(
                    "friction on one of the faces alone (mu 0 on the others: #21's wall at mu \
                     0 ran), or {} held by one face and a joint",
                    body(f)
                ))
                .severity(count(faces.len())),
            );
        }
    }

    // coplanar (#23): by the pair of bodies, unordered, each contact's normal taken from the
    // lower-numbered body's side
    let mut by_pair: BTreeMap<(usize, usize), Vec<OnPlane>> = BTreeMap::new();
    for (k, c) in md.contacts[..n].iter().enumerate() {
        let Some(gp) = &gaps[k] else { continue };
        if plane(&c.pb).is_none() {
            continue;
        }
        let (key, nu) = if c.a < c.b {
            ((c.a, c.b), gp.nu)
        } else {
            ((c.b, c.a), scale(-1.0, gp.nu))
        };
        by_pair.entry(key).or_default().push((k, nu, gp.pb, gp.g));
    }
    for ((lo, hi), list) in &by_pair {
        if list.len() <= COPLANAR_ROWS {
            continue;
        }
        // the largest set on one contact's plane
        let best = list
            .iter()
            .map(|&(_, n0, p0, g0)| {
                list.iter()
                    .filter(|&&(_, nj, pj, gj)| {
                        angle(n0, nj) <= COPLANAR_ANGLE
                            && dot(n0, sub(pj, p0)).abs() <= COPLANAR_OFFSET
                            && (gj - g0).abs() <= COPLANAR_OFFSET
                    })
                    .map(|x| x.0)
                    .collect::<Vec<usize>>()
            })
            .max_by_key(Vec::len)
            .unwrap_or_default();
        if best.len() <= COPLANAR_ROWS {
            continue;
        }
        // a set the step solves as one patch (rung AI.8): not a configuration it cannot settle
        let all: Option<Vec<Gap>> = gaps.iter().copied().collect();
        if all.is_some_and(|g| involve_tendon::solver::patch::one_patch(md, &best, &g)) {
            continue;
        }
        found.add(
            Finding::new(
                Level::Warn,
                Class::Stop,
                format!("contacts {}: coplanar", names(&best)),
                format!(
                    "{} contacts on one plane between {} and {} (their normals within {COPLANAR_ANGLE:e} rad \
                     and their points within {COPLANAR_OFFSET:e} m of one plane at the lay): \
                     the plane's contacts hold {COPLANAR_ROWS} directions, its normal force and \
                     two moments, so the rows past them are fixed by the others, the split \
                     among them is the step's least-norm one, and a contact whose share passes \
                     through zero can stop the step (GitHub #23, with mu 0 too). Not judged: \
                     whether the shares pass through zero. {}",
                    best.len(),
                    body(*lo),
                    body(*hi),
                    fallback::words(Reach::Normal, md.strict)
                ),
            )
            .body(body(md.contacts[best[0]].a))
            .adjust(format!(
                "bear it on {COPLANAR_ROWS} of them (#23's three pads ran), or one patch"
            ))
            .severity(count(best.len())),
        );
    }
    handover(scene, s, found);
}

/// The handover's rule of [`several`] (GitHub #29, #25's faces; narrowed at rung AM.12): one
/// patch on two coplanar faces whose rectangles are parted in their plane at the lay by more
/// than `STOP_PAST`, pairwise.  Faces that meet or overlap to within `STOP_PAST` the step
/// hands the patch between on any body pair since AM.12 (`docs/model.md`, "A handover between
/// faces"), and are not warned; past it the patch rounds the leaving face's corner toward a
/// face not yet under it, which stopped #29's case scene from a gap of 7 micrometres (AM.12's
/// record: 6 ran, at the can's 0.125 m/s), so the line is the resolution, the WARN's "may".
/// An annulus face is not judged (no border pair to measure), nor where along the border the
/// patch crosses: the least distance between the rectangles is the narrowest gap it can meet.
fn handover(scene: &Scene, s: &Stroke, found: &mut Findings) {
    let md = &s.model;
    let Some(rest) = s.poses.first() else { return };
    let n = md.contacts.len().min(scene.scenario.contacts.len());
    let guides = |k: usize| {
        let sc = &scene.scenario.contacts[k];
        (sc.guide_a.as_str(), sc.guide_b.as_str())
    };
    let body = |b: usize| md.bodies[b].name.as_str();
    for i in 0..n {
        for j in i + 1..n {
            let (ci, cj) = (&md.contacts[i], &md.contacts[j]);
            let ((ai, bi), (aj, bj)) = (guides(i), guides(j));
            if ci.a != cj.a || ai != aj || (ci.b == cj.b && bi == bj) {
                continue;
            }
            let (fi, fj) = (ci.pb.at(&rest.poses[ci.b]), cj.pb.at(&rest.poses[cj.b]));
            let (Some((oi, ni)), Some((oj, nj))) = (plane(&fi), plane(&fj)) else {
                continue;
            };
            let (tilt, offset) = (angle(ni, nj), dot(ni, sub(oj, oi)).abs());
            if tilt > COPLANAR_ANGLE || offset > COPLANAR_OFFSET {
                continue;
            }
            let Some((gap, rounding)) = border_gap(&fi, &fj) else {
                continue;
            };
            // a gap laid at STOP_PAST is read through the corners' arithmetic (the ladder case's
            // 1e-6 m came out 1.0000000000008946e-6): over it by more than that rounding only
            if gap <= STOP_PAST + rounding {
                continue;
            }
            found.add(
                Finding::new(
                    Level::Warn,
                    Class::Stop,
                    format!("contacts {}|{}: handover", ci.name, cj.name),
                    format!(
                        "a handover across a gap: {}.{ai} meets {}.{bi} and {}.{bj}, whose \
                         normals are {tilt:.3e} rad apart (within {COPLANAR_ANGLE:e}) and whose \
                         planes are {offset:.3e} m apart (within {COPLANAR_OFFSET:e}) at the lay, \
                         but whose faces are {gap:.3e} m apart in their plane (more than \
                         {STOP_PAST:e}); where the patch passes from one face to the other it \
                         rounds the first's corner toward a face not yet under it, and the step \
                         may not converge there (GitHub #29, #25). Not judged: whether the patch \
                         reaches the border. {}",
                        body(ci.a),
                        body(ci.b),
                        body(cj.b),
                        fallback::words(Reach::Normal, md.strict)
                    ),
                )
                .body(body(ci.a))
                .adjust(format!(
                    "lay the arriving face's border at or behind the leaving face's, within \
                     {STOP_PAST:e} m (the faces meeting or overlapping, which the step hands \
                     the patch across on any bodies)"
                ))
                .severity(gap),
            );
        }
    }
}

/// The least distance (m) between two rectangular faces in the first's plane (rung AM.12,
/// the handover's rule): the second's corners projected onto the first's (u, v), the two
/// convex quadrilaterals' distance, zero where they overlap or touch (an edge of one crossing
/// an edge of the other, or a corner of one inside the other), else the least distance from a
/// corner of either to an edge of the other; and the bound on its rounding, [`ROUNDINGS`]
/// float64 steps of the largest coordinate among the corners.  `None` unless both are
/// rectangles.
fn border_gap(a: &Surface, b: &Surface) -> Option<(f64, f64)> {
    let corners = |sf: &Surface| match *sf {
        Surface::Rect {
            o,
            u,
            v,
            u0,
            u1,
            v0,
            v1,
            ..
        } => Some([(u0, v0), (u1, v0), (u1, v1), (u0, v1)].map(|(x, y)| {
            involve_geom::num::add(o, involve_geom::num::add(scale(x, u), scale(y, v)))
        })),
        _ => None,
    };
    let (Surface::Rect { o, u, v, .. }, Some(pa), Some(pb)) = (*a, corners(a), corners(b)) else {
        return None;
    };
    let size = pa
        .iter()
        .chain(&pb)
        .flatten()
        .fold(0.0_f64, |m, x| m.max(x.abs()));
    let rounding = ROUNDINGS * f64::EPSILON * size;
    let flat = |p: V3| [dot(sub(p, o), u), dot(sub(p, o), v)];
    let (qa, qb) = (pa.map(flat), pb.map(flat));
    if crossed(&qa, &qb) || inside(qa[0], &qb) || inside(qb[0], &qa) {
        return Some((0.0, rounding));
    }
    let mut least = f64::INFINITY;
    for (p, q) in [(&qa, &qb), (&qb, &qa)] {
        for &c in p {
            for k in 0..4 {
                least = least.min(to_segment(c, q[k], q[(k + 1) % 4]));
            }
        }
    }
    Some((least, rounding))
}

/// The roundings [`border_gap`]'s distance carries, each at most one float64 step of the
/// corners' largest coordinate: a corner is `o + x u + y v` (two products and two sums a
/// component), carried into the first face's plane by a difference and a dot (a difference,
/// three products and two sums), and the distance to an edge takes its own difference,
/// projection and length (about as many again): 16 bounds the chain.
const ROUNDINGS: f64 = 16.0;

/// A 2-D point.
type P2 = [f64; 2];

/// The cross product of (b - a) and (c - a).
fn turn2(a: P2, b: P2, c: P2) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

/// Whether `p` lies in the convex quadrilateral `q` or on its border.
fn inside(p: P2, q: &[P2; 4]) -> bool {
    let s: Vec<f64> = (0..4).map(|k| turn2(q[k], q[(k + 1) % 4], p)).collect();
    s.iter().all(|&x| x >= 0.0) || s.iter().all(|&x| x <= 0.0)
}

/// Whether an edge of `a` meets an edge of `b` (crossing or touching).
fn crossed(first: &[P2; 4], second: &[P2; 4]) -> bool {
    (0..4).any(|i| {
        let (from, to) = (first[i], first[(i + 1) % 4]);
        (0..4).any(|j| {
            let (start, end) = (second[j], second[(j + 1) % 4]);
            let (d1, d2) = (turn2(from, to, start), turn2(from, to, end));
            let (d3, d4) = (turn2(start, end, from), turn2(start, end, to));
            d1 * d2 < 0.0 && d3 * d4 < 0.0
        })
    })
}

/// The distance from `p` to the segment from `a` to `b`.
fn to_segment(p: P2, a: P2, b: P2) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let len2 = dx * dx + dy * dy;
    let s = if len2 > 0.0 {
        (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / len2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let (ex, ey) = (p[0] - a[0] - s * dx, p[1] - a[1] - s * dy);
    ex.hypot(ey)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CASES: [&str; 7] = [
        "contact_detent",
        "contact_journal",
        "contact_latch",
        "contact_lever_drag",
        "contact_lever_hold",
        "contact_pin_slot",
        "contact_snap",
    ];

    /// Rung AI.8's verifier's note 7: the step's handover (`Solver::border_releases`, through
    /// `involve_tendon::solver::patch::handed_over`) reads two faces as one plane within
    /// `patch_parallel(PATCH_POINT)` rad and `PATCH_POINT` m, and the coplanar and handover
    /// rules here within [`COPLANAR_ANGLE`] and [`COPLANAR_OFFSET`]: two derivations (the
    /// held gap over the resolution, a scene's seven digits of an angle; the resolution, the
    /// run's past) that give the same two numbers today.  A finding left unwarned because the
    /// step settles it must read the step's own tolerances, so a change to either side fails
    /// here.
    #[test]
    fn the_coplanar_tolerances_are_the_steps_handover_tolerances() {
        use involve_tendon::solver::patch::{PATCH_POINT, patch_parallel};
        let angle = patch_parallel(PATCH_POINT);
        assert!(
            (COPLANAR_ANGLE - angle).abs() <= f64::EPSILON * angle,
            "{COPLANAR_ANGLE} rad against the step's {angle}"
        );
        assert!(
            (COPLANAR_OFFSET - PATCH_POINT).abs() <= f64::EPSILON * PATCH_POINT,
            "{COPLANAR_OFFSET} m against the step's {PATCH_POINT}"
        );
    }

    /// A ladder case's scene on one line (`json.dumps`'s defaults), each
    /// body, guide and drive an object of `"key": value, ...`: rung AN.6
    /// wrote the cases as `Scene::to_json` does, a field to a line, and the
    /// edits below name a field beside its neighbour.
    fn text(case: &str) -> String {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/cases")
            .join(case)
            .join("scene.json");
        let doc = involve_scene::json::loads(&std::fs::read_to_string(p).unwrap()).unwrap();
        involve_scene::json::dumps(&doc, &involve_scene::json::DumpOptions::compact())
    }

    /// The contact findings (region `contact ...`) of a scene's text, each
    /// as (level, reason).
    fn findings(text: &str) -> Vec<(Level, String)> {
        let sc = Scene::parse(text, None).unwrap();
        sc.validate().unwrap();
        let r = crate::design_check(&sc).unwrap();
        r.findings
            .iter()
            .filter(|f| f.region.starts_with("contact "))
            .inspect(|f| assert_eq!(f.class, Class::Stop, "{f:?}"))
            .map(|f| (f.level, f.reason.clone()))
            .collect()
    }

    /// `contact_lever_hold` (a lever's tip, a cylinder of 4 mm about y at
    /// (0.06, 0, 0.004), on a block's top face at z = 0, the lever a hinge
    /// about -y at the origin, the block a slide along x) with `edit`
    /// applied to its text.
    fn lever(edit: &[(&str, &str)]) -> String {
        let mut t = text("contact_lever_hold");
        for (from, to) in edit {
            assert!(t.contains(from), "{from}");
            t = t.replacen(from, to, 1);
        }
        t
    }

    const BLOCK_AT: &str = r#""position": [0.06, 0, -0.01]"#;

    /// Every ladder contact case runs (each green in the ladders' harness),
    /// so the check finds nothing in any: a finding there would be the
    /// check's error (the notes' decision rule 3).
    #[test]
    fn the_ladders_contact_cases_draw_no_finding() {
        for case in CASES {
            assert_eq!(findings(&text(case)), [], "{case}");
        }
    }

    /// REFUSE past at rest: the block raised 1.5 um into the tip, past
    /// `STOP_PAST`, with the seat (the lever's turn by the gap over its rate,
    /// 0.06 m/rad); 0.5 um is within it and draws nothing, as the stop's
    /// fixtures.
    #[test]
    fn a_contact_past_at_rest_is_refused_and_one_within_stop_past_is_not() {
        let past = findings(&lever(&[(
            BLOCK_AT,
            r#""position": [0.06, 0, -0.0099985]"#,
        )]));
        assert_eq!(past.len(), 1, "{past:?}");
        assert_eq!(past[0].0, Level::Refuse);
        assert!(
            past[0].1.starts_with("past at rest: the gap is -0.00")
                && past[0]
                    .1
                    .ends_with("(the run would start with contact_past)"),
            "{past:?}"
        );
        let seated = findings(&lever(&[(
            BLOCK_AT,
            r#""position": [0.06, 0, -0.0099995]"#,
        )]));
        assert_eq!(seated, []);
    }

    /// WARN cannot close: the lever turned about x instead, so its tip moves
    /// along y over the face and the block along x, neither toward it.
    /// Nothing else: with no joint to close it there is no pose where it
    /// closes, so neither the patches nor the line are judged (the stop's
    /// rule).
    #[test]
    fn a_contact_no_joint_closes_is_warned() {
        let got = findings(&lever(&[(
            r#""axis": [0, -1, 0], "guides""#,
            r#""axis": [1, 0, 0], "guides""#,
        )]));
        let reasons: Vec<&str> = got.iter().map(|(_, r)| r.as_str()).collect();
        assert_eq!(got.len(), 1, "{got:?}");
        assert_eq!(got[0].0, Level::Warn);
        assert!(
            reasons[0].starts_with(
                "the gap (0.000 mm) cannot close: no joint moves Lever.tip toward Block.top"
            ),
            "{reasons:?}"
        );
    }

    /// Both bodies driven by angle tables (the block held at 0): the lever
    /// driven 1 mrad down (its tip 0.06 mm into the face) draws REFUSE at
    /// the stroke's last pose; driven 10 mrad up and held, the stroke never
    /// closes it (its least gap 0.6 mm less the tip's own sag, `0.06 sin
    /// 0.01 + 0.004 (cos 0.01 - 1)`), a WARN.
    #[test]
    fn a_contact_the_drives_move_past_or_never_close_is_judged_as_a_stop() {
        let drives = |lever: &str| {
            lever_text(&format!(
                r#"[{{"body": "Lever", "type": "angle", "angle": {lever}}}, {{"body": "Block", "type": "angle", "angle": [[0, 0], [0.1, 0]]}}]"#
            ))
        };
        let past = findings(&drives("[[0, 0], [0.1, -0.001]]"));
        assert_eq!(past.len(), 1, "{past:?}");
        assert_eq!(past[0].0, Level::Refuse);
        assert!(
            past[0]
                .1
                .starts_with("the drives move it past: the gap reaches -0.060 mm"),
            "{past:?}"
        );
        let open = findings(&drives("[[0, 0.01], [0.1, 0.01]]"));
        assert_eq!(open.len(), 1, "{open:?}");
        assert_eq!(open[0].0, Level::Warn);
        assert!(
            open[0]
                .1
                .starts_with("the stroke never closes it: its least gap is 0.600 mm"),
            "{open:?}"
        );
    }

    /// `contact_lever_hold` with its `drives` replaced by `drives` (a JSON
    /// array).
    fn lever_text(drives: &str) -> String {
        let mut doc = involve_scene::json::loads(&text("contact_lever_hold")).unwrap();
        assert!(doc.get("drives").is_some(), "the case's drives");
        doc.set("drives", involve_scene::json::loads(drives).unwrap());
        involve_scene::json::dumps(&doc, &involve_scene::json::DumpOptions::compact())
    }

    /// REFUSE the patches do not meet: the tip a quarter arc from +x round
    /// toward -z (its `ref` x), ending 0.5 mrad short of the face's normal,
    /// so the generator facing the face is off the arc and the arc's end
    /// bears (its gap 0.004 (1 - cos 5e-4) = 5e-10 m, within `STOP_PAST`:
    /// closed at rest); ending 1e-7 rad short, inside [`FACING`], it faces
    /// the face.
    #[test]
    fn a_patch_that_does_not_face_where_the_gap_closes_is_refused() {
        let arc = |a1: f64| {
            lever(&[(
                r#""radius": 0.004,"#,
                &format!(r#""radius": 0.004, "ref": [1, 0, 0], "a0": 0, "a1": {a1:e},"#),
            )])
        };
        let half = std::f64::consts::FRAC_PI_2;
        let off = findings(&arc(half - 5e-4));
        assert_eq!(off.len(), 1, "{off:?}");
        assert_eq!(off[0].0, Level::Refuse);
        assert!(
            off[0].1.contains("Lever.tip does not face Block.top there"),
            "{off:?}"
        );
        assert_eq!(findings(&arc(half - 1e-7)), []);
    }

    /// WARN a line contact not exact: the tip's axis along x (in the face's
    /// plane, so it touches along a line borne at its middle), and the
    /// lever's turn about -y tilts that line; along y (the case as it is,
    /// [`the_ladders_contact_cases_draw_no_finding`]) the turn keeps it in
    /// the plane.
    #[test]
    fn a_line_contact_a_joint_tilts_is_warned() {
        let got = findings(&lever(&[(
            r#""axis": [0, 1, 0], "radius""#,
            r#""axis": [1, 0, 0], "radius""#,
        )]));
        assert_eq!(got.len(), 1, "{got:?}");
        assert_eq!(got[0].0, Level::Warn);
        assert!(
            got[0].1.starts_with("a line contact not exact: Lever.tip touches Block.top along a line, borne at its middle, and Lever's joint tilts it"),
            "{got:?}"
        );
    }

    /// GitHub #28 (triage 0032), rung AJ.5: the fixture `contact/dog_carried_in`
    /// (the report's minimal) is judged at the pose where the stroke closes its
    /// gap, not at the lay's linear closing.  The dog's face lies in a plane
    /// through the Gear's axis x (its point on +y, its normal +z, so the
    /// Gear's positive turn carries it toward its normal), turning at the
    /// drive's 6 rad/s; the Shifter's table has carried the lug to x = 0 by
    /// 0.4 s, at (y, z) = (-3, -13) mm, so the face reaches it when it has
    /// turned to the lug's angle about x, `atan2(-0.013, -0.003)` mod a turn,
    /// at that over the rate (0.7476 s).  Found within `STOP_PAST` along
    /// the face's turn at the lug's radius: within `STOP_PAST / r / rate` s
    /// of it, a pose between the stroke's sampled ones.  Both the minimal
    /// and its control's (the table stopping 0.1 mm short of the dog's
    /// edge) closer is the Shifter, a drive's coordinate.
    #[test]
    fn a_pair_the_drives_close_is_judged_where_the_stroke_closes_it() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/design/contact/dog_carried_in");
        let path = dir.join("scene.json");
        let sc = Scene::parse(&std::fs::read_to_string(&path).unwrap(), Some(path)).unwrap();
        sc.validate().unwrap();
        let st = Stroke::new(&sc).unwrap().unwrap();
        let dog = &st.model.contacts[0];
        let (rate, lug) = (6.0_f64, [-0.003_f64, -0.013_f64]);
        let want = lug[1].atan2(lug[0]).rem_euclid(TAU) / rate;
        let radius = lug[0].hypot(lug[1]);
        let (t, q) = stroke_close(&st.model, dog, &st).unwrap();
        let t = t.unwrap();
        assert!((t - want).abs() <= STOP_PAST / radius / rate, "{t} {want}");
        // a pose between the sampled ones, the gap within STOP_PAST there
        assert!(
            st.poses
                .iter()
                .all(|p| (p.t - t).abs() > STOP_PAST / radius / rate),
            "{t}"
        );
        let gp = gap_at(dog, &st.model.tree.at(&q).poses).unwrap();
        assert!(gp.g.abs() <= STOP_PAST && gp.inside, "{gp:?}");
    }

    /// The fixture `contact/<name>`'s scene text with `edit` applied, and
    /// its stroke's model built; the path kept so its meshes are read.
    fn dog(name: &str, edit: &[(&str, &str)]) -> (Scene, Stroke) {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/design/contact")
            .join(name)
            .join("scene.json");
        let mut t = std::fs::read_to_string(&path).unwrap();
        for (from, to) in edit {
            assert!(t.contains(from), "{from}");
            t = t.replacen(from, to, 1);
        }
        let sc = Scene::parse(&t, Some(path)).unwrap();
        sc.validate().unwrap();
        let st = Stroke::new(&sc).unwrap().unwrap();
        (sc, st)
    }

    /// The contact findings of a scene and its stroke, each as (level,
    /// time, reason).
    fn judged(sc: &Scene, st: &Stroke) -> Vec<(Level, f64, String)> {
        let mut found = Findings::default();
        check(sc, st, &mut found);
        found
            .list()
            .iter()
            .map(|f| (f.level, f.t, f.reason.clone()))
            .collect()
    }

    const GEAR_TURNS: &str = r#""type": "velocity",
   "velocity": 6.0"#;

    /// The verifier's first probe at attempt 1: the Gear held by an angle
    /// table half a radian past the lug's angle about x, so the dog's face
    /// has passed the lug and the Shifter carries the lug into the face's
    /// extent behind its plane.  The closed form jumps there from the
    /// unsigned distance to the border to `h - r`, past by millimetres, and
    /// the run's behind flag holds the pair open (`involve run` writes no
    /// event).  The walk carries the flag, so the stroke never closes the
    /// pair and the lay's linear closing judges it, as before the rung: a
    /// REFUSE at rest's time, not a pose past by more than `STOP_PAST`.
    #[test]
    fn a_lug_carried_in_behind_the_face_is_held_open_by_the_flag() {
        let held = (-0.013_f64).atan2(-0.003).rem_euclid(TAU) + 0.5;
        let table = format!(r#""type": "angle", "angle": [[0, {held:e}], [10, {held:e}]]"#);
        let (sc, st) = dog("dog_carried_in", &[(GEAR_TURNS, &table)]);
        assert_eq!(stroke_close(&st.model, &st.model.contacts[0], &st), None);
        let got = judged(&sc, &st);
        assert_eq!(got.len(), 1, "{got:?}");
        assert_eq!((got[0].0, got[0].1), (Level::Refuse, 0.0), "{got:?}");
        assert!(
            got[0].2.contains("lies beyond Gear.dog's extent"),
            "{got:?}"
        );
    }

    /// The verifier's second probe at attempt 1: a free slide Carriage
    /// between the Shifter and the Output, its axis chosen so its rate at
    /// the lay is the largest (the closer, a free coordinate), and the
    /// Output held by an angle table at 0.  Both bodies of the pair are then
    /// fixed or prescribed, so the pair is judged on the stroke (which holds
    /// the Carriage as laid): the face reaches the lug where it does in the
    /// minimal, at the lug's angle over the Gear's rate, and the patches
    /// meet there (before the rung: REFUSE at t 0, the lug beyond the
    /// extent where the Carriage's linear closing put it).
    #[test]
    fn a_pair_of_prescribed_bodies_is_judged_on_the_stroke_whatever_its_closer() {
        // the Output's `parent` (the fixture's one line naming the Shifter, written after its
        // axis since rung AN.6) made the Carriage, then the Carriage laid before the Output; in
        // that order, as the Carriage names the Shifter too
        let carriage = r#"{"name": "Carriage", "kind": "slide", "parent": "Shifter", "position": [0, 0, 0], "axis": [7, 13, 13], "mass": 0.0003, "com": [0, 0, 0], "inertia": [[1e-09, 0, 0], [0, 1e-09, 0], [0, 0, 1e-09]]},
  {
   "name": "Output","#;
        let (sc, st) = dog(
            "dog_carried_in",
            &[
                (r#""parent": "Shifter""#, r#""parent": "Carriage""#),
                (
                    r#"{
   "name": "Output","#,
                    carriage,
                ),
                (
                    r#""drives": ["#,
                    r#""drives": [{"body": "Output", "type": "angle", "angle": [[0, 0], [10, 0]]},"#,
                ),
            ],
        );
        let md = &st.model;
        let c = &md.contacts[0];
        // the closer is the Carriage's slide, free
        let rest = &st.poses[0];
        let rate = rates(md, c, &rest.q, &gap_at(c, &rest.poses).unwrap());
        let free = (0..md.nq())
            .filter(|&i| !st.prescribed[i])
            .collect::<Vec<_>>();
        assert_eq!(free.len(), 1, "{free:?}");
        assert_eq!(md.bodies[md.dofs[free[0]]].name, "Carriage");
        assert!(
            (0..md.nq()).all(|i| i == free[0] || rate[i].abs() < rate[free[0]].abs()),
            "{rate:?}"
        );
        let (rate_gear, lug) = (6.0_f64, [-0.003_f64, -0.013_f64]);
        let want = lug[1].atan2(lug[0]).rem_euclid(TAU) / rate_gear;
        let (t, _) = stroke_close(md, c, &st).unwrap();
        let t = t.unwrap();
        assert!(
            (t - want).abs() <= STOP_PAST / lug[0].hypot(lug[1]) / rate_gear,
            "{t} {want}"
        );
        // the Output held, the Gear's turn carries the dog on through the lug: the drives-move-it-
        // past REFUSE, alone (a patches-meet REFUSE, severity 1, would have replaced it in the
        // region), at a stroke pose after the closing
        let got = judged(&sc, &st);
        assert_eq!(got.len(), 1, "{got:?}");
        assert_eq!(got[0].0, Level::Refuse, "{got:?}");
        assert!(got[0].1 > t, "{got:?}");
        assert!(got[0].2.starts_with("the drives move it past"), "{got:?}");
    }

    /// The verifier's probe at attempt 2: a dog turning faster than the
    /// face's extent's window at the lug's radius (`acos(10 / 13.342)`,
    /// ±0.72 rad) in a sixteenth of the run steps from in front of the face
    /// to beyond its extent, behind its plane, between two stroke poses,
    /// with no pose past between (at 14 rad/s over 1.2 s: 0.75 s in front by
    /// 3.38 mm, 0.825 s beyond the extent).  The walk's sub-steps and its
    /// far side (behind the plane beyond the extent) find the closing: on
    /// the fixture at every speed from 4 to 24 rad/s in half steps, over the
    /// fixture's 1.2 s and over 3 s, nothing is found, and the pose is where
    /// the face has turned to the lug's angle about x (mod a turn), within
    /// `STOP_PAST` at the lug's radius, the core inside the extent.  At
    /// attempt 2 the check refused the clutch at t 0 at 14, 20.5 and 22
    /// rad/s over 1.2 s and at 9.5, 11, 16.5 and up over 3 s.
    #[test]
    fn a_dog_that_sweeps_past_between_two_poses_is_judged_where_it_closes() {
        let lug = [-0.003_f64, -0.013_f64];
        let (phi, radius) = (lug[1].atan2(lug[0]).rem_euclid(TAU), lug[0].hypot(lug[1]));
        for duration in ["1.2", "3"] {
            for half in 8..=48_u32 {
                let v = f64::from(half) / 2.0;
                let (vel, dur) = (
                    format!("\"velocity\": {v:?}"),
                    format!("\"duration\": {duration}"),
                );
                let (sc, st) = dog(
                    "dog_carried_in",
                    &[("\"velocity\": 6.0", &vel), ("\"duration\": 1.2", &dur)],
                );
                assert_eq!(judged(&sc, &st), [], "{v} rad/s over {duration} s");
                let c = &st.model.contacts[0];
                let (t, q) = stroke_close(&st.model, c, &st).unwrap();
                let t = t.unwrap();
                let off = (v * t - phi + TAU / 2.0).rem_euclid(TAU) - TAU / 2.0;
                assert!(off.abs() * radius <= STOP_PAST, "{v} {duration}: {t} {off}");
                let gp = gap_at(c, &st.model.tree.at(&q).poses).unwrap();
                assert!(
                    gp.g.abs() <= STOP_PAST && gp.inside,
                    "{v} {duration}: {gp:?}"
                );
            }
        }
    }

    /// The jump alone (the verifier's minor note 2 at attempt 2): the Gear's
    /// table turns the face from 0.15 rad short of the lug's angle about x
    /// to 0.15 rad past it in the same interval (0.075 s to 0.15 s, one
    /// sub-step) as the Shifter's carries the lug from 9 mm beside the
    /// extent onto its middle.  At 0.075 s the pair is open in front, its
    /// flag unset; at 0.15 s the core is inside the extent 2 mm behind the
    /// plane, past.  The halving between them finds no pose within
    /// `STOP_PAST`: the face crossed the lug's plane beyond the extent (at
    /// half the interval the lug is 4.5 mm beside it), where the run sets
    /// its flag, so the walk sets it there and the flag holds the pair
    /// through the stretch behind the face.  The Gear's table then turns the
    /// face a full turn on (0.4 s to 1.2 s), round to the lug again, which it
    /// meets inside the extent: that is the pose, and nothing is found.
    /// Without the flag set at the jump the past pose at 0.15 s ends the walk
    /// (no open pose before it) and the lay's closing refuses the clutch at
    /// t 0; without the flag's hold, the same.
    #[test]
    fn a_face_that_passes_the_lug_beyond_its_extent_sets_the_flag_at_the_jump() {
        let phi = (-0.013_f64).atan2(-0.003).rem_euclid(TAU);
        let table = format!(
            r#""type": "angle", "angle": [[0, {:e}], [0.075, {:e}], [0.15, {:e}], [0.4, {:e}], [1.2, {:e}]]"#,
            phi - 0.15,
            phi - 0.15,
            phi + 0.15,
            phi + 0.15,
            phi + 0.15 + TAU
        );
        let (sc, st) = dog(
            "dog_carried_in",
            &[
                (GEAR_TURNS, &table),
                (
                    "0.1,\n     0\n    ],\n    [\n     0.4,",
                    "0.075,\n     0\n    ],\n    [\n     0.15,",
                ),
            ],
        );
        let c = &st.model.contacts[0];
        let at = |t: f64| st.poses.iter().find(|p| (p.t - t).abs() < 1e-12).unwrap();
        let (open, past) = (
            gap_at(c, &at(0.075).poses).unwrap(),
            gap_at(c, &at(0.15).poses).unwrap(),
        );
        assert!(
            !open.inside && open.h > 0.0 && open.g > STOP_PAST,
            "{open:?}"
        );
        assert!(
            past.inside && past.h < -STOP_PAST && past.g < -STOP_PAST,
            "{past:?}"
        );
        let (t, q) = stroke_close(&st.model, c, &st).unwrap();
        // the table's turn reaches the lug's angle a turn on, at 0.4 + 0.8 (TAU - 0.15) / TAU s
        let want = 0.4 + 0.8 * (TAU - 0.15) / TAU;
        let radius = 0.003_f64.hypot(0.013);
        assert!(
            t.is_some_and(|t| (t - want).abs() <= STOP_PAST / radius / (TAU / 0.8)),
            "{t:?} {want}"
        );
        let gp = gap_at(c, &st.model.tree.at(&q).poses).unwrap();
        assert!(gp.g.abs() <= STOP_PAST && gp.inside, "{gp:?}");
        assert_eq!(judged(&sc, &st), []);
    }

    /// The stroke pose's REFUSE (the verifier's minor note 3 at attempt 1):
    /// the fixture `contact/dog_carried_away`, the minimal's lug a cylinder
    /// of 0.5 mm about x whose arc (0.6 rad either side of +y) faces away
    /// from the dog where the stroke closes the gap, is refused at that pose
    /// (its time, near the minimal's), not at the lay; its arc turned to
    /// face the dog (about -y), nothing.
    #[test]
    fn a_lug_carried_in_facing_away_is_refused_at_the_stroke_pose() {
        let (sc, st) = dog("dog_carried_away", &[]);
        let got = judged(&sc, &st);
        assert_eq!(got.len(), 1, "{got:?}");
        assert_eq!(got[0].0, Level::Refuse, "{got:?}");
        let (t, _) = stroke_close(&st.model, &st.model.contacts[0], &st).unwrap();
        assert_eq!(Some(got[0].1), t, "{got:?}");
        assert!(t.is_some_and(|t| t > 0.7 && t < 0.8), "{t:?}");
        assert!(
            got[0].2.contains("Output.lug does not face Gear.dog there"),
            "{got:?}"
        );
        let (sc, st) = dog(
            "dog_carried_away",
            &[(
                "\"ref\": [\n      0,\n      1,",
                "\"ref\": [\n      0,\n      -1,",
            )],
        );
        assert_eq!(judged(&sc, &st), []);
    }

    /// [`facing`] on each patch kind: a point every way; a cylinder within
    /// its arc and along its axis; a torus within its arc and its tube.
    #[test]
    fn facing_reads_each_patchs_range() {
        use involve_geom::contact::Arc;
        let (x, y, z) = ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
        assert!(facing(&Convex::Point { x }, z));
        // a cylinder about z, its arc from x a quarter turn toward y
        let arc = Arc {
            e1: x,
            e2: y,
            a0: 0.0,
            da: std::f64::consts::FRAC_PI_2,
        };
        let cyl = Convex::Cylinder {
            c: [0.0; 3],
            k: z,
            r: 0.01,
            z0: 0.0,
            z1: 0.01,
            arc,
        };
        // b toward x (nu = -x): on the arc; toward -x: off; along the axis: an end, held
        assert!(facing(&cyl, [-1.0, 0.0, 0.0]));
        assert!(!facing(&cyl, x));
        assert!(facing(&cyl, z));
        // a rim about z, its tube from the outward radial toward +z a quarter turn
        let tor = Convex::Torus {
            c: [0.0; 3],
            k: z,
            rm: 0.01,
            rho: 0.002,
            arc,
            b0: 0.0,
            db: std::f64::consts::FRAC_PI_2,
        };
        assert!(facing(&tor, [-1.0, 0.0, 0.0]));
        // square on a face above it (nu = -z: b toward +z), within the tube; below, off it
        assert!(facing(&tor, [0.0, 0.0, -1.0]));
        assert!(!facing(&tor, z));
    }

    /// A fixture of rung AJ.7 (`tests/design/<rel>/scene.json`), read
    /// without its meshes: the rules on several contacts read the guides
    /// alone.
    fn several_scene(rel: &str) -> Scene {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/design")
            .join(rel)
            .join("scene.json");
        let sc = Scene::parse(&std::fs::read_to_string(p).unwrap(), None).unwrap();
        sc.validate().unwrap();
        sc
    }

    /// The regions of a scene's findings that end with `kind` (": friction
    /// faces", ": coplanar", ": handover").
    fn several_regions(sc: &Scene, kind: &str) -> Vec<String> {
        crate::design_check(sc)
            .unwrap()
            .findings
            .iter()
            .filter(|f| f.region.ends_with(kind))
            .inspect(|f| assert_eq!((f.class, f.level), (Class::Stop, Level::Warn), "{f:?}"))
            .map(|f| f.region.clone())
            .collect()
    }

    /// #23's minimal with its fourth pad's point raised off the other three's
    /// plane by `d` (m) along its body's normal: the pads' gaps then `d` apart.
    fn pad_raised(d: f64) -> Scene {
        let mut sc = several_scene("contact/coplanar_four");
        let (p, n, _) = face_of(&mut sc, "Tote", "c4");
        // the pad's normal points down at the deck: raising it is against its normal
        *p = sub(*p, scale(d, *n));
        sc
    }

    /// #29's minimal with its plate's body on a hinge of its own (about the
    /// shelf's v, at the plate's point): its face then on a body that moves
    /// apart from the shelf's, as #25's plate on its hinged trap (warned until
    /// rung AM.12, whose step hands the can over on any pair where the faces meet).
    fn plate_hinged() -> Scene {
        let mut sc = several_scene("contact/handover");
        let b = sc.bodies.iter_mut().find(|b| b.name == "Plate").unwrap();
        b.kind = Kind::Hinge;
        b.axis = Some([0.0, 1.0, 0.0]);
        b.mass = Some(0.01);
        b.com = Some([0.0; 3]);
        b.inertia = Some([[1e-6, 0.0, 0.0], [0.0, 1e-6, 0.0], [0.0, 0.0, 1e-6]]);
        sc
    }

    /// [`plate_hinged`] with its plate's back border moved to `gap` (m) beyond the shelf's
    /// front border along the shelf's u (the plate's point is on the shelf's border and its u
    /// the shelf's, so its `u0` is the gap; 2 mm of overlap as laid).
    fn plate_parted(gap: f64) -> Scene {
        let mut sc = plate_hinged();
        let b = sc.bodies.iter_mut().find(|b| b.name == "Plate").unwrap();
        match &mut b.guides[0].shape {
            involve_scene::guides::Shape::Rectangle { u0, .. } => *u0 = gap,
            other => panic!("{other:?}"),
        }
        sc
    }

    /// Each rule on several contacts (rung AJ.7) names its triage minimal's
    /// contacts at the lay, and is silent on the twin the triage ran: #21's
    /// cup with its wall at mu 0, #23's tote on three pads, #29's plate
    /// tilted to cross the shelf inside both faces.  Since rung AI.8 the step
    /// solves #23's four pads as one patch and hands #29's can from the shelf
    /// to the plate, both of which run, so neither minimal is warned (the
    /// owner's rule since AI.6: a finding that predicts a stop the step no
    /// longer makes is a wrong one); the coplanar rule still warns of the sets the
    /// step leaves apart, held here by #23's fourth pad raised off the others'
    /// plane by half `COPLANAR_OFFSET`.  Since rung AM.12 the step hands the can
    /// over between faces on two bodies that move apart too, where the faces meet: #29's
    /// plate on a hinge of its own is not warned, and the handover's rule warns of it parted
    /// from the shelf by twice `STOP_PAST` (half of it is not warned).
    #[test]
    fn each_several_contacts_warn_names_its_minimal_and_not_its_twin() {
        assert_eq!(
            several_regions(&several_scene("contact/friction_faces"), ": friction faces"),
            ["contacts cup_wall|cup_floor: friction faces"],
        );
        assert_eq!(
            several_regions(&pad_raised(0.5 * COPLANAR_OFFSET), ": coplanar"),
            ["contacts tote_c1|tote_c2|tote_c3|tote_c4: coplanar"],
        );
        assert_eq!(
            several_regions(&plate_hinged(), ": handover"),
            Vec::<String>::new(),
            "the plate on a hinge of its own"
        );
        assert_eq!(
            several_regions(&plate_parted(2.0 * STOP_PAST), ": handover"),
            ["contacts shelf|trap: handover"],
        );
        let parted = crate::design_check(&plate_parted(2.0 * STOP_PAST)).unwrap();
        let f = parted
            .findings
            .iter()
            .find(|f| f.region.ends_with(": handover"))
            .unwrap();
        assert!(
            f.reason.contains("2.000e-6 m apart in their plane"),
            "{}",
            f.reason
        );
        assert!(
            f.reason
                .ends_with(&crate::fallback::words(Reach::Normal, false)),
            "{}",
            f.reason
        );
        for gap in [-0.002, 0.0, 0.5 * STOP_PAST] {
            assert_eq!(
                several_regions(&plate_parted(gap), ": handover"),
                Vec::<String>::new(),
                "parted by {gap}"
            );
        }
        for (clean, kind) in [
            ("contact/friction_face_one", ": friction faces"),
            ("contact/coplanar_four", ": coplanar"),
            ("contact/coplanar_three", ": coplanar"),
            ("contact/handover", ": handover"),
            ("contact/handover_tilted", ": handover"),
        ] {
            assert_eq!(
                several_regions(&several_scene(clean), kind),
                Vec::<String>::new(),
                "{clean}"
            );
        }
    }

    /// The face `guide` of body `body` in `sc`: its point, normal and u.
    fn face_of<'a>(
        sc: &'a mut Scene,
        body: &str,
        guide: &str,
    ) -> (&'a mut [f64; 3], &'a mut [f64; 3], &'a mut [f64; 3]) {
        let b = sc.bodies.iter_mut().find(|b| b.name == body).unwrap();
        let g = b
            .guides
            .iter_mut()
            .find(|g| g.name.as_deref() == Some(guide))
            .unwrap();
        match &mut g.shape {
            involve_scene::guides::Shape::Rectangle { normal, u, .. } => (&mut g.point, normal, u),
            other => panic!("{other:?}"),
        }
    }

    /// `p` turned by `th` in the plane of the unit pair (n, u): n toward -u.
    fn turn(p: V3, n: V3, u: V3, th: f64) -> V3 {
        use involve_geom::num::add;
        let (pn, pu) = (dot(p, n), dot(p, u));
        let across = sub(p, add(scale(pn, n), scale(pu, u)));
        let (cos, sin) = (th.cos(), th.sin());
        let n2 = sub(scale(cos, n), scale(sin, u));
        let u2 = add(scale(cos, u), scale(sin, n));
        add(across, add(scale(pn, n2), scale(pu, u2)))
    }

    /// The handover's three thresholds straddled from #29's minimal with its plate on a hinge
    /// ([`plate_hinged`]): its plate's back border parted from the shelf's by ten `STOP_PAST`
    /// ([`plate_parted`], a gap the step stops at, rung AM.12's ladder test), the plate's face
    /// turned about its point by half and twice [`COPLANAR_ANGLE`], and its body moved along the
    /// shelf's normal by half and twice [`COPLANAR_OFFSET`]: the first of each pair warned, the
    /// second not; laid meeting the shelf's border, it is warned at none of them (the step hands
    /// the can over there, AM.12).  The coplanar rule's offset likewise: #23's fourth pad
    /// raised by half and twice it, its gap then that far from the other three's; laid on their
    /// plane, the four are one patch and not warned.
    #[test]
    fn the_coplanar_thresholds_are_straddled_by_their_constants() {
        for (gap, warned) in [(10.0 * STOP_PAST, 1), (0.0, 0)] {
            let base = plate_parted(gap);
            for (th, w) in [(0.5 * COPLANAR_ANGLE, warned), (2.0 * COPLANAR_ANGLE, 0)] {
                let mut sc = base.clone();
                let (_, n, u) = face_of(&mut sc, "Frame", "shelf");
                let (n, u) = (*n, *u);
                let (_, pn, pu) = face_of(&mut sc, "Plate", "plate");
                *pn = turn(*pn, n, u, th);
                *pu = turn(*pu, n, u, th);
                assert_eq!(
                    several_regions(&sc, ": handover").len(),
                    w,
                    "{gap}: turned {th}"
                );
            }
            for (d, w) in [(0.5 * COPLANAR_OFFSET, warned), (2.0 * COPLANAR_OFFSET, 0)] {
                let mut sc = base.clone();
                let (_, n, _) = face_of(&mut sc, "Frame", "shelf");
                let n = *n;
                let b = sc.bodies.iter_mut().find(|b| b.name == "Plate").unwrap();
                b.position = involve_geom::num::add(b.position, scale(d, n));
                assert_eq!(
                    several_regions(&sc, ": handover").len(),
                    w,
                    "{gap}: moved {d}"
                );
            }
        }
        let raised = |d: f64| several_regions(&pad_raised(d), ": coplanar").len();
        assert_eq!(raised(0.0), 0);
        assert_eq!(raised(0.5 * COPLANAR_OFFSET), 1);
        assert_eq!(raised(2.0 * COPLANAR_OFFSET), 0);
    }

    /// Each clean twin is its warned scene with the one change
    /// `tests/design/contact/several.py` states and the triage ran: the
    /// wall's mu 0; the first three contacts; the plate's face turned
    /// `TILT` (1e-4 rad) so its plane crosses the shelf's at `U_CROSS`
    /// (-0.2 mm) along the shelf's u, inside both faces (the script's
    /// constants, held here).
    #[test]
    fn each_clean_twin_is_its_warned_scene_with_the_triages_one_change() {
        const TILT: f64 = 1e-4;
        const U_CROSS: f64 = -2e-4;
        let (w, c) = (
            several_scene("contact/friction_faces"),
            several_scene("contact/friction_face_one"),
        );
        assert_eq!(w.bodies, c.bodies);
        let (wc, cc) = (&w.scenario.contacts, &c.scenario.contacts);
        assert_eq!(wc.len(), cc.len());
        for (a, b) in wc.iter().zip(cc) {
            if a.name == "cup_wall" {
                assert_eq!((a.mu, b.mu), (Some(0.5), Some(0.0)));
            } else {
                assert_eq!(a, b);
            }
        }
        let (w, c) = (
            several_scene("contact/coplanar_four"),
            several_scene("contact/coplanar_three"),
        );
        assert_eq!(w.bodies, c.bodies);
        assert_eq!(
            w.scenario.contacts[..COPLANAR_ROWS],
            c.scenario.contacts[..]
        );
        let (mut w, mut c) = (
            several_scene("contact/handover"),
            several_scene("contact/handover_tilted"),
        );
        assert_eq!(w.scenario.contacts, c.scenario.contacts);
        let frame = w
            .bodies
            .iter()
            .find(|b| b.name == "Frame")
            .unwrap()
            .position;
        let plate = c
            .bodies
            .iter()
            .find(|b| b.name == "Plate")
            .unwrap()
            .position;
        let (sp, sn, su) = face_of(&mut w, "Frame", "shelf");
        let (sp, sn, su) = (*sp, *sn, *su);
        let (pp, pn, _) = face_of(&mut c, "Plate", "plate");
        let (pp, pn) = (*pp, *pn);
        assert!((angle(sn, pn) - TILT).abs() <= 1e-12, "{}", angle(sn, pn));
        // the crossing: on the shelf's plane, U_CROSS along its u, on the plate's plane too
        let x = involve_geom::num::add(involve_geom::num::add(frame, sp), scale(U_CROSS, su));
        let on_plate = dot(pn, sub(x, involve_geom::num::add(plate, pp)));
        assert!(on_plate.abs() <= 1e-15, "{on_plate:e}");
        // beyond it, along the shelf's u, the plate rises over the shelf
        let beyond = involve_geom::num::add(x, scale(1e-3, su));
        assert!(dot(pn, sub(beyond, involve_geom::num::add(plate, pp))) < 0.0);
        // the page quotes the tilt and where it crosses (in mm), as here
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/model.md");
        let page = std::fs::read_to_string(p).unwrap().replace("\n  ", " ");
        let quoted = format!(
            "plate turned {TILT:e} rad to cross the shelf {} mm before its border",
            -U_CROSS * 1e3
        );
        assert!(page.contains(&quoted), "{quoted}");
    }

    /// `docs/model.md`'s contacts section ("Where the step cannot settle
    /// them yet") quotes [`COPLANAR_ANGLE`] by its value and names
    /// [`COPLANAR_OFFSET`] as `solver.stop_past`, whose value the page's own
    /// test holds: each constant is the one its doc derives it from.
    #[test]
    fn the_contacts_limits_quote_the_coplanar_constants() {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/model.md");
        // the page's lines joined, a bullet's continuation indented by two
        let page = std::fs::read_to_string(p).unwrap().replace("\n  ", " ");
        assert!((COPLANAR_ANGLE - FACING).abs() <= 0.0);
        assert!((COPLANAR_OFFSET - STOP_PAST).abs() <= 0.0);
        let angle = format!("`COPLANAR_ANGLE` ({COPLANAR_ANGLE:e} rad");
        assert!(page.contains(&angle), "{angle}");
        assert!(
            page.contains("`COPLANAR_OFFSET`, which is `solver.stop_past`"),
            "COPLANAR_OFFSET"
        );
        assert_eq!(COPLANAR_ROWS, 3, "the page says three directions");
        assert!(page.contains("hold three directions, its normal force and two moments"));
    }

    /// [`border_gap`] on two rectangles of one plane: overlapping, touching at an edge and
    /// crossing (one turned 45 degrees over the other's border, no corner inside) are 0;
    /// parted along u by d, the distance is d; parted diagonally, the corners' distance.
    #[test]
    fn the_border_gap_is_the_rectangles_least_distance() {
        let rect = |o: V3, u: V3, (u0, u1, v0, v1): (f64, f64, f64, f64)| Surface::Rect {
            o,
            n: [0.0, 0.0, 1.0],
            u,
            v: cross([0.0, 0.0, 1.0], u),
            u0,
            u1,
            v0,
            v1,
        };
        let x = [1.0, 0.0, 0.0];
        let a = rect([0.0; 3], x, (-1.0, 0.0, -1.0, 1.0));
        let at = |o: V3, u: V3, e| border_gap(&a, &rect(o, u, e)).unwrap().0;
        assert!(
            at([0.0; 3], x, (-0.5, 1.0, -0.5, 0.5)).abs() < 1e-15,
            "overlapping"
        );
        assert!(
            at([0.0; 3], x, (0.0, 1.0, -0.5, 0.5)).abs() < 1e-15,
            "touching"
        );
        let d = std::f64::consts::FRAC_1_SQRT_2;
        let diag = [d, d, 0.0];
        // no corner of either inside the other: only the edges cross
        assert!(
            at([0.0; 3], x, (-2.0, 1.0, -0.1, 0.1)).abs() < 1e-15,
            "a cross"
        );
        assert!(
            at([-0.5, 0.0, 0.0], diag, (-2.0, 2.0, -0.05, 0.05)).abs() < 1e-15,
            "crossing"
        );
        assert!(
            (at([0.0; 3], x, (1e-5, 1.0, -0.5, 0.5)) - 1e-5).abs() < 1e-15,
            "along u"
        );
        let got = at([0.0; 3], x, (0.3, 1.0, 1.4, 2.0));
        assert!((got - 0.5).abs() < 1e-15, "diagonal: {got}");
        let annulus = Surface::Annulus {
            o: [0.0; 3],
            n: [0.0, 0.0, 1.0],
            rin: 0.0,
            rout: 1.0,
            arc: involve_geom::contact::Arc {
                e1: x,
                e2: [0.0, 1.0, 0.0],
                a0: 0.0,
                da: std::f64::consts::TAU,
            },
        };
        assert_eq!(border_gap(&a, &annulus), None);
    }

    /// The handover's rule follows what the step settles on rung AM.12's ladder case
    /// (`tests/cases/contact_handover_hinged/`, GitHub #29's trap on its hinge): its plate
    /// varied as `crates/involve/tests/ladders.rs`'s
    /// `a_hinged_handover_runs_where_its_faces_meet_and_stops_across_a_gap` varies it, each
    /// variant that test runs to its end is not warned (the faces overlapping by half a
    /// millimetre, meeting, parted by `STOP_PAST`; the plate raised and lowered by half of
    /// it and lowered 3.955e-10 m; turned either way by half the patch's parallel tolerance),
    /// and each it stops (parted by ten and a hundred `STOP_PAST`) is warned, by the same
    /// region.  Gaps between (2 to 6 micrometres ran in AM.12's record, 7 stopped) are warned
    /// too: the rule's line is the resolution, its WARN a "may".
    #[test]
    fn the_handover_rule_warns_where_the_ladder_case_stops_and_not_where_it_runs() {
        use involve_geom::consts::GAP_HOLD;
        type Edit<'a> = &'a dyn Fn(&mut V3, &mut V3, &mut V3, &mut f64);
        let base = Scene::parse(&text("contact_handover_hinged"), None).unwrap();
        let plate = |edit: Edit| {
            let mut sc = base.clone();
            let b = sc.bodies.iter_mut().find(|b| b.name == "Trap").unwrap();
            let g = &mut b.guides[0];
            match &mut g.shape {
                involve_scene::guides::Shape::Rectangle { normal, u, u0, .. } => {
                    edit(&mut g.point, normal, u, u0);
                }
                other => panic!("{other:?}"),
            }
            sc.validate().unwrap();
            several_regions(&sc, ": handover")
        };
        let back = |at: f64| plate(&|_, _, _, u0| *u0 = at);
        let raised = |by: f64| plate(&|p, n, _, _| *p = involve_geom::num::add(*p, scale(by, *n)));
        let turned = |th: f64| {
            plate(&|_, n, u, _| {
                let (n0, u0) = (*n, *u);
                *n = turn(n0, n0, u0, th);
                *u = turn(u0, n0, u0, th);
            })
        };
        let parallel = GAP_HOLD / STOP_PAST;
        for (what, got) in [
            ("overlapping", back(-0.0005)),
            ("meeting", back(0.0)),
            ("parted by STOP_PAST", back(STOP_PAST)),
            ("raised", raised(0.5 * STOP_PAST)),
            ("lowered", raised(-0.5 * STOP_PAST)),
            ("#25's", raised(-3.955e-10)),
            ("turned", turned(0.5 * parallel)),
            ("turned back", turned(-0.5 * parallel)),
        ] {
            assert_eq!(got, Vec::<String>::new(), "{what}");
        }
        for gap in [10.0 * STOP_PAST, 100.0 * STOP_PAST] {
            assert_eq!(
                back(gap),
                ["contacts shelf|trap: handover"],
                "parted by {gap}"
            );
        }
    }
}
