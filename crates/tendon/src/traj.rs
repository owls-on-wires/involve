//! The trajectory's frame and meta (`TendonSolver.state` and `traj_meta`):
//! what trajectory.npz (format version 1, the Python engine's `involve/
//! trajectory.py`) holds for a tendon run, read from the solver at an
//! output frame.  Writing the file is the `involve-output` crate's.
//!
//! The trajectory format was made for the particle solver (rung P.2); the
//! tendon mode fills it as follows, exactly as `state()` does:
//!
//! - **bodies** (`X`, `Q`, `V`, `W`, `angle`): every body of the scene, in
//!   its order.  `X` is the centre of mass in the world (`p + R com` at the
//!   body's pose); `Q` the scene's quaternion (x, y, z, w) as written, a
//!   hinge's turned by its angle about its axis (`quat_mul([a sin(th/2),
//!   cos(th/2)], q0)`); `V` the centre of mass's velocity (a slide's rate
//!   along its axis; a hinge's `W x (X - p0)`); `W` a hinge's rate about its
//!   axis (0 for slides and fixed bodies); `angle` a hinge's coordinate (0
//!   for the others).  A body in a chain (rung M.4b, serial joints) is in
//!   the world all the same: `X` its pose's, `Q` the scene's quaternion
//!   turned by its own hinge and then by its parents' (`C_b`'s rotation),
//!   `V` and `W` through every coordinate that moves it; `angle` stays its
//!   own coordinate, relative to its parent.
//! - **particles** (`x`, `tension`): each route's polyline as the
//!   particles - an end's or a via's point, a wrap's in-tangent point,
//!   marker and out-tangent point, a drum's take-off - cable after cable;
//!   the tension on each point is its segment's, and each cable's last
//!   point carries 0 (trajectory.py: "a cable's last entry is 0").
//! - **the particle solver's own fields**, which the tendon mode does not
//!   have, at their neutral values: `ctype` 0 (free) and `cbody` -1 (no
//!   body), both int32; `reaction` zero; `bb_depth_end` no samples (shape
//!   F x 0).
//! - `motor_current`: a motor's current on its current line (rung S.3,
//!   1.3.0's item 6: [`Solver::motor_current`]), NaN for every body
//!   whose motor declares none and for every body with no motor (as every
//!   run before S.3 wrote it).
//! - `motor_torque`: a hinge's drive force (a motor's torque, or the
//!   torque holding a prescribed or held joint), 0 elsewhere
//!   ([`Solver::motor_torque`]).
//!
//! The meta: the bodies' names, each cable's particle range and each
//! particle's material coordinate as laid (`s_lay` at the point's segment,
//! the last point at the route's end), `samples` 0, `substep` the step,
//! the scene's path, `mode` "tendon"; the runner adds `output_rate` and
//! `duration`, the writer the version.
//!
//! Frames and signs: world frame, metres, radians, right-handed; a hinge's
//! angle and rate by the right-hand rule about its unit axis.

use involve_geom::num::{V3, add, cross, exp_quat, scale, sub};
use involve_geom::pose::{Frame, Joint, quat_mul};
use involve_scene::json::Json;

use crate::solver::Solver;

/// One output frame of trajectory.npz (`TendonSolver.state()`), its arrays
/// flat in C order.
#[derive(Clone, Debug)]
pub struct TrajFrame {
    /// Time (s).
    pub t: f64,
    /// Each body's centre of mass (world, m): nb x 3.
    pub x_body: Vec<V3>,
    /// Each body's orientation (x, y, z, w): nb x 4.
    pub q_body: Vec<[f64; 4]>,
    /// Each body's centre-of-mass velocity (m/s): nb x 3.
    pub v_body: Vec<V3>,
    /// Each body's angular velocity (rad/s): nb x 3.
    pub w_body: Vec<V3>,
    /// Each hinge's angle (rad), 0 for the other bodies: nb.
    pub angle: Vec<f64>,
    /// Every route point (world, m), cable after cable: n x 3.
    pub x: Vec<V3>,
    /// The tension on each point (N): its segment's, a cable's last 0.
    pub tension: Vec<f64>,
    /// Each body's motor torque (N m): nb.
    pub motor_torque: Vec<f64>,
    /// Each body's motor current (A), NaN where it has none: nb.
    pub motor_current: Vec<f64>,
}

