//! The tendon mode's model of a scene: `TendonSolver.__init__` and
//! `_compile` / `_lay` of the Python engine's `involve/tendon.py`.
//!
//! Bodies on tier-1 joints, one coordinate each (a slide's travel along its
//! axis in m, a hinge's angle about its axis through its position in rad,
//! right-handed; q = 0 is the scene's pose), each on the world or (rung
//! M.4b, serial joints) on a parent body that carries it, its coordinate
//! then relative to the parent ([`Model::tree`]).  A moving body's generalized
//! mass is its mass on a slide and its inertia about the axis through its
//! position on a hinge (the parallel-axis term from its centre of mass).
//! Drives prescribe a coordinate (`angle`: a table, `velocity`: a rate);
//! stops are two face guides whose gap is their geometry; slide friction
//! is Coulomb against the joint's reaction across its axis, mu the joint's
//! own or the friction table's of the body's material and its parent's
//! (with no parent the joint slides on the world, its own mu against it;
//! rung M.6).  Cables are
//! routes of nodes ([`involve_geom::route`]); each segment has its own rest
//! length, laid at t = 0 from the route's own length at its pretension
//! (`_lay`).
//!
//! Rung R.4 adds the rest of the drives and joint effects (the Python engine's
//! rungs 5.1 and 5.2, before phase R): the `motor` (its torque-speed line, the driver's
//! `torque_limit`, a `duty` table), the no-back (`true`: held both ways
//! while the duty is 0; `+1` / `-1`: held only against turning the other
//! way), `duty_cap` (the duty's magnitude capped by the joint's own angle,
//! the second column while the duty is positive, the third while
//! negative), an `angle` table handed to its joint's motor after its last
//! time ([`Model::released`]), a joint's `drag` (a constant Coulomb bound:
//! N on a slide, N m on a hinge) and a hinge's thrust bearing (`mu` x
//! `radius` x the axial pull, lagged a step: `THRUST_LAG`).
//!
//! Still refused, with a message naming why: a mass taken from a mesh's
//! volume and its density (trimesh's mass properties).  No scene of the
//! reference set (T1, T2, L5) uses it, so no rung of phase R needs it;
//! `involve check` refuses it as `involve run` does (rung S.3, 1.3.0's
//! item 4).

use std::collections::HashMap;
use std::path::PathBuf;

use involve_geom::chain::{Joints, Tree};
use involve_geom::consts::{PIN_LAG_GAIN, STEP};
use involve_geom::contact::{Arc, Convex, Surface};
use involve_geom::num::{M3, V3, add, dot, matmul, matvec, norm, scale, sub, transpose};
use involve_geom::pose::{Frame, Joint, unit};
use involve_geom::route::{self, Circle, NodeGeom, RouteNode};
use involve_scene::error::Path;
use involve_scene::tendons::{BumperLay, ForceLaw, NoBack, NodeKind, SpringLay, TendonPretension};
use involve_scene::{DriveKind, Kind, Scene};

use crate::Error;

/// One body: its frame and joint, its mass about the joint
/// (`tendon._B`).
#[derive(Clone, Debug)]
pub struct Body {
    /// The scene's name.
    pub name: String,
    /// Its index in the scene's bodies (and the poses).
    pub i: usize,
    /// The scene's kind (`driven` is a hinge whose angle is prescribed).
    pub kind: Kind,
    /// Its joint, pose at q = 0 and coordinate index.
    pub frame: Frame,
    /// The scene's quaternion (x, y, z, w), as written: the trajectory's
    /// orientation at q = 0.
    pub q0: [f64; 4],
    /// Mass (kg; 0 when the scene gives none).
    pub mass: f64,
    /// Centre of mass, body frame.
    pub com: V3,
    /// Inertia about the centre of mass, body frame (zero when the scene
    /// gives none): a chained body's angular momentum (rung M.4b).
    pub inertia: M3,
    /// Generalized mass: the mass (slide), the inertia about the axis
    /// (hinge), 0 (fixed).
    pub gmass: f64,
    /// Its material (the friction table's).
    pub material: String,
    /// Its mesh's path, if it has one (the route monitor's, rung R.5).
    pub mesh: Option<PathBuf>,
}

impl Body {
    /// The coordinate's index, if the body moves.
    #[must_use]
    pub fn dof(&self) -> Option<usize> {
        self.frame.dof
    }

    /// A slide (as opposed to a hinge, a screw or a fixed body).
    #[must_use]
    pub fn is_slide(&self) -> bool {
        self.frame.joint == Joint::Slide
    }

    /// A screw's turn per metre of its travel (rad/m, s 2 pi / p, signed by
    /// its hand; rung X.3), None for every other joint: a motor's torque on
    /// it is this times the torque on its travel, its rate of turn this
    /// times its coordinate's rate.
    #[must_use]
    pub fn turn(&self) -> Option<f64> {
        match self.frame.joint {
            Joint::Screw(k) => Some(k.get()),
            _ => None,
        }
    }
}

/// A prescribed coordinate: `angle`'s table or `velocity`'s rate.
#[derive(Clone, Debug)]
pub enum Prescribed {
    /// q(t) by `np.interp` over the table (clamped at its ends).
    Table {
        /// The times (s).
        t: Vec<f64>,
        /// The coordinate's values (rad or m).
        q: Vec<f64>,
    },
    /// q(t) = rate x t.
    Velocity(f64),
}

impl Prescribed {
    /// The coordinate at time t.
    #[must_use]
    pub fn at(&self, t: f64) -> f64 {
        match self {
            Prescribed::Table { t: tt, q } => crate::interp::interp(t, tt, q),
            Prescribed::Velocity(v) => v * t,
        }
    }
}

/// An element the joints' reactions leave out ([`Model::reaction_omits`],
/// rung AA.3), with the bodies it acts between (rung AJ.3, GitHub #16).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Omit {
    /// Its name as tendon.npz's `meta.reaction_omits` writes it:
    /// `coupling:<name>`, `law:<name>`, `runner:<cord:k:body:guide>`,
    /// `twist:<cord>` or `friction:<body>|<other>`.
    pub name: String,
    /// The bodies it acts on (their indices): a coupling's and a law's two,
    /// a runner's and a twisted cord's every node's body and its sleeve's
    /// guide body, a friction's body and the body it rubs against.  A
    /// reaction-read `mu` is refused where some are in the subtree its
    /// joint carries and some are not (`Model::new`'s refusals).
    pub bodies: Vec<usize>,
}

/// A joint's friction row (`TendonSolver.fric`'s entry): a slide on its
/// parent (or the world), mu against its reaction across the axis.
#[derive(Clone, Debug)]
pub struct Fric {
    /// The body's index.
    pub body: usize,
    /// Its parent's index, if it slides on a body.
    pub parent: Option<usize>,
    /// The friction coefficient.
    pub mu: f64,
    /// A constant Coulomb bound: N on a slide (the fit's own friction,
    /// acting on the body against its motion over its parent and back on
    /// the parent), N m on a hinge (rung 5.2).
    pub drag: f64,
    /// A hinge thrust bearing's radius (m; 0 on a slide): its bound is
    /// `mu` x this x the axial pull of the last committed step
    /// (`THRUST_LAG`).  A screw's thread's mean radius (rung X.3).
    pub radius: f64,
    /// A screw's thread (rung X.3), None on a slide or a hinge: its row is
    /// the slide's on the screw's travel, with `mu` the effective
    /// coefficient and its bound from [`Thread::normal`].
    pub thread: Option<Thread>,
    /// A hinge's pin radius (m; 0 without one, and on a slide): its radial
    /// term `mu` x this x the reaction across its axis (rung AA.4, 1.17.0;
    /// a `pin_radius`, else the `pin`'s `radius`).
    pub pin_radius: f64,
    /// The bound's normal force is the joint's reaction of the last
    /// accepted step (rung AA.4, the owner's ruling 2 (a);
    /// [`crate::Solver::pin_normal`]): a `mu` on a joint in a chain, or on
    /// a hinge on the world with a pin radius (ruling 6 (a)).  False for
    /// every row before 1.17.0, whose normal force is as it was.
    pub reacts: bool,
    /// The row's coordinate within its body's joint, `0 .. n`, for a joint of more than one
    /// coordinate (rung AC.6, 1.19.0's friction on these joints): a cylindrical's turn (0, a
    /// hinge's row) or travel (1, a slide's), a universal's axis `a` or `b`, a ball's `rx`,
    /// `ry` or `rz`, each its own row on that coordinate's rate.  None for every row of a
    /// body of one coordinate, which is on [`Body::dof`] as before.
    pub coord: Option<usize>,
}

impl Fric {
    /// Whether the row's bound is a slide's, `drag + mu radial` (N): a slide's row, and a
    /// cylindrical joint's on its travel (rung AC.6); every other row's is a hinge's,
    /// `drag + mu (pin_radius radial + radius axial)` (N m).
    #[must_use]
    pub fn slides(&self, b: &Body) -> bool {
        match self.coord {
            None => b.is_slide(),
            Some(k) => b.frame.joint == Joint::Cylindrical && k == 1,
        }
    }

    /// The row's column in q: its coordinate's index (rung AC.6), [`Body::dof`] on a body of
    /// one coordinate (0 on a body without one, as the step read it before).
    #[must_use]
    pub fn col(&self, b: &Body) -> usize {
        match self.coord {
            None => b.dof().unwrap_or(0),
            Some(k) => b.frame.coords.start + k,
        }
    }
}

/// A screw's thread as its friction row reads it (rung X.3, 1.14.0's item
/// 1; X.0-derive section d): a square thread of lead p on the mean radius
/// r, the lead angle lambda = atan(p / (2 pi r)), the effective coefficient
/// `mu_eff` = mu / cos(`alpha_n`) (ruling 2 (a)), the body's mass m and its
/// inertia I about the axis.  Unrolled at r, the thread's normal force with
/// the screw's axial acceleration a, the axial force `F_z` on the body (its
/// cords', weight's and loads') and the generalised force Q on its travel
/// (the cords', gravity's, loads' and motor's, the step's own sum) is
///
///   N = cos(lambda) (m - I / r^2) a - `F_z` / cos(lambda) + Q sin(lambda) tan(lambda)
///
/// (the turn's equation eliminated; the hand's sign cancels), and the
/// friction `mu_eff` |N| along the thread does f / sin(lambda) of work a
/// metre of travel while N does none, so the generalised friction's bound
/// on the travel is `mu_eff` |N| / sin(lambda).  Steady, it gives Shigley's
/// raising torque F r tan(lambda + phi), the lowering torque F r tan(phi -
/// lambda) and the self-locking at tan(lambda) <= `mu_eff`, phi =
/// atan(`mu_eff`): consequences of the bound, not flags.
#[derive(Clone, Copy, Debug)]
pub struct Thread {
    /// sin(lambda).
    pub sin: f64,
    /// cos(lambda).
    pub cos: f64,
    /// tan(lambda), p / (2 pi r).
    pub tan: f64,
    /// The inertia term's coefficient, cos(lambda) (m - I / r^2) (kg).
    pub inertia: f64,
}

impl Thread {
    /// The thread of lead `p` (m a turn) on the mean radius `r` (m) of a
    /// body of mass `m` and inertia `i` about the axis.
    #[must_use]
    pub fn new(p: f64, r: f64, m: f64, i: f64) -> Thread {
        let tan = p / (2.0 * std::f64::consts::PI * r);
        let lambda = tan.atan();
        let cos = lambda.cos();
        Thread {
            sin: lambda.sin(),
            cos,
            tan,
            inertia: cos * (m - i / (r * r)),
        }
    }

    /// The thread's normal force N at the axial acceleration `a` (m/s^2),
    /// the axial force `fz` (N) and the generalised force `q` on the travel
    /// (N).
    #[must_use]
    pub fn normal(&self, a: f64, fz: f64, q: f64) -> f64 {
        self.inertia * a - fz / self.cos + q * self.sin * self.tan
    }

    /// The bound on the generalised friction, `mu_eff` |N| / sin(lambda),
    /// per unit `mu_eff` |N|: 1 / sin(lambda).
    #[must_use]
    pub fn per_normal(&self) -> f64 {
        1.0 / self.sin
    }
}

/// A motor drive on a hinge (`scene.Drive` of type `motor`, as `_q_ext`
/// reads it): the torque-speed line `tau = stall u - stall / w0 v`, u the
/// duty, clipped to the driver's `torque_limit`.
#[derive(Clone, Debug)]
pub struct Motor {
    /// The stall torque (N m).
    pub stall: f64,
    /// The no-load speed (rad/s).
    pub w0: f64,
    /// The duty table (times, duties), None (or an empty table) for a
    /// duty of 1 throughout (`_duty`'s `if not d.duty`).
    pub duty: Option<(Vec<f64>, Vec<f64>)>,
    /// |torque| <= this (N m), if given.
    pub torque_limit: Option<f64>,
    /// Its current line, if it declares one (`drives[].current`; rung S.3,
    /// 1.3.0's item 6): the no-load and stall currents (A), for
    /// [`Motor::current`], and the limit the `motor_current` monitor judges.
    pub current: Option<involve_scene::MotorCurrent>,
    /// How long it stays stalled before the `motor_stall` monitor fires
    /// (s), if it is judged (`drives[].stall_window`; rung S.3).
    pub stall_window: Option<f64>,
    /// Stalled: slower than this share of the no-load speed times |duty|
    /// (`drives[].stall_fraction`; rung S.3).
    pub stall_fraction: f64,
}

impl Motor {
    /// Its current (A) at the applied torque `tau` (N m) and the duty
    /// table's `duty`, on its current line (the particle solver's
    /// `motor_current`, rung P.5; the tendon mode's since rung S.3): `i0 +
    /// (i_stall - i0) |tau| / stall`, the no-load current `i0` only while
    /// the duty is not 0 (the motor's own losses are drawn only while it is
    /// driven; at duty 0 its line's slope is the shorted winding braking,
    /// whose current is `|tau| / k_t`).  None without a current line.
    #[must_use]
    pub fn current(&self, tau: f64, duty: f64) -> Option<f64> {
        let c = self.current.as_ref()?;
        let idle = if duty == 0.0 { 0.0 } else { c.i0 };
        Some(idle + (c.i_stall - c.i0) * tau.abs() / self.stall)
    }

    /// The duty table's value at t (`_duty`): its sign the way it drives,
    /// 0 off - the no-back's hold.
    #[must_use]
    pub fn duty(&self, t: f64) -> f64 {
        match &self.duty {
            Some((tt, u)) if !tt.is_empty() => crate::interp::interp(t, tt, u),
            _ => 1.0,
        }
    }
}

/// A joint's duty cap by its angle (`duty_cap`, rung 5.2): the table's
/// angles and the caps while the duty is positive (out) and negative (in).
#[derive(Clone, Debug)]
pub struct DutyCap {
    /// The angles (rad), increasing.
    pub a: Vec<f64>,
    /// The cap while the duty is > 0.
    pub out: Vec<f64>,
    /// The cap while the duty is < 0.
    pub inw: Vec<f64>,
}

/// A joint stop: two face guides on two bodies (`TendonSolver.stops`).
#[derive(Clone, Debug)]
pub struct Stop {
    /// Face a's body.
    pub a: usize,
    /// Face b's body.
    pub b: usize,
    /// Face a's point, its body's frame.
    pub pa: V3,
    /// Face a's unit outward normal, its body's frame.
    pub na: V3,
    /// Face b's point, its body's frame.
    pub pb: V3,
    /// `A.face_a|B.face_b`, as tendon.npz's meta names it.
    pub name: String,
}

/// A contact between two declared patches (rung Y.3, 1.15.0; Y.0's
/// derivation, section 5): a's convex patch and b's surface, each in its
/// body's frame, carried into the world at each evaluation and met in
/// closed form ([`involve_geom::contact::gap`]).  Its normal row is the
/// stop's; its two friction rows (rung Y.4; Y.0's section 6) the slide's
/// clip at `mu` times its normal force, in a frame fixed in body a
/// ([`Contact::e`]).
#[derive(Clone, Debug)]
pub struct Contact {
    /// Its name (the scene's, unique among the contacts).
    pub name: String,
    /// The convex patch's body.
    pub a: usize,
    /// The surface's body.
    pub b: usize,
    /// The convex patch, body a's frame.
    pub pa: involve_geom::contact::Convex,
    /// The surface, body b's frame.
    pub pb: involve_geom::contact::Surface,
    /// Its friction coefficient: the contact's own `mu`, else the friction
    /// table's for the two bodies' materials, else 0
    /// (`involve_scene::Scene::contact_mu`).
    pub mu: f64,
    /// The friction frame's direction fixed in body a, its frame (rung Y.4;
    /// Y.0's section 6, the owner's ruling 4 (a)), then its fallback: a
    /// cylinder's or an edge's axis, then the body's x; a face's point, its
    /// face's `u` (an annulus's angle 0), then the face's normal.  The first
    /// tangent is the first made normal to the contact's normal, the
    /// fallback where the first lies within `FRAME_PARALLEL` of it, so the
    /// frame never flips with roundoff.
    pub e: [V3; 2],
}

/// One compiled cable (`_compile`'s dict and what `_lay` adds).
#[derive(Clone, Debug)]
pub struct Cable {
    /// The cable's name.
    pub name: String,
    /// The route's nodes, each on its body.
    pub nodes: Vec<RouteNode>,
    /// Each node's type as the scene names it.
    pub types: Vec<&'static str>,
    /// Each node's capstan mu (a via's or wrap's from the friction table;
    /// 0 at the ends).
    pub mu: Vec<f64>,
    /// Each node's `teeth` (rung AB.4, 1.18.0, ruling 3 (a): a wrap's alone,
    /// false elsewhere): a toothed node holds its material coordinate in
    /// every pass, the cord a material point of its pulley.
    pub teeth: Vec<bool>,
    /// The number of segments, nodes - 1 (a closed cord's, rung AB.3:
    /// nodes, its last segment from its last node back to its first).
    pub k: usize,
    /// Whether the route is closed on itself (rung AB.3, 1.18.0: a belt,
    /// `closed: true`): every node is inner, segment j runs from node j to
    /// node `(j + 1) % n`, its geometry is
    /// [`involve_geom::route::closed_cable_geometry`]'s.
    pub closed: bool,
    /// Axial stiffness (N).
    pub ea: f64,
    /// Material damping (s).
    pub beta: f64,
    /// The cord's radius (m).
    pub r: f64,
    /// Breaking load (N), if given.
    pub break_load: Option<f64>,
    /// Safety factor on it.
    pub sf: f64,
    /// The pretension it is laid at.
    pub pre: TendonPretension,
    /// Laid slack (m).
    pub slack: f64,
    /// The global index of each inner node's material coordinate (K - 1;
    /// a closed cord's every node's, K = n, node 0's first).
    pub sidx: Vec<usize>,
    /// Each drum end's wound strain (node k, `eps_w`): the laid strain of its
    /// segment.
    pub eps_w: Vec<(usize, f64)>,
    /// The material coordinate of the end of an end-drum's winding (the
    /// route's rest length plus the wound cord's).
    pub stot: Option<f64>,
    /// The material coordinates at the lay (K + 1; a closed cord's n nodes'
    /// and, last, node 0's once round the loop, `s_lay[n]` the whole rest
    /// length: [`involve_geom::route::s_nodes_closed`]).
    pub s_lay: Vec<f64>,
    /// The strains at the lay.
    pub eps0: Vec<f64>,
    /// Each segment's nodes both on bodies fixed in the world (rung S.3),
    /// so it shortens only by cord running through its nodes (but for a
    /// wrap's share of its arc, which turns with the cord beyond it).  The
    /// node rule's input (`solver::hold_row`).
    pub fixed_span: Vec<bool>,
    /// Its twisted segment (rung J.3, 1.9.0), segment 0 of a route of two
    /// `end` nodes; None for every other cable (a sleeve's segments are its
    /// [`Cable::sleeve`]'s, so that what reads this field reads 1.9.0's
    /// segment alone).
    pub twist: Option<SegTwist>,
    /// Its sleeve (rung K.3, 1.10.0): a route with runners, every segment
    /// twisted on the runners' guide ([`crate::runner`]); None for every
    /// other cable.
    pub sleeve: Option<crate::runner::Sleeve>,
}

/// A cord's twisted segment (rung J.3, 1.9.0; [`involve_geom::twist`]): its
/// nodes and lay, the surface its fibre lies on, the pieces its polyline
/// is drawn in over the run, and the stretch the design check allows.
#[derive(Clone, Debug)]
pub struct SegTwist {
    /// Its nodes, turns and shares; the lay's turn set by the solver at
    /// the lay ([`involve_geom::twist::Twist::set_lay`]).
    pub twist: involve_geom::twist::Twist,
    /// The cylinder its fibre lies on, in the first node's body's frame.
    pub surface: involve_geom::twist::Cylinder,
    /// The pieces of its polyline in trajectory.npz, fixed at the lay (a
    /// run's point count is the lay's): [`involve_geom::twist::TwistEval::pieces`]
    /// there.  The route check samples each frame's own helix instead.
    pub pieces: usize,
    /// The largest stretch the design check allows (rung J.4), if given.
    pub max_stretch: Option<f64>,
}

/// What presses on another cord's node (rung K.4, goal-v1.10.0's item 3):
/// a twisted segment's whole pressure on its core, `T r phi^2 / P` (K.0
/// §4), or a runner's normal force `N_k`, the half-segments' beside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bearer {
    /// A cord's 1.9.0 twisted segment, its segment 0 ([`Cable::twist`]).
    Twist {
        /// The cable's index.
        cable: usize,
    },
    /// A sleeve's segment ([`Cable::sleeve`]), the one its node `seg`
    /// starts.
    Segment {
        /// The cable's index.
        cable: usize,
        /// The segment's index in the route.
        seg: usize,
    },
    /// A sleeve's runner, at its node.
    Runner {
        /// The cable's index.
        cable: usize,
        /// The runner's node in the route.
        node: usize,
    },
}

/// A `bears_on` of the scene's, resolved (rung K.4, item 3; K.0 §7.3): the
/// pressure of `by` bears on node `node` of cable `cable` (a `via` or a
/// `wrap` on the bearer's body, the reader's rule), whose capstan row then
/// holds while `T_high <= e^(mu theta) T_low + mu N`, mu its own (the
/// friction table's for the cord and the node's body) and N the sum of the
/// pressures that bear on it ([`crate::solver`]'s node rows).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bearing {
    /// The node's cable's index.
    pub cable: usize,
    /// The node's index in that cable's route (an inner node).
    pub node: usize,
    /// What presses on it.
    pub by: Bearer,
}

/// Every `bears_on` of the scene's cords, resolved by name to the model's
/// indices (rung K.4): a twist's `bears_on` on a 1.9.0 twisted segment or
/// a sleeve's segment, a runner's on the runner.  The reader has checked
/// what each names (another cord's via or wrap on the same body, once a
/// list: `bears_on_resolved`); a name the model cannot find, or a node not
/// inside its route, is refused by name all the same (a scene built in
/// code skips the reader's checks).
fn bearings(
    td: &[involve_scene::tendons::TendonCable],
    cables: &[Cable],
) -> Result<Vec<Bearing>, Error> {
    let mut out = Vec::new();
    for (ci, c) in td.iter().enumerate() {
        for (k, n) in c.nodes.iter().enumerate() {
            let sleeve = cables[ci].sleeve.is_some();
            let lists = [
                (
                    "twist.bears_on",
                    n.twist.as_ref().map(|w| &w.bears_on),
                    if sleeve {
                        Bearer::Segment { cable: ci, seg: k }
                    } else {
                        Bearer::Twist { cable: ci }
                    },
                ),
                (
                    "bears_on",
                    n.runner.as_ref().map(|r| &r.bears_on),
                    Bearer::Runner { cable: ci, node: k },
                ),
            ];
            for (field, list, by) in lists {
                for (m, b) in list.into_iter().flatten().enumerate() {
                    let target = cables
                        .iter()
                        .position(|x| x.name == b.cable)
                        .filter(|&t| t != ci && (1..cables[t].k).contains(&b.node));
                    let Some(t) = target else {
                        let inner: Vec<String> = cables
                            .iter()
                            .enumerate()
                            .filter(|&(t, x)| t != ci && x.k > 1)
                            .map(|(_, x)| format!("{:?} (nodes 1 to {})", x.name, x.k - 1))
                            .collect();
                        return Err(crate::refuse(
                            crate::at::tendons("cables", ci, &c.name)
                                .key("nodes")
                                .item(k, Some(&n.body))
                                .key(field)
                                .item(m, None),
                            format!("node {} of cord {:?}", b.node, b.cable),
                            "an inner node of another cord of the scene",
                            format!(
                                "name another cord's inner node in `cable` and `node`: {}",
                                if inner.is_empty() {
                                    "the scene has none".to_string()
                                } else {
                                    inner.join(", ")
                                }
                            ),
                        ));
                    };
                    out.push(Bearing {
                        cable: t,
                        node: b.node,
                        by,
                    });
                }
            }
        }
    }
    Ok(out)
}

/// A runner of the model (rung K.3): its cable and node, and mu between
/// the cord's material and the runner's (the friction table's).  Its
/// unknowns are the runner block's `2 i` (z) and `2 i + 1` (psi), i its
/// index in [`Model::runners`].
#[derive(Clone, Debug)]
pub struct RunnerRef {
    /// The cable's index.
    pub cable: usize,
    /// The node's index in the route.
    pub node: usize,
    /// The friction coefficient against the guide.
    pub mu: f64,
}

