//! `law` (rung Z.5, 1.16.0's item 4): each law between two joint
//! coordinates (`laws[]`, a cam's lift against its angle, a
//! ratchet's pawl against its wheel) judged on its table and the geometry
//! at its `point`, before any step.  Z.0's derivation (sections 4 and 6)
//! and the owner's ruling 5 (a) give the rules:
//!
//! - **The pressure angle** at a sample `q_a` of the table, b laid on it
//!   (`q_b = f(q_a)`, every other coordinate at rest): b's point p moves
//!   `e` per unit `q_b` and `body_a`'s surface there `u` per unit `q_a`, so
//!   the point slides over a along `t = f' e - u` and the contact's normal
//!   is normal to t in the plane; the pressure angle phi is the angle
//!   between that normal and e, `tan(phi) = |e . t| / |e x t|` (a radial
//!   follower's `f' / (R_p + y)`, a wedge's `f'`, a pawl's `f' l_b / r`:
//!   Norton's, Z.0 section 4.2).  The jam angle is `90 deg - atan(mu)`: a
//!   drive pushing the follower up a face through a contact of friction
//!   mu needs `P tan(phi + atan(mu))` (Z.0 section 4.3, the inclined
//!   plane), which grows without bound as phi reaches it.
//! - **REFUSE** (`law <name>: past at rest`, attempt 2's verify, defect 1:
//!   the stop's and the contact's rule, `crate::stops`) a law whose gap at
//!   the stroke's first pose, `s (q_b - f(q_a))` in b's unit (m or rad, as
//!   `law_gap` is written), is below `-STOP_PAST`: the run would start with
//!   `law_past` and the solver kick b out.  The adjustment names b's move
//!   along its joint that seats it.
//! - The stop's other past rule, the drives alone moving it past (both of
//!   its bodies fixed or prescribed), has no case for a law: the reader
//!   refuses a law whose two coordinates a drive gives (`body_b`, "at most
//!   one of the two coordinates given by a drive"), and a law's two bodies
//!   each have a coordinate; with b free the law moves b, as it must.
//! - **REFUSE** (`law <name>: jam`) a face the drive pushes up at or past
//!   the jam angle (ruling 5 (a)): `body_a`'s coordinate driven (an angle
//!   table, a velocity or a motor), and a sample where turning it the way
//!   the drive does moves the table into the follower (`s f' d > 0`, `d`
//!   the drive's sense: each sign its rates or its duties take) at a
//!   pressure angle at or past the jam angle.  The drive would stall
//!   there, or break the part: the profile cannot work as drawn.  The
//!   adjustment names the slope that clears it.
//! - **OK with its margin** (a note, never a finding): a holding face, one
//!   no drive pushes up (every face where `body_a` is not driven) at or
//!   past the jam angle: a load turning `body_a` into it presses the
//!   follower without moving it, whatever the follower's return (a
//!   ratchet's tooth face, a self-locking pawl).  The note gives the
//!   pressure angle and its margin past the jam angle, the least over the
//!   face.  A frictionless law has no such face: its jam angle is 90 deg,
//!   and its hold is its return's (the ladder's `ratchet_hold`).  Since
//!   rung AJ.7 the note is given only where `body_a`'s coordinate is
//!   prescribed (the drive never turns it into the face); elsewhere the
//!   holding jam WARN below takes its place.
//! - **WARN** (`law <name>: holding jam`, rung AJ.7, GitHub #19) such a
//!   holding face where the law has friction (mu > 0) and `body_a`'s
//!   coordinate is not prescribed (no angle table, no velocity: a load,
//!   gravity, a cord or a motor turns it), so `body_a` can arrive at the
//!   face with speed: past the jam angle the force-level rigid problem has
//!   no friction force that stops it (the Painleve jam; stopping it takes
//!   an impulse), and the step may not converge there.  The WARN takes
//!   the note's place for that law, since the note's "whatever the
//!   follower's return" is what the run cannot give; it does not judge
//!   whether `body_a` does arrive with speed (#19's `minimal-ramp`, the
//!   load ramped in, runs).
//! - **WARN** (`law <name>: lift-off`) a lift-off within the stroke at the
//!   drive's rate: `body_a` prescribed (an angle table at each of its
//!   segments' rates, a velocity), `body_b` a lone joint (not in a chain,
//!   not driven, no cord on it), and a sample `q_a` the drive passes where
//!   the follower needs more of its return than the return gives:
//!   `lam = s (M f'' w^2 - Q_b) < 0`, M b's generalized mass, w the drive's
//!   rate, `Q_b` the generalized force on b from gravity, the loads, the
//!   springs and the joint springs on it, with b on the table (the jump
//!   condition, Z.0 section 6.2).  The adjustment names the rate under
//!   which the return holds it there, `w* = sqrt(-s Q_b / (-s M f''))`.
//!   A run of the law opens there (`law_open`): a WARN, not a REFUSE, since
//!   a thrown follower that lands again may be the design, and the run
//!   says what happens.
//! - **WARN** (`law <name>: overshoot`) a spline that leaves its rows'
//!   range between two rows by more than `STOP_PAST` (b's unit): a cubic
//!   through a dwell and a rise dips under the dwell and swells over the
//!   top, and the follower is driven where the table's rows do not say
//!   (the extremes found at the roots of the piece's f', a quadratic).
//!   The adjustment: `interp` linear there, or rows closer together.
//! - **WARN** (`law <name>|contact <contact>: both closed`, rung AM.15, GitHub #44's item
//!   7, the fallback family's fifth configuration, `crate::fallback`) a law closed at the lay
//!   (its gap within `STOP_PAST` in b's unit) beside a contact closed at the lay (its gap
//!   within `STOP_PAST`) whose normal moves the law's follower coordinate (the contact's gap
//!   rate on it above `RATE_NONE`): a cam holding a gate on its seat, the seat a contact.  Two
//!   normal rows then hold one coordinate, one fixed by the other, so their split is the
//!   step's least-norm one and a row whose share passes through zero flips its branch: #44's
//!   cam dispenser stopped in its first step on 1.25.0 with both rows its two attempts' worst,
//!   and the fixture `tests/design/law/closed_beside` (a hinged gate on its seat, its cam's
//!   law and the seat's contact both with friction) takes a rescue, 16 halvings and 2427
//!   least-norm directions on 1.27.0 where its peer `closed_beside_open` (the seat laid twice
//!   `STOP_PAST` below the gate) takes one halving and 39.  Not judged: whether the shares
//!   pass through zero.  The fallback regularizes friction rows only, so it leaves the two
//!   normal rows as they are ([`Reach::Normal`]).
//!
//! The samples: every row and [`SAMPLES`] points on each piece of the
//! table between, each piece's own polynomial (its slope at a corner the
//! piece's, both sides of a knot judged).  A law without a `point` has no
//! pressure angle and gets a note, and (rung AN.13, 2.0.0's item 5) a NOTED
//! row at the lay, `law <name>: no point`, [`NO_POINT`]: the viewer draws
//! its profile from the follower's origin, which is seldom where it
//! touches; a motor-driven `body_a` has no rate
//! before the run, so its lift-off is not judged (a note says so).
//! Regions: `law <name>: no point`, `law <name>: past at rest`, `law <name>: jam`, `law <name>:
//! holding jam`, `law <name>: lift-off`, `law <name>: overshoot`, `law <name>|contact
//! <contact>: both closed`.  Angles in degrees, lengths in millimetres.

