//! A loaded point carried past its face's border (rung AI.9, 1.24.0's borders family: GitHub
//! #18, exhibit 0022; #29, exhibit 0033; #25's faces side, exhibit 0029).
//!
//! **The stop.**  A point patch (a face's `point`, of no radius) held on a face by a load and
//! carried past the face's border has no row a step can hold there: beyond the extent its gap
//! is the unsigned distance to the border (rule 2), whose normal turns with every iterate at a
//! zero-radius corner, and released, its free path, accelerated behind the face's plane by the
//! load it bore, curves back under the extent's projection within a fraction of a microsecond
//! (#18's pin: beyond for `0.0462 / a` = 7.8e-7 s, `a` = 5.9e4 m/s^2, then 1.5e-8 m behind the
//! plane inside the extent), where the face reads a penetration of less than `STOP_PAST`, so
//! the behind flag (rule 3) is never set: held, the point is pushed on past the border; open,
//! it goes through the face; Newton's active set flips at every iterate and every halving of
//! the step fails down to the floor (#18's minimal, 0.866026 s, to h = 3.9e-7 s).
//!
//! **The split** (the owner's ruling Q5 (a)), as `Solver::law_split` splits a step at a law's
//! crest, of a step that did not converge (a step that solved is taken as it solved, so every
//! run that passed its borders runs as it did): the crossing's share of the step found along
//! the step's path in face b's frame at the step's start (the start's relative velocity times
//! h), bisected on the face's own extent test ([`involve_geom::contact::gap`]'s `inside`), and
//! the step split there, each part one halving deeper, so the splits are bounded as the
//! halvings are, counted in `splits` and in `border_splits`.  The first part ends at the
//! border with the point still on the face.
//!
//! **The release at the crossing.**  A step whose start has the loaded point within
//! `SPLIT_LEAST` of the scene's step of its border (the split's resolution: `Solver::locate`'s
//! "at the end") lets the contact go there: its behind flag is set at the border, rule 3 read
//! at the crossing rather than `STOP_PAST` behind (a point loaded into the face and let go at
//! the border goes behind the plane: its load pressed it there), and kept while the point is
//! less than `STOP_PAST` in front of the plane, after which it is the flag rule 3 always kept.
//! Counted in `border_crossings`.  At the halving's floor a crossing still farther into the
//! step than that is let go over the whole step instead (the ruling's fallback, "released only
//! where the split cannot locate the crossing within the halvings"), counted in
//! `Counters::border_floor_releases` (named apart from `Solver::border_releases`, rung AI.8's
//! handover's list of the patch members it holds open for a step, at rung AI.12: AI.9's
//! verifier's minor note 7).
//!
//! **Why no test reaches the whole-step release** (AI.9's verifier's note 6, ruled to AI.12:
//! a test, or the reason none can).  A step at the floor reached by halvings alone is the
//! scene's step over `2^HALVINGS`, which is `SPLIT_LEAST` of it, so any crossing within it
//! lies within `SPLIT_LEAST` of the scene's step of its start and is taken at the crossing
//! (`Border::AtStart`), never released whole.  A split's first part ends at the crossing its
//! bisection found, so the same point read again from the same start does not leave the face
//! within it.  The release is reached only where another split (a law's crest, a cord coming
//! taut) has made a step at the floor longer than `SPLIT_LEAST` of the scene's step and the
//! point's path bends from its start's rates enough to cross within it: no exhibit, probe or
//! case of the batch reaches it (AI.9's record: 0 on its three exhibits), and a scene built to
//! would hold the coincidence, not the rule.  Its count is shown (`summary.md`'s border line)
//! wherever it fires.
//!
//! A patch with a radius (a cylinder, an edge) rounds the corner: its gap beyond the border is
//! its core's distance to the corner less its radius, whose gradient exists there, so it is
//! left to the step (`docs/model.md`, "The gap and its normal").

use super::{Eval, Solver, contact_force_tol};
use involve_geom::consts::{SPLIT_LEAST, STOP_PAST};
use involve_geom::contact::{Convex, gap};
use involve_geom::num::{add, norm, scale};

/// Bisections of a crossing's share of a step: float64's resolution of a share in `[0, 1]`
/// (2^-53 in 53 bisections; 64 leaves the bracket at the rounding of its ends).
const CROSS_BISECT: usize = 64;

/// What a step does about a loaded point at its face's border ([`Solver::border_cross`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Border {
    /// Contact k's crossing lies within `SPLIT_LEAST` of the scene's step of the step's start:
    /// let it go there.
    AtStart(usize),
    /// The step's share at which contact k's point reaches its border: split there.
    Split(usize, f64),
}

impl Solver {
    /// Whether contact k is a loaded point inside its face's extent at the step's start that
    /// the split and the release read: a `point` patch, closed (not open by its flag, its
    /// normal force above `contact_force_tol`), not let go already, and
    /// neither a coplanar patch's member nor held open by AI.8's handover
    /// (`Solver::border_releases`, AI.8's handover), whose own rules carry it past a border.
    fn loaded_point(&self, k: usize) -> bool {
        let md = &self.model;
        let Some(c0) = self.last.ck.get(k) else {
            return false;
        };
        matches!(md.contacts[k].pa, Convex::Point { .. })
            && !c0.open
            && !self.behind[k]
            && self
                .lk
                .get(k)
                .is_some_and(|&l| l > contact_force_tol(md.newton_tol))
            && !self.released.contains(&k)
            && !self.patches.iter().any(|p| p.members.contains(&k))
    }

