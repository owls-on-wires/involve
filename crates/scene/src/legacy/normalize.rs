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
//! scene has a `tendons` section (not null), else 2, whatever was read;
//! 4 when it has a spring (rung E.3), and 5 when it gives a spring's size
//! or a colour (rung F.3); each later rung's version is its constant below
//! (the settings' `strict`, rung AI.3, the last).

use crate::error::{Path, SceneError};
use crate::json::Json;
use crate::read::{label, unlisted};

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
    // rung X.2 (1.14.0): a screw's thread, written only when set (WRITTEN_WHEN_SET)
    ("pitch", Some(null)),
    ("hand", Some(null)),
    // rung AC.2 (1.19.0): a ball's or a universal's point and a universal's axes, written only
    // when set (WRITTEN_WHEN_SET)
    ("point", Some(null)),
    ("axis_a", Some(null)),
    ("axis_b", Some(null)),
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
    // rung F.3 (1.7.0): written only when set (WRITTEN_WHEN_SET)
    ("color", Some(null)),
    // rung AH.8 (1.23.0): the solid drawn without a mesh, written only when set (WRITTEN_WHEN_SET)
    ("shape", Some(null)),
];

/// Fields written only when the scene sets them (not null): absent, they
/// mean what every scene before them meant, and a scene without them
/// writes the bytes it always did (rung M.4b: a body's `parent`, absent
/// for the world).  The Python dataclasses have no such field; Involve's
/// format grows by them alone (1.2.0's ground rule 1, its named exception: M.4's serial joints).
/// A body's `color` (rung F.3, 1.7.0) is the second: every scene without
/// one writes the bytes it did.  A screw's `pitch` and `hand` (rung X.2,
/// 1.14.0) are the third and fourth: no body before them has either, so
/// none writes them.  The scenario's `contacts` (rung Y.2, 1.15.0) is the
/// fifth: no scenario before it has one, so none writes it.  A body's
/// `point`, `axis_a` and `axis_b` and a drive's `on` (rung AC.2, 1.19.0)
/// are the sixth to ninth: no body or drive before them has one, so none
/// writes them.  A body's `shape` (rung AH.8, 1.23.0) is the tenth: no
/// body before it has one, so none writes it.  The names are looked up in
/// every dataclass section, none of whose others has a field of these
/// names.
pub(crate) const WRITTEN_WHEN_SET: &[&str] = &[
    "parent", "color", "pitch", "hand", "contacts", "point", "axis_a", "axis_b", "on", "shape",
];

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
    // rung AC.2 (1.19.0): the coordinate it drives on a body of two, written only when set
    // (WRITTEN_WHEN_SET)
    ("on", Some(null)),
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
    // rung Y.2 (1.15.0): contacts between patches, written only when set (WRITTEN_WHEN_SET)
    ("contacts", Some(empty)),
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
/// What a scene whose `tendons` section has a spring is written as (rung
/// E.3, 1.6.0): the version is raised with the field, so a reader of 1.5.0
/// or before refuses such a scene by its version (a newer one) rather than
/// by an unknown field, and every scene without a spring is written as it
/// always was ([`SCENE_VERSION`] or [`TENDON_SCENE_VERSION`]), byte for
/// byte.  A file that states an earlier version and holds springs (the
/// spring's ladder scenes of rung E.2 say 3) is read all the same: every
/// version reads the same way, and is written as this one.
pub const SPRING_SCENE_VERSION: i64 = 4;
/// What a scene that gives a spring's size or a colour is written as (rung
/// F.3, 1.7.0), raised as [`SPRING_SCENE_VERSION`] was for a spring: a
/// reader of 1.6.0 or before refuses such a scene by its version rather
/// than by an unknown field, and every scene without one is written as it
/// was (2, 3 or 4), byte for byte.  The fields are [`APPEARANCE_FIELDS`];
/// none of them is read by a solver, a check other than the design check's
/// spring class, or an output.
pub const APPEARANCE_SCENE_VERSION: i64 = 5;
/// What a scene with a twisted segment is written as (rung J.1, 1.9.0: a
/// node's `twist`), the version after [`APPEARANCE_SCENE_VERSION`], raised
/// as that one and [`SPRING_SCENE_VERSION`] were: a reader of 1.8.0 or
/// before refuses such a scene by its version rather than by an unknown
/// field, and every scene without a twist is written as it was (2 to 5),
/// byte for byte.
pub const TWIST_SCENE_VERSION: i64 = APPEARANCE_SCENE_VERSION + 1;
/// What a scene with a runner or a `bears_on` is written as (rung K.2,
/// 1.10.0: a node of type `runner`, a node's or a twist's `bears_on`), the
/// version after [`TWIST_SCENE_VERSION`], raised as that one was: a reader
/// of 1.9.0 or before refuses such a scene by its version rather than by a
/// node type or a field it does not have, and every scene without one is
/// written as it was (2 to 6), byte for byte.  A file that states an
/// earlier version and holds one (rung K.1's ladder cases state 6) is read
/// all the same, and written as this one.
pub const RUNNER_SCENE_VERSION: i64 = TWIST_SCENE_VERSION + 1;
/// What a scene with a coupling is written as (rung U.2, 1.12.0:
/// `tendons.couplings[]`), the version after [`RUNNER_SCENE_VERSION`],
/// raised as that one was: a reader of 1.11.0 or before refuses such a
/// scene by its version rather than by a field its tendons section does not
/// have, and every scene without one is written as it was (2 to 7), byte
/// for byte.  A `couplings` key given and not null raises it, an empty list
/// included (1.11.0's reader refuses the key itself, as rung K.2 held for an
/// empty `bears_on`).  A file that states an earlier version and holds one
/// (rung U.1's ladder cases state 3) is read all the same, and written as
/// this one.
pub const COUPLING_SCENE_VERSION: i64 = RUNNER_SCENE_VERSION + 1;
/// What a scene with a pin or a slot is written as (rung W.2, 1.13.0:
/// `tendons.pins[]` and `tendons.slots[]`, the closed loop), the version
/// after [`COUPLING_SCENE_VERSION`], raised as that one was: a reader of
/// 1.12.0 or before refuses such a scene by its version rather than by a
/// field its tendons section does not have, and every scene without one is
/// written as it was (2 to 8), byte for byte.  A `pins` or `slots` key
/// given and not null raises it, an empty list included (1.12.0's reader
/// refuses the key itself).  A file that states an earlier version and
/// holds one (rung Q.3's ladder cases state 3) is read all the same, and
/// written as this one.
pub const LOOP_SCENE_VERSION: i64 = COUPLING_SCENE_VERSION + 1;
/// What a scene with a screw or a joint spring is written as (rung X.2,
/// 1.14.0: a body of kind `screw`, or one giving a screw's `pitch` or
/// `hand`; a `tendons.springs[]` entry giving `joint`), the version after
/// [`LOOP_SCENE_VERSION`], raised as that one was: a reader of 1.13.0 or
/// before refuses such a scene by its version rather than by a kind or a
/// field it does not have, and every scene without one is written as it was
/// (2 to 9), byte for byte.  A file that states an earlier version and holds
/// one (rung X.1's ladder cases state 3) is read all the same, and written
/// as this one.
pub const SCREW_SCENE_VERSION: i64 = LOOP_SCENE_VERSION + 1;
/// What a scene with a contact is written as (rung Y.2, 1.15.0:
/// `scenario.contacts[]`, a named pair of guides on two bodies), the version
/// after [`SCREW_SCENE_VERSION`], raised as that one was: a reader of 1.14.0
/// or before refuses such a scene by its version rather than by a field its
/// scenario does not have, and every scene without one is written as it was
/// (2 to 10), byte for byte.  A `contacts` key given and not null raises it,
/// an empty list included (1.14.0's reader refuses the key itself, as rung
/// U.2 held for an empty `couplings`).  A file that states an earlier version
/// and holds one (rung Y.1's ladder cases state 3) is read all the same, and
/// written as this one.
pub const CONTACT_SCENE_VERSION: i64 = SCREW_SCENE_VERSION + 1;
/// What a scene with a law is written as (rung Z.2, 1.16.0:
/// `tendons.laws[]`, a one-sided table between two joint coordinates), the
/// version after [`CONTACT_SCENE_VERSION`], raised as that one was: a reader
/// of 1.15.0 or before refuses such a scene by its version rather than by a
/// field its tendons section does not have, and every scene without one is
/// written as it was (2 to 11), byte for byte.  A `laws` key given and not
/// null raises it, an empty list included (1.15.0's reader refuses the key
/// itself).  A file that states an earlier version and holds one (rung
/// Z.1's ladder cases state 3) is read all the same, and written as this
/// one.
pub const LAW_SCENE_VERSION: i64 = CONTACT_SCENE_VERSION + 1;
/// What a scene with a joint's pin is written as (rung AA.2, 1.17.0: a
/// `tendons.joints[]` entry giving `pin_radius` or `pin`), the version after
/// [`LAW_SCENE_VERSION`], raised as that one was: a reader of 1.16.0 or
/// before refuses such a scene by its version rather than by a field its
/// joints do not have, and every scene without one is written as it was (2
/// to 12), byte for byte.  Either key given and not null raises it.  A file
/// that states an earlier version and holds one (rung AA.1's
/// `chain_pendulum` states 3) is read all the same, and written as this one.
pub const PIN_SCENE_VERSION: i64 = LAW_SCENE_VERSION + 1;
/// What a scene with a belt is written as (rung AB.2, 1.18.0: a
/// `tendons.cables[]` entry giving `closed`, or a node of one giving
/// `teeth`), the version after [`PIN_SCENE_VERSION`], raised as that one
/// was: a reader of 1.17.0 or before refuses such a scene by its version
/// rather than by a field its cords or nodes do not have, and every scene
/// without one is written as it was (2 to 13), byte for byte.  Either key
/// given raises it, `false` included (1.17.0's reader refuses the key
/// itself; the reader refuses null).  A file that states an earlier version
/// and holds one (rung AB.1's belt cases state 3) is read all the same, and
/// written as this one.
pub const BELT_SCENE_VERSION: i64 = PIN_SCENE_VERSION + 1;
/// What a scene with a joint of more than one coordinate is written as
/// (rung AC.2, 1.19.0: a body of kind `ball`, `cylindrical` or `universal`,
/// or giving a `point`, an `axis_a` or an `axis_b`; a drive giving `on`;
/// a `free` body in a scene with a `tendons` section), the version after
/// [`BELT_SCENE_VERSION`], raised as that one was: a reader of 1.18.0 or
/// before refuses such a scene by its version rather than by a kind or a
/// field it does not have (or, a free body in the tendon mode, by its
/// kind), and every scene without one is written as it was (2 to 14), byte
/// for byte.  A file that states an earlier version and holds one (rung
/// AC.1's ladder cases state 3) is read all the same, and written as this
/// one.
pub const BALL_SCENE_VERSION: i64 = BELT_SCENE_VERSION + 1;
/// What a scene with a force law is written as (rung AD.2, 1.20.0:
/// `tendons.forces[]`, a magnet, a damper or a bumper between two points),
/// the version after [`BALL_SCENE_VERSION`], raised as that one was: a
/// reader of 1.19.0 or before refuses such a scene by its version rather
/// than by a field its tendons section does not have, and every scene
/// without one is written as it was (2 to 15), byte for byte.  A `forces`
/// key given and not null raises it, an empty list included (1.19.0's
/// reader refuses the key itself, as rung Z.2 held for an empty `laws`).  A
/// file that states an earlier version and holds one (rung AD.1's ladder
/// cases state 3) is read all the same, and written as this one.
pub const FORCE_SCENE_VERSION: i64 = BALL_SCENE_VERSION + 1;
/// What a scene that gives a display field is written as (rung AH.3,
/// 1.23.0, goal-v1.23.0's item 2: one of [`DISPLAY_FIELDS`], or a coupling's
/// pitch radius beside its `ratio`, the owner's ruling Q2 (a)), the version
/// after [`FORCE_SCENE_VERSION`], goal-v1.22.0's newest, raised as
/// [`APPEARANCE_SCENE_VERSION`] was for a colour: a reader of 1.22.0 or
/// before refuses such a scene by its version rather than by a field it
/// does not have (or, a stop's, reads it and draws nothing), and every
/// scene without one is written as it was (2 to 16), byte for byte.  A
/// field given and not null raises it (null is refused by the reader).
/// No solver or output reads one, and the design check only to WARN
/// ([`crate::tendons::Looks`]).  A body's `shape` (rung AH.8,
/// [`DISPLAY_BODY_FIELDS`]) raises it too.
pub const DISPLAY_SCENE_VERSION: i64 = FORCE_SCENE_VERSION + 1;
/// What a scene that gives the tendon settings' `strict` is written as (rung
/// AI.3, 1.24.0's item 4: the rigid verdict, the regularized fallback not
/// tried), the version after [`DISPLAY_SCENE_VERSION`], goal-v1.23.0's
/// newest, raised as each before it was: a reader of 1.23.0 or before
/// refuses such a scene by its version rather than by a field its settings
/// do not list, and every scene without one is written as it was (2 to
/// 17), byte for byte.  The key given raises it, `false` included (1.23.0's
/// reader refuses the key itself; the reader refuses null).
pub const STRICT_SCENE_VERSION: i64 = DISPLAY_SCENE_VERSION + 1;
/// The fields that raise the version written to [`DISPLAY_SCENE_VERSION`]
/// (rung AH.3), as [`APPEARANCE_FIELDS`] lists its own: (the list, its
/// items' fields).  A node's are looked for in every tendon cable's route
/// ([`DISPLAY_NODE_FIELDS`]), and a coupling's pitch radii beside a `ratio`
/// apart (they are 1.12.0's fields, displayed only there).
pub const DISPLAY_FIELDS: &[(&str, &[&str])] = &[
    (
        "tendons.couplings",
        &["face_width", "teeth_a", "teeth_b", "color"],
    ),
    ("tendons.cables", &["width"]),
    ("tendons.pins", &["diameter"]),
    ("tendons.slots", &["diameter"]),
    ("tendons.joints", &["diameter"]),
    ("tendons.forces", &["size", "color"]),
    ("scenario.stops", &["depth", "color"]),
    ("scenario.contacts", &["color"]),
];
/// A body's fields that raise the version written to
/// [`DISPLAY_SCENE_VERSION`] (rung AH.8, 1.23.0, goal-v1.23.0's item 5):
/// its `shape`, the solid drawn where it has no mesh.  The same version as
/// the other display fields: 1.23.0 is the release that writes it, and a
/// reader of 1.22.0 or before refuses the version already.  Apart from
/// [`DISPLAY_FIELDS`], whose every field is a [`crate::tendons::Looks`]'s.
pub const DISPLAY_BODY_FIELDS: [&str; 1] = ["shape"];
/// A tendon node's fields that raise the version to
/// [`DISPLAY_SCENE_VERSION`] (rung AH.3): a `wrap`'s `width`, a `drum`'s
/// `length`, and either's `color`.
pub const DISPLAY_NODE_FIELDS: [&str; 3] = ["width", "length", "color"];
/// The fields that raise the version written to
/// [`APPEARANCE_SCENE_VERSION`] (rung F.3), as (the list, its items'
/// fields): a body's colour, a tendon cable's, and a spring's sizes and
/// colour.  A body's `color` given as null is "not given" (it is written
/// only when set); elsewhere null is refused by the reader.
pub const APPEARANCE_FIELDS: &[(&str, &[&str])] = &[
    ("bodies", &["color"]),
    ("tendons.cables", &["color"]),
    (
        "tendons.springs",
        &["diameter", "wire_diameter", "turns", "color"],
    ),
];
/// The versions this reader takes (`scene.READ_VERSIONS`: version 1 files
/// load unchanged, every later addition being optional).
pub const READ_VERSIONS: [i64; 18] = [
    1,
    2,
    3,
    SPRING_SCENE_VERSION,
    APPEARANCE_SCENE_VERSION,
    TWIST_SCENE_VERSION,
    RUNNER_SCENE_VERSION,
    COUPLING_SCENE_VERSION,
    LOOP_SCENE_VERSION,
    SCREW_SCENE_VERSION,
    CONTACT_SCENE_VERSION,
    LAW_SCENE_VERSION,
    PIN_SCENE_VERSION,
    BELT_SCENE_VERSION,
    BALL_SCENE_VERSION,
    FORCE_SCENE_VERSION,
    DISPLAY_SCENE_VERSION,
    STRICT_SCENE_VERSION,
];

