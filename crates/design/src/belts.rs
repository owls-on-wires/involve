//! `belt` (rung AB.5, 1.18.0's item 4): each closed cord's grip, at rest,
//! against the torque its motor can put on it.
//!
//! A belt drives while the tension ratio across its binding pulley stays
//! within the capstan law's `e = e^(mu theta)`; the torque it carries at the
//! motor's pulley is `r_m dT`, `dT` the tension difference across it
//! (AB.0-derive section 7, verified there).  The check reads the lay: each
//! wrap's `theta` at rest, the segments' rest lengths `L0_j` (`L` their
//! sum) and the tension the belt is laid at, and judges
//!
//! - **fixed centres** (no pulley's centre moves): `sum L0_j T_j` is the
//!   lay's `S0 = sum L0_j T0_j` whatever the pulleys' angles (the closed
//!   path's length does not change), so with the tight side's rest length
//!   `L_t` at `T1 = e T2` and the rest at `T2`,
//!   `dT = (e - 1) S0 / (L + L_t (e - 1))`; for two pulleys at one
//!   pretension T0 that is Shigley's `2 T0 (e - 1) / (e + 1)`;
//! - **a tensioner** (one free pulley whose centre moves on one free
//!   slide, loaded by `scenario.loads`, gravity and springs): its slide's
//!   balance holds the belt at `T0 = F / c` at the lay (F its force along
//!   the slide, `c = dP/dy` the belt's path length per metre of travel),
//!   and with `kappa = EA c^2 / k` (k the springs' rate along the slide,
//!   kappa infinite for a constant force) the difference is
//!   `dT = T0 (e - 1) / (1 + (e - 1) L_t / (L + kappa))` with the
//!   tensioner on the slack side and
//!   `dT = T0 (e - 1) / (1 + (e - 1) (L_t + kappa) / (L + kappa))` on the
//!   tight side.
//!
//! The drive is the motor's stall torque times its duty's largest |u| each
//! way it turns, capped by its `torque_limit`; the tight side under a
//! positive torque is the motor's segment that its pulley's turn lengthens
//! (`d ell / dq > 0`: the pulley winds it in), and a duty of both signs is
//! judged both ways.  The pulleys that carry the difference are the
//! motor's and its load's: a pulley fixed, given by a drive, or with
//! anything on its body besides the belt (a load, a spring, friction, a
//! stop, another cord); a free pulley (a hinge with nothing but its
//! inertia) is an idler, unless the motor's is the only other, when it is
//! the load the belt spins up.  The binding pulley is the one of the two
//! with the smaller `mu theta`; a `teeth` wrap never slips and is left
//! out.
//!
//! REFUSE when the drive is past `r_m dT`, WARN when past
//! `r_m dT / safety_factor` (the owner's ruling 7 (a)).  A loop the
//! derivation does not cover (a via or a drum on it, two motors, more than
//! two pulleys carrying the drive, a pulley's centre moved by a joint
//! other than one tensioner's slide, a tensioner whose slide has friction,
//! a stop, or a load that changes) is not judged, and the report's notes
//! say why.

use involve_geom::num::{V3, dot, norm, scale, sub};
use involve_geom::route::NodeGeom;
use involve_tendon::Model;
use involve_tendon::model::Cable;

use crate::stroke::Stroke;
use crate::{Class, Finding, Findings, Level};

/// The coordinate step of the check's differences (m or rad): a pulley's
/// centre moved by less than [`MOVES`] per unit of a coordinate does not
/// move with it.
const DQ: f64 = 1e-6;

/// The rate (m per m, or m per rad) past which a pulley's centre moves
/// with a coordinate: a centre on its own hinge's axis reads its
/// rounding, about 1e-10 at [`DQ`].
const MOVES: f64 = 1e-6;

/// What a wrap on a belt is to the drive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Role {
    /// The motor's pulley.
    Motor,
    /// Fixed, given by a drive, or loaded: it carries the difference.
    Anchored,
    /// A free hinge with nothing on it but its inertia.
    Free,
    /// The free pulley on the tensioner's slide.
    Tensioner,
}

