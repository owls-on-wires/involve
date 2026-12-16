//! A run: the solver stepped to each output frame at the scene's rate,
//! the tendon arrays read at every frame (`run_tendon`'s loop), and
//! tendon.npz's meta (`tendon_meta` with the format version and the scene
//! path).  Writing the files is the `involve-output` crate's.
//!
//! The frames are at `f / output_rate` for f = 0 .. round(duration x
//! `output_rate`) (Python's `round`, half to even), each frame's time that
//! quotient computed from its index, and the solver advancing to each by
//! a count of steps that lands on it (rung S.1: `Solver::advance_until`;
//! before it the frame time was `f x (1 / output_rate)` and the solver's
//! clock a running sum of its steps).  A run that stops (no
//! convergence at the last halving) keeps the frames it has; the caller
//! writes them and reports the error, as `run_tendon` writes and then
//! re-raises.

use involve_scene::Scene;
use involve_scene::json::Json;

use crate::Error;
use crate::model::Model;
use crate::solver::{ENERGY_KEYS, Solver, TState};
use crate::traj::TrajFrame;

/// tendon.npz's format version (`TENDON_VERSION`).
pub const TENDON_VERSION: i64 = 1;

/// A run's result: the solver as it ended, its frames, and the error that
/// stopped it, if any.
pub struct Run {
    /// The solver.
    pub solver: Solver,
    /// The tendon arrays at every frame.
    pub frames: Vec<TState>,
    /// The twisted segments at every frame (rung J.4, 1.9.0;
    /// [`twist_frame`]), one a frame beside `frames`; empty for a run
    /// whose model has no twisted segment, so such a run holds and writes
    /// what it did before.
    pub twists: Vec<TwistFrame>,
    /// The runners at every frame (rung K.6, goal-v1.10.0's item 5;
    /// [`runner_frame`]), one a frame beside `frames`; empty for a run
    /// whose model has no runner, so such a run holds and writes what it
    /// did before.
    pub runners: Vec<RunnerFrame>,
    /// The couplings at every frame (rung U.5, goal-v1.12.0's item 4;
    /// [`CouplingFrame`]), one a frame beside `frames`; empty for a run
    /// whose model has no coupling, so such a run holds and writes what it
    /// did before.
    pub couplings: Vec<CouplingFrame>,
    /// The pins' and slots' reactions at every frame (rung W.3,
    /// goal-v1.13.0's item 5; [`pin_frame`]), one a frame beside `frames`;
    /// empty for a run whose model has no pin or slot, so such a run holds
    /// and writes what it did before.
    pub pins: Vec<Vec<f64>>,
    /// The pins' and slots' multipliers at every frame (rung W.4,
    /// goal-v1.13.0's item 5; [`reaction_frame`]), one a frame beside
    /// `frames`, empty as `pins` is: tendon.npz's `pin_reaction` and
    /// `slot_reaction`.
    pub reactions: Vec<Vec<f64>>,
    /// The screws at every frame (rung X.5, goal-v1.14.0's item 5;
    /// [`screw_frame`]), one a frame beside `frames`; empty for a run whose
    /// model has no screw, so such a run holds and writes what it did
    /// before.
    pub screws: Vec<ScrewFrame>,
    /// The joint springs at every frame (rung X.5; [`joint_spring_frame`]),
    /// one a frame beside `frames`; empty for a run whose model has no joint
    /// spring.
    pub joint_springs: Vec<JointSpringFrame>,
    /// The contacts at every frame (rung Y.3; [`contact_frame`]), one a
    /// frame beside `frames`; empty for a run whose model has no contact.
    pub contacts: Vec<ContactFrame>,
    /// The laws at every frame (rung Z.3; [`law_frame`]), one a frame
    /// beside `frames`; empty for a run whose model has no law.
    pub laws: Vec<LawFrame>,
    /// The joints' reactions at every frame (rung AA.3, 1.17.0;
    /// [`joint_reaction_frame`]), one a frame beside `frames`; empty for a
    /// run whose model does not [`Model::reacting`] (no chain, no pin: the
    /// owner's ruling 5 (a)), so such a run holds and writes what it did
    /// before.
    pub joint_reactions: Vec<JointReactionFrame>,
    /// The force laws at every frame (rung AD.4, 1.20.0; [`force_frame`]),
    /// one a frame beside `frames`; empty for a run whose model has no
    /// force law, so such a run holds and writes what it did before.
    pub forces: Vec<ForceFrame>,
    /// The steps whose couplings' loss [`LossBook`] booked at the step's
    /// end force over the whole step's move, the solver having halved or
    /// split the step into parts (rung U.5: summary.md says how many, only
    /// where there were any); 0 for a run with no lossy coupling.
    pub loss_split: usize,
    /// The trajectory's frames (`state()`), one an output frame.
    pub traj: Vec<TrajFrame>,
    /// The trajectory's meta as `run_tendon` builds it before the first
    /// step (`traj_meta()` with `output_rate` and `duration`), without the
    /// writer's version key.
    pub traj_meta: Vec<(String, Json)>,
    /// What stopped the run before its end, if anything.
    pub error: Option<Error>,
    /// Why the run was stopped from outside before its end (rung V.4: an
    /// interruption, a cap), if it was: the reason as the step hook gave
    /// it, and the solver's time when it stopped (after the step that was
    /// in progress; the frames end at the last output frame before it).
    pub stopped: Option<Stopped>,
}

/// One frame's twisted segments (rung J.4, 1.9.0): each one's twist angle
/// theta (rad: 2 pi n0 plus the first body's turn about the axis since the
/// lay, less the second's) and its helix's length P = sqrt(S^2 + (r
/// theta)^2) (m), in the model's cable order, a value a cable with a twist
/// (its segment 0), and since rung K.3 a value a segment of a sleeve (its
/// segments in route order, a runner's turn psi in theta).  tendon.npz's
/// `twist_angle` and `twist_length`, their columns named by the meta's
/// `twists` ([`tendon_meta`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TwistFrame {
    /// Each twisted segment's twist angle (rad).
    pub angle: Vec<f64>,
    /// Each twisted segment's helix length (m).
    pub length: Vec<f64>,
}

/// The twisted segments at the solver's last evaluation (the one its
/// `tstate` reads, so a frame's twist and its tension are one state): each
/// cable's `TwistEval`, which the route of a cable without one has not.
#[must_use]
pub fn twist_frame(sol: &Solver) -> TwistFrame {
    let mut out = TwistFrame::default();
    for (ci, g) in sol.last.geo.iter().enumerate() {
        if let Some(t) = &g.twist {
            out.angle.push(t.theta);
            out.length.push(t.len);
        }
        if let Some(Some(sev)) = sol.last.sleeves.get(ci) {
            out.angle.extend(sev.segs.iter().map(|sg| sg.phi));
            out.length.extend(sev.segs.iter().map(|sg| sg.p));
        }
    }
    out
}

/// One frame's runners (rung K.6, goal-v1.10.0's item 5), in the model's
/// runner order (`Model::runners`: cable by cable, each sleeve's in route
/// order): each one's place `z` along its guide's axis from the guide's
/// point (m, the solver's committed unknown), its friction force along the
/// axis (N: the force the surface puts on the runner, `-F_z` by the
/// massless runner's balance, so positive towards the axis's direction)
/// and its normal force (N: the pressure its two half-segments put on the
/// core, K.0 §4's `N_k`), at the solver's last evaluation (the one its
/// `tstate` reads, so a frame's runner and its tensions are one state).
/// tendon.npz's `runner_z`, `runner_friction` and `runner_normal`, their
/// columns named by the meta's `runners` ([`tendon_meta`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RunnerFrame {
    /// Each runner's place along its guide's axis (m).
    pub z: Vec<f64>,
    /// Each runner's friction force along the axis (N).
    pub friction: Vec<f64>,
    /// Each runner's normal force on the core (N).
    pub normal: Vec<f64>,
}

