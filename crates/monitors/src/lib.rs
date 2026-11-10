//! The checks a tendon scene must pass before it starts (`path_invalid`,
//! `guides_on_mesh`) and the monitors that watch a run (`route_through_body`,
//! `route_unwrap`, `route_fold`, `cable_overload`, `joint_past_stop`), as
//! `involve-py/involve/check.py` and the tendon mode's `RouteMonitor`
//! define them; each finding an event with a time, a kind, where and its
//! values.
//!
//! - [`event`]: the event and its typed values, printed as Python prints
//!   them;
//! - [`check`]: the start checks (`start_checks`, `path_invalid`,
//!   `guides_on_mesh`);
//! - [`guides`]: a guide's patch sampled as points (the check's input);
//! - [`route`]: the route monitor, checked at every output frame.
//!
//! Frames and signs: world frame, metres and radians, right-handed; a mesh
//! is queried in whatever frame its vertices are given in (a body's own
//! for the route monitor and `guides_on_mesh`, the world for
//! `path_invalid`), and a signed distance is positive outside it.
//!
//! Status: rung R.5 of involve-py/RUST-GOAL.md.  The design check
//! (`design_check`) is phase R.D: a scene asking for it is refused by name
//! when the checks run.

pub mod check;
pub mod event;
pub mod guides;
pub mod route;

pub use check::{CheckError, Refusal, start_checks};
pub use event::{Event, Value};
pub use route::RouteMonitor;
