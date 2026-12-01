//! The runner (rung K.3, goal-v1.10.0's item 1; K.0's derivation under
//! the owner's ruling (d) of 2026-12-01): a cord's inner node that is a
//! material point of a sleeve lying on a `cylinder` guide of its body.  The
//! fabric does not run through it, so it has no capstan row and its
//! material coordinate is the lay's (the solver holds its slot of `s`);
//! its unknowns are `z`, its place along the guide's axis from the guide's
//! point (the guide's frame, m), and `psi`, its turn about the axis since
//! the lay (rad).
//!
//! A cord with a runner is a **sleeve**: every one of its segments is
//! twisted (the reader's rule, rung K.2), each a helix on the guide's
//! cylinder between two nodes, an `end` (its tie point on its body) or a
//! runner (its point on the surface at `z` and its laid angle plus `psi`).
//! Segment j, from node j to node j + 1, has (K.0 §2, 1.9.0's law):
//!
//! ```text
//! S_j   = u . (X_{j+1} - X_j)                       its reach along the axis
//! phi_j = 2 pi n_j + turn_j - turn_{j+1}            its twist
//! P_j   = sqrt(S_j^2 + (r phi_j)^2)                 its helix
//! ```
//!
//! a node's turn the shares of the hinges about u on its body's chain since
//! the lay (an end's; a runner's guide body's) plus a runner's `psi`.  Its
//! pull along the axis is `T S / P`, its torque `T r^2 phi / P` and its
//! pressure on the core `T r phi^2 / P` (K.0 §4: by curvature, `T
//! sin^2(alpha) / r` over the fibre's length, and by virtual work, `T
//! dP/dr`), half of it to each of its nodes.  So at runner k, between
//! segments k - 1 and k:
//!
//! ```text
//! F_z   = T_k S_k / P_k - T_{k-1} S_{k-1} / P_{k-1}                 (along u)
//! F_t   = (T_{k-1} r^2 phi_{k-1} / P_{k-1} - T_k r^2 phi_k / P_k) / r  (about u, at r)
//! N     = T_{k-1} th_{k-1} + T_k th_k,   th = r phi^2 / (2 P)
//! ```
//!
//! and each of z and psi is held by Coulomb friction against the surface in
//! box form on N: it holds while |F| <= mu N and slides at that bound
//! otherwise ([`crate::solver`]'s runner rows), mu the friction table's for
//! the cord's material and the runner's (its body's).  At the track's ends
//! `z0` and `z1` the runner stops and the end carries the rest.
//!
//! A sleeve's surface is its runners' guide (one guide a sleeve: [`Sleeve`]),
//! posed by its body; an `end`'s own twist cylinder must be that guide's
//! (refused by name otherwise), so a sleeve has one surface.

use involve_geom::num::{V3, add, cross, dot, scale, sub};
use involve_geom::pose::{Pose, perp, unit};
use involve_geom::route::PointRates;
use involve_geom::twist::{Cylinder, TwistEval};

/// A sleeve: a cord whose inner nodes are runners on one `cylinder` guide
/// ([`crate::model::Cable::sleeve`]).
#[derive(Clone, Debug)]
pub struct Sleeve {
    /// The guide's body (every runner's).
    pub body: usize,
    /// The guide's cylinder, in its body's frame (the axis unit).
    pub surface: Cylinder,
    /// The guide's name, for messages.
    pub guide: String,
    /// The track's ends along the axis from the guide's point (m).
    pub track: (f64, f64),
    /// Each segment's laid twist, `2 pi n_j` (rad).
    pub theta0: Vec<f64>,
    /// Each segment's largest stretch the design check allows, if given.
    pub max_stretch: Vec<Option<f64>>,
    /// Each node's body (a runner's: the guide's).
    pub bodies: Vec<usize>,
    /// Each node's tie point in its body's frame: an end's `point`; a
    /// runner's laid point (unused: its place is z and its angle).
    pub points: Vec<V3>,
    /// Each node's runner index (into the model's runners), None at an end.
    pub runner: Vec<Option<usize>>,
    /// Each runner node's laid angle about the axis in the guide's frame,
    /// from `perp(axis)` towards `axis x perp(axis)` (rad); 0 at an end.
    pub angle0: Vec<f64>,
    /// Each node's chain's hinges with their share of the turn about u.
    pub shares: Vec<Vec<(usize, f64)>>,
    /// Each node's shares' turn at the lay (set by [`Sleeve::set_lay`]).
    pub lay: Vec<f64>,
    /// Each segment's polyline pieces, fixed at the lay.
    pub pieces: Vec<usize>,
}

