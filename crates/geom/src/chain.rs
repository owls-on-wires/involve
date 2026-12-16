//! Serial joints (rung M.4b, 1.2.0; N.0's finding 3): a body whose joint
//! is on another moving body, an elbow on its upper arm.  Before M.4b every
//! joint was on the world (tier 1): a body's pose was its own joint's motion
//! of its scene pose ([`Frame::pose`]).  A [`Tree`] adds each body's
//! parent; [`Tree::at`] gives every body's pose at coordinates q, and
//! [`Kin`] the velocity of a point on a body per unit rate of each
//! coordinate that moves it.
//!
//! **The model.**  Every body's `position`, `quaternion` and `axis` are
//! given at the scene's pose (every q = 0), in the world, chained or not.
//! A body's own joint moves it as before: a slide translates its scene
//! pose by `q axis`, a hinge turns it by `q` about `axis` through its
//! `position`.  A parent carries its child: the rigid motion that takes the
//! parent from its scene pose to its pose at q, `C_parent`, takes the
//! child's joint (its axis and its position) and the child with it.  So,
//! with `M_b(q_b)` a body's own joint motion of the world (`x -> R x + t`:
//! a slide `(I, q axis)`, a hinge `(Rot(axis, q), p0 - Rot(axis, q) p0)`),
//!
//! - a body's carrying motion is `C_b = C_parent o M_b` (`C_b = M_b` on the
//!   world);
//! - its pose at q is `C_parent o pose_b(q)`, `pose_b(q)` its own joint's
//!   pose of its scene pose ([`Frame::pose`]), so a body on the world keeps
//!   the pose it always had, to the bit;
//! - its joint at q is its scene axis turned by `C_parent` (`R_C axis`)
//!   through its scene position carried (`C_parent(p0)`): a coordinate is
//!   relative to the parent;
//! - the velocity of a point at world x of body b per unit rate of the
//!   coordinate of body a, a being b or one of its parents: a slide's world
//!   axis at q, or a hinge's `axis x (x - pivot)` with its axis and pivot at
//!   q; zero for every other coordinate.  A body's angular velocity per
//!   unit rate is a hinge's world axis, zero on a slide.
//!
//! A fixed body with a parent has no coordinate and is carried rigidly.
//! The sums run from the body itself up its chain, the order the
//! derivation takes them in; nothing here is the Python engine's (it had
//! no serial joints), so nothing is held to its bits, but a body on the
//! world goes through [`Frame`]'s own arithmetic, so every scene without a
//! parent computes what it always did.

use crate::num::{EYE, M3, V3, add, cross, dot, matmul, matvec, scale, sub};
use crate::pose::{Frame, GeomError, Joint, Pose, rot};

/// A rigid motion of the world, `x -> r x + t`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motion {
    /// Its rotation.
    pub r: M3,
    /// Its translation (m).
    pub t: V3,
}

impl Motion {
    /// No motion.
    pub const IDENTITY: Motion = Motion {
        r: EYE,
        t: [0.0; 3],
    };

    /// A body's own joint's motion of the world at its coordinate `q`
    /// (`M_b` of the module docs): a slide's translation by `q axis`, a
    /// hinge's rotation by `q` about its axis through `p0`, none for a
    /// fixed body; a joint of more than one coordinate's [`Frame::spatial`] turn and shift
    /// (rung AC.3).
    #[must_use]
    pub fn own(frame: &Frame, q: &[f64]) -> Motion {
        match (frame.joint, frame.dof) {
            (Joint::Slide, Some(i)) => Motion {
                r: EYE,
                t: scale(q[i], frame.axis),
            },
            (Joint::Hinge, Some(i)) => {
                let r = rot(frame.axis, q[i]);
                Motion {
                    r,
                    t: sub(frame.p0, matvec(&r, frame.p0)),
                }
            }
            // a screw's (rung X.3): the hinge's turn by `turn x q` and the slide's travel
            (Joint::Screw(k), Some(i)) => {
                let r = rot(frame.axis, k.get() * q[i]);
                Motion {
                    r,
                    t: add(sub(frame.p0, matvec(&r, frame.p0)), scale(q[i], frame.axis)),
                }
            }
            // a joint of more than one coordinate (rung AC.3): `x -> R x + (point + shift - R
            // point)`, its point carried by its turn and its shift
            (Joint::Cylindrical | Joint::Universal | Joint::Ball | Joint::Free, Some(_)) => {
                match frame.spatial(q) {
                    Some((r, shift)) => Motion {
                        r,
                        t: sub(add(frame.point, shift), matvec(&r, frame.point)),
                    },
                    None => Motion::IDENTITY,
                }
            }
            _ => Motion::IDENTITY,
        }
    }

