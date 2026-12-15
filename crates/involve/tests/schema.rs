//! The scene format's JSON Schema (rung AK.8 of 1.25.0) on the packed
//! examples: every `.iscene` and `.isim` under `examples/` (its ladder runs
//! under `examples/ladders/` too), unpacked here, holds a scene the reader
//! takes (`Container::scene`: read and validated) and the schema takes
//! (`docs/scene.schema.json`, the file the docs test holds to `involve
//! schema`).  The loose scenes (`docs/examples/`, `tests/`, the fixtures)
//! are the scene crate's `tests/schema.rs`.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::path::{Path, PathBuf};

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

/// Every packed example's scene is taken by the reader and by the schema
/// as the docs folder ships it.
#[test]
fn every_packed_example_validates_against_the_shipped_schema() {
    let text = std::fs::read_to_string(root().join("docs/scene.schema.json")).unwrap();
    let schema = loads(&text).unwrap();
    let files = containers(&root().join("examples"));
    assert!(!files.is_empty(), "examples/: no containers");
    let mut failures = Vec::new();
    for p in &files {
        let c = Container::open(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
        c.scene()
            .unwrap_or_else(|e| panic!("{}: the reader refuses it: {e}", p.display()));
        let (name, bytes) = c.scene_members().unwrap().swap_remove(0);
        let doc = loads(std::str::from_utf8(&bytes).unwrap())
            .unwrap_or_else(|e| panic!("{}: {name}: {e}", p.display()));
        if let Err(b) = validate(&schema, &doc) {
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
        "{} containers under examples/, each scene taken by the reader and the schema",
        files.len()
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
