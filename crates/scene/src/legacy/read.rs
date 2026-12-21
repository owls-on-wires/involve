//! Today's reader of the written form (versions 1 to 18), moved here
//! whole by rung AN.5 (2.0.0's item 2): the document `normalize` makes of
//! a file is read into the model and checked as Python's `Scene.load`
//! checked it.  The code is the one `model.rs` held through 1.27.0; only
//! its place changed.

use std::path::PathBuf;

use crate::error::{Path, SceneError};
use crate::guides::parse_guide;
use crate::json::Json;
use crate::model::{
    Acknowledged, Body, BodyShape, Cable, CablePretension, Contact, Drive, DriveKind, Friction,
    Hand, KINDS, Kind, Load, MODES, Mode, MotorCurrent, Scenario, Scene, Solid, SolverSettings,
    Stop,
};
use crate::read::{Obj, color, int, num, nums, string, table, unlisted, vec3};
use crate::tendons::{Tendons, looks_of, parse_tendons};

fn kind(o: &Obj) -> Result<Kind, SceneError> {
    let v = o.req("kind", "a body kind")?;
    match v.as_str() {
        Some("fixed") => Ok(Kind::Fixed),
        Some("free") => Ok(Kind::Free),
        Some("slide") => Ok(Kind::Slide),
        Some("hinge") => Ok(Kind::Hinge),
        Some("driven") => Ok(Kind::Driven),
        Some("screw") => Ok(Kind::Screw),
        Some("ball") => Ok(Kind::Ball),
        Some("cylindrical") => Ok(Kind::Cylindrical),
        Some("universal") => Ok(Kind::Universal),
        _ => Err(SceneError::value(
            &o.at("kind"),
            v,
            format!("a body kind, one of {}", KINDS.join(", ")),
        )
        .adjusted(format!("set `kind` to one of {}", KINDS.join(", ")))),
    }
}

/// What a scene with no cord must still have (rung AN.4, 2.0.0's item 3):
/// a drive or another element (a joint entry, a spring, a coupling, a pin,
/// a slot, a law, a force law, a stop, a contact or a load).  A driven arm
/// with nothing attached is a scene; bodies alone, nothing driving, joining
/// or loading them, are refused by name at `tendons.cables` as versions 1
/// to 18 are read (this reader's), and at `cords` by the input commands
/// for a scene of version 19 ([`Scene::runnable`], rung AN.7: the reader
/// of version 19 takes a scene of bodies alone, as `involve guides`' own
/// scene is).
fn cordless(s: &Scene, t: &Tendons, raw: &Json, p: &Path) -> Result<(), SceneError> {
    if has_something(s, t) {
        return Ok(());
    }
    Err(SceneError::new(
        &p.key("cables"),
        raw.get("cables").map_or("nothing".into(), Json::brief),
        NOTHING_TO_RUN,
        "add a cord to `tendons.cables`, a drive to `drives`, or another element (a joint \
         entry, a spring, a coupling, a pin, a slot, a law, a force law, a stop, a contact or a \
         load)",
    ))
}

/// Whether `s` (with its section `t`) has a cord, a drive or another
/// element: [`cordless`]'s test and [`Scene::runnable`]'s.
pub(crate) fn has_something(scene: &Scene, section: &Tendons) -> bool {
    let world = &scene.scenario;
    !section.cables.is_empty()
        || !scene.drives.is_empty()
        || !section.joints.is_empty()
        || !section.springs.is_empty()
        || !section.joint_springs.is_empty()
        || !section.couplings.is_empty()
        || !section.pins.is_empty()
        || !section.slots.is_empty()
        || !section.laws.is_empty()
        || !section.forces.is_empty()
        || !world.stops.is_empty()
        || !world.contacts.is_empty()
        || !world.loads.is_empty()
}

/// What [`Scene::from_doc`] expects of a scene with no cord (rung AN.4),
/// one text, which the format page's rule and the tests quote.
pub const NOTHING_TO_RUN: &str =
    "a cord, a drive or another element (a scene of bodies alone has nothing to run)";

