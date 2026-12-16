//! A cable's route at coordinates q: `TendonSolver._compile`'s node frames,
//! `_geometry` with its tangent iteration, `_wrap`, `_drum`,
//! `_commit_refs` and `_s_nodes` of the Python engine's `involve/tendon.py`.
//!
//! Frames and signs, exactly as tendon.py states them:
//!
//! - A node is fixed to a body; its `point` (and a wrap's or drum's `axis`
//!   and `ref`) is in that body's frame, carried into the world by the
//!   body's pose at q ([`crate::pose`]).
//! - `end` {point}: the cord ends there.  `via` {point, normal?, turns?}: a
//!   hole the cord passes through, bending by the angle between its two
//!   spans; `turns` whole turns round the body there add 2 pi each to its
//!   capstan angle, not to its length.
//! - `wrap` {point, axis, radius, ref?, turns?}: round a cylinder, the
//!   cord's CENTRE at `radius` from the axis through `point`.  **The cord
//!   turns positively about `axis`** (right-hand rule) going from the
//!   cable's first node to its last.  Angles about the axis are measured in
//!   the plane normal to it from `e1` (the `ref` projected off the axis, or
//!   [`crate::pose::perp`] of the axis) toward `e2 = axis x e1`; the axial
//!   coordinate z is along `axis` from `point`.  The tangent points are the
//!   2-D tangent construction in that plane from the neighbours' projections
//!   (in-tangent at `atan2 + acos(R / r)`, out-tangent at `atan2 - acos(R /
//!   r)`), and the walk across the wrap is a helix: unrolled, the path from
//!   the previous neighbour to the next is straight, its slope
//!   `kk = (z_b - z_a) / (h_a + R dth + h_b)`.  Its arc is split at a marker
//!   at a fixed angle `tm` on the body (its mid-arc at the lay), the
//!   boundary between the wrap's two segments.
//! - `drum` {point, axis, ref?, radius, pitch, anchor, z, wound}: a winding,
//!   at the cable's first or last node.  From its anchor (angle `anchor`
//!   about `axis` from `ref`, axial place `z`) the cord runs **positively
//!   about `axis` along a helix of `pitch`** (axial advance a turn, m,
//!   signed along `axis`: `cz = pitch / 2 pi` a radian) to its take-off at
//!   angle psi, `atan2 - acos(r / rho)` toward the free neighbour, where
//!   the free span leaves tangentially.  `wound` (rad) chooses the turn at
//!   the lay: psi is taken nearest `anchor + wound`.  The wound length is
//!   `xs (psi - anchor)`, `xs = hypot(r, cz)` the helix's length a radian.
//! - Lengths and their derivatives.  A segment's length is its straight
//!   span (and a wrap's arc to its marker on each side it touches); its row
//!   `G` of d(length)/dq is `u . (J_b(B) - J_a(A))` over its span, u the
//!   span's direction - the wrap's arc adds nothing (the tangent point is
//!   the stationary point of span plus arc, so the envelope theorem leaves
//!   the span's term alone), the drum's take-off adds its own motion,
//!   `(w . X') dpsi/dq`, with `dpsi/dq = grad psi . (J_P(P) - J_drum(P))`.
//!   `dL0` is the drum segment's rest length's q-dependent part,
//!   `-xs dpsi/dq` (the wound cord's at the laid strain is divided in by
//!   the caller, as `_evaluate` does).
//!
//! The branch references ([`Branch`]) are the `refs` the solver commits
//! after each accepted step: a wrap's (tin, dth, tm) and a drum's psi, so
//! an angle keeps its turn from step to step (`_near`).  The warm start
//! ([`Warm`]) is the last evaluation's tangent points, committed or not, as
//! `TendonSolver._tan` keeps them.

use crate::consts::{INSIDE_EPS, TANGENT_MAX, TANGENT_TOL};
use crate::num::{
    V3, add, cross, div, dot, norm, py_hypot, py_max, py_min, py_mod, scale, sub, vecmat_into,
};
use crate::pose::{Frame, GeomError, Pose, near, perp, unit};

const TAU: f64 = 2.0 * std::f64::consts::PI;

/// A curved node's circle in its body's frame: centre, unit axis, the
/// in-plane basis e1, e2 (e2 = axis x e1) and the cord's centre radius.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Circle {
    /// The centre on the axis (`point`), body frame.
    pub c: V3,
    /// The unit axis, body frame.
    pub a: V3,
    /// Where angles are measured from, body frame.
    pub e1: V3,
    /// `a x e1`.
    pub e2: V3,
    /// The cord's centre radius (m).
    pub r: f64,
}

impl Circle {
    /// `_compile`'s frame of a wrap or drum: the axis made unit, `e1` the
    /// `ref` with its axial part removed and made unit (or `_perp(axis)`
    /// without one), `e2 = axis x e1`.
    ///
    /// # Errors
    ///
    /// A zero axis, or a `ref` along the axis.
    pub fn new(
        point: V3,
        axis: V3,
        reference: Option<V3>,
        radius: f64,
    ) -> Result<Circle, GeomError> {
        let zero = || GeomError("a zero direction".into());
        let a = unit(axis).ok_or_else(zero)?;
        let e1 = match reference {
            None => perp(a),
            Some(r) => unit(sub(r, scale(dot(r, a), a))).ok_or_else(zero)?,
        };
        Ok(Circle {
            c: point,
            a,
            e1,
            e2: cross(a, e1),
            r: radius,
        })
    }
}

/// A drum's winding: the pitch a radian, the anchor, the wound angle at the
/// lay and the helix's length a radian.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Winding {
    /// `pitch / 2 pi` (m a radian, signed along the axis).
    pub cz: f64,
    /// The anchor's angle from e1 (rad).
    pub psi_a: f64,
    /// The anchor's axial place (m).
    pub z_a: f64,
    /// The angle wound from the anchor to the take-off at the lay (rad).
    pub wound0: f64,
    /// `hypot(r, cz)`: the helix's length a radian (m).
    pub xs: f64,
}

/// A node's own geometry (`_compile`'s node dict, its body apart).
#[derive(Clone, Debug, PartialEq)]
pub enum NodeGeom {
    /// The cord's end: a point, and a hole's normal if given.
    End {
        /// Body frame.
        p: V3,
        /// Unit, body frame.
        normal: Option<V3>,
    },
    /// A hole or fairlead.
    Via {
        /// Body frame.
        p: V3,
        /// Unit, body frame: the way the cord passes through (`route_fold`'s).
        normal: Option<V3>,
        /// Whole turns round the body there (a capstan anchor).
        turns: i64,
    },
    /// Round a cylinder.
    Wrap {
        /// Its circle.
        circle: Circle,
        /// Whole turns besides the arc.
        turns: i64,
    },
    /// A winding on a drum, at the route's first or last node.
    Drum {
        /// Its circle.
        circle: Circle,
        /// Its helix and anchor.
        winding: Winding,
    },
}

/// One node of a route: the index of its body (into the frames and poses)
/// and its geometry.
#[derive(Clone, Debug, PartialEq)]
pub struct RouteNode {
    /// The body's index.
    pub body: usize,
    /// The node's geometry in that body's frame.
    pub geom: NodeGeom,
}

impl RouteNode {
    /// A wrap or drum node's circle.
    #[must_use]
    pub fn circle(&self) -> Option<&Circle> {
        match &self.geom {
            NodeGeom::Wrap { circle, .. } | NodeGeom::Drum { circle, .. } => Some(circle),
            _ => None,
        }
    }

    /// Whether it is a wrap or a drum (a curved node: its points are found
    /// by the tangent iteration).
    #[must_use]
    pub fn curved(&self) -> bool {
        self.circle().is_some()
    }
}

/// `_compile`'s drum fields: `cz = pitch / 2 pi`, `xs = hypot(r, cz)`.
#[must_use]
pub fn winding(radius: f64, pitch: f64, anchor: f64, z: f64, wound: f64) -> Winding {
    let cz = pitch / TAU;
    Winding {
        cz,
        psi_a: anchor,
        z_a: z,
        wound0: wound,
        xs: py_hypot(radius, cz),
    }
}

/// A node's branch reference (`refs[cable][(kind, k)]`): what keeps an
/// angle on its turn from one evaluation to the next.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Branch {
    /// A wrap's (tin, dth, tm): the in-tangent's angle, the arc's angle and
    /// the marker's angle (the marker never moves after the lay).
    Wrap {
        /// The in-tangent's angle (rad).
        t: f64,
        /// The wrap's angle (rad).
        d: f64,
        /// The marker's angle (rad).
        tm: f64,
    },
    /// A drum's take-off angle psi (rad).
    Drum(f64),
}

