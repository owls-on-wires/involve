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
    V3, add, cross, div, dot, norm, py_hypot, py_max, py_min, py_mod, scale, sub, vecmat,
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

/// A route's geometry at q (`_geometry`'s per-cable output).
#[derive(Clone, Debug, PartialEq)]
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
}

impl PointRates for Vec<Frame> {
    fn each_vel(&self, b: usize, x: V3, u: V3, f: impl FnMut(usize, f64)) {
        self.as_slice().each_vel(b, x, u, f);
    }

    fn jac(&self, b: usize, x: V3, nq: usize) -> [Vec<f64>; 3] {
        self.as_slice().jac(b, x, nq)
    }
}

impl PointRates for crate::chain::Kin<'_> {
    fn each_vel(&self, b: usize, x: V3, u: V3, mut f: impl FnMut(usize, f64)) {
        crate::chain::Kin::each_vel(self, b, x, u, &mut f);
    }

    fn jac(&self, b: usize, x: V3, nq: usize) -> [Vec<f64>; 3] {
        crate::chain::Kin::jac(self, b, x, nq)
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
#[must_use]
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
)]
#[expect(
    clippy::too_many_lines,
    reason = "one procedure in the order of the original it ports; split, its parts would pass most of its locals between them"
)]
#[expect(
    clippy::cast_precision_loss,
    reason = "counts, indices and whole turns far below 2^53: exact in f64"
)]
// one copy, called from the solver, the viewer's lay and the design check's stroke: inlined
// into each it was three, 26 KB of the binary's size budget (rung M.4b)
#[inline(never)]
pub fn cable_geometry<J: PointRates + ?Sized>(
    nodes: &[RouteNode],
    frames: &J,
    poses: &[Pose],
    nq: usize,
    refs: Option<&[Option<Branch>]>,
    warm: Option<&[Option<(V3, V3)>]>,
) -> CableGeometry {
    let init = refs.is_none();
    let kk = nodes.len() - 1; // K, the number of segments
    let mut w: Vec<NodeWorld> = Vec::with_capacity(nodes.len());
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
    let mut nref: Refs = match refs {
        Some(r) => r.to_vec(),
        None => vec![None; nodes.len()],
    };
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
    let warm_out: Warm = (0..nodes.len())
        .map(|k| {
            if nodes[k].curved() {
                Some((w[k].inp, w[k].out))
            } else {
                None
            }
        })
        .collect();
    // segments
    let mut ell = vec![0.0; kk];
    let mut g = vec![0.0; kk * nq];
    let mut dl0 = vec![0.0; kk * nq];
    let mut theta = vec![0.0; kk + 1];
    let mut spans = Vec::with_capacity(kk);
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
    let mut drums = Vec::new();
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
                // dpsi = gpsi @ (jac(Pb, P) - jac(drum body, P))
                let jp = frames.jac(pb, p_pt, nq);
                let jd = frames.jac(nodes[k].body, p_pt, nq);
                let m: [Vec<f64>; 3] = std::array::from_fn(|r| {
                    jp[r]
                        .iter()
                        .zip(&jd[r])
                        .map(|(x, y)| x - y)
                        .collect::<Vec<f64>>()
                });
                let dpsi = vecmat(w[k].gpsi, [&m[0], &m[1], &m[2]]);
                let s = dot(wv, w[k].xp);
                for (i, dp) in dpsi.iter().enumerate() {
                    g[j * nq + i] += s * dp;
                    dl0[j * nq + i] = -winding.xs * dp;
                }
                drums.push(DrumTakeoff {
                    k,
                    j,
                    dpsi,
                    wound: winding.xs * (w[k].psi - winding.psi_a),
                });
            }
            NodeGeom::End { .. } => {}
        }
    }
    // the polyline (output and the route check's points)
    let mut pts = Vec::new();
    let mut pseg = Vec::new();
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
    let k = inner.len() + 1;
    let mut sn = vec![0.0; k + 1];
    sn[1..k].copy_from_slice(inner);
    sn[0] = match start_drum {
        Some((wound, eps_w)) => wound / (1.0 + eps_w),
        None => 0.0,
    };
    sn[k] = match end_drum {
        Some((wound, eps_w, stot)) => stot - wound / (1.0 + eps_w),
        None => s_end,
    };
    sn
}

/// The segments' rest lengths from the nodes' material coordinates,
/// `L0_j = s_(j+1) - s_j` (`np.diff`).
#[must_use]
pub fn rest_lengths(sn: &[f64]) -> Vec<f64> {
    sn.windows(2).map(|p| p[1] - p[0]).collect()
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
    let mut out = geo.dl0.clone();
    for d in &geo.drums {
        let ew = eps_w
            .iter()
            .find(|(k, _)| *k == d.k)
            .map_or(0.0, |(_, e)| *e);
        for v in &mut out[d.j * geo.nq..(d.j + 1) * geo.nq] {
            *v /= 1.0 + ew;
        }
    }
    out
}
