//! A seated row's held gap in a hold (rung AM.4, goal-v1.27.0's item 1, GitHub #38, triage
//! 0043): which loaded rows of the committed step stand past `GAP_HOLD` in a hold, and the
//! step's reach on each, so `Solver::stop_gref`, `Solver::contact_gref` and `Solver::law_gref`
//! bring such a row's gap back toward the band no faster than the stuck rows allow
//! ([`seated_gref`]) where until 1.26.0 its reference snapped to 0.
//!
//! **A hold** is a loaded row (a stop, a contact's normal, a law's row, its multiplier above
//! `newton_tol`) whose rate the other rows holding a rate at the committed step also fix: each
//! other loaded normal and law row, each friction row stuck (a joint's, a contact's tangent, a
//! law's: its force within its bound, at its bound too, as the determined rule's law cycle
//! counts a box row on its stick at its bound, the lock's pin law friction sitting at its bound
//! in the approach's slip direction all the hold; and its slip over the step, `|J v| h`, within
//! the larger of the step's resolution on it, `newton_tol` times its own gam, the band its stick
//! accepts, and `GAP_HOLD`: a correction of a seated gap is at least the band, so a row slipping
//! less than that over the step is turned back onto its stick by it and refuses it, as the
//! lock's moved copy at half its step showed, its plug still settling from its bow's damping at
//! 1.9e-8 rad/s, the pin's friction slipping at its bound at three times its stick's band),
//! each loop row and each seated coupling, the span test the
//! determined rule's (`Span`, its weights and tolerances).  A row's gap past `GAP_HOLD` there
//! is Newton's acceptance of those rows' rates (the least-norm hold's leak: GitHub #38's plug,
//! held by its bow against a pin's shoulder, the pin's law friction stuck, drifting at 2.4e-10
//! rad/s after 0.3 s), and a reference snapped to 0 asks them for a rate they refuse: the
//! residual is the gap over the row's gam whatever Newton does, growing as 1/h^2 with each
//! halving, and the step reached its halvings' floor.  Outside a hold, a snap is a move Newton
//! makes by moving the body, and the rule is as before: a probe that relaxed every loaded row
//! moved `escapement_strike` at half its step (a driven pallet on a free wheel, one row on its
//! one rate) from its end to a stop at 0.7326 s, the reference's few 1e-15 m changing where the
//! strike lands on a case that decides its catch at the face line's resolution (issue 0006's).
//!
//! A loss row on its stick (a self-locking worm's) is not read: its coupling's row, seated,
//! already fixes the mesh's rate relation, and no case has a worm in a hold beside a seated row.

use super::determined::Span;
use super::{GAP_HOLD, Solver, coord_groups, gam_coupling, gam_law, gam_row};

/// The share of `newton_tol` a hold's reference move may take on its row (rung AM.4): a move of
/// `SEAT_SHARE newton_tol gam` starts the row's residual at that share of the tolerance.  It is
/// past the tolerance on purpose: the step converges a row to within `newton_tol gam` of its
/// reference and accepts anything already there, so a move under it is never made.  At half
/// (attempt 1) each step moved the reference from the gap the last one left, the step accepted
/// it unmade, and the lock's gap drifted on at the hold's leak, past the band on 209 of the
/// case's 351 hold frames and to 9.5e-11 m (95 times `GAP_HOLD`) on the law with the hold run
/// to 6 s.  At 2 a gap within `2 newton_tol gam` of the band's edge has the edge for its
/// reference, so a converged step leaves it within `newton_tol gam` of the edge, the bound
/// `law_reach` names, the step taking back only the one step's drift past that; a gap farther
/// is moved at least `newton_tol gam` a step.  The lock held to 6 s stays within that bound at
/// its step and at half of it (the law's 1.169e-12 m against 1.170e-12), no step halved; the
/// cost is in Newton iterations where a hold sits on the edge (`contact_latch_trip`, #15's latch,
/// 1310 against 1034 before the rule, its events unchanged).  The 1.26.0 snap asked the stuck
/// rows for the whole gap at once, a residual of some six times the tolerance at the lock's step
/// growing as 1/h^2 with each halving; this one stays at `SEAT_SHARE` times it at every h,
/// gam falling with h^2 as the move does.
pub(super) const SEAT_SHARE: f64 = 2.0;