/// The runners at the solver's committed state and last evaluation (rung
/// K.6): `z` the runner block's, the forces the evaluation's `runner_f`
/// (`[F_z, F_t, N]` a runner).  The friction is `-F_z`, the massless
/// runner's balance, but at its track's end ([`runner_end`]), where the
/// end carries the rest (K.3's row: the slide stops there and the force
/// past the bound is the end's), it is that bound, `mu N` against the
/// pull, and only a pull within it is the friction's whole.
#[must_use]
pub fn runner_frame(sol: &Solver) -> RunnerFrame {
    let mut out = RunnerFrame::default();
    for (ri, rr) in sol.model.runners.iter().enumerate() {
        out.z.push(sol.rz[2 * ri]);
        let [fz, _, n] = sol.last.runner_f.get(ri).copied().unwrap_or([0.0; 3]);
        let bound = rr.mu * n;
        let f = if runner_end(sol, ri).is_some() && fz.abs() > bound {
            -bound.copysign(fz)
        } else {
            -fz
        };
        out.friction.push(f);
        out.normal.push(n);
    }
    out
}

/// How near a runner's track end its place is when the solver holds it
/// there (rung K.6, [`runner_end`]; m), runner node `node` of cable `c`.
/// The runner's row at an end reads `(dz - room) / gam`
/// (`Solver::runner_rows`, K.3: the slide capped at the room left), so a
/// step converged to `newton_tol` (N) leaves the runner within `newton_tol
/// gam` of the end, `gam = min(L0) / EA` of its two segments at the lay
/// (the row's own scale); and the room is `z1 - z0'` added back to `z0'`,
/// two roundings of at most half an ulp of the larger place each, so `2
/// eps max(|z0|, |z1|)` more.  A runner nearer than that is at the end; one
/// sliding towards it is farther until the step that reaches it.
#[must_use]
pub fn runner_end_tol(c: &crate::model::Cable, node: usize, newton_tol: f64) -> f64 {
    let lay = |j: usize| c.s_lay[j + 1] - c.s_lay[j];
    let gam = lay(node - 1).min(lay(node)) / c.ea;
    let track = c.sleeve.as_ref().map_or((0.0, 0.0), |sl| sl.track);
    newton_tol * gam + 2.0 * f64::EPSILON * track.0.abs().max(track.1.abs())
}

/// How much shorter than its rest length a sleeve's segment j must be to
/// be slack (rung K.6; m), at length `ell`, the scene's `newton_tol` (N):
/// what its rest length less its length carries without the fabric
/// bunching.  Two parts:
///
/// - the rounding: its rest length is the difference of two laid material
///   coordinates (`Cable::s_lay`, each a sum rounded to half an ulp of its
///   own size) and its length a helix's, rounded to half an ulp of `ell`,
///   so `eps (|s_j| + |s_{j+1}| + ell)`: a segment laid at rest reads up to
///   that slack at its lay (`sleeve_friction`'s segment 2: 1.4e-17 m);
/// - the solve's resolution of its ends: a runner's place is converged to
///   `newton_tol gam`, `gam = min(L0) / EA` of its two segments
///   ([`runner_end_tol`]'s), so each runner end adds that (`sleeve_bunch`'s
///   smooth sleeve, its segment 3 at 2.28e-12 m under its rest length at
///   0.436 s, after its last taut frame, against 2.33e-12 m).
///
/// A sleeve's `twist_slack` and the design check's slack note count a
/// segment slack past this; a 1.9.0 twisted segment (one between two ends)
/// keeps its strict test, as 1.9.0 wrote it.
#[must_use]
pub fn sleeve_slack_tol(c: &crate::model::Cable, j: usize, ell: f64, newton_tol: f64) -> f64 {
    let s = |k: usize| c.s_lay.get(k).copied().unwrap_or(0.0).abs();
    let lay = |k: usize| s(k + 1) - s(k);
    let place = |k: usize| {
        let runner = c
            .sleeve
            .as_ref()
            .and_then(|sl| sl.runner.get(k).copied().flatten())
            .is_some();
        if runner && k >= 1 {
            newton_tol * lay(k - 1).min(lay(k)) / c.ea
        } else {
            0.0
        }
    };
    f64::EPSILON * (s(j) + s(j + 1) + ell.abs()) + place(j) + place(j + 1)
}

/// One node of a closed cord at a frame (rung AB.5, goal-v1.18.0's item 4;
/// [`route_slips`]): what the `route_slip` event judges and writes.
#[derive(Clone, Debug, PartialEq)]
pub struct NodeSlip {
    /// The cable's index in the model.
    pub cable: usize,
    /// The node's index in its route.
    pub node: usize,
    /// Whether the node slid over the last committed step: its `ds` past
    /// the held row's resolution, `newton_tol gam` (m).
    pub slipping: bool,
    /// The tension ratio across it, the larger side's over the smaller's
    /// (inf where the smaller is 0, NaN where both are).
    pub ratio: f64,
    /// The capstan law's bound there, `e^(mu theta)` at the frame's turn.
    pub bound: f64,
    /// Its `slide` column: its material coordinate less its lay's (m).
    pub slide: f64,
}

/// Each judged node of each closed cord at the last committed step (rung
/// AB.5; the owner's ruling 6 (a): a closed cord's nodes alone, so no open
/// cord's capstan raises the event), in the model's cable order then each
/// cord's node order.  A toothed node never slides (its row holds `ds` in
/// every pass) and a frictionless one has no grip to lose (its bound is 1:
/// a belt over a smooth idler runs over it for the whole run), so neither
/// is judged.  The node row holds a stuck node at `ds / gam` within
/// `newton_tol` (N), `gam = min(L0)` of its two segments over EA (the
/// row's own scale, `Solver::residual`'s node rows), so a node slipped
/// when its last step's `|ds|` is past `newton_tol gam`; a sliding node's
/// is `|P_a - e P_b| h / NODE_DRAG`.
#[must_use]
pub fn route_slips(sol: &Solver) -> Vec<NodeSlip> {
    let md = &sol.model;
    let ds = sol.last_ds();
    let mut out = Vec::new();
    for (ci, c) in md.cables.iter().enumerate() {
        if !c.closed {
            continue;
        }
        let (Some(sg), Some(gc)) = (sol.last.segs.get(ci), sol.last.geo.get(ci)) else {
            continue;
        };
        for (k, sa, sb, t) in c.inner_nodes() {
            if c.teeth[k] || c.mu[k] <= 0.0 {
                continue;
            }
            let i = c.sidx[t];
            let gam = sg.l0[sa].min(sg.l0[sb]) / c.ea;
            let d = ds.get(i).copied().unwrap_or(0.0);
            let (pa, pb) = (sg.p[sa], sg.p[sb]);
            let (hi, lo) = (pa.max(pb), pa.min(pb));
            let theta = gc.theta[k].max(0.0);
            out.push(NodeSlip {
                cable: ci,
                node: k,
                slipping: crate::solver::node_slid(d, gam, md.newton_tol),
                ratio: hi / lo,
                bound: (c.mu[k] * theta).exp(),
                slide: sol.s[i] - sol.s_lay[i],
            });
        }
    }
    out
}

/// Which end of its track runner `ri` stands at (rung K.6): `"z1"` or
/// `"z0"` within [`runner_end_tol`] of it, else None.  The `runner_end`
/// event's condition and the friction's split ([`runner_frame`]).
#[must_use]
pub fn runner_end(sol: &Solver, ri: usize) -> Option<&'static str> {
    let rr = sol.model.runners.get(ri)?;
    let c = &sol.model.cables[rr.cable];
    let sl = c.sleeve.as_ref()?;
    let z = sol.rz[2 * ri];
    let tol = runner_end_tol(c, rr.node, sol.model.newton_tol);
    if z >= sl.track.1 - tol {
        Some("z1")
    } else if z <= sl.track.0 + tol {
        Some("z0")
    } else {
        None
    }
}

