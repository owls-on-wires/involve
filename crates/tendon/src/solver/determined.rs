//! The determined-row rule (rung AI.7, 1.24.0's item 8, bin (b); AI.0-derive's section 6.3):
//! one rule for every box-form friction row of the rigid step (a joint's friction, a lossy
//! coupling's loss row on a free a, each tangent row of a contact's friction) whose rate the
//! other active rows fix.
//!
//! Such a row's stick, `k v = 0`, repeats a rate those rows already hold: one more rate row
//! than the free rates it reads, the step's saddle singular, and the split of the holding
//! between the rows undetermined (least-norm took one on each step, and the step failed where
//! the load moved: GitHub #10's worm with a drag on its table, #15's lever held by its latch's
//! normal and its stuck friction, #20's head pressed on a face with a drag behind a coupling,
//! #22's rocker at its dead point under a stuck pad).  A pivoting solver leaves such a row out
//! of its basis; the rule here does the same, row by row in a fixed order, and gives the row
//! the force the mechanism fixes: the slip at its rate's sign, `f = -B sign(J v)`, as a given
//! coordinate's (rung AF.3), and `f = 0` where its rate is at rest within the step's
//! resolution (`|k v| < newton_tol`, k the row's own stick `m / h`: the band the stick row
//! itself accepts; since rung AM.7 also the rate its fixing rows resolve, "At rest" below).
//! The rows that remain carry the load; where they are still singular (a loop at its dead
//! point), the least-norm direction shares it, as before.
//!
//! It generalises two rules of before, which are now its two cases: AF.6's
//! `Solver::loop_determined` (a joint's friction whose rate a pin loop fixes, issue 0009) and
//! U.4's "held downstream" split (a lossy stage whose rate the stuck stage nearest the load
//! fixes through its coupling, `Solver::loss_rows`).
//!
//! **The fixers** (rows that fix a rate, over the free rates): every loop row; each coupling
//! row seated at a band's edge or at backlash 0; each engaged contact normal; each engaged law
//! row; and, for the contacts' tangent rows alone, each engaged stop.  A joint's or a loss
//! row's rate is not judged against a stop: AI.0's probe (`probe-det.diff`) counted a slide's
//! drag against an engaged stop and moved 45 of the 232 golden files (mk2's L5 cycles, a
//! millimetre), so a stop beside a drag keeps its least-norm split (a documented limit of the
//! rung); no golden or smoke scene has a contact, so #15's lever (its stop, its latch's normal
//! and its latch's stuck friction) is judged with its stop.
//!
//! **At rest** (rung AM.7, GitHub #34, triage 0039): a determined row is zero where its rate is
//! within the rate its fixing rows resolve, their gaps' float floor carried onto it through the
//! span ([`Span::resolution`], `Solver::determined_rest`), as well as within its stick's own
//! acceptance or its coordinates' floor.  The stick's own band, `newton_tol h / m`, shrinks with
//! the step; the rate the fixers leave at rest does not, so at a fine step the rule read their
//! roundoff's sign and the row took its bound one way or the other frame by frame.
//!
//! **The kept stuck rows**, in a fixed order: the loss rows downstream first (the stage
//! nearest the load holds first, U.4's textbook split), then the engaged contacts' tangent
//! rows, then the joints' friction rows, each in the model's order.  A row of that list is
//! determined where its Jacobian lies in the span of the fixers and of the rows kept before
//! it; otherwise it is kept where it sticks with its force inside its bound by more than `2
//! newton_tol` (U.4's strict slack: a row at its bound cannot hold alone, and the next row
//! takes the rest; the margin because a slipping row converges within `newton_tol` of its
//! bound).  Two faces of one pair of bodies (#21's cup, the ladder's `soft_cup`, the
//! statically indeterminate stick AI.0 put in bin (c)) are not candidates at all
//! ([`Solver::fixers`]' shared pair), so their stick stays the fallback's.
//!
//! Why the contacts before the joints (rung AI.7, attempt 3; GitHub #14's Coulomb side,
//! triage 0018's minimal): a pressed contact is where a mechanism is made to hold (a brake, a
//! latch, a clamp), a joint's drag a bearing's loss beside it.  The bicycle's wheel at rest
//! under its brake with a 1 N hill load on the bike carries four rows on its one rate (the
//! brake's tangent, 3.48 N; the bike's, the wheel's and the odometer's drags, 0.4 N, 0.002 N
//! m and 0.0005 N m).  With the brake's tangent never kept, the bike's drag was kept first,
//! could not hold the load alone, and the next iterate kept another: the rule's choice went
//! round, 23053 least-norm directions and 23 steps regularized at the scene's `newton_tol`
//! 1e-12.  Kept first, the brake holds and the drags are determined: 17 least-norm directions
//! and none regularized.  No golden or smoke scene has a contact, so the order moves none of
//! their files.  It is also what holds a drag behind a stuck contact at all: GitHub #33's
//! wringer, its crank starting at 1.2 s, the cloth's drag kept stuck beside the bottom roller's
//! stuck tangent and the crank's coupling (four rate rows on three rates), stalled on the
//! coupling's multiplier (residual 3.94, 2.19e15 times its floor) with the contacts' tangents
//! never kept (1.24.0's rule before its third attempt, and AM.1's probe of 1.26.0): the
//! contact's stuck tangent kept, the drag behind it is determined.
//!
//! **When a stuck contact tangent may hold a rate a closed law holds** (rung AM.3b, GitHub #33,
//! triage 0038): only on the law's follower.  The contacts' tangent rows that move an engaged
//! law's follower b (free) are judged before the other contacts' (a stable sort, the model's
//! order kept within each group).  Where a closed law, a stuck tangent on its follower and one
//! on its leader each hold one rate of a cycle (the wringer's top roller on its gear's law
//! above the bottom roller, both rollers stuck on the cloth, the bottom's set by its coupling),
//! one of the two tangents is redundant.  Kept first, the follower's tangent holds the rate and
//! carries the follower's share of the load, which the law carries on (the gear's force the
//! top roller's friction torque over its lever); the leader's is determined.  In the model's
//! order the leader's was kept, the follower's was determined, at rest and at force 0, the law
//! carried nothing, and a closed law at zero load was decided by its gap's roundoff: 408 law
//! events from 3.787 s and a stop at 4.607 s on 1.24.0 to 1.26.0.
//!
//! **A contact's tangent judged again** (rung AM.3b): a contact's tangent row that was neither kept
//! nor determined at its turn (at its bound, so not slack, or slipping) is judged once more after
//! every contact's first turn, against the contacts' span then (before the joints' rows, so a drag
//! behind a contact reads it).  Spanned, it is clamped at its bound at its force's sign where its
//! rate is at rest and the kept rows push its free rates the same way ([`Determined::clamped`]: a
//! row at its bound holds no rate, and its stick there would repeat the one the kept rows hold),
//! and determined where it moves or where the kept rows push back against it (their push opposing
//! its force: its bound is more than the load needs, so at rest it carries nothing at this iterate
//! and is kept, first in the order, at the next, a clamp there having held the top roller at its
//! bound with the bottom pushing the cloth back, 9.1 N, as the load fell under the top's bound).
//! Not spanned and on its stick, it holds the rate for the rows after it as a kept row does, so of
//! rows each at its bound on one rate the first holds and the others are clamped.  The wringer's
//! top roller at its bound under the cloth's load was judged first, so before the bottom's tangent
//! was kept; its stick then made a cycle with the bottom's, Newton took least-norm directions, the
//! top fell inside its bound, was kept, the bottom was determined at rest at force 0, and the top
//! was pushed back to its bound: the rows went round at the crank's stop (4.6086 s) and in the
//! tail, the cloth held against its tray with each roller at or near its bound.
//!
//! The second pass as written above runs only at an iterate with an engaged law row (rung AM.6,
//! the AM.6 checkpoint's full tier): it is the wringer's, a law's follower and leader each stuck
//! on one rate of a cycle.  Run at every iterate with a contact, it set a press's nose rows on the
//! block's one rate going round between kept, clamped and determined: the invariant tester's
//! scene 8901712992214112357 (two presses, no law) halved 76,181 of its 77,191 steps at h where
//! 1.26.0 halved none of its 1,010, and 17 of the full tier's 500 scenes, each with a press, spent
//! past the tester's halved share at every refinement (`a_press_with_no_law_keeps_its_box_rows`).
//!
//! **A row at its bound** (rung AM.8, GitHub #37, triage 0042): without an engaged law row the
//! second pass runs after the joints' rows, against the fixers and every row kept (the contacts',
//! the loss rows' and the joints'), and only the rows it spans change.  Such a row at rest is
//! clamped at its bound at its force's sign where the kept rows push its free rates its way (no
//! stick branch: a row at its bound holds no rate, and its stick would repeat theirs), and moving
//! it is determined (its slip at its rate's sign).  Where the kept rows push back against it (its
//! bound past what the load needs) it is promoted: the rule runs again with it kept, first among
//! the contacts, so it holds the rate and the kept rows it repeated are determined (at rest, 0);
//! at the change their push crosses zero, so the forces are continuous across it.  A row the
//! fixers and the kept rows do not span keeps its box, but where it is on its stick it holds the
//! rate for the rows judged again after it, so of pads each at its bound on one rate the first
//! holds and the others are clamped.  A two-pad gripper (#37's minimal) holds its part with one pad
//! at its bound and the other stuck with the rest: 1.26.0's rule judged the pad at its bound
//! before its peer was kept, left its box row on its stick, and its stick repeated the peer's on
//! the part's one rate, 838 `loop_singular` rows and 3768 least-norm directions where the forces
//! were right; judged again, none, the frictions the same to 2e-9 N (1.83e-9) and the normals to
//! 1.4e-7 N (1.37e-7, after the slip) (`determined_pair_at_bound`,
//! its frames at 100 a second: 551 rows and 4292 directions on 1.26.0).  The press
//! that AM.6's pass sent round reads as 1.26.0 did, its steps unhalved, and takes one least-norm
//! direction where 1.26.0 took 596: run before the joints, AM.3b's pass held the nose at its bound
//! on its stick, the block's drag behind it was determined at 0, and the stick could not hold the
//! load alone; run after them, the drag is kept and the nose clamped.
//!
//! **A law in a cycle** (rung AM.3b): an engaged law row whose rate the base fixers (loops,
//! seated couplings, engaged normals), the other engaged law rows and the rows that hold a rate
//! at the iterate (each kept, determined or clamped row and each box row on its stick branch)
//! also fix is in a cycle ([`Determined::law_cycle`]); the committed step's flags make
//! `Solver::law_gref` hold its gap at the next step.  A box row on its stick at its bound counts:
//! in the tail above no row is kept, and the rows' sticks alone hold the law's rate.
//!
//! A loss row's stick reads the train's mass on its a (AI.6's `train_masses`: a mesh without
//! backlash ties a to its b), not a's alone: #10's worm, 2.92e-8 kg m^2 beside its table's
//! 8.6e-5 through a ratio of 0.04, read its trial `f - k v` by its force alone, and Newton
//! chose the stick at a rate the train had left (the step at 0.2015 s backtracked to a stop).
//! Any positive k gives the same box at a solution.
//!
//! **The span test** is Involve's own arithmetic (ground rule 6): a modified Gram-Schmidt over
//! the free rates, each column weighted to a length (a loop set's columns by its own weights,
//! W.4's `1 / L` a hinge's, so AF.6's test is unchanged; any other turn by `1 /` its lever,
//! `Solver::coord_lever`), a row's share outside the span under tau of its norm: tau the loop
//! set's `sigma_s` where the row reads a loop set's coordinate (W.4's precision: a pose within
//! `eps_p` of a dependency cannot be told from it), else `NULL_ROW` (the dependencies of the
//! other fixers are structural: a column zero by geometry, its roundoff a million times under).

