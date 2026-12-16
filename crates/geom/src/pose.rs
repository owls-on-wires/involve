//! Bodies' poses and the velocity of their points: the small geometry of
//! `tendon.py` (`_unit`, `_quat_mat`, `_rot`, `_quat_mul`, `_perp`, `_near`)
//! and `TendonSolver.pose`, `jac` and `_vel`.
//!
//! Frames and signs, as tendon.py states them:
//!
//! - **World frame**, right-handed, metres.  A body's scene pose is its
//!   `position` p0 and `quaternion` (x, y, z, w), the rotation R0 taking
//!   body-frame vectors into the world: a point x of the body is at
//!   `p0 + R0 x` at q = 0.
//! - **One coordinate a moving body** (tier-1 joints).  A `slide` translates
//!   along its world `axis` by q (m): pose (R0, p0 + q axis).  A `hinge`
//!   (and a `driven` hinge) turns about its world axis through its position
//!   by q (rad, positive by the right-hand rule about the axis): pose
//!   (Rot(axis, q) R0, p0).  q = 0 is the scene's pose.  A `fixed` body
//!   has no coordinate and keeps (R0, p0).
//! - **A point's Jacobian**: the world velocity of the body's point that is
//!   at world x, per unit rate of the body's coordinate: `axis` for a slide,
//!   `axis x (x - p0)` for a hinge, zero for a fixed body and for every
//!   other coordinate.

use std::ops::Range;

use crate::num::{
    EYE, M3, V3, add, cross, div, dot, exp, exp_quat, jl, log_quat, matmul, norm, py_round, scale,
    sub,
};

/// `_unit(v)`: v over its length; `None` for a zero vector (Python raises
/// `SceneError("a zero direction")`).
#[must_use]
pub fn unit(v: V3) -> Option<V3> {
    let n = norm(v);
    if n == 0.0 { None } else { Some(div(v, n)) }
}

/// `_quat_mat(q)`: the rotation matrix of the quaternion (x, y, z, w),
/// normalised first (a scene's quaternion need not be unit).
#[must_use]
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
)]
pub fn quat_mat(q: [f64; 4]) -> M3 {
    let [x, y, z, w] = q;
    let n = (x * x + y * y + z * z + w * w).sqrt();
    let (x, y, z, w) = (x / n, y / n, z / n, w / n);
    [
        [
            1.0 - 2.0 * (y * y + z * z),
            2.0 * (x * y - z * w),
            2.0 * (x * z + y * w),
        ],
        [
            2.0 * (x * y + z * w),
            1.0 - 2.0 * (x * x + z * z),
            2.0 * (y * z - x * w),
        ],
        [
            2.0 * (x * z - y * w),
            2.0 * (y * z + x * w),
            1.0 - 2.0 * (x * x + y * y),
        ],
    ]
}

/// `_rot(a, ang)`: Rodrigues' rotation by `ang` about the unit axis `a`,
/// `I + sin K + (1 - cos) K K` with K the cross-product matrix of a.
#[must_use]
pub fn rot(a: V3, ang: f64) -> M3 {
    let k: M3 = [[0.0, -a[2], a[1]], [a[2], 0.0, -a[0]], [-a[1], a[0], 0.0]];
    let kk = matmul(&k, &k);
    let (s, c1) = (ang.sin(), 1.0 - ang.cos());
    let mut out = [[0.0; 3]; 3];
    for r in 0..3 {
        for c in 0..3 {
            out[r][c] = (EYE[r][c] + s * k[r][c]) + c1 * kk[r][c];
        }
    }
    out
}

/// `_quat_mul(p, q)`: the Hamilton product of quaternions (x, y, z, w).
#[must_use]
pub fn quat_mul(p: [f64; 4], q: [f64; 4]) -> [f64; 4] {
    let [x1, y1, z1, w1] = p;
    let [x2, y2, z2, w2] = q;
    [
        w1 * x2 + x1 * w2 + y1 * z2 - z1 * y2,
        w1 * y2 - x1 * z2 + y1 * w2 + z1 * x2,
        w1 * z2 + x1 * y2 - y1 * x2 + z1 * w2,
        w1 * w2 - x1 * x2 - y1 * y2 - z1 * z2,
    ]
}