/// Whether a node of the document `d` holds what `has` looks for.
fn any_node(d: &Json, has: impl Fn(&Json) -> bool) -> bool {
    let cables = d
        .get("tendons")
        .and_then(|t| t.get("cables"))
        .filter(|x| !matches!(x, Json::Null));
    let Some(Json::Array(cables)) = cables else {
        return false;
    };
    cables.iter().any(|c| match c.get("nodes") {
        Some(Json::Array(nodes)) => nodes.iter().any(&has),
        _ => false,
    })
}

/// `v`'s `key`, given and not null (null is refused by the reader, after
/// the version is chosen).
fn given(v: &Json, key: &str) -> bool {
    v.get(key).is_some_and(|x| !matches!(x, Json::Null))
}

/// Whether the document `d` gives a node a `twist` (rung J.1), not null.
fn twisted(d: &Json) -> bool {
    any_node(d, |n| given(n, "twist"))
}

/// Whether the document `d` has a runner or a `bears_on` (rung K.2): a node
/// of type `runner`, or a `bears_on` on a node or in its twist, not null
/// (an empty list included: 1.9.0's reader would refuse the field).
fn runners(d: &Json) -> bool {
    any_node(d, |n| {
        matches!(n.get("type"), Some(Json::Str(t)) if t == "runner")
            || given(n, "bears_on")
            || n.get("twist").is_some_and(|w| given(w, "bears_on"))
    })
}

