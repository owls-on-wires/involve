//! A container's manifest and member names on arbitrary text (rung V.3,
//! V.1's open items: a version past i64, names differing in case): the
//! manifest reader and `check_member_name` never panic, and a manifest
//! read is written back to one that reads the same.
#![no_main]

use involve_container::{Manifest, check_member_name};

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    if let Ok(text) = std::str::from_utf8(data) {
        let _ = check_member_name(text);
    }
    if let Ok(m) = Manifest::parse(data, "fuzz/involve.json") {
        let again = Manifest::parse(&m.to_bytes(), "fuzz/involve.json");
        assert!(
            again.as_ref().is_ok_and(|a| a.to_bytes() == m.to_bytes()),
            "a manifest did not read back: {again:?}"
        );
    }
});