/// The step's reach on each loaded row in a hold past `GAP_HOLD` (m, or rad on a law between
/// turns; [`SEAT_SHARE`] of `newton_tol` times the row's own gam at the attempt's h), NaN on
/// every other row:
/// read by the references for one attempt of a step (`Solver::seat_prepare`).
#[derive(Clone, Debug, Default)]
pub(super) struct Seat {
    /// Each stop.
    pub(super) stops: Vec<f64>,
    /// Each contact.
    pub(super) contacts: Vec<f64>,
    /// Each law's two rows (`2 k + j`).
    pub(super) laws: Vec<f64>,
}

/// A row that holds a rate at the committed step: its kind's tag and index (0 a stop, 1 a
/// contact's normal, 2 a law's row `2 k + j`, 3 any other), and its Jacobian over the model's
/// coordinates.
type Holder = (u8, usize, Vec<f64>);

impl Solver {
    /// [`Seat`] for an attempt of the step at h (rung AM.4): each loaded stop, contact and law
    /// row past `GAP_HOLD` at the committed step whose rate the other holders span gets its
    /// reach, [`SEAT_SHARE`] of `newton_tol` times its own gam at h over the coordinates the
    /// committed step left free; every other row NaN.  Nothing is gathered where no loaded row is past the band.
    pub(super) fn seat_prepare(&mut self, h: f64) {
        let md = &self.model;
        let tol = md.newton_tol;
        let last = &self.last;
        let mut seat = std::mem::take(&mut self.seat);
        seat.stops.clear();
        seat.stops.resize(md.stops.len(), f64::NAN);
        seat.contacts.clear();
        seat.contacts.resize(md.contacts.len(), f64::NAN);
        seat.laws.clear();
        seat.laws.resize(2 * md.laws.len(), f64::NAN);
        let past = |g: f64| g.is_finite() && g.abs() > GAP_HOLD;
        let loaded = |l: Option<&f64>| l.is_some_and(|&x| x > tol);
        // the candidates: each loaded row past the band, by its tag and index
        let mut cands: Vec<(u8, usize)> = Vec::new();
        for (i, &g) in last.g.iter().enumerate() {
            if past(g) && loaded(last.lam.get(i)) {
                cands.push((0, i));
            }
        }
        for (k, c) in last.ck.iter().enumerate() {
            if !c.open
                && !self.rounded.get(k).copied().unwrap_or(false)
                && past(c.gap.g)
                && loaded(last.lk.get(k))
            {
                cands.push((1, k));
            }
        }
        for (k, l) in md.laws.iter().enumerate() {
            for j in 0..2 {
                let row = last.law.get(k).and_then(|x| x.row(j, l.s, self.q[l.b]));
                if row.is_some_and(|(g, _)| past(g)) && loaded(last.ll.get(2 * k + j)) {
                    cands.push((2, 2 * k + j));
                }
            }
        }
        if cands.is_empty() {
            self.seat = seat;
            return;
        }
        let holders = self.seat_holders();
        let free = &self.free;
        let weights = self.span_weights(free);
        let mt = self.train_masses(free);
        let groups = coord_groups(md);
        for (tag, i) in cands {
            let Some(own) = holders.iter().find(|(t, x, _)| *t == tag && *x == i) else {
                continue;
            };
            let mut span = Span::new(weights.clone());
            for (t, x, jr) in &holders {
                if (*t, *x) != (tag, i) {
                    let row = |q: usize| jr[q];
                    let v = span.scaled(free, row);
                    let _ = span.add(v, self.span_tau(free, row));
                }
            }
            let row = |q: usize| own.2[q];
            let v = span.scaled(free, row);
            if !span.spans(v, self.span_tau(free, row)) {
                continue;
            }
            let gam = match tag {
                2 => gam_law((&mt, &groups), h, free, &md.laws[i / 2]),
                _ => gam_row((&mt, &groups), h, free, row),
            };
            let reach = SEAT_SHARE * tol * gam;
            match tag {
                0 => seat.stops[i] = reach,
                1 => seat.contacts[i] = reach,
                _ => seat.laws[i] = reach,
            }
        }
        self.seat = seat;
    }