#![expect(
    clippy::many_single_char_names,
    reason = "the derivation's symbols (Z.0-derive sections 4 to 6): l, q, t, w, e, u, d, m, x, y"
)]

use involve_geom::consts::STOP_PAST;
use involve_geom::num::{V3, cross, dot, norm, scale, sub};
use involve_scene::Scene;
use involve_scene::tendons::SpringLay;
use involve_tendon::law::Law;
use involve_tendon::model::Prescribed;

use crate::fallback::{self, Reach};
use crate::stops::RATE_NONE;
use crate::stroke::Stroke;
use crate::{Class, Finding, Findings, Level, deg, mm};

/// The points a piece of the table is judged at between its rows (both
/// rows included: `SAMPLES + 1` a piece).  Sixteen: a linear piece's slope
/// is one number, and the geometry's turn across a piece (a pawl's tilt
/// over a tooth) is smooth; a spline's f'' is linear on a piece, so its
/// extreme is at a row, which is judged.
pub const SAMPLES: usize = 16;

/// The points a drive's segment is judged at for a lift-off (both ends
/// included), beside each row of the table it passes.  A segment turns the
/// cam at one rate, and the need `M f'' w^2` is largest at a row of a
/// spline (f'' linear on a piece), so the rows decide it; the points
/// between catch a return that falls along a piece.
pub const LIFT_SAMPLES: usize = 256;

/// The jam angle `90 deg - atan(mu)` (rad): a face pushed up at or past it
/// cannot be driven (module doc).
#[must_use]
pub fn jam_angle(mu: f64) -> f64 {
    std::f64::consts::FRAC_PI_2 - mu.max(0.0).atan()
}

/// The pressure angle (rad, in [0, pi / 2]) from b's motion `e`, a's `u`
/// and the slope `fp` (module doc): `atan2(|e . t|, |e x t|)`, `t = f' e -
/// u`; None where the point has no normal (e or t zero, or e along u).
#[must_use]
pub fn pressure_angle(e: V3, u: V3, fp: f64) -> Option<f64> {
    let t = sub(scale(fp, e), u);
    let (along, across) = (dot(e, t).abs(), norm(cross(e, t)));
    (across > 0.0 && norm(e) > 0.0).then(|| along.atan2(across))
}

/// The law's `e` and `u` at its point with `q_a` at `qa` and b on the
/// table at `f`, every other coordinate at `rest` (module doc).
fn motions(st: &Stroke, l: &Law, rest: &[f64], qa: f64, f: f64) -> Option<(V3, V3)> {
    let point = l.point?;
    let md = &st.model;
    let mut q = rest.to_vec();
    q[l.a] = qa;
    q[l.b] = f;
    let joints = md.tree.at(&q);
    let kin = md.tree.kin(&joints);
    let (ba, bb) = l.bodies;
    let p = joints.poses[bb].point(point);
    Some((kin.col(bb, p), kin.col(ba, p)))
}

/// The senses `body_a`'s coordinate `i` is driven in (rung Z.5): each sign
/// its prescription's rates take (an angle table's segments, a velocity)
/// and a motor's duties (none given: 1); empty where nothing drives it.
#[must_use]
pub fn drive_senses(st: &Stroke, i: usize) -> Vec<f64> {
    let md = &st.model;
    let mut out: Vec<f64> = Vec::new();
    let mut add = |x: f64| {
        if x != 0.0 && x.is_finite() && !out.contains(&x.signum()) {
            out.push(x.signum());
        }
    };
    match &md.pres[i] {
        Some(Prescribed::Velocity(v)) => add(*v),
        Some(Prescribed::Table { q, .. }) => q.windows(2).for_each(|w| add(w[1] - w[0])),
        None => {}
    }
    if let Some(m) = &md.motor[i] {
        match &m.duty {
            Some((_, d)) if !d.is_empty() => d.iter().for_each(|&x| add(x)),
            _ => add(1.0),
        }
    }
    out
}

/// One judged sample of the table: piece, `q_a`, f, f', f''.
#[derive(Clone, Copy, Debug)]
struct Sample {
    piece: usize,
    qa: f64,
    f: f64,
    fp: f64,
}

/// Every row and [`SAMPLES`] points on each piece between, each on its
/// own piece's polynomial.
#[expect(
    clippy::cast_precision_loss,
    reason = "a sample's index, at most SAMPLES: exact in an f64"
)]
fn samples(l: &Law) -> Vec<Sample> {
    let mut out = Vec::new();
    for i in 0..l.pieces() {
        let (x0, x1) = (l.x[i], l.x[i + 1]);
        for k in 0..=SAMPLES {
            let x = x0 + (x1 - x0) * k as f64 / SAMPLES as f64;
            let (f, fp, _) = l.on(i, x);
            out.push(Sample {
                piece: i,
                qa: x,
                f,
                fp,
            });
        }
    }
    out
}

/// A coordinate's value as a finding prints it: millimetres on a slide,
/// degrees on a hinge.
fn coord(st: &Stroke, body: usize, x: f64) -> String {
    if st.model.bodies[body].is_slide() {
        mm(x)
    } else {
        deg(x)
    }
}

/// The `law` class (module doc): each law's faces against its drive and
/// its friction, its lift-off along the stroke, and its spline's
/// overshoot.  Nothing for a scene without a law.
pub fn check(scene: &Scene, st: &Stroke, found: &mut Findings, notes: &mut Vec<String>) {
    let rest = st.poses.first().map(|p| p.q.clone()).unwrap_or_default();
    if rest.len() != st.model.nq() {
        return;
    }
    for l in &st.model.laws {
        no_point(st, l, found);
        past(st, l, &rest, found);
        faces(st, l, &rest, found, notes);
        lift_off(scene, st, l, &rest, found, notes);
        overshoot(st, l, found);
        closed_beside(st, l, &rest, found);
    }
}

/// The NOTED row's reason for a law with no `point` (rung AN.13, 2.0.0's
/// item 5): the viewer draws its profile from `body_b`'s origin, which is
/// seldom where the follower touches.
pub const NO_POINT: &str = "the profile is drawn from the follower's origin; give `point`";

/// The NOTED row of a law with no `point` (module doc; rung AN.13), at the
/// lay: nothing in the run reads the point but friction, so the scene runs,
/// and only the picture is wrong.
fn no_point(st: &Stroke, l: &Law, found: &mut Findings) {
    if l.point.is_none() {
        found.add(
            Finding::new(
                Level::Warn,
                Class::Law,
                format!("law {}: no point", l.name),
                NO_POINT.into(),
            )
            .body(&st.model.bodies[l.bodies.1].name)
            .note(),
        );
    }
}

