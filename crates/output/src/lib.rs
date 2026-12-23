//! The files a run writes, in the formats fixed before 1.0.0, so that the
//! readers made for them (the viewer and mk2's tools) read them unchanged:
//! `trajectory.npz` (version 1) and `tendon.npz` (NumPy's npz: `.npy`
//! arrays in a zip, written by an own `.npy` writer), `events.csv` and
//! `summary.md`.
//!
//! - [`npy`]: the `.npy` format 1.0, as `numpy.lib.format.write_array`
//!   writes it (little-endian, C order, the header padded to 64 bytes);
//! - [`npz`]: a zip of `.npy` members, deflated (`np.savez_compressed`);
//! - [`tendon`]: tendon.npz from a run's frames, and the run's notes;
//! - [`trajectory`]: trajectory.npz (format version 1);
//! - [`events`]: events.csv, summary.md, and a refused start's pair;
//! - [`estimate`]: the memory a run's frames and their writing will take,
//!   reckoned before the first frame (1.0.0);
//! - [`address`]: the address space a run's meshes will need, against the
//!   process's `ulimit -v` (1.26.0).
//!
//! Status: since 0.2.0 it writes tendon.npz (its arrays and meta), and
//! trajectory.npz, events.csv and summary.md, exactly as the formats' first
//! writer did, each read back by that writer's own readers in that
//! release's tests.
//! Since 1.0.0 `involve run`
//! writes each file through `involve_atomic` (a `.part`, fsynced, then
//! renamed), and the npz writers take one array at a time.

pub mod address;
pub mod estimate;
pub mod events;
pub mod npy;
pub mod npz;
pub mod tendon;
pub mod trajectory;
