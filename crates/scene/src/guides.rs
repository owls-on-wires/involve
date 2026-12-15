//! Guides as data: a body's analytic contact patches (`Body.guides`, scene
//! version 2; the Python engine's `involve/guides.py`), read and checked as
//! `guides.compile_guide` checks them.  Their geometry (signed distance,
//! closest point, the frame each one's angles are measured in) is the
//! `geom` crate's, rung R.2.
//!
//! Frames: every point and direction is in the body's own frame (its
//! mesh's), in metres and radians.  An angle `a` about a guide's `axis` is
//! measured from `ref` (its part perpendicular to the axis) toward `axis x
//! ref`; without a `ref`, from `guides.default_ref(axis)` (world x made
//! perpendicular to the axis, or world y for an axis whose x part is
//! `involve_geom::consts::REF_FALLBACK_X`, 0.9, or more: within
//! `acos(0.9)` = 25.8 degrees of x, `ref_fallback_deg()`).
//!
//! The defaults below are `compile_guide`'s: `point` the origin, an angle
//! range the whole turn (`a0` 0, `a1` 2 pi), `phase` 0, `hand` +1 (any
//! value's sign; 0 counts as +1), `radius_in` 0, `radius_out` unbounded
//! (absent, null or 0).  A guide may carry fields the tendon mode does not
//! read (the design check's `cut_z0`, `open_z0`, `ridge_*`): they are kept
//! in the document and written back, as Python keeps them.

use std::f64::consts::PI;

use crate::error::{Path, SceneError};
use crate::json::Json;
use crate::read::{Obj, norm, vec3};

/// `guides.TWO_PI`: an angle range's default end.
pub const TWO_PI: f64 = 2.0 * PI;
/// `guides.HUGE`: an unbounded `radius_out`.
pub const HUGE: f64 = 1e30;
/// The guide kinds (`guides.KINDS`).
pub const KINDS: [&str; 7] = [
    "cylinder", "bore", "edge", "helix", "aperture", "face", "rim",
];

/// One guide: a named patch of the body's surface.
#[derive(Clone, Debug, PartialEq)]
pub struct Guide {
    /// The guide's name (several patches of one surface share it; a stop
    /// names its faces by it).  Python reads it as `g.get("name")`.
    pub name: Option<String>,
    /// The guide's centre or origin (`point`, default the body origin).
    pub point: [f64; 3],
    /// The patch itself.
    pub shape: Shape,
}

/// An angle range [a0, a1] about an axis (rad); a1 >= a0, and a range of a
/// turn or more is the whole turn (`compile_guide`'s `_span`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Span {
    /// Where the range starts (rad).
    pub a0: f64,
    /// Where it ends (rad).
    pub a1: f64,
}