use super::{
    Ctx, Eval, FLOOR_ULPS, NULL_ROW, Solver, contact_reach, coord_groups, coord_reach, gam_coupling,
};
use crate::linalg::ulp;

/// Which of a step's box-form friction rows the other active rows determine at an iterate
/// (rung AI.7, [`Solver::determined`]): each the model's order (`Model::fric`, `Model::lossy`,
/// `Model::contacts` with its two tangents).  All false in the regularized step, whose rows
/// are each a function of their rate.
#[derive(Clone, Debug, Default)]
pub(super) struct Determined {
    /// Each joint friction row.
    pub(super) joint: Vec<bool>,
    /// Each loss row.
    pub(super) loss: Vec<bool>,
    /// Each contact's two tangent rows.
    pub(super) contact: Vec<[bool; 2]>,
    /// Each contact's two tangent rows clamped at their bound (rung AM.3b, [`Solver::determined`]'s
    /// second pass): a row at its bound at rest whose rate the kept rows fix, its force its bound
    /// at its force's sign.
    pub(super) clamped: Vec<[bool; 2]>,
    /// Each law's two rows in a cycle at the iterate (rung AM.3b): an engaged law row whose rate
    /// the other fixers and the step's stuck rows also fix (`Solver::law_gref` holds its gap at the
    /// next step).
    pub(super) law_cycle: Vec<bool>,
    /// Each determined joint row's rest band (rung AM.7, [`Span::resolution`]): the rate its
    /// fixing rows resolve, in its own units (empty where the span is not tracked: 0).
    pub(super) joint_rest: Vec<f64>,
    /// Each determined loss row's rest band (rung AM.7).
    pub(super) loss_rest: Vec<f64>,
    /// Each contact's two tangent rows' rest bands, determined or clamped (rung AM.7).
    pub(super) contact_rest: Vec<[f64; 2]>,
    /// The contacts' tangent rows (`2 k + t`) at their bound that the kept rows push back against
    /// at a step with no engaged law row (rung AM.8, [`Solver::determined`]): the rule is run again
    /// with each kept first among the contacts.
    promote: Vec<usize>,
}

impl Determined {
    /// Nothing determined, for the model `md` with `nk` contacts at the iterate, and no rest
    /// bands (rung AM.7: [`Determined::keep_bands`]).
    fn sized(md: &crate::model::Model, nk: usize) -> Determined {
        Determined {
            joint: vec![false; md.fric.len()],
            loss: vec![false; md.lossy.len()],
            contact: vec![[false; 2]; nk],
            clamped: vec![[false; 2]; nk],
            law_cycle: vec![false; 2 * md.laws.len()],
            ..Determined::default()
        }
    }

