//! The closed loops in the design check (rung W.5, goal-v1.13.0's item 2's
//! design half and item 5's design check): the stroke closes each loop at
//! every pose ([`Closer`], called from [`crate::stroke`]), and two classes
//! judge what the closure found ([`check`]):
//!
//! - **`pin`** (REFUSE): a pin's two points (a slot's point and its line)
//!   left more than `eps_p` (`PIN_GAP`'s top, the scene's own precision for
//!   a pin drawn closed, the owner's ruling 4 (a)) apart at a pose the
//!   drives give, or on the way to it: the drives over-constrain the loop
//!   (two joints of a one-joint linkage driven by tables that disagree) or
//!   drive it past its reach (a toggle pushed past straight).  Its region
//!   `pin NAME` or `slot NAME`, at the first pose found.  And since rung
//!   AJ.10 (1.23.1, GitHub #25) a WARN for one laid open within `eps_p`
//!   (over `GAP_HOLD`) at the run's start beside a law laid at gap 0 on a
//!   joint of the loop: the first step's closing displacement is one the
//!   held law must open or push through.  Region `pin NAME: law LAW`.
//! - **`singular`** (WARN): the first pose where a loop's rows, the columns
//!   of the coordinates a drive gives there removed, have a scaled least
//!   singular value under `sigma_s` = sqrt(`eps_p` / L) (the owner's
//!   rulings 2 (a) and 3 (a), W.0-derive's sections 8 and 9): a dead point
//!   of the loop as those drives move it (the toggle at straight), where
//!   the drive no longer determines the other joints and a run takes
//!   least-norm steps (`loop_singular`).  Its region `loop PINS: COORDS`,
//!   naming the loop's pins and slots and the driven coordinates.  And
//!   since rung AJ.8 (1.23.1, GitHub #22) the lay within that bound of a
//!   dead point with friction on the loop: a coordinate a friction row
//!   holds removed beside the driven ones, the rows' least singular value
//!   under `sigma_s` times their largest ([`ratio_held`]), region `loop
//!   PINS: friction of ELEMENT`.
//!
//! **The loops as the run watches them.**  A loop here is rung W.4's
//! `LoopSet`: the pins and slots joined by a coordinate either one's rows
//! read, its span L (the largest distance at the scene's pose from a joint
//! of its coordinates to a loop's point `x_a`, at least `eps_p`), its
//! columns scaled (a hinge's by 1 / L, a slide's by 1) and its bound
//! [`involve_tendon::loops::singular_bound`].  The tendon crate keeps the
//! set's builder private, so [`sets`] makes them the same way, and a test
//! holds the two equal (span, bound and the least singular value against
//! `LoopWatch::sigmas`).  What differs: the stroke holds a table handed to
//! its motor at the table's last value, so a coordinate with a drive is
//! removed at every pose, where the run frees it once released.
//!
//! **The closure** (Nikravesh's and Haug's kinematic analysis: the drivers
//! fix some coordinates, Newton-Raphson finds the dependent ones from the
//! last instant's solution; notes.md): at each sub-step the prescribed
//! coordinates are where their drives put them, and Newton on the rows of
//! every loop a drive moves, over that loop's unprescribed coordinates,
//! moves those from where the last sub-step left them.  Each direction is
//! the solver's own (`involve_tendon::linalg::newton_dir`: LU, else the
//! least-norm solve where singular), the rows-by-free-columns block padded
//! square with zero rows or columns, so a loop with fewer free columns than
//! rows gets the least-squares closure, whose residual is the `pin` class's
//! gap.  Newton stops when the largest gap stops falling, after at most
//! `NEWTON_MAX` iterations.  A loop no drive's angle moves (a motor alone)
//! is held at rest, as the stroke holds a motor's joint, with the stroke's
//! note; the reader has it closed within `eps_p` there.
//!
//! **The least singular value** is one-sided Jacobi (Hestenes's) on the at
//! most 2 x `PINS` rows: the design crate has no SVD of its own, and the
//! method has high relative accuracy (Demmel and Veselic, 1992), so a
//! value near zero is resolved, not lost under the largest's roundoff.

use involve_geom::consts::{GAP_HOLD, NEWTON_MAX};
use involve_geom::num::{norm, sub};
use involve_geom::pose::Joint;
use involve_scene::validate::PIN_GAP;
use involve_tendon::Model;
use involve_tendon::linalg::newton_dir;
use involve_tendon::loops::{Closes, rows, singular_bound};

use crate::fallback::{self, Reach};
use crate::stroke::Stroke;
use crate::{Class, Finding, Findings, Level, mm};

/// A gap in millimetres to the nanometre: the pin's bound, `eps_p`, is a
/// micrometre, the last digit [`mm`] prints.
fn fine_mm(x: f64) -> String {
    format!("{:.6} mm", x * 1e3)
}

/// The most one-sided Jacobi sweeps: each sweep at least squares the
/// off-diagonal's relative size once the rows are near orthogonal
/// (quadratic convergence), so a matrix of at most 2 x `PINS` rows is
/// orthogonal to roundoff in under ten; the cap only ends a matrix that is
/// not finite.
const SWEEPS: usize = 64;

/// A loop as the run watches it (rung W.4's `LoopSet`; the module doc).
#[derive(Clone, Debug)]
pub struct LoopSet {
    /// Its loops' indices in `Model::loops` (pins first).
    pub loops: Vec<usize>,
    /// Its rows' indices in the stacked rows of every loop.
    pub rows: Vec<usize>,
    /// Its coordinates, in index order: (coordinate, its body, its
    /// column's scale: 1 / L a hinge's, 1 a slide's).
    pub cols: Vec<(usize, usize, f64)>,
    /// Its span L (m).
    pub span: f64,
    /// `sigma_s` = sqrt(`eps_p` / L).
    pub bound: f64,
    /// Whether a drive gives any of its coordinates (false: held at rest).
    pub driven: bool,
}

/// The coordinates a loop's rows read: every coordinate on either body's
/// chain, as (its index, its body), a body on both chains once.
fn coords(model: &Model, k: usize) -> Vec<(usize, usize)> {
    let lp = &model.loops[k];
    let tree = &model.tree;
    let mut out: Vec<(usize, usize)> = Vec::new();
    for &body in tree.chain(lp.a).iter().chain(tree.chain(lp.b)) {
        if let Some(i) = tree.frames()[body].dof
            && !out.iter().any(|&(j, _)| j == i)
        {
            out.push((i, body));
        }
    }
    out
}

