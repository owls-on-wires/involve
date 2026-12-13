//! The tendon mode's named numerical constants, each with the Python's
//! name, value and reason (the Python engine's `involve/tendon.py`, "numerical
//! constants (each with its reason)"; phase R's ground rule 3, 0.2.0: "the
//! same named constants ... in one module").
//!
//! They live here, in the lowest crate that reads any of them (the tangent
//! iteration reads `TANGENT_TOL`, `TANGENT_MAX` and `INSIDE_EPS`; the mesh
//! queries `ROUTE_REACH`), and the solver and monitor crates use them from
//! here, so there is one module and one value of each.  The reasons are the
//! Python's, kept word for word where they explain a choice; the rung that
//! introduced each is named so its design record entry can be found.

/// s: the default step.  Accuracy, not stability, sets it (backward
/// Euler): the calibrations' answers move < 0.1 % between STEP / 2 and
/// 2 STEP (`test_T_1_step`).
pub const STEP: f64 = 1e-4;

/// A share of a unit axis: a wrap's or drum's default `ref`, and a guide's
/// angles' origin without one, is x (the body frame's, or the world's for a
/// guide) made perpendicular to the axis, or y where the axis's x part is
/// this or more (the Python engine's `_perp` and `guides.default_ref`): x
/// projected off an axis near it is short, its direction ill-conditioned.
/// The rule is this share; the angle it makes with x, `acos` of it, 25.84
/// degrees ([`ref_fallback_deg`]), is printed from it to one decimal wherever
/// a page or a message states it (rung P.3, 1.3.1's item 7: the scene
/// format's page said 26 and the model page 25.8, each typed in).
pub const REF_FALLBACK_X: f64 = 0.9;

/// The angle from x within which an axis takes y as its default `ref`
/// (degrees): `acos(REF_FALLBACK_X)`.
#[must_use]
pub fn ref_fallback_deg() -> f64 {
    REF_FALLBACK_X.acos().to_degrees()
}

/// N (or N m): the residual a step is accepted at - a micro-newton on a
/// cord tension of order 1 N, far under any tolerance the ladder asks.
pub const NEWTON_TOL: f64 = 1e-8;

/// Newton iterations before the step is halved.
pub const NEWTON_MAX: usize = 30;

/// A step is halved at most this many times (1/256) before the run stops.
pub const HALVINGS: usize = 8;

/// m: the tangent points' fixed-point iteration has converged when no
/// tangent point moved by more than this in a pass (float64's floor at
/// 0.1 m).
pub const TANGENT_TOL: f64 = 1e-13;

/// The tangent iteration's most passes.
pub const TANGENT_MAX: usize = 200;

/// Relative: a neighbour within this of a wrap's (or drum's) circle is
/// taken on it (its radius clamped to `R (1 + INSIDE_EPS)`, so the tangent's
/// `acos(R / r)` stays defined; the node is flagged `inside`).
pub const INSIDE_EPS: f64 = 1e-12;

/// A span's centre line more than this many cord radii inside a body is
/// `route_through_body`: the whole cord section in resin, not a graze of
/// its surface.
pub const ROUTE_CLEARANCE_RADII: f64 = 1.0;

/// Cord radii: `route_through_body` measures a sampled point's depth from
/// the nearest face of the mesh within this many cord radii of it; a point
/// with no face that near is deeper than the check measures, and its depth
/// is written `inf`.  The literal the route monitor had since rung R.5,
/// named for `involve limits` (rung D.3 of 1.2.1: `docs/model.md`
/// quotes it); the same value, so no run's bytes move.
pub const ROUTE_DEPTH_RADII: f64 = 4.0;

/// m: a span's start is classed inside / outside by its nearest face
/// within this (a ray through the whole mesh only past it: 1 s a point on a
/// 0.3 M face mesh).
pub const ROUTE_REACH: f64 = 2e-3;