/// One frame's couplings (rung U.5, goal-v1.12.0's item 4), in the
/// scene's order (`Model::couplings`, `meta.couplings`): each one's
/// multiplier `lam` (the force on a slide b, N, or the torque on a hinge
/// b, N m: the solver's committed `lc`; the reaction `-rho lam` on a), its
/// relative coordinate `d = q_b - rho q_a - lay` in b's units (rad or m:
/// within `[-backlash / 2, backlash / 2]`, 0 at a backlash of 0 to the
/// row's convergence), and the energy its mesh's loss has taken since t =
/// 0 (J, never negative: [`LossBook`]).  tendon.npz's `coupling_force`,
/// `coupling_d` and `coupling_loss`.
///
/// `lam` is the multiplier the mesh's row holds b by.  Where the loss sits
/// on b's coordinate (a given by a drive, `Solver::loss_rows`), b also
/// takes the loss row's friction, so the force b receives net of its loss
/// is lam plus it; where a is free the loss is on a's coordinate and lam is
/// all b receives.  In a held chain of lossy couplings (a self-locking
/// train with its load on it) each stage's lam is one admissible split of
/// the holding, the least-norm one where the stages hold the same rate
/// twice (rung U.4's documented limit, the owner's ruling on U.4's
/// question 2): the totals (the output torque, the speed, the loss) are
/// determinate, a stage's own share is not.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CouplingFrame {
    /// Each coupling's multiplier, on b (N, or N m on a hinge).
    pub force: Vec<f64>,
    /// Each coupling's relative coordinate, in b's units (rad, or m).
    pub d: Vec<f64>,
    /// Each coupling's loss since t = 0 (J).
    pub loss: Vec<f64>,
}

/// Coupling k's relative coordinate at the solver's committed state (rung
/// U.5): `q_b - rho q_a - lay`, the quantity its row holds within the band
/// (`Solver::coupling_seat`'s phi), in b's units.
#[must_use]
pub fn coupling_d(sol: &Solver, k: usize) -> f64 {
    let c = &sol.model.couplings[k];
    sol.q[c.b] - c.rho * sol.q[c.a] - c.lay
}

/// How near a band's edge coupling k's d must be to stand at it (rung
/// U.5; b's units): a seated edge's row reads `(phi - edge) / gam`
/// (`Solver::coupling_rows`, linear in q), so a step converged to
/// `newton_tol` leaves d within `newton_tol gam` of the edge, gam the
/// coupling's own row's at the model's step ([`Solver::coupling_gam`]: h^2
/// over the mass of the free coordinate the row moves most, rung AI.6,
/// GitHub #17;
/// a halved step's is smaller), and d is that row's phi, computed as the row
/// computes it (the same three terms in the same order), so no rounding of
/// its own is added.  Until 1.23.1 gam was `h^2 / max(m)` over every
/// coordinate, the solver's then, so the rule and the row agree as they did.
#[must_use]
pub fn coupling_edge_tol(sol: &Solver, k: usize) -> f64 {
    let md = &sol.model;
    md.newton_tol * sol.coupling_gam(k, md.h)
}

/// Which edge of its band coupling k stands at (rung U.5): `Some(1)` at
/// the upper, `d = beta` (b led as far as the teeth let it, the row's lam
/// at or under 0), `Some(-1)` at the lower, each within
/// [`coupling_edge_tol`]; None inside the band, and always for a coupling
/// with no backlash (no band to stand at an edge of).  The
/// `coupling_band` event's condition.
#[must_use]
pub fn coupling_edge(sol: &Solver, k: usize) -> Option<i8> {
    let c = sol.model.couplings.get(k)?;
    if c.beta <= 0.0 {
        return None;
    }
    let d = coupling_d(sol, k);
    let tol = coupling_edge_tol(sol, k);
    if d >= c.beta - tol {
        Some(1)
    } else if d <= -c.beta + tol {
        Some(-1)
    } else {
        None
    }
}

/// The couplings at the solver's committed state, their losses `book`'s
/// (rung U.5): [`CouplingFrame`].
#[must_use]
pub fn coupling_frame(sol: &Solver, book: &LossBook) -> CouplingFrame {
    let n = sol.model.couplings.len();
    CouplingFrame {
        force: (0..n)
            .map(|k| sol.lc.get(k).copied().unwrap_or(0.0))
            .collect(),
        d: (0..n).map(|k| coupling_d(sol, k)).collect(),
        loss: book.loss.clone(),
    }
}

/// The couplings' losses, booked step by step (rung U.5): after each
/// committed step of the clock, each lossy coupling's friction force times
/// its coordinate's move over the step, negated, `-f (q1 - q0)` on the
/// loss's coordinate, the term the solver books in the energy record's
/// `slide` at its commit (`Solver::commit`'s "the couplings' losses"), a
/// coupling at a time.  The force is [`Solver::fl_book`], the one the
/// solver booked (rung AF.4, 1.21.1's item 3, the owner's Q2 (a)): the
/// loss row's own on every step but a catch, where the teeth meet across
/// the backlash and the row's force is the catch's impulse; there it is
/// the mesh's slip at the load it passes, c times the mesh's force less
/// the catch's impulse (the one that brings b, and whatever b drives, to
/// speed: the relative rate's change over the step divided by its response
/// to a unit mesh force, every other row of the step active, and the loss
/// row too where the loss is on a's coordinate, its force a share of the
/// impulse; rung AF.4, attempts 2 and 3), so the step books the slip's
/// work over its move and the catch's energy stays in `balance`, where
/// 1.21.0 booked it again (issue 0012: 0.1349 J at once).  The step after
/// a catch books (1 / eta - 1) times the power the mesh passes times h.
/// The coordinate is a's, or b's while a is given by a drive
/// (`Solver::loss_coord`: prescribed and not released at the step's end).
/// A step a no-back holds a by is booked on a's coordinate too: a held a
/// does not move, and a seated b with it moves `rho` times that, so the
/// term is 0 on either coordinate (and the friction is 0 in an open
/// band).
///
/// A step the solver halves or splits commits in parts, each booking its
/// own force over its own move; the hook sees the clock's step whole, so
/// such a step is booked at its end force over its whole move, and counted
/// ([`LossBook::split`], summary.md's line): the sum of the couplings'
/// losses is the record's mesh loss to the rounding of its sums on every
/// step that is not split (`crates/involve/tests/outputs.rs`'s guard).
#[derive(Clone, Debug, Default)]
pub struct LossBook {
    q0: Vec<f64>,
    seen: (usize, usize),
    /// Each coupling's loss so far (J), in the scene's order; 0 for an
    /// ideal mesh.
    pub loss: Vec<f64>,
    /// The split or halved steps booked at their end force (see above).
    pub split: usize,
}

impl LossBook {
    /// The book of `sol` at its lay: every loss 0.
    #[must_use]
    pub fn new(sol: &Solver) -> LossBook {
        LossBook {
            q0: sol.q.clone(),
            seen: (sol.counters.halvings, sol.counters.splits),
            loss: vec![0.0; sol.model.couplings.len()],
            split: 0,
        }
    }

    /// Books the step `sol` has just committed.
    pub fn step(&mut self, sol: &Solver) {
        let md = &sol.model;
        if !md.lossy.is_empty() {
            let seen = (sol.counters.halvings, sol.counters.splits);
            if seen != self.seen {
                self.split += 1;
            }
            self.seen = seen;
            for (&k, &f) in md.lossy.iter().zip(&sol.fl_book) {
                let c = &md.couplings[k];
                let given = md.pres[c.a].is_some() && !md.released(c.a, sol.t);
                let i = if given { c.b } else { c.a };
                self.loss[k] -= f * (sol.q[i] - self.q0[i]);
            }
        }
        self.q0.clone_from(&sol.q);
    }
}

/// The pins' and slots' reactions at the solver's committed state (rung
/// W.3, goal-v1.13.0's item 5): three numbers a loop in the model's order
/// (`Model::loops`, `meta.pins` then `meta.slots`: every pin, then every slot), the world
/// force (N; x, y, z) the loop's multipliers put on its `body_a` at its
/// point, `Loop::force` of the committed `lp` (`lp_1 t1 + lp_2 t2` a pin,
/// `lp m` a slot); its negative is on `body_b`.  tendon.npz's `pin_force`.
#[must_use]
pub fn pin_frame(sol: &Solver) -> Vec<f64> {
    let joints = sol.model.tree.at(&sol.q);
    let mut out = Vec::with_capacity(3 * sol.model.loops.len());
    let mut row = 0;
    for lp in &sol.model.loops {
        let n = lp.rows();
        let lam = sol.lp.get(row..row + n).unwrap_or(&[]);
        out.extend(lp.force(&joints, lam));
        row += n;
    }
    out
}

