//! Coplanar parallel-normal contacts solved as one patch (rung AI.8, 1.24.0's item 8, bin
//! (b)'s second part; GitHub #23, exhibit 0027, and #29, exhibit 0033).
//!
//! A body seated on four coplanar pads has four normal rows on the three directions a plane
//! holds (its push and its two tilts); a band on two coplanar faces has two rows on one.  The
//! split between such rows is not determined, the step's least-norm direction takes one, and
//! where a rate step (#23's table row) or a handover (#29's shelf to plate) sends one member's
//! share through zero its branch flips and Newton cycles: "the step does not converge".
//!
//! The patch is the legged-robotics answer (the centre of pressure of a foot flat on the
//! ground, held while it lies in the support polygon) written as rows.  Its members are the
//! contacts on one body pair (a fixed body is the world for this) whose normals are parallel
//! within [`patch_parallel`] over the patch's reach, face b's points on one plane within
//! `GAP_HOLD`, their gaps within [`PATCH_POINT`] of each other and on one plane of body a
//! ([`coplanar_pair`], [`one_patch`]), found at each step's start (as the held gap and the
//! behind flag are).  Over the members, an orthonormal basis of `R^n`:
//!
//! - mode 0, the mean: the patch's **one normal row**, `min(G0, gam0 L0)` (`G` the modes' gap
//!   combination, `L` their force combination), the stop's row as every contact's, engaged
//!   where the lowest member touches (an open patch never leaves a member past its face);
//! - modes 1 and 2 where the members' points spread in the plane by more than
//!   [`PATCH_POINT`]: the tilts, whose forces are the moments that put the load's centre where
//!   it is, held while the patch is engaged (a gap row each, at its own gam), zero force open;
//! - the rest, the null modes: their forces zero, so the members carry the least-norm split
//!   of the patch's resultant, a row and not a singular pivot.
//!
//! Its friction is **one pair at the load's centre** and, where the members' points spread, a
//! **twist about the normal** (attempt 2, the verifier's two defects of attempt 1: a split by
//! the loads put a low-mu member past its own bound, and a patch with no twist turned freely
//! under a couple its pads held on 1.23.1).  The members' own boxes (`|f_i_a| <= mu_i lk_i`)
//! allow the patch a set of wrenches, found exactly (`twist_range`).  While the patch sticks
//! (the stick's trial within that set) the pair's rows and the twist's hold the three rates
//! the plane leaves and the members' rows are the split (`split_forces`: each member's force
//! its own bound times one rigid field, drawn toward a split within every box where unequal
//! mu ask it); once it slides, each member's rows are its own contact's
//! (`Solver::contact_friction_rows`), its force against its own slip, as on 1.23.1.  The
//! regularized fallback's step gives each member its own smooth law.
//!
//! A contact past its face's border whose patch is over another contact's coplanar face is
//! held open for the step (`Solver::border_releases`, [`handed_over`]): its gap is never under
//! the other's less the height of its face over the other's plane.  Since rung AM.12 (GitHub
//! #29's full scene, triage 0033, and #25's faces, triage 0029) the faces may be on any two
//! bodies, the handover between faces of bodies that move apart (a shelf and a trap door hinged
//! under its plate): over the overlap the face that carries the part keeps its rows and the
//! other, on another pair, is held open (a door's own coordinate gives its row a column of its
//! own, but its hinge under the plate's point leaves that column all but nil at the border, so
//! its row and the shelf's are one row there); a step that carries the part past the carrying
//! face's border is solved again with that face let go and the other engaged, the handover
//! judged at the crossing (`Solver::crossings`); and a face let go there is kept open while
//! its corner stands in the part (`Solver::keep_handed`), as deep as its face lay over the
//! other's plane.  After a step (`Solver::solve_shaped`) a patch is kept
//! where its members still meet the conditions at the step's end and the load's centre lies
//! within [`PATCH_POINT`] of the members' hull; a member the step carried past its border is
//! held open and the step solved again (`Counters::patch_releases`), and a patch that did not
//! hold otherwise, or whose solve failed, has its step solved again with each contact its own
//! rows (`Counters::patch_splits`): a body tipping about an edge, landing on one.  No golden
//! or smoke scene has a contact (AI.0's scan), so none moves.

use super::{CONTACT_OPEN_SCALE, Eval, NULL_ROW, Solver, coord_groups, gam_row};
use crate::model::Model;
use involve_geom::consts::{GAP_HOLD, STOP_PAST};
use involve_geom::contact::Gap;
use involve_geom::num::{V3, cross, dot, norm, sub};

/// m: the geometric resolution below which two members' drawn points are one point and a
/// spread in the patch's plane is no tilt (rung AI.8): [`STOP_PAST`], the length the model
/// declares the resolution of a drawn mechanism (the validator's `PIN_GAP`, two points at six
/// significant digits), the creep the regularized fallback gives up (`SOFT_CREEP`) and the
/// margin the load's centre may lie outside the members' hull by.
pub const PATCH_POINT: f64 = STOP_PAST;

/// rad: the most two members' normals may differ by for one patch whose points reach `reach`
/// m from its first member's (rung AI.8): `GAP_HOLD / max(reach, PATCH_POINT)`.  Why: the
/// patch holds the members' plane through its modes, and two normals apart by an angle part
/// their planes by that angle times the distance across the patch; within `GAP_HOLD` (the gap
/// a closed contact holds, 1e-12 m) the parting is no gap the model measures.  Members at one
/// point (#29's band on two faces) are read over [`PATCH_POINT`], so 1e-6 rad there; #23's
/// pads, 0.038 m out, 2.6e-11 rad.  Normals parallel by design differ by a few doubles (one
/// face's normal for every pad, or two faces written with the same numbers); a member
/// rounding its face's border turns its normal by its overhang over the patch's radius (#29's
/// 14 micrometres a step on a 16 mm band, 9e-4 rad) and leaves the patch.
#[must_use]
pub fn patch_parallel(reach: f64) -> f64 {
    GAP_HOLD / reach.max(PATCH_POINT)
}

/// Whether a step's patches held at its solution (`Solver::patch_holds`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Held {
    /// Every patch held (or the step had none).
    Yes,
    /// These members' points the step carried past their faces' borders: the step is solved
    /// again with them open.
    Release(Vec<usize>),
    /// A patch did not hold otherwise: the step is solved again with no patch.
    No,
}

/// One patch at a step (rung AI.8): its members (contact indices, ascending; the first the
/// lead) and its modes.
#[derive(Clone, Debug)]
pub(super) struct Patch {
    /// The members, ascending; `members[0]` the lead, whose two friction rows are the
    /// pair's.
    pub(super) members: Vec<usize>,
    /// The modes, an orthonormal basis of `R^n` over the members: `modes[s][i]` member i's
    /// weight in mode s, written on member s's normal row.
    pub(super) modes: Vec<Vec<f64>>,
    /// The modes held while the patch is engaged: the mean and the tilts (1 to 3).
    pub(super) held: usize,
    /// Each member's share of the step start's bound (`mu_i lk_i` over their sum, sum 1;
    /// the even split where the patch carried nothing), where the pair's rate and the
    /// twist's are read.
    pub(super) w: Vec<f64>,
    /// The member whose first friction row is the patch's twist about its normal (the
    /// farthest from the lead at the step's start), where the members' points spread in the
    /// plane by more than [`PATCH_POINT`]; None for members at one point (#29's band).
    pub(super) twist: Option<usize>,
}

/// Whether body b moves (a coordinate of its own or a chain's): a body that does not is the
/// world for a patch, so a band on two fixed bodies' coplanar faces (#29's minimal) is one
/// pair.
fn moves(md: &Model, b: usize) -> bool {
    md.tree.in_chain(b) || md.bodies[b].dof().is_some()
}

/// The pair key a patch groups by: each side's body, or None for a body that does not move.
fn pair_key(md: &Model, k: usize) -> (Option<usize>, Option<usize>) {
    let c = &md.contacts[k];
    (moves(md, c.a).then_some(c.a), moves(md, c.b).then_some(c.b))
}

/// The members' modes over their drawn points `p` (world), the plane's in-plane basis `e`:
/// the mean, the tilts whose spread exceeds [`PATCH_POINT`], then the null modes; and how
/// many are held.
fn modes(p: &[V3], e: [V3; 2]) -> (Vec<Vec<f64>>, usize) {
    let n = p.len();
    #[expect(
        clippy::cast_precision_loss,
        reason = "a patch's member count, a handful"
    )]
    let nf = n as f64;
    let mut basis: Vec<Vec<f64>> = vec![vec![1.0 / nf.sqrt(); n]];
    let reject = |v: &mut Vec<f64>, basis: &[Vec<f64>]| {
        for b in basis {
            let d: f64 = v.iter().zip(b).map(|(x, y)| x * y).sum();
            for (x, y) in v.iter_mut().zip(b) {
                *x -= d * y;
            }
        }
        v.iter().map(|x| x * x).sum::<f64>().sqrt()
    };
    // the tilts: each in-plane coordinate of the points, less the modes before it; its norm a
    // length (m), a tilt where over PATCH_POINT
    for ej in e {
        let mut v: Vec<f64> = p.iter().map(|&pi| dot(sub(pi, p[0]), ej)).collect();
        let len = reject(&mut v, &basis);
        if len > PATCH_POINT {
            basis.push(v.into_iter().map(|x| x / len).collect());
        }
    }
    let held = basis.len();
    // the null modes: the unit vector with the largest part outside the basis, each in turn
    while basis.len() < n {
        let best = (0..n)
            .map(|i| {
                let mut v = vec![0.0; n];
                v[i] = 1.0;
                let len = reject(&mut v, &basis);
                (len, v)
            })
            .fold(None, |acc: Option<(f64, Vec<f64>)>, x| match acc {
                Some(a) if a.0 >= x.0 => Some(a),
                _ => Some(x),
            });
        let Some((len, v)) = best else { break };
        basis.push(v.into_iter().map(|x| x / len).collect());
    }
    (basis, held)
}

/// An in-plane basis for a plane of normal `n` (unit): the world axis least along n made
/// normal to it, then `n` across it.  The tilts' modes span the same space whatever the
/// basis, so the design check and the step read one patch alike.
fn plane_basis(n: V3) -> [V3; 2] {
    let axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let pick = axes
        .into_iter()
        .fold((f64::INFINITY, axes[0]), |acc, x| {
            let d = dot(x, n).abs();
            if d < acc.0 { (d, x) } else { acc }
        })
        .1;
    let e1 = sub(pick, involve_geom::num::scale(dot(pick, n), n));
    let e1 = involve_geom::num::scale(1.0 / norm(e1), e1);
    [e1, cross(n, e1)]
}

