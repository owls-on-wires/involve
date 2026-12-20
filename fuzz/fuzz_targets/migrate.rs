//! `involve migrate`'s migration on arbitrary text (rung AN.5, 2.0.0's
//! item 2): `involve_scene::migrate` reads a scene of any version by its
//! version's reader and writes version 19's form, and never panics.  A
//! scene it migrates is written as text the reader takes, and migrating
//! that text again gives the same bytes and records no change (migrating
//! twice is migrating once).  Seeded with a scene of each old version, 1 to
//! 18 (`crates/scene/tests/migrate.rs`'s
//! `the_migrate_fuzz_corpus_holds_a_scene_of_each_old_version`).
#![no_main]

use involve_scene::{Scene, json, migrate};

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };
    let Ok(d) = json::loads(text) else {
        return;
    };
    let Ok(m) = migrate(&d) else {
        return;
    };
    let _ = m.report();
    let written = m.text();
    let read = Scene::parse(&written, None);
    assert!(read.is_ok(), "a migrated scene does not read: {read:?}");
    let again = json::loads(&written)
        .map_err(|e| e.to_string())
        .and_then(|d| migrate(&d).map_err(|e| e.to_string()));
    assert!(
        again.as_ref().is_ok_and(|a| a.text() == written
            && a.dropped.is_empty()
            && a.moved.is_empty()
            && a.differed.is_empty()),
        "a second migration differs: {again:?}"
    );
});
