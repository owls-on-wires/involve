//! The committed digests file against its writer, in the fast tier: its
//! `what` is `involve_golden::digests_what`'s, and the file is what the
//! reader and writer carry through byte for byte, so the header a
//! `regen-golden` run writes (a header-only write when no entry moved)
//! is the one committed, and a change to the writer's header that was not
//! written fails here rather than going stale.

#![allow(
    clippy::unwrap_used,
    reason = "a test: a failed unwrap is a failed test"
)]

use involve_golden::{Digests, GOLDEN_RUNS, digests_path, digests_what};
use involve_scene::json::{Json, loads};

#[test]
fn the_digests_files_what_is_the_writers() {
    let text = std::fs::read_to_string(digests_path()).unwrap();
    let doc = loads(&text).unwrap();
    assert_eq!(
        doc.get("what").and_then(Json::as_str),
        Some(digests_what().as_str()),
        "tests/golden_digests.json's what is not the writer's: \
         `cargo run --release -p involve-golden --bin regen-golden -- --change NAME --cause TEXT` \
         writes it (header only when no entry moved)"
    );
}

#[test]
fn the_digests_file_is_its_writers_text() {
    let text = std::fs::read_to_string(digests_path()).unwrap();
    let d = Digests::read(&digests_path()).unwrap();
    assert_eq!(d.runs.len(), GOLDEN_RUNS, "an entry a golden run");
    assert!(
        d.to_text() == text,
        "tests/golden_digests.json is not what its writer writes from its own entries"
    );
}

#[test]
fn the_what_counts_the_golden_runs_and_names_its_writer() {
    let w = digests_what();
    assert!(
        w.contains(&format!(" of the {GOLDEN_RUNS} golden runs")),
        "{w}"
    );
    assert!(w.contains("crates/golden"), "{w}");
}