/// Each body of the tendon mode whose joint has more than one coordinate
/// (rung AC.2, 1.19.0: a ball, a cylindrical joint, a universal, a free
/// body) has no `parent` if it is free (AC.0's ruling 3 (a)), and gives
/// its `mass` and its `inertia`, refused by name at the one it
/// leaves out: it turns and travels on them, and the tendon mode takes no
/// mass from a mesh (a hinge with neither is refused by the model, "moves
/// on its joint with no mass"; these are refused as they are read, the
/// mass of a body of several coordinates being needed by every one of
/// them).  `bodies` is the list's path.
fn multi_masses(bodies: &[Body], at: &Path) -> Result<(), SceneError> {
    for (i, b) in bodies.iter().enumerate().filter(|(_, b)| b.kind.is_multi()) {
        let p = at.item(i, Some(&b.name));
        // AC.0's ruling 3 (a): the tendon mode's free body is the world's.  Refused here, in
        // the tendon mode only, so the particle solver's `free` (with a parent, as 1.18.0
        // read it) is unchanged (AC.2 attempt 3, the verifier's defect 1)
        if b.kind == Kind::Free
            && let Some(parent) = &b.parent
        {
            return Err(SceneError::new(
                &p.key("parent"),
                format!("{parent:?} on a free body"),
                "no parent: a free body is on the world (its six coordinates are the world's)",
                format!(
                    "remove `parent` from the free body {:?}, or change its `kind` to a joint on \
                     that parent",
                    b.name
                ),
            ));
        }
        if b.mass.is_none() {
            return Err(SceneError::missing(
                &p.key("mass"),
                format!(
                    "a mass (kg): a {} body moves on its {} coordinates with it, and the solver \
                     takes no mass from a mesh",
                    b.kind.name(),
                    b.kind.coordinates().len()
                ),
            ));
        }
        if b.inertia.is_none() {
            return Err(SceneError::missing(
                &p.key("inertia"),
                format!(
                    "an inertia about the com, body frame (kg m^2): a {} body turns with it",
                    b.kind.name()
                ),
            ));
        }
    }
    Ok(())
}

/// Each drive's `on` (rung AC.2, 1.19.0), refused by name: left out on a
/// body of more than one drivable coordinate (a cylindrical joint, a
/// universal), naming one it does not have, or given on any other body;
/// and a drive on a ball or a free body, whose turn is a rotation vector
/// that no table of an angle gives (AC.0's stop flag S4), refused at its
/// `type` in the tendon mode (`tendon`); the particle solver's `free`
/// body takes its drives as 1.18.0 read them (a ball is the tendon mode's
/// only).  A drive naming no body of the scene is the validator's to
/// refuse.  `drives` is the list's path.
fn drives_on(bodies: &[Body], drives: &[Drive], tendon: bool, at: &Path) -> Result<(), SceneError> {
    for (i, d) in drives.iter().enumerate() {
        let Some(b) = bodies.iter().find(|b| b.name == d.body) else {
            continue;
        };
        let p = at.item(i, Some(&d.body));
        if b.kind == Kind::Ball || (tendon && b.kind == Kind::Free) {
            return Err(SceneError::new(
                &p.key("type"),
                format!(
                    "{:?} on body {}, a {} body",
                    drive_type_name(d.kind),
                    b.name,
                    b.kind.name()
                ),
                "a drive on a joint whose coordinate a table gives: a ball's and a free body's \
                 turn is a rotation vector, not an angle, and neither takes a drive",
                format!(
                    "remove this drive, or set its `body` to a body other than {:?} that is \
                     not a ball or a free body",
                    b.name
                ),
            ));
        }
        match (b.kind.driven_on(), &d.on) {
            (Some(names), None) => {
                return Err(SceneError::missing(
                    &p.key("on"),
                    format!(
                        "the coordinate it drives, {}: a {} body has {}",
                        quoted_or(names),
                        b.kind.name(),
                        names.len()
                    ),
                ));
            }
            (Some(names), Some(on)) if !names.contains(&on.as_str()) => {
                return Err(SceneError::new(
                    &p.key("on"),
                    format!("{on:?} on body {}, a {} body", b.name, b.kind.name()),
                    format!(
                        "the coordinate it drives, {} (a {}'s)",
                        quoted_or(names),
                        b.kind.name()
                    ),
                    format!("set `on` to {}", quoted_or(names)),
                ));
            }
            (None, Some(on)) => {
                return Err(SceneError::new(
                    &p.key("on"),
                    format!("{on:?} on body {}, a {} body", b.name, b.kind.name()),
                    "no on: a drive names its coordinate on a cylindrical joint (\"turn\" or \
                     \"travel\") or a universal (\"a\" or \"b\") only; on any other body it \
                     drives its one coordinate",
                    format!("remove `on` (body {} has one coordinate to drive)", b.name),
                ));
            }
            _ => {}
        }
    }
    Ok(())
}

/// A drive's type as the scene names it.
fn drive_type_name(k: DriveKind) -> &'static str {
    match k {
        DriveKind::Angle => "angle",
        DriveKind::Velocity => "velocity",
        DriveKind::Motor => "motor",
    }
}

/// Names quoted and joined by "or": `"a" or "b"`.
fn quoted_or(names: &[&str]) -> String {
    let q: Vec<String> = names.iter().map(|n| format!("{n:?}")).collect();
    match q.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} or {last}", rest.join(", ")),
        _ => q.join(""),
    }
}

fn mode(o: &Obj) -> Result<Mode, SceneError> {
    let v = o.req("mode", "a solver mode")?;
    match v.as_str() {
        Some("dynamic") => Ok(Mode::Dynamic),
        Some("quasistatic") => Ok(Mode::Quasistatic),
        Some("tendon") => Ok(Mode::Tendon),
        _ => Err(SceneError::value(
            &o.at("mode"),
            v,
            format!("a solver mode, one of {}", MODES.join(", ")),
        )
        .adjusted(format!("set `mode` to one of {}", MODES.join(", ")))),
    }
}

