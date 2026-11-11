//! The viewer's mesh path on arbitrary bytes (rung V.3): its STL reader,
//! the weld, a decimation to a budget the input chooses, and the IVM1
//! encoding, which decodes back to the same mesh.  Never a panic or a
//! loop (a budget of one face on a box looped before this rung).
#![no_main]

use std::path::Path;

use involve_viewer::{decimate, meshes};

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    let Some((&b, stl)) = data.split_first() else {
        return;
    };
    let Ok((v, f)) = meshes::read_stl_bytes(stl, Path::new("fuzz.stl")) else {
        return;
    };
    // a decimation is quadratic-ish in the worst case: inputs the fuzzer
    // makes are small, and a large one is the throughput test's, not this
    if f.len() > 1024 {
        return;
    }
    let budget = usize::from(b) * f.len() / 255;
    let (dv, df) = decimate::decimate(&v, &f, budget);
    assert!(
        df.iter().flatten().all(|&i| (i as usize) < dv.len()),
        "a face points past the vertices"
    );
    let buf = meshes::encode(&dv, &df);
    assert_eq!(
        meshes::decode(&buf),
        Some((dv, df)),
        "IVM1 does not decode to itself"
    );
});
