//! A scene read from inside a one-file container (`.iscene` / `.isim`,
//! rung V.1): where its meshes come from when they are not files.
//!
//! A loose scene's `mesh` fields are paths relative to the scene file
//! ([`Scene::mesh_path`](crate::Scene::mesh_path)).  A container's
//! `scene.json` names members of the container instead (`meshes/A.stl`),
//! and those are read through the container's zip reader into memory,
//! never extracted to disk.  This crate has no zip reader (it reads JSON
//! and STL only); the container crate implements [`Members`] and hands the
//! scene an [`MemberSource`].  The scene's methods
//! ([`Scene::mesh_exists`](crate::Scene::mesh_exists),
//! [`Scene::load_mesh`](crate::Scene::load_mesh), ...) answer for either
//! kind, so a check or a monitor never asks which.

use std::sync::Arc;

/// The members of a container a scene was read from.
pub trait Members: Send + Sync {
    /// The container, as a message names it (its path as given).
    fn label(&self) -> String;
    /// Whether the container holds the member `name`.
    fn has(&self, name: &str) -> bool;
    /// The bytes of the member `name`, or why they could not be read
    /// (the message names the container and the member).
    ///
    /// # Errors
    ///
    /// The member is missing or cannot be read; the message names the container and the member.
    fn read(&self, name: &str) -> Result<Vec<u8>, String>;

    /// The member's size in bytes as its source declares it, before it is
    /// read (rung V.5: a reader that holds a member in memory bounds it
    /// first); `None` when the source cannot say.
    fn size(&self, name: &str) -> Option<u64> {
        let _ = name;
        None
    }
}

/// A shared handle on a scene's container.  Two handles are equal when
/// they are the same container object (a scene is compared field by
/// field, and a container is not a value).
#[derive(Clone)]
pub struct MemberSource(pub Arc<dyn Members>);

impl MemberSource {
    /// A member as a message names it: `container[member]`.
    #[must_use]
    pub fn label(&self, name: &str) -> String {
        format!("{}[{name}]", self.0.label())
    }
}

impl std::fmt::Debug for MemberSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "MemberSource({})", self.0.label())
    }
}

impl PartialEq for MemberSource {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}
