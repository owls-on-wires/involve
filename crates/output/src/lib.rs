//! The files a run writes, in the formats the Python engine writes, so
//! that Python's tests, the viewer and mk2's tools read them unchanged:
//! `trajectory.npz` (version 1) and `tendon.npz` (NumPy's npz: `.npy`
//! arrays in a zip, written by an own `.npy` writer), `events.csv` and
//! `summary.md`.
//!
//! - [`npy`]: the `.npy` format 1.0, as `numpy.lib.format.write_array`
//!   writes it (little-endian, C order, the header padded to 64 bytes);
//! - [`npz`]: a zip of `.npy` members, deflated (`np.savez_compressed`);
//! - [`tendon`]: tendon.npz from a run's frames, and the run's notes;
//! - [`trajectory`]: trajectory.npz (format version 1);
//! - [`events`]: events.csv, summary.md, and a refused start's pair.
//!
//! Status: rung R.3 wrote tendon.npz (its arrays and meta exactly as
//! `run_tendon` writes them); rung R.5 adds trajectory.npz, events.csv and
//! summary.md as `run_tendon` and `run.run` write them, each read back by
//! Python's own readers in the rung's tests.

pub mod events;
pub mod npy;
pub mod npz;
pub mod tendon;
pub mod trajectory;