    /// The rest bands' lists sized (rung AM.7), only where the span keeps its rows'
    /// resolutions: a scene without a fixer allocates no more than before.
    fn keep_bands(&mut self, md: &crate::model::Model, nk: usize) {
        self.joint_rest = vec![0.0; md.fric.len()];
        self.loss_rest = vec![0.0; md.lossy.len()];
        self.contact_rest = vec![[0.0; 2]; nk];
    }

    /// A joint friction row `i` (false past the list's end: an iterate built without the rule).
    pub(super) fn joint(&self, i: usize) -> bool {
        self.joint.get(i).copied().unwrap_or(false)
    }

    /// Loss row `j`.
    pub(super) fn loss(&self, j: usize) -> bool {
        self.loss.get(j).copied().unwrap_or(false)
    }

    /// Contact `k`'s tangent row `t`.
    pub(super) fn contact(&self, k: usize, t: usize) -> bool {
        self.contact.get(k).is_some_and(|p| p[t])
    }

    /// Contact `k`'s tangent row `t` clamped at its bound (rung AM.3b).
    pub(super) fn clamped(&self, k: usize, t: usize) -> bool {
        self.clamped.get(k).is_some_and(|p| p[t])
    }

    /// A determined joint row `i`'s rest band (rung AM.7; 0 past the list's end).
    pub(super) fn joint_rest(&self, i: usize) -> f64 {
        self.joint_rest.get(i).copied().unwrap_or(0.0)
    }

    /// A determined loss row `j`'s rest band (rung AM.7).
    pub(super) fn loss_rest(&self, j: usize) -> f64 {
        self.loss_rest.get(j).copied().unwrap_or(0.0)
    }

    /// Contact `k`'s tangent row `t`'s rest band (rung AM.7).
    pub(super) fn contact_rest(&self, k: usize, t: usize) -> f64 {
        self.contact_rest.get(k).map_or(0.0, |p| p[t])
    }

    /// Records a determined or clamped row's rest band (rung AM.7), where the bands are kept.
    fn set_rest(&mut self, list: u8, i: usize, band: f64) {
        let slot = match list {
            0 => self.joint_rest.get_mut(i),
            1 => self.loss_rest.get_mut(i),
            _ => self.contact_rest.get_mut(i / 2).map(|p| &mut p[i % 2]),
        };
        if let Some(x) = slot {
            *x = band;
        }
    }
}

/// The rows that hold a rate at an iterate besides the fixers (rung AM.3b, a law row's cycle):
/// each its row on the free rates at their weights and its tolerance.
type Held = Vec<(Vec<f64>, f64)>;

/// The candidates in the rule's order with the promoted rows (rung AM.8, `promoted`: kept, their
/// trial inside their bound) first among the contacts, then a closed law's follower's contacts
/// (rung AM.3b, the module's doc): a stable sort, the model's order kept within each group; none
/// without a promoted row or an engaged law's free follower.
fn follower_first(cands: &mut [Candidate], followers: &[usize], promoted: &[usize]) {
    if followers.is_empty() && promoted.is_empty() {
        return;
    }
    for cd in cands.iter_mut() {
        if cd.list == 2 && promoted.contains(&cd.i) {
            cd.slack = true;
        }
    }
    cands.sort_by_key(|cd| match cd.list {
        1 => 0u8,
        2 if promoted.contains(&cd.i) => 1,
        2 if followers.iter().any(|&b| cd.j[b] != 0.0) => 2,
        2 => 3,
        _ => 4,
    });
}

/// The span of the rows that fix a rate, over the free rates at their weights: an
/// orthonormal basis by modified Gram-Schmidt.
///
/// Where it is tracked (rung AM.7, [`Span::tracked`]: a step whose model has a fixer, a loop, a
/// coupling, a contact or a law; none of the golden scenes has one, so their spans keep no more
/// than before), each basis vector is also kept as a combination of the rows added, and each
/// added row's rate resolution beside it, so a row the span holds is read back as `sum_j c_j
/// u_j` over the rows added and its rate resolved to `sum_j |c_j| delta_j`
/// ([`Span::resolution`]).  The `c_j` do not depend on the columns' weights.
#[derive(Clone)]
pub(super) struct Span {
    /// Each free rate's weight (its column's, in the order of `Ctx::free`).
    w: Vec<f64>,
    /// The basis.
    basis: Vec<Vec<f64>>,
    /// Whether the rows' resolutions are kept (rung AM.7).
    track: bool,
    /// Each basis vector as a combination of the rows added, in their order (rung AM.7; empty
    /// where not tracked).
    ///
    /// Kept sparse, each its nonzero `(row, coefficient)` pairs in the rows' order (1.27.0's
    /// close): rows on disjoint coordinates combine with none of the others, and the dense
    /// lists, `n^2 / 2` doubles for `n` rows, were 29.3 MB (0.77 %) of the stress test's
    /// contacts' peak heap at 2688 pins.
    comb: Vec<Vec<(usize, f64)>>,
    /// The dense combination a row added is built in, kept between rows (1.27.0's close: one
    /// allocation a row added, the sparse list's, as the dense list's was).
    scratch: Scratch,
    /// Each row added's rate resolution, in its own units (rung AM.7; empty where not tracked).
    res: Vec<f64>,
}

impl Span {
    /// An empty span over free rates weighted `w`.
    pub(super) fn new(w: Vec<f64>) -> Span {
        Span {
            w,
            basis: Vec::new(),
            track: false,
            comb: Vec::new(),
            scratch: Scratch(Vec::new()),
            res: Vec::new(),
        }
    }

    /// An empty span over free rates weighted `w` that keeps its rows' resolutions (rung AM.7).
    pub(super) fn tracked(w: Vec<f64>) -> Span {
        Span {
            track: true,
            ..Span::new(w)
        }
    }

    /// A row over the model's coordinates (`row(q)`), read on the free rates `free` at their
    /// weights.
    pub(super) fn scaled(&self, free: &[usize], row: impl Fn(usize) -> f64) -> Vec<f64> {
        free.iter()
            .zip(&self.w)
            .map(|(&c, &w)| row(c) * w)
            .collect()
    }

    /// `v` less its projection on the basis, and `v`'s norm before it; with `p`, each basis
    /// vector's share of it pushed there (rung AM.7).
    fn out(&self, mut v: Vec<f64>, mut p: Option<&mut Vec<f64>>) -> (Vec<f64>, f64) {
        let dot = |x: &[f64], y: &[f64]| x.iter().zip(y).fold(0.0, |s, (a, b)| s + a * b);
        let n0 = dot(&v, &v).sqrt();
        for b in &self.basis {
            let pk = dot(b, &v);
            for (x, y) in v.iter_mut().zip(b) {
                *x -= pk * y;
            }
            if let Some(p) = p.as_deref_mut() {
                p.push(pk);
            }
        }
        (v, n0)
    }

    /// Whether the row's share outside the span is under `tau` of its norm (a zero row is
    /// not: it moves no free rate, and its own rule, the null row's, takes it).
    pub(super) fn spans(&self, v: Vec<f64>, tau: f64) -> bool {
        let (v, n0) = self.out(v, None);
        let n = v.iter().fold(0.0, |s, x| s + x * x).sqrt();
        n0 > 0.0 && n < tau * n0
    }

    /// Adds the row where its share outside the span is over `tau` of its norm, and says
    /// whether it did.
    pub(super) fn add(&mut self, v: Vec<f64>, tau: f64) -> bool {
        self.add_res(v, tau, 0.0)
    }

