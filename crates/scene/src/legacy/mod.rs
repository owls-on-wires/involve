//! The reader of the scene format's versions 1 to 18 (rung AN.5, 2.0.0's
//! item 2, decision 9): the reader every release through 1.27.0 had,
//! moved here whole.  It reads a file of any of [`READ_VERSIONS`] into the
//! model ([`crate::Scene`]) as it always did; `involve migrate` reads an
//! old scene through it and writes the version-19 form, and the readers of
//! a run's scene read through it until every scene is rewritten.
//!
//! - `normalize`: the document Python's `Scene.load` then `to_dict` made
//!   of a file (the written form of versions 1 to 18).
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