/// The law-and-contact WARN (module doc; rung AM.15, GitHub #44's item 7): each contact
/// closed at the lay whose normal moves the law's follower coordinate, the law closed there
/// too.  Judged at the stroke's first pose alone, as the other fallback WARNs are.
fn closed_beside(st: &Stroke, l: &Law, rest: &[f64], found: &mut Findings) {
    let md = &st.model;
    let Some(first) = st.poses.first() else {
        return;
    };
    let g0 = l.at(rest[l.a], rest[l.b]).gap;
    if g0.abs() > STOP_PAST {
        return;
    }
    let (_, bb) = l.bodies;
    for c in &md.contacts {
        let Some(gp) = crate::contacts::gap_at(c, &first.poses) else {
            continue;
        };
        if gp.g.abs() > STOP_PAST {
            continue;
        }
        let rate = crate::contacts::rates(md, c, rest, &gp);
        let on_b = rate.get(l.b).copied().unwrap_or(0.0);
        if on_b.abs() <= RATE_NONE {
            continue;
        }
        let body = |b: usize| md.bodies[b].name.as_str();
        found.add(
            Finding::new(
                Level::Warn,
                Class::Law,
                format!("law {}|contact {}: both closed", l.name, c.name),
                format!(
                    "law {} and contact {} both closed at the lay on {}'s coordinate: the law's \
                     gap is {} (within {}) and the contact's {} (within {}), and the contact's \
                     gap moves {} m a unit of {}'s coordinate, so two normal rows hold \
                     one coordinate, one fixed by the other; their split is the step's \
                     least-norm one and a row whose share passes through zero flips its branch, \
                     which the rigid step may not settle (GitHub #44's item 7: a cam and a seat \
                     both holding a gate stopped its first step). Not judged: whether the \
                     shares pass through zero. {}",
                    l.name,
                    c.name,
                    body(bb),
                    coord(st, bb, g0.abs()),
                    coord(st, bb, STOP_PAST),
                    mm(gp.g.abs()),
                    mm(STOP_PAST),
                    on_b.abs(),
                    body(bb),
                    fallback::words(Reach::Normal, md.strict)
                ),
            )
            .body(body(bb))
            .adjust(format!(
                "lay {} on one of them alone: a clearance under the seat (#44's scene kept 1 mm), \
                 or the law's table clear of the follower where the contact holds it",
                body(bb)
            ))
            .severity(on_b.abs()),
        );
    }
}

/// The past-at-rest REFUSE (module doc), the stop's rule (`crate::stops`)
/// with the table's own gap `s (q_b - f(q_a))` in b's unit.
fn past(st: &Stroke, l: &Law, rest: &[f64], found: &mut Findings) {
    let md = &st.model;
    let (ba, bb) = l.bodies;
    let gap = |q: &[f64]| l.at(q[l.a], q[l.b]).gap;
    let g0 = gap(rest);
    let mk = |level, kind: &str, reason: String| {
        Finding::new(level, Class::Law, format!("law {}: {kind}", l.name), reason)
            .body(&md.bodies[bb].name)
    };
    if g0 < -STOP_PAST {
        // b moved along its joint by -s g0 seats it on the table
        let dq = -l.s * g0;
        found.add(
            mk(
                Level::Refuse,
                "past at rest",
                format!(
                    "law {}: past at rest: {} is {} into its table at q_a = {} (the gap s (q_b - \
                     f(q_a)) below minus {}; the run would start with law_past and kick it out)",
                    l.name,
                    md.bodies[bb].name,
                    coord(st, bb, -g0),
                    coord(st, ba, rest[l.a]),
                    coord(st, bb, STOP_PAST)
                ),
            )
            .adjust(format!(
                "move {} {}{} along its joint to seat it, or the table's row there",
                md.bodies[bb].name,
                if dq > 0.0 { "+" } else { "-" },
                coord(st, bb, dq.abs())
            ))
            .severity(-g0),
        );
    }
}

/// The jam REFUSE and the holding note (module doc).
fn faces(st: &Stroke, l: &Law, rest: &[f64], found: &mut Findings, notes: &mut Vec<String>) {
    if l.point.is_none() {
        notes.push(format!(
            "law {}: no point, so its pressure angle (its jam and its holding) is not judged",
            l.name
        ));
        return;
    }
    let senses = drive_senses(st, l.a);
    let jam = jam_angle(l.mu);
    let (ba, bb) = l.bodies;
    let a_name = &st.model.bodies[ba].name;
    // the worst pushed sample, and each holding piece's least margin
    let mut worst: Option<(f64, Sample, f64)> = None;
    let mut holding: Vec<Option<(f64, Sample)>> = vec![None; l.pieces()];
    let mut open: Vec<bool> = vec![false; l.pieces()];
    for sm in samples(l) {
        let Some((e, u)) = motions(st, l, rest, sm.qa, sm.f) else {
            continue;
        };
        let Some(phi) = pressure_angle(e, u, sm.fp) else {
            continue;
        };
        let pushed = senses.iter().find(|&&d| l.s * sm.fp * d > 0.0).copied();
        match pushed {
            Some(d) => {
                open[sm.piece] = true;
                if worst.is_none_or(|w| phi > w.0) {
                    worst = Some((phi, sm, d));
                }
            }
            None if l.s * sm.fp != 0.0 && phi >= jam => {
                let h = &mut holding[sm.piece];
                if h.is_none_or(|x| phi < x.0) {
                    *h = Some((phi, sm));
                }
            }
            None => open[sm.piece] = true,
        }
    }
    if let Some((phi, sm, d)) = worst
        && phi >= jam
    {
        // the slope at which the pressure angle is the jam angle, scaled from this one: tan(phi)
        // is f' times the geometry's ratio (a wedge's 1, a pawl's l_b / r)
        let clear = sm.fp.abs() * jam.tan() / phi.tan();
        found.add(
            Finding::new(
                Level::Refuse,
                Class::Law,
                format!("law {}: jam", l.name),
                format!(
                    "law {}: the drive moving {a_name} {} pushes the follower {} its table (the \
                     sense {}) at q_a = {} (piece {}, slope {:.6}) at a pressure angle of {}, at or past the \
                     jam angle 90 deg - atan(mu) = {} (mu {}): the drive's force P \
                     tan(phi + atan(mu)) has no bound there, so it stalls",
                    l.name,
                    if d > 0.0 { "forward" } else { "back" },
                    if l.s > 0.0 { "up" } else { "down" },
                    if l.s > 0.0 { ">=" } else { "<=" },
                    coord(st, ba, sm.qa),
                    sm.piece,
                    sm.fp,
                    deg(phi),
                    deg(jam),
                    l.mu
                ),
            )
            .body(&st.model.bodies[bb].name)
            .adjust(format!(
                "a slope there under {clear:.6} (now {:.6}), or less friction at the point",
                sm.fp.abs()
            ))
            .severity(phi - jam),
        );
    }
    // a holding face: a piece every sample of which holds
    let face = holding
        .iter()
        .zip(&open)
        .filter(|(_, o)| !**o)
        .filter_map(|(h, _)| *h)
        .min_by(|x, y| x.0.total_cmp(&y.0));
    if let Some((phi, sm)) = face {
        let (x0, x1) = (l.x[sm.piece], l.x[sm.piece + 1]);
        if l.mu > 0.0 && !st.prescribed[l.a] {
            // rung AJ.7 (GitHub #19): a holding face past the jam angle with friction, body_a's
            // coordinate free, so a load, gravity, a cord or a motor can bring it into the face
            // with speed: the rigid step has no force that stops it there (the Painleve jam, an
            // impulse's work), and the note's promise is withdrawn for it
            found.add(holding_jam(st, l, phi, sm, x0, x1, jam));
            return;
        }
        notes.push(format!(
            "law {}: OK, a holding face: piece {} (q_a {} to {}) is never pushed up by a drive, \
             and its pressure angle is at least {}, past the jam angle 90 deg - atan(mu) = {} \
             (mu {}) by a margin of {}: a load turning {a_name} into it is held by the face, \
             whatever the follower's return",
            l.name,
            sm.piece,
            coord(st, ba, x0),
            coord(st, ba, x1),
            deg(phi),
            deg(jam),
            l.mu,
            deg(phi - jam)
        ));
    }
}