/// The tensioner of a belt: its node, its slide's coordinate, the tension
/// it holds at the lay (N) and kappa (m; infinite for a constant force).
#[derive(Clone, Copy, Debug)]
struct Tensioner {
    node: usize,
    t0: f64,
    kappa: f64,
}

/// The belt's grip at its motor's pulley each way it is driven, as the
/// check derives it (`Ok`), or why it is not judged (`Err`).
#[derive(Clone, Debug, PartialEq)]
pub struct Grip {
    /// The motor's node.
    pub motor: usize,
    /// The binding pulley's node (the smaller `mu theta` of the motor's and
    /// its load's, a toothed one left out), None where both are toothed.
    pub binding: Option<usize>,
    /// For each sign the motor's duty takes (+1, -1): the drive torque (N
    /// m) and the torque the belt carries at the motor's pulley before it
    /// slips (N m).
    pub ways: Vec<(i8, f64, f64)>,
    /// The tension the belt holds at rest (N): on fixed centres the lay's
    /// `S0 / L` (each segment's tension at its rest length, averaged over
    /// the loop), with a tensioner the `T0 = F / c` its slide holds (rung
    /// AE.6: a grip of 0 is "laid slack" only when this is 0).
    pub tension: f64,
    /// The belt's `mu` at the binding pulley (0 where both are toothed):
    /// at 0, `e = 1` and no tension grips it (rung AE.6).
    pub mu: f64,
}

/// The `belt` class over every closed cord of the stroke's model, at rest.
pub fn check(st: &Stroke, found: &mut Findings, notes: &mut Vec<String>) {
    let md = &st.model;
    for (ci, c) in md.cables.iter().enumerate() {
        if !c.closed {
            continue;
        }
        match grip(st, ci) {
            Err(why) => notes.push(format!("belt {}: its grip is not judged: {why}", c.name)),
            Ok(None) => {}
            Ok(Some(g)) => judge(md, c, &g, found),
        }
    }
}

/// The findings of one belt's [`Grip`].
fn judge(md: &Model, c: &Cable, g: &Grip, found: &mut Findings) {
    let Some(b) = g.binding else { return };
    let motor_body = md.bodies[c.nodes[g.motor].body].name.as_str();
    let bind_body = md.bodies[c.nodes[b].body].name.as_str();
    let region = format!("{}/node {b}", c.name);
    let sf = c.sf;
    for &(sign, drive, cap) in &g.ways {
        let ratio = drive / cap;
        let way = if sign > 0 { "forward" } else { "backward" };
        // the grip is proportional to the tension the belt holds at rest, so the factor that
        // clears the finding (and its safety_factor) is the drive over the grip, times sf; a grip
        // of 0 is told by its cause (rung AE.6, AB.5's note 6): no tension at rest (laid slack),
        // or no friction at the binding pulley (mu 0, so e = 1 and no tension grips it), where
        // it said "laid slack" for both
        let frictionless = cap <= 0.0 && g.tension > 0.0 && g.mu <= 0.0;
        let need = if cap > 0.0 {
            format!(
                "the belt's tension at rest (its pretension, or its tensioner's force) times at \
                 least {:.4}, more wrap or friction at {bind_body}",
                drive * sf / cap
            )
        } else if g.tension <= 0.0 {
            format!(
                "a tension at rest: the belt is laid slack (a pretension, or a tensioner), more \
                 wrap or friction at {bind_body}"
            )
        } else if frictionless {
            format!(
                "friction at {bind_body}: the belt's mu there is 0, so e = 1 and its tension at \
                 rest ({:.4} N) grips nothing (a `friction` pair of the belt's material and \
                 {bind_body}'s with mu > 0)",
                g.tension
            )
        } else {
            format!("more wrap or friction at {bind_body}: its mu theta at rest is 0")
        };
        let level = if drive > cap {
            Level::Refuse
        } else if drive > cap / sf {
            Level::Warn
        } else {
            continue;
        };
        let reason = format!(
            "the motor on {motor_body} drives {way} up to {drive:.9} N m and the belt grips \
             {bind_body} for {cap:.9} N m at the motor's pulley before it slips (the capstan \
             limit at rest{}){}",
            if level == Level::Warn {
                format!(", within its safety_factor {sf} of it")
            } else {
                String::new()
            },
            if frictionless {
                format!(": no friction at {bind_body}, its mu 0, e = 1")
            } else {
                String::new()
            }
        );
        found.add(
            Finding::new(level, Class::Belt, region.clone(), reason)
                .cable(&c.name)
                .body(bind_body)
                .adjust(format!("{need}, or a toothed pulley"))
                .severity(ratio),
        );
    }
}