/// Whether two contacts' gaps `a` and `b`, found at one pose, meet a patch's conditions
/// against each other over the patch's reach `reach` (rung AI.8): both found (no NaN), their
/// normals parallel within [`patch_parallel`], face b's points on one plane within
/// `GAP_HOLD`, and the gaps within [`PATCH_POINT`] of each other: a patch tilted on its face
/// by less than the drawn mechanism's resolution (a tote landing on its four pads, a pad
/// lifting by a few nanometres as its tray's table steps its rate) is one patch, which its
/// engaged rows lay flat.
#[must_use]
pub fn coplanar_pair(a: &Gap, b: &Gap, reach: f64) -> bool {
    a.g.is_finite()
        && b.g.is_finite()
        && norm(cross(a.nu, b.nu)) <= patch_parallel(reach)
        && dot(a.nu, b.nu) > 0.0
        && dot(a.nu, sub(b.pb, a.pb)).abs() <= GAP_HOLD
        && (a.g - b.g).abs() <= PATCH_POINT
}

/// Whether gaps `g` lie on one plane over the modes `modes` past the first `held` (rung
/// AI.8): each null mode's combination of them within `2 GAP_HOLD`.  The gaps of points on
/// one plane of body a over a face of b are an affine function of the points' place in the
/// plane, which the null modes do not see, so this holds the members' points on one plane of
/// a (four pads on a tote's base); two members at one point (#29's band on two faces) have one
/// null mode, their gaps' difference, held equal.
fn flat_gaps(g: &[f64], modes: &[Vec<f64>], held: usize) -> bool {
    modes[held..]
        .iter()
        .all(|z| g.iter().zip(z).map(|(x, w)| w * x).sum::<f64>().abs() <= 2.0 * GAP_HOLD)
}

/// Whether contacts `ks` of `md`, each found at one pose with its gap in `gaps` (the model's
/// order), are one patch to the step (rung AI.8): two or more, on one body pair (a fixed body
/// the world), each meeting [`coplanar_pair`] with the first over the patch's reach, and their
/// gaps on one plane.  What the design check reads to leave a set of contacts the step solves
/// as one patch unwarned (`involve_design`'s coplanar rule).
#[must_use]
pub fn one_patch(md: &Model, ks: &[usize], gaps: &[Gap]) -> bool {
    let Some(&k) = ks.first() else { return false };
    if ks.len() < 2 || ks.iter().any(|&l| pair_key(md, l) != pair_key(md, k)) {
        return false;
    }
    let reach = ks
        .iter()
        .map(|&l| norm(sub(gaps[l].p, gaps[k].p)))
        .fold(0.0, f64::max);
    if !ks.iter().all(|&l| coplanar_pair(&gaps[k], &gaps[l], reach)) {
        return false;
    }
    let p: Vec<V3> = ks.iter().map(|&l| gaps[l].p).collect();
    let (m, held) = modes(&p, plane_basis(gaps[k].nu));
    let g: Vec<f64> = ks.iter().map(|&l| gaps[l].g).collect();
    flat_gaps(&g, &m, held)
}

/// Whether contact `k`'s patch is handed over to contact `l`'s face at `poses` (rung AI.8):
/// the same guide of the same body (a's patch), their two faces in one plane (normals parallel
/// within [`patch_parallel`] at [`PATCH_POINT`], the planes within [`PATCH_POINT`]).  Where
/// k's patch is past its face's border and inside l's, the step holds k open
/// (`Solver::border_releases`); where both are inside, the two are one patch on one body pair
/// (a fixed body the world), and on two pairs the face that does not carry the part is held
/// open.  Until rung AM.12 the two faces had to be on one body pair.  The design check's
/// handover rule judges the same planes with its own tolerances, held equal to these, and
/// since AM.12 warns only where the two faces are parted in their plane by more than
/// `STOP_PAST`, the gap this handover does not bridge.
#[must_use]
pub fn handed_over(md: &Model, k: usize, l: usize, poses: &[involve_geom::pose::Pose]) -> bool {
    let (ck, cl) = (&md.contacts[k], &md.contacts[l]);
    // the index tests before the faces' planes (1.27.0's close): since rung AM.12
    // `Solver::border_releases` asks this of every engaged pair of contacts at every step, and
    // two faces placed at their poses for each pair on different parts were 2.1 % of the
    // contacts family's instructions at 672 pins on one face, each its own body (a quarter of
    // the stress test's size); the same answer
    if k == l || ck.a != cl.a || ck.pa != cl.pa {
        return false;
    }
    let plane = |c: &crate::model::Contact| match c.pb.at(&poses[c.b]) {
        involve_geom::contact::Surface::Rect { o, n, .. }
        | involve_geom::contact::Surface::Annulus { o, n, .. } => Some((o, n)),
        involve_geom::contact::Surface::Bore { .. } => None,
    };
    let (Some((ok, nk)), Some((ol, nl))) = (plane(ck), plane(cl)) else {
        return false;
    };
    norm(cross(nk, nl)) <= patch_parallel(PATCH_POINT)
        && dot(nk, nl) > 0.0
        && dot(nl, sub(ok, ol)).abs() <= PATCH_POINT
}

impl Solver {
    /// Whether contacts k and l at the evaluation `ck` meet a patch's conditions against each
    /// other over the reach `reach`: both found (no NaN), neither open by its behind flag,
    /// normals parallel within [`patch_parallel`], face b's points on one plane within
    /// `GAP_HOLD`, and the gaps within [`PATCH_POINT`] of each other: a patch tilted on its
    /// face by less than the drawn mechanism's resolution (a tote landing on its four pads, a
    /// pad lifting by a few nanometres as its tray's table steps its rate) is one patch, which
    /// its engaged rows lay flat (`Solver::patch_engaged`).
    fn patch_pair(ck: &[super::ContactEval], k: usize, l: usize, reach: f64) -> bool {
        !ck[k].open && !ck[l].open && coplanar_pair(&ck[k].gap, &ck[l].gap, reach)
    }

    /// Whether the members' gaps lie on one plane (rung AI.8): each null mode's combination of
    /// them within `2 GAP_HOLD`.  The gaps of points on one plane of body a over a face of b
    /// are an affine function of the points' place in the plane, which the null modes do not
    /// see, so this holds the members' points on one plane of a (four pads on a tote's base);
    /// two members at one point (#29's band on two faces) have one null mode, their gaps'
    /// difference, held equal.
    fn flat(ck: &[super::ContactEval], p: &Patch) -> bool {
        let g: Vec<f64> = p.members.iter().map(|&m| ck[m].gap.g).collect();
        flat_gaps(&g, &p.modes, p.held)
    }

    /// The contacts held open for the step at its start (rung AI.8; GitHub #29, exhibit 0033):
    /// a contact past its face's border (its core outside the face's extent: its gap the
    /// distance to the border less the patch's radius) whose patch, the same guide of the same
    /// body, is inside the extent of another contact's face lying in the same
    /// plane (normals parallel within [`patch_parallel`] at [`PATCH_POINT`], the planes within
    /// [`PATCH_POINT`]: equal to the design check's `COPLANAR_ANGLE` and `COPLANAR_OFFSET`,
    /// derived apart and held equal by its test
    /// `the_coplanar_tolerances_are_the_steps_handover_tolerances`).  Its gap is never under the other's less the planes' offset (a patch's
    /// distance to a point of a plane is at least its height over the plane), so the other
    /// face holds the patch and the border's corner adds no row: holding it open drops no
    /// constraint, and where its face lies above the other's by more than `GAP_HOLD` at the
    /// step's end, the step is solved again without it (`Solver::holds`).  #29's can, handed
    /// from a shelf to a coplanar plate, meets the plate's back border by grazing with a row
    /// all but parallel to the shelf's; open, the shelf carries it until the band is over the
    /// plate, where the two are one patch.
    ///
    /// Since rung AM.12 the other face may be on another body pair (#29's plate on its hinged
    /// trap), and three more are held open: over the overlap, a contact inside its face whose
    /// patch another contact on another pair carries with more normal force at the step's
    /// start (the face that carries keeps the rows, the other's row repeating them, and with a
    /// spring-held door the rigid face carries all: the door yields to any share); the
    /// contacts `crossed`, carried past their borders by the step's first solve
    /// (`Solver::crossings`), which do not carry the other face's patch open; and a contact let
    /// go at a crossing whose corner still stands in the part (`Solver::keep_handed`).
    pub(super) fn border_releases(&self, crossed: &[usize]) -> Vec<usize> {
        let md = &self.model;
        let ck = &self.last.ck;
        if ck.len() != md.contacts.len() {
            return Vec::new();
        }
        let poses = &self.last.joints.poses;
        let load = |k: usize| self.lk.get(k).copied().unwrap_or(0.0);
        let mut out: Vec<usize> = (0..ck.len())
            .filter(|&k| {
                let c = &ck[k];
                !crossed.contains(&k)
                    && !c.open
                    && c.gap.g.is_finite()
                    && (self.handed_at(k).is_some()
                        || (0..ck.len()).any(|l| {
                            let d = &ck[l];
                            !crossed.contains(&l)
                                && !d.open
                                && d.gap.inside
                                && d.gap.g.is_finite()
                                && handed_over(md, k, l, poses)
                                && (!c.gap.inside
                                    || (pair_key(md, k) != pair_key(md, l) && load(l) > load(k)))
                        }))
            })
            .collect();
        out.extend_from_slice(crossed);
        out
    }

    /// The contacts the step's solution `ev` carried from inside their faces' extents to past
    /// their borders while another contact on the same patch is inside a face lying in the
    /// same plane, not a patch's member (a patch's member is read by `Solver::patch_holds`)
    /// and not held open already: the leaving faces of a handover crossed within the step.
    fn crossings(&self, ev: &Eval) -> Vec<usize> {
        let md = &self.model;
        let ck = &ev.ck;
        if ck.len() != md.contacts.len() || self.last.ck.len() != ck.len() {
            return Vec::new();
        }
        let poses = &ev.joints.poses;
        (0..ck.len())
            .filter(|&k| {
                !self.released.contains(&k)
                    && !self.patches.iter().any(|p| p.members.contains(&k))
                    && !ck[k].open
                    && !ck[k].gap.inside
                    && self.last.ck[k].gap.inside
                    && (0..ck.len()).any(|l| {
                        l != k
                            && !ck[l].open
                            && ck[l].gap.inside
                            && ck[l].gap.g.is_finite()
                            && handed_over(md, k, l, poses)
                    })
            })
            .collect()
    }

