//! The closed loop (rung W.3, goal-v1.13.0's item 1 and item 2's start
//! half): the scene's pins and slots compiled, their rows and Jacobian at a
//! pose, and the checks made once at the start.
//!
//! The bodies stay a tree: each keeps its one coordinate on its own chain,
//! and a loop is closed by force, a multiplier a row whose `J^T lambda`
//! enters the generalized force wherever Q is read (the loop joint of
//! Featherstone's chapter 8, its cut joint the maker's: the pin they
//! declare, never one the program picks).  [`crate::solver`]'s step holds
//! each row at zero as the coupling's equality is held (rung U.3): `phi(q1)
//! / gam`, `gam = h^2 / m_row` (rung AI.6: the largest mass among the free
//! coordinates the row moves; `max(m)` over all until 1.23.1), its columns
//! `h J / gam` on the free rates and
//! `-J_i` on each momentum row (W.0-derive's section 4).
//!
//! - **A pin** makes `body_a`'s `point_a` and `body_b`'s `point_b` one point
//!   in the plane normal to its axis n (declared in `body_a`'s frame, W.0's
//!   finding F3): two rows `phi_j = t_j . (x_a - x_b)`, j = 1, 2, `t1, t2` an
//!   orthonormal pair normal to n made once at the scene's pose.  A planar
//!   loop never turns n (every hinge about it, every slide across it, which
//!   [`build`] holds), so a fixed pair is exact and the Jacobian has no
//!   turning term: `t_j . (col_a(x_a) - col_b(x_b))`, each body's velocity at
//!   its own point, exact while Newton has the pin open.  The third row, `n .
//!   (x_a - x_b)`, is zero at every pose of a planar loop (W.0-derive's
//!   section 5): formed, it would make every step singular, so it is not.
//! - **A slot** holds `body_a`'s `point_a` on the line of `body_b` through
//!   `line_point` along `line_dir`: one row `phi = m . (x_a - x_l)`, `m = R_b
//!   unit(axis x line_dir)` turning with b.  Its turning term cancels exactly
//!   (W.0-derive's section 4: b's velocity at `x_a` is its velocity at `x_l`
//!   plus `s x (x_a - x_l)`), leaving `m . (col_a(x_a) - col_b(x_a))`, the
//!   stop's form.
//!
//! The multipliers are the reactions: a pin's `lp_1 t1 + lp_2 t2` is the
//! force on `body_a` at its point (its negative on `body_b`), a slot's `lp
//! m` likewise ([`Loop::force`]).
//!
//! At the start ([`build`], from [`crate::Model::new`]) a scene is refused by
//! name for: a spatial loop (a joint on either body's chain turning about
//! another axis than the loop's, or sliding along it: the owner's ruling 7
//! (a), the more-joints batch's); a loop whose rows lose rank at the scene's
//! pose, a change point at rest (the parallelogram laid flat: ruling 2 (a));
//! two loops closing one loop in one plane, a redundant pin, named with the
//! pair; and (from [`crate::Model::new`], [`refuse_looped_mu`]) a `mu` on a
//! joint a loop's rows move (ruling 6 (a): the bound's normal force reads the
//! cords, gravity and the loads on the body, not the pin's reaction; a drag
//! is the same in a loop, so it is taken).

use involve_geom::chain::{Joints, Tree};
use involve_geom::num::{V3, add, cross, dot, norm, scale, sub};
use involve_geom::pose::Joint;
use involve_scene::validate::PIN_GAP;

use crate::Error;
use crate::model::{Body, Fric};

/// What closes a loop: a pin's two directions or a slot's normal.
#[derive(Clone, Debug)]
pub enum Closes {
    /// A pin: its two directions normal to its axis, in the world, fixed
    /// for the run.
    Pin {
        /// `t1`, `t2`.
        t: [V3; 2],
    },
    /// A slot: its line's point and the line's normal in the plane, both in
    /// `body_b`'s frame.
    Slot {
        /// The line's point (`line_point`).
        line_point: V3,
        /// `unit(axis x line_dir)` in `body_b`'s frame.
        m: V3,
        /// `unit(line_dir)` in `body_b`'s frame.
        d: V3,
    },
}

