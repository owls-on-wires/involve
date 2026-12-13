//! The tendon settings' `strict` (rung AI.3, 1.24.0's item 4, the
//! decision "`strict` restores the stop"): the rigid verdict, the
//! regularized fallback not tried.
//!
//! - each form (`true`, `false`) is read typed into
//!   `TendonSettings::strict`, written back as given, and raises the version
//!   written to `STRICT_SCENE_VERSION` (the one after the display fields'),
//!   the written form a fixed point; left out it is false and the scene is
//!   written as it was, byte for byte;
//! - each refusal names the field: null, a number, a string, a list, an
//!   object (`true` or `false` only, as a cord's `closed`);
//! - no committed `*.json` scene gives it (ground rule 2: every existing
//!   scene, example, ladder scene and oracle reads and writes as before);
//! - the scene reader's fuzz corpus holds each form and each refusal, and
//!   `STABILITY.md` quotes this file's counts.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::path::{Path, PathBuf};

use involve_scene::json::{self, DumpOptions, Json};
use involve_scene::validate::{LIMITS, STRICT};
use involve_scene::{DISPLAY_SCENE_VERSION, READ_VERSIONS, STRICT_SCENE_VERSION, Scene};

/// The repository's root.
fn root() -> PathBuf {
    involve_testkit::repo_root()
}

/// The scene the cases put `strict` on: #21's cup (rung AI.2's `soft_cup`),
/// the ladder case whose run the regularized fallback finishes, so the
/// setting's one effect (`involve/tests/strict.rs`) is shown on it too.
const CUP: &str = "tests/ladders/soft_cup/scene.json";

/// The field's path, as a refusal names it.
const FIELD: &str = "tendons.settings.strict";

/// The ladder's document.
fn base() -> Json {
    let p = root().join(CUP);
    json::loads(&std::fs::read_to_string(&p).unwrap()).unwrap()
}

/// The ladder with `strict` given as `value` (JSON text) in its tendon
/// settings (made, the ladder giving none).
fn with_strict(value: &str) -> Json {
    let mut d = base();
    let Json::Object(top) = &mut d else {
        panic!("{CUP}: an object")
    };
    let Some((_, Json::Object(t))) = top.iter_mut().find(|(k, _)| k == "tendons") else {
        panic!("{CUP}: tendons")
    };
    assert!(
        !t.iter().any(|(k, _)| k == "settings"),
        "{CUP} gives its settings now: put strict among them here"
    );
    t.push((
        "settings".into(),
        Json::Object(vec![("strict".into(), json::loads(value).unwrap())]),
    ));
    d
}

/// `d` read and held to the input rules.
fn read(d: &Json) -> Result<Scene, involve_scene::SceneError> {
    let s = Scene::parse(&json::dumps(d, &DumpOptions::scene()), None)?;
    s.validate()?;
    Ok(s)
}

/// The written version of `text`.
fn version(text: &str) -> Option<Json> {
    json::loads(text).unwrap().get("involve_scene").cloned()
}

/// The forms: (the value's JSON, what it reads as).
const FORMS: [(&str, bool); 2] = [("true", true), ("false", false)];

/// Each form is read typed and nothing else of the scene moves; it is
/// written as given (the settings' one key), as `STRICT_SCENE_VERSION` (the
/// newest the reader takes, the one after the display fields'), and the
/// written form reads back to itself.  Left out, the ladder is read as false
/// and written as it was, under the strict version.
#[test]
fn each_strict_is_read_written_and_raises_the_version() {
    assert_eq!(STRICT_SCENE_VERSION, DISPLAY_SCENE_VERSION + 1);
    assert_eq!(READ_VERSIONS.iter().max(), Some(&STRICT_SCENE_VERSION));
    let plain = read(&base()).unwrap();
    let plain_text = plain.to_json();
    let settings = |s: &Scene| s.tendons.as_ref().unwrap().settings.clone();
    assert!(!settings(&plain).strict, "left out, false");
    assert!(matches!(version(&plain_text), Some(Json::Int(v)) if v < STRICT_SCENE_VERSION));
    for (text, want) in FORMS {
        let s = read(&with_strict(text)).unwrap();
        assert_eq!(settings(&s).strict, want, "{text}");
        let mut rest = settings(&s);
        rest.strict = false;
        assert_eq!(rest, settings(&plain), "{text}: the rest of the settings");
        assert_eq!(s.bodies, plain.bodies, "{text}: the bodies");
        let written = s.to_json();
        assert_eq!(
            version(&written),
            Some(Json::Int(STRICT_SCENE_VERSION)),
            "{text}"
        );
        let w = json::loads(&written).unwrap();
        assert_eq!(
            w.get("tendons").and_then(|t| t.get("settings")),
            Some(&Json::Object(vec![(
                "strict".into(),
                json::loads(text).unwrap()
            )])),
            "{text}: written as given"
        );
        let again = Scene::parse(&written, None).unwrap();
        assert_eq!(again.to_json(), written, "{text}: a fixed point");
        assert_eq!(settings(&again).strict, want, "{text}: read back");
    }
    println!(
        "{} forms read, written as given at version {STRICT_SCENE_VERSION}; none written as before \
         (version {:?})",
        FORMS.len(),
        version(&plain_text)
    );
}

/// The refusals, each (the value's JSON, words of the refusal).
fn refusals() -> Vec<(&'static str, &'static str)> {
    vec![
        ("null", "the field left out for its default"),
        ("1", "true or false"),
        ("0", "true or false"),
        ("1.0", "true or false"),
        ("\"true\"", "true or false"),
        ("\"yes\"", "true or false"),
        ("[true]", "true or false"),
        ("{}", "true or false"),
    ]
}

