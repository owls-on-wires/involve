//! One decimation, timed (1.2.0, which cut a cold decimation's 13 to 56 s
//! on the largest runs without changing a decimated mesh's bytes): an STL read and
//! welded as the server reads it, decimated to a face budget with the
//! server's options, and its `IVM1` bytes digested, so a change to the
//! decimation's speed is checked against the bytes it gave before.
//!
//! ```text
//! cargo run --profile profiling -p involve-viewer --example decimate -- STL BUDGET
//! ```
//!
//! Prints the faces in and out, the read and decimation seconds, the
//! decimation's work counters ([`involve_viewer::decimate::Work`]) and the
//! FNV-1a 64 and SHA-256 digests of the result's `IVM1` bytes.  Under callgrind it is
//! the profile's subject: `valgrind --tool=callgrind target/profiling/
//! examples/decimate STL BUDGET`.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a measuring tool run by hand: a missing file or argument is a panic"
)]

use std::path::PathBuf;
use std::time::Instant;

use involve_viewer::decimate::{Options, decimate_counted};
use involve_viewer::meshes::{encode, read_stl};

/// FNV-1a, 64 bit, over the whole buffer: a digest to compare two runs'
/// bytes by eye (not a cryptographic one; the test that pins the bytes
/// compares them whole).
fn fnv64(b: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &x in b {
        h ^= u64::from(x);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

fn main() {
    let mut args = std::env::args().skip(1);
    let stl = PathBuf::from(args.next().expect("an STL path"));
    let budget: usize = args
        .next()
        .expect("a face budget")
        .parse()
        .expect("a budget in faces");
    let t0 = Instant::now();
    let (v, f) = read_stl(&stl).unwrap();
    let t1 = Instant::now();
    let ((dv, df), work) = decimate_counted(&v, &f, budget, &Options::default());
    let t2 = Instant::now();
    let ivm = encode(&dv, &df);
    println!(
        "decimate: {} faces in, {} out (budget {budget}); read {:.3} s, decimate {:.3} s",
        f.len(),
        df.len(),
        (t1 - t0).as_secs_f64(),
        (t2 - t1).as_secs_f64()
    );
    println!("decimate: {work:?}");
    println!(
        "decimate: {} bytes, fnv64 {:016x}, sha256 {}",
        ivm.len(),
        fnv64(&ivm),
        involve_atomic::sha256::sha256(&ivm)
    );
}