    /// The image of the point `x`.
    #[must_use]
    pub fn point(&self, x: V3) -> V3 {
        add(matvec(&self.r, x), self.t)
    }

    /// The image of the direction `v`.
    #[must_use]
    pub fn dir(&self, v: V3) -> V3 {
        matvec(&self.r, v)
    }

    /// `self o inner`: `inner` first, then this.
    #[must_use]
    pub fn then(&self, inner: &Motion) -> Motion {
        Motion {
            r: matmul(&self.r, &inner.r),
            t: self.point(inner.t),
        }
    }

    /// The pose `p` carried by this motion.
    #[must_use]
    pub fn carry(&self, p: &Pose) -> Pose {
        Pose {
            r: matmul(&self.r, &p.r),
            p: self.point(p.p),
        }
    }
}

/// The bodies' frames and their parents: the kinematic tree of a scene.
#[derive(Clone, Debug, PartialEq)]
pub struct Tree {
    frames: Vec<Frame>,
    parent: Vec<Option<usize>>,
    /// Each body's chain: itself, its parent, its parent's parent, ...
    chain: Vec<Vec<usize>>,
    /// The bodies in an order with every parent before its children.
    order: Vec<usize>,
    /// Whether any body has a parent.
    chained: bool,
    /// Whether any body's joint has more than one coordinate (rung AC.3): its columns need
    /// the joints at q, which [`Tree::at`] then makes for every body.
    spatial: bool,
}

impl Tree {
    /// The tree of `frames` with every joint on the world: what every
    /// scene before rung M.4b is.
    #[must_use]
    pub fn flat(frames: Vec<Frame>) -> Tree {
        let n = frames.len();
        let spatial = frames.iter().any(|f| f.joint.n() > 1);
        Tree {
            frames,
            parent: vec![None; n],
            chain: (0..n).map(|b| vec![b]).collect(),
            order: (0..n).collect(),
            chained: false,
            spatial,
        }
    }

    /// The tree of `frames` with body i's joint on body `parent[i]` (None:
    /// the world).
    ///
    /// # Errors
    ///
    /// A parent that is not a body of `frames`, a body its own parent, or
    /// a chain that goes round (the scene's rules refuse each before a
    /// model is built; this refuses them again rather than loop).
    pub fn new(frames: Vec<Frame>, parent: Vec<Option<usize>>) -> Result<Tree, GeomError> {
        let n = frames.len();
        if parent.len() != n {
            return Err(GeomError(format!(
                "{} parents for {n} bodies",
                parent.len()
            )));
        }
        let mut chain = Vec::with_capacity(n);
        for b in 0..n {
            let mut c = vec![b];
            let mut at = b;
            while let Some(p) = parent[at] {
                if p >= n {
                    return Err(GeomError(format!("body {b}: a parent {p} of {n} bodies")));
                }
                if c.contains(&p) {
                    return Err(GeomError(format!(
                        "body {b}: a chain of parents that goes round"
                    )));
                }
                c.push(p);
                at = p;
            }
            chain.push(c);
        }
        // parents first: by depth, then by index (a stable order; a loop over the depths, not a
        // sort, whose code the binary's size budget pays for)
        let deepest = chain.iter().map(Vec::len).max().unwrap_or(0);
        let mut order = Vec::with_capacity(n);
        for d in 1..=deepest {
            order.extend((0..n).filter(|&b| chain[b].len() == d));
        }
        let chained = parent.iter().any(Option::is_some);
        let spatial = frames.iter().any(|f| f.joint.n() > 1);
        Ok(Tree {
            frames,
            parent,
            chain,
            order,
            chained,
            spatial,
        })
    }