fn boolean(o: &Obj, key: &str) -> bool {
    o.get(key).is_some_and(Json::truthy)
}

fn rows2(o: &Obj, key: &str, what: &str) -> Result<Option<Vec<[f64; 2]>>, SceneError> {
    o.some(key)
        .map(|t| {
            Ok(table(t, &o.at(key), 2, what)?
                .into_iter()
                .map(|r| [r[0], r[1]])
                .collect())
        })
        .transpose()
}

/// A screw's thread on its body (rung X.2, 1.14.0): its `pitch`, the
/// travel a turn, > 0 and finite, and its `hand`, `"right"` or `"left"`,
/// both required on a screw and refused by name on every other kind (a
/// pitch on a hinge is a slip, not a screw).  Null is "not given", as a
/// `parent`'s is: both are written only when set.
fn thread(o: &Obj, kind: Kind) -> Result<(Option<f64>, Option<Hand>), SceneError> {
    let (pitch, hand) = (o.some("pitch"), o.some("hand"));
    if kind != Kind::Screw {
        if let Some((key, v)) = [("pitch", pitch), ("hand", hand)]
            .into_iter()
            .find_map(|(k, v)| v.map(|v| (k, v)))
        {
            return Err(SceneError::new(
                &o.at(key),
                format!("{} on a {} body", v.brief(), kind.name()),
                format!("no {key}: a screw's thread only (`kind` \"screw\")"),
                format!("remove `{key}`, or set `kind` to \"screw\""),
            ));
        }
        return Ok((None, None));
    }
    let what = "a screw's pitch, its travel a turn, > 0 and finite (m)";
    let p = num(o.req("pitch", what)?, &o.at("pitch"))?;
    if !(p > 0.0 && p.is_finite()) {
        return Err(SceneError::new(
            &o.at("pitch"),
            p.to_string(),
            what,
            "set `pitch` to the screw's travel a turn, a finite number > 0 (m)",
        ));
    }
    let what = "a screw's hand, \"right\" or \"left\" (a right-hand screw turning positively \
                about its axis advances along it)";
    let h = o.req("hand", what)?;
    let hand = match h.as_str() {
        Some("right") => Hand::Right,
        Some("left") => Hand::Left,
        _ => {
            return Err(SceneError::value(&o.at("hand"), h, what)
                .adjusted("set `hand` to \"right\" or \"left\""));
        }
    };
    Ok((Some(p), Some(hand)))
}

/// The fields of a joint of more than one axis on its body (rung AC.2,
/// 1.19.0): a ball's `point`, a universal's `point`, `axis_a` and
/// `axis_b`, each required on its kinds and refused by name on every other
/// (a point on a hinge is a slip: a hinge turns about its `position`); a
/// ball's or a universal's `axis` refused (a ball has none, a universal's
/// are its two).  (A free body's `parent` is refused in the tendon mode
/// only, by `multi_masses`: the particle solver's `free` reads as 1.18.0
/// read it.)  Null is "not given", as a `parent`'s is: each
/// is written only when set.  Their sizes and the universal's axes across
/// each other are the validator's (`validate.rs`, `LENGTH`, `DIRECTION`,
/// `AXES_PARALLEL`'s bound).
type JointFields = (Option<[f64; 3]>, Option<[f64; 3]>, Option<[f64; 3]>);

fn joint_fields(o: &Obj, kind: Kind) -> Result<JointFields, SceneError> {
    // (the field, the kinds it is on, what it is)
    let fields: [(&str, &[Kind], &str); 3] = [
        (
            "point",
            &[Kind::Ball, Kind::Universal],
            "a ball's or a universal's point, [x, y, z] in the world at the scene's pose (m), \
             the centre it turns about",
        ),
        (
            "axis_a",
            &[Kind::Universal],
            "a universal's first axis, [x, y, z] in the world at the scene's pose, on its parent",
        ),
        (
            "axis_b",
            &[Kind::Universal],
            "a universal's second axis, [x, y, z] in the world at the scene's pose, across \
             axis_a",
        ),
    ];
    let mut out = [None; 3];
    for (k, (key, on, what)) in fields.iter().enumerate() {
        let given = o.some(key);
        if !on.contains(&kind) {
            if let Some(v) = given {
                let kinds: Vec<String> = on.iter().map(|x| format!("{:?}", x.name())).collect();
                return Err(SceneError::new(
                    &o.at(key),
                    format!("{} on a {} body", v.brief(), kind.name()),
                    format!(
                        "no {key}: {} only (`kind` {})",
                        if on.len() == 1 {
                            "a universal's"
                        } else {
                            "a ball's or a universal's"
                        },
                        kinds.join(" or ")
                    ),
                    format!("remove `{key}`, or set `kind` to {}", kinds.join(" or ")),
                ));
            }
            continue;
        }
        let v = o.req(key, what)?;
        out[k] = Some(vec3(v, &o.at(key))?);
    }
    if matches!(kind, Kind::Ball | Kind::Universal)
        && let Some(v) = o.some("axis")
    {
        return Err(SceneError::new(
            &o.at("axis"),
            format!("{} on a {} body", v.brief(), kind.name()),
            "no axis on a ball or a universal: a ball turns about its `point` every way, and a \
             universal's axes are its `axis_a` and `axis_b`",
            if kind == Kind::Ball {
                "remove `axis` (a ball turns about its `point`)"
            } else {
                "remove `axis` (a universal's axes are its `axis_a` and `axis_b`)"
            },
        ));
    }
    Ok((out[0], out[1], out[2]))
}