/// rad: a via without a normal folds when its spans are within this of
/// 180 deg (`math.radians(1.0)`).
pub const FOLD_MARGIN: f64 = 1.0 * std::f64::consts::PI / 180.0;

/// m: a stop's gap below -this is `joint_past_stop` (the step's resolution
/// is ~1e-9).
pub const STOP_PAST: f64 = 1e-6;

/// m: the creep the regularized friction fallback gives up, δ (rung AI.1, 1.24.0's item 3;
/// AI.0-derive section 5.1; moved here from `involve_tendon`'s `solver::soft` at rung AI.4 so
/// `involve limits` prints it): the most a stuck friction row may move, at the farthest point
/// it carries, over the whole run, while its load is within `1 / sqrt(2)` of its bound.  It
/// is the length the model already declares the resolution of a drawn mechanism,
/// [`STOP_PAST`] (equal to the validator's `PIN_GAP`, two points at six significant digits,
/// `2 x 0.5e-6` m).  The 1.24.0 batch's ruling Q2 names `MESH_FIT` for it; that constant is
/// a relative share with no unit, of the same value, so the length is this one.  Each row's
/// transition velocity is `SOFT_CREEP / (lever T)`, T the run's duration, and summary.md
/// states the point's, `SOFT_CREEP / T`, beside the creep the run measured.
pub const SOFT_CREEP: f64 = STOP_PAST;

/// The most the dot product of a stop's two face normals may be, each in
/// the world at the scene's pose: the faces must face each other, their
/// normals opposed to within about 2.6 deg (acos(0.999)), or the stop is
/// refused when the model is built.  The literal the model had since rung
/// R.3, named for `involve limits` (rung D.3 of 1.2.1); the same
/// value, so no run's bytes move.
pub const STOP_OPPOSED: f64 = -0.999;

/// Steps: a hinge thrust bearing's normal force (rung 5.2) is the axial
/// pull of the last committed step, not the step's own.  Why: it depends on
/// every cord's tension, and left out of the Jacobian it cost a Newton
/// iteration a step (a third of mk2's cycle); lagged, its error is the
/// pull's change over one step times mu x radius - on mk2's drum 1e-5 of
/// the motor's torque at the 1 ms step (the run's thrust is ~1 N and
/// changes by ~1e-2 N a step).
pub const THRUST_LAG: usize = 1;

/// The most a joint's friction that reads its reaction may feed back on
/// itself through the lag (rung AA.4, 1.17.0; the owner's ruling 2 (a),
/// AA.0-derive's section 5): a `mu` on a joint in a chain, or on a hinge
/// on the world at a pin radius, is bounded by the joint's reaction of the
/// last accepted step, and the friction it gives moves that reaction by
/// `M d / I_a` per N m on a hinge (the bodies it carries turning about its
/// axis, the parent held: M their mass, d their centre's distance from
/// the axis, `I_a` their inertia about it), so the lagged bound iterates
/// with the gain g = mu `pin_radius` M d / `I_a`, read at the scene's pose,
/// and a gain at or past this is refused (65).  Why a half: the lag's error
/// grows by 1 / (1 - g), at most 2 here; the ladder's cases sit at 1.25e-3
/// (`chain_pendulum`, mu `pin_radius` / c for a point mass) and 9.0e-3
/// (`pin_friction`).  A slide's mu and a thrust bearing's along the axis
/// do not feed back: a force along the axis does not move the reaction
/// across it, nor a torque about the axis the thrust along it.
pub const PIN_LAG_GAIN: f64 = 0.5;

