//! The viewer: the HTTP server's endpoints (`/api/runs`, `/api/run`,
//! `/api/frames`, `/api/mesh`, `/api/events`, `/api/summary`) with the
//! same JSON and the same binary encodings as the Python server
//! (the Python server, `ui/PROTOCOL.md`: frames `IVF1`, meshes
//! `IVM1`), the run index, path safety under the roots, quadric mesh
//! decimation, and the TypeScript app compiled into the binary
//! (`involve serve`; rung R.7).
//!
//! Frames: positions are world metres, orientations quaternions x y z w
//! (the trajectory's), a body's position its centre of mass; a mesh is in
//! its body's frame, metres.  The binary encodings are little-endian.
//!
//! Modules:
//! - [`paths`]: the roots, and the one rule every file read obeys;
//! - [`index`]: finding runs (a trajectory.npz and its scene, or a scene alone);
//! - [`npz`], [`traj`]: reading a trajectory, its display fields on demand;
//! - [`frames`]: the frame chunk encoding;
//! - [`meshes`], [`decimate`]: STL to indexed, decimated, cached meshes;
//! - [`events`]: events.csv to JSON;
//! - [`app`]: the endpoints, as a function from request to reply;
//! - [`server`]: the HTTP layer; [`assets`]: the embedded app;
//! - [`config`]: the bounds the server answers within (rung V.5);
//! - [`hausdorff`]: measuring a decimation (tests and reports only);
//! - [`py`]: the pieces of Python's text behaviour the answers carry.

pub mod app;
pub mod assets;
pub mod config;
pub mod decimate;
pub mod events;
pub mod frames;
pub mod hausdorff;
pub mod index;
pub mod meshes;
pub mod npz;
pub mod paths;
pub mod py;
pub mod server;
mod sync;
pub mod traj;
