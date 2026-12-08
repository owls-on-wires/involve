//! The ladder harness (goal-v1.4.0's item 4, rung C.4a): cases with known
//! answers, run by the binary, each case's error held against a tolerance
//! derived from the method and the step, in tiers the rest of the suite
//! lacks.  It is what a new capability's cases plug into (springs next).
//!
//! A case is a folder `tests/ladders/<name>/` holding `scene.json` (boxes
//! and cords, no meshes: the whole harness runs in the fast tier, under 30
//! s) and `flags` (the `involve run` flags, one line), and a value in
//! [`CASES`] implementing [`Case`]:
//!
//! - `name`: the folder;
//! - `tier`: which tier runs it ([`Tier`]);
//! - `derive(scene, h)`: the derivation, each quantity's expected value
//!   computed from the scene's own numbers (read back from `scene.json`,
//!   never typed) at the step h, with its tolerance derived from the
//!   method's order and the step, the derivation written in the function's
//!   doc;
//! - `read(run)`: the reader, the same quantities from what the run wrote,
//!   in the same order.
//!
//! An invariance case needs neither `derive` nor `read`: its expectation is
//! its own run, the transform undone, and its tolerance comes from the
//! solve's residual (below).  A static case's `derive` is an equilibrium,
//! at the step only because its tolerance names the step's damper share.  Every folder must have its case and every case
//! its folder, so a scene cannot sit unrun.
//!
//! The tiers:
//!
//! - [`Tier::Convergence`]: the case runs at its scene's step h, at h / 2
//!   and at h / 4 (`tendons.settings.step` rewritten, nothing else), each
//!   quantity is held to its closed form within its tolerance at that
//!   step, and the ratio of successive errors err(h) / err(h/2) and
//!   err(h/2) / err(h/4) is held within [`ORDER_BAND`] of 2: backward Euler
//!   is first order, so its error is C h + D h^2 + ..., and the ratio is 2
//!   (1 + D h / (2 C)) to first order in h.  The band is set before
//!   measuring at 2 +- 10 %: every case below derives D h / C at its
//!   coarsest step as at most a few hundredths (the hang's decay -2 h
//!   sigma, about -0.013, to leading order in sigma / `omega_d`; its period
//!   h `omega_d`^2 / (3 sigma), about 0.051; the capstan's travel, whose
//!   acceleration is constant, none: the error is exactly a h t / 2), so a ratio off 2 by more than 10 % is a change of
//!   order, not of constant.  A case whose error is not the step's (a model
//!   error, a transient, a measurement's own) would show here as a ratio
//!   off 2; each case says what else enters its error and how small it is.
//!   The case is also run once at h moved by the invariance tier's third
//!   motion (turned and translated): its derivation on the moved scene must
//!   equal the scene's own to [`MOVED_DERIVATION`], and the moved run must
//!   meet it within the step's tolerance, so a derivation that reads a
//!   body-frame quantity as a world one fails (C.4b).
//! - [`Tier::Static`] (rung E.1, 1.6.0): an equilibrium, whose answer the
//!   step does not move, so its error is the solve's and a ratio of errors
//!   has nothing to hold.  The case runs once at its scene's step, long
//!   enough to settle, and each quantity is held to its derivation within
//!   `newton_tol` (the momentum row's acceptance) plus what is left of the
//!   release's transient at the frame read; the derivation bounds that by
//!   backward Euler's own decay a step, |1 - h lambda|^-1, and asserts it
//!   is under a tenth of `newton_tol`, so a case that has not settled
//!   fails its derivation rather than passing by a loose tolerance.  It is
//!   also run moved, its derivation equal to the scene's own to
//!   [`MOVED_DERIVATION`] (of the value, or of the tolerance for a
//!   quantity whose value is zero, a balance) and the moved run meeting it.
//! - [`Tier::Invariance`]: the case runs as written, then translated,
//!   rotated, and translated and rotated together (a rigid motion of the
//!   world: every body's `position`, `quaternion` and joint `axis`, gravity
//!   and each row of a load's force table, which is in the world frame
//!   (`docs/scene-format.md`, "scenario.loads[]"); a node's point and axis
//!   and a load's point are in their body's frame and move with it; any
//!   other field the motion meets fails the case, so a scene is never
//!   compared half moved; a body's `com` and `inertia` are in its frame and
//!   move with its `quaternion`), and every frame of the transformed runs,
//!   the transform undone (tendon.npz's arrays, and trajectory.npz's `X`,
//!   `V`, `x`, `Q` turned back by the motion's inverse with q and -q one
//!   turn, `W`, `angle` and `reaction`: rung E.1 added the last four for the
//!   hinge), equals the run as written within a tolerance derived
//!   from the scene's `newton_tol` (the scene's, else the binary's default
//!   read from `involve limits --json`); and the case run twice writes its
//!   four files identical to the byte, summary.md's wall time and route
//!   checks' CPU seconds aside (determinism: the suite's one check of it
//!   since C.4b removed `calibrations.rs`'s in-process twin,
//!   `runs_are_deterministic`, which compared two runs' q, tension, s,
//!   energy and counters to the bit on a hang and a seated stop).
//!   A rescale in units (mm for m) waits on a scene field for units: the
//!   format is SI throughout (`docs/scene-format.md`, "Units are SI
//!   throughout") and goal-v1.4.0's rule 2 forbids a new field this batch.
//! - [`Tier::Energy`] (C.4b): the case is walked like every run (below) and
//!   each account its scene lets it derive from the state is held to the
//!   record at every frame ([`Books`]).  Beside the tiers, every ladder
//!   case, every docs example (both fast tier) and every golden run (full
//!   tier) is walked: run at its step h and at h / 2 (h / 2 and h / 4 for
//!   a run in [`FINE`]), and held at every frame to the energy bound and to
//!   its own record.
//!
//! The energy bound (rung C.4b, 1.4.0; the derivation below was written
//! before the measurement, and the 1.4.0 section of `CHANGELOG.md`,
//! "Energy", gives the bound it led to).  Backward Euler takes `D_n` = 1/2
//! dv^T M dv plus the cords' elastic energy's Bregman gap each step, never
//! negative and in no account, so it shows as `balance`; to first order it
//! is h times an integral of the motion's 1/2 a^T M a + 1/2 v^T K v, a share
//! of the energy of about h w^2 T on a mode of frequency w.  That share
//! depends on the motion, so no c h S (S the energy scale) is both true and
//! tight; what holds on every run is that the step's part is first order.
//! So with B(h, t) = C h + D h^2 + B0 at a frame, B0 what does not move with
//! the step (a booking fault, a stop's catch), the walk takes R = 2 B(h/2) -
//! B(h) = B0 - D h^2 / 2 and holds |R| <= [`RHO`] |B(h)| + F + K, where:
//! [`RHO`] = `ORDER_BAND` / (2 (1 - `ORDER_BAND`)) bounds the second-order
//! term while |D h / C| <= `ORDER_BAND`; F, the floor, is `newton_tol` times
//! the travel so far plus `FLOOR_ULPS` eps n S plus the cords' strain
//! rounding (`EA` |e| eps L a segment), for the run at h and twice for the
//! run at h / 2; K is a stop's catch, at each engagement the kinetic energy
//! of the bodies the stop's push reaches the frame before plus the work
//! gravity and the loads did on them over the frame, the sum cut to `in` +
//! `start` ([`catches`], C.5), for a run named in [`CATCHES`] only, and a
//! given motion's corners (C.4c), 1/2 dv^T M dv at
//! each jump of a velocity the scene gives, derived from the scene
//! ([`corners`]), for a run named in [`CORNERS`] only, with the same
//! weights.  A run named in [`FINE`] is walked at h / 2 and h / 4 instead
//! (C.4c: mk2's motor runs, whose duty ramp the scene's step does not
//! resolve), R = 2 B(h/4) - B(h/2), the bound the same.  Each run is also
//! held to its record: `balance` = in - (kinetic + elastic - start) -
//! (node + damp + slide) within 8 eps of the largest term, `start` constant
//! and kinetic + elastic at frame 0, node and damp never below zero, slide
//! not below minus the floor, and summary.md's energy line the last frame's
//! as it prints it.  A frame outside the bound is
//! a finding, named in [`ENERGY_FINDINGS`] with the run, the frames and its
//! reason (C.5: the run's other frames and its records still held), and
//! `energy_findings_hold`, `#[ignore]`d, holds those frames to the bound.
//!
//! The invariance tolerance.  A step is accepted with every residual under
//! `newton_tol` (N), so a solve is exact only to a force of that size.  On
//! a body of mass m over a step h that is a velocity of `newton_tol` h / m
//! a step, and over the run's T / h steps at most T `newton_tol` / m when
//! nothing amplifies it (these cases are damped and slip; nothing chaotic);
//! a cord's own row is exact to a stretch of `newton_tol` L / `EA` (L the
//! longest segment, `EA` the least), a velocity of that over h.  So, with
//! m the least mass that moves:
//!
//! - velocity: dv = T `newton_tol` / m + `newton_tol` L / (`EA` h);
//! - position (a coordinate, a slide, a length, a body's or a cord point's
//!   place): dq = T dv + `newton_tol` L / `EA`;
//! - tension: dT = `newton_tol` + k dq, k the stiffest segment's, `EA` /
//!   L0 (1 + `damping` / h) (its rest length L0, its damper's pull at the
//!   step);
//! - a node's turn theta: dq / r, r the least wrap radius.
//!
//! A hinge (rung E.1, on the world): its momentum row is a torque, exact to
//! `newton_tol` N m, so with I its inertia about its axis (the body's
//! `inertia`, about its centre of mass in its frame, turned onto the axis,
//! plus m d^2 for its centre d off the axis), r its cords' least moment arm
//! about the axis over the run (a stretch delta turns it delta / r) and R
//! the farthest point it carries from the axis (its centre or a cord's
//! node):
//!
//! - its rate dw = T `newton_tol` / I + `newton_tol` L / (`EA` h r), which
//!   also bounds every body's `W`;
//! - its angle dth = T dw + `newton_tol` L / (`EA` r), which bounds `angle`
//!   and, halved, each component of `Q` (a turn of dth moves a unit
//!   quaternion by 2 sin(dth / 4) <= dth / 2), plus [`QUAT_ROUND`] for the
//!   rounding of the moved quaternion and of undoing it;
//! - its points: velocity R dw and position R dth, taken into dv and dq
//!   where larger than the slides', so the tension's bound sees them too.
//!
//! `reaction` (the particle solver's, zero in the tendon mode) is held to
//! the tension's bound: a force.
//!
//! These are bounds, loose by design: the transformed runs differ from the
//! run as written by the rounding of the rotated geometry, and the measured
//! differences are orders of magnitude inside them (at most 1.7e-14 m and
//! 7.1e-11 N against bounds of 4.8e-9 m and 1.1e-3 N or more: the 1.4.0
//! section of `CHANGELOG.md`, "Invariance").
//!
//! Prior art.  The runner and the readers are `common/mod.rs`'s, which
//! `level_t.rs` and `level_5.rs` use (`read_run`: tendon.npz's arrays and
//! meta, events.csv, summary.md's counts; the scene's JSON helpers); this
//! file runs the binary itself rather than through `run_scenes` because it
//! keeps the four files' bytes for the determinism check and reads
//! trajectory.npz too, as `docs_examples.rs` does with `Npz`.  What
//! differs: `level_t.rs` holds each answer to a fixed share (0.1 %) at one
//! step and asks whether its derivation equals a frozen figure; here the
//! tolerance is the method's error at the step and the step is varied, so
//! a case cannot pass by a tolerance loosened until backward Euler's
//! damping fits.  The capstan's derivation is `level_t.rs`'s
//! (`capstan_expect`, `tangent_turn`, copied: that file is not this rung's
//! to change), with the wrap's centre and axis taken into the world by the
//! post's position and quaternion (C.4b), which `level_t.rs`'s scenes,
//! posts at the origin unturned, never needed.
//!
//! The table on stdout (`cargo test -p involve --test ladders --
//! --nocapture`) has a row per quantity: case, quantity, expected, got,
//! error, tolerance, pass.  Telemetry: with `INVOLVE_LADDERS_TELEMETRY`
//! naming a file, one JSON line a run is appended to it (`t`, `name`,
//! `kind`, `value`: the case, the variant, the run's wall time, its steps,
//! halvings and Newton iterations, and its rows' errors).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]
#![expect(
    clippy::cast_precision_loss,
    reason = "a test's counts and indices, well inside each type's range"
)]

mod common;

use std::collections::BTreeMap;
use std::f64::consts::PI;
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use common::{
    Run, add, arr, body, cable0, cross, dot, mu, norm, num, obj, path, read_json, read_run, scale,
    st, sub, v3,
};
use involve_scene::json::{DumpOptions, Json, dumps, loads};

const BIN: &str = env!("CARGO_BIN_EXE_involve");

/// The ratio of successive errors at h, h / 2, h / 4 is held within this of
/// 2 (first order); the module's doc says why 10 %.
const ORDER_BAND: f64 = 0.2;

/// A derivation on the moved scene equals the scene's own to this share of
/// its value.  Moving the geometry rounds each coordinate to a few units of
/// `f64::EPSILON` (2.2e-16); a derivation's few dozen operations after it
/// (a tangent construction, `acos`, `exp`, a converging fixed point) carry
/// that at most some hundreds of times, so 1e4 epsilons (2.2e-12) is a
/// bound with margin, while a body-frame point read as a world one moves a
/// wrap angle by a share of order one.
const MOVED_DERIVATION: f64 = 1e4 * f64::EPSILON;

/// The tiers (the module's doc).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tier {
    /// Run at h, h / 2, h / 4 against a closed form, the error first order.
    Convergence,
    /// The same trajectory under a rigid motion of the world, and the same
    /// bytes run twice.
    Invariance,
    /// The energy record's balance within the bound [`energy_bound`] states
    /// at every frame, and each account the case books derived from the
    /// run's state.
    Energy,
    /// Run at h once, settled, against an equilibrium: no ratio (rung E.1).
    Static,
}

/// One quantity a case derives: its name, its closed-form value and its
/// tolerance, both at the step the case was derived for.
struct Expected {
    quantity: &'static str,
    value: f64,
    tol: f64,
}

/// A ladder case (the module's doc): a folder under `tests/ladders/`, a
/// tier, and for a convergence case its derivation and its reader.
trait Case: Sync {
    /// The folder's name under `tests/ladders/`.
    fn name(&self) -> &'static str;
    /// The tiers that run it: one, or (rung E.2) several, as the spring's
    /// preloaded equilibrium is held static, compared moved in the
    /// invariance tier and its accounts held in the energy tier, and its
    /// slip is a convergence case whose friction's work the energy tier
    /// books.
    fn tiers(&self) -> &'static [Tier];
    /// The dissipations the energy tier holds the case to booking ([`books`]):
    /// every one for the cords' cases, which have a via, a damper and a rough
    /// slide; a spring case (rung E.2) the ones its scene has, its damper's
    /// (`damp`), its slide's friction (`slide`), or none.
    fn dissipations(&self) -> &'static [&'static str] {
        &["node", "damp", "slide"]
    }
    /// A convergence case whose every answer the step does not move (rung
    /// K.1, the bunch): every body fixed or driven and its free coordinates
    /// massless (a runner's), so backward Euler meets each friction lock and
    /// each static balance exactly at any step and err(h) / err(h/2) would be
    /// a ratio of roundings.  The tier holds such a case's quantities at h,
    /// h / 2 and h / 4 as every case's, and in place of the ratio that the
    /// three errors agree within the quantity's tolerance.  No other case is.
    fn step_free(&self) -> bool {
        false
    }
    /// Whether the quantity named `quantity` (a row of [`Case::derive`]) is
    /// step-free (rung W.1, 1.13.0): the case's [`Case::step_free`] for
    /// every quantity, but where one case holds a step-free answer beside a
    /// first-order one, as the crank-slider does under the owner's ruling 5
    /// (a) of goal-v1.13.0 (its slider's place exact at every step end, the
    /// loop closed there to the solve's tolerance; its pin's reaction a
    /// backward difference of those places, first order: W.0-derive's
    /// section 6 and finding F1').
    fn step_free_quantity(&self, _quantity: &str) -> bool {
        self.step_free()
    }
    /// Each quantity's expected value from the scene at step `h`, with its
    /// tolerance there.  An invariance case has none.
    fn derive(&self, _scene: &Json, _h: f64) -> Vec<Expected> {
        Vec::new()
    }
    /// The same quantities, in the same order, read from the run.
    fn read(&self, _run: &Out) -> Vec<f64> {
        Vec::new()
    }
    /// A loss row's work the energy tier holds the record's `slide` to at
    /// every frame (rung U.4, the coupling's loss: [`books`]), (expected,
    /// tolerance) at time `t` of a run at step `h` of `scene`; None for a
    /// case that derives none.
    fn slide_work(&self, _scene: &Json, _h: f64, _t: f64) -> Option<(f64, f64)> {
        None
    }
}

/// Every case.  A folder under `tests/ladders/` without one here fails.
const CASES: &[&dyn Case] = &[
    &DampedHang,
    &CapstanSlip,
    &Rigid("tackle"),
    &Rigid("post_wrap"),
    &Rigid("loaded_wrap"),
    &Books("damped_catch"),
    &Books("friction_tackle"),
    &StaticIncline,
    &Rigid("hinge_lever"),
    &SpringPreload,
    &SpringRing,
    &SpringCord,
    &SpringStop,
    &SpringSlip,
    &FrictionHandover,
    &ChainCatch,
    &HandoverCorner,
    // rung J.2 (1.9.0): the twisted segment's four, committed red; rung J.3 runs them
    &TwistStatics,
    &TwistStroke,
    &TwistActuator,
    &TwistSwing,
    // rung K.1 (1.10.0): the runner's three, committed red and not on RED (the rung's pass line:
    // every_ladder_case_holds failed on them until the reader and the model read them); out of the
    // energy walk until they ran (K.1's REFUSED, emptied at K.4 and removed at Q.2)
    &SleeveFriction,
    &SleeveBunch,
    &SleeveStrings,
    // rung Q.1 (1.11.0): the maker's mechanisms that run today (Q.0's catalogue, rows 1, 2, 3, 36
    // and 41)
    &DrawerSlide,
    &WinchStall,
    &CounterweightLid,
    &PendulumDrag,
    &GimbalAngles,
    // rung Q.2 (1.11.0): the coupling's four, on RED (Q.0's rows 13 to 16); rung U.1 (1.12.0):
    // renamed into goal-v1.12.0's fields and tiers (the rack, the backlash, the hoist, the worm),
    // and three added (the arm, the back-drive, the train), all seven on RED
    &CouplingRack,
    &CouplingBacklash,
    &CouplingArm,
    &CouplingHoist,
    &CouplingWorm,
    &CouplingBackdrive,
    &CouplingTrain,
    // rung Q.3 (1.11.0): the closed loop's five, on RED (Q.0's rows 17 to 21); rung W.1 (1.13.0):
    // rewritten into goal-v1.13.0's fields and W.0's tiers, still on RED
    &FourBar,
    &CrankSlider,
    &Parallelogram,
    &ScissorLift,
    &ToggleClamp,
    // rung Q.4 (1.11.0): the screw joint's two and the torsion spring's two, on RED (Q.0's rows 22
    // to 25); rung X.1 (1.14.0): rewritten into goal-v1.14.0's fields on X.0's derivation (the
    // screw's two renamed screw_lift and screw_lock) and the lid's swing added, all five on RED;
    // rung X.3 turned the screw's two green, rung X.4 the torsion spring's three
    &ScrewLift,
    &ScrewLock,
    &TorsionLid,
    &LivingHinge,
    &TorsionSwing,
    // rung Q.5 (1.11.0): contact between patches' five, on RED (Q.0's rows 26 to 30), the snap-fit
    // waiting for the torsion spring's `flexure` too; rung Y.1 (1.15.0): renamed contact_* and
    // rewritten into goal-v1.15.0's fields on Y.0's derivation (the lever's split into its hold and
    // its drag, six), the snap-fit's beam 1.14.0's joint spring, all six on RED
    &ContactLeverHold,
    &ContactLeverDrag,
    &ContactPinSlot,
    // rung Y.3: the journal split from the pin's case, on RED until the contacts' friction
    &ContactJournal,
    &ContactLatch,
    &ContactDetent,
    &ContactSnap,
    // rung Q.6 (1.11.0): a law between two coordinates' four and the belt's two, on RED (Q.0's rows
    // 31 to 34, 38 and 39); rung Z.1 (1.16.0): the law's four rewritten into goal-v1.16.0's fields
    // on Z.0's derivation and the wedge added, all five on RED
    &CamLift,
    &CamLiftoff,
    &RatchetHold,
    // rung Z.8: an escapement-like catch, a pallet lifted to let its wheel go one tooth a lift
    &EscapementCatch,
    &RatchetClicks("ratchet_clicks"),
    // rung Z.4: the clicks again at a tenth of the output rate, counted at the step
    &RatchetClicks("ratchet_clicks_tenth"),
    // rung Z.4, attempt 2: the clicks again with friction at the pawl's tip (the first verify's
    // defect 1: a law with friction on a hinge-hinge ratchet stopped at its first landing)
    &RatchetClicks("ratchet_clicks_mu"),
    &LawWedge("law_wedge"),
    // rung Z.3: the wedge without friction, law_wedge's mu = 0 quantity
    &LawWedge("law_wedge_smooth"),
    // rung Z.4: two wedges left to themselves, one self-locking under atan(mu), one driven back
    &LawWedgeLock,
    &BeltRatio,
    &BeltSlip,
    // rung AB.1 (1.18.0): goal-v1.18.0's third belt case, the tensioner's slip torque
    // (AB.0-derive's section 6.3), on RED with the two above
    &BeltTensioner,
    // rung Q.7 (1.11.0): joint reactions' two (the chain running, its read waiting for
    // reaction_force; the pin's friction refused), a joint of more than one axis' two and a force
    // law's two, on RED (Q.0's rows 35, 37, 40, 42, 43 and 44)
    &ChainReactions,
    &PinFriction,
    // rung AA.1 (1.17.0): goal-v1.17.0's pendulum on a chained pin and the world-joint bodies'
    // reactions, on RED (AA.0-derive's section 6.2, the batch's item 4's third case)
    &ChainPendulum,
    &WorldReactions,
    &ConicalPendulum,
    &FreeDrop,
    // rung AC.1 (1.19.0): goal-v1.19.0's item 3's gimbal on one universal joint and its dropped
    // part, on RED with the two above (AC.0-derive's sections 8.2 and 8.3)
    &Gimbal,
    &DroppedPart,
    // rung AC.10: the ladder's first cylindrical joint, a spun shaft settling as static_incline's
    // weight does (docs/mechanisms.md's row for the kind)
    &SpunShaft,
    &MagnetLatch,
    &DamperTerminal,
    // rung AD.1 (1.20.0): goal-v1.20.0's third force law's case, a part dropped onto a bumper
    // (the owner's ruling 9; AD.0-derive's section 4.3), on RED with the two above
    &BumperSettle,
];

// -- a run ---------------------------------------------------------------------------------------------

/// What one run wrote: `common`'s reading of it, trajectory.npz's arrays,
/// the four files' bytes.
struct Out {
    run: Run,
    /// trajectory.npz's f64 arrays by name, with their shapes.
    traj: BTreeMap<String, (Vec<usize>, Vec<f64>)>,
    /// tendon.npz, trajectory.npz, events.csv as written, and summary.md
    /// with what a run cannot repeat masked ([`masked`]).
    bytes: Vec<(&'static str, Vec<u8>)>,
}

// `Out::array` (rung Q.7), trajectory.npz's array by name failing on one not written, went at
// rung AA.4 with its last reader, pin_friction's reaction, which tendon.npz's `reaction_force`
// gives ([`reaction`], failing "tendon.npz has no {array}" in the same way)

/// summary.md with what a run cannot repeat masked: the wall time and the
/// route checks' CPU seconds (`outputs.rs`'s `masked`, copied, less the
/// scene's path: both runs read the one file).
fn masked(text: &str) -> String {
    text.lines()
        .map(|l| {
            if l.starts_with("- wall time ") {
                "- wall time *".to_string()
            } else if let (true, Some(i)) = (l.starts_with("- route checks: "), l.find(" (")) {
                format!("{} (* CPU)", &l[..i])
            } else {
                l.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

const FILES: [&str; 4] = ["tendon.npz", "trajectory.npz", "events.csv", "summary.md"];

/// `involve run SCENE --out DIR FLAGS`, read back, the folder removed.
fn run(scene: &Path, flags: &[String], tag: &str) -> Out {
    let out = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), &format!("ladders-{tag}"));
    let t0 = Instant::now();
    let o = Command::new(BIN)
        .arg("run")
        .arg(scene)
        .arg("--out")
        .arg(&out)
        .args(flags)
        .output()
        .expect("the binary runs");
    let wall = t0.elapsed().as_secs_f64();
    assert!(
        o.status.success(),
        "{tag}: involve run exit {:?}\n{}\n{}",
        o.status.code(),
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
    let read = read_out(scene, &out, wall);
    let _ = std::fs::remove_dir_all(&out);
    read
}

/// What `involve run` wrote into `out`, read back (split from [`run`] at
/// rung Q.7: [`red_check`] reads a `RED` case's run that exits 0).
fn read_out(scene: &Path, out: &Path, wall: f64) -> Out {
    let run = read_run(scene, out, wall);
    let mut z = involve_viewer::npz::Npz::open(&out.join("trajectory.npz")).unwrap();
    let mut traj = BTreeMap::new();
    // rung Q.1: `motor_torque`, the winch's stall
    for n in ["X", "V", "x", "Q", "W", "reaction", "angle", "motor_torque"] {
        let a = z.array(n).unwrap();
        traj.insert(n.to_string(), (a.shape.clone(), a.to_f64().unwrap()));
    }
    let bytes = FILES
        .iter()
        .map(|f| {
            let b = std::fs::read(out.join(f)).unwrap();
            if *f == "summary.md" {
                (*f, masked(&String::from_utf8(b).unwrap()).into_bytes())
            } else {
                (*f, b)
            }
        })
        .collect();
    Out { run, traj, bytes }
}

/// The case's folder.
fn folder(name: &str) -> PathBuf {
    involve_testkit::repo_root()
        .join("tests/ladders")
        .join(name)
}

/// The case's flags, one line, split on blanks.
fn flags(name: &str) -> Vec<String> {
    let p = folder(name).join("flags");
    let t = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    assert_eq!(t.lines().count(), 1, "{}: one line", p.display());
    t.split_whitespace().map(str::to_string).collect()
}

/// A scene written into a scratch folder (a variant of a case's).
fn write_scene(scene: &Json, tag: &str) -> PathBuf {
    let d = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), &format!("ladders-scene-{tag}"));
    let p = d.join("scene.json");
    std::fs::write(&p, dumps(scene, &DumpOptions::scene())).unwrap();
    p
}

/// `v[k0][k1]...`, mutable; a missing key is made, an empty object.
fn path_mut<'a>(v: &'a mut Json, keys: &[&str]) -> &'a mut Json {
    let mut x = v;
    for k in keys {
        let Json::Object(kv) = x else {
            panic!("not an object at {k} (of {keys:?})")
        };
        let i = if let Some(i) = kv.iter().position(|(a, _)| a == k) {
            i
        } else {
            kv.push(((*k).to_string(), Json::Object(Vec::new())));
            kv.len() - 1
        };
        x = &mut kv[i].1;
    }
    x
}

/// A 3-vector as JSON.
fn jv3(a: [f64; 3]) -> Json {
    Json::Array(a.iter().map(|&x| Json::Float(x)).collect())
}

/// The binary's limit `solver.<key>` (`involve limits --json`), read once.
fn limit(key: &str) -> f64 {
    static LIMITS: std::sync::OnceLock<Json> = std::sync::OnceLock::new();
    let j = LIMITS.get_or_init(|| {
        let o = Command::new(BIN)
            .args(["limits", "--json"])
            .output()
            .unwrap();
        assert!(o.status.success(), "involve limits --json");
        loads(&String::from_utf8(o.stdout).unwrap()).unwrap()
    });
    num(path(j, &["solver", key, "value"]))
}

/// The scene's step (`tendons.settings.step`, else the binary's default).
fn step_of(scene: &Json) -> f64 {
    scene
        .get("tendons")
        .and_then(|t| t.get("settings"))
        .and_then(|s| s.get("step"))
        .map_or_else(|| limit("step_default"), num)
}

/// The scene's `newton_tol` (`tendons.settings.newton_tol`, else the
/// binary's default).
fn newton_tol_of(scene: &Json) -> f64 {
    scene
        .get("tendons")
        .and_then(|t| t.get("settings"))
        .and_then(|s| s.get("newton_tol"))
        .map_or_else(|| limit("newton_tol_default"), num)
}

// -- the table -------------------------------------------------------------------------------------------

/// One row of the table.
struct Row {
    case: &'static str,
    quantity: String,
    expected: f64,
    got: f64,
    tol: f64,
}

impl Row {
    fn error(&self) -> f64 {
        self.got - self.expected
    }
    fn pass(&self) -> bool {
        self.error().abs() <= self.tol
    }
}

/// The telemetry's sink: one JSON line an event, `{"t": ..., FIELDS}`, to
/// `INVOLVE_LADDERS_TELEMETRY` when it names a file; nothing otherwise.
fn emit(fields: &str) {
    let Some(p) = std::env::var_os("INVOLVE_LADDERS_TELEMETRY") else {
        return;
    };
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64());
    let line = format!("{{\"t\": {t}, {fields}}}\n");
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(p)
    {
        let _ = f.write_all(line.as_bytes());
    }
}

/// A run's telemetry line: the case, the variant, the run's wall time, its
/// steps, halvings and Newton iterations, and its rows' errors.
fn telemetry(case: &str, variant: &str, out: &Out, rows: &[Row]) {
    let mut errs = String::new();
    for (i, r) in rows.iter().enumerate() {
        let _ = write!(
            errs,
            "{}{{\"quantity\": \"{}\", \"error\": {:e}, \"tol\": {:e}}}",
            if i > 0 { ", " } else { "" },
            r.quantity,
            r.error(),
            r.tol
        );
    }
    emit(&format!(
        "\"name\": \"ladders.run\", \"kind\": \"case\", \"value\": {{\"case\": \"{case}\", \
         \"variant\": \"{variant}\", \"wall\": {}, \"steps\": {}, \"halvings\": {}, \"newton\": {}, \
         \"rows\": [{errs}]}}",
        out.run.wall, out.run.steps, out.run.halvings, out.run.newton
    ));
}

// -- the tiers -------------------------------------------------------------------------------------------

/// The convergence tier: the case at h, h / 2, h / 4, each quantity against
/// its derivation, then the ratios of successive errors against 2.
fn convergence(case: &dyn Case) -> Vec<Row> {
    let name = case.name();
    let dir = folder(name);
    let scene = read_json(&dir.join("scene.json"));
    let fl = flags(name);
    let h0 = step_of(&scene);
    let mut rows = Vec::new();
    let mut errs: Vec<Vec<f64>> = Vec::new();
    for (k, div) in [1.0, 2.0, 4.0].into_iter().enumerate() {
        let h = h0 / div;
        let mut sc = scene.clone();
        *path_mut(&mut sc, &["tendons", "settings", "step"]) = Json::Float(h);
        let p = write_scene(&sc, &format!("{name}-{k}"));
        let out = run(&p, &fl, &format!("{name}-{k}"));
        let _ = std::fs::remove_dir_all(p.parent().unwrap());
        assert!(
            (out.run.meta.get("step").map_or(f64::NAN, num) - h).abs() <= 1e-15 * h,
            "{name}: the run's step is not {h}"
        );
        let ex = case.derive(&out.run.scene, h);
        let got = case.read(&out);
        assert_eq!(
            ex.len(),
            got.len(),
            "{name}: derive and read disagree on the quantities"
        );
        let mine: Vec<Row> = ex
            .iter()
            .zip(&got)
            .map(|(e, g)| Row {
                case: case.name(),
                quantity: format!("{} at h/{div}", e.quantity),
                expected: e.value,
                got: *g,
                tol: e.tol,
            })
            .collect();
        telemetry(name, &format!("h/{div}"), &out, &mine);
        errs.push(mine.iter().map(Row::error).collect());
        rows.extend(mine);
    }
    // the case moved (C.4b, after C.4a's verifier's fault 2): the scene under
    // the rigid motion the invariance tier uses, run at h; its derivation must
    // give what the scene's own gives, to the rounding of the moved geometry
    // ([`MOVED_DERIVATION`]), and its run must meet that derivation within
    // the step's tolerance.  A derivation that read a body-frame quantity as
    // a world one would give another value here.
    let m = motions()[2];
    let tag = format!("{name}-moved");
    let p = write_scene(&moved(&scene, &m), &tag);
    let out = run(&p, &fl, &tag);
    let _ = std::fs::remove_dir_all(p.parent().unwrap());
    let (ex0, exm, got) = (
        case.derive(&scene, h0),
        case.derive(&out.run.scene, h0),
        case.read(&out),
    );
    let mut mine = Vec::new();
    for ((e0, em), g) in ex0.iter().zip(&exm).zip(&got) {
        // a quantity whose value is zero (the spring's slip sticks at its rest point, rung E.2)
        // has its derivation's rounding against the tolerance's scale instead, as the static
        // tier's balance has
        mine.push(Row {
            case: case.name(),
            quantity: format!("{}: derivation of {}", m.label, e0.quantity),
            expected: e0.value,
            got: em.value,
            tol: MOVED_DERIVATION * e0.value.abs().max(e0.tol),
        });
        mine.push(Row {
            case: case.name(),
            quantity: format!("{}: {} at h/1", m.label, em.quantity),
            expected: em.value,
            got: *g,
            tol: em.tol,
        });
    }
    telemetry(name, m.label, &out, &mine);
    rows.extend(mine);
    let quantities: Vec<&str> = ex0.iter().map(|e| e.quantity).collect();
    for (i, q) in quantities.iter().enumerate() {
        if case.step_free_quantity(q) {
            // rung K.1: the step does not move the answer ([`Case::step_free`]), so the three
            // errors agree within its tolerance, not in a ratio (rung W.1: a quantity's, where a
            // case holds both kinds, [`Case::step_free_quantity`])
            let e: Vec<f64> = errs.iter().map(|x| x[i]).collect();
            step_free_ratios(name, q, &e);
            rows.push(Row {
                case: case.name(),
                quantity: format!("{q}: the same at h, h/2 and h/4 (step-free)"),
                expected: 0.0,
                got: e.iter().copied().fold(f64::NEG_INFINITY, f64::max)
                    - e.iter().copied().fold(f64::INFINITY, f64::min),
                tol: ex0[i].tol,
            });
            continue;
        }
        for (a, b, label) in [(0, 1, "h / (h/2)"), (1, 2, "(h/2) / (h/4)")] {
            rows.push(Row {
                case: case.name(),
                quantity: format!("{q}: error ratio {label}"),
                expected: 2.0,
                got: errs[a][i] / errs[b][i],
                tol: ORDER_BAND,
            });
        }
    }
    rows
}

/// Rung K.5: a step-free quantity's errors at h, h / 2 and h / 4 and their
/// ratios, printed for the record: a step-free answer's error is the solve's
/// rounding and the node drag's rate bias, the same at every step, so its
/// ratio is not 2.  The owner's ruling of 2026-12-01 (option (a)): the bunch
/// is held by K.1's step-free rows (the three errors agree within each
/// quantity's tolerance), no ratio applies to it, and these prints stay.
fn step_free_ratios(name: &str, q: &str, e: &[f64]) {
    println!(
        "{name} step-free: {q}: errors at h, h/2, h/4 {:.3e} {:.3e} {:.3e}, ratios {:.4} {:.4}",
        e[0],
        e[1],
        e[2],
        e[0] / e[1],
        e[1] / e[2]
    );
}

/// The static tier (rung E.1): the case at its scene's step, once, each
/// quantity against its derivation (an equilibrium, so no ratio: the error
/// is the solve's, `newton_tol`, and the transient left, not the step's);
/// then moved, as the convergence tier moves a case, its derivation equal
/// to the scene's own and its run meeting it.
fn statics(case: &dyn Case) -> Vec<Row> {
    let name = case.name();
    let dir = folder(name);
    let scene_path = dir.join("scene.json");
    let scene = read_json(&scene_path);
    let fl = flags(name);
    let h = step_of(&scene);
    let out = run(&scene_path, &fl, &format!("{name}-h"));
    let ex = case.derive(&out.run.scene, h);
    let got = case.read(&out);
    assert_eq!(
        ex.len(),
        got.len(),
        "{name}: derive and read disagree on the quantities"
    );
    let mut rows: Vec<Row> = ex
        .iter()
        .zip(&got)
        .map(|(e, g)| Row {
            case: case.name(),
            quantity: e.quantity.to_string(),
            expected: e.value,
            got: *g,
            tol: e.tol,
        })
        .collect();
    telemetry(name, "h/1", &out, &rows);
    let m = motions()[2];
    let tag = format!("{name}-moved");
    let p = write_scene(&moved(&scene, &m), &tag);
    let out = run(&p, &fl, &tag);
    let _ = std::fs::remove_dir_all(p.parent().unwrap());
    let (exm, got) = (case.derive(&out.run.scene, h), case.read(&out));
    let mut mine = Vec::new();
    for ((e0, em), g) in ex.iter().zip(&exm).zip(&got) {
        // a quantity whose value is zero (a balance) has its derivation's
        // rounding against the tolerance's scale instead
        mine.push(Row {
            case: case.name(),
            quantity: format!("{}: derivation of {}", m.label, e0.quantity),
            expected: e0.value,
            got: em.value,
            tol: MOVED_DERIVATION * e0.value.abs().max(e0.tol),
        });
        mine.push(Row {
            case: case.name(),
            quantity: format!("{}: {}", m.label, em.quantity),
            expected: em.value,
            got: *g,
            tol: em.tol,
        });
    }
    telemetry(name, m.label, &out, &mine);
    rows.extend(mine);
    rows
}

/// A rigid motion: x -> R x + t, R the unit quaternion `r` (x, y, z, w).
#[derive(Clone, Copy)]
struct Motion {
    label: &'static str,
    r: [f64; 4],
    t: [f64; 3],
}

/// The quaternion product a b (x, y, z, w).
fn qmul(a: [f64; 4], b: [f64; 4]) -> [f64; 4] {
    let (av, bv) = ([a[0], a[1], a[2]], [b[0], b[1], b[2]]);
    let v = add(add(scale(a[3], bv), scale(b[3], av)), cross(av, bv));
    [v[0], v[1], v[2], a[3] * b[3] - dot(av, bv)]
}

/// The vector v turned by the unit quaternion q.
fn qrot(q: [f64; 4], v: [f64; 3]) -> [f64; 3] {
    let u = [q[0], q[1], q[2]];
    let t = scale(2.0, cross(u, v));
    add(add(v, scale(q[3], t)), cross(u, t))
}

/// The inverse of a unit quaternion.
fn qinv(q: [f64; 4]) -> [f64; 4] {
    [-q[0], -q[1], -q[2], q[3]]
}

impl Motion {
    fn point(&self, p: [f64; 3]) -> [f64; 3] {
        add(qrot(self.r, p), self.t)
    }
    fn undo_point(&self, p: [f64; 3]) -> [f64; 3] {
        qrot(qinv(self.r), sub(p, self.t))
    }
    fn undo_vector(&self, v: [f64; 3]) -> [f64; 3] {
        qrot(qinv(self.r), v)
    }
}

/// The three motions: a translation, a turn about an oblique axis through
/// the origin, and the two together.
fn motions() -> [Motion; 3] {
    let axis = [1.0, 2.0, 3.0];
    let half: f64 = 0.7 / 2.0; // a 0.7 rad turn
    let a = scale(half.sin() / norm(axis), axis);
    let r = [a[0], a[1], a[2], half.cos()];
    let id = [0.0, 0.0, 0.0, 1.0];
    let t = [0.31, -0.47, 0.83];
    [
        Motion {
            label: "translated",
            r: id,
            t,
        },
        Motion {
            label: "rotated",
            r,
            t: [0.0; 3],
        },
        Motion {
            label: "rotated and translated",
            r,
            t,
        },
    ]
}

/// The scene moved by `m`: every world-frame field the cases have.  A field
/// in the world frame this does not move fails, so a case cannot be
/// compared with half its scene moved.
#[expect(
    clippy::too_many_lines,
    reason = "one walk over the scene's fields, each world-frame one moved where it stands"
)]
fn moved(scene: &Json, m: &Motion) -> Json {
    let mut sc = scene.clone();
    let Json::Object(top) = &mut sc else {
        panic!("a scene is an object")
    };
    for (k, v) in top.iter_mut() {
        match k.as_str() {
            // a drive (rung G.1's motor) acts on its joint's own coordinate, which a rigid motion
            // of the world leaves as it is
            "involve_scene" | "friction" | "solver" | "mesh_deflection" | "drives" => {}
            // the tendon section is in the bodies' frames (a node's point and axis) but for a
            // spring on the world (rung E.2): its `point_b`, with no `body_b` (and no `joint`), is
            // a world point
            "tendons" => {
                let Some(Json::Array(sps)) = v.get("springs").cloned() else {
                    continue;
                };
                let sps: Vec<Json> = sps
                    .into_iter()
                    .map(|mut sp| {
                        // a spring on a joint (rung X.4) acts on its body's own coordinate, which a
                        // rigid motion of the world leaves as it is: it has no point
                        if sp.get("body_b").is_none() && sp.get("joint").is_none() {
                            let p = m.point(v3(path(&sp, &["point_b"])));
                            *path_mut(&mut sp, &["point_b"]) = jv3(p);
                        }
                        sp
                    })
                    .collect();
                *path_mut(v, &["springs"]) = Json::Array(sps);
            }
            "bodies" => {
                let Json::Array(bs) = v else { panic!("bodies") };
                for b in bs {
                    let Json::Object(kv) = b else {
                        panic!("a body")
                    };
                    let has_q = kv.iter().any(|(a, _)| a == "quaternion");
                    for (bk, bv) in kv.iter_mut() {
                        match bk.as_str() {
                            // a body's `parent` is a name (rung Q.1's gimbal: its pose and axis are
                            // given in the world at the scene's pose, so they move as any body's)
                            // a screw's `pitch` (m a turn) and `hand` (rung X.3) are its thread's,
                            // not the world's: a proper rotation keeps a right hand right
                            "name" | "kind" | "material" | "mass" | "com" | "inertia"
                            | "guides" | "parent" | "pitch" | "hand" => {}
                            // a ball's and a universal's point is a world point, its axes world
                            // directions, at the scene's pose as a hinge's position and axis
                            // are (rung AC.4: AC.1's deferred note)
                            "position" | "point" => *bv = jv3(m.point(v3(bv))),
                            "axis" | "axis_a" | "axis_b" => *bv = jv3(qrot(m.r, v3(bv))),
                            "quaternion" => {
                                let q = common::nums(bv);
                                let q = qmul(m.r, [q[0], q[1], q[2], q[3]]);
                                *bv = Json::Array(q.iter().map(|&x| Json::Float(x)).collect());
                            }
                            other => panic!("the motion does not move a body's {other}"),
                        }
                    }
                    if !has_q {
                        kv.push((
                            "quaternion".into(),
                            Json::Array(m.r.iter().map(|&x| Json::Float(x)).collect()),
                        ));
                    }
                    if !kv.iter().any(|(a, _)| a == "position") {
                        kv.push(("position".into(), jv3(m.t)));
                    }
                }
            }
            "scenario" => {
                let Json::Object(kv) = v else {
                    panic!("scenario")
                };
                for (sk, sv) in kv.iter_mut() {
                    match sk.as_str() {
                        // a stop names two bodies' face guides, in their frames (rung E.2's stop case);
                        // a contact (rung Y.1, goal-v1.15.0's proposal) names two bodies' guides and a
                        // mu, nothing in the world's frame, so the motion leaves it as a stop
                        "duration" | "output_rate" | "stops" | "contacts" => {}
                        "gravity" => *sv = jv3(qrot(m.r, v3(sv))),
                        // a load's force is a world-frame table, [t, fx, fy, fz] a row: each row's
                        // force turns with the motion (a direction: the translation leaves it);
                        // its body and its point, in the body's frame, move with the body
                        "loads" => {
                            let Json::Array(ls) = sv else { panic!("loads") };
                            for l in ls {
                                let Json::Object(lk) = l else {
                                    panic!("a load")
                                };
                                for (lk, lv) in lk.iter_mut() {
                                    match lk.as_str() {
                                        "body" | "point" => {}
                                        "force" => {
                                            let Json::Array(rows) = lv else {
                                                panic!("a load's force table")
                                            };
                                            for row in rows {
                                                let x = common::nums(row);
                                                assert_eq!(
                                                    x.len(),
                                                    4,
                                                    "a force row is [t, fx, fy, fz]"
                                                );
                                                let f = qrot(m.r, [x[1], x[2], x[3]]);
                                                *row = Json::Array(
                                                    [x[0], f[0], f[1], f[2]]
                                                        .iter()
                                                        .map(|&v| Json::Float(v))
                                                        .collect(),
                                                );
                                            }
                                        }
                                        other => {
                                            panic!("the motion does not move a load's {other}")
                                        }
                                    }
                                }
                            }
                        }
                        other => panic!("the motion does not move the scenario's {other}"),
                    }
                }
                assert!(
                    kv.iter().any(|(a, _)| a == "gravity"),
                    "an invariance scene writes its gravity"
                );
            }
            other => panic!("the motion does not move a scene's {other}"),
        }
    }
    sc
}

/// The invariance tolerances (the module's doc): velocity, position,
/// tension, turn, from the scene's `newton_tol` and what the run laid; and
/// for a case with a hinge (rung E.1) its angle, its rate and the bodies'
/// orientations.
struct Bounds {
    dv: f64,
    dq: f64,
    dt: f64,
    dth: f64,
    /// A hinge's rate (rad/s), and every body's angular velocity `W`.
    dw: f64,
    /// A hinge's angle (rad): its coordinate and `angle`.
    dang: f64,
    /// A body's orientation `Q`, each component.
    dquat: f64,
}

/// What rounding alone moves a component of an orientation `Q` by between
/// the run as written and a moved one, the motion undone: the moved scene's
/// quaternion is one product (`m.r q`), the binary normalises it when read,
/// and the undoing is another product; each component of a product of unit
/// quaternions is a sum of four products, a few epsilons each, so 16
/// epsilons (3.6e-15) bounds the three with margin.  A slide's or a fixed
/// body's orientation never moves, so this is all its row allows.
const QUAT_ROUND: f64 = 16.0 * f64::EPSILON;

/// What rounding alone moves a point or a velocity of a given chain by
/// between the run as written and a moved one, the motion undone (rung U.3,
/// `coupling_arm`), in epsilons of its scale: a body a `driven` joint
/// carries moves by its table's angle exactly in both runs, so the solve's
/// tolerance gives it no term, and what differs is the moved geometry's
/// rounding - each point a rotation and a translation of the scene's (a few
/// epsilons of the largest coordinate, L = the run's largest |X| plus the
/// motion's |t|), each velocity its rate times a lever whose ends carry
/// that rounding (|W| L of them, plus |V|'s own turn).  16, as
/// [`QUAT_ROUND`]'s products: measured on `coupling_arm` 2.6e-16 m and
/// 2.9e-16 m/s against 5.3e-15 m and 9.1e-15 m/s.
const GIVEN_ROUND: f64 = 16.0 * f64::EPSILON;

/// A hinge's terms for the invariance bound (rung E.1): its inertia about
/// its axis (kg m^2), the farthest point it carries from its axis (its
/// centre of mass or a cord's node on it, m), and the least moment arm about
/// its axis of a cord span leaving it over the run (m).
///
/// The inertia: `inertia` is about the centre of mass in the body's frame,
/// so about the axis it is `a_b^T I a_b`, `a_b` the axis taken into the
/// body's frame by its `quaternion`, plus `m d^2`, d the centre's distance
/// from the axis (the parallel axes); the binary's own (`docs/scene-format.md`,
/// `com` and `inertia`).  A hinge turns about `axis` through its
/// `position`.  A torque residual of `newton_tol` (N m) a step moves its
/// rate by `newton_tol h / I` (the momentum row's units are the
/// coordinate's).  The moment arm: a cord exact to a stretch `delta` turns
/// the hinge by `delta / arm`, arm = |((p - o) x u) . a| for the node's
/// point p, the span's direction u, the pivot o; read from the run's cord
/// points at every frame, so the least is the run's, not the lay's.
///
/// Rung U.3 (`coupling_arm`): a hinge on a parent whose chain is given
/// (every joint above it `driven` or fixed) is read as one on the world:
/// its momentum row is the chain's (Kane's), and with no free coordinate
/// above it the row's mass on its own rate is its inertia about its axis,
/// the parent's turn exact (the table's) in both runs.  A hinge no cord
/// reaches has no stretch to turn it: its arm is infinite, and the bound's
/// stretch term `stretch / arm` zero.
#[expect(
    clippy::many_single_char_names,
    reason = "the derivation's quantities, named as in the doc"
)]
fn hinge_terms(out: &Out, name: &str) -> (f64, f64, f64) {
    let sc = &out.run.scene;
    let b = body(sc, name);
    let mut up = b.get("parent").and_then(Json::as_str);
    while let Some(p) = up {
        let pb = body(sc, p);
        assert!(
            matches!(st(pb, "kind"), "driven" | "fixed"),
            "the hinge's invariance bound is written for a hinge on the world or on a given chain: \
             {name}'s parent {p} is a free joint"
        );
        up = pb.get("parent").and_then(Json::as_str);
    }
    let o = b.get("position").map_or([0.0; 3], v3);
    let a = axis_of(sc, name);
    let com = add(o, qrot(body_turn(b), b.get("com").map_or([0.0; 3], v3)));
    let off = |p: [f64; 3]| norm(cross(sub(p, o), a));
    let inertia = hinge_inertia(sc, name);
    // the cords' points: an end's or a via's one point each, in the nodes' order (trajectory.npz's
    // `x`), so a node's index is its point's, offset by the cords before it
    let (shape, x) = &out.traj["x"];
    let (frames, n) = (shape[0], shape[1]);
    let mut reach = off(com);
    let mut arm = f64::INFINITY;
    let mut start = 0;
    for c in arr(path(sc, &["tendons", "cables"])) {
        let nodes = arr(path(c, &["nodes"]));
        assert!(
            nodes
                .iter()
                .all(|nd| matches!(st(nd, "type"), "end" | "via")),
            "the hinge's invariance bound is written for cords of ends and vias"
        );
        for (k, nd) in nodes.iter().enumerate() {
            if st(nd, "body") != name {
                continue;
            }
            reach = reach.max(off(node_world(sc, nd)));
            for f in 0..frames {
                let pt = |i: usize| {
                    let j = (f * n + start + i) * 3;
                    [x[j], x[j + 1], x[j + 2]]
                };
                let p = pt(k);
                for j in [k.wrapping_sub(1), k + 1] {
                    if j >= nodes.len() {
                        continue;
                    }
                    let d = sub(pt(j), p);
                    let u = scale(1.0 / norm(d), d);
                    arm = arm.min(dot(cross(sub(p, o), u), a).abs());
                }
            }
        }
        start += nodes.len();
    }
    assert_eq!(start, n, "every cord point is a node's");
    assert!(
        arm > 0.0,
        "{name}: a cord on it with no moment arm ({arm} m): the bound has no turn to take"
    );
    (inertia, reach, arm)
}

/// The largest rate error a coupling (rung U.3) lets the solve leave on
/// body `name`'s coordinate over the run (rad/s on a hinge, m/s on a
/// slide), 0 for a body in none: a coupled pair moves along its ratio,
/// `q_b = rho q_a`, so its one free rate `s = q_a'` has the reduced inertia
/// `M_a + rho^2 M_b` (each the coordinate's own: a hinge's inertia about
/// its axis, a slide's mass), and the two momentum rows' residuals of up to
/// `newton_tol` each act on it as `(1 + |rho|) newton_tol`, so s is exact
/// to `dur (1 + |rho|) newton_tol / (M_a + rho^2 M_b)`, a's rate to that
/// and b's to |rho| times it.  The coupling's own row is exact to
/// `newton_tol gam` in phi, `gam = h^2 / mmax`, which the step's next rate
/// carries over h: `newton_tol gam / h` on b's rate.  This can exceed the
/// lone coordinate's `dur newton_tol / M` (a light b on a heavy a), so a
/// coupled body takes the larger.
fn coupled_rate(sc: &Json, name: &str, dur: f64, tol: f64, h: f64) -> f64 {
    let Some(Json::Array(cs)) = sc.get("tendons").and_then(|t| t.get("couplings")) else {
        return 0.0;
    };
    let own = |n: &str| {
        if st(body(sc, n), "kind") == "slide" {
            mass(sc, n)
        } else {
            hinge_inertia(sc, n)
        }
    };
    let mmax = arr(path(sc, &["bodies"]))
        .iter()
        .filter(|b| {
            matches!(
                b.get("kind").and_then(Json::as_str),
                Some("slide" | "hinge" | "driven")
            )
        })
        .map(|b| own(st(b, "name")))
        .fold(1e-12, f64::max);
    let gam = h * h / mmax;
    let mut w = 0.0_f64;
    for c in cs {
        let cp = Coupling::named(sc, st(c, "name"));
        let rho = cp.rho.abs();
        let s = dur * (1.0 + rho) * tol / (own(&cp.a) + rho * rho * own(&cp.b));
        if cp.a == name {
            w = w.max(s);
        }
        if cp.b == name {
            w = w.max(rho * s + tol * gam / h);
        }
    }
    w
}

fn bounds(out: &Out) -> Bounds {
    fn kind(b: &Json) -> &str {
        b.get("kind").and_then(Json::as_str).unwrap_or("fixed")
    }
    let sc = &out.run.scene;
    let tol = newton_tol_of(sc);
    let h = step_of(sc);
    let dur = num(path(sc, &["scenario", "duration"]));
    let bodies = arr(path(sc, &["bodies"]));
    // (rung U.3) a `driven` joint is given: its coordinate is its table's in both runs, so it adds
    // no term of its own, and a hinge it carries is bounded as on the world ([`hinge_terms`])
    assert!(
        bodies
            .iter()
            .all(|b| matches!(kind(b), "slide" | "hinge" | "driven" | "fixed")),
        "the invariance bound is written for slides, hinges and given joints"
    );
    let masses: Vec<f64> = bodies
        .iter()
        .filter(|b| kind(b) == "slide")
        .map(|b| num(path(b, &["mass"])))
        .collect();
    let m = masses.iter().copied().fold(f64::INFINITY, f64::min);
    let cables = arr(path(sc, &["tendons", "cables"]));
    let ea_min = cables
        .iter()
        .map(|c| num(path(c, &["EA"])))
        .fold(f64::INFINITY, f64::min);
    let ea_max = cables
        .iter()
        .map(|c| num(path(c, &["EA"])))
        .fold(0.0, f64::max);
    let damp = cables
        .iter()
        .map(|c| c.get("damping").map_or(0.0, num))
        .fold(0.0, f64::max);
    let length = out.run.a("length").max();
    // the least rest length over the whole run, not frame 0's: cord slips
    // over the nodes, so a segment's rest length changes as it runs, and the
    // stiffest moment is the shortest (C.4a's verifier's note; on these
    // cases the run's least is frame 0's, but nothing makes it so)
    let l0 = out
        .run
        .a("rest")
        .data
        .iter()
        .copied()
        .fold(f64::INFINITY, f64::min);
    assert!(
        l0 > 0.0 && l0.is_finite(),
        "a segment's rest length reached {l0}: the tension bound has no stiffness to take"
    );
    let r_min = cables
        .iter()
        .flat_map(|c| arr(path(c, &["nodes"])))
        .filter(|n| n.get("type").and_then(Json::as_str) == Some("wrap"))
        .map(|n| num(path(n, &["radius"])))
        .fold(f64::INFINITY, f64::min);
    // a spring (rung E.2) is exact to a force of `newton_tol` too, a length of `newton_tol` / k:
    // its stretch joins the cords', and its stiffness at the step, k + c / h (its damper's pull
    // over a step's change of length), joins theirs for the tension's bound
    let sps = springs(sc);
    let stretch = sps
        .iter()
        .map(|sp| tol / sp.k)
        .fold(tol * length / ea_min, f64::max);
    let k_spring = sps.iter().map(|sp| sp.k + sp.c / h).fold(0.0, f64::max);
    let (mut dv, mut dq) = (0.0_f64, 0.0_f64);
    if m.is_finite() {
        dv = dur * tol / m + stretch / h;
        dq = dur * dv + stretch;
    }
    // a slide in a coupling (rung U.3): the coupled pair's reduced inertia ([`coupled_rate`])
    for b in bodies.iter().filter(|b| kind(b) == "slide") {
        let v = coupled_rate(sc, st(b, "name"), dur, tol, h) + stretch / h;
        dv = dv.max(v);
        dq = dq.max(dur * v + stretch);
    }
    // each hinge (rung E.1): its rate from its torque residual over its inertia and the cords'
    // stretch over its least moment arm, its angle as a slide's travel is, and a point it carries
    // R from its axis moves R times either
    let (mut dw, mut dang) = (0.0_f64, 0.0_f64);
    for b in bodies.iter().filter(|b| kind(b) == "hinge") {
        let (inertia, reach, arm) = hinge_terms(out, st(b, "name"));
        let w = (dur * tol / inertia).max(coupled_rate(sc, st(b, "name"), dur, tol, h))
            + stretch / (h * arm);
        let ang = dur * w + stretch / arm;
        dw = dw.max(w);
        dang = dang.max(ang);
        dv = dv.max(reach * w);
        dq = dq.max(reach * ang);
    }
    // a given chain (rung U.3): its own motion differs by the moved geometry's rounding alone
    if bodies.iter().any(|b| kind(b) == "driven") {
        let most = |n: &str| {
            out.traj[n]
                .1
                .chunks(3)
                .map(|c| norm([c[0], c[1], c[2]]))
                .fold(0.0, f64::max)
        };
        let lever = most("X") + motions().iter().map(|m| norm(m.t)).fold(0.0, f64::max);
        dq = dq.max(GIVEN_ROUND * lever);
        dv = dv.max(GIVEN_ROUND * (most("V") + most("W") * lever));
    }
    let k = (ea_max / l0 * (1.0 + damp / h)).max(k_spring);
    Bounds {
        dv,
        dq,
        dt: tol + k * dq,
        dth: dq / r_min,
        dw,
        dang,
        dquat: dang / 2.0 + QUAT_ROUND,
    }
}

/// The largest differences between the run as written and a moved run, the
/// motion undone, each against its row of [`Bounds`].
struct Differences {
    pos: f64,
    vel: f64,
    ten: f64,
    th: f64,
    /// A hinge's rate and every body's `W`.
    w: f64,
    /// A hinge's coordinate and `angle`.
    ang: f64,
    /// `Q`, each component, the sign of the quaternion free.
    quat: f64,
    /// `reaction`.
    reaction: f64,
}

/// The largest difference between the run as written and a moved run, the
/// motion undone.
#[expect(
    clippy::many_single_char_names,
    reason = "the two runs and the motion, a, b, m"
)]
fn differences(a: &Out, b: &Out, m: &Motion) -> Differences {
    let worst = |x: &[f64], y: &[f64]| {
        assert_eq!(x.len(), y.len(), "the runs have the same shape");
        x.iter()
            .zip(y)
            .map(|(p, q)| (p - q).abs())
            .fold(0.0, f64::max)
    };
    let both = |n: &str| (&a.run.a(n).data, &b.run.a(n).data);
    // a coordinate is a slide's travel (m) or a hinge's angle (rad): its columns by its body's kind
    let dofs = a.run.names("dofs");
    // (rung U.3) a given hinge (`driven`) is an angle too
    let hinge: Vec<bool> = dofs
        .iter()
        .map(|d| {
            matches!(
                body(&a.run.scene, d).get("kind").and_then(Json::as_str),
                Some("hinge" | "driven")
            )
        })
        .collect();
    let by_kind = |n: &str| {
        let (x, y) = (a.run.a(n), b.run.a(n));
        assert_eq!(
            x.data.len(),
            y.data.len(),
            "{n}: the runs have the same shape"
        );
        let (mut lin, mut ang) = (0.0_f64, 0.0_f64);
        for (i, (p, q)) in x.data.iter().zip(&y.data).enumerate() {
            let d = (p - q).abs();
            if hinge[i % x.cols] {
                ang = ang.max(d);
            } else {
                lin = lin.max(d);
            }
        }
        (lin, ang)
    };
    let (mut pos, mut ang) = by_kind("q");
    let (mut vel, mut w) = by_kind("v");
    for n in ["s", "slide", "length", "rest"] {
        let (x, y) = both(n);
        pos = pos.max(worst(x, y));
    }
    let undone = |n: &str, is_point: bool| -> f64 {
        let (sa, xa) = &a.traj[n];
        let (sb, xb) = &b.traj[n];
        assert_eq!(sa, sb, "{n}: the runs have the same shape");
        let undone: Vec<f64> = xb
            .chunks(3)
            .flat_map(|c| {
                let p = [c[0], c[1], c[2]];
                if is_point {
                    m.undo_point(p)
                } else {
                    m.undo_vector(p)
                }
            })
            .collect();
        worst(xa, &undone)
    };
    pos = pos.max(undone("X", true)).max(undone("x", true));
    vel = vel.max(undone("V", false));
    w = w.max(undone("W", false));
    let reaction = undone("reaction", false);
    let (sa, qa) = &a.traj["angle"];
    let (sb, qb) = &b.traj["angle"];
    assert_eq!(sa, sb, "angle: the runs have the same shape");
    ang = ang.max(worst(qa, qb));
    // an orientation: the moved run's turned back by the motion's inverse, q and -q the same turn
    let (sa, qa) = &a.traj["Q"];
    let (sb, qb) = &b.traj["Q"];
    assert_eq!(sa, sb, "Q: the runs have the same shape");
    let mut quat = 0.0_f64;
    for (p, q) in qa.chunks(4).zip(qb.chunks(4)) {
        let u = qmul(qinv(m.r), [q[0], q[1], q[2], q[3]]);
        let (plus, minus) = (0..4).fold((0.0_f64, 0.0_f64), |(s, t), i| {
            (s.max((p[i] - u[i]).abs()), t.max((p[i] + u[i]).abs()))
        });
        quat = quat.max(plus.min(minus));
    }
    let (x, y) = both("tension");
    let ten = worst(x, y);
    let (x, y) = both("theta");
    let th = worst(x, y);
    Differences {
        pos,
        vel,
        ten,
        th,
        w,
        ang,
        quat,
        reaction,
    }
}

/// The invariance tier: the case as written, under each motion, and again.
fn invariance(case: &dyn Case) -> Vec<Row> {
    let name = case.name();
    let dir = folder(name);
    let scene_path = dir.join("scene.json");
    let scene = read_json(&scene_path);
    let fl = flags(name);
    let base = run(&scene_path, &fl, &format!("{name}-base"));
    // an invariance case that derives what its run must be (rung U.3,
    // attempt 1's verifier's note: `coupling_arm`'s turns, -K theta and -rho
    // K theta, were read only while it sat on RED) holds the run as written
    // to it, each quantity within its own tolerance; a case deriving
    // nothing (the trait's default) adds no row
    let derived = case.derive(&scene, step_of(&scene));
    let got = case.read(&base);
    assert_eq!(
        derived.len(),
        got.len(),
        "{name}: its read gives what its derive does"
    );
    let mut rows: Vec<Row> = derived
        .iter()
        .zip(&got)
        .map(|(e, &g)| Row {
            case: name,
            quantity: format!("as written: {}", e.quantity),
            expected: e.value,
            got: g,
            tol: e.tol,
        })
        .collect();
    telemetry(name, "as written", &base, &rows);
    let b = bounds(&base);
    for m in motions() {
        let p = write_scene(
            &moved(&scene, &m),
            &format!("{name}-{}", m.label.replace(' ', "_")),
        );
        let o = run(&p, &fl, &format!("{name}-{}", m.label.replace(' ', "_")));
        let _ = std::fs::remove_dir_all(p.parent().unwrap());
        let d = differences(&base, &o, &m);
        let mine: Vec<Row> = [
            ("positions (m)", d.pos, b.dq),
            ("velocities (m/s)", d.vel, b.dv),
            ("tensions (N)", d.ten, b.dt),
            ("turns (rad)", d.th, b.dth),
            ("hinge angles (rad)", d.ang, b.dang),
            ("angular velocities W (rad/s)", d.w, b.dw),
            ("orientations Q (each component)", d.quat, b.dquat),
            ("reactions (N)", d.reaction, b.dt),
        ]
        .into_iter()
        .map(|(q, got, tol)| Row {
            case: case.name(),
            quantity: format!("{}: {q}", m.label),
            expected: 0.0,
            got,
            tol,
        })
        .collect();
        telemetry(name, m.label, &o, &mine);
        rows.extend(mine);
    }
    let again = run(&scene_path, &fl, &format!("{name}-again"));
    let mut mine = Vec::new();
    for ((f, x), (_, y)) in base.bytes.iter().zip(&again.bytes) {
        let differ = x.len().abs_diff(y.len()) + x.iter().zip(y).filter(|(p, q)| p != q).count();
        mine.push(Row {
            case: case.name(),
            quantity: format!("run twice: {f} bytes differing"),
            expected: 0.0,
            got: differ as f64,
            tol: 0.0,
        });
    }
    telemetry(name, "again", &again, &mine);
    rows.extend(mine);
    rows
}

// -- the cases -------------------------------------------------------------------------------------------

/// The world position of a node's `point` on its body (the body's
/// `position` and `quaternion`, identity when left out).
/// A hinge's inertia about its axis (kg m^2): `a_b^T I a_b + m d^2`, as
/// [`hinge_terms`]'s doc derives it (rung E.1; a function of its own since
/// rung Q.1, whose pendulum and lid read it from the scene alone).
#[expect(
    clippy::many_single_char_names,
    reason = "the derivation's quantities, named as in the doc"
)]
fn hinge_inertia(sc: &Json, name: &str) -> f64 {
    let b = body(sc, name);
    let o = b.get("position").map_or([0.0; 3], v3);
    let a = axis_of(sc, name);
    let turn = body_turn(b);
    let m = mass(sc, name);
    let com = add(o, qrot(turn, b.get("com").map_or([0.0; 3], v3)));
    let ab = qrot(qinv(turn), a);
    let i_body = b.get("inertia").map_or(vec![0.0; 9], |x| {
        let n: Vec<f64> = match x {
            Json::Array(rows) if rows.iter().all(|r| matches!(r, Json::Array(_))) => {
                rows.iter().flat_map(common::nums).collect()
            }
            other => common::nums(other),
        };
        assert_eq!(n.len(), 9, "{name}: an inertia is 3x3");
        n
    });
    let mut iab = 0.0;
    for r in 0..3 {
        for c in 0..3 {
            iab += ab[r] * i_body[r * 3 + c] * ab[c];
        }
    }
    let inertia = iab + m * norm(cross(sub(com, o), a)).powi(2);
    assert!(
        inertia > 0.0,
        "{name}: no inertia about its axis (the binary refuses it)"
    );
    inertia
}

fn node_world(scene: &Json, node: &Json) -> [f64; 3] {
    let b = body(scene, st(node, "body"));
    let pos = b.get("position").map_or([0.0; 3], v3);
    add(pos, qrot(body_turn(b), v3(path(node, &["point"]))))
}

/// A body's `quaternion` (x, y, z, w), the identity when left out: what
/// turns a vector in its frame (a node's point or axis) into the world.
fn body_turn(b: &Json) -> [f64; 4] {
    b.get("quaternion").map_or([0.0, 0.0, 0.0, 1.0], |q| {
        let a = common::nums(q);
        [a[0], a[1], a[2], a[3]]
    })
}

/// A slide's unit axis.
fn axis_of(scene: &Json, name: &str) -> [f64; 3] {
    let a = v3(path(body(scene, name), &["axis"]));
    scale(1.0 / norm(a), a)
}

fn mass(scene: &Json, name: &str) -> f64 {
    num(path(body(scene, name), &["mass"]))
}

fn gravity(scene: &Json) -> [f64; 3] {
    v3(path(scene, &["scenario", "gravity"]))
}

/// The damped hang: a weight on a slide, hung on one damped cord whose
/// `pretension` T0 is above its weight, released from rest.  The cord
/// pulls `EA` (e + `damping` e'), e = L / L0 - 1, L0 = L / (1 + T0 /
/// `EA`) its rest length (`docs/model.md`, "Cords"); along the cord, which
/// lies along the slide, that is linear in the slide's travel x: m x'' = m
/// g - k (x - `x_eq`) - c x', k = `EA` / L0, c = `EA` `damping` / L0 (the
/// Kelvin-Voigt cord the page names).  Released from rest its travel is an
/// envelope e^(-sigma t), sigma = c / (2 m), on a ringing of period 2 pi /
/// `omega_d`, `omega_d` = sqrt(k / m - sigma^2).  The cord stays taut (the
/// pull above zero) throughout: the scene's T0 is 1.5 m g and its damping
/// ratio about 0.2, so the first overshoot leaves half the weight on it.
///
/// The step.  Backward Euler maps a mode e^(lambda t) to (1 - h
/// lambda)^-(t / h), the rate `lambda_h` = -ln(1 - h lambda) / h = lambda + h
/// lambda^2 / 2 + O(h^2).  With lambda = -sigma + i `omega_d`: the run's
/// decay is sigma + h (`omega_d`^2 - sigma^2) / 2 and its period P (1 + h
/// sigma), P = 2 pi / `omega_d`, to first order.  The tolerance is twice
/// each leading term: h (`omega_d`^2 - sigma^2) for the decay, 2 h sigma P
/// for the period.  The second-order terms are under a twentieth of the
/// first at the scene's step (the module's doc), so the error ratio is 2
/// within the band.  They come from the rate's next term, h^2 lambda^3 / 3:
/// the decay sigma + h (`omega_d`^2 - sigma^2) / 2 + h^2 sigma (sigma^2 - 3
/// `omega_d`^2) / 3 and the period P (1 + h sigma + h^2 `omega_d`^2 / 3), so
/// D h / C is 2 h sigma (sigma^2 - 3 `omega_d`^2) / (3 (`omega_d`^2 -
/// sigma^2)) for the decay (-0.0129 at the scene's step: the ratio 1.9871
/// against the run's 1.9865) and h `omega_d`^2 / (3 sigma) for the period
/// (0.0512: 2 (1 + x) / (1 + x / 2) = 2.0500 against the run's 2.0495, the
/// rest third order).  C.4a's verifier wrote the period's term as h
/// (omega^2 / 3 + sigma^2) / sigma (0.0575, a ratio of 2.056); the exact
/// eigenvalue's period, 2 pi over the imaginary part of -ln(1 - h lambda) /
/// h, gives 2.0495 and bears out the form here (C.4b; the check was
/// a probe script of that rung's, not kept).
///
/// The reader fits the run's travel, frame to frame (differences, which
/// drop `x_eq`), to the two-term recurrence a sampled damped ringing obeys
/// exactly, d[j + 2] = p d[j + 1] + r d[j], by least squares (Prony's
/// method); the recurrence's roots are e^(`lambda_h` dt), dt the frames'
/// spacing, so the decay and the period come out without interpolating
/// between frames.  A step's solve is exact to `newton_tol`, a travel of
/// about `newton_tol` / k = 1e-12 m against a ringing of 5e-5 m: the fit's
/// own error is millions of times under the step's.
struct DampedHang;

impl DampedHang {
    /// (sigma, `omega_d`) of the scene's cord and weight.
    fn modes(scene: &Json) -> (f64, f64) {
        let cab = cable0(scene);
        let nodes = arr(path(cab, &["nodes"]));
        let (top, end) = (node_world(scene, &nodes[0]), node_world(scene, &nodes[1]));
        let along = sub(end, top);
        let l = norm(along);
        let axis = axis_of(scene, "Load");
        assert!(
            (dot(along, axis) / l - 1.0).abs() < 1e-12,
            "the derivation needs the cord along the slide"
        );
        let (ea, damping, t0) = (
            num(path(cab, &["EA"])),
            num(path(cab, &["damping"])),
            num(path(cab, &["pretension"])),
        );
        let m = mass(scene, "Load");
        let l0 = l / (1.0 + t0 / ea);
        let (k, c) = (ea / l0, ea * damping / l0);
        let sigma = c / (2.0 * m);
        let wd = (k / m - sigma * sigma).sqrt();
        // released from a stretch: the weight's pull along the cord below the cord's
        assert!(
            t0 > m * dot(gravity(scene), axis),
            "the cord starts stretched past the weight"
        );
        (sigma, wd)
    }
}

impl Case for DampedHang {
    fn name(&self) -> &'static str {
        "damped_hang"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Convergence]
    }
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let (sigma, wd) = Self::modes(scene);
        let period = 2.0 * PI / wd;
        vec![
            Expected {
                quantity: "decay rate sigma (1/s)",
                value: sigma,
                tol: h * (wd * wd - sigma * sigma).abs(),
            },
            Expected {
                quantity: "period (s)",
                value: period,
                tol: 2.0 * h * sigma * period,
            },
        ]
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let (sigma, period) = prony(&out.run.dof("q", "Load"), 1.0 / out.run.rate());
        vec![sigma, period]
    }
}

/// The decay rate (1/s) and the period (s) of a damped ringing sampled
/// every `dt` (s): the travel's frame-to-frame differences (which drop
/// where it rings about) fitted to the two-term recurrence a sampled damped
/// ringing obeys exactly, d[j + 2] = p d[j + 1] + r d[j], by least squares
/// (Prony's method); the recurrence's roots are e^(`lambda_h` dt).  The
/// damped hang's reader ([`DampedHang`]), shared with the spring's ringing
/// cases (rung E.2).
fn prony(q: &[f64], dt: f64) -> (f64, f64) {
    let d: Vec<f64> = q.windows(2).map(|w| w[1] - w[0]).collect();
    // least squares for d[j+2] = p d[j+1] + r d[j]: the 2 x 2 normal equations
    let (mut a11, mut a12, mut a22, mut b1, mut b2) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for w in d.windows(3) {
        let (x1, x0, y) = (w[1], w[0], w[2]);
        a11 += x1 * x1;
        a12 += x1 * x0;
        a22 += x0 * x0;
        b1 += x1 * y;
        b2 += x0 * y;
    }
    let det = a11 * a22 - a12 * a12;
    let p = (b1 * a22 - b2 * a12) / det;
    let r = (a11 * b2 - a12 * b1) / det;
    // the roots of z^2 - p z - r: complex for a ringing
    let disc = p * p + 4.0 * r;
    assert!(
        disc < 0.0,
        "the travel rings (the recurrence's roots are complex)"
    );
    let (re, im) = (p / 2.0, (-disc).sqrt() / 2.0);
    let sigma = -(re.hypot(im)).ln() / dt;
    let omega = im.atan2(re) / dt;
    (sigma, 2.0 * PI / omega)
}

/// The turn (rad) a cord makes round the cylinder (centre C, axis, radius
/// R) coming from `p_in` and leaving for `p_out`, turning positively about
/// the axis (`level_t.rs`'s `tangent_turn`, copied).
#[expect(
    clippy::many_single_char_names,
    reason = "the construction's quantities"
)]
fn tangent_turn(c: [f64; 3], axis: [f64; 3], r: f64, p_in: [f64; 3], p_out: [f64; 3]) -> f64 {
    let a = scale(1.0 / norm(axis), axis);
    let tangent = |p: [f64; 3], arriving: bool| -> [f64; 3] {
        let d = sub(p, c);
        let d = sub(d, scale(dot(d, a), a));
        let rho = norm(d);
        for sgn in [1.0, -1.0] {
            let ang = sgn * (r / rho).acos();
            let dh = scale(1.0 / rho, d);
            let t = scale(r, add(scale(ang.cos(), dh), scale(ang.sin(), cross(a, dh))));
            let u = if arriving { sub(t, d) } else { sub(d, t) };
            let u = scale(1.0 / norm(u), u);
            if dot(cross(a, t), u) > 0.0 {
                return u;
            }
        }
        panic!("no tangent");
    };
    let (ui, uo) = (tangent(p_in, true), tangent(p_out, false));
    dot(cross(ui, uo), a)
        .atan2(dot(ui, uo))
        .rem_euclid(2.0 * PI)
}

/// The capstan's slip: a load M and a lighter tail m hung either side of a
/// post on one cord, M > m e (e = e^(mu theta), mu the friction table's
/// for the cord and the post, theta the turn the geometry gives), so the
/// cord slips over the post and the load falls.  For a cord that does not
/// stretch, a = g (M - m e) / (M + m e).  The model's cord keeps its strain
/// on each side, e1 = T1 / `EA` and e2 = T2 / `EA`, so the load moves k =
/// (1 + e1) / (1 + e2) times as fast as the tail; with the tensions steady,
/// T2 = m (g + a2), M g - e T2 = M k a2, solved by fixed point
/// (`docs/building-scenes.md`'s third step; `level_t.rs`'s
/// `capstan_expect`): the tail rises at a2 and the load falls at k a2.  The
/// strands hang straight along their slides, so theta holds while they
/// move.  From rest at t = 0 the load has travelled k a2 T^2 / 2 at T (the
/// last frame) and the tail -a2 T^2 / 2 (its axis is down).
///
/// The step.  Under a constant acceleration a backward Euler's velocity is
/// exact, `v_n` = n h a, and its travel h (`v_1` + ... + `v_n`) = a t^2 / 2 + a h
/// t / 2: the error is exactly a h T / 2, first order, the ratio 2 with no
/// second-order term.  The tolerance is twice it, a h T.  What else enters:
/// the cord is laid at the inextensible answer's tensions (the scene's
/// `pretension`), a few parts in a million from the steady ones, a
/// transient of that share of a newton over the cord's stiffness, 1e-8 m
/// against the step's 1e-5 m at h / 4, damped within milliseconds.
struct CapstanSlip;

impl CapstanSlip {
    /// (`a_load`, `a_tail`): the load's fall and the tail's rise.
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn accelerations(scene: &Json) -> (f64, f64) {
        let cab = cable0(scene);
        let nodes = arr(path(cab, &["nodes"]));
        let w = &nodes[1];
        // the wrap's centre and axis are in the post's frame: into the world by
        // the post's position and quaternion (C.4a's verifier's fault 2: they
        // were read as world quantities, right only for a post at the origin
        // unturned; the convergence tier's moved run holds this)
        let th = tangent_turn(
            node_world(scene, w),
            qrot(
                body_turn(body(scene, st(w, "body"))),
                v3(path(w, &["axis"])),
            ),
            num(path(w, &["radius"])),
            node_world(scene, &nodes[0]),
            node_world(scene, &nodes[2]),
        ) + 2.0 * PI * w.get("turns").map_or(0.0, num);
        let post = st(body(scene, st(w, "body")), "material");
        let e = (mu(scene, st(cab, "material"), post) * th).exp();
        let (mm, m) = (mass(scene, "Load"), mass(scene, "Tail"));
        let ea = num(path(cab, &["EA"]));
        let g = gravity(scene);
        let (gl, gt) = (
            dot(g, axis_of(scene, "Load")),
            dot(g, axis_of(scene, "Tail")),
        );
        assert!(
            mm * gl > m * gt * e,
            "the load outweighs the post's hold: it slips"
        );
        let mut a2 = (mm * gl - m * e * gt) / (mm + m * e);
        let mut k = 1.0;
        for _ in 0..100 {
            let t2 = m * (gt + a2);
            k = (1.0 + e * t2 / ea) / (1.0 + t2 / ea);
            a2 = (mm * gl - m * e * gt) / (mm * k + m * e);
        }
        (k * a2, a2)
    }
}

impl Case for CapstanSlip {
    fn name(&self) -> &'static str {
        "capstan_slip"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Convergence]
    }
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let (al, at) = Self::accelerations(scene);
        let t = num(path(scene, &["scenario", "duration"]));
        vec![
            Expected {
                quantity: "load's travel at the end (m)",
                value: al * t * t / 2.0,
                tol: al * h * t,
            },
            Expected {
                quantity: "tail's travel at the end (m)",
                value: -at * t * t / 2.0,
                tol: at * h * t,
            },
        ]
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        assert!(
            (out.run.t[out.run.t.len() - 1] - num(path(&out.run.scene, &["scenario", "duration"])))
                .abs()
                < 1e-12,
            "the last frame is at the duration"
        );
        vec![
            *out.run.dof("q", "Load").last().unwrap(),
            *out.run.dof("q", "Tail").last().unwrap(),
        ]
    }
}

/// The static incline (rung E.1, the static tier's first case): a weight
/// m on a slide inclined 37 degrees from the vertical (axis a), hung from a
/// post by a damped cord laid at rest (its rest length L0 the lay's
/// length), the cord at an angle to the slide, no friction.  Released, it
/// rings and settles where the cord's pull along the slide meets gravity's:
/// with d = anchor - p the cord from the weight's node p to the post's,
/// L = |d|, T = `EA` (L / L0 - 1), the balance along the slide is
///
///   f(x) = T (d . a) / L + m (g . a) = `EA` (1 / L0 - 1 / L) (d . a) + m (g . a) = 0,
///
/// p = p0 + x a for a travel x.  Its slope is -k, the axial stiffness,
/// k = `EA` ((d . a)^2 / L^3 + 1 / L0 - 1 / L), from dL/dx = -(d . a) / L
/// and d(d . a)/dx = -1; Newton on f gives the travel to the last bit in a
/// few iterations, and T follows.
///
/// The tolerance.  A step is accepted with its momentum row under
/// `newton_tol` (N), so a settled run holds the balance to that, plus what
/// is left of the release's transient at the end T: the weight starts with
/// the whole of m (g . a) unbalanced (the cord carries nothing at its rest
/// length) and rings at w0 = sqrt(k / m), damped by c = `EA` `damping` (d .
/// a)^2 / (L^2 L0) along the slide, sigma = c / (2 m), `w_d` = sqrt(w0^2 -
/// sigma^2).  Linearised, the force the transient leaves is at most F0
/// rho^n (w0 / `w_d`) (1 + c w0 / k): F0 = |m (g . a)|, n = T / h steps,
/// rho = 1 / |1 - h lambda| backward Euler's decay a step for lambda =
/// -sigma + i `w_d` (the method's own, not the continuous e^(-sigma h)),
/// and the prefactors the continuous response's peak displacement and
/// velocity relative to its envelope.  The derivation asserts that is under
/// a tenth of `newton_tol`, so "settled" is a computed fact of the scene, not
/// a hope.  The rows: the balance from the run's last frame (its tension
/// and travel, the scene's geometry) held to `newton_tol` plus the
/// transient, F; the travel to F / k; the tension to |dT/dx| F / k, dT/dx =
/// -`EA` (d . a) / (L L0), times 1 + `damping` / h for the damper's share of
/// a step's motion of that size.
struct StaticIncline;

impl StaticIncline {
    /// (the travel x at the balance, T there, k, |dT/dx|, the transient's bound at the end).
    fn balance(scene: &Json, h: f64) -> (f64, f64, f64, f64, f64) {
        Self::balance_of(scene, h, "Weight")
    }

    /// [`StaticIncline::balance`] of the body `who` (rung AC.10: [`SpunShaft`]'s
    /// shaft, whose travel is the weight's slide).
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn balance_of(scene: &Json, h: f64, who: &str) -> (f64, f64, f64, f64, f64) {
        let cab = cable0(scene);
        assert!(
            cab.get("pretension").is_none() && cab.get("slack").is_none(),
            "the derivation needs the cord laid at rest: L0 the lay's length"
        );
        let nodes = arr(path(cab, &["nodes"]));
        assert_eq!(nodes.len(), 2, "one span, post to weight");
        let (anchor, p0) = (node_world(scene, &nodes[0]), node_world(scene, &nodes[1]));
        let a = axis_of(scene, who);
        let m = mass(scene, who);
        let ga = dot(gravity(scene), a);
        let (ea, beta) = (num(path(cab, &["EA"])), num(path(cab, &["damping"])));
        let l0 = norm(sub(anchor, p0));
        let at = |x: f64| {
            let d = sub(anchor, add(p0, scale(x, a)));
            let (l, da) = (norm(d), dot(d, a));
            let f = ea * (1.0 / l0 - 1.0 / l) * da + m * ga;
            let k = ea * (da * da / (l * l * l) + 1.0 / l0 - 1.0 / l);
            (f, k, l, da)
        };
        let mut x = 0.0;
        for _ in 0..50 {
            let (f, k, ..) = at(x);
            x += f / k;
        }
        let (f, k, l, da) = at(x);
        // f's terms are EA da / L0 and EA da / L, each a few thousand newtons, which cancel to
        // m (g . a): f is resolved to a few epsilons of EA da / L0, not of the weight
        assert!(
            f.abs() <= 8.0 * f64::EPSILON * ea * da.abs() / l0,
            "the balance's Newton converged: f = {f}"
        );
        // d . a < 0: the post is up the slide, so the cord's pull, along d, is against a
        assert!(da < 0.0, "the cord pulls the weight back up the slide");
        let t = ea * (l / l0 - 1.0);
        let dtdx = ea * da.abs() / (l * l0);
        let c = ea * beta * da * da / (l * l * l0);
        let w0 = (k / m).sqrt();
        let sigma = c / (2.0 * m);
        assert!(sigma < w0, "the derivation's transient is a ringing");
        let wd = (w0 * w0 - sigma * sigma).sqrt();
        // 1 / |1 - h lambda|, lambda = -sigma + i wd: backward Euler's decay a step
        let rho = 1.0 / (1.0 + h * sigma).hypot(h * wd);
        let steps = num(path(scene, &["scenario", "duration"])) / h;
        let left = m * ga.abs() * rho.powf(steps) * (w0 / wd) * (1.0 + c * w0 / k);
        (x, t, k, dtdx, left)
    }
}

impl Case for StaticIncline {
    fn name(&self) -> &'static str {
        "static_incline"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Static]
    }
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let (travel, tension, stiff, dtdx, left) = Self::balance(scene, h);
        let tol = newton_tol_of(scene);
        assert!(
            left <= tol / 10.0,
            "the transient left at the end ({left:e} N) is not under a tenth of newton_tol: \
             the case has not settled"
        );
        let beta = num(path(cable0(scene), &["damping"]));
        let force = tol + left;
        vec![
            Expected {
                quantity: "balance along the slide at the end (N)",
                value: 0.0,
                tol: force,
            },
            Expected {
                quantity: "travel at the end (m)",
                value: travel,
                tol: force / stiff,
            },
            Expected {
                quantity: "tension at the end (N)",
                value: tension,
                tol: dtdx * force / stiff * (1.0 + beta / h),
            },
        ]
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let sc = &out.run.scene;
        let nodes = arr(path(cable0(sc), &["nodes"]));
        let a = axis_of(sc, "Weight");
        let x = *out.run.dof("q", "Weight").last().unwrap();
        let t = out.run.a("tension").last()[0];
        let d = sub(
            node_world(sc, &nodes[0]),
            add(node_world(sc, &nodes[1]), scale(x, a)),
        );
        let balance = t * dot(d, a) / norm(d) + mass(sc, "Weight") * dot(gravity(sc), a);
        vec![balance, x, t]
    }
}

/// A shaft that turns and slides (rung AC.10, 1.19.0: the ladder's first
/// cylindrical joint, `docs/mechanisms.md`'s row for it): the static
/// incline's weight made a shaft on a `cylindrical` joint along the same
/// inclined axis, its centre of mass off the axis, hung from the post by the
/// same damped cord tied at a point on its axis, and spun by an angle table
/// on its `turn` from rest at its rate.  The travel's column is the slide's
/// (every point of the shaft moves along the axis), the turn's is across it
/// (a point's velocity is the axis crossed with its reach, square to the
/// axis), so the two do not couple in its inertia (`m c_turn . c_travel` is
/// zero and the travel gives no spin): the spin's centripetal load is the
/// joint's to carry, gravity's part along the axis does not depend on the
/// turn, and the cord, tied on the axis, does not wind.  So the travel
/// settles at [`StaticIncline`]'s balance, derived by the same
/// [`StaticIncline::balance_of`] with the same tolerances, whatever the
/// turn; and the turn, the drive's, is the table's value at the end, to its
/// rounding.
struct SpunShaft;

impl Case for SpunShaft {
    fn name(&self) -> &'static str {
        "spun_shaft"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Static]
    }
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let b = body(scene, "Shaft");
        assert_eq!(
            path(b, &["kind"]).as_str(),
            Some("cylindrical"),
            "the shaft turns and slides"
        );
        let cab = cable0(scene);
        let tied = common::nums(path(&arr(path(cab, &["nodes"]))[1], &["point"]));
        assert_eq!(
            tied, [0.0; 3],
            "the cord tied at the shaft's position, on its axis"
        );
        let (travel, tension, stiff, dtdx, left) = StaticIncline::balance_of(scene, h, "Shaft");
        let tol = newton_tol_of(scene);
        assert!(
            left <= tol / 10.0,
            "the transient left at the end ({left:e} N) is not under a tenth of newton_tol: \
             the case has not settled"
        );
        let beta = num(path(cab, &["damping"]));
        let force = tol + left;
        // the turn's table, linear from its first row to its last, at the duration
        let drive = arr(path(scene, &["drives"]))
            .iter()
            .find(|d| path(d, &["on"]).as_str() == Some("turn"))
            .expect("a drive on the shaft's turn");
        let rows: Vec<Vec<f64>> = arr(path(drive, &["angle"]))
            .iter()
            .map(common::nums)
            .collect();
        let end = num(path(scene, &["scenario", "duration"]));
        let last = rows.last().expect("the table's rows");
        assert!(
            (last[0] - end).abs() <= f64::EPSILON * end,
            "the table's last row at the duration"
        );
        vec![
            Expected {
                quantity: "balance along the shaft's axis at the end (N)",
                value: 0.0,
                tol: force,
            },
            Expected {
                quantity: "travel at the end (m)",
                value: travel,
                tol: force / stiff,
            },
            Expected {
                quantity: "tension at the end (N)",
                value: tension,
                tol: dtdx * force / stiff * (1.0 + beta / h),
            },
            Expected {
                quantity: "turn at the end (rad)",
                value: last[1],
                tol: 16.0 * f64::EPSILON * last[1].abs(),
            },
        ]
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let sc = &out.run.scene;
        let nodes = arr(path(cable0(sc), &["nodes"]));
        let axis = axis_of(sc, "Shaft");
        let coords = out.run.a("q").last();
        let travel = coords[out.run.idx("coords", "Shaft:travel")];
        let turn = coords[out.run.idx("coords", "Shaft:turn")];
        let tension = out.run.a("tension").last()[0];
        let cord = sub(
            node_world(sc, &nodes[0]),
            add(node_world(sc, &nodes[1]), scale(travel, axis)),
        );
        let balance =
            tension * dot(cord, axis) / norm(cord) + mass(sc, "Shaft") * dot(gravity(sc), axis);
        vec![balance, travel, tension, turn]
    }
}

/// An invariance case by its folder: the tackle (a block on a sheave hung
/// from the ceiling, a weight over a second sheave, both with friction, the
/// cord laid at rest so it drops and rings), the wrap over a post (a load
/// on an oblique slide, a tail hung straight, slipping over a rough post),
/// and the same wrap with an external load on the load's body (C.4b: a
/// force table in the world frame with components across the slide as well
/// as along it, applied off the centre of mass, so the motion's turn of
/// each row is what keeps the runs equal), and the lever (rung E.1, the
/// tier's hinge: a 0.5 kg lever on a hinge on the world, its centre 0.1 m
/// off its axis and its `inertia` given, held up by a damped stay from the
/// frame and carrying a weight on a slide by a second damped cord, both
/// laid at a pretension off their balance so it rings; its `Q`, `W` and
/// `angle` move, so the turned runs compare a body that turns: at rung E.1
/// at most 3.5e-15 rad, 7.8e-13 rad/s and 1.7e-15 a component of `Q`
/// against bounds of 1.7e-7 rad, 5.5e-7 rad/s and 8.3e-8).
struct Rigid(&'static str);

impl Case for Rigid {
    fn name(&self) -> &'static str {
        self.0
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Invariance]
    }
}

// -- the spring's cases (rung E.2) ---------------------------------------------------------------------

/// A spring of the scene (rung E.2, `tendons.springs[]`) as the derivations
/// read it: its bodies (`body_b` left out: the world), its points in the
/// world at the lay, its stiffness k (N/m), its damping c (N s/m) and its
/// rest length L0 (m): `rest_length` where the scene gives it, else the
/// lay's length less `preload` / k (`preload` the force at the lay,
/// positive stretched, default 0: laid at rest).
struct Spring {
    body_a: String,
    body_b: Option<String>,
    a: [f64; 3],
    b: [f64; 3],
    k: f64,
    c: f64,
    l0: f64,
}

impl Spring {
    /// The spring's length at the lay (m).
    fn lay(&self) -> f64 {
        norm(sub(self.b, self.a))
    }
}

/// A body's point (its frame) in the world at the lay.
fn body_point(scene: &Json, name: &str, p: [f64; 3]) -> [f64; 3] {
    let b = body(scene, name);
    let pos = b.get("position").map_or([0.0; 3], v3);
    add(pos, qrot(body_turn(b), p))
}

/// The scene's springs between two points, in its order: a spring on a
/// joint (rung X.4; its entry names `joint`, no point) is left out, which
/// [`JointSpring::of`] reads.
fn springs(scene: &Json) -> Vec<Spring> {
    let Some(list) = scene.get("tendons").and_then(|t| t.get("springs")) else {
        return Vec::new();
    };
    arr(list)
        .iter()
        .filter(|s| s.get("joint").is_none())
        .map(|s| {
            let body_a = st(s, "body_a").to_string();
            let body_b = s.get("body_b").and_then(Json::as_str).map(str::to_string);
            let a = body_point(scene, &body_a, v3(path(s, &["point_a"])));
            let pb = v3(path(s, &["point_b"]));
            let b = body_b.as_deref().map_or(pb, |n| body_point(scene, n, pb));
            let k = num(path(s, &["stiffness"]));
            let lay = norm(sub(b, a));
            let l0 = s
                .get("rest_length")
                .map_or_else(|| lay - s.get("preload").map_or(0.0, num) / k, num);
            Spring {
                body_a,
                body_b,
                a,
                b,
                k,
                c: s.get("damping").map_or(0.0, num),
                l0,
            }
        })
        .collect()
}

/// The scene's one spring.
fn spring0(scene: &Json) -> Spring {
    let mut s = springs(scene);
    assert_eq!(s.len(), 1, "the case has one spring");
    s.remove(0)
}

/// A spring on the slide `name`, its other end held (a fixed body or the
/// world), laid along the slide: (its point on the slide, the other end,
/// s).  The slide's point moves by q a, so the spring's length is L(q) =
/// |o - p - q a| = L - s q exactly, s = ((o - p) . a) / L = +-1 (the other
/// end ahead of the slide's travel or behind it), and its stretch past its
/// rest length is x = x0 - s q, x0 = L - L0 (`preload` / k).  Its pull on
/// the slide, along a, is P s with P = k x + c x' (positive stretched), x'
/// = -s q': linear in q, as the cases' derivations need.
#[expect(
    clippy::many_single_char_names,
    reason = "the derivation's quantities, named as in the doc"
)]
fn on_slide(scene: &Json, sp: &Spring, name: &str) -> ([f64; 3], [f64; 3], f64) {
    let a = axis_of(scene, name);
    let (p, o, other) = if sp.body_a == name {
        (sp.a, sp.b, sp.body_b.as_deref())
    } else {
        assert_eq!(
            sp.body_b.as_deref(),
            Some(name),
            "the spring is on the slide {name}"
        );
        (sp.b, sp.a, Some(sp.body_a.as_str()))
    };
    assert!(
        other.is_none_or(|n| body(scene, n)
            .get("kind")
            .and_then(Json::as_str)
            .is_none_or(|k| k == "fixed")),
        "the spring's other end is held"
    );
    let d = sub(o, p);
    let s = dot(d, a) / norm(d);
    assert!(
        (s.abs() - 1.0).abs() < 1e-12,
        "the derivation needs the spring along the slide: (o - p) . a / L = {s}"
    );
    (p, o, s.signum())
}

/// The spring's pull on the slide `name` along its axis (N) with the slide
/// at q, from the geometry: k (L - L0) (o - p(q)) . a / L, the damper's part
/// (the run is read at rest) left out.
#[expect(
    clippy::many_single_char_names,
    reason = "the derivation's quantities, named as in the doc"
)]
fn spring_pull(scene: &Json, sp: &Spring, name: &str, q: f64) -> f64 {
    let (p, o, _) = on_slide(scene, sp, name);
    let a = axis_of(scene, name);
    let d = sub(o, add(p, scale(q, a)));
    let l = norm(d);
    sp.k * (l - sp.l0) * dot(d, a) / l
}

/// A weight's ringing settled under backward Euler (`StaticIncline`'s
/// bound, for a spring along its slide): the force the release leaves at
/// the end is at most F0 rho^n (w0 / `w_d`) (1 + c w0 / k), F0 the force
/// unbalanced at the release, n = T / h steps, rho = 1 / |1 - h lambda|
/// backward Euler's decay a step for lambda = -sigma + i `w_d`, w0 = sqrt(k
/// / m), sigma = c / 2m.
fn settled_left(scene: &Json, k: f64, c: f64, m: f64, f0: f64, h: f64) -> f64 {
    let w0 = (k / m).sqrt();
    let sigma = c / (2.0 * m);
    assert!(sigma < w0, "the derivation's transient is a ringing");
    let wd = (w0 * w0 - sigma * sigma).sqrt();
    let rho = 1.0 / (1.0 + h * sigma).hypot(h * wd);
    let steps = num(path(scene, &["scenario", "duration"])) / h;
    f0 * rho.powf(steps) * (w0 / wd) * (1.0 + c * w0 / k)
}

/// Case 1, the preloaded equilibrium (`CONTRIBUTING.md`, "Adding a
/// capability"): a weight m on a vertical slide, x positive down, hung from
/// the world by a spring along the slide, stiffness k and a damper c so it
/// settles, laid at a preload P0 = k x0 under its weight.  At rest k x = m
/// g, so the weight comes to x* = m g / k (with the slide's g . a for g, and
/// the spring's direction s: [`on_slide`]), a travel of q* = s x0 + m (g .
/// a) / k from where it was laid, down here as the preload is under the
/// weight.
///
/// The step does not move that answer, so this is a static case
/// (`StaticIncline`'s tolerance): the balance along the slide at the end,
/// m (g . a) + P s, held to `newton_tol` plus the force the release leaves
/// ([`settled_left`], asserted under a tenth of `newton_tol`), and the
/// travel to that force over k.  The damper's part of P, the run's rate at
/// the end times c, is inside the same bound (the transient's velocity is
/// what its factor 1 + c w0 / k carries).  It also runs in the invariance
/// tier: the spring on the world has a world point, which the motion moves
/// with the world ([`moved`]); and in the energy tier, its stored energy
/// and its damper's loss booked ([`books`], `damp` its one dissipation).
struct SpringPreload;

impl SpringPreload {
    /// (the travel at the balance, the transient's bound at the end).
    fn balance(scene: &Json, h: f64) -> (f64, f64) {
        let sp = spring0(scene);
        let (.., s) = on_slide(scene, &sp, "Weight");
        let m = mass(scene, "Weight");
        let ga = dot(gravity(scene), axis_of(scene, "Weight"));
        let x0 = sp.lay() - sp.l0;
        // m ga + s k (x0 - s q) = 0
        let q = s * x0 + m * ga / sp.k;
        let f0 = (m * ga + s * sp.k * x0).abs();
        assert!(f0 > 0.0, "the weight is laid off its balance");
        (q, settled_left(scene, sp.k, sp.c, m, f0, h))
    }
}

impl Case for SpringPreload {
    fn name(&self) -> &'static str {
        "spring_preload"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Static, Tier::Invariance, Tier::Energy]
    }
    fn dissipations(&self) -> &'static [&'static str] {
        &["damp"]
    }
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let (travel, left) = Self::balance(scene, h);
        let tol = newton_tol_of(scene);
        assert!(
            left <= tol / 10.0,
            "the transient left at the end ({left:e} N) is not under a tenth of newton_tol: \
             the case has not settled"
        );
        let force = tol + left;
        vec![
            Expected {
                quantity: "balance along the slide at the end (N)",
                value: 0.0,
                tol: force,
            },
            Expected {
                quantity: "travel at the end (m)",
                value: travel,
                tol: force / spring0(scene).k,
            },
        ]
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let sc = &out.run.scene;
        let sp = spring0(sc);
        let q = *out.run.dof("q", "Weight").last().unwrap();
        let ga = dot(gravity(sc), axis_of(sc, "Weight"));
        vec![
            mass(sc, "Weight") * ga + spring_pull(sc, &sp, "Weight", q),
            q,
        ]
    }
}

/// The leading terms' ratios D h / C of a damped ringing's decay and period
/// at the step h ([`DampedHang`]'s derivation).
fn ringing_band(sigma: f64, wd: f64, h: f64) -> (f64, f64) {
    (
        2.0 * h * sigma * (sigma * sigma - 3.0 * wd * wd) / (3.0 * (wd * wd - sigma * sigma)),
        h * wd * wd / (3.0 * sigma),
    )
}

/// The decay's and the period's expectations of a damped ringing (decay
/// rate sigma, `omega_d`) at the step h, [`DampedHang`]'s, with its band
/// asserted inside a quarter of [`ORDER_BAND`].
fn ringing(sigma: f64, wd: f64, h: f64) -> Vec<Expected> {
    let (decay, period) = ringing_band(sigma, wd, h);
    assert!(
        decay.abs().max(period.abs()) <= ORDER_BAND / 4.0,
        "the second-order terms are small at the step: D h / C {decay}, {period}"
    );
    let p = 2.0 * PI / wd;
    vec![
        Expected {
            quantity: "decay rate sigma (1/s)",
            value: sigma,
            tol: h * (wd * wd - sigma * sigma).abs(),
        },
        Expected {
            quantity: "period (s)",
            value: p,
            tol: 2.0 * h * sigma * p,
        },
    ]
}

/// Case 2, the natural frequency and the damped decay: a weight m on a
/// level slide (gravity across it), on a spring from a fixed wall along the
/// slide, stiffness k and damping c, its `rest_length` short of the lay, so
/// released it rings about the rest point: m x'' = -k x - c x', its travel
/// an envelope e^(-sigma t), sigma = c / 2m, on a ringing of period 2 pi /
/// `omega_d`, `omega_d` = sqrt(k / m - sigma^2).  The damped hang's law with
/// the spring for the cord ([`DampedHang`], whose step's derivation holds
/// unchanged): backward Euler's decay sigma + h (`omega_d`^2 - sigma^2) / 2
/// and period P (1 + h sigma) to first order, each tolerance twice its
/// leading term, D h / C ([`ringing_band`]) asserted small.  The reader is
/// the hang's ([`prony`]); the spring pushes as it pulls, so unlike the
/// cord nothing goes slack on the swing past the rest point.  The energy
/// tier holds its stored energy from the state at every frame and its
/// damper's loss booked (`damp`).
struct SpringRing;

impl Case for SpringRing {
    fn name(&self) -> &'static str {
        "spring_ring"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Convergence, Tier::Energy]
    }
    fn dissipations(&self) -> &'static [&'static str] {
        &["damp"]
    }
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let sp = spring0(scene);
        let _ = on_slide(scene, &sp, "Weight");
        assert!(
            dot(gravity(scene), axis_of(scene, "Weight")).abs() <= 1e-12,
            "the slide is level"
        );
        assert!(
            (sp.lay() - sp.l0).abs() > 0.0,
            "the spring is laid off its rest length"
        );
        let m = mass(scene, "Weight");
        let sigma = sp.c / (2.0 * m);
        let wd = (sp.k / m - sigma * sigma).sqrt();
        ringing(sigma, wd, h)
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let (sigma, period) = prony(&out.run.dof("q", "Weight"), 1.0 / out.run.rate());
        vec![sigma, period]
    }
}

/// A complex number (re, im), for the series case's quartic.
#[derive(Clone, Copy, Debug)]
struct Cx(f64, f64);

impl Cx {
    fn add(self, o: Cx) -> Cx {
        Cx(self.0 + o.0, self.1 + o.1)
    }
    fn sub(self, o: Cx) -> Cx {
        Cx(self.0 - o.0, self.1 - o.1)
    }
    fn mul(self, o: Cx) -> Cx {
        Cx(self.0 * o.0 - self.1 * o.1, self.0 * o.1 + self.1 * o.0)
    }
    fn div(self, o: Cx) -> Cx {
        let d = o.0 * o.0 + o.1 * o.1;
        Cx(
            (self.0 * o.0 + self.1 * o.1) / d,
            (self.1 * o.0 - self.0 * o.1) / d,
        )
    }
    fn re(x: f64) -> Cx {
        Cx(x, 0.0)
    }
    fn abs(self) -> f64 {
        self.0.hypot(self.1)
    }
}

/// Case 3, in series with a cord: a cord from the ceiling to a light link
/// m2 on a vertical slide, and the spring (k, damper c) from the link down
/// to the weight m on its own slide; one tension through both, so for a
/// link of no mass the weight rings on 1 / (1 / k + L0 / `EA`), the series
/// stiffness.  The link has a mass (a coordinate needs one), so the
/// derivation takes the two-mass system as it is: coordinates x1 (the link)
/// and x2 (the weight), both along their slides, M = diag(m2, m), K =
/// [[kc + k, -k], [-k, k]], C = c [[1, -1], [-1, 1]], kc = `EA` / L0 the cord's
/// stiffness (its tension `EA` (L / L0 - 1) is linear in x1 while it is
/// taut, L0 = L / (1 + T0 / `EA`) from its `pretension` T0).  The modes are
/// the roots of det(M s^2 + C s + K) = (m2 s^2 + c s + kc + k) (m s^2 +
/// c s + k) - (c s + k)^2 = 0, a quartic solved by Newton in the complex plane
/// from the series spring's estimate (the low mode: sqrt(`k_series` / m),
/// its damping c (kc / (k + kc))^2 / 2m) and from the link's own (the high
/// mode).  The low mode -sigma + i `omega_d` is the case's: its decay and
/// period are held as the damped hang's ([`ringing`]: backward Euler maps
/// each mode of a linear system to (1 - h lambda)^-1 a step, so the hang's
/// derivation holds mode by mode).  The series formula is the m2 -> 0
/// limit; the scene's m2 = m / 10 moves the low mode by about one per cent
/// (94.4 rad/s against the formula's sqrt(`k_series` / m), 95.3), against a
/// tolerance of a third of that, so the quartic carries it and the formula
/// would not do.
///
/// The lay: the cord's T0 is the spring's preload plus the link's weight, so
/// the link starts balanced and the release excites the high mode only by
/// the link's share of the swing; the reader skips the frames until
/// backward Euler's own decay of the high mode, |1 - h `lambda_hi`|^-n over
/// n steps, is under 1e-9, so the fit sees the low mode alone.  The cord
/// must stay taut for kc to hold: the reader asserts its tension never
/// reaches zero.  The energy tier holds the cord's and the spring's stored
/// energy from the state at every frame, and the damper's loss booked.
struct SpringCord;

impl SpringCord {
    /// The two modes (low, high), each -sigma + i `omega_d`.
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn modes(scene: &Json) -> (Cx, Cx) {
        let sp = spring0(scene);
        assert_eq!(
            (sp.body_a.as_str(), sp.body_b.as_deref()),
            ("Link", Some("Weight")),
            "the spring runs from the link to the weight"
        );
        let a = axis_of(scene, "Link");
        let along = sub(sp.b, sp.a);
        assert!(
            (dot(along, a) / norm(along) - 1.0).abs() < 1e-12
                && (dot(axis_of(scene, "Weight"), a) - 1.0).abs() < 1e-12,
            "the derivation needs the spring and both slides along one line"
        );
        let cab = cable0(scene);
        let nodes = arr(path(cab, &["nodes"]));
        assert_eq!(nodes.len(), 2, "one span, ceiling to link");
        let (top, end) = (node_world(scene, &nodes[0]), node_world(scene, &nodes[1]));
        let d = sub(end, top);
        assert!(
            (dot(d, a) / norm(d) - 1.0).abs() < 1e-12,
            "the cord along the link's slide"
        );
        let (ea, t0) = (num(path(cab, &["EA"])), num(path(cab, &["pretension"])));
        let kc = ea / (norm(d) / (1.0 + t0 / ea));
        let (k, c) = (sp.k, sp.c);
        let (m2, m) = (mass(scene, "Link"), mass(scene, "Weight"));
        let poly = |s: Cx| {
            let s2 = s.mul(s);
            let aa = Cx::re(m2).mul(s2).add(Cx::re(c).mul(s)).add(Cx::re(kc + k));
            let bb = Cx::re(m).mul(s2).add(Cx::re(c).mul(s)).add(Cx::re(k));
            let dd = Cx::re(c).mul(s).add(Cx::re(k));
            let da = Cx::re(2.0 * m2).mul(s).add(Cx::re(c));
            let db = Cx::re(2.0 * m).mul(s).add(Cx::re(c));
            let p = aa.mul(bb).sub(dd.mul(dd));
            let dp = da.mul(bb).add(aa.mul(db)).sub(Cx::re(2.0 * c).mul(dd));
            (p, dp)
        };
        let root = |mut s: Cx| {
            for _ in 0..200 {
                let (p, dp) = poly(s);
                s = s.sub(p.div(dp));
            }
            // the quartic's terms are of order k kc, and Newton leaves it at their rounding
            let (p, _) = poly(s);
            assert!(
                p.abs() <= 1e3 * f64::EPSILON * k * (kc + k),
                "the quartic's root converged: |p| = {}",
                p.abs()
            );
            s
        };
        let ks = 1.0 / (1.0 / k + 1.0 / kc);
        let share = kc / (k + kc);
        let low = root(Cx(-c * share * share / (2.0 * m), (ks / m).sqrt()));
        let high = root(Cx(-c / (2.0 * m2), ((k + kc) / m2).sqrt()));
        assert!(
            low.1 > 0.0 && high.1 > 0.0 && high.abs() > 3.0 * low.abs(),
            "two ringing modes, apart: {low:?} {high:?}"
        );
        (low, high)
    }
}

impl Case for SpringCord {
    fn name(&self) -> &'static str {
        "spring_cord"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Convergence, Tier::Energy]
    }
    fn dissipations(&self) -> &'static [&'static str] {
        &["damp"]
    }
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let (low, _) = Self::modes(scene);
        ringing(-low.0, low.1, h)
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a count of frames, positive and small"
    )]
    fn read(&self, out: &Out) -> Vec<f64> {
        let sc = &out.run.scene;
        let (_, high) = Self::modes(sc);
        let h = num(path(&out.run.meta, &["step"]));
        let dt = 1.0 / out.run.rate();
        let rho = 1.0 / Cx(1.0, 0.0).sub(Cx::re(h).mul(high)).abs();
        // the frames until rho^(steps) < 1e-9, steps = frames dt / h
        let skip = (1e-9_f64.ln() / rho.ln() * h / dt).ceil() as usize;
        assert!(
            out.run.a("tension").data.iter().all(|&t| t > 0.0),
            "the cord stays taut (its stiffness holds)"
        );
        let q = out.run.dof("q", "Weight");
        assert!(skip + 20 < q.len(), "frames left to fit after the skip");
        let (sigma, period) = prony(&q[skip..], dt);
        vec![sigma, period]
    }
}

/// Case 4, against a stop: case 1's vertical weight on its spring from the
/// world, undamped, with a stop under it (face a on a fixed floor, its
/// normal up, face b on the weight's underside) at a travel `q_s` past the
/// lay and short of the balance (`x_s` = x0 + `q_s` < x* = m g / k).  The
/// stop's law (`docs/model.md`, "Stops") makes its force F the gap's
/// multiplier, F >= 0, the gap >= 0 and their product zero, and gives no
/// energy back: the weight falls from rest (it reaches the stop: its free
/// swing runs to twice the balance's travel), strikes, stops dead, and
/// rests with F (`n_a` . a) = -(m (g . a) + P s) at every later frame, P = k
/// `x_s`, so F = m g - k `x_s` on the vertical.
///
/// Static, as nothing rings once it rests (the stop takes the weight's
/// whole momentum in its step): the stop's force at the end and at its
/// worst over the frames after the catch's own, and the travel at the end.
/// Their bounds: the stop's row holds a seated gap within `GAP_HOLD` (the
/// binary's `solver.gap_hold`) and its residual, `newton_tol` times its
/// compliance h^2 / m, so the travel is `q_s` to dq = (`GAP_HOLD` +
/// `newton_tol` h^2 / m) / |`n_a` . a|; the momentum row is exact to
/// `newton_tol`, a change of dq from one step to the next moves the
/// inertial force by up to m dq / h^2, and the spring's force by k dq, so F
/// is held to (`newton_tol` + m dq / h^2 + k dq) / |`n_a` . a|.
///
/// And the energy: resting at the stop, the record's balance (`in` less
/// the stored energy's change and the dissipations, none here) is the
/// energy the fall took that nothing books, E = m g (`x_s` - x0) - k (`x_s`^2 -
/// x0^2) / 2 (`CONTRIBUTING.md`'s): the catch's take and backward Euler's
/// own loss on the way down together, since the end state alone decides
/// their sum.  Its bound is the travel's dq times the net force there (the
/// balance's slope in the travel, F |`n_a` . a|) and the record's rounding,
/// `FLOOR_ULPS` eps n S (n steps, S the larger of `in` and the stored
/// energy).  The energy walk names the run in [`CATCHES`], whose catch term
/// bounds the jump, and the energy tier holds `in`, the kinetic and the
/// stored energy from the state at every frame (no dissipation booked: the
/// spring is undamped and the slide smooth).
struct SpringStop;

impl SpringStop {
    /// (`q_s`, F at rest, the balance E, `n_a` . a, the energy's scale).
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn rest(scene: &Json) -> (f64, f64, f64, f64, f64) {
        let sp = spring0(scene);
        let (.., s) = on_slide(scene, &sp, "Weight");
        assert!(sp.c == 0.0, "the case's spring is undamped");
        let a = axis_of(scene, "Weight");
        let stops = arr(path(scene, &["scenario", "stops"]));
        assert_eq!(stops.len(), 1, "one stop");
        let stop = &stops[0];
        assert_eq!(st(stop, "body_b"), "Weight", "face b is on the weight");
        assert!(
            body(scene, st(stop, "body_a"))
                .get("kind")
                .and_then(Json::as_str)
                .is_none_or(|k| k == "fixed"),
            "face a's body is fixed"
        );
        let face = |b: &str, f: &str| {
            let g = arr(path(body(scene, b), &["guides"]))
                .iter()
                .find(|g| st(g, "name") == f)
                .unwrap_or_else(|| panic!("{b}'s face {f}"));
            (
                body_point(scene, b, v3(path(g, &["point"]))),
                qrot(body_turn(body(scene, b)), v3(path(g, &["normal"]))),
            )
        };
        let (xa, na) = face(st(stop, "body_a"), st(stop, "face_a"));
        let (xb, _) = face("Weight", st(stop, "face_b"));
        let na = scale(1.0 / norm(na), na);
        let gap0 = dot(na, sub(xb, xa));
        let rate = dot(na, a);
        assert!(
            gap0 > 0.0 && rate < 0.0,
            "the gap is open and closes as the weight falls"
        );
        let qs = -gap0 / rate;
        let m = mass(scene, "Weight");
        let ga = dot(gravity(scene), a);
        let x0 = sp.lay() - sp.l0;
        let q_bal = s * x0 + m * ga / sp.k;
        assert!(
            qs > 0.0 && qs < q_bal,
            "the stop is past the lay and short of the balance: {qs} in (0, {q_bal})"
        );
        let x_s = x0 - s * qs;
        let f = -(m * ga + s * sp.k * x_s) / rate;
        assert!(
            f > 0.0,
            "the stop carries the weight's excess over the spring"
        );
        let e = m * ga * qs - sp.k * (x_s * x_s - x0 * x0) / 2.0;
        let scale_e = (m * ga * qs).abs().max(sp.k * x0.max(x_s).powi(2) / 2.0);
        (qs, f, e, rate, scale_e)
    }
}

impl Case for SpringStop {
    fn name(&self) -> &'static str {
        "spring_stop"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Static, Tier::Energy]
    }
    fn dissipations(&self) -> &'static [&'static str] {
        &[]
    }
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let (qs, f, e, rate, scale_e) = Self::rest(scene);
        let (tol, hold) = (newton_tol_of(scene), limit("gap_hold"));
        let m = mass(scene, "Weight");
        let k = spring0(scene).k;
        let dq = (hold + tol * h * h / m) / rate.abs();
        let df = (tol + m * dq / (h * h) + k * dq) / rate.abs();
        let steps = num(path(scene, &["scenario", "duration"])) / h;
        vec![
            Expected {
                quantity: "stop force at the end (N)",
                value: f,
                tol: df,
            },
            Expected {
                quantity: "stop force at its worst after the catch's frame (N)",
                value: f,
                tol: df,
            },
            Expected {
                quantity: "travel at the end (m)",
                value: qs,
                tol: dq,
            },
            Expected {
                quantity: "balance at the end: the energy the fall took (J)",
                value: e,
                tol: f * rate.abs() * dq + FLOOR_ULPS * f64::EPSILON * steps * scale_e,
            },
        ]
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let (_, f, ..) = Self::rest(&out.run.scene);
        let force = out.run.a("stop_force").col(0);
        let caught = force
            .iter()
            .position(|&x| x > 0.0)
            .expect("the weight lands on the stop");
        let worst = force[caught + 1..]
            .iter()
            .copied()
            .max_by(|x, y| (x - f).abs().total_cmp(&(y - f).abs()))
            .expect("frames after the catch's");
        let bal = ecol(&out.run, "balance");
        vec![
            *force.last().unwrap(),
            worst,
            *out.run.dof("q", "Weight").last().unwrap(),
            bal[bal.len() - 1],
        ]
    }
}

/// Case 5, slip under Coulomb friction: a weight m on a level slide (its
/// normal load the weight's m g, gravity across the axis), a friction
/// coefficient mu (`tendons.joints[]`: the static and the sliding one
/// equal), on an undamped spring from a wall along the slide, laid at x0 >
/// d, d = mu m g / k (the friction's limit over the stiffness, so it slips).
/// Each half swing is harmonic at omega = sqrt(k / m) about a centre d
/// against the motion: from a turn `x_n` the weight swings about `c_n` = d
/// sign(`x_n`) to `x_(n+1)` = 2 `c_n` - `x_n`, each turn 2 d nearer the middle,
/// |`x_n`| = x0 - 2 n d, and it sticks at the first turn with |`x_n`| <= d,
/// where k |`x_n`| no longer overcomes mu m g.  The scene's x0 puts (x0 - d) /
/// 2d half way between two integers, so the turn it sticks at is d from
/// either boundary (asserted: within a quarter of the half).
///
/// Backward Euler, a half swing at a time: about its centre the swing is
/// the undamped oscillator, which the method maps to z = 1 / (1 - i h
/// omega) a step, so the amplitude about the centre, `A_n` = |`x_n`| - d, is
/// multiplied over the pi / atan(h omega) steps of a half swing by rho =
/// (1 + h^2 omega^2)^(-pi / (2 atan(h omega))) = e^(-pi omega h / 2) to
/// third order, and `A_(n+1)` = rho `A_n` - 2d in place of `A_n` - 2d; a turn
/// falls inside a step where the speed is zero, an error of order h^2 in x.
/// So the turns at the step h are the recurrence's ([`SpringSlip::turns`]),
/// and the case holds the first two turns `x_1` and `x_2` (the run's extremes),
/// the turn it sticks at `x_f` (its last frame), and the friction's work
/// booked in `slide` (mu m g times the path, sum |`x_(n+1)` - `x_n`|, whose
/// exact value is k (x0^2 - `x_f`^2) / 2), each to its exact value within
/// twice the recurrence's own error at h; that error's ratio at h and h / 2
/// is asserted within half of [`ORDER_BAND`] of 2 (D h / C = -pi omega h /
/// 4 on the first turn, under 0.003 at the scene's step).  The frames are
/// read at the scene's `output_rate`, so a turn read as the extreme of the
/// frames is off by at most a dt^2 / 8 (a the acceleration there, under (k
/// x0 + mu m g) / m, dt the frames' spacing), which the tolerance adds and
/// the derivation asserts under a tenth of the method's error.  The energy
/// tier books the friction's work in `slide`, the case's one dissipation.
struct SpringSlip;

impl SpringSlip {
    /// The turns from x0 to the one it sticks at, the half swing's factor
    /// rho (1 exact): the recurrence, x the spring's stretch.
    fn turns(x0: f64, d: f64, rho: f64) -> Vec<f64> {
        let mut x = vec![x0];
        loop {
            let xn = *x.last().unwrap();
            if xn.abs() <= d {
                return x;
            }
            let c = d * xn.signum();
            x.push(c - rho * (xn - c));
            assert!(x.len() < 1000, "the swing sticks");
        }
    }

    /// The case's quantities from the turns: `x_1`, `x_2`, `x_f` and the
    /// friction's work, the friction's limit `n` (N) times the path.
    fn quantities(x: &[f64], n: f64) -> [f64; 4] {
        let path: f64 = x.windows(2).map(|w| (w[1] - w[0]).abs()).sum();
        [x[1], x[2], x[x.len() - 1], n * path]
    }

    /// (x0, d, omega, the friction's limit (N), s).
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn setting(scene: &Json) -> (f64, f64, f64, f64, f64) {
        let sp = spring0(scene);
        let (.., s) = on_slide(scene, &sp, "Weight");
        assert!(sp.c == 0.0, "the case's spring is undamped");
        let a = axis_of(scene, "Weight");
        let g = gravity(scene);
        assert!(dot(g, a).abs() <= 1e-12, "the slide is level");
        let joints = arr(path(scene, &["tendons", "joints"]));
        assert_eq!(joints.len(), 1, "one joint, the weight's");
        let mu = num(path(&joints[0], &["mu"]));
        let m = mass(scene, "Weight");
        let n = mu * m * norm(g);
        let d = n / sp.k;
        let x0 = sp.lay() - sp.l0;
        let half = (x0 - d) / (2.0 * d);
        assert!(
            x0 > d && (half - half.floor() - 0.5).abs() <= 0.25,
            "x0 slips and (x0 - d) / 2d = {half} is near a half"
        );
        (x0, d, (sp.k / m).sqrt(), n, s)
    }

    /// The half swing's factor at the step h.
    fn rho(omega: f64, h: f64) -> f64 {
        (1.0 + h * h * omega * omega).powf(-PI / (2.0 * (h * omega).atan()))
    }
}

impl Case for SpringSlip {
    fn name(&self) -> &'static str {
        "spring_slip"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Convergence, Tier::Energy]
    }
    fn dissipations(&self) -> &'static [&'static str] {
        &["slide"]
    }
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let (x0, d, omega, n, _) = Self::setting(scene);
        let exact = Self::turns(x0, d, 1.0);
        assert!(exact.len() >= 4, "two turns slipping before it sticks");
        assert_eq!(
            Self::turns(x0, d, Self::rho(omega, h)).len(),
            exact.len(),
            "it sticks at the same turn at the step"
        );
        let want = Self::quantities(&exact, n);
        let at = |h: f64| Self::quantities(&Self::turns(x0, d, Self::rho(omega, h)), n);
        let (e1, e2) = (at(h), at(h / 2.0));
        let dt = 1.0 / num(path(scene, &["scenario", "output_rate"]));
        let m = mass(scene, "Weight");
        let sampling = (spring0(scene).k * x0 + n) / m * dt * dt / 8.0;
        let names = [
            "first turn x_1 (m)",
            "second turn x_2 (m)",
            "where it sticks x_f (m)",
            "friction's work booked in slide (J)",
        ];
        (0..4)
            .map(|i| {
                let (c1, c2) = (e1[i] - want[i], e2[i] - want[i]);
                assert!(
                    (c1 / c2 - 2.0).abs() <= ORDER_BAND / 2.0,
                    "{}: the recurrence's error is first order at the step: ratio {}",
                    names[i],
                    c1 / c2
                );
                // the turns are read off the frames; x_f and the work are not
                let read = if i < 2 { sampling } else { 0.0 };
                assert!(
                    read <= c1.abs() / 10.0,
                    "{}: the frames resolve the turn",
                    names[i]
                );
                Expected {
                    quantity: names[i],
                    value: want[i],
                    tol: 2.0 * c1.abs() + read,
                }
            })
            .collect()
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let (x0, _, _, _, s) = Self::setting(&out.run.scene);
        let x: Vec<f64> = out
            .run
            .dof("q", "Weight")
            .iter()
            .map(|q| x0 - s * q)
            .collect();
        // the first turn is the far side (x0 > 0 swings through to x_1 < 0), the second the
        // extreme after it on the near side
        let i1 = (0..x.len()).min_by(|&i, &j| x[i].total_cmp(&x[j])).unwrap();
        let x2 = x[i1..].iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let slide = ecol(&out.run, "slide");
        vec![x[i1], x2, x[x.len() - 1], slide[slide.len() - 1]]
    }
}

// -- the handover to friction and its reverse (rung G.1, 1.7.1) -------------------------------------

/// The hoist both rung G.1 cases share (goal-v1.7.1's item 2, issue 0001's
/// class): two slides stacked, B on the world and C on B (C's joint entry
/// names B its `parent`), each with a constant `drag` and `mu` 0, on one
/// axis; one cord, `line`, from a motor's drum up over the fixed A, down
/// round B's foot and up again to a capstan on A (a via of several `turns`),
/// then up over B's head and down to C's foot; and a second cord,
/// `elastic`, from A up to C, laid at a pretension: the pull that falls
/// with C's stroke (a spring in the mechanics' sense, made a cord because
/// the format's `tendons.springs[]` cases are the spring's five: rung E.2).
///
/// The `line` is two things joined at the capstan.  From the drum to the
/// capstan it is a lowering line on B by a 2:1 purchase (its two spans
/// from A's head to B's foot); from the capstan to C it is a telescoping
/// chain (A's head over B's head to C's foot), whose length is 2 `q_B` -
/// `q_C` plus a constant, so while the capstan holds, C moves twice B's
/// travel.  Each via on a section has the friction table's `cord` against
/// `section`; the capstan's `cord` against `capstan`, its angle theta the
/// bend plus 2 pi a turn.  Across a slipping via the tension changes by
/// e^(mu theta), larger on the side the cord slides toward.
///
/// Issue 0001's minimal scene has the same parts: its drum's `ACE` cords
/// are lowering line and chain joined by a 7-turn capstan on A, and the
/// bisection (`.external/handoff/report.md`) found this pair of slides the
/// smallest shape that keeps its stop.  (The reverse, [`ChainCatch`], takes
/// 14 turns: its doc says why.)
struct Hoist {
    /// The slides' common unit axis, gravity's component along it.
    a: [f64; 3],
    ga: f64,
    m_b: f64,
    m_c: f64,
    d_b: f64,
    d_c: f64,
    /// The line's node points in the world at the lay (the drum's
    /// take-off for its first), each node's body.
    p: Vec<[f64; 3]>,
    on: Vec<String>,
    /// e^(mu theta) at each node (1 at the ends).
    ratio: Vec<f64>,
    /// The capstan's node (the inner node with `turns`).
    cap: usize,
    ea: f64,
    /// The drum's radius, the motor's stall torque, no-load speed and
    /// the drum's inertia about its axis.
    r: f64,
    stall: f64,
    noload: f64,
    inertia: f64,
    /// The elastic cord: `EA`, its rest length, its length at the lay.
    e_ea: f64,
    e_l0: f64,
    e_lay: f64,
}

/// A cable by name.
fn cable_named<'a>(scene: &'a Json, name: &str) -> &'a Json {
    arr(path(scene, &["tendons", "cables"]))
        .iter()
        .find(|c| st(c, "name") == name)
        .unwrap_or_else(|| panic!("no cable {name}"))
}

/// The unit vector of v.
fn unit(v: [f64; 3]) -> [f64; 3] {
    scale(1.0 / norm(v), v)
}

impl Hoist {
    #[expect(
        clippy::too_many_lines,
        clippy::many_single_char_names,
        reason = "one scene's geometry read in the derivation's order, named as in the doc"
    )]
    fn of(scene: &Json) -> Self {
        let a = axis_of(scene, "B");
        assert!(
            norm(sub(a, axis_of(scene, "C"))) <= 1e-12,
            "B and C slide on one axis"
        );
        let joints = arr(path(scene, &["tendons", "joints"]));
        let joint = |b: &str| {
            joints
                .iter()
                .find(|j| st(j, "body") == b)
                .unwrap_or_else(|| panic!("{b}'s joint entry"))
        };
        let (jb, jc) = (joint("B"), joint("C"));
        assert!(
            jb.get("parent").is_none() && st(jc, "parent") == "B",
            "B slides on the world, C on B"
        );
        for j in [jb, jc] {
            assert!(
                num(path(j, &["mu"])) == 0.0,
                "the joints' friction is their drag alone"
            );
        }
        let line = cable_named(scene, "line");
        let nodes = arr(path(line, &["nodes"]));
        let n = nodes.len();
        assert_eq!(st(&nodes[0], "type"), "drum", "the line starts on the drum");
        assert_eq!(st(&nodes[n - 1], "type"), "end", "the line ends on C");
        assert_eq!(st(&nodes[n - 1], "body"), "C", "the line ends on C");
        // the drum's take-off: of the two tangent points from node 1 to the drum's circle, the
        // one where turning the drum positively about its axis pays cord out toward node 1
        let drum = &nodes[0];
        let db = body(scene, st(drum, "body"));
        let w = unit(qrot(body_turn(db), v3(path(drum, &["axis"]))));
        let c0 = node_world(scene, drum);
        let r = num(path(drum, &["radius"]));
        assert!(
            drum.get("pitch").is_none_or(|p| num(p) == 0.0),
            "one turn's radius: no pitch"
        );
        let p1 = node_world(scene, &nodes[1]);
        let d = sub(p1, c0);
        let dp = sub(d, scale(dot(d, w), w));
        let (dd, along) = (norm(dp), scale(dot(d, w), w));
        let (e1, e2) = (unit(dp), cross(w, unit(dp)));
        let (cosb, sinb) = (r / dd, (1.0 - (r / dd).powi(2)).sqrt());
        let take = [1.0, -1.0]
            .iter()
            .map(|s| {
                add(
                    c0,
                    add(along, scale(r, add(scale(cosb, e1), scale(s * sinb, e2)))),
                )
            })
            .find(|t| dot(unit(sub(p1, *t)), cross(w, sub(*t, c0))) > 0.0)
            .expect("a take-off that pays out toward node 1");
        let mut p = vec![take];
        p.extend(nodes[1..].iter().map(|nd| node_world(scene, nd)));
        let on: Vec<String> = nodes.iter().map(|nd| st(nd, "body").to_string()).collect();
        let cord = st(line, "material");
        let mut ratio = vec![1.0; n];
        let mut cap = 0;
        for k in 1..n - 1 {
            let nd = &nodes[k];
            assert_eq!(st(nd, "type"), "via", "the line's inner nodes are vias");
            let turns = nd.get("turns").map_or(0.0, num);
            if turns > 0.0 {
                assert_eq!(cap, 0, "one capstan");
                cap = k;
            }
            // the angle between the spans in and out, by atan2 (acos of a cosine near 1, a cord
            // straight through the capstan, loses half the digits)
            let (ui, uo) = (unit(sub(p[k], p[k - 1])), unit(sub(p[k + 1], p[k])));
            let bend = norm(cross(ui, uo)).atan2(dot(ui, uo));
            let mat = nd.get("material").map_or_else(
                || st(body(scene, st(nd, "body")), "material"),
                |m| m.as_str().unwrap_or_default(),
            );
            ratio[k] = (mu(scene, cord, mat) * (bend + 2.0 * PI * turns)).exp();
        }
        assert!(cap > 0, "the line's capstan");
        // a span between two bodies runs along the axis, so the slides' travel leaves the
        // directions as laid (a span on one body keeps its own)
        for k in 0..n - 1 {
            let u = unit(sub(p[k + 1], p[k]));
            assert!(
                on[k] == on[k + 1] || norm(cross(u, a)) <= 1e-12,
                "the line's span {k} runs along the axis"
            );
        }
        let m = arr(path(scene, &["drives"]));
        assert_eq!(m.len(), 1, "one drive, the drum's motor");
        assert_eq!(st(&m[0], "type"), "motor", "the drum's motor");
        // the drum's inertia about its axis: its `inertia` (about its centre, in its frame)
        // turned onto the axis (its frame's: the drum node's axis is in the drum's frame)
        let inertia = {
            let rows: Vec<Vec<f64>> = arr(path(db, &["inertia"]))
                .iter()
                .map(common::nums)
                .collect();
            let wl = unit(v3(path(drum, &["axis"])));
            (0..3)
                .map(|x| (0..3).map(|y| wl[x] * rows[x][y] * wl[y]).sum::<f64>())
                .sum::<f64>()
        };
        assert!(
            db.get("com").is_none(),
            "the drum's centre on its axis: its inertia is its own"
        );
        let el = cable_named(scene, "elastic");
        let en = arr(path(el, &["nodes"]));
        assert_eq!(en.len(), 2, "the elastic cord: one span, A to C");
        assert_eq!(st(&en[1], "body"), "C", "the elastic cord pulls C");
        let (pa, pc) = (node_world(scene, &en[0]), node_world(scene, &en[1]));
        assert!(
            norm(cross(unit(sub(pa, pc)), a)) <= 1e-12 && dot(sub(pc, pa), a) > 0.0,
            "the elastic cord runs along the axis, A's end below C's: L(q) = lay + q"
        );
        let (e_ea, e_lay) = (num(path(el, &["EA"])), norm(sub(pa, pc)));
        let pre = num(path(el, &["pretension"]));
        Self {
            a,
            ga: dot(gravity(scene), a),
            m_b: mass(scene, "B"),
            m_c: mass(scene, "C"),
            d_b: num(path(jb, &["drag"])),
            d_c: num(path(jc, &["drag"])),
            p,
            on,
            ratio,
            cap,
            ea: num(path(line, &["EA"])),
            r,
            stall: num(path(&m[0], &["stall_torque"])),
            noload: num(path(&m[0], &["noload_speed"])),
            inertia,
            e_ea,
            e_l0: e_lay / (1.0 + pre / e_ea),
            e_lay,
        }
    }

    /// The elastic cord's pull on C along the axis with C at q (its span
    /// along the axis, A's end below C's: L(q) = `e_lay` + q), and its
    /// stiffness `EA` / L0.
    fn pull(&self, q: f64) -> f64 {
        let l = self.e_lay + q;
        -self.e_ea * (l / self.e_l0 - 1.0)
    }
    fn stiffness(&self) -> f64 {
        self.e_ea / self.e_l0
    }

    /// The along-axis force the line's segment tensions `t` put on body `b`.
    fn force_on(&self, t: &[f64], b: &str) -> f64 {
        let n = self.p.len();
        (0..n)
            .filter(|&k| self.on[k] == b)
            .map(|k| {
                let mut f = 0.0;
                if k > 0 {
                    f += t[k - 1] * dot(unit(sub(self.p[k - 1], self.p[k])), self.a);
                }
                if k + 1 < n {
                    f += t[k] * dot(unit(sub(self.p[k + 1], self.p[k])), self.a);
                }
                f
            })
            .sum()
    }

    /// The tensions when the cord slides over every via toward the drum (a
    /// winding), segment 0 at `t0`: each segment's is the one before it over
    /// the via's e^(mu theta).
    fn winding(&self, t0: f64) -> Vec<f64> {
        let mut t = vec![t0];
        for k in 1..self.p.len() - 1 {
            t.push(t[k - 1] / self.ratio[k]);
        }
        t
    }

    /// The steady lowering's tensions with C's chain segment at `t_end`:
    /// the cord slides toward C over every section's via (each segment's
    /// is the one before it times the via's e^(mu theta)), and the capstan
    /// holds, so the line's part (segments 0 to cap - 1) is set by B's
    /// balance with both slides sliding down at their drags.
    fn lowering(&self, t_end: f64) -> Vec<f64> {
        let n = self.p.len() - 1;
        let mut up = vec![1.0];
        for k in 1..self.cap {
            up.push(up[k - 1] * self.ratio[k]);
        }
        let mut down = vec![1.0; n - self.cap];
        for k in (0..n - self.cap - 1).rev() {
            down[k] = down[k + 1] / self.ratio[self.cap + k + 1];
        }
        let chain: Vec<f64> = down.iter().map(|x| x * t_end).collect();
        let mut t = vec![0.0; self.cap];
        t.extend(chain);
        let mut unit_line = up.clone();
        unit_line.extend(vec![0.0; n - self.cap]);
        // B: line + chain + m_B g_a + d_B (B slides down, its drag along +a) - d_C (C's drag's
        // reaction on its parent) = 0, the line's part linear in its first segment's tension
        let alpha = self.force_on(&unit_line, "B");
        let rest = self.force_on(&t, "B") + self.m_b * self.ga + self.d_b - self.d_c;
        let t0 = -rest / alpha;
        for k in 0..self.cap {
            t[k] = t0 * up[k];
        }
        t
    }

    /// The chain's tension at C in the steady lowering with C at q: C's
    /// balance, its drag along +a as it slides down.
    fn chain_end(&self, q: f64) -> f64 {
        let n = self.p.len();
        let u = dot(unit(sub(self.p[n - 2], self.p[n - 1])), self.a);
        -(self.pull(q) + self.m_c * self.ga + self.d_c) / u
    }
}

/// G.1's first case, the handover to friction (goal-v1.7.1's item 2):
/// the [`Hoist`] lowered at a steady speed by its motor (the duty ramped
/// from 0 to 1 over its first row, then held), C pulled down by the elastic
/// cord, both slides sliding at their drags.  Issue 0001's retraction, two
/// sections of it: the stack lowered while the pull that holds the chain
/// taut falls with the stroke, the chain going slack across sliding slides
/// and their drag taking the load.
///
/// The steady lowering is a statics (constant speeds; the motor's slowing,
/// below, is the one acceleration, and is bounded): C's balance along the
/// axis gives the chain's tension at C,
///
///   `T_C` = -(P(q) + `m_C` (g . a) + `d_C`) / (u . a),
///
/// P(q) the elastic cord's pull along the axis (`EA` (L / L0 - 1), L
/// falling one for one with C's travel) and u the chain's last span's
/// direction from C, so `T_C` is linear in C's stroke and is zero at the
/// **slack stroke** `q_s`, where the pull has fallen to C's drag less its
/// weight along the axis (`d_C` + `m_C` (g . a), the issue's statics: "the
/// last chain holds while the spring pulls more than F's drag less its
/// weight along the axis").  The case reads the chain's tension at two
/// frames of the steady lowering and extends its line to zero: that is the
/// run's slack stroke, held to `q_s` within the balance's error over the
/// pull's slope, `EA` / L0, times the extrapolation's lever (the frames'
/// distance from `q_s` over their spacing).  The balance itself is held at
/// the first frame (the chain's tension less `T_C`).  Its error has three
/// parts, each bounded:
///
/// - `newton_tol`, the momentum row's acceptance;
/// - C's inertia: the motor runs at w = w0 (1 + `T_0` r / `T_s`) on its line
///   (`T_0` the line's tension at the drum, carried by the motor's
///   torque-speed line `T_s` (1 - w / w0) and the drum), so as `T_0` falls
///   with the pull, the drum slows by w0 r / `T_s` d`T_0`/dt and C, at r w,
///   decelerates by r times that, d`T_0`/dt = |d`T_0`/dP| (`EA` / L0) r w,
///   w at most w0 (1 + `T_0`(lay) r / `T_s`) and d`T_0`/dP from B's balance
///   ([`Hoist::lowering`]); and the cords' own stretch, each segment's
///   `T_k` `L_k` / `EA`, changes at a rate that changes too (its tension
///   falls while its span lengthens), at most 2 |d`T_k`/dt| |d`L_k`/dt| /
///   `EA` with each span's rate at most C's speed: on the 3-turn
///   neighbour that runs, 2.3 % of the drum's term (C at 2.309e-3 m/s^2
///   against r w' = 2.257e-3);
/// - what is left of the ramp's transient: the line's stretch against the
///   motor's damping, `c_m` = `T_s` / w0 at the drum, a mode of the stack's
///   travel `q_B` with stiffness K = `EA` |alpha gamma| / sum(`rho_k` `L_k`), damping
///   c = `c_m` |alpha gamma| / r^2 and mass M = `m_B` + `m_C` (`dq_C/dq_B`)^2 + I
///   (gamma / r)^2 (gamma = the line's length change a unit of B's travel,
///   2; alpha = B's force a unit of the drum's tension; `rho_k` each line
///   segment's share of it; `dq_C/dq_B` = 2, the chain's): asserted
///   overdamped, its slow root lambda = (c - sqrt(c^2 - 4 K M)) / 2M decays by
///   backward Euler's 1 / (1 + h lambda) a step, from at most the motor's
///   stall pull on B, `T_s` |alpha| / r; the first frame is taken where that
///   is under a tenth of `newton_tol`.
///
/// The capstan holds the chain while the line's side is at most e^(mu
/// theta) the chain's; the frames are asserted before it slips ([`Hoist`]'s
/// tensions at the lay's pull and C's fastest travel, r w).
///
/// After it, the course is not a closed form of the scene: the capstan
/// slips, the slack chain's cord feeds the line, C sticks on B, and the
/// pair drops in a few catches of the line (the 1.7.0 neighbour that runs,
/// stall torque 0.3 N m, shows it).  What is a closed form is the **coast**
/// that ends it: the line slack, C stuck on B, the pair M = `m_B` + `m_C` on
/// the elastic cord against B's drag, a Coulomb oscillator about the centre
/// `q_c` where P(`q_c`) + M (g . a) + `d_B` = 0 (the line's own statics: it
/// lets go there), stiffness `EA` / L0, w = sqrt((`EA` / L0) / M).  From the
/// centre at speed v it swings a quarter to its turn and sticks there: the
/// turn is v / w from the centre, and under backward Euler v / w times the
/// square root of [`SpringSlip`]'s half swing's factor rho (the recurrence's
/// z = 1 / (1 - i h w) a step, a quarter of the phase).  The case reads v
/// where the run's last swing crosses `q_c` (linear between its frames) and
/// holds the turn over the recurrence's, less one.  Backward Euler's map is
/// exact on Z = (q - `q_c`) + i v / w (|Z| shrinks by (1 + h^2 w^2)^(-1/2) a
/// step and turns by atan(h w)), so what is left is the step grid's and the
/// frames': the crossing and the turn each fall inside a step, the count of
/// steps between them off the quarter's by at most one, (h w)^2 on |Z|, and
/// the turn's residual phase, under atan(h w), (h w)^2 / 2 on its cosine; v
/// read between frames dt apart near its peak, (w dt)^2 / 8.  Newton's
/// acceptance, a force of `newton_tol` on the pair's row each step, moves
/// the oscillator by at most `newton_tol` L0 / `EA`, at the crossing's
/// reading and at the turn: twice that over the turn A, which the case
/// asserts under a tenth of the grid's and frames' share (as [`SpringSlip`]
/// asserts its frames resolve its turns), so the tolerance is that share
/// and a tenth.  The row is Static's, not Convergence's: it holds the
/// recurrence at h, not the error's order, and it must tell the recurrence
/// from the continuous turn v / w, which is 1 / sqrt(rho) - 1 away: the
/// tolerance is asserted under a quarter of that (rung G.1, attempt 2,
/// after the verifier found attempt 1's tolerance, twice |1 - sqrt(rho)|
/// plus w h, wider than the factor it tests).
///
/// At rest both cords are slack and each joint's friction is **the load
/// above it**: on C, -(P + `m_C` (g . a)); on B, -(P + (`m_B` + `m_C`) (g .
/// a)) (C's static friction's reaction is B's load).  Each is held to
/// `newton_tol` (the joint rows' acceptance) plus the rounding of the
/// pull, 8 eps of it.
struct FrictionHandover;

impl FrictionHandover {
    /// (the duty's ramp's end, the first frame's time, the second's).
    #[expect(
        clippy::float_cmp,
        reason = "the scene's duty table, its numbers as written"
    )]
    fn frames(scene: &Json, h: f64) -> (f64, f64, f64) {
        let duty = arr(path(&arr(path(scene, &["drives"]))[0], &["duty"]));
        assert!(
            duty.len() == 3
                && common::nums(&duty[0]) == [0.0, 0.0]
                && common::nums(&duty[1])[1] == 1.0
                && common::nums(&duty[2])[1] == 1.0,
            "the duty ramps from 0 to 1 over its first row and holds"
        );
        let ramp = common::nums(&duty[1])[0];
        let s = Self::settle(scene, h);
        let ta = ramp + s;
        let tb = ta + (Self::slip_lower(scene) - ta) / 2.0;
        assert!(tb > ta, "the frames are in the steady lowering");
        let dt = 1.0 / num(path(scene, &["scenario", "output_rate"]));
        (
            (ramp / dt).ceil() * dt,
            (ta / dt).ceil() * dt,
            (tb / dt).floor() * dt,
        )
    }

    /// The time after the ramp's end that the transient takes to fall under
    /// a tenth of `newton_tol` (the struct's doc).
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn settle(scene: &Json, h: f64) -> f64 {
        let hs = Hoist::of(scene);
        let (k, c, m, f0) = Self::line_mode(&hs);
        assert!(
            c * c >= 16.0 * k * m,
            "the line's mode is overdamped (zeta >= 2)"
        );
        let lambda = (c - (c * c - 4.0 * k * m).sqrt()) / (2.0 * m);
        // n steps with f0 (1 + h lambda)^-n <= newton_tol / 10
        let n = ((f0 * 10.0 / newton_tol_of(scene)).ln() / (h * lambda).ln_1p()).ceil();
        n * h
    }

    /// The line's mode against the motor (the struct's doc): (K, c, M, the
    /// stall's pull on B).
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn line_mode(hs: &Hoist) -> (f64, f64, f64, f64) {
        let n = hs.p.len() - 1;
        let t = hs.lowering(1.0);
        let t0 = t[0];
        let rho: Vec<f64> = t[..hs.cap].iter().map(|x| x / t0).collect();
        let mut unit_line = rho.clone();
        unit_line.extend(vec![0.0; n - hs.cap]);
        let alpha = hs.force_on(&unit_line, "B").abs();
        // gamma: the line's length change a unit of B's travel, from its spans' directions
        let gamma: f64 = (0..hs.cap)
            .map(|k| {
                let u = unit(sub(hs.p[k + 1], hs.p[k]));
                let da = if hs.on[k + 1] == "B" { 1.0 } else { 0.0 };
                let db = if hs.on[k] == "B" { 1.0 } else { 0.0 };
                (da - db) * dot(u, hs.a)
            })
            .sum::<f64>()
            .abs();
        let compliance: f64 = (0..hs.cap)
            .map(|k| rho[k] * norm(sub(hs.p[k + 1], hs.p[k])))
            .sum();
        let k = hs.ea * alpha * gamma / compliance;
        let cm = hs.stall / hs.noload;
        let c = cm * alpha * gamma / (hs.r * hs.r);
        let m = hs.m_b + 4.0 * hs.m_c + hs.inertia * (gamma / hs.r).powi(2);
        (k, c, m, hs.stall * alpha / hs.r)
    }

    /// The pull at which the capstan slips, and the earliest time C can
    /// reach it (at the motor's fastest, from the lay).
    fn slip_lower(scene: &Json) -> f64 {
        let hs = Hoist::of(scene);
        let held = |q: f64| {
            let t = hs.lowering(hs.chain_end(q));
            hs.ratio[hs.cap] * t[hs.cap] - t[hs.cap - 1]
        };
        // the capstan holds at the lay and lets go before the chain's statics reach zero
        let qs = Self::slack(&hs);
        assert!(held(0.0) > 0.0, "the capstan holds at the lay");
        assert!(
            held(qs) < 0.0,
            "the capstan lets go before the chain's zero"
        );
        let (mut lo, mut hi) = (qs, 0.0);
        for _ in 0..100 {
            let mid = f64::midpoint(lo, hi);
            if held(mid) > 0.0 {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        let wmax = Self::wmax(&hs);
        hi.abs() / (hs.r * wmax)
    }

    /// The motor's fastest: w0 (1 + `T_0` r / `T_s`), `T_0` the line's at the lay.
    fn wmax(hs: &Hoist) -> f64 {
        hs.noload * (1.0 + hs.lowering(hs.chain_end(0.0))[0] * hs.r / hs.stall)
    }

    /// The slack stroke `q_s`: C's balance's zero.
    fn slack(hs: &Hoist) -> f64 {
        // P(q) + m_C g_a + d_C = 0, P linear: -EA ((lay + q) / L0 - 1)
        let target = -(hs.m_c * hs.ga + hs.d_c);
        (1.0 - target / hs.e_ea) * hs.e_l0 - hs.e_lay
    }

    /// C's inertia's bound on the steady balance (the struct's doc).
    fn inertia(hs: &Hoist) -> f64 {
        let dt0dp = {
            let a = hs.lowering(hs.chain_end(0.0))[0];
            let b = hs.lowering(hs.chain_end(-0.01))[0];
            ((a - b) / (hs.pull(0.0) - hs.pull(-0.01))).abs()
        };
        // C's speed at most r w_max; the drum's tension falls at dT_0/dP (EA / L0) that, the
        // chain's at C at (EA / L0) that
        let v = hs.r * Self::wmax(hs);
        let (drum_rate, end_rate) = (dt0dp * hs.stiffness() * v, hs.stiffness() * v);
        let t = hs.lowering(1.0);
        let n = t.len();
        let line: f64 = t[..hs.cap].iter().map(|x| x / t[0]).sum();
        let chain: f64 = t[hs.cap..].iter().map(|x| x / t[n - 1]).sum();
        let slowing = hs.r * hs.noload * hs.r / hs.stall * drum_rate;
        let stretch = 2.0 * (drum_rate * line + end_rate * chain) * v / hs.ea;
        hs.m_c * (slowing + stretch)
    }

    /// The steady lowering's two rows read from the run (the struct's
    /// doc): the chain's tension at C less its statics at the first frame,
    /// and the slack stroke its line through the two frames extends to.
    /// Also [`HandoverCorner`]'s (rung G.3b).
    fn lowering_rows(out: &Out) -> (f64, f64) {
        let sc = &out.run.scene;
        let hs = Hoist::of(sc);
        let (_, ta, tb) = Self::frames(sc, step_of(sc));
        let t = &out.run.t;
        let at = |x: f64| {
            t.iter()
                .position(|&y| (y - x).abs() <= 1e-9)
                .unwrap_or_else(|| panic!("a frame at {x}"))
        };
        let (ia, ib) = (at(ta), at(tb));
        let qc = out.run.dof("q", "C");
        let chain = Self::chain_at_c(out);
        let balance = chain[ia] - hs.chain_end(qc[ia]);
        let slope = (chain[ib] - chain[ia]) / (qc[ib] - qc[ia]);
        (balance, qc[ib] - chain[ib] / slope)
    }

    /// The chain's tension at C, the line's last segment, every frame.
    fn chain_at_c(out: &Out) -> Vec<f64> {
        let last = Hoist::of(&out.run.scene).p.len() - 2;
        out.run
            .a("tension")
            .col(out.run.idx("segments", &format!("line:{last}")))
    }

    /// The coast's centre: P(`q_c`) + (`m_B` + `m_C`) (g . a) + `d_B` = 0.
    fn centre(hs: &Hoist) -> f64 {
        let target = -((hs.m_b + hs.m_c) * hs.ga + hs.d_b);
        (1.0 - target / hs.e_ea) * hs.e_l0 - hs.e_lay
    }

    /// The coast's step grid's and frames' share of its error, relative to
    /// the turn, at the step h (the struct's doc).
    fn coast_grid(scene: &Json, h: f64) -> f64 {
        let hs = Hoist::of(scene);
        let w = (hs.stiffness() / (hs.m_b + hs.m_c)).sqrt();
        let dt = 1.0 / num(path(scene, &["scenario", "output_rate"]));
        1.5 * (h * w).powi(2) + (w * dt).powi(2) / 8.0
    }
}

impl Case for FrictionHandover {
    fn name(&self) -> &'static str {
        "friction_handover"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Static]
    }
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let hs = Hoist::of(scene);
        let tol = newton_tol_of(scene);
        let qs = Self::slack(&hs);
        let (_, ta, tb) = Self::frames(scene, h);
        // the frames are between the lay and q_s, each at most |q_s| from it, and C covers at
        // least r w0 a second (w >= w0) between them
        let lever = (qs.abs() * 2.0) / (hs.r * hs.noload * (tb - ta));
        let force = tol + Self::inertia(&hs) + tol / 10.0;
        // the coast's tolerance: the grid's and frames' share and the tenth Newton's may take
        // (asserted in read), under a quarter of backward Euler's own effect on the turn
        let coast = Self::coast_grid(scene, h) * 1.1;
        let w = (hs.stiffness() / (hs.m_b + hs.m_c)).sqrt();
        let method = 1.0 / SpringSlip::rho(w, h).sqrt() - 1.0;
        assert!(
            coast <= method / 4.0,
            "the coast's tolerance ({coast:e}) is not under a quarter of backward Euler's own \
             effect on the turn ({method:e})"
        );
        let rest = tol + 8.0 * f64::EPSILON * hs.pull(Self::centre(&hs)).abs();
        vec![
            Expected {
                quantity: "chain's tension at C less its statics, steady lowering (N)",
                value: 0.0,
                tol: force,
            },
            Expected {
                quantity: "slack stroke q_s, where the pull is C's drag less its weight (m)",
                value: qs,
                tol: force * lever / hs.stiffness(),
            },
            Expected {
                quantity: "coast: the turn over the recurrence's, less one",
                value: 0.0,
                tol: coast,
            },
            Expected {
                quantity: "C's friction at rest less the load above it (N)",
                value: 0.0,
                tol: rest,
            },
            Expected {
                quantity: "B's friction at rest less the load above it (N)",
                value: 0.0,
                tol: rest,
            },
        ]
    }
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn read(&self, out: &Out) -> Vec<f64> {
        let sc = &out.run.scene;
        let hs = Hoist::of(sc);
        let h = step_of(sc);
        let (balance, slack) = Self::lowering_rows(out);
        let qc = out.run.dof("q", "C");
        let vb = out.run.dof("v", "B");
        // the coast: the frames from the last one that moved back to the last crossing of the
        // centre, v there linear between its frames
        let n = qc.len();
        // at rest backward Euler's stuck joint holds the rate at zero to the solve's resolution
        let still = (0..n)
            .rev()
            .find(|&i| vb[i].abs() > 1e-12)
            .map_or(0, |i| i + 1);
        assert!(still < n, "the stack comes to rest");
        let centre = Self::centre(&hs);
        let cross = (1..still)
            .rev()
            .find(|&i| (qc[i - 1] - centre) * (qc[i] - centre) <= 0.0)
            .expect("the last swing crosses the centre");
        let f = (centre - qc[cross - 1]) / (qc[cross] - qc[cross - 1]);
        let v = vb[cross - 1] + f * (vb[cross] - vb[cross - 1]);
        let w = (hs.stiffness() / (hs.m_b + hs.m_c)).sqrt();
        let turn = (qc[n - 1] - centre).abs();
        let recurrence = v.abs() / w * SpringSlip::rho(w, h).sqrt();
        // Newton's share, twice newton_tol L0 / EA over the turn, is under a tenth of the
        // grid's and frames' (the struct's doc)
        let newton = 2.0 * newton_tol_of(sc) / hs.stiffness() / turn;
        assert!(
            newton <= Self::coast_grid(sc, h) / 10.0,
            "the coast's turn ({turn:e} m) is too short for Newton's acceptance to be a tenth of \
             the step's share of its error"
        );
        let fr = out.run.a("friction");
        let (fb, fc) = (
            fr.last()[out.run.idx("friction", "B|")],
            fr.last()[out.run.idx("friction", "C|B")],
        );
        let p = hs.pull(qc[n - 1]);
        vec![
            balance,
            slack,
            turn / recurrence - 1.0,
            fc + p + hs.m_c * hs.ga,
            fb + p + (hs.m_b + hs.m_c) * hs.ga,
        ]
    }
}

/// G.3b's case, the handover at a corner (rung G.3b, issue 0001's stall at
/// 3.431337 s after G.3's rescue): [`FrictionHandover`]'s hoist with its
/// capstan at 14 turns where that case's has 7, run to 0.7 s, just past the
/// handover.  The stall's class: as the line goes slack across the sliding
/// slides, the chain's segment from the capstan to B's head comes to rest at
/// its slack corner within one double of its strain (its route over its
/// rest length 1 +- 2 ulp), while the residual stands on other rows (B's and
/// C's momentum, 2.6e-7 N).  G.3's breakpoint search
/// (`Solver::rescue_search`) stops at that corner every iteration (alpha
/// ~6e-10), and on 1.7.0's solver with G.3's rescue the run stops at
/// 0.692223 s, "the step does not converge" (and at 0.693006 s at half the
/// step).  The issue's minimal scene stops at 3.431337 s the same way, on
/// another cord's 0.93 mm segment (G.3b's notes, attempt 1's chain).  At 7
/// turns the corner is not reached within a double and the case is
/// [`FrictionHandover`]; at 11, 12 and 13 turns the scene runs on 1.7.0's
/// solver too (rung G.3b's scan, its record).
///
/// **What the run does past the handover** (rung G.3b, attempt 3, after
/// attempt 2's verifier found its doc's "the chain slack after the
/// handover" read on the last frame only).  Past `q_s` C no longer needs
/// the chain, but the stack is not held: until C reaches the coast's
/// centre `q_c` ([`FrictionHandover::centre`], where the elastic's pull and
/// the stack's weight equal B's drag), their sum exceeds `d_B`, so B keeps
/// sliding and the drum's line keeps lowering it.  The motor pays the line
/// out at its speed; the line goes slack, B falls ahead of the drum, the
/// line catches it again and goes slack again (here slack from 0.6735 s,
/// caught at 0.6875 to 0.6905 s with up to 0.43 N in the chain at C, slack
/// again from 0.691 s).  The stall is in the second slack phase.
///
/// The answers are closed forms of the scene, each [`FrictionHandover`]'s
/// or a balance that holds on **every** frame past `q_s` the run gives
/// (none is read on one frame chosen by the end's phase):
///
/// - the steady lowering's balance at C and the **slack stroke** `q_s`,
///   [`FrictionHandover`]'s first two rows with their tolerances (the
///   capstan's turns enter only through e^(mu theta) in [`Hoist`]'s
///   tensions, which those derivations read from the scene);
/// - **B slides at its drag**: C is above `q_c` at the end (asserted), so on
///   every frame past `q_s` B moves (asserted, its rate over backward
///   Euler's stuck resolution, 1e-12 m/s) and its joint's friction is its
///   drag, `d_B`; the worst frame is read, to the friction row's
///   acceptance, `newton_tol`;
/// - **C slides on B at its drag**: on every frame past `q_s` where C's rate
///   on B is over that resolution its friction is `d_C`, the worst read, to
///   `newton_tol` (where C sticks on B it is held, under `d_C`);
/// - **B's fall while the line is slack**: on every pair of consecutive
///   frames past `q_s` at both of which every line segment carries at most
///   tau = (the line's inner nodes) `newton_tol` and C slides on B, the forces
///   on B are its weight, its drag against its motion and C's sliding
///   friction, all constant, so backward Euler's rate changes by exactly
///   their sum over `m_B` a step and the frames' difference of `v_B` over
///   their interval is `a_B` = g . a - sgn(`v_B`) `d_B` / `m_B` + sgn(`v_C` -
///   `v_B`) `d_C` / `m_B` (g . a here, `d_B` = `d_C`).  The tolerance: B's
///   momentum row, its joint's friction row and C's accept `newton_tol`
///   each, and the line pulls each of B's vias by at most its two segments'
///   tau; over `m_B`, with the frames' rates' rounding (2 eps |v| / dt, |v|
///   taken as twice the drum's fastest line speed, r `w_max`).  At
///   least ten such pairs are asserted (here 24, in two slack phases).  A
///   frame pair the line catches B within is outside this by tens of m/s^2
///   (the catch at 0.6875 s: +34 to +102 m/s^2 against -9.81).
///
/// The row the stall decides is the run reaching its end: a run that stops
/// is a failed row naming the stop ([`every_ladder_case_holds`]).
struct HandoverCorner;

impl HandoverCorner {
    /// The tension every line segment carries at most on a frame the case
    /// calls slack: the line's inner nodes' count times `newton_tol` (the
    /// struct's doc).
    #[expect(
        clippy::cast_precision_loss,
        reason = "a node count, far inside f64's integers"
    )]
    fn slack_bound(hs: &Hoist, tol: f64) -> f64 {
        (hs.p.len() - 2) as f64 * tol
    }

    /// The along-axis force the slack line may put on B at most: two
    /// segments' bound at each of B's vias (the struct's doc).
    #[expect(
        clippy::cast_precision_loss,
        reason = "a node count, far inside f64's integers"
    )]
    fn line_on_b(hs: &Hoist, tol: f64) -> f64 {
        let vias = hs.on[1..hs.on.len() - 1]
            .iter()
            .filter(|b| *b == "B")
            .count();
        2.0 * vias as f64 * Self::slack_bound(hs, tol)
    }
}

impl Case for HandoverCorner {
    fn name(&self) -> &'static str {
        "handover_corner"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Static]
    }
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let hs = Hoist::of(scene);
        let tol = newton_tol_of(scene);
        assert!(
            FrictionHandover::centre(&hs) < FrictionHandover::slack(&hs),
            "the coast's centre is past the slack stroke: the stack is not held at q_s"
        );
        let mut ex = FrictionHandover.derive(scene, h);
        ex.truncate(2);
        ex.push(Expected {
            quantity: "B's friction on every frame past q_s, sliding: its drag (N)",
            value: hs.d_b,
            tol,
        });
        ex.push(Expected {
            quantity: "C's friction on every frame past q_s it slides on B: its drag (N)",
            value: hs.d_c,
            tol,
        });
        // B moving down and C sliding down on it, the lowering's directions (asserted in read);
        // the rates' rounding with |v| under twice the drum's fastest line speed
        let dt = 1.0 / num(path(scene, &["scenario", "output_rate"]));
        let vmax = FrictionHandover::wmax(&hs) * hs.r * 2.0;
        ex.push(Expected {
            quantity: "B's acceleration while the line is slack and C slides on B (m/s^2)",
            value: hs.ga + (hs.d_b - hs.d_c) / hs.m_b,
            tol: (3.0 * tol + Self::line_on_b(&hs, tol)) / hs.m_b + 2.0 * f64::EPSILON * vmax / dt,
        });
        ex
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let sc = &out.run.scene;
        let hs = Hoist::of(sc);
        let tol = newton_tol_of(sc);
        let (balance, slack) = FrictionHandover::lowering_rows(out);
        let t = &out.run.t;
        let qc = out.run.dof("q", "C");
        let (vb, vc) = (out.run.dof("v", "B"), out.run.dof("v", "C"));
        let n = qc.len();
        let qs = FrictionHandover::slack(&hs);
        let i0 = qc
            .iter()
            .position(|&q| q < qs)
            .expect("C passes the slack stroke");
        assert!(
            qc[n - 1] > FrictionHandover::centre(&hs),
            "C is above the coast's centre at the end: the stack is not held"
        );
        // backward Euler's stuck joint holds the rate at zero to the solve's resolution
        let still = 1e-12;
        assert!(
            vb[i0..].iter().all(|v| v.abs() > still),
            "B slides on every frame past q_s"
        );
        let worst = |xs: &mut dyn Iterator<Item = f64>, at: f64| {
            xs.fold(at, |w, x| {
                if (x - at).abs() > (w - at).abs() {
                    x
                } else {
                    w
                }
            })
        };
        let fr = out.run.a("friction");
        let (jb, jc) = (
            out.run.idx("friction", "B|"),
            out.run.idx("friction", "C|B"),
        );
        let fb = worst(&mut (i0..n).map(|i| fr.row(i)[jb].abs()), hs.d_b);
        let sliding = |i: usize| (vc[i] - vb[i]).abs() > still;
        let fc = worst(
            &mut (i0..n).filter(|&i| sliding(i)).map(|i| fr.row(i)[jc].abs()),
            hs.d_c,
        );
        // the frames where the line is slack and C slides on B
        let tension = out.run.a("tension");
        let line: Vec<usize> = (0..hs.p.len() - 1)
            .map(|k| out.run.idx("segments", &format!("line:{k}")))
            .collect();
        let bound = Self::slack_bound(&hs, tol);
        let free = |i: usize| sliding(i) && line.iter().all(|&j| tension.row(i)[j] <= bound);
        let pairs: Vec<usize> = (i0..n - 1).filter(|&i| free(i) && free(i + 1)).collect();
        assert!(
            pairs.len() >= 10,
            "at least ten frame pairs past q_s with the line slack and C sliding on B ({})",
            pairs.len()
        );
        assert!(
            pairs
                .iter()
                .all(|&i| [i, i + 1].iter().all(|&k| vb[k] < 0.0 && vc[k] < vb[k])),
            "on them B moves down and C slides down on it"
        );
        let expected = hs.ga + (hs.d_b - hs.d_c) / hs.m_b;
        let fall = worst(
            &mut pairs
                .iter()
                .map(|&i| (vb[i + 1] - vb[i]) / (t[i + 1] - t[i])),
            expected,
        );
        vec![balance, slack, fb, fc, fall]
    }
}

/// G.1's second case, the reverse (goal-v1.7.1's item 2): the [`Hoist`]
/// at rest, both slides held by their drags (C under the elastic cord's
/// pull and its weight, `P` + `m_C` |g . a| under `d_C`), the line laid
/// **slack** by s (its `slack`: the whole cord, line and chain, longer than
/// its route), and the motor winding in at a constant small duty u from t =
/// 0.  The drum takes the slack in while every tension is zero; the line
/// then comes taut over the stuck slides, slides over each via toward the
/// drum and pulls the chain taut through the capstan, which slips (the chain
/// is anchored on the stuck C), and the stack does not move: the motor
/// stalls.  Issue 0001's other half: a slack chain coming taut across stuck
/// sections (mk2's bare cycle stopped on 1.4.0 at its chains' catch).
///
/// The capstan's 14 turns are twice the issue's 7 (rung G.1, attempt 2):
/// the issue's own minimal scene, its chains laid slack, stops at its catch
/// with its 7 and 3 turns in series, and this shape needs one capstan of
/// about 13.5 turns at mu 0.1 for the same; `.external/handoff/report.md`
/// gives the bisection.  On 1.7.0 the scene stops *at* the catch (at or
/// after `t_s`, below, with the chain at C taut: 1.46e-5 N on its last
/// frame).  Its one-number neighbours (rung G.1, attempt 3) do not all stop
/// there, and which do is part of the case's meaning:
///
/// - **at the catch** (the stop at or after their own `t_s`, the chain at C
///   taut): slack 1e-3 m, duty -0.003, drag 0.8 N, the elastic cord's
///   pretension 0.1 N, the section vias' mu 0.1, stall torque 0.2 and 0.5;
/// - **before the catch** (the stop before their own `t_s`, the chain at C
///   at zero): 15, 16 and 20 turns, slack 2e-4 m, duty -0.01 and -0.02,
///   the section vias' mu 0, `EA` 20000.  On the turns axis only 14 stops at
///   the catch: 11, 12 and 13 run, and 15 and above stop earlier;
/// - **run**: 11, 12 and 13 turns, `EA` 2000, and three that are not this
///   event: slack 2e-3 m (its `t_s`, 2 s, is after the run's end), drag 0.3
///   N and pretension 0.6 N (the stack is not held: C's load passes its
///   drag and the line comes taut within 0.01 s).
///
/// So the case's red is the catch on six axes, not a lone tuned number.
/// (Attempt 1 laid the line at rest, zero slack and zero tension: that run
/// stopped in its first step, a start that is not a catch, and any slack
/// from 1e-12 m on ran at 7 turns.)
///
/// **The catch.**  Unloaded, the motor's drum (inertia I, the motor's
/// damping `c_m` = `T_s` / w0) spins up to |u| w0 with the time constant
/// I / `c_m`, so it has wound in the slack s, at radius r, no sooner than
/// `t_s` = s / (r |u| w0) and no later than `t_s` + I / `c_m`.  Until then
/// the cord is slack: the case reads the line's tension at the drum at the
/// last frame before `t_s` and holds it at zero to the drum row's acceptance,
/// `newton_tol` / r (the slack is an event of the run, not its start:
/// `t_s` is asserted at least ten frames in).  What 1.7.0 does there is
/// measured, not derived (rung G.1, attempt 3, frames at 10 kHz): in every
/// neighbour above that reached it, from about 0.987 `t_s` on (a lead of
/// 1.28 to 1.34 % of `t_s`, across slack and duty) the line at the drum
/// carries 1e-7 to 3e-6 N while the chain at C carries none, and the
/// neighbours that stop before the catch stop in that window.  The frame
/// this row reads (here `t_s` = 0.0005 / (0.005 x 0.005 x 40) = 0.5 s, so
/// the frame at 0.49 s at 100 a second) is ahead of it (0.4934 s here), and
/// in the neighbours that run (11, 12 and 13 turns, `EA` 2000) the line
/// carries at most 2.3e-8 N up to it, under the row's 2e-6.
///
/// **The stall.**  At the stall the drum is still and the motor's torque is
/// `T_s` |u|; the drum's torque from its span is `T_0` r (1 + `T_0` / 2
/// `EA`) (the force conjugate to the drum segment's rest length,
/// `solver.rs`'s), so `T_0` = `EA` (sqrt(1 + 2 `T_s` |u| / (r `EA`)) - 1).
/// The cord last slid toward the drum at every via, the capstan's
/// included, so each segment's tension is the one before it over the via's
/// e^(mu theta) ([`Hoist::winding`]).  The stack is stuck, so each joint's
/// friction is what balances its body: on C, -(the line's pull on C + P +
/// `m_C` (g . a)); on B, C's friction (its reaction on its parent) less the
/// line's pull on B and `m_B` (g . a).  The rows: the line's tension at the
/// drum before the catch; at the stall, at the drum, at the capstan on
/// either side, at C, and the two frictions, at the last frame.
///
/// The tolerance: the drum's row accepts a torque of `newton_tol`, a
/// tension of `newton_tol` / r; each via's row a force of `newton_tol`,
/// passed on through e^(-mu theta); each friction its body's row's
/// `newton_tol` plus its cords' errors; plus the transient left.  The
/// **settling bound**: with the stack stuck the drum winds the line against
/// its stretch from the catch on, the tension's error x = `T_0` - T obeying
/// I x'' = -`c_m` x' - K r^2 x, K = `EA` / sum(`rho_k` `L_k`) the line's
/// stiffness at the drum (`rho_k` each segment's share of `T_0`, `L_k` its
/// length at the lay, the drum's span from its take-off), overdamped
/// (asserted), with roots `lambda_s` < `lambda_f`.  At the catch x = `T_0`
/// and x' = -K r w, the drum's speed w at most |u| w0, so x is A
/// e^(-`lambda_s` t) + B e^(-`lambda_f` t) with |A| <= (`lambda_f` `T_0` + K r
/// |u| w0) / (`lambda_f` - `lambda_s`) and |B| <= (`lambda_s` `T_0` + K r |u|
/// w0) / (`lambda_f` - `lambda_s`); backward Euler keeps the modes and takes
/// each by 1 / (1 + h lambda) a step, over the steps from the latest catch,
/// `t_s` + I / `c_m`, to the end.  The force left, |A| (1 + h
/// `lambda_s`)^-n + |B| (1 + h `lambda_f`)^-n, is asserted under a tenth of
/// `newton_tol`.
struct ChainCatch;

impl ChainCatch {
    /// (the tensions at the stall, the duty's size).
    #[expect(
        clippy::float_cmp,
        reason = "the scene's duty table, its numbers as written"
    )]
    fn stall(scene: &Json) -> (Vec<f64>, f64) {
        let hs = Hoist::of(scene);
        let duty = arr(path(&arr(path(scene, &["drives"]))[0], &["duty"]));
        let u = common::nums(&duty[0])[1];
        assert!(
            duty.iter().all(|r| common::nums(r)[1] == u) && u < 0.0,
            "a constant duty, winding in"
        );
        let t0 = hs.ea * ((1.0 + 2.0 * hs.stall * u.abs() / (hs.r * hs.ea)).sqrt() - 1.0);
        (hs.winding(t0), u.abs())
    }

    /// The catch's window (the struct's doc): (`t_s`, `t_s` + I / `c_m`).
    fn catch(scene: &Json) -> (f64, f64) {
        let hs = Hoist::of(scene);
        let (_, u) = Self::stall(scene);
        let s = num(path(cable_named(scene, "line"), &["slack"]));
        assert!(s > 0.0, "the line is laid slack");
        let ts = s / (hs.r * u * hs.noload);
        (ts, ts + hs.inertia / (hs.stall / hs.noload))
    }

    /// The last frame before the earliest catch, asserted ten frames in.
    fn before(scene: &Json) -> f64 {
        let dt = 1.0 / num(path(scene, &["scenario", "output_rate"]));
        let (ts, _) = Self::catch(scene);
        let f = ((ts / dt).ceil() - 1.0) * dt;
        assert!(
            f >= 10.0 * dt,
            "the catch ({ts} s) is at least ten frames into the run"
        );
        f
    }

    /// The transient left at the end (the struct's doc).
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn left(scene: &Json, h: f64) -> f64 {
        let hs = Hoist::of(scene);
        let (t, u) = Self::stall(scene);
        let compliance: f64 = (0..t.len())
            .map(|k| t[k] / t[0] * norm(sub(hs.p[k + 1], hs.p[k])))
            .sum();
        let k = hs.ea / compliance;
        let kth = k * hs.r * hs.r;
        let (i, c) = (hs.inertia, hs.stall / hs.noload);
        assert!(c * c > 4.0 * i * kth, "the drum's winding is overdamped");
        let disc = (c * c - 4.0 * i * kth).sqrt();
        let (ls, lf) = ((c - disc) / (2.0 * i), (c + disc) / (2.0 * i));
        let rate = k * hs.r * u * hs.noload;
        let (a, b) = (
            (lf * t[0] + rate) / (lf - ls),
            (ls * t[0] + rate) / (lf - ls),
        );
        let (_, late) = Self::catch(scene);
        let n = ((num(path(scene, &["scenario", "duration"])) - late) / h).floor();
        assert!(n > 0.0, "the run goes on after the catch");
        a * (1.0 + h * ls).powf(-n) + b * (1.0 + h * lf).powf(-n)
    }

    /// The frictions at the stall (C's, B's).
    fn frictions(scene: &Json, t: &[f64]) -> (f64, f64) {
        let hs = Hoist::of(scene);
        let fc = -(hs.force_on(t, "C") + hs.pull(0.0) + hs.m_c * hs.ga);
        let fb = fc - hs.force_on(t, "B") - hs.m_b * hs.ga;
        (fc, fb)
    }
}

impl Case for ChainCatch {
    fn name(&self) -> &'static str {
        "chain_catch"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Static]
    }
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let hs = Hoist::of(scene);
        let tol = newton_tol_of(scene);
        let left = Self::left(scene, h);
        assert!(
            left <= tol / 10.0,
            "the transient left at the end ({left:e} N) is not under a tenth of newton_tol: \
             the case has not settled"
        );
        let _ = Self::before(scene);
        let (t, _) = Self::stall(scene);
        let mut err = vec![tol / hs.r + left];
        for k in 1..t.len() {
            err.push(err[k - 1] / hs.ratio[k] + tol);
        }
        let (fc, fb) = Self::frictions(scene, &t);
        let n = t.len();
        let on = |b: &str| -> f64 {
            (0..n)
                .filter(|&k| hs.on[k] == b || hs.on[k + 1] == b)
                .map(|k| err[k])
                .sum()
        };
        let (ec, eb) = (tol + on("C"), 2.0 * tol + on("C") + on("B"));
        let cap = hs.cap;
        vec![
            Expected {
                quantity: "line's tension at the drum, the last frame before the catch (N)",
                value: 0.0,
                tol: tol / hs.r,
            },
            Expected {
                quantity: "line's tension at the drum, the motor's stall (N)",
                value: t[0],
                tol: err[0],
            },
            Expected {
                quantity: "line's tension into the capstan (N)",
                value: t[cap - 1],
                tol: err[cap - 1],
            },
            Expected {
                quantity: "chain's tension out of the capstan (N)",
                value: t[cap],
                tol: err[cap],
            },
            Expected {
                quantity: "chain's tension at C (N)",
                value: t[n - 1],
                tol: err[n - 1],
            },
            Expected {
                quantity: "C's friction, stuck: the load on it (N)",
                value: fc,
                tol: ec,
            },
            Expected {
                quantity: "B's friction, stuck: the load on it (N)",
                value: fb,
                tol: eb,
            },
        ]
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let sc = &out.run.scene;
        let hs = Hoist::of(sc);
        let n = hs.p.len() - 1;
        let ten = out.run.a("tension");
        let col = |k: usize| out.run.idx("segments", &format!("line:{k}"));
        let seg = |k: usize| ten.last()[col(k)];
        let before = Self::before(sc);
        let i = out
            .run
            .t
            .iter()
            .position(|&y| (y - before).abs() <= 1e-9)
            .unwrap_or_else(|| panic!("a frame at {before}"));
        let fr = out.run.a("friction");
        vec![
            ten.col(col(0))[i],
            seg(0),
            seg(hs.cap - 1),
            seg(hs.cap),
            seg(n - 1),
            fr.last()[out.run.idx("friction", "C|B")],
            fr.last()[out.run.idx("friction", "B|")],
        ]
    }
}

// -- the twisted segment (rung J.2, 1.9.0) --------------------------------------------------------------

/// The event a twisted segment's slack raises, by the name the stroke case
/// reads it by: goal-v1.9.0's item 4, "the cord's slack over a twisted
/// segment is an event of its own (the fabric bunching), one per spell".
/// Rung J.4 writes it; a rung that names it otherwise renames it here.
const TWIST_SLACK: &str = "twist_slack";

/// A twisted segment as its scene lays it (goal-v1.9.0's item 1): the
/// cord's first segment, between two `end` nodes, the first carrying the
/// `twist` (`radius` r, `turns` n0, `axis` u in its body's frame).  At
/// coordinates q1 (the first node's body's) and q2 (the second's), the
/// twist is theta = 2 pi n0 + q1 (a1 . u) - q2 (a2 . u), a a hinge's
/// axis (a slide or a fixed body turns nothing; the owner's ruling 1 of
/// 2026-11-25: the hinges' coordinates since the lay along each chain,
/// projected on the twist's axis, a hinge about another axis refused), the
/// reach is S = u . (p2 - p1), the nodes' points moved by their slides'
/// travel (S0 at the lay; signed, as only S^2 enters), and the helix's
/// length is P = sqrt(S^2 + (r theta)^2).  The cord is laid as every
/// segment is ("Cords"), from P0 = P at the lay: at rest L0 = P0, at a
/// `pretension` T0 L0 = P0 / (1 + T0 / `EA`), with `slack` s L0 = P0 + s.
/// Its tension is the cord's law on P: `EA` (P / L0 - 1) when P > L0, else
/// zero; its generalised force on a coordinate is -T dP/dq: on a slide
/// along the axis -T S (a . u) / P, on a hinge -T r^2 theta (a . u) / P.
///
/// The lay is the drawn pose here: every case's angle tables start at
/// zero (asserted), so "since the lay" is "since the scene's pose", and
/// the derivations need not choose between them.
struct Twist {
    /// The cable's name.
    cable: String,
    /// r (m).
    r: f64,
    /// 2 pi n0 (rad).
    theta0: f64,
    /// S0, the reach at the lay (m, signed along u).
    s0: f64,
    /// The share of each node's body's coordinate in the twist: a hinge's
    /// a . u (+-1), else 0; the first's adds, the second's takes away.
    turn: [f64; 2],
    /// The share of each node's body's coordinate in the reach: a slide's
    /// a . u, else 0; the second's adds, the first's takes away.
    reach: [f64; 2],
    /// The two nodes' bodies.
    bodies: [String; 2],
    /// `EA` (N), `damping` (s; 0 when left out), L0 (m).
    ea: f64,
    beta: f64,
    l0: f64,
}

impl Twist {
    fn of(scene: &Json) -> Self {
        let cab = cable0(scene);
        let nodes = arr(path(cab, &["nodes"]));
        assert_eq!(nodes.len(), 2, "a twisted segment between two `end` nodes");
        let tw = path(&nodes[0], &["twist"]);
        let bodies = [0, 1].map(|k| st(&nodes[k], "body").to_string());
        let u = unit(qrot(
            body_turn(body(scene, &bodies[0])),
            v3(path(tw, &["axis"])),
        ));
        for d in scene.get("drives").map_or(&[][..], arr) {
            if let Some(rows) = d.get("angle") {
                assert!(
                    num(&arr(&arr(rows)[0])[1]) == 0.0,
                    "{}: an angle table from zero, so the lay is the drawn pose",
                    st(d, "body")
                );
            }
        }
        let share = |k: usize, kind: &str| {
            let b = body(scene, &bodies[k]);
            if st(b, "kind") == kind {
                dot(axis_of(scene, &bodies[k]), u)
            } else {
                0.0
            }
        };
        let turn = [share(0, "hinge"), share(1, "hinge")];
        for t in turn {
            assert!(
                t == 0.0 || (t.abs() - 1.0).abs() <= 1e-12,
                "a hinge turning about the twist's axis (the owner's ruling 1)"
            );
        }
        let r = num(path(tw, &["radius"]));
        let theta0 = 2.0 * PI * tw.get("turns").map_or(0.0, num);
        let s0 = dot(
            u,
            sub(node_world(scene, &nodes[1]), node_world(scene, &nodes[0])),
        );
        let p0 = s0.hypot(r * theta0);
        let ea = num(path(cab, &["EA"]));
        let l0 = match (cab.get("pretension"), cab.get("slack")) {
            (Some(t0), _) => p0 / (1.0 + num(t0) / ea),
            (None, Some(s)) => p0 + num(s),
            (None, None) => p0,
        };
        Twist {
            cable: st(cab, "name").to_string(),
            r,
            theta0,
            s0,
            turn,
            reach: [share(0, "slide"), share(1, "slide")],
            bodies,
            ea,
            beta: cab.get("damping").map_or(0.0, num),
            l0,
        }
    }
    /// theta at the coordinates (q1, q2).
    fn theta(&self, q: [f64; 2]) -> f64 {
        self.theta0 + q[0] * self.turn[0] - q[1] * self.turn[1]
    }
    /// S at the coordinates (q1, q2).
    fn reach_at(&self, q: [f64; 2]) -> f64 {
        self.s0 + q[1] * self.reach[1] - q[0] * self.reach[0]
    }
    /// P at the coordinates (q1, q2).
    fn helix(&self, q: [f64; 2]) -> f64 {
        self.reach_at(q).hypot(self.r * self.theta(q))
    }
    /// The cord's law on a length P (N), undamped.
    fn tension(&self, p: f64) -> f64 {
        if p > self.l0 {
            self.ea * (p / self.l0 - 1.0)
        } else {
            0.0
        }
    }
    /// The segment's tension column in a run.
    fn column(&self, out: &Out) -> Vec<f64> {
        out.run
            .a("tension")
            .col(out.run.idx("segments", &format!("{}:0", self.cable)))
    }
}

/// A coordinate's angle table (the drive's rows), if it has one.
fn angle_rows(scene: &Json, name: &str) -> Option<Vec<(f64, f64)>> {
    scene
        .get("drives")
        .map_or(&[][..], arr)
        .iter()
        .find(|d| st(d, "body") == name && d.get("type").and_then(Json::as_str) == Some("angle"))
        .map(|d| {
            arr(path(d, &["angle"]))
                .iter()
                .map(|r| {
                    let r = common::nums(r);
                    (r[0], r[1])
                })
                .collect()
        })
}

/// Where a coordinate's table holds it at the end, and from when: (its last
/// value, the time of the first row from which it no longer moves); (0, 0)
/// with no table (a fixed body, or a free coordinate the derivation solves).
fn held(scene: &Json, name: &str) -> (f64, f64) {
    let Some(rows) = angle_rows(scene, name) else {
        return (0.0, 0.0);
    };
    let last = rows[rows.len() - 1].1;
    let from = rows
        .iter()
        .rev()
        .take_while(|r| r.1.total_cmp(&last).is_eq())
        .last()
        .map_or(0.0, |r| r.0);
    (last, from)
}

/// A weight hung on a twisted segment at a held twist, at its balance.
struct Hang {
    /// The weight's travel q* (m).
    q: f64,
    /// S and P there (m).
    s: f64,
    p: f64,
    /// The tension there (N).
    t: f64,
    /// The axial stiffness k = -df/dq (N/m), and the cord's damper along
    /// the slide c (N s/m).
    k: f64,
    c: f64,
    /// The weight's slide's share of the reach, w = a . u.
    w: f64,
    /// The weight's mass (kg) and gravity along its slide (m/s^2).
    m: f64,
    ga: f64,
    /// The twist held (rad).
    theta: f64,
}

/// The balance of the second node's body, a slide of mass m, on the
/// twisted segment at the first's held coordinate q1 (its table's last
/// value; zero for a fixed body).  Along the slide, gravity's m (g . a)
/// against the cord's T dP/dq = T S w / P (w = a . u):
///
///   f(q) = m (g . a) - `EA` (1 / L0 - 1 / P) S w,  S = S0 + w q,
///
/// T / P = `EA` (1 / L0 - 1 / P) for a taut cord.  Its slope is -k, k =
/// `EA` w^2 (1 / L0 - (r theta)^2 / P^3), from dP/dq = S w / P and d(S /
/// P)/dS = (r theta)^2 / P^3; Newton on f from the lay converges to the
/// last bit in a few iterations (`StaticIncline`'s balance, the helix's
/// for the line), and T follows.  The cord's damper pulls `EA` `damping`
/// e' with e' = (dP/dq) q' / L0, so along the slide it is c = `EA`
/// `damping` (S w / P)^2 / L0.
#[expect(
    clippy::many_single_char_names,
    reason = "the derivation's quantities, named as in the doc"
)]
fn twisted_hang(scene: &Json, tw: &Twist) -> Hang {
    let (q1, _) = held(scene, &tw.bodies[0]);
    let slide = &tw.bodies[1];
    assert_eq!(
        st(body(scene, slide), "kind"),
        "slide",
        "the weight on a slide"
    );
    let (w, m) = (tw.reach[1], mass(scene, slide));
    let ga = dot(gravity(scene), axis_of(scene, slide));
    let theta = tw.theta([q1, 0.0]);
    let cc = (tw.r * theta).powi(2);
    let at = |q: f64| {
        let s = tw.s0 + w * q;
        let p = s.hypot(tw.r * theta);
        let f = m * ga - tw.ea * (1.0 / tw.l0 - 1.0 / p) * s * w;
        let k = tw.ea * w * w * (1.0 / tw.l0 - cc / (p * p * p));
        (f, k, s, p)
    };
    let mut q = 0.0;
    for _ in 0..50 {
        let (f, k, ..) = at(q);
        q += f / k;
    }
    let (f, k, s, p) = at(q);
    // f's terms are EA S w / L0 and EA S w / P, which cancel to the weight: f is resolved to a
    // few epsilons of the first
    assert!(
        f.abs() <= 8.0 * f64::EPSILON * tw.ea * (s * w).abs() / tw.l0,
        "the balance's Newton converged: f = {f}"
    );
    assert!(p > tw.l0, "the cord taut at the balance");
    Hang {
        q,
        s,
        p,
        t: tw.tension(p),
        k,
        c: tw.ea * tw.beta * (s * w / p).powi(2) / tw.l0,
        w,
        m,
        ga,
        theta,
    }
}

/// What a ringing leaves after `span` seconds ([`settled_left`]'s bound,
/// from any instant): F0 rho^n (w0 / `w_d`) (1 + c w0 / k), n = span / h.
fn ringing_left(k: f64, c: f64, m: f64, f0: f64, h: f64, span: f64) -> f64 {
    let w0 = (k / m).sqrt();
    let sigma = c / (2.0 * m);
    assert!(sigma < w0, "the derivation's transient is a ringing");
    let wd = (w0 * w0 - sigma * sigma).sqrt();
    let rho = 1.0 / (1.0 + h * sigma).hypot(h * wd);
    f0 * rho.powf(span / h) * (w0 / wd) * (1.0 + c * w0 / k)
}

/// The static rows of a weight hung on a twisted segment and settled: the
/// balance along the slide, the travel, the tension and the turning body's
/// holding torque, each at `newton_tol` plus the transient `left` (the
/// force the release leaves, asserted under a tenth of `newton_tol`), as
/// `StaticIncline`'s rows: the travel to that force over k, the tension
/// to |dT/dq| = `EA` |S w| / (P L0) times it over k, and the torque to
/// `newton_tol` (the turning body's momentum row) plus |dtau/dq| = r^2
/// |theta| `EA` |S w| / P^3 times it over k; the tension and the torque
/// times 1 + `damping` / h for the damper's share of a step's motion of
/// that size.  The torque is the drive's: tau = T r^2 theta (a1 . u) / P,
/// the moment the cord's untwisting puts on the ring, which the angle
/// table's drive holds (`drive`, positive along q: "A drive holding a
/// weight up reads the weight's moment with the opposite sign").
fn hang_rows(scene: &Json, tw: &Twist, hg: &Hang, left: f64, h: f64) -> Vec<Expected> {
    let tol = newton_tol_of(scene);
    assert!(
        left <= tol / 10.0,
        "the transient left at the end ({left:e} N) is not under a tenth of newton_tol: the case \
         has not settled"
    );
    let force = tol + left;
    let damper = 1.0 + tw.beta / h;
    let sw = (hg.s * hg.w).abs();
    let dt = tw.ea * sw / (hg.p * tw.l0);
    let dtau = tw.r * tw.r * hg.theta.abs() * tw.ea * sw / hg.p.powi(3);
    vec![
        Expected {
            quantity: "balance along the slide at the end (N)",
            value: 0.0,
            tol: force,
        },
        Expected {
            quantity: "travel at the end (m)",
            value: hg.q,
            tol: force / hg.k,
        },
        Expected {
            quantity: "tension at the end (N)",
            value: hg.t,
            tol: dt * force / hg.k * damper,
        },
        Expected {
            quantity: "the ring's holding torque, the drive's (N m)",
            value: hg.t * tw.r * tw.r * hg.theta * tw.turn[0] / hg.p,
            tol: tol + dtau * force / hg.k * damper,
        },
    ]
}

/// What [`hang_rows`] derives, from the run's last frame: the balance from
/// its travel and its tension, the travel, the tension, the drive's torque.
fn hang_read(out: &Out) -> Vec<f64> {
    let sc = &out.run.scene;
    let tw = Twist::of(sc);
    let slide = &tw.bodies[1];
    let (q1, _) = held(sc, &tw.bodies[0]);
    let q = *out.run.dof("q", slide).last().unwrap();
    let t = *tw.column(out).last().unwrap();
    let s = tw.reach_at([q1, q]);
    let p = tw.helix([q1, q]);
    let balance = mass(sc, slide) * dot(gravity(sc), axis_of(sc, slide)) - t * s * tw.reach[1] / p;
    vec![
        balance,
        q,
        t,
        *out.run.dof("drive", &tw.bodies[0]).last().unwrap(),
    ]
}

/// The twisted string's statics (goal-v1.9.0's item 3, the first case): a
/// hinge ring held at its laid angle by an angle table, a weight on a
/// slide hung below it on a damped cord twisted n0 turns at radius r, laid
/// at rest (L0 = P0), released.  It falls, rings and settles where the
/// helix's pull along the slide meets the weight ([`twisted_hang`]): the
/// travel, the tension `EA` (P* / L0 - 1) and the ring's holding torque T
/// r^2 theta / P, the twisted string actuator's torque (Palli et al. 2013,
/// tau = F theta r^2 / p with F = T S / P the axial pull), in closed form
/// from the scene's numbers.  Static (`StaticIncline`'s tier): the release
/// leaves F0 = |f(0)| = m |g . a| unbalanced (the cord carries nothing at
/// its rest length), its ringing at w0 = sqrt(k / m) damped by c, and
/// [`settled_left`] bounds what is left at the end.
struct TwistStatics;

impl Case for TwistStatics {
    fn name(&self) -> &'static str {
        "twist_statics"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Static]
    }
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let tw = Twist::of(scene);
        assert!(
            cable0(scene).get("pretension").is_none() && cable0(scene).get("slack").is_none(),
            "the derivation's release: the cord laid at rest"
        );
        let hg = twisted_hang(scene, &tw);
        let left = settled_left(scene, hg.k, hg.c, hg.m, hg.m * hg.ga.abs(), h);
        hang_rows(scene, &tw, &hg, left, h)
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        hang_read(out)
    }
}

/// The actuator (goal-v1.9.0's item 3, the third case): the statics'
/// hang, untwisted at the lay (n0 = 0) and laid at a `pretension` T0 equal
/// to the weight along the slide (asserted to `newton_tol`: the lay is the
/// balance, nothing rings before the ring turns), then the ring turned by
/// its angle table to phi1 and held: a motor twisting a string to lift a
/// weight.  The weight settles at [`twisted_hang`]'s balance at theta1 =
/// phi1 (a1 . u), a contraction |S0| - |S*| from the lay.
///
/// The twisted string actuator's contraction (Würtz et al. 2010) for a
/// string that does not stretch is L - sqrt(L^2 - (r theta1)^2), L its
/// length, here the lay's, P0 = |S0|.  The cord stretches: at the stiff
/// formula's pose S1 = sqrt(L^2 - (r theta1)^2) the axial pull m |g . a|
/// needs T1 = m |g . a| L / S1, so the helix is longer by L0 (T1 - T0) /
/// `EA` than the lay's, and the reach by L / S1 times that (dS = (P / S)
/// dP at a fixed twist): the stiffness's correction, delta = (L / S1) L0
/// (T1 - T0) / `EA`, to first order in 1 / `EA`.  The stiff formula's row
/// is held to twice it, the exact balance's rows to the static tier's
/// tolerance.
///
/// The transient: the table moves the balance from 0 to q* while it turns
/// the ring, and a damped linear ringing following a monotone move of its
/// balance point lags it by at most the move (its step response's
/// overshoot under one), so from the table's last row `t_r` the force left
/// is at most F0 = 2 k |q*| (twice, for the stiffness changing along the
/// way), decaying as [`settled_left`] says over the steps from `t_r`
/// ([`ringing_left`]).
struct TwistActuator;

impl TwistActuator {
    /// The stiff cord's contraction and the stiffness's correction to it.
    fn stiff(tw: &Twist, hg: &Hang) -> (f64, f64) {
        let ll = tw.s0.abs();
        let c1 = tw.r * hg.theta;
        assert!(c1.abs() < ll, "the stiff formula's helix reaches");
        let s1 = (ll * ll - c1 * c1).sqrt();
        let t0 = tw.tension(ll);
        let t1 = hg.m * hg.ga.abs() * ll / s1;
        (ll - s1, (ll / s1) * tw.l0 * (t1 - t0) / tw.ea)
    }
}

impl Case for TwistActuator {
    fn name(&self) -> &'static str {
        "twist_actuator"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Static]
    }
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let tw = Twist::of(scene);
        assert!(tw.theta0 == 0.0, "the actuator's lay untwisted");
        let hg = twisted_hang(scene, &tw);
        let lay = tw.tension(tw.s0.abs());
        assert!(
            (lay - hg.m * hg.ga.abs()).abs() <= newton_tol_of(scene),
            "the lay balances the weight: T0 {lay} N against {} N",
            hg.m * hg.ga.abs()
        );
        let (_, from) = held(scene, &tw.bodies[0]);
        let span = num(path(scene, &["scenario", "duration"])) - from;
        let left = ringing_left(hg.k, hg.c, hg.m, 2.0 * hg.k * hg.q.abs(), h, span);
        let mut rows = hang_rows(scene, &tw, &hg, left, h);
        let (contraction, delta) = Self::stiff(&tw, &hg);
        rows.push(Expected {
            quantity: "contraction against the stiff cord's L - sqrt(L^2 - (r theta)^2) (m)",
            value: contraction,
            tol: 2.0 * delta.abs(),
        });
        rows
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let mut v = hang_read(out);
        let tw = Twist::of(&out.run.scene);
        let (q1, _) = held(&out.run.scene, &tw.bodies[0]);
        let q = v[1];
        v.push(tw.s0.abs() - tw.reach_at([q1, q]).abs());
        v
    }
}

/// The stroke (goal-v1.9.0's item 3, the second case; the sheath's): a
/// hinge ring and a slide each driven by an angle table through one
/// stroke, both linear over the same rows [`t_a`, `t_b`] and held either side,
/// the ring untwisting the cord laid n0 turns at a `pretension` while the
/// slide draws it out; no free coordinate, so every length is the tables'
/// (the owner's ruling 3: Static).  With s = (t - `t_a`) / (`t_b` - `t_a`) the
/// stroke's share, theta = theta0 + phi1 (a1 . u) s and S = S0 + x1 (a2 .
/// u) s, so
///
///   P(s)^2 - L0^2 = A s^2 + B s + C,  A = (x1 w2)^2 + (r phi1 w1)^2,
///   B = 2 (S0 x1 w2 + r^2 theta0 phi1 w1),  C = S0^2 + (r theta0)^2 - L0^2,
///
/// and the cord is slack exactly where that quadratic is negative: between
/// its roots s- and s+, (-B -+ sqrt(B^2 - 4 A C)) / 2A, asserted inside the
/// stroke.  The frames show it at their own times: the first slack frame is
/// the first at or after t(s-), the last the last at or before t(s+), every
/// one between slack and none outside (no frame within 1e-6 s of an edge,
/// asserted, so rounding cannot move a frame across one).  The slack is one
/// spell, so one `twist_slack` event, at the first slack frame (events.csv
/// writes six decimals: 5e-7 s).  The tension before the stroke is the lay's,
/// `EA` (P0 / L0 - 1), read at the last frame before `t_a` that is not the
/// first (the first is the lay, before any step); after it, `EA` (P1 / L0
/// less one) at the last frame, P1 the helix at s = 1; each a function of
/// the tables alone, held to `newton_tol` (the cord undamped: no rate
/// enters).
struct TwistStroke;

impl TwistStroke {
    /// (`t_a`, `t_b`, s-, s+, P0, P1).
    fn window(scene: &Json, tw: &Twist) -> (f64, f64, f64, f64, f64, f64) {
        let rows = [0, 1].map(|k| {
            angle_rows(scene, &tw.bodies[k]).unwrap_or_else(|| panic!("{}: a table", tw.bodies[k]))
        });
        let moving = |r: &[(f64, f64)]| -> Vec<(f64, f64, f64)> {
            r.windows(2)
                .filter(|w| w[1].1.total_cmp(&w[0].1).is_ne())
                .map(|w| (w[0].0, w[1].0, w[1].1 - w[0].1))
                .collect()
        };
        let (m1, m2) = (moving(&rows[0]), moving(&rows[1]));
        assert!(
            m1.len() == 1
                && m2.len() == 1
                && m1[0].0.total_cmp(&m2[0].0).is_eq()
                && m1[0].1.total_cmp(&m2[0].1).is_eq(),
            "one stroke, both tables moving over the same rows"
        );
        let (ta, tb, phi1, x1) = (m1[0].0, m1[0].1, m1[0].2, m2[0].2);
        let (w1, w2) = (tw.turn[0], tw.reach[1]);
        assert!(
            tw.turn[1] == 0.0 && tw.reach[0] == 0.0,
            "the ring turns, the tip slides"
        );
        let r = tw.r;
        let a = (x1 * w2).powi(2) + (r * phi1 * w1).powi(2);
        let b = 2.0 * (tw.s0 * x1 * w2 + r * r * tw.theta0 * phi1 * w1);
        let c = tw.s0 * tw.s0 + (r * tw.theta0).powi(2) - tw.l0 * tw.l0;
        let disc = b * b - 4.0 * a * c;
        assert!(disc > 0.0, "the helix shorter than the cord somewhere");
        let (lo, hi) = (
            (-b - disc.sqrt()) / (2.0 * a),
            (-b + disc.sqrt()) / (2.0 * a),
        );
        assert!(
            0.0 < lo && lo < hi && hi < 1.0,
            "the slack window inside the stroke"
        );
        let p1 = (a + b + c + tw.l0 * tw.l0).sqrt();
        let p0 = (c + tw.l0 * tw.l0).sqrt();
        (ta, tb, lo, hi, p0, p1)
    }
}

impl Case for TwistStroke {
    fn name(&self) -> &'static str {
        "twist_stroke"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Static]
    }
    fn derive(&self, scene: &Json, _h: f64) -> Vec<Expected> {
        let tw = Twist::of(scene);
        let (ta, tb, lo, hi, p0, p1) = Self::window(scene, &tw);
        let (t_lo, t_hi) = (ta + lo * (tb - ta), ta + hi * (tb - ta));
        let rate = num(path(scene, &["scenario", "output_rate"]));
        let duration = num(path(scene, &["scenario", "duration"]));
        let mut times = Vec::new();
        let mut i = 0_u32;
        while f64::from(i) / rate <= duration * (1.0 + 1e-12) {
            times.push(f64::from(i) / rate);
            i += 1;
        }
        assert!(
            times
                .iter()
                .all(|t| (t - t_lo).abs() > 1e-6 && (t - t_hi).abs() > 1e-6),
            "no frame within 1e-6 s of the window's edges"
        );
        let inside: Vec<f64> = times
            .iter()
            .copied()
            .filter(|t| (t_lo..=t_hi).contains(t))
            .collect();
        assert!(!inside.is_empty(), "a frame inside the window");
        assert!(
            times.iter().any(|&t| t > 0.0 && t < ta),
            "a solved frame before the stroke"
        );
        let tol = newton_tol_of(scene);
        vec![
            Expected {
                quantity: "the first slack frame, at or after the window's start (s)",
                value: inside[0],
                tol: 1e-9,
            },
            Expected {
                quantity: "the last slack frame, at or before the window's end (s)",
                value: inside[inside.len() - 1],
                tol: 1e-9,
            },
            Expected {
                quantity: "slack frames (zero tension), every frame inside the window",
                value: inside.len() as f64,
                tol: 0.0,
            },
            Expected {
                quantity: "twist_slack events: one spell",
                value: 1.0,
                tol: 0.0,
            },
            Expected {
                quantity: "the twist_slack event's time, the first slack frame (s)",
                value: inside[0],
                tol: 5e-7,
            },
            Expected {
                quantity: "tension before the stroke, the lay's (N)",
                value: tw.tension(p0),
                tol,
            },
            Expected {
                quantity: "tension after the stroke (N)",
                value: tw.tension(p1),
                tol,
            },
        ]
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let sc = &out.run.scene;
        let tw = Twist::of(sc);
        let (ta, ..) = Self::window(sc, &tw);
        let ten = tw.column(out);
        let t = &out.run.t;
        let slack: Vec<usize> = (0..t.len()).filter(|&i| ten[i] == 0.0).collect();
        let at = |k: Option<&usize>| k.map_or(f64::NAN, |&i| t[i]);
        let events: Vec<&common::Event> = out
            .run
            .events
            .iter()
            .filter(|e| e.monitor == TWIST_SLACK)
            .collect();
        let before = (1..t.len())
            .rev()
            .find(|&i| t[i] < ta)
            .expect("a solved frame before the stroke");
        vec![
            at(slack.first()),
            at(slack.last()),
            slack.len() as f64,
            events.len() as f64,
            events.first().map_or(f64::NAN, |e| e.t),
            ten[before],
            ten[t.len() - 1],
        ]
    }
}

/// The swing (goal-v1.9.0's item 3; the owner's ruling 3: the case that
/// carries the convergence tier, from its closed-form period): a weight on
/// a slide hung from a fixed ring by a damped cord twisted n0 turns
/// (negative and fractional: only theta^2 enters), laid at a `pretension`
/// off its balance and released from rest.  About [`twisted_hang`]'s
/// balance it is `damped_hang`'s ringing with the helix's stiffness and
/// damper, k = `EA` w^2 (1 / L0 - (r theta)^2 / P^3) and c = `EA` `damping`
/// (S w / P)^2 / L0: sigma = c / 2m, `omega_d` = sqrt(k / m - sigma^2), and
/// backward Euler's errors and tolerances are `DampedHang`'s (decay h
/// (`omega_d`^2 - sigma^2), period 2 h sigma P; D h / C = 2 h sigma
/// (sigma^2 - 3 `omega_d`^2) / (3 (`omega_d`^2 - sigma^2)) and h
/// `omega_d`^2 / (3 sigma), asserted under 0.05 at the step derived).
///
/// What the step does not move: the helix is not linear, so the ringing's
/// amplitude A = |q*| (released from rest at the lay) shifts its period.
/// With k(q) = k + k' x + k'' x^2 / 2 (k' = 3 `EA` w^3 (r theta)^2 S / P^5,
/// k'' = 3 `EA` w^4 (r theta)^2 (P^2 - 5 S^2) / P^7), the oscillator x'' +
/// w^2 x + alpha x^2 + gamma x^3 = 0 (alpha = k' / 2m, gamma = k'' / 6m)
/// rings at w (1 + (3 gamma / (8 w^2) - 5 alpha^2 / (12 w^4)) A^2) (the
/// Lindstedt-Poincare frequency to second order); the damper's c(q)
/// averages its odd term away over a cycle and moves the decay by at most
/// |c''| A^2 / (8 c) of itself (c'' = 2 `EA` `damping` w^4 (r theta)^2
/// (P^2 - 4 S^2) / (P^6 L0)), plus the period's share.  Both are asserted under
/// a hundredth of the tolerance at the step derived (h / 4 the tightest),
/// so the error is the step's and the ratio 2 is the method's.  The cord
/// stays taut through the ringing (T* above twice |dT/dq| A, asserted).
struct TwistSwing;

impl Case for TwistSwing {
    fn name(&self) -> &'static str {
        "twist_swing"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Convergence]
    }
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let tw = Twist::of(scene);
        assert!(
            angle_rows(scene, &tw.bodies[0]).is_none() && tw.turn[0] == 0.0,
            "the ring holds the twist (fixed)"
        );
        let hg = twisted_hang(scene, &tw);
        let (m, k, c) = (hg.m, hg.k, hg.c);
        let sigma = c / (2.0 * m);
        let wd = (k / m - sigma * sigma).sqrt();
        let period = 2.0 * PI / wd;
        let (tol_decay, tol_period) = (
            h * (wd * wd - sigma * sigma).abs(),
            2.0 * h * sigma * period,
        );
        for x in [
            2.0 * h * sigma * (sigma * sigma - 3.0 * wd * wd) / (3.0 * (wd * wd - sigma * sigma)),
            h * wd * wd / (3.0 * sigma),
        ] {
            assert!(
                x.abs() <= 0.05,
                "D h / C = {x}: the second order under 0.05"
            );
        }
        // the helix's nonlinearity, at the ringing's amplitude
        let (s, p, w) = (hg.s, hg.p, hg.w);
        let cc = (tw.r * hg.theta).powi(2);
        let k1 = 3.0 * tw.ea * w.powi(3) * cc * s / p.powi(5);
        let k2 = 3.0 * tw.ea * w.powi(4) * cc * (p * p - 5.0 * s * s) / p.powi(7);
        let w0 = (k / m).sqrt();
        let (alpha, gamma) = (k1 / (2.0 * m), k2 / (6.0 * m));
        let amp = hg.q.abs();
        let shift = (3.0 * gamma / (8.0 * w0 * w0) - 5.0 * alpha * alpha / (12.0 * w0.powi(4)))
            .abs()
            * amp
            * amp;
        let c2 =
            2.0 * tw.ea * tw.beta * w.powi(4) * cc * (p * p - 4.0 * s * s) / (p.powi(6) * tw.l0);
        let decay_shift = c2.abs() * amp * amp / (8.0 * c) + shift;
        assert!(
            shift * period <= tol_period / 100.0 && decay_shift * sigma <= tol_decay / 100.0,
            "the helix's nonlinearity ({shift:e} of the period, {decay_shift:e} of the decay) under \
             a hundredth of the step's tolerance"
        );
        let dtdq = tw.ea * (s * w).abs() / (p * tw.l0);
        assert!(hg.t > 2.0 * dtdq * amp, "the cord taut through the ringing");
        vec![
            Expected {
                quantity: "decay rate sigma (1/s)",
                value: sigma,
                tol: tol_decay,
            },
            Expected {
                quantity: "period (s)",
                value: period,
                tol: tol_period,
            },
        ]
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let tw = Twist::of(&out.run.scene);
        let (sigma, period) = prony(&out.run.dof("q", &tw.bodies[1]), 1.0 / out.run.rate());
        vec![sigma, period]
    }
}

/// Rung J.2: each twisted case's derivation runs on its scene and on the
/// scene moved (the convergence and static tiers' third motion), and the
/// two agree to [`MOVED_DERIVATION`], at every step its tier takes, before
/// any run.  The harness checks this only after a run, and until rung J.3
/// the model refuses each (`RED`).  So this is where the derivations, their
/// asserts (settled, the window inside the stroke, the swing's second order
/// and nonlinearity) and their numbers are held, and printed for the
/// record.
#[test]
fn every_twist_case_derives_on_its_scene_and_moved() {
    let m = motions()[2];
    let twists: Vec<&&dyn Case> = CASES
        .iter()
        .filter(|c| c.name().starts_with("twist_"))
        .collect();
    assert_eq!(twists.len(), 4, "the twisted segment's four cases");
    for c in twists {
        let scene = read_json(&folder(c.name()).join("scene.json"));
        let h = step_of(&scene);
        let steps: &[f64] = if c.tiers().contains(&Tier::Convergence) {
            &[1.0, 2.0, 4.0]
        } else {
            &[1.0]
        };
        for div in steps {
            let hh = h / div;
            let (ex, exm) = (c.derive(&scene, hh), c.derive(&moved(&scene, &m), hh));
            assert_eq!(
                ex.len(),
                exm.len(),
                "{}: the same quantities moved",
                c.name()
            );
            for (e, em) in ex.iter().zip(&exm) {
                println!(
                    "{} at h/{div}: {} = {:.10e} +- {:.3e} (moved: {:.10e})",
                    c.name(),
                    e.quantity,
                    e.value,
                    e.tol,
                    em.value
                );
                assert!(
                    (em.value - e.value).abs() <= MOVED_DERIVATION * e.value.abs().max(e.tol),
                    "{}: {} moved derives {} against {}",
                    c.name(),
                    e.quantity,
                    em.value,
                    e.value
                );
            }
        }
    }
}

/// Rung Z.1: each law case's derivation runs on its scene and on the scene
/// under each of the invariance tier's three motions, at every step its
/// tier takes, and the two agree to [`MOVED_DERIVATION`] (of the value, or
/// of the tolerance for a value of zero), before any run, as the twist
/// cases' test above holds theirs.  The harness checks a moved derivation
/// only after a run, and until the law runs (the reader at rung Z.2, the
/// model at Z.3) each case is on `RED`.  So this is where the derivations,
/// their asserts (the threshold's pair either side of the lift-off speed,
/// its scan and the fast follower's flight, the ratchet's loads either side
/// of its holding moment, the pawl's fall past mid-tooth, the wedge's
/// landings, every law's e and u in one plane) and their numbers are held,
/// and printed for the record.  The cases are every case whose scene has
/// `tendons.laws` (read from the scenes, so a law case added later is
/// walked too; five at Z.1, asserted).
#[test]
fn every_law_case_derives_on_its_scene_and_moved() {
    let laws: Vec<&&dyn Case> = CASES
        .iter()
        .filter(|c| {
            let p = folder(c.name()).join("scene.json");
            p.exists()
                && read_json(&p)
                    .get("tendons")
                    .and_then(|t| t.get("laws"))
                    .is_some()
        })
        .collect();
    assert_eq!(
        laws.iter().map(|c| c.name()).collect::<Vec<_>>(),
        [
            "cam_lift",
            "cam_liftoff",
            "ratchet_hold",
            "escapement_catch",
            "ratchet_clicks",
            "ratchet_clicks_tenth",
            "ratchet_clicks_mu",
            "law_wedge",
            "law_wedge_smooth",
            "law_wedge_lock"
        ],
        "the law's ten cases (rung Z.3: law_wedge's mu = 0 quantity a case of its own; rung Z.4: \
         ratchet_clicks at a tenth of its output rate and with friction, and the wedges left to \
         themselves; rung Z.8: the escapement-like catch)"
    );
    for c in laws {
        let scene = read_json(&folder(c.name()).join("scene.json"));
        let h = step_of(&scene);
        let steps: &[f64] = if c.tiers().contains(&Tier::Convergence) {
            &[1.0, 2.0, 4.0]
        } else {
            &[1.0]
        };
        for div in steps {
            let hh = h / div;
            let ex = c.derive(&scene, hh);
            assert!(!ex.is_empty(), "{}: derives its quantities", c.name());
            for m in motions() {
                let exm = c.derive(&moved(&scene, &m), hh);
                assert_eq!(
                    ex.len(),
                    exm.len(),
                    "{} {}: the same quantities moved",
                    c.name(),
                    m.label
                );
                for (e, em) in ex.iter().zip(&exm) {
                    println!(
                        "{} at h/{div} {}: {} = {:.10e} +- {:.3e} (moved: {:.10e})",
                        c.name(),
                        m.label,
                        e.quantity,
                        e.value,
                        e.tol,
                        em.value
                    );
                    assert!(
                        (em.value - e.value).abs() <= MOVED_DERIVATION * e.value.abs().max(e.tol),
                        "{} {}: {} moved derives {} against {}",
                        c.name(),
                        m.label,
                        e.quantity,
                        em.value,
                        e.value
                    );
                }
            }
        }
    }
}

/// Rung J.2's smallest case before the stroke: `twist_stroke` with its
/// twist taken off, a plain cord between a ring and a tip whose every
/// coordinate a table gives, steps (no free coordinate: the binary at 1.8.0
/// took a ring and a tip both on tables, 1000 steps of one Newton iteration
/// each, on a scratch scene before this test), and its cord pulls as its
/// chord says at every frame: L the distance between the two nodes'
/// points, the ring's turned by its coordinate about its axis, the tip's
/// moved along its slide; L0 the lay's over 1 + T0 / `EA`; T = `EA` (L /
/// L0 - 1), held to `newton_tol`; each coordinate the table's at the
/// frame's time.  The stroke's twin, so the twisted stroke's red is the twist's
/// alone.
#[test]
fn the_twisted_strokes_plain_cord_twin_steps() {
    let mut sc = read_json(&folder("twist_stroke").join("scene.json"));
    {
        let Json::Array(cables) = path_mut(&mut sc, &["tendons", "cables"]) else {
            panic!("the stroke's cables")
        };
        let Json::Array(nodes) = path_mut(&mut cables[0], &["nodes"]) else {
            panic!("the cord's nodes")
        };
        let Json::Object(first) = &mut nodes[0] else {
            panic!("the first node")
        };
        let before = first.len();
        first.retain(|(k, _)| k != "twist");
        assert_eq!(first.len(), before - 1, "the twist taken off");
    }
    let p = write_scene(&sc, "twist_stroke-plain");
    let out = run(&p, &flags("twist_stroke"), "twist_stroke-plain");
    let _ = std::fs::remove_dir_all(p.parent().unwrap());
    let r = &out.run;
    let cab = cable0(&sc);
    let nodes = arr(path(cab, &["nodes"]));
    let (ea, t0) = (num(path(cab, &["EA"])), num(path(cab, &["pretension"])));
    let (ring, tip) = (st(&nodes[0], "body"), st(&nodes[1], "body"));
    let (pivot, a_ring) = (
        body(&sc, ring).get("position").map_or([0.0; 3], v3),
        axis_of(&sc, ring),
    );
    let a_tip = axis_of(&sc, tip);
    let chord = |phi: f64, x: f64| {
        let half = phi / 2.0;
        let s = scale(half.sin(), a_ring);
        let turned = qrot(
            [s[0], s[1], s[2], half.cos()],
            sub(node_world(&sc, &nodes[0]), pivot),
        );
        norm(sub(
            add(node_world(&sc, &nodes[1]), scale(x, a_tip)),
            add(pivot, turned),
        ))
    };
    let l0 = chord(0.0, 0.0) / (1.0 + t0 / ea);
    let tables = [ring, tip].map(|b| Given::Table(angle_rows(&sc, b).unwrap()));
    let (qr, qt) = (r.dof("q", ring), r.dof("q", tip));
    let ten = r
        .a("tension")
        .col(r.idx("segments", &format!("{}:0", st(cab, "name"))));
    let tol = newton_tol_of(&sc);
    let mut worst = 0.0_f64;
    for (i, &t) in r.t.iter().enumerate() {
        for (q, g) in [qr[i], qt[i]].iter().zip(&tables) {
            assert!(
                (q - g.at(t)).abs() <= 1e-12 * (1.0 + g.at(t).abs()),
                "t = {t}: the coordinate {q} is not its table's {}",
                g.at(t)
            );
        }
        let want = ea * (chord(qr[i], qt[i]) / l0 - 1.0).max(0.0);
        worst = worst.max((ten[i] - want).abs());
    }
    println!(
        "the stroke's plain-cord twin stepped: {} steps ({} halved, {} Newton iterations), {} \
         frames; its tension against EA (chord / L0 - 1) at every frame, worst {worst:e} N \
         (newton_tol {tol:e})",
        r.steps, r.halvings, r.newton, r.frames
    );
    assert!(r.steps > 0, "the twin steps");
    assert!(worst <= tol, "the twin's tension is its chord's");
}

// -- the runner's cases (rung K.1, 1.10.0) ---------------------------------------------------------------

/// A root of a function increasing through zero on [lo, hi] (f(lo) <= 0 <=
/// f(hi), asserted), by bisection to the last bit: the interval halves until
/// its midpoint is one of its ends, so the result is the root to a unit in
/// the last place of its size, and the same on the moved scene to that
/// rounding ([`MOVED_DERIVATION`]).
fn bisect(f: impl Fn(f64) -> f64, lo: f64, hi: f64) -> f64 {
    let (mut lo, mut hi) = (lo, hi);
    assert!(
        f(lo) <= 0.0 && f(hi) >= 0.0,
        "a root inside [{lo}, {hi}]: f = {} and {}",
        f(lo),
        f(hi)
    );
    loop {
        let mid = 0.5 * (lo + hi);
        if mid <= lo || mid >= hi {
            return mid;
        }
        if f(mid) < 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
}

/// An upper end for [`bisect`] above `lo`: `lo + step` doubled until f is
/// not negative there.
fn bracket(f: impl Fn(f64) -> f64, lo: f64, step: f64) -> f64 {
    let mut d = step;
    while f(lo + d) < 0.0 {
        d *= 2.0;
        assert!(d < 1e6, "f stays negative above {lo}");
    }
    lo + d
}

/// A quantity's name built from the scene (a runner's or a segment's
/// number): [`Expected`] holds a `'static` name, and a derivation runs a
/// handful of times a test, so the few bytes are leaked rather than the
/// struct changed for every case.
fn label(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

/// A sleeve as its scene lays it (goal-v1.10.0's items 1 and 4; K.0's
/// derivation under the owner's ruling (d) of 2026-12-01).  A cord whose
/// route is an `end` (the ring), M - 1 `runner` nodes, and an `end` on a
/// slide (the tip); the ring and every runner on one fixed body (the core),
/// every runner naming the same `cylinder` guide of it (radius r, axis u,
/// `point` c0), and every segment twisted: segment j (1..M, from the ring)
/// starts at node j - 1, whose `twist` gives its laid turns `n_j`, `phi0_j` = 2
/// pi `n_j`.  The ring's twist carries 1.9.0's own cylinder (`radius`, `axis`,
/// `point`): asserted to be the guide's (one surface), as a runner's
/// segment lies on the runner's guide.
///
/// A runner is a material point of the sleeve (ruling (d)): the fabric does
/// not run through it, so every segment's rest length `L0_j` is the lay's and
/// fixed (from `P0_j = sqrt(S0_j^2 + (r phi0_j)^2)` as every segment is laid:
/// at rest L0 = P0, at a `pretension` T0 L0 = P0 / (1 + T0 / `EA`)); its
/// unknowns are `z_k`, its place along u from c0, and `psi_k`, its turn about
/// u; segment j's reach is `S_j` = `z_j` - z_{j-1}, its twist `phi_j` = `phi0_j` +
/// psi_{j-1} - `psi_j` (the ring and the tip do not turn), its helix `P_j` =
/// `sqrt(S_j^2 + (r phi_j)^2)`, its tension `T_j` = `EA` (`P_j` / `L0_j` - 1) when
/// taut, else zero.  From the segments' energy (K.0 §7):
///
/// ```text
/// F_z,k   = T_{k+1} S_{k+1} / P_{k+1} - T_k S_k / P_k          (along u)
/// F_psi,k = r^2 (T_k phi_k / P_k - T_{k+1} phi_{k+1} / P_{k+1})
/// N_k     = T_k th_k + T_{k+1} th_{k+1},   th_j = r phi_j^2 / (2 P_j)
/// ```
///
/// `N_k` the pressure the two half-segments beside runner k put on the core
/// (a fibre at tension T presses by T sin^2(a) / r a unit length, summed
/// over a segment T r phi^2 / P, half to each end: K.0 §4), and each of z
/// and psi held by Coulomb friction in the slide row's box: |`F_z`| <= mu
/// `N_k`, |`F_psi`| <= mu r `N_k`, mu the friction table's for the cord's
/// material and the core's.  `z_k` is read at the scene's pose as the
/// runner's `point` projected on the axis; the tip's `z_M` likewise, and its
/// slide moves it by w q (w = a . u, q its coordinate).
struct Sleeve {
    /// The cable's name.
    cable: String,
    /// r (m), mu, `EA` (N).
    r: f64,
    mu: f64,
    ea: f64,
    /// Segment j's laid twist phi0 (rad), laid reach S0 (m) and rest
    /// length L0 (m), j = 1..M at 0..M-1.
    phi0: Vec<f64>,
    s0: Vec<f64>,
    l0: Vec<f64>,
    /// Each node's laid place along u from c0 (m): the ring's, the
    /// runners', the tip's.
    z: Vec<f64>,
    /// The tip's body, its slide's share of u (w = a . u), its drive's rows.
    /// Rung K.5: the tip may instead be a ring, a hinge about the core's
    /// axis whose table turns it (the twist feed): then w is 0 (its place
    /// does not move) and `feed` = a . u, the share of its turn the last
    /// segment's twist loses (`phi_M` = `2 pi n_M` + `turn_{M-1}` - `turn_M`, the
    /// runner's law), 0 for a slide.
    tip: String,
    w: f64,
    feed: f64,
    table: Vec<(f64, f64)>,
}

impl Sleeve {
    #[expect(
        clippy::too_many_lines,
        clippy::many_single_char_names,
        reason = "one route's lay read and checked in the doc's order, named as in the doc"
    )]
    fn of(scene: &Json, name: &str) -> Self {
        let cab = cable_named(scene, name);
        let nodes = arr(path(cab, &["nodes"]));
        let m = nodes.len() - 1;
        assert!(m >= 2, "{name}: a sleeve over at least one runner");
        assert!(
            st(&nodes[0], "type") == "end" && st(&nodes[m], "type") == "end",
            "{name}: the ring and the tip are `end` nodes"
        );
        assert!(
            nodes[1..m].iter().all(|n| st(n, "type") == "runner"),
            "{name}: every inner node a runner"
        );
        let core = st(&nodes[1], "body");
        let gname = st(&nodes[1], "guide");
        assert!(
            nodes[..m].iter().all(|n| st(n, "body") == core)
                && nodes[1..m].iter().all(|n| st(n, "guide") == gname),
            "{name}: the ring and every runner on {core}, every runner on its guide {gname}"
        );
        let b = body(scene, core);
        assert_eq!(st(b, "kind"), "fixed", "{name}: the core does not move");
        let g = arr(path(b, &["guides"]))
            .iter()
            .find(|g| g.get("name").and_then(Json::as_str) == Some(gname))
            .unwrap_or_else(|| panic!("{name}: {core} has no guide {gname}"));
        assert_eq!(st(g, "kind"), "cylinder", "{name}: the runners' guide");
        let r = num(path(g, &["radius"]));
        let (ga, gp) = (
            unit(v3(path(g, &["axis"]))),
            g.get("point").map_or([0.0; 3], v3),
        );
        // the ring's twist names 1.9.0's cylinder: the guide's, in the same frame (both on the core)
        let tw = path(&nodes[0], &["twist"]);
        let (ta, tp) = (
            unit(v3(path(tw, &["axis"]))),
            tw.get("point").map_or([0.0; 3], v3),
        );
        let off = sub(tp, gp);
        assert!(
            num(path(tw, &["radius"])).total_cmp(&r).is_eq()
                && norm(cross(ta, ga)) <= 1e-12
                && norm(sub(off, scale(dot(off, ga), ga))) <= 1e-12 * r,
            "{name}: the ring's twist lies on the runners' guide"
        );
        let u = qrot(body_turn(b), ga);
        let c0 = add(
            b.get("position").map_or([0.0; 3], v3),
            qrot(body_turn(b), gp),
        );
        let z: Vec<f64> = nodes
            .iter()
            .map(|n| dot(u, sub(node_world(scene, n), c0)))
            .collect();
        let (z0, z1) = (num(path(g, &["z0"])), num(path(g, &["z1"])));
        assert!(
            z[1..m].iter().all(|zk| (z0..=z1).contains(zk)),
            "{name}: the runners laid on their track"
        );
        let phi0: Vec<f64> = nodes[..m]
            .iter()
            .map(|n| 2.0 * PI * path(n, &["twist"]).get("turns").map_or(0.0, num))
            .collect();
        let s0: Vec<f64> = z.windows(2).map(|w| w[1] - w[0]).collect();
        assert!(
            s0.iter().all(|s| *s > 0.0),
            "{name}: the nodes laid in order along the axis"
        );
        let ea = num(path(cab, &["EA"]));
        assert!(cab.get("slack").is_none(), "{name}: laid at rest or taut");
        let l0 = s0
            .iter()
            .zip(&phi0)
            .enumerate()
            .map(|(j, (s, phi))| {
                let p0 = s.hypot(r * phi);
                match cab.get("pretension") {
                    None => p0,
                    Some(Json::Array(t)) => p0 / (1.0 + num(&t[j]) / ea),
                    Some(t0) => p0 / (1.0 + num(t0) / ea),
                }
            })
            .collect();
        let tip = st(&nodes[m], "body").to_string();
        let kind = st(body(scene, &tip), "kind");
        let a = axis_of(scene, &tip);
        // rung K.5: a ring at the far end, a hinge on the core's axis (its axis along u and its
        // place on the axis), feeds twist; a slide along u draws the tip
        let (w, feed) = match kind {
            "slide" => (dot(a, u), 0.0),
            "hinge" => {
                let off = sub(body(scene, &tip).get("position").map_or([0.0; 3], v3), c0);
                assert!(
                    norm(cross(a, u)) <= 1e-12 && norm(cross(off, u)) <= 1e-12,
                    "{name}: the ring's hinge on the core's axis"
                );
                (0.0, dot(a, u))
            }
            _ => panic!("{name}: the tip on a slide or a ring's hinge, not {kind}"),
        };
        let table = angle_rows(scene, &tip).unwrap_or_else(|| panic!("{name}: the tip's table"));
        assert!(
            table[0].1 == 0.0
                && table
                    .windows(2)
                    .all(|w| (w[1].1 - w[0].1) * table[table.len() - 1].1 >= 0.0),
            "{name}: the tip's table from the lay, monotone (the chains' rule is a monotone path's)"
        );
        Sleeve {
            cable: name.to_string(),
            r,
            mu: mu(scene, st(cab, "material"), st(b, "material")),
            ea,
            phi0,
            s0,
            l0,
            z,
            w,
            feed,
            tip,
            table,
        }
    }
    /// M, the segments.
    fn m(&self) -> usize {
        self.phi0.len()
    }
    /// Segment j's (0-based) helix at reach s and twist phi.
    fn helix(&self, s: f64, phi: f64) -> f64 {
        s.hypot(self.r * phi)
    }
    /// Segment j's tension at reach s, its twist the lay's.
    fn tension(&self, j: usize, s: f64) -> f64 {
        let p = self.helix(s, self.phi0[j]);
        self.ea * (p / self.l0[j] - 1.0).max(0.0)
    }
    /// The same at the reach's stretch d = S - S0, without the cancellation
    /// of P / L0 - 1 at a small strain (the ring's residue is a strain of a
    /// few 1e-5, where a unit in the last place of P is 1e-12 of it): P - L0
    /// = d (2 S0 + d) / (P + P0) + (P0 - L0), the twist the lay's.
    fn tension_d(&self, j: usize, d: f64) -> f64 {
        let (s0, phi) = (self.s0[j], self.phi0[j]);
        let (p, p0) = (self.helix(s0 + d, phi), self.helix(s0, phi));
        let stretch = d * (2.0 * s0 + d) / (p + p0) + (p0 - self.l0[j]);
        self.ea * (stretch / self.l0[j]).max(0.0)
    }
    /// The stretch at which segment j carries nothing: its slack reach less
    /// S0, (L0^2 - P0^2) / (`S_slack` + S0), 0 for a segment laid at rest.
    fn slack_d(&self, j: usize) -> f64 {
        let (l0, p0) = (self.l0[j], self.helix(self.s0[j], self.phi0[j]));
        (l0 - p0) * (l0 + p0) / (self.slack_reach(j) + self.s0[j])
    }
    /// Segment j's S / P and half-turn th = r phi^2 / (2 P) at reach s.
    fn c_th(&self, j: usize, s: f64) -> (f64, f64) {
        let p = self.helix(s, self.phi0[j]);
        (s / p, self.r * self.phi0[j] * self.phi0[j] / (2.0 * p))
    }
    /// Segment j's slack reach, sqrt(L0^2 - (r phi0)^2): the reach at
    /// which it carries nothing.
    fn slack_reach(&self, j: usize) -> f64 {
        let c = self.r * self.phi0[j];
        assert!(
            self.l0[j] > c,
            "{}: segment {j} reaches at its rest length",
            self.cable
        );
        (self.l0[j] * self.l0[j] - c * c).sqrt()
    }
    /// The tip's place along u at its coordinate q.
    fn tip_z(&self, q: f64) -> f64 {
        self.z[self.m()] + self.w * q
    }
    /// The tip's coordinate at time t, its table's (linear between rows,
    /// held after the last).
    fn q_at(&self, t: f64) -> f64 {
        Given::Table(self.table.clone()).at(t)
    }
    /// The tip's coordinate at the end (its table's last row).
    fn q_end(&self) -> f64 {
        self.table[self.table.len() - 1].1
    }
    /// The drive's progress at the tip's coordinate q (rung K.5): a slide's
    /// travel toward the ring, -w q (m); a ring's turn against the lay,
    /// `feed` q (rad), what segment M's twist has lost.
    fn progress(&self, q: f64) -> f64 {
        if self.feed == 0.0 {
            -self.w * q
        } else {
            self.feed * q
        }
    }
    /// Segment M's reach and twist with runner M - 1 at `z_prev` and the
    /// tip at its coordinate q (rung K.5).
    fn last_at(&self, z_prev: f64, q: f64) -> (f64, f64) {
        let m = self.m();
        (self.tip_z(q) - z_prev, self.phi0[m - 1] - self.feed * q)
    }
    /// Segment j's tension at reach s and twist phi.
    fn tension_at(&self, j: usize, s: f64, phi: f64) -> f64 {
        self.ea * (self.helix(s, phi) / self.l0[j] - 1.0).max(0.0)
    }
    /// The columns a run writes for the sleeve's runners and segments
    /// (goal-v1.10.0's item 5; K.1's reading of it, in notes.md: the meta's
    /// `runners` names `cable:k`, a node of the route; `segments` and
    /// `twists` name `cable:j`, j from 0 at the ring).
    ///
    /// Rung K.3: the solver solves the runner, and the run writes each of
    /// the sleeve's segments' tension, twist angle and helix (`tension`,
    /// `twist_angle`, `twist_length`, a column a segment); the runner's own
    /// columns (`runner_z`, `runner_normal`, `runner_friction`) are item 5's,
    /// written through the output crate at K.4.  Until a run has them, a
    /// runner's are taken from its segments, at every frame, by the
    /// struct's own laws (every reach positive, the nodes laid in order; the
    /// ring on the fixed core; the friction the massless runner's balance):
    ///
    /// ```text
    /// S_j = sqrt(P_j^2 - (r phi_j)^2),   z_k = z_0 + S_1 + ... + S_k
    /// N_k = T_{k-1} th_{k-1} + T_k th_k,  -F_z = T_{k-1} S_{k-1} / P_{k-1} - T_k S_k / P_k
    /// ```
    ///
    /// K.4 holds its columns to these.
    ///
    /// Rung K.6: the run writes them, named by `meta.runners` as
    /// `cord:k:body:guide` (the pass line's name, ruled by the owner on
    /// 2026-12-01 over `cord:k`), so the runner is found by its `cord:k:`
    /// prefix, whatever its body and guide; exactly one name may carry it.
    fn runner_col(&self, out: &Out, array: &str, k: usize) -> Vec<f64> {
        if out.run.arrays.contains_key(array) {
            let prefix = format!("{}:{k}:", self.cable);
            let hits: Vec<usize> = out
                .run
                .names("runners")
                .iter()
                .enumerate()
                .filter(|(_, n)| n.starts_with(&prefix))
                .map(|(i, _)| i)
                .collect();
            assert_eq!(
                hits.len(),
                1,
                "{}: runner {prefix}* is not one name of meta.runners",
                out.run.name
            );
            return out.run.a(array).col(hits[0]);
        }
        let cols = |a: &str| -> Vec<Vec<f64>> {
            (0..self.m()).map(|j| self.segment_col(out, a, j)).collect()
        };
        let (t, phi, p) = (cols("tension"), cols("twist_angle"), cols("twist_length"));
        let r = self.r;
        let reach = |j: usize, i: usize| (p[j][i] * p[j][i] - (r * phi[j][i]).powi(2)).sqrt();
        let pull = |j: usize, i: usize| t[j][i] * reach(j, i) / p[j][i];
        let press = |j: usize, i: usize| t[j][i] * r * phi[j][i] * phi[j][i] / (2.0 * p[j][i]);
        (0..t[0].len())
            .map(|i| match array {
                "runner_z" => self.z[0] + (0..k).map(|j| reach(j, i)).sum::<f64>(),
                "runner_normal" => press(k - 1, i) + press(k, i),
                "runner_friction" => pull(k - 1, i) - pull(k, i),
                _ => panic!("{}: no runner column {array}", self.cable),
            })
            .collect()
    }
    fn segment_col(&self, out: &Out, array: &str, j: usize) -> Vec<f64> {
        let key = if array.starts_with("twist_") {
            "twists"
        } else {
            "segments"
        };
        out.run
            .a(array)
            .col(out.run.idx(key, &format!("{}:{j}", self.cable)))
    }
}

/// Every free coordinate of the scene is a runner's: each body is fixed or
/// on an angle table (asserted), so nothing has inertia and the solve's
/// rows are static balances, exact to `newton_tol` at any step.
fn every_body_held(scene: &Json) {
    for b in arr(path(scene, &["bodies"])) {
        let name = st(b, "name");
        assert!(
            st(b, "kind") == "fixed" || angle_rows(scene, name).is_some(),
            "{name}: fixed or on a table (no inertia in the case)"
        );
    }
}

/// The places' tolerance on a sleeve whose runners balance their rows to
/// `newton_tol` (K.0 §6.1): a residual of tol in a runner's along-axis row
/// moves it by tol / k, k = d `F_z` / d z, at least the stiffest-against-it
/// segment's axial stiffness `EA` (S / P)^2 / L0 + T (r phi)^2 / P^3 (the
/// helix's d(T S / P)/dS), so a route of M segments places each runner to
/// within M tol / `k_min`; and a tension to `EA` S / (P L0) times twice that
/// (its two ends) plus the row's own tol.  Only the first `taut` segments
/// count in `k_min` (rung K.1, attempt 2, the verifier's question 2): a slack
/// segment has no stiffness, so it cannot stiffen a runner against its row;
/// every runner the rows place has a taut segment beside it (asserted by the
/// caller), so `k_min` over the taut ones bounds each.
fn chain_tol(sl: &Sleeve, s: &[f64], taut: usize, tol: f64) -> (f64, Vec<f64>) {
    assert!(taut > 0 && taut <= sl.m(), "{}: a taut segment", sl.cable);
    let k_min = (0..taut)
        .map(|j| {
            let p = sl.helix(s[j], sl.phi0[j]);
            let c = sl.r * sl.phi0[j];
            sl.ea * (s[j] / p).powi(2) / sl.l0[j] + sl.tension(j, s[j]) * c * c / p.powi(3)
        })
        .fold(f64::INFINITY, f64::min);
    assert!(k_min > 0.0, "{}: every segment stiff along u", sl.cable);
    let dz = sl.m() as f64 * tol / k_min;
    let dt = (0..sl.m())
        .map(|j| {
            let p = sl.helix(s[j], sl.phi0[j]);
            tol + sl.ea * s[j] / (p * sl.l0[j]) * 2.0 * dz
        })
        .collect();
    (dz, dt)
}

/// A sleeve held by friction (goal-v1.10.0's item 4, the first case; K.0
/// §7.1, ruling (d)): M twisted segments over M - 1 runners on a fixed
/// core's cylinder guide, the ring an `end` on the core (its angle held),
/// the tip an `end` on a slide along the axis whose table draws it away
/// from the ring, monotonically from the lay (laid at rest, L0 = P0) to a
/// travel q1 and held.  The lay has phi0 >= 2 / mu on every segment
/// (asserted), so no runner's angle reaches its bound (K.0 §6.1: between
/// taut neighbours the angle's demand over its bound is (2 / (mu phi))
/// (`T_high` - `T_low`) / (`T_high` + `T_low`) < 1, also asserted at the end) and psi stays
/// 0; and S0 > S* = mu r phi0^2 / 2 (y < 1), so a runner beside an unloaded
/// segment cannot hold it: as the tip draws, each runner slides toward it
/// in turn, from the tip's, and at the end every one sits at its bound,
/// the friction toward the ring:
///
/// ```text
/// T_M S_M / P_M = W                                              (the tip's pull)
/// T_k (S_k / P_k + mu th_k) = T_{k+1} (S_{k+1} / P_{k+1} - mu th_{k+1})
///                                                                (runner k, k = M-1 .. 1)
/// ```
///
/// one scalar root a runner, from the tip, each side increasing in its
/// reach (T / P = `EA` (1 / L0 - 1 / P) and S + mu r phi^2 / 2 both grow
/// with S); then `z_k` = `z_0` + `S_1` + ... + `S_k`.  The tip's pull W is what
/// the table's travel asks: the root of `z_0` + `S_1(W)` + ... + `S_M(W)` = `z_M` +
/// w q1, `z_tip` increasing in W (the tension falls along the sleeve as the
/// capstan's exponential divided by max(cos a, sin a): K.0 §5, a factor of
/// (1 - y) / (1 + y) a runner, y = mu theta / (2 cos a); the ring carries
/// the residue `T_1`).
///
/// Why the tip is driven, not loaded as K.0 has it: a loaded tip has mass,
/// rings when its load starts and stops, and a ringing over-slips a chain
/// (a slip does not come back), a path error no static tolerance absorbs;
/// a driven tip on massless runners has no inertia anywhere
/// ([`every_body_held`]), so each step's answer is its balance, and the
/// monotone travel walks the same states as K.0's monotone load.
///
/// The quantities, at the last frame: each runner's place `z_k`, each
/// segment's tension, each runner's normal force `N_k` and its friction
/// along u (at its bound, -mu `N_k`: toward the ring), and the drive's force
/// on the tip, `T_M` `S_M` w / `P_M` (the drive's, positive along q: `drive`).
/// Static: the balance's tolerance ([`chain_tol`]); a normal force to its
/// half-turns times the tensions', the friction to mu times that plus the
/// row's tol, the drive's force to the tip segment's tension's plus tol.
struct SleeveFriction;

impl SleeveFriction {
    /// The stretches `d_j` = `S_j` - `S0_j`, j = 1..M, at the tip's pull W (the
    /// struct's doc; the roots in d, so a small strain keeps its digits:
    /// [`Sleeve::tension_d`]).
    fn chain(sl: &Sleeve, pull: f64) -> Vec<f64> {
        let m = sl.m();
        let mut d = vec![0.0; m];
        let tip = |x: f64| sl.tension_d(m - 1, x) * sl.c_th(m - 1, sl.s0[m - 1] + x).0 - pull;
        let lo = sl.slack_d(m - 1);
        d[m - 1] = bisect(tip, lo, bracket(tip, lo, 1e-6));
        for k in (0..m - 1).rev() {
            let (c1, th1) = sl.c_th(k + 1, sl.s0[k + 1] + d[k + 1]);
            let rhs = sl.tension_d(k + 1, d[k + 1]) * (c1 - sl.mu * th1);
            assert!(
                rhs >= 0.0,
                "{}: runner {} slides toward the tip (S > S* on its tip side)",
                sl.cable,
                k + 1
            );
            let f = |x: f64| {
                let (c, th) = sl.c_th(k, sl.s0[k] + x);
                sl.tension_d(k, x) * (c + sl.mu * th) - rhs
            };
            let lo = sl.slack_d(k);
            d[k] = bisect(f, lo, bracket(f, lo, 1e-6));
        }
        d
    }

    /// The stretches at the end: the chain at the pull the table's travel
    /// asks, their sum the tip's travel along u, w q1 (the laid reaches sum
    /// to `z_M` - `z_0`).
    fn end(sl: &Sleeve) -> Vec<f64> {
        let travel = sl.w * sl.q_end();
        assert!(
            travel > 0.0,
            "{}: the table draws the tip away from the ring",
            sl.cable
        );
        let reach = |w: f64| Self::chain(sl, w).iter().sum::<f64>() - travel;
        let pull = bisect(reach, 0.0, bracket(reach, 0.0, 1.0));
        Self::chain(sl, pull)
    }
}

impl Case for SleeveFriction {
    fn name(&self) -> &'static str {
        "sleeve_friction"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Static]
    }
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn derive(&self, scene: &Json, _h: f64) -> Vec<Expected> {
        every_body_held(scene);
        let sl = Sleeve::of(scene, "sleeve");
        let m = sl.m();
        assert!(
            sl.mu > 0.0 && sl.phi0.iter().all(|p| *p >= 2.0 / sl.mu),
            "phi0 >= 2 / mu on every segment: the angles hold (K.0 §6.1)"
        );
        assert!(
            sl.l0
                .iter()
                .zip(&sl.s0)
                .zip(&sl.phi0)
                .all(|((l, s), p)| { (l - s.hypot(sl.r * p)).abs() <= 4.0 * f64::EPSILON * l }),
            "laid at rest"
        );
        let d = Self::end(&sl);
        let s: Vec<f64> = (0..m).map(|j| sl.s0[j] + d[j]).collect();
        let tol = newton_tol_of(scene);
        let (dz, dt) = chain_tol(&sl, &s, sl.m(), tol);
        let t: Vec<f64> = (0..m).map(|j| sl.tension_d(j, d[j])).collect();
        let ct: Vec<(f64, f64)> = (0..m).map(|j| sl.c_th(j, s[j])).collect();
        let mut rows = Vec::new();
        let mut moved = 0.0;
        for k in 1..m {
            moved += d[k - 1];
            let z = sl.z[k] + moved;
            rows.push(Expected {
                quantity: label(format!("runner {k}'s place along the guide at the end (m)")),
                value: z,
                tol: k as f64 * dz,
            });
        }
        for j in 0..m {
            rows.push(Expected {
                quantity: label(format!("segment {}'s tension at the end (N)", j + 1)),
                value: t[j],
                tol: dt[j],
            });
        }
        for k in 1..m {
            let n = t[k - 1] * ct[k - 1].1 + t[k] * ct[k].1;
            let fz = t[k] * ct[k].0 - t[k - 1] * ct[k - 1].0;
            assert!(
                (fz - sl.mu * n).abs() <= 1e-9 * fz.abs(),
                "runner {k} at its bound: F_z {fz} against mu N {}",
                sl.mu * n
            );
            let phi = |j: usize| sl.phi0[j] / sl.helix(s[j], sl.phi0[j]);
            let fpsi = sl.r * (t[k - 1] * phi(k - 1) - t[k] * phi(k));
            assert!(
                fpsi.abs() < sl.mu * n,
                "runner {k}'s angle inside its bound: {fpsi} against {}",
                sl.mu * n
            );
            let dn = dt[k - 1] * ct[k - 1].1 + dt[k] * ct[k].1;
            rows.push(Expected {
                quantity: label(format!("runner {k}'s normal force N at the end (N)")),
                value: n,
                tol: dn,
            });
            rows.push(Expected {
                quantity: label(format!(
                    "runner {k}'s friction along the guide at the end, -mu N (N)"
                )),
                value: -fz,
                tol: sl.mu * dn + tol,
            });
        }
        rows.push(Expected {
            quantity: "the tip's drive force, T_M S_M w / P_M (N)",
            value: t[m - 1] * ct[m - 1].0 * sl.w,
            tol: dt[m - 1] + tol,
        });
        rows
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let sl = Sleeve::of(&out.run.scene, "sleeve");
        let m = sl.m();
        let last = |v: Vec<f64>| *v.last().unwrap();
        let mut v: Vec<f64> = (1..m)
            .map(|k| last(sl.runner_col(out, "runner_z", k)))
            .collect();
        v.extend((0..m).map(|j| last(sl.segment_col(out, "tension", j))));
        for k in 1..m {
            v.push(last(sl.runner_col(out, "runner_normal", k)));
            v.push(last(sl.runner_col(out, "runner_friction", k)));
        }
        v.push(last(out.run.dof("drive", &sl.tip)));
        v
    }
}

/// How a runner of the bunch stands (K.0 §7.2's classes, read from its
/// ring-side segment k: S*_k = mu r `phi_k^2` / 2, `S_slack,k` its slack reach).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stand {
    /// `phi_k` >= 2 / mu and `S0_k` <= S*_k: never moves.
    Lay,
    /// `phi_k` >= 2 / mu and `S_slack,k` <= S*_k < `S0_k`: slides toward the
    /// ring while its tip side unloads, locks at S*_k still taut.
    Window,
    /// Otherwise: slides until its ring-side segment carries nothing.
    NoLock,
}

/// What the bunch's derivation gives for one sleeve.
struct Bunch {
    /// Each runner's stand, and k*, the runner nearest the tip that locks.
    stands: Vec<Stand>,
    kstar: usize,
    /// The runners' places at the onset (held after it), `z_1..z`_{M-1} (m).
    z: Vec<f64>,
    /// The drive's progress at the onset ([`Sleeve::progress`]): the tip's
    /// travel toward the ring (m), or the ring's turn against the lay (rad).
    d_on: f64,
}

/// The bunch (goal-v1.10.0's item 4, the second case; K.0 §7.2, ruling
/// (d)): two sleeves (a third, fed by its ring, below: rung K.5), each laid taut at a `pretension` T0
/// (`L0_j = P0_j / (1 + T0 / EA)`) over M - 1 runners on its own fixed core, its tip driven
/// toward the ring by a table, d from 0 to past the onset, and held; one
/// core rough (mu > 0), one smooth (mu = 0, the limit, its own quantities).
///
/// Rough.  A runner k between a taut ring-side segment (T) and a slack one
/// carries `N_k` = T `th_k` and holds axially iff `S_k` <= S*_k = mu r `phi_k^2` /
/// 2, whatever T is, and in angle iff `phi_k` >= 2 / mu (asserted for every
/// segment, so no angle slips: rule 8 of K.0's notes).  So, from the ring
/// ([`Stand`]): a runner locked at its lay never moves; a window runner
/// slides toward the ring as its tip side unloads and locks at S*_k; a
/// runner that cannot lock slides until its ring-side segment is at its
/// slack reach.  k* is the runner nearest the tip that locks (every runner
/// before it locked at its lay, asserted: the rule's domain); past k* every
/// runner slides with the unloading, their tensions reaching zero together
/// as segment M unloads (each sliding runner keeps its two tensions' ratio
/// bounded).  The onset is the tip at `z_on = z_k* + sum_{j > k*} S_slack,j`
/// (`z_k* = z_{k*-1} + S0_k*` at its lay, `+ S*_k*` in the window), a travel
/// `d_on` = `z_M` - `z_on`.  Past it a runner beyond k* has both its segments
/// slack, no normal force and no force along the axis, so nothing in the
/// statics places it (K.0's verify note 2: where it stays is the hold rule's,
/// K.3's).  So the rough sleeve is laid with every runner locking, k* = M - 1
/// (asserted; rung K.1, attempt 2, the verifier's question 2): the runners
/// before it at their lays (S0 <= S*), the runner nearest the tip in the
/// window, so past the onset each runner has a taut ring-side segment and a
/// normal force T `th_k` > 0, and holds at its bound or under it by friction
/// it is shown to have; the class that cannot lock is the smooth sleeve's,
/// read before its onset.  At the end the runners are at their onset
/// places, segments 1..k* keep their tensions (the lay's T0, the window's
/// ring-side `EA` (P(S*) / L0 - 1)), and the further travel is segment M's
/// slack, `L0_M` - `P_M`.  Each is the step's: the runners are massless and
/// every body is held ([`every_body_held`]), so backward Euler meets each
/// lock and each slack reach exactly at any step ([`Case::step_free`]); the
/// window runner is forced to S* (its tip side unloads to zero at the onset,
/// and beside slack it holds iff S <= S*).
///
/// Smooth (mu = 0).  No runner holds, so `F_z` = `F_psi` = 0 at every runner:
/// one tension and one helix angle all along.  With the ring and the tip
/// unturned the twists sum to Phi = sum `phi0_j`, and with `P_j` = `L0_j` (1 +
/// eps) the reaches sum to the tip's place: (1 + eps) sum L0 =
/// `sqrt(z_tip^2 + (r Phi)^2)`, sin a = `r Phi / sqrt(z_tip^2 + (r Phi)^2)`,
/// `z_k = z_tip (L0_1 + ... + L0_k) / sum L0`, T = `EA` eps, `phi_j` = `L0_j` (1 + eps) sin a / r:
/// explicit at every frame before the onset, eps = 0, `d_on` = `z_M` -
/// sqrt((sum L0)^2 - (r Phi)^2), where the whole sleeve gathers evenly to
/// one helix angle (K.0's "the even spread").  Past it every tension is
/// zero and nothing places a runner, so the smooth sleeve is read at its
/// last taut frame (and its onset), not at the end.
///
/// The quantities.  Rough, at the last frame: the segments taut (k*),
/// each runner's place, each locked segment's tension, segment M's slack;
/// and the tip's travel at its first frame with segment M slack (the
/// frame's own travel, the table's: no frame within 1e-9 m of the onset,
/// asserted, so rounding cannot move the frame).  Smooth, at its last taut
/// frame: each runner's place, the one tension (segment 1's, and the
/// tensions' spread), sin a (segment 1's r phi / P, and the spread of r
/// `phi_j` / `P_j`); and its onset frame's travel.  Tolerances:
/// [`chain_tol`]'s on the taut segments; a place beside slack to the
/// reach a tension of tol stretches, tol L0 P / (`EA` S) a segment; a
/// count exact.
///
/// Fed (rung K.5, goal-v1.10.0's item 1 under twist feed: "a sleeve pushed
/// by its ring's twist"): a third sleeve laid as the rough one on its own
/// rough core, its far end on a ring (a hinge on the core's axis) whose
/// table turns it back against the lay, from 0 to past the onset, and
/// holds; the tip does not move.  Segment M's twist falls as the ring
/// turns, `phi_M` = `phi0_M` - theta ([`Sleeve`]'s `feed`), so its helix
/// shortens at its reach and it unloads: runner M - 1 sees what the rough
/// sleeve's sees, a taut ring-side segment beside an unloading one, and
/// the same rule stands it.  So its places, its locked segments' tensions
/// and k* are the rough sleeve's; its onset is the ring's turn at which
/// segment M, at its onset reach `S_M` = `z_M` - `z_k*`, carries nothing,
/// `theta_on` = `phi0_M` - sqrt(`L0_M^2` - `S_M^2`) / r (asserted `L0_M` > `S_M`),
/// and its slack at the end `L0_M` - P(`S_M`, `phi0_M` - `theta_end`), the
/// twist kept of the lay's sign (asserted: the unloading is monotone).
///
/// Which end locks first (rung K.5, both locked sleeves): the runners at
/// the fixed end, locked at their lays, never move, so each stays from
/// frame 0; the window runner beside the driven end sticks until the drive
/// reaches its slip ([`SleeveBunch::slip`], a scalar root), slides while
/// segment M unloads, and locks at S* at the onset, so it stays from the
/// onset's frame; and the slack piles beside the driven end.  Each is a
/// frame index (exact), told apart by the places' tolerance
/// ([`SleeveBunch::locked_tol`], the window runner's its own: rung K.5).
struct SleeveBunch;

impl SleeveBunch {
    fn bunch(sl: &Sleeve) -> Bunch {
        let m = sl.m();
        let stands: Vec<Stand> = (0..m - 1)
            .map(|k| {
                let star = sl.mu * sl.r * sl.phi0[k] * sl.phi0[k] / 2.0;
                let holds = sl.mu > 0.0 && sl.phi0[k] >= 2.0 / sl.mu;
                if holds && sl.s0[k] <= star {
                    Stand::Lay
                } else if holds && sl.slack_reach(k) <= star {
                    Stand::Window
                } else {
                    Stand::NoLock
                }
            })
            .collect();
        let kstar = stands
            .iter()
            .rposition(|s| *s != Stand::NoLock)
            .map_or(0, |i| i + 1);
        assert!(
            stands[..kstar.saturating_sub(1)]
                .iter()
                .all(|s| *s == Stand::Lay),
            "{}: every runner before k* locked at its lay (the rule's domain)",
            sl.cable
        );
        let mut z = Vec::new();
        let mut at = sl.z[0];
        for (k, stand) in stands.iter().enumerate() {
            at += if k + 1 < kstar || *stand == Stand::Lay && k + 1 == kstar {
                sl.s0[k]
            } else if k + 1 == kstar {
                sl.mu * sl.r * sl.phi0[k] * sl.phi0[k] / 2.0
            } else {
                sl.slack_reach(k)
            };
            z.push(at);
        }
        // rung K.5: a ring at the far end unloads segment M by its twist at its onset reach
        // (S_M = z_M - z_k*): P_M = L0_M at r phi_M = sqrt(L0_M^2 - S_M^2), a turn phi0_M - phi_M
        // against the lay
        if sl.mu > 0.0 && sl.feed != 0.0 {
            let reach = sl.z[m] - at;
            assert!(
                sl.l0[m - 1] > reach,
                "{}: segment M slackens by its twist at its onset reach",
                sl.cable
            );
            let phi_on = (sl.l0[m - 1] * sl.l0[m - 1] - reach * reach).sqrt() / sl.r;
            return Bunch {
                stands,
                kstar,
                z,
                d_on: sl.phi0[m - 1] - phi_on,
            };
        }
        let z_on = if sl.mu > 0.0 {
            at + sl.slack_reach(m - 1)
        } else {
            let (sum, phi): (f64, f64) = (sl.l0.iter().sum(), sl.phi0.iter().sum());
            let z_on = (sum * sum - (sl.r * phi).powi(2)).sqrt();
            let mut acc = 0.0;
            for (k, zk) in z.iter_mut().enumerate() {
                acc += sl.l0[k];
                *zk = sl.z[0] + z_on * acc / sum;
            }
            sl.z[0] + z_on
        };
        Bunch {
            stands,
            kstar,
            z,
            d_on: sl.z[m] - z_on,
        }
    }

    /// The frames' times (the scene's rate, to its duration).
    fn frames(scene: &Json) -> Vec<f64> {
        let rate = num(path(scene, &["scenario", "output_rate"]));
        let duration = num(path(scene, &["scenario", "duration"]));
        let mut times = Vec::new();
        let mut i = 0_u32;
        while f64::from(i) / rate <= duration * (1.0 + 1e-12) {
            times.push(f64::from(i) / rate);
            i += 1;
        }
        times
    }

    /// The index of the first frame whose travel is past the onset.
    fn onset_frame(scene: &Json, sl: &Sleeve, d_on: f64) -> usize {
        let times = Self::frames(scene);
        let d: Vec<f64> = times.iter().map(|t| sl.progress(sl.q_at(*t))).collect();
        assert!(
            d.iter().all(|x| (x - d_on).abs() > 1e-9),
            "{}: no frame within 1e-9 (m or rad) of the onset",
            sl.cable
        );
        d.iter()
            .position(|x| *x > d_on)
            .unwrap_or_else(|| panic!("{}: the table passes the onset", sl.cable))
    }

    /// Each segment's reach at the end: the runners at their places, the
    /// tip at its table's last row.
    fn end_reaches(sl: &Sleeve, bn: &Bunch) -> Vec<f64> {
        let mut s: Vec<f64> = Vec::with_capacity(sl.m());
        let mut prev = sl.z[0];
        for zk in &bn.z {
            s.push(zk - prev);
            prev = *zk;
        }
        s.push(sl.last_at(prev, sl.q_end()).0);
        s
    }

    /// The places' tolerance on a locked sleeve at the end: [`chain_tol`]'s
    /// dz, what a slack segment beside adds (`beside`), and the window
    /// runner's own (`window`), with the tensions'.
    ///
    /// The window runner (rung K.5, measured on the rough sleeve: 8.5e-11 m
    /// short of S* from its lock to the next solve that polished it, past
    /// `chain_tol`'s 5.4e-11): it locks beside a slack segment at its bound,
    /// where its ring-side segment's pull equals its friction (c = mu th at
    /// S*), so the row's stiffness is not the cord's `EA` term (which
    /// multiplies c - mu th = 0) but the tension times the bound's slope,
    /// `k_w = T (d c / dS - mu d th / dS) = T ((r phi)^2 + mu r phi^2 S / 2) /
    /// P^3` at S*, and a residual of tol leaves it tol / `k_w` off its place
    /// (1.0e-10 m on this lay).  It enters the window runner's place, the
    /// slack beside it and its segment's tension (`EA` S / (P L0) times it).
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn locked_tol(sl: &Sleeve, bn: &Bunch, tol: f64) -> (f64, f64, f64, Vec<f64>) {
        let m = sl.m();
        let s = Self::end_reaches(sl, bn);
        let (dz, mut dt) = chain_tol(sl, &s, bn.kstar, tol);
        let beside = (bn.kstar..m - 1)
            .map(|j| {
                let p = sl.helix(s[j], sl.phi0[j]);
                tol * sl.l0[j] * p / (sl.ea * s[j])
            })
            .sum::<f64>();
        let window = if bn.stands[m - 2] == Stand::Window {
            let j = m - 2;
            let (sj, rp) = (s[j], sl.r * sl.phi0[j]);
            let p = sl.helix(sj, sl.phi0[j]);
            let k_w = sl.tension(j, sj)
                * (rp * rp + sl.mu * sl.r * sl.phi0[j] * sl.phi0[j] * sj / 2.0)
                / p.powi(3);
            assert!(
                k_w > 0.0,
                "{}: the window runner held by its bound's slope",
                sl.cable
            );
            let w = tol / k_w;
            dt[j] += sl.ea * sj / (p * sl.l0[j]) * w;
            w
        } else {
            0.0
        };
        (dz, beside, window, dt)
    }

    /// The window runner's slip (rung K.5, item 1's stick-slip): runner k* =
    /// M - 1 in the window holds at its lay while its far side carries
    /// `T_M (c_M + mu th_M) >= T0_{M-1} (c_{M-1} - mu th_{M-1})` (its two
    /// segments' pulls along u against mu `N_k`, its ring-side segment at the
    /// lay's tension and helix, c = S / P, th = r phi^2 / (2 P)); segment M
    /// unloads as the drive progresses (its reach falls on a slide, its twist
    /// on a ring), so the hold fails once, at the root of the difference in
    /// the drive's coordinate, found by bisection between the lay (held:
    /// asserted) and the onset (`T_M` = 0, slipping: S0 > S*).  Returns the
    /// progress there ([`Sleeve::progress`]).
    fn slip(sl: &Sleeve, bn: &Bunch) -> f64 {
        let m = sl.m();
        assert_eq!(
            bn.stands[m - 2],
            Stand::Window,
            "{}: runner M - 1 in its window",
            sl.cable
        );
        let j = m - 2;
        let (c1, th1) = sl.c_th(j, sl.s0[j]);
        let low = sl.tension(j, sl.s0[j]) * (c1 - sl.mu * th1);
        let hold = |q: f64| {
            let (sm, phi) = sl.last_at(sl.z[m - 1], q);
            let p = sl.helix(sm, phi);
            let t = sl.tension_at(m - 1, sm, phi);
            t * (sm / p + sl.mu * sl.r * phi * phi / (2.0 * p)) - low
        };
        let unit = if sl.feed == 0.0 { -sl.w } else { sl.feed };
        let (mut a, mut b) = (0.0, bn.d_on / unit);
        assert!(
            hold(a) > 0.0 && hold(b) < 0.0,
            "{}: the window runner holds at the lay and slips by the onset",
            sl.cable
        );
        for _ in 0..200 {
            let mid = 0.5 * (a + b);
            if hold(mid) > 0.0 {
                a = mid;
            } else {
                b = mid;
            }
        }
        sl.progress(0.5 * (a + b))
    }

    /// A locked sleeve's rows (rung K.1's rough sleeve, tip-driven; rung
    /// K.5's fed sleeve, its ring turned against the lay): every runner
    /// locks, k* = M - 1 (asserted), so past the onset each runner has a
    /// taut ring-side segment and a normal force.
    #[expect(
        clippy::too_many_lines,
        reason = "one sleeve's rows in the doc's order"
    )]
    fn locked(scene: &Json, name: &str, tol: f64) -> Vec<Expected> {
        let sl = Sleeve::of(scene, name);
        let m = sl.m();
        assert!(
            sl.mu > 0.0 && sl.phi0.iter().all(|p| *p >= 2.0 / sl.mu),
            "{name}: phi0 >= 2 / mu on every segment (no angle slips: K.0's rule 8)"
        );
        let bn = Self::bunch(&sl);
        println!(
            "{name}: the runners stand {:?}, k* = {}",
            bn.stands, bn.kstar
        );
        // every runner locks (rung K.1, attempt 2): past the onset a runner beyond k* has both
        // its segments slack, no normal force and no axial force, so nothing in the statics
        // places it (K.0's verify note 2, the hold rule K.3's); the sleeve is laid so the
        // runner nearest the tip is k*, its ring side taut at its lock, held by a normal force
        assert_eq!(
            bn.kstar,
            m - 1,
            "{name}: every runner locks (none forceless past the onset)"
        );
        let d_end = sl.progress(sl.q_end());
        assert!(d_end > bn.d_on, "{name}: the table passes the onset");
        // rung K.5: the ring turns segment M's twist down without passing through zero, so its
        // helix shortens monotonically (the chains' rule is a monotone path's)
        assert!(
            sl.last_at(sl.z[m - 1], sl.q_end()).1 >= 0.0,
            "{name}: segment M's twist stays of the lay's sign"
        );
        // the onset frame's own travel
        let times = Self::frames(scene);
        let i_on = Self::onset_frame(scene, &sl, bn.d_on);
        let d_frame = sl.progress(sl.q_at(times[i_on]));
        let s = Self::end_reaches(&sl, &bn);
        let (dz, beside, window, dt) = Self::locked_tol(&sl, &bn, tol);
        let mut rows = vec![Expected {
            quantity: label(format!("{name}: segments taut at the end, k*")),
            value: bn.kstar as f64,
            tol: 0.0,
        }];
        for k in 0..m - 1 {
            rows.push(Expected {
                quantity: label(format!("{name}: runner {}'s place at the end (m)", k + 1)),
                value: bn.z[k],
                tol: (k + 1) as f64 * dz + beside + if k + 2 == m { window } else { 0.0 },
            });
        }
        for j in 0..bn.kstar {
            rows.push(Expected {
                quantity: label(format!(
                    "{name}: segment {}'s tension at the end (N)",
                    j + 1
                )),
                value: sl.tension(j, s[j]),
                tol: dt[j],
            });
        }
        let (sm, phi_m) = sl.last_at(bn.z[m - 2], sl.q_end());
        rows.push(Expected {
            quantity: label(format!("{name}: segment M's slack at the end, L0 - P (m)")),
            value: sl.l0[m - 1] - sl.helix(sm, phi_m),
            tol: m as f64 * dz + beside + window,
        });
        rows.push(Expected {
            quantity: label(if sl.feed == 0.0 {
                format!("{name}: the tip's travel at its first frame past the onset (m)")
            } else {
                format!("{name}: the ring's turn at its first frame past the onset (rad)")
            }),
            value: d_frame,
            tol: 1e-12,
        });
        // rung K.5, which end locks first (item 1's stick-slip): the runners locked at their
        // lays never move, so each stays from frame 0; the window runner sticks until the
        // drive reaches its slip ([`SleeveBunch::slip`]), slides, and locks at S* at the
        // onset, so it stays from the onset's frame; frames are told apart by the places'
        // tolerance (the read's), and no frame is within 1e-9 of the slip, so rounding
        // cannot move the frame
        let d_slip = Self::slip(&sl, &bn);
        let progress: Vec<f64> = times.iter().map(|t| sl.progress(sl.q_at(*t))).collect();
        assert!(
            progress.iter().all(|x| (x - d_slip).abs() > 1e-9),
            "{name}: no frame within 1e-9 of the window runner's slip"
        );
        let i_slip = progress
            .iter()
            .position(|x| *x > d_slip)
            .unwrap_or_else(|| panic!("{name}: the table passes the slip"));
        println!(
            "{name}: the window runner slips at progress {d_slip:.10e} (frame {i_slip}) and \
             locks at the onset {:.10e} (frame {i_on}); the slack piles beside the driven end",
            bn.d_on
        );
        for (k, stand) in bn.stands.iter().enumerate() {
            rows.push(Expected {
                quantity: label(format!(
                    "{name}: runner {}'s lock, the first frame from which it stays (index)",
                    k + 1
                )),
                value: if *stand == Stand::Lay {
                    0.0
                } else {
                    i_on as f64
                },
                tol: 0.0,
            });
        }
        rows.push(Expected {
            quantity: label(format!(
                "{name}: runner M - 1's first frame of slip, past its stick (index)"
            )),
            value: i_slip as f64,
            tol: 0.0,
        });
        rows
    }

    /// A locked sleeve's reads, in [`SleeveBunch::locked`]'s order.
    fn read_locked(out: &Out, name: &str) -> Vec<f64> {
        let sc = &out.run.scene;
        let tol = newton_tol_of(sc);
        let last = |v: Vec<f64>| *v.last().unwrap();
        let sl = Sleeve::of(sc, name);
        let m = sl.m();
        let bn = Self::bunch(&sl);
        let kstar = bn.kstar;
        let taut = (0..m)
            .filter(|j| last(sl.segment_col(out, "tension", *j)) > tol)
            .count();
        let mut v = vec![taut as f64];
        let zs: Vec<Vec<f64>> = (1..m).map(|k| sl.runner_col(out, "runner_z", k)).collect();
        v.extend(zs.iter().map(|z| *z.last().unwrap()));
        v.extend((0..kstar).map(|j| last(sl.segment_col(out, "tension", j))));
        v.push(
            last(sl.segment_col(out, "rest", m - 1))
                - last(sl.segment_col(out, "twist_length", m - 1)),
        );
        let i_on = Self::read_onset(out, &sl);
        v.push(sl.progress(out.run.dof("q", &sl.tip)[i_on]));
        // a runner has moved at a frame when its place differs by more than the places'
        // tolerance (the derivation's largest)
        let (dz, beside, window, _) = Self::locked_tol(&sl, &bn, tol);
        let thr = (m - 1) as f64 * dz + beside + window;
        for z in &zs {
            let end = *z.last().unwrap();
            let stays = z
                .iter()
                .rposition(|x| (x - end).abs() > thr)
                .map_or(0, |i| i + 1);
            v.push(stays as f64);
        }
        let z = &zs[m - 2];
        v.push(
            z.iter()
                .position(|x| (x - z[0]).abs() > thr)
                .unwrap_or(z.len()) as f64,
        );
        v
    }

    /// The smooth sleeve at a tip place `z_tip` before its onset: (eps, sin a,
    /// each runner's place, each segment's reach and twist).
    fn spread(sl: &Sleeve, z_tip: f64) -> (f64, f64, Vec<f64>, Vec<f64>, Vec<f64>) {
        let (sum, phi): (f64, f64) = (sl.l0.iter().sum(), sl.phi0.iter().sum());
        let reach = z_tip - sl.z[0];
        let hyp = reach.hypot(sl.r * phi);
        let (eps, sina) = (hyp / sum - 1.0, sl.r * phi / hyp);
        let mut z = Vec::new();
        let mut acc = 0.0;
        for l in &sl.l0[..sl.m() - 1] {
            acc += l;
            z.push(sl.z[0] + reach * acc / sum);
        }
        let s = sl
            .l0
            .iter()
            .map(|l| l * (1.0 + eps) * reach / hyp)
            .collect();
        let tw = sl
            .l0
            .iter()
            .map(|l| l * (1.0 + eps) * sina / sl.r)
            .collect();
        (eps, sina, z, s, tw)
    }

    /// The smooth sleeve's rows.
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn smooth(scene: &Json, tol: f64) -> Vec<Expected> {
        let sl = Sleeve::of(scene, "smooth");
        assert!(sl.mu.total_cmp(&0.0).is_eq(), "smooth: mu = 0");
        let m = sl.m();
        let bn = Self::bunch(&sl);
        let i_on = Self::onset_frame(scene, &sl, bn.d_on);
        assert!(i_on >= 2, "smooth: a taut frame after the lay's");
        let times = Self::frames(scene);
        let d_frame = -sl.w * sl.q_at(times[i_on]);
        let (eps, sina, z, s, phi) = Self::spread(&sl, sl.tip_z(sl.q_at(times[i_on - 1])));
        assert!(eps > 0.0, "smooth: taut at its last taut frame");
        // the spread's own check: at the onset (eps = 0) its places are the bunch's
        let (e0, _, z0, ..) = Self::spread(&sl, sl.z[m] - bn.d_on);
        assert!(
            e0.abs() <= 1e-12 && z0.iter().zip(&bn.z).all(|(a, b)| (a - b).abs() <= 1e-12),
            "smooth: the even spread at the onset"
        );
        let t = sl.ea * eps;
        // the free runners' tolerance: a residual of tol in z's row moves a runner tol / k_z, in
        // psi's (N m) tol / k_psi, k_psi = EA (r^2 phi / P)^2 / L0 + T r^2 S^2 / P^3 (K.0 §6.1: the
        // geometric term kept); a turn dpsi moves a place by about r^2 phi / S times it
        let (mut kz, mut kpsi, mut lever) = (f64::INFINITY, f64::INFINITY, 0.0_f64);
        for j in 0..m {
            let p = s[j].hypot(sl.r * phi[j]);
            let r2 = sl.r * sl.r;
            kz = kz.min(
                sl.ea * (s[j] / p).powi(2) / sl.l0[j] + t * (sl.r * phi[j]).powi(2) / p.powi(3),
            );
            kpsi = kpsi.min(
                sl.ea * (r2 * phi[j] / p).powi(2) / sl.l0[j] + t * r2 * s[j] * s[j] / p.powi(3),
            );
            lever = lever.max(r2 * phi[j] / s[j]);
        }
        let (dpsi, mf) = (tol / kpsi, m as f64);
        let dz = mf * (tol / kz + lever * dpsi);
        let l_min = sl.l0.iter().copied().fold(f64::INFINITY, f64::min);
        let dt = tol + 2.0 * sl.ea / l_min * (dz + sl.r * dpsi);
        let dsin = 2.0 * (sl.r * dpsi + dz) / l_min;
        let mut rows = Vec::new();
        for (k, zk) in z.iter().enumerate() {
            rows.push(Expected {
                quantity: label(format!(
                    "smooth (mu 0): runner {}'s place at its last taut frame (m)",
                    k + 1
                )),
                value: *zk,
                tol: (k + 1) as f64 * dz,
            });
        }
        rows.extend([
            Expected {
                quantity: "smooth: the one tension, segment 1's, at its last taut frame (N)",
                value: t,
                tol: dt,
            },
            Expected {
                quantity: "smooth: the tensions' spread over the segments there (N)",
                value: 0.0,
                tol: 2.0 * dt,
            },
            Expected {
                quantity: "smooth: the one helix angle's sine, segment 1's r phi / P, there",
                value: sina,
                tol: dsin,
            },
            Expected {
                quantity: "smooth: the sines' spread over the segments there",
                value: 0.0,
                tol: 2.0 * dsin,
            },
            Expected {
                quantity: "smooth: the tip's travel at its first frame past the onset (m)",
                value: d_frame,
                tol: 1e-12,
            },
        ]);
        rows
    }

    /// The index of a run's first frame with a sleeve's last segment slack
    /// (its tension at most `newton_tol`).
    fn read_onset(out: &Out, sl: &Sleeve) -> usize {
        let tol = newton_tol_of(&out.run.scene);
        sl.segment_col(out, "tension", sl.m() - 1)
            .iter()
            .position(|t| *t <= tol)
            .unwrap_or_else(|| panic!("{}: the last segment never slack", sl.cable))
    }
}

impl Case for SleeveBunch {
    fn name(&self) -> &'static str {
        "sleeve_bunch"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Convergence]
    }
    fn step_free(&self) -> bool {
        true
    }
    fn derive(&self, scene: &Json, _h: f64) -> Vec<Expected> {
        every_body_held(scene);
        let tol = newton_tol_of(scene);
        let mut rows = Self::locked(scene, "rough", tol);
        rows.extend(Self::smooth(scene, tol));
        // rung K.5: the third sleeve, fed by its ring's twist
        rows.extend(Self::locked(scene, "fed", tol));
        rows
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let sc = &out.run.scene;
        let m = Sleeve::of(sc, "smooth").m();
        // rough, at the last frame
        let mut v = Self::read_locked(out, "rough");
        // smooth, at its last taut frame
        let sm = Sleeve::of(sc, "smooth");
        let i_on = Self::read_onset(out, &sm);
        let i = i_on - 1;
        v.extend((1..m).map(|k| sm.runner_col(out, "runner_z", k)[i]));
        let t: Vec<f64> = (0..m)
            .map(|j| sm.segment_col(out, "tension", j)[i])
            .collect();
        let sines: Vec<f64> = (0..m)
            .map(|j| {
                sm.r * sm.segment_col(out, "twist_angle", j)[i]
                    / sm.segment_col(out, "twist_length", j)[i]
            })
            .collect();
        let spread = |x: &[f64]| {
            x.iter().copied().fold(f64::NEG_INFINITY, f64::max)
                - x.iter().copied().fold(f64::INFINITY, f64::min)
        };
        v.extend([
            t[0],
            spread(&t),
            sines[0],
            spread(&sines),
            -sm.w * out.run.dof("q", &sm.tip)[i_on],
        ]);
        v.extend(Self::read_locked(out, "fed"));
        v
    }
}

/// The time the [`SleeveStrings`] case holds its via's slide to zero over:
/// the run's last 0.2 s, a fifth of its second, after the weight has
/// stopped (the derivation asserts it stops 0.1 s before at the latest).
const HOLD_WINDOW: f64 = 0.2;

/// The strings' friction (goal-v1.10.0's item 4, the third case; K.0 §7.3,
/// item 3's `bears_on`): a cord (the strings) from an `end` on a weight W's
/// slide over a `via` V on a fixed core to an `end` on a counterweight m's
/// slide, each slide along its strand (asserted: the turn at V holds as
/// they move), the turn `theta_v` at V the strands' angle, `e = e^(mu_v theta_v)`,
/// `mu_v` the friction table's for the strings and the core; and a
/// sleeve, one twisted segment from an `end` on the core to an `end` on a
/// ring (a hinge about the core's axis, turned by its table), laid at rest
/// untwisted on the core's `cylinder` guide (its twist's cylinder, asserted
/// the guide's), declaring `bears_on` V.  Its pressure on the core, N = T r
/// phi^2 / P (K.0 §4: T = `EA` (P / L0 - 1), P = sqrt(S^2 + (r phi)^2),
/// phi the ring's turn), is the via's added normal force: V holds while
///
/// ```text
/// F_w <= e F_c + mu_v N,    F_w = W (g . a_w),  F_c = m (g . a_c),
/// ```
///
/// and slips at that bound otherwise (K.0 §7.3's rule, as the K.3 row is to
/// state it).  Before the ring turns (N = 0) `F_w` > e `F_c` (asserted), so the
/// weight falls as `capstan_slip`'s load does: with the strands' strain
/// factor k = (1 + e `T_c` / `EA`) / (1 + `T_c` / `EA`), `T_c` = m ((g . `a_c`) +
/// `a_c`), the counterweight rises at `a_c` = (`F_w` - e `F_c` - `mu_v` N) / (W k + e
/// m) and the weight falls at k `a_c` (`CapstanSlip::accelerations`' fixed
/// point; the strands laid at those steady tensions, the scene's
/// `pretension`, asserted within `newton_tol`).  It holds once N >= N* =
/// (`F_w` - e `F_c`) / `mu_v`, at the ring's turn phi*, the one root of N(phi) =
/// N* (N grows with phi from 0 at the lay).
///
/// The quantities.  The weight's speed at `t_a`, the ring's first turn: k `a_c`
/// `t_a` (backward Euler's velocity under a constant acceleration is exact:
/// `capstan_slip`'s doc), to `t_a` `newton_tol` (1 / W + 1 / m), the momentum
/// rows' acceptance over the steps.  The threshold: the ring's turn at the
/// weight's fastest frame, where its acceleration k `a_c` changes sign, N =
/// N*: phi*, to the turn the ring makes in a frame and two steps (the
/// sampled peak within a frame of the true one; backward Euler's
/// acceleration read at a step's end, a step's lag).  At the end the
/// sleeve's tension and its pressure T r phi^2 / P, functions of the ring's
/// table alone (no free coordinate on the sleeve), to `newton_tol` (times
/// 1 + r phi^2 / P for the pressure); and the strings' slide through V over
/// the last [`HOLD_WINDOW`] s, zero (held: the via's stick row keeps s), to
/// twice the cord row's exactness, `newton_tol` L / `EA` (the module's doc).
/// The weight stops while the ring still turns (asserted, from k `a_c`
/// integrated over the table's turn), so after the stick N only grows: the
/// demand's ringing after it, (W + e m) times the deceleration at the
/// stick, is at most the margin `mu_v` N - (`F_w` - e `F_c`) there, and the hold
/// is never lost.
struct SleeveStrings;

/// What [`SleeveStrings`] derives from its scene.
struct Strings {
    /// The sleeve's radius, reach, rest length, `EA`, laid twist, and the
    /// ring's share in its twist (theta = theta0 - q share: the ring the
    /// route's second node).
    r: f64,
    s: f64,
    l0: f64,
    ea: f64,
    theta0: f64,
    share: f64,
    /// The weights' masses, their pulls along their slides, `mu_v`, e.
    mw: f64,
    mc: f64,
    fw: f64,
    fc: f64,
    mu_v: f64,
    e: f64,
    /// The strands' strain factor k at the steady slip (N = 0).
    k: f64,
    /// The strands' `EA` and the longer strand's laid length.
    ea_cord: f64,
    l_max: f64,
    /// The ring's table: its first turn `t_a`, its last `t_b`, its turn there.
    t_a: f64,
    t_b: f64,
    q_b: f64,
}

impl Strings {
    #[expect(
        clippy::too_many_lines,
        clippy::many_single_char_names,
        reason = "one scene's two cords read in the derivation's order, named as in the doc"
    )]
    fn of(scene: &Json) -> Self {
        let sleeve = cable_named(scene, "sleeve");
        let sn = arr(path(sleeve, &["nodes"]));
        assert!(
            sn.len() == 2 && st(&sn[0], "type") == "end" && st(&sn[1], "type") == "end",
            "the sleeve: one twisted segment between two ends"
        );
        let core = st(&sn[0], "body");
        let ring = st(&sn[1], "body");
        let b = body(scene, core);
        assert_eq!(st(b, "kind"), "fixed", "the core does not move");
        let tw = path(&sn[0], &["twist"]);
        let r = num(path(tw, &["radius"]));
        let (ta, tp) = (
            unit(v3(path(tw, &["axis"]))),
            tw.get("point").map_or([0.0; 3], v3),
        );
        let on_guide = arr(path(b, &["guides"])).iter().any(|g| {
            let (ga, gp) = (
                unit(v3(path(g, &["axis"]))),
                g.get("point").map_or([0.0; 3], v3),
            );
            let off = sub(tp, gp);
            st(g, "kind") == "cylinder"
                && num(path(g, &["radius"])).total_cmp(&r).is_eq()
                && norm(cross(ta, ga)) <= 1e-12
                && norm(sub(off, scale(dot(off, ga), ga))) <= 1e-12 * r
        });
        assert!(on_guide, "the sleeve lies on a cylinder guide of the core");
        let u = qrot(body_turn(b), ta);
        let s = dot(u, sub(node_world(scene, &sn[1]), node_world(scene, &sn[0])));
        let theta0 = 2.0 * PI * tw.get("turns").map_or(0.0, num);
        assert!(
            sleeve.get("pretension").is_none() && sleeve.get("slack").is_none(),
            "the sleeve laid at rest"
        );
        assert_eq!(st(body(scene, ring), "kind"), "hinge", "the ring turns");
        let share = dot(axis_of(scene, ring), u);
        assert!(
            (share.abs() - 1.0).abs() <= 1e-12,
            "the ring turns about the core's axis"
        );
        // bears_on: the strings' via, on the core
        let strings = cable_named(scene, "strings");
        let bears = arr(path(tw, &["bears_on"]));
        assert_eq!(bears.len(), 1, "the sleeve bears on one node");
        assert_eq!(st(&bears[0], "cable"), st(strings, "name"));
        let vn = arr(path(strings, &["nodes"]));
        assert_eq!(vn.len(), 3, "the strings: end, via, end");
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a node's index, a small whole number"
        )]
        let at = num(path(&bears[0], &["node"])) as usize;
        assert!(
            at == 1 && st(&vn[1], "type") == "via" && st(&vn[1], "body") == core,
            "the sleeve bears on the strings' via, on its own core"
        );
        let (pw, pv, pc) = (
            node_world(scene, &vn[0]),
            node_world(scene, &vn[1]),
            node_world(scene, &vn[2]),
        );
        let (u_in, u_out) = (unit(sub(pv, pw)), unit(sub(pc, pv)));
        let theta_v = dot(u_in, u_out).clamp(-1.0, 1.0).acos();
        let (wb, cb) = (st(&vn[0], "body"), st(&vn[2], "body"));
        let (aw, ac) = (axis_of(scene, wb), axis_of(scene, cb));
        assert!(
            norm(cross(aw, u_in)) <= 1e-12 && norm(cross(ac, u_out)) <= 1e-12,
            "each slide along its strand: the turn at V holds as they move"
        );
        let mu_v = mu(scene, st(strings, "material"), st(b, "material"));
        let e = (mu_v * theta_v).exp();
        let (mw, mc) = (mass(scene, wb), mass(scene, cb));
        let g = gravity(scene);
        let (fw, fc) = (mw * dot(g, aw), mc * dot(g, ac));
        assert!(
            fw > e * fc && fc > 0.0,
            "the weight outweighs the via's hold: it slips"
        );
        let ea_cord = num(path(strings, &["EA"]));
        let mut a_c = (fw - e * fc) / (mw + mc * e);
        let mut k = 1.0;
        for _ in 0..100 {
            let t_c = fc + mc * a_c;
            k = (1.0 + e * t_c / ea_cord) / (1.0 + t_c / ea_cord);
            a_c = (fw - e * fc) / (mw * k + mc * e);
        }
        let t_c = fc + mc * a_c;
        let t_steady = [e * t_c, t_c];
        let laid = common::nums(path(strings, &["pretension"]));
        let tol = newton_tol_of(scene);
        assert!(
            laid.len() == 2
                && laid
                    .iter()
                    .zip(&t_steady)
                    .all(|(a, b)| (a - b).abs() <= tol),
            "the strands laid at the steady slip's tensions {t_steady:?}: {laid:?}"
        );
        let rows = angle_rows(scene, ring).expect("the ring's table");
        let moving: Vec<_> = rows
            .windows(2)
            .filter(|w| w[1].1.total_cmp(&w[0].1).is_ne())
            .collect();
        assert!(
            rows[0].1 == 0.0
                && moving.len() == 1
                && moving[0][1].1 > moving[0][0].1
                && moving[0][0].1 == 0.0,
            "the ring's table: held at the lay, one turn up, held"
        );
        Strings {
            r,
            s,
            l0: s.hypot(r * theta0),
            ea: num(path(sleeve, &["EA"])),
            theta0,
            share,
            mw,
            mc,
            fw,
            fc,
            mu_v,
            e,
            k,
            ea_cord,
            l_max: norm(sub(pv, pw)).max(norm(sub(pc, pv))),
            t_a: moving[0][0].0,
            t_b: moving[0][1].0,
            q_b: moving[0][1].1,
        }
    }
    /// The sleeve's twist at the ring's coordinate q.
    fn theta(&self, q: f64) -> f64 {
        self.theta0 - q * self.share
    }
    /// Its helix, tension and pressure N = T r theta^2 / P at q.
    fn sleeve_at(&self, q: f64) -> (f64, f64, f64) {
        let th = self.theta(q);
        let p = self.s.hypot(self.r * th);
        let t = self.ea * (p / self.l0 - 1.0).max(0.0);
        (p, t, t * self.r * th * th / p)
    }
    /// The ring's coordinate at time t (its table's).
    fn q_at(scene: &Json, t: f64) -> f64 {
        Given::Table(angle_rows(scene, &Self::ring(scene)).unwrap()).at(t)
    }
    /// The ring's body.
    fn ring(scene: &Json) -> String {
        let sn = arr(path(cable_named(scene, "sleeve"), &["nodes"]));
        st(&sn[1], "body").to_string()
    }
    /// The weight's fall acceleration at the pressure N, slipping.
    fn fall(&self, n: f64) -> f64 {
        self.k * (self.fw - self.e * self.fc - self.mu_v * n)
            / (self.mw * self.k + self.mc * self.e)
    }
}

impl Case for SleeveStrings {
    fn name(&self) -> &'static str {
        "sleeve_strings"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Static]
    }
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let sg = Strings::of(scene);
        let tol = newton_tol_of(scene);
        let duration = num(path(scene, &["scenario", "duration"]));
        let rate = num(path(scene, &["scenario", "output_rate"]));
        // the threshold
        let n_star = (sg.fw - sg.e * sg.fc) / sg.mu_v;
        let phi = |q: f64| sg.sleeve_at(q).2 - n_star;
        let q_star = bisect(phi, 0.0, sg.q_b);
        // the stop: the fall's speed, k a_c integrated over the ring's table at the step, from rest
        let (mut v, mut t, mut peak) = (0.0_f64, 0.0_f64, 0.0_f64);
        let t_stop = loop {
            t += h;
            v += h * sg.fall(sg.sleeve_at(Strings::q_at(scene, t)).2);
            peak = peak.max(v);
            if v <= 0.0 && peak > 0.0 {
                break t;
            }
            assert!(t < duration, "the weight stops before the end");
        };
        println!(
            "sleeve_strings: N* = {n_star} N at the ring's turn {}, the weight's fastest fall {peak} \
             m/s, its stop at {t_stop} s (the ring turning until {})",
            sg.theta(q_star).abs(),
            sg.t_b
        );
        assert!(
            t_stop < sg.t_b,
            "the weight stops while the ring still turns (the hold never lost)"
        );
        assert!(
            t_stop + 0.1 <= duration - HOLD_WINDOW,
            "the weight stopped 0.1 s before the hold's window"
        );
        assert!(
            (sg.t_a * rate - (sg.t_a * rate).round()).abs() <= 1e-9,
            "a frame at the ring's first turn"
        );
        let (p, t_end, n_end) = sg.sleeve_at(sg.q_b);
        let th = sg.theta(sg.q_b);
        let turn_rate = sg.q_b / (sg.t_b - sg.t_a);
        vec![
            Expected {
                quantity: "the weight's speed at the ring's first turn, slipping (m/s)",
                value: sg.fall(0.0) * sg.t_a,
                tol: sg.t_a * tol * (1.0 / sg.mw + 1.0 / sg.mc),
            },
            Expected {
                quantity: "the threshold: the ring's turn at the weight's fastest frame, phi* (rad)",
                value: sg.theta(q_star).abs(),
                tol: turn_rate * (1.0 / rate + 2.0 * h),
            },
            Expected {
                quantity: "the sleeve's tension at the end (N)",
                value: t_end,
                tol,
            },
            Expected {
                quantity: "the sleeve's pressure on the via at the end, T r theta^2 / P (N)",
                value: n_end,
                tol: tol * (1.0 + sg.r * th * th / p),
            },
            Expected {
                quantity: "the strings' slide through the via over the hold's window (m)",
                value: 0.0,
                tol: 2.0 * tol * sg.l_max / sg.ea_cord,
            },
        ]
    }
    #[expect(
        clippy::many_single_char_names,
        reason = "the run's quantities, named as the derivation's"
    )]
    fn read(&self, out: &Out) -> Vec<f64> {
        let sc = &out.run.scene;
        let sg = Strings::of(sc);
        let rate = out.run.rate();
        let strings = cable_named(sc, "strings");
        let vn = arr(path(strings, &["nodes"]));
        let weight = st(&vn[0], "body");
        let ring = Strings::ring(sc);
        let v = out.run.dof("v", weight);
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a frame's index, a small whole number"
        )]
        let frame = |t: f64| (t * rate).round() as usize;
        let fastest = common::argmax(&v);
        let q = out.run.dof("q", &ring);
        let last = |a: &str| {
            *out.run
                .a(a)
                .col(out.run.idx(
                    if a.starts_with("twist_") {
                        "twists"
                    } else {
                        "segments"
                    },
                    "sleeve:0",
                ))
                .last()
                .unwrap()
        };
        let (t, th, p) = (last("tension"), last("twist_angle"), last("twist_length"));
        let s = out.run.a("s").col(
            out.run
                .idx("inner_nodes", &format!("{}:1", st(strings, "name"))),
        );
        let duration = num(path(sc, &["scenario", "duration"]));
        vec![
            v[frame(sg.t_a)],
            sg.theta(q[fastest]).abs(),
            t,
            t * sg.r * th * th / p,
            s[s.len() - 1] - s[frame(duration - HOLD_WINDOW)],
        ]
    }
}

/// The share of a sleeve's `node` energy by which its runners' booking may
/// differ from their friction's work, the owner's ruling 3 of 2026-11-25
/// (two frictions on one contact: if the over-count passes 5 % of the bunch
/// case's node energy, the record says so and the question is ruled again).
const RUNNER_BOOKING_SHARE: f64 = 0.05;

/// The scene with one cable alone: its nodes' bodies, their drives, the
/// rest of the scene as it is.
fn cable_alone(scene: &Json, name: &str) -> Json {
    let mut one = scene.clone();
    let cab = cable_named(scene, name).clone();
    let bodies: Vec<String> = arr(path(&cab, &["nodes"]))
        .iter()
        .map(|n| st(n, "body").to_string())
        .collect();
    *path_mut(&mut one, &["tendons", "cables"]) = Json::Array(vec![cab]);
    let keep = |b: &Json| bodies.iter().any(|n| n == st(b, "body"));
    let kept: Vec<Json> = arr(path(scene, &["bodies"]))
        .iter()
        .filter(|b| bodies.iter().any(|n| n == st(b, "name")))
        .cloned()
        .collect();
    *path_mut(&mut one, &["bodies"]) = Json::Array(kept);
    let drives: Vec<Json> = arr(path(scene, &["drives"]))
        .iter()
        .filter(|d| keep(d))
        .cloned()
        .collect();
    *path_mut(&mut one, &["drives"]) = Json::Array(drives);
    one
}

/// Rung K.5 (the owner's ruling 3 of 2026-11-25, for question 2's
/// decision): each runner's slip is booked as `node` by the elastic energy
/// it releases (K.3), which for a massless runner at its bound is its
/// friction's work, `mu N_k |dz|` along the axis and `mu r N_k |dpsi|` about
/// it, plus the node drag's `NODE_DRAG v dz`.  Each locked sleeve of the
/// bunch (the rough one, tip-driven; the fed one, its ring turned) is run
/// alone at its step, so the run's `node` account is its runners' alone,
/// and the sum over its runners of `mu N_k |dz_k| + mu r N_k |dpsi_k|` over
/// the frames (N by the trapezoid; a runner's place and turn from its
/// segments: z by `runner_col`, `psi_k = psi_{k-1} + phi0_{k-1} - phi_{k-1}`
/// from the ring's turn 0, the runner's law) is held to the account within
/// [`RUNNER_BOOKING_SHARE`] of it.  Each runner's share is printed.
#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "the doc's quantities: h, m, n, z, the scene's path p"
)]
fn each_runners_slip_is_booked_as_its_friction_s_work() {
    let scene = read_json(&folder("sleeve_bunch").join("scene.json"));
    let fl = flags("sleeve_bunch");
    let h = step_of(&scene);
    for (name, div) in [("rough", 1.0), ("rough", 2.0), ("fed", 1.0), ("fed", 2.0)] {
        let tag = format!("booking-{name}-{div}");
        let mut one = cable_alone(&scene, name);
        *path_mut(&mut one, &["tendons", "settings", "step"]) = Json::Float(h / div);
        let p = write_scene(&one, &tag);
        let out = run(&p, &fl, &tag);
        let _ = std::fs::remove_dir_all(p.parent().unwrap());
        let sl = Sleeve::of(&out.run.scene, name);
        let m = sl.m();
        let phi: Vec<Vec<f64>> = (0..m)
            .map(|j| sl.segment_col(&out, "twist_angle", j))
            .collect();
        let frames = phi[0].len();
        let mut psi = vec![vec![0.0; frames]];
        for (j, pj) in phi.iter().enumerate().take(m - 1) {
            let next: Vec<f64> = psi[j]
                .iter()
                .zip(pj)
                .map(|(a, b)| a + sl.phi0[j] - b)
                .collect();
            psi.push(next);
        }
        let mut works = Vec::new();
        for (k, turn) in psi.iter().enumerate().skip(1) {
            let z = sl.runner_col(&out, "runner_z", k);
            let n = sl.runner_col(&out, "runner_normal", k);
            let (mut wz, mut wpsi) = (0.0, 0.0);
            for i in 1..frames {
                let nm = 0.5 * (n[i] + n[i - 1]);
                wz += sl.mu * nm * (z[i] - z[i - 1]).abs();
                wpsi += sl.mu * nm * sl.r * (turn[i] - turn[i - 1]).abs();
            }
            works.push((wz, wpsi));
        }
        let node = *ecol(&out.run, "node").last().unwrap();
        let sum: f64 = works.iter().map(|(a, b)| a + b).sum();
        for (k, (wz, wpsi)) in works.iter().enumerate() {
            println!(
                "{name}: runner {}: mu N |dz| {wz:.10e} J, mu r N |dpsi| {wpsi:.10e} J, its share \
                 of node {:.6}",
                k + 1,
                (wz + wpsi) / node
            );
        }
        let over = (node - sum) / node;
        println!(
            "{name} at h/{div}: node booked {node:.10e} J, the runners' mu N |v_slip| summed \
             {sum:.10e} J, the booking over it by {over:.3e} of node; steps {}, halved {}, Newton {}",
            out.run.steps, out.run.halvings, out.run.newton
        );
        assert!(node > 0.0, "{name}: a runner slips");
        assert!(
            over.abs() <= RUNNER_BOOKING_SHARE,
            "{name}: the runners' booking {node} J against their friction's work {sum} J"
        );
    }
}

/// Rung K.1: each sleeve case's derivation runs on its scene and on the
/// scene moved (the convergence and static tiers' third motion), and the
/// two agree to [`MOVED_DERIVATION`], at every step its tier takes, before
/// any run.  1.9.0's reader refuses the three scenes (a runner, `bears_on`:
/// the model's fields to come), so the harness reaches their derivations
/// only after a run; this is where they, their asserts (the lay's classes,
/// the onset's frames, the slip, the stop before the hold's window) and
/// their numbers are held, and printed for the record.
#[test]
fn every_sleeve_case_derives_on_its_scene_and_moved() {
    let m = motions()[2];
    let sleeves: Vec<&&dyn Case> = CASES
        .iter()
        .filter(|c| c.name().starts_with("sleeve_"))
        .collect();
    assert_eq!(sleeves.len(), 3, "the runner's three cases");
    for c in sleeves {
        let scene = read_json(&folder(c.name()).join("scene.json"));
        let h = step_of(&scene);
        let steps: &[f64] = if c.tiers().contains(&Tier::Convergence) {
            &[1.0, 2.0, 4.0]
        } else {
            &[1.0]
        };
        for div in steps {
            let hh = h / div;
            let (ex, exm) = (c.derive(&scene, hh), c.derive(&moved(&scene, &m), hh));
            assert_eq!(
                ex.len(),
                exm.len(),
                "{}: the same quantities moved",
                c.name()
            );
            for (e, em) in ex.iter().zip(&exm) {
                println!(
                    "{} at h/{div}: {} = {:.10e} +- {:.3e} (moved: {:.10e})",
                    c.name(),
                    e.quantity,
                    e.value,
                    e.tol,
                    em.value
                );
                assert!(
                    (em.value - e.value).abs() <= MOVED_DERIVATION * e.value.abs().max(e.tol),
                    "{}: {} moved derives {} against {}",
                    c.name(),
                    e.quantity,
                    em.value,
                    e.value
                );
            }
        }
    }
}

// -- the maker's mechanisms that run today (rung Q.1, 1.11.0) ---------------------------------------

/// The roots of the polynomial `c[0] z^n + c[1] z^(n-1) + ... + c[n]` (rung
/// Q.1: the winch's modes), by the Durand-Kerner iteration from the points
/// of a spiral inside Cauchy's bound `1 + max |c[i] / c[0]|`; each root's
/// residual is asserted at the rounding of the polynomial's largest term.
#[expect(
    clippy::many_single_char_names,
    reason = "the derivation's quantities, named as in the doc"
)]
fn poly_roots(c: &[f64]) -> Vec<Cx> {
    let n = c.len() - 1;
    assert!(n >= 1 && c[0] != 0.0, "a polynomial of degree one or more");
    let a: Vec<f64> = c.iter().map(|x| x / c[0]).collect();
    let bound = 1.0 + a[1..].iter().fold(0.0_f64, |m, x| m.max(x.abs()));
    let p = |z: Cx| {
        a.iter()
            .fold(Cx::re(0.0), |acc, &k| acc.mul(z).add(Cx::re(k)))
    };
    let mut z: Vec<Cx> = Vec::with_capacity(n);
    let mut w = Cx::re(bound);
    for _ in 0..n {
        w = w.mul(Cx(0.4, 0.9));
        z.push(w);
    }
    for _ in 0..2000 {
        for i in 0..n {
            let mut den = Cx::re(1.0);
            for j in 0..n {
                if j != i {
                    den = den.mul(z[i].sub(z[j]));
                }
            }
            z[i] = z[i].sub(p(z[i]).div(den));
        }
    }
    for r in &z {
        // the largest term of the polynomial at the root, |a_k| |z|^(n-k)
        let scale = (0..=n).fold(0.0_f64, |m, k| {
            m.max(a[k].abs() * r.abs().powi(i32::try_from(n - k).unwrap()))
        });
        assert!(
            p(*r).abs() <= 1e3 * f64::EPSILON * scale,
            "a root of {c:?}: residual {} at {r:?}",
            p(*r).abs()
        );
    }
    z
}

/// What a linear transient leaves after `steps` steps of backward Euler
/// (rung Q.1), from an unbalanced `f0` at rest: a system whose modes are the
/// distinct `roots` `l_i`, released from x(0) = x0 with every rate zero,
/// moves as x0 times the sum of `c_i` e^(`l_i` t), `c_i` the product over j
/// other than i of `l_j` / (`l_j` - `l_i`) (the Lagrange basis at zero);
/// backward Euler maps each mode to (1 - h `l_i`)^-1 a step.  So after n
/// steps |x| <= x0 (the sum of |`c_i`|) (the largest |1 - h `l_i`|^-n): for
/// two roots the sum is (|`l_1`| + |`l_2`|) / |`l_1` - `l_2`|,
/// `settled_left`'s w0 / `w_d` for a ringing, which this extends to the
/// overdamped and the three-mode cases.
fn modal_left(roots: &[Cx], f0: f64, h: f64, steps: f64) -> f64 {
    let mut sum = 0.0;
    for (i, li) in roots.iter().enumerate() {
        let mut c = 1.0;
        for (j, lj) in roots.iter().enumerate() {
            if j != i {
                let gap = lj.sub(*li).abs();
                assert!(
                    gap > 1e-9 * lj.abs().max(li.abs()),
                    "the modes are distinct"
                );
                c *= lj.abs() / gap;
            }
        }
        sum += c;
    }
    let rho = roots
        .iter()
        .map(|l| 1.0 / Cx::re(1.0).sub(Cx(h * l.0, h * l.1)).abs())
        .fold(0.0_f64, f64::max);
    f0 * sum * rho.powf(steps)
}

/// v turned by `th` about the unit axis n (Rodrigues).
fn turn_about(n: [f64; 3], th: f64, v: [f64; 3]) -> [f64; 3] {
    add(
        add(scale(th.cos(), v), scale(th.sin(), cross(n, v))),
        scale(dot(n, v) * (1.0 - th.cos()), n),
    )
}

/// A body's index in the scene's `bodies` (trajectory.npz's order).
fn body_index(scene: &Json, name: &str) -> usize {
    arr(path(scene, &["bodies"]))
        .iter()
        .position(|b| st(b, "name") == name)
        .unwrap_or_else(|| panic!("no body {name}"))
}

/// A stop between a fixed body's face (a) and a slide's (b), as
/// [`SpringStop`] reads it: the slide's travel to the stop, `-gap0 /
/// rate`, gap0 = `n_a` . (`x_b` - `x_a`) at the lay and rate = `n_a` .
/// axis, the gap open and closing as the slide moves forward.
fn travel_to_stop(scene: &Json, slide: &str) -> f64 {
    let stops = arr(path(scene, &["scenario", "stops"]));
    assert_eq!(stops.len(), 1, "one stop");
    let stop = &stops[0];
    assert_eq!(st(stop, "body_b"), slide, "face b is on the slide");
    assert!(
        body(scene, st(stop, "body_a"))
            .get("kind")
            .and_then(Json::as_str)
            .is_none_or(|k| k == "fixed"),
        "face a's body is fixed"
    );
    let face = |b: &str, f: &str| {
        let g = arr(path(body(scene, b), &["guides"]))
            .iter()
            .find(|g| st(g, "name") == f)
            .unwrap_or_else(|| panic!("{b}'s face {f}"));
        (
            body_point(scene, b, v3(path(g, &["point"]))),
            qrot(body_turn(body(scene, b)), v3(path(g, &["normal"]))),
        )
    };
    let (xa, na) = face(st(stop, "body_a"), st(stop, "face_a"));
    let (xb, _) = face(slide, st(stop, "face_b"));
    let na = scale(1.0 / norm(na), na);
    let gap0 = dot(na, sub(xb, xa));
    let rate = dot(na, axis_of(scene, slide));
    assert!(
        gap0 > 0.0 && rate < 0.0,
        "the gap is open and closes as {slide} moves forward"
    );
    -gap0 / rate
}

/// A quantity's error at h and h / 2 as the derivation's model of backward
/// Euler gives them, held first order (ratio within `ORDER_BAND` / 2 of 2,
/// as [`SpringSlip`] holds its recurrence's), and the tolerance at h, twice
/// the error there.
fn method_tol(what: &str, e1: f64, e2: f64) -> f64 {
    assert!(
        (e1 / e2 - 2.0).abs() <= ORDER_BAND / 2.0,
        "{what}: the method's error is first order at the step: ratio {}",
        e1 / e2
    );
    2.0 * e1.abs()
}

/// Q.0's row 1 (rung Q.1), "a drawer that pops open on a spring, slides with
/// friction and stops at its end": a drawer m on a level slide (its normal
/// load m g, gravity across the axis), with Coulomb friction mu
/// (`tendons.joints[]`), pushed by an undamped spring from the cabinet laid
/// compressed (its pull along the slide at the lay, P0 = k s x0 in
/// [`on_slide`]'s terms, over the friction's limit n = mu m g), released at
/// rest at the closed end, and caught by an open-end stop at travel d (two
/// `face` guides, [`travel_to_stop`]).  While it slides forward the
/// friction is the constant n against it, so the travel s obeys m s'' =
/// P0 - k s - n: a harmonic swing at w = sqrt(k / m) about A = (P0 - n) /
/// k, s = A (1 - cos w t), and it reaches the stop (d < 2 A, asserted) at
/// `t_d` = acos(1 - d / A) / w with the speed `v_d` = A w sin(w `t_d`).  The case
/// reads that arrival, its time and its speed, where the stop closes: not
/// the force the stop holds afterwards, which `spring_stop` already reads.
///
/// Backward Euler's map of the swing is exact for y = (s - A) + i v / w:
/// y becomes y / (1 + i w h) a step, from -A (rest, the friction's sign
/// fixed while v > 0).  The derivation runs that map at h and at h / 2,
/// writes its frames at the scene's `output_rate` and reads them with the
/// run's reader ([`DrawerSlide::arrival`]), so the read's own error is
/// inside the method's; the tolerance is twice the error at h, held first
/// order ([`method_tol`]).  The catch's energy, m `v_d`^2 / 2, is the energy
/// walk's: the run is named in [`CATCHES`].
struct DrawerSlide;

impl DrawerSlide {
    /// (d, A, w): the travel to the stop, the swing's centre, its rate.
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn setting(scene: &Json) -> (f64, f64, f64) {
        let sp = spring0(scene);
        let (.., s) = on_slide(scene, &sp, "Drawer");
        assert!(sp.c == 0.0, "the case's spring is undamped");
        let a = axis_of(scene, "Drawer");
        let g = gravity(scene);
        assert!(dot(g, a).abs() <= 1e-12 * norm(g), "the slide is level");
        let joints = arr(path(scene, &["tendons", "joints"]));
        assert_eq!(joints.len(), 1, "one joint, the drawer's");
        let m = mass(scene, "Drawer");
        let n = num(path(&joints[0], &["mu"])) * m * norm(g);
        let p0 = sp.k * s * (sp.lay() - sp.l0);
        assert!(
            p0 > n,
            "the spring's push {p0} N overcomes the friction's {n} N"
        );
        let amp = (p0 - n) / sp.k;
        let d = travel_to_stop(scene, "Drawer");
        assert!(d < 2.0 * amp, "the drawer reaches the stop before it turns");
        (d, amp, (sp.k / m).sqrt())
    }

    /// The arrival read off frames (t, s, v): the last frame before `caught`
    /// (the first with the stop closed), frame k, its acceleration from the
    /// rate's change over the frame before, a = (`v_k` - `v_(k-1)`) / dt, and
    /// `s_k` + `v_k` tau + a tau^2 / 2 = d solved for tau: (`t_k` + tau, `v_k` + a
    /// tau).  Its own error is of the jerk's order dt^3, the same in the
    /// derivation's frames as in the run's.
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn arrival(t: &[f64], s: &[f64], v: &[f64], caught: usize, d: f64) -> (f64, f64) {
        assert!(caught >= 2, "frames before the catch");
        let k = caught - 1;
        assert!(s[k] < d, "the frame before the catch is short of the stop");
        let a = (v[k] - v[k - 1]) / (t[k] - t[k - 1]);
        let c = s[k] - d;
        let tau = -2.0 * c / (v[k] + (v[k] * v[k] - 2.0 * a * c).sqrt());
        (t[k] + tau, v[k] + a * tau)
    }

    /// Backward Euler's frames of the swing at the step h, every dt, to the
    /// first frame past the stop, read by [`DrawerSlide::arrival`].
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the frames' spacing in steps, a small positive integer asserted"
    )]
    fn method(d: f64, amp: f64, w: f64, h: f64, dt: f64) -> (f64, f64) {
        let every = (dt / h).round();
        assert!(
            every >= 1.0 && (every * h - dt).abs() <= 1e-9 * dt,
            "the frames fall on steps"
        );
        let every = every as usize;
        let z = Cx(1.0, w * h);
        let mut y = Cx::re(-amp);
        let (mut t, mut s, mut v) = (vec![0.0], vec![0.0], vec![0.0]);
        let mut n = 0_usize;
        while *s.last().unwrap() < d {
            y = y.div(z);
            n += 1;
            if n.is_multiple_of(every) {
                t.push(n as f64 * h);
                s.push(y.0 + amp);
                v.push(w * y.1);
            }
            assert!(n < 100_000_000, "the drawer reaches the stop");
        }
        Self::arrival(&t, &s, &v, s.len() - 1, d)
    }
}

impl Case for DrawerSlide {
    fn name(&self) -> &'static str {
        "drawer_slide"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Convergence]
    }
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let (d, amp, w) = Self::setting(scene);
        let t_d = (1.0 - d / amp).acos() / w;
        let v_d = amp * w * (w * t_d).sin();
        let dt = 1.0 / num(path(scene, &["scenario", "output_rate"]));
        let (t1, v1) = Self::method(d, amp, w, h, dt);
        let (t2, v2) = Self::method(d, amp, w, h / 2.0, dt);
        vec![
            Expected {
                quantity: "time it reaches the stop t_d (s)",
                value: t_d,
                tol: method_tol("t_d", t1 - t_d, t2 - t_d),
            },
            Expected {
                quantity: "speed it reaches the stop at v_d (m/s)",
                value: v_d,
                tol: method_tol("v_d", v1 - v_d, v2 - v_d),
            },
        ]
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let (d, ..) = Self::setting(&out.run.scene);
        let force = out.run.a("stop_force").col(0);
        let caught = force
            .iter()
            .position(|&x| x > 0.0)
            .expect("the drawer reaches its stop");
        let (t, v) = Self::arrival(
            &out.run.t,
            &out.run.dof("q", "Drawer"),
            &out.run.dof("v", "Drawer"),
            caught,
            d,
        );
        vec![t, v]
    }
}

/// Q.0's row 36 (rung Q.1), "a pendulum slowed by its hinge's friction": a
/// body m on a hinge on the world, its centre of mass c from the axis
/// (gravity across the axis), with a constant friction torque `M_f` (the
/// hinge's `drag`, `tendons.joints[]`), released at rest at th0 from the
/// bottom (the angle between its centre's offset and gravity: level, pi /
/// 2, in the scene).  At each turning point the kinetic energy is zero, so
/// a half swing from `th_n` on one side to `th_(n+1)` on the other loses to the
/// drag exactly its work over the arc: m g c (cos `th_(n+1)` - cos `th_n`) =
/// `M_f` (`th_n` + `th_(n+1)`), whose one root in (0, `th_n`) is bisected (the
/// left side's excess over the right is increasing there).  The case holds
/// the first three turns, read as the swing's extremes.  The small-angle
/// check: the same recurrence from a small amplitude, 8 `M_f` / (m g c), loses
/// 4 `M_f` / (m g c) over its first two half swings, a period, to within
/// a share of the amplitude squared (cos's quartic term, asserted under
/// th^2 / 4); at the scene's release the loss a period is larger (the
/// swing is not small), so the exact roots are what is held.
///
/// Backward Euler's map of the swing: I (`w_1` - `w_0`) = -h (m g c sin(`phi_0` +
/// h `w_1`) + `M_f` sign(`w_1`)), phi the angle from the bottom, I the
/// hinge's inertia about its axis ([`hinge_inertia`]), solved by Newton at
/// each step (the drag's sign the motion's, or none if neither sign is
/// consistent: the hinge sticks).  The derivation runs it at h and h / 2,
/// writes its frames at the scene's `output_rate` and reads them with the
/// run's reader ([`PendulumDrag::turns`]); the tolerance is twice the
/// error at h, held first order ([`method_tol`]).  Its error is the
/// method's damping, of order th h w a half swing, w = sqrt(m g c / I):
/// Q.0's probe measured 0.0087 rad at h = 5e-4 on the first turn.
struct PendulumDrag;

impl PendulumDrag {
    /// (m g c, `M_f`, I, th0).
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn setting(scene: &Json) -> (f64, f64, f64, f64) {
        let b = body(scene, "Bob");
        assert!(b.get("parent").is_none(), "a hinge on the world");
        let n = axis_of(scene, "Bob");
        let o = b.get("position").map_or([0.0; 3], v3);
        let com = add(o, qrot(body_turn(b), b.get("com").map_or([0.0; 3], v3)));
        let r = sub(com, o);
        let r = sub(r, scale(dot(r, n), n));
        let g = gravity(scene);
        assert!(
            dot(g, n).abs() <= 1e-12 * norm(g),
            "gravity across the axis"
        );
        let joints = arr(path(scene, &["tendons", "joints"]));
        assert_eq!(joints.len(), 1, "one joint, the hinge's");
        assert!(joints[0].get("mu").is_none(), "the drag alone");
        let m_f = num(path(&joints[0], &["drag"]));
        let th0 = (dot(r, g) / (norm(r) * norm(g))).clamp(-1.0, 1.0).acos();
        (
            mass(scene, "Bob") * norm(g) * norm(r),
            m_f,
            hinge_inertia(scene, "Bob"),
            th0,
        )
    }

    /// The turns from th0: `count` roots of the half swing's energy balance.
    fn exact(mgc: f64, m_f: f64, th0: f64, count: usize) -> Vec<f64> {
        let mut th = vec![th0];
        for _ in 0..count {
            let a = *th.last().unwrap();
            assert!(
                mgc * (1.0 - a.cos()) > m_f * a,
                "the swing from {a} rad passes the bottom"
            );
            th.push(bisect(
                |x| m_f * (a + x) - mgc * (x.cos() - a.cos()),
                0.0,
                a,
            ));
        }
        th.remove(0);
        th
    }

    /// The turning points of a swing read off its frames: at each frame that
    /// is an extreme of its neighbours, the vertex of the parabola through
    /// the three, `phi_1` - (`phi_2` - `phi_0`)^2 / (8 (`phi_2` - 2 `phi_1` + `phi_0`)),
    /// its size.
    fn turns(phi: &[f64]) -> Vec<f64> {
        phi.windows(3)
            .filter(|w| (w[1] - w[0]) * (w[2] - w[1]) < 0.0)
            .map(|w| (w[1] - (w[2] - w[0]).powi(2) / (8.0 * (w[2] - 2.0 * w[1] + w[0]))).abs())
            .collect()
    }

    /// Backward Euler's swing at the step h over `duration`, its frames every
    /// dt from phi = th0 at rest, read by [`PendulumDrag::turns`].
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "steps and the frames' spacing in steps, positive integers asserted"
    )]
    fn method(
        (mgc, m_f, inertia, th0): (f64, f64, f64, f64),
        h: f64,
        dt: f64,
        duration: f64,
    ) -> Vec<f64> {
        let every = (dt / h).round();
        assert!(
            every >= 1.0 && (every * h - dt).abs() <= 1e-9 * dt,
            "the frames fall on steps"
        );
        let (every, steps) = (every as usize, (duration / h).round() as usize);
        let (mut phi, mut w) = (th0, 0.0_f64);
        let mut frames = vec![phi];
        let solve = |phi: f64, w0: f64, s: f64| {
            let mut w1 = w0;
            for _ in 0..100 {
                let f = inertia * (w1 - w0) + h * (mgc * (phi + h * w1).sin() + m_f * s);
                let df = inertia + h * h * mgc * (phi + h * w1).cos();
                let dw = f / df;
                w1 -= dw;
                if dw.abs() <= 4.0 * f64::EPSILON * w1.abs().max(1e-300) {
                    break;
                }
            }
            w1
        };
        for n in 1..=steps {
            let s = if w == 0.0 {
                -phi.sin().signum()
            } else {
                w.signum()
            };
            // the drag against the motion: a rate against the sign taken is solved the other way,
            // and against both the hinge sticks
            let mut w1 = solve(phi, w, s);
            if w1 * s < 0.0 {
                w1 = solve(phi, w, -s);
                if w1 * s > 0.0 {
                    w1 = 0.0;
                }
            }
            w = w1;
            phi += h * w;
            if n.is_multiple_of(every) {
                frames.push(phi);
            }
        }
        Self::turns(&frames)
    }
}

impl Case for PendulumDrag {
    fn name(&self) -> &'static str {
        "pendulum_drag"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Convergence]
    }
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let set = Self::setting(scene);
        let (mgc, m_f, _, th0) = set;
        // the small-angle check: from 8 M_f / (m g c), two half swings lose 4 M_f / (m g c)
        let small = 8.0 * m_f / mgc;
        let two = Self::exact(mgc, m_f, small, 2);
        let per_period = 4.0 * m_f / mgc;
        assert!(
            ((small - two[1]) / per_period - 1.0).abs() <= small * small / 4.0,
            "the recurrence's small-angle loss a period, {} rad, is 4 M_f / (m g c) = {per_period} rad",
            small - two[1]
        );
        let exact = Self::exact(mgc, m_f, th0, 3);
        let dt = 1.0 / num(path(scene, &["scenario", "output_rate"]));
        let duration = num(path(scene, &["scenario", "duration"]));
        let (b1, b2) = (
            Self::method(set, h, dt, duration),
            Self::method(set, h / 2.0, dt, duration),
        );
        assert!(b1.len() >= 3 && b2.len() >= 3, "the run holds three turns");
        let names = [
            "first turn th_1 from the bottom (rad)",
            "second turn th_2 (rad)",
            "third turn th_3 (rad)",
        ];
        (0..3)
            .map(|i| Expected {
                quantity: names[i],
                value: exact[i],
                tol: method_tol(names[i], b1[i] - exact[i], b2[i] - exact[i]),
            })
            .collect()
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let (.., th0) = Self::setting(&out.run.scene);
        let q = out.run.dof("q", "Bob");
        // the hinge's angle from the release, turning toward the bottom first: phi = th0 - s q
        let s = q[1].signum();
        let phi: Vec<f64> = q.iter().map(|x| th0 - s * x).collect();
        Self::turns(&phi)[..3].to_vec()
    }
}

/// Q.0's row 41 (rung Q.1), "a gimbal": an outer body driven about one
/// axis by an angle table a(t), and an inner body on it (`parent`), driven
/// about a second axis, across the first, by its own table b(t).  The
/// inner body's turn since the scene's pose is the composition q(`n_o`, a)
/// q(`n_i`, b), the outer turn applied after the inner (`n_o` and `n_i` the
/// axes in the world at the scene's pose; with `n_o` = z and `n_i` = x,
/// `q_z(a) q_x(b)`): trajectory.npz's `Q` of the inner body at t, times its
/// `Q` at zero's inverse, is that quaternion.  It is read in the scene's own
/// frame, its vector part's components along `n_o`, `n_i` and `n_o` x `n_i`, and
/// its w (the sign with w >= 0), so the moved run's (whose turn is the
/// motion's conjugate) reads the same.  Read at each row of either table
/// past zero and half way between: a frame-composition fault (the turns
/// taken in the other order, or the inner axis left in the world) moves
/// every one.
///
/// Every coordinate is given, so the pose at a frame is the tables' at that
/// time whatever the step: the case is step-free ([`Case::step_free`]),
/// each component held within the rounding of the composition,
/// [`QUAT_ROUND`], plus each table's angle at t to `FLOOR_ULPS` epsilons of
/// |angle| + |rate| t (the time a sum of steps, the angle an interpolation),
/// halved in the quaternion.  Its energy walk names the tables' corners
/// ([`CORNERS`]).
struct GimbalAngles;

impl GimbalAngles {
    /// (the outer axis, the inner axis, the tables, the times read).
    fn setting(scene: &Json) -> ([f64; 3], [f64; 3], Given, Given, Vec<f64>) {
        assert!(
            body(scene, "Outer").get("parent").is_none(),
            "Outer is on the world"
        );
        assert_eq!(
            st(body(scene, "Inner"), "parent"),
            "Outer",
            "Inner is on Outer"
        );
        let (no, ni) = (axis_of(scene, "Outer"), axis_of(scene, "Inner"));
        assert!(dot(no, ni).abs() <= 1e-12, "the axes are across each other");
        let table = |name: &str| {
            let d = arr(path(scene, &["drives"]))
                .iter()
                .find(|d| st(d, "body") == name)
                .unwrap_or_else(|| panic!("{name}'s drive"));
            gimbal_table(d, name)
        };
        let (a, b) = (table("Outer"), table("Inner"));
        let times = gimbal_times(scene, &a, &b);
        (no, ni, Given::Table(a), Given::Table(b), times)
    }
}

/// A gimbal's angle table (rung AC.1: split from [`GimbalAngles`]'s
/// setting, which the universal's [`Gimbal`] shares): the drive's rows, an
/// `angle` table that starts at the pose.
fn gimbal_table(d: &Json, name: &str) -> Vec<(f64, f64)> {
    assert_eq!(st(d, "type"), "angle", "{name} on an angle table");
    let rows: Vec<(f64, f64)> = arr(path(d, &["angle"]))
        .iter()
        .map(|r| {
            let r = common::nums(r);
            (r[0], r[1])
        })
        .collect();
    assert!(
        rows[0].0 == 0.0 && rows[0].1 == 0.0,
        "{name}'s table starts at the pose"
    );
    rows
}

/// The times a gimbal is read at (rung AC.1: split from
/// [`GimbalAngles`]'s setting): each row of either table past zero and half
/// way between, all within the run.
fn gimbal_times(scene: &Json, a: &[(f64, f64)], b: &[(f64, f64)]) -> Vec<f64> {
    let mut times: Vec<f64> = a
        .iter()
        .chain(b)
        .map(|r| r.0)
        .filter(|&t| t > 0.0)
        .collect();
    times.sort_by(f64::total_cmp);
    times.dedup();
    let mut with_mid = Vec::new();
    let mut before = 0.0;
    for &t in &times {
        with_mid.extend([0.5 * (before + t), t]);
        before = t;
    }
    let duration = num(path(scene, &["scenario", "duration"]));
    assert!(before <= duration, "the run reaches the tables' last rows");
    with_mid
}

/// A turn's components in the frame (`n_o`, `n_i`, `n_o` x `n_i`) and its w,
/// the sign taken with w >= 0.
fn gimbal_components(q: [f64; 4], no: [f64; 3], ni: [f64; 3]) -> [f64; 4] {
    let s = if q[3] < 0.0 { -1.0 } else { 1.0 };
    let v = [q[0], q[1], q[2]];
    [
        s * dot(v, no),
        s * dot(v, ni),
        s * dot(v, cross(no, ni)),
        s * q[3],
    ]
}

/// The unit quaternion of a turn by `th` about the unit axis n.
fn gimbal_about(n: [f64; 3], th: f64) -> [f64; 4] {
    let s = (th / 2.0).sin();
    [n[0] * s, n[1] * s, n[2] * s, (th / 2.0).cos()]
}

/// A gimbal's derivation (rung AC.1: split from [`GimbalAngles`]'s derive,
/// which the universal's [`Gimbal`] shares, its arithmetic as it was): at
/// each time the composed turn q(`n_o`, a(t)) q(`n_i`, b(t)) in the frame
/// (`n_o`, `n_i`, `n_o` x `n_i`), each component held within [`QUAT_ROUND`]
/// plus each table's angle at t to `FLOOR_ULPS` epsilons of |angle| + |rate|
/// t, halved in the quaternion; `whose` names the body turned.
fn gimbal_expected(
    whose: &str,
    (no, ni): ([f64; 3], [f64; 3]),
    (a, b): (&Given, &Given),
    times: &[f64],
) -> Vec<Expected> {
    let rate = |g: &Given, t: f64| {
        let Given::Table(rows) = g else {
            unreachable!("tables")
        };
        rows.windows(2)
            .filter(|w| t >= w[0].0)
            .map(|w| ((w[1].1 - w[0].1) / (w[1].0 - w[0].0)).abs())
            .fold(0.0_f64, f64::max)
    };
    let mut out = Vec::new();
    for &t in times {
        let want = qmul(gimbal_about(no, a.at(t)), gimbal_about(ni, b.at(t)));
        assert!(want[3].abs() >= 0.1, "the turn's sign is plain at {t} s");
        let c = gimbal_components(want, no, ni);
        let tol = QUAT_ROUND
            + [(a, a.at(t)), (b, b.at(t))]
                .iter()
                .map(|(g, x)| FLOOR_ULPS * f64::EPSILON * (x.abs() + rate(g, t) * t) / 2.0)
                .sum::<f64>();
        for (k, part) in GIMBAL_PARTS.iter().enumerate() {
            out.push(Expected {
                quantity: label(format!("{whose} turn at {t} s, {part}")),
                value: c[k],
                tol,
            });
        }
    }
    out
}

/// A gimbal's reader (rung AC.1: split from [`GimbalAngles`]'s read): the
/// body `whose` turn since frame 0 at each time, in the axes' frame.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a frame's index, a small positive integer asserted"
)]
fn gimbal_read(out: &Out, whose: &str, (no, ni): ([f64; 3], [f64; 3]), times: &[f64]) -> Vec<f64> {
    let sc = &out.run.scene;
    let i_body = body_index(sc, whose);
    let rate = out.run.rate();
    let q0 = tv::<4>(&out.traj, "Q", 0, i_body);
    let mut got = Vec::new();
    for &t in times {
        let i = (t * rate).round();
        assert!((i / rate - t).abs() <= 1e-9, "a frame at {t} s");
        let q = tv::<4>(&out.traj, "Q", i as usize, i_body);
        got.extend(gimbal_components(qmul(q, qinv(q0)), no, ni));
    }
    got
}

/// The quantities' names for the gimbal: each time and component.
const GIMBAL_PARTS: [&str; 4] = [
    "along the outer axis",
    "along the inner axis",
    "across both",
    "w",
];

impl Case for GimbalAngles {
    fn name(&self) -> &'static str {
        "gimbal_angles"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Convergence]
    }
    fn step_free(&self) -> bool {
        true
    }
    fn derive(&self, scene: &Json, _h: f64) -> Vec<Expected> {
        let (no, ni, a, b, times) = Self::setting(scene);
        gimbal_expected("inner", (no, ni), (&a, &b), &times)
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let (no, ni, _, _, times) = Self::setting(&out.run.scene);
        gimbal_read(out, "Inner", (no, ni), &times)
    }
}

// rung AC.1 (1.19.0): the gimbal on one joint, goal-v1.19.0's item 3's second case, on RED.  The
// proposal (goal-v1.19.0's item 2; AC.0-derive's sections 4 and 9, stop flag S4):
//
//   bodies[] = {"name": "Platform", "kind": "universal", "point": c, "axis_a": a, "axis_b": b, ...}
//   drives[] = {"body": "Platform", "type": "angle", "on": "a" | "b", "angle": [[t, th], ...]}
//
// - a `universal` body turns about `point` (in the world at the scene's pose, moving with its
//   `parent`'s) by two angles: alpha about `axis_a` (on the parent) and beta about `axis_b`
//   (carried by alpha), `R_own = rot(a, alpha) rot(b, beta)`, the axes across each other;
// - an `angle` drive's `on` names the coordinate it gives, `a` or `b` (AC.0's stop flag S4).
//
// Until rung AC.2 the reader refused the body's first field it did not know, before its kind
// (`bodies[2](Platform).point: expected one of body's fields: ...; found "point": [0, 0, 0], a
// field the format's body does not have`, exit 65), so its `RED` row named `point`.  Since rung
// AC.2 (1.19.0) the reader reads the universal, its `point`, `axis_a` and `axis_b` and the
// drives' `on`, and `Model::new` refuses its kind: `bodies[2](Platform).kind: expected a joint the
// tendon mode steps (slide, hinge, driven, screw or fixed): it reads a universal body, of 2
// coordinates (a, b), but has no step for them yet; found "universal"` (exit 65), so its row
// named `universal`.  Rung AC.4 (1.19.0) steps the universal, and the case left `RED`.

/// Goal-v1.19.0's item 3 (rung AC.1), "the gimbal's inner body under two
/// angle tables" on one `universal` joint: `Platform` turns about its
/// `point` by alpha(t) about `axis_a` (`n_o`) and beta(t) about `axis_b`
/// (`n_i`, carried by alpha), each given by an `angle` table naming its
/// coordinate with `on`.  Its turn since the scene's pose is AC.0's section
/// 8.2's composition q(`n_o`, alpha) q(`n_i`, beta), the outer applied after
/// the inner: the universal's own map `R_own = rot(a, alpha) rot(b, beta)`
/// (AC.0's section 4), so the answer is [`GimbalAngles`]' on two hinges in
/// series, derived by the same [`gimbal_expected`] and read by the same
/// [`gimbal_read`] at each table row past zero and half way between.
///
/// From the scene's own numbers (`n_o` = z, `n_i` = x, alpha's table
/// [[0, 0], [1, 1], [2, 2.5]], beta's [[0, 0], [1, 0.5], [2, -0.7]]), the
/// derivation gives AC.0's table, in the frame (`n_o`, `n_i`, `n_o` x
/// `n_i`), w >= 0 (the guard
/// `the_multi_axis_cases_derive_ac0_s_numbers` holds the derive to it):
///
/// | t (s) | alpha | beta | along `n_o` | along `n_i` | across | w |
/// |---|---|---|---|---|---|---|
/// | 0.5 | 0.5 | 0.25 | 0.245473631236 | 0.120798897850 | 0.030845022659 | 0.961352644571 |
/// | 1.0 | 1.0 | 0.5 | 0.464521359639 | 0.217117400384 | 0.118611776418 | 0.850300645292 |
/// | 1.5 | 1.75 | -0.1 | 0.766584272723 | -0.032036490476 | -0.038361186621 | 0.640195779003 |
/// | 2.0 | 2.5 | -0.7 | 0.891450256334 | -0.108123346707 | -0.325404745286 | 0.296205222985 |
///
/// Static (the owner's plan, "Static at poses"): every coordinate is given,
/// so the pose at a frame is the tables' whatever the step and a ratio of
/// errors has nothing to hold; each component is held to [`QUAT_ROUND`]
/// plus the tables' rounding ([`gimbal_expected`]), at the scene's step and
/// moved.  Red until a joint of more than one axis ran (`RED`; rung AC.4 took it off).
struct Gimbal;

impl Gimbal {
    /// (`axis_a`, `axis_b`, alpha's table, beta's, the times read).
    fn setting(scene: &Json) -> ([f64; 3], [f64; 3], Given, Given, Vec<f64>) {
        let p = body(scene, "Platform");
        assert_eq!(st(p, "kind"), "universal", "a universal joint");
        assert!(p.get("parent").is_none(), "Platform is on the world");
        let unit = |k: &str| {
            let a = v3(path(p, &[k]));
            scale(1.0 / norm(a), a)
        };
        let (no, ni) = (unit("axis_a"), unit("axis_b"));
        assert!(dot(no, ni).abs() <= 1e-12, "the axes are across each other");
        let table = |on: &str| {
            let d = arr(path(scene, &["drives"]))
                .iter()
                .find(|d| st(d, "body") == "Platform" && st(d, "on") == on)
                .unwrap_or_else(|| panic!("Platform's drive on {on}"));
            gimbal_table(d, on)
        };
        let (a, b) = (table("a"), table("b"));
        let times = gimbal_times(scene, &a, &b);
        (no, ni, Given::Table(a), Given::Table(b), times)
    }
}

impl Case for Gimbal {
    fn name(&self) -> &'static str {
        "gimbal"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Static]
    }
    fn derive(&self, scene: &Json, _h: f64) -> Vec<Expected> {
        let (no, ni, a, b, times) = Self::setting(scene);
        gimbal_expected("platform", (no, ni), (&a, &b), &times)
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let (no, ni, _, _, times) = Self::setting(&out.run.scene);
        gimbal_read(out, "Platform", (no, ni), &times)
    }
}

/// Q.0's row 3 (rung Q.1), "a lid on a hinge, held open by a counterweight
/// on a cord through an eye": a lid m on a hinge on the world, its centre
/// of mass at `r_c` from the axis, and a cord from the lid's point `r_p`
/// through a frictionless eye (a `via`) at V on the frame, over a second to
/// a counterweight W hanging on a slide along gravity.  With the lid at th
/// (its points turned by th about the hinge's axis n), the cord from the
/// lid to the eye is l(th) = |o + R(th) `r_p` - V| long, and the rest of the
/// cord is the weight's drop, so the potential is U(th) = W |g| l(th) - m g
/// . R(th) `r_c`, its derivative U' = W |g| (P - V) . (n x R `r_p`) / l - m g
/// . (n x R `r_c`) and U'' its derivative again, in closed form.  The lid
/// is released closed (th = 0).  The eye stands in front of and above the
/// hinge, outside the circle the lid's point sweeps (Q.0, section 2.3), so
/// U' < 0 at 0, > 0 at phi (the turn that points `r_p` at V), with one sign
/// change between (asserted on 10^4 points) at th*, where U'' > 0: a
/// minimum, the rest angle without friction.  Past phi U' turns back to
/// zero at a maximum `th_max`, which the release cannot reach: U(`th_max`) >
/// U(0) is asserted (Q.0's verifier's note 4).
///
/// The hinge's `drag` `M_f` is a constant friction torque, so the lid stops
/// at its first rest where |U'| <= `M_f`, anywhere in the band from the root
/// of U' = -`M_f` to that of U' = `M_f` (both on [0, phi]); the case holds
/// the last frame's angle in the band (its centre, the band's half width
/// plus the solve's `newton_tol` / U''(th*)), that the lid has not moved
/// over the run's second half (a creep of at most `newton_tol` h / I a step
/// held to T `newton_tol` h / (2 I) over it), and the cord's tension at the
/// end, W |g|: the weight still on its slide.  The weight rings on the cord
/// after the lid sticks; from the second half's start it is settled under
/// backward Euler's decay ([`modal_left`]: W lambda^2 + c lambda + k = 0, k
/// = `EA` / L the cord's stiffness at its longest over the band, c its
/// damper's, from the largest ringing force the energy above the rest can
/// give, sqrt(2 k (U(0) - U(th*))), with the damper's share 1 + c |lambda| /
/// k), asserted under a tenth of `newton_tol`.
struct CounterweightLid;

/// The lid's geometry (rung Q.1): what [`CounterweightLid`]'s potential
/// reads from the scene.
struct Lid {
    n: [f64; 3],
    r_c: [f64; 3],
    r_p: [f64; 3],
    /// the lid's point's offset from the eye at the pose, o - V.
    o_v: [f64; 3],
    m: f64,
    w: f64,
    g: [f64; 3],
    m_f: f64,
    inertia: f64,
}

impl Lid {
    fn of(scene: &Json) -> Lid {
        let b = body(scene, "Lid");
        assert!(b.get("parent").is_none(), "a hinge on the world");
        assert!(scene.get("friction").is_none(), "the eyes have no friction");
        let n = axis_of(scene, "Lid");
        let o = b.get("position").map_or([0.0; 3], v3);
        let com = add(o, qrot(body_turn(b), b.get("com").map_or([0.0; 3], v3)));
        let cab = cable0(scene);
        let nodes = arr(path(cab, &["nodes"]));
        assert!(nodes.len() >= 3, "lid, eyes, weight");
        assert_eq!(st(&nodes[0], "body"), "Lid", "the cord starts on the lid");
        let last = &nodes[nodes.len() - 1];
        assert_eq!(st(last, "body"), "Weight", "the cord ends on the weight");
        for nd in &nodes[1..nodes.len() - 1] {
            assert_eq!(st(nd, "type"), "via", "an eye");
            assert!(nd.get("material").is_none(), "an eye without friction");
            assert!(
                body(scene, st(nd, "body"))
                    .get("kind")
                    .and_then(Json::as_str)
                    == Some("fixed"),
                "an eye on a fixed body"
            );
        }
        let g = gravity(scene);
        let aw = axis_of(scene, "Weight");
        assert!(
            (dot(aw, g) / norm(g) - 1.0).abs() <= 1e-12,
            "the weight's slide is along gravity"
        );
        let drop = sub(
            node_world(scene, last),
            node_world(scene, &nodes[nodes.len() - 2]),
        );
        assert!(
            norm(cross(drop, aw)) <= 1e-12 * norm(drop),
            "the weight hangs from the last eye along its slide"
        );
        let joints = arr(path(scene, &["tendons", "joints"]));
        assert_eq!(joints.len(), 1, "one joint, the lid's");
        assert!(joints[0].get("mu").is_none(), "the drag alone");
        let ev = node_world(scene, &nodes[1]);
        Lid {
            n,
            r_c: sub(com, o),
            r_p: sub(node_world(scene, &nodes[0]), o),
            o_v: sub(o, ev),
            m: mass(scene, "Lid"),
            w: mass(scene, "Weight"),
            g,
            m_f: num(path(&joints[0], &["drag"])),
            inertia: hinge_inertia(scene, "Lid"),
        }
    }

    /// The lid's point from the eye at th, and its rate and acceleration of turn.
    fn point(&self, th: f64) -> ([f64; 3], [f64; 3], [f64; 3]) {
        let p = turn_about(self.n, th, self.r_p);
        let dp = cross(self.n, p);
        (add(self.o_v, p), dp, cross(self.n, dp))
    }

    fn u(&self, th: f64) -> f64 {
        let (d, ..) = self.point(th);
        -self.m * dot(self.g, turn_about(self.n, th, self.r_c)) + self.w * norm(self.g) * norm(d)
    }

    fn du(&self, th: f64) -> f64 {
        let (d, dp, _) = self.point(th);
        let rc = turn_about(self.n, th, self.r_c);
        -self.m * dot(self.g, cross(self.n, rc)) + self.w * norm(self.g) * dot(d, dp) / norm(d)
    }

    fn ddu(&self, th: f64) -> f64 {
        let (d, dp, ddp) = self.point(th);
        let rc = turn_about(self.n, th, self.r_c);
        let l = norm(d);
        -self.m * dot(self.g, cross(self.n, cross(self.n, rc)))
            + self.w
                * norm(self.g)
                * ((dot(dp, dp) + dot(d, ddp)) / l - dot(d, dp).powi(2) / (l * l * l))
    }

    /// phi: the turn that points the lid's point at the eye.
    fn phi(&self) -> f64 {
        let n = self.n;
        let perp = |v: [f64; 3]| sub(v, scale(dot(v, n), n));
        let (p, v) = (perp(self.r_p), perp(scale(-1.0, self.o_v)));
        dot(n, cross(p, v)).atan2(dot(p, v))
    }

    /// (th*, the band's low and high ends).
    fn rest(&self) -> (f64, f64, f64) {
        let phi = self.phi();
        assert!(phi > 0.0, "the eye is ahead of the lid's opening");
        assert!(
            self.du(0.0) < -self.m_f && self.du(phi) > self.m_f,
            "U' at 0 ({}) and at phi ({}) bracket the band",
            self.du(0.0),
            self.du(phi)
        );
        let grid = 10_000;
        let changes = (0..grid)
            .filter(|&i| {
                let (a, b) = (
                    phi * f64::from(i) / f64::from(grid),
                    phi * f64::from(i + 1) / f64::from(grid),
                );
                (self.du(a) < 0.0) != (self.du(b) < 0.0)
            })
            .count();
        assert_eq!(changes, 1, "one sign change of U' on [0, phi]");
        let star = bisect(|t| self.du(t), 0.0, phi);
        assert!(self.ddu(star) > 0.0, "th* is a minimum");
        // the maximum past phi, which the release cannot reach
        assert!(self.du(PI) < 0.0, "U' turns back before pi");
        let top = bisect(|t| -self.du(t), phi, PI);
        assert!(
            self.u(top) > self.u(0.0),
            "the release cannot pass the maximum at {top} rad"
        );
        (
            star,
            bisect(|t| self.du(t) + self.m_f, 0.0, phi),
            bisect(|t| self.du(t) - self.m_f, 0.0, phi),
        )
    }
}

impl Case for CounterweightLid {
    fn name(&self) -> &'static str {
        "counterweight_lid"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Static]
    }
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let lid = Lid::of(scene);
        let (star, lo, hi) = lid.rest();
        let tol = newton_tol_of(scene);
        let duration = num(path(scene, &["scenario", "duration"]));
        // the weight ringing on the cord from the second half's start
        let cab = cable0(scene);
        let (ea, beta) = (num(path(cab, &["EA"])), num(path(cab, &["damping"])));
        let nodes = arr(path(cab, &["nodes"]));
        let eyes: f64 = nodes[1..]
            .windows(2)
            .map(|w| norm(sub(node_world(scene, &w[1]), node_world(scene, &w[0]))))
            .sum();
        let wg = lid.w * norm(lid.g);
        let longest = [lo, hi]
            .iter()
            .map(|&t| norm(lid.point(t).0))
            .fold(0.0_f64, f64::max);
        let k = ea * (1.0 + wg / ea) / (longest + eyes);
        let c = beta * k;
        let roots = poly_roots(&[lid.w, c, k]);
        let fastest = roots.iter().map(|r| r.abs()).fold(0.0_f64, f64::max);
        let f0 = (2.0 * k * (lid.u(0.0) - lid.u(star))).sqrt();
        let left = modal_left(&roots, f0, h, duration / 2.0 / h) * (1.0 + c * fastest / k);
        assert!(
            left <= tol / 10.0,
            "the weight's ringing left at the end ({left:e} N) is not under a tenth of newton_tol"
        );
        vec![
            Expected {
                quantity: "lid's angle at the end, in the drag's band (rad)",
                value: 0.5 * (lo + hi),
                tol: 0.5 * (hi - lo) + tol / lid.ddu(star),
            },
            Expected {
                quantity: "lid's largest turn over the run's second half (rad)",
                value: 0.0,
                tol: duration * tol * h / (2.0 * lid.inertia),
            },
            Expected {
                quantity: "cord's tension at the end, W g (N)",
                value: wg,
                tol: tol + left,
            },
        ]
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let q = out.run.dof("q", "Lid");
        let end = *q.last().unwrap();
        let half = num(path(&out.run.scene, &["scenario", "duration"])) / 2.0;
        let moved = out
            .run
            .t
            .iter()
            .zip(&q)
            .filter(|(t, _)| **t >= half)
            .map(|(_, x)| (x - end).abs())
            .fold(0.0_f64, f64::max);
        vec![end, moved, out.run.a("tension").last()[0]]
    }
}

/// Q.0's row 2 (rung Q.1), "a motor winch that lifts a weight until it
/// stalls at the top": a drum on a hinge (inertia I), driven by a motor
/// (`stall_torque` `T_s`, `noload_speed` w0, a constant duty u, winding in),
/// winds a cord (`EA`, laid at rest, no pitch, radius r) whose free span
/// hangs straight down its tangent to a load m on a frictionless slide
/// along gravity; a stop above the load (two `face` guides) catches it at
/// the lift H ([`travel_to_stop`]).
///
/// The drum winds the cord's rest length (`docs/model.md`, "drum": the
/// wound cord keeps the strain it was laid at, zero here, and cord leaving
/// the drum carries its share of the rest length): a radian takes r of rest
/// length from the free span.  So with the span at tension T its length
/// falls r (1 + T / `EA`) a radian, and the cord's moment on the drum is the
/// span's elastic energy's rate with the drum's turn, r (T + T^2 / (2 `EA`)).
/// Lifting at a steady speed (the load unaccelerated, T = m g; the strain
/// constant, so the damper idle) the motor's line, `T_s` |u| - (`T_s` / w0) w,
/// meets that moment: w = w0 (1 - r m g (1 + m g / (2 `EA`)) / (`T_s` |u|)),
/// and the load rises at v = r w (1 + m g / `EA`).  At the stall (the load on
/// the stop, the drum still) the motor gives `T_s` u, so T solves r (T + T^2
/// / (2 `EA`)) = `T_s` |u|: T = `EA` (sqrt(1 + 2 `T_s` |u| / (r `EA`)) - 1), and
/// the stop carries T - m g.  The rigid cord's `T_s` / r is the limit `EA` ->
/// infinity; the scene's T / `EA` (about 3e-3) puts it 0.16 % above the
/// model's (the report's documented limit).  `chain_catch` reads a motor's
/// stall too; the steady lift on the motor's line is this case's own.
///
/// Both are static (an equilibrium of forces each, which backward Euler meets
/// exactly): the lift read half way to the stop, the stall at the end.  The
/// transients ([`modal_left`]): lifting, the drum and the load on the cord,
/// det(lambda^2 M + lambda C + K) = lambda (I m lambda^3 + (I c + b m + r^2 m
/// c) lambda^2 + (I k + b c + r^2 m k) lambda + b k), b = `T_s` |u| / w0 the
/// motor's slope, k = `EA` / L and c its damper's for the span L at its
/// longest and shortest (the worse taken), released from m g unbalanced; at
/// the stall the drum alone on the cord, I lambda^2 + (b + c r^2) lambda + k
/// r^2, from the catch's torque, b w + w sqrt(I k r^2) (the motor's line's
/// change and the drum's momentum into the span).  The catch is at most
/// five of the lift's slowest time constants after H / v (the reader asserts
/// it), and each transient's force is asserted under a tenth of
/// `newton_tol`.  The tolerances: a force `newton_tol` plus the transient
/// left; the lift's speed that force over the motor's slope at the load,
/// b / r^2; the motor's torque, r times the force plus its slope times the
/// drum's rate left.  The catch is the energy walk's ([`CATCHES`]).
struct WinchStall;

/// The winch's numbers (rung Q.1), read from the scene.
struct Winch {
    r: f64,
    /// `T_s` u, signed as the duty.
    torque: f64,
    w0: f64,
    m: f64,
    mg: f64,
    ea: f64,
    beta: f64,
    lift: f64,
    inertia: f64,
    span: f64,
}

impl Winch {
    #[expect(
        clippy::many_single_char_names,
        clippy::float_cmp,
        reason = "the derivation's quantities, named as in the doc; a duty table's rows and a pitch \
                  read as written, compared as the same numbers"
    )]
    fn of(scene: &Json) -> Winch {
        let drives = arr(path(scene, &["drives"]));
        assert_eq!(drives.len(), 1, "one drive, the drum's motor");
        let d = &drives[0];
        assert_eq!((st(d, "body"), st(d, "type")), ("Drum", "motor"));
        let duty: Vec<f64> = arr(path(d, &["duty"]))
            .iter()
            .map(|r| common::nums(r)[1])
            .collect();
        let u = duty[0];
        assert!(
            duty.iter().all(|&x| x == u) && u != 0.0 && u.abs() <= 1.0,
            "a constant duty"
        );
        let cab = cable0(scene);
        assert!(
            cab.get("pretension").is_none() && cab.get("slack").is_none(),
            "the cord laid at rest"
        );
        let nodes = arr(path(cab, &["nodes"]));
        assert_eq!(nodes.len(), 2, "drum to load");
        let (drum, end) = (&nodes[0], &nodes[1]);
        assert_eq!((st(drum, "type"), st(drum, "body")), ("drum", "Drum"));
        assert_eq!(
            num(path(drum, &["pitch"])),
            0.0,
            "one turn's radius: no pitch"
        );
        assert_eq!(st(end, "body"), "Load");
        let r = num(path(drum, &["radius"]));
        let g = gravity(scene);
        let a = axis_of(scene, "Load");
        assert!(
            (dot(a, g) / norm(g) + 1.0).abs() <= 1e-12,
            "the load lifts against gravity"
        );
        assert!(
            scene.get("tendons").and_then(|t| t.get("joints")).is_none(),
            "the slide and the drum without friction"
        );
        // the span: from the drum's tangent to the load's end, along the slide
        let n = qrot(body_turn(body(scene, "Drum")), v3(path(drum, &["axis"])));
        let n = scale(1.0 / norm(n), n);
        let e = sub(node_world(scene, end), node_world(scene, drum));
        let e = sub(e, scale(dot(e, n), n));
        let span = (dot(e, e) - r * r).sqrt();
        let foot = sub(e, scale(-span, a));
        assert!(
            (norm(foot) - r).abs() <= 1e-12,
            "the span hangs along the slide from the drum's tangent"
        );
        let m = mass(scene, "Load");
        Winch {
            r,
            torque: num(path(d, &["stall_torque"])) * u,
            w0: num(path(d, &["noload_speed"])),
            m,
            mg: m * norm(g),
            ea: num(path(cab, &["EA"])),
            beta: cab.get("damping").map_or(0.0, num),
            lift: travel_to_stop(scene, "Load"),
            inertia: hinge_inertia(scene, "Drum"),
            span,
        }
    }

    /// The motor's slope b.
    fn slope(&self) -> f64 {
        self.torque.abs() / self.w0
    }

    /// (the drum's rate, the lift's speed) lifting.
    fn lifting(&self) -> (f64, f64) {
        let t = self.mg;
        let w = self.w0 * (1.0 - self.r * t * (1.0 + t / (2.0 * self.ea)) / self.torque.abs());
        assert!(w > 0.0, "the motor lifts the load");
        (w, self.r * w * (1.0 + t / self.ea))
    }

    /// The stalled tension.
    fn stalled(&self) -> f64 {
        self.ea * ((1.0 + 2.0 * self.torque.abs() / (self.r * self.ea)).sqrt() - 1.0)
    }

    /// The lift's modes for the span L.
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn lift_modes(&self, l: f64) -> Vec<Cx> {
        let (k, b, i, m, r) = (self.ea / l, self.slope(), self.inertia, self.m, self.r);
        let c = self.beta * k;
        poly_roots(&[
            i * m,
            i * c + b * m + r * r * m * c,
            i * k + b * c + r * r * m * k,
            b * k,
        ])
    }

    /// The frame time the lift is read at, half way to the stop, and the
    /// latest the catch may come (H / v and five of the lift's slowest time
    /// constants).
    fn times(&self) -> (f64, f64) {
        let (_, v) = self.lifting();
        let slowest = [self.span, self.span - self.lift]
            .iter()
            .flat_map(|&l| self.lift_modes(l))
            .map(|r| -r.0)
            .fold(f64::INFINITY, f64::min);
        assert!(slowest > 0.0, "the lift's modes decay");
        (self.lift / v / 2.0, self.lift / v + 5.0 / slowest)
    }
}

impl Case for WinchStall {
    fn name(&self) -> &'static str {
        "winch_stall"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Static]
    }
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let wi = Winch::of(scene);
        let tol = newton_tol_of(scene);
        let (w, v) = wi.lifting();
        let (read_at, caught_by) = wi.times();
        let duration = num(path(scene, &["scenario", "duration"]));
        assert!(caught_by < duration, "the load is caught before the end");
        let b = wi.slope();
        // lifting: the worse of the span's two ends
        let lift_left = [wi.span, wi.span - wi.lift]
            .iter()
            .map(|&l| {
                let roots = wi.lift_modes(l);
                let fastest = roots.iter().map(|r| r.abs()).fold(0.0_f64, f64::max);
                modal_left(&roots, wi.mg, h, read_at / h) * (1.0 + wi.beta * fastest)
            })
            .fold(0.0_f64, f64::max);
        // the stall: the drum on the span at its longest
        let k = wi.ea / wi.span;
        let c = wi.beta * k;
        let roots = poly_roots(&[wi.inertia, b + c * wi.r * wi.r, k * wi.r * wi.r]);
        let fastest = roots.iter().map(|r| r.abs()).fold(0.0_f64, f64::max);
        let kick = (b * w + w * (wi.inertia * k * wi.r * wi.r).sqrt()) / wi.r;
        let stall_left =
            modal_left(&roots, kick, h, (duration - caught_by) / h) * (1.0 + wi.beta * fastest);
        for (what, left) in [("lifting", lift_left), ("stalled", stall_left)] {
            assert!(
                left <= tol / 10.0,
                "the transient left {what} ({left:e} N) is not under a tenth of newton_tol"
            );
        }
        let stalled = wi.stalled();
        let rate_left = stall_left * fastest / (k * wi.r);
        vec![
            Expected {
                quantity: "lift speed half way, r w (1 + m g / EA) (m/s)",
                value: v,
                tol: wi.r * wi.r * (tol + lift_left) / b,
            },
            Expected {
                quantity: "cord's tension half way, m g (N)",
                value: wi.mg,
                tol: tol + lift_left,
            },
            Expected {
                quantity: "cord's tension stalled (N)",
                value: stalled,
                tol: tol + stall_left,
            },
            Expected {
                quantity: "stop's force stalled, T - m g (N)",
                value: stalled - wi.mg,
                tol: tol + stall_left,
            },
            Expected {
                quantity: "motor's torque stalled, T_s u (N m)",
                value: wi.torque,
                tol: wi.r * (tol + stall_left) + b * rate_left,
            },
        ]
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a frame's index, a positive integer"
    )]
    fn read(&self, out: &Out) -> Vec<f64> {
        let sc = &out.run.scene;
        let wi = Winch::of(sc);
        let (read_at, caught_by) = wi.times();
        let i = (read_at * out.run.rate()).round() as usize;
        let force = out.run.a("stop_force").col(0);
        let caught = force
            .iter()
            .position(|&x| x > 0.0)
            .expect("the load reaches its stop");
        assert!(
            i < caught && out.run.t[caught] <= caught_by,
            "the lift is read before the catch, and the catch is at {} s, by {caught_by} s",
            out.run.t[caught]
        );
        let tension = out.run.a("tension");
        let drum = body_index(sc, "Drum");
        let (shape, torque) = &out.traj["motor_torque"];
        let last = shape[0] - 1;
        vec![
            out.run.dof("v", "Load")[i],
            tension.at(i, 0),
            tension.last()[0],
            *force.last().unwrap(),
            torque[last * shape[1] + drum],
        ]
    }
}

// -- the coupling (rung Q.2, 1.11.0, red; rung U.1, 1.12.0: renamed into this batch's fields, seven) ----

// The coupling as goal-v1.12.0 writes it (its item 2; U.0's derivation, `.external`'s record of
// rung U.0, sections 0 to 8), which the Q.2 cases' proposal is renamed into (rung U.1: Q.2's four
// cases, `gear_hoist`, `rack_pinion`, `worm_hold` and `backlash_reversal`, are `coupling_hoist`,
// `coupling_rack`, `coupling_worm` and `coupling_backlash`, and three are added, `coupling_arm`,
// `coupling_backdrive` and `coupling_train`):
//
//   "tendons": {"couplings": [{"name": N, "body_a": A, "body_b": B, "ratio": rho,
//                              "efficiency": eta, "backlash": b,
//                              "pitch_radius_a": r_a?, "pitch_radius_b": r_b?}]}
//
// - the coupling holds q_b - rho q_a = d, d within [-b/2, b/2] (the band centred at the scene's pose:
//   the owner's ruling 3 (a)), each coordinate about or along its own body's axis relative to its
//   parent, through a multiplier lam, the force or torque on b (the reaction -rho lam on a).
//   `ratio` is rho, **q_b per q_a** (the goal's words; Q.2 wrote q_a per q_b): every typed ratio
//   below terminates in binary (0.5, 0.25, 0.03125, a 32-tooth wheel's single-start worm), and
//   the others are derived from pitch radii, so no ratio is a transcribed decimal;
// - `pitch_radius_a` and `pitch_radius_b` (ruling 2 (a)): with `ratio` left out, two hinges on
//   parallel axes meshing at the centre distance r_a + r_b (external) have rho = -(r_a / r_b)
//   sign(u_a . u_b), at |r_b - r_a| (internal) +(r_a / r_b) sign(u_a . u_b); a hinge a driving a
//   slide b (a rack) has |rho| = r_a, metres of rack a radian, its sign from the pose, rho = s r_a
//   with s = -sign((p_b - c_a) . (u_a x e_b)), p_b the rack's `position` on its pitch line, which
//   lies r_a from a's axis ([`Coupling::named`], U.0's section 8);
// - `efficiency` eta in (0, 1], default 1: the mesh's loss, a friction on a's coordinate bounded
//   by c |rho lam|, c = 1 / eta - 1 (U.0's section 5).  Driving from a, a's torque is rho lam (1 +
//   c), so eta of a's power reaches b; driving from b, a receives (1 - c) = 2 - 1 / eta of b's
//   ([`Coupling::back_share`]); at eta <= 1/2 that is not positive and the mesh holds b with a free
//   (a worm's self-locking, a consequence of the bound, not a flag).  The loss is booked in the
//   energy record's `slide` (U.0's section 6);
// - `backlash` b (default 0), in b's units (rad at a hinge, m along a rack).
//
// The outputs a case reads that the coupling's batch adds (its item 4): `tendon.npz`'s
// `coupling_force`, a column a coupling (lam, N m on a hinge b, N on a slide b), named by
// `meta.couplings`, as the spring's `spring_force` and `meta.springs` (rung E.3)
// ([`coupling_force`]).
//
// Today `tendons` holds cables, joints, springs and settings, and refuses the field by name
// (`tendons.couplings: expected one of tendons section's fields: ...`, exit 65): that refusal is
// what `RED` expects of each case below.  No case hangs its load on a cord: a cord's stiffness
// rings, which would put a mode the step damps into every reading, so each load rides a rack (a
// coupling to a vertical slide at the drum's pitch radius) and every closed form below is exact.
// Each scene keeps the tie cord between two fixed bodies every tendon scene of the ladder has.

/// A scene's coupling, as goal-v1.12.0's reader takes it (the section's
/// head): its bodies, rho (`q_b` per `q_a`, signed), its efficiency and its
/// backlash.
struct Coupling {
    a: String,
    b: String,
    /// `q_b` per `q_a`: `ratio`, or derived from the pitch radii and the pose.
    rho: f64,
    efficiency: f64,
    backlash: f64,
}

impl Coupling {
    /// The coupling named `name` in `tendons.couplings`, rho derived as the
    /// section's head says.  The centre distance a pitch radius implies is
    /// held to 1e-12 of it (the scenes write it to the digit, and the
    /// motion's rounding is a few 1e-17 m), and a mesh it does not meet
    /// fails, as the design check will refuse it (ruling 2 (a)).
    fn named(scene: &Json, name: &str) -> Coupling {
        let cs = arr(path(scene, &["tendons", "couplings"]));
        let c = cs
            .iter()
            .find(|c| st(c, "name") == name)
            .unwrap_or_else(|| panic!("a coupling named {name}"));
        let (a, b) = (st(c, "body_a"), st(c, "body_b"));
        let (ua, ub) = (axis_of(scene, a), axis_of(scene, b));
        let at = |n: &str| body(scene, n).get("position").map_or([0.0; 3], v3);
        let (pa, pb) = (at(a), at(b));
        let close = |x: f64, r: f64| (x - r).abs() <= 1e-12 * r;
        let rho = match (
            c.get("ratio"),
            c.get("pitch_radius_a"),
            c.get("pitch_radius_b"),
        ) {
            (Some(r), None, None) => num(r),
            (None, Some(ra), None) => {
                // a rack: a a hinge, b a slide across its axis, b's position on the pitch line
                assert_eq!(
                    st(body(scene, b), "kind"),
                    "slide",
                    "{name}: a rack is a slide"
                );
                let n = cross(ua, ub);
                assert!(
                    close(norm(n), 1.0),
                    "{name}: the rack runs across the pinion's axis"
                );
                let (ra, off) = (num(ra), dot(sub(pb, pa), n));
                assert!(
                    close(off.abs(), ra),
                    "{name}: the rack's pitch line {} from the pinion's axis, not its pitch radius {ra}",
                    off.abs()
                );
                -off.signum() * ra
            }
            (None, Some(ra), Some(rb)) => {
                let (ra, rb) = (num(ra), num(rb));
                let par = dot(ua, ub);
                assert!(close(par.abs(), 1.0), "{name}: two gears on parallel axes");
                let d = sub(pb, pa);
                let dist = norm(sub(d, scale(dot(d, ua), ua)));
                if close(dist, ra + rb) {
                    -(ra / rb) * par.signum()
                } else {
                    assert!(
                        close(dist, (rb - ra).abs()),
                        "{name}: the centre distance {dist} meets neither r_a + r_b nor |r_b - r_a|"
                    );
                    (ra / rb) * par.signum()
                }
            }
            _ => panic!("{name}: a ratio, a pitch_radius_a, or both pitch radii: one way"),
        };
        let efficiency = c.get("efficiency").map_or(1.0, num);
        let backlash = c.get("backlash").map_or(0.0, num);
        assert!(rho.abs() > 0.0, "{name}: a ratio not zero");
        assert!(
            efficiency > 0.0 && efficiency <= 1.0,
            "{name}: an efficiency in (0, 1]"
        );
        assert!(backlash >= 0.0, "{name}: a backlash not negative");
        Coupling {
            a: a.to_string(),
            b: b.to_string(),
            rho,
            efficiency,
            backlash,
        }
    }

    /// Held to join `a` to `b`, with no backlash: a rigid mesh.
    fn joins(self, a: &str, b: &str) -> Coupling {
        assert_eq!((self.a.as_str(), self.b.as_str()), (a, b));
        self
    }

    /// The loss's bound per transmitted torque, c = 1 / eta - 1.
    fn loss(&self) -> f64 {
        1.0 / self.efficiency - 1.0
    }

    /// The power share reaching a when b drives: 1 - c = 2 - 1 / eta.
    fn back_share(&self) -> f64 {
        2.0 - 1.0 / self.efficiency
    }
}

/// A coupling's multiplier lam at every frame (`tendon.npz`'s
/// `coupling_force`, its column named in `meta.couplings`: the outputs the
/// coupling's batch adds, the section's head; rung U.5 writes it).  The
/// rack's force and the train's mesh torque are read from it since rung
/// U.5 (U.3 and U.4 read them through their motors' balances).
fn coupling_force(out: &Out, name: &str) -> Vec<f64> {
    out.run
        .a("coupling_force")
        .col(out.run.idx("couplings", name))
}

/// A motor on `name`, full duty with no table: (`stall_torque`,
/// `noload_speed`, `torque_limit` or none).
fn motor_line(scene: &Json, name: &str) -> (f64, f64, Option<f64>) {
    let d = arr(path(scene, &["drives"]))
        .iter()
        .find(|d| st(d, "body") == name)
        .unwrap_or_else(|| panic!("{name}'s drive"));
    assert_eq!(st(d, "type"), "motor", "{name}: a motor");
    assert!(d.get("duty").is_none(), "{name}: full duty, no table");
    (
        num(path(d, &["stall_torque"])),
        num(path(d, &["noload_speed"])),
        d.get("torque_limit").map(num),
    )
}

/// A load on a slide lifted against gravity: (its mass m, g).
fn lifted(scene: &Json, name: &str) -> (f64, f64) {
    let g = gravity(scene);
    assert!(
        (dot(axis_of(scene, name), g) / norm(g) + 1.0).abs() <= 1e-12,
        "{name}'s axis is up, against gravity"
    );
    (mass(scene, name), norm(g))
}

/// An approach from rest to a speed `w` at the time constant `tau`, as a
/// motor on its line drives an inertia M (tau = M `noload_speed` /
/// `stall_torque`): the share left of the approach at t, e^(-t / tau),
/// and backward Euler's at the step h, (1 + h / tau)^-(t / h).  Backward
/// Euler's step on M w' = k (`w_ss` - w) is `w_n` = (`w_(n-1)` + (h / tau)
/// `w_ss`) / (1 + h / tau), so the share left is the second, exactly, and
/// the angle, h (`w_1` + ... + `w_n`) = `w_ss` (t - tau (1 - share)), takes
/// it the same way: every quantity below is a closed form in the share,
/// its backward Euler value the same form in the discrete one.  t is a
/// whole number of steps (held).
fn approach(tau: f64, t: f64, h: f64) -> (f64, f64) {
    let n = t / h;
    assert!(
        (n - n.round()).abs() <= 1e-9,
        "the time read, {t} s, is a whole number of steps of {h} s"
    );
    ((-t / tau).exp(), (1.0 + h / tau).powf(-n.round()))
}

/// The convergence tier's ratio, predicted (rung U.1, after `ringing`):
/// `err` the closed form's backward Euler error at a step, its ratios at h /
/// (h / 2) and (h / 2) / (h / 4) held within a quarter of [`ORDER_BAND`] of
/// 2, so a scene whose step is too coarse for first order fails its own
/// derivation, not the tier.
fn first_order(what: &str, err: impl Fn(f64) -> f64, h: f64) {
    let (e1, e2, e4) = (err(h), err(h / 2.0), err(h / 4.0));
    for r in [e1 / e2, e2 / e4] {
        assert!(
            (r - 2.0).abs() <= ORDER_BAND / 4.0,
            "{what}: backward Euler's error ratio {r} is not first order at h = {h}"
        );
    }
}

/// A coordinate's table as rows, and the rate of its last stretch.
fn table_rate(scene: &Json, name: &str) -> (Vec<(f64, f64)>, f64) {
    let rows = angle_rows(scene, name).unwrap_or_else(|| panic!("{name}: an angle table"));
    assert!(rows.len() >= 2, "{name}: a table of two rows or more");
    let (p, q) = (rows[rows.len() - 2], rows[rows.len() - 1]);
    let rate = (q.1 - p.1) / (q.0 - p.0);
    (rows, rate)
}

/// The time a piecewise-linear table first reaches `angle` (the table's own
/// interpolation inverted on the first stretch that crosses it).
fn table_time(rows: &[(f64, f64)], angle: f64) -> f64 {
    let Some(w) = rows
        .windows(2)
        .find(|w| (w[0].1 - angle) * (w[1].1 - angle) <= 0.0 && (w[1].1 - w[0].1).abs() > 0.0)
    else {
        panic!("the table never reaches {angle}")
    };
    w[0].0 + (angle - w[0].1) / (w[1].1 - w[0].1) * (w[1].0 - w[0].0)
}

// tendons.couplings[] = {"name": "mesh", "body_a": "Pinion", "body_b": "Rack", "pitch_radius_a":
// r, "efficiency": 1, "backlash": 0}; runs since rung U.3 (off RED).
/// Q.0's row 14, "a rack and pinion" (rung Q.2's `rack_pinion`, rung U.1:
/// `coupling_rack`, a convergence case): `Pinion`, a hinge driven by a
/// motor on its line at full duty (stall torque `T_s`, no-load speed `w0`,
/// so k = `T_s` / `w0`), drives `Rack`, a level slide of mass m, through
/// a coupling of pitch radius r: the rack travels r a radian of the
/// pinion (|rho| = r, its sign from the pose: U.0's section 8).  The
/// pinion and the rack move as one inertia at the pinion, M = `I_a` + m
/// r^2, from rest, so the pinion's speed approaches `w0` at the time
/// constant tau = M / k ([`approach`]):
///
/// - the rack's travel at T, r theta(T), theta(T) = `w0` (T - tau (1 -
///   e^(-T / tau)));
/// - the rack's force at T (the coupling's lam, N), m r theta''(T) = m r
///   (`w0` / tau) e^(-T / tau).
///
/// The force is the coupling's own multiplier at the last frame,
/// `tendon.npz`'s `coupling_force` (rung U.5, goal-v1.12.0's item 4).  U.3
/// read it through the pinion's balance (the motor's own torque split as
/// the coupled inertia splits it), which backward Euler's step makes the
/// same step's lam; the column gives the same errors to four digits
/// (6.092e-4, 3.047e-4, 1.524e-4 N at h, h/2, h/4).
///
/// The step.  Backward Euler's answer is the same form with e^(-T / tau)
/// replaced by (1 + h / tau)^-(T / h) ([`approach`]): its error is first
/// order, `w0` T h e^(-T / tau) / (2 tau) to leading order in the angle,
/// with D h / C of order h / tau (0.0045 at the scene's step), which the
/// derivation holds within a quarter of `ORDER_BAND` ([`first_order`]).
/// The tolerance is twice backward Euler's own error at the step, computed
/// in closed form, so nothing else may enter: the rack is level (no weight
/// along it) and the mesh is ideal (efficiency 1, no backlash), both held.
/// Read at the last frame, T the duration.  U.1's check
/// (`.external`'s `U.1-check.py`) stepped the reduced system at h, h / 2
/// and h / 4: errors 3.686e-05, 1.844e-05, 9.221e-06 m on the travel
/// (ratios 1.9990, 1.9995) and 6.092e-04, 3.047e-04, 1.524e-04 N on the
/// force.  Red until the coupling ran (rung U.3 took it off `RED`).
struct CouplingRack;

impl CouplingRack {
    /// (r, m, `w0`, tau, T).
    fn setting(scene: &Json) -> (f64, f64, f64, f64, f64) {
        let c = Coupling::named(scene, "mesh").joins("Pinion", "Rack");
        assert!(
            c.efficiency >= 1.0 && c.backlash <= 0.0,
            "an ideal mesh, no backlash"
        );
        let g = gravity(scene);
        assert!(
            dot(axis_of(scene, "Rack"), g).abs() <= 1e-12 * norm(g),
            "a level rack"
        );
        let (ts, w0, limit) = motor_line(scene, "Pinion");
        assert!(limit.is_none(), "the motor on its line, no limit");
        let (r, m) = (c.rho.abs(), mass(scene, "Rack"));
        let tau = (hinge_inertia(scene, "Pinion") + m * r * r) * w0 / ts;
        (r, m, w0, tau, num(path(scene, &["scenario", "duration"])))
    }
}

impl Case for CouplingRack {
    fn name(&self) -> &'static str {
        "coupling_rack"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Convergence]
    }
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let (r, m, w0, tau, t) = Self::setting(scene);
        let travel = |share: f64| r * w0 * (t - tau * (1.0 - share));
        let force = |share: f64| m * r * w0 / tau * share;
        let err = |f: &dyn Fn(f64) -> f64, h: f64| {
            let (e, d) = approach(tau, t, h);
            f(d) - f(e)
        };
        first_order("the rack's travel", |h| err(&travel, h), h);
        first_order("the rack's force", |h| err(&force, h), h);
        let (e, _) = approach(tau, t, h);
        vec![
            Expected {
                quantity: "rack's travel at T, r w0 (T - tau (1 - e^(-T/tau))) (m)",
                value: travel(e),
                tol: 2.0 * err(&travel, h).abs(),
            },
            Expected {
                quantity: "rack's force at T, m r (w0 / tau) e^(-T/tau) (N)",
                value: force(e),
                tol: 2.0 * err(&force, h).abs(),
            },
        ]
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let x = out.run.dof("q", "Rack");
        let force = *coupling_force(out, "mesh").last().unwrap();
        vec![(x[x.len() - 1] - x[0]).abs(), force.abs()]
    }
}

// tendons.couplings[] = {"name": "mesh", "body_a": "Driver", "body_b": "Driven", "ratio": rho,
// "efficiency": 1, "backlash": b}; runs since rung U.3 (off RED).
/// Q.0's row 16, "gears reversing through their backlash" (rung Q.2's
/// `backlash_reversal`, rung U.1: `coupling_backlash`, a convergence
/// case): `Driver`, a driven hinge on an angle table, forward at `w_1` to
/// `th_1` at `t_1`, then back at `w_2`; `Driven`, a hinge of inertia I about
/// its axis with a drag `M_f` (`tendons.joints[]`), coupled with rho > 0 and
/// a backlash b (in the driven's units, the band centred at the pose).
///
/// - Forward, the teeth meet at the band's edge and the driven follows at
///   rho `w_1`, the coupling's d at -b/2: at the turn it stands at rho
///   `th_1` - b/2.
/// - At the turn the driver goes back and the teeth part; the driven
///   coasts on, rho `w_1` = `v_0` stopped by its drag at alpha = `M_f` / I,
///   over `th_c` = `v_0`^2 / (2 alpha), and rests at **rho `th_1` - b/2 +
///   `th_c`**.
/// - **The dwell**: the driven rests until the driver has crossed the band
///   less the coast, (b - `th_c`) / rho of it at `w_2`: **(b - `th_c`) / (rho
///   `w_2`)** after the turn, the pass line's b / (|ratio| `w_a`) less the
///   coast's share.  Then the teeth meet on the other flank, d at +b/2, and
///   the driven goes back at rho `w_2`.
///
/// The step.  The coast is a constant deceleration: backward Euler's rate
/// is exact, `v_k` = `v_0` - alpha h k, and if the coast's time `v_0` /
/// alpha is a whole number of steps N (held at h, so at h / 2 and h / 4),
/// it stops on a step and its length is h (`v_1` + ... + `v_N`) = `th_c` -
/// `v_0` h / 2: the error exactly -`v_0` h / 2, first order with D = 0 (the
/// capstan's form).  Every other position is the band's edge, which the
/// coupling holds exactly whenever the teeth touch, whatever the step.  So
/// the rest's error is -`v_0` h / 2 and the dwell's `v_0` h / (2 rho `w_2`),
/// each held to twice it.  The read takes no event's frame: the rest is
/// the driven's angle half way through the dwell, and the dwell's end is
/// where the return's line (two frames after it, exact on the edge) meets
/// that rest.  U.1's check stepped it: the dwell's errors 5.0e-4, 2.5e-4,
/// 1.25e-4 s, ratios 2.  The catch at each meeting of the teeth (1/2 I
/// (rho w)^2 lost) is the energy walk's to name in `CATCHES` when the case
/// runs (ruling 3 (a)): it is, since rung U.3 took the case off `RED`.
struct CouplingBacklash;

/// The reversal's numbers: (rho, b, I, `M_f`, `w_1`, `th_1`, `t_1`, `w_2`,
/// `t_2` the return's end).
struct Reversal {
    rho: f64,
    b: f64,
    inertia: f64,
    m_f: f64,
    w1: f64,
    th1: f64,
    t1: f64,
    w2: f64,
    t2: f64,
}

impl Reversal {
    fn of(scene: &Json) -> Reversal {
        let c = Coupling::named(scene, "mesh");
        assert_eq!((c.a.as_str(), c.b.as_str()), ("Driver", "Driven"));
        assert!(
            c.backlash > 0.0 && c.efficiency >= 1.0 && c.rho > 0.0,
            "a backlash, an ideal mesh, rho > 0"
        );
        let rows = angle_rows(scene, "Driver").expect("the driver's table");
        assert_eq!(rows.len(), 3, "out and back");
        let (r0, r1, r2) = (rows[0], rows[1], rows[2]);
        assert!(r0.0.abs() <= 0.0 && r0.1.abs() <= 0.0, "from the pose at 0");
        let joints = arr(path(scene, &["tendons", "joints"]));
        assert_eq!(joints.len(), 1, "the driven's drag");
        assert_eq!(st(&joints[0], "body"), "Driven");
        let (w1, w2) = ((r1.1 - r0.1) / (r1.0 - r0.0), (r1.1 - r2.1) / (r2.0 - r1.0));
        assert!(w1 > 0.0 && w2 > 0.0, "forward, then back");
        Reversal {
            rho: c.rho,
            b: c.backlash,
            inertia: hinge_inertia(scene, "Driven"),
            m_f: num(path(&joints[0], &["drag"])),
            w1,
            th1: r1.1,
            t1: r1.0,
            w2,
            t2: r2.0,
        }
    }

    /// (`v_0`, the coast's time, `th_c`).
    fn coast(&self) -> (f64, f64, f64) {
        let v0 = self.rho * self.w1;
        let alpha = self.m_f / self.inertia;
        (v0, v0 / alpha, v0 * v0 / (2.0 * alpha))
    }

    /// The dwell after the turn, (b - `th_c`) / (rho `w_2`).
    fn dwell(&self) -> f64 {
        (self.b - self.coast().2) / (self.rho * self.w2)
    }
}

impl Case for CouplingBacklash {
    fn name(&self) -> &'static str {
        "coupling_backlash"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Convergence]
    }
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let rv = Reversal::of(scene);
        let (v0, ts, th_c) = rv.coast();
        let steps = ts / h;
        assert!(
            steps >= 1.0 - 1e-9 && (steps - steps.round()).abs() <= 1e-9,
            "the coast's {ts} s is a whole number of steps of {h} s"
        );
        let dwell = rv.dwell();
        assert!(dwell > 0.0, "the coast stops inside the band");
        assert!(
            rv.t1 + dwell < (rv.t1 + dwell + rv.t2) / 2.0 - h
                && rv.t2 <= num(path(scene, &["scenario", "duration"])),
            "the return's line is read after the dwell, within the run"
        );
        vec![
            Expected {
                quantity: "dwell after the turn, (b - th_c) / (rho w_2) (s)",
                value: dwell,
                tol: v0 * h / (rv.rho * rv.w2),
            },
            Expected {
                quantity: "driven's rest in the dwell, rho th_1 - b/2 + th_c (rad)",
                value: rv.rho * rv.th1 - rv.b / 2.0 + th_c,
                tol: v0 * h,
            },
        ]
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let rv = Reversal::of(&out.run.scene);
        let (t, q) = (&out.run.t, out.run.dof("q", "Driven"));
        let rest = q[frame_at(out, rv.t1 + rv.dwell() / 2.0)];
        let (i, j) = (
            frame_at(out, (rv.t1 + rv.dwell() + rv.t2) / 2.0),
            frame_at(out, rv.t2),
        );
        let slope = (q[j] - q[i]) / (t[j] - t[i]);
        vec![t[i] + (rest - q[i]) / slope - rv.t1, rest]
    }
}

// tendons.couplings[] = {"name": "mesh", "body_a": "Pinion", "body_b": "Gear", "pitch_radius_a":
// r_a, "pitch_radius_b": r_b, "efficiency": 1, "backlash": 0}, both gears on `Arm`; runs since
// rung U.3 (off RED).
/// Two gears on a swinging arm (rung U.1, an invariance case: goal-v1.12.0's
/// item 3, "a coupling on a chain"): `Arm`, a driven hinge on an angle
/// table, carries `Pinion` and `Gear`, hinges whose `parent` is `Arm`, on
/// axes parallel to the arm's, meshing externally at `r_a` + `r_b` (rho =
/// -`r_a` / `r_b`, derived: ruling 2 (a)).  Each gear's centre of mass is on
/// its own axis, so gravity has no moment on either coordinate and only
/// the arm's turning moves them: a gear's turn in the world is the arm's
/// theta plus its own q, so with `I_a` and `I_b` about their axes,
///
///   `I_a` (theta'' + `q_a`'') = -rho lam,   `I_b` (theta'' + `q_b`'') = lam,
///   `q_b` = rho `q_a`
///
/// (the coupling's force in the relative coordinates, J^T lam: U.0's
/// section 7), whence (`I_a` + rho^2 `I_b`) `q_a`'' = -(`I_a` + rho `I_b`)
/// theta'' and, from rest at the pose, **`q_a` = -K theta, `q_b` = -rho K
/// theta, K = (`I_a` + rho `I_b`) / (`I_a` + rho^2 `I_b`)**.
///
/// The relation is linear in the arm's given angle, and backward Euler
/// keeps it at every step whatever the step (each step's rates are the
/// table's difference over h, the same linear map): the derivation is
/// step-free (U.1's check: |`q_a` + K theta| at most 3.2e-14 rad over the
/// run at h / 4).  The tier is invariance (the gears' turns, the arm's and
/// every world quantity the same moved, turned and translated); the derive
/// is what `red_check` holds of a red case, the gears' turns at the
/// table's rows and half way between, each within the turn a residual of
/// `newton_tol` makes over the time read, `newton_tol` t^2 / I.  Red until
/// the coupling ran (rung U.3 took it off `RED`); its given chain's corners
/// carry the gears' jumps ([`corners`]).
struct CouplingArm;

impl CouplingArm {
    /// (rho, K, the arm's table, the times read).
    fn setting(scene: &Json) -> (f64, f64, Vec<(f64, f64)>, Vec<f64>) {
        let c = Coupling::named(scene, "mesh").joins("Pinion", "Gear");
        assert!(
            c.efficiency >= 1.0 && c.backlash <= 0.0,
            "an ideal mesh, no backlash"
        );
        for g in ["Pinion", "Gear"] {
            assert_eq!(st(body(scene, g), "parent"), "Arm", "{g} on the arm");
            assert!(
                dot(axis_of(scene, g), axis_of(scene, "Arm")).abs() >= 1.0 - 1e-12,
                "{g}'s axis parallel to the arm's"
            );
            assert!(
                body(scene, g).get("com").is_none_or(|c| norm(v3(c)) <= 0.0),
                "{g}'s centre of mass on its axis"
            );
        }
        let (ia, ib) = (hinge_inertia(scene, "Pinion"), hinge_inertia(scene, "Gear"));
        let rho = c.rho;
        let k = (ia + rho * ib) / (ia + rho * rho * ib);
        let rows = angle_rows(scene, "Arm").expect("the arm's table");
        assert!(
            rows[0].0.abs() <= 0.0 && rows[0].1.abs() <= 0.0,
            "the table starts at the pose"
        );
        let mut times = Vec::new();
        for w in rows.windows(2) {
            times.extend([0.5 * (w[0].0 + w[1].0), w[1].0]);
        }
        assert!(
            times[times.len() - 1] <= num(path(scene, &["scenario", "duration"])),
            "the run reaches the table's last row"
        );
        (rho, k, rows, times)
    }
}

impl Case for CouplingArm {
    fn name(&self) -> &'static str {
        "coupling_arm"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Invariance]
    }
    fn derive(&self, scene: &Json, _h: f64) -> Vec<Expected> {
        let (rho, k, rows, times) = Self::setting(scene);
        let tol = newton_tol_of(scene);
        let x: Vec<f64> = rows.iter().map(|r| r.0).collect();
        let y: Vec<f64> = rows.iter().map(|r| r.1).collect();
        let (ia, ib) = (hinge_inertia(scene, "Pinion"), hinge_inertia(scene, "Gear"));
        times
            .iter()
            .flat_map(|&t| {
                let th = common::interp(t, &x, &y);
                [
                    Expected {
                        quantity: label(format!(
                            "pinion's turn on the arm at {t} s, -K theta (rad)"
                        )),
                        value: -k * th,
                        tol: tol * t * t / ia,
                    },
                    Expected {
                        quantity: label(format!(
                            "gear's turn on the arm at {t} s, -rho K theta (rad)"
                        )),
                        value: -rho * k * th,
                        tol: tol * t * t / ib,
                    },
                ]
            })
            .collect()
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let (.., times) = Self::setting(&out.run.scene);
        let (qa, qb) = (out.run.dof("q", "Pinion"), out.run.dof("q", "Gear"));
        times
            .iter()
            .flat_map(|&t| {
                let i = frame_at(out, t);
                [qa[i], qb[i]]
            })
            .collect()
    }
}

// tendons.couplings[] = [{"name": "spur", "body_a": "Pinion", "body_b": "Gear", "ratio": rho_1,
// "efficiency": eta, "backlash": 0}, {"name": "rack", "body_a": "Gear", "body_b": "Load",
// "pitch_radius_a": r_d}]; runs since rung U.4 (off RED).
/// Q.0's row 13, "a two-gear hoist" (rung Q.2's `gear_hoist`, rung U.1:
/// `coupling_hoist`, a convergence and an energy case): `Pinion`, a hinge
/// driven by a motor held at its `torque_limit` T (its line's torque above
/// the limit over the whole run, held, so the torque is T: `solver.rs`'s
/// motor, "past the limit it is the limit"), drives `Gear` through `spur`
/// (`rho_1`, a reduction, efficiency eta < 1), and `Gear` lifts `Load`, m, on a
/// vertical slide through `rack` (its drum's pitch radius `r_d`, an ideal
/// mesh).  Lifting, the power goes from the pinion to the load, so the
/// spur's loss is c `rho_1` `lam_1` on the pinion (c = 1 / eta - 1): with every
/// inertia carried to the pinion,
///
///   T = `I_a` alpha + (`rho_1` / eta) (`I_b` `rho_1` alpha + `r_d` m (g + `r_d` `rho_1` alpha)),
///
///   alpha = (T - `rho_1` m g `r_d` / eta) / (`I_a` + `rho_1`^2 (`I_b` + m `r_d`^2) / eta),
///
/// **a constant acceleration**, the load's a = `r_d` `rho_1` alpha (0.70014
/// m/s^2 at the scene's numbers; the loss divides the load's inertia and
/// weight by eta).  From rest, at T the end:
///
/// - the load's lift a T^2 / 2 and the pinion's turn alpha T^2 / 2;
/// - the spur's loss to T, c `rho_1` `lam_1` theta(T), `lam_1` = `I_b` `rho_1` alpha +
///   `r_d` m (g + a) the spur's torque on the gear (constant), booked in
///   the energy record's `slide` (U.0's section 6).
///
/// The step.  The acceleration is constant, so backward Euler's rates are
/// exact and each position's error is exactly its acceleration times h T /
/// 2 (the capstan's form, D = 0); the loss is a constant force times the
/// pinion's turn, the same.  Each is held to twice it.  The energy tier
/// holds `slide` to the loss's booking at every frame.  U.1's check: the
/// lift's errors 8.752e-05, 4.376e-05, 2.188e-05 m, ratios 2.  Red until
/// the coupling's loss ran (rung U.4 took it off `RED`).
struct CouplingHoist;

impl CouplingHoist {
    /// (`rho_1`, `r_d`, c, alpha, a, `lam_1`, T).
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn setting(scene: &Json) -> (f64, f64, f64, f64, f64, f64, f64) {
        let spur = Coupling::named(scene, "spur").joins("Pinion", "Gear");
        let rack = Coupling::named(scene, "rack").joins("Gear", "Load");
        assert!(
            spur.efficiency < 1.0 && spur.backlash <= 0.0,
            "the spur loses, no backlash"
        );
        assert!(
            rack.efficiency >= 1.0 && rack.backlash <= 0.0,
            "the rack is ideal"
        );
        let (rho, rd) = (spur.rho, rack.rho);
        assert!(rho * rd > 0.0, "the motor's positive torque lifts");
        let (rho, rd, c, eta) = (rho.abs(), rd.abs(), spur.loss(), spur.efficiency);
        let (m, g) = lifted(scene, "Load");
        let (ts, w0, limit) = motor_line(scene, "Pinion");
        let tq = limit.expect("the motor at its torque_limit");
        let (ia, ib) = (hinge_inertia(scene, "Pinion"), hinge_inertia(scene, "Gear"));
        let alpha = (tq - rho * m * g * rd / eta) / (ia + rho * rho * (ib + m * rd * rd) / eta);
        assert!(alpha > 0.0, "the motor lifts the load");
        let t = num(path(scene, &["scenario", "duration"]));
        assert!(
            ts * (1.0 - alpha * t / w0) > tq,
            "the line's torque above the limit to the end"
        );
        let a = rd * rho * alpha;
        (rho, rd, c, alpha, a, ib * rho * alpha + rd * m * (g + a), t)
    }
}

impl Case for CouplingHoist {
    fn name(&self) -> &'static str {
        "coupling_hoist"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Convergence, Tier::Energy]
    }
    fn dissipations(&self) -> &'static [&'static str] {
        &["slide"]
    }
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let (rho, _, c, alpha, a, lam, t) = Self::setting(scene);
        vec![
            Expected {
                quantity: "load's lift, a T^2 / 2 (m)",
                value: a * t * t / 2.0,
                tol: a * h * t,
            },
            Expected {
                quantity: "pinion's turn, alpha T^2 / 2 (rad)",
                value: alpha * t * t / 2.0,
                tol: alpha * h * t,
            },
            Expected {
                quantity: "spur's loss to T, c rho_1 lam_1 alpha T^2 / 2 (J)",
                value: c * rho * lam * alpha * t * t / 2.0,
                tol: c * rho * lam * alpha * h * t,
            },
        ]
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        vec![
            *out.run.dof("q", "Load").last().unwrap(),
            *out.run.dof("q", "Pinion").last().unwrap(),
            *ecol(&out.run, "slide").last().unwrap(),
        ]
    }
    /// The spur's loss row's work at t (rung U.4's pass line: the energy tier
    /// holds `slide` to it): c `rho_1` `lam_1` times the pinion's turn, which
    /// under a constant acceleration backward Euler gives exactly, its rates
    /// exact, alpha t (t + h) / 2 (the sum of h alpha `t_k` over the steps).
    /// The tolerance is the solve's: the slip row's residual and each
    /// balance's under `newton_tol`, a force of that size on the loss
    /// carried through the spur and the rack, (1 + c `rho_1` (1 + `r_d`))
    /// `newton_tol` over the turn, and the record's rounding, 8 eps of it.
    fn slide_work(&self, scene: &Json, h: f64, t: f64) -> Option<(f64, f64)> {
        let (rho, rd, c, alpha, _, lam, _) = Self::setting(scene);
        let turn = alpha * t * (t + h) / 2.0;
        let want = c * rho * lam * turn;
        let tol =
            (1.0 + c * rho * (1.0 + rd)) * newton_tol_of(scene) * turn + 8.0 * f64::EPSILON * want;
        Some((want, tol.max(f64::MIN_POSITIVE)))
    }
}

// tendons.couplings[] = [{"name": "worm", "body_a": "Worm", "body_b": "Wheel", "ratio": rho,
// "efficiency": eta}, {"name": "rack", "body_a": "Wheel", "body_b": "Load", "pitch_radius_a":
// r_d}], eta < 1/2 making it self-locking; runs since rung U.4 (off RED).
/// Q.0's row 15, "a worm drive that will not back-drive" (rung Q.2's
/// `worm_hold`, rung U.1: `coupling_worm`, a static case): `Worm`, a hinge
/// with a motor (stall torque `T_s`, no-load speed `w0`, its duty u on, then
/// 0), drives `Wheel` through `worm` (rho, a 32-tooth wheel's 1/32, efficiency
/// eta = 0.4), and `Wheel` lifts `Load`, m, through `rack` (`r_d`, ideal).  The
/// load's moment at the wheel is `M_d` = m g `r_d`.
///
/// - Lifting, steady: the worm's torque is `M_w` = rho `M_d` / eta, its speed on
///   the motor's line w = `w0` (1 - `M_w` / (`T_s` |u|)), the load lifting at
///   `r_d` rho w.
/// - Motor off: the load would drive the wheel, and the share reaching the
///   worm is 2 - 1 / eta = -0.5: not positive, so the mesh's loss holds the
///   load with the worm free (U.0's section 5: c = 1.5, the friction's bound
///   c rho lam covers the transmitted rho lam).  **The wheel's drift is 0,
///   the load's speed 0, the worm's motor torque 0** (at rest the line
///   gives none, and a brake is not what holds it: lowering would take
///   rho `M_d` (1 / eta - 2) on the worm).
///
/// Two guards from the scene: eta < 1/2 (else the case is not this
/// mechanism), and `I_w` > (c - 1) rho^2 (`I_wheel` + m `r_d`^2): U.0's verify's
/// note 2, with c > 1 a worm coasting forward with its motor off has a
/// second solution (the load driving it, Painleve's) when its inertia is
/// under that; above it the coast-down is unique and ends in the lock.
///
/// Static.  The lift is read half way through the duty's on-stretch, the
/// hold over the hold's second half.  The lift's approach is the motor's
/// time constant tau = M `w0` / (`T_s` |u|), M = `I_w` + rho^2 (`I_wheel` + m
/// `r_d`^2) / eta; the speed it leaves at the read, w (1 + h / tau)^-n, is
/// asserted under a tenth of the speed's tolerance.  Tolerances: the static
/// tier's `newton_tol` (a force on the load) carried onto each quantity,
/// its moment `r_d` `newton_tol` at the wheel, rho / eta of it at the worm,
/// that over the line's slope `T_s` |u| / `w0` in the worm's speed; the hold's
/// drift the turn that moment makes over the half, `r_d` `newton_tol` T^2 /
/// (`I_wheel` + m `r_d`^2), the load's speed `newton_tol` T / m.  Red until the
/// coupling's loss ran (rung U.4 took it off `RED`).
struct CouplingWorm;

/// The worm's numbers, read from the scene.
struct Worm {
    c: Coupling,
    rd: f64,
    m: f64,
    g: f64,
    /// `T_s` |u| while on, and the line's `w0`.
    torque: f64,
    w0: f64,
    /// When the duty turns to 0, and the run's end.
    off: f64,
    end: f64,
}

impl Worm {
    #[expect(
        clippy::float_cmp,
        clippy::many_single_char_names,
        reason = "a duty table's rows read as written, compared as the same numbers; the \
                  derivation's quantities, named as in the doc"
    )]
    fn of(scene: &Json) -> Worm {
        let c = Coupling::named(scene, "worm").joins("Worm", "Wheel");
        let rack = Coupling::named(scene, "rack").joins("Wheel", "Load");
        assert!(
            rack.efficiency >= 1.0 && rack.backlash <= 0.0 && c.backlash <= 0.0,
            "the rack ideal, no backlash"
        );
        assert!(c.rho * rack.rho > 0.0, "the motor's positive duty lifts");
        let drives = arr(path(scene, &["drives"]));
        assert_eq!(drives.len(), 1, "one drive, the worm's motor");
        let d = &drives[0];
        assert_eq!((st(d, "body"), st(d, "type")), ("Worm", "motor"));
        let duty: Vec<(f64, f64)> = arr(path(d, &["duty"]))
            .iter()
            .map(|r| {
                let r = common::nums(r);
                (r[0], r[1])
            })
            .collect();
        let u = duty[0].1;
        let on = duty.iter().take_while(|r| r.1 == u).count();
        assert!(
            u > 0.0 && on >= 2 && duty[on..].iter().all(|r| r.1 == 0.0),
            "the duty on at u > 0, then off"
        );
        let (m, g) = lifted(scene, "Load");
        Worm {
            c,
            rd: rack.rho.abs(),
            m,
            g,
            torque: num(path(d, &["stall_torque"])) * u,
            w0: num(path(d, &["noload_speed"])),
            off: duty[on].0,
            end: num(path(scene, &["scenario", "duration"])),
        }
    }

    /// The wheel's side's inertia, `I_wheel` + m `r_d`^2.
    fn wheel_side(&self, scene: &Json) -> f64 {
        hinge_inertia(scene, "Wheel") + self.m * self.rd * self.rd
    }

    /// (`M_w`, w) lifting.
    fn lifting(&self) -> (f64, f64) {
        let m_w = self.c.rho.abs() * self.m * self.g * self.rd / self.c.efficiency;
        let w = self.w0 * (1.0 - m_w / self.torque);
        assert!(w > 0.0, "the motor lifts the load");
        (m_w, w)
    }

    /// The times read: the lift (half way through the on-stretch) and the
    /// hold's second half's start.
    fn times(&self) -> (f64, f64) {
        (self.off / 2.0, self.off + (self.end - self.off) / 2.0)
    }
}

impl Case for CouplingWorm {
    fn name(&self) -> &'static str {
        "coupling_worm"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Static]
    }
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let wo = Worm::of(scene);
        let (rho, eta, c) = (wo.c.rho.abs(), wo.c.efficiency, wo.c.loss());
        assert!(
            eta < 0.5 && wo.c.back_share() < 0.0,
            "the back-drive criterion eta < 1/2: eta = {eta}, 2 - 1 / eta = {}",
            wo.c.back_share()
        );
        let (i_w, side) = (hinge_inertia(scene, "Worm"), wo.wheel_side(scene));
        assert!(
            i_w > (c - 1.0) * rho * rho * side,
            "the worm's inertia {i_w} over (c - 1) rho^2 (I_wheel + m r_d^2) = {}: one coast-down",
            (c - 1.0) * rho * rho * side
        );
        let tol = newton_tol_of(scene);
        let (m_w, w) = wo.lifting();
        let torque_tol = wo.rd * tol * rho / eta;
        let speed_tol = torque_tol * wo.w0 / wo.torque;
        let (lift, hold) = wo.times();
        let tau = (i_w + rho * rho * side / eta) * wo.w0 / wo.torque;
        let (_, unsettled) = approach(tau, lift, h);
        assert!(
            w * unsettled < speed_tol / 10.0,
            "the lift has settled at {lift} s: {} rad/s left",
            w * unsettled
        );
        let span = wo.end - hold;
        vec![
            Expected {
                quantity: "worm's speed lifting, w0 (1 - M_w / T_s) (rad/s)",
                value: w,
                tol: speed_tol,
            },
            Expected {
                quantity: "worm's torque lifting, rho M_d / eta (N m)",
                value: m_w,
                tol: torque_tol,
            },
            Expected {
                quantity: "load's lift speed, r_d rho w (m/s)",
                value: wo.rd * rho * w,
                tol: wo.rd * rho * speed_tol + h * tol / wo.m,
            },
            Expected {
                quantity: "wheel's drift motor off, 0 since 2 - 1 / eta < 0 (rad)",
                value: 0.0,
                tol: wo.rd * tol * span * span / side,
            },
            Expected {
                quantity: "load's speed motor off, held (m/s)",
                value: 0.0,
                tol: tol * span / wo.m,
            },
            Expected {
                quantity: "worm's motor torque motor off, held by the mesh (N m)",
                value: 0.0,
                tol: torque_tol,
            },
        ]
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let sc = &out.run.scene;
        let wo = Worm::of(sc);
        let (lift, hold) = wo.times();
        let rate = out.run.rate();
        let (i, j) = (frame_at(out, lift), frame_at(out, hold));
        let last = out.run.t.len() - 1;
        let (worm, wheel, load) = (
            out.run.dof("q", "Worm"),
            out.run.dof("q", "Wheel"),
            out.run.dof("q", "Load"),
        );
        let (shape, torque) = &out.traj["motor_torque"];
        let k = body_index(sc, "Worm");
        vec![
            (worm[i + 1] - worm[i - 1]) * rate / 2.0,
            torque[i * shape[1] + k],
            (load[i + 1] - load[i - 1]) * rate / 2.0,
            wheel[last] - wheel[j],
            *out.run.dof("v", "Load").last().unwrap(),
            torque[last * shape[1] + k],
        ]
    }
}

// tendons.couplings[] = {"name": "rack", "body_a": "Pinion", "body_b": "Load", "pitch_radius_a":
// r, "efficiency": eta}, 1/2 < eta < 1; runs since rung U.4 (off RED).
/// A load that back-drives its gear (rung U.1, `coupling_backdrive`, a
/// convergence case): `Load`, m, on a vertical slide, meshes through
/// `rack` (pitch radius r, efficiency eta = 0.7) with `Pinion`, a free hinge
/// of inertia `I_a`, and falls from rest.  The power goes from the load to
/// the pinion, so of the torque r |lam| the mesh puts on the pinion its
/// loss takes c r |lam| (U.0's section 5): the pinion gets (2 - 1 / eta) of
/// it, `I_a` theta'' = (2 - 1 / eta) r |lam|, while the load's m a = m g -
/// |lam| and a = r theta''.  So the load **lowers at**
///
///   a = m g / (m + `I_a` / ((2 - 1 / eta) r^2)),
///
/// a constant acceleration, the pinion's inertia seen at the load divided
/// by the back share 2 - 1 / eta (0.5714 here; 5.7706 m/s^2 against the
/// ideal mesh's 7.0071).  At eta <= 1/2 the share is not positive and the
/// load holds (`coupling_worm`); the derivation asserts 1/2 < eta < 1.
/// From rest, at T the end:
///
/// - the load's fall a T^2 / 2;
/// - the mesh's loss to T, c |lam| a T^2 / 2 (the friction c r |lam| on the
///   pinion over its turn, the fall over r), |lam| = m (g - a), booked in
///   `slide`.
///
/// The step: a constant acceleration, the error exactly a h T / 2 and c
/// |lam| a h T / 2 (D = 0), each held to twice it.  With c < 1 the step's
/// branch is unique (U.0's verify's note 2 needs c > 1).  U.1's check: the
/// fall's errors 4.328e-04, 2.164e-04, 1.082e-04 m, ratios 2.  Red until the
/// coupling's loss ran (rung U.4 took it off `RED`).
struct CouplingBackdrive;

impl CouplingBackdrive {
    /// (a, c |lam|, T).
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn setting(scene: &Json) -> (f64, f64, f64) {
        let c = Coupling::named(scene, "rack").joins("Pinion", "Load");
        let share = c.back_share();
        assert!(
            share > 0.0 && c.efficiency < 1.0 && c.backlash <= 0.0,
            "1/2 < eta < 1, no backlash: it back-drives, with a loss"
        );
        let (m, g) = lifted(scene, "Load");
        let r = c.rho.abs();
        let a = m * g / (m + hinge_inertia(scene, "Pinion") / (share * r * r));
        (
            a,
            c.loss() * m * (g - a),
            num(path(scene, &["scenario", "duration"])),
        )
    }
}

impl Case for CouplingBackdrive {
    fn name(&self) -> &'static str {
        "coupling_backdrive"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Convergence]
    }
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let (a, loss, t) = Self::setting(scene);
        vec![
            Expected {
                quantity: "load's fall, a T^2 / 2, a with the back share 2 - 1 / eta (m)",
                value: a * t * t / 2.0,
                tol: a * h * t,
            },
            Expected {
                quantity: "mesh's loss to T, c |lam| a T^2 / 2 (J)",
                value: loss * a * t * t / 2.0,
                tol: loss * a * h * t,
            },
        ]
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        vec![
            -*out.run.dof("q", "Load").last().unwrap(),
            *ecol(&out.run, "slide").last().unwrap(),
        ]
    }
}

// tendons.couplings[] = [{"name": "first", "body_a": "A", "body_b": "B", "ratio": rho_1,
// "efficiency": eta_1}, {"name": "second", "body_a": "B", "body_b": "C", "pitch_radius_a": r_B,
// "pitch_radius_b": r_C, "efficiency": eta_2}]; runs since rung U.4 (off RED).
/// A train of three gears (rung U.1, `coupling_train`, a convergence case:
/// goal-v1.12.0's item 3, "a gear train of three"): `A`, a hinge with a
/// motor on its line (k = `T_s` / `w0`), drives `B` through `first` (`rho_1`,
/// typed, `eta_1`), and `B` drives `C` through `second` (`rho_2` = -`r_B` / `r_C`, an
/// external mesh, derived from the pitch radii: ruling 2 (a)); `C` carries
/// a drag `M_f`.  The power flows A to B to C, so each stage's loss is on
/// its driver: with |`lam_2`| = `I_C` |`alpha_C`| + `M_f` and |`lam_1`| = `I_B` |`alpha_B`| +
/// |`rho_2`| |`lam_2`| / `eta_2`,
///
///   M `alpha_A` = `T_s` - k `w_A` - |`rho_1` `rho_2`| `M_f` / (`eta_1` `eta_2`),
///   M = `I_A` + `rho_1`^2 `I_B` / `eta_1` + (`rho_1` `rho_2`)^2 `I_C` / (`eta_1` `eta_2`),
///
/// each inertia carried to A through the stages before it with their
/// efficiencies (the textbook's train value and train efficiency, the
/// product of the stages' ratios and of their efficiencies, here with
/// the inertias that make it a transient).  From rest A approaches
/// `w_ss` = (`T_s` - |`rho_1` `rho_2`| `M_f` / (`eta_1` `eta_2`)) / k at tau = M / k
/// ([`approach`]); at T, the end:
///
/// - **the output speed, |`rho_1` `rho_2`| `w_A`(T)**: C's speed, the product of
///   the ratios times the input's;
/// - the input torque, A's motor, `T_s` - k `w_A`(T);
/// - **the output torque, the product of the efficiencies**: the torque
///   the train delivers to C (`second`'s `lam_2`), `eta_1` `eta_2` (`T_A` - (`I_A` +
///   `rho_1`^2 `I_B` / `eta_1`) `alpha_A`) / |`rho_1` `rho_2`|, the input torque less
///   what A and B take to accelerate, times `eta_1` `eta_2` over the train's
///   value (equal to `I_C` |`alpha_C`| + `M_f`, C's own balance; in steady running
///   `M_f` = `eta_1` `eta_2` `T_A` / |`rho_1` `rho_2`|).
///
/// The step: as the rack's ([`CouplingRack`]), backward Euler's answer
/// is the same closed form in (1 + h / tau)^-(T / h), each held to twice
/// its error at the step, the ratio predicted first order
/// ([`first_order`]; D h / C of order h / tau, 0.0084 here).  U.1's check:
/// C's speed's errors -3.451e-02, -1.727e-02, -8.637e-03 rad/s, ratios
/// 1.9986, 1.9993.  The mesh torque is `second`'s own multiplier on C,
/// `tendon.npz`'s `coupling_force` (rung U.5, goal-v1.12.0's item 4), at
/// the last frame: U.4 read it through A's balance, an affine function of
/// A's torque that measured nothing of `second`'s own row (U.4 attempt 1's
/// verifier's note 3); read from the column, it is the row's multiplier,
/// held to the same closed form at the same tolerance (U.5: errors
/// 1.155e-5, 5.778e-6, 2.890e-6 N m against 2.310e-5, 1.156e-5,
/// 5.780e-6).  Red until the coupling's loss ran (rung U.4 took it off
/// `RED`).
struct CouplingTrain;

/// The train's numbers: |`rho_1` `rho_2`|, `eta_1`, (`I_A`, `I_B`), `rho_1`, k,
/// `w_ss`, tau, T.
struct Train {
    p: f64,
    eta1: f64,
    eta2: f64,
    i_a: f64,
    i_b: f64,
    rho1: f64,
    ts: f64,
    k: f64,
    w_ss: f64,
    tau: f64,
    t: f64,
}

impl Train {
    fn of(scene: &Json) -> Train {
        let first = Coupling::named(scene, "first").joins("A", "B");
        let second = Coupling::named(scene, "second").joins("B", "C");
        assert!(
            first.backlash <= 0.0 && second.backlash <= 0.0,
            "no backlash"
        );
        let joints = arr(path(scene, &["tendons", "joints"]));
        assert_eq!(joints.len(), 1, "C's drag");
        assert_eq!(st(&joints[0], "body"), "C");
        let m_f = num(path(&joints[0], &["drag"]));
        let (ts, w0, limit) = motor_line(scene, "A");
        assert!(limit.is_none(), "the motor on its line, no limit");
        let (e1, e2) = (first.efficiency, second.efficiency);
        let (rho1, p) = (first.rho, (first.rho * second.rho).abs());
        let (i_a, i_b, i_c) = (
            hinge_inertia(scene, "A"),
            hinge_inertia(scene, "B"),
            hinge_inertia(scene, "C"),
        );
        let k = ts / w0;
        let mm = i_a + rho1 * rho1 * i_b / e1 + p * p * i_c / (e1 * e2);
        let w_ss = (ts - p * m_f / (e1 * e2)) / k;
        assert!(w_ss > 0.0, "the motor turns the train against C's drag");
        Train {
            p,
            eta1: e1,
            eta2: e2,
            i_a,
            i_b,
            rho1,
            ts,
            k,
            w_ss,
            tau: mm / k,
            t: num(path(scene, &["scenario", "duration"])),
        }
    }

    /// (C's speed, A's torque, C's mesh torque) at T, the share left of the
    /// approach `share` (the continuous one or backward Euler's).
    fn at(&self, share: f64) -> [f64; 3] {
        let w_a = self.w_ss * (1.0 - share);
        let alpha = self.w_ss / self.tau * share;
        let t_a = self.ts - self.k * w_a;
        let m_in = self.i_a + self.rho1 * self.rho1 * self.i_b / self.eta1;
        [
            self.p * w_a,
            t_a,
            self.eta1 * self.eta2 * (t_a - m_in * alpha) / self.p,
        ]
    }
}

impl Case for CouplingTrain {
    fn name(&self) -> &'static str {
        "coupling_train"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Convergence]
    }
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let tr = Train::of(scene);
        let err = |k: usize, h: f64| {
            let (e, d) = approach(tr.tau, tr.t, h);
            tr.at(d)[k] - tr.at(e)[k]
        };
        let names = [
            "C's speed at T, |rho_1 rho_2| w_A (rad/s)",
            "A's motor torque at T, T_s - k w_A (N m)",
            "C's mesh torque at T, eta_1 eta_2 (T_A - M_in alpha_A) / |rho_1 rho_2| (N m)",
        ];
        let (e, _) = approach(tr.tau, tr.t, h);
        let value = tr.at(e);
        (0..3)
            .map(|k| {
                first_order(names[k], |h| err(k, h), h);
                Expected {
                    quantity: names[k],
                    value: value[k],
                    tol: 2.0 * err(k, h).abs(),
                }
            })
            .collect()
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let sc = &out.run.scene;
        let (shape, torque) = &out.traj["motor_torque"];
        let t_a = torque[(shape[0] - 1) * shape[1] + body_index(sc, "A")];
        // C's mesh torque, the second coupling's own multiplier on C (rung U.5)
        let mesh = *coupling_force(out, "second").last().unwrap();
        vec![out.run.dof("v", "C").last().unwrap().abs(), t_a, mesh.abs()]
    }
}

// -- the closed loop (rung Q.3, 1.11.0: red, each case waiting for the closed loop; rung W.1,
// 1.13.0: in goal-v1.13.0's fields and W.0's derivation; rung W.3: green but the crank-slider) ---

// goal-v1.13.0's fields (its item 3; rung W.1 rewrote Q.0's proposal of goal-v1.11.0's item 4 into
// them, under the owner's rulings of 2026-11-30 and W.0's derivation):
//
//   "tendons": {"pins":  [{"name": N, "body_a": A, "point_a": [x, y, z], "body_b": B,
//                          "point_b": [x, y, z], "axis": n}],
//               "slots": [{"name": N, "body_a": A, "point_a": p, "body_b": B, "line_point": q,
//                          "line_dir": d, "axis": n}]}
//
// - a pin makes `body_a`'s `point_a` and `body_b`'s `point_b` (each in its body's frame) one point
//   in the plane normal to `axis` (declared in `body_a`'s frame, W.0's finding F3): two rows
//   between two bodies of the tree, which turn about it freely (the loop joint of Featherstone's
//   chapter 8, the tree a spanning tree of the linkage and the pin its cut joint, the maker's
//   choice; MuJoCo's `connect` less the row out of the plane).  A planar linkage's third row is
//   zero at every pose (W.0-derive's section 5: every hinge about the axis, every slide normal
//   to it), so it is never formed; a spatial loop is refused by name (the owner's ruling 7 (a));
// - the scene's pose closes every pin (its two points one in the world, within `eps_p` =
//   [`PIN_PRECISION`] for the reader, refused beyond and never snapped: ruling 4 (a) with (i)),
//   as a cord's laid route is the scene's: a pin is not an assembly step, and each case below
//   holds its pins closed at the pose within [`PIN_CLOSED`] ([`loop_pins`]) so its closed form
//   starts where the scene does;
// - a slot holds `body_a`'s `point_a` on the line through `body_b`'s `line_point` along
//   `line_dir` (both in `body_b`'s frame): one row, normal to the line and to `axis`.  No case
//   here needs one (the scissor's top platform is left out, its height read at the top arm's
//   end, where the load is; the crank-slider's slider is a slide of the tree, the pin closing
//   its rod to it).
//
// Every linkage below lies in one plane, each hinge turning about its pins' axis, and each case
// reads its angles and heights in the loop's own frame ([`Plane`]: the axis, a line of the
// mechanism, their cross product), so its derivation is the same under the invariance motion
// (`the_loop_cases_derive_the_same_moved`).  Each case holds its read poses off the dead
// points W.0's measure finds (sigma_free over `sqrt(eps_p / L)`, [`singular_bound`]) where a
// closed form gives it.  Since rung W.2 the reader reads `pins` and `slots`; since rung W.3 the
// step holds their rows (`involve_tendon::loops`), and the five cases run green, the
// crank-slider's reaction read from tendon.npz's `pin_force` (rung W.3's second attempt, the
// owner's ruling: the column goal-v1.13.0's item 5 names, written with the rows); its first
// order through two turns is held in process too, by `crates/tendon/tests/crank_slider.rs`.

/// How far apart a pin's two points may lie at the scene's pose (m): the
/// scenes' coordinates are written to 17 digits from their link lengths,
/// so a closed pin's two points agree to a few 1e-17 m on links of a tenth
/// of a metre; 1e-12 m leaves that rounding four orders of room and still
/// catches a pin mis-written by any length a maker could print.
const PIN_CLOSED: f64 = 1e-12;

/// A body's frame origin (its joint) in the world at the pose.
fn origin(scene: &Json, name: &str) -> [f64; 3] {
    body_point(scene, name, [0.0; 3])
}

/// A body's point in its frame, as a world vector from its origin at the pose.
fn arm_of(scene: &Json, name: &str, p: [f64; 3]) -> [f64; 3] {
    sub(body_point(scene, name, p), origin(scene, name))
}

/// A body's point (its frame) in the world at frame `i` of a run: its
/// centre of mass (trajectory.npz's `X`) plus the point's offset from it
/// turned by `Q`.
fn point_at(out: &Out, name: &str, p: [f64; 3], i: usize) -> [f64; 3] {
    let sc = &out.run.scene;
    let b = body_index(sc, name);
    let com = body(sc, name).get("com").map_or([0.0; 3], v3);
    add(
        tv::<3>(&out.traj, "X", i, b),
        qrot(tv::<4>(&out.traj, "Q", i, b), sub(p, com)),
    )
}

/// A body's point as a world vector from its origin at frame `i`.
fn arm_at(out: &Out, name: &str, p: [f64; 3], i: usize) -> [f64; 3] {
    sub(point_at(out, name, p, i), point_at(out, name, [0.0; 3], i))
}

/// The frame at time `t` of a run.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a frame's index, a positive integer"
)]
fn frame_at(out: &Out, t: f64) -> usize {
    (t * out.run.rate()).round() as usize
}

/// The times a table holds still and its value there: each row that
/// repeats the one before it (the end of a hold), where a closed loop
/// whose every coordinate the held drive fixes is at rest, so a force read
/// there is the static one.
fn holds(rows: &[(f64, f64)]) -> Vec<(f64, f64)> {
    rows.windows(2)
        .filter(|w| (w[1].1 - w[0].1).abs() <= 0.0 && w[1].0 > w[0].0)
        .map(|w| w[1])
        .collect()
}

/// A linkage's angles to compare, wrapped to (-pi, pi] as `atan2` gives them.
fn wrap(x: f64) -> f64 {
    let y = x.rem_euclid(2.0 * PI);
    if y > PI { y - 2.0 * PI } else { y }
}

/// How far apart a pin's two points may lie at the scene's pose for the
/// reader (m): goal-v1.13.0's `eps_p`, the owner's ruling 4 (a) with (i), an
/// absolute bound, refused beyond and never snapped (W.0-derive's section
/// 9).  A coordinate typed or exported to six significant digits is
/// rounded by at most half a unit in the sixth, 0.5e-6 of it, so 0.5e-6 m
/// on a maker's mechanism under a metre from the origin; a pin's two points
/// each carry that, so a pin drawn closed is open by at most twice it.  Rung
/// W.2 gave the reader that bound (`validate::PIN_GAP`, `involve limits`'
/// `scene_bounds.PIN_GAP`), and the cases derive from it (W.1's verify,
/// note 5), so the two cannot drift apart.
const PIN_PRECISION: f64 = involve_scene::validate::PIN_GAP.hi;

/// The singular bound `sigma_s` of a loop whose span is `span` (m; the owner's
/// ruling 3 (a), W.0-derive's section 9): near a simple dead point the
/// closure is quadratic in the coordinate's distance alpha from it (the
/// toggle's jaw stands L alpha^2 short of straight), so a pose with L
/// alpha^2 under `eps_p` cannot be told from the dead point at the scene's
/// precision, `alpha_p = sqrt(eps_p / L)`; the constraint Jacobian's least
/// singular value (hinge columns over the span, so dimensionless) falls as
/// alpha there, so its bound is the same expression.  A pose whose free
/// Jacobian's least singular value is under it is where the design check's
/// `singular` WARN falls; every loop case's read poses stand above it.
fn singular_bound(span: f64) -> f64 {
    (PIN_PRECISION / span).sqrt()
}

/// The least singular value of a 2 x 2 matrix whose determinant is `det`
/// and whose Frobenius norm squared is `frob2`: the root of s^2 - frob2 s +
/// det^2 = 0 below the other, s^2 = (frob2 - sqrt(frob2^2 - 4 det^2)) / 2,
/// written so the difference does not cancel: 2 det^2 / (frob2 + sqrt(...)).
fn least_singular2(det: f64, frob2: f64) -> f64 {
    let d2 = det * det;
    (2.0 * d2 / (frob2 + (frob2 * frob2 - 4.0 * d2).max(0.0).sqrt())).sqrt()
}

/// How far the solve's residual moves a drive's force read through a
/// closed loop's multipliers (rung W.3; W.1's verify, question 2): at a
/// hold every free coordinate's momentum row is held within `newton_tol`
/// (N m on a hinge), and by virtual work the drive's force on its
/// coordinate u takes each row's residual times that coordinate's rate per
/// unit rate of u, `dq_i/du` (the loop's influence coefficients, `-J_f^-1
/// J_u`): so the force is held within `newton_tol` times the sum of their
/// sizes, not `newton_tol` alone, which the rows near a dead point
/// multiply (1 / (2 L sin(alpha)) a hinge of the toggle).  `rates` is that
/// sum (rad / m, or a pure number for a hinge drive).
fn through_loop(newton_tol: f64, rates: f64) -> f64 {
    newton_tol * rates
}

/// Each named arm's turn per unit turn of the mechanism's one angle, in its
/// sense (+1 or -1, `lean` of the arm's direction in the loop's plane), less
/// its parent's (0 for a parent that is no arm: the world, a slide), summed
/// in size: the sum of `|dq_i / d theta|` over the arms' own (relative)
/// coordinates of a linkage whose every arm turns by plus or minus theta
/// (the scissor's arms, the toggle's links).  `arms` gives each arm's name
/// and a point of it off its hinge.
fn relative_rates(
    scene: &Json,
    plane: &Plane,
    arms: &[(&str, [f64; 3])],
    lean: fn(f64) -> f64,
) -> f64 {
    let sense = |name: &str| {
        arms.iter()
            .find(|a| a.0 == name)
            .map_or(0.0, |a| lean(plane.angle(arm_of(scene, a.0, a.1))))
    };
    arms.iter()
        .map(|&(name, _)| {
            let parent = body(scene, name)
                .get("parent")
                .and_then(Json::as_str)
                .unwrap_or("");
            (sense(name) - sense(parent)).abs()
        })
        .sum()
}

/// A pin as goal-v1.13.0's reader takes it (item 3; rung W.1): its `name`,
/// `body_a`'s `point_a` and `body_b`'s `point_b` (each in its body's frame)
/// made one point in the plane normal to `axis`, declared in `body_a`'s
/// frame (W.0-derive's finding F3: every `tendons` point and direction is
/// in a body's frame, so the invariance motion moves it with its body and
/// needs no branch of its own).
struct LoopPin {
    name: String,
    body_a: String,
    point_a: [f64; 3],
    body_b: String,
    point_b: [f64; 3],
    /// The axis in the world at the pose, unit.
    axis: [f64; 3],
}

/// A scene's pins (`tendons.pins[]`, each with its `name` and `axis`), each
/// held closed at the pose within
/// [`PIN_CLOSED`] (six orders inside the reader's [`PIN_PRECISION`]) and its
/// axis not zero.
fn loop_pins(scene: &Json) -> Vec<LoopPin> {
    arr(path(scene, &["tendons", "pins"]))
        .iter()
        .map(|p| {
            let (a, b) = (st(p, "body_a"), st(p, "body_b"));
            let (pa, pb) = (v3(path(p, &["point_a"])), v3(path(p, &["point_b"])));
            let name = st(p, "name").to_string();
            let gap = norm(sub(body_point(scene, a, pa), body_point(scene, b, pb)));
            assert!(
                gap <= PIN_CLOSED,
                "the pin {name} is open by {gap} m at the pose"
            );
            let axis = arm_of(scene, a, v3(path(p, &["axis"])));
            assert!(norm(axis) > 0.0, "the pin {name}: an axis, not zero");
            LoopPin {
                name,
                body_a: a.to_string(),
                point_a: pa,
                body_b: b.to_string(),
                point_b: pb,
                axis: scale(1.0 / norm(axis), axis),
            }
        })
        .collect()
}

/// A planar loop's own frame (rung W.1): `n` its pins' axis in the world,
/// `e1` a line of the mechanism (its ground line, its slide's), `e2` = n x
/// e1, so a hinge turning about n turns e1 toward e2 and [`Plane::angle`]
/// measures it.  Q.3's derivations read world x and z (every scene laid in
/// the x-z plane, each hinge about [0, -1, 0]); in the plane's frame they
/// read the same numbers there, and the same under the invariance motion,
/// which every green case's tier runs.
struct Plane {
    n: [f64; 3],
    e1: [f64; 3],
    e2: [f64; 3],
}

impl Plane {
    /// The frame of `pins`' loop with `line` (any length) its first
    /// direction: every pin's axis the first's (a planar loop: a spatial one
    /// is refused, the owner's ruling 7 (a)) and `line` in the plane, each
    /// within roundoff (1e-12, the tolerance Q.3's `planar` held).
    fn of(pins: &[LoopPin], line: [f64; 3]) -> Plane {
        let n = pins[0].axis;
        for p in pins {
            assert!(
                norm(cross(p.axis, n)) <= 1e-12 && dot(p.axis, n) > 0.0,
                "the pin {}'s axis the loop's {n:?}",
                p.name
            );
        }
        let e1 = scale(1.0 / norm(line), line);
        assert!(dot(e1, n).abs() <= 1e-12, "the line {line:?} in the plane");
        Plane {
            n,
            e1,
            e2: cross(n, e1),
        }
    }

    /// The angle of a vector in the plane, from e1 toward e2.
    fn angle(&self, v: [f64; 3]) -> f64 {
        dot(v, self.e2).atan2(dot(v, self.e1))
    }

    /// Each named body a hinge (or driven) about n, in its sense, or a slide
    /// along a direction of the plane: the linkage is planar (W.0-derive's
    /// section 5: then the pin's third row is zero at every pose, which is
    /// why it is two rows), so its closed forms are the plane's.
    fn holds(&self, scene: &Json, names: &[&str]) {
        for name in names {
            let u = axis_of(scene, name);
            if st(body(scene, name), "kind") == "slide" {
                assert!(
                    dot(u, self.n).abs() <= 1e-12,
                    "{name}: a slide in the plane"
                );
            } else {
                assert!(
                    norm(cross(u, self.n)) <= 1e-12 && dot(u, self.n) > 0.0,
                    "{name}: a hinge about the pins' axis {:?}",
                    self.n
                );
            }
        }
    }
}

/// A loop's span L (m; W.0-derive's section 8): the largest distance at the
/// pose from a hinge of the loop's coordinates (the named bodies that turn)
/// to a pin's point, the length its hinge columns are divided by so that
/// both singular measures are dimensionless and compare with
/// [`singular_bound`].
fn loop_span(scene: &Json, names: &[&str], pins: &[LoopPin]) -> f64 {
    names
        .iter()
        .filter(|n| st(body(scene, n), "kind") != "slide")
        .flat_map(|n| {
            let o = origin(scene, n);
            pins.iter()
                .map(move |p| norm(sub(body_point(scene, &p.body_a, p.point_a), o)))
        })
        .fold(0.0, f64::max)
}

/// The range of cos(t) over t in [lo, hi]: its ends', or -1 or 1 where a
/// multiple of pi lies inside.
fn cos_range(lo: f64, hi: f64) -> (f64, f64) {
    let (mut cmin, mut cmax) = (lo.cos().min(hi.cos()), lo.cos().max(hi.cos()));
    let mut k = (lo / PI).ceil();
    while k * PI <= hi {
        if k.rem_euclid(2.0) == 0.0 {
            cmax = 1.0;
        } else {
            cmin = -1.0;
        }
        k += 1.0;
    }
    (cmin, cmax)
}

/// A four-bar's free Jacobian's least singular value over its crank's
/// stroke (W.0-derive's sections 4 and 8, rung W.1): the crank prescribed,
/// the free coordinates the coupler's hinge at B and the rocker's at O4,
/// and the pin's two rows at its point P.  A hinge's column at P is n x
/// (P less its hinge), b and c long, normal to the coupler and to the rocker; over
/// the span L the matrix's determinant is b c sin(mu) / L^2, mu the
/// transmission angle between the coupler and the rocker, and its
/// Frobenius norm squared (b^2 + c^2) / L^2, so its least singular value
/// ([`least_singular2`]) rises with |sin(mu)| and is least where |sin(mu)|
/// is.  With the diagonal f from B to O4, f^2 = a^2 + d^2 - 2 a d cos(t2),
/// cos(mu) = (b^2 + c^2 - f^2) / (2 b c) is monotone in cos(t2), and
/// |sin(mu)| is least at an end of cos(t2)'s range ([`cos_range`]) over the
/// crank's angles `t2s`.  Returns (the least `sigma_free`, the transmission
/// angle there, in rad).
fn four_bar_least_sigma(a: f64, b: f64, c: f64, d: f64, span: f64, t2s: (f64, f64)) -> (f64, f64) {
    let (cmin, cmax) = cos_range(t2s.0, t2s.1);
    [cmin, cmax]
        .map(|ct| {
            let f2 = a * a + d * d - 2.0 * a * d * ct;
            let mu = ((b * b + c * c - f2) / (2.0 * b * c))
                .clamp(-1.0, 1.0)
                .acos();
            let det = b * c * mu.sin() / (span * span);
            (least_singular2(det, (b * b + c * c) / (span * span)), mu)
        })
        .into_iter()
        .fold((f64::INFINITY, 0.0), |m, x| if x.0 < m.0 { x } else { m })
}

/// A four-bar laid in the plane (Q.0's row 17): crank a from the crank's
/// axis O2 to the coupler's hinge, coupler b from there to the pin, rocker
/// c from its axis O4 to the pin, ground d from O2 to O4, all read from
/// the scene: the hinges' positions and the pin's two points.  Every angle
/// in the loop's own [`Plane`], from the ground line O2 -> O4 (rung W.1).
struct FourBarSet {
    a: f64,
    b: f64,
    c: f64,
    d: f64,
    /// The crank's angle at the pose, from the ground line.
    t2_0: f64,
    /// The branch of Freudenstein's root holding the pose: +1 or -1.
    branch: f64,
    /// The crank's table.
    rows: Vec<(f64, f64)>,
    /// The pin's points on the coupler and the rocker (their frames).
    pa: [f64; 3],
    pb: [f64; 3],
    /// The loop's frame, e1 along the ground line.
    plane: Plane,
    /// The loop's span L (m) and its least `sigma_free` over the crank's
    /// table, with the transmission angle there.
    span: f64,
    least: (f64, f64),
}

impl FourBarSet {
    #[expect(
        clippy::many_single_char_names,
        reason = "Freudenstein's link lengths, named as in the doc"
    )]
    fn of(scene: &Json) -> FourBarSet {
        let ps = loop_pins(scene);
        assert_eq!(ps.len(), 1, "one pin closes the loop");
        let (pin, names) = (&ps[0], ["Crank", "Coupler", "Rocker"]);
        assert_eq!(
            (pin.body_a.as_str(), pin.body_b.as_str()),
            ("Coupler", "Rocker")
        );
        let o2 = origin(scene, "Crank");
        let ground = sub(origin(scene, "Rocker"), o2);
        let plane = Plane::of(&ps, ground);
        plane.holds(scene, &names);
        assert_eq!(st(body(scene, "Coupler"), "parent"), "Crank");
        let crank = sub(origin(scene, "Coupler"), o2);
        let (pa, pb) = (pin.point_a, pin.point_b);
        let (a, b, c, d) = (
            norm(crank),
            norm(arm_of(scene, "Coupler", pa)),
            norm(arm_of(scene, "Rocker", pb)),
            norm(ground),
        );
        // Grashof: the shortest link plus the longest at most the other two, the shortest the
        // crank, so the crank turns a full turn (a crank-rocker)
        let mut l = [a, b, c, d];
        l.sort_by(f64::total_cmp);
        assert!(
            l[0] + l[3] <= l[1] + l[2] && (a - l[0]).abs() <= 0.0,
            "a Grashof crank-rocker: {l:?}"
        );
        let (rows, _) = table_rate(scene, "Crank");
        let t2_0 = plane.angle(crank);
        let t4_0 = plane.angle(arm_of(scene, "Rocker", pb));
        let span = loop_span(scene, &names, &ps);
        let turned = rows.iter().map(|r| t2_0 + r.1);
        let t2s = (
            turned.clone().fold(f64::INFINITY, f64::min),
            turned.fold(f64::NEG_INFINITY, f64::max),
        );
        let mut set = FourBarSet {
            a,
            b,
            c,
            d,
            t2_0,
            branch: 1.0,
            rows,
            pa,
            pb,
            plane,
            span,
            least: four_bar_least_sigma(a, b, c, d, span, t2s),
        };
        let plus = set.rocker(t2_0);
        set.branch = -1.0;
        let minus = set.rocker(t2_0);
        assert!(
            (wrap(plus - minus)).abs() > 1e-6,
            "the pose is not at a dead point (its two roots apart)"
        );
        set.branch = if wrap(plus - t4_0).abs() <= 1e-9 {
            1.0
        } else {
            assert!(
                wrap(minus - t4_0).abs() <= 1e-9,
                "the pose's rocker angle {t4_0} is a root of Freudenstein's equation"
            );
            -1.0
        };
        // no toggle within the stroke (W.0-derive's finding F7): the free Jacobian's least
        // singular value over the crank's table above the bound the design check warns under
        assert!(
            set.least.0 > singular_bound(span),
            "the four-bar's crank meets a dead point: sigma_free {} at a transmission angle of \
             {} rad, under sqrt(eps_p / L) = {}",
            set.least.0,
            set.least.1,
            singular_bound(span)
        );
        set
    }

    /// The rocker's angle t4 at the crank's t2: Freudenstein's equation
    /// K1 cos t4 - K2 cos t2 + K3 = cos(t2 - t4), with K1 = d/a, K2 = d/c and
    /// K3 = (a^2 - b^2 + c^2 + d^2)/(2 a c), written P cos t4 + Q sin t4 = R
    /// with P = K1 - cos t2, Q = -sin t2 and R = K2 cos t2 - K3, so that t4 is
    /// atan2(Q, P) plus or minus acos(R / sqrt(P^2 + Q^2)), the sign the
    /// branch's.
    fn rocker(&self, t2: f64) -> f64 {
        let (k1, k2) = (self.d / self.a, self.d / self.c);
        let k3 = (self.a.powi(2) - self.b.powi(2) + self.c.powi(2) + self.d.powi(2))
            / (2.0 * self.a * self.c);
        let (p, q, r) = (k1 - t2.cos(), -t2.sin(), k2 * t2.cos() - k3);
        let cos = r / p.hypot(q);
        assert!(cos.abs() <= 1.0, "the loop closes at the crank's {t2}");
        let t4 = wrap(q.atan2(p) + self.branch * cos.acos());
        let residual = k1 * t4.cos() - k2 * t2.cos() + k3 - (t2 - t4).cos();
        assert!(
            residual.abs() <= 1e-12,
            "Freudenstein's residual {residual}"
        );
        t4
    }

    /// The coupler's angle t3 at the crank's t2 and the rocker's t4: the
    /// loop a e^(i t2) + b e^(i t3) = d + c e^(i t4) solved for its one
    /// unknown direction.
    fn coupler(&self, t2: f64, t4: f64) -> f64 {
        (self.c * t4.sin() - self.a * t2.sin())
            .atan2(self.d + self.c * t4.cos() - self.a * t2.cos())
    }

    /// The three crank turns read, from the pose: a quarter, a half and
    /// three quarters of a turn, each a time on the crank's table.
    fn turns(&self) -> [(f64, f64); 3] {
        [0.5, 1.0, 1.5].map(|k| {
            let turn = k * PI * self.rows[self.rows.len() - 1].1.signum();
            (turn, table_time(&self.rows, turn))
        })
    }
}

// goal-v1.13.0's fields (rung W.1): tendons.pins[] = {"name": "coupler_rocker", "body_a":
// "Coupler", "point_a": the coupler's far end, "body_b": "Rocker", "point_b": the rocker's end,
// "axis": [0, -1, 0]}, the one pin closing the loop the tree (crank, coupler on the crank, rocker
// on the world) leaves open; green since rung W.3.
/// Q.0's row 17 (rung Q.3; rung W.1 to W.0's derivation), "a four-bar
/// linkage": `Crank`, a driven hinge on an angle table (one turn), carries
/// `Coupler` on a hinge at its end; `Rocker`, a hinge on the world, meets
/// the coupler's far end at the pin `coupler_rocker` (two rows normal to
/// its axis, W.0-derive's sections 4 and 5).  The links' lengths a
/// (crank), b (coupler), c (rocker) and d (ground) are read from the scene
/// (the hinges' positions and the pin's points: 0.02, 0.07, 0.05, 0.06), a
/// Grashof crank-rocker.  The rocker's angle t4 at the crank's t2 is the
/// root of Freudenstein's equation
///
///   K1 cos(phi) - K2 cos(psi) + K3 = cos(phi - psi), phi = t4, psi = t2,
///   K1 = d / a, K2 = d / c, K3 = (a^2 - b^2 + c^2 + d^2) / (2 a c),
///
/// (here K1 = 3, K2 = 1.2 and K3 = 0.8 to rounding, as
/// [`FourBarSet::rocker`] evaluates it: W.0-derive's section 6;
/// its verify's minor note 1: the last digit of K3 is the evaluation
/// order's), its branch the one the scene's pose lies on (the "+" root of
/// t4 = atan2(Q, P) +- acos(R / sqrt(P^2 + Q^2)) here: the rocker above the
/// ground line, the loop open, not crossed; the pose's 1.36944 rad is that
/// root at t2 = 0, and the derive holds the other root away from it); the
/// coupler's angle t3 from the loop's closure ([`FourBarSet::coupler`]).
/// Read at the crank turned a quarter, a half and three quarters from the
/// pose (t2 = pi/2, pi, 3 pi/2): the rocker at 1.50481, 2.09440, 2.14831
/// rad and the coupler at 0.44119, 0.66695, 1.08469 rad, each angle in the
/// loop's plane from the ground line, turning as the hinges do.  No toggle
/// within the turn (W.0's F7): the transmission angle mu between the
/// coupler and the rocker stays at or above its least, acos((b^2 + c^2 -
/// (d - a)^2) / (2 b c)) = 34.05 deg at t2 = 0, and the free Jacobian's
/// least singular value over the turn ([`four_bar_least_sigma`]) is 0.2773
/// against `sqrt(eps_p / L)` = 3.42e-3 over the span L = 0.0854 m (the crank's
/// axis to the pin at the pose), which the derive asserts.
///
/// Static (step-free): a kinematic loop, the crank's table fixing every
/// angle and the loop closed at each step's end to the solve's tolerance
/// (W.0-derive's section 4: phi(q1) = 0 within `newton_tol` gam), so the
/// step does not move them; each held within the turn a residual of
/// `newton_tol` makes on the link over the time read, `newton_tol` T^2 /
/// (m l).  Green since rung W.3.
struct FourBar;

impl Case for FourBar {
    fn name(&self) -> &'static str {
        "fourbar"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Static]
    }
    fn derive(&self, scene: &Json, _h: f64) -> Vec<Expected> {
        let s = FourBarSet::of(scene);
        let tol = newton_tol_of(scene);
        let mut rows = Vec::new();
        for (turn, t) in s.turns() {
            let at = s.t2_0 + turn;
            let t2 = wrap(at);
            let t4 = s.rocker(t2);
            rows.push(Expected {
                quantity: label(format!(
                    "rocker's angle at the crank's {at:.4}, Freudenstein's root (rad)"
                )),
                value: t4,
                tol: tol * t * t / (mass(scene, "Rocker") * s.c),
            });
            rows.push(Expected {
                quantity: label(format!(
                    "coupler's angle at the crank's {at:.4}, the loop's closure (rad)"
                )),
                value: wrap(s.coupler(t2, t4)),
                tol: tol * t * t / (mass(scene, "Coupler") * s.b),
            });
        }
        println!(
            "fourbar: span {:.4} m, least sigma_free {:.4} at mu = {:.2} deg, sqrt(eps_p / L) = \
             {:.3e}",
            s.span,
            s.least.0,
            s.least.1.to_degrees(),
            singular_bound(s.span)
        );
        rows
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let s = FourBarSet::of(&out.run.scene);
        s.turns()
            .iter()
            .flat_map(|&(_, t)| {
                let i = frame_at(out, t);
                [
                    s.plane.angle(arm_at(out, "Rocker", s.pb, i)),
                    s.plane.angle(arm_at(out, "Coupler", s.pa, i)),
                ]
            })
            .collect()
    }
}

/// A pin's reaction at frame `i` of a run (rung W.1): the world force the
/// pin applies to its `body_a` (N), its negative on `body_b` (W.0-derive's
/// section 4: `lp_1 t1 + lp_2 t2`, the multipliers on the pin's two rows).
/// Read from tendon.npz's `pin_force`, three columns a pin (x, y, z) in the
/// order of the meta's `pins` then `slots` (as `coupling_force` is read by
/// `couplings`, rung U.5), written since rung W.3 (goal-v1.13.0's item 5).
fn pin_force(out: &Out, name: &str, i: usize) -> [f64; 3] {
    // the array first, so a run that does not write it fails naming it, as [`Out::array`] does
    // trajectory.npz's (`RED`'s third column; the crank-slider waited on it at rung W.3's
    // first attempt)
    let Some(a) = out.run.arrays.get("pin_force") else {
        panic!("tendon.npz has no pin_force")
    };
    // the triples are the meta's `pins` then its `slots`, each entry an object with its `name`
    // (rung W.4; W.3 wrote the names alone)
    let names: Vec<String> = ["pins", "slots"]
        .iter()
        .filter_map(|key| out.run.meta.get(key))
        .flat_map(|list| match list {
            Json::Array(entries) => entries.clone(),
            _ => panic!("meta's loops: {list:?}"),
        })
        .map(|e| match e.get("name") {
            Some(Json::Str(n)) => n.clone(),
            _ => panic!("a loop's entry without its name: {e:?}"),
        })
        .collect();
    let Some(k) = names.iter().position(|n| n == name) else {
        panic!("{name} not in meta's pins or slots: {names:?}")
    };
    [a.at(i, 3 * k), a.at(i, 3 * k + 1), a.at(i, 3 * k + 2)]
}

/// A truncated Taylor series in e, the coefficients of e^0 to e^4: the
/// crank-slider's place and its derivatives to the fourth, exact to
/// rounding, with no finite difference (W.0-derive's section 6 evaluates
/// them the same way, by Taylor-mode arithmetic).
type Jet = [f64; 5];

fn jet_mul(a: Jet, b: Jet) -> Jet {
    std::array::from_fn(|k| (0..=k).map(|i| a[i] * b[k - i]).sum())
}

/// sqrt of a series whose constant is positive: `s_0 = sqrt(a_0)`, `s_k =
/// (a_k - sum of s_j s_(k-j) for j from 1 to k - 1) / (2 s_0)`.
fn jet_sqrt(a: Jet) -> Jet {
    let mut s = [0.0; 5];
    s[0] = a[0].sqrt();
    for k in 1..5 {
        let cross: f64 = (1..k).map(|j| s[j] * s[k - j]).sum();
        s[k] = (a[k] - cross) / (2.0 * s[0]);
    }
    s
}

// goal-v1.13.0's fields (rung W.1): tendons.pins[] = {"name": "rod_slider", "body_a": "Rod",
// "point_a": the rod's far end, "body_b": "Slider", "point_b": its origin, "axis": [0, -1, 0]},
// the pin closing crank, rod and slide; green since rung W.3, its reaction read from tendon.npz's
// pin_force.
/// Q.0's row 18 (rung Q.3; rung W.1 to W.0's derivation and the owner's
/// ruling 5 (a)), "a crank and slider" (a piston): `Crank`, a driven hinge
/// on an angle table (half a turn at the constant rate omega), carries
/// `Rod` on a hinge at its end r from the crank's axis; the rod's far end,
/// l along it, is pinned to `Slider` (the pin `rod_slider`), a slide whose
/// line passes through the crank's axis (an in-line crank-slider, read from
/// the scene: r = 0.015, l = 0.05, omega = pi rad/s, the crank laid along
/// the line at its top dead centre).  The slider's place along its line
/// from the crank's axis at the crank's angle th = omega t is
///
///   x(th) = r cos(th) + sqrt(l^2 - r^2 sin^2(th))
///
/// (the crank's projection on the line plus the rod's), read at th = pi/3,
/// pi/2 and pi: 0.0557830, 0.0476970 and 0.035 m (l - r at the bottom dead
/// centre).  The slider is alone on a frictionless slide, so along its line
/// the pin is the only force on it, and the pin's reaction on the rod along
/// the line is
///
///   R(t) = -`m_s` x''(t),   x^(k)(t) = omega^k d^k x / d th^k
///
/// (`m_s` the slider's mass, 0.05 kg; the derivatives by [`Jet`]), read at
/// th = pi/3 and pi/2: 0.0025929 N and -0.0023279 N (W.0-derive's section
/// 6).
///
/// Convergence, ruling 5 (a): the place is step-free, the crank's table
/// giving its angle at every step end and the pin closing the loop there
/// to the solve's tolerance (`newton_tol` gam), so each `x_n` is exact and
/// its three errors agree within `newton_tol` T^2 / `m_s`
/// ([`Case::step_free_quantity`]); the reaction is the slider's momentum row
/// over those exact places, -`m_s` (`x_n` - 2 `x_(n-1)` + `x_(n-2)`) / h^2,
/// whose error is C h + D h^2 with C = `m_s` x'''(t) and D = -(7/12) `m_s`
/// x''''(t), first order, held within 2 |C| h + `newton_tol` and its ratios
/// within `ORDER_BAND` of 2.  The derive holds that at each read |D h / C| is
/// within a tenth of the band (0.0010 at most here, at th = pi/2) and C h
/// at least a hundred `newton_tol` (the step's error above the solve's: 9.7e-6
/// N at least here),
/// so a read is never at a dead centre (x''' = 0 there, the error second
/// order) nor where x''' changes sign (near 5 pi/6).  And that the step
/// divides the frame interval (W.0's finding F1: `steps_to` ends a frame
/// with a short step otherwise, and a rate over unequal steps carries
/// `(h_1 + h_0) / (2 h_1)`, 25 % of the reaction at the scene's 120 frames/s
/// and 5e-4 s): the scene's step is 1/2400 s, 20, 40 and 80 steps a frame.
/// The free Jacobian (the rod's hinge and the slider) keeps full rank
/// through both dead centres (W.0's section 7): its determinant over the
/// span L is (l / L) cos(psi), psi the rod's angle off the line, cos(psi)
/// at least sqrt(1 - r^2 / l^2) over the stroke, so its least singular value
/// is 0.6984 against `sqrt(eps_p / L)` = 3.92e-3 (L = 0.065 m), which the
/// derive asserts.  Green since rung W.3, its reaction read from
/// tendon.npz's `pin_force` (goal-v1.13.0's item 5, written with the rows
/// by the owner's ruling on W.3's first attempt);
/// `crates/tendon/tests/crank_slider.rs` holds the reaction's ratio in
/// process too, over the scene's two turns.
struct CrankSlider;

/// The crank-slider's setting, read from its scene ([`CrankSlider`]).
struct SliderSet {
    r: f64,
    l: f64,
    /// The crank's rate (rad/s), one straight stretch from 0.
    omega: f64,
    /// The slider's mass.
    m: f64,
    /// The pin's name, its point on the slider, the line's direction, the
    /// crank's axis.
    pin: String,
    p: [f64; 3],
    u: [f64; 3],
    o2: [f64; 3],
    /// The places' reads and the reaction's: (th, time).
    places: [(f64, f64); 3],
    reactions: [(f64, f64); 2],
    /// The span L and the least `sigma_free` over the stroke.
    span: f64,
    least: f64,
}

impl CrankSlider {
    /// The quantity name's head of a place row: what
    /// [`Case::step_free_quantity`] knows a place by.
    const PLACE: &'static str = "slider at the crank's";

    fn setting(scene: &Json) -> SliderSet {
        let ps = loop_pins(scene);
        assert_eq!(ps.len(), 1, "one pin closes the loop");
        let (pin, names) = (&ps[0], ["Crank", "Rod", "Slider"]);
        assert_eq!(
            (pin.body_a.as_str(), pin.body_b.as_str()),
            ("Rod", "Slider")
        );
        let u = axis_of(scene, "Slider");
        let plane = Plane::of(&ps, u);
        plane.holds(scene, &names);
        assert_eq!(st(body(scene, "Rod"), "parent"), "Crank");
        let o2 = origin(scene, "Crank");
        let crank = sub(origin(scene, "Rod"), o2);
        let (r, l) = (norm(crank), norm(arm_of(scene, "Rod", pin.point_a)));
        let to_pin = sub(body_point(scene, "Slider", pin.point_b), o2);
        assert!(
            norm(cross(u, to_pin)) <= 1e-12,
            "the slider's line through the crank's axis (in line, no offset)"
        );
        assert!(
            norm(sub(scale(r, u), crank)) <= 1e-12,
            "the crank laid along the line at its top dead centre (th = 0)"
        );
        let (rows, omega) = table_rate(scene, "Crank");
        assert!(
            rows.len() == 2 && rows[0] == (0.0, 0.0),
            "the crank one straight stretch from rest at 0, so th = omega t"
        );
        let at = |th: f64| (th, table_time(&rows, th));
        let span = loop_span(scene, &names, &ps);
        // the free Jacobian (W.0-derive's section 7): det (l / L) cos(psi), Frobenius^2 (l / L)^2
        // + 1, least where cos(psi)^2 = 1 - (r / l)^2 sin(th)^2 is, at th's largest sin^2 over the
        // table
        let (cmin, cmax) = cos_range(rows[0].1.min(rows[1].1), rows[0].1.max(rows[1].1));
        let cos2 = if cmin <= 0.0 && cmax >= 0.0 {
            0.0
        } else {
            (cmin * cmin).min(cmax * cmax)
        };
        let cos_psi = (1.0 - (r / l).powi(2) * (1.0 - cos2)).sqrt();
        let least = least_singular2(l / span * cos_psi, (l / span).powi(2) + 1.0);
        assert!(
            least > singular_bound(span),
            "the crank-slider's free Jacobian at a dead point: sigma_free {least}, under {}",
            singular_bound(span)
        );
        SliderSet {
            r,
            l,
            omega,
            m: mass(scene, "Slider"),
            pin: pin.name.clone(),
            p: pin.point_b,
            u,
            o2,
            places: [PI / 3.0, PI / 2.0, PI].map(at),
            reactions: [PI / 3.0, PI / 2.0].map(at),
            span,
            least,
        }
    }

    /// The place x(th) and its derivatives in th to the fourth: x^(k) = k!
    /// times the series' k-th coefficient.
    fn place(r: f64, l: f64, th: f64) -> [f64; 5] {
        let (ct, st) = (th.cos(), th.sin());
        let cos: Jet = [ct, -st, -ct / 2.0, st / 6.0, ct / 24.0];
        let sin: Jet = [st, ct, -st / 2.0, -ct / 6.0, st / 24.0];
        let s2 = jet_mul(sin, sin);
        let mut g: Jet = s2.map(|x| -r * r * x);
        g[0] += l * l;
        let root = jet_sqrt(g);
        let x: Jet = std::array::from_fn(|k| r * cos[k] + root[k]);
        [x[0], x[1], 2.0 * x[2], 6.0 * x[3], 24.0 * x[4]]
    }
}

impl Case for CrankSlider {
    fn name(&self) -> &'static str {
        "crank_slider"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Convergence]
    }
    fn step_free_quantity(&self, quantity: &str) -> bool {
        quantity.starts_with(Self::PLACE)
    }
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let set = Self::setting(scene);
        let tol = newton_tol_of(scene);
        // W.0's finding F1: the step divides the frame interval, so no frame ends on a short step
        let per = 1.0 / (num(path(scene, &["scenario", "output_rate"])) * h);
        assert!(
            (per - per.round()).abs() <= 1e-9 * per,
            "crank_slider: the frame interval is {per} steps of {h} s, not a whole number"
        );
        let mut rows: Vec<Expected> = set
            .places
            .iter()
            .map(|&(th, t)| Expected {
                quantity: label(format!(
                    "{} {th:.4}, r cos(th) + sqrt(l^2 - r^2 sin^2(th)) (m)",
                    Self::PLACE
                )),
                value: Self::place(set.r, set.l, th)[0],
                tol: tol * t * t / set.m,
            })
            .collect();
        for &(th, _) in &set.reactions {
            let x = Self::place(set.r, set.l, th);
            let omega = set.omega;
            let (c, d) = (
                set.m * x[3] * omega.powi(3),
                -7.0 / 12.0 * set.m * x[4] * omega.powi(4),
            );
            assert!(
                (d * h / c).abs() <= ORDER_BAND / 10.0 && (c * h).abs() >= 100.0 * tol,
                "crank_slider: the reaction at {th} is not first order at h = {h}: C h = {}, D h \
                 / C = {}",
                c * h,
                d * h / c
            );
            println!(
                "crank_slider: reaction at th = {th:.4}: C = {c:.6e} N/s, D h / C = {:.5}, C h = \
                 {:.3e} N",
                d * h / c,
                c * h
            );
            rows.push(Expected {
                quantity: label(format!(
                    "pin's reaction along the line at the crank's {th:.4}, -m_s x'' (N)"
                )),
                value: -set.m * x[2] * omega * omega,
                tol: 2.0 * c.abs() * h + tol,
            });
        }
        println!(
            "crank_slider: span {:.4} m, least sigma_free {:.4}, sqrt(eps_p / L) = {:.3e}",
            set.span,
            set.least,
            singular_bound(set.span)
        );
        rows
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let s = Self::setting(&out.run.scene);
        let places = s.places.iter().map(|&(_, t)| {
            dot(
                sub(point_at(out, "Slider", s.p, frame_at(out, t)), s.o2),
                s.u,
            )
        });
        let reactions = s
            .reactions
            .iter()
            .map(|&(_, t)| dot(pin_force(out, &s.pin, frame_at(out, t)), s.u));
        places.chain(reactions).collect()
    }
}

// goal-v1.13.0's fields (rung W.1): tendons.pins[] = {"name": "coupler_rocker", "body_a":
// "Coupler", "point_a": its far end, "body_b": "Rocker", "point_b": the rocker's end, "axis": [0,
// -1, 0]}; green since rung W.3.
/// Q.0's row 19 (rung Q.3; rung W.1 to W.0's derivation), "a parallelogram
/// linkage whose top stays level": a four-bar whose opposite sides are
/// equal, read from the scene (crank = rocker = 0.04, coupler = ground =
/// 0.1) and laid uncrossed (the rocker parallel to the crank at the pose),
/// its loop closed by the pin `coupler_rocker`.  On the parallelogram's
/// branch the coupler translates: its angle stays the one it is laid at at
/// every crank angle, and the rocker turns with the crank, t4 = t2.  Every
/// angle read is in the loop's plane from the crank's laid line (normal to
/// the ground line here, the crank laid at t2 = pi/2): the coupler's laid
/// angle is -pi/2 there and the rocker's turn the crank's, so no quantity is
/// zero (a zero angle's derivation, moved, rounds to a few 1e-17 rad, above
/// the tiers' [`MOVED_DERIVATION`] share of its tolerance: rung W.1's
/// measurement, 3.5e-17 against 1.1e-17).  The branch is held: at a change point (the crank along
/// the ground line, t2 = 0 or pi, all four links on one line) the
/// antiparallelogram's branch meets this one and both of W.0's singular
/// measures fall to zero (as 0.36 sin(t2) near them, W.0-derive's section
/// 6), and the derive holds that the crank's table keeps t2 inside (0, pi)
/// (here pi/4 to 3 pi/4) and, more, that the free Jacobian's least singular
/// value over the table ([`four_bar_least_sigma`], the four-bar's: the
/// transmission angle is the triangle's of b, c and the diagonal, on either
/// branch) stays above the design check's bound: 0.2520 at t2 = pi/4 and 3
/// pi/4 against `sqrt(eps_p / L)` = 3.05e-3 over the span L = 0.1077 m.
/// Read at each row of the table past the first, the crank at pi/4, 5 pi/8
/// and 3 pi/4: the coupler at its laid angle, the rocker at the crank's.
///
/// Static (step-free): kinematic; held as [`FourBar`]'s angles.  Green since
/// rung W.3.
struct Parallelogram;

/// The parallelogram's setting, read from its scene ([`Parallelogram`]).
struct ParallelogramSet {
    /// The pin's points on the coupler and the rocker (their frames).
    pa: [f64; 3],
    pb: [f64; 3],
    /// The coupler's laid angle in the plane, from the crank's laid line;
    /// the crank's angle t2 at the pose, from the ground line.
    laid: f64,
    crank0: f64,
    /// The reads: (the crank's turn from the pose, time).
    reads: Vec<(f64, f64)>,
    plane: Plane,
    /// The coupler's and the rocker's lengths.
    coupler: f64,
    rocker: f64,
    /// The span L and the least `sigma_free` over the table.
    span: f64,
    least: f64,
}

impl Parallelogram {
    fn setting(scene: &Json) -> ParallelogramSet {
        let ps = loop_pins(scene);
        assert_eq!(ps.len(), 1, "one pin closes the loop");
        let (pin, names) = (&ps[0], ["Crank", "Coupler", "Rocker"]);
        assert_eq!(
            (pin.body_a.as_str(), pin.body_b.as_str()),
            ("Coupler", "Rocker")
        );
        let o2 = origin(scene, "Crank");
        let ground = sub(origin(scene, "Rocker"), o2);
        let crank = sub(origin(scene, "Coupler"), o2);
        let plane = Plane::of(&ps, crank);
        plane.holds(scene, &names);
        assert_eq!(st(body(scene, "Coupler"), "parent"), "Crank");
        let (pa, pb) = (pin.point_a, pin.point_b);
        let (coupler, rocker) = (arm_of(scene, "Coupler", pa), arm_of(scene, "Rocker", pb));
        assert!(
            norm(sub(crank, rocker)) <= 1e-12 && norm(sub(coupler, ground)) <= 1e-12,
            "a parallelogram laid uncrossed: the rocker the crank's twin, the coupler the ground's"
        );
        // the crank's angle from the ground line, t2 (the frame's e1 is the crank's laid line)
        let t2_0 = -plane.angle(ground);
        let (rows, _) = table_rate(scene, "Crank");
        let turned: Vec<f64> = rows.iter().map(|r| t2_0 + r.1).collect();
        for t2 in &turned {
            assert!(
                *t2 > 0.0 && *t2 < PI,
                "the crank kept off the change points: {t2} in (0, pi)"
            );
        }
        let span = loop_span(scene, &names, &ps);
        let t2s = (
            turned.iter().copied().fold(f64::INFINITY, f64::min),
            turned.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        );
        let (a, b, c, d) = (norm(crank), norm(coupler), norm(rocker), norm(ground));
        let (least, _) = four_bar_least_sigma(a, b, c, d, span, t2s);
        assert!(
            least > singular_bound(span),
            "the parallelogram's crank near a change point: sigma_free {least}, under {}",
            singular_bound(span)
        );
        ParallelogramSet {
            pa,
            pb,
            laid: plane.angle(coupler),
            crank0: t2_0,
            reads: rows[1..].iter().map(|r| (r.1, r.0)).collect(),
            plane,
            coupler: b,
            rocker: c,
            span,
            least,
        }
    }
}

impl Case for Parallelogram {
    fn name(&self) -> &'static str {
        "parallelogram"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Static]
    }
    fn derive(&self, scene: &Json, _h: f64) -> Vec<Expected> {
        let set = Self::setting(scene);
        let tol = newton_tol_of(scene);
        let mut rows = Vec::new();
        for &(turn, t) in &set.reads {
            let t2 = set.crank0 + turn;
            rows.push(Expected {
                quantity: label(format!(
                    "coupler's angle at the crank's {t2:.4}, its laid angle (rad)"
                )),
                value: set.laid,
                tol: tol * t * t / (mass(scene, "Coupler") * set.coupler),
            });
            rows.push(Expected {
                quantity: label(format!(
                    "rocker's turn at the crank's {t2:.4}, the crank's, t4 = t2 (rad)"
                )),
                value: turn,
                tol: tol * t * t / (mass(scene, "Rocker") * set.rocker),
            });
        }
        println!(
            "parallelogram: span {:.4} m, least sigma_free {:.4}, sqrt(eps_p / L) = {:.3e}",
            set.span,
            set.least,
            singular_bound(set.span)
        );
        rows
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let set = Self::setting(&out.run.scene);
        set.reads
            .iter()
            .flat_map(|&(_, t)| {
                let i = frame_at(out, t);
                [
                    set.plane.angle(arm_at(out, "Coupler", set.pa, i)),
                    set.plane.angle(arm_at(out, "Rocker", set.pb, i)),
                ]
            })
            .collect()
    }
}

/// A scissor lift laid in the plane (Q.0's row 20): n stages of arms L
/// crossing at their middles, the base's fixed arm on the world at the
/// origin O, its crossing arm on `Foot` (the actuator, a driven slide) s0
/// away; W the load at the top.  Heights are read along e2 of the loop's
/// [`Plane`], e1 the foot's line (rung W.1).
struct Scissor {
    n: f64,
    l: f64,
    s0: f64,
    w: f64,
    /// The load's body and point (its frame): the top.
    top: (String, [f64; 3]),
    /// The base's hinge O, from which heights are read.
    base: [f64; 3],
    /// The loop's frame, e1 along the foot's line, e2 up.
    plane: Plane,
    /// The actuator's holds: (time, travel).
    holds: Vec<(f64, f64)>,
    /// The arms' relative turns per unit turn of their angle theta, summed
    /// ([`relative_rates`]).
    rates: f64,
}

impl Scissor {
    fn of(scene: &Json) -> Scissor {
        let ps = loop_pins(scene);
        let u = axis_of(scene, "Foot");
        let plane = Plane::of(&ps, u);
        let arms: Vec<&str> = ps
            .iter()
            .flat_map(|p| [p.body_a.as_str(), p.body_b.as_str()])
            .collect();
        plane.holds(scene, &arms);
        plane.holds(scene, &["Foot"]);
        // each pin joins two arms at their middles: its points L/2 from each arm's hinge, the
        // same L for every arm
        let halves: Vec<f64> = ps
            .iter()
            .flat_map(|p| {
                [
                    norm(arm_of(scene, &p.body_a, p.point_a)),
                    norm(arm_of(scene, &p.body_b, p.point_b)),
                ]
            })
            .collect();
        let half = halves[0];
        assert!(
            halves.iter().all(|x| (x - half).abs() <= 1e-12),
            "every arm crossed at its middle, one length: {halves:?}"
        );
        let o = origin(scene, "ArmA1");
        let to_foot = sub(origin(scene, "Foot"), o);
        assert!(
            norm(cross(u, to_foot)) <= 1e-12,
            "the foot on the base's line"
        );
        let (l, s0) = (2.0 * half, dot(to_foot, u));
        let loads = arr(path(scene, &["scenario", "loads"]));
        assert_eq!(loads.len(), 1, "one load, at the top");
        let top = (
            st(&loads[0], "body").to_string(),
            v3(path(&loads[0], &["point"])),
        );
        let force: Vec<[f64; 3]> = arr(path(&loads[0], &["force"]))
            .iter()
            .map(|r| {
                let r = common::nums(r);
                [r[1], r[2], r[3]]
            })
            .collect();
        assert!(
            force
                .iter()
                .all(|f| norm(sub(*f, force[0])) <= 0.0
                    && norm(cross(*f, plane.e2)) <= 1e-12 * norm(*f)),
            "the load steady and across the base, along the lift's height"
        );
        assert!(
            norm(gravity(scene)) <= 0.0,
            "no gravity: the load the arms carry is W alone"
        );
        let n = f64::from(u32::try_from(ps.len()).expect("a few stages"));
        // each arm leans forward (theta from the foot's line) or back (pi - theta): its
        // direction's cosine's sign in the plane, at the pin's point
        let leaning: Vec<(&str, [f64; 3])> = ps
            .iter()
            .flat_map(|p| {
                [
                    (p.body_a.as_str(), p.point_a),
                    (p.body_b.as_str(), p.point_b),
                ]
            })
            .collect();
        let rates = relative_rates(scene, &plane, &leaning, |a| a.cos().signum());
        let sc = Scissor {
            n,
            l,
            s0,
            w: -dot(force[0], plane.e2),
            base: o,
            plane,
            holds: holds(&angle_rows(scene, "Foot").expect("the actuator's table")),
            top,
            rates,
        };
        assert!(sc.w > 0.0, "the load presses the lift down");
        let laid = sc.height_of(body_point(scene, &sc.top.0, sc.top.1));
        assert!(
            (laid - sc.height(0.0)).abs() <= 1e-12,
            "the load at the top: laid at {laid}, n sqrt(L^2 - s0^2) is {}",
            sc.height(0.0)
        );
        sc
    }

    /// A world point's height over the base, along e2.
    fn height_of(&self, p: [f64; 3]) -> f64 {
        dot(sub(p, self.base), self.plane.e2)
    }

    /// The height at the actuator's travel u: n sqrt(L^2 - s^2), s = s0 + u.
    fn height(&self, u: f64) -> f64 {
        let s = self.s0 + u;
        self.n * (self.l * self.l - s * s).sqrt()
    }

    /// The actuator's force holding W at travel u, by virtual work: W n s /
    /// sqrt(L^2 - s^2), the arms massless.
    fn force(&self, u: f64) -> f64 {
        let s = self.s0 + u;
        self.w * self.n * s / (self.l * self.l - s * s).sqrt()
    }

    /// The arms' relative coordinates' rates per unit travel of the foot,
    /// summed in size: each arm turns by plus or minus theta, s = L cos(theta),
    /// so |d theta / du| = 1 / sqrt(L^2 - s^2), times [`Scissor::rates`].
    fn influence(&self, u: f64) -> f64 {
        let s = self.s0 + u;
        self.rates / (self.l * self.l - s * s).sqrt()
    }
}

// goal-v1.13.0's fields (rung W.1): tendons.pins[] = two pins, one a stage ("stage_1",
// "stage_2"), each joining the stage's two arms at their middles with its axis [0, -1, 0] (the
// arms' ends joined by the tree: each upper arm a hinge on the lower arm of the other side);
// green since rung W.3.
/// Q.0's row 20 (rung Q.3; rung W.1 to W.0's derivation), "a scissor lift":
/// n stages of two arms of length L crossing at their middles; the first
/// stage's arms hinge on the world at O and on `Foot`, a slide on the
/// base's line driven by an angle table (the actuator, in metres), s0 from
/// O; each upper arm hinges on the lower arm's top of the other side, and a
/// pin joins each stage's two arms where they cross (`stage_1`, `stage_2`:
/// two loops, two rows each).  All read from the scene: n = 2 (its pins), L
/// = 0.1 (twice each pin's reach from its arm's hinge), s0 = 0.06.  At the
/// actuator's travel u the span is s = s0 + u and
///
///   the height of the top = n sqrt(L^2 - s^2),
///   the actuator's force = W n s / sqrt(L^2 - s^2)
///
/// (by virtual work: W dH = F ds, the arms massless and no gravity, W = 5 N
/// at the top, its height read along the loop's plane normal to the foot's
/// line).  Read at the table's three holds, u = 0, 0.01 and 0.02 m: 0.16,
/// 0.142829 and 0.12 m; 7.5, 9.80196 and 13.3333 N (W.0-derive's section 6
/// gives the same force from the pins' static multipliers, `J_f^T lam = -Q_f`,
/// to 1e-9 of it: the loop's force path is the virtual work's).  The height
/// falls as the actuator spreads the foot: the lift's whole stroke is the
/// arms' angle, and the force grows as the arms lie down.  The free
/// Jacobian (four hinges, four rows) is least at the last hold, 0.1039
/// against `sqrt(eps_p / L)` = 2.84e-3 over the span L = 0.1237 m (W.0's
/// section 8, by its probe: a 4 x 4 with no closed form; since rung W.3 the
/// derive computes it at each hold's closed pose and asserts the margin,
/// [`scissor_least_sigma`], W.1's verify minor note 4).
///
/// Static (step-free): the drive holds the loop still at each hold, so the
/// force is the static one; the height held as [`CrankSlider`]'s place,
/// the force, read through the pins' multipliers, within `newton_tol` times
/// the arms' rates per unit travel of the foot ([`through_loop`],
/// [`Scissor::influence`]: rung W.3, W.1's verify question 2).  Green since
/// rung W.3.
struct ScissorLift;

impl Case for ScissorLift {
    fn name(&self) -> &'static str {
        "scissor_lift"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Static]
    }
    fn derive(&self, scene: &Json, _h: f64) -> Vec<Expected> {
        let s = Scissor::of(scene);
        let tol = newton_tol_of(scene);
        // the free Jacobian's margin at each hold (rung W.3; W.1's verify, minor note 4): the
        // arms' four hinges against the pins' four rows, the foot given, at the closed pose
        let (least, span) = scissor_least_sigma(scene, &s);
        assert!(
            least > singular_bound(span),
            "scissor_lift: a hold at a dead point: sigma_free {least}, under sqrt(eps_p / L) = {}",
            singular_bound(span)
        );
        println!(
            "scissor_lift: span {span:.4} m, least sigma_free over the holds {least:.4}, \
             sqrt(eps_p / L) = {:.3e}",
            singular_bound(span)
        );
        let m = mass(scene, &s.top.0);
        s.holds
            .iter()
            .flat_map(|&(t, u)| {
                [
                    Expected {
                        quantity: label(format!(
                            "top's height at the actuator's {u:.3} m, n sqrt(L^2 - s^2) (m)"
                        )),
                        value: s.height(u),
                        tol: tol * t * t / m,
                    },
                    Expected {
                        quantity: label(format!(
                            "actuator's force at its {u:.3} m, W n s / sqrt(L^2 - s^2) (N)"
                        )),
                        value: s.force(u),
                        tol: through_loop(tol, s.influence(u)),
                    },
                ]
            })
            .collect()
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let s = Scissor::of(&out.run.scene);
        let drive = out.run.dof("drive", "Foot");
        s.holds
            .iter()
            .flat_map(|&(t, _)| {
                let i = frame_at(out, t);
                [
                    s.height_of(point_at(out, &s.top.0, s.top.1, i)),
                    drive[i].abs(),
                ]
            })
            .collect()
    }
}

/// The least singular value of a symmetric matrix's square root, the
/// least eigenvalue of `a` (n x n, symmetric) by Jacobi's rotations
/// (cyclic, to the off-diagonal's 1e-30 of the trace's square), its root.
#[expect(
    clippy::many_single_char_names,
    clippy::needless_range_loop,
    reason = "Jacobi's rotation, its indices and quantities named as in Golub and Van Loan's 8.5"
)]
fn least_root_eigen(mut a: Vec<Vec<f64>>) -> f64 {
    let n = a.len();
    let trace: f64 = (0..n).map(|i| a[i][i]).sum();
    for _ in 0..100 {
        let off: f64 = (0..n)
            .flat_map(|i| (0..n).filter(move |&j| j != i).map(move |j| (i, j)))
            .map(|(i, j)| a[i][j] * a[i][j])
            .sum();
        if off <= 1e-30 * trace * trace {
            break;
        }
        for p in 0..n {
            for q in p + 1..n {
                if a[p][q] == 0.0 {
                    continue;
                }
                let theta = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
                let t = theta.signum() / (theta.abs() + (theta * theta + 1.0).sqrt());
                let t = if theta == 0.0 { 1.0 } else { t };
                let (c, s) = (1.0 / (t * t + 1.0).sqrt(), t / (t * t + 1.0).sqrt());
                for k in 0..n {
                    let (akp, akq) = (a[k][p], a[k][q]);
                    a[k][p] = c * akp - s * akq;
                    a[k][q] = s * akp + c * akq;
                }
                for k in 0..n {
                    let (apk, aqk) = (a[p][k], a[q][k]);
                    a[p][k] = c * apk - s * aqk;
                    a[q][k] = s * apk + c * aqk;
                }
            }
        }
    }
    (0..n)
        .map(|i| a[i][i])
        .fold(f64::INFINITY, f64::min)
        .max(0.0)
        .sqrt()
}

/// The scissor's free Jacobian's least singular value over its holds, and
/// the span L it is scaled by (rung W.3; W.0-derive's section 8, W.1's
/// verify minor note 4): at each hold the pose with the pins closed
/// ([`closed_pose`]), the pins' rows over the arms' hinges ([`CornerPin`]'s
/// rates, each hinge's column over L), J^T J's least eigenvalue's root
/// ([`least_root_eigen`]).  A 4 x 4 with no closed form, computed so its
/// margin over `sqrt(eps_p / L)` is held rather than cited.
fn scissor_least_sigma(scene: &Json, s: &Scissor) -> (f64, f64) {
    let (names, links) = links(scene);
    let pins = corner_pins(scene, &names, &links);
    let (given, _) = given_motions(scene, &names);
    let arms: Vec<usize> = (0..links.len())
        .filter(|&j| links[j].kind == "hinge" && pins.iter().any(|p| p.coords(&links).contains(&j)))
        .collect();
    let ps = loop_pins(scene);
    let arm_names: Vec<&str> = arms.iter().map(|&j| names[j].as_str()).collect();
    let span = loop_span(scene, &arm_names, &ps);
    let least = s
        .holds
        .iter()
        .map(|&(t, _)| {
            let coords = closed_pose(&links, &pins, &given, &arms, t);
            let j: Vec<Vec<f64>> = pins
                .iter()
                .flat_map(|p| {
                    let cols: Vec<[f64; 3]> = arms
                        .iter()
                        .map(|&f| {
                            let mut e = vec![0.0; links.len()];
                            e[f] = 1.0 / span;
                            p.gap_rate(&links, &coords, &e)
                        })
                        .collect();
                    [0, 1].map(|k| cols.iter().map(|c| dot(p.t[k], *c)).collect::<Vec<f64>>())
                })
                .collect();
            let n = arms.len();
            let a: Vec<Vec<f64>> = (0..n)
                .map(|x| {
                    (0..n)
                        .map(|y| j.iter().map(|r| r[x] * r[y]).sum())
                        .collect()
                })
                .collect();
            least_root_eigen(a)
        })
        .fold(f64::INFINITY, f64::min);
    (least, span)
}

/// A toggle clamp laid in the plane (Q.0's row 21): two links of length L
/// from O to the knee and the knee to the jaw, alpha off the straight line
/// O -> jaw; `F_in` at the knee across the line.  Angles in the loop's
/// [`Plane`], e1 the jaw's line (rung W.1).
struct Toggle {
    l: f64,
    alpha0: f64,
    f_in: f64,
    /// The knee's point on `Link1` (its frame).
    knee: [f64; 3],
    /// The jaw's holds: (time, travel).
    holds: Vec<(f64, f64)>,
    /// The loop's frame and span L.
    plane: Plane,
    span: f64,
    /// The links' relative turns per unit turn of alpha, summed
    /// ([`relative_rates`]).
    rates: f64,
}

impl Toggle {
    fn of(scene: &Json) -> Toggle {
        let ps = loop_pins(scene);
        assert_eq!(ps.len(), 1, "one pin closes the loop, at the jaw");
        let (pin, names) = (&ps[0], ["Link1", "Link2", "Jaw"]);
        assert_eq!((pin.body_a.as_str(), pin.body_b.as_str()), ("Link2", "Jaw"));
        let u = axis_of(scene, "Jaw");
        let plane = Plane::of(&ps, u);
        plane.holds(scene, &names);
        assert_eq!(st(body(scene, "Link2"), "parent"), "Link1");
        let o = origin(scene, "Link1");
        let knee = sub(origin(scene, "Link2"), o);
        let (l, l_2) = (norm(knee), norm(arm_of(scene, "Link2", pin.point_a)));
        assert!((l - l_2).abs() <= 1e-12, "the two links equal: {l}, {l_2}");
        let line = sub(body_point(scene, "Jaw", pin.point_b), o);
        assert!(
            norm(cross(u, line)) <= 1e-12 && dot(u, line) > 0.0,
            "the jaw slides along the line O -> jaw, away from O"
        );
        let loads = arr(path(scene, &["scenario", "loads"]));
        assert_eq!(loads.len(), 1, "one load, the handle's at the knee");
        assert_eq!(st(&loads[0], "body"), "Link1");
        let at = v3(path(&loads[0], &["point"]));
        assert!(
            norm(sub(body_point(scene, "Link1", at), add(o, knee))) <= 1e-12,
            "the handle pushes at the knee"
        );
        let force: Vec<Vec<f64>> = arr(path(&loads[0], &["force"]))
            .iter()
            .map(common::nums)
            .collect();
        let f = [force[0][1], force[0][2], force[0][3]];
        assert!(
            force.iter().all(|r| r[1..] == force[0][1..]),
            "the handle's push steady"
        );
        assert!(
            dot(f, u).abs() <= 1e-12 * norm(f) && dot(f, knee) < 0.0,
            "the push across the line, toward straight"
        );
        assert!(
            norm(gravity(scene)) <= 0.0,
            "no gravity: the links carry the push alone"
        );
        let span = loop_span(scene, &names, &ps);
        // Link1 turns by alpha off the line, Link2 (on it) by -alpha: each link's sense the sign
        // of its angle off the line in the plane
        let rates = relative_rates(
            scene,
            &plane,
            &[("Link1", at), ("Link2", pin.point_a)],
            f64::signum,
        );
        Toggle {
            l,
            alpha0: plane.angle(knee),
            f_in: norm(f),
            knee: at,
            holds: holds(&angle_rows(scene, "Jaw").expect("the jaw's table")),
            plane,
            span,
            rates,
        }
    }

    /// The angle off straight at the jaw's travel u: the jaw at 2 L cos(alpha)
    /// from O, so cos(alpha) = cos(alpha0) + u / (2 L).
    fn alpha(&self, u: f64) -> f64 {
        let c = self.alpha0.cos() + u / (2.0 * self.l);
        assert!(c < 1.0, "the jaw's travel {u} short of the toggle");
        c.acos()
    }

    /// The free Jacobian's least singular value at alpha (W.0-derive's
    /// sections 4 and 8): the jaw prescribed, the free coordinates `Link1`'s
    /// hinge at O and `Link2`'s at the knee K, the pin's two rows at the jaw
    /// P.  In the plane's frame (e1 along the line) the columns at P are n x
    /// (P - O) = (0, 2 L cos(alpha)) and n x (P - K) = (L sin(alpha), L
    /// cos(alpha)), over the span `L_s`: determinant 2 L^2 sin(alpha)
    /// cos(alpha) / `L_s^2`, Frobenius norm squared L^2 (sin^2(alpha) + 5
    /// cos^2(alpha)) / `L_s^2` ([`least_singular2`]); as alpha goes to 0 it
    /// falls as 2 L alpha / (sqrt(5) `L_s`), the drive meeting the toggle.
    fn influence(&self, alpha: f64) -> f64 {
        self.rates / (2.0 * self.l * alpha.sin())
    }

    fn sigma_free(&self, alpha: f64) -> f64 {
        let (s, c, k) = (alpha.sin(), alpha.cos(), (self.l / self.span).powi(2));
        least_singular2(2.0 * s * c * k, (s * s + 5.0 * c * c) * k)
    }
}

// goal-v1.13.0's fields (rung W.1): tendons.pins[] = {"name": "jaw", "body_a": "Link2",
// "point_a": its far end, "body_b": "Jaw", "point_b": its origin, "axis": [0, -1, 0]}, the pin
// at the jaw; green since rung W.3.
/// Q.0's row 21 (rung Q.3; rung W.1 to W.0's derivation), "a toggle clamp":
/// `Link1`, a hinge on the world at O, carries `Link2` on a hinge at the
/// knee; `Link2`'s far end is pinned to `Jaw` (the pin `jaw`), a slide
/// along the line from O, which an angle table (metres) holds still, moves,
/// holds, moves and holds again.  The handle pushes the knee across the
/// line toward straight with `F_in` (a load); the links' length L and the
/// laid angle alpha0 off straight are read from the scene (L = 0.1, alpha0
/// = 10 deg, `F_in` = 10 N).  At the jaw's travel u the angle is cos(alpha)
/// = cos(alpha0) + u / (2 L), and by virtual work (`F_in` L cos(alpha) d
/// alpha = `F_out` 2 L sin(alpha) d alpha) the clamp's force on the jaw is
///
///   `F_out` / `F_in` = 1 / (2 tan(alpha)),
///
/// the force amplification, read at the table's three holds, alpha = 10,
/// 5 and 2.5 deg (the jaw moved 2 L (cos(alpha) - cos(alpha0)) toward the
/// toggle, the table's rows computed so): 28.3564, 57.1503 and 114.519 N
/// (W.0-derive's section 6 gives the same force from the pin's static
/// multipliers), the force doubling as alpha halves near the toggle (1/tan
/// grows as 1/alpha).  The angles are read too: `Link1`'s at each hold, in
/// the loop's plane from the jaw's line.
///
/// Three poses short of the toggle, held so: at the toggle itself, `u_t` = 2
/// L (1 - cos(alpha0)) = 3.0384e-3 m, the amplification is unbounded and the
/// free Jacobian (`Link1` and `Link2`, the jaw prescribed) singular while
/// the mechanism's own is not (W.0's section 8: `sigma_all` stays 1, the
/// drive meets a dead point); its least singular value
/// ([`Toggle::sigma_free`]) falls as 0.454 alpha, and the derive asserts that
/// at each hold it is above `sqrt(eps_p / L)` = 2.25e-3 over the span L =
/// 0.19696 m (2 L cos(alpha0), O to the jaw), where the design check's
/// `singular` WARN starts (alpha = 0.284 deg): 0.0788, 0.0396 and 0.0198 at
/// the three holds.  The WARN itself needs a pose under 0.284 deg, a
/// design-check variant of the scene (W.0's finding F2), the design check's
/// rung's.
///
/// Static (step-free): the jaw's drive holds the loop still, so its force
/// is the static clamp force, held within `newton_tol` times the links' rates
/// per unit travel of the jaw, 3 / (2 L sin(alpha)) ([`through_loop`]: rung
/// W.3, W.1's verify question 2, 1.7e-6 N at 5 deg); the angle as
/// [`FourBar`]'s.  Green since rung W.3.
struct ToggleClamp;

impl Case for ToggleClamp {
    fn name(&self) -> &'static str {
        "toggle_clamp"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Static]
    }
    fn derive(&self, scene: &Json, _h: f64) -> Vec<Expected> {
        let tg = Toggle::of(scene);
        let tol = newton_tol_of(scene);
        let m = mass(scene, "Link1");
        let bound = singular_bound(tg.span);
        assert_eq!(tg.holds.len(), 3, "three poses short of the toggle");
        tg.holds
            .iter()
            .flat_map(|&(t, u)| {
                let alpha = tg.alpha(u);
                let deg = alpha.to_degrees();
                let sigma = tg.sigma_free(alpha);
                assert!(
                    sigma > bound,
                    "toggle_clamp: the hold at {deg} deg is at the toggle: sigma_free {sigma}, \
                     under sqrt(eps_p / L) = {bound}"
                );
                println!(
                    "toggle_clamp: hold at {deg:.2} deg: sigma_free {sigma:.4}, {:.1} times \
                     sqrt(eps_p / L) = {bound:.3e} (span {:.5} m)",
                    sigma / bound,
                    tg.span
                );
                [
                    Expected {
                        quantity: label(format!(
                            "knee's angle off straight at the jaw's {u:.5} m, {deg:.2} deg (rad)"
                        )),
                        value: alpha,
                        tol: tol * t * t / (m * tg.l),
                    },
                    Expected {
                        quantity: label(format!(
                            "clamp force at {deg:.2} deg, F_in / (2 tan(alpha)) (N)"
                        )),
                        value: tg.f_in / (2.0 * alpha.tan()),
                        tol: through_loop(tol, tg.influence(alpha)),
                    },
                ]
            })
            .collect()
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let tg = Toggle::of(&out.run.scene);
        let drive = out.run.dof("drive", "Jaw");
        tg.holds
            .iter()
            .flat_map(|&(t, _)| {
                let i = frame_at(out, t);
                [
                    tg.plane.angle(arm_at(out, "Link1", tg.knee, i)),
                    drive[i].abs(),
                ]
            })
            .collect()
    }
}

// -- the screw joint and the joint spring (rung Q.4, 1.11.0: red, each case waiting for its
// capability; rung X.1, 1.14.0: rewritten into goal-v1.14.0's fields on X.0's derivation, the lid's
// swing added, still red; rung X.3: the screw's two cases green) -------------------------------------

// The fields (goal-v1.14.0's items 1 and 2, under the owner's rulings 2 (a), 5, 6 (a) and 7 (a) of
// 2026-11-30 and X.0's derivation, `X.0-derive.md` sections d and e), as rung X.2's reader reads
// them (its pass line: the screw's `pitch` and `hand` on its body, its thread's mean `radius`, d_m
// / 2, on its joint's entry):
//
//   "bodies":  [{"name": NUT, "kind": "screw", "axis": u, "pitch": p, "hand": "right" | "left",
//                "mass": m, "inertia": I}]
//   "tendons": {"joints":  [{"body": NUT, "mu": mu, "radius": d_m / 2, "flank_angle": alpha_n}],
//               "springs": [{"name": S, "joint": BODY, "stiffness": k, "damping": c,
//                            "rest": q0 | "preload": P}]}
//
// - a body of kind `screw` has one coordinate, q, its travel along the unit `axis` from the pose (m,
//   as a slide's), and turns about the same axis through its `position` by s 2 pi q / p as it
//   travels, s = +1 for a `right` hand and -1 for a `left` (Drake's `ScrewJoint` with the travel for
//   its coordinate; Simscape's `hand`): a right-hand screw turning positively about `axis` advances
//   along +`axis`.  Its generalised mass is m + I (2 pi / p)^2, I its inertia about the axis;
// - its thread is a square thread of lead p (the goal's `pitch`, metres a turn) on the pitch diameter
//   `d_m` (its entry's `radius` r = `d_m` / 2), with the effective coefficient `mu_eff` = mu / cos(`alpha_n`) (ruling 2
//   (a): the table's mu, the flank angle `alpha_n` optional, 0 left out): the lead angle lambda =
//   atan(p / (pi `d_m`)) and the friction angle phi = atan(`mu_eff`).  Raising a load F along the axis
//   takes the torque F r tan(lambda + phi) = F p / (2 pi eta), eta = tan(lambda) / tan(lambda + phi),
//   and lowering it F r tan(phi - lambda), so at lambda <= phi it holds its load with no torque
//   (self-locking): Shigley's power screw, X.0-derive section d.4.  The thread's friction is a box
//   row on the coordinate bounded by `mu_eff` |N| / sin(lambda), N the thread's normal force with its
//   inertia term (section d.3), so the slip is unique only inside the thread's Painleve bound,
//   `mu_eff` tan(lambda) |1 - rho| < tan(lambda)^2 + rho, rho = I / (m r^2) (section d.5): each case
//   asserts its screws inside it;
// - the thread's `pitch` and `hand` sit on the screw's body (rung X.2's reader; rung X.1 had put
//   them on the joint's entry while the reader refused a body's `pitch` before its kind), its `mu`,
//   `radius` and `flank_angle` on its `tendons.joints[]` entry.  The reader takes the screw since
//   rung X.2, and the step since rung X.3: its thread's friction the slide's row on its travel,
//   bounded by `mu_eff` |N| / sin(lambda) with N in the step (the owner's ruling 3 (a)), its work
//   booked as `slide`; the screw's two cases left `RED` there;
// - a spring naming `joint` in place of `body_a` and `point_a` is a joint spring on that body's own
//   coordinate q (rad on a hinge, m on a slide or a screw): its moment (or force) M = k (q - q0) + c
//   q', -M on the joint (MuJoCo's joint `stiffness`, `springref` and `damping`), q0 its `rest` or,
//   from a `preload` P (its moment at the lay, q = 0, the point spring's sign: positive wound past
//   its rest toward +q, so it pushes toward -q), q0 = -P / k; `rest` and `preload` are refused
//   together (ruling 5), and neither gives q0 = 0, the spring at rest at the lay (X.0-derive section
//   e).  A living hinge is such a spring of the beam's stiffness k = E b t^3 / (12 L), E, b, t, L the
//   case's constants and `stiffness` the scene's (ruling 7 (a)).
//
// The reader takes a spring's `joint` since rung X.2, and the tendon model refuses it by name until
// the step has its row (`tendons.springs[0](S).joint: expected ...`, exit 65), which `RED` expects
// of the joint spring's cases.

/// A screw as the section's head writes it: its body's axis, pitch, hand
/// and mass, its inertia about the axis, and its thread's friction from its
/// `tendons.joints[]` entry.
struct Screw {
    name: &'static str,
    axis: [f64; 3],
    /// The lead p (m a turn), the goal's `pitch`.
    p: f64,
    /// The hand's sign s: +1 right, -1 left.
    hand: f64,
    /// The pitch diameter `d_m` (m).
    d_m: f64,
    /// The effective coefficient mu / cos(`alpha_n`).
    mu: f64,
    m: f64,
    /// |g|.
    g: f64,
    /// I about the axis.
    inertia: f64,
}

impl Screw {
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn of(scene: &Json, name: &'static str) -> Screw {
        let b = body(scene, name);
        assert_eq!(st(b, "kind"), "screw", "{name}: a body of kind screw");
        assert!(b.get("parent").is_none(), "{name}: a screw on the world");
        let joints = arr(path(scene, &["tendons", "joints"]));
        let j = joints
            .iter()
            .find(|j| st(j, "body") == name)
            .unwrap_or_else(|| panic!("{name}: its thread on its tendons.joints[] entry"));
        let hand = match st(b, "hand") {
            "right" => 1.0,
            "left" => -1.0,
            other => panic!("{name}: a hand right or left, not {other:?}"),
        };
        // the entry's `radius` is the thread's mean radius, half the pitch diameter
        let (p, d_m, mu) = (
            num(path(b, &["pitch"])),
            2.0 * num(path(j, &["radius"])),
            num(path(j, &["mu"])),
        );
        let flank = j.get("flank_angle").map_or(0.0, num);
        assert!(
            p > 0.0 && d_m > 0.0 && mu > 0.0 && (0.0..PI / 2.0).contains(&flank),
            "{name}: a pitch, a pitch diameter, a mu and a flank angle under pi/2"
        );
        let g = gravity(scene);
        let axis = axis_of(scene, name);
        assert!(
            (dot(axis, g) / norm(g) + 1.0).abs() <= 1e-12,
            "{name}: its axis up, the screw lifting against gravity"
        );
        let s = Screw {
            name,
            axis,
            p,
            hand,
            d_m,
            mu: mu / flank.cos(),
            m: mass(scene, name),
            g: norm(g),
            inertia: hinge_inertia(scene, name),
        };
        let (t, rho) = (s.lambda().tan(), s.rho());
        assert!(
            s.mu * t * (1.0 - rho).abs() < t * t + rho,
            "{name}: inside the thread's Painleve bound, mu_eff tan(lambda) |1 - rho| = {} < \
             tan(lambda)^2 + rho = {}",
            s.mu * t * (1.0 - rho).abs(),
            t * t + rho
        );
        s
    }

    /// r, the pitch radius.
    fn r(&self) -> f64 {
        self.d_m / 2.0
    }

    /// rho = I / (m r^2).
    fn rho(&self) -> f64 {
        self.inertia / (self.m * self.r() * self.r())
    }

    /// The lead angle, atan(p / (pi `d_m`)).
    fn lambda(&self) -> f64 {
        (self.p / (PI * self.d_m)).atan()
    }

    /// The friction angle, atan(`mu_eff`).
    fn phi(&self) -> f64 {
        self.mu.atan()
    }

    /// The efficiency raising a load, tan(lambda) / tan(lambda + phi).
    fn efficiency(&self) -> f64 {
        self.lambda().tan() / (self.lambda() + self.phi()).tan()
    }

    /// The torque raising its own weight F = m g: F p / (2 pi eta), which is
    /// F r tan(lambda + phi).
    fn lift_torque(&self) -> f64 {
        self.m * self.g * self.p / (2.0 * PI * self.efficiency())
    }

    /// The generalised mass on the travel, m + I (2 pi / p)^2.
    fn gmass(&self) -> f64 {
        self.m + self.inertia * (2.0 * PI / self.p).powi(2)
    }

    /// The axial acceleration (down) of a screw that back-drives (lambda >
    /// phi) with no torque, from rest: the thread unrolled at r = `d_m` / 2,
    /// its point moving along (cos lambda, sin lambda) (across, along the
    /// axis), the thread's normal force N along (-sin lambda, cos lambda) and
    /// its friction `mu_eff` N along the thread against the slide, the
    /// turn's inertia I / r^2 across:
    ///
    /// - along: -m g + N cos lambda + mu N sin lambda = m s'' sin lambda;
    /// - across: -N sin lambda + mu N cos lambda = (I / r^2) s'' cos lambda;
    ///
    /// N eliminated, z'' = -g / (1 + (I / (m r^2)) cot(lambda) cot(lambda -
    /// phi)) (X.0-derive section d.4 derived it again from the generalised
    /// friction `mu_eff` |N| / sin(lambda)); at mu = 0 the frictionless
    /// screw's g / (1 + I / (m (p / 2 pi)^2)).
    fn slip_acceleration(&self) -> f64 {
        let (l, f) = (self.lambda(), self.phi());
        assert!(l > f, "{}: lambda > phi, the screw back-drives", self.name);
        self.g / (1.0 + self.rho() / (l.tan() * (l - f).tan()))
    }

    /// The thread's normal force while it slides at the axial acceleration
    /// `a` (up positive) under its weight and the generalised drive `q_d`
    /// (the motor's s (2 pi / p) T): N = cos(lambda) (m - I / r^2) a - `F_z` /
    /// cos(lambda) + Q sin(lambda) tan(lambda), `F_z` = -m g, Q = `F_z` +
    /// `q_d` (X.0-derive section d.3).
    fn normal(&self, a: f64, q_d: f64) -> f64 {
        let l = self.lambda();
        let r = self.r();
        let fz = -self.m * self.g;
        l.cos() * (self.m - self.inertia / (r * r)) * a - fz / l.cos()
            + (fz + q_d) * l.sin() * l.tan()
    }

    /// The screw's travel along its axis from the pose at frame `i`.
    fn travel(&self, out: &Out, i: usize) -> f64 {
        dot(
            sub(
                point_at(out, self.name, [0.0; 3], i),
                point_at(out, self.name, [0.0; 3], 0),
            ),
            self.axis,
        )
    }

    /// The turn (rad) about its axis from frame `i` to frame `j`, read from
    /// the body's own rotation (a body point across the axis), not from its
    /// coordinate, so the turn is measured apart from the travel; |turn| <
    /// pi between the two frames.
    fn turn(&self, out: &Out, i: usize, j: usize) -> f64 {
        let sc = &out.run.scene;
        let across = if self.axis[0].abs() < 0.9 {
            [1.0, 0.0, 0.0]
        } else {
            [0.0, 1.0, 0.0]
        };
        let across = sub(across, scale(dot(across, self.axis), self.axis));
        let point = qrot(qinv(body_turn(body(sc, self.name))), across);
        let flat = |k: usize| {
            let v = arm_at(out, self.name, point, k);
            sub(v, scale(dot(v, self.axis), self.axis))
        };
        let (u, v) = (flat(i), flat(j));
        dot(self.axis, cross(u, v)).atan2(dot(u, v))
    }
}

/// Q.0's row 22 (rung Q.4; rung X.1 in goal-v1.14.0's fields), "a lead screw
/// lifting a load": `Nut`, a right-hand screw with its axis up, carrying its
/// load (its mass m, F = m g), is turned by a motor (stall torque `T_s` at
/// duty u = 1 throughout, no-load speed `w0`).  In steady lift (the thread
/// sliding, its friction at its bound, X.0-derive section d.4):
///
/// - **the torque, tau = F p / (2 pi eta), eta = tan(lambda) / tan(lambda +
///   phi)**, lambda = atan(p / (pi `d_m`)), phi = atan(`mu_eff`) (the
///   section's head; X.0's 0.0222961 N m at eta = 0.280105);
/// - the efficiency itself, read as the work out over the work in, F v /
///   (tau w);
/// - the motor's line gives the screw's rate of turn, w = `w0` (1 - tau /
///   `T_s`), read from the body's rotation;
/// - the load lifts at v = p w / (2 pi), read from its travel.
///
/// Static: read at three quarters of the run, the lift steady.  The settle
/// (X.0-derive section f.1, its notes' decision rule 3): with the thread at
/// its bound the travel's rate obeys `M'` v' = (1 - `mu_eff` tan(lambda))
/// (Q(v) - Q(v*)), linear in v, Q's slope the motor's -b = -(`T_s` / `w0`)
/// / (r tan(lambda))^2 on the travel, `M'` = M + `mu_eff` cot(lambda) (m -
/// I / r^2) (the normal force's inertia term carried into the bound), so v
/// approaches v* at kappa = b (1 - `mu_eff` tan(lambda)) / `M'` (80.4 /s at
/// the scene's numbers), backward Euler's (1 + h kappa)^-1 a step; the
/// generalised force unbalanced at the release, kappa `M'` v*, left after
/// the read's n steps is asserted under a tenth of `newton_tol`.
/// Tolerances: the static tier's `newton_tol`, a force on the load, plus
/// that transient, carried through the thread onto the torque (p / (2 pi
/// eta) times it), onto the rate by the motor's slope, and onto the
/// efficiency as the torque's share.  Green since rung X.3 (red, on `RED`,
/// from Q.4 until the screw joint ran).
struct ScrewLift;

impl ScrewLift {
    /// (the screw, `T_s` |u|, `w0`, the time read).
    #[expect(
        clippy::float_cmp,
        reason = "a duty table's rows read as written, compared as the same numbers"
    )]
    fn setting(scene: &Json) -> (Screw, f64, f64, f64) {
        let s = Screw::of(scene, "Nut");
        assert!(
            s.hand > 0.0,
            "a right-hand screw: a positive turn about its axis lifts it"
        );
        let drives = arr(path(scene, &["drives"]));
        assert_eq!(drives.len(), 1, "one drive, the screw's motor");
        let d = &drives[0];
        assert_eq!((st(d, "body"), st(d, "type")), ("Nut", "motor"));
        let duty: Vec<f64> = arr(path(d, &["duty"]))
            .iter()
            .map(|r| common::nums(r)[1])
            .collect();
        assert!(
            duty.iter().all(|&u| u == duty[0]) && duty[0] > 0.0,
            "the duty on, one way (lifting), throughout"
        );
        let t = 0.75 * num(path(scene, &["scenario", "duration"]));
        (
            s,
            num(path(d, &["stall_torque"])) * duty[0],
            num(path(d, &["noload_speed"])),
            t,
        )
    }
}

impl Case for ScrewLift {
    fn name(&self) -> &'static str {
        "screw_lift"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Static]
    }
    fn dissipations(&self) -> &'static [&'static str] {
        &["slide"]
    }
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let (s, torque, w0, read_at) = Self::setting(scene);
        let tol = newton_tol_of(scene);
        let eta = s.efficiency();
        let tau = s.lift_torque();
        let w = w0 * (1.0 - tau / torque);
        assert!(w > 0.0, "the motor lifts the load");
        let v = s.p * w / (2.0 * PI);
        // the settle: the travel's rate approaches v at kappa, the thread at its bound throughout
        // (its normal force positive at the release and in the steady lift)
        let (l, r) = (s.lambda(), s.r());
        let per_turn = 1.0 / (r * l.tan());
        let b = torque / w0 * per_turn * per_turn;
        let m_eff = s.gmass() + s.mu / l.tan() * (s.m - s.inertia / (r * r));
        let kappa = b * (1.0 - s.mu * l.tan()) / m_eff;
        assert!(kappa > 0.0, "the lift's transient decays");
        let a0 = kappa * v;
        for (what, a, drive) in [
            ("at the release", a0, torque * per_turn),
            ("lifting", 0.0, tau * per_turn),
        ] {
            assert!(
                s.normal(a, drive) > 0.0,
                "the thread's normal force {what} is positive: one flank carries the load"
            );
        }
        let left = kappa * m_eff * v * (1.0 + h * kappa).powf(-(read_at / h));
        assert!(
            left <= tol / 10.0,
            "the transient left at the read ({left:e} N) is not under a tenth of newton_tol: the \
             case has not settled"
        );
        let force = tol + left;
        let tau_tol = s.p / (2.0 * PI * eta) * force;
        let w_tol = tau_tol * w0 / torque;
        vec![
            Expected {
                quantity: label(format!(
                    "screw's torque lifting, F p / (2 pi eta), eta = tan(lambda) / tan(lambda + \
                     phi) = {eta:.6} (N m)"
                )),
                value: tau,
                tol: tau_tol,
            },
            Expected {
                quantity: "screw's efficiency, F v / (tau w), tan(lambda) / tan(lambda + phi)",
                value: eta,
                tol: eta * tau_tol / tau,
            },
            Expected {
                quantity: "screw's rate of turn, w0 (1 - tau / T_s) (rad/s)",
                value: w,
                tol: w_tol,
            },
            Expected {
                quantity: "load's lift speed, p w / (2 pi) (m/s)",
                value: v,
                tol: s.p * w_tol / (2.0 * PI),
            },
        ]
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let sc = &out.run.scene;
        let (screw, .., read_at) = Self::setting(sc);
        let i = frame_at(out, read_at);
        let rate = out.run.rate();
        let w = screw.turn(out, i - 1, i + 1) * rate / 2.0;
        let v = (screw.travel(out, i + 1) - screw.travel(out, i - 1)) * rate / 2.0;
        let (shape, torque) = &out.traj["motor_torque"];
        let tau = torque[i * shape[1] + body_index(sc, "Nut")].abs();
        vec![tau, screw.m * screw.g * v / (tau * w), w, v]
    }
}

/// Q.0's row 23 (rung Q.4; rung X.1 in goal-v1.14.0's fields), "a lead screw
/// that holds its load with the motor off", as **the self-locking
/// threshold, lambda <= phi (`mu_eff` >= p / (pi `d_m`)), a hold and a slip
/// on either side**: two right-hand screws, `Hold` and `Slip`, each with its
/// axis up and carrying its load, on the same thread (pitch diameter `d_m`,
/// mu) but for the lead, released at rest with no torque on either (no
/// drive):
///
/// - `Hold`'s lead puts lambda under phi (X.0's lambda - phi = -0.117985
///   rad): lowering takes a torque F r tan(phi - lambda) > 0, so with none
///   it holds, its drift 0 (the thread's box row sticks from the first
///   step: no transient);
/// - `Slip`'s lead puts lambda over phi: it back-drives, falling from rest
///   at the constant a = g / (1 + (I / (m r^2)) cot(lambda) cot(lambda -
///   phi)) ([`Screw::slip_acceleration`], its normal force asserted
///   positive), and backward Euler from rest at a constant a gives `v_n` =
///   -n h a and `q_n` = -a h^2 n (n + 1) / 2 exactly, so after the run's n = T /
///   h steps it has dropped that (X.0's finding: -a T^2 / 2 misses the
///   method's own a h T / 2, 1.3e-4 m, 26 000 times the tolerance).
///
/// The derivation asserts each screw on its side of the threshold, in both
/// of its forms.  Static: each read at the run's end.  Tolerances: the drift
/// a residual of `newton_tol` makes over the run, `newton_tol` T^2 / m.
/// Green since rung X.3 (red, on `RED`, from Q.4 until the screw joint ran).
struct ScrewLock;

impl ScrewLock {
    /// (`Hold`, `Slip`, T).
    fn setting(scene: &Json) -> (Screw, Screw, f64) {
        let (hold, slip) = (Screw::of(scene, "Hold"), Screw::of(scene, "Slip"));
        assert!(
            scene.get("drives").is_none_or(|d| arr(d).is_empty()),
            "no drive: neither screw has a torque"
        );
        assert!(
            (hold.d_m - slip.d_m).abs() <= 0.0 && (hold.mu - slip.mu).abs() <= 0.0,
            "one thread but for the lead"
        );
        for (s, holds) in [(&hold, true), (&slip, false)] {
            let below = s.lambda() <= s.phi();
            assert_eq!(
                below,
                s.mu >= s.p / (PI * s.d_m),
                "{}: lambda <= phi is mu_eff >= p / (pi d_m)",
                s.name
            );
            assert_eq!(
                below,
                holds,
                "{}: on its side of the threshold, lambda - phi = {}",
                s.name,
                s.lambda() - s.phi()
            );
        }
        (hold, slip, num(path(scene, &["scenario", "duration"])))
    }
}

impl Case for ScrewLock {
    fn name(&self) -> &'static str {
        "screw_lock"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Static]
    }
    fn dissipations(&self) -> &'static [&'static str] {
        &["slide"]
    }
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let (hold, slip, t) = Self::setting(scene);
        let tol = newton_tol_of(scene);
        let a = slip.slip_acceleration();
        assert!(
            slip.normal(-a, 0.0) > 0.0,
            "Slip's thread's normal force is positive falling: one flank carries the load"
        );
        let n = (t / h).round();
        assert!(
            (n * h - t).abs() <= 1e-9 * t,
            "the run is a whole number of steps"
        );
        let lower = hold.m * hold.g * hold.r() * (hold.phi() - hold.lambda()).tan();
        vec![
            Expected {
                quantity: label(format!(
                    "Hold's drift at the end, 0: lambda - phi = {:.6} rad < 0, mu_eff = {} > p / \
                     (pi d_m) = {:.6}; lowering takes F r tan(phi - lambda) = {lower:.6e} N m (m)",
                    hold.lambda() - hold.phi(),
                    hold.mu,
                    hold.p / (PI * hold.d_m)
                )),
                value: 0.0,
                tol: tol * t * t / hold.m,
            },
            Expected {
                quantity: label(format!(
                    "Slip's drop at the end, -a h^2 n (n + 1) / 2, n = T / h = {n}, a = g / (1 + I \
                     cot(lambda) cot(lambda - phi) / (m r^2)) = {a:.6} m/s^2: lambda - phi = {:.6} \
                     rad > 0, mu_eff = {} < p / (pi d_m) = {:.6} (m)",
                    slip.lambda() - slip.phi(),
                    slip.mu,
                    slip.p / (PI * slip.d_m)
                )),
                value: -a * h * h * n * (n + 1.0) / 2.0,
                tol: tol * t * t / slip.m,
            },
        ]
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let (hold, slip, _) = Self::setting(&out.run.scene);
        let last = out.run.t.len() - 1;
        vec![hold.travel(out, last), slip.travel(out, last)]
    }
}

/// A joint spring as the section's head writes it: the scene's one spring,
/// naming `joint`, its stiffness k, its damping c, and its rest q0 from
/// `rest` or `preload` (refused together; neither, q0 = 0).
struct JointSpring {
    joint: String,
    k: f64,
    c: f64,
    q0: f64,
    /// Whether it gave a `preload` (else a `rest`, or neither).
    preloaded: bool,
}

impl JointSpring {
    fn of(scene: &Json) -> JointSpring {
        let sps = arr(path(scene, &["tendons", "springs"]));
        assert_eq!(sps.len(), 1, "one spring, on the joint");
        let spring = &sps[0];
        for k in ["body_a", "point_a", "body_b", "point_b", "rest_length"] {
            assert!(
                spring.get(k).is_none(),
                "a spring on a joint, not between points: no {k}"
            );
        }
        let k = num(path(spring, &["stiffness"]));
        assert!(k > 0.0, "a stiffness > 0");
        let c = spring.get("damping").map_or(0.0, num);
        assert!(c >= 0.0, "a damping >= 0");
        let q0 = match (spring.get("rest"), spring.get("preload")) {
            (Some(_), Some(_)) => panic!("rest and preload are refused together (ruling 5)"),
            (Some(r), None) => num(r),
            // its moment at the lay, k (0 - q0): positive wound past its rest toward +q
            (None, Some(p)) => -num(p) / k,
            (None, None) => 0.0,
        };
        JointSpring {
            joint: st(spring, "joint").to_string(),
            k,
            c,
            q0,
            preloaded: spring.get("preload").is_some(),
        }
    }
}

/// Q.0's row 24 (rung Q.4; rung X.1 in goal-v1.14.0's fields), "a lid on a
/// torsion spring": `Lid`, a hinge on the world (about [0, -1, 0] in the
/// scene, its angle read in its own plane, [`TorsionLid::plane`]), level at
/// the pose, its mass m at c from the axis, lifted by a joint spring of
/// stiffness k toward its `rest` `th0`, with a damper, released at rest
/// level.  It settles where the spring's moment holds its weight's:
///
/// - **the rest angle, the root of k (`th0` - th) = m g c cos(th)** on (-pi/2,
///   pi/2) (X.0's 0.982114 rad), one root there: the derivation asserts m g
///   c < k, so k (`th0` - th) - m g c cos(th) falls monotonically, and `th0`
///   in (-pi/2, pi/2), so it changes sign; bisected to rounding ([`bisect`]);
/// - a stable rest: the stiffness there, K = k + m g c sin(th), positive.
///
/// Static: read at the run's end.  The settle (X.0-derive section f.3):
/// linearised at the rest, J th'' = -K (th - th*) - `c_d` th', J the lid's
/// inertia about the axis, `c_d` the spring's damping, from the moment
/// unbalanced at the release, |k `th0` - m g c|, its moment left after the
/// run's steps ([`settled_left`]) asserted under a tenth of `newton_tol`
/// (N m: the hinge's momentum row is a torque).  Tolerance: `newton_tol`
/// plus that, a moment, over K.  Green since the joint spring runs (rung X.4).
struct TorsionLid;

impl TorsionLid {
    /// The lid's own plane (rung X.4: X.1's case read it in the world's x-z
    /// plane, which the invariance motion turns, so its moved run failed
    /// before it was read): its axis a, the level arm's direction e1 from the
    /// axis to its centre of mass at the pose (across the axis), and e2 = a x
    /// e1, which a positive turn takes e1 toward; gravity asserted along -e2,
    /// so the lid lies level at the pose and lifts as it turns positively.
    /// (the com's body point, c, e1, e2).
    fn plane(scene: &Json) -> ([f64; 3], f64, [f64; 3], [f64; 3]) {
        let b = body(scene, "Lid");
        assert!(b.get("parent").is_none(), "Lid: a hinge on the world");
        assert_eq!(st(b, "kind"), "hinge", "Lid: a hinge");
        let a = axis_of(scene, "Lid");
        let com = b.get("com").map_or([0.0; 3], v3);
        let arm = arm_of(scene, "Lid", com);
        let arm = sub(arm, scale(dot(arm, a), a));
        let c = norm(arm);
        assert!(c > 0.0, "Lid: its centre of mass off its axis");
        let e1 = scale(1.0 / c, arm);
        let e2 = cross(a, e1);
        let g = gravity(scene);
        assert!(
            (dot(e2, g) / norm(g) + 1.0).abs() <= 1e-12,
            "Lid: level at the pose, gravity along -(a x e1): a positive turn lifts it"
        );
        (com, c, e1, e2)
    }

    /// (the com's body point, e1, e2, the root, K, the moment left at the
    /// end).
    fn setting(scene: &Json, h: f64) -> ([f64; 3], [f64; 3], [f64; 3], f64, f64, f64) {
        let sp = JointSpring::of(scene);
        assert_eq!(sp.joint, "Lid");
        assert!(!sp.preloaded, "the lid's spring given by its rest");
        let (com, c, e1, e2) = Self::plane(scene);
        let g = gravity(scene);
        let (k, th0, mgc) = (sp.k, sp.q0, mass(scene, "Lid") * norm(g) * c);
        assert!(mgc < k, "m g c < k: one rest angle");
        assert!(th0.abs() < PI / 2.0, "th0 in (-pi/2, pi/2)");
        let th = bisect(|x| mgc * x.cos() - k * (th0 - x), -PI / 2.0, PI / 2.0);
        let stiff = k + mgc * th.sin();
        assert!(stiff > 0.0, "a stable rest");
        let f0 = (k * th0 - mgc).abs();
        assert!(f0 > 0.0, "the lid is released off its balance");
        let left = settled_left(scene, stiff, sp.c, hinge_inertia(scene, "Lid"), f0, h);
        (com, e1, e2, th, stiff, left)
    }
}

impl Case for TorsionLid {
    fn name(&self) -> &'static str {
        "torsion_lid"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Static]
    }
    fn dissipations(&self) -> &'static [&'static str] {
        &["damp"]
    }
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let (.., th, stiff, left) = Self::setting(scene, h);
        let tol = newton_tol_of(scene);
        assert!(
            left <= tol / 10.0,
            "the transient left at the end ({left:e} N m) is not under a tenth of newton_tol: \
             the case has not settled"
        );
        vec![Expected {
            quantity: "lid's rest angle, the root of k (th0 - th) = m g c cos(th) (rad)",
            value: th,
            tol: (tol + left) / stiff,
        }]
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let h = step_of(&out.run.scene);
        let (com, e1, e2, ..) = Self::setting(&out.run.scene, h);
        let last = out.run.t.len() - 1;
        let v = arm_at(out, "Lid", com, last);
        vec![dot(v, e2).atan2(dot(v, e1))]
    }
}

/// The living hinge's beam (ruling 7 (a) of goal-v1.14.0: the case's
/// constants, the scene's `stiffness` asserted equal to the beam's): a
/// polypropylene web, E = 1.5e9 Pa, b = 10 mm wide, t = 0.5 mm thick, L = 2 mm
/// long ((E, b, t, L), Q.4's `flexure` numbers).
const LIVING_WEB: [f64; 4] = [1.5e9, 0.01, 5e-4, 2e-3];

/// Q.0's row 25 (rung Q.4; rung X.1 in goal-v1.14.0's fields, under ruling 6
/// (a)), "a living hinge": `Flap`, a hinge on the world printed flat (its
/// spring's rest the pose), its centre of mass on its axis, bent by a weight
/// on a drum: a cord laid at rest, wound on a drum of radius r on the flap
/// about the flap's own axis, hangs straight down its tangent to `Weight`,
/// m on a frictionless slide along gravity.  At rest the span's tension is
/// m g, and the cord's moment on the drum is the model's r (T + T^2 / (2
/// `EA`)) ([`WinchStall`]'s: the wound cord keeps the strain it was laid
/// at, zero here, and cord leaving the drum carries its share of the rest
/// length, so the moment is the span's elastic energy's rate with the turn;
/// the T^2 / (2 `EA`) is 2.5e-4 of the moment at the scene's numbers, far
/// over the tolerance), whatever the angle while the cord is on the drum.
/// The flap's own weight has no moment about its axis.  So:
///
/// - **the hinge's stiffness k = E b t^3 / (12 L)** (0.078125 N m/rad), the
///   scene's `stiffness` asserted equal to it from [`LIVING_WEB`], read as M
///   over the deflection, M from the span's tension;
/// - **its deflection M / k** (0.188 rad at the scene's numbers), the web's
///   whole bend under an end moment (exact for an Euler-Bernoulli beam, not
///   the pseudo-rigid-body model's approximation: X.0's notes, Howell).
///
/// The flap turns positively about the drum's axis as the weight pays the
/// cord out (`docs/model.md`, "drum"); the drum's axis is the flap's, so the
/// flap's coordinate is +th (measured on the base binary with the spring
/// left out: X.1's notes, decision rule 4).  Static: read at the run's end.
/// The settle: the flap (J), the cord's span (`k_c` = `EA` / L, its damper
/// `damping` `k_c`) and the weight (m) are two coordinates, the flap's angle
/// and the weight's travel, whose modes are the roots of det(M s^2 + C s +
/// K) = (J s^2 + `c_s` s + k)(m s^2 + `c_c` s + `k_c`) + r^2 m s^2 (`c_c` s + `k_c`), a
/// quartic ([`poly_roots`]), for the span at its shortest and longest (the
/// lay's and the bent flap's, r th longer); the force the release leaves
/// (the weight's m g unbalanced, the cord laid at rest) after the run's
/// steps ([`modal_left`], with the cord damper's share as [`WinchStall`]
/// takes it) is asserted under a tenth of `newton_tol`.  Tolerances: the
/// hinge's row's `newton_tol` (N m) and the weight's (N) through the drum,
/// r times it, plus the transient's, a moment over k for the angle, and for
/// the stiffness the moment's and the angle's shares.  Green since the
/// joint spring runs (rung X.4).
struct LivingHinge;

/// The living hinge's numbers (rung X.1), read from the scene.
struct Flap {
    k: f64,
    c_s: f64,
    r: f64,
    m: f64,
    mg: f64,
    ea: f64,
    beta: f64,
    inertia: f64,
    span: f64,
}

impl Flap {
    #[expect(
        clippy::float_cmp,
        clippy::many_single_char_names,
        reason = "a drum's pitch read as written, compared as the same number; the derivation's \
                  quantities, named as in the doc"
    )]
    fn of(scene: &Json) -> Flap {
        let sp = JointSpring::of(scene);
        assert_eq!(sp.joint, "Flap");
        assert!(
            sp.q0.abs() <= 0.0 && !sp.preloaded,
            "printed flat: its rest at the pose"
        );
        let [e, b, t, l] = LIVING_WEB;
        let beam = e * b * t.powi(3) / (12.0 * l);
        assert!(
            (sp.k - beam).abs() <= 4.0 * f64::EPSILON * beam,
            "the scene's stiffness {} is the web's E b t^3 / (12 L) = {beam}",
            sp.k
        );
        let fb = body(scene, "Flap");
        assert!(fb.get("parent").is_none(), "a hinge on the world");
        let a = axis_of(scene, "Flap");
        let o = fb.get("position").map_or([0.0; 3], v3);
        let com = body_point(scene, "Flap", fb.get("com").map_or([0.0; 3], v3));
        assert!(
            norm(cross(sub(com, o), a)) <= 0.0,
            "the flap's centre of mass on its axis: its weight has no moment"
        );
        assert!(
            scene.get("drives").is_none_or(|d| arr(d).is_empty())
                && scene.get("tendons").and_then(|t| t.get("joints")).is_none(),
            "no drive, and the flap's hinge and the weight's slide without friction"
        );
        let cab = cable0(scene);
        assert!(
            cab.get("pretension").is_none() && cab.get("slack").is_none(),
            "the cord laid at rest"
        );
        let nodes = arr(path(cab, &["nodes"]));
        assert_eq!(nodes.len(), 2, "drum to weight");
        let (drum, end) = (&nodes[0], &nodes[1]);
        assert_eq!((st(drum, "type"), st(drum, "body")), ("drum", "Flap"));
        assert_eq!(
            num(path(drum, &["pitch"])),
            0.0,
            "one turn's radius: no pitch"
        );
        assert_eq!(st(end, "body"), "Weight");
        let n = qrot(body_turn(fb), v3(path(drum, &["axis"])));
        let n = scale(1.0 / norm(n), n);
        assert!(
            norm(sub(n, a)) <= 1e-12,
            "the drum's axis is the flap's: paying out turns the flap positively"
        );
        let centre = node_world(scene, drum);
        assert!(
            norm(cross(sub(centre, o), a)) <= 1e-12,
            "the drum's centre on the flap's axis"
        );
        let r = num(path(drum, &["radius"]));
        let g = gravity(scene);
        let up = axis_of(scene, "Weight");
        assert!(
            (dot(up, g) / norm(g) + 1.0).abs() <= 1e-12,
            "the weight's slide is along gravity"
        );
        // the span: from the drum's tangent to the weight's end, along the slide
        let d = sub(node_world(scene, end), centre);
        let d = sub(d, scale(dot(d, n), n));
        let span = (dot(d, d) - r * r).sqrt();
        let foot = sub(d, scale(-span, up));
        assert!(
            (norm(foot) - r).abs() <= 1e-12,
            "the span hangs along the slide from the drum's tangent"
        );
        let m = mass(scene, "Weight");
        Flap {
            k: sp.k,
            c_s: sp.c,
            r,
            m,
            mg: m * norm(g),
            ea: num(path(cab, &["EA"])),
            beta: cab.get("damping").map_or(0.0, num),
            inertia: hinge_inertia(scene, "Flap"),
            span,
        }
    }

    /// The cord's moment on the drum at rest, r (T + T^2 / (2 `EA`)), T = m g.
    fn moment(&self) -> f64 {
        self.r * (self.mg + self.mg * self.mg / (2.0 * self.ea))
    }

    /// The modes for the span L.
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn modes(&self, l: f64) -> Vec<Cx> {
        let (j, cs, k, m, r) = (self.inertia, self.c_s, self.k, self.m, self.r);
        let kc = self.ea / l;
        let cc = self.beta * kc;
        poly_roots(&[
            j * m,
            j * cc + cs * m + r * r * m * cc,
            j * kc + cs * cc + k * m + r * r * m * kc,
            cs * kc + k * cc,
            k * kc,
        ])
    }

    /// The force the release leaves at the end of the run, the worse of the
    /// span's two ends.
    fn left(&self, scene: &Json, h: f64) -> f64 {
        let duration = num(path(scene, &["scenario", "duration"]));
        let bent = self.moment() / self.k;
        [self.span, self.span + self.r * bent]
            .iter()
            .map(|&l| {
                let roots = self.modes(l);
                assert!(roots.iter().all(|z| z.0 < 0.0), "the modes decay");
                let fastest = roots.iter().map(|z| z.abs()).fold(0.0_f64, f64::max);
                modal_left(&roots, self.mg, h, duration / h) * (1.0 + self.beta * fastest)
            })
            .fold(0.0_f64, f64::max)
    }
}

impl Case for LivingHinge {
    fn name(&self) -> &'static str {
        "living_hinge"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Static]
    }
    fn dissipations(&self) -> &'static [&'static str] {
        &["damp"]
    }
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let f = Flap::of(scene);
        let tol = newton_tol_of(scene);
        let left = f.left(scene, h);
        assert!(
            left <= tol / 10.0,
            "the transient left at the end ({left:e} N) is not under a tenth of newton_tol: the \
             case has not settled"
        );
        let m = f.moment();
        let th = m / f.k;
        let m_tol = tol + f.r * (tol + left) * (1.0 + f.mg / f.ea);
        let th_tol = m_tol / f.k;
        vec![
            Expected {
                quantity: "hinge's stiffness, E b t^3 / (12 L), read as M / th (N m/rad)",
                value: f.k,
                tol: (m_tol + f.k * th_tol) / th,
            },
            Expected {
                quantity: "flap's deflection, M / k, M = r (T + T^2 / (2 EA)), T = m g (rad)",
                value: th,
                tol: th_tol,
            },
        ]
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let f = Flap::of(&out.run.scene);
        let th = out.run.dof("q", "Flap").last().copied().unwrap();
        let t = out.run.a("tension").last()[0];
        let m = f.r * (t + t * t / (2.0 * f.ea));
        vec![m / th, th]
    }
}

/// Goal-v1.14.0's item 4's Convergence case (rung X.1, X.0-derive section
/// f.5), "a lid released on its torsion spring, swinging to rest under its
/// damper": `Lid`, a hinge on the world whose axis is along gravity (so its
/// weight has no moment about it, and the swing is linear), its inertia J
/// about the axis (the body's, plus m c^2 for its centre of mass c off the
/// axis), on a joint spring of stiffness k and damping c laid at a
/// `preload` P (its moment at the lay, so its rest is q0 = -P / k off the
/// lay), released at rest at the lay.  It rings about q0: J q'' = -k (q -
/// q0) - c q', [`SpringRing`]'s law on a hinge, its decay sigma = c / (2 J)
/// and its period 2 pi / `omega_d`, `omega_d` = sqrt(k / J - sigma^2)
/// (X.0's 1.3514 /s and 0.3835 s), each held as the damped hang's
/// ([`ringing`]: backward Euler's decay sigma + h (`omega_d`^2 - sigma^2) /
/// 2 and period P (1 + h sigma) to first order, each tolerance twice its
/// leading term, D h / C asserted under a quarter of [`ORDER_BAND`]: -1.4e-3
/// and 3.3e-2 at the scene's step).  The damping is a tenth of the static
/// lid's, so the swing rings for several periods (X.0: the static lid's
/// rings 0.11 of a cycle in 1 / sigma, too few to read a period).  The
/// reader is the hang's ([`prony`]) on the lid's coordinate, the spring's
/// constant moment dropping out of its differences.  Green since the joint
/// spring runs (rung X.4).
struct TorsionSwing;

impl Case for TorsionSwing {
    fn name(&self) -> &'static str {
        "torsion_swing"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Convergence]
    }
    fn dissipations(&self) -> &'static [&'static str] {
        &["damp"]
    }
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let sp = JointSpring::of(scene);
        assert_eq!(sp.joint, "Lid");
        assert!(sp.preloaded, "the swing's spring laid at a preload");
        assert!(sp.q0.abs() > 0.0, "the lid is laid off its spring's rest");
        let b = body(scene, "Lid");
        assert!(b.get("parent").is_none(), "a hinge on the world");
        let g = gravity(scene);
        assert!(
            (dot(axis_of(scene, "Lid"), g).abs() / norm(g) - 1.0).abs() <= 1e-12,
            "the lid's axis along gravity: its weight has no moment"
        );
        let j = hinge_inertia(scene, "Lid");
        let sigma = sp.c / (2.0 * j);
        let wd = (sp.k / j - sigma * sigma).sqrt();
        assert!(wd > 0.0, "the swing rings");
        ringing(sigma, wd, h)
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let (sigma, period) = prony(&out.run.dof("q", "Lid"), 1.0 / out.run.rate());
        vec![sigma, period]
    }
}

// -- contact between patches (rung Q.5, 1.11.0: red; rung Y.1, 1.15.0: in its batch's fields) ------

// The proposal (goal-v1.11.0's item 4; Q.0's appendix A.5, under the owner's rulings of 2026-11-30:
// `scenario.contacts[]`, beside the stops), rewritten at rung Y.1 into goal-v1.15.0's fields on
// Y.0's derivation (its section 5's four pairs, its section 9's cases), which the rungs that run
// it may still rename, the cases moving with it:
//
//   "scenario": {"contacts": [{"name": NAME, "body_a": A, "guide_a": G, "body_b": B,
//                              "guide_b": F, "mu": mu?}]}
//
// - a contact names two declared guides on two bodies, as a stop names two faces and a cord its
//   guides: `guide_a` the convex patch of `body_a`, `guide_b` the surface of `body_b` it meets.
//   The pairs (Y.0's section 5): a point on a face (`guide_a` a `face`, its `point` the point, as
//   a stop's face a is); a cylinder on a face (its axis in the face's plane: a line contact); a
//   cylinder in a bore (a full-turn bore, the axes parallel; the clearance their radii's
//   difference); an edge on a face (`guide_a` an `edge`, a torus).  The two push apart along the
//   surface's normal with a force N >= 0 while they touch, never pull, and slide with Coulomb
//   friction mu N in the tangent plane against their relative slip (MuJoCo's explicit contact
//   `pair` between two primitive geoms with its own friction).  `mu` absent: the friction table's
//   for the two bodies' materials (every case here gives it).  Nothing else collides: a part meets
//   another only at a contact the scene declares;
// - its outputs follow the stops' (`stop_gap`, `stop_force`): tendon.npz `contact_gap` (m) and
//   `contact_normal` (the normal force on a, N), a column a contact, and (the owner's ruling 3 (a))
//   `contact_friction` (the friction force on body a, N) and `contact_point` (m), each a world
//   vector, F x contacts x 3 (x, y, z; rung Y.6), `meta.contacts` naming them (each its `name`) in the
//   scene's order ([`contact_force`], [`contact_friction`]);
// - (the snap-fit, Y.0's M1) each beam is 1.14.0's joint spring on its tip's slide, its
//   `stiffness` the cantilever's 3 E I / L^3 from the case's (E, b, t, L) ([`SNAP_BEAM`], as
//   ruling 7 (a) of 1.14.0 made the living hinge's web the case's constants, [`LIVING_WEB`]), so
//   the snap-fit waits for contact alone.
//
// Today `scenario` refuses a field it does not have by name (`scenario.contacts: expected one of
// scenario's fields: gravity, duration, output_rate, loads, expect, taut, stops; found
// "contacts": ...`, exit 65): `RED` expects `scenario.contacts` of all six.  Gravity is off in
// all six, so each closed form is the contacts' alone.  Rung Y.1 renamed Q.5's five into these six
// (the lever's split into its hold, Static, and its drag, Convergence: Y.0's M5), three of them
// rewritten into the other pairs (Y.0's M2: the latch's nose a point, the pin in a bore beside a
// journal, the detent's nose an edge).
//
// What the catalogue leaves out (goal-v1.11.0's boundary, goal-v1.15.0's): contact in these cases
// is between declared patches, the way a cord meets declared guides.  A mechanism whose parts meet
// wherever their printed shapes touch, at points no one declares (a print-in-place chain's or
// hinge's links knocking together, parts tumbling in a tray, gear teeth meshing as printed rather
// than through a ratio), needs collision between meshes: that is written down on
// `docs/mechanisms.md`, "What the catalogue leaves out", with that finding, and not built here.

/// How far a part must have moved for an onset read to call it moving: a
/// micrometre on a slide, a microradian on a hinge, a thousandth of the
/// smallest guide radius of these cases (0.5 mm) and far above the
/// static tier's `newton_tol` over any of their stiffnesses.
const ONSET: f64 = 1e-6;

/// The snap-fit's beam (Q.0's row 30), the case's constants (rung Y.1,
/// Y.0's M1, as [`LIVING_WEB`] is the living hinge's): its modulus E (Pa),
/// width b, thickness t and length L (m), a printed cantilever whose tip
/// stiffness 3 E I / L^3, I = b t^3 / 12, each beam's joint spring's
/// `stiffness` is asserted to be.
const SNAP_BEAM: [f64; 4] = [3.5e9, 0.005, 0.0015, 0.015];

/// A guide of a body, by its `name`.
fn guide<'a>(scene: &'a Json, body_name: &str, name: &str) -> &'a Json {
    arr(path(body(scene, body_name), &["guides"]))
        .iter()
        .find(|g| g.get("name").and_then(Json::as_str) == Some(name))
        .unwrap_or_else(|| panic!("{body_name} has no guide {name}"))
}

/// A body's frame vector turned into the world, made unit.
fn world_dir(scene: &Json, name: &str, v: [f64; 3]) -> [f64; 3] {
    let w = qrot(body_turn(body(scene, name)), v);
    scale(1.0 / norm(w), w)
}

/// The pair a contact's two guides make (Y.0's section 5's table): `guide_a`'s
/// kind, then `guide_b`'s.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pair {
    /// `face` (its `point`) on a `face`.
    Point,
    /// `cylinder` on a `face`, its axis in the face's plane.
    Cylinder,
    /// `cylinder` in a `bore`.
    Bore,
    /// `edge` (a torus) on a `face`.
    Edge,
}

/// A face guide in the world: its point, unit normal, first in-plane
/// direction (made normal to n) and second, and its extent.
struct FaceAt {
    origin: [f64; 3],
    n: [f64; 3],
    u: [f64; 3],
    v: [f64; 3],
    u0: f64,
    u1: f64,
    v0: f64,
    v1: f64,
}

impl FaceAt {
    fn of(scene: &Json, body_name: &str, g: &Json) -> FaceAt {
        assert_eq!(st(g, "kind"), "face", "{body_name}: a face");
        let origin = body_point(scene, body_name, g.get("point").map_or([0.0; 3], v3));
        let n = world_dir(scene, body_name, v3(path(g, &["normal"])));
        let u_raw = world_dir(scene, body_name, v3(path(g, &["u"])));
        let u = {
            let w = sub(u_raw, scale(dot(u_raw, n), n));
            scale(1.0 / norm(w), w)
        };
        let at = |k: &str| num(path(g, &[k]));
        FaceAt {
            origin,
            n,
            u,
            v: cross(n, u),
            u0: at("u0"),
            u1: at("u1"),
            v0: at("v0"),
            v1: at("v1"),
        }
    }
    /// Whether a point of the face's plane lies within its extent.
    fn holds(&self, p: [f64; 3]) -> bool {
        let d = sub(p, self.origin);
        (self.u0..=self.u1).contains(&dot(d, self.u))
            && (self.v0..=self.v1).contains(&dot(d, self.v))
    }
}

/// A contact as the proposal writes it (the section's head), with its
/// geometry at the pose by Y.0's section 5.
struct Contact {
    name: String,
    a: String,
    b: String,
    pair: Pair,
    mu: f64,
    /// The unit normal in the world from b's surface toward a: the normal
    /// force on a is +N n, on b -N n.
    n: [f64; 3],
    /// The touching point, on b's surface (the found point).
    p: [f64; 3],
    /// a's patch's radius (a point's 0, a cylinder's, an edge's tube's).
    r: f64,
    /// b's bore's radius (a face's 0).
    big_r: f64,
    /// a's patch's centre (a point's the point, a cylinder's and an
    /// edge's guide `point`) and its unit axis (a point's, its face's
    /// normal) in the world.
    centre: [f64; 3],
    axis: [f64; 3],
    /// The gap at the pose.
    gap: f64,
    /// b's face (the face pairs).
    face: Option<FaceAt>,
}

impl Contact {
    fn face(&self) -> &FaceAt {
        self.face
            .as_ref()
            .unwrap_or_else(|| panic!("{}: a pair on a face", self.name))
    }
}

/// The scene's contacts, in its order, each one of Y.0's four pairs, its
/// gap, normal and found point at the pose in closed form (Y.0's sections
/// 5.1 to 5.4), the found point within both patches.
#[expect(
    clippy::many_single_char_names,
    reason = "the derivation's quantities, named as in the doc"
)]
#[expect(
    clippy::too_many_lines,
    reason = "the four pairs of Y.0's section 5, one arm each, read side by side"
)]
fn contacts(scene: &Json) -> Vec<Contact> {
    arr(path(scene, &["scenario", "contacts"]))
        .iter()
        .map(|c| {
            let name = st(c, "name").to_string();
            let (a, b) = (st(c, "body_a"), st(c, "body_b"));
            assert_ne!(a, b, "{name}: two bodies");
            let (ga, gb) = (
                guide(scene, a, st(c, "guide_a")),
                guide(scene, b, st(c, "guide_b")),
            );
            let mu = num(path(c, &["mu"]));
            assert!(mu >= 0.0, "{name}: a mu >= 0");
            let centre = body_point(scene, a, ga.get("point").map_or([0.0; 3], v3));
            let (pair, n, p, r, big_r, axis, gap, face) = match (st(ga, "kind"), st(gb, "kind")) {
                ("face", "face") => {
                    // Y.0's 5.1: the stop's law, the face's extent clamping the found point
                    let f = FaceAt::of(scene, b, gb);
                    let h = dot(sub(centre, f.origin), f.n);
                    let p = sub(centre, scale(h, f.n));
                    let k = world_dir(scene, a, v3(path(ga, &["normal"])));
                    (Pair::Point, f.n, p, 0.0, 0.0, k, h, Some(f))
                }
                ("cylinder", "face") => {
                    // Y.0's 5.2: the axis in the plane, the generator facing it
                    let f = FaceAt::of(scene, b, gb);
                    let k = world_dir(scene, a, v3(path(ga, &["axis"])));
                    assert!(
                        dot(k, f.n).abs() <= 1e-12,
                        "{name}: the cylinder's axis in the face's plane (a line contact)"
                    );
                    let r = num(path(ga, &["radius"]));
                    let h = dot(sub(centre, f.origin), f.n);
                    let p = sub(centre, scale(h, f.n));
                    let (z0, z1) = (num(path(ga, &["z0"])), num(path(ga, &["z1"])));
                    assert!(
                        (z0..=z1).contains(&dot(sub(p, centre), k)),
                        "{name}: the touching point within the cylinder"
                    );
                    (Pair::Cylinder, f.n, p, r, 0.0, k, h - r, Some(f))
                }
                ("cylinder", "bore") => {
                    // Y.0's 5.3: parallel axes, a full-turn bore, g = (R - r) - |d_perp|
                    let k = world_dir(scene, a, v3(path(ga, &["axis"])));
                    let kb = world_dir(scene, b, v3(path(gb, &["axis"])));
                    assert!(
                        norm(cross(k, kb)) <= 1e-12,
                        "{name}: the pin parallel to its bore"
                    );
                    assert!(
                        gb.get("a0").is_none() && gb.get("a1").is_none(),
                        "{name}: a full-turn bore"
                    );
                    let (r, big_r) = (num(path(ga, &["radius"])), num(path(gb, &["radius"])));
                    assert!(big_r - r > 0.0, "{name}: a clearance R - r > 0");
                    let cb = body_point(scene, b, gb.get("point").map_or([0.0; 3], v3));
                    let d = sub(centre, cb);
                    let d_perp = sub(d, scale(dot(d, kb), kb));
                    assert!(
                        norm(d_perp) > 0.0,
                        "{name}: the pin off the bore's axis, bearing on its wall"
                    );
                    let nh = scale(1.0 / norm(d_perp), d_perp);
                    let p = add(add(cb, scale(dot(d, kb), kb)), scale(big_r, nh));
                    // the two axial ranges overlap along the common axis
                    let (za, zb) = (dot(sub(centre, cb), kb), 0.0);
                    let (a0, a1) = (
                        za + num(path(ga, &["z0"])) * dot(k, kb),
                        za + num(path(ga, &["z1"])) * dot(k, kb),
                    );
                    let (b0, b1) = (zb + num(path(gb, &["z0"])), zb + num(path(gb, &["z1"])));
                    assert!(
                        a0.min(a1).max(b0) < a1.max(a0).min(b1),
                        "{name}: the pin within its bore along the axis"
                    );
                    (
                        Pair::Bore,
                        scale(-1.0, nh),
                        p,
                        r,
                        big_r,
                        k,
                        (big_r - r) - norm(d_perp),
                        None,
                    )
                }
                ("edge", "face") => {
                    // Y.0's 5.4: a torus, the rim's point furthest down the face's normal, the
                    // tube's point below it
                    let f = FaceAt::of(scene, b, gb);
                    let k = world_dir(scene, a, v3(path(ga, &["axis"])));
                    let (rm, rho) = (
                        num(path(ga, &["radius_major"])),
                        num(path(ga, &["radius_minor"])),
                    );
                    assert!(rm > 0.0, "{name}: a torus (radius_major > 0)");
                    for key in ["a0", "a1", "b0", "b1"] {
                        assert!(ga.get(key).is_none(), "{name}: the whole torus, no {key}");
                    }
                    let n_perp = sub(f.n, scale(dot(f.n, k), k));
                    assert!(
                        norm(n_perp) > 1e-12,
                        "{name}: the face not square to the rim's axis (a point, not a circle)"
                    );
                    let m = sub(centre, scale(rm / norm(n_perp), n_perp));
                    let h = dot(sub(m, f.origin), f.n);
                    let p = sub(m, scale(h, f.n));
                    (Pair::Edge, f.n, p, rho, 0.0, k, h - rho, Some(f))
                }
                (ka, kb) => panic!("{name}: a {ka} on a {kb} is no pair of Y.0's section 5"),
            };
            if let Some(f) = &face {
                assert!(
                    f.holds(p),
                    "{name}: the touching point within the face's extent"
                );
            }
            Contact {
                name,
                a: a.to_string(),
                b: b.to_string(),
                pair,
                mu,
                n,
                p,
                r,
                big_r,
                centre,
                axis,
                gap,
                face,
            }
        })
        .collect()
}

/// A contact's normal force at every frame (tendon.npz's `contact_normal`,
/// its column by `meta.contacts`).
fn contact_force(out: &Out, name: &str) -> Vec<f64> {
    out.run
        .a("contact_normal")
        .col(out.run.idx("contacts", name))
}

/// A contact's friction force on its body a at frame `i`, a world vector
/// (tendon.npz's `contact_friction`, F x contacts x 3 since rung Y.6, read a
/// row a frame with its trailing axes flattened, so three numbers a contact
/// as Y.4 wrote it; the owner's ruling 3 (a)).
fn contact_friction(out: &Out, name: &str, i: usize) -> [f64; 3] {
    let k = 3 * out.run.idx("contacts", name);
    let row = out.run.a("contact_friction").row(i);
    [row[k], row[k + 1], row[k + 2]]
}

/// A contact's force on its body a along `dir` at frame `i` (N; rung
/// Y.4): its normal force along the face's normal `n` (the world's, at the
/// pose: the face's body a slide, so the normal does not turn) plus its
/// friction (`contact_force`, `contact_friction`).  It is the push the face
/// gives the patch, which a pushed body's own inertia is not part of: the
/// read of a force the contact resists with, where the load that drives the
/// body also accelerates it.
fn contact_push(out: &Out, name: &str, n: [f64; 3], i: usize, dir: [f64; 3]) -> f64 {
    let f = contact_friction(out, name, i);
    dot(add(scale(contact_force(out, name)[i], n), f), dir)
}

/// The contact named `name`.
fn contact_named<'a>(cs: &'a [Contact], name: &str) -> &'a Contact {
    cs.iter()
        .find(|c| c.name == name)
        .unwrap_or_else(|| panic!("no contact {name}"))
}

/// A hinge on the world: (its origin, its unit axis).
fn hinge_on_world(scene: &Json, name: &str) -> ([f64; 3], [f64; 3]) {
    let b = body(scene, name);
    assert_eq!(st(b, "kind"), "hinge", "{name}: a hinge");
    assert!(b.get("parent").is_none(), "{name}: on the world");
    (b.get("position").map_or([0.0; 3], v3), axis_of(scene, name))
}

/// The one load on `name`: its rows (t, force), linear between them.
fn load_rows(scene: &Json, name: &str) -> Vec<(f64, [f64; 3])> {
    let loads: Vec<&Json> = arr(path(scene, &["scenario", "loads"]))
        .iter()
        .filter(|l| st(l, "body") == name)
        .collect();
    assert_eq!(loads.len(), 1, "one load on {name}");
    arr(path(loads[0], &["force"]))
        .iter()
        .map(|r| {
            let x = common::nums(r);
            (x[0], [x[1], x[2], x[3]])
        })
        .collect()
}

/// A load that ramps from zero at t = 0 along one direction: (its unit
/// direction, its rate, N/s).
fn ramp(scene: &Json, name: &str) -> ([f64; 3], f64) {
    let rows = load_rows(scene, name);
    assert!(
        rows.len() == 2 && rows[0].0.abs() <= 0.0 && norm(rows[0].1) <= 0.0 && rows[1].0 > 0.0,
        "{name}'s load: two rows, from zero at t = 0"
    );
    let f = rows[1].1;
    (scale(1.0 / norm(f), f), norm(f) / rows[1].0)
}

/// A load constant through the run: its force.
fn steady_load(scene: &Json, name: &str) -> [f64; 3] {
    let rows = load_rows(scene, name);
    assert!(
        rows.iter().all(|r| norm(sub(r.1, rows[0].1)) <= 0.0),
        "{name}'s load: constant"
    );
    rows[0].1
}

/// The drive on `name`, of type `kind`.
fn drive_on<'a>(scene: &'a Json, name: &str, kind: &str) -> &'a Json {
    let on: Vec<&Json> = arr(path(scene, &["drives"]))
        .iter()
        .filter(|d| st(d, "body") == name)
        .collect();
    assert!(
        on.len() == 1 && st(on[0], "type") == kind,
        "one drive on {name}, a {kind}"
    );
    on[0]
}

/// A motor on `name`: (`T_s`, its duty's rows).
fn motor(scene: &Json, name: &str) -> (f64, Vec<(f64, f64)>) {
    let d = drive_on(scene, name, "motor");
    let duty = arr(path(d, &["duty"]))
        .iter()
        .map(|r| {
            let x = common::nums(r);
            (x[0], x[1])
        })
        .collect();
    (num(path(d, &["stall_torque"])), duty)
}

/// A motor on `name` whose duty ramps from 0: its torque's rate at stall
/// (N m/s), `T_s` u'.
fn motor_ramp(scene: &Json, name: &str) -> f64 {
    let (ts, duty) = motor(scene, name);
    assert!(
        duty.len() == 2 && duty[0].0.abs() <= 0.0 && duty[0].1.abs() <= 0.0 && duty[1].1 > 0.0,
        "{name}'s motor's duty ramps from 0"
    );
    ts * duty[1].1 / duty[1].0
}

/// A motor's torque on `name` at every frame (trajectory.npz's
/// `motor_torque`, a column a body).
fn motor_torque(out: &Out, name: &str) -> Vec<f64> {
    let (shape, torque) = &out.traj["motor_torque"];
    let k = body_index(&out.run.scene, name);
    (0..shape[0]).map(|i| torque[i * shape[1] + k]).collect()
}

fn no_gravity(scene: &Json) {
    assert!(
        norm(gravity(scene)) <= 0.0,
        "gravity off: the closed form is the contact's alone"
    );
}

/// The first frame at which `q` has gone past its value at frame 0 by more
/// than [`ONSET`], the frame before it, and the mean of `f` at the two: an
/// onset read, the onset within one frame.
fn onset(q: &[f64], f: impl Fn(usize) -> f64) -> f64 {
    onset_past(q, ONSET, f)
}

/// [`onset`] past `eps` rather than [`ONSET`] (rung Y.5: the detent's
/// carriage leaving rest, [`REST`]).
fn onset_past(q: &[f64], eps: f64, f: impl Fn(usize) -> f64) -> f64 {
    let i = q
        .iter()
        .position(|x| x - q[0] > eps)
        .unwrap_or_else(|| panic!("the part never moves"));
    assert!(i > 0, "the part moves from the first frame");
    0.5 * (f(i - 1) + f(i))
}

/// How far a part held by stuck contact friction may have moved and still be
/// at rest (m; rung Y.5, Y.4's verifier's note 3): a stick row holds its slip
/// at zero to Newton's tolerance, so a stuck carriage moves by roundoff
/// alone (Y.4's verifier read |x| < 1e-18 m on the detent's to its release),
/// and a part accelerating from rest under a ramp's excess reaches this only
/// `(6 m REST / rate)^(1/3)` after its release, which [`ContactDetent`]'s
/// derive holds under a tenth of its tolerance.
const REST: f64 = 1e-12;

/// The wedge's factor, the push along a slide that drives a nose up a
/// face at the angle a to the travel against a load P across it, with
/// friction mu: F / P = (sin a + mu cos a) / (cos a - mu sin a) (the
/// statics texts' wedge; Bayer's snap-fit W / P = (tan a + mu) / (1 - mu
/// tan a), the same).  The face self-locks (no push frees it) at cos a <=
/// mu sin a, which the cases assert they are not.
fn wedge(sin_a: f64, cos_a: f64, mu: f64) -> f64 {
    assert!(
        (sin_a.hypot(cos_a) - 1.0).abs() <= 1e-12,
        "the face's normal in the plane of the travel and the load"
    );
    assert!(cos_a - mu * sin_a > 0.0, "the face does not self-lock");
    (sin_a + mu * cos_a) / (cos_a - mu * sin_a)
}

/// The lever and its block (Q.0's row 26; Y.0's 9.1): the tip's normal
/// force N = tau / arm, the pull F, the contact's mu, the block's mass,
/// its slide's axis, and the run's length T.
struct LeverTip {
    contact: String,
    n: f64,
    arm: f64,
    mu: f64,
    f: f64,
    m: f64,
    s: [f64; 3],
    t: f64,
}

impl LeverTip {
    /// `Lever`, a hinge on the world, its round tip (a `cylinder`) on
    /// `Block`'s top `face`, held down by a motor at stall (a constant duty
    /// u, so its torque tau = `T_s` |u| whatever the angle, as
    /// [`LivingHinge`]'s); `Block`, a frictionless level slide pulled along
    /// by a constant load F.  The contact is at the hinge's height, so the
    /// contact's friction, along the face, acts on a line through the
    /// hinge axis and has no moment there (asserted).
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn of(scene: &Json) -> LeverTip {
        no_gravity(scene);
        let cs = contacts(scene);
        assert_eq!(cs.len(), 1, "one contact, the tip on the block");
        let c = &cs[0];
        assert_eq!(
            (c.a.as_str(), c.b.as_str(), c.pair),
            ("Lever", "Block", Pair::Cylinder)
        );
        assert!(c.gap.abs() <= 1e-12, "the tip on the face at the pose");
        let (o, axis) = hinge_on_world(scene, "Lever");
        let s = axis_of(scene, "Block");
        assert!(
            dot(c.n, s).abs() <= 1e-12,
            "the face along the block's slide"
        );
        assert!(
            dot(cross(sub(c.p, o), s), axis).abs() <= 1e-12,
            "the contact at the hinge's height: the drag along the face has no moment"
        );
        assert!(
            dot(c.axis, s).abs() <= 1e-12,
            "the tip's axis across the slide: the drag is the friction's t2 = n x axis"
        );
        let arm = dot(cross(sub(c.p, o), c.n), axis);
        let (ts, duty) = motor(scene, "Lever");
        let u = duty[0].1;
        assert!(
            duty.iter().all(|r| (r.1 - u).abs() <= 0.0),
            "a constant duty: the motor at stall holds T_s |u|"
        );
        let n = -ts * u / arm;
        assert!(n > 0.0, "the motor presses the tip on the face");
        let f_vec = steady_load(scene, "Block");
        let f = dot(f_vec, s);
        assert!(
            norm(sub(f_vec, scale(f, s))) <= 1e-12 * f && f > 0.0,
            "the pull along the slide"
        );
        assert!(
            scene.get("tendons").and_then(|t| t.get("joints")).is_none(),
            "the block's slide and the lever's hinge without friction: the drag is the contact's"
        );
        LeverTip {
            contact: c.name.clone(),
            n,
            arm,
            mu: c.mu,
            f,
            m: mass(scene, "Block"),
            s,
            t: num(path(scene, &["scenario", "duration"])),
        }
    }
}

// The proposal (the section's head): scenario.contacts[] = {"name": "tip_on_block", "body_a":
// "Lever", "guide_a": "tip", "body_b": "Block", "guide_b": "top", "mu": mu}; refused today naming
// scenario.contacts (RED).
/// Q.0's row 26 (rung Q.5's `lever_block`; rung Y.1, Y.0's 9.1), "a lever's
/// round tip pressing a sliding block", the block held ([`LeverTip`]): the
/// pull F under the friction's bound mu N, so the tip's friction holds the
/// block where it is:
///
/// - **the block's normal force, N = tau / arm**, the arm the face's
///   normal's moment arm about the hinge (Q.0's M / a = 5 N), read as the
///   contact's `contact_normal` at the run's end;
/// - **the block's drift, 0**: it sticks;
/// - **the friction holding it, F** (along the slide, on the lever: the
///   block's balance F - f . s = 0), below mu N (asserted), read from
///   `contact_friction`.
///
/// Static.  Tolerances: the static tier's `newton_tol`, the lever's
/// balance a torque (over the arm onto N), the block's a force (the drift
/// it makes over the run, `newton_tol` T^2 / m).  Runs since rung Y.4's
/// friction rows.
struct ContactLeverHold;

impl Case for ContactLeverHold {
    fn name(&self) -> &'static str {
        "contact_lever_hold"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Static]
    }
    fn derive(&self, scene: &Json, _h: f64) -> Vec<Expected> {
        let l = LeverTip::of(scene);
        assert!(
            l.f < l.mu * l.n,
            "the pull under the friction's bound mu N: the block held"
        );
        let tol = newton_tol_of(scene);
        vec![
            Expected {
                quantity: label(format!(
                    "block's normal force, tau / arm, arm = {} m, its friction's moment 0 (N; \
                     contact_normal)",
                    l.arm
                )),
                value: l.n,
                tol: tol / l.arm,
            },
            Expected {
                quantity: "block's drift while the tip's friction holds it (m)",
                value: 0.0,
                tol: tol * l.t * l.t / l.m,
            },
            Expected {
                quantity: label(format!(
                    "friction holding the block, the pull F under mu N = {:.6} N, mu = {} (N; \
                     contact_friction along the slide)",
                    l.mu * l.n,
                    l.mu
                )),
                value: l.f,
                tol,
            },
        ]
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let l = LeverTip::of(&out.run.scene);
        let last = out.run.t.len() - 1;
        let x = out.run.dof("q", "Block");
        vec![
            contact_force(out, &l.contact)[last],
            x[last] - x[0],
            dot(contact_friction(out, &l.contact, last), l.s),
        ]
    }
}

// The proposal (the section's head): as `contact_lever_hold`'s, the pull over mu N.
/// Q.0's row 26 dragging (rung Y.1, Y.0's 9.1 and its M5): the lever and
/// block of [`ContactLeverHold`] ([`LeverTip`]), the pull F over mu N, so
/// the block slides under the tip from rest, the tip's friction mu N its
/// only resistance: it accelerates at a = (F - mu N) / m, and
///
/// - **the block's travel at the run's end, a T^2 / 2**.  Backward Euler
///   gives `x_n = a T (T + h) / 2` exactly for a constant acceleration
///   (`v_n = n h a`), so the error is a T h / 2, first order: the
///   convergence tier's ratio 2 at each halving, and the tolerance twice
///   that term.
///
/// The tip's found point moves along the block's face as it slides (a
/// cylinder on a face, the point on b moving: Y.0's 5.2).  Convergence.
/// Runs since rung Y.4's friction rows.
struct ContactLeverDrag;

impl Case for ContactLeverDrag {
    fn name(&self) -> &'static str {
        "contact_lever_drag"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Convergence]
    }
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let l = LeverTip::of(scene);
        assert!(
            l.f > l.mu * l.n,
            "the pull over the friction's bound mu N: the block slides"
        );
        let a = (l.f - l.mu * l.n) / l.m;
        let travel = 0.5 * a * l.t * l.t;
        // the block slides by `travel` under the still tip: the found point moves on the face
        // by -travel along the slide, and stays within the face's extent
        let c = contacts(scene).remove(0);
        let f = c.face();
        let tip = dot(sub(c.p, f.origin), f.u) - travel * dot(l.s, f.u);
        assert!(
            (f.u0..=f.u1).contains(&tip),
            "the tip still on the block's face at the run's end"
        );
        vec![Expected {
            quantity: label(format!(
                "block's travel dragged under the tip, a T^2 / 2, a = (F - mu N) / m = {a:.6} \
                 m/s^2, mu N = {:.6} N (m)",
                l.mu * l.n
            )),
            value: travel,
            tol: a * l.t * h,
        }]
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let x = out.run.dof("q", "Block");
        vec![x[x.len() - 1] - x[0]]
    }
}

/// The pin in its slot (Q.0's row 27; Y.0's 9.2): the slot's dead travel 2
/// (R - r), the driver's turn time, the follower's mass, T.
struct SlotPlay {
    /// The slot's radial clearance R - r, and the dead travel 2 (R - r).
    clearance: f64,
    dead: f64,
    turn: f64,
    follower_mass: f64,
    t: f64,
}

impl SlotPlay {
    fn of(scene: &Json) -> SlotPlay {
        no_gravity(scene);
        let cs = contacts(scene);
        assert_eq!(cs.len(), 1, "the pin in its slot");
        // the dead travel: the pin of a prescribed slide in the bore of a slide held by its drag
        let slot = contact_named(&cs, "pin_in_slot");
        assert_eq!(
            (slot.a.as_str(), slot.b.as_str(), slot.pair),
            ("Driver", "Follower", Pair::Bore)
        );
        let s = axis_of(scene, "Driver");
        assert!(
            norm(sub(axis_of(scene, "Follower"), s)) <= 0.0,
            "the two slides on one axis"
        );
        assert!(
            slot.gap.abs() <= 1e-12 && (dot(slot.n, s) + 1.0).abs() <= 1e-12,
            "the pin bearing on the slot's forward wall at the pose, the clearance behind it"
        );
        // the pair's friction plane is the pin's axis and n x axis: neither moves a slide, so
        // the slot's mu carries nothing and the dead travel is the clearance's alone (Y.0's 9.2)
        assert!(
            dot(slot.axis, s).abs() <= 1e-12 && dot(cross(slot.n, slot.axis), s).abs() <= 1e-12,
            "the slot's friction rows move neither slide"
        );
        let clearance = slot.big_r - slot.r;
        let d = drive_on(scene, "Driver", "angle");
        let rows: Vec<(f64, f64)> = arr(path(d, &["angle"]))
            .iter()
            .map(|r| {
                let x = common::nums(r);
                (x[0], x[1])
            })
            .collect();
        assert!(
            rows.len() == 3
                && rows[0].1.abs() <= 0.0
                && rows[1].1 > 0.0
                && rows[1].1 - rows[2].1 > 2.0 * clearance,
            "the driver forward, then back further than the play"
        );
        let drag = arr(path(scene, &["tendons", "joints"]))
            .iter()
            .find(|j| st(j, "body") == "Follower")
            .map_or(0.0, |j| num(path(j, &["drag"])));
        assert!(drag > 0.0, "the follower held by its drag");
        SlotPlay {
            clearance,
            dead: 2.0 * clearance,
            turn: rows[1].0,
            follower_mass: mass(scene, "Follower"),
            t: num(path(scene, &["scenario", "duration"])),
        }
    }
}

/// The journal in its bearing (Q.0's row 27's second half; Y.0's 9.2, M2;
/// rung Y.3 split it from the slot): the journal's normal force N (the
/// bushing's pull), its mu, its radius r, the break-away torque mu N r and
/// its motor's ramp.
struct Journal {
    n: f64,
    mu: f64,
    r: f64,
    breakaway: f64,
    rate: f64,
}

impl Journal {
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn of(scene: &Json) -> Journal {
        no_gravity(scene);
        let cs = contacts(scene);
        assert_eq!(cs.len(), 1, "the journal in its bearing");
        // a shaft turning about its own axis in the bore of a slide pulled across it
        let j = contact_named(&cs, "journal_in_bearing");
        assert_eq!(
            (j.a.as_str(), j.b.as_str(), j.pair),
            ("Shaft", "Bushing", Pair::Bore)
        );
        assert!(j.gap.abs() <= 1e-12, "the journal bearing at the pose");
        let (o, k) = hinge_on_world(scene, "Shaft");
        assert!(
            norm(cross(k, j.axis)) <= 1e-12 && norm(cross(sub(j.centre, o), k)) <= 1e-15,
            "the shaft turns about the journal's own axis"
        );
        let sb = axis_of(scene, "Bushing");
        assert!(
            (dot(sb, j.n).abs() - 1.0).abs() <= 1e-12,
            "the bushing slides along the normal"
        );
        let f_vec = steady_load(scene, "Bushing");
        // the bushing's balance: its pull f and the journal's push -N n
        let n = dot(f_vec, j.n);
        assert!(
            n > 0.0 && norm(sub(f_vec, scale(n, j.n))) <= 1e-12 * n,
            "the bushing pulled onto the journal along the normal"
        );
        assert!(
            scene
                .get("tendons")
                .and_then(|t| t.get("joints"))
                .map_or(&[][..], arr)
                .iter()
                .all(|t| !["Shaft", "Bushing"].contains(&st(t, "body"))),
            "the shaft's hinge and the bushing's slide without friction: the torque is the \
             contact's"
        );
        // the friction's arm about the shaft's axis: the found point's distance from it
        let r = norm(cross(sub(j.p, o), k));
        assert!(
            (r - j.r).abs() <= 1e-15,
            "the friction's arm the journal's radius"
        );
        let rate = motor_ramp(scene, "Shaft");
        let breakaway = j.mu * n * r;
        let t = num(path(scene, &["scenario", "duration"]));
        assert!(
            breakaway / rate < t,
            "the ramp passes the break-away torque within the run"
        );
        Journal {
            n,
            mu: j.mu,
            r,
            breakaway,
            rate,
        }
    }
}

// The proposal (the section's head): scenario.contacts[] = {"name": "pin_in_slot", "body_a":
// "Driver", "guide_a": "pin", "body_b": "Follower", "guide_b": "slot", "mu": 0.2}, a cylinder in
// a bore; runs since rung Y.3 (off RED).
/// Q.0's row 27 (rung Q.5's `pin_slot`; rung Y.1, Y.0's 9.2; rung Y.3 moved
/// its journal to [`ContactJournal`]), "a pin in a slot with play"
/// ([`SlotPlay`]): `Driver`, a slide whose position a drive prescribes (an
/// `angle` drive, read in metres on a slide), carries a pin of radius r (a
/// `cylinder` across the travel) in `Follower`'s slot, a `bore` of radius
/// R; the follower, a slide held by a Coulomb `drag`, moves only when the
/// pin pushes it.  The driver pushes forward, the pin on the slot's forward
/// wall, then reverses: it crosses the slot before it bears on the back wall
/// and the follower comes back.  **The slot's dead travel, 2 (R - r)** (the
/// radial clearance R - r is the pair's gap at concentric; Q.0's 0.001 m),
/// read as the driver's back travel less the follower's, from the driver's
/// turn to the run's end (whatever the follower coasted after the turn).
/// The slot's friction moves neither slide (asserted): its two rows are
/// null rows, so its `mu` (Y.1's 0.2; rung Y.3 ran it at 0, before the
/// friction rows, and rung Y.4 put it back) carries nothing, and the run is
/// the same to the byte at 0 and at 0.2 (rung Y.4's record).
///
/// Static.  Tolerance: the drift a residual of `newton_tol` makes on the
/// follower over the run, `newton_tol` T^2 / m.
struct ContactPinSlot;

impl Case for ContactPinSlot {
    fn name(&self) -> &'static str {
        "contact_pin_slot"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Static]
    }
    fn derive(&self, scene: &Json, _h: f64) -> Vec<Expected> {
        let p = SlotPlay::of(scene);
        let tol = newton_tol_of(scene);
        vec![Expected {
            quantity: label(format!(
                "slot's dead travel, 2 (R - r), its radial clearance R - r = {} m, the driver's \
                 back travel less the follower's (m)",
                p.clearance
            )),
            value: p.dead,
            tol: tol * p.t * p.t / p.follower_mass,
        }]
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let p = SlotPlay::of(&out.run.scene);
        let (i, last) = (frame_at(out, p.turn), out.run.t.len() - 1);
        let (xd, xf) = (out.run.dof("q", "Driver"), out.run.dof("q", "Follower"));
        vec![(xd[i] - xd[last]) - (xf[i] - xf[last])]
    }
}

// The proposal (the section's head): scenario.contacts[] = {"name": "journal_in_bearing",
// "body_a": "Shaft", "guide_a": "journal", "body_b": "Bushing", "guide_b": "bearing", "mu": mu},
// a cylinder in a bore with friction; refused naming its mu (RED) until the contacts' friction.
/// Q.0's row 27's second half (rung Y.1's journal in `contact_pin_slot`,
/// Y.0's 9.2 and its M2; rung Y.3 made it a case of its own, so that the
/// slot's dead travel runs on the normal row while this waits for the
/// friction), "the torque to turn a shaft in its bearing" ([`Journal`]):
/// `Shaft`, a hinge on the world about its journal's own axis, in
/// `Bushing`'s bearing (a `bore`), the bushing a slide pulled across the
/// shaft by a constant load, so the journal carries N; a motor on the shaft
/// ramps its torque from zero.  **The break-away torque, mu N r**, read as
/// the motor's torque at the frame the shaft has turned [`ONSET`]: the
/// friction of a pin in a bore (Y.0's 5.3, its t2 = n x axis, the shaft's
/// torque over r).
///
/// Static.  Tolerance: the ramp's step over one frame and `newton_tol` r.
/// Runs since rung Y.4's friction rows.
struct ContactJournal;

impl Case for ContactJournal {
    fn name(&self) -> &'static str {
        "contact_journal"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Static]
    }
    fn derive(&self, scene: &Json, _h: f64) -> Vec<Expected> {
        let p = Journal::of(scene);
        let tol = newton_tol_of(scene);
        let frame = 1.0 / num(path(scene, &["scenario", "output_rate"]));
        vec![Expected {
            quantity: label(format!(
                "journal's break-away torque, mu N r, mu = {}, N = {} N, r = {} m (N m; \
                 motor_torque)",
                p.mu, p.n, p.r
            )),
            value: p.breakaway,
            tol: p.rate * frame + tol * p.r,
        }]
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let torque = motor_torque(out, "Shaft");
        vec![onset(&out.run.dof("q", "Shaft"), |k| torque[k].abs())]
    }
}

/// The latch's numbers (Q.0's row 28; Y.0's 9.3): the contact, the bar's
/// pull F, the friction's arm d and the normal force's signed arm e in the
/// opening sense, the tooth's mu, the release torque F (mu d - e), and its
/// motor's ramp.
struct Latch {
    contact: String,
    f: f64,
    d: f64,
    e: f64,
    mu: f64,
    release: f64,
    /// The motor's torque's rate at stall (N m/s), `T_s` u'.
    rate: f64,
    bar_axis: [f64; 3],
    bar_mass: f64,
}

impl Latch {
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn of(scene: &Json) -> Latch {
        no_gravity(scene);
        let cs = contacts(scene);
        assert_eq!(
            cs.len(),
            1,
            "one contact, the bar's nose on the hook's tooth"
        );
        let c = &cs[0];
        assert_eq!(
            (c.a.as_str(), c.b.as_str(), c.pair),
            ("Bar", "Hook", Pair::Point)
        );
        assert!(
            c.gap.abs() <= 1e-12,
            "the bar caught on the tooth at the pose"
        );
        let (o, axis) = hinge_on_world(scene, "Hook");
        let s = axis_of(scene, "Bar");
        assert!(
            (dot(c.n, s).abs() - 1.0).abs() <= 1e-12,
            "the tooth across the bar's travel: the normal force is the pull"
        );
        let f_vec = steady_load(scene, "Bar");
        let f = -dot(f_vec, c.n);
        assert!(
            f > 0.0 && norm(sub(f_vec, scale(-f, c.n))) <= 1e-12 * f,
            "the bar pulled into the tooth, along its slide"
        );
        let arm = sub(c.p, o);
        // the bar pushes the tooth against its normal; a positive turn about the axis opens the hook
        let e = dot(cross(arm, scale(-1.0, c.n)), axis);
        assert!(
            e < 0.0,
            "the normal force's line on the closing side: the latch holds"
        );
        let slip = cross(axis, arm);
        let t = {
            let w = sub(slip, scale(dot(slip, c.n), c.n));
            scale(1.0 / norm(w), w)
        };
        let d = dot(cross(arm, t), axis);
        assert!(d > 0.0, "opening slides the tooth along the nose");
        let stops = arr(path(scene, &["scenario", "stops"]));
        assert!(
            stops.len() == 1 && st(&stops[0], "body_b") == "Hook",
            "the hook closed on its seat, a stop"
        );
        let release = f * (c.mu * d - e);
        let rate = motor_ramp(scene, "Hook");
        assert!(
            release / rate < num(path(scene, &["scenario", "duration"])),
            "the ramp passes the release torque within the run"
        );
        Latch {
            contact: c.name.clone(),
            f,
            d,
            e,
            mu: c.mu,
            release,
            rate,
            bar_axis: s,
            bar_mass: mass(scene, "Bar"),
        }
    }
    /// When the hold is read (rung Q.6: Q.5's verify, minor note 2): where the motor's torque is
    /// half the pull's own closing moment, `T_s` u = F |e| / 2, so the seat still carries the
    /// other half and the hook is not on the edge of lifting (at half the release time, as Q.5 read
    /// it, the torque was 0.5 F (mu d - e), which at Q.5's numbers is F |e| exactly, the seat's
    /// reaction 0).
    fn hold_time(&self) -> f64 {
        -0.5 * self.f * self.e / self.rate
    }
}

// The proposal (the section's head): scenario.contacts[] = {"name": "nose_on_tooth", "body_a":
// "Bar", "guide_a": "nose", "body_b": "Hook", "guide_b": "tooth", "mu": mu}, the nose a point (a
// `face` guide of the bar, its `point`); refused today naming scenario.contacts (RED).
/// Q.0's row 28 (rung Q.5's `latch_hook`; rung Y.1, Y.0's 9.3 and its M2:
/// the nose a point on a face), "a latch hook catching a bar" ([`Latch`]):
/// `Hook`, a hinge on the world closed on its seat (a stop), its `tooth`
/// face across the travel of `Bar`, a slide pulled into the tooth by a
/// constant load F at its nose, a point (the `point` of the bar's `nose`
/// face).  The normal force's line passes the hinge on the closing side, at
/// the signed arm e < 0 in the opening sense (Q.0's -0.002 m), so the pull
/// shuts the hook; opening it slides the tooth along the nose, the
/// friction mu N at the arm d (0.01 m).  A motor on the hook ramps its
/// torque from zero (`T_s` u(t), at stall):
///
/// - **the latch's holding force: it holds F with no torque**, read as the
///   contact's normal force where the motor's torque is half F |e|, the
///   pull's own closing moment ([`Latch::hold_time`]: the seat still
///   carries the hook there), with the bar's drift 0 there;
/// - **the release torque, F (mu d - e)** (Q.0's 0.08 N m), read as the
///   motor's torque at the frame the hook leaves its seat by [`ONSET`].
///
/// Static.  Tolerances: the static tier's `newton_tol` (a force on the
/// bar; the drift it makes over the time, `newton_tol` t^2 / m), and on
/// the release the ramp's step over one frame besides.  Runs since rung
/// Y.4's friction rows.
struct ContactLatch;

impl Case for ContactLatch {
    fn name(&self) -> &'static str {
        "contact_latch"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Static]
    }
    fn derive(&self, scene: &Json, _h: f64) -> Vec<Expected> {
        let l = Latch::of(scene);
        let tol = newton_tol_of(scene);
        let t_hold = l.hold_time();
        let frame = 1.0 / num(path(scene, &["scenario", "output_rate"]));
        assert!(t_hold >= frame, "the hold read on a frame after the first");
        vec![
            Expected {
                quantity: label(format!(
                    "latch's holding force, the bar's pull F held shut by its own moment F |e| = \
                     {:.6} N m at t = {t_hold:.6} s, the motor's torque there half of it: N's arm e \
                     = {} m closes it (N; contact_normal)",
                    -l.f * l.e,
                    l.e
                )),
                value: l.f,
                tol,
            },
            Expected {
                quantity: "bar's drift while the latch holds (m)",
                value: 0.0,
                tol: tol * t_hold * t_hold / l.bar_mass,
            },
            Expected {
                quantity: label(format!(
                    "latch's release torque, F (mu d - e), mu = {}, d = {} m, e = {} m (N m)",
                    l.mu, l.d, l.e
                )),
                value: l.release,
                tol: l.rate * frame + tol * l.d,
            },
        ]
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let l = Latch::of(&out.run.scene);
        let i = frame_at(out, l.hold_time());
        let drift = dot(
            sub(
                point_at(out, "Bar", [0.0; 3], i),
                point_at(out, "Bar", [0.0; 3], 0),
            ),
            l.bar_axis,
        );
        let torque = motor_torque(out, "Hook");
        let release = onset(&out.run.dof("q", "Hook"), |k| torque[k].abs());
        vec![contact_force(out, &l.contact)[i], drift, release]
    }
}

/// The detent's numbers (Q.0's row 29; Y.0's 9.4): the flank the pull
/// drives into the nose (its contact), the spring's preload P on the nose,
/// the flank's angle a to the travel (its sine and cosine), the flank's
/// mu, the flank's normal force N = P / (cos a - mu sin a) and the release
/// force N (sin a + mu cos a), the carriage's pull's rate; the flank's
/// normal in the world and the carriage's travel (rung Y.4: the release is
/// read as the flank's own push along the travel, [`contact_push`]).
struct Notch {
    flank: String,
    normal: [f64; 3],
    travel: [f64; 3],
    p: f64,
    sin_a: f64,
    cos_a: f64,
    mu: f64,
    n: f64,
    release: f64,
    rate: f64,
}

impl Notch {
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn of(scene: &Json) -> Notch {
        no_gravity(scene);
        let z = axis_of(scene, "Plunger");
        let (dir, rate) = ramp(scene, "Carriage");
        let s = axis_of(scene, "Carriage");
        assert!(
            dot(z, s).abs() <= 1e-12 && norm(sub(dir, s)) <= 1e-12,
            "the plunger across the carriage's travel, the pull along it"
        );
        let sps = arr(path(scene, &["tendons", "springs"]));
        assert_eq!(sps.len(), 1, "one spring, the plunger's");
        let spring = &sps[0];
        assert!(
            st(spring, "body_a") == "Plunger" && spring.get("body_b").is_none(),
            "the plunger's spring on the world"
        );
        let line = sub(
            v3(path(spring, &["point_b"])),
            body_point(scene, "Plunger", v3(path(spring, &["point_a"]))),
        );
        assert!(
            norm(sub(line, scale(dot(line, z), z))) <= 1e-15 && dot(line, z) > 0.0,
            "the spring along the plunger, its far end up the plunger's axis"
        );
        // a compressed spring (its force at the lay, positive stretched, < 0) pushes the plunger
        // away from its far end, down into the V
        let p = -num(path(spring, &["preload"]));
        assert!(p > 0.0, "a preload pressing the nose into the V");
        let cs = contacts(scene);
        assert_eq!(cs.len(), 2, "the nose against each flank of the V");
        for c in &cs {
            assert_eq!(
                (c.a.as_str(), c.b.as_str(), c.pair),
                ("Plunger", "Carriage", Pair::Edge)
            );
            assert!(
                c.gap.abs() <= 1e-12,
                "{}: the nose seated on both flanks at the pose",
                c.name
            );
            assert!(
                norm(cross(c.axis, z)) <= 1e-12,
                "{}: the nose's rim about the plunger's axis",
                c.name
            );
        }
        // the flank the pull drives into the nose: its normal along the pull
        let flank: Vec<&Contact> = cs.iter().filter(|c| dot(c.n, s) > 0.0).collect();
        assert_eq!(flank.len(), 1, "one flank resists the pull");
        let c = flank[0];
        let (sin_a, cos_a) = (dot(c.n, s), dot(c.n, z));
        let k = wedge(sin_a, cos_a, c.mu);
        let n = p / (cos_a - c.mu * sin_a);
        let release = p * k;
        assert!(
            release / rate < num(path(scene, &["scenario", "duration"])),
            "the pull passes the release force within the run"
        );
        Notch {
            flank: c.name.clone(),
            normal: c.n,
            travel: s,
            p,
            sin_a,
            cos_a,
            mu: c.mu,
            n,
            release,
            rate,
        }
    }
}

// The proposal (the section's head): scenario.contacts[] = the nose against each flank of the V,
// {"name": "nose_on_left" | "nose_on_right", "body_a": "Plunger", "guide_a": "nose", "body_b":
// "Carriage", "guide_b": "left" | "right", "mu": mu}, the nose an `edge` (a torus about the
// plunger's axis); refused today naming scenario.contacts (RED).
/// Q.0's row 29 (rung Q.5's `detent`; rung Y.1, Y.0's 9.4 and its M2: the
/// nose an edge on a face), "a detent: a spring-loaded nose in a V notch"
/// ([`Notch`]): `Plunger`, a slide across the travel pressed down by a
/// spring at its preload P (a linear spring between points), seats its
/// round nose (an `edge`, a torus of rim radius `radius_major` and tube
/// `radius_minor` about the plunger's axis) in a V of two `face`s on
/// `Carriage`, a slide pulled along by a load ramping from zero.  The
/// flank the pull drives into the nose is at the angle a to the travel (30
/// deg); as the carriage starts to move, the nose rides up that flank and
/// leaves the other, the friction mu N down the flank against it:
///
/// - across the travel, the plunger's balance at the onset (the spring at
///   its preload): N (cos a - mu sin a) = P, so **the flank's normal force
///   N = P / (cos a - mu sin a)**, read as its contact's `contact_normal` at
///   the release;
/// - along it, **the release force F = N (sin a + mu cos a) = P (sin a + mu
///   cos a) / (cos a - mu sin a)** (Q.0's 4.39414 N; [`wedge`]), read as
///   the flank's own push on the nose along the travel, its normal force
///   and its friction ([`contact_push`]), at the frame the carriage has
///   moved [`ONSET`].
///
/// Rung Y.4's finding on Y.1's read, the load at that frame: the carriage
/// is stuck until the load reaches F, then accelerates from rest under the
/// load's excess over F, which grows at the ramp's rate, so it has moved
/// `ONSET` only `(6 m ONSET / rate)^(1/3)` later (m the carriage's 0.1 kg
/// with the plunger's share, `m_c + m_p W tan a` = 0.105 kg: 3.98 ms, the
/// load 0.0398 N past F, four times the frame's step).  The run read
/// 4.4350 N there, 0.0409 over F: the carriage's inertia, not the
/// contact's.  The flank's push is the force the detent resists with, and
/// the load's excess is not part of it.
///
/// Rung Y.5 (Y.4's verifier's note 3): the flank's push is tied to its
/// normal force by the friction law at its bound, `N (sin a + mu cos a)`, so
/// the two rows above check the friction's bound, not the load at which the
/// carriage lets go.  A third row reads that load, `rate t` at the last
/// frame the carriage is at rest (moved no more than [`REST`]) and the
/// first it has moved past it, their mean: the release within one frame,
/// against the same F.  Its lag, `(6 m REST / rate)^(1/3)` with the mass
/// above, is held under a tenth of the tolerance (the derive asserts it).
///
/// The answer reads the flank's normal alone: the edge moves the found
/// point (Y.0's 5.4: 2.02 mm up the flank), not the force.  Static.
/// Tolerances: the ramp's step over one frame, carried onto N by N / F,
/// besides the static tier's `newton_tol`.  The run ends 0.06 s past the
/// release (Y.0's deferred note: the plunger, with no floor, falls behind
/// the flank once clear).  Runs since rung Y.4's friction rows.
struct ContactDetent;

impl Case for ContactDetent {
    fn name(&self) -> &'static str {
        "contact_detent"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Static]
    }
    fn derive(&self, scene: &Json, _h: f64) -> Vec<Expected> {
        let d = Notch::of(scene);
        let tol = newton_tol_of(scene);
        let frame = 1.0 / num(path(scene, &["scenario", "output_rate"]));
        let f_tol = d.rate * frame + tol;
        // the load's lag past F at the read of rest (REST): the carriage with the plunger's share
        // through the wedge, m_c + m_p W tan a, from rest under the excess rate t
        let m =
            mass(scene, "Carriage") + mass(scene, "Plunger") * d.release / d.p * d.sin_a / d.cos_a;
        let lag = (6.0 * m * REST / d.rate).cbrt() * d.rate;
        assert!(
            lag <= 0.1 * f_tol,
            "the rest read's lag {lag:e} N within a tenth of {f_tol:e} N"
        );
        vec![
            Expected {
                quantity: label(format!(
                    "flank's normal force at the release, P / (cos a - mu sin a), P = {} N, a = \
                     {:.6} rad, mu = {} (N; contact_normal)",
                    d.p,
                    d.sin_a.atan2(d.cos_a),
                    d.mu
                )),
                value: d.n,
                tol: f_tol * d.n / d.release,
            },
            Expected {
                quantity: "carriage's release force, N (sin a + mu cos a) = P (sin a + mu cos a) \
                           / (cos a - mu sin a) (N)",
                value: d.release,
                tol: f_tol,
            },
            Expected {
                quantity: "carriage's load at the release, its last frame at rest and its first \
                           moved, against F (N)",
                value: d.release,
                tol: f_tol,
            },
        ]
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let d = Notch::of(&out.run.scene);
        let t = &out.run.t;
        let x = out.run.dof("q", "Carriage");
        let release = onset(&x, |k| d.rate * t[k]);
        let i = frame_at(out, release / d.rate);
        vec![
            contact_force(out, &d.flank)[i],
            contact_push(out, &d.flank, d.normal, i, d.travel),
            onset_past(&x, REST, |k| d.rate * t[k]),
        ]
    }
}

/// One of the snap-fit's two pairs (Q.0's row 30; Y.0's 9.5): a tip, a
/// slide across the insertion on its beam's joint spring, against one face
/// of the lip on a catch pushed along by a ramping load.
struct SnapPair {
    spring: String,
    /// The beam's tip stiffness, 3 E I / L^3.
    k: f64,
    /// The lip's undercut: how far the face lifts the tip from where the
    /// nose rests at the pose to the face's end.
    y: f64,
    sin_a: f64,
    cos_a: f64,
    mu: f64,
    /// The push over the face, P (sin a + mu cos a) / (cos a - mu sin a).
    force: f64,
    rate: f64,
    /// Rung Y.4's read ([`SnapPair::push_at_crest`]): the contact's name,
    /// its face's normal, origin, first direction and end `u1` in the world
    /// at the pose, the catch and its push's direction.
    contact: String,
    normal: [f64; 3],
    origin: [f64; 3],
    u: [f64; 3],
    u1: f64,
    catch: String,
    dir: [f64; 3],
    /// The most the tip's own inertia adds to the face's push before the
    /// crest (N): `W m_t tan a` times the catch's largest acceleration
    /// under the ramp from rest, `rate w / k_eff`, the catch and the tip a
    /// linear oscillator on the face, `(m_c + W m_t tan a) x'' + W k tan a
    /// x = rate t` (W the wedge, `w^2` its stiffness over its mass), whose
    /// response is `x = rate (t - sin(w t) / w) / k_eff`.
    tip_inertia: f64,
}

impl SnapPair {
    /// The face's push on the nose along the catch's push at the crest (N;
    /// rung Y.4): [`contact_push`] at the two last frames whose found point
    /// is on the face, extrapolated along the face's `u` to its end `u1`
    /// (the face carried with the catch, a slide).  On the face the push is
    /// `W (k z + m_t z'')`, linear in u but for the tip's inertia, so the
    /// line through two frames meets the crest's `W k y` within
    /// `tip_inertia` (Y.0's 9.5: nothing is read past the crest).
    fn push_at_crest(&self, out: &Out) -> f64 {
        let xc = out.run.dof("q", &self.catch);
        let travel = axis_of(&out.run.scene, &self.catch);
        let col = 3 * out.run.idx("contacts", &self.contact);
        let pts = out.run.a("contact_point");
        let normal = contact_force(out, &self.contact);
        let u_at = |i: usize| {
            let row = pts.row(i);
            let origin = add(self.origin, scale(xc[i] - xc[0], travel));
            dot(sub([row[col], row[col + 1], row[col + 2]], origin), self.u)
        };
        let end = (0..xc.len())
            .find(|&i| u_at(i) >= self.u1 - 1e-12)
            .unwrap_or_else(|| panic!("{}: the nose reaches the crest", self.contact));
        let on: Vec<usize> = (0..end).filter(|&i| normal[i] > 0.0).collect();
        let [a, b] = on[on.len() - 2..] else {
            panic!("{}: two frames pushing on the face", self.contact)
        };
        let (fa, fb) = (
            contact_push(out, &self.contact, self.normal, a, self.dir),
            contact_push(out, &self.contact, self.normal, b, self.dir),
        );
        let (ua, ub) = (u_at(a), u_at(b));
        fb + (fb - fa) / (ub - ua) * (self.u1 - ub)
    }
}

/// The snap-fit's pairs, in the scene's contacts' order: insertion, then
/// retention.
#[expect(
    clippy::many_single_char_names,
    reason = "the derivation's quantities, named as in the doc"
)]
fn snap_pairs(scene: &Json) -> Vec<SnapPair> {
    no_gravity(scene);
    let sps = arr(path(scene, &["tendons", "springs"]));
    let [modulus, width, thick, length] = SNAP_BEAM;
    let beam = 3.0 * modulus * (width * thick.powi(3) / 12.0) / length.powi(3);
    contacts(scene)
        .iter()
        .map(|c| {
            assert_eq!(c.pair, Pair::Cylinder, "{}: a round nose on a face", c.name);
            assert!(
                c.gap.abs() <= 1e-12,
                "{}: the nose on the lip's face at the pose",
                c.name
            );
            let z = axis_of(scene, &c.a);
            let s = axis_of(scene, &c.b);
            assert!(
                dot(z, s).abs() <= 1e-12,
                "{}: the tip across the insertion",
                c.a
            );
            let (dir, rate) = ramp(scene, &c.b);
            assert!(
                (dot(dir, s).abs() - 1.0).abs() <= 1e-12,
                "{}: the catch pushed along its slide",
                c.b
            );
            let spring = sps
                .iter()
                .find(|sp| sp.get("joint").and_then(Json::as_str) == Some(c.a.as_str()))
                .unwrap_or_else(|| panic!("{}: its beam's joint spring", c.a));
            for key in ["body_a", "point_a", "body_b", "point_b", "rest_length"] {
                assert!(
                    spring.get(key).is_none(),
                    "{}: its beam a spring on the tip's joint, not between points: no {key}",
                    c.a
                );
            }
            assert!(
                spring.get("preload").is_none()
                    && spring.get("rest").is_none_or(|r| num(r).abs() <= 0.0)
                    && spring.get("damping").is_none(),
                "{}: its beam undamped, at rest at the pose",
                c.a
            );
            let k = num(path(spring, &["stiffness"]));
            assert!(
                (k - beam).abs() <= 4.0 * f64::EPSILON * beam,
                "{}: the scene's stiffness {k} is the beam's 3 E I / L^3 = {beam}",
                c.a
            );
            let f = c.face();
            let y = dot(sub(add(f.origin, scale(f.u1, f.u)), c.p), z);
            assert!(y > 0.0, "{}: the face lifts the tip", c.a);
            // the face the push drives into the nose: its normal along the push
            let (sin_a, cos_a) = (dot(c.n, dir), dot(c.n, z));
            let w = wedge(sin_a, cos_a, c.mu);
            let force = k * y * w;
            let (m_t, m_c) = (mass(scene, &c.a), mass(scene, &c.b));
            let k_eff = w * k * sin_a / cos_a;
            let omega = (k_eff / (m_c + w * m_t * sin_a / cos_a)).sqrt();
            let tip_inertia = w * m_t * sin_a / cos_a * rate * omega / k_eff;
            assert!(
                force / rate < num(path(scene, &["scenario", "duration"])),
                "{}: the push passes the lip within the run",
                c.b
            );
            SnapPair {
                spring: st(spring, "name").to_string(),
                k,
                y,
                sin_a,
                cos_a,
                mu: c.mu,
                force,
                rate,
                contact: c.name.clone(),
                normal: c.n,
                origin: f.origin,
                u: f.u,
                u1: f.u1,
                catch: c.b.clone(),
                dir,
                tip_inertia,
            }
        })
        .collect()
}

// The proposal (the section's head): scenario.contacts[] = each tip's nose against its face of the
// lip, {"name": "nose_on_lead_in" | "nose_on_lead_out", "body_a": "TipIn" | "TipOut", "guide_a":
// "nose", "body_b": "CatchIn" | "CatchOut", "guide_b": "lead_in" | "lead_out", "mu": mu}, and each
// beam a joint spring (1.14.0's `joint`) on its tip's slide; refused today naming
// scenario.contacts (RED).
/// Q.0's row 30 (rung Q.5's `snap_fit`; rung Y.1, Y.0's 9.5 and its M1),
/// "a snap-fit": the flexure's tip as a slide across the insertion, on a
/// joint spring of the cantilever's tip stiffness k = 3 E I / L^3, I = b
/// t^3 / 12 ([`SNAP_BEAM`], Q.0's beam, 4375 N/m), its round nose (a
/// `cylinder`) against a face of the lip on a catch pushed along by a load
/// ramping from zero.  Two pairs, one lip (asserted: one beam, one undercut
/// y): the tip in front of the lip pushed in over its insertion face (30
/// deg to the travel), and the tip behind it pulled out over its retention
/// face (60 deg).  As each catch moves the nose rides up its face, the beam
/// pushing back P = k z at the deflection z, until the face ends at z = y
/// and the tip snaps over (the crest is a corner, not declared; nothing is
/// read past it: Y.0's 5.0 and 9.7):
///
/// - **the beam's stiffness, 3 E I / L^3**, read as `joint_spring_moment`
///   over `joint_spring_q` halfway up the insertion face;
/// - **the insertion force, P (tan a + mu) / (1 - mu tan a) with P = 3 E I
///   y / L^3** at the insertion face's angle (Q.0's 4.64251 N; [`wedge`]),
///   read as the face's own push on the nose along the catch's travel at
///   the crest ([`SnapPair::push_at_crest`]);
/// - **the retention force**, the same at the retention face's angle
///   (18.5065 N).
///
/// Rung Y.4's finding on Y.1's read, the load at the frame of the tip's
/// deepest deflection: that frame is past the crest, where the nose rounds
/// the face's end as a corner (Y.0's 9.5: nothing is read there), and the
/// load there carries the catch's inertia: undamped, the catch and the tip
/// are an oscillator on the face (`tip_inertia`'s), and the ramp from rest
/// sets it swinging about the quasi-static path by `rate / w`, 0.217 N on
/// the insertion's `w` = 230 rad/s.  The run read 4.875 N and 18.675 N
/// there, 0.233 N and 0.169 N over, against a tolerance of 0.025 N.  The
/// face's push at the crest is the force the lip resists with: the catch's
/// inertia is not part of it, the tip's is, under `tip_inertia` (asserted
/// under the tolerance).
///
/// Static.  Tolerances: the ramp's step over one frame, besides the static
/// tier's `newton_tol` (on the stiffness, over half the undercut).  Runs
/// since rung Y.4's friction rows (its beam, 1.14.0's joint spring).
struct ContactSnap;

impl ContactSnap {
    fn setting(scene: &Json) -> (SnapPair, SnapPair) {
        let mut pairs = snap_pairs(scene).into_iter();
        let (Some(insert), Some(retain), None) = (pairs.next(), pairs.next(), pairs.next()) else {
            panic!("two pairs: insertion, then retention");
        };
        assert!(
            (insert.k - retain.k).abs() <= 0.0 && (insert.y - retain.y).abs() <= 1e-15,
            "one hook: one beam, one undercut"
        );
        assert!(
            insert.sin_a < retain.sin_a,
            "the insertion face shallower than the retention face"
        );
        (insert, retain)
    }
}

impl Case for ContactSnap {
    fn name(&self) -> &'static str {
        "contact_snap"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Static]
    }
    fn derive(&self, scene: &Json, _h: f64) -> Vec<Expected> {
        let (insert, retain) = Self::setting(scene);
        let tol = newton_tol_of(scene);
        let frame = 1.0 / num(path(scene, &["scenario", "output_rate"]));
        for p in [&insert, &retain] {
            assert!(
                p.tip_inertia < p.rate * frame,
                "{}: the tip's inertia in the face's push, {} N, under the tolerance",
                p.contact,
                p.tip_inertia
            );
        }
        let force = |p: &SnapPair, what: &str| Expected {
            quantity: label(format!(
                "snap-fit's {what} force, P (tan a + mu) / (1 - mu tan a), P = 3 E I y / L^3 = {:.6} \
                 N, y = {:.6} m, a = {:.6} rad, mu = {} (N)",
                p.k * p.y,
                p.y,
                p.sin_a.atan2(p.cos_a),
                p.mu
            )),
            value: p.force,
            tol: p.rate * frame + tol,
        };
        vec![
            Expected {
                quantity: "beam's tip stiffness, 3 E I / L^3, I = b t^3 / 12, read as \
                           joint_spring_moment over joint_spring_q (N/m)",
                value: insert.k,
                tol: tol / (0.5 * insert.y),
            },
            force(&insert, "insertion"),
            force(&retain, "retention"),
        ]
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let (insert, retain) = Self::setting(&out.run.scene);
        let push = |p: &SnapPair| p.push_at_crest(out);
        let i = frame_at(out, 0.5 * insert.force / insert.rate);
        let at = out.run.idx("joint_springs", &insert.spring);
        let moment = out.run.a("joint_spring_moment").col(at)[i];
        let q = out.run.a("joint_spring_q").col(at)[i];
        vec![moment.abs() / q, push(&insert), push(&retain)]
    }
}

// -- a law between two joints (rung Q.6, 1.11.0; rung Z.1, 1.16.0: in goal-v1.16.0's fields, red) ----------

// goal-v1.16.0's item 2 under the owner's rulings 2 (a) to 6 (a) (Z.0-derive's mismatch M1: Q.6's
// `driver`, `follower`, three-column `table`, `kind` and `teeth` give way to the batch's fields):
//
//   "tendons": {"laws": [{"name": NAME, "body_a": BODY, "body_b": BODY,
//                         "profile": [[q_a, f], ...], "sense": ">=" | "<=",
//                         "period": P?, "mu": MU?, "interp": "linear" | "spline"?,
//                         "point": [x, y, z]}]}
//
// - the law is one-sided, g = s (q_b - f(q_a)) >= 0 (s = +1 for ">=", -1 for "<="), its multiplier
//   lam >= 0 the stop's: the generalised force s lam on b's coordinate and -s f'(q_a) lam on a's
//   (Z.0-derive's section 3, M8), so a follower pressed onto its profile can leave it;
// - `profile`: rows of (q_a, f), q_a strictly increasing, read linearly between rows (the
//   default) or, with `interp: "spline"`, as the natural cubic spline through them (Z.0's section
//   5, ruling 2 (a): the spline is what a lift-off claim needs), its moments M_i = f''(x_i) solved
//   once: f'' is linear on each piece and f''' constant, so max(-f'') is at a knot exactly;
// - `period`: a table whose span is its period and which closes (its last row's f its first's,
//   M3), q_a wrapped into it, a ratchet's tooth pitch; its face is rows of finite slope (M3), and
//   the foot between a face and the next back a convex knot, which the model holds by the
//   valley's two rows (M4);
// - `mu`: Coulomb friction at the contact, bounded by mu F = mu kappa lam (M2; Z.0's section 4,
//   kappa = |f' e - u| / |e x u|), F the contact's normal force and lam its generalised share on b;
// - `point`: a point of body_b in its frame (ruling 4 (a)): the knife edge, the roller's centre,
//   the pawl's tip; from it e = dp/dq_b and u, a's material velocity there per unit q_a, which
//   lie in the plane of the motion ([`law_frame`], Z.0's verify note 11);
// - outputs (M7): `law_force` (the law's generalised force on b, b's unit), `law_reaction` (on
//   a, a's unit, its normal and its friction together), `law_gap` (b's unit), one column a law,
//   `meta.laws` naming them.
//
// Until rung Z.2 `tendons` refused the field by name (`tendons.laws: expected one of tendons
// section's fields: ...`, exit 65); since Z.2 the reader takes it and the model refuses a law by
// name (`tendons.laws: expected no law: ...`, exit 65), which `RED` expected of each case below
// until rung Z.3 ran the frictionless law: since then cam_lift, ratchet_hold and law_wedge_smooth
// run green; since rung Z.4 (the law's gap and its spells counted at the step, its friction row)
// cam_liftoff, ratchet_clicks, ratchet_clicks_tenth and law_wedge too, and no law case is on
// `RED`.

/// A law as goal-v1.16.0 writes it (the section's head), with its spline's
/// moments when it has one.
struct Law {
    name: String,
    body_a: String,
    body_b: String,
    /// The rows, (`q_a`, f).
    rows: Vec<[f64; 2]>,
    /// s: +1 for ">=", -1 for "<=".
    sense: f64,
    period: Option<f64>,
    mu: Option<f64>,
    spline: bool,
    /// The point on `body_b`, in its frame.
    point: [f64; 3],
    /// The natural spline's moments f''(`x_i`) (Z.0's section 5); zero on a linear table.
    moments: Vec<f64>,
}

impl Law {
    /// The scene's laws, in its order, each asserted well formed: two rows or more, `q_a` strictly
    /// increasing, a sense of the two, a period that is the table's span with the table closed,
    /// a spline of three rows or more (natural without a period; periodic with one, which no
    /// ladder case has and docs/examples/18-cam's cam is, rung Z.8: [`periodic_moments`]), and
    /// the follower seated at the pose (both coordinates 0 there, so f(0) = 0, to
    /// [`SEATED_ULPS`]).
    fn all(scene: &Json) -> Vec<Law> {
        arr(path(scene, &["tendons", "laws"]))
            .iter()
            .map(|l| {
                let rows: Vec<[f64; 2]> = arr(path(l, &["profile"]))
                    .iter()
                    .map(|r| {
                        let x = common::nums(r);
                        assert_eq!(x.len(), 2, "a law's row: q_a, f");
                        [x[0], x[1]]
                    })
                    .collect();
                assert!(rows.len() >= 2, "a law's profile: two rows or more");
                assert!(
                    rows.windows(2).all(|w| w[1][0] > w[0][0]),
                    "q_a strictly increasing"
                );
                let sense = match st(l, "sense") {
                    ">=" => 1.0,
                    "<=" => -1.0,
                    s => panic!("a law's sense: \">=\" or \"<=\", not {s}"),
                };
                let spline = match l.get("interp").and_then(Json::as_str) {
                    None | Some("linear") => false,
                    Some("spline") => true,
                    Some(k) => panic!("a law's interp: linear or spline, not {k}"),
                };
                let period = l.get("period").map(num);
                let mut law = Law {
                    name: st(l, "name").to_string(),
                    body_a: st(l, "body_a").to_string(),
                    body_b: st(l, "body_b").to_string(),
                    moments: vec![0.0; rows.len()],
                    rows,
                    sense,
                    period,
                    mu: l.get("mu").map(num),
                    spline,
                    point: v3(path(l, &["point"])),
                };
                if let Some(p) = period {
                    assert!(
                        (p - law.span()).abs() <= 1e-12 * p,
                        "{}: the period {p} is the table's span {}",
                        law.name,
                        law.span()
                    );
                    let n = law.rows.len() - 1;
                    assert!(
                        (law.rows[n][1] - law.rows[0][1]).abs() <= 0.0,
                        "{}: a periodic table closes (M3)",
                        law.name
                    );
                }
                if spline {
                    assert!(
                        law.rows.len() >= 3,
                        "{}: a spline of three rows or more",
                        law.name
                    );
                    // rung Z.8: docs/examples/18-cam's cam is a periodic spline, the first a walk
                    // reads; the ladder's cases are natural ones
                    law.moments = if period.is_some() {
                        periodic_moments(&law.rows)
                    } else {
                        natural_moments(&law.rows)
                    };
                }
                // seated: f(0) = 0, to the rounding of a table read through its wrap and its
                // piece's polynomial where 0 is not a row (rung Z.8: 18-cam's tooth starts at its
                // foot, pi/4, and its ramp reads 3.5e-18 rad at the shaft's 0)
                let scale = law.range().1 - law.range().0;
                assert!(
                    law.at(0.0)[0].abs() <= SEATED_ULPS * f64::EPSILON * scale,
                    "{}: the follower seated at the pose: f(0) = 0",
                    law.name
                );
                law
            })
            .collect()
    }

    /// The scene's law named `name`.
    fn named(scene: &Json, name: &str) -> Law {
        Law::all(scene)
            .into_iter()
            .find(|l| l.name == name)
            .unwrap_or_else(|| panic!("no law {name}"))
    }

    fn span(&self) -> f64 {
        self.rows[self.rows.len() - 1][0] - self.rows[0][0]
    }

    /// The table's least and largest f (its rows': a spline's may pass them between rows, which
    /// no case's read needs).
    fn range(&self) -> (f64, f64) {
        self.rows
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), r| {
                (lo.min(r[1]), hi.max(r[1]))
            })
    }

    /// Piece i's polynomial at x (its own, past its ends too): [f, f', f'', f'''] (Z.0's section
    /// 5; a linear piece's f'' and f''' are 0).
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's symbols, named as in Z.0-derive's sections 5 and 6"
    )]
    fn on(&self, i: usize, x: f64) -> [f64; 4] {
        let ([x0, y0], [x1, y1]) = (self.rows[i], self.rows[i + 1]);
        let d = x1 - x0;
        let (m0, m1) = (self.moments[i], self.moments[i + 1]);
        let (a, b) = (x1 - x, x - x0);
        [
            m0 * a.powi(3) / (6.0 * d)
                + m1 * b.powi(3) / (6.0 * d)
                + (y0 / d - m0 * d / 6.0) * a
                + (y1 / d - m1 * d / 6.0) * b,
            -m0 * a * a / (2.0 * d) + m1 * b * b / (2.0 * d) + (y1 - y0) / d - (m1 - m0) * d / 6.0,
            (m0 * a + m1 * b) / d,
            (m1 - m0) / d,
        ]
    }

    /// The piece holding `q_a` (wrapped into a periodic table), and `q_a` as wrapped; past a
    /// table without a period, its end piece.
    fn piece(&self, q: f64) -> (usize, f64) {
        let x0 = self.rows[0][0];
        let x = self.period.map_or(q, |p| x0 + (q - x0).rem_euclid(p));
        let n = self.rows.len() - 1;
        let i = self.rows[1..n]
            .iter()
            .position(|r| x < r[0])
            .unwrap_or(n - 1);
        (i, x)
    }

    /// [f, f', f'', f'''] at `q_a`: past a table without a period its end piece's line (Z.0's
    /// section 3: the line extended, f'' = f''' = 0 there).
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's symbols, named as in Z.0-derive's sections 5 and 6"
    )]
    fn at(&self, q: f64) -> [f64; 4] {
        let (i, x) = self.piece(q);
        let n = self.rows.len() - 1;
        let end = if x < self.rows[0][0] {
            Some(0)
        } else if x > self.rows[n][0] {
            Some(n)
        } else {
            None
        };
        match end {
            None => self.on(i, x),
            Some(k) => {
                let [f, fp, ..] = self.on(i, self.rows[k][0]);
                [f + fp * (x - self.rows[k][0]), fp, 0.0, 0.0]
            }
        }
    }

    /// The most negative moment, at a knot (f'' is linear on each piece): (-M*, the knot's index
    /// k, its `q_a`, its f).
    fn most_negative_moment(&self) -> (f64, usize, f64, f64) {
        let k = (0..self.moments.len())
            .min_by(|&a, &b| self.moments[a].total_cmp(&self.moments[b]))
            .unwrap_or(0);
        (-self.moments[k], k, self.rows[k][0], self.rows[k][1])
    }
}

/// A natural cubic spline's moments through `rows` (Z.0's section 5): `M_0 = M_n = 0` and, at
/// each interior knot, `h_{i-1} M_{i-1} + 2 (h_{i-1} + h_i) M_i + h_i M_{i+1} = 6 (s_i - s_{i-1})`,
/// `s_i` the piece's chord slope; tridiagonal and diagonally dominant, solved by elimination down
/// and back (no pivoting needed).
#[expect(
    clippy::many_single_char_names,
    reason = "the derivation's symbols, named as in Z.0-derive's sections 5 and 6"
)]
fn natural_moments(rows: &[[f64; 2]]) -> Vec<f64> {
    let n = rows.len() - 1;
    let w: Vec<f64> = rows.windows(2).map(|p| p[1][0] - p[0][0]).collect();
    let s: Vec<f64> = rows
        .windows(2)
        .zip(&w)
        .map(|(p, d)| (p[1][1] - p[0][1]) / d)
        .collect();
    let (mut c, mut r) = (vec![0.0; n + 1], vec![0.0; n + 1]);
    for i in 1..n {
        let diag = 2.0 * (w[i - 1] + w[i]) - w[i - 1] * c[i - 1];
        c[i] = w[i] / diag;
        r[i] = (6.0 * (s[i] - s[i - 1]) - w[i - 1] * r[i - 1]) / diag;
    }
    let mut m = vec![0.0; n + 1];
    for i in (1..n).rev() {
        m[i] = r[i] - c[i] * m[i + 1];
    }
    m
}

/// A periodic cubic spline's moments through `rows` (rung Z.8, for docs/examples/18-cam's cam):
/// the last row closes the table (its f the first's), `M_n = M_0`, and every knot, the seam
/// too, holds `h_{i-1} M_{i-1} + 2 (h_{i-1} + h_i) M_i + h_i M_{i+1} = 6 (s_i - s_{i-1})`, its
/// neighbours across the seam the other end's; a cyclic system, solved densely with partial
/// pivoting (the test's own arithmetic, not the model's Sherman and Morrison, for the same
/// unique spline).
#[expect(
    clippy::many_single_char_names,
    reason = "the derivation's symbols, named as in Z.0-derive's sections 5 and 6"
)]
fn periodic_moments(rows: &[[f64; 2]]) -> Vec<f64> {
    let n = rows.len() - 1;
    let w: Vec<f64> = rows.windows(2).map(|p| p[1][0] - p[0][0]).collect();
    let s: Vec<f64> = rows
        .windows(2)
        .zip(&w)
        .map(|(p, d)| (p[1][1] - p[0][1]) / d)
        .collect();
    let mut a = vec![vec![0.0; n]; n];
    let mut r = vec![0.0; n];
    for i in 0..n {
        let p = (i + n - 1) % n;
        a[i][p] += w[p];
        a[i][i] += 2.0 * (w[p] + w[i]);
        a[i][(i + 1) % n] += w[i];
        r[i] = 6.0 * (s[i] - s[p]);
    }
    for c in 0..n {
        let k = (c..n)
            .max_by(|&x, &y| a[x][c].abs().total_cmp(&a[y][c].abs()))
            .unwrap_or(c);
        a.swap(c, k);
        r.swap(c, k);
        let pivot = a[c].clone();
        for i in c + 1..n {
            let f = a[i][c] / pivot[c];
            for (x, p) in a[i].iter_mut().zip(&pivot).skip(c) {
                *x -= f * p;
            }
            r[i] -= f * r[c];
        }
    }
    let mut m = vec![0.0; n + 1];
    for c in (0..n).rev() {
        let t: f64 = (c + 1..n).map(|j| a[c][j] * m[j]).sum();
        m[c] = (r[c] - t) / a[c][c];
    }
    m[n] = m[0];
    m
}

/// How far a law's f(0) may read from 0, in ulps of its table's range, for its follower to be
/// seated at the pose (rung Z.8): a table read through its wrap and its piece's line or cubic
/// rounds a few times; 18-cam's tooth reads 3.5e-18 rad at 0 on a range of 0.188 rad, 0.08 ulp.
const SEATED_ULPS: f64 = 4.0;

/// The law's e and u at the pose (Z.0's section 4): e = `dp/dq_b`, the velocity of b's `point` p
/// per unit of b's coordinate, and u, a's material velocity at p per unit of a's: a slide's
/// unit axis, or a hinge's axis crossed with p's arm from it.  Both lie in the plane of the
/// motion, which each derive asserts (Z.0's verify, note 11: Q.6's ratchet had its wheel and its
/// pawl turning about crossed axes): a hinge's axis normal to the other body's vector, and e x u
/// not zero, so the contact has a normal.  Read in the world from each body's turn, so the moved
/// scene gives the same angles.
fn law_frame(scene: &Json, law: &Law) -> ([f64; 3], [f64; 3]) {
    let p = body_point(scene, &law.body_b, law.point);
    let hinge = |name: &str| match st(body(scene, name), "kind") {
        "hinge" | "driven" => true,
        "slide" => false,
        k => panic!("{name}: a law's body is a hinge, a driven hinge or a slide, not {k}"),
    };
    let rate = |name: &str| {
        let a = axis_of(scene, name);
        if hinge(name) {
            cross(a, sub(p, origin(scene, name)))
        } else {
            a
        }
    };
    let (e, u) = (rate(&law.body_b), rate(&law.body_a));
    for (name, other) in [(&law.body_a, e), (&law.body_b, u)] {
        assert!(
            !hinge(name) || dot(axis_of(scene, name), other).abs() <= 1e-12 * norm(other),
            "{}: {name}'s axis normal to the other body's motion at the point (one plane)",
            law.name
        );
    }
    assert!(
        norm(cross(e, u)) > 1e-9 * norm(e) * norm(u),
        "{}: e x u is not zero, so the contact has a normal",
        law.name
    );
    (e, u)
}

/// A cam's follower: a slide lifted against gravity, pressed onto its cam by a return spring laid
/// compressed along it, so the force holding it on at the lift y is k (y + y0) + m g, y0 the
/// spring's compression at the pose ([`on_slide`]: its other end above the follower, x0 = L - L0 <
/// 0 the stretch at the pose, y0 = -x0).  No damper (Z.0's M5: a damper's force c v adds a term
/// whose D h / C is not zero, and C changes sign within a piece).  (m, k, y0, g.)
fn cam_follower(scene: &Json, follower: &str) -> (f64, f64, f64, f64) {
    let g = gravity(scene);
    assert!(
        (dot(axis_of(scene, follower), g) / norm(g) + 1.0).abs() <= 1e-12,
        "{follower}: lifts against gravity"
    );
    let sp = springs(scene)
        .into_iter()
        .find(|s| s.body_a == follower)
        .unwrap_or_else(|| panic!("{follower}: a return spring"));
    assert!(sp.c <= 0.0, "{follower}'s return spring has no damper (M5)");
    let (_, _, s) = on_slide(scene, &sp, follower);
    assert!(
        s > 0.0,
        "{follower}'s spring's other end above it: lifting compresses it"
    );
    let y0 = sp.l0 - sp.lay();
    assert!(
        y0 > 0.0,
        "{follower}'s spring laid compressed: it presses the follower on"
    );
    (mass(scene, follower), sp.k, y0, norm(g))
}

/// A cam's angle table at one constant rate from 0, then held: (its rows, the rate).
fn cam_table(scene: &Json, cam: &str) -> (Vec<(f64, f64)>, f64) {
    let rows = angle_rows(scene, cam).unwrap_or_else(|| panic!("{cam}: an angle table"));
    assert!(
        rows[0].0.abs() <= 0.0 && rows[0].1.abs() <= 0.0,
        "{cam}: from rest at 0"
    );
    let w = (rows[1].1 - rows[0].1) / (rows[1].0 - rows[0].0);
    assert!(w > 0.0, "{cam}: turning forward");
    for p in rows.windows(2) {
        let r = (p[1].1 - p[0].1) / (p[1].0 - p[0].0);
        assert!(
            (r - w).abs() <= 1e-12 * w || r.abs() <= 0.0,
            "{cam}: one rate, then held"
        );
    }
    (rows, w)
}

/// The time at which the table reaches `angle`, and its frame ([`on_frame`]).
fn table_frame(scene: &Json, rows: &[(f64, f64)], angle: f64) -> (f64, usize) {
    let t = table_time(rows, angle);
    (t, on_frame(scene, t))
}

/// The frame at time `t`, asserted to be one (so the read there is not between frames).
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a frame's index, a positive integer"
)]
fn on_frame(scene: &Json, t: f64) -> usize {
    let f = t * num(path(scene, &["scenario", "output_rate"]));
    assert!((f - f.round()).abs() <= 1e-9, "{t} s is on a frame");
    f.round() as usize
}

/// The step divides the frame interval (W.0's finding F1: no frame ends on a short step, so a
/// frame's three-step stencil is three whole steps).
fn whole_steps(scene: &Json, h: f64) {
    let per = 1.0 / (num(path(scene, &["scenario", "output_rate"])) * h);
    assert!(
        (per - per.round()).abs() <= 1e-9 * per,
        "the frame interval is {per} steps of {h} s, not a whole number"
    );
}

/// The law's column `array` (`law_force`, `law_reaction`, `law_gap`) of the law named `law`.
/// An array the run does not write fails naming it as Q.7's `RED` rows read it (rung Z.3: the
/// force and the reaction run since Z.3, the gap is item 4's, Z.4's).
fn law_col(out: &Out, array: &str, law: &str) -> Vec<f64> {
    let Some(a) = out.run.arrays.get(array) else {
        panic!("tendon.npz has no {array}")
    };
    a.col(out.run.idx("laws", law))
}

// tendons.laws[] = {"name": "profile", "body_a": "Cam", "body_b": "Follower", "sense": ">=",
// "interp": "spline", "point": the follower's foot, "profile": [[th_i, y_i], ...]}; runs since
// rung Z.3 (off RED).
/// Q.0's row 31 (rung Q.6; rung Z.1 in goal-v1.16.0's fields on Z.0-derive's
/// section 6.1), "a cam and follower": `Cam`, a driven hinge turned through
/// its rise at the constant rate w its table gives, lifts `Follower`, a
/// slide up of mass m, held on by its weight and a return spring of
/// stiffness k laid compressed by y0, without a damper (M5).  The law's
/// profile is Q.0's harmonic rise (h = 0.01 m over beta = pi / 2, 9 rows at i
/// beta / 8), read as its natural cubic spline ([`natural_moments`]).
///
/// - **the lift at each row's frame, the row's f**: engaged, the law holds
///   `q_b = f(w t_n) + g_ref` at every step's end, `g_ref` the gap held
///   within `GAP_HOLD`, so the lift is the table's at any step (step-free,
///   [`Case::step_free_quantity`]), within `solver.gap_hold` + `newton_tol`
///   h^2 / m (the row's residual over its compliance h^2 / m);
/// - **the law's force on the follower at each piece's middle, first
///   order**: the follower's momentum row is `m (v_n - v_{n-1}) / h = lam -
///   k (q_n + y0) - m g`, with `q_n = f(w t_n)` exact and `v_n` the backward
///   difference, so `lam = m (q_n - 2 q_{n-1} + q_{n-2}) / h^2 + k (q_n +
///   y0) + m g`; for a cubic the second difference is f'' w^2 - h f''' w^3
///   exactly, so lam(h) = N + C h with N = m f''(th) w^2 + k (f(th) + y0) +
///   m g and `C = -m f'''_i w^3`, D = 0: the ratio is 2 exactly (the derive
///   prints each piece's C h, m w^3 computed from the table's rate: Z.0's
///   six figures, its verify's note 9).
///
/// The derive asserts each mid-piece frame's stencil inside its piece,
/// |C| h above 100 `newton_tol` (a first-order error the solve's tolerance
/// does not hide), the step dividing the frame interval, and the follower
/// on its cam everywhere: k (min f + y0) + m g above m max(-f'') w^2 (Z.0:
/// 2.4905 N against 4.65e-3 N).  Convergence.  Green since rung Z.3 ran
/// the law (red on `RED` from Z.1).
struct CamLift;

/// [`CamLift`]'s setting: the law, the cam's rate, the follower's (m, k,
/// y0, g), each row's frame and each piece's middle (its angle and frame).
struct CamSet {
    law: Law,
    w: f64,
    m: f64,
    k: f64,
    y0: f64,
    g: f64,
    rows: Vec<usize>,
    mids: Vec<(f64, usize)>,
}

impl CamLift {
    /// The quantity name's head of a lift row: what [`Case::step_free_quantity`] knows it by.
    const LIFT: &'static str = "follower's lift at the table's row";

    fn setting(scene: &Json) -> CamSet {
        let mut laws = Law::all(scene).into_iter();
        let (Some(law), None) = (laws.next(), laws.next()) else {
            panic!("one law, the cam's");
        };
        assert!(
            law.spline && law.period.is_none() && law.sense > 0.0,
            "a cam's spline, the follower above it"
        );
        assert_eq!(
            (law.body_a.as_str(), law.body_b.as_str()),
            ("Cam", "Follower")
        );
        law_frame(scene, &law);
        let (table, w) = cam_table(scene, "Cam");
        let (m, k, y0, g) = cam_follower(scene, "Follower");
        let (lo, _) = law.range();
        let (curv, ..) = law.most_negative_moment();
        assert!(
            k * (lo + y0) + m * g > m * curv * w * w,
            "the follower stays on its cam at the cam's rate"
        );
        let rows = law
            .rows
            .iter()
            .map(|r| table_frame(scene, &table, r[0]).1)
            .collect();
        let mids = law
            .rows
            .windows(2)
            .map(|p| {
                let th = 0.5 * (p[0][0] + p[1][0]);
                (th, table_frame(scene, &table, th).1)
            })
            .collect();
        CamSet {
            law,
            w,
            m,
            k,
            y0,
            g,
            rows,
            mids,
        }
    }
}

impl Case for CamLift {
    fn name(&self) -> &'static str {
        "cam_lift"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Convergence]
    }
    fn step_free_quantity(&self, quantity: &str) -> bool {
        quantity.starts_with(Self::LIFT)
    }
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let s = Self::setting(scene);
        let tol = newton_tol_of(scene);
        whole_steps(scene, h);
        let mut out: Vec<Expected> = s
            .law
            .rows
            .iter()
            .enumerate()
            .map(|(i, r)| Expected {
                quantity: label(format!(
                    "{} {i}, th = {:.6} rad: the row's f, step-free (m)",
                    Self::LIFT,
                    r[0]
                )),
                value: r[1],
                tol: limit("gap_hold") + tol * h * h / s.m,
            })
            .collect();
        for (i, &(th, _)) in s.mids.iter().enumerate() {
            let [f, _, fpp, fppp] = s.law.on(i, th);
            assert!(
                th - 2.0 * s.w * h >= s.law.rows[i][0],
                "cam_lift: the stencil at th = {th} leaves piece {i} at h = {h}"
            );
            let c = -s.m * fppp * s.w.powi(3);
            assert!(
                (c * h).abs() >= 100.0 * tol,
                "cam_lift: piece {i}'s C h = {} under 100 newton_tol at h = {h}",
                c * h
            );
            println!(
                "cam_lift: piece {i}: f''' = {fppp:.6e} m/rad^3, m w^3 = {:.6}, C = {c:.6e} N/s, C \
                 h = {:.3e} N, D h / C = 0",
                s.m * s.w.powi(3),
                c * h
            );
            out.push(Expected {
                quantity: label(format!(
                    "law's force on the follower at piece {i}'s middle, th = {th:.6} rad, m f'' w^2 \
                     + k (f + y0) + m g, first order with C = -m f''' w^3 (N; law_force)"
                )),
                value: s.m * fpp * s.w * s.w + s.k * (f + s.y0) + s.m * s.g,
                tol: 2.0 * c.abs() * h + tol,
            });
        }
        out
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let s = Self::setting(&out.run.scene);
        let y = out.run.dof("q", "Follower");
        let force = law_col(out, "law_force", &s.law.name);
        s.rows
            .iter()
            .map(|&i| y[i])
            .chain(s.mids.iter().map(|&(_, i)| force[i]))
            .collect()
    }
}

/// One of `cam_liftoff`'s pairs: its law, its cam's rate, the follower's (m,
/// k, y0, g), th*'s time and frame.
struct CamRun {
    law: Law,
    w: f64,
    m: f64,
    k: f64,
    y0: f64,
    g: f64,
    at: (f64, usize),
}

/// `cam_liftoff`'s threshold (Z.0's section 6.2): -M* the most negative
/// moment, at the knot th* (index `knot`), y* = f(th*), P* = k (y* + y0) +
/// m g, w* = sqrt(P* / (m (-M*))), and f''' on the piece left of th*,
/// which the step's stencil reads.
struct Critical {
    curv: f64,
    knot: usize,
    th: f64,
    y: f64,
    p: f64,
    w: f64,
    fppp: f64,
}

impl CamRun {
    fn of(scene: &Json, law: Law) -> CamRun {
        assert!(
            law.spline && law.period.is_none() && law.sense > 0.0,
            "a cam's spline, the follower above it (ruling 2 (a): a lift-off claim reads the spline)"
        );
        law_frame(scene, &law);
        let (rows, w) = cam_table(scene, &law.body_a);
        let (m, k, y0, g) = cam_follower(scene, &law.body_b);
        let (_, _, th, _) = law.most_negative_moment();
        let at = table_frame(scene, &rows, th);
        CamRun {
            law,
            w,
            m,
            k,
            y0,
            g,
            at,
        }
    }

    fn critical(&self) -> Critical {
        let (curv, knot, th, y) = self.law.most_negative_moment();
        assert!(
            curv > 0.0 && knot > 0,
            "a negative moment, at an interior knot"
        );
        let p = self.k * (y + self.y0) + self.m * self.g;
        Critical {
            curv,
            knot,
            th,
            y,
            p,
            w: (p / (self.m * curv)).sqrt(),
            fppp: self.law.on(knot - 1, th)[3],
        }
    }

    /// The law's force at th* at rate `w` and step h, exactly (Z.0's section 6.2: the stencil in
    /// the piece left of th*): P* + m w^2 M* - h m w^3 f'''.
    fn force_at(&self, c: &Critical, w: f64, h: f64) -> f64 {
        c.p - self.m * w * w * c.curv - h * self.m * w.powi(3) * c.fppp
    }

    /// The contact's force at `q_a` at rate w with no step (the follower on its cam).
    fn seated(&self, q: f64, w: f64) -> f64 {
        let [f, _, fpp, _] = self.law.at(q);
        self.k * (f + self.y0) + self.m * self.g + self.m * fpp * w * w
    }
}

/// How far either side of a threshold "just under and just over" reaches
/// (goal-v1.16.0's item 3): each speed within 5 % of the threshold.  A
/// pair that wide still reads the threshold's two sides (the derive holds
/// each above Z.0's `eps_min`, the step's shift of the threshold and the
/// solve's tolerance); one wider would hold a lift-off speed nobody
/// designed near (Q.6's pair was 10.8 % either side).
const JUST: f64 = 0.05;

// tendons.laws[] = [{"name": "slow", "body_a": "CamSlow", "body_b": "Slow", ...}, {"name": "fast",
// "body_a": "CamFast", "body_b": "Fast", ...}], the one rise-and-return profile twice, each a
// natural spline; runs since rung Z.3, green since rung Z.4 (off RED: the law's gap and its
// opens counted at the step).
/// Q.0's row 32 (rung Q.6; rung Z.1 on Z.0-derive's section 6.2), "the
/// speed at which the follower jumps off the cam": two pairs, each a cam (a
/// driven hinge at a constant rate w) lifting a follower (a slide up, m)
/// against its weight and a return spring laid compressed by y0 (stiffness
/// k, no damper), on one profile: Q.0's harmonic rise and its mirror return
/// over [0, pi], 17 rows, its natural spline.  At a constant w the follower
/// on its cam needs m f'' w^2, which the contact gives while lam = k (f +
/// y0) + m g + m f'' w^2 >= 0, so:
///
/// - **the lift-off speed, w* = sqrt(P* / (m (-M*)))**: f'' is linear on
///   each piece, so its most negative value is a moment M* at a knot th*
///   (the rise's top, pi / 2: Z.0's `M_8` = -0.0202594 m/rad^2), y* its f
///   there and P* = k (y* + y0) + m g; the derive asserts by a scan of
///   20,000 points a piece that no point lifts the follower at a lower
///   speed (Z.0: 58.70101 rad/s).  Read from `Slow` at th* through the
///   force there (the next row);
/// - **`Slow`'s force at th***, exactly P* + m `w_s`^2 M* - h m `w_s`^3
///   f''' (the stencil's three points in the piece left of th*, f''' that
///   piece's: the cubic's second difference is exact), within `newton_tol`;
/// - **`Fast`'s force at th*, 0, and its gap there above 0**: lifted off
///   before th* and still off at th* (the derive asserts it by the free
///   flight from the first point where lam < 0, a harmonic about the
///   spring and gravity's rest, the gap at th* positive);
/// - **no opening under w*** (rung Z.4, the pass line): `Slow`'s opens
///   over the run, counted at the steps (`law_opens`), 0;
/// - **an opening at th* over it**: `Fast`'s first opening, its cam's angle
///   at the frame that first counts it, at th* within th* - `th_lo` + `w_f` /
///   rate: `th_lo` the first point of the rise where its lam < 0 (the
///   follower can leave no earlier), and the frame's turn (the open is a
///   step's, counted by the next frame).  At w = w* the two meet at th*;
///   and, sharper, the same angle at `th_lo` within a frame's and a step's
///   turn, `w_f` (1 / rate + h).
///
/// The pair is "just under and just over" (goal-v1.16.0's item 3): `w_s` <
/// w*(h) < `w_f`, w*(h) the step's threshold (the root of the force at th*,
/// bisected), each side within [`JUST`] of w* and its margin above `eps_min`
/// = |w*(h) / w* - 1| + `newton_tol` / (2 P*) (Z.0: 1.14e-3 at h = 1e-4).
/// Each cam's table reaches th* on a frame and the step divides the frame
/// interval (asserted).  Static, a threshold.  Tolerances: `newton_tol` on a
/// force, carried onto w* through its read, `newton_tol` w* / (2 m (-M*)
/// `w_s`^2).  Red until the law's gap was written (`RED`, rung Z.3: the
/// law ran, and the read failed naming `law_gap`; rung Z.4 wrote it).
struct CamLiftoff;

impl CamLiftoff {
    /// (the slow pair, the fast pair, the threshold, `th_lo`: the first
    /// point of the rise where the fast follower's lam < 0).
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's symbols, named as in Z.0-derive's sections 5 and 6"
    )]
    fn setting(scene: &Json, h: f64) -> (CamRun, CamRun, Critical, f64) {
        let mut laws = Law::all(scene).into_iter();
        let (Some(a), Some(b), None) = (laws.next(), laws.next(), laws.next()) else {
            panic!("two laws: the slow pair's, then the fast's");
        };
        let (slow, fast) = (CamRun::of(scene, a), CamRun::of(scene, b));
        assert_eq!(
            (slow.law.name.as_str(), fast.law.name.as_str()),
            ("slow", "fast")
        );
        assert!(
            slow.law.rows == fast.law.rows
                && (slow.m, slow.k, slow.y0, slow.g) == (fast.m, fast.k, fast.y0, fast.g),
            "one cam and follower, run at two speeds"
        );
        whole_steps(scene, h);
        let c = slow.critical();
        // the pass line's form is the true lift-off speed: no point of the profile lifts the
        // follower at a lower speed (Z.0's scan, 20,000 points a piece)
        let n = 20_000;
        for i in 0..slow.law.rows.len() - 1 {
            let (x0, x1) = (slow.law.rows[i][0], slow.law.rows[i + 1][0]);
            for j in 0..=n {
                let x = x0 + (x1 - x0) * f64::from(j) / f64::from(n);
                let [y, _, ypp, _] = slow.law.on(i, x);
                if ypp < 0.0 {
                    let ratio = (slow.k * (y + slow.y0) + slow.m * slow.g) / (slow.m * -ypp);
                    assert!(
                        ratio >= c.w * c.w * (1.0 - 1e-12),
                        "a point of piece {i} lifts the follower below w*: {} < {}",
                        ratio.sqrt(),
                        c.w
                    );
                }
            }
        }
        for r in [&slow, &fast] {
            assert!(
                c.th - 2.0 * r.w * h >= slow.law.rows[c.knot - 1][0],
                "{}: the stencil at th* leaves the piece left of it at h = {h}",
                r.law.name
            );
            assert!(
                (r.w / c.w - 1.0).abs() <= JUST,
                "{}: w = {} not within {JUST} of w* = {}",
                r.law.name,
                r.w,
                c.w
            );
        }
        let wh = bisect(|w| -slow.force_at(&c, w, h), slow.w, fast.w);
        let tol = newton_tol_of(scene);
        let eps_min = (wh / c.w - 1.0).abs() + tol / (2.0 * c.p);
        for r in [&slow, &fast] {
            assert!(
                (r.w / c.w - 1.0).abs() > eps_min && slow.force_at(&c, r.w, h).abs() > tol,
                "{}: w = {} within eps_min = {eps_min:.3e} of w* = {}",
                r.law.name,
                r.w,
                c.w
            );
        }
        // the fast follower leaves before th* and is still off there: its free flight from the
        // first point of the rise where lam < 0 (the spring and gravity's harmonic about their
        // rest), above the profile at th*
        let first = (0..=n)
            .map(|j| c.th * f64::from(j) / f64::from(n))
            .find(|&q| fast.seated(q, fast.w) < 0.0)
            .unwrap_or_else(|| panic!("fast: the follower leaves its cam before th*"));
        let big = (fast.k / fast.m).sqrt();
        let rest = fast.y0 + fast.m * fast.g / fast.k;
        let [f0, fp0, ..] = fast.law.at(first);
        let t = (c.th - first) / fast.w;
        let y = (f0 + rest) * (big * t).cos() + fp0 * fast.w / big * (big * t).sin() - rest;
        assert!(
            y > c.y,
            "fast: off its cam at th* (its flight from {first} at {y} m, the profile {} m)",
            c.y
        );
        println!(
            "cam_liftoff: w* = {:.7} rad/s, M* = {:.7} m/rad^2 at th* = {:.6} rad, P* = {:.6} N, \
             f''' = {:.6e} m/rad^3; at h = {h}: w*(h) = {wh:.7}, eps_min = {eps_min:.3e}; w_s = \
             {:.6} ({:+.4}), w_f = {:.6} ({:+.4}); fast leaves at {first:.6} rad, {:.3e} m above at \
             th*",
            c.w,
            -c.curv,
            c.th,
            c.p,
            c.fppp,
            slow.w,
            slow.w / c.w - 1.0,
            fast.w,
            fast.w / c.w - 1.0,
            y - c.y
        );
        (slow, fast, c, first)
    }
}

impl Case for CamLiftoff {
    fn name(&self) -> &'static str {
        "cam_liftoff"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Static]
    }
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let (slow, fast, c, th_lo) = Self::setting(scene, h);
        let tol = newton_tol_of(scene);
        let n_slow = slow.force_at(&c, slow.w, h);
        let rate = num(path(scene, &["scenario", "output_rate"]));
        vec![
            Expected {
                quantity: label(format!(
                    "follower's lift-off speed, w* = sqrt((k (y* + y0) + m g) / (m (-M*))), M* = \
                     {:.7} m/rad^2 the natural spline's moment at th* = {:.6} rad, y* = {:.6} m, y0 \
                     = {:.6} m, k = {}, m = {}; read from Slow's force at th* (rad/s)",
                    -c.curv, c.th, c.y, slow.y0, slow.k, slow.m
                )),
                value: c.w,
                tol: tol * c.w / (2.0 * slow.m * c.curv * slow.w * slow.w),
            },
            Expected {
                quantity: label(format!(
                    "Slow's force on its follower at th*, P* + m w_s^2 M* - h m w_s^3 f''' (f''' = \
                     {:.6e} m/rad^3 left of th*), w_s = {:.6} rad/s under w* (N; law_force)",
                    c.fppp, slow.w
                )),
                value: n_slow,
                tol,
            },
            Expected {
                quantity: label(format!(
                    "Fast's force on its follower at th*, 0: lifted off, P* + m w_f^2 M* - h m \
                     w_f^3 f''' = {:.6} N < 0, w_f = {:.6} rad/s over w* (N; law_force)",
                    fast.force_at(&c, fast.w, h),
                    fast.w
                )),
                value: 0.0,
                tol,
            },
            Expected {
                quantity: "Fast's gap at th* above 0, 1 when it is (law_gap)",
                value: 1.0,
                tol: 0.5,
            },
            Expected {
                quantity: "Slow's opens over the run, counted at the steps: none under w* \
                           (law_opens)",
                value: 0.0,
                tol: 0.5,
            },
            Expected {
                quantity: label(format!(
                    "Fast's first opening, its cam's angle at the frame counting it, at th* within \
                     th* - th_lo + w_f / rate, th_lo = {th_lo:.6} rad where its lam first < 0 \
                     (rad; law_opens)"
                )),
                value: c.th,
                tol: c.th - th_lo + fast.w / rate,
            },
            Expected {
                quantity: label(format!(
                    "Fast's first opening, the same angle, at th_lo = {th_lo:.6} rad within a frame's \
                     and a step's turn, w_f (1 / rate + h): the open is the step's whose end has \
                     the gap above gap_hold, counted by the next frame (rad; law_opens)"
                )),
                value: th_lo,
                tol: fast.w * (1.0 / rate + h),
            },
        ]
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let h = step_of(&out.run.scene);
        let (slow, fast, crit, _) = Self::setting(&out.run.scene, h);
        let at = slow.at.1;
        let n_slow = law_col(out, "law_force", "slow")[at];
        let lift = out.run.dof("q", &slow.law.body_b)[at];
        let p = slow.k * (lift + slow.y0) + slow.m * slow.g;
        let step = h * slow.m * slow.w.powi(3) * crit.fppp;
        let opened = law_col(out, "law_opens", "fast")
            .iter()
            .position(|&n| n >= 1.0)
            .map_or(f64::NAN, |f| out.run.dof("q", &fast.law.body_a)[f]);
        vec![
            slow.w * (p / (p - n_slow - step)).sqrt(),
            n_slow,
            law_col(out, "law_force", "fast")[fast.at.1],
            if law_col(out, "law_gap", "fast")[fast.at.1] > 0.0 {
                1.0
            } else {
                0.0
            },
            law_col(out, "law_opens", "slow")
                .last()
                .copied()
                .unwrap_or(f64::NAN),
            opened,
            opened,
        ]
    }
}

/// A ratchet's law and its pawl (Z.0's section 6.3, M3 and M4): one tooth a
/// period 2 pi / z of the wheel's turn, closed, from its foot at the pose
/// (`q_a` = 0, f = 0: the pawl level, seated in the valley) up its back
/// (slope `s_b` over P - delta) to its crest Delta, and down its face
/// (slope -`s_f` = -Delta / delta) to the next foot: three rows, linear.
/// The pawl, a hinge whose weight (and spring, where it has one) presses it
/// onto the teeth, its weight's moment m g c cos(`q_b`) (its com's arm c
/// level at the pose, a positive turn lifting it), its inertia about its
/// axis.
struct Ratchet {
    law: Law,
    z: f64,
    rise: f64,
    back: f64,
    face: f64,
    width: f64,
    mgc: f64,
    inertia: f64,
}

impl Ratchet {
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's symbols, named as in Z.0-derive's sections 5 and 6"
    )]
    fn of(scene: &Json, law: Law, rough: bool) -> Ratchet {
        let pitch = law
            .period
            .unwrap_or_else(|| panic!("{}: a ratchet's period, its tooth's pitch", law.name));
        assert!(
            !law.spline && law.sense > 0.0 && law.mu.is_some() == rough,
            "{}: a ratchet's linear tooth, the pawl above it, frictionless unless rough ({rough})",
            law.name
        );
        let z = 2.0 * PI / pitch;
        assert!(
            (z - z.round()).abs() <= 1e-9 && z >= 1.0,
            "{}: a whole number of teeth",
            law.name
        );
        let r = &law.rows;
        assert!(
            r.len() == 3 && r[0] == [0.0, 0.0] && r[1][1] > 0.0,
            "{}: one tooth from its foot at the pose: back, crest, face",
            law.name
        );
        let (rise, width) = (r[1][1], r[2][0] - r[1][0]);
        let (back, face) = (rise / r[1][0], rise / width);
        assert!(
            rise < PI / 2.0,
            "{}: the pawl's moment m g c cos(q_b) falls up the face (Delta < pi / 2)",
            law.name
        );
        law_frame(scene, &law);
        let pawl = law.body_b.as_str();
        let (o, w) = (origin(scene, pawl), axis_of(scene, pawl));
        let b = body(scene, pawl);
        let arm = sub(
            body_point(scene, pawl, b.get("com").map_or([0.0; 3], v3)),
            o,
        );
        let arm = sub(arm, scale(dot(arm, w), w));
        let g = gravity(scene);
        assert!(
            dot(arm, g).abs() <= 1e-12 * norm(arm) * norm(g) && dot(cross(w, arm), g) < 0.0,
            "{pawl}: its com's arm level at the pose, a positive turn lifting it"
        );
        Ratchet {
            z: z.round(),
            rise,
            back,
            face,
            width,
            mgc: mass(scene, pawl) * norm(g) * norm(arm),
            inertia: hinge_inertia(scene, pawl),
            law,
        }
    }
}

/// A wheel's load (rung Z.1): its force's moment about the wheel's axis
/// once the load's table has reached its last row, turning the wheel
/// backward (asserted), and the load's arm from the axis: (T, r).  The
/// force is the world's and the point the wheel's, so a turn of the wheel
/// moves the arm: the derive reads the pose's, which the holding wheel
/// keeps (its travel is held to zero).
fn wheel_load(scene: &Json, wheel: &str) -> (f64, f64) {
    let rows = load_rows(scene, wheel);
    let n = rows.len() - 1;
    assert!(
        n >= 1 && norm(sub(rows[n].1, rows[n - 1].1)) <= 0.0 && rows[n].0 > rows[n - 1].0,
        "{wheel}'s load ramps, then holds"
    );
    let load = arr(path(scene, &["scenario", "loads"]))
        .iter()
        .find(|l| st(l, "body") == wheel)
        .map_or_else(
            || panic!("{wheel}'s load's point"),
            |l| v3(path(l, &["point"])),
        );
    let arm = sub(body_point(scene, wheel, load), origin(scene, wheel));
    let w = axis_of(scene, wheel);
    let arm = sub(arm, scale(dot(arm, w), w));
    let t = -dot(cross(arm, rows[n].1), w);
    assert!(t > 0.0, "{wheel}'s load turns it backward, into the face");
    (t, norm(arm))
}

// tendons.laws[] = [{"name": "hold", "body_a": "WheelHold", "body_b": "PawlHold", "sense": ">=",
// "period": 2 pi / z, "point": the pawl's tip, "profile": one tooth from its foot}, the same for
// "slip"]; runs since rung Z.3 (off RED).
/// Q.0's row 33 (rung Q.6; rung Z.1 on Z.0-derive's section 6.3), "a
/// ratchet and pawl holding a load": two pairs on one tooth ([`Ratchet`]),
/// each a wheel (a hinge) whose load, ramped and then held, turns it
/// backward into a face with a moment T, and a pawl on its weight seated at
/// the foot at the pose.  At the foot (a convex knot: the valley's two
/// rows, M4) the law holds any wheel moment up to `s_f` tau(0), tau(`q_b`) =
/// m g c cos(`q_b`) the pawl's moment, and past it the pawl climbs the face,
/// its moment falling, and goes over:
///
/// - **the ratchet holds a load moment T iff T <= `s_f` m g c** (Z.0's
///   threshold, the foot level); `WheelHold`'s T under it, `WheelSlip`'s
///   over it, each within [`JUST`] (asserted);
/// - **`WheelHold`'s travel back at the end, 0** within r `newton_tol`
///   `T_run`^2 / I (the load's residual as a force at its arm r, over the
///   run);
/// - **its law's force on the wheel at the end, T** (`law_reaction`) within
///   r `newton_tol`, and on the pawl, m g c (`law_force`, the pawl level:
///   the valley's two rows carry its weight between them) within
///   `newton_tol`;
/// - **`WheelSlip` passes its face**: its travel back over the face's width
///   delta (1 when it does).
///
/// Static, read at the run's end.  Green since rung Z.3 ran the law (its
/// valley's two rows; red on `RED` from Z.1).
struct RatchetHold;

impl RatchetHold {
    /// (hold's ratchet, slip's, their loads' (T, r)).
    fn setting(scene: &Json) -> (Ratchet, Ratchet, (f64, f64), (f64, f64)) {
        let hold = Ratchet::of(scene, Law::named(scene, "hold"), false);
        let slip = Ratchet::of(scene, Law::named(scene, "slip"), false);
        assert!(
            hold.law.rows == slip.law.rows && (hold.mgc - slip.mgc).abs() <= 1e-12 * hold.mgc,
            "one tooth and one pawl, at two loads"
        );
        let (th, ts) = (
            wheel_load(scene, &hold.law.body_a),
            wheel_load(scene, &slip.law.body_a),
        );
        let limit = hold.face * hold.mgc;
        assert!(
            th.0 < limit && ts.0 > limit,
            "the hold's load under s_f m g c = {limit}, the slip's over it"
        );
        for t in [th.0, ts.0] {
            assert!(
                (t / limit - 1.0).abs() <= JUST,
                "a load {t} within {JUST} of {limit}"
            );
        }
        println!(
            "ratchet_hold: z = {}, Delta = {} rad, delta = {} rad, s_b = {:.6}, s_f = {:.6}, m g c \
             = {:.6e} N m, s_f m g c = {limit:.6} N m; T hold {:.6} ({:+.4}), T slip {:.6} ({:+.4})",
            hold.z,
            hold.rise,
            hold.width,
            hold.back,
            hold.face,
            hold.mgc,
            th.0,
            th.0 / limit - 1.0,
            ts.0,
            ts.0 / limit - 1.0
        );
        (hold, slip, th, ts)
    }
}

impl Case for RatchetHold {
    fn name(&self) -> &'static str {
        "ratchet_hold"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Static]
    }
    fn derive(&self, scene: &Json, _h: f64) -> Vec<Expected> {
        let (hold, slip, (t, r), _) = Self::setting(scene);
        let tol = newton_tol_of(scene);
        let run = num(path(scene, &["scenario", "duration"]));
        vec![
            Expected {
                quantity: label(format!(
                    "WheelHold's travel back at the end, 0: its load's moment T = {t:.6} N m under \
                     s_f m g c = {:.6} N m (rad)",
                    hold.face * hold.mgc
                )),
                value: 0.0,
                tol: r * tol * run * run / hinge_inertia(scene, &hold.law.body_a),
            },
            Expected {
                quantity: "the hold's force on its wheel at the end, the load's moment T (N m; \
                           law_reaction)",
                value: t,
                tol: r * tol,
            },
            Expected {
                quantity: "the hold's force on its pawl at the end, the pawl's moment m g c, level \
                           at the foot (N m; law_force)",
                value: hold.mgc,
                tol,
            },
            Expected {
                quantity: label(format!(
                    "WheelSlip past its face, its travel back over delta = {} rad: 1 when it is",
                    slip.width
                )),
                value: 1.0,
                tol: 0.5,
            },
        ]
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let (hold, slip, ..) = Self::setting(&out.run.scene);
        let last = out.run.t.len() - 1;
        let q = out.run.dof("q", &hold.law.body_a);
        let qs = out.run.dof("q", &slip.law.body_a);
        let back = qs
            .iter()
            .map(|x| qs[0] - x)
            .fold(f64::NEG_INFINITY, f64::max);
        vec![
            q[0] - q[last],
            law_col(out, "law_reaction", "hold")[last],
            law_col(out, "law_force", "hold")[last],
            if back > slip.width { 1.0 } else { 0.0 },
        ]
    }
}

// tendons.laws[] = {"name": "catch", "body_a": "Wheel", "body_b": "Pallet", "sense": ">=", "period":
// 2 pi / z, "point": the pallet's tip, "profile": one tooth from its foot}, the wheel on a motor
// at a constant negative duty, the pallet a driven hinge lifted by its angle table; rung Z.8.
/// An escapement-like catch (rung Z.8, 1.16.0's "escapement-like catches";
/// `docs/mechanisms.md`'s row): `Wheel`, an escape wheel of z teeth
/// ([`Ratchet`]) wound backward into its tooth's face by a motor at a
/// constant duty u < 0 (a clock's weight or mainspring: at rest it turns
/// the wheel with `|u| T_s`, wherever the wheel stands, where a world load at
/// a point of the wheel would turn with it), and `Pallet`, a driven hinge
/// seated at the foot, lifted n times past the tooth's crest by its angle
/// table and let down again.  Each lift lets the wheel go one tooth: while
/// the pallet is above the crest (`tau_A`, from its table) the wheel runs
/// free, at least `w_inf (tau_A - tau_m (1 - exp(-tau_A / tau_m)))` (the
/// motor's line from rest, `w_inf = |u| w0`, `tau_m = I w0 / T_s`), which the
/// derive asserts over the face's width delta, so it is past the crest when
/// the pallet comes down; and at most `delta + a t_A tau_A + a tau_A^2 / 2`
/// (`a = |u| T_s / I`, undamped and from rest at the lift's start, `t_A` the
/// rise to the crest), which it asserts under the pitch, so it has not
/// reached the next crest.  Coming down onto the back, at about the rate
/// the back recedes under the running wheel (so its push is gentle), the
/// pallet is at the foot's level before the wheel reaches the next face,
/// which stops it there (rung Z.8's finding: a pallet still part-way down
/// when the wheel strikes the next face at 38 rad/s let the wheel through
/// that face, the solver's and not this case's to answer; the report
/// keeps its scene):
///
/// - **the wheel's turn at the end, -n P** (P the pitch), within the
///   motor's residual over the run, `newton_tol T_run^2 / I`, `ratchet_hold`'s
///   form;
/// - **the catch's force on the wheel at the end, `|u| T_s`**
///   (`law_reaction`), within `newton_tol`.
///
/// The pallet is driven, so the share of its two rows at the foot is the
/// least-norm one and `law_force` is not read; the closes are not counted
/// (the wheel lags the face as the lift starts, a spell of a step or two
/// that a click is not).  Static, read at the run's end.
struct EscapementCatch;

impl EscapementCatch {
    /// (the ratchet, n, the motor's (`|u| T_s`, `w0`), the wheel's inertia).
    fn setting(scene: &Json) -> (Ratchet, f64, (f64, f64), f64) {
        let catch = Ratchet::of(scene, Law::named(scene, "catch"), false);
        let wheel = catch.law.body_a.clone();
        let motor = scene
            .get("drives")
            .map_or(&[][..], arr)
            .iter()
            .find(|d| st(d, "body") == wheel && st(d, "type") == "motor")
            .unwrap_or_else(|| panic!("{wheel}: its motor"));
        let duty: Vec<Vec<f64>> = arr(path(motor, &["duty"]))
            .iter()
            .map(common::nums)
            .collect();
        let u = duty[0][1];
        assert!(
            u < 0.0 && duty.iter().all(|r| (r[1] - u).abs() <= 0.0),
            "{wheel}: a constant duty, backward into the face"
        );
        let (ts, w0) = (
            num(path(motor, &["stall_torque"])),
            num(path(motor, &["noload_speed"])),
        );
        let inertia = hinge_inertia(scene, &wheel);
        let rows = angle_rows(scene, &catch.law.body_b)
            .unwrap_or_else(|| panic!("{}: its angle table", catch.law.body_b));
        assert!(
            rows[0].1 == 0.0,
            "the pallet seated at the foot at the start"
        );
        let (a, pitch, crest) = (-u * ts / inertia, 2.0 * PI / catch.z, catch.rise);
        let (w_inf, tau_m) = (-u * w0, inertia * w0 / ts);
        // each lift: when the pallet starts up, passes the crest up and down again
        let cross =
            |r0: (f64, f64), r1: (f64, f64)| r0.0 + (r1.0 - r0.0) * (crest - r0.1) / (r1.1 - r0.1);
        let (mut n, mut start, mut up) = (0.0, 0.0, None);
        for w in rows.windows(2) {
            let (r0, r1) = (w[0], w[1]);
            if r0.1 == 0.0 && r1.1 > 0.0 {
                start = r0.0;
            }
            if r0.1 <= crest && r1.1 > crest {
                up = Some(cross(r0, r1));
            }
            if r0.1 > crest && r1.1 <= crest {
                let t_up = up
                    .take()
                    .unwrap_or_else(|| panic!("the pallet came down before it went up"));
                let tau = cross(r0, r1) - t_up;
                let low = w_inf * (tau - tau_m * (1.0 - (-tau / tau_m).exp()));
                let high = catch.width + a * (t_up - start) * tau + a * tau * tau / 2.0;
                assert!(
                    low > catch.width && high < pitch,
                    "lift {n}: the wheel's run while the pallet is over the crest, {low} to {high} \
                     rad, past the face's width {} and short of the pitch {pitch}",
                    catch.width
                );
                n += 1.0;
            }
        }
        assert!(
            n >= 2.0 && rows[rows.len() - 1].1 == 0.0,
            "lifts, and the pallet down at the end"
        );
        println!(
            "escapement_catch: z = {}, P = {pitch:.6} rad, Delta = {crest} rad, delta = {} rad, n = \
             {n} lifts; |u| T_s = {} N m, w0 = {w0} rad/s, I = {inertia:.3e} kg m^2",
            catch.z,
            catch.width,
            -u * ts
        );
        (catch, n, (-u * ts, w0), inertia)
    }
}

impl Case for EscapementCatch {
    fn name(&self) -> &'static str {
        "escapement_catch"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Static]
    }
    fn derive(&self, scene: &Json, _h: f64) -> Vec<Expected> {
        let (catch, n, (t, _), inertia) = Self::setting(scene);
        let tol = newton_tol_of(scene);
        let run = num(path(scene, &["scenario", "duration"]));
        let pitch = 2.0 * PI / catch.z;
        vec![
            Expected {
                quantity: label(format!(
                    "the wheel's turn at the end, -n P = -{n} x {pitch:.6} rad: one tooth a lift"
                )),
                value: -n * pitch,
                tol: tol * run * run / inertia,
            },
            Expected {
                quantity: "the catch's force on its wheel at the end, the motor's |u| T_s (N m; \
                           law_reaction)",
                value: t,
                tol,
            },
        ]
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let (catch, ..) = Self::setting(&out.run.scene);
        let last = out.run.t.len() - 1;
        let q = out.run.dof("q", &catch.law.body_a);
        vec![q[last], law_col(out, "law_reaction", "catch")[last]]
    }
}

// tendons.laws[] = {"name": "pawl", "body_a": "Wheel", "body_b": "Pawl", "sense": ">=", "period":
// 2 pi / z, "point": the pawl's tip, "profile": one tooth from its foot}, the wheel driven, the
// pawl on its weight and a joint spring; runs since rung Z.3, green since rung Z.4 (off RED: its
// closes counted at the step); ratchet_clicks_tenth, the same scene at a tenth of the output rate.
/// Q.0's row 34 (rung Q.6; rung Z.1 on Z.0-derive's section 6.4), "the
/// pawl's clicks as the wheel turns forward": `Wheel`, a driven hinge with
/// z teeth ([`Ratchet`]) turned forward through n whole turns at a constant
/// rate w, then held; `Pawl` pressed on by its weight and a joint spring
/// (stiffness k, rest `q_r` below the foot), seated at the foot at the pose.
///
/// - **clicks per turn equal to the tooth count, z**: the faces lie at k 2
///   pi / z - delta to k 2 pi / z, k = 1, 2, ..., so a whole turn from the
///   foot crosses exactly z of them;
/// - **the clicks over the drive's turns, n z** (the last face's fall ends
///   as the drive holds).
///
/// A click is the pawl falling through its tooth's mid-height having ridden
/// a quarter tooth above it (Q.6's reading; in events, a `law_close` after a
/// `law_open`).  The derive asserts each fall is one click: off a crest the
/// pawl falls under at least alpha = (m g c cos(Delta) + k (0 - `q_r`)) /
/// I, so it is at the foot's level within `t_f` <= delta / w + sqrt(2 Delta
/// / alpha) (Z.0's section 6.4), when the next back has risen at most `s_b`
/// w sqrt(2 Delta / alpha), asserted under Delta / 2.  Static: counts,
/// each held exactly (half a click).  Red until the law's gap was written
/// (`RED`, rung Z.3: the law ran, and the read failed naming `law_gap`).
///
/// Rung Z.4 (the pass line: "closes counted at the step ... at the case's
/// output rate and again at a tenth of it"): the clicks are the law's
/// closes found at its steps (`law_closes`, `Solver::law_watch`), read at
/// the run's last frame; `ratchet_clicks_tenth` is the same scene at a
/// tenth of the output rate (its derive asserts it, against this case's
/// file), whose frames are each ten of this one's and so cannot see a
/// spell a frame might: the two counts are the same, exactly.  One struct,
/// two cases, each named by its folder.
struct RatchetClicks(&'static str);

/// The output rate's divisor of `ratchet_clicks_tenth` (the pass line's "a
/// tenth").
const TENTH: f64 = 10.0;

impl RatchetClicks {
    /// (the ratchet, the turns n, the rate w); the tenth's scene held to be
    /// `ratchet_clicks`' at a tenth of its output rate.
    fn setting(&self, scene: &Json) -> (Ratchet, f64, f64) {
        if self.0 == "ratchet_clicks_tenth" {
            let whole = read_json(&folder("ratchet_clicks").join("scene.json"));
            let key = ["scenario", "output_rate"];
            let rate = num(path(&whole, &key));
            assert!(
                (num(path(scene, &key)) * TENTH - rate).abs() <= 0.0,
                "ratchet_clicks_tenth's rate a tenth of ratchet_clicks' {rate}"
            );
            // what a motion of the invariance tier leaves (the harness moves the bodies, their
            // points and gravity, and the run writes the scene back at its version): the drive,
            // the duration, the law, the pawl's spring, the step
            for keys in [
                &["drives"][..],
                &["scenario", "duration"],
                &["tendons", "laws"],
                &["tendons", "springs"],
            ] {
                let d = |x: &Json| dumps(path(x, keys), &DumpOptions::scene());
                assert!(
                    d(&whole) == d(scene),
                    "ratchet_clicks_tenth's {keys:?} is ratchet_clicks'"
                );
            }
            assert!(
                (step_of(&whole) - step_of(scene)).abs() <= 0.0,
                "ratchet_clicks_tenth's step is ratchet_clicks'"
            );
        }
        if self.0 == "ratchet_clicks_mu" {
            let whole = read_json(&folder("ratchet_clicks").join("scene.json"));
            for keys in [
                &["drives"][..],
                &["scenario", "duration"],
                &["scenario", "output_rate"],
                &["tendons", "springs"],
            ] {
                let d = |x: &Json| dumps(path(x, keys), &DumpOptions::scene());
                assert!(
                    d(&whole) == d(scene),
                    "ratchet_clicks_mu's {keys:?} is ratchet_clicks'"
                );
            }
            assert!(
                (step_of(&whole) - step_of(scene)).abs() <= 0.0,
                "ratchet_clicks_mu's step is ratchet_clicks'"
            );
            let (a, b) = (Law::named(&whole, "pawl"), Law::named(scene, "pawl"));
            assert!(
                a.rows == b.rows
                    && (a.sense, a.period, a.point, a.spline)
                        == (b.sense, b.period, b.point, b.spline)
                    && (&a.body_a, &a.body_b) == (&b.body_a, &b.body_b)
                    && a.mu.is_none()
                    && b.mu.is_some(),
                "ratchet_clicks_mu's law is ratchet_clicks' with a mu"
            );
        }
        let mut laws = Law::all(scene).into_iter();
        let (Some(law), None) = (laws.next(), laws.next()) else {
            panic!("one law, the ratchet's");
        };
        let rough = self.0 == "ratchet_clicks_mu";
        let r = Ratchet::of(scene, law, rough);
        if rough {
            self.rough(scene, &r);
        }
        let (rows, w) = cam_table(scene, &r.law.body_a);
        let n = rows[rows.len() - 1].1 / (2.0 * PI);
        assert!(
            n >= 1.0 && (n - n.round()).abs() <= 1e-12,
            "the wheel turned through whole turns"
        );
        let sp = JointSpring::of(scene);
        assert!(
            sp.joint == r.law.body_b && sp.q0 < 0.0 && sp.c <= 0.0,
            "the pawl's spring, its rest below the foot, no damper"
        );
        let alpha = (r.mgc * r.rise.cos() + sp.k * -sp.q0) / r.inertia;
        let fall = (2.0 * r.rise / alpha).sqrt();
        let risen = r.back * w * fall;
        assert!(
            risen < 0.5 * r.rise,
            "the pawl falls past mid-tooth off each face: the back rises {risen} under it"
        );
        println!(
            "ratchet_clicks: z = {}, n = {}, w = {w:.6} rad/s, alpha = {alpha:.4} rad/s^2, t_f <= \
             {:.6} s, the back's rise {risen:.6} rad under Delta / 2 = {:.6}",
            r.z,
            n.round(),
            r.width / w + fall,
            0.5 * r.rise
        );
        (r, n.round(), w)
    }
}

impl RatchetClicks {
    /// `ratchet_clicks_mu`'s back, not self-locking (rung Z.4, attempt 2;
    /// the batch's ruling 5): the wheel driven forward, the pawl's tip
    /// slips over the back at `v_t = T w > 0` (T = |`s_b` e - u|, Slip's `tn`),
    /// so the friction on it is `-mu kappa lam` along t^, and the pawl's
    /// lift is `lam (1 - mu kappa J_b)`, `J_b = t^ . e`, `kappa = T / |e x
    /// u|`: the law holds the pawl on the back only while `mu kappa J_b <
    /// 1` (a pressure angle under 90 degrees less atan(mu)).  Asserted over
    /// the pawl's whole ride, its tip turned about its axis by `q_b` in [0,
    /// Delta] (e turns with it; u, the wheel's motion at the tip, is `w_a x
    /// (p - o_a)` at any wheel angle), its largest printed.  Off the back the
    /// pawl falls free (no normal, no friction), so its fall, the derive's
    /// `t_f`, is the frictionless case's.
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's symbols (Z.0-derive's section 4: e, u, t, p, r)"
    )]
    fn rough(&self, scene: &Json, r: &Ratchet) {
        let mu = r.law.mu.unwrap_or_else(|| panic!("{}: its mu", self.0));
        let (pawl, wheel) = (r.law.body_b.as_str(), r.law.body_a.as_str());
        let (ob, wb) = (origin(scene, pawl), axis_of(scene, pawl));
        let (oa, wa) = (origin(scene, wheel), axis_of(scene, wheel));
        let tip = sub(body_point(scene, pawl, r.law.point), ob);
        let steps = 64;
        let worst = (0..=steps)
            .map(|i| {
                let qb = r.rise * f64::from(i) / f64::from(steps);
                let p = add(ob, turn_about(wb, qb, tip));
                let (e, u) = (cross(wb, sub(p, ob)), cross(wa, sub(p, oa)));
                let t = sub(scale(r.back, e), u);
                let tn = norm(t);
                let kappa = tn / norm(cross(e, u));
                mu * kappa * dot(t, e) / tn
            })
            .fold(f64::NEG_INFINITY, f64::max);
        assert!(
            worst < 1.0,
            "{}: the back self-locks, mu kappa J_b = {worst} at or past 1",
            self.0
        );
        println!(
            "{}: mu = {mu}, the back's mu kappa J_b at most {worst:.6} over the ride (under 1: \
             not self-locking)",
            self.0
        );
    }
}

impl Case for RatchetClicks {
    fn name(&self) -> &'static str {
        self.0
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Static]
    }
    fn derive(&self, scene: &Json, _h: f64) -> Vec<Expected> {
        let (r, n, w) = self.setting(scene);
        vec![
            Expected {
                quantity: label(format!(
                    "pawl's clicks per turn, the tooth count z: the law's closes found at its \
                     steps (law_closes), the wheel at w = {w:.6} rad/s"
                )),
                value: r.z,
                tol: 0.5,
            },
            Expected {
                quantity: label(format!("pawl's clicks over the drive's n = {n} turns, n z")),
                value: n * r.z,
                tol: 0.5,
            },
        ]
    }
    /// A click is the law's close after it opened (Z.0's section 6.4: in events, a `law_close`
    /// after a `law_open`), found at the steps (rung Z.4: the law open where its gap is above
    /// `solver.gap_hold` at a step's end, closed at or under it) and counted to the run's last
    /// frame (`law_closes`).  The pawl starts seated (its gap 0 at the lay), so every close
    /// follows an open.
    fn read(&self, out: &Out) -> Vec<f64> {
        let (r, n, _) = self.setting(&out.run.scene);
        let closes = law_col(out, "law_closes", &r.law.name);
        let opens = law_col(out, "law_opens", &r.law.name);
        let clicks = closes.last().copied().unwrap_or(f64::NAN);
        assert!(
            law_col(out, "law_gap", &r.law.name)[0] <= limit("gap_hold")
                && opens.last().copied().unwrap_or(f64::NAN) - clicks <= 1.0,
            "the pawl seated at the lay, so each close follows an open"
        );
        vec![clicks / n, clicks]
    }
}

// tendons.laws[] = {"name": "incline", "body_a": "Wedge", "body_b": "Follower", "sense": ">=",
// "mu": mu, "point": the follower's foot, "profile": [[0, 0], [x, x tan(phi)]]}; refused naming its
// .mu until the law's friction row (RED, rung Z.3), green since rung Z.4 (off RED: the friction
// box at the law's point, bounded by mu kappa lam); law_wedge_smooth, without mu, runs.
/// Rung Z.1's fifth case (Z.0-derive's section 6.5, M2), "a wedge pushed
/// under a weighted follower": `Wedge`, a slide driven forward at a
/// constant v, held, then back at a constant v; `Follower`, a slide
/// normal to it on a frictionless guide, pressed down with P (its weight
/// and its load along its axis); the law f(`q_a`) = `q_a` tan(phi), two
/// rows, with friction mu at the contact.  Two orthogonal slides, so the
/// pressure angle is phi (Z.0's section 4.2: tan(phi) = f') and kappa = 1
/// / cos(phi); at a constant v the follower rises (or falls) at f' v, no
/// acceleration, so its row is exact at every step:
///
/// - **forward, the drive's force P tan(phi + atan(mu))**, the law's
///   `-law_reaction` (its normal and its friction on the wedge), at the
///   forward stroke's middle;
/// - **back, P tan(phi - atan(mu))** at the back stroke's middle (phi over
///   atan(mu), asserted: the follower drives the wedge back).
///
/// A run whose friction were bounded by mu lam (lam the normal's share on
/// the follower) would read (tan(phi) + mu cos(phi)) / (1 - mu sin(phi)) P
/// forward (Z.0: 0.745571 P against 0.777778 P at tan(phi) = 0.5, mu =
/// 0.2): the case M2 asks for.  The derive asserts the two slides normal,
/// phi + atan(mu) under pi / 2 (no jam: ruling 5 (a)), the follower's
/// guide frictionless (no joint entry), the reads on frames and each
/// stroke's landing (the follower thrown at f' v as the wedge stops, or
/// left as it backs, lands within 2 f' v / a, a = P / m) inside its first
/// half.  Static, step-free.  Tolerances: `newton_tol` (2 + tan(phi +
/// atan(mu))), the follower's row and the drive's carried through the
/// contact.  Red until the law's friction ran (`RED`, its `.mu`, rung Z.3;
/// rung Z.4's friction row, its bound `mu kappa lam` from the law's point).
///
/// Rung Z.3: its mu = 0 quantity is a case of its own, `law_wedge_smooth`,
/// the same scene without `mu` (the friction table has none for its
/// bodies, which have no material), whose two reads are both P tan(phi):
/// the frictionless law, which runs since Z.3.  One struct, two cases,
/// each named by its folder; `law_wedge`'s law has friction (`mu` given),
/// the other's not, which the derive asserts.
struct LawWedge(&'static str);

/// [`LawWedge`]'s setting: tan(phi), mu, P, the two reads' frames.
struct WedgeSet {
    slope: f64,
    mu: f64,
    p: f64,
    forward: usize,
    back: usize,
}

impl LawWedge {
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's symbols, named as in Z.0-derive's sections 5 and 6"
    )]
    fn setting(&self, scene: &Json) -> WedgeSet {
        let mut laws = Law::all(scene).into_iter();
        let (Some(law), None) = (laws.next(), laws.next()) else {
            panic!("one law, the incline's");
        };
        assert_eq!(
            law.mu.is_some(),
            self.0 == "law_wedge",
            "{}: the incline's mu given in law_wedge, and only there",
            self.0
        );
        assert!(
            !law.spline && law.period.is_none() && law.sense > 0.0 && law.rows.len() == 2,
            "the incline: one straight piece, the follower above it"
        );
        let (e, u) = law_frame(scene, &law);
        assert!(
            dot(e, u).abs() <= 1e-12 * norm(e) * norm(u)
                && ["slide", "slide"]
                    == [
                        st(body(scene, &law.body_a), "kind"),
                        st(body(scene, &law.body_b), "kind")
                    ],
            "two slides, normal to each other"
        );
        let follower = law.body_b.as_str();
        assert!(
            scene
                .get("tendons")
                .and_then(|t| t.get("joints"))
                .map_or(&[][..], arr)
                .iter()
                .all(|j| st(j, "body") != follower),
            "{follower}'s guide frictionless"
        );
        let e = scale(1.0 / norm(e), e);
        let m = mass(scene, follower);
        let p = -dot(
            add(scale(m, gravity(scene)), steady_load(scene, follower)),
            e,
        );
        assert!(p > 0.0, "{follower} pressed down onto the incline");
        let slope = law.at(0.0)[1];
        // the smooth case's mu: none given, and no material on either body (so no friction
        // table's), asserted in the scene by `Scene::law_mu` at the run
        let mu = law.mu.unwrap_or(0.0);
        let (phi, rho) = (slope.atan(), mu.atan());
        assert!(
            phi > rho && phi + rho < PI / 2.0,
            "phi over atan(mu), so the follower drives the wedge back, and phi + atan(mu) under pi / \
             2, so it does not jam"
        );
        let rows = angle_rows(scene, &law.body_a).unwrap_or_else(|| panic!("the wedge's table"));
        assert!(
            rows.len() == 4
                && rows[0] == (0.0, 0.0)
                && rows[1].1 > 0.0
                && (rows[2].1 - rows[1].1).abs() <= 0.0
                && rows[3].1.abs() <= 0.0,
            "the wedge forward, held, back"
        );
        let (lo, hi) = (law.rows[0][0], law.rows[1][0]);
        assert!(
            lo <= 0.0 && hi >= rows[1].1,
            "the stroke on the profile's rows"
        );
        let a = p / m;
        for (v, from, to) in [
            (rows[1].1 / rows[1].0, rows[1].0, rows[2].0),
            (rows[1].1 / (rows[3].0 - rows[2].0), rows[2].0, rows[3].0),
        ] {
            assert!(
                2.0 * slope * v / a < 0.5 * (to - from),
                "the follower lands within the first half of the stroke from {from} s"
            );
        }
        WedgeSet {
            slope,
            mu,
            p,
            forward: on_frame(scene, 0.5 * rows[1].0),
            back: on_frame(scene, 0.5 * (rows[2].0 + rows[3].0)),
        }
    }
}

impl Case for LawWedge {
    fn name(&self) -> &'static str {
        self.0
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Static]
    }
    fn derive(&self, scene: &Json, _h: f64) -> Vec<Expected> {
        let s = self.setting(scene);
        let tol = newton_tol_of(scene);
        let (phi, rho) = (s.slope.atan(), s.mu.atan());
        let up = (phi + rho).tan();
        vec![
            Expected {
                quantity: label(format!(
                    "the drive's force on the wedge forward, P tan(phi + atan(mu)), tan(phi) = {}, \
                     mu = {}, P = {:.6} N (N; -law_reaction)",
                    s.slope, s.mu, s.p
                )),
                value: s.p * up,
                tol: tol * (2.0 + up),
            },
            Expected {
                quantity: "the drive's force on the wedge back, P tan(phi - atan(mu)) (N; \
                           -law_reaction)",
                value: s.p * (phi - rho).tan(),
                tol: tol * (2.0 + up),
            },
        ]
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let s = self.setting(&out.run.scene);
        let r = law_col(out, "law_reaction", "incline");
        vec![-r[s.forward], -r[s.back]]
    }
}

// tendons.laws[] = [{"name": "hold", "body_a": "WedgeHold", "body_b": "FollowerHold", "sense": ">=",
// "mu": mu, "point": the follower's foot, "profile": [[-x, -x tan(phi_h)], [x, x tan(phi_h)]]},
// {"name": "slip", ... phi_s}]; rung Z.4 (the pass line's "it self-locks below atan mu").
/// Rung Z.4's wedge left to itself (Z.0's section 4.3: "it self-locks where
/// phi < rho"): two wedges, each a free slide along x (mass M, no drive),
/// under a follower (a slide along z, mass m, its guide frictionless)
/// pressed down with P, the incline's friction mu at the follower's foot,
/// one incline under the friction angle and one over it, `tan(phi_h)` <
/// mu < `tan(phi_s)` (asserted, each within [`JUST`] of mu), both seated at
/// rest at the start.  Two orthogonal slides: the contact's normal at phi
/// from the follower's axis, its friction along the incline.
///
/// - **under atan(mu) the wedge holds**: the contact's force on the wedge
///   must then be along the follower's axis, P, so the friction along the
///   incline is P sin(`phi_h`) and the normal P cos(`phi_h`), their ratio
///   `tan(phi_h)` under mu: it sticks.  Read: the wedge's travel and speed
///   at the end, 0, and the friction, P sin(`phi_h`) (`law_friction`);
/// - **over atan(mu) it is driven back**: sliding, the follower's row
///   (F (cos phi + mu sin phi) - P = m tan(phi) a) and the wedge's (-F (sin
///   phi - mu cos phi) = M a) give the wedge a constant acceleration a = -F
///   (sin phi - mu cos phi) / M, F = P / ((cos phi + mu sin phi) + (m tan(phi)
///   / M) (sin phi - mu cos phi)).  Read: its speed at the end, a T: the
///   step's velocity is exact under a constant acceleration (step-free).
///
/// Static.  Tolerances: `newton_tol` (N) a step on each momentum row,
/// carried to a speed over the run as `newton_tol` T / M and to a travel
/// as `newton_tol` T^2 / M; the friction `newton_tol` (2 + `tan(phi_h)`), as
/// [`LawWedge`]'s.
struct LawWedgeLock;

/// One of [`LawWedgeLock`]'s pairs: its law, tan(phi), mu, P, M, m.
struct LockPair {
    law: Law,
    slope: f64,
    mu: f64,
    p: f64,
    big_m: f64,
    m: f64,
}

impl LockPair {
    /// The pair whose law is `law`, its follower's P along -e.
    fn of(scene: &Json, law: Law) -> LockPair {
        assert!(
            !law.spline && law.period.is_none() && law.sense > 0.0 && law.rows.len() == 2,
            "{}: one straight piece, the follower above it",
            law.name
        );
        let (e, u) = law_frame(scene, &law);
        assert!(
            dot(e, u).abs() <= 1e-12 * norm(e) * norm(u),
            "{}: two slides, normal to each other",
            law.name
        );
        let e = scale(1.0 / norm(e), e);
        let follower = law.body_b.as_str();
        let m = mass(scene, follower);
        let p = -dot(
            add(scale(m, gravity(scene)), steady_load(scene, follower)),
            e,
        );
        assert!(p > 0.0, "{follower} pressed down onto the incline");
        let driven = |b: &str| {
            scene
                .get("drives")
                .map_or(&[][..], arr)
                .iter()
                .any(|d| st(d, "body") == b)
        };
        assert!(
            !driven(&law.body_a) && !driven(follower),
            "{}: the wedge and the follower free",
            law.name
        );
        let mu = law.mu.unwrap_or_else(|| panic!("{}: its mu", law.name));
        LockPair {
            slope: law.at(0.0)[1],
            mu,
            p,
            big_m: mass(scene, &law.body_a),
            m,
            law,
        }
    }

    /// The wedge's acceleration sliding back (m/s^2, along its axis).
    fn accel(&self) -> f64 {
        let (c, s) = (self.slope.atan().cos(), self.slope.atan().sin());
        let f = self.p / ((c + self.mu * s) + self.m * self.slope / self.big_m * (s - self.mu * c));
        -f * (s - self.mu * c) / self.big_m
    }
}

impl LawWedgeLock {
    /// (the holding pair, the slipping pair, the run's duration).
    fn setting(scene: &Json) -> (LockPair, LockPair, f64) {
        let mut laws = Law::all(scene).into_iter();
        let (Some(a), Some(b), None) = (laws.next(), laws.next(), laws.next()) else {
            panic!("two laws: the holding wedge's, then the slipping one's");
        };
        let (hold, slip) = (LockPair::of(scene, a), LockPair::of(scene, b));
        assert_eq!(
            (hold.law.name.as_str(), slip.law.name.as_str()),
            ("hold", "slip")
        );
        assert!(
            (hold.mu - slip.mu).abs() <= 0.0
                && hold.slope < hold.mu
                && slip.slope > slip.mu
                && (hold.slope / hold.mu - 1.0).abs() <= JUST
                && (slip.slope / slip.mu - 1.0).abs() <= JUST,
            "one mu, the inclines just under and just over it: {} < {} < {}",
            hold.slope,
            hold.mu,
            slip.slope
        );
        let duration = num(path(scene, &["scenario", "duration"]));
        // the slipping follower stays on its incline's piece to the end
        let travel = 0.5 * slip.accel() * duration * duration;
        assert!(
            travel > slip.law.rows[0][0],
            "the slipping wedge's travel {travel} m within its table"
        );
        (hold, slip, duration)
    }
}

impl Case for LawWedgeLock {
    fn name(&self) -> &'static str {
        "law_wedge_lock"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Static]
    }
    fn derive(&self, scene: &Json, _h: f64) -> Vec<Expected> {
        let (hold, slip, t) = Self::setting(scene);
        let tol = newton_tol_of(scene);
        let phi = hold.slope.atan();
        vec![
            Expected {
                quantity: label(format!(
                    "the holding wedge's travel at the end, 0: tan(phi) = {} under mu = {} (m)",
                    hold.slope, hold.mu
                )),
                value: 0.0,
                tol: tol * t * t / hold.big_m,
            },
            Expected {
                quantity: "the holding wedge's speed at the end, 0 (m/s)",
                value: 0.0,
                tol: tol * t / hold.big_m,
            },
            Expected {
                quantity: label(format!(
                    "the holding friction at the end, P sin(phi), P = {:.6} N: tan(phi) of the \
                     normal, under mu (N; law_friction)",
                    hold.p
                )),
                value: hold.p * phi.sin(),
                tol: tol * (2.0 + hold.slope),
            },
            Expected {
                quantity: label(format!(
                    "the slipping wedge's speed at the end, a T, a = -F (sin phi - mu cos phi) / M, \
                     tan(phi) = {} over mu = {}, M = {} kg, m = {} kg, T = {t} s (m/s)",
                    slip.slope, slip.mu, slip.big_m, slip.m
                )),
                value: slip.accel() * t,
                tol: tol * t / slip.big_m,
            },
        ]
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let (hold, slip, _) = Self::setting(&out.run.scene);
        let last = |a: &str, b: &str| out.run.dof(a, b).last().copied().unwrap_or(f64::NAN);
        vec![
            last("q", &hold.law.body_a),
            last("v", &hold.law.body_a),
            law_col(out, "law_friction", "hold")
                .last()
                .copied()
                .unwrap_or(f64::NAN),
            last("v", &slip.law.body_a),
        ]
    }
}

// -- the belt (rung Q.6, 1.11.0; reviewed at rung AB.1, 1.18.0: red, each case waiting for the belt) ----

// The proposal (goal-v1.11.0's item 4; Q.0's appendix A.7, under the owner's rulings of 2026-11-30),
// which goal-v1.18.0 adopts (AB.0-derive's section 1, the owner's ruling 1 (a) of AB.1):
//
//   "tendons": {"cables": [{"name": NAME, "closed": true, ..., "nodes": [WRAP, WRAP, ...]}]}
//
// - `closed`: the route closes on itself, its last node's span running back to its first; no
//   `end`, no `drum` (a `drum` winds a cord's end, and a closed belt has none), its nodes `wrap`s
//   on the pulleys (hinged bodies the belt wraps), laid at its `pretension` T0 (every span);
// - each wrap's side is its `axis`: the belt wraps counter-clockwise about it (a right-handed
//   turn), so wraps on parallel axes of one sense are an open belt, of opposed senses a crossed
//   one (refused: AB.0-derive's section 8);
// - a wrap's friction is today's (the capstan law over its wrap, `capstan_slip`);
// - a closed route of n nodes has n segments, segment j from node j to node j + 1 mod n
//   (`cable:j`), and every node is inner (`cable:k`, k from 0: AB.0-derive's section 5); its
//   outputs are today's cable's.
//
// Today a tendon cable holds name, EA, diameter, material, damping, pretension, slack, break_load,
// safety_factor, min_bend_radius, color and nodes, and refuses `closed` by name
// (`tendons.cables[0](belt).closed: expected one of tendon cable's fields: ...`, exit 65; it is
// written before `nodes`, so it is the first unknown field the reader meets): that refusal is what
// `RED` expects of each case below.  (Without `closed`, a route of wraps alone is refused as a
// route without ends: the same proposal.)  Rung AB.2 read `closed` and rung AB.3 laid it; rung
// AB.4 steps it, and the three cases below left `RED` there.
//
// Each segment of a two-pulley belt runs from one pulley's marker (its wrap's mid-arc) to the
// other's, so it is a span and half of each wrap: the two are equal for an open belt, and with
// the closed path's length held, sum_j L0_j T_j = T0 L (AB.0-derive's section 6) gives T1 + T2 =
// 2 T0 while both nodes hold.

/// How far either side of its threshold a belt's pair runs (goal-v1.18.0's
/// rung AB.1, the pass line's 0.98 and 1.02): the `hold` belt's motor at
/// one less this of the slip torque, the `slip` belt's at one plus this.
/// The scene's duty is written to seven figures, so each is held to it
/// within [`BELT_DUTY_FIGURES`].
const BELT_JUST: f64 = 0.02;

/// How close a belt pair's torque must sit to 1 -+ [`BELT_JUST`] of its
/// threshold (relative): the duty's seven figures, rounded, are within 5e-7
/// of the duty, which is about 0.5 of each.
const BELT_DUTY_FIGURES: f64 = 1e-6;

/// An open belt as the proposal writes it (the section's head): the
/// scene's cable `cable`, `closed`, over two wraps on hinges whose parallel
/// axes have one sense, the smaller first (`small`, then `large`).
struct Belt {
    r1: f64,
    r2: f64,
    /// The centres' distance (m).
    c: f64,
    /// Each pulley's wrap: the small one's pi - 2 asin((r2 - r1) / C), the
    /// large one's pi + the same.
    wrap: (f64, f64),
    /// The belt on each pulley's material.
    mu: (f64, f64),
    t0: f64,
    ea: f64,
    beta: f64,
    /// Each segment's rest length (both the same): a span sqrt(C^2 - (r2 -
    /// r1)^2) and half of each wrap, r1 th1 / 2 + r2 th2 / 2, laid at T0:
    /// over 1 + T0 / `EA`.
    l0: f64,
}

/// A closed cable's wraps, checked as the section's head writes them: the
/// cable `name`, `closed`, its nodes each a `wrap` on the bodies `bodies` in
/// order, each centred on its hinge's origin and turning about its hinge's
/// axis, the axes parallel and of one sense.  Returns the cable, its nodes,
/// the common axis (world, unit) and each wrap's centre (world).
fn closed_wraps<'a>(
    scene: &'a Json,
    name: &str,
    bodies: &[&str],
) -> (&'a Json, &'a [Json], [f64; 3], Vec<[f64; 3]>) {
    let cab = cable_named(scene, name);
    assert!(
        matches!(cab.get("closed"), Some(Json::Bool(true))),
        "{name}: a closed belt"
    );
    let nodes = arr(path(cab, &["nodes"]));
    assert_eq!(nodes.len(), bodies.len(), "{name}: a wrap a pulley");
    assert!(
        nodes.iter().all(|n| st(n, "type") == "wrap"),
        "{name}: each a wrap: a closed belt has no end"
    );
    let axis = |n: &Json| {
        let b = body(scene, st(n, "body"));
        unit(qrot(body_turn(b), v3(path(n, &["axis"]))))
    };
    let a1 = axis(&nodes[0]);
    let mut centres = Vec::new();
    for (n, want) in nodes.iter().zip(bodies) {
        assert_eq!(st(n, "body"), *want, "{name}: the pulleys in order");
        assert!(
            (dot(axis(n), a1) - 1.0).abs() <= 1e-12,
            "{name}: {want}: parallel axes of one sense, an open belt"
        );
        assert!(
            (dot(axis(n), axis_of(scene, want)) - 1.0).abs() <= 1e-12,
            "{name}: {want}: its wrap about its hinge's axis"
        );
        let centre = node_world(scene, n);
        assert!(
            norm(sub(centre, body_point(scene, want, [0.0; 3]))) <= 0.0,
            "{name}: {want}: its wrap centred on its hinge"
        );
        assert!(
            dot(sub(centre, node_world(scene, &nodes[0])), a1).abs() <= 1e-12,
            "{name}: the pulleys in one plane"
        );
        centres.push(centre);
    }
    (cab, nodes, a1, centres)
}

impl Belt {
    fn of(scene: &Json, cable: &str, small: &str, large: &str) -> Belt {
        let (cab, nodes, _, centres) = closed_wraps(scene, cable, &[small, large]);
        let (r1, r2) = (
            num(path(&nodes[0], &["radius"])),
            num(path(&nodes[1], &["radius"])),
        );
        let c = norm(sub(centres[1], centres[0]));
        assert!(
            r1 < r2 && r2 - r1 < c,
            "{cable}: the small pulley first, the belt clear of both"
        );
        let half = ((r2 - r1) / c).asin();
        let material = st(cab, "material");
        let mu_of = |name: &str| mu(scene, material, st(body(scene, name), "material"));
        let t0 = num(path(cab, &["pretension"]));
        assert!(t0 > 0.0, "{cable}: laid at a pretension");
        let ea = num(path(cab, &["EA"]));
        let wrap = (PI - 2.0 * half, PI + 2.0 * half);
        let span = (c * c - (r2 - r1) * (r2 - r1)).sqrt();
        Belt {
            r1,
            r2,
            c,
            wrap,
            mu: (mu_of(small), mu_of(large)),
            t0,
            ea,
            beta: cab.get("damping").map_or(0.0, num),
            l0: (span + r1 * wrap.0 / 2.0 + r2 * wrap.1 / 2.0) / (1.0 + t0 / ea),
        }
    }

    /// The tension difference each pulley holds before the belt slips on
    /// it: T1 - T2 = 2 T0 (e^{mu th} - 1) / (e^{mu th} + 1), from T1 / T2 =
    /// e^{mu th} (the capstan law) and T1 + T2 = 2 T0 (the section's head).
    fn slip_difference(&self) -> (f64, f64) {
        let d = |mu: f64, th: f64| {
            let e = (mu * th).exp();
            2.0 * self.t0 * (e - 1.0) / (e + 1.0)
        };
        (d(self.mu.0, self.wrap.0), d(self.mu.1, self.wrap.1))
    }

    /// K, the two spans' stiffness to the belt's stretch x = r1 q1 - r2 q2
    /// with both nodes held: each segment's length moves by x (one longer,
    /// the other shorter), so T1 - T2 = 2 `EA` x / L0 = K x.
    fn stiffness(&self) -> f64 {
        2.0 * self.ea / self.l0
    }
}

/// The scene's drive of `kind` on `name`.
fn drive_of<'a>(scene: &'a Json, name: &str, kind: &str) -> &'a Json {
    arr(path(scene, &["drives"]))
        .iter()
        .find(|d| st(d, "body") == name && st(d, "type") == kind)
        .unwrap_or_else(|| panic!("{name}: a {kind} drive"))
}

/// A linear model's run under backward Euler (rung AB.1), the method's own
/// map on M q'' = f(t) - C q' - G^T (k (G q + beta G q')), from rest at the
/// lay: coordinates q (each a hinge's angle or a slide's travel, from the
/// lay), M diagonal, G the segments' lengths' rows (`g[j][i]`, segment j's
/// length per unit of coordinate i), k each segment's `EA` / L0, beta the
/// cord's damping, `c_own` each coordinate's own damping (a motor's `T_s` /
/// w0), `force(t)` the generalized force at t.  A belt whose every node
/// holds is this model exactly (its centres do not move, so each segment's
/// length is linear in the coordinates: AB.0-derive's section 3).  Each
/// step: (M + h C + h^2 K) v1 = M v + h (f(t + h) - K q), q1 = q + h v1,
/// K = G^T diag(k) G, C = beta K + diag(`c_own`).  Returns each step's
/// segments' tension changes from the lay.
#[expect(
    clippy::many_single_char_names,
    clippy::too_many_arguments,
    reason = "the method's quantities, named as in the doc, each its own argument"
)]
fn belt_be(
    m: &[f64],
    g: &[Vec<f64>],
    k: &[f64],
    beta: f64,
    c_own: &[f64],
    force: impl Fn(f64) -> Vec<f64>,
    h: f64,
    t_end: f64,
) -> Vec<Vec<f64>> {
    let n = m.len();
    let kk: Vec<Vec<f64>> = (0..n)
        .map(|a| {
            (0..n)
                .map(|b| (0..g.len()).map(|j| g[j][a] * k[j] * g[j][b]).sum())
                .collect()
        })
        .collect();
    let lhs: Vec<Vec<f64>> = (0..n)
        .map(|a| {
            (0..n)
                .map(|b| {
                    let own = if a == b { m[a] + h * c_own[a] } else { 0.0 };
                    own + h * beta * kk[a][b] + h * h * kk[a][b]
                })
                .collect()
        })
        .collect();
    let (mut q, mut v) = (vec![0.0; n], vec![0.0; n]);
    let steps = (t_end / h).round();
    assert!(
        (steps * h - t_end).abs() <= 1e-9 * t_end,
        "the step divides the run"
    );
    let mut out = Vec::new();
    let mut i = 0.0;
    while i < steps {
        i += 1.0;
        let f = force(i * h);
        let rhs: Vec<f64> = (0..n)
            .map(|a| m[a] * v[a] + h * (f[a] - (0..n).map(|b| kk[a][b] * q[b]).sum::<f64>()))
            .collect();
        v = solve_small(&lhs, &rhs);
        for a in 0..n {
            q[a] += h * v[a];
        }
        out.push(
            (0..g.len())
                .map(|j| {
                    let len: f64 = (0..n).map(|a| g[j][a] * q[a]).sum();
                    let rate: f64 = (0..n).map(|a| g[j][a] * v[a]).sum();
                    k[j] * (len + beta * rate)
                })
                .collect(),
        );
    }
    out
}

/// A small dense system A x = b by Gaussian elimination with partial
/// pivoting ([`belt_be`]'s step, three coordinates at most).
#[expect(
    clippy::many_single_char_names,
    reason = "the elimination's indices and rows, as written in any text"
)]
fn solve_small(a: &[Vec<f64>], b: &[f64]) -> Vec<f64> {
    let n = b.len();
    let mut w: Vec<Vec<f64>> = a
        .iter()
        .zip(b)
        .map(|(r, &x)| r.iter().copied().chain([x]).collect())
        .collect();
    for i in 0..n {
        let p = (i..n)
            .max_by(|&x, &y| w[x][i].abs().total_cmp(&w[y][i].abs()))
            .unwrap_or(i);
        w.swap(i, p);
        assert!(w[i][i].abs() > 0.0, "a singular step");
        for r in i + 1..n {
            let f = w[r][i] / w[i][i];
            let pivot = w[i].clone();
            for (x, p) in w[r][i..].iter_mut().zip(&pivot[i..]) {
                *x -= f * p;
            }
        }
    }
    let mut x = vec![0.0; n];
    for i in (0..n).rev() {
        let s: f64 = (i + 1..n).map(|c| w[i][c] * x[c]).sum();
        x[i] = (w[i][n] - s) / w[i][i];
    }
    x
}

/// A closed cable's segment `j`'s tension at every frame.
fn belt_tension(out: &Out, cable: &str, j: usize) -> Vec<f64> {
    out.run
        .a("tension")
        .col(out.run.idx("segments", &format!("{cable}:{j}")))
}

/// How far a closed cable's node `k` slid over the run: its material
/// coordinate `s` (tendon.npz), the largest |s - s(0)| over the frames.
fn belt_travel(out: &Out, cable: &str, k: usize) -> f64 {
    let s = out
        .run
        .a("s")
        .col(out.run.idx("inner_nodes", &format!("{cable}:{k}")));
    s.iter().map(|x| (x - s[0]).abs()).fold(0.0, f64::max)
}

/// Whether two belts' quantities computed from their geometry are the same
/// to 1e-12 of each (two belts of one make laid at two places of the scene,
/// or turned by the invariance tier's motions, differ in their last bits).
fn belt_same(a: &[f64], b: &[f64]) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(x, y)| (x - y).abs() <= 1e-12 * x.abs().max(y.abs()))
}

/// A belt pair's motor (one of [`BeltSlip`]'s or [`BeltTensioner`]'s two
/// runs): on `small`, its duty ramped from 0 at t = 0 to u at `ramp` and
/// held to the run's end, so its torque at rest `T_s` u; (`T_s`, u, w0,
/// ramp).
fn belt_motor(scene: &Json, small: &str) -> (f64, f64, f64, f64) {
    let d = drive_of(scene, small, "motor");
    let duty: Vec<(f64, f64)> = arr(path(d, &["duty"]))
        .iter()
        .map(|r| {
            let x = common::nums(r);
            (x[0], x[1])
        })
        .collect();
    let t_end = num(path(scene, &["scenario", "duration"]));
    assert!(
        duty.len() == 3
            && duty[0].0.abs() <= 0.0
            && duty[0].1.abs() <= 0.0
            && duty[1].0 > 0.0
            && (duty[2].1 - duty[1].1).abs() <= 0.0
            && duty[2].0 >= t_end
            && d.get("torque_limit").is_none(),
        "{small}: a duty ramped from 0 and held to the end, no torque limit"
    );
    (
        num(path(d, &["stall_torque"])),
        duty[1].1,
        num(path(d, &["noload_speed"])),
        duty[1].0,
    )
}

/// A pair's torque held at its side of the threshold `tau` (the pass
/// line's 0.98 and 1.02): `side` -1 under, +1 over.
fn belt_side(name: &str, torque: f64, tau: f64, side: f64) {
    let want = 1.0 + side * BELT_JUST;
    assert!(
        (torque / tau - want).abs() <= BELT_DUTY_FIGURES,
        "{name}: its motor's torque at rest is {} of the slip torque, not {want}",
        torque / tau
    );
}

// The proposal (the section's head): tendons.cables[] = {"name": "belt", "closed": true, ...,
// "nodes": [{"type": "wrap", "body": "Small", ...}, {"type": "wrap", "body": "Large", ...}]};
// refused naming .closed (RED) until rung AB.4 stepped a closed cord.
/// Q.0's row 38 (rung Q.6; rung AB.1 on AB.0-derive's section 6.1, the
/// owner's ruling 2 (a)), "a belt over two pulleys": `Small` (radius r1,
/// inertia `I1` about its axis), a hinge on a motor, drives `Large` (r2,
/// `I2`), a free hinge, through a closed belt laid at T0 (`EA`, damping
/// beta).  The motor runs at its `torque_limit` tau the whole run (its
/// line, `T_s` u - (`T_s` / w0) w, stays above the limit up to the end's
/// speed: asserted), so from rest its torque is a constant step.  With
/// both nodes held the belt's stretch x = r1 q1 - r2 q2 is all that loads
/// the spans (K x, [`Belt::stiffness`]), and the two hinges' equations give
/// exactly
///
///   x'' = -wn^2 (x + beta x') + r1 tau / `I1`,  wn^2 = K S,  S = r1^2 / `I1` + r2^2 / `I2`
///
/// (the pulleys' rigid turn at alpha = tau / (`I1` + `I2` (r1 / r2)^2)
/// takes the rest): a damped ringing about the stretch `x_qs` = `I2` alpha
/// r1 / (r2^2 K) that drives `Large` at alpha r1 / r2, its decay sigma =
/// beta wn^2 / 2 and `omega_d` = sqrt(wn^2 - sigma^2).  So:
///
/// - **the belt's speed ratio, r1 / r2**: `Large`'s turn over `Small`'s in
///   the last frame, which differs from r1 / r2 by the frame's change of x
///   over r1 times `Small`'s turn: the ringing's remnant, at most `x_qs`
///   (wn^2 / `omega_d`) e^(-sigma (T - dt)) dt (backward Euler damps each
///   mode of a linear system faster than e^(-sigma t) where `omega_d` >
///   sigma), and the solve's, 2 `newton_tol` / (r1 K) (`Small`'s torque row
///   over the belt's stiffness).  Step-free (the owner's ruling 2 (a)): no
///   creep while the nodes hold (the lumped model, AB.0-derive's section
///   9), so every step gives r1 / r2 within that;
/// - **the ringing's decay rate sigma and its period 2 pi / `omega_d`**,
///   read from x at every frame by [`prony`] (its frame differences drop
///   `x_qs`), held as the damped hang's ([`ringing`]: backward Euler maps
///   each mode of a linear system to (1 - h lambda)^-1 a step, so the
///   hang's first-order expectations and D h / C hold mode by mode).
///
/// The derive asserts the belt never slips nor goes slack: the spans'
/// difference at most K `x_qs` (1 + e^(-sigma pi / `omega_d`)), the step
/// response's first overshoot, under what either pulley holds
/// ([`Belt::slip_difference`]) and under 2 T0.  Convergence.  Red until the
/// belt runs (`RED`).
struct BeltRatio;

/// [`BeltRatio`]'s derivation: (the belt, sigma, `omega_d`, the ratio's
/// tolerance, relative).
struct RatioSetting {
    belt: Belt,
    sigma: f64,
    wd: f64,
    tol: f64,
}

impl BeltRatio {
    /// The quantity the step does not move.
    const RATIO: &str = "belt's speed ratio";

    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn setting(scene: &Json) -> RatioSetting {
        let b = Belt::of(scene, "belt", "Small", "Large");
        assert_eq!(st(body(scene, "Large"), "kind"), "hinge", "Large free");
        assert!(
            arr(path(scene, &["drives"]))
                .iter()
                .all(|d| st(d, "body") == "Small"),
            "one drive, Small's"
        );
        let d = drive_of(scene, "Small", "motor");
        let duty: Vec<f64> = arr(path(d, &["duty"]))
            .iter()
            .map(|r| common::nums(r)[1])
            .collect();
        assert!(
            duty.iter().all(|u| (u - duty[0]).abs() <= 0.0) && duty[0] > 0.0,
            "a constant duty, forward"
        );
        let (stall, w0) = (
            num(path(d, &["stall_torque"])),
            num(path(d, &["noload_speed"])),
        );
        let tau = num(path(d, &["torque_limit"]));
        let (i1, i2) = (hinge_inertia(scene, "Small"), hinge_inertia(scene, "Large"));
        let (r1, r2) = (b.r1, b.r2);
        let k = b.stiffness();
        let s = r1 * r1 / i1 + r2 * r2 / i2;
        let wn = (k * s).sqrt();
        let sigma = b.beta * wn * wn / 2.0;
        assert!(sigma < wn, "the belt rings");
        let wd = (wn * wn - sigma * sigma).sqrt();
        let alpha = tau / (i1 + i2 * (r1 / r2).powi(2));
        let x_qs = i2 * alpha * r1 / (r2 * r2 * k);
        let t = num(path(scene, &["scenario", "duration"]));
        let dt = 1.0 / num(path(scene, &["scenario", "output_rate"]));
        // the line above the limit to the end: Small's rate at most the rigid turn's alpha T and
        // the ringing's part of x' (at most x_qs wn^2 / wd) on Small, r1 / (I1 S) of it
        let w_end = alpha * t + r1 / (i1 * s) * x_qs * wn * wn / wd;
        assert!(
            stall * duty[0] - stall / w0 * w_end > tau,
            "the motor at its torque limit the whole run"
        );
        let peak = k * x_qs * (1.0 + (-sigma * PI / wd).exp());
        let (hold_s, hold_l) = b.slip_difference();
        assert!(
            peak < hold_s.min(hold_l) && peak < 2.0 * b.t0,
            "the belt neither slips nor goes slack: {peak} N against {hold_s}, {hold_l}, 2 T0"
        );
        let turn = r1 * alpha * (t - dt) * dt;
        let remnant = x_qs * wn * wn / wd * (-sigma * (t - dt)).exp() * dt / turn;
        let solve = 2.0 * newton_tol_of(scene) / (r1 * k) / turn;
        println!(
            "belt_ratio: K = {k:.3} N/m, S = {s:.4}, wn = {wn:.4} rad/s, sigma = {sigma:.4} 1/s, \
             omega_d = {wd:.4} rad/s (period {:.6} ms), alpha = {alpha:.4} rad/s^2, x_qs = \
             {x_qs:.4e} m, peak difference {peak:.4} N; the ratio's remnant {remnant:.3e}, the \
             solve's {solve:.3e}",
            2e3 * PI / wd
        );
        RatioSetting {
            belt: b,
            sigma,
            wd,
            tol: remnant + solve,
        }
    }
}

impl Case for BeltRatio {
    fn name(&self) -> &'static str {
        "belt_ratio"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Convergence]
    }
    fn step_free_quantity(&self, quantity: &str) -> bool {
        quantity.starts_with(Self::RATIO)
    }
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let set = Self::setting(scene);
        let b = &set.belt;
        let ratio = b.r1 / b.r2;
        let mut rows = vec![Expected {
            quantity: label(format!(
                "{}, Large's turn over Small's in the last frame, r1 / r2, r1 = {} m, r2 = {} m",
                Self::RATIO,
                b.r1,
                b.r2
            )),
            value: ratio,
            tol: ratio * set.tol,
        }];
        let names = [
            "the belt's ringing, x = r1 q_Small - r2 q_Large: decay rate sigma = beta wn^2 / 2, \
             wn^2 = K (r1^2 / I1 + r2^2 / I2) (1/s)",
            "the belt's ringing: period 2 pi / sqrt(wn^2 - sigma^2) (s)",
        ];
        rows.extend(
            ringing(set.sigma, set.wd, h)
                .into_iter()
                .zip(names)
                .map(|(e, quantity)| Expected { quantity, ..e }),
        );
        rows
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let b = Belt::of(&out.run.scene, "belt", "Small", "Large");
        let (small, large) = (out.run.dof("q", "Small"), out.run.dof("q", "Large"));
        let last = small.len() - 1;
        let x: Vec<f64> = small
            .iter()
            .zip(&large)
            .map(|(s, l)| b.r1 * s - b.r2 * l)
            .collect();
        let (sigma, period) = prony(&x, 1.0 / out.run.rate());
        vec![
            (large[last] - large[last - 1]) / (small[last] - small[last - 1]),
            sigma,
            period,
        ]
    }
}

/// One of [`BeltSlip`]'s two belts: the belt, and its motor (`T_s`, u, w0,
/// ramp).
struct SlipRun {
    belt: Belt,
    motor: (f64, f64, f64, f64),
}

impl SlipRun {
    fn of(scene: &Json, cable: &str, small: &str, large: &str) -> SlipRun {
        let belt = Belt::of(scene, cable, small, large);
        let held = angle_rows(scene, large).unwrap_or_else(|| panic!("{large}: an angle table"));
        assert!(
            held.iter().all(|r| r.1.abs() <= 0.0),
            "{large} held at 0 through the run"
        );
        let motor = belt_motor(scene, small);
        assert!(motor.1 > 0.0, "{small}: its motor forward");
        SlipRun { belt, motor }
    }
}

// The proposal (the section's head): two closed belts, `hold` and `slip`, each over its pair's
// wraps, the large pulley held; refused naming .closed (RED) until rung AB.4.
/// Q.0's row 39 (rung Q.6; rung AB.1 on AB.0-derive's section 6.2, a
/// threshold run under and over), "the torque at which a belt slips": two
/// belts of one make (`hold` over `SmallHold` and `LargeHold`, `slip` over
/// `SmallSlip` and `LargeSlip`), each the pulleys r1 and r2 with centres C
/// apart, the large one held (a driven hinge whose angle table holds it at
/// 0), the belt laid at T0, mu on each pulley.  A motor on each small
/// pulley ramps its duty from 0 to u and holds it, so at rest it gives
/// `T_s` u.  The belt slips first on the pulley with the smaller mu th, the
/// small one's, th1 = pi - 2 asin((r2 - r1) / C) (asserted: the large one
/// holds a larger difference), at the slip torque
///
///   tau* = 2 T0 r1 (e^(mu th1) - 1) / (e^(mu th1) + 1) = `T_slack` (e^(mu th1) - 1) r1
///
/// (T1 / T2 = e^(mu th1) with T1 + T2 = 2 T0, [`Belt::slip_difference`];
/// AB.0: 0.0784834 N m).  `hold`'s motor gives 1 - [`BELT_JUST`] of it and
/// `slip`'s 1 + [`BELT_JUST`] (asserted).  So:
///
/// - **`hold`: the spans' difference at rest, `T_s` u / r1**, an
///   equilibrium (the tension's change on the two spans, `hold:0` and
///   `hold:1`, at the end): `newton_tol` on `SmallHold`'s torque row over
///   r1, and what the ramp leaves at the end (below);
/// - **`hold`: its node on `SmallHold` does not slide**, its `s` within
///   [`ONSET`] of the lay's all run;
/// - **`slip`: its node on `SmallSlip` slides** past [`ONSET`];
/// - **`slip`: the spans' tension ratio at the end, e^(mu th1)**: a node
///   that slides sits at the capstan's bound, whatever its speed (the
///   via's law), within the solve's (1 + e) `newton_tol` / (r1 `T_slack`)
///   and the node's drag at the fastest slide the motor allows, `node_drag`
///   w0 r1 / `T_slack` (`T_slack` = 2 T0 / (e + 1), less the drift below).
///
/// The derive runs `hold`'s linear model under backward Euler at the
/// scene's step ([`belt_be`]: `SmallHold`'s angle, `LargeHold` fixed, the
/// motor's own damping `T_s` / w0) and asserts: the spans' ratio never
/// above the static one at the end by a quarter of what is left to e^(mu
/// th1), so the ramp's dynamics take nothing from the pair's margin; and
/// the difference at the end within a tenth of `newton_tol` / r1 of `T_s` u
/// / r1 (settled).  For `slip` it asserts the slide goes on to the end:
/// sliding, `SmallSlip` turns slower than w0 (1 - (1 - eps) / (1 +
/// [`BELT_JUST`])), so its node slides at most D = that times r1 T, which
/// moves the two segments' rest lengths by +-D and the slip torque by at
/// most eps = (e - 1) D / ((e + 1) L0 - (e - 1) D) (from the closed path's
/// (L0 + D) T1 + (L0 - D) T2 = 2 L0 T0); D and eps by fixed point, eps
/// under [`BELT_JUST`],
/// so the motor at rest always passes the slip torque.  Static, a
/// threshold.  Red until the belt runs (`RED`).
struct BeltSlip;

/// [`BeltSlip`]'s derivation.
struct SlipSetting {
    hold: SlipRun,
    slip: SlipRun,
    /// The slip torque tau* (N m).
    tau: f64,
    /// e^(mu th1).
    e: f64,
    /// What the ramp leaves of `hold`'s difference at the end (N), from its
    /// linear model under backward Euler.
    left: f64,
    /// The slip's drift of the slip torque, relative ([`BeltSlip`]'s eps).
    eps: f64,
}

impl BeltSlip {
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn setting(scene: &Json, h: f64) -> SlipSetting {
        let hold = SlipRun::of(scene, "hold", "SmallHold", "LargeHold");
        let slip = SlipRun::of(scene, "slip", "SmallSlip", "LargeSlip");
        let (a, b) = (&hold.belt, &slip.belt);
        assert!(
            (a.r1, a.r2, a.mu, a.t0, a.ea, a.beta) == (b.r1, b.r2, b.mu, b.t0, b.ea, b.beta)
                && belt_same(&[a.c, a.l0], &[b.c, b.l0]),
            "two belts of one make"
        );
        assert!(
            belt_same(
                &[
                    hinge_inertia(scene, "SmallHold"),
                    hold.motor.0,
                    hold.motor.2
                ],
                &[
                    hinge_inertia(scene, "SmallSlip"),
                    slip.motor.0,
                    slip.motor.2
                ],
            ),
            "two pulleys and motors of one make"
        );
        let (hold_s, hold_l) = a.slip_difference();
        // one belt: both pulleys carry the one difference T1 - T2, so the one that holds less slips
        assert!(hold_s < hold_l, "the belt slips on the small pulley first");
        let tau = a.r1 * hold_s;
        let e = (a.mu.0 * a.wrap.0).exp();
        belt_side("hold", hold.motor.0 * hold.motor.1, tau, -1.0);
        belt_side("slip", slip.motor.0 * slip.motor.1, tau, 1.0);
        let t_end = num(path(scene, &["scenario", "duration"]));
        // hold's linear model under the method: SmallHold's angle; its out segment (hold:0, to
        // LargeHold) shortens by r1 a radian, its in segment (hold:1) lengthens
        let (stall, u, w0, ramp) = hold.motor;
        let k = a.ea / a.l0;
        let steps = belt_be(
            &[hinge_inertia(scene, "SmallHold")],
            &[vec![-a.r1], vec![a.r1]],
            &[k, k],
            a.beta,
            &[stall / w0],
            |t| vec![stall * u * (t / ramp).min(1.0)],
            h,
            t_end,
        );
        let ratio = |d: &[f64]| (a.t0 + d[0]).max(a.t0 + d[1]) / (a.t0 + d[0]).min(a.t0 + d[1]);
        let worst = steps.iter().map(|d| ratio(d)).fold(0.0, f64::max);
        let end = &steps[steps.len() - 1];
        let static_ratio = ratio(end);
        assert!(
            worst <= static_ratio + (e - static_ratio) / 4.0,
            "hold: the ramp's dynamics within a quarter of the margin: {worst} against {static_ratio} \
             and e^(mu th1) = {e}"
        );
        let left = ((end[1] - end[0]).abs() - stall * u / a.r1).abs();
        let tol = newton_tol_of(scene);
        assert!(
            left <= tol / a.r1 / 10.0,
            "hold: settled, {left} N left of the difference"
        );
        // slip's drift: D and eps by fixed point
        let (_, us, ws, _) = slip.motor;
        let mut eps = 0.0;
        for _ in 0..200 {
            let speed = ws * (1.0 - (1.0 - eps) / (1.0 + BELT_JUST));
            let d = speed * b.r1 * t_end;
            eps = (e - 1.0) * d / ((e + 1.0) * b.l0 - (e - 1.0) * d);
        }
        assert!(
            eps < BELT_JUST && us > 0.0,
            "slip: the slide goes on to the end (the slip torque's drift {eps})"
        );
        println!(
            "belt_slip: tau* = {tau:.9} N m, e^(mu th1) = {e:.9}, th1 = {:.9} rad, L0 = {:.9} m; \
             hold: worst ratio {worst:.9} (static {static_ratio:.9}), left {left:.3e} N; slip: \
             drift {eps:.4e}",
            a.wrap.0, a.l0
        );
        SlipSetting {
            hold,
            slip,
            tau,
            e,
            left,
            eps,
        }
    }
}

impl Case for BeltSlip {
    fn name(&self) -> &'static str {
        "belt_slip"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Static]
    }
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let set = Self::setting(scene, h);
        let b = &set.hold.belt;
        let tol = newton_tol_of(scene);
        let (stall, u, ..) = set.hold.motor;
        let w0 = set.slip.motor.2;
        let t_slack = 2.0 * b.t0 / (set.e + 1.0) * (1.0 - set.eps);
        vec![
            Expected {
                quantity: label(format!(
                    "hold: the spans' difference at rest, T_s u / r1, T_s u = {:.6} of the slip \
                     torque tau* = 2 T0 r1 (e^(mu th) - 1) / (e^(mu th) + 1) = {:.9} N m, th = pi \
                     - 2 asin((r2 - r1) / C) = {:.6} rad, T0 = {} N, r1 = {} m, r2 = {} m, C = {} \
                     m, mu = {} (N; tension)",
                    stall * u / set.tau,
                    set.tau,
                    b.wrap.0,
                    b.t0,
                    b.r1,
                    b.r2,
                    b.c,
                    b.mu.0
                )),
                value: stall * u / b.r1,
                tol: tol / b.r1 + set.left,
            },
            Expected {
                quantity: "hold: its node on SmallHold does not slide, |s - s(0)| at most (m; s)",
                value: 0.0,
                tol: ONSET,
            },
            Expected {
                quantity: label(format!(
                    "slip: its node on SmallSlip slides past {ONSET} m, 1 when it does (T_s u = \
                     {:.6} of tau*; s)",
                    set.slip.motor.0 * set.slip.motor.1 / set.tau
                )),
                value: 1.0,
                tol: 0.5,
            },
            Expected {
                quantity: "slip: the spans' tension ratio at the end, the capstan's bound \
                           e^(mu th) (tension)",
                value: set.e,
                tol: (1.0 + set.e) * tol / (b.r1 * t_slack)
                    + limit("node_drag") * w0 * b.r1 / t_slack,
            },
        ]
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let last = |v: Vec<f64>| v[v.len() - 1];
        let (h0, h1) = (
            last(belt_tension(out, "hold", 0)),
            last(belt_tension(out, "hold", 1)),
        );
        let (s0, s1) = (
            last(belt_tension(out, "slip", 0)),
            last(belt_tension(out, "slip", 1)),
        );
        vec![
            (h0 - h1).abs(),
            belt_travel(out, "hold", 0),
            f64::from(u8::from(belt_travel(out, "slip", 0) > ONSET)),
            s0.max(s1) / s0.min(s1),
        ]
    }
}

/// One of [`BeltTensioner`]'s two belts: a closed cable over `small`,
/// `large` (held) and an idler (a free hinge carried by a slide, the
/// carriage, loaded by a constant force away from the pulleys), checked as
/// AB.0-derive's section 6.3 lays it.
struct TensionerRun {
    r1: f64,
    /// The idler's radius (C + r1 + r2) / 2.
    ri: f64,
    /// Each wrap's angle: Small's pi / 2 - asin((r2 - r1) / C), Large's pi
    /// / 2 + the same, the idler's pi.
    wrap: [f64; 3],
    /// The belt on each pulley's material: Small, Large, the idler.
    mu: [f64; 3],
    t0: f64,
    beta: f64,
    /// Each segment's `EA` / L0: Small to Large (the span and half of each
    /// wrap), Large to the idler and the idler to Small (a span along the
    /// slide, D, and half of each wrap), laid at T0.
    k: [f64; 3],
    /// The carriage's pull: the load along the slide plus the carriage's
    /// and the idler's weight along it (N).
    pull: f64,
    /// (Small's inertia, the idler's, the carriage's and idler's mass).
    m: [f64; 3],
    motor: (f64, f64, f64, f64),
}

impl TensionerRun {
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in AB.0-derive's section 6.3"
    )]
    fn of(scene: &Json, cable: &str, [small, large, carriage, idler]: [&str; 4]) -> TensionerRun {
        let (cab, nodes, axis, p) = closed_wraps(scene, cable, &[small, large, idler]);
        let r: Vec<f64> = nodes.iter().map(|n| num(path(n, &["radius"]))).collect();
        let (r1, r2, ri) = (r[0], r[1], r[2]);
        let d = sub(p[1], p[0]);
        let c = norm(d);
        let e = unit(d);
        assert!(r1 < r2 && r2 - r1 < c, "{cable}: the small pulley first");
        assert!(
            (ri - (c + r1 + r2) / 2.0).abs() <= 1e-12
                && (dot(sub(p[2], p[0]), e) - (c + r2 - r1) / 2.0).abs() <= 1e-12,
            "{cable}: the idler's sides under Small's and Large's, its spans along its slide"
        );
        // the loop turns about the wraps' axis (Small, Large, the idler), so each wrap is inside it
        assert!(
            dot(cross(d, sub(p[2], p[1])), axis) > 0.0,
            "{cable}: the loop turns about the wraps' axis"
        );
        assert_eq!(st(body(scene, carriage), "kind"), "slide");
        assert_eq!(st(body(scene, idler), "kind"), "hinge");
        assert_eq!(
            st(body(scene, idler), "parent"),
            carriage,
            "the idler on the carriage"
        );
        assert!(
            arr(path(scene, &["drives"]))
                .iter()
                .all(|x| st(x, "body") != idler && st(x, "body") != carriage),
            "{cable}: the idler and its carriage free"
        );
        let a = axis_of(scene, carriage);
        let depth = dot(sub(p[2], p[0]), a);
        assert!(
            dot(a, e).abs() <= 1e-12 && dot(a, axis).abs() <= 1e-12 && depth > 0.0,
            "{cable}: the slide across the pulleys' line, in their plane, away from them"
        );
        let held = angle_rows(scene, large).unwrap_or_else(|| panic!("{large}: an angle table"));
        assert!(held.iter().all(|x| x.1.abs() <= 0.0), "{large} held at 0");
        let load = arr(path(scene, &["scenario", "loads"]))
            .iter()
            .find(|l| st(l, "body") == carriage)
            .unwrap_or_else(|| panic!("{carriage}: a load"));
        let rows: Vec<Vec<f64>> = arr(path(load, &["force"]))
            .iter()
            .map(common::nums)
            .collect();
        assert!(
            rows.windows(2).all(|w| w[0][1..] == w[1][1..]) && load.get("point").is_none(),
            "{carriage}: a constant force at its centre"
        );
        let (mc, mi) = (mass(scene, carriage), mass(scene, idler));
        let pull =
            dot([rows[0][1], rows[0][2], rows[0][3]], a) + (mc + mi) * dot(gravity(scene), a);
        let half = ((r2 - r1) / c).asin();
        let wrap = [PI / 2.0 - half, PI / 2.0 + half, PI];
        let material = st(cab, "material");
        let mu_of = |name: &str| mu(scene, material, st(body(scene, name), "material"));
        let (t0, ea) = (num(path(cab, &["pretension"])), num(path(cab, &["EA"])));
        let lay = 1.0 + t0 / ea;
        let span = (c * c - (r2 - r1) * (r2 - r1)).sqrt();
        let ell = [
            span + r1 * wrap[0] / 2.0 + r2 * wrap[1] / 2.0,
            depth + r2 * wrap[1] / 2.0 + ri * wrap[2] / 2.0,
            depth + ri * wrap[2] / 2.0 + r1 * wrap[0] / 2.0,
        ];
        let motor = belt_motor(scene, small);
        // the motor turns Small against the belt's sense (its axis is the wraps', asserted by
        // closed_wraps), so it pulls the span it leaves towards, Small to Large, tight
        assert!(motor.1 < 0.0, "{small}: its motor against the belt's sense");
        TensionerRun {
            r1,
            ri,
            wrap,
            mu: [mu_of(small), mu_of(large), mu_of(idler)],
            t0,
            beta: cab.get("damping").map_or(0.0, num),
            k: ell.map(|l| ea / (l / lay)),
            pull,
            m: [
                hinge_inertia(scene, small),
                hinge_inertia(scene, idler),
                mc + mi,
            ],
            motor,
        }
    }

    /// e^(mu th) at each wrap.
    fn grip(&self) -> [f64; 3] {
        [0, 1, 2].map(|i| (self.mu[i] * self.wrap[i]).exp())
    }
}

// The proposal (the section's head): two closed belts, `hold` and `slip`, each over its small
// pulley, its large one (held) and an idler on a loaded carriage; refused naming .closed (RED)
// until rung AB.4.
/// AB.0-derive's section 6.3 (rung AB.1, the batch's third case), "a
/// tensioner holds the slack side": two belts of one make (`hold` and
/// `slip`), each over a small pulley (r1, a hinge on a motor), a large one
/// (r2, held by its angle table) C away, and an idler of radius (C + r1 +
/// r2) / 2, a free hinge carried by a slide (the carriage) across the
/// pulleys' line, its centre (C + r2 - r1) / 2 along it: the idler's sides
/// lie under the small pulley's far side and the large one's, so its two
/// spans run along the slide at any travel.  A constant load pulls the
/// carriage away from the pulleys; with its and the idler's weight along
/// the slide, F.  The motor turns the small pulley against the belt's
/// sense, so the span to the large pulley is tight and the idler's two are
/// slack: the carriage's balance gives
///
///   `T_slack` = F / 2,  exactly, at any travel and whatever the belt's stretch,
///
/// and the small pulley (the smaller mu th: th1 = pi / 2 - asin((r2 - r1)
/// / C) against the large one's pi / 2 + the same, asserted) slips at
///
///   tau* = `T_slack` (e^(mu th1) - 1) r1   (AB.0: 0.0513847 N m),
///
/// the goal's form as it stands, independent of `EA` (on fixed centres the
/// slack side falls as the tight side rises: [`BeltSlip`]).  `hold`'s motor
/// gives 1 - [`BELT_JUST`] of it at rest and `slip`'s 1 + [`BELT_JUST`]
/// (asserted).  So:
///
/// - **`hold`: the slack side's tension at rest, F / 2** (`hold:2`, the
///   idler to the small pulley): two rows fix it, the carriage's
///   (`hold:1` plus `hold:2` = F) and the idler's hinge (ri (`hold:1` -
///   `hold:2`) = 0),
///   so `hold:2` = (F - `res_c` - `res_i` / ri) / 2, each residual under
///   `newton_tol`: `newton_tol` / 2 + `newton_tol` / (2 ri), and what the
///   ramp leaves (AB.1, attempt 2: the carriage's row alone understated it
///   by the idler's share);
/// - **`hold`: the tight side less the slack, `T_s` u / r1** (`hold:0`
///   less `hold:2`): `newton_tol` / r1 besides;
/// - **`hold`: its node on `SmallHold` does not slide** ([`ONSET`]);
/// - **`slip`: its node on `SmallSlip` slides** past [`ONSET`];
/// - **`slip`: the tight side over the slack at the end, e^(mu th1)**, the
///   capstan's bound (as [`BeltSlip`]'s, with F / 2 for `T_slack`).
///
/// The derive runs `hold`'s linear model under backward Euler at the
/// scene's step ([`belt_be`]: the small pulley's angle, the idler's and the
/// carriage's travel; the segments' rows: the small pulley's turn
/// shortens `hold:0` and lengthens `hold:2` by r1 a radian, the idler's
/// shortens `hold:2` and lengthens `hold:1` by its radius, the carriage's
/// travel lengthens `hold:1` and `hold:2` a metre each) and asserts, as
/// [`BeltSlip`]'s: the ratio at each pulley never above its static one by a
/// quarter of what is left to its bound, every span taut, and the end
/// settled within a tenth of the tolerances.  Static, a threshold.  Red
/// until the belt runs (`RED`).
struct BeltTensioner;

/// [`BeltTensioner`]'s derivation.
struct TensionerSetting {
    hold: TensionerRun,
    slip: TensionerRun,
    tau: f64,
    /// What the ramp leaves of `hold`'s slack tension and of its
    /// difference at the end (N).
    left: (f64, f64),
}

impl BeltTensioner {
    fn setting(scene: &Json, h: f64) -> TensionerSetting {
        let hold = TensionerRun::of(
            scene,
            "hold",
            ["SmallHold", "LargeHold", "CarriageHold", "IdlerHold"],
        );
        let slip = TensionerRun::of(
            scene,
            "slip",
            ["SmallSlip", "LargeSlip", "CarriageSlip", "IdlerSlip"],
        );
        let same = |x: &TensionerRun, y: &TensionerRun| {
            (x.r1, x.mu, x.t0, x.beta, x.m) == (y.r1, y.mu, y.t0, y.beta, y.m)
                && (x.motor.0, x.motor.2) == (y.motor.0, y.motor.2)
                && belt_same(
                    &[&[x.ri, x.pull][..], &x.wrap, &x.k].concat(),
                    &[&[y.ri, y.pull][..], &y.wrap, &y.k].concat(),
                )
        };
        assert!(same(&hold, &slip), "two belts of one make");
        let g = hold.grip();
        assert!(
            hold.mu[0] * hold.wrap[0] < hold.mu[1] * hold.wrap[1],
            "the belt slips on the small pulley first"
        );
        let t_slack = hold.pull / 2.0;
        let tau = t_slack * (g[0] - 1.0) * hold.r1;
        belt_side("hold", -hold.motor.0 * hold.motor.1, tau, -1.0);
        belt_side("slip", -slip.motor.0 * slip.motor.1, tau, 1.0);
        let t_end = num(path(scene, &["scenario", "duration"]));
        let (stall, u, w0, ramp) = hold.motor;
        let (r1, ri) = (hold.r1, hold.ri);
        let steps = belt_be(
            &hold.m,
            &[vec![-r1, 0.0, 0.0], vec![0.0, ri, 1.0], vec![r1, -ri, 1.0]],
            &hold.k,
            hold.beta,
            &[stall / w0, 0.0, 0.0],
            |t| {
                vec![
                    stall * u * (t / ramp).min(1.0),
                    0.0,
                    hold.pull - 2.0 * hold.t0,
                ]
            },
            h,
            t_end,
        );
        let tension = |d: &[f64]| [0, 1, 2].map(|j| hold.t0 + d[j]);
        // each pulley's ratio, its two segments' (Small: hold:0 over hold:2; Large: hold:0 over
        // hold:1; the idler: hold:1 and hold:2 either way)
        let ratios = |d: &[f64]| {
            let t = tension(d);
            [t[0] / t[2], t[0] / t[1], t[1].max(t[2]) / t[1].min(t[2])]
        };
        let end = &steps[steps.len() - 1];
        let at_end = ratios(end);
        for d in &steps {
            assert!(tension(d).iter().all(|&t| t > 0.0), "hold: every span taut");
            for (i, (r, s)) in ratios(d).iter().zip(at_end).enumerate() {
                assert!(
                    *r <= s.max(1.0) + (g[i] - s.max(1.0)) / 4.0,
                    "hold: wrap {i}: the ramp's dynamics within a quarter of the margin: {r} \
                     against {s} and e^(mu th) = {}",
                    g[i]
                );
            }
        }
        let t = tension(end);
        let left = (
            (t[2] - t_slack).abs(),
            ((t[0] - t[2]) - stall * u.abs() / r1).abs(),
        );
        let tol = newton_tol_of(scene);
        assert!(
            left.0 <= tol / 10.0 && left.1 <= tol / r1 / 10.0,
            "hold: settled, {left:?} N left"
        );
        println!(
            "belt_tensioner: T_slack = {t_slack:.9} N, tau* = {tau:.9} N m, e^(mu th) = {g:?}, th \
             = {:?}, EA / L0 = {:?}; hold: ratios at the end {at_end:?}, left {left:?} N",
            hold.wrap, hold.k
        );
        TensionerSetting {
            hold,
            slip,
            tau,
            left,
        }
    }
}

impl Case for BeltTensioner {
    fn name(&self) -> &'static str {
        "belt_tensioner"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Static]
    }
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let set = Self::setting(scene, h);
        let b = &set.hold;
        let tol = newton_tol_of(scene);
        let t_slack = b.pull / 2.0;
        let e = b.grip()[0];
        let (stall, u, ..) = b.motor;
        vec![
            Expected {
                quantity: label(format!(
                    "hold: the slack side's tension at rest (the idler to Small), F / 2, F = {:.6} \
                     N the load and the carriage's and idler's weight along the slide (N; \
                     tension)",
                    b.pull
                )),
                value: t_slack,
                // the carriage's row and the idler's hinge, each under newton_tol
                tol: tol / 2.0 + tol / (2.0 * b.ri) + set.left.0,
            },
            Expected {
                quantity: label(format!(
                    "hold: the tight side less the slack at rest, T_s |u| / r1, T_s |u| = {:.6} \
                     of the slip torque tau* = T_slack (e^(mu th) - 1) r1 = {:.9} N m, th = pi / \
                     2 - asin((r2 - r1) / C) = {:.6} rad, r1 = {} m, mu = {} (N; tension)",
                    stall * u.abs() / set.tau,
                    set.tau,
                    b.wrap[0],
                    b.r1,
                    b.mu[0]
                )),
                value: stall * u.abs() / b.r1,
                tol: tol + tol / b.r1 + set.left.1,
            },
            Expected {
                quantity: "hold: its node on SmallHold does not slide, |s - s(0)| at most (m; s)",
                value: 0.0,
                tol: ONSET,
            },
            Expected {
                quantity: label(format!(
                    "slip: its node on SmallSlip slides past {ONSET} m, 1 when it does (T_s |u| = \
                     {:.6} of tau*; s)",
                    -set.slip.motor.0 * set.slip.motor.1 / set.tau
                )),
                value: 1.0,
                tol: 0.5,
            },
            Expected {
                quantity: "slip: the tight side over the slack at the end (Small to Large over \
                           the idler to Small), the capstan's bound e^(mu th) (tension)",
                value: e,
                tol: (1.0 + e) * tol / (b.r1 * t_slack)
                    + limit("node_drag") * set.slip.motor.2 * b.r1 / t_slack,
            },
        ]
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let last = |c: &str, j: usize| {
            let v = belt_tension(out, c, j);
            v[v.len() - 1]
        };
        vec![
            last("hold", 2),
            last("hold", 0) - last("hold", 2),
            belt_travel(out, "hold", 0),
            f64::from(u8::from(belt_travel(out, "slip", 0) > ONSET)),
            last("slip", 0) / last("slip", 2),
        ]
    }
}

// -- joint reactions (rung Q.7, 1.11.0: red, the chain running and its read waiting for the output,
// the pin's friction refused) ------------------------------------------------------------------------

// The proposal (goal-v1.11.0's item 4; Q.0's appendix A.11, under the owner's ruling Q1 (a) of
// 2026-11-30), which the batch that turns the case green may rename, the case moving with it:
//
//   trajectory.npz "reaction_force": F x joints x 3 (N)
//
// - at each frame, the force each joint's parent exerts on its body through the joint (the world's
//   for a joint on the world), in the world frame, the joints in tendon.npz's `dofs` order (one a
//   body with a joint), Drake's `get_reaction_forces_output_port` (the parent's spatial force on
//   the child at the joint) less the moment; the moment about the joint's centre may follow it as
//   `reaction_torque`, and no case below reads it;
// - a scene field it needs none: the chain is written in today's fields and runs (exit 0), and
//   `reaction` (the particle solver's, per cord point, zero here) is not a joint's;
// - friction from the reaction (Q.0's appendix A.10): a joint's `tendons.joints[]` entry may give
//   `pin` = {"radius": r_p, "mu": mu_p}, a hinge's pin of radius r_p whose friction resists its
//   turn with a torque up to mu_p r_p |R|, R the joint's reaction (`reaction_force`), as a slide's
//   `mu` resists with mu times its normal force today; a hinge's `radius` with `mu` (a thrust
//   bearing's, on the axial load) is today's and stays.
//
// So the chain's `RED` row names the array, and `red_check` holds that the run exits 0 and the
// case's `read` fails naming it ("trajectory.npz has no reaction_force", [`Out::array`]); the pin's
// is refused today by name (`tendons.joints[0](Arm).pin: expected one of tendon joint's fields:
// ...`, exit 65), which its row expects.

// Rung AA.1 (1.17.0): goal-v1.17.0's item 5 renames the proposal, and the three cases below read
// it so: tendon.npz's `reaction_force` (N) and `reaction_moment` (N m, about the joint's point: a
// hinge's pivot, a slide's or a fixed body's frame origin, AA.0-derive's section 3.2), F x bodies
// x 3, the bodies named by the meta's list [`REACTION_NAMES`], every body that moves or is held
// (a fixed body on the world too: what the ground carries there), the force the parent (or the
// world) exerts on the body through its joint, in the world frame.  `chain_reactions` reads it
// since AA.1 ([`reaction`]); its derivation is AA.0's section 6.1 as Q.7 wrote it.

/// The meta's list naming the bodies of tendon.npz's `reaction_force` and
/// `reaction_moment` (rung AA.1; the batch's item 5 says the arrays are
/// "named by the meta" and leaves the key to the rung that writes them,
/// which may rename it, the cases moving with it).
const REACTION_NAMES: &str = "reactions";

/// A body's joint reaction at frame `i` (rung AA.1): tendon.npz's `array`
/// (`reaction_force` or `reaction_moment`), three columns a body (x, y,
/// z) in the order of the meta's [`REACTION_NAMES`].  The array is looked
/// for first, so a run that does not write it fails naming it ("tendon.npz
/// has no `reaction_force`"), which [`red_check`] holds of a `RED` row whose
/// third column is the array, as [`pin_force`] does `pin_force`'s.
fn reaction(out: &Out, array: &str, body: &str, i: usize) -> [f64; 3] {
    let Some(a) = out.run.arrays.get(array) else {
        panic!("tendon.npz has no {array}")
    };
    let k = out.run.idx(REACTION_NAMES, body);
    [a.at(i, 3 * k), a.at(i, 3 * k + 1), a.at(i, 3 * k + 2)]
}

/// The two-link chain as its scene lays it (Q.0's row 35): two hinges on
/// parallel axes across gravity, `Link1` on the world and `Link2` on
/// `Link1` at the elbow, each held by a vertical cord from a fixed body
/// above (`elbow` on `Link1`, `tip` on `Link2`).
struct Chain {
    m1: f64,
    m2: f64,
    /// |g|.
    g: f64,
    /// The arms about each hinge, measured across the axis and gravity
    /// ((p - o) . (n x z), z up, the arms of one sign): `Link1`'s com, the elbow's centre and the
    /// elbow cord's point about the shoulder; `Link2`'s com and the tip
    /// cord's point about the elbow.
    c1: f64,
    l1: f64,
    e1: f64,
    c2: f64,
    t2: f64,
    /// The cords' stretch under their statics' tension, T L / EA (m), and
    /// their lengths.
    stretch: (f64, f64),
    lengths: (f64, f64),
}

impl Chain {
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn of(scene: &Json) -> Chain {
        let (b1, b2) = (body(scene, "Link1"), body(scene, "Link2"));
        assert!(
            st(b1, "kind") == "hinge" && st(b2, "kind") == "hinge",
            "two hinges"
        );
        assert!(b1.get("parent").is_none(), "Link1 on the world");
        assert_eq!(st(b2, "parent"), "Link1", "Link2 on Link1");
        let g = gravity(scene);
        let up = scale(-1.0 / norm(g), g);
        let n = axis_of(scene, "Link1");
        assert!(
            norm(cross(n, axis_of(scene, "Link2"))) <= 1e-12 && dot(n, up).abs() <= 1e-12,
            "parallel axes, across gravity"
        );
        let across = cross(n, up);
        let o1 = b1.get("position").map_or([0.0; 3], v3);
        let o2 = b2.get("position").map_or([0.0; 3], v3);
        let com =
            |b: &Json, o: [f64; 3]| add(o, qrot(body_turn(b), b.get("com").map_or([0.0; 3], v3)));
        let arm = |p: [f64; 3], o: [f64; 3]| dot(sub(p, o), across);
        let cords = arr(path(scene, &["tendons", "cables"]));
        assert_eq!(cords.len(), 2, "two cords, the elbow's and the tip's");
        let cord = |name: &str, on: &str| {
            let c = cords
                .iter()
                .find(|c| st(c, "name") == name)
                .unwrap_or_else(|| panic!("a cord {name}"));
            assert!(
                c.get("pretension").is_none() && c.get("slack").is_none(),
                "{name}: laid at rest"
            );
            let nodes = arr(path(c, &["nodes"]));
            assert_eq!(nodes.len(), 2, "{name}: two ends");
            assert_eq!(st(&nodes[0], "body"), on, "{name}: from {on}");
            let top = &nodes[1];
            assert_eq!(
                st(body(scene, st(top, "body")), "kind"),
                "fixed",
                "{name}: to a fixed body"
            );
            let (p, q) = (node_world(scene, &nodes[0]), node_world(scene, top));
            let d = sub(q, p);
            assert!(
                norm(cross(d, up)) <= 1e-12 * norm(d) && dot(d, up) > 0.0,
                "{name}: vertical, up from its point"
            );
            (p, norm(d), num(path(c, &["EA"])))
        };
        let (pe, le, ea_e) = cord("elbow", "Link1");
        let (pt, lt, ea_t) = cord("tip", "Link2");
        let mut c = Chain {
            m1: mass(scene, "Link1"),
            m2: mass(scene, "Link2"),
            g: norm(g),
            c1: arm(com(b1, o1), o1),
            l1: arm(o2, o1),
            e1: arm(pe, o1),
            c2: arm(com(b2, o2), o2),
            t2: arm(pt, o2),
            stretch: (0.0, 0.0),
            lengths: (le, lt),
        };
        assert!(
            c.e1 > 0.0 && c.t2 > 0.0 && c.c1 > 0.0 && c.c2 > 0.0,
            "each cord and com beyond its hinge"
        );
        let [_, _, t1, t2] = c.statics();
        c.stretch = (t1 * le / ea_e, t2 * lt / ea_t);
        c
    }

    /// The statics, each link's moment about its own hinge, every force
    /// vertical: `Link2`'s, T2 t2 = m2 g c2, so the elbow carries R2 = m2 g
    /// less T2 up into `Link2` (and down onto `Link1`); `Link1`'s, T1 e1 =
    /// m1 g c1 + R2 l1, so the shoulder carries R1 = m1 g + R2 - T1.  [R1,
    /// R2, T1, T2] (N).
    fn statics(&self) -> [f64; 4] {
        let tip = self.m2 * self.g * self.c2 / self.t2;
        let r2 = self.m2 * self.g - tip;
        let elbow = (self.m1 * self.g * self.c1 + r2 * self.l1) / self.e1;
        let r1 = self.m1 * self.g + r2 - elbow;
        [r1, r2, elbow, tip]
    }

    /// What the cords' stretch leaves of the statics: the links turn by at
    /// most d = (s1 + s2) / min(e1, t2) from level, every moment arm on a
    /// link scaling by its own cos (so the vertical statics hold as they
    /// are), but each cord's point shifts across by at most (l1 + t2) d^2 /
    /// 2, tilting it by that over its length: a share of the largest
    /// tension, T1 (1 + l1 / e1) times the tilt, carried onto each force.
    fn tilt_share(&self) -> f64 {
        let d = (self.stretch.0 + self.stretch.1) / self.e1.min(self.t2);
        let shift = (self.l1 + self.t2) * d * d / 2.0;
        let tilt = shift / self.lengths.0.min(self.lengths.1);
        self.statics()[2] * (1.0 + self.l1 / self.e1) * tilt
    }
}

/// Q.0's row 35 (rung Q.7), "a two-link arm: the force at each hinge":
/// `Link1` (mass m1, com c1 out along it, the elbow at l1), a hinge on the
/// world, carries `Link2` (m2, com c2) on a hinge at its end; a vertical
/// cord holds each level, `elbow` at the elbow, `tip` at `Link2`'s end
/// (t2 from the elbow).  The statics ([`Chain::statics`]), each link's
/// moment about its own hinge, outermost first:
///
/// - **the elbow's reaction R2 = m2 g (1 - c2 / t2)** (Q.0's 0.24525 N),
///   the force `Link1` exerts up on `Link2`;
/// - **the shoulder's reaction R1 = m1 g + R2 - T1 = m1 g (1 - c1 / e1) +
///   R2 (1 - l1 / e1)**, the elbow cord at the elbow (e1 = l1) giving Q.0's
///   m1 g (1 - c1 / L1) = 0.4905 N;
/// - the cords' tensions T1 = (m1 g c1 + R2 l1) / e1 and T2 = m2 g c2 /
///   t2, which the run writes today (a probe at rung Q.7: 0.73575 and
///   0.24525001 N, the statics' 0.73575 and 0.24525).
///
/// Static.  Every force is vertical, so the links' sag on their elastic
/// cords scales each link's arms alike and leaves the statics as they are;
/// what is left is the cords' tilt as their points shift across
/// ([`Chain::tilt_share`]), besides `newton_tol`.  Red until rung AA.3
/// wrote `reaction_force` (`RED`, where it ran and its read failed naming
/// the array; rung AA.1: tendon.npz's, [`reaction`]; the derive checked
/// against AA.0's section 6.1, its four values the ones `red_check`'s "red
/// derive" lines printed).
///
/// Its step is 1e-4 s, the default, since rung AA.3 (it was 5e-4 s while
/// red, when the energy walk left it out): the tip cord rings `Link2` about
/// the elbow at w = `sqrt((EA / L) / (I_e / t2^2))` = sqrt((2000 / 0.3) /
/// (1.6667e-4 / 0.1^2)), 632 rad/s, w h = 0.32 at 5e-4 s, a mode the step
/// damps past first order (`contact_snap`'s finding is at w h = 0.105), and
/// the walk's pair at h and h / 2 left the bound there (1.023 of it at
/// 0.09 s, 49 frames of 51); at 1e-4 s, w h = 0.063, 0.22 of it.  The
/// settled reactions the case reads do not depend on the step.
struct ChainReactions;

impl Case for ChainReactions {
    fn name(&self) -> &'static str {
        "chain_reactions"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Static]
    }
    fn derive(&self, scene: &Json, _h: f64) -> Vec<Expected> {
        let c = Chain::of(scene);
        let [r1, r2, t1, t2] = c.statics();
        let tol = newton_tol_of(scene) + c.tilt_share();
        vec![
            Expected {
                quantity: label(format!(
                    "shoulder's reaction, up on Link1, m1 g + R2 - T1, m1 = {} kg, c1 = {:.6} m, l1 \
                     = {:.6} m, e1 = {:.6} m (N; reaction_force)",
                    c.m1, c.c1, c.l1, c.e1
                )),
                value: r1,
                tol,
            },
            Expected {
                quantity: label(format!(
                    "elbow's reaction, up on Link2, m2 g (1 - c2 / t2), m2 = {} kg, c2 = {:.6} m, \
                     t2 = {:.6} m (N; reaction_force)",
                    c.m2, c.c2, c.t2
                )),
                value: r2,
                tol,
            },
            Expected {
                quantity: "elbow cord's tension, (m1 g c1 + R2 l1) / e1 (N)",
                value: t1,
                tol,
            },
            Expected {
                quantity: "tip cord's tension, m2 g c2 / t2 (N)",
                value: t2,
                tol,
            },
        ]
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let sc = &out.run.scene;
        let g = gravity(sc);
        let up = scale(-1.0 / norm(g), g);
        // the output first: until it exists, the read fails here, naming it (rung AA.1: tendon.npz's,
        // by the bodies' names, goal-v1.17.0's item 5, where Q.7 read trajectory.npz's by `dofs`)
        let last = out.run.t.len() - 1;
        let joint = |name: &str| dot(reaction(out, "reaction_force", name, last), up);
        let tension = out.run.a("tension").last();
        vec![
            joint("Link1"),
            joint("Link2"),
            tension[out.run.idx("segments", "elbow:0")],
            tension[out.run.idx("segments", "tip:0")],
        ]
    }
}

/// A hinge whose pin rubs, in the batch's fields since rung AA.4 (the
/// section's head): `Arm`, a hinge on the world with its com out across
/// its axis, its `tendons.joints[]` entry's `pin_radius` `r_p` and `mu`
/// `mu_p`,
/// turned by a motor whose duty ramps from `u0` at its stall torque `T_s`.
struct Pin {
    /// The torque gravity's pull on the arm needs held, -n . ((c - o) x m
    /// g), positive the motor's way (N m).
    hold: f64,
    /// The arm's weight, m |g|: the pin's reaction at rest, a pure torque
    /// adding no force (N).
    weight: f64,
    r_p: f64,
    mu_p: f64,
    /// The motor's torque at the start, `T_s` `u0`, and its rate, `T_s`
    /// du/dt (N m, N m/s): at rest, `T_s` u (1 - w / `w0`) is `T_s` u.
    start: f64,
    rate: f64,
}

impl Pin {
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn of(scene: &Json) -> Pin {
        let b = body(scene, "Arm");
        assert_eq!(st(b, "kind"), "hinge", "a hinge");
        assert!(b.get("parent").is_none(), "on the world");
        let n = axis_of(scene, "Arm");
        let o = b.get("position").map_or([0.0; 3], v3);
        let com = add(o, qrot(body_turn(b), b.get("com").map_or([0.0; 3], v3)));
        let m = mass(scene, "Arm");
        let g = gravity(scene);
        assert!(dot(n, g).abs() <= 0.0, "the axis across gravity");
        let joints = arr(path(scene, &["tendons", "joints"]));
        let j = joints
            .iter()
            .find(|j| st(j, "body") == "Arm")
            .unwrap_or_else(|| panic!("the arm's pin on its tendons.joints[] entry"));
        assert!(
            j.get("drag").is_none() && j.get("radius").is_none(),
            "the pin's friction alone: no drag, no thrust bearing"
        );
        let d = drive_of(scene, "Arm", "motor");
        let duty: Vec<(f64, f64)> = arr(path(d, &["duty"]))
            .iter()
            .map(|r| {
                let r = common::nums(r);
                (r[0], r[1])
            })
            .collect();
        assert!(
            duty.len() == 2 && duty[0].0.abs() <= 0.0 && duty[1].1 > duty[0].1,
            "the duty ramps up from 0 s"
        );
        let t_s = num(path(d, &["stall_torque"]));
        Pin {
            hold: -dot(n, cross(sub(com, o), scale(m, g))),
            weight: m * norm(g),
            r_p: num(path(j, &["pin_radius"])),
            mu_p: num(path(j, &["mu"])),
            start: t_s * duty[0].1,
            rate: t_s * (duty[1].1 - duty[0].1) / duty[1].0,
        }
    }

    /// The pin's holding band: friction `mu_p` `r_p` |R| either way of the
    /// torque gravity needs, |R| the weight while the arm is at rest.
    fn band(&self) -> f64 {
        self.mu_p * self.r_p * self.weight
    }
}

// The proposal (the section's head) was tendons.joints[] = {"body": "Arm", "pin": {"radius": r_p,
// "mu": mu_p}}; refused naming .pin until rung AA.2, which read the `pin` (its radius, material,
// break_load and safety_factor) and refused the `mu` inside it by name, `.pin.mu` (RED).  Rung AA.4
// wrote the case in the batch's fields, {"body": "Arm", "mu": mu_p, "pin_radius": r_p} (AA.0-derive's
// section 6.3), and took it off RED: a hinge on the world with a mu at a pin radius reads its
// reaction (the owner's ruling 6 (a)).
/// Q.0's row 37 (rung Q.7), "a hinge whose friction grows with its load":
/// `Arm`, a hinge across gravity, its com c out from its axis, turns on a
/// pin of radius `r_p` whose friction `mu_p` acts on the pin's reaction R
/// (the proposal's `pin`: a friction torque up to `mu_p` `r_p` |R|, Drake's
/// and Simscape's joint friction from the constraint force).  A motor holds
/// the arm level from the start, its torque inside the pin's holding band
/// (Q.0's verify, minor note 2: the arm at rest from t = 0, not falling
/// first), and its duty ramps up until the arm breaks away upward:
///
/// - **the pin's reaction at rest, |R| = m g** (Q.0's 1.962 N): the motor's
///   torque is a pure torque and adds no force, so the pin carries the
///   weight, read from `reaction_force` before the breakaway;
/// - **the breakaway torque, m g c + `mu_p` `r_p` m g** (Q.0's 0.198554 N m),
///   read as the motor's torque at the arm's onset.
///
/// The onset is read where the arm has moved past [`REST`] (rung AA.4: a
/// microradian, [`ONSET`], is (6 I `ONSET` / rate)^(1/3) = 16 ms of the
/// ramp after the breakaway, 6.4e-5 N m, past the frame's step), whose
/// lag (6 I `REST` / rate)^(1/3) times the rate is derived.
///
/// Static.  Tolerances: the ramp's step over one frame and the rest
/// read's lag on the onset, besides `newton_tol`.  Red until rung AA.4
/// (`RED`: the `pin`'s `mu` refused by name, rung AA.2's reader: a pin has
/// no `mu`, the joint's is the one), which ran the pin's friction.
struct PinFriction;

impl Case for PinFriction {
    fn name(&self) -> &'static str {
        "pin_friction"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Static]
    }
    fn derive(&self, scene: &Json, _h: f64) -> Vec<Expected> {
        let p = Pin::of(scene);
        assert!(
            (p.start - p.hold).abs() < p.band(),
            "the motor's starting torque {} inside the pin's band {} +- {}: the arm at rest",
            p.start,
            p.hold,
            p.band()
        );
        let breakaway = p.hold + p.band();
        let duration = num(path(scene, &["scenario", "duration"]));
        assert!(
            p.start + p.rate * duration > breakaway,
            "the ramp passes the breakaway within the run"
        );
        let tol = newton_tol_of(scene);
        let frame = 1.0 / num(path(scene, &["scenario", "output_rate"]));
        // the onset's lag (rung AA.4): read where the arm has moved past REST, which from rest
        // under the excess torque rate t takes (6 I REST / rate)^(1/3), I about the axis; the
        // torque has gone on by that times the rate (6.4e-7 N m, 0.16 of the frame's share), so
        // it is in the tolerance beside the frame's step, not under a tenth of it
        let lag = (6.0 * hinge_inertia(scene, "Arm") * REST / p.rate).cbrt() * p.rate;
        assert!(
            lag <= p.rate * frame,
            "the rest read's lag {lag:e} N m within the ramp's step over a frame"
        );
        vec![
            Expected {
                quantity: label(format!(
                    "pin's reaction at rest, m g, the motor's torque adding no force, m g = {:.6} N \
                     (N; reaction_force)",
                    p.weight
                )),
                value: p.weight,
                tol,
            },
            Expected {
                quantity: label(format!(
                    "arm's breakaway torque, m g c + mu_p r_p m g, m g c = {:.6} N m, r_p = {} m, \
                     mu_p = {} (N m; motor_torque at the onset)",
                    p.hold, p.r_p, p.mu_p
                )),
                value: breakaway,
                tol: p.rate * frame + lag + tol,
            },
        ]
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let sc = &out.run.scene;
        let p = Pin::of(sc);
        let before = frame_at(out, (p.hold - p.start) / p.rate);
        let (ts, torque) = &out.traj["motor_torque"];
        let arm = body_index(sc, "Arm");
        vec![
            norm(reaction(out, "reaction_force", "Arm", before)),
            onset_past(&out.run.dof("q", "Arm"), REST, |k| {
                torque[k * ts[1] + arm].abs()
            }),
        ]
    }
}

// -- joint reactions, goal-v1.17.0 (rung AA.1: red, waiting for the reactions and friction in chains;
// rung AA.3 ran the reactions, rung AA.4 the friction)

// The proposal (goal-v1.17.0's items 2, 3 and 5; AA.0-derive's sections 4 C and 6.2, under the
// owner's rulings 2 (a) and 6 (a) of 2026-12-06), which the batch's later rungs may rename, the
// cases moving with it:
//
// - a hinge's `tendons.joints[]` entry gives `pin_radius` r_p (m) beside its `mu`: the hinge's
//   friction torque is bounded by mu r_p |R_perp| (plus a thrust bearing's mu `radius` |R . a|,
//   today's), R the joint's reaction of the last accepted step (the lag of one step, as
//   `THRUST_LAG`'s), in the box form the world-joint's row has;
// - `mu` on a joint in a chain is then no longer refused.
//
// Until rung AA.2 the reader refused the field (`tendons.joints[0](Bob).pin_radius: expected one
// of tendon joint's fields: ...`, exit 65); since AA.2 the reader takes it and the model refuses
// the chained `mu` at it (`tendons.joints[](Bob).pin_radius: expected a joint in a chain without
// a mu ...: ... the load on its pin ...; found mu 0.1 (joint friction on Bob: ...)`, exit 65),
// which `RED` expected of `chain_pendulum` until rung AA.4 read the reaction in the step (the last
// accepted step's, ruling 2 (a)) and took it off.  `world_reactions` ran and its read failed
// naming `reaction_force` until rung AA.3 wrote it.

/// The chained pendulum as its scene lays it (AA.0-derive's section 6.2):
/// `Bob`, a hinge whose parent is a fixed body on the world (`Mount`: a
/// chain to the model, the world to the swing), its com c from the axis
/// across gravity, released at rest th0 from the bottom; its joint's `mu`
/// on a pin of radius `r_p`.
struct PinSwing {
    /// m |g| c (N m).
    mgc: f64,
    m: f64,
    c: f64,
    /// |g|.
    g: f64,
    /// The hinge's inertia about its axis, `I_c` + m c^2 ([`hinge_inertia`]).
    inertia: f64,
    mu: f64,
    r_p: f64,
    th0: f64,
}

impl PinSwing {
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn of(scene: &Json) -> PinSwing {
        let b = body(scene, "Bob");
        assert_eq!(st(b, "kind"), "hinge", "a hinge");
        let mount = body(scene, st(b, "parent"));
        assert!(
            st(mount, "kind") == "fixed" && mount.get("parent").is_none(),
            "Bob's parent a fixed body on the world: a chain, the world to the swing"
        );
        let n = axis_of(scene, "Bob");
        let o = b.get("position").map_or([0.0; 3], v3);
        let com = add(o, qrot(body_turn(b), b.get("com").map_or([0.0; 3], v3)));
        let r = sub(com, o);
        let r = sub(r, scale(dot(r, n), n));
        let g = gravity(scene);
        assert!(
            dot(g, n).abs() <= 1e-12 * norm(g),
            "gravity across the axis"
        );
        let joints = arr(path(scene, &["tendons", "joints"]));
        assert_eq!(joints.len(), 1, "one joint, the hinge's");
        let j = &joints[0];
        assert_eq!(st(j, "body"), "Bob", "the hinge's joint");
        assert!(
            j.get("drag").is_none() && j.get("radius").is_none(),
            "the pin's friction alone: no drag, no thrust bearing"
        );
        let m = mass(scene, "Bob");
        PinSwing {
            mgc: m * norm(g) * norm(r),
            m,
            c: norm(r),
            g: norm(g),
            inertia: hinge_inertia(scene, "Bob"),
            mu: num(path(j, &["mu"])),
            r_p: num(path(j, &["pin_radius"])),
            th0: (dot(r, g) / (norm(r) * norm(g))).clamp(-1.0, 1.0).acos(),
        }
    }

    /// The drop of the amplitude a period, D = 4 `M_f` / (m g c) with `M_f`
    /// = mu `r_p` m g at leading order: 4 mu `r_p` / c.
    fn drop(&self) -> f64 {
        4.0 * self.mu * self.r_p / self.c
    }

    /// What D leaves out over the period about the mean turn `thbar`
    /// (AA.0-derive's section 6.2, E0): D (2/3)(1 - kappa + kappa^2 / 4)
    /// thbar^2 + D mu'^2 (1/2 + kappa), kappa = `I_c` / I, mu' = mu `r_p` / c.
    fn left_out(&self, thbar: f64) -> f64 {
        let kappa = (self.inertia - self.m * self.c * self.c) / self.inertia;
        let mu1 = self.mu * self.r_p / self.c;
        self.drop()
            * ((2.0 / 3.0) * (1.0 - kappa + kappa * kappa / 4.0) * thbar * thbar
                + mu1 * mu1 * (0.5 + kappa))
    }

    /// Backward Euler's swing at the step h with the lagged pin bound
    /// (AA.0-derive's section 5; `AA.0-pendulum.py`'s `be`, ported): I
    /// (`w_1` - `w_0`) = -h (m g c sin(`phi_0` + h `w_1`) + N sign(`w_1`)), N = mu
    /// `r_p` |R| of the last accepted step, R = m (`V_1` - `V_0`) / h - m g
    /// from the com's velocities at their own poses (c w (cos phi, sin
    /// phi) in the swing's plane), m g at the release (the lay's statics);
    /// the drag's sign and the stick as [`PendulumDrag::method`]'s.  Its
    /// frames every dt from phi = th0, read by [`PendulumDrag::turns`], th0
    /// first.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::many_single_char_names,
        reason = "steps and the frames' spacing in steps, positive integers asserted; the \
                  derivation's quantities, named as in the doc"
    )]
    fn method(&self, h: f64, dt: f64, duration: f64) -> Vec<f64> {
        let every = (dt / h).round();
        assert!(
            every >= 1.0 && (every * h - dt).abs() <= 1e-9 * dt,
            "the frames fall on steps"
        );
        let (every, steps) = (every as usize, (duration / h).round() as usize);
        let (mgc, inertia, m, c) = (self.mgc, self.inertia, self.m, self.c);
        let (mut phi, mut w) = (self.th0, 0.0_f64);
        let mut held = m * self.g;
        let mut frames = vec![phi];
        let solve = |phi: f64, w0: f64, s: f64, bound: f64| {
            let mut w1 = w0;
            for _ in 0..100 {
                let f = inertia * (w1 - w0) + h * (mgc * (phi + h * w1).sin() + bound * s);
                let df = inertia + h * h * mgc * (phi + h * w1).cos();
                let dw = f / df;
                w1 -= dw;
                if dw.abs() <= 4.0 * f64::EPSILON * w1.abs().max(1e-300) {
                    break;
                }
            }
            w1
        };
        for n in 1..=steps {
            let bound = self.mu * self.r_p * held;
            let s = if w == 0.0 {
                -phi.sin().signum()
            } else {
                w.signum()
            };
            let mut w1 = solve(phi, w, s, bound);
            if w1 * s < 0.0 {
                w1 = solve(phi, w, -s, bound);
                if w1 * s > 0.0 {
                    w1 = 0.0;
                }
            }
            let phi1 = phi + h * w1;
            let rx = m * c * (w1 * phi1.cos() - w * phi.cos()) / h;
            let rz = m * c * (w1 * phi1.sin() - w * phi.sin()) / h + m * self.g;
            held = rx.hypot(rz);
            (phi, w) = (phi1, w1);
            if n.is_multiple_of(every) {
                frames.push(phi);
            }
        }
        let mut turns = vec![self.th0];
        turns.extend(PendulumDrag::turns(&frames));
        turns
    }

    /// The drops over a period, th0 - th2, th1 - th3 and th2 - th4, of turns
    /// th0 first.
    fn drops(turns: &[f64]) -> Vec<f64> {
        assert!(turns.len() >= 5, "the run holds four turns");
        (0..3).map(|i| turns[i] - turns[i + 2]).collect()
    }
}

/// Goal-v1.17.0's item 4 (rung AA.1, on AA.0-derive's section 6.2), "a
/// pendulum slowed by the friction on its pin": `Bob` (m, com c from its
/// axis, `I_c` about its com) hangs on a hinge in a chain (its parent a
/// fixed body, [`PinSwing`]; a chain to the model's refusal, but no parent
/// that moves, so the recursion through a moving parent is left to
/// `chain_reactions`, `pin_friction` and `docs/examples/19-arm`), its joint's `mu` acting on a pin of radius
/// `r_p`, so the friction torque is up to `M_f` = mu `r_p` |R|, R the
/// pin's reaction; released at rest th0 from the bottom.  At the swing's
/// small angles |R| is m g to leading order, so the amplitude falls by
/// **D = 4 `M_f` / (m g c) = 4 mu `r_p` / c a period**, linearly (the
/// drag's 4 `M_f` / (m g c), [`PendulumDrag`], with `M_f` from the pin).
/// The case holds the three drops th0 - th2, th1 - th3, th2 - th4, read as
/// the swing's extremes, at D.
///
/// What D leaves out is E0 ([`PinSwing::left_out`]): |R| / (m g) departs
/// from 1 at order th^2 (the swing's centripetal pull and gravity's
/// slant) and at order mu'^2; AA.0's exact integration matched its
/// O(th^2) coefficient to 0.1 %.  The derivation asserts E0 under a tenth
/// of the method's error less E0 at the step the tier runs, which at its
/// finest, h / 4, is C h / 4 (rung AA.4: AA.1 read the scene's step, which
/// the tier rewrites), so the first-order ratio at h / 4 holds and a scene
/// edited towards large swings fails here rather than by luck.
///
/// Backward Euler's map with the lagged bound ([`PinSwing::method`]) gives
/// the error: it runs at h and h / 2 and its turns are read with the run's
/// reader; the tolerance is twice the error at h, held first order
/// ([`method_tol`]).  The lag of one step's own error is first order and
/// six orders under the method's (AA.0-derive's section 5; measured on
/// the product by `involve-tendon`'s
/// `the_lagged_pin_bound_keeps_the_pendulums_decay_and_its_steps`, rung
/// AA.4).  Red until rung AA.4 (`RED`: the model refused the chained `mu`
/// at `pin_radius`), which ran the pin's friction in a chain.
struct ChainPendulum;

impl Case for ChainPendulum {
    fn name(&self) -> &'static str {
        "chain_pendulum"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Convergence]
    }
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let s = PinSwing::of(scene);
        let d = s.drop();
        let dt = 1.0 / num(path(scene, &["scenario", "output_rate"]));
        let duration = num(path(scene, &["scenario", "duration"]));
        let (b1, b2) = (
            PinSwing::drops(&s.method(h, dt, duration)),
            PinSwing::drops(&s.method(h / 2.0, dt, duration)),
        );
        // the small-angle bound at the step the tier runs (rung AA.4: the derivation runs on the
        // tier's scene, its step rewritten, so the scene's own step is not there to read; AA.1
        // read it and, at h / 4, divided the error at h / 4 by 4 again): E0 at the period's mean
        // turn, th0 - (i + 1) D / 2 to leading order, under a tenth of the method's error at this
        // h less E0.  The tier's finest run is at h / 4, so there this is AA.0's bound, E0 under a
        // tenth of C h / 4; at h and h / 2 it is looser and implied by it.
        for (i, e) in b1.iter().enumerate() {
            #[expect(clippy::cast_precision_loss, reason = "a period's index, 0 to 2")]
            let e0 = s.left_out(s.th0 - (i as f64 + 1.0) * d / 2.0);
            let c_h = (e - d).abs() - e0;
            assert!(
                e0 <= c_h / 10.0,
                "period {i}: what D leaves out, {e0:e} rad, is not under a tenth of the method's \
                 error at h = {h:e} s, {c_h:e} rad: the swing is not small"
            );
        }
        let names = [
            "first period's drop th0 - th2",
            "second period's drop th1 - th3",
            "third period's drop th2 - th4",
        ];
        (0..3)
            .map(|i| {
                let what = label(format!(
                    "{}, D = 4 mu r_p / c, mu = {}, r_p = {} m, c = {:.6} m (rad)",
                    names[i], s.mu, s.r_p, s.c
                ));
                Expected {
                    quantity: what,
                    value: d,
                    tol: method_tol(what, b1[i] - d, b2[i] - d),
                }
            })
            .collect()
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let th0 = PinSwing::of(&out.run.scene).th0;
        let q = out.run.dof("q", "Bob");
        // the hinge's angle from the release, turning toward the bottom first: phi = th0 - s q
        let s = q[1].signum();
        let phi: Vec<f64> = q.iter().map(|x| th0 - s * x).collect();
        let mut turns = vec![th0];
        turns.extend(PendulumDrag::turns(&phi));
        PinSwing::drops(&turns)
    }
}

/// The world-joint bodies as their scene lays them (goal-v1.17.0's item
/// 4's third case, rung AA.1): `Lever`, a hinge on the world held near
/// level by `stay`, a cord from a point on it to a fixed `Bracket`;
/// `Carriage`, a slide on the world across gravity with its com off its
/// frame's origin and nothing along its axis; every point in the plane
/// through the hinge's pivot across its axis.
struct Grounded {
    /// |g| and the unit up, -g / |g|.
    g: f64,
    up: [f64; 3],
    /// The hinge's axis and pivot, the lever's mass and inertia about the axis.
    n: [f64; 3],
    o: [f64; 3],
    m_l: f64,
    inertia: f64,
    /// The lever's com, the stay's point on it and the bracket's end, at the
    /// scene's pose (world).
    com: [f64; 3],
    p: [f64; 3],
    a: [f64; 3],
    /// The stay's `EA`, `damping` and length at the lay (its rest length).
    ea: f64,
    beta: f64,
    l0: f64,
    /// The carriage's mass and its com from its frame's origin (world).
    m_c: f64,
    r_c: [f64; 3],
}

/// The lever's balance on its stay: the stay's tension T and unit direction u (lever to bracket) there, the
/// stay's point and the lever's com there, and the transient's bound.
struct Balance {
    tension: f64,
    u: [f64; 3],
    p: [f64; 3],
    com: [f64; 3],
    /// |dL/dth|: the stay's tension's moment arm about the axis (m).
    arm: f64,
    /// The moment the release's transient leaves at the end (N m).
    left: f64,
}

impl Grounded {
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn of(scene: &Json) -> Grounded {
        let lever = body(scene, "Lever");
        assert_eq!(st(lever, "kind"), "hinge", "a hinge");
        assert!(lever.get("parent").is_none(), "Lever on the world");
        let carriage = body(scene, "Carriage");
        assert_eq!(st(carriage, "kind"), "slide", "a slide");
        assert!(carriage.get("parent").is_none(), "Carriage on the world");
        let bracket = body(scene, "Bracket");
        assert!(
            st(bracket, "kind") == "fixed"
                && bracket.get("parent").is_none()
                && bracket.get("mass").is_none(),
            "Bracket fixed on the world, weightless: its reaction is the stay's pull alone"
        );
        let g = gravity(scene);
        let up = scale(-1.0 / norm(g), g);
        let n = axis_of(scene, "Lever");
        let o = lever.get("position").map_or([0.0; 3], v3);
        let com = add(
            o,
            qrot(body_turn(lever), lever.get("com").map_or([0.0; 3], v3)),
        );
        let cords = arr(path(scene, &["tendons", "cables"]));
        assert_eq!(cords.len(), 1, "one cord, the stay");
        let stay = &cords[0];
        assert!(
            stay.get("pretension").is_none() && stay.get("slack").is_none(),
            "the stay laid at rest: its rest length the lay's"
        );
        let nodes = arr(path(stay, &["nodes"]));
        assert!(
            nodes.len() == 2
                && st(&nodes[0], "body") == "Lever"
                && st(&nodes[1], "body") == "Bracket",
            "the stay from Lever to Bracket"
        );
        let (p, a) = (node_world(scene, &nodes[0]), node_world(scene, &nodes[1]));
        let s = axis_of(scene, "Carriage");
        let oc = carriage.get("position").map_or([0.0; 3], v3);
        let cc = add(
            oc,
            qrot(
                body_turn(carriage),
                carriage.get("com").map_or([0.0; 3], v3),
            ),
        );
        assert!(
            dot(g, s).abs() <= 1e-12 * norm(g),
            "gravity across the slide: nothing moves the carriage"
        );
        assert!(
            dot(g, n).abs() <= 1e-12 * norm(g)
                && [com, p, a]
                    .iter()
                    .all(|x| dot(sub(*x, o), n).abs() <= 1e-12),
            "the lever's forces in the plane through its pivot across its axis"
        );
        // (rung AA.3) a joint's entry may give the design check's `pin` and nothing else: no
        // `mu`, `drag` or bearing, so no joint friction
        let pins_only = path(scene, &["tendons"]).get("joints").is_none_or(|j| {
            arr(j)
                .iter()
                .all(|e| obj(e).iter().all(|(k, _)| k == "body" || k == "pin"))
        });
        assert!(
            arr(path(scene, &["bodies"])).len() == 4
                && scene.get("scenario").and_then(|x| x.get("loads")).is_none()
                && pins_only,
            "the frame, the bracket, the lever and the carriage; no load, no joint friction"
        );
        Grounded {
            g: norm(g),
            up,
            n,
            o,
            m_l: mass(scene, "Lever"),
            inertia: hinge_inertia(scene, "Lever"),
            com,
            p,
            a,
            ea: num(path(stay, &["EA"])),
            beta: num(path(stay, &["damping"])),
            l0: norm(sub(a, p)),
            m_c: mass(scene, "Carriage"),
            r_c: sub(cc, oc),
        }
    }

    /// At the lever's angle th from the scene's pose: the stay's point, the
    /// com, the stay's tension `EA` (L / L0 - 1) (zero slack) and unit
    /// direction, and the moment along n of the stay and gravity about the
    /// pivot.
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn at(&self, th: f64) -> ([f64; 3], [f64; 3], f64, [f64; 3], f64) {
        let p = add(self.o, turn_about(self.n, th, sub(self.p, self.o)));
        let com = add(self.o, turn_about(self.n, th, sub(self.com, self.o)));
        let d = sub(self.a, p);
        let l = norm(d);
        let u = scale(1.0 / l, d);
        let t = (self.ea * (l / self.l0 - 1.0)).max(0.0);
        let weight = scale(-self.m_l * self.g, self.up);
        let m = dot(
            self.n,
            add(
                cross(sub(p, self.o), scale(t, u)),
                cross(sub(com, self.o), weight),
            ),
        );
        (p, com, t, u, m)
    }

    /// The balance: th* where the moment is zero, bisected on the side
    /// gravity turns the lever (the stay slack-free at the lay, so the
    /// moment there is gravity's alone); and the release's transient, the
    /// lever ringing on the stay about th* at w0 = sqrt(k / I), k the
    /// moment's stiffness there, damped by c = `EA` `damping` (dL/dth)^2 /
    /// L0 (the stay's strain rate L' / L0 times its arm), its moment at most
    /// M0 rho^n (w0 / `w_d`) (1 + c w0 / k), M0 gravity's moment at the
    /// lay, rho = 1 / |1 - h lambda| backward Euler's decay a step, n the
    /// run's steps ([`StaticIncline::balance`]'s bound, turned).
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn balance(&self, scene: &Json, h: f64) -> Balance {
        let m0 = self.at(0.0).4;
        let side = m0.signum();
        let f = |x: f64| -side * self.at(side * x).4;
        let th = side * bisect(f, 0.0, bracket(f, 0.0, 1e-9));
        let (p, com, tension, u, _) = self.at(th);
        let dp = cross(self.n, sub(p, self.o));
        let arm = dot(u, dp).abs();
        let dth = 1e-7;
        let k = -(self.at(th + dth).4 - self.at(th - dth).4) / (2.0 * dth);
        assert!(k > 0.0, "the balance is stable: stiffness {k}");
        let c = self.ea * self.beta * arm * arm / self.l0;
        let w0 = (k / self.inertia).sqrt();
        let sigma = c / (2.0 * self.inertia);
        assert!(sigma < w0, "the derivation's transient is a ringing");
        let wd = (w0 * w0 - sigma * sigma).sqrt();
        let rho = 1.0 / (1.0 + h * sigma).hypot(h * wd);
        let steps = num(path(scene, &["scenario", "duration"])) / h;
        let left = m0.abs() * rho.powf(steps) * (w0 / wd) * (1.0 + c * w0 / k);
        Balance {
            tension,
            u,
            p,
            com,
            arm,
            left,
        }
    }
}

/// Goal-v1.17.0's item 4's third case (rung AA.1), "the reactions of a
/// world-joint body against the force balance": at rest each body's
/// reaction is what holds it, less nothing moving, R = -(sum of the forces
/// on it), and its moment about its joint's point the same of their
/// moments.  [`Grounded`]'s three bodies:
///
/// - **`Lever`**, a hinge on the world, settled on its stay at th*
///   ([`Grounded::balance`], solved with the stay's stretch, so no tilt
///   share is left): R = -(T u + m g), read up and across (n x up); its
///   moment about the pivot is zero, every force in the plane across the
///   axis and the free hinge's balance along it;
/// - **`Carriage`**, a slide on the world, gravity across it: R = `m_c` g up;
///   its moment about its frame's origin, which the slide carries since it
///   cannot turn, is the opposite of gravity's, `r_c` x (-`m_c` g up), so
///   `m_c` g (`r_c` x up), read along (`r_c` x up) / |`r_c` x up| as +`m_c` g
///   |`r_c` x up| (the world on the body, `REACTION_NAMES`' convention and
///   AA.0's 3.2; rung AA.1's first attempt expected it negated);
/// - **`Bracket`**, fixed on the world and weightless, the stay's end: R =
///   T u, the pull it takes from the stay, its size T;
/// - **the force balance**: the three together carry the two weights, (m +
///   `m_c`) g up and nothing across, whatever the stay's tension (its two
///   ends' pulls cancel).
///
/// Static.  Tolerances: `newton_tol` on the hinge's row moves the stay's
/// tension by at most `newton_tol` / |dL/dth|, so each force is held to
/// `newton_tol` (1 + 1 / |dL/dth|) plus the transient's moment carried the
/// same way and through the lever's inertia (m |c - o| / I); the
/// transient's bound is asserted under a tenth of `newton_tol`.  Red until
/// rung AA.3 wrote `reaction_force` (`RED`, where it ran and its read
/// failed naming the array).  Rung AA.3 gives `Lever` a design-check `pin`
/// (a radius, no `mu`: its joint unchanged), the printed lever's, which
/// makes the run one that writes its reactions (the owner's ruling 5 (a):
/// a scene with a chain or a pin); no number above moves with it.
struct WorldReactions;

impl Case for WorldReactions {
    fn name(&self) -> &'static str {
        "world_reactions"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Static]
    }
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let w = Grounded::of(scene);
        let b = w.balance(scene, h);
        let newton = newton_tol_of(scene);
        let carried = b.left * (1.0 / b.arm + w.m_l * norm(sub(b.com, w.o)) / w.inertia);
        assert!(
            carried <= newton / 10.0,
            "the transient left at the end ({carried:e} N) is not under a tenth of newton_tol: \
             the case has not settled"
        );
        let tol = newton * (1.0 + 1.0 / b.arm) + carried;
        let across = cross(w.n, w.up);
        let lever = scale(-1.0, add(scale(b.tension, b.u), scale(-w.m_l * w.g, w.up)));
        let turn = cross(w.r_c, w.up);
        vec![
            Expected {
                quantity: label(format!(
                    "Lever's reaction, up, m g - T u . up, m = {} kg, T = {:.6} N (N; \
                     reaction_force)",
                    w.m_l, b.tension
                )),
                value: dot(lever, w.up),
                tol,
            },
            Expected {
                quantity: "Lever's reaction, across (n x up), -T u . (n x up) (N; reaction_force)",
                value: dot(lever, across),
                tol,
            },
            Expected {
                quantity: "Lever's reaction moment about its pivot, size, every force in its plane \
                           (N m; reaction_moment)",
                value: 0.0,
                tol: tol * norm(sub(b.p, w.o)),
            },
            Expected {
                quantity: label(format!(
                    "Carriage's reaction, up, m_c g, m_c = {} kg (N; reaction_force)",
                    w.m_c
                )),
                value: w.m_c * w.g,
                tol,
            },
            Expected {
                quantity: label(format!(
                    "Carriage's reaction moment about its origin along r_c x up, m_c g |r_c x \
                     up|, |r_c x up| = {:.6} m (N m; reaction_moment)",
                    norm(turn)
                )),
                value: w.m_c * w.g * norm(turn),
                tol: tol * norm(w.r_c),
            },
            Expected {
                quantity: "Bracket's reaction, size, the stay's tension T (N; reaction_force)",
                value: b.tension,
                tol,
            },
            Expected {
                quantity: "the world's joints together, up, (m + m_c) g (N; reaction_force)",
                value: (w.m_l + w.m_c) * w.g,
                tol,
            },
            Expected {
                quantity: "the world's joints together, across up, size (N; reaction_force)",
                value: 0.0,
                tol,
            },
        ]
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let w = Grounded::of(&out.run.scene);
        let last = out.run.t.len() - 1;
        // the output first: until it exists, the read fails here, naming it
        let force = |name: &str| reaction(out, "reaction_force", name, last);
        let (lever, carriage, bracket) = (force("Lever"), force("Carriage"), force("Bracket"));
        let moment = |name: &str| reaction(out, "reaction_moment", name, last);
        let turn = cross(w.r_c, w.up);
        let all = add(add(lever, carriage), bracket);
        let up = dot(all, w.up);
        vec![
            dot(lever, w.up),
            dot(lever, cross(w.n, w.up)),
            norm(moment("Lever")),
            dot(carriage, w.up),
            dot(moment("Carriage"), scale(1.0 / norm(turn), turn)),
            norm(bracket),
            up,
            norm(sub(all, scale(up, w.up))),
        ]
    }
}

// -- a joint of more than one axis (rung Q.7, 1.11.0: red, each case waiting for its joint) ----------

// The proposal (goal-v1.11.0's item 4; Q.0's appendix A.8, under the owner's rulings of
// 2026-11-30), which the batch that turns these cases green may rename, the cases moving with it:
//
//   "bodies":  [{"name": BOB, "kind": "ball", "parent": P, "position": c, "quaternion": q, ...},
//               {"name": PART, "kind": "free", "position": x, "quaternion": q, ...}]
//   "tendons": {"joints": [{"body": BOB, "damping": c}]}
//
// - a body of kind `ball` turns about its `position` (the ball's centre, at the scene's pose, moving
//   with its `parent`'s) in three rotational coordinates, its pose a quaternion relative to its
//   parent (MuJoCo's `ball` joint, Drake's `BallRpyJoint`); no `axis`;
// - its `tendons.joints[]` entry may give `damping` c (N m s/rad), a torque -c w_rel against its
//   angular velocity relative to its parent (MuJoCo's joint `damping` on a ball); today's `drag`
//   (a constant torque against w_rel's direction) the same way;
// - a body of kind `free` has six coordinates, its position and its quaternion in the world
//   (MuJoCo's `freejoint`), loaded only by its cords, springs, loads and gravity; the format has the
//   kind already (the particle solver's), and the tendon mode refuses it;
// - kinds `cylindrical` (a slide and a hinge on one axis) and `universal` (two hinges on crossed
//   axes) are proposed beside them and no case here uses them;
// - their outputs are today's: trajectory.npz's `Q`, `W`, `X`, `V` per body, tendon.npz's cords.
//
// Until rung AC.2 a body's kind was one of fixed, free, slide, hinge, driven and screw, and the
// tendon mode took a tier-1 joint, so `ball` was refused (`bodies[3](Bob).kind: expected a body
// kind, ...; found "ball"`, exit 65) and so was `free` (`bodies[1](Part).kind: expected a tier-1
// joint in the tendon mode: ...; found "free"`).  Rung AC.2 (1.19.0) reads the ball with its
// `point` (required: the scene gives the ball's centre, [0, 0, 0], the spindle's axis, where the
// proposal above took its `position`) and the tendon mode's free body, which `Model::new` refuses
// by kind (`...; found "free"`); the ball's `damping` is now what the reader meets first
// (`tendons.joints[0](Bob).damping: expected one of tendon joint's fields: body, parent, friction,
// mu, drag, radius, flank_angle, noback, duty_cap, pin_radius, pin; found "damping": 0.01, a field
// the format's tendon joint does not have`, exit 65), so the conical pendulum's row names it.

/// The conical pendulum as its scene lays it: `Spindle`, driven about the
/// vertical at a constant rate w by its angle table, carries `Bob`, a
/// `ball` at the spindle's axis whose com hangs L from the ball's centre.
struct Cone {
    w: f64,
    l: f64,
    m: f64,
    /// |g|.
    g: f64,
    /// The bob's moments about its centre of mass: `I_perp`, about an axis
    /// across its rod, and `I_axial`, about the rod.
    i_perp: f64,
    i_axial: f64,
    c: f64,
    /// The bob's tilt from the vertical at the pose (rad).
    th0: f64,
    duration: f64,
}

impl Cone {
    #[expect(
        clippy::many_single_char_names,
        reason = "the derivation's quantities, named as in the doc"
    )]
    fn of(scene: &Json) -> Cone {
        let g = gravity(scene);
        let down = scale(1.0 / norm(g), g);
        let s = body(scene, "Spindle");
        assert_eq!(st(s, "kind"), "driven", "a driven spindle");
        assert!(
            (dot(axis_of(scene, "Spindle"), down).abs() - 1.0).abs() <= 1e-12,
            "the spindle's axis vertical"
        );
        let rows: Vec<(f64, f64)> = arr(path(drive_of(scene, "Spindle", "angle"), &["angle"]))
            .iter()
            .map(|r| {
                let r = common::nums(r);
                (r[0], r[1])
            })
            .collect();
        assert!(
            rows.len() == 2 && rows[0].0.abs() <= 0.0 && rows[0].1.abs() <= 0.0,
            "one rate from rest at 0"
        );
        let w = rows[1].1 / rows[1].0;
        let duration = num(path(scene, &["scenario", "duration"]));
        assert!(rows[1].0 >= duration, "the rate held over the run");
        let b = body(scene, "Bob");
        assert_eq!(st(b, "kind"), "ball", "a ball joint");
        assert_eq!(st(b, "parent"), "Spindle", "on the spindle");
        let centre = b.get("position").map_or([0.0; 3], v3);
        let sp = s.get("position").map_or([0.0; 3], v3);
        assert!(
            norm(cross(sub(centre, sp), down)) <= 1e-12,
            "the ball's centre on the spindle's axis"
        );
        let rod = v3(path(b, &["com"]));
        let l = norm(rod);
        let turn = body_turn(b);
        let th0 = dot(qrot(turn, rod), down).clamp(-1.0, 1.0).acos();
        let flat: Vec<f64> = match path(b, &["inertia"]) {
            Json::Array(rows) if rows.iter().all(|r| matches!(r, Json::Array(_))) => {
                rows.iter().flat_map(common::nums).collect()
            }
            other => common::nums(other),
        };
        assert_eq!(flat.len(), 9, "a 3x3 inertia");
        let u = scale(1.0 / l, rod);
        let along = |a: [f64; 3]| {
            (0..3)
                .flat_map(|r| (0..3).map(move |k| (r, k)))
                .map(|(r, k)| a[r] * flat[r * 3 + k] * a[k])
                .sum::<f64>()
        };
        // a direction across the rod
        let x = if u[0].abs() < 0.9 {
            [1.0, 0.0, 0.0]
        } else {
            [0.0, 1.0, 0.0]
        };
        let across = cross(u, x);
        let across = scale(1.0 / norm(across), across);
        let across2 = cross(u, across);
        let (i_perp, i_perp2, i_axial) = (along(across), along(across2), along(u));
        assert!(
            (i_perp - i_perp2).abs() <= 1e-12 * i_perp,
            "the bob symmetric about its rod"
        );
        let joints = arr(path(scene, &["tendons", "joints"]));
        let j = joints
            .iter()
            .find(|j| st(j, "body") == "Bob")
            .unwrap_or_else(|| panic!("the ball's damping on its tendons.joints[] entry"));
        Cone {
            w,
            l,
            m: mass(scene, "Bob"),
            g: norm(g),
            i_perp,
            i_axial,
            c: num(path(j, &["damping"])),
            th0,
            duration,
        }
    }

    /// I1 - I3: the moment about an axis across the rod through the ball's
    /// centre, m L^2 + `I_perp`, less the moment about the rod, `I_axial`.
    fn spread(&self) -> f64 {
        self.m * self.l * self.l + self.i_perp - self.i_axial
    }

    /// The cone angle th*: in the frame turning at w the bob's potential is
    /// V(th) = -m g L cos th - w^2 (I1 sin^2 th + I3 cos^2 th) / 2, and V' =
    /// sin th (m g L - w^2 (I1 - I3) cos th) = 0 off the vertical at cos th*
    /// = m g L / (w^2 (I1 - I3)).
    fn angle(&self) -> f64 {
        let cos = self.m * self.g * self.l / (self.w * self.w * self.spread());
        assert!(
            cos < 1.0,
            "w^2 above m g L / (I1 - I3): the bob leaves the vertical"
        );
        cos.acos()
    }

    /// The slowest of the settling's rates: the tilt's, a mode of stiffness
    /// V''(th*) = w^2 (I1 - I3) sin^2 th* on the inertia I1 under the
    /// damping c, decaying at c / (2 I1) while underdamped (else at its slow
    /// root), and the bob's lag about the vertical, of inertia `I_z` = I1
    /// sin^2 th* + I3 cos^2 th*, at c / `I_z`.
    fn settling(&self) -> f64 {
        let th = self.angle();
        let i1 = self.m * self.l * self.l + self.i_perp;
        let k = self.w * self.w * self.spread() * th.sin().powi(2);
        let disc = self.c * self.c - 4.0 * k * i1;
        let tilt = if disc < 0.0 {
            self.c / (2.0 * i1)
        } else {
            (self.c - disc.sqrt()) / (2.0 * i1)
        };
        let iz = i1 * th.sin().powi(2) + self.i_axial * th.cos().powi(2);
        tilt.min(self.c / iz)
    }

    /// Backward Euler's lag of the bob's rate at the step h (rung AC.4, the
    /// owner's ruling 2 of 2026-12-07): a step's momentum difference is the
    /// chord of the bob's turn w h, not its tangent, so the step drags the
    /// com by a share w h / 2 of its centripetal force m w^2 r (r = L sin
    /// th*, the cone's radius), a moment (w h / 2) m w^2 r^2 about the
    /// vertical that the damper holds at a lag of that over c.
    fn rate_lag(&self, h: f64) -> f64 {
        let r = self.l * self.angle().sin();
        (self.w * h / 2.0) * self.m * self.w * self.w * r * r / self.c
    }

    /// The cone angle's lag from [`Cone::rate_lag`]: the cone of a bob
    /// turning at w - dw, cos th = K / (w - dw)^2 (K = m g L / (I1 - I3)), whose angle is
    /// below th* by 2 cot(th*) dw / w to first order.
    fn angle_lag(&self, h: f64) -> f64 {
        let th = self.angle();
        2.0 * th.cos() / th.sin() * self.rate_lag(h) / self.w
    }
}

/// The margin over [`Cone::rate_lag`] and [`Cone::angle_lag`] the conical
/// pendulum's tolerance takes (the owner's ruling 2 of 2026-12-07: "the
/// measured 0.0338 against 0.035 leaving little, so a margin of 2"): the
/// estimate carries the drag's moment about the vertical alone, not its
/// moment about the horizontal (L cos th* times the drag), which also
/// enters the angle at first order.
const CONE_LAG_MARGIN: f64 = 2.0;

// The proposal (the section's head): bodies[] = {"name": "Bob", "kind": "ball", "parent":
// "Spindle", ...} with tendons.joints[] = {"body": "Bob", "damping": c}; refused today naming the
// kind, found "ball" (RED): `bodies[3](Bob).kind: expected a body kind, one of fixed, free, slide,
// hinge, driven, screw; found "ball"` (exit 65; rung AC.1 checked it at 1.18.0's tag).  The ball's
// `point` (goal-v1.19.0's item 2) is left out: it defaults to the body's `position`, here the
// world's origin on the spindle's axis (AC.0's stop flag S3, its first resolution).
/// Q.0's row 40 (rung Q.7), "a conical pendulum on a ball joint":
/// `Spindle` turns about the vertical at w from rest; `Bob`, a small
/// sphere on a ball joint on its axis, its com L below the ball, starts
/// tilted th0 and at rest, and the joint's damping c drags it round until
/// it turns with the spindle on a cone:
///
/// - **the cone angle, cos th* = m g L / (w^2 (I1 - I3))** ([`Cone::angle`]),
///   I1 = m L^2 + `I_perp` and I3 = `I_axial`: a sphere's `I_perp` is its
///   `I_axial`, so I1 - I3 = m L^2 and **cos th* = g / (w^2 L)**, the point
///   mass's (Q.0's 1.11965 rad), read as the angle between the bob's rod
///   and the downward vertical at the run's end;
/// - the bob's rate about the vertical, w: co-rotation, at which the
///   damping's torque, against the rate relative to the spindle, is zero,
///   so the cone is the undamped one.
///
/// Convergence (the owner's ruling 2 of 2026-12-07, which amended the
/// plan's Static: a steady turn is reached at the method's order, so a
/// case whose answer is a steady motion is Convergence; Static is for a
/// rest).  Backward Euler's turn lags the cone at first order in h: a
/// step's momentum difference is the chord of the bob's turn w h, not its
/// tangent, which drags the bob by a share w h / 2 of its centripetal
/// force, and the damper holds that drag at a lag of the rate,
/// [`Cone::rate_lag`] = (w h / 2) m w^2 r^2 / c (r = L sin th*), and so of
/// the angle, [`Cone::angle_lag`] = 2 cot(th*) dw / w, the cone of the
/// slower turn.  Each quantity's tolerance is [`CONE_LAG_MARGIN`] times its
/// lag at the step, the error ratios held within `ORDER_BAND` of 2 by the
/// tier, and the closed form what the sequence converges to.  From the
/// scene's own numbers at its h = 5e-4 s: dw = 0.0342 rad/s, dth = 2.207e-3
/// rad (the guard `the_conical_pendulums_chord_lag_is_its_doc_s` holds the
/// derive to them); rung AC.4's run measured -0.0338 and -2.726e-3 (ratios
/// 2.00): the rate at 0.99 of its estimate, the angle at 1.24 of its (the
/// drag's moment about the horizontal, which the estimate leaves out,
/// entering it too), each inside the margin.  The settling: from th0 the
/// tilt and the lag decay at the slower of [`Cone::settling`]'s rates, and
/// the derive asserts what is left at the run's end, |th0 - th*|
/// e^(-sigma T) for the angle and w e^(-sigma T) for the rate, under a
/// hundredth of the tolerance at the step.
///
/// AC.0's section 8.1 from the scene's own numbers (rung AC.1): w = 45 / 3
/// = 15 rad/s (the angle table's one row), L = |`com`| = 0.1 m, m = 0.05 kg,
/// `I_perp` = `I_axial` = 2e-6 kg m^2, g = 9.81, c = 0.01 N m s, th0 = 2
/// asin(0.479425538604203) = 1.0 rad: **cos th* = g / (w^2 L) = 9.81 /
/// 22.5 = 0.436, th* = 1.1196471717671028 rad**; V''(th*) = w^2 (I1 - I3)
/// sin^2 th* = 0.0911 N m > 0, a minimum; the tilt on I1 = m L^2 + `I_perp`
/// = 5.02e-4 kg m^2 underdamped (c^2 - 4 V'' I1 = -8.30e-5 < 0), decaying
/// at c / (2 I1) = 9.960 /s, the lag about the vertical at c / `I_z` =
/// 24.57 /s, so e^(-9.960 x 3) = 1.05e-13 of the start is left at T = 3 s.
/// Red until a joint of more than one axis ran (`RED`): rung AC.4 (1.19.0)
/// steps the ball and reads its `tendons.joints[].damping`.
struct ConicalPendulum;

impl Case for ConicalPendulum {
    fn name(&self) -> &'static str {
        "conical_pendulum"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Convergence]
    }
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let c = Cone::of(scene);
        let th = c.angle();
        let (tol_th, tol_w) = (
            CONE_LAG_MARGIN * c.angle_lag(h),
            CONE_LAG_MARGIN * c.rate_lag(h),
        );
        let left = (-c.settling() * c.duration).exp();
        assert!(
            (c.th0 - th).abs() * left < tol_th / 100.0 && c.w * left < tol_w / 100.0,
            "settled at the run's end: e^(-sigma T) = {left:e}"
        );
        assert!(
            (c.i_perp - c.i_axial).abs() <= 1e-12 * c.i_perp,
            "a sphere: the cone is the point mass's"
        );
        vec![
            Expected {
                quantity: label(format!(
                    "bob's cone angle, acos(m g L / (w^2 (I1 - I3))) = acos(g / (w^2 L)) for a \
                     sphere, w = {} rad/s, L = {} m (rad)",
                    c.w, c.l
                )),
                value: th,
                tol: tol_th,
            },
            Expected {
                quantity: "bob's rate about the vertical, the spindle's w (rad/s)",
                value: c.w,
                tol: tol_w,
            },
        ]
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let sc = &out.run.scene;
        let down = {
            let g = gravity(sc);
            scale(1.0 / norm(g), g)
        };
        let bob = body_index(sc, "Bob");
        let last = out.run.t.len() - 1;
        let rod = v3(path(body(sc, "Bob"), &["com"]));
        let q = tv::<4>(&out.traj, "Q", last, bob);
        let d = qrot(q, scale(1.0 / norm(rod), rod));
        let w = tv::<3>(&out.traj, "W", last, bob);
        vec![dot(d, down).clamp(-1.0, 1.0).acos(), -dot(w, down)]
    }
}

/// The free drop as its scene lays it: `Part`, a `free` body, hangs from
/// a fixed point on one cord tied at its centre of mass, straight below
/// it, the cord laid with slack s (rung AC.1: the com anywhere in the
/// part's frame, `dropped_part`'s off its origin and the part turned).
struct Drop {
    m: f64,
    /// |g|.
    g: f64,
    ea: f64,
    /// The slack: the drop before the cord takes the part (m).
    s: f64,
    /// The rest length, the route plus the slack (m).
    l0: f64,
}

impl Drop {
    fn of(scene: &Json) -> Drop {
        let b = body(scene, "Part");
        assert_eq!(st(b, "kind"), "free", "a free part");
        // rung AC.1: the com anywhere in the part's frame (`dropped_part`'s off its origin,
        // `free_drop`'s at it), the cord tied there
        let com = b.get("com").map_or([0.0; 3], v3);
        let cab = cable0(scene);
        assert!(
            arr(path(scene, &["tendons", "cables"])).len() == 1,
            "one cord"
        );
        assert!(
            cab.get("damping").is_none() && cab.get("pretension").is_none(),
            "an undamped cord laid slack"
        );
        let nodes = arr(path(cab, &["nodes"]));
        assert_eq!(nodes.len(), 2, "two ends");
        assert_eq!(st(&nodes[1], "body"), "Part", "the cord ends on the part");
        assert!(
            norm(sub(v3(path(&nodes[1], &["point"])), com)) <= 0.0,
            "tied at its centre of mass"
        );
        assert_eq!(
            st(body(scene, st(&nodes[0], "body")), "kind"),
            "fixed",
            "hung from a fixed body"
        );
        let g = gravity(scene);
        let route = sub(node_world(scene, &nodes[1]), node_world(scene, &nodes[0]));
        assert!(
            norm(cross(route, g)) <= 1e-12 * norm(route) && dot(route, g) > 0.0,
            "the part straight below its point"
        );
        let s = num(path(cab, &["slack"]));
        Drop {
            m: mass(scene, "Part"),
            g: norm(g),
            ea: num(path(cab, &["EA"])),
            s,
            l0: norm(route) + s,
        }
    }

    /// The peak stretch x: the part falls s + x and the cord stores EA x^2
    /// / (2 L0), so EA x^2 / (2 L0) - m g x - m g s = 0, its positive root.
    fn peak(&self) -> f64 {
        let (a, b) = (self.ea / (2.0 * self.l0), self.m * self.g);
        (b + (b * b + 4.0 * a * b * self.s).sqrt()) / (2.0 * a)
    }
}

// The proposal (the section's head): bodies[] = {"name": "Part", "kind": "free", ...}; refused today
// naming the kind, found "free" (RED).
/// Q.0's row 42 (rung Q.7), "a part dropped onto a cord": `Part`, a free
/// body of mass m, hangs on a cord (`EA`, laid with slack s, so its rest
/// length L0 is its route plus s) tied at its centre of mass, and falls
/// from rest: it drops s free, then the cord catches it.  No damping, no
/// turn (the cord pulls through the centre of mass), so energy holds from
/// the release to the lowest point:
///
/// - **the peak stretch x, the positive root of EA x^2 / (2 L0) = m g (s +
///   x)** (Q.0's 0.0043736 m), read as the cord's largest length less its
///   rest length;
/// - **the peak tension EA x / L0** (Q.0's 10.934 N), read as its largest
///   tension.
///
/// Convergence.  Backward Euler is behind on both, by first-order terms
/// (the tolerance twice their sum): the fall, whose speed it integrates
/// exactly but whose place it gets ahead by g h t / 2, takes the cord at
/// `v_c`^2 short by g h `v_c`, a share m g h `v_c` / 2 of the energy, A short by
/// that over k A (k = EA / L0, A = x - m g / k the catch's amplitude about
/// its rest); and the catch, an undamped mode of rate W = sqrt(k / m) that
/// backward Euler decays at h W^2 / 2, over at most half its period, pi /
/// W, A short by at most A h W pi / 2.  The peak is read at the frames,
/// spaced dt = max(1 / rate, h) (a frame a step at the scene's own step,
/// the output rate 1 / h; one each step at the tier's h / 2 and h / 4,
/// whose rate is unchanged), so a frame lies within dt / 2 of the peak
/// and misses it by at most A W^2 dt^2 / 8, added to the lag (rung Q.8:
/// Q.7's verify, minor note 1, the derive asserting rate h = 1 would fail
/// at the tier's halved steps).  A slide in place of the
/// free body (the proposal taken out, rung Q.7's probe) gave the peak
/// tension 10.796, 10.865 and 10.899 N at h, h / 2 and h / 4, the derive's
/// 10.934 less 0.138, 0.069 and 0.035: first order, inside the tolerance.
/// Red until a joint of more than one axis ran (`RED`): rung AC.4 (1.19.0)
/// steps the free body, and the run's 4.318e-3, 4.346e-3 and 4.360e-3 m and
/// 10.796, 10.865 and 10.899 N at h, h / 2 and h / 4 are Q.0's above.
struct FreeDrop;

impl FreeDrop {
    /// The leading error of the peak stretch at the step h (the case's doc).
    fn lag(d: &Drop, h: f64) -> f64 {
        let k = d.ea / d.l0;
        let amp = d.peak() - d.m * d.g / k;
        let v_c = (2.0 * d.g * d.s).sqrt();
        let fall = d.m * d.g * h * v_c / (2.0 * k * amp);
        let catch = amp * h * (k / d.m).sqrt() * PI / 2.0;
        fall + catch
    }

    /// The most the frames, spaced dt, miss the peak stretch by (the
    /// case's doc): the catch is A cos(W t) about its rest near the peak,
    /// a frame within dt / 2 of it, short by A W^2 (dt / 2)^2 / 2.
    fn sampled(d: &Drop, dt: f64) -> f64 {
        let k = d.ea / d.l0;
        let amp = d.peak() - d.m * d.g / k;
        amp * (k / d.m) * dt * dt / 8.0
    }
}

impl Case for FreeDrop {
    fn name(&self) -> &'static str {
        "free_drop"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Convergence]
    }
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let d = Drop::of(scene);
        let rate = num(path(scene, &["scenario", "output_rate"]));
        let x = d.peak();
        let tol = 2.0 * (Self::lag(&d, h) + Self::sampled(&d, (1.0 / rate).max(h)));
        vec![
            Expected {
                quantity: label(format!(
                    "part's peak stretch of its cord, the root of EA x^2 / (2 L0) = m g (s + x), \
                     EA = {} N, L0 = {:.6} m, s = {} m, m = {} kg (m)",
                    d.ea, d.l0, d.s, d.m
                )),
                value: x,
                tol,
            },
            Expected {
                quantity: "cord's peak tension, EA x / L0 (N)",
                value: d.ea * x / d.l0,
                tol: d.ea * tol / d.l0,
            },
        ]
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let seg = out.run.idx(
            "segments",
            &format!("{}:0", st(cable0(&out.run.scene), "name")),
        );
        let (length, rest, tension) = (
            out.run.a("length").col(seg),
            out.run.a("rest").col(seg),
            out.run.a("tension").col(seg),
        );
        let stretch = length
            .iter()
            .zip(&rest)
            .map(|(l, r)| l - r)
            .fold(f64::NEG_INFINITY, f64::max);
        vec![
            stretch,
            tension.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        ]
    }
}

// rung AC.1 (1.19.0): the dropped part, goal-v1.19.0's item 3's third case, on RED.  The proposal
// is `free_drop`'s (the section's head): bodies[] = {"name": "Part", "kind": "free", ...}, refused
// naming the kind: until rung AC.2 by the reader (`bodies[1](Part).kind: expected a tier-1 joint
// in the tendon mode: slide, hinge, driven or fixed; found "free"`), since by `Model::new`
// (`bodies[1](Part).kind: expected a joint the tendon mode steps (slide, hinge, driven, screw or
// fixed): it reads a free body, of 6 coordinates (x, y, z, rx, ry, rz), but has no step for them
// yet; found "free"`), exit 65 both.  Rung AC.4 (1.19.0) steps the free body: the case and
// `free_drop` left `RED`.

/// The prefix of [`DroppedPart`]'s spin quantity, which
/// [`Case::step_free_quantity`] knows it by.
const DROPPED_SPIN: &str = "part's largest spin";

/// Goal-v1.19.0's item 3 (rung AC.1), "the dropped part caught by a cord":
/// [`FreeDrop`]'s catch on a part whose centre of mass is off its origin
/// (`com`) and which is released turned (its `quaternion` a third of a turn
/// about (1, 1, 1)), the cord tied at the com (its node's point the `com`,
/// in the part's frame), so the free body's six coordinates, its travel and
/// its turn, each enter: a cord's column taken at the body's origin, or its
/// point read in the world frame, pulls off the com and spins the part.
/// AC.0's section 8.3, from the scene's own numbers (m = 0.12 kg, `EA` = 500
/// N, s = 0.02 m, the com 0.18 m below the frame's point, so L0 = 0.18 +
/// 0.02 = 0.20 m, a = `EA` / (2 L0) = 1250 N/m, g = 9.81):
///
/// - **the peak stretch x = (m g + sqrt((m g)^2 + 4 a m g s)) / (2 a) =
///   0.004836304145990857 m**, the root of `EA` x^2 / (2 L0) = m g (s + x)
///   ([`Drop::peak`]);
/// - **the peak tension `EA` x / L0 = 12.090760364977143 N**;
/// - **the part's spin, zero** (the plan's "with the spin as a quantity"):
///   the cord pulls through the com and gravity acts there, so no moment
///   acts and the turn, at rest at the release, stays at rest; read as the
///   largest |`W`| over the run.
///
/// Convergence, as [`FreeDrop`]: the stretch and the tension behind by
/// backward Euler's first-order lag ([`FreeDrop::lag`], here the fall's m g
/// h `v_c` / (2 k A) plus the catch's A h W pi / 2, k = `EA` / L0 = 2500
/// N/m, `v_c` = sqrt(2 g s) = 0.62642 m/s, A = x - m g / k = 0.0043654 m, W
/// = sqrt(k / m) = 144.34 rad/s: 1.02e-4 m at h = 1e-4 s) plus the frames'
/// miss ([`FreeDrop::sampled`], 1.1e-7 m), the tolerance twice their sum.
/// The spin is step-free ([`Case::step_free_quantity`]): it is zero at
/// every step, its error the solve's, a residual moment of at most
/// `newton_tol` (N m) on the turn's rows each step, so |w| <= `newton_tol`
/// T / `I_min` over the run (1e-8 x 0.15 / 1e-5 = 1.5e-4 rad/s at the
/// default `newton_tol`, `I_min` the smallest of the part's principal
/// moments), where a cord's pull of m g off the com by a share of its 0.02
/// m would spin it at radians a second within the drop.  Red until a joint
/// of more than one axis ran (`RED`): rung AC.4 (1.19.0) steps the free body,
/// its stretch 4.780e-3, 4.808e-3 and 4.822e-3 m at h, h / 2 and h / 4
/// against the root's 4.836e-3 (error ratios 1.986 and 1.992, inside
/// `ORDER_BAND`), its spin 0 at each.
struct DroppedPart;

impl DroppedPart {
    /// The part's smallest principal moment: its inertia is written
    /// diagonal in its frame (asserted), so the smallest diagonal entry.
    fn i_min(scene: &Json) -> f64 {
        let rows: Vec<Vec<f64>> = arr(path(body(scene, "Part"), &["inertia"]))
            .iter()
            .map(common::nums)
            .collect();
        assert!(
            rows.len() == 3
                && (0..3).all(|r| rows[r].len() == 3
                    && (0..3).all(|k| r == k || rows[r][k] == 0.0)
                    && rows[r][r] > 0.0),
            "the part's inertia diagonal in its frame"
        );
        (0..3).map(|r| rows[r][r]).fold(f64::INFINITY, f64::min)
    }
}

impl Case for DroppedPart {
    fn name(&self) -> &'static str {
        "dropped_part"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Convergence]
    }
    fn step_free_quantity(&self, quantity: &str) -> bool {
        quantity.starts_with(DROPPED_SPIN)
    }
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let mut out = FreeDrop.derive(scene, h);
        let duration = num(path(scene, &["scenario", "duration"]));
        out.push(Expected {
            quantity: label(format!(
                "{DROPPED_SPIN}, zero: the cord at its com, newton_tol T / I_min (rad/s)"
            )),
            value: 0.0,
            tol: newton_tol_of(scene) * duration / Self::i_min(scene),
        });
        out
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let mut got = FreeDrop.read(out);
        let part = body_index(&out.run.scene, "Part");
        got.push(
            (0..out.run.t.len())
                .map(|i| norm(tv::<3>(&out.traj, "W", i, part)))
                .fold(0.0, f64::max),
        );
        got
    }
}

// -- a force law (rung Q.7, 1.11.0: red, each case waiting for the force law; rung AD.1, 1.20.0:
// rewritten into goal-v1.20.0's fields on AD.0-derive's sections 3 and 4, the bumper added) -----

// The fields (goal-v1.20.0's items 1 and 2 under the owner's rulings 1 to 4, 7 and 9 of the planning
// session; Q.7's proposal of 1.11.0, whose magnet's `axis` and gap `force` table rulings 4 (a) and
// 2 (a) retired):
//
//   "tendons": {"forces": [{"kind": "magnet", "name": N, "body_a": A, "point_a": pa,
//                           "body_b": B, "point_b": pb, "F0": F0, "g0": g0},
//                          (or "table": [[gap, F], ...] in place of F0 and g0, never both)
//                          {"kind": "damper", ..., "damping": c},
//                          {"kind": "bumper", ..., "stiffness": k, "damping": c,
//                           "rest_length": L0 (or "preload": p)}]}
//
// - every kind is a force along the line between `point_a` on `body_a` and `point_b` on `body_b`
//   (each in its body's frame, as a spring's), equal and opposite on the two (Drake's
//   `LinearSpringDamper`, a two-point element), its value P a law of the line's length L and its
//   rate (the spring's discrete (L - L_c) / h), read as the spring's is: P > 0 pulls the two points
//   together (`docs/model.md`, "Springs");
// - a `magnet` pulls F(g) at the gap g = L (ruling 4 (a)): F0 (g0 / (g0 + g))^2, a pot magnet's
//   pull against its gap, so F0 is the pull with the two points together and g0 the gap at which
//   it falls to a quarter (AD.0-derive's R1), or its `table` of (gap, force) rows from gap 0, read
//   piecewise linearly (Simscape's lookup-table force) and ending at force 0 (ruling 2 (a)); a
//   holding force is F at the seat's gap;
// - a `damper` pulls c dL/dt, c > 0 and no stiffness (ruling 3 (a)): it resists the line's
//   opening and its closing (Modelica's `Damper`);
// - a `bumper` pushes k (L0 - L) - c dL/dt while L < L0, held at zero where that would pull, and
//   nothing while L >= L0 (ruling 7 (a), Modelica's `ElastoGap`): P = min(0, k (L - L0) + c dL/dt)
//   while compressed, the spring's law gated on compression and clamped;
// - its outputs (Q.7's proposal, which rung AD.4 may rename; [`law_force`] is the one place that
//   reads them): tendon.npz `force_law` (F x forces, N, P as above), its columns named in
//   `meta.forces`.
//
// Until rung AD.2 the tendons section refused `forces` by name (`tendons.forces: expected one of
// tendons section's fields: ...`, exit 65); since AD.2 the reader takes it and the model refuses a
// force law by name (`tendons.forces: expected no force law: ...`, exit 65): that refusal is what
// `RED` expected of each case below, until the step had the law.  Since rung AD.3 the step has the
// magnet's and the damper's, and the model refuses a bumper alone (`tendons.forces: expected no
// bumper: ...`), what `RED` expects of `bumper_settle` until rung AD.4.

/// The scene's force law of `kind` (the section's head), the only one.
fn force_law<'a>(scene: &'a Json, kind: &str) -> &'a Json {
    let forces = arr(path(scene, &["tendons", "forces"]));
    assert_eq!(forces.len(), 1, "one force law");
    assert_eq!(st(&forces[0], "kind"), kind, "a {kind}");
    &forces[0]
}

/// A force law's two ends in the world at the lay, (`point_a`, `point_b`).
fn law_ends(scene: &Json, law: &Json) -> ([f64; 3], [f64; 3]) {
    (
        node_world(scene, &json_point(law, "body_a", "point_a")),
        node_world(scene, &json_point(law, "body_b", "point_b")),
    )
}

/// A magnet's pull at the gap `g` (the section's head, ruling 2 (a)): its
/// closed form F0 (g0 / (g0 + g))^2, or its table read piecewise linearly
/// and 0 past its last row; the one or the other, never both, a table from
/// gap 0 with its gaps increasing, its forces at or above zero and its last
/// force 0 (so the pull meets the zero beyond it: AD.0-derive's section
/// 3.1, the potential C1).
fn magnet_pull(law: &Json, g: f64) -> f64 {
    match (law.get("F0"), law.get("table")) {
        (Some(f0), None) => {
            let (f0, g0) = (num(f0), num(path(law, &["g0"])));
            assert!(f0 > 0.0 && g0 > 0.0, "a magnet's F0 > 0 (N) and g0 > 0 (m)");
            f0 * (g0 / (g0 + g)).powi(2)
        }
        (None, Some(t)) => {
            let rows: Vec<Vec<f64>> = arr(t).iter().map(common::nums).collect();
            assert!(
                rows.len() >= 2
                    && rows[0][0].abs() <= 0.0
                    && rows[rows.len() - 1][1].abs() <= 0.0
                    && rows.iter().all(|r| r[1] >= 0.0)
                    && rows.windows(2).all(|w| w[1][0] > w[0][0]),
                "a magnet's table: gaps from 0 increasing, forces >= 0, the last 0"
            );
            rows.windows(2).find(|w| g <= w[1][0]).map_or(0.0, |w| {
                w[0][1] + (w[1][1] - w[0][1]) * (g - w[0][0]) / (w[1][0] - w[0][0])
            })
        }
        _ => panic!("a magnet's F0 and g0, or its table, one of the two"),
    }
}

/// A magnet's slope dF/dg at the gap `g` (N/m, never positive): its
/// closed form's -2 F / (g0 + g), or its table's piece's (the piece ending at
/// or past `g`, as [`magnet_pull`] reads it; 0 past the last row).
fn magnet_slope(law: &Json, g: f64) -> f64 {
    match law.get("table") {
        None => -2.0 * magnet_pull(law, g) / (num(path(law, &["g0"])) + g),
        Some(t) => {
            let rows: Vec<Vec<f64>> = arr(t).iter().map(common::nums).collect();
            rows.windows(2)
                .find(|w| g <= w[1][0])
                .map_or(0.0, |w| (w[1][1] - w[0][1]) / (w[1][0] - w[0][0]))
        }
    }
}

/// A force law's force at every frame: tendon.npz's `force_law` (the
/// section's head: Q.7's proposal, which rung AD.4 may rename, this the one
/// place that reads it), its column the law's place in `meta.forces`; the
/// spring's sign, P > 0 a pull.
fn law_force(out: &Out, name: &str) -> Vec<f64> {
    let Some(a) = out.run.arrays.get("force_law") else {
        panic!("tendon.npz has no force_law")
    };
    a.col(out.run.idx("forces", name))
}

/// Q.0's row 43 (rung Q.7; rung AD.1 rewrote it on AD.0-derive's section
/// 4.1, the owner's rulings 2 (a) and 4 (a)), "a magnetic catch": `Door`, a
/// slide seated against `Frame` by a stop, is held shut by a magnet from
/// its back to a plate behind the seat, so seated its gap is the cover `L_s`
/// between them (the line from the plate to the door along the opening:
/// the gap is `L_s` + q as the door opens by q); a load pulls the door open,
/// ramping from zero at the rate r:
///
/// - **the holding force `F(L_s)`**, the magnet's pull at the seat's gap
///   (the scene's F0 = 12.5 N, g0 = 0.004 m, `L_s` = 0.001 m: 12.5 (0.004 /
///   0.005)^2 = 8 N), read as the load at the frame the door leaves its
///   seat ([`onset`]);
/// - the release time, `F(L_s)` / r (8 / 4 = 2 s), at which the load meets it;
/// - the seat's reaction at half that time, `F(L_s)` / 2 (4 N): the magnet's
///   pull less the load's, which the stop carries while the door stays shut.
///
/// Gravity is across the slide and the law depends on L alone, so the
/// moved run is the run.  Static.  Tolerances: the ramp's step over one
/// frame on the onset (and its time over r), besides `newton_tol`.
///
/// Rung AD.3 (the step runs the magnet).  The onset is read where the door
/// has moved past [`REST`], as the detent's carriage's is (rung Y.5): past
/// the release the door leaves its seat under the ramp's excess r t' alone
/// at first (the magnet's falling pull adds |F'| x, under 4e-9 N while x <=
/// `REST`), so it moves `REST` in (6 m `REST` / r)^(1/3), a lag of that
/// times r in the load, held under a tenth of the onset's tolerance (the
/// derive asserts it).  Read past [`ONSET`] instead, the lag is the
/// runaway's: the door's gap opens as e^(omega t'), omega = sqrt(|F'(`L_s`)| /
/// m) (179 rad/s here, |F'| = 2 F / (g0 + `L_s`) = 3200 N/m), and reaches a
/// micrometre 4.5 ms past the release (the first run's read, 18 mN over
/// the hold against a tolerance of 4 mN).
///
/// The step (rung AD.3, the energy walk): the runaway is an unstable mode,
/// whose growth backward Euler overstates by a share h omega / 2 of its
/// rate (1 / (1 - h omega) a step), so by the time the gap has opened to the
/// law's own scale l = 2 F / |F'| (g0 + `L_s`) the run at h is ahead of the run
/// at h / 2 by about h omega times the runaway's omega t*, omega t* = ln(2 m
/// omega^3 l / r) (the ramp-driven start (r / (2 m omega^3)) e^(omega t')
/// grown to l).  That is the second-order term's share D h / C of the
/// balance, and the walk's bound holds it within [`ORDER_BAND`]
/// (`docs/model.md`, "The energy balance"; the magnet's gain, AD.0-derive's
/// finding F1, and the door's kinetic loss nearly cancel on the mode, which
/// leaves C small).  The scene's step, 0.125 ms, makes h omega omega t* =
/// 0.163; at 0.5 ms (AD.1's) it was 0.65, and the walk measured R / B(h) at
/// 0.245 against [`RHO`] = 0.125 at t = 2.033 s, every frame's R shrinking
/// fourfold a halving (no step-free part: the magnet's energy is booked
/// whole).  The measured D h / C (2 R / B(h), at its worst frame) at 0.5,
/// 0.25 and 0.125 ms was 0.49, 0.26 and 0.13 against the estimate's 0.65,
/// 0.33 and 0.16: the estimate is the larger at each, and the derive asserts
/// it within [`ORDER_BAND`] (at 0.125 ms the walk's R / B(h) is at most
/// 0.066 against [`RHO`]).  Past the onset the pull falls under half of F0 (`magnet_release`, the owner's
/// ruling 6 (a)) at the gap g0 (sqrt 2 - 1), 1.657 mm: rung AD.4's event,
/// not held here.  Red until a force law ran (`RED`); rung AD.3 ran the
/// magnet and took it off.
struct MagnetLatch;

impl MagnetLatch {
    /// (`F(L_s)`, the load's rate r): the magnet's pull at the seat's gap, the
    /// load's table from 0.
    fn setting(scene: &Json) -> (f64, f64) {
        let law = force_law(scene, "magnet");
        assert_eq!(st(law, "body_a"), "Door", "the magnet's pull on the door");
        let (a, b) = law_ends(scene, law);
        let line = sub(a, b);
        let seat = norm(line);
        let opening = axis_of(scene, "Door");
        assert!(
            seat > 0.0 && (dot(line, opening) / seat - 1.0).abs() <= 1e-12,
            "the gap opens along the door's slide, from a cover above zero"
        );
        let stop = arr(path(scene, &["scenario", "stops"]));
        assert_eq!(stop.len(), 1, "one seat");
        let loads = arr(path(scene, &["scenario", "loads"]));
        assert_eq!(loads.len(), 1, "one pull");
        let f: Vec<Vec<f64>> = arr(path(&loads[0], &["force"]))
            .iter()
            .map(common::nums)
            .collect();
        assert!(
            f.len() == 2 && f[0].iter().all(|x| x.abs() <= 0.0),
            "the pull ramps from 0 at 0"
        );
        let along = dot([f[1][1], f[1][2], f[1][3]], opening);
        assert!(
            (along - norm([f[1][1], f[1][2], f[1][3]])).abs() <= 1e-12 * along,
            "the pull along the opening"
        );
        assert!(
            dot(gravity(scene), opening).abs() <= 1e-12 * norm(gravity(scene)),
            "gravity across the slide"
        );
        (magnet_pull(law, seat), along / f[1][0])
    }
}

impl Case for MagnetLatch {
    fn name(&self) -> &'static str {
        "magnet_latch"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Static]
    }
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let (hold, rate) = Self::setting(scene);
        let tol = newton_tol_of(scene);
        let frame = 1.0 / num(path(scene, &["scenario", "output_rate"]));
        assert!(
            hold / rate < num(path(scene, &["scenario", "duration"])),
            "the pull passes the hold within the run"
        );
        // the onset's read past REST (the doc): its lag under a tenth of the onset's tolerance
        let m = mass(scene, "Door");
        let lag = (6.0 * m * REST / rate).cbrt() * rate;
        assert!(
            lag <= 0.1 * (rate * frame + tol),
            "magnet_latch: the rest read's lag {lag:e} N within a tenth of the onset's tolerance"
        );
        // the runaway resolved by the step (the doc): h omega omega t* within ORDER_BAND
        let law = force_law(scene, "magnet");
        let (a, b) = law_ends(scene, law);
        let seat = norm(sub(a, b));
        let stiff = -magnet_slope(law, seat);
        if stiff > 0.0 {
            let omega = (stiff / m).sqrt();
            let scale = 2.0 * hold / stiff;
            let runaway = (2.0 * m * omega.powi(3) * scale / rate).ln();
            assert!(
                h * omega * runaway <= ORDER_BAND,
                "magnet_latch: the step {h} s leaves the runaway's second-order share h omega \
                 omega t* = {} (omega = {omega} rad/s, omega t* = {runaway}) over {ORDER_BAND}",
                h * omega * runaway
            );
        }
        vec![
            Expected {
                quantity: "magnet's holding force, its pull at the seat's gap F(L_s) (N; the load \
                           at the door's onset)",
                value: hold,
                tol: rate * frame + tol,
            },
            Expected {
                quantity: label(format!(
                    "door's release time, F(L_s) / r, r = {rate} N/s (s)"
                )),
                value: hold / rate,
                tol: frame + tol / rate,
            },
            Expected {
                quantity: "seat's reaction at half the release time, F(L_s) / 2 (N; stop_force)",
                value: hold / 2.0,
                tol,
            },
        ]
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let (hold, rate) = Self::setting(&out.run.scene);
        let t = &out.run.t;
        let x = out.run.dof("q", "Door");
        let onset_load = onset_past(&x, REST, |k| rate * t[k]);
        let i = frame_at(out, hold / rate / 2.0);
        vec![
            onset_load,
            onset_load / rate,
            out.run.a("stop_force").col(0)[i].abs(),
        ]
    }
}

// The proposal (the section's head): tendons.forces[] = {"kind": "damper", "body_a": "Part",
// "body_b": "Frame", "damping": c}; refused naming tendons.forces (RED: by the reader until rung
// AD.2, by the model since).
/// Q.0's row 44 (rung Q.7), "a part falling against an air damper":
/// `Part`, a slide down along gravity, of mass m, falls from rest against
/// a linear damper c along its slide: m v' = m g - c v, so v(t) = `v_t` (1 -
/// e^(-t / tau)), tau = m / c:
///
/// - **the terminal speed `v_t` = m g / c**, read at the run's end;
/// - the speed at t = tau, `v_t` (1 - 1 / e), read at that frame.
///
/// Convergence.  Backward Euler takes `v_n` = `v_t` (1 - (1 + h / tau)^-n),
/// behind the exact by `v_t` e^(-t / tau) t h / (2 tau^2) to first order: at
/// tau, `v_t` h / (2 e tau), the tolerance twice it (its D h / C = (h / tau)
/// (t / (4 tau) - 2 / 3), -(5 / 12) h / tau at tau, -0.0021 at the scene's h:
/// AD.0-derive's section 4.2).  At the end, T, the derive asserts `v_t` (1 +
/// h / tau)^(-T / h), the transient left, under a tenth of `newton_tol`
/// (settled), so the terminal speed's error is the solve's, not the step's
/// (rung AD.1, AD.0-derive's finding F2): a step-free quantity
/// ([`Case::step_free_quantity`]), its tolerance the solve's, a force
/// residual of `newton_tol` leaving the settled speed off by `newton_tol` /
/// c (the steady state's dv / dF = 1 / c), plus the transient left (rung
/// AD.1, AD.0's verify's minor note 6: `newton_tol` alone, 1e-8 m/s, was
/// under that bound, 2e-8 m/s at c = 0.5 N s/m).  Red until a force law
/// ran (`RED`); rung AD.3 ran the damper and took it off.
struct DamperTerminal;

impl DamperTerminal {
    /// The terminal speed's quantity's head, what
    /// [`Case::step_free_quantity`] knows it by.
    const TERMINAL: &'static str = "part's terminal speed";

    /// (m, |g|, c, tau = m / c, `v_t` = m g / c).
    fn setting(scene: &Json) -> (f64, f64, f64, f64, f64) {
        let law = force_law(scene, "damper");
        assert_eq!(st(law, "body_a"), "Part", "the damper on the part");
        let g = gravity(scene);
        let down = axis_of(scene, "Part");
        assert!(
            (dot(down, g) / norm(g) - 1.0).abs() <= 1e-12,
            "the part's slide along gravity"
        );
        let line = sub(
            node_world(scene, &json_point(law, "body_a", "point_a")),
            node_world(scene, &json_point(law, "body_b", "point_b")),
        );
        assert!(
            norm(cross(line, down)) <= 1e-12 * norm(line),
            "the damper's line along the slide"
        );
        let (m, c) = (mass(scene, "Part"), num(path(law, &["damping"])));
        (m, norm(g), c, m / c, m * norm(g) / c)
    }
}

/// A force law's end (`body_x`, `point_x`) as a node, for [`node_world`].
fn json_point(law: &Json, body_key: &str, point_key: &str) -> Json {
    Json::Object(vec![
        ("body".to_string(), path(law, &[body_key]).clone()),
        ("point".to_string(), path(law, &[point_key]).clone()),
    ])
}

impl Case for DamperTerminal {
    fn name(&self) -> &'static str {
        "damper_terminal"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Convergence]
    }
    fn step_free_quantity(&self, quantity: &str) -> bool {
        quantity.starts_with(Self::TERMINAL)
    }
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let (m, g, c, tau, v_t) = Self::setting(scene);
        let tol = newton_tol_of(scene);
        let duration = num(path(scene, &["scenario", "duration"]));
        let left = v_t * (1.0 + h / tau).powf(-duration / h);
        assert!(
            left < tol / 10.0,
            "settled at the run's end: {left:e} m/s left"
        );
        vec![
            Expected {
                quantity: label(format!(
                    "{}, m g / c, m = {m} kg, g = {g} m/s^2, c = {c} N s/m (m/s)",
                    Self::TERMINAL
                )),
                value: v_t,
                tol: tol / c + left,
            },
            Expected {
                quantity: label(format!(
                    "part's speed at tau = m / c = {tau} s, v_t (1 - 1 / e) (m/s)"
                )),
                value: v_t * (1.0 - (-1.0_f64).exp()),
                tol: v_t * h / (tau * 1.0_f64.exp()),
            },
        ]
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let (.., tau, _) = Self::setting(&out.run.scene);
        let v = out.run.dof("v", "Part");
        vec![v[v.len() - 1], v[frame_at(out, tau)]]
    }
}

// The fields (the section's head): tendons.forces[] = {"kind": "bumper", "body_a": "Part",
// "body_b": "Frame", "stiffness": k, "damping": c, "rest_length": L0}; refused naming
// tendons.forces (RED: by the reader until rung AD.2, by the model since).
/// Rung AD.1 (goal-v1.20.0's third case, the owner's ruling 9;
/// AD.0-derive's section 4.3), "a lid dropped onto a rubber bumper":
/// `Part`, a slide down along gravity of mass m, falls from rest through
/// the drop d = `L_lay` - L0 onto a bumper of stiffness k and damping c (its
/// line along the slide, from a plate on `Frame` below up to the part),
/// strikes it at `t_s` = sqrt(2 d / g) at v0 = g `t_s` and settles on it:
/// after the strike the compression x = L0 - L obeys m x'' = m g - k x - c
/// x' from x = 0, x' = v0, so it settles at `x_s` = m g / k, carrying m g.
///
/// The scene's c is 2 m omega, omega = sqrt(k / m), critical damping
/// (asserted), so x(t) = `x_s` + e^(-omega t) (A + B t), A = -`x_s`, B = v0 -
/// omega `x_s`, and the push k x + c x' = k `x_s` (1 + e^-u (1 + 2 beta -
/// beta u)), u = omega t, beta = v0 / (omega `x_s`) - 1 (c / k = 2 / omega
/// gives the bracket).  For beta > 0 the bracket's e^-u (1 + 2 beta - beta
/// u) is least at u = 3 + 1 / beta, where it is -beta e^(-3 - 1 / beta), so
/// the least push is k `x_s` (1 - beta e^(-3 - 1 / beta)), above zero while
/// beta e^(-3 - 1 / beta) < 1 (asserted: the scene's beta = 0.42784 gives
/// 0.0020574, a least push of 0.978982 N); for -1 <= beta <= 0 it is above
/// zero without condition.  And x / `x_s` = 1 - e^-u (1 - beta u) >= 1 -
/// e^-u (1 + u) > 0 for u > 0, beta >= -1: once struck the bumper never
/// opens, and its clamp (the owner's ruling 7 (a): it never pulls) never
/// acts, so the settle is rebound-free.  Held:
///
/// - the part's drop at `t_1`, the last frame at or before `t_s` / 2: free
///   fall, g `t_1`^2 / 2.  Backward Euler's `v_n` = g n h makes it `x_n` = g
///   t^2 / 2 + g h t / 2 exactly (the frame interval a whole number of
///   steps, asserted), so its error is g h `t_1` / 2, first order with D =
///   0, the ratio 2 to the rounding; the tolerance twice it;
/// - **the bumper's force at rest, m g** (its push, -P at the run's end),
///   step-free ([`Case::step_free_quantity`]);
/// - its compression at rest, m g / k (the part's place at the end less
///   the drop), step-free;
/// - the frames after the strike (the first frame it pushes) at which it
///   does not push, open or held at zero by its clamp: none, the proof
///   above read from the run, step-free.
///
/// The settle: backward Euler maps the double root -omega to (1 + h
/// omega)^-1 a step, so what is left of the transient at the end is
/// bounded by (1 + n) (1 + h omega)^-n, n the steps after the strike,
/// times the push's scale k `x_s` + (k / omega + c) v0, asserted under a
/// tenth of `newton_tol` (about 1e-17 N at the scene's h): each tolerance
/// at rest is the solve's, `newton_tol` (over k for the compression), plus
/// that.  The strike time is in the derivation, not a row: the strike's
/// step is engaged whole, so its damping impulse misses by c v0 h (1 -
/// phi), phi the strike's phase in its step, a first-order error whose
/// coefficient jumps with h (c h / m = 0.1 at the scene's h), whose ratio
/// is not 2; `bumper_strike`'s time is rung AD.4's event.  Energy: the
/// bumper's elastic k min(0, L - L0)^2 / 2 is convex and C1, so the walk
/// holds it as the springs', and its damping, c dL^2 / h a step while
/// unclamped, is booked in `damp` (AD.0-derive's section 3.3).  Red until a
/// force law runs (`RED`).
struct BumperSettle;

impl BumperSettle {
    /// The drop's quantity's head: the one row [`Case::step_free_quantity`]
    /// does not know (first order).
    const DROP: &'static str = "part's drop at t_1";

    /// (m, |g|, k, c, the drop d = `L_lay` - L0, the bumper's name).
    fn setting(scene: &Json) -> (f64, f64, f64, f64, f64, String) {
        let law = force_law(scene, "bumper");
        assert_eq!(st(law, "body_a"), "Part", "the bumper under the part");
        let grav = gravity(scene);
        let down = axis_of(scene, "Part");
        assert!(
            (dot(down, grav) / norm(grav) - 1.0).abs() <= 1e-12,
            "the part's slide along gravity"
        );
        let (end_a, end_b) = law_ends(scene, law);
        let line = sub(end_a, end_b);
        let lay = norm(line);
        assert!(
            (dot(line, down) / lay + 1.0).abs() <= 1e-12,
            "the bumper's line up the slide, from below the part: the fall closes it"
        );
        assert!(
            law.get("preload").is_none(),
            "the bumper laid at its rest length"
        );
        let (k, c, l0) = (
            num(path(law, &["stiffness"])),
            num(path(law, &["damping"])),
            num(path(law, &["rest_length"])),
        );
        assert!(lay > l0, "the bumper laid open, the drop above zero");
        (
            mass(scene, "Part"),
            norm(grav),
            k,
            c,
            lay - l0,
            st(law, "name").to_string(),
        )
    }

    /// `t_1`, the last frame at or before half the strike time `t_s` =
    /// sqrt(2 d / g).
    fn t1(scene: &Json, g: f64, d: f64) -> f64 {
        let rate = num(path(scene, &["scenario", "output_rate"]));
        ((2.0 * d / g).sqrt() / 2.0 * rate).floor() / rate
    }
}

impl Case for BumperSettle {
    fn name(&self) -> &'static str {
        "bumper_settle"
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Convergence, Tier::Energy]
    }
    fn dissipations(&self) -> &'static [&'static str] {
        &["damp"]
    }
    fn step_free_quantity(&self, quantity: &str) -> bool {
        !quantity.starts_with(Self::DROP)
    }
    fn derive(&self, scene: &Json, h: f64) -> Vec<Expected> {
        let (m, g, k, damping, drop, _) = Self::setting(scene);
        let tol = newton_tol_of(scene);
        let omega = (k / m).sqrt();
        assert!(
            (damping - 2.0 * m * omega).abs() <= 1e-12 * damping,
            "bumper_settle: critically damped, c = 2 m sqrt(k / m) = {}, not {damping}",
            2.0 * m * omega
        );
        let t_s = (2.0 * drop / g).sqrt();
        let v0 = g * t_s;
        let x_s = m * g / k;
        let beta = v0 / (omega * x_s) - 1.0;
        let dip = if beta > 0.0 {
            beta * (-3.0 - 1.0 / beta).exp()
        } else {
            0.0
        };
        assert!(
            beta >= -1.0 && dip < 1.0,
            "bumper_settle: the clamp would act (beta = {beta}, beta e^(-3 - 1/beta) = {dip})"
        );
        // the frames end on step ends, so t_1's place is backward Euler's at a step
        let per = 1.0 / (num(path(scene, &["scenario", "output_rate"])) * h);
        assert!(
            (per - per.round()).abs() <= 1e-9 * per,
            "bumper_settle: the frame interval is {per} steps of {h} s, not a whole number"
        );
        let t1 = Self::t1(scene, g, drop);
        assert!(
            t1 > 0.0 && g * t1 * (t1 + h) / 2.0 < drop,
            "bumper_settle: t_1 = {t1} s, a frame of the fall before the strike at {t_s} s"
        );
        let duration = num(path(scene, &["scenario", "duration"]));
        let steps = (duration - t_s) / h;
        let left =
            (k * x_s + (k / omega + damping) * v0) * (1.0 + steps) * (1.0 + h * omega).powf(-steps);
        assert!(
            left < tol / 10.0,
            "bumper_settle: settled at the run's end: {left:e} N left"
        );
        vec![
            Expected {
                quantity: label(format!(
                    "{} = {t1} s, the fall before the strike at t_s = sqrt(2 d / g) = {t_s:.7} s, \
                     d = {drop:.6} m, g t_1^2 / 2 (m)",
                    Self::DROP
                )),
                value: g * t1 * t1 / 2.0,
                tol: g * h * t1,
            },
            Expected {
                quantity: label(format!(
                    "bumper's force at rest, m g, m = {m} kg, g = {g} m/s^2 (N; its push)"
                )),
                value: m * g,
                tol: tol + left,
            },
            Expected {
                quantity: label(format!(
                    "bumper's compression at rest, m g / k, k = {k} N/m (m)"
                )),
                value: x_s,
                tol: (tol + left) / k,
            },
            Expected {
                quantity: label(format!(
                    "frames after the strike without a push (none: beta = {beta:.5}, \
                     beta e^(-3 - 1/beta) = {dip:.7} < 1, the clamp never acts)"
                )),
                value: 0.0,
                tol: 0.5,
            },
        ]
    }
    fn read(&self, out: &Out) -> Vec<f64> {
        let (_, g, _, _, d, name) = Self::setting(&out.run.scene);
        let q = out.run.dof("q", "Part");
        let p = law_force(out, &name);
        let end = q.len() - 1;
        // the strike: the first frame the bumper pushes (P < 0, the spring's sign)
        let without = p.iter().position(|&f| f < 0.0).map_or(f64::INFINITY, |s| {
            p[s..].iter().filter(|&&f| f >= 0.0).count() as f64
        });
        vec![
            q[frame_at(out, Self::t1(&out.run.scene, g, d))],
            -p[end],
            q[end] - d,
            without,
        ]
    }
}

// -- the energy tier -------------------------------------------------------------------------------------

/// The share of the balance at h that its second-order term may take (the
/// module's doc, "The energy bound"): with |D h / C| at most [`ORDER_BAND`],
/// |D h^2 / 2| is at most `ORDER_BAND` / (2 (1 - `ORDER_BAND`)) |B(h)|, 0.125.
const RHO: f64 = ORDER_BAND / (2.0 * (1.0 - ORDER_BAND));

/// What one step's rounding can move an account by, in epsilons of the run's
/// energy scale: each step adds a few terms of up to that scale to each of
/// the eight accounts and the balance is their sum and difference.  The
/// record's identity is held to half of it at a frame (one evaluation of
/// the balance's expression), the start to a quarter (one sum).
const FLOOR_ULPS: f64 = 16.0;

/// The runs where a stop catches a moving body, each with where: the one
/// jump the balance may make (`docs/model.md`, "The energy balance").  The
/// walk finds every engagement of a stop that was open (its gap above
/// `solver.gap_hold` the frame before, its force zero there and not after)
/// and fails a run with one that is not named here, and a run named here
/// with none.
const CATCHES: &[(&str, &str)] = &[
    (
        "cam_liftoff",
        "the fast follower, lifted off its cam before th*, landing back on the return (rung Z.4: \
         a law's catch, `law_touch`)",
    ),
    (
        "ratchet_clicks",
        "the pawl falling off each tooth's face and landing at the next foot, one a click (rung \
         Z.4: a law's catch, `law_touch`)",
    ),
    (
        "ratchet_clicks_tenth",
        "ratchet_clicks at a tenth of its output rate: the same landings (rung Z.4)",
    ),
    (
        "ratchet_clicks_mu",
        "ratchet_clicks with friction at the pawl's tip: its landings on each back (rung Z.4)",
    ),
    (
        "escapement_catch",
        "the escape wheel, let go one tooth a lift, struck by the next tooth's face under the \
         pallet's tip at its foot, one strike a lift (rung Z.8: a law's catch, `law_touch`)",
    ),
    (
        "ratchet_hold",
        "the slipping pawl over its face, struck by the next tooth's face under its tip as the \
         wheel runs back, and landing at that tooth's foot (rung Z.3: a law's catch, `law_touch`)",
    ),
    (
        "friction_handover",
        "the slack chain coming taut on C as it coasts on its elastic (rung G.3: a cord's catch, \
         `cord_catches`)",
    ),
    (
        "handover_corner",
        "friction_handover's hoist at 14 turns: its line laid at zero tension coming taut as the \
         drum starts, and its chain's segments coming taut and slack across the handover (rung \
         G.3b: the same run as friction_handover's to the handover at 0.668 s, R 3.8e-7 J at 0.0245 s \
         in both)",
    ),
    (
        "spring_stop",
        "the weight falls onto its stop on its spring (rung E.2)",
    ),
    (
        "drawer_slide",
        "the drawer, pushed open by its spring, arrives at its open stop (rung Q.1)",
    ),
    (
        "winch_stall",
        "the winch's load, lifted at its steady speed, arrives at its top stop (rung Q.1)",
    ),
    (
        "coupling_backlash",
        "the driver's teeth meet the driven's across the backlash, from the band's centre at the \
         start and after the turn's dwell (rung U.3, the owner's ruling 3 (a): a coupling's \
         catch, `coupling_catches`)",
    ),
    (
        "contact_pin_slot",
        "the follower, at rest against the pin, taken to the driver's rate at the start, and the \
         pin crossing the slot's play to strike its far wall at the turn (rung Y.3, Y.0's 9.2: a \
         contact's catch, at most m_f v^2 / 2 a strike, as a stop's)",
    ),
    ("T1/stop", "the block falls onto its stop"),
    ("T1/step_stop_x0.5", "T1/stop at half its step"),
    ("T1/step_stop_x2", "T1/stop at twice its step"),
    ("docs/4-lever", "the lever's tip lands on the frame's pad"),
    ("docs/9-counterweight", "the car lands on its buffer"),
    (
        "docs/18-cam",
        "the pawl falling off its one tooth's crest and landing on the ramp past the face, once a \
         turn: four while the duty is full and one as the shaft crawls past the face (rung Z.8: \
         a law's catch, `law_touch`, as ratchet_clicks')",
    ),
    ("L5/cycle", "mk2's carriage on its end stops"),
    ("L5/cycle_down", "mk2's carriage on its end stops"),
    ("L5/cycle_h0.5ms", "mk2's carriage on its end stops"),
    ("L5/cycle_horizontal", "mk2's carriage on its end stops"),
    ("L5/cycles3", "mk2's carriage on its end stops"),
    ("L5/cycles3_h0.5ms", "mk2's carriage on its end stops"),
    ("L5/push", "mk2's carriage on its end stops"),
    ("L5/push_lock_shim", "mk2's carriage on its end stops"),
    ("L5/push_mu0", "mk2's carriage on its end stops"),
    ("L5/stroke", "mk2's carriage on its end stops"),
    ("L5/stroke_lock_shim", "mk2's carriage on its end stops"),
    ("L5/sweep_mu0.05", "mk2's carriage on its end stops"),
    ("L5/sweep_mu0.06", "mk2's carriage on its end stops"),
    (
        "L5/sweep_mu0.07",
        "mk2's carriage on its end stops, at a quarter of its step (C.4c)",
    ),
    (
        "L5/sweep_mu0.08",
        "mk2's carriage on its end stops, at a quarter of its step (C.4c)",
    ),
    (
        "L5/sweep_mu0.09",
        "mk2's carriage on its end stops, at a quarter of its step (C.4c)",
    ),
    (
        "L5/sweep_mu0.1",
        "mk2's carriage on its end stops, at a quarter of its step (C.4c)",
    ),
    ("L5/sweep_mu0.11", "mk2's carriage on its end stops"),
    ("L5/sweep_mu0.12", "mk2's carriage on its end stops"),
    ("L5/sweep_mu0.13", "mk2's carriage on its end stops"),
    ("L5/sweep_mu0.14", "mk2's carriage on its end stops"),
    ("L5/sweep_mu0.15", "mk2's carriage on its end stops"),
];

/// The runs whose given motion has corners ([`corners`]), each with what
/// gives it: the second jump the balance may make (C.4c, the main session's
/// ruling on C.4b's first finding).  An `angle` table at the scene's step,
/// or a `velocity` drive starting at speed: once the step is at or below the
/// table's spacing each corner is a jump in a given velocity, which takes
/// 1/2 dv^T M dv whatever the step.  The walk derives the corners from the
/// scene and fails a run with one that is not named here, and a run named
/// here with none.
const CORNERS: &[(&str, &str)] = &[
    (
        "law_wedge",
        "law_wedge_smooth's table, the incline with friction: started, stopped and reversed, the \
         follower thrown and landing within the step after each (rung Z.4)",
    ),
    (
        "escapement_catch",
        "the pallet's angle table, lifted and let down three times, each row a jump in its rate \
         (rung Z.8)",
    ),
    (
        "cam_liftoff",
        "the two cams' angle tables, each from rest at its rate at t zero and held at pi: the \
         cams' jumps (rung Z.4)",
    ),
    (
        "ratchet_clicks",
        "the wheel's angle table, from rest at its rate at t zero and held after its turns (rung \
         Z.4)",
    ),
    (
        "ratchet_clicks_tenth",
        "ratchet_clicks' wheel's table (rung Z.4)",
    ),
    (
        "ratchet_clicks_mu",
        "ratchet_clicks' wheel's table (rung Z.4)",
    ),
    (
        "cam_lift",
        "the cam's angle table, from rest at its rate at t zero: the cam's jump, and the \
         follower's by the natural spline's end slope, f'(0) w (rung Z.3; Z.0's section 5)",
    ),
    (
        "law_wedge_smooth",
        "the wedge's table, rows at 0, 1, 1.5 and 2.5 s: started, stopped and reversed, the \
         follower thrown and landing within the step after each (rung Z.3)",
    ),
    ("T1/drum_p0mm", T1_TABLE),
    ("T1/drum_p1.2mm", T1_TABLE),
    ("T1/step_drum_x0.5", T1_TABLE),
    ("T1/step_drum_x2", T1_TABLE),
    ("T1/tackle_mu0", T1_TABLE),
    ("T1/tackle_mu0.2", T1_TABLE),
    ("T1/step_tackle_x0.5", T1_TABLE),
    ("T1/step_tackle_x2", T1_TABLE),
    ("T1/work", T1_TABLE),
    ("T1/step_work_x0.5", T1_TABLE),
    ("T1/step_work_x2", T1_TABLE),
    (
        "T1/faults",
        "two slides' velocity drives, from rest to speed at t zero (a finding: START_PUSH)",
    ),
    ("T2/r4_stroke", MK2_TABLE),
    ("L5/stroke", MK2_TABLE),
    ("L5/stroke_lock_shim", MK2_TABLE),
    (
        "docs/6-arm",
        "the arm's two angle tables, rows at 0, 0.5 and 1.5 s",
    ),
    (
        "contact_pin_slot",
        "the driver's angle table (metres on a slide), rows at 0, 0.5 and 1.5 s (rung Y.3)",
    ),
    (
        "docs/7-design-check",
        "the hand's velocity drive, from rest to speed at t zero",
    ),
    (
        "chain_catch",
        "the drum's motor from rest at duty -0.005, its spin-up under the step (rung G.3, \
         `motor_start`)",
    ),
    (
        "twist_stroke",
        "the ring's and the tip's angle tables, rows at 0.1 and 0.9 s (rung J.2)",
    ),
    (
        "twist_actuator",
        "the ring's angle table, rows at 0.05 and 0.25 s (rung J.2)",
    ),
    (
        "sleeve_friction",
        "the tip's angle table, rows at 0 and 0.2 s (rung K.3)",
    ),
    (
        "sleeve_bunch",
        "the two tips' angle tables, rows at 0 and 0.4 s (rung K.3), and the fed sleeve's \
         ring's, rows at 0 and 0.4 s (rung K.5)",
    ),
    (
        "sleeve_strings",
        "the ring's angle table, rows at 0.05 and 0.75 s (rung K.4)",
    ),
    (
        "gimbal_angles",
        "the outer and the inner bodies' angle tables, rows at 0, 1 and 2 s (rung Q.1)",
    ),
    (
        "gimbal",
        "the universal's two angle tables, on its a and its b, rows at 0, 1 and 2 s (rung AC.4)",
    ),
    (
        "conical_pendulum",
        "the spindle's angle table, from rest at its rate w at t zero, the ball's bob carried \
         with it (rung AC.4)",
    ),
    (
        "coupling_backlash",
        "the driver's angle table, rows at 0, 1 and 2.2 s (rung U.3)",
    ),
    (
        "coupling_arm",
        "the arm's angle table, rows at 0, 1 and 2 s, the gears it carries jumping with it by \
         Kelvin's least energy (rung U.3, `corners`)",
    ),
    (
        "docs/10-spring",
        "the hand's velocity drive pulling the carriage out against its spring, from rest to \
         speed at t zero (rung E.3)",
    ),
    (
        "fourbar",
        "the crank's angle table, rows at 0 and 2 s, the coupler and the rocker jumping with it \
         as the pin holds them, by Kelvin's least energy at the closed pose (rung W.3, \
         `corners`)",
    ),
    (
        "parallelogram",
        "the crank's angle table, rows at 0, 1, 2 and 3 s, the coupler and the rocker jumping \
         with it as the pin holds them (rung W.3, `corners`)",
    ),
    (
        "scissor_lift",
        "the foot's travel table, rows a second apart from 0 to 5 s, the arms jumping with it \
         as the two pins hold them (rung W.3, `corners`)",
    ),
    (
        "toggle_clamp",
        "the jaw's travel table, rows a second apart from 0 to 5 s, the links jumping with it \
         as the pin holds them (rung W.3, `corners`)",
    ),
    (
        "crank_slider",
        "the crank's angle table, rows at 0 and 4 s, the rod and the slider jumping with it as \
         the pin holds them (rung W.3, `corners`)",
    ),
    (
        "docs/15-linkage",
        "the crank's motor from rest at full duty, its spin-up under the step (rung W.8, \
         `motor_start`), the coupler and the rocker jumping with it as the pin holds them, by \
         Kelvin's least energy (`corners`)",
    ),
    (
        "docs/21-gimbal",
        "the deck's and the gimbal's four angle tables, two on each universal's a and b, rows at \
         0, 1, 2, 3 and 4 s, the camera carried with them (rung AC.10)",
    ),
    (
        "spun_shaft",
        "the shaft's angle table on its turn, from rest at its rate at t zero (rung AC.10)",
    ),
];

/// A drum's angle table in T1, a row every 1e-4 s.
const T1_TABLE: &str = "the drum's angle table, a row every 1e-4 s";

/// mk2's drum on its angle table, a row about every 2e-4 s from 0.02 s.
const MK2_TABLE: &str = "mk2's drum on its angle table, a row about every 2e-4 s from 0.02 s";

/// The runs walked at half and a quarter of their scene's step, not at the
/// step and half of it, each with why (C.4c, the main session's ruling on
/// C.4b's second finding): a pair is the scene's declaration, never a
/// global change.  A name here that is no golden run fails the golden walk.
const FINE: &[(&str, &str)] = &[
    ("L5/cycle", COARSE),
    ("L5/cycle_down", COARSE),
    ("L5/cycle_h0.5ms", COARSE),
    ("L5/cycle_horizontal", COARSE),
    ("L5/cycles3", COARSE),
    ("L5/cycles3_h0.5ms", COARSE),
    ("L5/push", COARSE),
    ("L5/push_lock_shim", COARSE),
    ("L5/push_mu0", PUSHED),
    ("L5/sweep_mu0.05", COARSE),
    ("L5/sweep_mu0.06", COARSE),
    ("L5/sweep_mu0.07", COARSE),
    ("L5/sweep_mu0.08", COARSE),
    ("L5/sweep_mu0.09", COARSE),
    ("L5/sweep_mu0.1", COARSE),
    ("L5/sweep_mu0.11", COARSE),
    ("L5/sweep_mu0.12", COARSE),
    ("L5/sweep_mu0.13", COARSE),
    ("L5/sweep_mu0.14", COARSE),
    ("L5/sweep_mu0.15", COARSE),
];

/// Why a run is in [`FINE`]: mk2's motor runs at their scene's step (1 ms,
/// and 0.5 ms for the `_h0.5ms` pair) take the motor's duty ramp, 0.020 s
/// to 0.021 s, in one or two steps, so the step's damping is not yet first
/// order there: on L5/cycle the balance at 0.1 s is 7.27e-4, 4.82e-4 and
/// 2.57e-4 J at 1, 0.5 and 0.25 ms, a step-free estimate of 2.4e-4 J from
/// the first pair and 3.3e-5 J from the second (C.4b).
const COARSE: &str = "mk2's scene step takes the motor's 1 ms duty ramp in one or two steps: \
     the step's damping is first order only from half that step";

/// Why `L5/push_mu0` is in [`FINE`] (C.5, C.4b's verifier's fault 4: it was
/// given [`COARSE`], and it has no motor): its carriage is pushed by a load
/// ramped from 0.07 s, and at its scene's step the pair h, h / 2 leaves the
/// bound after the push as the motor runs do after their ramp (C.4b: 1.266
/// of it at 0.082 s), so it is walked with them at h / 2 and h / 4, where every
/// frame outside [`PUSH_RINGING`] holds.
const PUSHED: &str = "mk2's carriage pushed by a load ramped from 0.07 s, no motor: walked with the motor runs, \
     its step's part not first order at the scene's step after the push";

/// The divisors of the scene's step a run is walked at: (2, 4) for a run in
/// [`FINE`], else (1, 2).
fn pair_of(name: &str) -> (u32, u32) {
    if FINE.iter().any(|(n, _)| *n == name) {
        (2, 4)
    } else {
        (1, 2)
    }
}

/// Frames whose balance leaves the bound: findings (the solver's, the
/// booking's or the bound's model's), each a run, the frames it leaves out
/// of the verdict and its reason.  A finding exempts those frames, never
/// the run (C.5, C.4b's verifier's fault 3): every other frame of the run
/// is held to the bound, and its records are held at every frame.
/// `energy_findings_hold`, `#[ignore]`d, holds the named frames too and
/// fails until each is answered.  Never a larger [`RHO`].
const ENERGY_FINDINGS: &[(&str, Frames, &str)] = &[
    ("L5/cycle", Frames::RampEnd, RAMP_END),
    ("L5/cycle_down", Frames::RampEnd, RAMP_END),
    ("L5/cycle_horizontal", Frames::RampEnd, RAMP_END),
    ("L5/cycles3", Frames::RampEnd, RAMP_END),
    ("L5/push", Frames::RampEnd, RAMP_END),
    ("L5/push_lock_shim", Frames::RampEnd, RAMP_END),
    ("L5/sweep_mu0.05", Frames::RampEnd, RAMP_END),
    ("L5/sweep_mu0.06", Frames::RampEnd, RAMP_END),
    ("L5/sweep_mu0.07", Frames::RampEnd, RAMP_END),
    ("L5/sweep_mu0.08", Frames::RampEnd, RAMP_END),
    ("L5/sweep_mu0.09", Frames::RampEnd, RAMP_END),
    ("L5/sweep_mu0.1", Frames::RampEnd, RAMP_END),
    ("L5/sweep_mu0.11", Frames::RampEnd, RAMP_END),
    ("L5/sweep_mu0.12", Frames::RampEnd, RAMP_END),
    ("L5/sweep_mu0.13", Frames::RampEnd, RAMP_END),
    ("L5/sweep_mu0.14", Frames::RampEnd, RAMP_END),
    ("L5/sweep_mu0.15", Frames::RampEnd, RAMP_END),
    ("L5/push_mu0", Frames::Windows(PUSH_RINGING), PUSH_START),
    ("T1/faults", Frames::All, START_PUSH),
    ("contact_snap", Frames::Snapped, SNAP_RINGING),
    (
        "docs/17-latch",
        Frames::Windows(LATCH_RELEASE),
        LATCH_LET_GO,
    ),
];

/// The frames a finding leaves out of the verdict.
#[derive(Clone, Copy, Debug)]
enum Frames {
    /// The frame where the motor's duty ramp ends: the time of the first
    /// row of its `duty` table off zero, read from the scene (mk2: the duty
    /// goes from 0 at 0.020 s to 0.47 at 0.021 s).
    RampEnd,
    /// Every frame: a finding the bound's model does not yet cover where
    /// the run starts, so no frame after it is judged by that model.
    All,
    /// The frames from each first time to its second (s), both included:
    /// measured, the finding's reason says how.
    Windows(&'static [(f64, f64)]),
    /// The snap-fit's frames from its insertion's crest to the run's end
    /// (rung Y.4, [`SNAP_RINGING`]): from the quasi-static time the push
    /// reaches the crest's, its force over its ramp's rate, read from the
    /// scene ([`snap_pairs`]).
    Snapped,
}

/// `L5/push_mu0`'s window, named for the phenomenon rather than fitted to the
/// frames that failed (C.5b, C.5's verifier's fault 7): after the push
/// starts at 0.07 s the carriage rings, under-damped, near 67 Hz, and over
/// that ringing the step's damping at h / 2 is past first order (the ratio
/// from a step to its half 1.72 to 1.90 there, [`PUSH_START`]).  C.5's walk
/// (its log, not kept) found 12 frames outside the bound,
/// from 0.072 s to 0.115 s, and frames between them inside it only just (0.987
/// of the bound at 0.095 s), so the whole span 0.072 to 0.115 s is the
/// finding; every frame before and after it is judged (C.5b's walk: at most
/// 0.986 of the bound, at 0.128 s, as the ringing dies away).
const PUSH_RINGING: &[(f64, f64)] = &[(0.072, 0.115)];

impl Frames {
    /// The windows of frames left out (s, each its first and last frame's
    /// time), from the scene.
    fn times(self, scene: &Json) -> Vec<(f64, f64)> {
        match self {
            Frames::All => vec![(f64::NEG_INFINITY, f64::INFINITY)],
            Frames::Windows(w) => w.to_vec(),
            Frames::Snapped => {
                let first = snap_pairs(scene)
                    .iter()
                    .map(|p| p.force / p.rate)
                    .fold(f64::INFINITY, f64::min);
                vec![(first, f64::INFINITY)]
            }
            Frames::RampEnd => {
                let motors: Vec<&Json> = scene
                    .get("drives")
                    .map_or(&[][..], arr)
                    .iter()
                    .filter(|d| d.get("type").and_then(Json::as_str) == Some("motor"))
                    .collect();
                assert_eq!(motors.len(), 1, "a ramp's end names one motor's duty table");
                let end = arr(path(motors[0], &["duty"]))
                    .iter()
                    .map(common::nums)
                    .find(|r| r[1] != 0.0)
                    .expect("the duty leaves zero");
                vec![(end[0], end[0])]
            }
        }
    }
}

/// The finding that names the run `name`, if one does.
fn finding_of(name: &str) -> Option<&'static (&'static str, Frames, &'static str)> {
    ENERGY_FINDINGS.iter().find(|f| f.0 == name)
}

/// A finding's reason (C.4c): walked at h / 2 and h / 4 ([`FINE`]), one of
/// mk2's 1 ms motor runs holds every frame but one, the frame at the duty
/// ramp's end (0.021 s), 1 ms after the motor starts, where the balance is
/// that millisecond's alone and its second-order part is still large: on
/// L5/cycle the balance's ratio from one step to its half there is 3.19,
/// 2.66, 2.34 and 2.18 from 1 ms down to 62.5 us, then 2.15, 2.06, 2.03 at
/// 0.022 s, and 2 within the band from 0.023 s on at every pair after the
/// first (a probe of C.4c's, not kept).  The pair h / 8, h / 16 would hold
/// that frame (a share of about 0.66 from the 2.18), at eight times the
/// pair's runs' cost.
const RAMP_END: &str = "at h / 2 and h / 4 the frame at the motor's duty ramp's end, 0.021 s, is the one outside the bound: \
     its balance is 1 ms old and the step's part there not yet first order (ratio 2.66 for 2 on L5/cycle)";

/// A finding's reason (C.4c): `L5/push_mu0`, no motor, its carriage pushed by
/// a load ramped from 0.07 s, is outside the bound at h / 2 and h / 4 just
/// after the push starts (0.072 s, a balance of 6e-7 J) and near it later:
/// the ratio from a step to its half is 1.95, 1.72, 1.87 and 1.88 there
/// from 1 ms down to 62.5 us, and 1.77, 1.78, 1.84 and 1.90 at 0.1 s
/// (the same probe of C.4c's): the step's part is not first order to the
/// band at these steps, for a reason this rung did not find.
const PUSH_START: &str = "the push from rest without friction: at h / 2 and h / 4 the step's part of the balance \
     is not first order to the band from 0.072 s (ratio 1.72 there and 1.78 at 0.1 s, for 2)";

/// A finding's reason (rung Y.4, measured on its first run): past the
/// insertion's crest the snap-fit's tip, let go over the lip's edge, rings
/// on its beam undamped at `w = sqrt(k / m_t)` (4375 N/m on 1 g: 2092
/// rad/s, 333 Hz) with the elastic energy it held, `k y^2 / 2` (2.2e-3 J at
/// the 1 mm undercut).  Backward Euler damps a mode at `w^2 h / 2` per
/// second (in `w h`, 0.105 at the case's 50 us), so the ring dies in about
/// 9 ms at h and 18 ms at h / 2, and once it has died at both steps its
/// energy is lost at both: the loss does not shrink with the step (B0, the
/// bound's model's step-free part), as `L5/push_mu0`'s ringing is past first
/// order over its window.  The walk's first out-of-bound frame is at 0.102 s
/// and its worst at 0.1275 s, a share of 5.76 of the bound (Y.4's verifier's
/// note 1: Y.4 quoted the worst as the first); the window opens at the
/// insertion's quasi-static crest, its push over its rate (`4.6425 / 50` =
/// 0.0929 s).  Before it, the friction's booking on both faces (`slide`) is
/// judged at every frame.  The retention's crest, at 0.37 s, rings the same
/// way.  The retention's approach, inside the window, is not judged by the
/// walk (Y.4's verifier's note 2); its friction's work is held at every step
/// of the whole run by the record's dissipation (rung Y.5,
/// `the_contact_cases_record` in `crates/tendon/src/solver/contact_tests.rs`:
/// the work booked against Coulomb's `sum mu lam |v_slip| h`).
const SNAP_RINGING: &str = "the snap-fit's tip, let go over the lip's edge, rings undamped at sqrt(k / m_t) = 2092 \
     rad/s, a mode the step damps past first order (w h = 0.105), so its energy is lost at every step";

/// `docs/17-latch`'s window, its one frame (rung Y.9): the first frame after
/// the hook's tooth passes the lid's nose and lets the loaded lid go (the
/// run's `contact_open`, at 0.728 s at h and at h / 2), [`LATCH_LET_GO`].
const LATCH_RELEASE: &[(f64, f64)] = &[(0.728, 0.728)];

/// A finding's reason (rung Y.9, measured on the example's first runs, as
/// [`RAMP_END`]'s): the lid's nose, a point, leaves the tooth's border
/// within one step, so the contact's normal force, 7.75 N, falls to zero
/// in that step and the lid, pushed by its spring's 0.73 N m, starts from
/// rest at about 4500 rad/s^2.  The step that lets it go is a corner of
/// the force, and the release's own instant is a step's multiple at each
/// step: the run at h lets go up to h before the run at h / 2 (the lid's
/// `q` 3.3e-5 rad ahead at 0.728 s).  So the frame after the release holds
/// a balance that is that fraction of a millisecond's alone, and not yet
/// first order: the balance rises over that frame by 2.03e-5 J at h and
/// 6.69e-6 J at h / 2, a ratio of 3.03 for 2, and by 1.41e-4 and 7.22e-5 J
/// over the next frame, 1.95.  The frame is 2.6 of its bound and the only
/// one outside it (`walk`'s table); every frame before it, the hold and the
/// tooth's slide with its friction booked in `slide`, and every frame after
/// it, the lid's swing, are judged.  A rounded nose was tried for a release
/// over a roll rather than an edge (rung Y.9's report): a quarter round (a
/// cylinder over a quarter turn) stalls Newton where its axis crosses the
/// tooth's border (the arc's clamp and the beyond rule's full cylinder
/// disagree there), and a keeper rod (a cylinder over three quarters) lets
/// go over the corner in 6 ms, but its slide's booking leaves the balance
/// negative and the release takes it through zero at a frame, where the
/// bound, a share of the balance, is nothing (23 of it).
const LATCH_LET_GO: &str = "the lid's nose, a point, leaves the tooth's border within a step, so its 7.75 N falls \
     to zero in one step: the frame after the release holds that step's balance alone, not yet first order \
     (ratio 3.03 for 2 there, 1.95 at the next frame)";

/// A finding's reason (C.5, C.4b's verifier's fault 2): `T1/faults` starts
/// with body B 1 mm into its stop, and the first step pushes it out, an
/// energy of 1/2 m (1e-3 / h)^2 that grows as the step shrinks (0.025,
/// 0.1, 0.4 J at h, h / 2, h / 4): its frame-1 balance is 0.1380, 0.0627,
/// -0.2374 and -1.4374 J at h to h / 8, exactly the two velocity drives'
/// corners (0.1625 J) less that push.  The walk holds the run (R = -0.0088
/// J at the end) only because the corners' +0.1625 J cancels the push's
/// -0.175 J inside the corners' slack of 3 K = 0.49 J.  The push, a term in
/// 1 / h^2, is outside the bound's model; until the model has it the run is
/// a finding at every frame.
const START_PUSH: &str = "a stop pushing B out of a 1 mm start overlap in one step, an energy in 1 / h^2 the bound's model \
     does not have; the run holds only by the corners' slack cancelling it";

/// One run of the energy walk: its name (`set/run`, a docs example, a ladder
/// case; `@h/2` for the step halved), read back, and its summary.md.
struct Walked {
    name: String,
    run: Run,
    summary: String,
    /// trajectory.npz's `X`, `V`, `W` and `Q` ([`Traj`]): the catch term's
    /// bodies' kinetic energy and the work done on them (C.5).
    traj: Traj,
}

/// trajectory.npz's arrays by name, each its shape and its values.
type Traj = BTreeMap<String, (Vec<usize>, Vec<f64>)>;

/// trajectory.npz's `X`, `V`, `W` and `Q` from the run folder `dir`.
fn traj_of(dir: &Path) -> Traj {
    let mut z = involve_viewer::npz::Npz::open(&dir.join("trajectory.npz")).unwrap();
    ["X", "V", "W", "Q"]
        .iter()
        .map(|n| {
            let a = z.array(n).unwrap();
            ((*n).to_string(), (a.shape.clone(), a.to_f64().unwrap()))
        })
        .collect()
}

/// The energy record's column `key` (`meta.energy` names them).
fn ecol(run: &Run, key: &str) -> Vec<f64> {
    run.a("energy").col(run.idx("energy", key))
}

/// Each segment's cable's `EA` (N), in `meta.segments`' order (`cable:k`).
fn segment_ea(run: &Run) -> Vec<f64> {
    let cables = arr(path(&run.scene, &["tendons", "cables"]));
    run.names("segments")
        .iter()
        .map(|s| {
            let cable = s.rsplit_once(':').map_or(s.as_str(), |(c, _)| c);
            let c = cables
                .iter()
                .find(|c| st(c, "name") == cable)
                .unwrap_or_else(|| panic!("segment {s}: no cable {cable}"));
            num(path(c, &["EA"]))
        })
        .collect()
}

/// Each spring's stretch past its rest length (m) and its length's rounding
/// scale (m) at frame `i`, from the run's coordinates (rung E.2: the
/// spring's own arrays in tendon.npz are the next rung's): its points at
/// the lay moved by their slides' travel, so written for slides and fixed
/// bodies (the energy derivation's [`from_state`] asserts them).  The
/// rounding scale is |a| + |b| + L0: the length is a difference of the two
/// points, each rounded at its own size, less the rest length.
fn spring_stretch(run: &Run, sps: &[Spring], i: usize) -> Vec<(f64, f64)> {
    let sc = &run.scene;
    let dofs = run.names("dofs");
    let q = run.a("q");
    let at = |name: Option<&str>, p: [f64; 3]| -> [f64; 3] {
        let Some(n) = name else { return p };
        match dofs.iter().position(|d| d == n) {
            Some(j) => add(p, scale(q.at(i, j), axis_of(sc, n))),
            None => p,
        }
    };
    sps.iter()
        .map(|sp| {
            let (a, b) = (at(Some(&sp.body_a), sp.a), at(sp.body_b.as_deref(), sp.b));
            (norm(sub(b, a)) - sp.l0, norm(a) + norm(b) + sp.l0)
        })
        .collect()
}

/// The springs' share of the elastic energy's rounding at frame `i` (J):
/// k |x| times the length's rounding, `FLOOR_ULPS` / 4 eps of its scale
/// ([`spring_stretch`]), as a cord's strain rounding is.
fn spring_rounding(run: &Run, sps: &[Spring], i: usize) -> f64 {
    // a run without springs (every golden run and docs example) reads nothing more a frame
    if sps.is_empty() {
        return 0.0;
    }
    spring_stretch(run, sps, i)
        .iter()
        .zip(sps)
        .map(|((x, r), sp)| sp.k * x.abs() * r)
        .sum::<f64>()
        * FLOOR_ULPS
        / 4.0
        * f64::EPSILON
}

/// The run's energy scale S and floor F at each frame (the module's doc):
/// S the largest of |in|, start, kinetic + elastic and the dissipated sum
/// so far; F = `newton_tol` P + `FLOOR_ULPS` eps n S, P the travel so far
/// (|dq| over the dofs, |d slide| over the inner nodes, |d length| over the
/// segments, frame to frame) and n the steps so far.
fn scale_and_floor(run: &Run) -> (Vec<f64>, Vec<f64>) {
    let n = run.t.len();
    let tol = newton_tol_of(&run.scene);
    // the elastic energy's own rounding: e = L / L0 - 1 carries eps L / L0 of
    // L's and L0's rounding, so EA L0 e^2 / 2 carries EA |e| eps L, which a
    // small strain makes far larger than eps times the energy (C.4b, found on
    // T2/r4_broken: a balance of 1e-16 J at a strain energy of 5e-5 J)
    let ea = segment_ea(run);
    let (len, rest) = (run.a("length"), run.a("rest"));
    let strain_rounding = |i: usize| -> f64 {
        (0..ea.len())
            .map(|j| {
                let (l, l0) = (len.at(i, j), rest.at(i, j));
                ea[j] * (l / l0 - 1.0).abs() * l.max(l0)
            })
            .sum::<f64>()
            * FLOOR_ULPS
            / 4.0
            * f64::EPSILON
    };
    // a spring's (rung E.2): its stretch's rounding, k |x| times the length's
    let sps = springs(&run.scene);
    let strain_rounding = |i: usize| strain_rounding(i) + spring_rounding(run, &sps, i);
    let at_start = strain_rounding(0);
    let [inn, kin, el, st, nd, dp, sl] =
        ["in", "kinetic", "elastic", "start", "node", "damp", "slide"].map(|k| ecol(run, k));
    let t_end = run.t[n - 1];
    let (mut s, mut p) = (0.0_f64, 0.0_f64);
    let (mut out_s, mut out_f) = (Vec::with_capacity(n), Vec::with_capacity(n));
    for i in 0..n {
        s = s
            .max(inn[i].abs())
            .max(st[i])
            .max(kin[i] + el[i])
            .max(nd[i] + dp[i] + sl[i]);
        if i > 0 {
            for name in ["q", "slide", "length"] {
                if let Some(m) = run.arrays.get(name) {
                    for j in 0..m.cols {
                        p += (m.at(i, j) - m.at(i - 1, j)).abs();
                    }
                }
            }
        }
        let steps = if t_end > 0.0 {
            run.steps as f64 * run.t[i] / t_end
        } else {
            0.0
        };
        out_s.push(s);
        out_f.push(tol * p + FLOOR_ULPS * f64::EPSILON * steps * s + strain_rounding(i) + at_start);
    }
    (out_s, out_f)
}

/// The stops' catches (C.5, C.4b's verifier's fault 1): at each frame the
/// most the stops' catches so far can have taken, and the engagements'
/// times.  An engagement is a stop that was open the frame before (its gap
/// above `solver.gap_hold`, its force zero) and pushes now.
///
/// What one catch can take.  A stop's push stops its two bodies' relative
/// motion along face a's normal; over the step it acts in, it changes the
/// rates of the free joints (slides and hinges, not a driven joint, whose
/// motion is given) in the two bodies' chains, and so moves the bodies
/// those joints carry ([`reach`]).  It cannot take more than those bodies'
/// kinetic energy at the catch: a body's energy is never below zero after
/// it.  The walk reads that energy from the frame before the engagement
/// (trajectory.npz's `V` and `W` with each body's `mass` and `inertia`),
/// plus the work gravity and the loads did on those bodies over the frame,
/// which a body caught within the frame gains first (T1/stop's frames are
/// 50 steps: its block gains 3.7e-3 J between the frame before and the
/// catch, from its load and its weight).  A cord's pull within the frame is
/// not counted: on the walks' runs a catch frame is one to four steps
/// (mk2's, at h / 2 and h / 4) or a free fall (T1/stop, the docs'
/// counterweight and lever).
///
/// What the catches can take together.  Everything lost by frame i, booked
/// or not, is `in` + `start` less what is left (kinetic + elastic, never
/// below zero), so the sum is cut to `in` + `start` there.
///
/// C.4b's term took the whole mechanism's kinetic and elastic energy plus
/// the frame's work at every engagement and summed them without limit: on
/// mk2's rattling carriage (L5/cycle at h / 2: 1,249 engagements) 13.0 J
/// against `in` 6.6 J, so a catch run was judged by its first engagement
/// alone (`a_catch_counted_twice_leaves_the_bound` holds the difference).
fn catches(walked: &Walked) -> (Vec<f64>, Vec<f64>) {
    let run = &walked.run;
    let n = run.t.len();
    let mut k = vec![0.0; n];
    let mut times = Vec::new();
    let (Some(f), Some(g)) = (run.arrays.get("stop_force"), run.arrays.get("stop_gap")) else {
        return (k, times);
    };
    let hold = limit("gap_hold");
    let stops = reach(&run.scene, "stops");
    assert_eq!(
        stops.len(),
        f.cols,
        "{}: a stop in the scene for each of tendon.npz's stops",
        walked.name
    );
    // a contact's catch (rung Y.3; Y.0's section 11), read as a stop's: its force from zero
    // where its gap was open the frame before, from tendon.npz's `contact_normal` and
    // `contact_gap` (written only for a run with a contact)
    let touch = match (
        run.arrays.get("contact_normal"),
        run.arrays.get("contact_gap"),
    ) {
        (Some(cf), Some(cg)) => {
            let by = reach(&run.scene, "contacts");
            assert_eq!(
                by.len(),
                cf.cols,
                "{}: a contact in the scene for each of tendon.npz's contacts",
                walked.name
            );
            Some((cf, cg, by))
        }
        _ => None,
    };
    let touch = touch.as_slice();
    let (kinetic, gain) = (
        body_kinetic(&run.scene, &walked.traj),
        body_gain(&run.scene, &walked.traj, &run.t),
    );
    let nb = arr(path(&run.scene, &["bodies"])).len();
    let [inn, st] = ["in", "start"].map(|c| ecol(run, c));
    let laws = law_touch(run);
    let mut acc = 0.0;
    for i in 1..n {
        for (j, bodies) in stops.iter().enumerate() {
            let (before, now) = (f.at(i - 1, j).abs(), f.at(i, j).abs());
            if before <= 0.0 && now > 0.0 && g.at(i - 1, j) > hold {
                let had: f64 = bodies.iter().map(|&b| kinetic[(i - 1) * nb + b]).sum();
                let gained: f64 = bodies.iter().map(|&b| gain[i * nb + b]).sum();
                acc += had + gained.max(0.0);
                times.push(run.t[i]);
            }
        }
        for (cf, cg, by) in touch {
            for (j, bodies) in by.iter().enumerate() {
                let (before, now) = (cf.at(i - 1, j).abs(), cf.at(i, j).abs());
                if before <= 0.0 && now > 0.0 && cg.at(i - 1, j) > hold {
                    let had: f64 = bodies.iter().map(|&b| kinetic[(i - 1) * nb + b]).sum();
                    let gained: f64 = bodies.iter().map(|&b| gain[i * nb + b]).sum();
                    acc += had + gained.max(0.0);
                    times.push(run.t[i]);
                }
            }
        }
        // a law's catch (rung Z.3): its force from zero where its gap was open the frame before,
        // the gap read from q through the table ([`law_touch`]); the bodies it reaches as a
        // coupling's, and its bound the coupling's (a given cam or wedge may drive the catch, so
        // the caught body's energy before it does not bound it: 1/2 m dv^2 <= m (v0^2 + v1^2))
        for lt in &laws {
            let (before, now) = (lt.force[i - 1].abs(), lt.force[i].abs());
            if before <= 0.0 && now > 0.0 && lt.gap[i - 1] > hold {
                let next = (i + 1).min(n - 1);
                let sum =
                    |e: &[f64], f: usize| lt.bodies.iter().map(|&b| e[f * nb + b]).sum::<f64>();
                let had = sum(&kinetic, i - 1);
                let now = sum(&kinetic, i).max(sum(&kinetic, next));
                let gained = sum(&gain, i).max(0.0)
                    + if next > i {
                        sum(&gain, next).max(0.0)
                    } else {
                        0.0
                    };
                acc += 2.0 * (had + now) + gained;
                times.push(run.t[i]);
            }
        }
        k[i] = acc.min((inn[i] + st[i]).max(0.0));
    }
    if CATCHES.iter().any(|(n, _)| *n == walked.name) {
        cord_catches(walked, &kinetic, &gain, &mut k, &mut times);
        coupling_catches(walked, &kinetic, &gain, &mut k, &mut times);
    }
    (k, times)
}

/// One law of a run as the walk's catch detector reads it (rung Z.3):
/// its force on b at every frame (tendon.npz's `law_force`), its gap
/// there, `s (q_b - f(q_a))` from the two coordinates' `q` columns through
/// the scene's table ([`Law::at`], wrapped), and the bodies a push between
/// its two coordinates can move (the free joints in either body's chain,
/// as a coupling's).
struct LawTouch {
    force: Vec<f64>,
    gap: Vec<f64>,
    bodies: Vec<usize>,
}

/// Each law of `run` ([`LawTouch`]), the scene's order (`meta.laws`'s);
/// none for a run without `law_force` (rung Z.3: the gap's own column is
/// Z.4's, so the walk computes it).
fn law_touch(run: &Run) -> Vec<LawTouch> {
    let Some(f) = run.arrays.get("law_force") else {
        return Vec::new();
    };
    let (names, links) = links(&run.scene);
    let of = |n: &str| names.iter().position(|x| x == n).unwrap();
    let free = |j: &usize| matches!(links[*j].kind.as_str(), "slide" | "hinge");
    let nb = names.len();
    let laws = Law::all(&run.scene);
    assert_eq!(
        laws.len(),
        f.cols,
        "a law in the scene for each of law_force's columns"
    );
    laws.iter()
        .enumerate()
        .map(|(j, l)| {
            let (qa, qb) = (run.dof("q", &l.body_a), run.dof("q", &l.body_b));
            let joints: Vec<usize> = [of(&l.body_a), of(&l.body_b)]
                .iter()
                .flat_map(|&b| chain_of(&links, b))
                .filter(free)
                .collect();
            LawTouch {
                force: f.col(j),
                gap: qa
                    .iter()
                    .zip(&qb)
                    .map(|(a, b)| l.sense * (b - l.at(*a)[0]))
                    .collect(),
                bodies: (0..nb)
                    .filter(|&y| chain_of(&links, y).iter().any(|j| joints.contains(j)))
                    .collect(),
            }
        })
        .collect()
}

/// A coupling's catches (rung U.3, the owner's ruling 3 (a)), for a run
/// named in [`CATCHES`] only: at each frame where a coupling with a
/// backlash stands at its band's edge and stood inside the band the frame
/// before - the teeth meeting across the play - what the catch can take,
/// added to `k` with [`catches`]' cut, the frame's time to `times`.  The
/// band's state is read from `q`: d = `q_b` - rho `q_a` less its value at
/// the first frame (the lay, the band's centre), at the edge when |d| is
/// within `BAND_EDGE` of b / 2 (the row holds a seated edge to `newton_tol`
/// gam, a few 1e-10 rad on `coupling_backlash`).
///
/// What a catch can take.  Unlike a stop's between two free bodies, the
/// side that drives may be given (`coupling_backlash`'s driver), so the
/// caught body's energy before the catch does not bound it: a body at
/// rest caught by a given driver at rate v takes 1/2 I v^2 of the drive's
/// work.  The catch takes 1/2 m dv^2 of the relative jump dv = v1 - v0 of
/// the bodies it reaches ([`reach`]'s rule: the free joints in either
/// body's chain), and 1/2 m (v1 - v0)^2 <= m (v0^2 + v1^2), so twice their
/// kinetic energy at the frame before and the most at the frame of the
/// catch or the next, plus those two frames' work on them ([`catches`]'
/// gain).  The next frame too: the teeth can reach the edge on a frame and
/// carry the jump in the step after it (`coupling_backlash`'s first touch,
/// at 0.05 s, a whole number of steps and of frames, read at the edge
/// with the driven still at rest).
fn coupling_catches(
    walked: &Walked,
    kinetic: &[f64],
    gain: &[f64],
    k: &mut [f64],
    times: &mut Vec<f64>,
) {
    let run = &walked.run;
    let Some(Json::Array(cs)) = run.scene.get("tendons").and_then(|t| t.get("couplings")) else {
        return;
    };
    let (names, links) = links(&run.scene);
    let of = |n: &str| names.iter().position(|x| x == n).unwrap();
    let free = |j: &usize| matches!(links[*j].kind.as_str(), "slide" | "hinge");
    let nb = names.len();
    let [inn, st_] = ["in", "start"].map(|c| ecol(run, c));
    for c in cs {
        // each coupling's own running sum of its catches' bounds, added to k
        // once a frame (U.3 attempt 1's verifier's note 6: one sum across
        // the couplings would add the first's catches again with the second's)
        let mut acc = 0.0;
        let cp = Coupling::named(&run.scene, st(c, "name"));
        if cp.backlash <= 0.0 {
            continue;
        }
        let edge = cp.backlash / 2.0 * (1.0 - BAND_EDGE);
        let (qa, qb) = (run.dof("q", &cp.a), run.dof("q", &cp.b));
        let d: Vec<f64> = qa.iter().zip(&qb).map(|(a, b)| b - cp.rho * a).collect();
        let joints: Vec<usize> = [of(&cp.a), of(&cp.b)]
            .iter()
            .flat_map(|&b| chain_of(&links, b))
            .filter(free)
            .collect();
        let bodies: Vec<usize> = (0..nb)
            .filter(|&y| chain_of(&links, y).iter().any(|j| joints.contains(j)))
            .collect();
        for i in 1..run.t.len() {
            if (d[i - 1] - d[0]).abs() < edge && (d[i] - d[0]).abs() >= edge {
                let next = (i + 1).min(run.t.len() - 1);
                let sum = |e: &[f64], f: usize| bodies.iter().map(|&b| e[f * nb + b]).sum::<f64>();
                let had = sum(kinetic, i - 1);
                let now = sum(kinetic, i).max(sum(kinetic, next));
                let gained = sum(gain, i).max(0.0)
                    + if next > i {
                        sum(gain, next).max(0.0)
                    } else {
                        0.0
                    };
                acc += 2.0 * (had + now) + gained;
                times.push(run.t[i]);
            }
            k[i] = (k[i] + acc).min((inn[i] + st_[i]).max(0.0));
        }
    }
}

/// The share of a coupling's half band within which [`coupling_catches`]
/// reads it at its edge (rung U.3): the row holds a seated edge to
/// `newton_tol` gam (`gam` = h^2 / mmax: 3.1e-10 rad on `coupling_backlash`,
/// 1.3e-8 of its half band of 0.025 rad), and a frame inside the band
/// stands at least one step's travel from it (the driver at 0.5 rad/s a
/// step of 5e-4 s, 2.5e-4 rad, 1e-2 of it), so 1e-6 parts the two by
/// orders either way.
const BAND_EDGE: f64 = 1e-6;

/// A cord's catches (rung G.3), for a run named in [`CATCHES`] only: at
/// each frame where a segment that carried nothing the frame before pulls,
/// what the stops' catches take ([`catches`]) for the bodies the cord can
/// move ([`cord_reach`]), added to `k` with the same cut, the frame's time
/// to `times`.  A slack cord coming taut on a moving body is caught as a
/// stop catches it, and the walk's first-order model of the step's share
/// (|D h / C| <= [`ORDER_BAND`], the module's doc) does not hold across the
/// catch: the bounce's w h, sqrt(`EA` / (L m)) h, is not small.  On
/// `friction_handover` (the line's `EA` 5900 N, C's `m_C` 6 g, h = 1e-4 s)
/// it lies between sqrt(5900 / (0.58 x 0.006)) x 1e-4 = 0.13, the whole
/// line's rest length L (0.569 to 0.577 m at its catches, the run's `rest`)
/// on C's mass alone, and sqrt(5900 / (1e-3 x 0.006)) x 1e-4 = 3.1 on the
/// line's shortest span, the 1 mm between B's vias (G.3 attempt 4: attempt
/// 3's doc had 1e6 rad/s and w h = 100, and a bounce taken in one or two
/// steps; the run's kinetic energy falls from 0.686 to 0.689 s and from
/// 0.725 to 0.728 s, 3 ms over h = 1e-4 s, 30 steps each).  So the
/// energy a catch takes stays in R (attempt 1's walk without this term,
/// `R` = 1.19e-5 J at 0.7265 s, 3.2 times its bound) and is bounded as a
/// stop's catch is, by what the bodies the cord reaches had and gained.
/// Only for a named run, so that the runs walked before G.3, whose cords
/// also come taut (slack lays, mk2's chains), keep the bound they were held
/// to.
fn cord_catches(
    walked: &Walked,
    kinetic: &[f64],
    gain: &[f64],
    k: &mut [f64],
    times: &mut Vec<f64>,
) {
    let run = &walked.run;
    let Some(p) = run.arrays.get("tension") else {
        return;
    };
    let reach = cord_reach(&run.scene, &run.names("segments"));
    let nb = arr(path(&run.scene, &["bodies"])).len();
    let [inn, st] = ["in", "start"].map(|c| ecol(run, c));
    let mut acc = 0.0;
    for i in 1..run.t.len() {
        let mut caught: Vec<usize> = Vec::new();
        for (j, bodies) in reach.iter().enumerate() {
            if p.at(i - 1, j) <= 0.0 && p.at(i, j) > 0.0 {
                for &b in bodies {
                    if !caught.contains(&b) {
                        caught.push(b);
                    }
                }
            }
        }
        if !caught.is_empty() {
            let had: f64 = caught.iter().map(|&b| kinetic[(i - 1) * nb + b]).sum();
            let gained: f64 = caught.iter().map(|&b| gain[i * nb + b]).sum();
            acc += had + gained.max(0.0);
            times.push(run.t[i]);
        }
        k[i] = (k[i] + acc).min((inn[i] + st[i]).max(0.0));
    }
}

/// Each segment's reach (in tendon.npz's `segments` order, `cable:k`): the
/// bodies its cord's pull can move, every body carried by a joint that is
/// not fixed (a slide, a hinge, or a driven joint: a motor's drum is
/// stopped by the cord it winds) in the chain of a body any of its cable's
/// nodes is on.  A catch on one segment is counted for the whole cable's
/// bodies: a cord over its nodes passes the pull on.
fn cord_reach(scene: &Json, segments: &[String]) -> Vec<Vec<usize>> {
    let (names, links) = links(scene);
    let of = |n: &str| names.iter().position(|x| x == n).unwrap();
    let moving = |j: &usize| matches!(links[*j].kind.as_str(), "slide" | "hinge" | "driven");
    let cables = arr(path(scene, &["tendons", "cables"]));
    segments
        .iter()
        .map(|seg| {
            let cable = seg.rsplit_once(':').map_or(seg.as_str(), |(c, _)| c);
            let c = cables
                .iter()
                .find(|c| st(c, "name") == cable)
                .unwrap_or_else(|| panic!("segment {seg}: no cable {cable}"));
            let joints: Vec<usize> = arr(path(c, &["nodes"]))
                .iter()
                .flat_map(|n| chain_of(&links, of(st(n, "body"))))
                .filter(moving)
                .collect();
            (0..links.len())
                .filter(|&y| chain_of(&links, y).iter().any(|j| joints.contains(j)))
                .collect()
        })
        .collect()
}

/// Each stop's reach (in `scenario.stops`' order), or with `of_what`
/// "contacts" each contact's (rung Y.3, `scenario.contacts`' order): the
/// bodies whose motion a push between its two bodies can change, every body
/// carried by a free joint (a slide or a hinge) in either body's chain.
fn reach(scene: &Json, of_what: &str) -> Vec<Vec<usize>> {
    let model = involve_scene::Scene::from_json(scene, None).unwrap();
    let (names, links) = links(scene);
    let of = |n: &str| names.iter().position(|x| x == n).unwrap();
    let free = |j: &usize| matches!(links[*j].kind.as_str(), "slide" | "hinge");
    // the stops' two bodies, or (rung Y.3) the contacts'
    let pairs: Vec<(&String, &String)> = if of_what == "contacts" {
        model
            .scenario
            .contacts
            .iter()
            .map(|c| (&c.body_a, &c.body_b))
            .collect()
    } else {
        model
            .scenario
            .stops
            .iter()
            .map(|s| (&s.body_a, &s.body_b))
            .collect()
    };
    pairs
        .into_iter()
        .map(|(a, b)| {
            let joints: Vec<usize> = [a, b]
                .iter()
                .flat_map(|b| chain_of(&links, of(b)))
                .filter(free)
                .collect();
            (0..links.len())
                .filter(|&y| chain_of(&links, y).iter().any(|j| joints.contains(j)))
                .collect()
        })
        .collect()
}

/// A trajectory array's value at frame `i`, body `b` (`[frames, bodies,
/// k]`).
fn tv<const K: usize>(traj: &Traj, name: &str, i: usize, b: usize) -> [f64; K] {
    let (shape, data) = &traj[name];
    let at = (i * shape[1] + b) * K;
    std::array::from_fn(|c| data[at + c])
}

/// Each body's kinetic energy at each frame (J, `[frame * bodies + body]`):
/// 1/2 m V^2 + 1/2 w^T I w, V its centre of mass's velocity, w its angular
/// velocity in its own frame (`W` turned back by `Q`), I its `inertia`
/// there.  Their sum is the record's `kinetic` (to 7.7e-16 of it on the
/// catch runs, C.5's measurement).
fn body_kinetic(scene: &Json, traj: &Traj) -> Vec<f64> {
    let (_, links) = links(scene);
    let frames = traj["V"].0[0];
    let mut out = Vec::with_capacity(frames * links.len());
    for i in 0..frames {
        for (b, link) in links.iter().enumerate() {
            let (v, w, q) = (
                tv::<3>(traj, "V", i, b),
                tv::<3>(traj, "W", i, b),
                tv::<4>(traj, "Q", i, b),
            );
            let local = qrot(qinv(q), w);
            let turning: f64 = (0..3)
                .map(|r| {
                    (0..3)
                        .map(|c| local[r] * link.inertia[r][c] * local[c])
                        .sum::<f64>()
                })
                .sum();
            out.push(0.5 * (link.mass * dot(v, v) + turning));
        }
    }
    out
}

/// A load's force (N, the world) at `time`: its table linear between rows
/// and held at its ends (`docs/model.md`, "Loads").
fn load_force(rows: &[[f64; 4]], time: f64) -> [f64; 3] {
    let last = rows.len() - 1;
    let pick = |r: &[f64; 4]| [r[1], r[2], r[3]];
    if time <= rows[0][0] {
        return pick(&rows[0]);
    }
    if time >= rows[last][0] {
        return pick(&rows[last]);
    }
    let k = rows.partition_point(|r| r[0] <= time) - 1;
    let (lo, hi) = (rows[k], rows[k + 1]);
    let x = (time - lo[0]) / (hi[0] - lo[0]);
    std::array::from_fn(|c| lo[c + 1] + (hi[c + 1] - lo[c + 1]) * x)
}

/// The work gravity and the loads did on each body over the frame ending at
/// each frame (J, `[frame * bodies + body]`, zero at frame 0): m g . dX,
/// and for each load on the body its force, the mean of the frame's two
/// ends, dotted with its point's travel (the point in the body's frame
/// taken into the world by `X`, `Q` and the body's `com`).
fn body_gain(scene: &Json, traj: &Traj, t: &[f64]) -> Vec<f64> {
    // the scene as the binary reads it: gravity and a load's point filled in
    // where left out
    let model = involve_scene::Scene::from_json(scene, None).unwrap();
    let (names, links) = links(scene);
    let bodies = arr(path(scene, &["bodies"]));
    let g = model.scenario.gravity;
    let nb = links.len();
    let com = |b: usize| given(&bodies[b], "com").map_or([0.0; 3], v3);
    // each load: its body, its point in the body's frame, its table
    let loads: Vec<_> = model
        .scenario
        .loads
        .iter()
        .map(|l| {
            let b = names.iter().position(|n| *n == l.body).unwrap();
            (b, l.point.unwrap_or_else(|| com(b)), l.force.as_slice())
        })
        .collect();
    let world = |i: usize, b: usize, point: [f64; 3]| {
        add(
            tv::<3>(traj, "X", i, b),
            qrot(tv::<4>(traj, "Q", i, b), sub(point, com(b))),
        )
    };
    let mut out = vec![0.0; t.len() * nb];
    for i in 1..t.len() {
        for (b, link) in links.iter().enumerate() {
            let dx = sub(tv::<3>(traj, "X", i, b), tv::<3>(traj, "X", i - 1, b));
            out[i * nb + b] = link.mass * dot(g, dx);
        }
        for (b, point, rows) in &loads {
            let force = scale(0.5, add(load_force(rows, t[i - 1]), load_force(rows, t[i])));
            let dp = sub(world(i, *b, *point), world(i - 1, *b, *point));
            out[i * nb + b] += dot(force, dp);
        }
    }
    out
}

/// A field of a body that the format lets be left out or `null`.
fn given<'a>(b: &'a Json, k: &str) -> Option<&'a Json> {
    b.get(k).filter(|v| !matches!(v, Json::Null))
}

/// A body as the corner derivation reads it: its joint (`kind`, the
/// `parent`'s index, the pivot, the turn and the unit axis at the scene's
/// pose, all in the world) and what resists its motion (`mass`, the `com`
/// in the scene's pose in the world, `inertia` about it in the body's frame,
/// zero when left out: `docs/model.md`, "Bodies and their joints").
struct Link {
    kind: String,
    parent: Option<usize>,
    pivot: [f64; 3],
    turn: [f64; 4],
    axis: [f64; 3],
    mass: f64,
    com: [f64; 3],
    inertia: [[f64; 3]; 3],
}

fn links(scene: &Json) -> (Vec<String>, Vec<Link>) {
    let bodies = arr(path(scene, &["bodies"]));
    let names: Vec<String> = bodies.iter().map(|b| st(b, "name").to_string()).collect();
    let links = bodies
        .iter()
        .map(|b| {
            let pivot = given(b, "position").map_or([0.0; 3], v3);
            let turn = given(b, "quaternion").map_or([0.0, 0.0, 0.0, 1.0], |q| {
                let a = common::nums(q);
                let n = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2] + a[3] * a[3]).sqrt();
                [a[0] / n, a[1] / n, a[2] / n, a[3] / n]
            });
            let axis = given(b, "axis").map_or([0.0; 3], |a| scale(1.0 / norm(v3(a)), v3(a)));
            let inertia = given(b, "inertia").map_or([[0.0; 3]; 3], |i| {
                let flat: Vec<f64> = match i {
                    Json::Array(rows) if rows.iter().all(|r| matches!(r, Json::Array(_))) => {
                        rows.iter().flat_map(common::nums).collect()
                    }
                    _ => common::nums(i),
                };
                assert_eq!(flat.len(), 9, "an inertia is 3x3");
                [
                    [flat[0], flat[1], flat[2]],
                    [flat[3], flat[4], flat[5]],
                    [flat[6], flat[7], flat[8]],
                ]
            });
            let com = add(pivot, qrot(turn, given(b, "com").map_or([0.0; 3], v3)));
            Link {
                kind: st(b, "kind").to_string(),
                parent: given(b, "parent").map(|p| {
                    let p = p.as_str().unwrap();
                    names.iter().position(|n| n == p).unwrap()
                }),
                pivot,
                turn,
                axis,
                mass: given(b, "mass").map_or(0.0, num),
                com,
                inertia,
            }
        })
        .collect();
    (names, links)
}

/// The links with each `universal` body split into the two hinges in series it is (rung AC.4;
/// AC.0-derive section 4, `R_own = rot(a, alpha) rot(b, beta)`, Drake's `UniversalJoint`): an
/// outer hinge about its `axis_a` through its `point`, on the body's parent, with no mass,
/// appended and named `<body>:a`, and the body itself a hinge about its `axis_b` through the
/// point, on the outer one, so its `b` turns about `axis_b` as `a` carries it.  The corners'
/// derivation reads a coordinate a link; a drive `on: "a"` gives the outer one
/// ([`given_motions`]).  Every other link as it was.
fn split_universals(
    scene: &Json,
    mut names: Vec<String>,
    mut links: Vec<Link>,
) -> (Vec<String>, Vec<Link>) {
    let bodies = arr(path(scene, &["bodies"]));
    for (i, b) in bodies.iter().enumerate() {
        if st(b, "kind") != "universal" {
            continue;
        }
        let point = v3(path(b, &["point"]));
        let unit = |k: &str| {
            let a = v3(path(b, &[k]));
            scale(1.0 / norm(a), a)
        };
        let outer = links.len();
        links.push(Link {
            kind: "hinge".into(),
            parent: links[i].parent,
            pivot: point,
            turn: [0.0, 0.0, 0.0, 1.0],
            axis: unit("axis_a"),
            mass: 0.0,
            com: point,
            inertia: [[0.0; 3]; 3],
        });
        names.push(format!("{}:a", names[i]));
        let inner = &mut links[i];
        inner.kind = "hinge".into();
        inner.parent = Some(outer);
        inner.pivot = point;
        inner.axis = unit("axis_b");
    }
    (names, links)
}

/// x -> a(b(x)) for rigid motions (the turn, then the shift).
fn compose(a: ([f64; 4], [f64; 3]), b: ([f64; 4], [f64; 3])) -> ([f64; 4], [f64; 3]) {
    (qmul(a.0, b.0), add(qrot(a.0, b.1), a.1))
}

/// The rigid motion that takes body `body` from the scene's pose to its pose
/// at the coordinates `coords` (`docs/model.md`, "Parents and chains": its
/// parent's motion after its own joint's, the joint's axis and pivot taken
/// at the scene's pose).
fn pose(links: &[Link], coords: &[f64], body: usize) -> ([f64; 4], [f64; 3]) {
    let link = &links[body];
    let own = match link.kind.as_str() {
        "slide" => ([0.0, 0.0, 0.0, 1.0], scale(coords[body], link.axis)),
        "hinge" | "driven" => {
            let half = coords[body] / 2.0;
            let v = scale(half.sin(), link.axis);
            let turn = [v[0], v[1], v[2], half.cos()];
            (turn, sub(link.pivot, qrot(turn, link.pivot)))
        }
        _ => ([0.0, 0.0, 0.0, 1.0], [0.0; 3]),
    };
    match link.parent {
        Some(p) => compose(pose(links, coords, p), own),
        None => own,
    }
}

/// A coordinate's given motion: an `angle` table's rows (linear between
/// them, held outside), or a `velocity` drive's rate from t zero.
enum Given {
    Table(Vec<(f64, f64)>),
    Rate(f64),
}

impl Given {
    /// The coordinate at time `time`.
    fn at(&self, time: f64) -> f64 {
        match self {
            Given::Rate(rate) => rate * time,
            Given::Table(rows) => {
                let last = rows.len() - 1;
                if time <= rows[0].0 {
                    return rows[0].1;
                }
                if time >= rows[last].0 {
                    return rows[last].1;
                }
                let k = rows.partition_point(|r| r.0 <= time) - 1;
                let (lo, hi) = (rows[k], rows[k + 1]);
                lo.1 + (hi.1 - lo.1) * (time - lo.0) / (hi.0 - lo.0)
            }
        }
    }
}

/// A jump of a given rate: its time, the body's index, the jump.
type Jump = (f64, usize, f64);

/// The scene's given coordinates (a body's index and its motion) and the
/// jumps of their rates, as [`corners`]'s doc says.
fn given_motions(scene: &Json, names: &[String]) -> (Vec<(usize, Given)>, Vec<Jump>) {
    let drives: Vec<&Json> = scene.get("drives").map_or(&[][..], arr).iter().collect();
    let kind = |d: &Json| {
        d.get("type")
            .and_then(Json::as_str)
            .unwrap_or_default()
            .to_string()
    };
    // a drive `on` a universal's first axis gives [`split_universals`]' outer link (rung AC.4),
    // named `<body>:a`; every other drive its body
    let of = |d: &Json| {
        let body = st(d, "body");
        let outer = format!("{body}:a");
        let on_a = d.get("on").and_then(Json::as_str) == Some("a");
        names
            .iter()
            .position(|n| on_a && *n == outer)
            .or_else(|| names.iter().position(|n| n == body))
            .unwrap()
    };
    let mut given = Vec::new();
    let mut jumps = Vec::new();
    for d in &drives {
        let body = of(d);
        match kind(d).as_str() {
            "angle" => {
                let rows: Vec<(f64, f64)> = arr(path(d, &["angle"]))
                    .iter()
                    .map(|r| {
                        let r = common::nums(r);
                        (r[0], r[1])
                    })
                    .collect();
                // a motor on the joint takes over at the table's end
                let motor = drives.iter().any(|e| of(e) == body && kind(e) == "motor");
                // each rate with its own rounding (C.5b, C.4b's verifier's latent
                // fault): the rest either side of the table is exact
                let mut rate = vec![(0.0, 0.0)];
                for w in rows.windows(2) {
                    assert!(w[1].0 > w[0].0, "an angle table's times increase");
                    rate.push(rate_and_rounding(w[0], w[1]));
                }
                if !motor {
                    rate.push((0.0, 0.0));
                }
                for (k, row) in rows.iter().enumerate() {
                    if let (Some(&(before, u0)), Some(&(after, u1))) =
                        (rate.get(k), rate.get(k + 1))
                        && (after - before).abs() > FLOOR_ULPS * (u0 + u1)
                    {
                        jumps.push((row.0, body, after - before));
                    }
                }
                given.push((body, Given::Table(rows)));
            }
            "velocity" => {
                let rate = num(path(d, &["velocity"]));
                jumps.push((0.0, body, rate));
                given.push((body, Given::Rate(rate)));
            }
            "motor" => {
                if let Some(rate) = motor_start(scene, d, body) {
                    jumps.push((0.0, body, rate));
                }
            }
            _ => {}
        }
    }
    (given, jumps)
}

/// A motor that starts at speed (rung G.3): its no-load rate at its duty at
/// t zero, where that duty is not zero, no `angle` table on its joint comes
/// first, and its spin-up's time constant, `I w0 / T_stall` (I its body's
/// inertia about the joint, w0 its `noload_speed`, `T_stall` its
/// `stall_torque`), is under the scene's step.  There backward Euler takes
/// the spin-up in one step at any step the walk takes, as it takes a
/// `velocity` drive's jump from rest, and the most it takes is 1/2 I (duty
/// w0)^2: each step's loss is 1/2 I dw^2 for its own change of rate dw, and
/// the changes of a monotone spin-up sum to the duty's rate.
/// `chain_catch`'s drum: I = 2e-7 kg m^2, w0 = 40 rad/s, `T_stall` = 0.3 N m,
/// so 2.7e-5 s under its 1e-4 s, at duty -0.005 from t zero: 4.0e-9 J,
/// the drum's kinetic energy at its first frame, and R 1.25e-9 J there
/// against its balance's 2.6e-9.  None for every motor walked before G.3:
/// mk2's start at duty 0 or on its angle table, the lever's (docs/4-lever)
/// spins up over 8 ms.
fn motor_start(scene: &Json, d: &Json, body: usize) -> Option<f64> {
    let on_table = scene.get("drives").map_or(&[][..], arr).iter().any(|e| {
        st(e, "body") == st(d, "body") && e.get("type").and_then(Json::as_str) == Some("angle")
    });
    let duty = match d.get("duty") {
        Some(Json::Array(rows)) => rows.first().map_or(0.0, |r| common::nums(r)[1]),
        Some(v) => num(v),
        None => 1.0,
    };
    if on_table || duty == 0.0 {
        return None;
    }
    let (_, links) = links(scene);
    let mut unit = vec![0.0; links.len()];
    unit[body] = 1.0;
    let inertia = 2.0 * jump_energy(&links, &vec![0.0; links.len()], &unit);
    let (w0, stall) = (
        num(path(d, &["noload_speed"])),
        num(path(d, &["stall_torque"])),
    );
    (inertia * w0 / stall < step_of(scene)).then_some(duty * w0)
}

/// An angle table's rate between two rows (t0, a0) and (t1, a1), and the
/// rounding it carries in epsilons' worth, so that a jump between two rates
/// is a corner only past the rounding both carry (C.5b, C.4b's verifier's
/// latent fault: the threshold was `FLOOR_ULPS` eps of the larger rate,
/// which a table at large angles exceeds by its rounding alone).  The rate
/// is (a1 - a0) / (t1 - t0) of four doubles, each the written number
/// rounded, so each carries up to eps / 2 of itself: the angles' share over
/// dt = t1 - t0 is eps (|a0| + |a1|) / 2 dt, the times' share |rate| eps
/// (|t0| + |t1|) / 2 dt, and the subtraction and the division one eps of
/// the rate.  On a linear table at 1,000 rad rising 1 rad a second in rows
/// 0.01 s apart, the rate's rounding is 1e5 eps, 2.2e-11 rad/s, where 16
/// eps of the rate was 3.6e-15 rad/s: the rate's jumps from row to row, up
/// to about 1e-11 rad/s from the angles' rounding alone, would each have
/// been a corner (of order 1e-27 J on a small part) that the run had to be
/// named for (`linear_table_at_large_angles_has_no_corners`).  The golden
/// runs had such corners already, where a table runs linear after its ramp:
/// with this rule 14 of them count fewer (L5/stroke 9,063 to 1,503, T1's
/// drum runs 3,160 to 1,002, its tackles 2,068 to 501, its work runs 3,234
/// to 1,602, `T2/r4_stroke` 2,226 to 1,504), the corners' energy the same to
/// the four digits the walk prints and every share unchanged (C.5b's walk,
/// its log not kept).
fn rate_and_rounding((t0, a0): (f64, f64), (t1, a1): (f64, f64)) -> (f64, f64) {
    let dt = t1 - t0;
    let rate = (a1 - a0) / dt;
    let rounding = f64::EPSILON
        * ((a0.abs() + a1.abs()) / (2.0 * dt)
            + rate.abs() * ((t0.abs() + t1.abs()) / (2.0 * dt) + 1.0));
    (rate, rounding)
}

/// 1/2 dv^T M dv at the coordinates `coords`: each body a jump `dv` of the
/// given joints in its chain moves, its mass at its centre of mass and its
/// `inertia` about it, each given joint turning it about (or moving it
/// along) its axis as its parent's motion carries that axis.
fn jump_energy(links: &[Link], coords: &[f64], dv: &[f64]) -> f64 {
    let mut energy = 0.0;
    for (body, link) in links.iter().enumerate() {
        let chain = chain_of(links, body);
        if link.mass == 0.0 && link.inertia == [[0.0; 3]; 3] || chain.iter().all(|j| dv[*j] == 0.0)
        {
            continue;
        }
        let moved = pose(links, coords, body);
        let com = add(qrot(moved.0, link.com), moved.1);
        let (mut vel, mut spin) = ([0.0; 3], [0.0; 3]);
        for &j in chain.iter().filter(|j| dv[**j] != 0.0) {
            let carry = links[j]
                .parent
                .map_or(([0.0, 0.0, 0.0, 1.0], [0.0; 3]), |p| pose(links, coords, p));
            let axis = qrot(carry.0, links[j].axis);
            if links[j].kind == "slide" {
                vel = add(vel, scale(dv[j], axis));
            } else {
                let pivot = add(qrot(carry.0, links[j].pivot), carry.1);
                vel = add(vel, scale(dv[j], cross(axis, sub(com, pivot))));
                spin = add(spin, scale(dv[j], axis));
            }
        }
        // the spin in the body's frame, against its inertia there
        let local = qrot(qinv(qmul(moved.0, link.turn)), spin);
        let turning: f64 = (0..3)
            .map(|r| {
                (0..3)
                    .map(|c| local[r] * link.inertia[r][c] * local[c])
                    .sum::<f64>()
            })
            .sum();
        energy += 0.5 * (link.mass * dot(vel, vel) + turning);
    }
    energy
}

/// A body and the bodies above it, itself first.
fn chain_of(links: &[Link], body: usize) -> Vec<usize> {
    let mut chain = vec![body];
    let mut at = body;
    while let Some(p) = links[at].parent {
        chain.push(p);
        at = p;
    }
    chain
}

/// The given motion's corners: each time where a velocity the scene gives
/// jumps (`docs/model.md`, "Drives": an `angle` table is linear between its
/// rows and held outside them, so its rate jumps at each row, from rest at
/// its first and back to rest at its last unless a `motor` on the joint
/// takes over there; a `velocity` drive is its rate from t zero, a jump
/// from rest), with the energy the jump takes, 1/2 dv^T M dv: dv the jumps
/// at that time over the given coordinates, M their generalised mass at the
/// pose the drives give then (each body their chain moves: its mass at its
/// centre of mass and its `inertia` about it).  Backward Euler meets a jump
/// dv in one step: the drive's work over that step is dv^T M v1 and the
/// kinetic energy's change dv^T M (v0 + v1) / 2, v0 and v1 the rates before
/// and after, so the step takes 1/2 dv^T M dv whatever its length, as a
/// stop's catch does.  A jump under `FLOOR_ULPS` times the rounding the
/// rates either side carry ([`rate_and_rounding`]: their angles' and times'
/// over the rows' spacing) is the table's rounding, not a corner, and a jump of a body with no
/// mass about its joint takes nothing.
///
/// A free coordinate in a chain with a given one takes part of the jump
/// (rung U.3, `coupling_arm`: two gears on a given arm), and so does one a
/// rigid coupling (backlash 0) joins to such a coordinate or to a given
/// one.  Their jumps are Kelvin's (Gauss's principle for impulsive motion):
/// of every jump the workless constraints allow (each rigid coupling's
/// `dv_b = rho dv_a`), the one whose 1/2 dv^T M dv is least ([`kelvin`]), and
/// backward Euler's step across the corner takes that energy, as it takes
/// a given joint's alone (the drive's work dv^T M v1 less the kinetic
/// change, the constraints' impulses doing no work at v1).  Before U.3 the
/// derivation refused such a coordinate; no run before it had one.  A
/// coupling with a backlash is taken as parting at the corner, not carrying
/// the jump: true of `coupling_backlash`'s three (its driver's start, with
/// the teeth apart at the lay's centred band, and its turn and its stop,
/// each moving the driver away from the flank it drove).
fn corners(scene: &Json) -> Vec<(f64, f64)> {
    let (names, links) = links(scene);
    // a universal's two coordinates as two hinges (rung AC.4)
    let (names, links) = split_universals(scene, names, links);
    let (given, mut jumps) = given_motions(scene, &names);
    // (rung W.8) a motor that starts at speed ([`motor_start`]) jumps its joint as a given
    // motion does: the coordinates its chain and its loops move take their share of the jump
    // by Kelvin's least energy, and its own jump is held, not chosen
    let is_given = |j: usize| given.iter().any(|g| g.0 == j) || jumps.iter().any(|x| x.1 == j);
    // a free coordinate: a slide or a hinge no drive gives (a `velocity` drive gives a slide)
    let free = |j: usize| matches!(links[j].kind.as_str(), "slide" | "hinge") && !is_given(j);
    let at = |n: &str| names.iter().position(|x| x == n).unwrap();
    let rigid: Vec<(usize, usize, f64)> =
        match scene.get("tendons").and_then(|t| t.get("couplings")) {
            Some(Json::Array(cs)) => cs
                .iter()
                .map(|c| Coupling::named(scene, st(c, "name")))
                .filter(|c| c.backlash <= 0.0)
                .map(|c| (at(&c.a), at(&c.b), c.rho))
                .collect(),
            _ => Vec::new(),
        };
    // (rung W.3) the pins: a loop a given or moved coordinate reaches moves every free
    // coordinate on its two bodies' chains, and holds their jumps to its rows
    let pins = corner_pins(scene, &names, &links);
    let mut moved: Vec<usize> = Vec::new();
    for body in 0..names.len() {
        let chain = chain_of(&links, body);
        if chain.iter().any(|j| is_given(*j)) {
            for &j in &chain {
                if free(j) && !moved.contains(&j) {
                    moved.push(j);
                }
            }
        }
    }
    loop {
        let reached = |j: usize| is_given(j) || moved.contains(&j);
        let next = rigid
            .iter()
            .find_map(|&(a, b, _)| {
                if reached(a) && free(b) && !moved.contains(&b) {
                    Some(b)
                } else if reached(b) && free(a) && !moved.contains(&a) {
                    Some(a)
                } else {
                    None
                }
            })
            .or_else(|| {
                pins.iter().find_map(|p| {
                    let on = p.coords(&links);
                    if on.iter().any(|&j| reached(j)) {
                        on.into_iter().find(|&j| free(j) && !moved.contains(&j))
                    } else {
                        None
                    }
                })
            });
        match next {
            Some(j) => moved.push(j),
            None => break,
        }
    }
    jumps.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out = Vec::new();
    let mut next = 0;
    while next < jumps.len() {
        let time = jumps[next].0;
        let mut dv = vec![0.0; links.len()];
        // two tables' rows at one time are one number: a corner together
        while next < jumps.len() && jumps[next].0.total_cmp(&time).is_eq() {
            dv[jumps[next].1] += jumps[next].2;
            next += 1;
        }
        let mut coords = vec![0.0; links.len()];
        for (body, motion) in &given {
            coords[*body] = motion.at(time);
        }
        // (rung W.3) a loop's free coordinates where its pins close at that time
        if !pins.is_empty() {
            coords = closed_pose(&links, &pins, &given, &moved, time);
        }
        let energy = if moved.is_empty() {
            jump_energy(&links, &coords, &dv)
        } else {
            kelvin(&links, &coords, &dv, &moved, (&rigid, &pins))
        };
        if energy > 0.0 {
            out.push((time, energy));
        }
    }
    out
}

/// A pin as the corner derivation reads it (rung W.3): its two bodies'
/// indices and points (each in its body's frame) and the two directions of
/// its rows, normal to its axis (taken to the world by `body_a`'s scene
/// pose; a planar loop never turns it, the solver's `crate::loops`).
struct CornerPin {
    a: usize,
    pa: [f64; 3],
    b: usize,
    pb: [f64; 3],
    t: [[f64; 3]; 2],
}

impl CornerPin {
    /// The coordinates its rows read: every body on its two bodies' chains.
    fn coords(&self, links: &[Link]) -> Vec<usize> {
        let mut on = chain_of(links, self.a);
        for j in chain_of(links, self.b) {
            if !on.contains(&j) {
                on.push(j);
            }
        }
        on
    }

    /// Its point on `body` (`p` in that body's frame) in the world at `coords`.
    fn world(links: &[Link], coords: &[f64], body: usize, p: [f64; 3]) -> [f64; 3] {
        let at = add(links[body].pivot, qrot(links[body].turn, p));
        let m = pose(links, coords, body);
        add(qrot(m.0, at), m.1)
    }

    /// Its gap, a's point less b's, in the world at `coords`.
    fn gap(&self, links: &[Link], coords: &[f64]) -> [f64; 3] {
        sub(
            Self::world(links, coords, self.a, self.pa),
            Self::world(links, coords, self.b, self.pb),
        )
    }

    /// The gap's rate at `coords` under the coordinate rates `dv`: each
    /// body's point's velocity, as [`jump_energy`] moves a body's centre.
    fn gap_rate(&self, links: &[Link], coords: &[f64], dv: &[f64]) -> [f64; 3] {
        let vel = |body: usize, p: [f64; 3]| {
            let x = Self::world(links, coords, body, p);
            chain_of(links, body)
                .into_iter()
                .filter(|&j| dv[j] != 0.0)
                .fold([0.0; 3], |v, j| {
                    let carry = links[j]
                        .parent
                        .map_or(([0.0, 0.0, 0.0, 1.0], [0.0; 3]), |q| pose(links, coords, q));
                    let axis = qrot(carry.0, links[j].axis);
                    if links[j].kind == "slide" {
                        add(v, scale(dv[j], axis))
                    } else if matches!(links[j].kind.as_str(), "hinge" | "driven") {
                        let pivot = add(qrot(carry.0, links[j].pivot), carry.1);
                        add(v, scale(dv[j], cross(axis, sub(x, pivot))))
                    } else {
                        v
                    }
                })
        };
        sub(vel(self.a, self.pa), vel(self.b, self.pb))
    }
}

/// The scene's pins for the corner derivation (rung W.3): `t1` = unit(n x
/// `e_k`), `e_k` the world axis of n's smallest component, `t2` = n x `t1`,
/// as the solver makes them.
#[expect(
    clippy::many_single_char_names,
    reason = "the pin's bodies, axis and directions, named as in the solver's doc"
)]
fn corner_pins(scene: &Json, names: &[String], links: &[Link]) -> Vec<CornerPin> {
    let Some(Json::Array(ps)) = scene.get("tendons").and_then(|t| t.get("pins")) else {
        return Vec::new();
    };
    let at = |n: &str| names.iter().position(|x| x == n).unwrap();
    ps.iter()
        .map(|p| {
            let (a, b) = (at(st(p, "body_a")), at(st(p, "body_b")));
            let n = qrot(links[a].turn, v3(path(p, &["axis"])));
            let n = scale(1.0 / norm(n), n);
            let k = (0..3)
                .min_by(|&i, &j| n[i].abs().total_cmp(&n[j].abs()))
                .unwrap();
            let mut e = [0.0; 3];
            e[k] = 1.0;
            let t1 = cross(n, e);
            let t1 = scale(1.0 / norm(t1), t1);
            CornerPin {
                a,
                pa: v3(path(p, &["point_a"])),
                b,
                pb: v3(path(p, &["point_b"])),
                t: [t1, cross(n, t1)],
            }
        })
        .collect()
}

/// How many steps [`closed_pose`] follows the given motion in, each closed
/// by Newton from the last: a turn of the crank in 512 steps of 0.7 deg,
/// within each of which the loop's Newton starts 1e-4 of its angle off (a
/// quadratic step's 1e-8, then the float's floor).
const CLOSURE_STEPS: usize = 512;

/// The coordinates at `time` with the loops closed (rung W.3): the given
/// coordinates at their motions' values, the loops' free coordinates
/// (`moved`) where every pin's two in-plane rows are zero, followed from the
/// scene's pose (q = 0, where the reader holds every pin closed) along the
/// given motion in [`CLOSURE_STEPS`] steps, each closed by Newton's least
/// norm step (the rows' Jacobian from [`CornerPin::gap_rate`], exact) to
/// 1e-15 m.  A loop that does not close is a derivation that cannot be
/// made: it fails by name.
fn closed_pose(
    links: &[Link],
    pins: &[CornerPin],
    given: &[(usize, Given)],
    moved: &[usize],
    time: f64,
) -> Vec<f64> {
    let mut coords = vec![0.0; links.len()];
    let unknowns: Vec<usize> = moved
        .iter()
        .copied()
        .filter(|j| pins.iter().any(|p| p.coords(links).contains(j)))
        .collect();
    let nr = 2 * pins.len();
    let path_at = |k: usize| {
        // first from 0 to the motions' values at t = 0, then along them to `time`
        let half = CLOSURE_STEPS / 2;
        given
            .iter()
            .map(|(body, g)| {
                let v = if k <= half {
                    g.at(0.0) * f64::from(u32::try_from(k).unwrap())
                        / f64::from(u32::try_from(half).unwrap())
                } else {
                    g.at(time * f64::from(u32::try_from(k - half).unwrap())
                        / f64::from(u32::try_from(half).unwrap()))
                };
                (*body, v)
            })
            .collect::<Vec<_>>()
    };
    for k in 1..=CLOSURE_STEPS {
        for (body, v) in path_at(k) {
            coords[body] = v;
        }
        for _ in 0..50 {
            let r: Vec<f64> = pins
                .iter()
                .flat_map(|p| {
                    let g = p.gap(links, &coords);
                    [dot(p.t[0], g), dot(p.t[1], g)]
                })
                .collect();
            if r.iter().all(|x| x.abs() <= 1e-15) {
                break;
            }
            // J (nr x unknowns), the least-norm step J^T (J J^T)^-1 (-r)
            let jac: Vec<Vec<f64>> = pins
                .iter()
                .flat_map(|p| {
                    let cols: Vec<[f64; 3]> = unknowns
                        .iter()
                        .map(|&f| {
                            let mut e = vec![0.0; links.len()];
                            e[f] = 1.0;
                            p.gap_rate(links, &coords, &e)
                        })
                        .collect();
                    [0, 1].map(|j| cols.iter().map(|c| dot(p.t[j], *c)).collect::<Vec<f64>>())
                })
                .collect();
            let mut m: Vec<Vec<f64>> = (0..nr)
                .map(|i| {
                    let mut row: Vec<f64> = (0..nr)
                        .map(|j| jac[i].iter().zip(&jac[j]).map(|(x, y)| x * y).sum())
                        .collect();
                    row.push(-r[i]);
                    row
                })
                .collect();
            for col in 0..nr {
                let p = (col..nr)
                    .max_by(|&x, &y| m[x][col].abs().total_cmp(&m[y][col].abs()))
                    .unwrap();
                m.swap(col, p);
                assert!(
                    m[col][col].abs() > 0.0,
                    "the loop's rows lose rank on the given motion's path at {time} s"
                );
                let pivot = m[col].clone();
                for (i, row) in m.iter_mut().enumerate() {
                    if i != col {
                        let f = row[col] / pivot[col];
                        for (x, q) in row[col..].iter_mut().zip(&pivot[col..]) {
                            *x -= f * q;
                        }
                    }
                }
            }
            let y: Vec<f64> = (0..nr).map(|i| m[i][nr] / m[i][i]).collect();
            for (c, &f) in unknowns.iter().enumerate() {
                coords[f] += (0..nr).map(|i| jac[i][c] * y[i]).sum::<f64>();
            }
        }
        let worst = pins
            .iter()
            .map(|p| norm(p.gap(links, &coords)))
            .fold(0.0, f64::max);
        assert!(
            worst <= 1e-12,
            "the loop does not close on the given motion's path at {time} s: a pin open by {worst} m"
        );
    }
    coords
}

/// The least jump energy 1/2 dv^T M dv over the free coordinates `moved`,
/// the given jumps `dv` held, subject to each rigid coupling (a, b, rho)
/// with an end among them, `dv_b = rho dv_a` (rung U.3, [`corners`]'s
/// Kelvin).  E is a quadratic form in dv ([`jump_energy`]), so its matrix
/// on `moved` and its cross term with the given jumps are exact by
/// polarisation, `A_fg = E(e_f + e_g) - E(e_f) - E(e_g)` and `c_f = E(dv +
/// e_f) - E(dv) - E(e_f)`; the minimum of `E(dv) + c . x + x^T A x / 2`
/// under `C x = d` is the KKT system `[[A, C^T], [C, 0]] [x, mu] = [-c,
/// d]`, solved by Gaussian elimination with partial pivoting (a handful of
/// unknowns).
#[expect(
    clippy::many_single_char_names,
    reason = "the derivation's quantities, named as in the doc"
)]
fn kelvin(
    links: &[Link],
    coords: &[f64],
    dv: &[f64],
    moved: &[usize],
    (rigid, pins): (&[(usize, usize, f64)], &[CornerPin]),
) -> f64 {
    let e = |v: &[f64]| jump_energy(links, coords, v);
    let unit = |f: usize| {
        let mut v = vec![0.0; links.len()];
        v[f] = 1.0;
        v
    };
    let nf = moved.len();
    let rows: Vec<&(usize, usize, f64)> = rigid
        .iter()
        .filter(|(a, b, _)| moved.contains(a) || moved.contains(b))
        .collect();
    // (rung W.3) each pin a moved coordinate is on: its two rows, t_j . (the jump's velocity of
    // its point on a less on b) = 0, a moved coordinate's column, the given jumps' value to
    // the right
    let held: Vec<&CornerPin> = pins
        .iter()
        .filter(|p| p.coords(links).iter().any(|j| moved.contains(j)))
        .collect();
    let n = nf + rows.len() + 2 * held.len();
    let mut m = vec![vec![0.0; n + 1]; n];
    let e0 = e(dv);
    for (i, &f) in moved.iter().enumerate() {
        let ef = e(&unit(f));
        for (k, &g) in moved.iter().enumerate() {
            m[i][k] = if i == k {
                2.0 * ef
            } else {
                let both: Vec<f64> = unit(f).iter().zip(unit(g)).map(|(x, y)| x + y).collect();
                e(&both) - ef - e(&unit(g))
            };
        }
        let mut plus = dv.to_vec();
        plus[f] += 1.0;
        m[i][n] = -(e(&plus) - e0 - ef);
    }
    for (r, &&(a, b, rho)) in rows.iter().enumerate() {
        // dv_b - rho dv_a = 0: a moved end's column, a given end's value to the right
        let row = nf + r;
        for (j, w) in [(b, 1.0), (a, -rho)] {
            if let Some(i) = moved.iter().position(|&f| f == j) {
                m[row][i] = w;
                m[i][row] = w;
            } else {
                m[row][n] -= w * dv[j];
            }
        }
    }
    for (k, p) in held.iter().enumerate() {
        for (j, t) in p.t.iter().enumerate() {
            let row = nf + rows.len() + 2 * k + j;
            for (i, &f) in moved.iter().enumerate() {
                let mut e = vec![0.0; links.len()];
                e[f] = 1.0;
                let w = dot(*t, p.gap_rate(links, coords, &e));
                m[row][i] = w;
                m[i][row] = w;
            }
            let mut given = dv.to_vec();
            for &f in moved {
                given[f] = 0.0;
            }
            m[row][n] -= dot(*t, p.gap_rate(links, coords, &given));
        }
    }
    for col in 0..n {
        let p = (col..n)
            .max_by(|&x, &y| m[x][col].abs().total_cmp(&m[y][col].abs()))
            .unwrap();
        m.swap(col, p);
        assert!(
            m[col][col].abs() > 0.0,
            "the corner's jump is not determined: a moved coordinate with no mass and no coupling"
        );
        let pivot = m[col].clone();
        for (r, row) in m.iter_mut().enumerate() {
            if r != col {
                let k = row[col] / pivot[col];
                for (x, p) in row[col..].iter_mut().zip(&pivot[col..]) {
                    *x -= k * p;
                }
            }
        }
    }
    let mut full = dv.to_vec();
    for (i, &f) in moved.iter().enumerate() {
        full[f] = m[i][n] / m[i][i];
    }
    e(&full)
}

/// `x <= bound`, false for a NaN: what a share or a sign must meet.
fn within(x: f64, bound: f64) -> bool {
    x <= bound
}

/// What one run's record says of itself: the identity's and the start's
/// worst share of their rounding, the least node, damp and slide, and
/// summary.md's energy line against the last frame (the entries that
/// differ).
struct Record {
    identity: f64,
    start: f64,
    least: [f64; 3],
    /// How far slide went below minus the run's floor at its worst (zero
    /// when it never did): a joint's friction work is held at or above
    /// zero to the floor, since its sum rounds as every account does (T1/work
    /// books -5.5e-27 J).
    slide_past_floor: f64,
    summary: Vec<String>,
}

fn record(w: &Walked) -> Record {
    let run = &w.run;
    let [inn, nd, dp, sl, kin, el, st, bal] = [
        "in", "node", "damp", "slide", "kinetic", "elastic", "start", "balance",
    ]
    .map(|k| ecol(run, k));
    let share = |dev: f64, unit: f64| {
        if dev == 0.0 {
            0.0
        } else if unit > 0.0 {
            dev / unit
        } else {
            f64::INFINITY
        }
    };
    let mut identity = 0.0_f64;
    let mut start = share(
        (st[0] - (kin[0] + el[0])).abs(),
        FLOOR_ULPS / 4.0 * f64::EPSILON * st[0].abs(),
    );
    for i in 0..run.t.len() {
        let diss = nd[i] + dp[i] + sl[i];
        let dev = (bal[i] - (inn[i] - (kin[i] + el[i] - st[i]) - diss)).abs();
        let m = inn[i]
            .abs()
            .max(kin[i] + el[i])
            .max(st[i].abs())
            .max(diss.abs())
            .max(bal[i].abs());
        identity = identity.max(share(dev, FLOOR_ULPS / 2.0 * f64::EPSILON * m));
        // the start is one number for the run
        start = start.max(share((st[i] - st[0]).abs(), f64::MIN_POSITIVE));
    }
    let least = [&nd, &dp, &sl].map(|c| c.iter().copied().fold(f64::INFINITY, f64::min));
    let (_, floor) = scale_and_floor(run);
    let slide_past_floor = sl
        .iter()
        .zip(&floor)
        .map(|(x, f)| (-x - f).max(0.0))
        .fold(0.0, f64::max);
    let names = run.names("energy");
    let final_row = run.a("energy").last();
    let want: Vec<String> = names
        .iter()
        .zip(final_row)
        .map(|(k, v)| format!("{k} {}", involve_scene::json::py_format_g(*v, 6)))
        .collect();
    let got: Vec<String> = w
        .summary
        .lines()
        .find_map(|l| l.strip_prefix("- energy (J): "))
        .map(|l| l.split(", ").map(str::to_string).collect())
        .unwrap_or_default();
    let mut summary: Vec<String> = want
        .iter()
        .zip(&got)
        .filter(|(a, b)| a != b)
        .map(|(a, b)| format!("{b} for {a}"))
        .collect();
    if want.len() != got.len() {
        summary.push(format!(
            "{} entries for the record's {}",
            got.len(),
            want.len()
        ));
    }
    Record {
        identity,
        start,
        least,
        slide_past_floor,
        summary,
    }
}

/// The bound on a pair of runs, at h and h / 2 (the module's doc): its
/// worst share over the frames both have and where, the balance at h and
/// the step-free part R at the end, the energy scale there, and the stops'
/// engagements in each run.
struct Bound {
    worst: f64,
    at: f64,
    /// The worst share over the frames a finding does not exempt, and where
    /// (C.5): the run's verdict.  The worst itself where no finding names
    /// the run.
    judged: f64,
    judged_at: f64,
    /// How many frames are outside the bound (C.4c), and their times (C.5).
    outside: usize,
    outside_at: Vec<f64>,
    frames: (usize, usize),
    b_end: f64,
    r_end: f64,
    scale_end: f64,
    catches: (Vec<f64>, Vec<f64>),
    /// The given motion's corners within the run ([`corners`]): how many,
    /// and the energy they take by the run's end (J).
    corners: (usize, f64),
}

/// The corners' energy so far at each of `times`: every corner before the
/// frame (a corner at t is met by the step that starts there).
fn corners_so_far(corners: &[(f64, f64)], times: &[f64]) -> Vec<f64> {
    times
        .iter()
        // 0.0 + : an empty sum is -0.0
        .map(|&t| 0.0 + corners.iter().filter(|c| c.0 < t).map(|c| c.1).sum::<f64>())
        .collect()
}

/// The pair's bound: `named` says whether the run is in [`CATCHES`] and
/// whether it is in [`CORNERS`], and only a named jump enters it.  A corner
/// enters as a catch does, once for the run at h and twice for the run at h
/// / 2 (R's weights): a step that is not on the table's rows meets a corner
/// in part, in two steps, so R can carry from minus one to two of it.
fn bound(wa: &Walked, wb: &Walked, named: (bool, bool), exempt: &[(f64, f64)]) -> Bound {
    let (a, b) = (&wa.run, &wb.run);
    let exempted = |t: f64| {
        let slack = 1e-9 * t.abs().max(1.0);
        exempt
            .iter()
            .any(|&(from, to)| t >= from - slack && t <= to + slack)
    };
    let n = a.t.len().min(b.t.len());
    for i in 0..n {
        assert!(
            (a.t[i] - b.t[i]).abs() <= 1e-9 * a.t[i].abs().max(1.0),
            "the runs at h and h / 2 have frames at the same times ({} against {})",
            a.t[i],
            b.t[i]
        );
    }
    let (sa, fa) = scale_and_floor(a);
    let (_, fb) = scale_and_floor(b);
    let (ka, ta) = catches(wa);
    let (kb, tb) = catches(wb);
    let given = corners(&a.scene);
    let (ca, cb) = (corners_so_far(&given, &a.t), corners_so_far(&given, &b.t));
    let (ba, bb) = (ecol(a, "balance"), ecol(b, "balance"));
    let (mut worst, mut at, mut outside) = (0.0_f64, 0.0, 0);
    let (mut judged, mut judged_at, mut outside_at) = (0.0_f64, 0.0, Vec::new());
    for i in 0..n {
        let r = 2.0 * bb[i] - ba[i];
        let rhs = RHO * ba[i].abs()
            + fa[i]
            + 2.0 * fb[i]
            + if named.0 { ka[i] + 2.0 * kb[i] } else { 0.0 }
            + if named.1 { ca[i] + 2.0 * cb[i] } else { 0.0 };
        let share = if r == 0.0 {
            0.0
        } else if rhs > 0.0 {
            r.abs() / rhs
        } else {
            f64::INFINITY
        };
        if share > worst || share.is_nan() {
            worst = share;
            at = a.t[i];
        }
        if !within(share, 1.0) {
            outside += 1;
            outside_at.push(a.t[i]);
        }
        if !exempted(a.t[i]) && (share > judged || share.is_nan()) {
            judged = share;
            judged_at = a.t[i];
        }
    }
    Bound {
        worst,
        at,
        judged,
        judged_at,
        outside,
        outside_at,
        frames: (a.t.len(), b.t.len()),
        b_end: ba[n - 1],
        r_end: 2.0 * bb[n - 1] - ba[n - 1],
        scale_end: sa[n - 1],
        catches: (ta, tb),
        corners: (given.iter().filter(|c| c.0 < a.t[n - 1]).count(), ca[n - 1]),
    }
}

/// One pair's verdict: its bound, both records, and what fails.
struct Walk {
    name: String,
    /// The steps walked, as divisors of the scene's: (1, 2), or (2, 4) for a
    /// run in [`FINE`].
    steps: (u32, u32),
    bound: Bound,
    records: [Record; 2],
}

impl Walk {
    fn of(a: &Walked, b: &Walked) -> Walk {
        let named = (
            CATCHES.iter().any(|(n, _)| *n == a.name),
            CORNERS.iter().any(|(n, _)| *n == a.name),
        );
        Walk {
            name: a.name.clone(),
            steps: pair_of(&a.name),
            bound: bound(
                a,
                b,
                named,
                &finding_of(&a.name).map_or_else(Vec::new, |f| f.1.times(&a.run.scene)),
            ),
            records: [record(a), record(b)],
        }
    }

    /// What is wrong with it, empty when it holds.  A run named in
    /// [`ENERGY_FINDINGS`] is held to the bound at every frame its finding
    /// does not name, unless `strict` (then at every frame), and to its
    /// records and catches throughout.
    fn faults(&self, strict: bool) -> Vec<String> {
        let mut out = Vec::new();
        let b = &self.bound;
        let (worst, at) = if strict {
            (b.worst, b.at)
        } else {
            (b.judged, b.judged_at)
        };
        if !within(worst, 1.0) {
            out.push(format!(
                "the balance's step-free part at {worst:.3} of its bound at t = {at} s{}",
                if strict || finding_of(&self.name).is_none() {
                    String::new()
                } else {
                    " (outside its finding's frames)".to_string()
                }
            ));
        }
        let caught = !b.catches.0.is_empty() || !b.catches.1.is_empty();
        let named = CATCHES.iter().any(|(n, _)| *n == self.name);
        if caught && !named {
            out.push(format!(
                "a stop catches a moving body at {:?} s (and at {:?} s in the finer run) and the run is not named in CATCHES",
                b.catches.0, b.catches.1
            ));
        }
        if named && !caught {
            out.push("named in CATCHES, and no stop or cord catches anything".into());
        }
        let cornered = b.corners.0 > 0;
        let named = CORNERS.iter().any(|(n, _)| *n == self.name);
        if cornered && !named {
            out.push(format!(
                "its given motion has {} corners taking {:e} J and the run is not named in CORNERS",
                b.corners.0, b.corners.1
            ));
        }
        if named && !cornered {
            out.push("named in CORNERS, and its given motion has no corner".into());
        }
        let at = |d: u32| {
            if d == 1 {
                "h".to_string()
            } else {
                format!("h/{d}")
            }
        };
        for (r, at) in self
            .records
            .iter()
            .zip([at(self.steps.0), at(self.steps.1)])
        {
            if !within(r.identity, 1.0) {
                out.push(format!(
                    "at {at}: the record's identity off by {:.3} of its rounding",
                    r.identity
                ));
            }
            if !within(r.start, 1.0) {
                out.push(format!(
                    "at {at}: start off by {:.3} of its rounding",
                    r.start
                ));
            }
            for (k, v) in ["node", "damp"].iter().zip(r.least) {
                if !within(0.0, v) {
                    out.push(format!("at {at}: {k} reaches {v:e} J"));
                }
            }
            if !within(r.slide_past_floor, 0.0) {
                out.push(format!(
                    "at {at}: slide reaches {:e} J, {:e} J past its floor",
                    r.least[2], r.slide_past_floor
                ));
            }
            if !r.summary.is_empty() {
                out.push(format!(
                    "at {at}: summary.md's energy line: {:?}",
                    r.summary
                ));
            }
        }
        out
    }

    /// Its line in the walk's table.
    fn line(&self) -> String {
        let b = &self.bound;
        let least = |i: usize| self.records[0].least[i].min(self.records[1].least[i]);
        format!(
            "{:<34} {:>7} {:>5} {:>9.3e} {:>8.4} {:>4} {:>11.4e} {:>11.4e} {:>10.3e} {:>9.2e} {:>9.2e} {:>9.2e} {:>9.2e} {:>3} {:>5} {:>9.3e} {}",
            self.name,
            if self.steps == (1, 2) {
                "h,h/2".to_string()
            } else {
                format!("h/{},h/{}", self.steps.0, self.steps.1)
            },
            b.frames.0,
            b.worst,
            b.at,
            b.outside,
            b.b_end,
            b.r_end,
            b.scale_end,
            self.records[0].identity.max(self.records[1].identity),
            least(0),
            least(1),
            least(2),
            b.catches.0.len(),
            b.corners.0,
            b.corners.1,
            if !self.faults(true).is_empty() && self.faults(false).is_empty() {
                "finding"
            } else if self.faults(false).is_empty() {
                "yes"
            } else {
                "NO"
            }
        )
    }
}

/// The table's header.
fn walk_header() -> String {
    format!(
        "{:<34} {:>7} {:>5} {:>9} {:>8} {:>4} {:>11} {:>11} {:>10} {:>9} {:>9} {:>9} {:>9} {:>3} {:>5} {:>9} pass",
        "run",
        "steps",
        "frms",
        "share",
        "at (s)",
        "out",
        "B(h) end",
        "R end",
        "scale",
        "identity",
        "node min",
        "damp min",
        "slide min",
        "cat",
        "crn",
        "crn (J)"
    )
}

/// Makes `to` stand for `from`: a link where the platform has them, else a
/// copy (the tests run on Linux; this keeps the file building elsewhere).
fn link(from: &Path, to: &Path) {
    #[cfg(unix)]
    std::os::unix::fs::symlink(from, to).unwrap();
    #[cfg(not(unix))]
    {
        if from.is_dir() {
            std::fs::create_dir_all(to).unwrap();
            for e in std::fs::read_dir(from).unwrap() {
                let e = e.unwrap();
                link(&e.path(), &to.join(e.file_name()));
            }
        } else {
            std::fs::copy(from, to).unwrap();
        }
    }
}

/// The scene in `dir` with `tendons.settings.step` divided by `div`, nothing
/// else, written to `root/<rel>.h<div>/scene.json` beside links to
/// everything else in `dir` (its meshes) and, in `root/<rel>`'s parent, to
/// the folders `dir`'s parent holds that are not scenes' (`../meshes`), so
/// every mesh path reads as it does from `dir`.
fn stepped(dir: &Path, root: &Path, rel: &str, div: u32) -> PathBuf {
    let to = root.join(format!("{rel}.h{div}"));
    std::fs::create_dir_all(&to).unwrap();
    for e in std::fs::read_dir(dir).unwrap() {
        let e = e.unwrap();
        if e.file_name() != "scene.json" {
            link(&e.path(), &to.join(e.file_name()));
        }
    }
    let (Some(up), Some(up_to)) = (dir.parent(), to.parent()) else {
        panic!("{}: a scene's folder has a parent", dir.display())
    };
    for e in std::fs::read_dir(up).unwrap() {
        let e = e.unwrap();
        let p = e.path();
        let there = up_to.join(e.file_name());
        if p.is_dir() && !p.join("scene.json").exists() && !there.exists() {
            link(&p, &there);
        }
    }
    let mut sc = read_json(&dir.join("scene.json"));
    let h = step_of(&sc);
    *path_mut(&mut sc, &["tendons", "settings", "step"]) = Json::Float(h / f64::from(div));
    let p = to.join("scene.json");
    std::fs::write(&p, dumps(&sc, &DumpOptions::scene())).unwrap();
    p
}

/// Runs each named scene folder as written and with its step halved
/// ([`stepped`]), or for a run in [`FINE`] at half and a quarter of its
/// step, one `involve run ... --jobs` for each set of flags, and reads
/// every run back, in pairs (the coarser run, then the finer).
fn walk_runs(tag: &str, scenes: &[(String, PathBuf, Vec<String>)]) -> Vec<(Walked, Walked)> {
    let root = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), &format!("energy-{tag}"));
    let mirror = root.join("halved");
    let mut pairs: Vec<(String, PathBuf, PathBuf, Vec<String>)> = Vec::new();
    for (k, (name, dir, fl)) in scenes.iter().enumerate() {
        // the halved scene's folder keeps the scene folder's name, under a
        // per-scene parent that mirrors the scene's own parent's other folders
        let rel = format!("{k}/{}", dir.file_name().unwrap().to_string_lossy());
        let (d0, d1) = pair_of(name);
        let coarse = if d0 == 1 {
            dir.join("scene.json")
        } else {
            stepped(dir, &mirror, &rel, d0)
        };
        let fine = stepped(dir, &mirror, &rel, d1);
        pairs.push((name.clone(), coarse, fine, fl.clone()));
    }
    let mut groups: BTreeMap<Vec<String>, Vec<usize>> = BTreeMap::new();
    for (i, p) in pairs.iter().enumerate() {
        groups.entry(p.3.clone()).or_default().push(i);
    }
    let mut outs: Vec<Option<(PathBuf, PathBuf)>> = vec![None; pairs.len()];
    for (g, (fl, idx)) in groups.iter().enumerate() {
        let out = root.join(format!("out{g}"));
        let mut cmd = Command::new(BIN);
        cmd.arg("run");
        for &i in idx {
            cmd.arg(&pairs[i].1).arg(&pairs[i].2);
        }
        cmd.arg("--out")
            .arg(&out)
            .args(fl)
            .args(["--jobs", &involve_golden::jobs().to_string()]);
        let o = cmd.output().expect("the binary runs");
        assert!(
            o.status.success(),
            "{tag}: involve run exit {:?}\n{}\n{}",
            o.status.code(),
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
        );
        for &i in idx {
            let folder = |s: &Path| out.join(s.parent().unwrap().file_name().unwrap());
            outs[i] = Some((folder(&pairs[i].1), folder(&pairs[i].2)));
        }
    }
    let read = |name: String, scene: &Path, dir: &Path| Walked {
        name,
        run: read_run(scene, dir, 0.0),
        summary: std::fs::read_to_string(dir.join("summary.md")).unwrap(),
        traj: traj_of(dir),
    };
    let walked = pairs
        .iter()
        .zip(outs)
        .map(|((name, s1, s2, _), o)| {
            let (d1, d2) = o.unwrap();
            let a = read(name.clone(), s1, &d1);
            let b = read(format!("{name}@h/{}", pair_of(name).1), s2, &d2);
            let (ha, hb) = (
                num(path(&a.run.meta, &["step"])),
                num(path(&b.run.meta, &["step"])),
            );
            assert!(
                (hb - ha / 2.0).abs() <= 1e-15 * ha,
                "{name}: the finer run's step is {hb}, not half of {ha}"
            );
            (a, b)
        })
        .collect();
    let _ = std::fs::remove_dir_all(&root);
    walked
}

/// The walk's table for one group of pairs, printed, with each set's worst
/// share (a set is the name's part before its first `/`, else the group's
/// title), and the faults of every pair not in [`ENERGY_FINDINGS`].
fn walk_report(title: &str, walks: &[Walk], strict: bool) -> Vec<String> {
    let mut table = format!("the energy walk: {title}\n{}\n", walk_header());
    let mut sets: BTreeMap<String, (f64, String)> = BTreeMap::new();
    let mut faults = Vec::new();
    for w in walks {
        let _ = writeln!(table, "{}", w.line());
        let set = w
            .name
            .split_once('/')
            .map_or_else(|| title.to_string(), |(s, _)| s.to_string());
        let set = if finding_of(&w.name).is_some() {
            format!("{set} (findings)")
        } else {
            set
        };
        let e = sets.entry(set).or_insert((0.0, String::new()));
        if !within(w.bound.worst, e.0) {
            *e = (w.bound.worst, w.name.clone());
        }
        energy_telemetry(w);
        faults.extend(
            w.faults(strict)
                .into_iter()
                .map(|x| format!("{}: {x}", w.name)),
        );
    }
    for (set, (share, run)) in &sets {
        let _ = writeln!(table, "{set}: worst share of the bound {share:.3e} ({run})");
    }
    for (n, frames, why) in ENERGY_FINDINGS {
        if let Some(w) = walks.iter().find(|w| w.name == *n) {
            let b = &w.bound;
            let _ = writeln!(
                table,
                "finding, its bound at {frames:?} left out of the verdict: {n}: {why}\n  \
                 outside the bound at {} frames ({:?} s), the other frames at most {:.3e} (t = {} s)",
                b.outside,
                b.outside_at.iter().take(24).collect::<Vec<_>>(),
                b.judged,
                b.judged_at
            );
        }
    }
    println!("{table}");
    faults
}

/// The telemetry's line for a walked pair (`INVOLVE_LADDERS_TELEMETRY`).
fn energy_telemetry(w: &Walk) {
    let b = &w.bound;
    emit(&format!(
        "\"name\": \"ladders.energy\", \"kind\": \"walk\", \"value\": {{\"run\": \"{}\", \"share\": {:e}, \
         \"at\": {}, \"b_end\": {:e}, \"r_end\": {:e}, \"scale\": {:e}, \"catches\": {}}}",
        w.name,
        b.worst,
        b.at,
        b.b_end,
        b.r_end,
        b.scale_end,
        b.catches.0.len()
    ));
}

/// Walks the scene folders `scenes` (name, folder, flags) and holds each
/// pair to the bound and its records.
fn walk(title: &str, scenes: &[(String, PathBuf, Vec<String>)], strict: bool) {
    let t0 = Instant::now();
    let pairs = walk_runs(title, scenes);
    let walks: Vec<Walk> = pairs.iter().map(|(a, b)| Walk::of(a, b)).collect();
    let faults = walk_report(title, &walks, strict);
    println!(
        "{} runs, each at two steps, {:.1} s",
        walks.len(),
        t0.elapsed().as_secs_f64()
    );
    assert!(faults.is_empty(), "the energy walk ({title}): {faults:#?}");
}

/// The energy cases: cords whose runs book every dissipation the record
/// has, walked like every run (at h and h / 2, the bound) and with each
/// account the case can derive from its state held to it at every frame.
///
/// - `damped_catch`: a 0.2 kg weight on a slide inclined 37 degrees from
///   the vertical, with joint friction (`mu` 0.2: `slide`), released from
///   rest on a damped cord (`damping` 2 ms: `damp`) laid 20 mm slack from an
///   anchor over a rough via (`mu` 0.3 between cord and post: `node`).  2 ms
///   is the damping C.4b first wrote and had to lower to 0.5 ms, the step
///   stalling at h / 2; rung E.1 restored it with the solver's answer
///   ([`a_damped_catch_over_a_rough_via_onto_a_rough_slide_runs_at_h_and_its_halves`]).  The
///   cord comes taut, catches the weight, slides through the via as the
///   tensions either side part by more than e^(mu theta), and the weight
///   rings and settles.  The catch is the cord's, not a stop's: the damped
///   segment comes taut from zero rate (rung S.2), the ringing resolved
///   (`EA` 2000 N on 0.25 m under 0.2 kg is about 200 rad/s, h w = 0.02 at
///   the scene's step), so its loss is the cord's damping and the step's.
/// - `friction_tackle`: the invariance tier's tackle with its block on a
///   slide tilted 16 degrees from the vertical and `mu` 0.3 (`slide`), the
///   two sheaves rough (`node`), the cord damped (`damp`).
///
/// The rows, at h and at h / 2: the walk's (the bound's worst share, the
/// record's identity, each dissipation never below zero), then from the
/// state (both bodies slides; gravity the only applied force; no drum),
/// each at its worst frame as a share of its rounding:
///
/// - in = sum over the slides of m (g . axis) (q - q0): gravity's work,
///   telescoped, within `FLOOR_ULPS` eps n S (n steps so far, S the scale);
/// - kinetic = sum of m v^2 / 2 within `FLOOR_ULPS` / 2 eps of itself;
/// - elastic = the sum over taut segments of `EA` L0 e^2 / 2, e = L / L0 - 1
///   from `length` and `rest`, within `FLOOR_ULPS` / 2 eps of itself;
///
/// and each of node, damp and slide at the end above the run's floor `F_h(T)`
/// (as the floor's share of it): each books what the arithmetic alone
/// cannot make.
struct Books(&'static str);

impl Case for Books {
    fn name(&self) -> &'static str {
        self.0
    }
    fn tiers(&self) -> &'static [Tier] {
        &[Tier::Energy]
    }
}

/// The accounts derived from a run's state against the record: in, kinetic
/// and elastic, each its worst share of its rounding over the frames.
#[expect(
    clippy::many_single_char_names,
    reason = "the derivation's quantities, named as in the doc"
)]
fn from_state(run: &Run) -> [f64; 3] {
    let sc = &run.scene;
    let bodies = arr(path(sc, &["bodies"]));
    // rung U.4 (`coupling_hoist`): a hinge on the world whose centre of mass is on its axis
    // (gravity does no work on it), its kinetic energy 1/2 I w^2 about the axis
    assert!(
        bodies
            .iter()
            .all(|b| match b.get("kind").and_then(Json::as_str) {
                Some("slide" | "fixed") => true,
                Some("hinge") => {
                    b.get("parent").is_none()
                        && b.get("com").is_none_or(|c| v3(c).iter().all(|x| *x == 0.0))
                }
                _ => false,
            }),
        "an energy case's derivation is written for slides and hinges on the world, each \
         hinge's centre of mass on its axis"
    );
    assert!(
        sc.get("scenario").and_then(|s| s.get("loads")).is_none()
            && run.arrays.get("wound").is_none_or(|w| w.cols == 0),
        "an energy case's derivation has gravity the one applied force and no drum"
    );
    let dofs = run.names("dofs");
    let g = gravity(sc);
    let ms: Vec<(f64, f64)> = dofs
        .iter()
        .map(|d| {
            if st(body(sc, d), "kind") == "hinge" {
                (hinge_inertia(sc, d), 0.0)
            } else {
                (mass(sc, d), dot(g, axis_of(sc, d)))
            }
        })
        .collect();
    let motors = held_motors(run, &dofs);
    let segs = run.names("segments");
    let ea = segment_ea(run);
    let sps = springs(sc);
    let [inn, kin, el] = ["in", "kinetic", "elastic"].map(|k| ecol(run, k));
    let (scale, _) = scale_and_floor(run);
    let (q, v, len, rest) = (run.a("q"), run.a("v"), run.a("length"), run.a("rest"));
    let t_end = run.t[run.t.len() - 1];
    let share = |dev: f64, unit: f64| if dev == 0.0 { 0.0 } else { dev / unit };
    let mut worst = [0.0_f64; 3];
    for i in 0..run.t.len() {
        let work: f64 = ms
            .iter()
            .enumerate()
            .map(|(j, (m, ga))| m * ga * (q.at(i, j) - q.at(0, j)))
            .sum::<f64>()
            + motors
                .iter()
                .map(|&(j, tq)| tq * (q.at(i, j) - q.at(0, j)))
                .sum::<f64>();
        let steps = run.steps as f64 * run.t[i] / t_end;
        worst[0] = worst[0].max(share(
            (inn[i] - work).abs(),
            FLOOR_ULPS * f64::EPSILON * steps.max(1.0) * scale[i],
        ));
        let k: f64 = ms
            .iter()
            .enumerate()
            .map(|(j, (m, _))| 0.5 * m * v.at(i, j) * v.at(i, j))
            .sum();
        worst[1] = worst[1].max(share(
            (kin[i] - k).abs(),
            FLOOR_ULPS / 2.0 * f64::EPSILON * k,
        ));
        let mut u: f64 = (0..segs.len())
            .map(|j| {
                let (l, l0) = (len.at(i, j), rest.at(i, j));
                let e = l / l0 - 1.0;
                if e > 0.0 {
                    ea[j] * l0 * e * e / 2.0
                } else {
                    0.0
                }
            })
            .sum();
        // the springs' (rung E.2): k x^2 / 2 either way, a spring pushing as it pulls, x its
        // stretch from the state, its rounding k |x| times the length's
        u += spring_stretch(run, &sps, i)
            .iter()
            .zip(&sps)
            .map(|((x, _), sp)| sp.k * x * x / 2.0)
            .sum::<f64>();
        worst[2] = worst[2].max(share(
            (el[i] - u).abs(),
            FLOOR_ULPS / 2.0 * f64::EPSILON * u + spring_rounding(run, &sps, i),
        ));
    }
    worst
}

/// Each motor of an energy case's scene (rung U.4, `coupling_hoist`), its
/// coordinate's index in `dofs` and its torque: one held at its
/// `torque_limit` T over the run turns with a constant torque, so its work
/// is T times the turn ([`from_state`]), the record's `drive` T at every
/// frame after the first (the motor's own torque, written where its joint
/// is free), held here to the bit.
#[expect(
    clippy::float_cmp,
    reason = "the record's torque is the limit itself, written as read"
)]
fn held_motors(run: &Run, dofs: &[String]) -> Vec<(usize, f64)> {
    let sc = &run.scene;
    sc.get("drives")
        .map(|d| arr(d).to_vec())
        .unwrap_or_default()
        .iter()
        .filter(|d| st(d, "type") == "motor")
        .map(|d| {
            let name = st(d, "body");
            let (_, _, limit) = motor_line(sc, name);
            let tq = limit.expect("an energy case's motor is held at its torque_limit");
            let j = dofs.iter().position(|x| x == name).unwrap();
            let drive = run.a("drive");
            assert!(
                (1..run.t.len()).all(|i| drive.at(i, j) == tq),
                "an energy case's motor at its torque_limit at every frame"
            );
            (j, tq)
        })
        .collect()
}

/// An energy case: the walk's rows and the state's (the [`Books`] doc).
#[expect(
    clippy::many_single_char_names,
    reason = "the two runs, the walk, a column and its value"
)]
fn books(case: &dyn Case) -> Vec<Row> {
    let name = case.name();
    let mut pairs = walk_runs(name, &[(name.to_string(), folder(name), flags(name))]);
    let (a, b) = pairs.pop().unwrap();
    let w = Walk::of(&a, &b);
    let _ = walk_report(name, std::slice::from_ref(&w), true);
    let row = |quantity: String, got: f64, tol: f64| Row {
        case: case.name(),
        quantity,
        expected: 0.0,
        got,
        tol,
    };
    let mut rows = vec![row(
        "the balance's step-free part, worst share of its bound".into(),
        w.bound.worst,
        1.0,
    )];
    rows.extend(
        w.faults(true)
            .into_iter()
            .map(|f| row(format!("fault: {f}"), 1.0, 0.0)),
    );
    for (x, rec) in [(&a, &w.records[0]), (&b, &w.records[1])] {
        let at = if x.name.ends_with("@h/2") { "h/2" } else { "h" };
        rows.push(row(
            format!("at {at}: the record's identity, worst share of its rounding"),
            rec.identity,
            1.0,
        ));
        for (k, least) in ["node", "damp"].iter().zip(rec.least) {
            // at or above zero: the row's value is how far below zero it went
            rows.push(row(
                format!("at {at}: {k} below zero at its least (J)"),
                (-least).max(0.0),
                0.0,
            ));
        }
        for (k, s) in ["in", "kinetic", "elastic"].iter().zip(from_state(&x.run)) {
            rows.push(row(
                format!("at {at}: {k} from the state, worst share of its rounding"),
                s,
                1.0,
            ));
        }
        rows.push(row(
            format!("at {at}: slide past minus its floor at its worst (J)"),
            rec.slide_past_floor,
            0.0,
        ));
        let (_, floor) = scale_and_floor(&x.run);
        let f_end = floor[floor.len() - 1];
        for &k in case.dissipations() {
            let c = ecol(&x.run, k);
            let v = c[c.len() - 1];
            rows.push(row(
                format!("at {at}: {k} books ({v:.4e} J): the floor's share of it"),
                if v > 0.0 { f_end / v } else { f64::INFINITY },
                1.0,
            ));
        }
        // a loss row's work, held at every frame (rung U.4: the coupling's loss in `slide`)
        let h = num(path(&x.run.meta, &["step"]));
        if case.slide_work(&x.run.scene, h, 0.0).is_some() {
            let slide = ecol(&x.run, "slide");
            let (mut worst, mut at_t, mut err) = (0.0_f64, 0.0, 0.0);
            for (&t, &v) in x.run.t.iter().zip(&slide) {
                let (want, tol) = case.slide_work(&x.run.scene, h, t).unwrap();
                let share = (v - want).abs() / tol;
                if share > worst {
                    (worst, at_t, err) = (share, t, v - want);
                }
            }
            rows.push(row(
                format!(
                    "at {at}: slide the loss row's work at every frame, worst share of its \
                     tolerance ({err:.3e} J at {at_t} s)"
                ),
                worst,
                1.0,
            ));
        }
    }
    rows
}

/// The capabilities a ladder case may wait for, in goal-v1.11.0's item 1's
/// words (rung Q.2): a [`RED`] row's second column is one of them, and
/// `docs/mechanisms.md`'s test reads this list, so the harness and the page
/// cannot spell a capability two ways.  "none" is a live case's.
const CAPABILITIES: [&str; 11] = [
    "none",
    "the coupling",
    "the closed loop",
    "the screw joint",
    "the torsion spring",
    "contact between patches",
    "a law between two coordinates",
    "joint reactions",
    "the belt",
    "a joint of more than one axis",
    "a force law",
];

/// The cases that wait for a capability the model does not have (rung
/// Q.2, 1.11.0; `CONTRIBUTING.md`, "Adding a capability"): (the case, the
/// capability in [`CAPABILITIES`]' words, or (rung Q.5) several of them
/// joined by " and " for a case that waits for each, the proposed field or
/// kind the reader's refusal must name).  Each is written in
/// its capability's proposed fields, and the reader refuses it by name
/// today: `every_ladder_case_holds` runs no tier on a `RED` case, derives
/// it on its raw `scene.json` (every value and tolerance finite, printed
/// with got = NaN) and holds that `involve run` exits 65 with a message
/// naming the third column ([`red_check`]: the refusal's path ends in it), or (rung Q.7) that a
/// case whose scene runs today fails its `read` naming the third column, an output the run does
/// not write yet (the joint reactions' `reaction_force`); a case on the list that
/// runs and reads fails, so a case leaves `RED` in the commit that turns it green.
/// `files.rs`'s example-parity pair, `fixtures.rs`'s ladder walk,
/// `tools/run_examples.sh` and `tools/pack_examples.sh` read this list
/// (one row a line, three string literals) and skip its cases; the energy
/// walk leaves them out and says so.  The cases outlive a release:
/// goal-v1.11.0's catalogue waits here for the batches that add each
/// capability (K.1's `REFUSED`, red within its own batch, is gone, its
/// pattern not used again).
// rung G.3b's RED (a case that ran and failed a row) emptied at J.3; rung Q.2: three columns, the
// coupling's four (rung U.1: renamed coupling_*, and three more, seven; rung U.3 took three off,
// rung U.4 the last four, so the coupling waits for nothing); rung Q.3: the closed loop's five (rung W.3 took them off: four with the rows, the crank-slider,
// which waited beside the joint reactions' output row on tendon.npz's pin_force, with the
// column); rung Q.4: the screw joint's two (refused
// naming the kind, `screw`) and the torsion spring's two (rung X.1: the screw's two renamed
// screw_lift and screw_lock, and the torsion spring's swing added, naming `.joint`; rung X.3
// took the screw's two off, rung X.4 the torsion spring's three); rung Q.5: contact between patches' five,
// the snap-fit's capability two of CAPABILITIES joined by " and " (it waits for both; the reader
// refuses the first it meets, `scenario` before `tendons`; rung Y.1 renamed the five contact_* and
// split the lever's in two, six, and the snap-fit, its beam now 1.14.0's joint spring, waits for
// contact alone: `the_snap_fit_waits_for_its_contacts_alone`; rung Y.3 ran the contacts' normal
// row, took the pin's slot off and put its journal on as a case of its own, each of the six
// refused at its contact's `.mu` until the contacts' friction; rung Y.4 ran the friction rows and
// took the six off, with `the_snap_fit_waits_for_its_contacts_alone`, which held the snap-fit's
// row to contact alone while it waited); rung Q.6: a law between two coordinates'
// four (refused naming tendons.laws; rung Z.1 rewrote them in goal-v1.16.0's fields and added
// law_wedge, five: the reader refused laws until Z.2, the model refuses them until Z.3) and the belt's two
// (naming the cable's .closed); rung Q.7:
// joint reactions' chain (it runs; its read fails naming reaction_force) and pin (naming .pin; rung AA.2: .pin.mu), a joint of more than
// one axis' two (refused naming the kinds, `ball` and `free`) and a force law's two (naming
// tendons.forces); rung AA.1: joint reactions' chained pendulum (naming the pin's `pin_radius`: the reader's refusal until AA.2, the model's since)
// and world-joint bodies (it runs; its read fails naming reaction_force); rung AA.3 wrote the
// reactions and took the chain's and the world-joint bodies' off; rung AA.4 ran a joint's mu on its
// reaction and took the pin's and the chained pendulum's off; rung AB.1 (1.18.0): the belt's third,
// the tensioner (naming the cable's .closed, as the two); rung AB.4 stepped a closed cord and took
// the belt's three off; rung AD.1 (1.20.0): the force law's third, the bumper (naming
// tendons.forces, as the two).  Not formatted by rustfmt: the list's
// readers (`files.rs`, `fixtures.rs`, `docs_mechanisms.rs`, `tools/run_examples.sh` and
// `tools/pack_examples.sh`) read one row a line, and rustfmt breaks a row past its tuple width
// (the snap-fit's) over four
#[rustfmt::skip]
const RED: &[(&str, &str, &str)] = &[
    // the law's five left (rung Z.1; rung Z.3 ran the frictionless law and took cam_lift and
    // ratchet_hold off, and law_wedge's mu = 0 quantity as law_wedge_smooth; rung Z.4 wrote the
    // law's gap and its spells, and took cam_liftoff and ratchet_clicks off, and ran the law's
    // friction row and took law_wedge off).  The belt's three left at rung AB.4 (1.18.0: the
    // step solves a closed cord).  The ball's was first, a refused case, which
    // `a_wrong_red_row_fails_by_name` reads there (the force law's first now).  Rung AC.2 (1.19.0): the reader reads the
    // ball, the universal, a drive's `on` and the tendon mode's free body, and `Model::new`
    // refuses each at its kind by its value (each refusal quoted at its case); the conical
    // pendulum is refused by the reader still, at its ball's joint `damping` (a field Q.7
    // proposed, which rung AC.2's pass line does not name), until rung AC.4 read it (the owner's
    // ruling 1 of 2026-12-07) and stepped the ball: the pendulum left.  Rung AD.1 (1.20.0): the
    // force law's two rewritten into goal-v1.20.0's fields and the bumper's added, the three
    // refused naming tendons.forces until the reader reads them; rung AD.2: the reader reads them
    // and `Model::new` refuses each at tendons.forces (`expected no force law: ...`) until the step
    // has its law; rung AD.3: the step has the magnet's and the damper's, magnet_latch and
    // damper_terminal left, and `Model::new` refuses the bumper at tendons.forces (`expected no
    // bumper: ...`) until rung AD.4
    ("bumper_settle", "a force law", "tendons.forces"),
];

/// Every ladder case's folder, walked: at its step and at half of it, the
/// bound and the records at every frame (but the [`RED`] cases', which
/// have no run).
#[test]
fn the_energy_balance_holds_on_every_ladder_case() {
    for (name, capability, field) in RED {
        println!(
            "left out of the walk: {name}, red: waits for {capability} (refused naming {field})"
        );
    }
    let scenes: Vec<(String, PathBuf, Vec<String>)> = CASES
        .iter()
        .filter(|c| !RED.iter().any(|(n, ..)| *n == c.name()))
        .map(|c| (c.name().to_string(), folder(c.name()), flags(c.name())))
        .collect();
    walk("ladders", &scenes, false);
}

/// The method's loss on the spring's five cases (rung E.5, 1.6.0): the
/// integrator decision's input (the 1.6.0 batch left the integrator alone;
/// its loss on springs decides whether the next batch changes it).
///
/// Backward Euler's loss is the record's `balance` (the module's doc, "The
/// energy bound": never negative, in no account), B(h) = C h + D h^2 + B0.
/// Each case is walked at its step h and at h / 2 and the table printed:
/// the last frame's balance at each, as a share of the energy scale there,
/// their ratio, and R = 2 B(h/2) - B(h), the part that does not move with
/// the step.  A first-order loss halves with the step: with x = D h / C
/// within [`ORDER_BAND`], B(h) / B(h/2) = 2 (1 + x) / (1 + x / 2), so the
/// ratio is held between that at x = -`ORDER_BAND` and at x =
/// `ORDER_BAND`, for every case but `spring_stop`, whose loss is the
/// stop's catch (the energy the fall took that nothing books, the same at
/// any step: its R is its B) and is printed, not held.  A change of the
/// integrator that moves the order fails here, by name.
#[test]
fn the_method_loss_on_the_spring_cases() {
    let scenes: Vec<(String, PathBuf, Vec<String>)> = CASES
        .iter()
        .map(|c| c.name())
        .filter(|n| n.starts_with("spring_"))
        .map(|n| (n.to_string(), folder(n), flags(n)))
        .collect();
    assert_eq!(scenes.len(), 5, "the spring's five ladder cases");
    let pairs = walk_runs("spring-loss", &scenes);
    let order = |x: f64| 2.0 * (1.0 + x) / (1.0 + x / 2.0);
    let (lo, hi) = (order(-ORDER_BAND), order(ORDER_BAND));
    let mut table = format!(
        "the method's loss on the springs (backward Euler's balance at the last frame)\n\
         {:<16} {:>8} {:>11} {:>11} {:>11} {:>11} {:>11} {:>7} {:>11}\n",
        "case",
        "h (s)",
        "scale (J)",
        "B(h) (J)",
        "B(h/2) (J)",
        "B(h)/scale",
        "B(h/2)/sc",
        "ratio",
        "R (J)"
    );
    let mut bad = Vec::new();
    for (a, b) in &pairs {
        let (ba, bb) = (ecol(&a.run, "balance"), ecol(&b.run, "balance"));
        let n = ba.len().min(bb.len());
        let (b1, b2) = (ba[n - 1], bb[n - 1]);
        let scale = scale_and_floor(&a.run).0[n - 1];
        let h = num(path(&a.run.meta, &["step"]));
        let ratio = b1 / b2;
        let _ = writeln!(
            table,
            "{:<16} {:>8.1e} {:>11.4e} {:>11.4e} {:>11.4e} {:>11.3e} {:>11.3e} {:>7.3} {:>11.3e}",
            a.name,
            h,
            scale,
            b1,
            b2,
            b1 / scale,
            b2 / scale,
            ratio,
            2.0 * b2 - b1
        );
        if a.name != "spring_stop" && !(ratio >= lo && ratio <= hi) {
            bad.push(format!(
                "{}: B(h) / B(h/2) = {ratio}, not first order ({lo} to {hi})",
                a.name
            ));
        }
    }
    let _ = writeln!(
        table,
        "first order: B(h) / B(h/2) within {lo:.4} to {hi:.4} (ORDER_BAND {ORDER_BAND}); \
         spring_stop's loss is its catch, R = B"
    );
    println!("{table}");
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Every docs example's scene (`docs/examples/<n>-<name>/`), named
/// `docs/<n>-<name>`.
fn docs_scenes() -> Vec<(String, PathBuf, Vec<String>)> {
    let dir = involve_testkit::repo_root().join("docs/examples");
    let mut scenes: Vec<(String, PathBuf, Vec<String>)> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .map(|n| {
            (
                format!("docs/{n}"),
                dir.join(&n),
                vec!["--quiet".to_string()],
            )
        })
        .collect();
    scenes.sort();
    assert!(!scenes.is_empty(), "docs/examples/ has examples");
    scenes
}

/// Every golden run (`tests/golden/`, the digests' list), named `set/run`,
/// each with its start-check mode.
fn golden_scenes() -> Vec<(String, PathBuf, Vec<String>)> {
    let runs = involve_golden::golden_runs(&involve_testkit::manifest_path()).unwrap();
    let root = involve_golden::golden_dir();
    let scenes: Vec<(String, PathBuf, Vec<String>)> = runs
        .iter()
        .map(|r| {
            let mut fl = vec!["--quiet".to_string()];
            if r.no_check {
                fl.push("--no-check".into());
            }
            (r.name.clone(), root.join(&r.name), fl)
        })
        .collect();
    assert!(!scenes.is_empty(), "the golden list has runs");
    scenes
}

/// The golden runs ([`golden_scenes`]) in the full tier; in the fast tier
/// SKIPPED, said for `what`, and none.  The `let Some(..) else { return }`
/// form is the one `docs_model.rs` reads as a full-tier test.
fn full_tier_golden(what: &str) -> Option<Vec<(String, PathBuf, Vec<String>)>> {
    if involve_testkit::full_tier() {
        Some(golden_scenes())
    } else {
        println!("SKIPPED: {what} is the full tier's (`--features reference`)");
        None
    }
}

/// A linear angle table at large angles (1,000 rad, rising 1 rad a second
/// in rows 0.01 s apart) has two corners, from rest at its first row and
/// back to rest at its last, and none between, where its rates differ by
/// the rows' rounding alone ([`rate_and_rounding`], C.5b).  The rates do
/// differ there by more than the old threshold, 16 eps of the rate, so the
/// table tests the derivation.
#[test]
fn linear_table_at_large_angles_has_no_corners() {
    let rows: Vec<String> = (0..=20)
        .map(|k| {
            format!(
                "[{}, {}]",
                f64::from(k) / 100.0,
                1000.0 + f64::from(k) / 100.0
            )
        })
        .collect();
    let scene = loads(&format!(
        r#"{{"involve_scene": 3,
 "bodies": [{{"name": "Base", "kind": "fixed"}},
            {{"name": "Arm", "kind": "hinge", "position": [0, 0, 0], "axis": [0, 0, 1], "mass": 0.01,
              "inertia": [[2e-5, 0, 0], [0, 2e-5, 0], [0, 0, 2e-5]]}}],
 "drives": [{{"body": "Arm", "type": "angle", "angle": [{}]}}]}}"#,
        rows.join(", ")
    ))
    .unwrap();
    let rates: Vec<f64> = (0..20)
        .map(|k| {
            let at = |k: i32| (f64::from(k) / 100.0, 1000.0 + f64::from(k) / 100.0);
            rate_and_rounding(at(k), at(k + 1)).0
        })
        .collect();
    assert!(
        rates
            .windows(2)
            .any(|w| (w[1] - w[0]).abs() > FLOOR_ULPS * f64::EPSILON * w[0].abs().max(w[1].abs())),
        "the table's rates differ by more than 16 eps somewhere, or it tests nothing"
    );
    let times: Vec<f64> = corners(&scene).iter().map(|c| c.0).collect();
    assert_eq!(
        times,
        vec![0.0, 0.2],
        "the corners of a linear table are its ends"
    );
}

/// Every docs example, walked (fast tier: nine small scenes, under a
/// second).
#[test]
fn the_energy_balance_holds_on_every_docs_example() {
    walk("docs examples", &docs_scenes(), false);
}

/// Every golden run, walked.  The full tier only: the 58 runs and their
/// halves are 70 s at eight jobs here (C.4b's measurement), mk2's runs at
/// half their step most of it, which would double the fast tier's time;
/// the full tier needs no reference set for it (`tests/golden/` is in the
/// repository).
#[test]
fn the_energy_balance_holds_on_every_golden_run() {
    let Some(scenes) = full_tier_golden("the golden runs' energy walk") else {
        return;
    };
    for (n, _) in FINE {
        assert!(
            scenes.iter().any(|s| s.0 == *n),
            "{n}: named in FINE and no golden run"
        );
    }
    walk("golden runs", &scenes, false);
}

/// The findings ([`ENERGY_FINDINGS`]), held to the bound at every frame:
/// fails until each is answered (by the solver, the booking, or the owner's
/// ruling on an accepted contributor), when it leaves the list.  `T1/faults`
/// passes it as it fails nothing: its finding is that it holds by a
/// cancellation ([`START_PUSH`]), which no bound can see.
#[test]
#[ignore = "the energy tier's findings (C.4b, C.4c), each with its reason in ENERGY_FINDINGS"]
fn energy_findings_hold() {
    let scenes: Vec<(String, PathBuf, Vec<String>)> = docs_scenes()
        .into_iter()
        .chain(golden_scenes())
        .filter(|(n, _, _)| finding_of(n).is_some())
        .collect();
    assert_eq!(
        scenes.len(),
        ENERGY_FINDINGS.len(),
        "every finding names a docs example or a golden run"
    );
    walk("findings", &scenes, true);
}

/// The catch term's probe (C.5, C.4b's verifier's fault 1): `L5/cycle_h0.5ms`,
/// whose carriage rattles on its stops (63 engagements at h / 2), walked,
/// then its record altered so that from the second engagement on each run's
/// balance carries one catch more, as C.4b's term counted a catch: the
/// mechanism's kinetic and elastic energy the frame before plus the frame's
/// work in.  A step-free loss of that size is what the bound is for.  Under
/// C.4b's term, which summed that at every engagement, the altered run
/// still held; under [`catches`] it fails.  A true catch cannot be probed
/// by doubling it: R's weights let a catch show from minus one to two of
/// its take, so the bound gives three, and a catch that took twice its
/// bodies' energy still sits inside it (rung C.5, 1.4.0; the 1.4.0 section
/// of `CHANGELOG.md`, "The catch term bounded").
#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "the pair (a at h, b at h / 2) and a column and its rows, named as in the bound's doc"
)]
fn a_catch_counted_twice_leaves_the_bound() {
    let Some(scenes) = full_tier_golden("the catch term's probe (mk2 at h / 2 and h / 4)") else {
        return;
    };
    let name = "L5/cycle_h0.5ms";
    let scene: Vec<_> = scenes.into_iter().filter(|s| s.0 == name).collect();
    let (mut a, mut b) = walk_runs("catch-probe", &scene).pop().unwrap();
    let held = Walk::of(&a, &b);
    assert!(
        held.faults(false).is_empty(),
        "{name} holds as written: {:?}",
        held.faults(false)
    );
    let (_, times) = catches(&a);
    assert!(times.len() > 1, "{name}: its stops engage more than once");
    let i2 = a
        .run
        .t
        .iter()
        .position(|t| t.total_cmp(&times[1]).is_eq())
        .unwrap();
    let [inn, kin, el] = ["in", "kinetic", "elastic"].map(|k| ecol(&a.run, k));
    let extra = kin[i2 - 1] + el[i2 - 1] + inn[i2] - inn[i2 - 1];
    // C.4b's term on the run as written: every engagement's kinetic and
    // elastic the frame before plus the frame's work in, summed
    let old = |x: &Walked| -> Vec<f64> {
        let (f, g) = (x.run.a("stop_force"), x.run.a("stop_gap"));
        let [inn, kin, el] = ["in", "kinetic", "elastic"].map(|k| ecol(&x.run, k));
        let mut acc = 0.0;
        let mut k = vec![0.0; x.run.t.len()];
        for i in 1..x.run.t.len() {
            for j in 0..f.cols {
                if f.at(i - 1, j).abs() <= 0.0
                    && f.at(i, j).abs() > 0.0
                    && g.at(i - 1, j) > limit("gap_hold")
                {
                    acc += kin[i - 1] + el[i - 1] + inn[i] - inn[i - 1];
                }
            }
            k[i] = acc;
        }
        k
    };
    let (old_a, old_b) = (old(&a), old(&b));
    for x in [&mut a, &mut b] {
        let col = x.run.idx("energy", "balance");
        let m = x.run.arrays.get_mut("energy").unwrap();
        for i in i2..m.rows {
            m.data[i * m.cols + col] += extra;
        }
    }
    let probed = Walk::of(&a, &b);
    // the altered pair under C.4b's term: R against RHO |B(h)| + F + K
    let (ba, bb) = (ecol(&a.run, "balance"), ecol(&b.run, "balance"));
    let ((_, fa), (_, fb)) = (scale_and_floor(&a.run), scale_and_floor(&b.run));
    let old_worst = (0..a.run.t.len().min(b.run.t.len()))
        .map(|i| {
            let r = 2.0 * bb[i] - ba[i];
            r.abs() / (RHO * ba[i].abs() + fa[i] + 2.0 * fb[i] + old_a[i] + 2.0 * old_b[i])
        })
        .fold(0.0, f64::max);
    println!(
        "{name}: the second engagement at {} s, a catch as C.4b counted it {extra:e} J; \
         the bound's worst share as written {:.3e}, altered {:.3e}, altered under C.4b's term {old_worst:.3e}",
        times[1], held.bound.worst, probed.bound.worst
    );
    assert!(
        within(old_worst, 1.0),
        "under C.4b's term the altered run held (the fault the probe shows): {old_worst}"
    );
    assert!(
        !within(probed.bound.worst, 1.0),
        "the altered run leaves the bound: {}",
        probed.bound.worst
    );
}

/// The damped catch at h, h / 2 and h / 4 (rung E.1, goal-v1.6.0's item 1;
/// C.4b's finding, held `#[ignore]`d until this rung): the case as
/// committed, its cord damped 2 ms, run to its end at each step with no
/// step halved.  Before rung E.1 it ran at 1e-4 s and failed at 2e-4, 8e-5,
/// 5e-5, 4e-5 and 2.5e-5: at 5e-5 s the step where the anchor's slack
/// segment comes taut (t = 0.080950 s, split at +2.54e-5 s) failed its
/// second part at every halving down to 9.6e-8 s, the friction row's
/// residual standing at 0.0143 N.  It needed all three, a damped cord,
/// friction at the via and friction at the slide (C.4b's probes).  The
/// cause was the slide's friction row in slip, `ff - mu |f_perp| sign`,
/// whose Jacobian lacked the bound's derivative: the cord pulls the weight
/// 25 degrees across its slide and its 2 ms damper moves the bound 16 N per
/// m/s, which Newton's direction did not see (the solver's `Eval::dnf` and
/// its unit test `a_slipping_slides_friction_row_carries_its_bounds_derivative`).
/// The measured runs at this rung: 3000, 6000 and 12000 steps, 0 halved
/// (4568, 8650 and 16739 Newton iterations; at h 5817 before the fix).
#[test]
fn a_damped_catch_over_a_rough_via_onto_a_rough_slide_runs_at_h_and_its_halves() {
    let sc = read_json(&folder("damped_catch").join("scene.json"));
    let damping = num(path(cable0(&sc), &["damping"]));
    assert!(
        (damping - 0.002).abs() <= f64::EPSILON,
        "the case is the 2 ms catch: {damping}"
    );
    let h = step_of(&sc);
    for div in [1.0, 2.0, 4.0] {
        let mut s = sc.clone();
        *path_mut(&mut s, &["tendons", "settings", "step"]) = Json::Float(h / div);
        let tag = format!("damped-catch-h{div}");
        let p = write_scene(&s, &tag);
        let out = run(&p, &flags("damped_catch"), &tag);
        let _ = std::fs::remove_dir_all(p.parent().unwrap());
        assert_eq!(
            out.run.frames,
            out.run.t.len(),
            "at h/{div}: the run reaches its end"
        );
        assert_eq!(out.run.halvings, 0, "at h/{div}: no step halved");
    }
}

/// Rung H.3's guard on issue 0001's crawl (1.7.2): `handover_corner`'s
/// handover, where every clock step's first solve fails at h and fails the
/// same way at each halving, may cost at most `solver.halvings` halvings for
/// each clock step that failed at h, one path down the step's halving tree,
/// not the tree.  1.7.1 walked the tree: each failed leaf halved to the floor
/// and rescued there, 2271 halvings over its 133 failed clock steps, 17 a
/// step against the bound's 8.  Since H.3 a rescue that solved arms the run,
/// and a step failing at depth 1 is rescued there (the solver's
/// `RESCUE_ARMED`), so a crawl's clock step halves once.  The run is the
/// case's own, with `INVOLVE_TELEMETRY` set: the failed clock steps are the
/// `solver.stall` events whose step is the scene's to the bit (each clock
/// step's first solve at depth 0), the halvings summary.md's count; nothing
/// is a literal.  The run must still rescue, or the bound guards nothing.
#[test]
fn handover_corners_crawl_halves_each_failed_clock_step_at_most_solver_halvings_times() {
    let name = "handover_corner";
    let scene = folder(name).join("scene.json");
    let h = step_of(&loads(&std::fs::read_to_string(&scene).unwrap()).unwrap());
    let out = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "ladders-crawl");
    let tel = out.with_extension("jsonl");
    let _ = std::fs::remove_file(&tel);
    let o = Command::new(BIN)
        .arg("run")
        .arg(&scene)
        .arg("--out")
        .arg(&out)
        .args(flags(name))
        .env("INVOLVE_TELEMETRY", &tel)
        .output()
        .expect("the binary runs");
    assert!(
        o.status.success(),
        "{name}: involve run exit {:?}\n{}",
        o.status.code(),
        String::from_utf8_lossy(&o.stderr)
    );
    let halvings = read_run(&scene, &out, 0.0).halvings;
    let text = std::fs::read_to_string(&tel).unwrap();
    let (mut failed, mut rescues) = (0usize, 0usize);
    for line in text.lines() {
        let ev = loads(line).unwrap();
        let v = ev.get("value").unwrap();
        match ev.get("name").and_then(Json::as_str) {
            Some("solver.stall") if num(v.get("h").unwrap()).to_bits() == h.to_bits() => {
                failed += 1;
            }
            Some("solver.rescue") => rescues += 1,
            _ => {}
        }
    }
    let _ = std::fs::remove_dir_all(&out);
    let _ = std::fs::remove_file(&tel);
    assert!(
        rescues > 0 && failed > 0,
        "{name} no longer crawls into the rescue ({rescues} rescues, {failed} failed clock steps): the guard needs a case that does"
    );
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the limit is a small whole count, printed as one"
    )]
    let per = limit("halvings") as usize;
    println!(
        "{name}: {halvings} halvings over {failed} clock steps that failed at h ({rescues} rescues); bound {per} x {failed} = {}",
        per * failed
    );
    assert!(
        halvings <= per * failed,
        "{name}: {halvings} halvings over {failed} clock steps that failed at h, over {per} each: the crawl is back"
    );
}

// -- the harness -----------------------------------------------------------------------------------------

#[test]
fn every_ladder_case_holds() {
    // every folder has its case, every case its folder
    let mut folders: Vec<String> =
        std::fs::read_dir(involve_testkit::repo_root().join("tests/ladders"))
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
    folders.sort();
    let mut names: Vec<String> = CASES.iter().map(|c| c.name().to_string()).collect();
    names.sort();
    assert_eq!(
        folders, names,
        "tests/ladders/'s folders and the harness's cases"
    );
    for n in &names {
        for f in ["scene.json", "flags"] {
            assert!(folder(n).join(f).is_file(), "tests/ladders/{n}/{f}");
        }
    }
    let t0 = Instant::now();
    // a case whose run stops (rung G.1: its cases committed red, the step not converging on
    // 1.7.0's solver) is a failed row naming the stop, so the table still shows every other
    // case's rows and the failure says which case and why, not only the first panic
    let results: Vec<Vec<Row>> = std::thread::scope(|s| {
        let hs: Vec<_> = CASES
            .iter()
            .filter(|c| !is_red(c.name()))
            .flat_map(|c| c.tiers().iter().map(move |t| (*c, *t)))
            .map(|(c, t)| {
                (
                    c.name(),
                    t,
                    s.spawn(move || match t {
                        Tier::Convergence => convergence(c),
                        Tier::Invariance => invariance(c),
                        Tier::Energy => books(c),
                        Tier::Static => statics(c),
                    }),
                )
            })
            .collect();
        hs.into_iter()
            .map(|(name, t, h)| {
                h.join().unwrap_or_else(|e| {
                    let why = e
                        .downcast_ref::<String>()
                        .cloned()
                        .or_else(|| e.downcast_ref::<&str>().map(|x| (*x).to_string()))
                        .unwrap_or_default();
                    let why: String = why
                        .lines()
                        .filter(|l| !l.trim().is_empty())
                        .collect::<Vec<_>>()
                        .join(" / ");
                    println!("{name} ({t:?}) did not finish: {why}");
                    vec![Row {
                        case: name,
                        quantity: format!("{t:?} tier: did not finish (see above)"),
                        expected: 0.0,
                        got: f64::NAN,
                        tol: 0.0,
                    }]
                })
            })
            .collect()
    });
    // the red cases (rung Q.2): derived on their raw scenes, refused by name, no tier run
    let (red_rows, red_faults) = red_rows();
    let rows: Vec<&Row> = results.iter().chain(&red_rows).flatten().collect();
    println!("{}", table(&rows, t0));
    let failed: Vec<String> = rows
        .iter()
        .filter(|r| !r.pass() && !is_red(r.case))
        .map(|r| format!("{} {}", r.case, r.quantity))
        .collect();
    assert!(
        failed.is_empty(),
        "ladder rows outside their tolerance: {failed:?}"
    );
    for (name, capability, field) in RED {
        println!("red: {name} waits for {capability}: refused naming {field}");
    }
    assert!(
        red_faults.is_empty(),
        "RED rows that do not hold: {red_faults:#?}"
    );
}

/// The harness's table: a row a quantity, its pass `yes`, `NO`, or `red`
/// for a [`RED`] case's (derived, not run: got is NaN).
fn table(rows: &[&Row], t0: Instant) -> String {
    let mut table = String::new();
    let _ = writeln!(
        table,
        "{:<13} {:<70} {:>16} {:>16} {:>11} {:>10}  pass",
        "case", "quantity", "expected", "got", "error", "tolerance"
    );
    for r in rows {
        let _ = writeln!(
            table,
            "{:<13} {:<70} {:>16.10e} {:>16.10e} {:>11.3e} {:>10.3e}  {}",
            r.case,
            r.quantity,
            r.expected,
            r.got,
            r.error(),
            r.tol,
            if is_red(r.case) {
                "red"
            } else if r.pass() {
                "yes"
            } else {
                "NO"
            }
        );
    }
    let _ = writeln!(
        table,
        "{} rows, {:.2} s",
        rows.len(),
        t0.elapsed().as_secs_f64()
    );
    table
}

/// Every [`RED`] row through [`red_check`]: the rows of those that hold,
/// and why each other does not.
fn red_rows() -> (Vec<Vec<Row>>, Vec<String>) {
    let (mut rows, mut faults) = (Vec::new(), Vec::new());
    for row in RED {
        match red_check(*row) {
            Ok(r) => rows.push(r),
            Err(e) => faults.push(e),
        }
    }
    (rows, faults)
}

/// Whether a case is on [`RED`].
fn is_red(name: &str) -> bool {
    RED.iter().any(|(n, ..)| *n == name)
}

/// One [`RED`] row held (rung Q.2), or why not: the case is a case of
/// [`CASES`] (so a folder: `every_ladder_case_holds` holds the two equal),
/// its capability one of [`CAPABILITIES`] and not "none" (or, rung Q.5,
/// several, joined by " and ", none twice); its `derive` on
/// its raw `scene.json` (as JSON: the reader refuses the scene, so nothing
/// else reads it) gives at least one quantity, every value and tolerance
/// finite and every tolerance above zero, returned as rows with got = NaN
/// for the table; and `involve run` on the scene with the case's flags
/// exits 65 (the reader's refusal, `docs/cli.md`'s exit statuses) with a
/// message whose named path (the first line's, before ": expected") ends
/// in `field`.  Or (rung Q.7, Q.0's question 1 ruled (a)) `field` is an
/// output the run does not write yet: the scene runs (exit 0) and the
/// case's `read`, on that run, fails with "trajectory.npz has no {field}"
/// ([`Out::array`]), whole.  A run that exits 0 and reads fails: the case runs,
/// and leaves `RED` in the commit that turned it green.  Not moved: the
/// motion refuses a field it does not know ([`moved`]), and a proposal is
/// such a field; the rung that turns a case green holds it moved through
/// its tier.
fn red_check((name, capability, field): (&'static str, &str, &str)) -> Result<Vec<Row>, String> {
    let Some(case) = CASES.iter().find(|c| c.name() == name) else {
        return Err(format!("RED names {name}, which is no case of CASES"));
    };
    // (rung Q.5) a case may wait for several capabilities, joined by " and ": each part one of
    // CAPABILITIES but "none", none twice (no capability's own words hold " and ", which
    // `a_wrong_red_row_fails_by_name` asserts, so the split cannot cut one in two)
    let parts: Vec<&str> = capability.split(" and ").collect();
    if parts
        .iter()
        .any(|c| *c == "none" || !CAPABILITIES.contains(c))
        || (1..parts.len()).any(|k| parts[..k].contains(&parts[k]))
    {
        return Err(format!(
            "{name}: RED's capability {capability:?} is not one of {CAPABILITIES:?} but \"none\", \
             or several of them joined by \" and \""
        ));
    }
    let scene_path = folder(name).join("scene.json");
    let scene = read_json(&scene_path);
    let derived = case.derive(&scene, step_of(&scene));
    if derived.is_empty() {
        return Err(format!(
            "{name}: its derive gives no quantity: a red case derives what it will read"
        ));
    }
    for e in &derived {
        if !(e.value.is_finite() && e.tol.is_finite() && e.tol > 0.0) {
            return Err(format!(
                "{name}: its derive's {} is {} +- {}: not finite, or no tolerance",
                e.quantity, e.value, e.tol
            ));
        }
        println!(
            "red derive: {name}: {} = {:.10e} +- {:.3e}",
            e.quantity, e.value, e.tol
        );
    }
    let out = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), &format!("ladders-red-{name}"));
    let o = Command::new(BIN)
        .arg("run")
        .arg(&scene_path)
        .arg("--out")
        .arg(&out)
        .args(flags(name))
        .output()
        .expect("the binary runs");
    // (rung Q.7, Q.0's question 1 ruled (a)) a run that exits 0 is read back before its folder
    // goes: a third column that is an output the run lacks is held by the case's read failing
    // naming it
    let read_fails = (o.status.code() == Some(0)).then(|| output_awaited(*case, &scene_path, &out));
    let _ = std::fs::remove_dir_all(&out);
    // The refusal starts with the scene's path, which holds `ladders`,
    // `scene` and the case's own name: the field is looked for in what
    // follows the path, so a third column that is part of the path cannot
    // pass whatever the refusal names (rung Q.2, attempt 1's verify, note 3).
    let said = String::from_utf8_lossy(&o.stderr);
    let named = said.replace(&scene_path.display().to_string(), "");
    let first = said.lines().next().unwrap_or("");
    // What the refusal names is the field's path, the first line's last `: `-separated part
    // before ": expected" (`tendons.pins`, `bodies[1](Nut).lead`); the rest of the message
    // echoes the refused value, whose keys (`body_a`, `ratio`) are not what it names, so the
    // third column must end that path, not merely appear in the message (rung Q.3: Q.2's verify,
    // minor note 1).
    let path_named = named
        .lines()
        .next()
        .and_then(|l| l.split_once(": expected"))
        .map_or("", |(p, _)| p.rsplit(": ").next().unwrap_or(p));
    // A kind the reader does not know is refused at the body's `kind`, its value at the line's end
    // (`bodies[2](Nut).kind: expected a body kind, ...; found "screw"`): what that refusal names
    // is the kind, so a third column passes there as the found value ending a path that ends in
    // `.kind`, and only so: `kind` itself would pass any kind's refusal (rung Q.4, the screw
    // joint; the later `ball` and `free` cases the same).
    let refusal_names = |field: &str| {
        if path_named
            .rsplit_once('.')
            .is_some_and(|(_, last)| last == "kind")
        {
            first.ends_with(&format!("; found {field:?}"))
        } else {
            !path_named.is_empty() && path_named.ends_with(field)
        }
    };
    let awaited = format!("trajectory.npz has no {field}");
    // (rung W.3) or tendon.npz's: the crank-slider's pin reaction, `pin_force`
    let awaited_tendon = format!("tendon.npz has no {field}");
    match (o.status.code(), read_fails) {
        // the read's message is the array's missing, whole: `reaction` is not `reaction_force`
        (Some(0), Some(Some(why))) if why == awaited || why == awaited_tendon => {
            println!("red run: {name}: exit 0, its read fails: {why}");
            Ok(red_table_rows(name, capability, derived))
        }
        (Some(0), Some(Some(why))) => Err(format!(
            "{name}: involve run exits 0 and its read fails, but not naming {awaited:?}: {why}"
        )),
        (Some(0), _) => Err(format!(
            "{name} runs (exit 0): take it off RED in the commit that turned it green"
        )),
        (Some(65), _) if refusal_names(field) => {
            println!("red run: {name}: exit 65: {first}");
            Ok(red_table_rows(name, capability, derived))
        }
        (code, _) => Err(format!(
            "{name}: involve run exits {code:?}, not 65 naming {field:?}: {first}"
        )),
    }
}

/// A [`RED`] case's derived quantities as the table's rows, got = NaN.
fn red_table_rows(name: &'static str, capability: &str, derived: Vec<Expected>) -> Vec<Row> {
    derived
        .into_iter()
        .map(|e| Row {
            case: name,
            quantity: format!("waits for {capability}: {}", e.quantity),
            expected: e.value,
            got: f64::NAN,
            tol: e.tol,
        })
        .collect()
}

/// A [`RED`] case whose scene runs (rung Q.7): its run in `out` read back
/// and the case's `read` called on it, the panic it fails with if it fails
/// (its message), `None` if it reads.  The panic is the expected outcome
/// of an output row (the default hook prints it to stderr, which the
/// table's `red run:` line follows); a case that reads is live.
fn output_awaited(case: &dyn Case, scene: &Path, out: &Path) -> Option<String> {
    let read = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        case.read(&read_out(scene, out, 0.0))
    }));
    read.err().map(|e| {
        e.downcast_ref::<String>()
            .cloned()
            .or_else(|| e.downcast_ref::<&str>().map(|x| (*x).to_string()))
            .unwrap_or_default()
    })
}

/// A law's profile is its table's (rung Z.1 on Z.0-derive's section 5; rung
/// Q.6 held its Hermite's): on every law of the ladder's scenes, each piece
/// passes through its two rows; a linear table's piece is its chord (f''
/// and f''' zero); a spline's end moments are zero (natural), its f' and
/// f'' agree across each interior knot (the two pieces' polynomials there),
/// and a scan of f'' at 10^4 points a piece finds no -f'' above
/// [`Law::most_negative_moment`]'s, which is attained at its knot: f'' is
/// linear on each piece, so `cam_liftoff`'s w* is the profile's, not a
/// grid's.
#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "the derivation's symbols, named as in Z.0-derive's sections 5 and 6"
)]
fn a_law_s_profile_is_its_table_s_spline() {
    let (mut seen, mut splines) = (0, 0);
    for name in [
        "cam_lift",
        "cam_liftoff",
        "ratchet_hold",
        "ratchet_clicks",
        "law_wedge",
        "law_wedge_smooth",
    ] {
        let scene = read_json(&folder(name).join("scene.json"));
        for law in Law::all(&scene) {
            seen += 1;
            let n = law.rows.len() - 1;
            // rounding's share: each of f, f' and f'' is a sum of terms up to (|y| / d + |M| d)
            // times a few, over the widest of the pieces
            let rounding = 1e-12
                * law
                    .rows
                    .windows(2)
                    .zip(law.moments.windows(2))
                    .map(|(w, m)| {
                        let d = w[1][0] - w[0][0];
                        (w[0][1].abs() + w[1][1].abs()) / (d * d)
                            + (m[0].abs() + m[1].abs()) * (1.0 + d)
                    })
                    .fold(0.0, f64::max);
            for i in 0..n {
                let ([x0, y0], [x1, y1]) = (law.rows[i], law.rows[i + 1]);
                assert!(
                    (law.on(i, x0)[0] - y0).abs() <= rounding
                        && (law.on(i, x1)[0] - y1).abs() <= rounding,
                    "{name} {}: piece {i} through its rows",
                    law.name
                );
                if !law.spline {
                    let [_, fp, fpp, fppp] = law.on(i, 0.5 * (x0 + x1));
                    assert!(
                        (fp - (y1 - y0) / (x1 - x0)).abs() <= rounding
                            && fpp.abs() <= 0.0
                            && fppp.abs() <= 0.0,
                        "{name} {}: piece {i} its chord",
                        law.name
                    );
                }
            }
            if !law.spline {
                continue;
            }
            splines += 1;
            assert!(
                law.moments[0].abs() <= 0.0 && law.moments[n].abs() <= 0.0,
                "{name} {}: a natural spline's end moments",
                law.name
            );
            for i in 1..n {
                let (l, r) = (law.on(i - 1, law.rows[i][0]), law.on(i, law.rows[i][0]));
                assert!(
                    (l[1] - r[1]).abs() <= rounding && (l[2] - r[2]).abs() <= rounding,
                    "{name} {}: f' and f'' across knot {i}: {l:?} against {r:?}",
                    law.name
                );
            }
            let (c, k, th, y) = law.most_negative_moment();
            let at = law.at(th);
            assert!(
                (-at[2] - c).abs() <= rounding && (at[0] - y).abs() <= rounding,
                "{name} {}: max(-f'') attained at knot {k}, th* = {th}",
                law.name
            );
            let m = 10_000;
            let scanned = (0..n)
                .flat_map(|i| (0..=m).map(move |j| (i, f64::from(j) / f64::from(m))))
                .map(|(i, u)| {
                    let x = law.rows[i][0] + u * (law.rows[i + 1][0] - law.rows[i][0]);
                    -law.on(i, x)[2]
                })
                .fold(f64::NEG_INFINITY, f64::max);
            println!(
                "{name} {}: max(-f'') {c:.12e} at knot {k}, th* = {th:.6}, scanned {scanned:.12e}",
                law.name
            );
            assert!(
                scanned <= c + rounding,
                "{name} {}: a point between the knots has -f'' = {scanned} above {c}",
                law.name
            );
        }
    }
    assert_eq!(
        (seen, splines),
        (8, 3),
        "the eight laws of the six cases, three of them splines (rung Z.3: law_wedge_smooth's \
         incline the eighth)"
    );
}

/// The closed loop's cases derive the same moved (rung W.1, 1.13.0): each
/// case's derivation on its scene under each of the invariance tier's three
/// motions equals its derivation on the scene as written, to
/// [`MOVED_DERIVATION`] of the value (or of the tolerance, for a value of
/// zero), as the Static and Convergence tiers hold it of a moved run once
/// the case runs.  `moved` is pure, so this held while the cases were on
/// [`RED`] and no run was made: a derivation that read world x and z (Q.3's
/// did) failed here, by case and quantity, before the green rung met it.
/// Since rung W.3 none is on `RED` (asserted), and the cases walked are
/// every case whose scene has a pin or a slot (read from the scenes, so a
/// loop case added later is walked too; five at W.3, asserted not fewer).
#[test]
fn the_loop_cases_derive_the_same_moved() {
    assert!(
        !RED.iter().any(|r| r.1 == "the closed loop"),
        "rung W.3 took the closed loop's cases off RED: {RED:?}"
    );
    let loops: Vec<&str> = CASES
        .iter()
        .map(|c| c.name())
        .filter(|name| {
            let p = folder(name).join("scene.json");
            p.exists() && {
                let t = read_json(&p);
                ["pins", "slots"]
                    .iter()
                    .any(|k| t.get("tendons").and_then(|td| td.get(k)).is_some())
            }
        })
        .collect();
    assert!(loops.len() >= 5, "the closed loop's five cases: {loops:?}");
    for name in loops {
        let case = CASES
            .iter()
            .find(|c| c.name() == name)
            .unwrap_or_else(|| panic!("{name}: a case"));
        let scene = read_json(&folder(name).join("scene.json"));
        let h = step_of(&scene);
        let ex0 = case.derive(&scene, h);
        assert!(!ex0.is_empty(), "{name}: derives its quantities");
        for m in motions() {
            let exm = case.derive(&moved(&scene, &m), h);
            assert_eq!(
                ex0.len(),
                exm.len(),
                "{name} {}: the same quantities",
                m.label
            );
            for (e0, em) in ex0.iter().zip(&exm) {
                let d = (em.value - e0.value).abs();
                println!("{name} {}: {}: moved by {d:.3e}", m.label, e0.quantity);
                assert!(
                    d <= MOVED_DERIVATION * e0.value.abs().max(e0.tol),
                    "{name} {}: {} is {} moved, {} as written",
                    m.label,
                    e0.quantity,
                    em.value,
                    e0.value
                );
            }
        }
    }
}

/// The contact cases derive the same moved (rung Y.1, as rung W.1 held the
/// closed loop's): each contact case, derived on its scene under each of the
/// invariance tier's three motions, gives its derivation on the scene as
/// written, to [`MOVED_DERIVATION`] of the value (or of the tolerance, for a
/// value of zero).  The contacts name guides in their bodies' frames, so
/// [`moved`] leaves them as it leaves the stops; a derivation that read a
/// world axis for a body one, or asserted a geometric zero exactly, fails
/// here by case and quantity.  Rung Y.1 read the cases from `RED` while they
/// waited; rung Y.4 ran them all, so they are the cases named `contact_*`
/// (seven since rung Y.3's journal, asserted not fewer).
#[test]
fn the_contact_cases_derive_the_same_moved() {
    let cases: Vec<&str> = CASES
        .iter()
        .map(|c| c.name())
        .filter(|n| n.starts_with("contact_"))
        .collect();
    assert!(cases.len() >= 7, "the contact cases: {cases:?}");
    for name in cases {
        let case = CASES
            .iter()
            .find(|c| c.name() == name)
            .unwrap_or_else(|| panic!("{name}: a case"));
        let scene = read_json(&folder(name).join("scene.json"));
        let h = step_of(&scene);
        let ex0 = case.derive(&scene, h);
        assert!(!ex0.is_empty(), "{name}: derives its quantities");
        for m in motions() {
            let exm = case.derive(&moved(&scene, &m), h);
            assert_eq!(
                ex0.len(),
                exm.len(),
                "{name} {}: the same quantities",
                m.label
            );
            for (e0, em) in ex0.iter().zip(&exm) {
                let d = (em.value - e0.value).abs();
                println!("{name} {}: {}: moved by {d:.3e}", m.label, e0.quantity);
                assert!(
                    d <= MOVED_DERIVATION * e0.value.abs().max(e0.tol),
                    "{name} {}: {} is {} moved, {} as written",
                    m.label,
                    e0.quantity,
                    em.value,
                    e0.value
                );
            }
        }
    }
}

/// The belt's cases derive the same moved (rung AB.1, as rung Y.1 held the
/// contact cases' while they waited): each `belt_*` case, derived on its
/// scene under each of the invariance tier's three motions, gives its
/// derivation on the scene as written, to [`MOVED_DERIVATION`] of the value
/// (or of the tolerance, for a value of zero).  The cases wait on `RED`, so
/// no tier runs them moved yet; a derivation that read a world axis for a
/// body one (the wraps' axes, the carriage's slide, its load) fails here by
/// case and quantity before the belt runs.  Three cases (asserted).
#[test]
fn the_belt_cases_derive_the_same_moved() {
    let cases: Vec<&str> = CASES
        .iter()
        .map(|c| c.name())
        .filter(|n| n.starts_with("belt_"))
        .collect();
    assert_eq!(cases.len(), 3, "the belt cases: {cases:?}");
    for name in cases {
        let case = CASES
            .iter()
            .find(|c| c.name() == name)
            .unwrap_or_else(|| panic!("{name}: a case"));
        let scene = read_json(&folder(name).join("scene.json"));
        let h = step_of(&scene);
        let ex0 = case.derive(&scene, h);
        for m in motions() {
            let exm = case.derive(&moved(&scene, &m), h);
            assert_eq!(
                ex0.len(),
                exm.len(),
                "{name} {}: the same quantities",
                m.label
            );
            for (e0, em) in ex0.iter().zip(&exm) {
                let d = (em.value - e0.value).abs();
                println!("{name} {}: {}: moved by {d:.3e}", m.label, e0.quantity);
                assert!(
                    d <= MOVED_DERIVATION * e0.value.abs().max(e0.tol),
                    "{name} {}: {} is {} moved, {} as written",
                    m.label,
                    e0.quantity,
                    em.value,
                    e0.value
                );
            }
        }
    }
}

/// [`red_check`] fails on a wrong row, by name (rung Q.2): so the check that
/// keeps `RED` honest cannot erode to a pass.  Each wrong row is a real
/// case's with one column wrong, and each must fail saying why: a field the
/// refusal does not name, a capability not of [`CAPABILITIES`], a case
/// whose derive gives nothing (an invariance case), a case that runs (a
/// live case: the run exits 0), and a name that is no case; a field
/// that is only in the scene's path (the case's own name), which the
/// refusal does not name; (rung Q.3) a key of the refused array's echo,
/// `body_a`, which the message shows but does not name; and (rung Q.4)
/// for a refused kind, another kind, `pitch` (rung X.1; Q.4's `lead`: on the
/// joint's entry, not read before the kind is refused) and the bare `.kind`; and (rung Q.5) a
/// capability of several whose parts are not each one of [`CAPABILITIES`]
/// but "none", or name one twice; and (rung Q.6) the belt's `.closed` on a
/// law's case, which its refusal (`tendons.laws`) does not name; and (rung
/// Q.7) on the chain, whose run exits 0 and whose read fails naming
/// `reaction_force`, another array and a part of the name, and on the
/// ball's and the free part's cases each other's kind; and (rung AC.1) the
/// gimbal's kind, `universal`, which its refusal (at its first field,
/// `point`) did not name, and on the dropped part another kind; and (rung
/// AC.2) the gimbal's `point`, which the reader reads now (its refusal
/// names its kind), and the conical pendulum's kind, `ball`, which its
/// refusal (at its joint's `damping`) did not name; and (rung AC.4) every
/// row of the pendulum, which runs.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one table of wrong rows, each with the comment that says why it is wrong (rung AC.1 added two, AC.2 one)"
)]
fn a_wrong_red_row_fails_by_name() {
    let (red, ..) = *RED.first().expect(
        "a RED case to test the check with (when RED empties, this test's first row needs one)",
    );
    assert!(
        CAPABILITIES.iter().all(|c| !c.contains(" and ")),
        "no capability's words hold \" and \", RED's joiner: {CAPABILITIES:?}"
    );
    let wrong: [((&'static str, &str, &str), &str); 24] = [
        // (rung U.4) the coupling's cases left RED, so its first case was the closed loop's; (rung
        // W.3) the closed loop's left RED or wait for an output (RED's rows awaiting an output sit
        // with the joint reactions'), so it is the screw joint's, whose refusal names the kind:
        // the coupling's section is a field it does not name
        ((red, "the coupling", "tendons.couplings"), "not 65 naming"),
        // the case's own name is in the refusal's path, not in what it names
        ((red, "the coupling", red), "not 65 naming"),
        // a key of the refused array is in the message's echo of it, not in what it names
        ((red, "the coupling", "body_a"), "not 65 naming"),
        // (rung Q.4) a refused kind is named by its value: another kind, the key the thread's
        // lead sits under (rung X.2: goal-v1.14.0's `pitch`, on the body), and the bare
        // `kind` are not what the refusal names.  Rung X.3 took the screw's cases off RED, so
        // the rows were the ball's, refused by its kind's value ("ball") with the kinds the
        // reader takes listed in its words; rung AC.2 moved them to the gimbal, refused by
        // `Model::new` at its kind's value ("universal") with the kinds the step takes listed in
        // its words (the ball's refusal is its joint's `damping` now): another kind there, the
        // screw (which runs) and the bare `kind` are not what it names.  Rung AC.4 steps the
        // universal (the gimbal runs), so the rows were the conical pendulum's, refused at its
        // joint's `damping`: no kind is what it names.  Rung AC.4's second attempt reads that
        // field and steps the ball, so no RED case is refused at a kind any more: the rows
        // stay, each failing as a row of a case that runs
        (
            ("conical_pendulum", "a joint of more than one axis", "hinge"),
            "runs (exit 0)",
        ),
        (
            ("conical_pendulum", "a joint of more than one axis", "screw"),
            "runs (exit 0)",
        ),
        (
            ("conical_pendulum", "a joint of more than one axis", ".kind"),
            "runs (exit 0)",
        ),
        ((red, "the gears", "tendons.couplings"), "is not one of"),
        // (rung Q.5) several capabilities: each part one of CAPABILITIES, none "none", none twice
        (
            (
                "contact_snap",
                "contact between patches and the gears",
                "scenario.contacts",
            ),
            "is not one of",
        ),
        (
            (
                "contact_snap",
                "contact between patches and none",
                "scenario.contacts",
            ),
            "is not one of",
        ),
        (
            (
                "contact_snap",
                "contact between patches and contact between patches",
                "scenario.contacts",
            ),
            "is not one of",
        ),
        // (rung Q.6) a law's refusal did not name the belt's field (rung Z.3: on the wedge's,
        // refused at its .mu); (rung Z.4) the wedge runs, its friction the row it waited for; and
        // cam_lift runs; ratchet_clicks runs, its read the law_gap it waited for
        (
            ("law_wedge", "a law between two coordinates", ".mu"),
            "runs (exit 0)",
        ),
        (
            ("ratchet_clicks", "a law between two coordinates", "law_gap"),
            "runs (exit 0)",
        ),
        (
            ("cam_lift", "a law between two coordinates", "tendons.laws"),
            "runs (exit 0)",
        ),
        // (rung AB.4) the belt runs: its row, the cable's .closed, is one to take off
        (("belt_ratio", "the belt", ".closed"), "runs (exit 0)"),
        // (rung Q.7) an output row: the chain runs, and its read fails naming reaction_force, not
        // another array, nor a part of the name; (rung AA.3) the run writes reaction_force and the
        // read holds, so a row naming any array is one to take off
        (
            ("chain_reactions", "joint reactions", "reaction_torque"),
            "runs (exit 0)",
        ),
        (
            ("chain_reactions", "joint reactions", "reaction"),
            "runs (exit 0)",
        ),
        // (rung Q.7) one refused kind does not pass for another
        (
            ("conical_pendulum", "a joint of more than one axis", "free"),
            "runs (exit 0)",
        ),
        // (rung AC.4) the free part's cases run: a RED row naming them fails saying so
        (
            ("free_drop", "a joint of more than one axis", "ball"),
            "runs (exit 0)",
        ),
        // (rung AC.1) the gimbal was refused at its universal's first field, before its kind; rung
        // AC.2 reads the field, and its refusal names the kind: the field is not what it names;
        // nor is the dropped part's another kind; nor (rung AC.2) the conical pendulum's kind,
        // its refusal being its joint's `damping`'s
        (
            ("gimbal", "a joint of more than one axis", "point"),
            "runs (exit 0)",
        ),
        (
            ("conical_pendulum", "a joint of more than one axis", "ball"),
            "runs (exit 0)",
        ),
        (
            ("dropped_part", "a joint of more than one axis", "ball"),
            "runs (exit 0)",
        ),
        (
            ("tackle", "the coupling", "tendons.couplings"),
            "gives no quantity",
        ),
        (
            ("drawer_slide", "the coupling", "tendons.couplings"),
            "runs (exit 0)",
        ),
        (
            ("no_such_case", "the coupling", "tendons.couplings"),
            "no case of CASES",
        ),
    ];
    for (row, says) in wrong {
        let e = red_check(row)
            .err()
            .unwrap_or_else(|| panic!("{row:?} holds as a RED row"));
        println!("{row:?}: {e}");
        assert!(
            e.contains(says),
            "{row:?} fails, but not saying {says:?}: {e}"
        );
    }
}

/// Rung AC.4 (the owner's ruling 2 of 2026-12-07): the conical
/// pendulum's chord lags at its scene's step, held to the digits
/// [`ConicalPendulum`]'s doc quotes them with, and its tolerances their
/// [`CONE_LAG_MARGIN`] multiples, so a scene edited or the derivation
/// changed cannot leave the doc's numbers stale.
#[test]
fn the_conical_pendulums_chord_lag_is_its_doc_s() {
    let scene = read_json(&folder("conical_pendulum").join("scene.json"));
    let cone = Cone::of(&scene);
    let h = step_of(&scene);
    let d = ConicalPendulum.derive(&scene, h);
    let (dw, dth) = (cone.rate_lag(h), cone.angle_lag(h));
    println!("conical_pendulum: the chord's lag {dw:.4e} rad/s, {dth:.4e} rad at h = {h:e} s");
    assert!((h - 5e-4).abs() <= 0.0, "the doc's step");
    assert!((dw - 0.0342).abs() <= 5e-5, "the rate's lag {dw}");
    assert!((dth - 2.207e-3).abs() <= 5e-7, "the angle's lag {dth}");
    assert!((d[0].tol - CONE_LAG_MARGIN * dth).abs() <= 0.0);
    assert!((d[1].tol - CONE_LAG_MARGIN * dw).abs() <= 0.0);
}

/// AC.0's numbers for goal-v1.19.0's three cases (rung AC.1), held: each
/// case's derive on its committed scene gives the numbers its doc quotes
/// from AC.0-derive's section 8 (printed there by a script on the scenes'
/// fields), so a scene edited or a derivation changed cannot leave a doc's
/// number stale.  Each number is compared to the digits it is quoted with.
#[test]
fn the_multi_axis_cases_derive_ac0_s_numbers() {
    let scene = |name: &str| read_json(&folder(name).join("scene.json"));
    // the conical pendulum (AC.0's section 8.1)
    let cone = Cone::of(&scene("conical_pendulum"));
    let th = cone.angle();
    let left = (-cone.settling() * cone.duration).exp();
    println!(
        "conical_pendulum: th* = {th:.16}, settling {:.4} /s, left {left:.3e}",
        cone.settling()
    );
    assert!((th - 1.119_647_171_767_102_8).abs() <= 1e-15, "th* {th}");
    assert!((cone.settling() - 9.960).abs() <= 5e-4, "settling");
    assert!((left - 1.05e-13).abs() <= 5e-16, "left {left:e}");
    let d = ConicalPendulum.derive(&scene("conical_pendulum"), 5e-4);
    assert!((d[0].value - th).abs() <= 0.0, "the derive's cone angle");
    // the gimbal (AC.0's section 8.2): (t, along n_o, along n_i, across, w)
    let table = [
        (
            0.5,
            [
                0.245_473_631_236,
                0.120_798_897_850,
                0.030_845_022_659,
                0.961_352_644_571,
            ],
        ),
        (
            1.0,
            [
                0.464_521_359_639,
                0.217_117_400_384,
                0.118_611_776_418,
                0.850_300_645_292,
            ],
        ),
        (
            1.5,
            [
                0.766_584_272_723,
                -0.032_036_490_476,
                -0.038_361_186_621,
                0.640_195_779_003,
            ],
        ),
        (
            2.0,
            [
                0.891_450_256_334,
                -0.108_123_346_707,
                -0.325_404_745_286,
                0.296_205_222_985,
            ],
        ),
    ];
    let g = Gimbal.derive(&scene("gimbal"), 5e-4);
    for (t, row) in table {
        for (k, want) in row.iter().enumerate() {
            let e = g
                .iter()
                .filter(|e| e.quantity.starts_with(&format!("platform turn at {t} s,")))
                .nth(k)
                .unwrap_or_else(|| panic!("the gimbal's row at {t} s"));
            println!("gimbal: {} = {:.12}", e.quantity, e.value);
            assert!(
                (e.value - want).abs() <= 5e-13,
                "{}: {}",
                e.quantity,
                e.value
            );
        }
    }
    // the hinges' gimbal derives the same table from its own scene (the universal's answer is
    // the two hinges' in series, AC.0's section 8.2)
    let ga = GimbalAngles.derive(&scene("gimbal_angles"), 5e-4);
    assert_eq!(ga.len(), g.len(), "the two gimbals read the same times");
    for (a, b) in ga.iter().zip(&g) {
        assert!(
            (a.value - b.value).abs() <= 0.0,
            "{} against {}",
            a.quantity,
            b.quantity
        );
    }
    // the dropped part (AC.0's section 8.3 on its own scene's numbers)
    let dp = scene("dropped_part");
    let drop = Drop::of(&dp);
    let x = drop.peak();
    println!(
        "dropped_part: x = {x:.18}, T = {:.15}",
        drop.ea * x / drop.l0
    );
    assert!((x - 0.004_836_304_145_990_857).abs() <= 1e-18, "x {x}");
    assert!(
        (drop.ea * x / drop.l0 - 12.090_760_364_977_143).abs() <= 1e-14,
        "the peak tension"
    );
    let d = DroppedPart.derive(&dp, step_of(&dp));
    println!("dropped_part: spin tolerance {:.3e} rad/s", d[2].tol);
    assert!(
        d[2].value == 0.0 && (d[2].tol - 1.5e-4).abs() <= 1e-15,
        "the spin's row"
    );
}