/// m: a closed stop whose gap at the step's start is within this of zero
/// holds that gap through the step instead of driving it to exactly zero
/// (rung 5.2, attempt 3).  Why: the gap is a difference of poses ~1 m from
/// the origin, resolved by float64 to ~1e-16 m, so a seated stop starts
/// each step a few ulps open or shut (mk2's C-D at the lock stall:
/// -4.6e-15 m).  Driving that to zero asks the stop's row for a relative
/// velocity g0 / h, while a stuck slide friction on the same coordinate
/// asks for zero: two rows on one motion, inconsistent by g0 / h - a
/// residual gmass g0 / h^2 that no Newton iteration can remove and that
/// every halving of the step makes 4x larger (the verifier's 0.5 ms cycle,
/// halved to 2 us and stopped at t = 1.985 s).  Held, the two rows agree.
/// 1e-12 m is 1e4 ulps at 1 m and 1e6 under `STOP_PAST`: a gap held at this
/// size is not a measurable gap; anything larger is closed as before.
pub const GAP_HOLD: f64 = 1e-12;

/// Relative: an LU pivot under this x the largest marks the step's
/// Jacobian singular, and the Newton direction is the least-norm one
/// (lstsq).  Why: a stuck slide friction and a seated stop on the same
/// coordinate are a statically indeterminate pair - the rows fix the
/// motion, nothing fixes how the load splits between the stop's force and
/// the friction's (cond 1e17 against ~1e8 for a determinate step) - and
/// the plain solve returned an arbitrary split of order 1e7 N, which the
/// line search could only shrink; the least-norm direction keeps the split
/// where the predictor left it (rung 5.2, attempt 3).
pub const SINGULAR_PIVOT: f64 = 1e-13;

/// N s/m: a viscous drag on every node's slide rate (rung T.2).  Why: a
/// taut stretch of cord between two slack segments (mk2's blade strings,
/// slack by design, still carrying a few mN in their middle) can shift
/// along its route at no cost - the capstan law leaves the slide
/// undetermined, the step's Jacobian singular (cond 1e18), and Newton
/// thrashed 7 - 12 iterations a step with every step halved.  The drag
/// picks the shift of least slide.  Its bias on a sliding node's tension
/// ratio is drag x speed / T: 1e-7 at 1 m/s and 1 N - under T.1's capstan
/// tolerance (1e-6) and every other criterion.
pub const NODE_DRAG: f64 = 1e-7;

/// Rows: Newton's residual at the halving's floor is accepted when every
/// row is within this many times the change one double of every quantity
/// it depends on makes in it, the unknowns and (rung M.4b) the body
/// positions (`involve_tendon::linalg::at_float_floor`; rung M.4a, Involve's
/// own, not the Python's).  Why: N.0's counterweight pushed at 0.7 s stood
/// on the nearest double to a node's root for 30 iterations at h = 3.9e-7
/// s, 1.54e-8 N against `NEWTON_TOL`'s 1e-8, and the run stopped; one
/// double's reach there is 1.32e-8 N, and the row's own arithmetic (a
/// strain `l / L0 - 1` at ulp(1)) adds about as much again.  4 leaves room
/// for both and is still 1e-7 N there, under every tolerance the ladder
/// asks of a cord's tension.
pub const FLOOR_ULPS: f64 = 4.0;

/// Steps (of the scene's `step`): a step that fails at the halving's floor
/// is a segment's run-out when a span's straight length, or a segment's
/// rest length, shrinking at its rate over the last committed step, would
/// reach zero within this many steps (rung S.2, S.1's verifier's fault 1;
/// Involve's own, not the Python's).  Why: S.1 read the segment's length
/// and rest length within one step.  Beside a wrap those hold half the
/// wrap's arc and never near zero: the verifier's damped tail drawn onto its
/// post failed with its segment 26 mm long and its straight span 0.22 mm,
/// and no event.  And a damped drum winding its weight in failed with the
/// segment's rest length 4.0e-5 m, 2.7 steps from zero at its rate, outside
/// one step.  The span is read now, and 10 steps hold both with room; at a
/// metre a second and the default step that is a millimetre.
pub const RUN_OUT_STEPS: f64 = 10.0;

