//! events.csv on arbitrary text (rung V.3): the CSV rows and the events
//! reader never panic; a bad row is an error naming it.
#![no_main]

use involve_viewer::events::{csv_rows, read_events};

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    let text = String::from_utf8_lossy(data);
    let _ = csv_rows(&text);
    let cables = ["tether".to_string(), "cord".to_string()];
    let bodies = ["A".to_string(), "B".to_string()];
    // with and without the tendon cords (rung M.4a, `cords=1`): the same rows read or the same
    // row refused either way
    let cords = ["rope".to_string(), "tether".to_string()];
    let plain = read_events(&text, &cables, &bodies, None);
    let with = read_events(&text, &cables, &bodies, Some(&cords));
    assert_eq!(plain.is_ok(), with.is_ok());
    if let Err(e) = plain {
        assert!(
            e.0.starts_with("row "),
            "an error that names no row: {}",
            e.0
        );
    }
});