    /// The patches at the step's start (rung AI.8): the contacts at the last committed pose
    /// grouped by body pair, each group's members the largest set meeting
    /// `Solver::patch_pair` with its first, two or more, the step's released members left
    /// out; none where the start has fewer than two contacts.  (A step solved again with no
    /// patch is solved without calling this: `Solver::step_in` clears the list.)
    pub(super) fn find_patches(&self) -> Vec<Patch> {
        let md = &self.model;
        let ck = &self.last.ck;
        if ck.len() != md.contacts.len() || ck.len() < 2 {
            return Vec::new();
        }
        let mut taken = vec![false; ck.len()];
        let mut out = Vec::new();
        for k in 0..ck.len() {
            if taken[k] {
                continue;
            }
            let key = pair_key(md, k);
            if self.released.contains(&k) {
                continue;
            }
            let cand: Vec<usize> = (k..ck.len())
                .filter(|&l| !taken[l] && !self.released.contains(&l) && pair_key(md, l) == key)
                .collect();
            if cand.len() < 2 {
                continue;
            }
            let reach = cand
                .iter()
                .map(|&l| norm(sub(ck[l].gap.p, ck[k].gap.p)))
                .fold(0.0, f64::max);
            let members: Vec<usize> = cand
                .into_iter()
                .filter(|&l| l == k || Self::patch_pair(ck, k, l, reach))
                .collect();
            if members.len() < 2 || !Self::patch_pair(ck, k, k, reach) {
                continue;
            }
            for &m in &members {
                taken[m] = true;
            }
            let p: Vec<V3> = members.iter().map(|&m| ck[m].gap.p).collect();
            let (modes, held) = modes(&p, plane_basis(ck[k].gap.nu));
            // each member's bound at the start, mu_i lk_i (rung AI.8's attempt 2: the split
            // and the rate's centre by the members' own bounds, not their loads)
            let loads: Vec<f64> = members
                .iter()
                .map(|&m| ck[m].mu * self.lk.get(m).copied().unwrap_or(0.0))
                .collect();
            let total: f64 = loads.iter().sum();
            #[expect(
                clippy::cast_precision_loss,
                reason = "a patch's member count, a handful"
            )]
            let even = 1.0 / members.len() as f64;
            let w = if total > 0.0 {
                loads.iter().map(|l| l / total).collect()
            } else {
                vec![even; members.len()]
            };
            // the twist's member: the farthest from the lead, where the points spread
            let twist = (held > 1)
                .then(|| {
                    (1..p.len())
                        .map(|i| (i, norm(sub(p[i], p[0]))))
                        .fold((0, 0.0), |acc, x| if x.1 > acc.1 { x } else { acc })
                })
                .filter(|&(_, d)| d > PATCH_POINT)
                .map(|(i, _)| i);
            let patch = Patch {
                members,
                modes,
                held,
                w,
                twist,
            };
            if Self::flat(ck, &patch) {
                out.push(patch);
            } else {
                for &m in &patch.members {
                    taken[m] = false;
                }
                taken[k] = true;
            }
        }
        out
    }

    /// Each held mode's own gam (rung AI.6's rule over the mode's row, the members' rows at
    /// the step's start combined by its weights).
    fn patch_gams(&self, p: &Patch, ev: &Eval, h: f64, free: &[usize]) -> Vec<f64> {
        let md = &self.model;
        let mt = self.train_masses(free);
        let groups = coord_groups(md);
        let jrow = |k: usize| {
            self.last
                .ck
                .get(k)
                .filter(|c0| c0.j.len() == ev.ck[k].j.len())
                .map_or(&ev.ck[k].j, |c0| &c0.j)
        };
        // (rung AM.9's attempt 2) a mode's column under `NULL_ROW` of the members' scale is
        // its weights' roundoff, not a reach: a tilt of a body that cannot tilt (three tips of a
        // block on a slide normal to the plate) sums its members' equal columns to 1e-17 of them,
        // and `gam_row` read a compliance of 5e-37 from that, so a gap's 1e-25 m of noise left
        // its row 5.5e-4 that no free coordinate could close and the patch was solved again.
        // Zeroed, the row takes `gam_row`'s fallback, as a row with no column does
        let scale = p
            .members
            .iter()
            .flat_map(|&m| free.iter().map(move |&fi| jrow(m)[fi].abs()))
            .fold(1.0, f64::max);
        p.modes[..p.held]
            .iter()
            .map(|phi| {
                gam_row((&mt, &groups), h, free, |q| {
                    let jq: f64 = p
                        .members
                        .iter()
                        .zip(phi)
                        .map(|(&m, &w)| w * jrow(m)[q])
                        .sum();
                    if jq.abs() > NULL_ROW * scale { jq } else { 0.0 }
                })
            })
            .collect()
    }

    /// Each of patch `p`'s rows' reach at float64's floor at the solution `ev` (rung AI.8,
    /// `Solver::fixed_reach`): an engaged held mode's, its members' found points' doubles
    /// (`far` of each) weighted by the mode, over its gam; 0 for a null mode and for an open
    /// patch, whose rows are forces.
    pub(super) fn patch_reach(
        &self,
        p: &Patch,
        ev: &Eval,
        h: f64,
        free: &[usize],
        far: &dyn Fn(V3) -> f64,
    ) -> Vec<f64> {
        let gams = self.patch_gams(p, ev, h, free);
        let on = self.patch_engaged(p, ev, &ev.lk, gams[0]);
        p.modes
            .iter()
            .enumerate()
            .map(|(s, phi)| {
                if on && s < p.held {
                    p.members
                        .iter()
                        .zip(phi)
                        .map(|(&m, &w)| w.abs() * (far(ev.ck[m].gap.pa) + far(ev.ck[m].gap.pb)))
                        .sum::<f64>()
                        / gams[s]
                } else {
                    0.0
                }
            })
            .collect()
    }

    /// The patch's engagement at the iterate (rung AI.8): its lowest member's gap (each less
    /// its held gap), read as mode 0 reads a gap (`sqrt(n)` times it), against mode 0's force
    /// at its gam.  The lowest, not the mean: an open patch is one none of whose members
    /// touches, so the open branch never leaves a member past its face (the moved #23's tote
    /// found an open patch with a pad 1.7e-8 m past the deck at its table's rate step, the
    /// mean's reading); engaged, the rows lay the patch flat, and a patch that should tip
    /// about an edge shows it in its split, which `Solver::patch_holds` reads.
    pub(super) fn patch_engaged(&self, p: &Patch, ev: &Eval, lk: &[f64], gam0: f64) -> bool {
        let phi = &p.modes[0];
        let low = p
            .members
            .iter()
            .map(|&m| ev.ck[m].gap.g - self.contact_gref(m))
            .fold(f64::INFINITY, f64::min);
        let l: f64 = p.members.iter().zip(phi).map(|(&m, &w)| w * lk[m]).sum();
        // mode 0's weights are each 1 / sqrt(n)
        low / phi[0] < gam0 * l
    }

    /// Patch `p`'s normal rows (rung AI.8): engaged, each held mode's gap over its gam and
    /// each null mode's force; open, every mode's force at the open branch's scale.  `kb` the
    /// contact block's first row, `lk` its normal forces; one active-set entry a member.
    pub(super) fn patch_normal_rows(
        &self,
        p: &Patch,
        (ev, free, h): (&Eval, &[usize], f64),
        (kb, lk): (usize, &[f64]),
        (r, jm): (&mut [f64], &mut [f64]),
    ) -> bool {
        let n = r.len();
        let gams = self.patch_gams(p, ev, h, free);
        let engaged = self.patch_engaged(p, ev, lk, gams[0]);
        for (s, phi) in p.modes.iter().enumerate() {
            let row = kb + p.members[s];
            if engaged && s < p.held {
                let gam = gams[s];
                r[row] = p
                    .members
                    .iter()
                    .zip(phi)
                    .map(|(&m, &w)| w * (ev.ck[m].gap.g - self.contact_gref(m)))
                    .sum::<f64>()
                    / gam;
                for (a, &fi) in free.iter().enumerate() {
                    jm[row * n + a] = h * p
                        .members
                        .iter()
                        .zip(phi)
                        .map(|(&m, &w)| w * ev.ck[m].j[fi])
                        .sum::<f64>()
                        / gam;
                }
            } else {
                let sc = if engaged { 1.0 } else { CONTACT_OPEN_SCALE };
                r[row] = sc
                    * p.members
                        .iter()
                        .zip(phi)
                        .map(|(&m, &w)| w * lk[m])
                        .sum::<f64>();
                for (&m, &w) in p.members.iter().zip(phi) {
                    jm[row * n + kb + m] = sc * w;
                }
            }
        }
        engaged
    }

    /// Patch `p`'s friction rows (rung AI.8): one pair at the load's centre on the lead's two
    /// rows, a twist about the normal where the members' points spread, and the members'
    /// split; true where the patch slides, its members' rows then each its own contact's
    /// (`Solver::contact_friction_rows`).  `(kb, nk)` the contact block's first row and its
    /// contact count, `xk` its normal then friction forces, `soft` the regularized fallback's
    /// transition velocity in its step.
    ///
    /// The members' own boxes (`|f_i_a| <= s_i`, `s_i = mu_i lk_i`, the box form every contact's
    /// friction takes) allow the patch a set of wrenches: the pair's total within `B = sum s_i`
    /// on each axis and, at that total, a twist between the two extremes the members' boxes
    /// give it (`twist_range`, exact: the box separates the axes).  Where the members' points
    /// spread (a twist member, `Patch::twist`):
    ///
    /// - **sticking**, the stick's trial (each rate's row at its stiffness, the pair's at the
    ///   load's centre and the twist's spin, as `contact_friction_rows` tries a contact's)
    ///   within that set: the pair's two rows and the twist's hold the three rates the plane
    ///   leaves (no slip at the centre, no spin), and the members' rows are the split
    ///   (`split_forces`): three rows on three rates, where the members' own stick rows were
    ///   `2 n` on three, the redundancy whose least-norm direction the patch exists to remove;
    /// - **sliding**, the trial outside it: each member's rows its own contact's, its force
    ///   against its own slip, the box's answer to a slide and a spin together (a member's
    ///   force fixed by its own slip, no redundancy left but the axes a slide leaves stuck),
    ///   as on 1.23.1.
    ///
    /// Without a spread (#29's band at one point) the pair's rows are a box each, stick or
    /// slip as a contact's, and the split `s_i / B` of the total, so a member at the pair's
    /// bound carries its own `mu_i lk_i` (attempt 2: the split by the members' bounds, not
    /// their loads).  A member whose face's `u` turns its frame from the lead's has its box
    /// read on the lead's axes as the largest inside its own, `s_i / kappa_i` (attempt 3:
    /// each member's box along its own tangents), and where a patch with such a member does
    /// not stick its members' rows are their own contacts' (`contact_coplanar_frames`).  In the regularized step each member takes its own smooth law: a force
    /// its slip fixes has no redundancy to remove.
    #[expect(
        clippy::too_many_lines,
        reason = "the pair's and the twist's branches and the split's rows in one place, as `contact_friction_rows` holds a contact's"
    )]
    #[expect(
        clippy::many_single_char_names,
        reason = "the symbols of the derivation it implements, as `contact_friction_rows`'s (r, h, c, k, p)"
    )]
    pub(super) fn patch_friction_rows(
        &self,
        p: &Patch,
        (ev, free, presi, h, soft): (&Eval, &[usize], &[usize], f64, bool),
        (kb, nk, xk, engaged): (usize, usize, &[f64], bool),
        (r, jm): (&mut [f64], &mut [f64]),
        sig: Option<&mut Vec<u8>>,
    ) -> bool {
        let n = r.len();
        let nm = p.members.len();
        let m = &self.model.m;
        let (lk, fk) = xk.split_at(nk);
        let lead = &ev.ck[p.members[0]];
        // each member's frame in the lead's: c[i][a][b] = t_lead_a . t_i_b (the identity where
        // the members share body a's direction, as #23's and #29's do)
        let c: Vec<[[f64; 2]; 2]> = p
            .members
            .iter()
            .map(|&k| {
                let t = ev.ck[k].t;
                [0, 1].map(|a| [0, 1].map(|b| dot(lead.t[a], t[b])))
            })
            .collect();
        // each member's box on the lead's axes (attempt 3, the owner's ruling 1 on attempt 2's
        // verifier's defect 1): a member's own box is its own frame's, turned in the plane by
        // theta_i from the lead's where its face's `u` differs (a valid scene, each contact
        // bound in its own frame on 1.23.1).  The largest box on the lead's axes inside it has
        // half-width `s_i / kappa_i`, `kappa_i = max_b (|c_i_0b| + |c_i_1b|)` (`|cos| + |sin|`
        // of the turn; 1 at a multiple of 90 degrees, sqrt 2 at 45): a lead-frame force within
        // it has `|f . t_i_b| <= s_i` on each of the member's own axes.  So the patch's set is
        // read with `mu_i / kappa_i` throughout, and where it refuses the stick the members go
        // to their own rows, each its own box in its own frame, so the inner box costs no
        // stick the members' boxes hold.  A member whose frame is the lead's bit for bit (one
        // face's `u`, every case's but `contact_coplanar_frames`) keeps `kappa_i = 1` exactly,
        // its arithmetic unchanged by a double.
        let kappa: Vec<f64> = p
            .members
            .iter()
            .zip(&c)
            .map(|(&k, ci)| {
                let same = ev.ck[k]
                    .t
                    .iter()
                    .flatten()
                    .zip(lead.t.iter().flatten())
                    .all(|(x, y)| x.to_bits() == y.to_bits());
                if same {
                    1.0
                } else {
                    (0..2)
                        .map(|b| ci[0][b].abs() + ci[1][b].abs())
                        .fold(1.0, f64::max)
                }
            })
            .collect();
        let mu: Vec<f64> = p
            .members
            .iter()
            .zip(&kappa)
            .map(|(&k, &x)| ev.ck[k].mu / x)
            .collect();
        // each member's own bound, s_i = mu_i lk_i (on the lead's axes, over kappa_i), and the
        // pair's, their sum
        let sb: Vec<f64> = p
            .members
            .iter()
            .zip(&mu)
            .map(|(&k, &u)| u * lk[k])
            .collect();
        let bound: f64 = sb.iter().sum();
        // a member turned by more than the step resolves: its inner box gives up more than
        // `newton_tol` (N, the friction rows' own tolerance) of its own bound, `s_i (1 - 1 /
        // kappa_i)`, the inner bound `sb_i` times `kappa_i - 1` (no exact-zero threshold on
        // kappa: a frame a few doubles off the lead's gives up nothing the step reads)
        let turned = sb
            .iter()
            .zip(&kappa)
            .any(|(&s, &x)| (x - 1.0) * s > self.model.newton_tol);
        let row_of = |i: usize, a: usize| kb + nk + 2 * p.members[i] + a;
        let col_f = |i: usize, b: usize| kb + nk + 2 * p.members[i] + b;
        // each member's force in the lead's frame, and the pair's total
        let fl: Vec<[f64; 2]> = (0..nm)
            .map(|i| {
                [0, 1].map(|a| {
                    (0..2)
                        .map(|b| c[i][a][b] * fk[2 * p.members[i] + b])
                        .sum::<f64>()
                })
            })
            .collect();
        let total = [0, 1].map(|a| fl.iter().map(|f| f[a]).sum::<f64>());
        let mut sig = sig;
        if !engaged || bound <= 0.0 {
            for i in 0..nm {
                for a in 0..2 {
                    let row = row_of(i, a);
                    r[row] = fk[2 * p.members[i] + a];
                    jm[row * n + row] = 1.0;
                    if let Some(s) = sig.as_deref_mut() {
                        s.push(3);
                    }
                }
            }
            return false;
        }
        if soft {
            if let Some(s) = sig.as_deref_mut() {
                s.push(4);
            }
            return true;
        }
        // the lead-frame columns of a combination `by(i, a)` of the members' forces
        let lead_cols = |row: usize, by: &dyn Fn(usize, usize) -> f64, jm: &mut [f64]| {
            for i in 0..nm {
                for b in 0..2 {
                    jm[row * n + col_f(i, b)] += (0..2).map(|a| by(i, a) * c[i][a][b]).sum::<f64>();
                }
            }
        };
        // each member's slip rows in the lead's frame, and the rate at the load's centre: the
        // start's shares' combination of them
        let nq = lead.j.len();
        let slips: Vec<[Vec<f64>; 2]> = (0..nm)
            .map(|i| {
                [0, 1].map(|a| {
                    let mut row = vec![0.0; nq];
                    for (cb, jt) in c[i][a].iter().zip(&ev.ck[p.members[i]].jt) {
                        for (x, &y) in row.iter_mut().zip(jt) {
                            *x += cb * y;
                        }
                    }
                    row
                })
            })
            .collect();
        let jc: [Vec<f64>; 2] = [0, 1].map(|a| {
            let mut row = vec![0.0; nq];
            for (i, si) in slips.iter().enumerate() {
                for (x, &y) in row.iter_mut().zip(&si[a]) {
                    *x += p.w[i] * y;
                }
            }
            row
        });
        let scale_g = p
            .members
            .iter()
            .flat_map(|&k| free.iter().map(move |&fi| ev.ck[k].j[fi].abs()))
            .fold(1.0, f64::max);
        let null = [0, 1].map(|a| !free.iter().any(|&fi| jc[a][fi].abs() > NULL_ROW * scale_g));
        // (rung AM.9's attempt 2, its verifier's defect 1) a pair's axis no free coordinate
        // moves but a prescribed one does, at a rate not zero (`given_rate`, the contact's
        // test, over the prescribed columns alone): the patch slides at a rate the drives give,
        // nothing is left to choose, and each member's row is its own contact's, which takes
        // its bound against its own given slip (`contact_friction_rows`'s given branch).  The
        // sliding branch's answer, as where the stick's trial leaves the members' set
        let given = |row: &[f64], zero: f64| {
            super::given_rate(row, presi, &ev.v1, zero).is_some_and(|w| w != 0.0)
        };
        if (0..2).any(|a| null[a] && given(&jc[a], NULL_ROW * scale_g)) {
            if let Some(s) = sig.as_deref_mut() {
                s.push(4);
            }
            return true;
        }
        let vr = [0, 1].map(|a| (0..nq).map(|i| jc[a][i] * ev.v1[i]).sum::<f64>());
        // each rate's stiffness: its effective mass over the free coordinates, over h
        let stiff = |row: &[f64]| {
            let inv: f64 = free
                .iter()
                .map(|&fi| row[fi] * row[fi] / m[fi].max(1e-12))
                .sum();
            if inv > 0.0 { 1.0 / (inv * h) } else { 0.0 }
        };
        let kf = [stiff(&jc[0]), stiff(&jc[1])];
        let pair_cols = |row: usize, a: usize, jm: &mut [f64]| {
            lead_cols(row, &|_, x| f64::from(u8::from(x == a)), jm);
        };
        // the members' points from the lead's, in the lead's frame
        let q: Vec<[f64; 2]> = p
            .members
            .iter()
            .map(|&k| {
                let d = sub(ev.ck[k].gap.p, lead.gap.p);
                [dot(d, lead.t[0]), dot(d, lead.t[1])]
            })
            .collect();
        let twist = p.twist.filter(|&t| t > 0 && t < nm);
        // the pair's rows on a patch with no twist: each a box, stick or slip
        let Some(t) = twist else {
            // a turned member's box on the lead's axes is inside its own (`kappa`), so a slide
            // at the patch's bound would be less friction than the members' own boxes give:
            // where a member is turned and the trial leaves the box on an axis, each member's
            // rows are its own contact's (attempt 3)
            let leaves = (0..2).any(|a| !null[a] && (total[a] - kf[a] * vr[a]).abs() > bound);
            if turned && leaves {
                if let Some(s) = sig.as_deref_mut() {
                    s.push(4);
                }
                return true;
            }
            for a in 0..2 {
                let row = row_of(0, a);
                let tr = total[a] - kf[a] * vr[a];
                if null[a] {
                    r[row] = total[a];
                    pair_cols(row, a, jm);
                } else if tr.abs() <= bound {
                    r[row] = kf[a] * vr[a];
                    for (x, &fi) in free.iter().enumerate() {
                        jm[row * n + x] = kf[a] * jc[a][fi];
                    }
                } else {
                    let sgn = 1.0f64.copysign(tr);
                    r[row] = total[a] - sgn * bound;
                    pair_cols(row, a, jm);
                    for (&k, &u) in p.members.iter().zip(&mu) {
                        jm[row * n + kb + k] += -sgn * u;
                    }
                }
                if let Some(sg) = sig.as_deref_mut() {
                    sg.push(if null[a] {
                        3
                    } else if tr.abs() <= bound {
                        0
                    } else {
                        1 + u8::from(tr > 0.0)
                    });
                }
            }
            Self::split_rows(p, (&q, &sb, &fl, &mu, &c), (kb, nk, n, None), (r, jm), sig);
            return false;
        };
        // the twist about the start's shares' centre, and its spin there from the members' slips
        let cw = [0, 1].map(|a| (0..nm).map(|i| p.w[i] * q[i][a]).sum::<f64>());
        let rw: Vec<[f64; 2]> = q.iter().map(|x| [x[0] - cw[0], x[1] - cw[1]]).collect();
        let tau: f64 = (0..nm)
            .map(|j| rw[j][0] * fl[j][1] - rw[j][1] * fl[j][0])
            .sum();
        let jw_den: f64 = (0..nm).map(|i| p.w[i] * norm2(rw[i]).powi(2)).sum();
        let rho = rw.iter().map(|x| norm2(*x)).fold(0.0, f64::max);
        let mut jw = vec![0.0; nq];
        if jw_den > 0.0 {
            for (i, si) in slips.iter().enumerate() {
                let perp = [-rw[i][1], rw[i][0]];
                for a in 0..2 {
                    let wa = p.w[i] * perp[a] / jw_den;
                    for (x, &y) in jw.iter_mut().zip(&si[a]) {
                        *x += wa * y;
                    }
                }
            }
        }
        let tnull = !free
            .iter()
            .any(|&fi| jw[fi].abs() * rho > NULL_ROW * scale_g);
        // the twist's spin on a given rate, as the pair's axes above: its zero the twist's own
        // null test's, `NULL_ROW` of the scale over the arm `rho`
        if tnull && rho > 0.0 && given(&jw, NULL_ROW * scale_g / rho) {
            if let Some(s) = sig.as_deref_mut() {
                s.push(4);
            }
            return true;
        }
        let omega: f64 = (0..nq).map(|i| jw[i] * ev.v1[i]).sum();
        let kt = stiff(&jw);
        // the stick's trial, within the members' boxes' set or not
        let ft = [0, 1].map(|a| {
            if null[a] {
                0.0
            } else {
                total[a] - kf[a] * vr[a]
            }
        });
        let tt = if tnull { 0.0 } else { tau - kt * omega };
        let sp: Vec<f64> = sb.iter().map(|x| x.max(0.0)).collect();
        let (lo, hi) = twist_range(&q, &sp, ft);
        let shift = cw[0] * ft[1] - cw[1] * ft[0];
        let inside = ft.iter().all(|x| x.abs() <= bound) && (lo - shift..=hi - shift).contains(&tt);
        if !inside {
            if let Some(s) = sig.as_deref_mut() {
                s.push(4);
            }
            return true;
        }
        // sticking: the pair's rates and the spin held, each null one's force zero
        for a in 0..2 {
            let row = row_of(0, a);
            if null[a] {
                r[row] = total[a];
                pair_cols(row, a, jm);
            } else {
                r[row] = kf[a] * vr[a];
                for (x, &fi) in free.iter().enumerate() {
                    jm[row * n + x] = kf[a] * jc[a][fi];
                }
            }
        }
        let row = row_of(t, 0);
        if tnull {
            r[row] = tau;
            lead_cols(row, &|j, a| if a == 0 { -rw[j][1] } else { rw[j][0] }, jm);
        } else {
            r[row] = kt * omega;
            for (x, &fi) in free.iter().enumerate() {
                jm[row * n + x] = kt * jw[fi];
            }
        }
        if let Some(sg) = sig.as_deref_mut() {
            sg.extend([0, 1].map(|a| if null[a] { 3 } else { 0 }));
            sg.push(if tnull { 3 } else { 0 });
        }
        Self::split_rows(
            p,
            (&q, &sb, &fl, &mu, &c),
            (kb, nk, n, Some(t)),
            (r, jm),
            sig,
        );
        false
    }

    /// The split's rows of patch `p` (rung AI.8's attempt 2): every member's but the lead's
    /// its force less its share (`split_forces`), the twist member's (`twist`) along its arm
    /// from the lead alone, the split's sum and moment fixing the rest of it; their columns
    /// by central differences over the members' lead-frame forces and their bounds
    /// ([`SPLIT_DIFF`]).  `(q, sb, fl, mu, c)` the members' points, bounds, lead-frame forces,
    /// mu and frames (`Solver::patch_friction_rows`), `(kb, nk, n)` the contact block's first
    /// row, its contact count and the system's size.
    #[expect(
        clippy::type_complexity,
        reason = "the members' quantities `patch_friction_rows` derived, passed as one tuple"
    )]
    #[expect(
        clippy::many_single_char_names,
        reason = "the symbols of `patch_friction_rows`'s derivation (p, q, c, n, r)"
    )]
    fn split_rows(
        p: &Patch,
        (q, sb, fl, mu, c): (&[[f64; 2]], &[f64], &[[f64; 2]], &[f64], &[[[f64; 2]; 2]]),
        (kb, nk, n, twist): (usize, usize, usize, Option<usize>),
        (r, jm): (&mut [f64], &mut [f64]),
        sig: Option<&mut Vec<u8>>,
    ) {
        let nm = p.members.len();
        let tw = twist.is_some();
        let bound: f64 = sb.iter().sum();
        let row_of = |i: usize, a: usize| kb + nk + 2 * p.members[i] + a;
        let (base, fitted) = split_forces(q, sb, fl, tw);
        let hd = SPLIT_DIFF * bound;
        let fit = Fit::of(q, sb, fl, tw);
        let diff = |u: &[[f64; 2]], d: &[[f64; 2]]| -> Vec<[f64; 2]> {
            (0..nm)
                .map(|i| [0, 1].map(|a| (u[i][a] - d[i][a]) / (2.0 * hd)))
                .collect()
        };
        // dfl[j][b][i][a] = d split_i_a / d fl_j_b; dsb[m][i][a] = d split_i_a / d s_m
        let dfl: Vec<[Vec<[f64; 2]>; 2]> = (0..nm)
            .map(|j| {
                [0, 1].map(|b| {
                    if fitted {
                        return (0..nm)
                            .map(|i| [0, 1].map(|a| fit.d_force(i, j)[a][b]))
                            .collect();
                    }
                    let (mut up, mut dn) = (fl.to_vec(), fl.to_vec());
                    up[j][b] += hd;
                    dn[j][b] -= hd;
                    diff(
                        &split_forces(q, sb, &up, tw).0,
                        &split_forces(q, sb, &dn, tw).0,
                    )
                })
            })
            .collect();
        let dsb: Vec<Vec<[f64; 2]>> = (0..nm)
            .map(|mi| {
                if fitted {
                    return (0..nm).map(|i| fit.d_bound(i, mi)).collect();
                }
                let (mut up, mut dn) = (sb.to_vec(), sb.to_vec());
                up[mi] += hd;
                dn[mi] -= hd;
                diff(
                    &split_forces(q, &up, fl, tw).0,
                    &split_forces(q, &dn, fl, tw).0,
                )
            })
            .collect();
        let mut one = |i: usize, dir: [f64; 2], row: usize| {
            r[row] = (0..2).map(|a| dir[a] * (fl[i][a] - base[i][a])).sum();
            for j in 0..nm {
                for b in 0..2 {
                    let d: f64 = (0..2)
                        .map(|a| {
                            let own = if j == i { c[j][a][b] } else { 0.0 };
                            let by: f64 = (0..2).map(|x| dfl[j][x][i][a] * c[j][x][b]).sum();
                            dir[a] * (own - by)
                        })
                        .sum();
                    jm[row * n + kb + nk + 2 * p.members[j] + b] += d;
                }
            }
            for (mi, &k) in p.members.iter().enumerate() {
                let d: f64 = (0..2).map(|a| dir[a] * dsb[mi][i][a]).sum();
                jm[row * n + kb + k] -= mu[mi] * d;
            }
        };
        for i in (1..nm).filter(|&i| Some(i) != twist) {
            one(i, [1.0, 0.0], row_of(i, 0));
            one(i, [0.0, 1.0], row_of(i, 1));
        }
        if let Some(t) = twist {
            let arm = norm2(q[t]);
            let along = if arm > 0.0 {
                [q[t][0] / arm, q[t][1] / arm]
            } else {
                [1.0, 0.0]
            };
            one(t, along, row_of(t, 1));
        }
        if let Some(sg) = sig {
            sg.extend(std::iter::repeat_n(0, 2 * (nm - 1) - usize::from(tw)));
        }
    }

    /// Whether every patch of the step held at its solution `ev` (rung AI.8).  A member
    /// inside its face's extent at the step's start and past it at the end rounds the
    /// border's corner while the others hold the plane: `Held::Release` names them, and the
    /// step is solved again with them open.  Otherwise a patch holds where its members still
    /// meet `Solver::patch_pair` with the lead at the step's end and, where it carries a
    /// load, the load's centre lies within [`PATCH_POINT`] of the members' hull (a body tipping
    /// about an edge leaves it); `Held::No` where one does not, and the step is solved again
    /// with no patch.
    pub(super) fn patch_holds(&self, ev: &Eval) -> Held {
        let ck = &ev.ck;
        let past: Vec<usize> = self
            .patches
            .iter()
            .flat_map(|p| p.members.iter().copied())
            .filter(|&k| !ck[k].gap.inside && self.last.ck.get(k).is_some_and(|c0| c0.gap.inside))
            .collect();
        if !past.is_empty() {
            return Held::Release(past);
        }
        let all = self.patches.iter().all(|p| {
            let lead = p.members[0];
            let reach = p
                .members
                .iter()
                .map(|&l| norm(sub(ck[l].gap.p, ck[lead].gap.p)))
                .fold(0.0, f64::max);
            if !p
                .members
                .iter()
                .all(|&l| Self::patch_pair(ck, lead, l, reach))
                || !Self::flat(ck, p)
            {
                return false;
            }
            let loads: Vec<f64> = p
                .members
                .iter()
                .map(|&k| ev.lk.get(k).copied().unwrap_or(0.0))
                .collect();
            let total: f64 = loads.iter().sum();
            if total <= 0.0 || loads.iter().all(|&l| l >= 0.0) {
                return true;
            }
            // the load's centre and the members' points in the plane (the lead's frame)
            let e = ck[lead].t;
            let pts: Vec<[f64; 2]> = p
                .members
                .iter()
                .map(|&k| {
                    let d = sub(ck[k].gap.p, ck[lead].gap.p);
                    [dot(d, e[0]), dot(d, e[1])]
                })
                .collect();
            let centre =
                [0, 1].map(|a| pts.iter().zip(&loads).map(|(x, l)| x[a] * l).sum::<f64>() / total);
            in_hull(&pts, centre, PATCH_POINT)
        });
        if all { Held::Yes } else { Held::No }
    }

    /// The step of h ending at `t1` solved with its patches and its held-open contacts (rung
    /// AI.8): found at the step's start (`Solver::border_releases`, `Solver::find_patches`),
    /// the step solved, and solved again from the same warm start (`warm0`, the float floor's
    /// count put back to `floor0`) where they did not hold (`Solver::holds`): once with the
    /// members its solution carried past their borders held open as well, and, where that
    /// does not hold either or a patch's split or plane did not, once with no patch and no
    /// contact held open, each contact its own rows as before 1.24.0.  A patched solve that
    /// fails is a patch that did not hold: a body landing on one edge of its patch (the moved
    /// #23's tote, lifted off its tray by the table's rate step) is two rows, not a patch laid
    /// flat.  Each solve again is counted (`Counters::patch_releases`,
    /// `Counters::patch_splits`) and is a `solver.patch` event under `INVOLVE_TELEMETRY` (the
    /// step's start and length, which way it was solved again, whether it solved).  A scene
    /// with fewer than two contacts on a pair has none of this, its step solved once as
    /// before.
    pub(super) fn solve_shaped(
        &mut self,
        h: f64,
        t1: f64,
        warm0: &[involve_geom::route::Warm],
        floor0: usize,
    ) -> Result<Option<(Eval, super::Ctx)>, crate::Error> {
        self.released = self.border_releases(&[]);
        self.patches = self.find_patches();
        let mut res = self.solve(h, t1);
        let shaped = !self.patches.is_empty() || !self.released.is_empty();
        let mut held = match &res {
            Ok(Some((ev, _))) => self.holds(ev, false),
            Ok(None) | Err(crate::Error::Tendon(_)) if shaped => Held::No,
            _ => Held::Yes,
        };
        if let Held::Release(ks) = held {
            self.warm = warm0.to_vec();
            self.counters.at_floor = floor0;
            self.stall = None;
            self.released = self.border_releases(&ks);
            self.patches = self.find_patches();
            self.counters.patch_releases += 1;
            res = self.solve(h, t1);
            self.patch_event(h, "release", &res);
            held = match &res {
                Ok(Some((ev, _))) => self.holds(ev, true),
                _ => Held::No,
            };
        }
        if matches!(held, Held::No | Held::Release(_)) {
            self.warm = warm0.to_vec();
            self.counters.at_floor = floor0;
            self.stall = None;
            self.released.clear();
            self.patches.clear();
            self.counters.patch_splits += 1;
            res = self.solve(h, t1);
            self.patch_event(h, "split", &res);
        }
        res
    }

    /// A `solver.patch` telemetry event (rung AI.8): a step solved again, `how` (`release` or
    /// `split`), and whether that solve solved.
    fn patch_event(
        &self,
        h: f64,
        how: &str,
        res: &Result<Option<(Eval, super::Ctx)>, crate::Error>,
    ) {
        if crate::telemetry::on() {
            use crate::telemetry::{Val, event};
            event(
                "solver.patch",
                "event",
                &[
                    ("t", Val::Num(self.t)),
                    ("h", Val::Num(h)),
                    ("how", Val::Str(how)),
                    ("solved", Val::Int(usize::from(matches!(res, Ok(Some(_)))))),
                ],
            );
        }
    }

    /// Whether the step's patches and its held-open contacts held at its solution `ev` (rung
    /// AI.8): every contact held open (`Solver::border_releases`, or released by
    /// `Solver::patch_holds`) with its gap not under `-GAP_HOLD` (its corner clear of the
    /// part the other face holds) less, since rung AM.12, the height its face stands over the
    /// other's plane (`Solver::allowed`: a face laid within the patch's tolerance above the
    /// other puts its corner that far into the part, which the other face holds), and the
    /// patches as `Solver::patch_holds` reads them; (rung AM.12) a contact the solution
    /// carried past its border while another holds its patch (`Solver::crossings`) is a step
    /// solved again with it let go; `again` (the step already solved again with members
    /// released) reads a member carried past its border now as a patch that did not hold.
    pub(super) fn holds(&self, ev: &Eval, again: bool) -> Held {
        if self
            .released
            .iter()
            .any(|&k| ev.ck[k].gap.g.is_nan() || ev.ck[k].gap.g < -GAP_HOLD - self.allowed(ev, k))
        {
            return Held::No;
        }
        let crossed = self.crossings(ev);
        match self.patch_holds(ev) {
            Held::Release(_) if again => Held::No,
            Held::Yes if !crossed.is_empty() => {
                if again {
                    Held::No
                } else {
                    Held::Release(crossed)
                }
            }
            Held::Release(mut ks) => {
                ks.extend(crossed);
                Held::Release(ks)
            }
            held => held,
        }
    }
}