/// A cable's sleeve from its runners (rung K.3, [`crate::runner`]): every
/// runner on one `cylinder` guide of one body, every segment twisted, an
/// `end`'s own twist cylinder the guide's, every hinge on a node's chain
/// about the guide's axis, every runner laid on its track.  Each misuse is
/// refused by name.  The runners are appended to `runners` (their mu from
/// the friction table) and their laid z and angle 0 to `rz0`.
#[expect(
    clippy::too_many_lines,
    clippy::too_many_arguments,
    clippy::many_single_char_names,
    reason = "one route's checks in the order the doc states them, reading the model's parts as \
              Model::new holds them, its symbols the cable, the axis, the body"
)]
fn sleeve_of(
    ci: usize,
    c: &involve_scene::tendons::TendonCable,
    nodes: &[RouteNode],
    bodies: &[Body],
    tree: &Tree,
    sc: &Scene,
    runners: &mut Vec<RunnerRef>,
    rz0: &mut Vec<f64>,
) -> Result<crate::runner::Sleeve, Error> {
    use involve_geom::twist::{Cylinder, TWIST_PARALLEL, off_axis, shares};
    // node k's path as the reader writes it (rung AK.10): `tendons.cables[0](rope).nodes[2](Core)`
    let node = |k: usize| {
        crate::at::tendons("cables", ci, &c.name)
            .key("nodes")
            .item(k, Some(&c.nodes[k].body))
    };
    let (k1, r1) = c
        .nodes
        .iter()
        .enumerate()
        .find_map(|(k, n)| n.runner.as_ref().map(|r| (k, r)))
        .ok_or_else(|| {
            crate::refuse(
                crate::at::tendons("cables", ci, &c.name).key("nodes"),
                "no node with a runner",
                "a sleeve's runner: a node with a `guide`",
                "give one of the route's nodes a `guide` (a cylinder of its body), or no node a \
                 runner's field",
            )
        })?;
    let gb = nodes[k1].body;
    for (k, n) in c.nodes.iter().enumerate() {
        if let Some(r) = &n.runner
            && (r.guide != r1.guide || nodes[k].body != gb)
        {
            return Err(crate::refuse(
                node(k).key("guide"),
                format!("guide {:?} of body {}", r.guide, bodies[nodes[k].body].name),
                format!(
                    "a sleeve's runners on one guide: guide {:?} of body {}, the first runner's \
                     (nodes[{k1}])",
                    r1.guide, bodies[gb].name
                ),
                format!(
                    "put this runner on body {} with `guide` {:?}, or route it on a cord of its \
                     own",
                    bodies[gb].name, r1.guide
                ),
            ));
        }
    }
    let tr = r1.track;
    let surface = Cylinder::new(tr.point, tr.axis, tr.radius).map_err(|e| {
        crate::refuse(
            node(k1).key("guide"),
            format!("guide {:?}'s cylinder with {}", r1.guide, e.0),
            "a runner's guide a cylinder of an axis not zero and a radius above zero",
            format!(
                "give guide {:?} of body {} an `axis` not zero and a `radius` above zero",
                r1.guide, bodies[gb].name
            ),
        )
    })?;
    // every coordinate, a joint of more than one's each (rung AC.4)
    let nq = tree.frames().iter().map(|f| f.joint.n()).sum();
    let poses = tree.at(&vec![0.0; nq]).poses;
    let u = poses[gb].dir(surface.axis);
    let centre = poses[gb].point(surface.point);
    let kk = nodes.len() - 1;
    let mut theta0 = Vec::with_capacity(kk);
    let mut max_stretch = Vec::with_capacity(kk);
    for j in 0..kk {
        let Some(tw) = &c.nodes[j].twist else {
            return Err(crate::refuse(
                node(j).key("twist"),
                format!("nothing: segment {j} (from this node) has no twist"),
                "a twist on every segment of a route with a runner (a sleeve)",
                format!(
                    "add a `twist` to nodes[{j}] (on a runner, its `turns` alone: the guide gives \
                     the rest), or remove the route's runners"
                ),
            ));
        };
        theta0.push(2.0 * std::f64::consts::PI * tw.turns);
        max_stretch.push(tw.max_stretch);
        // an end's own cylinder is the guide's: one surface a sleeve
        if c.nodes[j].runner.is_none() {
            let pe = &poses[nodes[j].body];
            let (ax, pt) = (pe.dir(tw.axis), pe.point(tw.point));
            let axu = unit(ax).unwrap_or([0.0; 3]);
            let d = sub(pt, centre);
            let off = sub(d, involve_geom::num::scale(dot(d, u), u));
            let r = surface.radius;
            let ok = (tw.radius - r).abs() <= TWIST_PARALLEL * r
                && off_axis(axu, u) <= TWIST_PARALLEL
                && involve_geom::num::norm(off) <= TWIST_PARALLEL * r;
            if !ok {
                return Err(crate::refuse(
                    node(j).key("twist"),
                    format!(
                        "another cylinder: radius {}, axis {:?}, point {:?}",
                        tw.radius, tw.axis, tw.point
                    ),
                    format!(
                        "a twisted segment beside a runner on the runner's guide {:?} of body {} \
                         (its radius, axis and point the guide's, within {TWIST_PARALLEL:e} of \
                         its radius)",
                        r1.guide, bodies[gb].name
                    ),
                    format!(
                        "set this twist's `radius` to {}, its `axis` and `point` to guide {:?}'s, \
                         in body {}'s frame as the guide is",
                        r, r1.guide, bodies[gb].name
                    ),
                ));
            }
        }
    }
    let mut bs = Vec::with_capacity(nodes.len());
    let mut points = Vec::with_capacity(nodes.len());
    let mut runner = Vec::with_capacity(nodes.len());
    let mut angle0 = Vec::with_capacity(nodes.len());
    let mut sh = Vec::with_capacity(nodes.len());
    for (k, n) in c.nodes.iter().enumerate() {
        let b = nodes[k].body;
        bs.push(b);
        points.push(n.point);
        sh.push(shares(tree, b, u).map_err(|(h, off)| {
            crate::refuse(
                node(k).key("body"),
                format!(
                    "body {}'s hinge turns about an axis not parallel to the sleeve's: {off:.3e} \
                     rad off it, past the {TWIST_PARALLEL:e} rad a scene's 7 digits allow",
                    bodies[h].name
                ),
                "a sleeve's bodies turning about its own axis only",
                format!(
                    "write body {}'s `axis` parallel to guide {:?}'s in the world, or tie this \
                     node to a body that does not turn about another axis",
                    bodies[h].name, r1.guide
                ),
            )
        })?);
        if n.runner.is_some() {
            let (z, a) = crate::runner::laid_place(&surface, n.point);
            // a negated comparison refuses NaN too
            if !(z >= tr.z0 && z <= tr.z1) {
                return Err(crate::refuse(
                    node(k).key("point"),
                    format!(
                        "a runner laid off its track: its point is {} m along guide {:?}'s axis, \
                         outside its z0 {} to z1 {}",
                        involve_scene::json::py_format_g(z, 6),
                        r1.guide,
                        involve_scene::json::py_format_g(tr.z0, 6),
                        involve_scene::json::py_format_g(tr.z1, 6)
                    ),
                    "a runner's point on its guide's track (its z0 to z1 along the axis)",
                    format!(
                        "move `point` along guide {:?}'s axis to between {} and {} m, or widen \
                         the guide's `z` range to take {} m",
                        r1.guide,
                        involve_scene::json::py_format_g(tr.z0, 6),
                        involve_scene::json::py_format_g(tr.z1, 6),
                        involve_scene::json::py_format_g(z, 6)
                    ),
                ));
            }
            let material = n
                .material
                .clone()
                .unwrap_or_else(|| bodies[b].material.clone());
            runner.push(Some(runners.len()));
            runners.push(RunnerRef {
                cable: ci,
                node: k,
                mu: sc.mu(&c.material, &material),
            });
            rz0.extend([z, 0.0]);
            angle0.push(a);
        } else {
            runner.push(None);
            angle0.push(0.0);
        }
    }
    Ok(crate::runner::Sleeve {
        body: gb,
        surface,
        guide: r1.guide.clone(),
        track: (tr.z0, tr.z1),
        theta0,
        max_stretch,
        bodies: bs,
        points,
        runner,
        angle0,
        shares: sh,
        lay: vec![0.0; nodes.len()],
        pieces: vec![involve_geom::twist::TWIST_PER_TURN; kk],
    })
}

/// One compiled coupling (rung U.3, 1.12.0's item 1; `involve_scene::tendons::TendonCoupling`):
/// a ratio between body a's and body b's joint coordinates, `q_b - rho q_a -
/// lay = d` with d held within `[-beta, beta]` by a multiplier, the
/// force or torque on b (the reaction `-rho` times it on a).  The step's
/// row is [`crate::solver`]'s, one unknown a coupling appended to the
/// step's x after the runner block.
#[derive(Clone, Debug)]
pub struct Coupling {
    /// The scene's name.
    pub name: String,
    /// Body a's coordinate (its index in q).
    pub a: usize,
    /// Body b's coordinate.
    pub b: usize,
    /// `q_b` per `q_a`, signed: the scene's `ratio`, or derived from the
    /// pitch radii and the pose (the model's `coupling_ratio`).
    pub rho: f64,
    /// Half the backlash (rad, or m on a slide b): the band's half width,
    /// centred at the lay (the owner's ruling 3 (a)).
    pub beta: f64,
    /// `q_b - rho q_a` at the lay, the band's centre (set by the solver at
    /// t = 0, from each given coordinate's table there).
    pub lay: f64,
    /// The loss's bound per transmitted force, c = 1 / eta - 1 (rung U.4,
    /// U.0's section 5): 0 for an ideal mesh (no loss row), else the step's
    /// loss row bounds its friction by c |rho lc| on a's coordinate.
    pub loss: f64,
}

/// A rack's metres of slide per radian of its pinion, `s r`, with `s =
/// -sign((p_s - c_h) . (u_h x e_s))` from the pose (`coupling_ratio`'s
/// reading, below): `hinge` the pinion's frame, `slide` the rack's, `r`
/// the pinion's pitch radius.  The pose's misfit, for the caller's refusal
/// by name, when the rack's axis is not across the pinion's or its pitch
/// line does not lie `r` from the pinion's axis within `MESH_FIT` (rung
/// U.3, either end of the coupling the pinion).
fn rack(hinge: &Frame, slide: &Frame, r: f64) -> Result<f64, String> {
    use involve_geom::consts::MESH_FIT;
    use involve_geom::num::{cross, norm};
    let fits = |x: f64, w: f64| (x - w).abs() <= MESH_FIT * w;
    let n = cross(hinge.axis, slide.axis);
    if !fits(norm(n), 1.0) {
        return Err(format!(
            "the rack's axis is not across the pinion's (|u_h x e_s| = {})",
            norm(n)
        ));
    }
    let off = dot(sub(slide.p0, hinge.p0), n);
    if !fits(off.abs(), r) {
        return Err(format!(
            "the rack's pitch line is {} m from the pinion's axis, its pitch radius {r} m",
            off.abs()
        ));
    }
    Ok(-off.signum() * r)
}

/// A coupling's rho from the scene's ratio or pitch radii and the pose
/// (rung U.3; U.0's section 8, the owner's ruling 2 (a)): a `ratio` as
/// written; two hinges on parallel axes, `-(r_a / r_b) sign(u_a . u_b)`
/// meshing outside each other at a centre distance `r_a + r_b`, `+(r_a /
/// r_b) sign(u_a . u_b)` inside at `|r_b - r_a|`; a hinge a and a slide b
/// (a rack, its axis across the pinion's), `s r_a` metres a radian with `s
/// = -sign((p_b - c_a) . (u_a x e_b))`, `p_b` the slide's position on its
/// pitch line, which lies `r_a` from a's axis: the pitch point's no-slip
/// `x_b' = q_a' (u_a x r) . e_b` with `u_a x (u_a x e_b) = -e_b`.  Every
/// length is the scene's pose's, q = 0 (each frame's `p0` and `axis`).  A
/// pose whose geometry meets neither form within `MESH_FIT` of the radii
/// is refused by name: the sign cannot be told from it, and the run of a
/// mesh that does not meet would be another mechanism's.  A slide a and a
/// hinge b (the rack written slide first, `pitch_radius_b`) is the same
/// pose's `s r_b` read the other way, rho = `1 / (s r_b)` radians a metre.
fn coupling_ratio(
    ci: usize,
    c: &involve_scene::tendons::TendonCoupling,
    fa: &Frame,
    fb: &Frame,
) -> Result<f64, Error> {
    use involve_geom::consts::MESH_FIT;
    use involve_geom::num::{norm, scale};
    use involve_scene::tendons::CouplingRatio;
    // the field refused is the pitch radius the pose does not fit (rung AK.10), `pitch_radius_a`
    // where both are given; the adjustment the pose's or the radius's, or a `ratio` instead
    let field = match c.ratio {
        CouplingRatio::Radii {
            a: None,
            b: Some(_),
        } => "pitch_radius_b",
        _ => "pitch_radius_a",
    };
    let refuse = |what: String| {
        crate::refuse(
            crate::at::tendons("couplings", ci, &c.name).key(field),
            format!(
                "coupling {:?} ({} to {}): {what}",
                c.name, c.body_a, c.body_b
            ),
            format!("a mesh its pitch radii fit at the scene's pose (within {MESH_FIT:e} of them)"),
            format!(
                "lay bodies {} and {} where their pitch radii meet (their positions and axes), \
                 set the radii to the pose's, or give the coupling a `ratio` instead",
                c.body_a, c.body_b
            ),
        )
    };
    let fits = |x: f64, r: f64| (x - r).abs() <= MESH_FIT * r;
    match c.ratio {
        CouplingRatio::Given(r) => Ok(r),
        // a rack either way round (U.2's reader takes both, `pitch_radius_a`
        // on a hinge a or `pitch_radius_b` on a hinge b; attempt 1's
        // verifier found the slide-first form refused here): the slide's
        // metres a radian of the hinge is the same s r from the same pose,
        // so a hinge a gives rho = s r_a (m / rad) and a hinge b its inverse
        // 1 / (s r_b) (rad / m), the one mechanism written from either end
        CouplingRatio::Radii {
            a: Some(ra),
            b: None,
        } => rack(fa, fb, ra).map_err(refuse),
        CouplingRatio::Radii {
            a: None,
            b: Some(rb),
        } => rack(fb, fa, rb).map(|s_r| 1.0 / s_r).map_err(refuse),
        CouplingRatio::Radii {
            a: Some(ra),
            b: Some(rb),
        } => {
            let par = dot(fa.axis, fb.axis);
            if !fits(par.abs(), 1.0) {
                return Err(refuse(format!(
                    "the two hinges' axes are not parallel (u_a . u_b = {par})"
                )));
            }
            let d = sub(fb.p0, fa.p0);
            let dist = norm(sub(d, scale(dot(d, fa.axis), fa.axis)));
            if fits(dist, ra + rb) {
                Ok(-(ra / rb) * par.signum())
            } else if fits(dist, (rb - ra).abs()) {
                Ok((ra / rb) * par.signum())
            } else {
                Err(refuse(format!(
                    "the centre distance {dist} m meets neither r_a + r_b = {} m (outside) nor \
                     |r_b - r_a| = {} m (inside)",
                    ra + rb,
                    (rb - ra).abs()
                )))
            }
        }
        CouplingRatio::Radii { a: None, b: None } => Err(refuse(
            "no pitch radius and no ratio (the reader takes one or the other)".into(),
        )),
    }
}

/// The scene's couplings compiled (rung U.3).  The step's row holds the
/// ratio and the band (U.3's item 1), and since rung U.4 a coupling of
/// efficiency eta < 1 runs with its loss row (`Coupling::loss`, c = 1 / eta
/// - 1; [`crate::solver`]'s module doc), where U.3 refused it by name.
fn couplings(
    td: &involve_scene::tendons::Tendons,
    bodies: &[Body],
) -> Result<Vec<Coupling>, Error> {
    // the bodies a coupling may name: one coordinate's (the reader's rule, held here for a
    // model built otherwise)
    let moving = || {
        crate::at::names(
            bodies
                .iter()
                .filter(|b| b.dof().is_some() && b.frame.joint.n() == 1)
                .map(|b| b.name.as_str()),
        )
    };
    td.couplings
        .iter()
        .enumerate()
        .map(|(ci, c)| {
            let body = |n: &str, side: &str| {
                bodies
                    .iter()
                    .find(|b| b.name == n)
                    .filter(|b| b.dof().is_some())
                    .ok_or_else(|| {
                        crate::refuse(
                            crate::at::tendons("couplings", ci, &c.name).key(side),
                            format!("coupling {:?}'s {n:?}", c.name),
                            "a body with a joint coordinate",
                            format!(
                                "set `{side}` to a body with a joint coordinate: {}",
                                moving()
                            ),
                        )
                    })
            };
            let (ba, bb) = (body(&c.body_a, "body_a")?, body(&c.body_b, "body_b")?);
            let (Some(a), Some(b)) = (ba.dof(), bb.dof()) else {
                return Err(crate::refuse(
                    crate::at::tendons("couplings", ci, &c.name),
                    "a body with no coordinate",
                    "two bodies with a joint coordinate each",
                    format!(
                        "set `body_a` and `body_b` to bodies with a joint coordinate: {}",
                        moving()
                    ),
                ));
            };
            Ok(Coupling {
                name: c.name.clone(),
                a,
                b,
                rho: coupling_ratio(ci, c, &ba.frame, &bb.frame)?,
                beta: c.backlash / 2.0,
                lay: 0.0,
                // the reader holds the efficiency in (0, 1] (`validate`), so c >= 0, 0 exactly
                // at an ideal mesh (1 / 1 - 1)
                loss: 1.0 / c.efficiency - 1.0,
            })
        })
        .collect()
}

/// A spring on a body's joint (rung X.4, 1.14.0's item 2; the scene's
/// [`involve_scene::tendons::TendonJointSpring`]): on the body's own
/// coordinate q (rad on a hinge or a driven hinge, m on a slide or a screw,
/// relative to its parent in a chain, which is what the coordinate is), its
/// moment or force is `M = k (q - q0) + c dq/dt`, positive wound past its rest
/// toward +q, and the joint feels -M (X.0-derive section e; `MuJoCo`'s joint
/// `stiffness`, `springref` and `damping`).  `dq/dt` is the coordinate's change
/// over the step, as the point spring's length's is ([`crate::solver`]'s
/// evaluation), so its stiffness at the step is k + c / h; its stored energy
/// `k (q - q0)^2 / 2` is `elastic`'s and its damper's work `c dq^2 / h` a step
/// `damp`'s.
#[derive(Clone, Debug)]
pub struct JointSpring {
    /// The scene's name.
    pub name: String,
    /// The body whose joint it is on (its index).
    pub body: usize,
    /// That body's coordinate.
    pub dof: usize,
    /// Stiffness k (N m/rad on a hinge, N/m on a slide or a screw).
    pub k: f64,
    /// Damping c (N m s/rad, or N s/m).
    pub c: f64,
    /// Its rest q0 (rad or m): the scene's `rest`, or `-preload / k` (its
    /// moment at the pose q = 0 is the preload, `k (0 - q0)`, as a point
    /// spring's force at the lay is its preload); 0 on a pure damper (k = 0),
    /// where it is never read.
    pub q0: f64,
    /// A screw's (rung X.3): its force is along the axis, so the thread's
    /// normal force takes it as an axial force (X.0-derive section e).
    pub axial: bool,
}

/// The joint springs of the scene (rung X.4), in the order `Tendons` holds
/// them: each one's body by index and its rest resolved.  The reader has
/// held its body to one with a joint coordinate, so a missing coordinate is
/// refused here by name, never met.
fn joint_springs(
    td: &involve_scene::tendons::Tendons,
    bodies: &[Body],
) -> Result<Vec<JointSpring>, Error> {
    td.joint_springs
        .iter()
        .map(|x| {
            let b = bodies.iter().find(|b| b.name == x.joint);
            let Some((b, dof)) = b.and_then(|b| Some((b, b.dof()?))) else {
                return Err(crate::refuse(
                    crate::at::tendons("springs", x.index, &x.name).key("joint"),
                    format!("{:?}", x.joint),
                    "the name of a body with one joint coordinate",
                    format!(
                        "set `joint` to a body with one joint coordinate: {}",
                        crate::at::names(
                            bodies
                                .iter()
                                .filter(|b| b.dof().is_some() && b.frame.joint.n() == 1)
                                .map(|b| b.name.as_str())
                        )
                    ),
                ));
            };
            let q0 = match x.lay {
                involve_scene::tendons::JointSpringLay::Rest(q0) => q0,
                // a pure damper carries no preload (the reader refuses one) and has no rest
                involve_scene::tendons::JointSpringLay::Preload(_) if x.stiffness == 0.0 => 0.0,
                involve_scene::tendons::JointSpringLay::Preload(p) => -p / x.stiffness,
            };
            Ok(JointSpring {
                name: x.name.clone(),
                body: b.i,
                dof,
                k: x.stiffness,
                c: x.damping,
                q0,
                axial: b.turn().is_some(),
            })
        })
        .collect()
}

/// A screw's friction row from its `tendons.joints[]` entry (rung X.3,
/// 1.14.0's item 1), or None where it has neither a mu nor a drag: its `mu`
/// (given, or the friction table's between the screw and the fixed body
/// its entry names as its nut) over cos(`flank_angle`) (ruling 2 (a)), on
/// the thread's mean `radius` (required with a mu, as the reader requires
/// it), and its `drag` a constant bound in N on the travel, as a slide's.
/// Refused by name: a nut that moves (the row reads the screw's own rate),
/// and a thread outside its Painleve bound (X.0-derive section d.5): with
/// rho = I / (m r^2) the slip is unique only while `mu_eff` tan(lambda) |1 -
/// rho| < tan(lambda)^2 + rho; outside it (a self-locking screw with too
/// little inertia about its axis) the box has two slips and the step's
/// answer is not the screw's.
#[expect(
    clippy::many_single_char_names,
    reason = "the derivation's quantities, named as in the doc"
)]
#[expect(
    clippy::neg_cmp_op_on_partial_ord,
    reason = "a negated comparison refuses a NaN bound too"
)]
fn thread_fric(
    ji: usize,
    sc: &Scene,
    b: &Body,
    j: &involve_scene::tendons::TendonJoint,
    k: f64,
    body: &dyn Fn(&str) -> Result<usize, Error>,
    bodies: &[Body],
) -> Result<Option<Fric>, Error> {
    let at = crate::at::tendons("joints", ji, &b.name);
    let nut = j.parent.as_deref().map(body).transpose()?;
    if let Some(n) = nut.filter(|&n| bodies[n].dof().is_some()) {
        return Err(crate::refuse(
            at.key("parent"),
            format!("{}, a body that moves", bodies[n].name),
            "the fixed body the screw's thread turns in",
            format!(
                "set `parent` to a fixed body (its nut): {}, or remove it",
                crate::at::names(
                    bodies
                        .iter()
                        .filter(|x| x.dof().is_none())
                        .map(|x| x.name.as_str())
                )
            ),
        ));
    }
    let mu = match (j.mu, nut) {
        (Some(mu), _) => mu,
        (None, Some(n)) => sc.mu(&b.material, &bodies[n].material),
        (None, None) => 0.0,
    };
    let (drag, r) = (j.drag, j.radius);
    if !(mu > 0.0 || drag > 0.0) {
        return Ok(None);
    }
    let thread = if mu > 0.0 {
        if !(r > 0.0 && r.is_finite()) {
            return Err(crate::refuse(
                at.key("radius"),
                format!("{r}"),
                "the thread's mean radius (m, > 0) beside its mu",
                "set `radius` to the thread's mean radius, half its pitch diameter (m), or remove \
                 the `mu`",
            ));
        }
        let mu_eff = mu / j.flank_angle.unwrap_or(0.0).cos();
        let i = axial_inertia(&b.frame, b.mass, b.com, &b.inertia);
        let th = Thread::new(2.0 * std::f64::consts::PI / k.abs(), r, b.mass, i);
        let mr2 = b.mass * r * r;
        let (lhs, rhs) = (mu_eff * th.tan * (mr2 - i).abs(), th.tan * th.tan * mr2 + i);
        if !(lhs < rhs) {
            return Err(crate::refuse(
                at.key("mu"),
                format!("{lhs:e} >= {rhs:e} (mu_eff {mu_eff}, I {i:e} kg m^2 about the axis)"),
                "a thread inside its Painleve bound, mu_eff tan(lambda) |m r^2 - I| < \
                 tan(lambda)^2 m r^2 + I (its slip unique)",
                format!(
                    "give the screw its inertia about its axis (bodies[{}]({}).inertia), or lower \
                     `mu`",
                    b.i, b.name
                ),
            ));
        }
        (mu_eff, Some(th))
    } else {
        (0.0, None)
    };
    Ok(Some(Fric {
        body: b.i,
        parent: None,
        mu: thread.0,
        drag,
        radius: if thread.1.is_some() { r } else { 0.0 },
        thread: thread.1,
        pin_radius: 0.0,
        reacts: false,
        coord: None,
    }))
}

/// The inertia about a turning body's axis through its position (the
/// hinge's generalised mass since 1.0): `a @ Iw @ a + m (d.d - (a.d)^2)`,
/// `Iw = R0 I R0^T` the inertia in the world, `d = R0 com`.
fn axial_inertia(frame: &Frame, mass: f64, com: V3, inertia: &M3) -> f64 {
    let a = frame.axis;
    let d = matvec(&frame.r0, com);
    let iw = matmul(&matmul(&frame.r0, inertia), &transpose(&frame.r0));
    let ia: V3 = std::array::from_fn(|c| a[0] * iw[0][c] + a[1] * iw[1][c] + a[2] * iw[2][c]);
    dot(ia, a) + mass * (dot(d, d) - dot(a, d) * dot(a, d))
}

/// A joint of more than one coordinate's frame with its point and its second axis (rung AC.4;
/// AC.0-derive section 4): a ball's and a universal's `point` (a ball's at its `position`
/// where the scene gives none, as a hinge turns about its position), a free body's centre of
/// mass at the scene's pose, `position + R0 com` (its travel is its centre of mass's, so its
/// 6 x 6 block is `diag(m I, Iw)`), and a universal's `axis_b`.  Every other kind's frame as
/// it was made (a cylindrical's point is its position, on its axis).
fn spatial_frame(i: usize, frame: Frame, b: &involve_scene::Body, com: V3) -> Result<Frame, Error> {
    let frame = match frame.joint {
        Joint::Ball | Joint::Universal => frame.at_point(b.point.unwrap_or(b.position)),
        Joint::Free => {
            let c = add(b.position, matvec(&frame.r0, com));
            frame.at_point(c)
        }
        _ => return Ok(frame),
    };
    if frame.joint != Joint::Universal {
        return Ok(frame);
    }
    // the reader requires a universal's axis_b, across its axis_a (`AXES_PARALLEL`)
    let at = crate::at::body(i, &b.name).key("axis_b");
    let ab = b.axis_b.ok_or_else(|| {
        crate::refuse(
            &at,
            "nothing (the field is missing)",
            "a universal joint's axis_b (its second axis)",
            "add the field `axis_b`: the universal's second axis, across its `axis_a`",
        )
    })?;
    frame.with_axis_b(ab).map_err(|e| {
        crate::refuse(
            &at,
            format!("{ab:?}, {e}"),
            "a universal joint's second axis, a direction not zero",
            "set `axis_b` to a direction across `axis_a`, of length above zero",
        )
    })
}

/// A body's own inertia about each of its coordinates at the scene's pose (rung AC.4): for a
/// joint of more than one coordinate, coordinate k's `mass |col_k(c)|^2 + spin_k . Iw spin_k`,
/// `col_k` and `spin_k` its columns ([`involve_geom::chain::Kin::coord_col`] and `coord_spin`)
/// on the world at q = 0, c its centre of mass and `Iw` its inertia in the world: the diagonal
/// of its own block of the chain's mass matrix, the scale a compliance or a friction row
/// reads where a body of one coordinate's is its `gmass` (its momentum row is the chain's).
/// Empty for every other body.
fn own_masses(b: &Body) -> Vec<f64> {
    let n = b.frame.joint.n();
    if n <= 1 {
        return Vec::new();
    }
    let mut frame = b.frame.clone();
    frame.dof = Some(0);
    frame.coords = 0..n;
    let tree = Tree::flat(vec![frame]);
    let joints = tree.at(&vec![0.0; n]);
    let kin = tree.kin(&joints);
    let pose = &joints.poses[0];
    let c = pose.point(b.com);
    let iw = matmul(&matmul(&pose.r, &b.inertia), &transpose(&pose.r));
    (0..n)
        .map(|k| {
            let col = kin.coord_col(0, k, c);
            let spin = kin.coord_spin(0, k);
            b.mass * dot(col, col) + dot(spin, matvec(&iw, spin))
        })
        .collect()
}

/// The refusal of a `tendons.joints[]` entry's `damping` (entry `ji`, value c) on body b, which
/// is not a ball (rung AC.4; a model built other than by the reader, which refuses it first).
fn not_a_balls_damping(ji: usize, b: &Body, c: f64) -> Error {
    crate::refuse(
        crate::at::tendons("joints", ji, &b.name).key("damping"),
        format!("{c} on body {}, a {} body", b.name, b.kind.name()),
        "no damping: a ball's turn only",
        "remove `damping`; a hinge's or a slide's damper is a joint spring's (tendons.springs[] \
         with `joint` and `damping`)",
    )
}

