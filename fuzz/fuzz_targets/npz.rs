//! The npz reader on arbitrary bytes (rung V.3): every member's header and
//! array, the trajectory view over the same bytes, each display field, the
//! tension range and a chunk of frames (the IVF1 encoder); never a panic,
//! whatever the headers claim.
#![no_main]

use std::path::Path;
use std::sync::Arc;

use involve_viewer::npz::{Npz, Shared};
use involve_viewer::traj::TrajectoryView;

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    let bytes = Arc::new(data.to_vec());
    if let Ok(mut z) = Npz::from_bytes(Shared(bytes.clone()), Path::new("fuzz.npz")) {
        for name in z.files() {
            let _ = z.header(&name);
            if let Ok(a) = z.array(&name) {
                let _ = a.to_f64();
                let _ = a.to_i64();
                let _ = a.to_str();
            }
        }
    }
    let Ok(v) = TrajectoryView::open_bytes(bytes, Path::new("fuzz.npz")) else {
        return;
    };
    for k in ["X", "Q", "angle", "x", "tension", "ctype"] {
        let _ = v.field(k);
    }
    let _ = v.tension_range();
    let _ = involve_viewer::frames::encode_chunk(&v, 0, 8);
    let _ = involve_viewer::frames::encode_chunk(&v, v.len().saturating_sub(1), 8);
});