/// A route's branch references, one slot a node (None at ends and vias).
pub type Refs = Vec<Option<Branch>>;

/// The warm start: each curved node's (in, out) tangent points from the
/// last evaluation (None elsewhere).
pub type Warm = Vec<Option<(V3, V3)>>;

/// One node's world data at q (`_geometry`'s `W[k]`).  Fields a node kind
/// does not have are left zero (or false).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NodeWorld {
    /// Where the cord arrives (an end's or via's point; a wrap's in-tangent
    /// point; a drum's take-off).
    pub inp: V3,
    /// Where it leaves (the same, but a wrap's out-tangent point).
    pub out: V3,
    /// An end's or via's point.
    pub x: V3,
    /// An end's or via's normal in the world, if it has one.
    pub normal: Option<V3>,
    /// A curved node's centre, axis and basis in the world.
    pub c: V3,
    /// The axis (world).
    pub a: V3,
    /// e1 (world).
    pub e1: V3,
    /// e2 (world).
    pub e2: V3,
    /// A wrap's marker point.
    pub m: V3,
    /// A wrap's arc from the in-tangent to the marker (m).
    pub arc_in: f64,
    /// A wrap's arc from the marker to the out-tangent (m).
    pub arc_out: f64,
    /// A wrap's capstan angle, `dth / sf` (rad).
    pub cap: f64,
    /// A wrap's angle in its plane (rad; negative: unwrapped).
    pub dth: f64,
    /// A wrap's in-tangent angle (rad).
    pub tin: f64,
    /// A wrap's or drum's neighbour on or inside its circle.
    pub inside: bool,
    /// A wrap's branch to commit: (tin, dth, tm).
    pub wref: (f64, f64, f64),
    /// A drum's helix tangent at the take-off, `r e_t + cz a`.
    pub xp: V3,
    /// A drum's d(psi)/d(neighbour's position), world.
    pub gpsi: V3,
    /// A drum's take-off angle (rad).
    pub psi: f64,
    /// A via's bend between its spans (rad).
    pub bend: f64,
    /// A via's incoming unit direction.
    pub ui: V3,
    /// A via's outgoing unit direction.
    pub uo: V3,
}

/// One straight span of a route (`_geometry`'s `spans`): segment j from A
/// (on body a) to B (on body b), its unit direction and length.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Span {
    /// The segment.
    pub j: usize,
    /// The body A is on.
    pub body_a: usize,
    /// The span's start.
    pub a: V3,
    /// The body B is on.
    pub body_b: usize,
    /// The span's end.
    pub b: V3,
    /// `(B - A) / L` (zero when L = 0).
    pub u: V3,
    /// Its length (m).
    pub len: f64,
}

/// A drum end's take-off (`_geometry`'s `drum[k]`).
#[derive(Clone, Debug, PartialEq)]
pub struct DrumTakeoff {
    /// The node (0 or K).
    pub k: usize,
    /// The segment it pays into (0 or K - 1).
    pub j: usize,
    /// d(psi)/dq, one a coordinate.
    pub dpsi: Vec<f64>,
    /// The wound length, `xs (psi - anchor)` (m).
    pub wound: f64,
}

/// A route's geometry at q (`_geometry`'s per-cable output; its default
/// is empty, the storage [`RouteStore`] starts from).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CableGeometry {
    /// Each node's world data.
    pub w: Vec<NodeWorld>,
    /// Each segment's length (m): its span and its wraps' arcs to their
    /// markers.
    pub ell: Vec<f64>,
    /// `d(ell_j)/dq`, K rows of nq, row-major.
    pub g: Vec<f64>,
    /// The q-dependent part of each segment's rest length, d/dq (a drum
    /// segment's `-xs dpsi/dq`), K rows of nq.
    pub dl0: Vec<f64>,
    /// Each node's turn: a wrap's capstan angle, a via's bend plus its whole
    /// turns, zero at the ends (K + 1).
    pub theta: Vec<f64>,
    /// The straight spans, one a segment.
    pub spans: Vec<Span>,
    /// The drum ends' take-offs.
    pub drums: Vec<DrumTakeoff>,
    /// The route's polyline (the output's and the route check's points).
    pub pts: Vec<V3>,
    /// The segment each polyline point belongs to.
    pub pseg: Vec<usize>,
    /// The branch references as this evaluation left them (the lay's at
    /// init; the input's otherwise: an evaluation never moves the committed
    /// branch).
    pub refs: Refs,
    /// The tangent points this evaluation found (the next one's warm start).
    pub warm: Warm,
    /// The number of coordinates (the width of g and dl0).
    pub nq: usize,
    /// The twisted segment at this evaluation (rung J.3, 1.9.0;
    /// [`CableGeometry::twisted`]): None for every route without one, which
    /// is every route [`cable_geometry`] builds.
    pub twist: Option<crate::twist::TwistEval>,
    /// A sleeve's pull a unit tension puts on each segment's second node
    /// (rung K.3, 1.10.0: `(S / P) u` along its axis, the tendon crate's
    /// runner sets it, one a segment); empty for every other route, whose
    /// pull is its span's direction or its twisted segment's.
    pub axial: Vec<V3>,
}

impl CableGeometry {
    /// Segment j's row of `g`.
    #[must_use]
    pub fn g_row(&self, j: usize) -> &[f64] {
        &self.g[j * self.nq..(j + 1) * self.nq]
    }

    /// Segment j's row of `dl0`.
    #[must_use]
    pub fn dl0_row(&self, j: usize) -> &[f64] {
        &self.dl0[j * self.nq..(j + 1) * self.nq]
    }

    /// Rung J.3 (1.9.0): segment 0, between the route's two `end` nodes,
    /// made the twisted segment `tw` - its length the helix's, its row of
    /// `g` the helix's dP/dq, its polyline the fibre's line in `pieces`
    /// pieces ([`crate::twist::TwistEval::helix`]), every point on
    /// segment 0.  Its straight span stays the chord between the tie
    /// points (what a run-out is read by); its force on the bodies is
    /// [`CableGeometry::pull`].
    pub fn twisted(&mut self, tw: crate::twist::TwistEval, pieces: usize) {
        self.ell[0] = tw.len;
        let row = tw.row();
        self.g[..self.nq].copy_from_slice(&row);
        self.pts = tw.helix(pieces);
        self.pseg = vec![0; self.pts.len()];
        self.twist = Some(tw);
    }

    /// The force a unit tension in span `sp`'s segment puts on the span's
    /// second body (its negative on the first): the span's direction, or a
    /// twisted segment's pull along its axis (rung J.3).
    #[must_use]
    pub fn pull(&self, sp: &Span) -> V3 {
        if let Some(w) = self.axial.get(sp.j) {
            return *w;
        }
        match &self.twist {
            Some(tw) if sp.j == 0 => tw.pull(),
            _ => sp.u,
        }
    }

    /// `_commit_refs` for this cable: each wrap's (tin, dth, tm) and each
    /// drum's psi from this evaluation, to be the next evaluations' branch.
    #[must_use]
    pub fn commit_refs(&self, nodes: &[RouteNode]) -> Refs {
        nodes
            .iter()
            .zip(&self.w)
            .map(|(n, w)| match n.geom {
                NodeGeom::Wrap { .. } => Some(Branch::Wrap {
                    t: w.wref.0,
                    d: w.wref.1,
                    tm: w.wref.2,
                }),
                NodeGeom::Drum { .. } => Some(Branch::Drum(w.psi)),
                _ => None,
            })
            .collect()
    }
}