/// The pins' and slots' multipliers at the solver's committed state (rung
/// W.4, goal-v1.13.0's item 5): the loop block `lp` as committed, two a pin
/// then one a slot, the model's order.  A pin's two are the components of
/// its force on `body_a` along its two normals `t1`, `t2` (orthonormal and
/// fixed for the run, so the component along each is its multiplier, no
/// arithmetic: tendon.npz's `pin_reaction`); a slot's is the component
/// along its line's normal `m`, which turns with `body_b`
/// (`slot_reaction`).  N; 0 before the first step.
#[must_use]
pub fn reaction_frame(sol: &Solver) -> Vec<f64> {
    let n: usize = sol.model.loops.iter().map(crate::loops::Loop::rows).sum();
    (0..n)
        .map(|k| sol.lp.get(k).copied().unwrap_or(0.0))
        .collect()
}

/// How many of the model's loops are pins and how many slots (rung W.4):
/// `pin_reaction`'s width (two columns a pin) and `slot_reaction`'s.  The
/// model has every pin before every slot (`crate::loops::build`).
#[must_use]
pub fn loop_counts(sol: &Solver) -> (usize, usize) {
    let pins = sol
        .model
        .loops
        .iter()
        .filter(|l| matches!(l.closes, crate::loops::Closes::Pin { .. }))
        .count();
    (pins, sol.model.loops.len() - pins)
}

/// tendon.npz's meta keys `pins` and `slots` (rung W.3's `pins`, rung W.4's
/// entries): each loop an object, its scene `name` and its `normals`, the
/// directions its reaction's components are along, in the world at the
/// scene's pose (unit; a pin's two, `t1` and `t2`, fixed for the run, a
/// slot's one, its line's normal, which turns with `body_b` after it).
/// `pins` names `pin_reaction`'s rows of two, `slots` `slot_reaction`'s
/// columns, and the two in turn `pin_force`'s column triples.  Each key
/// only where the model has one of its kind.
fn pins_meta(sol: &Solver) -> Vec<(String, Json)> {
    let md = &sol.model;
    let joints = md.tree.at(&vec![0.0; md.nq()]);
    let vec3 = |v: [f64; 3]| Json::Array(v.iter().map(|&x| Json::Float(x)).collect());
    let mut pins = Vec::new();
    let mut slots = Vec::new();
    for lp in &md.loops {
        let (normals, to) = match &lp.closes {
            crate::loops::Closes::Pin { t } => (t.to_vec(), &mut pins),
            crate::loops::Closes::Slot { m, .. } => (vec![joints.poses[lp.b].dir(*m)], &mut slots),
        };
        to.push(Json::Object(vec![
            ("name".into(), Json::Str(lp.name.clone())),
            (
                "normals".into(),
                Json::Array(normals.into_iter().map(vec3).collect()),
            ),
        ]));
    }
    let mut out = Vec::new();
    if !pins.is_empty() {
        out.push(("pins".to_string(), Json::Array(pins)));
    }
    if !slots.is_empty() {
        out.push(("slots".to_string(), Json::Array(slots)));
    }
    out
}

/// One frame's screws (rung X.5, goal-v1.14.0's item 5): each screw's
/// turn about its axis since the lay (rad) and its thread's friction
/// torque about the axis (N m), in the model's body order (`meta.screws`).
/// tendon.npz's `screw_turn` and `screw_torque`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScrewFrame {
    /// Each screw's turn, k q (rad), k = s 2 pi / p its turn per metre.
    pub turn: Vec<f64>,
    /// Each screw's friction torque about its axis (N m).
    pub torque: Vec<f64>,
}

/// The screws at the solver's committed state (rung X.5): each one's turn
/// k q, its travel q times its turn per metre k = s 2 pi / p (`Body::turn`,
/// s its hand's sign: the turn the pose gives it, rung X.3), and its
/// friction torque, the friction rows on its travel (its thread's, and a
/// `drag`: rows the model puts on the screw's own coordinate) as committed,
/// each force on the travel (N) over k: the torque about the axis that does
/// the same work on the turn, as `Solver::motor_torque` reads a screw's
/// drive (X.3).  0 for a screw with no friction row and before the first
/// step.
#[must_use]
pub fn screw_frame(sol: &Solver) -> ScrewFrame {
    let md = &sol.model;
    let mut out = ScrewFrame::default();
    for b in &md.bodies {
        let (Some(k), Some(i)) = (b.turn(), b.dof()) else {
            continue;
        };
        out.turn.push(k * sol.q[i]);
        let force: f64 = md
            .fric
            .iter()
            .zip(&sol.ff)
            .filter(|(fr, _)| fr.body == b.i)
            .map(|(_, f)| f)
            .sum();
        out.torque.push(force / k);
    }
    out
}

/// Whether the model has a screw (rung X.5): the screws' arrays and meta
/// key are written only then.
#[must_use]
pub fn has_screw(sol: &Solver) -> bool {
    sol.model.bodies.iter().any(|b| b.turn().is_some())
}

/// Each screw's body name, the model's body order (rung X.5): the meta's
/// `screws`, naming `screw_turn`'s and `screw_torque`'s columns.
#[must_use]
pub fn screw_names(sol: &Solver) -> Vec<String> {
    sol.model
        .bodies
        .iter()
        .filter(|b| b.turn().is_some())
        .map(|b| b.name.clone())
        .collect()
}

/// One frame's joint springs (rung X.5, goal-v1.14.0's item 5): each one's
/// moment or force M = k (q - q0) + c dq/dt (N m on a hinge, N on a slide
/// or a screw; positive wound past its rest toward +q, the joint feels -M)
/// and its body's coordinate q (rad or m), the model's order
/// (`meta.joint_springs`).  tendon.npz's `joint_spring_moment` and
/// `joint_spring_q`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct JointSpringFrame {
    /// Each joint spring's moment or force.
    pub moment: Vec<f64>,
    /// Each joint spring's coordinate.
    pub q: Vec<f64>,
}

/// One frame's contacts (rung Y.3, 1.15.0; goal-v1.15.0's item 4): each
/// contact's normal force (N, on a along its normal, never negative), its
/// gap (m, positive open; open by its behind flag, `max(|g'|, -h)`:
/// [`crate::solver::ContactEval::column`]), and (rung Y.4, the owner's
/// ruling 3 (a)) its friction force on a and its drawn point, each a world
/// vector, three numbers a contact, the model's order (`meta.contacts`).
/// tendon.npz's `contact_normal` (named `contact_force` until rung Y.6,
/// which gave it the runners' word beside `runner_friction`: no release
/// carried the old name), `contact_gap`, `contact_friction` and
/// `contact_point`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ContactFrame {
    /// Each contact's normal force.
    pub normal: Vec<f64>,
    /// Each contact's gap.
    pub gap: Vec<f64>,
    /// Each contact's friction force on a (x, y, z; N).
    pub friction: Vec<f64>,
    /// Each contact's drawn point (x, y, z; m).
    pub point: Vec<f64>,
}

/// The contacts at the last committed step (rung Y.3; Y.4's friction and
/// point).
#[must_use]
pub fn contact_frame(sol: &Solver) -> ContactFrame {
    ContactFrame {
        normal: sol.contact_force().to_vec(),
        gap: sol.contact_gap(),
        friction: sol.contact_friction().concat(),
        point: sol.contact_point().concat(),
    }
}

/// One frame's laws (rung Z.3, 1.16.0; goal-v1.16.0's item 1, its force
/// pulled forward from item 4 for the cases that read it): each law's
/// generalised force on body b's coordinate, `Q_b = s (l_0 + l_1)` (b's
/// unit: N on a slide, N m on a hinge), and on body a's, `Q_a = -s (f'_0
/// l_0 + f'_1 l_1)` (a's unit), the model's order (`meta.laws`):
/// tendon.npz's `law_force` and `law_reaction`; rung Z.4 adds its gap
/// (`law_gap`, b's unit) and its opens and closes counted at the steps so
/// far (`law_opens`, `law_closes`: `Solver::law_watch`, a step's and not a
/// frame's, so the count is the same at any output rate), and its friction
/// force (`law_friction`, N), whose shares on the two coordinates are in
/// the force and the reaction.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LawFrame {
    /// Each law's force on b's coordinate.
    pub force: Vec<f64>,
    /// Each law's force on a's coordinate.
    pub reaction: Vec<f64>,
    /// Each law's gap, `s (q_b - f(q_a))`.
    pub gap: Vec<f64>,
    /// Each law's opens so far (a count, exact in an f64).
    pub opens: Vec<f64>,
    /// Each law's closes so far.
    pub closes: Vec<f64>,
    /// Each law's friction force (rung Z.4; N along the slip's tangent on
    /// b, `Solver::law_friction`).
    pub friction: Vec<f64>,
}

