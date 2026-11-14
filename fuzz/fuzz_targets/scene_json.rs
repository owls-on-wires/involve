//! The scene reader on arbitrary text (rung V.3): `Scene::parse` and the
//! input rules never panic, whatever the bytes; a scene the rules take is
//! written back and reads again to the same document.  The near misses
//! `check` and `run` note (M.6) are looked for in the same text, valid or
//! not.
#![no_main]

use involve_scene::Scene;

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };
    let _ = involve_scene::format::near_misses(text);
    let Ok(s) = Scene::parse(text, None) else {
        return;
    };
    if s.validate().is_err() {
        return;
    }
    // the writer's text is a scene the reader takes, the same document
    let written = s.to_json();
    let again = Scene::parse(&written, None);
    assert!(
        again.as_ref().is_ok_and(|a| a.to_json() == written),
        "a valid scene did not read back: {again:?}"
    );
});