/// `_wrap`: one wrap's tangent points from its neighbours A (where the cord
/// comes from) and B (where it goes), into `w` (whose c, a, e1, e2 are the
/// circle in the world).  At `init` the branch is chosen from the angles
/// themselves (re-chosen on every pass of the tangent iteration) and
/// written to `nref`; otherwise `nref` holds the committed branch, which
/// the evaluation does not move.
///
/// # Panics
///
/// When `init` is false and `nref` holds no wrap branch: a caller's bug
/// ([`cable_geometry`] inits every node first, and a node's kind is fixed).
#[expect(
    clippy::cast_precision_loss,
    reason = "counts, indices and whole turns far below 2^53: exact in f64"
)]
pub fn wrap(
    r: f64,
    turns: i64,
    w: &mut NodeWorld,
    a_pt: V3,
    b_pt: V3,
    nref: &mut Option<Branch>,
    init: bool,
) {
    let (c, ax, e1, e2) = (w.c, w.a, w.e1, w.e2);
    let (da, db) = (sub(a_pt, c), sub(b_pt, c));
    let (xa, ya, za) = (dot(da, e1), dot(da, e2), dot(da, ax));
    let (xb, yb, zb) = (dot(db, e1), dot(db, e2), dot(db, ax));
    let (ra, rb) = (py_hypot(xa, ya), py_hypot(xb, yb));
    let rin = r * (1.0 + INSIDE_EPS);
    let inside = ra <= rin || rb <= rin;
    let (ra, rb) = (py_max(ra, rin), py_max(rb, rin));
    let (ha, hb) = ((ra * ra - r * r).sqrt(), (rb * rb - r * r).sqrt());
    let tin = ya.atan2(xa) + (r / ra).acos();
    let tout = yb.atan2(xb) - (r / rb).acos();
    if init {
        let d = py_mod(tout - tin, TAU) + TAU * turns as f64;
        *nref = Some(Branch::Wrap {
            t: tin,
            d,
            tm: tin + d / 2.0,
        });
    }
    #[expect(
        clippy::panic,
        reason = "cable_geometry inits every node's branch on its first call and a node's kind \
                  never changes: a missing or foreign branch is a caller's bug (# Panics)"
    )]
    let Some(Branch::Wrap {
        t: t_ref,
        d: d_ref,
        tm,
    }) = *nref
    else {
        panic!("a wrap evaluated without its branch (init first)");
    };
    let tin = near(tin, t_ref);
    let dth = near(tout - tin, d_ref);
    let den = ha + r * dth + hb;
    let kk = if den > 0.0 { (zb - za) / den } else { 0.0 };
    let (zi, zo) = (za + kk * ha, zb - kk * hb);
    let sf = (1.0 + kk * kk).sqrt();
    let to = tin + dth;
    let at = |t: f64, z: f64| {
        add(
            add(c, scale(r, add(scale(t.cos(), e1), scale(t.sin(), e2)))),
            scale(z, ax),
        )
    };
    w.inp = at(tin, zi);
    w.out = at(to, zo);
    let zm = zi + kk * r * (tm - tin);
    w.m = at(tm, zm);
    w.arc_in = sf * r * (tm - tin);
    w.arc_out = sf * r * (to - tm);
    w.cap = dth / sf;
    w.dth = dth;
    w.inside = inside;
    w.tin = tin;
    w.wref = (tin, dth, tm);
    // the committed branch stays until commit
    *nref = Some(Branch::Wrap {
        t: t_ref,
        d: d_ref,
        tm,
    });
}

/// `_drum`: a drum's take-off toward its free neighbour P, into `w` (whose
/// c, a, e1, e2 are the circle in the world): psi, the take-off point (in =
/// out), the helix tangent X' and grad psi.  At `init` the turn is the one
/// nearest `anchor + wound`; otherwise the committed psi in `nref`.
///
/// # Panics
///
/// When `init` is false and `nref` holds no drum branch: a caller's bug
/// ([`cable_geometry`] inits every node first, and a node's kind is fixed).
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
)]
pub fn drum(
    r: f64,
    wd: &Winding,
    w: &mut NodeWorld,
    p_pt: V3,
    nref: &mut Option<Branch>,
    init: bool,
) {
    let (c, ax, e1, e2) = (w.c, w.a, w.e1, w.e2);
    let d = sub(p_pt, c);
    let (x, y) = (dot(d, e1), dot(d, e2));
    let rin = r * (1.0 + INSIDE_EPS);
    let rho = py_max(py_hypot(x, y), rin);
    let al = y.atan2(x);
    let psi = al - (r / rho).acos();
    if init {
        *nref = Some(Branch::Drum(near(psi, wd.psi_a + wd.wound0)));
    }
    #[expect(
        clippy::panic,
        reason = "cable_geometry inits every node's branch on its first call and a node's kind \
                  never changes: a missing or foreign branch is a caller's bug (# Panics)"
    )]
    let Some(Branch::Drum(pref)) = *nref else {
        panic!("a drum evaluated without its branch (init first)");
    };
    let psi = near(psi, pref);
    let (cs, sn) = (psi.cos(), psi.sin());
    let er = add(scale(cs, e1), scale(sn, e2));
    let et = add(scale(-sn, e1), scale(cs, e2));
    let pt = add(
        add(c, scale(r, er)),
        scale(wd.z_a + wd.cz * (psi - wd.psi_a), ax),
    );
    w.inp = pt;
    w.out = pt;
    w.xp = add(scale(r, et), scale(wd.cz, ax));
    let (ca, sa) = (al.cos(), al.sin());
    let erp = add(scale(ca, e1), scale(sa, e2));
    let etp = add(scale(-sa, e1), scale(ca, e2));
    w.gpsi = sub(
        div(etp, rho),
        scale(r / (rho * (rho * rho - r * r).sqrt()), erp),
    );
    w.psi = psi;
    w.inside = py_hypot(x, y) <= rin;
}

/// The velocity of bodies' points per unit coordinate rate, as a route's
/// Jacobians read it: a scene's frames, every joint on the world (`[Frame]`,
/// the bits of before rung M.4b), or a tree of serial joints at its
/// coordinates ([`crate::chain::Kin`]).
pub trait PointRates {
    /// For each coordinate that moves body b's point at world x, `f(its
    /// index, u . its velocity per unit rate)`.
    fn each_vel(&self, b: usize, x: V3, u: V3, f: impl FnMut(usize, f64));
    /// `jac(b, x)`: the 3 x nq Jacobian of body b's point at world x.
    fn jac(&self, b: usize, x: V3, nq: usize) -> [Vec<f64>; 3];
    /// [`PointRates::jac`] written into `out`'s three rows, each resized to
    /// nq: the same values, in storage the caller keeps between calls (rung
    /// AL.8: a drum's two Jacobians were six allocations an evaluation).
    fn jac_into(&self, b: usize, x: V3, nq: usize, out: &mut [Vec<f64>; 3]);
}

impl PointRates for [Frame] {
    fn each_vel(&self, b: usize, x: V3, u: V3, mut f: impl FnMut(usize, f64)) {
        if let Some(i) = self[b].dof {
            f(i, self[b].vel(x, u));
        }
    }

    fn jac(&self, b: usize, x: V3, nq: usize) -> [Vec<f64>; 3] {
        self[b].jac(x, nq)
    }

    fn jac_into(&self, b: usize, x: V3, nq: usize, out: &mut [Vec<f64>; 3]) {
        self[b].jac_into(x, nq, out);
    }
}

impl PointRates for Vec<Frame> {
    fn each_vel(&self, b: usize, x: V3, u: V3, f: impl FnMut(usize, f64)) {
        self.as_slice().each_vel(b, x, u, f);
    }

    fn jac(&self, b: usize, x: V3, nq: usize) -> [Vec<f64>; 3] {
        self.as_slice().jac(b, x, nq)
    }

    fn jac_into(&self, b: usize, x: V3, nq: usize, out: &mut [Vec<f64>; 3]) {
        self.as_slice().jac_into(b, x, nq, out);
    }
}

impl PointRates for crate::chain::Kin<'_> {
    fn each_vel(&self, b: usize, x: V3, u: V3, mut f: impl FnMut(usize, f64)) {
        crate::chain::Kin::each_vel(self, b, x, u, &mut f);
    }

    fn jac(&self, b: usize, x: V3, nq: usize) -> [Vec<f64>; 3] {
        crate::chain::Kin::jac(self, b, x, nq)
    }

    fn jac_into(&self, b: usize, x: V3, nq: usize, out: &mut [Vec<f64>; 3]) {
        crate::chain::Kin::jac_into(self, b, x, nq, out);
    }
}

/// `_geometry` for one cable: the route at coordinates q, given every
/// body's frame and pose at q (`poses[i] = frames[i].pose(q)`).
///
/// `refs` is the committed branch (None: init, the branch chosen from the
/// route itself, as at the lay); `warm` the last evaluation's tangent points
/// (None: start from the centres).  Where the iteration starts changes
/// nothing but the last bits: it stops when no tangent point moves by
/// `TANGENT_TOL` in a pass, or after `TANGENT_MAX` passes.
///
/// A closed route (rung AB.4, 1.18.0: a belt) is laid by
/// [`closed_cable_geometry`], to which this hands it: a route whose first
/// node is a `via` or a `wrap`.  An open route's first node is always an
/// `end` or a `drum` (the scene reader refuses anything else there, and a
/// `via` or a `wrap` first only on a closed cord), so no open route takes
/// that branch and its arithmetic is as it was; the solver, the viewer's lay
/// and the design check's stroke, which call this on every cord of a model,
/// each lay a belt as a belt, none indexing a node before node 0.
#[must_use]
pub fn cable_geometry<J: PointRates + ?Sized>(
    nodes: &[RouteNode],
    frames: &J,
    poses: &[Pose],
    nq: usize,
    refs: Option<&[Option<Branch>]>,
    warm: Option<&[Option<(V3, V3)>]>,
) -> CableGeometry {
    cable_geometry_in(
        nodes,
        frames,
        poses,
        nq,
        refs,
        warm,
        &mut RouteStore::default(),
    )
}

