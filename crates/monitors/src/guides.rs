//! A guide's patch as points (the Python engine's `involve/guides.py`'s
//! `compile_guide` frame, `curvature_radius`, `sample` and `rim_curve`):
//! what `guides_on_mesh` queries against the body's mesh.
//!
//! Frames: every point and direction is in the body's own frame, metres
//! and radians.  A guide's angles are measured about its axis from `e1`
//! (its `ref` made perpendicular to the axis, else `default_ref`) toward
//! `e2 = axis x e1`; a sampled normal points out of the part into its free
//! space (NaN on a sharp edge or a rim, which have none).
//!
//! The arithmetic was written as the Python engine's NumPy expression by
//! expression - the order of each sum, `np.linspace`'s formula, the `@` of
//! a row of points with a vector as OpenBLAS's `dgemv` rounds it - so that
//! at the port (phase R) a sample was the Python's to the bit, which the
//! check oracle (`check_oracle.rs`, frozen) still holds: the check compares
//! each sample's distance with its tolerance, and a sample a rounding apart
//! could fall on the other side of it, so a change to this order is a named
//! change that moves the check's answers.

use std::f64::consts::PI;

use involve_geom::num::{V3, add, cross, np_linspace, py_hypot, py_min, scale, sub};
use involve_scene::guides::{Guide, HUGE, RimSurface, Shape, Span};

/// `guides.TWO_PI`.
pub const TWO_PI: f64 = 2.0 * PI;
/// `guides.FULL`: an angle range at least this wide is the whole turn.
pub const FULL: f64 = TWO_PI - 1e-12;

/// A guide's kind of surface (`guides.CYL`, ...).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Code {
    /// A cylinder (a bore with `side` -1; a straight fillet).
    Cyl,
    /// A torus patch (a rounded rim's edge).
    Torus,
    /// A drum's groove.
    Helix,
    /// A plane's annulus (a face, an aperture).
    Annulus,
    /// A plane's rectangle (a face with `u`).
    Rect,
    /// A hole's exit curve.
    Rim,
}

/// A guide compiled as `compile_guide`'s flat record (the fields the
/// sampling reads).
#[derive(Clone, Debug, PartialEq)]
pub struct Compiled {
    /// The surface.
    pub code: Code,
    /// The guide's point.
    pub p: V3,
    /// Its axis (or normal), unit.
    pub ax: V3,
    /// Its reference direction, unit, perpendicular to the axis.
    pub e1: V3,
    /// `ax x e1`.
    pub e2: V3,
    /// Radius (m): a cylinder's, a torus's major, a helix's centre line's,
    /// a rim's hole's.
    pub r: f64,
    /// Minor radius (m): a torus's tube, a helix's groove.
    pub rm: f64,
    /// Axial range (m).
    pub z0: f64,
    /// Axial range's end (m).
    pub z1: f64,
    /// Angle range's start (rad).
    pub a0: f64,
    /// Its width (rad, at most a turn).
    pub aspan: f64,
    /// A torus's tube angle range's start (rad).
    pub b0: f64,
    /// Its width.
    pub bspan: f64,
    /// A helix's pitch (m).
    pub pitch: f64,
    /// A helix's hand (+1 / -1).
    pub hand: f64,
    /// A helix's phase (rad).
    pub phase: f64,
    /// A helix's groove extent (rad).
    pub ext: f64,
    /// +1 contact from outside, -1 from inside (a bore, an aperture).
    pub side: f64,
    /// An annulus's inner radius, a helix crest's radius (m).
    pub rin: f64,
    /// An annulus's outer radius (m; `HUGE` unbounded).
    pub rout: f64,
    /// A rectangle's ranges (m).
    pub u0: f64,
    /// A rectangle's ranges (m).
    pub u1: f64,
    /// A rectangle's ranges (m).
    pub v0: f64,
    /// A rectangle's ranges (m).
    pub v1: f64,
    /// A rim's surface: 0 a plane, 1 a cylinder.
    pub stype: u8,
    /// A rim surface's point.
    pub sp: V3,
    /// A rim surface's normal (plane) or axis (cylinder), unit.
    pub sn: V3,
    /// A rim cylinder's radius (m).
    pub sr: f64,
}