    /// [`Span::add`] with the row's rate resolution `delta` (rung AM.7): kept where the span
    /// is tracked, with the new basis vector's combination of the rows added.
    pub(super) fn add_res(&mut self, v: Vec<f64>, tau: f64, delta: f64) -> bool {
        let mut shares = Vec::new();
        let (rest, n0) = self.out(v, self.track.then_some(&mut shares));
        let norm = rest.iter().fold(0.0, |s, x| s + x * x).sqrt();
        let new = n0 > 0.0 && norm > tau * n0;
        if new {
            self.basis.push(rest.iter().map(|x| x / norm).collect());
            if self.track {
                // b_new = (u_m - sum_k p_k b_k) / |.|, each b_k = sum_j comb[k][j] u_j
                let c = self.combination(&shares, norm);
                self.comb.push(c);
                self.res.push(delta);
            }
        }
        new
    }

    /// The combination of the rows added that a new basis vector is, `(u_m - sum_k p_k b_k) /
    /// norm` with `p_k` its `shares` of the basis before it (rung AM.7), as its nonzero
    /// `(row, coefficient)` pairs in the rows' order.
    ///
    /// A share of exactly zero is skipped (1.27.0's close): rows on disjoint coordinates (each
    /// pin of the stress test's contacts on its own slide) have no share in each other, and
    /// the whole combination's pass for each of them was 3.0 % of the contacts family's
    /// instructions at 672 pins (a quarter of the stress test's size).  With no share left
    /// the combination is the row itself, with one it is that basis vector's list scaled
    /// beside it, and only with two or more is it summed in the dense scratch row; each list
    /// is one allocation, as the dense list was.  The sums are the dense lists' but for a
    /// zero's sign and the zeros dropped, which `Span::resolution` reads through `abs`.
    fn combination(&mut self, shares: &[f64], norm: f64) -> Vec<(usize, f64)> {
        let added = self.res.len();
        let mut with = shares
            .iter()
            .zip(&self.comb)
            .filter(|(pk, _)| **pk != 0.0)
            .peekable();
        let Some((pk, ck)) = with.next() else {
            return vec![(added, 1.0 / norm)];
        };
        if with.peek().is_none() {
            let mut out = Vec::with_capacity(ck.len() + 1);
            out.extend(
                ck.iter()
                    .map(|&(j, y)| (j, 0.0 - pk * y))
                    .filter(|&(_, x)| x != 0.0)
                    .map(|(j, x)| (j, x / norm)),
            );
            out.push((added, 1.0 / norm));
            return out;
        }
        // reserved once at the span's dimension, which bounds the rows it keeps
        let mut dense = std::mem::take(&mut self.scratch.0);
        dense.clear();
        dense.reserve(self.w.len().max(added) + 1);
        dense.resize(added + 1, 0.0);
        if let Some(x) = dense.last_mut() {
            *x = 1.0;
        }
        for (pk, ck) in shares.iter().zip(&self.comb).filter(|(pk, _)| **pk != 0.0) {
            for &(j, y) in ck {
                if let Some(x) = dense.get_mut(j) {
                    *x -= pk * y;
                }
            }
        }
        let mut out = Vec::with_capacity(dense.iter().filter(|x| **x != 0.0).count());
        out.extend(
            dense
                .iter()
                .enumerate()
                .filter(|&(_, x)| *x != 0.0)
                .map(|(j, x)| (j, x / norm)),
        );
        self.scratch.0 = dense;
        out
    }

    /// The rate resolution of a row the span holds (rung AM.7), `v` the row on the free rates
    /// at their weights: `sum_j |c_j| delta_j`, `v = sum_j c_j u_j` over the rows added (the
    /// error of each row's rate, at most its `delta_j`, carried onto `v`'s).  0 where the span
    /// is not tracked.
    pub(super) fn resolution(&self, v: Vec<f64>) -> f64 {
        if !self.track || self.basis.is_empty() {
            return 0.0;
        }
        let mut p = Vec::new();
        let _ = self.out(v, Some(&mut p));
        let mut c = vec![0.0; self.res.len()];
        // a zero share skipped, as in `Span::add_res`: the same `|c_j|`
        for (pk, ck) in p.iter().zip(&self.comb).filter(|(pk, _)| **pk != 0.0) {
            for &(j, y) in ck {
                if let Some(x) = c.get_mut(j) {
                    *x += pk * y;
                }
            }
        }
        c.iter()
            .zip(&self.res)
            .fold(0.0, |s, (x, d)| s + x.abs() * d)
    }
}

/// [`Span`]'s scratch row (1.27.0's close): a clone of the span starts its own, empty, so a
/// copy of a span allocates no more than before it had one.
#[derive(Default)]
struct Scratch(Vec<f64>);

impl Clone for Scratch {
    fn clone(&self) -> Scratch {
        Scratch(Vec::new())
    }
}

/// The rows that fix a rate at an iterate ([`Solver::fixers`]).
struct Fixers {
    /// Their span over the free rates.
    span: Span,
    /// The span of the fixers before the laws' rows (rung AM.3b: a law row's cycle is read against
    /// it, the other laws' rows and the stuck rows).
    base: Span,
    /// Each engaged law row (rung AM.3b): its index in the laws' rows (`2 k + j`), its row on the
    /// free rates at their weights and its tolerance.
    laws: Vec<(usize, Vec<f64>, f64)>,
    /// Each engaged law's follower, b, where the step leaves it free (rung AM.3b): the contacts'
    /// tangent rows that move one are judged first.
    followers: Vec<usize>,
    /// Each coupling seated (at a band's edge or at backlash 0).
    seated: Vec<bool>,
    /// Each contact engaged.
    engaged: Vec<bool>,
    /// Each stop's own gam (empty without a contact: the stops fix the contacts' rows alone).
    stop_gam: Vec<f64>,
}

/// A box row the rule reads: which list it is in and its index there, its Jacobian over the
/// model's coordinates, and whether its trial is strictly inside its bound.
struct Candidate {
    /// 0 a joint friction row, 1 a loss row, 2 a contact's tangent row.
    list: u8,
    /// Its index in its list (a contact's tangent: `2 k + t`).
    i: usize,
    /// Its rate's Jacobian over the model's coordinates.
    j: Vec<f64>,
    /// Its trial strictly inside its bound (stuck with slack).
    slack: bool,
    /// Its trial inside its bound (rung AM.3b): its box on its stick branch, slack or not.
    stuck: bool,
    /// Its force at the iterate (rung AM.3b), along its Jacobian.
    f: f64,
}

impl Solver {
    /// Each free rate's weight in the span test (rung AI.7): a loop set's column's own
    /// (W.4's, `LoopSet::cols`), else `1 / Solver::coord_lever` (a turn's rate to its
    /// farthest point's speed; 1 a travel's).
    pub(super) fn span_weights(&self, free: &[usize]) -> Vec<f64> {
        free.iter()
            .map(|&c| {
                self.loop_watch
                    .sets
                    .iter()
                    .find_map(|s| s.cols.iter().find(|&&(i, _)| i == c).map(|&(_, w)| w))
                    .unwrap_or_else(|| 1.0 / self.coord_lever(c).max(f64::MIN_POSITIVE))
            })
            .collect()
    }

