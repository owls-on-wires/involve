//! The IVM1 decoder on arbitrary bytes (rung V.3): the mesh cache reads
//! its on-disk entries with it, so a damaged entry must be refused, not
//! panicked on; what it accepts encodes back to the same bytes.  (IVF1,
//! the frame chunks, has no decoder in Involve: the app decodes it; its
//! encoder is reached through the `npz` and `api` targets.)
#![no_main]

use involve_viewer::meshes;

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    if let Some((v, f)) = meshes::decode(data) {
        assert_eq!(
            meshes::encode(&v, &f),
            data,
            "IVM1 does not encode back to itself"
        );
    }
});