/// One compiled pin or slot (rung W.3).
#[derive(Clone, Debug)]
pub struct Loop {
    /// The scene's name.
    pub name: String,
    /// Where the scene has it: `tendons.pins[k]` or `tendons.slots[k]`.
    pub at: String,
    /// `body_a`'s index.
    pub a: usize,
    /// `point_a`, `body_a`'s frame.
    pub pa: V3,
    /// `body_b`'s index.
    pub b: usize,
    /// A pin's `point_b` (`body_b`'s frame); unused for a slot.
    pub pb: V3,
    /// The pin's two directions or the slot's line.
    pub closes: Closes,
    /// The loop's axis in the world at the scene's pose, unit.
    pub n: V3,
}

impl Loop {
    /// How many rows it has: 2 a pin, 1 a slot.
    #[must_use]
    pub fn rows(&self) -> usize {
        match self.closes {
            Closes::Pin { .. } => 2,
            Closes::Slot { .. } => 1,
        }
    }

    /// Its directions at `joints` (each row's, in the world): a pin's fixed
    /// pair, a slot's normal turned with `body_b`.
    fn dirs(&self, joints: &Joints) -> Vec<V3> {
        match &self.closes {
            Closes::Pin { t } => t.to_vec(),
            Closes::Slot { m, .. } => vec![joints.poses[self.b].dir(*m)],
        }
    }

    /// The point each body's velocity is read at, and the world point the
    /// residual measures from on `body_b` (a pin's `x_b`, a slot's `x_l`).
    fn points(&self, joints: &Joints) -> (V3, V3, V3) {
        let xa = joints.poses[self.a].point(self.pa);
        match &self.closes {
            Closes::Pin { .. } => {
                let xb = joints.poses[self.b].point(self.pb);
                (xa, xb, xb)
            }
            Closes::Slot { line_point, .. } => (xa, xa, joints.poses[self.b].point(*line_point)),
        }
    }

    /// The force its multipliers `lp` (one a row) put on `body_a` at its
    /// point, world (N); its negative is on `body_b`.
    #[must_use]
    pub fn force(&self, joints: &Joints, lp: &[f64]) -> V3 {
        self.dirs(joints)
            .iter()
            .zip(lp)
            .fold([0.0; 3], |f, (d, &l)| add(f, scale(l, *d)))
    }

    /// The world points its force acts at, at `joints` (rung AA.3, the
    /// joints' reactions): [`Loop::force`] on `body_a` at `x_a`, its negative
    /// on `body_b` at the point whose velocity the row reads there (a pin's
    /// `x_b`, a slot's `x_a`: the row's column on `body_b`, so the pass
    /// resolves the force the step solved with).
    #[must_use]
    pub fn force_points(&self, joints: &Joints) -> (V3, V3) {
        let (xa, xb, _) = self.points(joints);
        (xa, xb)
    }

    /// The world points a row reads at `joints`: `x_a` and the residual's
    /// point on `body_b` (for a row's reach from the positions).
    #[must_use]
    pub fn ends(&self, joints: &Joints) -> (V3, V3) {
        let (xa, _, xr) = self.points(joints);
        (xa, xr)
    }
}

/// Every loop's rows at `joints`: their residuals (m, one a row, the loops'
/// order) and their Jacobian, rows x `nq` (row-major), through
/// [`involve_geom::chain::Kin::each_col`] on both bodies (the module doc).
#[must_use]
pub fn rows(loops: &[Loop], tree: &Tree, joints: &Joints, nq: usize) -> (Vec<f64>, Vec<f64>) {
    rows_of(&loops.iter().collect::<Vec<_>>(), tree, joints, nq)
}

/// [`rows`] of some of the loops.
fn rows_of(loops: &[&Loop], tree: &Tree, joints: &Joints, nq: usize) -> (Vec<f64>, Vec<f64>) {
    let n: usize = loops.iter().map(|l| l.rows()).sum();
    let mut phi = Vec::with_capacity(n);
    let mut jac = vec![0.0; n * nq];
    let kin = tree.kin(joints);
    let mut row = 0;
    for lp in loops {
        let (xa, xb, xr) = lp.points(joints);
        for d in lp.dirs(joints) {
            phi.push(dot(d, sub(xa, xr)));
            let j = &mut jac[row * nq..(row + 1) * nq];
            kin.each_col(lp.a, xa, &mut |i, c| j[i] += dot(d, c));
            kin.each_col(lp.b, xb, &mut |i, c| j[i] -= dot(d, c));
            row += 1;
        }
    }
    (phi, jac)
}