/// The loops of `model` as the run watches them, made at the scene's pose
/// (q = 0), in the order of their first loop; `prescribed` says which
/// coordinates a drive gives.
#[must_use]
pub fn sets(model: &Model, prescribed: &[bool]) -> Vec<LoopSet> {
    let loops = &model.loops;
    if loops.is_empty() {
        return Vec::new();
    }
    let tree = &model.tree;
    let joints = tree.at(&vec![0.0; model.nq()]);
    let cs: Vec<Vec<(usize, usize)>> = (0..loops.len()).map(|k| coords(model, k)).collect();
    // a loop joins every earlier set it shares a coordinate with (a union by sweeping, the
    // loops being few)
    let mut set_of: Vec<usize> = (0..loops.len()).collect();
    for k in 0..loops.len() {
        for j in 0..k {
            if cs[k].iter().any(|c| cs[j].iter().any(|d| d.0 == c.0)) {
                let (from, to) = (set_of[k], set_of[j]);
                for s in &mut set_of {
                    if *s == from {
                        *s = to;
                    }
                }
            }
        }
    }
    let mut first_row = Vec::with_capacity(loops.len());
    let mut r = 0;
    for lp in loops {
        first_row.push(r);
        r += lp.rows();
    }
    let mut firsts = set_of.clone();
    firsts.sort_unstable();
    firsts.dedup();
    firsts
        .into_iter()
        .map(|s| {
            let members: Vec<usize> = (0..loops.len()).filter(|&k| set_of[k] == s).collect();
            let mut span = PIN_GAP.hi;
            let mut all: Vec<(usize, usize)> = Vec::new();
            let mut rs = Vec::new();
            for &k in &members {
                let xa = joints.poses[loops[k].a].point(loops[k].pa);
                for &(i, body) in &cs[k] {
                    let at = if joints.pivot.is_empty() {
                        tree.frames()[body].p0
                    } else {
                        joints.pivot[body]
                    };
                    span = span.max(norm(sub(xa, at)));
                    if !all.iter().any(|&(j, _)| j == i) {
                        all.push((i, body));
                    }
                }
                rs.extend(first_row[k]..first_row[k] + loops[k].rows());
            }
            all.sort_by_key(|c| c.0);
            let cols = all
                .iter()
                .map(|&(i, body)| {
                    let w = if tree.frames()[body].joint == Joint::Hinge {
                        1.0 / span
                    } else {
                        1.0
                    };
                    (i, body, w)
                })
                .collect::<Vec<_>>();
            LoopSet {
                driven: cols.iter().any(|c| prescribed[c.0]),
                loops: members,
                rows: rs,
                cols,
                span,
                bound: singular_bound(span),
            }
        })
        .collect()
}

/// The least singular value of the `m` x `n` row-major matrix `a`: 0 when
/// it has more rows than columns, infinite with no row (one-sided Jacobi on
/// its rows; the module doc).
#[must_use]
pub fn least_singular(a: &[f64], m: usize, n: usize) -> f64 {
    if m == 0 {
        return f64::INFINITY;
    }
    if m > n {
        return 0.0;
    }
    singular_values(a, m, n)
        .first()
        .copied()
        .unwrap_or(f64::INFINITY)
}

/// The `m` singular values of the `m` x `n` row-major matrix `a`, `m` no
/// more than `n`, least first (one-sided Jacobi on its rows, as
/// [`least_singular`]; rung AJ.8 reads the largest too, for the dead
/// point's ratio).  Empty with no row, and with more rows than columns
/// (whose least is 0, [`least_singular`]'s answer): Jacobi on the rows
/// finds the values only where they are at most as many as the columns.
#[must_use]
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the method it implements (a matrix, its sizes, its rows)"
)]
pub fn singular_values(a: &[f64], m: usize, n: usize) -> Vec<f64> {
    if m == 0 || m > n {
        return Vec::new();
    }
    let dot = |x: &[f64], y: &[f64]| x.iter().zip(y).map(|(p, q)| p * q).sum::<f64>();
    let mut v: Vec<Vec<f64>> = (0..m).map(|r| a[r * n..(r + 1) * n].to_vec()).collect();
    for _ in 0..SWEEPS {
        let mut turned = false;
        for p in 0..m {
            for q in p + 1..m {
                let (al, be, ga) = (dot(&v[p], &v[p]), dot(&v[q], &v[q]), dot(&v[p], &v[q]));
                if ga == 0.0 || ga.abs() <= f64::EPSILON * (al * be).sqrt() {
                    continue;
                }
                turned = true;
                // the rotation that makes rows p and q orthogonal: t the smaller root of t^2 +
                // 2 zeta t - 1 = 0
                let zeta = (be - al) / (2.0 * ga);
                let t = zeta.signum() / (zeta.abs() + zeta.hypot(1.0));
                let c = 1.0 / t.hypot(1.0);
                let s = c * t;
                let (head, tail) = v.split_at_mut(q);
                for (x, y) in head[p].iter_mut().zip(tail[0].iter_mut()) {
                    (*x, *y) = (c * *x - s * *y, s * *x + c * *y);
                }
            }
        }
        if !turned {
            break;
        }
    }
    let mut sv: Vec<f64> = v.iter().map(|x| dot(x, x).sqrt()).collect();
    sv.sort_by(f64::total_cmp);
    sv
}

/// A set's scaled least singular value at `q` over its coordinates no
/// drive gives (the `singular` class's measure), or None where it is not
/// judged: a set no drive moves (held at rest), or one with no free
/// column, or more rows than free columns (over-constrained: the `pin`
/// class's).
#[must_use]
pub fn sigma_free(model: &Model, set: &LoopSet, prescribed: &[bool], q: &[f64]) -> Option<f64> {
    let free: Vec<&(usize, usize, f64)> = set.cols.iter().filter(|c| !prescribed[c.0]).collect();
    if !set.driven || free.is_empty() || set.rows.len() > free.len() {
        return None;
    }
    let nq = model.nq();
    let (_, jac) = rows(&model.loops, &model.tree, &model.tree.at(q), nq);
    let n = free.len();
    let a: Vec<f64> = set
        .rows
        .iter()
        .flat_map(|&r| free.iter().map(move |c| (r, c)))
        .map(|(r, c)| jac[r * nq + c.0] * c.2)
        .collect();
    Some(least_singular(&a, set.rows.len(), n))
}

/// The stroke's closure of the loops (module doc): the rows and columns of
/// the loops a drive moves.
#[derive(Clone, Debug)]
pub struct Closer {
    /// The loops as watched.
    pub sets: Vec<LoopSet>,
    /// The rows Newton holds at zero: every row of a driven set.
    rows: Vec<usize>,
    /// The coordinates Newton moves: a driven set's unprescribed ones.
    free: Vec<usize>,
    /// Each loop's first row.
    first_row: Vec<usize>,
}

impl Closer {
    /// The closure of `model`'s loops; None for a model with none (the
    /// stroke then takes its path of before rung W.5, untouched).
    #[must_use]
    pub fn new(model: &Model, prescribed: &[bool]) -> Option<Closer> {
        if model.loops.is_empty() {
            return None;
        }
        let sets = sets(model, prescribed);
        let mut rs: Vec<usize> = Vec::new();
        let mut free: Vec<usize> = Vec::new();
        for s in sets.iter().filter(|s| s.driven) {
            rs.extend(&s.rows);
            free.extend(s.cols.iter().map(|c| c.0).filter(|&i| !prescribed[i]));
        }
        rs.sort_unstable();
        free.sort_unstable();
        let mut first_row = Vec::with_capacity(model.loops.len());
        let mut r = 0;
        for lp in &model.loops {
            first_row.push(r);
            r += lp.rows();
        }
        Some(Closer {
            sets,
            rows: rs,
            free,
            first_row,
        })
    }

    /// Whether coordinate i follows a loop a drive moves (so it is not
    /// held at rest, whatever its motor).
    #[must_use]
    pub fn follows(&self, i: usize) -> bool {
        self.free.contains(&i)
    }

    /// Each loop's gap at `q` (m): the norm of its rows' residuals, a pin's
    /// two, a slot's one.
    #[must_use]
    pub fn gaps(&self, model: &Model, q: &[f64]) -> Vec<f64> {
        let (phi, _) = rows(&model.loops, &model.tree, &model.tree.at(q), model.nq());
        self.gaps_of(model, &phi)
    }

