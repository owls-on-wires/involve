//! Geometry: vectors and poses, the via angle, the wrap's 2-D tangent
//! construction and helical walk, the drum's helix and take-off, segment
//! lengths and their Jacobians; the mesh BVH and the exact queries the
//! checks and monitors use (closest point, inside or outside, segment
//! against mesh), as `involve-py/involve/tendon.py` and `proximity.py`
//! compute them.
//!
//! Status: rung R.0 has made this crate empty.  Rung R.2 fills it, unit by
//! unit against Python's functions on random inputs (1e-12 relative).
//!
//! Conventions, as the Python ones: world frame, right-handed, metres; a
//! rotation is a unit quaternion x, y, z, w and rotates body-frame vectors
//! into the world frame; a hinge's or wrap's angle is positive about its
//! axis by the right-hand rule.