impl Solver {
    /// Contact k's allowance if it was let go at a handover's crossing and its face's corner
    /// still stands in the part (`Solver::keep_handed`).
    fn handed_at(&self, k: usize) -> Option<f64> {
        let c = self.last.ck.get(k)?;
        self.handed
            .get(k)
            .copied()
            .filter(|d| d.is_finite() && !c.gap.inside && c.gap.g < 0.0)
    }

    /// The depth held-open contact k's corner may stand into the part at the solution `ev`:
    /// its face's height over the plane of the face it is handed to there, or the height kept
    /// from its crossing, the larger.
    fn allowed(&self, ev: &Eval, k: usize) -> f64 {
        self.above(ev, k).max(self.handed_at(k).unwrap_or(0.0))
    }

    /// Each contact let go at a handover's crossing kept at the committed step `ev` (rung
    /// AM.12): a held-open contact past its face's border keeps, as the depth its corner may
    /// stand into the part, the larger of its face's height over the other face's plane there
    /// and the one it kept, while its gap is under zero; a gap that clears, or a contact back
    /// inside its extent or not held open, drops it.  The plate it was handed to may turn under
    /// its new load past the coplanar tolerance before the part's roll lifts it off the
    /// shelf's corner (a plate laid 0.5 micrometres under the shelf, its door's seat yielding,
    /// turned 1e-6 rad in a fraction of the millimetre the band takes to clear the corner).
    pub(super) fn keep_handed(&mut self, ev: &Eval) {
        if self.handed.len() != ev.ck.len() {
            return;
        }
        for k in 0..ev.ck.len() {
            let c = &ev.ck[k];
            let kept = self.handed_at(k).unwrap_or(0.0);
            self.handed[k] = if self.released.contains(&k) && !c.gap.inside && c.gap.g < 0.0 {
                self.above(ev, k).max(kept)
            } else {
                f64::NAN
            };
        }
    }