/// The laws at the last committed step (rung Z.3).
#[must_use]
#[expect(
    clippy::cast_precision_loss,
    reason = "a count of committed steps' spells, under 2^53: exact in an f64"
)]
pub fn law_frame(sol: &Solver) -> LawFrame {
    let count = |c: &[usize]| c.iter().map(|&n| n as f64).collect();
    LawFrame {
        force: sol.law_force(),
        reaction: sol.law_reaction(),
        gap: sol.law_gap(),
        opens: count(&sol.law_watch.opens),
        closes: count(&sol.law_watch.closes),
        friction: sol.law_friction(),
    }
}

/// One frame's joints' reactions (rung AA.3, 1.17.0; goal-v1.17.0's items
/// 1 and 5): each body's force (N) and moment about its joint's point
/// (N m) its parent, or the world, exerts on it through its joint, world
/// vectors, three numbers a body in the model's body order
/// (`meta.reactions`).  tendon.npz's `reaction_force` and
/// `reaction_moment`, F x bodies x 3.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct JointReactionFrame {
    /// Each body's reaction force (x, y, z).
    pub force: Vec<f64>,
    /// Each body's reaction moment about its joint's point (x, y, z).
    pub moment: Vec<f64>,
}

/// The joints' reactions at the last committed step (rung AA.3; at the lay
/// the statics: `Solver::reaction_force`).
#[must_use]
pub fn joint_reaction_frame(sol: &Solver) -> JointReactionFrame {
    JointReactionFrame {
        force: sol.reaction_force.concat(),
        moment: sol.reaction_moment.concat(),
    }
}

/// One frame's force laws (rung AD.4, 1.20.0; goal-v1.20.0's item 4, the
/// columns the ladder's `bumper_settle` reads pulled forward): each one's
/// force P along the line between its two points (N, the spring's sign:
/// positive a pull, a magnet's; a bumper's push negative) and that line's
/// length L (m, a magnet's gap), the model's order (`meta.forces`).
/// tendon.npz's `force_law_force` and `force_law_length` (rung AD.5's names).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ForceFrame {
    /// Each force law's force (N).
    pub force: Vec<f64>,
    /// Each force law's length (m).
    pub length: Vec<f64>,
}

/// The force laws at the solver's last evaluation (rung AD.4; the one its
/// `tstate` reads, so a frame's force and its tensions are one state; rung
/// AD.3's `Eval::forces`).  At the lay a damper has no rate, so its force
/// is 0, and a bumper's is its preload's push.
#[must_use]
pub fn force_frame(sol: &Solver) -> ForceFrame {
    ForceFrame {
        force: sol.last.forces.iter().map(|f| f.p).collect(),
        length: sol.last.forces.iter().map(|f| f.len).collect(),
    }
}

/// Whether the model has a force law (rung AD.4): their arrays and meta
/// key are written only then.
#[must_use]
pub fn has_force(sol: &Solver) -> bool {
    !sol.model.forces.is_empty()
}

/// Whether the model has a law (rung Z.3): its arrays and meta key are
/// written only then.
#[must_use]
pub fn has_law(sol: &Solver) -> bool {
    !sol.model.laws.is_empty()
}

/// Whether the model has a contact (rung Y.3): its arrays and meta key are
/// written only then.
#[must_use]
pub fn has_contact(sol: &Solver) -> bool {
    !sol.model.contacts.is_empty()
}

/// The joint springs at the solver's last evaluation (the one its `tstate`
/// reads, so a frame's moment and its tensions are one state; rung X.4's
/// `Eval::jsprings`).  At the lay its damper has no rate, so the moment is
/// k (0 - q0), the preload.
#[must_use]
pub fn joint_spring_frame(sol: &Solver) -> JointSpringFrame {
    JointSpringFrame {
        moment: sol.last.jsprings.iter().map(|j| j.m).collect(),
        q: sol.last.jsprings.iter().map(|j| j.q).collect(),
    }
}

/// Whether the model has a joint spring (rung X.5): their arrays and meta
/// key are written only then.
#[must_use]
pub fn has_joint_spring(sol: &Solver) -> bool {
    !sol.model.joint_springs.is_empty()
}

/// tendon.npz's meta keys `screws` and `joint_springs` (rung X.5,
/// goal-v1.14.0's item 5): `screws` names `screw_turn`'s and
/// `screw_torque`'s columns, each screw's body, and `joint_springs`
/// `joint_spring_moment`'s and `joint_spring_q`'s, each joint spring's
/// scene `name` (the owner's ruling 8 (a): arrays of their own, `springs`
/// stays the point springs'); after `slots`, each only on a run with one,
/// so every other run's meta is as it was.
fn joints_meta(sol: &Solver) -> Vec<(String, Json)> {
    let mut out = Vec::new();
    if has_screw(sol) {
        out.push((
            "screws".to_string(),
            Json::Array(screw_names(sol).into_iter().map(Json::Str).collect()),
        ));
    }
    if has_joint_spring(sol) {
        out.push((
            "joint_springs".to_string(),
            Json::Array(
                sol.model
                    .joint_springs
                    .iter()
                    .map(|j| Json::Str(j.name.clone()))
                    .collect(),
            ),
        ));
    }
    // the contacts (rung Y.3), after the joint springs, only on a run with one: each its name
    if has_contact(sol) {
        out.push((
            "contacts".to_string(),
            Json::Array(
                sol.model
                    .contacts
                    .iter()
                    .map(|c| Json::Str(c.name.clone()))
                    .collect(),
            ),
        ));
    }
    // the laws (rung Z.3), after the contacts, only on a run with one: each its name
    if has_law(sol) {
        out.push((
            "laws".to_string(),
            Json::Array(
                sol.model
                    .laws
                    .iter()
                    .map(|l| Json::Str(l.name.clone()))
                    .collect(),
            ),
        ));
    }
    out
}

/// Whether the model has a pin or a slot (rung W.3): `pin_force` and the
/// meta's `pins` are written only then.
#[must_use]
pub fn has_loop(sol: &Solver) -> bool {
    !sol.model.loops.is_empty()
}

/// Whether the model has a coupling (rung U.5): the couplings' arrays
/// and meta key are written only then.
#[must_use]
pub fn has_coupling(sol: &Solver) -> bool {
    !sol.model.couplings.is_empty()
}

/// Whether the model has a runner (rung K.6): the runners' arrays and
/// meta key are written only then.
#[must_use]
pub fn has_runner(sol: &Solver) -> bool {
    !sol.model.runners.is_empty()
}

/// Each runner's name, `cord:k:body:guide` (rung K.6): its cable, its
/// node's index in the route, its guide's body and the guide's name, as
/// `meta.nodes` names a node `cord:k:type:body`; the meta's `runners` and
/// the `runner_end` event's.
#[must_use]
pub fn runner_names(sol: &Solver) -> Vec<String> {
    sol.model.runner_names()
}

/// Whether the model has a twisted segment (rung J.4): the twist's arrays
/// and meta key are written only then.
#[must_use]
pub fn has_twist(sol: &Solver) -> bool {
    sol.model
        .cables
        .iter()
        .any(|c| c.twist.is_some() || c.sleeve.is_some())
}

/// A run stopped by its caller between two steps ([`Prepared::run`]'s
/// `on_step` hook): an interruption or a cap (rung V.4).
#[derive(Clone, Debug, PartialEq)]
pub struct Stopped {
    /// The hook's reason ("interrupted", "--max-steps 100 reached").
    pub reason: String,
    /// The solver's time after the last step (s).
    pub t: f64,
}