/// A 1-D `a @ b` as BLAS `ddot` makes it: summed in order from +0.0, so
/// that a sum of negative zeros is +0.0 (`involve_geom::num::dot` without
/// the leading zero gives -0.0 there; a guide's frame built from a `ref`
/// with zeros in it carries that sign into its samples' bits).
#[inline]
fn dot(a: V3, b: V3) -> f64 {
    ((0.0 + a[0] * b[0]) + a[1] * b[1]) + a[2] * b[2]
}

/// `guides._unit`: v / |v| (the norm summed in order, as
/// `np.linalg.norm`).  The scene's reader has refused a zero vector.
fn unit(v: V3) -> V3 {
    let n = dot(v, v).sqrt();
    [v[0] / n, v[1] / n, v[2] / n]
}

/// `guides.default_ref(axis)`: world x made perpendicular to the axis
/// (world y for an axis whose x part is `REF_FALLBACK_X` or more: within
/// `acos(REF_FALLBACK_X)`, 25.8 degrees, of x).  The axis is made unit again
/// first, as the Python's `_unit(axis)` does even when `_frame` has.
fn default_ref(axis: V3) -> V3 {
    let axis = unit(axis);
    let w = if axis[0].abs() < involve_geom::consts::REF_FALLBACK_X {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let w = sub(w, scale(dot(w, axis), axis));
    let n = dot(w, w).sqrt();
    [w[0] / n, w[1] / n, w[2] / n]
}

/// `guides._frame`: (axis, e1, e2).
fn frame(axis: V3, reference: Option<V3>) -> (V3, V3, V3) {
    let ax = unit(axis);
    let e1 = match reference {
        None => default_ref(ax),
        Some(r) => unit(sub(r, scale(dot(r, ax), ax))),
    };
    (ax, e1, cross(ax, e1))
}

/// `guides._span`: (a0, min(a1 - a0, 2 pi)).
fn span(s: Span) -> (f64, f64) {
    (s.a0, py_min(s.a1 - s.a0, TWO_PI))
}

/// `compile_guide(g)`'s record of a guide the scene has read (its checks
/// made there).
#[must_use]
#[expect(
    clippy::too_many_lines,
    reason = "one procedure in the order of the original it ports; split, its parts would pass most of its locals between them"
)]
pub fn compile(g: &Guide) -> Compiled {
    let mut out = Compiled {
        code: Code::Cyl,
        p: g.point,
        ax: [0.0; 3],
        e1: [0.0; 3],
        e2: [0.0; 3],
        r: 0.0,
        rm: 0.0,
        z0: 0.0,
        z1: 0.0,
        a0: 0.0,
        aspan: TWO_PI,
        b0: 0.0,
        bspan: TWO_PI,
        pitch: 0.0,
        hand: 1.0,
        phase: 0.0,
        ext: 0.0,
        side: 1.0,
        rin: 0.0,
        rout: HUGE,
        u0: 0.0,
        u1: 0.0,
        v0: 0.0,
        v1: 0.0,
        stype: 0,
        sp: [0.0; 3],
        sn: [0.0; 3],
        sr: 0.0,
    };
    match &g.shape {
        Shape::Cylinder {
            inside,
            axis,
            reference,
            radius,
            z0,
            z1,
            a,
        } => {
            (out.ax, out.e1, out.e2) = frame(*axis, *reference);
            out.code = Code::Cyl;
            out.r = *radius;
            out.z0 = *z0;
            out.z1 = *z1;
            out.side = if *inside { -1.0 } else { 1.0 };
            (out.a0, out.aspan) = span(*a);
        }
        Shape::Fillet {
            axis,
            reference,
            radius_minor,
            z0,
            z1,
            b,
        } => {
            (out.ax, out.e1, out.e2) = frame(*axis, *reference);
            out.code = Code::Cyl;
            out.r = *radius_minor;
            out.z0 = *z0;
            out.z1 = *z1;
            out.side = 1.0;
            (out.a0, out.aspan) = span(*b);
        }
        Shape::Torus {
            axis,
            reference,
            radius_major,
            radius_minor,
            a,
            b,
        } => {
            (out.ax, out.e1, out.e2) = frame(*axis, *reference);
            out.code = Code::Torus;
            out.r = *radius_major;
            out.rm = *radius_minor;
            (out.a0, out.aspan) = span(*a);
            (out.b0, out.bspan) = span(*b);
        }
        Shape::Helix {
            axis,
            reference,
            radius,
            groove_radius,
            z0,
            z1,
            pitch,
            hand,
            phase,
            extent,
            crest,
        } => {
            (out.ax, out.e1, out.e2) = frame(*axis, *reference);
            out.code = Code::Helix;
            out.r = *radius;
            out.rm = *groove_radius;
            out.z0 = *z0;
            out.z1 = *z1;
            out.pitch = *pitch;
            out.hand = *hand;
            out.phase = *phase;
            out.ext = *extent;
            if let Some(c) = crest {
                out.rin = c.radius;
                out.u0 = c.z0;
                out.u1 = c.z1;
            }
        }
        Shape::Aperture {
            normal,
            reference,
            radius,
            radius_out,
        } => {
            (out.ax, out.e1, out.e2) = frame(*normal, *reference);
            out.code = Code::Annulus;
            out.rin = *radius;
            out.rout = *radius_out;
            out.side = -1.0;
        }
        Shape::Annulus {
            normal,
            reference,
            radius_in,
            radius_out,
            a,
        } => {
            (out.ax, out.e1, out.e2) = frame(*normal, *reference);
            out.code = Code::Annulus;
            out.rin = *radius_in;
            out.rout = *radius_out;
            (out.a0, out.aspan) = span(*a);
        }
        Shape::Rectangle {
            normal,
            u,
            u0,
            u1,
            v0,
            v1,
        } => {
            let ax = unit(*normal);
            let uu = unit(sub(*u, scale(dot(*u, ax), ax)));
            out.code = Code::Rect;
            out.ax = ax;
            out.e1 = uu;
            out.e2 = cross(ax, uu);
            out.u0 = *u0;
            out.u1 = *u1;
            out.v0 = *v0;
            out.v1 = *v1;
        }
        Shape::Rim {
            axis,
            reference,
            radius,
            a,
            surface,
        } => {
            (out.ax, out.e1, out.e2) = frame(*axis, *reference);
            out.code = Code::Rim;
            out.r = *radius;
            (out.a0, out.aspan) = span(*a);
            match surface {
                RimSurface::Plane { point, normal } => {
                    out.stype = 0;
                    out.sp = *point;
                    out.sn = unit(*normal);
                }
                RimSurface::Cylinder {
                    point,
                    axis,
                    radius,
                } => {
                    out.stype = 1;
                    out.sp = *point;
                    out.sn = unit(*axis);
                    out.sr = *radius;
                }
            }
        }
    }
    out
}

