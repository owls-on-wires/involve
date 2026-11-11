//! The scene's STL readers on arbitrary bytes (rung V.3): `read_stl`
//! (trimesh's reading) and `read_stl_valid` (the input rules) never
//! panic, and where the rules take a file the mesh is the plain reader's.
#![no_main]

use involve_scene::{read_stl, read_stl_valid};

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    let plain = read_stl(data);
    if let Ok(m) = read_stl_valid(data) {
        assert!(!m.faces.is_empty(), "a valid mesh with no faces");
        assert!(
            m.vertices.iter().flatten().all(|x| x.is_finite()),
            "a valid mesh with a vertex not finite"
        );
        assert_eq!(
            plain.ok(),
            Some(m),
            "the valid reader's mesh is not the plain one's"
        );
    }
});