/// The coordinates a loop's rows can read: every coordinate on either
/// body's chain, as (its body, its index), the chain's order, a body on
/// both chains once.
fn coords(lp: &Loop, tree: &Tree) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = Vec::new();
    for &body in tree.chain(lp.a).iter().chain(tree.chain(lp.b)) {
        if let Some(i) = tree.frames()[body].dof
            && !out.iter().any(|&(_, j)| j == i)
        {
            out.push((body, i));
        }
    }
    out
}

/// A joint's place in the world at the pose: a hinge's pivot, a slide's
/// frame origin.
fn joint_at(tree: &Tree, joints: &Joints, body: usize) -> V3 {
    if joints.pivot.is_empty() {
        tree.frames()[body].p0
    } else {
        joints.pivot[body]
    }
}

/// A joint's axis in the world at the pose.
fn axis_at(tree: &Tree, joints: &Joints, body: usize) -> V3 {
    if joints.axis.is_empty() {
        tree.frames()[body].axis
    } else {
        joints.axis[body]
    }
}

/// A loop's span L (m; W.0-derive's section 8): the largest distance at the
/// pose from a joint of its coordinates to its point `x_a`, at least
/// `eps_p` (`PIN_GAP`'s top), so the bounds below are finite.
fn span(lp: &Loop, tree: &Tree, joints: &Joints) -> f64 {
    let xa = joints.poses[lp.a].point(lp.pa);
    coords(lp, tree)
        .iter()
        .map(|&(body, _)| norm(sub(xa, joint_at(tree, joints, body))))
        .fold(PIN_GAP.hi, f64::max)
}

/// The singular bound `sigma_s` = sqrt(`eps_p` / L) of a loop whose span is
/// `span` (the owner's ruling 3 (a), W.0-derive's section 9): near a simple
/// dead point the closure is quadratic in the distance alpha from it, L
/// alpha^2, so a pose within `eps_p` of it cannot be told from it at the
/// scene's precision; the least singular value of the rows (hinge columns
/// over L, so dimensionless) falls as alpha there.
#[must_use]
pub fn singular_bound(span: f64) -> f64 {
    (PIN_GAP.hi / span).sqrt()
}

/// The scene's pins and slots compiled and checked at the scene's pose
/// (`tree` at q = 0), pins first: refused by name for a spatial loop, a
/// change point at rest or a redundant pin (the module doc).
///
/// # Errors
///
/// Any of those, naming the pin or slot (and for a redundant one, the
/// pair).
pub fn build(
    td: &involve_scene::tendons::Tendons,
    bodies: &[Body],
    tree: &Tree,
) -> Result<Vec<Loop>, Error> {
    // every coordinate, a joint of more than one's each (rung AC.4)
    let nq = bodies.iter().map(|b| b.frame.joint.n()).sum();
    let joints = tree.at(&vec![0.0; nq]);
    // the reader's form (rung AK.10): the field's path, what it holds, and the fix
    let index = |at: &str, side: &str, name: &str| {
        bodies.iter().position(|b| b.name == name).ok_or_else(|| {
            crate::refuse(
                format!("{at}.{side}"),
                format!("{name:?}"),
                "the name of a body of the scene",
                format!(
                    "set `{side}` to one of the scene's bodies: {}",
                    crate::at::names(bodies.iter().map(|b| b.name.as_str()))
                ),
            )
        })
    };
    let unit = |at: &str, field: &str, v: V3| {
        involve_geom::pose::unit(v).ok_or_else(|| {
            crate::refuse(
                format!("{at}.{field}"),
                format!("{v:?}"),
                "a direction, not zero",
                format!("set `{field}` to a direction of length above zero"),
            )
        })
    };
    let mut loops = Vec::new();
    for (k, p) in td.pins.iter().enumerate() {
        let at = format!("tendons.pins[{k}]({})", p.name);
        let (a, b) = (
            index(&at, "body_a", &p.body_a)?,
            index(&at, "body_b", &p.body_b)?,
        );
        let n = unit(&at, "axis", joints.poses[a].dir(p.axis))?;
        // t1 = unit(n x e_k), e_k the world axis of n's smallest component (never parallel to
        // it), t2 = n x t1
        let mut e = [0.0; 3];
        let small = (0..3)
            .min_by(|&i, &j| n[i].abs().total_cmp(&n[j].abs()))
            .unwrap_or(0);
        e[small] = 1.0;
        let t1 = unit(&at, "axis", cross(n, e))?;
        loops.push(Loop {
            name: p.name.clone(),
            at,
            a,
            pa: p.point_a,
            b,
            pb: p.point_b,
            closes: Closes::Pin {
                t: [t1, cross(n, t1)],
            },
            n,
        });
    }
    for (k, s) in td.slots.iter().enumerate() {
        let at = format!("tendons.slots[{k}]({})", s.name);
        let (a, b) = (
            index(&at, "body_a", &s.body_a)?,
            index(&at, "body_b", &s.body_b)?,
        );
        let axis = unit(&at, "axis", s.axis)?;
        let line = unit(&at, "line_dir", s.line_dir)?;
        let across = cross(axis, line);
        if norm(across) <= f64::EPSILON {
            return Err(crate::refuse(
                format!("{at}.axis"),
                format!("axis {:?} along line_dir {:?}", s.axis, s.line_dir),
                "an axis across the slot's line (axis x line_dir not zero: the slot's one row is \
                 normal to both)",
                "set `axis` to the loop's axis, normal to the plane the slot's `line_dir` lies in",
            ));
        }
        loops.push(Loop {
            name: s.name.clone(),
            at,
            a,
            pa: s.point_a,
            b,
            pb: s.line_point,
            closes: Closes::Slot {
                line_point: s.line_point,
                m: scale(1.0 / norm(across), across),
                d: line,
            },
            n: joints.poses[b].dir(axis),
        });
    }
    for lp in &loops {
        planar(lp, bodies, tree, &joints)?;
    }
    rank(&loops, bodies, tree, &joints)?;
    Ok(loops)
}