/// The holding jam WARN (module doc; rung AJ.7, GitHub #19): a holding face
/// past the jam angle, with friction, that `body_a` can reach with speed.
fn holding_jam(st: &Stroke, l: &Law, phi: f64, sm: Sample, x0: f64, x1: f64, jam: f64) -> Finding {
    let (ba, bb) = l.bodies;
    let a_name = &st.model.bodies[ba].name;
    // the slope at which the face's least pressure angle is the jam angle, as the jam REFUSE
    // scales it
    let clear = sm.fp.abs() * jam.tan() / phi.tan();
    Finding::new(
        Level::Warn,
        Class::Law,
        format!("law {}: holding jam", l.name),
        format!(
            "law {}: a holding face past the jam angle with friction: piece {} (q_a {} to {}) \
             holds at a pressure angle of at least {}, past the jam angle 90 deg - atan(mu) = {} \
             (mu {}) by {}, and no drive prescribes {a_name}, so a load, a cord or a motor can \
             bring it into the face with speed; stopping it there takes an impulse, which the \
             rigid step does not have, and the step may not converge where it arrives \
             (GitHub #19). Not judged: whether it arrives with speed. {}",
            l.name,
            sm.piece,
            coord(st, ba, x0),
            coord(st, ba, x1),
            deg(phi),
            deg(jam),
            l.mu,
            deg(phi - jam),
            fallback::words(Reach::Friction, st.model.strict)
        ),
    )
    .body(&st.model.bodies[bb].name)
    .adjust(format!(
        "bring {a_name} to the face slowly (a load ramped in), or a face under the jam angle (a \
         slope under {clear:.6}, now {:.6}) with a return that holds the follower, or mu 0 at \
         the point",
        sm.fp.abs()
    ))
    .severity(phi - jam)
}

/// The generalized force on b's coordinate with b on the table at `q`,
/// a's rate `w` and b's `fp w`, at the stroke's time t (module doc): its
/// gravity, the loads on it, the springs on it (laid at rest as the run
/// lays them) and its joint springs.
fn return_force(st: &Stroke, l: &Law, l0: &[f64], q: &[f64], t: f64, w: f64, vb: f64) -> f64 {
    let md = &st.model;
    let (ba, bb) = l.bodies;
    let joints = md.tree.at(q);
    let kin = md.tree.kin(&joints);
    let poses = &joints.poses;
    let body = &md.bodies[bb];
    let mut out = body.mass * dot(md.g, kin.col(bb, poses[bb].point(body.com)));
    for ld in md.loads.iter().filter(|ld| ld.body == bb) {
        out += dot(ld.at(t), kin.col(bb, poses[bb].point(ld.point)));
    }
    // a point's velocity on body x: a's and b's coordinates move, nothing else
    let vel = |x: usize, p: V3| -> V3 {
        let rate = if x == bb {
            vb
        } else if x == ba {
            w
        } else {
            0.0
        };
        scale(rate, kin.col(x, p))
    };
    for (k, sp) in md.springs.iter().enumerate() {
        if sp.a != bb && sp.b != Some(bb) {
            continue;
        }
        let xa = poses[sp.a].point(sp.pa);
        let xb = sp.b.map_or(sp.pb, |b| poses[b].point(sp.pb));
        let d = sub(xb, xa);
        let len = norm(d);
        if len.is_nan() || len <= 0.0 || !l0[k].is_finite() {
            continue;
        }
        let dir = scale(1.0 / len, d);
        let vb_end = sp.b.map_or([0.0; 3], |b| vel(b, xb));
        let rate = dot(dir, sub(vb_end, vel(sp.a, xa)));
        // the tension pulls the two ends together: +T dir on a's end, -T dir on b's
        let ten = sp.k * (len - l0[k]) + sp.c * rate;
        if sp.a == bb {
            out += ten * dot(dir, kin.col(bb, xa));
        }
        if sp.b == Some(bb) {
            out -= ten * dot(dir, kin.col(bb, xb));
        }
    }
    for js in md.joint_springs.iter().filter(|j| j.dof == l.b) {
        out -= js.k * (q[l.b] - js.q0) + js.c * vb;
    }
    out
}

/// Each spring's rest length as the run lays it at rest (`lay_springs`):
/// a preload's `L - p / k` at its rest length, a rest length as given.
/// The `pin_load` class reads them too (rung AA.5, 1.17.0).
pub(crate) fn rest_lengths(st: &Stroke, poses: &[involve_geom::pose::Pose]) -> Vec<f64> {
    st.model
        .springs
        .iter()
        .map(|sp| {
            let xa = poses[sp.a].point(sp.pa);
            let xb = sp.b.map_or(sp.pb, |b| poses[b].point(sp.pb));
            match sp.lay {
                SpringLay::Preload(p) => norm(sub(xb, xa)) - p / sp.k,
                SpringLay::RestLength(r) => r,
            }
        })
        .collect()
}