/// Whether the document `d` gives one of [`APPEARANCE_FIELDS`], not null.
fn appearance(d: &Json) -> bool {
    gives(d, APPEARANCE_FIELDS)
}

/// Whether the document `d` gives a display field (rung AH.3): one of
/// [`DISPLAY_FIELDS`], [`DISPLAY_BODY_FIELDS`] (rung AH.8) or
/// [`DISPLAY_NODE_FIELDS`], or a coupling's pitch
/// radius beside its `ratio`, each not null.
fn displayed(d: &Json) -> bool {
    let radii_beside_ratio = d
        .get("tendons")
        .and_then(|t| t.get("couplings"))
        .is_some_and(|c| {
            matches!(c, Json::Array(a) if a.iter().any(|x| {
                given(x, "ratio") && (given(x, "pitch_radius_a") || given(x, "pitch_radius_b"))
            }))
        });
    gives(d, DISPLAY_FIELDS)
        || gives(d, &[("bodies", &DISPLAY_BODY_FIELDS)])
        || any_node(d, |n| DISPLAY_NODE_FIELDS.iter().any(|k| given(n, k)))
        || radii_beside_ratio
}

/// Whether the document `d` gives one of `fields` (a list's path, its items'
/// fields), not null.
fn gives(d: &Json, fields: &[(&str, &[&str])]) -> bool {
    fields.iter().any(|(list, keys)| {
        let items = list
            .split('.')
            .try_fold(d, |v, k| v.get(k).filter(|x| !matches!(x, Json::Null)));
        matches!(items, Some(Json::Array(a)) if a.iter().any(|x| {
            keys.iter()
                .any(|k| x.get(k).is_some_and(|v| !matches!(v, Json::Null)))
        }))
    })
}

