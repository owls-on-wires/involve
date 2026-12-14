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
//! Its friction is **one pair at the load's centre**: the lead member's two rows the box (or
//! the regularized fallback's smooth law) on the pair's total in the lead's frame, its bound
//! `sum mu_i lk_i`, its rate the slip at the step start's centre (each member's slip row
//! weighted by its share of the start's load, the centroid where the patch carried nothing);
//! every other member's two rows its share of the step's own load times the total, so a
//! slipping member's force is its own `mu lk_i`.  No torsional friction: a patch turns freely
//! about its normal (a documented limit, `docs/model.md`).
//!
//! A contact past its face's border whose patch is over another contact's coplanar face on
//! the same pair is held open for the step (`Solver::border_releases`, [`handed_over`]): its
//! gap is never under the other's.  After a step (`Solver::solve_shaped`) a patch is kept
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
    /// Each member's share of the step start's load (sum 1), where the pair's rate is read.
    pub(super) w: Vec<f64>,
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
/// the same guide of the same body (a's patch), on one body pair (a fixed body the world),
/// their two faces in one plane (normals parallel within [`patch_parallel`] at
/// [`PATCH_POINT`], the planes within [`PATCH_POINT`]).  Where k's patch is past its face's
/// border and inside l's, the step holds k open (`Solver::border_releases`); where both are
/// inside, the two are one patch.  What the design check reads to leave such a handover
/// unwarned (`involve_design`'s handover rule).
#[must_use]
pub fn handed_over(md: &Model, k: usize, l: usize, poses: &[involve_geom::pose::Pose]) -> bool {
    let (ck, cl) = (&md.contacts[k], &md.contacts[l]);
    let plane = |c: &crate::model::Contact| match c.pb.at(&poses[c.b]) {
        involve_geom::contact::Surface::Rect { o, n, .. }
        | involve_geom::contact::Surface::Annulus { o, n, .. } => Some((o, n)),
        involve_geom::contact::Surface::Bore { .. } => None,
    };
    let (Some((ok, nk)), Some((ol, nl))) = (plane(ck), plane(cl)) else {
        return false;
    };
    k != l
        && ck.a == cl.a
        && ck.pa == cl.pa
        && pair_key(md, k) == pair_key(md, l)
        && norm(cross(nk, nl)) <= patch_parallel(PATCH_POINT)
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
    /// body on the same pair, is inside the extent of another contact's face lying in the same
    /// plane (normals parallel within [`patch_parallel`] at [`PATCH_POINT`], the planes within
    /// [`PATCH_POINT`]: the design check's `COPLANAR_ANGLE` and `COPLANAR_OFFSET`, the same
    /// two numbers).  Its gap is never under the other's less the planes' offset (a patch's
    /// distance to a point of a plane is at least its height over the plane), so the other
    /// face holds the patch and the border's corner adds no row: holding it open drops no
    /// constraint, and where its face lies above the other's by more than `GAP_HOLD` at the
    /// step's end, the step is solved again without it (`Solver::holds`).  #29's can, handed
    /// from a shelf to a coplanar plate, meets the plate's back border by grazing with a row
    /// all but parallel to the shelf's; open, the shelf carries it until the band is over the
    /// plate, where the two are one patch.
    pub(super) fn border_releases(&self) -> Vec<usize> {
        let md = &self.model;
        let ck = &self.last.ck;
        if ck.len() != md.contacts.len() {
            return Vec::new();
        }
        let poses = &self.last.joints.poses;
        (0..ck.len())
            .filter(|&k| {
                let c = &ck[k];
                !c.open
                    && !c.gap.inside
                    && c.gap.g.is_finite()
                    && (0..ck.len()).any(|l| {
                        let d = &ck[l];
                        !d.open
                            && d.gap.inside
                            && d.gap.g.is_finite()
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
            let loads: Vec<f64> = members
                .iter()
                .map(|&m| self.lk.get(m).copied().unwrap_or(0.0))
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
            let patch = Patch {
                members,
                modes,
                held,
                w,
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
        p.modes[..p.held]
            .iter()
            .map(|phi| {
                gam_row((&mt, &groups), h, free, |q| {
                    p.members
                        .iter()
                        .zip(phi)
                        .map(|(&m, &w)| w * jrow(m)[q])
                        .sum()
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
    /// rows, every other member's its share of it; the box, or the regularized fallback's
    /// smooth law where `soft` gives its transition velocity.  `(kb, nk)` the contact block's
    /// first row and its contact count, `xk` its normal then friction forces.
    #[expect(
        clippy::too_many_lines,
        reason = "the pair's three branches (open, box, smooth) and the shares' rows in one place, as `contact_friction_rows` holds a contact's"
    )]
    #[expect(
        clippy::many_single_char_names,
        reason = "the symbols of the derivation it implements, as `contact_friction_rows`'s (r, h, c, k, p)"
    )]
    pub(super) fn patch_friction_rows(
        &self,
        p: &Patch,
        (ev, free, h, soft): (&Eval, &[usize], f64, Option<f64>),
        (kb, nk, xk, engaged): (usize, usize, &[f64], bool),
        (r, jm): (&mut [f64], &mut [f64]),
        sig: Option<&mut Vec<u8>>,
    ) {
        let n = r.len();
        let m = &self.model.m;
        let (lk, fk) = xk.split_at(nk);
        let lead = &ev.ck[p.members[0]];
        let mu: Vec<f64> = p.members.iter().map(|&k| ev.ck[k].mu).collect();
        let bound: f64 = p.members.iter().zip(&mu).map(|(&k, &u)| u * lk[k]).sum();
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
        let row_of = |i: usize, a: usize| kb + nk + 2 * p.members[i] + a;
        let col_f = |i: usize, b: usize| kb + nk + 2 * p.members[i] + b;
        // the pair's total in the lead's frame
        let total = [0, 1].map(|a| {
            (0..p.members.len())
                .map(|i| {
                    (0..2)
                        .map(|b| c[i][a][b] * fk[2 * p.members[i] + b])
                        .sum::<f64>()
                })
                .sum::<f64>()
        });
        let mut sig = sig;
        if !engaged || bound <= 0.0 {
            for i in 0..p.members.len() {
                for a in 0..2 {
                    let row = row_of(i, a);
                    r[row] = fk[2 * p.members[i] + a];
                    jm[row * n + row] = 1.0;
                    if let Some(s) = sig.as_deref_mut() {
                        s.push(3);
                    }
                }
            }
            return;
        }
        // the rate at the load's centre along the lead's tangents: the shares' combination of
        // each member's slip rows at its drawn point, in the lead's frame
        let nq = lead.j.len();
        let jc: [Vec<f64>; 2] = [0, 1].map(|a| {
            let mut row = vec![0.0; nq];
            for (i, &k) in p.members.iter().enumerate() {
                for (cb, jt) in c[i][a].iter().zip(&ev.ck[k].jt) {
                    let wc = p.w[i] * cb;
                    for (x, &y) in row.iter_mut().zip(jt) {
                        *x += wc * y;
                    }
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
        let vr = [0, 1].map(|a| (0..nq).map(|i| jc[a][i] * ev.v1[i]).sum::<f64>());
        // the total's columns on each member's forces
        let total_cols = |row: usize, a: usize, by: f64, jm: &mut [f64]| {
            for i in 0..p.members.len() {
                for b in 0..2 {
                    jm[row * n + col_f(i, b)] += by * c[i][a][b];
                }
            }
        };
        if let Some(vt) = soft {
            // the smooth law on the pair (`Solver::soft_contact_pair`'s form)
            let live = [0, 1].map(|a| !null[a]);
            let s2 = (0..2)
                .filter(|&a| live[a])
                .fold(vt * vt, |s, a| s + vr[a] * vr[a]);
            let s = s2.sqrt();
            for a in 0..2 {
                let row = row_of(0, a);
                r[row] = total[a];
                total_cols(row, a, 1.0, jm);
                if live[a] {
                    r[row] += bound * vr[a] / s;
                    for (&k, &u) in p.members.iter().zip(&mu) {
                        jm[row * n + kb + k] += u * vr[a] / s;
                    }
                    for b in (0..2).filter(|&b| live[b]) {
                        let d =
                            bound * (f64::from(u8::from(a == b)) / s - vr[a] * vr[b] / (s2 * s));
                        for (x, &fi) in free.iter().enumerate() {
                            jm[row * n + x] += d * jc[b][fi];
                        }
                    }
                }
                if let Some(sg) = sig.as_deref_mut() {
                    sg.push(0);
                }
            }
        } else {
            for a in 0..2 {
                let row = row_of(0, a);
                let inv: f64 = free
                    .iter()
                    .map(|&fi| jc[a][fi] * jc[a][fi] / m[fi].max(1e-12))
                    .sum();
                let kf = if inv > 0.0 { 1.0 / (inv * h) } else { 0.0 };
                let tr = total[a] - kf * vr[a];
                if null[a] {
                    r[row] = total[a];
                    total_cols(row, a, 1.0, jm);
                } else if tr.abs() <= bound {
                    r[row] = kf * vr[a];
                    for (x, &fi) in free.iter().enumerate() {
                        jm[row * n + x] = kf * jc[a][fi];
                    }
                } else {
                    let sgn = 1.0f64.copysign(tr);
                    r[row] = total[a] - sgn * bound;
                    total_cols(row, a, 1.0, jm);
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
        }
        // every other member: its share of the pair, f_i (in the lead's frame) = (lk_i / N) F,
        // its share of the step's own load, so a slipping member's force is its own mu lk_i (the
        // pair at its bound); with its columns on the forces (lk_i / N's on each lk: 1 / N on
        // its own less lk_i / N^2 on every member's)
        let carried: f64 = p.members.iter().map(|&k| lk[k]).sum();
        for i in 1..p.members.len() {
            let li = lk[p.members[i]];
            // the step start's share where the iterate's members carry nothing between them
            let share = if carried > 0.0 { li / carried } else { p.w[i] };
            for a in 0..2 {
                let row = row_of(i, a);
                let own: f64 = (0..2).map(|b| c[i][a][b] * fk[2 * p.members[i] + b]).sum();
                r[row] = own - share * total[a];
                for b in 0..2 {
                    jm[row * n + col_f(i, b)] += c[i][a][b];
                }
                total_cols(row, a, -share, jm);
                for &k in p.members.iter().filter(|_| carried > 0.0) {
                    let d =
                        f64::from(u8::from(k == p.members[i])) / carried - li / (carried * carried);
                    jm[row * n + kb + k] -= total[a] * d;
                }
                if let Some(sg) = sig.as_deref_mut() {
                    sg.push(0);
                }
            }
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
        self.released = self.border_releases();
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
            self.released.extend(ks);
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
    /// part the other face holds), and the patches as `Solver::patch_holds` reads them;
    /// `again` (the step already solved again with members released) reads a member carried
    /// past its border now as a patch that did not hold.
    pub(super) fn holds(&self, ev: &Eval, again: bool) -> Held {
        if self
            .released
            .iter()
            .any(|&k| ev.ck[k].gap.g.is_nan() || ev.ck[k].gap.g < -GAP_HOLD)
        {
            return Held::No;
        }
        match self.patch_holds(ev) {
            Held::Release(_) if again => Held::No,
            held => held,
        }
    }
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

    #[test]
    fn the_parallel_tolerance_is_the_held_gap_over_the_reach() {
        assert!((patch_parallel(0.0) - GAP_HOLD / STOP_PAST).abs() < 1e-30);
        assert!((patch_parallel(0.05) - GAP_HOLD / 0.05).abs() < 1e-30);
    }
}
