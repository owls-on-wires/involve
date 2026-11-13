//! A scene file's document as Python's `Scene.load` then `Scene.to_dict`
//! make it: the written form (crate-internal).
//!
//! Python reads each section into a dataclass (`Body(**b)`, `Scenario(**d)`
//! ...), which refuses a field it does not have and one it needs that is
//! missing, and fills every other field with its default; `asdict` then
//! writes every field, in the dataclass's order, with the value as it was
//! read (an int stays an int, a nested dict keeps its keys' order).  The
//! tables below are those dataclasses, field by field, in their order, with
//! their defaults as Python writes them.  Top-level keys the Python does
//! not read are dropped, as `d.get` drops them; `design_check` is written
//! as `bool(x)`, `acknowledged` as `list(x)`; the version is 3 when the
//! scene has a `tendons` section (not null), else 2, whatever was read.

use crate::error::{Path, SceneError};
use crate::json::Json;
use crate::read::label;

/// A dataclass field: its name, and its default (`None`: required).
pub(crate) type Field = (&'static str, Option<fn() -> Json>);

fn f(x: f64) -> Json {
    Json::Float(x)
}

fn floats(xs: &[f64]) -> Json {
    Json::Array(xs.iter().map(|x| Json::Float(*x)).collect())
}

fn null() -> Json {
    Json::Null
}

fn empty() -> Json {
    Json::Array(Vec::new())
}

fn no() -> Json {
    Json::Bool(false)
}

fn s(x: &str) -> Json {
    Json::Str(x.to_string())
}

/// `scene.Body`'s fields.
pub(crate) const BODY: &[Field] = &[
    ("name", None),
    ("kind", Some(|| s("fixed"))),
    ("mesh", Some(null)),
    ("material", Some(|| s("default"))),
    ("position", Some(|| floats(&[0.0, 0.0, 0.0]))),
    ("quaternion", Some(|| floats(&[0.0, 0.0, 0.0, 1.0]))),
    ("mass", Some(null)),
    ("com", Some(null)),
    ("inertia", Some(null)),
    ("density", Some(null)),
    ("axis", Some(null)),
    // rung M.4b: written only when set (WRITTEN_WHEN_SET)
    ("parent", Some(null)),
    ("samples", Some(null)),
    ("grooves", Some(empty)),
    ("sample_subset", Some(null)),
    ("sample_margin", Some(null)),
    ("play", Some(|| f(0.0))),
    ("joint_point", Some(null)),
    ("tilt", Some(null)),
    ("wrap", Some(|| Json::Bool(true))),
    ("guides", Some(empty)),
];

/// Fields written only when the scene sets them (not null): absent, they
/// mean what every scene before them meant, and a scene without them
/// writes the bytes it always did (rung M.4b: a body's `parent`, absent
/// for the world).  The Python dataclasses have no such field; Involve's
/// format grows by them alone (GOAL.md, ground rule 1's named exception).
pub(crate) const WRITTEN_WHEN_SET: &[&str] = &["parent"];

/// `scene.Cable`'s fields (the particle solver's cables).
pub(crate) const CABLE: &[Field] = &[
    ("name", None),
    ("points", None),
    ("diameter", None),
    ("EA", None),
    ("density", Some(|| f(970.0))),
    ("material", Some(|| s("default"))),
    ("features", Some(empty)),
    ("pretension", Some(|| f(0.0))),
    ("break_load", Some(null)),
    ("safety_factor", Some(|| f(1.0))),
    ("slack", Some(|| f(0.0))),
    ("particles", Some(no)),
    ("drawn", Some(null)),
    ("running_tension", Some(null)),
];

/// `scene.Drive`'s fields.
pub(crate) const DRIVE: &[Field] = &[
    ("body", None),
    ("type", None),
    ("angle", Some(null)),
    ("velocity", Some(null)),
    ("stall_torque", Some(null)),
    ("noload_speed", Some(null)),
    ("duty", Some(null)),
    ("torque_limit", Some(null)),
    ("current", Some(null)),
    ("stall_window", Some(null)),
    ("stall_fraction", Some(|| f(0.05))),
];

/// `scene.Scenario`'s fields.
pub(crate) const SCENARIO: &[Field] = &[
    ("gravity", Some(|| floats(&[0.0, 0.0, -9.81]))),
    ("duration", Some(|| f(1.0))),
    ("output_rate", Some(|| f(100.0))),
    ("loads", Some(empty)),
    ("expect", Some(empty)),
    ("taut", Some(empty)),
    ("stops", Some(empty)),
];

/// `scene.SolverSettings`'s fields.
pub(crate) const SOLVER: &[Field] = &[
    ("spacing", Some(|| f(3e-4))),
    ("substep", Some(|| f(1e-4))),
    ("iterations", Some(|| Json::Int(2))),
    ("contact_margin", Some(|| f(2e-4))),
    ("penetration_target", Some(|| f(1e-6))),
    ("slack_tension", Some(|| f(1e-3))),
    ("damping", Some(|| f(0.0))),
    ("damping_until", Some(null)),
    ("theta", Some(|| f(0.5))),
    ("beta_damping", Some(|| f(0.1))),
    ("release_margin", Some(|| f(5e-5))),
    ("friction_iterations", Some(|| Json::Int(4))),
    ("lay_forces", Some(no)),
    ("crease", Some(no)),
    ("wrap", Some(no)),
    ("lay_settle", Some(|| Json::Int(0))),
    ("adaptive", Some(null)),
    ("mode", Some(|| s("dynamic"))),
    ("step", Some(null)),
    ("newton_tol", Some(null)),
    ("newton_max", Some(null)),
];

/// What a scene without tendons is written as (`scene.SCENE_VERSION`,
/// unchanged since rung G.1).
pub const SCENE_VERSION: i64 = 2;
/// What a scene with a `tendons` section is written as
/// (`scene.TENDON_SCENE_VERSION`, rung T.1).
pub const TENDON_SCENE_VERSION: i64 = 3;
/// The versions this reader takes (`scene.READ_VERSIONS`: version 1 files
/// load unchanged, every later addition being optional).
pub const READ_VERSIONS: [i64; 3] = [1, 2, 3];

/// One dataclass from the object `v` (`Cls(**v)`): every field in order,
/// the value read or the default.
fn dataclass(v: &Json, path: &Path, fields: &[Field], what: &str) -> Result<Json, SceneError> {
    let Json::Object(kv) = v else {
        return Err(SceneError::value(path, v, format!("an object ({what})")));
    };
    for (k, _) in kv {
        if !fields.iter().any(|(n, _)| n == k) {
            let names: Vec<&str> = fields.iter().map(|(n, _)| *n).collect();
            let v = kv
                .iter()
                .find(|(q, _)| q == k)
                .map(|(_, v)| v.brief())
                .unwrap_or_default();
            let whose = if what.ends_with('s') {
                format!("{what}'")
            } else {
                format!("{what}'s")
            };
            return Err(SceneError::new(
                &path.key(k),
                format!("{k:?}: {v}, a field the format's {what} does not have"),
                format!("one of {whose} fields: {}", names.join(", ")),
            ));
        }
    }
    let mut out = Vec::with_capacity(fields.len());
    for (name, default) in fields {
        let given = kv.iter().find(|(k, _)| k == name);
        if WRITTEN_WHEN_SET.contains(name) && given.is_none_or(|(_, x)| matches!(x, Json::Null)) {
            continue;
        }
        let x = match (given, default) {
            (Some((_, x)), _) => x.clone(),
            (None, Some(d)) => d(),
            (None, None) => {
                return Err(SceneError::missing(
                    &path.key(name),
                    format!("{what}'s required field {name}"),
                ));
            }
        };
        out.push((name.to_string(), x));
    }
    Ok(Json::Object(out))
}

/// A list of dataclasses (`[Cls(**x) for x in d.get(key, [])]`).
fn dataclasses(d: &Json, key: &str, fields: &[Field], what: &str) -> Result<Json, SceneError> {
    let path = Path::root().key(key);
    match d.get(key) {
        None => Ok(empty()),
        Some(Json::Array(a)) => {
            let items: Result<Vec<Json>, SceneError> = a
                .iter()
                .enumerate()
                .map(|(i, x)| dataclass(x, &path.item(i, label(x)), fields, what))
                .collect();
            Ok(Json::Array(items?))
        }
        Some(v) => Err(SceneError::value(
            &path,
            v,
            format!("a list of {what} objects"),
        )),
    }
}

/// Python's `involve_scene not in READ_VERSIONS` (`1.0 == 1` and `True ==
/// 1` in Python, so both are version 1 there, and here).
#[expect(
    clippy::float_cmp,
    reason = "a version written as a float is an integer exactly or not one"
)]
#[expect(
    clippy::cast_precision_loss,
    reason = "the versions are small integers: exact both ways"
)]
#[expect(
    clippy::cast_possible_truncation,
    reason = "the versions are small integers: exact both ways"
)]
fn version(v: Option<&Json>) -> Option<i64> {
    match v? {
        Json::Int(i) if READ_VERSIONS.contains(i) => Some(*i),
        Json::Float(x) if READ_VERSIONS.iter().any(|r| *r as f64 == *x) => Some(*x as i64),
        Json::Bool(true) => Some(1),
        _ => None,
    }
}