/// How many output frames after the first a run of `sc` for `duration`
/// (default the scenario's) has: `round(duration x output_rate)`, Python's
/// `round`; `None` when that is not a finite count (no frame after the
/// first is then made, as before).  The count the memory estimate and the
/// frame cap (`--max-frames`) read before anything is built (rungs V.4, V.9).
#[must_use]
#[expect(
    clippy::cast_sign_loss,
    reason = "a frame count from round, finite and positive (checked): `as` saturates; capped by the CLI before a run (--max-frames, at most 2^32 - 1)"
)]
#[expect(
    clippy::cast_possible_truncation,
    reason = "a frame count from round, finite and positive (checked): `as` saturates; capped by the CLI before a run (--max-frames, at most 2^32 - 1)"
)]
pub fn frame_count(sc: &Scene, duration: Option<f64>) -> Option<usize> {
    let t_end = duration.unwrap_or(sc.scenario.duration);
    let dt_out = 1.0 / sc.scenario.output_rate;
    let nfr = involve_geom::num::py_round(t_end / dt_out);
    if nfr.is_finite() {
        Some(if nfr > 0.0 { nfr as usize } else { 0 })
    } else {
        None
    }
}

/// Runs `sc` for `duration` (default the scenario's) at the step `step`
/// (default the scene's settings, else STEP).  An error building the model
/// or the lay is returned as such: no frame exists then.
///
/// # Errors
///
/// The model or its lay cannot be built; a failure during the run is the run's `error`, not this.
pub fn run(sc: &Scene, duration: Option<f64>, step: Option<f64>) -> Result<Run, Error> {
    run_with(sc, duration, step, &mut |_: &Solver, _: bool| {})
}

/// [`run`], calling `on_frame(solver, last)` at every output frame before
/// the frame is recorded (`run_tendon`'s `frame(last)`: the route monitor's
/// `check`), `last` true at the run's last frame (never at the first, as in
/// the Python, even when the run has no other).  A run that stops keeps the
/// frames it has: the frame the step failed on is neither checked nor
/// recorded.  One more call, no frame, where a run with a closed loop ends
/// early with `loop_singular` spells found at its steps since its last
/// frame (rung W.4): the watch's `closing` set through it, `last` true.
///
/// # Errors
///
/// As [`run`].
pub fn run_with(
    sc: &Scene,
    duration: Option<f64>,
    step: Option<f64>,
    on_frame: &mut dyn FnMut(&Solver, bool),
) -> Result<Run, Error> {
    Ok(prepare(sc, duration, step)?.run(on_frame, &mut |_: &Solver| None))
}

/// A run built and not yet stepped ([`prepare`]): the model, the solver
/// at its lay, and the frame count, so that a caller can reckon what the
/// frames will take before any is made (rung V.4's memory estimate).
pub struct Prepared {
    solver: Solver,
    nfr: usize,
    rate: f64,
    traj_meta: Vec<(String, Json)>,
}

/// Builds the run of `sc` for `duration` at `step` ([`run`]'s arguments)
/// up to its first step: the model, the solver and its lay.
///
/// # Errors
///
/// As [`run`].
pub fn prepare(sc: &Scene, duration: Option<f64>, step: Option<f64>) -> Result<Prepared, Error> {
    let model = Model::new(sc, step)?;
    let mut solver = Solver::new(model)?;
    let t_end = duration.unwrap_or(sc.scenario.duration);
    // the run's duration, over which the regularized fallback derives its transition velocities
    // (rung AI.2, `SOFT_CREEP / (lever T)`)
    solver.span = t_end;
    let nfr = frame_count(sc, duration).unwrap_or(0);
    // dict(sol.traj_meta(), output_rate=sc.scenario.output_rate, duration=T): the rate as
    // the scene holds it (an int stays an int, as Python's Scenario keeps the JSON's
    // type), the duration a float
    let mut traj_meta = solver.traj_meta();
    let rate = sc
        .doc()
        .get("scenario")
        .and_then(|s| s.get("output_rate"))
        .cloned()
        .unwrap_or(Json::Float(sc.scenario.output_rate));
    traj_meta.push(("output_rate".into(), rate));
    traj_meta.push(("duration".into(), Json::Float(t_end)));
    Ok(Prepared {
        solver,
        nfr,
        rate: sc.scenario.output_rate,
        traj_meta,
    })
}

/// The frames a run keeps beside `TState` for the elements only some
/// models have ([`Prepared::run`]): each kept only where the model has
/// one, so every other run allocates and holds nothing more - the twisted
/// segments' (rung J.4), the runners' (rung K.6), the couplings' (rung
/// U.5, their losses booked at every step by `book`) and the pins' and
/// slots' reactions (rung W.3).
struct Extra {
    twisted: bool,
    running: bool,
    coupled: bool,
    twists: Vec<TwistFrame>,
    runners: Vec<RunnerFrame>,
    couplings: Vec<CouplingFrame>,
    pins: Vec<Vec<f64>>,
    reactions: Vec<Vec<f64>>,
    screws: Vec<ScrewFrame>,
    joint_springs: Vec<JointSpringFrame>,
    contacts: Vec<ContactFrame>,
    laws: Vec<LawFrame>,
    joint_reactions: Vec<JointReactionFrame>,
    forces: Vec<ForceFrame>,
    book: LossBook,
}

impl Extra {
    /// Sized once for a run of `nfr` frames after the first.
    fn new(sol: &Solver, nfr: usize) -> Extra {
        let cap = |on: bool| if on { nfr + 1 } else { 0 };
        let (twisted, running, coupled) = (has_twist(sol), has_runner(sol), has_coupling(sol));
        Extra {
            twisted,
            running,
            coupled,
            twists: Vec::with_capacity(cap(twisted)),
            runners: Vec::with_capacity(cap(running)),
            couplings: Vec::with_capacity(cap(coupled)),
            pins: Vec::with_capacity(cap(has_loop(sol))),
            reactions: Vec::with_capacity(cap(has_loop(sol))),
            screws: Vec::with_capacity(cap(has_screw(sol))),
            joint_springs: Vec::with_capacity(cap(has_joint_spring(sol))),
            contacts: Vec::with_capacity(cap(has_contact(sol))),
            laws: Vec::with_capacity(cap(has_law(sol))),
            joint_reactions: Vec::with_capacity(cap(sol.model.reacting())),
            forces: Vec::with_capacity(cap(has_force(sol))),
            book: LossBook::new(sol),
        }
    }

    /// The frame at the solver's committed state.
    fn push(&mut self, sol: &Solver) {
        if self.twisted {
            self.twists.push(twist_frame(sol));
        }
        if self.running {
            self.runners.push(runner_frame(sol));
        }
        if self.coupled {
            self.couplings.push(coupling_frame(sol, &self.book));
        }
        // (rung W.3: the model's loops are the solver's, so `has_loop` is asked here rather
        // than kept, a fourth flag past clippy's three)
        if has_loop(sol) {
            self.pins.push(pin_frame(sol));
            self.reactions.push(reaction_frame(sol));
        }
        // the screws and the joint springs (rung X.5), asked as `has_loop` is
        if has_screw(sol) {
            self.screws.push(screw_frame(sol));
        }
        if has_joint_spring(sol) {
            self.joint_springs.push(joint_spring_frame(sol));
        }
        // the contacts (rung Y.3), asked as `has_loop` is
        if has_contact(sol) {
            self.contacts.push(contact_frame(sol));
        }
        // the laws (rung Z.3), asked as `has_loop` is
        if has_law(sol) {
            self.laws.push(law_frame(sol));
        }
        // the joints' reactions (rung AA.3), asked as `has_loop` is
        if sol.model.reacting() {
            self.joint_reactions.push(joint_reaction_frame(sol));
        }
        // the force laws (rung AD.4), asked as `has_loop` is
        if has_force(sol) {
            self.forces.push(force_frame(sol));
        }
    }
}

impl Prepared {
    /// The solver at its lay, before the first step.
    #[must_use]
    pub fn solver(&self) -> &Solver {
        &self.solver
    }

    /// The solver at its lay, to change before the first step: a unit test
    /// runs a case with the rescue's arming off (rung H.3,
    /// `Solver::rescue_armed`), as 1.7.1 ran it.
    #[cfg(test)]
    pub(crate) fn solver_mut(&mut self) -> &mut Solver {
        &mut self.solver
    }

    /// The frames the run records if it runs to its end: the first and one
    /// per output interval after it.
    #[must_use]
    pub fn frames(&self) -> usize {
        self.nfr + 1
    }