/// Each body's coordinate is free: no drive, no motor.
fn free(md: &Model, i: usize) -> bool {
    md.pres[i].is_none() && md.motor[i].is_none()
}

/// Whether anything but the belt's own node acts on body `b`: a load, a
/// spring, a joint spring, friction, a stop, a contact, a law, a coupling,
/// a loop or another cord's node (or a second node of this one).
fn loaded(md: &Model, b: usize, ci: usize, k: usize) -> bool {
    let dof = md.bodies[b].dof();
    md.loads.iter().any(|l| l.body == b)
        || md.springs.iter().any(|s| s.a == b || s.b == Some(b))
        || md.joint_springs.iter().any(|s| s.body == b)
        || md
            .fric
            .iter()
            .any(|f| (f.body == b || f.parent == Some(b)) && (f.mu > 0.0 || f.drag > 0.0))
        || md.stops.iter().any(|s| s.a == b || s.b == b)
        || md.contacts.iter().any(|s| s.a == b || s.b == b)
        || md.laws.iter().any(|l| l.bodies.0 == b || l.bodies.1 == b)
        || dof.is_some_and(|i| md.couplings.iter().any(|cp| cp.a == i || cp.b == i))
        || md.cables.iter().enumerate().any(|(cj, cab)| {
            cab.nodes
                .iter()
                .enumerate()
                .any(|(kk, n)| n.body == b && (cj, kk) != (ci, k))
        })
}

/// The world place of each node's centre (a wrap's) at the coordinates q.
fn centres(md: &Model, c: &Cable, q: &[f64]) -> Vec<V3> {
    let joints = md.tree.at(q);
    c.nodes
        .iter()
        .map(|n| {
            let p = match &n.geom {
                NodeGeom::Wrap { circle, .. } | NodeGeom::Drum { circle, .. } => circle.c,
                NodeGeom::End { p, .. } | NodeGeom::Via { p, .. } => *p,
            };
            joints.poses[n.body].point(p)
        })
        .collect()
}

/// `q` with coordinate i moved by d.
fn moved(q: &[f64], i: usize, d: f64) -> Vec<f64> {
    let mut x = q.to_vec();
    x[i] += d;
    x
}