#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
)]
fn body(v: &Json, path: Path) -> Result<Body, SceneError> {
    let o = Obj::of(v, path, "a body")?;
    let q = nums(
        o.req("quaternion", "four numbers [x, y, z, w]")?,
        &o.at("quaternion"),
        Some(4),
        "four numbers [x, y, z, w]",
    )?;
    let inertia = match o.some("inertia") {
        None => None,
        Some(i) => {
            // np.asarray(I, float).reshape(3, 3): [[...] x3] or a flat 9
            let what = "a 3x3 inertia [[Ixx, Ixy, Ixz], [...], [...]] (or its 9 numbers)";
            let flat = match i {
                Json::Array(rows)
                    if rows.len() == 3 && rows.iter().all(|r| matches!(r, Json::Array(_))) =>
                {
                    let mut f = Vec::new();
                    for (k, r) in rows.iter().enumerate() {
                        f.extend(nums(r, &o.at("inertia").item(k, None), Some(3), what)?);
                    }
                    f
                }
                _ => nums(i, &o.at("inertia"), Some(9), what)?,
            };
            Some([
                [flat[0], flat[1], flat[2]],
                [flat[3], flat[4], flat[5]],
                [flat[6], flat[7], flat[8]],
            ])
        }
    };
    let guides = o
        .list("guides", "guides")?
        .into_iter()
        .map(|(p, g)| parse_guide(g, &p))
        .collect::<Result<_, _>>()?;
    let name = o.string("name")?;
    let kind = kind(&o)?;
    let (pitch, hand) = thread(&o, kind)?;
    let (point, axis_a, axis_b) = joint_fields(&o, kind)?;
    Ok(Body {
        name,
        kind,
        mesh: o.string_opt("mesh")?,
        material: o.string("material")?,
        position: o.vec3("position")?,
        quaternion: [q[0], q[1], q[2], q[3]],
        mass: o.f64_opt("mass")?,
        com: o.vec3_opt("com")?,
        inertia,
        density: o.f64_opt("density")?,
        axis: o.vec3_opt("axis")?,
        pitch,
        hand,
        point,
        axis_a,
        axis_b,
        parent: o.string_opt("parent")?,
        samples: o.f64_opt("samples")?,
        grooves: o.get("grooves").cloned().unwrap_or(Json::Null),
        sample_subset: o.get("sample_subset").cloned().unwrap_or(Json::Null),
        sample_margin: o.f64_opt("sample_margin")?,
        play: o.f64("play")?,
        joint_point: o.vec3_opt("joint_point")?,
        tilt: o.get("tilt").cloned().unwrap_or(Json::Null),
        wrap: boolean(&o, "wrap"),
        guides,
        // rung F.3 (1.7.0): null is "not given", as a `parent`'s is (both are written only when set)
        color: o
            .some("color")
            .map(|v| color(v, &o.at("color")))
            .transpose()?,
        // rung AH.8 (1.23.0): null is "not given", as the colour's is (both written only when set)
        shape: o
            .some("shape")
            .map(|v| body_shape(v, o.at("shape")))
            .transpose()?,
    })
}

/// What a body's `shape` is, as a refusal says it (rung AH.8).
const SHAPE_EXPECTED: &str = "a shape {\"type\": \"box\", \"size\": [x, y, z]} or {\"type\": \"cylinder\", \"radius\": r, \"length\": l}, optionally with an \"offset\" {\"position\", \"quaternion\"}";

