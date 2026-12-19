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

pub use involve_geom::consts::SOFT_CREEP;
use involve_geom::pose::Joint;
use involve_geom::route::Warm;

use super::{Ctx, Eval, NULL_ROW, Solver, Stall, given_rate};
use crate::Error;

// The creep the regularized law gives up, δ = `SOFT_CREEP` (`involve_geom::consts`, since
// rung AI.4, where `involve limits` prints it as `soft_creep`; AI.0-derive section 5.1).  The
// transition velocity of a row is the one expression [`Soft::vt`] computes from it:
//
//     v_t = SOFT_CREEP / (lever T)
//
// T the run's duration, `lever` the row's (m per unit of its rate: 1 for a point's velocity,
// the turn's lever for a rate in rad/s, [`Solver::coord_lever`]).  What it bounds: a stuck row
// under a load ratio `s = F / B` settles where `B phi(v) = F`, the rate `v_t s / sqrt(1 -
// s^2)`, so over the run's T it creeps `v_t T s / sqrt(1 - s^2) = (SOFT_CREEP / lever) s /
// sqrt(1 - s^2)`, and its farthest point `SOFT_CREEP s / sqrt(1 - s^2)`: at most `SOFT_CREEP`
// for `s <= 1 / sqrt(2)`, and growing without bound as the load nears the bound
// (`soft_incline_creep` holds the rate).  AI.0's section 5.4 derived the flat bound `v_t T`
// for the saturated ramp `B clamp(v / v_t, -1, 1)`; the pass line's law is the smooth one
// (C-infinity, no kink for Newton), which trades that flat bound for this one.  What a run
// measured is said in summary.md (rung AI.4, `SoftLog`).

/// A step's solve: its evaluation and context where it converged (`Solver::solve`'s).
type Solved = Option<(Eval, Ctx)>;

/// A friction row by the scene's names (rung AI.4, 1.24.0's item 2): its kind, the word the
/// stop's message and telemetry's `solver.stall` use (`friction`, `contact friction`, `law
/// friction`, `coupling loss`), its element (`body "Arm"`, `contact "cup_wall"`, ...), the body
/// its rate moves (an event's `where`) and, for a contact's, a law's or a coupling's row, the
/// value naming it as that element's own events do (`contact`, `law`, `coupling`), by which
/// the viewer marks it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SoftRow {
    /// Its kind (`Solver::row_element`'s word).
    pub kind: &'static str,
    /// Its element by the scene's names, as the stop's message says it.
    pub element: String,
    /// The body its rate moves, by name.
    pub body: String,
    /// The event value naming its element (`contact`, `law` or `coupling`, and the name), None
    /// for a joint's friction, whose body is its element.
    pub named: Option<(&'static str, String)>,
}

impl SoftRow {
    /// `the <kind> row of <element>`, the stop's words for a row.
    #[must_use]
    pub fn said(&self) -> String {
        format!("the {} row of {}", self.kind, self.element)
    }
}

/// The rigid attempt's worst row where a step went to the regularized fallback (rung AM.13,
/// GitHub #41, triage 0047): its kind and element in the stop's words (`Stall`'s), which may
/// be any row of the step, not only a friction row (a pin's loop row on #22's dead point, a
/// coupling's loss row on 0047's worm, a law's row on 0043's lock).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SoftStalled {
    /// Its kind (`coupling loss`, `law`, `momentum`, ...).
    pub kind: &'static str,
    /// Its element by the scene's names (`coupling "worm"`, `body "Can" coordinate 3`).
    pub element: String,
}

impl SoftStalled {
    /// `the <kind> row of <element>`, the stop's words for a row.
    #[must_use]
    pub fn said(&self) -> String {
        format!("the {} row of {}", self.kind, self.element)
    }
}