/// `curvature_radius(G)`: the guide's least radius of curvature (m; inf
/// for a plane or a straight sharp edge).
#[must_use]
pub fn curvature_radius(g: &Compiled) -> f64 {
    match g.code {
        Code::Cyl => {
            if g.r > 0.0 {
                g.r
            } else {
                f64::INFINITY
            }
        }
        Code::Torus | Code::Helix => {
            if g.rm > 0.0 {
                g.rm
            } else {
                g.r
            }
        }
        Code::Rim => g.r,
        Code::Annulus | Code::Rect => f64::INFINITY,
    }
}

/// A row of points dotted with a vector, `X @ v` (`dgemv`'s order on this
/// machine's OpenBLAS: `fma(x2, v2, fma(x0, v0, x1 v1))`, as
/// [`involve_geom::num::matvec`] has it for a matrix's rows), added to the
/// +0.0 the output starts at (a row of negative zeros gives +0.0, as
/// NumPy's does).
#[inline]
fn gemv(x: V3, v: V3) -> f64 {
    0.0 + x[2].mul_add(v[2], x[0].mul_add(v[0], x[1] * v[1]))
}

/// The most samples [`count`] gives along one direction of a guide (or a
/// route check's interval, or a cable's particles): 2^32.  Not a memory
/// cap (V.4's: 2^32 points are 100 GB) but the bound beyond which the
/// count is no longer an integer the sampling can hold: a field like
/// `u0 = 1e308` or a step of 1e-300 asks for an infinite count, whose
/// `ceil(x) + 1` overflowed (a panic in a checked build, a silent wrap to
/// `n0` samples in a release one; rung V.2).
pub const MAX_COUNT: usize = 1 << 32;