/// A body's `shape` (rung AH.8, 1.23.0): its type, the sizes that type
/// needs and no other's, and its optional offset, each refused by name;
/// null inside it is refused, as every display field's is (rung AH.3).
fn body_shape(v: &Json, path: Path) -> Result<BodyShape, SceneError> {
    if !matches!(v, Json::Object(_)) {
        return Err(SceneError::value(&path, v, SHAPE_EXPECTED).adjusted(
            "replace `shape` with an object {\"type\": \"box\", \"size\": [x, y, z]} or \
             {\"type\": \"cylinder\", \"radius\": r, \"length\": l}",
        ));
    }
    let o = Obj::of(v, path, "a body's shape")?;
    unlisted(
        o.kv,
        &o.path,
        &["type", "size", "radius", "length", "offset"],
        "shape",
    )?;
    let ty = o.req(
        "type",
        "\"box\" or \"cylinder\" (a \"sphere\" is a later addition)",
    )?;
    let solid = match ty.as_str() {
        Some("box") => {
            for k in ["radius", "length"] {
                if o.get(k).is_some() {
                    return Err(SceneError::new(
                        &o.at(k),
                        format!("{k:?} on a box"),
                        "a box's `size` [x, y, z] only (a `radius` and a `length` are a cylinder's)",
                        format!(
                            "remove `{k}`, giving the box's sides in `size`, or set `type` to \"cylinder\""
                        ),
                    ));
                }
            }
            let what = "a box's three sides [x, y, z] (m)";
            let s = nums(o.req("size", what)?, &o.at("size"), Some(3), what)?;
            Solid::Box {
                size: [s[0], s[1], s[2]],
            }
        }
        Some("cylinder") => {
            if o.get("size").is_some() {
                return Err(SceneError::new(
                    &o.at("size"),
                    "\"size\" on a cylinder".to_string(),
                    "a cylinder's `radius` and `length` only (a `size` is a box's)",
                    "remove `size`, giving the cylinder's `radius` and `length`, or set `type` to \"box\"",
                ));
            }
            let radius = num(o.req("radius", "a cylinder's radius (m)")?, &o.at("radius"))?;
            let length = num(
                o.req("length", "a cylinder's length along its axis (m)")?,
                &o.at("length"),
            )?;
            Solid::Cylinder { radius, length }
        }
        _ => {
            return Err(SceneError::value(
                &o.at("type"),
                ty,
                "\"box\" or \"cylinder\" (a \"sphere\" is a later addition)",
            )
            .adjusted("set `type` to \"box\" or \"cylinder\""));
        }
    };
    let (mut position, mut quaternion, mut offset) = ([0.0; 3], [0.0, 0.0, 0.0, 1.0], false);
    if let Some(x) = o.get("offset") {
        let off = Obj::of(
            x,
            o.at("offset"),
            "a shape's offset {\"position\", \"quaternion\"}",
        )?;
        unlisted(
            off.kv,
            &off.path,
            &["position", "quaternion"],
            "shape's offset",
        )?;
        if let Some(p) = off.get("position") {
            position = vec3(p, &off.at("position"))?;
        }
        if let Some(q) = off.get("quaternion") {
            let what = "four numbers [x, y, z, w]";
            let n = nums(q, &off.at("quaternion"), Some(4), what)?;
            quaternion = [n[0], n[1], n[2], n[3]];
        }
        offset = true;
    }
    Ok(BodyShape {
        solid,
        position,
        quaternion,
        offset,
    })
}

fn cable(v: &Json, path: Path) -> Result<Cable, SceneError> {
    let o = Obj::of(v, path, "a cable")?;
    let points = match o.req("points", "the route as laid, [[x, y, z], ...]")? {
        Json::Array(a) => a
            .iter()
            .enumerate()
            .map(|(i, p)| vec3(p, &o.at("points").item(i, None)))
            .collect::<Result<_, _>>()?,
        x => {
            return Err(SceneError::value(
                &o.at("points"),
                x,
                "the route as laid, [[x, y, z], ...]",
            ));
        }
    };
    let pretension = match o.req("pretension", "a tension (N) or [[s, T], ...]")? {
        t @ Json::Array(_) => CablePretension::Table(
            table(t, &o.at("pretension"), 2, "[[s, T], ...]")?
                .into_iter()
                .map(|r| [r[0], r[1]])
                .collect(),
        ),
        t => CablePretension::Uniform(crate::read::num(t, &o.at("pretension"))?),
    };
    Ok(Cable {
        name: o.string("name")?,
        points,
        diameter: o.f64("diameter")?,
        ea: o.f64("EA")?,
        density: o.f64("density")?,
        material: o.string("material")?,
        features: o.get("features").cloned().unwrap_or(Json::Null),
        pretension,
        break_load: o.f64_opt("break_load")?,
        safety_factor: o.f64("safety_factor")?,
        slack: o.f64("slack")?,
        particles: boolean(&o, "particles"),
        drawn: o.get("drawn").cloned().unwrap_or(Json::Null),
        running_tension: o.f64_opt("running_tension")?,
    })
}

fn drive(v: &Json, path: Path) -> Result<Drive, SceneError> {
    let o = Obj::of(v, path, "a drive")?;
    let t = o.req("type", "a drive type")?;
    let kind = match t.as_str() {
        Some("angle") => DriveKind::Angle,
        Some("velocity") => DriveKind::Velocity,
        Some("motor") => DriveKind::Motor,
        _ => {
            return Err(SceneError::value(
                &o.at("type"),
                t,
                "a drive type: angle, velocity or motor",
            )
            .adjusted("set `type` to \"angle\", \"velocity\" or \"motor\""));
        }
    };
    let current = match o.some("current") {
        None => None,
        Some(c) => {
            let c = Obj::of(
                c,
                o.at("current"),
                "a motor's current line {i0, i_stall, limit}",
            )?;
            Some(MotorCurrent {
                i0: c.f64("i0")?,
                i_stall: c.f64("i_stall")?,
                limit: c.f64_opt("limit")?,
            })
        }
    };
    Ok(Drive {
        body: o.string("body")?,
        kind,
        on: o.string_opt("on")?,
        angle: rows2(&o, "angle", "[[t, angle], ...]")?,
        velocity: o.f64_opt("velocity")?,
        stall_torque: o.f64_opt("stall_torque")?,
        noload_speed: o.f64_opt("noload_speed")?,
        duty: rows2(&o, "duty", "[[t, duty], ...]")?,
        torque_limit: o.f64_opt("torque_limit")?,
        current,
        stall_window: o.f64_opt("stall_window")?,
        stall_fraction: o.f64("stall_fraction")?,
    })
}