    /// A row's tolerance in the span test (rung AI.7): the largest `sigma_s` of a loop set
    /// whose coordinates its free columns read, at least `NULL_ROW`.
    pub(super) fn span_tau(&self, free: &[usize], row: impl Fn(usize) -> f64) -> f64 {
        free.iter()
            .filter(|&&c| row(c) != 0.0)
            .flat_map(|&c| {
                self.loop_watch
                    .sets
                    .iter()
                    .filter(move |s| s.cols.iter().any(|&(i, _)| i == c))
                    .map(|s| s.bound)
            })
            .fold(NULL_ROW, f64::max)
    }

    /// The loops' rows `jp` (over the model's `nq` coordinates) added to `span`, each at its
    /// tolerance.
    pub(super) fn span_loops(&self, span: &mut Span, jp: &[f64], free: &[usize]) {
        let nq = self.model.nq();
        for k in 0..jp.len() / nq.max(1) {
            let row = |c: usize| jp[k * nq + c];
            let _ = span.add(span.scaled(free, row), self.span_tau(free, row));
        }
    }

    /// Whether a friction row's relative rate (its Jacobian row `jf`, over the model's
    /// coordinates) is fixed by the closed loops' rows `jp` (at the iterate,
    /// [`crate::loops::rows`]) over the free coordinates `free` (rung AF.6, issue 0009,
    /// AF.0-derive's section 5): [`Solver::determined`]'s span test with the loops' rows
    /// alone as the fixers (rung AI.7, which made AF.6's rule its case).
    ///
    /// Why: a four-bar on a drive has no free motion, so its rocker's rate is the crank's
    /// times Freudenstein's slope.  A stick row on the rocker (`v_r = 0`) then repeats a rate
    /// the loop's two rows already fix: three rate rows on two free rates, the saddle singular
    /// at the lay (Newton's least-norm direction, a `loop_singular` at sigma 0.305 against the
    /// bound 0.0023) and unholdable at the rocker's reversal (0009 stopped at 0.5054 s, "the
    /// step does not converge").  Such a row's friction is the slip at the rate the loop sets,
    /// as a given coordinate's (rung AF.3).  A loop that leaves the joint a free motion (an
    /// undriven four-bar) is not this case: its row keeps its stick.  A row of the set's that
    /// the earlier ones span past `sigma_s` (a loop at its dead point) adds no direction, so
    /// there the stick returns, and `loop_singular` names the pose.  The step reads the
    /// whole rule; AF.6's test reads this case of it.
    #[cfg(test)]
    pub(super) fn loop_determined(&self, jf: &[f64], jp: &[f64], free: &[usize]) -> bool {
        let mut span = Span::new(self.span_weights(free));
        self.span_loops(&mut span, jp, free);
        let row = |c: usize| jf[c];
        let v = span.scaled(free, row);
        span.spans(v, self.span_tau(free, row))
    }

    /// The determined-row rule at an iterate (rung AI.7, the module's doc): which friction
    /// rows the other active rows determine, `ev` the iterate's evaluation (its contacts, laws
    /// and multipliers set by `Solver::system`), `jp` the loops' rows and `jw` the laws'
    /// Jacobians at it.  All false in the regularized step.
    pub(super) fn determined(
        &self,
        ev: &Eval,
        ctx: &Ctx,
        jp: &[f64],
        jw: &[(f64, f64)],
    ) -> Determined {
        // a row at its bound that the kept rows push back against is kept first and the rule run
        // again (rung AM.8, the module's doc, "A row at its bound"): the promoted set grows each
        // round, so at most one round a contact's tangent row
        let mut promoted: Vec<usize> = Vec::new();
        loop {
            let mut out = self.determined_with(ev, ctx, (jp, jw), &promoted);
            let new: Vec<usize> = std::mem::take(&mut out.promote)
                .into_iter()
                .filter(|i| !promoted.contains(i))
                .collect();
            if new.is_empty() {
                return out;
            }
            promoted.extend(new);
        }
    }

    /// [`Solver::determined`] with the contacts' tangent rows `promoted` (rung AM.8) kept first.
    fn determined_with(
        &self,
        ev: &Eval,
        ctx: &Ctx,
        (jp, jw): (&[f64], &[(f64, f64)]),
        promoted: &[usize],
    ) -> Determined {
        let md = &self.model;
        let free = &ctx.free;
        let mut out = Determined::sized(md, ev.ck.len());
        if self.soft.is_some() || free.is_empty() {
            return out;
        }
        let mut fx = self.fixers(ev, ctx, jp, jw);
        // the fixers' span moved out, not copied (a copy each iterate cost every scene with a
        // friction row an allocation: rung AM.3b's budgets)
        let mut span = std::mem::replace(&mut fx.span, Span::new(Vec::new()));
        // the rest bands (rung AM.7) only where the span keeps its rows' resolutions
        if span.track {
            out.keep_bands(md, ev.ck.len());
        }
        // the contacts' rows are judged against the engaged stops too; the joints' and the loss
        // rows' are not (the module's doc: a stop beside a drag keeps its least-norm split), so
        // the contacts read a copy with the stops in, made at the first contact's row, and a
        // contact's tangent kept enters both
        let mut cspan: Option<Span> = None;
        // the rows that hold a rate at the iterate besides the fixers (rung AM.3b, a law row's
        // cycle): each kept, determined or clamped row, and each box row on its stick branch
        let mut held: Held = Vec::new();
        // the contacts' tangent rows neither kept nor determined at their turn (rung AM.3b): judged
        // again against the kept rows after them
        let mut later: Vec<Candidate> = Vec::new();
        // the kept rows' generalised forces on the free rates at their weights (rung AM.3b, the
        // second pass's clamp: a row at its bound that the kept rows push back against is not
        // held there)
        let mut pushed = if ev.ck.is_empty() {
            Vec::new()
        } else {
            vec![0.0; free.len()]
        };
        // the held rows are read by a law row's cycle alone (no copy without an engaged law row)
        let track = !fx.laws.is_empty();
        let mut cands = self.candidates(ev, ctx, (&fx.seated, &fx.engaged));
        // a closed law's follower's contacts first among the contacts (rung AM.3b, the module's
        // doc): a stable sort, the model's order kept within each group
        follower_first(&mut cands, &fx.followers, promoted);
        for cd in cands {
            // the contacts' rows judged again before the joints' (rung AM.3b), so a drag behind a
            // contact reads the rows the second pass kept
            if cd.list == 0
                && track
                && !later.is_empty()
                && let Some(sp) = cspan.as_mut()
            {
                self.judge_again(
                    ev,
                    ctx,
                    (std::mem::take(&mut later), &mut pushed),
                    (sp, &mut span),
                    (&mut out, track.then_some(&mut held)),
                );
            }
            let row = |q: usize| cd.j[q];
            let tau = self.span_tau(free, row);
            let sp = if cd.list == 2 {
                cspan.get_or_insert_with(|| self.with_stops(span.clone(), &fx.stop_gam, ev, ctx))
            } else {
                &mut span
            };
            let v = sp.scaled(free, row);
            if sp.spans(v.clone(), tau) {
                match cd.list {
                    0 => out.joint[cd.i] = true,
                    1 => out.loss[cd.i] = true,
                    _ => out.contact[cd.i / 2][cd.i % 2] = true,
                }
                out.set_rest(cd.list, cd.i, sp.resolution(v.clone()));
                if track {
                    held.push((v, tau));
                }
            } else if cd.slack {
                // kept: its stick holds the rate for the rows after it
                for (p, x) in pushed.iter_mut().zip(&v) {
                    *p += x * cd.f;
                }
                if track {
                    held.push((v.clone(), tau));
                }
                // its rate's resolution at the floor (rung AM.7): its coordinates' doubles
                let d = FLOOR_ULPS * coord_reach(&cd.j, &ev.q1) / ctx.h;
                let _ = sp.add_res(v.clone(), tau, d);
                if cd.list == 2 {
                    let _ = span.add_res(v, tau, d);
                } else if cd.list == 0
                    && !track
                    && let Some(cs) = cspan.as_mut()
                {
                    // without a law the contacts' rows at their bound are judged again after the
                    // joints' rows, against every kept row (rung AM.8)
                    let _ = cs.add_res(v, tau, d);
                }
            } else {
                if cd.stuck && track {
                    held.push((v, tau));
                }
                // judged again where an engaged law row is (rung AM.6, the AM.6 checkpoint's full
                // tier: the module's doc, "A contact's tangent judged again"), and without one at
                // its bound or slipping, every contact tangent neither kept nor determined at its
                // turn (rung AM.8, GitHub #37: "A row at its bound"; a spanned slipping row is then
                // determined at its slip, the same force)
                if cd.list == 2 {
                    later.push(cd);
                }
            }
        }
        if let Some(sp) = cspan.as_mut() {
            self.judge_again(
                ev,
                ctx,
                (std::mem::take(&mut later), &mut pushed),
                (sp, &mut span),
                (&mut out, track.then_some(&mut held)),
            );
        }
        Self::law_cycles(&fx, &held, &mut out.law_cycle);
        out
    }