/// The drive's segments of `body_a`'s coordinate over the stroke, each
/// (t0, t1, `q_a` at t0, its rate), where the lift-off can be judged: None
/// (with a note where it is a motor's, or the follower is driven, in a
/// chain or on a cord) where it cannot.
fn segments(
    scene: &Scene,
    st: &Stroke,
    l: &Law,
    notes: &mut Vec<String>,
) -> Option<Vec<(f64, f64, f64, f64)>> {
    let md = &st.model;
    let (ba, bb) = l.bodies;
    let dur = scene.scenario.duration;
    let segments: Vec<(f64, f64, f64, f64)> = match &md.pres[l.a] {
        Some(Prescribed::Velocity(v)) => vec![(0.0, dur, 0.0, *v)],
        Some(Prescribed::Table { t, q }) => t
            .windows(2)
            .zip(q.windows(2))
            .filter(|(tt, _)| tt[1] > tt[0] && tt[0] < dur)
            .map(|(tt, qq)| {
                let w = (qq[1] - qq[0]) / (tt[1] - tt[0]);
                (tt[0], tt[1].min(dur), qq[0], w)
            })
            .collect(),
        None => {
            if md.motor[l.a].is_some() {
                notes.push(format!(
                    "law {}: {} is turned by a motor, whose rate the check does not know before \
                     the run, so its follower's lift-off is not judged",
                    l.name, md.bodies[ba].name
                ));
            }
            return None;
        }
    };
    let b_cords = md
        .cables
        .iter()
        .any(|c| c.nodes.iter().any(|n| n.body == bb));
    if md.pres[l.b].is_some() || md.motor[l.b].is_some() || md.tree.in_chain(bb) || b_cords {
        notes.push(format!(
            "law {}: its follower {} is driven, in a chain or on a cord, so its lift-off is not \
             judged",
            l.name, md.bodies[bb].name
        ));
        return None;
    }
    Some(segments)
}

/// The lift-off WARN (module doc).
#[expect(
    clippy::cast_precision_loss,
    reason = "a sample's index, at most LIFT_SAMPLES: exact in an f64"
)]
fn lift_off(
    scene: &Scene,
    st: &Stroke,
    l: &Law,
    rest: &[f64],
    found: &mut Findings,
    notes: &mut Vec<String>,
) {
    let md = &st.model;
    let (ba, bb) = l.bodies;
    let Some(segments) = segments(scene, st, l, notes) else {
        return;
    };
    let Some(rest_pose) = st.poses.first() else {
        return;
    };
    let l0 = rest_lengths(st, &rest_pose.poses);
    let m = md.m[l.b];
    // the first sample (in time) where the return falls short: (t, q_a, need, return, w*)
    // the first sample (in time) where the return falls short, (t, q_a, need, return, w), and
    // the least rate at which the return falls short at any sample of the stroke: w* = sqrt(-s
    // Q / (-s M f'')) where the table asks the return for a push (s f'' < 0) and it gives one
    let mut first: Option<(f64, f64, f64, f64, f64)> = None;
    let mut star: Option<f64> = None;
    for &(t0, t1, q0, w) in &segments {
        if w == 0.0 {
            continue;
        }
        let q1 = q0 + w * (t1 - t0);
        let mut qs: Vec<f64> = (0..=LIFT_SAMPLES)
            .map(|k| q0 + (q1 - q0) * k as f64 / LIFT_SAMPLES as f64)
            .collect();
        qs.extend(knots_between(l, q0.min(q1), q0.max(q1)));
        for qa in qs {
            let tq = t0 + (qa - q0) / w;
            let line = l.at(qa, 0.0).at;
            let mut q = rest.to_vec();
            q[l.a] = qa;
            q[l.b] = line.f;
            let qb = return_force(st, l, &l0, &q, tq, w, line.fp * w);
            let need = m * line.fpp * w * w;
            if l.s * line.fpp < 0.0 && -l.s * qb > 0.0 {
                let ws = (-l.s * qb / (-l.s * m * line.fpp)).sqrt();
                star = Some(star.map_or(ws, |x: f64| x.min(ws)));
            }
            if l.s * (need - qb) < 0.0 && first.is_none_or(|f| tq < f.0) {
                first = Some((tq, qa, need, qb, w));
            }
        }
    }
    let Some((t, qa, need, qb, w)) = first else {
        return;
    };
    let unit = if md.bodies[bb].is_slide() { "N" } else { "N m" };
    let rate = if md.bodies[ba].is_slide() {
        "m/s"
    } else {
        "rad/s"
    };
    found.add(
        Finding::new(
            Level::Warn,
            Class::Law,
            format!("law {}: lift-off", l.name),
            format!(
                "law {}: {} turned at {:.6} {rate} by its drive, the table asks M f'' w^2 = \
                 {need:.6} {unit} of the follower's coordinate at q_a = {} (t = {t:.6} s), and \
                 its return (gravity, loads and springs) gives {qb:.6} {unit}: the law would \
                 have to pull, its force s (M f'' w^2 - Q) = {:.6} {unit} under zero, so the \
                 follower lifts off there (law_open)",
                l.name,
                md.bodies[ba].name,
                w.abs(),
                coord(st, ba, qa),
                l.s * (need - qb),
            ),
        )
        .body(&md.bodies[bb].name)
        .at(t)
        .adjust(match star {
            Some(s) => format!(
                "turn {} under {s:.6} {rate}, the least over the stroke of w* = sqrt(-s Q / (-s M \
                 f'')), or give the follower a stiffer return",
                md.bodies[ba].name
            ),
            None => "give the follower a return that pushes it onto its table".into(),
        })
        .severity(star.map_or(f64::INFINITY, |s| w.abs() / s)),
    );
}

/// The table's rows (each wrapped by the period through every turn) in
/// `[lo, hi]`.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a wrap count from floor and ceil of a bounded ratio; `as` saturates"
)]
fn knots_between(l: &Law, lo: f64, hi: f64) -> Vec<f64> {
    match l.period {
        None => {
            l.x.iter()
                .copied()
                .filter(|x| (lo..=hi).contains(x))
                .collect()
        }
        Some(p) => {
            let (w0, w1) = (
                ((lo - l.x[0]) / p).floor() as i64,
                ((hi - l.x[0]) / p).ceil() as i64,
            );
            if w1 - w0 > 100_000 {
                return Vec::new();
            }
            (w0..=w1)
                .flat_map(|w| {
                    #[expect(clippy::cast_precision_loss, reason = "a wrap count, small")]
                    let s = w as f64 * p;
                    l.x.iter().map(move |x| x + s)
                })
                .filter(|x| (lo..=hi).contains(x))
                .collect()
        }
    }
}