/// One segment of a sleeve at an evaluation.
#[derive(Clone, Debug)]
pub struct SegEval {
    /// Its reach S (m), twist phi (rad) and helix P (m).
    pub s: f64,
    /// Its twist (rad).
    pub phi: f64,
    /// Its helix's length (m).
    pub p: f64,
    /// dS/dq and dphi/dq, nq each.
    pub ds_dq: Vec<f64>,
    /// dphi/dq.
    pub dphi_dq: Vec<f64>,
    /// The runner unknowns its S and phi read: (column in the runner
    /// block, dS/d(it), dphi/d(it)).
    pub rz: Vec<(usize, f64, f64)>,
    /// The helix, for the polyline and the outputs.
    pub helix: TwistEval,
}

impl SegEval {
    /// dP/dS = S / P (0 at P = 0).
    #[must_use]
    pub fn c(&self) -> f64 {
        if self.p > 0.0 { self.s / self.p } else { 0.0 }
    }
    /// dP/dphi = r^2 phi / P (0 at P = 0).
    #[must_use]
    pub fn d(&self, r: f64) -> f64 {
        if self.p > 0.0 {
            r * r * self.phi / self.p
        } else {
            0.0
        }
    }
    /// Half the turn the fibre makes in the surface's normal plane, `r
    /// phi^2 / (2 P)` (rad): the pressure a unit tension puts on each of
    /// its nodes (K.0 §4).
    #[must_use]
    pub fn th(&self, r: f64) -> f64 {
        if self.p > 0.0 {
            r * self.phi * self.phi / (2.0 * self.p)
        } else {
            0.0
        }
    }
}

/// A sleeve at an evaluation: its segments, its axis and its radius.
#[derive(Clone, Debug)]
pub struct SleeveEval {
    /// Each segment.
    pub segs: Vec<SegEval>,
    /// The axis u (world, unit).
    pub axis: V3,
    /// The radius r (m).
    pub r: f64,
    /// Each node's place in the world (a runner's on the surface).
    pub x: Vec<V3>,
}

impl Sleeve {
    /// The shares' turn of node k at q.
    fn turned(&self, k: usize, q: &[f64]) -> f64 {
        self.shares[k].iter().map(|&(i, s)| s * q[i]).sum()
    }

    /// The lay: each node's shares' turn at the lay's coordinates, from
    /// which its turn is counted.
    pub fn set_lay(&mut self, q: &[f64]) {
        self.lay = (0..self.bodies.len()).map(|k| self.turned(k, q)).collect();
    }