/// A guide's patch, by kind (scene.py's docstring, "Rung G.1's fields").
#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    /// `cylinder` (contact from outside) or `bore` (from inside, `inside`
    /// true): point + h axis + radius (cos a ref + sin a (axis x ref)), h in
    /// [z0, z1], a in the span.
    Cylinder {
        /// True for a `bore`: the outward normal points at the axis.
        inside: bool,
        /// The cylinder's axis (not zero; not necessarily unit as written).
        axis: [f64; 3],
        /// Where angles are measured from, if given.
        reference: Option<[f64; 3]>,
        /// The radius (m).
        radius: f64,
        /// The axial range's start (m along the axis from `point`).
        z0: f64,
        /// The axial range's end.
        z1: f64,
        /// The angular range.
        a: Span,
    },
    /// `edge` with `radius_major` > 0: a torus patch, the tube of
    /// `radius_minor` round the circle of `radius_major` about `axis`, over
    /// `a` about the axis and `b` round the tube (b from the outward radial
    /// toward +axis).
    Torus {
        /// The rim circle's axis.
        axis: [f64; 3],
        /// Where angles about the axis are measured from, if given.
        reference: Option<[f64; 3]>,
        /// The rim circle's radius (m).
        radius_major: f64,
        /// The tube's radius (m; 0: the sharp edge itself, the circle arc).
        radius_minor: f64,
        /// The range about the axis.
        a: Span,
        /// The range round the tube.
        b: Span,
    },
    /// `edge` with `radius_major` 0: a straight fillet, the cylinder of
    /// `radius_minor` round the line point + h axis, h in [z0, z1], over `b`
    /// about it from `ref` (`radius_minor` 0: the sharp edge, a segment).
    Fillet {
        /// The edge's line.
        axis: [f64; 3],
        /// Where `b` is measured from, if given.
        reference: Option<[f64; 3]>,
        /// The fillet's radius (m).
        radius_minor: f64,
        /// The line's range start (m).
        z0: f64,
        /// The line's range end.
        z1: f64,
        /// The range about the line.
        b: Span,
    },
    /// `helix`: a drum's groove, contact from inside the tube of
    /// `groove_radius` round the cutter's centre line point + z axis +
    /// radius `e_r(phase + hand 2 pi (z - z0) / pitch)`, z in [z0, z1], the
    /// part within `extent` of the inward radial.
    Helix {
        /// The drum's axis.
        axis: [f64; 3],
        /// Where `phase` is measured from, if given.
        reference: Option<[f64; 3]>,
        /// The centre line's radius from the axis (m).
        radius: f64,
        /// The groove tube's radius (m), 0 < `groove_radius` < radius.
        groove_radius: f64,
        /// The axial range start (m).
        z0: f64,
        /// The axial range end.
        z1: f64,
        /// The axial advance a turn (m), > 0.
        pitch: f64,
        /// +1 or -1: the helix's hand.
        hand: f64,
        /// The centre line's angle at z0 (rad).
        phase: f64,
        /// The groove's angular extent below the crest (rad), in (0, pi].
        extent: f64,
        /// The barrel's land between the grooves, if given (rung G.2).
        crest: Option<Crest>,
    },
    /// `aperture`: a plane with a round hole, for beads: the plane's points
    /// between `radius` and `radius_out` of `point`, outward along `normal`.
    Aperture {
        /// The plane's outward normal.
        normal: [f64; 3],
        /// Where angles are measured from, if given.
        reference: Option<[f64; 3]>,
        /// The hole's radius (m).
        radius: f64,
        /// The plane's outer radius (m; [`HUGE`] when unbounded).
        radius_out: f64,
    },
    /// `face` as an annulus: the plane's points between `radius_in` and
    /// `radius_out` of `point`, over the span, outward along `normal`.
    Annulus {
        /// The face's outward normal.
        normal: [f64; 3],
        /// Where angles are measured from, if given.
        reference: Option<[f64; 3]>,
        /// The inner radius (m, default 0).
        radius_in: f64,
        /// The outer radius (m; [`HUGE`] when unbounded).
        radius_out: f64,
        /// The angular range.
        a: Span,
    },
    /// `face` as a rectangle: point + u x + v y, x in [u0, u1], y in [v0,
    /// v1], v = normal x u (u's part in the plane), outward along `normal`.
    Rectangle {
        /// The face's outward normal.
        normal: [f64; 3],
        /// The rectangle's first direction (its part in the plane is used).
        u: [f64; 3],
        /// Along u: from.
        u0: f64,
        /// Along u: to.
        u1: f64,
        /// Along v: from.
        v0: f64,
        /// Along v: to.
        v1: f64,
    },
    /// `rim`: a round hole's sharp exit through a plane or a tube's wall,
    /// the curve where the hole's cylinder (point, axis, radius) meets the
    /// surface, over the span.
    Rim {
        /// The hole's axis.
        axis: [f64; 3],
        /// Where angles are measured from, if given.
        reference: Option<[f64; 3]>,
        /// The hole's radius (m), > 0.
        radius: f64,
        /// The angular range.
        a: Span,
        /// The surface the hole exits through.
        surface: RimSurface,
    },
}

/// A helix guide's land (`crest`, `crest_z0`, `crest_z1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crest {
    /// The land's radius (m).
    pub radius: f64,
    /// The land's axial start (default z0 - pitch / 2).
    pub z0: f64,
    /// The land's axial end (default z1 + pitch / 2).
    pub z1: f64,
}

/// The surface a rim's hole exits through.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RimSurface {
    /// A plane through `point` with `normal` (not along the hole).
    Plane {
        /// A point of the plane.
        point: [f64; 3],
        /// Its normal.
        normal: [f64; 3],
    },
    /// A cylinder (a tube's wall) wider than the hole.
    Cylinder {
        /// A point of its axis.
        point: [f64; 3],
        /// Its axis.
        axis: [f64; 3],
        /// Its radius (m), > the hole's.
        radius: f64,
    },
}

