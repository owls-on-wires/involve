//! The step: `TendonSolver._geometry` (through [`involve_geom::route`]),
//! `_evaluate`, `_system`, `_solve_held`, `step`, `_commit` and the
//! readings (`tstate`, `energy`) of the Python engine's `involve/tendon.py`.
//!
//! **The unknowns** of a step of h from (q0, v0, s0) are x = (`v_free`, s,
//! lam, f): the free coordinates' velocities at the step's end, every
//! inner node's material coordinate, each stop's force and each friction
//! row's force.  q1 = q0 + h v1 (backward Euler), a prescribed
//! coordinate's q1 its table's value at t1 and its v1 the difference over
//! h.  **The rows**, each in N (or N m):
//!
//! - momentum, one a free coordinate: `m (v1 - v0) / h - Q(q1, v1, s, lam,
//!   f) = 0`, Q the cords' generalized force (their energy's gradient: `-P
//!   G` on the lengths, the conjugate `N dL0` on a drum's rest length),
//!   the springs' `-P G` (rung E.2, 1.6.0: `P = k (L - L0) + c dL/dt`
//!   along each spring's line, pushing when compressed),
//!   gravity, the loads, the stops' `Jg^T lam` and the friction's `Jf^T f`;
//!   a coordinate whose body is in a chain (rung M.4b, serial joints:
//!   [`involve_geom::chain`]) has Kane's inertial force in place of
//!   `m (v1 - v0) / h`, the bodies' momenta differenced over the step and
//!   projected on the coordinate's velocity columns at q1
//!   (`Solver::chain_inertia`), and its Q (gravity, loads, cords, stops)
//!   is every body's force through every coordinate that moves the point
//!   it acts at;
//! - a node's capstan law, one an inner node: the cord holds while the
//!   tension ratio `P[k-1] / P[k]` is within `e^(+-mu theta)`, else it
//!   slides with the ratio at the bound - `ds - max(0, ds + gam a) +
//!   max(0, -ds + gam b) = 0` with `a = P[k-1] - e P[k] - NODE_DRAG ds / h`,
//!   `b = P[k] - e P[k-1] + NODE_DRAG ds / h` (scaled by 1 / gam, gam the
//!   node's compliance `min(L0) / EA`); a node with both segments slack
//!   holds (`ds = 0`);
//! - a stop's: `min(g - g_ref, gam_g lam) = 0`, `g_ref` the roundoff gap a
//!   seated stop holds (`GAP_HOLD`);
//! - a friction row's: `f = clip(f - k v_rel, -N, N)` written piecewise;
//!   a row whose joint has no free coordinate is `f = 0`;
//! - a coupling's (rung U.3, 1.12.0: gears, a rack, a worm), one unknown
//!   a coupling appended after the runner block (rung K.3's), its
//!   multiplier `lc`, the force or torque on body b: `phi = q_b - rho q_a -
//!   lay`, held within the backlash's band `[-beta, beta]` in the mid form
//!   `(phi - mid(-beta, phi - gam lc, beta)) / gam` (`gam` the stop's), so
//!   open inside the band (`lc = 0`, phi free) and seated at an edge as a
//!   stop seats; at backlash 0 the equality `phi / gam`.  Its force `J^T
//!   lc` (lc on b, `-rho lc` on a) is in Q.  `Solver::coupling_rows` says
//!   why one row and not two stops;
//! - a lossy coupling's (rung U.4: an efficiency eta under 1), one unknown
//!   each appended after the coupling block, the mesh's friction f in the
//!   friction row's box form on a's coordinate, its bound c |rho lc|, c =
//!   1 / eta - 1, so a's torque is `rho lc (1 + c)` driving and `rho lc (1 -
//!   c)` driven: an efficiency of one half or less holds a still under any
//!   load on b (a worm's self-locking).  Where a is given, f is on b's
//!   coordinate, its bound scaled by 1 / |rho|; `Solver::loss_rows` says
//!   how.  Its work is booked in the energy record's `slide`.
//!
//! **Signs.**  A segment's tension P is positive in tension and never
//! negative (a cord never pushes).  A stop's gap g is face a's normal
//! dotted with face b's point less face a's: positive open; its force,
//! lam, is never negative and pushes them apart along that normal.  A node's material coordinate
//! s is the rest length of cord from the cable's first node to it, so it
//! grows from the first node toward the last; ds > 0 is cord passing the
//! node toward the route's first node (the segment before it gains rest
//! length and the one after loses it, as when the first segment's tension
//! is the larger: `a > 0` below), and `slide`, s less its lay, is positive
//! when cord has run through the node that way (`docs/model.md`, "Nodes").
//! Before rung S.3 this said ds > 0 was cord passing toward the end of the
//! route, which no run showed (1.3.0's item 6; D.3's oddity 7); the
//! code was always as here.
//!
//! **Newton.**  Semi-smooth Newton on these rows with the analytic
//! Jacobian (Gauss-Newton on the cords: the geometric stiffness T d2l/dq2
//! left out of the Jacobian, never out of the forces), started from the
//! predictor (the last step's rates carried on), with a backtracking line
//! search on |R|^2 whose accepted trial's evaluation is the next
//! iteration's, the least-norm direction where the Jacobian is singular
//! (`SINGULAR_PIVOT`), and the step halved, up to `HALVINGS` times, when
//! it does not converge in `newton_max` iterations or a trial meets a
//! segment of non-positive rest length.  Each piece's reason is in the
//! design record of the Python engine (rungs T.1, T.2, 5.2) and at its
//! constant in `involve_geom::consts`.

use involve_geom::chain::Joints;
use involve_geom::consts::{
    FLOOR_ULPS, GAP_HOLD, HALVINGS, NODE_DRAG, RUN_OUT_PASS, RUN_OUT_STEPS, SPLIT_ITERS,
    SPLIT_LEAST, SPLIT_STRAIN, SPLIT_TOL, SPLITS_PER_SEGMENT, STEP_ABSORB, STOP_PAST,
};
use involve_geom::num::{
    M3, V3, add, dot, matmul, matvec, norm, pairwise_sum, scale, sub, transpose,
};
use involve_geom::pose::{Joint, Rotation};
use involve_geom::route::{self, Branch, CableGeometry, Refs, Warm};
use involve_scene::tendons::{BumperLay, SpringLay, TendonPretension};

use crate::linalg::{How, inner, newton_dir, sub_tn_product};
use crate::model::{Cable, Model, PairForce, PairLaw, Spring};
use crate::runner::SleeveEval;
use crate::{Error, RunOut};

/// The rescue's Newton iterations, as a multiple of `newton_max` (rung
/// G.3): its search steps to each corner along the way where the first
/// solve's full steps jumped across them, so it spends more iterations;
/// the issue's minimal scene's rescue at 2.990938 s was still converging
/// (1.1e-3 to 2.6e-6 N on its last iterate) when 30 ran out.
const RESCUE_NEWTON: usize = 4;

/// The depth at which an armed run gives a failed step to the rescue
/// before halving it deeper (rung H.3, 1.7.2: [`RESCUE_ARMED`]): one
/// halving first.  At depth 0, the clock's own step, the rescue misses one
/// of the ladder's derived rows (rung H.1's trace: `handover_corner`
/// rotated and translated, B's acceleration while the line is slack, an
/// error of 2.44e-3 m/s^2 against a tolerance of 5.9e-5): a step that
/// straddles a slack instant has to be split once, which the halving does;
/// at depth 1 every row holds.  The smallest depth the ladder holds at, not
/// a tunable.
const RESCUE_DEPTH: usize = 1;

/// The clock steps a solved rescue arms the run for (rung H.3, 1.7.2,
/// issue 0001's crawl): within this many clock steps after a step the
/// rescue solved, a step that fails at [`RESCUE_DEPTH`] or deeper is given
/// to the rescue at that depth before it is halved again, and each rescue
/// that solves arms the run anew.  `2^(HALVINGS - 1)`: a rescue at depth 1
/// stands in for the subtree of `2^(HALVINGS - 1)` floor steps that 1.7.1
/// walked under it, and the run stays armed for as many clock steps.
///
/// Why (rung H.1's trace): through the cascade's handover to the slides'
/// friction every step fails Newton at h and at each halving the same way
/// (its stall's residual does not fall with h), so 1.7.1 halved each one to
/// the floor and rescued every leaf: the minimal scene's 14 ms window cost
/// 716 s of its 803 s, in 6962 leaf rescues and 16463 failed first solves.
/// The rescue solves those steps at depth 1 as well (205 of 206 probed).
/// Armed only by a rescue that solved, so a run that never needs the
/// rescue (every golden run: none rescues) takes every step as before; H.1
/// measured 10 and 100 clock steps the same and an unarmed rescue-first
/// rule dearer, the choice here inside that flat range.
const RESCUE_ARMED: usize = 1 << (HALVINGS - 1);

/// What a stop under `tendons.settings.strict` adds to the rigid step's own
/// words (rung AI.3, 1.24.0's item 4, the decision "`strict` restores the
/// stop"): the setting, and the fallback it withheld, so the message says how
/// to get an answer.
pub const STRICT_STOP: &str = "; the regularized fallback was not tried: the scene's \
     `strict` (tendons.settings) is true, the rigid verdict (left out or false, the step is \
     solved again with every friction row regularized, and counted)";

/// What a stop under `strict` adds after [`STRICT_STOP`] where the halving floor's last try
/// (a screw's thread reading its contacts' push of the step before, rung AM.10) would have been
/// made: that it was withheld too (rung AM.10, attempt 6).
pub const STRICT_LAG: &str = "; nor was the floor's last try (its screws' threads reading their \
     contacts' push of the step before), withheld by `strict` as well";

/// The clock steps a regularized step that solved arms the run for (rung AI.2, 1.24.0's
/// item 1: [`Solver::step`]): within this many clock steps after it, a step that fails at
/// [`RESCUE_DEPTH`] or deeper is given to the regularized fallback at that depth before it is
/// halved again, as [`RESCUE_ARMED`] does for the rescue, and each regularized step that solves
/// arms the run anew.  The same count as the rescue's, for the same reason (a fallback at depth
/// 1 stands in for the `2^(HALVINGS - 1)` floor leaves under it).
///
/// Why armed (AI.2's rule R1, wall times of the bin-c exhibits' minimal scenes, best of three):
/// at the floor's leaves alone, #21's cup did not finish in 300 s (cut at 0.06 s of its 0.1)
/// and #22's dead point took 17.0 s (660 leaves regularized); armed with the rescue tried first
/// at depth 1, 14.4 s and 0.30 s; armed with the fallback at once, 1.63 s and 0.30 s (851 and
/// 12 regularized steps).  The last is kept.  Armed only by a regularized step that solved, so
/// a run whose rigid step never fails at the floor takes every step as before.
const SOFT_ARMED: usize = RESCUE_ARMED;

/// The bisections that locate where the active set changes along Newton's
/// direction (rung G.3, the rescue's breakpoint step): the step's share
/// halves each time, and 64 reach adjacent doubles from [0, 1] (a double's
/// 53 bits of mantissa, and the exponent's descent below 1).
const BREAK_BISECT: usize = 64;

/// The rescue's third pass's continuation (rung G.3b,
/// `Solver::smooth_newton`): mu is cut to this share of the smoothed
/// residual's largest row once a step lowers it, and by it where no step
/// does.
const SMOOTH_CUT: f64 = 0.1;

/// The smallest smoothing, as a share of `newton_tol` (rung G.3b): a node
/// row smoothed by mu is off its exact law by at most mu at each of its two
/// corners plus e^(`mu_f` theta) + 1 times the tension's mu on its two
/// segments, (e^(`mu_f` theta) + 3) mu, `mu_f` the via's friction.  At a
/// 7-turn capstan of `mu_f` 0.1
/// (e^(0.1 2 pi 7) = 81.3, G.2's trace) that is 84.3 mu, at this floor
/// under a tenth of the tolerance; at 14 turns (e^(0.1 2 pi 14) = 6611) it
/// is 6614 mu, 6.6 times the tolerance, so there the smoothed system's zero
/// is not the exact one to `newton_tol` (rung G.3b, attempt 2's verifier,
/// note 7, which corrected this comment's 95).  Nothing is accepted on it:
/// each iteration tests the exact residual first, and the step is the
/// exact evaluation of an iterate that passes.  The floor itself is a
/// measured choice, not a derived one: with it `handover_corner` and both of
/// issue 0001's scenes are solved (attempt 2), and setting it to 1e-7 left
/// the stops of `handover_corner` at 20 and 30 turns where they were (its
/// verifier).
const SMOOTH_FLOOR: f64 = 1e-3;

/// A Newton trial: the iterate, and its residual, Jacobian and evaluation.
type Trial = (Vec<f64>, (Vec<f64>, Vec<f64>, Eval));

/// How a law's `q_a` passed its table in one step (`Solver::law_passed`),
/// for the words of the stop at the halvings' floor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LawPass {
    /// A whole piece, the follower below a knot it passed (rung Z.3).
    Whole,
    /// One crest, the follower below it and carried into its own piece's
    /// line (rung AE.2, issue 0003).
    Crest,
}

/// The rescue's pass (rung G.3, `Solver::rescue`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Rescue {
    /// Not in the rescue: the first solve.
    Off,
    /// The first pass: every node on the capstan law, no hold rule.
    Slide,
    /// The second pass, where the first failed: the hold rule as in the
    /// first solve.
    Hold,
    /// The third pass, where both failed (rung G.3b): the first pass's
    /// rows, smoothed, with continuation (`Solver::smooth_newton`).
    Smooth,
}

/// The energy accounts' names, in tendon.npz's order (`ENERGY_KEYS`).
pub const ENERGY_KEYS: [&str; 8] = [
    "in", "node", "damp", "slide", "kinetic", "elastic", "start", "balance",
];

/// One cable's state at an evaluation (`_evaluate`'s `segs` entry; its
/// default is empty, the storage `Solver`'s store refills).
#[derive(Clone, Debug, Default)]
pub struct Seg {
    /// Each segment's tension (N).
    pub p: Vec<f64>,
    /// dP/dq, K rows of nq.
    pub dpdq: Vec<f64>,
    /// dP/ds, K rows of ns.
    pub dpds: Vec<f64>,
    /// The force conjugate to each segment's rest length (the elastic
    /// part's `Pel (1 + eps / 2)` and the damping's `D (1 + eps)`).
    pub n: Vec<f64>,
    /// Each segment's strain.
    pub eps: Vec<f64>,
    /// Each segment's rest length (m).
    pub l0: Vec<f64>,
    /// Each segment's damping part of P (N).
    pub d: Vec<f64>,
    /// Each segment's length (m).
    pub ell: Vec<f64>,
    /// Each segment's dP/d(length) at the step (N/m): `EA (1 + beta / h) /
    /// L0` while taut, 0 slack (the runner's rows read it, rung K.3).
    pub kk: Vec<f64>,
}

/// One spring at an evaluation (rung E.2, 1.6.0): its length, its force
/// and its damper's part of it, its direction, its length's gradient G =
/// dL/dq, and its stiffness at the step, dP/dL = k + c / h.
#[derive(Clone, Debug)]
pub struct SpringEval {
    /// Its length (m).
    pub len: f64,
    /// Its force (N, positive stretched).
    pub p: f64,
    /// Its damper's part of the force (N).
    pub damp: f64,
    /// The unit direction from its first end to its second (world).
    pub dir: V3,
    /// dL/dq, one a coordinate.
    pub g: Vec<f64>,
    /// dP/dL at the step (N/m).
    pub kk: f64,
}

/// One joint spring at an evaluation (rung X.4, 1.14.0's item 2;
/// [`crate::model::JointSpring`]): its coordinate, its moment and its
/// damper's part of it, and its stiffness at the step, dM/dq = k + c / h.
#[derive(Clone, Debug)]
pub struct JointSpringEval {
    /// Its body's coordinate q (rad, or m on a slide or a screw).
    pub q: f64,
    /// Its moment M = k (q - q0) + c dq/dt (N m, or N), positive wound
    /// past its rest toward +q; the joint feels -M.
    pub m: f64,
    /// Its damper's part of M.
    pub damp: f64,
    /// dM/dq at the step.
    pub kk: f64,
}

/// Everything at one evaluation (`_evaluate`'s dict, and what `_system`
/// adds).
#[derive(Clone, Debug)]
pub struct Eval {
    /// Every cable's route.
    pub geo: Vec<CableGeometry>,
    /// Every body's pose (and, with serial joints, its carrying motion and
    /// joint at q; rung M.4b).
    pub joints: Joints,
    /// Every cable's segments.
    pub segs: Vec<Seg>,
    /// The cords' generalized force.
    pub qc: Vec<f64>,
    /// d(cords' force)/dq, nq x nq (the motor's dQ/dq on its diagonal).
    pub kqq: Vec<f64>,
    /// d(cords' force)/ds, nq x ns.
    pub kqs: Vec<f64>,
    /// Gravity and the loads.
    pub qe: Vec<f64>,
    /// The motors' torques (N m; 0 where a coordinate has no motor).
    pub qm: Vec<f64>,
    /// d(external force)/dv on the diagonal.
    pub dqv: Vec<f64>,
    /// Each stop's gap (m).
    pub g: Vec<f64>,
    /// d(gap)/dq, nstop x nq.
    pub jg: Vec<f64>,
    /// Each friction row's relative-rate coefficients, nfr x nq.
    pub jf: Vec<f64>,
    /// Each friction row's bound (N).
    pub nf: Vec<f64>,
    /// d(each friction row's bound)/d(q, s), nfr x (nq + ns): a slide's
    /// bound is `mu |f_perp|` and the cords' tensions in `f_perp` move with
    /// the coordinates and the nodes' material coordinates (rung E.1,
    /// `Solver::evaluate`), the springs' forces with the coordinates (rung
    /// E.2); zero for a hinge's thrust bearing (lagged a step) and a drag.
    /// A screw's thread (rung X.3) moves its bound with Q and the axial
    /// force as well, both through q and s.
    pub dnf: Vec<f64>,
    /// d(each friction row's bound)/d(its own body's rate v1), nfr, apart
    /// from the rate's part through q1 = q0 + h v1 (which `dnf` carries):
    /// a screw's thread's normal force moves with the step's acceleration
    /// (v1 - v0) / h and with its motor's slope (rung X.3, X.0-derive
    /// section d.6, form (1)); zero for every other row.
    pub dnfv: Vec<f64>,
    /// The total generalized force.
    pub qtot: Vec<f64>,
    /// The cords' elastic energy (J), the wound cord's included.
    pub u: f64,
    /// The cords' and the springs' force on each body (N, world).
    pub f3: Vec<V3>,
    /// Every spring at the evaluation (rung E.2), the scene's order.
    pub springs: Vec<SpringEval>,
    /// Every force law at the evaluation (rung AD.3, 1.20.0: a magnet's or
    /// a damper's), the scene's order, each as a spring's: its length, its
    /// force P (positive a pull), its damper's part (the damper's whole P,
    /// a magnet's none), its direction, G and dP/dL at the step; empty
    /// without one.
    pub forces: Vec<SpringEval>,
    /// Every joint spring at the evaluation (rung X.4), the model's order;
    /// empty without one.
    pub jsprings: Vec<JointSpringEval>,
    /// The step's end values the evaluation was made at.
    pub v1: Vec<f64>,
    /// The coordinates.
    pub q1: Vec<f64>,
    /// The inner nodes' material coordinates.
    pub s1: Vec<f64>,
    /// The stops' forces.
    pub lam: Vec<f64>,
    /// The friction forces.
    pub ff: Vec<f64>,
    /// Each coupled coordinate's inertial force (rung M.4b, the chain's
    /// momentum rows: `Solver::chain_inertia`); empty without serial
    /// joints.
    pub inertial: Vec<f64>,
    /// Each cable's sleeve at the evaluation (rung K.3), None for a cable
    /// without one.
    pub sleeves: Vec<Option<SleeveEval>>,
    /// The runner block the evaluation was made at (z, psi a runner).
    pub rz1: Vec<f64>,
    /// The coupling block the evaluation was made at (rung U.3): each
    /// coupling's multiplier, the force or torque on its body b (N, or N m
    /// on a hinge); its `J^T lc` is in `qtot`.  Empty without a coupling.
    pub lc: Vec<f64>,
    /// The loss block the evaluation was made at (rung U.4): each lossy
    /// coupling's friction force (`Model::lossy`'s order), on a's
    /// coordinate, or on b's where a is given at the step
    /// (`Solver::loss_coord`); in `qtot`.  Empty where every mesh is ideal.
    pub fl: Vec<f64>,
    /// The loop block the evaluation was made at (rung W.3): each pin's two
    /// multipliers and each slot's one ([`crate::loops`]), its `J^T lp` in
    /// `qtot`.  Empty without a pin or a slot.
    pub lp: Vec<f64>,
    /// The contact block the evaluation was made at (rung Y.3): each
    /// contact's normal force (N), its `J^T lk` in `qtot`.  Empty without a
    /// contact.
    pub lk: Vec<f64>,
    /// The contacts' friction block the evaluation was made at (rung Y.4):
    /// each contact's two friction forces on a along its tangents
    /// ([`ContactEval::t`], N), its `J_t^T fk` in `qtot`.  Empty without a
    /// contact.
    pub fk: Vec<f64>,
    /// Each contact at the evaluation (rung Y.3), the model's order; empty
    /// without one.
    pub ck: Vec<ContactEval>,
    /// The law block the evaluation was made at (rung Z.3): each law's two
    /// multipliers, its even row's then its odd's ([`crate::law`]), each
    /// never negative at a solution; their `J^T ll` in `qtot`.  Empty
    /// without a law.
    pub ll: Vec<f64>,
    /// Each law at the evaluation (rung Z.3), the model's order: the piece
    /// holding `q_a`, the table there, the gap and the two rows' lines;
    /// empty without a law.
    pub law: Vec<crate::law::LawAt>,
    /// Each law's two rows in a cycle at the iterate (rung AM.3b, the determined rule's
    /// `law_cycle`): at the committed step, the rows whose gap the next step holds
    /// (`Solver::law_gref`).
    pub law_cycle: Vec<bool>,
    /// Each law's friction force at the evaluation (rung Z.4; N along the
    /// slip's tangent `Slip::t` on body b), its `J_t^T lf` in `qtot`; 0
    /// for a law without friction.  Empty without a law.
    pub lf: Vec<f64>,
    /// Each law's friction geometry at the evaluation (rung Z.4,
    /// [`crate::law::Slip`]): None for a law without friction.  Empty
    /// without a law.
    pub slip: Vec<Option<crate::law::Slip>>,
    /// d(cords' force)/d(runner block), nq x nr (rung K.3); empty without
    /// a runner.
    pub kqr: Vec<f64>,
    /// Each runner's (`F_z`, `F_t`, N) at the evaluation (N; [`crate::runner::forces`]):
    /// its force along the guide, about it at its radius and its normal
    /// force, for the outputs; empty without a runner.
    pub runner_f: Vec<[f64; 3]>,
    /// The step's unknowns the evaluation was made at (`Solver::system`'s
    /// x; rung AF.4, attempt 2): kept where a coupling is lossy, so a catch
    /// step's booking can read the step's own Newton matrix at its solution
    /// (`Solver::loss_booking`); empty otherwise and on an evaluation made
    /// outside `system`.
    pub x: Vec<f64>,
    /// Each screw thread's row whose body a contact touches (rung AM.10,
    /// 1.27.0's item 3; GitHub #35, triage 0040): its normal force without
    /// the contacts' push, made by `Solver::evaluate`, and, once
    /// `Solver::system` has the step's own normal forces, the push's part
    /// of the bound's column on each contact's multiplier ([`ThreadPush`]).
    /// Empty without a contact on a screw.
    pub tpush: Vec<ThreadPush>,
}

/// A screw thread's row whose body a contact touches (rung AM.10; GitHub
/// #35, triage 0040): the contacts' push enters its normal force N in the
/// step itself, a column on each contact's multiplier (1.17.0's ruling 2
/// (a) revisited by the owner's delegate for this fault). 1.23.1 read the
/// push of the step before (`Solver::contact_push`), and a ram heavy
/// beside the screw's own mass on its travel cycled that lag: the bound
/// followed the last push, the push the bound, with a gain over one.
#[derive(Clone, Debug)]
pub struct ThreadPush {
    /// The friction row (`Model::fric`'s index).
    pub row: usize,
    /// The thread's normal force N without the contacts' push (N), the
    /// rest of `Thread::normal`'s inputs at the step.
    pub n0: f64,
    /// The sign the row's `dnf` and `dnfv` were made with: N's without
    /// the push, or +1 where that is 0 (a column must exist where the push
    /// alone presses the flank).
    pub sign: f64,
    /// Each contact with an end on the body and its column: d(bound) /
    /// d(lk) = `mu_eff` / sin(lambda) sign(N) dN / dlk, dN / dlk the push's
    /// part along the axis in `F_z` and its row on the travel in Q (set by
    /// `system`, empty from `evaluate`).
    pub cols: Vec<(usize, f64)>,
}

/// One contact at an evaluation (rung Y.3, 1.15.0; Y.0's derivation,
/// sections 5 and 5.0): its gap found at q1, the gap's row over the
/// coordinates (Danskin's: the two found points' relative velocity along
/// the normal), whether the behind flag opens it for this step, and what
/// its gap column reads.
#[derive(Clone, Debug)]
pub struct ContactEval {
    /// The gap, its normal and its found points
    /// ([`involve_geom::contact::gap`]).
    pub gap: involve_geom::contact::Gap,
    /// d(gap)/dq, nq.
    pub j: Vec<f64>,
    /// Open by the behind flag (Y.0 5.0, rule 3): the flag set at the
    /// step's start, and the step starting through the face or the core
    /// inside the extent at q1.  Its row is then `lk = 0`.
    pub open: bool,
    /// What its gap reads (m): the gap, or, open by the flag, `max(|g'|,
    /// -h)`, which exceeds `STOP_PAST` there (the patch's overlap with the
    /// face or the core's depth behind its plane: never past).
    pub column: f64,
    /// Its friction frame's two unit tangents (rung Y.4; Y.0's section 6):
    /// `t1` body a's direction ([`crate::model::Contact::e`]) made normal
    /// to nu, `t2 = nu x t1`.
    pub t: [V3; 2],
    /// Each tangent's slip row over the coordinates, `t . (jac(a, p) -
    /// jac(b, p))`: the two bodies' relative velocity at the drawn contact
    /// point p along it (a's surface point, whose slip a rolling patch's
    /// core does not share), nq each.
    pub jt: [Vec<f64>; 2],
    /// Its friction coefficient ([`crate::model::Contact::mu`]).
    pub mu: f64,
}

/// A friction frame's body-a direction this close to the contact's normal
/// (`|e x nu|`, unit vectors) gives way to its fallback (rung Y.4; Y.0's
/// section 6): a fixed rule, so that the frame never flips with roundoff,
/// and a million times the invariance tier's roundoff in a component zero by
/// geometry.  No case's direction comes near it: a cylinder's and an edge's
/// axis lie in the face's plane or across it at the detent's 30 degrees, a
/// point's face's `u` in its plane.
pub const FRAME_PARALLEL: f64 = 1e-6;

/// A friction row moves no free coordinate (the null row, `r = f`: zero,
/// not undetermined; rung Y.4 after rung 5.2's slide) where none of its
/// free columns exceeds this times `max(1, |J_g|_inf)`, its contact's
/// normal row's largest (Y.0's section 6): relative, so that the invariance
/// tier's rotated scenes, whose zero-by-geometry columns carry 1e-17 of
/// roundoff, take the branch the unrotated scene takes.
pub const NULL_ROW: f64 = 1e-12;

/// The scale of a contact's normal row on its open branch, `|dr/dlk|`
/// (rung AF.2, 1.21.1's item 1): the row is `r = CONTACT_OPEN_SCALE lk`
/// there, in N, its Jacobian on its own force this; the system's contact
/// rows write it from here, so the row and the tolerance it gives
/// ([`contact_force_tol`]) are one fact.  One (N per N): the open branch is
/// the force itself, as a stop's is.
pub const CONTACT_OPEN_SCALE: f64 = 1.0;

/// The normal force an open contact's converged row is zero to (N; rung
/// AF.2, 1.21.1's item 1): `newton_tol / CONTACT_OPEN_SCALE`.  Newton
/// accepts a step at every row under `newton_tol` (in N), and an open
/// contact's row is `CONTACT_OPEN_SCALE lk`, so its force is zero to that
/// over the row's scale; the floor filter's acceptance of that row is one
/// double of `lk`, far under it.  The route monitor's `contact_close` judges
/// a contact closed above this, not above 0: issue 0011's cam dispenser
/// closed a spell at 3.7e-20 N, the zero's rounding, with its gap open by
/// 17.6 mm.  A real close under it is not an event.
#[must_use]
pub fn contact_force_tol(newton_tol: f64) -> f64 {
    newton_tol / CONTACT_OPEN_SCALE
}

/// A contact's friction frame at a pose (rung Y.4; Y.0's section 6, the
/// owner's ruling 4 (a)): body a's direction `e[0]` turned into the world
/// and made normal to nu, or its fallback `e[1]` where `e[0]` lies within
/// [`FRAME_PARALLEL`] of nu; then `t2 = nu x t1`.  A NaN normal (no pair)
/// gives NaN tangents, which no Newton accepts.
fn friction_frame(pose: &involve_geom::pose::Pose, e: [V3; 2], nu: V3) -> [V3; 2] {
    let pick = |d: V3| {
        let w = pose.dir(d);
        sub(w, scale(dot(w, nu), nu))
    };
    let mut w = pick(e[0]);
    if norm(w) < FRAME_PARALLEL {
        w = pick(e[1]);
    }
    let t1 = scale(1.0 / norm(w), w);
    [t1, involve_geom::num::cross(nu, t1)]
}

/// An evaluation's geometry: every cable's route, every body's pose, and
/// each cable's sleeve (rung K.3; None for a cable without one).
type Geometry = (Vec<CableGeometry>, Joints, Vec<Option<SleeveEval>>);

/// A step's context (`_solve_held`'s ctx).
struct Ctx {
    free: Vec<usize>,
    presi: Vec<usize>,
    qp: Vec<f64>,
    vp: Vec<f64>,
    h: f64,
    t1: f64,
    gref: Vec<f64>,
    /// Each body's momentum at the step's start (rung M.4b; empty without
    /// serial joints).
    mom0: Vec<Momentum>,
}

/// A body's momentum (rung M.4b, serial joints): its centre of mass's
/// velocity and its angular velocity, its linear momentum `m v` and its
/// angular momentum about its centre of mass `Iw w`, `Iw = R I R^T` its
/// inertia in the world.  Zero for a body in no chain.
#[derive(Clone, Copy, Debug, Default)]
struct Momentum {
    v: V3,
    w: V3,
    p: V3,
    l: V3,
}

/// A damped segment coming taut within a step (rung P.1,
/// [`Solver::crossing`]): its cable and segment, the first estimate of the
/// instant (s from the step's start), its strain at the step's start and at
/// the unsplit step's end, the strain's rate at the step's start (1/s;
/// 0 where the last step does not give it), and the strain the solve
/// resolves on its cord (`SPLIT_STRAIN newton_tol / EA`: a strain at or
/// under it is slack, rung P.3).
#[derive(Clone, Copy, Debug)]
struct Crossing {
    ci: usize,
    j: usize,
    at: f64,
    e0: f64,
    e1: f64,
    rate: f64,
    resolved: f64,
}

/// The nodes' slides' energy terms besides `e_node` (rung P.2, 1.3.1's
/// item 2; `Solver::commit`), each a running sum in joules: the stored
/// energy damped cords carried over their nodes (booked as damping), the
/// drag's work (inside `e_node`), a slide against its tension difference
/// past the solve's resolution (inside `e_node`), and the terms negative
/// within it (left to the balance).
#[derive(Clone, Copy, Debug, Default)]
pub struct NodeTerms {
    /// Damped cords: the slide's term less the node's loss, booked as damping.
    pub carried: f64,
    /// The node drag's work, `NODE_DRAG ds^2 / h` (inside `e_node`).
    pub drag: f64,
    /// Losses negative past the solve's resolution (in `e_node`).
    pub against: f64,
    /// Terms negative within it (left to the balance).
    pub unresolved: f64,
}

impl NodeTerms {
    fn add(&mut self, o: &NodeTerms) {
        self.carried += o.carried;
        self.drag += o.drag;
        self.against += o.against;
        self.unresolved += o.unresolved;
    }
}

/// The tendon arrays of one instant (`TendonSolver.tstate`), flat in
/// tendon.npz's order.
#[derive(Clone, Debug)]
pub struct TState {
    /// Time (s).
    pub t: f64,
    /// Coordinates.
    pub q: Vec<f64>,
    /// Their rates.
    pub v: Vec<f64>,
    /// The inner nodes' material coordinates.
    pub s: Vec<f64>,
    /// Their slide from the lay.
    pub slide: Vec<f64>,
    /// Every segment's tension.
    pub tension: Vec<f64>,
    /// Every segment's length.
    pub length: Vec<f64>,
    /// Every segment's rest length.
    pub rest: Vec<f64>,
    /// Every node's turn (K + 1 a cable).
    pub theta: Vec<f64>,
    /// Every drum's wound length.
    pub wound: Vec<f64>,
    /// The prescribed coordinates' drive force (N or N m).
    pub drive: Vec<f64>,
    /// The stops' forces.
    pub stop_force: Vec<f64>,
    /// The stops' gaps.
    pub stop_gap: Vec<f64>,
    /// The friction rows' forces.
    pub friction: Vec<f64>,
    /// The energy accounts, `ENERGY_KEYS`' order.
    pub energy: Vec<f64>,
    /// Every spring's force (N, positive stretched: `k (L - L0) + c
    /// dL/dt`), the scene's order (rung E.3; empty without springs).
    pub spring_force: Vec<f64>,
    /// Every spring's length (m), the scene's order (rung E.3).
    pub spring_length: Vec<f64>,
}

/// The run's counters (summary.md's line).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counters {
    /// Steps committed.
    pub steps: usize,
    /// Steps halved.
    pub halvings: usize,
    /// Newton iterations (each residual check counts one).
    pub newton_iters: usize,
    /// Newton directions found by the least-norm solve (`SINGULAR_PIVOT`).
    pub least_norm: usize,
    /// Steps accepted at float64's floor ([`crate::linalg::at_float_floor`];
    /// rung M.4a, the positions' part M.4b): Newton could not bring the
    /// residual under `newton_tol`, but every row was within `FLOOR_ULPS`
    /// times one double's reach of every quantity it depends on (the
    /// unknowns and the body positions).  At the smallest step the halving
    /// allows, since rung S.3 at any step a damped cord's stiffness
    /// sets (a taut cord's damping at least the step), and since rung H.3
    /// in a step the rescue solved above the floor.  Zero on every
    /// golden run.
    pub at_floor: usize,
    /// Steps split at the instant a damped segment came taut (rung P.1,
    /// 1.3.1's item 1: [`Solver::step`]).  A split step's two parts are
    /// counted once in `steps`, the clock's step they make up.
    pub splits: usize,
    /// Of `splits`, the steps split at a law's crest (rung Z.3,
    /// `Solver::law_split`): a step that carried a law's `q_a` across a
    /// crest and would seat its follower from below the far piece's line.
    /// summary.md says them apart from a damped segment's; zero on every
    /// run without a law.
    pub law_splits: usize,
    /// Steps the rescue solved (rung G.3, issue 0001: `Solver::rescue`):
    /// at the halving's floor, where the run would otherwise stop, and
    /// since rung H.3 above it while a rescue that solved has the run armed
    /// (`early`, part of this count).  Since
    /// rung H.2 a line of summary.md and `, N rescued` on the run's stdout
    /// line, both written only when it is not zero, so a run that never
    /// needs the rescue (every golden run) keeps every byte; each is also a
    /// `solver.rescue` event under `INVOLVE_TELEMETRY`.
    pub rescued: usize,
    /// Of those, the steps the rescue's third pass solved (rung G.3b:
    /// `Solver::smooth_newton`), where both of G.3's passes failed.  Said in
    /// `rescued`'s summary.md line (rung H.2), and only there; each is a
    /// `solver.rescue` event with `passes` 3 under `INVOLVE_TELEMETRY`.
    pub smoothed: usize,
    /// Of `rescued`, the steps the rescue solved before the halving's floor
    /// (rung H.3, 1.7.2: at `RESCUE_DEPTH` or deeper, within
    /// `RESCUE_ARMED` clock steps of a rescue that solved); each is a
    /// `solver.rescue` event whose `h` is over the floor's under
    /// `INVOLVE_TELEMETRY`.  Not written to summary.md or stdout apart from
    /// `rescued`, which it is part of; zero on every run that never needs
    /// the rescue.
    pub early: usize,
    /// Steps the regularized fallback solved (rung AI.2, 1.24.0's item 1:
    /// `Solver::regularize`): a leaf of the halving whose own solve and
    /// whose rescue both failed, where the run would otherwise stop ("the
    /// step does not converge"), solved again with every box-form friction
    /// row on the smooth law `f = -B v / sqrt(v^2 + v_t^2)` (`soft.rs`,
    /// `v_t = SOFT_CREEP / (lever T)`).  Its step is not the rigid answer:
    /// a stuck row creeps, at most `SOFT_CREEP` at its farthest point over
    /// the run while its load is within `1 / sqrt(2)` of its bound.  Each is
    /// a `solver.regularized` event under `INVOLVE_TELEMETRY`; zero on every
    /// run whose rigid step never fails at the floor (every golden run,
    /// every ladder case but the `soft_*` ones, every docs example: the
    /// guard test `regularized.rs`).
    pub regularized: usize,
    /// Steps solved again with no patch (rung AI.8, `Solver::patch_holds`): a step whose
    /// coplanar contacts were solved as one patch and whose solution left a member off the
    /// patch's plane (a face's border rounded) or the load's centre outside the members'
    /// hull (a tip about an edge).  0 in a run with no patch.
    pub patch_splits: usize,
    /// Steps solved again with a patch's member released (rung AI.8,
    /// `Solver::patch_holds`): its point carried past its face's border, its gap rounding the
    /// corner while the patch's other members hold the plane (#29's can leaving the shelf
    /// for the plate).  0 in a run with no patch.
    pub patch_releases: usize,
    /// Of `splits`, the steps split at the instant a loaded point reached its face's border
    /// (rung AI.9, `Solver::border_cross`).  0 in a run with no contact.
    pub border_splits: usize,
    /// Loaded points let go at their face's border where a step's start found them within
    /// `SPLIT_LEAST` of the scene's step of it (rung AI.9): the split's crossing, located.
    /// 0 in a run with no contact.
    pub border_crossings: usize,
    /// Loaded points let go over a whole step at the halving's floor (rung AI.9, the owner's
    /// ruling Q5 (a)'s fallback): the step did not converge and the crossing lay farther into
    /// it than the split could locate.  0 in a run with no contact.
    pub border_floor_releases: usize,
    /// Steps solved with a screw's thread reading its contacts' push of the
    /// step before (rung AM.10, attempt 3; GitHub #35, triage 0040,
    /// `Solver::lag_push`): at the halving's floor, where the step with
    /// the push a column of its own (`Solver::push_threads`), its rescue
    /// and its regularized step all failed and the run would otherwise
    /// stop.  A screw lowered through a closed contact past its thread's
    /// Painleve bound with the load's mass in it has no rigid step at a
    /// fine step; 1.23.1 to 1.26.0 read the push a step late everywhere
    /// and ran those steps.  Said on the run's stdout line and as a
    /// `solver.push_lagged` event under `INVOLVE_TELEMETRY`; since attempt 5
    /// also a line of summary.md and, at the first such step, a `push_lagged`
    /// event in events.csv (`Solver::push_lag_first`), both written only when
    /// it is not zero, as the other fallbacks' are; 0 in a run without a
    /// contact on a screw.
    pub push_lagged: usize,
}

/// The first step the halving floor's last try solved on the push of the step before (rung
/// AM.10, attempt 5: the run records it as it records its regularized steps, `SoftFirst`),
/// which the run's `push_lagged` event names.
#[derive(Clone, Debug, PartialEq)]
pub struct PushLagFirst {
    /// The step's end (s).
    pub t: f64,
    /// The step (s), at the halving's floor.
    pub h: f64,
    /// The screw's body and the contact pushing it (rung AM.10, attempt 6): of the contacts
    /// with an end on a thread's body and a normal force at the step before (the push the try
    /// reads, `Solver::contact_push`'s sum), the one with the largest, the first in the model's
    /// order where two are equal; where none had one there (a contact that opened at the step
    /// before), the same of the step solved; None where neither has one, so no contact is
    /// named that pushed nothing.
    pub pushed: Option<(String, String)>,
    /// `rigid` where the step solved on its rows as they are, `regularized` where it solved
    /// with its friction rows on the smooth law (`Solver::lag_push`).
    pub how: &'static str,
}

/// Where a reaction-read friction row's normal force comes from (rung
/// AA.4, 1.17.0; [`Solver::pin_normal`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PinNormalFrom {
    /// The joint's reaction of the last accepted step (the owner's ruling
    /// 2 (a)): every run's.
    LastStep,
    /// Solved within the step, by re-solving it at its own end's reaction
    /// until the loads stop moving ([`Solver::settle_in_step`]): rung
    /// AA.4's decision rule's measurement, test only.
    InStep,
}

/// Where a screw's thread reads its contacts' push from (rung AM.10,
/// attempt 3; `Solver::lag_push`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PushFrom {
    /// The step's own normal forces, a column on each contact's multiplier
    /// (`Solver::push_threads`): every step's.
    Step,
    /// The last committed step's (`Solver::contact_push`, 1.26.0's lag):
    /// the halving floor's last try only.
    LastStep,
}

/// What Newton's Jacobian takes for the turn of a ball's or a free body's step (rung AC.4,
/// 1.19.0's item 1; AC.0-derive section 5): the update `R1 = exp(h w1) R0` turns the body by
/// `h J_l(h w1) dw1` per change `dw1` of its rate, where a coordinate of its own moves `h dq1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TurnJac {
    /// `h J_l(h w1)`, the update's exact derivative: every run's (AC.0's decision rule 3).
    Jl,
    /// `h I`, a coordinate's of its own: the decision rule's measurement only, test only.
    Identity,
}

/// The tendon mode's solver for one scene (`TendonSolver`).
pub struct Solver {
    /// The model.
    pub model: Model,
    /// Time (s).
    pub t: f64,
    /// Coordinates.
    pub q: Vec<f64>,
    /// Their rates.
    pub v: Vec<f64>,
    /// Inner nodes' material coordinates.
    pub s: Vec<f64>,
    /// The same at the lay.
    pub s_lay: Vec<f64>,
    /// Stop forces.
    pub lam: Vec<f64>,
    /// Friction forces.
    pub ff: Vec<f64>,
    /// The runner block (rung K.3): each runner's z (m along its guide's
    /// axis from its point) and psi (rad, its turn since the lay); empty
    /// without a runner.
    pub rz: Vec<f64>,
    /// The runner block's change over the last committed step (the
    /// predictor's, as `ds`).
    drz: Vec<f64>,
    /// The coupling block (rung U.3): each coupling's multiplier at the
    /// last committed step, the force or torque on its body b (N, or N m on
    /// a hinge; the reaction `-rho` times it on a); empty without a
    /// coupling.
    pub lc: Vec<f64>,
    /// The loss block (rung U.4): each lossy coupling's friction force at
    /// the last committed step (`Eval::fl`); empty where every mesh is
    /// ideal.
    pub fl: Vec<f64>,
    /// The force each lossy coupling's loss was booked at over the last
    /// committed step (rung AF.4, 1.21.1's item 3; `Model::lossy`'s
    /// order): the loss row's `fl` on every step but a catch, where it is
    /// the mesh's slip force at the load the mesh passes net of the catch's
    /// impulse, the one that brings b and whatever b drives to speed
    /// (`Solver::loss_booking`), so the catch's impulse stays in
    /// `balance`.  The energy record's `slide`
    /// and `crate::run::LossBook` both book `-fl_book dq` on the loss's
    /// coordinate; empty where every mesh is ideal.
    pub fl_book: Vec<f64>,
    /// The loop block (rung W.3): each pin's two multipliers and each
    /// slot's one at the last committed step, the reaction along each row's
    /// direction ([`crate::loops::Loop::force`]); empty without a pin or a
    /// slot.
    pub lp: Vec<f64>,
    /// The contact block (rung Y.3): each contact's normal force at the
    /// last committed step (`Eval::lk`); empty without a contact.
    pub lk: Vec<f64>,
    /// The contacts' friction block (rung Y.4): each contact's two friction
    /// forces at the last committed step (`Eval::fk`); empty without a
    /// contact.
    pub fk: Vec<f64>,
    /// The law block (rung Z.3): each law's two multipliers at the last
    /// committed step (`Eval::ll`); empty without a law.
    pub ll: Vec<f64>,
    /// The laws' friction block (rung Z.4): each law's friction force at
    /// the last committed step (`Eval::lf`); empty without a law.
    pub lf: Vec<f64>,
    /// Each law's spells (rung Z.4): its open state at every committed
    /// step's end, its opens and closes counted there, and each spell's
    /// first step ([`LawWatch`]); empty without a law.
    pub law_watch: LawWatch,
    /// The coordinates the last committed step left free (rung AI.6: its `Ctx::free`; at the
    /// lay, every coordinate no table gives at t = 0), what a row's own gam ([`gam_row`]) is
    /// read over where a monitor reads a reach after the step ([`Solver::law_gam`],
    /// [`Solver::coupling_gam`]).
    free: Vec<usize>,
    /// The step's h the seated rows' references are moved at (rung AM.4, [`seated_gref`]): set
    /// by each attempt of a step before its rows are built, so a drifted seated gap's
    /// reference moves at most `newton_tol` times its row's own gam at the step being solved,
    /// a halved step's own.
    seat_h: f64,
    /// Each loaded row in a hold past `GAP_HOLD` at the committed step and the step's reach on
    /// it, for the attempt being solved (rung AM.4, `seat::Seat`, `Solver::seat_prepare`).
    seat: seat::Seat,
    /// Each contact's behind flag at the last committed pose (rung Y.3; Y.0
    /// 5.0, rule 3): set where its core is beyond the face's extent and
    /// more than `STOP_PAST` behind the face's plane, kept until the patch
    /// is clear of the face; empty without a contact.
    behind: Vec<bool>,
    /// Each contact's behind flag set at its face's border (rung AI.9, `border`): a loaded
    /// point let go there, its flag kept while the point is less than `STOP_PAST` in front of
    /// the plane; empty without a contact.
    rounded: Vec<bool>,
    /// The record's frozen point (rung Y.4, a test's switch only): each
    /// contact found at the step's start and its two material points carried
    /// with their bodies to q1, `MuJoCo`'s practice, against which the
    /// re-found point's Newton iterations are measured (Y.0's section 7).
    /// Never set outside `contact_tests`.
    pub(crate) frozen_contacts: bool,
    /// The step's patches (rung AI.8, [`patch`]): coplanar parallel-normal contacts on one
    /// body pair, found at each step's start; empty without them.
    patches: Vec<patch::Patch>,
    /// The contacts the step is solved again with open (rung AI.8, `Solver::patch_holds`): a
    /// patch's member whose point the step carried past its face's border, so that its gap
    /// rounds the border's corner while the patch's other members hold the plane.
    released: Vec<usize>,
    /// Each contact let go at a handover's crossing (rung AM.12, `Solver::keep_handed`): the
    /// depth (m) its face's corner may stand into the part the other face carries, the height
    /// of its face over the other's plane at the crossing; NaN where it was not, or where its
    /// gap has cleared since.  Empty without a contact.
    handed: Vec<f64>,
    /// The last committed step's strains, a cable each (the damping's
    /// rate).
    eps_prev: Vec<Vec<f64>>,
    /// Each spring's length at the last committed step (rung E.2): its
    /// damper's rate is the length's change over the step from it.
    spring_len: Vec<f64>,
    /// Each spring's unit direction at the last committed step (rung E.2,
    /// attempt 2): a step whose solution turns it by a quarter turn or more
    /// put the spring's ends through each other (`spring_crossed`).
    spring_dir: Vec<V3>,
    /// Each force law's length at the last committed step (rung AD.3): its
    /// damper's rate is the length's change over the step, as a spring's.
    force_len: Vec<f64>,
    /// Each force law's unit direction at the last committed step (rung
    /// AD.3): a step that reverses it stops the run, as a spring's.
    force_dir: Vec<V3>,
    /// The committed branch references, a cable each.
    refs: Vec<Refs>,
    /// The last evaluation's tangent points, a cable each (`_tan`).
    warm: Vec<Warm>,
    dv: Vec<f64>,
    ds: Vec<f64>,
    /// Each inner node's material offset (rung AF.5, 1.21.1's item 4): what
    /// the rezones of a closed cord's slipping wraps have added to its
    /// coordinate, so that `s + s_off` is the material at the wrap's marker
    /// while `s` stays the slip coordinate the node row reads (`ds = s1 -
    /// s`, the belt's slip over the pulley's surface).  0 everywhere until a
    /// closed cord's node slides; see [`Solver::rezone`].
    s_off: Vec<f64>,
    /// The rezones the last commit found, for the next step (rung AF.5).
    rezones: Vec<Rezone>,
    /// The strains a rezone set at this step's start, (cable, segment,
    /// strain): where the damping's work over the step starts from (its
    /// rate still from `eps_prev`, [`Solver::rezone`]); empty otherwise.
    eps_rezoned: Vec<(usize, usize, f64)>,
    h_last: f64,
    /// The energy accounts so far: in, node, damp, slide.
    pub e_in: f64,
    /// Dissipated at the nodes (J).
    pub e_node: f64,
    /// Dissipated in the cords' damping (J).
    pub e_damp: f64,
    /// Dissipated at the slides (J).
    pub e_slide: f64,
    /// What the nodes' slides moved out of the cords' books besides `e_node`
    /// (rung P.2: telemetry's `solver.node_terms` at the run's end).
    pub node_terms: NodeTerms,
    /// Kinetic plus elastic energy at the start (J).
    pub e0: f64,
    /// The prescribed coordinates' drive forces at the last step (None
    /// before the first: tstate's zeros).
    pub drive_force: Option<Vec<f64>>,
    /// Each coordinate's motor's own torque on its line at the last step
    /// (N m; 0 where it has no motor, and before the first step): the
    /// evaluation's `qm`, kept apart from [`Solver::drive_force`] because
    /// while a no-back holds the joint that reads the hold's reaction, and a
    /// motor's current is its own torque's (rung S.4, S.3's verifier's fault
    /// 1: L5's cycle with a current line read 1.2 A at duty 0 from the
    /// no-back's 0.186 N m).
    motor_own: Vec<f64>,
    /// Whether the floor's acceptance counts the body positions' reach
    /// ([`Solver::fixed_reach`], rung M.4b): always, but for the hidden test
    /// hook `INVOLVE_TEST_NO_POSITIONS_REACH` (set: not counted), by which
    /// an integration test shows a run that needs it (rung S.4, S.3's
    /// verifier's fault 2: 7 of the 300 stress cords at 1e-5 s stopped
    /// without it, and only a unit test held it; 9 since rung C.2's
    /// arithmetic; since rung AL.6's floor acceptance that cord runs without
    /// the reach, and the run shown is the same cord at ten times its `EA`,
    /// `a_stiff_cords_run_at_its_float_floor_needs_the_positions_reach`,
    /// rescued nowhere and stopped without the reach).  Unset, the rescue
    /// (rung G.3, `Solver::rescue`) is left out too: the hook shows the
    /// floor's own need of the reach, and the rescue would answer that
    /// run's step by other means.
    positions_reach: bool,
    /// Each body's thrust bearing normal force for the next step (N; by
    /// body index, 0 where it has none): the axial pull of the last
    /// committed step (`_thrust`, `THRUST_LAG`).
    thrust: Vec<f64>,
    /// The last committed evaluation.
    pub last: Eval,
    /// Each body's joint reaction force at the last committed step (rung
    /// AA.3, 1.17.0; the module `solver::reaction`): the force its parent,
    /// or the world, exerts on it through its joint (N, world), by body
    /// index; at the lay the statics.  Empty on a model that does not
    /// [`Model::reacting`], which computes none.
    pub reaction_force: Vec<V3>,
    /// Each body's joint reaction moment about its joint's point at the
    /// last committed step (N m, world; rung AA.3), as
    /// [`Solver::reaction_force`].
    pub reaction_moment: Vec<V3>,
    /// Each body's pin load for the next step (rung AA.4, 1.17.0; the
    /// owner's ruling 2 (a)): `[radial, axial]`, the sizes of the joint's
    /// reaction of the last accepted step across its axis and along it
    /// (N; by body index), the normal force of each friction row that
    /// [`crate::model::Fric::reacts`]: a hinge's bound `drag + mu
    /// pin_radius radial + mu radius axial`, a slide's `drag + mu radial`.
    /// At the lay the statics'.  Empty on a model that does not
    /// [`Model::reacting`].
    pub pin_normal: Vec<[f64; 2]>,
    /// Each universal joint's pin load about its second axis, `axis_b` at q, as
    /// [`Solver::pin_normal`]'s about its first (rung AC.6): the normal force of its row on
    /// `b`.  Zero on every other body; empty where [`Solver::pin_normal`] is.
    pub pin_normal_b: Vec<[f64; 2]>,
    /// Where the reaction-read friction rows' normal force comes from
    /// (rung AA.4): the last accepted step's, the product's path (the
    /// owner's ruling 2 (a)), or, for the decision rule's measurement only
    /// (no scene field), solved within the step.
    pub(crate) pin_normal_from: PinNormalFrom,
    /// The turn's derivative in Newton's Jacobian (rung AC.4): `J_l`, the product's path, or,
    /// for the decision rule's measurement only (no scene field), the identity.
    pub(crate) turn_jac: TurnJac,
    /// The counters.
    pub counters: Counters,
    /// Whether the step being solved is at the halving's floor (depth
    /// `HALVINGS`), where a Newton that stalls at float64's floor is
    /// accepted rather than stopping the run (rung M.4a, the
    /// counterweight's step; [`crate::linalg::at_float_floor`]).
    floor_ok: bool,
    /// The worst row of the last Newton that stalled at the halving's
    /// floor outside the rescue (rung AJ.1, [`Stall`]): cleared before each
    /// step's own solve in `Solver::step_in` and read there for the stop's
    /// message, "the step does not converge".  Set only where `floor_ok`, so
    /// a step above the floor never computes it.
    stall: Option<Stall>,
    /// Whether the step is being solved by the rescue, and which pass
    /// (rung G.3, `Solver::rescue`); `Rescue::Off` everywhere else.
    rescue: Rescue,
    /// The clock steps the run is still armed for (rung H.3,
    /// [`RESCUE_ARMED`]): set to `rescue_armed + 1` by a rescue that solved
    /// (the rest of its own clock step, and `rescue_armed` after it), counted
    /// down at each clock step's start ([`Solver::step`]), the rescue tried
    /// at [`RESCUE_DEPTH`] while it is not zero.  Zero until the run's first
    /// rescue, and always where `rescue_armed` is 0.
    armed: usize,
    /// The clock steps a solved rescue arms the run for: [`RESCUE_ARMED`];
    /// unit tests set it to 0 to run a case as 1.7.1 did (the third pass's
    /// guard, `a_smoothed_rescue_is_counted_and_written_with_its_third_pass`,
    /// and the arming's own test).
    pub(crate) rescue_armed: usize,
    /// Which measure a stalled step stands at its float floor by: rung AL.6's
    /// ([`Floor::Capstan`]), a coarse segment read through its nodes' capstan factor
    /// ([`Solver::coarse_segment`]) and the floor filter's acceptance where
    /// one is coarse ([`Solver::floor_accept`]).  Always that; the third
    /// pass's guard (`a_smoothed_rescue_is_counted_and_written_with_its_third_pass`)
    /// sets `Floor::Before` to run `handover_corner` as 1.25.0 did, since
    /// no ladder case reaches the rescue's third pass with AL.6's.
    pub(crate) capstan_floor: Floor,
    /// The smoothing of the rescue's third pass (rung G.3b,
    /// `Solver::smooth_newton`), in N: the `mu` of `smooth_max`, applied to
    /// every node row's two corners and every undamped segment's tension
    /// law; 0 (exact) everywhere else, and in every evaluation a step is
    /// committed from.
    smooth: f64,
    /// The active set of the last evaluation, written only in the rescue
    /// (rung G.3): a code per node row (stuck, sliding either way),
    /// segment (taut or not), stop (engaged or not) and friction row
    /// (stuck, slipping either way).  The rescue's search compares it.
    sig: Vec<u8>,
    /// Each cable's segments' lengths and rest lengths at the committed
    /// step before the last (rung S.1, a segment run out: their rates over
    /// the last step); empty before the first step.
    seg_prev: Vec<(Vec<f64>, Vec<f64>)>,
    /// Each cable's spans at the committed step before the last (rung
    /// S.1: a span passed through zero over the last step); empty before
    /// the first step.
    prev_spans: Vec<Vec<route::Span>>,
    /// Each cable's spans' references (rung S.2, S.1's verifier's fault 2):
    /// a span's direction and length at its longest so far, the length
    /// reset each time the span is longer than it; an end passing its node
    /// turns its span against it while the span is short.
    span_ref: Vec<Vec<(V3, f64)>>,
    /// The closed loops' singular watch (rung W.4, `loop_singular`):
    /// empty for a model without a pin or a slot.
    pub loop_watch: LoopWatch,
    /// The regularized friction law (rung AI.1, `soft`): Some in place of
    /// every box-form friction row's Coulomb box, None everywhere but the
    /// regularized fallback's solve (rung AI.2, `Solver::regularize`, which
    /// sets it for that one solve and clears it) and the unit tests' hook,
    /// `Solver::soft_for_test`.
    soft: Option<soft::Soft>,
    /// The run's duration T (s) the fallback's transition velocities are
    /// derived over (rung AI.2, `v_t = SOFT_CREEP / (lever T)`): set by
    /// `run::prepare`; 0 on a solver built without it, which the fallback
    /// takes as one scene step (`Solver::soft_span`).
    pub(crate) span: f64,
    /// The clock steps the run is armed for the fallback (rung AI.2,
    /// [`SOFT_ARMED`]): as `armed` for the rescue, set by a regularized step
    /// that solved and counted down at each clock step's start; zero until
    /// the run's first regularized step.
    soft_armed: usize,
    /// Each pushed thread reads its contacts' push of the last committed
    /// step (`contact_push`), 1.26.0's lag, instead of the step's own normal
    /// forces (rung AM.10, attempt 3, `Solver::lag_push`): set only for the
    /// floor's last try.
    push_from: PushFrom,
    /// What the regularized fallback did (rung AI.4, 1.24.0's item 2): its first step, its T
    /// and each friction row's creep, which summary.md and the run's
    /// `friction_regularized` event say; empty in a run that took none.
    pub soft_log: SoftLog,
    /// The first step solved on a thread's push of the step before (rung AM.10, attempt 5;
    /// `Counters::push_lagged` counts them): None in a run that took none.
    pub push_lag_first: Option<PushLagFirst>,
    /// Storage the evaluations reuse (rung AL.8, 1.26.0's item 3): never
    /// read for a value, only refilled ([`Store`]).
    store: Store,
}

/// What an evaluation leaves for the next one to refill (rung AL.8,
/// 1.26.0's item 3): AL.1's profile had r4's stroke spending 26.41 % of its
/// instructions in the allocator, about 400 blocks an evaluation, nearly
/// all of them a cable's Vecs (its route's, its segments', and the work
/// rows between) freed with the evaluation and allocated again at the next.
///
/// Storage only: every Vec taken from here is cleared and written as the
/// `vec![0.0; n]` or `collect` it replaces would write it, value for value
/// in the same order, so no bit of a run depends on what the store held
/// (the golden runs' digests hold that).  It holds at most one
/// evaluation's cables (`Solver::recycle` fills it only when empty), handed
/// back where today's code drops an evaluation it no longer reads and
/// taken by the next evaluation, so what it keeps is what the allocator
/// would have freed and given back between the same two points: the peak
/// heap does not rise (AL.8's record measures it on every budget scene).
/// The Newton matrix and its LU copy are not kept: they are n x n, and over
/// glibc's mmap threshold `calloc` maps zero pages it never writes, which a
/// reused buffer would have to clear by hand.  What it holds between
/// evaluations beyond the spare is one cable's rows, not a slot a cable: a
/// `RouteStore` a cable was 632 B a cable all run long, 3.56 MB (9.7e-4)
/// of the chain's peak at its stress size, against the scale test's 1e-3
/// agreement with `tests/fixtures/scale/at4gb.csv` (AL.8's record).
#[derive(Debug, Default)]
struct Store {
    /// The drums' Jacobians' rows, and the spare geometry of the cable
    /// being laid, set from `geo` for each call ([`route::RouteStore`]).
    route: route::RouteStore,
    /// A discarded evaluation's routes, one a cable; empty when none.
    geo: Vec<CableGeometry>,
    /// A discarded evaluation's segments, one a cable; empty when none.
    segs: Vec<Seg>,
    /// `evaluate`'s per-cable work rows, refilled cable by cable: the inner
    /// nodes' coordinates and every node's, the wound cord's `dL0/dq`, the
    /// strain rate, the drum-corrected N, the stretch ratio, the stiffness,
    /// `Gh`, and the segments' energies.
    inner: Vec<f64>,
    sn: Vec<f64>,
    dl0: Vec<f64>,
    epsd: Vec<f64>,
    nq_: Vec<f64>,
    lam_: Vec<f64>,
    kk: Vec<f64>,
    gh: Vec<f64>,
    el: Vec<f64>,
}

/// The steps from `t0` to `t_end` at the step `h` (rung S.1, the clock as
/// a count): `Some((n, last))`, `n` steps whose last is `last` long (the
/// others `h`), or `None` when `t_end` is not after `t0`.  The interval
/// is `n = round(span / h)` steps of exactly h when `n h` is the span to
/// within the clock's roundoff (a billionth of the span, and four doubles
/// of the larger time: the span is a difference of two times, each
/// rounded once); otherwise `n = ceil(span / h)` with the last step the
/// span less `(n - 1) h`.  So an output interval that the step divides,
/// as every scene's default does (1e-4 s into 1 / 100 s), has no
/// remainder step at all, however long the run.  A leftover under
/// `STEP_ABSORB` of h past `floor(span / h)` whole steps is the last of
/// those steps' own (rung S.2, S.1's verifier's fault 3): `floor(span /
/// h)` steps, the last up to 1 % longer than h, not a step of 1e-9 s.
#[must_use]
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a step count from round or ceil of a finite positive ratio, checked: `as` saturates; a frame interval's steps are capped by --max-steps"
)]
pub fn steps_to(t0: f64, t_end: f64, h: f64) -> Option<(usize, f64)> {
    let span = t_end - t0;
    if !(span > 0.0 && h > 0.0) {
        return None;
    }
    let r = span / h;
    if !r.is_finite() {
        return None;
    }
    let tol = 1e-9 * span + 4.0 * crate::linalg::ulp(t0.abs().max(t_end.abs()));
    let whole = r.round();
    if whole >= 1.0 && (span - whole * h).abs() <= tol {
        return Some((whole as usize, h));
    }
    let below = r.floor();
    if below >= 1.0 && span - below * h < STEP_ABSORB * h {
        let last = t_end - (t0 + (below - 1.0) * h);
        return Some((below as usize, last));
    }
    let n = r.ceil().max(1.0);
    let last = t_end - (t0 + (n - 1.0) * h);
    Some((n as usize, last))
}

/// Whether the node between segments `k - 1` and `k` of cable `c` holds
/// (its row `ds / gam`: it does not slide): both segments carry nothing and
/// one at least is slack, its route no longer than its cord (`eps <= 0`;
/// rung S.2, 1.3.0's item 1), unless the other is stretched along a
/// length the scene fixes (rung S.3, S.2's verifier's fault 1: its "hold
/// rule's remaining trap").  Elsewhere the capstan law, which with both
/// tensions zero is the node's drag alone (`NODE_DRAG ds / h`).
///
/// Before S.2 a node held wherever both tensions were zero, which a damped
/// cord's segments also are while stretched but shortening faster than
/// their damping lets them pull (`eps > 0`, `eps + damping eps' <= 0`).
/// With both so, the cord has to run over the node for each to relax as its
/// law says (a segment whose span a seated body fixes relaxes only by cord
/// fed to it), at a tension of the drag's size, `NODE_DRAG ds / h` (2e-8 N
/// at 0.2 m/s).  That root lies at the tension law's corner, and Newton's
/// full step reached it with both tensions exactly zero, where the held row
/// read `ds / gam` (0.63 N) for the drag's 2e-8 N: every step back from it
/// halved the residual, 30 iterations did not converge, and the halving
/// went to its floor (9 runs of the S.2 sweeps once the damping's rate was
/// fixed, the counterweight on its buffer unloading at 1.12 s among them).
///
/// With one segment slack the node holds: holding there is what a slack
/// side's cord, free to give, settles to, while the stretched side
/// shortens of itself (its body moving).  The exception (S.3): a stretched
/// segment between two nodes on bodies fixed in the world
/// ([`Cable::fixed_span`]) cannot shorten of itself (a wrap's arc aside),
/// so with its nodes held its strain all but stands still, its rate is
/// about zero and its tension `EA eps`, over zero: the held state has no
/// root, and the step's root is the cord running over the node at the
/// drag's tension, as above.  The S.2 verifier's two-via cords laid at rest
/// (a stretched middle segment between two fixed posts, each neighbour
/// slack, damping 0.02 s, step 1e-5 s) went round between the two for
/// every step's 30 iterations, and a via and a wrap the same (its stress
/// cord 11, thrown up at 0.1 s, its tension at the wrap 0 and 1.4 mN in
/// turn, at 0.1058 s).
/// Holding only between two slack segments everywhere (tried in S.2 and
/// again in S.3) closes that too, but halves steps of the counterweight
/// unloading over its sheave (`a_damped_cord_relaxing_over_a_node_runs`:
/// three; S.2's first try stopped it) and moves golden runs.
///
/// The node's two segments are `a` before it and `b` after it
/// ([`Cable::inner_nodes`]: an open cord's `k - 1` and `k`, a closed cord's
/// node 0's the last segment and segment 0; rung AB.4).
fn hold_row(c: &Cable, sg: &Seg, a: usize, b: usize) -> bool {
    if sg.p[a] > 0.0 || sg.p[b] > 0.0 {
        return false;
    }
    let slack = |j: usize| sg.eps[j] <= 0.0;
    let stuck = |j: usize| sg.eps[j] > 0.0 && c.fixed_span[j];
    (slack(a) && !stuck(b)) || (slack(b) && !stuck(a))
}

/// What the locate's solves found about the instant a segment comes taut
/// (rung P.2, P.1's verifier's fault 1; [`Solver::locate`]): `lo` the
/// latest slack-side point (instant, strain at most `resolved`; the step's
/// start until there is one) and `older` the one before it, `hi` the
/// earliest taut or failed one (its strain NaN where the solve failed; the
/// unsplit step's end until there is one), `taut` the latest taut point's
/// (instant, strain), `side` the last solve's (-1 slack, +1 taut or
/// failed), `past` the solves past the root since the last slack one,
/// `resolved` the crossing's (the strain a solve resolves, rung P.3) and
/// `tol` the bracket's width at which the instant is located (`SPLIT_TOL`
/// of the step).
struct Bracket {
    lo: (f64, f64),
    older: (f64, f64),
    hi: (f64, f64),
    taut: (f64, f64),
    taut_older: (f64, f64),
    side: i8,
    past: i32,
    short: i32,
    resolved: f64,
    tol: f64,
}

impl Bracket {
    fn new(h: f64, cross: &Crossing) -> Bracket {
        Bracket {
            lo: (0.0, cross.e0),
            older: (0.0, cross.e0),
            hi: (h, cross.e1),
            taut: (h, cross.e1),
            taut_older: (f64::NAN, f64::NAN),
            side: 0,
            past: 0,
            short: 0,
            resolved: cross.resolved,
            tol: SPLIT_TOL * h,
        }
    }

    /// A solve at `x` whose strain is `g` (NaN where it failed).  A failed
    /// solve is taken as past the root, as a taut one (the P.1 verifier's
    /// variant B): the first parts that failed in P.1 ended at the segment's
    /// rest length, the tension law's corner, and a stress cord's locate
    /// (`sc_216` at 0.198 s) failed on parts ending within 3e-7 of a step
    /// past the instant while every part before it solved.
    ///
    /// A strain at or under the one the solve resolves (`resolved`,
    /// `SPLIT_STRAIN newton_tol / EA`, the threshold [`Solver::crossing`]
    /// splits by) is slack (rung P.3, P.2's verifier's fault 2): a segment
    /// that reaches its rest length and is held there (P.2's verifier's two
    /// weights over a via with mu 0.3, `two_mu0.3_1e-05`) ends a first part
    /// at a strain of roundoff's size, +1.1e-15, and P.2's sign test took
    /// that as taut: eight back-off solves found no slack point, the
    /// crossing was left unsplit (`solver.unsplit`), and the other
    /// segment's locate in the same step ended at the cap with a bracket of
    /// 3.3e-4 of the step.
    fn add(&mut self, x: f64, g: f64) {
        if g <= self.resolved {
            self.older = self.lo;
            self.lo = (x, g);
            self.side = -1;
            self.past = 0;
            self.short += 1;
        } else {
            self.hi = (x, g);
            if g.is_finite() {
                self.taut_older = self.taut;
                self.taut = (x, g);
            }
            self.side = 1;
            self.past += 1;
            self.short = 0;
        }
    }

    /// The next estimate of the instant.  On the slack side the strain is
    /// the bodies' free motion over the first part, backward Euler's `q0 + x
    /// v0 + x^2 a` for a constant force, so a quadratic in the part's length
    /// fits it: through the step's start and the two latest slack points, or
    /// through the start, its rate there (the last step's, which ends at the
    /// velocity this one starts from) and the latest slack point.  Its root
    /// is the estimate, after a slack solve.  After a taut one, the taut
    /// side's own secant through its two latest points (rung C.2): the
    /// quadratic's points have not moved, so it would aim where the solve
    /// just landed past the contact (the P.3 verifier's second mechanism,
    /// predictions landing 5 to 50 resolutions past it twice over).  Where
    /// the slack side is flat (a segment a node holds at its rest length,
    /// its strain standing still until a kink: the verifier's first
    /// mechanism) the quadratic has no root and the secant is the estimate
    /// after a slack solve too.  A model whose root lies at or behind the
    /// point just found on its side returns that point, from which
    /// [`Bracket::offset`] steps off.  The taut side bends (the ramped
    /// damper pulling) and only bounds it: with no slack point past the start yet, the estimate
    /// is short of the bracket's taut end by four times the distance the
    /// latest taut point's strain would be at the slack side's mean slope
    /// (at least one tolerance, rung P.3), eight times farther at each taut
    /// or failed solve after (P.1's
    /// verifier's flat taut side: a taut point's strain 4e-9 lay 1.9e-3 of
    /// the step past the instant; S.2's counterweight `s2/10_pret_0.01`, its
    /// cord pretensioned and damped 0.01 s, failed every first part shorter
    /// than 0.04 of the step, so a back-off by a fixed share of the bracket
    /// can land where nothing solves), so a solve soon lands slack and the
    /// quadratic takes over.  Where none of these falls inside the bracket,
    /// its middle.
    fn predict(&self, cross: &Crossing) -> f64 {
        let (lo, hi) = (self.lo, self.hi);
        let inside = |r: f64| r.is_finite() && r > lo.0 && r < hi.0;
        // where e0 + b x + c x^2 reaches the strain the solve resolves (rung P.3: the slack side
        // ends there, `Bracket::add`), the root past zero of d + b x + c x^2 with d = e0 -
        // resolved < 0, in the form that keeps its digits where c is small: -2 d / (b + sqrt(b^2
        // - 4 c d))
        let d = cross.e0 - self.resolved;
        let root = |b: f64, c: f64| {
            let disc = b * b - 4.0 * c * d;
            (disc >= 0.0).then(|| -2.0 * d / (b + disc.sqrt()))
        };
        if lo.0 > 0.0 {
            let older = self.older;
            let quad = if older.0 > 0.0 {
                // divided differences through (0, e0), older, lo
                let f01 = (older.1 - cross.e0) / older.0;
                let f12 = (lo.1 - older.1) / (lo.0 - older.0);
                let c = (f12 - f01) / lo.0;
                root(f01 - c * older.0, c)
            } else if cross.rate > 0.0 {
                let c = (lo.1 - cross.e0 - cross.rate * lo.0) / (lo.0 * lo.0);
                root(cross.rate, c)
            } else {
                None
            }
            .filter(|&r| inside(r));
            // the taut side's own secant through its two latest points, where it reaches the
            // strain the solve resolves (rung C.2): first after a taut solve, whose point the
            // slack side's quadratic does not move; and where that quadratic has no root inside
            // (the slack side flat: a segment held at its rest length, its strain standing still
            // until the kink where it starts to pull)
            let secant = self.taut_secant();
            let (a, b) = if self.side > 0 {
                (secant, quad)
            } else {
                (quad, secant)
            };
            if let Some(r) = a.filter(|&r| inside(r)).or(b.filter(|&r| inside(r))) {
                return r;
            }
            // the preferred model's root at or behind the latest point on that point's side:
            // that point, from which the aim steps off by a share growing each solve on the same
            // side (`Bracket::offset`), so the bracket's other end is soon found
            match a.or(b) {
                Some(r) if self.side < 0 && r <= lo.0 => return lo.0,
                Some(r) if self.side > 0 && r >= hi.0 => return hi.0,
                _ => {}
            }
        } else if self.past > 0 {
            // the back-off's floor, one tolerance (rung P.3, P.2's verifier's fault 2): a taut
            // point's strain may be as small as the threshold, and the distance it gives then a
            // tiny share of the tolerance, so eight times farther each solve still lands taut; from
            // the floor the n-th solve backs off at least `tol 8^(n - 2)`, 0.26 of the step at the
            // eighth (P.3's `SPLIT_ITERS`; since C.2 the bracket's halving bounds it), against the first
            // estimate's largest error measured, 2.3 % of the step (rung P.1's sixty hangs)
            let away = (4.0 * self.taut.1 * self.taut.0 / -cross.e0).max(self.tol)
                * 8f64.powi(self.past - 1);
            let r = hi.0 - away;
            if inside(r) {
                return r;
            }
        }
        0.5 * (lo.0 + hi.0)
    }

    /// How far past the predicted root the next solve aims (rung C.2): a
    /// quarter of the tolerance toward the side the last solve did not land
    /// on, eight times farther for each solve after the first that landed on
    /// the same side, once there is a slack point past the start (with none
    /// the back-off in [`Bracket::predict`] grows instead).  A good prediction
    /// then closes the bracket in two solves (P.2's quarter tolerance), and a
    /// poor one on either side of a kink (the slack side flat, the taut side's
    /// secant from points far off) brackets the root within a few solves
    /// rather than creeping a quarter tolerance a solve.
    fn offset(&self) -> f64 {
        let n = if self.side > 0 { self.past } else { self.short };
        let grow = if self.lo.0 > 0.0 { (n - 1).max(0) } else { 0 };
        -0.25 * self.tol * f64::from(self.side) * 8f64.powi(grow)
    }

    /// Where the line through the two latest taut points reaches the strain
    /// the solve resolves (rung C.2), or None without two finite taut points
    /// or where the line does not rise toward them.
    fn taut_secant(&self) -> Option<f64> {
        let (a, b) = (self.taut_older, self.taut);
        if !(a.0.is_finite() && a.1.is_finite()) {
            return None;
        }
        // two points at one instant give no slope (not finite), refused with a falling one
        let slope = (b.1 - a.1) / (b.0 - a.0);
        (slope > 0.0 && slope.is_finite()).then(|| b.0 + (self.resolved - b.1) / slope)
    }
}

/// The locate's bisection rule (rung C.2; made its own type and its bound
/// derived from it in rung C.2b, C.2's verifier's fault 1;
/// [`Solver::locate`]): `before` the bracket's width before the last two
/// solves (the step's own, and none before the first).  Wherever the last
/// two solves did not together halve the bracket, the next is at its
/// middle.  So any three solves halve it at least once: after solve k the
/// bracket is at most half its width after solve k - 2, or solve k + 1
/// halves it, and in either case solve k + 1 ends at most half the width
/// solve k - 2 left (the step's own for k = 2).  After `3 n` solves it is at
/// most `h / 2^n` wide whatever the strain's shape, so `SPLIT_ITERS` solves
/// locate any instant to `SPLIT_TOL`.  Two aimed solves that each shrink
/// the bracket a little and together not quite by half can follow every
/// bisection, so one halving in three is all the rule promises (the
/// verifier's `locate/stall_rule.py`), and C.2's cap of 42, derived as one
/// in two, left 6.1e-5 of the step there.
///
/// Why not a rule that bisects after a single solve that did not halve the
/// bracket since it last halved (one halving in two, the cap 42 true): it
/// was built and measured in C.2b on the v1.5 sweeps and wastes the aimed
/// solves the common case closes with.  A solve aimed a quarter tolerance
/// past the predicted root narrows the bracket from one side only, often by
/// less than half, and the next aimed solve, from the other side, closes
/// it; bisecting in between restarts the predictions from the middle.  Over
/// the 3,288 splits the mean went from 6.7 solves to 11.1, the splits done
/// in four or fewer from 1,825 to 998, and the most from 37 to 40, three
/// short of its cap.  The rule as C.2 built it keeps every split's solves
/// and the cap follows from it.
struct Halving {
    before: [f64; 2],
}

impl Halving {
    fn new(h: f64) -> Halving {
        Halving {
            before: [f64::INFINITY, h],
        }
    }

    /// After a solve that left the bracket `width` wide: whether the next
    /// is at its middle (the last two solves did not together halve it).
    fn after(&mut self, width: f64) -> bool {
        let must = 2.0 * width >= self.before[0];
        self.before = [self.before[1], width];
        must
    }
}

/// A node's capstan factor, `e^(mu theta)`, with a wrap's angle held at zero
/// once the wrap has come off its circle (rung P.3, P.2's verifier's fault
/// 1).  A wrap's angle is the arc the cord lies on (`involve_geom::route`'s
/// `cap`), negative once the cord has left the circle (the `route_unwrap`
/// event's `wrap_deg < 0`), and the law ran with that: `e^(mu theta)` under
/// one (0.87 on the verifier's stress cord 9 at 0.2 s), so a sliding node
/// held the smaller tension on the side the cord came from and friction fed
/// energy in (`against` -2.1e-5 to -1.3e-2 J on 19 of the 300 stress cords).
/// A cord off its post does not touch it: the node carries the tension
/// through unchanged (`e` = 1: no friction, the drag's `NODE_DRAG ds / h`
/// alone), and the run goes on with its event as before.  A via's angle is
/// a bend, never negative.  A NaN angle stays NaN (a comparison, not
/// `f64::max`, which would turn it into a held zero).
fn capstan(mu: f64, theta: f64) -> f64 {
    let theta = if theta < 0.0 { 0.0 } else { theta };
    (mu * theta).exp()
}

/// The measure a stalled step stands at its float floor by
/// (`Solver::capstan_floor`, rung AL.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Floor {
    /// Rung AL.6's: a coarse segment read through its nodes' capstan factor,
    /// and the floor filter's acceptance where a segment is coarse.
    Capstan,
    /// 1.25.0's: the segment's own tension, every row at its own floor
    /// (unit tests only, to reach the rescue's third pass).
    #[cfg(test)]
    Before,
}

/// One closed cord's wrap rezoned after a step (rung AF.5,
/// [`Solver::rezone`]): its new marker angle, the material its coordinate
/// gains, and the elastic energy the remap released (the cable's total on
/// its first rezone, 0 on the rest).
#[derive(Clone, Debug)]
struct Rezone {
    cable: usize,
    node: usize,
    unknown: usize,
    tm: f64,
    rho: f64,
    released: f64,
    /// The cable's segments' strains after the remap, (segment, strain),
    /// on its first rezone (empty on the rest).
    strains: Vec<(usize, f64)>,
}

/// Whether an inner node slid over a step (rung AB.5's `route_slip`; rung
/// AF.5's rezone reads the same): its `ds` past the held row's resolution.
/// The node row holds a stuck node at `ds / gam` within `newton_tol` (N),
/// `gam` the smaller of its two segments' rest lengths over `EA` (the row's
/// own scale), so a node slid when `|ds|` is past `newton_tol gam`.
#[must_use]
pub fn node_slid(ds: f64, gam: f64, newton_tol: f64) -> bool {
    ds.abs() > newton_tol * gam
}

/// A coordinate with its rezones' offset (rung AF.5, [`Solver::rezone`]):
/// `s + off`, but `s` itself where the offset is exactly 0, so a node never
/// rezoned keeps its bits (`-0.0 + 0.0` is `+0.0`).
fn with_off(s: f64, off: f64) -> f64 {
    if off == 0.0 { s } else { s + off }
}

/// One node's slide's share of the energy accounts (rung P.2, 1.3.1's
/// item 2; [`Solver::commit`]): what it adds to `e_node` and to `e_damp`,
/// and its [`NodeTerms`], for a node of cable `c` between its segments `a`
/// and `b` ([`Cable::inner_nodes`], rung AB.4) sliding `ds` in a step of
/// `h`, its segments `sg`, the solve's tolerance `tol`.
///
/// What the slide moves out of the cords' books is the force conjugate to
/// the rest length (`n`: the elastic part's `Pel (1 + eps / 2)`, the
/// damping's `D (1 + eps)`) across the node times the cord slid (rung
/// T.1).  Of it, the node books the friction loss: for an undamped cord all
/// of it, the tension's work at the cord's speed less the strain energy
/// carried through, nonnegative under the law; for a damped one the same
/// with the tension in place of the elastic force, `P (1 + eps / 2)` across
/// the node, and at least the law's own, the tension difference times the
/// slide (the drag's work `NODE_DRAG ds^2 / h` in it).  A damped cord's
/// rest, `D eps / 2` across the node, is the stored energy the dampers hold
/// carried over the node between two segments of different strain: the
/// damping's (rung T.1's rule), and where a segment carries less than its
/// elastic part (relaxing faster than its damping lets it pull, P = 0 while
/// `EA eps` is over zero) all of it, as often given as taken.  P.1 booked it
/// all as `e_node`, which read -2.7e-6 J on a counterweight caught over a
/// frictionless sheave where the drag's work was 2.9e-9 J (trial 3's
/// finding 2; rung P.2, 1.3.1, "A node's energy term" in its `CHANGELOG.md`
/// section).
///
/// A term negative within the node row's resolution (its residual `tol`
/// times the slide) has the sign of the solve's roundoff and is left to the
/// balance.  A loss negative past it is booked as it is, under
/// `NodeTerms::against`: the cord slid against its tension difference.
/// Before rung P.3 a wrap come off did that (its angle negative, the law's
/// `e^(mu theta)` under one); [`capstan`] now holds its angle at zero.
fn node_slide(
    c: &Cable,
    sg: &Seg,
    (a, b): (usize, usize),
    ds: f64,
    h: f64,
    tol: f64,
) -> (f64, f64, NodeTerms) {
    let mut terms = NodeTerms {
        drag: NODE_DRAG / h * ds * ds,
        ..NodeTerms::default()
    };
    let moved = (sg.n[a] - sg.n[b]) * ds;
    let law = (sg.p[a] - sg.p[b]) * ds;
    let loss = if c.beta > 0.0 {
        let tension_form =
            (sg.p[a] * (1.0 + sg.eps[a] / 2.0) - sg.p[b] * (1.0 + sg.eps[b] / 2.0)) * ds;
        law.max(tension_form)
    } else {
        moved
    };
    let resolved = |x: f64| x >= 0.0 || -x > tol * ds.abs();
    let mut node = 0.0;
    if resolved(loss) {
        node = loss;
        if loss < 0.0 {
            terms.against = loss;
        }
    } else {
        terms.unresolved += loss;
    }
    let carried = moved - loss;
    let mut damp = 0.0;
    if c.beta > 0.0 && resolved(carried) {
        damp = carried;
        terms.carried = carried;
    } else {
        terms.unresolved += carried;
    }
    (node, damp, terms)
}

/// max(0, z) smoothed by `mu` (rung G.3b, the rescue's third pass): the
/// Chen-Harker-Kanzow-Smale function (z + sqrt(z^2 + 4 mu^2)) / 2 and its
/// derivative, in (0, 1).  Smooth for mu > 0, never under max(0, z), and
/// over it by at most mu (exactly mu at z = 0, the corner), so a node row or
/// a segment's tension smoothed by mu (in N) is off its exact law by at
/// most mu a corner.  At mu = 0 it is max(0, z) and its one-sided slope,
/// bit for bit (`z.max(0.0)`, 1 or 0), so the exact evaluation is the code
/// it was.
fn smooth_max(z: f64, mu: f64) -> (f64, f64) {
    if mu > 0.0 {
        let w = z.hypot(2.0 * mu);
        (0.5 * (z + w), 0.5 * (1.0 + z / w))
    } else {
        (z.max(0.0), if z > 0.0 { 1.0 } else { 0.0 })
    }
}

/// One double of a world point: `ulp` of its largest coordinate (rung M.4b's measure, a
/// position's reach in `Solver::fixed_reach`).
fn far_point(p: V3) -> f64 {
    crate::linalg::ulp(p[0].abs().max(p[1].abs()).max(p[2].abs()))
}

/// The coordinates' part of a gap row's resolution (rung AI.11b; GitHub #28's full scene,
/// exhibit 0032): each coordinate `q1_i` the gap's two points are posed from resolves to
/// one double, which moves the gap by `|J_i|` times it, so `sum_i |J_i| ulp(q1_i)` in
/// metres.  The found points' own double (`far_point`) does not hold it: a hinge turned
/// through tens of radians resolves its angle to `ulp(60)` = 7.1e-15 rad, 9.2e-17 m at a
/// 0.013 m lever, where the point's coordinates near 0.022 m resolve to 3.5e-18 m.  #28's
/// gear G2 had turned that far when its dog caught the Output (2.237 s), and the dog's
/// row, over its gam, stood at 1.5e-7 to 2.2e-7 N against a reach of 4 x 3.2e-8 N from the
/// points alone: refused at the floor at every depth, until the run stopped.  A coupling's
/// row has counted `ulp(q1)` since rung U.3.
fn coord_reach(jac: &[f64], q1: &[f64]) -> f64 {
    jac.iter()
        .zip(q1)
        .map(|(a, &q)| a.abs() * crate::linalg::ulp(q))
        .sum()
}

/// A contact's tangent row's code in the rescue's active set (rung Y.4; rung AM.9): 3 open
/// (`live` false: not engaged, or no bound) or null, a given row's slip at its given rate's
/// sign (`given`, its force's sign the opposite) 1 or 2 as a slip's, else 0 stuck or the slip's
/// 1 or 2 by its trial `tr`'s sign.
fn box_code(live: bool, given: Option<f64>, null: bool, tr: f64, bound: f64) -> u8 {
    match given {
        _ if !live => 3,
        Some(w) => 1 + u8::from(w < 0.0),
        None if null => 3,
        None if tr.abs() <= bound => 0,
        None => 1 + u8::from(tr > 0.0),
    }
}

/// A contact's tangent row's given rate (m/s; rung AM.9, GitHub #36): `J_t . v1` over the
/// prescribed coordinates `presi` alone, where one of them moves the row by more than `zero`
/// (`NULL_ROW` of the normal row's scale, the free columns' own test), else None: a row no
/// coordinate moves (a lever's tip along its own axis, its driven hinge's column at roundoff)
/// is not a given one.  The free columns are left out of the rate: a row that reaches them
/// above `zero` is not null and never asks, and below it their leak is no rate, so a drive
/// held still reads exactly 0, as a joint's given rate does (rung AF.3).
fn given_rate(jt: &[f64], presi: &[usize], v1: &[f64], zero: f64) -> Option<f64> {
    presi
        .iter()
        .any(|&i| jt[i].abs() > zero)
        .then(|| presi.iter().map(|&i| jt[i] * v1[i]).fold(0.0, |s, x| s + x))
}

/// A contact's gap's resolution at its evaluation, in metres (rung AI.11b): one double of
/// each found point (rung Y.3's reach) and each coordinate's one double times the gap's
/// rate on it ([`coord_reach`]).  What `Solver::fixed_reach` divides by the row's gam, and
/// `Solver::coarse_gap_rows` holds against `newton_tol`.
fn contact_reach(ev: &Eval, c: &ContactEval) -> f64 {
    far_point(c.gap.pa) + far_point(c.gap.pb) + coord_reach(&c.j, &ev.q1)
}

/// The global compliance at the step h: `h^2 / mmax`, mmax the largest
/// generalized mass over every coordinate (rung U.3).  Since rung AI.6
/// (1.24.0's item 8, bin (a), GitHub #17) only the fallback of [`gam_row`]
/// for a row that moves no free coordinate (no column, so nothing it
/// scales), and the default the energy walk's and the tests' bounds quote.
fn gam_of(m: &[f64], h: f64) -> f64 {
    let mmax = m
        .iter()
        .copied()
        .fold(f64::NEG_INFINITY, f64::max)
        .max(1e-12);
    h * h / mmax
}

/// A row's own compliance at the step h (rung AI.6, 1.24.0's item 8, bin
/// (a); GitHub #17, triage 0021): `h^2 / m_row`, `m_row` the mass the row
/// moves, in the row's own units (kg for a gap in metres, kg m^2 for a
/// coupling's or a law's d in radians): over the free coordinates the row's
/// Jacobian `j` reaches, the one it moves most (`|J_i|` the largest, to
/// rounding), its mass seen along the row, `m_i / J_i^2`, the larger where
/// two move it alike (a stop between two slides: the heavier).  A free body's
/// three shifts are one coordinate here, and a ball's or a free body's three
/// turns another (`group`, [`coord_groups`]): their `|J|` is the triple's
/// length and their mass along the row `1 / sum(J_i^2 / m_i)`, so a contact's
/// gam on a free body does not change with how the world's axes cut its
/// normal (`soft_cup`'s invariance tier: read coordinate by coordinate, its
/// rotated scene's disc took a third of its mass and ran without the
/// fallback the scene as written needs).  `m` is each coordinate's train mass
/// ([`Solver::train_masses`]: its own, and through a mesh without backlash
/// what it drives).  A coordinate the step gives (a
/// table, a held no-back) is no mass of the row's: the row's force does not
/// move it.  A row that moves no free coordinate has no column and keeps
/// [`gam_of`].
///
/// Read by the stops', couplings', loops', contacts' and laws' rows, by each
/// one's engagement test where a friction row or the booking reads it, by
/// `Solver::fixed_reach`, and by the monitors' reach on a law
/// ([`Solver::law_gam`]) and a coupling ([`Solver::coupling_gam`]), so the row
/// and what is said of it cannot part (U.3's reason for one function).
///
/// Until 1.23.1 every row took `h^2 / max(m)` over every coordinate,
/// prescribed or free, kg and kg m^2 mixed: #17's gears (8.5e-7 kg m^2) beside
/// a 0.0148 kg slide a table held still had coupling rows 17,000 times
/// stiffer than their own coordinates make them, and Newton's `newton_tol`
/// asked a band's seat to be 17,000 times finer than its own row resolves (the
/// step halved to the floor; on 1.24.0's fallback it regularized 58 steps
/// that had a rigid answer).  Why the mass seen along the row and not the
/// coordinate's mass alone (AI.0's probe): a loop's row is a gap in metres on
/// hinges whose mass is kg m^2, so the probe took a 0.1 m link's 3.3e-5 kg m^2
/// for 3.3e-5 kg, a row 100 times too soft, and `toggle_clamp`'s Newton
/// crept at the jaw's table's corner (the line search's merit no longer led
/// by the loop's rows, the direction leaving out the loop force's turn with
/// q).  Why the coordinate it moves most and not the Delassus diagonal
/// `1 / sum(J_i^2 / m_i)` (`MuJoCo`'s and SAP's per-row scale): on a stop
/// between two slides that is their reduced mass, lighter than either, and
/// moves every mk2 golden whose finger's stops engage, where the heavier
/// moves only the runs AI.0 named.  Why the train: `coupling_catch_loss`'s
/// train (the sash on a mesh with backlash, an 8 kg wheel behind it on one
/// without) caught with the sash's own 1e-5 kg m^2 put the band's switch,
/// `phi - gam lc`, tens of radians past its edge at the catch's force, and
/// the step regularized.
fn gam_row(
    (mass, group): (&[f64], &[usize]),
    h: f64,
    free: &[usize],
    jac: impl Fn(usize) -> f64,
) -> f64 {
    // each group's |J|^2 and its inverse mass along the row, sum J_i^2 / m_i
    let mut groups: Vec<(usize, f64, f64)> = Vec::new();
    for &i in free {
        let ji = jac(i);
        if ji == 0.0 {
            continue;
        }
        let grp = group.get(i).copied().unwrap_or(i);
        let inv = ji * ji / mass[i].max(1e-12);
        match groups.iter_mut().find(|acc| acc.0 == grp) {
            Some(acc) => {
                acc.1 += ji * ji;
                acc.2 += inv;
            }
            None => groups.push((grp, ji * ji, inv)),
        }
    }
    let most = groups.iter().map(|x| x.1).fold(0.0, f64::max);
    let mrow = groups
        .iter()
        .filter(|x| most > 0.0 && x.1 >= (1.0 - ROW_TIE) * most)
        .map(|x| 1.0 / x.2)
        .fold(0.0, f64::max);
    if mrow > 0.0 {
        h * h / mrow.max(1e-12)
    } else {
        gam_of(mass, h)
    }
}

/// Each coordinate's group for [`gam_row`] (rung AI.6): a free body's three shifts one group,
/// a ball's or a free body's three turns another (each named by its first coordinate), every
/// other coordinate its own.
fn coord_groups(md: &crate::model::Model) -> Vec<usize> {
    let mut g: Vec<usize> = (0..md.nq()).collect();
    for b in &md.bodies {
        let c = &b.frame.coords;
        let shifts =
            (b.frame.joint == involve_geom::pose::Joint::Free).then(|| c.start..c.start + 3);
        for r in shifts.into_iter().chain(b.frame.turn_coords()) {
            for i in r.clone() {
                if let Some(x) = g.get_mut(i) {
                    *x = r.start;
                }
            }
        }
    }
    g
}

/// How alike two coordinates' `|J|` on a row must be for [`gam_row`] to read
/// both as the one the row moves most (rung AI.6): a relative 1e-9, many
/// roundings of a Jacobian's entry (the invariance tier's rotated scenes
/// carry 1e-16 on an exact 1), far under any lever a maker draws.
const ROW_TIE: f64 = 1e-9;

/// A coupling's row's compliance (rung AI.6): [`gam_row`] on its two
/// coordinates, b and a (the row's `J` is 1 on b and `-rho` on a, never 0).
fn gam_coupling(m: (&[f64], &[usize]), h: f64, free: &[usize], c: &crate::model::Coupling) -> f64 {
    gam_row(m, h, free, |q| {
        if q == c.b {
            1.0
        } else if q == c.a {
            -c.rho
        } else {
            0.0
        }
    })
}

/// A law's two rows' compliance (rung AI.6): [`gam_row`] on b, the
/// coordinate its rows hold to a's table (its gap `s (q_b - f(q_a))` is in
/// b's units, `J_b = s`), so its mass is b's; where the step gives b (a table
/// drives the follower), on a, the coordinate its force then moves.  Not the
/// line's slope on a: the two rows of a knot, and the monitor's reach, would
/// then each change with the piece the step is on.
///
/// A law with friction (rung AM.3: a `mu` above zero at its `point`, so a
/// friction row beside its two) takes [`gam_row`] on both its coordinates,
/// each read as moved by one unit of the row (the slope left out, as above),
/// so its tie rule takes the heavier of the two free ones' train masses,
/// `h^2 / max(m_a, m_b)`, as for a stop between two slides.  Why (GitHub #32,
/// triage 0037's recliner: its pawl's 1.8556e-5 kg m^2 under its back's 0.1456,
/// a row 7848 times softer than 1.23.1's): the pawl lifted by its lever
/// re-catches the back's tooth face, which is past its jam (`mu kappa |J_t[b]|`
/// = 0.15 x 454.9 x 0.04995 = 3.41: the face's friction at its bound turns the
/// row's push on the pawl around), and on b's mass the row failed there twice,
/// both times by its scale against its own friction row:
/// - at the catch, the law row's residual (g / gam, -0.055) was under the friction
///   row's at Newton's full step (10.8 N: its slip branch with the new multiplier
///   and f still 0), so the line search shrank every step to its shortest, and the
///   step halved to the floor and stopped;
/// - at the lift-off a step later, the band `gam lam` (5.389e-4 x 2.34 = 1.26e-3
///   rad) was wider than the gap the lever opened (1.35e-4), so the row read
///   engaged, Newton seated the pawl, and the friction row cycled at its bound.
///
/// The masses read along the row (the Delassus diagonal, 1.665e-5; the stuck
/// friction's Schur complement, 1.6e-4; a's through the steepest slope, 1.62e-4)
/// each left one of the two failing (AM.3's probes); on the heavier, 0037 runs as
/// on 1.23.1 (28001 steps, 1 halved, 19 law events; since rung AM.3c's catch rule,
/// [`slip_weff`], 28000 steps and none halved: the halving was its first catch, past
/// the jam, solved at half the step on the stick branch, which the rule reaches at
/// the step itself).  A law without friction has
/// no friction row to be weighed against and keeps b's: `law_pin_lay` (#25's pin
/// side, which `h^2 / max(m)` over the whole scene stopped at 1.40625e-5 s, and
/// whose wheel's train, through the carriage's rack, outweighs its type bar) and
/// `ratchet_hold` run as on 1.26.0, byte for byte.  This is not the global gam: a
/// stop's, coupling's, loop's and contact's rows keep their own, and a law reads
/// only its own two coordinates.  A law with friction between a turn and a shift
/// compares kg m^2 with kg here, as the reading of a where the step gives b
/// already did: the rows' gap is in b's unit and a's mass is not scaled into it.
fn gam_law(m: (&[f64], &[usize]), h: f64, free: &[usize], l: &crate::law::Law) -> f64 {
    if l.mu > 0.0 && l.point.is_some() {
        return gam_row(m, h, free, |q| if q == l.a || q == l.b { 1.0 } else { 0.0 });
    }
    let on = if free.contains(&l.b) { l.b } else { l.a };
    gam_row(m, h, free, |q| if q == on { 1.0 } else { 0.0 })
}

/// A law's slip branch's gap response (rung AM.3c, GitHub #32), over the law's two coordinates:
///
/// `W_eff = sum_i J_n[i] (J_n[i] + sgn mu kappa J_t[i]) inv[i]`,
///
/// `J_n` its engaged row's
/// Jacobian (`s (-f', 1)`, `Solver::law_jacobians`), `J_t` the slip's, `mu_kappa` the friction's
/// bound per unit multiplier, `sgn` the slip branch's (`f = sgn mu kappa lam`) and `inv[i]` each
/// coordinate's inverse mass (kg^-1 or (kg m^2)^-1).  The generalized force per unit multiplier on
/// that branch is `J_n + sgn mu kappa J_t`, so this is how fast the row's gap opens per unit of
/// it: at or below 0 a larger push closes the gap faster, and the branch has no answer with the
/// row pushing (Painleve's inconsistent slip; Genot and Brogliato 1999, Brogliato's *Nonsmooth
/// Mechanics*, chapter 5).  Of a face past its jam (`mu kappa |J_t[b]| > 1`, the design check's
/// `holding jam`) only the slip whose friction pulls b into the face is inconsistent: the other's
/// b term is `1 + mu kappa |J_t[b]|`.
fn slip_weff((jn, jt): ([f64; 2], [f64; 2]), mu_kappa: f64, sgn: f64, inv: [f64; 2]) -> f64 {
    (0..2)
        .map(|i| jn[i] * (jn[i] + sgn * mu_kappa * jt[i]) * inv[i])
        .sum()
}

/// Column k of one row of `dQ/dq` (a row of kqq) through the step's update (rung AC.4): the
/// entry itself for a coordinate of its own (`dq1 / dv1 = h`), and for a coordinate of a turn
/// (a ball's, a free body's; `turned`'s start t and `J_l(h w1)`, [`TurnJac`]) the row's turn
/// triple times `J_l`'s column, `sum_j row[t + j] J_l[j][k - t]` (`d theta1 / d w1 = h J_l`).
/// With no turn it is the entry, so every model of before reads the bits it read.
fn turn_col(row: &[f64], k: usize, turned: &[(usize, M3)]) -> f64 {
    for &(t, jl) in turned {
        if (t..t + 3).contains(&k) {
            let c = k - t;
            return row[t] * jl[0][c] + row[t + 1] * jl[1][c] + row[t + 2] * jl[2][c];
        }
    }
    row[k]
}

/// The largest |r| (NaN where any is NaN): Newton's convergence measure.
fn max_abs(r: &[f64]) -> f64 {
    r.iter().fold(0.0f64, |m, v| {
        if v.abs() > m || v.is_nan() {
            v.abs()
        } else {
            m
        }
    })
}

fn zeros(n: usize) -> Vec<f64> {
    vec![0.0; n]
}

/// `v` as `zeros(n)` would make it, in the storage it already has.
fn refill(v: &mut Vec<f64>, n: usize) {
    empty_for(v, n);
    v.resize(n, 0.0);
}

/// `v` cleared, with room for n: exactly n where it had less, as `zeros`,
/// `collect` and `clone` size a Vec (rung AL.8).  A `resize` or `extend` on
/// an empty Vec rounds its room up to four, and the store's Vecs, held a
/// step, then held more than the Vecs they replace: 5.8 kB (0.47 %) of
/// the cord chain's peak heap, its cords one segment each (AL.8's record).
fn empty_for<T>(v: &mut Vec<T>, n: usize) {
    v.clear();
    v.reserve_exact(n);
}

/// `dst` a copy of `src`, as `src.clone()` would make it, in the storage
/// `dst` already has (rung AL.8, [`empty_for`]'s room).
fn copy_into(dst: &mut Vec<f64>, src: &[f64]) {
    empty_for(dst, src.len());
    dst.extend_from_slice(src);
}

impl Solver {
    /// The solver for `model` at its lay (`TendonSolver.__init__` from
    /// the geometry on).
    ///
    /// # Errors
    ///
    /// The lay fails: a route that cannot be laid or a segment of non-positive rest length.
    #[expect(
        clippy::too_many_lines,
        reason = "one procedure, the fields in the struct's order then the lay; rung Z.3's laws at \
                  the pose took it past the limit by its line"
    )]
    pub fn new(model: Model) -> Result<Solver, Error> {
        let nq = model.nq();
        let q = lay_q(&model);
        let nc = model.cables.len();
        let mut sol = Solver {
            t: 0.0,
            v: zeros(nq),
            s: Vec::new(),
            s_lay: Vec::new(),
            lam: zeros(model.stops.len()),
            ff: zeros(model.fric.len()),
            rz: model.rz0.clone(),
            drz: zeros(model.rz0.len()),
            lc: zeros(model.couplings.len()),
            fl: zeros(model.lossy.len()),
            fl_book: zeros(model.lossy.len()),
            lp: zeros(model.loops.iter().map(crate::loops::Loop::rows).sum()),
            lk: zeros(model.contacts.len()),
            fk: zeros(2 * model.contacts.len()),
            ll: zeros(2 * model.laws.len()),
            lf: zeros(model.laws.len()),
            law_watch: LawWatch::default(),
            free: (0..model.nq())
                .filter(|&i| model.pres[i].is_none() || model.released(i, 0.0))
                .collect(),
            seat_h: model.h,
            seat: seat::Seat::default(),
            behind: vec![false; model.contacts.len()],
            rounded: vec![false; model.contacts.len()],
            handed: vec![f64::NAN; model.contacts.len()],
            frozen_contacts: false,
            patches: Vec::new(),
            released: Vec::new(),
            eps_prev: vec![Vec::new(); nc],
            spring_len: Vec::new(),
            spring_dir: Vec::new(),
            force_len: Vec::new(),
            force_dir: Vec::new(),
            refs: vec![Vec::new(); nc],
            warm: vec![Vec::new(); nc],
            dv: zeros(nq),
            ds: zeros(model.ns),
            s_off: zeros(model.ns),
            rezones: Vec::new(),
            eps_rezoned: Vec::new(),
            h_last: 0.0,
            e_in: 0.0,
            e_node: 0.0,
            node_terms: NodeTerms::default(),
            e_damp: 0.0,
            e_slide: 0.0,
            e0: 0.0,
            drive_force: None,
            motor_own: zeros(nq),
            positions_reach: std::env::var_os("INVOLVE_TEST_NO_POSITIONS_REACH").is_none(),
            thrust: vec![0.0; model.bodies.len()],
            last: empty_eval(),
            reaction_force: Vec::new(),
            reaction_moment: Vec::new(),
            pin_normal: Vec::new(),
            pin_normal_b: Vec::new(),
            pin_normal_from: PinNormalFrom::LastStep,
            turn_jac: TurnJac::Jl,
            counters: Counters::default(),
            floor_ok: false,
            stall: None,
            rescue: Rescue::Off,
            armed: 0,
            rescue_armed: RESCUE_ARMED,
            capstan_floor: Floor::Capstan,
            smooth: 0.0,
            sig: Vec::new(),
            seg_prev: Vec::new(),
            prev_spans: Vec::new(),
            span_ref: Vec::new(),
            loop_watch: LoopWatch::new(&model),
            soft: None,
            span: 0.0,
            soft_armed: 0,
            push_from: PushFrom::Step,
            soft_log: SoftLog::default(),
            push_lag_first: None,
            store: Store::default(),
            q,
            model,
        };
        // each coupling's band centred at the lay (the owner's ruling 3 (a)): q_b - rho q_a at t
        // = 0, a given coordinate at its table's value there
        for c in &mut sol.model.couplings {
            c.lay = sol.q[c.b] - c.rho * sol.q[c.a];
        }
        let (geo, joints, sleeves) = sol.geometry(&sol.q.clone(), &sol.rz.clone(), true);
        sol.refs = geo.iter().map(|g| g.refs.clone()).collect();
        sol.lay(&geo)?;
        sol.lay_springs(&joints)?;
        sol.lay_forces(&joints)?;
        let (q, v, s, lam, ff, rz) = (
            sol.q.clone(),
            sol.v.clone(),
            sol.s.clone(),
            sol.lam.clone(),
            sol.ff.clone(),
            sol.rz.clone(),
        );
        let h = sol.model.h;
        let ev = sol.evaluate(
            &q,
            &v,
            &s,
            &lam,
            &ff,
            &rz,
            h,
            0.0,
            Some((geo, joints, sleeves)),
            true,
        )?;
        sol.set_thrust(&ev);
        // the joints' reactions at the lay (rung AA.3): the statics, dp = dl = 0
        sol.set_reactions(&ev, None, h, 0.0);
        sol.e0 = sol.kinetic_at(&ev.joints) + ev.u;
        sol.last = ev;
        // the contacts at the scene's pose (rung Y.3): each flag from the pose alone (Y.0 5.0,
        // rule 3: beyond the extent and more than STOP_PAST behind the plane), then each
        // contact as a step's start reads it; none without a contact
        if !sol.model.contacts.is_empty() {
            let mut ck = sol.contact_evals(&sol.last.joints);
            for (flag, c) in sol.behind.iter_mut().zip(&ck) {
                *flag = !c.gap.inside && c.gap.h < -STOP_PAST;
            }
            sol.open_by_flag(&mut ck);
            sol.last.ck = ck;
            sol.last.lk.clone_from(&sol.lk);
            sol.last.fk.clone_from(&sol.fk);
        }
        sol.last.law = sol.laws_at(&sol.q); // the first step's g_ref reads them (rung Z.3)
        sol.law_watch = LawWatch::at_lay(&sol.last.law);
        let on = sol.law_contact_rows(&sol.last.joints, &sol.last.law, &sol.q, &sol.ll, None);
        sol.last.slip = sol.law_slips(&sol.last.joints, &sol.last.law, &on);
        sol.last.lf.clone_from(&sol.lf);
        sol.track_spans();
        Ok(sol)
    }

    /// Every cable's route at q (`_geometry`): from the committed branch
    /// (or chosen afresh at `init`) and the last evaluation's tangent
    /// points, which it replaces.
    fn geometry(&mut self, q: &[f64], rz: &[f64], init: bool) -> Geometry {
        let tree = &self.model.tree;
        let joints = tree.at(q);
        let kin = tree.kin(&joints);
        let nq = self.model.nq();
        let mut out = Vec::with_capacity(self.model.cables.len());
        let mut sleeves = Vec::with_capacity(self.model.cables.len());
        // a discarded evaluation's routes, cable by cable (rung AL.8, `Store`)
        let mut spare = std::mem::take(&mut self.store.geo).into_iter();
        for (ci, c) in self.model.cables.iter_mut().enumerate() {
            let (refs, warm) = if init {
                (None, None)
            } else {
                (Some(&self.refs[ci][..]), Some(&self.warm[ci][..]))
            };
            // in the storage a discarded evaluation left (rung AL.8, `Store`); a closed route
            // leaves its spare, dropped at the next cable's
            self.store.route.spare = spare.next();
            let mut cg = route::cable_geometry_in(
                &c.nodes,
                &kin,
                &joints.poses,
                nq,
                refs,
                warm,
                &mut self.store.route,
            );
            // a twisted segment (rung J.3, 1.9.0): its length, row and polyline the helix's, its
            // turns counted from the lay's coordinates (q at init) and its polyline's pieces
            // fixed there; a cable without one never comes here
            if let Some(st) = c.twist.as_mut() {
                if init {
                    st.twist.set_lay(q);
                }
                let [a, b] = st.twist.bodies;
                let tw = st.twist.eval(
                    &st.surface,
                    [&kin, &kin],
                    [&joints.poses[a], &joints.poses[b]],
                    [q, q],
                    nq,
                );
                if init {
                    st.pieces = tw.pieces();
                }
                cg.twisted(tw, st.pieces);
            }
            // a sleeve (rung K.3): its segments' lengths, rows, spans, pulls and polyline the
            // helices between its nodes' places, the runners' at the runner block's z and psi;
            // its turns counted from the lay's coordinates and its pieces fixed there
            let sev = c.sleeve.as_mut().map(|sl| {
                if init {
                    sl.set_lay(q);
                }
                let sev = sl.eval(&kin, &joints.poses, q, rz, nq);
                if init {
                    sl.pieces = sev.segs.iter().map(|sg| sg.helix.pieces()).collect();
                }
                sev.apply(&mut cg, &sl.pieces);
                sev
            });
            sleeves.push(sev);
            self.warm[ci].clone_from(&cg.warm);
            out.push(cg);
        }
        // a closed route's spare is not held past the evaluation
        self.store.route.spare = None;
        (out, joints, sleeves)
    }

    /// The rest lengths from the route at t = 0 (`_lay`): each segment's
    /// length over 1 + T0 / EA at its pretension, or the route's plus
    /// `slack` shared in proportion; the material coordinates from them;
    /// a drum's wound strain the laid strain of its segment.
    fn lay(&mut self, geo: &[CableGeometry]) -> Result<(), Error> {
        let mut s = Vec::new();
        for (i, (c, gc)) in self.model.cables.iter_mut().zip(geo).enumerate() {
            let k = c.k;
            let t0 = pretensions(i, c)?;
            let ell = &gc.ell;
            let mut l0: Vec<f64> = ell
                .iter()
                .zip(&t0)
                .map(|(l, t)| l / (1.0 + t / c.ea))
                .collect();
            if c.slack != 0.0 {
                let tot = pairwise_sum(ell);
                l0 = ell.iter().map(|l| l * (1.0 + c.slack / tot)).collect();
            }
            c.eps_w = gc.drums.iter().map(|d| (d.k, t0[d.j] / c.ea)).collect();
            let mut sn = Vec::with_capacity(k + 1);
            sn.push(0.0);
            let mut acc = 0.0;
            for l in &l0 {
                acc += l;
                sn.push(acc);
            }
            // the drum ends' offsets: s_0(q) = wound(q) / (1 + eps_w) at a start drum, s_K(q) =
            // S_tot - wound(q) / (1 + eps_w) at an end drum
            if let Some(d) = gc.drums.iter().find(|d| d.k == 0) {
                let w0 = d.wound / (1.0 + c.eps_w_at(0));
                for v in &mut sn {
                    *v += w0;
                }
            }
            c.stot = gc
                .drums
                .iter()
                .find(|d| d.k == k)
                .map(|d| sn[k] + d.wound / (1.0 + c.eps_w_at(k)));
            c.eps0 = ell.iter().zip(&l0).map(|(l, l0)| l / l0 - 1.0).collect();
            // a closed cord's every node is inner (rung AB.4): its n unknowns are sn[0..n], node
            // 0's at 0, and sn[n] the whole rest length (`route::s_nodes_closed`'s total); it has
            // no drum, so no offset, no wound strain and no stot.  An open cord's are sn[1..K]
            s.extend_from_slice(if c.closed { &sn[0..k] } else { &sn[1..k] });
            c.s_lay = sn;
        }
        self.s_lay = s.clone();
        self.s = s;
        self.eps_prev = self.model.cables.iter().map(|c| c.eps0.clone()).collect();
        Ok(())
    }

    /// Each spring's rest length from its ends at t = 0 (rung E.2): its
    /// `rest_length`, or its length there less its `preload` over its
    /// stiffness.  A spring laid with its ends at one point has no
    /// direction, and one whose preload leaves no rest length is no spring:
    /// both refused by name.
    fn lay_springs(&mut self, joints: &Joints) -> Result<(), Error> {
        let mut lens = Vec::with_capacity(self.model.springs.len());
        let mut dirs = Vec::with_capacity(self.model.springs.len());
        for sp in &mut self.model.springs {
            let (len, dir, l0) = spring_lay(sp, joints)?;
            sp.l0 = l0;
            lens.push(len);
            dirs.push(dir);
        }
        self.spring_len = lens;
        self.spring_dir = dirs;
        Ok(())
    }

    /// Each force law's length and direction at t = 0 (rung AD.3, 1.20.0),
    /// the damper's first committed length: one laid with its ends at one
    /// point has no line to act along (a magnet's gap of 0 is its two points
    /// together, which the step cannot hold: AD.2's verify, note 2), refused
    /// by name as a spring's is.  A bumper's free length L0 is set here
    /// (rung AD.4), as a spring's is: its `rest_length`, or the laid length
    /// plus `preload` / k (a push at the lay, the spring's preload with a
    /// push's sign).  A bumper given a `rest_length` longer than its laid
    /// length is laid compressed without a `preload`: its push at t = 0
    /// would be a force the scene does not state, so it is refused by name
    /// (goal-v1.20.0's item 2), as the design check's REFUSE says it.
    fn lay_forces(&mut self, joints: &Joints) -> Result<(), Error> {
        let mut lens = Vec::with_capacity(self.model.forces.len());
        let mut dirs = Vec::with_capacity(self.model.forces.len());
        for f in &mut self.model.forces {
            let (len, dir) = force_line(f, joints)?;
            let tol = lay_rounding(f, joints);
            if let PairLaw::Bumper { k, lay, l0, .. } = &mut f.law {
                *l0 = match *lay {
                    BumperLay::Preload(p) => len + p / *k,
                    BumperLay::RestLength(r) => {
                        // AD.4's attempt 2 (its verify's defect 1): the laid length is a
                        // difference of two world points, each `p + R x` rounded to a few eps
                        // of its terms' sizes, so a bumper stated touching (its rest length
                        // its laid length) comes out a few eps short or long depending on
                        // where in space it sits; a shortfall inside that rounding is a touch,
                        // not a compression, and builds with L0 = rest_length (its push at the
                        // lay ~ k eps |x|, nothing the scene left unstated). The refusal also
                        // prints the shortfall, so its two lengths never read equal.
                        if len < r - tol {
                            return Err(crate::refuse(
                                format!("{}.rest_length", f.at),
                                format!(
                                    "force law {}: a bumper laid compressed without preload ({} \
                                     m laid, {} m shorter than its rest_length {} m: give its \
                                     push at the lay as preload)",
                                    f.name,
                                    involve_scene::json::py_format_g(len, 6),
                                    involve_scene::json::py_format_g(r - len, 6),
                                    involve_scene::json::py_format_g(r, 6)
                                ),
                                "a bumper laid at or beyond its rest length, or its push at the \
                                 lay given as preload",
                                // the laid length to the last digit: a rest length the 6
                                // digits above round to it may still be over it
                                format!(
                                    "set `rest_length` to {len} m or less, or replace it with a \
                                     `preload` (N)"
                                ),
                            ));
                        }
                        r
                    }
                };
            }
            lens.push(len);
            dirs.push(dir);
        }
        self.force_len = lens;
        self.force_dir = dirs;
        Ok(())
    }

    /// The material coordinate at every node of cable c (`_s_nodes`), at
    /// the unknowns `s` and the rezones' offsets `off` (rung AF.5: only a
    /// closed cord's are ever other than 0).
    fn s_nodes(c: &Cable, gc: &CableGeometry, s: &[f64], off: &[f64]) -> Vec<f64> {
        let (mut inner, mut sn) = (Vec::new(), Vec::new());
        Self::s_nodes_into(&mut sn, &mut inner, c, gc, s, off);
        sn
    }

    /// [`Solver::s_nodes`] written into `sn`, the inner nodes' coordinates
    /// gathered in `inner` (both cleared first; rung AL.8, the store's rows).
    fn s_nodes_into(
        sn: &mut Vec<f64>,
        inner: &mut Vec<f64>,
        c: &Cable,
        gc: &CableGeometry,
        s: &[f64],
        off: &[f64],
    ) {
        // a closed cord (rung AB.4): node 0's coordinate once more at the end, the whole rest
        // length on, so segment n - 1's rest length is s_0 + L - s_(n-1).  Its wraps' material
        // at their markers is s + s_off (rung AF.5, [`Solver::rezone`]); an offset of exactly 0
        // is not added, so a belt that never slipped keeps its bits (-0.0 + 0.0 is +0.0)
        if c.closed {
            empty_for(inner, c.sidx.len());
            inner.extend(c.sidx.iter().map(|&i| with_off(s[i], off[i])));
            *sn = route::s_nodes_closed(inner, c.s_lay[c.k]);
            return;
        }
        empty_for(inner, c.sidx.len());
        inner.extend(c.sidx.iter().map(|&i| s[i]));
        let start = gc
            .drums
            .iter()
            .find(|d| d.k == 0)
            .map(|d| (d.wound, c.eps_w_at(0)));
        let end = gc
            .drums
            .iter()
            .find(|d| d.k == c.k)
            .map(|d| (d.wound, c.eps_w_at(c.k), c.stot.unwrap_or(0.0)));
        route::s_nodes_into(sn, inner, start, end, c.s_lay[c.k]);
    }

    /// Gravity, loads and motors on the coordinates at (q, v, t)
    /// (`_q_ext`): (Q, dQ/dv diagonal, `Q_motor`, `dQ_motor/dq` diagonal - a
    /// duty cap's slope).
    ///
    /// A motor's torque is the line `stall u - stall / w0 v`, u the duty
    /// (capped by angle, [`Model::duty_at`]); past the driver's
    /// `torque_limit` it is the limit, with no slope in v or q.
    #[expect(
        clippy::many_single_char_names,
        reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
    )]
    fn q_ext(
        &self,
        q: &[f64],
        v: &[f64],
        t: f64,
        joints: &Joints,
    ) -> (Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>) {
        let md = &self.model;
        let nq = md.nq();
        let poses = &joints.poses;
        let tree = &md.tree;
        let kin = tree.kin(joints);
        let mut qe = zeros(nq);
        for &bi in &md.dofs {
            let b = &md.bodies[bi];
            if tree.in_chain(bi) {
                continue;
            }
            let i = b.dof().unwrap_or(0);
            if b.is_slide() {
                qe[i] += b.mass * dot(md.g, b.frame.axis);
            } else if b.turn().is_some() {
                // a screw's weight along its axis and its moment about it, per metre of travel
                // (rung X.3): the column at its centre of mass dotted with m g
                let c = poses[bi].point(b.com);
                qe[i] += dot(b.frame.jac_col(c), scale(b.mass, md.g));
            } else {
                let d = matvec(&poses[bi].r, b.com);
                qe[i] += dot(
                    b.frame.axis,
                    involve_geom::num::cross(d, scale(b.mass, md.g)),
                );
            }
        }
        // gravity on a chain (rung M.4b): each body's weight at its centre of mass through every
        // coordinate that moves it (Jc^T m g), its own and its parents'; a fixed body carried
        // by a parent weighs on the parent's
        if tree.has_chains() {
            for b in md.bodies.iter().filter(|b| tree.in_chain(b.i)) {
                let w = scale(b.mass, md.g);
                let c = poses[b.i].point(b.com);
                kin.each_col(b.i, c, &mut |i, col| qe[i] += dot(col, w));
            }
        }
        for ld in &md.loads {
            if tree.in_chain(ld.body) {
                let f = ld.at(t);
                let x = poses[ld.body].point(ld.point);
                kin.each_col(ld.body, x, &mut |i, col| qe[i] += dot(col, f));
                continue;
            }
            let b = &md.bodies[ld.body];
            let Some(i) = b.dof() else { continue };
            let f = ld.at(t);
            let x = poses[ld.body].point(ld.point);
            // jac(b, x).T @ F: the one nonzero column dotted with F
            qe[i] += dot(b.frame.jac_col(x), f);
        }
        let mut dqv = zeros(nq);
        let mut qm = zeros(nq);
        let mut dqq = zeros(nq);
        for (i, m) in md.motor.iter().enumerate() {
            let Some(m) = m else { continue };
            // a motor on a screw turns it (the owner's ruling 4 (a), rung X.3): its speed is
            // the turn's rate k v, its torque tau on the turn is k tau on the travel, so its
            // line's slope on the travel's rate is k^2 its own (k the turn per metre)
            if let Some(k) = md.bodies[md.dofs[i]].turn() {
                let (u, _) = md.duty_at(i, m, t, q);
                let mut tau = m.stall * u - m.stall / m.w0 * (k * v[i]);
                let mut dt = -m.stall / m.w0 * k * k;
                if let Some(lim) = m.torque_limit
                    && tau.abs() > lim
                {
                    tau = lim.copysign(tau);
                    dt = 0.0;
                }
                qm[i] = k * tau;
                dqv[i] = dt;
                continue;
            }
            let (u, du) = md.duty_at(i, m, t, q);
            let mut tau = m.stall * u - m.stall / m.w0 * v[i];
            let (mut dt, mut dq_) = (-m.stall / m.w0, m.stall * du);
            if let Some(lim) = m.torque_limit
                && tau.abs() > lim
            {
                tau = lim.copysign(tau);
                dt = 0.0;
                dq_ = 0.0;
            }
            qm[i] = tau;
            dqv[i] = dt;
            dqq[i] = dq_;
        }
        (qe, dqv, qm, dqq)
    }

    /// The load on body `bi` at t, summed over the loads naming it, added
    /// to `f` in the scene's order (`Ftot = Ftot + self._load(ld, t)`).
    fn add_loads(&self, bi: usize, mut f: V3, t: f64) -> V3 {
        for ld in self.model.loads.iter().filter(|ld| ld.body == bi) {
            f = add(f, ld.at(t));
        }
        f
    }

    /// Each hinge thrust bearing's normal force for the next step
    /// (`_set_thrust`): the axial component of the cords', gravity's and
    /// the loads' force on the body at the committed evaluation `ev`, the
    /// loads read at the solver's time (`THRUST_LAG`: the bearing's normal
    /// force is the last committed step's axial pull, not the step's own -
    /// it depends on every cord's tension, and left out of the Jacobian it
    /// cost a Newton iteration a step; lagged, its error is the pull's
    /// change over one step times mu x radius).
    fn set_thrust(&mut self, ev: &Eval) {
        let md = &self.model;
        let mut thrust = std::mem::take(&mut self.thrust);
        for fr in &md.fric {
            let b = &md.bodies[fr.body];
            // a joint of more than one coordinate's rows read their reaction (rung AC.6)
            if fr.mu > 0.0 && !b.is_slide() && fr.thread.is_none() && fr.coord.is_none() {
                let f = self.add_loads(fr.body, add(ev.f3[fr.body], scale(b.mass, md.g)), self.t);
                thrust[fr.body] = dot(f, b.frame.axis).abs();
            }
        }
        self.thrust = thrust;
    }

    /// The contacts' push in each pushed thread's bound at the step's own
    /// normal forces `lk` (rung AM.10, 1.27.0's item 3; GitHub #35, triage
    /// 0040), the contacts found at q1 (`Eval::ck`): N = `n0` + sum over
    /// the contacts with an end on the screw of `lk` dN/dlk, dN/dlk = -(s
    /// nu . axis) / cos(lambda) + J[travel] sin(lambda) tan(lambda) (s +1
    /// on body a, -1 on b: the push's part along the axis in `F_z` and its
    /// generalised force on the travel in Q, as `contact_push` adds them);
    /// the bound `drag + mu_eff |N| / sin(lambda)`, its `dnf` and `dnfv`
    /// turned to N's sign (zero at N = 0, as `evaluate` leaves them), and
    /// each contact's column `mu_eff / sin(lambda) sign(N) dN/dlk`.  A
    /// contact whose normal is not found (an open one's NaN) has no column:
    /// its row holds `lk` at 0.
    fn push_threads(&self, ev: &mut Eval, lk: &[f64]) {
        let md = &self.model;
        let w = md.nq() + md.ns;
        let mut tpush = std::mem::take(&mut ev.tpush);
        for tp in &mut tpush {
            let fr = &md.fric[tp.row];
            let b = &md.bodies[fr.body];
            let Some(th) = &fr.thread else { continue };
            let (bdof, ax) = (fr.col(b), b.frame.axis);
            let mut n = tp.n0;
            tp.cols.clear();
            for (k, c) in md.contacts.iter().enumerate() {
                let side = if c.a == fr.body {
                    1.0
                } else if c.b == fr.body {
                    -1.0
                } else {
                    continue;
                };
                let (Some(ce), Some(&l)) = (ev.ck.get(k), lk.get(k)) else {
                    continue;
                };
                let dn = -side * dot(ce.gap.nu, ax) / th.cos + ce.j[bdof] * th.sin * th.tan;
                if !dn.is_finite() {
                    continue;
                }
                n += l * dn;
                tp.cols.push((k, dn));
            }
            let per = fr.mu * th.per_normal();
            ev.nf[tp.row] = fr.drag + per * n.abs();
            let sign = if n == 0.0 { 0.0 } else { 1.0f64.copysign(n) };
            // (signs, each exactly -1, 0 or +1: compared by their bits)
            if sign.to_bits() != tp.sign.to_bits() {
                // -1 where the push turned N's sign, 0 at N = 0 (no column, as `evaluate`'s)
                let turn = sign * tp.sign;
                for d in &mut ev.dnf[tp.row * w..(tp.row + 1) * w] {
                    *d *= turn;
                }
                ev.dnfv[tp.row] *= turn;
                tp.sign = sign;
            }
            for col in &mut tp.cols {
                col.1 *= per * sign;
            }
        }
        ev.tpush = tpush;
    }

    /// Whether a contact has an end on a screw whose thread has a friction
    /// row (rung AM.10, attempt 3): the bodies `push_threads` reads.
    fn pushes_thread(&self) -> bool {
        let md = &self.model;
        md.fric.iter().any(|fr| {
            fr.thread.is_some() && md.contacts.iter().any(|c| c.a == fr.body || c.b == fr.body)
        })
    }

    /// The screw a contact pushes and the contact pushing it, by their names, from the
    /// contacts' normal forces `lk` (rung AM.10, attempt 6, attempt 5's verifier's defect 1:
    /// the names the run's `push_lagged` event and summary.md line give): of the contacts with
    /// an end on a thread's body, those `contact_push` sums (a normal force not zero; an open
    /// contact carries none and is not named), the one with the largest and the thread's body
    /// it pushes, the first in the model's order where two are equal.  Attempt 5 named the
    /// first thread's body in the friction rows' order and the first contact with any end on
    /// it, open or closed, so an open contact listed before the pushing one was named, and of
    /// two pushed screws the first in order.  The largest push is the one whose mass the
    /// lagged try most takes out of a thread's normal (the try reads every pushed thread a step
    /// late at once).  None when no contact on a thread carries a force in `lk`.
    fn pushed_screw(&self, lk: &[f64]) -> Option<(String, String)> {
        let md = &self.model;
        let mut best: Option<(f64, usize, usize)> = None;
        for fr in md.fric.iter().filter(|fr| fr.thread.is_some()) {
            for (k, c) in md.contacts.iter().enumerate() {
                if c.a != fr.body && c.b != fr.body {
                    continue;
                }
                let Some(&l) = lk.get(k) else {
                    continue;
                };
                if l == 0.0 || !l.is_finite() {
                    continue;
                }
                if best.is_none_or(|(m, _, _)| l.abs() > m) {
                    best = Some((l.abs(), fr.body, k));
                }
            }
        }
        best.map(|(_, b, k)| (md.bodies[b].name.clone(), md.contacts[k].name.clone()))
    }

    /// The step of h ending at `t1` solved with each pushed thread reading
    /// its contacts' push of the last committed step (`contact_push`, no
    /// column: 1.23.1 to 1.26.0's lag) instead of the step's own normal
    /// forces (rung AM.10, attempt 3; GitHub #35, triage 0040): at the
    /// halving's floor, where the step with the push a column of its own,
    /// the rescue and (`in_soft`, where it was made) the regularized step all
    /// failed, rigid first and then regularized.  Past a thread's Painleve
    /// bound with the load's mass in it (a screw lowered through a closed
    /// contact with a ram heavier than `M*`, `docs/model.md`'s screw
    /// section) the step with the column has no answer at a fine step,
    /// and the run stopped where 1.26.0 ran it; with the push a step late
    /// the load's mass is out of the thread's normal for this step, which
    /// solves as 1.26.0's did.  Counted (`Counters::push_lagged`), its first
    /// step booked (`push_lag_first`, the run's summary.md line and
    /// `push_lagged` event), and a `solver.push_lagged` event under
    /// `INVOLVE_TELEMETRY`.
    ///
    /// # Errors
    ///
    /// A solve's error other than its not converging, as the rescue.
    fn lag_push(
        &mut self,
        h: f64,
        t1: f64,
        warm0: &[Warm],
        in_soft: bool,
    ) -> Result<Option<(Eval, Ctx)>, Error> {
        // the names booked if this step solves: the push the try reads (the last committed
        // step's, which the solve leaves as it is), read before the solve
        let before = self.pushed_screw(&self.lk);
        self.push_from = PushFrom::LastStep;
        self.warm = warm0.to_vec();
        self.floor_ok = true;
        self.stall = None;
        let r = self.solve(h, t1);
        self.floor_ok = false;
        self.stall = None;
        let mut res = match r {
            Ok(r) => r,
            Err(Error::Tendon(_)) => None,
            Err(e) => {
                self.push_from = PushFrom::Step;
                return Err(e);
            }
        };
        let mut how = "rigid";
        if res.is_none() && in_soft {
            how = "regularized";
            let r = self.regularize(h, t1, warm0, None);
            res = match r {
                Ok((r, _)) => r,
                Err(e) => {
                    self.push_from = PushFrom::Step;
                    return Err(e);
                }
            };
        }
        self.push_from = PushFrom::Step;
        if let Some((ev, _)) = &res {
            self.counters.push_lagged += 1;
            if self.push_lag_first.is_none() {
                // where no contact pushed a thread at the step before (the try then read no
                // push: a contact that opened there), the contact pushing it in the step solved
                let pushed = before.or_else(|| self.pushed_screw(&ev.lk));
                self.push_lag_first = Some(PushLagFirst {
                    t: t1,
                    h,
                    pushed,
                    how,
                });
            }
        }
        if crate::telemetry::on() {
            use crate::telemetry::{Val, event};
            event(
                "solver.push_lagged",
                "event",
                &[
                    ("t", Val::Num(self.t)),
                    ("h", Val::Num(h)),
                    ("how", Val::Str(how)),
                    ("solved", Val::Int(usize::from(res.is_some()))),
                ],
            );
        }
        Ok(res)
    }

    /// The push the contacts gave `body` at the last committed step (rung
    /// AJ.11, 1.23.1's item 10; GitHub #27, triage 0031): each contact
    /// with an end on it, its normal force `lk` along its normal at the
    /// last committed pose (`+lk nu` on body a, `-lk nu` on body b), summed
    /// as a world force, and the same forces' generalised force on the
    /// coordinate `dof` (`lk` times the contact's row there, as `J^T lk`
    /// enters the step's Q).  None when no contact with an end on the body
    /// pushes, so a scene without one adds nothing and its bits stay.
    ///
    /// The world slide's friction bound reads it (the force on the body, its
    /// part across the slide's axis), lagged one step as `THRUST_LAG`'s pull
    /// and the reaction rows' `pin_normal` are (the owner's ruling 2 (a) of
    /// 1.17.0: first order, no Jacobian column): a contact's normal is a
    /// multiplier of the step, and the bound in the step's own Newton would
    /// tie each friction row to it.  At the first step the last committed
    /// step is the lay, which solves no contact (`lk` zero there), so that
    /// step's bound reads no push.  The contact's own friction force (`fk`)
    /// is not read: item 10 names its normal.
    ///
    /// A screw's thread read it too from 1.23.1 to 1.26.0, its part along
    /// the axis in `F_z` and its row on the travel in Q.  Since rung AM.10
    /// (1.27.0's item 3; GitHub #35, triage 0040) the thread reads the
    /// step's own normal force instead, with the column the ruling kept out
    /// (`Solver::push_threads`, the owner's delegate revisiting the ruling
    /// for this fault): with a ram of 50 kg on a screw of 2.4 kg on its
    /// travel the lag fed itself, the bound following the last push and the
    /// push the bound with a gain over one, and the step cycled every few
    /// steps.  The slide's bound keeps the lag: no case shows it cycling,
    /// and its column would be on the norm of the force across the axis.
    /// The thread reads it once more in one place (rung AM.10, attempt 3):
    /// the halving floor's last try, `Solver::lag_push`, which solves a step
    /// the column could not (`PushFrom::LastStep` in the thread's branch of
    /// the evaluation) on this push of the step before, as 1.26.0 did, and
    /// counts it (`Counters::push_lagged`).
    /// On a screw held at rest the push of the step before is the step's
    /// own, which the unit test that holds this sum on both ends reads
    /// (`a_contacts_push_of_the_step_before_is_in_a_slides_and_a_threads_bound`).
    fn contact_push(&self, body: usize, dof: usize) -> Option<(V3, f64)> {
        let mut push = None;
        for (k, c) in self.model.contacts.iter().enumerate() {
            let sign = if c.a == body {
                1.0
            } else if c.b == body {
                -1.0
            } else {
                continue;
            };
            let (Some(ev), Some(&l)) = (self.last.ck.get(k), self.lk.get(k)) else {
                continue;
            };
            // an open contact carries none (and its normal may be the closed form's NaN where
            // no gap was found): nothing to add
            if l == 0.0 {
                continue;
            }
            let (f, q) = push.get_or_insert(([0.0; 3], 0.0));
            *f = add(*f, scale(sign * l, ev.gap.nu));
            *q += l * ev.j[dof];
        }
        push
    }

    /// A stop's gap, its Jacobian, and face b's point (`_stop_gap`).
    fn stop_gap(&self, k: usize, joints: &Joints) -> (f64, Vec<f64>) {
        let md = &self.model;
        let st = &md.stops[k];
        let (pa, pb) = (&joints.poses[st.a], &joints.poses[st.b]);
        let xa = pa.point(st.pa);
        let na = pa.dir(st.na);
        let xb = pb.point(st.pb);
        let g = dot(na, sub(xb, xa));
        let nq = md.nq();
        let mut jg = zeros(nq);
        // na @ (jac(b, xb) - jac(a, xb)): both bodies' velocity at face b's point (in a chain,
        // through every coordinate that moves it: a parent's cancels between the two; M.4b)
        let tree = &md.tree;
        let kin = tree.kin(joints);
        if tree.in_chain(st.b) {
            kin.each_col(st.b, xb, &mut |i, c| jg[i] += dot(na, c));
        } else if let Some(i) = md.bodies[st.b].dof() {
            jg[i] += dot(na, md.bodies[st.b].frame.jac_col(xb));
        }
        if tree.in_chain(st.a) {
            kin.each_col(st.a, xb, &mut |i, c| jg[i] -= dot(na, c));
        } else if let Some(i) = md.bodies[st.a].dof() {
            jg[i] -= dot(na, md.bodies[st.a].frame.jac_col(xb));
        }
        (g, jg)
    }

    /// Each contact at `joints` (rung Y.3; Y.0 section 5): its two patches
    /// carried into the world, its gap found in closed form
    /// ([`involve_geom::contact::gap`]), and the gap's row over the
    /// coordinates, `nu . (jac(a, pa) - jac(b, pb))` (Danskin's: the two
    /// found material points' relative velocity along the normal, through a
    /// chain's columns as the stop's), with `open` false and `column` the
    /// gap; [`Solver::open_by_flag`] sets those two.  Its friction frame and
    /// the frame's slip rows at the drawn point (rung Y.4).  Under the
    /// record's frozen point (`frozen_contacts`, a test's) each is found at
    /// the step's start instead and carried ([`Solver::carried`]).
    fn contact_evals(&self, joints: &Joints) -> Vec<ContactEval> {
        if self.frozen_contacts && !self.last.ck.is_empty() {
            let found = self.found(&self.last.joints);
            return self.carried(&found, joints);
        }
        self.found(joints)
    }

    /// A body's velocity at x along d, times sign, into j (a chained body's
    /// through every coordinate that moves x, as `stop_gap` takes it).
    fn along(
        &self,
        kin: &involve_geom::chain::Kin,
        at: (usize, V3),
        d: V3,
        sign: f64,
        j: &mut [f64],
    ) {
        let md = &self.model;
        let (body, x) = at;
        if md.tree.in_chain(body) {
            kin.each_col(body, x, &mut |i, c| j[i] += sign * dot(d, c));
        } else if let Some(i) = md.bodies[body].dof() {
            j[i] += sign * dot(d, md.bodies[body].frame.jac_col(x));
        }
    }

    /// Each contact found at `joints` ([`Solver::contact_evals`]).
    fn found(&self, joints: &Joints) -> Vec<ContactEval> {
        let md = &self.model;
        let nq = md.nq();
        let kin = md.tree.kin(joints);
        md.contacts
            .iter()
            .map(|c| {
                let a = c.pa.at(&joints.poses[c.a]);
                let b = c.pb.at(&joints.poses[c.b]);
                // the model compiles only the four pairs, so a gap always exists; a NaN gap
                // otherwise, which no Newton accepts
                let gap =
                    involve_geom::contact::gap(&a, &b).unwrap_or(involve_geom::contact::Gap {
                        g: f64::NAN,
                        nu: [f64::NAN; 3],
                        pa: [f64::NAN; 3],
                        pb: [f64::NAN; 3],
                        p: [f64::NAN; 3],
                        inside: false,
                        h: f64::NAN,
                    });
                let mut j = zeros(nq);
                self.along(&kin, (c.a, gap.pa), gap.nu, 1.0, &mut j);
                self.along(&kin, (c.b, gap.pb), gap.nu, -1.0, &mut j);
                let t = friction_frame(&joints.poses[c.a], c.e, gap.nu);
                let jt = t.map(|tj| {
                    let mut row = zeros(nq);
                    self.along(&kin, (c.a, gap.p), tj, 1.0, &mut row);
                    self.along(&kin, (c.b, gap.p), tj, -1.0, &mut row);
                    row
                });
                ContactEval {
                    gap,
                    j,
                    open: false,
                    column: gap.g,
                    t,
                    jt,
                    mu: c.mu,
                }
            })
            .collect()
    }

    /// The record's frozen point (rung Y.4, a test's switch; Y.0's section
    /// 7): each contact `found` at the step's start, its two found points
    /// and its drawn point carried with their bodies to `joints` as
    /// material points, its normal and frame held; the gap the start's plus
    /// the carried points' relative move along the held normal, each row at
    /// the carried points.
    fn carried(&self, found: &[ContactEval], joints: &Joints) -> Vec<ContactEval> {
        let md = &self.model;
        let nq = md.nq();
        let kin = md.tree.kin(joints);
        let p0 = &self.last.joints.poses;
        // a world point at the step's start, fixed in `body`, at `joints`
        let carry = |body: usize, x: V3| {
            let local = matvec(&transpose(&p0[body].r), sub(x, p0[body].p));
            joints.poses[body].point(local)
        };
        md.contacts
            .iter()
            .zip(found)
            .map(|(c, f)| {
                let mut e = f.clone();
                let (xa, xb) = (carry(c.a, f.gap.pa), carry(c.b, f.gap.pb));
                let moved = sub(sub(xa, f.gap.pa), sub(xb, f.gap.pb));
                e.gap.g = f.gap.g + dot(f.gap.nu, moved);
                e.column = e.gap.g;
                e.j = zeros(nq);
                self.along(&kin, (c.a, xa), f.gap.nu, 1.0, &mut e.j);
                self.along(&kin, (c.b, xb), f.gap.nu, -1.0, &mut e.j);
                let (pa, pb) = (carry(c.a, f.gap.p), carry(c.b, f.gap.p));
                e.jt = f.t.map(|tj| {
                    let mut row = zeros(nq);
                    self.along(&kin, (c.a, pa), tj, 1.0, &mut row);
                    self.along(&kin, (c.b, pb), tj, -1.0, &mut row);
                    row
                });
                e
            })
            .collect()
    }

    /// Each contact's behind flag applied to its evaluation (rung Y.3; Y.0
    /// 5.0, rule 3): with the flag `F` and `S` (the step started through:
    /// its gap at the step's start under `-STOP_PAST`) both the step
    /// start's, the pair is open where `F and (S or inside)`, inside the
    /// extent at q1, and (rung AI.9) a point let go at its border on either
    /// side of it, `F and R`; its column then reads `max(|g'|, -h)`.
    fn open_by_flag(&self, ck: &mut [ContactEval]) {
        for (k, c) in ck.iter_mut().enumerate() {
            let through = self.last.ck.get(k).is_some_and(|c0| c0.gap.g < -STOP_PAST);
            // (rung AI.9) a point let go at its border is open on either side of it: a corner
            // of no radius holds nothing, and its iterates cross the border both ways
            c.open = self.behind[k] && (through || c.gap.inside || self.rounded[k]);
            if c.open {
                c.column = c.gap.g.abs().max(-c.gap.h);
            }
        }
    }

    /// Contact k's held gap (rung Y.3), the stop's `g_ref`: its gap at the
    /// step's start where that is within `GAP_HOLD` of zero (and the pair
    /// not open by its flag there), else 0; and (rung AM.4, GitHub #38) a
    /// loaded contact's gap past `GAP_HOLD` in a hold (`seat::Seat`) brought
    /// back toward the band by at most the step's reach on the row
    /// ([`seated_gref`]), never snapped.
    fn contact_gref(&self, k: usize) -> f64 {
        self.last.ck.get(k).map_or(0.0, |c| {
            // a point let go at its border (rung AI.9) holds no gap
            if c.open || self.rounded[k] {
                return 0.0;
            }
            match self.seat.contacts.get(k) {
                Some(&r) if r.is_finite() => seated_gref(c.gap.g, true, r),
                _ => seated_gref(c.gap.g, false, 0.0),
            }
        })
    }

    /// Stop i's held gap, its `g_ref` (`Ctx::gref`): its gap at the last committed step where
    /// that is within `GAP_HOLD` of zero (a seated stop holding its roundoff gap), else 0; and
    /// (rung AM.4, GitHub #38) a loaded stop's gap past `GAP_HOLD` in a hold (`seat::Seat`)
    /// brought back toward the band by at most the step's reach on its row ([`seated_gref`]),
    /// never snapped.
    fn stop_gref(&self, i: usize) -> f64 {
        let g0 = self.last.g.get(i).copied().unwrap_or(0.0);
        match self.seat.stops.get(i) {
            Some(&r) if r.is_finite() => seated_gref(g0, true, r),
            _ => seated_gref(g0, false, 0.0),
        }
    }

    /// The contacts' friction rows (rung Y.4; Y.0's section 6): each
    /// contact's two, `f = clip(f - k v_t, -mu lk, mu lk)` in Alart and
    /// Curnier's form, the slide's clip with its bound `B = mu lk` on the
    /// same step's normal force, `k = m_eff / h` of the row's own direction:
    ///
    /// - **open** (`r = f`): the normal row not engaged at the iterate (or
    ///   open by its behind flag), or `B <= 0`; without it the stick branch
    ///   would hold a contact that does not touch at zero slip;
    /// - **given** (rung AM.9, GitHub #36): no free column above
    ///   [`NULL_ROW`] of the normal row's scale but a prescribed one above
    ///   it, and the rate the drives give it (`given_rate`) not zero: the
    ///   slip at that rate's sign, `r = f - B sgn`, `sgn = -sign(v_g)`, 1 on
    ///   f and `-sgn mu` on lk, as a joint's friction on a given coordinate
    ///   (rung AF.3): no stick to choose, the drive supplies it;
    /// - **null** (`r = f`): no free column above [`NULL_ROW`] of the
    ///   normal row's scale, and no given rate: the row moves nothing free
    ///   (the lever's tip's axis, or a drive held still), so its force is
    ///   zero, not undetermined (rung 5.2's slide);
    /// - **stick**, `|f - k v| <= B`: `r = k v`, columns `k J_t` on the free
    ///   rates (the frame's turn with q, and k's, left out, as the slide's
    ///   `u` turn is: the rows' error at a stuck v is zero);
    /// - **slip**: `r = f - B sign(f - k v)`, 1 on f and the bound's own
    ///   column `-sign mu` on lk (rung E.1's lesson, the lossy coupling's
    ///   `lc` column): the bound has no q column.
    ///
    /// The block is `(kb, x[kb..])`, the normal forces then the friction
    /// forces; its rows follow the normal rows.  Each row's branch joins the
    /// rescue's active set.
    #[expect(
        clippy::many_single_char_names,
        reason = "the symbols of the derivation it implements (Y.0 section 6: r, n, f, k, m, h)"
    )]
    #[expect(
        clippy::too_many_lines,
        reason = "one row's branches in the order the doc lists them; rung AM.9's given branch took it past the limit, and split, the branches would pass the row's locals between them"
    )]
    fn contact_friction_rows(
        &self,
        ev: &Eval,
        ctx: &Ctx,
        block: (usize, &[f64], &determined::Determined, &[bool]),
        out: (&mut [f64], &mut [f64]),
        sig: &mut Vec<u8>,
    ) {
        let (kb, xk, det, patch_on) = block;
        let (r, jm) = out;
        let n = r.len();
        let nk = ev.ck.len();
        let (lk, fk) = xk.split_at(nk);
        let (free, h) = (&ctx.free, ctx.h);
        let m = &self.model.m;
        let gams = self.geometric_gams(ev, h, free).1;
        let rescue = self.rescue != Rescue::Off;
        // each patch's pair at its load's centre and its members' shares (rung AI.8), and
        // whether it slides, its members' rows then each its own contact's (attempt 2)
        let slides: Vec<bool> = self
            .patches
            .iter()
            .zip(patch_on)
            .map(|(p, &on)| {
                self.patch_friction_rows(
                    p,
                    (ev, free, &ctx.presi, h, self.soft.is_some()),
                    (kb, nk, xk, on),
                    (&mut *r, &mut *jm),
                    rescue.then_some(&mut *sig),
                )
            })
            .collect();
        for (k, c) in ev.ck.iter().enumerate() {
            let patch = self.patches.iter().position(|p| p.members.contains(&k));
            if patch.is_some_and(|pi| !slides[pi]) {
                continue;
            }
            // the contact's normal row's own gam (rung AI.6), its engagement read as that row
            // reads it; a sliding patch's member's its patch's (rung AI.8)
            let gam = gams[k];
            let engaged = patch.map_or_else(
                || {
                    !c.open
                        && !self.released.contains(&k)
                        && c.gap.g - self.contact_gref(k) < gam * lk[k]
                },
                |pi| patch_on[pi],
            );
            let bound = c.mu * lk[k];
            let scale_g = free.iter().map(|&fi| c.j[fi].abs()).fold(1.0, f64::max);
            if let Some(sf) = self.soft {
                Self::soft_contact_pair(
                    (ev, ctx, sf),
                    (k, kb, engaged, scale_g, lk[k]),
                    fk,
                    (r, jm),
                    rescue.then_some(&mut *sig),
                );
                continue;
            }
            for (j, jt) in c.jt.iter().enumerate() {
                let row = kb + nk + 2 * k + j;
                let f = fk[2 * k + j];
                let null = !free.iter().any(|&fi| jt[fi].abs() > NULL_ROW * scale_g);
                // (rung AM.9, GitHub #36) a null row a prescribed coordinate moves, at a rate not
                // zero: its rate is given, read over the prescribed columns alone (the free ones'
                // sub-NULL_ROW leak would give a held drive a full bound at a noise sign)
                let slip_given = null
                    .then(|| given_rate(jt, &ctx.presi, &ev.v1, NULL_ROW * scale_g))
                    .flatten()
                    .filter(|&w| w != 0.0);
                // the row's effective mass along its tangent over the free coordinates it reaches,
                // each its generalised mass (the slide's gmass on a lone slide, J = 1)
                let inv: f64 = free
                    .iter()
                    .map(|&fi| jt[fi] * jt[fi] / m[fi].max(1e-12))
                    .sum();
                let kf = if inv > 0.0 { 1.0 / (inv * h) } else { 0.0 };
                let vr = (0..jt.len())
                    .map(|i| jt[i] * ev.v1[i])
                    .fold(0.0, |s, x| s + x);
                let tr = f - kf * vr;
                if rescue {
                    sig.push(box_code(
                        engaged && bound > 0.0,
                        slip_given,
                        null,
                        tr,
                        bound,
                    ));
                }
                if !engaged || bound <= 0.0 {
                    r[row] = f;
                    jm[row * n + row] = 1.0;
                } else if let Some(w) = slip_given {
                    // (rung AM.9, GitHub #36, triage 0041) a tangent the drives alone move, its
                    // rate given and not zero: the slip at the given rate's sign, f = -mu lk
                    // sign(w), as a joint's friction on a given coordinate (rung AF.3, issue
                    // 0008), with its bound's column on the normal's multiplier.  Its force
                    // enters qtot on the prescribed columns, so `commit`'s drive supplies it and
                    // the energy's `in` and `slide` book its work; no free row moves
                    let sgn = -(1.0f64.copysign(w));
                    r[row] = f - sgn * bound;
                    jm[row * n + row] = 1.0;
                    jm[row * n + kb + k] = -sgn * c.mu;
                } else if null {
                    r[row] = f;
                    jm[row * n + row] = 1.0;
                } else if det.contact(k, j) {
                    // a tangent whose rate the other active rows fix (rung AI.7,
                    // `Solver::determined`): the slip at its rate's sign, 0 at rest within the
                    // stick row's own acceptance
                    jm[row * n + row] = 1.0;
                    if self.determined_rest((kf, vr, det.contact_rest(k, j)), jt, &ev.q1, h) {
                        r[row] = f;
                    } else {
                        let sgn = -(1.0f64.copysign(vr));
                        r[row] = f - sgn * bound;
                        jm[row * n + kb + k] = -sgn * c.mu;
                    }
                } else if tr.abs() <= bound && !det.clamped(k, j) {
                    r[row] = kf * vr;
                    for (a, &fi) in free.iter().enumerate() {
                        jm[row * n + a] = kf * jt[fi];
                    }
                } else {
                    // a slip, or (rung AM.3b, `Solver::determined`'s second pass) a row clamped
                    // at its bound, at rest with its rate fixed by the kept rows: at its force's sign
                    let sgn = 1.0f64.copysign(if det.clamped(k, j) { f } else { tr });
                    r[row] = f - sgn * bound;
                    jm[row * n + row] = 1.0;
                    jm[row * n + kb + k] = -sgn * c.mu;
                }
            }
        }
    }

    /// Each contact's normal force at the last committed step (N; rung
    /// Y.3), the model's order: the force on a along the normal, on b
    /// against it.
    #[must_use]
    pub fn contact_force(&self) -> &[f64] {
        &self.lk
    }

    /// Each contact's friction force on its body a at the last committed
    /// step (N; rung Y.4), a world vector, `f1 t1 + f2 t2` (the owner's
    /// ruling 3 (a)); on b it is the opposite.
    #[must_use]
    pub fn contact_friction(&self) -> Vec<V3> {
        self.last
            .ck
            .iter()
            .zip(self.fk.chunks(2))
            .map(|(c, f)| add(scale(f[0], c.t[0]), scale(f[1], c.t[1])))
            .collect()
    }

    /// Each contact's drawn point at the last committed pose (m, world;
    /// rung Y.4, the owner's ruling 3 (a)): a's surface point nearest b on a
    /// face, the wall point in a bore ([`involve_geom::contact::Gap::p`]).
    #[must_use]
    pub fn contact_point(&self) -> Vec<V3> {
        self.last.ck.iter().map(|c| c.gap.p).collect()
    }

    /// Each inner node's material coordinate's change over the last
    /// committed step (m, `sidx`'s order; rung AB.5): zero before the
    /// first step.  The `route_slip` event's input
    /// ([`crate::run::route_slips`]).
    #[must_use]
    pub fn last_ds(&self) -> &[f64] {
        &self.ds
    }

    /// Each contact's gap at the last committed pose (m; rung Y.3), as its
    /// column reads it ([`ContactEval::column`]).
    #[must_use]
    pub fn contact_gap(&self) -> Vec<f64> {
        self.last.ck.iter().map(|c| c.column).collect()
    }

    /// Each contact at the last committed pose (rung Y.3).
    #[must_use]
    pub fn contacts_at(&self) -> &[ContactEval] {
        &self.last.ck
    }

    /// Hands a discarded evaluation's cables to the store (rung AL.8,
    /// `Store`): its routes and its segments, each kept only where the
    /// store's slot is empty (at most one evaluation's), the rest dropped
    /// with it.  Called where an evaluation is never read again: the
    /// iterate Newton moves past, a trial the line search replaces, the
    /// committed step's evaluation the next commit replaces.
    fn recycle(&mut self, ev: Eval) {
        let Eval { geo, segs, .. } = ev;
        if self.store.geo.is_empty() {
            self.store.geo = geo;
        }
        if self.store.segs.is_empty() {
            self.store.segs = segs;
        }
    }

    /// Frees the storage the evaluations reuse (rung AL.8, `Store`), for
    /// a caller that takes no more steps; a step after it allocates afresh
    /// and fills the store again, its bits the same either way.
    pub fn release_store(&mut self) {
        self.store = Store::default();
    }

    /// Everything at the end of a step (`_evaluate`): tensions, forces,
    /// and their derivatives over (q, s).  `geo` reuses an evaluation's
    /// route (the lay's); `first` is the lay's own (no strain rate).
    #[expect(
        clippy::too_many_arguments,
        reason = "a step's state (q, v, s, lam, ff), its h and t and the reused route: one call's inputs"
    )]
    #[expect(
        clippy::many_single_char_names,
        reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
    )]
    #[expect(
        clippy::too_many_lines,
        reason = "one procedure in the order of the original it ports; split, its parts would pass most of its locals between them"
    )]
    fn evaluate(
        &mut self,
        q1: &[f64],
        v1: &[f64],
        s1: &[f64],
        lam: &[f64],
        ff: &[f64],
        rz1: &[f64],
        h: f64,
        t1: f64,
        geo: Option<Geometry>,
        first: bool,
    ) -> Result<Eval, Error> {
        let (geo, joints, sleeves) = match geo {
            Some(g) => g,
            None => self.geometry(q1, rz1, false),
        };
        let nr = rz1.len();
        let md = &self.model;
        let (nq, ns) = (md.nq(), md.ns);
        let mut qc = zeros(nq);
        let mut kqq = zeros(nq * nq);
        let mut kqs = zeros(nq * ns);
        let mut kqr = zeros(nq * nr);
        let mut segs = Vec::with_capacity(md.cables.len());
        let mut u = 0.0;
        let mut f3 = vec![[0.0; 3]; md.bodies.len()];
        // per-cable work rows, kept in the solver's store and refilled per cable (rung R.8: the
        // allocator was a fifth of r4's run, then made once an evaluation; rung AL.8: kept
        // across evaluations); each is written in full before it is read
        let st = &mut self.store;
        let (lam_, kk, gh, el) = (&mut st.lam_, &mut st.kk, &mut st.gh, &mut st.el);
        // a discarded evaluation's segments, whose Vecs this one refills (rung AL.8, `Store`)
        let mut spare = std::mem::take(&mut st.segs).into_iter();
        for (ci, (c, gc)) in md.cables.iter().zip(&geo).enumerate() {
            let (k, ea, beta) = (c.k, c.ea, c.beta);
            let Seg {
                mut p,
                mut dpdq,
                mut dpds,
                mut n,
                mut eps,
                mut l0,
                mut d,
                ell: mut ell_,
                kk: mut kk_,
            } = spare.next().unwrap_or_default();
            Self::s_nodes_into(&mut st.sn, &mut st.inner, c, gc, s1, &self.s_off);
            let sn = &st.sn;
            route::rest_lengths_into(&mut l0, sn);
            if l0.iter().any(|&l| l <= 0.0) {
                let lmin = l0.iter().copied().fold(f64::INFINITY, f64::min);
                return Err(Error::Tendon(format!(
                    "tendon {}: a segment's rest length <= 0 ({} m)",
                    c.name,
                    involve_scene::json::py_format_g(lmin, 3)
                )));
            }
            let ell = &gc.ell;
            empty_for(&mut eps, ell.len());
            eps.extend(ell.iter().zip(&l0).map(|(l, l0)| l / l0 - 1.0));
            // The damping's strain rate is the cord's own: the rate of its stretch past its rest
            // length, max(eps, 0) (rung S.2, 1.3.0's item 1).  A slack segment's eps < 0 is
            // its route shorter than its cord, not a strain, so a segment coming taut in the step
            // has its rate from zero, (eps - max(eps_prev, 0)) / h, and its tension EA eps (1 +
            // beta / h) is zero at eps = 0 as it comes taut.  Before S.2 the rate was read from
            // the slack eps_prev too, so a segment just taut carried EA beta (0 - eps_prev) / h at
            // eps = 0+ and nothing at eps = 0-: a jump in P across the step's own unknowns.  A
            // node between that segment and a slack one then had no root (its sliding row's P
            // jumped from 0 to 5.3 N while its held row, both slack, read ds / gam = -0.36 N), and
            // the step failed at the halving's floor: the damped catch.  Taut at both ends of the
            // step (eps_prev > 0) the rate is the same as before.
            let epsd = &mut st.epsd;
            if first {
                refill(epsd, k);
            } else {
                empty_for(epsd, eps.len());
                epsd.extend(
                    eps.iter()
                        .zip(&self.eps_prev[ci])
                        .map(|(e, ep)| (e - ep.max(0.0)) / h),
                );
            }
            refill(&mut p, k);
            refill(&mut n, k);
            refill(&mut d, k);
            refill(lam_, k);
            refill(kk, k);
            // the rescue's third pass (rung G.3b) smooths an undamped segment's law at its slack
            // corner, P = EA max(eps, 0) by mu in N (`smooth_max`); a damped one's is exact
            let mu = if beta == 0.0 { self.smooth } else { 0.0 };
            for j in 0..k {
                if mu > 0.0 {
                    let (pj, wj) = smooth_max(ea * eps[j], mu);
                    p[j] = pj;
                    d[j] = 0.0;
                    n[j] = pj * (1.0 + eps[j] / 2.0);
                    lam_[j] = ell[j] / l0[j];
                    kk[j] = ea * wj / l0[j];
                    continue;
                }
                let raw = eps[j] + beta * epsd[j];
                let act = eps[j] > 0.0 && raw > 0.0;
                p[j] = if act { ea * raw } else { 0.0 };
                // the elastic part wherever the cord is stretched, the damping part the rest of P: a
                // stretched cord relaxing faster than its damping lets it pull (eps > 0, eps + beta
                // eps' <= 0) carries nothing - the damper takes its elastic part (D = -EA eps), and
                // the energy it held is booked as the damping's (rung T.1: without this the energy a
                // cord held when it went slack vanished from the accounts, 7.4e-6 J at one slack)
                let pel = if eps[j] > 0.0 { ea * eps[j] } else { 0.0 };
                d[j] = p[j] - pel;
                n[j] = pel * (1.0 + eps[j] / 2.0) + d[j] * (1.0 + eps[j]);
                lam_[j] = ell[j] / l0[j];
                kk[j] = if act {
                    ea * (1.0 + if first { 0.0 } else { beta / h }) / l0[j]
                } else {
                    0.0
                };
            }
            // the wound cord's rest length: its length over 1 + eps_w
            route::rest_length_dq_into(&mut st.dl0, gc, &c.eps_w);
            let dl0 = &st.dl0;
            // Gh = G - lam_ dL0: d(stretch ratio x L0)/dq; dP/dq = kk Gh
            refill(gh, k * nq);
            refill(&mut dpdq, k * nq);
            for j in 0..k {
                for a in 0..nq {
                    gh[j * nq + a] = gc.g[j * nq + a] - lam_[j] * dl0[j * nq + a];
                    dpdq[j * nq + a] = kk[j] * gh[j * nq + a];
                }
            }
            // dP_j / ds_i: L0_j = s_(j+1) - s_j; a closed cord's (rung AB.4) every segment has
            // both its nodes' unknowns, segment n - 1's L0 = s_0 + L - s_(n-1)
            // (`route::rest_length_ds_closed`: +1 at its end node, -1 at its start)
            refill(&mut dpds, k * ns);
            if c.closed {
                for j in 0..k {
                    for (t, &i) in c.sidx.iter().enumerate() {
                        let d = route::rest_length_ds_closed(j, t, k);
                        if d != 0.0 {
                            dpds[j * ns + i] -= kk[j] * lam_[j] * d;
                        }
                    }
                }
            } else {
                for j in 0..k {
                    if j + 1 < k {
                        dpds[j * ns + c.sidx[j]] -= kk[j] * lam_[j];
                    }
                    if j >= 1 {
                        dpds[j * ns + c.sidx[j - 1]] += kk[j] * lam_[j];
                    }
                }
            }
            // The cord wound on a drum is stretched too (frozen at eps_w, the strain it was laid
            // at): its elastic energy EA L0w eps_w^2 / 2 leaves with it as the drum pays out, so the
            // force conjugate to a drum segment's rest length is N + EA eps_w^2 / 2.  Without it the
            // drum's torque came out T r (1 - eps / 2) instead of the tension's moment T r (rung
            // T.1's first drum run: 7.4e-4 low at eps 1.5e-3).  A node's force (on s_k, the wound
            // length unchanged) does not carry it.
            let nq_ = &mut st.nq_;
            copy_into(nq_, &n);
            for dt in &gc.drums {
                let ew = c.eps_w_at(dt.k);
                nq_[dt.j] += ea * ew * ew / 2.0;
                u += ea * (dt.wound / (1.0 + ew)) * ew * ew / 2.0;
            }
            for a in 0..nq {
                let mut s_p = 0.0;
                let mut s_n = 0.0;
                for j in 0..k {
                    s_p += p[j] * gc.g[j * nq + a];
                    s_n += nq_[j] * dl0[j * nq + a];
                }
                qc[a] += -s_p + s_n;
            }
            // A twisted segment (rung J.3) enters as every segment does, its row of G the helix's
            // dP/dq, and its geometric term T d2P/dq2 is left out of the Jacobian as a span's is:
            // measured on the four twisted ladder cases at h, h/2 and h/4, the term cut Newton's
            // iterations by 0.33 % at h and removed no halving (the rung's rule kept it at 5 % or
            // a halving; its record has the table).
            // Kqq -= Gh^T (kk Gh); Kqs -= Gh^T dP/ds: each element's product summed over the
            // segments in order, then subtracted (rung C.2, `linalg::sub_tn_product`; from R.6 to
            // C.2 OpenBLAS's dgemm as NumPy's matmul made it)
            sub_tn_product(
                &mut kqq,
                k,
                nq,
                nq,
                0..nq,
                |j, a| gh[j * nq + a],
                |j, b| kk[j] * gh[j * nq + b],
            );
            // dPds is zero outside the cable's own nodes' columns (sidx, a contiguous range): with
            // Gh finite, only those columns change (rung R.8, a sixth of the product on mk2); a
            // non-finite Gh takes the whole product, NaN for NaN
            let cols = c.sidx.first().map_or(0..0, |&s0| s0..s0 + c.sidx.len());
            debug_assert!(c.sidx.iter().enumerate().all(|(t, &i)| i == cols.start + t));
            let cols = if gh.iter().all(|x| x.is_finite()) {
                cols
            } else {
                0..ns
            };
            sub_tn_product(
                &mut kqs,
                k,
                nq,
                ns,
                cols,
                |j, a| gh[j * nq + a],
                |j, i| dpds[j * ns + i],
            );
            // float(np.sum(np.where(eps > 0, EA L0 eps^2 / 2, 0))): NumPy's pairwise sum (rung R.6;
            // a plain running sum differs in the last bit from eight segments on)
            el.clear();
            el.extend((0..k).map(|j| {
                if eps[j] > 0.0 {
                    ea * l0[j] * eps[j] * eps[j] / 2.0
                } else {
                    0.0
                }
            }));
            u += pairwise_sum(el);
            // each span's force on its bodies along its direction, a twisted segment's along its
            // axis (rung J.3: `CableGeometry::pull`, the span's own u for every other)
            for sp in &gc.spans {
                let w = gc.pull(sp);
                f3[sp.body_a] = add(f3[sp.body_a], scale(p[sp.j], w));
                f3[sp.body_b] = sub(f3[sp.body_b], scale(p[sp.j], w));
            }
            // a sleeve's runner block in the cords' force (rung K.3): Q = -sum T_j dP_j/dq, so
            // dQ/d(rz) = -sum (kk_j dP_j/d(rz) dP_j/dq + T_j d(dP_j/dq)/d(rz)), dP/dq = c dS/dq + d
            // dphi/dq with dS/dq and dphi/dq free of the runner block (every hinge about u), so
            // the second term is T (dc dS/dq + dd dphi/dq), dc and dd c's and d's change
            if let Some(sev) = &sleeves[ci] {
                let r = sev.r;
                for (j, sg) in sev.segs.iter().enumerate() {
                    if sg.p <= 0.0 {
                        continue;
                    }
                    let (c, dd) = (sg.c(), sg.d(r));
                    let p3 = sg.p * sg.p * sg.p;
                    let rp = r * sg.phi;
                    for &(m, a, b) in &sg.rz {
                        let dp = c * a + dd * b;
                        let dc = rp * rp / p3 * a - sg.s * r * rp / p3 * b;
                        let ddd = -r * rp * sg.s / p3 * a + r * r * sg.s * sg.s / p3 * b;
                        for i in 0..nq {
                            let g = c * sg.ds_dq[i] + dd * sg.dphi_dq[i];
                            let dg = dc * sg.ds_dq[i] + ddd * sg.dphi_dq[i];
                            kqr[i * nr + m] -= kk[j] * dp * g + p[j] * dg;
                        }
                    }
                }
            }
            copy_into(&mut ell_, ell);
            copy_into(&mut kk_, kk);
            segs.push(Seg {
                p,
                dpdq,
                dpds,
                n,
                eps,
                l0,
                d,
                ell: ell_,
                kk: kk_,
            });
        }
        // The springs (rung E.2, 1.6.0): P = k (L - L0) + c (L - L_c) / h along the line between
        // their ends, L_c the committed length, so the damper's rate is the length's change over
        // the step, as a cord's strain rate is (none at the lay's evaluation), and its work a step
        // c dL^2 / h is never negative (`commit` books it).  Q = -P G, G = dL/dq = dir . (the
        // second end's velocity less the first's per unit rate), and dQ/dq = -(k + c / h) G^T G:
        // the geometric stiffness P d2L/dq2 left out of the Jacobian, never out of the force, as
        // the cords' is.  A spring pushes when compressed (P < 0), so unlike a cord it has no
        // slack side and no crossing to split a step at.  A scene without springs runs none of
        // this: its bits are what they were.
        let mut springs = Vec::with_capacity(md.springs.len());
        if !md.springs.is_empty() {
            let kin = md.tree.kin(&joints);
            for (si, sp) in md.springs.iter().enumerate() {
                let (xa, xb) = spring_ends(sp, &joints);
                let d = sub(xb, xa);
                let len = norm(d);
                if len.is_nan() || len <= 0.0 {
                    return Err(Error::Tendon(format!(
                        "spring {}: its length reached zero (its ends met)",
                        sp.name
                    )));
                }
                let dir = scale(1.0 / len, d);
                let mut g = zeros(nq);
                kin.each_vel(sp.a, xa, dir, &mut |i, x| g[i] -= x);
                if let Some(b) = sp.b {
                    kin.each_vel(b, xb, dir, &mut |i, x| g[i] += x);
                }
                let (damp, kk) = if first {
                    (0.0, sp.k)
                } else {
                    (sp.c * (len - self.spring_len[si]) / h, sp.k + sp.c / h)
                };
                let p = sp.k * (len - sp.l0) + damp;
                for a in 0..nq {
                    qc[a] -= p * g[a];
                    if g[a] != 0.0 {
                        for b in 0..nq {
                            kqq[a * nq + b] -= kk * g[a] * g[b];
                        }
                    }
                }
                let x = len - sp.l0;
                u += sp.k * x * x / 2.0;
                f3[sp.a] = add(f3[sp.a], scale(p, dir));
                if let Some(b) = sp.b {
                    f3[b] = sub(f3[b], scale(p, dir));
                }
                springs.push(SpringEval {
                    len,
                    p,
                    damp,
                    dir,
                    g,
                    kk,
                });
            }
        }
        // The force laws (rung AD.3, 1.20.0's item 1; AD.0-derive's section 3): each a force P
        // along the line between its two points, the spring's kernel unchanged (its ends, dir, G,
        // `qc -= P G`, `kqq -= kk G G^T`, f3), only P(L, L_dot), kk = dP/dL + (dP/dL_dot) / h and
        // the booking its kind's:
        // - a magnet pulls F(L) (the gap g = L, ruling 4 (a)), kk = dF/dg <= 0 (the step's first
        //   negative stiffness: the inertia's m / h^2 outweighs it at any step the scenes take),
        //   its potential U(L) in `u` (`elastic`, ruling 5 (a)), dU/dL = F so the record holds it
        //   as a state function; no damper;
        // - a damper pulls c (L - L_c) / h, kk = c / h (none on the lay's evaluation, as the
        //   spring's damper), nothing in `u`, its work c dL^2 / h booked in `commit` as the
        //   spring's damper's;
        // - a bumper (rung AD.4, AD.0-derive's section 3.3) is the spring's law gated on
        //   compression and clamped so it never pulls ([`bumper_law`]): its elastic k min(0, L -
        //   L0)^2 / 2 in `u` (convex and C1, so the walk holds it as a cord's), its damping share
        //   P - k (L - L0) booked in `commit`.  The step that strikes it (L_c >= L0 > L) is
        //   engaged whole, not split at L0: Newton reads the piece its iterate is on, and the
        //   residual is continuous across L0 (P is 0 on both sides of it at the damper's rate 0;
        //   at the strike's rate the force jumps by c dL/dt, the linear law's impact, which the
        //   piece's Jacobian sees from the first iterate past L0).
        // A scene without one runs none of this: its bits are what they were.
        let mut forces = Vec::with_capacity(md.forces.len());
        if !md.forces.is_empty() {
            let kin = md.tree.kin(&joints);
            for (fi, fl) in md.forces.iter().enumerate() {
                let (xa, xb) = force_ends(fl, &joints);
                let d = sub(xb, xa);
                let len = norm(d);
                if len.is_nan() || len <= 0.0 {
                    return Err(Error::Tendon(format!(
                        "force law {}: its length reached zero (its ends met)",
                        fl.name
                    )));
                }
                let dir = scale(1.0 / len, d);
                let mut g = zeros(nq);
                kin.each_vel(fl.a, xa, dir, &mut |i, x| g[i] -= x);
                if let Some(b) = fl.b {
                    kin.each_vel(b, xb, dir, &mut |i, x| g[i] += x);
                }
                let (p, damp, kk) = match &fl.law {
                    PairLaw::Magnet(mg) => {
                        let (f, df, pot) = mg.at(len);
                        u += pot;
                        (f, 0.0, df)
                    }
                    PairLaw::Damper { c } => {
                        if first {
                            (0.0, 0.0, 0.0)
                        } else {
                            let p = c * (len - self.force_len[fi]) / h;
                            (p, p, c / h)
                        }
                    }
                    PairLaw::Bumper { k, c, l0, .. } => {
                        let x = len - l0;
                        if x < 0.0 {
                            u += k * x * x / 2.0;
                        }
                        let rate = if first {
                            0.0
                        } else {
                            c * (len - self.force_len[fi]) / h
                        };
                        bumper_law(*k, if first { 0.0 } else { c / h }, x, rate)
                    }
                };
                for a in 0..nq {
                    qc[a] -= p * g[a];
                    if g[a] != 0.0 {
                        for b in 0..nq {
                            kqq[a * nq + b] -= kk * g[a] * g[b];
                        }
                    }
                }
                f3[fl.a] = add(f3[fl.a], scale(p, dir));
                if let Some(b) = fl.b {
                    f3[b] = sub(f3[b], scale(p, dir));
                }
                forces.push(SpringEval {
                    len,
                    p,
                    damp,
                    dir,
                    g,
                    kk,
                });
            }
        }
        // The joint springs (rung X.4, 1.14.0's item 2; `model::JointSpring`): the point spring's
        // law on a body's own coordinate, M = k (q - q0) + c dq/dt, its rate the coordinate's
        // change over the step as the point spring's length's is (none at the lay's evaluation),
        // so its generalised force -M on that coordinate alone (G = e_dof) and its stiffness at
        // the step k + c / h on kqq's diagonal; its elastic energy k (q - q0)^2 / 2 in u, its
        // damper's work booked in `commit`.  On a screw it is a force along the axis, which the
        // thread's normal force reads below.  A scene without one runs none of this: its bits are
        // what they were.
        let mut jsprings = Vec::with_capacity(md.joint_springs.len());
        for js in &md.joint_springs {
            let i = js.dof;
            let q = q1[i];
            let (damp, kk) = if first {
                (0.0, js.k)
            } else {
                (js.c * (q - self.q[i]) / h, js.k + js.c / h)
            };
            let x = q - js.q0;
            let m = js.k * x + damp;
            qc[i] -= m;
            kqq[i * nq + i] -= kk;
            u += js.k * x * x / 2.0;
            jsprings.push(JointSpringEval { q, m, damp, kk });
        }
        // a ball's viscous damping on its turn relative to its parent (rung AC.4; Q.7's proposal
        // for the conical pendulum, MuJoCo's joint `damping` on a ball): -c w on its three
        // coordinates, its rate that angular velocity along its parent's carried axes (which are
        // orthonormal, so the torque's column k is -c w_k), and -c on dQ/dv's diagonal.  None on
        // any other kind: `Model::new` puts a damping on a ball's turn alone
        for &(t, c) in &md.turn_damping {
            for (q, v) in qc[t..t + 3].iter_mut().zip(&v1[t..t + 3]) {
                *q -= c * v;
            }
        }
        let (qe, mut dqv, qm, dqq) = self.q_ext(q1, v1, t1, &joints);
        for &(t, c) in &md.turn_damping {
            for d in &mut dqv[t..t + 3] {
                *d -= c;
            }
        }
        for i in 0..nq {
            kqq[i * nq + i] += dqq[i];
        }
        // stops
        let nst = md.stops.len();
        let mut g = zeros(nst);
        let mut jg = zeros(nst * nq);
        for i in 0..nst {
            let (gi, ji) = self.stop_gap(i, &joints);
            g[i] = gi;
            jg[i * nq..(i + 1) * nq].copy_from_slice(&ji);
        }
        // joint friction: a slide's bound mu x its reaction across its axis plus its drag (N); a
        // hinge's its drag plus mu x radius x the reaction along its axis (a thrust bearing, N m)
        let nfr = md.fric.len();
        let mut jf = zeros(nfr * nq);
        let mut nf = zeros(nfr);
        let mut dnf = zeros(nfr * (nq + ns));
        let mut dnfv = zeros(nfr);
        // the screw rows a contact pushes (rung AM.10): their push is `system`'s, at the step's
        // own normal forces
        let mut tpush = Vec::new();
        for (i, fr) in md.fric.iter().enumerate() {
            let b = &md.bodies[fr.body];
            // its coordinate: a body of one's `dof`, a joint of more than one's own (rung AC.6)
            let bdof = fr.col(b);
            jf[i * nq + bdof] = 1.0;
            // a parent with a coordinate is a slide on the world: a hinge on the world named as
            // one is refused by the model (rung S.3, 1.3.0's item 5), so the 0 below is not
            // met
            if let Some(pi) = fr.parent {
                let p = &md.bodies[pi];
                if let Some(pd) = p.dof() {
                    jf[i * nq + pd] = if p.is_slide() {
                        -dot(b.frame.axis, p.frame.axis)
                    } else {
                        0.0
                    };
                }
            }
            nf[i] = fr.drag;
            if let Some(th) = &fr.thread {
                // A screw's thread (rung X.3, 1.14.0's item 1; `model::Thread`): the bound
                // mu_eff |N| / sin(lambda) on the slide's row, N the thread's normal force in the
                // step itself (the owner's ruling 3 (a): the acceleration (v1 - v0) / h, the axial
                // force F_z of the cords, weight and loads, and the generalised force Q = qc + qe
                // + qm on the travel, all at the step's end).  As the slide's normal force leaves
                // out a stop's force, N leaves out the stops', couplings' and loops' multipliers
                // and the friction rows' own forces (X.0's question d).
                let ax = b.frame.axis;
                let ftot = self.add_loads(fr.body, add(f3[fr.body], scale(b.mass, md.g)), t1);
                // a joint spring on the screw (rung X.4) pushes along its axis, -M: an axial
                // force, so it enters N through F_z as well as through Q (X.0-derive section e:
                // M cos(lambda) in N in all)
                let mut fz = dot(ftot, ax);
                for (js, je) in md.joint_springs.iter().zip(&jsprings) {
                    if js.axial && js.body == fr.body {
                        fz -= je.m;
                    }
                }
                let mut qd = qc[bdof] + qe[bdof] + qm[bdof];
                // a contact's push on the screw (rung AJ.11, GitHub #27: a ram's load on the tip,
                // which 1.23.0 left out and the thread ran back under) enters F_z along the axis
                // and Q on the travel, as a bumper's force enters both through f3 and qc.  Since
                // rung AM.10 (GitHub #35, triage 0040) it is the step's own normal force, with a
                // column on each contact's multiplier, which `system` adds where it has them
                // (`ThreadPush`): N here is the rest, and `system` puts the push in N, the bound
                // and its columns.  1.23.1 read the push of the step before (`contact_push`), and
                // a 50 kg ram on a screw of 2.4 kg on its travel cycled that lag
                let mut pushed = md.contacts.iter().any(|c| c.a == fr.body || c.b == fr.body);
                // the floor's last try (rung AM.10, attempt 3, `Solver::lag_push`): the push of
                // the last committed step, 1.26.0's, no column
                if pushed && self.push_from == PushFrom::LastStep {
                    pushed = false;
                    if let Some((f, q)) = self.contact_push(fr.body, bdof) {
                        fz += dot(f, ax);
                        qd += q;
                    }
                }
                let acc = (v1[bdof] - self.v[bdof]) / h;
                let n = th.normal(acc, fz, qd);
                let per = fr.mu * th.per_normal();
                nf[i] += per * n.abs();
                // the columns' sign: N's, or +1 at N = 0 where a contact may press the flank (its
                // push then sets the sign, and `system` turns the columns to it)
                let sign = if n != 0.0 {
                    1.0f64.copysign(n)
                } else if pushed {
                    1.0
                } else {
                    0.0
                };
                if pushed {
                    tpush.push(ThreadPush {
                        row: i,
                        n0: n,
                        sign,
                        cols: Vec::new(),
                    });
                }
                // The bound's derivative (rung E.1's lesson; X.0-derive section d.6): dB = per
                // sign(N) dN, dN = (inertia / h + sin tan dqv) dv1 directly (`dnfv`), and through
                // q1 and s1 sin tan dQ - dF_z / cos, dQ the step's own kqq and kqs rows, dF_z the
                // cords' and springs' tensions along the axis (their directions' turn left out,
                // as the slide's block leaves it).  At N = 0 (the load changing flanks) none, as
                // the slide's at |f_perp| = 0.
                if sign != 0.0 {
                    let c = per * sign;
                    let w = nq + ns;
                    dnfv[i] = c * (th.inertia / h + th.sin * th.tan * dqv[bdof]);
                    let (cq, cz) = (c * th.sin * th.tan, -c / th.cos);
                    for a in 0..nq {
                        dnf[i * w + a] += cq * kqq[bdof * nq + a];
                    }
                    for col in 0..ns {
                        dnf[i * w + nq + col] += cq * kqs[bdof * ns + col];
                    }
                    for (gc, sg) in geo.iter().zip(&segs) {
                        for sp in &gc.spans {
                            let pull = gc.pull(sp);
                            let mut cc = 0.0;
                            if sp.body_a == fr.body {
                                cc += cz * dot(ax, pull);
                            }
                            if sp.body_b == fr.body {
                                cc -= cz * dot(ax, pull);
                            }
                            if cc == 0.0 {
                                continue;
                            }
                            for a in 0..nq {
                                dnf[i * w + a] += cc * sg.dpdq[sp.j * nq + a];
                            }
                            for col in 0..ns {
                                dnf[i * w + nq + col] += cc * sg.dpds[sp.j * ns + col];
                            }
                        }
                    }
                    // and a force law's as a spring's (rung AD.3)
                    for ((a, b), se) in pair_ends_of(md).zip(springs.iter().chain(&forces)) {
                        let mut cc = 0.0;
                        if a == fr.body {
                            cc += cz * dot(ax, se.dir);
                        }
                        if b == Some(fr.body) {
                            cc -= cz * dot(ax, se.dir);
                        }
                        if cc == 0.0 {
                            continue;
                        }
                        for a in 0..nq {
                            dnf[i * w + a] += cc * se.kk * se.g[a];
                        }
                    }
                    // a joint spring on the screw (rung X.4): dF_z = -(k + c / h) dq on its own
                    // coordinate
                    for (js, je) in md.joint_springs.iter().zip(&jsprings) {
                        if js.axial && js.body == fr.body {
                            dnf[i * w + js.dof] -= cz * je.kk;
                        }
                    }
                }
            } else if fr.reacts {
                // A joint whose mu reads its reaction (rung AA.4, 1.17.0: a joint in a chain, a
                // hinge on the world at a pin radius): the bound's normal force is the joint's
                // reaction of the last accepted step, as THRUST_LAG's pull is (the owner's ruling
                // 2 (a): its lag of one step is first order, AA.0's section 5), no `dnf` column
                // with it.  A hinge's radial load at its pin radius and its thrust along its axis
                // at its bearing's radius; a slide's load across its axis.
                // (`pin_normal` is empty only in the lay's own evaluation, before the lay's statics
                // set it, whose friction forces are given, not solved)
                // A universal's second axis reads its own load (rung AC.6, `pin_normal_b`); a
                // ball's load is all radial (`pin_loads`), its row a hinge's with no radius
                let [radial, axial] = if fr.coord == Some(1) && b.frame.joint == Joint::Universal {
                    self.pin_normal_b.get(fr.body).copied().unwrap_or([0.0; 2])
                } else {
                    self.pin_normal.get(fr.body).copied().unwrap_or([0.0; 2])
                };
                nf[i] += if fr.slides(b) {
                    fr.mu * radial
                } else {
                    fr.mu * (fr.pin_radius * radial + fr.radius * axial)
                };
            } else if fr.mu > 0.0 {
                if !b.is_slide() {
                    // a hinge's thrust bearing: its normal force lagged a step - the axial pull the
                    // cords put on the body at the last committed step (THRUST_LAG's reason)
                    nf[i] += fr.mu * fr.radius * self.thrust[fr.body];
                    continue;
                }
                let mut ftot = self.add_loads(fr.body, add(f3[fr.body], scale(b.mass, md.g)), t1);
                // a contact's push on the body (rung AJ.11, GitHub #27): its normal of the last
                // committed step, the part across the axis in the normal force (a presser foot or
                // a latch pressing the slide, which 1.23.0 left out), no column in `dnf` below:
                // `e` turns with it, its size does not move with the step's unknowns
                if let Some((f, _)) = self.contact_push(fr.body, bdof) {
                    ftot = add(ftot, f);
                }
                let ax = dot(ftot, b.frame.axis);
                let fp = sub(ftot, scale(ax, b.frame.axis));
                let fpn = norm(fp);
                nf[i] += fr.mu * fpn;
                // The bound's derivative (rung E.1, goal-v1.6.0's item 1: the damped catch's
                // stick/slip stall).  f_perp's cord part is the sum over the spans on this body of
                // +-P_j u (the span's direction), so d|f_perp| = e . sum +-u dP_j, e = f_perp /
                // |f_perp| (u's own turn left out, as the cords' geometric stiffness is everywhere
                // in the Jacobian).  Without it the slip row's Jacobian, 1 on ff alone, sent Newton
                // along a direction blind to the bound moving: `damped_catch` with a 2 ms cord
                // pulling 25 degrees across its slide moved the bound by mu sin(25 deg) EA (h +
                // damping) / L0 per m/s of stretch rate (the unit test below derives it for its
                // own scene), ff trailed it an iterate behind, the line search took 1e-3 steps, and the
                // step failed at every halving down to 9.6e-8 s (C.4b's finding).
                if fpn > 0.0 {
                    let e = scale(1.0 / fpn, fp);
                    let w = nq + ns;
                    for (gc, sg) in geo.iter().zip(&segs) {
                        for sp in &gc.spans {
                            let pull = gc.pull(sp);
                            let mut c = 0.0;
                            if sp.body_a == fr.body {
                                c += fr.mu * dot(e, pull);
                            }
                            if sp.body_b == fr.body {
                                c -= fr.mu * dot(e, pull);
                            }
                            if c == 0.0 {
                                continue;
                            }
                            for a in 0..nq {
                                dnf[i * w + a] += c * sg.dpdq[sp.j * nq + a];
                            }
                            for col in 0..ns {
                                dnf[i * w + nq + col] += c * sg.dpds[sp.j * ns + col];
                            }
                        }
                    }
                    // a spring on the body (rung E.2): its force P dir on its first end and -P dir
                    // on its second, dP/dq = kk G, and no material coordinate in it; a force law
                    // the same (rung AD.3)
                    for ((a, b), se) in pair_ends_of(md).zip(springs.iter().chain(&forces)) {
                        let mut c = 0.0;
                        if a == fr.body {
                            c += fr.mu * dot(e, se.dir);
                        }
                        if b == Some(fr.body) {
                            c -= fr.mu * dot(e, se.dir);
                        }
                        if c == 0.0 {
                            continue;
                        }
                        for a in 0..nq {
                            dnf[i * w + a] += c * se.kk * se.g[a];
                        }
                    }
                }
            }
        }
        let mut qtot = zeros(nq);
        for a in 0..nq {
            let mut s = qc[a] + qe[a] + qm[a];
            let mut sg = 0.0;
            for i in 0..nst {
                sg += jg[i * nq + a] * lam[i];
            }
            let mut sf = 0.0;
            for i in 0..nfr {
                sf += jf[i * nq + a] * ff[i];
            }
            s += sg;
            s += sf;
            qtot[a] = s;
        }
        // each runner's forces (rung K.3), the energy record's (`commit`): none without one
        let runner_f = md
            .runners
            .iter()
            .filter_map(|rr| {
                let sev = sleeves[rr.cable].as_ref()?;
                let sg = &segs[rr.cable];
                let law = |j: usize| crate::runner::SegLaw {
                    t: sg.p[j],
                    kk: sg.kk[j],
                    dt_ds: &[],
                };
                let (la, lb) = (law(rr.node - 1), law(rr.node));
                let f = crate::runner::forces(sev, [&la, &lb], rr.node, (nq, ns, nr), false);
                Some([f.fz, f.ft, f.n])
            })
            .collect();
        Ok(Eval {
            geo,
            joints,
            segs,
            qc,
            kqq,
            kqs,
            qe,
            qm,
            dqv,
            g,
            jg,
            jf,
            nf,
            dnf,
            dnfv,
            qtot,
            u,
            f3,
            springs,
            forces,
            jsprings,
            v1: v1.to_vec(),
            q1: q1.to_vec(),
            s1: s1.to_vec(),
            lam: lam.to_vec(),
            ff: ff.to_vec(),
            inertial: Vec::new(),
            sleeves,
            rz1: rz1.to_vec(),
            lc: Vec::new(),
            fl: Vec::new(),
            lp: Vec::new(),
            lk: Vec::new(),
            fk: Vec::new(),
            ck: Vec::new(),
            ll: Vec::new(),
            law: Vec::new(),
            law_cycle: Vec::new(),
            lf: Vec::new(),
            slip: Vec::new(),
            kqr,
            runner_f,
            x: Vec::new(),
            tpush,
        })
    }

    /// The residual R and Jacobian J (row-major) of a step's unknowns x =
    /// (`v_free`, s, lam, f) (`_system`); every row in N (or N m).
    #[expect(
        clippy::needless_range_loop,
        reason = "the index addresses several parallel arrays, as the Python it ports does"
    )]
    #[expect(
        clippy::similar_names,
        reason = "derivatives named by their notation (db/ds and its kin)"
    )]
    #[expect(
        clippy::many_single_char_names,
        reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
    )]
    #[expect(
        clippy::too_many_lines,
        reason = "one procedure in the order of the original it ports; split, its parts would pass most of its locals between them"
    )]
    fn system(&mut self, x: &[f64], ctx: &Ctx) -> Result<(Vec<f64>, Vec<f64>, Eval), Error> {
        let (nq, ns, nst, nfr) = (
            self.model.nq(),
            self.model.ns,
            self.model.stops.len(),
            self.model.fric.len(),
        );
        let free = &ctx.free;
        let h = ctx.h;
        let nf = free.len();
        let mut v1 = ctx.vp.clone();
        for (a, &i) in free.iter().enumerate() {
            v1[i] = x[a];
        }
        let mut q1: Vec<f64> = (0..nq).map(|i| self.q[i] + h * v1[i]).collect();
        for (a, &i) in ctx.presi.iter().enumerate() {
            q1[i] = ctx.qp[a];
        }
        // a ball's and a free body's turn (rung AC.4; AC.0-derive section 5): its rotation
        // vector stepped by the left product `exp(h w1) exp(phi0)`, its rate the angular
        // velocity; never prescribed (the reader refuses a drive on either).  `turned` holds each
        // one's start and `J_l(h w1)` for the momentum rows' columns
        let turned: Vec<(usize, M3)> = self
            .model
            .turn_starts()
            .into_iter()
            .map(|t| {
                let d = [h * v1[t], h * v1[t + 1], h * v1[t + 2]];
                let r0 = Rotation {
                    phi: [self.q[t], self.q[t + 1], self.q[t + 2]],
                };
                q1[t..t + 3].copy_from_slice(&r0.turned(d).phi);
                let jl = if self.turn_jac == TurnJac::Identity {
                    involve_geom::num::EYE
                } else {
                    Rotation::turned_jac(d)
                };
                (t, jl)
            })
            .collect();
        let s1 = &x[nf..nf + ns];
        let lam = &x[nf + ns..nf + ns + nst];
        let ff = &x[nf + ns + nst..nf + ns + nst + nfr];
        // the runner block (rung K.3): empty without a runner; then the coupling block (rung
        // U.3), empty without a coupling
        let rb = nf + ns + nst + nfr;
        let nr = self.rz.len();
        let rz1 = &x[rb..rb + nr];
        let cb = rb + nr;
        let nc = self.model.couplings.len();
        let lc = &x[cb..cb + nc];
        // the loss block (rung U.4): one unknown a lossy coupling, empty where every mesh is ideal
        let lb = cb + nc;
        let nl = self.model.lossy.len();
        let fl = &x[lb..lb + nl];
        // the loop block (rung W.3): a pin's two multipliers, a slot's one, empty without either;
        // then the contact block (rung Y.3), one normal force a contact, empty without one, and
        // after every normal force each contact's two friction forces (rung Y.4)
        let pb = lb + nl;
        let nk = self.model.contacts.len();
        // the law block (rung Z.3), last: two multipliers a law, then (rung Z.4) after every
        // law's pair each law's friction force; empty without a law
        let nlaw = self.model.laws.len();
        let nw = 3 * nlaw;
        let wb = x.len() - nw;
        let kb = wb - 3 * nk;
        let lp = &x[pb..kb];
        let np = lp.len();
        let lk = &x[kb..kb + nk];
        let fk = &x[kb + nk..wb];
        let ll = &x[wb..wb + 2 * nlaw];
        let lf = &x[wb + 2 * nlaw..];
        let mut ev = self.evaluate(&q1, &v1, s1, lam, ff, rz1, h, ctx.t1, None, false)?;
        // the couplings' force J^T lc (rung U.3): lc on b's coordinate, -rho lc on a's, in Q
        // wherever Q is read (a free coordinate's momentum row, the chain's Kane rows, a given
        // coordinate's drive force in `commit`); each loss's force on its coordinate (rung U.4)
        if nc > 0 {
            for (c, &l) in self.model.couplings.iter().zip(lc) {
                ev.qtot[c.b] += l;
                ev.qtot[c.a] -= c.rho * l;
            }
            ev.lc = lc.to_vec();
        }
        if nl > 0 {
            for (&k, &f) in self.model.lossy.iter().zip(fl) {
                ev.qtot[self.loss_coord(k, ctx)] += f;
            }
            ev.fl = fl.to_vec();
            ev.x = x.to_vec();
        }
        // the loops' rows at q1 and their force J^T lp in Q, as the couplings' (rung W.3,
        // `crate::loops`): every reader of Q takes the loop's force
        let (phi, jp) = if np > 0 {
            let (phi, jp) = crate::loops::rows(&self.model.loops, &self.model.tree, &ev.joints, nq);
            for (k, &l) in lp.iter().enumerate() {
                for i in 0..nq {
                    ev.qtot[i] += jp[k * nq + i] * l;
                }
            }
            ev.lp = lp.to_vec();
            (phi, jp)
        } else {
            (Vec::new(), Vec::new())
        };
        // the contacts at q1 and their force J^T lk in Q, as the loops' (rung Y.3): each found
        // afresh at every evaluation (Y.0 section 7), the behind flag the step start's
        if nk > 0 {
            let mut ck = self.contact_evals(&ev.joints);
            self.open_by_flag(&mut ck);
            for (c, &l) in ck.iter().zip(lk) {
                for i in 0..nq {
                    ev.qtot[i] += c.j[i] * l;
                }
            }
            // each contact's friction J_t^T fk (rung Y.4), the frame's turn with q in the force
            for (c, f) in ck.iter().zip(fk.chunks(2)) {
                for (jt, &fj) in c.jt.iter().zip(f) {
                    for i in 0..nq {
                        ev.qtot[i] += jt[i] * fj;
                    }
                }
            }
            ev.ck = ck;
            ev.lk = lk.to_vec();
            ev.fk = fk.to_vec();
            // the contacts' push in each pushed thread's bound, at the step's own normal forces
            // (rung AM.10, `ThreadPush`), before the determined rule and the rows read the bound
            if !ev.tpush.is_empty() {
                self.push_threads(&mut ev, lk);
            }
        }
        // the laws at q1 and their force J^T ll in Q (rung Z.3; Z.0-derive section 3): each row
        // s l on b's coordinate and -s f'_j l on a's, f'_j its line's slope; a row without a line
        // has no force
        let jw = if nw > 0 {
            ev.law = self.laws_at(&ev.q1);
            let jw = self.law_jacobians(&ev.law);
            for (k, lw) in self.model.laws.iter().enumerate() {
                for j in 0..2 {
                    let (ja, jb) = jw[2 * k + j];
                    ev.qtot[lw.a] += ja * ll[2 * k + j];
                    ev.qtot[lw.b] += jb * ll[2 * k + j];
                    // the force on a turns with q_a through the table's f'' (a spline's; a line's is
                    // 0): dQ_a/dq_a = -s f'' l, in kqq as the cords' stiffness is, so the momentum
                    // rows' columns carry it (the row's own Jacobian is the line's, linear in q)
                    if let Some(line) = ev.law[k].rows[j] {
                        ev.kqq[lw.a * nq + lw.a] -= lw.s * line.fpp * ll[2 * k + j];
                    }
                }
            }
            ev.ll = ll.to_vec();
            // each law's friction J_t^T lf (rung Z.4; Z.0's section 4.3), on its two coordinates,
            // and the force's turn with q (the tangent's, through f'' and e and u) in kqq, so the
            // momentum rows' columns carry it, as the law's own f'' term
            let gams = self.law_gams(h, &ctx.free);
            let on = self.law_contact_rows(&ev.joints, &ev.law, &ev.q1, ll, Some(&gams));
            ev.slip = self.law_slips(&ev.joints, &ev.law, &on);
            for ((lw, sl), &f) in self.model.laws.iter().zip(&ev.slip).zip(lf) {
                let Some(sl) = sl else { continue };
                let c = [lw.a, lw.b];
                for i in 0..2 {
                    ev.qtot[c[i]] += sl.j[i] * f;
                    for k in 0..2 {
                        ev.kqq[c[i] * nq + c[k]] += f * sl.dj[i][k];
                    }
                }
            }
            ev.lf = lf.to_vec();
            jw
        } else {
            Vec::new()
        };
        // the active set, for the rescue's search (rung G.3)
        let rescue = self.rescue != Rescue::Off;
        let hold = matches!(self.rescue, Rescue::Off | Rescue::Hold);
        let mu = self.smooth;
        let mut sig: Vec<u8> = Vec::new();
        let n = x.len();
        let mut r = zeros(n);
        let mut jm = zeros(n * n);
        // the chain's inertia (rung M.4b): its inertial forces and its mass matrix at q1
        let mass = if self.model.tree.has_chains() {
            let (inertial, mass) = self.chain_inertia(&ev.joints, &v1, ctx);
            ev.inertial = inertial;
            mass
        } else {
            Vec::new()
        };
        let m = &self.model.m;
        // each stop's, contact's and loop row's own gam (rung AI.6)
        let (stop_gam, contact_gam, loop_gam) = self.geometric_gams(&ev, h, free);
        // the friction rows whose rates the other active rows fix (rung AI.7, `determined`)
        let det = self.determined(&ev, ctx, &jp, &jw);
        ev.law_cycle.clone_from(&det.law_cycle);
        let coupled = &self.model.coupled;
        // momentum rows
        for (a, &i) in free.iter().enumerate() {
            if coupled[i] {
                // a coordinate in a chain: its inertial force less Q; d/dv the mass matrix over h
                // (the derivative of the Jacobians and of Iw with q left out, as the cords'
                // geometric stiffness is: they change the direction, never the root)
                r[a] = ev.inertial[i] - ev.qtot[i];
                for (b, &k) in free.iter().enumerate() {
                    let kv = -h * turn_col(&ev.kqq[i * nq..(i + 1) * nq], k, &turned);
                    jm[a * n + b] =
                        mass[i * nq + k] / h + kv - if a == b { ev.dqv[i] } else { 0.0 };
                }
                for c in 0..ns {
                    jm[a * n + nf + c] = -ev.kqs[i * ns + c];
                }
                for c in 0..nst {
                    jm[a * n + nf + ns + c] = -ev.jg[c * nq + i];
                }
                for c in 0..nfr {
                    jm[a * n + nf + ns + nst + c] = -ev.jf[c * nq + i];
                }
                for m in 0..nr {
                    jm[a * n + rb + m] = -ev.kqr[i * nr + m];
                }
                self.coupling_cols(i, ctx, &mut jm[a * n + cb..(a + 1) * n]);
                for k in 0..np {
                    jm[a * n + pb + k] = -jp[k * nq + i];
                }
                for (k, c) in ev.ck.iter().enumerate() {
                    jm[a * n + kb + k] = -c.j[i];
                    jm[a * n + kb + nk + 2 * k] = -c.jt[0][i];
                    jm[a * n + kb + nk + 2 * k + 1] = -c.jt[1][i];
                }
                self.law_cols(i, (&jw, &ev.slip), &mut jm[a * n + wb..(a + 1) * n]);
                continue;
            }
            r[a] = m[i] * (v1[i] - self.v[i]) / h - ev.qtot[i];
            for (b, &k) in free.iter().enumerate() {
                // d(-Q)/dv = -h dQ/dq (through a turn's J_l, rung AC.4)
                let kv = -h * turn_col(&ev.kqq[i * nq..(i + 1) * nq], k, &turned);
                jm[a * n + b] = if a == b {
                    m[i] / h + kv - ev.dqv[i]
                } else {
                    kv
                };
            }
            for c in 0..ns {
                jm[a * n + nf + c] = -ev.kqs[i * ns + c];
            }
            for c in 0..nst {
                jm[a * n + nf + ns + c] = -ev.jg[c * nq + i];
            }
            for c in 0..nfr {
                jm[a * n + nf + ns + nst + c] = -ev.jf[c * nq + i];
            }
            for m in 0..nr {
                jm[a * n + rb + m] = -ev.kqr[i * nr + m];
            }
            self.coupling_cols(i, ctx, &mut jm[a * n + cb..(a + 1) * n]);
            for k in 0..np {
                jm[a * n + pb + k] = -jp[k * nq + i];
            }
            for (k, c) in ev.ck.iter().enumerate() {
                jm[a * n + kb + k] = -c.j[i];
                jm[a * n + kb + nk + 2 * k] = -c.jt[0][i];
                jm[a * n + kb + nk + 2 * k + 1] = -c.jt[1][i];
            }
            self.law_cols(i, (&jw, &ev.slip), &mut jm[a * n + wb..(a + 1) * n]);
        }
        // node rows (capstan stick / slide), scaled by 1 / gamma into N
        let cd = NODE_DRAG / h;
        // the pressure that bears on a node (rung K.4, item 3): none without a bears_on
        let ext = if self.model.bears.is_empty() {
            Vec::new()
        } else {
            self.bearing(&ev, nr)
        };
        // a node row's two work rows, made once and cleared per node (rung R.8: they were two
        // allocations per node per evaluation, a tenth of mk2's step)
        let mut drow = zeros(ns);
        let mut dq = zeros(nq);
        for (ci, c) in self.model.cables.iter().enumerate() {
            let sg = &ev.segs[ci];
            let th = &ev.geo[ci].theta;
            for (k, sa, sb, t) in c.inner_nodes() {
                let i = c.sidx[t];
                let row = nf + i;
                let gam = sg.l0[sa].min(sg.l0[sb]) / c.ea;
                let e = capstan(c.mu[k], th[k]);
                let ds = s1[i] - self.s[i];
                // the node's drag (NODE_DRAG) on its slide rate: a sliding node holds P[sa] - e P[sb]
                // = drag (ds > 0) or P[sb] - e P[sa] = -drag (ds < 0), sa and sb the segments before
                // and after it ([`Cable::inner_nodes`]: k - 1 and k on an open cord; rung AB.4)
                let (pa, pb) = (sg.p[sa], sg.p[sb]);
                // a node a sleeve's pressure bears on (rung K.4, K.0 §7.3) holds while T_high <= e
                // T_low + mu N, mu its own: each side's demand less mu N
                let bear = ext.iter().find(|x| x.0 == ci && x.1 == k);
                let (a, b) = match bear {
                    Some(x) => {
                        let mn = c.mu[k] * x.2;
                        (pa - e * pb - mn - cd * ds, pb - e * pa - mn + cd * ds)
                    }
                    None => (pa - e * pb - cd * ds, pb - e * pa + cd * ds),
                };
                // a node holds where both its segments carry nothing and one is slack (rung S.2,
                // `hold_row`); not in the rescue (rung G.3), whose node rows are the capstan law's
                // everywhere, continuous where a segment crosses slack with the cord still running.
                // A sleeve's runner holds its material coordinate in every pass (rung K.3: a
                // material point of the sleeve, ruling (d); its rows are the runner block's), and
                // so does a toothed wrap (rung AB.4, ruling 3 (a): a timing belt's tooth in its
                // pulley's groove, the cord a material point of the pulley, whatever the tensions
                // either side; no tooth skips, out of the batch)
                if c.sleeve.is_some() || c.teeth[k] || (hold && hold_row(c, sg, sa, sb)) {
                    r[row] = ds / gam;
                    jm[row * n + nf + i] = 1.0 / gam;
                    continue;
                }
                let a1 = ds + gam * a > 0.0;
                let a2 = -ds + gam * b > 0.0;
                if rescue {
                    sig.push(u8::from(a1) + 2 * u8::from(a2));
                }
                // each corner's max(0, .) and its slope, smoothed by mu (in N, so by gam mu in the
                // row's length) in the rescue's third pass (rung G.3b), exact everywhere else
                let (m1, w1) = smooth_max(ds + gam * a, gam * mu);
                let (m2, w2) = smooth_max(-ds + gam * b, gam * mu);
                r[row] = (ds - m1 + m2) / gam;
                drow.fill(0.0);
                drow[i] = 1.0;
                dq.fill(0.0);
                let da_s = |col: usize| {
                    let mut v = sg.dpds[sa * ns + col] - e * sg.dpds[sb * ns + col];
                    if col == i {
                        v -= cd;
                    }
                    v
                };
                let db_s = |col: usize| {
                    let mut v = sg.dpds[sb * ns + col] - e * sg.dpds[sa * ns + col];
                    if col == i {
                        v += cd;
                    }
                    v
                };
                // The columns that can change: the cable's own nodes' (its dPds rows are zero elsewhere,
                // so there every term below is +0.0 and the row keeps J's +0.0) - provided gam is
                // positive and finite and e finite, which a stretched cord's are; otherwise every column,
                // as written (rung R.8: this was ns columns a node, the cable's K - 1 now; the same bits)
                let cols = if gam.is_finite() && gam > 0.0 && e.is_finite() {
                    let s0 = c.sidx[0];
                    s0..s0 + c.sidx.len()
                } else {
                    0..ns
                };
                // (w1, w2 are 1 or 0 at mu = 0: a product by 1 is exact, so the same bits)
                if w1 > 0.0 {
                    for col in cols.clone() {
                        let unit = if col == i { 1.0 } else { 0.0 };
                        drow[col] -= w1 * (unit + gam * da_s(col));
                    }
                    for qi in 0..nq {
                        dq[qi] -= w1 * (gam * (sg.dpdq[sa * nq + qi] - e * sg.dpdq[sb * nq + qi]));
                    }
                }
                if w2 > 0.0 {
                    for col in cols.clone() {
                        let unit = if col == i { 1.0 } else { 0.0 };
                        drow[col] += w2 * (-unit + gam * db_s(col));
                    }
                    for qi in 0..nq {
                        dq[qi] += w2 * (gam * (sg.dpdq[sb * nq + qi] - e * sg.dpdq[sa * nq + qi]));
                    }
                }
                for col in cols {
                    jm[row * n + nf + col] = drow[col] / gam;
                }
                for (a_, &fi) in free.iter().enumerate() {
                    jm[row * n + a_] = h * dq[fi] / gam;
                }
                // the bound's own derivative (rung K.4; E.1's lesson): a and b each less mu N, so
                // d r = mu (w1 - w2) dN over every unknown N reads, the bearer's cord's included
                if let Some((_, _, _, gn)) = bear {
                    let cm = c.mu[k] * (w1 - w2);
                    for (a_, &fi) in free.iter().enumerate() {
                        jm[row * n + a_] += h * cm * gn.q[fi];
                    }
                    for (col, d) in gn.s.iter().enumerate() {
                        jm[row * n + nf + col] += cm * d;
                    }
                    for (m, d) in gn.rz.iter().enumerate() {
                        jm[row * n + rb + m] += cm * d;
                    }
                }
            }
        }
        if rescue {
            for sg in &ev.segs {
                sig.extend(sg.p.iter().map(|&p| u8::from(p > 0.0)));
            }
        }
        // stop rows: min(g - g_ref, gamma_g lam) = 0, in N (GAP_HOLD: a seated stop holds its
        // roundoff gap, g_ref)
        for i in 0..nst {
            let row = nf + ns + i;
            // the stop's own gam (rung AI.6): over the free coordinates its gap moves
            let gam = stop_gam[i];
            let engaged = ev.g[i] - ctx.gref[i] < gam * lam[i];
            if rescue {
                sig.push(u8::from(engaged));
            }
            if engaged {
                r[row] = (ev.g[i] - ctx.gref[i]) / gam;
                for (a, &fi) in free.iter().enumerate() {
                    jm[row * n + a] = h * ev.jg[i * nq + fi] / gam;
                }
            } else {
                r[row] = lam[i];
                jm[row * n + nf + ns + i] = 1.0;
            }
        }
        // slide friction rows: f = clip(f - k v_rel, -N, N)
        for i in 0..nfr {
            let row = nf + ns + nst + i;
            let fr = &self.model.fric[i];
            let b = &self.model.bodies[fr.body];
            // a joint of more than one coordinate's row: its coordinate's own scale (rung AC.6,
            // `Model::m`, AC.4's), where a body of one's is its `gmass`
            let gm = if fr.coord.is_some() {
                self.model.m[fr.col(b)]
            } else {
                b.gmass
            };
            let kf = gm.max(1e-12) / h;
            let vr: f64 = (0..nq)
                .map(|c| ev.jf[i * nq + c] * v1[c])
                .fold(0.0, |s, x| s + x);
            let tr = ff[i] - kf * vr;
            let nmax = ev.nf[i];
            if rescue {
                sig.push(if tr.abs() <= nmax {
                    0
                } else {
                    1 + u8::from(tr > 0.0)
                });
            }
            // the soft mode (rung AI.1, `soft`): r = ff + B phi(v), phi = v / sqrt(v^2 + v_t^2),
            // on every row, given and determined ones too (phi(0) = 0 is the held row's zero);
            // columns B phi' J_f on the free rates (the J_f turn left out, as the stick row
            // leaves it), and the bound's own, phi times the slip's (h dnf, dnfv, dnf on s)
            if let Some(sf) = self.soft {
                let (p, dp) = soft::phi(vr, sf.vt(self.coord_lever(fr.col(b))));
                r[row] = ff[i] + nmax * p;
                jm[row * n + row] = 1.0;
                let w = nq + ns;
                for (a, &fi) in free.iter().enumerate() {
                    jm[row * n + a] += nmax * dp * ev.jf[i * nq + fi] + p * h * ev.dnf[i * w + fi];
                }
                let dv = ev.dnfv[i];
                if dv != 0.0 {
                    let own = b.dof();
                    if let Some(a) = free.iter().position(|&fi| Some(fi) == own) {
                        jm[row * n + a] += p * dv;
                    }
                }
                for c in 0..ns {
                    jm[row * n + nf + c] += p * ev.dnf[i * w + nq + c];
                }
                for tp in ev.tpush.iter().filter(|tp| tp.row == i) {
                    for &(k, d) in &tp.cols {
                        jm[row * n + kb + k] += p * d;
                    }
                }
                continue;
            }
            let given = !free.iter().any(|&fi| ev.jf[i * nq + fi] != 0.0);
            // a free joint whose rate the other active rows fix (rung AF.6, issue 0009: a
            // four-bar on a drive, its rocker's drag; rung AI.7, every fixing row: a contact's
            // normal, a seated coupling, a law, a stuck row kept before it): its stick would
            // repeat those rows, a singular saddle at rest and at every reversal, so it takes the
            // slip at its rate's sign as a given coordinate's does (`Solver::determined`), and 0
            // where that rate is at rest within the stick row's own acceptance, `|k v| <
            // newton_tol`
            let determined = !given && det.joint(i);
            if (given && vr == 0.0)
                || (determined
                    && self.determined_rest(
                        (kf, vr, det.joint_rest(i)),
                        &ev.jf[i * nq..(i + 1) * nq],
                        &ev.q1,
                        h,
                    ))
            {
                // the joint held (prescribed) at a rate of exactly 0 (a no-back's hold): its
                // motion is given and still, so its friction does no work and enters no free row -
                // zero, not undetermined (rung 5.2); a determined row at rest the same (rung AI.7)
                r[row] = ff[i];
                jm[row * n + row] = 1.0;
            } else if !given && !determined && tr.abs() <= nmax {
                r[row] = kf * vr;
                for (a, &fi) in free.iter().enumerate() {
                    jm[row * n + a] = kf * ev.jf[i * nq + fi];
                }
            } else {
                // the slip; on a given coordinate moving (rung AF.3, issue 0008, the owner's Q1
                // (b)) at its given rate's sign, ff = -nmax sign(w): its rate is given, so there is
                // no stick to choose, and the drive supplies the friction (`commit`'s drive, m dv/h
                // - qtot, carries -ff, and the energy's in and slide its work).  On a given row ff
                // enters qtot on the given columns alone (no free column here), so no free row
                // moves.  A determined row (rung AF.6: a free coordinate whose rate a pin loop's
                // rows fix) shares this branch, and its ff does enter the free momentum rows: the
                // pins' reactions carry it, the loop's rows keeping the rates
                let sgn = if given || determined {
                    -(1.0f64.copysign(vr))
                } else {
                    1.0f64.copysign(tr)
                };
                r[row] = ff[i] - nmax * sgn;
                jm[row * n + row] = 1.0;
                // the bound's own derivative (rung E.1, `Eval::dnf`): r = ff - nmax(q1, s1) sign
                let w = nq + ns;
                for (a, &fi) in free.iter().enumerate() {
                    jm[row * n + a] -= sgn * h * ev.dnf[i * w + fi];
                }
                // a screw's thread's bound on its own rate directly (rung X.3; zero elsewhere,
                // and skipped there, so no other row's Jacobian moves)
                let dv = ev.dnfv[i];
                if dv != 0.0 {
                    let own = self.model.bodies[self.model.fric[i].body].dof();
                    if let Some(a) = free.iter().position(|&fi| Some(fi) == own) {
                        jm[row * n + a] -= sgn * dv;
                    }
                }
                for c in 0..ns {
                    jm[row * n + nf + c] -= sgn * ev.dnf[i * w + nq + c];
                }
                // a pushed thread's bound on the contacts' normal forces (rung AM.10)
                for tp in ev.tpush.iter().filter(|tp| tp.row == i) {
                    for &(k, d) in &tp.cols {
                        jm[row * n + kb + k] -= sgn * d;
                    }
                }
            }
        }
        // the runners' rows (rung K.3)
        if nr > 0 {
            self.runner_rows(&ev, ctx, rb, (&mut r, &mut jm), rescue.then_some(&mut sig));
        }
        // the couplings' rows (rung U.3), then their losses' (rung U.4)
        if nc > 0 {
            self.coupling_rows(&ev, ctx, cb, (&mut r, &mut jm), rescue.then_some(&mut sig));
        }
        if nl > 0 {
            self.loss_rows(
                &ev,
                ctx,
                (cb, &det),
                (&mut r, &mut jm),
                rescue.then_some(&mut sig),
            );
        }
        // the loops' rows (rung W.3): each the equality phi(q1) / gam, the coupling's at backlash
        // 0, its columns h J / gam on the free rates (q1 = q0 + h v1); always seated, so no code
        // in the rescue's active set
        if np > 0 {
            for k in 0..np {
                let row = pb + k;
                // each loop row's own gam (rung AI.6): over the free coordinates it moves
                let gam = loop_gam[k];
                r[row] = phi[k] / gam;
                for (a_, &fi) in free.iter().enumerate() {
                    jm[row * n + a_] = h * jp[k * nq + fi] / gam;
                }
            }
        }
        // the contacts' rows (rung Y.3; Y.0 section 3): each the stop's, min(g - g_ref, gam lk) =
        // 0 in N, g_ref the gap the contact held at the step's start where that is within
        // GAP_HOLD; a contact open by its behind flag is lk = 0
        if nk > 0 {
            // each patch's rows (rung AI.8, `patch`): its members' normal rows its modes
            let patch_on: Vec<bool> = self
                .patches
                .iter()
                .map(|p| self.patch_normal_rows(p, (&ev, free, h), (kb, lk), (&mut r, &mut jm)))
                .collect();
            for (k, c) in ev.ck.iter().enumerate() {
                let row = kb + k;
                if self.released.contains(&k) {
                    // a released member (rung AI.8): open for the step
                    if rescue {
                        sig.push(0);
                    }
                    r[row] = CONTACT_OPEN_SCALE * lk[k];
                    jm[row * n + row] = CONTACT_OPEN_SCALE;
                    continue;
                }
                if let Some(pi) = self.patches.iter().position(|p| p.members.contains(&k)) {
                    if rescue {
                        sig.push(u8::from(patch_on[pi]));
                    }
                    continue;
                }
                // the contact's own gam (rung AI.6): over the free coordinates its gap moves
                let gam = contact_gam[k];
                let gref = self.contact_gref(k);
                let engaged = !c.open && c.gap.g - gref < gam * lk[k];
                if rescue {
                    sig.push(u8::from(engaged));
                }
                if engaged {
                    r[row] = (c.gap.g - gref) / gam;
                    for (a_, &fi) in free.iter().enumerate() {
                        jm[row * n + a_] = h * c.j[fi] / gam;
                    }
                } else {
                    // the open branch at its scale (rung AF.2: the event's tolerance divides by it)
                    r[row] = CONTACT_OPEN_SCALE * lk[k];
                    jm[row * n + row] = CONTACT_OPEN_SCALE;
                }
            }
            self.contact_friction_rows(
                &ev,
                ctx,
                (kb, &x[kb..wb], &det, &patch_on),
                (&mut r, &mut jm),
                &mut sig,
            );
        }
        // the laws' rows (rung Z.3), last
        if nw > 0 {
            self.law_rows(
                &ev,
                ctx,
                (wb, &jw),
                (&mut r, &mut jm),
                rescue.then_some(&mut sig),
            );
        }
        if rescue {
            self.sig = sig;
        }
        Ok((r, jm, ev))
    }

    /// The pressure that bears on each node a `bears_on` names (rung K.4,
    /// goal-v1.10.0's item 3; K.0 §7.3), at the evaluation `ev` (nr runner
    /// unknowns): (the node's cable, its node, N, dN over the unknowns), N
    /// the sum of its bearers' pressures on the core, each never negative:
    ///
    /// - a 1.9.0 twisted segment's whole `N = T r phi^2 / P` (K.0 §4), its
    ///   gradient `dN = (r phi^2 / P) dT + T ((2 r phi / P) dphi - (r phi^2
    ///   / P^2) dP)` over q, dP the helix's row of g, dphi its shares' (the
    ///   hinges about its axis on its two nodes' chains), dT the segment's
    ///   law's (`Seg::dpdq`, `Seg::dpds`): no division by S / P, so exact
    ///   at a segment with no reach;
    /// - a sleeve's segment's the same ([`crate::runner::pressure`]), its
    ///   gradient over the runner block too;
    /// - a runner's `N_k` ([`crate::runner::forces`]).
    ///
    /// The node's row adds `mu N` to its holding bound, mu its own.
    fn bearing(&self, ev: &Eval, nr: usize) -> Vec<(usize, usize, f64, crate::runner::Grad)> {
        use crate::model::Bearer;
        use crate::runner::Grad;
        let md = &self.model;
        let (nq, ns) = (md.nq(), md.ns);
        let law = |ci: usize, j: usize| crate::runner::SegLaw {
            t: ev.segs[ci].p[j],
            kk: ev.segs[ci].kk[j],
            dt_ds: &ev.segs[ci].dpds[j * ns..(j + 1) * ns],
        };
        let mut out: Vec<(usize, usize, f64, Grad)> = Vec::new();
        for b in &md.bears {
            let (n, g) = match b.by {
                Bearer::Twist { cable } => {
                    let sg = &ev.segs[cable];
                    let mut g = Grad::zeros(nq, ns, nr);
                    let (Some(st), Some(tw)) = (&md.cables[cable].twist, &ev.geo[cable].twist)
                    else {
                        continue;
                    };
                    let (t, r, phi, p) = (sg.p[0], tw.radius, tw.theta, tw.len);
                    if p <= 0.0 {
                        (0.0, g)
                    } else {
                        let geo = r * phi * phi / p;
                        let (c_phi, c_p) = (t * 2.0 * r * phi / p, -t * geo / p);
                        let dp = ev.geo[cable].g_row(0);
                        for ((x, dt), dp) in g.q.iter_mut().zip(&sg.dpdq[..nq]).zip(dp) {
                            *x = geo * dt + c_p * dp;
                        }
                        for &(i, sh) in &st.twist.shares[0] {
                            g.q[i] += c_phi * sh;
                        }
                        for &(i, sh) in &st.twist.shares[1] {
                            g.q[i] -= c_phi * sh;
                        }
                        for (x, d) in g.s.iter_mut().zip(&sg.dpds[..ns]) {
                            *x = geo * d;
                        }
                        (t * geo, g)
                    }
                }
                Bearer::Segment { cable, seg } => {
                    let Some(sev) = &ev.sleeves[cable] else {
                        continue;
                    };
                    crate::runner::pressure(sev, &law(cable, seg), seg, (nq, ns, nr))
                }
                Bearer::Runner { cable, node } => {
                    let Some(sev) = &ev.sleeves[cable] else {
                        continue;
                    };
                    let (la, lb) = (law(cable, node - 1), law(cable, node));
                    let f = crate::runner::forces(sev, [&la, &lb], node, (nq, ns, nr), true);
                    (f.n, f.dn)
                }
            };
            match out.iter_mut().find(|x| x.0 == b.cable && x.1 == b.node) {
                Some(x) => {
                    x.2 += n;
                    x.3.axpy(1.0, &g);
                }
                None => out.push((b.cable, b.node, n, g)),
            }
        }
        out
    }

    /// The runners' rows of the step's system (rung K.3, [`crate::runner`]),
    /// two a runner from row `rb` on, each in N, in the capstan node row's
    /// semi-smooth form (`system`'s node rows, its friction force eliminated
    /// by the massless runner's balance F + f = 0): z's
    ///
    /// ```text
    /// r = (dz - min(z1 - z0', max(0, dz + gam a)) + min(z0' - z0, max(0, -dz + gam b))) / gam
    /// a = F_z - mu N,  b = -F_z - mu N,  dz = z - z0' (z0' the step's start)
    /// ```
    ///
    /// which holds dz = 0 while `|F_z| <= mu N` (the box's stick), slides at
    /// the bound otherwise, and stops at the track's ends z0 and z1, where
    /// the end carries the rest; psi's the same on the arc r dpsi against
    /// `F_t = F_psi / r` and the same mu N, with no end.  Each slip is resisted by
    /// the node drag (`NODE_DRAG / h` times it, a node row's: a = F - mu N -
    /// cd dz), which is the hold rule (K.0 §6.1): a runner whose two segments
    /// carry nothing has the row cd dz alone, so it holds, and the row is
    /// continuous where a segment comes taut (a held branch `dz / gam` there
    /// was not, and its jump stalled a cascade down a stiff sleeve's runners
    /// laid at the slack corner: M = 8, `EA` 1e5 N, every halving).  `gam` =
    /// min(L0) / `EA` of the runner's two segments, the node row's, at the
    /// lay's rest lengths (a sleeve's).  The bound mu N moves with
    /// the unknowns, and the slip row's Jacobian carries its derivative
    /// (E.1's lesson).  In the rescue's third pass each corner is smoothed by
    /// `smooth_max` as a node row's are.
    #[expect(
        clippy::many_single_char_names,
        reason = "the symbols of the rows the doc states"
    )]
    fn runner_rows(
        &self,
        ev: &Eval,
        ctx: &Ctx,
        rb: usize,
        (r, jm): (&mut [f64], &mut [f64]),
        mut sig: Option<&mut Vec<u8>>,
    ) {
        let md = &self.model;
        let (nq, ns) = (md.nq(), md.ns);
        let nr = ev.rz1.len();
        let n = r.len();
        let h = ctx.h;
        let nf = ctx.free.len();
        let mu_s = self.smooth;
        let cd = NODE_DRAG / h;
        for (ri, rr) in md.runners.iter().enumerate() {
            let c = &md.cables[rr.cable];
            let (Some(sl), Some(sev)) = (&c.sleeve, &ev.sleeves[rr.cable]) else {
                continue;
            };
            let sg = &ev.segs[rr.cable];
            let k = rr.node;
            let law = |j: usize| crate::runner::SegLaw {
                t: sg.p[j],
                kk: sg.kk[j],
                dt_ds: &sg.dpds[j * ns..(j + 1) * ns],
            };
            let (la, lb) = (law(k - 1), law(k));
            let f = crate::runner::forces(sev, [&la, &lb], k, (nq, ns, nr), true);
            // the lay's rest lengths, which a sleeve's are (its runners hold their material
            // coordinates), so the row's scale reads no unknown
            let lay = |j: usize| c.s_lay[j + 1] - c.s_lay[j];
            let gam = lay(k - 1).min(lay(k)) / c.ea;
            let mu = rr.mu;
            // (the row's unknown's column, its length per unit of it, its force, the force's
            // gradient, the slide's room each way)
            let rows = [
                (
                    2 * ri,
                    1.0,
                    f.fz,
                    &f.dfz,
                    (sl.track.1 - self.rz[2 * ri], self.rz[2 * ri] - sl.track.0),
                ),
                (
                    2 * ri + 1,
                    sev.r,
                    f.ft,
                    &f.dft,
                    (f64::INFINITY, f64::INFINITY),
                ),
            ];
            for (col, len, force, dforce, room) in rows {
                let row = rb + col;
                let dx = len * (ev.rz1[col] - self.rz[col]);
                let bound = mu * f.n;
                let a = force - bound - cd * dx;
                let b = -force - bound + cd * dx;
                let (m1, w1) = smooth_max(dx + gam * a, gam * mu_s);
                let (m2, w2) = smooth_max(-dx + gam * b, gam * mu_s);
                // the track's ends cap each corner (psi has none)
                let (end1, end2) = (m1 > room.0, m2 > room.1);
                let (m1, w1) = if end1 { (room.0, 0.0) } else { (m1, w1) };
                let (m2, w2) = if end2 { (room.1, 0.0) } else { (m2, w2) };
                if let Some(sig) = sig.as_deref_mut() {
                    sig.push(
                        u8::from(w1 > 0.0) + 2 * u8::from(w2 > 0.0) + 4 * u8::from(end1 || end2),
                    );
                }
                r[row] = (dx - m1 + m2) / gam;
                // d r = (d dx - w1 (d dx + gam da) + w2 (-d dx + gam db)) / gam, da = dF - mu dN -
                // cd d dx, db = -dF - mu dN + cd d dx; d dx = len on its own column
                let ca = -w1;
                let cb = w2;
                // d r = cx d dx + (ca - cb) dF - mu (ca + cb) dN, cx = (1 - w1 - w2) / gam - cd (ca - cb)
                let (cf, cn) = (ca - cb, -mu * (ca + cb));
                let cx = (1.0 - w1 - w2) / gam - cd * cf;
                jm[row * n + rb + col] += cx * len;
                for (a_, &fi) in ctx.free.iter().enumerate() {
                    jm[row * n + a_] += h * (cf * dforce.q[fi] + cn * f.dn.q[fi]);
                }
                for cc in 0..ns {
                    jm[row * n + nf + cc] += cf * dforce.s[cc] + cn * f.dn.s[cc];
                }
                for m in 0..nr {
                    jm[row * n + rb + m] += cf * dforce.rz[m] + cn * f.dn.rz[m];
                }
            }
        }
    }

    /// Coordinate i's momentum row's columns on the coupling block (rung
    /// U.3): `-J_i` a coupling, `J = dphi/dq` (1 on b's coordinate, `-rho` on
    /// a's), as a stop's column is `-jg_i`: the row is `m dv / h - Q` and Q
    /// holds `J^T lc`; then on the loss block (rung U.4), -1 where the loss
    /// is on coordinate i (`cols` runs from the coupling block to the row's
    /// end).
    fn coupling_cols(&self, i: usize, ctx: &Ctx, cols: &mut [f64]) {
        let nc = self.model.couplings.len();
        let (cc, lcols) = cols.split_at_mut(nc);
        for (c, col) in self.model.couplings.iter().zip(cc) {
            if i == c.b {
                *col -= 1.0;
            }
            if i == c.a {
                *col += c.rho;
            }
        }
        for (&k, col) in self.model.lossy.iter().zip(lcols) {
            if self.loss_coord(k, ctx) == i {
                *col -= 1.0;
            }
        }
    }

    /// The force each lossy coupling's loss is booked at over the step
    /// being committed (rung AF.4, 1.21.1's item 3, the owner's Q2 (a);
    /// [`Solver::fl_book`]), `Model::lossy`'s order.
    ///
    /// On every step but a catch it is the loss row's own `fl`.  On a
    /// **catch step** of a coupling with backlash the row's force is
    /// impulsive: the band's seated row brings the mesh's relative rate
    /// `v_b - rho v_a` to 0 within a step or two, so the mesh force carries
    /// the impulse `drel / s` that does it, and its loss `c |L| |dq|` books the
    /// catch's energy, which does not shrink with h (issue 0012: 0.1349 J
    /// over the catch's two steps, then 3.08e-6 J a step).  That energy is
    /// the inelastic catch's, which `balance` already holds, not the mesh's
    /// slip work.  The catch step books the slip at the force the mesh passes
    /// net of that impulse instead: `T_reg = T - drel / s`, T the force on b
    /// through the mesh (`lc`, and the loss `f` where the loss is on b's
    /// coordinate), `drel` the relative rate's change over the step (end less
    /// start), and `s` the relative rate's response to a unit mesh force over
    /// the step ([`Solver::mesh_compliance`]), every other row of the step
    /// active: a train, a pin or a cord behind b brings its inertia into s, so
    /// the impulse that brings it to speed is taken out with b's (attempt 1
    /// took b's own inertial force alone, and a train behind the catch
    /// booked the catch's energy as 1.21.0 did: its verifier's 0.165 J
    /// against 0.0304).  For b alone `s = h / m_b` and `T_reg` is the other
    /// forces on b.  The booking is `c |s_r T_reg|` (`s_r` `rho` where the
    /// loss is on a's coordinate, a's bound `c |rho lc|`, 1 on b's; never
    /// more than the row's own `|f|`, the estimate never adding a loss) times
    /// the move after contact: the step's move of the loss's coordinate less
    /// its start rate times the time the band took to close at the start's
    /// relative rate, `(e - phi0) / rel0` within the step, e the edge it ends
    /// on (0 where the step starts seated or opening).  A motor's crank that
    /// crosses the band's last stretch at speed made most of its catch
    /// step's move before the teeth met (the verifier's motor variant: 1.2e-3
    /// rad of the step's 1.2e-3, 1.9e-4 J booked on it at 1.21.0's rule and
    /// 4.5e-5 J at the load without it, 1.9e-8 J a step after); a resting b's
    /// is all after (issue 0012's).  The start rate held to contact leaves an
    /// error of order h, not the impulse's order one.  Where the loss is on
    /// a's coordinate its row's force, c |rho lc|, is impulsive with lc and
    /// moves the relative rate too, so s has it in (`mesh_compliance` keeps
    /// the loss row): held, the loss's share of the impulse read as the force
    /// the mesh passes, and a heavy crank's catch booked 8.8e-5 J against a
    /// steady 7.3e-7 J (attempt 2's verifier's defect 1; rung AF.4 attempt
    /// 3).  Where the response cannot be had (the solve singular, s not
    /// positive) the row's own force is booked, as 1.21.0 did.
    ///
    /// The catch test: the band seated at the step's end (the row's own
    /// [`Solver::coupling_seat`] at `q1` and `lc`), and at its start either
    /// open (`|phi|` short of the edge by more than the edge's tolerance,
    /// `newton_tol gam`, gam the coupling's own (rung AI.6) at the model's
    /// step, the largest) or with the
    /// mesh's relative rate above what a seated mesh's rows leave it: two
    /// edges' tolerance and phi's rounding over the last step, `(2 newton_tol
    /// gam + 4 eps (|q_b| + |rho q_a| + |lay|)) / h_last`.  A seated train
    /// accelerating smoothly stays within that, and its inertial share is real
    /// mesh friction there; a coupling with no backlash has no catch.
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn loss_booking(&mut self, ev: &Eval, ctx: &Ctx, h: f64, dq: &[f64]) -> Vec<f64> {
        let h0 = if self.h_last > 0.0 { self.h_last } else { h };
        let mt = self.train_masses(&ctx.free).into_owned();
        let groups = coord_groups(&self.model);
        let mut out = Vec::with_capacity(ev.fl.len());
        for (j, &f) in ev.fl.iter().enumerate() {
            let k = self.model.lossy[j];
            let c = &self.model.couplings[k];
            // the coupling's own gam (rung AI.6): its seat as its row reads it, and its edge's
            // tolerance at the model's step, as the monitor's (`run::coupling_edge_tol`)
            let gam = gam_coupling((&mt, &groups), h, &ctx.free, c);
            let edge_tol =
                self.model.newton_tol * gam_coupling((&mt, &groups), self.model.h, &ctx.free, c);
            if c.beta <= 0.0 || Self::coupling_seat(c, &ev.q1, ev.lc[k], gam).1 == 0 {
                out.push(f);
                continue;
            }
            let phi0 = self.q[c.b] - c.rho * self.q[c.a] - c.lay;
            let round = 4.0
                * f64::EPSILON
                * (self.q[c.b].abs() + (c.rho * self.q[c.a]).abs() + c.lay.abs());
            // open at the start: short of the edge by more than the seated row's tolerance and
            // phi's rounding (a motor's angle of hundreds of radians rounds phi by more than
            // `newton_tol gam`, and a seated step read as open would book its move as an
            // approach; rung AF.4 attempt 2, the gearbox's measurement)
            let open0 = phi0.abs() < c.beta - edge_tol - round;
            let rel0 = self.v[c.b] - c.rho * self.v[c.a];
            if !open0 && rel0.abs() <= (2.0 * edge_tol + round) / h0 {
                out.push(f);
                continue;
            }
            let (a, b, rho, loss, beta, lay) = (c.a, c.b, c.rho, c.loss, c.beta, c.lay);
            let Some(s) = self.mesh_compliance(ev, ctx, j) else {
                out.push(f);
                continue;
            };
            let i = self.loss_coord(k, ctx);
            let on_b = if i == b { f } else { 0.0 };
            let drel = (ev.v1[b] - rho * ev.v1[a]) - rel0;
            let reg = ev.lc[k] + on_b - drel / s;
            let sr = if i == a { rho } else { 1.0 };
            // the move after contact: the step's less the approach at the start's rate until the
            // band closed, (e - phi0) / rel0 into the step (0 where it starts seated or opens)
            let edge = beta.copysign(ev.q1[b] - rho * ev.q1[a] - lay);
            let close = if open0 && (edge - phi0) * rel0 > 0.0 {
                ((edge - phi0) / rel0).min(h)
            } else {
                0.0
            };
            let after = (dq[i] - self.v[i] * close).abs().min(dq[i].abs());
            let bound = (loss * (sr * reg).abs()).min(f.abs());
            out.push(if dq[i] == 0.0 {
                0.0
            } else {
                -(bound * after / dq[i].abs()).copysign(dq[i])
            });
        }
        out
    }

    /// The mesh's relative rate's response to its force over the step being
    /// committed (rung AF.4, attempt 2; [`Solver::loss_booking`]'s `s`), for
    /// lossy coupling j (`Model::lossy`'s order): `d(v_b - rho v_a) / d lc`
    /// with every other row of the step active, the Delassus operator of a
    /// time-stepping contact solver (Moreau; Acary and Brogliato's `W = H^T
    /// M^-1 H` with the other constraints condensed in), read off the step's
    /// own Newton matrix at its solution: the coupling's row replaced by `lc`
    /// held, and its loss row by `f` held where the loss is on b's coordinate
    /// (f then acts on b beside lc, `loss_booking`'s T = lc + f), one solve
    /// for a unit `lc`.  On a's coordinate the loss row stays the step's own,
    /// so its force follows lc as in the step and its share of the catch's
    /// impulse on a is in s (rung AF.4 attempt 3).  The stiffness
    /// of a cord, a pin's rows, another coupling's rows and the friction rows'
    /// branches are in it as the step had them.
    ///
    /// The evaluation is made again at the step's unknowns (`Eval::x`), which
    /// moves the tangent points' warm start and the rescue's active set;
    /// both are put back, so the next step starts as it would have.  None
    /// where the unknowns were not kept, the evaluation fails, the solve is
    /// least-norm (the matrix singular with the mesh's rows held) or the
    /// response is not positive and finite.
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn mesh_compliance(&mut self, ev: &Eval, ctx: &Ctx, j: usize) -> Option<f64> {
        let md = &self.model;
        let k = md.lossy[j];
        let (a, b, rho) = (md.couplings[k].a, md.couplings[k].b, md.couplings[k].rho);
        let cb = ctx.free.len() + md.ns + md.stops.len() + md.fric.len() + self.rz.len();
        let (row, lrow) = (cb + k, cb + md.couplings.len() + j);
        let n = ev.x.len();
        if lrow >= n {
            return None;
        }
        let (warm, sig) = (self.warm.clone(), self.sig.clone());
        let sys = self.system(&ev.x, ctx);
        self.warm = warm;
        self.sig = sig;
        let (_, mut jm, _) = sys.ok()?;
        // the loss row held only where the loss is on b's coordinate (its f acts on b beside lc,
        // `loss_booking`'s T = lc + f); on a's it stays the step's own row, so a slipping loss
        // follows the unit lc as it did in the step and its impulse on a is in s (rung AF.4
        // attempt 3, attempt 2's verifier's defect 1: a heavy crank's catch booked 38.6 N m
        // against the 0.695 the mesh passed)
        let on_b = self.loss_coord(k, ctx) == b;
        for held in [row, lrow] {
            if held == lrow && !on_b {
                continue;
            }
            jm[held * n..(held + 1) * n].fill(0.0);
            jm[held * n + held] = 1.0;
        }
        let mut rhs = zeros(n);
        rhs[row] = -1.0;
        let (dx, how) = newton_dir(&jm, &rhs).ok()?;
        if how == How::LeastNorm {
            return None;
        }
        let s: f64 = ctx
            .free
            .iter()
            .zip(&dx)
            .map(|(&fi, d)| {
                let jb = if fi == b { 1.0 } else { 0.0 };
                let ja = if fi == a { -rho } else { 0.0 };
                (jb + ja) * d
            })
            .sum();
        (s.is_finite() && s > 0.0).then_some(s)
    }

    /// The coordinate coupling k's loss acts on at the step (rung U.4): a's,
    /// where a is free; b's where a is given (or held) at the step, since a
    /// given coordinate's friction enters no free row (rung 5.2) and the
    /// loss would be lost ([`Solver::loss_rows`]).
    fn loss_coord(&self, k: usize, ctx: &Ctx) -> usize {
        let c = &self.model.couplings[k];
        if ctx.presi.contains(&c.a) { c.b } else { c.a }
    }

    /// The couplings' loss rows (rung U.4, goal-v1.12.0's item 1, U.0's
    /// section 5), one a lossy coupling from row `cb + nc` on, each in N (or
    /// N m), after the coupling rows: the mesh's friction, bounded by the
    /// force it transmits, c = 1 / eta - 1 times it, in the friction row's
    /// box form.
    ///
    /// **a free** (its coordinate the loss's): `f = clip(f - k v_a, -N, N)`,
    /// N = c |rho lc|, k = `m_a` / h, the friction row's (`system`'s "slide
    /// friction rows") with its bound moving with the step's own multiplier:
    /// the slip branch `r = f - N sign(tr)` has the column `-sign(tr) c |rho|
    /// sign(lc)` on lc (rung E.1's lesson: the bound's own derivative).
    /// Driving from a, a's torque is `rho lc (1 + c)`, so eta of a's power
    /// reaches b; driven from b, a receives `rho lc (1 - c)`, 2 - 1 / eta of
    /// it; at eta <= 1/2 (c >= 1) the stick branch holds `v_a` = 0 under any
    /// load on b, and the coupling holds b with it: the worm's lock, a
    /// consequence of the bound, not a flag.
    ///
    /// **a given at the step** (a table, a held no-back), b free: a given
    /// coordinate's friction enters no free row (rung 5.2's `r = f`), so the
    /// loss is on b's coordinate, a's bound c |rho L| scaled by 1 / |rho| to
    /// c |L|, L the force the mesh passes to b net of its loss.  On b the
    /// multiplier carries the loss too (b's balance is lc + f + the rest), so
    /// L = lc + f and the row is the slip at the given rate's sign, `r = f +
    /// c |lc + f| sign(w)`, w = rho `v_a` (b's rate through the mesh): a stick
    /// row would repeat the coupling's own `v_b` row, singular; `r = f` where
    /// the given rate is 0 (no work).  The given drive then reads `rho W (1 +
    /// c)` driving a load W and `rho W (1 - c)` driven by it, a free a's law;
    /// with the bound c |lc| alone, b's balance driving would be `lc (1 - c)
    /// = W`, the share 2 - 1 / eta forward and no solution at all at c >= 1
    /// (`lc - c |lc| <= 0`: a given worm could not lift).  The block in (lc,
    /// f) is `[[-1, -1], [c s, 1 + c s]]`, s = sign(w) sign(L), det -1.
    ///
    /// **Held downstream** (rung U.4, attempt 2): a sticking stage whose b is
    /// the a of a lossy stage sticking with strict slack.  Both stick rows
    /// would hold the same rate twice (`v_b = rho v_a` through the coupling
    /// row), the train held twice over and the split of the holding between
    /// the stages undetermined: the least-norm solve (`SINGULAR_PIVOT`) on
    /// about every other step of a held two-stage lock (attempt 1's
    /// verifier's question 2).  The textbook's split is taken instead, as a
    /// pivoting solver leaves a redundant row out of its basis: the load's
    /// torque reaches the stage nearest it first, which holds it, so the
    /// upstream stage's row is `r = f` (f = 0, inside its box; a is held
    /// through its own coupling row).  Strict slack downstream: a stage at
    /// its bound exactly cannot hold alone, and the upstream stick takes the
    /// rest.  At eta = 1/2 exactly downstream (the bound met), measured by
    /// rung U.9 (U.4's verifier's note 2) in
    /// `a_held_two_stage_coupling_train_is_held_by_the_stage_nearest_the_load`:
    /// with the upstream stage under one half (0.4 / 0.5) the textbook's
    /// split still holds, one least-norm direction a run as at 0.4 / 0.4;
    /// with both at one half (0.5 / 0.5) the split stays least-norm on 207
    /// of 5000 steps.  So does a motor-loaded held lock (U.4's verifier's
    /// question 1: a rising torque on a bringing the stage nearest the load
    /// to its bound).  Both are the owner's ruling on that question: the
    /// least-norm direction is the per-step path there, at most one a step,
    /// the totals (the output torque, the speed, the loss) determinate and
    /// the split between the stages one admissible one.
    ///
    /// Open band (the coupling row's `lc` alone): `r = f`, no force through
    /// the teeth and no loss.  The rescue's active set gets a code a row (0
    /// stick, open or given at rest, 1 slipping down, 2 up, 3 held
    /// downstream).
    #[expect(
        clippy::many_single_char_names,
        reason = "the row's quantities, named as in the doc"
    )]
    fn loss_rows(
        &self,
        ev: &Eval,
        ctx: &Ctx,
        (cb, det): (usize, &determined::Determined),
        (r, jm): (&mut [f64], &mut [f64]),
        mut sig: Option<&mut Vec<u8>>,
    ) {
        let n = r.len();
        let h = ctx.h;
        let nc = self.model.couplings.len();
        let lb = cb + nc;
        // each coupling's own gam (rung AI.6), its seat read as its row reads it
        let mt = self.train_masses(&ctx.free);
        let groups = coord_groups(&self.model);
        let gam = |c: &crate::model::Coupling| gam_coupling((&mt, &groups), h, &ctx.free, c);
        for (j, &k) in self.model.lossy.iter().enumerate() {
            let row = lb + j;
            let c = &self.model.couplings[k];
            let (f, l) = (ev.fl[j], ev.lc[k]);
            let open = Self::coupling_seat(c, &ev.q1, l, gam(c)).1 == 0;
            let mut code = 0;
            if open {
                r[row] = f;
                jm[row * n + row] = 1.0;
            } else if let Some(sf) = self.soft {
                // the soft mode (rung AI.1, `soft`), on every closed row (the held-downstream
                // rule's f = 0 too: it exists for the box's repeated stick, and the soft row has
                // 1 on f): r = f + B phi(v_a), v_t a's ([`Solver::coord_lever`]).  a given: the
                // box's sign(rho v_a) smoothed, r = f + loss |lc + f| sign(rho) phi(v_a), its
                // columns on f and lc; a free: B = loss |rho lc|, B phi' on a's rate, phi loss
                // |rho| sign(lc) on lc
                let (p, dp) = soft::phi(ev.v1[c.a], sf.vt(self.coord_lever(c.a)));
                jm[row * n + row] = 1.0;
                if ctx.presi.contains(&c.a) {
                    let (p, sl) = (1.0f64.copysign(c.rho) * p, 1.0f64.copysign(l + f));
                    r[row] = f + c.loss * (l + f).abs() * p;
                    jm[row * n + row] += c.loss * sl * p;
                    jm[row * n + cb + k] = c.loss * sl * p;
                } else {
                    let bound = c.loss * (c.rho * l).abs();
                    r[row] = f + bound * p;
                    if let Some(a_) = ctx.free.iter().position(|&fi| fi == c.a) {
                        jm[row * n + a_] = bound * dp;
                    }
                    jm[row * n + cb + k] = p * c.loss * c.rho.abs() * 1.0f64.copysign(l);
                }
            } else if det.loss(j) {
                // held downstream (rung U.4, attempt 2), and with it every loss row whose a's rate
                // the other active rows fix (rung AI.7, `Solver::determined`): the slip at a's
                // rate's sign, 0 at rest within the stick row's own acceptance
                let kf = mt[c.a].max(1e-12) / h;
                let v = ev.v1[c.a];
                let mut ja = vec![0.0; ev.q1.len()];
                ja[c.a] = 1.0;
                if self.determined_rest((kf, v, det.loss_rest(j)), &ja, &ev.q1, h) {
                    r[row] = f;
                    jm[row * n + row] = 1.0;
                    code = 3;
                } else {
                    let bound = c.loss * (c.rho * l).abs();
                    let st = -(1.0f64.copysign(v));
                    r[row] = f - bound * st;
                    jm[row * n + row] = 1.0;
                    jm[row * n + cb + k] = -st * c.loss * c.rho.abs() * 1.0f64.copysign(l);
                    code = 1 + u8::from(st > 0.0);
                }
            } else if ctx.presi.contains(&c.a) {
                let w = c.rho * ev.v1[c.a];
                if w == 0.0 {
                    r[row] = f;
                    jm[row * n + row] = 1.0;
                } else {
                    let (sw, sl) = (1.0f64.copysign(w), 1.0f64.copysign(l + f));
                    r[row] = f + c.loss * (l + f).abs() * sw;
                    jm[row * n + row] = 1.0 + c.loss * sw * sl;
                    jm[row * n + cb + k] = c.loss * sw * sl;
                    code = if w > 0.0 { 1 } else { 2 };
                }
            } else {
                let kf = mt[c.a].max(1e-12) / h;
                let tr = f - kf * ev.v1[c.a];
                let bound = c.loss * (c.rho * l).abs();
                if tr.abs() <= bound {
                    r[row] = kf * ev.v1[c.a];
                    if let Some(a_) = ctx.free.iter().position(|&fi| fi == c.a) {
                        jm[row * n + a_] = kf;
                    }
                } else {
                    let st = 1.0f64.copysign(tr);
                    r[row] = f - bound * st;
                    jm[row * n + row] = 1.0;
                    jm[row * n + cb + k] = -st * c.loss * c.rho.abs() * 1.0f64.copysign(l);
                    code = 1 + u8::from(tr > 0.0);
                }
            }
            if let Some(sig) = sig.as_deref_mut() {
                sig.push(code);
            }
        }
    }

    /// A coupling's `phi = q_b - rho q_a - lay` at `q1` and its piece of the
    /// mid form at the multiplier `lc` (rung U.3, [`Solver::coupling_rows`]):
    /// 0 open, -1 seated at the band's bottom edge, 1 at its top, 2 the
    /// equality of backlash 0 (every `lc`).
    fn coupling_seat(c: &crate::model::Coupling, q1: &[f64], lc: f64, gam: f64) -> (f64, i8) {
        let phi = q1[c.b] - c.rho * q1[c.a] - c.lay;
        if c.beta <= 0.0 {
            return (phi, 2);
        }
        let z = phi - gam * lc;
        let side = if z > c.beta {
            1
        } else if z < -c.beta {
            -1
        } else {
            0
        };
        (phi, side)
    }

    /// The couplings' rows of the step's system (rung U.3, goal-v1.12.0's
    /// item 1, U.0's section 4), one a coupling from row `cb` on, each in N
    /// (or N m): the band `|phi| <= beta` in mid form,
    ///
    /// ```text
    /// r = (phi - mid(-beta, phi - gam lc, beta)) / gam,   gam = h^2 / m_row
    /// ```
    ///
    /// (`m_row` the mass of the free coordinate the row moves most, its mass
    /// over J^2, the larger mass on a tie, each in its own units, rung AI.6's
    /// `gam_row`; `max(m)` over every coordinate until 1.23.1).
    ///
    /// the stop's two branches on one multiplier of either sign: inside the
    /// band `r = lc` (the teeth apart, no force, phi free; `dr/dlc` 1), past
    /// the top `r = (phi - beta) / gam` (b led as far as the teeth let it,
    /// lc < 0 holds it), past the bottom `r = (phi + beta) / gam` (lc > 0),
    /// each seated branch `h J_i / gam` on a free rate (`q1 = q0 + h v1`),
    /// as a seated stop's is.  At backlash 0 the row is the equality `phi /
    /// gam`, d = 0 at every step, whatever `lc`.
    ///
    /// Why one row and not two stops (U.0's section 4): the band as two
    /// stops, `beta - phi >= 0` and `phi + beta >= 0` each with its own force,
    /// has at backlash 0 two rows `-h J / gam` and `h J / gam` on columns
    /// `+J^T` and `-J^T`, one minus the other, so only the forces' difference
    /// is determined: the Jacobian singular (U.0's 3 x 3 on `gear_hoist`'s
    /// numbers, det 0), every step a least-norm direction, and just above
    /// backlash 0 the two rows chattering across a gap of roundoff.  The mid
    /// form's saddle `[[M/h + K, -J^T], [h J / gam, 0]]` has determinant
    /// `(h / gam) J (M/h + K)^-1 J^T det(M/h + K)`, nonzero whenever J has a
    /// free coordinate.  A seated edge holds phi at the edge exactly (the
    /// row is linear in q), so unlike a stop it needs no `GAP_HOLD`.
    ///
    /// The rescue's active set gets a code a coupling (0 open, 1 seated at
    /// the bottom, 2 at the top, 3 the equality), and [`Solver::fixed_reach`]
    /// a seated row's reach from q0.
    fn coupling_rows(
        &self,
        ev: &Eval,
        ctx: &Ctx,
        cb: usize,
        (r, jm): (&mut [f64], &mut [f64]),
        mut sig: Option<&mut Vec<u8>>,
    ) {
        let n = r.len();
        let h = ctx.h;
        let mt = self.train_masses(&ctx.free);
        let groups = coord_groups(&self.model);
        for (k, c) in self.model.couplings.iter().enumerate() {
            let row = cb + k;
            let gam = gam_coupling((&mt, &groups), h, &ctx.free, c);
            let (phi, side) = Self::coupling_seat(c, &ev.q1, ev.lc[k], gam);
            if let Some(sig) = sig.as_deref_mut() {
                sig.push(match side {
                    0 => 0,
                    -1 => 1,
                    1 => 2,
                    _ => 3,
                });
            }
            if side == 0 {
                r[row] = ev.lc[k];
                jm[row * n + row] = 1.0;
                continue;
            }
            let edge = match side {
                1 => c.beta,
                -1 => -c.beta,
                _ => 0.0,
            };
            r[row] = (phi - edge) / gam;
            for (a_, &fi) in ctx.free.iter().enumerate() {
                if fi == c.b {
                    jm[row * n + a_] += h / gam;
                }
                if fi == c.a {
                    jm[row * n + a_] -= h * c.rho / gam;
                }
            }
        }
    }

    /// One step of h (`_solve`): the evaluation at its end and its
    /// context, or None when Newton fails.  The no-back's hold while a
    /// motor's duty is 0: a two-way no-back holds its joint; a one-way
    /// no-back (rung 5.2) lets it turn the way it frees - the step is
    /// solved with the joint free, and again held if the joint then turned
    /// the other way (a ratchet: the hold is decided each step, as a
    /// stop's contact is).
    fn solve(&mut self, h: f64, t1: f64) -> Result<Option<(Eval, Ctx)>, Error> {
        let md = &self.model;
        // (coordinate, its no-back's way) for each no-back whose motor's duty table is 0 at t1
        let off: Vec<(usize, i8)> = (0..md.nq())
            .filter_map(|i| match (md.noback[i], &md.motor[i]) {
                (Some(w), Some(m)) if m.duty(t1) == 0.0 => Some((i, w)),
                _ => None,
            })
            .collect();
        let hold: Vec<usize> = off
            .iter()
            .filter(|(_, w)| *w == 0)
            .map(|(i, _)| *i)
            .collect();
        let res = self.solve_held(h, t1, &hold)?;
        if let Some((ev, _)) = &res {
            let back: Vec<usize> = off
                .iter()
                .filter(|(i, w)| *w != 0 && ev.v1[*i] * f64::from(*w) < 0.0)
                .map(|(i, _)| *i)
                .collect();
            if !back.is_empty() {
                let both: Vec<usize> = hold.iter().chain(&back).copied().collect();
                return self.solve_held(h, t1, &both);
            }
        }
        Ok(res)
    }

    /// One step of h with the coordinates `hold` held where they are
    /// besides the prescribed ones (`_solve_held`): the predictor, Newton
    /// with its backtracking line search.  `t1` is the step's end on the
    /// run's clock (rung S.1: computed from a count of steps by the caller,
    /// not `t + h`).
    #[expect(
        clippy::too_many_lines,
        reason = "the predictor and Newton's loop in one procedure, as the original's; rung U.3's coupling block took it past the limit by its line"
    )]
    fn solve_held(
        &mut self,
        h: f64,
        t1: f64,
        hold: &[usize],
    ) -> Result<Option<(Eval, Ctx)>, Error> {
        let nq = self.model.nq();
        // sorted({prescribed and not yet released} | hold)
        let presi: Vec<usize> = (0..nq)
            .filter(|&i| {
                (self.model.pres[i].is_some() && !self.model.released(i, t1)) || hold.contains(&i)
            })
            .collect();
        let free: Vec<usize> = (0..nq).filter(|i| !presi.contains(i)).collect();
        // a prescribed coordinate at its table's value, a held one where it is
        let qp: Vec<f64> = presi
            .iter()
            .map(|&i| self.model.pres[i].as_ref().map_or(self.q[i], |p| p.at(t1)))
            .collect();
        let mut vp = zeros(nq);
        for (a, &i) in presi.iter().enumerate() {
            vp[i] = (qp[a] - self.q[i]) / h;
        }
        // each stop's held gap (`Solver::stop_gref`) at this attempt's h, and the rows in a hold
        // whose references the step brings back toward the band (rung AM.4)
        self.seat_h = h;
        self.seat_prepare(h);
        let gref: Vec<f64> = (0..self.last.g.len()).map(|i| self.stop_gref(i)).collect();
        let mom0 = if self.model.tree.has_chains() {
            self.momenta(&self.last.joints, &self.v)
        } else {
            Vec::new()
        };
        let ctx = Ctx {
            free,
            presi,
            qp,
            vp,
            h,
            t1,
            gref,
            mom0,
        };
        // The predictor: the last step's rates carried on (velocity at its acceleration, every node
        // sliding at its rate, the stop and friction forces as they were).  A node sliding steadily
        // then starts in its sliding state; from rest (v = v0, ds = 0) the semi-smooth Newton
        // thrashed between stick and the two slides, ~6 iterations a step (rung T.1's tackle).
        let ratio = if self.h_last == 0.0 {
            0.0
        } else {
            h / self.h_last
        };
        let mut x: Vec<f64> = ctx
            .free
            .iter()
            .map(|&i| self.v[i] + ratio * self.dv[i])
            .collect();
        x.extend(self.s.iter().zip(&self.ds).map(|(s, d)| s + ratio * d));
        x.extend_from_slice(&self.lam);
        x.extend_from_slice(&self.ff);
        // the runner block (rung K.3) carried on at its last rate, as `s`: empty without a runner
        x.extend(self.rz.iter().zip(&self.drz).map(|(z, d)| z + ratio * d));
        // the coupling block (rung U.3) as it was, as the stops' forces: empty without a coupling;
        // the loss block (rung U.4) as it was, as the friction's forces: empty without a loss
        x.extend_from_slice(&self.lc);
        x.extend_from_slice(&self.fl);
        // the loop block (rung W.3) as it was, as the couplings': empty without a pin or a slot
        x.extend_from_slice(&self.lp);
        // the contact block (rung Y.3) as it was, as the stops' forces, then its friction forces
        // (rung Y.4) as the slides' are: empty without a contact
        x.extend_from_slice(&self.lk);
        x.extend_from_slice(&self.fk);
        // the law block (rung Z.3) as it was, as the stops' forces: empty without a law
        x.extend_from_slice(&self.ll);
        // its friction forces (rung Z.4) as they were, as the contacts': empty without a law
        x.extend_from_slice(&self.lf);
        if self.rescue == Rescue::Smooth {
            return Ok(self.smooth_newton(x, &ctx)?.map(|e| (e, ctx)));
        }
        let (mut r, mut jm, mut ev) = self.system(&x, &ctx)?;
        // the iterate of the least residual so far (rung S.3): a Newton that stalls at float64's
        // floor wanders about it, the line search taking a worse trial at its shortest, and its
        // last iterate can be out of the floor's reach where an earlier one was in it
        // (`accept_stalled`)
        let mut best = (f64::INFINITY, Vec::new());
        let iters = match self.rescue {
            Rescue::Off => self.model.newton_max,
            _ => RESCUE_NEWTON * self.model.newton_max,
        };
        for _ in 0..iters {
            self.counters.newton_iters += 1;
            let rmax = max_abs(&r);
            if rmax < self.model.newton_tol {
                return Ok(Some((ev, ctx)));
            }
            if rmax < best.0 {
                best.0 = rmax;
                best.1.clone_from(&x);
            }
            // the rescue's Newton (rung G.3) does not chase rows at float64's floor
            // (`Solver::floor_filter`): its direction is from R with those rows zeroed, and the
            // step is taken once every other row is under newton_tol
            // and neither does the regularized fallback's (rung AI.2, `Solver::regularize`): at
            // the halving's floor a contact's or a loop's row stands at float64's floor while the
            // smooth friction rows settle (#21's and #22's minimal scenes stopped there without it)
            let rf = match (self.rescue, self.soft) {
                (Rescue::Off, None) => None,
                _ => Some(self.floor_filter(&r, &jm, &x, &ev, &ctx)),
            };
            if rf
                .as_ref()
                .is_some_and(|rf| max_abs(rf) < self.model.newton_tol)
            {
                self.counters.at_floor += 1;
                return Ok(Some((ev, ctx)));
            }
            let (dx, how) =
                newton_dir(&jm, rf.as_deref().unwrap_or(&r)).map_err(|e| Error::Numerical(e.0))?;
            if how == How::LeastNorm {
                self.counters.least_norm += 1;
            }
            // R . R summed in order (rung C.2)
            let merit = inner(&r, &r);
            let next = self.line_search(&x, &dx, merit, &ctx)?;
            let Some((xn, (rn, jn, evn))) = next else {
                return Ok(self
                    .accept_stalled(&r, &jm, &x, ev, &best.1, &ctx)
                    .map(|e| (e, ctx)));
            };
            x = xn;
            r = rn;
            jm = jn;
            // the iterate's evaluation is never read again (rung AL.8: its storage to the store)
            let old = std::mem::replace(&mut ev, evn);
            self.recycle(old);
        }
        Ok(self
            .accept_stalled(&r, &jm, &x, ev, &best.1, &ctx)
            .map(|e| (e, ctx)))
    }

    /// The line search along Newton's direction `dx` from `x`, whose merit
    /// is `merit`: the backtracking ([`Solver::backtrack`]), in the rescue
    /// after its own search where that finds no trial (rung G.3,
    /// [`Solver::rescue_search`]).
    fn line_search(
        &mut self,
        x: &[f64],
        dx: &[f64],
        merit: f64,
        ctx: &Ctx,
    ) -> Result<Option<Trial>, Error> {
        if self.rescue != Rescue::Off
            && let Some(t) = self.rescue_search(x, dx, merit, ctx)?
        {
            return Ok(Some(t));
        }
        self.backtrack(x, dx, merit, ctx)
    }

    /// The backtracking line search along Newton's direction `dx` from `x`
    /// (semi-smooth: full steps mostly), on the residual's size against
    /// `merit` (R . R): the last trial it took, which is the next
    /// iteration's, or None when that one could not be evaluated (rung G.3:
    /// taken out of [`Solver::solve_held`] as it was, the rescue's search
    /// before it).
    fn backtrack(
        &mut self,
        x: &[f64],
        dx: &[f64],
        merit: f64,
        ctx: &Ctx,
    ) -> Result<Option<Trial>, Error> {
        let mut al = 1.0;
        let mut trial = None;
        for _ in 0..12 {
            let xn: Vec<f64> = x.iter().zip(dx).map(|(a, d)| a + al * d).collect();
            // The trial before is never the result once another is evaluated, yet it is held
            // until this one is built, as it always was: released first, it would take one n x n
            // Newton matrix off the peak (the contacts family's at N = 256 fell from 38,378,840
            // to 27,756,966 B, AL.8's record), which moves the scale ladder's measured heaps
            // (tests/fixtures/scale/at4gb.csv) and is left to a rung that re-measures them.  Replaced, its
            // storage goes to the store (rung AL.8, `Store`) at the point it was freed.
            match self.system(&xn, ctx) {
                Ok((rn, jn, evn)) => {
                    let mn = inner(&rn, &rn);
                    let stop = mn < merit || al < 1e-3;
                    if let Some((_, (_, _, old))) = trial.replace((xn, (rn, jn, evn))) {
                        self.recycle(old);
                    }
                    if stop {
                        break;
                    }
                }
                Err(Error::Tendon(_)) => trial = None,
                Err(e) => return Err(e),
            }
            al *= 0.5;
        }
        Ok(trial)
    }

    /// The rescue's line search (rung G.3, `Solver::rescue`) along Newton's
    /// direction `dx` from `x`, whose merit (R . R) is `merit`: the trial it
    /// takes, or None to backtrack as the first solve does.
    ///
    /// The full step, where it lowers the merit.  Where it does not and it
    /// lands on another active set (a node's piece, a segment taut or slack,
    /// a stop, a friction row's stick or slip), the first point along `dx`
    /// where the set changes, bisected to adjacent doubles of the step's
    /// share: just past it where that lowers the merit, else just before
    /// it, with the Jacobian from just past it (the other piece's one-sided
    /// Jacobian, an element of Clarke's generalized Jacobian at the
    /// corner).  The breakpoint step of a piecewise-smooth Newton (PATH's
    /// path search, Ferris and Munson).  G.2 traced the issue's step
    /// stalling in a period-2 cycle across a segment's slack corner, each
    /// piece's full step landing on the other and the backtracking
    /// accepting a worse trial at its shortest, and `friction_handover`'s
    /// crawling under the hold rule's jump.  Without the step to the corner
    /// `friction_handover` still stops at 0.6811 s, and without the Jacobian
    /// from past it the issue's minimal scene at 2.7377 s (G.3's ablation,
    /// its record).  A watchdog (up to three non-monotone full steps, G.2's
    /// probe 4) was tried and dropped: no case needed it, and the issue's
    /// scene ran further without it.  None where neither point lowers the
    /// merit: the caller backtracks.
    fn rescue_search(
        &mut self,
        x: &[f64],
        dx: &[f64],
        merit: f64,
        ctx: &Ctx,
    ) -> Result<Option<Trial>, Error> {
        let at = |al: f64| -> Vec<f64> { x.iter().zip(dx).map(|(a, d)| a + al * d).collect() };
        let sig0 = match self.system(x, ctx) {
            Ok(_) => std::mem::take(&mut self.sig),
            Err(Error::Tendon(_)) => return Ok(None),
            Err(e) => return Err(e),
        };
        let full = at(1.0);
        let (rf, jf, evf) = match self.system(&full, ctx) {
            Ok(t) => t,
            Err(Error::Tendon(_)) => return Ok(None),
            Err(e) => return Err(e),
        };
        let mf = inner(&rf, &rf);
        if mf < merit {
            return Ok(Some((full, (rf, jf, evf))));
        }
        if self.sig != sig0 {
            // the first change of the active set along dx, to adjacent doubles of alpha
            let (mut lo, mut hi) = (0.0f64, 1.0f64);
            for _ in 0..BREAK_BISECT {
                let mid = 0.5 * (lo + hi);
                if mid <= lo || mid >= hi {
                    break;
                }
                let same = match self.system(&at(mid), ctx) {
                    Ok(_) => self.sig == sig0,
                    Err(Error::Tendon(_)) => false,
                    Err(e) => return Err(e),
                };
                if same {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            // just past the breakpoint where that lowers the merit; else just before it with the
            // Jacobian from just past it (the other piece's one-sided Jacobian, an element of
            // Clarke's at the corner), so the next direction sees the piece the root lies on:
            // friction_handover's capstan slid with segment 6 slack, its residual segment 5's
            // 1e-7 N, and a direction on that piece stepped each iterate to just before segment 6
            // came taut, 0.5 % lower, never past it (just past read 2e-4 higher)
            let past = if hi > 0.0 && hi < 1.0 {
                match self.system(&at(hi), ctx) {
                    Ok(t) => Some(t),
                    Err(Error::Tendon(_)) => None,
                    Err(e) => return Err(e),
                }
            } else {
                None
            };
            if let Some((rh, jh, evh)) = past {
                if inner(&rh, &rh) < merit {
                    return Ok(Some((at(hi), (rh, jh, evh))));
                }
                if lo > 0.0 {
                    match self.system(&at(lo), ctx) {
                        Ok((rl, _, evl)) if inner(&rl, &rl) < merit => {
                            return Ok(Some((at(lo), (rl, jh, evl))));
                        }
                        Ok(_) | Err(Error::Tendon(_)) => {}
                        Err(e) => return Err(e),
                    }
                }
            }
        }
        Ok(None)
    }

    /// The rescue's third pass (rung G.3b, `Rescue::Smooth`): a smoothing
    /// Newton with continuation from the predictor `x`, the evaluation of
    /// the step it solved, or None.
    ///
    /// Each iteration evaluates the exact system at x and accepts it as the
    /// first solve does: every row under `newton_tol`, or every row the
    /// floor filter keeps under it ([`Solver::floor_filter`], counted in
    /// `at_floor`).  The evaluation returned is that exact one, so the
    /// smoothing only finds the point.  Otherwise the direction is Newton's
    /// on the smoothed system (every node row's two corners and every
    /// undamped segment's slack corner by `mu` in N, [`smooth_max`]), the
    /// step a backtracking search on the smoothed residual's size, and mu is
    /// cut to `SMOOTH_CUT` of the smoothed residual's largest row once a step
    /// lowers it, and by `SMOOTH_CUT` where no step does, never under
    /// `SMOOTH_FLOOR` `newton_tol`.  It starts at the exact residual's
    /// largest row.
    ///
    /// Why (G.3b's trace, attempt 1): at the issue's stall at 3.431337 s a
    /// converged cord rests at its slack corner within one double, its node
    /// held on the slack side by the drag alone (`NODE_DRAG / h`, seven to
    /// ten orders under `EA / L0`), so the breakpoint search
    /// ([`Solver::rescue_search`]) stops at that corner every iteration
    /// (alpha ~1e-7, a period-2 flip) while another cord carries the
    /// residual.  Smoothed, the corner is no breakpoint: the direction sees
    /// both pieces at once, weighted by where the iterate is, and steps
    /// across it (smoothing Newton methods for complementarity: Chen, Qi and
    /// Sun 1998; Kanzow 1996).
    fn smooth_newton(&mut self, mut x: Vec<f64>, ctx: &Ctx) -> Result<Option<Eval>, Error> {
        let tol = self.model.newton_tol;
        let floor = SMOOTH_FLOOR * tol;
        let mut mu = 0.0f64;
        let mut best = (f64::INFINITY, Vec::new());
        let mut last = None;
        for _ in 0..RESCUE_NEWTON * self.model.newton_max {
            self.counters.newton_iters += 1;
            self.smooth = 0.0;
            let (r, jm, ev) = match self.system(&x, ctx) {
                Ok(t) => t,
                Err(Error::Tendon(_)) => break,
                Err(e) => return Err(e),
            };
            let rmax = max_abs(&r);
            if rmax < tol {
                return Ok(Some(ev));
            }
            if max_abs(&self.floor_filter(&r, &jm, &x, &ev, ctx)) < tol {
                self.counters.at_floor += 1;
                return Ok(Some(ev));
            }
            if rmax < best.0 {
                best.0 = rmax;
                best.1.clone_from(&x);
            }
            last = Some((r, jm, ev, x.clone()));
            if mu == 0.0 {
                mu = rmax.max(floor);
            }
            self.smooth = mu;
            let step = self.smooth_step(&x, ctx);
            self.smooth = 0.0;
            match step? {
                Some((xn, mn)) => {
                    x = xn;
                    mu = (SMOOTH_CUT * mn).min(mu).max(floor);
                }
                None if mu > floor => mu = (SMOOTH_CUT * mu).max(floor),
                None => break,
            }
        }
        self.smooth = 0.0;
        let Some((r, jm, ev, xl)) = last else {
            return Ok(None);
        };
        Ok(self.accept_stalled(&r, &jm, &xl, ev, &best.1, ctx))
    }

    /// One step of [`Solver::smooth_newton`] at the smoothing `self.smooth`:
    /// Newton's direction on the smoothed system at `x`, and the first trial
    /// of a halving search that lowers the smoothed residual's size (R . R),
    /// with its largest row; None where none does in `BREAK_BISECT` halvings.
    fn smooth_step(&mut self, x: &[f64], ctx: &Ctx) -> Result<Option<(Vec<f64>, f64)>, Error> {
        let (rs, js, _) = match self.system(x, ctx) {
            Ok(t) => t,
            Err(Error::Tendon(_)) => return Ok(None),
            Err(e) => return Err(e),
        };
        let (dx, how) = newton_dir(&js, &rs).map_err(|e| Error::Numerical(e.0))?;
        if how == How::LeastNorm {
            self.counters.least_norm += 1;
        }
        let merit = inner(&rs, &rs);
        let mut al = 1.0;
        for _ in 0..BREAK_BISECT {
            let xn: Vec<f64> = x.iter().zip(&dx).map(|(a, d)| a + al * d).collect();
            if xn == x {
                break;
            }
            match self.system(&xn, ctx) {
                Ok((rn, _, _)) if inner(&rn, &rn) < merit => {
                    let mn = max_abs(&rn);
                    return Ok(Some((xn, mn)));
                }
                Ok(_) | Err(Error::Tendon(_)) => {}
                Err(e) => return Err(e),
            }
            al *= 0.5;
        }
        Ok(None)
    }

    /// The step a Newton that did not reach `newton_tol` ends with, if any
    /// ([`Solver::floor_accept`]): its last iterate's evaluation `ev` when
    /// that is at float64's floor, else the evaluation at `best` (the
    /// iterate of the least residual, rung S.3) when that is, else None (the
    /// step is halved, or the run stops).  Evaluating `best` again moves the
    /// tangent points' warm start; where it is not taken they are put back,
    /// so the halved step starts as it did before.
    fn accept_stalled(
        &mut self,
        r: &[f64],
        jm: &[f64],
        x: &[f64],
        ev: Eval,
        best: &[f64],
        ctx: &Ctx,
    ) -> Option<Eval> {
        if crate::telemetry::on() {
            self.stall_event(r, jm, x, &ev, ctx);
        }
        if !self.floor_may(&ev, ctx, r.len()) {
            self.note_stall(r, jm, x, &ev, ctx);
            return None;
        }
        if self.floor_accept(r, jm, x, &ev, ctx) {
            return Some(ev);
        }
        // the last iterate's worst row, as the step's stop would name it (rung AJ.1); `best`
        // accepted below leaves it unread
        self.note_stall(r, jm, x, &ev, ctx);
        if best.is_empty() || best == x {
            return None;
        }
        let warm = self.warm.clone();
        if let Ok((rb, jb, evb)) = self.system(best, ctx)
            && self.floor_accept(&rb, &jb, best, &evb, ctx)
        {
            return Some(evb);
        }
        self.warm = warm;
        None
    }

    /// Telemetry's record of a Newton that did not reach `newton_tol` (rung
    /// C.2, the fuzz timeout C.1's dispatch found): the step, its largest
    /// residual and the row it is on (momentum, node, stop or friction), and
    /// the row nearest failing float64's floor, its ratio to the floor
    /// ([`crate::linalg::floor_ratio`]; at most one is at the floor) and the
    /// floor itself.
    fn stall_event(&self, r: &[f64], jm: &[f64], x: &[f64], ev: &Eval, ctx: &Ctx) {
        use crate::telemetry::{Val, event};
        let kind = |i: usize| self.row_element(i, &ctx.free, r.len()).0;
        let (mut big, mut at) = (0.0f64, 0usize);
        for (i, v) in r.iter().enumerate() {
            if v.abs() > big {
                (big, at) = (v.abs(), i);
            }
        }
        let fixed = if self.positions_reach {
            self.fixed_reach(ev, ctx, r.len())
        } else {
            zeros(r.len())
        };
        let (ratio, row, floor) =
            crate::linalg::floor_ratio(jm, r, x, &fixed).unwrap_or((f64::NAN, 0, f64::NAN));
        event(
            "solver.stall",
            "event",
            &[
                ("t", Val::Num(self.t)),
                ("h", Val::Num(ctx.h)),
                ("floor_ok", Val::Int(usize::from(self.floor_ok))),
                ("rmax", Val::Num(big)),
                ("rmax_row", Val::Int(at)),
                ("rmax_kind", Val::Str(kind(at))),
                ("floor_ratio", Val::Num(ratio)),
                ("floor_row", Val::Int(row)),
                ("floor_kind", Val::Str(kind(row))),
                ("floor", Val::Num(floor)),
            ],
        );
    }

    /// The row of the step's system at index `i` of `n` rows, with `free` the step's free
    /// coordinates (rung AJ.1; the block arithmetic `stall_event` read since rung C.2): its kind,
    /// the word telemetry's `solver.stall` writes (momentum, node, stop, friction, runner,
    /// coupling, coupling loss, loop, contact, contact friction, law, law friction), and its
    /// element by the scene's names: a body (and its coordinate, on a joint of more than one),
    /// a cable's node (its index in the route, and its type), a stop, a coupling, a pin or a
    /// slot, a contact, a law.  The blocks are `Solver::system`'s, in its order.
    pub(crate) fn row_element(&self, i: usize, free: &[usize], n: usize) -> (&'static str, String) {
        let md = &self.model;
        let body = |q: usize| self.coord_name(q);
        let node = |ci: usize, k: usize| {
            let c = &md.cables[ci];
            format!("cable {:?}'s node {k} (a {})", c.name, c.types[k])
        };
        let (nf, ns, nst, nfr) = (free.len(), md.ns, md.stops.len(), md.fric.len());
        let (nr, nc, nl) = (self.rz.len(), md.couplings.len(), md.lossy.len());
        let (nk, nw) = (md.contacts.len(), md.laws.len());
        let lb = nf + ns + nst + nfr + nr + nc + nl;
        let kb = n.saturating_sub(3 * nw + 3 * nk);
        let wb = kb + 3 * nk;
        if i < nf {
            ("momentum", body(free[i]))
        } else if i < nf + ns {
            let k = i - nf;
            let at = md.cables.iter().enumerate().find_map(|(ci, c)| {
                let p = c.sidx.iter().position(|&g| g == k)?;
                Some(node(ci, if c.closed { p } else { p + 1 }))
            });
            (
                "node",
                at.unwrap_or_else(|| format!("material coordinate {k}")),
            )
        } else if i < nf + ns + nst {
            ("stop", format!("stop {:?}", md.stops[i - nf - ns].name))
        } else if i < nf + ns + nst + nfr {
            let f = &md.fric[i - nf - ns - nst];
            let b = &md.bodies[f.body];
            ("friction", body(f.col(b)))
        } else if i < nf + ns + nst + nfr + nr {
            // two unknowns a runner, its z and its psi (rung K.3)
            let ru = &md.runners[(i - nf - ns - nst - nfr) / 2];
            ("runner", node(ru.cable, ru.node))
        } else if i < lb - nl {
            let c = &md.couplings[i - (lb - nl - nc)];
            ("coupling", format!("coupling {:?}", c.name))
        } else if i < lb {
            let c = &md.couplings[md.lossy[i - (lb - nl)]];
            ("coupling loss", format!("coupling {:?}", c.name))
        } else if i < kb {
            // a pin's two rows, a slot's one, pins first (rung W.3)
            let mut at = lb;
            let lp = md.loops.iter().find(|l| {
                at += l.rows();
                i < at
            });
            let what = lp.map_or_else(
                || format!("loop row {}", i - lb),
                |l| match l.closes {
                    crate::loops::Closes::Pin { .. } => format!("pin {:?}", l.name),
                    crate::loops::Closes::Slot { .. } => format!("slot {:?}", l.name),
                },
            );
            ("loop", what)
        } else if i < kb + nk {
            ("contact", format!("contact {:?}", md.contacts[i - kb].name))
        } else if i < wb {
            // two friction rows a contact, after every normal row (rung Y.4)
            let c = &md.contacts[(i - kb - nk) / 2];
            ("contact friction", format!("contact {:?}", c.name))
        } else if i < wb + 2 * nw {
            // two rows a law, its even's then its odd's (rung Z.3)
            ("law", format!("law {:?}", md.laws[(i - wb) / 2].name))
        } else {
            let k = (i - wb - 2 * nw).min(nw.saturating_sub(1));
            ("law friction", format!("law {:?}", md.laws[k].name))
        }
    }

    /// Coordinate `q` by the scene's names (rung AJ.1's words, a function of its own since rung
    /// AI.4): its body, and its coordinate on a joint of more than one.
    pub(crate) fn coord_name(&self, q: usize) -> String {
        let md = &self.model;
        let b = &md.bodies[md.dofs[q]];
        if b.frame.coords.len() > 1 {
            format!("body {:?} coordinate {}", b.name, q - b.frame.coords.start)
        } else {
            format!("body {:?}", b.name)
        }
    }

    /// The worst row of a Newton that stalled (rung AJ.1): the largest `|r_i|`, the first of
    /// equal ones, as `stall_event` finds it, its kind and element ([`Solver::row_element`]),
    /// and its residual's ratio to its own floor (`crate::linalg::row_floor`, the reach of the
    /// positions in it as `floor_accept` reads it).
    fn stall_row(&self, r: &[f64], jm: &[f64], x: &[f64], ev: &Eval, ctx: &Ctx) -> Stall {
        let (mut big, mut at) = (0.0f64, 0usize);
        for (i, v) in r.iter().enumerate() {
            if v.abs() > big {
                (big, at) = (v.abs(), i);
            }
        }
        let fixed = if self.positions_reach {
            self.fixed_reach(ev, ctx, r.len())
        } else {
            zeros(r.len())
        };
        let ratio = crate::linalg::row_floor(jm, x, &fixed, at).map_or(f64::NAN, |f| big / f);
        let (kind, element) = self.row_element(at, &ctx.free, r.len());
        let mut st = Stall::of(kind, element, (r[at], x.get(at).copied()), ratio);
        if kind == "coupling loss" {
            let j = at - self.loss_base(ctx.free.len());
            st.corner = self.loss_corner(j, r[at], ev, ctx);
        }
        st
    }

    /// The first row of the loss block (rung U.4) in a step of `nf` free rates: the row
    /// `Solver::row_element` reads its blocks from.
    fn loss_base(&self, nf: usize) -> usize {
        let md = &self.model;
        nf + md.ns + md.stops.len() + md.fric.len() + self.rz.len() + md.couplings.len()
    }

    /// Whether the loss row `row` (in `Model::lossy`), stalled with residual `r_j`, stands at the
    /// corner of its box (rung AM.11, GitHub #10, triage 0014; `docs/model.md`, "A self-locking
    /// mesh driven past its hold"): a self-locking mesh's (`c = 1 / eta - 1` over 1, an
    /// efficiency under 1/2: only there does a stuck answer hold `body_a` against a drive that
    /// turns it the way the load pulls, so only there is there one to leave; attempt 2, the
    /// verifier's defect 1: its words name what it checks, and a mesh with no friction on
    /// `body_b` stalls here too), the rigid step's box row on a free a (`Solver::loss_rows`), `r_j` its
    /// stick arm's `kf v_a` or its slip arm's `f - B sign(tr)` to the bit, a's rate not at rest,
    /// and the trial `tr = f - kf v_a` at its bound `B` within a tenth of `r_j`: there the two
    /// arms differ by `| |tr| - B |` alone, so each leaves the residual the other does to a
    /// tenth, and neither arm's Newton step lowers it.  Its body a's name where it does, for
    /// the stop's words ([`Stall::said`]).
    ///
    /// Measured (rung AM.11's record): the case `coupling_lossy_drag_reversal` stalls on its
    /// stick arm with the trial 1.9e-10 inside a bound of 1.23e-3 against a residual of
    /// 2.98e-8; #10's full scene at 1.343513 s with it 6.2e-6 inside 4.22e-2 against 4.51e-3;
    /// the case at `newton_tol` 1e-6 on its slip arm, 1.3e-7 outside against 3.6e-5.
    fn loss_corner(&self, row: usize, r_j: f64, ev: &Eval, ctx: &Ctx) -> Option<String> {
        let md = &self.model;
        let &k = md.lossy.get(row)?;
        let cp = &md.couplings[k];
        if self.soft.is_some()
            || cp.loss <= 1.0
            || ctx.presi.contains(&cp.a)
            || !ctx.free.contains(&cp.a)
        {
            return None;
        }
        let mt = self.train_masses(&ctx.free);
        let kf = mt[cp.a].max(1e-12) / ctx.h;
        let (force, rate) = (ev.fl[row], ev.v1[cp.a]);
        let tr = force - kf * rate;
        let bound = cp.loss * (cp.rho * ev.lc[k]).abs();
        let stick = kf * rate;
        let slip = force - bound * 1.0f64.copysign(tr);
        let arm = r_j.to_bits() == stick.to_bits() || r_j.to_bits() == slip.to_bits();
        (arm && rate != 0.0 && r_j != 0.0 && (tr.abs() - bound).abs() <= 0.1 * r_j.abs())
            .then(|| self.coord_name(cp.a))
    }

    /// Records the stalled Newton's worst row for the stop's message (rung AJ.1), at the
    /// halving's floor outside the rescue alone: the solve `Solver::step_in` stops the run
    /// after.  It reads the iterate and changes nothing the step reads.
    fn note_stall(&mut self, r: &[f64], jm: &[f64], x: &[f64], ev: &Eval, ctx: &Ctx) {
        if self.floor_ok && self.rescue == Rescue::Off {
            self.stall = Some(self.stall_row(r, jm, x, ev, ctx));
        }
    }

    /// Whether a step that Newton could not bring under `newton_tol` may be
    /// accepted at float64's floor ([`Solver::floor_accept`]): at the
    /// halving's floor (`floor_ok`, rung M.4a), or (rung S.3, S.2's
    /// verifier's fault 1) at any depth where a taut segment's cord has a
    /// damping at least the step (`beta >= h`).  There the cord's stiffness
    /// in the step, `EA (1 + beta / h) / L0`, is mostly its damping's, and
    /// the tension resolves no finer than that times one double of `s` or
    /// of a body's coordinate: 1.1e-8 N for EA 20000 N, damping 0.02 s, h
    /// 1e-5 s and L0 0.2 m, over `NEWTON_TOL`.  Halving the step multiplies
    /// it by `(1 + 2 beta / h) / (1 + beta / h)`, at least 1.5 where
    /// `beta >= h` and near 2 where `beta` is many times h (rung S.4:
    /// written "doubles" before, S.3's verifier's fault 6), so a step
    /// stalled there could never converge by halving: it went
    /// down to the halving's floor, where each of its 2^HALVINGS parts had
    /// to be accepted, and the run stopped at the first part whose last
    /// iterate had wandered out of reach (the verifier's 78 and 103 g over
    /// a via, mu 0.1, EA 20000, damping 0.02, step 1e-5, at 0.0103 s; 39 of
    /// its 203 stress cords).  Elsewhere a step is halved first, as before:
    /// an undamped cord's resolution does not grow as the step shrinks, and
    /// mk2's steps at the floor (level 5, its cords undamped) converge when
    /// halved.
    ///
    /// And (rung C.2, the fuzz timeout C.1's dispatch found) at any depth
    /// where a taut segment's tension resolves no finer than `newton_tol`
    /// ([`Solver::coarse_segment`]): one double of a material coordinate at
    /// its ends moves it by `newton_tol` or more, at this step and at every
    /// smaller one (its stiffness `EA (1 + beta / h) / L0` does not fall as
    /// h does), so halving cannot bring its rows under `newton_tol` either.
    /// The scene: `r4_broken` with one cord's `EA` 1e6 N (`scene_mutate`'s
    /// input), whose 0.14 mm segment resolves to 2e-7 N; every step went
    /// down the whole halving tree, each of its 511 parts failing 30
    /// iterations on a node row standing at 3.6e-8 N at every depth, and
    /// the 256 leaves accepted at the floor: 2 ms of scene in 61 s.  mk2's
    /// cords (`EA` 5904 N, the same 0.14 mm segment) resolve to 1.2e-9 N.
    fn floor_may(&self, ev: &Eval, ctx: &Ctx, n: usize) -> bool {
        self.floor_ok
            || self
                .model
                .cables
                .iter()
                .zip(&ev.segs)
                .any(|(c, sg)| c.beta >= ctx.h && sg.p.iter().any(|&p| p > 0.0))
            || self.coarse_segment(ev, ctx.h).is_some()
            || !self.coarse_gap_rows(ev, ctx, n).is_empty()
    }

    /// The engaged gap rows whose value their resolution moves by `newton_tol` or more, as
    /// indices of the step's system of `n` rows (rung AI.11b, 1.24.0's item 8, bin (a);
    /// GitHub #28's full scene, exhibit 0032): a stop's, contact's or loop's row is
    /// `(g - g_ref) / gam`, its gap resolving to one double of each of its two world points
    /// and, for a stop's and a contact's, of each coordinate times the gap's rate on it
    /// (`stop_reach`, `contact_reach`; a loop's its two points'), so the row to that over its
    /// own gam, `h^2 / m_row` ([`gam_row`]).  That grows as `1 / h^2` as the step halves, so a
    /// step stalled on such a row at its float floor could never come under `newton_tol` by
    /// halving: [`Solver::floor_may`] accepts it at the floor at any depth, as rung C.2's
    /// coarse segment, where those rows are at their floor and every other row is under
    /// `newton_tol` ([`Solver::coarse_solved`]).  Empty where every engaged gap row resolves
    /// finer, or where the positions' reach is off.
    ///
    /// The scene: #28's gearbox, whose dogs each join the 0.4 kg Output's hinge to a light
    /// gear's on the same axis, so their `|J|` tie and the row's mass is the Output's,
    /// 3.16e-4 kg m^2 over the lug's 0.013 m squared, 1.87 kg (rung AI.6; 1.23.1 read
    /// `max(m)`, the Shifter's 0.415 kg).  At its step 2e-5 s, one double of the found points
    /// at x = 0.022 m (3.5e-18 m each) over `gam` = 4e-10 / 1.87 is 3.2e-8 N, over the
    /// default `newton_tol`.  From the dog's catch on, each step stalled there, went down two
    /// halvings and was rescued (60508 rescues against 1.23.1's 164), until one at the
    /// halving's floor, 2^9 x 2^9 times coarser, stood at 1.5 times its floor and the run
    /// stopped at 2.236 s.
    ///
    /// And (rung AM.6, issue 0006) a law's engaged rows, `(g - g_ref) / gam` with the gap read
    /// off the line at the coordinates, their reach [`Solver::law_reaches`]'s (both lines' at
    /// a knot where both rows are engaged).  The scene: `escapement_strike`'s at a hundredth
    /// of its step, 1e-6 s, a third of its crossover `sqrt(I |f'| ulp(q_a) / newton_tol)`
    /// (I = 1e-5 kg m^2, the face's slope 40, `ulp(q_a)` 2.2e-16 past one radian: 2.98e-6 s).
    /// Every step of the wheel's ride down the face stalled on the face's row at its floor, its
    /// two halves stalled again and the rescue finished each (411,112 stalls, 139,747 rescues);
    /// where the pallet carried the wheel into the foot, the back's row stood at 21 times its
    /// own floor at every halving and the run stopped at 0.5 s.  With both: the run to its end,
    /// 900,000 steps, none halved (`law_fine_step`, the same at a step under its crossover).
    fn coarse_gap_rows(&self, ev: &Eval, ctx: &Ctx, n: usize) -> Vec<usize> {
        let mut out = Vec::new();
        if !self.positions_reach {
            return out;
        }
        let md = &self.model;
        let tol = md.newton_tol;
        // the rows' places in the step's system, as `Solver::row_element` reads them
        let nf = ctx.free.len();
        let (nst, nk) = (md.stops.len(), md.contacts.len());
        let lb =
            nf + md.ns + nst + md.fric.len() + self.rz.len() + md.couplings.len() + md.lossy.len();
        let kb = n.saturating_sub(3 * md.laws.len() + 3 * nk);
        let (stop_gam, contact_gam, loop_gam) = self.geometric_gams(ev, ctx.h, &ctx.free);
        for (i, &gam) in stop_gam.iter().enumerate() {
            if ev.g[i] - ctx.gref[i] < gam * ev.lam[i] && self.stop_reach(ev, i) / gam >= tol {
                out.push(nf + md.ns + i);
            }
        }
        let mut row = 0;
        for lp in &md.loops {
            let (xa, xr) = lp.ends(&ev.joints);
            for _ in 0..lp.rows() {
                if (far_point(xa) + far_point(xr)) / loop_gam[row] >= tol {
                    out.push(lb + row);
                }
                row += 1;
            }
        }
        for (k, c) in ev.ck.iter().enumerate() {
            if self.released.contains(&k) || self.patches.iter().any(|p| p.members.contains(&k)) {
                continue;
            }
            let gam = contact_gam[k];
            if !c.open
                && c.gap.g - self.contact_gref(k) < gam * ev.lk[k]
                && contact_reach(ev, c) / gam >= tol
            {
                out.push(kb + k);
            }
        }
        // a law's engaged rows (rung AM.6, issue 0006): `(g - g_ref) / gam` from the line's
        // value at the coordinates, its reach `Solver::law_reaches`'s; the masses and groups
        // their gams read built only with a law (AM.6's verifier's note 9: every scene paid them)
        if md.laws.is_empty() {
            return out;
        }
        let wb = n.saturating_sub(3 * md.laws.len());
        let mt = self.train_masses(&ctx.free);
        let groups = coord_groups(md);
        for (k, lw) in md.laws.iter().enumerate() {
            let gam = gam_law((&mt, &groups), ctx.h, &ctx.free, lw);
            for (j, d) in self.law_reaches(ev, k, gam).into_iter().enumerate() {
                if d.is_some_and(|d| d / gam >= tol) {
                    out.push(wb + 2 * k + j);
                }
            }
        }
        out
    }

    /// Whether the step's residual `r` is solved but for coarse gap rows (rung AI.11b): each
    /// of `rows` ([`Solver::coarse_gap_rows`]) within its float64 floor, `FLOOR_ULPS` times
    /// one double's reach of every quantity it depends on (the unknowns' and the positions',
    /// `Solver::fixed_reach`; [`crate::linalg::at_float_floor`]'s measure), and every other
    /// row under `newton_tol`.  Only the rows proved coarse are let off, and only on a
    /// Newton that stalled (`Solver::floor_accept`, as a step at the halving's floor is):
    /// asked at every iterate, it took steps of #29's control (exhibit 0033) a Newton still
    /// converging would have gone past, and that run stopped at 0.548 s on its can's momentum
    /// row (with the rescue's `Solver::floor_filter`, which lets off any row at its floor, and
    /// with this test alike).  The price is the stalled Newton's iterations on each such
    /// step: #28's full scene runs in about 72 s where 1.23.1 took 10 s.
    fn coarse_solved(
        &self,
        (r, jm, x): (&[f64], &[f64], &[f64]),
        ev: &Eval,
        ctx: &Ctx,
        rows: &[usize],
    ) -> bool {
        let n = r.len();
        let tol = self.model.newton_tol;
        if rows.is_empty() || jm.len() != n * n || x.len() != n {
            return false;
        }
        let fixed = self.fixed_reach(ev, ctx, n);
        r.iter().enumerate().all(|(i, &ri)| {
            if ri.abs() < tol {
                return true;
            }
            rows.contains(&i) && {
                let reach: f64 = jm[i * n..(i + 1) * n]
                    .iter()
                    .zip(x)
                    .map(|(a, &v)| a.abs() * crate::linalg::ulp(v))
                    .sum();
                ri.abs() <= FLOOR_ULPS * (reach + fixed[i])
            }
        })
    }

    /// Stop i's gap's resolution at `ev` in metres (rung AI.11b, `contact_reach`'s for a
    /// stop): one double of each of its two world points, and each coordinate's one double
    /// times the gap's rate on it, `sum_i |J_i| ulp(q1_i)`.
    fn stop_reach(&self, ev: &Eval, i: usize) -> f64 {
        let st = &self.model.stops[i];
        let nq = self.model.nq();
        let (pa, pb) = (&ev.joints.poses[st.a], &ev.joints.poses[st.b]);
        let jac = ev.jg.get(i * nq..(i + 1) * nq).unwrap_or(&[]);
        far_point(pa.point(st.pa)) + far_point(pb.point(st.pb)) + coord_reach(jac, &ev.q1)
    }

    /// The first taut segment (cable, segment) whose tension one double of a
    /// material coordinate at its ends moves, in a row that reads it, by
    /// `newton_tol` or more (rung C.2, [`Solver::floor_may`]): its rest
    /// length `L0 = s[j + 1] - s[j]` resolves to `ulp` of the larger end, so
    /// its strain to that over `L0`, and its tension to `EA (1 + beta / h) /
    /// L0` times it; a node either side whose row is the capstan law reads
    /// that tension times its factor `e^(mu theta)` (`P_a - e P_b`), so the
    /// row resolves to the largest such factor times it (rung AL.6, issue
    /// 0001's cascade: a 7-turn capstan, e = 95, into a 0.14 mm span, EA
    /// 5904 N, resolves to 95 x 4.68e-9 = 4.45e-7 N, 44.5 times
    /// `newton_tol`, with no h in it; measured without e, 4.68e-9 N, the
    /// span read fine and every such step went down the halving tree,
    /// AL.5's class A, 159 of the exhibit's 413 halvings and 200 of its 284
    /// rescues).  A node whose row holds its coordinate (a sleeve's, a
    /// tooth's) reads no tension and weighs nothing; a momentum row reads
    /// the tension once, so the weight is at least 1.  The factor is the
    /// node's whatever its state: a sticking capstan's row is the hold rule,
    /// which reads the tension once, so a segment may be called coarse where
    /// its row resolves finer than this says (attempt 1's verifier's note 6).
    /// That only opens the floor's test (`Solver::floor_accept`), which
    /// still holds every row to its own floor or to `newton_tol`; it never
    /// accepts a step by itself.  None where every taut segment resolves
    /// finer.
    fn coarse_segment(&self, ev: &Eval, h: f64) -> Option<(usize, usize)> {
        let tol = self.model.newton_tol;
        for (ci, (c, sg)) in self.model.cables.iter().zip(&ev.segs).enumerate() {
            if !sg.p.iter().any(|&p| p > 0.0) {
                continue;
            }
            let sn = Self::s_nodes(c, &ev.geo[ci], &ev.s1, &self.s_off);
            let th = &ev.geo[ci].theta;
            for j in 0..c.k {
                if sg.p[j] <= 0.0 {
                    continue;
                }
                let weight = c
                    .inner_nodes()
                    .filter(|&(k, sa, sb, _)| {
                        self.capstan_floor == Floor::Capstan
                            && (sa == j || sb == j)
                            && c.sleeve.is_none()
                            && !c.teeth[k]
                    })
                    .map(|(k, ..)| capstan(c.mu[k], th[k]))
                    .fold(1.0, f64::max);
                let du = crate::linalg::ulp(sn[j].abs().max(sn[j + 1].abs()));
                if weight * c.ea * (1.0 + c.beta / h) / sg.l0[j] * du >= tol {
                    return Some((ci, j));
                }
            }
        }
        None
    }

    /// Whether a Newton that did not reach `newton_tol` is accepted all
    /// the same (rung M.4a): where [`Solver::floor_may`] allows it (at the
    /// halving's floor, and since rung S.3 on a step a damped cord's
    /// stiffness sets), and only when its residual is at float64's floor
    /// ([`crate::linalg::at_float_floor`], the body positions' reach from
    /// [`Solver::fixed_reach`]); counted when it is.
    ///
    /// Why (N.0's finding 4, the counterweight pushed at 0.7 s): the car
    /// lands on its buffer on a slack cord while the counterweight, falling
    /// back, takes the cord taut over the frictionless sheave.  The node's
    /// row is `-P` with the car's segment taut and `ds / gam` with both
    /// slack (a node whose segments are both slack holds), so its root, at
    /// a tension of `NODE_DRAG ds / h`, lies within one double of `s` from
    /// the boundary; there a double of `s` moves the damped cord's tension
    /// by `EA (1 + beta / h) / L0` x ulp(s), 1.5e-8 N at h = 3.9e-7 s,
    /// over `NEWTON_TOL` (1e-8), and halving h makes it larger.  Newton
    /// stood on the nearest double (1.54e-8 N) for its 30 iterations and
    /// the run stopped.  Accepted only where the run would otherwise stop,
    /// so no step any run committed then was decided differently: the
    /// golden digests held (and hold since rung S.3: no golden run stalls
    /// on a step with a damped cord taut).
    ///
    /// And (rung AL.6, issue 0001's cascade) where a coarse segment allows
    /// the step ([`Solver::coarse_segment`]), as the rescue's Newton
    /// accepts it (rung G.3, [`Solver::floor_filter`]): every row at its
    /// float floor or under `newton_tol`.  `at_float_floor` holds every
    /// row to its own floor, so a row far under the tolerance but over its
    /// floor refused the step: a stop's force of about 1e-24 N against a
    /// floor of 1e-39 N in 541 of the exhibit's 697 failed first solves,
    /// whose capstan rows stood at their 4.45e-7 N floor, each such step
    /// halved and rescued while its rescue took the same iterate.  Asked
    /// only here, on a Newton that stalled (rung AI.11b's lesson, exhibit
    /// 0033: a floor test asked at every iterate takes steps a converging
    /// Newton would have gone past), and only where a segment is coarse,
    /// so a step no coarse segment explains is halved as before.
    fn floor_accept(&mut self, r: &[f64], jm: &[f64], x: &[f64], ev: &Eval, ctx: &Ctx) -> bool {
        let fixed = if self.positions_reach {
            self.fixed_reach(ev, ctx, r.len())
        } else {
            zeros(r.len())
        };
        let ok = crate::linalg::at_float_floor(jm, r, x, &fixed)
            || self.coarse_solved((r, jm, x), ev, ctx, &self.coarse_gap_rows(ev, ctx, r.len()))
            || (self.capstan_floor == Floor::Capstan
                && self.coarse_segment(ev, ctx.h).is_some()
                && max_abs(&self.floor_filter(r, jm, x, ev, ctx)) < self.model.newton_tol);
        if ok {
            self.counters.at_floor += 1;
        }
        ok
    }

    /// `r` with every row at float64's floor zeroed (rung G.3, the rescue's
    /// Newton, `Solver::rescue`): a row within `FLOOR_ULPS` times one
    /// double's reach of every quantity it reads (the unknowns', the body
    /// positions' [`Solver::fixed_reach`]; [`crate::linalg::at_float_floor`]'s
    /// measure) carries no direction a double can follow.  Newton chasing
    /// it moves the other rows instead: at the issue's 3.431 s its capstan
    /// rows stood at 1.2e-7 to 3.5e-7 N against reaches of 4.5e-7 N, and
    /// each direction that tried to clear them left the stuck slides'
    /// friction, a slipping one's bound and a stop's force 1e-7 to 8e-7 N
    /// off, rows exactly linear in their unknowns that one step clears.
    fn floor_filter(&self, r: &[f64], jm: &[f64], x: &[f64], ev: &Eval, ctx: &Ctx) -> Vec<f64> {
        let n = r.len();
        let fixed = if self.positions_reach {
            self.fixed_reach(ev, ctx, n)
        } else {
            zeros(n)
        };
        let ulp: Vec<f64> = x.iter().map(|&v| crate::linalg::ulp(v)).collect();
        jm.chunks_exact(n)
            .zip(r)
            .zip(&fixed)
            .map(|((row, &ri), &fi)| {
                let reach: f64 = row.iter().zip(&ulp).map(|(a, u)| a.abs() * u).sum();
                if ri.abs() <= FLOOR_ULPS * (reach + fi) {
                    0.0
                } else {
                    ri
                }
            })
            .collect()
    }

    /// Each row's reach from the body positions (rung M.4b, M.4a's
    /// verifier's fault 1): how far one double of the world coordinates a
    /// row is computed from could move it, for
    /// [`crate::linalg::at_float_floor`].  A segment's straight part is the
    /// distance between two world points, so its length resolves to no
    /// finer than `ulp` of each end's largest coordinate, `dl`; its tension
    /// moves `kk dl` with it (`kk = EA (1 + beta / h) / L0` while taut), and
    /// a row by that times its own weight on the tension: `|G_ji|` on a
    /// coordinate's momentum row (Q holds `-P G`), `1 + e^(mu theta)` on
    /// each of a node's two segments (its row holds `P[k-1] - e P[k]` and
    /// `P[k] - e P[k-1]`).  A slack segment within `FLOOR_ULPS` doubles of
    /// its length of going taut (its strain and its damped strain both over
    /// minus that) is not resolved slack: it has the taut one's reach, and
    /// a node with both segments slack, whose row (`ds / gam`: it holds)
    /// jumps to the sliding law's (`cd ds` at a tension of 0, `cd =
    /// NODE_DRAG / h`) where a segment goes taut, has that jump, `|ds| |1 /
    /// gam - cd|`, as its reach.  That is M.4a's verifier's scene moved 900
    /// m: Newton went round between the car's segment taut at 3.5e-6 N and
    /// slack at `EA (eps + beta eps')` = -1.5e-9 N, 1.5e-14 m of `s` apart,
    /// against a tension reach of 5.4e-5 N; the node row read `ds / gam` =
    /// 4.9e-7 N on the slack side.  A stop's gap
    /// row, `(g - g_ref) / gam`, moves one double of each face's world
    /// point over `gam`.  The friction rows read velocities and forces, not
    /// positions: 0.  Far from the origin is where this counts (ulp(900 m)
    /// = 1.1e-13 m against ulp(0.3 m) = 5.6e-17 m).  Since rung AJ.10
    /// (1.23.1, GitHub #14) a spring and a force law (a magnet, a damper, a
    /// bumper) have a cord's reach on the momentum rows, `|G_i| |kk|` times
    /// one double of each end, kk its stiffness in the step (`force_reach`).
    #[expect(
        clippy::too_many_lines,
        reason = "every row kind's reach in the system's order; rung AI.6's own gams took it past the limit by its lines"
    )]
    fn fixed_reach(&self, ev: &Eval, ctx: &Ctx, n: usize) -> Vec<f64> {
        let md = &self.model;
        let (nq, ns) = (md.nq(), md.ns);
        let nf = ctx.free.len();
        let h = ctx.h;
        let cd = NODE_DRAG / h;
        let far = |p: V3| crate::linalg::ulp(p[0].abs().max(p[1].abs()).max(p[2].abs()));
        let mut out = zeros(n);
        for (ci, c) in md.cables.iter().enumerate() {
            let (gc, sg) = (&ev.geo[ci], &ev.segs[ci]);
            // each segment's length's resolution from its straight part's ends, and its tension's
            let mut dl = zeros(c.k);
            for sp in &gc.spans {
                dl[sp.j] += far(sp.a) + far(sp.b);
            }
            let kk: Vec<f64> = (0..c.k)
                .map(|j| c.ea * (1.0 + c.beta / h) / sg.l0[j])
                .collect();
            // a slack segment within FLOOR_ULPS doubles of its length of going taut
            let near_taut = |j: usize| {
                let e = sg.eps[j];
                let raw = c.ea * (e + c.beta * (e - self.eps_prev[ci][j].max(0.0)) / h);
                sg.p[j] <= 0.0
                    && e > -FLOOR_ULPS * dl[j] / sg.l0[j]
                    && raw > -FLOOR_ULPS * kk[j] * dl[j]
            };
            let dp: Vec<f64> = (0..c.k)
                .map(|j| {
                    if sg.p[j] > 0.0 || near_taut(j) {
                        kk[j] * dl[j]
                    } else {
                        0.0
                    }
                })
                .collect();
            for (a, &i) in ctx.free.iter().enumerate() {
                for (j, d) in dp.iter().enumerate() {
                    out[a] += gc.g[j * nq + i].abs() * d;
                }
            }
            for (k, sa, sb, t) in c.inner_nodes() {
                let i = c.sidx[t];
                // a sleeve's runner holds its slot of s (rung K.3): ds / gam, no position in it
                if c.sleeve.is_some() {
                    continue;
                }
                // a toothed wrap's row is the held one in every pass (rung AB.4), as hold_row's
                if c.teeth[k] || hold_row(c, sg, sa, sb) {
                    if near_taut(sa) || near_taut(sb) {
                        let gam = sg.l0[sa].min(sg.l0[sb]) / c.ea;
                        out[nf + i] += (ev.s1[i] - self.s[i]).abs() * (1.0 / gam - cd).abs();
                    }
                    continue;
                }
                let e = capstan(c.mu[k], gc.theta[k]);
                out[nf + i] += (1.0 + e) * (dp[sa] + dp[sb]);
            }
        }
        self.force_reach(ev, ctx, &mut out);
        // each row's reach over its own gam (rung AI.6), as the row divides by it
        let free = &ctx.free;
        let mt = self.train_masses(free);
        let groups = coord_groups(&self.model);
        let (stop_gam, contact_gam, loop_gam) = self.geometric_gams(ev, h, free);
        for (i, &gam) in stop_gam.iter().enumerate() {
            if ev.g[i] - ctx.gref[i] < gam * ev.lam[i] {
                out[nf + ns + i] = self.stop_reach(ev, i) / gam;
            }
        }
        // a coupling's row (rung U.3): seated (or the equality at backlash 0) it is phi / gam
        // less the edge, phi = q_b - rho q_a - lay from the step's end coordinates q1 = q0 + h
        // v1, so it resolves to one double of each q1 and of the lay over gam: q0's reach,
        // which no unknown's covers.  Open, it is lc, an unknown's alone: 0
        let cb = nf + ns + md.stops.len() + md.fric.len() + self.rz.len();
        for (k, c) in md.couplings.iter().enumerate() {
            let gam = gam_coupling((&mt, &groups), h, free, c);
            if Self::coupling_seat(c, &ev.q1, ev.lc.get(k).copied().unwrap_or(0.0), gam).1 != 0 {
                let u = crate::linalg::ulp;
                out[cb + k] = (u(ev.q1[c.b]) + c.rho.abs() * u(ev.q1[c.a]) + u(c.lay)) / gam;
            }
        }
        // a loop's row (rung W.3): phi / gam from two world points, so one double of each over
        // gam, as a seated stop's
        let lb = cb + md.couplings.len() + md.lossy.len();
        let mut row = lb;
        for lp in &md.loops {
            let (xa, xr) = lp.ends(&ev.joints);
            for _ in 0..lp.rows() {
                out[row] = (far(xa) + far(xr)) / loop_gam[row - lb];
                row += 1;
            }
        }
        // a contact's row (rung Y.3), engaged, is (g - g_ref) / gam from its two found points
        // posed from its bodies' coordinates: one double of each point, and since rung AI.11b one
        // double of each coordinate times the gap's rate on it, over gam (`contact_reach`;
        // AI.11b's verifier's minor note 8)
        for (k, c) in ev.ck.iter().enumerate() {
            let gam = contact_gam[k];
            if self.released.contains(&k) || self.patches.iter().any(|p| p.members.contains(&k)) {
                continue;
            }
            if !c.open && c.gap.g - self.contact_gref(k) < gam * ev.lk[k] {
                out[row + k] = contact_reach(ev, c) / gam;
            }
        }
        // a patch's held modes (rung AI.8), engaged, combine their members' gaps by the mode's
        // weights over the mode's gam: one double of each member's two found points, weighted;
        // its null modes and an open patch's rows are its forces', an unknown's alone
        for p in &self.patches {
            for (s, reach) in self
                .patch_reach(p, ev, h, free, &far)
                .into_iter()
                .enumerate()
            {
                out[row + p.members[s]] = reach;
            }
        }
        // a law's row (rung Z.3), engaged, is (g - g_ref) / gam from the two coordinates q1 and
        // the line's value there: one double of q_b, of q_a times the line's slope and of the
        // line's value, over gam, as a seated coupling's; at a knot with both rows engaged, both
        // lines' (rung AM.6, `Solver::law_reaches`)
        let wb = n - 3 * md.laws.len();
        for (k, lw) in md.laws.iter().enumerate() {
            let gam = gam_law((&mt, &groups), h, free, lw);
            for (j, d) in self.law_reaches(ev, k, gam).into_iter().enumerate() {
                if let Some(d) = d {
                    out[wb + 2 * k + j] = d / gam;
                }
            }
        }
        out
    }

    /// Law k's two rows' reaches at `ev` (rung AM.6, issue 0006; b's unit, m or rad, before
    /// the row's gam): None for a row not engaged at its compliance `gam` (`g - g_ref < gam
    /// lam`, the step's own test) or with no line; an engaged row's gap `s (q_b - L(q_a))`
    /// resolves to one double of `q_b`, of `q_a` times its line's slope and of the line's
    /// value, `d_j = ulp(q_b) + |f'_j| ulp(q_a) + ulp(f_j)` (rung Z.3's term of
    /// `Solver::fixed_reach`).  Where both rows are engaged (a follower seated in a valley,
    /// at a convex knot) each row's reach is `d_0 + d_1`: the two rows hold the coordinates
    /// at the meeting point of two lines each computed from its own knot, which resolves no
    /// finer than either line, so the row on the shallow line carries the steep line's
    /// roundoff too.
    ///
    /// Why (issue 0006, `law_fine_step`): the escapement's wheel, carried by the pallet's
    /// descent into the valley at the period's wrap (`q_a` = -2P = -1.047 rad, the face's
    /// slope 40 against the next back's 0.386), has both rows engaged on its one free
    /// coordinate; their computed lines met 7e-15 rad apart, near the face's `40 ulp(q_a)` =
    /// 8.9e-15, and the back's row, its floor counted from its own line alone (`0.386
    /// ulp(q_a)`), stood at 21 times that floor at every halving, the residual and the floor
    /// both growing as `1 / h^2`: the run stopped at the halvings' floor at 0.5 s.
    fn law_reaches(&self, ev: &Eval, k: usize, gam: f64) -> [Option<f64>; 2] {
        let lw = &self.model.laws[k];
        let Some(at) = ev.law.get(k) else {
            return [None, None];
        };
        let u = crate::linalg::ulp;
        let one = |j: usize| {
            let (gap, fp) = at.row(j, lw.s, ev.q1[lw.b])?;
            let mult = ev.ll.get(2 * k + j).copied().unwrap_or(0.0);
            (gap - self.law_gref(k, j) < gam * mult).then(|| {
                let f = at.rows[j].map_or(0.0, |x| x.f);
                u(ev.q1[lw.b]) + fp.abs() * u(ev.q1[lw.a]) + u(f)
            })
        };
        match (one(0), one(1)) {
            (Some(d0), Some(d1)) => [Some(d0 + d1), Some(d0 + d1)],
            pair => [pair.0, pair.1],
        }
    }

    /// The springs' and the force laws' part of [`Solver::fixed_reach`]
    /// (rung AJ.10, 1.23.1, GitHub #14's stiff side): each one's reach on
    /// the free coordinates' momentum rows, added to `out`.
    fn force_reach(&self, ev: &Eval, ctx: &Ctx, out: &mut [f64]) {
        // the springs and the force laws (rung AJ.10, 1.23.1, GitHub #14's stiff side, triage
        // 0018): each a force along the line between two world points, so its length resolves
        // to one double of each end's largest coordinate and its force moves by its stiffness in
        // the step (`kk`: k + c / h a spring's, c / h a damper's, dF/dL a magnet's, the engaged
        // piece's a bumper's, 0 open) times that, a coordinate's momentum row by |G_i| times
        // it, as a cord's.  #14's scene: a 1e5 N s/m damper at the floor's h = 3.91e-7 s is
        // 2.6e11 N/m, so one double of its 0.01 m end (1.7e-18 m) is 4.4e-7 N, 44 times the
        // default newton_tol, a reach no row counted before
        let md = &self.model;
        let far = |p: V3| crate::linalg::ulp(p[0].abs().max(p[1].abs()).max(p[2].abs()));
        let elements = md
            .springs
            .iter()
            .map(|sp| spring_ends(sp, &ev.joints))
            .zip(&ev.springs)
            .chain(
                md.forces
                    .iter()
                    .map(|fl| force_ends(fl, &ev.joints))
                    .zip(&ev.forces),
            );
        for ((xa, xb), se) in elements {
            let dp = se.kk.abs() * (far(xa) + far(xb));
            for (a, &i) in ctx.free.iter().enumerate() {
                out[a] += se.g[i].abs() * dp;
            }
        }
    }

    /// Rung AA.4's in-step loads (the measurement's, [`PinNormalFrom::InStep`]):
    /// the step `res` re-solved at its own end's pin loads until they hold
    /// to 1e-12 of their size (the lag's gain is 1e-3 on the cases, so a
    /// few passes; at most 50), from the step's warm start `warm0`; the
    /// lagged loads put back if the step fails, for its halves.
    fn settle_and_resolve(
        &mut self,
        mut res: Result<Option<(Eval, Ctx)>, Error>,
        h: f64,
        t1: f64,
        warm0: &[Warm],
    ) -> Result<Option<(Eval, Ctx)>, Error> {
        let lagged = (self.pin_normal.clone(), self.pin_normal_b.clone());
        for _ in 0..50 {
            let Ok(Some((ev, _))) = &res else { break };
            if self.settle_in_step(ev, h, t1) <= 1e-12 {
                break;
            }
            self.warm = warm0.to_vec();
            res = self.solve(h, t1);
        }
        if !matches!(res, Ok(Some(_))) {
            (self.pin_normal, self.pin_normal_b) = lagged;
        }
        res
    }

    /// One step of h ending at `t1` on the run's clock, halved on a Newton
    /// failure (`step`).  A halved step is two of h / 2, the first ending
    /// at `t + h / 2` from the step's own start and the second at `t1`: no
    /// time is a running sum (rung S.1).
    ///
    /// A step in which a damped segment comes taut from slack is split at
    /// that instant (rung P.1, 1.3.1's item 1: `Solver::split_at`):
    /// its first part ends where the segment's route length reaches its
    /// cord's, at `t + x` from the step's own start, and the remainder at
    /// `t1`, so the clock's count and the frame's time are as unsplit.
    ///
    /// # Errors
    ///
    /// Newton fails at the smallest step the halving allows.
    pub fn step(&mut self, h: f64, t1: f64, depth: usize) -> Result<(), Error> {
        // one clock step of the arming spent (rung H.3, `RESCUE_ARMED`)
        self.armed = self.armed.saturating_sub(1);
        self.soft_armed = self.soft_armed.saturating_sub(1);
        self.step_in(h, t1, depth, &[])
    }

    /// [`Solver::step`] with the segments (cable, segment) this step has
    /// already been split for (`done`), each split at most
    /// `SPLITS_PER_SEGMENT` times in one step; a halved or split step's parts
    /// carry its list.
    #[expect(
        clippy::too_many_lines,
        reason = "the step's halving tree and its last resorts in one procedure: rung AI.2's regularized fallback, beside the rescue, took it past the limit"
    )]
    fn step_in(
        &mut self,
        h: f64,
        t1: f64,
        depth: usize,
        done: &[(usize, usize)],
    ) -> Result<(), Error> {
        // the last commit's rezones (rung AF.5), before this step's first solve; a halved or split
        // step's parts find none left
        self.apply_rezone();
        let warm0 = self.warm.clone();
        let floor0 = self.counters.at_floor;
        self.floor_ok = depth >= HALVINGS;
        self.stall = None;
        // the patches at the step's start and the step solved again where one did not hold
        // (rung AI.8, `Solver::solve_shaped`)
        let mut res = self.solve_shaped(h, t1, &warm0, floor0);
        // rung AA.4's measurement (test only): the reaction-read rows' loads solved within the step
        if self.pin_normal_from == PinNormalFrom::InStep && self.reads_reaction() {
            res = self.settle_and_resolve(res, h, t1, &warm0);
        }
        self.floor_ok = false;
        // the worst row of this step's own solve, where it stalled at the halving's floor (rung
        // AJ.1): the stop below names it; the rescue's solves leave it as it is
        let stall = self.stall.take();
        let mut res = match res {
            Ok(r) => r,
            Err(Error::Tendon(_)) => None,
            Err(e) => return Err(e),
        };
        // a step that did not converge carrying a loaded point past its face's border (rung
        // AI.9, `border`, the owner's ruling Q5 (a)): the point let go at the step's start where
        // its crossing is there; above the halving's floor the step split at the crossing as at
        // a law's crest, each part one halving deeper (so the splits are bounded as the halvings
        // are) and the two one step of the clock's count; at the floor, solved again with the
        // point let go over the whole step; each solved afresh from the step's start.  Only where
        // the step did not converge (AI.9's rule R4): a step that solved is never split for a
        // border, so every run that passed its borders runs as it did (`dead_point_rub`'s pad
        // leaving its plate, the latch's nose its tooth)
        if res.is_none()
            && let Some(b) = self.border_cross(h)
        {
            self.border_event(h, depth, b);
            match b {
                border::Border::AtStart(k) => {
                    self.warm = warm0;
                    self.counters.at_floor = floor0;
                    self.let_go(k);
                    self.counters.border_crossings += 1;
                    return self.step_in(h, t1, depth, done);
                }
                border::Border::Split(_, frac) if depth < HALVINGS => {
                    self.warm = warm0;
                    self.counters.at_floor = floor0;
                    self.counters.splits += 1;
                    self.counters.border_splits += 1;
                    let x = frac * h;
                    let t0 = self.t;
                    let parts = self
                        .step_in(x, t0 + x, depth + 1, done)
                        .and_then(|()| self.step_in(h - x, t1, depth + 1, done));
                    self.counters.steps = self.counters.steps.saturating_sub(1);
                    return parts;
                }
                border::Border::Split(k, _) => {
                    self.warm = warm0;
                    self.counters.at_floor = floor0;
                    self.let_go(k);
                    self.counters.border_floor_releases += 1;
                    return self.step_in(h, t1, depth, done);
                }
            }
        }
        // the rescue (rung G.3) where the run would stop for the step's sake alone: a segment
        // within one step of running out stops it first, as before (rung S.1); not under the
        // test hook that leaves the positions' reach out (`positions_reach`).  Since rung H.3
        // also at RESCUE_DEPTH or deeper while a rescue that solved has the run armed
        // (`RESCUE_ARMED`): issue 0001's crawl, every leaf of each step's halving tree rescued
        // (rung AI.2) the regularized fallback after the rescue at the halving's floor, and where a
        // regularized step that solved has the run armed (`SOFT_ARMED`) at RESCUE_DEPTH too, there
        // without the rescue first (AI.2's rule R1: #21's minimal 14.4 s with it, 1.63 s without);
        // the rescue's own arming does not reach the fallback, so a run that is only rescued is as
        // before
        let reach = res.is_none() && self.positions_reach && self.running_out().is_none();
        // (rung AI.3) never under `strict`: the rigid verdict, the stop below saying so
        let fallback = res.is_none()
            && !self.model.strict
            && (depth >= HALVINGS || (self.soft_armed > 0 && depth >= RESCUE_DEPTH))
            && reach;
        if res.is_none()
            && (depth >= HALVINGS || (self.armed > 0 && depth >= RESCUE_DEPTH))
            && reach
        {
            res = self.rescue(h, t1, &warm0)?;
            if res.is_some() {
                // this clock step's own rest, and `rescue_armed` after it (`step` counts down at
                // each clock step's start); none at all where it is 0
                if self.rescue_armed > 0 {
                    self.armed = self.rescue_armed + 1;
                }
                if depth < HALVINGS {
                    self.counters.early += 1;
                }
            }
        }
        // the regularized fallback (rung AI.2, 1.24.0's item 1) where the rescue failed too: the
        // step solved again with every friction row on the smooth law, counted; where it fails as
        // well, the stop names both attempts' worst rows
        let mut soft_stall = None;
        if fallback && res.is_none() {
            let stalled = stall.as_ref().map(Stall::row);
            let (r, st) = self.regularize(h, t1, &warm0, stalled)?;
            res = r;
            soft_stall = st;
            if res.is_some() {
                self.soft_armed = SOFT_ARMED + 1;
            }
        }
        // the floor's last try (rung AM.10, attempt 3; GitHub #35, triage 0040): a screw whose
        // thread a contact pushes, solved with the push of the step before (`Solver::lag_push`),
        // where the step with the push a column of its own, its rescue and its regularized step
        // all failed (a screw lowered through a closed contact past its thread's Painleve bound
        // with the load's mass in it, at a fine step); not under `strict`, as the regularized
        // step, and only where the run would stop, so every run that solved keeps its bits
        let lag = res.is_none()
            && depth >= HALVINGS
            && reach
            && !self.model.strict
            && self.pushes_thread();
        if lag {
            res = self.lag_push(h, t1, &warm0, fallback)?;
        }
        // a law whose q_a the step carried past a whole piece of its table with the follower below
        // a knot it passed (rung Z.3, `Solver::law_passed`), or (rung AE.2, issue 0003) past one
        // crest with the follower below it, carried into its own piece's line: halved as a step
        // that did not converge, and at the halving's floor the run stops naming it
        if let Some((ev, c)) = &res
            && let Some((name, pass)) = self.law_passed(ev, h, &c.free)
        {
            if depth >= HALVINGS {
                let what = match pass {
                    LawPass::Whole => "passes a whole piece of its table below a knot",
                    LawPass::Crest => "passes a crest of its table with the follower below it",
                };
                return Err(Error::Tendon(format!(
                    "t = {} s: law {name:?}'s q_a {what} in one step at h = {} s",
                    involve_scene::json::py_format_g(self.t, 6),
                    involve_scene::json::py_format_g(h, 3)
                )));
            }
            res = None;
        }
        // a catch past a law's jam whose stick the step solved past its friction's bound (rung
        // AM.3c, `Solver::law_catch_past_bound`): halved as a step that did not converge, and at
        // the halving's floor the run stops naming it
        if let Some((ev, _)) = &res
            && let Some((name, f, bound)) = self.law_catch_past_bound(ev)
        {
            if depth >= HALVINGS {
                return Err(Error::Tendon(format!(
                    "t = {} s: law {name:?}'s friction at a catch past its jam stands past its \
                     bound (|f| = {} N, mu kappa lam = {} N) at h = {} s",
                    involve_scene::json::py_format_g(self.t, 6),
                    involve_scene::json::py_format_g(f.abs(), 3),
                    involve_scene::json::py_format_g(bound, 3),
                    involve_scene::json::py_format_g(h, 3)
                )));
            }
            res = None;
        }
        if let Some((ev, ctx)) = res {
            // a law's crest crossed by a step whose far row pushes its follower from below that
            // row's line (rung Z.3, `Solver::law_split`): the step split at the crest, each part a
            // step one halving deeper (so the splits are bounded as the halvings are), the two
            // one step of the clock's count, as P.1's split; at the halving's floor taken whole
            if depth < HALVINGS
                && let Some(frac) = self.law_split(&ev, h)
            {
                self.warm = warm0;
                self.counters.at_floor = floor0;
                self.counters.splits += 1;
                self.counters.law_splits += 1;
                let x = frac * h;
                let t0 = self.t;
                let parts = self
                    .step_in(x, t0 + x, depth + 1, done)
                    .and_then(|()| self.step_in(h - x, t1, depth + 1, done));
                self.counters.steps = self.counters.steps.saturating_sub(1);
                return parts;
            }
            // a segment whose crossing is located within `SPLIT_LEAST` of an end is taken as taut
            // from that end (rung P.2): the next crossing is looked for without it, and the parts
            // of a split for another carry it as one already placed
            let mut done = done.to_vec();
            while let Some(cross) = self.crossing(&ev, h, &done) {
                // the unsplit step is set aside: its tangent points' warm start and its count at
                // the float floor are put back, as before it was solved, and kept for the step
                // taken whole
                let warm1 = std::mem::replace(&mut self.warm, warm0.clone());
                let floor1 = std::mem::replace(&mut self.counters.at_floor, floor0);
                if let Some(split) = self.split_at(h, t1, depth, &done, cross) {
                    return split;
                }
                self.warm = warm1;
                self.counters.at_floor = floor1;
                done.push((cross.ci, cross.j));
            }
            // a spring whose ends went through each other in this step (rung E.2, attempt 2): its
            // length is never exactly zero at a solved step, so the guard in `evaluate` alone let
            // such a run go on with the spring's line, and so its force, reversed
            if let Some(msg) = self.spring_crossed(&ev, t1) {
                return Err(Error::Tendon(msg));
            }
            self.commit(ev, &ctx, h);
            // a span that went through zero length in this step (rung S.1)
            if let Some(r) = self.passed_through() {
                return Err(Error::RanOut(Box::new(r)));
            }
            self.track_spans();
            Ok(())
        } else {
            if depth >= HALVINGS {
                // a segment within one step of running out is why (rung S.1)
                if let Some(r) = self.running_out() {
                    return Err(Error::RanOut(Box::new(r)));
                }
                // the regularized step's own attempt, where it was made (rung AI.2): named after the
                // rigid step's, its worst row in the same words
                // or, under `strict` (rung AI.3), that it was not tried and why
                let lagged = if lag {
                    "; nor with its screws' threads reading their contacts' push of the step \
                     before"
                } else {
                    ""
                };
                let second = if fallback {
                    format!(
                        "; nor does its regularized step (every friction row on the smooth \
                         law){}{lagged}",
                        soft_stall.map_or_else(String::new, |w| w.said())
                    )
                } else if self.model.strict && self.positions_reach {
                    // the floor's last try withheld too where it was reachable (rung AM.10,
                    // attempt 6: attempt 5's verifier's note 6), after the words docs/model.md
                    // quotes
                    let also = if reach && self.pushes_thread() {
                        STRICT_LAG
                    } else {
                        ""
                    };
                    format!("{STRICT_STOP}{also}")
                } else {
                    String::new()
                };
                return Err(Error::Tendon(format!(
                    "t = {} s: the step does not converge at h = {} s{}{second}",
                    involve_scene::json::py_format_g(self.t, 6),
                    involve_scene::json::py_format_g(h, 3),
                    stall.map_or_else(String::new, |w| w.said())
                )));
            }
            self.counters.halvings += 1;
            let mid = self.t + h / 2.0;
            self.step_in(h / 2.0, mid, depth + 1, done)?;
            self.step_in(h / 2.0, t1, depth + 1, done)
        }
    }

    /// The rescue (rung G.3, issue 0001): the step of h ending at `t1`
    /// solved again where the first solve failed at the halving's floor, so
    /// where the run would otherwise stop ("the step does not converge").
    /// From the same predictor and warm start (`warm0`), in up to three
    /// passes, each only where the ones before it failed:
    /// - `Rescue::Slide`: every node on the capstan law, no hold rule
    ///   (`hold_row`), whose row jumps by `|ds| (1 / gam - cd)` where a
    ///   segment crosses slack with the cord still running over the node;
    /// - `Rescue::Hold`: the hold rule as in the first solve (the issue's
    ///   minimal scene stops at 2.73452 s without this pass);
    /// - `Rescue::Smooth` (rung G.3b): the first pass's rows smoothed, with
    ///   continuation ([`Solver::smooth_newton`]), where a segment resting at
    ///   its slack corner within a double pins the breakpoint search (the
    ///   issue's minimal scene stops at 3.431337 s without this pass, and
    ///   `handover_corner` at 0.692223 s).  A rescue G.3's two passes solve is
    ///   solved as before.
    ///
    /// The first two passes with the breakpoint search ([`Solver::rescue_search`]),
    /// a direction that does not chase rows at float64's floor, accepted
    /// once every other row is under `newton_tol`
    /// ([`Solver::floor_filter`]), and `RESCUE_NEWTON` times `newton_max`
    /// iterations.
    ///
    /// The cause, traced in G.2: where a cord goes slack, or comes taut,
    /// while it still runs over its nodes, the node rows across a segment's
    /// zero-tension corner are scaled seven to ten orders apart (the drag's
    /// `NODE_DRAG / h` on the slack side, the segment's `EA / L0` on the
    /// taut side), and at a 14-turn capstan one double of `s` is over
    /// `newton_tol`.  Semi-smooth Newton's full step lands on the other
    /// piece; the monotone search crawls or closes a period-2 cycle, and
    /// halving keeps both.
    ///
    /// It acts only where today's solve fails at the floor, so no step any
    /// run commits without it is decided differently, and no golden byte
    /// moves (ruling 4 of the 1.7.1 batch).  Since rung H.3 (1.7.2) also
    /// above the floor, at `RESCUE_DEPTH` or deeper, where a rescue that
    /// solved has the run armed (`RESCUE_ARMED`): still only in a run that
    /// has already needed it at the floor, so every run that never does
    /// (every golden run) is as before.  Not silent: each rescue is
    /// counted ([`Counters::rescued`], which summary.md and the run's stdout
    /// line say since rung H.2) and is a `solver.rescue` event under
    /// `INVOLVE_TELEMETRY` (the step's start and length, whether it was
    /// solved, the passes and the Newton iterations it spent: `passes` 3 is
    /// the smoothing's, counted in [`Counters::smoothed`] too); a step it
    /// accepted at float64's floor (the floor filter's acceptance, not one
    /// that converged under `newton_tol`) counts in `at_floor` as well,
    /// which the run's summary prints.
    fn rescue(&mut self, h: f64, t1: f64, warm0: &[Warm]) -> Result<Option<(Eval, Ctx)>, Error> {
        let iters0 = self.counters.newton_iters;
        let mut res = None;
        let mut pass = 0;
        for mode in [Rescue::Slide, Rescue::Hold, Rescue::Smooth] {
            pass += 1;
            self.warm = warm0.to_vec();
            self.rescue = mode;
            self.floor_ok = true;
            let r = self.solve(h, t1);
            self.rescue = Rescue::Off;
            self.floor_ok = false;
            self.sig.clear();
            res = match r {
                Ok(r) => r,
                Err(Error::Tendon(_)) => None,
                Err(e) => return Err(e),
            };
            if res.is_some() {
                break;
            }
        }
        if res.is_some() {
            self.counters.rescued += 1;
            if pass == 3 {
                self.counters.smoothed += 1;
            }
        }
        if crate::telemetry::on() {
            use crate::telemetry::{Val, event};
            event(
                "solver.rescue",
                "event",
                &[
                    ("t", Val::Num(self.t)),
                    ("h", Val::Num(h)),
                    ("solved", Val::Int(usize::from(res.is_some()))),
                    ("passes", Val::Int(pass)),
                    ("newton", Val::Int(self.counters.newton_iters - iters0)),
                ],
            );
        }
        Ok(res)
    }

    /// The earliest crossing in a solved step of h (rung P.1): a segment of a
    /// damped cord (`damping > 0`) slack at the step's start (its strain
    /// `eps_prev < 0`) and taut at its end by more than the solve resolves
    /// (`eps > SPLIT_STRAIN newton_tol / EA`, rung P.2), not yet split for
    /// `SPLITS_PER_SEGMENT` times in this step (`done`); the step is long
    /// enough for two parts of `SPLIT_LEAST` of the scene's step.  Whether
    /// its instant lies that far from both ends is judged on the instant
    /// located, not on this estimate (rung P.2, P.1's verifier's fault 3: a
    /// crossing at 0.995 of a step whose estimate fell past the floor was
    /// left unsplit, its first catch 387 N where the split gives 1184 N).
    /// The instant, first estimated: linear in the gap along its rate at the
    /// step's start, `-eps_prev / rate`, the rate the strain's change over the
    /// last committed step (backward Euler's step ends at the velocity the
    /// next starts from, so that is the rate the step starts at); where there
    /// is none (the first step) or it does not reach zero within the step,
    /// the linear root between the step's two ends, `h eps_prev / (eps_prev -
    /// eps)`, which falls late (the unsplit end is the ramped damper's,
    /// already pulling).  None when there is none: the step is committed as
    /// solved.
    ///
    /// Why damped cords only: an undamped cord's pull `EA eps` is continuous
    /// where it comes taut, zero at the contact, and a step that ramps it in
    /// over the step has the law's own pull at its end.  The Kelvin-Voigt
    /// law's damper jumps there by `c v`, and the step ramped it in over the
    /// part of the step after the contact (`(eps - max(eps_prev, 0)) / h`,
    /// rung S.2): under-resolved where `m / c` is a few steps (S.2's
    /// verifier's fault 2: 9 to 29 % low, under half where a step or less).
    /// mk2's cords are undamped: its level 5 runs meet no split.
    fn crossing(&self, ev: &Eval, h: f64, done: &[(usize, usize)]) -> Option<Crossing> {
        let least = SPLIT_LEAST * self.model.h;
        if h < 2.0 * least {
            return None;
        }
        let mut best: Option<Crossing> = None;
        for (ci, c) in self.model.cables.iter().enumerate() {
            if c.beta <= 0.0 {
                continue;
            }
            // a crossing the solve resolves: the unsplit end's strain over newton_tol / EA (rung
            // P.2, SPLIT_STRAIN); a segment exactly at its rest length at the step's start starts at
            // the contact, and the step is already the remainder
            let resolved = SPLIT_STRAIN * self.model.newton_tol / c.ea;
            for (j, (&e0, &e1)) in self.eps_prev[ci].iter().zip(&ev.segs[ci].eps).enumerate() {
                if !(e0 < 0.0 && e1 > resolved) {
                    continue;
                }
                if done.iter().filter(|&&d| d == (ci, j)).count() >= SPLITS_PER_SEGMENT {
                    continue;
                }
                // along the strain's rate at the step's start where the last step gives it (its
                // strain's change over that step: backward Euler's step ends at the velocity this
                // step starts from), else between the step's two ends
                let rate = match self.seg_prev.get(ci) {
                    Some((ell, l0)) if j < ell.len() && j < l0.len() && self.h_last > 0.0 => {
                        (e0 - (ell[j] / l0[j] - 1.0)) / self.h_last
                    }
                    _ => 0.0,
                };
                let along = -e0 / rate;
                let at = if rate > 0.0 && along < h {
                    along
                } else {
                    h * e0 / (e0 - e1)
                };
                if best.as_ref().is_none_or(|b| at < b.at) {
                    best = Some(Crossing {
                        ci,
                        j,
                        at,
                        e0,
                        e1,
                        rate,
                        resolved,
                    });
                }
            }
        }
        best
    }

    /// A step of h split at the instant `cross`'s segment comes taut (rung
    /// P.1, 1.3.1's item 1): the instant located by [`Solver::locate`],
    /// then the step's first part to it and the remainder to `t1`, each a
    /// step of its own ([`Solver::step_in`]: halved if it fails, as any step
    /// is, and the remainder split again where another segment comes taut),
    /// with the segment in `done`.  None where the instant lies within
    /// `SPLIT_LEAST` of the scene's step of either end of the step (rung P.2,
    /// P.1's verifier's fault 3: judged on the located instant, whatever the
    /// first estimate): the caller takes the step whole, as solved.
    ///
    /// Why: in the remainder the segment starts at its rest length, so the
    /// damping's rate `(eps - max(eps_prev, 0)) / h` (rung S.2) is the
    /// contact's own, and backward Euler's damper pulls `c v1` from the first
    /// step after the contact: the Kelvin-Voigt law's jump where it happens.
    /// The unsplit step ramped the damper in over the part of the step after
    /// the contact, its first-step pull about `c v` times that part's share
    /// (S.2's verifier's model of the step, a script not kept).
    fn split_at(
        &mut self,
        h: f64,
        t1: f64,
        depth: usize,
        done: &[(usize, usize)],
        cross: Crossing,
    ) -> Option<Result<(), Error>> {
        let t0 = self.t;
        let (at, residual, solves, width) = self.locate(h, depth, &cross, SPLIT_ITERS);
        if crate::telemetry::on() {
            use crate::telemetry::{Val, event};
            let c = &self.model.cables[cross.ci];
            event(
                if at.is_some() {
                    "solver.split"
                } else {
                    "solver.unsplit"
                },
                "event",
                &[
                    ("t", Val::Num(t0)),
                    ("h", Val::Num(h)),
                    ("depth", Val::Int(depth)),
                    ("cable", Val::Str(&c.name)),
                    ("segment", Val::Int(cross.j)),
                    ("first", Val::Num(cross.at)),
                    ("at", Val::Num(at.unwrap_or(f64::NAN))),
                    ("eps_start", Val::Num(cross.e0)),
                    ("eps_unsplit", Val::Num(cross.e1)),
                    ("residual", Val::Num(residual)),
                    ("solves", Val::Int(solves)),
                    ("bracket", Val::Num(width)),
                ],
            );
        }
        let x = at?;
        self.counters.splits += 1;
        let mut done = done.to_vec();
        done.push((cross.ci, cross.j));
        let parts = self
            .step_in(x, t0 + x, depth, &done)
            .and_then(|()| self.step_in(h - x, t1, depth, &done));
        // the two parts are one step of the clock's count (the brief's "a split adds no step"):
        // counted once in `steps`, and in `splits`; a part halved adds its halving's step as any
        // halved step does
        self.counters.steps = self.counters.steps.saturating_sub(1);
        Some(parts)
    }

    /// The instant within a step of h (from its start) at which `cross`'s
    /// segment comes taut, its strain's root (rung P.1; rung P.2, P.1's
    /// verifier's fault 1): the latest point found on the slack side (the
    /// segment's strain at the first part's end within the solve's
    /// resolution of zero or under it, rung P.3) of a bracket on the
    /// root, which is located when the bracket is `SPLIT_TOL` of the step
    /// wide.  Each solve is of the first part from the step's start (the warm
    /// start and the float floor's count put back after it: nothing is
    /// committed); a solve that fails is taken as past the root (it bounds
    /// the bracket from above), and one whose strain is within the solve's
    /// resolution as short of it (rung P.3).  The first at
    /// [`Solver::crossing`]'s estimate (`cross.at`); each after it at the
    /// root [`Bracket::predict`] gives (the quadratic through the slack
    /// side's points, the step's start and the two latest slack points or
    /// the start, its rate and the latest one; the taut side's secant after
    /// a taut solve or where the slack side is flat, rung C.2) where that
    /// falls inside the bracket; with no slack point yet, short of the
    /// latest taut one by a back-off that grows eight times a solve; else
    /// the bracket's middle; the prediction aimed a quarter of the tolerance
    /// past the root after a slack point and short of it after a taut one
    /// (eight times farther for each further solve on the same side since
    /// C.2: [`Bracket::offset`]), so a good prediction closes the bracket in
    /// two solves (rung P.2; P.1 aimed the secant through the two latest
    /// slack points, then regula falsi with Illinois' halving).
    /// Where the last two solves did not together halve the bracket, the
    /// next is at its middle (rung C.2, [`Halving`]), so any three solves
    /// halve it at least once and `SPLIT_ITERS` solves locate any instant to
    /// `SPLIT_TOL` (rung C.2b: C.2 wrote every second solve, and a cap of
    /// 42 that a creeping adversary leaves 6.1e-5 of the step wide); before C.2 the
    /// cap was 8 and 596 of the 3,459 splits of v1.5's sweeps ended at it
    /// with the bracket up to 0.032 of the step.  `iters` solves at most
    /// (`SPLIT_ITERS`; a test asks fewer, and then the bracket may be wider
    /// than `SPLIT_TOL`): the latest slack-side point is returned all the
    /// same.  Returns the
    /// instant (None where it lies within `SPLIT_LEAST` of the scene's step
    /// of either end: the step is then taken whole), the strain there, the
    /// solves spent and the bracket's width (telemetry's).
    ///
    /// Why the slack side and the bracket's width: the strain at a first
    /// part's end is a smooth function of its length while the segment
    /// stays slack (the bodies' own motion: backward Euler's free step is
    /// quadratic in its length), and bends past the root where the ramped
    /// damper pulls, so the slack side's points extrapolate well and the
    /// taut side's do not.  P.1 judged the instant on the strain over the
    /// bracket's secant slope, which is the slack side's: on a flat taut side
    /// (`damping / step` 20000) a taut point with a small strain passed, the
    /// instant 7.6e-4 of a step late at the cap (P.1's verifier,
    /// `probe/taut.py`).  The width bounds the instant whatever either
    /// side's slope.  A first part ending a hair before the contact also
    /// keeps clear of the tension law's corner (the segment exactly at its
    /// rest length beside a node switching from held to sliding), where 24
    /// of P.1's 525 stress-cord first parts failed and were halved (the
    /// verifier's variant B, landing on the slack side: the halvings back
    /// to S.3's count).
    fn locate(
        &mut self,
        h: f64,
        depth: usize,
        cross: &Crossing,
        iters: usize,
    ) -> (Option<f64>, f64, usize, f64) {
        let least = SPLIT_LEAST * self.model.h;
        let tol = SPLIT_TOL * h;
        let (ci, j) = (cross.ci, cross.j);
        let warm0 = self.warm.clone();
        let floor0 = self.counters.at_floor;
        let mut br = Bracket::new(h, cross);
        let mut x = cross.at.clamp(least, h - least);
        let mut solves = 0;
        // the bracket's halving, the cap's derivation (rung C.2; `Halving` since C.2b)
        let mut halving = Halving::new(h);
        while solves < iters {
            solves += 1;
            self.floor_ok = depth >= HALVINGS;
            let res = self.solve(x, self.t + x);
            self.floor_ok = false;
            self.warm.clone_from(&warm0);
            self.counters.at_floor = floor0;
            let g = match res {
                Ok(Some((ev, _))) => ev.segs[ci].eps[j],
                _ => f64::NAN,
            };
            br.add(x, g);
            if crate::telemetry::on() {
                use crate::telemetry::{Val, event};
                event(
                    "solver.locate",
                    "event",
                    &[
                        ("x", Val::Num(x / h)),
                        ("eps", Val::Num(g)),
                        ("lo", Val::Num(br.lo.0 / h)),
                        ("hi", Val::Num(br.hi.0 / h)),
                    ],
                );
            }
            if br.hi.0 - br.lo.0 <= tol || br.hi.0 <= least || br.lo.0 >= h - least {
                break;
            }
            // the next solve: past the predicted root after a slack point, short of it after a taut
            // or failed one (`Bracket::offset`), inside the bracket; at its middle where the last
            // two solves did not together halve it (rung C.2, `Halving`), or where the aim falls
            // outside it.  A middle clamped to the floor still halves: it is clamped only where the
            // bracket is narrower than two floors with an end within one of the step's, so the
            // solve leaves at most half of it (rung C.2b)
            let width = br.hi.0 - br.lo.0;
            let must = halving.after(width);
            let root = br.predict(cross);
            let aim = root + br.offset();
            let next = if !must && aim > br.lo.0 && aim < br.hi.0 {
                aim
            } else {
                0.5 * (br.lo.0 + br.hi.0)
            }
            .clamp(least, h - least);
            if next.to_bits() == x.to_bits() {
                break;
            }
            x = next;
        }
        // the latest slack-side point, where it leaves both parts `SPLIT_LEAST` at least (rung
        // P.2, P.1's verifier's fault 3: the floor judged on the located instant, not on the
        // first estimate); none where it is nearer either end (no slack point past the floor
        // from the start, or one within it of the end)
        let width = br.hi.0 - br.lo.0;
        let at = (br.lo.0 >= least && br.lo.0 < h - least).then_some(br.lo.0);
        (at, br.lo.1, solves, width)
    }

    /// The step's results made the state (`_commit`): the energy accounts
    /// (the step's end values times its increments), the drives' forces,
    /// the predictor's rates, the strains and the branch references.
    #[expect(
        clippy::too_many_lines,
        reason = "one procedure in the order of the original it ports, and the runners' booking \
                  (rung K.3) beside the nodes'"
    )]
    fn commit(&mut self, ev: Eval, ctx: &Ctx, h: f64) {
        // each law's references at this step (rung AM.3b), read before the state moves on: the
        // open test's reach is measured from them
        let law_refs: Vec<f64> = (0..self.model.laws.len())
            .map(|k| self.law_gref(k, 0).abs().max(self.law_gref(k, 1).abs()))
            .collect();
        let nq = self.model.nq();
        // every body's momentum at the step's start, for the joints' reactions (rung AA.3), read
        // before the state moves on; none on a model that computes no reactions
        let mom0 = self
            .model
            .reacting()
            .then(|| self.momenta_every(&self.last.joints, &self.v));
        let mut dq: Vec<f64> = (0..nq).map(|i| ev.q1[i] - self.q[i]).collect();
        // a ball's and a free body's turn moved h w1 (`log(R1 R0^T)`, while h |w1| < pi), which
        // q1 - q0 is not across the logarithm's branch (rung AC.4; AC.0-derive section 5)
        for t in self.model.turn_starts() {
            for (d, v) in dq[t..t + 3].iter_mut().zip(&ev.v1[t..t + 3]) {
                *d = h * v;
            }
        }
        // the prescribed coordinates' drive force (a coordinate in a chain: its inertial force
        // less Q, as its momentum row; rung M.4b)
        let drive: Vec<f64> = (0..nq)
            .map(|i| {
                if self.model.coupled[i] {
                    ev.inertial[i] - ev.qtot[i]
                } else {
                    self.model.m[i] * (ev.v1[i] - self.v[i]) / h - ev.qtot[i]
                }
            })
            .collect();
        // drive[presi] . dq[presi] + (Qe + Qm) . dq, each summed in order (rung C.2; from R.6 to
        // C.2 NumPy's 1-D dot as OpenBLAS's ddot sums it)
        let dp: Vec<f64> = ctx.presi.iter().map(|&i| drive[i]).collect();
        let qp: Vec<f64> = ctx.presi.iter().map(|&i| dq[i]).collect();
        let e_in = inner(&dp, &qp);
        let ext: Vec<f64> = (0..nq).map(|i| ev.qe[i] + ev.qm[i]).collect();
        let e_ext = inner(&ext, &dq);
        self.e_in += e_in + e_ext;
        for (ci, c) in self.model.cables.iter().enumerate() {
            let sg = &ev.segs[ci];
            // a sleeve's runners hold their material coordinates (rung K.3): no node slides
            for (_, sa, sb, t) in c.inner_nodes().filter(|_| c.sleeve.is_none()) {
                let i = c.sidx[t];
                let ds = ev.s1[i] - self.s[i];
                let (node, damp, terms) = node_slide(c, sg, (sa, sb), ds, h, self.model.newton_tol);
                self.e_node += node;
                self.e_damp += damp;
                self.node_terms.add(&terms);
            }
            // the damping's work over the stretch the step made, from the strain it started at: a
            // rezone's where one set it (rung AF.5), the last step's end elsewhere
            let start = |j: usize| {
                self.eps_rezoned
                    .iter()
                    .find(|x| x.0 == ci && x.1 == j)
                    .map_or(self.eps_prev[ci][j], |x| x.2)
            };
            let terms: Vec<f64> = (0..c.k)
                .map(|j| sg.d[j] * sg.l0[j] * (sg.eps[j] - start(j)))
                .collect();
            self.e_damp += pairwise_sum(&terms);
        }
        // the runners' slips (rung K.3; the booking rung K.9's, the owner's ruling (a) of
        // 2026-12-01), booked as `node`.  Each of a runner's two rows is a Coulomb box on mu N
        // with the node drag (`runner_rows`), so the work a slip does against it over the step
        // is the row's force times the slip, `(mu N + cd |dx|) |dx|`: z's on dz, psi's on the
        // arc r dpsi, N the step's end.  K.3 booked the elastic energy the runners' move
        // releases at the step's end coordinates, U(q1, rz0) - U(q1, rz1), which is that work
        // plus the move's Bregman gap; the gap belongs to the balance as every elastic gap of
        // the step does (ladders.rs, "The energy bound"), and booked as `node` it took the
        // balance's first-order part off at h and h / 2 unevenly: 13-sheath-core, whose
        // runners' angles slip, walked at 3.5 times its bound (0.046 booked as the rows'
        // work), as no case before it, every one of whose runners held its angle, could show.
        // The release stays where a runner starts the step out of its box (a smooth sleeve's
        // at its lay, `sleeve_bunch`): its move then is not a slip at the bound but a jump to
        // balance whose energy no row's force measures, and the sleeve books K.3's release
        // that step.  Out of the box is past its bound, the drag at the last step's slip and
        // four `newton_tol` (the row's residual is a force), and not held at its track's end.
        if !self.model.runners.is_empty() {
            let kin = self.model.tree.kin(&ev.joints);
            let nq = self.model.nq();
            let cd = NODE_DRAG / h;
            let cd0 = if self.h_last > 0.0 {
                NODE_DRAG / self.h_last
            } else {
                cd
            };
            for (ci, c) in self.model.cables.iter().enumerate() {
                let (Some(sl), Some(sev1)) = (&c.sleeve, &ev.sleeves[ci]) else {
                    continue;
                };
                let mut work = Vec::new();
                let mut released = false;
                for (ri, rr) in self.model.runners.iter().enumerate() {
                    if rr.cable != ci {
                        continue;
                    }
                    let n1 = ev.runner_f[ri][2];
                    let [fz0, ft0, n0] = self.last.runner_f[ri];
                    let z0 = self.rz[2 * ri];
                    let at_end = z0 <= sl.track.0 || z0 >= sl.track.1;
                    for (col, len, f0, end) in
                        [(2 * ri, 1.0, fz0, at_end), (2 * ri + 1, sev1.r, ft0, false)]
                    {
                        let dx = (len * (ev.rz1[col] - self.rz[col])).abs();
                        work.push((rr.mu * n1 + cd * dx) * dx);
                        let prev = (len * self.drz[col]).abs();
                        let bound = rr.mu * n0 + cd0 * prev + 4.0 * self.model.newton_tol;
                        released |= !end && f0.abs() > bound;
                    }
                }
                self.e_node += if released {
                    let sev0 = sl.eval(&kin, &ev.joints.poses, &ev.q1, &self.rz, nq);
                    let l0 = &ev.segs[ci].l0;
                    let elastic = |sev: &SleeveEval| -> f64 {
                        let el: Vec<f64> = sev
                            .segs
                            .iter()
                            .zip(l0)
                            .map(|(sg, l)| {
                                let e = sg.p / l - 1.0;
                                if e > 0.0 { c.ea * l * e * e / 2.0 } else { 0.0 }
                            })
                            .collect();
                        pairwise_sum(&el)
                    };
                    elastic(&sev0) - elastic(sev1)
                } else {
                    pairwise_sum(&work)
                };
            }
        }
        // the springs' dampers (rung E.2): c (L - L_c) / h times L - L_c, each never negative
        for (se, lc) in ev.springs.iter().zip(&self.spring_len) {
            self.e_damp += se.damp * (se.len - lc);
        }
        // the force laws' dampers (rung AD.3): c (L - L_c) / h times L - L_c, each never
        // negative; a magnet books nothing here (its potential is in `elastic`); a bumper's
        for ((fl, se), lc) in self
            .model
            .forces
            .iter()
            .zip(&ev.forces)
            .zip(&self.force_len)
        {
            // the bumper's (rung AD.4) its damping share, c dL^2 / h engaged, k (L0 - L) dL
            // clamped, each never negative ([`bumper_law`])
            if matches!(fl.law, PairLaw::Damper { .. } | PairLaw::Bumper { .. }) {
                self.e_damp += se.damp * (se.len - lc);
            }
        }
        // the joint springs' dampers (rung X.4): c dq / h times dq, each never negative
        for (js, je) in self.model.joint_springs.iter().zip(&ev.jsprings) {
            self.e_damp += je.damp * dq[js.dof];
        }
        // a ball's damping on its turn (rung AC.4): c w1 times its turn h w1, never negative
        for &(t, c) in &self.model.turn_damping {
            for (v, d) in ev.v1[t..t + 3].iter().zip(&dq[t..t + 3]) {
                self.e_damp += c * v * d;
            }
        }
        let nfr = self.model.fric.len();
        if nfr > 0 {
            let terms: Vec<f64> = (0..nfr)
                .map(|i| {
                    -(ev.ff[i]
                        * (0..nq)
                            .map(|c| ev.jf[i * nq + c] * dq[c])
                            .fold(0.0, |s, x| s + x))
                })
                .collect();
            self.e_slide += pairwise_sum(&terms);
        }
        // the contacts' friction (rung Y.4; Y.0's section 11: `slide`, sliding between two
        // bodies' surfaces), each row's force times its slip over the step, -f (J_t . dq), as a
        // friction row's; none without a contact
        if !ev.ck.is_empty() {
            let terms: Vec<f64> = ev
                .ck
                .iter()
                .zip(ev.fk.chunks(2))
                .flat_map(|(c, f)| c.jt.iter().zip(f))
                .map(|(jt, f)| -(f * (0..nq).map(|i| jt[i] * dq[i]).fold(0.0, |s, x| s + x)))
                .collect();
            self.e_slide += pairwise_sum(&terms);
        }
        // the laws' friction (rung Z.4; Z.0's section 7: `slide`, b's point sliding on a's
        // surface), each its force times its slip over the step, -f (J_t . dq), as a contact's;
        // none without a law with friction
        if ev.slip.iter().any(Option::is_some) {
            let terms: Vec<f64> = self
                .model
                .laws
                .iter()
                .zip(&ev.slip)
                .zip(&ev.lf)
                .filter_map(|((l, sl), f)| {
                    sl.map(|sl| -(f * (sl.j[0] * dq[l.a] + sl.j[1] * dq[l.b])))
                })
                .collect();
            self.e_slide += pairwise_sum(&terms);
        }
        // the couplings' losses (rung U.4, U.0's section 6: `slide`, the mesh a pair of joints'
        // friction), each its force times its coordinate's move, as a friction row's -f (jf . dq)
        // at the force `loss_booking` gives (rung AF.4: a catch step's at the load the mesh passes,
        // its impulse left in the balance), the same force `LossBook` books
        let fl_book = self.loss_booking(&ev, ctx, h, &dq);
        if !fl_book.is_empty() {
            let terms: Vec<f64> = self
                .model
                .lossy
                .iter()
                .zip(&fl_book)
                .map(|(&k, f)| -(f * dq[self.loss_coord(k, ctx)]))
                .collect();
            self.e_slide += pairwise_sum(&terms);
        }
        // the prescribed coordinates' drive force; a motor's own torque where its joint is free
        let mut df: Vec<f64> = (0..nq)
            .map(|i| {
                if ctx.presi.contains(&i) {
                    drive[i]
                } else {
                    0.0
                }
            })
            .collect();
        for i in 0..nq {
            if self.model.motor[i].is_some() {
                df[i] = if ctx.presi.contains(&i) {
                    drive[i]
                } else {
                    ev.qm[i]
                };
            }
        }
        self.drive_force = Some(df);
        self.motor_own.clone_from(&ev.qm);
        self.dv = (0..nq).map(|i| ev.v1[i] - self.v[i]).collect();
        self.ds = ev.s1.iter().zip(&self.s).map(|(a, b)| a - b).collect();
        self.drz = ev.rz1.iter().zip(&self.rz).map(|(a, b)| a - b).collect();
        self.rz.clone_from(&ev.rz1);
        self.h_last = h;
        self.q.clone_from(&ev.q1);
        self.v.clone_from(&ev.v1);
        self.s.clone_from(&ev.s1);
        self.lam.clone_from(&ev.lam);
        self.ff.clone_from(&ev.ff);
        self.lc.clone_from(&ev.lc);
        self.fl.clone_from(&ev.fl);
        self.fl_book = fl_book;
        self.lp.clone_from(&ev.lp);
        self.ll.clone_from(&ev.ll);
        self.lf.clone_from(&ev.lf);
        // the contacts' forces and behind flags (rung Y.3; Y.0 5.0, rule 3) at the accepted pose:
        // set beyond the extent more than H behind the plane, kept while the core is more than H
        // behind the plane or the patch overlaps the face by more than H, cleared only where both
        // are within H; none without a contact
        if !ev.ck.is_empty() {
            self.lk.clone_from(&ev.lk);
            self.fk.clone_from(&ev.fk);
            // (rung AI.9) a flag set at a border kept as `Solver::keep_behind` says
            self.keep_behind(&ev);
            // (rung AM.12) a face let go at a handover's crossing kept as `Solver::keep_handed`
            // says
            self.keep_handed(&ev);
        }
        // before the time moves on: the loads in the bearing's pull are read at the step's start,
        // as _commit calls _set_thrust before the time moves
        self.set_thrust(&ev);
        // a closed cord's slipping wraps keep their markers' place on the arc (rung AF.5): found
        // here against the step's start, applied before the next step
        self.rezones = self.rezone(&ev);
        self.eps_rezoned.clear();
        self.eps_prev = ev.segs.iter().map(|s| s.eps.clone()).collect();
        self.spring_len = ev.springs.iter().map(|s| s.len).collect();
        self.spring_dir = ev.springs.iter().map(|s| s.dir).collect();
        if !ev.forces.is_empty() {
            self.force_len = ev.forces.iter().map(|s| s.len).collect();
            self.force_dir = ev.forces.iter().map(|s| s.dir).collect();
        }
        self.refs = self
            .model
            .cables
            .iter()
            .zip(&ev.geo)
            .map(|(c, g)| g.commit_refs(&c.nodes))
            .collect();
        // the step's end as its caller reckoned it on the run's clock (rung S.1), not t + h
        self.t = ctx.t1;
        self.free.clone_from(&ctx.free);
        self.counters.steps += 1;
        self.seg_prev = self
            .last
            .segs
            .iter()
            .map(|sg| (sg.ell.clone(), sg.l0.clone()))
            .collect();
        self.prev_spans = self.last.geo.iter().map(|g| g.spans.clone()).collect();
        // each law's open or closed at the step's end (rung Z.4): its spells found at the step,
        // so a count does not depend on the output rate; none without a law
        if !ev.law.is_empty() {
            // each law's reach on its own rows' gam (rung AI.6, GitHub #13's rule on #17's
            // scale), over the coordinates this step left free, as its rows read it, past the
            // larger of its two rows' references at the step (rung AM.3b): an engaged row
            // converges within newton_tol gam of its reference, not of 0, so a reference held at
            // 1.4e-14 left GitHub #33's gear, loaded at 0.519 N m, at 2.438e-12 rad against a reach
            // of 2.434e-12 at newton_tol 1e-8, read open for one step
            let reach: Vec<f64> = self
                .law_gams(h, &ctx.free)
                .into_iter()
                .zip(&law_refs)
                .map(|(g, r)| law_reach(self.model.newton_tol, g) + r)
                .collect();
            let rule = (reach.as_slice(), self.model.newton_tol);
            self.law_watch
                .step(self.t, (&ev.law, &ev.ll), &ev.q1, &self.model.laws, rule);
        }
        // the joints' reactions at the step's end (rung AA.3), the loads read at t1
        self.set_reactions(&ev, mom0.as_deref(), h, ctx.t1);
        // the step before's evaluation is read no more (rung AL.8: its storage to the store)
        let old = std::mem::replace(&mut self.last, ev);
        self.recycle(old);
    }

    /// Rung AF.5 (1.21.1's item 4, issue 0007; the owner's ruling Q3 (a)):
    /// the rezone of a closed cord's wraps that slid over the step just
    /// solved, found at its commit ([`Rezone`]) and applied before the next
    /// step ([`Solver::apply_rezone`]).  A wrap's marker, the boundary
    /// between its two segments, is a point of the pulley (`route::wrap`'s
    /// `tm`, fixed in the body's frame), so within a step the node row reads
    /// `ds`, the belt passing the marker, which is the slip over the surface
    /// the capstan law needs.  Carried on by a pulley turning under a belt
    /// that slips, the marker would sweep the belt's material from one span
    /// into the other: 1.21.0's belt held still by a fixed pulley moved
    /// 0.211 m of rest length from its slack span to its tight one in 2 s,
    /// its grip falling from 5.85 to 4.48 N (AF.0-derive section 4).
    ///
    /// So a node that slid ([`node_slid`]) has its marker put back at the
    /// fraction of its arc it stood at the step's start, f0 = (tm - tin0) /
    /// dth0: tm1 = tm + (tin1 - tin0) + f0 (dth1 - dth0) (exactly tm where its
    /// tangent angles did not move: a smooth idler fixed to the frame).  The
    /// arc it moves over, a = sf r (tm1 - tm), leaves the segment it lay in
    /// (the one after the node when a > 0, the one before when a < 0) for
    /// the other, and with it that arc's material, rho = a / (1 + eps) at the
    /// strain of the segment it leaves (the upwind one: the remap of a
    /// Lagrangian step's rezone).  The material coordinate at the new marker
    /// is the old plus rho, kept in `s_off`; the unknown `s` stays the slip
    /// coordinate (the next step's `ds` is still the slip, and `slide` how
    /// far the belt has slid over the pulley).
    ///
    /// The remap releases elastic energy, EA rho (`eps_from - eps_to`)^2 / 2
    /// (never a gain: the stored energy is convex and of degree one in
    /// (length, rest)): the slip's work over the arc that the lumped node
    /// row's `(n_a - n_b) ds` leaves out (the belt standing while the surface
    /// slides under it the whole arc, the tension difference times the
    /// surface's travel).  It is booked at the node: 0007's books read a
    /// balance of 2.24e-3 J at 2 s without it, Delta eps / 2 of the slip's
    /// work (AF.5's record).
    ///
    /// The committed step stays the solve's, every column of its frame
    /// with it; the relabelling is between steps.  The strain the damping's
    /// next rate starts from is the solve's too: each slipping step sweeps
    /// the same arc that its rezone returns, so step end to step end is the
    /// belt's own stretch (a rezoned start would read the sweep as a rate,
    /// 0.077 N off the grip at the exhibit's `damping` 0.04 s).
    ///
    /// Only the step's own move is rezoned, not a drift a gripping spell
    /// left (a gripping node's marker rides its pulley with the belt: the
    /// exact Lagrangian case, its `ds` 0): relabelling metres of a long
    /// grip's travel at one segment's strain would put that strain's
    /// difference times the travel into the rest lengths.  A node that
    /// grips is never rezoned, so a belt that never slips keeps its bits.
    /// The open cords' wraps are not rezoned (the owner's ruling Q3 (a):
    /// `docs/model.md`'s 'A belt's slip' names their limit).
    fn rezone(&self, ev: &Eval) -> Vec<Rezone> {
        let tol = self.model.newton_tol;
        let mut out = Vec::new();
        for (ci, c) in self.model.cables.iter().enumerate() {
            if !c.closed || c.sleeve.is_some() {
                continue;
            }
            let (Some(g0), Some(g1), Some(sg)) =
                (self.last.geo.get(ci), ev.geo.get(ci), ev.segs.get(ci))
            else {
                continue;
            };
            let mut off = self.s_off.clone();
            let mut ell = g1.ell.clone();
            let first = out.len();
            for (k, sa, sb, t) in c.inner_nodes() {
                let i = c.sidx[t];
                let gam = sg.l0[sa].min(sg.l0[sb]) / c.ea;
                if c.teeth[k] || !node_slid(self.ds[i], gam, tol) {
                    continue;
                }
                let (Some(w0), Some(w1)) = (g0.w.get(k), g1.w.get(k)) else {
                    continue;
                };
                // the tangent angles at the step's start (the last eval's: a rezone moves none)
                // and its end, and the marker the step had (this eval's: the last rezone's)
                let (tin0, dth0) = (w0.tin, w0.dth);
                let (tin1, dth1, tm) = w1.wref;
                if !(dth0 > 0.0 && dth1 > 0.0) {
                    continue;
                }
                let f0 = (tm - tin0) / dth0;
                let tm1 = tm + (tin1 - tin0) + f0 * (dth1 - dth0);
                // sf r, the arc's length a radian (the helix's), from the arc itself
                let a = (w1.arc_in + w1.arc_out) / dth1 * (tm1 - tm);
                if a == 0.0 || !a.is_finite() {
                    continue;
                }
                let from = if a > 0.0 { sb } else { sa };
                let rho = a / (1.0 + sg.eps[from]);
                off[i] += rho;
                ell[sa] += a;
                ell[sb] -= a;
                out.push(Rezone {
                    cable: ci,
                    node: k,
                    unknown: i,
                    tm: tm1,
                    rho,
                    released: 0.0,
                    strains: Vec::new(),
                });
            }
            if out.len() > first {
                // the elastic energy the remap releases: the eval's EA L0 eps^2 / 2 of a taut
                // segment, before and after
                let l0 = route::rest_lengths(&Self::s_nodes(c, g1, &ev.s1, &off));
                let stored = |l: f64, e: f64| {
                    if e > 0.0 { c.ea * l * e * e / 2.0 } else { 0.0 }
                };
                let strains: Vec<(usize, f64)> = (0..c.k)
                    .filter(|&j| {
                        l0[j].to_bits() != sg.l0[j].to_bits()
                            || ell[j].to_bits() != g1.ell[j].to_bits()
                    })
                    .map(|j| (j, ell[j] / l0[j] - 1.0))
                    .collect();
                out[first].released = strains
                    .iter()
                    .map(|&(j, e)| stored(sg.l0[j], sg.eps[j]) - stored(l0[j], e))
                    .sum();
                out[first].strains = strains;
            }
        }
        out
    }

    /// Rung AF.5: the rezones the last commit found ([`Solver::rezone`]),
    /// applied before the next step's first solve (once, whether it is then
    /// halved or split): each node's material offset and committed marker
    /// angle, and the energy the remap released booked at the nodes.
    fn apply_rezone(&mut self) {
        for z in std::mem::take(&mut self.rezones) {
            self.s_off[z.unknown] += z.rho;
            if let Some(Some(Branch::Wrap { tm, .. })) =
                self.refs.get_mut(z.cable).and_then(|r| r.get_mut(z.node))
            {
                *tm = z.tm;
            }
            self.e_node += z.released;
            self.eps_rezoned
                .extend(z.strains.iter().map(|&(j, e)| (z.cable, j, e)));
        }
    }

    /// The message stopping a run whose spring's ends went through each
    /// other in the solved step `ev` to t1, if one did: its line reversed,
    /// the rule `passed_through` applies to a span (rung S.1).
    #[expect(
        clippy::neg_cmp_op_on_partial_ord,
        reason = "a negated comparison stops on NaN too"
    )]
    fn spring_crossed(&self, ev: &Eval, t1: f64) -> Option<String> {
        // A spring has no contact at zero length (rung E.2, attempt 2).  Its line from its first
        // end to its second, dir, turns continuously while its length stays above zero; a step
        // that takes its ends through each other reverses it.  So a solved step whose dir has a
        // dot product <= 0 with the committed one (a quarter turn or more in one step, which a
        // spring sweeping past its other end without meeting it takes only at a step far too
        // long for its motion) stops the run naming the spring, rather than going on with its
        // force pointing the other way.
        // A force law (rung AD.3) the same: its line reversed is its ends gone through each
        // other, a magnet's two faces or a damper's two ends, which the law does not hold.
        let spring = self
            .model
            .springs
            .iter()
            .zip(&ev.springs)
            .zip(&self.spring_dir)
            .find(|((_, se), dc)| !(dot(se.dir, **dc) > 0.0))
            .map(|((sp, se), _)| ("spring", sp.name.as_str(), se.len, "a spring"));
        let (what, name, len, has) = spring.or_else(|| {
            self.model
                .forces
                .iter()
                .zip(&ev.forces)
                .zip(&self.force_dir)
                .find(|((_, se), dc)| !(dot(se.dir, **dc) > 0.0))
                .map(|((fl, se), _)| ("force law", fl.name.as_str(), se.len, "a force law"))
        })?;
        Some(format!(
            "{what} {name}: its ends met (its line reversed in the step to t = {} s, {} m long \
             after it); {has} has no contact at zero length",
            involve_scene::json::py_format_g(t1, 6),
            involve_scene::json::py_format_g(len, 3)
        ))
    }

    /// The segment the last step ran out, if any (rung S.1, 1.3.0's item
    /// 3): a span whose direction reversed over the step (its end passed
    /// through the node it was drawn up to: the cord through the hole), or
    /// whose length went to exactly zero: the spans before the step
    /// (`prev_spans`) against those after it (`last`).  A span turning
    /// through more than a right angle in one step is one whose end went
    /// through its node; the grazing tail of `docs/examples/3-capstan`,
    /// whose end passes the post's tangent point, keeps its direction
    /// (its tangent point moves round the post ahead of it) and is not one.
    ///
    /// And (rung S.2, S.1's verifier's fault 2) a span pointing against its
    /// direction at its longest (`span_ref`) while it is shorter than
    /// `RUN_OUT_PASS` of that length: its end went past its node, beside
    /// it, over several steps (an end a few millimetres beside its via, the
    /// weight of `docs/examples/5-drum` wound in past its take-off, which ran
    /// on 0.12 s to 1.3e8 N with no event).  The model has no contact between
    /// an end and its node, so an end passing farther off than that runs on,
    /// its cord swinging round the node.
    fn passed_through(&self) -> Option<RunOut> {
        let md = &self.model;
        for (ci, c) in md.cables.iter().enumerate() {
            let (Some(old), Some(new)) = (self.prev_spans.get(ci), self.last.geo.get(ci)) else {
                continue;
            };
            for (a, b) in old.iter().zip(&new.spans) {
                if a.j != b.j || a.len <= 0.0 {
                    continue;
                }
                let d = dot(a.u, sub(b.b, b.a));
                if b.len <= 0.0 || d < 0.0 {
                    return Some(self.run_out(ci, c, b.j, false));
                }
            }
            let Some(refs) = self.span_ref.get(ci) else {
                continue;
            };
            for (&(u, most), b) in refs.iter().zip(&new.spans) {
                if b.len < RUN_OUT_PASS * most && dot(u, b.u) < 0.0 {
                    return Some(self.run_out(ci, c, b.j, false));
                }
            }
        }
        None
    }

    /// Each span's reference for [`Solver::passed_through`] (rung S.2):
    /// its direction and length now where it is longer than its reference
    /// (or has none), else the reference kept.
    fn track_spans(&mut self) {
        let geo = &self.last.geo;
        self.span_ref.resize(geo.len(), Vec::new());
        for (refs, g) in self.span_ref.iter_mut().zip(geo) {
            if refs.len() != g.spans.len() {
                *refs = g.spans.iter().map(|sp| (sp.u, sp.len)).collect();
                continue;
            }
            for (r, sp) in refs.iter_mut().zip(&g.spans) {
                if sp.len >= r.1 {
                    *r = (sp.u, sp.len);
                }
            }
        }
    }

    /// The segment about to run out when a step has failed at the
    /// halving's floor (rung S.1, 1.3.0's item 3; attributed by the straight
    /// span since rung S.2, S.1's verifier's fault 1): one whose straight
    /// span, or whose rest length, shrinking at its rate over the last
    /// committed step, reaches zero within `RUN_OUT_STEPS` steps of `h`
    /// (the scene's step).  The soonest such, if any.  A tail end drawn up
    /// to its via fails so: its length and rest length go to zero together,
    /// the cord's stiffness `EA / L0` without bound, and Newton stops
    /// converging a few floor steps short (`docs/model.md` "Nodes").  Beside
    /// a wrap the segment's length and rest length hold half the wrap's arc
    /// and never near zero, so the span is what is read: a tail drawn onto
    /// its post fails a few steps before its span reaches zero.
    fn running_out(&self) -> Option<RunOut> {
        let md = &self.model;
        if self.seg_prev.len() != md.cables.len()
            || self.prev_spans.len() != md.cables.len()
            || self.h_last <= 0.0
        {
            return None;
        }
        let reach = RUN_OUT_STEPS * md.h;
        let mut best: Option<(f64, usize, usize)> = None;
        let mut near = |now: f64, before: f64, ci: usize, j: usize| {
            let rate = (now - before) / self.h_last;
            if rate < 0.0 && now + rate * reach <= 0.0 {
                let steps = now / (-rate * md.h);
                if best.is_none_or(|(b, _, _)| steps < b) {
                    best = Some((steps, ci, j));
                }
            }
        };
        for ci in 0..md.cables.len() {
            let (sg, l00) = (&self.last.segs[ci], &self.seg_prev[ci].1);
            for (j, (now, before)) in sg.l0.iter().zip(l00).enumerate() {
                near(*now, *before, ci, j);
            }
            for (now, before) in self.last.geo[ci].spans.iter().zip(&self.prev_spans[ci]) {
                if now.j == before.j {
                    near(now.len, before.len, ci, now.j);
                }
            }
        }
        best.map(|(_, ci, j)| self.run_out(ci, &md.cables[ci], j, true))
    }

    /// The run-out of cable `ci`'s segment `j` at the last committed step.
    fn run_out(&self, ci: usize, c: &Cable, j: usize, step_failed: bool) -> RunOut {
        // the node it ran out at: the one that is not an end, the later when neither is (a
        // closed cord's last segment's later node is node 0, rung AB.4; on an open cord
        // (j + 1) % n is j + 1)
        let later = (j + 1) % c.nodes.len();
        let node = if c.types[later] == "end" { j } else { later };
        let sg = &self.last.segs[ci];
        RunOut {
            t: self.t,
            cable: c.name.clone(),
            segment: j,
            node,
            node_type: c.types[node],
            body: self.model.bodies[c.nodes[node].body].name.clone(),
            span: self.last.geo[ci]
                .spans
                .iter()
                .find(|sp| sp.j == j)
                .map_or(0.0, |sp| sp.len),
            length: sg.ell[j],
            rest: sg.l0[j],
            step_failed,
        }
    }

    /// Steps of h to `t_end`, landing on it (`advance`; rung S.1, the
    /// clock as a count of steps: [`Solver::advance_until`]).
    ///
    /// # Errors
    ///
    /// A step fails ([`Solver::step`]); the state stays at the last good step.
    pub fn advance(&mut self, t_end: f64) -> Result<(), Error> {
        self.advance_until(t_end, &mut |_: &Solver| None)
            .map(|_| ())
    }

    /// [`Solver::advance`], calling `on_step(self)` after every committed
    /// step: a `Some(reason)` stops there, before `t_end`, and is returned
    /// (rung V.4: an interruption or a cap between two steps).  The steps
    /// are [`Solver::advance`]'s: the hook only reads.
    ///
    /// The clock is a count (rung S.1, 1.3.0's item 2): from the time `t0`
    /// it starts at, the interval to `t_end` is [`steps_to`]'s `n` steps,
    /// step `i`'s end at `t0 + i h` computed from the count and the last
    /// one's at `t_end` itself.  Before S.1 the time was a running sum of
    /// the steps and each step `min(h, t_end - t)`: after 70,100 steps of
    /// 1e-4 s the sum fell 7.01e-12 s short of the frame at 7.01 s, more
    /// than the loop's 1e-12 of it, and a remainder step of that length
    /// was taken, failed beside a seated stop and was halved to 2.74e-14 s
    /// (`docs/examples/9-counterweight`'s variant).  Now an interval that
    /// is a whole number of steps (to the clock's roundoff) is that many
    /// steps of h exactly; one that is not ends with the one shorter step
    /// its fraction gives.
    ///
    /// # Errors
    ///
    /// As [`Solver::advance`].
    #[expect(
        clippy::cast_precision_loss,
        reason = "a step index within one frame interval (at most --max-steps, far below 2^53): exact in f64"
    )]
    pub fn advance_until(
        &mut self,
        t_end: f64,
        on_step: &mut dyn FnMut(&Solver) -> Option<String>,
    ) -> Result<Option<String>, Error> {
        let t0 = self.t;
        let h = self.model.h;
        let Some((n, last)) = steps_to(t0, t_end, h) else {
            return Ok(None);
        };
        for i in 1..=n {
            let (hi, t1) = if i == n {
                (last, t_end)
            } else {
                (h, t0 + i as f64 * h)
            };
            let ln = self.counters.least_norm;
            self.step(hi, t1, 0)?;
            // the closed loops' singular watch (rung W.4): nothing for a model without a loop
            if !self.loop_watch.sets.is_empty() {
                let taken = self.counters.least_norm > ln;
                self.loop_watch
                    .step(&self.model, &self.last.joints, (self.t, n), taken);
            }
            if let Some(reason) = on_step(self) {
                return Ok(Some(reason));
            }
        }
        Ok(None)
    }

    /// The kinetic energy (J), `0.5 sum(m v v)`; with serial joints (rung
    /// M.4b) a chain's bodies' own, `0.5 sum(m |v_c|^2 + w . Iw w)`, in
    /// place of its coordinates' terms.
    #[must_use]
    pub fn kinetic(&self) -> f64 {
        self.kinetic_at(&self.last.joints)
    }

    /// [`Solver::kinetic`] with the bodies at `joints` (the lay's, before
    /// there is a last evaluation).
    fn kinetic_at(&self, joints: &Joints) -> f64 {
        let coupled = &self.model.coupled;
        let mut t: Vec<f64> = self
            .model
            .m
            .iter()
            .zip(&self.v)
            .enumerate()
            .map(|(i, (m, v))| if coupled[i] { 0.0 } else { m * v * v })
            .collect();
        if self.model.tree.has_chains() {
            for mo in self.momenta(joints, &self.v) {
                t.push(dot(mo.p, mo.v) + dot(mo.l, mo.w));
            }
        }
        0.5 * pairwise_sum(&t)
    }

    /// Each body's [`Momentum`] at `joints` and the rates v (rung M.4b):
    /// zero for a body in no chain.
    fn momenta(&self, joints: &Joints, v: &[f64]) -> Vec<Momentum> {
        let md = &self.model;
        let kin = md.tree.kin(joints);
        md.bodies
            .iter()
            .map(|b| {
                if !md.tree.in_chain(b.i) {
                    return Momentum::default();
                }
                let pose = &joints.poses[b.i];
                let c = pose.point(b.com);
                let vc = kin.velocity(b.i, c, v);
                let w = kin.omega(b.i, v);
                let iw = matmul(&matmul(&pose.r, &b.inertia), &transpose(&pose.r));
                Momentum {
                    v: vc,
                    w,
                    p: scale(b.mass, vc),
                    l: matvec(&iw, w),
                }
            })
            .collect()
    }

    /// A chain's inertial forces at the step's end and its mass matrix
    /// (rung M.4b, serial joints): for each coordinate i, Kane's sum over
    /// the bodies it moves of `Jc_i . (p1 - p0) / h + Jw_i . (L1 - L0) / h`,
    /// `Jc_i` the velocity of the body's centre of mass and `Jw_i` its
    /// angular velocity per unit rate of i at q1, `p` and `L` its linear
    /// and angular momenta at the step's end (q1, v1) and start (q0, v0).
    /// Backward Euler on the momenta: as h goes to 0 it is `Jc^T m a + Jw^T
    /// (Iw w' + w x Iw w)`, the generalized inertial force with its
    /// centripetal and gyroscopic parts, and for a body alone on a slide it
    /// is `m (v1 - v0) / h`.  The mass matrix `M_ik = sum m Jc_i . Jc_k + Jw_i
    /// . Iw Jw_k` at q1 is the rows' derivative in v1 over h, the
    /// Jacobians' own change with q left out: a quasi-Newton step on the
    /// exact residual, so a step reaches the same root, in as many Newton
    /// iterations as an exact Jacobian's to 1.3 % on the calibrations and
    /// the elbow example, and 42-46 % more on a fast large swing (2.83
    /// against 2.00 a step on a 1.6 rad two-link swing; M.4b's verifier,
    /// its report's 2.2).  Coordinates in no chain are left at zero (their
    /// rows are `m dv / h`).
    fn chain_inertia(&self, joints: &Joints, v1: &[f64], ctx: &Ctx) -> (Vec<f64>, Vec<f64>) {
        let md = &self.model;
        let nq = md.nq();
        let h = ctx.h;
        let kin = md.tree.kin(joints);
        let mom1 = self.momenta(joints, v1);
        let mut inertial = zeros(nq);
        let mut mass = zeros(nq * nq);
        let mut cols: Vec<(usize, V3, V3)> = Vec::new();
        for b in md.bodies.iter().filter(|b| md.tree.in_chain(b.i)) {
            let pose = &joints.poses[b.i];
            let c = pose.point(b.com);
            let (m1, m0) = (&mom1[b.i], &ctx.mom0[b.i]);
            let dp = scale(1.0 / h, sub(m1.p, m0.p));
            let dl = scale(1.0 / h, sub(m1.l, m0.l));
            let iw = matmul(&matmul(&pose.r, &b.inertia), &transpose(&pose.r));
            cols.clear();
            for &a in md.tree.chain(b.i) {
                // a joint of more than one coordinate pushes each of its columns, in its
                // coordinates' order, where a body of one pushes its one (rung AC.4; AC.0-derive
                // section 6, item 3: the sums' order for every chain of before is unchanged)
                let fa = &md.bodies[a].frame;
                if fa.joint.n() > 1 {
                    for k in 0..fa.joint.n() {
                        cols.push((
                            fa.coords.start + k,
                            kin.coord_col(a, k, c),
                            kin.coord_spin(a, k),
                        ));
                    }
                    continue;
                }
                if let Some(i) = md.bodies[a].dof() {
                    cols.push((i, kin.col(a, c), kin.spin(a)));
                }
            }
            for &(i, ci, si) in &cols {
                inertial[i] += dot(ci, dp) + dot(si, dl);
                for &(k, ck, sk) in &cols {
                    mass[i * nq + k] += b.mass * dot(ci, ck) + dot(si, matvec(&iw, sk));
                }
            }
        }
        (inertial, mass)
    }

    /// The energy accounts so far, `ENERGY_KEYS`' order: in (drives,
    /// gravity, loads), dissipated at the nodes, in the damping, at the
    /// slides; kinetic, elastic, their start; and the balance in -
    /// (kinetic + elastic - start) - dissipated.
    #[must_use]
    pub fn energy(&self) -> [f64; 8] {
        let (k, u) = (self.kinetic(), self.last.u);
        let diss = self.e_node + self.e_damp + self.e_slide;
        [
            self.e_in,
            self.e_node,
            self.e_damp,
            self.e_slide,
            k,
            u,
            self.e0,
            self.e_in - (k + u - self.e0) - diss,
        ]
    }

    /// Each body's motor torque for the trajectory (`state()`'s
    /// `motor_torque`): a hinge's drive force (a motor's torque, or the
    /// torque prescribing it), a screw's on its turn (its drive force on
    /// the travel over its turn per metre; rung X.3), 0 on slides and fixed
    /// bodies.
    /// trajectory.npz itself is written from rung R.5 on.
    #[must_use]
    pub fn motor_torque(&self) -> Vec<f64> {
        let md = &self.model;
        md.bodies
            .iter()
            .map(|b| match b.dof() {
                // a screw's drive force is on its travel, k tau: its torque is that over k (rung
                // X.3)
                Some(i) if b.turn().is_some() => {
                    self.drive_force.as_ref().map_or(0.0, |d| d[i]) / b.turn().unwrap_or(1.0)
                }
                // a joint of more than one coordinate: no motor, and its drives' forces are its
                // coordinates' columns of `drive` (rung AC.4, the owner's ruling 5 (a))
                Some(_) if b.frame.joint.n() > 1 => 0.0,
                Some(i) if !b.is_slide() => self.drive_force.as_ref().map_or(0.0, |d| d[i]),
                _ => 0.0,
            })
            .collect()
    }

    /// Each body's motor's own torque (N m) at the last step: the torque
    /// on its line, `stall u - stall / w0 v` held to its `torque_limit`, 0
    /// for a body with no motor and at the first frame.  It is
    /// [`Solver::motor_torque`] wherever the joint is free; while a no-back
    /// holds the joint (the duty 0) that reads the hold's reaction and this
    /// the motor's own, 0 at rest (rung S.4, S.3's verifier's fault 1).
    #[must_use]
    pub fn motor_applied(&self) -> Vec<f64> {
        let md = &self.model;
        md.bodies
            .iter()
            .map(|b| match b.dof() {
                Some(i) if md.motor[i].is_some() => self.motor_own[i] / b.turn().unwrap_or(1.0),
                _ => 0.0,
            })
            .collect()
    }

    /// Each body's motor current (A) for the trajectory and the
    /// `motor_current` monitor (rung S.3, 1.3.0's item 6): a motor's
    /// with a current line ([`crate::model::Motor::current`]) at its own
    /// torque ([`Solver::motor_applied`], never a no-back's hold: rung S.4)
    /// and its duty table's value now; NaN for every other body (no motor,
    /// or a motor that declares no current line), as every run before S.3
    /// wrote it.  At the first frame the torque reads 0 (the laid state is
    /// unsolved), so the current is the no-load current while the duty is
    /// not 0; while a no-back holds the joint the duty is 0 and the motor's
    /// own torque 0, so the current is 0.
    #[must_use]
    pub fn motor_current(&self) -> Vec<f64> {
        let md = &self.model;
        let tau = self.motor_applied();
        md.bodies
            .iter()
            .map(|b| {
                b.dof()
                    .and_then(|i| md.motor[i].as_ref())
                    .and_then(|m| m.current(tau[b.i], m.duty(self.t)))
                    .unwrap_or(f64::NAN)
            })
            .collect()
    }

    /// This instant's tendon arrays (`tstate`).
    #[must_use]
    pub fn tstate(&self) -> TState {
        let ev = &self.last;
        let cat = |f: &dyn Fn(&Seg) -> &Vec<f64>| {
            ev.segs
                .iter()
                .flat_map(|s| f(s).iter().copied())
                .collect::<Vec<f64>>()
        };
        TState {
            t: self.t,
            q: self.q.clone(),
            v: self.v.clone(),
            // the material coordinate at each node (rung AF.5: a slipping belt's wrap adds its
            // rezones' offset, so the column moves by the belt's own motion), and the slide,
            // how far the cord has slid over the node, s less its lay (the offset not in it)
            s: self
                .s
                .iter()
                .zip(&self.s_off)
                .map(|(&s, &o)| with_off(s, o))
                .collect(),
            slide: self.s.iter().zip(&self.s_lay).map(|(a, b)| a - b).collect(),
            tension: cat(&|s| &s.p),
            length: cat(&|s| &s.ell),
            rest: cat(&|s| &s.l0),
            theta: ev
                .geo
                .iter()
                .flat_map(|g| g.theta.iter().copied())
                .collect(),
            wound: ev
                .geo
                .iter()
                .flat_map(|g| g.drums.iter().map(|d| d.wound))
                .collect(),
            drive: self
                .drive_force
                .clone()
                .unwrap_or_else(|| zeros(self.model.nq())),
            stop_force: self.lam.clone(),
            stop_gap: ev.g.clone(),
            friction: self.ff.clone(),
            energy: self.energy().to_vec(),
            spring_force: ev.springs.iter().map(|x| x.p).collect(),
            spring_length: ev.springs.iter().map(|x| x.len).collect(),
        }
    }
}

/// The laws in the step (rung Z.3, 1.16.0; goal-v1.16.0's item 1, Z.0's
/// derivation sections 3 and 3.2): each law two rows of the stop's form in
/// the last block of x, its even piece's line's and its odd's
/// ([`crate::law`]'s module doc).
impl Solver {
    /// Each law at the coordinates `q` ([`crate::law::Law::at`]).
    fn laws_at(&self, q: &[f64]) -> Vec<crate::law::LawAt> {
        self.model
            .laws
            .iter()
            .map(|l| l.at(q[l.a], q[l.b]))
            .collect()
    }

    /// Each law row's Jacobian over its two coordinates, (`dg/dq_a`,
    /// `dg/dq_b`) = (`-s f'_j`, s), a law's even row then its odd; (0, 0)
    /// for a row without a line, which has no force.  The force on the
    /// coordinates is `J^T l` (Z.0 section 3: `s l` on b, `-s f' l` on a).
    fn law_jacobians(&self, at: &[crate::law::LawAt]) -> Vec<(f64, f64)> {
        self.model
            .laws
            .iter()
            .zip(at)
            .flat_map(|(l, x)| {
                (0..2).map(move |j| x.rows[j].map_or((0.0, 0.0), |r| (-l.s * r.fp, l.s)))
            })
            .collect()
    }

    /// The law block's columns of coordinate i's momentum row (rung Z.3):
    /// the row holds -Q, so each law row's column is `-J_i`; and (rung Z.4)
    /// each law's friction force's, `-J_t[i]`, after every law's pair.
    fn law_cols(
        &self,
        i: usize,
        (jw, slip): (&[(f64, f64)], &[Option<crate::law::Slip>]),
        cols: &mut [f64],
    ) {
        let nlaw = self.model.laws.len();
        for (k, l) in self.model.laws.iter().enumerate() {
            for j in 0..2 {
                let (ja, jb) = jw[2 * k + j];
                if i == l.a {
                    cols[2 * k + j] -= ja;
                }
                if i == l.b {
                    cols[2 * k + j] -= jb;
                }
            }
            if let Some(Some(sl)) = slip.get(k) {
                if i == l.a {
                    cols[2 * nlaw + k] -= sl.j[0];
                }
                if i == l.b {
                    cols[2 * nlaw + k] -= sl.j[1];
                }
            }
        }
    }

    /// The row each law's contact is on (rung Z.4, attempt 3): `Some(j)`
    /// where row j alone is engaged, by the test [`Solver::law_rows`] makes
    /// (`g - g_ref < gam l`, with `gam`; a committed state, without one, by
    /// its multiplier `l > 0`), else None.
    ///
    /// Why: the friction's slip direction is the profile's tangent at the
    /// contact, `t = f' e - u`, and the contact is on the engaged row's
    /// line, not on whichever piece holds `q_a`.  A pawl seated in a valley
    /// on its face alone (the face's row engaged, the back's open) sits on
    /// the knot, and an iterate 1e-10 rad either side of it read the back's
    /// slope (0.386) or the face's (-40): the friction's columns jumped
    /// between iterates (the stick row's (0.461, 0.400) to (0.0089,
    /// -0.799)) while the normal stayed on the face, and Newton went round
    /// three iterates at every h down to the halvings' floor (`ratchet_hold`
    /// with mu 0.1 at 7 N, t = 0.1584 s; attempt 3's sweep, 5 of 186 runs).
    ///
    /// Both engaged (a convex knot), None, but in the regularized step
    /// (rung AI.2, `soft`): there the row the step enters, or on a knot
    /// it starts on the row carrying the larger contact force
    /// ([`Solver::knot_on`]), so the friction the step keeps on at
    /// the knot ([`Solver::law_rows`]) slips along it (#19's jam: the
    /// face's, whose friction holds the pawl, not the crest's flat).
    /// Each stop's, contact's and loop row's own gam at the step h (rung AI.6, `gam_row`), in
    /// the model's order: (stops, contacts, loop rows).  Each row's `J` is read at the step's
    /// start (the last committed evaluation's, as `g_ref` is), so a row's gam is one number over
    /// the step's Newton and the row's Jacobian, `h J / gam`, is its exact derivative; `ev`'s,
    /// at `q1`, where the start has none of that row (a test's hand-made state).  A stop's and
    /// a contact's `J` and a loop's turn with the pose, so read at `q1` their gam would move
    /// with the iterate and the row's residual by `phi dgam / gam^2`, which its columns leave
    /// out (`a_pins_and_a_slots_jacobian_blocks_are_their_rows_central_difference`: 7e-5 of
    /// the slot's row at the test's rates).
    fn geometric_gams(&self, ev: &Eval, h: f64, free: &[usize]) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
        let md = &self.model;
        let nq = md.nq();
        let mt = self.train_masses(free);
        let groups = coord_groups(&self.model);
        let jg = if self.last.jg.len() == ev.jg.len() {
            &self.last.jg
        } else {
            &ev.jg
        };
        let stops = (0..md.stops.len())
            .map(|i| gam_row((&mt, &groups), h, free, |q| jg[i * nq + q]))
            .collect();
        let contacts = ev
            .ck
            .iter()
            .enumerate()
            .map(|(k, c)| {
                let j = self
                    .last
                    .ck
                    .get(k)
                    .filter(|c0| c0.j.len() == c.j.len())
                    .map_or(&c.j, |c0| &c0.j);
                gam_row((&mt, &groups), h, free, |q| j[q])
            })
            .collect();
        let loops = if md.loops.is_empty() {
            Vec::new()
        } else {
            let jp = crate::loops::rows(&md.loops, &md.tree, &self.last.joints, nq).1;
            (0..jp.len() / nq.max(1))
                .map(|k| gam_row((&mt, &groups), h, free, |q| jp[k * nq + q]))
                .collect()
        };
        (stops, contacts, loops)
    }

    /// Each coordinate's train mass over the free coordinates `free` (rung AI.6, what
    /// `gam_row` reads): its own generalized mass, and where a mesh without backlash ties it to
    /// others (a coupling at backlash 0, `q_b = rho q_a + lay` at every step: the two one
    /// coordinate), the train's inertia reflected onto it, `sum_k m_k (dq_k / dq_i)^2` over
    /// the free coordinates the meshes reach from it.  A row on the sash of
    /// `coupling_catch_loss`'s train moves the wheel its idler turns too.  The model's masses
    /// as they are where no coupling is without backlash (every golden and smoke scene).
    fn train_masses(&self, free: &[usize]) -> std::borrow::Cow<'_, [f64]> {
        let md = &self.model;
        let ties: Vec<&crate::model::Coupling> =
            md.couplings.iter().filter(|c| c.beta <= 0.0).collect();
        if ties.is_empty() {
            return std::borrow::Cow::Borrowed(&md.m);
        }
        let mut out = md.m.clone();
        for &i in free {
            // each coordinate the meshes reach from i, and its rate per unit of i's
            let mut reach: Vec<(usize, f64)> = vec![(i, 1.0)];
            let mut next = 0;
            while next < reach.len() {
                let (q, r) = reach[next];
                next += 1;
                for c in &ties {
                    let to = if c.a == q {
                        Some((c.b, r * c.rho))
                    } else if c.b == q && c.rho != 0.0 {
                        Some((c.a, r / c.rho))
                    } else {
                        None
                    };
                    if let Some((k, rk)) = to
                        && !reach.iter().any(|&(x, _)| x == k)
                    {
                        reach.push((k, rk));
                    }
                }
            }
            out[i] = reach
                .iter()
                .filter(|(k, _)| free.contains(k))
                .map(|&(k, r)| md.m[k] * r * r)
                .sum();
        }
        std::borrow::Cow::Owned(out)
    }

    /// Each law's rows' compliance at the step h over the free coordinates `free` (rung AI.6,
    /// `gam_law`), in the model's order.
    fn law_gams(&self, h: f64, free: &[usize]) -> Vec<f64> {
        let mt = self.train_masses(free);
        let groups = coord_groups(&self.model);
        self.model
            .laws
            .iter()
            .map(|l| gam_law((&mt, &groups), h, free, l))
            .collect()
    }

    /// Law k's rows' compliance at the step h (rung AI.6, 1.24.0's item 8; GitHub #13's
    /// reach): `h^2` over its follower's mass (b's, or a's where the step gives b), or for a
    /// law with friction over the heavier of its two coordinates' masses (rung AM.3: `gam_law`)
    /// as the last committed step left the coordinates free (kg or kg m^2), as its rows read
    /// it; `h^2 / max(m)`
    /// for a law both of whose coordinates are given.  What the monitor's `law_open` reach
    /// ([`law_reach`]) is read with.
    #[must_use]
    pub fn law_gam(&self, k: usize, h: f64) -> f64 {
        self.model.laws.get(k).map_or_else(
            || gam_of(&self.model.m, h),
            |l| {
                gam_law(
                    (&self.train_masses(&self.free), &coord_groups(&self.model)),
                    h,
                    &self.free,
                    l,
                )
            },
        )
    }

    /// Contact k's normal row's compliance at the step h (rung AM.13, as [`Solver::law_gam`]
    /// is a law's): `h^2` over the mass of the coordinate its gap moves most (`gam_row` on the
    /// contact's normal Jacobian at the last committed step), among those that step left free,
    /// as its row reads it; `h^2 / max(m)` where the contact moves none or there is no such
    /// contact.  What [`Solver::contact_zero`] is read with.
    #[must_use]
    pub fn contact_gam(&self, k: usize, h: f64) -> f64 {
        self.last.ck.get(k).map_or_else(
            || gam_of(&self.model.m, h),
            |c| {
                gam_row(
                    (&self.train_masses(&self.free), &coord_groups(&self.model)),
                    h,
                    &self.free,
                    |q| c.j.get(q).copied().unwrap_or(0.0),
                )
            },
        )
    }

    /// Contact k's zero (N; rung AM.13, GitHub #42, triage 0048): the normal force above which
    /// `contact_close` judges it closed, the force the step's rate resolution puts through the
    /// touch, `law_reach(newton_tol, gam) / gam = GAP_HOLD / gam + newton_tol`, `gam` its row's
    /// compliance at the scene's step ([`Solver::contact_gam`]).
    ///
    /// Why: an engaged contact's row is `(g - g_ref) / gam` in N, accepted under `newton_tol`,
    /// and its seated reference is anywhere within `GAP_HOLD` of zero, so the step resolves the
    /// row's gap only to its reach, [`law_reach`] (`GAP_HOLD + newton_tol gam`, the laws'), its
    /// rate to that over h, and the force that rate puts through the touch's mass in one step,
    /// `m (reach / h) / h = reach / gam`, is a force the step cannot tell from no load.  Until
    /// 1.26.0 the zero was the open row's alone, [`contact_force_tol`] (`newton_tol /
    /// CONTACT_OPEN_SCALE`, rung AF.2), which an engaged row's solved force passes on the step's
    /// noise: #42's gripper pad, touching a 2.86 g block with no load, read 3.95e-8 N for one
    /// step (its pinion settling on its motor's no-load speed, its rate's residual passed
    /// through the rack onto the block) and wrote a close and an open over the 1e-8 N zero,
    /// against "a pair touching with no load carries nothing".  The zero is never under the
    /// open row's (`newton_tol` is its second term, and the open branch's scale is one), so a
    /// contact on its open branch, whose force is zero to that, is judged as before.  At the
    /// scene's step, not a halved one: a frame is judged by the run's resolution, and a halved
    /// step's `h^2` would raise the zero fourfold a halving.  The bound it sets: a contact
    /// whose steady load is under `GAP_HOLD m / h^2` reads open, so a body resting by its
    /// weight alone reads open at a step under `sqrt(GAP_HOLD / g)`.
    #[must_use]
    pub fn contact_zero(&self, k: usize) -> f64 {
        self.zero_at(self.contact_gam(k, self.model.h))
    }

    /// Every contact's zero ([`Solver::contact_zero`]), in the model's order: the same numbers,
    /// the train's masses and the coordinates' groups read once for all of them (1.27.0's
    /// close: the monitor's frame read them once a contact, 0.5 % of the contacts family's
    /// instructions at 672 pins, a quarter of the stress test's size).
    #[must_use]
    pub fn contact_zeros(&self) -> Vec<f64> {
        let h = self.model.h;
        let (mt, groups) = (self.train_masses(&self.free), coord_groups(&self.model));
        (0..self.model.contacts.len())
            .map(|k| {
                self.zero_at(self.last.ck.get(k).map_or_else(
                    || gam_of(&self.model.m, h),
                    |c| {
                        gam_row((&mt, &groups), h, &self.free, |q| {
                            c.j.get(q).copied().unwrap_or(0.0)
                        })
                    },
                ))
            })
            .collect()
    }

    /// A contact's zero at its row's compliance `gam` ([`Solver::contact_zero`]).
    fn zero_at(&self, gam: f64) -> f64 {
        let tol = self.model.newton_tol;
        if gam > 0.0 && gam.is_finite() {
            law_reach(tol, gam) / gam
        } else {
            contact_force_tol(tol)
        }
    }

    /// Coupling k's row's compliance at the step h (rung AI.6): `h^2` over the mass of the
    /// coordinate its row moves most (`gam_row`: the one of larger |J|, its mass over J^2, the
    /// larger mass on a tie) among those the last committed step left free, as its row reads
    /// it; what the
    /// band's edge tolerance (`involve_tendon::run::coupling_edge_tol`) is read with.
    #[must_use]
    pub fn coupling_gam(&self, k: usize, h: f64) -> f64 {
        self.model.couplings.get(k).map_or_else(
            || gam_of(&self.model.m, h),
            |c| {
                gam_coupling(
                    (&self.train_masses(&self.free), &coord_groups(&self.model)),
                    h,
                    &self.free,
                    c,
                )
            },
        )
    }

    fn law_contact_rows(
        &self,
        joints: &Joints,
        at: &[crate::law::LawAt],
        q: &[f64],
        ll: &[f64],
        gam: Option<&[f64]>,
    ) -> Vec<Option<usize>> {
        self.model
            .laws
            .iter()
            .zip(at)
            .enumerate()
            .map(|(k, (l, a))| {
                let engaged = |j: usize| {
                    let lam = ll.get(2 * k + j).copied().unwrap_or(0.0);
                    a.row(j, l.s, q[l.b]).is_some_and(|(g, _)| match gam {
                        Some(gam) => g - self.law_gref(k, j) < gam[k] * lam,
                        None => lam > 0.0,
                    })
                };
                match (engaged(0), engaged(1)) {
                    (true, false) => Some(0),
                    (false, true) => Some(1),
                    (true, true) if self.soft.is_some() => {
                        Some(self.knot_on(k, (joints, a), q, ll, gam.map(|g| g[k])))
                    }
                    _ => None,
                }
            })
            .collect()
    }

    /// The row law k's friction rides at a convex knot in the regularized step (rung AI.2),
    /// both rows engaged: the row the step enters, where one row was open at the step's start
    /// and the other was not (its line, extended to the start's `q_a`, more than `GAP_HOLD`
    /// from b's start); else, a knot the step starts on, the row carrying the larger contact
    /// force, `kappa_j` times its
    /// margin `gam l_j - (g_j - g_ref)` (the semi-smooth row's own `min(g - g_ref, gam l)`
    /// read as how far past its switch it stands; the multiplier itself where no `gam` is
    /// given, the step start's, a committed step's gaps at their `g_ref`).  `kappa_j =
    /// |f'_j e - u| / |e x u|`, the contact's normal force per unit of row j's multiplier
    /// ([`crate::law::slip`]); the two rows share its denominator, so their numerators are
    /// compared.  This is the corner contact of the other engines (Bullet's and ODE's: each
    /// line's friction bounded by its own normal force) with one friction unknown, put on
    /// the line that carries the contact.
    ///
    /// Why both parts (attempt 3, traced on GitHub #19's jam): the larger multiplier alone
    /// (attempt 2's rule) put the friction on the flat's line at the step's first iterate,
    /// its multipliers the step before's (the seated flat's 0.0024 against the face's 0), and
    /// Newton went to a pawl rising against a pulling flat (multipliers about -2.5 and +2.5)
    /// and cycled there: the jam stopped at 1, 2, 3, 3.5, 4.1 and 6 N.  The margin's gap
    /// term picks the face the wheel has gone into (1.35e-4 rad past its line at 2 N against
    /// `gam l` about 1e-7).  With mu 0.2 to 0.8 the solved knot's flat multiplier passes the
    /// face's (2.99 against 2.62 at mu 0.2), while the face's kappa is 10.76 times the flat's,
    /// so the contact is the face's: `kappa` weighs it.
    ///
    /// Why the entered row first (attempt 4, traced on the same jam with the face's mu 1.5,
    /// which attempt 3's verifier found stopping from mu 1.1 to 2): there the face's friction
    /// pulls the pawl down so hard (`mu kappa |J_t[b]|` = mu x 10.71) that the flat's push
    /// balancing it carries the larger contact force at the solved knot (kappa l: 100 x 40
    /// against the face's 1076 x 2.66), so the force rule put the friction on the flat's line
    /// at the solution and on the face's one iterate short of it.  Newton's full step, to the
    /// knot, was refused every iterate (its friction row's residual 1718 on the flat's line),
    /// the backtracking halved the face's gap each iterate and the step stalled.  The row the
    /// step enters does not change along Newton's path: it is read from the step's start.
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's symbols (Z.0-derive section 4): k the law, a its table's place, q, e, u, p, l"
    )]
    fn knot_on(
        &self,
        k: usize,
        (joints, a): (&Joints, &crate::law::LawAt),
        q: &[f64],
        ll: &[f64],
        gam: Option<f64>,
    ) -> usize {
        let md = &self.model;
        let l = &md.laws[k];
        // |t_j| = |f'_j e - u|, kappa_j's numerator (its denominator |e x u| the two rows')
        let tn = |j: usize| -> f64 {
            let (Some(point), Some(line)) = (l.point, a.rows[j]) else {
                return 1.0;
            };
            let kin = md.tree.has_chains().then(|| md.tree.kin(joints));
            let (ba, bb) = l.bodies;
            let p = joints.poses[bb].point(point);
            let (e, u) = (
                self.law_col(kin.as_ref(), bb, l.b, p),
                self.law_col(kin.as_ref(), ba, l.a, p),
            );
            norm(sub(scale(line.fp, e), u))
        };
        // the row the step enters: open at the step's start (its line, extended to the start's
        // q_a, past GAP_HOLD from b's start) where the other was not
        let open = |j: usize| {
            a.rows[j].is_some_and(|line| {
                let at0 = line.f + line.fp * (self.q[l.a] - q[l.a]);
                l.s * (self.q[l.b] - at0) > GAP_HOLD
            })
        };
        match (open(0), open(1)) {
            (true, false) => return 0,
            (false, true) => return 1,
            _ => {}
        }
        let force = |j: usize| {
            let lam = ll.get(2 * k + j).copied().unwrap_or(0.0);
            let margin = match (gam, a.row(j, l.s, q[l.b])) {
                (Some(gam), Some((g, _))) => gam * lam - (g - self.law_gref(k, j)),
                _ => lam,
            };
            tn(j) * margin
        };
        usize::from(force(1) > force(0))
    }

    /// Each law's friction geometry at `joints` ([`crate::law::Slip`], rung
    /// Z.4), from the line its contact is on (`on`, [`Solver::law_contact_rows`]:
    /// the engaged row's; else the table at `at`, the piece holding `q_a`):
    /// its f' and f''.  None for a law without friction.  b's point in the world, e
    /// and u its two bodies' columns of their coordinates there (a chained
    /// body's through its chain, the column of the law's own coordinate),
    /// and their turn along b's motion, each column's linear part applied to
    /// e (`col(p + e) - col(p)`: a hinge's `w x e`, a slide's 0).
    fn law_slips(
        &self,
        joints: &Joints,
        at: &[crate::law::LawAt],
        on: &[Option<usize>],
    ) -> Vec<Option<crate::law::Slip>> {
        let md = &self.model;
        let rough = md.laws.iter().any(|l| l.mu > 0.0 && l.point.is_some());
        let kin = (rough && md.tree.has_chains()).then(|| md.tree.kin(joints));
        let col = |body: usize, coord: usize, x: V3| self.law_col(kin.as_ref(), body, coord, x);
        md.laws
            .iter()
            .zip(at)
            .zip(on)
            .map(|((l, a), on)| {
                let point = l.point.filter(|_| l.mu > 0.0)?;
                let line = on.and_then(|j| a.rows[j]).unwrap_or(a.at);
                let (ba, bb) = l.bodies;
                let p = joints.poses[bb].point(point);
                let (e, u) = (col(bb, l.b, p), col(ba, l.a, p));
                let pe = add(p, e);
                let (de, du) = (sub(col(bb, l.b, pe), e), sub(col(ba, l.a, pe), u));
                Some(crate::law::slip((line.fp, line.fpp), (e, u), (de, du)))
            })
            .collect()
    }

    /// Coordinate `coord`'s column at the world point `x` of `body` (a chained body's
    /// through its chain, `kin`; else its frame's), as [`Solver::law_slips`] reads e and u.
    fn law_col(
        &self,
        kin: Option<&involve_geom::chain::Kin<'_>>,
        body: usize,
        coord: usize,
        x: V3,
    ) -> V3 {
        let md = &self.model;
        match kin {
            Some(k) if md.tree.in_chain(body) => {
                let mut out = [0.0; 3];
                k.each_col(body, x, &mut |i, c| {
                    if i == coord {
                        out = c;
                    }
                });
                out
            }
            _ => md.bodies[body].frame.jac_col(x),
        }
    }

    /// Law k's row j's `g_ref`: its gap at the last committed step where
    /// that is within `GAP_HOLD`, else 0 (the stop's, a seated law holding
    /// its roundoff gap); and (rung AM.3b) its gap there whatever its size
    /// where the row was in a cycle at that step (`Eval::law_cycle`).
    ///
    /// Why the cycle's hold (rung AM.3b, GitHub #33's wringer): a law row
    /// whose rate the other active rows and the stuck rows also fix (the
    /// top roller's gear, its rate held as well by the roller's stuck
    /// tangent on the cloth, the cloth's by the bottom roller's, the bottom
    /// roller's by its coupling) cannot move its gap but through one of
    /// them: a reference snapped to 0 once the gap drifted past `GAP_HOLD`
    /// asked the cycle for a rate it refuses, the determined row in it
    /// read that rate as a slip and took its whole bound (the load flipped
    /// between the rollers and the law chattered at `newton_tol` 1e-8), or
    /// the step stalled at its halvings' floor, the residual growing as
    /// 1/h^2.  Its drift is the stuck rows' (Newton's acceptance of their
    /// rates), so the stuck rows keep it.
    ///
    /// And (rung AM.4, GitHub #38's lock) a loaded row's gap past `GAP_HOLD`
    /// in a hold outside such a cycle (`seat::Seat`): brought back toward the
    /// band by at most the step's reach on the row ([`seated_gref`]), never
    /// snapped.
    fn law_gref(&self, k: usize, j: usize) -> f64 {
        let l = &self.model.laws[k];
        let held = self.last.law_cycle.get(2 * k + j).copied().unwrap_or(false);
        self.last
            .law
            .get(k)
            .and_then(|x| x.row(j, l.s, self.q[l.b]))
            .map_or(0.0, |(g, _)| {
                if held {
                    return g;
                }
                match self.seat.laws.get(2 * k + j) {
                    Some(&r) if r.is_finite() => seated_gref(g, true, r),
                    _ => seated_gref(g, false, 0.0),
                }
            })
    }

    /// The laws' rows of the step's system (rung Z.3; Z.0 section 3), two a
    /// law from row `wb` on, each the stop's in N (or N m): `min(g - g_ref,
    /// gam l) = 0`, engaged `r = (g - g_ref) / gam` with columns `h J /
    /// gam` on the free rates (`q1 = q0 + h v1`; a given coordinate has
    /// none), else `r = l`; a row without a line is `r = l`.  The rescue's
    /// active set gets each law's two engaged flags and the global index of
    /// the piece holding `q_a` (eight bytes), so a step that carries `q_a`
    /// across a knot is bisected to it ([`Solver::rescue_search`]), as a
    /// cord's slack corner is.
    fn law_rows(
        &self,
        ev: &Eval,
        ctx: &Ctx,
        (wb, jw): (usize, &[(f64, f64)]),
        (r, jm): (&mut [f64], &mut [f64]),
        mut sig: Option<&mut Vec<u8>>,
    ) {
        let n = r.len();
        let h = ctx.h;
        // each law's own gam (rung AI.6), over the coordinates the step leaves free
        let gams = self.law_gams(h, &ctx.free);
        let nlaw = self.model.laws.len();
        // the friction rows' k along the step start's slip (rung Z.4): none without friction
        let start = if ev.slip.iter().any(Option::is_some) {
            let on =
                self.law_contact_rows(&self.last.joints, &self.last.law, &self.q, &self.ll, None);
            self.law_slips(&self.last.joints, &self.last.law, &on)
        } else {
            Vec::new()
        };
        for (k, l) in self.model.laws.iter().enumerate() {
            let at = &ev.law[k];
            let gam = gams[k];
            let mut code = 0u8;
            for j in 0..2 {
                let row = wb + 2 * k + j;
                let lam = ev.ll[2 * k + j];
                let engaged = at
                    .row(j, l.s, ev.q1[l.b])
                    .map(|(g, _)| (g, g - self.law_gref(k, j) < gam * lam));
                if let Some((g, true)) = engaged {
                    code |= 1 << j;
                    r[row] = (g - self.law_gref(k, j)) / gam;
                    let (ja, jb) = jw[2 * k + j];
                    for (a_, &fi) in ctx.free.iter().enumerate() {
                        if fi == l.a {
                            jm[row * n + a_] += h * ja / gam;
                        }
                        if fi == l.b {
                            jm[row * n + a_] += h * jb / gam;
                        }
                    }
                } else {
                    r[row] = lam;
                    jm[row * n + row] = 1.0;
                }
            }
            if let Some(sig) = sig.as_deref_mut() {
                sig.push(code);
                sig.extend_from_slice(&at.at.piece.to_le_bytes());
            }
            let row = wb + 2 * nlaw + k;
            // seated in a valley (both rows engaged: rung Z.4, attempt 2) the two lines lock both
            // coordinates, so a friction row on them is a third constraint on two (ratchet_hold's
            // pawl with mu: a least-norm direction each step and the hold pawl let go): open there,
            // the two normals carrying the contact's whole force.  Not in the regularized step
            // (rung AI.2, `soft`): its friction row has 1 on f, a function of the rate and not a
            // third constraint, so it stays on, along the row the step enters or, on a knot it starts
            // on, the one carrying the larger contact force (`on`, `Solver::knot_on`), and
            // bounded by that row's alone.  GitHub #19's jam: the
            // wheel reaching the crest with both rows engaged and the friction off, Newton held
            // the pawl up by a pull on the flat's row (multipliers -0.809 and +0.811) and cycled;
            // the face's friction holds it (mu kappa |J_t[b]| = 0.15 x 1076.085 x 0.0099567 =
            // 1.607 > 1),
            // and with the bound mu kappa (l_0 + l_1) the flat's push counted in the face's bound
            // and the pawl's balance had no answer (l_0 = 0.61 l_1 with the face's alone)
            let one = code == 1 || code == 2 || (code == 3 && self.soft.is_some());
            let on = (code == 3 && self.soft.is_some())
                .then(|| self.knot_on(k, (&ev.joints, at), &ev.q1, &ev.ll, Some(gam)));
            let branch = self.law_friction_row(ev, ctx, (k, one, row, &start), on, (r, jm));
            if let (Some(sig), Some(b)) = (sig.as_deref_mut(), branch) {
                sig.push(b);
            }
        }
    }

    /// Law k's friction row (rung Z.4; Z.0's section 4.3), row `row` of the
    /// step's system, its unknown the friction force f (N along the slip's
    /// tangent on b), the contacts' box (rung Y.4, Alart and Curnier's
    /// `f = clip(f - k v_t, -B, B)`) on the law's one slip direction:
    ///
    /// - **the bound `B = mu kappa (l_0 + l_1)`** (Z.0's M2): mu times the
    ///   contact's normal force, `kappa` times the law's multiplier, not mu
    ///   times the multiplier (`law_wedge` reads the difference);
    /// - **open** (`r = f`): no normal row engaged at the iterate, or `B <=
    ///   0`, or a law without friction (its f held at 0, so its other rows
    ///   solve as before it had one); **null** (`r = f`): neither
    ///   coordinate free;
    /// - **stick**, `|f - k v_t| <= B`: `r = k v_t`, `v_t = J_t . v1`, `k =
    ///   m_eff / h` along the step start's `J_t` (a constant of the step:
    ///   any positive k gives the same box), columns `k (J_t + h (dJ_t/dq)
    ///   . v1)` on the free rates: the slip's turn with q is in (the
    ///   contacts' leave it out; the law's two coordinates give it in closed
    ///   form, [`crate::law::slip`]);
    /// - **slip**: `r = f - sgn B`, 1 on f, `-sgn mu kappa` on each normal
    ///   multiplier and `-sgn mu (l_0 + l_1) h dkappa/dq` on the free rates
    ///   (E.1's lesson, Z.0 4.3: the bound's q column, through f'' and the
    ///   point's turn).
    ///
    /// In the regularized step (rung AI.2) at a convex knot, both rows
    /// engaged, `on` names the row the friction is on ([`Solver::knot_on`]:
    /// the row the step enters, else the larger contact force), and the bound is that row's
    /// alone, `mu kappa l_on`; None elsewhere, where the open row's
    /// multiplier is 0 at a solution and the sum is the box's.
    ///
    /// The row's branch for the rescue's active set (as a contact's: 3
    /// open or null, 0 stick, 1 and 2 the two slips), None for a law
    /// without friction, which adds nothing to it.
    #[expect(
        clippy::many_single_char_names,
        reason = "the symbols of the derivation it implements (Z.0 section 4.3: r, f, k, h, n)"
    )]
    fn law_friction_row(
        &self,
        ev: &Eval,
        ctx: &Ctx,
        (k, engaged, row, start): (usize, bool, usize, &[Option<crate::law::Slip>]),
        on: Option<usize>,
        (r, jm): (&mut [f64], &mut [f64]),
    ) -> Option<u8> {
        let n = r.len();
        let l = &self.model.laws[k];
        let f = ev.lf[k];
        let (Some(sl), Some(Some(s0))) = (ev.slip[k], start.get(k)) else {
            r[row] = f;
            jm[row * n + row] = 1.0;
            return None;
        };
        let h = ctx.h;
        let m = &self.model.m;
        let c = [l.a, l.b];
        // each coordinate's column among the free rates, if it is free
        let at = |i: usize| ctx.free.iter().position(|&fi| fi == c[i]);
        let inv: f64 = (0..2)
            .filter(|&i| at(i).is_some())
            .map(|i| s0.j[i] * s0.j[i] / m[c[i]].max(1e-12))
            .sum();
        let null = inv <= 0.0;
        let lam = ev.ll[2 * k] + ev.ll[2 * k + 1];
        let bound = l.mu * sl.kappa * lam;
        let kf = if null { 0.0 } else { 1.0 / (inv * h) };
        let vr = sl.j[0] * ev.v1[c[0]] + sl.j[1] * ev.v1[c[1]];
        let tr = f - kf * vr;
        if null || !engaged || bound <= 0.0 {
            r[row] = f;
            jm[row * n + row] = 1.0;
            return Some(3);
        }
        let wb = n - 3 * self.model.laws.len();
        // the soft mode (rung AI.1, `soft`), in place of the box and of the kinematic cap alike
        // (its row has 1 on f, so the one-free case is regular too): r = f + B phi(v_t), v_t the
        // slip's rate at the law's point (lever 1), columns B phi' (J_t + h (dJ_t/dq) . v1) on
        // the free rates (the turn in, as the stick row has it), and the bound's own, phi times
        // the slip's: mu kappa on each multiplier, mu lam h dkappa/dq on the free rates
        if let Some(sf) = self.soft {
            let lam = on.map_or(lam, |j| ev.ll[2 * k + j]);
            let bound = l.mu * sl.kappa * lam;
            let (p, dp) = soft::phi(vr, sf.vt(1.0));
            r[row] = f + bound * p;
            jm[row * n + row] = 1.0;
            for j in (0..2).filter(|&j| on.is_none_or(|o| o == j)) {
                jm[row * n + wb + 2 * k + j] = p * l.mu * sl.kappa;
            }
            for q in 0..2 {
                if let Some(col) = at(q) {
                    let turn = sl.dj[0][q] * ev.v1[c[0]] + sl.dj[1][q] * ev.v1[c[1]];
                    jm[row * n + col] +=
                        bound * dp * (sl.j[q] + h * turn) + p * l.mu * lam * h * sl.dkappa[q];
                }
            }
            return Some(0);
        }
        // one coordinate free, the other given (rung Z.4, attempt 2): the kinematic slip's
        // capped viscous row, `r = f - clip(-k v_s, -B, B)` (below), in place of the box
        if let (Some(cf), None) | (None, Some(cf)) = (at(0), at(1)) {
            let i = usize::from(at(0).is_none());
            return Some(self.law_friction_kinematic(
                (ev, h),
                (k, i, cf, row, wb),
                (sl, bound, kf),
                (r, jm),
            ));
        }
        let sgn = 1.0f64.copysign(tr);
        // a catch past the jam (rung AM.3c, GitHub #32): the law open at the step's start (its
        // multipliers the last committed step's, both 0) and the slip the trial points to one
        // whose friction at its bound turns the row's push around, `slip_weff` not above 0
        // (Painleve's inconsistent slip), read on the step start's slip as k is, so the rule
        // does not change along Newton's path but by the trial's sign: the stick branch,
        // whatever the box says.  Why: there the slip branch has no answer with the row
        // pushing (a larger push closes the gap faster), and the stick's box `|f - k v_t| <=
        // mu kappa lam` is empty at the catch's first iterate (lam about 0), so Newton never
        // reaches the stick, the step's answer (the velocity-level step's: Stewart and
        // Trinkle; Anitescu and Potra, whose solution in the cone exists and at an
        // inconsistent slip is the stick, Genot and Brogliato's tangential impact).  The
        // recliner's pawl re-catching its back's tooth face past the jam at half its step
        // (0.4563 s): `slip_weff` = 6.1e3 - 1.18e5 (a's term, b's), lam cycling about 0 to the
        // halving's floor; the stick it reaches with the rule holds |f| at 0.33 of its bound
        // by hand.  Only at a catch: a seated pawl's row (t = 1.1198 s at its own step) under
        // the rule stuck past its bound, so a law already carrying load keeps the box; and the
        // stick the rule gives is held within its bound by `Solver::law_catch_past_bound`
        let catch = self.ll[2 * k] + self.ll[2 * k + 1] <= 0.0;
        let jam = catch && {
            let jn = [-l.s * s0.fp, l.s];
            let inv = [0, 1].map(|i| 1.0 / m[c[i]].max(1e-12));
            slip_weff((jn, s0.j), l.mu * s0.kappa, sgn, inv) <= 0.0
        };
        if tr.abs() <= bound || jam {
            r[row] = kf * vr;
            for q in 0..2 {
                if let Some(col) = at(q) {
                    let turn = sl.dj[0][q] * ev.v1[c[0]] + sl.dj[1][q] * ev.v1[c[1]];
                    jm[row * n + col] += kf * (sl.j[q] + h * turn);
                }
            }
            return Some(0);
        }
        r[row] = f - sgn * bound;
        jm[row * n + row] = 1.0;
        for j in 0..2 {
            jm[row * n + wb + 2 * k + j] = -sgn * l.mu * sl.kappa;
        }
        for q in 0..2 {
            if let Some(col) = at(q) {
                jm[row * n + col] += -sgn * l.mu * lam * h * sl.dkappa[q];
            }
        }
        Some(1 + u8::from(tr > 0.0))
    }

    /// Law k's friction row where one of its two coordinates alone is free
    /// (rung Z.4, attempt 2; `.external/handoff/notes.md`), coordinate `i`
    /// (0 `q_a`, 1 `q_b`) at column `cf` of the free rates, the other `o`
    /// given (driven, held or fixed): the regularized Coulomb law on the
    /// kinematic slip, `f = clip(-k v_s, -B, B)`, as the row `r = f -
    /// clip(-k v_s, -B, B)`.
    ///
    /// Why not the box: the engaged normal row fixes the one free rate, so
    /// the box's stick row `k v_t = 0` acts on the same single column, the
    /// system is singular, and Newton holds the follower at the stick rate
    /// against its gap (`ratchet_clicks` with mu 0.05 stopped at t = 0.188 s,
    /// the pawl at the tip's rolling rate -4.0 rad/s where the back asks
    /// +1.2: rung Z.4's first verify, defect 1). There the slip is
    /// kinematic: with the normal's rate taken out, `v_s = v_t - (J_t[i] /
    /// J_n[i]) J_n v = w v_o`, `w = T` for b free and `T / f'` for a free
    /// (`J_n = s (-f', 1)`, `T = J_t[a] + f' J_t[b]`), independent of the
    /// free rate; stick is possible only at `v_o = 0`.  The cap's interior
    /// row `r = f + k v_s` has 1 on f, so the system is regular; k is the
    /// box's own `m_eff / h`, so the band `|v_s| < B / k` is one step's
    /// impulse, and a stopped drive gives f = 0, not `+-B` by roundoff.  At
    /// a solution that slips the row is the box's (`f = -sgn(v_s) B`, `v_s
    /// = v_t` once the gap holds); `law_wedge` reads the same forces.  A
    /// free `q_a` on a flat piece (`f' = 0`) has no normal reach and keeps
    /// the box (`J_n[i] = 0`: w is not defined).
    ///
    /// Columns: the interior's `k h v_o dw/dq_i` on the free rate (`dw =
    /// dT` for b, `(dT f' - T f'') / f'^2` for a); the slip's, the box's
    /// slip columns (`-sgn mu kappa` on each multiplier, `-sgn mu lam h
    /// dkappa/dq_i`).  The branch for the rescue's set: 0 inside the cap,
    /// 1 and 2 the two slips, as the box's.
    #[expect(
        clippy::many_single_char_names,
        reason = "the symbols of the derivation it implements (Z.0 section 4.3: r, f, k, h, n, i)"
    )]
    fn law_friction_kinematic(
        &self,
        (ev, h): (&Eval, f64),
        (k, i, cf, row, wb): (usize, usize, usize, usize, usize),
        (sl, bound, kf): (crate::law::Slip, f64, f64),
        (r, jm): (&mut [f64], &mut [f64]),
    ) -> u8 {
        let n = r.len();
        let l = &self.model.laws[k];
        // the line the contact is on (rung Z.4, attempt 3: `Solver::law_contact_rows`)
        let (fp, fpp) = (sl.fp, sl.fpp);
        let c = [l.a, l.b];
        let vo = ev.v1[c[1 - i]];
        let f = ev.lf[k];
        let lam = ev.ll[2 * k] + ev.ll[2 * k + 1];
        // w and dw/dq_i
        let (w, dw) = if i == 1 {
            (sl.tn, sl.dtn[1])
        } else {
            (sl.tn / fp, (sl.dtn[0] * fp - sl.tn * fpp) / (fp * fp))
        };
        let vs = w * vo;
        let trial = -kf * vs;
        r[row] = f - trial.clamp(-bound, bound);
        jm[row * n + row] = 1.0;
        if trial.abs() <= bound {
            jm[row * n + cf] += kf * h * vo * dw;
            return 0;
        }
        let sgn = 1.0f64.copysign(trial);
        for j in 0..2 {
            jm[row * n + wb + 2 * k + j] = -sgn * l.mu * sl.kappa;
        }
        jm[row * n + cf] += -sgn * l.mu * lam * h * sl.dkappa[i];
        1 + u8::from(trial > 0.0)
    }

    /// The first law (its name, its friction force and its bound, N) whose friction the
    /// solved step `ev` holds past its bound `mu kappa lam` by more than `newton_tol` at a
    /// catch (the law open at the step's start); None where there is none.
    ///
    /// Why (rung AM.3c): the catch rule of [`Solver::law_friction_row`] puts a row whose slip
    /// is inconsistent ([`slip_weff`]) on its stick branch whatever its box says, so Newton can
    /// converge on a stick the cone does not allow, which is not Coulomb's answer.  Every other
    /// branch holds `|f| <= mu kappa lam` at a solution (the slip's `f = +-B`, the stick's box,
    /// the kinematic cap's clip, the regularized law's `B phi`, an open row's 0), so this
    /// finds the rule's stick alone.  The guard of a rule that held a seated pawl stuck at 3.19
    /// times its bound (AM.3c's first probe, every engaged step rather than a catch): such a
    /// step is refused as one that did not converge, never committed.
    fn law_catch_past_bound(&self, ev: &Eval) -> Option<(String, f64, f64)> {
        let tol = self.model.newton_tol;
        self.model.laws.iter().enumerate().find_map(|(k, l)| {
            let sl = ev.slip.get(k).copied().flatten()?;
            let catch = self.ll[2 * k] + self.ll[2 * k + 1] <= 0.0;
            let bound = l.mu * sl.kappa * (ev.ll[2 * k] + ev.ll[2 * k + 1]);
            let f = ev.lf[k];
            (catch && f.abs() > bound.max(0.0) + tol).then(|| (l.name.clone(), f, bound))
        })
    }

    /// The first law (its name) whose `q_a` the solved step `ev` carried
    /// past a whole piece of its table (its piece's global index moved by
    /// two or more) along a straight path from the step's start that passes
    /// on the wrong side of a knot it crossed: `s (q_b(t_k) - y_k) < 0` at the
    /// instant `t_k` the path's `q_a` is at knot k, `q_b` interpolated
    /// between the step's two ends; None where there is none.
    ///
    /// Why (rung Z.3, `ratchet_hold`'s slipping wheel): the law's row holds
    /// its gap at the step's end only, so a step that carries `q_a` across a
    /// whole tooth (the slipping wheel at 122 rad/s, 0.06 rad in a step of
    /// 5e-4 s, across a face 0.005 rad wide) lands the pawl on the next
    /// tooth's back, 0.18 rad above it, and the row throws it up there in one
    /// step: energy made, not lost (its balance -0.065 J against 0.018 J
    /// in).  A stop's plane cannot be passed so; a table's tooth can.  A
    /// follower in flight above the knots it passes (its path's gap above
    /// each), and one carried across a convex knot (the chord of a convex
    /// table above it), pass the check; a piece or less a step is never
    /// looked at, but for one crest (below).
    ///
    /// A step that moved `q_a` by **one** piece is looked at too (rung AE.2,
    /// issue 0003's escapement; AE.0-derive's section 3) where the knot it
    /// crossed is a crest ([`crate::law::Law::concave`]), the follower's
    /// reach over the step (`q_b`'s larger end for a law `">="`, its smaller
    /// for `"<="`) stays below the crest's height, and the step's start
    /// carries the follower into its own piece's line: that line's gap at
    /// the step's end along the start's rates, `s (q_b0 - L_g0(q_a0)) + h s
    /// (v_b0 - f'_g0 v_a0)`, below `-max(GAP_HOLD, 4 newton_tol gam)` (a
    /// seated row's gap and its step's rate are each within `newton_tol
    /// gam` of a ride's): [`LawPass::Crest`].  The swept test is continuous
    /// collision detection's (`Box2D`'s time of impact, on the line the step
    /// started on); the step is not advanced to the impact, it is halved,
    /// as the whole-piece pass is.  Why: a wheel driven
    /// onto a follower still coming down meets the face at the follower's
    /// height; a step longer than the face's width above it (0.005 (1 -
    /// 0.1498 / 0.2) = 1.26e-3 rad, against 39 rad/s x 1e-4 s = 3.9e-3)
    /// puts Newton's iterate past the crest, where the parity rows
    /// ([`crate::law::Law::at`]) hold the back's line and not the struck
    /// face's; the back's row lands `q_a` on its far root, 0.13 rad on, and
    /// pushes the wheel on at 1494 rad/s, where the face would have stopped
    /// it.  The committed state is on the next tooth's table (its gap
    /// within `newton_tol gam`), so no gap, and no `law_past`, can see it:
    /// the check is on the step's path.  AE.0's criterion read the start's
    /// gap alone (`> GAP_HOLD`); at half the escapement's step the strike's
    /// step lands on the face at its mean rate, -36 rad/s, and the next
    /// starts seated (gap 1.7e-15) but turning into the face, its swept gap
    /// -7.3e-2: the start's rates say what the gap could not.  Over the
    /// twelve law scenes at their step and half of it, a strike's swept gap
    /// is -2.2e-2 to -2.2e-1 and a ride's within 3.9e-15 of zero.  The three
    /// conditions leave alone a follower lifted over its own crest by its
    /// drive (its reach reaches the crest), a pawl riding a back over its
    /// tip (moving along its line: `law_split`'s ride), and one crossing a
    /// valley (a convex knot).
    fn law_passed(&self, ev: &Eval, h: f64, free: &[usize]) -> Option<(String, LawPass)> {
        let mt = self.train_masses(free);
        let groups = coord_groups(&self.model);
        for (k, l) in self.model.laws.iter().enumerate() {
            // a seated row's gap, and its step's rate times h, are each within newton_tol gam of a
            // ride's (the row's own tolerance, `|g - g_ref| / gam < newton_tol`; gam the law's
            // own, rung AI.6)
            let tol =
                GAP_HOLD.max(4.0 * self.model.newton_tol * gam_law((&mt, &groups), h, free, l));
            let (Some(a0), Some(a1)) = (self.last.law.get(k), ev.law.get(k)) else {
                continue;
            };
            let (g0, g1) = (a0.at.piece, a1.at.piece);
            let (qa0, qb0, qa1, qb1) = (self.q[l.a], self.q[l.b], ev.q1[l.a], ev.q1[l.b]);
            if (g1 - g0).abs() == 1 {
                let kk = g0.max(g1);
                let Some((i, xk)) = l.knot(kk).filter(|_| l.concave(kk)) else {
                    continue;
                };
                let t = (xk - qa0) / (qa1 - qa0);
                let reach = if l.s > 0.0 {
                    qb0.max(qb1)
                } else {
                    qb0.min(qb1)
                };
                // the near line's gap at the step's end along the start's rates
                let near = l.line(g0, qa0);
                let swept = l.s * (qb0 - near.f) + h * l.s * (self.v[l.b] - near.fp * self.v[l.a]);
                if (0.0..=1.0).contains(&t) && l.s * (reach - l.y[i]) < 0.0 && swept < -tol {
                    return Some((l.name.clone(), LawPass::Crest));
                }
                continue;
            }
            if g1 == g0 {
                continue;
            }
            // the knots between the two pieces: knot kk lies between global pieces kk - 1 and kk
            for kk in g0.min(g1) + 1..=g0.max(g1) {
                let Some((i, xk)) = l.knot(kk) else { continue };
                let t = (xk - qa0) / (qa1 - qa0);
                if !(0.0..=1.0).contains(&t) {
                    continue;
                }
                let qb = qb0 + t * (qb1 - qb0);
                if l.s * (qb - l.y[i]) < 0.0 {
                    return Some((l.name.clone(), LawPass::Whole));
                }
            }
        }
        None
    }

    /// The share of the solved step `ev` (of its h, from its start) at which
    /// a law's `q_a` reaches a crest it crossed (rung Z.3), where the step
    /// must be split there: None where no law needs it.
    ///
    /// A crest (a concave knot, [`crate::law::Law::concave`]) crossed in
    /// the step, the far piece's row engaged at the step's end, the step's
    /// start below that row's line by `p > GAP_HOLD` (`-s (q_b0 -
    /// L_far(q_a0))`), and the start's rates short of clearing it over the
    /// step (`J_far v0 < p / h`): the row then pushes the follower onto the
    /// far line along the far line's normal, though the two met on the near
    /// piece.  The instant is estimated along the step, `(x_k - q_a0) /
    /// (q_a1 - q_a0)`.
    ///
    /// Why (rung Z.3, `ratchet_hold`'s slipping wheel at 110 rad/s): the
    /// pawl meets its tooth's face 0.013 rad under the tip, 3e-4 rad of the
    /// wheel's turn before it; a step that carries the wheel past the tip
    /// lands the pawl on the back's line, 0.011 rad above where it started,
    /// at 720 rad/s, and pushes the wheel on along the back's slope, where the
    /// face's would have braked it: energy made (1.5 J against 0.02 J in).
    /// The step's row holds a line, and a line through the step's start
    /// never makes energy (the step's velocity is then the projection of the
    /// free one onto a set holding 0: never larger); split at the tip, each
    /// part's rows are such lines.  A follower riding over a crest at its
    /// table's rate (`J_far v0 = (f'_near - f'_far) v_a`, at least `p / h`)
    /// is never split: its free motion clears the far line.
    #[expect(clippy::cast_possible_truncation, reason = "a piece's parity, 0 or 1")]
    fn law_split(&self, ev: &Eval, h: f64) -> Option<f64> {
        let mut first: Option<f64> = None;
        for (k, l) in self.model.laws.iter().enumerate() {
            let (Some(a0), Some(a1)) = (self.last.law.get(k), ev.law.get(k)) else {
                continue;
            };
            let (g0, g1) = (a0.at.piece, a1.at.piece);
            if g0 == g1 {
                continue;
            }
            let (qa0, qb0, qa1) = (self.q[l.a], self.q[l.b], ev.q1[l.a]);
            let (va0, vb0) = (self.v[l.a], self.v[l.b]);
            // the far piece's row: its parity's, engaged at the end
            let j = g1.rem_euclid(2) as usize;
            if ev.ll.get(2 * k + j).is_none_or(|&x| x <= 0.0) {
                continue;
            }
            let far = l.line(g1, qa0);
            let p = -l.s * (qb0 - far.f);
            let rate = l.s * (vb0 - far.fp * va0);
            if p <= GAP_HOLD || rate * h >= p {
                continue;
            }
            for kk in g0.min(g1) + 1..=g0.max(g1) {
                let Some((_, xk)) = l.knot(kk).filter(|_| l.concave(kk)) else {
                    continue;
                };
                let t = (xk - qa0) / (qa1 - qa0);
                if t > 0.0 && t < 1.0 && first.is_none_or(|f| t < f) {
                    first = Some(t);
                }
            }
        }
        first
    }

    /// Each law's generalised force on body b's coordinate at the last
    /// committed step (rung Z.3), `Q_b = s (l_0 + l_1)` (N on a slide, N m
    /// on a hinge; positive along `+q_b` for a law `">="`), and (rung Z.4)
    /// its friction's share on b, `J_t[b] f`; the model's order:
    /// tendon.npz's `law_force`.
    #[must_use]
    pub fn law_force(&self) -> Vec<f64> {
        self.model
            .laws
            .iter()
            .zip(self.ll.chunks(2))
            .enumerate()
            // + 0.0: a law "<=" with no force writes 0, not -0 (rung Z.3's verify, note 9)
            .map(|(k, (l, x))| l.s * (x[0] + x[1]) + self.law_friction_on(k, 1) + 0.0)
            .collect()
    }

    /// Law k's friction force's generalised share on its coordinate `side`
    /// (0 a's, 1 b's) at the last committed step (rung Z.4): `J_t[side] f`,
    /// 0 for a law without friction.
    fn law_friction_on(&self, k: usize, side: usize) -> f64 {
        match (self.last.slip.get(k), self.lf.get(k)) {
            (Some(Some(sl)), Some(&f)) => sl.j[side] * f,
            _ => 0.0,
        }
    }

    /// Each law's friction force at the last committed step (rung Z.4; N):
    /// the force on body b's point along the slip's tangent `t = f' e - u`
    /// (its opposite on a), against the slip; 0 for a law without friction
    /// and while the law is open; tendon.npz's `law_friction`.
    #[must_use]
    pub fn law_friction(&self) -> Vec<f64> {
        (0..self.model.laws.len())
            .map(|k| {
                if matches!(self.last.slip.get(k), Some(Some(_))) {
                    self.lf[k]
                } else {
                    0.0
                }
            })
            .collect()
    }

    /// Each law's generalised force on body a's coordinate at the last
    /// committed step (rung Z.3), `Q_a = -s (f'_0 l_0 + f'_1 l_1)`, each row
    /// its line's slope (a's unit): the reaction of `law_force` through the
    /// table's slope, the wheel's moment, the drive's share, and (rung Z.4)
    /// its friction's share on a, `J_t[a] f`; tendon.npz's `law_reaction`.
    #[must_use]
    pub fn law_reaction(&self) -> Vec<f64> {
        let jw = self.law_jacobians(&self.last.law);
        (0..self.model.laws.len())
            .map(|k| {
                jw[2 * k].0 * self.ll[2 * k]
                    + jw[2 * k + 1].0 * self.ll[2 * k + 1]
                    + self.law_friction_on(k, 0)
                    + 0.0
            })
            .collect()
    }

    /// Each law's gap at the last committed step (rung Z.4): its table's,
    /// `s (q_b - f(q_a))`, b's unit (m on a slide, rad on a hinge), positive
    /// where the follower is off the table; tendon.npz's `law_gap`.  A
    /// seated follower's gap is its row's residual, within `newton_tol gam`
    /// of 0 and of either sign (negative a residual penetration, as
    /// `contact_gap`'s); `+ 0.0` writes a zero as 0, not -0 (rung Z.4's
    /// first verify, note 3, as `law_force`'s).
    #[must_use]
    pub fn law_gap(&self) -> Vec<f64> {
        self.last.law.iter().map(|a| a.gap + 0.0).collect()
    }

    /// Each law at the last committed step (rung Z.3): the piece, the table
    /// there and the gap.
    #[must_use]
    pub fn laws_now(&self) -> &[crate::law::LawAt] {
        &self.last.law
    }
}

/// A bumper's law (rung AD.4; AD.0-derive's section 3.3, the owner's
/// ruling 7 (a)) at x = L - L0 with its damper's force `rate` = c dL/dt
/// (the step's c (L - `L_c`) / h, 0 on the lay's evaluation) and `ch`, the
/// rate's slope over L (c / h, 0 on the lay's evaluation): (P, its damping
/// share P - k x, kk = dP/dL), P > 0 a pull as the spring's.  Open at x >=
/// 0, P = 0; engaged below, s = k x + rate, P = s while s < 0 (a push) and
/// 0 where s >= 0, the clamp: a bumper opening faster than its spring
/// returns lets go rather than pull.  kk is the piece's slope, k + c / h
/// engaged and pushing, 0 open or clamped.  The damping share is what
/// `commit` books in `damp` times L - `L_c`: c dL^2 / h >= 0 engaged, k
/// (L0 - L) (L - `L_c`) > 0 clamped (the clamp needs L - `L_c` > 0 there),
/// 0 open.
pub(crate) fn bumper_law(k: f64, ch: f64, x: f64, rate: f64) -> (f64, f64, f64) {
    if x >= 0.0 {
        return (0.0, 0.0, 0.0);
    }
    let s = k * x + rate;
    if s < 0.0 {
        (s, rate, k + ch)
    } else {
        (0.0, -k * x, 0.0)
    }
}

/// The refusals of the lay that read no cable's route (rung AJ.4, GitHub
/// #24, triage 0028), in the order [`Solver::new`] meets them: each
/// cable's pretension count, each spring laid with its ends at one point or
/// at a preload over its stiffness that leaves no rest length, each force
/// law laid with its ends at one point.  `involve check` calls it after
/// `Model::new`, so it refuses what `involve run` refuses with run's words
/// (`Solver::new` calls the same checks once, as it lays, so the words live
/// in one place); it lays no route, only the joints at t = 0, so check does
/// not lay twice.  A bumper laid compressed is not among them: the design
/// check re-derives it as a REFUSE finding, which check writes.
///
/// # Errors
///
/// [`Error::Scene`] naming the cable, the spring or the force law, with the
/// words `Solver::new` gives.
pub fn lay_refusals(model: &Model) -> Result<(), Error> {
    for (i, c) in model.cables.iter().enumerate() {
        pretensions(i, c)?;
    }
    let joints = model.tree.at(&lay_q(model));
    for sp in &model.springs {
        spring_lay(sp, &joints)?;
    }
    for f in &model.forces {
        force_line(f, &joints)?;
    }
    Ok(())
}

/// The coordinates at t = 0 (`Solver::new`'s first lines): a given
/// coordinate at its table's value there, every other at 0.
fn lay_q(model: &Model) -> Vec<f64> {
    let mut q = zeros(model.nq());
    for (i, p) in model.pres.iter().enumerate() {
        if let Some(p) = p {
            q[i] = p.at(0.0);
        }
    }
    q
}

/// A cable's pretension at the lay, one a segment (`_lay`): refused by name
/// when a list does not give one for each of its segments (rung AJ.4
/// factored it out of the lay; the scene's reader refuses a list off the
/// route's segment count first, so a scene file does not reach it).
fn pretensions(i: usize, c: &Cable) -> Result<Vec<f64>, Error> {
    let k = c.k;
    let t0: Vec<f64> = match &c.pre {
        TendonPretension::Uniform(p) => vec![*p; k],
        TendonPretension::PerSegment(v) => v.clone(),
    };
    if t0.len() != k {
        return Err(crate::refuse(
            crate::at::tendons("cables", i, &c.name).key("pretension"),
            format!("{} tensions", t0.len()),
            format!(
                "tendon {}: a pretension for each of its {k} segments",
                c.name
            ),
            format!("give `pretension` {k} tensions (N), or one for every segment"),
        ));
    }
    Ok(t0)
}

/// A spring's laid length, unit direction and rest length at `joints`
/// (rung E.2's lay, factored out at rung AJ.4): refused by name when its
/// ends are at one point (no direction) or its preload over its stiffness
/// leaves no rest length (the rest length must be > 0).
#[expect(
    clippy::neg_cmp_op_on_partial_ord,
    reason = "a negated comparison refuses NaN too"
)]
fn spring_lay(sp: &Spring, joints: &Joints) -> Result<(f64, V3, f64), Error> {
    let (xa, xb) = spring_ends(sp, joints);
    let len = norm(sub(xb, xa));
    if !(len > 0.0) {
        return Err(crate::refuse(
            &sp.at,
            format!(
                "spring {}: laid with its two ends at one point (no direction to pull along)",
                sp.name
            ),
            "a spring whose two ends are apart at the lay",
            "move `point_a` or `point_b` (or a body's position) so the ends are apart at the \
             scene's pose",
        ));
    }
    let l0 = match sp.lay {
        SpringLay::Preload(p) => len - p / sp.k,
        SpringLay::RestLength(r) => r,
    };
    if !(l0 > 0.0) {
        return Err(crate::refuse(
            format!("{}.preload", sp.at),
            format!(
                "spring {}: its preload over its stiffness leaves no rest length ({} m laid, {} m \
                 at rest)",
                sp.name,
                involve_scene::json::py_format_g(len, 6),
                involve_scene::json::py_format_g(l0, 6)
            ),
            "a preload under stiffness times the laid length (a rest length above 0)",
            format!(
                "lower `preload` under {} N, or raise `stiffness`, or give a `rest_length` \
                 instead",
                involve_scene::json::py_format_g(sp.k * len, 6)
            ),
        ));
    }
    Ok((len, scale(1.0 / len, sub(xb, xa)), l0))
}

/// A force law's laid length and unit direction at `joints` (rung AD.3's
/// lay, factored out at rung AJ.4): refused by name when its ends are at
/// one point (no line to act along).
#[expect(
    clippy::neg_cmp_op_on_partial_ord,
    reason = "a negated comparison refuses NaN too"
)]
fn force_line(f: &PairForce, joints: &Joints) -> Result<(f64, V3), Error> {
    let (xa, xb) = force_ends(f, joints);
    let len = norm(sub(xb, xa));
    if !(len > 0.0) {
        return Err(crate::refuse(
            &f.at,
            format!(
                "force law {}: laid with its two ends at one point (no line to act along)",
                f.name
            ),
            "a force law whose two ends are apart at the lay",
            "move `point_a` or `point_b` (or a body's position) so the ends are apart at the \
             scene's pose",
        ));
    }
    Ok((len, scale(1.0 / len, sub(xb, xa))))
}

/// A force law's two ends in the world at `joints` (rung AD.3), as a
/// spring's: its first on body a, its second on body b or the world's point.
pub(crate) fn force_ends(f: &PairForce, joints: &Joints) -> (V3, V3) {
    let xa = joints.poses[f.a].point(f.pa);
    let xb = f.b.map_or(f.pb, |b| joints.poses[b].point(f.pb));
    (xa, xb)
}

/// The rounding allowance on a force law's laid length (rung AD.4's attempt 2):
/// `LAY_ROUNDING_EPS` eps times the sizes the two world points were computed
/// from, `|p_a| + |x_a|` on body a and `|p_b| + |x_b|` on body b (or `|x_b|`, a
/// world point). Each coordinate of `p + R x` rounds within about 3 eps of
/// `|p| + |x|` (a row of `R x`, three products and two sums, then the add), the
/// pose's own `p` carries its chain's rounding of the same order, the
/// difference adds eps / 2 and the norm about 2 eps of the length: 16 covers
/// their sum with room.
fn lay_rounding(f: &PairForce, joints: &Joints) -> f64 {
    let pa = &joints.poses[f.a];
    let sa = norm(pa.p) + norm(f.pa);
    let sb =
        f.b.map_or(norm(f.pb), |b| norm(joints.poses[b].p) + norm(f.pb));
    LAY_ROUNDING_EPS * f64::EPSILON * (sa + sb)
}

/// The multiple of eps in [`lay_rounding`]'s allowance (rung AD.4's attempt 2).
const LAY_ROUNDING_EPS: f64 = 16.0;

/// Each spring's and then each force law's two bodies (rung AD.3): the
/// order of `ev.springs` chained with `ev.forces`, for the readers of a
/// two-point force on a body (a friction row's bound and its derivative).
fn pair_ends_of(md: &Model) -> impl Iterator<Item = (usize, Option<usize>)> + '_ {
    md.springs
        .iter()
        .map(|sp| (sp.a, sp.b))
        .chain(md.forces.iter().map(|f| (f.a, f.b)))
}

/// A spring's two ends in the world at `joints` (rung E.2): its first on
/// body a, its second on body b or, without one, the world's point.
fn spring_ends(sp: &Spring, joints: &Joints) -> (V3, V3) {
    let xa = joints.poses[sp.a].point(sp.pa);
    let xb = sp.b.map_or(sp.pb, |b| joints.poses[b].point(sp.pb));
    (xa, xb)
}

/// The step's reach on a law's row (rung AJ.9, GitHub #13; m or rad, b's
/// unit): `GAP_HOLD + newton_tol gam` (rung AM.4; `max(GAP_HOLD, newton_tol
/// gam)` until 1.26.0).  Newton accepts an engaged row at a residual `(g -
/// g_ref) / gam` under `newton_tol`, so a converged step leaves a seated
/// law's gap anywhere within `newton_tol gam` of its hold, and the hold is
/// anywhere within `GAP_HOLD` of zero: #13's counter, `newton_tol` 1e-8 and
/// gam = h^2 / m = (1e-4)^2 / 1.71322e-5, reached 5.84e-12 rad, six times
/// `GAP_HOLD`.
///
/// Why the sum and not the larger (rung AM.4, GitHub #38): where `newton_tol
/// gam` is under `GAP_HOLD` (a light follower, a halved step) the larger was
/// `GAP_HOLD` itself, so [`law_open`]'s "gap past the reach" was its "gap
/// past `GAP_HOLD`" and the force test decided nothing: the lock's pin,
/// pressed on its cut at 1.48 N, read open at a gap of 1.0000135e-12 m at
/// half its step (`law_open_reach_halved`).  The sum is never narrower than
/// the larger, and always past `GAP_HOLD`, so a loaded law is open only past
/// what a converged step leaves it at.
#[must_use]
pub fn law_reach(newton_tol: f64, gam: f64) -> f64 {
    GAP_HOLD + newton_tol * gam
}

/// A seated row's `g_ref` at the next step (rung AM.4, GitHub #38, triage
/// 0043), the stops', the contacts' and the laws' alike, from its gap `g0`
/// at the last committed step: `g0` where that is within `GAP_HOLD` of zero
/// (a seated row holding its roundoff gap, as before); past it, for a row
/// `in_hold` (loaded, its multiplier above `newton_tol`, and its rate fixed
/// by the other rows that hold a rate there: `seat::Seat`), `g0` moved
/// toward the band's edge, `GAP_HOLD` at its sign, by at most `reach`, the
/// step's reach on the row (`seat::SEAT_SHARE`, 2, times `newton_tol` times its own gam), never
/// past the edge and never to 0; for any other row, 0 (as before: an open
/// row's target, and a loaded row Newton closes by moving its body).
///
/// Why: until 1.26.0 a seated gap past `GAP_HOLD` had its reference snapped
/// to 0, and the row was asked to close it in one step.  A held lock's plug
/// (#38: three pins on their cuts, their law frictions stuck, nothing
/// driven) drifts at the least-norm hold's leak, its gaps creep past
/// `GAP_HOLD`, and closing 1e-12 m in one step asks the stuck rows for a
/// rate they refuse: the residual, the gap over gam, grew as 1/h^2 with
/// each halving (4.84e-8 at 1e-4 s, 3.17e-3 at 3.9e-7 s), and only the
/// regularized fallback finished the step, moving the held split.  A
/// reference move of twice `newton_tol gam` is one the step must make (it
/// accepts a row already within `newton_tol gam` of its reference) and one
/// the stuck rows take at every h, its residual twice the tolerance however
/// fine the step: a gap within it of the band's edge is held within
/// `newton_tol gam` of the edge (`law_reach`), and one farther is brought
/// back by at least `newton_tol gam` a step.  Only the part past
/// the band is corrected, as `Box2D`'s position correction corrects only the
/// penetration past its slop (`b2_linearSlop`, here `GAP_HOLD`) and clamps
/// a step's correction (`b2_maxLinearCorrection`, here the step's own
/// resolution on the row, not a tuned length).  A reach that is not a
/// positive number holds the gap where it is; a gap that is not a number
/// is 0.
#[must_use]
pub fn seated_gref(g0: f64, in_hold: bool, reach: f64) -> f64 {
    if !g0.is_finite() {
        return 0.0;
    }
    if g0.abs() <= GAP_HOLD {
        return g0;
    }
    if !in_hold {
        return 0.0;
    }
    let r = if reach.is_finite() && reach > 0.0 {
        reach
    } else {
        0.0
    };
    g0 - g0.signum() * r.min(g0.abs() - GAP_HOLD)
}

/// Whether a law is open at a committed step's end (rung AJ.9, GitHub #13,
/// triage 0017; the law side of rung AF.2's contact rule): its gap above
/// `GAP_HOLD`, and either its multiplier `lam` (its two rows', N or N m)
/// no more than `zero`, the zero a disengaged row is converged to (its
/// residual is `lam` itself, held under `newton_tol`), or its gap past
/// `reach` ([`law_reach`]), which no converged engaged row leaves.  Until
/// 1.23.0 the gap alone decided: #13's counter, its drive law pushing at
/// 4.6e-4 N m or more all the run, wrote 7247 `law_open` / `law_close`
/// pairs as Newton's iterate left its gap between 1e-12 and 5.8e-12 rad.
/// Only the spells read it: the step's rows are as before.
#[must_use]
pub fn law_open(gap: f64, lam: f64, reach: f64, zero: f64) -> bool {
    gap > GAP_HOLD && (lam <= zero || gap > reach)
}

/// One law's spell begun at a committed step (rung Z.4, goal-v1.16.0's
/// item 1: the follower's lift-off and landing, the pawl's click): found at
/// the step's end, so its instant is the step's and not a frame's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LawSpell {
    /// The step's end (s).
    pub t: f64,
    /// Which law (the model's order, `meta.laws`).
    pub law: usize,
    /// An open (true: the law came open, [`LawWatch`]'s rule) or a close.
    pub open: bool,
    /// Body a's coordinate there (rad or m): where on the table it happened.
    pub q_a: f64,
}

/// Each law's open state and its spells (rung Z.4): a law is open at a
/// committed step's end where its table's gap, `s (q_b - f(q_a))`, exceeds
/// `GAP_HOLD` (the gap a seated row holds, `law_gref`) and (rung AJ.9,
/// GitHub #13) either its multiplier is zero or its gap is past the step's
/// reach on its row ([`law_open`]); closed otherwise.
/// An open is a closed step followed by an open one, a close the reverse.
/// A step's end, not a frame: the ratchet's clicks counted at an output
/// rate a tenth of its case's are the same count (`ratchet_clicks_tenth`).
/// The lay's state is the start's, no spell.  The route monitor turns
/// `spells` into `law_open` and `law_close` events (item 4).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LawWatch {
    /// Each law open at the last committed step.
    pub open: Vec<bool>,
    /// Each law's opens so far.
    pub opens: Vec<usize>,
    /// Each law's closes so far.
    pub closes: Vec<usize>,
    /// Every spell's first step, in the run's order.
    pub spells: Vec<LawSpell>,
}

impl LawWatch {
    /// The laws' states at the lay, no spell counted.
    #[must_use]
    pub fn at_lay(at: &[crate::law::LawAt]) -> LawWatch {
        LawWatch {
            open: at.iter().map(|a| a.gap > GAP_HOLD).collect(),
            opens: vec![0; at.len()],
            closes: vec![0; at.len()],
            spells: Vec::new(),
        }
    }

    /// The committed step ending at t, each law at its end (its table and
    /// its two rows' multipliers, `ll`, two a law): a change of state is a
    /// spell.  `(reach, zero)` is [`law_open`]'s: the step's reach on each
    /// law's rows ([`law_reach`] on the law's own gam, rung AI.6: one a law,
    /// in the model's order) and the multiplier a disengaged row is
    /// converged to (`newton_tol`).
    pub fn step(
        &mut self,
        t: f64,
        (at, ll): (&[crate::law::LawAt], &[f64]),
        q: &[f64],
        laws: &[crate::law::Law],
        (reach, zero): (&[f64], f64),
    ) {
        for (k, (a, l)) in at.iter().zip(laws).enumerate() {
            let lam = ll
                .get(2 * k)
                .map_or(0.0, |x| x + ll.get(2 * k + 1).map_or(0.0, |y| *y));
            let reach = reach.get(k).copied().unwrap_or(GAP_HOLD);
            let open = law_open(a.gap, lam, reach, zero);
            if open == self.open[k] {
                continue;
            }
            self.open[k] = open;
            if open {
                self.opens[k] += 1;
            } else {
                self.closes[k] += 1;
            }
            self.spells.push(LawSpell {
                t,
                law: k,
                open,
                q_a: q[l.a],
            });
        }
    }
}

/// A spell of `loop_singular` (rung W.4, goal-v1.13.0's item 5): its first
/// clock step, found by the [`LoopWatch`] at each clock step's end; the
/// route monitor turns each into an event at the next output frame
/// (`involve_monitors::route`).
#[derive(Clone, Debug, PartialEq)]
pub struct LoopSpell {
    /// The step's end (s).
    pub t: f64,
    /// Which of [`LoopWatch::sets`].
    pub set: usize,
    /// The set's rows' least singular value over its free coordinates at
    /// the step's end, scaled (dimensionless; [`LoopSet`]).
    pub sigma: f64,
    /// Whether the step's Newton took a least-norm direction.
    pub least_norm: bool,
}

/// A loop as the run watches it (rung W.4): the pins and slots joined by a
/// coordinate either one's rows read (the scissor lift's two pins are one
/// mechanism, a second linkage in the scene another), with what its
/// singular measure needs, made once at the scene's pose.
#[derive(Clone, Debug)]
pub struct LoopSet {
    /// Its loops' indices in `Model::loops` (pins first, as the model has
    /// them).
    pub loops: Vec<usize>,
    /// Its rows' indices in the stacked rows of every loop
    /// ([`crate::loops::rows`], the loop block's order).
    rows: Vec<usize>,
    /// Its coordinates, each with its column's scale: 1 / L a hinge's (its
    /// column is m / rad, so over the span it is dimensionless), 1 a
    /// slide's (W.0-derive's section 8).
    cols: Vec<(usize, f64)>,
    /// Its span L (m): the largest distance at the scene's pose from a
    /// joint of its coordinates (a hinge's pivot, a slide's origin) to a
    /// loop's point `x_a`, at least `eps_p` (`PIN_GAP`'s top), as the start
    /// check reckons a loop's (`crate::loops`, which keeps that private).
    pub span: f64,
    /// `sigma_s` = sqrt(`eps_p` / L) ([`crate::loops::singular_bound`], the
    /// owner's ruling 3 (a)).
    pub bound: f64,
}

/// The closed loops' singular watch (rung W.4, goal-v1.13.0's item 5:
/// `loop_singular`): at every clock step's end ([`Solver::advance_until`]),
/// a set of [`LoopSet`] is singular when its rows' least singular value
/// over its free coordinates (those no drive gives at the step's end) is
/// under its `sigma_s`, or when the step took a least-norm Newton direction
/// (the saddle singular: with a loop row present it is blamed on every
/// set, the pass line's "or").  One [`LoopSpell`] a spell: a set singular
/// at a step after one where it was not, except that a spell the step's
/// least-norm direction began and that the same restarts within one output
/// frame's clock steps of its last singular step is that spell still (rung
/// AM.8, GitHub #37: a hold whose step went least-norm and plain by turns
/// wrote a row every few steps, 1462 in 0.48 s of one hold).  Empty, and
/// nothing computed, for a model with no pin or slot (every golden run).
#[derive(Clone, Debug, Default)]
pub struct LoopWatch {
    /// The sets, in the order of their first loop.
    pub sets: Vec<LoopSet>,
    /// Whether each set was singular at the last clock step.
    active: Vec<bool>,
    /// Each set's clock steps since it was last singular (rung AM.8; `usize::MAX` before its
    /// first).
    quiet: Vec<usize>,
    /// Whether each set's last spell was begun by a least-norm direction (rung AM.8).
    led: Vec<bool>,
    /// Every spell so far, in the order found.
    pub spells: Vec<LoopSpell>,
    /// Set by [`crate::run::Prepared::run`] for its one closing call of
    /// `on_frame` when the run ends early (an error, or a stop between
    /// frames) with spells found since its last frame (rung W.4, attempt 4:
    /// the toggle driven into its dead point stopped between two frames and
    /// its spell, found at a step, was lost): that call is no frame, and a
    /// monitor reading it takes only the spells.  False through the run.
    pub closing: bool,
}

impl LoopWatch {
    /// The watch of `model` (its sets made at the scene's pose, q = 0, as
    /// the start check's).
    fn new(model: &Model) -> LoopWatch {
        use involve_geom::pose::Joint;
        let loops = &model.loops;
        if loops.is_empty() {
            return LoopWatch::default();
        }
        let tree = &model.tree;
        let joints = tree.at(&vec![0.0; model.nq()]);
        // each loop's coordinates: every coordinate on either body's chain (the rows read no
        // other), with the body whose joint it is
        let coords: Vec<Vec<(usize, usize)>> = loops
            .iter()
            .map(|lp| {
                let mut out: Vec<(usize, usize)> = Vec::new();
                for &body in tree.chain(lp.a).iter().chain(tree.chain(lp.b)) {
                    if let Some(i) = tree.frames()[body].dof
                        && !out.iter().any(|&(_, j)| j == i)
                    {
                        out.push((body, i));
                    }
                }
                out
            })
            .collect();
        // the sets: a loop joins the first set it shares a coordinate with, and sets it joins
        // together merge (a union by sweeping, the loops being few)
        let mut set_of: Vec<usize> = (0..loops.len()).collect();
        for k in 0..loops.len() {
            for j in 0..k {
                if coords[k]
                    .iter()
                    .any(|c| coords[j].iter().any(|d| d.1 == c.1))
                {
                    let (from, to) = (set_of[k], set_of[j]);
                    for s in &mut set_of {
                        if *s == from {
                            *s = to;
                        }
                    }
                }
            }
        }
        let mut first_row = Vec::with_capacity(loops.len());
        let mut r = 0;
        for lp in loops {
            first_row.push(r);
            r += lp.rows();
        }
        let mut sets: Vec<LoopSet> = Vec::new();
        let mut firsts: Vec<usize> = set_of.clone();
        firsts.sort_unstable();
        firsts.dedup();
        for s in firsts {
            let members: Vec<usize> = (0..loops.len()).filter(|&k| set_of[k] == s).collect();
            let mut span = involve_scene::validate::PIN_GAP.hi;
            let mut cs: Vec<(usize, usize)> = Vec::new();
            let mut rows = Vec::new();
            for &k in &members {
                let xa = joints.poses[loops[k].a].point(loops[k].pa);
                for &(body, i) in &coords[k] {
                    let at = if joints.pivot.is_empty() {
                        tree.frames()[body].p0
                    } else {
                        joints.pivot[body]
                    };
                    span = span.max(norm(sub(xa, at)));
                    if !cs.iter().any(|&(_, j)| j == i) {
                        cs.push((body, i));
                    }
                }
                rows.extend(first_row[k]..first_row[k] + loops[k].rows());
            }
            cs.sort_by_key(|c| c.1);
            let cols = cs
                .iter()
                .map(|&(body, i)| {
                    let w = if tree.frames()[body].joint == Joint::Hinge {
                        1.0 / span
                    } else {
                        1.0
                    };
                    (i, w)
                })
                .collect();
            sets.push(LoopSet {
                loops: members,
                rows,
                cols,
                span,
                bound: crate::loops::singular_bound(span),
            });
        }
        LoopWatch {
            active: vec![false; sets.len()],
            quiet: vec![usize::MAX; sets.len()],
            led: vec![false; sets.len()],
            sets,
            spells: Vec::new(),
            closing: false,
        }
    }

    /// Each set's scaled least singular value over its coordinates free at
    /// `t` (none of `model`'s drives giving it), at `joints`: the rows'
    /// matrix over those columns, its least singular value (nalgebra's SVD:
    /// it decides an event, never a step, so no step's arithmetic reads it,
    /// as the start check's), 0 where the rows outnumber the columns.
    #[must_use]
    pub fn sigmas(&self, model: &Model, joints: &Joints, t: f64) -> Vec<f64> {
        let nq = model.nq();
        let (_, jac) = crate::loops::rows(&model.loops, &model.tree, joints, nq);
        self.sets
            .iter()
            .map(|set| {
                let free: Vec<(usize, f64)> = set
                    .cols
                    .iter()
                    .copied()
                    .filter(|&(i, _)| model.pres[i].is_none() || model.released(i, t))
                    .collect();
                if set.rows.len() > free.len() {
                    return 0.0;
                }
                let m = nalgebra::DMatrix::from_fn(set.rows.len(), free.len(), |r, c| {
                    jac[set.rows[r] * nq + free[c].0] * free[c].1
                });
                m.singular_values()
                    .iter()
                    .copied()
                    .fold(f64::INFINITY, f64::min)
            })
            .collect()
    }

    /// The clock step just committed by `sol` (at its time `t`, its joints
    /// the last evaluation's), `least_norm` whether its Newton took a
    /// least-norm direction, `frame` the clock steps of the output frame it
    /// is in ([`Solver::advance_until`]'s count): a spell begun is kept.  A
    /// least-norm step on a set whose last spell a least-norm step began and
    /// which was singular within `frame` steps before it continues that
    /// spell (rung AM.8): a frame's steps is the finest a maker reads the
    /// run at, so restarts within it are one hold where they would be one
    /// row each.  A dead point's spell (sigma under the bound) keeps its
    /// rule.
    fn step(&mut self, model: &Model, joints: &Joints, (t, frame): (f64, usize), least_norm: bool) {
        if self.sets.is_empty() {
            return;
        }
        let sigmas = self.sigmas(model, joints, t);
        for (k, (set, &sigma)) in self.sets.iter().zip(&sigmas).enumerate() {
            let on = least_norm || sigma < set.bound;
            let rejoin = least_norm && self.led[k] && self.quiet[k] < frame;
            if on && !self.active[k] && !rejoin {
                self.spells.push(LoopSpell {
                    t,
                    set: k,
                    sigma,
                    least_norm,
                });
                self.led[k] = least_norm && sigma >= set.bound;
            }
            self.quiet[k] = if on {
                0
            } else {
                self.quiet[k].saturating_add(1)
            };
            self.active[k] = on;
        }
    }
}

fn empty_eval() -> Eval {
    Eval {
        geo: Vec::new(),
        joints: Joints {
            poses: Vec::new(),
            carry: Vec::new(),
            axis: Vec::new(),
            pivot: Vec::new(),
        },
        segs: Vec::new(),
        qc: Vec::new(),
        kqq: Vec::new(),
        kqs: Vec::new(),
        qe: Vec::new(),
        qm: Vec::new(),
        dqv: Vec::new(),
        g: Vec::new(),
        jg: Vec::new(),
        jf: Vec::new(),
        nf: Vec::new(),
        dnf: Vec::new(),
        dnfv: Vec::new(),
        qtot: Vec::new(),
        u: 0.0,
        f3: Vec::new(),
        springs: Vec::new(),
        forces: Vec::new(),
        jsprings: Vec::new(),
        v1: Vec::new(),
        q1: Vec::new(),
        s1: Vec::new(),
        lam: Vec::new(),
        ff: Vec::new(),
        inertial: Vec::new(),
        sleeves: Vec::new(),
        rz1: Vec::new(),
        lc: Vec::new(),
        fl: Vec::new(),
        lp: Vec::new(),
        lk: Vec::new(),
        fk: Vec::new(),
        ck: Vec::new(),
        ll: Vec::new(),
        law: Vec::new(),
        law_cycle: Vec::new(),
        lf: Vec::new(),
        slip: Vec::new(),
        kqr: Vec::new(),
        runner_f: Vec::new(),
        x: Vec::new(),
        tpush: Vec::new(),
    }
}

/// The worst row of a Newton that stalled at the halving's floor (rung AJ.1, goal-v1.23.1's
/// item 1): what the stop "the step does not converge" says after its time and step.
#[derive(Clone, Debug)]
pub(crate) struct Stall {
    /// Its kind, `Solver::row_element`'s word.
    kind: &'static str,
    /// Its element by the scene's names.
    element: String,
    /// Its residual, `|r_i|` (the row's own unit: N, N m, m/s ...).
    resid: f64,
    /// `resid` over the row's own floor (`crate::linalg::row_floor`): at float64's floor where
    /// at most 1; NaN where the floor could not be read.
    ratio: f64,
    /// Whether the residual is the row's whole load (rung AM.5, GitHub #40's deadbeat clock,
    /// exhibit 0046): a load row ([`load_row`]) whose residual is its own unknown to the bit,
    /// nonzero, the `r = l` side of a law's `min(g - g_ref, gam l)` (or a loss row's `r = f`,
    /// a stop's, a contact's or a friction row's open branch).  Newton on that branch, whose
    /// row is linear with 1 on its unknown, sets the load to 0 in one full step, so a last
    /// iterate that still carries it has the row classified open with the force it was given
    /// as engaged: the active set has not settled.  Its floor ratio is then the load over a
    /// few doubles of itself, about `1 / (4 eps)` = 1.1e15 whatever the row (0046's 1.5e15),
    /// which says nothing; the message names the cycle and its remedies instead
    /// ([`Stall::said`]).  Not a cycle by this test: GitHub #10's worm turntable (exhibit
    /// 0014), whose ratio 2.17e15 is as uninformative by another route.  Its Newton crawls
    /// onto the corner of the loss row's box (`Solver::loss_rows`, the trial force at its
    /// bound to the last double), where the stick arm `r = kf v_a` and the slip arm
    /// `r = f + B` leave the same residual; the stop reads the stick arm, a rate's residual
    /// over 4 ulps of that rate (rung AM.5's attempt 2, a probe of the arms and the stall's
    /// floor 2.07e-18, `4 kf ulp(v_a)`, in `INVOLVE_TELEMETRY`).  Its own words are
    /// [`Stall::corner`]'s (rung AM.11).
    cycle: bool,
    /// Where a coupling's loss row stalled at the corner of its box (rung AM.11,
    /// `Solver::loss_corner`): its body a, which is still turning.  The stick and the slip
    /// leave the same residual there, so neither is the step's answer and the floor ratio says
    /// nothing; the message names the corner and the page's section instead ([`Stall::said`]).
    corner: Option<String>,
}

/// Whether a row of kind `kind` (`Solver::row_element`'s word) has the force it carries for its
/// unknown (rung AM.5): every kind but a momentum row (a rate), a node row (a material
/// coordinate) and a runner row (a runner's place and turn).
fn load_row(kind: &str) -> bool {
    !matches!(kind, "momentum" | "node" | "runner")
}

impl Stall {
    /// The stalled worst row of kind `kind` and element `element`, its residual `r_i` and the
    /// iterate's own entry `x_i` on its row (None past the iterate), and its ratio to its floor
    /// (rung AM.5: [`Stall::cycle`] read here, where `Solver::stall_row` and the tests meet).
    fn of(kind: &'static str, element: String, (r_i, x_i): (f64, Option<f64>), ratio: f64) -> Self {
        let cycle =
            load_row(kind) && r_i != 0.0 && x_i.is_some_and(|x| x.to_bits() == r_i.to_bits());
        Stall {
            kind,
            element,
            resid: r_i.abs(),
            ratio,
            cycle,
            corner: None,
        }
    }

    /// The row by its kind and element (rung AI.4: the regularized step's event says the
    /// rigid attempt's worst row in the stop's words; rung AM.13 keeps the two apart, so the
    /// event can carry each as a value).
    fn row(&self) -> soft::SoftStalled {
        soft::SoftStalled {
            kind: self.kind,
            element: self.element.clone(),
        }
    }

    /// The message's tail: `: its worst row is the <kind> row of <element>, residual R, (not)
    /// at float64's floor (Q times it)`; for a row whose residual is its whole load (rung AM.5,
    /// [`Stall::cycle`]) `residual R, its whole load: an active-set cycle (...), which a larger
    /// newton_tol or a smaller step (tendons.settings) may settle`, in place of the ratio that
    /// says nothing there; for a loss row at its box's corner (rung AM.11, [`Stall::corner`])
    /// `residual R, at its friction's corner (its stick and its slip leave the same residual,
    /// body "A" turning): a self-locking mesh driven past its hold, which neither newton_tol
    /// nor a smaller step settles (docs/model.md, "A self-locking mesh driven past its
    /// hold")`.
    fn said(&self) -> String {
        let g = |v: f64| involve_scene::json::py_format_g(v, 3);
        let floor = if let Some(a) = &self.corner {
            format!(
                "at its friction's corner (its stick and its slip leave the same residual, {a} \
                 turning): a self-locking mesh driven past its hold, which neither newton_tol \
                 nor a smaller step settles (docs/model.md, \"A self-locking mesh driven past \
                 its hold\")"
            )
        } else if self.cycle {
            "its whole load: an active-set cycle (the row's force set and released in turn), \
             which a larger newton_tol or a smaller step (tendons.settings) may settle"
                .to_string()
        } else if self.ratio.is_finite() {
            let at = if self.ratio <= 1.0 { "at" } else { "not at" };
            format!("{at} float64's floor ({} times it)", g(self.ratio))
        } else {
            "its floor not read".to_string()
        };
        format!(
            ": its worst row is the {} row of {}, residual {}, {floor}",
            self.kind,
            self.element,
            g(self.resid)
        )
    }
}

mod reaction;

mod determined;

/// A seated row's held gap in a hold (rung AM.4).
mod seat;

/// A loaded point carried past its face's border (rung AI.9).
mod border;
mod soft;

pub mod patch;
pub use soft::{SOFT_CREEP, SoftBook, SoftFirst, SoftLog, SoftRow, SoftStalled};

#[cfg(test)]
mod soft_tests;

#[cfg(test)]
mod contact_tests;

#[cfg(test)]
mod multi_tests;

#[cfg(test)]
mod element_tests;

#[cfg(test)]
mod fric_tests;

#[cfg(test)]
mod stall_tests;

#[cfg(test)]
mod store_tests;

#[cfg(test)]
mod law_spell_tests;

#[cfg(test)]
mod seat_tests;

#[cfg(test)]
mod determined_tests;

#[cfg(test)]
mod tests {
    use super::{
        Ctx, Eval, HALVINGS, NODE_DRAG, RESCUE_ARMED, RESCUE_DEPTH, Rescue, SPLIT_ITERS,
        SPLIT_LEAST, SPLIT_TOL, Solver, smooth_max, steps_to,
    };
    use std::fmt::Write as _;

    use crate::linalg::ulp;
    use crate::model::Model;
    use involve_geom::num::{dot, norm, sub};

    /// A 0.2 kg slide hung on 0.4 m of cord (EA 2000 N) from a post at
    /// `x` along the world's x, laid at rest, `damping` as given (or none).
    fn hang(x: f64, damping: Option<f64>) -> Solver {
        let d = damping.map_or(String::new(), |b| format!(r#", "damping": {b}"#));
        let text = format!(
            r#"{{"involve_scene": 3,
             "bodies": [{{"name": "Top", "kind": "fixed", "position": [{x}, 0, 0]}},
                        {{"name": "Load", "kind": "slide", "position": [{x}, 0, -0.4], "mass": 0.2, "axis": [0, 0, -1]}}],
             "solver": {{"mode": "tendon"}},
             "tendons": {{"cables": [{{"name": "c", "EA": 2000.0, "diameter": 0.0005{d},
                                     "nodes": [{{"type": "end", "body": "Top", "point": [0, 0, 0]}},
                                               {{"type": "end", "body": "Load", "point": [0, 0, 0]}}]}}]}}}}"#
        );
        let sc = involve_scene::Scene::parse(&text, None).unwrap();
        Solver::new(Model::new(&sc, None).unwrap()).unwrap()
    }

    /// Rung E.1's guard: a slide's friction row in slip, `ff - mu |f_perp|
    /// sign`, has the bound's derivative in its Jacobian.  A 0.2 kg slide
    /// (mu 0.5 against the world) hung on a damped cord (2 ms) from a post
    /// 0.2 m to its side, so the cord pulls across the slide; at a step's
    /// end 0.5 m/s down, with no friction force yet, the row slips.  Its
    /// column on the slide's rate is held to the central difference of the
    /// row, and the difference to its derivation from the scene's constants
    /// (attempt 2: the figure is computed, not quoted): at the lay, L0 =
    /// |(0.2, 0, 0.4)| m, the cord's direction from the slide u = (0.2, 0,
    /// 0.4) / L0, so a rate v down the axis a stretches it at v (-u.a) and
    /// in the step by h v (-u.a); its tension moves `EA (h + damping) / L0
    /// (-u.a)` per m/s of v (the elastic part over the step and the damper),
    /// and the bound by mu |e.u| of that, e the across-axis direction.
    /// Before rung E.1 the column was zero and `damped_catch` at 2 ms
    /// stalled (C.4b's finding).
    #[test]
    fn a_slipping_slides_friction_row_carries_its_bounds_derivative() {
        let text = r#"{"involve_scene": 3,
             "bodies": [{"name": "Top", "kind": "fixed", "position": [0.2, 0, 0]},
                        {"name": "Load", "kind": "slide", "position": [0, 0, -0.4], "mass": 0.2, "axis": [0, 0, -1]}],
             "solver": {"mode": "tendon"},
             "tendons": {"cables": [{"name": "c", "EA": 2000.0, "diameter": 0.0005, "damping": 0.002,
                                     "nodes": [{"type": "end", "body": "Top", "point": [0, 0, 0]},
                                               {"type": "end", "body": "Load", "point": [0, 0, 0]}]}],
                         "joints": [{"body": "Load", "mu": 0.5}]}}"#;
        let sc = involve_scene::Scene::parse(text, None).unwrap();
        let mut sol = Solver::new(Model::new(&sc, None).unwrap()).unwrap();
        let h = sol.model.h;
        let ctx = Ctx {
            free: vec![0],
            presi: Vec::new(),
            qp: Vec::new(),
            vp: vec![0.0],
            h,
            t1: h,
            gref: Vec::new(),
            mom0: Vec::new(),
        };
        let (v, dv) = (0.5, 1e-6);
        let row = |sol: &mut Solver, v: f64| {
            let (r, jm, ev) = sol.system(&[v, 0.0], &ctx).unwrap();
            assert!(ev.segs[0].p[0] > 0.0, "the cord is taut at the step's end");
            assert!(ev.nf[0] > 0.0, "the cord presses the slide");
            // the span's turn the column leaves out: mu P |du/dq| h, |du/dq| <= 1 / L
            (r[1], jm[2], 0.5 * ev.segs[0].p[0] * h / ev.segs[0].ell[0])
        };
        let (_, col, turn) = row(&mut sol, v);
        let (up, ..) = row(&mut sol, v + dv);
        let (down, ..) = row(&mut sol, v - dv);
        let fd = (up - down) / (2.0 * dv);
        // the difference's own error: the row's curvature over dv, below the turn's term here
        assert!(
            fd.abs() > 100.0 * turn,
            "the bound moves with the rate: {fd}"
        );
        // the derivation at the lay, from the scene's constants (above)
        let (ea, damping, mu, across, down_z) = (2000.0, 0.002, 0.5, 0.2_f64, 0.4_f64);
        let l0 = across.hypot(down_z);
        let (ua, eu) = (down_z / l0, across / l0);
        let want = mu * eu * ea * (h + damping) / l0 * ua;
        // the geometry the step's end has moved from the lay, v h over L0 of the figure, and
        // the turn's term the column leaves out
        let reach = 4.0 * want * v * h / l0 + turn;
        assert!(
            (fd.abs() - want).abs() <= reach,
            "the difference {fd} against its derivation {want}, within {reach}"
        );
        assert!(
            (col - fd).abs() <= turn,
            "the slip row's column {col} against its difference {fd}, the turn's term {turn}"
        );
    }

    /// Rung G.3's guard that the rescue is not silent (ruling 4 of the 1.7.1
    /// batch; attempt 3's verifier found nothing read it): `friction_handover`,
    /// whose run 1.7.0 stopped at the halving's floor and the rescue carries
    /// on, run in a child process with `INVOLVE_TELEMETRY` set (the sink is
    /// one per process, opened from the variable at its first event, as
    /// `tests/floor.rs`'s `solver.stall` test has it).  The child prints its
    /// counters; the test fails where `Counters::rescued` is zero, where the
    /// telemetry has no `solver.rescue` event, where the solved events are
    /// not as many as `rescued`, where an event's step is not the scene's
    /// over `2^HALVINGS` (the rescue acts at the floor and nowhere else), or
    /// where the run stops.  (Its two rescues converge under `newton_tol`,
    /// so neither is in `at_floor`, which counts a rescued step only where
    /// the floor filter accepted it.)
    #[test]
    fn a_rescue_is_counted_and_written_as_a_solver_rescue_event() {
        // the child is told by its telemetry file's name, not by a variable of its own: every
        // `INVOLVE_` variable the sources read is a row of docs/cli.md's table (`docs.rs`)
        const CHILD: &str = "rescue-child-";
        const NAME: &str =
            "solver::tests::a_rescue_is_counted_and_written_as_a_solver_rescue_event";
        let text = include_str!("../../../tests/cases/friction_handover/scene.json");
        let sc = involve_scene::Scene::parse(text, None).unwrap();
        let tel_name = std::env::var_os("INVOLVE_TELEMETRY").map(|p| {
            std::path::PathBuf::from(p)
                .file_name()
                .map(std::ffi::OsStr::to_owned)
        });
        if tel_name
            .flatten()
            .is_some_and(|n| n.to_string_lossy().starts_with(CHILD))
        {
            let r = crate::run(&sc, None, None).unwrap();
            assert!(r.error.is_none(), "{:?}", r.error);
            let c = r.solver.counters;
            println!("counters {} {:e}", c.rescued, r.solver.model.h);
            return;
        }
        // a number field of a telemetry line, the format `crate::telemetry` writes
        let field = |line: &str, key: &str| -> f64 {
            let at = line.find(&format!("\"{key}\": ")).unwrap() + key.len() + 4;
            let rest = &line[at..];
            rest[..rest.find([',', '}']).unwrap()].parse().unwrap()
        };
        let tel = std::env::temp_dir().join(format!("{CHILD}{}.jsonl", std::process::id()));
        let _ = std::fs::remove_file(&tel);
        let child = std::process::Command::new(std::env::current_exe().unwrap())
            .args([NAME, "--exact", "--test-threads", "1", "--nocapture"])
            .env("INVOLVE_TELEMETRY", &tel)
            .output()
            .unwrap();
        assert!(child.status.success(), "{child:?}");
        let out = String::from_utf8(child.stdout).unwrap();
        // the harness's "test NAME ... " shares the line the child prints on
        let line = out
            .split_once("counters ")
            .and_then(|(_, rest)| rest.lines().next())
            .unwrap_or_else(|| panic!("the child printed no counters: {out}"));
        let mut it = line.split(' ');
        let rescued: usize = it.next().unwrap().parse().unwrap();
        let h: f64 = it.next().unwrap().parse().unwrap();
        let text = std::fs::read_to_string(&tel).unwrap();
        let _ = std::fs::remove_file(&tel);
        let events: Vec<&str> = text
            .lines()
            .filter(|l| l.contains("\"name\": \"solver.rescue\""))
            .collect();
        assert!(rescued > 0, "the rescue was not counted");
        assert!(!events.is_empty(), "no solver.rescue event: {text}");
        let solved = events
            .iter()
            .filter(|l| (field(l, "solved") - 1.0).abs() < 0.5)
            .count();
        assert_eq!(solved, rescued, "{events:?}");
        let floor = h / f64::from(1_u32 << HALVINGS);
        for l in &events {
            // the event's step printed shortest round-trip ({:e}), so read back to the bit
            assert!(
                field(l, "h").to_bits() == floor.to_bits(),
                "{l} against the floor's {floor:e}"
            );
            assert!(
                field(l, "passes") >= 1.0 && field(l, "newton") >= 1.0,
                "{l}"
            );
        }
    }

    /// `sc` run to its end with the rescue's arming off (rung H.3,
    /// `Solver::rescue_armed` 0: 1.7.1's rule, the rescue at the floor and
    /// nowhere else), its counters; the run must reach its end and rescue
    /// nothing above the floor.
    fn unarmed(sc: &involve_scene::Scene) -> super::Counters {
        let mut p = crate::run::prepare(sc, None, None).unwrap();
        p.solver_mut().rescue_armed = 0;
        let r = p.run(&mut |_: &Solver, _: bool| {}, &mut |_: &Solver| None);
        assert!(r.error.is_none(), "{:?}", r.error);
        let c = r.solver.counters;
        assert_eq!(c.early, 0, "unarmed, a rescue above the floor: {c:?}");
        c
    }

    /// Rung G.3b's guard: the rescue's third pass (`Rescue::Smooth`) is
    /// counted and written.  `tests/cases/handover_corner`, whose run G.3's
    /// two passes stop at 0.692223 s, run in a child process with
    /// `INVOLVE_TELEMETRY` set, as the test above runs `friction_handover`,
    /// with the rescue's arming off (rung H.3, `Solver::rescue_armed` 0: armed,
    /// the first pass answers every step at depth 1 and none reaches the third)
    /// and 1.25.0's floor (rung AL.6, `Solver::capstan_floor` at
    /// `Floor::Before`: with AL.6's, the case's stalled steps stand at their
    /// floor and the third pass is not reached by any ladder case).
    /// The test fails where the run stops, where `Counters::smoothed` is
    /// zero, where the `solver.rescue` events with `passes` 3 and `solved`
    /// 1 are not as many as `smoothed`, or where `smoothed` is more than
    /// `rescued` (each smoothed step is one of the rescued ones).
    #[test]
    fn a_smoothed_rescue_is_counted_and_written_with_its_third_pass() {
        const CHILD: &str = "smooth-child-";
        const NAME: &str =
            "solver::tests::a_smoothed_rescue_is_counted_and_written_with_its_third_pass";
        let text = include_str!("../../../tests/cases/handover_corner/scene.json");
        let sc = involve_scene::Scene::parse(text, None).unwrap();
        let tel_name = std::env::var_os("INVOLVE_TELEMETRY").map(|p| {
            std::path::PathBuf::from(p)
                .file_name()
                .map(std::ffi::OsStr::to_owned)
        });
        if tel_name
            .flatten()
            .is_some_and(|n| n.to_string_lossy().starts_with(CHILD))
        {
            // unarmed (rung H.3): since the rescue is tried at depth 1 after a rescue, its first
            // pass answers every one of the case's steps and the third pass is not reached; run as
            // 1.7.1 ran it, the third pass is still what carries the case past 0.692223 s
            // and with 1.25.0's floor (rung AL.6, `Solver::capstan_floor` at `Floor::Before`):
            // AL.6's lets the case's stalled steps stand at their floor before any rescue (it
            // rescues 3 steps unarmed, none by the third pass), and no ladder case reaches the
            // third pass with it
            let mut p = crate::run::prepare(&sc, None, None).unwrap();
            p.solver_mut().rescue_armed = 0;
            p.solver_mut().capstan_floor = super::Floor::Before;
            let r = p.run(&mut |_: &Solver, _: bool| {}, &mut |_: &Solver| None);
            assert!(r.error.is_none(), "{:?}", r.error);
            let c = r.solver.counters;
            assert_eq!(c.early, 0, "unarmed, a rescue above the floor: {c:?}");
            println!("counters {} {}", c.rescued, c.smoothed);
            return;
        }
        let tel = std::env::temp_dir().join(format!("{CHILD}{}.jsonl", std::process::id()));
        let _ = std::fs::remove_file(&tel);
        let child = std::process::Command::new(std::env::current_exe().unwrap())
            .args([NAME, "--exact", "--test-threads", "1", "--nocapture"])
            .env("INVOLVE_TELEMETRY", &tel)
            .output()
            .unwrap();
        assert!(child.status.success(), "{child:?}");
        let out = String::from_utf8(child.stdout).unwrap();
        let line = out
            .split_once("counters ")
            .and_then(|(_, rest)| rest.lines().next())
            .unwrap_or_else(|| panic!("the child printed no counters: {out}"));
        let mut it = line.split(' ');
        let rescued: usize = it.next().unwrap().parse().unwrap();
        let smoothed: usize = it.next().unwrap().parse().unwrap();
        let text = std::fs::read_to_string(&tel).unwrap();
        let _ = std::fs::remove_file(&tel);
        let third = text
            .lines()
            .filter(|l| {
                l.contains("\"name\": \"solver.rescue\"")
                    && l.contains("\"passes\": 3")
                    && l.contains("\"solved\": 1")
            })
            .count();
        assert!(smoothed > 0, "the third pass was not counted");
        assert!(
            smoothed <= rescued,
            "{smoothed} smoothed of {rescued} rescued"
        );
        assert_eq!(third, smoothed, "{text}");
    }

    /// Rung H.3's guard (1.7.2, issue 0001's crawl): a solved rescue arms
    /// the run, and an armed run gives a step that fails at `RESCUE_DEPTH`
    /// or deeper to the rescue there, for `RESCUE_ARMED` clock steps.
    /// `tests/cases/handover_corner`, whose handover 1.7.1 crawled through
    /// (every failed clock step halved to the floor and each leaf rescued),
    /// run in a child process with `INVOLVE_TELEMETRY` set, as the tests
    /// above run their cases.  Everything is derived from the scene's step h
    /// and the constants: each `solver.rescue` event's step is h / 2^d to
    /// the bit with d from `RESCUE_DEPTH` to `HALVINGS` (never the clock's
    /// own step); the run's first rescue is at the floor (nothing arms a run
    /// before a rescue); a rescue above the floor starts under
    /// `(RESCUE_ARMED + 1) h` after the solved rescue before it (the rescue's
    /// own clock step and `RESCUE_ARMED` after it); `Counters::early` is the
    /// events above the floor, and not zero.  The same case unarmed
    /// (`rescue_armed` 0, in this process, no telemetry: 1.7.1's rule) has
    /// no rescue above the floor and halves more steps than the armed run.
    #[test]
    #[expect(
        clippy::cast_precision_loss,
        reason = "a halving depth and RESCUE_ARMED, small integers: exact in f64"
    )]
    fn a_solved_rescue_arms_the_run_at_rescue_depth_for_rescue_armed_clock_steps() {
        const CHILD: &str = "armed-child-";
        const NAME: &str = "solver::tests::a_solved_rescue_arms_the_run_at_rescue_depth_for_rescue_armed_clock_steps";
        let text = include_str!("../../../tests/cases/handover_corner/scene.json");
        let sc = involve_scene::Scene::parse(text, None).unwrap();
        let tel_name = std::env::var_os("INVOLVE_TELEMETRY").map(|p| {
            std::path::PathBuf::from(p)
                .file_name()
                .map(std::ffi::OsStr::to_owned)
        });
        if tel_name
            .flatten()
            .is_some_and(|n| n.to_string_lossy().starts_with(CHILD))
        {
            let r = crate::run(&sc, None, None).unwrap();
            assert!(r.error.is_none(), "{:?}", r.error);
            let c = r.solver.counters;
            println!(
                "counters {} {} {} {:e}",
                c.rescued, c.early, c.halvings, r.solver.model.h
            );
            return;
        }
        // a number field of the event's value (a telemetry line's own "t" before it is the
        // telemetry clock's, not the step's)
        let field = |line: &str, key: &str| -> f64 {
            let value = &line[line.find("\"value\": ").unwrap()..];
            let at = value.find(&format!("\"{key}\": ")).unwrap() + key.len() + 4;
            let rest = &value[at..];
            rest[..rest.find([',', '}']).unwrap()].parse().unwrap()
        };
        let tel = std::env::temp_dir().join(format!("{CHILD}{}.jsonl", std::process::id()));
        let _ = std::fs::remove_file(&tel);
        let child = std::process::Command::new(std::env::current_exe().unwrap())
            .args([NAME, "--exact", "--test-threads", "1", "--nocapture"])
            .env("INVOLVE_TELEMETRY", &tel)
            .output()
            .unwrap();
        assert!(child.status.success(), "{child:?}");
        let out = String::from_utf8(child.stdout).unwrap();
        let line = out
            .split_once("counters ")
            .and_then(|(_, rest)| rest.lines().next())
            .unwrap_or_else(|| panic!("the child printed no counters: {out}"));
        let mut it = line.split(' ');
        let mut next = || it.next().unwrap();
        let rescued: usize = next().parse().unwrap();
        let early: usize = next().parse().unwrap();
        let halvings: usize = next().parse().unwrap();
        let h: f64 = next().parse().unwrap();
        let text = std::fs::read_to_string(&tel).unwrap();
        let _ = std::fs::remove_file(&tel);
        let events: Vec<&str> = text
            .lines()
            .filter(|l| l.contains("\"name\": \"solver.rescue\""))
            .collect();
        assert!(
            !events.is_empty(),
            "handover_corner no longer rescues: {text}"
        );
        // each event's depth, its step read back to the bit against h / 2^d
        let depth = |l: &str| -> usize {
            let hl = field(l, "h");
            (RESCUE_DEPTH..=HALVINGS)
                .find(|&d| (h / f64::from(1_u32 << d)).to_bits() == hl.to_bits())
                .unwrap_or_else(|| panic!("{l}: not h / 2^d for d in {RESCUE_DEPTH}..={HALVINGS}"))
        };
        assert_eq!(
            depth(events[0]),
            HALVINGS,
            "the first rescue armed by nothing: {}",
            events[0]
        );
        let mut solved_at: Option<f64> = None;
        let mut above = 0;
        for l in &events {
            let (t, d) = (field(l, "t"), depth(l));
            if d < HALVINGS {
                above += 1;
                let last = solved_at.unwrap_or_else(|| panic!("{l}: above the floor, unarmed"));
                assert!(
                    t - last < (RESCUE_ARMED + 1) as f64 * h,
                    "{l}: {} s after the last solved rescue, armed for {RESCUE_ARMED} clock steps of {h:e} s",
                    t - last
                );
            }
            if (field(l, "solved") - 1.0).abs() < 0.5 {
                solved_at = Some(t);
            }
        }
        assert!(
            early > 0,
            "no rescue above the floor: the arming did not act"
        );
        assert_eq!(early, above, "{events:?}");
        assert!(early <= rescued, "{early} early of {rescued} rescued");
        // 1.7.1's rule on the same case, for the halvings the arming saves
        let c = unarmed(&sc);
        assert!(c.rescued > 0, "unarmed: {c:?}");
        assert!(
            halvings < c.halvings,
            "armed {halvings} halvings, unarmed {}",
            c.halvings
        );
    }

    /// `smooth_max` (rung G.3b): at mu = 0 max(0, z) and its one-sided
    /// slope to the bit, so the exact evaluation is unchanged; for mu > 0
    /// over max(0, z) by at most mu, exactly mu at the corner, and its slope
    /// inside (0, 1).
    #[test]
    fn smooth_max_is_max_at_zero_and_within_mu_of_it() {
        for z in [-3.0, -1e-300, 0.0, -0.0, 1e-300, 2.5, f64::NAN] {
            let (m, w) = smooth_max(z, 0.0);
            assert_eq!(m.to_bits(), z.max(0.0).to_bits(), "{z}");
            assert_eq!(
                w.to_bits(),
                if z > 0.0 { 1.0f64 } else { 0.0 }.to_bits(),
                "{z}"
            );
        }
        for mu in [1e-11, 1e-8, 1.0] {
            let (m, w) = smooth_max(0.0, mu);
            assert!((m - mu).abs() <= 4.0 * f64::EPSILON * mu, "{m} at mu {mu}");
            assert!((w - 0.5).abs() <= f64::EPSILON);
            for z in [-1e3 * mu, -mu, -1e-3 * mu, 1e-3 * mu, mu, 1e3 * mu] {
                let (m, w) = smooth_max(z, mu);
                let e = m - z.max(0.0);
                assert!(
                    e > 0.0 && e <= mu * (1.0 + 4.0 * f64::EPSILON),
                    "{z} {mu}: {e}"
                );
                assert!(w > 0.0 && w < 1.0, "{z} {mu}: {w}");
            }
        }
    }

    /// Rung G.3's guard, the fixed term G.2 traced: the hold rule's jump.  A
    /// cord (EA 2000 N) from a post at the origin over a frictionless via
    /// on a post 0.2 m below to a third 0.2 m below that, laid `slack` =
    /// 2 mm slack, which the lay shares in proportion: both rest lengths
    /// `L = 0.2 (1 + slack / 0.4)` m, the via's material coordinate `L`.
    /// Slid by `d = slack / 2` toward the bottom, the lower segment's rest
    /// length is its 0.2 m route (its strain 0) and the upper one is slack,
    /// the cord running over the node at `ds = d` a step.  One double of
    /// `s` either side of that: on the slack side both segments carry
    /// nothing and the node holds (`hold_row`), its row `ds / gam`; on the
    /// taut side the capstan law, `P1 + cd ds` (sliding toward the upper
    /// segment: `-(P0 - P1 - cd ds)` with `P0 = 0`), `cd = NODE_DRAG / h`.
    /// So the first solve's row jumps by `ds (1 / gam - cd)` less the taut
    /// side's `P1`, `gam = min(L0) / EA` = 0.2 m / 2000 N: `slack / 2 (EA /
    /// span - NODE_DRAG / h)` = 1e-3 m (1e4 - 1e-3) N/m = 9.999999 N, 10.0 N
    /// at h = 1e-4 s (`NODE_DRAG` 1e-7 N s/m; G.3 attempt 4, after attempt
    /// 3's verifier found a stale 9.98 here), where G.2 measured 115 N at
    /// `friction_handover`'s stall.  The
    /// rescue's first pass (`Rescue::Slide`) has the capstan law on both
    /// sides: its row moves by the taut side's `P1`, the drag's `cd` times
    /// the two doubles' difference in `ds`, and the row's own arithmetic
    /// (one double of `ds` over `gam`), nothing more.
    #[test]
    fn the_rescues_first_pass_has_no_hold_rule_jump_where_a_segment_crosses_slack() {
        let (ea, slack, span) = (2000.0, 2e-3, 0.2);
        let text = format!(
            r#"{{"involve_scene": 3,
             "bodies": [{{"name": "Top", "kind": "fixed", "position": [0, 0, 0]}},
                        {{"name": "Mid", "kind": "fixed", "position": [0, 0, -{span}]}},
                        {{"name": "Low", "kind": "fixed", "position": [0, 0, -{low}]}}],
             "solver": {{"mode": "tendon"}},
             "tendons": {{"cables": [{{"name": "c", "EA": {ea}, "diameter": 0.0005, "slack": {slack},
                                     "nodes": [{{"type": "end", "body": "Top", "point": [0, 0, 0]}},
                                               {{"type": "via", "body": "Mid", "point": [0, 0, 0]}},
                                               {{"type": "end", "body": "Low", "point": [0, 0, 0]}}]}}]}}}}"#,
            low = 2.0 * span
        );
        let sc = involve_scene::Scene::parse(&text, None).unwrap();
        let mut sol = Solver::new(Model::new(&sc, None).unwrap()).unwrap();
        let h = sol.model.h;
        let ctx = Ctx {
            free: Vec::new(),
            presi: Vec::new(),
            qp: Vec::new(),
            vp: Vec::new(),
            h,
            t1: h,
            gref: Vec::new(),
            mom0: Vec::new(),
        };
        // the lay, from the scene's constants
        let l = span * (1.0 + slack / (2.0 * span));
        assert!(
            (sol.s[0] - l).abs() <= 4.0 * ulp(l),
            "{} against {l}",
            sol.s[0]
        );
        // the via's coordinate where the lower segment's rest length is its route
        let corner = 2.0 * l - span;
        let (slack_side, taut_side) = (corner - ulp(corner), corner + ulp(corner));
        let row = |sol: &mut Solver, s: f64| {
            let (r, _, ev) = sol.system(&[s], &ctx).unwrap();
            (
                r[0],
                ev.segs[0].p.clone(),
                ev.segs[0].eps.clone(),
                ev.segs[0].l0.clone(),
            )
        };
        let (r_slack, p_slack, eps_slack, _) = row(&mut sol, slack_side);
        let (r_taut, p_taut, _, l0) = row(&mut sol, taut_side);
        assert!(p_slack.iter().all(|&p| p == 0.0), "{p_slack:?}");
        assert!(eps_slack.iter().all(|&e| e < 0.0), "{eps_slack:?}");
        assert!(p_taut[0] == 0.0 && p_taut[1] > 0.0, "{p_taut:?}");
        let ds = corner - sol.s[0];
        let gam = l0[0].min(l0[1]) / ea;
        let cd = NODE_DRAG / h;
        let jump = ds * (1.0 / gam - cd);
        assert!((jump - slack / 2.0 * (ea / span - cd)).abs() <= 1e-6 * jump);
        // the figure the doc quotes, 10.0 N to its three digits, held to the constants it comes
        // from (G.3 attempt 4: attempt 3's doc had a stale 9.98 N beside a right assertion)
        assert!((jump - 10.0).abs() < 0.05, "the doc's 10.0 N is {jump} N");
        // the two sides' ds differ by two doubles of s, which the held row reads over gam
        let roundoff = 2.0 * ulp(corner) / gam + 16.0 * ulp(jump);
        assert!(
            ((r_slack - r_taut) - (jump - p_taut[1])).abs() <= roundoff,
            "the first solve's row jumps {} N, its derivation {jump} N less P1 {}",
            r_slack - r_taut,
            p_taut[1]
        );
        sol.rescue = Rescue::Slide;
        let (s_slack, ..) = row(&mut sol, slack_side);
        let (s_taut, ..) = row(&mut sol, taut_side);
        sol.rescue = Rescue::Off;
        // the row's own arithmetic, `(ds - (ds + gam a)) / gam`: one double of ds over gam
        let within = p_taut[1] + 2.0 * cd * ulp(corner) + 4.0 * ulp(ds) / gam;
        assert!(
            (s_slack - s_taut).abs() <= within,
            "the rescue's row moves {} N across the corner, within {within}",
            s_slack - s_taut
        );
        assert!(
            (s_slack - cd * ds).abs() <= 4.0 * ulp(ds) / gam,
            "{s_slack} against cd ds"
        );
    }

    /// A 0.2 kg slide 0.2 m below the origin, down its axis, on a spring
    /// (k 500 N/m, c `c` N s/m, `preload` N) to the world's point 0.1 m to
    /// its side (an oblique spring: it pulls across the slide as well as
    /// along it), the slide's joint at `mu` against the world (none at 0),
    /// and the cord a scene's tendons need, between two fixed bodies (rung
    /// E.2).
    fn sprung(c: f64, preload: f64, mu: f64) -> Solver {
        let joints = if mu > 0.0 {
            format!(r#", "joints": [{{"body": "Load", "mu": {mu}}}]"#)
        } else {
            String::new()
        };
        let text = format!(
            r#"{{"involve_scene": 3,
             "bodies": [{{"name": "Top", "kind": "fixed"}},
                        {{"name": "Post", "kind": "fixed", "position": [0, 0.05, 0]}},
                        {{"name": "Load", "kind": "slide", "position": [0, 0, -0.2], "mass": 0.2, "axis": [0, 0, -1]}}],
             "solver": {{"mode": "tendon"}},
             "tendons": {{"cables": [{{"name": "c", "EA": 2000.0, "diameter": 0.0005,
                                     "nodes": [{{"type": "end", "body": "Top", "point": [0, 0, 0]}},
                                               {{"type": "end", "body": "Post", "point": [0, 0, 0]}}]}}],
                         "springs": [{{"name": "s", "body_a": "Load", "point_a": [0, 0, 0],
                                       "point_b": [0.1, 0, 0], "stiffness": 500, "damping": {c},
                                       "preload": {preload}}}]{joints}}}}}"#
        );
        let sc = involve_scene::Scene::parse(&text, None).unwrap();
        Solver::new(Model::new(&sc, None).unwrap()).unwrap()
    }

    /// The step's context for the one free slide, from rest.
    fn slide_ctx(h: f64) -> Ctx {
        Ctx {
            free: vec![0],
            presi: Vec::new(),
            qp: Vec::new(),
            vp: vec![0.0],
            h,
            t1: h,
            gref: Vec::new(),
            mom0: Vec::new(),
        }
    }

    /// Rung E.2's law, at a step's end: the spring's force is k (L - L0) + c
    /// (L - `L_lay`) / h along the line from the slide's point to the world's
    /// (u), its stored energy k (L - L0)^2 / 2, and the slide's momentum row's
    /// column on its rate is m / h + h (k + c / h) G^2 (G = dL/dq = -u . a), the
    /// Gauss-Newton Jacobian, held to the central difference of the row less
    /// the geometric stiffness it leaves out, h P (1 - (u . a)^2) / L (the
    /// line's turn as the slide moves across it).  Every figure is computed
    /// from the scene's constants: L0 = `L_lay` - preload / k.
    #[test]
    #[expect(
        clippy::many_single_char_names,
        reason = "the law's quantities, named as in the doc"
    )]
    fn a_springs_force_energy_and_stiffness_are_its_law() {
        let (k, c, preload, m) = (500.0, 2.0, 3.0, 0.2);
        let mut sol = sprung(c, preload, 0.0);
        let h = sol.model.h;
        let ctx = slide_ctx(h);
        let l_lay = 0.1_f64.hypot(0.2);
        let l0 = l_lay - preload / k;
        assert!((sol.model.springs[0].l0 - l0).abs() <= 4.0 * f64::EPSILON * l_lay);
        let v = 0.3;
        let (r, jm, ev) = sol.system(&[v], &ctx).unwrap();
        // the slide at q = h v down: its point (0, 0, -0.2 - h v), the spring's other end (0.1, 0, 0)
        let d = [0.1, 0.0, 0.2 + h * v];
        let l = (d[0] * d[0] + d[2] * d[2]).sqrt();
        let ua = -d[2] / l; // u . a, a = (0, 0, -1)
        let p = k * (l - l0) + c * (l - l_lay) / h;
        let se = &ev.springs[0];
        assert!(
            (se.len - l).abs() <= 4.0 * f64::EPSILON * l,
            "{} {l}",
            se.len
        );
        assert!((se.p - p).abs() <= 1e-9 * p.abs(), "{} {p}", se.p);
        // G = dL/dq = u . (0 - a): the slide's point moves along a, away from u's end when u . a < 0
        assert!(
            (se.g[0] + ua).abs() <= 1e-15,
            "G = -u . a: {} {ua}",
            se.g[0]
        );
        let u_want = k * (l - l0) * (l - l0) / 2.0;
        assert!((ev.u - u_want).abs() <= 1e-12 * u_want, "{} {u_want}", ev.u);
        // the force on the slide's body: P along u, toward the world's point when stretched
        assert!((ev.f3[2][0] - p * d[0] / l).abs() <= 1e-12 * p.abs());
        // the row and its Jacobian
        let dv = 1e-6;
        let fd = (sol.system(&[v + dv], &ctx).unwrap().0[0]
            - sol.system(&[v - dv], &ctx).unwrap().0[0])
            / (2.0 * dv);
        let gn = m / h + h * (k + c / h) * ua * ua;
        let geometric = h * p * (1.0 - ua * ua) / l;
        assert!((jm[0] - gn).abs() <= 1e-9 * gn, "{} {gn}", jm[0]);
        assert!(
            (fd - (gn + geometric)).abs() <= 1e-6 * gn,
            "the row's difference {fd} against {gn} + {geometric}"
        );
        // and the row itself: m v / h less gravity's and the spring's pull, P u, along the axis
        let q = m * v / h - (m * 9.81 + p * ua);
        assert!((r[0] - q).abs() <= 1e-9 * q.abs().max(1.0), "{} {q}", r[0]);
    }

    /// Rung E.2's booking: a committed step books the spring's damper as c
    /// (L1 - `L_lay`)^2 / h in `damp`, never negative, and its stored energy
    /// in `elastic`; the record's identity holds.
    #[test]
    #[expect(
        clippy::many_single_char_names,
        reason = "the law's quantities, named as in the doc"
    )]
    fn a_springs_damper_books_its_work_a_step() {
        let (k, c) = (500.0, 2.0);
        let mut sol = sprung(c, 3.0, 0.0);
        let h = sol.model.h;
        let l_lay = sol.spring_len[0];
        sol.step(h, h, 0).unwrap();
        let l1 = sol.last.springs[0].len;
        let want = c * (l1 - l_lay) * (l1 - l_lay) / h;
        assert!(want > 0.0, "the slide moved in the step");
        assert!(
            (sol.e_damp - want).abs() <= 1e-12 * want,
            "{} {want}",
            sol.e_damp
        );
        let x = l1 - sol.model.springs[0].l0;
        let e = sol.energy();
        assert!((e[5] - k * x * x / 2.0).abs() <= 1e-12 * e[5]);
    }

    /// A 0.2 kg slide at the origin, down its axis (no gravity), on the force
    /// law `law` (its kind's fields, `"kind"` among them) from its point to
    /// the world's point `pb`, the slide's joint at `mu` against the world
    /// (none at 0), and the cord a scene's tendons need, between two fixed
    /// bodies (rung AD.3).
    fn pulled(law: &str, pb: [f64; 3], mu: f64) -> Solver {
        let joints = if mu > 0.0 {
            format!(r#", "joints": [{{"body": "Load", "mu": {mu}}}]"#)
        } else {
            String::new()
        };
        let text = format!(
            r#"{{"involve_scene": 16,
             "bodies": [{{"name": "Top", "kind": "fixed"}},
                        {{"name": "Post", "kind": "fixed", "position": [0, 0.05, 0]}},
                        {{"name": "Load", "kind": "slide", "mass": 0.2, "axis": [0, 0, -1]}}],
             "scenario": {{"gravity": [0, 0, 0]}},
             "solver": {{"mode": "tendon"}},
             "tendons": {{"cables": [{{"name": "c", "EA": 2000.0, "diameter": 0.0005,
                                     "nodes": [{{"type": "end", "body": "Top", "point": [0, 0, 0]}},
                                               {{"type": "end", "body": "Post", "point": [0, 0, 0]}}]}}],
                         "forces": [{{"name": "f", "body_a": "Load", "point_a": [0, 0, 0],
                                      "point_b": [{}, {}, {}], {law}}}]{joints}}}}}"#,
            pb[0], pb[1], pb[2]
        );
        let sc = involve_scene::Scene::parse(&text, None).unwrap();
        sc.validate().unwrap();
        Solver::new(Model::new(&sc, None).unwrap()).unwrap()
    }

    /// The ladder's magnet (`magnet_latch`'s F0 = 12.5 N, g0 = 4 mm) and
    /// AD.0-derive's table (section 3.1: (0, 8), (1 mm, 4), (3 mm, 1), (6 mm,
    /// 0)), as a scene gives them.
    const CLOSED: &str = r#""kind": "magnet", "F0": 12.5, "g0": 0.004"#;
    const TABLE: &str =
        r#""kind": "magnet", "table": [[0, 8], [0.001, 4], [0.003, 1], [0.006, 0]]"#;

    /// The slide's rate that puts a law laid at `l_lay` along its axis at
    /// the length `l` at the step's end (q = h v, dL/dq = 1).
    fn rate_to(sol: &Solver, l_lay: f64, l: f64) -> f64 {
        (l - l_lay) / sol.model.h
    }

    /// Rung AD.3 (AD.0-derive's section 3.1): a magnet's pull P, as the step
    /// evaluates it, is the slope of the potential the step books in
    /// `elastic` (`Eval::u`): the central difference of u over the gap at
    /// L +- delta, divided by the gaps the step itself computed, equals P to
    /// the difference's own error, for the closed form and the table.  The
    /// error is the truncation |F''| delta^2 / 6 (the closed form's F'' = 6
    /// F / (g0 + L)^2, so F delta^2 / (g0 + L)^2; none on a table's piece,
    /// where U is quadratic) plus the rounding, 4 eps (|u| + P L) / delta (u's
    /// and the two gaps' last bits over the difference's width), delta the
    /// width that balances the two (closed) or 1 um (a table's pieces are a
    /// millimetre or more).  Each P is held to its law at the step's gap,
    /// computed from the scene's numbers, and u to its potential: F0 g0 L /
    /// (g0 + L), or the table's trapezoids to the row and the piece's
    /// quadratic.  The magnet laid at 1 mm (`magnet_latch`'s seat), the gaps
    /// read on either side of it and past the table's end.
    #[test]
    fn a_magnets_pull_is_its_potentials_slope() {
        /// A magnet's (pull, potential) at a gap, as derived.
        type Law<'a> = dyn Fn(f64) -> (f64, f64) + 'a;
        let (f0, g0, l_lay) = (12.5_f64, 0.004_f64, 0.001_f64);
        let eps = f64::EPSILON;
        let closed = |l: f64| (f0 * (g0 / (g0 + l)).powi(2), f0 * g0 * l / (g0 + l));
        let rows = [[0.0, 8.0], [0.001, 4.0], [0.003, 1.0], [0.006, 0.0]];
        let table = |l: f64| {
            let mut u = 0.0;
            for w in rows.windows(2) {
                let d = w[1][0] - w[0][0];
                let slope = (w[1][1] - w[0][1]) / d;
                if l <= w[1][0] {
                    let x = l - w[0][0];
                    return (w[0][1] + slope * x, u + w[0][1] * x + slope * x * x / 2.0);
                }
                u += d * (w[0][1] + w[1][1]) / 2.0;
            }
            (0.0, u)
        };
        let cases: [(&str, &Law<'_>, &[f64]); 2] = [
            (CLOSED, &closed, &[0.0005, 0.001, 0.002, 0.004, 0.01]),
            (TABLE, &table, &[0.0005, 0.002, 0.0045, 0.008]),
        ];
        for (law, want, gaps) in cases {
            let mut sol = pulled(law, [0.0, 0.0, l_lay], 0.0);
            let ctx = slide_ctx(sol.model.h);
            let at = |sol: &mut Solver, l: f64| {
                let v = rate_to(sol, l_lay, l);
                let ev = sol.system(&[v], &ctx).unwrap().2;
                (ev.forces[0].len, ev.forces[0].p, ev.u)
            };
            for &l in gaps {
                let (len, p, u) = at(&mut sol, l);
                let (pw, uw) = want(len);
                assert!(
                    (p - pw).abs() <= 4.0 * eps * pw,
                    "{law} at {len} m: P {p} against its law {pw}"
                );
                assert!(
                    (u - uw).abs() <= 4.0 * eps * uw,
                    "{law} at {len} m: u {u} against its potential {uw}"
                );
                let (delta, trunc) = if law == CLOSED {
                    let d = (eps * (u + p * len) * (g0 + len).powi(2) / p).cbrt();
                    (d, p * d * d / (g0 + len).powi(2))
                } else {
                    (1e-6, 0.0)
                };
                let (lp, _, up) = at(&mut sol, l + delta);
                let (lm, _, um) = at(&mut sol, l - delta);
                let slope = (up - um) / (lp - lm);
                let tol = trunc + 4.0 * eps * (u + p * len) / delta;
                assert!(
                    (slope - p).abs() <= tol,
                    "{law} at {len} m: dU/dL {slope} against P {p} (tolerance {tol:e})"
                );
                println!(
                    "{law} at {len:.4} m: P {p:.10} N, dU/dL {slope:.10} N, |diff| {:.2e} <= {tol:.2e}",
                    (slope - p).abs()
                );
            }
        }
    }

    /// Rung AD.3: each law's Jacobian block, the slide's momentum row's
    /// column on its rate m / h + h kk G^2 (G = dL/dq = 1: the law along the
    /// axis, so no geometric stiffness), kk the law's dP/dL at the step: a
    /// magnet's slope dF/dg (the closed form's -2 F / (g0 + L), the table's
    /// piece's (`F_(i+1)` - `F_i`) / (`g_(i+1)` - `g_i`)), a damper's c / h.  Held to
    /// the derivation from the scene's numbers to the rounding, and to the
    /// central difference of the row at v +- dv, dv = delta / h, to the
    /// difference's error: h |F'''| delta^2 / 6 (the closed form's |F'''| =
    /// 24 F / (g0 + L)^3; none on a table's piece or a damper, the row
    /// linear in v there) plus 4 eps (m |v| / h + |P| + |r|) / dv, the row's
    /// terms' last bits over the difference's width.
    #[test]
    #[expect(
        clippy::many_single_char_names,
        reason = "the law's quantities, named as in the doc"
    )]
    fn each_force_laws_jacobian_block_is_its_central_difference() {
        let (f0, g0, c, m, l_lay) = (12.5_f64, 0.004_f64, 0.5_f64, 0.2_f64, 0.001_f64);
        let eps = f64::EPSILON;
        let damper = format!(r#""kind": "damper", "damping": {c}"#);
        for (law, l) in [(CLOSED, 0.002), (TABLE, 0.002), (damper.as_str(), 0.0015)] {
            let mut sol = pulled(law, [0.0, 0.0, l_lay], 0.0);
            let h = sol.model.h;
            let ctx = slide_ctx(h);
            let v = rate_to(&sol, l_lay, l);
            let (r, jm, ev) = sol.system(&[v], &ctx).unwrap();
            let fe = &ev.forces[0];
            assert!((fe.g[0] - 1.0).abs() <= 4.0 * eps, "G = 1: {}", fe.g[0]);
            let (kk, third) = if law == CLOSED {
                let f = f0 * (g0 / (g0 + fe.len)).powi(2);
                (-2.0 * f / (g0 + fe.len), 24.0 * f / (g0 + fe.len).powi(3))
            } else if law == TABLE {
                ((1.0 - 4.0) / (0.003 - 0.001), 0.0)
            } else {
                (c / h, 0.0)
            };
            assert!(
                (fe.kk - kk).abs() <= 4.0 * eps * kk.abs(),
                "{law}: kk {} against {kk}",
                fe.kk
            );
            let col = m / h + h * kk;
            assert!(
                (jm[0] - col).abs() <= 4.0 * eps * (m / h + h * kk.abs()),
                "{law}: the column {} against m / h + h kk = {col}",
                jm[0]
            );
            let delta = 1e-8;
            let dv = delta / h;
            let row = |sol: &mut Solver, v: f64| sol.system(&[v], &ctx).unwrap().0[0];
            let fd = (row(&mut sol, v + dv) - row(&mut sol, v - dv)) / (2.0 * dv);
            let tol = h * third * delta * delta / 6.0
                + 4.0 * eps * (m * v.abs() / h + fe.p.abs() + r[0].abs()) / dv;
            assert!(
                (fd - jm[0]).abs() <= tol,
                "{law}: the row's difference {fd} against the column {} (tolerance {tol:e})",
                jm[0]
            );
            println!(
                "{law}: kk {kk:.6e} N/m, column {:.10e}, difference {fd:.10e}, |diff| {:.2e} <= {tol:.2e}",
                jm[0],
                (fd - jm[0]).abs()
            );
        }
    }

    /// Rung AD.3 (AD.0-derive's section 3.2): a damper's work a step, as
    /// `commit` books it in `damp`, is c (L1 - `L_c`)^2 / h, never negative:
    /// `damper_terminal`'s part (0.05 kg, c = 0.5 N s/m, the line 1 m up from
    /// it) falling from rest, each of its first 400 steps' `damp` against c
    /// dL^2 / h from the step's own committed lengths, to the sum's rounding
    /// (2 eps of the account and the step's share), and the damper's force
    /// the step's c dL / h, a pull while the line opens.  Nothing goes to
    /// `elastic` (a damper stores nothing): the cord's u is the whole of it,
    /// unchanged.
    #[test]
    #[expect(
        clippy::float_cmp,
        reason = "a damper adds nothing to elastic: to the bit"
    )]
    fn a_dampers_work_a_step_is_c_dl2_over_h_never_negative() {
        let c = 0.5;
        let text = format!(
            r#"{{"involve_scene": 16,
             "bodies": [{{"name": "Frame", "kind": "fixed"}},
                        {{"name": "Anchor", "kind": "fixed", "position": [0, 0.5, 0]}},
                        {{"name": "Part", "kind": "slide", "axis": [0, 0, -1], "mass": 0.05}}],
             "scenario": {{"gravity": [0, 0, -9.81]}},
             "solver": {{"mode": "tendon"}},
             "tendons": {{"cables": [{{"name": "tie", "EA": 2000, "diameter": 0.001, "slack": 0.05,
                                     "nodes": [{{"type": "end", "body": "Frame", "point": [0, 0, 0.1]}},
                                               {{"type": "end", "body": "Anchor", "point": [0, 0, 0.1]}}]}}],
                         "forces": [{{"kind": "damper", "name": "air", "body_a": "Part",
                                      "point_a": [0, 0, 0], "body_b": "Frame", "point_b": [0, 0, 1],
                                      "damping": {c}}}],
                         "settings": {{"step": 0.0005}}}}}}"#
        );
        let sc = involve_scene::Scene::parse(&text, None).unwrap();
        let mut sol = Solver::new(Model::new(&sc, None).unwrap()).unwrap();
        let h = sol.model.h;
        let u0 = sol.energy()[5];
        let eps = f64::EPSILON;
        let mut least = f64::INFINITY;
        for n in 1..=400_u32 {
            let (lc, e0) = (sol.force_len[0], sol.e_damp);
            sol.step(h, f64::from(n) * h, 0).unwrap();
            assert_eq!(sol.counters.steps, n as usize, "no halving");
            let fe = &sol.last.forces[0];
            let dl = fe.len - lc;
            let work = sol.e_damp - e0;
            let want = c * dl * dl / h;
            assert!(
                (work - want).abs() <= 2.0 * eps * (sol.e_damp + want),
                "step {n}: damp booked {work:e} J against c dL^2 / h = {want:e} J"
            );
            assert!(
                work >= 0.0 && dl > 0.0,
                "step {n}: {work:e} J over {dl:e} m"
            );
            assert!(
                (fe.p - c * dl / h).abs() <= 4.0 * eps * fe.p,
                "step {n}: P {}",
                fe.p
            );
            assert!(sol.energy()[5] == u0, "step {n}: elastic moved");
            least = least.min(work);
        }
        println!(
            "damper: 400 steps, damp {:.6e} J, the least step's {least:.3e} J",
            sol.e_damp
        );
    }

    /// Rung AD.3 with rung E.1's guard: a force law pulling across a rough
    /// slide presses it as a spring does, so the friction's bound mu
    /// |`f_perp`| has the law's pull across the axis in it: the magnet laid
    /// 2 mm to the slide's side, its pull F(L) along u, |`f_perp`| = P sqrt(1 -
    /// (u . a)^2) (no gravity, no cord on the body), and the body's force
    /// (`Eval::f3`, which the hinge thrust and the joint reactions read) the
    /// same pull: the bound computed from the scene's numbers at the step's
    /// gap.
    #[test]
    fn a_force_law_across_a_rough_slide_moves_its_friction_bound() {
        let (f0, g0, mu) = (12.5_f64, 0.004_f64, 0.5_f64);
        let mut sol = pulled(CLOSED, [0.002, 0.0, 0.0], mu);
        let h = sol.model.h;
        let ctx = slide_ctx(h);
        let v = 0.5;
        let ev = sol.system(&[v, 0.0], &ctx).unwrap().2;
        let fe = &ev.forces[0];
        // the slide's point (0, 0, -h v), the world's (0.002, 0, 0)
        let l = 0.002_f64.hypot(h * v);
        let p = f0 * (g0 / (g0 + l)).powi(2);
        let across = 0.002 / l;
        assert!((fe.len - l).abs() <= 4.0 * f64::EPSILON * l);
        let bound = mu * p * across;
        assert!(
            (ev.nf[0] - bound).abs() <= 1e-12 * bound,
            "the bound is the magnet's pull across the axis: {} {bound}",
            ev.nf[0]
        );
        assert!((ev.f3[2][0] - p * across).abs() <= 1e-12 * p);
    }

    /// Rung AD.3 (AD.2's verify, note 2): a magnet or a damper laid with its
    /// two ends at one point has no line to act along (a magnet's gap of 0
    /// is its two faces together, which its law cannot hold apart), refused
    /// by name at the lay, as a spring is.
    #[test]
    fn a_force_law_laid_at_one_point_is_refused_by_name() {
        for law in [CLOSED, TABLE, r#""kind": "damper", "damping": 0.5"#] {
            let text = format!(
                r#"{{"involve_scene": 16,
                 "bodies": [{{"name": "Top", "kind": "fixed"}},
                            {{"name": "Post", "kind": "fixed", "position": [0, 0.05, 0]}},
                            {{"name": "Load", "kind": "slide", "mass": 0.2, "axis": [0, 0, -1]}}],
                 "solver": {{"mode": "tendon"}},
                 "tendons": {{"cables": [{{"name": "c", "EA": 2000.0, "diameter": 0.0005,
                                         "nodes": [{{"type": "end", "body": "Top", "point": [0, 0, 0]}},
                                                   {{"type": "end", "body": "Post", "point": [0, 0, 0]}}]}}],
                             "forces": [{{"name": "catch", "body_a": "Load", "point_a": [0, 0, 0],
                                          "point_b": [0, 0, 0], {law}}}]}}}}"#
            );
            let sc = involve_scene::Scene::parse(&text, None).unwrap();
            sc.validate().unwrap();
            let e = match Solver::new(Model::new(&sc, None).unwrap()) {
                Err(crate::Error::Scene(e)) => e,
                Err(e) => panic!("{e}"),
                Ok(_) => panic!("{law}: laid at one point and built"),
            };
            assert_eq!(
                e,
                "tendons.forces[0](catch): expected a force law whose two ends are apart at the \
                 lay; found force law catch: laid with its two ends at one point (no line to act \
                 along); adjust: move `point_a` or `point_b` (or a body's position) so the ends \
                 are apart at the scene's pose"
            );
        }
    }

    /// A bumper's fields as a scene gives them (rung AD.4): `bumper_settle`'s
    /// k = 1000 N/m and c = 20 N s/m, its free length given by `lay`
    /// (`"rest_length": L0` or `"preload": p`).
    fn bumper(lay: &str) -> String {
        format!(r#""kind": "bumper", "stiffness": 1000, "damping": 20, {lay}"#)
    }

    /// Rung AD.4 (AD.0-derive's section 3.3): a bumper's force, as the step
    /// evaluates it, is 0 at L >= L0 (open: no force, no stiffness, nothing
    /// stored) and the spring's k (L - L0) + c dL/dt below it, dL/dt the
    /// step's (L - `L_c`) / h, while that is a push: the bumper laid just
    /// touching (`rest_length` its laid length, 10 mm, so `L_c` = L0) on the
    /// slide's axis and read at lengths either side of L0 (L0 itself open:
    /// x = 0 is the gate's open side, where the law is 0 from both sides).
    /// Below L0 the step's own length gives the law, P against k x + c (L -
    /// `L_c`) / h to the rounding, kk = k + c / h, the elastic k x^2 / 2 on
    /// top of what the open bumper's evaluation stores (the cord's), and the
    /// damping share c (L - `L_c`) / h that `commit` books.
    #[test]
    fn a_bumper_is_zero_open_and_the_spring_s_law_closed() {
        let (k, c, l0) = (1000.0_f64, 20.0_f64, 0.01_f64);
        let eps = f64::EPSILON;
        let mut sol = pulled(
            &bumper(&format!(r#""rest_length": {l0}"#)),
            [0.0, 0.0, l0],
            0.0,
        );
        let h = sol.model.h;
        let ctx = slide_ctx(h);
        let mut at = |l: f64| {
            let v = rate_to(&sol, l0, l);
            sol.system(&[v], &ctx).unwrap().2
        };
        let u_open = at(l0 + 0.001).u;
        for l in [l0 + 0.001, l0 + 1e-7, l0] {
            let ev = at(l);
            let fe = &ev.forces[0];
            assert!(fe.len >= l0, "{l}: {} open", fe.len);
            assert!(
                fe.p == 0.0 && fe.kk == 0.0 && fe.damp == 0.0,
                "open at {} m: P {}, kk {}, damp {}",
                fe.len,
                fe.p,
                fe.kk,
                fe.damp
            );
            assert!(
                (ev.u - u_open).abs() <= 4.0 * eps * u_open.abs(),
                "{}: stores nothing open",
                fe.len
            );
        }
        for l in [l0 - 1e-7, l0 - 1e-4, l0 - 0.001, l0 - 0.003] {
            let ev = at(l);
            let fe = &ev.forces[0];
            let x = fe.len - l0;
            let rate = c * (fe.len - l0) / h;
            let law = k * x + rate;
            assert!(x < 0.0 && law < 0.0, "{l}: closed and pushing");
            assert!(
                (fe.p - law).abs() <= 4.0 * eps * (k * x.abs() + rate.abs()),
                "closed at {} m: P {} against k x + c dL/dt = {law}",
                fe.len,
                fe.p
            );
            assert!(
                (fe.kk - (k + c / h)).abs() <= 4.0 * eps * (k + c / h),
                "kk {}",
                fe.kk
            );
            assert!((fe.damp - rate).abs() <= 4.0 * eps * rate.abs());
            let stored = ev.u - u_open;
            assert!(
                (stored - k * x * x / 2.0).abs() <= 4.0 * eps * (u_open.abs() + k * x * x),
                "{}: elastic {stored:e} against k x^2 / 2 = {:e}",
                fe.len,
                k * x * x / 2.0
            );
            println!(
                "bumper closed at L - L0 = {x:.3e} m: P {:.10e} N, k x + c dL/dt {law:.10e} N, \
                 elastic {stored:.4e} J",
                fe.p
            );
        }
    }

    /// Rung AD.4 (AD.0-derive's section 3.3, the owner's ruling 7 (a)): on a
    /// fast rebound the clamp keeps P <= 0 and the damping work booked is
    /// still never negative.  A 0.2 kg slide (no gravity) laid on a bumper
    /// preloaded 1 N (k = 1000 N/m, c = 20 N s/m: L0 = `L_lay` + 1 mm) is
    /// pushed out: as the bumper opens, its damper c dL/dt grows past the
    /// spring's k (L0 - L) before L reaches L0 (the ratio c / k = 20 ms
    /// against the opening's own time), where the unclamped law would pull
    /// the slide back.  At every one of 200 steps P <= 0; the step's `damp`
    /// is its share times L - `L_c`: c dL^2 / h while engaged, k (L0 - L) dL
    /// clamped (dL > 0 there, AD.0-derive's proof), 0 open, each >= 0, to the
    /// sum's rounding; the clamped steps are counted and must be some (the
    /// case reaches the clamp), and the slide leaves the bumper open.
    #[test]
    fn a_bumpers_clamp_keeps_it_from_pulling_on_a_fast_rebound() {
        let (k, c, preload, l_lay) = (1000.0_f64, 20.0_f64, 1.0_f64, 0.01_f64);
        let l0 = l_lay + preload / k;
        let eps = f64::EPSILON;
        // the slide's axis is -z and the bumper's world point above it: L = L_lay + q, so the
        // preload's push opens it as q grows
        let mut sol = pulled(
            &bumper(&format!(r#""preload": {preload}"#)),
            [0.0, 0.0, l_lay],
            0.0,
        );
        let h = 0.0005;
        let (mut clamped, mut engaged, mut open) = (0_u32, 0_u32, 0_u32);
        for n in 1..=200_u32 {
            let (lc, e0) = (sol.force_len[0], sol.e_damp);
            sol.step(h, f64::from(n) * h, 0).unwrap();
            assert_eq!(sol.counters.halvings, 0, "step {n}: no halving");
            let fe = &sol.last.forces[0];
            let (dl, x) = (fe.len - lc, fe.len - l0);
            let work = sol.e_damp - e0;
            assert!(fe.p <= 0.0, "step {n}: P {} pulls", fe.p);
            let want = if x >= 0.0 {
                open += 1;
                0.0
            } else if fe.p == 0.0 {
                clamped += 1;
                assert!(dl > 0.0, "step {n}: clamped while closing");
                -k * x * dl
            } else {
                engaged += 1;
                c * dl * dl / h
            };
            assert!(
                (work - want).abs() <= 2.0 * eps * (sol.e_damp + want) && work >= 0.0,
                "step {n}: damp booked {work:e} J against {want:e} J"
            );
            if x < 0.0 && fe.p == 0.0 && clamped == 1 {
                println!(
                    "step {n}, the first clamped: L0 - L = {:.4e} m, dL / h = {:.4e} m/s: k x + c dL/dt = \
                     {:.4e} N >= 0, booked {work:.4e} J",
                    -x,
                    dl / h,
                    k * x + c * dl / h
                );
            }
        }
        println!(
            "bumper rebound: {engaged} steps engaged, {clamped} clamped, {open} open, damp {:.6e} J",
            sol.e_damp
        );
        assert!(clamped > 0, "the rebound reaches the clamp");
        assert!(open > 0, "the slide leaves the bumper");
    }

    /// Rung AD.4: the bumper's Jacobian block on each side of L0, the
    /// slide's momentum row's column on its rate m / h + h kk (G = 1, the
    /// bumper along the axis), against the row's central difference at v +-
    /// dv inside the piece: open (L > L0) kk = 0; closed and pushing kk = k +
    /// c / h; closed and clamped (the preloaded bumper opening fast: k (L -
    /// L0) + c dL/dt >= 0) kk = 0.  The row is linear in v on each piece, so
    /// the difference's error is its rounding alone, 4 eps (m |v| / h + |P| +
    /// |r|) / dv; dv = 1e-8 m / h keeps each difference inside its piece
    /// (each read point 0.2 mm or more from L0 and from the clamp's edge).
    #[test]
    #[expect(
        clippy::many_single_char_names,
        reason = "the law's quantities, named as in the doc"
    )]
    fn a_bumpers_jacobian_is_its_central_difference_on_each_side_of_l0() {
        let (k, c, m) = (1000.0_f64, 20.0_f64, 0.2_f64);
        let eps = f64::EPSILON;
        // (the law, L_lay, L, kk): touching (L0 = L_lay = 10 mm) read open at 10.5 mm and
        // closed at 9.5 mm; preloaded 0.5 N (L0 = 10.5 mm) read at 10.2 mm, opening 0.2 mm in
        // the step: k (L - L0) = -0.3 N against c dL/dt = 20 * 0.0002 / h > 0.3 N, clamped
        let touching = bumper(r#""rest_length": 0.01"#);
        let preloaded = bumper(r#""preload": 0.5"#);
        for (law, l_lay, l, side) in [
            (touching.as_str(), 0.01, 0.0105, "open"),
            (touching.as_str(), 0.01, 0.0095, "closed"),
            (preloaded.as_str(), 0.01, 0.0102, "clamped"),
        ] {
            let mut sol = pulled(law, [0.0, 0.0, l_lay], 0.0);
            let h = sol.model.h;
            let ctx = slide_ctx(h);
            let v = rate_to(&sol, l_lay, l);
            let (r, jm, ev) = sol.system(&[v], &ctx).unwrap();
            let fe = &ev.forces[0];
            let kk = if side == "closed" { k + c / h } else { 0.0 };
            if side == "clamped" {
                let l0 = l_lay + 0.5 / k;
                assert!(
                    fe.len < l0 && k * (fe.len - l0) + c * (fe.len - l_lay) / h >= 0.0,
                    "clamped: {}",
                    fe.len
                );
            }
            assert!(
                (fe.kk - kk).abs() <= 4.0 * eps * kk,
                "{side}: kk {} against {kk}",
                fe.kk
            );
            let col = m / h + h * kk;
            assert!(
                (jm[0] - col).abs() <= 4.0 * eps * col,
                "{side}: the column {} against m / h + h kk = {col}",
                jm[0]
            );
            let delta = 1e-8;
            let dv = delta / h;
            let row = |sol: &mut Solver, v: f64| sol.system(&[v], &ctx).unwrap().0[0];
            let fd = (row(&mut sol, v + dv) - row(&mut sol, v - dv)) / (2.0 * dv);
            let tol = 4.0 * eps * (m * v.abs() / h + fe.p.abs() + r[0].abs()) / dv;
            assert!(
                (fd - jm[0]).abs() <= tol,
                "{side}: the row's difference {fd} against the column {} (tolerance {tol:e})",
                jm[0]
            );
            println!(
                "bumper {side} at {l} m: kk {kk:.6e} N/m, column {:.10e}, difference {fd:.10e}, \
                 |diff| {:.2e} <= {tol:.2e}",
                jm[0],
                (fd - jm[0]).abs()
            );
        }
    }

    /// Rung AD.4 (goal-v1.20.0's item 2): a bumper given a `rest_length`
    /// longer than the length it is laid at is laid compressed, its push at
    /// t = 0 a force the scene does not state: refused by name at the lay,
    /// saying to give it as `preload`; laid at its rest length or open it
    /// builds, and the same compression given as `preload` builds with L0 =
    /// `L_lay` + p / k.
    #[test]
    fn a_bumper_laid_compressed_without_preload_is_refused_by_name() {
        // the scene with the slide's body at `z` and the bumper's world end at `pb_z`
        let lay = |z: f64, pb_z: f64, law: &str| {
            let text = format!(
                r#"{{"involve_scene": 16,
                 "bodies": [{{"name": "Top", "kind": "fixed"}},
                            {{"name": "Post", "kind": "fixed", "position": [0, 0.05, 0]}},
                            {{"name": "Load", "kind": "slide", "mass": 0.2, "axis": [0, 0, -1],
                              "position": [0, 0, {z}]}}],
                 "solver": {{"mode": "tendon"}},
                 "tendons": {{"cables": [{{"name": "c", "EA": 2000.0, "diameter": 0.0005,
                                         "nodes": [{{"type": "end", "body": "Top", "point": [0, 0, 0]}},
                                                   {{"type": "end", "body": "Post", "point": [0, 0, 0]}}]}}],
                             "forces": [{{"name": "pad", "body_a": "Load", "point_a": [0, 0, 0],
                                          "point_b": [0, 0, {pb_z}], {law}}}]}}}}"#
            );
            let sc = involve_scene::Scene::parse(&text, None).unwrap();
            sc.validate().unwrap();
            Solver::new(Model::new(&sc, None).unwrap())
        };
        let refused = |r: Result<Solver, crate::Error>| match r {
            Err(crate::Error::Scene(e)) => e,
            Err(e) => panic!("{e}"),
            Ok(_) => panic!("laid compressed without preload and built"),
        };
        let e = refused(lay(0.0, 0.01, &bumper(r#""rest_length": 0.012"#)));
        assert_eq!(
            e,
            "tendons.forces[0](pad).rest_length: expected a bumper laid at or beyond its rest \
             length, or its push at the lay given as preload; found force law pad: a bumper laid \
             compressed without preload (0.01 m laid, 0.002 m shorter than its rest_length 0.012 \
             m: give its push at the lay as preload); adjust: set `rest_length` to 0.01 m or \
             less, or replace it with a `preload` (N)"
        );
        // the adjustment's length to the last digit, the six above rounding it (rung AK.10)
        // AD.4's attempt 2 (its verify's defect 1): a bumper stated touching, its rest
        // length its laid length, builds wherever it sits, though 0.036 - 0.025 rounds to
        // 0.010999999999999996 (below 0.011) where 0.1 - 0.089 does not; the rounding is
        // a touch, its L0 the stated rest length.  A compression of 1e-10 m, far past the
        // rounding, is refused, the message's shortfall telling its two lengths apart.
        let short = 0.036_f64 - 0.025;
        assert!(
            short < 0.011,
            "the offset's rounding falls short: {short:e}"
        );
        for (z, pb_z) in [(0.036, 0.025), (0.1, 0.089), (1.3, 1.289), (0.011, 0.0)] {
            let sol = lay(z, pb_z, &bumper(r#""rest_length": 0.011"#)).unwrap();
            let super::PairLaw::Bumper { l0, .. } = sol.model.forces[0].law else {
                panic!("a bumper")
            };
            assert!(l0.to_bits() == 0.011_f64.to_bits(), "{l0} at z {z}");
            assert!(
                sol.last.forces[0].p.abs() <= 1e-12,
                "touching at z {z}: push {}",
                sol.last.forces[0].p
            );
        }
        let e = refused(lay(0.036, 0.025, &bumper(r#""rest_length": 0.0110000001"#)));
        assert_eq!(
            e,
            format!(
                "tendons.forces[0](pad).rest_length: expected a bumper laid at or beyond its rest \
                 length, or its push at the lay given as preload; found force law pad: a bumper \
                 laid compressed without preload (0.011 m laid, 1e-10 m shorter than its \
                 rest_length 0.011 m: give its push at the lay as preload); adjust: set \
                 `rest_length` to {} m or less, or replace it with a `preload` (N)",
                0.036 - 0.025
            )
        );
        for lay in [r#""rest_length": 0.01"#, r#""rest_length": 0.008"#] {
            let _ = pulled(&bumper(lay), [0.0, 0.0, 0.01], 0.0);
        }
        let sol = pulled(&bumper(r#""preload": 2"#), [0.0, 0.0, 0.01], 0.0);
        let super::PairLaw::Bumper { l0, .. } = sol.model.forces[0].law else {
            panic!("a bumper")
        };
        assert!((l0 - (0.01 + 2.0 / 1000.0)).abs() <= 4.0 * f64::EPSILON * l0);
        // its push at the lay is the preload's (the lay's evaluation: no rate)
        assert!(
            (sol.last.forces[0].p + 2.0).abs() <= 1e-12,
            "{}",
            sol.last.forces[0].p
        );
    }

    /// Rung E.2 with rung E.1's guard: a spring pulling across a rough slide
    /// presses it, so the friction's bound mu |`f_perp`| has the spring's pull
    /// across the axis in it and its slip row's column on the slide's rate
    /// the bound's derivative, held to the central difference of the row
    /// (no cord pulls here: the bound is the spring's and gravity's alone,
    /// gravity along the axis).  The derivation: `f_perp` = P (u - (u . a) a),
    /// |`f_perp`| = P sqrt(1 - (u . a)^2), and P moves (k + c / h) G h per m/s
    /// of rate over the step.
    #[test]
    #[expect(
        clippy::many_single_char_names,
        reason = "the law's quantities, named as in the doc"
    )]
    fn a_spring_across_a_rough_slide_moves_its_friction_bound() {
        let (k, c, mu) = (500.0, 2.0, 0.5);
        let mut sol = sprung(c, 3.0, mu);
        let h = sol.model.h;
        let ctx = slide_ctx(h);
        let v = 0.5;
        let row = |sol: &mut Solver, v: f64| {
            let (r, jm, ev) = sol.system(&[v, 0.0], &ctx).unwrap();
            let se = &ev.springs[0];
            let across = (1.0 - se.g[0] * se.g[0]).sqrt();
            assert!(
                (ev.nf[0] - mu * se.p * across).abs() <= 1e-12 * ev.nf[0],
                "the bound is the spring's pull across the axis: {} {}",
                ev.nf[0],
                mu * se.p * across
            );
            (r[1], jm[2], se.p * h / se.len, (se.g[0], se.p))
        };
        let (_, col, turn, (ua, _)) = row(&mut sol, v);
        let dv = 1e-6;
        let (up, ..) = row(&mut sol, v + dv);
        let (down, ..) = row(&mut sol, v - dv);
        let fd = (up - down) / (2.0 * dv);
        let want = mu * (1.0 - ua * ua).sqrt() * (k + c / h) * ua * h;
        assert!(
            (col - fd).abs() <= mu * turn,
            "the slip row's column {col} against its difference {fd}"
        );
        assert!(
            (col.abs() - want.abs()).abs() <= 1e-9 * want.abs(),
            "the column {col} against its derivation {want}"
        );
    }

    /// Rung E.2's refusals at the lay, by name: a preload over the spring's
    /// stiffness past its length leaves no rest length, and a spring laid
    /// with its ends at one point has no line to pull along.
    #[test]
    fn a_spring_with_no_rest_length_or_no_line_is_refused() {
        // 500 N/m over 0.2236 m: a preload of 200 N asks for a rest length of -0.18 m
        let text = |preload: f64, point_b: &str| {
            format!(
                r#"{{"involve_scene": 3,
                 "bodies": [{{"name": "Top", "kind": "fixed"}},
                            {{"name": "Load", "kind": "slide", "position": [0, 0, -0.2], "mass": 0.2, "axis": [0, 0, -1]}}],
                 "solver": {{"mode": "tendon"}},
                 "tendons": {{"cables": [{{"name": "c", "EA": 2000.0, "diameter": 0.0005,
                                         "nodes": [{{"type": "end", "body": "Top", "point": [0, 0, 0]}},
                                                   {{"type": "end", "body": "Top", "point": [0.1, 0, 0]}}]}}],
                             "springs": [{{"name": "s", "body_a": "Load", "point_a": [0, 0, 0],
                                           "point_b": {point_b}, "stiffness": 500, "preload": {preload}}}]}}}}"#
            )
        };
        let solve = |t: String| {
            let sc = involve_scene::Scene::parse(&t, None).unwrap();
            Solver::new(Model::new(&sc, None).unwrap()).err()
        };
        let e = solve(text(200.0, "[0.1, 0, 0]")).unwrap().to_string();
        assert!(
            e.contains("spring s") && e.contains("no rest length"),
            "{e}"
        );
        let e = solve(text(0.0, "[0, 0, -0.2]")).unwrap().to_string();
        assert!(e.contains("spring s") && e.contains("one point"), "{e}");
    }

    /// Rung E.2's attempt 2 (its verifier's defect 1): a spring whose ends
    /// go through each other stops the run naming it.  A 0.1 kg slide along
    /// x laid at x0 = 0.1 m on a spring (k 1000 N/m, rest length 0.04 m) to
    /// the world's origin swings about x = 0.04 m with amplitude 0.06 m, so
    /// its point reaches the origin at w t = acos(-(0.04 / 0.06)), w =
    /// sqrt(k / m), a solved step's length never exactly zero there: the
    /// guard on the length alone let it run on with the force reversed.  The
    /// run stops at the step crossing it (within two steps of the exact
    /// time: backward Euler's lag over a quarter swing is far under one),
    /// and every step committed before it has the slide's point on the
    /// spring's side of the origin.
    #[test]
    fn a_spring_whose_ends_pass_through_each_other_stops_the_run() {
        let (x0, l0, stiff, mass): (f64, f64, f64, f64) = (0.1, 0.04, 1000.0, 0.1);
        let text = format!(
            r#"{{"involve_scene": 3,
             "bodies": [{{"name": "Top", "kind": "fixed", "position": [0, 0, 0.5]}},
                        {{"name": "Post", "kind": "fixed", "position": [0, 0.05, 0.5]}},
                        {{"name": "Load", "kind": "slide", "position": [{x0}, 0, 0], "mass": {mass}, "axis": [1, 0, 0]}}],
             "solver": {{"mode": "tendon"}},
             "tendons": {{"cables": [{{"name": "c", "EA": 2000.0, "diameter": 0.0005,
                                     "nodes": [{{"type": "end", "body": "Top", "point": [0, 0, 0]}},
                                               {{"type": "end", "body": "Post", "point": [0, 0, 0]}}]}}],
                         "springs": [{{"name": "s", "body_a": "Load", "point_a": [0, 0, 0],
                                       "point_b": [0, 0, 0], "stiffness": {stiff}, "rest_length": {l0}}}]}}}}"#
        );
        let sc = involve_scene::Scene::parse(&text, None).unwrap();
        let mut sol = Solver::new(Model::new(&sc, None).unwrap()).unwrap();
        let step = sol.model.h;
        let t_meet = (-(l0 / (x0 - l0))).acos() / (stiff / mass).sqrt();
        // the steps' ends counted in doubles: n h, n a whole number far under 2^53
        let mut count = 0.0;
        let stopped = loop {
            count += 1.0;
            let t_end = count * step;
            assert!(
                t_end <= 2.0 * t_meet,
                "the run went through the spring's ends with no error"
            );
            match sol.step(step, t_end, 0) {
                Ok(()) => assert!(
                    x0 + sol.q[0] > 0.0,
                    "the step to {t_end} s went past the origin"
                ),
                Err(err) => break (t_end, err.to_string()),
            }
        };
        let (t_end, msg) = stopped;
        assert!(
            msg.contains("spring s") && msg.contains("ends met"),
            "{msg}"
        );
        assert!(
            (t_end - t_meet).abs() <= 2.0 * step,
            "stopped at t = {t_end} s, the ends meet at {t_meet} s"
        );
    }

    /// Rung M.4b's positions' reach, held by a unit test (S.2's verifier: no
    /// integration test meets it since S.2, a probe build without it running
    /// every scene the same): a cord's length is the distance between two
    /// world points, each resolved to one double of its largest coordinate,
    /// so the slide's momentum row moves by `|G| kk (ulp(a) + ulp(b))`, kk
    /// the cord's stiffness in the step, `EA (1 + damping / h) / L0`: the
    /// damping's amplification counted.  The cord just taut at its lay (no
    /// tension, within the floor's doubles of going taut) has the taut
    /// cord's reach.  900 m out it is ulp(900 m) = 1.1e-13 m a point, at
    /// the origin ulp(0.4 m) = 5.6e-17 m at the slide's end alone.
    #[test]
    fn fixed_reach_is_one_double_of_the_cords_ends() {
        let reach = |sol: &Solver| {
            let h = sol.model.h;
            let ctx = Ctx {
                free: vec![0],
                presi: Vec::new(),
                qp: Vec::new(),
                vp: vec![0.0],
                h,
                t1: h,
                gref: Vec::new(),
                mom0: Vec::new(),
            };
            (sol.fixed_reach(&sol.last, &ctx, 1)[0], h)
        };
        let (ea, l0) = (2000.0, 0.4);
        let (far, h) = reach(&hang(900.0, None));
        let want = ea / l0 * (ulp(900.0) + ulp(900.0));
        assert!((far - want).abs() <= 1e-12 * want, "{far} against {want}");
        let (near, _) = reach(&hang(0.0, None));
        let want_near = ea / l0 * (ulp(0.0) + ulp(0.4));
        assert!(
            (near - want_near).abs() <= 1e-12 * want_near,
            "{near} against {want_near}"
        );
        assert!(far > 1e3 * near);
        // damped: the stiffness in the step is EA (1 + damping / h) / L0
        let (damped, _) = reach(&hang(900.0, Some(0.01)));
        let want_damped = ea * (1.0 + 0.01 / h) / l0 * (ulp(900.0) + ulp(900.0));
        assert!(
            (damped - want_damped).abs() <= 1e-12 * want_damped,
            "{damped} against {want_damped}"
        );
    }

    /// Rung AJ.10's positions' reach of a spring, a damper and a force law
    /// (1.23.1, GitHub #14's stiff side, triage 0018), beside the cord's:
    /// each acts along the line between two world points, so the slide's
    /// momentum row moves by `|G| |kk| (ulp(a) + ulp(b))`, a and b each
    /// end's largest coordinate and kk the element's stiffness in the step:
    /// a spring's k + c / h, a damper's c / h, a magnet's dF/dL (negative:
    /// its size counts), an engaged bumper's k + c / h and an open one's 0.
    /// Each laid along the slide's axis (G = 1) at x out, its slide's end at
    /// `[x, 0, -q]` (q = h v) and its world end at `[x, 0, l_lay]`; read at
    /// a step's end (the damper's part counted), 900 m out and at the
    /// origin.  Before rung AJ.10 every one of these read 0: the row's
    /// reach was the unknowns' alone.
    #[test]
    #[expect(
        clippy::many_single_char_names,
        reason = "the elements' symbols: mass, stiffness, damping, step, rate, ends"
    )]
    fn fixed_reach_is_one_double_of_a_force_elements_ends() {
        let (m, l_lay) = (0.2_f64, 0.01_f64);
        let scene = |x: f64, element: &str| {
            let text = format!(
                r#"{{"involve_scene": 16,
                 "bodies": [{{"name": "Top", "kind": "fixed", "position": [{x}, 0, 1]}},
                            {{"name": "Post", "kind": "fixed", "position": [{x}, 0.05, 1]}},
                            {{"name": "Load", "kind": "slide", "mass": {m}, "position": [{x}, 0, 0], "axis": [0, 0, -1]}}],
                 "scenario": {{"gravity": [0, 0, 0]}},
                 "solver": {{"mode": "tendon"}},
                 "tendons": {{"cables": [{{"name": "c", "EA": 2000.0, "diameter": 0.0005,
                                         "nodes": [{{"type": "end", "body": "Top", "point": [0, 0, 0]}},
                                                   {{"type": "end", "body": "Post", "point": [0, 0, 0]}}]}}],
                             {element}}}}}"#
            );
            let sc = involve_scene::Scene::parse(&text, None).unwrap();
            sc.validate().unwrap();
            Solver::new(Model::new(&sc, None).unwrap()).unwrap()
        };
        let ends = format!(r#""body_a": "Load", "point_a": [0, 0, 0], "point_b": [X, 0, {l_lay}]"#);
        let (k, c) = (500.0_f64, 2.0_f64);
        let spring = format!(
            r#""springs": [{{"name": "s", {ends}, "stiffness": {k}, "damping": {c}, "preload": 0}}]"#
        );
        let force = |law: &str| format!(r#""forces": [{{"name": "f", {ends}, {law}}}]"#);
        let damper = force(&format!(r#""kind": "damper", "damping": {c}"#));
        let magnet = force(CLOSED);
        // engaged: laid just touching (its rest length its laid length), read shortened
        let bumper = force(&format!(
            r#""kind": "bumper", "stiffness": {k}, "damping": {c}, "rest_length": {l_lay}"#
        ));
        for x in [900.0_f64, 0.0] {
            for (what, element, dl) in [
                ("spring", &spring, -1e-4),
                ("damper", &damper, -1e-4),
                ("magnet", &magnet, 1e-4),
                ("bumper engaged", &bumper, -1e-4),
                ("bumper open", &bumper, 1e-4),
            ] {
                let mut sol = scene(x, &element.replace('X', &format!("{x}")));
                let h = sol.model.h;
                let ctx = slide_ctx(h);
                // the slide's rate that moves the element's length by dl over the step
                let v = dl / h;
                let (r, _, ev) = sol.system(&[v], &ctx).unwrap();
                let fe = ev.springs.first().or(ev.forces.first()).unwrap();
                assert!(
                    (fe.g[0] - 1.0).abs() <= 4.0 * f64::EPSILON,
                    "{what}: G {}",
                    fe.g[0]
                );
                let q = h * v;
                let a = ulp(x.max(q.abs()));
                let b = ulp(x.max(l_lay));
                let kk = match what {
                    "spring" | "bumper engaged" => k + c / h,
                    "damper" => c / h,
                    "magnet" => fe.kk.abs(),
                    _ => 0.0,
                };
                assert!(
                    what != "magnet" || fe.kk < 0.0,
                    "a magnet's slope is negative"
                );
                let want = kk * (a + b);
                let got = sol.fixed_reach(&ev, &ctx, r.len())[0];
                println!(
                    "{what} at x = {x} m: kk {kk:.6e} N/m, reach {got:.6e} N against {want:.6e} N"
                );
                assert!(
                    (got - want).abs() <= 1e-12 * want,
                    "{what} at x = {x} m: {got:e} against {want:e}"
                );
                if what == "bumper open" {
                    assert_eq!(got.to_bits(), 0, "an open bumper has no reach: {got:e}");
                } else {
                    assert!(got > 0.0, "{what}: no reach");
                }
            }
        }
    }

    /// Rung C.2's coarse segment (`Solver::floor_may`, the fuzz timeout C.1's
    /// dispatch found): a taut segment whose tension one double of its ends'
    /// material coordinate moves by `newton_tol` or more, `EA (1 + damping /
    /// h) / L0 ulp(s)`.  The hang pretensioned to 1 N (EA 2000 N, L0 just
    /// under 0.4 m, its far end's s): about 2.8e-13 N, far under the default
    /// tolerance; at a tolerance just under it the segment is coarse, just
    /// over it not; damped 0.01 s at the default step, the stiffness in the
    /// step is 101 times as much.  A slack cord is never coarse.
    #[test]
    fn a_coarse_segment_is_one_double_of_its_ends_over_the_tolerance() {
        let taut = |damping: Option<f64>| {
            let d = damping.map_or(String::new(), |b| format!(r#", "damping": {b}"#));
            let text = format!(
                r#"{{"involve_scene": 3,
                 "bodies": [{{"name": "Top", "kind": "fixed"}},
                            {{"name": "Load", "kind": "slide", "position": [0, 0, -0.4], "mass": 0.2, "axis": [0, 0, -1]}}],
                 "solver": {{"mode": "tendon"}},
                 "tendons": {{"cables": [{{"name": "c", "EA": 2000.0, "diameter": 0.0005, "pretension": 1.0{d},
                                         "nodes": [{{"type": "end", "body": "Top", "point": [0, 0, 0]}},
                                                   {{"type": "end", "body": "Load", "point": [0, 0, 0]}}]}}]}}}}"#
            );
            let sc = involve_scene::Scene::parse(&text, None).unwrap();
            Solver::new(Model::new(&sc, None).unwrap()).unwrap()
        };
        for damping in [None, Some(0.01)] {
            let mut sol = taut(damping);
            let h = sol.model.h;
            let l0 = sol.last.segs[0].l0[0];
            assert!(sol.last.segs[0].p[0] > 0.0);
            let want = 2000.0 * (1.0 + damping.unwrap_or(0.0) / h) / l0 * ulp(l0);
            assert_eq!(sol.coarse_segment(&sol.last, h), None);
            sol.model.newton_tol = want * (1.0 - 1e-9);
            assert_eq!(sol.coarse_segment(&sol.last, h), Some((0, 0)), "{want}");
            sol.model.newton_tol = want * (1.0 + 1e-9);
            assert_eq!(sol.coarse_segment(&sol.last, h), None, "{want}");
        }
        // slack: nothing pulls, so nothing is coarse whatever the tolerance
        let mut sol = hang(0.0, None);
        sol.model.newton_tol = 1e-300;
        assert_eq!(sol.coarse_segment(&sol.last, sol.model.h), None);
    }

    /// Rung AL.6's capstan factor in the coarse segment (issue 0001's cascade,
    /// `tests/cases/capstan_short_span`): the 0.14 mm span after a 7-turn
    /// capstan via (mu 0.1), EA 5900 N, resolves to `EA / L0 ulp(s)`, under
    /// `newton_tol`, so it read fine; the capstan's node row reads it times
    /// `e^(mu theta)`, 95, which is over.  As laid the segment is taut: with
    /// the factor it is coarse, without it (`capstan_floor` at
    /// `Floor::Before`, 1.25.0's measure) not, each against the derivation
    /// from the laid state.
    #[test]
    fn a_coarse_segment_weighs_its_tension_by_its_nodes_capstan_factor() {
        let text = include_str!("../../../tests/cases/capstan_short_span/scene.json");
        let sc = involve_scene::Scene::parse(text, None).unwrap();
        let mut sol = Solver::new(Model::new(&sc, None).unwrap()).unwrap();
        let (h, tol) = (sol.model.h, sol.model.newton_tol);
        let (c, sg) = (&sol.model.cables[0], &sol.last.segs[0]);
        assert!(sg.p[1] > 0.0, "the short span is taut as laid");
        let sn = Solver::s_nodes(c, &sol.last.geo[0], &sol.last.s1, &sol.s_off);
        let own = c.ea / sg.l0[1] * ulp(sn[1].abs().max(sn[2].abs()));
        let e = super::capstan(c.mu[1], sol.last.geo[0].theta[1]);
        assert!(own < tol && e * own >= tol, "{own:e} x {e} against {tol:e}");
        assert_eq!(sol.coarse_segment(&sol.last, h), Some((0, 1)));
        sol.capstan_floor = super::Floor::Before;
        assert_eq!(sol.coarse_segment(&sol.last, h), None);
    }

    /// Rung AI.11b's gap reach (`coord_reach`, GitHub #28's full scene): a gap row resolves
    /// to each coordinate's one double times the gap's rate on it, `sum_i |J_i| ulp(q1_i)`,
    /// so a hinge turned through tens of radians reads a coarser gap than one at its lay.
    /// #28's dog at the catch: its gear at 60 rad and its output at 8 rad, each at the lug's
    /// 0.013 m, the gear's double the larger by `ulp(60) / ulp(8)` = 2^-47 / 2^-49 = 4; a coordinate the row
    /// does not move (`J_i` = 0) adds nothing however far it has turned.
    #[test]
    fn a_gap_rows_reach_counts_each_coordinates_double_times_its_rate() {
        let r = 0.013;
        let jac = [0.0, r, -r];
        let q1 = [1e6, 60.0, 8.0];
        let want = r * ulp(60.0) + r * ulp(8.0);
        assert!((super::coord_reach(&jac, &q1) - want).abs() <= f64::EPSILON * want);
        assert!(
            (ulp(60.0) / ulp(8.0) - 2f64.powi(-47) / 2f64.powi(-49)).abs() <= 0.0,
            "{}",
            ulp(60.0) / ulp(8.0)
        );
        assert!(
            super::coord_reach(&jac, &q1) > 9e-17,
            "{}",
            super::coord_reach(&jac, &q1)
        );
        assert!((super::coord_reach(&[0.0; 3], &q1)).abs() <= 0.0);
    }

    /// Rung S.1's clock: an interval the step divides is that many steps
    /// of the step exactly, wherever on the clock it lies; one it does not
    /// ends with the step's leftover part; none for an empty interval.
    #[test]
    fn steps_to_counts_a_frames_steps() {
        // 1 / 100 s at 1e-4 s, from every frame of a 20 s run: 100 steps of 1e-4 s, never a
        // remainder (the old sum's 7.01 s frame had one of 7.01e-12 s)
        for f in 1..=2000 {
            let (t0, t1) = (f64::from(f - 1) / 100.0, f64::from(f) / 100.0);
            assert_eq!(steps_to(t0, t1, 1e-4), Some((100, 1e-4)), "frame {f}");
        }
        // a shortfall of the old sum's size (7e-12 s before the 7.01 s frame) is the clock's
        // roundoff, under a billionth of the interval: no remainder step
        assert_eq!(steps_to(6.99499999999302, 7.01, 1e-4), Some((150, 1e-4)));
        // a step that does not divide the interval: 3 steps, the last 0.5 of one
        let (n, last) = steps_to(0.0, 2.5e-4, 1e-4).unwrap();
        assert_eq!(n, 3);
        assert!((last - 0.5e-4).abs() < 1e-18, "{last}");
        // a step longer than the interval: one step of the interval
        assert_eq!(steps_to(0.0, 0.01, 0.02), Some((1, 0.01)));
        // a step that nearly divides the interval (S.1's verifier's fault 3): the leftover, 1e-9
        // s of 3.3e-5 s, is the last step's, not a step of its own
        let (n, last) = steps_to(0.0, 0.01, 3.333333e-5).unwrap();
        assert_eq!(n, 300);
        assert!(
            (last - (0.01 - 299.0 * 3.333333e-5)).abs() < 1e-18,
            "{last}"
        );
        assert!(last > 3.333333e-5 && last < 1.01 * 3.333333e-5, "{last}");
        let (n, last) = steps_to(0.0, 1.0 / 99.99999, 1e-4).unwrap();
        assert_eq!(n, 100);
        assert!(last > 1e-4 && last < 1.0001e-4, "{last}");
        // ... but a leftover of 2 % of the step is a step
        let (n, last) = steps_to(0.0, 0.01, 0.01 / 100.02).unwrap();
        assert_eq!(n, 101);
        assert!(last < 0.03 * 0.01 / 100.02, "{last}");
        assert_eq!(steps_to(1.0, 1.0, 1e-4), None);
        assert_eq!(steps_to(1.0, 0.5, 1e-4), None);
    }

    /// A 0.2 kg slide 0.4 m under a post on a cord `slack` longer (EA 2000
    /// N, `damping` s), at the step `h`, laid at rest: it falls its slack and
    /// the cord comes taut within a step.
    fn slack_hang(damping: f64, slack: f64, h: f64) -> Solver {
        let text = format!(
            r#"{{"involve_scene": 3,
             "bodies": [{{"name": "Top", "kind": "fixed"}},
                        {{"name": "Load", "kind": "slide", "position": [0, 0, -0.4], "mass": 0.2, "axis": [0, 0, -1]}}],
             "solver": {{"mode": "tendon"}},
             "tendons": {{"cables": [{{"name": "c", "EA": 2000.0, "diameter": 0.0005, "damping": {damping}, "slack": {slack},
                                     "nodes": [{{"type": "end", "body": "Top", "point": [0, 0, 0]}},
                                               {{"type": "end", "body": "Load", "point": [0, 0, 0]}}]}}],
                         "settings": {{"step": {h}}}}}}}"#
        );
        let sc = involve_scene::Scene::parse(&text, None).unwrap();
        Solver::new(Model::new(&sc, None).unwrap()).unwrap()
    }

    /// The strain of `cross`'s segment at the end of a first part of `x`
    /// from the solver's state, nothing committed (None where it fails).
    fn strain_at(sol: &mut Solver, x: f64, ci: usize, j: usize) -> Option<f64> {
        let warm0 = sol.warm.clone();
        let res = sol.solve(x, sol.t + x);
        sol.warm = warm0;
        match res {
            Ok(Some((ev, _))) => Some(ev.segs[ci].eps[j]),
            _ => None,
        }
    }

    /// Rung P.2 (P.1's verifier's fault 1): the locate returns a point on the
    /// slack side within `SPLIT_TOL` of the step before the contact, where
    /// the taut side is flat (`damping / h` 20000: P.1's test, the strain
    /// over the bracket's secant slope, passed a taut point 7.6e-4 of a step
    /// late there); and a locate stopped at its cap returns the latest
    /// slack-side point it found, never a taut one.  The contact is checked
    /// by the solver itself: the strain at the returned instant is at most
    /// the one the solve resolves (`SPLIT_STRAIN newton_tol / EA`, slack by
    /// the locate's test from rung P.3) and, a tolerance later, above it.
    #[test]
    fn the_locate_lands_on_the_slack_side_within_its_tolerance() {
        for (damping, h) in [(2.0, 1e-4), (0.02, 1e-5), (0.004, 1e-4)] {
            let mut sol = slack_hang(damping, 0.005, h);
            let mut found = false;
            // 5 mm of free fall is 32 ms
            for _ in 0..(if h < 1e-4 { 5000 } else { 500 }) {
                let warm0 = sol.warm.clone();
                let floor0 = sol.counters.at_floor;
                let (ev, _) = sol.solve(h, sol.t + h).unwrap().unwrap();
                let Some(cross) = sol.crossing(&ev, h, &[]) else {
                    let t1 = sol.t + h;
                    sol.warm = warm0;
                    sol.counters.at_floor = floor0;
                    sol.step(h, t1, 0).unwrap();
                    continue;
                };
                sol.warm = warm0;
                sol.counters.at_floor = floor0;
                let (ci, j) = (cross.ci, cross.j);
                let tol = SPLIT_TOL * h;
                let (at, g, solves, width) = sol.locate(h, 0, &cross, SPLIT_ITERS);
                let x = at.unwrap();
                let slack = cross.resolved;
                assert!(
                    g <= slack && width <= tol,
                    "damping {damping}: {x} {g} {width}"
                );
                assert!(solves < SPLIT_ITERS, "damping {damping}: {solves} solves");
                assert!(strain_at(&mut sol, x, ci, j).unwrap() <= slack);
                assert!(strain_at(&mut sol, x + tol, ci, j).is_none_or(|e| e > slack));
                // the cap: whatever it stops at, the point returned is slack
                for iters in 1..SPLIT_ITERS {
                    // none where no slack point past the floor was found (the step then whole)
                    if let (Some(xi), gi, _, _) = sol.locate(h, 0, &cross, iters) {
                        assert!(xi <= x, "damping {damping}, {iters} solves: {xi} past {x}");
                        assert!(gi <= slack && xi >= SPLIT_LEAST * sol.model.h);
                        assert!(strain_at(&mut sol, xi, ci, j).unwrap() <= slack);
                    }
                }
                found = true;
                break;
            }
            assert!(found, "damping {damping}: no crossing");
        }
    }
    /// Rung C.2 (v1.5's deferred fix, the P.3 verifier's first mechanism):
    /// a crossing whose strain stands still on the slack side and rises past
    /// a kink.  The S.2 verifier's stress cord 31 (two posts, mu 0.1, a 0.11
    /// kg and a 0.48 kg weight, EA 20000 N, damping 0.004 s, 5 mm slack, at
    /// 1e-5 s): at 0.42479 s its third segment, held at its rest length by
    /// the via while the cord slides, comes taut in the step's last half.
    /// Under P.3's locate the quadratic had nothing to aim at and the
    /// bisection stopped at its eight solves with the bracket 0.013 of the
    /// step wide; now it is located within `SPLIT_TOL` of the step in under
    /// `SPLIT_ITERS` solves, at a slack point a tolerance short of a taut
    /// one.
    #[test]
    fn a_crossing_past_a_kink_is_located_within_its_tolerance() {
        let text = r#"{"involve_scene": 3, "friction": [["cord", "post", 0.1]], "bodies": [{"name": "P1", "kind": "fixed", "material": "post", "position": [-0.1, 0, 0]}, {"name": "P2", "kind": "fixed", "material": "post", "position": [0.1, 0, 0]}, {"name": "M1", "kind": "slide", "position": [-0.13, 0, -0.2720816729256493], "axis": [0, 0, -1], "mass": 0.11338485596879512}, {"name": "M3", "kind": "slide", "position": [0.13, 0, -0.10365708956024766], "axis": [0, 0, -1], "mass": 0.47762036920040546}], "scenario": {"duration": 0.6, "output_rate": 100, "loads": []}, "solver": {"mode": "tendon"}, "tendons": {"cables": [{"name": "c", "EA": 20000, "diameter": 0.001, "material": "cord", "nodes": [{"type": "end", "body": "M1", "point": [0, 0, 0]}, {"type": "via", "body": "P1", "point": [0, 0, 0]}, {"type": "via", "body": "P2", "point": [0, 0, 0]}, {"type": "end", "body": "M3", "point": [0, 0, 0]}], "damping": 0.004, "slack": 0.005}], "settings": {"step": 1e-05}}}"#;
        let sc = involve_scene::Scene::parse(text, None).unwrap();
        let mut sol = Solver::new(Model::new(&sc, None).unwrap()).unwrap();
        let h = sol.model.h;
        for f in 1..=42 {
            sol.advance(f64::from(f) / 100.0).unwrap();
        }
        let (t0, mut seen) = (sol.t, None);
        for i in 1..=1000 {
            let t1 = t0 + f64::from(i) * h;
            let (warm0, floor0) = (sol.warm.clone(), sol.counters.at_floor);
            let (ev, _) = sol.solve(h, t1).unwrap().unwrap();
            sol.warm = warm0;
            sol.counters.at_floor = floor0;
            if sol.t > 0.4247
                && let Some(cross) = sol.crossing(&ev, h, &[])
            {
                seen = Some(cross);
                break;
            }
            sol.step(h, t1, 0).unwrap();
        }
        let cross = seen.expect("the crossing at 0.42479 s");
        let (ci, j) = (cross.ci, cross.j);
        assert_eq!(j, 2);
        let tol = SPLIT_TOL * h;
        let (at, g, solves, width) = sol.locate(h, 0, &cross, SPLIT_ITERS);
        let x = at.unwrap();
        assert!(width <= tol, "{x} {g} {width} after {solves} solves");
        assert!(solves < SPLIT_ITERS, "{solves}");
        assert!(g <= cross.resolved);
        assert!(strain_at(&mut sol, x, ci, j).unwrap() <= cross.resolved);
        assert!(strain_at(&mut sol, x + tol, ci, j).is_none_or(|e| e > cross.resolved));
    }

    /// Rung C.2b (C.2's verifier's fault 1): `SPLIT_ITERS`' guarantee, the
    /// rule itself under an adversary, not the cap's arithmetic.  A step of
    /// 1; each aimed solve's bracket is the adversary's to choose, a
    /// bisection's is half the last.  Every sequence of the three choices
    /// that make the least progress (creep a hair; land exactly on half the
    /// bracket two solves before, so the pair just halves it; land a hair
    /// wider than that) over the first `DEPTH` solves keeps the bracket
    /// within `2^-(k / 3)` of the step after its k-th solve (any three solves
    /// halve it); the pure creep, the verifier's `locate/stall_rule.py`,
    /// needs every one of `SPLIT_ITERS` solves to reach `SPLIT_TOL` (C.2's
    /// cap of 42 left it 6.1e-5 of the step wide); and pseudo-random
    /// adversaries over the whole length all get there within it.
    #[test]
    fn the_locate_halves_its_bracket_in_any_three_solves() {
        use super::Halving;
        const DEPTH: usize = 12;
        // the adversary's choices for an aimed solve: 0 creep, 1 exactly half the bracket two
        // solves before, 2 a hair wider than that (each where it narrows the bracket, else the
        // creep)
        let aimed = |w: f64, two_before: f64, choice: u32| {
            let creep = w * (1.0 - 1e-12);
            let at = match choice {
                1 => 0.5 * two_before,
                2 => 0.5 * two_before * (1.0 + 1e-12),
                _ => creep,
            };
            if at < w { at } else { creep }
        };
        // the locate's loop on widths alone: the solves until the bracket is within `SPLIT_TOL`
        // (None where `iters` were not enough) and the width after each solve
        let locate = |iters: usize, choose: &mut dyn FnMut(usize) -> u32| {
            let (mut w, mut rule, mut bisect) = (1.0, Halving::new(1.0), false);
            let mut widths = Vec::new();
            for k in 1..=iters {
                w = if bisect {
                    0.5 * w
                } else {
                    aimed(w, rule.before[0], choose(k))
                };
                widths.push(w);
                if w <= SPLIT_TOL {
                    return (Some(k), widths);
                }
                bisect = rule.after(w);
            }
            (None, widths)
        };
        let bound = |k: usize| 0.5f64.powi(i32::try_from(k / 3).unwrap());
        for code in 0..3u32.pow(u32::try_from(DEPTH).unwrap()) {
            let mut choose = |k: usize| (code / 3u32.pow(u32::try_from(k - 1).unwrap())) % 3;
            let (_, widths) = locate(DEPTH, &mut choose);
            for (i, &w) in widths.iter().enumerate() {
                assert!(w <= bound(i + 1), "choices {code}: solve {} at {w}", i + 1);
            }
        }
        // the creep: exactly the cap, the bracket wider than `SPLIT_TOL` one solve before it
        let (n, widths) = locate(SPLIT_ITERS, &mut |_| 0);
        assert_eq!(n, Some(SPLIT_ITERS), "{widths:?}");
        assert!(widths[SPLIT_ITERS - 2] > SPLIT_TOL);
        // C.2's cap: the creep's bracket after 42 solves, 2^-14 of the step
        assert!(
            widths[41] > 6e-5 && widths[41] < 2f64.powi(-14),
            "{}",
            widths[41]
        );
        // pseudo-random adversaries (a fixed LCG): each within the cap
        let mut seed = 0x2545_f491_4f6c_dd1d_u64;
        for _ in 0..2000 {
            let mut choose = |_: usize| {
                seed = seed
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                u32::try_from(seed >> 62).unwrap() % 3
            };
            let (n, widths) = locate(SPLIT_ITERS, &mut choose);
            assert!(n.is_some(), "{widths:?}");
        }
    }

    /// Rung P.3 (P.2's verifier's fault 2, its `two_mu0.3_1e-05`): two 0.2
    /// kg weights on one damped cord (EA 2000 N, damping 0.02 s, 5 mm slack)
    /// over a via with mu 0.3, the second weight 10 micrometres lower, so
    /// both segments come taut in the step from 22.5 ms.  The first reaches
    /// its rest length at about 0.3232 of the step and is held there, cord
    /// running over the via from the slack second, its strain of roundoff's
    /// size (+1.1e-15 at 0.3236, the first estimate) until the second comes
    /// taut at about 0.3250, from where both pull.  P.2's locate took that
    /// strain as taut, backed off eight solves by the tiny distance it gives
    /// without finding a slack point, and left the crossing unsplit
    /// (`solver.unsplit`); the second segment's locate, its first parts
    /// across the first's corner, ended at the cap with a bracket of 3.3e-4
    /// of the step.  Now the first estimate is slack by the threshold and
    /// the step is split there (a point where nothing yet pulls); in the
    /// remainder the second segment's crossing lies 0.0014 of the step from
    /// the start, under `SPLIT_LEAST` (0.0039 of the scene's step), and is
    /// taken as at it, the remainder whole (P.2's ruling on the floor): the
    /// two contacts are closer than the floor lets a split resolve.
    #[test]
    fn a_crossing_held_at_its_rest_length_is_located() {
        let text = r#"{"involve_scene": 3, "friction": [["cord", "post", 0.3]],
         "bodies": [{"name": "Post", "kind": "fixed", "material": "post"},
                    {"name": "M1", "kind": "slide", "position": [-0.01, 0, -0.2], "mass": 0.2, "axis": [0, 0, -1]},
                    {"name": "M2", "kind": "slide", "position": [0.01, 0, -0.20001], "mass": 0.2, "axis": [0, 0, -1]}],
         "solver": {"mode": "tendon"},
         "tendons": {"cables": [{"name": "rope", "EA": 2000, "diameter": 0.0005, "material": "cord",
                                 "damping": 0.02, "slack": 0.005,
                                 "nodes": [{"type": "end", "body": "M1", "point": [0, 0, 0]},
                                           {"type": "via", "body": "Post", "point": [0, 0, 0.1]},
                                           {"type": "end", "body": "M2", "point": [0, 0, 0]}]}]}}"#;
        let sc = involve_scene::Scene::parse(text, None).unwrap();
        let mut sol = Solver::new(Model::new(&sc, None).unwrap()).unwrap();
        let h = sol.model.h;
        // 5 mm of free fall is 32 ms at most; the crossings are in the step from 22.5 ms
        for _ in 0..400 {
            let (warm0, floor0) = (sol.warm.clone(), sol.counters.at_floor);
            let (ev, _) = sol.solve(h, sol.t + h).unwrap().unwrap();
            sol.warm = warm0;
            sol.counters.at_floor = floor0;
            let Some(first) = sol.crossing(&ev, h, &[]) else {
                let t1 = sol.t + h;
                sol.step(h, t1, 0).unwrap();
                continue;
            };
            let (t0, t1) = (sol.t, sol.t + h);
            let (at, g, solves, _) = sol.locate(h, 0, &first, SPLIT_ITERS);
            let x = at.expect("the first segment's crossing finds its slack point");
            assert!(
                g <= first.resolved && g > 0.0,
                "{x} {g}: held at its rest length"
            );
            assert!(solves <= SPLIT_ITERS);
            // the first part to it, then the remainder, in which the other segment comes taut
            // within the floor of its start
            let done = [(first.ci, first.j)];
            sol.step_in(x, t0 + x, 0, &done).unwrap();
            let rest = t1 - sol.t;
            let (warm0, floor0) = (sol.warm.clone(), sol.counters.at_floor);
            let (ev, _) = sol.solve(rest, t1).unwrap().unwrap();
            sol.warm = warm0;
            sol.counters.at_floor = floor0;
            let second = sol
                .crossing(&ev, rest, &done)
                .expect("the second segment comes taut");
            assert_ne!(second.j, first.j);
            let least = SPLIT_LEAST * h;
            assert!(second.at < least, "{} of {least}", second.at);
            let (at, _, _, _) = sol.locate(rest, 0, &second, SPLIT_ITERS);
            assert_eq!(at, None, "within the floor: the remainder is taken whole");
            return;
        }
        panic!("no crossing");
    }

    /// A ring on a hinge about `axis` held by an angle table from `start`
    /// rad, a 0.2 kg slide hung below it on a cord twisted 3 turns at 5 mm
    /// about z (`twist_statics`'s scene, its table and its hinge's axis given).
    fn twisted(axis: &str, start: f64) -> involve_scene::Scene {
        let text = format!(
            r#"{{"involve_scene": 6,
             "bodies": [{{"name": "Ring", "kind": "hinge", "axis": {axis}, "mass": 0.05,
                          "inertia": [[1e-5, 0, 0], [0, 1e-5, 0], [0, 0, 1e-5]]}},
                        {{"name": "Load", "kind": "slide", "position": [0, 0, -0.1], "axis": [0, 0, -1], "mass": 0.2}}],
             "drives": [{{"body": "Ring", "type": "angle", "angle": [[0, {start}], [0.6, {start}]]}}],
             "solver": {{"mode": "tendon"}},
             "tendons": {{"cables": [{{"name": "string", "EA": 500, "diameter": 0.0004, "damping": 0.01,
                                     "nodes": [{{"type": "end", "body": "Ring", "point": [0.005, 0, 0],
                                                 "twist": {{"radius": 0.005, "turns": 3, "axis": [0, 0, 1]}}}},
                                               {{"type": "end", "body": "Load", "point": [0.005, 0, 0]}}]}}]}}}}"#
        );
        involve_scene::Scene::parse(&text, None).unwrap()
    }

    /// The owner's ruling 1 of 2026-11-25 (rung J.3): a twisted segment
    /// whose body turns on a hinge about another axis is refused, the body
    /// and the twist named; a hinge about the twist's own axis, either way
    /// round, runs.
    #[test]
    fn a_twisted_segment_on_a_hinge_about_another_axis_is_refused_by_name() {
        let Err(crate::Error::Scene(msg)) = Model::new(&twisted("[0, 0.001, 1]", 0.0), None) else {
            panic!("a hinge 1e-3 rad off the twist's axis is refused");
        };
        assert!(
            msg.starts_with("tendons.cables[0](string).nodes[0](Ring).twist: expected")
                && msg.contains(
                    "found body Ring's hinge turns about an axis not parallel to the twist's"
                )
                && msg.contains("; adjust: write body Ring's `axis` parallel"),
            "{msg}"
        );
        for axis in ["[0, 0, 1]", "[0, 0, -1]"] {
            assert!(Model::new(&twisted(axis, 0.0), None).is_ok(), "{axis}");
        }
    }

    /// Rung J.3, attempt 3 (the verifier's defect 1): a ring tilted 30
    /// degrees about x by a quaternion, its hinge's axis and its twist's
    /// written to 7 decimals (the verifier's `tilt.json`), runs; the
    /// refusal of one truly off names the angle it is off and the bound.
    #[test]
    fn a_twisted_segment_written_to_seven_digits_runs() {
        let text = r#"{"involve_scene": 6,
         "bodies": [{"name": "Ring", "kind": "hinge", "quaternion": [0.2588190, 0, 0, 0.9659258],
                     "axis": [0, -0.5, 0.8660254], "mass": 0.05,
                     "inertia": [[1e-5, 0, 0], [0, 1e-5, 0], [0, 0, 1e-5]]},
                    {"name": "Load", "kind": "slide", "position": [0, 0.05, -0.0866025],
                     "axis": [0, 0.5, -0.8660254], "mass": 0.2}],
         "drives": [{"body": "Ring", "type": "angle", "angle": [[0, 0], [0.05, 0]]}],
         "solver": {"mode": "tendon"},
         "tendons": {"cables": [{"name": "string", "EA": 500, "diameter": 0.0004, "damping": 0.01,
           "nodes": [{"type": "end", "body": "Ring", "point": [0.005, 0, 0],
                      "twist": {"radius": 0.005, "turns": 3, "axis": [0, 0, 1]}},
                     {"type": "end", "body": "Load", "point": [0.005, 0, 0]}]}]}}"#;
        let scene = involve_scene::Scene::parse(text, None).unwrap();
        assert!(Model::new(&scene, None).is_ok());
        let Err(crate::Error::Scene(msg)) = Model::new(&twisted("[0, 0.001, 1]", 0.0), None) else {
            panic!("a hinge 1e-3 rad off the twist's axis is refused");
        };
        assert!(
            msg.contains(&format!(
                "1.000e-3 rad off it, past the {:e} rad a scene's 7 digits allow",
                involve_geom::twist::TWIST_PARALLEL
            )),
            "{msg}"
        );
    }

    /// Rung J.3, "since the lay": a ring whose table starts at 1.3 rad lays
    /// the cord there, so the twist at the lay is the laid turns, 2 pi x 3,
    /// and the tension is the lay's (zero, laid at rest), not the 1.3 rad
    /// more a twist counted from the drawn pose would carry.
    #[test]
    fn a_twisted_segment_counts_its_turns_from_the_lay() {
        let sol = Solver::new(Model::new(&twisted("[0, 0, 1]", 1.3), None).unwrap()).unwrap();
        let tw = sol.last.geo[0].twist.as_ref().unwrap();
        assert!(
            (tw.theta - 6.0 * std::f64::consts::PI).abs() <= 1e-15 * tw.theta,
            "{}",
            tw.theta
        );
        assert!(
            sol.last.segs[0].p[0].abs() <= 0.0,
            "{}",
            sol.last.segs[0].p[0]
        );
    }

    /// A sleeve on a fixed core's cylinder guide (rung K.3, K.0 §7.1's
    /// lay): radius `r`, M = `m` segments over M - 1 runners, laid at rest
    /// at reach `l` / M and twist `phi` / M each, the ring an `end` on the
    /// core at z 0, the tip an `end` on a 0.01 kg slide along the axis at z
    /// `l`; `tip` is the tip's drives or loads, a scene's JSON (a key and its
    /// value, after "bodies"); mu between the fabric and the core `mu`.
    fn sleeve(m: usize, l: f64, phi: f64, r: f64, mu: f64, ea: f64, tip: &str) -> Solver {
        sleeve_at(m, (l, phi, r, mu, ea, 0.0), tip)
    }

    /// [`sleeve`] laid at the pretension `pre` (N; 0 at rest), its numbers
    /// (l, phi, r, mu, `EA`, pre).
    #[expect(
        clippy::cast_precision_loss,
        reason = "a segment count and a node's index, small and exact in f64"
    )]
    fn sleeve_at(
        m: usize,
        (l, phi, r, mu, ea, pre): (f64, f64, f64, f64, f64, f64),
        tip: &str,
    ) -> Solver {
        let turns = phi / (2.0 * std::f64::consts::PI * m as f64);
        let mut nodes = format!(
            r#"{{"type": "end", "body": "Core", "point": [{r}, 0, 0],
                 "twist": {{"radius": {r}, "axis": [0, 0, 1], "turns": {turns}}}}}"#
        );
        for k in 1..m {
            let z = l * k as f64 / m as f64;
            let _ = write!(
                nodes,
                r#", {{"type": "runner", "body": "Core", "guide": "sleeve", "point": [{r}, 0, {z}],
                     "twist": {{"turns": {turns}}}}}"#
            );
        }
        nodes += r#", {"type": "end", "body": "Tip", "point": [0, 0, 0]}"#;
        let text = format!(
            r#"{{"involve_scene": 7, "mesh_deflection": 1e-6,
             "friction": [["fabric", "rough", {mu}]],
             "bodies": [{{"name": "Core", "kind": "fixed", "material": "rough",
                          "guides": [{{"kind": "cylinder", "name": "sleeve", "axis": [0, 0, 1],
                                       "radius": {r}, "z0": 0, "z1": {z1}}}]}},
                        {{"name": "Tip", "kind": "slide", "position": [{r}, 0, {l}], "axis": [0, 0, 1], "mass": 0.01}}],
             {tip},
             "scenario": {{"gravity": [0, 0, 0], "duration": 1, "output_rate": 100}},
             "solver": {{"mode": "tendon"}},
             "tendons": {{"cables": [{{"name": "sleeve", "EA": {ea}, "diameter": 0.0004, "material": "fabric",
                                     "pretension": {pre}, "nodes": [{nodes}]}}],
                          "settings": {{"step": 0.001}}}}}}"#,
            z1 = 2.0 * l
        );
        let sc = involve_scene::Scene::parse(&text, None).unwrap();
        sc.validate().unwrap();
        Solver::new(Model::new(&sc, None).unwrap()).unwrap()
    }

    /// Rung K.3, K.0 §4: a runner's normal force and turn are its two
    /// half-segments' pressure, `N_k = T_{k-1} r phi_{k-1}^2 / (2 P_{k-1}) +
    /// T_k r phi_k^2 / (2 P_k)` and `theta_k = r phi_{k-1}^2 / (2 P_{k-1}) +
    /// r phi_k^2 / (2 P_k)`, each segment's pressure `T r phi^2 / P` also
    /// `T dP/dr` (K.0's second derivation, by virtual work: a central
    /// difference in r), and its forces along and about the axis `F_z = T_k
    /// S_k / P_k - T_{k-1} S_{k-1} / P_{k-1}`, `F_t = (T_{k-1} r^2 phi_{k-1} /
    /// P_{k-1} - T_k r^2 phi_k / P_k) / r`: each from the scene's constants
    /// (K.0 §7.1's lay: r 0.01 m, four segments of 0.1 m and 7 rad, `EA`
    /// 500 N, mu 0.3) at a state with the runners moved and turned off
    /// their lay and the tip drawn 2 mm, against the solver's evaluation.
    #[test]
    #[expect(
        clippy::many_single_char_names,
        clippy::cast_precision_loss,
        reason = "K.0's symbols, named as in the doc; a segment count, small and exact in f64"
    )]
    fn a_runners_normal_force_and_turn_are_its_half_segments_pressure() {
        let (m, l, phi, r, mu, ea): (usize, f64, f64, f64, f64, f64) =
            (4, 0.4, 28.0, 0.01, 0.3, 500.0);
        let mut sol = sleeve(m, l, phi, r, mu, ea, r#""loads": []"#);
        let (z, psi) = ([0.1003, 0.2001, 0.3004], [0.02, -0.01, 0.03]);
        let tip = 0.002;
        let rz: Vec<f64> = (0..3).flat_map(|k| [z[k], psi[k]]).collect();
        let q = vec![tip];
        let s = sol.s.clone();
        let ev = sol
            .evaluate(&q, &[0.0], &s, &[], &[], &rz, 1e-3, 1e-3, None, false)
            .unwrap();
        // the scene's constants: the nodes' places along the axis, each segment's twist
        let zs = [0.0, z[0], z[1], z[2], l + tip];
        let turn = [0.0, psi[0], psi[1], psi[2], 0.0];
        let phi0 = phi / m as f64;
        let l0 = (l / m as f64).hypot(r * phi0);
        let seg: Vec<(f64, f64, f64, f64)> = (0..m)
            .map(|j| {
                let sj = zs[j + 1] - zs[j];
                let pj = phi0 + turn[j] - turn[j + 1];
                let p = sj.hypot(r * pj);
                (sj, pj, p, ea * (p / l0 - 1.0).max(0.0))
            })
            .collect();
        let rel = |a: f64, b: f64| (a - b).abs() / b.abs().max(1e-300);
        for k in 1..m {
            let (sa, pa, la, ta) = seg[k - 1];
            let (sb, pb, lb, tb) = seg[k];
            let th = r * pa * pa / (2.0 * la) + r * pb * pb / (2.0 * lb);
            let n = ta * r * pa * pa / (2.0 * la) + tb * r * pb * pb / (2.0 * lb);
            let fz = tb * sb / lb - ta * sa / la;
            let ft = (ta * r * r * pa / la - tb * r * r * pb / lb) / r;
            let [efz, eft, en] = ev.runner_f[k - 1];
            println!(
                "runner {k}: theta {} ({th}), N {en} ({n}), F_z {efz} ({fz}), F_t {eft} ({ft})",
                ev.geo[0].theta[k]
            );
            assert!(rel(ev.geo[0].theta[k], th) < 1e-14, "theta_{k}");
            // each to the tensions' resolution: a strain of 3e-4 here, P / L0 - 1 rounding to a few
            // doubles of 1, so T to 16 eps EA and each force to that times its weight on T
            let dt = 16.0 * f64::EPSILON * ea;
            assert!((en - n).abs() <= dt * th, "N_{k}");
            assert!((efz - fz).abs() <= 2.0 * dt && (eft - ft).abs() <= 2.0 * dt * r * phi0 / l0);
        }
        // K.0 §4's two derivations of a segment's pressure agree: T r phi^2 / P = T dP/dr
        for &(sj, pj, p, t) in &seg {
            let d = 1e-7 * r;
            let dpdr = ((sj.hypot((r + d) * pj)) - (sj.hypot((r - d) * pj))) / (2.0 * d);
            assert!(
                rel(t * dpdr, t * r * pj * pj / p) < 1e-7,
                "{} {}",
                t * dpdr,
                t * r * pj * pj / p
            );
        }
    }

    /// Rung K.3, K.0 §5: the held sleeve's tension falls along it by the
    /// runners' friction, `ln(T_1 / T_M) = -(M - 1) 2 atanh(E / (2 M))`
    /// with every runner at its bound (each a factor (1 - y) / (1 + y), y =
    /// mu theta / (2 cos a) = E / (2 M)), and the sum approaches the
    /// integral's `-E` (E = mu r Phi^2 / (P cos a), the capstan's exponent
    /// over cos a: the box's law) with the ends' half-segments taken off,
    /// `-E + E / M`, as O(1 / M^2): its error `-E^3 / (12 M^2)` to second
    /// order, so it falls about four times a doubling of M.  The solver
    /// runs K.0 §7.1's lay (r 0.01 m, 0.4 m, 28 rad, mu 0.3) as M = 4, 8 and
    /// 16 segments, laid at 1 N, its tip drawn 0.02 mm and held, stiff (`EA`
    /// 1e7 N, so the lay's geometry stands to a strain of 1e-4 at the tip's
    /// thousand-odd newtons, the chain's e^E times its ring's tension); cos a
    /// is over sin a, so every runner's z binds and no psi does (K.0 §6.1:
    /// psi's demand over its bound is tan a).  Laid at a pretension, not at rest:
    /// a stiff sleeve of 8 or more runners laid at its segments' slack
    /// corner and pulled from rest halves its first step to the floor, where
    /// the rescue solves it (the rung's documented limit), and this test
    /// measures the sum, not the rescue.
    #[test]
    #[expect(
        clippy::cast_precision_loss,
        clippy::many_single_char_names,
        reason = "a segment count, small and exact in f64; K.0's symbols, named as in the doc"
    )]
    fn the_runners_sum_approaches_the_capstan_integral_as_one_over_m_squared() {
        let (l, phi, r, mu, ea): (f64, f64, f64, f64, f64) = (0.4, 28.0, 0.01, 0.3, 1e7);
        let p = l.hypot(r * phi);
        let e = mu * r * phi * phi / (p * (l / p));
        let mut errs = Vec::new();
        for m in [4, 8, 16] {
            let drive = r#""drives": [{"body": "Tip", "type": "angle", "angle": [[0, 0], [0.05, 0.00002], [0.1, 0.00002]]}]"#;
            let mut sol = sleeve_at(m, (l, phi, r, mu, ea, 1.0), drive);
            sol.advance(0.1).unwrap();
            println!(
                "M {m}: {} halvings, {} rescued, {} Newton iterations",
                sol.counters.halvings, sol.counters.rescued, sol.counters.newton_iters
            );
            let t = &sol.last.segs[0].p;
            let disc = (t[0] / t[m - 1]).ln();
            let mf = m as f64;
            let chain = -(mf - 1.0) * 2.0 * (e / (2.0 * mf)).atanh();
            let err = disc + e - e / mf;
            println!(
                "M {m}: ln(T_1 / T_M) {disc:.6} (closed form {chain:.6}), less the integral's -E + E / M: \
                 {err:.6e}, times M^2 {:.4} (-E^3 / 12 {:.4}); tensions {t:?}",
                err * mf * mf,
                -e * e * e / 12.0
            );
            assert!((disc - chain).abs() < 1e-3, "M {m}: {disc} against {chain}");
            for (k, f) in sol.last.runner_f.iter().enumerate() {
                assert!(
                    (f[0] - mu * f[2]).abs() <= 1e-6 * f[0].abs() && f[1].abs() < mu * f[2],
                    "M {m}: runner {} not at its z bound, or past its psi bound: {f:?}",
                    k + 1
                );
            }
            errs.push(err);
        }
        let (r1, r2) = (errs[0] / errs[1], errs[1] / errs[2]);
        println!("the error's ratios a doubling: {r1:.3}, {r2:.3}");
        assert!(
            (3.5..5.5).contains(&r1) && (3.5..5.5).contains(&r2),
            "{r1} {r2}"
        );
    }

    /// Rung K.3: the runner's blocks of the step's Jacobian against a
    /// central difference of its residual, column by column: the runners'
    /// rows over every unknown (the tip's rate, the held material
    /// coordinates, every runner's z and psi), their slip rows' d(mu N)/dx
    /// included, and the momentum row's runner columns (with the runner's
    /// geometric terms; its column on the tip's own rate leaves the cords'
    /// geometric stiffness out, as every momentum row's does, and is not
    /// held).  K.0 §7.1's sleeve with its tip free under a 3 N load, run
    /// 0.05 s so the chain is taut, then the step's unknowns set off the
    /// committed state so the runners are each in another regime (stuck,
    /// sliding up, sliding down, turning).
    #[test]
    #[expect(
        clippy::many_single_char_names,
        reason = "the step's symbols: h, x, n, the row r, the difference d"
    )]
    fn the_runners_jacobian_blocks_are_their_rows_central_difference() {
        let mut sol = sleeve(4, 0.4, 28.0, 0.01, 0.3, 500.0, r#""drives": []"#);
        // the tip's load (rung K.3's test: 3 N along the axis, away from the ring)
        sol.model.loads.push(crate::model::LoadTable {
            body: 1,
            point: [0.0; 3],
            t: vec![0.0, 1.0],
            f: [vec![0.0, 0.0], vec![0.0, 0.0], vec![3.0, 3.0]],
        });
        sol.advance(0.05).unwrap();
        let h = 1e-3;
        let ctx = Ctx {
            free: vec![0],
            presi: Vec::new(),
            qp: Vec::new(),
            vp: vec![0.0],
            h,
            t1: sol.t + h,
            gref: Vec::new(),
            mom0: Vec::new(),
        };
        let mut x = vec![sol.v[0] + 0.01];
        x.extend_from_slice(&sol.s);
        let off = [2e-5, 0.0, -1e-5, 3e-3, 0.0, -2e-3];
        x.extend(sol.rz.iter().zip(off).map(|(z, d)| z + d));
        let (r0, jm, _) = sol.system(&x, &ctx).unwrap();
        let n = x.len();
        let rb = 1 + sol.model.ns;
        let mut worst = 0.0_f64;
        for c in 0..n {
            let d = 1e-7 * x[c].abs().max(1e-3);
            let mut xp = x.clone();
            let mut xm = x.clone();
            xp[c] += d;
            xm[c] -= d;
            let (rp, _, _) = sol.system(&xp, &ctx).unwrap();
            let (rm, _, _) = sol.system(&xm, &ctx).unwrap();
            for row in 0..n {
                let runner_row = row >= rb;
                let momentum_rz = row == 0 && c >= rb;
                if !(runner_row || momentum_rz) {
                    continue;
                }
                let fd = (rp[row] - rm[row]) / (2.0 * d);
                let an = jm[row * n + c];
                let scale = (0..n)
                    .map(|cc| jm[row * n + cc].abs())
                    .fold(r0[row].abs(), f64::max);
                let e = (fd - an).abs() / scale;
                worst = worst.max(e);
                assert!(
                    e < 1e-6,
                    "row {row}, column {c}: the Jacobian {an}, the central difference {fd} (scale {scale})"
                );
            }
        }
        println!(
            "the runner's blocks against the central difference: worst {worst:e} of each row's scale"
        );
    }

    /// The strings' scene (rung K.4, K.0 §7.3, the ladder's
    /// `sleeve_strings` with its ring free): a sleeve, one twisted segment
    /// of reach `S` 0.168 m on the core's cylinder guide (r 0.0137 m, `EA`
    /// 500 N, laid at rest untwisted) from an end on the fixed core to an
    /// end on a free ring turning about the core's axis, declaring
    /// `bears_on` the strings' via; the strings (`EA` 2000 N, mu 0.3
    /// against the core by the table) from a 0.5 kg weight's slide over the
    /// via (a right angle) to a 0.2 kg counterweight's, each slide along its
    /// strand, laid at the steady slip's tensions (the ladder's).
    fn strings_scene() -> Solver {
        let text = r#"{"involve_scene": 7, "mesh_deflection": 1e-6,
         "friction": [["thread", "rough", 0.3]],
         "bodies": [
          {"name": "Core", "kind": "fixed", "material": "rough",
           "guides": [{"kind": "cylinder", "name": "core", "axis": [0, 0, 1], "radius": 0.0137,
                       "z0": 0, "z1": 0.168}]},
          {"name": "Ring", "kind": "hinge", "position": [0, 0, 0.168], "axis": [0, 0, 1], "mass": 0.05,
           "inertia": [[1e-5, 0, 0], [0, 1e-5, 0], [0, 0, 1e-5]]},
          {"name": "Weight", "kind": "slide", "position": [0.1, 0, 0], "axis": [1, 0, -1], "mass": 0.5},
          {"name": "Counter", "kind": "slide", "position": [-0.3, 0, -0.2], "axis": [-1, 0, -1], "mass": 0.2}],
         "scenario": {"gravity": [0, 0, -9.81], "duration": 1, "output_rate": 1000},
         "solver": {"mode": "tendon"},
         "tendons": {"cables": [
          {"name": "sleeve", "EA": 500, "diameter": 0.0004,
           "nodes": [{"type": "end", "body": "Core", "point": [0.0137, 0, 0],
                      "twist": {"radius": 0.0137, "axis": [0, 0, 1], "turns": 0,
                                "bears_on": [{"cable": "strings", "node": 1}]}},
                     {"type": "end", "body": "Ring", "point": [0.0137, 0, 0]}]},
          {"name": "strings", "EA": 2000, "diameter": 0.001, "material": "thread",
           "pretension": [2.7089001950955347, 1.6909725256947905],
           "nodes": [{"type": "end", "body": "Weight", "point": [0, 0, 0]},
                     {"type": "via", "body": "Core", "point": [0, 0, 0.1]},
                     {"type": "end", "body": "Counter", "point": [0, 0, 0]}]}],
          "settings": {"step": 0.0001}}}"#;
        let sc = involve_scene::Scene::parse(text, None).unwrap();
        sc.validate().unwrap();
        Solver::new(Model::new(&sc, None).unwrap()).unwrap()
    }

    /// Rung K.4 (goal-v1.10.0's item 3, K.0 §7.3): a via that a sleeve's
    /// pressure bears on holds while `T_high <= e^(mu theta) T_low + mu N`,
    /// N the bearing segment's pressure `T r phi^2 / P` and mu the via's
    /// own.  The added term is derived from [`strings_scene`]'s constants:
    /// the ring turned phi = 2 rad, so P = sqrt(S^2 + (r phi)^2), T = `EA`
    /// (P / S - 1) (laid at rest untwisted: L0 = S), N = T r phi^2 / P, mu =
    /// 0.3 (the table's thread on rough), e = e^(mu pi / 2) (the strands at a
    /// right angle, each slide along its own, so the turn holds as they
    /// move).  At a state with the strings held (`ds` = 0):
    ///
    /// - the solver's pressure on the via is N, and the sleeve's tension T;
    /// - the weight drawn 1 mm, its strand's tension past e times the
    ///   counter's by more than mu N: the via's row is `-(T_w - e T_c - mu
    ///   N)` (the slip's corner), mu N to roundoff of the tensions; with
    ///   the bearing taken off the model it is `-(T_w - e T_c)`;
    /// - the weight drawn 0.02 mm, the excess under mu N: the row is 0 (it
    ///   holds), and without the bearing it slips;
    /// - the row's Jacobian, the ring's column (where N moves) included,
    ///   against its central difference (E.1's lesson: the bound moves
    ///   with the unknowns).
    #[test]
    #[expect(
        clippy::many_single_char_names,
        clippy::too_many_lines,
        reason = "K.0 §7.3's symbols, named as in the doc; one scene's three states in the doc's order"
    )]
    fn a_via_a_sleeve_bears_on_holds_by_its_pressure() {
        let (s_reach, r, ea, mu, phi) = (0.168_f64, 0.0137_f64, 500.0_f64, 0.3_f64, 2.0_f64);
        let p = s_reach.hypot(r * phi);
        let t = ea * (p / s_reach - 1.0);
        let n_derived = t * r * phi * phi / p;
        let e = (mu * std::f64::consts::FRAC_PI_2).exp();
        println!(
            "derived: P {p} m, T {t} N, N {n_derived} N, mu N {} N, e {e}",
            mu * n_derived
        );
        let h = 1e-3;
        let ctx = Ctx {
            free: vec![0, 1, 2],
            presi: Vec::new(),
            qp: Vec::new(),
            vp: vec![0.0; 3],
            h,
            t1: h,
            gref: Vec::new(),
            mom0: Vec::new(),
        };
        // the via's row: after the three momentum rows, the strings' one material coordinate
        let row = 3;
        let mut x = vec![0.0; 3];
        let at = |sol: &mut Solver, dw: f64, x: &[f64]| {
            sol.q = vec![phi, dw, 0.0];
            let mut xx = x.to_vec();
            xx.extend_from_slice(&sol.s);
            sol.system(&xx, &ctx).unwrap()
        };
        for (dw, holds) in [(1e-3, false), (2e-5, true)] {
            let mut sol = strings_scene();
            let (rr, _, ev) = at(&mut sol, dw, &x);
            let bear = sol.bearing(&ev, 0);
            assert_eq!((bear.len(), bear[0].0, bear[0].1), (1, 1, 1));
            let (n, ts) = (bear[0].2, ev.segs[0].p[0]);
            let (tw, tc) = (ev.segs[1].p[0], ev.segs[1].p[1]);
            let theta = ev.geo[1].theta[1];
            let excess = tw - e * tc;
            println!(
                "weight drawn {dw} m: sleeve T {ts} N, N {n} N, T_w {tw} N, T_c {tc} N, the via's \
                 turn {theta}, excess {excess} N, row {}",
                rr[row]
            );
            assert!(
                (theta - std::f64::consts::FRAC_PI_2).abs() < 1e-14,
                "{theta}"
            );
            // T and N to the strain's resolution (P / S - 1 rounding to a few doubles of 1)
            let dt = 16.0 * f64::EPSILON * ea;
            assert!((ts - t).abs() <= dt, "T {ts} against {t}");
            assert!(
                (n - n_derived).abs() <= dt * r * phi * phi / p,
                "N {n} against {n_derived}"
            );
            let tol = 64.0 * f64::EPSILON * tw;
            let mut bare = strings_scene();
            bare.model.bears.clear();
            let (rb, _, _) = at(&mut bare, dw, &x);
            assert!(
                excess > 0.0,
                "the weight's strand outweighs the via's capstan"
            );
            assert!(
                (rb[row] + excess).abs() <= tol,
                "bare: {} against {}",
                rb[row],
                -excess
            );
            if holds {
                assert!(excess < mu * n_derived);
                assert!(rr[row] == 0.0, "held: {}", rr[row]);
            } else {
                assert!(excess > mu * n_derived);
                let added = rr[row] + excess;
                println!("the row's added term {added} N, mu N {}", mu * n_derived);
                assert!((added - mu * n_derived).abs() <= tol + mu * dt, "{added}");
            }
        }
        // the via's row's Jacobian against its central difference, at a slip, the ring turning
        x = vec![0.3, 0.01, -0.01];
        let mut sol = strings_scene();
        let (r0, jm, _) = at(&mut sol, 1e-3, &x);
        let nn = r0.len();
        let scale = (0..nn)
            .map(|c| jm[row * nn + c].abs())
            .fold(r0[row].abs(), f64::max);
        let mut xs = x.clone();
        xs.extend_from_slice(&sol.s);
        for c in 0..nn {
            let d = 1e-7 * xs[c].abs().max(1e-3);
            let (mut xp, mut xm) = (xs.clone(), xs.clone());
            xp[c] += d;
            xm[c] -= d;
            sol.q = vec![phi, 1e-3, 0.0];
            let (rp, _, _) = sol.system(&xp, &ctx).unwrap();
            let (rm, _, _) = sol.system(&xm, &ctx).unwrap();
            let fd = (rp[row] - rm[row]) / (2.0 * d);
            let an = jm[row * nn + c];
            println!("the via's row, column {c}: the Jacobian {an}, the central difference {fd}");
            assert!(
                (fd - an).abs() / scale < 1e-6,
                "column {c}: {an} against {fd}"
            );
        }
        // the ring's column alone carries mu h dN/dphi, 1e-3 against the row's 2e4 scale: held
        // to its own size, at a step where the difference's truncation (phi^4's third
        // derivative over d^2, about 1e-12 of it) and its roundoff (the tensions' 16 eps EA,
        // 2e-12 N, over 2 d h, 2e-10 of it) are both under 1e-6 of it
        let d = 1e-3;
        let (mut xp, mut xm) = (xs.clone(), xs.clone());
        xp[0] += d;
        xm[0] -= d;
        let (rp, _, _) = sol.system(&xp, &ctx).unwrap();
        let (rm, _, _) = sol.system(&xm, &ctx).unwrap();
        let fd = (rp[row] - rm[row]) / (2.0 * d);
        let an = jm[row * nn];
        println!("the ring's column at d = {d}: the Jacobian {an}, the central difference {fd}");
        assert!((fd - an).abs() <= 1e-6 * an.abs(), "{an} against {fd}");
    }

    /// Rung K.4: a sleeve segment's whole pressure on its core
    /// ([`crate::runner::pressure`], what its `bears_on` adds to a node's
    /// bound) is `T r phi^2 / P` from the scene's constants and twice the
    /// half each of its nodes carries, and its gradient over the tip's
    /// coordinate and the runner block is its central difference.  K.0
    /// §7.1's sleeve (four segments of 0.1 m and 7 rad, r 0.01 m, `EA`
    /// 500 N) with the runners moved and turned off their lay and the tip
    /// drawn 2 mm, as `a_runners_normal_force_and_turn_are_its_half_segments_pressure`.
    #[test]
    #[expect(
        clippy::many_single_char_names,
        reason = "K.0's symbols, named as in the doc"
    )]
    fn a_sleeve_segments_pressure_is_its_law_and_its_gradient_its_difference() {
        let (r, ea, phi0, l0) = (0.01_f64, 500.0_f64, 7.0_f64, 0.1_f64.hypot(0.07));
        let mut sol = sleeve(4, 0.4, 28.0, r, 0.3, ea, r#""loads": []"#);
        let rz = vec![0.1003, 0.02, 0.2001, -0.01, 0.3004, 0.03];
        let s = sol.s.clone();
        let nr = rz.len();
        let ns = sol.model.ns;
        let mut at = |q: f64, rz: &[f64], j: usize| {
            let ev = sol
                .evaluate(&[q], &[0.0], &s, &[], &[], rz, 1e-3, 1e-3, None, false)
                .unwrap();
            let sg = &ev.segs[0];
            let law = crate::runner::SegLaw {
                t: sg.p[j],
                kk: sg.kk[j],
                dt_ds: &sg.dpds[j * ns..(j + 1) * ns],
            };
            let sev = ev.sleeves[0].as_ref().unwrap();
            let (n, g) = crate::runner::pressure(sev, &law, j, (1, ns, nr));
            (n, g, sev.segs[j].th(sev.r), sg.p[j])
        };
        // segment 1, from runner 1 (z 0.1003, psi 0.02) to runner 2 (z 0.2001, psi -0.01)
        let j = 1;
        let (sj, pj) = (0.2001_f64 - 0.1003, phi0 + 0.02 + 0.01);
        let p = sj.hypot(r * pj);
        let t = ea * (p / l0 - 1.0);
        let (n, g, th, tp) = at(0.002, &rz, j);
        println!(
            "segment {j}: N {n} N, T r phi^2 / P {}, 2 T th {}",
            t * r * pj * pj / p,
            2.0 * tp * th
        );
        assert!((n - 2.0 * tp * th).abs() <= 4.0 * f64::EPSILON * n);
        assert!((n - t * r * pj * pj / p).abs() <= 16.0 * f64::EPSILON * ea * r * pj * pj / p);
        let mut worst = 0.0_f64;
        for c in 0..=nr {
            let d = 1e-7;
            let (np, nm, an) = if c == 0 {
                (at(0.002 + d, &rz, j).0, at(0.002 - d, &rz, j).0, g.q[0])
            } else {
                let (mut rp, mut rm) = (rz.clone(), rz.clone());
                rp[c - 1] += d;
                rm[c - 1] -= d;
                (at(0.002, &rp, j).0, at(0.002, &rm, j).0, g.rz[c - 1])
            };
            let fd = (np - nm) / (2.0 * d);
            let e = (fd - an).abs() / n.max(an.abs());
            worst = worst.max(e);
            println!("column {c}: the gradient {an}, the central difference {fd}");
            assert!(e < 1e-6, "column {c}: {an} against {fd}");
        }
        println!("worst {worst:e} of the column's scale");
    }

    /// Rung K.3: a runner stops at its track's end and the end carries the
    /// rest.  K.0 §7.1's sleeve drawn 2 mm (`sleeve_friction`'s lay and
    /// table), its track ending 0.1 mm past the tip-side runner's laid place,
    /// short of the 0.32 mm it slides with the track open: that runner ends
    /// at z1 to the double, its force along the guide past its friction's
    /// bound (the end's share), and the run halves no step.
    #[test]
    fn a_runner_stops_at_its_tracks_end_and_the_end_carries_the_rest() {
        let drive = r#""drives": [{"body": "Tip", "type": "angle", "angle": [[0, 0], [0.2, 0.002], [0.3, 0.002]]}]"#;
        let mut open = sleeve(4, 0.4, 28.0, 0.01, 0.3, 500.0, drive);
        open.advance(0.3).unwrap();
        let z1 = 0.3 + 1e-4;
        let mut sol = sleeve(4, 0.4, 28.0, 0.01, 0.3, 500.0, drive);
        if let Some(sl) = sol.model.cables[0].sleeve.as_mut() {
            sl.track.1 = z1;
        }
        sol.advance(0.3).unwrap();
        println!(
            "the tip-side runner open {} m, on a track ending at {z1} m {} m; its F_z {} N against mu N {} N",
            open.rz[4],
            sol.rz[4],
            sol.last.runner_f[2][0],
            0.3 * sol.last.runner_f[2][2]
        );
        assert!(open.rz[4] > z1, "the open track lets it past z1");
        assert!((sol.rz[4] - z1).abs() <= f64::EPSILON * z1, "{}", sol.rz[4]);
        assert!(sol.last.runner_f[2][0] > 0.3 * sol.last.runner_f[2][2]);
        assert_eq!((sol.counters.halvings, sol.counters.rescued), (0, 0));
    }

    /// Rung K.9 (K.6's verify note 4, minor: the `z0` branch untested): the
    /// track's other end.  The sleeve of
    /// [`a_runner_stops_at_its_tracks_end_and_the_end_carries_the_rest`] laid
    /// at 25 N, its tip drawn back 40 mm, so the runners follow it towards
    /// the core's base (runner 1 from 0.1 m to 0.0928 m on the open track,
    /// measured); its track starting at 0.095 m stops runner 1 there, to the
    /// double, past its bound towards z0 (the end's share), and
    /// [`crate::run::runner_end`] names `z0`, the event's and the friction
    /// split's condition, where on the open track it names none.
    #[test]
    fn a_runner_stops_at_its_tracks_start_and_is_named_there() {
        let drive = r#""drives": [{"body": "Tip", "type": "angle", "angle": [[0, 0], [0.2, -0.04], [0.3, -0.04]]}]"#;
        let lay = (0.4, 28.0, 0.01, 0.3, 500.0, 25.0);
        let mut open = sleeve_at(4, lay, drive);
        open.advance(0.3).unwrap();
        let z0 = 0.095;
        let mut sol = sleeve_at(4, lay, drive);
        if let Some(sl) = sol.model.cables[0].sleeve.as_mut() {
            sl.track.0 = z0;
        }
        sol.advance(0.3).unwrap();
        let [fz, _, n] = sol.last.runner_f[0];
        println!(
            "runner 1 open {} m, on a track starting at {z0} m {} m; its F_z {fz} N against mu N {} N; \
             named {:?} (open {:?})",
            open.rz[0],
            sol.rz[0],
            0.3 * n,
            crate::run::runner_end(&sol, 0),
            crate::run::runner_end(&open, 0)
        );
        assert!(open.rz[0] < z0, "the open track lets it past z0");
        assert_eq!(crate::run::runner_end(&open, 0), None);
        assert!((sol.rz[0] - z0).abs() <= f64::EPSILON * z0, "{}", sol.rz[0]);
        assert!(-fz > 0.3 * n, "the end carries the rest");
        assert_eq!(crate::run::runner_end(&sol, 0), Some("z0"));
        assert_eq!((sol.counters.halvings, sol.counters.rescued), (0, 0));
    }

    /// Rung K.9 (the owner's ruling (a) of 2026-12-01): a runner's slips
    /// are booked as `node` at their rows' work, `(mu N + cd |dx|) |dx|`
    /// a row, z's on dz and psi's on the arc r dpsi, N the step's end and
    /// cd `NODE_DRAG / h`: each row is a Coulomb box on mu N with the node
    /// drag.  K.3 booked the elastic energy the move releases at the step's
    /// end coordinates, which is that work plus the move's Bregman gap, and
    /// 13-sheath-core, whose runners' angles slip, walked at 3.5 times its
    /// energy bound under it; no case before it had a runner's angle slip.
    /// So this case makes one slip: a light lay (2 rad a segment, under the
    /// angle's lock at 2 / mu, K.0 §6.1) on a ring that turns 1 rad, laid at
    /// a pretension in balance (no runner starts out of its box, so no
    /// release is booked).  Each committed step's `node` is held to the sum
    /// of its rows' work to the sum's rounding (K.3's release differs from it
    /// by the gap, orders of magnitude past that), the angles' share of the
    /// work is more than a quarter (0.39 measured: the angles slip, not only
    /// the places), and the run
    /// halves no step, so each step the hook sees is one commit.
    #[test]
    #[expect(
        clippy::cast_precision_loss,
        clippy::many_single_char_names,
        reason = "a node's index, small and exact in f64; K.0's symbols, named as in the doc"
    )]
    fn a_runners_slips_are_booked_at_their_rows_work_its_angles_too() {
        let (m, l, r, mu, ea, pre, phi) = (4_usize, 0.4, 0.01, 0.3, 500.0, 5.0, 8.0);
        let turns = phi / (2.0 * std::f64::consts::PI * m as f64);
        assert!(
            phi / (m as f64) < 2.0 / mu,
            "every runner's angle below its lock"
        );
        let mut nodes = format!(
            r#"{{"type": "end", "body": "Core", "point": [{r}, 0, 0],
                 "twist": {{"radius": {r}, "axis": [0, 0, 1], "turns": {turns}}}}}"#
        );
        for k in 1..m {
            let z = l * k as f64 / m as f64;
            let _ = write!(
                nodes,
                r#", {{"type": "runner", "body": "Core", "guide": "sleeve", "point": [{r}, 0, {z}],
                     "twist": {{"turns": {turns}}}}}"#
            );
        }
        nodes += r#", {"type": "end", "body": "Ring", "point": [0.01, 0, 0]}"#;
        let text = format!(
            r#"{{"involve_scene": 7, "mesh_deflection": 1e-6,
             "friction": [["fabric", "rough", {mu}]],
             "bodies": [{{"name": "Core", "kind": "fixed", "material": "rough",
                          "guides": [{{"kind": "cylinder", "name": "sleeve", "axis": [0, 0, 1],
                                       "radius": {r}, "z0": 0, "z1": {z1}}}]}},
                        {{"name": "Ring", "kind": "hinge", "position": [0, 0, {l}], "axis": [0, 0, 1],
                          "mass": 0.01, "inertia": [[1e-6, 0, 0], [0, 1e-6, 0], [0, 0, 1e-6]]}}],
             "drives": [{{"body": "Ring", "type": "angle", "angle": [[0, 0], [0.2, 1], [0.3, 1]]}}],
             "scenario": {{"gravity": [0, 0, 0], "duration": 1, "output_rate": 100}},
             "solver": {{"mode": "tendon"}},
             "tendons": {{"cables": [{{"name": "sleeve", "EA": {ea}, "diameter": 0.0004, "material": "fabric",
                                     "pretension": {pre}, "nodes": [{nodes}]}}],
                          "settings": {{"step": 0.001}}}}}}"#,
            z1 = 2.0 * l
        );
        let sc = involve_scene::Scene::parse(&text, None).unwrap();
        sc.validate().unwrap();
        let mut sol = Solver::new(Model::new(&sc, None).unwrap()).unwrap();
        let mus: Vec<f64> = sol.model.runners.iter().map(|rr| rr.mu).collect();
        let mut prev = (sol.t, sol.rz.clone(), sol.e_node);
        let (mut worst, mut steps, mut on_z, mut on_psi) = (0.0_f64, 0, 0.0, 0.0);
        sol.advance_until(0.3, &mut |s: &Solver| {
            let h = s.t - prev.0;
            let cd = NODE_DRAG / h;
            let mut work = Vec::new();
            for (ri, mu) in mus.iter().enumerate() {
                let n = s.last.runner_f[ri][2];
                let r = s.last.sleeves[0].as_ref().map_or(0.0, |e| e.r);
                for (col, len) in [(2 * ri, 1.0), (2 * ri + 1, r)] {
                    let dx = (len * (s.rz[col] - prev.1[col])).abs();
                    let w = (mu * n + cd * dx) * dx;
                    if col % 2 == 0 {
                        on_z += w;
                    } else {
                        on_psi += w;
                    }
                    work.push(w);
                }
            }
            let sum = super::pairwise_sum(&work);
            let booked = s.e_node - prev.2;
            worst = worst.max((booked - sum).abs() / (8.0 * f64::EPSILON * s.e_node.max(sum)));
            steps += 1;
            prev = (s.t, s.rz.clone(), s.e_node);
            None
        })
        .unwrap();
        println!(
            "{steps} steps: node {} J, the rows' work along z {on_z:e} J and about the axis \
             {on_psi:e} J, the worst step's difference {worst:.3} of 8 eps of node",
            sol.e_node
        );
        assert_eq!((sol.counters.halvings, sol.counters.rescued), (0, 0));
        assert!(
            on_psi > 0.25 * (on_z + on_psi),
            "the angles slip: more than a quarter of the work"
        );
        assert!(worst <= 1.0, "each step's node its rows' work");
    }

    /// The coupling's scene (rung U.3): `Pinion` (a hinge about x at (0, 0,
    /// 0.1), inertia `I_A` about its axis) and `Gear` (about x at (0, 0.03,
    /// 0.1), `I_B`) meshing outside each other by their pitch radii
    /// `R_A` and `R_B` (centre distance 0.03 = `R_A` + `R_B`, so rho = -`R_A` /
    /// `R_B`, U.0's section 8), with `backlash` and the pinion's `drive` as
    /// given, and the tie cord between two fixed bodies every tendon scene
    /// needed before 2.0.0 (rung AN.4).  Centres of mass on the axes: gravity turns neither gear.
    const I_A: f64 = 2e-6;
    const I_B: f64 = 1e-5;
    const R_A: f64 = 0.01;
    const R_B: f64 = 0.02;

    fn geared(backlash: f64, drive: &str) -> Solver {
        let text = format!(
            r#"{{"involve_scene": 8,
             "bodies": [{{"name": "Frame", "kind": "fixed"}},
                        {{"name": "Anchor", "kind": "fixed", "position": [0, 0.5, 0]}},
                        {{"name": "Pinion", "kind": "hinge", "position": [0, 0, 0.1], "axis": [1, 0, 0],
                          "mass": 0.01, "inertia": [[{I_A}, 0, 0], [0, 1e-6, 0], [0, 0, 1e-6]]}},
                        {{"name": "Gear", "kind": "hinge", "position": [0, 0.03, 0.1], "axis": [1, 0, 0],
                          "mass": 0.03, "inertia": [[{I_B}, 0, 0], [0, 5e-6, 0], [0, 0, 5e-6]]}}],
             "drives": [{drive}],
             "solver": {{"mode": "tendon"}},
             "tendons": {{"cables": [{{"name": "tie", "EA": 2000, "diameter": 0.001, "slack": 0.05,
                                     "nodes": [{{"type": "end", "body": "Frame", "point": [0, 0, 0.1]}},
                                               {{"type": "end", "body": "Anchor", "point": [0, 0, 0.1]}}]}}],
                          "couplings": [{{"name": "mesh", "body_a": "Pinion", "body_b": "Gear",
                                          "pitch_radius_a": {R_A}, "pitch_radius_b": {R_B},
                                          "backlash": {backlash}}}]}}}}"#
        );
        let sc = involve_scene::Scene::parse(&text, None).unwrap();
        sc.validate().unwrap();
        Solver::new(Model::new(&sc, None).unwrap()).unwrap()
    }

    /// Both gears free, a step of h from the solver's state.
    fn geared_ctx(sol: &Solver, h: f64) -> Ctx {
        Ctx {
            free: vec![0, 1],
            presi: Vec::new(),
            qp: Vec::new(),
            vp: vec![0.0, 0.0],
            h,
            t1: sol.t + h,
            gref: Vec::new(),
            mom0: Vec::new(),
        }
    }

    /// Rung U.3's pass line (a): the coupling's Jacobian blocks against the
    /// central difference of the rows, in each of the mid form's three
    /// pieces (open inside the band, seated at its top, at its bottom),
    /// every block of the 3 x 3 system x = (`v_A`, `v_B`, lc), and the
    /// blocks' values derived from the scene's constants: rho = -`R_A` /
    /// `R_B`, gam = h^2 / mmax with mmax = `I_B` (the larger inertia), the
    /// momentum rows' columns `-J` (-1 on b's, rho on a's), the seated row's
    /// `h J / gam`, the open row's 1 on lc.  The band is the backlash's
    /// half, beta = b / 2, and each piece's x is chosen by its own test on
    /// z = phi - gam lc, phi = h (`v_B` - rho `v_A`) from the lay.
    #[test]
    #[expect(
        clippy::float_cmp,
        reason = "each block is one product of the scene's constants: equal to the bit"
    )]
    #[expect(
        clippy::many_single_char_names,
        reason = "the row's quantities, named as in the doc"
    )]
    fn a_couplings_jacobian_blocks_are_their_rows_central_difference_in_each_piece() {
        let b = 0.02;
        let mut sol = geared(b, "");
        let h = 1e-3;
        let ctx = geared_ctx(&sol, h);
        let rho = -R_A / R_B;
        let c = &sol.model.couplings[0];
        assert_eq!((c.a, c.b, c.rho, c.beta), (0, 1, rho, b / 2.0));
        const { assert!(I_B > I_A, "mmax is the gear's") };
        let gam = h * h / I_B;
        let beta = b / 2.0;
        // (piece, x), lc in units of beta / gam: open (phi = 0.4 beta, gam lc = 0.3 beta, z =
        // 0.1 beta), seated at the top (phi = 1.5 beta, gam lc = -2 beta), at the bottom
        let at = |phi: f64, lc: f64| vec![0.25 * phi / h / -rho, 0.75 * phi / h, lc * beta / gam];
        for (piece, x) in [
            (0_i8, at(0.4 * beta, 0.3)),
            (1, at(1.5 * beta, -2.0)),
            (-1, at(-1.5 * beta, 2.0)),
        ] {
            let phi = h * (x[1] - rho * x[0]);
            let z = phi - gam * x[2];
            let want = if z > beta {
                1
            } else if z < -beta {
                -1
            } else {
                0
            };
            assert_eq!(want, piece, "x {x:?} is in its piece");
            let (r0, jm, _) = sol.system(&x, &ctx).unwrap();
            let n = x.len();
            assert_eq!(n, 3);
            // the blocks from the constants
            assert_eq!((jm[2], jm[n + 2]), (rho, -1.0), "momentum rows' -J");
            if piece == 0 {
                assert_eq!(&jm[2 * n..], &[0.0, 0.0, 1.0], "open: r = lc");
                assert_eq!(r0[2], x[2]);
            } else {
                assert_eq!(
                    &jm[2 * n..],
                    &[-h * rho / gam, h / gam, 0.0],
                    "seated: h J / gam"
                );
                let edge = f64::from(piece) * beta;
                assert!(((r0[2] - (phi - edge) / gam) / r0[2]).abs() < 1e-12);
            }
            let mut worst = 0.0_f64;
            for col in 0..n {
                let d = 1e-7 * x[col].abs().max(1e-3);
                let (mut xp, mut xm) = (x.clone(), x.clone());
                xp[col] += d;
                xm[col] -= d;
                let (rp, _, _) = sol.system(&xp, &ctx).unwrap();
                let (rm, _, _) = sol.system(&xm, &ctx).unwrap();
                for row in 0..n {
                    let fd = (rp[row] - rm[row]) / (2.0 * d);
                    let an = jm[row * n + col];
                    let scale = (0..n)
                        .map(|cc| jm[row * n + cc].abs())
                        .fold(r0[row].abs(), f64::max);
                    let e = (fd - an).abs() / scale;
                    worst = worst.max(e);
                    assert!(
                        e < 1e-6,
                        "piece {piece}: row {row}, column {col}: the Jacobian {an}, the central difference {fd}"
                    );
                }
            }
            println!(
                "the coupling's blocks, piece {piece}: worst {worst:e} of each row's scale against the central difference"
            );
        }
    }

    /// Rung U.3's pass line (b): at backlash 0 the coupling's row is the
    /// equality d = 0, `phi / gam` whatever the multiplier (the mid form's
    /// open branch never taken), and a run of the pinion on a motor (stall
    /// torque 0.01 N m, no-load 50 rad/s, the rack case's line) holds d to
    /// within the solve's tolerance, `newton_tol gam` (the row's residual
    /// `phi / gam` under `newton_tol`), with no least-norm direction taken
    /// and no step halved.  The gear's motion is the ratio's: `q_B` = rho `q_A`.
    /// The reduced inertia at the pinion, `I_A` + rho^2 `I_B`, takes the motor's
    /// torque, so the multiplier at the last step is the gear's own balance,
    /// `I_B` `dv_B` / h (no other torque on the gear).  The row's gam is its own
    /// (rung AI.6, `gam_row`): the gear's coordinate, the one it moves most
    /// (|rho| = 1/2 < 1), its mass the train's at the gear, `I_B + I_A / rho^2`,
    /// the mesh without backlash turning the pinion with it.
    #[test]
    fn a_coupling_at_backlash_zero_is_the_equality_and_takes_no_least_norm_direction() {
        let mut sol = geared(
            0.0,
            r#"{"body": "Pinion", "type": "motor", "stall_torque": 0.01, "noload_speed": 50}"#,
        );
        let h = sol.model.h;
        let ctx = geared_ctx(&sol, h);
        let rho = -R_A / R_B;
        let gam = h * h / (I_B + I_A / (rho * rho));
        // the row at the tie z = 0 and either side: phi / gam, never lc
        for (va, lc) in [(1.0, 0.0), (1.0, h * (0.5 - rho) / gam), (-3.0, 5.0)] {
            let x = [va, 0.5, lc];
            let (r, jm, _) = sol.system(&x, &ctx).unwrap();
            let phi = h * (x[1] - rho * x[0]);
            assert!((r[2] - phi / gam).abs() <= 1e-12 * (phi / gam).abs());
            assert!(jm[2 * 3 + 2].abs() <= 0.0, "no lc column");
        }
        sol.advance(0.05).unwrap();
        let tol = sol.model.newton_tol;
        let d = sol.q[1] - rho * sol.q[0];
        println!(
            "backlash 0: q_A {} rad, d {d:e} rad against newton_tol gam {:e}; {:?}",
            sol.q[0],
            tol * gam,
            sol.counters
        );
        assert!(sol.q[0] > 0.1, "the pinion turned");
        assert!(d.abs() <= tol * gam, "d = 0 to the solve");
        assert_eq!(sol.counters.least_norm, 0, "no least-norm direction");
        assert_eq!(sol.counters.halvings, 0, "no step halved");
        let lb = I_B * sol.dv[1] / h;
        assert!(
            (sol.lc[0] - lb).abs() <= 1e-6 * lb.abs(),
            "lc {} is the gear's balance {lb}",
            sol.lc[0]
        );
    }

    /// Rung U.3's pass line (c): the rescue's active set (`sig`) carries a
    /// code a coupling (0 open, 1 seated at the bottom, 2 at the top, 3 the
    /// equality), and `fixed_reach` the seated row's reach from the step's
    /// start coordinates, (ulp(`q1_B`) + |rho| ulp(`q1_A`) + ulp(lay)) / gam,
    /// 0 for an open row (lc, an unknown's alone).  The scene is turned
    /// first (q away from 0, so each ulp is the coordinates', not the
    /// smallest double's).  gam is the row's own (rung AI.6): `h^2 / I_B`
    /// with backlash, `h^2 / (I_B + I_A / rho^2)` at backlash 0 (the train's
    /// mass at the gear, the equality turning the pinion with it).
    #[test]
    fn a_couplings_row_is_in_the_rescues_sig_and_fixed_reach() {
        let b = 0.02;
        let beta = b / 2.0;
        for (backlash, phi, lc, code) in [
            (b, 0.4 * beta, 0.3, 0_u8),
            (b, -1.5 * beta, 2.0, 1),
            (b, 1.5 * beta, -2.0, 2),
            (0.0, 0.3 * beta, 0.0, 3),
        ] {
            let mut sol = geared(backlash, "");
            sol.q = vec![0.7, -0.35];
            let h = 1e-3;
            let ctx = geared_ctx(&sol, h);
            let rho = -R_A / R_B;
            let gam = if backlash > 0.0 {
                h * h / I_B
            } else {
                h * h / (I_B + I_A / (rho * rho))
            };
            // lc in units of beta / gam, as the Jacobian's test takes each piece
            let x = [0.25 * phi / h / -rho, 0.75 * phi / h, lc * beta / gam];
            sol.rescue = Rescue::Slide;
            let (r, _, ev) = sol.system(&x, &ctx).unwrap();
            sol.rescue = Rescue::Off;
            // the tie cord's one segment (taut or not), then the coupling's code
            assert_eq!(sol.sig.len(), 2, "{:?}", sol.sig);
            assert_eq!(sol.sig[1], code, "the coupling's code");
            let reach = sol.fixed_reach(&ev, &ctx, r.len());
            let lay = sol.model.couplings[0].lay;
            let want = if code == 0 {
                0.0
            } else {
                (ulp(ev.q1[1]) + rho.abs() * ulp(ev.q1[0]) + ulp(lay)) / gam
            };
            println!("code {code}: the row's reach {:e} N m", reach[2]);
            assert!(
                (reach[2] - want).abs() <= 0.0,
                "code {code}: reach {} for {want}",
                reach[2]
            );
            assert!(code == 0 || reach[2] > 0.0);
        }
    }

    /// The rack of `tests/cases/coupling_rack` written either way round
    /// (rung U.3, attempt 1's verifier's finding: the slide-first form, a
    /// slide a and a hinge b given `pitch_radius_b`, which U.2's reader
    /// takes, was refused): the slide-first rho is the pinion-first one's
    /// inverse from the same pose, and the two runs of the motor are one
    /// motion, the rack's travel `-r q_P` in both, to the solve's
    /// tolerance on the row (`newton_tol` gam, in each form's own b units).
    #[test]
    fn a_coupling_rack_written_slide_first_is_the_same_mesh() {
        const R: f64 = 0.01;
        const M_RACK: f64 = 0.2;
        let rack = |first: &str, second: &str, key: &str| {
            let text = format!(
                r#"{{"involve_scene": 8,
                 "bodies": [{{"name": "Frame", "kind": "fixed"}},
                            {{"name": "Anchor", "kind": "fixed", "position": [0, 0.5, 0]}},
                            {{"name": "Pinion", "kind": "hinge", "position": [0, 0, {R}], "axis": [0, 1, 0],
                              "mass": 0.01, "inertia": [[2e-6, 0, 0], [0, 2e-6, 0], [0, 0, 2e-6]]}},
                            {{"name": "Rack", "kind": "slide", "axis": [1, 0, 0], "mass": {M_RACK}}}],
                 "drives": [{{"body": "Pinion", "type": "motor", "stall_torque": 0.01, "noload_speed": 50}}],
                 "solver": {{"mode": "tendon"}},
                 "tendons": {{"cables": [{{"name": "tie", "EA": 2000, "diameter": 0.001, "slack": 0.05,
                                         "nodes": [{{"type": "end", "body": "Frame", "point": [0, 0, 0.1]}},
                                                   {{"type": "end", "body": "Anchor", "point": [0, 0, 0.1]}}]}}],
                              "couplings": [{{"name": "mesh", "body_a": "{first}", "body_b": "{second}",
                                              "{key}": {R}}}]}}}}"#
            );
            let sc = involve_scene::Scene::parse(&text, None).unwrap();
            sc.validate().unwrap();
            Solver::new(Model::new(&sc, None).unwrap()).unwrap()
        };
        let mut fwd = rack("Pinion", "Rack", "pitch_radius_a");
        let mut back = rack("Rack", "Pinion", "pitch_radius_b");
        let (rf, rb) = (fwd.model.couplings[0].rho, back.model.couplings[0].rho);
        // the pose: the pitch line (the slide's origin) lies R below the
        // pinion's axis, n = u_P x e_R = y x x = -z, off = R, s = -1
        assert!((rf + R).abs() <= 0.0, "pinion first: rho -r, {rf}");
        assert!(
            (rb - 1.0 / -R).abs() <= 0.0,
            "slide first: rho -1 / r, {rb}"
        );
        fwd.advance(0.05).unwrap();
        back.advance(0.05).unwrap();
        let (p, s) = (fwd.model.couplings[0].a, fwd.model.couplings[0].b);
        assert_eq!(
            (back.model.couplings[0].a, back.model.couplings[0].b),
            (s, p)
        );
        let tol = fwd.model.newton_tol;
        // gam = h^2 / mmax, mmax the rack's mass (the pinion's 2e-6 kg m^2 the other)
        let gam = fwd.model.h * fwd.model.h / M_RACK;
        let travel = (fwd.q[s] - back.q[s]).abs();
        let turn = (fwd.q[p] - back.q[p]).abs();
        println!(
            "rack either way: q_P {} and {} rad (|diff| {turn:e}), x_R {} and {} m (|diff| {travel:e}); \
             newton_tol gam {:e}; {:?} / {:?}",
            fwd.q[p],
            back.q[p],
            fwd.q[s],
            back.q[s],
            tol * gam,
            fwd.counters,
            back.counters
        );
        assert!(fwd.q[p] > 0.1, "the pinion turned");
        assert!((fwd.q[s] - rf * fwd.q[p]).abs() <= tol * gam);
        assert!((back.q[p] - rb * back.q[s]).abs() <= tol * gam);
        // one motion: the travel within the row's tolerance in metres, the
        // turn within it carried through the pitch radius (rad = m / r)
        assert!(
            travel <= tol * gam,
            "the rack's travel differs by {travel:e} m"
        );
        assert!(
            turn <= tol * gam / R,
            "the pinion's turn differs by {turn:e} rad"
        );
    }

    /// The loss row's scene (rung U.4): `Pinion` (a hinge about x at (0, 0,
    /// 0.3), `I_P` about its axis) meshing `Load` (a vertical slide of mass
    /// `M_L` whose pitch line lies `R_P` off the pinion's axis, at (0, `R_P`,
    /// 0.3)) by the pinion's pitch radius (`coupling_backdrive`'s rack, U.0's
    /// section 8: s = +1, so rho = +`R_P`, the load rising `R_P` a radian),
    /// efficiency `eta`, no backlash, the pinion's `drive` as given, and the
    /// tie cord every tendon scene needed before 2.0.0 (rung AN.4).  Gravity on the load, -z.
    const I_P: f64 = 2e-5;
    const M_L: f64 = 0.5;
    const R_P: f64 = 0.01;
    const G: f64 = 9.81;

    fn racked(eta: f64, drive: &str) -> Solver {
        let text = format!(
            r#"{{"involve_scene": 8,
             "bodies": [{{"name": "Frame", "kind": "fixed"}},
                        {{"name": "Anchor", "kind": "fixed", "position": [0, 0.5, 0]}},
                        {{"name": "Pinion", "kind": "hinge", "position": [0, 0, 0.3], "axis": [1, 0, 0],
                          "mass": 0.01, "inertia": [[{I_P}, 0, 0], [0, 1e-5, 0], [0, 0, 1e-5]]}},
                        {{"name": "Load", "kind": "slide", "position": [0, {R_P}, 0.3], "axis": [0, 0, 1],
                          "mass": {M_L}}}],
             "drives": [{drive}],
             "scenario": {{"gravity": [0, 0, -{G}]}},
             "solver": {{"mode": "tendon"}},
             "tendons": {{"cables": [{{"name": "tie", "EA": 2000, "diameter": 0.001, "slack": 0.05,
                                     "nodes": [{{"type": "end", "body": "Frame", "point": [0, 0, 0.1]}},
                                               {{"type": "end", "body": "Anchor", "point": [0, 0, 0.1]}}]}}],
                          "couplings": [{{"name": "rack", "body_a": "Pinion", "body_b": "Load",
                                          "pitch_radius_a": {R_P}, "efficiency": {eta}}}]}},
             "settings": {{"step": 0.0005}}}}"#
        );
        let sc = involve_scene::Scene::parse(&text, None).unwrap();
        sc.validate().unwrap();
        Solver::new(Model::new(&sc, None).unwrap()).unwrap()
    }

    /// Each block of `system`'s Jacobian at x against the central difference
    /// of its residual, the worst share of each row's scale (held under
    /// 1e-6), as rung U.3's test of the coupling's blocks takes it.
    fn worst_block(sol: &mut Solver, x: &[f64], ctx: &Ctx) -> f64 {
        let (r0, jm, _) = sol.system(x, ctx).unwrap();
        let n = x.len();
        let mut worst = 0.0_f64;
        for col in 0..n {
            let d = 1e-7 * x[col].abs().max(1e-3);
            let (mut xp, mut xm) = (x.to_vec(), x.to_vec());
            xp[col] += d;
            xm[col] -= d;
            let (rp, _, _) = sol.system(&xp, ctx).unwrap();
            let (rm, _, _) = sol.system(&xm, ctx).unwrap();
            for row in 0..n {
                let fd = (rp[row] - rm[row]) / (2.0 * d);
                let an = jm[row * n + col];
                let scale = (0..n)
                    .map(|cc| jm[row * n + cc].abs())
                    .fold(r0[row].abs(), f64::max);
                worst = worst.max((fd - an).abs() / scale);
            }
        }
        worst
    }

    /// Rung U.4's pass line, the loss row's bound and its lc column: in the
    /// scene's numbers (c = 1 / eta - 1 at eta 0.8, rho = +`R_P`, k the train's
    /// mass on a over h, `I_P + R_P^2 M_L` since rung AI.7, `I_P` before),
    /// the row is the friction row's clip with the bound c |rho lc| (its
    /// value in each slip, to the bit's rounding), its lc column `-sign(tr)
    /// c |rho| sign(lc)` from the constants, and every block of the 4 x 4
    /// system x = (`v_P`, `v_L`, lc, f) matches its central difference in each
    /// piece: stick, slip up, slip down, slip up at a negative lc.  The loss
    /// block sits after the coupling's, one unknown a lossy coupling.
    #[test]
    #[expect(
        clippy::float_cmp,
        reason = "each block is one product of the scene's constants: equal to the bit"
    )]
    #[expect(
        clippy::many_single_char_names,
        reason = "the row's quantities, named as in the doc"
    )]
    fn a_couplings_loss_rows_bound_is_c_times_the_ratio_times_lc_and_its_lc_column_its_central_difference()
     {
        let eta = 0.8;
        let mut sol = racked(eta, "");
        let (c, rho) = (1.0 / eta - 1.0, R_P);
        let cp = &sol.model.couplings[0];
        assert_eq!(
            (cp.rho, cp.loss, sol.model.lossy.as_slice()),
            (rho, c, &[0][..])
        );
        let h = 5e-4;
        let ctx = Ctx {
            free: vec![0, 1],
            presi: Vec::new(),
            qp: Vec::new(),
            vp: vec![0.0, 0.0],
            h,
            t1: h,
            gref: Vec::new(),
            mom0: Vec::new(),
        };
        // the stick's k (rung AI.7): the train's mass on a, the rack's reflected through the
        // mesh at backlash 0 (`Solver::train_masses`).  Why the edit (the owner's ruling on
        // AI.7): a loss row whose rate the seated mesh fixes reads the train's inertia in its
        // stick, `(I_P + R_P^2 M_L) / h`, where U.4 wrote the pinion's alone, `I_P / h`; the
        // constant is the determined-row rule's consequence (GitHub #10's worm, read by its
        // force alone with its own 2.92e-8 kg m^2, chose the stick at a rate the train had
        // left), and U.4's behavioural cases (the bound, the slip's columns, the central
        // difference) are unchanged
        let kf = (I_P + R_P * R_P * M_L) / h;
        assert_eq!(kf, sol.train_masses(&ctx.free)[0] / h);
        let (va, lc) = (1.0, 2.0);
        let bound = c * (rho * lc).abs();
        // (piece, lc, f): tr = f - kf v_a against the bound; a negative lc's column flips
        for (piece, l, tr) in [
            ("stick", lc, 0.2 * bound),
            ("slip up", lc, 4.0 * bound),
            ("slip down", lc, -4.0 * bound),
            ("slip up, lc < 0", -lc, 4.0 * bound),
        ] {
            let x = [va, rho * va, l, kf * va + tr];
            let (r, jm, _) = sol.system(&x, &ctx).unwrap();
            let n = 4;
            assert_eq!(
                (jm[3], jm[n + 3]),
                (-1.0, 0.0),
                "the loss on a's momentum row"
            );
            let row = &jm[3 * n..];
            if piece == "stick" {
                assert_eq!(row, &[kf, 0.0, 0.0, 0.0], "stick: r = k v_a");
                assert_eq!(r[3], kf * va);
            } else {
                let st = tr.signum();
                assert_eq!(
                    row,
                    &[0.0, 0.0, -st * c * rho.abs() * l.signum(), 1.0],
                    "{piece}: the slip's columns"
                );
                let want = x[3] - c * (rho * l).abs() * st;
                assert!(
                    (r[3] - want).abs() <= 4.0 * f64::EPSILON * x[3].abs(),
                    "{piece}: r = f - c |rho lc| sign(tr): {} for {want}",
                    r[3]
                );
            }
            let worst = worst_block(&mut sol, &x, &ctx);
            println!(
                "the loss row, {piece}: worst {worst:e} of each row's scale against the central difference"
            );
            assert!(worst < 1e-6, "{piece}: {worst:e}");
        }
    }

    /// Rung U.4's pass line, back-driving at 2 - 1/eta (and driving at eta):
    /// the load falls from rest through a lossy rack (eta 0.7, c 3/7), so of
    /// the torque r |lc| the mesh puts on the pinion the loss takes c r |lc|:
    /// `I_P` theta'' = (1 - c) r |lc| = (2 - 1/eta) r |lc|, `M_L` a = `M_L` g - |lc|,
    /// a = r theta'', so a = `M_L` g / (`M_L` + `I_P` / ((2 - 1/eta) r^2)), constant,
    /// and backward Euler's rate exact: `v_L` = -a t.  Driving: the pinion's
    /// motor at its `torque_limit` T lifts it (eta 0.8, c 1/4), a's torque
    /// `rho lc (1 + c)`, alpha = (T - (1 + c) r `M_L` g) / (`I_P` + (1 + c) r^2
    /// `M_L`), lc = `M_L` (g + r alpha), f = -c rho lc: of the mesh's torque at
    /// a, `rho lc (1 + c)`, b gets `rho lc`, the share 1 / (1 + c) = eta.  Each
    /// rate held to the solve (`newton_tol` t / `M_L` carried through the
    /// steps), and the back-driven record's `slide` to the loss's work c r
    /// |lc| |theta|.
    #[test]
    fn a_lossy_coupling_back_drives_at_two_less_one_over_eta_and_drives_at_eta() {
        let t = 0.1;
        // back-driven: the load falls
        let eta: f64 = 0.7;
        let (c, share) = (1.0 / eta - 1.0, 2.0 - 1.0 / eta);
        assert!(share > 0.0 && (share - (1.0 - c)).abs() <= 1e-15);
        let mut sol = racked(eta, "");
        sol.advance(t).unwrap();
        let a = M_L * G / (M_L + I_P / (share * R_P * R_P));
        let tol = sol.model.newton_tol * t / M_L;
        let lc = M_L * (G - a);
        let theta = sol.q[0];
        println!(
            "back-driven at eta {eta}: v_L {} m/s for -a t {} (a {a} m/s^2, the ideal mesh's {}); \
             slide {:e} J for c lc R_P |theta| {:e}; {:?}",
            sol.v[1],
            -a * t,
            M_L * G / (M_L + I_P / (R_P * R_P)),
            sol.e_slide,
            c * lc * R_P * theta.abs(),
            sol.counters
        );
        assert!(
            (sol.v[1] + a * t).abs() <= tol,
            "the fall at the back share"
        );
        assert!(
            (sol.lc[0] - lc).abs() <= 1e-6 * lc,
            "lc {} for M_L (g - a) {lc}",
            sol.lc[0]
        );
        let loss = c * lc * R_P * theta.abs();
        assert!(
            (sol.e_slide - loss).abs() <= 1e-6 * loss,
            "slide the loss's work"
        );
        assert_eq!((sol.counters.halvings, sol.counters.least_norm), (0, 0));
        // driven: the motor at its torque limit lifts the load
        let eta: f64 = 0.8;
        let c = 1.0 / eta - 1.0;
        let tq = 0.1;
        let mut sol = racked(
            eta,
            &format!(
                r#"{{"body": "Pinion", "type": "motor", "stall_torque": 10, "noload_speed": 1e5, "torque_limit": {tq}}}"#
            ),
        );
        sol.advance(t).unwrap();
        let alpha = (tq - (1.0 + c) * R_P * M_L * G) / (I_P + (1.0 + c) * R_P * R_P * M_L);
        assert!(alpha > 0.0);
        let lc = M_L * (G + R_P * alpha);
        println!(
            "driving at eta {eta}: v_P {} rad/s for alpha t {}; the mesh's torque at a rho lc (1 + c) \
             {} N m, of which b gets rho lc {}: share {}",
            sol.v[0],
            alpha * t,
            R_P * lc * (1.0 + c),
            R_P * lc,
            1.0 / (1.0 + c)
        );
        assert!((sol.v[0] - alpha * t).abs() <= R_P * tol / I_P * M_L * t);
        assert!((sol.lc[0] - lc).abs() <= 1e-6 * lc);
        assert!(
            (sol.fl[0] + c * R_P * lc).abs() <= 1e-6 * c * R_P * lc,
            "f = -c rho lc"
        );
        assert!((1.0 / (1.0 + c) - eta).abs() <= 1e-15);
    }

    /// Rung U.4's pass line, `v_a` held at eta <= 1/2: the load hangs from
    /// rest on a rack of eta 0.4 (c 1.5, the worm's) and of eta 1/2 (c 1, the
    /// edge); the loss's bound c r |lc| covers the transmitted r |lc|, so the
    /// stick branch holds the pinion (`v_P` under `newton_tol` h / `I_P`, the
    /// stick row's own resolution, k = `I_P` / h) and the coupling the load (its
    /// travel under the run's steps times `R_P` of that turn a step plus the
    /// row's `newton_tol` gam): lc = `M_L` g, f = rho lc, |f| <= c |rho lc| with
    /// 1 / c of it used.  At eta 0.6 (c 2/3) it falls.
    #[test]
    fn a_coupling_of_efficiency_at_most_one_half_holds_a_still() {
        let t = 0.05;
        for eta in [0.4, 0.5] {
            let c = 1.0 / eta - 1.0;
            let mut sol = racked(eta, "");
            let (h, tol) = (sol.model.h, sol.model.newton_tol);
            let mut worst = 0.0_f64;
            sol.advance_until(t, &mut |s: &Solver| {
                worst = worst.max(s.v[0].abs());
                None
            })
            .unwrap();
            let gam = h * h / M_L;
            let steps = (t / h).round();
            println!(
                "eta {eta}: |v_P| at most {worst:e} rad/s against newton_tol h / I_P {:e}; q_L {:e} m; \
                 lc {} N, f {} N m of the bound {}; {:?}",
                tol * h / I_P,
                sol.q[1],
                sol.lc[0],
                sol.fl[0],
                c * R_P * sol.lc[0].abs(),
                sol.counters
            );
            assert!(worst <= tol * h / I_P, "the pinion held");
            assert!(sol.q[1].abs() <= steps * R_P * tol * h * h / I_P + tol * gam);
            assert!((sol.lc[0] - M_L * G).abs() <= 1e-6 * M_L * G);
            assert!((sol.fl[0] - R_P * sol.lc[0]).abs() <= 1e-6 * R_P * M_L * G);
            assert!(sol.fl[0].abs() <= c * R_P * sol.lc[0].abs() * (1.0 + 1e-12));
        }
        let mut sol = racked(0.6, "");
        sol.advance(t).unwrap();
        assert!(sol.v[1] < -0.1, "at eta 0.6 it falls: {}", sol.v[1]);
    }

    /// A held two-stage train (rung U.4, attempt 2; attempt 1's verifier's
    /// question 2): hinges `A` and `B` (`I_P` each about x) and `Load`, a
    /// vertical slide of `M_L` on `B`'s pitch line; `A` turns `B` at
    /// `RHO_1` (a number), `B` racks `Load` by `R_P`; no drive, the load
    /// hanging.  Each stage at its efficiency; the stage nearest the load
    /// holds it where it can alone (eta under one half, strict slack), the
    /// upstream stage's row then `f = 0` (code 3, `Solver::loss_rows`), where
    /// both stick rows held `v_B` twice and the least-norm solve split the
    /// holding on about every other step (505 of 1000 at 0.5 s).  Where the
    /// last stage cannot hold alone (0.9) the first holds through it, its
    /// bound `c_1 |rho_1 lc_1|` covering B's share.  Every pair: the train
    /// still to `newton_tol h / I_P`, the load's drop to the hold test's
    /// bound, at most one least-norm direction (the first step from rest,
    /// every bound 0; rung U.9 adds 0.4 / 0.5, the last stage at its bound,
    /// which keeps it, and 0.5 / 0.5, both at it, held to at most one a
    /// step, `Solver::loss_rows`) and no halving; where the last stage holds, the first
    /// carries nothing (`lc_1 = 0`, `f_1 = 0`) and the last `f_2 = R_P M_L g`.
    #[test]
    fn a_held_two_stage_coupling_train_is_held_by_the_stage_nearest_the_load() {
        const RHO_1: f64 = 0.5;
        let t = 0.5;
        for (eta1, eta2) in [(0.4, 0.4), (0.9, 0.4), (0.4, 0.9), (0.4, 0.5), (0.5, 0.5)] {
            let text = format!(
                r#"{{"involve_scene": 8,
                 "bodies": [{{"name": "Frame", "kind": "fixed"}},
                            {{"name": "Anchor", "kind": "fixed", "position": [0, 0.5, 0]}},
                            {{"name": "A", "kind": "hinge", "position": [0, 0, 0.3], "axis": [1, 0, 0],
                              "mass": 0.01, "inertia": [[{I_P}, 0, 0], [0, 1e-5, 0], [0, 0, 1e-5]]}},
                            {{"name": "B", "kind": "hinge", "position": [0, 0.03, 0.3], "axis": [1, 0, 0],
                              "mass": 0.01, "inertia": [[{I_P}, 0, 0], [0, 1e-5, 0], [0, 0, 1e-5]]}},
                            {{"name": "Load", "kind": "slide", "position": [0, {}, 0.3], "axis": [0, 0, 1],
                              "mass": {M_L}}}],
                 "scenario": {{"gravity": [0, 0, -{G}]}},
                 "solver": {{"mode": "tendon"}},
                 "tendons": {{"cables": [{{"name": "tie", "EA": 2000, "diameter": 0.001, "slack": 0.05,
                                         "nodes": [{{"type": "end", "body": "Frame", "point": [0, 0, 0.1]}},
                                                   {{"type": "end", "body": "Anchor", "point": [0, 0, 0.1]}}]}}],
                              "couplings": [{{"name": "first", "body_a": "A", "body_b": "B",
                                              "ratio": {RHO_1}, "efficiency": {eta1}}},
                                            {{"name": "second", "body_a": "B", "body_b": "Load",
                                              "pitch_radius_a": {R_P}, "efficiency": {eta2}}}]}},
                 "settings": {{"step": 0.0005}}}}"#,
                0.03 + R_P
            );
            let sc = involve_scene::Scene::parse(&text, None).unwrap();
            sc.validate().unwrap();
            let mut sol = Solver::new(Model::new(&sc, None).unwrap()).unwrap();
            let (h, tol) = (sol.model.h, sol.model.newton_tol);
            let mut worst = 0.0_f64;
            sol.advance_until(t, &mut |s: &Solver| {
                worst = worst.max(s.v[0].abs()).max(s.v[1].abs());
                None
            })
            .unwrap();
            let gam = h * h / M_L;
            let steps = (t / h).round();
            let (c1, c2) = (1.0 / eta1 - 1.0, 1.0 / eta2 - 1.0);
            println!(
                "eta {eta1} / {eta2}: |v_A|, |v_B| at most {worst:e} rad/s against {:e}; q_L {:e} m; \
                 lc_1 {:e} N m (hinge to hinge), lc_2 {:e} N (the rack); f_1 {:e} N m, f_2 {:e} N m \
                 (each on its a, a hinge); {:?}",
                tol * h / I_P,
                sol.q[2],
                sol.lc[0],
                sol.lc[1],
                sol.fl[0],
                sol.fl[1],
                sol.counters
            );
            assert!(worst <= tol * h / I_P, "the train held");
            assert!(sol.q[2].abs() <= steps * R_P * tol * h * h / I_P + tol * gam);
            if eta1 < 0.5 || eta2 < 0.5 {
                assert!(sol.counters.least_norm <= 1, "{:?}", sol.counters);
            } else {
                // both at one half (rung U.9): the split stays least-norm,
                // at most one direction a step (the owner's ruling on U.4's
                // question 1)
                assert!(
                    sol.counters.least_norm <= sol.counters.steps,
                    "{:?}",
                    sol.counters
                );
            }
            assert_eq!(sol.counters.halvings, 0);
            assert!(sol.fl[0].abs() <= c1 * (RHO_1 * sol.lc[0]).abs() * (1.0 + 1e-12) + 1e-15);
            assert!(sol.fl[1].abs() <= c2 * (R_P * sol.lc[1]).abs() * (1.0 + 1e-12) + 1e-15);
            if c2 > 1.0 {
                assert!(
                    sol.lc[0].abs() <= 1e-9 * M_L * G,
                    "the first stage carries nothing"
                );
                assert!(sol.fl[0].abs() <= 1e-9 * R_P * M_L * G);
                assert!((sol.fl[1] - R_P * M_L * G).abs() <= 1e-6 * R_P * M_L * G);
            }
        }
    }

    /// Rung U.4's pass line, the loss on b's coordinate where a is given: the
    /// pinion turned by an angle table at a constant rate w lifts the load
    /// (and, the table run backwards, lowers it), eta 0.8 and 0.4.  A given
    /// coordinate's friction enters no free row (rung 5.2), so the loss is
    /// on b's, its bound a's c |rho L| scaled by 1 / |rho|, c |L|, L = lc + f
    /// the force the mesh passes net of its loss: in steady motion L = `M_L` g
    /// (the load's balance), f = -sign(w) c `M_L` g on the load, lc = `M_L` g
    /// (1 + sign(w) c), and the drive reads rho lc: rho `M_L` g (1 + c) lifting
    /// (share 1 / (1 + c) = eta) and rho `M_L` g (1 - c) lowering (2 - 1/eta,
    /// a push where c > 1: the given worm must drive the load down), a free
    /// a's law.  The loss's work c `M_L` g |travel| in `slide`.  With c |lc|
    /// alone as the bound, the steady lift would need lc (1 - c) = `M_L` g:
    /// no lc at c = 1.5 (`Solver::loss_rows`).  The blocks in the given form,
    /// x = (`v_L`, lc, f), against their central difference.
    #[test]
    #[expect(
        clippy::many_single_char_names,
        reason = "the row's quantities, named as in the doc"
    )]
    fn a_couplings_loss_rides_on_bs_coordinate_scaled_by_one_over_the_ratio_where_a_is_given() {
        let w = 2.0;
        let t = 0.1;
        for eta in [0.8, 0.4] {
            let c = 1.0 / eta - 1.0;
            for dir in [1.0, -1.0] {
                let drive = format!(
                    r#"{{"body": "Pinion", "type": "angle", "angle": [[0, 0], [1, {}]]}}"#,
                    dir * w
                );
                let mut sol = racked(eta, &drive);
                let h = sol.model.h;
                let ctx = Ctx {
                    free: vec![1],
                    presi: vec![0],
                    qp: vec![dir * w * h],
                    vp: vec![dir * w, 0.0],
                    h,
                    t1: h,
                    gref: Vec::new(),
                    mom0: Vec::new(),
                };
                assert_eq!(sol.loss_coord(0, &ctx), 1, "the loss on b's coordinate");
                let x = [dir * w * R_P, M_L * G * 1.3, -dir * 0.7 * c * M_L * G];
                let worst = worst_block(&mut sol, &x, &ctx);
                assert!(worst < 1e-6, "{worst:e}");
                sol.advance(t).unwrap();
                let tq = sol.motor_torque()[2];
                let lc = M_L * G * (1.0 + dir * c);
                let travel = sol.q[1];
                println!(
                    "given a, eta {eta}, {}: the drive {tq} N m for rho M_L g (1 {} c) {}; lc {} N, f {} N \
                     on the load; slide {:e} J for c M_L g |travel| {:e} and the first step's jump; blocks' worst {worst:e}; {:?}",
                    if dir > 0.0 { "lifting" } else { "lowering" },
                    if dir > 0.0 { "+" } else { "-" },
                    R_P * lc,
                    sol.lc[0],
                    sol.fl[0],
                    sol.e_slide,
                    c * M_L * G * travel.abs(),
                    sol.counters
                );
                assert!(
                    (tq - R_P * lc).abs() <= 1e-6 * R_P * M_L * G,
                    "the drive's torque"
                );
                assert!((sol.lc[0] - lc).abs() <= 1e-6 * M_L * G);
                assert!((sol.fl[0] + dir * c * M_L * G).abs() <= 1e-6 * M_L * G);
                // the first step's corner: the load jumps from rest to w R_P, so that step's L is
                // M_L (g + dir w R_P / h), its loss c |L| w R_P h; every later step's c M_L g w R_P h
                let jump = w * R_P;
                let loss = c * M_L * (G + dir * jump / h).abs() * jump * h
                    + c * M_L * G * (travel.abs() - jump * h);
                assert!(
                    (sol.e_slide - loss).abs() <= 1e-9 * loss,
                    "slide the loss's work"
                );
            }
        }
    }

    /// The loop tests' linkage ([`crate::loops::tests::linkage`]) as a
    /// solver, every coordinate free.
    fn linked() -> (Solver, Ctx) {
        let sc = crate::loops::tests::linkage(&|t| t);
        let sol = Solver::new(Model::new(&sc, None).unwrap()).unwrap();
        let nq = sol.model.nq();
        let ctx = Ctx {
            free: (0..nq).collect(),
            presi: Vec::new(),
            qp: Vec::new(),
            vp: vec![0.0; nq],
            h: 1e-3,
            t1: sol.t + 1e-3,
            gref: Vec::new(),
            mom0: sol.momenta(&sol.last.joints, &sol.v),
        };
        (sol, ctx)
    }

    /// Rung W.3's pass line: the pin's and the slot's blocks of the step's
    /// system against their central difference, on the loop tests' linkage
    /// (the pin on `Coupler`, a hinge carried by `Crank`, and `Rocker`; the
    /// slot's line along the coupler, `Peg` riding in it): x = (the four
    /// rates, the pin's two multipliers, the slot's one), at rates that
    /// open the loop within the step (the rows are exact while Newton has it
    /// open, each body's velocity at its own point).  The blocks are the
    /// loop rows' (every column: `h J / gam` on the rates, 0 on the
    /// multipliers) and the momentum rows' columns on the loop block (`-J`);
    /// a momentum row's columns on the rates are the step's as before (the
    /// loop force's turn with q, `h (dJ/dq)^T lp`, is left out as the stops'
    /// is).  At the pose (rates 0) the blocks are derived from the scene's
    /// constants: the pin's rows along t1 = z and t2 = -x (n = [0, -1, 0],
    /// its smallest component x: t1 = n x x, t2 = n x t1), a hinge's column
    /// at a point `w x (x - pivot)` = (-z, 0, x) from its pivot, the slot's
    /// normal m = (-(R - C), 0, G) / L in the plane (L the coupler's length
    /// to the pin), and each row's gam = `h^2 / m_row` (rung AI.6), `m_row` the
    /// mass the row moves seen along it, `m_i / J_i^2` of the coordinate it
    /// moves most (the heavier where two move it alike).
    #[test]
    #[expect(
        clippy::many_single_char_names,
        reason = "the linkage's lengths, named as in the doc"
    )]
    fn a_pins_and_a_slots_jacobian_blocks_are_their_rows_central_difference() {
        use crate::loops::tests::{CRANK, GROUND, ROCKER};
        let (mut sol, ctx) = linked();
        let h = ctx.h;
        let nq = sol.model.nq();
        let np = 3;
        let n = nq + np;
        let mmax = sol.model.m.iter().copied().fold(0.0, f64::max);
        assert!((mmax - 0.01).abs() <= 0.0, "the peg's mass is mmax");
        // the blocks at the pose, from the constants
        let (c, g, r) = (CRANK, GROUND, ROCKER);
        let l = g.hypot(r - c);
        let (pz, px) = (c + (r - c) / 2.0, g / 2.0);
        let want: [[f64; 4]; 3] = [
            [g, g, 0.0, 0.0],
            [r, r - c, -r, 0.0],
            [-((r - c) * pz + g * px) / l, -l / 2.0, 0.0, g / l],
        ];
        let x0 = vec![0.0, 0.0, 0.0, 0.0, 0.5, -0.3, 0.2];
        let (_, jm, _) = sol.system(&x0, &ctx).unwrap();
        for (k, row) in want.iter().enumerate() {
            // the row's own gam (rung AI.6, `gam_row`): the coordinate the row moves most, its
            // mass seen along the row, m_i / J_i^2 (the heavier of two alike)
            let most = row.iter().fold(0.0_f64, |a, v| a.max(v.abs()));
            let mrow = (0..nq)
                .filter(|&i| row[i].abs() >= (1.0 - super::ROW_TIE) * most)
                .map(|i| sol.model.m[i] / (row[i] * row[i]))
                .fold(0.0, f64::max);
            let gam = h * h / mrow;
            println!("row {k}: m_row {mrow:e} (mmax {mmax:e})");
            for (i, &j) in row.iter().enumerate() {
                let scale: f64 = row.iter().map(|v| v.abs()).sum();
                let tol = 8.0 * f64::EPSILON * scale;
                assert!(
                    (jm[(nq + k) * n + i] - h * j / gam).abs() <= tol * h / gam,
                    "row {k}, coordinate {i}: {} against h J / gam = {}",
                    jm[(nq + k) * n + i],
                    h * j / gam
                );
                assert!(
                    (jm[i * n + nq + k] + j).abs() <= tol,
                    "momentum row {i}, multiplier {k}: {} against -J = {}",
                    jm[i * n + nq + k],
                    -j
                );
            }
        }
        // open within the step: the central difference of every block
        let x = vec![0.3, -0.2, 0.25, 0.01, 0.5, -0.3, 0.2];
        let (r0, jm, _) = sol.system(&x, &ctx).unwrap();
        assert_eq!(r0.len(), n);
        let mut worst = 0.0_f64;
        for col in 0..n {
            // a rate's difference moves q by h d: at 1e-7 of a rate that is 3e-11 rad, and the
            // row's phi / gam rounds to eps of a 0.06 m point over gam = 1e-4, 1e-13, over 2 d
            // already 1e-6 of the row; 1e-4 of it leaves the rounding 1e-9, the truncation (h
            // d)^2 of the row's curvature 1e-14
            let d = 1e-4 * x[col].abs().max(1e-2);
            let (mut xp, mut xm) = (x.clone(), x.clone());
            xp[col] += d;
            xm[col] -= d;
            let (rp, _, _) = sol.system(&xp, &ctx).unwrap();
            let (rm, _, _) = sol.system(&xm, &ctx).unwrap();
            for row in 0..n {
                // the loop rows every column; the momentum rows the loop block's
                if row < nq && col < nq {
                    continue;
                }
                let fd = (rp[row] - rm[row]) / (2.0 * d);
                let an = jm[row * n + col];
                let scale = (0..n)
                    .map(|cc| jm[row * n + cc].abs())
                    .fold(r0[row].abs(), f64::max);
                let e = (fd - an).abs() / scale;
                worst = worst.max(e);
                assert!(
                    e < 1e-6,
                    "row {row}, column {col}: the Jacobian {an}, the central difference {fd}"
                );
            }
        }
        println!(
            "the pin's and the slot's blocks: worst {worst:e} of each row's scale against the \
             central difference; at the pose equal to the constants' within 8 eps"
        );
    }

    /// Rung W.3's pass line: a planar pin's third row, `n . (col_a(x_a) -
    /// col_b(x_b))` over every coordinate, is zero at every pose
    /// (W.0-derive's section 5: every hinge about n, every slide across it),
    /// which is why it is not formed, and `n . (x_a - x_b)` keeps its value at
    /// the pose: on the loop tests' linkage at the pose and at poses each
    /// coordinate moved (the loop open, as within Newton), within 4 eps of
    /// the row's scale (it is exactly 0.0 here, the axes along y).
    #[test]
    fn a_planar_pins_third_row_is_zero_at_every_pose() {
        let (sol, _) = linked();
        let md = &sol.model;
        let nq = md.nq();
        let lp = &md.loops[0];
        let (mut worst, mut drift) = (0.0_f64, 0.0_f64);
        let gap = |q: &[f64]| {
            let joints = md.tree.at(q);
            let (xa, xb) = lp.ends(&joints);
            dot(lp.n, sub(xa, xb))
        };
        let g0 = gap(&vec![0.0; nq]);
        for q in [
            vec![0.0; nq],
            vec![0.4, -0.3, 0.7, 0.01],
            vec![-1.2, 2.5, -0.6, -0.02],
            vec![3.0, -3.0, 1.5, 0.05],
        ] {
            let joints = md.tree.at(&q);
            let kin = md.tree.kin(&joints);
            let (xa, xb) = lp.ends(&joints);
            let mut row = vec![0.0; nq];
            let mut scale = 0.0;
            kin.each_col(lp.a, xa, &mut |i, c| {
                row[i] += dot(lp.n, c);
                scale += norm(c);
            });
            kin.each_col(lp.b, xb, &mut |i, c| {
                row[i] -= dot(lp.n, c);
                scale += norm(c);
            });
            for v in &row {
                assert!(
                    v.abs() <= 4.0 * f64::EPSILON * scale,
                    "the third row at q = {q:?}: {row:?}"
                );
                worst = worst.max(v.abs());
            }
            drift = drift.max((gap(&q) - g0).abs());
        }
        assert!(
            drift <= 4.0 * f64::EPSILON,
            "n . (x_a - x_b) moved by {drift}"
        );
        println!(
            "the pin's third row: largest entry {worst:e}; n . (x_a - x_b) moved by {drift:e}"
        );
    }

    /// The screw's constants for its unit tests (rung X.3), the ladder's
    /// `screw_lift` nut's: m (kg), I about the axis (kg m^2), p (m a turn),
    /// r the thread's mean radius (m), |g| (m/s^2).
    const SCREW: (f64, f64, f64, f64, f64) = (2.0, 2e-5, 0.002, 0.004, 9.81);

    /// A nut on a screw with its axis up (the `SCREW` constants), on a
    /// thread of `mu` and `flank` (rad) when `mu` > 0, its `hand`, driven
    /// by `motor` (stall torque, no-load speed, its duty throughout) where
    /// given, and held from above by a point spring of `spring` N/m along
    /// its axis where given (its point on the axis, so its line never
    /// turns); a cord between two fixed posts, the tendon mode's one cable.
    fn screwed(
        mu: f64,
        flank: f64,
        hand: &str,
        motor: Option<(f64, f64, f64)>,
        spring: Option<f64>,
    ) -> Solver {
        let springs = spring.map_or(String::new(), |k| {
            format!(
                r#", "springs": [{{"name": "hold", "body_a": "Nut", "point_a": [0, 0, 0],
                                  "point_b": [0, 0, 0.3], "stiffness": {k}}}]"#
            )
        });
        screwed_with(mu, flank, hand, motor, &springs)
    }

    /// [`screwed`] with its `tendons` section's springs as given (`, "springs":
    /// [...]`, or nothing): a joint spring on the nut's travel (rung X.4).
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn screwed_with(
        mu: f64,
        flank: f64,
        hand: &str,
        motor: Option<(f64, f64, f64)>,
        springs: &str,
    ) -> Solver {
        let (m, i, p, r, g) = SCREW;
        let joints = if mu > 0.0 {
            format!(
                r#", "joints": [{{"body": "Nut", "mu": {mu}, "radius": {r}, "flank_angle": {flank}}}]"#
            )
        } else {
            String::new()
        };
        let drives = motor.map_or(String::new(), |(ts, w0, u)| {
            format!(
                r#""drives": [{{"body": "Nut", "type": "motor", "stall_torque": {ts},
                               "noload_speed": {w0}, "duty": [[0, {u}], [1, {u}]]}}],"#
            )
        });
        let text = format!(
            r#"{{"involve_scene": 10,
             "bodies": [{{"name": "Frame", "kind": "fixed"}},
                        {{"name": "Anchor", "kind": "fixed", "position": [0, 0.5, 0]}},
                        {{"name": "Nut", "kind": "screw", "position": [0, 0, 0.1], "axis": [0, 0, 1],
                          "pitch": {p}, "hand": "{hand}", "mass": {m},
                          "inertia": [[1e-4, 0, 0], [0, 1e-4, 0], [0, 0, {i}]]}}],
             {drives}
             "scenario": {{"gravity": [0, 0, -{g}], "duration": 1}},
             "solver": {{"mode": "tendon"}},
             "tendons": {{"cables": [{{"name": "tie", "EA": 2000, "diameter": 0.001, "slack": 0.05,
                                     "nodes": [{{"type": "end", "body": "Frame", "point": [0, 0, 0.1]}},
                                               {{"type": "end", "body": "Anchor", "point": [0, 0, 0.1]}}]}}]
                         {joints}{springs}}}}}"#
        );
        let sc = involve_scene::Scene::parse(&text, None).unwrap();
        sc.validate().unwrap();
        let sol = Solver::new(Model::new(&sc, None).unwrap()).unwrap();
        assert_eq!(sol.model.ns, 0, "no material coordinate: x = (v, ff)");
        sol
    }

    /// The lead angle lambda = atan(p / (2 pi r)) of the `SCREW` constants.
    fn lead_angle() -> f64 {
        let (_, _, p, r, _) = SCREW;
        (p / (2.0 * std::f64::consts::PI * r)).atan()
    }

    /// The screw's system at the step's end with the nut moving at `v0`
    /// before and `v1` after, its thread's force `ff`: (R, J, the eval).
    fn screw_system(sol: &mut Solver, v0: f64, v1: f64, ff: f64) -> (Vec<f64>, Vec<f64>, Eval) {
        let h = sol.model.h;
        sol.v[0] = v0;
        let ctx = Ctx {
            vp: vec![v0],
            ..slide_ctx(h)
        };
        let x = if sol.model.fric.is_empty() {
            vec![v1]
        } else {
            vec![v1, ff]
        };
        sol.system(&x, &ctx).unwrap()
    }

    /// Rung X.3 (X.0-derive section d.2): a screw's generalised mass is its
    /// mass and its turn's inertia on the travel, M = m + I (2 pi / p)^2,
    /// and it is the momentum row's: a frictionless nut falling from rest
    /// under its weight alone takes v1 = -m g h / M in a step (backward
    /// Euler at a constant force), the row's residual zero there and its
    /// column M / h; the turn follows the travel by s 2 pi / p, mirrored
    /// by the hand, and the kinetic energy is M v^2 / 2.
    #[test]
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn a_screws_generalised_mass_is_its_momentum_rows() {
        let (m, i, p, _, g) = SCREW;
        let k = 2.0 * std::f64::consts::PI / p;
        let big_m = m + i * k * k;
        for (hand, s) in [("right", 1.0), ("left", -1.0)] {
            let mut sol = screwed(0.0, 0.0, hand, None, None);
            let h = sol.model.h;
            assert!(
                (sol.model.m[0] - big_m).abs() <= 1e-12 * big_m,
                "{hand}: M {} against m + I (2 pi / p)^2 = {big_m}",
                sol.model.m[0]
            );
            assert_eq!(sol.model.bodies[2].turn(), Some(s * k), "{hand}: its turn");
            let v1 = -m * g * h / big_m;
            let (r, jm, _) = screw_system(&mut sol, 0.0, v1, 0.0);
            assert!(
                r[0].abs() <= 1e-12 * m * g,
                "{hand}: the row's residual {}",
                r[0]
            );
            assert!(
                (jm[0] - big_m / h).abs() <= 1e-12 * big_m / h,
                "{hand}: column {}",
                jm[0]
            );
            sol.step(h, h, 0).unwrap();
            assert!(
                (sol.v[0] - v1).abs() <= 1e-9 * v1.abs(),
                "{hand}: the step's v1 {} against -m g h / M = {v1}",
                sol.v[0]
            );
            let ke = sol.kinetic();
            assert!(
                (ke - big_m * v1 * v1 / 2.0).abs() <= 1e-9 * ke,
                "{hand}: KE {ke}"
            );
        }
    }

    /// Rung X.3 (X.0-derive section d.4): the thread's row's bound gives
    /// Shigley's torques.  The nut (the `SCREW` constants, mu 0.2 on a
    /// square thread, so `mu_eff` = mu) moving steadily (a = 0) under its
    /// weight W = m g and its motor's torque T: the generalised force on the
    /// travel, Q = -W + s 2 pi T / p, is held by the friction at its bound B
    /// exactly where
    ///
    /// - lifting (the nut rising, the friction down), T = `T_R` = W r tan(lambda
    ///   + phi): Q = B;
    /// - lowering (the nut falling, the friction up), T = -`T_L`, `T_L` = W r
    ///   tan(phi - lambda) the torque it takes to lower it: Q = -B;
    ///
    /// phi = atan(mu).  The motor's line is set to give each torque at the
    /// rate it runs (its duty from the line, tau = stall u - stall / w0 w),
    /// for both hands (a left hand's torque and rate the right's mirrored).
    #[test]
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn a_screws_thread_bound_gives_the_raising_and_lowering_torques() {
        let (m, _, p, r, g) = SCREW;
        let (mu, ts, w0) = (0.2, 0.05, 30.0);
        let (lambda, phi) = (lead_angle(), f64::atan(mu));
        let w = m * g;
        let (t_r, t_l) = (w * r * (lambda + phi).tan(), w * r * (phi - lambda).tan());
        assert!(
            t_r > 0.0 && t_l > 0.0,
            "a self-locking thread: phi > lambda"
        );
        let k = 2.0 * std::f64::consts::PI / p;
        for (hand, s) in [("right", 1.0), ("left", -1.0)] {
            for (what, tau, rate, sense) in
                [("lifting", t_r, 12.0, 1.0), ("lowering", -t_l, -12.0, -1.0)]
            {
                // the turn's rate and torque, mirrored by the hand; the duty that gives tau there
                let (tau, wt) = (s * tau, s * rate);
                let u = (tau + ts / w0 * wt) / ts;
                let mut sol = screwed(mu, 0.0, hand, Some((ts, w0, u)), None);
                let v = wt / (s * k);
                assert!(v * sense > 0.0, "{hand} {what}: the travel's sense");
                let (_, _, ev) = screw_system(&mut sol, v, v, 0.0);
                let q = ev.qc[0] + ev.qe[0] + ev.qm[0];
                let want = -w + s * k * tau;
                assert!(
                    (q - want).abs() <= 1e-12 * w,
                    "{hand} {what}: Q {q} against -W + s k T = {want}"
                );
                let bound = ev.nf[0];
                assert!(
                    (q - sense * bound).abs() <= 1e-9 * w,
                    "{hand} {what}: Q = {q} against the bound {bound} (T = {tau} N m)"
                );
            }
        }
        println!(
            "T_R = {t_r:e} N m, T_L = {t_l:e} N m (W = {w} N, r = {r} m, lambda {lambda}, phi {phi})"
        );
    }

    /// Rung X.3 (X.0-derive section d.4): the self-locking edge.  The nut at
    /// rest with no torque presses its thread with N = W cos(lambda), so the
    /// bound is `mu_eff` W / tan(lambda) against its weight W on the travel:
    /// it holds at `mu_eff` >= tan(lambda) and slips under it.  Read on both
    /// sides of the edge, a part in a million either way, with a flank angle
    /// (`mu_eff` = mu / cos(`alpha_n`), the owner's ruling 2 (a)): the bound
    /// itself against W, and the step from rest (the nut still after it
    /// above the edge, falling below it).
    #[test]
    fn a_screw_self_locks_at_mu_eff_tan_lambda_on_either_side() {
        let (m, _, _, _, g) = SCREW;
        let (lambda, flank) = (lead_angle(), 0.25_f64);
        let w = m * g;
        for (side, by) in [("above", 1.0 + 1e-6), ("below", 1.0 - 1e-6)] {
            let mu = lambda.tan() * flank.cos() * by;
            let mut sol = screwed(mu, flank, "right", None, None);
            let h = sol.model.h;
            let (_, _, ev) = screw_system(&mut sol, 0.0, 0.0, 0.0);
            let want = mu / flank.cos() * w / lambda.tan();
            assert!(
                (ev.nf[0] - want).abs() <= 1e-12 * w,
                "{side}: the bound {} against mu_eff W / tan(lambda) = {want}",
                ev.nf[0]
            );
            assert_eq!(ev.nf[0] >= w, by > 1.0, "{side}: the bound against W");
            sol.v[0] = 0.0;
            sol.step(h, h, 0).unwrap();
            if by > 1.0 {
                assert!(sol.v[0].abs() <= 1e-15, "{side}: held, v {}", sol.v[0]);
            } else {
                assert!(sol.v[0] < 0.0, "{side}: slips down, v {}", sol.v[0]);
            }
        }
    }

    /// Rung X.3 (X.0-derive section d.6, the notes' decision rule 1): the
    /// thread's row in slip, `ff - B sign`, carries the bound's whole
    /// derivative on the nut's rate.  B = `mu_eff` |N| / sin(lambda), N =
    /// cos(lambda) (m - I / r^2) a - `F_z` / cos(lambda) + Q sin(lambda)
    /// tan(lambda), and v1 moves it three ways:
    ///
    /// - the inertia's term, a = (v1 - v0) / h: cos(lambda) (m - I / r^2) / h;
    /// - the motor's, Q's slope -(stall / w0) k^2 on the rate: sin(lambda)
    ///   tan(lambda) times it;
    /// - through q1 = q0 + h v1, the spring along the axis (`k_s` N/m): `F_z`
    ///   and Q each move by -`k_s` a metre, so N by `k_s` cos(lambda), times h.
    ///
    /// The row's column is held to the central difference of the row and
    /// both to the derivation from the scene's constants.
    #[test]
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn a_screws_thread_row_is_its_central_difference() {
        let (m, i, p, r, _) = SCREW;
        let (mu, ts, w0, ks) = (0.2, 0.05, 30.0, 500.0);
        let k = 2.0 * std::f64::consts::PI / p;
        let lambda = lead_angle();
        let (sl, cl, tl) = (lambda.sin(), lambda.cos(), lambda.tan());
        let mut sol = screwed(mu, 0.0, "right", Some((ts, w0, 1.0)), Some(ks));
        let h = sol.model.h;
        let (v0, v1, dv) = (0.0, 0.05, 1e-7);
        let row = |sol: &mut Solver, v: f64| {
            let (r, jm, ev) = screw_system(sol, v0, v, 0.0);
            let n = jm.len().isqrt();
            assert_eq!(n, 2, "(v, ff)");
            (r[1], jm[n], ev.nf[0])
        };
        let (_, col, bound) = row(&mut sol, v1);
        assert!(bound > 0.0, "the thread presses: N > 0");
        let (up, ..) = row(&mut sol, v1 + dv);
        let (down, ..) = row(&mut sol, v1 - dv);
        let fd = (up - down) / (2.0 * dv);
        // ff = 0 against a rate up: tr = -kf v1 < 0, so r = ff + B and dr/dv1 = dB/dv1 (N > 0)
        let want = mu / sl * (cl * (m - i / (r * r)) / h - sl * tl * ts / w0 * k * k + h * ks * cl);
        assert!(
            (fd - want).abs() <= 1e-6 * want.abs(),
            "the row's difference {fd} against its derivation {want}"
        );
        assert!(
            (col - fd).abs() <= 1e-6 * fd.abs(),
            "the slip row's column {col} against its difference {fd}"
        );
        // the inertia's and the motor's terms are each there, neither negligible in the column
        for (what, term) in [
            ("inertia", cl * (m - i / (r * r)) / h),
            ("motor", sl * tl * ts / w0 * k * k),
        ] {
            assert!(
                mu / sl * term > 1e-2 * want.abs(),
                "the {what}'s term {term} is not negligible against {want}"
            );
        }
        // d bound / dq alone (the spring's term is h times it in the column above, under the
        // difference's reach there): the bound's q-column `dnf` against its central difference
        // in the coordinate, the rates held, and both against mu_eff k_s cos(lambda) / sin(lambda)
        let dq = 1e-7;
        let at = |sol: &mut Solver, q: f64| {
            sol.q[0] = q;
            let (_, _, ev) = screw_system(sol, v0, v1, 0.0);
            (ev.nf[0], ev.dnf[0])
        };
        let (_, dnf) = at(&mut sol, 0.0);
        let (up, _) = at(&mut sol, dq);
        let (down, _) = at(&mut sol, -dq);
        let fd = (up - down) / (2.0 * dq);
        let want = mu / sl * ks * cl;
        assert!(
            (fd - want).abs() <= 1e-6 * want,
            "d bound / dq's difference {fd} against its derivation {want}"
        );
        assert!(
            (dnf - fd).abs() <= 1e-6 * want,
            "the bound's q-column {dnf} against its difference {fd}"
        );
    }

    /// The joint springs' unit tests' body (rung X.4): its mass m (kg), its
    /// centre of mass's distance c from its axis (m), and its inertia about
    /// the axis through its centre of mass (kg m^2).
    const ARM: (f64, f64, f64) = (0.5, 0.1, 2e-4);

    /// `Arm`, a body of `kind` (its kind's fields as given: a screw's pitch
    /// and hand) at (0, 0, 0.1) with its axis up, of the [`ARM`] constants,
    /// its centre of mass along x, on the joint spring of `spring`'s fields
    /// (`"name"` and `"joint"` added); no gravity, so the spring is the only
    /// force on its coordinate; a slack cord between two fixed posts, the
    /// tendon mode's one cable, which carries nothing.
    fn jointed(kind: &str, spring: &str) -> Solver {
        let (m, c, i) = ARM;
        let text = format!(
            r#"{{"involve_scene": 10,
             "bodies": [{{"name": "Frame", "kind": "fixed"}},
                        {{"name": "Anchor", "kind": "fixed", "position": [0, 0.5, 0]}},
                        {{"name": "Arm", {kind}, "position": [0, 0, 0.1], "axis": [0, 0, 1],
                          "mass": {m}, "com": [{c}, 0, 0],
                          "inertia": [[1e-4, 0, 0], [0, 1e-4, 0], [0, 0, {i}]]}}],
             "scenario": {{"gravity": [0, 0, 0], "duration": 1}},
             "solver": {{"mode": "tendon"}},
             "tendons": {{"cables": [{{"name": "tie", "EA": 2000, "diameter": 0.001, "slack": 0.05,
                                     "nodes": [{{"type": "end", "body": "Frame", "point": [0, 0, 0.1]}},
                                               {{"type": "end", "body": "Anchor", "point": [0, 0, 0.1]}}]}}],
                         "springs": [{{"name": "js", "joint": "Arm", {spring}}}]}}}}"#
        );
        let sc = involve_scene::Scene::parse(&text, None).unwrap();
        sc.validate().unwrap();
        let sol = Solver::new(Model::new(&sc, None).unwrap()).unwrap();
        assert_eq!(sol.model.ns, 0, "no material coordinate: x = (v)");
        assert_eq!(sol.model.fric.len(), 0, "no friction row");
        sol
    }

    /// The three joints a joint spring is on (rung X.4), each with its
    /// spring's (k, c, preload) and the generalised mass derived from the
    /// [`ARM`] constants: a hinge's I + m c^2 (N m/rad and N m s/rad), a
    /// slide's m (N/m and N s/m), a screw's m + (I + m c^2) (2 pi / p)^2 on
    /// its travel (N/m and N s/m; p = 2 mm).
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn three_joints() -> [(&'static str, String, [f64; 3], f64); 3] {
        let (m, c, i) = ARM;
        let p = 0.002;
        let k = 2.0 * std::f64::consts::PI / p;
        [
            (
                "hinge",
                r#""kind": "hinge""#.to_owned(),
                [0.2, 0.002, -0.24],
                i + m * c * c,
            ),
            (
                "slide",
                r#""kind": "slide""#.to_owned(),
                [500.0, 2.0, 3.0],
                m,
            ),
            (
                "screw",
                format!(r#""kind": "screw", "pitch": {p}, "hand": "right""#),
                [500.0, 2.0, 3.0],
                m + (i + m * c * c) * k * k,
            ),
        ]
    }

    /// Rung X.4 (1.14.0's item 2, X.0-derive section e): on a hinge, a slide
    /// and a screw, the joint spring at a step's end is its law, each figure
    /// from the scene's constants: with the body at q, moving at v0, solved
    /// at v1 (q1 = q + h v1),
    ///
    /// - its rest q0 = -preload / k (its moment at the pose, k (0 - q0), the
    ///   preload);
    /// - its moment M = k (q1 - q0) + c (q1 - q) / h, its stiffness at the
    ///   step dM/dq = k + c / h;
    /// - its stored energy, `elastic`'s, k (q1 - q0)^2 / 2 (the slack cord's
    ///   none);
    /// - the momentum row `M_g` (v1 - v0) / h + M, `M_g` the joint's
    ///   generalised mass, and its column on the rate `M_g` / h + h k + c, held
    ///   to the row's central difference.
    #[test]
    fn a_joint_springs_moment_energy_and_stiffness_are_its_law_on_each_joint() {
        for (what, kind, [k, c, preload], gm) in three_joints() {
            let mut sol = jointed(
                &kind,
                &format!(r#""stiffness": {k}, "damping": {c}, "preload": {preload}"#),
            );
            let h = sol.model.h;
            let js = &sol.model.joint_springs[0];
            let q0 = -preload / k;
            assert!(
                (js.q0 - q0).abs() <= 4.0 * f64::EPSILON * q0.abs(),
                "{what}: q0 {} against -preload / k {q0}",
                js.q0
            );
            assert!(
                (k * (0.0 - js.q0) - preload).abs() <= 4.0 * f64::EPSILON * preload.abs(),
                "{what}: its moment at the pose is its preload"
            );
            assert!(
                (sol.model.m[0] - gm).abs() <= 1e-12 * gm,
                "{what}: the generalised mass {} against {gm}",
                sol.model.m[0]
            );
            let (q, v0, v1) = (0.01, 0.2, 0.3);
            sol.q[0] = q;
            sol.v[0] = v0;
            let ctx = slide_ctx(h);
            let (r, jm, ev) = sol.system(&[v1], &ctx).unwrap();
            let q1 = q + h * v1;
            let mm = k * (q1 - q0) + c * (q1 - q) / h;
            let je = &ev.jsprings[0];
            assert!(
                je.q.to_bits() == q1.to_bits(),
                "{what}: its coordinate {} against {q1}",
                je.q
            );
            assert!(
                (je.m - mm).abs() <= 1e-12 * mm.abs(),
                "{what}: M {} against {mm}",
                je.m
            );
            assert!(
                (je.damp - c * (q1 - q) / h).abs() <= 1e-12 * je.damp.abs(),
                "{what}: its damper's part {}",
                je.damp
            );
            assert!(
                (je.kk - (k + c / h)).abs() <= 1e-12 * je.kk,
                "{what}: dM/dq {} against k + c / h",
                je.kk
            );
            let u = k * (q1 - q0) * (q1 - q0) / 2.0;
            assert!(
                (ev.u - u).abs() <= 1e-12 * u,
                "{what}: elastic {} against k (q - q0)^2 / 2 = {u}",
                ev.u
            );
            let row = gm * (v1 - v0) / h + mm;
            assert!(
                (r[0] - row).abs() <= 1e-9 * row.abs(),
                "{what}: the row {} against {row}",
                r[0]
            );
            let col = gm / h + h * k + c;
            assert!(
                (jm[0] - col).abs() <= 1e-12 * col,
                "{what}: the column {} against M_g / h + h k + c = {col}",
                jm[0]
            );
            let dv = 1e-6;
            let fd = (sol.system(&[v1 + dv], &ctx).unwrap().0[0]
                - sol.system(&[v1 - dv], &ctx).unwrap().0[0])
                / (2.0 * dv);
            assert!(
                (fd - col).abs() <= 1e-6 * col,
                "{what}: the row's difference {fd} against its column {col}"
            );
            println!("{what}: q0 {q0:e}, M {mm:e}, elastic {u:e}, column {col:e}");
        }
    }

    /// Rung X.4: a joint spring's rest is its `rest` as given, or minus its
    /// `preload` over its stiffness (the default preload 0: laid at rest), and
    /// a pure damper's (k = 0) is never read: 0, its moment c dq/dt alone.
    #[test]
    fn a_joint_springs_rest_is_its_rest_or_minus_its_preload_over_k() {
        for (lay, want) in [
            (r#""stiffness": 0.2, "rest": 1.2"#, 1.2),
            (r#""stiffness": 0.2, "preload": -0.24"#, -(-0.24) / 0.2),
            (r#""stiffness": 0.2"#, 0.0),
            (r#""stiffness": 0, "damping": 0.002"#, 0.0),
        ] {
            let mut sol = jointed(r#""kind": "hinge""#, lay);
            let js = sol.model.joint_springs[0].clone();
            assert!(
                (js.q0 - want).abs() <= 4.0 * f64::EPSILON,
                "{lay}: q0 {} against {want}",
                js.q0
            );
            let h = sol.model.h;
            let (_, _, ev) = sol.system(&[0.5], &slide_ctx(h)).unwrap();
            let je = &ev.jsprings[0];
            let (k, c) = (js.k, js.c);
            let want = k * (h * 0.5 - js.q0) + c * 0.5;
            assert!(
                (je.m - want).abs() <= 1e-12 * want.abs().max(1e-300),
                "{lay}: M {} against {want}",
                je.m
            );
        }
    }

    /// Rung X.4: a joint spring's damper does c dq^2 / h of work a step,
    /// booked in `damp`, and the step's energy record closes on backward
    /// Euler's own loss: with no force but the spring's, `M_g` (v1 - v0) = -h
    /// (k x1 + c v1) (x the coordinate less q0, its step h v1), so (kinetic +
    /// elastic) falls by h c v1^2 + `M_g` dv^2 / 2 + k dx^2 / 2 a step, the
    /// damper's work and the method's, and the balance is the method's part.
    /// From rest at the pose on each joint, launched at v0, one step.
    #[test]
    fn a_joint_springs_damper_books_its_work_a_step() {
        for (what, kind, [k, c, preload], gm) in three_joints() {
            let mut sol = jointed(
                &kind,
                &format!(r#""stiffness": {k}, "damping": {c}, "preload": {preload}"#),
            );
            let h = sol.model.h;
            let tol = sol.model.newton_tol;
            // launched at 0.3 rad/s of its turn: a screw at 0.3 m/s would hold M_g v / h = 1.5e8 N
            // in its momentum row, whose rounding (an ulp 3e-8 N) is over newton_tol (rung X.4's
            // first run halved 254 times there; the report's documented limit)
            let v0 = sol.model.bodies[2].turn().map_or(0.3, |turn| 0.3 / turn);
            sol.v[0] = v0;
            sol.e0 = sol.kinetic() + sol.last.u;
            sol.step(h, h, 0).unwrap();
            assert_eq!(sol.counters.halvings, 0, "{what}: one step, never halved");
            let dq = sol.q[0];
            let want = c * dq * dq / h;
            assert!(want > 0.0, "{what}: the damper did work");
            assert!(
                (sol.e_damp - want).abs() <= 1e-12 * want,
                "{what}: damp {} against c dq^2 / h = {want}",
                sol.e_damp
            );
            let [e_in, _, damp, _, kin, el, _, balance] = sol.energy();
            assert!(e_in == 0.0, "{what}: nothing put in");
            assert!(damp.to_bits() == sol.e_damp.to_bits());
            let x1 = dq + preload / k;
            assert!(
                (el - k * x1 * x1 / 2.0).abs() <= 1e-12 * el,
                "{what}: elastic {el}"
            );
            assert!(
                (kin - gm * sol.v[0] * sol.v[0] / 2.0).abs() <= 1e-12 * kin,
                "{what}: kinetic {kin}"
            );
            let method = gm * (sol.v[0] - v0).powi(2) / 2.0 + k * dq * dq / 2.0;
            // the momentum row is solved to newton_tol (N or N m), its force's error times the
            // step's move h v1 the energy's
            let reach = 2.0 * tol * dq.abs() + 1e-12 * method;
            assert!(
                (balance - method).abs() <= reach,
                "{what}: the balance {balance} against the method's loss {method} (within {reach})"
            );
            println!("{what}: damp {want:e} J, the method's {method:e} J, balance {balance:e} J");
        }
    }

    /// Rung X.4 (X.0-derive section e): a joint spring on a screw is a force
    /// along its axis, -M, so it enters the thread's normal force through `F_z`
    /// as well as through Q: N = `N_0` + M cos(lambda) (-(-M) / cos(lambda) + (-M)
    /// sin(lambda) tan(lambda)), `N_0` the thread's without it.  Held three ways
    /// on `screw_lift`'s nut ([`SCREW`]) slipping up at v1 against its weight:
    ///
    /// - its bound is `mu` |`N_0` + k q1 cos(lambda)| / sin(lambda), from the
    ///   constants;
    /// - its evaluation (bound, its q-column, the row and its Jacobian) is the
    ///   point spring's along the axis of the same stiffness laid at rest, to
    ///   rounding: the same force on the same body;
    /// - its q-column (`dnf`) is its central difference in q, and both `mu` k
    ///   cos(lambda) / sin(lambda).
    #[test]
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn a_joint_spring_on_a_screw_enters_the_threads_normal_force_axially() {
        let (m, i, _, r, g) = SCREW;
        let (mu, ks) = (0.2, 500.0);
        let lambda = lead_angle();
        let (sl, cl, tl) = (lambda.sin(), lambda.cos(), lambda.tan());
        let joint =
            format!(r#", "springs": [{{"name": "hold", "joint": "Nut", "stiffness": {ks}}}]"#);
        let mut js = screwed_with(mu, 0.0, "right", None, &joint);
        let mut pt = screwed(mu, 0.0, "right", None, Some(ks));
        let h = js.model.h;
        let (q, v0, v1) = (0.01, 0.0, 0.05);
        let at = |sol: &mut Solver, q: f64| {
            sol.q[0] = q;
            screw_system(sol, v0, v1, 0.0)
        };
        let (rj, jj, ej) = at(&mut js, q);
        let q1 = q + h * v1;
        let n0 = cl * (m - i / (r * r)) * (v1 - v0) / h + m * g / cl - m * g * sl * tl;
        let n = n0 + ks * q1 * cl;
        let want = mu * n.abs() / sl;
        assert!(n > 0.0 && n0 > 0.0, "the thread presses: N > 0");
        assert!(
            (ej.nf[0] - want).abs() <= 1e-12 * want,
            "the bound {} against mu |N_0 + M cos(lambda)| / sin(lambda) = {want}",
            ej.nf[0]
        );
        let (rp, jp, ep) = at(&mut pt, q);
        let close = |a: f64, b: f64| (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1e-300);
        assert!(close(ej.nf[0], ep.nf[0]), "{} {}", ej.nf[0], ep.nf[0]);
        assert!(close(ej.dnf[0], ep.dnf[0]), "{} {}", ej.dnf[0], ep.dnf[0]);
        assert!(
            close(ej.dnfv[0], ep.dnfv[0]),
            "{} {}",
            ej.dnfv[0],
            ep.dnfv[0]
        );
        for (a, b) in rj.iter().zip(&rp).chain(jj.iter().zip(&jp)) {
            assert!(
                close(*a, *b),
                "the joint spring's system {a} against the point spring's {b}"
            );
        }
        let dq = 1e-7;
        let (.., up) = at(&mut js, q + dq);
        let (.., down) = at(&mut js, q - dq);
        let fd = (up.nf[0] - down.nf[0]) / (2.0 * dq);
        let want = mu * ks * cl / sl;
        assert!(
            (fd - want).abs() <= 1e-6 * want,
            "d bound / dq's difference {fd} against mu k cos(lambda) / sin(lambda) = {want}"
        );
        assert!(
            (ej.dnf[0] - fd).abs() <= 1e-6 * want,
            "the bound's q-column {} against its difference {fd}",
            ej.dnf[0]
        );
        println!("the screw's N: {n0:e} N without, {n:e} N with the spring; d bound/dq {fd:e}");
    }

    /// Rung AD.4 (AD.3's verify, note 8: the thread reads the force laws
    /// through `pair_ends_of`, untested there): a force law on a screw's nut
    /// enters the thread's normal force as a point spring does.  A bumper
    /// pressed and pushing is the spring's law, k (L - L0) + c dL/dt, so a
    /// bumper from the nut's axis point to the world's point above it
    /// (preloaded p, so L0 = `L_lay` + p / k) and a point spring of the same
    /// k and c at `rest_length` L0 give `screw_lift`'s nut ([`SCREW`]),
    /// slipping up at v1, the same evaluation to the rounding: the thread's
    /// bound, its q- and v-columns, the system's rows and Jacobian.  The
    /// bumper's line closes as the nut rises, so it stays pressed (asserted).
    #[test]
    fn a_bumper_on_a_screw_enters_the_threads_normal_force_as_a_spring() {
        let (k, c, p) = (500.0, 2.0, 5.0);
        let l_lay = 0.3 - 0.1;
        let l0 = l_lay + p / k;
        let point = r#""body_a": "Nut", "point_a": [0, 0, 0], "point_b": [0, 0, 0.3]"#;
        let bump = format!(
            r#", "forces": [{{"kind": "bumper", "name": "pad", {point}, "stiffness": {k},
                            "damping": {c}, "preload": {p}}}]"#
        );
        let spring = format!(
            r#", "springs": [{{"name": "hold", {point}, "stiffness": {k}, "damping": {c},
                             "rest_length": {l0}}}]"#
        );
        let mut fb = screwed_with(0.2, 0.0, "right", None, &bump);
        let mut sp = screwed_with(0.2, 0.0, "right", None, &spring);
        let (q, v0, v1) = (0.01, 0.0, 0.05);
        let at = |sol: &mut Solver| {
            sol.q[0] = q;
            screw_system(sol, v0, v1, 0.0)
        };
        let (rb, jb, eb) = at(&mut fb);
        let (rs, js, es) = at(&mut sp);
        let fe = &eb.forces[0];
        assert!(
            fe.len < l0 && fe.p < 0.0,
            "pressed and pushing: L {} against L0 {l0}, P {}",
            fe.len,
            fe.p
        );
        let close = |a: f64, b: f64| (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1e-300);
        assert!(close(fe.p, es.springs[0].p), "{} {}", fe.p, es.springs[0].p);
        assert!(close(eb.nf[0], es.nf[0]), "{} {}", eb.nf[0], es.nf[0]);
        assert!(close(eb.dnf[0], es.dnf[0]), "{} {}", eb.dnf[0], es.dnf[0]);
        assert!(
            close(eb.dnfv[0], es.dnfv[0]),
            "{} {}",
            eb.dnfv[0],
            es.dnfv[0]
        );
        for (a, b) in rb.iter().zip(&rs).chain(jb.iter().zip(&js)) {
            assert!(
                close(*a, *b),
                "the bumper's system {a} against the point spring's {b}"
            );
        }
        println!(
            "screw with a bumper: P {:e} N, the thread's bound {:e} N, the spring's {:e} N",
            fe.p, eb.nf[0], es.nf[0]
        );
    }

    /// Rung AD.4 (AD.3's verify, note 8: a hinge's thrust bearing reads the
    /// force laws through `f3`, untested there): a magnet pulling along a
    /// rough hinge's axis loads its thrust bearing.  A lid on a hinge about
    /// z with `mu` and a bearing `radius`, no gravity, a magnet from the
    /// lid's point on the axis to the world's point 1 mm above it
    /// (`magnet_latch`'s F0 = 12.5 N, g0 = 4 mm, so F(1 mm) = 8 N along
    /// +z): after a step the bearing's normal force is the magnet's pull,
    /// F0 (g0 / (g0 + L))^2, and the friction row's bound mu radius times
    /// it.  The lid does not turn (nothing drives it), so L stays 1 mm.
    #[test]
    fn a_magnet_along_a_hinges_axis_loads_its_thrust_bearing() {
        let (f0, g0, l, mu, radius) = (12.5_f64, 0.004_f64, 0.001_f64, 0.3, 0.005);
        let text = format!(
            r#"{{"involve_scene": 16,
             "bodies": [{{"name": "Top", "kind": "fixed"}},
                        {{"name": "Post", "kind": "fixed", "position": [0, 0.05, 0]}},
                        {{"name": "Lid", "kind": "hinge", "axis": [0, 0, 1], "mass": 0.1,
                          "inertia": [[1e-4, 0, 0], [0, 1e-4, 0], [0, 0, 1e-4]]}}],
             "scenario": {{"gravity": [0, 0, 0]}},
             "solver": {{"mode": "tendon"}},
             "tendons": {{"cables": [{{"name": "c", "EA": 2000.0, "diameter": 0.0005,
                                     "nodes": [{{"type": "end", "body": "Top", "point": [0, 0, 0]}},
                                               {{"type": "end", "body": "Post", "point": [0, 0, 0]}}]}}],
                         "joints": [{{"body": "Lid", "mu": {mu}, "radius": {radius}}}],
                         "forces": [{{"kind": "magnet", "name": "catch", "body_a": "Lid",
                                      "point_a": [0, 0, 0], "point_b": [0, 0, {l}],
                                      "F0": {f0}, "g0": {g0}}}]}}}}"#
        );
        let sc = involve_scene::Scene::parse(&text, None).unwrap();
        sc.validate().unwrap();
        let mut sol = Solver::new(Model::new(&sc, None).unwrap()).unwrap();
        let h = sol.model.h;
        sol.step(h, h, 0).unwrap();
        let pull = f0 * (g0 / (g0 + l)).powi(2);
        assert!(
            (sol.last.forces[0].len - l).abs() <= 4.0 * f64::EPSILON * l,
            "the gap held: {}",
            sol.last.forces[0].len
        );
        assert!(
            (sol.thrust[2] - pull).abs() <= 1e-12 * pull,
            "the thrust bearing's load {} against the magnet's pull {pull}",
            sol.thrust[2]
        );
        let ctx = Ctx {
            t1: sol.t + h,
            ..slide_ctx(h)
        };
        // the lid's rate and its friction row's force, both at rest
        let ev = sol.system(&[0.0, 0.0], &ctx).unwrap().2;
        let bound = mu * radius * pull;
        assert!(
            (ev.nf[0] - bound).abs() <= 1e-12 * bound,
            "the bearing's bound {} against mu radius F = {bound}",
            ev.nf[0]
        );
        println!(
            "hinge thrust: magnet {pull} N along the axis, bearing bound {:e} N m",
            ev.nf[0]
        );
    }
}

/// Rung Z.3's pass line, in the solver: the law's rows against their
/// central difference on a line and on a spline, the spline's continuity
/// at every knot and across the periodic seam, and the rescue's search
/// stepping to a knot with the piece in the active set.
#[cfg(test)]
mod law_tests {
    use super::{Ctx, GAP_HOLD, Rescue, Solver, gam_law, gam_of, slip_weff};
    use crate::law::{Law, natural_moments, periodic_moments};
    use crate::model::Model;
    use involve_scene::tendons::{LawInterp, LawSense, TendonLaw};

    /// Rung AM.3c (GitHub #32, triage 0037): the recliner's catch at half its step (t = 0.4563
    /// s, its tooth's face of slope 30, the slip's `J_t` and `kappa` at the step's start as the
    /// trace read them) has its slip branch inconsistent for the slip the catch makes (the pawl
    /// rising across the face, `f` at `-mu kappa lam`: `slip_weff` below 0, b's term `(1 - mu
    /// kappa J_t[b]) / m_b` the larger) and consistent for the other (`1 + mu kappa J_t[b]`), and
    /// each is the sum of its two coordinates' terms as derived.
    #[test]
    fn a_catch_past_the_jam_is_inconsistent_for_one_slip_alone() {
        let (back, pawl) = (0.145_620_586_563_597_05, 1.855_625_583_860_545_8e-5);
        let (s, fp, mu, kappa) = (1.0, 30.0, 0.15, 426.762_742_922_800_16);
        let jt = [-0.004_039_411_185_319_075, 0.049_945_062_909_055_52];
        let jn = [-s * fp, s];
        let inv = [1.0 / back, 1.0 / pawl];
        // past the jam: the face's friction at its bound turns the row's push on b around
        assert!(mu * kappa * jt[1] > 1.0, "{}", mu * kappa * jt[1]);
        for sgn in [-1.0, 1.0] {
            let want = jn[0] * (jn[0] + sgn * mu * kappa * jt[0]) / back
                + jn[1] * (jn[1] + sgn * mu * kappa * jt[1]) / pawl;
            let got = slip_weff((jn, jt), mu * kappa, sgn, inv);
            assert!(
                (got - want).abs() <= 1e-12 * want.abs(),
                "{sgn}: {got} {want}"
            );
            println!("slip_weff at sgn {sgn}: {got:.4e}");
        }
        assert!(slip_weff((jn, jt), mu * kappa, -1.0, inv) < 0.0);
        assert!(slip_weff((jn, jt), mu * kappa, 1.0, inv) > 0.0);
        // a given coordinate (inverse mass 0) adds nothing
        let alone = slip_weff((jn, jt), mu * kappa, -1.0, [0.0, 1.0 / pawl]);
        let want = (1.0 - mu * kappa * jt[1]) / pawl;
        assert!((alone - want).abs() <= 1e-12 * want.abs(), "{alone} {want}");
    }

    /// Rung AM.3c, attempt 2 (its first attempt's verifier, note 7): the guard behind the stop
    /// "law NAME's friction at a catch past its jam stands past its bound" names a law whose
    /// friction stands past `mu kappa lam` by more than `newton_tol` at a catch (the law's
    /// multipliers at the last committed step both 0), and nothing within the bound or at a law
    /// already carrying load: no case reaches it (the rule's stick held the recliner's catch at
    /// 0.33 of its bound), so the predicate is held here on a solved system's slip.
    #[test]
    fn a_stick_past_its_bound_at_a_catch_is_named() {
        let mut sol = lawed(
            r#"{"name": "v", "body_a": "Wheel", "body_b": "Follower", "sense": ">=",
                "mu": 0.3, "point": [-0.03, 0, 0.02],
                "profile": [[0, 0.1], [0.3, 0], [0.6, 0.1]]}"#,
        );
        sol.q = vec![0.29, 0.0];
        sol.last.law = sol.laws_at(&sol.q);
        let c = ctx(&sol);
        // the first piece's row engaged, as in the valley's test
        let (_, _, ev) = sol.system(&[2.0, 0.0, 0.3, 0.0, 0.05], &c).unwrap();
        let sl = ev.slip[0].unwrap_or_else(|| panic!("the law's friction"));
        let lam = ev.ll[0] + ev.ll[1];
        let bound = 0.3 * sl.kappa * lam;
        assert!(bound > 0.0, "the bound {bound}");
        let tol = sol.model.newton_tol;
        assert!(
            sol.ll.iter().all(|&l| l <= 0.0),
            "a catch: no load at the start"
        );
        let with = |f: f64| {
            let mut e = ev.clone();
            e.lf[0] = f;
            e
        };
        // past the bound by twice newton_tol, either sign: named, with its force and bound
        for f in [bound + 2.0 * tol, -bound - 2.0 * tol] {
            let got = sol.law_catch_past_bound(&with(f));
            let (name, gf, gb) = got.unwrap_or_else(|| panic!("{f} past {bound}: not named"));
            assert_eq!(name, "v");
            assert_eq!(gf.to_bits(), f.to_bits());
            assert_eq!(gb.to_bits(), bound.to_bits());
        }
        // at the bound and within newton_tol of it: Coulomb's answer, not named
        for f in [bound, -bound, bound + 0.5 * tol, 0.0] {
            assert!(sol.law_catch_past_bound(&with(f)).is_none(), "{f}");
        }
        // a law carrying load at the step's start keeps the box, which the guard does not read
        sol.ll[0] = lam;
        assert!(sol.law_catch_past_bound(&with(2.0 * bound + 1.0)).is_none());
    }

    /// Rung AM.3 (GitHub #32, triage 0037): a law with friction has its rows' gam `h^2` over the
    /// heavier of its two coordinates' train masses where both are free (the recliner's back, 0.1456 kg m^2,
    /// over its pawl's 1.8556e-5: the back's, where AI.6 read the pawl's and the catch stopped),
    /// the free one's where the step gives the other, either way round, and the global gam
    /// where it gives both; a law without friction keeps b's (AI.6's).
    #[test]
    fn a_laws_rows_take_the_heavier_of_its_two_coordinates() {
        let law = Law {
            name: "ratchet".into(),
            a: 0,
            b: 1,
            s: 1.0,
            x: vec![0.0, 1.0],
            y: vec![0.0, 1.0],
            m: vec![0.0; 2],
            period: None,
            spline: false,
            bodies: (0, 0),
            point: Some([-0.05, 0.0, 0.0]),
            mu: 0.15,
        };
        let smooth = Law {
            point: None,
            mu: 0.0,
            ..law.clone()
        };
        let (back, pawl, h) = (0.145_620_586_563_597_05, 1.855_625_583_860_545_8e-5, 1e-4);
        let groups = [0usize, 1];
        let gam = |m: &[f64], free: &[usize]| gam_law((m, &groups), h, free, &law);
        assert_eq!(
            gam(&[back, pawl], &[0, 1]).to_bits(),
            (h * h / back).to_bits(),
            "a the heavier"
        );
        assert_eq!(
            gam(&[pawl, back], &[0, 1]).to_bits(),
            (h * h / back).to_bits(),
            "b the heavier"
        );
        assert_eq!(
            gam(&[back, pawl], &[1]).to_bits(),
            (h * h / pawl).to_bits(),
            "a given: b's"
        );
        assert_eq!(
            gam(&[pawl, back], &[0]).to_bits(),
            (h * h / pawl).to_bits(),
            "b given: a's"
        );
        assert_eq!(
            gam(&[back, pawl], &[]).to_bits(),
            gam_of(&[back, pawl], h).to_bits(),
            "both given"
        );
        // a law without friction keeps b's (rung AI.6), a's where the step gives b
        let plain = |m: &[f64], free: &[usize]| gam_law((m, &groups), h, free, &smooth);
        assert_eq!(
            plain(&[back, pawl], &[0, 1]).to_bits(),
            (h * h / pawl).to_bits(),
            "no friction: b's"
        );
        assert_eq!(
            plain(&[back, pawl], &[0]).to_bits(),
            (h * h / back).to_bits(),
            "no friction, b given: a's"
        );
        // the ratio the recliner's row was softer by on AI.6's reading (AM.1's 7848)
        println!("back over pawl: {:.1}", back / pawl);
        assert!((back / pawl - 7848.0).abs() < 1.0);
    }

    /// The wheel's moment of inertia about its axis (kg m^2): body a.
    const I_W: f64 = 2e-5;
    /// The follower's mass (kg): body b, a slide.
    const M_F: f64 = 0.05;
    /// The step (s).
    const H: f64 = 1e-3;

    /// A wheel (a free hinge, body a, coordinate 0) and a follower (a free
    /// slide up, body b, coordinate 1), gravity off, the law `law` between
    /// them, a slack tie cord the tendon mode needs.
    fn lawed(law: &str) -> Solver {
        let text = format!(
            r#"{{"involve_scene": 12,
             "bodies": [{{"name": "Frame", "kind": "fixed"}},
                        {{"name": "Anchor", "kind": "fixed", "position": [0, 0.5, 0]}},
                        {{"name": "Wheel", "kind": "hinge", "axis": [0, -1, 0], "mass": 0.05,
                          "inertia": [[{I_W}, 0, 0], [0, {I_W}, 0], [0, 0, {I_W}]]}},
                        {{"name": "Follower", "kind": "slide", "position": [0.03, 0, 0],
                          "axis": [0, 0, 1], "mass": {M_F}}}],
             "scenario": {{"gravity": [0, 0, 0]}},
             "solver": {{"mode": "tendon"}},
             "tendons": {{"cables": [{{"name": "tie", "EA": 2000, "diameter": 0.001, "slack": 0.05,
                                     "nodes": [{{"type": "end", "body": "Frame", "point": [0, 0, 0.1]}},
                                               {{"type": "end", "body": "Anchor", "point": [0, 0, 0.1]}}]}}],
                          "laws": [{law}]}}}}"#
        );
        let sc = involve_scene::Scene::parse(&text, None).unwrap();
        sc.validate().unwrap();
        Solver::new(Model::new(&sc, None).unwrap()).unwrap()
    }

    /// Both coordinates free, a step of `H` from the solver's state.
    fn ctx(sol: &Solver) -> Ctx {
        Ctx {
            free: vec![0, 1],
            presi: Vec::new(),
            qp: Vec::new(),
            vp: vec![0.0, 0.0],
            h: H,
            t1: sol.t + H,
            gref: Vec::new(),
            mom0: Vec::new(),
        }
    }

    /// Every block of the system at `x` against the central difference of
    /// its rows (relative to each row's scale, as the coupling's test takes
    /// it), the worst printed under `what`.
    fn central(sol: &mut Solver, x: &[f64], what: &str) {
        let step = ctx(sol);
        central_in(sol, x, &step, what);
    }

    /// [`central`] in the step `step` (rung Z.4, attempt 2: one coordinate
    /// given, its rate and its end in `step`).
    fn central_in(sol: &mut Solver, x: &[f64], step: &Ctx, what: &str) {
        let (r0, jm, _) = sol.system(x, step).unwrap();
        let n = x.len();
        let mut worst = 0.0_f64;
        for col in 0..n {
            let dx = 1e-7 * x[col].abs().max(1e-3);
            let (mut xp, mut xm) = (x.to_vec(), x.to_vec());
            xp[col] += dx;
            xm[col] -= dx;
            let (rp, _, _) = sol.system(&xp, step).unwrap();
            let (rm, _, _) = sol.system(&xm, step).unwrap();
            for row in 0..n {
                let fd = (rp[row] - rm[row]) / (2.0 * dx);
                let an = jm[row * n + col];
                let scale = (0..n)
                    .map(|cc| jm[row * n + cc].abs())
                    .fold(r0[row].abs(), f64::max);
                let e = (fd - an).abs() / scale;
                worst = worst.max(e);
                assert!(
                    e < 1e-6,
                    "{what}: row {row}, column {col}: the Jacobian {an}, the central difference {fd}"
                );
            }
        }
        println!("{what}: worst {worst:e} of each row's scale against the central difference");
    }

    /// A law `"<="` with no force writes its force and its reaction as 0,
    /// not -0 (rung Z.3's verify, note 9: `s (l_0 + l_1)` with s = -1 and
    /// both multipliers zero is -0, which a CSV export prints as "-0").
    #[test]
    fn a_law_le_without_force_writes_plus_zero() {
        let sol = lawed(
            r#"{"name": "under", "body_a": "Wheel", "body_b": "Follower", "sense": "<=",
                "profile": [[0, 0.1], [1, 0.2]]}"#,
        );
        assert!(sol.model.laws[0].s < 0.0, "the law \"<=\"");
        for (what, x) in [("force", sol.law_force()), ("reaction", sol.law_reaction())] {
            assert!(
                x[0] == 0.0 && x[0].is_sign_positive(),
                "the law's {what} at the lay: {:?}",
                x[0]
            );
        }
        // its gap seated at the table, s (q_b - f(q_a)) = -(0 - 0) = -0 (rung Z.4's first
        // verify, note 3): written 0
        let seated = lawed(
            r#"{"name": "under", "body_a": "Wheel", "body_b": "Follower", "sense": "<=",
                "profile": [[0, 0], [1, 0.1]]}"#,
        );
        let raw = seated.laws_now()[0].gap;
        let gap = seated.law_gap()[0];
        assert!(
            raw == 0.0 && raw.is_sign_negative() && gap == 0.0 && gap.is_sign_positive(),
            "the seated law's gap -0 {raw:?} written {gap:?}"
        );
    }

    /// Rung Z.3's pass line (a): the law's rows and its columns in the
    /// momentum rows against their central difference, x = (`v_a`, `v_b`,
    /// `l_0`, `l_1`), the follower pressed into the table so the rows are
    /// engaged; the blocks derived from the scene's constants: gam = h^2 /
    /// mmax (`I_W` < `M_F`, so mmax = `M_F`), an engaged row `h J / gam` with
    /// J = (-s f', s), the momentum rows' columns `-J`.
    ///
    /// - **a line, at a valley**: the V table `[[0, 0.1], [0.3, 0], [0.6,
    ///   0.1]]`, `q_a` inside its first piece near the convex knot at 0.3:
    ///   the even row the first piece's line (slope -1/3), the odd row the
    ///   second's (slope +1/3) across the knot, both engaged;
    /// - **a spline**: `cam_lift`'s harmonic rise on five rows, natural, `q_a`
    ///   inside a piece: one row (a spline has no convex knot), its slope
    ///   f'(`q_a1`) and its f'' in the wheel's momentum row (`dQ_a/dq_a = -s
    ///   f'' l`).
    #[test]
    #[expect(
        clippy::float_cmp,
        reason = "each block is one product of the scene's constants: equal to the bit"
    )]
    fn a_laws_jacobian_rows_are_their_central_difference_on_a_line_and_a_spline() {
        let gam = H * H / M_F;
        // a line at a valley
        let mut sol = lawed(
            r#"{"name": "v", "body_a": "Wheel", "body_b": "Follower", "sense": ">=",
                "profile": [[0, 0.1], [0.3, 0], [0.6, 0.1]]}"#,
        );
        assert_eq!(sol.model.m, [I_W, M_F]);
        sol.q = vec![0.29, 0.0];
        // q_a1 = 0.29 + 0.002 h-scaled: inside piece 0; q_b below both lines; both rows pushing;
        // the law's friction force last (rung Z.4), held at 0 without a mu
        let x = [2.0, -3.0, 0.3, 0.2, 0.0];
        let (qa1, qb1) = (0.29 + H * x[0], H * x[1]);
        let law = &sol.model.laws[0];
        let at = law.at(qa1, qb1);
        assert_eq!(at.at.piece, 0, "inside the first piece");
        let (l0, l1) = (at.rows[0].unwrap(), at.rows[1].unwrap());
        let (s0, s1) = (-0.1 / 0.3, 0.1 / 0.3);
        assert!((l0.fp - s0).abs() < 1e-15 && (l1.fp - s1).abs() < 1e-15);
        assert!(at.row(0, 1.0, qb1).unwrap().0 < 0.0 && at.row(1, 1.0, qb1).unwrap().0 < 0.0);
        let c = ctx(&sol);
        let (_, jm, _) = sol.system(&x, &c).unwrap();
        let n = 5;
        // the momentum rows' columns -J: a's -(-s f'_j) = f'_j, b's -s; none on the friction
        assert_eq!(
            [jm[2], jm[3], jm[4], jm[n + 2], jm[n + 3], jm[n + 4]],
            [l0.fp, l1.fp, 0.0, -1.0, -1.0, 0.0]
        );
        // each engaged row h J / gam, nothing on the multipliers
        assert_eq!(
            &jm[2 * n..3 * n],
            &[-H * l0.fp / gam, H / gam, 0.0, 0.0, 0.0]
        );
        assert_eq!(
            &jm[3 * n..4 * n],
            &[-H * l1.fp / gam, H / gam, 0.0, 0.0, 0.0]
        );
        // a law without friction: its friction row r = f (rung Z.4)
        assert_eq!(&jm[4 * n..5 * n], &[0.0, 0.0, 0.0, 0.0, 1.0]);
        central(&mut sol, &x, "a line at its valley, both rows engaged");
        // a spline: cam_lift's harmonic rise (h_lift 0.01 m over pi / 2) on five rows
        let rows: Vec<[f64; 2]> = (0..5)
            .map(|i| {
                let th = f64::from(i) * std::f64::consts::FRAC_PI_8;
                [th, 0.005 * (1.0 - (2.0 * th).cos())]
            })
            .collect();
        let profile: Vec<String> = rows
            .iter()
            .map(|r| format!("[{}, {}]", r[0], r[1]))
            .collect();
        let mut sol = lawed(&format!(
            r#"{{"name": "cam", "body_a": "Wheel", "body_b": "Follower", "sense": ">=",
                 "interp": "spline", "profile": [{}]}}"#,
            profile.join(", ")
        ));
        sol.q = vec![0.5, 0.0];
        // the piece is odd, so the table is the odd row's, l_1; the even row has no line
        let x = [3.0, -0.5, 0.0, 0.4, 0.0];
        let (qa1, qb1) = (0.5 + H * x[0], H * x[1]);
        let law = &sol.model.laws[0];
        let at = law.at(qa1, qb1);
        assert_eq!(at.at.piece, 1, "inside the second piece");
        assert!(
            at.rows[0].is_none() && at.rows[1] == Some(at.at),
            "a spline has one row, its piece's parity's"
        );
        assert!(
            at.at.fpp.abs() > 1e-3,
            "a piece that bends: f'' {}",
            at.at.fpp
        );
        let (_, jm, _) = sol.system(&x, &c).unwrap();
        // the wheel's momentum row: I / h on its rate, less h dQ_a/dq_a = -s f'' l
        let want = I_W / H + H * at.at.fpp * x[3];
        assert!(
            (jm[0] - want).abs() <= 1e-12 * want,
            "{} against {want}",
            jm[0]
        );
        assert_eq!(
            &jm[2 * n..3 * n],
            &[0.0, 0.0, 1.0, 0.0, 0.0],
            "no line: r = l_0"
        );
        assert_eq!(
            &jm[3 * n..4 * n],
            &[-H * at.at.fp / gam, H / gam, 0.0, 0.0, 0.0]
        );
        central(&mut sol, &x, "a spline inside a piece");
    }

    /// A law from its table, for the table's own tests.
    fn table(rows: &[[f64; 2]], period: bool, spline: bool) -> Law {
        let span = rows[rows.len() - 1][0] - rows[0][0];
        let l = TendonLaw {
            name: "t".into(),
            body_a: "A".into(),
            body_b: "B".into(),
            profile: rows.to_vec(),
            sense: LawSense::AtLeast,
            period: period.then_some(span),
            interp: if spline {
                LawInterp::Spline
            } else {
                LawInterp::Linear
            },
            point: None,
            mu: None,
        };
        Law::new(&l, "tendons.laws[0](t)", 0, 1).unwrap()
    }

    /// Rung Z.3's pass line (b): the spline's f' and f'' continuous at
    /// every knot, the periodic seam included (the last piece's end against
    /// the first's start, and the wrapped table either side of it), each
    /// piece through its two rows, the natural ends' f'' zero, and the
    /// moments the interior equations' solution (Z.0's section 5): `h_{i-1}
    /// M_{i-1} + 2 (h_{i-1} + h_i) M_i + h_i M_{i+1} = 6 (s_i - s_{i-1})`.
    /// Each to the rounding of its terms: 1e-12 of the table's scale.  The
    /// tables: `cam_lift`'s nine-row rise (natural), a closed six-row tooth
    /// with unequal widths (periodic), and the smallest periodic tables (two
    /// and three pieces: the cyclic solve's direct form and its first
    /// Sherman and Morrison).
    #[test]
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's symbols (Z.0-derive section 5)"
    )]
    fn a_splines_f_prime_and_f_second_are_continuous_at_every_knot_and_the_seam() {
        let rise: Vec<[f64; 2]> = (0..9)
            .map(|i| {
                let th = f64::from(i) * std::f64::consts::PI / 16.0;
                [th, 0.005 * (1.0 - (2.0 * th).cos())]
            })
            .collect();
        let tooth = [
            [0.0, 0.0],
            [0.1, 0.05],
            [0.25, 0.12],
            [0.3, 0.2],
            [0.42, 0.08],
            [0.5, 0.0],
        ];
        let two = [[0.0, 0.0], [0.2, 0.1], [0.5, 0.0]];
        let three = [[1.0, 0.3], [1.2, 0.5], [1.3, 0.1], [1.7, 0.3]];
        for (name, rows, period) in [
            ("the rise, natural", &rise[..], false),
            ("the tooth, periodic", &tooth[..], true),
            ("two pieces, periodic", &two[..], true),
            ("three pieces, periodic", &three[..], true),
        ] {
            let l = table(rows, period, true);
            let n = l.pieces();
            let x: Vec<f64> = rows.iter().map(|r| r[0]).collect();
            let y: Vec<f64> = rows.iter().map(|r| r[1]).collect();
            let want = if period {
                periodic_moments(&x, &y)
            } else {
                natural_moments(&x, &y)
            };
            assert_eq!(l.m, want, "{name}: the model's moments are the solve's");
            let scale = y.iter().fold(0.0_f64, |a, v| a.max(v.abs()))
                + l.m.iter().fold(0.0_f64, |a, v| a.max(v.abs()));
            let tol = 1e-12 * scale;
            for i in 0..n {
                let (f0, ..) = l.on(i, x[i]);
                let (f1, ..) = l.on(i, x[i + 1]);
                assert!(
                    (f0 - y[i]).abs() <= tol && (f1 - y[i + 1]).abs() <= tol,
                    "{name}: piece {i} through its rows"
                );
            }
            let w: Vec<f64> = x.windows(2).map(|p| p[1] - p[0]).collect();
            let s: Vec<f64> = (0..n).map(|i| (y[i + 1] - y[i]) / w[i]).collect();
            // the interior knots, and with a period the seam (knot 0 = knot n)
            let knots: Vec<usize> = if period {
                (0..n).collect()
            } else {
                (1..n).collect()
            };
            for &k in &knots {
                let (left, right) = (if k == 0 { n - 1 } else { k - 1 }, k);
                let xl = if k == 0 { x[n] } else { x[k] };
                let (_, slope_l, bend_l) = l.on(left, xl);
                let (_, slope_r, bend_r) = l.on(right, x[k]);
                println!(
                    "{name}: knot {k}: f' {slope_l:.12e} | {slope_r:.12e}, f'' {bend_l:.12e} | \
                     {bend_r:.12e}"
                );
                assert!(
                    (slope_l - slope_r).abs() <= tol,
                    "{name}: f' jumps at knot {k}"
                );
                assert!(
                    (bend_l - bend_r).abs() <= tol,
                    "{name}: f'' jumps at knot {k}"
                );
                let (mm, m0, mp) = (l.m[left], l.m[k], l.m[(k + 1) % (n + 1)]);
                let lhs = w[left] * mm + 2.0 * (w[left] + w[right]) * m0 + w[right] * mp;
                assert!(
                    (lhs - 6.0 * (s[right] - s[left])).abs() <= tol * (w[left] + w[right]) * 10.0,
                    "{name}: knot {k}'s equation"
                );
            }
            if period {
                // the wrapped table either side of the seam, a turn on: f and f' within one ulp of
                // the seam's slope times the wrap's rounding
                let p = x[n] - x[0];
                let e = 1e-9 * p;
                let (below, above) = (l.at(x[0] + 3.0 * p - e, 0.0), l.at(x[0] + 3.0 * p + e, 0.0));
                assert!((below.at.f - above.at.f).abs() <= 4.0 * e * below.at.fp.abs() + tol);
                assert!((below.at.fp - above.at.fp).abs() <= 4.0 * e * below.at.fpp.abs() + tol);
                assert_eq!(
                    above.at.piece - below.at.piece,
                    1,
                    "{name}: the seam a knot"
                );
            } else {
                assert!(
                    l.m[0] == 0.0 && l.m[n] == 0.0,
                    "{name}: a natural spline's ends"
                );
            }
        }
    }

    /// Rung Z.3's pass line (c): the rescue's line search ([`Solver::rescue_search`])
    /// along a direction whose full step carries the wheel's `q_a` across a
    /// knot of the table and does not lower the merit stops at the knot: the
    /// trial it takes has `q_a1` at the knot to the bisection's adjacent
    /// doubles of the step's share (`h |dv_a|` times a few ulps of 1), and
    /// the active set the search compares differs across the knot in the
    /// law's piece alone (its eight bytes; the follower held far above the
    /// table, so its rows are open on both sides: their code 0).  The
    /// wheel's momentum row alone moves (no force on it), `r = I (v_a - v0)
    /// / h` from rest: x's `v_a` 1, the full step's -1.5 (merit 2.25 times),
    /// the knot at the share 0.2 (`v_a` 0.5, merit a quarter).
    #[test]
    fn a_step_carrying_q_a_across_a_knot_lands_on_it_with_the_piece_in_sig() {
        let mut sol = lawed(
            r#"{"name": "teeth", "body_a": "Wheel", "body_b": "Follower", "sense": ">=",
                "period": 0.5, "profile": [[0, 0], [0.4, 0.1], [0.5, 0]]}"#,
        );
        let knot = 0.4;
        // q_a0 so that q_a1 at v_a = 0.5 is the knot; the follower 1 m above
        sol.q = vec![knot - 0.5 * H, 1.0];
        let c = ctx(&sol);
        let x = vec![1.0, 0.0, 0.0, 0.0, 0.0];
        let dx = vec![-2.5, 0.0, 0.0, 0.0, 0.0];
        sol.rescue = Rescue::Slide;
        let (r, _, ev) = sol.system(&x, &c).unwrap();
        let sig0 = sol.sig.clone();
        let full: Vec<f64> = x.iter().zip(&dx).map(|(a, d)| a + d).collect();
        let (_, _, evf) = sol.system(&full, &c).unwrap();
        let sig1 = sol.sig.clone();
        assert_eq!((ev.law[0].at.piece, evf.law[0].at.piece), (1, 0));
        // the tie's one segment, then the law's code (both rows open) and its piece's eight bytes
        assert_eq!(sig0.len(), 1 + 1 + 8);
        assert_eq!(sig0[..2], sig1[..2], "the same codes either side");
        assert_eq!(sig0[2..], 1_i64.to_le_bytes(), "the second piece");
        assert_eq!(sig1[2..], 0_i64.to_le_bytes(), "the first piece");
        let merit: f64 = r.iter().map(|v| v * v).sum();
        let (xt, (rt, _, evt)) = sol
            .rescue_search(&x, &dx, merit, &c)
            .unwrap()
            .expect("a trial at the knot");
        sol.rescue = Rescue::Off;
        let qa1 = evt.q1[0];
        let near = H * 2.5 * 8.0 * f64::EPSILON + 4.0 * crate::linalg::ulp(knot);
        println!(
            "the trial: v_a {} (the knot's 0.5), q_a1 {qa1:.17} against the knot {knot}, {:e} off, \
             within {near:e}; merit {:e} against {merit:e}",
            xt[0],
            (qa1 - knot).abs(),
            rt.iter().map(|v| v * v).sum::<f64>()
        );
        assert!((qa1 - knot).abs() <= near, "q_a1 {qa1} at the knot {knot}");
        assert!(rt.iter().map(|v| v * v).sum::<f64>() < merit);
    }

    /// The tunnelling stop (rung Z.3's
    /// `Solver::law_passed`; rung Z.4 for Z.3's verify, minor note 7, which
    /// found no test reaching it): a wheel turning so fast that even the
    /// halving's floor, h / 2^`HALVINGS`, carries `q_a` past two whole
    /// pieces of its table with the follower below the crests it passes
    /// stops the run, naming the law and the step.  The tooth: period 0.5,
    /// its back 0.49 wide; the wheel at `v_a` = 4 / (h / 2^`HALVINGS`), so
    /// the floor's step turns it 4 rad, eight teeth.
    #[test]
    fn a_wheel_past_whole_teeth_at_the_halvings_floor_stops_naming_the_law() {
        let mut sol = lawed(
            r#"{"name": "teeth", "body_a": "Wheel", "body_b": "Follower", "sense": ">=",
                "period": 0.5, "profile": [[0, 0], [0.49, 0.1], [0.5, 0]]}"#,
        );
        let floor = H / f64::from(1u32 << super::HALVINGS);
        sol.v = vec![4.0 / floor, 0.0];
        let err = match sol.step(H, H, 0) {
            Err(e) => e.to_string(),
            Ok(()) => panic!("the step was taken: q_a {}", sol.q[0]),
        };
        println!("{err}");
        assert!(
            err.contains(
                "law \"teeth\"'s q_a passes a whole piece of its table below a knot in \
                          one step at h = "
            ),
            "{err}"
        );
        let at = involve_scene::json::py_format_g(floor, 3);
        assert!(
            err.ends_with(&format!("at h = {at} s")),
            "at the floor: {err}"
        );
    }

    /// Issue 0003's escapement's tooth and step (`tests/cases/escapement_strike/`):
    /// the period 2 pi / 12, the face 0.005 rad wide, the crest 0.2 rad
    /// high, the scene's step.
    const ESC_P: f64 = std::f64::consts::PI / 6.0;
    /// The face's width (rad).
    const ESC_W: f64 = 0.005;
    /// The crest's height (rad).
    const ESC_Y: f64 = 0.2;
    /// The scene's step (s).
    const ESC_H: f64 = 1e-4;

    /// Issue 0003's escapement, gravity off and no motor: the wheel (a
    /// hinge, 1e-5 kg m^2 about its axis) under the law `catch`, its pallet
    /// (a hinge, `driven`) held by its angle drive at `qb`.
    fn escaped(qb: f64) -> Solver {
        let (p, xc, yc) = (ESC_P, ESC_P - ESC_W, ESC_Y);
        let text = format!(
            r#"{{"involve_scene": 12,
             "bodies": [{{"name": "Frame", "kind": "fixed"}},
                        {{"name": "Anchor", "kind": "fixed", "position": [0, 0.5, 0]}},
                        {{"name": "Wheel", "kind": "hinge", "position": [0, 0, 0.3],
                          "axis": [0, -1, 0], "mass": 0.05,
                          "inertia": [[5e-6, 0, 0], [0, 1e-5, 0], [0, 0, 5e-6]]}},
                        {{"name": "Pallet", "kind": "driven", "position": [-0.03, 0, 0.32],
                          "axis": [0, -1, 0], "mass": 0.01, "com": [0.02, 0, 0],
                          "inertia": [[1e-7, 0, 0], [0, 1e-6, 0], [0, 0, 1e-6]]}}],
             "drives": [{{"body": "Pallet", "type": "angle", "angle": [[0, {qb}], [1, {qb}]]}}],
             "scenario": {{"gravity": [0, 0, 0]}},
             "solver": {{"mode": "tendon"}},
             "tendons": {{"cables": [{{"name": "tie", "EA": 2000, "diameter": 0.001, "slack": 0.05,
                                     "nodes": [{{"type": "end", "body": "Frame", "point": [0, 0, 0.1]}},
                                               {{"type": "end", "body": "Anchor", "point": [0, 0, 0.1]}}]}}],
                          "laws": [{{"name": "catch", "body_a": "Wheel", "body_b": "Pallet",
                                    "sense": ">=", "period": {p}, "point": [0.03, 0, 0],
                                    "profile": [[0, 0], [{xc}, {yc}], [{p}, 0]]}}],
                          "settings": {{"step": {ESC_H}}}}}}}"#
        );
        let sc = involve_scene::Scene::parse(&text, None).unwrap();
        sc.validate().unwrap();
        Solver::new(Model::new(&sc, None).unwrap()).unwrap()
    }

    /// Rung AE.2's detection (issue 0003, `Solver::law_passed`'s one-crest
    /// rule): a step that carries the wheel over **one** crest with the
    /// follower below it, its start's rates carrying the follower into the
    /// face's line, is found (one: struck from above the line, and seated on
    /// it but turning into it), and the three steps the rule must leave
    /// alone are not (none): the follower riding its own line up to the
    /// crest (`law_split`'s ride), a follower whose reach over the step
    /// clears the crest, and a step over a valley (a convex knot).  Every number from the tooth's constants:
    /// period `P`, the back's crest at (`X_C`, `Y_C`), the face `W` = P -
    /// `X_C` wide with slope -`Y_C` / W.  The wheel starts `W / 5` up tooth
    /// -1's face from its foot at -P (global piece -3, wraps -2), the
    /// follower `Y_C / 2` high, so above the face's line there (`Y_C / 5`)
    /// and below the crest.
    ///
    /// Then the struck step itself, on issue 0003's escapement's constants
    /// (`escaped`: its pallet driven, as the issue's): it is halved, not
    /// committed whole, and the wheel ends the clock step on the face it
    /// struck, at the strike (`3 W / 4` up the face, the pallet's height),
    /// at rest, with no gap past `-STOP_PAST`, so no `law_past` (route.rs's
    /// `law_past_is_one_event_below_stop_past` holds that event's one and
    /// none).  Without the rule the step is committed on the back's far
    /// root, -0.658 rad at -1505 rad/s on piece -4 with its gap 2.8e-17:
    /// the issue, in one step.
    #[test]
    fn a_step_over_one_crest_with_the_follower_below_it_is_halved_not_committed() {
        const P: f64 = 0.5;
        const X_C: f64 = 0.49;
        const Y_C: f64 = 0.1;
        let w = P - X_C;
        let mut sol = lawed(&format!(
            r#"{{"name": "teeth", "body_a": "Wheel", "body_b": "Follower", "sense": ">=",
                "period": {P}, "profile": [[0, 0], [{X_C}, {Y_C}], [{P}, 0]]}}"#
        ));
        let qa0 = -P - w / 5.0;
        let qb0 = Y_C / 2.0;
        let face = sol.model.laws[0].at(qa0, qb0);
        assert_eq!(face.at.piece, -3, "on tooth -1's face");
        assert!(
            (face.at.f - Y_C / 5.0).abs() < 1e-12,
            "the face's line {}",
            face.at.f
        );
        // a step from q0 at the rates v0 that the solve ended at q1, its velocity x = (v_a, v_b,
        // l_0, l_1, f) with q1 = q0 + H v
        let passed = |sol: &mut Solver, q0: [f64; 2], v0: [f64; 2], q1: [f64; 2]| {
            sol.q = q0.to_vec();
            sol.v = v0.to_vec();
            sol.last.law = sol.laws_at(&sol.q);
            let c = ctx(sol);
            let x = [(q1[0] - q0[0]) / H, (q1[1] - q0[1]) / H, 0.0, 0.0, 0.0];
            let (_, _, ev) = sol.system(&x, &c).unwrap();
            (
                sol.last.law[0].at.piece,
                ev.law[0].at.piece,
                sol.law_passed(&ev, H, &c.free),
            )
        };
        // one: struck on the face, the wheel at the step's rate carried past its crest at -P - W
        // onto the back, 0.1 rad on, the follower still
        let past = -P - w - 0.1;
        let va = (past - qa0) / H;
        let (g0, g1, got) = passed(&mut sol, [qa0, qb0], [va, 0.0], [past, qb0]);
        println!("struck: pieces {g0} -> {g1}: {got:?}");
        assert_eq!((g0, g1), (-3, -4));
        assert_eq!(got, Some(("teeth".to_string(), super::LawPass::Crest)));
        // none: riding its own line (on the face's line at the start, moving along it, f'_face
        // v_a), the solve ending it just under the crest past it, as a pawl's chord sags under
        // its tip
        let (on, fp) = (face.at.f, face.at.fp);
        let (g0, g1, got) = passed(&mut sol, [qa0, on], [va, fp * va], [past, 0.999 * Y_C]);
        println!("riding: pieces {g0} -> {g1}: {got:?}");
        assert_eq!(((g0, g1), got), ((-3, -4), None));
        // one: seated on the face's line but still turning into it, the follower still (the
        // escapement at half its step: the strike's step lands on the face at its mean rate)
        let (g0, g1, got) = passed(&mut sol, [qa0, on], [va, 0.0], [past, on]);
        println!("seated, struck: pieces {g0} -> {g1}: {got:?}");
        assert_eq!((g0, g1), (-3, -4));
        assert_eq!(got, Some(("teeth".to_string(), super::LawPass::Crest)));
        // none: the follower's reach over the step clears the crest
        let (g0, g1, got) = passed(&mut sol, [qa0, qb0], [va, 0.0], [past, Y_C * 1.1]);
        println!("lifted: pieces {g0} -> {g1}: {got:?}");
        assert_eq!(((g0, g1), got), ((-3, -4), None));
        // none: over a valley, the foot at -P, from tooth 0's back onto tooth -1's face
        let back = -P + w / 5.0;
        let (g0, g1, got) = passed(&mut sol, [back, qb0], [(qa0 - back) / H, 0.0], [qa0, qb0]);
        println!("valley: pieces {g0} -> {g1}: {got:?}");
        assert_eq!(((g0, g1), got), ((-2, -3), None));
        // the struck step taken, on issue 0003's escapement (`escaped`): its pallet driven, held
        // at 3 Y / 4, the wheel W / 2 up a face, turning so that one step's free travel, W, is
        // twice the way to the crest and four times the way to the strike (3 W / 4 up)
        let (p, wf, yc) = (ESC_P, ESC_W, ESC_Y);
        let mut sol = escaped(0.75 * yc);
        let qa0 = -p - wf / 2.0;
        sol.q[0] = qa0;
        sol.v[0] = -wf / ESC_H;
        sol.last.law = sol.laws_at(&sol.q);
        assert_eq!(sol.last.law[0].at.piece, -3, "on tooth -1's face");
        let h0 = sol.counters.halvings;
        sol.step(ESC_H, ESC_H, 0).unwrap();
        let (piece, gap) = (sol.laws_now()[0].at.piece, sol.law_gap()[0]);
        let strike = -p - 0.75 * wf;
        println!(
            "taken: q_a {} on piece {piece} (the strike at {strike}), gap {gap:e}, {} halving(s), \
             v_a {}",
            sol.q[0],
            sol.counters.halvings - h0,
            sol.v[0]
        );
        assert!(sol.counters.halvings > h0, "halved");
        assert_eq!(piece, -3, "held on the face it struck");
        assert!(
            (sol.q[0] - strike).abs() < 1e-9,
            "at the strike: {}",
            sol.q[0]
        );
        assert!(gap >= -super::STOP_PAST, "no law_past: gap {gap:e}");
        // and a wheel so fast that even the halvings' floor, h / 2^HALVINGS, carries it W past
        // its crest stops the run naming the law and the crest, never committed silently
        let mut sol = escaped(0.75 * yc);
        let floor = ESC_H / f64::from(1u32 << super::HALVINGS);
        sol.q[0] = qa0;
        sol.v[0] = -wf / floor;
        sol.last.law = sol.laws_at(&sol.q);
        let err = match sol.step(ESC_H, ESC_H, 0) {
            Err(e) => e.to_string(),
            Ok(()) => panic!("the step was taken: q_a {}", sol.q[0]),
        };
        println!("{err}");
        let at = involve_scene::json::py_format_g(floor, 3);
        assert!(
            err.ends_with(&format!(
                "law \"catch\"'s q_a passes a crest of its table with the follower below it in \
                 one step at h = {at} s"
            )),
            "{err}"
        );
    }

    /// The friction box's scene (rung Z.4): a wheel (hinge, the law's a)
    /// and a pawl on a hinge (b) whose tip rides `cam_lift`'s harmonic rise
    /// on five rows (a spline, so f'' is in play), mu 0.3 at the tip.
    fn pawl_cam() -> Solver {
        let rows: Vec<String> = (0..5)
            .map(|i| {
                let th = f64::from(i) * std::f64::consts::FRAC_PI_8;
                format!("[{th}, {}]", 0.05 * (1.0 - (2.0 * th).cos()))
            })
            .collect();
        let text = format!(
            r#"{{"involve_scene": 12,
             "bodies": [{{"name": "Frame", "kind": "fixed"}},
                        {{"name": "Anchor", "kind": "fixed", "position": [0, 0.5, 0]}},
                        {{"name": "Wheel", "kind": "hinge", "axis": [0, -1, 0], "mass": 0.05,
                          "inertia": [[{I_W}, 0, 0], [0, {I_W}, 0], [0, 0, {I_W}]]}},
                        {{"name": "Pawl", "kind": "hinge", "position": [-0.03, 0, 0.03],
                          "axis": [0, -1, 0], "mass": 0.01, "com": [0.02, 0, 0],
                          "inertia": [[1e-7, 0, 0], [0, 1e-6, 0], [0, 0, 1e-6]]}}],
             "scenario": {{"gravity": [0, 0, 0]}},
             "solver": {{"mode": "tendon"}},
             "tendons": {{"cables": [{{"name": "tie", "EA": 2000, "diameter": 0.001, "slack": 0.05,
                                     "nodes": [{{"type": "end", "body": "Frame", "point": [0, 0, 0.1]}},
                                               {{"type": "end", "body": "Anchor", "point": [0, 0, 0.1]}}]}}],
                          "laws": [{{"name": "cam", "body_a": "Wheel", "body_b": "Pawl",
                                    "sense": ">=", "interp": "spline", "mu": 0.3,
                                    "point": [0.03, 0, -0.01], "profile": [{}]}}]}}}}"#,
            rows.join(", ")
        );
        let sc = involve_scene::Scene::parse(&text, None).unwrap();
        sc.validate().unwrap();
        Solver::new(Model::new(&sc, None).unwrap()).unwrap()
    }

    /// Rung Z.4's pass line: the law's friction box (its row, the
    /// momentum rows' friction columns and the force's turn with q in them,
    /// the bound's columns on the multipliers and on q) against the
    /// central difference of every row, in the stick branch and in the
    /// slip.  The geometry turns with both coordinates, so every derivative
    /// the box carries is exercised: a wheel (hinge a, `I_W`) and a pawl
    /// (hinge b, its point 0.0316 m from its pivot) on parallel axes, the
    /// table the spline through a harmonic rise (f'' nonzero inside its
    /// piece), mu 0.3 at the pawl's point; e and u both turn with the pawl
    /// (`w x e`), f' with the wheel.  x = (`v_a`, `v_b`, `l_0`, `l_1`, f), the
    /// pawl pressed into the table (its odd piece's row engaged).
    #[test]
    #[expect(
        clippy::many_single_char_names,
        clippy::float_cmp,
        reason = "the system's symbols: x, r, f, n and the step's context c; each block one \
                  product of the geometry's numbers, equal to the bit"
    )]
    fn a_laws_friction_box_jacobian_is_its_central_difference_in_stick_and_slip() {
        let mut sol = pawl_cam();
        sol.q = vec![0.5, 0.0];
        sol.last.law = sol.laws_at(&sol.q);
        let c = ctx(&sol);
        sol.rescue = Rescue::Slide;
        // kappa is the normal force per unit of the pawl's moment, about 1 / its arm: 35 per m here,
        // so the bound mu kappa l_1 is 4.2 N; the slip's f 50 N is past it
        for (what, f, branch) in [("stick", 0.01, 0u8), ("slip", 50.0, 2u8)] {
            let x = [3.0, -0.5, 0.0, 0.4, f];
            let (r, jm, ev) = sol.system(&x, &c).unwrap();
            let at = ev.law[0];
            assert_eq!(at.at.piece, 1, "inside the second piece");
            assert!(
                at.at.fpp.abs() > 1e-2,
                "a piece that bends: f'' {}",
                at.at.fpp
            );
            let sl = ev.slip[0].unwrap_or_else(|| panic!("the law's friction"));
            assert!(
                sl.dj.iter().flatten().all(|d| d.abs() > 1e-6)
                    && sl.dkappa.iter().all(|d| d.abs() > 1e-6),
                "every derivative of the slip is in play: {:?} {:?}",
                sl.dj,
                sl.dkappa
            );
            assert_eq!(
                sol.sig.last(),
                Some(&branch),
                "{what}: its branch in the active set"
            );
            let n = x.len();
            // the momentum rows' friction columns are -J_t; the slip's row is f - B: 1 on f,
            // -mu kappa on each multiplier
            assert_eq!([jm[4], jm[n + 4]], [-sl.j[0], -sl.j[1]]);
            if what == "slip" {
                let b = 0.3 * sl.kappa * 0.4;
                assert!(
                    (r[4] - (f - b)).abs() <= 1e-15 * f,
                    "{} against f - B = {}",
                    r[4],
                    f - b
                );
                assert_eq!(
                    &jm[4 * n + 2..5 * n],
                    &[-0.3 * sl.kappa, -0.3 * sl.kappa, 1.0]
                );
            }
            println!(
                "{what}: J_t {:?}, kappa {:.6}, dJ {:?}, dkappa {:?}, the row's residual {:e}",
                sl.j, sl.kappa, sl.dj, sl.dkappa, r[4]
            );
            central(&mut sol, &x, &format!("the friction box, {what}"));
        }
        sol.rescue = Rescue::Off;
    }

    /// Rung Z.4, attempt 2 (the first verify's defect 1): the law's
    /// friction row where one coordinate alone is free, the other given (a
    /// driven wheel and its pawl, `ratchet_clicks` with mu; a free wheel and a
    /// held pawl), against the central difference of every row, inside the
    /// cap and slipping.  `pawl_cam`'s scene, the given coordinate's end and
    /// rate in the step (`qp`, `vp`), x = (`v_free`, `l_0`, `l_1`, f) with
    /// `l_1` the engaged row (`q_a` inside piece 1).  The row is `f -
    /// clip(-k v_s, -B, B)`, `v_s = w v_o` (`w = T` for b free, `T / f'`
    /// for a free): its interior has 1 on f (the box's stick row had none,
    /// and with one free rate it shared its only column with the gap's row:
    /// the singular system that stopped `ratchet_clicks` with mu at t = 0.188
    /// s), and `v_s` none on the free rate but through w's turn with q.
    #[test]
    fn a_laws_friction_with_one_coordinate_free_is_its_kinematic_slip_and_its_central_difference() {
        let mut sol = pawl_cam();
        sol.q = vec![0.5, 0.0];
        sol.last.law = sol.laws_at(&sol.q);
        sol.rescue = Rescue::Slide;
        // (free, given, the given's rate)
        for (free, given, vo) in [(1usize, 0usize, 3.0), (0, 1, -0.05)] {
            let qo = sol.q[given] + H * vo;
            let mut vp = vec![0.0; 2];
            vp[given] = vo;
            let step = Ctx {
                free: vec![free],
                presi: vec![given],
                qp: vec![qo],
                vp,
                h: H,
                t1: sol.t + H,
                gref: Vec::new(),
                mom0: Vec::new(),
            };
            // the cap's interior under a large multiplier, a slip under a small one
            for (what, lam, branch) in [("interior", 0.4, 0u8), ("slip", 1e-6, 0)] {
                let x = [0.2, 0.0, lam, 0.01];
                let (r, jm, ev) = sol.system(&x, &step).unwrap();
                assert_eq!(ev.law[0].at.piece, 1, "inside the second piece");
                let sl = ev.slip[0].unwrap_or_else(|| panic!("the law's friction"));
                let at = ev.law[0].at;
                let w = if free == 1 { sl.tn } else { sl.tn / at.fp };
                let vs = w * vo;
                let bound = 0.3 * sl.kappa * lam;
                let code = *sol.sig.last().unwrap_or(&9);
                if what == "interior" {
                    assert_eq!(code, branch, "{what}, {free} free: inside the cap");
                } else {
                    assert_eq!(
                        code,
                        1 + u8::from(-vs > 0.0),
                        "{what}, {free} free: slipping against v_s {vs}"
                    );
                    assert!(
                        (r[3] - (0.01 + vs.signum() * bound)).abs() <= 1e-15,
                        "{what}: f + sgn(v_s) B, {}",
                        r[3]
                    );
                }
                // T = J_t[a] + f' J_t[b], the slip per unit q_a rate on the profile
                assert!((sl.tn - (sl.j[0] + at.fp * sl.j[1])).abs() <= 1e-15 * sl.tn);
                assert!(
                    sl.dtn.iter().all(|d| d.abs() > 1e-6),
                    "dT in play: {:?}",
                    sl.dtn
                );
                assert!((jm[3 * 4 + 3] - 1.0).abs() <= 0.0, "1 on f");
                println!(
                    "{what}, coordinate {free} free: v_s {vs:e}, B {bound:e}, the row's residual {:e}",
                    r[3]
                );
                central_in(&mut sol, &x, &step, &format!("one free ({free}), {what}"));
            }
        }
        sol.rescue = Rescue::Off;
    }

    /// Rung Z.4, attempt 2: a law with friction seated in a valley (both its
    /// rows engaged) holds its friction row open (`r = f`, branch 3): the
    /// two lines lock both coordinates, and a stick row on them made a third
    /// constraint on two (`ratchet_hold` with mu: a least-norm direction each
    /// step and the holding pawl let go eight times).
    #[test]
    fn a_law_with_friction_in_a_valley_holds_its_friction_open() {
        let mut sol = lawed(
            r#"{"name": "v", "body_a": "Wheel", "body_b": "Follower", "sense": ">=",
                "mu": 0.3, "point": [-0.03, 0, 0.02],
                "profile": [[0, 0.1], [0.3, 0], [0.6, 0.1]]}"#,
        );
        sol.q = vec![0.29, 0.0];
        sol.last.law = sol.laws_at(&sol.q);
        sol.rescue = Rescue::Slide;
        let c = ctx(&sol);
        // both rows engaged (the line test's x), and the first alone
        for (what, x, code) in [
            ("both", [2.0, -3.0, 0.3, 0.2, 0.05], 3u8),
            // q_b1 = 0: under the first piece's line (0.0027 at q_a1), over the second's
            ("one", [2.0, 0.0, 0.3, 0.0, 0.05], 0),
        ] {
            let (r, jm, ev) = sol.system(&x, &c).unwrap();
            assert!(ev.slip[0].is_some(), "the law's friction");
            let n = x.len();
            if code == 3 {
                assert_eq!(
                    &jm[4 * n..5 * n],
                    &[0.0, 0.0, 0.0, 0.0, 1.0],
                    "{what}: r = f"
                );
                assert!((r[4] - 0.05).abs() <= 0.0, "{what}: r = f");
            }
            assert_ne!(sol.sig.last(), None);
            let b = sol.sig.last().copied().unwrap_or(9);
            assert!(
                (code == 3) == (b == 3),
                "{what}: the friction's branch {b}, open only in the valley"
            );
        }
        sol.rescue = Rescue::Off;
    }

    /// Rung Z.4, attempt 3: a law's friction reads its slip from the line
    /// its contact is on (the engaged row's), not from the piece holding
    /// `q_a`.  A follower seated on a V's right piece alone, `q_a` 1e-10
    /// left of the valley's knot: the table there is the left piece (slope
    /// -1/3), the contact on the right's line (+1/3).  The slip read the
    /// left's, so an iterate either side of the knot turned the friction's
    /// direction under a normal that stayed put, and Newton went round
    /// three iterates to the halvings' floor (`ratchet_hold` with mu 0.1 at 7
    /// N, the face's -40 against the back's 0.386).
    #[test]
    fn a_laws_friction_reads_its_slip_from_the_engaged_rows_line() {
        let mut sol = lawed(
            r#"{"name": "v", "body_a": "Wheel", "body_b": "Follower", "sense": ">=",
                "mu": 0.3, "point": [-0.03, 0, 0.02],
                "profile": [[0, 0.1], [0.3, 0], [0.6, 0.1]]}"#,
        );
        let qa = 0.3 - 1e-10;
        // the follower on the table (the left piece's line, row 0), so the right's row 1 is
        // 2e-10 / 3 under it: a gap over GAP_HOLD (its g_ref 0), engaged by a multiplier
        let left = sol.laws_at(&[qa, 0.0])[0];
        let on_table = left.rows[0].map_or(f64::NAN, |l| l.f);
        sol.q = vec![qa, on_table];
        sol.last.law = sol.laws_at(&sol.q);
        sol.rescue = Rescue::Slide;
        let c = ctx(&sol);
        let at = sol.last.law[0];
        let right = at.rows[1].unwrap_or_else(|| panic!("the right piece's line"));
        let g1 = on_table - right.f;
        assert!(g1 > GAP_HOLD, "the right row's gap {g1:e}, over GAP_HOLD");
        let l1 = 2.0 * g1 / gam_of(&sol.model.m, H);
        let x = [0.0, 0.0, 0.0, l1, 0.0];
        let (_, jm, ev) = sol.system(&x, &c).unwrap();
        assert_eq!(ev.law[0].at.piece, 0, "q_a in the left piece");
        assert!(
            (ev.law[0].at.fp + 1.0 / 3.0).abs() < 1e-12,
            "the table's slope there"
        );
        let code = sol.sig[sol.sig.len() - 10];
        assert_eq!(code, 2, "the right row alone engaged");
        let sl = ev.slip[0].unwrap_or_else(|| panic!("the law's friction"));
        assert!(
            (sl.fp - right.fp).abs() <= 0.0,
            "the slip from the right's line, f' {} (the table's {})",
            sl.fp,
            ev.law[0].at.fp
        );
        // the momentum rows' friction columns carry that slip (-J_t)
        let n = x.len();
        assert!(
            (jm[4] + sl.j[0]).abs() + (jm[n + 4] + sl.j[1]).abs() <= 0.0,
            "the friction's columns {:?} against -J_t {:?}",
            [jm[4], jm[n + 4]],
            sl.j
        );
        sol.rescue = Rescue::Off;
    }

    /// Rung Z.4, attempt 4 (attempt 3's verify, defect 1): the bound
    /// `docs/outputs.md`'s `law_friction` row states is the one the run
    /// holds.  `pawl_cam`'s wheel turned at 3 rad/s into its rising
    /// profile, the pawl (a hinge) at rest on it, stepped `STEPS` times;
    /// at each committed step the law's multiplier is read back from the
    /// written columns as the page says, `s (law_force - J_t[b]
    /// law_friction)`, and `|law_friction| <= mu kappa lam`, `kappa = |t| /
    /// |e x u|`, with the pawl slipping at it (equal) on some step.  The
    /// page said "`mu` times the push over the cosine of the pressure
    /// angle": on a hinge the push is a moment (N m) and kappa carries the
    /// lever arm, so the written ratio `|law_friction| / (mu |law_force|)`
    /// is about kappa (1 / m), printed here, far from 1.
    #[test]
    fn a_laws_friction_is_at_most_mu_kappa_times_its_multiplier_as_written() {
        const STEPS: usize = 40;
        let mut sol = pawl_cam();
        let qa = 0.5;
        let on = sol.laws_at(&[qa, 0.0])[0].at.f;
        sol.q = vec![qa, on];
        sol.v = vec![3.0, 0.0];
        sol.last.law = sol.laws_at(&sol.q);
        let mu = sol.model.laws[0].mu;
        let s = sol.model.laws[0].s;
        let tol = sol.model.newton_tol;
        let (mut at_bound, mut ratio) = (0usize, (f64::INFINITY, 0.0_f64));
        for _ in 0..STEPS {
            sol.step(H, sol.t + H, 0).unwrap();
            let Some(Some(sl)) = sol.last.slip.first().copied() else {
                continue;
            };
            let (fr, push) = (sol.law_friction()[0], sol.law_force()[0]);
            let lam = sol.ll[0] + sol.ll[1];
            let read = s * (push - sl.j[1] * fr);
            assert!(
                (read - lam).abs() <= 1e-12 * lam.abs().max(1e-12),
                "the multiplier from the columns {read} against the solver's {lam}"
            );
            let bound = mu * sl.kappa * lam;
            // the slip's row `f - sgn B` is met to newton_tol (N), not to the bit
            assert!(
                fr.abs() <= bound + tol,
                "|law_friction| {fr} over mu kappa lam {bound} by more than newton_tol {tol}"
            );
            if bound > 0.0 && fr.abs() >= bound - tol {
                at_bound += 1;
            }
            if push != 0.0 && fr != 0.0 {
                let r = fr.abs() / (mu * push.abs());
                ratio = (ratio.0.min(r), ratio.1.max(r));
            }
        }
        println!(
            "{at_bound} of {STEPS} steps slipping at mu kappa lam; |law_friction| / (mu \
             |law_force|) from {:.3} to {:.3} (1 / m)",
            ratio.0, ratio.1
        );
        assert!(at_bound > 0, "no step slipped at its bound");
        assert!(ratio.0 > 2.0, "the push's ratio is the lever's, not 1");
    }

    /// Rung Z.4, attempt 3 (Cody and Waite's reduction, `Law::line`): a
    /// periodic line read at a wheel angle just under 0 (-0.00473 rad, a
    /// double every 8.7e-19) moves with each double of it, not in steps of
    /// one double of the reduced 0.519 (1.1e-16): over 256 consecutive
    /// doubles of `q_a`, on a face of slope -40, each value is the first's
    /// plus the slope times the move, to the rounding of f itself.  Rounded
    /// to the reduced double the face's line stood still for 128 doubles and
    /// then jumped 4.4e-15, a staircase that over gam was `ratchet_hold`'s
    /// residual at the halvings' floor (attempt 2's chain B, 2.0e-8).
    #[test]
    fn a_periodic_line_moves_with_each_double_of_q_a() {
        let sol = lawed(
            r#"{"name": "teeth", "body_a": "Wheel", "body_b": "Follower", "sense": ">=",
                "period": 0.5235987755982988,
                "profile": [[0, 0], [0.5185987755982988, 0.2], [0.5235987755982988, 0]]}"#,
        );
        let l = &sol.model.laws[0];
        let q0 = -0.00473;
        let g = l.at(q0, 0.0).at.piece;
        assert_eq!(g, -1, "the face, a period back");
        let first = l.line(g, q0);
        let slope = first.fp;
        assert!((slope + 40.0).abs() < 1e-9, "the face's slope {slope}");
        let mut q = q0;
        let mut worst = 0.0f64;
        for _ in 0..256 {
            q = f64::from_bits(q.to_bits() - 1); // toward 0 for a negative q: one double up
            let at = l.line(g, q);
            let want = first.f + slope * (q - q0);
            worst = worst.max((at.f - want).abs() / crate::linalg::ulp(want));
        }
        println!("the face's line over 256 doubles of q_a: worst {worst} ulps of f");
        assert!(worst <= 2.0, "{worst} ulps of f off the line");
    }

    /// A table's knots ([`Law::knot`], rung Z.4 for Z.3's verify, note 6):
    /// without a period, knots 0 to n are its rows (knot n its last row,
    /// which `law_passed` had read as knot 0) and past them none; under a
    /// period, knot g is row g mod n, a period on for each wrap.
    #[test]
    fn a_tables_knots_are_its_rows_and_none_past_its_ends() {
        let open = lawed(
            r#"{"name": "rise", "body_a": "Wheel", "body_b": "Follower", "sense": ">=",
                "profile": [[0, 0], [0.4, 0.1], [0.5, 0.3]]}"#,
        );
        let l = &open.model.laws[0];
        assert_eq!(l.knot(2), Some((2, 0.5)), "the last row");
        assert_eq!(l.knot(0), Some((0, 0.0)));
        assert_eq!((l.knot(-1), l.knot(3)), (None, None));
        let closed = lawed(
            r#"{"name": "teeth", "body_a": "Wheel", "body_b": "Follower", "sense": ">=",
                "period": 0.5, "profile": [[0, 0], [0.25, 0.1], [0.5, 0]]}"#,
        );
        let l = &closed.model.laws[0];
        assert_eq!(l.knot(2), Some((0, 0.5)), "the seam, a period on");
        assert_eq!(l.knot(-1), Some((1, -0.25)));
        assert_eq!(l.knot(5), Some((1, 1.25)));
    }
}

/// Rung AA.3's tests of the joints' reactions (1.17.0; [`mod@reaction`]):
/// the projection identity after every accepted step, and the lay's
/// statics against the scene's own numbers.
#[cfg(test)]
mod reaction_tests {
    use involve_geom::num::{V3, add, cross, dot, matvec, norm, scale, sub};
    use involve_geom::pose::quat_mat;

    use super::Solver;
    use crate::model::Model;

    /// The two-link arm of the chain tests (rung M.4b): `Upper` on the
    /// world, `Fore` on `Upper`, a pretensioned cord from `Anchor` to
    /// `Fore`'s tip.
    const TWO_LINK: &str = include_str!("../../../tests/fixtures/chain/two_link.json");

    /// The ladder's two-link chain held level by two cords (AA.0's 6.1).
    const CHAIN_REACTIONS: &str = include_str!("../../../tests/cases/chain_reactions/scene.json");

    fn solver(text: &str) -> Solver {
        let sc = involve_scene::Scene::parse(text, None).unwrap();
        Solver::new(Model::new(&sc, None).unwrap()).unwrap()
    }

    /// The two-link arm with a given angle at the shoulder (an `angle`
    /// drive: the drive's force is the coordinate's) and a drag at the
    /// elbow (a friction row on a chained joint), so that the identity is
    /// checked against a drive and a friction that are not zero.
    fn driven_two_link() -> String {
        let t = TWO_LINK.replacen(
            "\"scenario\": {",
            "\"drives\": [{\"body\": \"Upper\", \"type\": \"angle\", \"angle\": [[0, 0], [0.05, \
             0.2]]}],\n \"scenario\": {",
            1,
        );
        // version 19 (rung AN.6): the joints are a top-level section, before
        // the solver's settings
        let t = t.replacen(
            "\"solver\": {",
            "\"joints\": [{\"body\": \"Fore\", \"drag\": 0.002}],\n \"solver\": {",
            1,
        );
        assert!(t.contains("\"drag\"") && t.contains("\"angle\""), "{t}");
        t
    }

    /// The worst, over the coordinates in a chain, of the gap between the
    /// reaction's component along the joint's free direction (`S^T w`: the
    /// force along the column of its joint's point and the moment along its
    /// spin, at q1) and the coordinate's drive plus its friction rows'
    /// force, at the solver's committed state.
    ///
    /// The third number is the worst gap less the row's own residual
    /// (`inertial - Q` of a free coordinate; a given coordinate's drive is
    /// that difference, so its residual is in its drive), over the row's
    /// size `1 + |inertial| + |Q|`: the pass equals the row to rounding,
    /// not only to the tolerance the step accepted it at.
    fn projection_gap(sol: &Solver) -> (f64, f64, f64) {
        let md = &sol.model;
        let ev = &sol.last;
        let nq = md.nq();
        let kin = md.tree.kin(&ev.joints);
        let given: Vec<bool> = (0..nq)
            .map(|i| md.pres[i].is_some() && !md.released(i, sol.t))
            .collect();
        let (mut worst, mut size, mut exact) = (0.0_f64, 0.0_f64, 0.0_f64);
        for (i, &bi) in md.dofs.iter().enumerate() {
            if !md.tree.in_chain(bi) {
                continue;
            }
            let o = ev.joints.poses[bi].p;
            let along = dot(kin.col(bi, o), sol.reaction_force[bi])
                + dot(kin.spin(bi), sol.reaction_moment[bi]);
            let drive = sol.drive_force.as_ref().map_or(0.0, |d| d[i]);
            let friction: f64 = (0..md.fric.len())
                .map(|r| ev.jf[r * nq + i] * ev.ff[r])
                .sum();
            worst = worst.max((along - drive - friction).abs());
            size = size.max(drive.abs() + friction.abs());
            let r = if given[i] {
                0.0
            } else {
                ev.inertial[i] - ev.qtot[i]
            };
            let row = 1.0 + ev.inertial[i].abs() + ev.qtot[i].abs();
            exact = exact.max((along - drive - friction - r).abs() / row);
        }
        (worst, size, exact)
    }

    /// Rung AA.3's projection identity (AA.0's section 3.3): after every
    /// accepted step, on the two-link arm swinging under its cord, on the
    /// same arm with its shoulder given and a drag at its elbow, and on
    /// `chain_reactions` settling, each chained coordinate's reaction along
    /// its free direction is its drive plus its friction to `newton_tol`
    /// (Kane's row, which the step holds to it).  The pass resolves every
    /// other force the step has into a 3-D force at a point, so a sign or a
    /// point wrong in it shows here.
    #[test]
    fn a_chained_joints_reaction_along_its_free_direction_is_its_drive_and_friction() {
        for (name, text, t_end) in [
            ("two_link", TWO_LINK.to_string(), 0.05),
            ("two_link driven", driven_two_link(), 0.05),
            ("chain_reactions", CHAIN_REACTIONS.to_string(), 0.5),
        ] {
            let mut sol = solver(&text);
            let tol = sol.model.newton_tol;
            let (mut worst, mut size, mut exact, mut steps) = (0.0_f64, 0.0_f64, 0.0_f64, 0_usize);
            let mut check = |s: &Solver| {
                let (gap, sz, ex) = projection_gap(s);
                worst = worst.max(gap);
                size = size.max(sz);
                exact = exact.max(ex);
                steps += 1;
                None
            };
            sol.advance_until(t_end, &mut check).unwrap();
            println!(
                "{name}: {steps} steps, worst |S^T w - (drive + friction)| {worst:.3e} \
                 against newton_tol {tol:.1e}; largest drive + friction {size:.3e}; less the \
                 row's residual, {exact:.1e} of the row"
            );
            assert!(steps > 0);
            assert!(worst <= tol, "{name}: {worst} > {tol}");
            // rounding: 512 doubles of the row's size (the pass sums each force once, the row
            // through every column, so the two differ by rounding alone; measured 2.0e-16, about
            // one double)
            assert!(
                exact <= 512.0 * f64::EPSILON,
                "{name}: {exact:e} of the row"
            );
            if name == "two_link driven" {
                assert!(
                    size > 100.0 * tol,
                    "{name}: the drive and drag are not zero"
                );
            }
        }
    }

    /// Rung AA.3's lay: the reactions at frame 0 are the statics at the
    /// scene's pose (dp = dl = 0), on `tests/fixtures/chain/two_link.json` against
    /// the scene's own numbers: `Fore` carries its weight and the cord's
    /// pull at its tip, `f_F = -(m_F g + T u)` with u the unit vector from
    /// the tip to `Anchor` and T the cord's laid tension, its moment about
    /// its elbow `-((c_F - o_F) x m_F g + (x_tip - o_F) x T u)`; `Upper`
    /// carries its weight and `Fore`'s reaction, `f_U = -m_U g + f_F`,
    /// `n_U = -(c_U - o_U) x m_U g + n_F + (o_F - o_U) x f_F`, each body's
    /// points its `position` plus its `quaternion` turning its `com` and
    /// the cord's point.  `Frame` and `Anchor` carry no weight; `Anchor`
    /// carries the cord's pull, `-T (-u) = T u`, and the moment of it about
    /// its origin, which is the cord's point, zero.
    #[test]
    fn the_lays_reactions_are_the_statics_at_the_scenes_pose() {
        let sc = involve_scene::json::loads(TWO_LINK).unwrap();
        let num = |v: &involve_scene::json::Json| v.as_f64().unwrap();
        let body = |name: &str| {
            let Some(involve_scene::json::Json::Array(bs)) = sc.get("bodies") else {
                panic!()
            };
            bs.iter()
                .find(|b| b.get("name").and_then(|n| n.as_str()) == Some(name))
                .unwrap()
                .clone()
        };
        let v3 = |b: &involve_scene::json::Json, k: &str, d: V3| -> V3 {
            match b.get(k) {
                Some(involve_scene::json::Json::Array(a)) => [num(&a[0]), num(&a[1]), num(&a[2])],
                _ => d,
            }
        };
        let quat = |b: &involve_scene::json::Json| match b.get("quaternion") {
            Some(involve_scene::json::Json::Array(a)) => {
                quat_mat([num(&a[0]), num(&a[1]), num(&a[2]), num(&a[3])])
            }
            _ => quat_mat([0.0, 0.0, 0.0, 1.0]),
        };
        let (up, fore, anchor) = (body("Upper"), body("Fore"), body("Anchor"));
        let (o_u, o_f) = (
            v3(&up, "position", [0.0; 3]),
            v3(&fore, "position", [0.0; 3]),
        );
        let (m_u, m_f) = (num(up.get("mass").unwrap()), num(fore.get("mass").unwrap()));
        let c_u = add(o_u, matvec(&quat(&up), v3(&up, "com", [0.0; 3])));
        let c_f = add(o_f, matvec(&quat(&fore), v3(&fore, "com", [0.0; 3])));
        let tip = add(o_f, matvec(&quat(&fore), [0.0, 0.0, -0.25]));
        let x_anchor = v3(&anchor, "position", [0.0; 3]);
        let sol = solver(TWO_LINK);
        let g = sol.model.g;
        // the cord's laid tension, its pretension (the lay solves the rest length for it)
        let t = sol.last.segs[0].p[0];
        assert!((t - 1.0).abs() <= 1e-9, "laid at {t} N");
        let u = scale(1.0 / norm(sub(x_anchor, tip)), sub(x_anchor, tip));
        let pull = scale(t, u);
        let w_f = scale(m_f, g);
        let w_u = scale(m_u, g);
        let f_f = scale(-1.0, add(w_f, pull));
        let n_f = scale(
            -1.0,
            add(cross(sub(c_f, o_f), w_f), cross(sub(tip, o_f), pull)),
        );
        let f_u = add(scale(-1.0, w_u), f_f);
        let n_u = add(
            add(scale(-1.0, cross(sub(c_u, o_u), w_u)), n_f),
            cross(sub(o_f, o_u), f_f),
        );
        let idx = |n: &str| sol.model.bodies.iter().position(|b| b.name == n).unwrap();
        let close = |a: V3, b: V3, what: &str| {
            let d = norm(sub(a, b));
            println!("{what}: {a:?} against the statics' {b:?} ({d:.1e})");
            assert!(d <= 1e-12 * norm(b).max(1.0), "{what}: {a:?} against {b:?}");
        };
        close(sol.reaction_force[idx("Fore")], f_f, "Fore's force");
        close(sol.reaction_moment[idx("Fore")], n_f, "Fore's moment");
        close(sol.reaction_force[idx("Upper")], f_u, "Upper's force");
        close(sol.reaction_moment[idx("Upper")], n_u, "Upper's moment");
        close(sol.reaction_force[idx("Anchor")], pull, "Anchor's force");
        close(
            sol.reaction_moment[idx("Anchor")],
            [0.0; 3],
            "Anchor's moment",
        );
        close(sol.reaction_force[idx("Frame")], [0.0; 3], "Frame's force");
    }

    /// A model with neither a chain nor a pin computes no reaction (the
    /// owner's ruling 5 (a): every golden scene is one), and its meta's
    /// omissions are empty.
    #[test]
    fn a_scene_without_a_chain_or_a_pin_computes_no_reaction() {
        // version 19's writer (rung AN.6) puts `parent` last in its body
        let sc = TWO_LINK.replace(",\n   \"parent\": \"Upper\"", "");
        assert!(!sc.contains("\"parent\""));
        let mut sol = solver(&sc);
        assert!(!sol.model.reacting());
        sol.advance_until(0.001, &mut |_| None).unwrap();
        assert!(sol.reaction_force.is_empty() && sol.reaction_moment.is_empty());
        assert!(sol.reaction_omits().is_empty());
    }
}

/// Rung AA.4's tests of friction read from the joints' reactions (1.17.0;
/// the owner's ruling 2 (a), `Fric::reacts`): the chained pendulum's decay
/// with the lagged bound against the bound solved within the step, and
/// the decision rule that keeps the lag.
#[cfg(test)]
mod pin_friction_tests {
    use super::{PinNormalFrom, Solver};
    use crate::model::Model;

    /// The ladder's chained pendulum (AA.0-derive's section 6.2): `Bob` on a
    /// hinge whose parent is a fixed mount, its joint's `mu` on a pin of
    /// radius `pin_radius`, released at rest th0 from the bottom.
    const CHAIN_PENDULUM: &str = include_str!("../../../tests/cases/chain_pendulum/scene.json");

    /// The scene's step as written there, the text this test rewrites (its
    /// `solver` section as version 19's writer lays it out, rung AN.6).
    const STEP_TEXT: &str = "\"solver\": {\n  \"step\": 0.0005\n }";

    /// One run's record: the period drops, its halvings, rescues and steps.
    struct Swing {
        drops: Vec<f64>,
        halvings: usize,
        rescued: usize,
        steps: usize,
    }

    /// The swing's extremes from frames of its angle (the ladder's
    /// `PendulumDrag::turns`: each strict extreme refined by the parabola
    /// through it and its neighbours), th0 first.
    fn turns(th0: f64, phi: &[f64]) -> Vec<f64> {
        let mut t = vec![th0];
        t.extend(
            phi.windows(3)
                .filter(|w| (w[1] - w[0]) * (w[2] - w[1]) < 0.0)
                .map(|w| (w[1] - (w[2] - w[0]).powi(2) / (8.0 * (w[2] - 2.0 * w[1] + w[0]))).abs()),
        );
        t
    }

    /// The pendulum at the step `h` (its scene's other numbers as written),
    /// `mu` replaced by `mu`, the bound in the step when `in_step`; its
    /// frames at the scene's output rate.
    #[expect(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a frame's index and the run's frame count, small positive integers"
    )]
    fn swing(h: f64, mu: &str, in_step: bool) -> Swing {
        assert!(CHAIN_PENDULUM.contains(STEP_TEXT) && CHAIN_PENDULUM.contains("\"mu\": 0.1"));
        let text = CHAIN_PENDULUM
            .replacen(STEP_TEXT, &format!("\"solver\": {{\"step\": {h:e}}}"), 1)
            .replacen("\"mu\": 0.1", &format!("\"mu\": {mu}"), 1);
        let sc = involve_scene::Scene::parse(&text, None).unwrap();
        let rate = sc.scenario.output_rate;
        let duration = sc.scenario.duration;
        let mut sol = Solver::new(Model::new(&sc, None).unwrap()).unwrap();
        sol.pin_normal_from = if in_step {
            PinNormalFrom::InStep
        } else {
            PinNormalFrom::LastStep
        };
        let bob = sol
            .model
            .bodies
            .iter()
            .position(|b| b.name == "Bob")
            .unwrap();
        let dof = sol.model.bodies[bob].dof().unwrap();
        // th0 from the com as laid, [c sin th0, 0, -c cos th0]
        let com = sol.model.bodies[bob].com;
        let th0 = com[0].atan2(-com[2]);
        let frames = (duration * rate).round() as usize;
        let mut q = vec![sol.q[dof]];
        for k in 1..=frames {
            sol.advance_until(k as f64 / rate, &mut |_| None).unwrap();
            q.push(sol.q[dof]);
        }
        let s = q[1].signum();
        let phi: Vec<f64> = q.iter().map(|x| th0 - s * x).collect();
        let t = turns(th0, &phi);
        assert!(t.len() >= 5, "four turns in the run: {t:?}");
        Swing {
            drops: (0..3).map(|i| t[i] - t[i + 2]).collect(),
            halvings: sol.counters.halvings,
            rescued: sol.counters.rescued,
            steps: sol.counters.steps,
        }
    }

    /// Rung AA.4's decision rule on the lag (the owner's ruling 2 (a); the
    /// rung's notes): the chained pendulum's period drops at h, h / 2 and
    /// h / 4 with the lagged bound and with the bound solved within the
    /// step, D = 4 mu `r_p` / c their closed form.  The lag is kept while
    /// it adds no halving and no rescue to the same swing without its
    /// friction (mu 0) and moves no drop by more than a thousandth of the
    /// method's own error there (AA.0's probe: 1.1e-9 rad against 7.4e-4 at
    /// h, 1.5e-6 of it), so a lag that grows past first order fails here.
    /// The order itself (the ratios within `ORDER_BAND` of 2) is the
    /// ladder's `chain_pendulum`; the table is printed for the record.
    #[test]
    fn the_lagged_pin_bound_keeps_the_pendulums_decay_and_its_steps() {
        let d = 4.0 * 0.1 * 0.00125 / 0.1;
        let h0 = 5e-4;
        let mut errs: [Vec<Vec<f64>>; 2] = [Vec::new(), Vec::new()];
        for div in [1.0, 2.0, 4.0] {
            let h = h0 / div;
            let lag = swing(h, "0.1", false);
            let inner = swing(h, "0.1", true);
            let free = swing(h, "0", false);
            for (i, (a, b)) in lag.drops.iter().zip(&inner.drops).enumerate() {
                println!(
                    "h/{div}: drop {i}: lagged {a:.9e} (error {:.4e}), in-step {b:.9e} (error \
                     {:.4e}), lagged - in-step {:.3e}",
                    a - d,
                    b - d,
                    a - b
                );
                assert!(
                    (a - b).abs() <= 1e-3 * (b - d).abs(),
                    "h/{div}: drop {i}: the lag moves it {:e} against the method's {:e}",
                    a - b,
                    b - d
                );
            }
            println!(
                "h/{div}: steps {} {} {}, halvings lagged {} in-step {} mu 0 {}, rescued {} {} {}",
                lag.steps,
                inner.steps,
                free.steps,
                lag.halvings,
                inner.halvings,
                free.halvings,
                lag.rescued,
                inner.rescued,
                free.rescued
            );
            assert!(
                lag.halvings <= free.halvings && lag.rescued <= free.rescued,
                "h/{div}: the lag adds halvings or rescues"
            );
            errs[0].push(lag.drops.iter().map(|x| x - d).collect());
            errs[1].push(inner.drops.iter().map(|x| x - d).collect());
        }
        for (name, e) in ["lagged", "in-step"].iter().zip(&errs) {
            for (i, ((a, b), c)) in e[0].iter().zip(&e[1]).zip(&e[2]).enumerate() {
                println!(
                    "{name}: drop {i}: error ratios h/(h/2) {:.4}, (h/2)/(h/4) {:.4}",
                    a / b,
                    b / c
                );
            }
        }
    }
}

/// Rung AA.4's refusals of a joint's friction the reaction cannot give
/// (1.17.0; `Solver::refuse_unread_normals`): each by name, at the lay.
#[cfg(test)]
mod pin_friction_refusals {
    use super::Solver;
    use crate::Error;
    use crate::model::Model;
    use involve_geom::consts::PIN_LAG_GAIN;

    const CHAIN_PENDULUM: &str = include_str!("../../../tests/cases/chain_pendulum/scene.json");
    const PIN_FRICTION: &str = include_str!("../../../tests/cases/pin_friction/scene.json");
    const COUPLING_ARM: &str = include_str!("../../../tests/cases/coupling_arm/scene.json");

    fn solver(text: &str) -> Result<Solver, Error> {
        let sc = involve_scene::Scene::parse(text, None).unwrap();
        Solver::new(Model::new(&sc, None)?)
    }

    fn refusal(text: &str) -> String {
        match solver(text) {
            Err(Error::Scene(m)) => m,
            Err(e) => panic!("refused, not by the scene: {e}"),
            Ok(_) => panic!("not refused"),
        }
    }

    /// A scene's text on one line as `json.dumps` writes it: rung AN.6
    /// rewrote the ladder's scenes as version 19 an item a line, and the
    /// edits below are written against the one-line form.
    fn one_line(text: &str) -> String {
        use involve_scene::json::{DumpOptions, dumps, loads};
        dumps(&loads(text).unwrap(), &DumpOptions::compact())
    }

    /// The lag's gain on the ladder's two pins, against the scenes' own
    /// numbers: the chained pendulum's mu `r_p` m c / (`I_c` + m c^2)
    /// (1.25e-3, AA.0's mu `r_p` / c for a point mass) and `pin_friction`'s
    /// arm the same with its inertia about its axis (y), 9.0e-3 (AA.0's
    /// verify, minor note 2: not 1.2e-2, which read the xx entry).
    #[test]
    fn the_lags_gain_is_the_carried_bodies_mu_r_p_m_c_over_i() {
        for (name, text, mu, rp, m, c, i_c) in [
            (
                "chain_pendulum",
                CHAIN_PENDULUM,
                0.1,
                0.00125,
                0.1,
                0.1,
                1e-6,
            ),
            (
                "pin_friction",
                PIN_FRICTION,
                0.3,
                0.004,
                0.2,
                0.1,
                6.666666666666667e-4,
            ),
        ] {
            let sol = solver(text).unwrap();
            let [fr] = sol.model.fric.as_slice() else {
                panic!("{name}: one friction row");
            };
            let g = sol.model.pin_lag_gain(fr, &sol.last.joints);
            let want = mu * rp * m * c / (i_c + m * c * c);
            println!("{name}: the lag's gain {g:.6e}, mu r_p m c / I {want:.6e}");
            assert!(
                (g - want).abs() <= 1e-12 * want,
                "{name}: {g} against {want}"
            );
            assert!(g < PIN_LAG_GAIN / 40.0, "{name}: {g}");
        }
    }

    /// A gain at or past `PIN_LAG_GAIN` is refused by name: the chained
    /// pendulum's pin grown to mu 0.9 at 60 mm, gain 0.9 * 0.06 * 0.1 *
    /// 0.1 / (1e-6 + 1e-3) = 0.54; and a mu read from the reaction on a
    /// model whose reactions leave a coupling's mesh out (`coupling_arm`,
    /// its pinion given a pin's friction) names the coupling.
    #[test]
    fn a_pins_friction_the_reaction_cannot_give_is_refused_by_name() {
        let chain_pendulum = one_line(CHAIN_PENDULUM);
        let big = chain_pendulum.replacen(
            r#""mu": 0.1, "pin_radius": 0.00125"#,
            r#""mu": 0.9, "pin_radius": 0.06"#,
            1,
        );
        assert_ne!(big, chain_pendulum);
        let msg = refusal(&big);
        assert!(
            msg.starts_with("tendons.joints[0](Bob).mu: expected a pin's friction whose lag feeds")
                && msg.contains(&format!("under {PIN_LAG_GAIN}"))
                && msg.contains("found 5.39")
                && msg.contains("; adjust: give its bodies their inertia about the axis"),
            "{msg}"
        );
        // just under it the same pendulum runs: mu 0.8 at 60 mm, 0.48
        let under = chain_pendulum.replacen(
            r#""mu": 0.1, "pin_radius": 0.00125"#,
            r#""mu": 0.8, "pin_radius": 0.06"#,
            1,
        );
        assert_ne!(under, chain_pendulum);
        solver(&under).unwrap();
        // version 19 (rung AN.6): the joints are a top-level section
        let coupling_arm = one_line(COUPLING_ARM);
        let coupled = coupling_arm.replacen(
            r#""solver": {"step": 0.0005}"#,
            r#""joints": [{"body": "Pinion", "mu": 0.2, "pin_radius": 0.002}],
  "solver": {"step": 0.0005}"#,
            1,
        );
        assert_ne!(coupled, coupling_arm);
        let msg = refusal(&coupled);
        assert!(
            msg.starts_with("tendons.joints[0](Pinion).mu: expected a mu that reads its joint's")
                && msg.contains("found coupling:mesh acting between bodies not through a joint"),
            "{msg}"
        );
        // without the pin's mu the arm runs as before
        solver(COUPLING_ARM).unwrap();
    }

    /// GitHub #16's minimal scene (triage 0020, its meshes dropped: they
    /// decide nothing here): a world slide `Carriage` with mu that carries a
    /// hinge `Arm`, so it reads its reaction, beside a coupling between two
    /// gears on the world that neither touches.
    const TRIAGE_0020: &str = include_str!("../tests/reactions/triage-0020-minimal.json");
    /// The same with the arm a chained slide on the carriage and the mu on
    /// the arm (scene 55's shape).
    const TRIAGE_0020_CHAINED: &str =
        include_str!("../tests/reactions/triage-0020-minimal-chained-slide.json");

    /// Rung AJ.3 (GitHub #16): a reaction-read mu is refused only where an
    /// element the reactions leave out has bodies both in the subtree its
    /// joint carries and outside it.  #16's two minimal scenes, whose
    /// coupling joins two gears outside the subtree, are taken (each
    /// element named with its bodies, the gears); a law added from a gear
    /// to the carriage (the carriage in the subtree, the gear not) is
    /// refused with the words of 1.17.0, naming the joint and the law, not
    /// the coupling beside it;
    /// with both gears hung on the carriage (both in the subtree, an equal
    /// and opposite pair on it) it is taken.
    #[test]
    fn a_reaction_read_mu_is_refused_only_across_its_joints_subtree() {
        let name = |sol: &Solver, i: usize| sol.model.bodies[i].name.clone();
        for (case, text) in [("minimal", TRIAGE_0020), ("chained", TRIAGE_0020_CHAINED)] {
            let sol = solver(text).unwrap_or_else(|e| panic!("{case}: refused: {e}"));
            assert!(
                sol.model.fric.iter().any(|f| f.reacts),
                "{case}: a mu reads its reaction"
            );
            let omits = sol.reaction_omits();
            let [o] = omits.as_slice() else {
                panic!("{case}: one omitted element: {omits:?}");
            };
            let bodies: Vec<String> = o.bodies.iter().map(|&b| name(&sol, b)).collect();
            println!("{case}: taken; omits {} between {bodies:?}", o.name);
            assert_eq!(o.name, "coupling:mesh", "{case}");
            assert_eq!(bodies, ["GearA", "GearB"], "{case}");
        }
        let triage = one_line(TRIAGE_0020);
        let gears = r#""body_a": "GearA", "body_b": "GearB","#;
        assert!(triage.contains(gears));
        // a law from gear A to the carriage beside the coupling: the carriage in the subtree,
        // the gear not (open over the run: the carriage held at most 1 m along its axis)
        let couplings = r#""couplings": ["#;
        assert!(triage.contains(couplings));
        let across = triage.replacen(
            couplings,
            r#""laws": [{"name": "lock", "body_a": "GearA", "body_b": "Carriage", "sense": "<=",
              "profile": [[0, 1], [1, 1]]}],
  "couplings": ["#,
            1,
        );
        let msg = refusal(&across);
        println!("across: {msg}");
        assert_eq!(
            msg,
            "tendons.joints[0](Carriage).mu: expected a mu that reads its joint's reaction (a \
             joint in a chain, or a hinge at a pin radius) on a model whose reactions hold every \
             force across a joint; found law:lock acting between bodies not through a joint, \
             whose part across the joint the reaction leaves out (joint friction on \
             Carriage: its normal force would be short of it); adjust: remove `mu` (a `drag` is \
             not read from the reaction), or move law:lock so that it acts on bodies all on one \
             side of Carriage's joint"
        );
        // both gears hung on the carriage: the coupling inside the subtree it carries
        let mut within = triage;
        for g in ["GearA", "GearB"] {
            let at = format!("\"name\": \"{g}\",");
            assert!(within.contains(&at));
            within = within.replacen(&at, &format!("{at} \"parent\": \"Carriage\","), 1);
        }
        let sol = solver(&within).unwrap_or_else(|e| panic!("within: refused: {e}"));
        let bodies: Vec<String> = sol.reaction_omits()[0]
            .bodies
            .iter()
            .map(|&b| name(&sol, b))
            .collect();
        println!("within: taken; coupling:mesh between {bodies:?}");
        assert_eq!(bodies, ["GearA", "GearB"]);
    }
}

/// Rung AB.4 (1.18.0): the step of a closed cord (a belt), on the ladder's
/// belt scenes: its system's blocks against their central difference, its
/// gauge's conditioning where no node has friction, and the torque a
/// held wrap on a hinge gives its joint.
#[cfg(test)]
mod belt_tests {
    use super::{Ctx, NODE_DRAG, Solver};
    use crate::model::Model;

    const BELT_RATIO: &str = include_str!("../../../tests/cases/belt_ratio/scene.json");
    const BELT_SLIP: &str = include_str!("../../../tests/cases/belt_slip/scene.json");

    /// A scene's text on one line as `json.dumps` writes it: rung AN.6
    /// rewrote the ladder's scenes as version 19 an item a line, and the
    /// edits below are written against the one-line form.
    fn one_line(text: &str) -> String {
        use involve_scene::json::{DumpOptions, dumps, loads};
        dumps(&loads(text).unwrap(), &DumpOptions::compact())
    }

    /// The ladder's two-pulley belt (`belt_ratio`) with a third pulley, a
    /// hinged idler under the line of centres (radius 0.01 m at (0.04, 0,
    /// -0.03)), the friction table's mu `mu`, and `teeth` on the large
    /// pulley's wrap if asked: three nodes and three segments, node 0's
    /// segment before it the last, so every cyclic index is read.
    fn three_pulleys(mu: &str, teeth: bool) -> Solver {
        let large = r#"{"type": "wrap", "body": "Large", "point": [0, 0, 0], "axis": [0, 1, 0], "radius": 0.025}"#;
        let belt_ratio = one_line(BELT_RATIO);
        assert!(
            belt_ratio.contains(large),
            "the ladder's belt names its large wrap"
        );
        for held in [r#"["belt", "rubber", 0.3]"#, r#"{"name": "Large","#] {
            assert!(belt_ratio.contains(held), "the ladder's belt holds {held}");
        }
        let toothed = if teeth {
            large.replace("0.025}", r#"0.025, "teeth": true}"#)
        } else {
            large.to_string()
        };
        let text = belt_ratio
            .replacen(r#"["belt", "rubber", 0.3]"#, &format!(r#"["belt", "rubber", {mu}]"#), 1)
            .replacen(
                large,
                &format!(
                    r#"{toothed},
     {{"type": "wrap", "body": "Idler", "point": [0, 0, 0], "axis": [0, 1, 0], "radius": 0.01}}"#
                ),
                1,
            )
            .replacen(
                r#"{"name": "Large","#,
                r#"{"name": "Idler", "kind": "hinge", "position": [0.04, 0, -0.03], "axis": [0, 1, 0], "mass": 0.01, "material": "rubber",
   "inertia": [[1e-6, 0, 0], [0, 2e-6, 0], [0, 0, 1e-6]]},
  {"name": "Large","#,
                1,
            );
        let sc = involve_scene::Scene::parse(&text, None).unwrap_or_else(|e| panic!("{e}"));
        sc.validate().unwrap_or_else(|e| panic!("{e}"));
        Solver::new(Model::new(&sc, None).unwrap_or_else(|e| panic!("{e}")))
            .unwrap_or_else(|e| panic!("{e}"))
    }

    /// Every coordinate free (no prescribed one, no stop, no chain), a step
    /// of the model's h from the solver's state.
    fn ctx(sol: &Solver) -> Ctx {
        let nq = sol.model.nq();
        Ctx {
            free: (0..nq).collect(),
            presi: Vec::new(),
            qp: Vec::new(),
            vp: vec![0.0; nq],
            h: sol.model.h,
            t1: sol.t + sol.model.h,
            gref: Vec::new(),
            mom0: Vec::new(),
        }
    }

    /// The pass line's central difference: every block of the closed cord's
    /// system (the momentum rows and the node rows, each against the
    /// coordinates' rates and the nodes' material coordinates) at `x`
    /// against the central difference of its rows, relative to each row's
    /// scale (the coupling's and the law's tests' measure); the worst.
    fn central(sol: &mut Solver, x: &[f64], ctx: &Ctx, what: &str) -> f64 {
        let (r0, jm, _) = sol.system(x, ctx).unwrap();
        let n = x.len();
        let mut worst = 0.0_f64;
        for col in 0..n {
            let dx = 1e-7 * x[col].abs().max(1e-3);
            let (mut xp, mut xm) = (x.to_vec(), x.to_vec());
            xp[col] += dx;
            xm[col] -= dx;
            let (rp, _, _) = sol.system(&xp, ctx).unwrap();
            let (rm, _, _) = sol.system(&xm, ctx).unwrap();
            for row in 0..n {
                let fd = (rp[row] - rm[row]) / (2.0 * dx);
                let an = jm[row * n + col];
                let scale = (0..n)
                    .map(|cc| jm[row * n + cc].abs())
                    .fold(r0[row].abs(), f64::max);
                let e = (fd - an).abs() / scale;
                worst = worst.max(e);
                assert!(
                    e < 1e-6,
                    "{what}: row {row}, column {col}: the Jacobian {an}, the central difference {fd}"
                );
            }
        }
        println!("{what}: worst {worst:e} of each row's scale against the central difference");
        worst
    }

    /// The pass line's central-difference check of the closed cord's
    /// Jacobian blocks: the cyclic dP/ds (segment n - 1's rest length
    /// `s_0 + L - s_(n-1)`), the toothed row and the node drag.  The
    /// three-pulley belt at a step's start, its rates and material
    /// coordinates moved off the state so every node slides (mu 0.05, low,
    /// so the bound is near):
    ///
    /// - every column against the central difference, within 1e-6 of each
    ///   row's scale;
    /// - along the gauge (every material coordinate moved together: the belt
    ///   run round its pulleys, which no rest length and so no tension
    ///   sees), the derivative each row has is the one the closed indexing
    ///   leaves: none for a momentum row, the drag `NODE_DRAG / h` for a
    ///   sliding node (either sense), `1 / gam` for a held one;
    ///   the Jacobian's row sum over the coordinates' columns against the
    ///   central difference along that direction, within 1e-6 of the drag
    ///   (the drag is 1e-7 of a row's scale, under the first check's
    ///   resolution: this is the check that sees it);
    /// - the toothed variant: the large pulley's row is the held row
    ///   `ds / gam` whatever the tensions, its Jacobian `1 / gam` on its own
    ///   coordinate and nothing else, its ds 0 (at a held node's root the
    ///   row's gam has no derivative the difference sees).
    #[test]
    #[expect(
        clippy::many_single_char_names,
        reason = "the symbols of the rows it checks (the cord, the unknowns, the step along the gauge)"
    )]
    #[expect(
        clippy::float_cmp,
        reason = "the toothed row's Jacobian is written as 1 / gam and zeros, to the bit"
    )]
    fn a_closed_cords_jacobian_blocks_are_their_rows_central_difference() {
        for teeth in [false, true] {
            let mut sol = three_pulleys("0.05", teeth);
            sol.advance(0.002).unwrap();
            let ctx = ctx(&sol);
            let (nq, ns) = (sol.model.nq(), sol.model.ns);
            assert_eq!((nq, ns), (3, 3), "three hinges, three nodes");
            let c = &sol.model.cables[0];
            assert!(c.closed);
            assert_eq!(c.teeth, [false, teeth, false]);
            let mut x: Vec<f64> = sol.v.iter().map(|v| v + 0.3).collect();
            // each node moved off its place past its stick band (gam |e P_b - P_a|, about 6e-5 m
            // here), so it slides: a held row's Jacobian leaves out ds d(1 / gam)/ds, exact at
            // its root alone, as on an open cord; the large one's not when toothed (its root)
            let off = [3e-4, if teeth { 0.0 } else { -2e-4 }, 5e-4];
            x.extend(sol.s.iter().zip(off).map(|(s, d)| s + d));
            let what = if teeth { "toothed" } else { "smooth" };
            central(&mut sol, &x, &ctx, what);
            let (r0, jm, ev) = sol.system(&x, &ctx).unwrap();
            let n = x.len();
            let cd = NODE_DRAG / ctx.h;
            let sg = &ev.segs[0];
            let c = sol.model.cables[0].clone();
            let s0 = sol.s.clone();
            let mut sliding = 0;
            // the gauge's direction: every material coordinate by d.  Each row is linear in it
            // (no tension moves, a sliding row's drag and a held row's ds / gam do), so d is as
            // large as keeps every node in its branch (each offset at least 2e-4 m, the stick band
            // 6e-5 m): the difference's roundoff, a rest length's rounding moving a tension by
            // EA (1 + beta / h) ulp(s) / L0 (about 3.4e-11 N here) over 2 d, is then 1.7e-7 N/m,
            // under a thousandth of the drag, against 1.7e-4 N/m at d = 1e-7 (tried first)
            let d = 1e-4;
            let (mut xp, mut xm) = (x.clone(), x.clone());
            for i in 0..ns {
                xp[nq + i] += d;
                xm[nq + i] -= d;
            }
            let (rp, _, _) = sol.system(&xp, &ctx).unwrap();
            let (rm, _, _) = sol.system(&xm, &ctx).unwrap();
            for row in 0..n {
                let sum: f64 = (nq..n).map(|col| jm[row * n + col]).sum();
                let fd = (rp[row] - rm[row]) / (2.0 * d);
                if row < nq {
                    let scale = (0..n).map(|cc| jm[row * n + cc].abs()).fold(0.0, f64::max);
                    assert!(
                        sum.abs() < 1e-9 * scale && fd.abs() < 1e-6 * scale,
                        "{what}: momentum row {row} moves along the gauge: {sum}, {fd}"
                    );
                    continue;
                }
                let (k, sa, sb, t) = c.inner_nodes().nth(row - nq).unwrap();
                let i = c.sidx[t];
                let ds = x[nq + i] - s0[i];
                let gam = sg.l0[sa].min(sg.l0[sb]) / c.ea;
                let held = (r0[row] - ds / gam).abs() <= 1e-12 * (ds / gam).abs().max(1e-300);
                let want = if c.teeth[k] {
                    assert!(
                        held,
                        "{what}: the toothed node {k} holds: {} against {}",
                        r0[row],
                        ds / gam
                    );
                    for col in 0..n {
                        let w = if col == nq + i { 1.0 / gam } else { 0.0 };
                        assert!(
                            jm[row * n + col] == w,
                            "{what}: the toothed row's column {col}: {} against {w}",
                            jm[row * n + col]
                        );
                    }
                    1.0 / gam
                } else {
                    assert!(!held, "{what}: node {k} slides at x");
                    sliding += 1;
                    // either sense: sliding on (ds > 0) the row is -(P_a - e P_b - cd ds), back
                    // (ds < 0) it is P_b - e P_a + cd ds; each moves by +cd ds along the gauge
                    cd
                };
                println!(
                    "{what}: node {k} (segments {sa}, {sb}): along the gauge {sum:e}, the difference \
                     {fd:e}, the {} {want:e}",
                    if c.teeth[k] {
                        "held row's 1 / gam"
                    } else {
                        "drag"
                    }
                );
                assert!(
                    (sum - want).abs() < 1e-6 * cd && (fd - want).abs() < 1e-3 * cd,
                    "{what}: node {k}'s row along the gauge: the Jacobian {sum}, the difference \
                     {fd}, against {want}"
                );
            }
            assert_eq!(
                sliding,
                if teeth { 2 } else { 3 },
                "{what}: the sliding nodes"
            );
        }
    }

    /// The ladder's `belt_ratio` with every `edit` applied (to its text on
    /// one line), its solver at the lay.
    fn belt(text: &str, edits: &[(&str, &str)]) -> Solver {
        let mut t = one_line(text);
        for (from, to) in edits {
            assert!(t.contains(from), "the scene holds {from}");
            t = t.replacen(from, to, 1);
        }
        let sc = involve_scene::Scene::parse(&t, None).unwrap_or_else(|e| panic!("{e}"));
        sc.validate().unwrap_or_else(|e| panic!("{e}"));
        Solver::new(Model::new(&sc, None).unwrap_or_else(|e| panic!("{e}")))
            .unwrap_or_else(|e| panic!("{e}"))
    }

    /// The pass line's gauge (AB.0-derive's section 5; this rung's notes,
    /// decision 5): a belt every node of which is smooth (`belt_ratio` with
    /// mu 0 on both pulleys) has no node that holds, so its run round its
    /// pulleys is fixed by the node drag alone, `NODE_DRAG / h` against the
    /// segments' `EA / L0`.  The LU's pivot ratio, `min |U_kk| / max
    /// |U_kk|`, is measured on the system's Jacobian at every step's start
    /// over 0.1 s (half the case's: past 0.148 s its pulley's slip has run
    /// a segment out, [`a_belt_slipping_a_segments_length_runs_out_by_name`]),
    /// and the run's steps counted.  The decision
    /// rule, written before the run: keep the drag's gauge (no new row, no
    /// refusal) when the smallest ratio is at least 1e-12, a decade above
    /// `SINGULAR_PIVOT` (1e-13, where the step would take the least-norm
    /// direction), and the run takes no least-norm direction; otherwise
    /// refuse a closed cord every node of which is smooth.  The ratio is
    /// printed for the record.
    #[test]
    fn a_frictionless_belts_gauge_is_conditioned_by_the_node_drag() {
        let mut sol = belt(
            BELT_RATIO,
            &[(r#"["belt", "rubber", 0.3]"#, r#"["belt", "rubber", 0]"#)],
        );
        assert!(
            sol.model.cables[0].mu.iter().all(|&m| m == 0.0),
            "every node smooth"
        );
        let (h, n) = (sol.model.h, sol.model.nq() + sol.model.ns);
        // 0.1 s: the motor spins Small under the still belt, its marker running the belt's
        // segment down by R phi, which runs out at 0.148 s (the next test's)
        let steps = super::steps_to(0.0, 0.1, h).unwrap().0;
        let (mut worst, mut at) = (f64::INFINITY, 0.0);
        for i in 1..=steps {
            let ctx = ctx(&sol);
            let mut x = sol.v.clone();
            x.extend_from_slice(&sol.s);
            let (_, jm, _) = sol.system(&x, &ctx).unwrap();
            let ratio = crate::linalg::pivot_ratio(&jm, n);
            if ratio < worst {
                (worst, at) = (ratio, sol.t);
            }
            #[expect(clippy::cast_precision_loss, reason = "a step count far below 2^53")]
            let t1 = i as f64 * h;
            sol.advance(t1).unwrap();
        }
        let ln = sol.counters.least_norm;
        let drag_ratio = NODE_DRAG / h / (sol.model.cables[0].ea / sol.model.cables[0].s_lay[1]);
        println!(
            "a frictionless belt over {steps} steps of {h} s: the smallest pivot ratio {worst:e} \
             (at {at} s), {ln} least-norm directions, {} halvings; the drag against a segment's \
             EA / L0 {drag_ratio:e}; the node's slide at the end {:e} m",
            sol.counters.halvings,
            sol.s[0] - sol.s_lay[0]
        );
        assert!(
            worst >= 1e-12,
            "the pivot ratio {worst:e} under the rule's 1e-12"
        );
        assert_eq!(ln, 0, "no least-norm direction");
    }

    /// The pass line's hinge: a wrap on a hinged pulley that holds gives
    /// its joint `(T_out - T_in) R`, `T_out` the segment leaving it (node
    /// k's segment k), `T_in` the one coming in (`(k + n - 1) % n`), R its
    /// radius, about the wrap's axis (the hinge's, one sense): the belt
    /// pulls the rim forward on the side it leaves.  `belt_ratio` 50 ms in,
    /// the motor at its limit and the belt carrying the drive: each
    /// pulley's generalized cord force (`Eval::qc`) against the segments'
    /// tensions, within 1e-12 of the larger tension times R (the rows'
    /// own ±R is held to 1e-12 R by the geometry's test), both nodes held
    /// (each material coordinate at its lay to 1e-12 m) and the tension
    /// difference at least 1 N.
    #[test]
    fn a_held_wrap_on_a_hinge_gives_its_joint_the_tension_difference_times_r() {
        let mut sol = belt(BELT_RATIO, &[]);
        sol.advance(0.05).unwrap();
        let c = &sol.model.cables[0];
        let ev = &sol.last;
        let p = &ev.segs[0].p;
        for (k, sin, sout, t) in c.inner_nodes() {
            let i = c.sidx[t];
            let slid = sol.s[i] - sol.s_lay[i];
            assert!(slid.abs() < 1e-12, "node {k} held: slid {slid:e} m");
            let involve_geom::route::NodeGeom::Wrap { circle, .. } = &c.nodes[k].geom else {
                panic!("node {k} a wrap")
            };
            let dof = sol.model.bodies[c.nodes[k].body].frame.dof.unwrap();
            let want = (p[sout] - p[sin]) * circle.r;
            let got = ev.qc[dof];
            println!(
                "node {k}: T_out {} N, T_in {} N, R {} m: (T_out - T_in) R {want:e} N m, the \
                 joint's {got:e} N m",
                p[sout], p[sin], circle.r
            );
            assert!(
                (p[sout] - p[sin]).abs() > 1.0,
                "node {k}: the belt carries the drive"
            );
            assert!(
                (got - want).abs() <= 1e-12 * p[sout].max(p[sin]) * circle.r,
                "node {k}: the joint's {got} N m against (T_out - T_in) R = {want}"
            );
        }
    }

    /// Ruling 3 (a)'s tooth: `belt_slip`'s `slip` belt, whose motor ends at
    /// 1.02 of its capstan limit, slides on its small pulley as written;
    /// with `teeth: true` on that wrap its node holds all 0.6 s (its
    /// material coordinate at its lay to 1e-12 m), its tension ratio past
    /// the capstan's bound e^(mu th) at the end, and the run takes no
    /// least-norm direction.
    #[test]
    fn a_toothed_wrap_holds_past_its_capstan_limit() {
        let small = r#"{"type": "wrap", "body": "SmallSlip", "point": [0, 0, 0], "axis": [0, 1, 0], "radius": 0.01}"#;
        let toothed = small.replace("0.01}", r#"0.01, "teeth": true}"#);
        for teeth in [false, true] {
            let edits: &[(&str, &str)] = if teeth { &[(small, &toothed)] } else { &[] };
            let mut sol = belt(BELT_SLIP, edits);
            sol.advance(0.6).unwrap();
            let c = &sol.model.cables[1];
            assert_eq!(c.name, "slip");
            assert_eq!(c.teeth, [teeth, false]);
            let i = c.sidx[0];
            let slid = sol.s[i] - sol.s_lay[i];
            let p = &sol.last.segs[1].p;
            let e = super::capstan(c.mu[0], sol.last.geo[1].theta[0]);
            let ratio = p[0].max(p[1]) / p[0].min(p[1]);
            println!(
                "teeth {teeth}: the small pulley's node slid {slid:e} m; its spans' ratio {ratio} \
                 against e^(mu th) {e}; {} least-norm directions",
                sol.counters.least_norm
            );
            assert_eq!(sol.counters.least_norm, 0);
            if teeth {
                assert!(
                    slid.abs() < 1e-12,
                    "the toothed node holds: slid {slid:e} m"
                );
                assert!(
                    ratio > e,
                    "held past the capstan's bound: {ratio} against {e}"
                );
            } else {
                assert!(slid.abs() > 1e-6, "the smooth node slides: {slid:e} m");
            }
        }
    }

    /// What an open cord's slip can slide (rung AF.5, a measured limit;
    /// the owner's ruling Q3 (a) of 1.21.1: the closed belts are rezoned,
    /// an open cord's wraps are not): AF.0's open cord from the frame over
    /// a motor's wrap (r 0.02 m, mu 0.1) down to a 1 kg load on a slide,
    /// the motor at full duty slipping under the cord the load holds.  The
    /// wrap's marker turns with the pulley, so the segment ahead of it (to
    /// the load) gives up the surface's travel; the run stops by name
    /// (`RanOut` at that segment, at the wrap's node) once the pulley's
    /// surface travel under the cord reaches the segment's rest length at
    /// the lay, within a fiftieth of it (the cord's stretch and the onset's
    /// share), and the spans' tensions stay at the capstan's bound while it
    /// slips (the load holds the slack side at m g).
    #[test]
    fn an_open_cord_slipping_on_a_turning_wrap_runs_its_segment_out() {
        let text = r#"{"involve_scene": 16, "friction": [["belt", "steel", 0.1]],
 "bodies": [{"name": "Frame", "kind": "fixed", "material": "steel"},
  {"name": "Motor", "kind": "hinge", "position": [0, 0, 0], "axis": [0, 1, 0], "mass": 0.02, "material": "steel",
   "inertia": [[5e-06, 0, 0], [0, 5e-06, 0], [0, 0, 5e-06]]},
  {"name": "Load", "kind": "slide", "position": [0.02, 0, -0.3], "axis": [0, 0, 1], "mass": 1.0, "material": "steel"}],
 "drives": [{"body": "Motor", "type": "motor", "stall_torque": 0.2, "noload_speed": 20, "duty": [[0, 1], [2, 1]]}],
 "scenario": {"gravity": [0, 0, -9.81], "duration": 2, "output_rate": 1000},
 "solver": {"mode": "tendon"},
 "tendons": {"cables": [{"name": "cord", "EA": 2000, "diameter": 0.003, "material": "belt", "damping": 0.04, "slack": 0,
  "nodes": [{"type": "end", "body": "Frame", "point": [-0.02, 0, -0.3]},
   {"type": "wrap", "body": "Motor", "point": [0, 0, 0], "axis": [0, 1, 0], "radius": 0.02},
   {"type": "end", "body": "Load", "point": [0, 0, 0]}]}]}}"#;
        let sc = involve_scene::Scene::parse(text, None).unwrap_or_else(|e| panic!("{e}"));
        sc.validate().unwrap_or_else(|e| panic!("{e}"));
        let mut sol = Solver::new(Model::new(&sc, None).unwrap_or_else(|e| panic!("{e}")))
            .unwrap_or_else(|e| panic!("{e}"));
        let c = sol.model.cables[0].clone();
        let lay = involve_geom::route::rest_lengths(&c.s_lay);
        let (r, mu) = (0.02, 0.1);
        let mut ratio = Vec::new();
        let err = loop {
            match sol.advance(sol.t + 0.01) {
                Ok(()) => {
                    let p = &sol.last.segs[0].p;
                    ratio.push(p[0].max(p[1]) / p[0].min(p[1]));
                }
                Err(e) => break e,
            }
        };
        let crate::Error::RanOut(ro) = err else {
            panic!("the run stopped otherwise: {err}")
        };
        let turned = sol.q[0].abs() * r;
        let theta = sol.last.geo[0].theta[1];
        let bound = (mu * theta).exp();
        let late = &ratio[ratio.len() / 2..];
        let worst = late.iter().map(|x| (x - bound).abs()).fold(0.0, f64::max);
        println!(
            "ran out at {} s: segment {} at node {} ({}, {}); the surface's travel R q {turned} m \
             against the segment's rest at the lay {} m; the ratio within {worst:e} of e^(mu \
             theta) = {bound} over the run's second half",
            ro.t, ro.segment, ro.node, ro.node_type, ro.body, lay[1]
        );
        assert_eq!((ro.cable.as_str(), ro.segment, ro.node), ("cord", 1, 1));
        assert_eq!((ro.node_type, ro.body.as_str()), ("wrap", "Motor"));
        assert!(
            (turned - lay[1]).abs() <= lay[1] / 50.0,
            "{turned} against {}",
            lay[1]
        );
        assert!(worst <= 1e-6 * bound, "{worst:e}");
        // where the rest length goes (rung AM.15, report 0044's open cord): the other
        // segment, from the frame to the marker, takes what the segment ahead gave up, the
        // cord's rest length kept, so it softens with it (its stiffness EA / L0)
        let now = involve_geom::route::rest_lengths(&Solver::s_nodes(
            &c,
            &sol.last.geo[0],
            &sol.s,
            &sol.s_off,
        ));
        let (gave, took) = (lay[1] - now[1], now[0] - lay[0]);
        println!(
            "rest lengths at the lay {lay:?}, at the stop {now:?}: segment 1 gave {gave} m, \
             segment 0 took {took} m, its stiffness {} of its lay's",
            lay[0] / now[0]
        );
        assert!(gave > 0.9 * lay[1], "{gave}");
        assert!(
            (took - gave).abs() <= 1e-9 * lay[1],
            "{took} against {gave}"
        );
    }

    /// What a slipping pulley can slip (rung AF.5, 1.21.1's item 4; rung
    /// AB.4's measured bound until then): `belt_ratio` with no friction and
    /// its motor backwards, Small spinning at its torque limit over its
    /// inertia (`phi = alpha t^2 / 2`) under the belt, Large frictionless
    /// too and still.  Small's node's marker turns with the pulley, and
    /// through 1.21.0 the marker swept the belt's material from one segment
    /// to the other by `R phi`, so segment 1 (Large back to Small) ran out by
    /// name when `R phi` reached its rest length (`RanOut` at segment 1 and
    /// node 0, Small's `R phi` within a hundredth of the segment's rest at
    /// the lay).  Rezoned ([`Solver::rezone`]), the run goes to 0.2 s with
    /// Small turned past that.  Read after the last step's rezone (the
    /// frame is the solve's, its marker one step on):
    ///
    /// - each segment's rest length is where it was laid, within the node
    ///   rows' resolution over the run, `newton_tol gam` a step and node
    ///   (`gam` = L0 / EA, the row's own scale);
    /// - the belt's material moves alike at both nodes: Small's (its
    ///   marker held in its place on the arc) by what Large's does (a
    ///   pulley that stands);
    /// - Small's `slide`, the belt's slip over it (s less its lay), is the
    ///   material's move at its place plus the surface's travel along the
    ///   cord, `R phi` at the cord's strain (phi signed: the wrap turns
    ///   positively about the hinge's axis).
    #[test]
    #[expect(
        clippy::cast_precision_loss,
        reason = "a count of steps, far below 2^53"
    )]
    fn a_belt_slipping_keeps_its_segments_rest_lengths() {
        let mut sol = belt(
            BELT_RATIO,
            &[
                (r#"["belt", "rubber", 0.3]"#, r#"["belt", "rubber", 0]"#),
                (
                    r#""duty": [[0, 1], [0.2, 1]]"#,
                    r#""duty": [[0, -1], [0.2, -1]]"#,
                ),
            ],
        );
        let c = sol.model.cables[0].clone();
        let lay = involve_geom::route::rest_lengths(&c.s_lay);
        let r = 0.01;
        sol.advance(0.2).unwrap_or_else(|e| panic!("{e}"));
        let turned = sol.q[0].abs() * r;
        let eps = sol.last.segs[0].eps[0];
        sol.apply_rezone();
        let l0 = involve_geom::route::rest_lengths(&Solver::s_nodes(
            &c,
            &sol.last.geo[0],
            &sol.s,
            &sol.s_off,
        ));
        let steps = sol.counters.steps as f64;
        let gam = lay.iter().copied().fold(f64::INFINITY, f64::min) / c.ea;
        let bound = 2.0 * steps * sol.model.newton_tol * gam;
        let moved: Vec<f64> = l0.iter().zip(&lay).map(|(a, b)| a - b).collect();
        let (i0, i1) = (c.sidx[0], c.sidx[1]);
        let small = sol.s[i0] + sol.s_off[i0] - sol.s_lay[i0];
        let large = sol.s[i1] + sol.s_off[i1] - sol.s_lay[i1];
        let slide = sol.s[i0] - sol.s_lay[i0];
        let travel = sol.q[0] * r / (1.0 + eps);
        println!(
            "t = {} s, Small's R phi {turned} m (segment 1's rest at the lay {} m); rest moved \
             {moved:?} m within {bound:e}; the belt moved {small} m at Small, {large} m at Large; \
             Small's slide {slide} m against that plus R phi / (1 + eps), {} m",
            sol.t,
            lay[1],
            small + travel
        );
        assert!(
            turned > lay[1],
            "Small turned past the segment's rest length"
        );
        assert!(
            moved.iter().all(|m| m.abs() <= bound),
            "{moved:?} against {bound:e}"
        );
        assert!((small - large).abs() <= bound, "{small} against {large}");
        assert!(
            (slide - (small + travel)).abs() <= 1e-6 * turned,
            "{slide} against {}",
            small + travel
        );
    }
}

/// Rung AF.6 (1.21.1's item 5, issue 0009): a drag on a joint inside a pin
/// loop.  The case is `tests/cases/fourbar_drag`, a four-bar on a
/// velocity drive with a drag at its rocker's pivot.
#[cfg(test)]
mod loop_drag_tests {
    use super::Solver;
    use crate::model::Model;

    /// The case's scene: its crank on a velocity drive, its rocker's
    /// pivot dragged, its run 0.5 s (to just before the rocker's first
    /// reversal, near 0.506 s).
    const FOURBAR_DRAG: &str = include_str!("../../../tests/cases/fourbar_drag/scene.json");

    /// The case's drive, as its scene writes it (version 19's writer, rung
    /// AN.6, writes its default `stall_fraction` too).
    const DRIVE: &str = r#""drives": [
  {
   "body": "Crank",
   "type": "velocity",
   "velocity": 1.0,
   "stall_fraction": 0.05
  }
 ],"#;

    fn coord(m: &Model, name: &str) -> usize {
        m.bodies
            .iter()
            .find(|b| b.name == name)
            .and_then(crate::model::Body::dof)
            .unwrap()
    }

    /// GitHub #31's item 6 (rung AJ.13): a step whose Newton took the
    /// least-norm direction is a `loop_singular` on every loop, whatever row
    /// made the system singular.  The four-bar's lay is far from its dead
    /// point (sigma over the bound, so a plain step begins no spell), but a
    /// least-norm step there (a stuck friction row or a seated law that
    /// repeats what the loop holds, a redundant contact) begins one on each
    /// set, `least_norm` true and `sigma` the lay's own, over its bound.
    #[test]
    fn a_least_norm_step_is_a_loop_singular_on_every_loop_whatever_row_made_it() {
        let sc = involve_scene::Scene::parse(FOURBAR_DRAG, None).unwrap();
        let m = Model::new(&sc, None).unwrap();
        let mut watch = super::LoopWatch::new(&m);
        assert!(!watch.sets.is_empty());
        let joints = m.tree.at(&vec![0.0; m.nq()]);
        watch.step(&m, &joints, (1e-3, 1), false);
        assert!(watch.spells.is_empty(), "{:?}", watch.spells);
        watch.step(&m, &joints, (2e-3, 1), true);
        println!(
            "{:?}; bounds {:?}",
            watch.spells,
            watch.sets.iter().map(|s| s.bound).collect::<Vec<_>>()
        );
        assert_eq!(watch.spells.len(), watch.sets.len());
        for sp in &watch.spells {
            assert!(sp.least_norm);
            assert!(sp.sigma > watch.sets[sp.set].bound, "{sp:?}");
        }
    }

    /// GitHub #37 (rung AM.8, triage 0042): a least-norm hold whose steps go
    /// least-norm and plain by turns is one spell while each restart comes
    /// within an output frame's clock steps (`frame`) of the set's last
    /// singular step, and a new spell past it.  At the four-bar's lay
    /// (sigma over its bound), with `frame` 10 steps: on, off for 9 steps
    /// and on again is one spell; off for 10 and on again is a second.
    #[test]
    fn a_least_norm_hold_restarting_within_a_frame_is_one_spell() {
        const FRAME: usize = 10;
        let sc = involve_scene::Scene::parse(FOURBAR_DRAG, None).unwrap();
        let m = Model::new(&sc, None).unwrap();
        let mut watch = super::LoopWatch::new(&m);
        let joints = m.tree.at(&vec![0.0; m.nq()]);
        let sets = watch.sets.len();
        let mut k = 0u32;
        let mut tick = |w: &mut super::LoopWatch, on: bool| {
            k += 1;
            w.step(&m, &joints, (f64::from(k) * 1e-4, FRAME), on);
        };
        tick(&mut watch, true);
        assert_eq!(
            watch.spells.len(),
            sets,
            "the hold's first step begins a spell"
        );
        for _ in 0..FRAME - 1 {
            tick(&mut watch, false);
        }
        tick(&mut watch, true);
        assert_eq!(
            watch.spells.len(),
            sets,
            "a restart {FRAME} steps after its last singular step continues it"
        );
        for _ in 0..FRAME {
            tick(&mut watch, false);
        }
        tick(&mut watch, true);
        assert_eq!(
            watch.spells.len(),
            2 * sets,
            "a restart {} steps after its last singular step begins another",
            FRAME + 1
        );
    }

    /// The rule's two sides at the lay (`Solver::loop_determined`): with the
    /// crank given, the loop's two rows fix the coupler's and the rocker's
    /// rates, so a row on the rocker's rate is in their span; with no drive
    /// the four-bar has one free motion, which turns the rocker, so the row
    /// is not, and keeps its stick (an undriven linkage's pivot can hold).
    #[test]
    fn a_rate_a_loop_fixes_is_determined_and_a_free_loops_is_not() {
        assert!(FOURBAR_DRAG.contains(DRIVE));
        for (text, given, want) in [
            (FOURBAR_DRAG.to_string(), true, true),
            (FOURBAR_DRAG.replace(DRIVE, ""), false, false),
        ] {
            let sc = involve_scene::Scene::parse(&text, None).unwrap();
            let sol = Solver::new(Model::new(&sc, None).unwrap()).unwrap();
            let m = &sol.model;
            let nq = m.nq();
            let (crank, rocker) = (coord(m, "Crank"), coord(m, "Rocker"));
            let free: Vec<usize> = (0..nq).filter(|&i| !given || i != crank).collect();
            let (_, jp) = crate::loops::rows(&m.loops, &m.tree, &m.tree.at(&sol.q), nq);
            let mut jf = vec![0.0; nq];
            jf[rocker] = 1.0;
            let got = sol.loop_determined(&jf, &jp, &free);
            println!("crank given {given}: the rocker's rate fixed by the loop {got}");
            assert_eq!(got, want);
        }
    }

    /// The case run on past the rocker's first reversal (0.6 s against its
    /// 0.5): 1.21.0's stick row at the lay took the least-norm direction
    /// (`loop_singular`, sigma 0.305 against 0.0023) and could not hold the
    /// reversal (the step did not converge at 0.5054 s).  Held: no
    /// least-norm direction, no `loop_singular` spell, the run whole, and
    /// at every frame the rocker's friction is the slip against its rate,
    /// `-M_f sign(w)`, across the reversal, within `newton_tol`.
    #[test]
    fn a_drag_inside_a_driven_loop_slips_at_the_loops_rate_through_a_reversal() {
        let sc = involve_scene::Scene::parse(FOURBAR_DRAG, None).unwrap();
        let prep = crate::run::prepare(&sc, Some(0.6), None).unwrap();
        let m = &prep.solver().model;
        let rocker = coord(m, "Rocker");
        let row = m
            .fric
            .iter()
            .position(|f| m.bodies[f.body].name == "Rocker")
            .unwrap();
        let (drag, tol) = (m.fric[row].drag, m.newton_tol);
        let mut seen: Vec<(f64, f64)> = Vec::new();
        let r = prep.run(
            &mut |s: &Solver, _: bool| seen.push((s.v[rocker], s.ff[row])),
            &mut |_: &Solver| None,
        );
        assert!(r.error.is_none(), "{:?}", r.error);
        let c = r.solver.counters;
        println!(
            "{} steps, {} least-norm, {} spells, {} frames",
            c.steps,
            c.least_norm,
            r.solver.loop_watch.spells.len(),
            seen.len()
        );
        assert_eq!(c.least_norm, 0);
        assert!(r.solver.loop_watch.spells.is_empty());
        let mut flips = 0;
        for w in seen.windows(2) {
            if w[0].0 * w[1].0 < 0.0 {
                flips += 1;
            }
        }
        assert!(flips >= 1, "the run reaches the rocker's reversal");
        for &(w, f) in seen.iter().filter(|(w, _)| *w != 0.0) {
            assert!((f + drag * w.signum()).abs() <= tol, "{w} {f}");
        }
    }

    /// A free loop's pivot keeps its stick in a run (AF.6's verifier's
    /// note 7: `a_rate_a_loop_fixes_is_determined_and_a_free_loops_is_not`
    /// held the rule at the lay alone): the case's crank on a motor whose
    /// stall torque, `STALL`, the rocker's drag outweighs through the
    /// linkage, so the loop keeps one free motion (a motor decides no rate)
    /// and the rocker's row is the stick's.  Held at every frame: the
    /// rocker still (its rate and its angle's move from the lay within
    /// `newton_tol`), its friction carrying the motor's torque through the
    /// linkage (not 0, which a slip row at a rate of 0 would give) and
    /// within the drag, no least-norm direction and no `loop_singular`
    /// spell.
    #[test]
    fn a_drag_inside_an_undriven_loop_holds_it_against_a_weak_motor() {
        const STALL: f64 = 1e-3;
        let motor = format!(
            r#""drives": [
  {{
   "body": "Crank",
   "type": "motor",
   "stall_torque": {STALL},
   "noload_speed": 10,
   "duty": [[0, 1], [1, 1]]
  }}
 ],"#
        );
        assert!(FOURBAR_DRAG.contains(DRIVE));
        let sc = involve_scene::Scene::parse(&FOURBAR_DRAG.replace(DRIVE, &motor), None).unwrap();
        let prep = crate::run::prepare(&sc, Some(0.2), None).unwrap();
        let m = &prep.solver().model;
        let rocker = coord(m, "Rocker");
        let row = m
            .fric
            .iter()
            .position(|f| m.bodies[f.body].name == "Rocker")
            .unwrap();
        let (drag, tol) = (m.fric[row].drag, m.newton_tol);
        let q0 = prep.solver().q[rocker];
        let mut seen: Vec<(f64, f64, f64)> = Vec::new();
        let r = prep.run(
            &mut |s: &Solver, _: bool| seen.push((s.q[rocker], s.v[rocker], s.ff[row])),
            &mut |_: &Solver| None,
        );
        assert!(r.error.is_none(), "{:?}", r.error);
        let c = r.solver.counters;
        let (most_v, most_dq, least_f, most_f) = seen.iter().skip(1).fold(
            (0.0f64, 0.0f64, f64::INFINITY, 0.0f64),
            |(a, b, lo, hi), &(q, v, f)| {
                (
                    a.max(v.abs()),
                    b.max((q - q0).abs()),
                    lo.min(f.abs()),
                    hi.max(f.abs()),
                )
            },
        );
        println!(
            "{} steps, {} least-norm, {} spells, {} frames: the rocker's |w| at most {most_v:e}, \
             |q - q0| {most_dq:e}, |friction| {least_f:e} to {most_f:e} against the drag {drag}",
            c.steps,
            c.least_norm,
            r.solver.loop_watch.spells.len(),
            seen.len()
        );
        assert_eq!(c.least_norm, 0);
        assert!(r.solver.loop_watch.spells.is_empty());
        assert!(
            most_f < drag && least_f > 0.0,
            "the stick carries a load within the drag"
        );
        assert!(most_v <= tol && most_dq <= tol, "the rocker held");
    }
}