    /// The contacts' span: `s` (the fixers and the rows kept before the first contact's) with each
    /// engaged stop added (the module's doc: the contacts' rows are judged against the stops too),
    /// `stop_gam` each stop's own gam.
    fn with_stops(&self, mut s: Span, stop_gam: &[f64], ev: &Eval, ctx: &Ctx) -> Span {
        let (nq, free) = (self.model.nq(), &ctx.free);
        for (i, &gam) in stop_gam.iter().enumerate() {
            if ev.g[i] - ctx.gref[i] < gam * ev.lam[i] {
                let jr = &ev.jg[i * nq..(i + 1) * nq];
                let row = |q: usize| jr[q];
                let v = s.scaled(free, row);
                // its rate's resolution as a fixer's (rung AM.7)
                let d = FLOOR_ULPS * coord_reach(jr, &ev.q1) / ctx.h;
                let _ = s.add_res(v, self.span_tau(free, row), d);
            }
        }
        s
    }

    /// Each engaged law row in a cycle (rung AM.3b, the module's doc): its rate fixed by the base
    /// fixers, the other engaged law rows and the rows `held` that hold a rate at the iterate
    /// without it, into `cycle` (one a law row, `2 k + j`).
    fn law_cycles(fx: &Fixers, held: &Held, cycle: &mut [bool]) {
        for (i, (li, lv, lt)) in fx.laws.iter().enumerate() {
            let mut s = fx.base.clone();
            for (o, (_, ov, ot)) in fx.laws.iter().enumerate() {
                if o != i {
                    let _ = s.add(ov.clone(), *ot);
                }
            }
            for (hv, ht) in held {
                let _ = s.add(hv.clone(), *ht);
            }
            cycle[*li] = s.spans(lv.clone(), *lt);
        }
    }

    /// The determined rule's second pass (rung AM.3b, the module's doc): each contact's tangent row
    /// neither kept nor determined at its turn, in the rule's order, judged against the contacts'
    /// span `cspan` as it stands after every contact's first turn (with an engaged law row; without
    /// one, rung AM.8, after every row's first turn, and a spanned row at rest that the kept rows
    /// push back against is promoted, `Determined::promote`, not determined).  Spanned, it is
    /// clamped at its bound where its rate is at rest and determined where it moves; not spanned
    /// and on its stick (a row at its bound whose trial is inside it), it holds the rate for the
    /// rows after it, as a kept row does (its box keeps its branches: where the load passes its
    /// bound the next iterate's trial slips it), so of rows each at its bound on one rate (the
    /// wringer's two rollers and the cloth's drag holding the cloth at rest against its tray) the
    /// first holds and the others are clamped.
    fn judge_again(
        &self,
        ev: &Eval,
        ctx: &Ctx,
        (later, pushed): (Vec<Candidate>, &mut [f64]),
        (cspan, span): (&mut Span, &mut Span),
        (out, mut held): (&mut Determined, Option<&mut Held>),
    ) {
        let free = &ctx.free;
        for cd in later {
            let row = |q: usize| cd.j[q];
            let tau = self.span_tau(free, row);
            let v = cspan.scaled(free, row);
            if cspan.spans(v.clone(), tau) {
                let (kf, vr) = self.contact_stick(ev, ctx, &cd.j);
                // against the kept rows' push: the row before them in the order takes the load
                // they carry, so where they push back against it its bound is past what it needs
                let against = v.iter().zip(pushed.iter()).fold(0.0, |s, (x, p)| s + x * p) * cd.f;
                let band = cspan.resolution(v.clone());
                out.set_rest(2, cd.i, band);
                let rest = self.determined_rest((kf, vr, band), &cd.j, &ev.q1, ctx.h);
                if rest && against >= 0.0 {
                    out.clamped[cd.i / 2][cd.i % 2] = true;
                } else if rest && held.is_none() {
                    // no law (rung AM.8): its bound is past what the load needs, so it holds the
                    // rate in place of the kept rows that push back, kept first at a second round
                    // of the rule (continuous where their push crosses zero), not determined at
                    // force 0 for one iterate (Newton's line search did not cross that jump)
                    out.promote.push(cd.i);
                } else {
                    out.contact[cd.i / 2][cd.i % 2] = true;
                }
                if let (false, Some(held)) = (cd.stuck, held.as_deref_mut()) {
                    held.push((v, tau));
                }
            } else if cd.stuck {
                for (p, x) in pushed.iter_mut().zip(&v) {
                    *p += x * cd.f;
                }
                // held on its stick, its rate resolved at the floor (rung AM.7)
                let d = FLOOR_ULPS * coord_reach(&cd.j, &ev.q1) / ctx.h;
                let _ = cspan.add_res(v.clone(), tau, d);
                let _ = span.add_res(v, tau, d);
            }
        }
    }

