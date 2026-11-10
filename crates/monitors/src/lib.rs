//! The checks a tendon scene must pass before it starts (`path_invalid`,
//! `guides_on_mesh`) and the monitors that watch a run (`route_through_body`,
//! `route_unwrap`, `route_fold`, `cable_overload`, `joint_past_stop`), as
//! `involve-py/involve/check.py` and the tendon mode's `RouteMonitor`
//! define them; each finding an event with a time, a kind, where and its
//! values.
//!
//! Status: rung R.0 has made this crate empty.  Rung R.5 fills it.
