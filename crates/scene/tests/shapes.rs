//! A body's `shape` (rung AH.8, 1.23.0, goal-v1.23.0's item 5, the owner's
//! rulings Q4 (a) and Q5 (a) of 2026-12-10): the box or cylinder the viewer
//! draws a body as where it has no mesh, in the body's frame, optionally
//! offset.
//!
//! - each form is read typed into the body's `shape`, written back as
//!   given, and raises the version written to `DISPLAY_SCENE_VERSION` (the
//!   display fields' own, 1.23.0's), the written form a fixed point; null
//!   is "not given", as a body's `color` is, and written as before;
//! - each refusal names its field: an unknown type, a missing side, a field
//!   of the other type or none the shape has, null inside it, a length past
//!   `DISPLAY_LENGTH`, an offset past `LENGTH` or `QUATERNION`;
//! - no committed `*.json` scene gives one (ground rule 2: `looks.rs` holds
//!   their written forms byte for byte) but `docs/examples/23-shapes`
//!   (rung AH.9, the owner's grant of 2026-12-12: a mechanism from shapes
//!   alone), held by its own round trip at the display version, and no
//!   file under
//!   `crates/tendon/src`, `crates/output/src` or `crates/monitors/src` (the
//!   start checks) names its types;
//! - every display fixture under `tests/design/display` (AH.4's and this
//!   rung's) is Involve's written form: read and written back to its own
//!   bytes (AH.4's verifier's note 6);
//! - the scene reader's fuzz corpus holds each form and each refusal.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

mod common;
use common::OldWriter;
use std::f64::consts::FRAC_1_SQRT_2;
use std::path::{Path, PathBuf};

use involve_scene::json::{self, DumpOptions, Json};
use involve_scene::validate::{DISPLAY_LENGTH, LENGTH, QUATERNION};
use involve_scene::{DISPLAY_SCENE_VERSION, FORCE_SCENE_VERSION, SHAPE_TYPES, Scene, Solid};

/// The one committed scene that gives a shape (rung AH.9): the docs
/// example of a mechanism from shapes alone, no mesh file, which
/// `docs/building-scenes.md` quotes and `docs_examples.rs` runs.
const SHAPES_EXAMPLE: &str = "docs/examples/23-shapes/scene.json";

/// The repository's root.
fn root() -> PathBuf {
    involve_testkit::repo_root()
}

/// The scene the cases put a shape on: the counterweight lid's ladder,
/// whose `Lid` (its second body) gives its mass and inertia.
const LID: &str = "tests/cases/counterweight_lid/scene.json";
/// The lid's index among the scene's bodies.
const AT: usize = 1;

/// The ladder's document.
fn base() -> Json {
    let p = root().join(LID);
    json::loads(&std::fs::read_to_string(&p).unwrap()).unwrap()
}

