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

use crate::num::{EYE, M3, V3, add, cross, div, dot, matmul, norm, py_round, scale, sub};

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
    /// Its joint's unit axis (world); zero for a fixed body.
    pub axis: V3,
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
            (_, Some(a)) => unit(a).ok_or_else(|| GeomError("a zero direction".into()))?,
            (_, None) => return Err(GeomError("a moving body needs an axis".into())),
        };
        if joint != Joint::Fixed && dof.is_none() {
            return Err(GeomError("a moving body needs a coordinate index".into()));
        }
        Ok(Frame {
            joint,
            dof: if joint == Joint::Fixed { None } else { dof },
            r0: quat_mat(quaternion),
            p0: position,
            axis,
        })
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
            _ => Pose {
                r: self.r0,
                p: self.p0,
            },
        }
    }

    /// The velocity of the body's point at world x per unit rate of its own
    /// coordinate (`jac(b, x)`'s one nonzero column); zero for a fixed body.
    #[inline]
    #[must_use]
    pub fn jac_col(&self, x: V3) -> V3 {
        match self.joint {
            Joint::Fixed => [0.0; 3],
            Joint::Slide => self.axis,
            Joint::Hinge => cross(self.axis, sub(x, self.p0)),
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
        } else {
            let a = self.axis;
            let r = sub(x, self.p0);
            u[0] * (a[1] * r[2] - a[2] * r[1])
                + u[1] * (a[2] * r[0] - a[0] * r[2])
                + u[2] * (a[0] * r[1] - a[1] * r[0])
        }
    }

    /// `jac(b, x)`: the 3 x nq Jacobian of the body's point at world x, as
    /// three rows of nq.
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
}