    /// How far held-open contact k's face lies above the plane of the face it is handed over
    /// to at the solution `ev`, at k's found point on its face (m, along that face's normal; 0
    /// where none, or where k's face lies below): its corner may stand that far into the part
    /// the other face holds.  Read at the found point, not the face's origin: a door turned by
    /// its load puts its border's corner a few times 1e-10 m off the height at its origin.
    fn above(&self, ev: &Eval, k: usize) -> f64 {
        let md = &self.model;
        let poses = &ev.joints.poses;
        let plane = |c: &crate::model::Contact| match c.pb.at(&poses[c.b]) {
            involve_geom::contact::Surface::Rect { o, n, .. }
            | involve_geom::contact::Surface::Annulus { o, n, .. } => Some((o, n)),
            involve_geom::contact::Surface::Bore { .. } => None,
        };
        let ok = ev.ck[k].gap.pb;
        if !(ok.iter().all(|x| x.is_finite()) && plane(&md.contacts[k]).is_some()) {
            return 0.0;
        }
        (0..ev.ck.len())
            .filter(|&l| {
                !self.released.contains(&l) && ev.ck[l].gap.inside && handed_over(md, k, l, poses)
            })
            .filter_map(|l| plane(&md.contacts[l]).map(|(ol, nl)| dot(nl, sub(ok, ol))))
            .fold(0.0, f64::max)
    }
}

