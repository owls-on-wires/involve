//! Involve's scene format: reading the versions [`READ_VERSIONS`] lists and
//! writing version 3 (a scene with tendons) or version 2 (one without), 4
//! for a scene with a spring, 5 for one that gives a spring's size or a
//! colour ([`APPEARANCE_SCENE_VERSION`]), 6 for one with a twisted
//! segment ([`TWIST_SCENE_VERSION`], 1.9.0), 7 for one with a runner
//! or a `bears_on` ([`RUNNER_SCENE_VERSION`], 1.10.0), 8 for one with a
//! coupling ([`COUPLING_SCENE_VERSION`], 1.12.0), 9 for one with a pin
//! or a slot ([`LOOP_SCENE_VERSION`], 1.13.0), 10 for one with a screw
//! or a joint spring ([`SCREW_SCENE_VERSION`], 1.14.0), 11 for one with
//! a contact ([`CONTACT_SCENE_VERSION`], 1.15.0), 12 for one with a
//! law ([`LAW_SCENE_VERSION`], 1.16.0), 13 for one with a joint's pin
//! ([`PIN_SCENE_VERSION`], 1.17.0), 14 for one with a belt, a cord's
//! `closed` or a wrap's `teeth` ([`BELT_SCENE_VERSION`], 1.18.0), 15
//! for one with a joint of more than one coordinate, a ball, a cylindrical
//! joint, a universal or the tendon mode's free body
//! ([`BALL_SCENE_VERSION`], 1.19.0), 16 for one with a force law, a
//! magnet, a damper or a bumper ([`FORCE_SCENE_VERSION`], 1.20.0), 17
//! for one that gives a display field ([`DISPLAY_SCENE_VERSION`],
//! 1.23.0: how an element is drawn, [`tendons::Looks`], and a body's
//! `shape`) and 18 for one that gives the tendon settings' `strict`
//! ([`STRICT_SCENE_VERSION`], 1.24.0), byte for byte as the format writes
//! them (scenes written before 1.0.0 write back unchanged); STL meshes
//! into indexed arrays; guides as data.  The reader and writer date from
//! 0.2.0.
//!
//! - [`json`]: JSON as the format reads and writes it (integers and
//!   floats apart, key order kept, the shortest round-trip float text, NaN
//!   and Infinity).
//! - [`Scene`]: the typed model of a scene, read from the document a file
//!   holds after its defaults are filled in, and written back as that
//!   document ([`Scene::to_json`]).  Refusals are [`SceneError`]s naming
//!   the field, its path, what was found and what is expected.
//! - [`tendons`]: the tendon mode's section (cables as routes of nodes,
//!   joints, settings).
//! - [`guides`]: a body's analytic patches as data (their geometry is the
//!   `geom` crate's, 0.2.0).
//! - [`members`]: a scene read from inside a container (`.iscene`,
//!   `.isim`): its meshes are the container's members, read from memory.
//! - [`validate`]: Involve's input rules (1.0.0): every number finite,
//!   the structure whole, every quantity within a documented bound
//!   ([`Scene::validate`], [`Scene::load_valid`]); the reader above reads
//!   every scene written before 1.0.0, these refuse what no mechanism is.
//! - [`format`](mod@format): the format's reference - every field, its type, its
//!   default, its bound and its meaning - from which `docs/scene-format.md`
//!   is written (1.0.0; its tests hold it to the reader and the rules).
//! - [`schema`]: the format as a JSON Schema 2020-12 document written from
//!   the same tables (1.25.0; `docs/scene.schema.json`, `involve
//!   schema`), and the validator for the subset of the vocabulary it uses.
//! - [`stl`]: binary and ASCII STL into an indexed mesh, equal vertices
//!   merged, the arrays the geometry crate's `MeshQuery` is built from.
//!
//! Units and frames, as the format defines them: SI throughout
//! (m, kg, s, N, rad); every body has a pose in the world frame, a
//! `position` (m) and a `quaternion` stored x, y, z, w; a mesh, a node's
//! `point`, a guide's geometry, a body's `com` and `inertia` are in its
//! body's own frame; a joint's `axis`, gravity (m/s^2, pointing where
//! things fall) and a load's force are world vectors, and a ball's or a
//! universal's `point` (1.19.0) a world point at the scene's pose.

pub mod error;
pub mod format;
pub mod guides;
pub mod json;
pub mod legacy;
pub mod members;
pub mod migrate;
mod model;
mod read;
pub mod schema;
pub mod stl;
pub mod tendons;
pub mod validate;

pub use error::SceneError;
pub use legacy::{
    APPEARANCE_FIELDS, APPEARANCE_SCENE_VERSION, BALL_SCENE_VERSION, BELT_SCENE_VERSION,
    CONTACT_SCENE_VERSION, COUPLING_SCENE_VERSION, DISPLAY_BODY_FIELDS, DISPLAY_FIELDS,
    DISPLAY_NODE_FIELDS, DISPLAY_SCENE_VERSION, FORCE_SCENE_VERSION, LAW_SCENE_VERSION,
    LOOP_SCENE_VERSION, NOTHING_TO_RUN, PIN_SCENE_VERSION, READ_VERSIONS, RUNNER_SCENE_VERSION,
    SCENE_VERSION, SCREW_SCENE_VERSION, SPRING_SCENE_VERSION, STRICT_SCENE_VERSION,
    TENDON_SCENE_VERSION, TWIST_SCENE_VERSION, read_versions_words,
};
pub use members::{MemberSource, Members};
pub use migrate::{FORMAT_VERSION, Migration, migrate};
pub use model::{
    Acknowledged, Body, BodyShape, CONTACT_PAIRS, Cable, CablePretension, Contact, ContactPair,
    Drive, DriveKind, Friction, Hand, KINDS, Kind, Load, MODES, MeshSize, Mode, MotorCurrent,
    SHAPE_TYPES, Scenario, Scene, Solid, SolverSettings, Stop, absolute,
};
pub use read::is_color;
pub use stl::{Mesh, StlError, load_stl, load_stl_valid, read_stl, read_stl_valid};
