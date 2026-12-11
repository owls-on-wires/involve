//! `involve export`'s command line (rung AG.4): the argument parser and
//! the frame-range reader on arbitrary text, and the number form on
//! arbitrary doubles.  Never a panic; a refusal names `--frames` when the
//! range is the fault; a range read is within the run it is asked of, or
//! refused; and every number written reads back to its double (an empty
//! cell for one that is not finite).
#![no_main]

use involve_cli::export::{csv_number, parse_args, parse_frames};

/// Run lengths a range is asked of: none, one frame, a few, the input's
/// size and the most a `usize` counts.
fn lengths(data: &[u8]) -> [usize; 5] {
    [0, 1, 7, data.len(), usize::MAX]
}

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    let text = String::from_utf8_lossy(data);
    // the range reader alone
    match parse_frames(&text) {
        Ok(f) => {
            for n in lengths(data) {
                if let Ok((a, b)) = f.within(n) {
                    assert!(a <= b && b < n, "{text:?} within {n}: {a}..{b}");
                }
            }
        }
        Err(e) => assert!(e.starts_with("--frames"), "{text:?}: {e}"),
    }
    // the arguments, one a NUL-separated field (the command line's own
    // separation); a range they give, within the run lengths
    let args: Vec<String> = text.split('\0').map(str::to_string).collect();
    if let Ok(a) = parse_args(&args) {
        assert!(!a.run.is_empty() || args.iter().any(String::is_empty));
        if let Some(f) = a.frames {
            for n in lengths(data) {
                let _ = f.within(n);
            }
        }
        if let Some(cols) = &a.columns {
            assert!(cols.iter().all(|c| !c.is_empty()), "{cols:?}");
        }
    }
    // the number form: each 8 bytes a double
    for chunk in data.as_chunks::<8>().0 {
        let x = f64::from_le_bytes(*chunk);
        let s = csv_number(x);
        if x.is_finite() {
            let back: f64 = s.parse().unwrap_or(f64::NAN);
            // the same bits, -0 aside (written 0, as JavaScript writes it)
            let want = if x == 0.0 { 0.0_f64 } else { x };
            assert!(
                back.to_bits() == want.to_bits(),
                "{x:e} written {s:?}, read back {back:e}"
            );
        } else {
            assert!(s.is_empty(), "{x} written {s:?}");
        }
    }
});