fn scenario(v: &Json, path: Path) -> Result<Scenario, SceneError> {
    let o = Obj::of(v, path, "the scenario")?;
    let loads = o
        .list("loads", "loads {body, point, force}")?
        .into_iter()
        .map(|(p, l)| {
            let l = Obj::of(l, p, "a load {body, point, force}")?;
            let what = "[[t, fx, fy, fz], ...] (N, world)";
            let force = table(l.req("force", what)?, &l.at("force"), 4, what)?;
            Ok(Load {
                body: l.string("body")?,
                // ld.get("point", b.com): absent the com, null refused
                point: l.vec3_strict("point")?,
                force: force
                    .into_iter()
                    .map(|r| [r[0], r[1], r[2], r[3]])
                    .collect(),
                // rung AN.11 (2.0.0's item 4): how its arrow is drawn, its
                // `draw` and `color` (a load's other keys are kept unread,
                // as Python kept them, as a stop's are)
                looks: looks_of(&l, &["color"])?,
            })
        })
        .collect::<Result<_, SceneError>>()?;
    let stops = o
        .list("stops", "stops {body_a, face_a, body_b, face_b}")?
        .into_iter()
        .map(|(p, s)| {
            let s = Obj::of(s, p, "a stop {body_a, face_a, body_b, face_b}")?;
            Ok(Stop {
                body_a: s.string("body_a")?,
                face_a: s.string("face_a")?,
                body_b: s.string("body_b")?,
                face_b: s.string("face_b")?,
                // rung AH.3 (1.23.0): a stop's display fields, null refused as a contact's `mu`
                // is (a stop's other keys are kept unread, as Python kept them)
                looks: looks_of(&s, &["depth", "color"])?,
            })
        })
        .collect::<Result<_, SceneError>>()?;
    let contacts = contacts(&o)?;
    Ok(Scenario {
        gravity: o.vec3("gravity")?,
        duration: o.f64("duration")?,
        output_rate: o.f64("output_rate")?,
        loads,
        expect: o.get("expect").cloned().unwrap_or(Json::Null),
        taut: o.get("taut").cloned().unwrap_or(Json::Null),
        stops,
        contacts,
    })
}

/// The scenario's contacts (rung Y.2, 1.15.0): each an object of the
/// fields the format's table lists for `scenario.contacts[]` (any other
/// refused, as the tendons section's are since rung M.6), its names
/// strings, its `mu` a number when given (null refused: left out, it is
/// the friction table's); the names unique among the contacts.  What needs
/// the bodies (each name a body and one guide of it, the kinds, the pair,
/// the geometry) is the validator's.
fn contacts(o: &Obj) -> Result<Vec<Contact>, SceneError> {
    let names: Vec<&str> = crate::format::FIELDS
        .iter()
        // the table is keyed by version 19's paths (rung AN.7)
        .filter(|f| crate::format::section_of(f.path) == "contacts[]")
        .map(|f| crate::format::name_of(f.path))
        .collect();
    let out: Vec<Contact> = o
        .list(
            "contacts",
            "contacts {name, body_a, guide_a, body_b, guide_b, mu}",
        )?
        .into_iter()
        .map(|(p, c)| {
            let c = Obj::of(
                c,
                p,
                "a contact {name, body_a, guide_a, body_b, guide_b, mu}",
            )?;
            unlisted(c.kv, &c.path, &names, "contact")?;
            Ok(Contact {
                name: c.string("name")?,
                body_a: c.string("body_a")?,
                guide_a: c.string("guide_a")?,
                body_b: c.string("body_b")?,
                guide_b: c.string("guide_b")?,
                mu: c.f64_strict("mu")?,
                // rung AN.10: its mark's `size`
                looks: looks_of(&c, &["color", "size"])?,
            })
        })
        .collect::<Result<_, SceneError>>()?;
    let mut seen = std::collections::HashSet::new();
    if let Some((i, c)) = out
        .iter()
        .enumerate()
        .find(|(_, c)| !seen.insert(c.name.as_str()))
    {
        return Err(SceneError::new(
            &o.at("contacts").item(i, Some(&c.name)).key("name"),
            format!("{:?}, a second time", c.name),
            "a name unique among the contacts (outputs and events name a contact by it)",
            format!("rename this contact or the earlier {:?}", c.name),
        ));
    }
    Ok(out)
}