    /// The rows that fix a rate at an iterate (rung AI.7, [`Solver::determined`]): their span,
    /// and which couplings are seated and which contacts engaged (each read as its row in
    /// `Solver::system` reads it), with the stops' own gams for the contacts' rows.
    fn fixers(&self, ev: &Eval, ctx: &Ctx, jp: &[f64], jw: &[(f64, f64)]) -> Fixers {
        let md = &self.model;
        let (h, free) = (ctx.h, &ctx.free);
        // each fixer's rate resolution kept (rung AM.7, the module's doc, "At rest") where the
        // model has a fixer at all: none of the golden scenes has one, so their spans keep
        // nothing more
        let w = self.span_weights(free);
        let mut span =
            if jp.is_empty() && md.couplings.is_empty() && ev.ck.is_empty() && md.laws.is_empty() {
                Span::new(w)
            } else {
                Span::tracked(w)
            };
        // a fixer's rate resolution (rung AM.7, `Solver::determined_rest`'s doc): its gap's
        // float floor, FLOOR_ULPS doubles of its reach (the floor's own acceptance), over the step
        let fix = |span: &mut Span, row: &dyn Fn(usize) -> f64, reach: f64| {
            let v = span.scaled(free, row);
            span.add_res(v, self.span_tau(free, row), FLOOR_ULPS * reach / h)
        };
        // a loop's rows at no resolution of their own (their precision is the loop set's
        // sigma_s, W.4's, not a rate): a row they fix keeps its own band and the floor
        self.span_loops(&mut span, jp, free);
        let mt = self.train_masses(free);
        let groups = coord_groups(md);
        let mut seated = vec![false; md.couplings.len()];
        for (k, c) in md.couplings.iter().enumerate() {
            let gam = gam_coupling((&mt, &groups), h, free, c);
            let lc = ev.lc.get(k).copied().unwrap_or(0.0);
            seated[k] = Self::coupling_seat(c, &ev.q1, lc, gam).1 != 0;
            if seated[k] {
                let reach = ulp(ev.q1[c.b]) + c.rho.abs() * ulp(ev.q1[c.a]);
                let _ = fix(
                    &mut span,
                    &|q: usize| {
                        f64::from(u8::from(q == c.b)) - c.rho * f64::from(u8::from(q == c.a))
                    },
                    reach,
                );
            }
        }
        let (stop_gam, cgam) = if ev.ck.is_empty() {
            (Vec::new(), Vec::new())
        } else {
            let (s, c, _) = self.geometric_gams(ev, h, free);
            (s, c)
        };
        let engaged: Vec<bool> = ev
            .ck
            .iter()
            .enumerate()
            .map(|(k, c)| !c.open && c.gap.g - self.contact_gref(k) < cgam[k] * ev.lk[k])
            .collect();
        for (k, c) in ev.ck.iter().enumerate() {
            if engaged[k] {
                let _ = fix(&mut span, &|q: usize| c.j[q], contact_reach(ev, c));
            }
        }
        // a contact that shares its two bodies with another contact is judged no further: its
        // tangent rows keep their stick (two faces of one pair are the handover's and the
        // coplanar pads' family, bin (b)'s and the borders' of AI.8 and AI.9, whose normals
        // join on one rate between Newton's iterates: #20's detent at its ramp's crest, the
        // ramp's and the back's, stopped there with the rule and ran without it)
        let pair = |k: usize| {
            let c = &md.contacts[k];
            (c.a.min(c.b), c.a.max(c.b))
        };
        let engaged: Vec<bool> = (0..ev.ck.len())
            .map(|k| engaged[k] && !(0..ev.ck.len()).any(|o| o != k && pair(o) == pair(k)))
            .collect();
        // (rung AM.3b) read by a law row's cycle alone: no copy without a law
        let base = if md.laws.is_empty() {
            Span::new(Vec::new())
        } else {
            span.clone()
        };
        let (mut laws, mut followers) = (Vec::new(), Vec::new());
        if !md.laws.is_empty() && ev.law.len() == md.laws.len() {
            let gams = self.law_gams(h, free);
            for (k, l) in md.laws.iter().enumerate() {
                for jr in 0..2 {
                    let lam = ev.ll[2 * k + jr];
                    let on = ev.law[k]
                        .row(jr, l.s, ev.q1[l.b])
                        .is_some_and(|(g, _)| g - self.law_gref(k, jr) < gams[k] * lam);
                    if on {
                        let (ja, jb) = jw[2 * k + jr];
                        let row = |q: usize| {
                            f64::from(u8::from(q == l.a)) * ja + f64::from(u8::from(q == l.b)) * jb
                        };
                        laws.push((2 * k + jr, span.scaled(free, row), self.span_tau(free, row)));
                        if free.contains(&l.b) && !followers.contains(&l.b) {
                            followers.push(l.b);
                        }
                        let reach = ja.abs() * ulp(ev.q1[l.a]) + jb.abs() * ulp(ev.q1[l.b]);
                        let _ = fix(&mut span, &row, reach);
                    }
                }
            }
        }
        Fixers {
            span,
            base,
            laws,
            followers,
            seated,
            engaged,
            stop_gam,
        }
    }

    /// The box rows in the rule's order (rung AI.7, [`Solver::determined`]): the loss rows on
    /// a free a of a seated coupling, downstream first; the engaged contacts' tangent rows that
    /// move a free coordinate; the joints' rows on a free coordinate.  `(seated, engaged)` as
    /// [`Solver::fixers`] read them.
    fn candidates(
        &self,
        ev: &Eval,
        ctx: &Ctx,
        (seated, engaged): (&[bool], &[bool]),
    ) -> Vec<Candidate> {
        let md = &self.model;
        let (nq, h, free) = (md.nq(), ctx.h, &ctx.free);
        // a row holds with slack where it sticks (its trial within its bound) and its force is
        // inside the bound by more than twice the step's resolution of a row, newton_tol (N):
        // a slipping row converges with its force within newton_tol of its bound, so a force
        // nearer than that to it could be either, and the margin of two keeps a gap between
        // the slip's converged forces and the kept stick's (the trial is not read for the
        // margin: at v = 0 it is the bound less `k v`, which at a halved step's k reaches past
        // newton_tol by roundoff)
        let tol = 2.0 * md.newton_tol;
        let mt = self.train_masses(free);
        let mut cands: Vec<Candidate> = Vec::new();
        for j in self.losses_downstream_first() {
            let k = md.lossy[j];
            let c = &md.couplings[k];
            if !seated[k] || ctx.presi.contains(&c.a) || !free.contains(&c.a) {
                continue;
            }
            let kf = mt[c.a].max(1e-12) / h;
            let tr = ev.fl[j] - kf * ev.v1[c.a];
            let bound = c.loss * (c.rho * ev.lc[k]).abs();
            let mut jr = vec![0.0; nq];
            jr[c.a] = 1.0;
            cands.push(Candidate {
                list: 1,
                i: j,
                j: jr,
                slack: tr.abs() <= bound && ev.fl[j].abs() < bound - tol,
                stuck: tr.abs() <= bound,
                f: ev.fl[j],
            });
        }
        for (k, c) in ev.ck.iter().enumerate() {
            let bound = c.mu * ev.lk[k];
            if !engaged[k] || bound <= 0.0 {
                continue;
            }
            let scale_g = free.iter().map(|&fi| c.j[fi].abs()).fold(1.0, f64::max);
            for (t, jt) in c.jt.iter().enumerate() {
                if !free.iter().any(|&fi| jt[fi].abs() > NULL_ROW * scale_g) {
                    continue;
                }
                let (kf, vr) = self.contact_stick(ev, ctx, jt);
                let tr = ev.fk[2 * k + t] - kf * vr;
                cands.push(Candidate {
                    list: 2,
                    i: 2 * k + t,
                    j: jt.clone(),
                    slack: tr.abs() <= bound && ev.fk[2 * k + t].abs() < bound - tol,
                    stuck: tr.abs() <= bound,
                    f: ev.fk[2 * k + t],
                });
            }
        }
        for (i, fr) in md.fric.iter().enumerate() {
            let jf = &ev.jf[i * nq..(i + 1) * nq];
            if !free.iter().any(|&fi| jf[fi] != 0.0) {
                continue;
            }
            let b = &md.bodies[fr.body];
            let gm = if fr.coord.is_some() {
                md.m[fr.col(b)]
            } else {
                b.gmass
            };
            let kf = gm.max(1e-12) / h;
            let vr = (0..nq).fold(0.0, |s, c| s + jf[c] * ev.v1[c]);
            let tr = ev.ff[i] - kf * vr;
            cands.push(Candidate {
                list: 0,
                i,
                j: jf.to_vec(),
                slack: tr.abs() <= ev.nf[i] && ev.ff[i].abs() < ev.nf[i] - tol,
                stuck: tr.abs() <= ev.nf[i],
                f: ev.ff[i],
            });
        }
        cands
    }