    /// The bodies' frames (their joints and poses at the scene's pose).
    #[must_use]
    pub fn frames(&self) -> &[Frame] {
        &self.frames
    }

    /// Body b's parent (None: the world).
    #[must_use]
    pub fn parent(&self, b: usize) -> Option<usize> {
        self.parent[b]
    }

    /// Body b's chain: itself, then its parents up to the world.
    #[must_use]
    pub fn chain(&self, b: usize) -> &[usize] {
        &self.chain[b]
    }

    /// The bodies, every parent before its children.
    #[must_use]
    pub fn order(&self) -> &[usize] {
        &self.order
    }

    /// Whether any body has a parent, or a joint of more than one coordinate (rung AC.4,
    /// AC.0's decision rule 2: such a body takes the chain's path everywhere, its momentum
    /// Kane's, on the world too).  A tree that has neither computes what a scene before rung
    /// M.4b did, by the same arithmetic.
    #[must_use]
    pub fn has_chains(&self) -> bool {
        self.chained || self.spatial
    }

    /// Whether body b's own coordinate moves another body's point too, or
    /// body b is moved by another's: whether it is in a chain.  A body whose joint has more
    /// than one coordinate counts as one (rung AC.4): its columns, its gravity and its
    /// momentum are the chain's (`Kin`'s), never a flat column at one index; a body of one
    /// coordinate on the world beside it keeps its own.
    #[must_use]
    pub fn in_chain(&self, b: usize) -> bool {
        self.parent[b].is_some() || self.parent.contains(&Some(b)) || self.frames[b].joint.n() > 1
    }

    /// Every body's pose, carrying motion and joint at coordinates q.  A tree with a joint of
    /// more than one coordinate makes them all, chained or not (rung AC.3): its columns read
    /// its point and axes at q.
    #[must_use]
    #[expect(
        clippy::many_single_char_names,
        reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
    )]
    pub fn at(&self, q: &[f64]) -> Joints {
        if !self.chained && !self.spatial {
            return Joints {
                poses: self.frames.iter().map(|f| f.pose(q)).collect(),
                carry: Vec::new(),
                axis: Vec::new(),
                pivot: Vec::new(),
            };
        }
        let n = self.frames.len();
        let mut poses = vec![
            Pose {
                r: EYE,
                p: [0.0; 3]
            };
            n
        ];
        let mut carry = vec![Motion::IDENTITY; n];
        let mut axis = vec![[0.0; 3]; n];
        let mut pivot = vec![[0.0; 3]; n];
        for &b in &self.order {
            let f = &self.frames[b];
            let own = Motion::own(f, q);
            match self.parent[b] {
                None => {
                    poses[b] = f.pose(q);
                    carry[b] = own;
                    axis[b] = f.axis;
                    pivot[b] = f.p0;
                }
                Some(p) => {
                    let c = carry[p];
                    poses[b] = c.carry(&f.pose(q));
                    carry[b] = c.then(&own);
                    axis[b] = c.dir(f.axis);
                    pivot[b] = c.point(f.p0);
                }
            }
            // a joint of more than one coordinate (rung AC.3): its point at q (a free body's
            // centre of mass travels with it), carried by the body's own motion and its
            // parent's
            if f.joint.n() > 1 {
                pivot[b] = carry[b].point(f.point);
            }
        }
        Joints {
            poses,
            carry,
            axis,
            pivot,
        }
    }

    /// The point Jacobian's columns at `st`: [`Kin`].
    #[must_use]
    pub fn kin<'a>(&'a self, st: &'a Joints) -> Kin<'a> {
        Kin { tree: self, st }
    }
}

/// Every body's pose, carrying motion and joint at one set of coordinates
/// ([`Tree::at`]).  For a tree without parents only the poses are made.
#[derive(Clone, Debug, PartialEq)]
pub struct Joints {
    /// Each body's pose.
    pub poses: Vec<Pose>,
    /// Each body's carrying motion `C_b` (empty for a tree without parents).
    pub carry: Vec<Motion>,
    /// Each body's joint axis in the world at q (empty likewise).
    pub axis: Vec<V3>,
    /// Each body's joint position (a hinge's pivot) in the world at q; a ball's and a
    /// universal's point, a free body's centre of mass (rung AC.3).
    pub pivot: Vec<V3>,
}

