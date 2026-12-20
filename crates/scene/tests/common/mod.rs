//! What the scene crate's integration tests share: where the scene oracle
//! is (`reference/oracles/scene`, through `involve-testkit`), and SHA-256
//! (the digests the oracle records are Python's `hashlib.sha256`;
//! `involve-testkit`'s 60-line implementation keeps the tests free of a
//! crate for it).

#![allow(
    dead_code,
    reason = "each test binary uses its own share of these helpers"
)]

use std::path::{Path, PathBuf};

/// The reference set's root and the scene oracle in it
/// (`oracles/scene`: what the Python engine's `Scene.load`, its writer and
/// trimesh made of every scene and STL of the workspace, frozen with the
/// sources under `oracles/sources`), or `None` in the fast tier.
pub fn oracle() -> Option<(PathBuf, PathBuf)> {
    let root = involve_testkit::reference("the scene oracle")?;
    let dir = root.join("oracles/scene");
    Some((root, dir))
}

/// This crate's committed fixtures.
pub fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

pub use involve_testkit::{Sha256, sha256};

#[test]
fn sha256_known_answers() {
    assert_eq!(
        sha256(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    let long = b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq";
    assert_eq!(
        sha256(long),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );
    let mut h = Sha256::default();
    for _ in 0..1000 {
        h.update(&[b'a'; 1000]);
    }
    assert_eq!(
        h.hex(),
        "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
    );
}

/// The old writer's text and version of a scene the old reader read
/// (`involve_scene::legacy::written`, `legacy::version`): the tests of the
/// format's versions 1 to 18 (each raising the version it was written at,
/// each leaving the scenes before it byte-identical, the oracle's) hold the
/// old writer, which `Scene::to_json` stopped being at rung AN.5 (it writes
/// version 19's layout, `migrate.rs`'s tests).
pub trait OldWriter {
    /// The old writer's text.
    fn old_json(&self) -> String;
    /// The version the old writer wrote.
    fn old_version(&self) -> i64;
}

impl OldWriter for involve_scene::Scene {
    fn old_json(&self) -> String {
        involve_scene::legacy::written(self).expect("a scene the old reader read")
    }

    fn old_version(&self) -> i64 {
        involve_scene::legacy::version(self).expect("a scene the old reader read")
    }
}