/// `_perp(a)`: a unit vector perpendicular to the unit vector a (a wrap's or
/// drum's default `ref`): x projected off a, or y when |`a_x`| >=
/// [`crate::consts::REF_FALLBACK_X`] (0.9; within `acos(0.9)`, 25.8 degrees, of
/// x).
#[must_use]
pub fn perp(a: V3) -> V3 {
    let t = if a[0].abs() < crate::consts::REF_FALLBACK_X {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let t = sub(t, scale(dot(t, a), a));
    div(t, norm(t))
}

/// `_near(x, ref)`: x + 2 pi n nearest ref (n by Python's `round`, a tie to
/// even).
#[must_use]
pub fn near(x: f64, r: f64) -> f64 {
    let tau = 2.0 * std::f64::consts::PI;
    x + tau * py_round((r - x) / tau)
}

/// A body's joint, as the tendon mode moves it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Joint {
    /// No coordinate.
    Fixed,
    /// Translates along its axis (q in m).
    Slide,
    /// Turns about its axis through its position (q in rad); a `driven`
    /// body is a hinge whose angle is prescribed.
    Hinge,
    /// Travels along its axis (q in m) and turns about the same axis
    /// through its position by `turn x q` as it travels (rung X.3, 1.14.0's
    /// item 1: a lead screw, `turn` = s 2 pi / p, s +1 for a right hand, -1
    /// for a left, p the pitch in metres a turn).  Drake's `ScrewJoint`
    /// with the travel for its coordinate.
    Screw(Turn),
    /// Turns about its axis through its position and travels along it, two coordinates,
    /// `turn` (rad) then `travel` (m): the screw's pose with its turn a coordinate of its own
    /// (rung AC.3, 1.19.0's item 1; AC.0-derive section 4).
    Cylindrical,
    /// Turns about two perpendicular axes through its [`Frame::point`], two coordinates `a`
    /// then `b` (rad): `rot(axis_a, a) rot(axis_b, b)`, `axis_b` turned by the first (rung
    /// AC.3; Drake's `UniversalJoint`, two hinges in series).
    Universal,
    /// Turns about its [`Frame::point`], three coordinates `rx`, `ry`, `rz`: the rotation
    /// vector of its own turn in its parent's frame, `|phi| <= pi` (rad), its rate the
    /// angular velocity, not phi's rate, and its update multiplicative ([`Rotation`]), so no
    /// pose of it is singular (rung AC.3; AC.0-derive sections 4 and 5).
    Ball,
    /// Six coordinates: `x`, `y`, `z`, its centre of mass's travel from the scene's pose (m),
    /// then `rx`, `ry`, `rz`, the rotation vector of its turn about its centre of mass, as a
    /// ball's (rung AC.3).  Its [`Frame::point`] is its centre of mass's place at the scene's
    /// pose, so its travel and turn do not couple in its inertia.
    Free,
}

impl Joint {
    /// The number of its coordinates (rung AC.3): none for a fixed body, one for a slide, a
    /// hinge and a screw, two for a cylindrical and a universal joint, three for a ball, six
    /// for a free body.
    #[must_use]
    pub fn n(self) -> usize {
        match self {
            Joint::Fixed => 0,
            Joint::Slide | Joint::Hinge | Joint::Screw(_) => 1,
            Joint::Cylindrical | Joint::Universal => 2,
            Joint::Ball => 3,
            Joint::Free => 6,
        }
    }

