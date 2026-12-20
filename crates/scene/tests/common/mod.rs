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
///
/// Rung AN.6 rewrote every scene of the repository as version 19, which
/// the old writer does not write (`legacy::written` is `None` for it): a
/// scene read as version 19 is held by these through the old written form
/// it means ([`old_form`], `Scene::legacy_doc` read by the old reader),
/// which is what `involve migrate` read of the file at 1.27.0 less the
/// stays it dropped, so the old writer is still held on old-format input.
pub trait OldWriter {
    /// The old writer's text (of [`old_form`] for a scene read as version 19).
    fn old_json(&self) -> String;
    /// The version the old writer wrote (of [`old_form`] for a scene read
    /// as version 19).
    fn old_version(&self) -> i64;
}

impl OldWriter for involve_scene::Scene {
    fn old_json(&self) -> String {
        involve_scene::legacy::written(&old_form(self)).expect("a scene the old reader read")
    }

    fn old_version(&self) -> i64 {
        involve_scene::legacy::version(&old_form(self)).expect("a scene the old reader read")
    }
}

/// The text the writer of the scene's own version writes of it (rung
/// AN.6): `Scene::to_json` for a scene read as version 19, the old writer's
/// ([`OldWriter::old_json`]) for one read as an earlier version.  A walk's
/// "each file in Involve's written form is written back to its own bytes"
/// holds it: the version-19 writer on the repository's files (rewritten as
/// version 19 at rung AN.6), the old writer on an old file (the reference
/// set's, in the full tier).
pub fn own_text(s: &involve_scene::Scene) -> String {
    if s.read_version == involve_scene::FORMAT_VERSION {
        s.to_json()
    } else {
        s.old_json()
    }
}

/// The scene the old reader reads from the old written form `s` means
/// (rung AN.6): `s` itself when the old reader read it, and for a scene
/// read as version 19, `Scene::legacy_doc` (its elements back in
/// `tendons`, the scenario's lists back in it, at the least version that
/// holds its fields) read by `involve_scene::legacy::read`, the same path.
pub fn old_form(s: &involve_scene::Scene) -> involve_scene::Scene {
    if s.read_version != involve_scene::FORMAT_VERSION {
        return s.clone();
    }
    involve_scene::legacy::read(&s.legacy_doc(), s.path.clone())
        .expect("the old form of a scene read as version 19 reads")
}

/// The old written form of a document (rung AN.6): a version-19 document
/// read and given back as `Scene::legacy_doc` (the old layout, at the
/// least version that holds its fields), so a test of the old reader or
/// writer can edit it in the old layout; any other document as it is.
pub fn old_doc(d: &involve_scene::json::Json) -> involve_scene::json::Json {
    if !involve_scene::migrate::is_current(d) {
        return d.clone();
    }
    involve_scene::Scene::from_json(d, None)
        .expect("a version-19 document that reads")
        .legacy_doc()
        .into_owned()
}

/// A corpus file's name for `text`: its SHA-256's first 40 hex digits (a
/// libFuzzer corpus names a file by its content's hash; the length of the
/// SHA-1 names beside it).
pub fn corpus_name(text: &str) -> String {
    let mut h = Sha256::default();
    h.update(text.as_bytes());
    h.hex()[..40].to_string()
}

/// The scene reader's fuzz corpus (`fuzz/corpus/scene_json`).
pub fn scene_json_corpus() -> PathBuf {
    involve_testkit::repo_root().join("fuzz/corpus/scene_json")
}

/// A refusal's field in the old layout as version 19 names it (rung AN.6):
/// `involve_scene::migrate`'s renames, in its order (its own is private),
/// for matching a corpus seed written in the old layout to a case written
/// in the new.
pub fn in_new_layout(field: &str) -> String {
    const RENAMES: [(&str, &str); 6] = [
        ("tendons.settings", "solver"),
        ("tendons.cables", "cords"),
        ("tendons.", ""),
        ("scenario.loads", "loads"),
        ("scenario.stops", "stops"),
        ("scenario.contacts", "contacts"),
    ];
    for (old, new) in RENAMES {
        if let Some(rest) = field.strip_prefix(old)
            && (old.ends_with('.') || rest.is_empty() || rest.starts_with(['.', '[']))
        {
            return format!("{new}{rest}");
        }
    }
    field.to_string()
}

/// What a corpus seed reads as: the scene the input rules take, or the
/// refusal's field (in version 19's layout, [`in_new_layout`]) and its
/// expected words.
pub type SeedRead = Result<involve_scene::Scene, (String, String)>;

/// Every file of the scene reader's fuzz corpus, read once and held to the
/// input rules ([`SeedRead`]).
pub fn corpus_read() -> &'static [SeedRead] {
    static READ: std::sync::OnceLock<Vec<SeedRead>> = std::sync::OnceLock::new();
    READ.get_or_init(|| {
        let mut files: Vec<PathBuf> = std::fs::read_dir(scene_json_corpus())
            .unwrap()
            .flatten()
            .map(|e| e.path())
            .collect();
        files.sort();
        files
            .iter()
            .filter_map(|f| std::fs::read_to_string(f).ok())
            .map(|t| {
                involve_scene::Scene::parse(&t, None)
                    .and_then(|s| s.validate().map(|()| s))
                    .map_err(|e| (in_new_layout(&e.field), e.expected))
            })
            .collect()
    })
}

/// Whether the scene reader's corpus seeds `text`: the text itself is a
/// corpus file (named by [`corpus_name`]; `write`, from
/// `INVOLVE_WRITE_CORPUS`, writes it when missing), or, for a version-19
/// text made from a scene `involve migrate` rewrote at rung AN.6, `seeded`
/// holds of a file of the corpus.  The corpus's seeds of those scenes are
/// their 1.27.0 texts in the old layout (the fuzz target reads every
/// version, so they reach the same rules through the old reader); their
/// texts are not in the repository any more, and the in-memory old form
/// (`legacy_doc`) is the written form, not the file's bytes, so the seed is
/// found by what it reads as instead.
///
/// # Errors
///
/// Neither: the error says where the text is missing.
pub fn in_corpus(
    text: &str,
    write: bool,
    seeded: impl Fn(&SeedRead) -> bool,
) -> Result<(), String> {
    let p = scene_json_corpus().join(corpus_name(text));
    if write && !p.exists() {
        std::fs::write(&p, text).unwrap();
    }
    if std::fs::read_to_string(&p).unwrap_or_default() == text
        || (involve_scene::json::loads(text).is_ok_and(|d| involve_scene::migrate::is_current(&d))
            && corpus_read().iter().any(seeded))
    {
        return Ok(());
    }
    Err(format!(
        "not in {} (INVOLVE_WRITE_CORPUS=1 writes it)",
        p.display()
    ))
}