    fn gaps_of(&self, model: &Model, phi: &[f64]) -> Vec<f64> {
        model
            .loops
            .iter()
            .zip(&self.first_row)
            .map(|(lp, &r)| {
                phi[r..r + lp.rows()]
                    .iter()
                    .map(|x| x * x)
                    .sum::<f64>()
                    .sqrt()
            })
            .collect()
    }

    /// The largest gap of a driven loop's rows in `phi`.
    fn worst(&self, model: &Model, phi: &[f64]) -> f64 {
        let gaps = self.gaps_of(model, phi);
        self.sets
            .iter()
            .filter(|s| s.driven)
            .flat_map(|s| s.loops.iter().map(|&k| gaps[k]))
            .fold(0.0, f64::max)
    }

    /// Newton on the driven loops' rows over their free coordinates from
    /// `q` (the module doc), `q` left at the best iterate: its largest
    /// driven gap (m).
    #[expect(
        clippy::neg_cmp_op_on_partial_ord,
        reason = "a negated comparison stops on a NaN gap too"
    )]
    #[expect(
        clippy::many_single_char_names,
        reason = "the symbols of Newton's method (q, its rows m, its free columns f, the padded n)"
    )]
    pub fn close(&self, model: &Model, q: &mut [f64]) -> f64 {
        let nq = model.nq();
        let (m, f) = (self.rows.len(), self.free.len());
        let n = m.max(f);
        let (mut phi, mut jac) = rows(&model.loops, &model.tree, &model.tree.at(q), nq);
        let mut gap = self.worst(model, &phi);
        if f == 0 {
            return gap;
        }
        for _ in 0..NEWTON_MAX {
            if gap == 0.0 {
                break;
            }
            // the block padded square: zero rows past m, zero columns past f
            let mut j = vec![0.0; n * n];
            let mut r = vec![0.0; n];
            for (a, &row) in self.rows.iter().enumerate() {
                r[a] = phi[row];
                for (c, &i) in self.free.iter().enumerate() {
                    j[a * n + c] = jac[row * nq + i];
                }
            }
            let Ok((dx, _)) = newton_dir(&j, &r) else {
                break;
            };
            let mut tried = q.to_vec();
            for (c, &i) in self.free.iter().enumerate() {
                tried[i] += dx[c];
            }
            let (p, jc) = rows(&model.loops, &model.tree, &model.tree.at(&tried), nq);
            let g = self.worst(model, &p);
            // the largest gap stopped falling (or is not finite): the best iterate stands
            if !(g < gap) {
                break;
            }
            q.copy_from_slice(&tried);
            (phi, jac, gap) = (p, jc, g);
        }
        gap
    }
}

/// The `pin` and `singular` classes (module doc) on the stroke's closed
/// poses: nothing for a scene with no pin or slot.
#[expect(
    clippy::neg_cmp_op_on_partial_ord,
    reason = "a negated comparison never warns on a NaN value"
)]
#[expect(
    clippy::too_many_lines,
    reason = "the two classes, each its finding's words"
)]
pub fn check(st: &Stroke, found: &mut Findings) {
    let model = &st.model;
    if model.loops.is_empty() {
        return;
    }
    let name = |i: usize| model.bodies[model.dofs[i]].name.as_str();
    for (k, pose) in st.poses.iter().enumerate() {
        let Some(gaps) = st.gaps.get(k) else { continue };
        for (lp, &gap) in model.loops.iter().zip(gaps) {
            // a NaN gap is no closure either
            if gap <= PIN_GAP.hi {
                continue;
            }
            let what = match lp.closes {
                Closes::Pin { .. } => "pin",
                Closes::Slot { .. } => "slot",
            };
            let way = if k == 0 {
                "at rest (or on the way to it from the scene's pose)".to_string()
            } else {
                format!(
                    "at the pose the drives give at t = {} s (or on the way to it from t = {} s)",
                    pose.t,
                    st.poses[k - 1].t
                )
            };
            found.add(
                Finding::new(
                    Level::Refuse,
                    Class::Pin,
                    format!("{what} {}", lp.name),
                    format!(
                        "{}: its points stay {} apart {way}, over eps_p = {} (the scene's \
                         precision for a pin drawn closed): the drives give the loop's joints a \
                         pose it cannot close, an over-constrained table or a drive past the \
                         loop's reach",
                        lp.at,
                        fine_mm(gap),
                        fine_mm(PIN_GAP.hi)
                    ),
                )
                .body(&model.bodies[lp.a].name)
                .at(pose.t)
                .adjust(
                    "drive one joint of the loop and let the others follow it, or keep the \
                     drives' tables within the poses the loop closes at"
                        .into(),
                ),
            );
        }
    }
    let Some(closer) = &st.closer else { return };
    for set in &closer.sets {
        let pins: Vec<&str> = set
            .loops
            .iter()
            .map(|&k| model.loops[k].name.as_str())
            .collect();
        let driven: Vec<&str> = set
            .cols
            .iter()
            .filter(|c| st.prescribed[c.0])
            .map(|c| name(c.0))
            .collect();
        for pose in &st.poses {
            let Some(sigma) = sigma_free(model, set, &st.prescribed, &pose.q) else {
                continue;
            };
            if !(sigma < set.bound) {
                continue;
            }
            found.add(
                Finding::new(
                    Level::Warn,
                    Class::Singular,
                    format!("loop {}: {}", pins.join(", "), driven.join(", ")),
                    format!(
                        "the loop of {} is at a dead point as {} drive{} it at t = {} s: its \
                         rows over the other joints, the driven column{} removed, have a least \
                         singular value of {sigma:.3e} (hinge columns over its span L = {}), \
                         under sqrt(eps_p / L) = {:.3e}; there the drive no longer moves the \
                         other joints, and a run near it takes least-norm steps (loop_singular)",
                        pins.join(", "),
                        driven.join(" and "),
                        if driven.len() == 1 { "s" } else { "" },
                        pose.t,
                        if driven.len() == 1 { "" } else { "s" },
                        mm(set.span),
                        set.bound
                    ),
                )
                .body(name(
                    set.cols
                        .iter()
                        .find(|c| st.prescribed[c.0])
                        .map_or(set.cols[0].0, |c| c.0),
                ))
                .at(pose.t)
                .adjust(
                    "stop the drive short of the dead point, or drive another joint of the loop \
                     through it"
                        .into(),
                ),
            );
            // the first pose only: the region keeps its first finding
            break;
        }
    }
    dead_with_friction(st, &closer.sets, found);
    laid_open_beside_a_law(st, closer, found);
}