/// What a caller keeps between one cable's route evaluations so that the
/// next one allocates nothing it already had (rung AL.8, 1.26.0's item 3):
/// a discarded evaluation's geometry, whose Vecs [`cable_geometry_in`]
/// clears and refills, and the drums' two Jacobians' rows.  Storage only:
/// every value is written as a fresh `vec![0.0; n]` or `collect` would
/// write it, in the same order, so a route's bits do not depend on what the
/// store held (`a_reused_store_gives_the_routes_bits` holds that).  The
/// solver keeps one store for all its cables, and the spare routes in a Vec
/// beside it, empty between uses, one handed to the store for the cable
/// being laid (the solver's `Store`); AL.1's profile had the route's
/// allocations at about a third of r4's blocks, one evaluation's Vecs freed
/// and allocated again at the next.
#[derive(Debug, Default)]
pub struct RouteStore {
    /// A discarded evaluation's geometry (None: allocate afresh).  The
    /// solver puts one back when it drops an evaluation it no longer reads.
    pub spare: Option<CableGeometry>,
    /// The drum's point's Jacobian on its pulling body, then that less the
    /// drum body's (`m` of `dpsi = gpsi @ m`).
    jp: [Vec<f64>; 3],
    /// The drum body's Jacobian at the same point.
    jd: [Vec<f64>; 3],
}

/// [`cable_geometry`] in the storage `store` holds (rung AL.8): its spare
/// geometry's Vecs cleared and refilled, the drums' Jacobians in its rows.
/// The result is [`cable_geometry`]'s to the bit; a closed route
/// ([`closed_cable_geometry`]) allocates as it did and leaves the store's
/// spare where it was.
#[must_use]
#[expect(
    clippy::too_many_lines,
    reason = "one procedure in the order of the original it ports; split, its parts would pass most of its locals between them"
)]
#[expect(
    clippy::cast_precision_loss,
    reason = "counts, indices and whole turns far below 2^53: exact in f64"
)]
// one copy, called (through `cable_geometry` too) from the solver, the viewer's lay and the
// design check's stroke: inlined into each it was three, 26 KB of the binary's size budget
// (rung M.4b; the body moved here at AL.8)
#[inline(never)]
pub fn cable_geometry_in<J: PointRates + ?Sized>(
    nodes: &[RouteNode],
    frames: &J,
    poses: &[Pose],
    nq: usize,
    refs: Option<&[Option<Branch>]>,
    warm: Option<&[Option<(V3, V3)>]>,
    store: &mut RouteStore,
) -> CableGeometry {
    if nodes
        .first()
        .is_some_and(|n| matches!(n.geom, NodeGeom::Via { .. } | NodeGeom::Wrap { .. }))
    {
        return closed_cable_geometry(nodes, frames, poses, nq, refs, warm);
    }
    let init = refs.is_none();
    let kk = nodes.len() - 1; // K, the number of segments
    // the spare's storage (rung AL.8): each Vec is cleared before it is written, a twist's and a
    // sleeve's parts are dropped (the solver sets them again on the result)
    let CableGeometry {
        mut w,
        mut ell,
        mut g,
        mut dl0,
        mut theta,
        mut spans,
        mut drums,
        mut pts,
        mut pseg,
        refs: mut nref,
        warm: mut warm_out,
        ..
    } = store.spare.take().unwrap_or_default();
    // exact, as `with_capacity` sized them: a run's last evaluation outlives its steps, and
    // capacity grown by doubling there was 13 kB of r4's peak heap (AL.8's record)
    w.clear();
    w.reserve_exact(nodes.len());
    for n in nodes {
        let pose = &poses[n.body];
        let mut nw = NodeWorld::default();
        match &n.geom {
            NodeGeom::End { p, normal } | NodeGeom::Via { p, normal, .. } => {
                let x = pose.point(*p);
                nw.inp = x;
                nw.out = x;
                nw.x = x;
                nw.normal = normal.map(|v| pose.dir(v));
            }
            NodeGeom::Wrap { circle, .. } | NodeGeom::Drum { circle, .. } => {
                let c = pose.point(circle.c);
                nw.c = c;
                nw.a = pose.dir(circle.a);
                nw.e1 = pose.dir(circle.e1);
                nw.e2 = pose.dir(circle.e2);
                nw.inp = c; // replaced by the tangent iteration
                nw.out = c;
            }
        }
        w.push(nw);
    }
    let curved: Vec<usize> = (0..nodes.len()).filter(|&k| nodes[k].curved()).collect();
    nref.clear();
    nref.reserve_exact(nodes.len());
    match refs {
        Some(r) => nref.extend_from_slice(r),
        None => nref.resize(nodes.len(), None),
    }
    // The tangent points' fixed point (Gauss-Seidel over the curved nodes),
    // started from the last evaluation's (rung T.2: Newton evaluates near
    // the same state every time; from the centres it took ~4 passes, from
    // the last ~2).
    if !init && let Some(warm) = warm {
        for &k in &curved {
            if let Some((i, o)) = warm[k] {
                w[k].inp = i;
                w[k].out = o;
            }
        }
    }
    for _ in 0..TANGENT_MAX {
        let mut change = 0.0f64;
        for &k in &curved {
            match &nodes[k].geom {
                NodeGeom::Wrap { circle, turns } => {
                    let (a_pt, b_pt) = (w[k - 1].out, w[k + 1].inp);
                    let (o_in, o_out) = (w[k].inp, w[k].out);
                    wrap(circle.r, *turns, &mut w[k], a_pt, b_pt, &mut nref[k], init);
                    let (d1, d2) = (sub(w[k].inp, o_in), sub(w[k].out, o_out));
                    for v in [
                        d1[0].abs(),
                        d1[1].abs(),
                        d1[2].abs(),
                        d2[0].abs(),
                        d2[1].abs(),
                        d2[2].abs(),
                    ] {
                        change = py_max(change, v);
                    }
                }
                NodeGeom::Drum { circle, winding } => {
                    let p_pt = if k == 0 { w[1].inp } else { w[kk - 1].out };
                    let o_in = w[k].inp;
                    drum(circle.r, winding, &mut w[k], p_pt, &mut nref[k], init);
                    let d1 = sub(w[k].inp, o_in);
                    for v in [d1[0].abs(), d1[1].abs(), d1[2].abs()] {
                        change = py_max(change, v);
                    }
                }
                #[expect(
                    clippy::unreachable,
                    reason = "`curved` holds exactly the wrap and drum nodes (RouteNode::curved)"
                )]
                _ => unreachable!(),
            }
        }
        if change < TANGENT_TOL || curved.is_empty() {
            break;
        }
    }
    warm_out.clear();
    warm_out.reserve_exact(nodes.len());
    warm_out.extend((0..nodes.len()).map(|k| {
        if nodes[k].curved() {
            Some((w[k].inp, w[k].out))
        } else {
            None
        }
    }));
    // segments
    for (v, n) in [
        (&mut ell, kk),
        (&mut g, kk * nq),
        (&mut dl0, kk * nq),
        (&mut theta, kk + 1),
    ] {
        v.clear();
        v.reserve_exact(n);
        v.resize(n, 0.0);
    }
    spans.clear();
    spans.reserve_exact(kk);
    for j in 0..kk {
        let (ba, bb) = (nodes[j].body, nodes[j + 1].body);
        let (a_pt, b_pt) = (w[j].out, w[j + 1].inp);
        let d = sub(b_pt, a_pt);
        let len = dot(d, d).sqrt();
        let u = if len > 0.0 { div(d, len) } else { [0.0; 3] };
        ell[j] += len;
        frames.each_vel(bb, b_pt, u, |i, v| g[j * nq + i] += v);
        frames.each_vel(ba, a_pt, u, |i, v| g[j * nq + i] -= v);
        spans.push(Span {
            j,
            body_a: ba,
            a: a_pt,
            body_b: bb,
            b: b_pt,
            u,
            len,
        });
    }
    // the spare's take-offs' dpsi rows refilled in order (rung AL.8); `nd` counts this route's
    let mut nd = 0;
    for k in 0..nodes.len() {
        match &nodes[k].geom {
            NodeGeom::Wrap { .. } => {
                ell[k - 1] += w[k].arc_in;
                ell[k] += w[k].arc_out;
                theta[k] = w[k].cap;
            }
            NodeGeom::Via { turns, .. } => {
                let ui = sub(w[k].x, w[k - 1].out);
                let uo = sub(w[k + 1].inp, w[k].x);
                let ui = div(ui, py_max(norm(ui), 1e-300));
                let uo = div(uo, py_max(norm(uo), 1e-300));
                let bend = py_max(-1.0, py_min(1.0, dot(ui, uo))).acos();
                w[k].bend = bend;
                theta[k] = bend + TAU * *turns as f64; // a capstan's whole turns (rung T.2)
                w[k].ui = ui;
                w[k].uo = uo;
            }
            NodeGeom::Drum { winding, .. } => {
                let j = if k == 0 { 0 } else { kk - 1 };
                let p_pt = if k == 0 { w[1].inp } else { w[kk - 1].out };
                let pb = if k == 0 {
                    nodes[1].body
                } else {
                    nodes[kk - 1].body
                };
                let xt = w[k].inp;
                let wv = sub(xt, p_pt);
                let wv = div(wv, py_max(norm(wv), 1e-300));
                // dpsi = gpsi @ (jac(Pb, P) - jac(drum body, P)), the difference m written over
                // jac(Pb, P)'s rows in the store (rung AL.8; each element x - y as it was)
                let (jp, jd) = (&mut store.jp, &mut store.jd);
                frames.jac_into(pb, p_pt, nq, jp);
                frames.jac_into(nodes[k].body, p_pt, nq, jd);
                for (mr, dr) in jp.iter_mut().zip(jd.iter()) {
                    for (x, y) in mr.iter_mut().zip(dr) {
                        *x -= y;
                    }
                }
                let wound = winding.xs * (w[k].psi - winding.psi_a);
                if nd == drums.len() {
                    drums.push(DrumTakeoff {
                        k,
                        j,
                        dpsi: Vec::new(),
                        wound,
                    });
                }
                let dt = &mut drums[nd];
                (dt.k, dt.j, dt.wound) = (k, j, wound);
                nd += 1;
                vecmat_into(w[k].gpsi, [&jp[0], &jp[1], &jp[2]], &mut dt.dpsi);
                let s = dot(wv, w[k].xp);
                for (i, dp) in dt.dpsi.iter().enumerate() {
                    g[j * nq + i] += s * dp;
                    dl0[j * nq + i] = -winding.xs * dp;
                }
            }
            NodeGeom::End { .. } => {}
        }
    }
    drums.truncate(nd);
    // the polyline (output and the route check's points)
    pts.clear();
    pseg.clear();
    for k in 0..nodes.len() {
        match nodes[k].geom {
            NodeGeom::End { .. } | NodeGeom::Via { .. } => {
                pts.push(w[k].x);
                pseg.push(k.min(kk - 1));
            }
            NodeGeom::Wrap { .. } => {
                pts.extend([w[k].inp, w[k].m, w[k].out]);
                pseg.extend([k - 1, k, k]);
            }
            NodeGeom::Drum { .. } => {
                pts.push(w[k].inp);
                pseg.push(k.min(kk - 1));
            }
        }
    }
    CableGeometry {
        w,
        ell,
        g,
        dl0,
        theta,
        spans,
        drums,
        pts,
        pseg,
        refs: nref,
        warm: warm_out,
        nq,
        twist: None,
        axial: Vec::new(),
    }
}

