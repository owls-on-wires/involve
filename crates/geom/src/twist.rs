//! The twisted segment (rung J.3, goal-v1.9.0's item 1): a segment of a
//! cord between two `end` nodes whose length is the helix a fibre runs
//! when the segment is twisted about an axis by its two bodies' relative
//! turn.  The twisted string actuator's kinematics (Würtz et al. 2010;
//! Palli et al., IEEE/ASME T-Mech 18(2) 2013; Gaponov et al., T-Mech 19(4)
//! 2014): a fibre twisted theta at radius r over an axial reach S runs
//!
//! ```text
//! P = sqrt(S^2 + (r theta)^2),
//! ```
//!
//! and by virtual work on that length the tension T pulls the far body
//! along the axis by T S / P and turns the turning body by T r^2 theta / P.
//!
//! Frames and signs:
//!
//! - **The surface** ([`Cylinder`]) is the cylinder the fibre lies on: a
//!   `point` on its axis, the unit `axis` and the `radius` r, all in the
//!   first node's body's frame, with a cylinder guide's names and meaning.
//!   The arithmetic takes it as a parameter ([`Twist::eval`]), not as a
//!   constant of the segment, so that a later batch can hand it a guide.
//! - **The twist angle** theta is `2 pi n0` (the turns laid at the lay)
//!   plus the turn about u since the lay of the first node's body, less the
//!   second node's body's:
//!   `theta = 2 pi n0 + sum_A share_i (q_i - q_lay_i) - sum_B share_i (q_i - q_lay_i)`,
//!   each sum over the hinges on that node's body's chain (itself and its
//!   parents), `share_i = a_i . u` (+-1; the owner's ruling 1 of
//!   2026-11-25).  A hinge about another axis has no such share (its turn
//!   would move the axis and make theta depend on the path taken), so
//!   [`shares`] refuses it.  A ring turning against a slide twists the
//!   segment; two bodies turning together (a hinge both chains share) do
//!   not.
//! - **The reach** `S = u . (x_B - x_A)`, x the nodes' tie points in the
//!   world (an end's `point`: where the fibre is tied, on the clamp, off the
//!   axis), u the axis in the world.  Every hinge on either chain being
//!   parallel to u, u does not turn: du/dq = 0.
//! - **The derivative**, per node: node A's block
//!   `dP/dq = -(S / P) u . J_A(x_A) + (r^2 theta / P) share_A`, node B's
//!   `+(S / P) u . J_B(x_B) - (r^2 theta / P) share_B`, J a body point's
//!   velocity per unit rate; the segment's row G is their sum
//!   (`crates/geom/tests/jacobians.rs` holds each against a central
//!   difference).
//! - **The polyline** ([`TwistEval::helix`]): from `x_A` to `x_B`, its inner
//!   points on the surface, turning by -theta about u from `x_A`'s angle
//!   plus the tie points' angular offset (wrapped into (-pi, pi]) spread
//!   evenly, its axial place linear: the fibre's line, which the route
//!   check judges and the cable's line draws.

use crate::chain::Tree;
use crate::num::{V3, add, cross, dot, norm, scale, sub};
use crate::pose::{GeomError, Joint, Pose, perp, unit};
use crate::route::PointRates;

const TAU: f64 = 2.0 * std::f64::consts::PI;

/// Pieces a turn of the fibre helix's polyline: the chord of 1 / 24 of a
/// turn sags `r (1 - cos(pi / 24))` = 0.86 % of the radius inside the
/// surface (`a_helix_piece_sags_under_a_hundredth_of_its_radius`), so the
/// route check judges the fabric within a hundredth of its radius, and a
/// sheath's 10.8 turns are 264 points a frame.
pub const TWIST_PER_TURN: usize = 24;

/// The most pieces [`TwistEval::pieces`] gives: [`TWIST_PER_TURN`] a turn up
/// to 100 turns (`TWIST_PIECES_MAX / TWIST_PER_TURN`), and past them this
/// many spread over the turns, coarser than a turn's 24.  A free ring a
/// motor spins has no bound on its turns, and without one the route check
/// would sample a polyline the turns' length every frame (a ring spun to
/// 1e10 rad, 3.8e10 points); the sheath's 10.8 turns and the twisted
/// string actuators of the literature (tens of turns) are under it.
/// trajectory.npz's polyline, fixed at the lay, is held to it too: 2401
/// points a frame at most (`the_pieces_are_a_turns_24_up_to_their_cap`).
pub const TWIST_PIECES_MAX: usize = 100 * TWIST_PER_TURN;