    /// Whether a determined row's rate `v` (rung AI.7) is at rest: within the rate its fixing
    /// rows resolve, `band` (rung AM.7, [`Span::resolution`]), within the stick row's own
    /// acceptance, `|k v| < newton_tol` (k its stick, `m / h`), or within float64's floor of
    /// the rate the step's rows can tell from rest, `FLOOR_ULPS` doubles of each coordinate
    /// the rate reads over the step, `FLOOR_ULPS sum_c |J_c| ulp(q1_c) / h` (`j` the row's
    /// Jacobian over the model's coordinates, `q1` the iterate's).
    ///
    /// Why the fixers' band (rung AM.7, GitHub #34, triage 0039): the rows that fix a rate
    /// hold it no finer than their gaps resolve.  A gap row reads its gap from the found
    /// points and the coordinates, each to one double (its reach, `contact_reach`, `coord_reach`),
    /// and the floor accepts it within `FLOOR_ULPS` doubles of that, so a fixer's rate at rest is
    /// resolved to `delta = FLOOR_ULPS reach / h`; a row they span, `J = sum_j c_j J_j`, reads a
    /// rate they leave of up to `sum_j |c_j| delta_j` ([`Span::resolution`]).  It grows as the
    /// step shrinks, where the stick's own band, `newton_tol h / m`, shrinks.  A sear's hook
    /// pressed on its face by a hammer at rest (the hook 0.004 m over the pivot, the normal's
    /// lever 0.016 m, the hammer 7.26e-5 kg m^2 about it, the contact's points near 0.054 m)
    /// rests at up to 5.6e-11 rad/s at a 2e-5 s step: its gap moving two or three doubles of
    /// ulp(0.054) = 6.9e-18 m a step, one way or the other.  The stick's band there, `newton_tol
    /// h / (m_t z)` with `m_t = I / z^2`, is 1.1e-11 rad/s, so the rule read that roundoff's
    /// sign, and the friction took its bound one way, zero or its bound the other way frame by
    /// frame, the normal following (4.41, 4.74 or 5.12 N where 4.74 N is the moment's).  The
    /// fixers' band there is `2 FLOOR_ULPS ulp(0.054) / (h x)` = 1.7e-10 rad/s, and the hook
    /// reads 4.74 N at every frame (`determined_rest_fine_step`).
    ///
    /// Why not Newton's acceptance on the fixers too (rung AM.7's first trial): a gap row
    /// under `newton_tol` lets its gap move `newton_tol gam` a step, and that much of a band
    /// reads a steady creep as rest.  `contact_drag_held`'s head, held on its face, creeps along
    /// it at 1e-13 m/s and growing at half its step, inside such a band (8.2e-13 m/s) and five
    /// times its floor's; read at rest, its friction stopped resisting the creep, and the energy
    /// walk found 1.8e-12 J the slide no longer booked against 4.5e-13 J, 3.4 times its bound.
    /// The float floor is noise with no direction; the creep has one, and the friction opposes it.
    ///
    /// Why the floor (rung AI.7, attempt 3; GitHub #14's Coulomb side, triage 0018's
    /// minimal): a coupling's row and a contact's read the positions, so a rate the rows hold
    /// at rest is resolved only to one double of `q` over `h`.  The bicycle's wheel braked to
    /// rest with its 0.8 kg bike coupled at the tread wobbled at 1e-12 m/s every step (ulp of
    /// its 1.6 m over 1e-4 s is 2.2e-12), while the stick's acceptance at the scene's
    /// `newton_tol` 1e-12 is 1e-12 / (0.8 / 1e-4) = 1.25e-16 m/s: the rule read the sign of
    /// the roundoff, the drags flipped between their bounds every frame, and 23 steps the
    /// flips did not settle went to the regularized fallback.  At the default `newton_tol`,
    /// 1e-8, the acceptance there is 1e-8 / (0.8 / 1e-4) = 1.25e-12 m/s, and the floor is the
    /// larger only where `FLOOR_ULPS ulp(q) / h` passes it: at h = 1e-4 s a coordinate of 0.25
    /// m or more (ulp(q) 5.6e-17 m from 0.25 m, 2.8e-17 m under it), so at the default the
    /// floor can decide rest for a body that far from the origin, and the rest band then grows
    /// with its distance.  No golden or smoke scene has a contact, a coupling or a loop, so it
    /// moves none of their files (regen-golden 0 of 232, rung AI.7).
    pub(super) fn determined_rest(
        &self,
        (k, v, band): (f64, f64, f64),
        j: &[f64],
        q1: &[f64],
        h: f64,
    ) -> bool {
        if (k * v).abs() < self.model.newton_tol || v.abs() <= band {
            return true;
        }
        let reach = j
            .iter()
            .zip(q1)
            .fold(0.0, |s, (a, &q)| s + a.abs() * crate::linalg::ulp(q));
        v.abs() <= FLOOR_ULPS * reach / h
    }

    /// A contact's tangent row's stick (rung Y.4, `Solver::contact_friction_rows`): its `k =
    /// m_eff / h` along `jt` over the free coordinates it reaches, each its generalised mass,
    /// and its rate `jt . v1`.
    pub(super) fn contact_stick(&self, ev: &Eval, ctx: &Ctx, jt: &[f64]) -> (f64, f64) {
        let m = &self.model.m;
        let inv: f64 = ctx
            .free
            .iter()
            .map(|&fi| jt[fi] * jt[fi] / m[fi].max(1e-12))
            .sum();
        let kf = if inv > 0.0 { 1.0 / (inv * ctx.h) } else { 0.0 };
        let vr = (0..jt.len()).fold(0.0, |s, i| s + jt[i] * ev.v1[i]);
        (kf, vr)
    }

    /// The loss rows' indices (in `Model::lossy`) in the rule's order (rung AI.7): the stage
    /// nearest the load first, a stage whose a is another lossy stage's b before that stage
    /// (U.4's held downstream: the load's torque reaches the stage nearest it first), else the
    /// model's order.
    fn losses_downstream_first(&self) -> Vec<usize> {
        let md = &self.model;
        let n = md.lossy.len();
        // each stage's depth: how many lossy stages feed it, through their b's
        let mut depth = vec![0usize; n];
        for _ in 0..n {
            let mut moved = false;
            for j in 0..n {
                let a = md.couplings[md.lossy[j]].a;
                let d = (0..n)
                    .filter(|&u| md.couplings[md.lossy[u]].b == a)
                    .map(|u| depth[u] + 1)
                    .max()
                    .unwrap_or(0);
                if d > depth[j] && d <= n {
                    depth[j] = d;
                    moved = true;
                }
            }
            if !moved {
                break;
            }
        }
        let mut order: Vec<usize> = (0..n).collect();
        order.sort_by_key(|&j| std::cmp::Reverse(depth[j]));
        order
    }
}