/// The velocity of bodies' points per unit coordinate rate, at one set of
/// coordinates: what [`crate::route::cable_geometry`], the solver's stops,
/// loads and gravity, and the design check read.
#[derive(Clone, Copy, Debug)]
pub struct Kin<'a> {
    /// The tree.
    pub tree: &'a Tree,
    /// Its joints at q.
    pub st: &'a Joints,
}

impl Kin<'_> {
    /// The velocity of body b's point at world x per unit rate of body a's
    /// own coordinate (a is b or a parent of b, and moves): a slide's world
    /// axis, a hinge's `axis x (x - pivot)`, at q.  A body on the world
    /// without children takes its frame's own column (the bits of before).  A joint of more
    /// than one coordinate gives its first coordinate's, [`Kin::coord_col`] at 0 (rung AC.3).
    #[must_use]
    pub fn col(&self, a: usize, x: V3) -> V3 {
        let f = &self.tree.frames[a];
        if f.joint.n() > 1 {
            // a joint of more than one coordinate: its first coordinate's (rung AC.3)
            return self.coord_col(a, 0, x);
        }
        if !self.tree.chained || self.tree.parent[a].is_none() {
            return f.jac_col(x);
        }
        match f.joint {
            Joint::Fixed => [0.0; 3],
            Joint::Slide => self.st.axis[a],
            Joint::Hinge => cross(self.st.axis[a], sub(x, self.st.pivot[a])),
            // the pivot is the screw's scene position carried by its parent: on its axis at
            // any travel, which the cross product's line needs (rung X.3)
            Joint::Screw(k) => add(
                self.st.axis[a],
                scale(k.get(), cross(self.st.axis[a], sub(x, self.st.pivot[a]))),
            ),
            // returned above (rung AC.3)
            Joint::Cylindrical | Joint::Universal | Joint::Ball | Joint::Free => {
                self.coord_col(a, 0, x)
            }
        }
    }

    /// Body a's angular velocity per unit rate of its own coordinate: a
    /// hinge's world axis at q, a screw's times its turn per metre (rung
    /// X.3), zero for a slide or a fixed body.  A joint of more than one coordinate gives its
    /// first coordinate's, [`Kin::coord_spin`] at 0 (rung AC.3).
    #[must_use]
    pub fn spin(&self, a: usize) -> V3 {
        let f = &self.tree.frames[a];
        let per = match f.joint {
            Joint::Hinge => 1.0,
            Joint::Screw(k) => k.get(),
            Joint::Slide | Joint::Fixed => return [0.0; 3],
            // its first coordinate's (rung AC.3)
            Joint::Cylindrical | Joint::Universal | Joint::Ball | Joint::Free => {
                return self.coord_spin(a, 0);
            }
        };
        let axis = if !self.tree.chained || self.tree.parent[a].is_none() {
            f.axis
        } else {
            self.st.axis[a]
        };
        if f.joint == Joint::Hinge {
            axis
        } else {
            scale(per, axis)
        }
    }

    /// The rotation that carries body a's joint from the scene's pose: its parent's carrying
    /// motion's, the identity on the world.
    fn parent_r(&self, a: usize) -> M3 {
        match self.tree.parent[a] {
            Some(p) => self.st.carry[p].r,
            None => EYE,
        }
    }

    /// Body a's angular velocity per unit rate of its joint's coordinate k (`0 .. n`; rung
    /// AC.3, AC.0-derive section 4's spin column, Featherstone's motion subspace's angular
    /// half): a cylindrical's turn its axis at q and its travel zero; a universal's `a` its
    /// first axis at q and `b` its second turned by `a`; a ball's `rx`, `ry`, `rz` the
    /// parent's carried x, y and z (its rate is the angular velocity in the parent's frame); a
    /// free body's `x`, `y`, `z` zero and `rx`, `ry`, `rz` as a ball's.  A kind of one
    /// coordinate gives [`Kin::spin`] at k = 0.
    #[must_use]
    #[expect(
        clippy::many_single_char_names,
        reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
    )]
    pub fn coord_spin(&self, a: usize, k: usize) -> V3 {
        let f = &self.tree.frames[a];
        let e = |j: usize| {
            let mut v = [0.0; 3];
            v[j] = 1.0;
            matvec(&self.parent_r(a), v)
        };
        match (f.joint, k) {
            (Joint::Cylindrical | Joint::Universal, 0) => self.st.axis[a],
            // its second axis turned by its first angle: the body's own motion and its
            // parent's carry it (`R_C rot(a, alpha) b`, AC.0-derive section 4)
            (Joint::Universal, _) => self.st.carry[a].dir(f.axis_b),
            (Joint::Ball, j) => e(j),
            (Joint::Free, j) if j >= 3 => e(j - 3),
            (Joint::Cylindrical | Joint::Free, _) => [0.0; 3],
            (Joint::Fixed | Joint::Slide | Joint::Hinge | Joint::Screw(_), _) => self.spin(a),
        }
    }

    /// The velocity of body b's point at world x per unit rate of body a's joint's coordinate
    /// k (`0 .. n`; rung AC.3, AC.0-derive section 4): `lin_k + spin_k x (x - pivot)` with
    /// [`Kin::coord_spin`]'s spin, the pivot the joint's point at q (a cylindrical's position
    /// on its axis, a free body's centre of mass), and `lin_k` a cylindrical's travel's axis
    /// or a free body's `x`, `y`, `z` the parent's carried axes.  A kind of one coordinate
    /// gives [`Kin::col`] at k = 0.
    #[must_use]
    #[expect(
        clippy::many_single_char_names,
        reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
    )]
    pub fn coord_col(&self, a: usize, k: usize, x: V3) -> V3 {
        let f = &self.tree.frames[a];
        match (f.joint, k) {
            (Joint::Fixed | Joint::Slide | Joint::Hinge | Joint::Screw(_), _) => self.col(a, x),
            (Joint::Cylindrical, 1) => self.st.axis[a],
            (Joint::Free, j) if j < 3 => {
                let mut v = [0.0; 3];
                v[j] = 1.0;
                matvec(&self.parent_r(a), v)
            }
            _ => cross(self.coord_spin(a, k), sub(x, self.st.pivot[a])),
        }
    }

    /// For each coordinate that moves body b's point at world x, `f(its
    /// index, its column)`, from the body itself up its chain.  A joint of more than one
    /// coordinate yields each of its coordinates' in its order (rung AC.3).
    pub fn each_col(&self, b: usize, x: V3, f: &mut dyn FnMut(usize, V3)) {
        for &a in &self.tree.chain[b] {
            let fr = &self.tree.frames[a];
            if fr.joint.n() > 1 {
                for k in 0..fr.joint.n() {
                    f(fr.coords.start + k, self.coord_col(a, k, x));
                }
                continue;
            }
            if let Some(i) = self.tree.frames[a].dof {
                f(i, self.col(a, x));
            }
        }
    }

    /// For each coordinate that moves body b's point at world x, `f(its
    /// index, u . its column)`: the route's length rows.  A body on the
    /// world takes [`Frame::vel`] (the bits of before).
    #[expect(
        clippy::many_single_char_names,
        reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
    )]
    pub fn each_vel(&self, b: usize, x: V3, u: V3, f: &mut dyn FnMut(usize, f64)) {
        if !self.tree.chained {
            let fr = &self.tree.frames[b];
            if fr.joint.n() > 1 {
                // each of its coordinates' (rung AC.3)
                for k in 0..fr.joint.n() {
                    f(fr.coords.start + k, dot(u, self.coord_col(b, k, x)));
                }
                return;
            }
            if let Some(i) = fr.dof {
                f(i, fr.vel(x, u));
            }
            return;
        }
        for &a in &self.tree.chain[b] {
            let fr = &self.tree.frames[a];
            if fr.joint.n() > 1 {
                for k in 0..fr.joint.n() {
                    f(fr.coords.start + k, dot(u, self.coord_col(a, k, x)));
                }
                continue;
            }
            let Some(i) = fr.dof else { continue };
            if self.tree.parent[a].is_none() {
                f(i, fr.vel(x, u));
            } else {
                f(i, dot(u, self.col(a, x)));
            }
        }
    }

    /// `jac(b, x)`: the 3 x nq Jacobian of body b's point at world x, as
    /// three rows of nq ([`Frame::jac`] for a tree without parents).
    #[must_use]
    pub fn jac(&self, b: usize, x: V3, nq: usize) -> [Vec<f64>; 3] {
        // a joint of more than one coordinate fills every column it has (rung AC.3)
        if !self.tree.chained && self.tree.frames[b].joint.n() <= 1 {
            return self.tree.frames[b].jac(x, nq);
        }
        let mut j = [vec![0.0; nq], vec![0.0; nq], vec![0.0; nq]];
        self.each_col(b, x, &mut |i, c| {
            for r in 0..3 {
                j[r][i] += c[r];
            }
        });
        j
    }

    /// [`Kin::jac`] written into `out`'s three rows, each refilled with nq
    /// zeros first (rung AL.8): the same values, in the caller's storage.
    pub fn jac_into(&self, b: usize, x: V3, nq: usize, out: &mut [Vec<f64>; 3]) {
        if !self.tree.chained && self.tree.frames[b].joint.n() <= 1 {
            self.tree.frames[b].jac_into(x, nq, out);
            return;
        }
        for row in out.iter_mut() {
            row.clear();
            row.reserve_exact(nq);
            row.resize(nq, 0.0);
        }
        self.each_col(b, x, &mut |i, c| {
            for r in 0..3 {
                out[r][i] += c[r];
            }
        });
    }

    /// The velocity of body b's point at world x at the rates v.
    #[must_use]
    pub fn velocity(&self, b: usize, x: V3, v: &[f64]) -> V3 {
        let mut out = [0.0; 3];
        self.each_col(b, x, &mut |i, c| out = add(out, scale(v[i], c)));
        out
    }

    /// Body b's angular velocity at the rates v.
    #[must_use]
    pub fn omega(&self, b: usize, v: &[f64]) -> V3 {
        let mut out = [0.0; 3];
        for &a in &self.tree.chain[b] {
            let fr = &self.tree.frames[a];
            if fr.joint.n() > 1 {
                // each of its coordinates' (rung AC.3)
                for k in 0..fr.joint.n() {
                    out = add(out, scale(v[fr.coords.start + k], self.coord_spin(a, k)));
                }
                continue;
            }
            if let Some(i) = self.tree.frames[a].dof {
                out = add(out, scale(v[i], self.spin(a)));
            }
        }
        out
    }
}