    /// Its coordinates' names, in their order in q (rung AC.3; AC.0-derive section 7's
    /// `meta.coords`): `travel` for a slide and a screw, `angle` for a hinge; `turn`,
    /// `travel`; `a`, `b`; `rx`, `ry`, `rz`; `x`, `y`, `z`, `rx`, `ry`, `rz`.
    #[must_use]
    pub fn coord_names(self) -> &'static [&'static str] {
        match self {
            Joint::Fixed => &[],
            Joint::Slide | Joint::Screw(_) => &["travel"],
            Joint::Hinge => &["angle"],
            Joint::Cylindrical => &["turn", "travel"],
            Joint::Universal => &["a", "b"],
            Joint::Ball => &["rx", "ry", "rz"],
            Joint::Free => &["x", "y", "z", "rx", "ry", "rz"],
        }
    }
}

/// A screw's turn per metre of travel (rad/m), signed by its hand: s 2 pi
/// / p.  Held as the double's bits so [`Joint`] stays `Eq` (every reader
/// compares joints by `==`); two screws are the same joint only where
/// their turns are the same double.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Turn(u64);

impl Turn {
    /// The turn `per_m` (rad/m).
    #[must_use]
    pub fn new(per_m: f64) -> Turn {
        Turn(per_m.to_bits())
    }

    /// The turn per metre (rad/m).
    #[must_use]
    pub fn get(self) -> f64 {
        f64::from_bits(self.0)
    }
}

/// A body as the geometry needs it (`tendon._B`'s kinematic part): its pose
/// at q = 0, its joint, its axis (unit, world) and its coordinate's index.
#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    /// The joint.
    pub joint: Joint,
    /// The index of its coordinate in q, if it moves.
    pub dof: Option<usize>,
    /// R0: its rotation at q = 0 (body frame to world).
    pub r0: M3,
    /// p0: its position at q = 0 (world, m).
    pub p0: V3,
    /// Its joint's unit axis (world); zero for a fixed body, a ball and a free body.  A
    /// universal joint's first axis, `axis_a`.
    pub axis: V3,
    /// Its coordinates' indices in q, `dof .. dof + n` (rung AC.3): `i .. i + 1` for a body of
    /// one coordinate at `dof = Some(i)`, empty for a fixed body.
    pub coords: Range<usize>,
    /// The joint's point (world, at the scene's pose; rung AC.3): a ball's and a universal's
    /// `point`, a free body's centre of mass; p0 for every other kind, whose arithmetic does
    /// not read it.
    pub point: V3,
    /// A universal joint's second unit axis, `axis_b`, at the scene's pose (world); zero for
    /// every other kind (rung AC.3).
    pub axis_b: V3,
}

/// A pose (R, p): world = p + R x for a point x in the body's frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    /// The rotation, body frame to world.
    pub r: M3,
    /// The body frame's origin in the world (m).
    pub p: V3,
}

impl Pose {
    /// `p + R @ x`: a body-frame point in the world.
    #[inline]
    #[must_use]
    pub fn point(&self, x: V3) -> V3 {
        add(self.p, crate::num::matvec(&self.r, x))
    }

    /// `R @ v`: a body-frame direction in the world.
    #[inline]
    #[must_use]
    pub fn dir(&self, v: V3) -> V3 {
        crate::num::matvec(&self.r, v)
    }
}

/// The rotation state of a ball's or a free body's turn (rung AC.3, 1.19.0's item 1;
/// AC.0-derive section 5): its rotation vector phi, the coordinates
/// [`Frame::turn_coords`] name.  Its rate is the angular velocity w in the parent's frame,
/// and a step turns it by a left product, `R1 = exp(d) R0` with `d = h w1`, so the
/// coordinate has no singular pose (three hinges in series would, at their middle angle's
/// `+- pi / 2`); only the output's branch at `|phi| = pi`, where [`log_quat`] picks the sign,
/// and the pose `exp(phi)` is continuous through it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rotation {
    /// The rotation vector (rad), `|phi| <= pi`.
    pub phi: V3,
}