fn solver(v: &Json, path: Path) -> Result<SolverSettings, SceneError> {
    let o = Obj::of(v, path, "the solver settings")?;
    let i = |k: &str| int(o.req(k, "an integer")?, &o.at(k));
    Ok(SolverSettings {
        spacing: o.f64("spacing")?,
        substep: o.f64("substep")?,
        iterations: i("iterations")?,
        contact_margin: o.f64("contact_margin")?,
        penetration_target: o.f64("penetration_target")?,
        slack_tension: o.f64("slack_tension")?,
        damping: o.f64("damping")?,
        damping_until: o.f64_opt("damping_until")?,
        theta: o.f64("theta")?,
        beta_damping: o.f64("beta_damping")?,
        release_margin: o.f64("release_margin")?,
        friction_iterations: i("friction_iterations")?,
        lay_forces: boolean(&o, "lay_forces"),
        crease: boolean(&o, "crease"),
        wrap: boolean(&o, "wrap"),
        lay_settle: i("lay_settle")?,
        adaptive: o.get("adaptive").cloned().unwrap_or(Json::Null),
        mode: mode(&o)?,
        step: o.f64_opt("step")?,
        newton_tol: o.f64_opt("newton_tol")?,
        newton_max: o.int_opt("newton_max")?,
    })
}

fn friction(v: &Json, path: &Path) -> Result<Vec<Friction>, SceneError> {
    let what = "[material, material, mu]";
    let Json::Array(rows) = v else {
        return Err(SceneError::value(
            path,
            v,
            format!("a friction table [{what}, ...]"),
        ));
    };
    rows.iter()
        .enumerate()
        .map(|(i, r)| {
            let p = path.item(i, None);
            match r {
                Json::Array(x) if x.len() == 3 => Ok(Friction {
                    a: string(&x[0], &p.item(0, None))?,
                    b: string(&x[1], &p.item(1, None))?,
                    mu: crate::read::num(&x[2], &p.item(2, None))?,
                }),
                _ => Err(SceneError::value(&p, r, what)),
            }
        })
        .collect()
}

fn list_of<T>(
    d: &Obj,
    key: &str,
    what: &str,
    f: fn(&Json, Path) -> Result<T, SceneError>,
) -> Result<Vec<T>, SceneError> {
    d.list(key, what)?
        .into_iter()
        .map(|(p, v)| f(v, p))
        .collect()
}

impl Scene {
    /// Reads the model from a written-form document (as [`Scene::doc`]
    /// gives it) and checks it.
    ///
    /// # Errors
    ///
    /// A field that is missing, of the wrong type or out of range; the error names its path.
    pub(crate) fn from_legacy_doc(doc: Json, path: Option<PathBuf>) -> Result<Scene, SceneError> {
        Scene::from_legacy_doc_as(doc, path, true)
    }