    /// Steps the run to its end ([`run_with`]'s `on_frame`), calling
    /// `on_step(solver)` after every committed step; a `Some(reason)` from
    /// it stops the run there (rung V.4: an interruption, a cap), the step
    /// in progress finished and the frames recorded so far kept - the
    /// partial interval since the last output frame is not a frame; a stop
    /// on the step that lands on a frame keeps that frame, and one on the
    /// run's last step is no stop (the run is whole).  The hooks read the
    /// solver; the steps are those of a run without them.
    #[expect(
        clippy::cast_precision_loss,
        reason = "frame indices up to the CLI's --max-frames cap (at most 2^32 - 1): exact in f64"
    )]
    #[expect(
        clippy::too_many_lines,
        reason = "one loop over the frames and the run it returns, field by field; rung AA.3's \
                  joints' reactions took it past the limit by their field"
    )]
    pub fn run(
        self,
        on_frame: &mut dyn FnMut(&Solver, bool),
        on_step: &mut dyn FnMut(&Solver) -> Option<String>,
    ) -> Run {
        // the telemetry file, where INVOLVE_TELEMETRY names one, made before the first step (rung
        // P.2): empty where the run has no events, said on stderr where it cannot be made
        crate::telemetry::open();
        let Prepared {
            mut solver,
            nfr,
            rate,
            traj_meta,
        } = self;
        on_frame(&solver, false);
        // sized once for the run to its end (the estimate's count)
        let mut traj = Vec::with_capacity(nfr + 1);
        let mut frames = Vec::with_capacity(nfr + 1);
        let mut extra = Extra::new(&solver, nfr);
        traj.push(solver.traj_frame());
        frames.push(solver.tstate());
        extra.push(&solver);
        let mut error = None;
        let mut stopped = None;
        // the loop spells (rung W.4) the last `on_frame` saw
        // the loops' spells and (rung Z.5) the laws' made events so far
        let seen = |s: &Solver| (s.loop_watch.spells.len(), s.law_watch.spells.len());
        let mut spells_seen = seen(&solver);
        for f in 1..=nfr {
            // the frame's time from its index (rung S.1), which the solver's clock lands on
            let t_frame = f as f64 / rate;
            let mut hook = |s: &Solver| {
                if extra.coupled {
                    extra.book.step(s);
                }
                on_step(s)
            };
            let stop = match solver.advance_until(t_frame, &mut hook) {
                Err(e) => {
                    error = Some(e);
                    break;
                }
                Ok(stop) => stop,
            };
            // stopped by the hook: on the step that reached this frame (the
            // loop in `advance_until` would have ended there), the frame is
            // whole and is recorded; at the run's last frame the run is
            // whole and was not stopped
            let reached = solver.t >= t_frame;
            if let Some(reason) = &stop
                && !reached
            {
                stopped = Some(Stopped {
                    reason: reason.clone(),
                    t: solver.t,
                });
                break;
            }
            on_frame(&solver, f == nfr);
            spells_seen = seen(&solver);
            traj.push(solver.traj_frame());
            frames.push(solver.tstate());
            extra.push(&solver);
            if let Some(reason) = stop
                && f < nfr
            {
                stopped = Some(Stopped {
                    reason,
                    t: solver.t,
                });
                break;
            }
        }
        // a run ended early (an error, or a stop between frames) with loop spells found at its
        // steps since its last frame (rung W.4, attempt 4): one closing call of `on_frame`, no
        // frame, flagged on the watch so the monitor takes only the spells (`ran_out`'s
        // precedent: an event found at a step is the run's even when no frame follows it); a
        // run with no pin, slot or law (rung Z.5: its spells take the same call) has none; a
        // watch's spells only grow, so a count not the last frame's is a spell since
        if (error.is_some() || stopped.is_some()) && seen(&solver) != spells_seen {
            solver.loop_watch.closing = true;
            on_frame(&solver, true);
            solver.loop_watch.closing = false;
        }
        // no step follows: the evaluations' reused storage goes now, before the outputs are built
        // and written, where the run's heap peaks (rung AL.8: held to the end it raised r4's
        // stroke's peak by the store's 0.11 MB)
        solver.release_store();
        // the nodes' slides' energy terms (rung P.2), where any node slid
        let nt = solver.node_terms;
        let slid = nt.drag != 0.0 || nt.carried != 0.0 || nt.against != 0.0 || nt.unresolved != 0.0;
        if slid && crate::telemetry::on() {
            use crate::telemetry::{Val, event};
            let e = solver.energy();
            event(
                "solver.node_terms",
                "count",
                &[
                    ("node", Val::Num(e[1])),
                    ("drag", Val::Num(nt.drag)),
                    ("carried", Val::Num(nt.carried)),
                    ("against", Val::Num(nt.against)),
                    ("unresolved", Val::Num(nt.unresolved)),
                    ("damp", Val::Num(e[2])),
                    ("balance", Val::Num(e[7])),
                ],
            );
        }
        Run {
            solver,
            frames,
            twists: extra.twists,
            runners: extra.runners,
            couplings: extra.couplings,
            pins: extra.pins,
            reactions: extra.reactions,
            screws: extra.screws,
            joint_springs: extra.joint_springs,
            contacts: extra.contacts,
            laws: extra.laws,
            joint_reactions: extra.joint_reactions,
            forces: extra.forces,
            loss_split: extra.book.split,
            traj,
            traj_meta,
            error,
            stopped,
        }
    }
}

/// tendon.npz's meta keys of the joints' reactions (rung AA.3,
/// goal-v1.17.0's item 5): `reaction_omits`, the elements whose across-axis
/// part the reactions leave out (`Solver::reaction_omits`, only where there
/// is one), then `reactions`, every body's name, naming `reaction_force`'s
/// and `reaction_moment`'s rows, the meta's last key; both only on a run
/// that computes them (a chain or a pin, [`Model::reacting`]), so every
/// other run's meta is as it was.
fn reactions_meta(sol: &Solver) -> Vec<(String, Json)> {
    let md = &sol.model;
    let mut out = Vec::new();
    if md.reacting() {
        let omits = sol.reaction_omits();
        if !omits.is_empty() {
            out.push((
                "reaction_omits".to_string(),
                // the names alone, as before rung AJ.3 gave each its bodies
                Json::Array(omits.into_iter().map(|o| Json::Str(o.name)).collect()),
            ));
        }
        out.push((
            "reactions".to_string(),
            Json::Array(
                md.bodies
                    .iter()
                    .map(|b| Json::Str(b.name.clone()))
                    .collect(),
            ),
        ));
    }
    out
}

/// tendon.npz's meta key of the closed cords (rung AB.5, goal-v1.18.0's
/// item 4): `closed`, each belt's name, after `couplings` and only on a
/// run with one, so every other run's meta is as it was; its segments
/// and nodes are named by `segments` and `nodes` as an open cord's, n of
/// each.
fn closed_meta(sol: &Solver) -> Option<(String, Json)> {
    let closed: Vec<Json> = sol
        .model
        .cables
        .iter()
        .filter(|c| c.closed)
        .map(|c| Json::Str(c.name.clone()))
        .collect();
    (!closed.is_empty()).then(|| ("closed".to_string(), Json::Array(closed)))
}