/// A loop is planar (the owner's ruling 7 (a), W.0's finding F4): every
/// coordinate on either body's chain a hinge whose world axis is within
/// `eps_p / (2 L)` rad of the loop's axis n, either sense, or a slide whose
/// axis is within that of normal to n, and a slot's line within that of
/// normal to n, so that over the loop's span the out-of-plane excursion
/// stays under `eps_p` and the third row is zero (the module doc).
#[expect(
    clippy::neg_cmp_op_on_partial_ord,
    reason = "a negated comparison refuses a NaN angle too"
)]
fn planar(lp: &Loop, bodies: &[Body], tree: &Tree, joints: &Joints) -> Result<(), Error> {
    let l = span(lp, tree, joints);
    let tol = PIN_GAP.hi / (2.0 * l);
    let refuse = |what: String| {
        crate::refuse(
            &lp.at,
            format!(
                "{what}: a spatial loop (a pin of three rows, a spherical joint) waits for a later \
                 batch (more joints)"
            ),
            format!(
                "a planar loop (every joint on {}'s and {}'s chains a hinge about the loop's axis \
                 or a slide across it, within eps_p / (2 L) = {tol:e} rad, L = {l} m its span)",
                bodies[lp.a].name, bodies[lp.b].name
            ),
            format!(
                "write every hinge's `axis` on the two chains parallel to the loop's `axis` {:?} \
                 in the world and every slide's across it, or close the loop with other bodies",
                lp.n
            ),
        )
    };
    for (body, _) in coords(lp, tree) {
        let u = axis_at(tree, joints, body);
        let (off, kind) = match tree.frames()[body].joint {
            Joint::Hinge => (norm(cross(u, lp.n)).asin(), "hinge"),
            Joint::Slide => (dot(u, lp.n).abs().asin(), "slide"),
            Joint::Fixed => continue,
            // a screw turns as it travels along its axis: no planar loop's joint (rung X.3),
            // named as a spatial joint, with no angle (rung X.4, X.3's verifier's note 5: its
            // message read "inf rad off the loop's axis", a sentinel)
            Joint::Screw(_) => {
                return Err(refuse(format!(
                    "body {}'s screw (its axis {u:?}), which travels along its axis as it turns \
                     about it, a spatial joint",
                    bodies[body].name
                )));
            }
            // a joint of more than one coordinate turns or travels out of any one plane: a
            // spatial joint, refused as the screw is (rung AC.3, the owner's ruling of
            // 2026-12-07; the tendon model refuses each kind by name before a loop is read)
            Joint::Cylindrical | Joint::Universal | Joint::Ball | Joint::Free => {
                return Err(refuse(format!(
                    "body {}'s {} joint, which has {} coordinates, a spatial joint",
                    bodies[body].name,
                    match tree.frames()[body].joint {
                        Joint::Cylindrical => "cylindrical",
                        Joint::Universal => "universal",
                        Joint::Ball => "ball",
                        _ => "free",
                    },
                    tree.frames()[body].joint.n()
                )));
            }
        };
        if !(off <= tol) {
            return Err(refuse(format!(
                "body {}'s {kind} axis {u:?} {off:e} rad off the loop's axis {:?}",
                bodies[body].name, lp.n
            )));
        }
    }
    if let Closes::Slot { d, .. } = &lp.closes {
        // the line in the plane: its direction in the world normal to the loop's axis
        let off = dot(joints.poses[lp.b].dir(*d), lp.n).abs().asin();
        if !(off <= tol) {
            return Err(refuse(format!("its line {off:e} rad off the plane")));
        }
    }
    Ok(())
}

