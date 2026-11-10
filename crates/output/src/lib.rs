//! The files a run writes, in the formats the Python engine writes, so
//! that Python's tests, the viewer and mk2's tools read them unchanged:
//! `trajectory.npz` (version 1) and `tendon.npz` (NumPy's npz: `.npy`
//! arrays in a zip, written by an own `.npy` writer), `events.csv` and
//! `summary.md`.
//!
//! Status: rung R.0 has made this crate empty.  Rung R.5 fills it, every
//! array round-tripped through Python's own reader.  Arrays are written
//! little-endian and C-ordered, as NumPy's `savez_compressed` writes them.