/// A joint of more than one coordinate's friction rows from its `tendons.joints[]` entry `j`
/// (entry `ji`) on body b, `parent` its `bodies[].parent` and `named` the entry's `parent`
/// (rung AC.6, 1.19.0's friction on these joints; the owner's ruling 2 (a), AC.0's derivation
/// section 9): one row on each coordinate the joint's friction bears on, each reading the
/// joint's reaction of the last accepted step ([`Fric::reacts`]), as a chained hinge's or
/// slide's has since 1.17.0 (such a body is in a chain, `Tree::in_chain`, and its model
/// reacting):
///
/// - a ball: a row on each of `rx`, `ry`, `rz` (its angular velocity in its parent's frame),
///   each bounded by `drag + mu pin_radius |F|`, F its reaction force, all of which bears
///   (a ball has no free direction of force): the moment bound on its reaction, in the box
///   law the contacts took (Y.0's ruling 4 (a)), which overstates the disc's by up to
///   sqrt(3) on a turn diagonal to the rows; its `mu` needs its `pin_radius` (its ball's
///   radius), and a `radius` (a thrust bearing's) is refused, a ball having no axis;
/// - a cylindrical joint: the slide's row on its travel, `mu` times the reaction across its
///   axis, and the hinge's on its turn, `mu (pin_radius radial + radius axial)`, where its
///   entry gives a `pin_radius` or a `radius` (the two rows are boxes of their own, not one
///   Coulomb disc on the bore's slip, which they overstate by up to sqrt(2)); a `drag` is
///   refused, as it would be N on one row and N m on the other;
/// - a universal joint: the hinge's row on each of its axes, `drag + mu (pin_radius radial +
///   radius axial)`, the reaction's parts across and along that axis; its `mu` needs a
///   `pin_radius` or a `radius`, as a hinge's does;
/// - a free body has no joint, and every friction field on one is refused.
///
/// On each kind a `flank_angle` (a screw's thread), a `noback` or a `duty_cap` (a
/// motor-driven hinge's) and a `pin` (the design check's, a hinge's or a slide's) are refused,
/// and so is a `parent` that is not the body's own `bodies[].parent`.  A `mu` is the entry's
/// own (the friction table is not read: a hinge's is not either).  `friction` false gives no
/// rows.
///
/// # Errors
///
/// [`Error::Scene`] naming the entry's field, the body and its kind.
fn multi_fric(
    ji: usize,
    j: &involve_scene::tendons::TendonJoint,
    b: &Body,
    parent: Option<usize>,
    named: Option<usize>,
    bodies: &[Body],
) -> Result<Vec<Fric>, Error> {
    let joint = b.frame.joint;
    multi_fric_fields(ji, j, b, parent, named, bodies)?;
    let mu = j.mu.unwrap_or(0.0);
    let (drag, radius) = (j.drag, j.radius);
    let pin_radius = j.pin_radius.unwrap_or(0.0);
    if joint == Joint::Free || !j.friction {
        return Ok(Vec::new());
    }
    let row = |k: usize, drag: f64, pin_radius: f64, radius: f64| Fric {
        body: b.i,
        parent: None,
        mu,
        drag,
        radius,
        thread: None,
        pin_radius,
        reacts: mu > 0.0,
        coord: Some(k),
    };
    let mut rows = Vec::new();
    if joint == Joint::Cylindrical {
        if mu > 0.0 {
            // its turn: the hinge's row where it has a radius to act at
            if pin_radius > 0.0 || radius > 0.0 {
                rows.push(row(0, 0.0, pin_radius, radius));
            }
            // its travel: the slide's
            rows.push(row(1, 0.0, 0.0, 0.0));
        }
    } else {
        let has_radius = pin_radius > 0.0 || (joint == Joint::Universal && radius > 0.0);
        if mu > 0.0 && !has_radius {
            let kind = b.kind.name();
            return Err(multi_refusal(
                ji,
                b,
                "mu",
                &format!(
                    "a {kind} joint's mu beside the radius it acts at ({})",
                    if joint == Joint::Ball {
                        "its pin_radius, the ball's"
                    } else {
                        "a pin_radius or a thrust bearing's radius"
                    }
                ),
                if joint == Joint::Ball {
                    "add `pin_radius`, the ball's radius (m), or remove `mu`"
                } else {
                    "add a `pin_radius` or a thrust bearing's `radius` (m), or remove `mu`"
                },
            ));
        }
        if mu > 0.0 || drag > 0.0 {
            rows.extend((0..joint.n()).map(|k| row(k, drag, pin_radius, radius)));
        }
    }
    Ok(rows)
}

/// The refusal of field `field` of `tendons.joints[ji]` on body b, a joint of more than one
/// coordinate (rung AC.6, [`multi_fric`]'s words): what was `expected`, and the body's kind.
fn multi_refusal(ji: usize, b: &Body, field: &str, expected: &str, adjust: &str) -> Error {
    crate::refuse(
        crate::at::tendons("joints", ji, &b.name).key(field),
        format!("{field} on body {}, a {} joint", b.name, b.kind.name()),
        expected,
        adjust,
    )
}

/// The fields a joint of more than one coordinate's entry may not give (rung AC.6,
/// [`multi_fric`]'s list): any friction field on a free body; a `flank_angle`, a `noback`, a
/// `duty_cap` or a `pin` on a ball, a cylindrical joint or a universal; a ball's `radius`; a
/// cylindrical's `drag`; a drag below 0 (the reader's refusal, held for a model built some
/// other way); and a `parent` that is not the body's own.
fn multi_fric_fields(
    ji: usize,
    j: &involve_scene::tendons::TendonJoint,
    b: &Body,
    parent: Option<usize>,
    named: Option<usize>,
    bodies: &[Body],
) -> Result<(), Error> {
    let joint = b.frame.joint;
    let kind = b.kind.name();
    if joint == Joint::Free {
        return match multi_friction_field(j) {
            Some(field) => Err(multi_refusal(
                ji,
                b,
                field,
                &format!(
                    "no friction on a free body (it has no joint: its {} coordinates are its \
                     own against the world)",
                    joint.n()
                ),
                &format!("remove `{field}`: a free body has no joint to rub"),
            )),
            None => Ok(()),
        };
    }
    // what each kind's friction takes, the words of each refusal
    let takes = match joint {
        Joint::Ball => "a ball's friction takes a mu with its pin_radius, and a drag",
        Joint::Cylindrical => {
            "a cylindrical joint's friction takes a mu, a pin_radius and a radius"
        }
        _ => "a universal joint's friction takes a mu with a pin_radius or a radius, and a drag",
    };
    let refused = [
        ("flank_angle", j.flank_angle.is_some()),
        ("noback", j.noback.is_some()),
        ("duty_cap", j.duty_cap.is_some()),
        ("pin", j.pin.is_some()),
        ("radius", joint == Joint::Ball && j.radius != 0.0),
        ("drag", joint == Joint::Cylindrical && j.drag != 0.0),
    ];
    if let Some((field, _)) = refused.into_iter().find(|&(_, given)| given) {
        return Err(multi_refusal(
            ji,
            b,
            field,
            &format!("no {field} on a {kind} joint ({takes})"),
            &format!("remove `{field}`"),
        ));
    }
    if j.drag.is_nan() || j.drag < 0.0 {
        return Err(multi_refusal(
            ji,
            b,
            "drag",
            "a drag >= 0",
            "set `drag` to 0 or more",
        ));
    }
    if let Some(p) = named.filter(|&p| Some(p) != parent) {
        return Err(crate::refuse(
            crate::at::tendons("joints", ji, &b.name).key("parent"),
            format!("{} on body {}, a {kind} joint", bodies[p].name, b.name),
            format!(
                "the body's own bodies[].parent ({}) or none, its joint's other body",
                parent.map_or("none: it is on the world", |q| bodies[q].name.as_str())
            ),
            match parent {
                Some(q) => format!("set `parent` to {:?}, or remove it", bodies[q].name),
                None => "remove `parent`: the joint is on the world".to_string(),
            },
        ));
    }
    Ok(())
}

/// The first field of a `tendons.joints[]` entry that a joint of more than one coordinate
/// would read as friction or a joint law (rung AC.4): `mu`, `drag`, `radius`, `flank_angle`,
/// `noback`, `duty_cap`, `pin_radius`, `pin`; None for an entry that gives none of them.
fn multi_friction_field(j: &involve_scene::tendons::TendonJoint) -> Option<&'static str> {
    [
        ("mu", j.mu.is_some()),
        ("drag", j.drag != 0.0),
        ("radius", j.radius != 0.0),
        ("flank_angle", j.flank_angle.is_some()),
        ("noback", j.noback.is_some()),
        ("duty_cap", j.duty_cap.is_some()),
        ("pin_radius", j.pin_radius.is_some()),
        ("pin", j.pin.is_some()),
    ]
    .into_iter()
    .find(|&(_, given)| given)
    .map(|(f, _)| f)
}

/// A screw's joint from its body (rung X.3): its turn per metre of
/// travel, s 2 pi / p.  The reader requires a screw's `pitch` (> 0, finite)
/// and `hand`; a scene built otherwise is refused here by the field's name
/// rather than run with a guessed thread.
fn screw_joint(i: usize, b: &involve_scene::Body) -> Result<Joint, Error> {
    let (Some(p), Some(hand)) = (b.pitch.filter(|p| p.is_finite() && *p > 0.0), b.hand) else {
        return Err(crate::refuse(
            crate::at::body(i, &b.name).key("pitch"),
            format!(
                "{:?} and {:?}",
                b.pitch,
                b.hand.map(involve_scene::Hand::name)
            ),
            "a screw's pitch (m a turn, > 0) and its hand (right or left)",
            "give the screw a `pitch` above 0 (m a turn) and a `hand`, \"right\" or \"left\"",
        ));
    };
    Ok(Joint::Screw(involve_geom::pose::Turn::new(
        hand.sign() * 2.0 * std::f64::consts::PI / p,
    )))
}

/// An angle range's frame and extent (`guides._frame` and `guides._span`):
/// the unit axis, angle 0 along `reference` made perpendicular to it (else
/// the default, `pose::perp`, the rule `guides.default_ref` has), and the
/// range's width at most a turn.
fn arc_of(
    at: &Path,
    axis_key: &str,
    axis: V3,
    reference: Option<V3>,
    a: involve_scene::guides::Span,
) -> Result<(V3, Arc), Error> {
    let k = unit_or(axis, &at.key(axis_key))?;
    let e1 = match reference {
        Some(r) => unit_or(
            sub(r, involve_geom::num::scale(dot(r, k), k)),
            &at.key("ref"),
        )?,
        None => involve_geom::pose::perp(k),
    };
    let da = (a.a1 - a.a0).min(2.0 * std::f64::consts::PI);
    Ok((
        k,
        Arc {
            e1,
            e2: involve_geom::num::cross(k, e1),
            a0: a.a0,
            da,
        },
    ))
}

/// The scene's laws compiled for the step (rung Z.3, 1.16.0; goal-v1.16.0's
/// item 1): each its two bodies' coordinates and its table
/// ([`crate::law::Law`]), the spline's moments solved once.  Rung Z.2 refused
/// every law here until the step had its rows; rung Z.3 refused friction
/// at a law (its `mu`, or the friction table's at its `point`:
/// `Scene::law_mu`) by name at its `.mu` until the step had the friction
/// row, which rung Z.4 adds: each law now carries its `mu` and `point`.
///
/// Rung Z.4's start check (Z.0 section 4): a law with friction needs a
/// contact normal at its point, which exists only where b's motion there,
/// `e = dp/dq_b`, and a's material motion there, u, are not parallel (`|e x
/// u|` the denominator of `kappa`, the normal force per unit of the law's
/// multiplier).  Refused by name at the law's `.point` where `|e x u|` is
/// under [`LAW_NORMAL_LEAST`] of `|e| |u|` at the scene's pose (a point on
/// a hinge's axis, a follower moving along the cam's own slide).  The
/// message names the field's path before ": expected", the form the
/// reader's refusals take.
#[expect(
    clippy::many_single_char_names,
    reason = "the derivation's symbols (Z.0-derive section 4): a, b, p, x, e, u"
)]
fn laws(sc: &Scene, bodies: &[Body]) -> Result<Vec<crate::law::Law>, Error> {
    let Some(td) = sc.tendons.as_ref() else {
        return Ok(Vec::new());
    };
    td.laws
        .iter()
        .enumerate()
        .map(|(i, l)| {
            let at = crate::at::tendons("laws", i, &l.name);
            let coord = |n: &str, side: &str| {
                bodies
                    .iter()
                    .find(|b| b.name == n)
                    .and_then(Body::dof)
                    .ok_or_else(|| {
                        crate::refuse(
                            at.key(side),
                            format!("{n:?}"),
                            "the name of a body with one joint coordinate",
                            format!(
                                "set `{side}` to a body with one joint coordinate: {}",
                                crate::at::names(
                                    bodies
                                        .iter()
                                        .filter(|b| b.dof().is_some() && b.frame.joint.n() == 1)
                                        .map(|b| b.name.as_str())
                                )
                            ),
                        )
                    })
            };
            let (a, b) = (coord(&l.body_a, "body_a")?, coord(&l.body_b, "body_b")?);
            let index = |n: &str| bodies.iter().position(|x| x.name == n).unwrap_or(0);
            let mut law = crate::law::Law::new(l, &at.to_string(), a, b)?;
            law.bodies = (index(&l.body_a), index(&l.body_b));
            law.mu = sc.law_mu(l);
            if let (Some(p), true) = (law.point, law.mu > 0.0) {
                let (ba, bb) = (&bodies[law.bodies.0], &bodies[law.bodies.1]);
                // the scene's pose: each frame at q = 0, the point carried by b's
                // every coordinate's, a joint of more than one's each (rung AC.4)
                let nq = bodies.iter().map(|b| b.frame.coords.end).max().unwrap_or(0);
                let x = bb.frame.pose(&vec![0.0; nq]).point(p);
                let (e, u) = (bb.frame.jac_col(x), ba.frame.jac_col(x));
                let c = involve_geom::num::norm(involve_geom::num::cross(e, u));
                let scale = involve_geom::num::norm(e) * involve_geom::num::norm(u);
                if c.is_nan() || c <= LAW_NORMAL_LEAST * scale {
                    return Err(crate::refuse(
                        at.key("point"),
                        format!(
                            "|e x u| = {c} at the scene's pose (e = dp/dq_b, u = a's motion at p)"
                        ),
                        "a point where body_b's motion and body_a's are not parallel, so the \
                         contact has a normal for its friction",
                        "move `point` off a hinge's axis and off the line both bodies move \
                         along, or set the law's `mu` to 0",
                    ));
                }
            }
            Ok(law)
        })
        .collect()
}

/// The least `|e x u| / (|e| |u|)` a law with friction may have at its
/// point at the scene's pose (rung Z.4): the sine of the angle between
/// b's motion there and a's.  At 1e-6 the normal force per unit of the
/// law's multiplier, `kappa = |f' e - u| / |e x u|`, is already 1e6 times
/// the table's: a contact whose friction bound would be that large has no
/// usable normal.  A bound on a degenerate geometry, not a tunable.
pub const LAW_NORMAL_LEAST: f64 = 1e-6;

/// Contact `i` of the scene compiled ([`Contact`]): its two guides as the
/// patches of their pair, in their bodies' frames.  The reader has checked
/// the names, the kinds, the bore's full turn and parallel axes and its
/// clearance (`involve_scene::validate`); a guide that is still not one
/// of the pair's (a scene built in code) is refused by name here.  Its
/// friction coefficient is the contact's, else the table's (rung Y.4: Y.3
/// refused any above 0 until the friction rows were in the step), and its
/// friction frame's body-a directions ([`Contact::e`]).
#[expect(
    clippy::many_single_char_names,
    reason = "the contact's sides, a and b, and their guides, as the derivation names them"
)]
#[expect(
    clippy::too_many_lines,
    reason = "one match a side over the guide kinds the four pairs take; split, each arm would pass \
              its guide's fields along"
)]
fn contact_of(sc: &Scene, i: usize, bi: &HashMap<&str, usize>) -> Result<Contact, Error> {
    use involve_scene::guides::Shape;
    let c = &sc.scenario.contacts[i];
    let at = crate::at::scenario("contacts", i, Some(&c.name));
    let body = |name: &str, side: &str| {
        bi.get(name).copied().ok_or_else(|| {
            crate::refuse(
                at.key(side),
                format!("{name:?}"),
                "a body of the scene",
                format!(
                    "set `{side}` to one of the scene's bodies: {}",
                    crate::at::names(sc.bodies.iter().map(|b| b.name.as_str()))
                ),
            )
        })
    };
    let (a, b) = (body(&c.body_a, "body_a")?, body(&c.body_b, "body_b")?);
    let Some((_, ga, gb)) = sc.contact_pair(c) else {
        let pairs: Vec<String> = involve_scene::CONTACT_PAIRS
            .iter()
            .map(|(x, y, _)| format!("{x} on {y}"))
            .collect();
        return Err(crate::refuse(
            &at,
            format!(
                "{:?} on {:?} and {:?} on {:?}",
                c.guide_a, c.body_a, c.guide_b, c.body_b
            ),
            "guides on its two bodies that make one of the four pairs",
            format!(
                "name in `guide_a` and `guide_b` guides of the two bodies whose kinds make a \
                 pair: {}",
                pairs.join(", ")
            ),
        ));
    };
    // each guide's path as the reader writes it (rung AK.10)
    let (at_a, at_b) = (
        crate::at::guide(sc, a, &c.guide_a),
        crate::at::guide(sc, b, &c.guide_b),
    );
    // the friction coefficient (rung Y.4): the contact's own, else the table's for the two
    // bodies' materials, else 0 (the reader has bounded it)
    let mu = sc.contact_mu(c);
    let x_axis = [1.0, 0.0, 0.0];
    let mut e = [x_axis; 2];
    let pa = match &ga.shape {
        Shape::Rectangle { normal, u, .. } => {
            let n = unit_or(*normal, &at_a.key("normal"))?;
            e = [
                unit_or(
                    sub(*u, involve_geom::num::scale(dot(*u, n), n)),
                    &at_a.key("u"),
                )?,
                n,
            ];
            Convex::Point { x: ga.point }
        }
        Shape::Annulus {
            normal, reference, ..
        } => {
            let (n, arc) = arc_of(
                &at_a,
                "normal",
                *normal,
                *reference,
                involve_scene::guides::Span {
                    a0: 0.0,
                    a1: 2.0 * std::f64::consts::PI,
                },
            )?;
            e = [arc.e1, n];
            Convex::Point { x: ga.point }
        }
        Shape::Cylinder {
            inside: false,
            axis,
            reference,
            radius,
            z0,
            z1,
            a,
        } => {
            let (k, arc) = arc_of(&at_a, "axis", *axis, *reference, *a)?;
            e[0] = k;
            Convex::Cylinder {
                c: ga.point,
                k,
                r: *radius,
                z0: *z0,
                z1: *z1,
                arc,
            }
        }
        Shape::Fillet {
            axis,
            reference,
            radius_minor,
            z0,
            z1,
            b,
        } => {
            let (k, arc) = arc_of(&at_a, "axis", *axis, *reference, *b)?;
            e[0] = k;
            Convex::Cylinder {
                c: ga.point,
                k,
                r: *radius_minor,
                z0: *z0,
                z1: *z1,
                arc,
            }
        }
        Shape::Torus {
            axis,
            reference,
            radius_major,
            radius_minor,
            a,
            b,
        } => {
            let (k, arc) = arc_of(&at_a, "axis", *axis, *reference, *a)?;
            e[0] = k;
            Convex::Torus {
                c: ga.point,
                k,
                rm: *radius_major,
                rho: *radius_minor,
                arc,
                b0: b.a0,
                db: (b.a1 - b.a0).min(2.0 * std::f64::consts::PI),
            }
        }
        _ => {
            return Err(crate::refuse(
                at.key("guide_a"),
                format!("a {}", ga.kind()),
                "a face, a cylinder or an edge",
                format!(
                    "set `guide_a` to a face, a cylinder or an edge of body {:?}",
                    c.body_a
                ),
            ));
        }
    };
    let pb = match &gb.shape {
        Shape::Rectangle {
            normal,
            u,
            u0,
            u1,
            v0,
            v1,
        } => {
            let n = unit_or(*normal, &at_b.key("normal"))?;
            let uu = unit_or(
                sub(*u, involve_geom::num::scale(dot(*u, n), n)),
                &at_b.key("u"),
            )?;
            Surface::Rect {
                o: gb.point,
                n,
                u: uu,
                v: involve_geom::num::cross(n, uu),
                u0: *u0,
                u1: *u1,
                v0: *v0,
                v1: *v1,
            }
        }
        Shape::Annulus {
            normal,
            reference,
            radius_in,
            radius_out,
            a,
        } => {
            let (n, arc) = arc_of(&at_b, "normal", *normal, *reference, *a)?;
            Surface::Annulus {
                o: gb.point,
                n,
                rin: *radius_in,
                rout: *radius_out,
                arc,
            }
        }
        Shape::Cylinder {
            inside: true,
            axis,
            reference,
            radius,
            z0,
            z1,
            a,
        } => {
            let (k, arc) = arc_of(&at_b, "axis", *axis, *reference, *a)?;
            Surface::Bore {
                c: gb.point,
                k,
                e1: arc.e1,
                big_r: *radius,
                z0: *z0,
                z1: *z1,
            }
        }
        _ => {
            return Err(crate::refuse(
                at.key("guide_b"),
                format!("a {}", gb.kind()),
                "a face or a bore",
                format!("set `guide_b` to a face or a bore of body {:?}", c.body_b),
            ));
        }
    };
    Ok(Contact {
        name: c.name.clone(),
        a,
        b,
        pa,
        pb,
        mu,
        e,
    })
}

/// A cylinder in a bore keeps its axis along the bore's however the two
/// bodies move (rung Y.3, attempt 3; its verifier's defect 1 of attempt 2).
/// The bore's gap (Y.0 §5.3, `involve_geom::contact`'s `in_bore`) reads
/// the axes' offset alone and holds only while they stay parallel; the
/// reader checks them parallel at the scene's pose (`AXES_PARALLEL`), but
/// a hinge (or a screw, which turns as it travels) on either body's chain
/// about another axis would tilt the pin as it turns, and the gap would
/// read the offset of two crossing axes while the pin's rim went through
/// the wall: Y.0's edge in a bore, not one of the four pairs.  So every
/// turning joint on both chains must turn about the pin's own line, within
/// `TWIST_PARALLEL` (1e-6 rad, a scene's seven digits on two axes written
/// the same, as the twisted segment's hinges are held), or the contact is
/// refused by name at its `guide_a`.  What a hinge that far off costs: a
/// turn of it tilts the pin by at most `2 x TWIST_PARALLEL`, its rim moving
/// by that times its farthest end's `|z|` (6e-9 m on the pin case's 3 mm),
/// against a clearance of at least `CLEARANCE`'s floor.  Slides carry the
/// axis without turning it, and a hinge about the pin's line, even offset
/// from it, moves the axis round parallel to itself, which the offset
/// reads.  A common parent's hinge is refused too, though it turns both
/// axes together: no case needs it and the check stays a chain walk.
fn pin_stays_parallel(i: usize, c: &Contact, bodies: &[Body], tree: &Tree) -> Result<(), Error> {
    use involve_geom::twist::{TWIST_PARALLEL, off_axis};
    let (Convex::Cylinder { k, .. }, Surface::Bore { .. }) = (&c.pa, &c.pb) else {
        return Ok(());
    };
    let pin = matvec(&bodies[c.a].frame.r0, *k);
    for side in [c.a, c.b] {
        for &j in tree.chain(side) {
            let f = &tree.frames()[j];
            if !matches!(f.joint, Joint::Hinge | Joint::Screw(_)) || f.dof.is_none() {
                continue;
            }
            let off = off_axis(f.axis, pin);
            if off.is_nan() || off > TWIST_PARALLEL {
                return Err(crate::refuse(
                    crate::at::scenario("contacts", i, Some(&c.name)).key("guide_a"),
                    format!(
                        "body {}'s joint turning {off:.3e} rad off the pin's axis",
                        bodies[j].name
                    ),
                    format!(
                        "a pin whose bodies turn about its own axis only (within \
                         {TWIST_PARALLEL:e} rad): a turn about another tilts it in its bore, an \
                         edge in a bore, not one of the four pairs"
                    ),
                    format!(
                        "write body {}'s `axis` parallel to the pin's in the world, or pair \
                         bodies whose joints turn about the pin's line",
                        bodies[j].name
                    ),
                ));
            }
        }
    }
    Ok(())
}

/// A cable's twisted segment from its first node's `twist` (rung J.3): the
/// surface from its `point`, `axis` and `radius`, n0 from its `turns`, and
/// each node's chain's hinges with their share of the turn about the axis
/// in the world.  A hinge on either chain about another axis is refused by
/// name (the owner's ruling 1 of 2026-11-25): its turn would carry the
/// twist's axis round, and the angle would depend on the path taken.
fn twisted(
    ci: usize,
    c: &involve_scene::tendons::TendonCable,
    tw: &involve_scene::tendons::Twist,
    nodes: &[RouteNode],
    bodies: &[Body],
    tree: &Tree,
) -> Result<SegTwist, Error> {
    // the first node's twist, as the reader writes its path (rung AK.10)
    let node = |k: usize| {
        crate::at::tendons("cables", ci, &c.name)
            .key("nodes")
            .item(k, Some(&c.nodes[k].body))
    };
    let at = node(0).key("twist");
    let surface =
        involve_geom::twist::Cylinder::new(tw.point, tw.axis, tw.radius).map_err(|e| {
            crate::refuse(
                &at,
                e.0,
                "a twist's cylinder: an axis not zero and a radius above zero",
                "give the twist an `axis` not zero and a `radius` above zero (m)",
            )
        })?;
    let point = |k: usize| match nodes[k].geom {
        NodeGeom::End { p, .. } => Ok(p),
        _ => Err(crate::refuse(
            node(k).key("type"),
            format!("{:?}", c.nodes[k].type_name()),
            "a twisted segment between two `end` nodes",
            "make the twisted segment's two nodes `end`s (a twist on a route of two ends), or \
             remove the `twist`",
        )),
    };
    let ends = [point(0)?, point(1)?];
    let bs = [nodes[0].body, nodes[1].body];
    let u = matvec(&bodies[bs[0]].frame.r0, surface.axis);
    let share = |b: usize| {
        involve_geom::twist::shares(tree, b, u).map_err(|(h, off)| {
            crate::refuse(
                &at,
                format!(
                    "body {}'s hinge turns about an axis not parallel to the twist's: {off:.3e} \
                     rad off it, past the {:e} rad a scene's 7 digits allow",
                    bodies[h].name,
                    involve_geom::twist::TWIST_PARALLEL
                ),
                "a twisted segment's bodies turning about its own axis only",
                format!(
                    "write body {}'s `axis` parallel to the twist's `axis` in the world, or tie \
                     the segment to bodies that turn about its axis only",
                    bodies[h].name
                ),
            )
        })
    };
    Ok(SegTwist {
        twist: involve_geom::twist::Twist {
            theta0: 2.0 * std::f64::consts::PI * tw.turns,
            bodies: bs,
            points: ends,
            shares: [share(bs[0])?, share(bs[1])?],
            lay: 0.0,
        },
        surface,
        pieces: involve_geom::twist::TWIST_PER_TURN,
        max_stretch: tw.max_stretch,
    })
}

impl Cable {
    /// Each node with an unknown material coordinate, in the order of
    /// `sidx` (rung AB.4, 1.18.0; AB.0-derive's section 5): (node k, the
    /// segment before it, the segment after it, its slot in `sidx`).  An
    /// open cord's inner nodes 1..K, `(k, k - 1, k, k - 1)`, the integers
    /// and the order every node loop read before; a closed cord's every
    /// node 0..n, `(k, (k + n - 1) % n, k, k)`, node 0's segment before it
    /// the last, from node n - 1 back to it.
    pub fn inner_nodes(&self) -> impl Iterator<Item = (usize, usize, usize, usize)> + use<> {
        let (closed, k) = (self.closed, self.k);
        let lo = usize::from(!closed);
        (lo..k).map(move |n| {
            if closed {
                (n, (n + k - 1) % k, n, n)
            } else {
                (n, n - 1, n, n - 1)
            }
        })
    }

    /// The wound strain of the drum at node k.
    #[must_use]
    pub fn eps_w_at(&self, k: usize) -> f64 {
        self.eps_w
            .iter()
            .find(|(kk, _)| *kk == k)
            .map_or(0.0, |(_, e)| *e)
    }
}

/// One compiled spring (rung E.2, 1.6.0; `involve_scene::tendons::TendonSpring`):
/// a linear spring with a damper between a point of body `a` and a point of
/// body `b`, or the world's point `pb` when there is no `b`.  Its force
/// along the line between them is `P = k (L - L0) + c dL/dt`, positive
/// stretched (it pushes when compressed, unlike a cord), its stored energy
/// `k (L - L0)^2 / 2`; `dL/dt` is the length's change over the step, as a
/// cord's strain rate is ([`crate::solver`]'s evaluation).
#[derive(Clone, Debug)]
pub struct Spring {
    /// The scene's name.
    pub name: String,
    /// Its path in the scene as the reader writes it, `tendons.springs[i](name)` (rung AK.10: the
    /// lay's refusals name it).
    pub at: String,
    /// The first end's body (its index).
    pub a: usize,
    /// The first end, in body a's frame.
    pub pa: V3,
    /// The second end's body, if not the world.
    pub b: Option<usize>,
    /// The second end, in body b's frame or the world's.
    pub pb: V3,
    /// Stiffness k (N/m).
    pub k: f64,
    /// Damping c (N s/m).
    pub c: f64,
    /// How the rest length is given (the lay reads it).
    pub lay: SpringLay,
    /// The rest length L0 (m), set at the lay.
    pub l0: f64,
    /// Its travel's shortest and longest lengths (m), as the scene gives
    /// them (rung E.3): judged by the design check and the run's
    /// `spring_travel` monitor, never by the step.
    pub travel: (Option<f64>, Option<f64>),
}

