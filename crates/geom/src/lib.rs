//! Geometry: vectors and poses, the via angle, the wrap's 2-D tangent
//! construction and helical walk, the drum's helix and take-off, segment
//! lengths and their Jacobians; the mesh hierarchy and the exact queries the
//! checks and monitors use (closest point, inside or outside, segment
//! against mesh).  A function-for-function port of the geometry of
//! the Python engine's `involve/tendon.py` and of `proximity.py`'s `MeshQuery`
//! (rung R.2 of phase R, CHANGELOG.md), tested against Python's own
//! answers on random inputs (the Python engine's `tools/geom_oracle.py`) at 1e-12
//! relative and its Jacobians against central differences.
//!
//! - [`num`]: three-vectors and 3 x 3 matrices, summed in NumPy's order, and
//!   Python's scalar `hypot`, `%`, `round`, `min`, `max`; the rotation
//!   vector's `exp`, `log` and left Jacobian `jl` (rung AC.3).
//! - [`pose`]: `_quat_mat`, `_rot`, `_quat_mul`, `_unit`, `_perp`, `_near`;
//!   a body's [`pose::Frame`] (its joint and pose at q = 0), its pose at q
//!   and its points' velocity per unit coordinate rate.
//! - [`chain`]: serial joints (rung M.4b): a body's joint on another
//!   moving body, the tree's poses and its points' velocity per unit rate
//!   of every coordinate that moves them.
//! - [`route`]: a cable's nodes and their frames, the wrap's and the drum's
//!   constructions, `_geometry`'s tangent iteration, lengths, Jacobians,
//!   capstan angles and polyline; the branch references and the warm start;
//!   the material coordinates and rest lengths with their Jacobians.
//! - [`mesh`]: `MeshQuery` with a bounding-volume hierarchy:
//!   closest point and signed distance, containment, segment crossings, the
//!   chunked crossings and the route monitor's inside test.
//! - [`twist`]: the twisted segment (rung J.3, 1.9.0): a fibre's helix
//!   between two bodies turning about one axis, its length, its per-node
//!   derivative and its polyline, on a surface given as a parameter.
//! - [`interference`]: two meshes overlapping at a pose (rung AN.12,
//!   2.0.0): Moller's triangle-triangle test on the two hierarchies walked
//!   together, the depth as the deepest vertex of one inside the other.
//! - [`contact`]: a contact's gap between two declared patches (rung Y.3,
//!   1.15.0): the four pairs' closed forms, the face's extent, the found
//!   points the Danskin Jacobian is taken at.
//! - [`consts`]: the tendon mode's named constants, with their reasons.
//!
//! **Frames and sign conventions** (tendon.py's, restated where each is
//! used): the world frame is right-handed, in metres; a rotation is a
//! quaternion x, y, z, w taking body-frame vectors into the world, and a
//! body-frame point x is at `p + R x`.  A slide's coordinate is its travel
//! along its unit world axis from the scene's pose (m); a hinge's its angle
//! about its axis through its position (rad), positive by the right-hand
//! rule.  A node's point, axis and `ref` are in its body's frame.  **A wrap
//! turns positively about its axis** going from the cable's first node to
//! its last; its angles are measured in the plane normal to the axis from
//! `e1` (the `ref` with its axial part removed, or `_perp(axis)`) toward
//! `e2 = axis x e1`, its axial walk is a helix through the tangent points.
//! **A drum's cord runs positively about its axis from the anchor** along a
//! helix whose `pitch` (axial advance a turn) is signed along the axis; its
//! take-off angle grows as it pays out.  A segment's tension is positive in
//! tension; a mesh's signed distance positive outside.

pub mod chain;
pub mod consts;
pub mod contact;
pub mod fit;
pub mod interference;
pub mod mesh;
pub mod num;
pub mod pose;
pub mod route;
pub mod twist;

pub use mesh::{Hit, KeptFaces, MeshQuery, Nearest};
pub use num::{M3, V3};
pub use pose::{Frame, GeomError, Joint, Pose};
pub use route::{
    Branch, CableGeometry, Circle, NodeGeom, NodeWorld, Refs, RouteNode, Warm, Winding,
    cable_geometry,
};