    /// The sleeve at coordinates q and runner unknowns rz (z, psi a
    /// runner), its nodes' bodies at `poses`, their points' rates from
    /// `frames`.
    #[must_use]
    #[expect(
        clippy::many_single_char_names,
        reason = "the symbols of the module's formulas"
    )]
    pub fn eval<J: PointRates + ?Sized>(
        &self,
        frames: &J,
        poses: &[Pose],
        q: &[f64],
        rz: &[f64],
        nq: usize,
    ) -> SleeveEval {
        let pg = &poses[self.body];
        let u = pg.dir(self.surface.axis);
        let centre = pg.point(self.surface.point);
        let r = self.surface.radius;
        let e1 = perp(self.surface.axis);
        let e2 = cross(self.surface.axis, e1);
        let n = self.bodies.len();
        let x: Vec<V3> = (0..n)
            .map(|k| match self.runner[k] {
                None => poses[self.bodies[k]].point(self.points[k]),
                Some(ri) => {
                    let (z, psi) = (rz[2 * ri], rz[2 * ri + 1]);
                    let a = self.angle0[k] + psi;
                    let local = add(
                        add(self.surface.point, scale(z, self.surface.axis)),
                        scale(r, add(scale(a.cos(), e1), scale(a.sin(), e2))),
                    );
                    pg.point(local)
                }
            })
            .collect();
        let turn = |k: usize| {
            let own = self.turned(k, q) - self.lay[k];
            match self.runner[k] {
                Some(ri) => own + rz[2 * ri + 1],
                None => own,
            }
        };
        let segs = (0..n - 1)
            .map(|j| {
                let s = dot(u, sub(x[j + 1], x[j]));
                let phi = self.theta0[j] + turn(j) - turn(j + 1);
                let rt = r * phi;
                let p = (s * s + rt * rt).sqrt();
                let mut ds_dq = vec![0.0; nq];
                frames.each_vel(self.bodies[j + 1], x[j + 1], u, |i, v| ds_dq[i] += v);
                frames.each_vel(self.bodies[j], x[j], u, |i, v| ds_dq[i] -= v);
                let mut dphi_dq = vec![0.0; nq];
                for &(i, sh) in &self.shares[j] {
                    dphi_dq[i] += sh;
                }
                for &(i, sh) in &self.shares[j + 1] {
                    dphi_dq[i] -= sh;
                }
                let mut rzc = Vec::new();
                if let Some(ri) = self.runner[j] {
                    rzc.push((2 * ri, -1.0, 0.0));
                    rzc.push((2 * ri + 1, 0.0, 1.0));
                }
                if let Some(ri) = self.runner[j + 1] {
                    rzc.push((2 * ri, 1.0, 0.0));
                    rzc.push((2 * ri + 1, 0.0, -1.0));
                }
                SegEval {
                    s,
                    phi,
                    p,
                    ds_dq,
                    dphi_dq,
                    rz: rzc,
                    helix: TwistEval {
                        theta: phi,
                        reach: s,
                        len: p,
                        radius: r,
                        axis: u,
                        centre,
                        ends: [x[j], x[j + 1]],
                        blocks: [Vec::new(), Vec::new()],
                    },
                }
            })
            .collect();
        SleeveEval {
            segs,
            axis: u,
            r,
            x,
        }
    }
}

impl SleeveEval {
    /// The route `cg` (as [`involve_geom::route::cable_geometry`] lays it,
    /// each runner a point at its laid place) made the sleeve's: each
    /// segment's length the helix's, its row of `g` its dP/dq, its span
    /// between its nodes' places, its pull along the axis
    /// ([`involve_geom::route::CableGeometry::pull`]), each runner's turn
    /// its two half-segments' (K.0 §4's `theta_k`), and the polyline the
    /// helices in the pieces `pieces` fixed at the lay.
    pub fn apply(&self, cg: &mut involve_geom::route::CableGeometry, pieces: &[usize]) {
        let nq = cg.nq;
        let r = self.r;
        cg.axial.clear();
        cg.pts.clear();
        cg.pseg.clear();
        for (j, sg) in self.segs.iter().enumerate() {
            cg.ell[j] = sg.p;
            let (c, d) = (sg.c(), sg.d(r));
            for i in 0..nq {
                cg.g[j * nq + i] = c * sg.ds_dq[i] + d * sg.dphi_dq[i];
            }
            let sp = &mut cg.spans[j];
            sp.a = self.x[j];
            sp.b = self.x[j + 1];
            let dv = sub(sp.b, sp.a);
            sp.len = dot(dv, dv).sqrt();
            sp.u = if sp.len > 0.0 {
                scale(1.0 / sp.len, dv)
            } else {
                [0.0; 3]
            };
            cg.axial.push(scale(c, self.axis));
            let pts = sg.helix.helix(pieces[j]);
            // a segment's points but its last, which is the next one's first (the route's last
            // point closes it)
            let last = j + 1 == self.segs.len();
            let take = if last { pts.len() } else { pts.len() - 1 };
            cg.pts.extend_from_slice(&pts[..take]);
            cg.pseg.extend(std::iter::repeat_n(j, take));
        }
        for k in 1..self.segs.len() {
            cg.theta[k] = self.segs[k - 1].th(r) + self.segs[k].th(r);
        }
        for w in &mut cg.w {
            w.bend = 0.0;
        }
        for (k, x) in self.x.iter().enumerate() {
            cg.w[k].inp = *x;
            cg.w[k].out = *x;
            cg.w[k].x = *x;
        }
    }
}

/// A runner's laid place on its guide: its point's `z` along the axis
/// from the guide's point and its angle about it (from `perp(axis)`), both
/// in the guide's frame; a point on the axis has angle 0.
#[must_use]
pub fn laid_place(surface: &Cylinder, p: V3) -> (f64, f64) {
    let d = sub(p, surface.point);
    let z = dot(d, surface.axis);
    let rad = sub(d, scale(z, surface.axis));
    let e1 = perp(surface.axis);
    let e2 = cross(surface.axis, e1);
    let a = match unit(rad) {
        Some(w) => dot(w, e2).atan2(dot(w, e1)),
        None => 0.0,
    };
    (z, a)
}