/// The central difference's step for the patch's split and its twist's range, over the
/// pair's bound (rung AI.8's attempt 2): both are piecewise linear in the members' forces
/// (exact on a piece) and rational in their bounds, so the step only has to clear float64's
/// rounding of a force at the bound's scale (`1e-16` over the step, `1e-10` of a column) and
/// stay inside a piece.
pub const SPLIT_DIFF: f64 = 1e-6;

/// The extreme of `sum coef_i s_i a_i` over `a_i` in `[-1, 1]` with `sum s_i a_i = target`
/// (`s_i >= 0`, the target held to `[-sum s, sum s]`): the members raised from -1 in the
/// order of their coefficients (highest first for the most, `up`; lowest first for the
/// least; ties in the members' order), a fractional knapsack.  The `a_i` and the extreme.
fn extreme(coef: &[f64], s: &[f64], target: f64, up: bool) -> (Vec<f64>, f64) {
    let cap: f64 = s.iter().sum();
    let mut order: Vec<usize> = (0..s.len()).collect();
    order.sort_by(|&x, &y| {
        let o = coef[x].total_cmp(&coef[y]);
        (if up { o.reverse() } else { o }).then(x.cmp(&y))
    });
    let mut a = vec![0.0; s.len()];
    let mut need = target.clamp(-cap, cap) + cap;
    for i in order {
        if s[i] <= 0.0 {
            continue;
        }
        let raise = need.min(2.0 * s[i]).max(0.0);
        a[i] = -1.0 + raise / s[i];
        need -= raise;
    }
    let v = (0..s.len()).map(|i| coef[i] * s[i] * a[i]).sum();
    (a, v)
}

/// The least and the most twist about the lead's point (in its frame) a patch's members can
/// carry at the pair's total `f`, each member within its own box (`|f_i_a| <= s_i`, `q_i`
/// its point): the box separates the axes, so each end is the sum of the two axes'
/// extremes (`extreme`), the moment `q x f` reading `-q_y f_x + q_x f_y` (rung AI.8's
/// attempt 2).
fn twist_range(q: &[[f64; 2]], s: &[f64], f: [f64; 2]) -> (f64, f64) {
    let cx: Vec<f64> = q.iter().map(|x| -x[1]).collect();
    let cy: Vec<f64> = q.iter().map(|x| x[0]).collect();
    let lo = extreme(&cx, s, f[0], false).1 + extreme(&cy, s, f[1], false).1;
    let hi = extreme(&cx, s, f[0], true).1 + extreme(&cy, s, f[1], true).1;
    (lo, hi)
}

/// The members' share of their forces `fl` (lead frame, `q` their points, `s` their bounds
/// `mu_i lk_i`, `twist` where the patch has one; rung AI.8's attempt 2): what each carries
/// of the pair's total and twist.
///
/// Without a twist, `s_i / B` of the total (`B = sum s`): a member at the pair's bound
/// carries its own `mu_i lk_i`.  With one, the `s`-weighted fit of each member's force over
/// its bound to one rigid in-plane field, `f_i = s_i E_i x` (`E_i = [I, q_i_perp]`,
/// `x = M^-1 sum E_j^T f_j`, `M = sum s_i E_i^T E_i`), the members' loads' split where it
/// keeps each member in its box; where it does not (members with unequal mu, whose fit puts
/// the total at their bounds' centre and asks a twist of some), the fit drawn toward a split
/// within every box with the same total and twist (the blend of the two splits of the
/// twist's extremes, `twist_range`) just as far as every box needs.  The sum and the moment
/// are the members' own wherever the pair's and the twist's rows hold them in their
/// ranges, so the rows the patch takes from it (every member's but the lead's, the twist
/// member's along its arm alone) are independent.
fn split_forces(q: &[[f64; 2]], s: &[f64], fl: &[[f64; 2]], twist: bool) -> (Vec<[f64; 2]>, bool) {
    let nm = q.len();
    let fit = Fit::of(q, s, fl, twist);
    let pfit: Vec<[f64; 2]> = (0..nm).map(|i| fit.at(i)).collect();
    let sp: Vec<f64> = s.iter().map(|x| x.max(0.0)).collect();
    if !twist || (0..nm).all(|i| pfit[i].iter().all(|x| x.abs() <= sp[i])) {
        return (pfit, true);
    }
    let total = [0, 1].map(|a| fl.iter().map(|f| f[a]).sum::<f64>());
    // the twist's two extremes' splits, blended to the members' twist
    // each axis's coefficients in the moment about the lead (`-q_y f_x + q_x f_y`), and its
    // least and most splits: ends[a] = ((a_i, moment) least, (a_i, moment) most)
    let coef: [Vec<f64>; 2] = [
        q.iter().map(|x| -x[1]).collect(),
        q.iter().map(|x| x[0]).collect(),
    ];
    let ends = [0, 1].map(|a| {
        (
            extreme(&coef[a], &sp, total[a], false),
            extreme(&coef[a], &sp, total[a], true),
        )
    });
    let (lo, hi) = (ends[0].0.1 + ends[1].0.1, ends[0].1.1 + ends[1].1.1);
    let tau0: f64 = (0..nm)
        .map(|i| q[i][0] * fl[i][1] - q[i][1] * fl[i][0])
        .sum();
    let lam = if hi > lo {
        ((tau0 - lo) / (hi - lo)).clamp(0.0, 1.0)
    } else {
        0.5
    };
    let inside: Vec<[f64; 2]> = (0..nm)
        .map(|i| {
            [0, 1].map(|a| {
                let (least, most) = (&ends[a].0.0, &ends[a].1.0);
                sp[i] * (least[i] + lam * (most[i] - least[i]))
            })
        })
        .collect();
    // the most of the fit every box allows
    let mut most: f64 = 1.0;
    for i in 0..nm {
        for a in 0..2 {
            let (g0, d) = (inside[i][a], pfit[i][a] - inside[i][a]);
            if (g0 + d).abs() > sp[i] && d != 0.0 {
                let lim = (sp[i].copysign(d) - g0) / d;
                most = most.min(lim.max(0.0));
            }
        }
    }
    (
        (0..nm)
            .map(|i| [0, 1].map(|a| inside[i][a] + most * (pfit[i][a] - inside[i][a])))
            .collect(),
        false,
    )
}