/// The overshoot WARN (module doc): each spline piece's extremes, at the
/// roots of its f' (`a2 B^2 + a1 B + a0`, B from its first row).
fn overshoot(st: &Stroke, l: &Law, found: &mut Findings) {
    if !l.spline {
        return;
    }
    let mut worst: Option<(f64, usize, f64, f64)> = None;
    for i in 0..l.pieces() {
        let (x0, x1, y0, y1) = (l.x[i], l.x[i + 1], l.y[i], l.y[i + 1]);
        let (m0, m1) = (l.m[i], l.m[i + 1]);
        let d = x1 - x0;
        let c = (y1 - y0) / d - (m1 - m0) * d / 6.0;
        let (a2, a1, a0) = ((m1 - m0) / (2.0 * d), m0, c - m0 * d / 2.0);
        let mut roots = Vec::new();
        if a2 == 0.0 {
            if a1 != 0.0 {
                roots.push(-a0 / a1);
            }
        } else {
            let disc = a1 * a1 - 4.0 * a2 * a0;
            if disc >= 0.0 {
                let r = disc.sqrt();
                roots.push((-a1 + r) / (2.0 * a2));
                roots.push((-a1 - r) / (2.0 * a2));
            }
        }
        let (lo, hi) = (y0.min(y1), y0.max(y1));
        for b in roots.into_iter().filter(|b| *b > 0.0 && *b < d) {
            let x = x0 + b;
            let (f, _, _) = l.on(i, x);
            let over = (f - hi).max(lo - f);
            if over > STOP_PAST && worst.is_none_or(|w| over > w.0) {
                worst = Some((over, i, x, f));
            }
        }
    }
    let Some((over, i, x, f)) = worst else {
        return;
    };
    let (ba, bb) = l.bodies;
    found.add(
        Finding::new(
            Level::Warn,
            Class::Law,
            format!("law {}: overshoot", l.name),
            format!(
                "law {}: its spline through rows {i} and {} (q_a {} to {}, f {} to {}) reaches \
                 {} at q_a = {}, past both rows by {}: the follower is driven where the table's \
                 rows do not say (more than solver.stop_past)",
                l.name,
                i + 1,
                coord(st, ba, l.x[i]),
                coord(st, ba, l.x[i + 1]),
                coord(st, bb, l.y[i]),
                coord(st, bb, l.y[i + 1]),
                coord(st, bb, f),
                coord(st, ba, x),
                coord(st, bb, over),
            ),
        )
        .body(&st.model.bodies[bb].name)
        .adjust("interp linear, or rows closer together where the table turns from a dwell".into())
        .severity(over),
    );
}

#[cfg(test)]
mod tests {
    use super::{jam_angle, pressure_angle};
    use crate::{Class, Finding, Level, deg};
    use involve_scene::Scene;
    use involve_scene::json::{Json, loads};

    /// A fixture's text (`tests/design/law/<name>/scene.json`).
    fn text(name: &str) -> String {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/design/law")
            .join(name)
            .join("scene.json");
        std::fs::read_to_string(p).unwrap()
    }

    /// The `law` findings and the notes of a fixture's design check.
    fn judged(name: &str) -> (Vec<Finding>, Vec<String>) {
        let sc = Scene::parse(&text(name), None).unwrap();
        sc.validate().unwrap();
        let r = crate::design_check(&sc).unwrap();
        let laws = r
            .findings
            .into_iter()
            .filter(|f| f.class == Class::Law)
            .collect();
        (laws, r.notes)
    }

    fn num(j: &Json) -> f64 {
        j.as_f64().unwrap()
    }

    fn arr(j: &Json) -> &[Json] {
        match j {
            Json::Array(v) => v,
            other => panic!("an array: {other:?}"),
        }
    }

    /// A fixture's first law, as JSON.
    fn law(doc: &Json) -> &Json {
        &arr(doc.get("laws").unwrap())[0]
    }

    /// The number after `head` in `s`, up to the next space.
    fn after(s: &str, head: &str) -> f64 {
        let at = s.find(head).unwrap_or_else(|| panic!("{head}: {s}")) + head.len();
        s[at..].split(' ').next().unwrap().parse().unwrap()
    }

    /// The pressure angle of two orthogonal slides (a wedge) is atan(f'),
    /// and of a radial follower on a cam atan(f' / R) (Z.0 section 4.2);
    /// the jam edge is `tan(phi) = 1 / mu` there, decided a part in a
    /// million either side.
    #[test]
    fn the_pressure_angle_is_the_textbooks_and_the_jam_edge_is_one_over_mu() {
        let (e, u) = ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
        for fp in [0.0, 0.5, 2.0, 5.5, -3.0] {
            let phi = pressure_angle(e, u, fp).unwrap();
            assert!((phi - fp.abs().atan()).abs() <= 1e-15, "{fp}: {phi}");
        }
        // a radial follower at R = 0.03: u = R along x per radian
        let r = 0.03;
        let phi = pressure_angle(e, [r, 0.0, 0.0], 0.012).unwrap();
        assert!((phi - (0.012_f64 / r).atan()).abs() <= 1e-15);
        let mu: f64 = 0.2;
        let jam = jam_angle(mu);
        assert!((jam.tan() - 1.0 / mu).abs() <= 1e-12, "{}", jam.tan());
        let at = |fp: f64| pressure_angle(e, u, fp).unwrap() >= jam;
        assert!(at(5.0 * (1.0 + 1e-6)));
        assert!(!at(5.0 * (1.0 - 1e-6)));
        // frictionless: 90 deg, which no finite slope reaches
        assert!((jam_angle(0.0) - std::f64::consts::FRAC_PI_2).abs() <= 0.0);
        assert!(pressure_angle(e, u, 1e12).unwrap() < jam_angle(0.0));
        assert!(pressure_angle(e, e, 1.0).is_none(), "e along u: no normal");
    }

    /// `law/jam`: the wedge's incline (two orthogonal slides, so phi =
    /// atan(f')) at the slope its table gives, driven forward at the mu its
    /// law gives: REFUSE, the pressure angle and the jam angle printed as
    /// computed from those two numbers, and the slope that clears it, 1 /
    /// mu; `law/jam_clear`, the slope under 1 / mu: no law finding.
    #[test]
    fn a_face_pushed_up_past_the_jam_angle_is_refused_and_one_under_it_is_not() {
        let doc = loads(&text("jam")).unwrap();
        let l = law(&doc);
        let rows = arr(l.get("profile").unwrap());
        let (r0, r1) = (arr(&rows[0]), arr(&rows[1]));
        let slope = (num(&r1[1]) - num(&r0[1])) / (num(&r1[0]) - num(&r0[0]));
        let mu = num(l.get("mu").unwrap());
        let (found, _) = judged("jam");
        assert_eq!(found.len(), 1, "{found:?}");
        let f = &found[0];
        assert_eq!(
            (f.level, f.region.as_str()),
            (Level::Refuse, "law incline: jam")
        );
        assert!(
            f.reason
                .contains(&format!("pressure angle of {}", deg(slope.atan())))
                && f.reason
                    .contains(&format!("= {} (mu {mu})", deg(jam_angle(mu)))),
            "{f:?}"
        );
        let clear = f.adjustment.as_deref().unwrap();
        assert!(clear.contains(&format!("under {:.6}", 1.0 / mu)), "{clear}");
        let (none, _) = judged("jam_clear");
        assert!(none.is_empty(), "{none:?}");
        println!("jam: {}\n  -> {clear}", f.reason);
    }