/// A pin open beside a law held at gap 0 at the run's start (rung AJ.10,
/// 1.23.1, GitHub #25's pin side, triage 0029; the `pin` class, a WARN):
/// at the run's start (the scene's pose, each drive at its value at
/// t = 0), a pin or slot whose gap is over `GAP_HOLD` on a loop with a
/// coordinate that a law at gap 0 there (its gap `s (q_b - f(q_a))`
/// within `GAP_HOLD`, as the step holds a closed law) reads. The run's
/// first step closes the pin through the loop's rows, a fixed displacement
/// whatever the step, so the law, held where it was, takes it as a position
/// its rows cannot meet: its residual grows as one over the step squared,
/// and #25's minimal (5e-8 m open, `newton_tol` 1e-10) stops 14 us in
/// after a spurious `law_open`. Two causes, told apart by the gap at the
/// lay (every coordinate at 0, the pose the reader judges `PIN_GAP` at):
///
/// - laid open: the lay's gap is over `GAP_HOLD`, so within `eps_p` (the
///   reader refuses past it); the way round is to lay the loop closed;
/// - opened by a drive: the lay is closed and a drive's value at t = 0 is
///   not its lay's 0 (attempt 2, the verifier's probe: #25's closed twin
///   with the Key's drive at 0.002 rad at t = 0, 0.128 mm open, stops
///   0.6 ms in); the reason names each such drive and its value, and the
///   way round is to start it at 0 or lay the scene at its start pose.
///
/// The gap is judged against `GAP_HOLD` and not a fraction of `eps_p`: any
/// displacement past it is one the held law must open or push through.
/// Not judged: whether the law carries load there (no force exists before
/// a step; #25's default `newton_tol` runs the same lay), and stops and
/// contacts at gap 0 beside the pin. Region `pin NAME: law LAW` (`slot
/// NAME: law LAW` for a slot), one per pin and law.
#[expect(
    clippy::neg_cmp_op_on_partial_ord,
    reason = "a negated comparison never warns on a NaN gap"
)]
fn laid_open_beside_a_law(st: &Stroke, closer: &Closer, found: &mut Findings) {
    let model = &st.model;
    let q0 = crate::stroke::q_at(model, 0.0);
    let gaps = closer.gaps(model, &q0);
    let laid = closer.gaps(model, &vec![0.0; model.nq()]);
    let name = |i: usize| model.bodies[model.dofs[i]].name.as_str();
    for set in &closer.sets {
        let on = |i: usize| set.cols.iter().any(|c| c.0 == i) && !st.prescribed[i];
        // the drives whose value at t = 0 is not the lay's: the set's own
        // first, every one where none of the set's moved
        let moved = |own: bool| -> Vec<usize> {
            (0..model.nq())
                .filter(|&i| {
                    model.pres[i].is_some()
                        && q0[i] != 0.0
                        && (!own || set.cols.iter().any(|c| c.0 == i))
                })
                .collect()
        };
        let drives = {
            let own = moved(true);
            if own.is_empty() { moved(false) } else { own }
        };
        for &k in &set.loops {
            let (lp, gap) = (&model.loops[k], gaps[k]);
            // a NaN gap is the `pin` REFUSE's, not this
            if !(gap > GAP_HOLD) {
                continue;
            }
            let what = match lp.closes {
                Closes::Pin { .. } => "pin",
                Closes::Slot { .. } => "slot",
            };
            // laid closed (to GAP_HOLD) and open at the start: a drive's
            // start value opened it, which the reason names
            let by_drive = laid[k] <= GAP_HOLD && !drives.is_empty();
            let (cause, way) = if by_drive {
                opened_by_drives(model, &drives, &q0, laid[k], gap)
            } else {
                (
                    format!(
                        "its points are {} ({gap:.3e} m) apart at the run's start (laid open by \
                         {:.3e} m, within eps_p = {}, which the reader passes as drawn closed)",
                        fine_mm(gap),
                        laid[k],
                        fine_mm(PIN_GAP.hi),
                    ),
                    format!(
                        "lay the loop closed: write the {what}'s two points from one computed \
                         point (to within {GAP_HOLD:e} m)"
                    ),
                )
            };
            for l in &model.laws {
                let g = l.at(q0[l.a], q0[l.b]).gap;
                // laid open (or past, the law class's REFUSE) it is not held at 0
                if !(g.abs() <= GAP_HOLD) || !(on(l.a) || on(l.b)) {
                    continue;
                }
                let follows = if on(l.b) { l.b } else { l.a };
                found.add(
                    Finding::new(
                        Level::Warn,
                        Class::Pin,
                        format!("{what} {}: law {}", lp.name, l.name),
                        format!(
                            "{}: {cause}, while law {} is at gap {g:.3e} there on {}, a joint \
                             of the loop: the first step closes the {what} by moving the loop's \
                             joints, a fixed displacement whatever the step, which the law held \
                             at gap 0 must open or push through, and the step may not converge \
                             there (GitHub #25: 5e-8 m laid open stopped in the first step at \
                             newton_tol 1e-10). Not judged: whether the law carries load there",
                            lp.at,
                            l.name,
                            name(follows),
                        ),
                    )
                    .body(&model.bodies[lp.a].name)
                    .at(0.0)
                    .adjust(format!("{way}, or lay law {} open at the start", l.name)),
                );
            }
        }
    }
}

/// The words of [`laid_open_beside_a_law`]'s finding when the loop is laid
/// closed and `drives` (their coordinates, each with its value at t = 0
/// in `q0` not the lay's 0) open it to `gap` at the run's start: the
/// cause, naming each drive and its start value, and the way round.
fn opened_by_drives(
    model: &Model,
    drives: &[usize],
    q0: &[f64],
    laid: f64,
    gap: f64,
) -> (String, String) {
    let one = drives.len() == 1;
    let list: Vec<String> = drives
        .iter()
        .map(|&i| {
            let body = &model.bodies[model.dofs[i]];
            let unit = if body.is_slide() { "m" } else { "rad" };
            format!("{} at {:.6e} {unit}", body.name, q0[i])
        })
        .collect();
    (
        format!(
            "laid closed (its gap at the lay {laid:.3e} m, within {GAP_HOLD:e} m), its points are \
             {} ({gap:.3e} m) apart at the run's start, where the drive{} of {} differ{} from the \
             lay's 0",
            fine_mm(gap),
            if one { "" } else { "s" },
            list.join(" and "),
            if one { "s" } else { "" },
        ),
        format!(
            "start the drive{} at the lay's value (0 at t = 0), or lay the scene at the drive{} \
             start pose",
            if one { "" } else { "s" },
            if one { "'s" } else { "s'" },
        ),
    )
}

/// The friction rows on a model's coordinates (rung AJ.8, GitHub #22):
/// each element with friction, by the words its finding names it with,
/// and the coordinates its stuck friction can hold. A contact with `mu`
/// over zero holds the coordinates on its two bodies' chains; a joint's
/// friction (its `mu` or its `drag`) its own coordinate; a law with `mu`
/// over zero its two (`body_a`'s and `body_b`'s).
#[must_use]
pub fn friction_holds(model: &Model) -> Vec<(String, Vec<usize>)> {
    let tree = &model.tree;
    let on = |body: usize| {
        tree.chain(body)
            .iter()
            .filter_map(|&b| tree.frames()[b].dof)
    };
    let mut out: Vec<(String, Vec<usize>)> = Vec::new();
    for c in model.contacts.iter().filter(|c| c.mu > 0.0) {
        let mut cs: Vec<usize> = on(c.a).chain(on(c.b)).collect();
        cs.sort_unstable();
        cs.dedup();
        out.push((format!("contact {}", c.name), cs));
    }
    for f in model.fric.iter().filter(|f| f.mu > 0.0 || f.drag > 0.0) {
        if let Some(i) = tree.frames()[f.body].dof {
            out.push((format!("joint {}", model.bodies[f.body].name), vec![i]));
        }
    }
    for l in model.laws.iter().filter(|l| l.mu > 0.0) {
        let mut cs = vec![l.a, l.b];
        cs.dedup();
        out.push((format!("law {}", l.name), cs));
    }
    out
}