/// The belt's grip (module doc), None where no motor turns any of its
/// pulleys (a drive given by an angle or a velocity gives whatever torque
/// it takes, so nothing is judged), or why the derivation does not cover
/// it.
///
/// # Errors
///
/// The reason the loop is not judged, in words.
#[expect(
    clippy::too_many_lines,
    clippy::many_single_char_names,
    reason = "the roles, the tensioner, then the limit, in the derivation's order and symbols"
)]
pub fn grip(st: &Stroke, ci: usize) -> Result<Option<Grip>, String> {
    let md = &st.model;
    let c = &md.cables[ci];
    let rest = &st.poses[0];
    let geo = &rest.geo[ci];
    let q0 = &rest.q;
    let n = c.nodes.len();
    let name = |k: usize| md.bodies[c.nodes[k].body].name.clone();
    if let Some(k) = (0..n).find(|&k| c.types[k] != "wrap") {
        return Err(format!(
            "node {k} on {} is a {}, and the derivation covers a loop of wraps alone",
            name(k),
            c.types[k]
        ));
    }
    // each node's coordinates that move its centre
    let c0 = centres(md, c, q0);
    let mut moves: Vec<Vec<usize>> = vec![Vec::new(); n];
    for i in 0..md.nq() {
        let ci1 = centres(md, c, &moved(q0, i, DQ));
        for k in 0..n {
            if norm(sub(ci1[k], c0[k])) / DQ > MOVES {
                moves[k].push(i);
            }
        }
    }
    // the roles
    let mut roles = Vec::with_capacity(n);
    let mut tensioner = None;
    for (k, mv) in moves.iter().enumerate() {
        let b = c.nodes[k].body;
        let dof = md.bodies[b].dof();
        let role = match dof {
            Some(i) if md.motor[i].is_some() && md.pres[i].is_none() => Role::Motor,
            Some(i) if free(md, i) && !md.bodies[b].is_slide() && !loaded(md, b, ci, k) => {
                if mv.iter().any(|&j| j != i) {
                    Role::Tensioner
                } else {
                    Role::Free
                }
            }
            _ => Role::Anchored,
        };
        let own = |j: usize| dof == Some(j) && !md.bodies[b].is_slide();
        if role != Role::Tensioner && mv.iter().any(|&j| !own(j)) {
            return Err(format!(
                "the centre of node {k} on {} moves with {}'s joint, and the derivation covers \
                 pulleys on fixed centres and one free pulley on a tensioner's slide",
                name(k),
                md.bodies[md.dofs[mv[0]]].name
            ));
        }
        if role == Role::Tensioner {
            if tensioner.is_some() {
                return Err(
                    "two pulleys move on slides: the derivation covers one tensioner".into(),
                );
            }
            tensioner = Some(k);
        }
        roles.push(role);
    }
    let motors: Vec<usize> = (0..n).filter(|&k| roles[k] == Role::Motor).collect();
    let m = match motors.as_slice() {
        [] => return Ok(None),
        [m] => *m,
        _ => {
            return Err(format!(
                "{} motors turn its pulleys, and the derivation covers one",
                motors.len()
            ));
        }
    };
    let anchored: Vec<usize> = (0..n).filter(|&k| roles[k] == Role::Anchored).collect();
    let load = match anchored.as_slice() {
        [a] => *a,
        [] => {
            let free: Vec<usize> = (0..n).filter(|&k| roles[k] == Role::Free).collect();
            match free.as_slice() {
                [f] => *f,
                [] => return Err("no pulley but the motor's takes the drive".into()),
                _ => {
                    return Err(format!(
                        "{} free pulleys share the motor's drive, and the derivation covers \
                         one load",
                        free.len()
                    ));
                }
            }
        }
        _ => {
            return Err(format!(
                "{} pulleys besides the motor's carry the drive, and the derivation covers one",
                anchored.len()
            ));
        }
    };
    // the binding pulley: the smaller mu theta of the two, a toothed one left out
    let grip_of = |k: usize| c.mu[k] * geo.theta[k].max(0.0);
    let binding = [m, load]
        .into_iter()
        .filter(|&k| !c.teeth[k])
        .min_by(|&a, &b| grip_of(a).total_cmp(&grip_of(b)));
    let Some(bind) = binding else {
        return Ok(Some(Grip {
            motor: m,
            binding: None,
            ways: Vec::new(),
            tension: 0.0,
            mu: 0.0,
        }));
    };
    let e = grip_of(bind).exp();
    // the rest lengths, and the tight side under a positive drive: the motor's segment its
    // pulley's turn lengthens (d ell / dq > 0), and the segments from it round to the load
    let l0: Vec<f64> = (0..n).map(|j| c.s_lay[j + 1] - c.s_lay[j]).collect();
    let total: f64 = l0.iter().sum();
    let im = md.bodies[c.nodes[m].body].dof().unwrap_or(0);
    let before = (m + n - 1) % n;
    let tight_before = geo.g_row(before)[im] > 0.0;
    // the segments between the motor and the load on each side: `back`, from the load forward
    // to the motor (the segments before the motor); `ahead`, from the motor forward to the load
    let back: Vec<usize> = std::iter::successors(Some(load), |&j| Some((j + 1) % n))
        .take_while(|&j| j != m)
        .collect();
    let ahead: Vec<usize> = std::iter::successors(Some(m), |&j| Some((j + 1) % n))
        .take_while(|&j| j != load)
        .collect();
    // a run's nodes strictly inside it: those after its first segment's start
    let inside = |run: &[usize], k: usize| run.iter().skip(1).any(|&j| j == k);
    let tens = match tensioner {
        None => None,
        Some(k) => Some(tensioner_of(st, ci, k)?),
    };
    let s0: f64 = (0..n).map(|j| l0[j] * (c.ea * c.eps0[j]).max(0.0)).sum();
    let mut ways = Vec::new();
    let mut signs = Vec::new();
    let mot = md.motor[im]
        .as_ref()
        .ok_or("the motor's pulley has no motor")?;
    match &mot.duty {
        Some((_, u)) if !u.is_empty() => {
            let up = u.iter().copied().fold(0.0f64, f64::max);
            let down = u.iter().copied().fold(0.0f64, f64::min);
            if up > 0.0 {
                signs.push((1i8, up));
            }
            if down < 0.0 {
                signs.push((-1i8, -down));
            }
        }
        _ => signs.push((1, 1.0)),
    }
    for (sign, u) in signs {
        let mut drive = mot.stall * u;
        if let Some(cap) = mot.torque_limit {
            drive = drive.min(cap);
        }
        let tight_is_back = tight_before == (sign > 0);
        let run: &[usize] = if tight_is_back { &back } else { &ahead };
        let lt: f64 = run.iter().map(|&j| l0[j]).sum();
        let dt = match tens {
            None => (e - 1.0) * s0 / (total + lt * (e - 1.0)),
            Some(tn) => {
                let on_tight = inside(run, tn.node);
                if tn.kappa.is_infinite() {
                    if on_tight {
                        tn.t0 * (1.0 - 1.0 / e)
                    } else {
                        tn.t0 * (e - 1.0)
                    }
                } else if on_tight {
                    tn.t0 * (e - 1.0) / (1.0 + (e - 1.0) * (lt + tn.kappa) / (total + tn.kappa))
                } else {
                    tn.t0 * (e - 1.0) / (1.0 + (e - 1.0) * lt / (total + tn.kappa))
                }
            }
        };
        let r_m = c.nodes[m].circle().map_or(0.0, |cc| cc.r);
        ways.push((sign, drive, r_m * dt.max(0.0)));
    }
    // the tension at rest the grip scales with (rung AE.6): the tensioner's, or the lay's mean
    let tension = tens.map_or(s0 / total, |tn| tn.t0);
    Ok(Some(Grip {
        motor: m,
        binding: Some(bind),
        ways,
        tension,
        mu: c.mu[bind],
    }))
}