/// The most samples [`sample`] makes of one guide, all its directions'
/// counts multiplied (rung AL.12, 1.26.0's item 5): `fit::FIT_SAMPLES_MAX`,
/// 2^24, the most the fitter judges a patch at, so that a guide `involve
/// guides` judged and printed is never refused here for its count.  Each
/// direction is bounded by [`MAX_COUNT`] and their product was not: a
/// cylinder at `validate::GUIDE`'s bounds (a radius of 1000 m over 2000 m)
/// asked for about 10^14 samples at the default spacing, and `involve
/// check` was killed by the host (143) or aborted under `ulimit -v` (134),
/// the at-bounds drill's finding.  AK.4 measured a sample's judgement at
/// 130 to 430 B, so one guide at the cap takes some 2 to 7 GB.
pub const SAMPLES_MOST: usize = crate::fit::FIT_SAMPLES_MAX;

/// `max(n0, int(math.ceil(x)) + 1)` as a sample count, or `None` when `x`
/// is above [`MAX_COUNT`] (+inf included).  An `x` at or below 0, or NaN,
/// gives `max(n0, 1)`, as the saturating cast of before did (Python's
/// `int(ceil(nan))` raises; no golden scene reaches it).
#[expect(
    clippy::cast_sign_loss,
    reason = "x is in (0, 2^32] here: its ceiling is a positive integer exact in usize"
)]
#[expect(
    clippy::cast_possible_truncation,
    reason = "x is in (0, 2^32] here: its ceiling is a positive integer exact in usize"
)]
#[expect(clippy::cast_precision_loss, reason = "2^32 is exact in f64")]
#[must_use]
pub fn count(x: f64, n0: usize) -> Option<usize> {
    if x.is_nan() || x <= 0.0 {
        return Some(n0.max(1));
    }
    if x > MAX_COUNT as f64 {
        return None;
    }
    Some((x.ceil() as usize + 1).max(n0))
}

/// `cos(a) e1 + sin(a) e2`.
fn radial(a: f64, e1: V3, e2: V3) -> V3 {
    add(scale(a.cos(), e1), scale(a.sin(), e2))
}

/// The angles a closed or open range is sampled at: `a0 + arange(n) span
/// / n` round a whole turn (`full_by`, the turn's own width for an
/// annulus), else `a0 + linspace(0, span, n_open)`.
#[expect(
    clippy::cast_precision_loss,
    reason = "counts, indices and whole turns far below 2^53: exact in f64"
)]
fn angles(a0: f64, span: f64, n: usize, full_by: f64, n_open: usize) -> Vec<f64> {
    if span >= FULL {
        (0..n).map(|i| a0 + i as f64 * full_by / n as f64).collect()
    } else {
        np_linspace(0.0, span, n_open)
            .into_iter()
            .map(|x| a0 + x)
            .collect()
    }
}

/// Why a guide cannot be sampled (`sample`'s `ValueError`).
#[derive(Clone, Debug, PartialEq)]
pub struct SampleError(pub String);

/// `rim_curve(G, a)`: the rim's points at hole angles `a`, and whether
/// each is valid (the hole's line meets the cylinder).
#[must_use]
pub fn rim_curve(g: &Compiled, a: &[f64]) -> Vec<(V3, bool)> {
    a.iter()
        .map(|&ai| {
            let c = add(g.p, scale(g.r, radial(ai, g.e1, g.e2)));
            let (ax, sn, sp) = (g.ax, g.sn, g.sp);
            let (h, ok) = if g.stype == 0 {
                (gemv(sub(sp, c), sn) / dot(ax, sn), true)
            } else {
                let w = sub(c, sp);
                let wp = sub(w, scale(gemv(w, sn), sn));
                let up = sub(ax, scale(dot(ax, sn), sn));
                let aa = dot(up, up);
                let bb = 2.0 * gemv(wp, up);
                let cc = (wp[0] * wp[0] + wp[1] * wp[1]) + wp[2] * wp[2] - g.sr.powi(2);
                let disc = bb * bb - 4.0 * aa * cc;
                let ok = disc >= 0.0;
                let sq = if ok { disc } else { 0.0 }.sqrt();
                let (h1, h2) = ((-bb + sq) / (2.0 * aa), (-bb - sq) / (2.0 * aa));
                (if h1.abs() <= h2.abs() { h1 } else { h2 }, ok)
            };
            (add(c, scale(h, ax)), ok)
        })
        .collect()
}