/// Whether the document `d` has a screw or a joint spring (rung X.2): a
/// body of kind `screw` or giving `pitch` or `hand` (not null; refused on
/// any other kind, after the version is chosen), or a spring giving `joint`
/// (not null).
fn screws(d: &Json) -> bool {
    fn items(v: Option<&Json>) -> &[Json] {
        match v {
            Some(Json::Array(a)) => a,
            _ => &[],
        }
    }
    let bodies = items(d.get("bodies")).iter().any(|b| {
        matches!(b.get("kind"), Some(Json::Str(k)) if k == "screw")
            || given(b, "pitch")
            || given(b, "hand")
    });
    let springs = d
        .get("tendons")
        .is_some_and(|t| items(t.get("springs")).iter().any(|x| given(x, "joint")));
    bodies || springs
}

/// The versions read, in words: "1, 2, ..., 15 or 16" (from [`READ_VERSIONS`],
/// so a refusal's text follows the list).
#[must_use]
pub fn read_versions_words() -> String {
    let all: Vec<String> = READ_VERSIONS.iter().map(ToString::to_string).collect();
    match all.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} or {last}", rest.join(", ")),
        _ => all.join(""),
    }
}

/// One dataclass from the object `v` (`Cls(**v)`): every field in order,
/// the value read or the default.
fn dataclass(v: &Json, path: &Path, fields: &[Field], what: &str) -> Result<Json, SceneError> {
    let Json::Object(kv) = v else {
        return Err(SceneError::value(path, v, format!("an object ({what})")));
    };
    let names: Vec<&str> = fields.iter().map(|(n, _)| *n).collect();
    unlisted(kv, path, &names, what)?;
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
pub(crate) fn version(v: Option<&Json>) -> Option<i64> {
    match v? {
        Json::Int(i) if READ_VERSIONS.contains(i) => Some(*i),
        Json::Float(x) if READ_VERSIONS.iter().any(|r| *r as f64 == *x) => Some(*x as i64),
        Json::Bool(true) => Some(1),
        _ => None,
    }
}

/// Whether the tendons section `t` gives a joint a pin (rung AA.2): a
/// `tendons.joints[]` entry with `pin_radius` or `pin`, not null.
fn pinned(t: &Json) -> bool {
    matches!(t.get("joints"), Some(Json::Array(a))
        if a.iter().any(|j| given(j, "pin_radius") || given(j, "pin")))
}

/// Whether the document `d` gives a belt (rung AB.2): a cord's `closed` or a
/// node's `teeth`, not null.
fn belted(d: &Json) -> bool {
    let cords = d
        .get("tendons")
        .and_then(|t| t.get("cables"))
        .is_some_and(|c| matches!(c, Json::Array(a) if a.iter().any(|x| given(x, "closed"))));
    cords || any_node(d, |n| given(n, "teeth"))
}

/// Whether the document `d` has a joint of more than one coordinate (rung
/// AC.2): a body of kind `ball`, `cylindrical` or `universal`, or giving
/// `point`, `axis_a` or `axis_b` (not null; refused on any other kind,
/// after the version is chosen); a drive giving `on` (not null); or, with
/// `tendons` given, a body of kind `free` (the particle solver's free body,
/// in a scene without the section, is written as it was).
fn jointed(d: &Json, tendons: Option<&Json>) -> bool {
    fn items(v: Option<&Json>) -> &[Json] {
        match v {
            Some(Json::Array(a)) => a,
            _ => &[],
        }
    }
    let kind = |b: &Json, ks: &[&str]| matches!(b.get("kind"), Some(Json::Str(k)) if ks.contains(&k.as_str()));
    let bodies = items(d.get("bodies")).iter().any(|b| {
        kind(b, &["ball", "cylindrical", "universal"])
            || ["point", "axis_a", "axis_b"].iter().any(|k| given(b, k))
            || (tendons.is_some() && kind(b, &["free"]))
    });
    bodies || items(d.get("drives")).iter().any(|x| given(x, "on"))
}

/// The version a document is written as (rungs E.3 to AI.3): the newest
/// whose field the document gives, `tendons` its tendons section when given
/// and not null.
fn written_version(d: &Json, tendons: Option<&Json>) -> i64 {
    // a spring raises the version written (rung E.3): an empty list is no spring
    let springs = tendons
        .and_then(|t| t.get("springs"))
        .is_some_and(|x| matches!(x, Json::Array(a) if !a.is_empty()));
    // a spring's size or a colour raises it again (rung F.3), a twist once more (rung J.1), a
    // runner or a bears_on once more (rung K.2), a coupling once more (rung U.2), a pin or a slot
    // once more (rung W.2), a screw or a joint spring once more (rung X.2), a contact once more
    // (rung Y.2: the scenario's `contacts`, given and not null), a law once more (rung Z.2: the
    // tendons section's `laws`, given and not null), a joint's pin once more (rung AA.2: a joint's
    // `pin_radius` or `pin`, given and not null), a belt once more (rung AB.2: a cord's `closed`
    // or a node's `teeth`, given and not null), a joint of more than one coordinate once more
    // (rung AC.2: `jointed`), a force law once more (rung AD.2: the tendons section's `forces`,
    // given and not null), a display field once more (rung AH.3: `displayed`), the settings'
    // `strict` once more (rung AI.3: given and not null)
    let strict = tendons
        .and_then(|t| t.get("settings"))
        .is_some_and(|s| given(s, "strict"));
    let forced = tendons.is_some_and(|t| given(t, "forces"));
    let pin = tendons.is_some_and(pinned);
    let lawed = tendons.is_some_and(|t| given(t, "laws"));
    let contacted = d.get("scenario").is_some_and(|x| given(x, "contacts"));
    let coupled = tendons.is_some_and(|t| given(t, "couplings"));
    let looped = tendons.is_some_and(|t| given(t, "pins") || given(t, "slots"));
    if strict {
        STRICT_SCENE_VERSION
    } else if displayed(d) {
        DISPLAY_SCENE_VERSION
    } else if forced {
        FORCE_SCENE_VERSION
    } else if jointed(d, tendons) {
        BALL_SCENE_VERSION
    } else if belted(d) {
        BELT_SCENE_VERSION
    } else if pin {
        PIN_SCENE_VERSION
    } else if lawed {
        LAW_SCENE_VERSION
    } else if contacted {
        CONTACT_SCENE_VERSION
    } else if screws(d) {
        SCREW_SCENE_VERSION
    } else if looped {
        LOOP_SCENE_VERSION
    } else if coupled {
        COUPLING_SCENE_VERSION
    } else if runners(d) {
        RUNNER_SCENE_VERSION
    } else if twisted(d) {
        TWIST_SCENE_VERSION
    } else if appearance(d) {
        APPEARANCE_SCENE_VERSION
    } else if springs {
        SPRING_SCENE_VERSION
    } else if tendons.is_some() {
        TENDON_SCENE_VERSION
    } else {
        SCENE_VERSION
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
            None => SceneError::missing(
                &p,
                format!("the scene format's version, {}", read_versions_words()),
            ),
            Some(v) => SceneError::value(
                &p,
                v,
                format!(
                    "the scene format's version, {} (this reader's)",
                    read_versions_words()
                ),
            )
            .adjusted(format!(
                "set `involve_scene` to {}, or read the scene with the involve that wrote it",
                read_versions_words()
            )),
        }
    })?;
    let tendons = d.get("tendons").filter(|t| !matches!(t, Json::Null));
    let version = written_version(d, tendons);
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