    /// `law/liftoff` and `law/liftoff_under` (`cam_liftoff`'s fast and slow
    /// pairs alone): the threshold the WARN names is Z.0's omega* =
    /// sqrt(P* / (m (-M*))), computed here from the fixture's numbers (the
    /// spring's stiffness and preload, the follower's mass, gravity, and the
    /// most negative of the table's natural spline moments, at its top row,
    /// where the lift is y*: P* = k (y* + y0) + m g, y0 = -preload / k) to
    /// the six decimals it prints; the fast cam's rate is over it and warned,
    /// the slow's under it and not.
    #[test]
    fn a_lift_off_at_the_drives_rate_is_warned_at_z0s_omega_star() {
        let rate = |doc: &Json| {
            let d = &arr(doc.get("drives").unwrap())[0];
            let rows = arr(d.get("angle").unwrap());
            let (r0, r1) = (arr(&rows[0]), arr(&rows[1]));
            (num(&r1[1]) - num(&r0[1])) / (num(&r1[0]) - num(&r0[0]))
        };
        let doc = loads(&text("liftoff")).unwrap();
        let l = law(&doc);
        let rows = arr(l.get("profile").unwrap());
        let x: Vec<f64> = rows.iter().map(|r| num(&arr(r)[0])).collect();
        let y: Vec<f64> = rows.iter().map(|r| num(&arr(r)[1])).collect();
        let moments = involve_tendon::law::natural_moments(&x, &y);
        let (i, m_star) = moments
            .iter()
            .copied()
            .enumerate()
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap();
        let sp = &arr(doc.get("springs").unwrap())[0];
        let (k, pre) = (
            num(sp.get("stiffness").unwrap()),
            num(sp.get("preload").unwrap()),
        );
        let follower = arr(doc.get("bodies").unwrap())
            .iter()
            .find(|b| {
                b.get("name").and_then(Json::as_str) == l.get("body_b").and_then(Json::as_str)
            })
            .unwrap();
        let m = num(follower.get("mass").unwrap());
        let g = -num(&arr(doc.get("scenario").unwrap().get("gravity").unwrap())[2]);
        let p_star = k * (y[i] - pre / k) + m * g;
        let w_star = (p_star / (m * -m_star)).sqrt();
        let (found, _) = judged("liftoff");
        assert_eq!(found.len(), 1, "{found:?}");
        let f = &found[0];
        assert_eq!(
            (f.level, f.region.as_str()),
            (Level::Warn, "law fast: lift-off")
        );
        let adj = f.adjustment.as_deref().unwrap();
        let named = after(adj, "under ");
        assert!(
            (named - w_star).abs() <= 5e-7,
            "{named} against {w_star}: {adj}"
        );
        let w_fast = rate(&doc);
        assert!(w_fast > w_star, "{w_fast}");
        let under = loads(&text("liftoff_under")).unwrap();
        let w_slow = rate(&under);
        assert!(w_slow < w_star, "{w_slow}");
        let (none, _) = judged("liftoff_under");
        assert!(none.is_empty(), "{none:?}");
        println!(
            "omega* = {w_star} rad/s (P* {p_star} N, M* {m_star} at row {i}); fast {w_fast}, slow \
             {w_slow}\n  {}\n  -> {adj}",
            f.reason
        );
    }

    /// `law/overshoot` (`cam_lift` with a dwell, a rise and a dwell, a
    /// spline): WARN, the dip under the first dwell the largest; its size
    /// held to the natural spline's own extreme on that piece, found here
    /// by sampling the cubic a million times; `law/overshoot_linear`, the
    /// same rows linear: none.
    #[test]
    fn a_splines_overshoot_past_its_rows_is_warned_and_a_linear_tables_not() {
        let doc = loads(&text("overshoot")).unwrap();
        let rows = arr(law(&doc).get("profile").unwrap());
        let x: Vec<f64> = rows.iter().map(|r| num(&arr(r)[0])).collect();
        let y: Vec<f64> = rows.iter().map(|r| num(&arr(r)[1])).collect();
        let mm = involve_tendon::law::natural_moments(&x, &y);
        // the cubic on piece i (Z.0 section 5), its worst excursion past the two rows
        let mut worst: f64 = 0.0;
        for i in 0..x.len() - 1 {
            let d = x[i + 1] - x[i];
            let n = 1_000_000;
            for s in 1..n {
                let b = d * f64::from(s) / f64::from(n);
                let a = d - b;
                let f = mm[i] * a * a * a / (6.0 * d)
                    + mm[i + 1] * b * b * b / (6.0 * d)
                    + (y[i] / d - mm[i] * d / 6.0) * a
                    + (y[i + 1] / d - mm[i + 1] * d / 6.0) * b;
                let over = (f - y[i].max(y[i + 1])).max(y[i].min(y[i + 1]) - f);
                worst = worst.max(over);
            }
        }
        let (found, _) = judged("overshoot");
        assert_eq!(found.len(), 1, "{found:?}");
        let f = &found[0];
        assert_eq!(
            (f.level, f.region.as_str()),
            (Level::Warn, "law profile: overshoot")
        );
        assert!(
            (f.severity - worst).abs() <= 1e-12,
            "{} against {worst}",
            f.severity
        );
        let (none, _) = judged("overshoot_linear");
        assert!(none.is_empty(), "{none:?}");
        println!("overshoot {worst} m: {}", f.reason);
    }