/// The gradient of a runner's quantity over the step's unknowns as the
/// evaluation sees them: the coordinates (nq), the material coordinates
/// (ns) and the runner block (nr).
#[derive(Clone, Debug)]
pub struct Grad {
    /// d/dq.
    pub q: Vec<f64>,
    /// d/ds.
    pub s: Vec<f64>,
    /// d/d(runner block).
    pub rz: Vec<f64>,
}

impl Grad {
    /// A zero gradient over nq coordinates, ns material coordinates and
    /// nr runner unknowns.
    #[must_use]
    pub fn zeros(nq: usize, ns: usize, nr: usize) -> Grad {
        Grad {
            q: vec![0.0; nq],
            s: vec![0.0; ns],
            rz: vec![0.0; nr],
        }
    }
    /// self += a x o.
    pub fn axpy(&mut self, a: f64, o: &Grad) {
        if a == 0.0 {
            return;
        }
        for (x, y) in self.q.iter_mut().zip(&o.q) {
            *x += a * y;
        }
        for (x, y) in self.s.iter_mut().zip(&o.s) {
            *x += a * y;
        }
        for (x, y) in self.rz.iter_mut().zip(&o.rz) {
            *x += a * y;
        }
    }
}

/// A runner's forces at an evaluation (the module's doc): `fz` along u,
/// `ft` about u at the radius (`F_psi / r`), `n` its normal force, each with
/// its gradient.
#[derive(Clone, Debug)]
pub struct Forces {
    /// `F_z` (N).
    pub fz: f64,
    /// `F_t = F_psi / r` (N).
    pub ft: f64,
    /// N (N).
    pub n: f64,
    /// The gradient of `F_z`.
    pub dfz: Grad,
    /// The gradient of `F_t`.
    pub dft: Grad,
    /// The gradient of N.
    pub dn: Grad,
}

/// One segment's tension and its law's slope at an evaluation: T, dT/dP
/// (`kk`: `EA (1 + beta / h) / L0` while taut, 0 slack) and dT/ds (ns).
pub struct SegLaw<'a> {
    /// T (N).
    pub t: f64,
    /// dT/dP (N/m).
    pub kk: f64,
    /// dT/ds, ns.
    pub dt_ds: &'a [f64],
}