/// A magnet's pull against its gap g = L, the distance between its two
/// points (rung AD.3, 1.20.0; the owner's rulings 2 (a) and 4 (a);
/// AD.0-derive's section 3.1): its force F(g) >= 0 (a pull, the spring's
/// sign: positive draws the two points together), its slope dF/dg, and its
/// potential U(g) with dU/dg = F, so the energy record's `elastic` holds
/// the magnet's energy as a state function (ruling 5 (a)).
#[derive(Clone, Debug, PartialEq)]
pub enum Magnet {
    /// F = F0 (g0 / (g0 + g))^2, U = F0 g0 g / (g0 + g): a pot magnet's
    /// datasheet fit, F0 the pull at no gap and g0 the gap at which it falls
    /// to a quarter (AD.0's reading R1).
    Closed {
        /// F(0) (N).
        f0: f64,
        /// The gap scale (m).
        g0: f64,
    },
    /// Rows (gap, force) from gap 0, read straight between rows and 0 past
    /// the last (whose force is 0, so F is continuous and U is C1), with
    /// each row's potential `u[i]` = the integral of F from 0 to its gap,
    /// summed piece by piece as the trapezoid each straight piece is
    /// exactly: `u[i + 1] = u[i] + (g[i+1] - g[i]) (F[i] + F[i+1]) / 2`.
    Table {
        /// The rows, as the scene gives them (validated: AD.2).
        rows: Vec<[f64; 2]>,
        /// The potential at each row's gap (J).
        u: Vec<f64>,
    },
}

impl Magnet {
    /// The model's magnet of the scene's law, the table's potentials summed.
    #[must_use]
    pub fn of(law: &involve_scene::tendons::MagnetLaw) -> Magnet {
        match law {
            involve_scene::tendons::MagnetLaw::Closed { f0, g0 } => {
                Magnet::Closed { f0: *f0, g0: *g0 }
            }
            involve_scene::tendons::MagnetLaw::Table(rows) => {
                let mut u = Vec::with_capacity(rows.len());
                let mut acc = 0.0;
                u.push(acc);
                for w in rows.windows(2) {
                    acc += (w[1][0] - w[0][0]) * (w[0][1] + w[1][1]) / 2.0;
                    u.push(acc);
                }
                Magnet::Table {
                    rows: rows.clone(),
                    u,
                }
            }
        }
    }

    /// Its pull at no gap, F(0) (N): `magnet_release`'s scale (ruling 6 (a)).
    #[must_use]
    pub fn f0(&self) -> f64 {
        match self {
            Magnet::Closed { f0, .. } => *f0,
            Magnet::Table { rows, .. } => rows.first().map_or(0.0, |r| r[1]),
        }
    }

    /// (F, dF/dg, U) at the gap g >= 0 (m): the pull (N), its slope (N/m,
    /// never positive) and the potential (J), U(0) = 0.  On a table the slope
    /// is the piece's that holds g (the piece ending at a row's gap, so a
    /// row is read from the side the gap closes from; past the last row 0).
    #[must_use]
    pub fn at(&self, g: f64) -> (f64, f64, f64) {
        match self {
            Magnet::Closed { f0, g0 } => {
                let s = g0 + g;
                let r = g0 / s;
                let f = f0 * r * r;
                (f, -2.0 * f / s, f0 * g0 * g / s)
            }
            Magnet::Table { rows, u } => {
                for (i, w) in rows.windows(2).enumerate() {
                    if g <= w[1][0] {
                        let d = w[1][0] - w[0][0];
                        let slope = (w[1][1] - w[0][1]) / d;
                        let x = g - w[0][0];
                        return (
                            w[0][1] + slope * x,
                            slope,
                            u[i] + w[0][1] * x + slope * x * x / 2.0,
                        );
                    }
                }
                (0.0, 0.0, u.last().copied().unwrap_or(0.0))
            }
        }
    }
}

/// A force law's law in the step (rung AD.3, 1.20.0; the bumper rung
/// AD.4's): each kind's law of the line's length L and its rate.
#[derive(Clone, Debug, PartialEq)]
pub enum PairLaw {
    /// A magnet: P = F(L), a pull ([`Magnet`]).
    Magnet(Magnet),
    /// A dashpot: P = c dL/dt (AD.0-derive's section 3.2), c (N s/m) > 0,
    /// no stiffness (ruling 3 (a)).
    Damper {
        /// Its coefficient c (N s/m).
        c: f64,
    },
    /// A bumper (rung AD.4; AD.0-derive's section 3.3): the spring's law k
    /// (L - L0) + c dL/dt gated on compression, L < L0, and clamped at 0 so
    /// it never pulls (the owner's ruling 7 (a)), 0 at L >= L0.  One-sided
    /// in force, not a constraint: no multiplier.
    Bumper {
        /// Its stiffness k (N/m), > 0.
        k: f64,
        /// Its damper's coefficient c (N s/m), >= 0.
        c: f64,
        /// How its free length is given (the scene's).
        lay: BumperLay,
        /// Its free length L0 (m), set at the lay from `lay` (0 until
        /// then, as a [`Spring`]'s `l0`).
        l0: f64,
    },
}

/// One compiled force law (rung AD.3, 1.20.0; `involve_scene::tendons::TendonForce`):
/// a force along the line between a point of body `a` and a point of body
/// `b` (or the world's point `pb` without one), as a [`Spring`]'s is, its
/// value P a law of the line's length L and its rate, P > 0 a pull.
#[derive(Clone, Debug)]
pub struct PairForce {
    /// The scene's name.
    pub name: String,
    /// Its path in the scene as the reader writes it, `tendons.forces[i](name)` (rung AK.10: the
    /// lay's refusals name it).
    pub at: String,
    /// The first end's body (its index).
    pub a: usize,
    /// The first end, in body a's frame.
    pub pa: V3,
    /// The second end's body, if not the world.
    pub b: Option<usize>,
    /// The second end, in body b's frame or the world's.
    pub pb: V3,
    /// Its law.
    pub law: PairLaw,
}

/// The scene's model, as `TendonSolver.__init__` builds it before the lay.
#[derive(Clone, Debug)]
pub struct Model {
    /// Every body of the scene, in its order.
    pub bodies: Vec<Body>,
    /// Their frames and parents (the geometry's input; rung M.4b's serial
    /// joints), in the same order.
    pub tree: Tree,
    /// Each coordinate's body, in coordinate order: a moving body's index once for each of its
    /// joint's coordinates (rung AC.4: a ball's three times, contiguous from its `dof`; a
    /// body of one coordinate once, as before).
    pub dofs: Vec<usize>,
    /// The generalized masses, one a coordinate: a body's own, about its
    /// own joint (a chained coordinate's is its own body's alone, the scale
    /// a stop's or a friction row's compliance is set by; its momentum
    /// row reads the chain's, [`Model::coupled`]).
    pub m: Vec<f64>,
    /// Whether each coordinate's body is in a chain (rung M.4b): its
    /// momentum row is the chain's (`Solver`'s Kane rows), not `m dv / h`.
    pub coupled: Vec<bool>,
    /// Each ball's viscous damping on its turn relative to its parent (rung AC.4): its turn's
    /// first coordinate and c (N m s/rad), a torque `-c w`, from its `tendons.joints[]`
    /// entry's `damping` (Q.7's proposal, the conical pendulum's; read since the owner's
    /// ruling 1 of 2026-12-07).  Empty for a scene without one, whose step is as before.
    pub turn_damping: Vec<(usize, f64)>,
    /// Gravity (m/s^2, world).
    pub g: V3,
    /// Each coordinate's prescription, if any.
    pub pres: Vec<Option<Prescribed>>,
    /// Each coordinate's angle table's last time, if an `angle` drive
    /// prescribes it (`pres_end`: where a motor on the same joint takes
    /// over).
    pub pres_end: Vec<Option<f64>>,
    /// Each coordinate's motor, if any.
    pub motor: Vec<Option<Motor>>,
    /// Each coordinate's no-back, if any: 0 holds both ways while the
    /// motor's duty is 0; +1 / -1 (rung 5.2, one-way) the way the joint
    /// may still turn then.
    pub noback: Vec<Option<i8>>,
    /// Each coordinate's duty cap by angle, if any.
    pub duty_cap: Vec<Option<DutyCap>>,
    /// The friction rows.
    pub fric: Vec<Fric>,
    /// The stops.
    pub stops: Vec<Stop>,
    /// The contacts (rung Y.3), in the scene's order: each one unknown of
    /// the step's contact block, after the loop block; empty for a scene
    /// without one, whose step is as before.
    pub contacts: Vec<Contact>,
    /// The cables.
    pub cables: Vec<Cable>,
    /// The springs (rung E.2), in the scene's order.
    pub springs: Vec<Spring>,
    /// The force laws (rung AD.3, 1.20.0: the magnets and dampers), in the
    /// scene's order: empty for a scene without one, whose step is as
    /// before.
    pub forces: Vec<PairForce>,
    /// The springs on a joint (rung X.4), in the scene's order: empty for
    /// a scene without one, whose step is as before.
    pub joint_springs: Vec<JointSpring>,
    /// The couplings (rung U.3), in the scene's order: each one unknown of
    /// the step's coupling block, after the runner block; empty for a
    /// scene without one, whose step is as before.
    pub couplings: Vec<Coupling>,
    /// The laws between two joint coordinates (rung Z.3), in the scene's
    /// order: each two unknowns of the step's law block, the last block,
    /// after the contacts'; empty for a scene without one, whose step is as
    /// before.
    pub laws: Vec<crate::law::Law>,
    /// The pins and slots (rung W.3, goal-v1.13.0's item 1), pins first,
    /// each in the scene's order: a pin two unknowns of the step's loop
    /// block, a slot one, after the loss block; empty for a scene without
    /// one, whose step is as before ([`crate::loops`]).
    pub loops: Vec<crate::loops::Loop>,
    /// The couplings with a loss (rung U.4: c > 0, an efficiency under 1),
    /// their indices in `couplings`, in order: each one unknown of the
    /// step's loss block, after the coupling block; empty where every mesh
    /// is ideal, whose step is U.3's to the bit.
    pub lossy: Vec<usize>,
    /// The number of inner nodes (the material coordinates the step solves).
    pub ns: usize,
    /// The runners (rung K.3), cable after cable: each has two unknowns of
    /// the step's runner block, its z and its psi; empty for a scene
    /// without one, whose step is as before.
    pub runners: Vec<RunnerRef>,
    /// The runner block at the lay: each runner's laid z (its point
    /// projected on its guide's axis) and psi 0.
    pub rz0: Vec<f64>,
    /// The `bears_on` of the scene's cords, resolved (rung K.4): each
    /// adds its bearer's pressure to a node's holding bound; empty for a
    /// scene without one, whose step is as before.
    pub bears: Vec<Bearing>,
    /// The loads: (body index, point in its frame, the table's times, and
    /// the force's three columns).
    pub loads: Vec<LoadTable>,
    /// The step (s).
    pub h: f64,
    /// The residual a step is accepted at.
    pub newton_tol: f64,
    /// Newton iterations before a step is halved.
    pub newton_max: usize,
    /// The rigid verdict (rung AI.3, `tendons.settings.strict`): the
    /// regularized fallback is not tried, and a step whose rigid solve and
    /// rescue fail at the halving's floor stops the run, the message naming
    /// the setting and the fallback.  False (the default) where the scene
    /// does not give it; the rigid attempt is the same either way.
    pub strict: bool,
    /// The scene's file, as given (tendon.npz's meta).
    pub scene_path: Option<String>,
    /// Whether each body's `tendons.joints[]` entry declares a pin (rung
    /// AA.3, 1.17.0: a `pin_radius` or a `pin`, read since rung AA.2), by
    /// body index: with a chain, what makes a run compute and write its
    /// joints' reactions ([`Model::reacting`], the owner's ruling 5 (a)).
    pub pinned: Vec<bool>,
}

/// An external load as arrays (`TendonSolver._load`'s table).
#[derive(Clone, Debug)]
pub struct LoadTable {
    /// The loaded body.
    pub body: usize,
    /// Where, the body's frame (default its com).
    pub point: V3,
    /// The table's times.
    pub t: Vec<f64>,
    /// fx, fy, fz at those times (N, world).
    pub f: [Vec<f64>; 3],
}

impl LoadTable {
    /// The force at time t (`_load`).
    #[must_use]
    pub fn at(&self, t: f64) -> V3 {
        std::array::from_fn(|k| crate::interp::interp(t, &self.t, &self.f[k]))
    }
}

/// `v` made unit, or the field at `at` refused (rung AK.10: its path and an adjustment; before,
/// "a zero direction" alone).  A `reference` or a face's `u` is made perpendicular to its axis
/// or normal first, so one along it is zero here too, and the words say so.
/// Stop `i` of `sc` refused: its two faces do not face each other at the scene's pose (rung
/// AF.7's words, rung AK.10's path and adjustment), the one refusal the model and the start
/// check (`involve_monitors::check::stops_opposed`, which meets it first) both make.
#[must_use]
pub fn stop_not_opposed(sc: &Scene, i: usize) -> involve_scene::SceneError {
    let s = &sc.scenario.stops[i];
    let flip = sc
        .bodies
        .iter()
        .position(|b| b.name == s.body_b)
        .map_or_else(
            || format!("guide {:?} of body {}", s.face_b, s.body_b),
            |b| crate::at::guide(sc, b, &s.face_b).key("normal").to_string(),
        );
    involve_scene::SceneError::new(
        &crate::at::scenario("stops", i, None).key("face_b"),
        format!(
            "stop {}.{}|{}.{}: the faces do not face each other (normals not opposed)",
            s.body_a, s.face_a, s.body_b, s.face_b
        ),
        "two faces whose normals oppose at the scene's pose, each pointing out of its body \
         toward the other",
        format!(
            "flip {flip} (its sign), or name in `face_b` a face of {} that faces {:?}",
            s.body_b, s.face_a
        ),
    )
}

fn unit_or(v: V3, at: &Path) -> Result<V3, Error> {
    unit(v).ok_or_else(|| {
        let name = at.name();
        let across = matches!(name.as_str(), "ref" | "u");
        crate::refuse(
            at,
            if across {
                "a zero direction once made perpendicular to the axis (along it, or zero)"
                    .to_string()
            } else {
                format!("a zero direction {v:?}")
            },
            if across {
                "a direction across the guide's axis or normal"
            } else {
                "a direction of length above zero"
            },
            if across {
                format!("set `{name}` to a direction not along the axis or normal, or remove it")
            } else {
                format!("set `{name}` to a direction of length above zero")
            },
        )
    })
}