/// The most angle (rad) a hinge on a twisted segment's chain may turn off
/// the twist's axis u and still count as turning about it (rung J.3,
/// attempt 3; attempt 2's 1e-9 refused a scene written to 7 digits).  The
/// bound is the scene's precision, not the arithmetic's: a scene carries
/// its maker's decimals, 7 significant digits (each component of a unit
/// axis or a quaternion rounded by up to 5e-8), and a hinge's world axis is
/// its body's quaternion (4 components, its rotation off by up to
/// `2 x sqrt(4) x 5e-8` = 2e-7 rad) times its declared axis (3 components,
/// `sqrt(3) x 5e-8` = 8.7e-8 rad), against u built the same way: two such
/// axes differ by up to `2 x (2e-7 + 8.7e-8)` = 5.7e-7 rad
/// (`the_parallel_tolerance_holds_a_scenes_seven_digits`).  1e-6 is
/// `involve_design::routes::COAXIAL`'s value, the project's tolerance for
/// the same axis written twice in a scene.  What a hinge that far off
/// costs: theta's share is `cos(eps)`, 5e-13 short of 1, and its turn
/// carries u round a cone of half-angle eps, so the reach moves by at most
/// `2 eps |x_B - x_A|` however many turns it takes (bounded, not growing
/// with the turn), 2e-6 of the segment's span; a hinge truly about another
/// axis (1e-3 rad off, the refusal's test) is a thousand times past it.
pub const TWIST_PARALLEL: f64 = 1e-6;

/// The angle (rad, in `[0, pi/2]`) between the line of `a` and the line of
/// `u`, both unit: a hinge turning either way round about u is on its line.
#[must_use]
pub fn off_axis(a: V3, u: V3) -> f64 {
    norm(cross(a, u)).atan2(dot(a, u).abs())
}

/// The surface a twisted segment's fibre lies on: a cylinder, in the first
/// node's body's frame (a cylinder guide's `point`, `axis` and `radius`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cylinder {
    /// A point on the axis (body frame, m).
    pub point: V3,
    /// The unit axis (body frame).
    pub axis: V3,
    /// The radius r (m), > 0.
    pub radius: f64,
}

impl Cylinder {
    /// The surface of `point`, `axis` (made unit) and `radius`.
    ///
    /// # Errors
    ///
    /// A zero axis, or a radius not above zero.
    pub fn new(point: V3, axis: V3, radius: f64) -> Result<Cylinder, GeomError> {
        let axis = unit(axis).ok_or_else(|| GeomError("a zero axis".into()))?;
        if radius.is_nan() || radius <= 0.0 {
            return Err(GeomError(format!("a radius {radius} not above zero")));
        }
        Ok(Cylinder {
            point,
            axis,
            radius,
        })
    }
}

/// A twisted segment's nodes and lay: everything but its surface.
#[derive(Clone, Debug, PartialEq)]
pub struct Twist {
    /// The turns laid at the lay, as an angle: 2 pi n0 (rad).
    pub theta0: f64,
    /// The two nodes' bodies.
    pub bodies: [usize; 2],
    /// The two tie points, each in its body's frame (m).
    pub points: [V3; 2],
    /// Each node's chain's hinges: (coordinate, a . u).
    pub shares: [Vec<(usize, f64)>; 2],
    /// The turn the shares read at the lay, `sum_A share q_lay - sum_B
    /// share q_lay` (rad; [`Twist::set_lay`]): what "since the lay" takes
    /// away.
    pub lay: f64,
}

/// A twisted segment at coordinates q.
#[derive(Clone, Debug, PartialEq)]
pub struct TwistEval {
    /// The twist angle theta (rad).
    pub theta: f64,
    /// The reach `S = u . (x_B - x_A)` (m, signed).
    pub reach: f64,
    /// The helix's length P (m).
    pub len: f64,
    /// The surface's radius r (m).
    pub radius: f64,
    /// The axis u (world, unit).
    pub axis: V3,
    /// The surface's point on the axis (world).
    pub centre: V3,
    /// The tie points (world).
    pub ends: [V3; 2],
    /// Each node's block of dP/dq (nq each).
    pub blocks: [Vec<f64>; 2],
}

/// Each hinge on body `b`'s chain (itself, then its parents) with its share
/// of the turn about `u` (unit, world), `a . u`; slides and fixed bodies
/// turn nothing.
///
/// # Errors
///
/// The first hinge on the chain whose axis is off u's line by more than
/// [`TWIST_PARALLEL`] ([`off_axis`]): its body's index and that angle
/// (rad), for the caller to name.
pub fn shares(tree: &Tree, b: usize, u: V3) -> Result<Vec<(usize, f64)>, (usize, f64)> {
    let mut out = Vec::new();
    for &c in tree.chain(b) {
        let f = &tree.frames()[c];
        let (Joint::Hinge, Some(i)) = (f.joint, f.dof) else {
            continue;
        };
        let off = off_axis(f.axis, u);
        if off.is_nan() || off > TWIST_PARALLEL {
            return Err((c, off));
        }
        out.push((i, dot(f.axis, u)));
    }
    Ok(out)
}