/// `_s_nodes`: the material coordinate (rest arc length from the cable's
/// first node) at every node.  The inner nodes' are the unknowns `inner`
/// (K - 1 of them); a start drum's is its wound length at the laid strain,
/// `wound / (1 + eps_w)`, and a plain start's 0; an end drum's is
/// `S_tot - wound / (1 + eps_w)`, a plain end's the lay's `s_end`.
#[must_use]
pub fn s_nodes(
    inner: &[f64],
    start_drum: Option<(f64, f64)>,
    end_drum: Option<(f64, f64, f64)>,
    s_end: f64,
) -> Vec<f64> {
    let mut sn = Vec::new();
    s_nodes_into(&mut sn, inner, start_drum, end_drum, s_end);
    sn
}

/// [`s_nodes`] written into `sn` (cleared first; rung AL.8).
pub fn s_nodes_into(
    sn: &mut Vec<f64>,
    inner: &[f64],
    start_drum: Option<(f64, f64)>,
    end_drum: Option<(f64, f64, f64)>,
    s_end: f64,
) {
    let k = inner.len() + 1;
    sn.clear();
    sn.reserve_exact(k + 1);
    sn.resize(k + 1, 0.0);
    sn[1..k].copy_from_slice(inner);
    sn[0] = match start_drum {
        Some((wound, eps_w)) => wound / (1.0 + eps_w),
        None => 0.0,
    };
    sn[k] = match end_drum {
        Some((wound, eps_w, stot)) => stot - wound / (1.0 + eps_w),
        None => s_end,
    };
}

/// The segments' rest lengths from the nodes' material coordinates,
/// `L0_j = s_(j+1) - s_j` (`np.diff`).
#[must_use]
pub fn rest_lengths(sn: &[f64]) -> Vec<f64> {
    let mut l0 = Vec::new();
    rest_lengths_into(&mut l0, sn);
    l0
}

/// [`rest_lengths`] written into `l0` (cleared first; rung AL.8).
pub fn rest_lengths_into(l0: &mut Vec<f64>, sn: &[f64]) {
    l0.clear();
    l0.reserve_exact(sn.len().saturating_sub(1));
    l0.extend(sn.windows(2).map(|p| p[1] - p[0]));
}

/// `d(L0_j)/d(inner_i)`: +1 where node i + 1 ends segment j, -1 where it
/// starts it (`_evaluate`'s dPds pattern before its factor `kk lam`).
#[must_use]
pub fn rest_length_ds(j: usize, i: usize) -> f64 {
    if i == j {
        1.0
    } else if i + 1 == j {
        -1.0
    } else {
        0.0
    }
}

/// `d(L0_j)/dq`: a drum segment's `dl0` row over `1 + eps_w`, the wound cord
/// leaving at its laid strain (`_evaluate`'s `dL0[d["j"]] /= 1.0 + eps_w`);
/// zero for every other segment.
#[must_use]
pub fn rest_length_dq(geo: &CableGeometry, eps_w: &[(usize, f64)]) -> Vec<f64> {
    let mut out = Vec::new();
    rest_length_dq_into(&mut out, geo, eps_w);
    out
}

/// [`rest_length_dq`] written into `out` (its storage reused; rung AL.8).
pub fn rest_length_dq_into(out: &mut Vec<f64>, geo: &CableGeometry, eps_w: &[(usize, f64)]) {
    out.clear();
    out.reserve_exact(geo.dl0.len());
    out.extend_from_slice(&geo.dl0);
    for d in &geo.drums {
        let ew = eps_w
            .iter()
            .find(|(k, _)| *k == d.k)
            .map_or(0.0, |(_, e)| *e);
        for v in &mut out[d.j * geo.nq..(d.j + 1) * geo.nq] {
            *v /= 1.0 + ew;
        }
    }
}

/// One node's world data before the tangent iteration (a closed route's;
/// [`cable_geometry`] builds the same inline): a point node's point and
/// normal, a curved node's circle carried into the world, its tangent
/// points started at the centre.
fn node_world(n: &RouteNode, pose: &Pose) -> NodeWorld {
    let mut nw = NodeWorld::default();
    match &n.geom {
        NodeGeom::End { p, normal } | NodeGeom::Via { p, normal, .. } => {
            let x = pose.point(*p);
            nw.inp = x;
            nw.out = x;
            nw.x = x;
            nw.normal = normal.map(|v| pose.dir(v));
        }
        NodeGeom::Wrap { circle, .. } | NodeGeom::Drum { circle, .. } => {
            let c = pose.point(circle.c);
            nw.c = c;
            nw.a = pose.dir(circle.a);
            nw.e1 = pose.dir(circle.e1);
            nw.e2 = pose.dir(circle.e2);
            nw.inp = c;
            nw.out = c;
            nw.x = c;
        }
    }
    nw
}