/// How many points [`sample`] makes of `g` at `step` (`along` a helix's
/// groove), reckoned without making them: at least as many as it makes (a
/// rim's points where its line misses the cylinder are counted, a helix's
/// crest walls bounded above), so that a caller can refuse a sampling too
/// large to hold before it is made (rung V.4: the start checks' dense
/// resampling).  `None` when [`sample`] would refuse the guide, or the
/// count passes `usize`.
#[must_use]
pub fn sample_count(g: &Compiled, step: f64, along: Option<f64>) -> Option<usize> {
    let n = |x: f64, n0: usize| count(x, n0);
    let lin = |length: f64| n(length.abs() / step, 2);
    match g.code {
        Code::Cyl => {
            lin(g.z1 - g.z0)?.checked_mul(n(g.r * g.aspan / step, if g.r == 0.0 { 1 } else { 2 })?)
        }
        Code::Torus => n((g.r + g.rm) * g.aspan / step, 2)?
            .checked_mul(n(g.rm * g.bspan / step, if g.rm == 0.0 { 1 } else { 2 })?),
        Code::Helix => {
            let tp = g.hand * TWO_PI / g.pitch;
            let length = (g.z1 - g.z0) * py_hypot(1.0, g.r * tp);
            let zs = n(length / along.unwrap_or(step), 2)?;
            let tube = zs.checked_mul(n(2.0 * g.ext * g.rm / step, 2)?)?;
            if g.rin > 0.0 {
                // the crest: a point a turn, and two walls of rows from the
                // tube's extent up to it (none when the crest is inside it)
                let r_e = g.r - g.rm * g.ext.cos();
                let walls = if g.rin > r_e {
                    lin(g.rin - r_e)?.checked_mul(2)?.checked_mul(zs)?
                } else {
                    0
                };
                tube.checked_add(zs)?.checked_add(walls)
            } else {
                Some(tube)
            }
        }
        Code::Annulus => {
            if g.rout >= HUGE {
                return None;
            }
            // the angles: n_a round a whole turn, n_a + 1 over a part
            lin(g.rout - g.rin)?.checked_mul(n(g.aspan * g.rout / step, 9)?)
        }
        Code::Rim => n(g.r * g.aspan / step, 8),
        Code::Rect => lin(g.u1 - g.u0)?.checked_mul(lin(g.v1 - g.v0)?),
    }
}