/// The split's rigid fit (rung AI.8's attempt 2, `split_forces`): `f_i = s_i E_i x`,
/// `x = M^-1 sum E_j^T f_j`, `E_i = [I, q_i_perp]` (its first two columns alone without a
/// twist, `dim` 2, where it is `s_i / B` of the total), `M = sum s_i E_i^T E_i`; with its
/// exact columns, so that a stuck patch's step, a linear system, solves in one iteration to
/// float64's rounding (central differences there left 1e-10 of a force in the tote's
/// momentum row each step, a creep the energy walk reads).
struct Fit {
    q: Vec<[f64; 2]>,
    s: Vec<f64>,
    dim: usize,
    minv: [[f64; 3]; 3],
    x: [f64; 3],
}

impl Fit {
    fn of(q: &[[f64; 2]], s: &[f64], fl: &[[f64; 2]], twist: bool) -> Self {
        let dim = if twist { 3 } else { 2 };
        let mut fit = Fit {
            q: q.to_vec(),
            s: s.to_vec(),
            dim,
            minv: [[0.0; 3]; 3],
            x: [0.0; 3],
        };
        let mut mm = [[0.0; 3]; 3];
        for (i, &si) in s.iter().enumerate() {
            let t = fit.ete(i);
            for (row, trow) in mm.iter_mut().zip(&t) {
                for (m, tv) in row.iter_mut().zip(trow) {
                    *m += si * tv;
                }
            }
        }
        fit.minv = inverse(mm, dim);
        let mut g = [0.0; 3];
        for (j, f) in fl.iter().enumerate() {
            let e = fit.e(j);
            for (x, gx) in g.iter_mut().enumerate().take(dim) {
                *gx += e[0][x] * f[0] + e[1][x] * f[1];
            }
        }
        fit.x = fit.mv(&fit.minv, g);
        fit
    }

    /// `E_i`, its third column zero without a twist.
    fn e(&self, i: usize) -> [[f64; 3]; 2] {
        let t = if self.dim == 3 { 1.0 } else { 0.0 };
        [[1.0, 0.0, -t * self.q[i][1]], [0.0, 1.0, t * self.q[i][0]]]
    }

    /// `E_i^T E_i`.
    fn ete(&self, i: usize) -> [[f64; 3]; 3] {
        let e = self.e(i);
        [0, 1, 2].map(|x| [0, 1, 2].map(|y| e[0][x] * e[0][y] + e[1][x] * e[1][y]))
    }

    fn mv(&self, a: &[[f64; 3]; 3], v: [f64; 3]) -> [f64; 3] {
        [0, 1, 2].map(|x| (0..self.dim).map(|y| a[x][y] * v[y]).sum::<f64>())
    }

    /// `E_i v`.
    fn ev(&self, i: usize, v: [f64; 3]) -> [f64; 2] {
        let e = self.e(i);
        [0, 1].map(|a| (0..self.dim).map(|x| e[a][x] * v[x]).sum::<f64>())
    }

    /// Member i's share, `s_i E_i x`.
    fn at(&self, i: usize) -> [f64; 2] {
        let ex = self.ev(i, self.x);
        [self.s[i] * ex[0], self.s[i] * ex[1]]
    }

    /// `d f_i_a / d fl_j_b = s_i (E_i M^-1 E_j^T)_ab`.
    fn d_force(&self, i: usize, j: usize) -> [[f64; 2]; 2] {
        let ej = self.e(j);
        [0, 1].map(|a| {
            [0, 1].map(|b| {
                let col = self.mv(&self.minv, [ej[b][0], ej[b][1], ej[b][2]]);
                self.s[i] * self.ev(i, col)[a]
            })
        })
    }

    /// `d f_i / d s_m = delta_im E_i x + s_i E_i dx`, `dx = -M^-1 E_m^T E_m x`.
    fn d_bound(&self, i: usize, m: usize) -> [f64; 2] {
        let dx = self.mv(&self.minv, self.mv(&self.ete(m), self.x));
        let (ex, edx) = (self.ev(i, self.x), self.ev(i, dx));
        let own = if i == m { 1.0 } else { 0.0 };
        [0, 1].map(|a| own * ex[a] - self.s[i] * edx[a])
    }
}

/// The length of a vector of the plane.
fn norm2(v: [f64; 2]) -> f64 {
    v[0].hypot(v[1])
}

/// The inverse of the leading `dim` by `dim` block of `m` (rung AI.8's attempt 2: the
/// split's fit, `dim` 2 or 3), by Gauss-Jordan elimination with partial pivoting; a pivot
/// under `1e-12` of the block's largest entry leaves its column out (zero in the inverse):
/// a patch whose bound one member carries alone (the others lifted, `s_i = 0`) has no twist
/// the fit can place, and its rows read the members' forces alone there.
fn inverse(m: [[f64; 3]; 3], dim: usize) -> [[f64; 3]; 3] {
    let mut a = m;
    let mut inv = [[0.0; 3]; 3];
    for (i, row) in inv.iter_mut().enumerate().take(dim) {
        row[i] = 1.0;
    }
    let big = (0..dim)
        .flat_map(|x| (0..dim).map(move |y| (x, y)))
        .map(|(x, y)| m[x][y].abs())
        .fold(0.0, f64::max);
    let mut used = [false; 3];
    let mut piv = [usize::MAX; 3];
    for col in 0..dim {
        let Some(pr) = (0..dim)
            .filter(|&x| !used[x])
            .max_by(|&x, &y| a[x][col].abs().total_cmp(&a[y][col].abs()))
        else {
            break;
        };
        if a[pr][col].abs() <= 1e-12 * big {
            continue;
        }
        used[pr] = true;
        piv[col] = pr;
        let d = a[pr][col];
        for y in 0..dim {
            a[pr][y] /= d;
            inv[pr][y] /= d;
        }
        for x in (0..dim).filter(|&x| x != pr) {
            let f = a[x][col];
            if f != 0.0 {
                for y in 0..dim {
                    a[x][y] -= f * a[pr][y];
                    inv[x][y] -= f * inv[pr][y];
                }
            }
        }
    }
    // row piv[col] of the reduced system holds the inverse's row col
    let mut out = [[0.0; 3]; 3];
    for col in 0..dim {
        if piv[col] != usize::MAX {
            out[col] = inv[piv[col]];
        }
    }
    out
}