/// The least singular value of the rows `jac` (rows x nq) over the columns
/// `cols` (a coordinate each, a hinge's divided by `span`), 0 where there
/// are more rows than columns.
fn least_singular(jac: &[f64], nq: usize, cols: &[(usize, f64)]) -> f64 {
    let rows = jac.len() / nq.max(1);
    if rows > cols.len() || rows == 0 {
        return if rows == 0 { f64::INFINITY } else { 0.0 };
    }
    let m =
        nalgebra::DMatrix::from_fn(rows, cols.len(), |r, c| jac[r * nq + cols[c].0] * cols[c].1);
    m.singular_values()
        .iter()
        .copied()
        .fold(f64::INFINITY, f64::min)
}

/// The rows' rank at the scene's pose (item 2, the owner's ruling 2 (a);
/// W.0-derive's sections 8 and 9): the least singular value of the stacked
/// rows over every loop coordinate (hinge columns over the largest span L),
/// against `sigma_s` = sqrt(`eps_p` / L), a loop added at a time.  A loop
/// whose own rows fall under it is at a change point at rest (two branches
/// meet, the motion undetermined); a loop whose own rows are regular but
/// whose rows with the earlier ones fall under it repeats one of them (two
/// pins closing one loop in one plane), and is refused naming the pair: the
/// first earlier loop whose removal restores the rank.
fn rank(loops: &[Loop], bodies: &[Body], tree: &Tree, joints: &Joints) -> Result<(), Error> {
    if loops.is_empty() {
        return Ok(());
    }
    // every coordinate, a joint of more than one's each (rung AC.4)
    let nq = bodies.iter().map(|b| b.frame.joint.n()).sum();
    let l = loops
        .iter()
        .map(|lp| span(lp, tree, joints))
        .fold(PIN_GAP.hi, f64::max);
    let bound = singular_bound(l);
    let mut cols: Vec<(usize, f64)> = Vec::new();
    for lp in loops {
        for (body, i) in coords(lp, tree) {
            if !cols.iter().any(|&(j, _)| j == i) {
                let w = if tree.frames()[body].joint == Joint::Hinge {
                    1.0 / l
                } else {
                    1.0
                };
                cols.push((i, w));
            }
        }
    }
    cols.sort_by_key(|c| c.0);
    let sigma = |set: &[&Loop]| least_singular(&rows_of(set, tree, joints, nq).1, nq, &cols);
    for (k, lp) in loops.iter().enumerate() {
        let own = sigma(&[lp]);
        if own < bound {
            return Err(crate::refuse(
                &lp.at,
                format!(
                    "{own:e}: at rest on a change point two branches of the mechanism meet and \
                     its motion is not determined (lay the scene off it)"
                ),
                format!(
                    "a loop off a change point at the scene's pose (its rows' least singular \
                     value at least sqrt(eps_p / L) = {bound:e}, L = {l} m)"
                ),
                "lay the scene off the change point: turn a body of the loop a little from its \
                 aligned pose (its position and quaternion), or move a pin's point",
            ));
        }
        let upto: Vec<&Loop> = loops[..=k].iter().collect();
        let all = sigma(&upto);
        if all < bound {
            let pair = (0..k).find(|&j| {
                let rest: Vec<&Loop> = upto
                    .iter()
                    .enumerate()
                    .filter(|&(i, _)| i != j)
                    .map(|(_, x)| *x)
                    .collect();
                sigma(&rest) >= bound
            });
            let with = pair.map_or_else(
                || "the loops before it".to_string(),
                |j| format!("{} ({:?})", loops[j].at, loops[j].name),
            );
            return Err(crate::refuse(
                &lp.at,
                format!(
                    "{:?} and {with} closing one loop in one plane, a redundant pin (their rows' \
                     least singular value {all:e} at the scene's pose, under sqrt(eps_p / L) = \
                     {bound:e})",
                    lp.name
                ),
                "a pin or slot that closes a loop of its own",
                format!("remove one of the pair: {:?} or {with}", lp.name),
            ));
        }
    }
    Ok(())
}