/// `sample(G, step, along)`: points on the guide's patch no further apart
/// than `step` along either of its directions (a helix: `along` along its
/// groove when given), and the patch's outward normal at each (NaN where
/// it has none).
///
/// # Errors
///
/// An aperture (annulus) with no outer radius: an unbounded patch cannot be
/// sampled; a direction that would take more than [`MAX_COUNT`] samples;
/// more than [`SAMPLES_MOST`] samples in all, reckoned by [`sample_count`]
/// before any is made (rung AL.12).
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
)]
#[expect(
    clippy::too_many_lines,
    reason = "one procedure in the order of the original it ports; split, its parts would pass most of its locals between them"
)]
pub fn sample(
    g: &Compiled,
    step: f64,
    along: Option<f64>,
) -> Result<(Vec<V3>, Vec<V3>), SampleError> {
    let (p, ax, e1, e2) = (g.p, g.ax, g.e1, g.e2);
    let nan = [f64::NAN; 3];
    // a count beyond MAX_COUNT is the guide's fields (an extent, a radius,
    // an angle span) out of all proportion to the step: refused by name
    let n = |x: f64, n0: usize| {
        count(x, n0).ok_or_else(|| {
            SampleError(format!(
                "its extent at the step {step:e} m asks for {x:e} samples along one direction \
                 (more than {MAX_COUNT}): a length, radius or span out of range"
            ))
        })
    };
    let lin = |a: f64, b: f64, length: f64| -> Result<Vec<f64>, SampleError> {
        Ok(np_linspace(a, b, n(length.abs() / step, 2)?))
    };
    // the product of the directions' counts, reckoned before any vector is made (rung AL.12):
    // a direction under MAX_COUNT is itself up to 32 GB of f64, so the bound comes first; an
    // unbounded aperture keeps its own refusal below
    if g.code != Code::Annulus || g.rout < HUGE {
        match sample_count(g, step, along) {
            Some(k) if k <= SAMPLES_MOST => {}
            k => {
                // attempt 2's verifier's note 7: the uncounted case reads as a sentence
                let k = k.map_or_else(
                    || "more samples in all than can be counted".into(),
                    |k| format!("{k} samples in all"),
                );
                return Err(SampleError(format!(
                    "its extent at the step {step:e} m asks for {k} (more than \
                     {SAMPLES_MOST}, involve limits: start.guide_samples_most): a length, radius \
                     or span out of range"
                )));
            }
        }
    }
    let mut xs = Vec::new();
    let mut ns = Vec::new();
    match g.code {
        Code::Cyl => {
            let rr = g.r;
            let hs = lin(g.z0, g.z1, g.z1 - g.z0)?;
            let sp = g.aspan;
            let n_a = n(rr * sp / step, if rr == 0.0 { 1 } else { 2 })?;
            let as_ = angles(g.a0, sp, n_a, sp, n_a);
            for &h in &hs {
                for &a in &as_ {
                    let er = radial(a, e1, e2);
                    xs.push(add(add(p, scale(h, ax)), scale(rr, er)));
                    ns.push(if rr > 0.0 { scale(g.side, er) } else { nan });
                }
            }
        }
        Code::Torus => {
            let (rr, rho) = (g.r, g.rm);
            let n_a = n((rr + rho) * g.aspan / step, 2)?;
            let as_ = angles(g.a0, g.aspan, n_a, g.aspan, n_a);
            let n_b = n(rho * g.bspan / step, if rho == 0.0 { 1 } else { 2 })?;
            let bs: Vec<f64> = np_linspace(0.0, g.bspan, n_b)
                .into_iter()
                .map(|x| g.b0 + x)
                .collect();
            for &a in &as_ {
                for &b in &bs {
                    let er = radial(a, e1, e2);
                    let m = add(scale(b.cos(), er), scale(b.sin(), ax));
                    xs.push(add(add(p, scale(rr, er)), scale(rho, m)));
                    ns.push(if rho > 0.0 { m } else { nan });
                }
            }
        }
        Code::Helix => {
            let (rr, rho, pitch) = (g.r, g.rm, g.pitch);
            let tp = g.hand * TWO_PI / pitch;
            let length = (g.z1 - g.z0) * py_hypot(1.0, rr * tp);
            let zs = np_linspace(g.z0, g.z1, n(length / along.unwrap_or(step), 2)?);
            let bs = np_linspace(-g.ext, g.ext, n(2.0 * g.ext * rho / step, 2)?);
            for &z in &zs {
                for &bt in &bs {
                    let th = g.phase + tp * (z - g.z0);
                    let er = radial(th, e1, e2);
                    let et = add(scale(-th.sin(), e1), scale(th.cos(), e2));
                    let c = add(add(p, scale(z, ax)), scale(rr, er));
                    let t = add(ax, scale(rr * tp, et));
                    let tn = dot(t, t).sqrt();
                    let t = [t[0] / tn, t[1] / tn, t[2] / tn];
                    let n2 = sub(ax, scale(gemv(t, ax), t));
                    let nn = dot(n2, n2).sqrt();
                    let n2 = [n2[0] / nn, n2[1] / nn, n2[2] / nn];
                    let m = add(
                        scale(bt.cos(), [-er[0], -er[1], -er[2]]),
                        scale(bt.sin(), n2),
                    );
                    xs.push(add(c, scale(rho, m)));
                    ns.push([-m[0], -m[1], -m[2]]);
                }
            }
            if g.rin > 0.0 {
                // the crest (rung G.2): the land midway between turns, and the straight walls
                // from the tube's extent up to it (in the axial section, as the query reckons
                // them)
                let (rc, r_e, w_e) = (g.rin, rr - rho * g.ext.cos(), rho * g.ext.sin());
                let er1: Vec<V3> = zs
                    .iter()
                    .map(|&z| radial(g.phase + tp * (z - g.z0), e1, e2))
                    .collect();
                for (k, &z) in zs.iter().enumerate() {
                    if z + pitch / 2.0 <= g.z1 {
                        xs.push(add(add(p, scale(z + pitch / 2.0, ax)), scale(rc, er1[k])));
                        ns.push(er1[k]);
                    }
                }
                if rc > r_e {
                    for rr2 in lin(r_e, rc, rc - r_e)? {
                        for sgn in [-1.0, 1.0] {
                            for (k, &z) in zs.iter().enumerate() {
                                xs.push(add(add(p, scale(z + sgn * w_e, ax)), scale(rr2, er1[k])));
                                ns.push(scale(-sgn, ax));
                            }
                        }
                    }
                }
            }
        }
        Code::Annulus => {
            let rout = g.rout;
            if rout >= HUGE {
                return Err(SampleError(
                    "an unbounded aperture cannot be sampled: give radius_out".into(),
                ));
            }
            let rs = lin(g.rin, rout, rout - g.rin)?;
            let sp = g.aspan;
            // max(8, ceil(x)) (no + 1 here), through `n` for its bound:
            // max(ceil(x) + 1, 9) - 1 is the same count
            let n_a = n(sp * rout / step, 9)? - 1;
            let as_ = angles(g.a0, sp, n_a, TWO_PI, n_a + 1);
            for &r in &rs {
                for &a in &as_ {
                    xs.push(add(p, scale(r, radial(a, e1, e2))));
                    ns.push(ax);
                }
            }
        }
        Code::Rim => {
            let n_a = n(g.r * g.aspan / step, 8)?;
            let as_ = angles(g.a0, g.aspan, n_a, TWO_PI, n_a);
            for (x, ok) in rim_curve(g, &as_) {
                if ok {
                    xs.push(x);
                    ns.push(nan);
                }
            }
        }
        Code::Rect => {
            let us = lin(g.u0, g.u1, g.u1 - g.u0)?;
            let vs = lin(g.v0, g.v1, g.v1 - g.v0)?;
            for &u in &us {
                for &v in &vs {
                    xs.push(add(add(p, scale(u, e1)), scale(v, e2)));
                    ns.push(ax);
                }
            }
        }
    }
    Ok((xs, ns))
}

