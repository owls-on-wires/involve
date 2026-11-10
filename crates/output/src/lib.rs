//! The files a run writes, in the formats the Python engine writes, so
//! that Python's tests, the viewer and mk2's tools read them unchanged:
//! `trajectory.npz` (version 1) and `tendon.npz` (NumPy's npz: `.npy`
//! arrays in a zip, written by an own `.npy` writer), `events.csv` and
//! `summary.md`.
//!
//! - [`npy`]: the `.npy` format 1.0, as `numpy.lib.format.write_array`
//!   writes it (little-endian, C order, the header padded to 64 bytes);
//! - [`npz`]: a zip of `.npy` members, deflated (`np.savez_compressed`);
//! - [`tendon`]: tendon.npz from a run's frames, and the summary.
//!
//! Status: rung R.3 writes tendon.npz (its arrays and meta exactly as
//! `run_tendon` writes them) and a summary.md with the run's lines; rung
//! R.5 adds trajectory.npz, events.csv, the route monitors' lines and the
//! round-trip of every array through Python's own reader.

pub mod npy;
pub mod npz;
pub mod tendon;
