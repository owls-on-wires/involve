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
    /// fixed body.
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
}

impl Tree {
    /// The tree of `frames` with every joint on the world: what every
    /// scene before rung M.4b is.
    #[must_use]
    pub fn flat(frames: Vec<Frame>) -> Tree {
        let n = frames.len();
        Tree {
            frames,
            parent: vec![None; n],
            chain: (0..n).map(|b| vec![b]).collect(),
            order: (0..n).collect(),
            chained: false,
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
        Ok(Tree {
            frames,
            parent,
            chain,
            order,
            chained,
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

    /// Whether any body has a parent.  A tree that has none computes what
    /// a scene before rung M.4b did, by the same arithmetic.
    #[must_use]
    pub fn has_chains(&self) -> bool {
        self.chained
    }

    /// Whether body b's own coordinate moves another body's point too, or
    /// body b is moved by another's: whether it is in a chain.
    #[must_use]
    pub fn in_chain(&self, b: usize) -> bool {
        self.parent[b].is_some() || self.parent.contains(&Some(b))
    }

    /// Every body's pose, carrying motion and joint at coordinates q.
    #[must_use]
    #[expect(
        clippy::many_single_char_names,
        reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
    )]
    pub fn at(&self, q: &[f64]) -> Joints {
        if !self.chained {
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
    /// Each body's joint position (a hinge's pivot) in the world at q.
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
    /// without children takes its frame's own column (the bits of before).
    #[must_use]
    pub fn col(&self, a: usize, x: V3) -> V3 {
        let f = &self.tree.frames[a];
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
        }
    }

    /// Body a's angular velocity per unit rate of its own coordinate: a
    /// hinge's world axis at q, a screw's times its turn per metre (rung
    /// X.3), zero for a slide or a fixed body.
    #[must_use]
    pub fn spin(&self, a: usize) -> V3 {
        let f = &self.tree.frames[a];
        let per = match f.joint {
            Joint::Hinge => 1.0,
            Joint::Screw(k) => k.get(),
            Joint::Slide | Joint::Fixed => return [0.0; 3],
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

    /// For each coordinate that moves body b's point at world x, `f(its
    /// index, its column)`, from the body itself up its chain.
    pub fn each_col(&self, b: usize, x: V3, f: &mut dyn FnMut(usize, V3)) {
        for &a in &self.tree.chain[b] {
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
            if let Some(i) = fr.dof {
                f(i, fr.vel(x, u));
            }
            return;
        }
        for &a in &self.tree.chain[b] {
            let fr = &self.tree.frames[a];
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
        if !self.tree.chained {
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
}