impl Guide {
    /// The guide's kind as the scene names it.
    #[must_use]
    pub fn kind(&self) -> &'static str {
        match &self.shape {
            Shape::Cylinder { inside: false, .. } => "cylinder",
            Shape::Cylinder { inside: true, .. } => "bore",
            Shape::Torus { .. } | Shape::Fillet { .. } => "edge",
            Shape::Helix { .. } => "helix",
            Shape::Aperture { .. } => "aperture",
            Shape::Annulus { .. } | Shape::Rectangle { .. } => "face",
            Shape::Rim { .. } => "rim",
        }
    }

    /// True for a `face` guide (a stop's faces must be).
    #[must_use]
    pub fn is_face(&self) -> bool {
        self.kind() == "face"
    }

    /// A face guide's outward normal (as written), for a stop.
    #[must_use]
    pub fn face_normal(&self) -> Option<[f64; 3]> {
        match &self.shape {
            Shape::Annulus { normal, .. } | Shape::Rectangle { normal, .. } => Some(*normal),
            _ => None,
        }
    }
}

/// A direction that must not be zero (`guides._unit`).
#[expect(
    clippy::neg_cmp_op_on_partial_ord,
    reason = "a negated comparison fails NaN too, as the Python rule (not x > y) does"
)]
fn direction(o: &Obj, key: &str) -> Result<[f64; 3], SceneError> {
    let v = o.vec3(key)?;
    if !(norm(v) > 0.0) {
        return Err(SceneError::new(
            &o.at(key),
            format!("{v:?}, a zero vector"),
            "a direction (not zero)",
            format!("set `{key}` to a direction other than [0, 0, 0]"),
        ));
    }
    Ok(v)
}

/// The `ref` of a guide about `axis`: optional, and if given its part
/// perpendicular to the axis must not vanish (`guides._frame`).
#[expect(
    clippy::neg_cmp_op_on_partial_ord,
    reason = "a negated comparison fails NaN too, as the Python rule (not x > y) does"
)]
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
)]
fn reference(o: &Obj, axis: [f64; 3]) -> Result<Option<[f64; 3]>, SceneError> {
    let Some(r) = o.vec3_opt("ref")? else {
        return Ok(None);
    };
    let n = norm(axis);
    let ax = [axis[0] / n, axis[1] / n, axis[2] / n];
    let d = r[0] * ax[0] + r[1] * ax[1] + r[2] * ax[2];
    let e = [r[0] - d * ax[0], r[1] - d * ax[1], r[2] - d * ax[2]];
    if !(norm(e) > 0.0) {
        return Err(SceneError::new(
            &o.at("ref"),
            format!("{r:?}, along the axis"),
            "a direction with a part perpendicular to the axis",
            "set `ref` to a direction off the axis, or remove it",
        ));
    }
    Ok(Some(r))
}

/// An angle range from `k0` / `k1`, default the whole turn (`guides._span`).
fn span(o: &Obj, k0: &str, k1: &str) -> Result<Span, SceneError> {
    let a0 = o.f64_or(k0, 0.0)?;
    let a1 = o.f64_or(k1, TWO_PI)?;
    if a1 < a0 {
        return Err(SceneError::new(
            &o.at(k1),
            format!("{k0} {a0}, {k1} {a1}: the range runs backwards"),
            format!("{k1} >= {k0}"),
            format!("set `{k1}` to {a0} or more, or swap `{k0}` and `{k1}`"),
        ));
    }
    Ok(Span { a0, a1 })
}

/// `g.get(key) or HUGE`: an unbounded radius when absent, null or 0.
fn radius_out(o: &Obj) -> Result<f64, SceneError> {
    Ok(match o.f64_opt("radius_out")? {
        Some(r) if r != 0.0 => r,
        _ => HUGE,
    })
}