/// A set's conditioning at `q` with coordinate `held` removed beside the
/// ones a drive gives (rung AJ.8): its scaled rows' least singular value
/// over their largest, the inverse condition number (Salisbury and
/// Craig's index; notes.md), or None where it is not judged: `held` not
/// one of the set's free coordinates, no column left, or more rows than
/// columns (over-constrained: a stuck friction there holds the loop
/// whatever its pose).
#[must_use]
pub fn ratio_held(
    model: &Model,
    set: &LoopSet,
    prescribed: &[bool],
    held: usize,
    q: &[f64],
) -> Option<f64> {
    if prescribed.get(held).copied().unwrap_or(true) || !set.cols.iter().any(|c| c.0 == held) {
        return None;
    }
    let rest: Vec<&(usize, usize, f64)> = set
        .cols
        .iter()
        .filter(|c| !prescribed[c.0] && c.0 != held)
        .collect();
    if rest.is_empty() || set.rows.len() > rest.len() {
        return None;
    }
    let nq = model.nq();
    let (_, jac) = rows(&model.loops, &model.tree, &model.tree.at(q), nq);
    let a: Vec<f64> = set
        .rows
        .iter()
        .flat_map(|&r| rest.iter().map(move |c| (r, c)))
        .map(|(r, c)| jac[r * nq + c.0] * c.2)
        .collect();
    let sv = singular_values(&a, set.rows.len(), rest.len());
    let (lo, hi) = (sv.first()?, sv.last()?);
    // a block of zeros is no loop's: not judged
    (*hi > 0.0).then(|| lo / hi)
}