/// A turn by `th` about the unit `axis` as a quaternion (x, y, z, w):
/// `[axis sin(th / 2), cos(th / 2)]`, as a hinge's orientation is turned.
fn turn(axis: V3, th: f64) -> [f64; 4] {
    let half = th / 2.0;
    let (s, c) = (half.sin(), half.cos());
    [axis[0] * s, axis[1] * s, axis[2] * s, c]
}

/// A joint of more than one coordinate's own turn at q as a quaternion (rung AC.4; AC.0-derive
/// section 4's own motion): a cylindrical's about its axis, a universal's `q(axis_a, a) q(axis_b,
/// b)`, a ball's and a free body's `exp(phi)`; the identity for every other kind (each of
/// which [`Solver::traj_frame`] turns by its own arm).
fn own_turn(f: &Frame, q: &[f64]) -> [f64; 4] {
    let i = f.coords.start;
    match f.joint {
        Joint::Cylindrical => turn(f.axis, q[i]),
        Joint::Universal => quat_mul(turn(f.axis, q[i]), turn(f.axis_b, q[i + 1])),
        Joint::Ball => exp_quat([q[i], q[i + 1], q[i + 2]]),
        Joint::Free => exp_quat([q[i + 3], q[i + 4], q[i + 5]]),
        Joint::Fixed | Joint::Slide | Joint::Hinge | Joint::Screw(_) => [0.0, 0.0, 0.0, 1.0],
    }
}

impl Solver {
    /// This instant's trajectory frame (`state()`).
    #[must_use]
    pub fn traj_frame(&self) -> TrajFrame {
        let md = &self.model;
        let ev = &self.last;
        let nb = md.bodies.len();
        let mut x_body = vec![[0.0; 3]; nb];
        let mut q_body = vec![[0.0; 4]; nb];
        let mut v_body = vec![[0.0; 3]; nb];
        let mut w_body = vec![[0.0; 3]; nb];
        let mut angle = vec![0.0; nb];
        let mt = self.motor_torque();
        let mut motor_torque = vec![0.0; nb];
        let tree = &md.tree;
        // serial joints (rung M.4b): each body's carrying rotation as a quaternion, parents
        // first (a hinge's own turn about its scene axis on its parent's; a slide's none)
        let mut carry = vec![[0.0, 0.0, 0.0, 1.0]; if tree.has_chains() { nb } else { 0 }];
        if tree.has_chains() {
            for &bi in tree.order() {
                let b = &md.bodies[bi];
                let up = tree.parent(bi).map_or([0.0, 0.0, 0.0, 1.0], |p| carry[p]);
                carry[bi] = match b.dof() {
                    // a joint of more than one coordinate's own turn (rung AC.4)
                    Some(_) if b.frame.joint.n() > 1 => quat_mul(up, own_turn(&b.frame, &self.q)),
                    Some(i) if !b.is_slide() => quat_mul(up, turn(b.frame.axis, self.q[i])),
                    _ => up,
                };
            }
        }
        let kin = tree.kin(&ev.joints);
        for b in &md.bodies {
            let pose = &ev.joints.poses[b.i];
            let xb = pose.point(b.com);
            x_body[b.i] = xb;
            q_body[b.i] = b.q0;
            if tree.in_chain(b.i) {
                // in a chain: the scene's quaternion carried by the body's own turn and its
                // parents' (`C_b`'s rotation, the frames' order: the parent's last), the centre
                // of mass's velocity and the angular velocity through every coordinate that
                // moves it; `angle` its own coordinate, relative to its parent
                q_body[b.i] = quat_mul(carry[b.i], b.q0);
                v_body[b.i] = kin.velocity(b.i, xb, &self.v);
                w_body[b.i] = kin.omega(b.i, &self.v);
                // `angle` a hinge's own coordinate (the owner's ruling 5 (a), rung AC.4): zero
                // for a joint of more than one coordinate, whose coordinates are read through
                // tendon.npz's columns
                if let Some(dof) = b.dof()
                    && !b.is_slide()
                    && b.frame.joint.n() <= 1
                {
                    angle[b.i] = self.q[dof];
                    motor_torque[b.i] = mt[b.i];
                }
                continue;
            }
            let Some(dof) = b.dof() else { continue };
            let axis = b.frame.axis;
            if let Some(k) = b.turn() {
                // a screw (rung X.3): turned by k q about its axis as it travels q along it, its
                // `angle` the turn (X.0's section c.4), its centre of mass's velocity the travel's
                // and the turn's about the axis through its position carried
                let th = k * self.q[dof];
                let half = th / 2.0;
                let (s, c) = (half.sin(), half.cos());
                q_body[b.i] = quat_mul([axis[0] * s, axis[1] * s, axis[2] * s, c], b.q0);
                let w = scale(k * self.v[dof], axis);
                w_body[b.i] = w;
                v_body[b.i] = add(scale(self.v[dof], axis), cross(w, sub(xb, b.frame.p0)));
                angle[b.i] = th;
                motor_torque[b.i] = mt[b.i];
            } else if b.is_slide() {
                v_body[b.i] = scale(self.v[dof], axis);
            } else {
                let th = self.q[dof];
                let half = th / 2.0;
                let (s, c) = (half.sin(), half.cos());
                q_body[b.i] = quat_mul([axis[0] * s, axis[1] * s, axis[2] * s, c], b.q0);
                let w = scale(self.v[dof], axis);
                w_body[b.i] = w;
                v_body[b.i] = cross(w, sub(xb, b.frame.p0));
                angle[b.i] = th;
                motor_torque[b.i] = mt[b.i];
            }
        }
        let mut x = Vec::new();
        let mut tension = Vec::new();
        for (gc, sg) in ev.geo.iter().zip(&ev.segs) {
            x.extend_from_slice(&gc.pts);
            let start = tension.len();
            tension.extend(gc.pseg.iter().map(|&j| sg.p[j]));
            // the last point's tension is the cable's end, 0
            if tension.len() > start
                && let Some(last) = tension.last_mut()
            {
                *last = 0.0;
            }
        }
        TrajFrame {
            t: self.t,
            x_body,
            q_body,
            v_body,
            w_body,
            angle,
            x,
            tension,
            motor_torque,
            motor_current: self.motor_current(),
        }
    }

