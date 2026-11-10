//! The viewer: the HTTP server's endpoints (`/api/runs`, `/api/run`,
//! `/api/frames`, `/api/mesh`, `/api/events`, `/api/summary`) with the
//! same JSON and the same binary encodings as the Python server
//! (`involve-py/ui/server/`, `ui/PROTOCOL.md`: frames `IVF1`, meshes
//! `IVM1`), the run index, path safety under the roots, quadric mesh
//! decimation, and the TypeScript app compiled into the binary.
//!
//! Status: rung R.0 has made this crate empty.  Rung R.7 fills it against
//! the reference set's V responses, byte for byte.
