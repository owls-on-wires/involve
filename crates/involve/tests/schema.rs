//! The scene format's JSON Schema (rung AK.8 of 1.25.0) on the packed
//! examples: every `.iscene` of the release's examples asset (since rung
//! AN.2 built here by `tools/pack_examples.sh` with this binary, from
//! `docs/examples/` and `tests/cases/`; until then the committed
//! `examples/` and its ladder runs), unpacked here, holds a scene the
//! reader takes (`Container::scene`: read and validated) and the schema
//! takes (`docs/scene.schema.json`, the file the docs test holds to
//! `involve schema`).  The loose scenes (`docs/examples/`, `tests/`, the fixtures)
//! are the scene crate's `tests/schema.rs`.
//!
//! Until rung AN.7 the shipped schema describes versions 1 to 18 while the
//! packed examples are version 19 (rung AN.6 rewrote every scene of the
//! repository): what the schema takes here is each example's old written
//! form (`Scene::legacy_doc`, the in-memory form the scene means in the old
//! layout), and each member is held to say version 19.  AN.7 regenerates
//! the schema for version 19 and must then validate the members themselves.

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

/// The examples asset `tools/pack_examples.sh` builds with this binary,
/// unpacked under `dir`: its `examples/` folder.
fn examples_asset(dir: &Path) -> PathBuf {
    let o = Command::new("bash")
        .arg(root().join("tools/pack_examples.sh"))
        .arg("0.0.0-schema")
        .arg(dir)
        .env("INVOLVE_BIN", env!("CARGO_BIN_EXE_involve"))
        .env_remove("INVOLVE_EXAMPLES_MAX_BYTES")
        .output()
        .unwrap();
    let said = |o: &std::process::Output| {
        format!(
            "{}{}",
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
        )
    };
    assert!(o.status.success(), "tools/pack_examples.sh: {}", said(&o));
    let o = Command::new("tar")
        .arg("-xzf")
        .arg(dir.join("involve-0.0.0-schema-examples.tar.gz"))
        .arg("-C")
        .arg(dir)
        .output()
        .unwrap();
    assert!(o.status.success(), "tar: {}", said(&o));
    dir.join("examples")
}

/// Every packed example's scene is taken by the reader and by the schema
/// as the docs folder ships it (until rung AN.7, in its old written form).
#[test]
fn every_packed_example_validates_against_the_shipped_schema() {
    let text = std::fs::read_to_string(root().join("docs/scene.schema.json")).unwrap();
    let schema = loads(&text).unwrap();
    let scratch = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "schema-examples");
    let files = containers(&examples_asset(&scratch));
    assert!(!files.is_empty(), "the examples asset: no containers");
    let mut failures = Vec::new();
    for p in &files {
        let c = Container::open(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
        let scene = c
            .scene()
            .unwrap_or_else(|e| panic!("{}: the reader refuses it: {e}", p.display()));
        let (name, bytes) = c.scene_members().unwrap().swap_remove(0);
        let member = loads(std::str::from_utf8(&bytes).unwrap())
            .unwrap_or_else(|e| panic!("{}: {name}: {e}", p.display()));
        assert!(
            involve_scene::migrate::is_current(&member),
            "{}: {name}: not version 19",
            p.display()
        );
        // rung AN.6: the shipped schema is still the old format's until AN.7
        // regenerates it, so it validates the old written form the member
        // means; AN.7 validates `member` itself
        let doc = scene.legacy_doc();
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
        "{} containers in the examples asset, each scene taken by the reader and the schema",
        files.len()
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    let _ = std::fs::remove_dir_all(&scratch);
}
