//! The regularized friction law (rung AI.1, 1.24.0's items 1 and 3; AI.0-derive section 5):
//! a mode of the step in which every box-form friction row (a joint's, a contact's tangent
//! pair, a law's, a coupling's loss) is the single-valued, smooth law
//!
//! ```text
//! f = -B v / sqrt(v^2 + v_t^2)      (a contact: v the tangent pair, |v| its norm)
//! ```
//!
//! in place of Coulomb's box `f in [-B, B]`, written as the row `r = f + B v / sqrt(v^2 +
//! v_t^2)` with its analytic Jacobian (each row's builder in `solver.rs` names its columns).
//! It is the fallback 1.24.0 adds for the configurations with no rigid answer (AI.0's bin c:
//! a free body on two friction faces, a jam past `90 deg - atan(mu)`): every row is then a
//! strictly monotone function of its rate with 1 on its own force, so the step always has a
//! Newton slope and the multi-valued stick is gone.  What it gives up is stated: under a
//! load `F < B` a stuck row creeps at `v_t s / sqrt(1 - s^2)`, `s = F / B`, and a slipping
//! row's force is short of `B` by `B (1 - v / sqrt(v^2 + v_t^2))`, at most `B (v_t / v)^2 /
//! 2` at a speed `v >> v_t`.
//!
//! A run reaches the mode only through the fallback (rung AI.2, [`Solver::regularize`]): a
//! leaf of the halving whose own solve and whose rescue both failed at the floor, where the
//! run would otherwise stop, is solved again in the mode, counted in
//! `Counters::regularized` and said as a `solver.regularized` event under
//! `INVOLVE_TELEMETRY`; the mode is cleared after that one solve.  The other place that sets
//! it is [`Solver::soft_for_test`], compiled only into the crate's unit tests; a test reads
//! the sources to hold that these two are all (`soft_tests`'
//! `only_the_fallback_and_the_test_hook_set_the_soft_mode`).

use involve_geom::consts::STOP_PAST;
use involve_geom::pose::Joint;
use involve_geom::route::Warm;

use super::{Ctx, Eval, NULL_ROW, Solver, Stall};
use crate::Error;

/// m: the creep the regularized law gives up, δ (AI.0-derive section 5.1): the most a stuck
/// row may move, at the farthest point it carries, over the whole run.  It is the length the
/// model already declares the resolution of a drawn mechanism, `STOP_PAST` (a stop's depth
/// past its face that is an event, 1e-6 m; equal to the validator's `PIN_GAP`, two points
/// at six significant digits, `2 x 0.5e-6` m).
///
/// The transition velocity of a row is the one expression [`Soft::vt`] computes from it:
///
/// ```text
/// v_t = SOFT_CREEP / (lever T)
/// ```
///
/// T the run's duration, `lever` the row's (m per unit of its rate: 1 for a point's
/// velocity, the turn's lever for a rate in rad/s, [`Solver::coord_lever`]).  What it bounds:
/// a stuck row under a load ratio `s = F / B` settles where `B phi(v) = F`, the rate `v_t s
/// / sqrt(1 - s^2)`, so over the run's T it creeps `v_t T s / sqrt(1 - s^2) = (SOFT_CREEP /
/// lever) s / sqrt(1 - s^2)`, and its farthest point `SOFT_CREEP s / sqrt(1 - s^2)`: at most
/// `SOFT_CREEP` for `s <= 1 / sqrt(2)`, and growing without bound as the load nears the
/// bound (`soft_incline_creep` holds the rate).  AI.0's section 5.4 derived the flat bound
/// `v_t T` for the saturated ramp `B clamp(v / v_t, -1, 1)`; the pass line's law is the
/// smooth one (C-infinity, no kink for Newton), which trades that flat bound for this one.
/// It lives here, not in `involve_geom::consts`: every constant there is a key `involve
/// limits` prints, whose printer is not this rung's (AI.2's report, deferred).
pub(crate) const SOFT_CREEP: f64 = STOP_PAST;

/// A step's solve: its evaluation and context where it converged (`Solver::solve`'s).
type Solved = Option<(Eval, Ctx)>;

/// The soft mode's parameter: the run's duration T, which turns [`SOFT_CREEP`] into each
/// row's transition velocity.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Soft {
    /// The run's duration (s).
    pub(crate) duration: f64,
}

impl Soft {
    /// The transition velocity of a row of lever `lever` (m per unit of its rate):
    /// `SOFT_CREEP / (lever T)`, in the row's own units (m/s, or rad/s for a turn).
    pub(crate) fn vt(self, lever: f64) -> f64 {
        SOFT_CREEP / (lever * self.duration)
    }
}

/// The smooth sign `phi(v) = v / sqrt(v^2 + v_t^2)` and its slope `v_t^2 / (v^2 +
/// v_t^2)^(3/2)`.
pub(crate) fn phi(v: f64, vt: f64) -> (f64, f64) {
    let s = v.hypot(vt);
    (v / s, vt * vt / (s * s * s))
}