/// Reads and checks one guide at `path` (`guides.compile_guide`'s checks).
///
/// # Errors
///
/// A field missing, of the wrong type or out of range; the error names its path.
#[expect(
    clippy::neg_cmp_op_on_partial_ord,
    reason = "a negated comparison fails NaN too, as the Python rule (not x > y) does"
)]
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
)]
#[expect(
    clippy::too_many_lines,
    reason = "one procedure in the order of the original it ports; split, its parts would pass most of its locals between them"
)]
pub fn parse_guide(v: &Json, path: &Path) -> Result<Guide, SceneError> {
    let o = Obj::of(v, path.clone(), "a guide {kind, name, ...}")?;
    let kind = o.string("kind")?;
    if !KINDS.contains(&kind.as_str()) {
        return Err(SceneError::value(
            &o.at("kind"),
            o.get("kind").unwrap_or(&Json::Null),
            format!("one of {}", KINDS.join(", ")),
        )
        .adjusted(format!("set `kind` to one of {}", KINDS.join(", "))));
    }
    let name = match o.get("name") {
        None | Some(Json::Null) => None,
        Some(Json::Str(s)) => Some(s.clone()),
        Some(x) => {
            return Err(SceneError::value(
                &o.at("name"),
                x,
                "a string (the guide's name)",
            ));
        }
    };
    // g.get("point", [0, 0, 0]): absent the origin, null refused
    let point = o.vec3_strict("point")?.unwrap_or([0.0; 3]);
    let shape = match kind.as_str() {
        "cylinder" | "bore" => {
            let axis = direction(&o, "axis")?;
            Shape::Cylinder {
                inside: kind == "bore",
                reference: reference(&o, axis)?,
                axis,
                radius: o.f64("radius")?,
                z0: o.f64("z0")?,
                z1: o.f64("z1")?,
                a: span(&o, "a0", "a1")?,
            }
        }
        "edge" => {
            let axis = direction(&o, "axis")?;
            let reference = reference(&o, axis)?;
            let (rr, rho) = (o.f64("radius_major")?, o.f64("radius_minor")?);
            if rr < 0.0 || rho < 0.0 {
                return Err(SceneError::new(
                    &o.at(if rr < 0.0 {
                        "radius_major"
                    } else {
                        "radius_minor"
                    }),
                    format!("radius_major {rr}, radius_minor {rho}"),
                    "edge radii >= 0",
                    "set `radius_major` and `radius_minor` to 0 or more",
                ));
            }
            if rr == 0.0 {
                Shape::Fillet {
                    axis,
                    reference,
                    radius_minor: rho,
                    z0: o.f64("z0")?,
                    z1: o.f64("z1")?,
                    b: span(&o, "b0", "b1")?,
                }
            } else {
                Shape::Torus {
                    axis,
                    reference,
                    radius_major: rr,
                    radius_minor: rho,
                    a: span(&o, "a0", "a1")?,
                    b: span(&o, "b0", "b1")?,
                }
            }
        }
        "helix" => {
            let axis = direction(&o, "axis")?;
            let reference = reference(&o, axis)?;
            let (radius, groove_radius) = (o.f64("radius")?, o.f64("groove_radius")?);
            let (z0, z1, pitch) = (o.f64("z0")?, o.f64("z1")?, o.f64("pitch")?);
            // float(np.sign(g.get("hand", 1)) or 1.0)
            let h = o.f64_or("hand", 1.0)?;
            let hand = if h < 0.0 { -1.0 } else { 1.0 };
            let phase = o.f64_or("phase", 0.0)?;
            let extent = o.f64("extent")?;
            if !(pitch > 0.0
                && groove_radius > 0.0
                && radius > groove_radius
                && 0.0 < extent
                && extent <= PI)
            {
                return Err(SceneError::new(
                    path,
                    format!(
                        "pitch {pitch}, groove_radius {groove_radius}, radius {radius}, extent {extent}"
                    ),
                    "a helix with pitch > 0, 0 < groove_radius < radius, 0 < extent <= pi",
                    if !(pitch > 0.0) {
                        "raise `pitch` above 0".to_string()
                    } else if !(groove_radius > 0.0) {
                        "raise `groove_radius` above 0".to_string()
                    } else if !(radius > groove_radius) {
                        format!(
                            "raise `radius` above {groove_radius}, or lower `groove_radius` below \
                             {radius}"
                        )
                    } else {
                        format!("set `extent` above 0 and at most pi ({PI})")
                    },
                ));
            }
            let crest = if o.get("crest").is_some_and(Json::truthy) {
                let c = Crest {
                    radius: o.f64("crest")?,
                    z0: o.f64_or("crest_z0", z0 - pitch / 2.0)?,
                    z1: o.f64_or("crest_z1", z1 + pitch / 2.0)?,
                };
                let r_e = radius - groove_radius * extent.cos();
                let w_e = groove_radius * extent.sin();
                if !(c.radius >= r_e - 1e-12 && 2.0 * w_e < pitch && c.z1 > c.z0) {
                    return Err(SceneError::new(
                        &o.at("crest"),
                        format!(
                            "crest {} over [{}, {}]; the tube's extent at radius {r_e}, its openings {} wide",
                            c.radius,
                            c.z0,
                            c.z1,
                            2.0 * w_e
                        ),
                        "a crest at or above the tube's extent, the openings narrower than the pitch, crest_z1 > crest_z0",
                        if !(c.radius >= r_e - 1e-12) {
                            format!("raise `crest` to {r_e} or more")
                        } else if !(2.0 * w_e < pitch) {
                            "raise `pitch`, or lower `groove_radius` or `extent`, so the openings \
                             are narrower than the pitch"
                                .to_string()
                        } else {
                            "set `crest_z1` above `crest_z0`".to_string()
                        },
                    ));
                }
                Some(c)
            } else {
                None
            };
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
            }
        }
        "aperture" => {
            let normal = direction(&o, "normal")?;
            Shape::Aperture {
                reference: reference(&o, normal)?,
                normal,
                radius: o.f64("radius")?,
                radius_out: radius_out(&o)?,
            }
        }
        "face" if o.get("u").is_some() => {
            let normal = direction(&o, "normal")?;
            let u = o.vec3("u")?;
            let n = norm(normal);
            let ax = [normal[0] / n, normal[1] / n, normal[2] / n];
            let d = u[0] * ax[0] + u[1] * ax[1] + u[2] * ax[2];
            if !(norm([u[0] - d * ax[0], u[1] - d * ax[1], u[2] - d * ax[2]]) > 0.0) {
                return Err(SceneError::new(
                    &o.at("u"),
                    format!("{u:?}, along the normal"),
                    "a direction in the face's plane",
                    "set `u` to a direction off the `normal`",
                ));
            }
            Shape::Rectangle {
                normal,
                u,
                u0: o.f64("u0")?,
                u1: o.f64("u1")?,
                v0: o.f64("v0")?,
                v1: o.f64("v1")?,
            }
        }
        "face" => {
            let normal = direction(&o, "normal")?;
            Shape::Annulus {
                reference: reference(&o, normal)?,
                normal,
                radius_in: o.f64_or("radius_in", 0.0)?,
                radius_out: radius_out(&o)?,
                a: span(&o, "a0", "a1")?,
            }
        }
        _ => {
            // rim
            let axis = direction(&o, "axis")?;
            let reference = reference(&o, axis)?;
            let radius = o.f64("radius")?;
            let a = span(&o, "a0", "a1")?;
            let su = Obj::of(
                o.req(
                    "surface",
                    "the surface the hole exits: {type: plane | cylinder, ...}",
                )?,
                o.at("surface"),
                "a rim's surface",
            )?;
            let surface = match su.string("type")?.as_str() {
                "plane" => {
                    let normal = direction(&su, "normal")?;
                    let (na, nn) = (norm(axis), norm(normal));
                    let c = (axis[0] * normal[0] + axis[1] * normal[1] + axis[2] * normal[2])
                        / (na * nn);
                    if c.abs() < 1e-6 {
                        return Err(SceneError::new(
                            &su.at("normal"),
                            "a plane along the hole's axis",
                            "a plane the hole crosses",
                            "tilt the surface's `normal` toward the hole's `axis`",
                        ));
                    }
                    RimSurface::Plane {
                        point: vec3(su.req("point", "a point")?, &su.at("point"))?,
                        normal,
                    }
                }
                "cylinder" => {
                    let s_axis = direction(&su, "axis")?;
                    let sr = su.f64("radius")?;
                    if !(sr > radius) {
                        return Err(SceneError::new(
                            &su.at("radius"),
                            format!("{sr}, the hole's radius {radius}"),
                            "a cylinder wider than the hole",
                            format!("raise the surface's `radius` above the hole's {radius}"),
                        ));
                    }
                    RimSurface::Cylinder {
                        point: vec3(su.req("point", "a point")?, &su.at("point"))?,
                        axis: s_axis,
                        radius: sr,
                    }
                }
                t => {
                    return Err(SceneError::new(
                        &su.at("type"),
                        format!("{t:?}"),
                        "plane or cylinder",
                        "set the surface's `type` to \"plane\" or \"cylinder\"",
                    ));
                }
            };
            if !(radius > 0.0) {
                return Err(SceneError::new(
                    &o.at("radius"),
                    radius.to_string(),
                    "a rim radius > 0",
                    "raise `radius` above 0",
                ));
            }
            Shape::Rim {
                axis,
                reference,
                radius,
                a,
                surface,
            }
        }
    };
    let annulus = match &shape {
        Shape::Aperture {
            radius, radius_out, ..
        } => Some(("radius", *radius, *radius_out)),
        Shape::Annulus {
            radius_in,
            radius_out,
            ..
        } => Some(("radius_in", *radius_in, *radius_out)),
        _ => None,
    };
    if let Some((inner, rin, rout)) = annulus
        && !(0.0 <= rin && rin < rout)
    {
        return Err(SceneError::new(
            path,
            format!("radius (in) {rin}, radius_out {rout}"),
            "an annulus with 0 <= radius (in) < radius_out",
            if 0.0 <= rin {
                format!("raise `radius_out` above {rin}, or lower `{inner}` below {rout}")
            } else {
                format!("raise `{inner}` to 0 or more")
            },
        ));
    }
    Ok(Guide { name, point, shape })
}