/// The run's first regularized step (rung AI.4): when it ended, the row it softened (the
/// friction row that crept the most in it, else the one its smooth law held farthest below
/// its bound; None where no friction row carried a bound) and the rigid attempt's worst row
/// where that attempt named one (the stop's words; often not a friction row: a pin's loop
/// row on #22's dead point).  Since rung AM.13 the worst row is said in the run's count line
/// and its `friction_regularized` event (GitHub #41: booked and never printed until 1.26.0).
#[derive(Clone, Debug, PartialEq)]
pub struct SoftFirst {
    /// The step's end (s).
    pub t: f64,
    /// The row it softened.
    pub row: Option<SoftRow>,
    /// The rigid attempt's worst row.
    pub stalled: Option<SoftStalled>,
}

/// One softened row over a run (rung AM.13, GitHub #41, triage 0047): the regularized steps in
/// which its smooth law carried a bound (`B > 0`), and its travel at its farthest point,
/// `|rate| lever h` a step, split by where the law held it: at its bound within `newton_tol`
/// (`B - |f| <= newton_tol`, slip: it slides as Coulomb's would, a worm's loss row taken off
/// its flank at a band catch) or below it (creep: the smooth law's stuck row moving at `v_t s
/// / sqrt(1 - s^2)`).  `share` is the largest load share `s = |f| / B` of a step in which it
/// crept, the share the creep's bound is written in.
#[derive(Clone, Debug, PartialEq)]
pub struct SoftBook {
    /// The row.
    pub row: SoftRow,
    /// The regularized steps it carried a bound in.
    pub steps: usize,
    /// Its slip at its farthest point while at its bound (m).
    pub slip: f64,
    /// Its creep at its farthest point while below its bound (m).
    pub creep: f64,
    /// The largest `|f| / B` of a step it crept in; 0 where it never crept.
    pub share: f64,
}

/// One friction row of one solved regularized step (`Solver::soft_rows`): the row, its
/// travel at its farthest point in the step (m, `|rate| lever h`), its bound `B` and its
/// force's size `|f|` (the row's own unit; 0 and 0 where it carries no bound).
pub(crate) struct SoftSeen {
    /// The row.
    pub(crate) row: SoftRow,
    /// Its travel at its farthest point in the step (m).
    pub(crate) travel: f64,
    /// Its bound `B`, 0 where it carries none.
    pub(crate) bound: f64,
    /// Its force's size `|f|`.
    pub(crate) force: f64,
}

/// What the regularized fallback did over a run (rung AI.4, 1.24.0's item 2, "counted,
/// shown, never silent"), beside `Counters::regularized`, which counts its steps: the first
/// step, the T its transition velocities came from, and each softened row's book.
///
/// The creep of a row is its slip at its farthest point, `|rate| lever h`, summed over the
/// regularized steps on which its smooth law held it short of its Coulomb bound by more than
/// `newton_tol` (`B - |f| > newton_tol`): there the smooth law, not Coulomb's box, decided
/// the row, a stuck row creeping at `v_t s / sqrt(1 - s^2)`.  A row at its bound within the
/// tolerance slides as Coulomb's would, and its slip is not creep: since rung AM.13 (GitHub
/// #41) it is booked apart, as the row's `slip` ([`SoftBook`]), with the count of the
/// regularized steps each row carried a bound in, so summary.md can say what a row at its
/// bound did (0047's worm: its loss row at its bound at every band catch, 57 steps, its
/// slip nowhere in 1.26.0's summary).  A row whose rate no free coordinate carries (a
/// prescribed joint's) is not read.  Booked where the fallback's solve converged, as
/// `Counters::regularized` counts it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SoftLog {
    /// The first regularized step, None in a run that took none.
    pub first: Option<SoftFirst>,
    /// The T (s) the transition velocities were derived over (`Solver::soft_span`), 0 in a
    /// run that took none.
    pub span: f64,
    /// Each row softened (a bound carried in a regularized step), in the order first met.
    pub rows: Vec<SoftBook>,
}

impl SoftLog {
    /// The transition velocity at a row's farthest point (m/s), `SOFT_CREEP / T`; each row's
    /// own is this over its lever.  0 in a run that took no regularized step.
    #[must_use]
    pub fn vt(&self) -> f64 {
        if self.span > 0.0 {
            SOFT_CREEP / self.span
        } else {
            0.0
        }
    }