/// The forces on the runner at node k of a sleeve (`k` an inner node:
/// segments k - 1 and k beside it), with their gradients when `grad`.
#[must_use]
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the module's formulas"
)]
pub fn forces(
    ev: &SleeveEval,
    law: [&SegLaw; 2],
    k: usize,
    sizes: (usize, usize, usize),
    grad: bool,
) -> Forces {
    let (nq, ns, nr) = sizes;
    let r = ev.r;
    let mut out = Forces {
        fz: 0.0,
        ft: 0.0,
        n: 0.0,
        dfz: Grad::zeros(0, 0, 0),
        dft: Grad::zeros(0, 0, 0),
        dn: Grad::zeros(0, 0, 0),
    };
    if grad {
        out.dfz = Grad::zeros(nq, ns, nr);
        out.dft = Grad::zeros(nq, ns, nr);
        out.dn = Grad::zeros(nq, ns, nr);
    }
    // side 0: segment k - 1 (the runner its second node), side 1: segment k (its first)
    for (side, j) in [k - 1, k].into_iter().enumerate() {
        let sg = &ev.segs[j];
        let lw = law[side];
        let (t, s, phi, p) = (lw.t, sg.s, sg.phi, sg.p);
        let (c, d, th) = (sg.c(), sg.d(r), sg.th(r));
        let (pull, tq, nn) = (t * c, t * d, t * th);
        // F_z = pull_k - pull_{k-1}; F_t = (tq_{k-1} - tq_k) / r; N = nn_{k-1} + nn_k
        let (wz, wt) = if side == 0 {
            (-1.0, 1.0 / r)
        } else {
            (1.0, -1.0 / r)
        };
        out.fz += wz * pull;
        out.ft += wt * tq;
        out.n += nn;
        if !grad || p <= 0.0 {
            continue;
        }
        let p3 = p * p * p;
        let rp = r * phi;
        // dS and dphi over the unknowns
        let mut gs = Grad::zeros(nq, ns, nr);
        let mut gphi = Grad::zeros(nq, ns, nr);
        gs.q.copy_from_slice(&sg.ds_dq);
        gphi.q.copy_from_slice(&sg.dphi_dq);
        for &(col, a, b) in &sg.rz {
            gs.rz[col] += a;
            gphi.rz[col] += b;
        }
        // dT = kk dP + dT/ds ds, dP = c dS + d dphi
        let mut gt = Grad::zeros(nq, ns, nr);
        gt.axpy(lw.kk * c, &gs);
        gt.axpy(lw.kk * d, &gphi);
        gt.s.copy_from_slice(lw.dt_ds);
        // pull = T c: dc/dS = (r phi)^2 / P^3, dc/dphi = -S r^2 phi / P^3
        let mut g = Grad::zeros(nq, ns, nr);
        g.axpy(c, &gt);
        g.axpy(t * rp * rp / p3, &gs);
        g.axpy(-t * s * r * rp / p3, &gphi);
        out.dfz.axpy(wz, &g);
        // tq = T d: dd/dS = -r^2 phi S / P^3, dd/dphi = r^2 S^2 / P^3
        let mut g = Grad::zeros(nq, ns, nr);
        g.axpy(d, &gt);
        g.axpy(-t * r * rp * s / p3, &gs);
        g.axpy(t * r * r * s * s / p3, &gphi);
        out.dft.axpy(wt, &g);
        // nn = T th: dth/dS = -r phi^2 S / (2 P^3), dth/dphi = r phi (2 S^2 + r^2 phi^2) / (2 P^3)
        let mut g = Grad::zeros(nq, ns, nr);
        g.axpy(th, &gt);
        g.axpy(-t * r * phi * phi * s / (2.0 * p3), &gs);
        g.axpy(t * r * phi * (2.0 * s * s + rp * rp) / (2.0 * p3), &gphi);
        out.dn.axpy(1.0, &g);
    }
    out
}

/// Segment j's whole pressure on the core, `N = T r phi^2 / P` (K.0 §4: by
/// curvature, `T sin^2(alpha) / r` over the fibre's length P; twice the
/// `T th` each of its nodes carries in [`forces`]), with its gradient over
/// the unknowns: what a sleeve's segment that declares a `bears_on` adds
/// to that node's holding bound (rung K.4, item 3).  The derivatives are
/// [`forces`]' for `T th`, doubled: dT = kk dP + dT/ds ds, dP = c dS + d
/// dphi, d(r phi^2 / P)/dS = -r phi^2 S / P^3, d(r phi^2 / P)/dphi = r phi
/// (2 S^2 + r^2 phi^2) / P^3.
#[must_use]
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the module's formulas"
)]
pub fn pressure(
    ev: &SleeveEval,
    law: &SegLaw,
    j: usize,
    sizes: (usize, usize, usize),
) -> (f64, Grad) {
    let (nq, ns, nr) = sizes;
    let r = ev.r;
    let sg = &ev.segs[j];
    let (t, s, phi, p) = (law.t, sg.s, sg.phi, sg.p);
    let geo = 2.0 * sg.th(r);
    let mut g = Grad::zeros(nq, ns, nr);
    if p <= 0.0 {
        return (t * geo, g);
    }
    let p3 = p * p * p;
    let rp = r * phi;
    let (c, d) = (sg.c(), sg.d(r));
    let mut gs = Grad::zeros(nq, ns, nr);
    let mut gphi = Grad::zeros(nq, ns, nr);
    gs.q.copy_from_slice(&sg.ds_dq);
    gphi.q.copy_from_slice(&sg.dphi_dq);
    for &(col, a, b) in &sg.rz {
        gs.rz[col] += a;
        gphi.rz[col] += b;
    }
    let mut gt = Grad::zeros(nq, ns, nr);
    gt.axpy(law.kk * c, &gs);
    gt.axpy(law.kk * d, &gphi);
    gt.s.copy_from_slice(law.dt_ds);
    g.axpy(geo, &gt);
    g.axpy(-t * r * phi * phi * s / p3, &gs);
    g.axpy(t * r * phi * (2.0 * s * s + rp * rp) / p3, &gphi);
    (t * geo, g)
}