/// Rung AB.3 (1.18.0): [`cable_geometry`] for a closed route, a belt
/// (`closed: true`): n nodes and n segments, segment j from node j to node
/// `(j + 1) % n`, so the last, segment n - 1, runs from node n - 1 back to
/// node 0, and every node is an inner node.  A wrap's neighbours are the
/// nodes before and after it round the loop: node 0's are node n - 1 (where
/// the cord comes from) and node 1 (where it goes).  Everything else is the
/// open route's, called through the same [`wrap`]: a segment's length is
/// its span and its wraps' arcs to their markers (a wrap's in-arc on the
/// segment before it, `(k + n - 1) % n`, its out-arc on segment k), its row
/// of `g` the span's `u . (J_b(B) - J_a(A))`, `theta` one a node (a wrap's
/// capstan angle, a via's bend and turns).  The polyline is closed: its
/// first point is repeated at its end, on segment n - 1, so a reader draws
/// the loop without knowing it is one.
///
/// The open function is left as it is (a golden byte of an open cord moves
/// with no change to it); this is its sibling, which a closed cord calls
/// instead.  The scene reader refuses an `end`, a `drum` and a runner on a
/// closed cord (rung AB.2), so only `via` and `wrap` nodes reach here; were
/// an `end` or a `drum` passed, it is taken as a fixed point (a drum's at
/// its centre), never a panic.
#[must_use]
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
)]
#[expect(
    clippy::too_many_lines,
    reason = "the open route's procedure in its order, its neighbours taken round the loop"
)]
#[expect(
    clippy::cast_precision_loss,
    reason = "counts, indices and whole turns far below 2^53: exact in f64"
)]
#[inline(never)]
pub fn closed_cable_geometry<J: PointRates + ?Sized>(
    nodes: &[RouteNode],
    frames: &J,
    poses: &[Pose],
    nq: usize,
    refs: Option<&[Option<Branch>]>,
    warm: Option<&[Option<(V3, V3)>]>,
) -> CableGeometry {
    let init = refs.is_none();
    let n = nodes.len(); // K = n segments
    let prev = |k: usize| (k + n - 1) % n;
    let next = |k: usize| (k + 1) % n;
    let mut w: Vec<NodeWorld> = nodes
        .iter()
        .map(|x| node_world(x, &poses[x.body]))
        .collect();
    // only the wraps are iterated: the reader keeps a drum off a closed route
    let wraps: Vec<usize> = (0..n)
        .filter(|&k| matches!(nodes[k].geom, NodeGeom::Wrap { .. }))
        .collect();
    let mut nref: Refs = match refs {
        Some(r) => r.to_vec(),
        None => vec![None; n],
    };
    if !init && let Some(warm) = warm {
        for &k in &wraps {
            if let Some((i, o)) = warm[k] {
                w[k].inp = i;
                w[k].out = o;
            }
        }
    }
    for _ in 0..TANGENT_MAX {
        let mut change = 0.0f64;
        for &k in &wraps {
            if let NodeGeom::Wrap { circle, turns } = &nodes[k].geom {
                let (a_pt, b_pt) = (w[prev(k)].out, w[next(k)].inp);
                let (o_in, o_out) = (w[k].inp, w[k].out);
                wrap(circle.r, *turns, &mut w[k], a_pt, b_pt, &mut nref[k], init);
                let (d1, d2) = (sub(w[k].inp, o_in), sub(w[k].out, o_out));
                for v in d1.iter().chain(&d2) {
                    change = py_max(change, v.abs());
                }
            }
        }
        if change < TANGENT_TOL || wraps.is_empty() {
            break;
        }
    }
    let warm_out: Warm = (0..n)
        .map(|k| wraps.contains(&k).then_some((w[k].inp, w[k].out)))
        .collect();
    let mut ell = vec![0.0; n];
    let mut g = vec![0.0; n * nq];
    let mut theta = vec![0.0; n];
    let mut spans = Vec::with_capacity(n);
    for j in 0..n {
        let (ba, bb) = (nodes[j].body, nodes[next(j)].body);
        let (a_pt, b_pt) = (w[j].out, w[next(j)].inp);
        let d = sub(b_pt, a_pt);
        let len = dot(d, d).sqrt();
        let u = if len > 0.0 { div(d, len) } else { [0.0; 3] };
        ell[j] += len;
        frames.each_vel(bb, b_pt, u, |i, v| g[j * nq + i] += v);
        frames.each_vel(ba, a_pt, u, |i, v| g[j * nq + i] -= v);
        spans.push(Span {
            j,
            body_a: ba,
            a: a_pt,
            body_b: bb,
            b: b_pt,
            u,
            len,
        });
    }
    for k in 0..n {
        match &nodes[k].geom {
            NodeGeom::Wrap { .. } => {
                ell[prev(k)] += w[k].arc_in;
                ell[k] += w[k].arc_out;
                theta[k] = w[k].cap;
            }
            NodeGeom::Via { turns, .. } => {
                let ui = sub(w[k].x, w[prev(k)].out);
                let uo = sub(w[next(k)].inp, w[k].x);
                let ui = div(ui, py_max(norm(ui), 1e-300));
                let uo = div(uo, py_max(norm(uo), 1e-300));
                let bend = py_max(-1.0, py_min(1.0, dot(ui, uo))).acos();
                w[k].bend = bend;
                theta[k] = bend + TAU * *turns as f64;
                w[k].ui = ui;
                w[k].uo = uo;
            }
            NodeGeom::End { .. } | NodeGeom::Drum { .. } => {}
        }
    }
    let mut pts = Vec::new();
    let mut pseg = Vec::new();
    for k in 0..n {
        if let NodeGeom::Wrap { .. } = nodes[k].geom {
            pts.extend([w[k].inp, w[k].m, w[k].out]);
            pseg.extend([prev(k), k, k]);
        } else {
            pts.push(w[k].x);
            pseg.push(k);
        }
    }
    if let Some(&p0) = pts.first() {
        pts.push(p0);
        pseg.push(prev(0));
    }
    CableGeometry {
        w,
        ell,
        g,
        dl0: vec![0.0; n * nq],
        theta,
        spans,
        drums: Vec::new(),
        pts,
        pseg,
        refs: nref,
        warm: warm_out,
        nq,
        twist: None,
        axial: Vec::new(),
    }
}

/// Rung AB.3: [`s_nodes`] for a closed route of n nodes.  Every node's
/// material coordinate is an unknown (`inner`, n of them, node 0's first);
/// the list closes with `inner[0] + total`, node 0 once round the loop on,
/// `total` the whole rest length laid (the lay's `s_lay[n]`).  So `s` is a
/// coordinate on a circle of `total`, and [`rest_lengths`] over the n + 1
/// gives the n segments, the last `s_0 + total - s_(n-1)`.
#[must_use]
pub fn s_nodes_closed(inner: &[f64], total: f64) -> Vec<f64> {
    let mut sn = inner.to_vec();
    if let Some(&s0) = inner.first() {
        sn.push(s0 + total);
    }
    sn
}

/// Rung AB.3: a closed route's n rest lengths from its n unknowns,
/// `L0_j = s_(j+1) - s_j` round the loop, `L0_(n-1) = s_0 + total -
/// s_(n-1)`: their sum is `total` whatever the unknowns (the sliding of
/// the belt round its pulleys moves no length into or out of it).
#[must_use]
pub fn rest_lengths_closed(inner: &[f64], total: f64) -> Vec<f64> {
    rest_lengths(&s_nodes_closed(inner, total))
}

/// Rung AB.3: [`rest_length_ds`] for a closed route of n nodes,
/// `d(L0_j)/d(s_i)` with unknown i node i itself (every node is inner): +1
/// where node i ends segment j (`i == (j + 1) % n`), -1 where it starts it
/// (`i == j`), their sum where it does both (a loop of one node: 0).
#[must_use]
pub fn rest_length_ds_closed(j: usize, i: usize, n: usize) -> f64 {
    let ends = n > 0 && i == (j + 1) % n;
    f64::from(u8::from(ends)) - f64::from(u8::from(i == j))
}

/// Rung AB.3 (ruling 5 (a) of 1.18.0): a closed route's wraps' common
/// axis, the first wrap's in the world; None for a route without a wrap.
/// A belt's pulleys turn about parallel axes, each its own sense (a
/// backside idler's reversed: the cord goes round it the other way).
///
/// # Errors
///
/// The first wrap whose axis is off the first's line by more than
/// [`crate::consts::BELT_PARALLEL`] (rad, sense ignored:
/// [`crate::twist::off_axis`]), its node index and that angle, for the
/// caller to name.
pub fn closed_axis(cg: &CableGeometry, nodes: &[RouteNode]) -> Result<Option<V3>, (usize, f64)> {
    let mut axis: Option<V3> = None;
    for (k, n) in nodes.iter().enumerate() {
        if !matches!(n.geom, NodeGeom::Wrap { .. }) {
            continue;
        }
        let a = cg.w[k].a;
        match axis {
            None => axis = Some(a),
            Some(a0) => {
                let off = crate::twist::off_axis(a0, a);
                if off.is_nan() || off > crate::consts::BELT_PARALLEL {
                    return Err((k, off));
                }
            }
        }
    }
    Ok(axis)
}

