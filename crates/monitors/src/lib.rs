//! The checks a tendon scene must pass before it starts (`path_invalid`,
//! `guides_on_mesh`) and the monitors that watch a run (`route_through_body`,
//! `route_unwrap`, `route_fold`, `cable_overload`, `joint_past_stop`, and
//! since 1.3.0 `motor_stall` and `motor_current`, and since 1.15.0 a
//! contact's `contact_close`, `contact_open` and `contact_past`, and
//! since 1.16.0 a law's `law_open`, `law_close` and `law_past`, and
//! since 1.18.0 a closed cord's `route_slip`; and 1.6.0's `spring_travel`
//! and, since 1.20.0, a magnet's `magnet_release` and a bumper's
//! `bumper_strike`), as
//! the Python engine's `involve/check.py` and the tendon mode's `RouteMonitor`
//! define them; each finding an event with a time, a kind, where and its
//! values.
//!
//! - [`event`]: the event and its typed values, printed as Python prints
//!   them;
//! - [`check`]: the start checks (`start_checks`, `path_invalid`,
//!   `guides_on_mesh`: since rung V.F of 1.0.0 judged against the mesh's
//!   own tessellation, with a coverage rule whose uncovered extents are
//!   warnings);
//! - [`guides`]: a guide's patch sampled as points (the check's input);
//! - [`fit`]: the fitter's patches judged by the start check's own rule
//!   (1.25.0), what `involve guides` prints;
//! - [`route`]: the route monitor, checked at every output frame;
//! - [`motor`]: the motor monitors (`motor_stall`, `motor_current`; rung
//!   1.3.0), checked with it.
//!
//! Frames and signs: world frame, metres and radians, right-handed; a mesh
//! is queried in whatever frame its vertices are given in (a body's own
//! for the route monitor and `guides_on_mesh`, the world for
//! `path_invalid`), and a signed distance is positive outside it.
//!
//! Status: 0.2.0 of phase R's specification (CHANGELOG.md).  The design check
//! (`design_check`) is the `involve-design` crate's (1.0.0).

pub mod check;
pub mod event;
pub mod fit;
pub mod guides;
pub mod motor;
pub mod route;

pub use check::{CheckError, Checked, Refusal, start_checks};
pub use event::{Event, Value};
pub use route::RouteMonitor;