/// tendon.npz's meta (`dict(sol.tendon_meta(), tendon=TENDON_VERSION,
/// scene=sc.path)`), its keys in the Python's order, then, on a run with a
/// spring, `springs` (rung E.3), on a run with a twisted segment,
/// `twists` (rung J.4), on a run with a runner, `runners` (rung K.6), and
/// on a run with a coupling, `couplings` (rung U.5), and on a run with a
/// pin, `pins` (rung W.3), and on a run with a slot, `slots` (rung W.4),
/// and on a run with a screw, `screws`, and on a run with a joint spring,
/// `joint_springs` (rung X.5); on a run with a closed cord (rung AB.5),
/// `closed`, the closed cords' names, after `couplings`; on a run with a body of more than one
/// coordinate (rung AC.7), `coords`, each column's `body:coordinate`, right after `dofs`.
pub fn tendon_meta(sol: &Solver) -> Json {
    let md = &sol.model;
    let s = |v: String| Json::Str(v);
    let mut segs = Vec::new();
    let mut nodes = Vec::new();
    let mut drums = Vec::new();
    let mut inner = Vec::new();
    for c in &md.cables {
        for j in 0..c.k {
            segs.push(s(format!("{}:{j}", c.name)));
        }
        for (k, n) in c.nodes.iter().enumerate() {
            nodes.push(s(format!(
                "{}:{k}:{}:{}",
                c.name, c.types[k], md.bodies[n.body].name
            )));
            if c.types[k] == "drum" {
                drums.push(s(format!("{}:{k}", c.name)));
            }
        }
        // the nodes with a material coordinate (rung AB.4: a closed cord's every node, from 0)
        for (k, ..) in c.inner_nodes() {
            inner.push(s(format!("{}:{k}", c.name)));
        }
    }
    let fric = meta_friction_names(md).into_iter().map(s).collect();
    let mut meta = vec![(
        "dofs".into(),
        Json::Array(
            md.dofs
                .iter()
                .map(|&i| s(md.bodies[i].name.clone()))
                .collect(),
        ),
    )];
    // the coordinates' names (rung AC.7, goal-v1.19.0's item 4): `body:coordinate`, one a
    // column of `q`, `v` and `drive`, parallel to `dofs`, right after it and only on a run with a
    // body of more than one coordinate, so every other run's meta (every golden run's) is as it
    // was; `dofs` still names the body once a column, its first match the body's first column
    if let Some(names) = meta_coord_names(md) {
        meta.push((
            "coords".into(),
            Json::Array(names.into_iter().map(s).collect()),
        ));
    }
    meta.extend([
        ("segments".into(), Json::Array(segs)),
        ("nodes".into(), Json::Array(nodes)),
        ("drums".into(), Json::Array(drums)),
        ("inner_nodes".into(), Json::Array(inner)),
        (
            "stops".into(),
            Json::Array(md.stops.iter().map(|st| s(st.name.clone())).collect()),
        ),
        ("friction".into(), Json::Array(fric)),
        (
            "energy".into(),
            Json::Array(ENERGY_KEYS.iter().map(|k| s(k.to_string())).collect()),
        ),
        ("step".into(), Json::Float(md.h)),
        ("tendon".into(), Json::Int(TENDON_VERSION)),
        (
            "scene".into(),
            md.scene_path.clone().map_or(Json::Null, Json::Str),
        ),
    ]);
    // the springs (rung E.3): the names of `spring_force`'s and `spring_length`'s columns, the
    // meta's last key, and only on a run with a spring, so every other run's meta is as it was
    if !md.springs.is_empty() {
        meta.push((
            "springs".into(),
            Json::Array(md.springs.iter().map(|sp| s(sp.name.clone())).collect()),
        ));
    }
    // the twisted segments (rung J.4, 1.9.0): the names of `twist_angle`'s and `twist_length`'s
    // columns, `cable:0` as `segments` names the segment (a twist is its cable's segment 0),
    // after `springs` and only on a run with one, so every other run's meta is as it was; a
    // sleeve's (rung K.3) each of its segments, `cable:j` (`twist_frame`'s order)
    if has_twist(sol) {
        let mut names = Vec::new();
        for c in &md.cables {
            if c.twist.is_some() {
                names.push(s(format!("{}:0", c.name)));
            }
            if c.sleeve.is_some() {
                names.extend((0..c.k).map(|j| s(format!("{}:{j}", c.name))));
            }
        }
        meta.push(("twists".into(), Json::Array(names)));
    }
    // the runners (rung K.6, goal-v1.10.0's item 5): the names of `runner_z`'s,
    // `runner_friction`'s and `runner_normal`'s columns, after `twists` (a sleeve has twisted
    // segments, so a run with a runner has `twists` too) and only on a run with one, so every
    // other run's meta is as it was
    if has_runner(sol) {
        meta.push((
            "runners".into(),
            Json::Array(runner_names(sol).into_iter().map(Json::Str).collect()),
        ));
    }
    // the couplings (rung U.5, goal-v1.12.0's item 4): the names of `coupling_force`'s,
    // `coupling_d`'s and `coupling_loss`'s columns, each coupling's scene `name`, after
    // `runners` and only on a run with one, so every other run's meta is as it was
    if has_coupling(sol) {
        meta.push((
            "couplings".into(),
            Json::Array(md.couplings.iter().map(|c| s(c.name.clone())).collect()),
        ));
    }
    // the pins and slots (rung W.3, goal-v1.13.0's item 5; rung W.4 their entries and `slots`):
    // `pins` and `slots`, each loop's scene `name` and its normals, naming `pin_reaction`'s,
    // `slot_reaction`'s and (the two in turn) `pin_force`'s columns, after `couplings` and each
    // only on a run with one of its kind, so every other run's meta is as it was
    meta.extend(closed_meta(sol));
    meta.extend(pins_meta(sol));
    meta.extend(joints_meta(sol));
    meta.extend(reactions_meta(sol));
    meta.extend(forces_meta(sol));
    Json::Object(meta)
}

/// tendon.npz's meta key of the force laws (rung AD.4, 1.20.0): `forces`,
/// naming `force_law_force`'s and `force_law_length`'s columns, each
/// `{"name", "kind"}` (rung AD.5, goal-v1.20.0's item 4: its scene `name`
/// and `magnet`, `damper` or `bumper`, as `meta.pins` gives each pin's name
/// beside its normals), the meta's last key and only on a run with one, so
/// every other run's meta is as it was.
fn forces_meta(sol: &Solver) -> Option<(String, Json)> {
    has_force(sol).then(|| {
        (
            "forces".to_string(),
            Json::Array(
                sol.model
                    .forces
                    .iter()
                    .map(|f| {
                        Json::Object(vec![
                            ("name".into(), Json::Str(f.name.clone())),
                            ("kind".into(), Json::Str(force_kind(&f.law).into())),
                        ])
                    })
                    .collect(),
            ),
        )
    })
}

/// A force law's kind as the scene names it (rung AD.5): `meta.forces`'s
/// `kind`, and the events' and the design check's word for it.
#[must_use]
pub fn force_kind(law: &crate::model::PairLaw) -> &'static str {
    match law {
        crate::model::PairLaw::Magnet(_) => "magnet",
        crate::model::PairLaw::Damper { .. } => "damper",
        crate::model::PairLaw::Bumper { .. } => "bumper",
    }
}

/// `meta.coords` (rung AC.7): each coordinate's name, `body:coordinate`, the coordinate's
/// [`Joint::coord_names`](involve_geom::pose::Joint::coord_names) entry (a ball's `B:rx`,
/// `B:ry`, `B:rz`; a slide's `S:travel`, a hinge's `H:angle`), in coordinate order; None on a
/// model whose every body has one coordinate or none, which writes no `coords`.
pub(crate) fn meta_coord_names(md: &crate::model::Model) -> Option<Vec<String>> {
    if !md.bodies.iter().any(|b| b.frame.joint.n() > 1) {
        return None;
    }
    Some(
        md.dofs
            .iter()
            .enumerate()
            .map(|(i, &bi)| {
                let b = &md.bodies[bi];
                let k = i - b.frame.coords.start;
                format!(
                    "{}:{}",
                    b.name,
                    b.frame.joint.coord_names().get(k).copied().unwrap_or("")
                )
            })
            .collect(),
    )
}

/// `meta.friction`: each joint friction row's name, `body|parent` (the `parent` its entry
/// names for a body on the world, empty for the world or a chained body), and a joint of more
/// than one coordinate's row `body:coordinate|` (rung AC.6: a ball's three rows `B:rx|`,
/// `B:ry|`, `B:rz|`; on its joint against its parent, as a chained body's row is `body|`).
pub(crate) fn meta_friction_names(md: &crate::model::Model) -> Vec<String> {
    md.fric
        .iter()
        .map(|f| {
            let b = &md.bodies[f.body];
            match f.coord {
                Some(k) => format!(
                    "{}:{}|",
                    b.name,
                    b.frame.joint.coord_names().get(k).copied().unwrap_or("")
                ),
                None => format!(
                    "{}|{}",
                    b.name,
                    f.parent.map_or("", |p| md.bodies[p].name.as_str())
                ),
            }
        })
        .collect()
}