#[cfg(test)]
#[expect(
    clippy::many_single_char_names,
    clippy::needless_range_loop,
    reason = "a test's quantities and matrix indices, named as in their derivation"
)]
mod tests {
    use super::*;
    use crate::num::norm;
    use crate::pose::quat_mat;

    /// A shoulder (a hinge about y at the origin), an elbow on it (a hinge
    /// about y at x = 0.3), a slide on the elbow along x and a fixed tip on
    /// the slide.
    fn arm() -> Tree {
        let q0 = [0.0, 0.0, 0.0, 1.0];
        let fr = vec![
            Frame::new(Joint::Hinge, [0.0; 3], q0, Some([0.0, 1.0, 0.0]), Some(0)).unwrap(),
            Frame::new(
                Joint::Hinge,
                [0.3, 0.0, 0.0],
                q0,
                Some([0.0, 1.0, 0.0]),
                Some(1),
            )
            .unwrap(),
            Frame::new(
                Joint::Slide,
                [0.5, 0.0, 0.0],
                [0.0, 0.0, 0.38268343236508984, 0.9238795325112867],
                Some([1.0, 0.0, 0.0]),
                Some(2),
            )
            .unwrap(),
            Frame::new(Joint::Fixed, [0.6, 0.0, 0.1], q0, None, None).unwrap(),
        ];
        Tree::new(fr, vec![None, Some(0), Some(1), Some(2)]).unwrap()
    }