#[cfg(test)]
mod tests {
    use super::{MAX_COUNT, SAMPLES_MOST, count};

    #[test]
    fn count_is_the_python_formula_and_refuses_beyond_its_bound() {
        // max(n0, ceil(x) + 1) where Python has it
        assert_eq!(count(3.2, 2), Some(5));
        assert_eq!(count(0.5, 2), Some(2));
        assert_eq!(count(7.0, 8), Some(8));
        // at or below zero, NaN: the floor, as the saturating cast had it
        assert_eq!(count(-1e300, 2), Some(2));
        assert_eq!(count(f64::NAN, 1), Some(1));
        assert_eq!(count(f64::NEG_INFINITY, 8), Some(8));
        // rung V.2: u0 = 1e308 made this inf, and ceil(inf) + 1 overflowed
        assert_eq!(count(f64::INFINITY, 2), None);
        assert_eq!(count(1e300, 2), None);
        #[expect(clippy::cast_precision_loss, reason = "2^32 is exact in f64")]
        let top = MAX_COUNT as f64;
        assert_eq!(count(top, 2), Some(MAX_COUNT + 1));
        assert_eq!(count(top * 2.0, 2), None);
    }

    /// Rung AL.12: a cylinder at `validate::GUIDE`'s bounds (a radius of
    /// 1000 m over z from -1000 to 1000 m) is refused before a sample is
    /// made, with its count and the cap; a small one is sampled, no more
    /// points than `sample_count` reckoned.
    #[test]
    fn a_guide_past_the_total_cap_is_refused_with_its_count_and_the_cap() {
        let guide = |r: f64, z: f64| {
            let entry = format!(
                r#"{{"kind": "cylinder", "name": "g", "point": [0, 0, 0], "axis": [0, 0, 1], "ref": [1, 0, 0], "radius": {r}, "z0": {}, "z1": {z}}}"#,
                -z
            );
            let sc = crate::fit::scene_with(&[&entry], 1e-6).unwrap();
            super::compile(&sc.bodies[0].guides[0])
        };
        let hi = involve_scene::validate::GUIDE.hi;
        let big = guide(hi, hi);
        let step = 1e-3;
        let k = super::sample_count(&big, step, None).unwrap();
        assert!(k > SAMPLES_MOST, "{k}");
        let e = super::sample(&big, step, None).unwrap_err().0;
        println!("{e}");
        assert!(
            e.contains(&format!(
                "asks for {k} samples in all (more than {SAMPLES_MOST}"
            )) && e.contains("start.guide_samples_most"),
            "{e}"
        );
        // a step so small that one direction is past MAX_COUNT: refused the same way, uncounted
        let e = super::sample(&big, 1e-12, None).unwrap_err().0;
        assert!(
            e.contains("asks for more samples in all than can be counted (more than"),
            "{e}"
        );
        let small = guide(0.01, 0.01);
        let k = super::sample_count(&small, step, None).unwrap();
        let (x, n) = super::sample(&small, step, None).unwrap();
        assert!(
            x.len() <= k && n.len() == x.len() && !x.is_empty(),
            "{} of {k}",
            x.len()
        );
    }
}