/// Relative: a span shorter than this share of its longest length, and
/// pointing against its direction then, is a segment run out: its end has
/// passed its node beside it (rung S.2, S.1's verifier's fault 2; Involve's
/// own, not the Python's).  Why: the per-step test (a span reversed over one
/// step) sees an end go through its node, not one that passes a few
/// millimetres beside it, whose span turns over several steps: the
/// verifier's tail driven up 2 mm beside its via ran to its end, and
/// `docs/examples/5-drum`'s weight, wound in past its take-off 5.8 mm off,
/// ran 0.12 s on with its tension climbing from 1.4e4 N to 1.3e8 N, no
/// event either way.  The model has no contact between an end and its node,
/// so which pass is a knot meeting its post is a choice: 0.05 takes an end
/// that passes within a twentieth of the length it came from, and lets one
/// swing round its node farther off, the cord pivoting there.
///
/// Why a share of the span's own longest length, a constant (rung P.2,
/// 1.3.1's item 3, its rule written before the measurement: keep the
/// definition that fires on no run that ran whole under 0.05 and stops no
/// run-out later than 0.05 does, the simplest among ties).  Measured on the
/// 192 run-outs of S.1's and S.2's sweeps and probes, S.3's verifier's
/// 96-scene sweep, `T1/faults`' old fold and the docs examples (1,295 runs):
/// the same share of the segment's rest length missed 76 of them and stopped
/// 6 later (5-drum's wind-in 0.8152 to 0.9376 s: beside a node the rest
/// length holds the cord the segment had, far longer than its span), of the
/// span's length at the step's start or an absolute length at the
/// solve's resolution (`newton_tol L0 / EA`) 79 and 7: the per-step reversal
/// test alone, blind to an end going by beside its node over several
/// steps.  None fired on a run that ran whole.  At 0.02 the drum wind-in
/// returned to S.1's symptom and at 0.1 three more of S.2's 80 pairs ran
/// out (S.2's verifier).
pub const RUN_OUT_PASS: f64 = 0.05;

/// Relative: a frame interval's leftover after its whole steps, under this
/// share of the step, is taken into the interval's last step rather than
/// made a step of its own (rung S.2, S.1's verifier's fault 3; Involve's
/// own, not the Python's).  Why: where the step nearly divides the frame
/// interval (`step` 3.333333e-5 s at 100 frames a second, or the rate
/// 99.99999 at the default step) the count of S.1 left a last step of 1e-9
/// s at every frame, which failed beside a seated stop and was
/// halved to 3.9e-12 s, and the counterweight stopped at 0.12 or 0.17 s.
/// A last step at most 1 % longer than the step changes nothing the step's
/// accuracy is judged by (the calibrations move under 0.1 % between half
/// and twice the step).
pub const STEP_ABSORB: f64 = 0.01;

/// Relative (a share of the scene's step): the shortest part a step is split
/// into at a damped segment coming taut (rung P.1, 1.3.1's item 1;
/// Involve's own, not the Python's): the halving's floor, `1 / 2^HALVINGS`
/// (1/256), derived from `HALVINGS`.  A segment whose crossing, as located,
/// lies nearer the step's start than this is taken as taut from the start,
/// and one nearer its end as taut at the end: the step is taken whole (rung
/// P.2, P.1's verifier's fault 3: P.1 judged it on the first estimate).  Why:
/// a part shorter than the floor is a step the halving itself would not
/// take, its damping stiffness `EA (1 + damping / h) / L0` hundreds of
/// times the step's, and the jump it would place lies within that floor of
/// where the unsplit step puts it.
pub const SPLIT_LEAST: f64 = halving_floor();

/// `1 / 2^HALVINGS`, in a const context (`powi` is not const).
const fn halving_floor() -> f64 {
    let mut f = 1.0;
    let mut i = 0;
    while i < HALVINGS {
        f *= 0.5;
        i += 1;
    }
    f
}