    #[test]
    fn a_body_on_the_world_keeps_its_poses_bits() {
        let t = arm();
        let q = [0.3, -0.7, 0.05];
        let st = t.at(&q);
        assert_eq!(st.poses[0], t.frames()[0].pose(&q));
        let flat = Tree::flat(t.frames().to_vec());
        let fs = flat.at(&q);
        for b in 0..4 {
            assert_eq!(fs.poses[b], t.frames()[b].pose(&q));
        }
        let k = flat.kin(&fs);
        let x = [0.2, 0.1, -0.3];
        for b in 0..4 {
            assert_eq!(k.jac(b, x, 3), t.frames()[b].jac(x, 3));
        }
        assert!(!flat.has_chains() && t.has_chains());
        assert!(t.in_chain(0) && t.in_chain(3) && !flat.in_chain(0));
    }

    /// Rung AL.8: `jac_into` writes `jac`'s rows into storage that held
    /// anything, on a chain and on the world, bit for bit.
    #[test]
    fn jac_into_is_jac_in_reused_storage() {
        let t = arm();
        let q = [0.3, -0.7, 0.05];
        let x = [0.2, 0.1, -0.3];
        let bits =
            |j: &[Vec<f64>; 3]| -> Vec<u64> { j.iter().flatten().map(|v| v.to_bits()).collect() };
        for tree in [Tree::flat(t.frames().to_vec()), t] {
            let st = tree.at(&q);
            let k = tree.kin(&st);
            let mut out = [vec![7.0; 5], vec![-1.0], Vec::new()];
            for b in 0..4 {
                k.jac_into(b, x, 3, &mut out);
                assert_eq!(bits(&out), bits(&k.jac(b, x, 3)));
                tree.frames()[b].jac_into(x, 3, &mut out);
                assert_eq!(bits(&out), bits(&tree.frames()[b].jac(x, 3)));
            }
        }
    }