impl Model {
    /// The model of `sc` (`TendonSolver.__init__` up to the lay), at the
    /// step `step` if given (else the scene's settings, else `STEP`).
    ///
    /// # Errors
    ///
    /// A scene the tendon model cannot be built from (the error names the cable, node or body);
    /// a closed cord's lay's own refusals (rung AB.3: a tilted pulley, a crossed belt, a
    /// pretension per segment not one a segment), each by name.
    /// Since rung AB.4 (1.18.0) a closed cord and a toothed wrap are built and stepped.
    #[expect(
        clippy::neg_cmp_op_on_partial_ord,
        reason = "a negated comparison fails NaN too, as the Python rule (not x > y) does"
    )]
    #[expect(
        clippy::many_single_char_names,
        reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
    )]
    #[expect(
        clippy::too_many_lines,
        reason = "one procedure in the order of the original it ports; split, its parts would pass most of its locals between them"
    )]
    #[expect(
        clippy::cast_sign_loss,
        reason = "newton_max is checked non-negative just above"
    )]
    #[expect(
        clippy::cast_possible_truncation,
        reason = "newton_max is checked non-negative just above"
    )]
    pub fn new(sc: &Scene, step: Option<f64>) -> Result<Model, Error> {
        let td = sc.tendons.as_ref().ok_or_else(|| {
            crate::refuse(
                Path::root().key("tendons"),
                "nothing (the section is missing)",
                "a tendons section (the tendon mode's)",
                // rung AN.4 (2.0.0's item 3): the section's `cables` may be empty; until then
                // "a section with at least one cable", and a mechanism with no cord carried a
                // slack stay between two fixed bodies
                "add a `tendons` section (its `cables` may be empty) and set `solver.mode` to \
                 \"tendon\"",
            )
        })?;
        let st = &td.settings;
        let h = step.or(st.step).unwrap_or(STEP);
        let newton_tol = st.newton_tol.unwrap_or(involve_geom::consts::NEWTON_TOL);
        let newton_max = match st.newton_max {
            Some(n) if n < 0 => {
                return Err(crate::refuse(
                    Path::root()
                        .key("tendons")
                        .key("settings")
                        .key("newton_max"),
                    format!("{n} < 0"),
                    "Newton's iterations a step, 0 or more",
                    format!(
                        "set `newton_max` to 0 or more, or remove it for the default {}",
                        involve_geom::consts::NEWTON_MAX
                    ),
                ));
            }
            Some(n) => n as usize,
            None => involve_geom::consts::NEWTON_MAX,
        };
        // bodies and their coordinates
        let mut bodies = Vec::with_capacity(sc.bodies.len());
        let mut dofs = Vec::new();
        for (i, b) in sc.bodies.iter().enumerate() {
            let joint = match b.kind {
                Kind::Slide => Joint::Slide,
                Kind::Hinge | Kind::Driven => Joint::Hinge,
                Kind::Fixed => Joint::Fixed,
                // its travel the coordinate, its turn following by its pitch and hand (rung X.3)
                Kind::Screw => screw_joint(i, b)?,
                // the joints of more than one coordinate (rung AC.4, 1.19.0's item 1: refused
                // by kind from rung AC.2 until the step had their coordinates)
                Kind::Cylindrical => Joint::Cylindrical,
                Kind::Universal => Joint::Universal,
                Kind::Ball => Joint::Ball,
                Kind::Free => Joint::Free,
            };
            let dof = if joint == Joint::Fixed {
                None
            } else {
                Some(dofs.len())
            };
            // a universal's axis is its `axis_a` (rung AC.4); every other kind's its `axis`
            let axis = if joint == Joint::Universal {
                b.axis_a
            } else {
                b.axis
            };
            let frame = Frame::new(joint, b.position, b.quaternion, axis, dof).map_err(|e| {
                let key = if joint == Joint::Universal {
                    "axis_a"
                } else {
                    "axis"
                };
                crate::refuse(
                    crate::at::body(i, &b.name).key(key),
                    format!("{e} (a {} body)", b.kind.name()),
                    "a moving body's axis, a direction not zero",
                    format!("add the field `{key}`: the joint's axis, a direction not zero"),
                )
            })?;
            if b.mass.is_none() && b.density.is_some() && b.mesh.is_some() {
                // the words say what a maker can do, not where the engine came from (1.2.1,
                // D.3's oddity 2, reworded in D.4).  `involve check` refuses it with these words
                // too (rung S.3, 1.3.0's item 4: it passed it before).  Not computed from the
                // mesh: the particle solver took it from trimesh's mass properties, which this
                // program has never had, and a mesh's volume is a mass only where the mesh is
                // closed and drawn in metres; one drawn in millimetres is 1e9 times off, which a
                // mass given by hand is not, and which `involve check --design`'s density finding
                // is there to catch.  A Scene error since rung S.4 (S.3's verifier's fault 5: it
                // printed "NotPorted:", a word of the program's history), and worded by the
                // body's kind: a moving body needs its mass (and its com and inertia if it
                // turns); a fixed body that a parent carries weighs on it, so needs its mass
                // alone; a fixed body on the world has no use for one, so its density is read
                // as nothing, as a mass beside a density is
                let at = crate::at::body(i, &b.name).key("mass");
                let found = format!(
                    "nothing, beside a density {} kg/m^3 and a mesh",
                    b.density.unwrap_or_default()
                );
                let expected = "a body's mass (kg): a mass from its mesh and density is not in \
                                the tendon mode";
                if joint != Joint::Fixed {
                    return Err(crate::refuse(
                        at,
                        found,
                        expected,
                        "give the body its mass (kg), and its com and inertia if it turns",
                    ));
                }
                if b.parent.is_some() {
                    return Err(crate::refuse(
                        at,
                        found,
                        expected,
                        "give the body its mass (kg): its parent carries its weight",
                    ));
                }
            }
            let mass = b.mass.unwrap_or(0.0);
            let com = b.com.unwrap_or([0.0; 3]);
            let inertia: M3 = b.inertia.unwrap_or([[0.0; 3]; 3]);
            // a joint of more than one coordinate's point and second axis (rung AC.4; AC.3's
            // verifier's note 4: `Frame::new` puts the point at the position)
            let frame = spatial_frame(i, frame, b, com)?;
            let gmass = match joint {
                Joint::Hinge => axial_inertia(&frame, mass, com, &inertia),
                // the turn's kinetic energy on the travel's rate (rung X.3, X.0-derive section
                // d.2): the centre of mass's along-axis and across-axis velocities are
                // orthogonal, so KE = (m + I k^2) v^2 / 2, k the turn per metre
                Joint::Screw(k) => {
                    mass + axial_inertia(&frame, mass, com, &inertia) * k.get() * k.get()
                }
                Joint::Slide => mass,
                Joint::Fixed => 0.0,
                // their n x n blocks are the chain inertia's, not a diagonal mass (rung AC.3, the
                // owner's ruling of 2026-12-07: one arm, no existing arm changed, so not merged
                // into the fixed body's); each coordinate's own scale is `Model::m`'s
                // (`own_masses`, rung AC.4)
                #[expect(
                    clippy::match_same_arms,
                    reason = "a fixed body's 0 and these kinds' 0 are two reasons, kept apart"
                )]
                Joint::Cylindrical | Joint::Universal | Joint::Ball | Joint::Free => 0.0,
            };
            // one entry a coordinate (rung AC.4): a body of n coordinates n times, its columns
            // contiguous from its `dof`; a body of one once, as before
            if dof.is_some() {
                for _ in 0..joint.n() {
                    dofs.push(i);
                }
            }
            bodies.push(Body {
                name: b.name.clone(),
                i,
                kind: b.kind,
                frame,
                q0: b.quaternion,
                mass,
                com,
                inertia,
                gmass,
                material: b.material.clone(),
                mesh: sc.mesh_path(b),
            });
        }
        let bi: HashMap<&str, usize> = bodies.iter().map(|b| (b.name.as_str(), b.i)).collect();
        // a name that is not a body's (the reader refuses each first, at its own field; a model
        // built otherwise is refused here, the scene's bodies offered)
        let body = |name: &str| -> Result<usize, Error> {
            bi.get(name).copied().ok_or_else(|| {
                crate::refuse(
                    Path::root().key("bodies"),
                    format!("no body named {name:?}"),
                    "the name of a body of the scene",
                    format!(
                        "name one of the scene's bodies: {}",
                        crate::at::names(sc.bodies.iter().map(|b| b.name.as_str()))
                    ),
                )
            })
        };
        // serial joints (rung M.4b): each body's parent, the world when it names none
        let parent: Vec<Option<usize>> = sc
            .bodies
            .iter()
            .map(|b| b.parent.as_deref().map(&body).transpose())
            .collect::<Result<_, _>>()?;
        let tree =
            Tree::new(bodies.iter().map(|b| b.frame.clone()).collect(), parent).map_err(|e| {
                crate::refuse(
                    Path::root().key("bodies"),
                    format!("bodies' parents: {e}"),
                    "parents that make a tree: each a body of the scene, no chain a cycle",
                    "give each body's `parent` a body of the scene, and break any cycle (one \
                     body of it on the world)",
                )
            })?;
        // A screw in a chain (rung X.3, X.0's question c): its thread's normal force reads the
        // forces on the screw alone, which a parent's motion or a child's inertia would carry
        // past it (as a slide's mu in a chain is refused below), and the trajectory's turn reads
        // its own coordinate.  Refused by name, the body on or under it named.
        if let Some(b) = bodies
            .iter()
            .find(|b| b.turn().is_some() && tree.in_chain(b.i))
        {
            let on = if tree.parent(b.i).is_some() {
                format!(
                    "it has the parent {}",
                    sc.bodies[b.i].parent.as_deref().unwrap_or("")
                )
            } else {
                let child = (0..bodies.len())
                    .find(|&c| tree.parent(c) == Some(b.i))
                    .map_or("", |c| bodies[c].name.as_str());
                format!("{child} has it for its parent")
            };
            return Err(crate::refuse(
                crate::at::body(b.i, &b.name).key("parent"),
                on,
                "a screw on the world, in no chain (a screw in a chain, bodies[].parent on it or \
                 under it, is not in this engine)",
                "remove the screw's `parent` and every `parent` that names it: the screw turns \
                 in a fixed nut",
            ));
        }
        let nq = dofs.len();
        // a body of one coordinate's generalized mass as before; a joint of more than one
        // coordinate's own inertia about each of its coordinates (rung AC.4, `own_masses`)
        let own: Vec<Vec<f64>> = bodies.iter().map(own_masses).collect();
        let m: Vec<f64> = dofs
            .iter()
            .enumerate()
            .map(|(i, &b)| {
                let bd = &bodies[b];
                if bd.frame.joint.n() > 1 {
                    own[b][i - bd.frame.coords.start]
                } else {
                    bd.gmass
                }
            })
            .collect();
        // drives
        let mut pres: Vec<Option<Prescribed>> = vec![None; nq];
        let mut pres_end: Vec<Option<f64>> = vec![None; nq];
        let mut motor: Vec<Option<Motor>> = vec![None; nq];
        // the bodies a drive may name: one with a joint (rung AK.10's adjustments offer them)
        let jointed = || {
            crate::at::names(
                bodies
                    .iter()
                    .filter(|b| b.dof().is_some())
                    .map(|b| b.name.as_str()),
            )
        };
        let hinges = || {
            crate::at::names(
                bodies
                    .iter()
                    .filter(|b| matches!(b.kind, Kind::Hinge | Kind::Driven | Kind::Screw))
                    .map(|b| b.name.as_str()),
            )
        };
        for (di, d) in sc.drives.iter().enumerate() {
            let at = crate::at::drive(di, &d.body);
            let b = &bodies[body(&d.body)?];
            let Some(i) = b.dof() else {
                return Err(crate::refuse(
                    at.key("body"),
                    format!(
                        "{:?}, a {} body: the body has no joint",
                        d.body,
                        b.kind.name()
                    ),
                    "a body with a joint to drive",
                    format!(
                        "set `body` to a body with a joint: {}, or give {} a joint (`kind`)",
                        jointed(),
                        d.body
                    ),
                ));
            };
            // the coordinate a drive's `on` names (rung AC.4: a cylindrical's `turn` or `travel`,
            // a universal's `a` or `b`; the reader has checked the name against the kind's), its
            // offset from the body's first; no `on` drives the body's one coordinate
            let i = match &d.on {
                Some(on) => {
                    let names = b.frame.joint.coord_names();
                    i + names.iter().position(|n| n == on).ok_or_else(|| {
                        crate::refuse(
                            at.key("on"),
                            format!("{on:?}, a coordinate {} does not have", d.body),
                            format!("one of the body's coordinates ({})", names.join(", ")),
                            format!("set `on` to one of {}", names.join(", ")),
                        )
                    })?
                }
                None => i,
            };
            match d.kind {
                DriveKind::Angle => {
                    // the table as arrays once (rung T.1: scene.piecewise converted the list on every
                    // call); np.interp is the same linear interpolation, clamped at the ends
                    let tab = d.angle.as_ref().ok_or_else(|| {
                        crate::refuse(
                            at.key("angle"),
                            "nothing (the field is missing): no angle table",
                            "an angle drive's table [[t, q], ...]",
                            "add the field `angle`: rows [t (s), q (rad or m)]",
                        )
                    })?;
                    let last = tab.last().ok_or_else(|| {
                        crate::refuse(
                            at.key("angle"),
                            "[]: an empty angle table",
                            "an angle drive's table of at least one row [t, q]",
                            "give `angle` at least one row [t (s), q (rad or m)]",
                        )
                    })?;
                    pres_end[i] = Some(last[0]);
                    pres[i] = Some(Prescribed::Table {
                        t: tab.iter().map(|r| r[0]).collect(),
                        q: tab.iter().map(|r| r[1]).collect(),
                    });
                }
                DriveKind::Velocity => {
                    let v = d.velocity.ok_or_else(|| {
                        crate::refuse(
                            at.key("velocity"),
                            "nothing (the field is missing): no velocity",
                            "a velocity drive's rate (rad/s on a hinge, m/s on a slide)",
                            "add the field `velocity` (rad/s or m/s)",
                        )
                    })?;
                    pres[i] = Some(Prescribed::Velocity(v));
                }
                DriveKind::Motor => {
                    // a screw counts as a hinge for the motor's line (the owner's ruling 4 (a) of
                    // 2026-11-30, rung X.3): its torque turns the screw, its speed the rate of turn.
                    // On a joint of more than one coordinate (rung AC.5) refused by name, the
                    // coordinate named: its torque would be a turn's on a coordinate whose
                    // current, duty and outputs read a body's one turn (`Solver::motor_torque`
                    // and the trajectory's `motor_torque` are a body's)
                    if b.frame.joint.n() > 1 {
                        return Err(crate::refuse(
                            at.key("type"),
                            format!(
                                "it on {:?} of {}, a {} joint (a joint of more than one \
                                 coordinate takes an angle or a velocity drive on a coordinate)",
                                d.on.as_deref().unwrap_or(""),
                                d.body,
                                b.kind.name()
                            ),
                            "a motor on a hinge, a driven hinge or a screw",
                            match hinges().as_str() {
                                "none" => format!(
                                    "drive {}'s coordinate with an `angle` or a `velocity`",
                                    d.body
                                ),
                                h => format!(
                                    "drive {}'s coordinate with an `angle` or a `velocity`, or \
                                     put the motor on one of: {h}",
                                    d.body
                                ),
                            },
                        ));
                    }
                    if !matches!(b.kind, Kind::Hinge | Kind::Driven | Kind::Screw) {
                        return Err(crate::refuse(
                            at.key("body"),
                            format!("{:?}, a {} body", d.body, b.kind.name()),
                            format!("motor on {}: a hinge, a driven hinge or a screw", d.body),
                            match hinges().as_str() {
                                "none" => format!(
                                    "drive {} by an `angle` or a `velocity`: the scene has no \
                                     hinge for a motor",
                                    d.body
                                ),
                                h => format!(
                                    "set `body` to one of: {h}, or drive {} by an `angle` or a \
                                     `velocity`",
                                    d.body
                                ),
                            },
                        ));
                    }
                    // float(d.stall_torque), float(d.noload_speed) in _q_ext: Python stops there
                    // at the lay's evaluation on a missing one; refused here, before any step
                    let (Some(stall), Some(w0)) = (d.stall_torque, d.noload_speed) else {
                        let key = if d.stall_torque.is_none() {
                            "stall_torque"
                        } else {
                            "noload_speed"
                        };
                        return Err(crate::refuse(
                            at.key(key),
                            format!("nothing (the field is missing) on the motor on {}", d.body),
                            "a motor's stall_torque (N m) and noload_speed (rad/s)",
                            format!("add the field `{key}`"),
                        ));
                    };
                    if w0 == 0.0 {
                        return Err(crate::refuse(
                            at.key("noload_speed"),
                            format!("0 on the motor on {}", d.body),
                            "a noload_speed other than 0",
                            "set `noload_speed` to the motor's speed with no load (rad/s), \
                             not 0",
                        ));
                    }
                    motor[i] = Some(Motor {
                        stall,
                        w0,
                        duty: d.duty.as_ref().map(|tab| {
                            (
                                tab.iter().map(|r| r[0]).collect(),
                                tab.iter().map(|r| r[1]).collect(),
                            )
                        }),
                        torque_limit: d.torque_limit,
                        current: d.current.clone(),
                        stall_window: d.stall_window,
                        stall_fraction: d.stall_fraction,
                    });
                }
            }
        }
        // each coordinate (rung AC.4: `i` is a body of one coordinate's `dof`, as it was read
        // before, and each of a joint of more than one's; `m[i]` its `gmass` or its own scale)
        for (i, &bi_) in dofs.iter().enumerate() {
            let b = &bodies[bi_];
            if b.kind == Kind::Driven && pres[i].is_none() && motor[i].is_none() {
                return Err(crate::refuse(
                    crate::at::body(b.i, &b.name).key("kind"),
                    "\"driven\", driven without a drive (an angle table, a velocity or a motor)",
                    "a driven body with a drive",
                    format!(
                        "add a `drives[]` entry with `body` {:?}, or set `kind` to \"hinge\"",
                        b.name
                    ),
                ));
            }
            if m[i] <= 0.0 && pres[i].is_none() {
                return Err(crate::refuse(
                    crate::at::body(b.i, &b.name).key("mass"),
                    format!(
                        "mass {} kg, {} about its coordinate: moves on its joint with no mass (or \
                         inertia about the axis)",
                        b.mass, m[i]
                    ),
                    "a mass (and an inertia about its axis if it turns) on a body that moves",
                    "give the body its `mass` (kg) and, if it turns, its `inertia` about its \
                     axis, or drive its joint",
                ));
            }
        }
        // joints: slide friction, a joint's drag, a hinge's thrust friction, the no-back, the duty
        // cap by angle
        let mut fric = Vec::new();
        let mut noback: Vec<Option<i8>> = vec![None; nq];
        let mut duty_cap: Vec<Option<DutyCap>> = vec![None; nq];
        // a ball's damping on its turn (rung AC.4, the owner's ruling 1 of 2026-12-07): the
        // reader reads `tendons.joints[].damping` on a ball alone
        let mut turn_damping = Vec::new();
        for (ji, j) in td.joints.iter().enumerate() {
            let b = &bodies[body(&j.body)?];
            let at = crate::at::tendons("joints", ji, &j.body);
            // a joint of more than one coordinate's friction (rung AC.6, goal-v1.19.0's
            // friction on these joints; AC.4 refused it by name until the step had it): a row on
            // each coordinate it bears on, its normal force the joint's reaction (`multi_fric`)
            if b.frame.joint.n() > 1 {
                let named = j.parent.as_deref().map(&body).transpose()?;
                fric.extend(multi_fric(ji, j, b, tree.parent(b.i), named, &bodies)?);
                if let Some(c) = j.damping {
                    // the reader refuses it on any kind but a ball, whose turn it damps; a
                    // model built some other way is refused here rather than run undamped or
                    // damped against the world (a free body's turn; AC.4's verifier's minor note
                    // 9, rung AC.5)
                    match (b.frame.joint, b.frame.turn_coords()) {
                        (Joint::Ball, Some(turn)) => turn_damping.push((turn.start, c)),
                        _ => return Err(not_a_balls_damping(ji, b, c)),
                    }
                }
                continue;
            }
            // a body of one coordinate's damping: the reader refuses it, and so does the model
            // rather than drop it (AC.4's verifier's minor note 9, rung AC.5)
            if let Some(c) = j.damping {
                return Err(not_a_balls_damping(ji, b, c));
            }
            let has_motor = b.dof().is_some_and(|i| motor[i].is_some());
            // A joint in a chain (rung M.4b): its coordinate is already its motion over its
            // parent, so its friction row is its own rate, and the joint's other body is its
            // parent.  Its `mu` was refused until rung AA.4 (1.17.0), the reaction of a joint in
            // a chain carrying the bodies beyond it and their inertia, which `Fric`'s normal
            // force of before (the forces on the body alone) does not hold; since AA.4 the row's
            // normal force is the joint's reaction of the last accepted step (`Fric::reacts`,
            // the owner's ruling 2 (a)).  A constant drag is the same in a chain.
            let in_chain = tree.in_chain(b.i);
            if let Some(p) = tree.parent(b.i) {
                let named = j.parent.as_deref().map(&body).transpose()?;
                if named.is_some_and(|n| n != p) {
                    return Err(crate::refuse(
                        at.key("parent"),
                        format!("{:?}", j.parent.as_deref().unwrap_or("")),
                        format!(
                            "joint on {}: its parent is its body's, {} (bodies[].parent)",
                            b.name, bodies[p].name
                        ),
                        format!("set `parent` to {:?}, or remove it", bodies[p].name),
                    ));
                }
            }
            // a no-back and a duty cap read the coordinate as a hinge's angle (a cap's table is
            // in radians): on a screw, whose coordinate is its travel, refused by name (rung X.3)
            if b.turn().is_some() && (j.noback.is_some() || j.duty_cap.is_some()) {
                let key = if j.noback.is_some() {
                    "noback"
                } else {
                    "duty_cap"
                };
                return Err(crate::refuse(
                    at.key(key),
                    format!("{key} on {}, a screw", b.name),
                    format!(
                        "{key} on {}: a motor-driven hinge's; a screw's coordinate is its travel, \
                         not an angle",
                        b.name
                    ),
                    format!("remove `{key}`: a screw's travel takes none"),
                ));
            }
            if let Some(nb) = j.noback {
                if !has_motor {
                    return Err(crate::refuse(
                        at.key("noback"),
                        format!("a noback on {}, which no motor drives", b.name),
                        format!("noback on {}: a motor-driven hinge", b.name),
                        format!(
                            "add a motor drive on {} (`drives[]` of type \"motor\"), or remove \
                             `noback`",
                            b.name
                        ),
                    ));
                }
                noback[b.dof().unwrap_or(0)] = Some(match nb {
                    NoBack::Both => 0,
                    NoBack::OneWay(w) => w,
                });
            }
            if let Some(tab) = &j.duty_cap {
                if !has_motor {
                    return Err(crate::refuse(
                        at.key("duty_cap"),
                        format!("a duty_cap on {}, which no motor drives", b.name),
                        format!("duty_cap on {}: a motor-driven joint", b.name),
                        format!(
                            "add a motor drive on {} (`drives[]` of type \"motor\"), or remove \
                             `duty_cap`",
                            b.name
                        ),
                    ));
                }
                // the table's shape (rows of 3, angles increasing, caps >= 0) is checked at load
                duty_cap[b.dof().unwrap_or(0)] = Some(DutyCap {
                    a: tab.iter().map(|r| r[0]).collect(),
                    out: tab.iter().map(|r| r[1]).collect(),
                    inw: tab.iter().map(|r| r[2]).collect(),
                });
            }
            let drag = j.drag;
            if drag < 0.0 {
                return Err(crate::refuse(
                    at.key("drag"),
                    format!("{drag}"),
                    format!("drag on {}: >= 0", b.name),
                    "set `drag` to 0 or more (N, or N m on a hinge)",
                ));
            }
            if !j.friction || b.dof().is_none() {
                continue;
            }
            if let Some(k) = b.turn() {
                if let Some(f) = thread_fric(ji, sc, b, j, k, &body, &bodies)? {
                    fric.push(f);
                }
                continue;
            }
            if b.is_slide() {
                // A slide's joint with no `parent` slides on the world (rung M.6, walk 4's
                // finding 1): its `mu` (given; the friction table has no other material to read)
                // acts against the world, the reaction going there, with a `drag` or without.
                // Before, such a joint with no drag was skipped and its `mu` dropped, while one
                // with any drag (1e-9) had the same `mu` in full.
                //
                // In a chain the coordinate is relative already: no parent column (rung M.4b)
                let p = match &j.parent {
                    Some(_) if tree.parent(b.i).is_some() => None,
                    Some(n) => Some(body(n)?),
                    None => None,
                };
                // A body on the world sliding on a body in a chain (rung M.5, M.4b's verifier's
                // fault 2): the friction row's relative rate is the two bodies' own coordinates
                // along the axis, and a chained body's own coordinate is its motion over its
                // parent, not its motion in the world (its parent's turn moves it too), so the
                // row would read a wrong slip (the joint's reaction, which a chained joint's mu
                // reads since rung AA.4, is its own parent's on it, not this body's).  Refused by
                // name, a drag as well as a mu: both read that rate.
                if let Some(pi) = p.filter(|&pi| tree.parent(pi).is_some()) {
                    return Err(crate::refuse(
                        at.key("parent"),
                        format!(
                            "slide friction on {}: it slides on {}, a body in a chain \
                             (bodies[].parent)",
                            b.name, bodies[pi].name
                        ),
                        "a parent for friction that is not in a chain: friction against a \
                         chained body is not in this engine",
                        format!(
                            "make {} the slide's own bodies[].parent (a slide in its chain), or \
                             name a fixed body or a slide on the world in `parent`",
                            bodies[pi].name
                        ),
                    ));
                }
                // A body on the world naming a hinge on the world (or a driven one) as the body it
                // slides on (rung S.3, 1.3.0's item 5; D.3's oddity 5): the joint took the
                // hinge's material and nothing else, its friction reading the slide's own rate and
                // no reaction reaching the hinge.  Refused by name rather than given the hinge's
                // part: a slide whose axis is fixed in the world cannot ride on a turning body (the
                // contact would leave the hinge's surface as it turns), so the relative rate and
                // the reaction's moment about the hinge describe no mechanism the scene can hold;
                // a slide carried by the hinge is a body with that hinge as its bodies[].parent
                // (rung M.4b), whose joint takes a drag.
                if let Some(pi) =
                    p.filter(|&pi| bodies[pi].dof().is_some() && !bodies[pi].is_slide())
                {
                    // a screw is named as one (rung X.4, X.3's verifier's note 4: the filter
                    // catches a screw too, which the words called a hinge); a hinge's words as
                    // they were
                    let kind = if bodies[pi].turn().is_some() {
                        "a screw"
                    } else {
                        "a hinge"
                    };
                    return Err(crate::refuse(
                        at.key("parent"),
                        format!(
                            "slide friction on {}: its entry names the parent {}, {kind} on the \
                             world that does not carry {}",
                            b.name, bodies[pi].name, b.name
                        ),
                        "the body the slide slides on for its friction (a fixed body, a slide on \
                         the world, or its own bodies[].parent)",
                        format!(
                            "set `parent` to the body {} slides on, or make {} its \
                             bodies[].parent (a slide the {} carries)",
                            b.name,
                            bodies[pi].name,
                            &kind[2..]
                        ),
                    ));
                }
                let mu = match (j.mu, p, &j.parent) {
                    (Some(mu), _, _) => mu,
                    (None, Some(p), _) => sc.mu(&b.material, &bodies[p].material),
                    // a joint in a chain naming its parent: the table's mu, refused below
                    (None, None, Some(n)) => sc.mu(&b.material, &bodies[body(n)?].material),
                    (None, None, None) => 0.0,
                };
                if mu > 0.0 || drag > 0.0 {
                    fric.push(Fric {
                        body: b.i,
                        parent: p,
                        mu,
                        drag,
                        radius: 0.0,
                        thread: None,
                        pin_radius: 0.0,
                        // a chained slide's mu reads its joint's reaction across its axis (rung
                        // AA.4); a slide on the world's as before, the step's own force on it
                        reacts: in_chain && mu > 0.0,
                        coord: None,
                    });
                }
            } else {
                // a hinge: its drag (a constant torque, N m) and a thrust bearing's friction - mu x
                // `radius` x the reaction along its axis (rung 5.2: mk2's drum on its PTFE washer)
                let mu = j.mu.unwrap_or(0.0);
                let rad = j.radius;
                // a hinge's mu acts at a radius: its thrust bearing's (`radius`) or, since rung
                // AA.2, its pin's (`pin_radius`, else the `pin`'s `radius`); with neither it is
                // refused, the words naming both (they begin as before rung AA.2)
                let pin_radius = j.friction_pin_radius();
                if mu > 0.0 && !(rad > 0.0) && pin_radius.is_none() {
                    return Err(crate::refuse(
                        at.key("mu"),
                        format!(
                            "mu {mu} and neither (hinge friction on {}: mu with a radius > 0 (the \
                             thrust bearing's) or a pin radius)",
                            b.name
                        ),
                        "a hinge's mu beside a radius it acts at, its thrust bearing's `radius` \
                         > 0 or a pin radius (`pin_radius`, or the `pin`'s `radius`)",
                        "add a thrust bearing's `radius` or a `pin_radius` (m), or remove `mu`",
                    ));
                }
                // A hinge in a chain with a mu, or one on the world with a mu and a pin radius
                // (the owner's ruling 6 (a): it gets the radial term, mu pin_radius |R_perp|),
                // reads the joint's reaction of the last accepted step (rung AA.4; refused by name
                // until then): its bound drag + mu pin_radius |R_perp| + mu radius |R . a|.  A
                // hinge on the world without a pin radius keeps its thrust bearing's pull
                // (`THRUST_LAG`), as before.
                let reacts = mu > 0.0 && (in_chain || pin_radius.is_some());
                if let (Some(named), None) = (&j.parent, tree.parent(b.i)) {
                    // the words say what is wrong: the entry names a parent the hinge does not
                    // have (1.2.1, D.3's oddity 4, reworded in D.4)
                    return Err(crate::refuse(
                        at.key("parent"),
                        format!(
                            "hinge friction on {}: its entry names the parent {named}, but the \
                             hinge is on the world (no bodies[].parent)",
                            b.name
                        ),
                        "only the hinge's own bodies[].parent, or no parent",
                        "remove `parent`: the hinge turns against the world",
                    ));
                }
                if mu > 0.0 || drag > 0.0 {
                    fric.push(Fric {
                        body: b.i,
                        parent: None,
                        mu,
                        drag,
                        radius: rad,
                        thread: None,
                        pin_radius: if reacts {
                            pin_radius.unwrap_or(0.0)
                        } else {
                            0.0
                        },
                        reacts,
                        coord: None,
                    });
                }
            }
        }
        // stops: two face guides
        let mut stops = Vec::new();
        for (si, s) in sc.scenario.stops.iter().enumerate() {
            let at = crate::at::scenario("stops", si, None);
            let (ba, bb) = (body(&s.body_a)?, body(&s.body_b)?);
            let face = |bi_: usize, name: &str, side: &str| {
                let b = &sc.bodies[bi_];
                b.guides
                    .iter()
                    .find(|g| g.name.as_deref() == Some(name) && g.is_face())
                    .ok_or_else(|| {
                        crate::refuse(
                            at.key(side),
                            format!("stop: body {} has no face guide named {name:?}", b.name),
                            format!("the name of a face guide of body {}", b.name),
                            format!(
                                "set `{side}` to one of body {}'s face guides: {}",
                                b.name,
                                crate::at::names(
                                    b.guides
                                        .iter()
                                        .filter(|g| g.is_face())
                                        .filter_map(|g| g.name.as_deref())
                                )
                            ),
                        )
                    })
            };
            let (fa, fb) = (
                face(ba, &s.face_a, "face_a")?,
                face(bb, &s.face_b, "face_b")?,
            );
            let na = unit_or(
                fa.face_normal().unwrap_or([0.0; 3]),
                &crate::at::guide(sc, ba, &s.face_a).key("normal"),
            )?;
            let nb = unit_or(
                fb.face_normal().unwrap_or([0.0; 3]),
                &crate::at::guide(sc, bb, &s.face_b).key("normal"),
            )?;
            if dot(
                matvec(&bodies[ba].frame.r0, na),
                matvec(&bodies[bb].frame.r0, nb),
            ) > involve_geom::consts::STOP_OPPOSED
            {
                return Err(crate::scene(&stop_not_opposed(sc, si)));
            }
            stops.push(Stop {
                a: ba,
                b: bb,
                pa: fa.point,
                na,
                pb: fb.point,
                name: format!("{}.{}|{}.{}", s.body_a, s.face_a, s.body_b, s.face_b),
            });
        }
        // contacts (rung Y.3): two declared patches, each compiled in its body's frame
        let contacts = (0..sc.scenario.contacts.len())
            .map(|i| contact_of(sc, i, &bi))
            .collect::<Result<Vec<_>, Error>>()?;
        for (i, c) in contacts.iter().enumerate() {
            pin_stays_parallel(i, c, &bodies, &tree)?;
        }
        // loads
        let mut loads = Vec::new();
        for ld in &sc.scenario.loads {
            let b = body(&ld.body)?;
            loads.push(LoadTable {
                body: b,
                point: ld.point.unwrap_or(bodies[b].com),
                t: ld.force.iter().map(|r| r[0]).collect(),
                f: std::array::from_fn(|k| ld.force.iter().map(|r| r[k + 1]).collect()),
            });
        }
        // cables
        let mut cables = Vec::with_capacity(td.cables.len());
        let mut ns = 0;
        let mut runners = Vec::new();
        let mut rz0 = Vec::new();
        for (ci, c) in td.cables.iter().enumerate() {
            let mut nodes = Vec::with_capacity(c.nodes.len());
            let mut types = Vec::with_capacity(c.nodes.len());
            let mut mu = Vec::with_capacity(c.nodes.len());
            for (k, n) in c.nodes.iter().enumerate() {
                let b = body(&n.body)?;
                let at = crate::at::tendons("cables", ci, &c.name)
                    .key("nodes")
                    .item(k, Some(&n.body));
                let unit_n = |v: V3| unit_or(v, &at.key("normal"));
                // a wrap's or a drum's circle (its axis and radius, the reader's bounds held)
                // a wrap's or a drum's circle refused (the reader holds its radius): its `ref`
                // along its axis, or its axis zero, each at its own field
                let circle = |axis: V3, reference: Option<V3>| {
                    let at = &at;
                    move |e: involve_geom::GeomError| match reference {
                        Some(r) if unit(axis).is_some() => crate::refuse(
                            at.key("ref"),
                            format!("{r:?} along the axis {axis:?}: {e} across it"),
                            "a ref across the node's axis (where its angles start)",
                            "set `ref` to a direction not along `axis`, or remove it (the body's \
                             x made perpendicular to the axis)",
                        ),
                        _ => crate::refuse(
                            at.key("axis"),
                            format!("{axis:?}: {e}"),
                            "a direction, not zero",
                            "set `axis` to the wrap's or the drum's axis, a direction of length \
                             above zero",
                        ),
                    }
                };
                let geom = match &n.kind {
                    NodeKind::End { normal } => NodeGeom::End {
                        p: n.point,
                        normal: normal.map(unit_n).transpose()?,
                    },
                    NodeKind::Via { normal, turns } => NodeGeom::Via {
                        p: n.point,
                        normal: normal.map(unit_n).transpose()?,
                        turns: *turns,
                    },
                    NodeKind::Wrap {
                        axis,
                        reference,
                        radius,
                        turns,
                    } => NodeGeom::Wrap {
                        circle: Circle::new(n.point, *axis, *reference, *radius)
                            .map_err(circle(*axis, *reference))?,
                        turns: *turns,
                    },
                    NodeKind::Drum {
                        axis,
                        reference,
                        radius,
                        pitch,
                        anchor,
                        z,
                        wound,
                    } => NodeGeom::Drum {
                        circle: Circle::new(n.point, *axis, *reference, *radius)
                            .map_err(circle(*axis, *reference))?,
                        winding: route::winding(*radius, *pitch, *anchor, *z, *wound),
                    },
                };
                let material = n
                    .material
                    .clone()
                    .unwrap_or_else(|| bodies[b].material.clone());
                mu.push(match n.kind {
                    NodeKind::Via { .. } | NodeKind::Wrap { .. } => sc.mu(&c.material, &material),
                    _ => 0.0,
                });
                types.push(n.type_name());
                nodes.push(RouteNode { body: b, geom });
            }
            // a closed cord (rung AB.3): n segments, the last from node n - 1 back to node 0, and
            // n unknowns, one a node; an open one's K = n - 1 and K - 1 as before
            let k = if c.closed {
                nodes.len()
            } else {
                nodes.len() - 1
            };
            let inner = if c.closed { k } else { k - 1 };
            // a twisted segment's or a sleeve's turn is read from the hinges on its ends' chains
            // (`involve_geom::twist::shares`, a hinge's by construction): on or under a joint of
            // more than one coordinate it would leave that joint's turn out, so it is refused by
            // name (rung AC.4)
            let twisted_or_sleeve = c.nodes.iter().any(|n| n.runner.is_some())
                || c.nodes.first().is_some_and(|n| n.twist.is_some());
            if twisted_or_sleeve
                && let Some(mb) = nodes
                    .iter()
                    .flat_map(|n| tree.chain(n.body).iter().copied())
                    .find(|&a| bodies[a].frame.joint.n() > 1)
            {
                return Err(crate::refuse(
                    crate::at::tendons("cables", ci, &c.name).key("nodes"),
                    format!(
                        "it on or under {}, a {} joint (its turn is not a hinge's)",
                        bodies[mb].name,
                        bodies[mb].kind.name()
                    ),
                    "a twisted segment or a sleeve on bodies of one coordinate",
                    format!(
                        "tie the twisted segment or the sleeve to bodies on hinges, slides or \
                         fixed, none on or under {}",
                        bodies[mb].name
                    ),
                ));
            }
            // a route with a runner is a sleeve (rung K.3): its segments are the sleeve's, and
            // 1.9.0's one twisted segment is a route of two ends
            let sleeve = if c.nodes.iter().any(|n| n.runner.is_some()) {
                Some(sleeve_of(
                    ci,
                    c,
                    &nodes,
                    &bodies,
                    &tree,
                    sc,
                    &mut runners,
                    &mut rz0,
                )?)
            } else {
                None
            };
            let twist = match &sleeve {
                Some(_) => None,
                None => c.nodes[0]
                    .twist
                    .as_ref()
                    .map(|tw| twisted(ci, c, tw, &nodes, &bodies, &tree))
                    .transpose()?,
            };
            let still = |n: &RouteNode| bodies[n.body].dof().is_none() && !tree.in_chain(n.body);
            let fixed_span = (0..k)
                .map(|j| still(&nodes[j]) && still(&nodes[(j + 1) % nodes.len()]))
                .collect();
            cables.push(Cable {
                name: c.name.clone(),
                nodes,
                types,
                mu,
                teeth: c.nodes.iter().map(|n| n.teeth).collect(),
                k,
                closed: c.closed,
                ea: c.ea,
                beta: c.damping,
                r: c.diameter / 2.0,
                break_load: c.break_load,
                sf: c.safety_factor,
                pre: c.pretension.clone(),
                slack: c.slack,
                sidx: (ns..ns + inner).collect(),
                eps_w: Vec::new(),
                stot: None,
                s_lay: Vec::new(),
                eps0: Vec::new(),
                fixed_span,
                twist,
                sleeve,
            });
            ns += inner;
        }
        // the springs (rung E.2): each end's body by index, the world's end its point as written
        // a spring's or a force law's end on a body the scene does not have (the reader refuses
        // each first; a model built otherwise is refused here, at the end's field)
        let end_of = |at: Path, n: &str, side: &str| {
            bi.get(n).copied().ok_or_else(|| {
                crate::refuse(
                    at.key(side),
                    format!("no body {n}"),
                    "the name of a body of the scene",
                    format!(
                        "set `{side}` to one of the scene's bodies: {}",
                        crate::at::names(sc.bodies.iter().map(|b| b.name.as_str()))
                    ),
                )
            })
        };
        // point spring p's place in the scene's `springs`, which holds the joint springs too
        // (each knows its index): the p-th place no joint spring takes, the scene crate's
        // own count (AK.10's verifier's note 2: one fact, one place)
        let spring_at =
            |p: usize, name: &str| crate::at::tendons("springs", td.spring_index(p), name);
        let springs = td
            .springs
            .iter()
            .enumerate()
            .map(|(p, sp)| {
                Ok(Spring {
                    name: sp.name.clone(),
                    at: spring_at(p, &sp.name).to_string(),
                    a: end_of(spring_at(p, &sp.name), &sp.body_a, "body_a")?,
                    pa: sp.point_a,
                    b: sp
                        .body_b
                        .as_deref()
                        .map(|n| end_of(spring_at(p, &sp.name), n, "body_b"))
                        .transpose()?,
                    pb: sp.point_b,
                    k: sp.stiffness,
                    c: sp.damping,
                    lay: sp.lay,
                    l0: 0.0,
                    travel: (sp.min_length, sp.max_length),
                })
            })
            .collect::<Result<Vec<_>, Error>>()?;
        // the force laws (rung AD.3): each end's body by index, as a spring's (the reader holds
        // the bodies to the scene's: AD.2); the bumper's free length set at the lay (rung AD.4)
        let forces = td
            .forces
            .iter()
            .enumerate()
            .map(|(fi, f)| {
                let at = || crate::at::tendons("forces", fi, &f.name);
                Ok(PairForce {
                    name: f.name.clone(),
                    at: at().to_string(),
                    a: end_of(at(), &f.body_a, "body_a")?,
                    pa: f.point_a,
                    b: f.body_b
                        .as_deref()
                        .map(|n| end_of(at(), n, "body_b"))
                        .transpose()?,
                    pb: f.point_b,
                    law: match &f.law {
                        ForceLaw::Magnet(m) => PairLaw::Magnet(Magnet::of(m)),
                        ForceLaw::Damper { damping } => PairLaw::Damper { c: *damping },
                        ForceLaw::Bumper {
                            stiffness,
                            damping,
                            lay,
                        } => PairLaw::Bumper {
                            k: *stiffness,
                            c: *damping,
                            lay: *lay,
                            l0: 0.0,
                        },
                    },
                })
            })
            .collect::<Result<Vec<_>, Error>>()?;
        let joint_springs = joint_springs(td, &bodies)?;
        let bears = bearings(&td.cables, &cables)?;
        // the pins and slots (rung W.3): compiled and checked at the scene's pose (a spatial loop,
        // a change point at rest, a redundant pin), and a mu on a joint one moves refused
        let loops = crate::loops::build(td, &bodies, &tree)?;
        crate::loops::refuse_looped_mu(&loops, &fric, &bodies, &tree, &td.joints)?;
        let couplings = couplings(td, &bodies)?;
        let laws = laws(sc, &bodies)?;
        let lossy = (0..couplings.len())
            .filter(|&k| couplings[k].loss > 0.0)
            .collect();
        // each body's joint's pin (rung AA.3): a `pin_radius` or a `pin` on its entry
        let mut pinned = vec![false; bodies.len()];
        for j in &td.joints {
            if j.pin_radius.is_some() || j.pin.is_some() {
                pinned[body(&j.body)?] = true;
            }
        }
        let mut md = Model {
            bears,
            springs,
            forces,
            joint_springs,
            loops,
            couplings,
            laws,
            lossy,
            coupled: dofs.iter().map(|&b| tree.in_chain(b)).collect(),
            turn_damping,
            tree,
            bodies,
            dofs,
            m,
            g: sc.scenario.gravity,
            pres,
            pres_end,
            motor,
            noback,
            duty_cap,
            fric,
            stops,
            contacts,
            cables,
            ns,
            runners,
            rz0,
            loads,
            h,
            newton_tol,
            newton_max,
            strict: st.strict,
            scene_path: sc.path.as_ref().map(|p| p.to_string_lossy().into_owned()),
            pinned,
        };
        // a joint's mu that reads its reaction where the reaction cannot give it, refused by name
        // (rung AA.4), so `involve check` and the design check refuse it as the run does
        md.refuse_unread_normals(&td.joints)?;
        md.lay_closed()?;
        Ok(md)
    }

    /// Rung AB.3 (1.18.0): each closed cord laid at the scene's pose (q = 0,
    /// as the solver lays an open one), its route
    /// ([`involve_geom::route::closed_cable_geometry`]) judged first and
    /// refused by name where it is not a belt the tendon mode can take:
    ///
    /// - a wrap whose axis is off the first wrap's line by more than
    ///   [`involve_geom::consts::BELT_PARALLEL`] (the owner's ruling 5 (a):
    ///   a belt's pulleys turn about parallel axes, each its own sense), at
    ///   that node's `axis`;
    /// - two spans that cross in the plane normal to that axis
    ///   ([`involve_geom::route::crossing`]; a crossed or twisted belt is
    ///   out of the batch), at the cord's `nodes`;
    /// - a `pretension` given per segment that is not one for each of its n
    ///   segments, at its `pretension` (the reader checks the count against
    ///   the nodes; this is the lay's own guard, as the open lay's).
    ///
    /// The lay is the open cord's arithmetic over its n segments: each
    /// segment's rest length `L0_j = ell_j / (1 + T_j / EA)` at its
    /// pretension, or with a `slack` (not 0) every one `ell_j (1 + slack /
    /// sum ell)`, so the whole is the path's length and the slack; `s_lay`
    /// their running sum from 0, its last entry, `s_lay[n]`, the whole
    /// ([`involve_geom::route::s_nodes_closed`]'s `total`); `eps0 = ell /
    /// L0 - 1`.  A closed route has no drum, so no wound strain and no
    /// `stot`.
    fn lay_closed(&mut self) -> Result<(), Error> {
        if !self.cables.iter().any(|c| c.closed) {
            return Ok(());
        }
        let nq = self.nq();
        let joints = self.tree.at(&vec![0.0; nq]);
        let kin = self.tree.kin(&joints);
        let bodies = &self.bodies;
        for (i, c) in self.cables.iter_mut().enumerate() {
            if !c.closed {
                continue;
            }
            let at = |k: usize| {
                format!(
                    "tendons.cables[{i}]({}).nodes[{k}]({})",
                    c.name, bodies[c.nodes[k].body].name
                )
            };
            let gc = route::closed_cable_geometry(&c.nodes, &kin, &joints.poses, nq, None, None);
            let axis = route::closed_axis(&gc, &c.nodes).map_err(|(k, off)| {
                crate::refuse(
                    format!("{}.axis", at(k)),
                    format!("{off:.3e} rad off at the scene's pose"),
                    format!(
                        "a wrap about an axis parallel to the cord's first wrap's (within {:e} \
                         rad, either sense): a closed cord's pulleys turn in one plane, where \
                         its spans are judged",
                        involve_geom::consts::BELT_PARALLEL
                    ),
                    "write this wrap's `axis` parallel to the first wrap's in the world (its body's \
                     quaternion carries it), either sense",
                )
            })?;
            if let Some((a, b)) = axis.and_then(|ax| route::crossing(&gc, ax)) {
                let n = c.nodes.len();
                let span = |j: usize| {
                    let e = (j + 1) % n;
                    format!(
                        "span {j} (node {j}({}) to node {e}({}))",
                        bodies[c.nodes[j].body].name, bodies[c.nodes[e].body].name
                    )
                };
                return Err(crate::refuse(
                    format!("tendons.cables[{i}]({}).nodes", c.name),
                    format!("{} crossing {}", span(a), span(b)),
                    "a route that does not cross itself: a closed cord's spans are judged at the \
                     scene's pose in the plane normal to its wraps' axis, and a crossed \
                     (twisted) belt is not in the tendon mode",
                    "order the nodes round the belt as it runs, each wrap's sense (its axis's \
                     sign) the side the belt passes it on, so no two spans cross",
                ));
            }
            let k = c.k;
            let t0: Vec<f64> = match &c.pre {
                TendonPretension::Uniform(p) => vec![*p; k],
                TendonPretension::PerSegment(v) => v.clone(),
            };
            if t0.len() != k {
                return Err(crate::refuse(
                    format!("tendons.cables[{i}]({}).pretension", c.name),
                    format!("{}", t0.len()),
                    format!(
                        "one tension for each of a closed cord's {k} segments (one a node, the \
                         last from its last node back to its first)"
                    ),
                    format!("give `pretension` {k} tensions (N), or one for every segment"),
                ));
            }
            let ell = &gc.ell;
            let mut l0: Vec<f64> = ell
                .iter()
                .zip(&t0)
                .map(|(l, t)| l / (1.0 + t / c.ea))
                .collect();
            if c.slack != 0.0 {
                let tot = involve_geom::num::pairwise_sum(ell);
                l0 = ell.iter().map(|l| l * (1.0 + c.slack / tot)).collect();
            }
            let mut sn = Vec::with_capacity(k + 1);
            sn.push(0.0);
            let mut acc = 0.0;
            for l in &l0 {
                acc += l;
                sn.push(acc);
            }
            c.eps_w = Vec::new();
            c.stot = None;
            c.eps0 = ell.iter().zip(&l0).map(|(l, l0)| l / l0 - 1.0).collect();
            c.s_lay = sn;
        }
        Ok(())
    }

    /// The elements whose across-axis part the joints' reactions leave out
    /// on this model (rung AA.3; on the model since rung AA.4, which refuses
    /// a reaction-read friction beside one), each named by its kind and its
    /// name: `coupling:<name>` (the mesh's force), `law:<name>`,
    /// `runner:<cord:k:body:guide>`, `twist:<cord>` (its torque about its
    /// axis) and `friction:<body>|<other>` (a joint's friction against a
    /// body that is not its joint's parent); empty on a model with none.
    /// Each with the bodies it acts between (rung AJ.3, GitHub #16: the
    /// refusal reads them, [`Omit::bodies`]); tendon.npz's
    /// `meta.reaction_omits` is the names, as before.
    #[must_use]
    pub fn reaction_omits(&self) -> Vec<Omit> {
        let md = self;
        // a coordinate's body: the one whose joint's coordinates hold the index
        let of_q = |q: usize| {
            md.bodies
                .iter()
                .filter(|b| {
                    b.dof()
                        .is_some_and(|d| (d..d + b.frame.joint.n()).contains(&q))
                })
                .map(|b| b.i)
                .collect::<Vec<_>>()
        };
        // a cord's every node's body and its sleeve's guide body: its tension reaches each
        let cord = |c: &Cable| {
            let mut v: Vec<usize> = c.nodes.iter().map(|n| n.body).collect();
            v.extend(c.sleeve.as_ref().map(|sl| sl.body));
            v.sort_unstable();
            v.dedup();
            v
        };
        let mut out = Vec::new();
        out.extend(md.couplings.iter().map(|c| Omit {
            name: format!("coupling:{}", c.name),
            bodies: [of_q(c.a), of_q(c.b)].concat(),
        }));
        out.extend(md.laws.iter().map(|l| Omit {
            name: format!("law:{}", l.name),
            bodies: vec![l.bodies.0, l.bodies.1],
        }));
        if !md.runners.is_empty() {
            out.extend(
                self.runner_names()
                    .into_iter()
                    .zip(&md.runners)
                    .map(|(r, rr)| Omit {
                        name: format!("runner:{r}"),
                        bodies: cord(&md.cables[rr.cable]),
                    }),
            );
        }
        out.extend(
            md.cables
                .iter()
                .filter(|c| c.twist.is_some() || c.sleeve.is_some())
                .map(|c| Omit {
                    name: format!("twist:{}", c.name),
                    bodies: cord(c),
                }),
        );
        out.extend(
            md.fric
                .iter()
                .filter(|f| f.parent.is_some() && f.parent != md.tree.parent(f.body))
                .map(|f| Omit {
                    name: format!(
                        "friction:{}|{}",
                        md.bodies[f.body].name,
                        f.parent.map_or("", |p| md.bodies[p].name.as_str())
                    ),
                    bodies: [Some(f.body), f.parent].into_iter().flatten().collect(),
                }),
        );
        out
    }

    /// Each runner's name, `cord:node:body:guide` (rung K.3: the sleeve's
    /// body and guide; on the model since rung AA.4, for
    /// [`Model::reaction_omits`]; [`crate::run::runner_names`]).
    #[must_use]
    pub fn runner_names(&self) -> Vec<String> {
        self.runners
            .iter()
            .map(|rr| {
                let c = &self.cables[rr.cable];
                let (body, guide) = c.sleeve.as_ref().map_or(("", ""), |sl| {
                    (self.bodies[sl.body].name.as_str(), sl.guide.as_str())
                });
                format!("{}:{}:{body}:{guide}", c.name, rr.node)
            })
            .collect()
    }

    /// The friction rows that read their joint's reaction and that the
    /// reaction cannot give a normal force for, refused by name when the model is built
    /// (rung AA.4, 1.17.0: goal-v1.17.0's boundary, "a friction coefficient
    /// on a chained joint whose normal force the recursion cannot give
    /// within the step ... stays refused with its reason"), `joints` the
    /// scene's pose:
    ///
    /// - where an element the reactions leave out
    ///   ([`Model::reaction_omits`]: a coupling's mesh, a law, a runner, a
    ///   twisted cord, a friction against a body not the joint's parent)
    ///   has some of its bodies in the subtree the joint carries (its body
    ///   and every body under it) and some outside it: its part across the
    ///   joint is then in no reaction, so the pin's load would be short of
    ///   it.  An element wholly inside the subtree acts on it as an equal
    ///   and opposite pair, whose sum the reaction does not need, and one
    ///   wholly outside acts on no body the joint carries (rung AJ.3,
    ///   GitHub #16: until then any such element anywhere refused every
    ///   reaction-read mu; the subtree sum is the recursive Newton-Euler
    ///   pass's, `solver/reaction.rs`);
    /// - a hinge whose lagged bound feeds back on itself with a gain at or
    ///   past [`PIN_LAG_GAIN`] ([`Model::pin_lag_gain`]).
    ///
    /// # Errors
    ///
    /// [`Error::Scene`] naming the joint's field and the reason.
    #[expect(
        clippy::neg_cmp_op_on_partial_ord,
        reason = "a negated comparison refuses a NaN gain too"
    )]
    fn refuse_unread_normals(
        &self,
        entries: &[involve_scene::tendons::TendonJoint],
    ) -> Result<(), Error> {
        let md = self;
        // the joint entry's `mu`, as the reader writes its path (rung AK.10)
        let mu_at = |name: &str| {
            let i = entries.iter().position(|j| j.body == name).unwrap_or(0);
            crate::at::tendons("joints", i, name).key("mu")
        };
        // the scene's pose: every coordinate at 0
        let joints = &md.tree.at(&vec![0.0; md.nq()]);
        let omits = self.reaction_omits();
        // the first reacting joint with an element across its subtree's boundary, and those
        // elements (rung AJ.3): `tree.chain(b)` is b and its parents, so b is under the
        // joint's body exactly when the chain holds it
        let across = md.fric.iter().filter(|f| f.reacts).find_map(|f| {
            let inside = |b: usize| md.tree.chain(b).contains(&f.body);
            let names: Vec<&str> = omits
                .iter()
                .filter(|o| {
                    o.bodies.iter().any(|&b| inside(b)) && o.bodies.iter().any(|&b| !inside(b))
                })
                .map(|o| o.name.as_str())
                .collect();
            (!names.is_empty()).then_some((f, names))
        });
        if let Some((first, names)) = across {
            let name = &md.bodies[first.body].name;
            return Err(crate::refuse(
                mu_at(name),
                format!(
                    "{} acting between bodies not through a joint, whose part across the joint \
                     the reaction leaves out (joint friction on {name}: its normal force would be \
                     short of it)",
                    names.join(", ")
                ),
                "a mu that reads its joint's reaction (a joint in a chain, or a hinge at a pin \
                 radius) on a model whose reactions hold every force across a joint",
                format!(
                    "remove `mu` (a `drag` is not read from the reaction), or move {} so that it \
                     acts on bodies all on one side of {name}'s joint",
                    names.join(", ")
                ),
            ));
        }
        for fr in md.fric.iter().filter(|f| f.reacts) {
            let g = self.pin_lag_gain(fr, joints);
            if !(g < PIN_LAG_GAIN) {
                let name = &md.bodies[fr.body].name;
                return Err(crate::refuse(
                    mu_at(name),
                    format!("{g:e} (mu {}, pin_radius {} m)", fr.mu, fr.pin_radius),
                    format!(
                        "a pin's friction whose lag feeds back under {PIN_LAG_GAIN} (mu \
                         pin_radius M d / I_a, the bodies {name} carries turning about its axis)"
                    ),
                    "give its bodies their inertia about the axis, or a smaller pin",
                ));
            }
        }
        Ok(())
    }

    /// The gain with which a reaction-read hinge's lagged bound feeds back
    /// on itself (rung AA.4, [`PIN_LAG_GAIN`]'s): mu `pin_radius` M d /
    /// `I_a` at `joints`, M the mass of the bodies the joint carries (its
    /// body and every one under it), d their centre's distance from the
    /// hinge's axis and `I_a` their inertia about it (each body's own about
    /// its centre, turned into the world, and m r^2); 0 for a slide's row
    /// and for a hinge with no pin radius (a torque about the axis does not
    /// move the thrust along it), infinite for bodies with mass off the
    /// axis and no inertia about it.
    #[must_use]
    pub fn pin_lag_gain(&self, fr: &Fric, joints: &Joints) -> f64 {
        let md = self;
        let b = &md.bodies[fr.body];
        if fr.slides(b) || fr.pin_radius <= 0.0 || fr.mu <= 0.0 {
            return 0.0;
        }
        let kin = md.tree.kin(joints);
        // a row on a joint of more than one coordinate about its own coordinate's spin (rung
        // AC.6: a cylindrical's turn its axis, a universal's each axis, a ball's each of its
        // parent's carried axes, about which its friction torque moves the reaction)
        let a = match fr.coord {
            None => kin.spin(fr.body),
            Some(k) => kin.coord_spin(fr.body, k),
        };
        let a = scale(1.0 / norm(a), a);
        // the axis passes through the joint's point: a hinge's pivot (its pose's origin), and
        // a joint of more than one coordinate's point at q (a ball's centre, a universal's
        // cross, a cylindrical's position on its axis; rung AC.6)
        let o = match fr.coord {
            None => joints.poses[fr.body].p,
            Some(_) => joints.pivot[fr.body],
        };
        let perp = |x: V3| {
            let r = sub(x, o);
            sub(r, scale(dot(r, a), a))
        };
        let carried = |mut k: usize| loop {
            if k == fr.body {
                return true;
            }
            match md.tree.parent(k) {
                Some(p) => k = p,
                None => return false,
            }
        };
        // M d is |sum m r_perp|, the carried bodies' first moment across the axis
        let (mut mr, mut ia) = ([0.0; 3], 0.0);
        for c in md.bodies.iter().filter(|c| carried(c.i)) {
            let pose = &joints.poses[c.i];
            let r = perp(pose.point(c.com));
            let iw = matmul(&matmul(&pose.r, &c.inertia), &transpose(&pose.r));
            mr = add(mr, scale(c.mass, r));
            ia += dot(a, matvec(&iw, a)) + c.mass * dot(r, r);
        }
        let md_ = norm(mr);
        if md_ == 0.0 {
            0.0
        } else if ia > 0.0 {
            fr.mu * fr.pin_radius * md_ / ia
        } else {
            f64::INFINITY
        }
    }

    /// Whether the run computes its joints' reactions and writes them (rung
    /// AA.3, 1.17.0; the owner's ruling 5 (a)): its scene has a body in a
    /// chain or a joint with a pin.  No golden scene has either (AA.0's
    /// derivation, section 2.3), so every golden run steps and writes as
    /// before, none of its bytes moving.
    #[must_use]
    pub fn reacting(&self) -> bool {
        self.tree.has_chains() || self.pinned.contains(&true)
    }

    /// The number of coordinates.
    #[must_use]
    pub fn nq(&self) -> usize {
        self.dofs.len()
    }

    /// The first coordinate of each ball's and free body's turn (rung AC.4): the three
    /// coordinates from it are a rotation vector, stepped by a left product
    /// ([`involve_geom::pose::Rotation::turned`]), never `q + h v`.  Empty for a model without
    /// one, whose step is as before.
    #[must_use]
    pub fn turn_starts(&self) -> Vec<usize> {
        self.bodies
            .iter()
            .filter_map(|b| b.frame.turn_coords().map(|r| r.start))
            .collect()
    }

    /// Whether coordinate i's angle drive has handed it to its motor by
    /// the end t1 of a step (`_released`): a joint with both an `angle`
    /// drive and a `motor` (rung 5.1) follows the angle up to its table's
    /// last time and the motor from then on - a stroke prescribed, then
    /// the motor's own torque (a lock: the motor drives the collars onto
    /// their stops).  A step that ends past the table's end is the motor's.
    #[must_use]
    pub fn released(&self, i: usize, t1: f64) -> bool {
        self.motor[i].is_some() && self.pres_end[i].is_some_and(|te| t1 > te + 1e-12)
    }

    /// (duty, d duty / d `q_i`) of motor i at t and its joint's angle `q_i`
    /// (`_duty_at`): the time table's duty, its magnitude capped by the
    /// joint's `duty_cap` at that angle (rung 5.2: a controller that slows
    /// down by position, as a firmware ramps down by its encoder's count -
    /// the cap for the way the duty drives: its second column when > 0,
    /// its third when < 0; linear between the table's angles, its end
    /// values beyond).
    #[must_use]
    #[expect(
        clippy::many_single_char_names,
        reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
    )]
    pub fn duty_at(&self, i: usize, m: &Motor, t: f64, q: &[f64]) -> (f64, f64) {
        let u = m.duty(t);
        let Some(cap) = &self.duty_cap[i] else {
            return (u, 0.0);
        };
        if u == 0.0 {
            return (u, 0.0);
        }
        let c = if u > 0.0 { &cap.out } else { &cap.inw };
        let x = q[i];
        let cv = crate::interp::interp(x, &cap.a, c);
        if u.abs() <= cv {
            return (u, 0.0);
        }
        // np.searchsorted(a, x) (side 'left'): the first index with a[k] >= x
        let k = cap.a.partition_point(|&ak| ak < x);
        let slope = if k == 0 || k >= cap.a.len() {
            0.0
        } else {
            (c[k] - c[k - 1]) / (cap.a[k] - cap.a[k - 1])
        };
        (cv.copysign(u), slope.copysign(u))
    }

    /// The index of segment j of `cable` in the flat segment arrays
    /// (`TendonSolver.seg_index`).
    #[must_use]
    pub fn seg_index(&self, cable: &str, j: usize) -> Option<usize> {
        let mut n = 0;
        for c in &self.cables {
            if c.name == cable {
                return Some(n + j);
            }
            n += c.k;
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use involve_geom::num::{norm, sub};

    use super::Model;

    /// A sleeve on a fixed core's cylinder guide `sleeve`: twisted from an
    /// end on the core to the tip on a slide, through `middle` (a node's
    /// JSON, or nothing), the first twist given `extra` (rung K.2).
    fn sleeve(middle: &str, extra: &str) -> involve_scene::Scene {
        let text = format!(
            r#"{{"involve_scene": 7, "mesh_deflection": 1e-6,
             "bodies": [{{"name": "Core", "kind": "fixed",
                          "guides": [{{"kind": "cylinder", "name": "sleeve", "axis": [0, 0, 1],
                                       "radius": 0.01, "z0": 0, "z1": 0.5}}]}},
                        {{"name": "Tip", "kind": "slide", "position": [0, 0, 0.4], "axis": [0, 0, 1], "mass": 0.01}}],
             "solver": {{"mode": "tendon"}},
             "tendons": {{"cables": [
               {{"name": "sleeve", "EA": 500, "diameter": 0.0004,
                 "nodes": [{{"type": "end", "body": "Core", "point": [0.01, 0, 0],
                             "twist": {{"radius": 0.01, "axis": [0, 0, 1], "turns": 1{extra}}}}},
                           {middle}
                           {{"type": "end", "body": "Tip", "point": [0.01, 0, 0]}}]}},
               {{"name": "strings", "EA": 2000, "diameter": 0.001,
                 "nodes": [{{"type": "end", "body": "Core", "point": [0, 0, -0.1]}},
                           {{"type": "via", "body": "Core", "point": [0, 0, 0.1]}},
                           {{"type": "end", "body": "Tip", "point": [0, 0, 0]}}]}}]}}}}"#
        );
        let s = involve_scene::Scene::parse(&text, None).unwrap();
        s.validate().unwrap();
        s
    }

    /// Rung K.2, then K.3, then K.4: the scene reads a runner and a
    /// `bears_on`; the model builds a runner (its sleeve, its runner block
    /// at the lay) and resolves each `bears_on` to a [`super::Bearing`]
    /// (rung K.4, item 3): a 1.9.0 twisted segment's, a sleeve's segment's
    /// and a runner's, each on the strings' via, cord 1's node 1.
    #[test]
    fn a_runner_builds_and_a_bears_on_resolves_to_its_node() {
        use super::{Bearer, Bearing};
        let runner = r#"{"type": "runner", "body": "Core", "guide": "sleeve",
                         "point": [0.01, 0, 0.2], "twist": {"turns": 1}},"#;
        let m = Model::new(&sleeve(runner, ""), None).unwrap();
        assert_eq!(m.runners.len(), 1);
        assert_eq!((m.runners[0].cable, m.runners[0].node), (0, 1));
        assert_eq!(m.rz0, vec![0.2, 0.0]);
        let sl = m.cables[0].sleeve.as_ref().unwrap();
        assert!(m.cables[0].twist.is_none() && m.cables[1].sleeve.is_none());
        assert_eq!(sl.runner, vec![None, Some(0), None]);
        assert_eq!(m.cables[0].types, vec!["end", "runner", "end"]);
        assert!(m.bears.is_empty());
        let bears = r#", "bears_on": [{"cable": "strings", "node": 1}]"#;
        let on = |by| Bearing {
            cable: 1,
            node: 1,
            by,
        };
        let m = Model::new(&sleeve("", bears), None).unwrap();
        assert_eq!(m.bears, vec![on(Bearer::Twist { cable: 0 })]);
        let both = r#"{"type": "runner", "body": "Core", "guide": "sleeve",
                       "point": [0.01, 0, 0.2], "twist": {"turns": 1},
                       "bears_on": [{"cable": "strings", "node": 1}]},"#;
        let m = Model::new(&sleeve(both, bears), None).unwrap();
        assert_eq!(
            m.bears,
            vec![
                on(Bearer::Segment { cable: 0, seg: 0 }),
                on(Bearer::Runner { cable: 0, node: 1 })
            ]
        );
        // a scene built in code past the reader's checks: a node not inside the other cord
        let mut sc = sleeve("", bears);
        if let Some(t) = sc.tendons.as_mut()
            && let Some(tw) = t.cables[0].nodes[0].twist.as_mut()
        {
            tw.bears_on[0].node = 2;
        }
        let Err(crate::Error::Scene(msg)) = Model::new(&sc, None) else {
            panic!("a bears_on on an end is refused");
        };
        assert!(
            msg == "tendons.cables[0](sleeve).nodes[0](Core).twist.bears_on[0]: expected an inner \
                    node of another cord of the scene; found node 2 of cord \"strings\"; adjust: \
                    name another cord's inner node in `cable` and `node`: \"strings\" (nodes 1 \
                    to 1)",
            "{msg}"
        );
    }

    /// A two-link arm for rung AA.2: `Upper` a hinge on the world, `Fore` a
    /// hinge carried by it (so both are in a chain), a cord holding the fore
    /// arm, and `Solo`, a hinge on the world that carries nothing; `joints`
    /// is the `tendons.joints` list as JSON text.
    fn arm(joints: &str) -> involve_scene::Scene {
        let text = format!(
            r#"{{"involve_scene": 13,
             "bodies": [{{"name": "Frame", "kind": "fixed"}},
                        {{"name": "Upper", "kind": "hinge", "axis": [0, 1, 0], "mass": 0.05,
                          "com": [0.05, 0, 0]}},
                        {{"name": "Fore", "kind": "hinge", "parent": "Upper",
                          "position": [0.1, 0, 0], "axis": [0, 1, 0], "mass": 0.03,
                          "com": [0.05, 0, 0]}},
                        {{"name": "Solo", "kind": "hinge", "position": [0, 0.3, 0],
                          "axis": [0, 1, 0], "mass": 0.02, "com": [0.03, 0, 0]}}],
             "scenario": {{"gravity": [0, 0, -9.81], "duration": 0.01}},
             "solver": {{"mode": "tendon"}},
             "tendons": {{"cables": [
               {{"name": "cord", "EA": 2000, "diameter": 0.001,
                 "nodes": [{{"type": "end", "body": "Frame", "point": [0.2, 0, 0.3]}},
                           {{"type": "end", "body": "Fore", "point": [0.1, 0, 0]}}]}}],
               "joints": {joints}}}}}"#
        );
        let s = involve_scene::Scene::parse(&text, None).unwrap();
        s.validate().unwrap();
        s
    }

    /// The model's refusal of `sc`, its words.
    fn refusal(sc: &involve_scene::Scene) -> String {
        match Model::new(sc, None) {
            Err(crate::Error::Scene(msg)) => msg,
            Err(e) => panic!("refused, not by the scene: {e}"),
            Ok(_) => panic!("not refused"),
        }
    }

    /// Rung AA.4's pass line (1.17.0; rung AA.2 refused each of these by
    /// name until the step read the reaction): `Model::new` takes a mu on a
    /// chained joint, with a pin radius given or not, and a mu on a hinge
    /// on the world at a pin radius (the owner's ruling 6 (a)), each row's
    /// normal force the joint's reaction (`Fric::reacts`) and its radial
    /// term at the pin's radius (`pin_radius`, else the `pin`'s `radius`);
    /// it still refuses a hinge's mu with neither a pin radius nor a
    /// `radius`, naming both; and a pin without a mu (the design check's
    /// alone), a hinge's thrust bearing on the world and a chained joint's
    /// drag run as before, none of them reading the reaction.
    #[test]
    fn a_mu_beside_a_pin_reads_the_joints_reaction() {
        // (joints, the body, its pin radius in the row, its thrust radius)
        for (joints, on, rp, rad) in [
            (
                r#"[{"body": "Upper", "mu": 0.1, "pin_radius": 0.0015}]"#,
                "Upper",
                0.0015,
                0.0,
            ),
            (
                r#"[{"body": "Fore", "mu": 0.1, "pin_radius": 0.001}]"#,
                "Fore",
                0.001,
                0.0,
            ),
            (
                r#"[{"body": "Fore", "mu": 0.1, "pin": {"radius": 0.001, "break_load": 50}}]"#,
                "Fore",
                0.001,
                0.0,
            ),
            (
                r#"[{"body": "Fore", "mu": 0.1, "radius": 0.004}]"#,
                "Fore",
                0.0,
                0.004,
            ),
            (
                r#"[{"body": "Solo", "mu": 0.1, "pin_radius": 0.0015}]"#,
                "Solo",
                0.0015,
                0.0,
            ),
            (
                r#"[{"body": "Solo", "mu": 0.1, "pin": {"radius": 0.002}}]"#,
                "Solo",
                0.002,
                0.0,
            ),
            (
                r#"[{"body": "Solo", "mu": 0.1, "radius": 0.004, "pin_radius": 0.0015}]"#,
                "Solo",
                0.0015,
                0.004,
            ),
        ] {
            let md = Model::new(&arm(joints), None).unwrap_or_else(|e| panic!("{joints}: {e}"));
            let [fr] = md.fric.as_slice() else {
                panic!("{joints}: one friction row");
            };
            assert!(
                md.bodies[fr.body].name == on
                    && fr.reacts
                    && fr.pin_radius.to_bits() == f64::to_bits(rp)
                    && fr.radius.to_bits() == f64::to_bits(rad)
                    && fr.mu.to_bits() == 0.1_f64.to_bits(),
                "{joints}: {fr:?}"
            );
        }
        // a hinge's mu with neither radius
        let msg = refusal(&arm(r#"[{"body": "Solo", "mu": 0.1}]"#));
        assert!(
            msg.starts_with("tendons.joints[0](Solo).mu: expected a hinge's mu beside a radius")
                && msg.contains("or a pin radius (`pin_radius`, or the `pin`'s `radius`)")
                && msg.contains("found mu 0.1 and neither")
                && msg.contains(
                    "hinge friction on Solo: mu with a radius > 0 (the thrust bearing's)"
                ),
            "{msg}"
        );
        // run as before: pins without a mu on both hinges, a thrust bearing, a chained drag,
        // friction switched off beside a pin radius
        for joints in [
            r#"[{"body": "Upper", "pin_radius": 0.0015, "pin": {"radius": 0.0015}},
                {"body": "Fore", "pin": {"radius": 0.001, "material": "steel", "break_load": 50,
                                         "safety_factor": 2}}]"#,
            r#"[{"body": "Solo", "mu": 0.1, "radius": 0.004}]"#,
            r#"[{"body": "Fore", "drag": 0.001, "pin_radius": 0.001}]"#,
            r#"[{"body": "Solo", "mu": 0.1, "pin_radius": 0.0015, "friction": false}]"#,
        ] {
            let md = Model::new(&arm(joints), None).unwrap_or_else(|e| panic!("{joints}: {e}"));
            assert!(
                md.fric
                    .iter()
                    .all(|f| !f.reacts && f.pin_radius.to_bits() == 0),
                "{joints}: {:?}",
                md.fric
            );
        }
    }

    /// Rung K.3: a sleeve's misuses the reader lets through are refused by
    /// the model by name: a runner laid off its track, and an end's twist
    /// on a cylinder that is not the runners' guide.
    #[test]
    fn a_sleeves_misuses_are_refused_by_name() {
        let off = r#"{"type": "runner", "body": "Core", "guide": "sleeve",
                      "point": [0.01, 0, 0.6], "twist": {"turns": 1}},"#;
        let Err(crate::Error::Scene(msg)) = Model::new(&sleeve(off, ""), None) else {
            panic!("a runner off its track is refused");
        };
        assert!(
            msg.starts_with(
                "tendons.cables[0](sleeve).nodes[1](Core).point: expected a runner's point"
            ) && msg.contains("found a runner laid off its track")
                && msg.contains("0.6 m along guide \"sleeve\"'s axis, outside its z0 0 to z1 0.5")
                && msg.contains(
                    "; adjust: move `point` along guide \"sleeve\"'s axis to between 0 and 0.5 m"
                ),
            "{msg}"
        );
        let on = r#"{"type": "runner", "body": "Core", "guide": "sleeve",
                     "point": [0.01, 0, 0.2], "twist": {"turns": 1}},"#;
        let mut sc = sleeve(on, "");
        if let Some(t) = sc.tendons.as_mut()
            && let Some(tw) = t.cables[0].nodes[0].twist.as_mut()
        {
            tw.radius = 0.011;
        }
        let Err(crate::Error::Scene(msg)) = Model::new(&sc, None) else {
            panic!("an end's twist off the guide is refused");
        };
        assert!(
            msg.starts_with("tendons.cables[0](sleeve).nodes[0](Core).twist: expected")
                && msg.contains(
                    "a twisted segment beside a runner on the runner's guide \"sleeve\" of body \
                     Core"
                )
                && msg.contains("; adjust: set this twist's `radius` to 0.01"),
            "{msg}"
        );
    }

    /// Rung U.2 read a coupling and the model refused it; rung U.3 runs one
    /// at efficiency 1 (and refused a lossy one, which rung U.4 runs, its c =
    /// 1 / eta - 1), and refuses a pose its pitch radii do not fit
    /// (`MESH_FIT`) by name; the gears' rho is derived from the radii
    /// and the pose: -0.01 / 0.02 outside each other on parallel axes.
    #[test]
    fn a_coupling_is_refused_by_name() {
        let scene = |gear_y: f64, couplings: &str| {
            let text = format!(
                r#"{{"involve_scene": 8,
                 "bodies": [{{"name": "Frame", "kind": "fixed"}},
                            {{"name": "Pinion", "kind": "hinge", "position": [0, 0, 0.1],
                              "axis": [1, 0, 0], "mass": 0.01,
                              "inertia": [1e-6, 0, 0, 0, 1e-6, 0, 0, 0, 1e-6]}},
                            {{"name": "Gear", "kind": "hinge", "position": [0, {gear_y}, 0.1],
                              "axis": [1, 0, 0], "mass": 0.03,
                              "inertia": [1e-6, 0, 0, 0, 1e-6, 0, 0, 0, 1e-6]}}],
                 "solver": {{"mode": "tendon"}},
                 "tendons": {{"cables": [
                   {{"name": "cord", "EA": 2000, "diameter": 0.001,
                     "nodes": [{{"type": "end", "body": "Frame", "point": [0, 0, 0.3]}},
                               {{"type": "end", "body": "Gear", "point": [0, 0, 0.02]}}]}}]
                   {couplings}}}}}"#
            );
            let s = involve_scene::Scene::parse(&text, None).unwrap();
            s.validate().unwrap();
            s
        };
        let spur = |eta: f64| {
            format!(
                r#", "couplings": [{{"name": "spur", "body_a": "Pinion", "body_b": "Gear",
                                     "pitch_radius_a": 0.01, "pitch_radius_b": 0.02,
                                     "efficiency": {eta}}}]"#
            )
        };
        let (ra, rb) = (0.01, 0.02);
        let m = match Model::new(&scene(ra + rb, &spur(1.0)), None) {
            Ok(m) => m,
            Err(e) => panic!("{e}"),
        };
        assert_eq!(m.couplings.len(), 1);
        assert!(
            (m.couplings[0].rho + ra / rb).abs() <= 0.0,
            "rho -r_a / r_b"
        );
        assert!(m.couplings[0].loss <= 0.0 && m.lossy.is_empty(), "ideal");
        // rung U.4: a lossy coupling runs (U.3 refused it), its c = 1 / eta - 1
        let m = match Model::new(&scene(ra + rb, &spur(0.9)), None) {
            Ok(m) => m,
            Err(e) => panic!("{e}"),
        };
        assert!(
            (m.couplings[0].loss - (1.0 / 0.9 - 1.0)).abs() <= 0.0 && m.lossy == [0],
            "c = 1 / eta - 1"
        );
        // a centre distance off by a tooth's play: neither r_a + r_b nor |r_b - r_a|
        let off = (ra + rb) * (1.0 + 1e3 * involve_geom::consts::MESH_FIT);
        let Err(crate::Error::Scene(msg)) = Model::new(&scene(off, &spur(1.0)), None) else {
            panic!("a mesh off its radii is refused");
        };
        assert!(
            msg.starts_with(
                "tendons.couplings[0](spur).pitch_radius_a: expected a mesh its pitch radii fit"
            ) && msg.contains("meets neither")
                && msg.contains("; adjust: lay bodies Pinion and Gear where"),
            "{msg}"
        );
        // inside each other, at |r_b - r_a|: rho +r_a / r_b
        let m = match Model::new(&scene(rb - ra, &spur(1.0)), None) {
            Ok(m) => m,
            Err(e) => panic!("{e}"),
        };
        assert!(
            (m.couplings[0].rho - ra / rb).abs() <= 0.0,
            "rho +r_a / r_b"
        );
    }

    /// Rung X.4 (1.14.0's item 2): the model builds a joint spring on its
    /// body's coordinate, its rest resolved (X.2 and X.3 refused it by name
    /// until the step had its row): a lid's torsion spring by its rest, a
    /// nut's (a screw's, axial; a slide's, not) by its preload, q0 = -preload
    /// / k, after a point spring in the list.  A lid on a hinge and a nut on a
    /// screw or a slide beside it.
    #[test]
    fn a_joint_spring_is_built_on_its_bodys_coordinate_with_its_rest() {
        let scene = |nut: &str, springs: &str| {
            let text = format!(
                r#"{{"involve_scene": 10,
                 "bodies": [{{"name": "Frame", "kind": "fixed"}},
                            {{"name": "Lid", "kind": "hinge", "axis": [0, -1, 0], "mass": 0.1,
                              "com": [0.08, 0, 0],
                              "inertia": [1e-5, 0, 0, 0, 1e-4, 0, 0, 0, 1e-4]}},
                            {{"name": "Nut", {nut}, "position": [0.2, 0, 0],
                              "axis": [0, 0, 1], "mass": 2,
                              "inertia": [1e-4, 0, 0, 0, 1e-4, 0, 0, 0, 2e-5]}}],
                 "solver": {{"mode": "tendon"}},
                 "tendons": {{"cables": [
                   {{"name": "cord", "EA": 2000, "diameter": 0.001, "slack": 0.05,
                     "nodes": [{{"type": "end", "body": "Frame", "point": [0, 0, 0.3]}},
                               {{"type": "end", "body": "Frame", "point": [0, 0.5, 0.3]}}]}}],
                   "springs": [{springs}]}}}}"#
            );
            let s = involve_scene::Scene::parse(&text, None).unwrap();
            s.validate().unwrap();
            s
        };
        let screw = r#""kind": "screw", "pitch": 0.002, "hand": "right""#;
        let slide = r#""kind": "slide""#;
        let torsion = r#"{"name": "torsion", "joint": "Lid", "stiffness": 0.2, "rest": 1.2}"#;
        let built = |sc: &involve_scene::Scene| match Model::new(sc, None) {
            Ok(m) => m,
            Err(e) => panic!("{e}"),
        };
        assert!(built(&scene(screw, "")).joint_springs.is_empty());
        let point = r#"{"name": "pull", "body_a": "Nut", "point_a": [0, 0, 0],
                        "point_b": [0.2, 0, 0.1], "stiffness": 10}"#;
        let nut = r#"{"name": "nut", "joint": "Nut", "stiffness": 500, "preload": 3}"#;
        for (kind, axial) in [(screw, true), (slide, false)] {
            let m = built(&scene(kind, &format!("{point}, {torsion}, {nut}")));
            assert_eq!(m.springs.len(), 1, "the point spring its own");
            let [lid, on_nut] = &m.joint_springs[..] else {
                panic!("two joint springs: {:?}", m.joint_springs);
            };
            assert_eq!(
                (lid.name.as_str(), lid.body, lid.dof, lid.q0, lid.axial),
                ("torsion", 1, m.bodies[1].dof().unwrap(), 1.2, false)
            );
            assert_eq!(
                (on_nut.name.as_str(), on_nut.body, on_nut.dof),
                ("nut", 2, m.bodies[2].dof().unwrap())
            );
            assert_eq!((on_nut.k, on_nut.c, on_nut.axial), (500.0, 0.0, axial));
            assert!((on_nut.q0 - -3.0 / 500.0).abs() <= f64::EPSILON * 3.0 / 500.0);
        }
    }

    /// A nut on a screw (axis up through (0.2, 0, 0)) beside a slide, with
    /// the body's extra fields, the screw's `tendons.joints[]` entries and
    /// the scene's drives as given.
    fn screwed(nut: &str, joints: &str, drives: &str) -> involve_scene::Scene {
        let text = format!(
            r#"{{"involve_scene": 10,
             "bodies": [{{"name": "Frame", "kind": "fixed"}},
                        {{"name": "Rail", "kind": "slide", "axis": [1, 0, 0], "mass": 1}},
                        {{"name": "Nut", "kind": "screw", "pitch": 0.002, "hand": "left",
                          "position": [0.2, 0, 0], "axis": [0, 0, 1], "mass": 2{nut}}}],
             "drives": [{drives}],
             "solver": {{"mode": "tendon"}},
             "tendons": {{"cables": [
               {{"name": "cord", "EA": 2000, "diameter": 0.001, "slack": 0.05,
                 "nodes": [{{"type": "end", "body": "Frame", "point": [0, 0, 0.3]}},
                           {{"type": "end", "body": "Frame", "point": [0, 0.5, 0.3]}}]}}],
               "joints": [{joints}]}}}}"#
        );
        let s = involve_scene::Scene::parse(&text, None).unwrap();
        s.validate().unwrap();
        s
    }

    /// Rung X.3 (1.14.0's item 1; X.0-derive section d.2): a screw's
    /// generalised mass on its travel is m + I (2 pi / p)^2, I its inertia
    /// about its axis through its position (an off-axis centre of mass's m
    /// d^2 in it, as a hinge's), whatever its hand; its joint turns by s 2
    /// pi / p a metre, s = -1 for this left hand; a motor on it is taken
    /// (the owner's ruling 4 (a)), and its thread's row carries mu / cos
    /// (`flank_angle`) (ruling 2 (a)) and the lead angle atan(p / (2 pi r)).
    #[test]
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn a_screws_generalised_mass_turn_and_thread_are_its_constants() {
        let (m, p, i_axis, d, r, mu, flank) = (2.0, 0.002, 2e-5, 0.01, 0.004, 0.2, 0.25_f64);
        let k = 2.0 * std::f64::consts::PI / p;
        let sc = screwed(
            &format!(
                r#", "com": [{d}, 0, 0], "inertia": [1e-4, 0, 0, 0, 1e-4, 0, 0, 0, {i_axis}]"#
            ),
            &format!(r#"{{"body": "Nut", "mu": {mu}, "radius": {r}, "flank_angle": {flank}}}"#),
            r#"{"body": "Nut", "type": "motor", "stall_torque": 0.05, "noload_speed": 30}"#,
        );
        let md = Model::new(&sc, None).unwrap();
        let nut = &md.bodies[2];
        let want = m + (i_axis + m * d * d) * k * k;
        assert!(
            (nut.gmass - want).abs() <= 1e-12 * want,
            "gmass {} against m + I (2 pi / p)^2 = {want}",
            nut.gmass
        );
        assert_eq!(
            nut.turn(),
            Some(-k),
            "a left hand turns by -2 pi / p a metre"
        );
        assert!(md.motor[nut.dof().unwrap()].is_some(), "a motor on a screw");
        let fr = &md.fric[0];
        let th = fr.thread.unwrap();
        assert!(
            (fr.mu - mu / flank.cos()).abs() <= 1e-15,
            "mu_eff {}",
            fr.mu
        );
        let lambda = (p / (2.0 * std::f64::consts::PI * r)).atan();
        assert!((th.sin - lambda.sin()).abs() <= 1e-15);
        assert!((th.tan * 2.0 * std::f64::consts::PI * r - p).abs() <= 1e-18);
    }

    /// Rung X.3: where a screw cannot go in 1.14.0, refused by name (its
    /// notes' decision rules 3 and 4): in a chain, with a no-back or a duty
    /// cap (each reads an angle), with a nut that moves, and a thread
    /// outside its Painleve bound - a self-locking screw (mu 0.2 over tan
    /// lambda = p / (2 pi r)) with the reader's least inertia about its axis, whose
    /// box has two slips (X.0-derive section d.5); the same thread with the
    /// inertia is taken.
    #[test]
    fn a_screw_where_it_cannot_go_is_refused_by_name() {
        let refused = |sc: &involve_scene::Scene| match Model::new(sc, None) {
            Err(crate::Error::Scene(msg)) => msg,
            Err(e) => panic!("{e}"),
            Ok(_) => panic!("built"),
        };
        let motor = r#"{"body": "Nut", "type": "motor", "stall_torque": 0.05, "noload_speed": 30}"#;
        let thread = r#"{"body": "Nut", "mu": 0.2, "radius": 0.004}"#;
        let msg = refused(&screwed(r#", "parent": "Rail""#, "", ""));
        assert!(
            msg.starts_with("bodies[2](Nut).parent: expected a screw on the world")
                && msg.contains("it has the parent Rail"),
            "{msg}"
        );
        let msg = refused(&screwed("", r#"{"body": "Nut", "noback": true}"#, motor));
        assert!(
            msg.starts_with("tendons.joints[0](Nut).noback: expected noback on Nut:"),
            "{msg}"
        );
        let msg = refused(&screwed(
            "",
            r#"{"body": "Nut", "duty_cap": [[0, 1, 1], [1, 1, 1]]}"#,
            motor,
        ));
        assert!(
            msg.starts_with("tendons.joints[0](Nut).duty_cap: expected duty_cap on Nut:"),
            "{msg}"
        );
        let msg = refused(&screwed(
            r#", "inertia": [1e-4, 0, 0, 0, 1e-4, 0, 0, 0, 2e-5]"#,
            r#"{"body": "Nut", "parent": "Rail", "mu": 0.2, "radius": 0.004}"#,
            "",
        ));
        assert!(
            msg.starts_with("tendons.joints[0](Nut).parent:")
                && msg.contains("Rail, a body that moves"),
            "{msg}"
        );
        let msg = refused(&screwed(
            r#", "inertia": [1e-4, 0, 0, 0, 1e-4, 0, 0, 0, 1e-15]"#,
            thread,
            "",
        ));
        assert!(
            msg.starts_with(
                "tendons.joints[0](Nut).mu: expected a thread inside its Painleve bound"
            ) && msg.contains("; adjust: give the screw its inertia about its axis"),
            "{msg}"
        );
        // a slide naming the screw as the body it slides on: a screw named as one (rung X.4, X.3's
        // verifier's note 4: the words called it a hinge)
        let msg = refused(&screwed(
            "",
            r#"{"body": "Rail", "mu": 0.3, "parent": "Nut"}"#,
            "",
        ));
        assert!(
            msg.starts_with("tendons.joints[0](Rail).parent: expected")
                && msg.contains(
                    "found slide friction on Rail: its entry names the parent Nut, a screw on the \
                     world"
                )
                && msg.contains("make Nut its bodies[].parent (a slide the screw carries)"),
            "{msg}"
        );
        if let Err(e) = Model::new(
            &screwed(
                r#", "inertia": [1e-4, 0, 0, 0, 1e-4, 0, 0, 0, 2e-5]"#,
                thread,
                "",
            ),
            None,
        ) {
            panic!("{e}");
        }
    }

    /// A contact's friction coefficient is its own `mu`, else the friction
    /// table's for its two bodies' materials, else 0 (rung Y.4: Y.3 refused
    /// any above 0); its friction frame's body-a directions are the tip's
    /// axis, then the body's x.  A lever's tip, a cylinder, on a block's top
    /// face, the lever case's pair; the table's mu and the contact's are the
    /// scene's own numbers, read back, never written twice.
    #[test]
    fn a_contacts_mu_is_its_own_or_the_tables() {
        let (own, table) = (0.25f64, 0.4f64);
        let scene = |contacts: &str, friction: &str| {
            let text = format!(
                r#"{{"involve_scene": 11, "mesh_deflection": 1e-6, "friction": [{friction}],
                 "bodies": [{{"name": "Frame", "kind": "fixed"}},
                            {{"name": "Lever", "kind": "hinge", "axis": [0, 1, 0], "mass": 0.1,
                              "material": "steel",
                              "inertia": [1e-5, 0, 0, 0, 1e-4, 0, 0, 0, 1e-4],
                              "guides": [{{"kind": "cylinder", "name": "tip",
                                           "point": [0.05, 0, 0], "axis": [0, 1, 0],
                                           "radius": 0.004, "z0": -0.005, "z1": 0.005}}]}},
                            {{"name": "Block", "kind": "slide", "axis": [1, 0, 0], "mass": 0.2,
                              "position": [0.05, 0, -0.004], "material": "nylon",
                              "guides": [{{"kind": "face", "name": "top", "normal": [0, 0, 1],
                                           "u": [1, 0, 0], "u0": -0.01, "u1": 0.01,
                                           "v0": -0.01, "v1": 0.01}}]}}],
                 "scenario": {{"gravity": [0, 0, 0], "contacts": [{contacts}]}},
                 "solver": {{"mode": "tendon"}},
                 "tendons": {{"cables": [
                   {{"name": "cord", "EA": 2000, "diameter": 0.001, "slack": 0.05,
                     "nodes": [{{"type": "end", "body": "Frame", "point": [0, 0, 0.3]}},
                               {{"type": "end", "body": "Frame", "point": [0, 0.5, 0.3]}}]}}]}}}}"#
            );
            let s = involve_scene::Scene::parse(&text, None).unwrap();
            s.validate().unwrap();
            s
        };
        let tip = format!(
            r#"{{"name": "tip_on_block", "body_a": "Lever", "guide_a": "tip",
                 "body_b": "Block", "guide_b": "top", "mu": {own}}}"#
        );
        let bare = tip.replace(&format!(r#", "mu": {own}"#), "");
        let row = format!(r#"["nylon", "steel", {table}]"#);
        for (contacts, friction, want) in [
            (tip.as_str(), "", own),
            (tip.as_str(), row.as_str(), own),
            (bare.as_str(), row.as_str(), table),
            (bare.as_str(), "", 0.0),
        ] {
            let md = Model::new(&scene(contacts, friction), None).unwrap();
            assert_eq!(md.contacts.len(), 1);
            assert_eq!(
                md.contacts[0].mu.to_bits(),
                want.to_bits(),
                "{contacts} {friction}"
            );
            assert_eq!(md.contacts[0].e, [[0.0, 1.0, 0.0], [1.0, 0.0, 0.0]]);
        }
        let md = Model::new(&scene("", ""), None).unwrap();
        assert!(md.contacts.is_empty());
    }

    /// A pin whose joint turns it about another axis is refused by name at
    /// its `guide_a` (rung Y.3, attempt 3; attempt 2's verifier's probe:
    /// a pin of 2.5 mm, z +-3 mm, on a hinge about x in a fixed bore of
    /// 3 mm, which a turn of 0.5 rad puts 3 mm sin 0.5 + 2.5 mm cos 0.5
    /// out, past the bore's 3 mm, while the bore's gap read 0.5 mm).  The
    /// same pin on a hinge about its own axis z, offset from it or not, or
    /// on a slide, or in a bore whose body turns about z, builds.
    #[test]
    fn a_pin_its_joint_would_tilt_is_refused_by_name() {
        let scene = |pin: &str, bore: &str| {
            let text = format!(
                r#"{{"involve_scene": 11, "mesh_deflection": 1e-6,
                 "bodies": [{{"name": "Frame", "kind": "fixed"}},
                            {{"name": "Pin", {pin}, "mass": 0.01,
                              "inertia": [1e-6, 0, 0, 0, 1e-6, 0, 0, 0, 1e-6],
                              "guides": [{{"kind": "cylinder", "name": "pin",
                                           "point": [0, 0, 0], "axis": [0, 0, 1],
                                           "radius": 0.0025, "z0": -0.003, "z1": 0.003}}]}},
                            {{"name": "Hole", {bore}, "mass": 0.01,
                              "inertia": [1e-6, 0, 0, 0, 1e-6, 0, 0, 0, 1e-6],
                              "guides": [{{"kind": "bore", "name": "bore",
                                           "point": [0, 0, 0], "axis": [0, 0, 1],
                                           "radius": 0.003, "z0": -0.003, "z1": 0.003}}]}}],
                 "scenario": {{"gravity": [0, 0, 0], "contacts": [
                   {{"name": "pin_in_bore", "body_a": "Pin", "guide_a": "pin",
                     "body_b": "Hole", "guide_b": "bore", "mu": 0}}]}},
                 "solver": {{"mode": "tendon"}},
                 "tendons": {{"cables": [
                   {{"name": "cord", "EA": 2000, "diameter": 0.001, "slack": 0.05,
                     "nodes": [{{"type": "end", "body": "Frame", "point": [0, 0, 0.3]}},
                               {{"type": "end", "body": "Frame", "point": [0, 0.5, 0.3]}}]}}]}}}}"#
            );
            let s = involve_scene::Scene::parse(&text, None).unwrap();
            s.validate().unwrap();
            s
        };
        let fixed = r#""kind": "fixed""#;
        let about = |axis: &str| format!(r#""kind": "hinge", "axis": {axis}"#);
        for (pin, bore, who) in [
            (about("[1, 0, 0]"), fixed.to_owned(), "Pin"),
            (fixed.to_owned(), about("[0, 1, 0]"), "Hole"),
            (about("[0, 0.001, 1]"), fixed.to_owned(), "Pin"),
        ] {
            let msg = match Model::new(&scene(&pin, &bore), None) {
                Err(crate::Error::Scene(msg)) => msg,
                Err(e) => panic!("{e}"),
                Ok(_) => panic!("built: {pin} in {bore}"),
            };
            assert!(
                msg.starts_with("scenario.contacts[0](pin_in_bore).guide_a: expected a pin")
                    && msg.contains(&format!("found body {who}'s joint turning")),
                "{msg}"
            );
        }
        for (pin, bore) in [
            (about("[0, 0, 1]"), fixed.to_owned()),
            (about("[0, 0, -1]"), about("[0, 0, 1]")),
            (
                format!(r#"{}, "position": [0.0005, 0, 0]"#, about("[0, 0, 1]")),
                fixed.to_owned(),
            ),
            (
                r#""kind": "slide", "axis": [1, 0, 0]"#.to_owned(),
                fixed.to_owned(),
            ),
        ] {
            match Model::new(&scene(&pin, &bore), None) {
                Err(e) => panic!("{pin} in {bore}: {e}"),
                Ok(md) => assert_eq!(md.contacts.len(), 1),
            }
        }
    }

    /// Rung Z.2 (1.16.0) refused every law here; rung Z.3 builds them: a
    /// driven cam lifting a slide follower, `cam_lift`'s pair, and the same
    /// pair's other side, each its coordinates and sense.  Rung Z.3
    /// refused a law with friction at its `.mu` until the step had the
    /// friction row; rung Z.4 builds it, its `mu` and its point carried,
    /// its bodies named, and refuses by name at its `.point` a law with
    /// friction whose point has no contact normal: a point on the cam's
    /// axis, where a's motion u is zero (`|e x u|` = 0).
    #[test]
    fn a_law_builds_and_its_friction_needs_a_normal_at_its_point() {
        let scene = |laws: &str| {
            let text = format!(
                r#"{{"involve_scene": 12,
                 "bodies": [{{"name": "Frame", "kind": "fixed"}},
                            {{"name": "Cam", "kind": "driven", "axis": [0, 1, 0], "mass": 0.05,
                              "inertia": [1e-5, 0, 0, 0, 1e-5, 0, 0, 0, 1e-5]}},
                            {{"name": "Follower", "kind": "slide", "axis": [0, 0, 1],
                              "position": [0, 0, 0.03], "mass": 0.05}}],
                 "drives": [{{"body": "Cam", "type": "angle", "angle": [[0, 0], [1, 1.5]]}}],
                 "scenario": {{"gravity": [0, 0, -9.81]}},
                 "solver": {{"mode": "tendon"}},
                 "tendons": {{"cables": [
                   {{"name": "cord", "EA": 2000, "diameter": 0.001, "slack": 0.05,
                     "nodes": [{{"type": "end", "body": "Frame", "point": [0, 0, 0.3]}},
                               {{"type": "end", "body": "Frame", "point": [0, 0.5, 0.3]}}]}}],
                   "laws": [{laws}]}}}}"#
            );
            let s = involve_scene::Scene::parse(&text, None).unwrap();
            s.validate().unwrap();
            s
        };
        let lift = r#"{"name": "lift", "body_a": "Cam", "body_b": "Follower", "sense": ">=",
                       "profile": [[0, 0], [1.5, 0.01]], "point": [0, 0, 0]},
                      {"name": "back", "body_a": "Cam", "body_b": "Follower", "sense": "<=",
                       "profile": [[0, 0.002], [1.5, 0.012]]}"#;
        let md = Model::new(&scene(lift), None).unwrap_or_else(|e| panic!("{e}"));
        let got: Vec<(&str, usize, usize, f64)> = md
            .laws
            .iter()
            .map(|l| (l.name.as_str(), l.a, l.b, l.s))
            .collect();
        assert_eq!(got, [("lift", 0, 1, 1.0), ("back", 0, 1, -1.0)]);
        let rough = r#"{"name": "lift", "body_a": "Cam", "body_b": "Follower", "sense": ">=",
                        "profile": [[0, 0], [1.5, 0.01]], "point": [0, 0, 0], "mu": 0.2}"#;
        let md = Model::new(&scene(rough), None).unwrap_or_else(|e| panic!("{e}"));
        let l = &md.laws[0];
        assert!(
            (l.mu - 0.2).abs() <= 0.0 && l.point == Some([0.0; 3]) && l.bodies == (1, 2),
            "the law's mu, point and bodies: {} {:?} {:?}",
            l.mu,
            l.point,
            l.bodies
        );
        let on_axis = rough.replace("\"point\": [0, 0, 0]", "\"point\": [0, 0, -0.03]");
        let msg = match Model::new(&scene(&on_axis), None) {
            Err(crate::Error::Scene(msg)) => msg,
            Err(e) => panic!("{e}"),
            Ok(_) => panic!("built"),
        };
        assert!(
            msg.starts_with(
                "tendons.laws[0](lift).point: expected a point where body_b's motion and body_a's \
                 are not parallel"
            ) && msg.contains("found |e x u| = 0 at the scene's pose"),
            "{msg}"
        );
        let md = Model::new(&scene(""), None).unwrap_or_else(|e| panic!("{e}"));
        assert!(md.laws.is_empty());
    }

    /// GitHub #31's item 12 (rung AJ.13): a law between two hinges on one
    /// axis (a freewheel, a one-way clutch written as a law between the two
    /// turns) has no admissible `point`.  Wherever the point is, `body_b`'s
    /// motion there and `body_a`'s surface's are both round the shared
    /// axis, so `|e x u|` is zero and every point is refused by name; the
    /// law without friction builds.  model.md's "Its friction" says so, and
    /// that the clutch's drag is a joint's `drag`.
    #[test]
    fn a_coaxial_laws_point_has_no_normal_wherever_it_is() {
        let scene = |law: &str| {
            let text = format!(
                r#"{{"involve_scene": 12,
                 "bodies": [{{"name": "Frame", "kind": "fixed"}},
                            {{"name": "Hub", "kind": "driven", "axis": [0, 1, 0], "mass": 0.05,
                              "inertia": [1e-5, 0, 0, 0, 1e-5, 0, 0, 0, 1e-5]}},
                            {{"name": "Ring", "kind": "hinge", "axis": [0, 1, 0], "mass": 0.05,
                              "inertia": [1e-5, 0, 0, 0, 1e-5, 0, 0, 0, 1e-5]}}],
                 "drives": [{{"body": "Hub", "type": "angle", "angle": [[0, 0], [1, 1.5]]}}],
                 "scenario": {{"gravity": [0, 0, -9.81]}},
                 "solver": {{"mode": "tendon"}},
                 "tendons": {{"cables": [
                   {{"name": "cord", "EA": 2000, "diameter": 0.001, "slack": 0.05,
                     "nodes": [{{"type": "end", "body": "Frame", "point": [0, 0, 0.3]}},
                               {{"type": "end", "body": "Frame", "point": [0, 0.5, 0.3]}}]}}],
                   "laws": [{{"name": "clutch", "body_a": "Hub", "body_b": "Ring", "sense": ">=",
                              "profile": [[0, 0], [1, 1]]{law}}}]}}}}"#
            );
            let s = involve_scene::Scene::parse(&text, None).unwrap();
            s.validate().unwrap();
            Model::new(&s, None)
        };
        assert!(scene("").is_ok(), "the frictionless clutch builds");
        for point in [
            "[0.02, 0, 0]",
            "[0, 0, -0.03]",
            "[0.01, 0.02, 0.01]",
            "[0, 0, 0]",
        ] {
            let msg = match scene(&format!(r#", "point": {point}, "mu": 0.3"#)) {
                Err(crate::Error::Scene(msg)) => msg,
                Err(e) => panic!("{e}"),
                Ok(_) => panic!("built at {point}"),
            };
            println!("point {point}: {msg}");
            assert!(
                msg.starts_with(
                    "tendons.laws[0](clutch).point: expected a point where body_b's motion and \
                     body_a's are not parallel"
                ) && msg.contains("found |e x u| = 0 at the scene's pose"),
                "{msg}"
            );
        }
    }

    /// GitHub #31's item 13 (rung AJ.13): a rack's pitch line is the line
    /// through its slide's `position` along its `axis`.  `coupling_rack`'s
    /// rack (its slide along x at the origin, the pinion's axis y at z =
    /// 10 mm, its pitch radius 10 mm) moved 50 mm along its own axis is the
    /// same mesh, its ratio unchanged; moved 1 mm across, toward the
    /// pinion, its pitch line is 9 mm from the pinion's axis and the pose is
    /// refused by name with that distance.
    #[test]
    fn a_racks_pitch_line_runs_through_its_slides_position_along_its_axis() {
        // version 19's writer (rung AN.6) writes the slide's position, the
        // origin, which this replaces, on the scene's text on one line
        let text = one_line(include_str!(
            "../../../tests/cases/coupling_rack/scene.json"
        ));
        let rack = "{\"name\": \"Rack\", \"kind\": \"slide\", \"material\": \"default\", \
                    \"position\": [0.0, 0.0, 0.0],";
        let rho = |at: &str| {
            let t = text.replace(
                rack,
                &format!(
                    "{{\"name\": \"Rack\", \"kind\": \"slide\", \"material\": \"default\", \
                     \"position\": {at},"
                ),
            );
            assert_ne!(t, text);
            let s = involve_scene::Scene::parse(&t, None).unwrap();
            s.validate().unwrap();
            Model::new(&s, None).map(|m| m.couplings[0].rho)
        };
        let laid = rho("[0, 0, 0]").unwrap_or_else(|e| panic!("{e}"));
        let along = rho("[0.05, 0, 0]").unwrap_or_else(|e| panic!("{e}"));
        assert!((laid.abs() - 0.01).abs() <= 1e-15, "{laid}");
        assert!((along - laid).abs() <= 0.0, "{along} against {laid}");
        let msg = match rho("[0, 0, 0.001]") {
            Err(crate::Error::Scene(msg)) => msg,
            Err(e) => panic!("{e}"),
            Ok(r) => panic!("built at {r}"),
        };
        println!("laid {laid} m/rad, 50 mm along {along} m/rad; 1 mm across: {msg}");
        assert!(
            msg.contains("the rack's pitch line is 0.009")
                && msg.contains("its pitch radius 0.01 m"),
            "{msg}"
        );
    }

    /// A scene's text on one line as `json.dumps` writes it: rung AN.6
    /// rewrote the ladder's scenes as version 19 an item a line, and the
    /// edits of these tests are written against the one-line form.
    fn one_line(text: &str) -> String {
        use involve_scene::json::{DumpOptions, dumps, loads};
        dumps(&loads(text).unwrap(), &DumpOptions::compact())
    }

    /// Rung AB.4 (1.18.0): a closed cord and a toothed wrap are built (rung
    /// AB.2 read them and the model refused them by name until the step
    /// solved them): the ladder's three belt cases, each cord closed, every
    /// node inner and none toothed; and an open cord over a wrap with
    /// `teeth: true`, the wrap's node toothed and no other.
    #[test]
    fn a_closed_cord_and_a_toothed_wrap_are_built() {
        for text in [
            include_str!("../../../tests/cases/belt_ratio/scene.json"),
            include_str!("../../../tests/cases/belt_slip/scene.json"),
            include_str!("../../../tests/cases/belt_tensioner/scene.json"),
        ] {
            let sc = involve_scene::Scene::parse(text, None).unwrap();
            sc.validate().unwrap();
            let md = Model::new(&sc, None).unwrap_or_else(|e| panic!("{e}"));
            for c in &md.cables {
                assert!(c.closed, "{}", c.name);
                assert_eq!(c.k, c.nodes.len(), "{}", c.name);
                let inner: Vec<_> = c.inner_nodes().collect();
                let n = c.k;
                let want: Vec<_> = (0..n).map(|k| (k, (k + n - 1) % n, k, k)).collect();
                assert_eq!(inner, want, "{}", c.name);
                assert!(c.teeth.iter().all(|t| !t), "{}", c.name);
            }
        }
        let cord = |teeth: &str| {
            let text = format!(
                r#"{{"involve_scene": 14,
                 "bodies": [{{"name": "Frame", "kind": "fixed"}},
                            {{"name": "Weight", "kind": "slide", "position": [0.1, 0, -0.1],
                              "axis": [0, 0, 1], "mass": 0.1}}],
                 "solver": {{"mode": "tendon"}},
                 "tendons": {{"cables": [{{"name": "c", "EA": 2000, "diameter": 0.001,
                   "nodes": [{{"type": "end", "body": "Frame", "point": [-0.1, 0, 0]}},
                             {{"type": "wrap", "body": "Frame", "point": [0, 0, 0],
                               "axis": [0, 1, 0], "radius": 0.01, "teeth": {teeth}}},
                             {{"type": "end", "body": "Weight", "point": [0, 0, 0]}}]}}]}}}}"#
            );
            let sc = involve_scene::Scene::parse(&text, None).unwrap();
            sc.validate().unwrap();
            Model::new(&sc, None).unwrap_or_else(|e| panic!("{e}"))
        };
        assert_eq!(cord("true").cables[0].teeth, [false, true, false]);
        assert_eq!(cord("false").cables[0].teeth, [false, false, false]);
        // an open cord's inner nodes are today's integers in today's order
        let md = cord("false");
        assert_eq!(
            md.cables[0].inner_nodes().collect::<Vec<_>>(),
            [(1, 0, 1, 0)]
        );
    }

    /// The ladder's `belt_ratio` scene with `edit` applied to its text on one
    /// line, read and validated.
    fn belt(edit: impl Fn(&str) -> String) -> involve_scene::Scene {
        let text = edit(&one_line(include_str!(
            "../../../tests/cases/belt_ratio/scene.json"
        )));
        let sc = involve_scene::Scene::parse(&text, None).unwrap_or_else(|e| panic!("{e}"));
        sc.validate().unwrap_or_else(|e| panic!("{e}"));
        sc
    }

    /// Rung AB.3's pass line: `Model::new` lays a closed cord by its
    /// `pretension` and by its `slack` over the closed path, and the lay's
    /// tensions are the scene's.  The ladder's belt (two pulleys, two
    /// segments, the second from Large back to Small) and its tensioner
    /// (three): every segment's `EA eps0` the uniform pretension, or the
    /// per-segment one, segment by segment; by a slack every segment's
    /// strain `-slack / (S + slack)` (S the closed path's length, the sum
    /// of the segments' spans and arcs, against its closed form), under 0,
    /// so no tension; `"slack": 0` laid taut at no tension; and
    /// in every case the whole rest length, `s_lay[n]`, the segments' sum,
    /// `S + slack` by a slack.
    #[test]
    #[expect(
        clippy::float_cmp,
        reason = "a value read back or computed by the same arithmetic must equal its expectation to the bit"
    )]
    fn a_closed_cord_is_laid_by_its_pretension_and_by_its_slack() {
        let ea = 2000.0;
        let pre = |from: &str| {
            let from = from.to_string();
            move |t: &str| t.replacen(r#""pretension": 10"#, &from, 1)
        };
        // (the edit, the tensions laid, the slack)
        let cases: [(String, Vec<f64>, f64); 5] = [
            (r#""pretension": 10"#.into(), vec![10.0, 10.0], 0.0),
            (r#""pretension": [10, 4]"#.into(), vec![10.0, 4.0], 0.0),
            (r#""slack": 0"#.into(), vec![0.0, 0.0], 0.0),
            (r#""slack": 0.002"#.into(), Vec::new(), 0.002),
            (r#""slack": 0.0005"#.into(), Vec::new(), 0.0005),
        ];
        for (edit, tensions, slack) in cases {
            let sc = belt(pre(&edit));
            let md = Model::new(&sc, None).unwrap_or_else(|e| panic!("{edit}: {e}"));
            let c = &md.cables[0];
            assert!(c.closed);
            assert_eq!(
                (c.k, c.sidx.len(), c.s_lay.len(), c.eps0.len()),
                (2, 2, 3, 2)
            );
            assert_eq!(md.ns, 2);
            let l0 = involve_geom::route::rest_lengths(&c.s_lay);
            assert_eq!(
                c.s_lay[2],
                l0[0] + l0[1],
                "{edit}: the whole is the segments' sum"
            );
            let ell: Vec<f64> = l0.iter().zip(&c.eps0).map(|(l, e)| l * (1.0 + e)).collect();
            let path = ell[0] + ell[1];
            // belt_ratio's closed path: two spans of sqrt(C^2 - (r2 - r1)^2) and the two arcs
            let (r1, r2, cc) = (0.01f64, 0.025f64, 0.08f64);
            let th1 = std::f64::consts::PI - 2.0 * ((r2 - r1) / cc).asin();
            let th2 = 2.0 * std::f64::consts::PI - th1;
            let want = 2.0 * (cc * cc - (r2 - r1).powi(2)).sqrt() + r1 * th1 + r2 * th2;
            assert!(
                (path - want).abs() < 1e-12,
                "{edit}: the path {path} against {want}"
            );
            if tensions.is_empty() {
                let eps = -slack / (path + slack);
                for (j, e) in c.eps0.iter().enumerate() {
                    assert!(
                        (e - eps).abs() < 1e-12,
                        "{edit}: segment {j}'s strain {e} against {eps}"
                    );
                }
                assert!(
                    (c.s_lay[2] - (path + slack)).abs() < 1e-12,
                    "{edit}: {:?}",
                    c.s_lay
                );
                // a slack cord carries no tension: its strain is under 0 (`slack` >= 0, the reader)
                assert!(c.eps0.iter().all(|e| *e < 0.0), "{edit}: {:?}", c.eps0);
            } else {
                for (j, (e, t)) in c.eps0.iter().zip(&tensions).enumerate() {
                    let got = ea * e;
                    assert!(
                        (got - t).abs() < 1e-9,
                        "{edit}: segment {j} laid at {got} N against {t}"
                    );
                }
            }
        }
        // the tensioner: three nodes, three segments, each at the uniform pretension
        let text = include_str!("../../../tests/cases/belt_tensioner/scene.json");
        let sc = involve_scene::Scene::parse(text, None).unwrap_or_else(|e| panic!("{e}"));
        sc.validate().unwrap_or_else(|e| panic!("{e}"));
        let md = Model::new(&sc, None).unwrap_or_else(|e| panic!("{e}"));
        for c in &md.cables {
            let involve_scene::tendons::TendonPretension::Uniform(t) = c.pre else {
                panic!("{}: a uniform pretension", c.name)
            };
            assert_eq!((c.k, c.nodes.len(), c.s_lay.len()), (3, 3, 4), "{}", c.name);
            for (j, e) in c.eps0.iter().enumerate() {
                let got = c.ea * e;
                assert!(
                    (got - t).abs() < 1e-9,
                    "{}: segment {j} laid at {got} N against {t}",
                    c.name
                );
            }
        }
    }

    /// Rung AB.3's pass line: a closed cord whose wraps are not parallel
    /// (Large's wrap tilted 1e-3 rad, a thousand times `BELT_PARALLEL`) is
    /// refused at that wrap's `axis`, the angle named; one whose spans
    /// cross in the plane normal to the wraps' axis (Large's wrap reversed:
    /// a crossed belt) at the cord's `nodes`, both spans named; a pulley
    /// reversed about its own line (its axis -y and its wrap -y) is the
    /// same belt as written, laid.
    /// Rung AC.4 (1.19.0; AC.2 refused each by kind until the step had its coordinates): the
    /// model builds a ball, a cylindrical joint, a universal and the tendon mode's free body,
    /// each with its coordinates contiguous from its `dof` in `dofs` and `m`, its point (a
    /// free body's its centre of mass at the scene's pose, AC.3's verifier's note 4), a drive's
    /// `on` on its coordinate; and refuses by name a twisted segment on such a body.  Its
    /// entry's `drag` (rung AC.6, which took the friction AC.4 refused): a row on each of a
    /// ball's and a universal's coordinates, refused by name on a cylindrical joint and a free
    /// body.  The scene with a hinge in its place builds as
    /// before, one coordinate.
    #[test]
    #[expect(
        clippy::too_many_lines,
        reason = "one table of the four kinds, each built, read and refused in turn"
    )]
    fn a_joint_of_more_than_one_coordinate_is_built_and_its_friction_read_by_kind() {
        let scene = |joint: &str, drives: &str, joints: &str, twist: &str| {
            let text = format!(
                r#"{{"involve_scene": 15,
                 "bodies": [{{"name": "Frame", "kind": "fixed"}},
                            {{"name": "Part", {joint}, "mass": 0.1, "com": [0.01, 0, 0],
                              "quaternion": [0, 0, 0.6, 0.8],
                              "inertia": [1e-5, 0, 0, 0, 1e-5, 0, 0, 0, 1e-5]}}],
                 "drives": [{drives}],
                 "solver": {{"mode": "tendon"}},
                 "tendons": {{"cables": [
                   {{"name": "cord", "EA": 500, "diameter": 0.001, "slack": 0.02,
                     "nodes": [{{"type": "end", "body": "Frame", "point": [0, 0, 0]{twist}}},
                               {{"type": "end", "body": "Part", "point": [0, 0, -0.1]}}]}}],
                   "joints": [{joints}]}}}}"#
            );
            let s = involve_scene::Scene::parse(&text, None).unwrap();
            s.validate().unwrap();
            s
        };
        let refused = |sc: &involve_scene::Scene| match Model::new(sc, None) {
            Err(crate::Error::Scene(msg)) => msg,
            Err(e) => panic!("{e}"),
            Ok(_) => panic!("built"),
        };
        for (joint, drives, kind, n, driven, point) in [
            (
                r#""kind": "ball", "point": [0, 0, 0.02], "position": [0, 0, -0.1]"#,
                "",
                "ball",
                3,
                None,
                [0.0, 0.0, 0.02],
            ),
            (
                r#""kind": "cylindrical", "axis": [0, 0, 1], "position": [0, 0, -0.1]"#,
                r#"{"body": "Part", "type": "angle", "on": "travel", "angle": [[0, 0], [1, 1]]}"#,
                "cylindrical",
                2,
                Some(1),
                [0.0, 0.0, -0.1],
            ),
            (
                r#""kind": "universal", "point": [0, 0, 0], "axis_a": [0, 0, 1], "axis_b": [1, 0, 0]"#,
                r#"{"body": "Part", "type": "angle", "on": "b", "angle": [[0, 0], [1, 1]]}"#,
                "universal",
                2,
                Some(1),
                [0.0, 0.0, 0.0],
            ),
            // its com [0.01, 0, 0] turned about z by the quaternion (0, 0, 0.6, 0.8): cos = 1 - 2
            // 0.6^2 = 0.28, sin = 2 0.6 0.8 = 0.96, so [0.0028, 0.0096, 0] from its position
            (
                r#""kind": "free", "position": [0, 0, -0.1]"#,
                "",
                "free",
                6,
                None,
                [0.0028, 0.0096, -0.1],
            ),
        ] {
            let sc = scene(joint, drives, "", "");
            let md = Model::new(&sc, None).unwrap();
            assert_eq!(md.dofs, vec![1; n], "{kind}: one entry a coordinate");
            assert_eq!(md.nq(), n, "{kind}");
            assert!(md.coupled.iter().all(|&c| c), "{kind}: the chain's path");
            assert!(md.m.iter().all(|&m| m > 0.0), "{kind}: {:?}", md.m);
            let f = &md.bodies[1].frame;
            assert_eq!(f.coords, 0..n, "{kind}");
            assert!(
                norm(sub(f.point, point)) <= 1e-15,
                "{kind}: its point {:?}",
                f.point
            );
            for i in 0..n {
                assert_eq!(md.pres[i].is_some(), driven == Some(i), "{kind}: {i}");
            }
            // a drag (rung AC.6, `multi_fric`): a row on each coordinate of a ball and a
            // universal; refused on a cylindrical joint (N on one row, N m on the other) and on
            // a free body (no joint)
            let drag = scene(joint, "", r#"{"body": "Part", "drag": 0.01}"#, "");
            match kind {
                "ball" | "universal" => {
                    let md = Model::new(&drag, None).unwrap();
                    assert_eq!(md.fric.len(), n, "{kind}: a row a coordinate");
                    for (k, fr) in md.fric.iter().enumerate() {
                        assert!(
                            fr.coord == Some(k) && fr.drag.to_bits() == 0.01_f64.to_bits(),
                            "{kind}: {fr:?}"
                        );
                        assert!(!fr.reacts, "{kind}: a drag alone reads no reaction");
                    }
                }
                "cylindrical" => assert_eq!(
                    refused(&drag),
                    "tendons.joints[0](Part).drag: expected no drag on a cylindrical joint (a \
                     cylindrical joint's friction takes a mu, a pin_radius and a radius); found \
                     drag on body Part, a cylindrical joint; adjust: remove `drag`"
                ),
                _ => assert_eq!(
                    refused(&drag),
                    "tendons.joints[0](Part).drag: expected no friction on a free body (it has \
                     no joint: its 6 coordinates are its own against the world); found drag on \
                     body Part, a free joint; adjust: remove `drag`: a free body has no joint to \
                     rub"
                ),
            }
            // an entry that names no friction is read as nothing
            Model::new(&scene(joint, drives, r#"{"body": "Part"}"#, ""), None).unwrap();
            let msg = refused(&scene(
                joint,
                drives,
                "",
                r#", "twist": {"radius": 0.002, "axis": [0, 0, -1], "point": [0, 0, 0], "turns": 1}"#,
            ));
            assert!(
                msg.starts_with(
                    "tendons.cables[0](cord).nodes: expected a twisted segment or a sleeve on \
                     bodies"
                ) && msg.contains(&format!("on or under Part, a {kind} joint"))
                    && msg.contains("; adjust: tie the twisted segment"),
                "{msg}"
            );
        }
        let md = Model::new(
            &scene(r#""kind": "hinge", "axis": [0, 0, 1]"#, "", "", ""),
            None,
        )
        .unwrap();
        assert_eq!(md.dofs, vec![1]);
    }

    #[test]
    fn a_tilted_or_crossed_belt_is_refused_by_name() {
        let large = r#"{"type": "wrap", "body": "Large", "point": [0, 0, 0], "axis": [0, 1, 0], "radius": 0.025}"#;
        let with = |axis: &str| {
            let to = large.replace("[0, 1, 0]", axis);
            move |t: &str| {
                assert!(t.contains(large), "the ladder's belt names its large wrap");
                t.replacen(large, &to, 1)
            }
        };
        let refusal = |sc: &involve_scene::Scene| match Model::new(sc, None) {
            Err(crate::Error::Scene(msg)) => msg,
            other => panic!("not refused: {other:?}"),
        };
        let tilted = refusal(&belt(with("[0.001, 1, 0]")));
        assert!(
            tilted.starts_with(
                "tendons.cables[0](belt).nodes[1](Large).axis: expected a wrap about an axis \
                 parallel to the cord's first wrap's"
            ) && tilted.contains(&format!(
                "found {:.3e} rad off at the scene's pose; adjust: write this wrap's `axis` \
                 parallel",
                1e-3f64.atan()
            )),
            "{tilted}"
        );
        let crossed = refusal(&belt(with("[0, -1, 0]")));
        assert!(
            crossed.starts_with(
                "tendons.cables[0](belt).nodes: expected a route that does not cross itself"
            ) && crossed.contains(
                "found span 0 (node 0(Small) to node 1(Large)) crossing span 1 (node 1(Large) to \
                 node 0(Small)); adjust: order the nodes"
            ),
            "{crossed}"
        );
        // the open drive, Large's pulley turned upside down on its hinge (its wrap's axis the
        // same line, its sense the belt's): laid
        let md =
            Model::new(&belt(with("[0, 1.0000000, 0]")), None).unwrap_or_else(|e| panic!("{e}"));
        assert!(md.cables[0].closed);
    }

    /// Rung AD.2 (1.20.0): the scene reads a force law, and the model
    /// refused a scene with one by name until the step had its law; rung
    /// AD.3: the step has the magnet's and the damper's, and the model
    /// refused a bumper by name until rung AD.4; rung AD.4: the step has the
    /// bumper's law, and the three build, each its kind's law in the scene's
    /// order, the bumper's free length 0 until the lay sets it (as a
    /// spring's).  A slide with a magnet to the frame, a damper and a bumper
    /// to the world, the three ladder cases' laws.
    #[test]
    fn every_force_law_builds_in_the_scene_s_order() {
        let scene = |forces: &str| {
            let text = format!(
                r#"{{"involve_scene": 16,
                 "bodies": [{{"name": "Frame", "kind": "fixed"}},
                            {{"name": "Anchor", "kind": "fixed", "position": [0, 0.5, 0]}},
                            {{"name": "Part", "kind": "slide", "axis": [0, 0, -1], "mass": 0.1}}],
                 "scenario": {{"gravity": [0, 0, -9.81]}},
                 "solver": {{"mode": "tendon"}},
                 "tendons": {{"cables": [
                   {{"name": "tie", "EA": 2000, "diameter": 0.001, "slack": 0.05,
                     "nodes": [{{"type": "end", "body": "Frame", "point": [0, 0, 0.1]}},
                               {{"type": "end", "body": "Anchor", "point": [0, 0, 0.1]}}]}}],
                   "forces": [{forces}]}}}}"#
            );
            let s = involve_scene::Scene::parse(&text, None).unwrap();
            s.validate().unwrap();
            s
        };
        let three = r#"{"kind": "magnet", "name": "catch", "body_a": "Part", "point_a": [0, 0, 0],
                        "body_b": "Frame", "point_b": [0, 0, 0.001], "F0": 12.5, "g0": 0.004},
                       {"kind": "damper", "name": "air", "body_a": "Part", "point_a": [0, 0, 0],
                        "point_b": [0, 0, 1], "damping": 0.5},
                       {"kind": "bumper", "name": "pad", "body_a": "Part", "point_a": [0, 0, 0],
                        "point_b": [0, 0, -0.011], "stiffness": 1000, "damping": 20,
                        "rest_length": 0.01}"#;
        let md = match Model::new(&scene(three), None) {
            Ok(md) => md,
            Err(e) => panic!("{e}"),
        };
        let kinds: Vec<(&str, &str)> = md
            .forces
            .iter()
            .map(|f| {
                (
                    f.name.as_str(),
                    match f.law {
                        super::PairLaw::Magnet(_) => "magnet",
                        super::PairLaw::Damper { .. } => "damper",
                        super::PairLaw::Bumper { .. } => "bumper",
                    },
                )
            })
            .collect();
        assert_eq!(
            kinds,
            [("catch", "magnet"), ("air", "damper"), ("pad", "bumper")]
        );
        assert_eq!(
            md.forces[2].law,
            super::PairLaw::Bumper {
                k: 1000.0,
                c: 20.0,
                lay: super::BumperLay::RestLength(0.01),
                l0: 0.0
            }
        );
        if let Err(e) = Model::new(&scene(""), None) {
            panic!("{e}");
        }
    }
}