/// Newton tolerances (`newton_tol / EA`, a strain): a step is split for a
/// segment coming taut only where its strain at the unsplit step's end
/// exceeds this many times `newton_tol` over its cord's `EA` (rung P.2,
/// P.1's verifier's fault 2; Involve's own).  Why that strain: it is the one
/// a solve resolves no finer than.  A node's row is in newtons, its residual
/// `ds / gam` with `gam = L0 / EA` (the shorter segment's), so Newton,
/// stopping at `newton_tol`, leaves the cord's slide over the node, and with
/// it a segment's route length less its cord, uncertain by `gam newton_tol`
/// = `L0 newton_tol / EA`: a strain of `newton_tol / EA`, whatever the
/// segment's length.  A segment that reaches its rest length and stays
/// there while cord runs over a node (the stress cords of S.2's verifier,
/// `ps_0.003` of its sweeps) ends the step a few of those over zero or
/// under it, a crossing of the solve's own resolution that places nothing:
/// P.1 split there 231 of 525 times on the stress cords at 1e-5 s (230 of
/// them with the unsplit end's strain under `newton_tol / EA`, the largest
/// 4.6e-11 at an `EA` of twenty thousand newtons, 92 times it), spending
/// up to `SPLIT_ITERS` solves each and 13 of the 24 failed locates; every
/// crossing that pulled had a strain at least 1.6e3 times it.  1 takes
/// exactly the resolution: the threshold moves with the scene's
/// `newton_tol` and each cord's stiffness, not a bare strain.
pub const SPLIT_STRAIN: f64 = 1.0;

/// Splits: the most times one step is split for one segment coming taut
/// (rung P.1, 1.3.1's item 1; Involve's own).  A step in which several
/// damped segments come taut is split at the earliest, and its remainder
/// may be split again for another, each segment at most this often, so a
/// step has at most this many splits for each damped segment of the scene.
/// Why: the split is there to put the damper's jump (`c v` at contact) at
/// its instant; once a segment has been placed at its contact it is taut
/// (or within the located instant's tolerance of it) for the rest of the
/// step, and a second split for it would place nothing.
pub const SPLITS_PER_SEGMENT: usize = 1;

/// Solves: the most solves of a split step's first part spent locating the
/// instant a segment comes taut (rung P.1; Involve's own; derived since rung
/// C.2).  The first is where the segment's strain, at its rate at the step's
/// start, reaches zero (else the linear root between the step's ends); each
/// one after is aimed at the root a model of the strain predicts (the slack
/// side's quadratic, or the taut side's secant), a little past it after a
/// slack point and short of it after a taut one; and wherever the last two
/// solves did not together halve the bracket, at its middle.  Why this many:
/// with that rule any three solves halve the bracket at least once, so
/// `3 ceil(log2(1 / SPLIT_TOL))` solves (60) bring the whole step to
/// `SPLIT_TOL` whatever the strain's shape; a locate that reaches the bound
/// has located its instant (`involve_tendon`'s `Halving` and its test, an
/// adversary's solves through the rule).  C.2 derived the bound as twice
/// the halvings and two (42), taking the rule to halve the bracket every
/// second solve; two aimed solves that each shrink it a little and together
/// not quite by half can follow every bisection, and 42 such solves left
/// 6.1e-5 of the step (C.2's verifier's fault 1, rung C.2b).  A rule that
/// halves every second solve was built and measured in C.2b and kept the
/// cap at 42 at the price of 66 % more solves on the v1.5 sweeps' splits
/// (`Halving`'s comment).  Most take 4 (measured at rung P.2, 1.3.1,
/// on the sixty hangs: the bracket closed from both sides).  Until C.2
/// the bound was 8 and a locate there returned the latest slack-side point
/// with its bracket wider than `SPLIT_TOL`: 596 of the 3,459 splits of
/// v1.5's sweeps, up to 0.032 of the step, where a segment held at its rest
/// length (its strain standing still until a kink) gave the quadratic
/// nothing to aim at, or predictions landed just past the contact.
pub const SPLIT_ITERS: usize = 3 * bisections_to(SPLIT_TOL);

/// The halvings that bring 1 to `share` or under, in a const context.
const fn bisections_to(share: f64) -> usize {
    let mut w = 1.0;
    let mut n = 0;
    while w > share {
        w *= 0.5;
        n += 1;
    }
    n
}