    /// The trajectory's meta (`traj_meta()`), read from the last
    /// evaluation's polylines (the lay's, at the run's start), its keys in
    /// the Python's order: `bodies`, `cables` (each `name`, `start`, `end`,
    /// `s`, and on a closed cord `closed`: true, rung AB.5), `samples`,
    /// `substep`, `scene`, `mode`.
    #[expect(
        clippy::cast_possible_wrap,
        reason = "counts and indices written into an event or a reply: far below i64::MAX"
    )]
    pub fn traj_meta(&self) -> Vec<(String, Json)> {
        let md = &self.model;
        let mut cabs = Vec::new();
        let mut start = 0i64;
        for (c, gc) in md.cables.iter().zip(&self.last.geo) {
            let n = gc.pts.len() as i64;
            let s = gc
                .pseg
                .iter()
                .map(|&j| Json::Float(c.s_lay[j.min(c.k)]))
                .collect();
            let mut cab = vec![
                ("name".into(), Json::Str(c.name.clone())),
                ("start".into(), Json::Int(start)),
                ("end".into(), Json::Int(start + n)),
                ("s".into(), Json::Array(s)),
            ];
            // a closed cord (rung AB.5): `closed`, its points' last the first's place, the loop
            // closed; an open cord's entry is as it was
            if c.closed {
                cab.push(("closed".into(), Json::Bool(true)));
            }
            cabs.push(Json::Object(cab));
            start += n;
        }
        vec![
            (
                "bodies".into(),
                Json::Array(
                    md.bodies
                        .iter()
                        .map(|b| Json::Str(b.name.clone()))
                        .collect(),
                ),
            ),
            ("cables".into(), Json::Array(cabs)),
            ("samples".into(), Json::Int(0)),
            ("substep".into(), Json::Float(md.h)),
            (
                "scene".into(),
                md.scene_path.clone().map_or(Json::Null, Json::Str),
            ),
            ("mode".into(), Json::Str("tendon".into())),
        ]
    }
}
