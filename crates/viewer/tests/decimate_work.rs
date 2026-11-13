//! The decimation's time, cut without moving a byte (GOAL.md, rung M.4a,
//! "Decimation time"): mk2's drum (the V reference's
//! `runs/meshes/Drum-t7e9579f9aaa6.stl`, 218,762 faces welded, the
//! largest mesh of the mk2 cycle) decimated to the display level (50,000
//! faces, what the app asks first) gives the bytes it gave before the cut,
//! made by the same decisions, for a fraction of the closest-point work.
//!
//! What is read does not depend on the host's load (it is shared, at load
//! 15-40): the result's SHA-256, and the decimation's work counters
//! ([`Work`]). Before the cut (commit 16e59e90) the decimation was 41.0 s
//! on this host at load 3-5 and counted [`BEFORE`]; its `IVM1` bytes are
//! [`SHA256`] (the example `decimate` printed the same FNV-1a digest
//! before and after, and every one of the V reference's 33 decimations
//! gave the same bytes; GOAL.md's record of M.4a).
//!
//! - The bytes are the ones before the cut.
//! - The decisions are: the heap's pops, the collapses, the placements,
//!   the bound's checks and the box tree's queries are each the count
//!   before, so the cut changed what is computed only in how many closest
//!   points it takes to reach the same answers.
//! - The closest points are at most [`CLOSEST_AT_M4A`], the count of the
//!   cut as it landed: a change that gives the work back fails here before
//!   anyone waits a minute for a level of detail.
//!
//! The reference is git-ignored: without it (the fast tier) the test is
//! skipped.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use involve_viewer::decimate::{Options, Work, decimate_counted};
use involve_viewer::meshes::{DISPLAY_FACES, encode, read_stl};

/// The drum's `IVM1` bytes at [`DISPLAY_FACES`], before the cut and after.
const SHA256: &str = "4a23181c562328289659cfcbe98d86dd523b5e3a4173c0a74ccf08adaeb92a17";

/// The work before the cut (commit 16e59e90 with the counters added, which
/// change no step): 3.73 G closest points, 2.36 G of them the tracked
/// points' reassignment after each collapse.
const BEFORE: Work = Work {
    pops: 4_109_443,
    collapses: 84_381,
    placements: 7_227_698,
    bound_checks: 2_050_369,
    closest: 3_730_481_768,
    surface_queries: 1_282_328,
    point_refusals: 1_955_460,
    closest_tracked: 2_361_565_862,
    moved: 20_479_192,
    // every moved point measured against every face around
    boxes: 2_361_565_862,
};

/// The closest points the cut takes (rung M.4a, as it landed).
const CLOSEST_AT_M4A: u64 = 659_174_748;

#[test]
#[expect(
    clippy::cast_precision_loss,
    reason = "a ratio of two counts, printed to three places"
)]
fn the_drum_decimates_to_the_same_bytes_for_less_work() {
    let Some(refd) = involve_testkit::reference("the mk2 drum's decimation") else {
        return;
    };
    let stl = refd.join("V/runs/meshes/Drum-t7e9579f9aaa6.stl");
    let (v, f) = read_stl(&stl).unwrap();
    assert_eq!(f.len(), 218_762, "{}: not the drum it was", stl.display());
    let ((dv, df), work) = decimate_counted(&v, &f, DISPLAY_FACES, &Options::default());
    println!(
        "the drum to {DISPLAY_FACES}: {} faces; {work:?}; closest {:.3} of before",
        df.len(),
        work.closest as f64 / BEFORE.closest as f64
    );
    assert_eq!(df.len(), DISPLAY_FACES);
    assert_eq!(
        involve_atomic::sha256::sha256(&encode(&dv, &df)),
        SHA256,
        "the drum's decimated bytes moved"
    );
    assert_eq!(
        (
            work.pops,
            work.collapses,
            work.placements,
            work.bound_checks,
            work.surface_queries,
            work.point_refusals,
            work.moved
        ),
        (
            BEFORE.pops,
            BEFORE.collapses,
            BEFORE.placements,
            BEFORE.bound_checks,
            BEFORE.surface_queries,
            BEFORE.point_refusals,
            BEFORE.moved
        ),
        "the decimation made other decisions"
    );
    assert!(
        work.closest <= CLOSEST_AT_M4A,
        "{} closest points, more than the {CLOSEST_AT_M4A} of rung M.4a's cut (before it: {})",
        work.closest,
        BEFORE.closest
    );
}
