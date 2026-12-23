//! The reader of the scene format's versions 1 to 18 (2.0.0): the reader
//! every release through 1.27.0 had, moved here whole and unchanged, so
//! that a scene that cannot be rewritten is still read.  It reads a file
//! of any of [`READ_VERSIONS`] into the model ([`crate::Scene`]) as it
//! always did; `involve migrate` reads an old scene through it and writes
//! the version-19 form, and the readers of a run's scene read through it
//! until every scene is rewritten.
//!
//! - `normalize`: a file's document as the old reader filled it in and the
//!   old writer wrote it back (the written form of versions 1 to 18).
//! - `read`: that document read into the model and checked.

pub(crate) mod normalize;
mod read;

use std::path::PathBuf;

use crate::error::SceneError;
use crate::json::Json;
use crate::model::Scene;

pub use normalize::{
    APPEARANCE_FIELDS, APPEARANCE_SCENE_VERSION, BALL_SCENE_VERSION, BELT_SCENE_VERSION,
    CONTACT_SCENE_VERSION, COUPLING_SCENE_VERSION, DISPLAY_BODY_FIELDS, DISPLAY_FIELDS,
    DISPLAY_NODE_FIELDS, DISPLAY_SCENE_VERSION, FORCE_SCENE_VERSION, LAW_SCENE_VERSION,
    LOOP_SCENE_VERSION, PIN_SCENE_VERSION, READ_VERSIONS, RUNNER_SCENE_VERSION, SCENE_VERSION,
    SCREW_SCENE_VERSION, SPRING_SCENE_VERSION, STRICT_SCENE_VERSION, TENDON_SCENE_VERSION,
    TWIST_SCENE_VERSION, read_versions_words,
};
pub use read::NOTHING_TO_RUN;
pub(crate) use read::has_something;

/// Reads a scene of one of [`READ_VERSIONS`] from its parsed document
/// (what `Scene::from_json` did through 1.27.0): the written form
/// `normalize` makes of it, read into the model and checked, with the
/// version the file said.
///
/// # Errors
///
/// A version this reader does not take, or a field that is missing, of
/// the wrong type or out of range; the error names its path.
pub fn read(d: &Json, path: Option<PathBuf>) -> Result<Scene, SceneError> {
    let (doc, read_version) = normalize::normalize(d)?;
    let mut s = Scene::from_legacy_doc(doc, path)?;
    s.read_version = read_version;
    Ok(s)
}

/// [`read`] of the old form a version-19 document means
/// (`migrate::read_current`): a scene of bodies alone is taken (2.0.0,
/// the input commands refuse it, [`Scene::runnable`]).
pub(crate) fn read_old_form(d: &Json, path: Option<PathBuf>) -> Result<Scene, SceneError> {
    let (doc, read_version) = normalize::normalize(d)?;
    let mut s = Scene::from_legacy_doc_as(doc, path, false)?;
    s.read_version = read_version;
    Ok(s)
}

/// Whether `d` says a version this reader takes (one of [`READ_VERSIONS`],
/// as it reads a version: `1.0` and `true` are 1).
#[must_use]
pub fn reads_version(d: &Json) -> bool {
    normalize::version(d.get("involve_scene")).is_some()
}

/// The version the old writer wrote `s` as (the least that held its
/// fields, of the versions 1.6.0 to 1.24.0 added), for a scene this reader
/// read; `None` for one read as version 19.
#[must_use]
pub fn version(s: &Scene) -> Option<i64> {
    if s.read_version == crate::migrate::FORMAT_VERSION {
        return None;
    }
    s.doc().get("involve_scene").and_then(|v| match v {
        Json::Int(i) => Some(*i),
        _ => None,
    })
}

/// The old writer's text of `s` (the written form `normalize` made, one
/// space an indent level, non-ASCII escaped), for a scene this reader
/// read; `None` for one read as version 19.  The scene oracle's tests
/// compare it with what the first engine wrote; nothing else writes it.
#[must_use]
pub fn written(s: &Scene) -> Option<String> {
    if s.read_version == crate::migrate::FORMAT_VERSION {
        return None;
    }
    Some(crate::json::dumps(
        s.doc(),
        &crate::json::DumpOptions::scene(),
    ))
}
