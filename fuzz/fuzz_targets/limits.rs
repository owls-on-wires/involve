//! `/proc/self/limits` on arbitrary text (rung AL.12): the address-space
//! limit `involve run` and `involve check` hold their reckoning to is read
//! by `involve_output::address::parse_limits`, never a panic.  A text with
//! no `Max address space` row is not known; a number read is the row's
//! first value, so the reader never invents a limit the text does not
//! state.
#![no_main]

use involve_output::address::{Limit, parse_limits};

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    let text = String::from_utf8_lossy(data);
    let limit = parse_limits(&text);
    let row = text
        .lines()
        .find_map(|l| l.strip_prefix("Max address space"));
    let first = row.and_then(|r| r.split_whitespace().next());
    match limit {
        // a number is the row's first value, read whole
        Limit::Bytes(b) => assert_eq!(first.and_then(|v| v.parse::<u64>().ok()), Some(b)),
        Limit::Unlimited => assert_eq!(first, Some("unlimited")),
        // no row, an empty row, or a first value that is neither
        Limit::Unknown => assert!(
            first.is_none_or(|v| v != "unlimited" && v.parse::<u64>().is_err()),
            "{first:?} not read"
        ),
    }
});