impl Twist {
    /// The shares' turn at q: `sum_A share q - sum_B share q` (rad).
    fn turned(&self, q: [&[f64]; 2]) -> f64 {
        let side = |k: usize| -> f64 { self.shares[k].iter().map(|&(i, s)| s * q[k][i]).sum() };
        side(0) - side(1)
    }

    /// The lay (rung J.3, "since the lay"): the shares' turn at the lay's
    /// coordinates `q_lay` (a driven body at its table's first value) is
    /// what the twist counts its turns from.
    pub fn set_lay(&mut self, q_lay: &[f64]) {
        self.lay = self.turned([q_lay, q_lay]);
    }

    /// The twist angle at q (node A's coordinates `q[0]`, node B's `q[1]`;
    /// the solver passes the same q twice, the Jacobian's test moves one).
    #[must_use]
    pub fn angle(&self, q: [&[f64]; 2]) -> f64 {
        self.theta0 + (self.turned(q) - self.lay)
    }

    /// The segment at q on `surface`: node k's body at `poses[k]`, its
    /// points' rates from `frames[k]`, its coordinates `q[k]` (the solver
    /// passes one of each twice).
    #[must_use]
    #[expect(
        clippy::many_single_char_names,
        reason = "the symbols of the formulas the module's doc states"
    )]
    pub fn eval<J: PointRates + ?Sized>(
        &self,
        surface: &Cylinder,
        frames: [&J; 2],
        poses: [&Pose; 2],
        q: [&[f64]; 2],
        nq: usize,
    ) -> TwistEval {
        let u = poses[0].dir(surface.axis);
        let centre = poses[0].point(surface.point);
        let xa = poses[0].point(self.points[0]);
        let xb = poses[1].point(self.points[1]);
        let s = dot(u, sub(xb, xa));
        let theta = self.angle(q);
        let r = surface.radius;
        let rt = r * theta;
        let p = (s * s + rt * rt).sqrt();
        // the gradient's two coefficients: d P / d S and d P / d theta (none at P = 0, where
        // the fibre has no length to pull, as a span of no length has no direction)
        let (cs, ct) = if p > 0.0 {
            (s / p, r * rt / p)
        } else {
            (0.0, 0.0)
        };
        let mut a = vec![0.0; nq];
        frames[0].each_vel(self.bodies[0], xa, u, |i, v| a[i] -= cs * v);
        for &(i, sh) in &self.shares[0] {
            a[i] += ct * sh;
        }
        let mut b = vec![0.0; nq];
        frames[1].each_vel(self.bodies[1], xb, u, |i, v| b[i] += cs * v);
        for &(i, sh) in &self.shares[1] {
            b[i] -= ct * sh;
        }
        TwistEval {
            theta,
            reach: s,
            len: p,
            radius: r,
            axis: u,
            centre,
            ends: [xa, xb],
            blocks: [a, b],
        }
    }
}

impl TwistEval {
    /// The segment's row of dP/dq: the two nodes' blocks summed.
    #[must_use]
    pub fn row(&self) -> Vec<f64> {
        self.blocks[0]
            .iter()
            .zip(&self.blocks[1])
            .map(|(a, b)| a + b)
            .collect()
    }

    /// `dP/d(x_B)`, the pull on the second node per unit tension: (S / P) u
    /// along the axis (the first node's is its negative).  What the
    /// segment's tension does to its bodies as a force, in place of a
    /// span's direction (a slide's friction reads it); its torque about
    /// the axis is in the row, not here.
    #[must_use]
    pub fn pull(&self) -> V3 {
        if self.len > 0.0 {
            scale(self.reach / self.len, self.axis)
        } else {
            [0.0; 3]
        }
    }