/// The tensioner at node k (module doc): its slide, the tension its force
/// holds the belt at at the lay, `F / c`, and kappa.
#[expect(
    clippy::many_single_char_names,
    clippy::too_many_lines,
    reason = "the derivation's symbols (the slide's axis u, its force f, c = dP/dy), and its \
              refusals, its force and its rate in its order"
)]
fn tensioner_of(st: &Stroke, ci: usize, k: usize) -> Result<Tensioner, String> {
    let md = &st.model;
    let c = &md.cables[ci];
    let rest = &st.poses[0];
    let q0 = &rest.q;
    let b = c.nodes[k].body;
    let own = md.bodies[b].dof();
    let c0 = centres(md, c, q0);
    let slides: Vec<usize> = (0..md.nq())
        .filter(|&i| Some(i) != own)
        .filter(|&i| norm(sub(centres(md, c, &moved(q0, i, DQ))[k], c0[k])) / DQ > MOVES)
        .collect();
    let [i] = slides.as_slice() else {
        return Err(format!(
            "node {k}'s centre moves with {} joints, and the derivation covers one slide",
            slides.len()
        ));
    };
    let i = *i;
    let sb = md.dofs[i];
    if !md.bodies[sb].is_slide() || !free(md, i) {
        return Err(format!(
            "node {k}'s centre moves with {}'s joint, which is not a free slide",
            md.bodies[sb].name
        ));
    }
    // the slide's axis in the world: the centre's motion per metre
    let u = scale(1.0 / DQ, sub(centres(md, c, &moved(q0, i, DQ))[k], c0[k]));
    // the bodies the slide carries: those whose origin moves with it
    let at = |q: &[f64]| md.tree.at(q).poses;
    let (p0, p1) = (at(q0), at(&moved(q0, i, DQ)));
    let carried: Vec<usize> = (0..md.bodies.len())
        .filter(|&j| norm(sub(p1[j].point([0.0; 3]), p0[j].point([0.0; 3]))) / DQ > MOVES)
        .collect();
    for &j in &carried {
        let nm = &md.bodies[j].name;
        if md
            .fric
            .iter()
            .any(|f| f.body == j && (f.mu > 0.0 || f.drag > 0.0))
        {
            return Err(format!(
                "the tensioner's {nm} has friction, which holds the belt anywhere within its band"
            ));
        }
        if md.stops.iter().any(|s| s.a == j || s.b == j)
            || md.contacts.iter().any(|s| s.a == j || s.b == j)
            || md.laws.iter().any(|l| l.bodies.0 == j || l.bodies.1 == j)
        {
            return Err(format!(
                "the tensioner's {nm} meets a stop, contact or law, which the derivation does \
                 not hold"
            ));
        }
        if md.joint_springs.iter().any(|s| s.body == j) {
            return Err(format!(
                "the tensioner's {nm} has a joint spring, which the derivation does not hold"
            ));
        }
    }
    // its force along the axis at q: the loads at t = 0 (each constant), gravity, the springs
    let mut f_const = 0.0;
    for l in md.loads.iter().filter(|l| carried.contains(&l.body)) {
        let constant =
            l.f.iter()
                .all(|col| col.iter().all(|x| x.to_bits() == col[0].to_bits()));
        if !constant {
            return Err(format!(
                "the load on the tensioner's {} changes over the run",
                md.bodies[l.body].name
            ));
        }
        f_const += dot(l.at(0.0), u);
    }
    for &j in &carried {
        f_const += md.bodies[j].mass * dot(md.g, u);
    }
    // each spring's rest length as the run lays it at rest (`Spring::l0` is the solver's lay's,
    // 0 in a model no solver has laid)
    let l0 = crate::laws::rest_lengths(st, &rest.poses);
    let springs = |q: &[f64]| -> f64 {
        let poses = at(q);
        let mut f = 0.0;
        for (s, &s_l0) in md.springs.iter().zip(&l0) {
            let (ca, cb) = (
                carried.contains(&s.a),
                s.b.is_some_and(|b| carried.contains(&b)),
            );
            if ca == cb {
                continue;
            }
            let pa = poses[s.a].point(s.pa);
            let pb = s.b.map_or(s.pb, |b| poses[b].point(s.pb));
            let d = sub(pb, pa);
            let len = norm(d);
            // the spring's pull on its carried end, along the axis: P (other - carried) / L
            let p = s.k * (len - s_l0);
            let toward = if ca { d } else { scale(-1.0, d) };
            f += p * dot(toward, u) / len;
        }
        f
    };
    let f0 = f_const + springs(q0);
    let rate = -(springs(&moved(q0, i, DQ)) - springs(&moved(q0, i, -DQ))) / (2.0 * DQ);
    // c = dP/dy: the belt's path length per metre of the slide's travel
    let geo = &rest.geo[ci];
    let cc: f64 = (0..c.k).map(|j| geo.g_row(j)[i]).sum::<f64>() / norm(u);
    let ax = norm(u);
    if cc <= 0.0 {
        return Err(format!(
            "the tensioner's travel on {} does not stretch the belt (dP/dy {cc:.4})",
            md.bodies[sb].name
        ));
    }
    if rate < -1e-9 {
        return Err("the tensioner's springs soften along its travel".into());
    }
    // the axis is unit (a slide's coordinate is metres along it); `ax` guards a scaled one
    let t0 = f0 / ax / cc;
    let kappa = if rate.abs() <= 1e-9 {
        f64::INFINITY
    } else {
        c.ea * cc * cc / (rate / (ax * ax))
    };
    Ok(Tensioner { node: k, t0, kappa })
}