    /// The rows that hold a rate at the committed step (rung AM.4, [`Seat`]): each loaded stop,
    /// contact normal and law row; each friction row stuck, a joint's, a contact's tangent and
    /// a law's (its force within its bound, to `2 newton_tol`, and its slip over the step within
    /// the larger of the step's resolution on it and `GAP_HOLD`); each loop row; each seated
    /// coupling.
    fn seat_holders(&self) -> Vec<Holder> {
        let md = &self.model;
        let (tol, nq) = (md.newton_tol, md.nq());
        let last = &self.last;
        let (h, free) = (self.seat_h, &self.free);
        let mt = self.train_masses(free);
        let groups = coord_groups(md);
        // stuck: within its bound (or at it) and its slip over the step within the larger of the
        // stick row's own band (`k |J v| < newton_tol` with k = m / h, over the step: newton_tol
        // gam) and the held band a seated gap's correction is at least
        let stuck = |f: f64, bound: f64, jr: &[f64]| {
            let vr: f64 = jr.iter().zip(&last.v1).map(|(j, v)| j * v).sum();
            let gam = gam_row((&mt, &groups), h, free, |q| jr[q]);
            f.is_finite()
                && f.abs() <= bound + 2.0 * tol
                && vr.abs() * h <= (tol * gam).max(GAP_HOLD)
        };
        let mut out: Vec<Holder> = Vec::new();
        for (i, &l) in last.lam.iter().enumerate() {
            if l > tol && last.jg.len() >= (i + 1) * nq {
                out.push((0, i, last.jg[i * nq..(i + 1) * nq].to_vec()));
            }
        }
        for (k, c) in last.ck.iter().enumerate() {
            let lk = last.lk.get(k).copied().unwrap_or(0.0);
            if c.open || lk <= tol || c.j.len() != nq {
                continue;
            }
            out.push((1, k, c.j.clone()));
            for t in 0..2 {
                let f = last.fk.get(2 * k + t).copied().unwrap_or(f64::NAN);
                if c.mu > 0.0 && c.jt[t].len() == nq && stuck(f, c.mu * lk, &c.jt[t]) {
                    out.push((3, 0, c.jt[t].clone()));
                }
            }
        }
        for (k, l) in md.laws.iter().enumerate() {
            let Some(at) = last.law.get(k) else { continue };
            let mut lam = 0.0;
            for j in 0..2 {
                let lj = last.ll.get(2 * k + j).copied().unwrap_or(0.0);
                lam += lj;
                if let (true, Some(line)) = (lj > tol, at.rows[j]) {
                    let mut jr = vec![0.0; nq];
                    jr[l.b] += l.s;
                    jr[l.a] -= l.s * line.fp;
                    out.push((2, 2 * k + j, jr));
                }
            }
            let sl = last.slip.get(k).and_then(Option::as_ref);
            let f = last.lf.get(k).copied().unwrap_or(f64::NAN);
            if let Some(sl) = sl
                && lam > tol
            {
                let mut jr = vec![0.0; nq];
                jr[l.a] += sl.j[0];
                jr[l.b] += sl.j[1];
                if stuck(f, l.mu * sl.kappa * lam, &jr) {
                    out.push((3, 0, jr));
                }
            }
        }
        for (i, _) in md.fric.iter().enumerate() {
            let f = last.ff.get(i).copied().unwrap_or(f64::NAN);
            let bound = last.nf.get(i).copied().unwrap_or(0.0);
            if last.jf.len() >= (i + 1) * nq {
                let jr = &last.jf[i * nq..(i + 1) * nq];
                if stuck(f, bound, jr) {
                    out.push((3, 0, jr.to_vec()));
                }
            }
        }
        if !md.loops.is_empty() {
            let jp = crate::loops::rows(&md.loops, &md.tree, &last.joints, nq).1;
            for row in jp.chunks(nq.max(1)) {
                out.push((3, 0, row.to_vec()));
            }
        }
        if !md.couplings.is_empty() {
            for (k, c) in md.couplings.iter().enumerate() {
                let gam = gam_coupling((&mt, &groups), h, free, c);
                let lc = last.lc.get(k).copied().unwrap_or(0.0);
                if Self::coupling_seat(c, &last.q1, lc, gam).1 != 0 {
                    let mut jr = vec![0.0; nq];
                    jr[c.b] += 1.0;
                    jr[c.a] -= c.rho;
                    out.push((3, 0, jr));
                }
            }
        }
        out
    }
}