/// The ladder with `shape` (JSON text) on its lid.
fn with_shape(shape: &str) -> Json {
    let mut d = base();
    let Some(Json::Array(bodies)) = (match &mut d {
        Json::Object(kv) => kv.iter_mut().find(|(k, _)| k == "bodies").map(|(_, v)| v),
        _ => None,
    }) else {
        panic!("{LID}: bodies")
    };
    let Json::Object(kv) = &mut bodies[AT] else {
        panic!("{LID}: the lid")
    };
    assert_eq!(
        kv.iter()
            .find(|(k, _)| k == "name")
            .and_then(|(_, v)| v.as_str()),
        Some("Lid")
    );
    kv.push(("shape".into(), json::loads(shape).unwrap()));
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

/// The forms a shape takes, and what each reads as: (the shape's JSON, its
/// solid, its offset's position and quaternion, whether an offset is given).
type Form = (&'static str, Solid, [f64; 3], [f64; 4], bool);

/// Every form: each type alone, each with its offset whole or in part,
/// whole numbers kept as written.
const FORMS: [Form; 5] = [
    (
        r#"{"type": "box", "size": [0.2, 0.012, 0.012]}"#,
        Solid::Box {
            size: [0.2, 0.012, 0.012],
        },
        [0.0; 3],
        [0.0, 0.0, 0.0, 1.0],
        false,
    ),
    (
        r#"{"type": "box", "size": [0.2, 0.012, 0.012], "offset": {"position": [0.1, 0, 0], "quaternion": [0, 0, 0.7071067811865476, 0.7071067811865476]}}"#,
        Solid::Box {
            size: [0.2, 0.012, 0.012],
        },
        [0.1, 0.0, 0.0],
        [0.0, 0.0, FRAC_1_SQRT_2, FRAC_1_SQRT_2],
        true,
    ),
    (
        r#"{"type": "cylinder", "radius": 0.006, "length": 0.2}"#,
        Solid::Cylinder {
            radius: 0.006,
            length: 0.2,
        },
        [0.0; 3],
        [0.0, 0.0, 0.0, 1.0],
        false,
    ),
    (
        r#"{"type": "cylinder", "radius": 0.006, "length": 0.2, "offset": {"quaternion": [0, 0.7071067811865476, 0, 0.7071067811865476]}}"#,
        Solid::Cylinder {
            radius: 0.006,
            length: 0.2,
        },
        [0.0; 3],
        [0.0, FRAC_1_SQRT_2, 0.0, FRAC_1_SQRT_2],
        true,
    ),
    (
        r#"{"type": "box", "size": [1, 2, 3], "offset": {"position": [0, 0, 1]}}"#,
        Solid::Box {
            size: [1.0, 2.0, 3.0],
        },
        [0.0, 0.0, 1.0],
        [0.0, 0.0, 0.0, 1.0],
        true,
    ),
];

/// Each form is read typed as given and nothing else of the scene moves;
/// it is written as given (its own JSON in the written body, key for key),
/// as `DISPLAY_SCENE_VERSION` (the one after `FORCE_SCENE_VERSION`), and the
/// written form reads back to itself.  Without it, and with it null, the
/// ladder is written as it was, under the display version.
#[test]
fn each_shape_is_read_written_and_raises_the_version() {
    assert_eq!(DISPLAY_SCENE_VERSION, FORCE_SCENE_VERSION + 1);
    assert_eq!(SHAPE_TYPES, ["box", "cylinder"]);
    let plain = read(&base()).unwrap();
    let plain_text = plain.old_json();
    assert!(plain.bodies.iter().all(|b| b.shape.is_none()));
    assert!(matches!(version(&plain_text), Some(Json::Int(v)) if v < DISPLAY_SCENE_VERSION));
    for (text, solid, position, quaternion, offset) in FORMS {
        let s = read(&with_shape(text)).unwrap();
        let sh = s.bodies[AT].shape.unwrap();
        assert_eq!(
            (sh.solid, sh.position, sh.quaternion, sh.offset),
            (solid, position, quaternion, offset),
            "{text}"
        );
        assert_eq!(sh.solid.name(), text.split('"').nth(3).unwrap());
        for (i, b) in s.bodies.iter().enumerate() {
            assert_eq!(b.shape.is_some(), i == AT);
            let mut b = b.clone();
            b.shape = None;
            assert_eq!(b, plain.bodies[i], "{text}: the rest of body {i}");
        }
        let written = s.old_json();
        assert_eq!(
            version(&written),
            Some(Json::Int(DISPLAY_SCENE_VERSION)),
            "{text}"
        );
        let w = json::loads(&written).unwrap();
        let Some(Json::Array(bodies)) = w.get("bodies") else {
            panic!("{text}: bodies")
        };
        let keys: Vec<&str> = match &bodies[AT] {
            Json::Object(kv) => kv.iter().map(|(k, _)| k.as_str()).collect(),
            _ => Vec::new(),
        };
        assert_eq!(keys.last(), Some(&"shape"), "{text}: written last");
        assert_eq!(
            bodies[AT].get("shape"),
            Some(&json::loads(text).unwrap()),
            "{text}: written as given"
        );
        let again = Scene::parse(&written, None).unwrap();
        assert_eq!(again.old_json(), written, "{text}: a fixed point");
    }
    let null = read(&with_shape("null")).unwrap();
    assert!(null.bodies[AT].shape.is_none());
    assert_eq!(null.old_json(), plain_text, "null is not given");
    println!(
        "{} forms read, written as given at version {DISPLAY_SCENE_VERSION}; null and none written as before",
        FORMS.len()
    );
}

/// The refusals, each (the shape's JSON, the field it is refused at after
/// `shape`, words of the refusal).
#[expect(
    clippy::too_many_lines,
    reason = "a table of cases, read down: split, its parts would only be joined again"
)]
fn refusals() -> Vec<(String, &'static str, String)> {
    let show = |x: f64| json::dumps(&Json::Float(x), &DumpOptions::compact());
    vec![
        (
            r#"{"type": "sphere", "radius": 0.01}"#.into(),
            ".type",
            "\"box\" or \"cylinder\"".into(),
        ),
        (r#"{"type": "cone"}"#.into(), ".type", "sphere".into()),
        (
            r#"{"size": [0.1, 0.1, 0.1]}"#.into(),
            ".type",
            "nothing".into(),
        ),
        (
            r#"{"type": null, "size": [0.1, 0.1, 0.1]}"#.into(),
            ".type",
            "null".into(),
        ),
        (r#"{"type": "box"}"#.into(), ".size", "three sides".into()),
        (
            r#"{"type": "box", "size": [0.1, 0.1]}"#.into(),
            ".size",
            "three sides".into(),
        ),
        (
            r#"{"type": "box", "size": null}"#.into(),
            ".size",
            "three sides".into(),
        ),
        (
            r#"{"type": "box", "size": [0.1, 0.1, 0.1], "radius": 0.1}"#.into(),
            ".radius",
            "a cylinder's".into(),
        ),
        (
            r#"{"type": "cylinder", "radius": 0.01}"#.into(),
            ".length",
            "a cylinder's length".into(),
        ),
        (
            r#"{"type": "cylinder", "length": 0.1}"#.into(),
            ".radius",
            "a cylinder's radius".into(),
        ),
        (
            r#"{"type": "cylinder", "radius": 0.01, "length": 0.1, "size": [1, 1, 1]}"#.into(),
            ".size",
            "a box's".into(),
        ),
        (
            r##"{"type": "box", "size": [0.1, 0.1, 0.1], "colour": "#123456"}"##.into(),
            ".colour",
            "one of shape's fields".into(),
        ),
        ("\"box\"".into(), "", "a shape".into()),
        (
            r#"{"type": "box", "size": [0, 0.1, 0.1]}"#.into(),
            ".size",
            DISPLAY_LENGTH.expected(),
        ),
        (
            format!(
                r#"{{"type": "box", "size": [0.1, {}, 0.1]}}"#,
                show(DISPLAY_LENGTH.hi * 10.0)
            ),
            ".size",
            DISPLAY_LENGTH.expected(),
        ),
        (
            r#"{"type": "cylinder", "radius": -0.01, "length": 0.1}"#.into(),
            ".radius",
            DISPLAY_LENGTH.expected(),
        ),
        (
            format!(
                r#"{{"type": "cylinder", "radius": 0.01, "length": {}}}"#,
                show(DISPLAY_LENGTH.lo / 10.0)
            ),
            ".length",
            DISPLAY_LENGTH.expected(),
        ),
        (
            r#"{"type": "cylinder", "radius": "1 cm", "length": 0.1}"#.into(),
            ".radius",
            "a number".into(),
        ),
        (
            r#"{"type": "box", "size": [0.1, 0.1, 0.1], "offset": null}"#.into(),
            ".offset",
            "an object".into(),
        ),
        (
            r#"{"type": "box", "size": [0.1, 0.1, 0.1], "offset": {"pos": [0, 0, 0]}}"#.into(),
            ".offset.pos",
            "one of shape's offset's fields".into(),
        ),
        (
            r#"{"type": "box", "size": [0.1, 0.1, 0.1], "offset": {"position": null}}"#.into(),
            ".offset.position",
            "three numbers".into(),
        ),
        (
            format!(
                r#"{{"type": "box", "size": [0.1, 0.1, 0.1], "offset": {{"position": [{}, 0, 0]}}}}"#,
                show(LENGTH.hi * 10.0)
            ),
            ".offset.position",
            LENGTH.expected(),
        ),
        (
            r#"{"type": "box", "size": [0.1, 0.1, 0.1], "offset": {"quaternion": [0, 0, 0, 0]}}"#
                .into(),
            ".offset.quaternion",
            QUATERNION.expected(),
        ),
        (
            r#"{"type": "box", "size": [0.1, 0.1, 0.1], "offset": {"quaternion": [0, 0, 1]}}"#
                .into(),
            ".offset.quaternion",
            "four numbers".into(),
        ),
    ]
}

/// Each refusal names its field under the lid's `shape`, with its words.
#[test]
fn each_shape_refusal_names_its_field() {
    let rs = refusals();
    for (shape, at, says) in &rs {
        let e = read(&with_shape(shape))
            .err()
            .unwrap_or_else(|| panic!("{shape}: read"));
        let want = format!("bodies[{AT}](Lid).shape{at}");
        let field = e.field.clone();
        let msg = e.to_string();
        assert!(
            field == want || field.starts_with(&format!("{want}[")),
            "{shape}: refused at {field}, not {want}: {msg}"
        );
        assert!(msg.contains(says.as_str()), "{shape}: {msg} (wants {says})");
    }
    println!("{} shapes refused, each by name", rs.len());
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

/// No committed `*.json` scene gives a shape but [`SHAPES_EXAMPLE`] (rung
/// AH.9), held by its own round trip below (so `looks.rs`'s ground-rule-2
/// guard, which holds the others' written forms under the display version
/// and the golden and smoke ones to their own bytes, covers the shape too), and
/// no file of the solver's, the outputs' or the start checks' crates names
/// the shape's types or its field (the start checks since attempt 2, its
/// verifier's note 4): what reads it is the viewer (its transport) and the
/// design check's WARN.
#[test]
fn no_committed_scene_gives_a_shape_and_no_solver_names_one() {
    let root = root();
    let (mut n, mut shaped) = (0, Vec::new());
    for dir in [
        "tests/golden",
        "tests/cases",
        "tests/design",
        "tests/fixtures/format",
        "docs/examples",
        "crates/scene/tests/fixtures",
    ] {
        for p in scenes_under(&root.join(dir)) {
            let text = std::fs::read_to_string(&p).unwrap();
            let Ok(s) = Scene::parse(&text, Some(p.clone())) else {
                continue;
            };
            if s.bodies.iter().any(|b| b.shape.is_some()) {
                shaped.push(p.strip_prefix(&root).unwrap_or(&p).to_path_buf());
            }
            n += 1;
        }
    }
    assert!(n > 100, "{n} scenes");
    assert_eq!(
        shaped,
        vec![PathBuf::from(SHAPES_EXAMPLE)],
        "the committed scenes that give a shape"
    );
    let mut files = 0;
    for dir in [
        "crates/tendon/src",
        "crates/output/src",
        "crates/monitors/src",
    ] {
        let mut stack = vec![root.join(dir)];
        while let Some(x) = stack.pop() {
            for e in std::fs::read_dir(&x).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    stack.push(p);
                } else if p.extension().is_some_and(|x| x == "rs") {
                    let text = std::fs::read_to_string(&p).unwrap();
                    for word in ["BodyShape", "Solid::", "SHAPE_TYPES", "\"shape\""] {
                        assert!(
                            !text.contains(word),
                            "{} names {word}: a solver, an output or a start check reads a body's shape",
                            p.display()
                        );
                    }
                    files += 1;
                }
            }
        }
    }
    println!(
        "{} of {n} committed scenes give no shape, {SHAPES_EXAMPLE} gives its own; {files} solver, \
         output and start-check files name none",
        n - 1
    );
}

/// [`SHAPES_EXAMPLE`], the one committed scene that gives a shape, by its
/// own round trip (as `looks.rs` holds every other): every body is drawn
/// from a shape and none names a mesh (the example's point: no mesh file),
/// the scene validates, its written form is at the display version and a
/// fixed point, and each body's shape reads back as given.  Rung AN.6: the
/// file is version 19 (`involve migrate` rewrote it), written back to its
/// own bytes by `Scene::to_json`; the display version is the old writer's
/// of its old written form (`common::old_form`).
#[test]
fn the_committed_shapes_example_is_written_at_the_display_version() {
    let p = root().join(SHAPES_EXAMPLE);
    let text = std::fs::read_to_string(&p).unwrap();
    let s = Scene::parse(&text, Some(p.clone())).unwrap();
    s.validate().unwrap();
    assert!(
        s.bodies
            .iter()
            .all(|b| b.shape.is_some() && b.mesh.is_none()),
        "{SHAPES_EXAMPLE}: every body a shape, none a mesh"
    );
    assert!(
        std::fs::read_dir(p.parent().unwrap())
            .unwrap()
            .flatten()
            .all(|e| e.path().extension().is_none_or(|x| x != "stl")),
        "{SHAPES_EXAMPLE}: its folder holds no mesh file"
    );
    let written = s.old_json();
    assert_eq!(
        version(&written),
        Some(Json::Int(DISPLAY_SCENE_VERSION)),
        "{SHAPES_EXAMPLE}: written at the display version"
    );
    assert_eq!(
        version(&text),
        Some(Json::Int(involve_scene::FORMAT_VERSION)),
        "{SHAPES_EXAMPLE}: says version 19 (rung AN.6; 1.27.0's said the display version)"
    );
    assert_eq!(
        s.to_json(),
        text,
        "{SHAPES_EXAMPLE}: written to its own bytes"
    );
    let again = Scene::parse(&written, None).unwrap();
    assert_eq!(again.old_json(), written, "{SHAPES_EXAMPLE}: a fixed point");
    for (a, b) in s.bodies.iter().zip(&again.bodies) {
        assert_eq!(a.shape, b.shape, "{SHAPES_EXAMPLE}: {}'s shape", a.name);
    }
    println!(
        "{SHAPES_EXAMPLE}: {} bodies, each a shape, written at version {DISPLAY_SCENE_VERSION}, a \
         fixed point",
        s.bodies.len()
    );
}

/// The display fixtures (`tests/design/display/*/scene.display`, AH.4's
/// five pairs and this rung's shape pair), the only committed scenes that
/// give display fields and so outside `looks.rs`'s `*.json` walk: each is
/// read, written and compared byte for byte with its file, which is
/// Involve's written form (ground rule 5), a fixed point (AH.4's verifier's
/// note 6).  Since rung AN.6 the files are version 19, `involve migrate`'s
/// form of them (the rewrite's second pass); the old writer is held on each
/// one's old form (`old_json`) at the display version, still a fixed point.
/// `INVOLVE_WRITE_FIXTURES=1` rewrites them in the written form.
#[test]
fn the_display_fixtures_are_the_writers_bytes() {
    let write = std::env::var_os("INVOLVE_WRITE_FIXTURES").is_some();
    let dir = root().join("tests/design/display");
    let mut n = 0;
    let mut cases: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap()
        .flatten()
        .map(|e| e.path().join("scene.display"))
        .filter(|p| p.is_file())
        .collect();
    cases.sort();
    for p in cases {
        let text = std::fs::read_to_string(&p).unwrap();
        let s = Scene::parse(&text, Some(p.clone())).unwrap();
        s.validate().unwrap();
        let current = s.to_json();
        if write && current != text {
            std::fs::write(&p, &current).unwrap();
        }
        assert_eq!(
            std::fs::read_to_string(&p).unwrap(),
            current,
            "{}: not the writer's bytes (INVOLVE_WRITE_FIXTURES=1 cargo test -p involve-scene \
             --test shapes the_display_fixtures_are_the_writers_bytes)",
            p.display()
        );
        assert_eq!(
            version(&current),
            Some(Json::Int(involve_scene::FORMAT_VERSION)),
            "{}",
            p.display()
        );
        let written = s.old_json();
        assert_eq!(
            version(&written),
            Some(Json::Int(DISPLAY_SCENE_VERSION)),
            "{}",
            p.display()
        );
        assert_eq!(Scene::parse(&written, None).unwrap().old_json(), written);
        n += 1;
    }
    assert_eq!(n, 2 * 6, "the six pairs");
    println!("{n} display fixtures read and written to their own bytes");
}

/// The inputs this rung seeds `fuzz/corpus/scene_json` with: each form as
/// given and as Involve writes it, and each refusal; each (what it is, its
/// text, whether it is the written form).  Rung AN.6: the lid's ladder is
/// version 19, so each input is version 19's text, and Involve writes it
/// as version 19 (`Scene::to_json`); the corpus's seeds of them are
/// 1.27.0's, in the old layout, as given and as the old writer wrote them
/// (the display version).
fn corpus_inputs() -> Vec<(String, String, bool)> {
    let text = |d: &Json| json::dumps(d, &DumpOptions::scene());
    let mut out = Vec::new();
    for (shape, ..) in FORMS {
        let d = with_shape(shape);
        out.push((format!("{shape} as given"), text(&d), false));
        out.push((
            format!("{shape} as written"),
            read(&d).unwrap().to_json(),
            true,
        ));
    }
    for (shape, at, _) in refusals() {
        out.push((
            format!("{shape} refused at {at}"),
            text(&with_shape(&shape)),
            false,
        ));
    }
    out
}

/// The scene reader's fuzz corpus holds every input of [`corpus_inputs`]
/// (so the shape is fuzzed from scenes that give it), and each holds the
/// target's property: it reads or is refused, never panics, and a scene the
/// rules take is written to text that reads back to itself
/// (`fuzz/fuzz_targets/scene_json.rs`, `Scene::to_json`).
/// `INVOLVE_WRITE_CORPUS=1` writes the missing ones.  Rung AN.6: an input
/// is held seeded when its text is a corpus file, or a seed reads as it
/// does (`common::in_corpus`): one the rules take whose lid has the same
/// shape (stating the display version, for the written form), or one
/// refused at the same field with the same expected words.
#[test]
fn the_fuzz_corpus_holds_every_shape() {
    let write = std::env::var_os("INVOLVE_WRITE_CORPUS").is_some();
    let inputs = corpus_inputs();
    let (mut valid, mut refused, mut by_read) = (0, 0, 0);
    let mut missing = Vec::new();
    for (what, text, as_written) in &inputs {
        let r = Scene::parse(text, None).and_then(|s| s.validate().map(|()| s));
        let seeded = |seed: &common::SeedRead| match (&r, seed) {
            (Ok(s), Ok(x)) => {
                x.bodies.get(AT).is_some_and(|b| {
                    b.name == "Lid" && b.shape.is_some() && b.shape == s.bodies[AT].shape
                }) && (!as_written || x.read_version == DISPLAY_SCENE_VERSION)
            }
            (Err(e), Err((f, x))) => *f == e.field && *x == e.expected,
            _ => false,
        };
        let exact = common::scene_json_corpus()
            .join(common::corpus_name(text))
            .is_file();
        match common::in_corpus(text, write, seeded) {
            Ok(()) => by_read += usize::from(!exact),
            Err(why) => missing.push(format!("{what}: {why}")),
        }
        match r {
            Ok(s) => {
                let w = s.to_json();
                assert_eq!(Scene::parse(&w, None).unwrap().to_json(), w, "{what}");
                valid += 1;
            }
            Err(_) => refused += 1,
        }
    }
    assert!(missing.is_empty(), "{}", missing.join("\n"));
    println!(
        "{} corpus inputs for the shape: {valid} read, {refused} refused ({by_read} seeded by a \
         seed of the old layout that reads as it does)",
        inputs.len()
    );
    assert_eq!(valid, 2 * FORMS.len(), "each form as given and as written");
    assert_eq!(refused, refusals().len());
}