/// Relative (a share of the step): a split's instant is located when the
/// bracket the locate's solves leave on it, a slack-side point (the
/// segment's strain at the first part's end at most zero) and a taut or
/// failed one, is within this of the step; the first part ends at the
/// bracket's slack end, at most this share of the step before the contact
/// (rung P.1; rung P.2, P.1's verifier's fault 1, which found P.1's test,
/// the strain over the bracket's secant slope, passing a taut point 7.6e-4
/// of a step late where the taut side is flat).  Why this value: the
/// damper's pull a located instant early by `dt` misplaces is `c v dt` over
/// the remainder's length of its jump, at most `SPLIT_TOL / SPLIT_LEAST`
/// (2.6e-4) where the remainder is the shortest a split leaves and a
/// millionth where it is the whole step, under every tolerance the
/// calibrations ask.
pub const SPLIT_TOL: f64 = 1e-6;

/// Relative: a coupling given by pitch radii (rung U.3, 1.12.0; the owner's
/// ruling 2 (a)) has its sign from the scene's pose, and the pose must fit
/// the radii within this share of them: two hinges' centre distance `r_a +
/// r_b` (outside) or `|r_b - r_a|` (inside) and their axes parallel, a
/// rack's pitch line `r_a` from the pinion's axis and its axis across it;
/// otherwise the model refuses the coupling by name.  Why this share: a
/// scene's positions are typed to a few digits and a distance between two
/// of them carries their rounding, a few 1e-16 of the larger relative to
/// the radius (a ladder case moved 0.5 m with a 10 mm radius: 1e-14), so a
/// mesh drawn to a micrometre on a 1 m radius still fits, while a mesh off
/// by a tooth's play (0.05 mm on 10 mm, 5e-3) is refused - it is another
/// mechanism, whose sign the pose cannot tell.
pub const MESH_FIT: f64 = 1e-6;

/// rad: a closed cord's (a belt's) wraps must turn about parallel axes,
/// each its own sense (rung AB.3, 1.18.0; the owner's ruling 5 (a)), each
/// within this angle of the first's line, or the model refuses the cord by
/// name (`route::closed_axis`): its crossing is judged in the plane normal
/// to that axis, which a tilted pulley has no single one of.  Why this
/// angle: the twist's parallel test's (`twist::TWIST_PARALLEL`, taken from
/// it), a scene's axes typed to 7 decimals or turned by a quaternion so
/// typed being ~1e-7 rad off their line, while a pulley truly tilted (1e-3
/// rad, the refusal's test) is a thousand times past it.
pub const BELT_PARALLEL: f64 = crate::twist::TWIST_PARALLEL;

#[cfg(test)]
mod tests {
    #[test]
    #[expect(
        clippy::float_cmp,
        reason = "a value read back or computed by the same arithmetic must equal its expectation to the bit"
    )]
    fn fold_margin_is_pythons_radians() {
        // math.radians(1.0) is degrees * (pi / 180): the same double
        assert_eq!(super::FOLD_MARGIN, 0.017453292519943295);
    }

    #[test]
    fn split_iters_is_three_times_the_bisections_to_split_tol() {
        assert_eq!(super::bisections_to(super::SPLIT_TOL), 20);
        assert!(0.5f64.powi(20) <= super::SPLIT_TOL && 0.5f64.powi(19) > super::SPLIT_TOL);
        assert_eq!(super::SPLIT_ITERS, 60);
    }

    #[test]
    #[expect(
        clippy::float_cmp,
        reason = "a power of two computed by halving is exact: it must equal its expectation to the bit"
    )]
    fn split_least_is_the_halvings_floor() {
        assert_eq!(super::SPLIT_LEAST, 1.0 / 256.0);
        assert_eq!(
            super::SPLIT_LEAST,
            0.5f64.powi(i32::try_from(super::HALVINGS).unwrap())
        );
    }
}