/// The document Python's `Scene.load(path).to_dict()` would give for the
/// parsed file `d` (see the module docs), with the version it was read as.
pub(crate) fn normalize(d: &Json) -> Result<(Json, i64), SceneError> {
    let root = Path::root();
    if !matches!(d, Json::Object(_)) {
        return Err(SceneError::value(&root, d, "an object (a scene)"));
    }
    let read_as = version(d.get("involve_scene")).ok_or_else(|| {
        let p = root.key("involve_scene");
        match d.get("involve_scene") {
            None => SceneError::missing(&p, "the scene format's version, 1, 2 or 3"),
            Some(v) => SceneError::value(
                &p,
                v,
                "the scene format's version, 1, 2 or 3 (this reader's)",
            ),
        }
    })?;
    let tendons = d.get("tendons").filter(|t| !matches!(t, Json::Null));
    let version = if tendons.is_some() {
        TENDON_SCENE_VERSION
    } else {
        SCENE_VERSION
    };
    let section = |key: &str, fields: &[Field], what: &str| match d.get(key) {
        None => dataclass(&Json::Object(Vec::new()), &root.key(key), fields, what),
        Some(v) => dataclass(v, &root.key(key), fields, what),
    };
    let mut out = vec![
        ("involve_scene".to_string(), Json::Int(version)),
        (
            "friction".to_string(),
            d.get("friction").cloned().unwrap_or_else(empty),
        ),
        (
            "bodies".to_string(),
            dataclasses(d, "bodies", BODY, "body")?,
        ),
        (
            "cables".to_string(),
            dataclasses(d, "cables", CABLE, "cable")?,
        ),
        (
            "drives".to_string(),
            dataclasses(d, "drives", DRIVE, "drive")?,
        ),
        (
            "scenario".to_string(),
            section("scenario", SCENARIO, "scenario")?,
        ),
        (
            "solver".to_string(),
            section("solver", SOLVER, "solver settings")?,
        ),
        (
            "mesh_deflection".to_string(),
            d.get("mesh_deflection").cloned().unwrap_or(Json::Null),
        ),
        (
            "min_wall".to_string(),
            d.get("min_wall").cloned().unwrap_or(Json::Null),
        ),
        (
            "design_check".to_string(),
            Json::Bool(d.get("design_check").is_some_and(Json::truthy)),
        ),
        (
            "acknowledged".to_string(),
            as_list(d.get("acknowledged"), &root.key("acknowledged"))?,
        ),
    ];
    if let Some(t) = tendons {
        out.push(("tendons".to_string(), t.clone()));
    }
    Ok((Json::Object(out), read_as))
}

/// Python's `list(x)` of a JSON value (`acknowledged`): a list stays
/// itself, an object gives its keys, a string its characters; anything
/// else is not iterable and refused.
fn as_list(v: Option<&Json>, path: &Path) -> Result<Json, SceneError> {
    match v {
        None => Ok(empty()),
        Some(Json::Array(a)) => Ok(Json::Array(a.clone())),
        Some(Json::Object(o)) => Ok(Json::Array(
            o.iter().map(|(k, _)| Json::Str(k.clone())).collect(),
        )),
        Some(Json::Str(t)) => Ok(Json::Array(
            t.chars().map(|c| Json::Str(c.to_string())).collect(),
        )),
        Some(v) => Err(SceneError::value(path, v, "a list of {region, reason}")),
    }
}