impl Rotation {
    /// The turn of `frame`'s body at q; None for a kind without one.
    #[must_use]
    pub fn of(frame: &Frame, q: &[f64]) -> Option<Rotation> {
        let i = frame.turn_coords()?.start;
        Some(Rotation {
            phi: [q[i], q[i + 1], q[i + 2]],
        })
    }

    /// Its matrix, `exp(phi)`.
    #[must_use]
    pub fn matrix(&self) -> M3 {
        exp(self.phi)
    }

    /// This turn turned further by d in the parent's frame (`d = h w1` in a step): `log(exp(d)
    /// exp(phi))`, the product taken on the quaternions.
    #[must_use]
    pub fn turned(&self, d: V3) -> Rotation {
        Rotation {
            phi: log_quat(quat_mul(exp_quat(d), exp_quat(self.phi))),
        }
    }

    /// The world turn of [`Rotation::turned`] per unit change of d at d: `J_l(d)` ([`jl`]),
    /// so that in a step `d theta1 / d w1 = h J_l(h w1)` where a coordinate of its own has
    /// `h`.
    #[must_use]
    pub fn turned_jac(d: V3) -> M3 {
        jl(d)
    }
}

/// Why a frame could not be built.
#[derive(Clone, Debug, PartialEq)]
pub struct GeomError(pub String);

impl std::fmt::Display for GeomError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for GeomError {}

impl Frame {
    /// A body's frame from its scene fields (`_B.__init__`'s kinematics):
    /// `R0 = _quat_mat(quaternion)`, the axis made unit.  A moving joint
    /// needs an axis and a coordinate index; a zero axis is refused as
    /// Python's `_unit` refuses it.
    ///
    /// # Errors
    ///
    /// A moving joint without an axis or a coordinate index, or with a zero axis.
    pub fn new(
        joint: Joint,
        position: V3,
        quaternion: [f64; 4],
        axis: Option<V3>,
        dof: Option<usize>,
    ) -> Result<Frame, GeomError> {
        let axis = match (joint, axis) {
            (Joint::Fixed, a) => match a {
                Some(a) => unit(a).ok_or_else(|| GeomError("a zero direction".into()))?,
                None => [0.0; 3],
            },
            // a ball's and a free body's turn has no axis (rung AC.3): one given is read as
            // nothing, as the field's doc says (the scene refuses an `axis` on either; rung
            // AC.4, AC.3's verifier's minor note 3)
            (Joint::Ball | Joint::Free, _) => [0.0; 3],
            (_, Some(a)) => unit(a).ok_or_else(|| GeomError("a zero direction".into()))?,
            (_, None) => return Err(GeomError("a moving body needs an axis".into())),
        };
        if joint != Joint::Fixed && dof.is_none() {
            return Err(GeomError("a moving body needs a coordinate index".into()));
        }
        let dof = if joint == Joint::Fixed { None } else { dof };
        Ok(Frame {
            joint,
            dof,
            r0: quat_mat(quaternion),
            p0: position,
            axis,
            coords: dof.map_or(0..0, |i| i..i + joint.n()),
            point: position,
            axis_b: [0.0; 3],
        })
    }

    /// This frame with its joint's point at c (world, at the scene's pose; rung AC.3): a
    /// ball's or a universal's `point`, a free body's centre of mass `p0 + R0 com`.
    #[must_use]
    pub fn at_point(mut self, c: V3) -> Frame {
        self.point = c;
        self
    }

    /// This frame with a universal joint's second axis b, made unit (rung AC.3).  The scene
    /// refuses an `axis_b` not across `axis_a` (`AXES_PARALLEL`) before a frame is made.
    ///
    /// # Errors
    ///
    /// A zero axis, as [`Frame::new`] refuses one.
    pub fn with_axis_b(mut self, b: V3) -> Result<Frame, GeomError> {
        self.axis_b = unit(b).ok_or_else(|| GeomError("a zero direction".into()))?;
        Ok(self)
    }

