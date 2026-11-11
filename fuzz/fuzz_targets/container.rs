//! `.iscene` and `.isim` on arbitrary bytes (rung V.3): `Container::open`,
//! its scene (the reader and the rules), every member, and for a run the
//! trajectory the viewer would open; never a panic.  The first byte picks
//! the extension; the rest is the file.
#![no_main]

use std::sync::Arc;

use involve_container::Container;
use involve_viewer::traj::TrajectoryView;

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    let Some((&kind, bytes)) = data.split_first() else {
        return;
    };
    let name = if kind & 1 == 0 { "x.iscene" } else { "x.isim" };
    let file = involve_fuzz::scratch("container").join(name);
    if std::fs::write(&file, bytes).is_err() {
        return;
    }
    let Ok(c) = Container::open(&file) else {
        return;
    };
    let _ = c.scene();
    let _ = c.scene_members();
    let Ok(all) = c.all_members() else {
        return;
    };
    for (name, b) in all {
        if name == "trajectory.npz"
            && let Ok(v) = TrajectoryView::open_bytes(Arc::new(b), std::path::Path::new(&name))
        {
            for k in ["X", "Q", "angle", "x", "tension", "ctype"] {
                let _ = v.field(k);
            }
            let _ = involve_viewer::frames::encode_chunk(&v, 0, 4);
        }
    }
});