    /// The pieces [`TwistEval::helix`] takes at this twist:
    /// [`TWIST_PER_TURN`] a turn, at least a turn's, at most
    /// [`TWIST_PIECES_MAX`] (a twist that is not a number takes a turn's).
    #[must_use]
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss,
        reason = "a count between TWIST_PER_TURN and TWIST_PIECES_MAX, whole and positive: exact either way"
    )]
    pub fn pieces(&self) -> usize {
        // `max` takes 1 over a NaN: a twist that is not a number is a turn
        let turns = (self.theta.abs() / TAU).ceil().max(1.0);
        (turns * TWIST_PER_TURN as f64).min(TWIST_PIECES_MAX as f64) as usize
    }

    /// The fibre's line in `pieces` pieces (`pieces + 1` points): from the
    /// first tie point to the second, its inner points on the surface at
    /// the axial place linear in the piece, turning about u from the first
    /// tie point's angle by -theta plus the tie points' angular offset
    /// wrapped into (-pi, pi] (the first node's body turning by +dq turns
    /// its tie point by +dq and twists the fibre by +dq: going from it to
    /// the second the fibre turns back by theta).  A tie point on the axis
    /// takes [`perp`] of the axis as its angle's origin.
    #[must_use]
    #[expect(
        clippy::cast_precision_loss,
        reason = "a count of pieces far below 2^53: exact in f64"
    )]
    pub fn helix(&self, pieces: usize) -> Vec<V3> {
        let axis = self.axis;
        let pieces = pieces.max(1);
        let radial = |x: V3| {
            let d = sub(x, self.centre);
            let z = dot(d, axis);
            (z, sub(d, scale(z, axis)))
        };
        let (za, ra) = radial(self.ends[0]);
        let (zb, rb) = radial(self.ends[1]);
        let e1 = unit(ra).unwrap_or_else(|| perp(axis));
        let e2 = cross(axis, e1);
        let phi_b = dot(rb, e2).atan2(dot(rb, e1));
        let off = phi_b + self.theta;
        let off = off - TAU * (off / TAU).round();
        let turn = -self.theta + off;
        let mut out = Vec::with_capacity(pieces + 1);
        out.push(self.ends[0]);
        for k in 1..pieces {
            let frac = k as f64 / pieces as f64;
            let (cos, sin) = ((frac * turn).cos(), (frac * turn).sin());
            let along = za + frac * (zb - za);
            let rad = add(scale(cos, e1), scale(sin, e2));
            out.push(add(
                self.centre,
                add(scale(along, axis), scale(self.radius, rad)),
            ));
        }
        out.push(self.ends[1]);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Rule 5 of the rung's notes: a piece of 1 / `TWIST_PER_TURN` of a
    /// turn sags under a hundredth of the radius inside the surface.
    #[test]
    #[expect(clippy::cast_precision_loss, reason = "a small count: exact in f64")]
    fn a_helix_piece_sags_under_a_hundredth_of_its_radius() {
        let sag = 1.0 - (std::f64::consts::PI / TWIST_PER_TURN as f64).cos();
        assert!(sag < 0.01, "{sag}");
    }

    /// The pieces: a turn's 24 at least, 24 a turn up to the cap, the cap
    /// past it (a ring spun 1e10 rad), and a turn's for a twist that is not
    /// a number.
    #[test]
    fn the_pieces_are_a_turns_24_up_to_their_cap() {
        let at = |theta: f64| {
            TwistEval {
                theta,
                reach: 0.0,
                len: 0.0,
                radius: 0.01,
                axis: [0.0, 0.0, 1.0],
                centre: [0.0; 3],
                ends: [[0.01, 0.0, 0.0], [0.01, 0.0, 0.1]],
                blocks: [Vec::new(), Vec::new()],
            }
            .pieces()
        };
        assert_eq!(at(0.0), TWIST_PER_TURN);
        assert_eq!(at(-10.8 * TAU), 11 * TWIST_PER_TURN);
        assert_eq!(at(1e10), TWIST_PIECES_MAX);
        assert_eq!(at(f64::INFINITY), TWIST_PIECES_MAX);
        assert_eq!(at(f64::NAN), TWIST_PER_TURN);
        assert_eq!(TWIST_PIECES_MAX / TWIST_PER_TURN, 100);
    }

    /// The polyline ends on the tie points, its inner points on the
    /// surface, and its turn is the twist's when the tie points line up.
    #[test]
    #[expect(
        clippy::float_cmp,
        reason = "the polyline's ends are the tie points themselves, copied and not computed"
    )]
    fn the_helix_ends_on_its_tie_points_and_lies_on_its_surface() {
        let ev = TwistEval {
            theta: 3.0 * TAU,
            reach: 0.1,
            len: 0.0,
            radius: 0.005,
            axis: [0.0, 0.0, -1.0],
            centre: [0.0; 3],
            ends: [[0.005, 0.0, 0.0], [0.005, 0.0, -0.1]],
            blocks: [Vec::new(), Vec::new()],
        };
        let n = ev.pieces();
        assert_eq!(n, 3 * TWIST_PER_TURN);
        let pts = ev.helix(n);
        assert_eq!(pts.len(), n + 1);
        assert_eq!(pts[0], ev.ends[0]);
        assert_eq!(pts[n], ev.ends[1]);
        for p in &pts {
            let r = (p[0] * p[0] + p[1] * p[1]).sqrt();
            assert!((r - 0.005).abs() < 1e-15, "{p:?}");
        }
        // a quarter of a turn in: turned by -theta's quarter about -z, so by +pi/2 about z...
        // three turns over n pieces: a piece is 2 pi / TWIST_PER_TURN
        let k = TWIST_PER_TURN / 4;
        let p = pts[k];
        assert!(
            (p[0]).abs() < 1e-15 && (p[1] - 0.005).abs() < 1e-15,
            "{p:?}"
        );
    }
}