/// Rung AB.3 (AB.0-derive's section 8): the first pair of a closed
/// route's spans `(i, j)`, i < j, that cross in the plane normal to
/// `axis` (the wraps' common axis, [`closed_axis`]): each span projected
/// on the plane, the two open segments cross when each one's ends lie
/// strictly on opposite sides of the other's line (both orientation
/// products negative).  Spans that share a pulley are tested too, so a
/// two-pulley crossed belt, whose two spans meet between its pulleys, is
/// found; two spans meeting at a via's point touch there and do not cross.
/// None for a route that does not cross itself.
#[must_use]
pub fn crossing(cg: &CableGeometry, axis: V3) -> Option<(usize, usize)> {
    let e1 = perp(axis);
    let e2 = cross(axis, e1);
    let flat = |p: V3| [dot(p, e1), dot(p, e2)];
    let seg: Vec<([f64; 2], [f64; 2])> = cg.spans.iter().map(|s| (flat(s.a), flat(s.b))).collect();
    let orient = |p: [f64; 2], q: [f64; 2], r: [f64; 2]| {
        (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0])
    };
    for i in 0..seg.len() {
        for j in i + 1..seg.len() {
            let ((a, b), (c, d)) = (seg[i], seg[j]);
            if orient(a, b, c) * orient(a, b, d) < 0.0 && orient(c, d, a) * orient(c, d, b) < 0.0 {
                return Some((i, j));
            }
        }
    }
    None
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test module: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]
mod tests {
    //! Rung AB.3's pass line: the closed route's rows of G and its rest
    //! lengths' d/ds against central differences (Richardson over h and h
    //! / 2, as `tests/jacobians.rs` checks the open route's), node 0's wrap
    //! from its neighbours n - 1 and 1, a wrap on a hinge (the +- R omega
    //! term), and sum L0 = S.

    use super::{
        Circle, NodeGeom, RouteNode, RouteStore, cable_geometry, cable_geometry_in, closed_axis,
        closed_cable_geometry, crossing, rest_length_dq, rest_length_dq_into,
        rest_length_ds_closed, rest_lengths, rest_lengths_closed, rest_lengths_into, s_nodes,
        s_nodes_closed, s_nodes_into, winding, wrap,
    };
    use crate::num::{V3, sub};
    use crate::pose::{Frame, Joint, Pose};

    /// The Richardson difference's limit against the row's scale, the open
    /// route's (`tests/jacobians.rs`'s `FD_TOL`, why there).
    const FD_TOL: f64 = 1e-5;
    /// The difference's larger step (m on a slide, rad on a hinge).
    const H: f64 = 2e-6;
    const ID: [f64; 4] = [0.0, 0.0, 0.0, 1.0];
    const Y: V3 = [0.0, 1.0, 0.0];

    fn wrap_on(body: usize, r: f64, axis: V3) -> RouteNode {
        RouteNode {
            body,
            geom: NodeGeom::Wrap {
                circle: Circle::new([0.0; 3], axis, None, r).unwrap(),
                turns: 0,
            },
        }
    }

    fn poses(fr: &[Frame], q: &[f64]) -> Vec<Pose> {
        fr.iter().map(|b| b.pose(q)).collect()
    }

    /// Every segment's row of G at q0 against the Richardson difference of
    /// its length, the branch (and so each wrap's marker) committed at q0
    /// as the solver holds it through a step; returns the laid geometry.
    fn rows_hold(fr: &[Frame], nodes: &[RouteNode], q0: &[f64]) -> super::CableGeometry {
        let nq = q0.len();
        let lay = closed_cable_geometry(nodes, fr, &poses(fr, q0), nq, None, None);
        let refs = lay.commit_refs(nodes);
        let at = |q: &[f64]| {
            closed_cable_geometry(nodes, fr, &poses(fr, q), nq, Some(&refs), Some(&lay.warm))
        };
        let cg = at(q0);
        for i in 0..nq {
            let d = |h: f64| {
                let (mut qp, mut qm) = (q0.to_vec(), q0.to_vec());
                qp[i] += h;
                qm[i] -= h;
                let (p, m) = (at(&qp), at(&qm));
                (0..nodes.len())
                    .map(|j| (p.ell[j] - m.ell[j]) / (2.0 * h))
                    .collect::<Vec<f64>>()
            };
            let (d1, d2) = (d(H), d(H / 2.0));
            for j in 0..nodes.len() {
                let fd = (4.0 * d2[j] - d1[j]) / 3.0;
                let row = cg.g_row(j);
                let scale = row.iter().fold(1e-2f64, |a, v| a.max(v.abs()));
                let e = (row[i] - fd).abs() / scale;
                assert!(
                    e <= FD_TOL,
                    "segment {j}, coordinate {i}: G {} against the difference {fd} ({e:e} of {scale})",
                    row[i]
                );
            }
        }
        cg
    }