    /// [`Scene::from_legacy_doc`], refusing a scene of bodies alone
    /// ([`cordless`]) when `refuse_cordless` (versions 1 to 18) and not for
    /// the old form of a version-19 document (rung AN.7: that refusal is the
    /// input commands', [`Scene::runnable`]).
    #[expect(
        clippy::many_single_char_names,
        reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
    )]
    pub(crate) fn from_legacy_doc_as(
        doc: Json,
        path: Option<PathBuf>,
        refuse_cordless: bool,
    ) -> Result<Scene, SceneError> {
        let d = Obj::of(&doc, Path::root(), "a scene")?;
        let get = |k: &str| d.get(k).cloned().unwrap_or(Json::Null);
        let tendons_raw = d.some("tendons").cloned();
        let mut s = Scene {
            path,
            read_version: d.int_opt("involve_scene")?.unwrap_or(0),
            friction: friction(&get("friction"), &d.at("friction"))?,
            bodies: list_of(&d, "bodies", "bodies", body)?,
            cables: list_of(&d, "cables", "cables", cable)?,
            drives: list_of(&d, "drives", "drives", drive)?,
            scenario: scenario(&get("scenario"), d.at("scenario"))?,
            solver: solver(&get("solver"), d.at("solver"))?,
            mesh_deflection: d.f64_opt("mesh_deflection")?,
            min_wall: d.f64_opt("min_wall")?,
            design_check: boolean(&d, "design_check"),
            acknowledged: d
                .list("acknowledged", "{region, reason}")?
                .into_iter()
                .map(|(p, a)| {
                    let a = Obj::of(a, p, "an acknowledged finding {region, reason}")?;
                    Ok(Acknowledged {
                        region: a.string("region")?,
                        reason: a.string_opt("reason")?,
                    })
                })
                .collect::<Result<_, SceneError>>()?,
            tendons: None,
            members: None,
            doc: Json::Null,
        };
        s.validate_g1()?;
        // tendon.validate: when there is a section, or the mode says tendon
        if tendons_raw.is_some() || s.solver.mode == Mode::Tendon {
            let p = d.at("tendons");
            let Some(t) = &tendons_raw else {
                return Err(
                    SceneError::missing(&p, "a tendons section (solver.mode is 'tendon')")
                        .adjusted(
                            "add a `tendons` section (its `cables` may be empty), or set \
                         `solver.mode` to \"dynamic\" or \"quasistatic\"",
                        ),
                );
            };
            // rung AN.4 (2.0.0's item 3): a section's `cables` may be empty or absent (until then
            // refused, "a tendons section with at least one cable", and a mechanism with no cord
            // carried a slack stay between two fixed bodies); a scene of bodies alone is refused
            // below ([`cordless`])
            if s.solver.mode != Mode::Tendon {
                let m = d.at("solver").key("mode");
                let found = d
                    .get("solver")
                    .and_then(|x| x.get("mode"))
                    .map_or("nothing".into(), Json::brief);
                return Err(SceneError::new(
                    &m,
                    found,
                    "\"tendon\" (a scene with tendons runs in the tendon mode)",
                    "set `solver.mode` to \"tendon\", or remove the `tendons` section",
                ));
            }
            let t_raw = t;
            let t = parse_tendons(t, &p, &s.bodies, &s.drives)?;
            // rung AC.2 (1.19.0): the tendon mode reads a free body (until then refused here,
            // "expected a tier-1 joint in the tendon mode"), and each joint of more than one
            // coordinate is given its mass and inertia; `Model::new` refuses each by name until
            // the step has its coordinates
            multi_masses(&s.bodies, &d.at("bodies"))?;
            if refuse_cordless {
                cordless(&s, &t, t_raw, &p)?;
            }
            s.tendons = Some(t);
        } else if let Some((i, b)) = s
            .bodies
            .iter()
            .enumerate()
            .find(|(_, b)| b.kind.is_multi() && b.kind != Kind::Free)
        {
            // rung AC.2 (1.19.0): a ball, a cylindrical joint and a universal are the tendon
            // mode's (the particle solver's `free` reads as it did)
            return Err(SceneError::new(
                &d.at("bodies").item(i, Some(&b.name)).key("kind"),
                format!("{:?} in a scene with no tendons section", b.kind.name()),
                "a ball, a cylindrical joint or a universal in the tendon mode only (a scene \
                 with a `tendons` section)",
                "change this body's `kind`, or add a `tendons` section and set `solver.mode` to \
                 \"tendon\"",
            ));
        }
        drives_on(&s.bodies, &s.drives, s.tendons.is_some(), &d.at("drives"))?;
        for (i, b) in s.bodies.iter().enumerate() {
            if b.kind.has_axis() && b.axis.is_none() {
                return Err(SceneError::missing(
                    &d.at("bodies").item(i, Some(&b.name)).key("axis"),
                    format!("an axis (world frame): a {} body has one", b.kind.name()),
                ));
            }
        }
        s.doc = doc;
        Ok(s)
    }

    /// Rung G.1's rules (`Scene.validate_g1`): a scene with guides
    /// declares the deflection its meshes were made at, and every stop
    /// names two face guides that exist.  (The mode and each guide are
    /// checked as they are read.)
    fn validate_g1(&self) -> Result<(), SceneError> {
        let root = Path::root();
        if self.bodies.iter().any(|b| !b.guides.is_empty())
            && !self.mesh_deflection.is_some_and(|m| m > 0.0)
        {
            return Err(SceneError::new(
                &root.key("mesh_deflection"),
                self.mesh_deflection
                    .map_or("nothing".to_string(), |m| m.to_string()),
                "the deflection the meshes were made at, > 0 (a scene with guides: guides_on_mesh floors each guide's derived deflection at it)",
                "set `mesh_deflection` to the deflection the meshes were made at, a number > 0",
            ));
        }
        for (i, st) in self.scenario.stops.iter().enumerate() {
            let p = root.key("scenario").key("stops").item(i, None);
            for (bk, b, fk, face) in [
                ("body_a", &st.body_a, "face_a", &st.face_a),
                ("body_b", &st.body_b, "face_b", &st.face_b),
            ] {
                let Some(body) = self.bodies.iter().find(|x| &x.name == b) else {
                    return Err(SceneError::new(
                        &p.key(bk),
                        format!("{b:?}"),
                        "the name of a body of the scene",
                        format!(
                            "set `{bk}` to one of the scene's bodies: {}",
                            crate::tendons::offered_bodies(
                                &self
                                    .bodies
                                    .iter()
                                    .map(|x| x.name.as_str())
                                    .collect::<Vec<_>>()
                            )
                        ),
                    ));
                };
                if !body
                    .guides
                    .iter()
                    .any(|g| g.name.as_deref() == Some(face.as_str()) && g.is_face())
                {
                    let faces: Vec<&str> = body
                        .guides
                        .iter()
                        .filter(|g| g.is_face())
                        .filter_map(|g| g.name.as_deref())
                        .collect();
                    return Err(SceneError::new(
                        &p.key(fk),
                        format!(
                            "{face:?} (body {b}'s face guides: {})",
                            if faces.is_empty() {
                                "none".into()
                            } else {
                                faces.join(", ")
                            }
                        ),
                        format!("the name of a face guide on body {b}"),
                        if faces.is_empty() {
                            format!("add a face guide named {face:?} to body {b}")
                        } else {
                            format!(
                                "set `{fk}` to one of {}, or add a face guide named {face:?} to \
                                 body {b}",
                                faces.join(", ")
                            )
                        },
                    ));
                }
            }
        }
        Ok(())
    }
}