    /// The coordinates in q of a ball's or a free body's turn, the rotation vector (rung
    /// AC.3): a ball's three, a free body's last three; None for every other kind.
    #[must_use]
    pub fn turn_coords(&self) -> Option<Range<usize>> {
        match self.joint {
            Joint::Ball => Some(self.coords.clone()),
            Joint::Free => Some(self.coords.start + 3..self.coords.end),
            _ => None,
        }
    }

    /// A joint of more than one coordinate's own turn and shift at q (rung AC.3): its pose is
    /// `(R r0, point + shift + R (p0 - point))`, its own motion of the world
    /// `x -> R x + (point + shift - R point)`.  A cylindrical joint's turn about its axis and
    /// travel along it; a universal's `rot(axis_a, a) rot(axis_b, b)`; a ball's `exp(phi)`; a
    /// free body's `exp(phi)` and its centre of mass's travel.  None for the kinds of one
    /// coordinate or none, whose arithmetic is their own arms'.
    #[must_use]
    pub fn spatial(&self, q: &[f64]) -> Option<(M3, V3)> {
        let i = self.coords.start;
        match self.joint {
            Joint::Cylindrical => Some((rot(self.axis, q[i]), scale(q[i + 1], self.axis))),
            Joint::Universal => Some((
                matmul(&rot(self.axis, q[i]), &rot(self.axis_b, q[i + 1])),
                [0.0; 3],
            )),
            Joint::Ball => Some((exp([q[i], q[i + 1], q[i + 2]]), [0.0; 3])),
            Joint::Free => Some((
                exp([q[i + 3], q[i + 4], q[i + 5]]),
                [q[i], q[i + 1], q[i + 2]],
            )),
            Joint::Fixed | Joint::Slide | Joint::Hinge | Joint::Screw(_) => None,
        }
    }

    /// `TendonSolver.pose(b, q)`: (R, p) at coordinates q.
    #[must_use]
    pub fn pose(&self, q: &[f64]) -> Pose {
        match (self.joint, self.dof) {
            (Joint::Slide, Some(i)) => Pose {
                r: self.r0,
                p: add(self.p0, scale(q[i], self.axis)),
            },
            (Joint::Hinge, Some(i)) => Pose {
                r: matmul(&rot(self.axis, q[i]), &self.r0),
                p: self.p0,
            },
            // the turn about the axis through p0 and the travel along it at once: the travel
            // along the axis leaves the turn's axis where it was (rung X.3)
            (Joint::Screw(k), Some(i)) => Pose {
                r: matmul(&rot(self.axis, k.get() * q[i]), &self.r0),
                p: add(self.p0, scale(q[i], self.axis)),
            },
            // a joint of more than one coordinate (rung AC.3): its own turn R and shift
            (Joint::Cylindrical | Joint::Universal | Joint::Ball | Joint::Free, Some(_)) => {
                match self.spatial(q) {
                    Some((r, shift)) => Pose {
                        r: matmul(&r, &self.r0),
                        p: add(
                            add(self.point, shift),
                            crate::num::matvec(&r, sub(self.p0, self.point)),
                        ),
                    },
                    None => Pose {
                        r: self.r0,
                        p: self.p0,
                    },
                }
            }
            _ => Pose {
                r: self.r0,
                p: self.p0,
            },
        }
    }