    /// The row that crept the most, its book; the first of equal ones, None where none crept.
    #[must_use]
    pub fn largest(&self) -> Option<&SoftBook> {
        first_max(self.rows.iter().filter(|b| b.creep > 0.0), |b| b.creep)
    }

    /// Books one regularized step's rows (`Solver::soft_rows`) ending at `t1`, `tol` the
    /// run's `newton_tol`: each row with a bound counted, its travel added to its slip (at
    /// its bound within `tol`) or its creep (below it, with its share); and the first step's
    /// row (the largest creep in it, else the largest shortfall `B - |f|`) with the rigid
    /// attempt's worst row (`stalled`).
    pub(crate) fn book(
        &mut self,
        (t1, tol): (f64, f64),
        rows: Vec<SoftSeen>,
        stalled: Option<SoftStalled>,
    ) {
        let short = |r: &SoftSeen| (r.bound - r.force).max(0.0);
        let crept = |r: &SoftSeen| r.bound > 0.0 && short(r) > tol;
        if self.first.is_none() {
            let most = first_max(rows.iter().filter(|r| crept(r) && r.travel > 0.0), |r| {
                r.travel
            });
            let row = most
                .or_else(|| first_max(rows.iter(), |r| if r.bound > 0.0 { short(r) } else { 0.0 }))
                .map(|r| r.row.clone());
            self.first = Some(SoftFirst {
                t: t1,
                row,
                stalled,
            });
        }
        for r in rows {
            if r.bound <= 0.0 {
                continue;
            }
            let at = self
                .rows
                .iter()
                .position(|b| b.row == r.row)
                .unwrap_or_else(|| {
                    self.rows.push(SoftBook {
                        row: r.row.clone(),
                        steps: 0,
                        slip: 0.0,
                        creep: 0.0,
                        share: 0.0,
                    });
                    self.rows.len() - 1
                });
            let b = &mut self.rows[at];
            b.steps += 1;
            if crept(&r) {
                b.creep += r.travel;
                b.share = b.share.max(r.force / r.bound);
            } else {
                b.slip += r.travel;
            }
        }
    }
}