    /// A belt of four nodes round the loop: a wrap on a hinge (node 0), a
    /// wrap on a second hinge, a wrap on a slide, and a via on the world,
    /// every wrap about +y and the loop turning positively about it.
    /// Node 0's wrap is found from its neighbours, node 3 (the via, where
    /// the cord comes from) and node 1; each segment's row of G is its
    /// length's derivative, the last segment's (node 3 back to node 0)
    /// with it.
    #[test]
    #[expect(
        clippy::float_cmp,
        reason = "a span's end is the tangent point it was built from: the same double"
    )]
    fn a_closed_routes_rows_are_its_lengths_derivatives() {
        let fr = vec![
            Frame::new(Joint::Fixed, [0.0; 3], ID, None, None).unwrap(),
            Frame::new(Joint::Hinge, [0.0; 3], ID, Some(Y), Some(0)).unwrap(),
            Frame::new(Joint::Hinge, [0.04, 0.0, 0.05], ID, Some(Y), Some(1)).unwrap(),
            Frame::new(
                Joint::Slide,
                [0.08, 0.0, 0.0],
                ID,
                Some([1.0, 0.0, 0.2]),
                Some(2),
            )
            .unwrap(),
        ];
        let nodes = vec![
            wrap_on(1, 0.01, Y),
            wrap_on(2, 0.015, Y),
            wrap_on(3, 0.02, Y),
            RouteNode {
                body: 0,
                geom: NodeGeom::Via {
                    p: [0.04, 0.0, -0.03],
                    normal: None,
                    turns: 0,
                },
            },
        ];
        let q0 = [0.3, -0.2, 0.004];
        let cg = rows_hold(&fr, &nodes, &q0);
        let n = nodes.len();
        assert_eq!((cg.ell.len(), cg.spans.len(), cg.theta.len()), (n, n, n));
        // node 0's wrap: in from the last segment's span, out on segment 0's
        assert_eq!(cg.spans[n - 1].b, cg.w[0].inp);
        assert_eq!(cg.spans[0].a, cg.w[0].out);
        let mut w0 = cg.w[0].clone();
        let mut br = cg.refs[0];
        wrap(
            0.01,
            0,
            &mut w0,
            cg.w[n - 1].out,
            cg.w[1].inp,
            &mut br,
            false,
        );
        for (a, b) in [(w0.inp, cg.w[0].inp), (w0.out, cg.w[0].out)] {
            let d = sub(a, b);
            assert!(
                d.iter().all(|v| v.abs() < 1e-12),
                "node 0's tangents {a:?} {b:?}"
            );
        }
        assert!(
            cg.theta.iter().all(|t| *t > 0.0),
            "every node turns the cord: {:?}",
            cg.theta
        );
        // the polyline closes on segment n - 1
        assert_eq!(cg.pts.first(), cg.pts.last());
        assert_eq!(cg.pseg.last(), Some(&(n - 1)));
        assert_eq!(closed_axis(&cg, &nodes), Ok(Some(Y)));
        assert_eq!(crossing(&cg, Y), None);
    }

    /// A wrap on a hinged body (the ladder's `belt_ratio`: Small r1 = 0.01 m
    /// on a hinge at the origin, Large r2 = 0.025 m on a hinge 0.08 m on,
    /// both about +y): turning a pulley with its marker held lengthens one
    /// segment by R dphi and shortens the other by as much, so its rows of
    /// G on the pulley's coordinate are +R and -R (the tangent point taken
    /// as a point of the wheel, AB.0-derive's section 3), each its length's
    /// derivative.  Crossed (Large's axis reversed), the two spans cross.
    #[test]
    fn a_wrap_on_a_hinge_turns_its_two_segments_by_r() {
        let fr = vec![
            Frame::new(Joint::Hinge, [0.0; 3], ID, Some(Y), Some(0)).unwrap(),
            Frame::new(Joint::Hinge, [0.08, 0.0, 0.0], ID, Some(Y), Some(1)).unwrap(),
        ];
        let (r1, r2) = (0.01, 0.025);
        let nodes = vec![wrap_on(0, r1, Y), wrap_on(1, r2, Y)];
        let cg = rows_hold(&fr, &nodes, &[0.7, -1.9]);
        for (i, r) in [(0, r1), (1, r2)] {
            let (a, b) = (cg.g_row(0)[i], cg.g_row(1)[i]);
            assert!(
                (a.abs() - r).abs() < 1e-12 * r,
                "pulley {i}: {a} against {r}"
            );
            assert!(
                (a + b).abs() < 1e-12 * r,
                "pulley {i}: {a} and {b} opposite"
            );
        }
        // the open drive's sense: Small turned positively feeds the cord into segment 1
        assert!(cg.g_row(0)[0] < 0.0 && cg.g_row(1)[0] > 0.0);
        assert_eq!(crossing(&cg, Y), None);
        let crossed = vec![wrap_on(0, r1, Y), wrap_on(1, r2, [0.0, -1.0, 0.0])];
        let cx = closed_cable_geometry(&crossed, &fr, &poses(&fr, &[0.0; 2]), 2, None, None);
        assert_eq!(closed_axis(&cx, &crossed), Ok(Some(Y)));
        assert_eq!(crossing(&cx, Y), Some((0, 1)));
        let tilted = vec![wrap_on(0, r1, Y), wrap_on(1, r2, [1e-3, 1.0, 0.0])];
        let tx = closed_cable_geometry(&tilted, &fr, &poses(&fr, &[0.0; 2]), 2, None, None);
        let (k, off) = closed_axis(&tx, &tilted).unwrap_err();
        assert_eq!(k, 1);
        assert!((off - 1e-3f64.atan()).abs() < 1e-15, "{off}");
    }

    /// The rest lengths round the loop: `d(L0_j)/d(s_i)` against a central
    /// difference for every (j, i), on loops of one to five nodes, and the
    /// sum of the n rest lengths equal to the whole S however the unknowns
    /// lie (within the rounding of n subtractions).
    #[test]
    #[expect(
        clippy::cast_precision_loss,
        reason = "a test's small counts, exact in f64"
    )]
    fn a_closed_routes_rest_lengths_sum_to_the_whole() {
        let total = 0.271_419_474;
        for n in 1..=5usize {
            let inner: Vec<f64> = (0..n)
                .map(|i| 3.7 + 0.05 * i as f64 + 0.001 * ((i * 7) % 3) as f64)
                .collect();
            let sn = s_nodes_closed(&inner, total);
            assert_eq!(sn.len(), n + 1);
            let l0 = rest_lengths_closed(&inner, total);
            assert_eq!(l0.len(), n);
            let sum: f64 = l0.iter().sum();
            let bound = 2.0 * n as f64 * f64::EPSILON * (sn[n].abs() + total);
            assert!((sum - total).abs() <= bound, "n {n}: {sum} against {total}");
            for i in 0..n {
                let h = 1e-3;
                let (mut p, mut m) = (inner.clone(), inner.clone());
                p[i] += h;
                m[i] -= h;
                let (lp, lm) = (
                    rest_lengths_closed(&p, total),
                    rest_lengths_closed(&m, total),
                );
                for j in 0..n {
                    let fd = (lp[j] - lm[j]) / (2.0 * h);
                    let a = rest_length_ds_closed(j, i, n);
                    assert!(
                        (fd - a).abs() < 1e-9,
                        "n {n}: dL0_{j}/ds_{i} {a} against {fd}"
                    );
                }
            }
        }
    }
    /// Rung AL.8: a route evaluated in a store's storage is the fresh
    /// evaluation's to the bit, whatever the store held: two open routes
    /// with a drum (one at each end) and a wrap, on a hinge and a slide,
    /// each evaluated at a run of coordinates with the store's spare the
    /// last result (a drum's take-off, a wrap's tangent points, the
    /// Jacobian rows all refilled), then with the other route's spare, of
    /// other lengths.  `assert_eq!` on the whole `CableGeometry` compares
    /// every f64 by `==`, so a -0.0 for a 0.0 would pass; the bits are
    /// compared too, Vec by Vec.
    #[test]
    fn a_reused_store_gives_the_routes_bits() {
        let fr = vec![
            Frame::new(Joint::Fixed, [0.0; 3], ID, None, None).unwrap(),
            Frame::new(Joint::Hinge, [0.0; 3], ID, Some(Y), Some(0)).unwrap(),
            Frame::new(
                Joint::Slide,
                [0.2, 0.0, 0.0],
                ID,
                Some([1.0, 0.0, 0.0]),
                Some(1),
            )
            .unwrap(),
        ];
        let drum = RouteNode {
            body: 1,
            geom: NodeGeom::Drum {
                circle: Circle::new([0.0; 3], Y, None, 0.01).unwrap(),
                winding: winding(0.01, 1e-3, 0.0, 0.0, 10.0),
            },
        };
        let wrap_ = RouteNode {
            body: 0,
            geom: NodeGeom::Wrap {
                circle: Circle::new([0.1, 0.0, 0.05], Y, None, 0.005).unwrap(),
                turns: 0,
            },
        };
        let end = RouteNode {
            body: 2,
            geom: NodeGeom::End {
                p: [0.0, 0.0, 0.0],
                normal: None,
            },
        };
        let routes = [
            vec![drum.clone(), wrap_.clone(), end.clone()],
            vec![end.clone(), wrap_.clone(), end.clone(), drum.clone()],
        ];
        let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<u64>>();
        let same = |a: &super::CableGeometry, b: &super::CableGeometry| {
            assert_eq!(a, b);
            for (x, y) in [
                (&a.ell, &b.ell),
                (&a.g, &b.g),
                (&a.dl0, &b.dl0),
                (&a.theta, &b.theta),
            ] {
                assert_eq!(bits(x), bits(y));
            }
            for (x, y) in a.drums.iter().zip(&b.drums) {
                assert_eq!(bits(&x.dpsi), bits(&y.dpsi));
            }
        };
        let mut stores = [RouteStore::default(), RouteStore::default()];
        let mut drums_seen = 0;
        for step in 0..6 {
            let q = [0.05 * f64::from(step) - 0.1, 1e-3 * f64::from(step)];
            let ps = poses(&fr, &q);
            for (ri, nodes) in routes.iter().enumerate() {
                let lay = cable_geometry(nodes, &fr, &ps, 2, None, None);
                let refs = lay.commit_refs(nodes);
                let fresh = cable_geometry(nodes, &fr, &ps, 2, Some(&refs), Some(&lay.warm));
                // this route's own store, its spare the last step's result
                let st = &mut stores[ri];
                let reused =
                    cable_geometry_in(nodes, &fr, &ps, 2, Some(&refs), Some(&lay.warm), st);
                same(&fresh, &reused);
                drums_seen += reused.drums.len();
                st.spare = Some(reused);
                // the other route's store, whose spare has other lengths
                let mut other = RouteStore {
                    spare: Some(cable_geometry(&routes[1 - ri], &fr, &ps, 2, None, None)),
                    ..RouteStore::default()
                };
                let crossed =
                    cable_geometry_in(nodes, &fr, &ps, 2, Some(&refs), Some(&lay.warm), &mut other);
                same(&fresh, &crossed);
                // and the rows of the rest lengths, in reused storage
                let (mut l0, mut sn, mut dq) = (vec![9.0; 7], vec![9.0; 1], vec![9.0; 3]);
                let inner = [0.02, 0.05][..nodes.len() - 2].to_vec();
                let sd = Some((0.3, 1e-3));
                s_nodes_into(&mut sn, &inner, sd, None, 0.4);
                assert_eq!(bits(&sn), bits(&s_nodes(&inner, sd, None, 0.4)));
                rest_lengths_into(&mut l0, &sn);
                assert_eq!(bits(&l0), bits(&rest_lengths(&sn)));
                let ew = [(0, 1e-3), (nodes.len() - 1, 2e-3)];
                rest_length_dq_into(&mut dq, &fresh, &ew);
                assert_eq!(bits(&dq), bits(&rest_length_dq(&fresh, &ew)));
            }
        }
        // both routes took a drum's Jacobians at every step
        assert_eq!(drums_seen, 12);
    }
}
