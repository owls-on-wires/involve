//! The scene's STL readers on arbitrary bytes (rung V.3): `read_stl`
//! (trimesh's reading) and `read_stl_valid` (the input rules) never
//! panic, and where the rules take a file the mesh is the plain reader's.
//! Since rung AL.11 (1.26.0) the facet count the mesh cap sizes a scene by
//! (`stl::count_facets`) never panics either, and is the reader's face
//! count for every binary STL the reader takes.
#![no_main]

use involve_scene::stl::count_facets;
use involve_scene::{read_stl, read_stl_valid};

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    let plain = read_stl(data);
    let counted = count_facets(data);
    let binary = data.len() >= 84
        && (data.len() - 84) as u64
            == 50 * u64::from(u32::from_le_bytes([data[80], data[81], data[82], data[83]]));
    if binary && let Ok(m) = &plain {
        assert_eq!(
            counted,
            m.faces.len() as u64,
            "a binary STL counted otherwise than read"
        );
    }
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