/// The first of the items with the largest `key`, None for none.
fn first_max<'a, T>(items: impl Iterator<Item = &'a T>, key: impl Fn(&T) -> f64) -> Option<&'a T> {
    let mut best: Option<&'a T> = None;
    for x in items {
        if best.is_none_or(|b| key(x) > key(b)) {
            best = Some(x);
        }
    }
    best
}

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
    /// `stalled` is the rigid attempt's worst row in the stop's words, booked with the run's
    /// first regularized step ([`SoftLog`]).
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
        stalled: Option<SoftStalled>,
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
        if let Some((ev, ctx)) = &res {
            self.counters.regularized += 1;
            // what it did, for summary.md and the run's event (rung AI.4)
            let rows = self.soft_rows(ev, ctx);
            self.soft_log.span = duration;
            let tol = self.model.newton_tol;
            self.soft_log.book((t1, tol), rows, stalled);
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

    /// Each friction row of a solved regularized step (rung AI.4, [`SoftLog`]): the row by
    /// the scene's names, its travel in the step (m at its farthest point, `|rate| lever h`),
    /// its bound `B` and its force's size `|f|` (its own unit; `B` 0 where it carries none),
    /// which [`SoftLog::book`] splits into slip at the bound and creep below it (rung AM.13;
    /// until then this read the creep alone).  Every box-form row the soft mode regularizes:
    /// a joint's friction, a contact's tangent pair (its rate the pair's norm, lever 1: the
    /// Jacobian carries the point's), a law's friction (lever 1, its bound `mu kappa` times
    /// its two multipliers), a lossy coupling's (on a free a).  A row no free coordinate
    /// carries is left out: its rate is a drive's.
    fn soft_rows(&self, ev: &Eval, ctx: &Ctx) -> Vec<SoftSeen> {
        let md = &self.model;
        let (free, h) = (&ctx.free, ctx.h);
        let nq = ev.v1.len();
        let dot = |j: &[f64]| (0..nq).map(|c| j[c] * ev.v1[c]).fold(0.0, |s, x| s + x);
        let free_in = |j: &[f64]| free.iter().any(|&fi| j.get(fi).is_some_and(|x| *x != 0.0));
        let body_of = |q: usize| md.bodies[md.dofs[q]].name.clone();
        // the step's travel at the farthest point, the bound and the force's size
        let seen = |row: SoftRow, v: f64, lever: f64, bound: f64, f: f64| SoftSeen {
            row,
            travel: v.abs() * lever * h,
            bound: bound.max(0.0),
            force: f.abs(),
        };
        let mut out = Vec::new();
        for (i, fr) in md.fric.iter().enumerate() {
            let jf = &ev.jf[i * nq..(i + 1) * nq];
            if !free_in(jf) {
                continue;
            }
            let b = &md.bodies[fr.body];
            let col = fr.col(b);
            let row = SoftRow {
                kind: "friction",
                element: self.coord_name(col),
                body: b.name.clone(),
                named: None,
            };
            out.push(seen(
                row,
                dot(jf),
                self.coord_lever(col),
                ev.nf[i],
                ev.ff[i],
            ));
        }
        for (k, c) in ev.ck.iter().enumerate() {
            if c.open || !(free_in(&c.jt[0]) || free_in(&c.jt[1])) {
                continue;
            }
            let v = dot(&c.jt[0]).hypot(dot(&c.jt[1]));
            let f = ev.fk[2 * k].hypot(ev.fk[2 * k + 1]);
            let mc = &md.contacts[k];
            let row = SoftRow {
                kind: "contact friction",
                element: format!("contact {:?}", mc.name),
                body: md.bodies[mc.a].name.clone(),
                named: Some(("contact", mc.name.clone())),
            };
            out.push(seen(row, v, 1.0, c.mu * ev.lk[k], f));
        }
        for (k, l) in md.laws.iter().enumerate() {
            let Some(Some(sl)) = ev.slip.get(k) else {
                continue;
            };
            if l.mu <= 0.0 || !(free.contains(&l.a) || free.contains(&l.b)) {
                continue;
            }
            let v = sl.j[0] * ev.v1[l.a] + sl.j[1] * ev.v1[l.b];
            let bound = l.mu * sl.kappa * (ev.ll[2 * k] + ev.ll[2 * k + 1]);
            let row = SoftRow {
                kind: "law friction",
                element: format!("law {:?}", l.name),
                body: body_of(l.b),
                named: Some(("law", l.name.clone())),
            };
            out.push(seen(row, v, 1.0, bound, ev.lf[k]));
        }
        for (j, &k) in md.lossy.iter().enumerate() {
            let c = &md.couplings[k];
            if !free.contains(&c.a) {
                continue;
            }
            let bound = c.loss * (c.rho * ev.lc[k]).abs();
            let row = SoftRow {
                kind: "coupling loss",
                element: format!("coupling {:?}", c.name),
                body: body_of(c.a),
                named: Some(("coupling", c.name.clone())),
            };
            out.push(seen(
                row,
                ev.v1[c.a],
                self.coord_lever(c.a),
                bound,
                ev.fl[j],
            ));
        }
        out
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
    /// free column above `NULL_ROW` of the normal's scale) is `r = f` and leaves the pair,
    /// but (rung AM.9, GitHub #36) one a prescribed coordinate moves, which stays in it at
    /// the rate the drives give it.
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
        // (rung AM.9, GitHub #36) a null row a prescribed coordinate moves takes its given rate
        // (`given_rate`, the prescribed columns alone) and is live: the disc's law at a rate
        // that is data, its free columns zero, as the joint's soft row runs on a given row
        let given = [0, 1].map(|j| {
            null[j]
                .then(|| given_rate(&c.jt[j], &ctx.presi, &ev.v1, NULL_ROW * scale_g))
                .flatten()
        });
        let vr = [0, 1].map(|j| {
            given[j].unwrap_or_else(|| {
                let jt = &c.jt[j];
                (0..jt.len())
                    .map(|i| jt[i] * ev.v1[i])
                    .fold(0.0, |s, x| s + x)
            })
        });
        let live = [0, 1].map(|j| engaged && bound > 0.0 && (!null[j] || given[j].is_some()));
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