impl Solver {
    /// The T the fallback derives its transition velocities over (rung AI.2): the run's
    /// duration as `run::prepare` sets it, but never under one scene step.  A solver built
    /// without a duration (0), or a run shorter than one step, takes the step: a T under one
    /// step would give a `v_t` over `SOFT_CREEP / (lever h)`, a creep over a single step past
    /// `SOFT_CREEP` (AI.1's verifier's minor note 10; `f64::max` also passes over a NaN).
    pub(crate) fn soft_span(&self) -> f64 {
        self.span.max(self.model.h)
    }

    /// The regularized fallback (rung AI.2, 1.24.0's item 1): the step of h ending at `t1`
    /// solved again, from the same predictor and warm start (`warm0`) as the rescue's, with
    /// every box-form friction row on the smooth law (the soft mode, for this one solve), at
    /// the halving's floor's acceptance.  Called by `Solver::step_in` only where the step's
    /// own solve and the rescue both failed, at the halving's floor or (`SOFT_ARMED`) at
    /// `RESCUE_DEPTH` in a run a regularized step has armed: so a run whose rigid step never
    /// fails at the floor is decided as before, to the byte.
    ///
    /// Returns the solved step, if any, and the worst row of its Newton where it stalled
    /// (the stop's second attempt, [`Stall`]).  A solved one is counted in
    /// `Counters::regularized`; each attempt is a `solver.regularized` event under
    /// `INVOLVE_TELEMETRY` (the step's start and length, whether it was solved, its Newton
    /// iterations, and the T its `v_t` came from).
    ///
    /// # Errors
    ///
    /// A solve's error other than its not converging (a scene's, a run out), as the rescue.
    pub(super) fn regularize(
        &mut self,
        h: f64,
        t1: f64,
        warm0: &[Warm],
    ) -> Result<(Solved, Option<Stall>), Error> {
        let iters0 = self.counters.newton_iters;
        let duration = self.soft_span();
        self.warm = warm0.to_vec();
        self.soft = Some(Soft { duration });
        self.floor_ok = true;
        self.stall = None;
        let r = self.solve(h, t1);
        self.soft = None;
        self.floor_ok = false;
        let stall = self.stall.take();
        let res = match r {
            Ok(r) => r,
            Err(Error::Tendon(_)) => None,
            Err(e) => return Err(e),
        };
        if res.is_some() {
            self.counters.regularized += 1;
        }
        if crate::telemetry::on() {
            use crate::telemetry::{Val, event};
            event(
                "solver.regularized",
                "event",
                &[
                    ("t", Val::Num(self.t)),
                    ("h", Val::Num(h)),
                    ("solved", Val::Int(usize::from(res.is_some()))),
                    ("newton", Val::Int(self.counters.newton_iters - iters0)),
                    ("span", Val::Num(duration)),
                ],
            );
        }
        Ok((res, stall))
    }

    /// Sets the soft mode for a run of `duration` s (rung AI.1): with
    /// [`Solver::regularize`], the one place the mode is set, and only the crate's unit tests
    /// compile it.
    #[cfg(test)]
    pub(crate) fn soft_for_test(&mut self, duration: f64) {
        self.soft = Some(Soft { duration });
    }

    /// The lever of coordinate `col` (m per unit of its rate; AI.0-derive section 5.2): 1 for
    /// a travel (a slide's, a cylindrical's, a free body's centre of mass's), the turn's
    /// lever for a turn ([`Solver::turn_lever`]), and a screw's travel `max(1, lever |turn|)`
    /// (its points move by `|turn| r` per metre of travel at a radius r).  1 for a column no
    /// body owns.
    pub(crate) fn coord_lever(&self, col: usize) -> f64 {
        let Some(b) = self
            .model
            .bodies
            .iter()
            .find(|b| b.frame.coords.contains(&col))
        else {
            return 1.0;
        };
        let k = col - b.frame.coords.start;
        let travel = match b.frame.joint {
            Joint::Slide | Joint::Screw(_) => true,
            Joint::Cylindrical => k == 1,
            Joint::Free => k < 3,
            _ => false,
        };
        if !travel {
            return self.turn_lever(b.i, col);
        }
        b.turn().map_or(1.0, |turn| {
            1.0f64.max(self.turn_lever(b.i, col) * turn.abs())
        })
    }

