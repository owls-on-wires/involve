//! Involve's scene format: reading versions 1 to 3 and writing version 3
//! (a scene with tendons) or version 2 (one without), bit for bit as the
//! Python writer does (`involve-py/involve/scene.py`, `Scene.save`).
//!
//! Status: rung R.0 has made this crate empty.  Rung R.1 fills it: the
//! JSON model, validation with messages that name the field, binary and
//! ASCII STL, and guides as data.
//!
//! Units and frames, as the Python format defines them: SI throughout
//! (m, kg, s, N, rad); every body has a pose in the world frame, a
//! `position` (m) and a `quaternion` stored x, y, z, w; a node's `point`
//! and a guide's geometry are in its body's frame; gravity is a world
//! vector (m/s^2), pointing where things fall.