    /// The elbow turned by the shoulder: its pivot at the shoulder's angle,
    /// its own angle added about the same axis (both about y).
    #[test]
    fn a_child_is_carried_by_its_parent() {
        let t = arm();
        let (a, b) = (0.4_f64, 0.25_f64);
        let st = t.at(&[a, b, 0.0]);
        // a rotation about +y by a takes (x, 0, 0) to (x cos a, 0, -x sin a)
        let el = st.poses[1].p;
        assert!((el[0] - 0.3 * a.cos()).abs() < 1e-15 && (el[2] + 0.3 * a.sin()).abs() < 1e-15);
        // the elbow's frame turned by a + b
        let want = rot([0.0, 1.0, 0.0], a + b);
        for r in 0..3 {
            for c in 0..3 {
                assert!((st.poses[1].r[r][c] - want[r][c]).abs() < 1e-15);
            }
        }
        // the slide's axis turned with them, its scene orientation kept beneath
        let ax = st.axis[2];
        assert!((ax[0] - (a + b).cos()).abs() < 1e-15 && (ax[2] + (a + b).sin()).abs() < 1e-15);
        let want = matmul(
            &want,
            &quat_mat([0.0, 0.0, 0.38268343236508984, 0.9238795325112867]),
        );
        for r in 0..3 {
            for c in 0..3 {
                assert!((st.poses[2].r[r][c] - want[r][c]).abs() < 1e-15);
            }
        }
    }

    /// Every column against central differences of the point's world
    /// position, every body and coordinate, at a pose off every axis.
    #[test]
    fn the_columns_are_the_positions_derivatives() {
        let t = arm();
        let q = [0.3, -0.7, 0.05];
        let st = t.at(&q);
        let k = t.kin(&st);
        let local = [0.02, -0.01, 0.03];
        for b in 0..4 {
            let x = st.poses[b].point(local);
            let j = k.jac(b, x, 3);
            let w0 = k.omega(b, &[1.0, 0.0, 0.0]);
            for i in 0..3 {
                let e = 1e-6;
                let mut qp = q;
                let mut qm = q;
                qp[i] += e;
                qm[i] -= e;
                let xp = t.at(&qp).poses[b].point(local);
                let xm = t.at(&qm).poses[b].point(local);
                for r in 0..3 {
                    let fd = (xp[r] - xm[r]) / (2.0 * e);
                    assert!(
                        (fd - j[r][i]).abs() < 1e-9,
                        "body {b} q{i} row {r}: {fd} {}",
                        j[r][i]
                    );
                }
                // a coordinate below the body moves nothing of it
                let moves = t.chain(b).iter().any(|&a| t.frames()[a].dof == Some(i));
                assert_eq!(moves, (0..3).any(|r| j[r][i] != 0.0), "body {b} q{i}");
            }
            // the shoulder's rate turns every body about y
            assert!((w0[1] - 1.0).abs() < 1e-15 && w0[0] == 0.0 && w0[2] == 0.0);
            let mut u = [0.0; 3];
            k.each_vel(b, x, [0.0, 0.0, 1.0], &mut |i, v| u[i] += v);
            for i in 0..3 {
                assert!((u[i] - j[2][i]).abs() < 1e-15);
            }
        }
    }

