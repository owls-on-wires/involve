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
//!   it closes (a slide's travel by the gap over its rate, or rest where
//!   the gap is within `STOP_PAST`), the found point inside the face's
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

use std::f64::consts::TAU;

use involve_geom::consts::STOP_PAST;
use involve_geom::contact::{Convex, Gap, LINE, Surface, gap as pair_gap};
use involve_geom::num::{V3, cross, dot, norm, scale, sub};
use involve_geom::pose::{Joint, Pose};
use involve_scene::Scene;
use involve_tendon::model::{Contact, Model};

use crate::stops::RATE_NONE;
use crate::stroke::Stroke;
use crate::{Class, Finding, Findings, Level, mm};

/// An angle (rad) within which the direction toward b counts as on a's
/// patch's range ([`facing`]): a scene's seven digits of an angle near a
/// radian, so a range drawn to end exactly where its patch faces the
/// surface is met.
pub const FACING: f64 = 1e-6;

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
fn rates(md: &Model, c: &Contact, q: &[f64], gp: &Gap) -> Vec<f64> {
    let mut rate = vec![0.0; md.nq()];
    let joints = md.tree.at(q);
    let kin = md.tree.kin(&joints);
    kin.each_col(c.a, gp.pa, &mut |i, col| rate[i] += dot(gp.nu, col));
    kin.each_col(c.b, gp.pb, &mut |i, col| rate[i] -= dot(gp.nu, col));
    rate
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
        // do the patches meet where the gap closes?
        let q_close = match closer {
            Some(i) if md.tree.frames()[md.dofs[i]].joint == Joint::Slide => {
                let mut q = rest.q.clone();
                q[i] += -g0.g / rate[i];
                Some(q)
            }
            _ if g0.g.abs() <= STOP_PAST => Some(rest.q.clone()),
            _ => None,
        };
        let Some(q) = q_close else { continue };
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

    fn text(case: &str) -> String {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/ladders")
            .join(case)
            .join("scene.json");
        std::fs::read_to_string(p).unwrap()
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
            r#""axis": [0, -1, 0], "mass": 0.05"#,
            r#""axis": [1, 0, 0], "mass": 0.05"#,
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
                r#""drives": [{{"body": "Lever", "type": "angle", "angle": {lever}}}, {{"body": "Block", "type": "angle", "angle": [[0, 0], [0.1, 0]]}}],"#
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

    fn lever_text(drives: &str) -> String {
        let t = text("contact_lever_hold");
        let i = t.find(r#""drives""#).unwrap();
        let j = i + t[i..].find('\n').unwrap();
        format!("{}{}{}", &t[..i], drives, &t[j..])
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
}