    /// A turn's lever (m): the largest distance from the turn's axis of the points of body
    /// `bi` the model knows.  Its mass's radius of gyration about the axis, `sqrt(I_axis /
    /// mass)` (at least its centre of mass's distance, `I_axis = I_c + m d^2`): on a hinge or
    /// a screw, whose axis runs through the body frame's origin, `I_axis = a . I_c a + m
    /// |com_perp|^2` from the body's inertia and centre of mass (a screw's coordinate's own
    /// mass, `m + I (2 pi / p)^2`, is its travel's, not its turn's), and each of its stop
    /// faces' points; on a turn of a joint of more than one coordinate, its coordinate's
    /// generalised mass `m_col` for `I_axis`.  Its cord nodes and contact patches are not
    /// read (a documented limit of the rung: where one reaches farther, its creep is that
    /// distance over this lever times `SOFT_CREEP`).  1 where none of these gives a length.
    #[expect(
        clippy::many_single_char_names,
        reason = "the geometry's symbols: a the axis, b the body, d a distance, p a point, w"
    )]
    fn turn_lever(&self, bi: usize, col: usize) -> f64 {
        let b = &self.model.bodies[bi];
        let radius = |i_axis: f64| {
            if b.mass > 0.0 && i_axis > 0.0 {
                (i_axis / b.mass).sqrt()
            } else {
                0.0
            }
        };
        let mut lever;
        if matches!(b.frame.joint, Joint::Hinge | Joint::Screw(_)) {
            let r0 = b.frame.r0;
            let w = b.frame.axis;
            // the axis in the body's frame, r0^T w
            let a = [0, 1, 2].map(|j| r0[0][j] * w[0] + r0[1][j] * w[1] + r0[2][j] * w[2]);
            let off = |p: [f64; 3]| {
                let d = p[0] * a[0] + p[1] * a[1] + p[2] * a[2];
                let x = [p[0] - d * a[0], p[1] - d * a[1], p[2] - d * a[2]];
                (x[0] * x[0] + x[1] * x[1] + x[2] * x[2]).sqrt()
            };
            let ic = b.inertia;
            let ia: f64 = (0..3)
                .map(|i| a[i] * (0..3).map(|j| ic[i][j] * a[j]).sum::<f64>())
                .sum();
            let d = off(b.com);
            lever = radius(ia + b.mass * d * d);
            for st in &self.model.stops {
                if st.a == bi {
                    lever = lever.max(off(st.pa));
                }
                if st.b == bi {
                    lever = lever.max(off(st.pb));
                }
            }
        } else {
            lever = radius(self.model.m.get(col).copied().unwrap_or(0.0));
        }
        if lever > 0.0 && lever.is_finite() {
            lever
        } else {
            1.0
        }
    }

    /// Contact k's two friction rows in the soft mode (rung AI.1): the disc on the tangent
    /// pair, `S = sqrt(v_0^2 + v_1^2 + v_t^2)`, `r_j = f_j + B v_j / S`, `B = mu lk`, `v_t` the
    /// point's ([`Soft::vt`] at lever 1: `J_t . v1` is the drawn point's velocity).  Columns:
    /// 1 on `f_j`; `B (d_ij / S - v_j v_i / S^3) J_t,i` on the free rates (the frame's turn
    /// with q left out, as the box's stick row leaves it); `mu v_j / S` on lk.  As the box: a
    /// contact not engaged, or with `B <= 0`, is `r = f` on both rows, and a null row (no
    /// free column above `NULL_ROW` of the normal's scale) is `r = f` and leaves the pair.
    /// The rows' code for the rescue's set is 0 (one branch).
    #[expect(
        clippy::many_single_char_names,
        reason = "the symbols of the law it implements (the module's doc: r, f, k, n, s, v)"
    )]
    pub(super) fn soft_contact_pair(
        (ev, ctx, sf): (&Eval, &Ctx, Soft),
        (k, kb, engaged, scale_g, lk): (usize, usize, bool, f64, f64),
        fk: &[f64],
        (r, jm): (&mut [f64], &mut [f64]),
        sig: Option<&mut Vec<u8>>,
    ) {
        let n = r.len();
        let nk = ev.ck.len();
        let c = &ev.ck[k];
        let free = &ctx.free;
        let bound = c.mu * lk;
        let null =
            c.jt.clone()
                .map(|jt| !free.iter().any(|&fi| jt[fi].abs() > NULL_ROW * scale_g));
        let vr = c.jt.clone().map(|jt| {
            (0..jt.len())
                .map(|i| jt[i] * ev.v1[i])
                .fold(0.0, |s, x| s + x)
        });
        let live = [0, 1].map(|j| engaged && bound > 0.0 && !null[j]);
        let vt = sf.vt(1.0);
        let s2 = (0..2)
            .filter(|&j| live[j])
            .fold(vt * vt, |s, j| s + vr[j] * vr[j]);
        let s = s2.sqrt();
        for j in 0..2 {
            let row = kb + nk + 2 * k + j;
            let f = fk[2 * k + j];
            r[row] = f;
            jm[row * n + row] = 1.0;
            if !live[j] {
                continue;
            }
            r[row] += bound * vr[j] / s;
            jm[row * n + kb + k] = c.mu * vr[j] / s;
            for i in (0..2).filter(|&i| live[i]) {
                let d = bound * (f64::from(u8::from(i == j)) / s - vr[j] * vr[i] / (s2 * s));
                for (a, &fi) in free.iter().enumerate() {
                    jm[row * n + a] += d * c.jt[i][fi];
                }
            }
        }
        if let Some(sig) = sig {
            sig.extend([0, 0]);
        }
    }
}