    /// `law/holding` (the ladder's `ratchet_clicks_mu`: a wheel driven
    /// forward, a pawl on a hinge with mu 0.2 at its tip): no law finding,
    /// and a note that the tooth's face (piece 1, slope `-Delta / delta`) is a
    /// holding face, its least pressure angle and margin past the jam angle
    /// computed here apart, in the plane of the two hinges (both about -y):
    /// b's point p at `pivot + l_b (cos q_b, sin q_b)` in (x, z), `e = (-r_bz,
    /// r_bx)` and `u = (-r_az, r_ax)` (a hinge's column `axis x r`, r from
    /// its pivot), `t = f' e - u`, `tan(phi) = |e . t| / |e x t|`, over the
    /// face's samples.
    #[test]
    #[expect(
        clippy::cast_precision_loss,
        reason = "a sample's index, exact in an f64"
    )]
    fn a_holding_face_is_noted_with_its_margin_past_the_jam_angle() {
        let doc = loads(&text("holding")).unwrap();
        let l = law(&doc);
        let rows = arr(l.get("profile").unwrap());
        let (r1, r2) = (arr(&rows[1]), arr(&rows[2]));
        let (x1, y1, x2, y2) = (num(&r1[0]), num(&r1[1]), num(&r2[0]), num(&r2[1]));
        let fp = (y2 - y1) / (x2 - x1);
        let mu = num(l.get("mu").unwrap());
        let pt = num(&arr(l.get("point").unwrap())[0]);
        let pos = |name: &str| {
            let b = arr(doc.get("bodies").unwrap())
                .iter()
                .find(|b| b.get("name").and_then(Json::as_str) == Some(name))
                .unwrap();
            let p = arr(b.get("position").unwrap());
            (num(&p[0]), num(&p[2]))
        };
        let (wheel, pawl) = (pos("Wheel"), pos("Pawl"));
        let mut least = f64::INFINITY;
        for k in 0..=super::SAMPLES {
            let qa = x1 + (x2 - x1) * k as f64 / super::SAMPLES as f64;
            let qb = y1 + fp * (qa - x1);
            let rb = (pt * qb.cos(), pt * qb.sin());
            let p = (pawl.0 + rb.0, pawl.1 + rb.1);
            let ra = (p.0 - wheel.0, p.1 - wheel.1);
            let (e, u) = ((-rb.1, rb.0), (-ra.1, ra.0));
            let t = (fp * e.0 - u.0, fp * e.1 - u.1);
            let phi = (e.0 * t.0 + e.1 * t.1)
                .abs()
                .atan2((e.0 * t.1 - e.1 * t.0).abs());
            least = least.min(phi);
        }
        let jam = jam_angle(mu);
        let (found, notes) = judged("holding");
        assert!(found.is_empty(), "{found:?}");
        let note = notes
            .iter()
            .find(|n| n.starts_with("law pawl: OK, a holding face: piece 1 "))
            .unwrap_or_else(|| panic!("{notes:?}"));
        assert!(
            note.contains(&format!("at least {}", deg(least)))
                && note.contains(&format!("by a margin of {}", deg(least - jam))),
            "{note}: {} and {}",
            deg(least),
            deg(least - jam)
        );
        println!("{note}");
    }

    /// `law/holding_jam` (GitHub #19's minimal: a wheel no drive prescribes
    /// under a step load, its ratchet law's holding face past the jam angle
    /// with mu 0.15): the holding jam WARN in the note's place, its least
    /// pressure angle and margin as the note gave them (84.25 deg, 2.78 deg
    /// past 81.47 deg on 1.23.0, the triage's print); `law/holding_jam_mu0`
    /// (#19's `minimal-mu0`, which runs): neither, a frictionless face being
    /// no holding face.
    #[test]
    fn a_holding_face_a_free_body_a_can_reach_is_warned_in_the_notes_place() {
        let (found, notes) = judged("holding_jam");
        assert_eq!(found.len(), 1, "{found:?}");
        let f = &found[0];
        assert_eq!(
            (f.level, f.region.as_str()),
            (Level::Warn, "law click: holding jam")
        );
        let jam = jam_angle(0.15);
        assert!(
            f.reason.contains("at least 84.25 deg")
                && f.reason.contains(&format!("= {} (mu 0.15)", deg(jam)))
                && f.reason.contains("no drive prescribes Wheel")
                && f.reason.contains("GitHub #19"),
            "{}",
            f.reason
        );
        assert!(
            !notes.iter().any(|n| n.starts_with("law click: OK")),
            "{notes:?}"
        );
        println!(
            "{}\n  -> {}",
            f.reason,
            f.adjustment.as_deref().unwrap_or("")
        );
        let (none, notes) = judged("holding_jam_mu0");
        assert!(none.is_empty(), "{none:?}");
        assert!(
            !notes.iter().any(|n| n.contains("holding face")),
            "{notes:?}"
        );
    }

    /// The two rows of a fixture's first law, (x0, y0) and (x1, y1).
    fn rows(doc: &Json) -> ((f64, f64), (f64, f64)) {
        let rows = arr(law(doc).get("profile").unwrap());
        let (r0, r1) = (arr(&rows[0]), arr(&rows[1]));
        ((num(&r0[0]), num(&r0[1])), (num(&r1[0]), num(&r1[1])))
    }

    /// Rung Z.5, attempt 2 (its first verify's defect 1): the stop's "past
    /// at rest" for a law.  `law/past`, `law_wedge`'s table raised 2 mm
    /// (the follower, at its rest coordinate 0, laid 2 mm into it): REFUSE,
    /// its severity the gap's depth and its adjustment the move up that
    /// seats it, both from the table's first row; `law/past_seated`, raised
    /// half of `STOP_PAST` (the run's own threshold for `law_past`): no law
    /// finding.
    #[test]
    fn a_follower_laid_into_its_table_is_refused_past_at_rest() {
        use involve_geom::consts::STOP_PAST;
        let ((_, y0), _) = rows(&loads(&text("past")).unwrap());
        let (found, _) = judged("past");
        assert_eq!(found.len(), 1, "{found:?}");
        let f = &found[0];
        assert_eq!(
            (f.level, f.region.as_str(), f.body.as_deref()),
            (Level::Refuse, "law incline: past at rest", Some("Follower"))
        );
        assert!((f.severity - y0).abs() <= 1e-15, "{f:?} against {y0}");
        let seat = f.adjustment.as_deref().unwrap();
        assert!(
            seat.starts_with(&format!("move Follower +{}", crate::mm(y0))),
            "{seat}"
        );
        let ((_, y0), _) = rows(&loads(&text("past_seated")).unwrap());
        assert!((y0 - STOP_PAST / 2.0).abs() <= 1e-18, "{y0}");
        let (none, _) = judged("past_seated");
        assert!(none.is_empty(), "{none:?}");
        println!("past: {}\n  -> {seat}", f.reason);
    }

    /// Rung Z.5, attempt 2: the stop's "the drives move it past" has no
    /// case for a law, since the reader refuses one whose follower a drive
    /// gives as it gives its cam: `law_wedge` with its follower held at
    /// rest by an angle table (the wedge's drive would bring its table
    /// into it) is refused by name at the law's `body_b`, before any check.
    #[test]
    fn a_law_with_both_coordinates_driven_is_the_readers_refusal() {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/cases/law_wedge/scene.json");
        // on one line (`json.dumps`'s defaults): rung AN.6 wrote the case a field to a line
        let doc = loads(&std::fs::read_to_string(p).unwrap()).unwrap();
        let text = involve_scene::json::dumps(&doc, &involve_scene::json::DumpOptions::compact());
        let drive = r#""drives": [{"body": "Wedge""#;
        assert!(text.contains(drive), "the case's drive");
        let held = text.replace(
            drive,
            r#""drives": [{"body": "Follower", "type": "angle", "angle": [[0, 0], [2.5, 0]]}, {"body": "Wedge""#,
        );
        let refused = Scene::parse(&held, None).and_then(|sc| sc.validate().map(|()| sc));
        let Err(e) = refused else {
            panic!("not refused")
        };
        let e = format!("{e:?}");
        assert!(
            e.contains("\"laws[0](incline).body_b\"")
                && e.contains("at most one of the two coordinates given by a drive"),
            "{e}"
        );
    }

    /// The jam's wording follows the sense (attempt 1's verify, minor note
    /// 4): `law/jam_down`, `law/jam` mirrored (sense `<=`, its table
    /// negated), is refused at the same pressure angle with the follower
    /// pushed down its table.
    #[test]
    fn a_mirrored_jam_is_refused_with_the_follower_pushed_down() {
        let (up, _) = judged("jam");
        let (down, _) = judged("jam_down");
        assert_eq!((up.len(), down.len()), (1, 1), "{up:?} {down:?}");
        assert_eq!(down[0].level, Level::Refuse);
        assert!(
            up[0].reason.contains("up its table (the sense >=)"),
            "{up:?}"
        );
        assert!(
            down[0].reason.contains("down its table (the sense <=)"),
            "{down:?}"
        );
        assert!((up[0].severity - down[0].severity).abs() <= 1e-15);
    }
}