    /// The first loaded point ([`Solver::loaded_point`]) a step of h that did not converge
    /// carries past its face's border, and what to do about it: the point's path in face b's
    /// frame at the step's start, along the start's relative velocity there (`J v` along the
    /// normal and the two tangents) for h, as `Solver::law_split` reads a crest along the step;
    /// its share at the border bisected on the face's extent test, the last share inside.
    /// None where no such point leaves its face within the step.
    pub(super) fn border_cross(&self, h: f64) -> Option<Border> {
        let md = &self.model;
        if self.last.ck.len() != md.contacts.len() {
            return None;
        }
        let least = SPLIT_LEAST * md.h;
        let mut first: Option<(usize, f64)> = None;
        for k in (0..md.contacts.len()).filter(|&k| self.loaded_point(k)) {
            let c = &md.contacts[k];
            let c0 = &self.last.ck[k];
            let pose0 = &self.last.joints.poses[c.b];
            let face = c.pb.at(pose0);
            let x0 = c0.gap.pa;
            let rate = |row: &[f64]| dot_rows(row, &self.v);
            let w = add(
                scale(rate(&c0.j), c0.gap.nu),
                add(
                    scale(rate(&c0.jt[0]), c0.t[0]),
                    scale(rate(&c0.jt[1]), c0.t[1]),
                ),
            );
            let d = scale(h, w);
            // a point the step's start finds past the border already (a split's first part
            // ending on the border's far side by its rounding, or a step that solved carrying it
            // a hair past) is at the crossing where it lies within the travel of `SPLIT_LEAST` of
            // the scene's step from the border, its gap the distance to it; farther, it is
            // rounding the corner as it stands, and left to the step
            if !c0.gap.inside {
                if c0.gap.g.abs() <= norm(w) * least {
                    first = Some((k, 0.0));
                }
                continue;
            }
            let inside = |s: f64| {
                gap(
                    &Convex::Point {
                        x: add(x0, scale(s, d)),
                    },
                    &face,
                )
                .is_some_and(|g| g.inside)
            };
            if inside(1.0) {
                continue;
            }
            let (mut lo, mut hi) = (0.0, 1.0);
            for _ in 0..CROSS_BISECT {
                let mid = f64::midpoint(lo, hi);
                if inside(mid) {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            if first.is_none_or(|(_, s)| lo < s) && first.is_none_or(|(_, s)| s > 0.0) {
                first = Some((k, lo));
            }
        }
        let (k, s) = first?;
        if s * h <= least {
            Some(Border::AtStart(k))
        } else {
            Some(Border::Split(k, s))
        }
    }

    /// A `solver.border` telemetry event (rung AI.9): the step's start, length and depth, the
    /// contact, and what was done: `let_go` at the step's start (the crossing located there),
    /// `split` at the share `at`, or `release` over the whole step at the halving's floor.
    pub(super) fn border_event(&self, h: f64, depth: usize, b: Border) {
        if crate::telemetry::on() {
            use crate::telemetry::{Val, event};
            let (k, how, at) = match b {
                Border::AtStart(k) => (k, "let_go", 0.0),
                Border::Split(k, s) if depth < involve_geom::consts::HALVINGS => (k, "split", s),
                Border::Split(k, s) => (k, "release", s),
            };
            event(
                "solver.border",
                "event",
                &[
                    ("t", Val::Num(self.t)),
                    ("h", Val::Num(h)),
                    ("depth", Val::Int(depth)),
                    ("contact", Val::Str(&self.model.contacts[k].name)),
                    ("how", Val::Str(how)),
                    ("at", Val::Num(at)),
                ],
            );
        }
    }

    /// Contact k let go at its border (rung AI.9): its behind flag set and marked as set at a
    /// border, so that it is kept while the point is less than `STOP_PAST` in front of the
    /// face's plane ([`Solver::keep_behind`]).
    pub(super) fn let_go(&mut self, k: usize) {
        self.behind[k] = true;
        self.rounded[k] = true;
    }

    /// Each contact's behind flag at the accepted pose (rung Y.3; Y.0 5.0, rule 3): set beyond
    /// the extent more than `STOP_PAST` behind the plane, kept while the core is more than that
    /// behind the plane or the patch overlaps the face by more than that, cleared only where
    /// both are within it; and (rung AI.9) a flag set at a border by [`Solver::let_go`] kept
    /// besides while the core is less than `STOP_PAST` in front of the plane, until it is that
    /// far behind, where it is rule 3's own.
    pub(super) fn keep_behind(&mut self, ev: &Eval) {
        for ((flag, rounded), c) in self.behind.iter_mut().zip(&mut self.rounded).zip(&ev.ck) {
            let (g, h_) = (c.gap.g, c.gap.h);
            *flag = (!c.gap.inside && h_ < -STOP_PAST)
                || (*flag && (h_ < -STOP_PAST || g < -STOP_PAST || (*rounded && h_ < STOP_PAST)));
            *rounded = *rounded && *flag && h_ >= -STOP_PAST;
        }
    }
}

/// A row over the coordinates times their rates.
fn dot_rows(row: &[f64], v: &[f64]) -> f64 {
    row.iter().zip(v).map(|(a, b)| a * b).sum()
}
