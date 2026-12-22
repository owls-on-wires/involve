//! The scene format's JSON Schema (rung AK.8 of 1.25.0) on the packed
//! examples: every `.iscene` of the release folder's `examples/` (since rung
//! AN.2 built here by `tools/pack_examples.sh` with this binary, from
//! `docs/examples/` and `tests/cases/`; until then the committed
//! `examples/` and its ladder runs), unpacked here, holds a scene the
//! reader takes (`Container::scene`: read and validated) and the schema
//! takes (`docs/scene.schema.json`, the file the docs test holds to
//! `involve schema`).  The loose scenes (`docs/examples/`, `tests/`, the fixtures)
//! are the scene crate's `tests/schema.rs`.
//!
//! Rung AN.7 regenerated the schema for version 19, so each member is held
//! to it as packed (through AN.6 the schema described versions 1 to 18 and
//! took each example's old written form, `Scene::legacy_doc`).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::path::{Path, PathBuf};
use std::process::Command;

use involve_container::Container;
use involve_scene::json::loads;
use involve_scene::schema::validate;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The containers under `dir`, in name order.
fn containers(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "iscene" || x == "isim") {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

/// The examples folder `tools/pack_examples.sh` writes with this binary
/// under `dir` (the release archive's `examples/` since rung AN.15b, a
/// tarball of its own before).
fn examples_asset(dir: &Path) -> PathBuf {
    let o = Command::new("bash")
        .arg(root().join("tools/pack_examples.sh"))
        .arg(dir)
        .env("INVOLVE_BIN", env!("CARGO_BIN_EXE_involve"))
        .env_remove("INVOLVE_EXAMPLES_MAX_BYTES")
        .output()
        .unwrap();
    assert!(
        o.status.success(),
        "tools/pack_examples.sh: {}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
    dir.join("examples")
}

/// Every packed example's scene is taken by the reader and by the schema
/// as the docs folder ships it, the member itself (rung AN.7).
#[test]
fn every_packed_example_validates_against_the_shipped_schema() {
    let text = std::fs::read_to_string(root().join("docs/scene.schema.json")).unwrap();
    let schema = loads(&text).unwrap();
    let scratch = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "schema-examples");
    let files = containers(&examples_asset(&scratch));
    assert!(
        !files.is_empty(),
        "the release folder's examples/: no containers"
    );
    let mut failures = Vec::new();
    for p in &files {
        let c = Container::open(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
        c.scene()
            .unwrap_or_else(|e| panic!("{}: the reader refuses it: {e}", p.display()));
        let (name, bytes) = c.scene_members().unwrap().swap_remove(0);
        let member = loads(std::str::from_utf8(&bytes).unwrap())
            .unwrap_or_else(|e| panic!("{}: {name}: {e}", p.display()));
        assert!(
            involve_scene::migrate::is_current(&member),
            "{}: {name}: not version 19",
            p.display()
        );
        if let Err(b) = validate(&schema, &member) {
            failures.push(format!(
                "{}: {}",
                p.display(),
                b.iter()
                    .take(3)
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join("; ")
            ));
        }
    }
    println!(
        "{} containers in the release folder's examples/, each scene taken by the reader and the schema",
        files.len()
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    let _ = std::fs::remove_dir_all(&scratch);
}