/// The dead point with friction on the loop (rung AJ.8, GitHub #22; the
/// `singular` class, a WARN): at the rest pose, a loop whose rows, the
/// column of a coordinate a friction row holds removed with the driven
/// ones, have a least singular value under `sigma_s` = sqrt(`eps_p` / L)
/// times their largest. A stuck friction holds its coordinate as a drive
/// would, so the loop is then at the dead point of the other joints (the
/// crank-rocker laid with crank and coupler in line, its rocker held by a
/// pad), the loop and the friction hold one motion, and the rigid step
/// may not settle the split (#22's minimal stops 2.7 ms in). The bound is
/// the `singular` class's and the run's `loop_singular` one (W.0-derive's
/// section 9): a lay within `eps_p` of a dead point cannot be told from
/// it at the scene's precision. The lay alone is judged: a loop a motor
/// alone drives is held there by the stroke, and the run meets it at
/// once. Region `loop PINS: friction of ELEMENT`.
fn dead_with_friction(st: &Stroke, sets: &[LoopSet], found: &mut Findings) {
    let model = &st.model;
    let Some(rest) = st.poses.first() else { return };
    let holds = friction_holds(model);
    let name = |i: usize| model.bodies[model.dofs[i]].name.as_str();
    for set in sets {
        let pins: Vec<&str> = set
            .loops
            .iter()
            .map(|&k| model.loops[k].name.as_str())
            .collect();
        for (what, coords) in &holds {
            // the coordinate whose removal leaves the loop nearest its dead point
            let Some((i, ratio)) = coords
                .iter()
                .filter_map(|&i| ratio_held(model, set, &st.prescribed, i, &rest.q).map(|r| (i, r)))
                .min_by(|x, y| x.1.total_cmp(&y.1))
            else {
                continue;
            };
            if ratio.is_nan() || ratio >= set.bound {
                continue;
            }
            found.add(
                Finding::new(
                    Level::Warn,
                    Class::Singular,
                    format!("loop {}: friction of {what}", pins.join(", ")),
                    format!(
                        "the loop of {} is laid at a dead point with friction on it: its rows \
                         over the other joints, {}'s column removed (the {what}'s friction, \
                         stuck, holds it as a drive would), have a least singular value \
                         {ratio:.3e} times their largest (hinge columns over its span L = {}), \
                         under sqrt(eps_p / L) = {:.3e}; there the loop and the stuck friction \
                         hold the same motion, which the rigid step may not settle (GitHub \
                         #22). Not judged: whether the friction sticks. {}",
                        pins.join(", "),
                        name(i),
                        mm(set.span),
                        set.bound,
                        fallback::words(Reach::Friction, model.strict)
                    ),
                )
                .body(name(i))
                .at(rest.t)
                .adjust(format!(
                    "lay the loop away from its dead point (#22's crank laid 0.25 rad past it \
                     ran), or no friction on the {what} (mu 0 ran)"
                )),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{friction_holds, least_singular, ratio_held, sets, sigma_free, singular_values};
    use crate::stroke::Stroke;
    use involve_geom::num::V3;
    use involve_scene::validate::PIN_GAP;

    /// A ladder case's scene (`tests/ladders/CASE/scene.json`), edited by
    /// `edit`, and its stroke.
    fn ladder(case: &str, edit: impl Fn(String) -> String) -> Stroke {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/ladders")
            .join(case)
            .join("scene.json");
        let text = edit(std::fs::read_to_string(&p).unwrap());
        let sc = involve_scene::Scene::parse(&text, None).unwrap();
        Stroke::new(&sc).unwrap().unwrap()
    }

    fn body(st: &Stroke, name: &str) -> usize {
        st.model.bodies.iter().position(|b| b.name == name).unwrap()
    }

    fn coord(st: &Stroke, name: &str) -> usize {
        st.model.bodies[body(st, name)].dof().unwrap()
    }

    /// A point of body `name` (its frame) in the world at pose k.
    fn at(st: &Stroke, k: usize, name: &str, p: V3) -> V3 {
        st.poses[k].poses[body(st, name)].point(p)
    }

    /// The scene's pose of a point of a body (q = 0), to read a link's
    /// length off the scene rather than retype it.
    fn laid(st: &Stroke, name: &str, p: V3) -> V3 {
        st.model.tree.at(&vec![0.0; st.model.nq()]).poses[body(st, name)].point(p)
    }

    fn dist(a: V3, b: V3) -> f64 {
        (a[0] - b[0]).hypot(a[2] - b[2])
    }

    /// Every pose's gaps closed far inside `eps_p`, and the largest error
    /// against the closed form `err` gives at each pose.
    fn closes(st: &Stroke, err: &dyn Fn(usize) -> f64) -> f64 {
        assert_eq!(st.gaps.len(), st.poses.len());
        for (k, g) in st.gaps.iter().enumerate() {
            assert!(g.iter().all(|x| *x <= PIN_GAP.hi * 1e-6), "pose {k}: {g:?}");
        }
        (0..st.poses.len()).map(err).fold(0.0, f64::max)
    }

    /// Rung W.5's closure, held to each ladder loop's closed form at every
    /// pose of its stroke (decision rule 3): the four-bar's rocker end the
    /// intersection of its two circles on the branch it is laid on (the
    /// four-bar's Freudenstein equation solved for the rocker), the
    /// crank-slider's slider `c cos th + sqrt(l^2 - (c sin th)^2)`, the
    /// parallelogram's coupler level, the scissor lift's top at twice
    /// `sqrt(L^2 - w^2)` over its foot's span w, the toggle's links at
    /// `cos a = (x0 + u) / (2 l)`.  Each link's length is read off the scene
    /// at its pose.
    #[test]
    #[expect(
        clippy::many_single_char_names,
        reason = "the closed forms' symbols: link lengths, points, angles"
    )]
    fn each_ladder_loop_closes_to_its_closed_form_at_every_pose() {
        // the four-bar: crank end B, rocker pivot G, rocker end P
        let st = ladder("fourbar", |t| t);
        let pb = [0.009_999_999_999_999_995, 0.0, 0.048_989_794_855_663_57];
        let g0 = laid(&st, "Rocker", [0.0; 3]);
        let p0 = laid(&st, "Rocker", pb);
        let b0 = laid(&st, "Coupler", [0.0; 3]);
        let (r, g) = (dist(p0, g0), dist(p0, b0));
        let side = |b: V3, p: V3| (g0[0] - b[0]) * (p[2] - b[2]) - (g0[2] - b[2]) * (p[0] - b[0]);
        let s0 = side(b0, p0).signum();
        let e = closes(&st, &|k| {
            let b = at(&st, k, "Coupler", [0.0; 3]);
            let d = dist(g0, b);
            let a = (g * g - r * r + d * d) / (2.0 * d);
            let h = (g * g - a * a).sqrt();
            let (ux, uz) = ((g0[0] - b[0]) / d, (g0[2] - b[2]) / d);
            let p = at(&st, k, "Rocker", pb);
            let want = [
                [b[0] + a * ux - h * uz, 0.0, b[2] + a * uz + h * ux],
                [b[0] + a * ux + h * uz, 0.0, b[2] + a * uz - h * ux],
            ]
            .into_iter()
            .find(|w| side(b, *w) * s0 > 0.0)
            .unwrap();
            dist(p, want)
        });
        println!(
            "fourbar: {} poses, rocker end against the circles' intersection {e:e} m",
            st.poses.len()
        );
        assert!(e < 1e-12, "{e}");
        // the crank and its turn: a whole turn is posed
        let th = st.poses.last().unwrap().q[coord(&st, "Crank")];
        assert!((th.abs() - std::f64::consts::TAU).abs() < 1e-12, "{th}");

        let st = ladder("crank_slider", |t| t);
        let (o, b0) = (laid(&st, "Crank", [0.0; 3]), laid(&st, "Rod", [0.0; 3]));
        let c = dist(o, b0);
        let l = dist(b0, laid(&st, "Slider", [0.0; 3]));
        let x0 = laid(&st, "Slider", [0.0; 3])[0];
        let e = closes(&st, &|k| {
            let b = at(&st, k, "Rod", [0.0; 3]);
            let x = b[0] + (l * l - b[2] * b[2]).sqrt();
            // the crank's own angle, the closed form's input
            let th = st.poses[k].q[coord(&st, "Crank")];
            assert!((b[0] - c * th.cos()).abs() < 1e-15, "{k}");
            (st.poses[k].q[coord(&st, "Slider")] - (x - x0)).abs()
        });
        println!(
            "crank_slider: {} poses, slider against c cos th + sqrt(l^2 - (c sin th)^2) {e:e} m",
            st.poses.len()
        );
        assert!(e < 1e-12, "{e}");

        let st = ladder("parallelogram", |t| t);
        let e = closes(&st, &|k| {
            let d = st.poses[k].poses[body(&st, "Coupler")].dir([1.0, 0.0, 0.0]);
            d[2].abs().max((d[0] - 1.0).abs())
        });
        println!(
            "parallelogram: {} poses, the coupler off level by {e:e}",
            st.poses.len()
        );
        assert!(e < 1e-12, "{e}");

        let st = ladder("scissor_lift", |t| t);
        let top = [-0.06, 0.0, 0.080_000_000_000_000_02];
        let (a0, f0) = (laid(&st, "ArmA1", [0.0; 3]), laid(&st, "Foot", [0.0; 3]));
        let arm = dist(a0, laid(&st, "ArmB2", [0.0; 3]));
        let e = closes(&st, &|k| {
            let w = f0[0] - a0[0] + st.poses[k].q[coord(&st, "Foot")];
            (at(&st, k, "ArmB2", top)[2] - 2.0 * (arm * arm - w * w).sqrt()).abs()
        });
        println!(
            "scissor_lift: {} poses, the top against 2 sqrt(L^2 - w^2) {e:e} m",
            st.poses.len()
        );
        assert!(e < 1e-12, "{e}");

        let st = ladder("toggle_clamp", |t| t);
        let knee = [0.098_480_775_301_220_8, 0.0, 0.017_364_817_766_693_033];
        let l = dist([0.0; 3], laid(&st, "Link1", knee));
        let x0 = laid(&st, "Jaw", [0.0; 3])[0];
        let e = closes(&st, &|k| {
            let u = st.poses[k].q[coord(&st, "Jaw")];
            let ca = (x0 + u) / (2.0 * l);
            let p = at(&st, k, "Link1", knee);
            dist(p, [l * ca, 0.0, l * (1.0 - ca * ca).sqrt()])
        });
        println!(
            "toggle_clamp: {} poses, the knee against cos a = (x0 + u) / (2 l) {e:e} m",
            st.poses.len()
        );
        assert!(e < 1e-12, "{e}");
    }

    /// A loop a motor alone drives is held at rest, every joint of it, and
    /// the stroke's note says so (the pass line's "with the existing
    /// note").
    #[test]
    fn a_loop_a_motor_alone_drives_is_held_at_rest() {
        let st = ladder("fourbar", |t| {
            t.replace(
                r#""type": "angle", "angle": [[0, 0], [2, 6.283185307179586]]"#,
                r#""type": "motor", "stall_torque": 0.05, "noload_speed": 30, "duty": [[0, 1], [2, 1]]"#,
            )
        });
        assert!(st.poses.iter().all(|p| p.q.iter().all(|x| *x == 0.0)));
        assert!(st.gaps.iter().flatten().all(|g| *g <= PIN_GAP.hi));
        let c = st.closer.as_ref().unwrap();
        assert!(!c.sets[0].driven);
        assert!(
            st.notes[0].ends_with("a motor alone prescribes no angle, so Crank held at rest"),
            "{:?}",
            st.notes
        );
    }

    /// The design check's loops are the run's (rung W.4's `LoopWatch`,
    /// whose builder is the tendon crate's own): the same sets, spans and
    /// bounds, and at each pose of the toggle's stroke (its jaw driven to
    /// the dead point and back past its holds) the same least singular
    /// value over the free columns as `LoopWatch::sigmas`, nalgebra's SVD,
    /// to 1e-12 of the set's bound.
    #[test]
    fn the_loops_and_their_measure_are_the_runs() {
        for case in ["scissor_lift", "toggle_clamp", "fourbar"] {
            let st = ladder(case, |t| t);
            let watch = involve_tendon::Solver::new(st.model.clone())
                .unwrap()
                .loop_watch;
            let ours = sets(&st.model, &st.prescribed);
            assert_eq!(ours.len(), watch.sets.len(), "{case}");
            for (a, b) in ours.iter().zip(&watch.sets) {
                assert_eq!(a.loops, b.loops, "{case}");
                assert_eq!(a.span.to_bits(), b.span.to_bits(), "{case}");
                assert_eq!(a.bound.to_bits(), b.bound.to_bits(), "{case}");
            }
            let mut n = 0;
            for p in &st.poses {
                let theirs = watch.sigmas(&st.model, &st.model.tree.at(&p.q), p.t);
                for (set, s) in ours.iter().zip(theirs) {
                    let mine = sigma_free(&st.model, set, &st.prescribed, &p.q).unwrap();
                    assert!(
                        (mine - s).abs() <= 1e-12 * set.bound,
                        "{case} t {}: {mine} {s}",
                        p.t
                    );
                    n += 1;
                }
            }
            println!("{case}: {n} poses' least singular values equal LoopWatch::sigmas's");
        }
    }

    /// The least-norm arm (decision rule 4): `tests/design/pin/closed`, the
    /// parallelogram with its rocker driven too, has two rows over one free
    /// column (the coupler) past t = 2 s, so its padded block has a zero
    /// column, the LU refuses it and every direction is the least-norm
    /// solve's: the closure is the least-squares one, its gap at the end
    /// pose the closed form's `eps_p` / 2 (make.py's delta), and at every
    /// pose within `eps_p`.
    #[test]
    fn an_over_constrained_loop_is_closed_by_least_squares() {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/design/pin/closed/scene.json");
        let sc = involve_scene::Scene::parse(&std::fs::read_to_string(&p).unwrap(), None).unwrap();
        let st = Stroke::new(&sc).unwrap().unwrap();
        let c = st.closer.as_ref().unwrap();
        assert_eq!((c.sets[0].rows.len(), c.sets[0].cols.len()), (2, 3));
        assert!(st.gaps.iter().flatten().all(|g| *g <= PIN_GAP.hi));
        let end = st.gaps.last().unwrap()[0];
        println!(
            "pin/closed: the end pose's least-squares gap {end:e} m, eps_p / 2 = {:e}",
            PIN_GAP.hi / 2.0
        );
        assert!((end - PIN_GAP.hi / 2.0).abs() < 1e-12, "{end:e}");
        // the over-constrained loop is the pin's: no singular measure
        let set = &c.sets[0];
        assert!(sigma_free(&st.model, set, &st.prescribed, &st.poses[0].q).is_none());
    }

    /// A fixture under `tests/design/singular/` (rung AJ.8), read with its
    /// path so its meshes resolve.
    fn dead_fixture(name: &str) -> involve_scene::Scene {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/design/singular")
            .join(name)
            .join("scene.json");
        let sc = involve_scene::Scene::parse(&std::fs::read_to_string(&path).unwrap(), Some(path))
            .unwrap();
        sc.validate().unwrap();
        sc
    }

    fn scene_body<'a>(sc: &'a involve_scene::Scene, name: &str) -> &'a involve_scene::Body {
        sc.bodies.iter().find(|b| b.name == name).unwrap()
    }

    /// The singular class's findings of a scene's design check.
    fn singulars(sc: &involve_scene::Scene) -> Vec<crate::Finding> {
        crate::design_check(sc)
            .unwrap()
            .findings
            .into_iter()
            .filter(|f| f.class == crate::Class::Singular)
            .collect()
    }

    /// The minimal's loop (rung AJ.8): the knee's set, the Rocker's
    /// coordinate (the one the pad's friction holds), the set's bound and
    /// the ratio with that column removed at the lay.
    fn knee(sc: &involve_scene::Scene) -> (f64, f64) {
        let st = Stroke::new(sc).unwrap().unwrap();
        let set = &st.closer.as_ref().unwrap().sets[0];
        let rocker = coord(&st, "Rocker");
        let r = ratio_held(&st.model, set, &st.prescribed, rocker, &st.poses[0].q).unwrap();
        // the lay closes: the pin within eps_p
        assert!(st.gaps[0][0] <= PIN_GAP.hi, "{:?}", st.gaps[0]);
        (r, set.bound)
    }

    /// #22's minimal laid `delta` rad past its dead point: the Crank's end
    /// turned by delta about its hinge, the knee where the coupler's and
    /// the rocker's circles meet on the lay's branch, every length read off
    /// the minimal (as notes.md's `gen.py`, and `dead.py`'s 0.25 rad twin).
    #[expect(
        clippy::many_single_char_names,
        reason = "the circles' symbols: link lengths, points, the chord's parts"
    )]
    fn laid_past(base: &involve_scene::Scene, delta: f64) -> involve_scene::Scene {
        let mut sc = base.clone();
        let (o, g) = (
            scene_body(base, "Crank").position,
            scene_body(base, "Rocker").position,
        );
        let b0 = scene_body(base, "Coupler").position;
        let pin = &base.tendons.as_ref().unwrap().pins[0];
        let (c, l, r) = (
            (b0[0] - o[0]).hypot(b0[1] - o[1]),
            pin.point_a[0].hypot(pin.point_a[1]),
            pin.point_b[0].hypot(pin.point_b[1]),
        );
        let th = (b0[1] - o[1]).atan2(b0[0] - o[0]) + delta;
        let b = [o[0] + c * th.cos(), o[1] + c * th.sin()];
        let (dx, dy) = (g[0] - b[0], g[1] - b[1]);
        let d = dx.hypot(dy);
        let a = (l * l - r * r + d * d) / (2.0 * d);
        let h = (l * l - a * a).max(0.0).sqrt();
        let (ux, uy) = (dx / d, dy / d);
        // the lay's branch: the knee above the line of centres, as #22's is
        let p = [b[0] + a * ux - h * uy, b[1] + a * uy + h * ux];
        for body in &mut sc.bodies {
            if body.name == "Coupler" {
                body.position = [b[0], b[1], 0.0];
            }
        }
        let pin = &mut sc.tendons.as_mut().unwrap().pins[0];
        pin.point_a = [p[0] - b[0], p[1] - b[1], 0.0];
        pin.point_b = [p[0] - g[0], p[1] - g[1], 0.0];
        sc
    }

    /// Rung AJ.8's pass line (GitHub #22): #22's minimal, a crank-rocker
    /// laid at its dead point with the pad's friction on the rocker, is
    /// warned by name at the lay; its twins, the crank laid 0.25 rad past
    /// and the pad at mu 0 (each runs, notes.md), are not.
    #[test]
    fn a_lay_at_a_dead_point_with_friction_on_the_loop_is_warned() {
        let found = singulars(&dead_fixture("dead_friction"));
        let [f] = found.as_slice() else {
            panic!("{found:?}")
        };
        println!("{}: {}", f.region, f.reason);
        assert_eq!(f.level, crate::Level::Warn);
        assert_eq!(f.region, "loop knee: friction of contact rub");
        assert_eq!(f.body.as_deref(), Some("Rocker"));
        assert!(f.t == 0.0, "{}", f.t);
        assert!(f.reason.contains("GitHub #22"), "{}", f.reason);
        for twin in ["dead_friction_past", "dead_friction_mu0"] {
            let found = singulars(&dead_fixture(twin));
            assert!(found.is_empty(), "{twin}: {found:?}");
        }
    }

    /// A law with friction on the loop is judged as the contact is (rung
    /// AJ.10, AJ.8's verifier's note 4: no test showed the law's case):
    /// #22's minimal with its pad at mu 0 (the `dead_friction_mu0` twin's
    /// change) and a law `hold` from the Rocker to the Arm with mu 0.3
    /// instead, its point off the two hinges' common axis so its contact
    /// has a normal.  Its friction holds the Rocker's coordinate (the law's
    /// `body_a`), so the loop is at the same dead point: one WARN, region
    /// `loop knee: friction of law hold`; at mu 0 none.
    #[test]
    fn a_law_with_friction_on_the_loop_is_judged_as_a_contact_is() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/design/singular/dead_friction/scene.json");
        let text = std::fs::read_to_string(&path).unwrap();
        let with_law = |mu: f64| {
            let edited = text.replacen("\"mu\": 0.6", "\"mu\": 0", 1).replacen(
                "\"tendons\": {",
                &format!(
                    "\"tendons\": {{\"laws\": [{{\"name\": \"hold\", \"body_a\": \"Rocker\", \
                     \"body_b\": \"Arm\", \"profile\": [[-1, -1], [1, 1]], \"sense\": \">=\", \
                     \"mu\": {mu}, \"point\": [0.05, 0.02, 0]}}],"
                ),
                1,
            );
            assert_ne!(edited, text);
            let sc = involve_scene::Scene::parse(&edited, Some(path.clone())).unwrap();
            sc.validate().unwrap();
            singulars(&sc)
        };
        let found = with_law(0.3);
        let [f] = found.as_slice() else {
            panic!("{found:?}")
        };
        println!("{}: {}", f.region, f.reason);
        assert_eq!(f.region, "loop knee: friction of law hold");
        assert_eq!(f.body.as_deref(), Some("Rocker"));
        let found = with_law(0.0);
        assert!(found.is_empty(), "mu 0: {found:?}");
    }

    /// The bound is `sigma_s`, the singular class's, on the ratio the
    /// pass line names: the minimal laid where its ratio is half and twice
    /// the bound (the lay the ratio crosses it at found by bisection, the
    /// ratio near linear in the angle there) is warned and not; the
    /// minimal's own ratio is at roundoff and the 0.25 rad twin's is past
    /// the bound, at the angle `dead.py` says (its pin closed within
    /// `eps_p`), and the mu 0 twin is the minimal but for its `mu`.
    #[test]
    fn the_dead_points_bound_is_straddled_by_sigma_s() {
        let base = dead_fixture("dead_friction");
        let (r0, bound) = knee(&base);
        assert!(r0 < 1e-12, "{r0:e}");
        // bisection on the angle past the dead point for the ratio at the bound
        let (mut lo, mut hi) = (0.0_f64, 0.25_f64);
        for _ in 0..60 {
            let mid = f64::midpoint(lo, hi);
            if knee(&laid_past(&base, mid)).0 < bound {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let at = f64::midpoint(lo, hi);
        for (k, warned) in [(0.5, true), (2.0, false)] {
            let sc = laid_past(&base, at * k);
            let (r, b) = knee(&sc);
            println!(
                "laid {:.6e} rad past: ratio {r:.4e} against sigma_s {b:.4e}",
                at * k
            );
            assert_eq!(r < b, warned, "{k}");
            assert_eq!(singulars(&sc).len(), usize::from(warned), "{k}");
        }
        println!("the ratio meets sigma_s {bound:.4e} at {at:.6e} rad past the dead point");
        // model.md's "Closed loops" quotes where, to its millirad
        let page = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/model.md"),
        )
        .unwrap()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
        let quoted = format!("laid to about {at:.3} rad past its dead point");
        assert!(page.contains(&quoted), "{quoted}");
        // the 0.25 rad twin: the report's fields, the crank's angle 0.25 rad on, the ratio past
        let past = dead_fixture("dead_friction_past");
        let turn = |sc: &involve_scene::Scene| {
            let p = scene_body(sc, "Coupler").position;
            p[1].atan2(p[0])
        };
        assert!((turn(&past) - turn(&base) - 0.25).abs() < 1e-12);
        let (r, b) = knee(&past);
        println!("dead_friction_past: ratio {r:.4e} against sigma_s {b:.4e}");
        assert!(r > b, "{r:e} {b:e}");
        // the mu 0 twin: the minimal's text with the contact's one mu 0 and nothing else
        let text = |name: &str| {
            std::fs::read_to_string(
                std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../../tests/design/singular")
                    .join(name)
                    .join("scene.json"),
            )
            .unwrap()
        };
        let (minimal, mu0) = (text("dead_friction"), text("dead_friction_mu0"));
        assert_eq!(minimal.matches("\"mu\": 0.6").count(), 1);
        assert_eq!(minimal.replace("\"mu\": 0.6", "\"mu\": 0.0"), mu0);
        assert_eq!(
            dead_fixture("dead_friction_mu0").scenario.contacts[0].mu,
            Some(0.0)
        );
    }

    /// The friction rows a loop reads (rung AJ.8): the ladder's four-bar
    /// with a drag on its rocker (`fourbar_drag`, rung AF.6) lists the
    /// joint's friction on the Rocker, but with the Crank driven and the
    /// Rocker held two rows are left over one column: over-constrained,
    /// not judged (the run's `loop_determined` takes that case), so no
    /// finding; the singular values are Jacobi's, least first.
    #[test]
    fn a_friction_row_that_over_constrains_the_loop_is_not_judged() {
        let st = ladder("fourbar_drag", |t| t);
        let rocker = coord(&st, "Rocker");
        let holds = friction_holds(&st.model);
        assert_eq!(holds, vec![("joint Rocker".to_string(), vec![rocker])]);
        let set = &st.closer.as_ref().unwrap().sets[0];
        assert!(ratio_held(&st.model, set, &st.prescribed, rocker, &st.poses[0].q).is_none());
        let sv = singular_values(&[3.0, 0.0, 0.0, 0.0, 0.5, 0.0], 2, 3);
        assert_eq!(sv, vec![0.5, 3.0]);
        assert!(singular_values(&[1.0, 2.0], 2, 1).is_empty());
    }

    #[test]
    fn the_least_singular_value_is_jacobis() {
        // a diagonal: its least entry
        assert!((least_singular(&[3.0, 0.0, 0.0, 0.0, 0.5, 0.0], 2, 3) - 0.5).abs() < 1e-15);
        // more rows than columns: rank short, 0; no row: no constraint
        assert!(least_singular(&[1.0, 2.0], 2, 1) == 0.0);
        assert!(least_singular(&[], 0, 3).is_infinite());
        // the 2 x 2 [[a, b], [0, d]]: sigma_min^2 the smaller root of s^2 - F^2 s + det^2
        let (a, b, d) = (1.0_f64, 1e3_f64, 1e-6_f64);
        let f2 = a * a + b * b + d * d;
        let det = a * d;
        let want = det.abs() / f64::midpoint(f2, (f2 * f2 - 4.0 * det * det).sqrt()).sqrt();
        let got = least_singular(&[a, b, 0.0, d], 2, 2);
        assert!(((got - want) / want).abs() < 1e-12, "{got:e} {want:e}");
    }

    /// AJ.10's verifier's minor note 2 (rung AJ.11): `opened_by_drives` names
    /// each drive's start value in its coordinate's unit, a slide's in m and
    /// a hinge's in rad, read off the body's kind.  On the crank-slider's
    /// ladder scene, its `Crank` a hinge and its `Slider` a slide, both
    /// named as drives off the lay's 0.
    #[test]
    fn a_drive_that_opens_a_pin_is_named_in_its_coordinates_unit() {
        let st = ladder("crank_slider", |t| t);
        let (crank, slider) = (coord(&st, "Crank"), coord(&st, "Slider"));
        let mut q0 = vec![0.0; st.model.nq()];
        (q0[crank], q0[slider]) = (0.1, 0.002);
        let (cause, way) = super::opened_by_drives(&st.model, &[crank, slider], &q0, 0.0, 1e-4);
        println!("{cause}\n{way}");
        for said in [
            "the drives of Crank at 1.000000e-1 rad and Slider at 2.000000e-3 m differ from the \
             lay's 0",
            "start the drives at the lay's value",
        ] {
            assert!(
                cause.contains(said) || way.contains(said),
                "the finding's words do not say {said:?}"
            );
        }
    }
}