#[cfg(test)]
mod tests {
    use super::grip;
    use crate::stroke::Stroke;

    /// A ladder case's scene text, on one line (`json.dumps`'s defaults):
    /// rung AN.6 wrote the cases a field to a line, and the edits below name
    /// a field beside its neighbour.
    fn text(case: &str) -> String {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/cases")
            .join(case)
            .join("scene.json");
        let doc = involve_scene::json::loads(&std::fs::read_to_string(&p).unwrap()).unwrap();
        involve_scene::json::dumps(&doc, &involve_scene::json::DumpOptions::compact())
    }

    /// The stroke of a scene's text.
    fn stroke_of(text: &str) -> Stroke {
        let sc = involve_scene::Scene::parse(text, None).unwrap();
        Stroke::new(&sc).unwrap().unwrap()
    }

    /// A ladder case's stroke.
    fn stroke(case: &str) -> Stroke {
        stroke_of(&text(case))
    }

    /// The sprung tensioner (AB.0-derive section 7): `belt_tensioner` with
    /// each carriage's constant load replaced by a spring along its slide
    /// to a world point 0.1 m beyond it, of rate k and a preload of the
    /// load's force, so the carriage's force at the lay is the same and T0
    /// (its force over c = 2, the idler's two spans along the slide) is
    /// the same 10 N.  kappa = EA c^2 / k, and the slip belt's grip,
    /// driven backward with the idler on the slack side, is `r1 T0 (e - 1)
    /// / (1 + (e - 1) L_t / (L + kappa))`, `L_t` the top span's rest length
    /// (segment 0, Small to Large): between the fixed centres' (kappa 0)
    /// and the constant force's (`r1 T0 (e - 1)`).
    #[test]
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's symbols: k, e, c beside the scene's text"
    )]
    fn a_sprung_tensioners_grip_is_between_the_fixed_centres_and_a_constant_force() {
        let k = 1000.0;
        let mut doc = involve_scene::json::loads(&text("belt_tensioner")).unwrap();
        // the slip carriage's load along its slide (its axis -z): the -z component of its force
        let Some(involve_scene::json::Json::Array(loads)) = doc.get("loads") else {
            panic!("belt_tensioner's loads")
        };
        let force = |l: &involve_scene::json::Json| -> f64 {
            let Some(involve_scene::json::Json::Array(rows)) = l.get("force") else {
                panic!("{l:?}")
            };
            let involve_scene::json::Json::Array(row) = &rows[0] else {
                panic!("{rows:?}")
            };
            -row[3].as_f64().unwrap()
        };
        let load = force(&loads[1]);
        // the loads gone (a top-level section since rung AN.6's version 19), the springs added
        let involve_scene::json::Json::Object(fields) = &mut doc else {
            panic!("belt_tensioner's scene")
        };
        fields.retain(|(key, _)| key != "loads");
        let spring = |name: &str, y: f64| {
            format!(
                r#"{{"name": "{name}", "body_a": "Carriage{name}", "point_a": [0, 0, 0],
                    "point_b": [0.0475, {y}, -0.16], "stiffness": {k}, "preload": {load}}}"#
            )
        };
        assert!(doc.get("springs").is_none(), "belt_tensioner's springs");
        doc.set(
            "springs",
            involve_scene::json::loads(&format!(
                "[{}, {}]",
                spring("Hold", 0.0),
                spring("Slip", 0.05)
            ))
            .unwrap(),
        );
        let t = involve_scene::json::dumps(&doc, &involve_scene::json::DumpOptions::compact());
        let st = stroke_of(&t);
        let md = &st.model;
        let c = &md.cables[1];
        let g = grip(&st, 1).unwrap().unwrap();
        assert_eq!((g.motor, g.binding), (0, Some(0)));
        let [(sign, _, cap)] = g.ways.as_slice() else {
            panic!("{g:?}")
        };
        assert_eq!(*sign, -1);
        // the carriage's and the idler's weight along the slide (-z), and c = 2: the idler's two
        // spans run along its slide
        let mass = |n: &str| md.bodies.iter().find(|b| b.name == n).unwrap().mass;
        let gravity = (mass("CarriageSlip") + mass("IdlerSlip")) * -md.g[2];
        let cc = 2.0;
        let t0 = (load + gravity) / cc;
        let kappa = c.ea * cc * cc / k;
        let e = (c.mu[0] * st.poses[0].geo[1].theta[0]).exp();
        let l0: Vec<f64> = (0..3).map(|j| c.s_lay[j + 1] - c.s_lay[j]).collect();
        let total: f64 = l0.iter().sum();
        let r1 = c.nodes[0].circle().unwrap().r;
        let want = r1 * t0 * (e - 1.0) / (1.0 + (e - 1.0) * l0[0] / (total + kappa));
        let fixed = r1 * t0 * (e - 1.0) / (1.0 + (e - 1.0) * l0[0] / total);
        let soft = r1 * t0 * (e - 1.0);
        println!("sprung: {cap} N m against {want}; fixed centres {fixed}, constant force {soft}");
        assert!((cap - want).abs() <= 1e-9 * want, "{cap} {want}");
        assert!(fixed < *cap && *cap < soft);
    }

    /// `belt_ratio`'s belt: Small's motor, Large a free hinge (the load it
    /// spins up), so Small binds (its mu theta is the smaller) and the
    /// drive is the motor's `torque_limit`, one way (duty 1).
    #[test]
    fn belt_ratios_grip_binds_at_small_and_drives_at_its_torque_limit() {
        let st = stroke("belt_ratio");
        let g = grip(&st, 0).unwrap().unwrap();
        assert_eq!((g.motor, g.binding), (0, Some(0)));
        assert_eq!(g.ways.len(), 1);
        let (sign, drive, cap) = g.ways[0];
        println!("belt_ratio: drive {drive} N m, grip {cap} N m");
        assert_eq!(sign, 1);
        assert!((drive - 0.025).abs() < 1e-15);
        assert!(cap > drive);
    }

    /// GitHub #31's item 23 (rung AJ.13): a belt whose every wrap is
    /// toothed has no binding pulley, so its grip is not judged, and the
    /// class says nothing of it, neither a finding nor a note (model.md's
    /// `belt` bullet states it): `belt_ratio` with both wraps `teeth`.
    #[test]
    fn a_belt_whose_wraps_are_all_toothed_is_not_judged_and_nothing_says_so() {
        let toothed =
            text("belt_ratio").replace("\"radius\": 0.01}", "\"radius\": 0.01, \"teeth\": true}");
        let toothed = toothed.replace("\"radius\": 0.025}", "\"radius\": 0.025, \"teeth\": true}");
        assert_eq!(toothed.matches("\"teeth\": true").count(), 2);
        let st = stroke_of(&toothed);
        let g = grip(&st, 0).unwrap().unwrap();
        assert_eq!((g.binding, g.ways.len()), (None, 0), "{g:?}");
        let (mut found, mut notes) = (crate::Findings::default(), Vec::new());
        super::check(&st, &mut found, &mut notes);
        println!(
            "all toothed: {g:?}; {} findings, notes {notes:?}",
            found.list().len()
        );
        assert!(found.list().is_empty(), "{:?}", found.list());
        assert!(notes.is_empty(), "{notes:?}");
    }
}