/// Whether `c` lies within `margin` of the convex hull of `pts` (2-D): a point, a segment or
/// a polygon, as the points span.
fn in_hull(pts: &[[f64; 2]], c: [f64; 2], margin: f64) -> bool {
    let mut hull: Vec<[f64; 2]> = pts.to_vec();
    hull.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    hull.dedup_by(|a, b| (a[0] - b[0]).hypot(a[1] - b[1]) <= margin);
    let crs = |o: [f64; 2], a: [f64; 2], b: [f64; 2]| {
        (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
    };
    // Andrew's monotone chain
    let mut lower: Vec<[f64; 2]> = Vec::new();
    for &q in &hull {
        while lower.len() >= 2 && crs(lower[lower.len() - 2], lower[lower.len() - 1], q) <= 0.0 {
            lower.pop();
        }
        lower.push(q);
    }
    let mut upper: Vec<[f64; 2]> = Vec::new();
    for &q in hull.iter().rev() {
        while upper.len() >= 2 && crs(upper[upper.len() - 2], upper[upper.len() - 1], q) <= 0.0 {
            upper.pop();
        }
        upper.push(q);
    }
    lower.pop();
    upper.pop();
    lower.extend(upper);
    let poly = lower;
    let seg_dist = |a: [f64; 2], b: [f64; 2]| {
        let ab = [b[0] - a[0], b[1] - a[1]];
        let ac = [c[0] - a[0], c[1] - a[1]];
        let l2 = ab[0] * ab[0] + ab[1] * ab[1];
        let t = if l2 > 0.0 {
            ((ac[0] * ab[0] + ac[1] * ab[1]) / l2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        (ac[0] - t * ab[0]).hypot(ac[1] - t * ab[1])
    };
    match poly.len() {
        0 => true,
        1 => seg_dist(poly[0], poly[0]) <= margin,
        2 => seg_dist(poly[0], poly[1]) <= margin,
        k => {
            let inside = (0..k).all(|i| crs(poly[i], poly[(i + 1) % k], c) >= 0.0);
            inside || (0..k).any(|i| seg_dist(poly[i], poly[(i + 1) % k]) <= margin)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use involve_geom::num::scale;

    /// GitHub #29's full scene re-cut (rung AM.12): the ladder's `contact_handover_hinged`, a can
    /// rolled from a fixed shelf onto a trap door's plate hinged under it.
    const HINGED: &str =
        include_str!("../../../../tests/ladders/contact_handover_hinged/scene.json");

    /// The hinged handover run through the solver with its plate's point moved along its
    /// normal by `raise` (m), each committed step's two normal forces (shelf, trap), whether a
    /// contact was kept let go at a crossing (`Solver::keep_handed`), and the run's counters.
    fn hinged(raise: f64) -> (Vec<[f64; 2]>, bool, Vec<f64>, super::super::Counters) {
        let mut sc = involve_scene::Scene::parse(HINGED, None).unwrap();
        let trap = sc.bodies.iter_mut().find(|b| b.name == "Trap").unwrap();
        let g = &mut trap.guides[0];
        let n = match &g.shape {
            involve_scene::guides::Shape::Rectangle { normal, .. } => *normal,
            other => panic!("{other:?}"),
        };
        g.point = involve_geom::num::add(g.point, scale(raise, n));
        let prep = crate::run::prepare(&sc, None, None).unwrap();
        let (mut loads, mut kept) = (Vec::new(), false);
        let r = prep.run(&mut |_: &Solver, _: bool| {}, &mut |s: &Solver| {
            loads.push([s.lk[0], s.lk[1]]);
            kept |= s.handed.iter().any(|d| d.is_finite());
            None
        });
        assert!(r.error.is_none(), "{:?}", r.error);
        (loads, kept, r.solver.handed.clone(), r.solver.counters)
    }

    /// Rung AM.12: the hinged door's plate laid flush with the shelf.  Over the overlap the
    /// shelf carries the can alone (the door held open), and the load moves in one step: the
    /// step after which the door carries is the first after which the shelf carries nothing,
    /// with no step that loads both and no least-norm direction anywhere; the shelf's corner
    /// clears as the can rolls on, so nothing is kept let go.
    #[test]
    fn a_patch_handed_to_a_hinged_door_moves_its_load_in_one_step() {
        let (loads, kept, _, c) = hinged(0.0);
        let tol = 1e-8;
        let both = loads.iter().filter(|l| l[0] > tol && l[1] > tol).count();
        let first = |i: usize| loads.iter().position(|l| l[i] > tol).unwrap();
        let shelf_off = loads
            .iter()
            .skip(first(0))
            .position(|l| l[0] <= tol)
            .unwrap()
            + first(0);
        println!(
            "{} steps: the shelf off and the door on at steps {shelf_off} and {}; {both} with \
             both loaded; {} least-norm, {} patch re-solves",
            loads.len(),
            first(1),
            c.least_norm,
            c.patch_releases
        );
        assert_eq!(both, 0);
        assert_eq!(first(1), shelf_off);
        assert_eq!(c.least_norm, 0);
        assert!(!kept, "the shelf's corner kept let go on a flush plate");
    }

    /// Rung AM.12: the door's plate laid half `PATCH_POINT` under the shelf's plane, within the
    /// coplanar tolerance.  The can drops that far as the shelf lets it go, the shelf's corner
    /// standing in it until its roll lifts it clear: the shelf is kept let go for those steps
    /// (`Solver::keep_handed`), while the door turns under its new load past the parallel
    /// tolerance, and nothing is kept at the end; the run goes through.
    #[test]
    fn a_patch_handed_down_to_a_door_keeps_the_shelf_let_go_until_its_corner_clears() {
        let (_, kept, end, _) = hinged(-0.5 * PATCH_POINT);
        assert!(kept, "the shelf was never kept let go");
        assert!(end.iter().all(|d| d.is_nan()), "{end:?}");
    }

    fn unit(v: V3) -> V3 {
        scale(1.0 / norm(v), v)
    }

    #[test]
    fn four_coplanar_pads_have_a_mean_two_tilts_and_one_null_mode() {
        let p = [
            [0.027, 0.027, 0.0],
            [-0.027, 0.027, 0.0],
            [-0.027, -0.027, 0.0],
            [0.027, -0.027, 0.0],
        ];
        let (m, held) = modes(&p, [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]);
        assert_eq!(held, 3);
        assert_eq!(m.len(), 4);
        for a in 0..4 {
            for b in 0..4 {
                let d: f64 = m[a].iter().zip(&m[b]).map(|(x, y)| x * y).sum();
                let want = if a == b { 1.0 } else { 0.0 };
                assert!((d - want).abs() < 1e-12, "modes {a} {b}: {d}");
            }
        }
        // the null mode is the diagonal's alternation: +-1/2 each
        assert!(m[3].iter().all(|x| (x.abs() - 0.5).abs() < 1e-12));
    }

    #[test]
    fn two_members_at_one_point_have_the_mean_and_one_null_mode() {
        let p = [[0.0, 0.0, 0.15], [0.0, 0.0, 0.15 + 1e-17]];
        let (m, held) = modes(&p, [unit([1.0, 0.0, -0.15]), [0.0, 1.0, 0.0]]);
        assert_eq!((held, m.len()), (1, 2));
    }

    #[test]
    fn the_hull_holds_its_corners_and_its_inside_and_refuses_past_its_margin() {
        let sq = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        assert!(in_hull(&sq, [0.5, 0.5], 1e-6));
        assert!(in_hull(&sq, [1.0, 1.0], 1e-6));
        assert!(in_hull(&sq, [1.0 + 5e-7, 0.5], 1e-6));
        assert!(!in_hull(&sq, [1.0 + 2e-6, 0.5], 1e-6));
        let seg = [[0.0, 0.0], [1.0, 0.0]];
        assert!(in_hull(&seg, [0.5, 0.0], 1e-6));
        assert!(!in_hull(&seg, [0.5, 1e-3], 1e-6));
    }

    /// Four pads at the corners of a 54 mm square, from the first (#23's tote's), and the
    /// split's moment about the first.
    const SQUARE: [[f64; 2]; 4] = [[0.0, 0.0], [-0.054, 0.0], [-0.054, -0.054], [0.0, -0.054]];

    fn moment(q: &[[f64; 2]], f: &[[f64; 2]]) -> f64 {
        q.iter()
            .zip(f)
            .map(|(p, x)| p[0] * x[1] - p[1] * x[0])
            .sum()
    }

    fn total(f: &[[f64; 2]]) -> [f64; 2] {
        [0, 1].map(|a| f.iter().map(|x| x[a]).sum::<f64>())
    }

    /// Rung AI.8's attempt 2, the verifier's first defect: pads of unequal mu (0.1 and 0.4,
    /// each carrying 0.98 N) hold a pull of 0.7 N along x with no twist about their centre,
    /// within the members' boxes (the high-mu pads' forces across x take the moment the
    /// low-mu pads leave), and the split keeps every pad within its own `mu lam` on each axis
    /// with the members' total and moment; split by the loads (attempt 1's) the low-mu pads
    /// carried 0.175 N against their 0.098 N.
    #[test]
    fn the_split_keeps_every_member_in_its_box_where_the_mu_differ() {
        let s = [0.098, 0.098, 0.392, 0.392];
        // the whole pull on the lead, its moment about the square's centre nil
        let mut fl = vec![[0.0; 2]; 4];
        fl[0] = [0.7, 0.0];
        // the same total at the centre: its moment about the lead `c x F`, put in as two
        // opposite forces along y at the lead and its neighbour (-0.054 m along x)
        let c = [-0.027, -0.027];
        let m_lead = c[0] * 0.0 - c[1] * 0.7;
        fl[1] = [0.0, m_lead / -0.054];
        fl[0][1] -= fl[1][1];
        let (sp, fitted) = split_forces(&SQUARE, &s, &fl, true);
        assert!(!fitted, "the rigid fit leaves a box: {sp:?}");
        for (i, f) in sp.iter().enumerate() {
            for x in f {
                assert!(
                    x.abs() <= s[i] * (1.0 + 1e-12),
                    "pad {i}: {f:?} over {}",
                    s[i]
                );
            }
        }
        let (t0, t1) = (total(&fl), total(&sp));
        assert!((t0[0] - t1[0]).abs() < 1e-12 && (t0[1] - t1[1]).abs() < 1e-12);
        assert!((moment(&SQUARE, &fl) - moment(&SQUARE, &sp)).abs() < 1e-12);
    }

    /// With equal mu the split of a pull is each member's share of the load, the split by the
    /// members' bounds attempt 1 wrote as the loads' (so no ladder value moves).
    #[test]
    fn equal_mu_splits_a_pull_by_the_loads() {
        let loads = [1.0, 0.9, 0.8, 1.1];
        let s: Vec<f64> = loads.iter().map(|l| 0.25 * l).collect();
        let fit = Fit::of(
            &SQUARE,
            &s,
            &[[0.3, -0.1], [0.0; 2], [0.0; 2], [0.0; 2]],
            false,
        );
        for (i, l) in loads.iter().enumerate() {
            let want = [0.3 * l / 3.8, -0.1 * l / 3.8];
            let got = fit.at(i);
            assert!((got[0] - want[0]).abs() < 1e-15 && (got[1] - want[1]).abs() < 1e-15);
        }
    }

    /// The twist's range is the box law's: at no pull, four equal pads at one radius `a sqrt 2`
    /// turn against `sum s (|x| + |y|)` about their centre, `4 s 2 a`; a pull at the pair's
    /// bound along x leaves no twist the members' x forces can give, only what their y forces
    /// can, `4 s a` about the centre.
    #[test]
    fn the_twist_range_is_the_box_laws() {
        let (s, a) = (0.245, 0.027);
        let sp = [s; 4];
        let (lo, hi) = twist_range(&SQUARE, &sp, [0.0, 0.0]);
        // about the lead; at no pull the same about the centre
        assert!((hi - 8.0 * s * a).abs() < 1e-15 && (lo + 8.0 * s * a).abs() < 1e-15);
        let f = [4.0 * s, 0.0];
        let (lo, hi) = twist_range(&SQUARE, &sp, f);
        // the pull's moment about the lead, moved to the centre
        let shift = -a * f[1] + a * f[0];
        assert!((hi - shift - 4.0 * s * a).abs() < 1e-15, "{hi} {shift}");
        assert!((lo - shift + 4.0 * s * a).abs() < 1e-15, "{lo} {shift}");
    }

    /// The rigid fit's columns are its central difference, on the members' forces and on their
    /// bounds, with a twist and without.
    #[test]
    fn the_fits_columns_are_its_central_difference() {
        let s = [0.2, 0.15, 0.3, 0.25];
        let fl = [[0.01, 0.02], [-0.03, 0.005], [0.0, -0.01], [0.02, 0.01]];
        for twist in [true, false] {
            let fit = Fit::of(&SQUARE, &s, &fl, twist);
            let d = 1e-6;
            for j in 0..4 {
                for b in 0..2 {
                    let (mut up, mut dn) = (fl, fl);
                    up[j][b] += d;
                    dn[j][b] -= d;
                    let (u, w) = (
                        Fit::of(&SQUARE, &s, &up, twist),
                        Fit::of(&SQUARE, &s, &dn, twist),
                    );
                    for i in 0..4 {
                        for a in 0..2 {
                            let fd = (u.at(i)[a] - w.at(i)[a]) / (2.0 * d);
                            let an = fit.d_force(i, j)[a][b];
                            assert!(
                                (fd - an).abs() < 1e-8,
                                "{twist} f {i} {a} {j} {b}: {fd} {an}"
                            );
                        }
                    }
                }
                let (mut up, mut dn) = (s, s);
                up[j] += d;
                dn[j] -= d;
                let (u, w) = (
                    Fit::of(&SQUARE, &up, &fl, twist),
                    Fit::of(&SQUARE, &dn, &fl, twist),
                );
                for i in 0..4 {
                    for a in 0..2 {
                        let fd = (u.at(i)[a] - w.at(i)[a]) / (2.0 * d);
                        let an = fit.d_bound(i, j)[a];
                        assert!((fd - an).abs() < 1e-8, "{twist} s {i} {a} {j}: {fd} {an}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_parallel_tolerance_is_the_held_gap_over_the_reach() {
        assert!((patch_parallel(0.0) - GAP_HOLD / STOP_PAST).abs() < 1e-30);
        assert!((patch_parallel(0.05) - GAP_HOLD / 0.05).abs() < 1e-30);
    }
}