/// A `mu` on a joint a loop's rows move (the owner's ruling 6 (a), W.0's
/// finding F5): the slide's bound and the thrust bearing's read the cords,
/// gravity and the loads on the body (`Solver::set_thrust`, the friction
/// rows' normal force), not a pin's reaction, so the friction would be
/// wrong; refused by name.  A drag is a constant bound, the same in a loop,
/// so it is taken.
///
/// # Errors
///
/// The first such joint, naming its body and the loop.
pub fn refuse_looped_mu(
    loops: &[Loop],
    fric: &[Fric],
    bodies: &[Body],
    tree: &Tree,
    entries: &[involve_scene::tendons::TendonJoint],
) -> Result<(), Error> {
    for fr in fric.iter().filter(|f| f.mu > 0.0) {
        let Some(i) = bodies[fr.body].dof() else {
            continue;
        };
        if let Some(lp) = loops
            .iter()
            .find(|lp| coords(lp, tree).iter().any(|&(_, j)| j == i))
        {
            let name = &bodies[fr.body].name;
            let i = entries.iter().position(|j| &j.body == name).unwrap_or(0);
            return Err(crate::refuse(
                crate::at::tendons("joints", i, name).key("mu"),
                format!("mu {} on joint friction on {name}", fr.mu),
                format!(
                    "no mu on a joint a closed loop moves ({}: its bound reads the forces on the \
                     body, not the loop's reaction)",
                    lp.at
                ),
                "remove `mu`, and give the joint a `drag` (a constant bound, taken in a loop) if \
                 it rubs",
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
pub(crate) mod tests {
    use crate::Error;
    use crate::model::Model;

    /// The linkage the loop's tests run (rung W.3), in the x-z plane, every
    /// hinge about [0, -1, 0]: `Crank` a hinge on the world at the origin,
    /// laid up z to B = (0, 0, `CRANK`); `Coupler` a hinge on the crank at B
    /// (a chain), laid to P; `Rocker` a hinge on the world at (`GROUND`, 0,
    /// 0), laid up z to P = (`GROUND`, 0, `ROCKER`): the pin `knee` joins
    /// the coupler's end to the rocker's at P.  `Peg`, a slide along z at x
    /// = `GROUND` / 2 standing on the coupler's line, rides in the slot
    /// `guide` along the coupler (a slot on a chained body).  `edit` takes
    /// the text and may change it.  The pin and the slot are written one an
    /// entry a line, [`PIN`] and [`SLOT`] (their bodies' laid numbers left
    /// in), so a test adds or drops one whole.
    pub(crate) const CRANK: f64 = 0.03;
    pub(crate) const GROUND: f64 = 0.06;
    pub(crate) const ROCKER: f64 = 0.05;

    pub(crate) const PIN: &str = "{\"name\": \"knee\", \"body_a\": \"Coupler\", \"point_a\": [DX, 0, DZ], \"body_b\": \"Rocker\", \"point_b\": [0, 0, R], \"axis\": [0, -1, 0]}";
    pub(crate) const SLOT: &str = ", \"slots\": [{\"name\": \"guide\", \"body_a\": \"Peg\", \"point_a\": [0, 0, 0], \"body_b\": \"Coupler\", \"line_point\": [0, 0, 0], \"line_dir\": [DX, 0, DZ], \"axis\": [0, -1, 0]}]";

    pub(crate) fn linkage(edit: &dyn Fn(String) -> String) -> involve_scene::Scene {
        let (c, g, r) = (CRANK, GROUND, ROCKER);
        // the coupler's line from B to P, and the peg on it halfway along x
        let (dx, dz) = (g, r - c);
        let peg_z = c + dz / 2.0;
        let body = |name: &str, kind: &str, extra: &str| {
            format!(
                r#"{{"name": "{name}", "kind": "{kind}", {extra} "mass": 0.01,
                    "inertia": [1e-6, 0, 0, 0, 1e-6, 0, 0, 0, 1e-6]}}"#
            )
        };
        let text = format!(
            r#"{{"involve_scene": 19,
             "bodies": [{{"name": "Frame", "kind": "fixed"}},
                        {{"name": "Anchor", "kind": "fixed", "position": [0, 0.5, 0]}},
                        {crank}, {coupler}, {rocker}, {peg}],
             "cords": [{{"name": "tie", "EA": 2000, "diameter": 0.001, "slack": 0.05,
                        "nodes": [{{"type": "end", "body": "Frame", "point": [0, 0, 0.1]}},
                                  {{"type": "end", "body": "Anchor", "point": [0, 0, 0.1]}}]}}],
             "pins": [{pin}]{slot}}}"#,
            pin = PIN,
            slot = SLOT,
            crank = body(
                "Crank",
                "hinge",
                r#""position": [0, 0, 0], "axis": [0, -1, 0],"#
            ),
            coupler = body(
                "Coupler",
                "hinge",
                &format!(r#""parent": "Crank", "position": [0, 0, {c}], "axis": [0, -1, 0],"#)
            ),
            rocker = body(
                "Rocker",
                "hinge",
                &format!(r#""position": [{g}, 0, 0], "axis": [0, -1, 0],"#)
            ),
            peg = body(
                "Peg",
                "slide",
                &format!(
                    r#""position": [{}, 0, {peg_z}], "axis": [0, 0, 1],"#,
                    g / 2.0
                )
            ),
        );
        let text = text
            .replace("DX", &dx.to_string())
            .replace("DZ", &dz.to_string())
            .replace("[0, 0, R]", &format!("[0, 0, {r}]"));
        let s = involve_scene::Scene::parse(&edit(text), None).unwrap();
        s.validate().unwrap();
        s
    }

    /// [`SLOT`] as the scene's text has it.
    fn slot() -> String {
        SLOT.replace("DX", &GROUND.to_string())
            .replace("DZ", &(ROCKER - CRANK).to_string())
    }

    fn refused(edit: &dyn Fn(String) -> String) -> String {
        match Model::new(&linkage(edit), None) {
            Err(Error::Scene(m)) => m,
            Err(e) => panic!("refused otherwise: {e}"),
            Ok(_) => panic!("built"),
        }
    }

    /// The linkage as written builds: a pin on a chained body, a slot along
    /// a chained body, three rows over four coordinates, regular at the
    /// pose, planar.
    #[test]
    fn the_linkage_builds_with_its_pin_and_its_slot() {
        let m = Model::new(&linkage(&|t| t), None).unwrap();
        assert_eq!(m.loops.len(), 2);
        assert_eq!(m.loops.iter().map(super::Loop::rows).sum::<usize>(), 3);
        assert_eq!(
            (m.loops[0].at.as_str(), m.loops[1].at.as_str()),
            ("tendons.pins[0](knee)", "tendons.slots[0](guide)")
        );
    }

    /// Item 2's start half (the owner's ruling 2 (a)): two pins closing one
    /// loop in one plane, the second a copy of the first renamed, are
    /// refused at the second, naming the pair.
    #[test]
    fn a_redundant_pin_is_refused_naming_the_pair() {
        let msg = refused(&|t| {
            let (a, b) = t.split_once(r#""pins": ["#).unwrap();
            let (pin, rest) = b.split_once(r"}]").unwrap();
            let twin = pin.replace(r#""knee""#, r#""knee2""#);
            format!(r#"{a}"pins": [{pin}}}, {twin}}}]{rest}"#)
        });
        println!("{msg}");
        assert!(
            msg.starts_with(
                "tendons.pins[1](knee2): expected a pin or slot that closes a loop of its own"
            ) && msg.contains("\"knee2\" and tendons.pins[0](knee) (\"knee\")")
                && msg.contains("a redundant pin"),
            "{msg}"
        );
    }

    /// The parallelogram laid flat (crank, coupler and rocker on the ground
    /// line: a change point, where its branch and the antiparallelogram's
    /// meet) is refused at rest (the owner's ruling 2 (a)).
    #[test]
    fn a_change_point_at_rest_is_refused() {
        let msg = refused(&|t| {
            let (c, g, r) = (CRANK, GROUND, ROCKER);
            let (dx, dz) = (g, r - c);
            // the crank along x to (c, 0, 0), the coupler from there to the rocker's end (g + c, 0,
            // 0): a parallelogram (crank = rocker = c, coupler = ground = g) laid flat; no slot
            t.replace(
                &format!(r#""position": [0, 0, {c}]"#),
                &format!(r#""position": [{c}, 0, 0]"#),
            )
            .replace(
                &format!(r#""point_a": [{dx}, 0, {dz}]"#),
                &format!(r#""point_a": [{g}, 0, 0]"#),
            )
            .replace(
                &format!(r#""point_b": [0, 0, {r}]"#),
                &format!(r#""point_b": [{c}, 0, 0]"#),
            )
            .replacen(&slot(), "", 1)
        });
        println!("{msg}");
        assert!(
            msg.starts_with("tendons.pins[0](knee): expected a loop off a change point")
                && msg.contains("found 0e0"),
            "{msg}"
        );
    }

    /// A loop whose rocker turns about another axis than the pin's is a
    /// spatial loop, refused by name, naming the later batch (the owner's
    /// ruling 7 (a)).
    #[test]
    fn a_spatial_loop_is_refused_naming_the_later_batch() {
        let msg = refused(&|t| {
            t.replacen(
                &format!(r#""position": [{GROUND}, 0, 0], "axis": [0, -1, 0]"#),
                &format!(r#""position": [{GROUND}, 0, 0], "axis": [1, 0, 0]"#),
                1,
            )
        });
        println!("{msg}");
        assert!(
            msg.starts_with("tendons.pins[0](knee): expected a planar loop")
                && msg.contains("body Rocker's hinge axis")
                && msg.contains("waits for a later batch (more joints)"),
            "{msg}"
        );
    }

    /// A screw on a loop's chain is refused as a spatial joint, by name and
    /// with no angle (rung X.4, X.3's verifier's note 5): the rocker a screw
    /// about the pin's own axis.
    #[test]
    fn a_screw_in_a_loop_is_refused_as_a_spatial_joint() {
        let msg = refused(&|t| {
            // the scene is version 19, which has the screw (version 10's) already (rung AN.6)
            t.replacen(
                r#""name": "Rocker", "kind": "hinge","#,
                r#""name": "Rocker", "kind": "screw", "pitch": 0.002, "hand": "right","#,
                1,
            )
        });
        println!("{msg}");
        assert!(
            msg.starts_with("tendons.pins[0](knee): expected a planar loop")
                && msg.contains("found body Rocker's screw (its axis [")
                && msg.contains("a spatial joint: a spatial loop")
                && !msg.contains("inf"),
            "{msg}"
        );
    }

    /// A `mu` on a joint a loop moves is refused by name (the owner's ruling
    /// 6 (a)); its drag alone is taken.
    #[test]
    fn a_mu_on_a_looped_joint_is_refused_and_its_drag_taken() {
        let joints = |entry: &str| {
            let entry = entry.to_string();
            move |t: String| {
                // version 19's layout: `joints` beside `cords` at the top level (rung AN.6)
                assert!(t.contains(r#""cords": ["#));
                t.replace(
                    r#""cords": ["#,
                    &format!(r#""joints": [{entry}], "cords": ["#),
                )
            }
        };
        let msg = refused(&joints(r#"{"body": "Rocker", "mu": 0.2, "radius": 0.005}"#));
        println!("{msg}");
        assert!(
            msg.starts_with("tendons.joints[0](Rocker).mu: expected no mu on a joint a closed loop moves (tendons.pins[0](knee)")
                && msg.contains("found mu 0.2")
                && msg.contains("; adjust: remove `mu`, and give the joint a `drag`"),
            "{msg}"
        );
        let dragged = joints(r#"{"body": "Rocker", "drag": 0.001}"#);
        let m = Model::new(&linkage(&dragged), None).unwrap();
        assert!(m.fric.iter().any(|f| f.drag > 0.0 && f.mu <= 0.0));
    }

    /// A slot whose axis lies along its line has no direction normal to
    /// both, so no row: refused by name at its axis (W.2's verify note 4:
    /// the reader takes it, both vectors being non-zero; rung W.3's build
    /// refuses it).  The slot's `axis` is made its own `line_dir`, as the
    /// scene's text has it.
    #[test]
    fn a_slot_whose_axis_is_along_its_line_is_refused() {
        let along = |t: String| {
            let s = slot();
            let line = &s[s.find("\"line_dir\": ").unwrap()..s.find(", \"axis\"").unwrap()];
            let dir = line.trim_start_matches("\"line_dir\": ");
            let made = s.replace("\"axis\": [0, -1, 0]", &format!("\"axis\": {dir}"));
            assert_ne!(made, s);
            t.replace(&s, &made)
        };
        let msg = refused(&along);
        println!("{msg}");
        assert!(
            msg.starts_with(
                "tendons.slots[0](guide).axis: expected an axis across the slot's line"
            ) && msg.contains("along line_dir"),
            "{msg}"
        );
    }
}