/// Each refusal names the field, with its words.
#[test]
fn each_strict_refusal_names_its_field() {
    let rs = refusals();
    for (value, says) in &rs {
        let e = read(&with_strict(value))
            .err()
            .unwrap_or_else(|| panic!("{value}: read"));
        let msg = e.to_string();
        assert_eq!(e.field, FIELD, "{value}: refused at {}: {msg}", e.field);
        assert!(msg.contains(says), "{value}: {msg} (wants {says})");
    }
    println!("{} values refused, each at {FIELD}", rs.len());
}

/// `validate::LIMITS` holds the setting's row: its two values as 0 and 1,
/// both admitted, nothing between or past.
#[test]
fn the_strict_limit_is_its_two_values() {
    assert!(LIMITS.iter().any(|(n, l)| *n == "STRICT" && *l == STRICT));
    assert!(STRICT.admits(0.0) && STRICT.admits(1.0));
    assert!(!STRICT.admits(-1.0) && !STRICT.admits(2.0));
}

/// The scene files under `dir`, recursively (`*.json`).
fn scenes_under(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else {
            continue;
        };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "json") {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

/// No committed `*.json` scene gives `strict`: every existing scene,
/// example, ladder scene and oracle is read with it false and written as
/// before (`looks.rs` and `fixtures.rs` hold their written forms).
#[test]
fn no_committed_scene_gives_strict() {
    let root = root();
    let (mut n, mut given) = (0, Vec::new());
    for dir in [
        "tests/golden",
        "tests/smoke",
        "tests/ladders",
        "tests/design",
        "tests/format",
        "docs/examples",
        "examples",
        "crates/scene/tests/fixtures",
    ] {
        for p in scenes_under(&root.join(dir)) {
            let text = std::fs::read_to_string(&p).unwrap();
            let Ok(s) = Scene::parse(&text, Some(p.clone())) else {
                continue;
            };
            if s.tendons.as_ref().is_some_and(|t| t.settings.strict) || text.contains("\"strict\"")
            {
                given.push(p.strip_prefix(&root).unwrap_or(&p).to_path_buf());
            }
            n += 1;
        }
    }
    assert!(n > 100, "{n} scenes");
    assert!(
        given.is_empty(),
        "committed scenes that give strict: {given:?}"
    );
    println!("{n} committed scenes, none gives strict");
}

/// The fuzz corpus's folder for the scene reader's target.
fn corpus() -> PathBuf {
    root().join("fuzz/corpus/scene_json")
}

/// The inputs this rung seeds `fuzz/corpus/scene_json` with: each form as
/// given and as Involve writes it, and each refusal.
fn corpus_inputs() -> Vec<(String, String)> {
    let text = |d: &Json| json::dumps(d, &DumpOptions::scene());
    let mut out = Vec::new();
    for (value, _) in FORMS {
        let d = with_strict(value);
        out.push((format!("strict {value} as given"), text(&d)));
        out.push((
            format!("strict {value} as written"),
            read(&d).unwrap().to_json(),
        ));
    }
    for (value, _) in refusals() {
        out.push((format!("strict {value} refused"), text(&with_strict(value))));
    }
    out
}

/// A corpus file's name for `text`: its SHA-256's first 40 hex digits, as
/// `looks.rs` and `shapes.rs` name their own.
fn corpus_name(text: &str) -> String {
    let mut h = involve_testkit::Sha256::default();
    h.update(text.as_bytes());
    h.hex()[..40].to_string()
}

/// The scene reader's fuzz corpus holds every input of [`corpus_inputs`]
/// (so the setting is fuzzed from scenes that give it), and each holds the
/// target's property: it reads or is refused, never panics, and a scene the
/// rules take is written to text that reads back to itself.
/// `INVOLVE_WRITE_CORPUS=1` writes the missing ones.
#[test]
fn the_fuzz_corpus_holds_every_strict() {
    let write = std::env::var_os("INVOLVE_WRITE_CORPUS").is_some();
    let inputs = corpus_inputs();
    let (mut valid, mut refused) = (0, 0);
    for (what, text) in &inputs {
        let p = corpus().join(corpus_name(text));
        if write && !p.exists() {
            std::fs::write(&p, text).unwrap();
        }
        assert_eq!(
            &std::fs::read_to_string(&p).unwrap_or_default(),
            text,
            "{what}: not in {} (INVOLVE_WRITE_CORPUS=1 writes it)",
            p.display()
        );
        match Scene::parse(text, None).and_then(|s| s.validate().map(|()| s)) {
            Ok(s) => {
                let w = s.to_json();
                assert_eq!(Scene::parse(&w, None).unwrap().to_json(), w, "{what}");
                valid += 1;
            }
            Err(_) => refused += 1,
        }
    }
    println!(
        "{} corpus inputs for strict: {valid} read, {refused} refused",
        inputs.len()
    );
    assert_eq!(valid, 2 * FORMS.len(), "each form as given and as written");
    assert_eq!(refused, refusals().len());
}

/// `STABILITY.md` quotes this file's counts as they are: its forms, its
/// refusals and its corpus inputs.
#[test]
fn stability_quotes_the_strict_counts() {
    let page = std::fs::read_to_string(root().join("STABILITY.md")).unwrap();
    for want in [
        format!("{} forms as given and as written", FORMS.len()),
        format!("its {} refusals", refusals().len()),
        format!(
            "{} inputs held by `the_fuzz_corpus_holds_every_strict`",
            corpus_inputs().len()
        ),
        format!("written as version {STRICT_SCENE_VERSION}"),
    ] {
        assert!(page.contains(&want), "STABILITY.md says {want:?}");
    }
}