    #[test]
    fn a_bad_tree_is_refused() {
        let f = arm().frames().to_vec();
        assert!(Tree::new(f.clone(), vec![None, Some(0), Some(1)]).is_err());
        assert!(Tree::new(f.clone(), vec![Some(1), Some(0), None, None]).is_err());
        assert!(Tree::new(f.clone(), vec![Some(0), None, None, None]).is_err());
        assert!(Tree::new(f, vec![Some(9), None, None, None]).is_err());
    }

    /// AC.3's verifier's minor note 5 (rung AC.5): one off-origin, tilted-axis universal, its
    /// `point` off its position and both off the origin, its axes tilted and across each other,
    /// on a hinge whose own axis is tilted and off the origin, at a pose with every coordinate
    /// off zero.  Each column of every coordinate that moves it (the hinge's and its own two) is
    /// the central difference of a body point's place, and each spin that of its turn, so a
    /// `point` read as the position, or a parent's carry read as the universal's own (or the
    /// other way), would show here, which the axis-aligned ladder scenes cannot.
    #[test]
    fn an_off_origin_tilted_universal_on_a_turning_parents_columns_are_its_differences() {
        let tilt = [0.1, -0.2, 0.15, 0.963_068_014_212_911_1];
        let fr = vec![
            Frame::new(
                Joint::Hinge,
                [0.1, -0.2, 0.3],
                [0.0, 0.0, 0.0, 1.0],
                Some([0.0, 0.6, 0.8]),
                Some(0),
            )
            .unwrap(),
            Frame::new(
                Joint::Universal,
                [0.25, 0.05, 0.2],
                tilt,
                Some([0.6, 0.0, 0.8]),
                Some(1),
            )
            .unwrap()
            .at_point([0.2, -0.1, 0.35])
            .with_axis_b([0.0, 1.0, 0.0])
            .unwrap(),
        ];
        let t = Tree::new(fr, vec![None, Some(0)]).unwrap();
        let q = [0.4, -0.3, 0.7];
        let local = [0.03, -0.02, 0.05];
        let h = 1e-6;
        let st = t.at(&q);
        let k = t.kin(&st);
        let x = st.poses[1].point(local);
        let mut cols = [[0.0; 3]; 3];
        k.each_col(1, x, &mut |i, c| cols[i] = c);
        let spins = [k.coord_spin(0, 0), k.coord_spin(1, 0), k.coord_spin(1, 1)];
        let r = st.poses[1].r;
        for i in 0..3 {
            let (mut up, mut down) = (q, q);
            up[i] += h;
            down[i] -= h;
            let (pu, pd) = (t.at(&up).poses[1], t.at(&down).poses[1]);
            let cd = scale(1.0 / (2.0 * h), sub(pu.point(local), pd.point(local)));
            // the turn's rate: the skew part of dR R^T
            let mut w = [[0.0; 3]; 3];
            for a in 0..3 {
                for c in 0..3 {
                    w[a][c] = (0..3)
                        .map(|m| (pu.r[a][m] - pd.r[a][m]) / (2.0 * h) * r[c][m])
                        .sum();
                }
            }
            let spin = [w[2][1], w[0][2], w[1][0]];
            assert!(
                norm(sub(cols[i], cd)) <= 1e-8 && norm(sub(spins[i], spin)) <= 1e-8,
                "q{i}: column {:?} against {cd:?}, spin {:?} against {spin:?}",
                cols[i],
                spins[i]
            );
        }
        // the point is not the position: the universal's own columns turn about its point
        let c = t.frames()[1].point;
        assert!(norm(sub(c, t.frames()[1].p0)) > 0.1);
        assert!(dot(cols[1], sub(x, st.pivot[1])).abs() <= 1e-15);
    }
}