    /// The velocity of the body's point at world x per unit rate of its own
    /// coordinate (`jac(b, x)`'s one nonzero column); zero for a fixed body.  A joint of
    /// more than one coordinate gives its first coordinate's, the one whose column needs no
    /// q (rung AC.3): a cylindrical's turn and a universal's `a` about the axis through its
    /// point, a ball's `rx` about x through its point, a free body's travel along x; every
    /// coordinate's column at q is `crate::chain::Kin::coord_col`'s.
    #[inline]
    #[must_use]
    pub fn jac_col(&self, x: V3) -> V3 {
        match self.joint {
            Joint::Fixed => [0.0; 3],
            Joint::Slide => self.axis,
            Joint::Hinge => cross(self.axis, sub(x, self.p0)),
            // the travel's axis and the turn's `axis x (x - p0)` per radian times the turn per
            // metre: the cross product drops the travel's own part of x - p0, so the column is
            // the same from the pose at q as from the scene's (rung X.3)
            Joint::Screw(k) => add(self.axis, scale(k.get(), cross(self.axis, sub(x, self.p0)))),
            // a cylindrical's point is its position, on its axis
            Joint::Cylindrical | Joint::Universal => cross(self.axis, sub(x, self.point)),
            Joint::Ball => cross([1.0, 0.0, 0.0], sub(x, self.point)),
            Joint::Free => [1.0, 0.0, 0.0],
        }
    }

    /// `TendonSolver._vel(b, x, u)`: u . (the velocity of the body's point at
    /// world x per unit rate of its coordinate), without building the column
    /// (the geometry's hot loop).  Only asked of a moving body.
    #[inline]
    #[must_use]
    pub fn vel(&self, x: V3, u: V3) -> f64 {
        if self.joint == Joint::Slide {
            dot(u, self.axis)
        } else if let Joint::Screw(_) = self.joint {
            dot(u, self.jac_col(x))
        } else if self.joint.n() > 1 {
            // its first coordinate's (rung AC.3), as `jac_col` gives it
            dot(u, self.jac_col(x))
        } else {
            let a = self.axis;
            let r = sub(x, self.p0);
            u[0] * (a[1] * r[2] - a[2] * r[1])
                + u[1] * (a[2] * r[0] - a[0] * r[2])
                + u[2] * (a[0] * r[1] - a[1] * r[0])
        }
    }

    /// `jac(b, x)`: the 3 x nq Jacobian of the body's point at world x, as
    /// three rows of nq.  A joint of more than one coordinate fills its first coordinate's
    /// column alone; `crate::chain::Kin::jac` fills them all at q (rung AC.3).
    #[must_use]
    pub fn jac(&self, x: V3, nq: usize) -> [Vec<f64>; 3] {
        let mut j = [vec![0.0; nq], vec![0.0; nq], vec![0.0; nq]];
        if let Some(i) = self.dof {
            let c = self.jac_col(x);
            for r in 0..3 {
                j[r][i] = c[r];
            }
        }
        j
    }

    /// [`Frame::jac`] written into `out`'s three rows, each refilled with nq
    /// zeros first (rung AL.8): the same values, in the caller's storage.
    pub fn jac_into(&self, x: V3, nq: usize, out: &mut [Vec<f64>; 3]) {
        for row in out.iter_mut() {
            row.clear();
            row.reserve_exact(nq);
            row.resize(nq, 0.0);
        }
        if let Some(i) = self.dof {
            let c = self.jac_col(x);
            for r in 0..3 {
                out[r][i] = c[r];
            }
        }
    }
}

#[cfg(test)]
#[expect(
    clippy::many_single_char_names,
    reason = "a test's quantities, named as in their derivation"
)]
mod tests {
    use super::{Frame, Joint, Turn};
    use crate::chain::Tree;
    use crate::num::{V3, dot, norm, sub};

    /// A screw of pitch p and hand s about a tilted axis through a point off
    /// the origin, its body turned at the pose.
    fn screw(p: f64, s: f64) -> Frame {
        let k = s * 2.0 * std::f64::consts::PI / p;
        Frame::new(
            Joint::Screw(Turn::new(k)),
            [0.03, -0.01, 0.1],
            [0.1, 0.2, -0.3, 0.927_361_849_549_570_4],
            Some([0.0, 0.6, 0.8]),
            Some(0),
        )
        .unwrap()
    }

    /// Rung X.3: a screw's pose travels q along its axis and turns its body
    /// by s 2 pi q / p about the axis through its position, so a point on
    /// the axis travels and nothing else, a turn of one pitch brings every
    /// point back across the axis, and the hand mirrors the turn; its
    /// Jacobian column (and `vel`, and the flat tree's column) is the pose's
    /// central difference.
    #[test]
    fn a_screws_pose_travels_and_turns_and_its_column_is_its_difference() {
        let (p, x0): (f64, V3) = (0.002, [0.004, 0.002, -0.003]);
        for s in [1.0, -1.0] {
            let f = screw(p, s);
            let a = f.axis;
            // one pitch: the same point across the axis, p along it
            let (at0, at1) = (f.pose(&[0.0]).point(x0), f.pose(&[p]).point(x0));
            let d = sub(at1, at0);
            assert!((dot(d, a) - p).abs() < 1e-15, "{s}: travels one pitch");
            assert!(
                norm(sub(d, crate::num::scale(dot(d, a), a))) < 1e-15,
                "{s}: a whole turn back across the axis"
            );
            for q in [0.0, 3e-4, -7e-4] {
                let pose = f.pose(&[q]);
                let x = pose.point(x0);
                let col = f.jac_col(x);
                let dq = 1e-7;
                let up = f.pose(&[q + dq]).point(x0);
                let down = f.pose(&[q - dq]).point(x0);
                let fd: Vec<f64> = (0..3).map(|c| (up[c] - down[c]) / (2.0 * dq)).collect();
                for c in 0..3 {
                    assert!(
                        (fd[c] - col[c]).abs() < 1e-6 * (1.0 + col[c].abs()),
                        "{s} at q {q}: column {col:?} against {fd:?}"
                    );
                }
                let u = [0.3, -0.4, 0.5];
                assert!((f.vel(x, u) - dot(u, col)).abs() < 1e-15);
                let tree = Tree::flat(vec![f.clone()]);
                let st = tree.at(&[q]);
                let flat = tree.kin(&st).col(0, x);
                assert!((0..3).all(|c| flat[c].to_bits() == col[c].to_bits()));
            }
            // the hand: the turn's sense about the axis by the right-hand rule is s
            let w = tree_spin(&f);
            assert!((dot(w, a) - s * 2.0 * std::f64::consts::PI / p).abs() < 1e-9);
        }
    }

    fn tree_spin(f: &Frame) -> V3 {
        let tree = Tree::flat(vec![f.clone()]);
        let st = tree.at(&[0.0]);
        tree.kin(&st).spin(0)
    }

    /// Rung X.3: a screw carried by a parent (a slide) has the flat screw's
    /// column with its axis and pivot carried, so its chained column is the
    /// chained pose's central difference.
    #[test]
    fn a_chained_screws_column_is_its_chained_poses_difference() {
        let base = Frame::new(
            Joint::Hinge,
            [0.0; 3],
            [0.0, 0.0, 0.0, 1.0],
            Some([1.0, 0.0, 0.0]),
            Some(0),
        )
        .unwrap();
        let mut s = screw(0.004, 1.0);
        s.dof = Some(1);
        let tree = Tree::new(vec![base, s], vec![None, Some(0)]).unwrap();
        let x0 = [0.004, 0.002, -0.003];
        let q = [0.3, 2e-4];
        let st = tree.at(&q);
        let x = st.poses[1].point(x0);
        let col = tree.kin(&st).col(1, x);
        let dq = 1e-7;
        let mut up = q;
        up[1] += dq;
        let mut down = q;
        down[1] -= dq;
        let (pu, pd) = (
            tree.at(&up).poses[1].point(x0),
            tree.at(&down).poses[1].point(x0),
        );
        for c in 0..3 {
            let fd = (pu[c] - pd[c]) / (2.0 * dq);
            assert!(
                (fd - col[c]).abs() < 1e-6 * (1.0 + col[c].abs()),
                "column {col:?}, difference {fd} at {c}"
            );
        }
    }
}
