//! The real spring's drawn form (rung AN.9, 2.0.0's item 4): a spring's
//! `form` (`helical`, `spiral`, `leaf`, `strut`) and the sizes only a form
//! reads (`length`, `width`, `rod`), in version 19's layout.
//!
//! - each form reads where it is drawn, as given, and is written back as
//!   given (the version-19 writer keeps the document);
//! - each misuse is refused by name at its version-19 path (the legacy
//!   layout's twin is `validate.rs`'s `a_springs_form_is_refused_by_name`);
//! - every text here is a seed of the scene reader's fuzz corpus
//!   (`INVOLVE_WRITE_CORPUS=1` writes a missing one), so the fuzzer starts
//!   from a scene of each form and from each refusal.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test crate: a failed test is a panic"
)]

mod common;

use involve_scene::json::{self, DumpOptions, Json};
use involve_scene::tendons::SpringForm;
use involve_scene::{FORMAT_VERSION, Scene};

/// A version-19 scene with no cord: a lid on a hinge, a carriage on a
/// slide, a spring between the carriage and the world and two joint
/// springs, a torsion spring on the lid and a pure damper on the carriage.
/// Each case below sets fields on one of the three springs.
fn base() -> Json {
    json::loads(&format!(
        r#"{{"involve_scene": {FORMAT_VERSION},
 "bodies": [
  {{"name": "Frame", "kind": "fixed"}},
  {{"name": "Lid", "kind": "hinge", "position": [0.1, 0, 0], "axis": [0, 0, 1], "mass": 0.1,
   "com": [0.05, 0, 0], "shape": {{"type": "box", "size": [0.1, 0.02, 0.005]}}}},
  {{"name": "Carriage", "kind": "slide", "position": [0.2, 0, 0], "axis": [1, 0, 0],
   "mass": 0.1, "shape": {{"type": "box", "size": [0.03, 0.03, 0.03]}}}}
 ],
 "springs": [
  {{"name": "pull", "body_a": "Carriage", "point_a": [0, 0, 0], "point_b": [0.3, 0, 0],
   "stiffness": 10}},
  {{"name": "torsion", "joint": "Lid", "stiffness": 0.2, "rest": 0.5}},
  {{"name": "damper", "joint": "Carriage", "stiffness": 0, "damping": 0.5}}
 ],
 "scenario": {{"gravity": [0, 0, -9.81], "duration": 0.1, "output_rate": 100}},
 "solver": {{"step": 0.001}}
}}"#
    ))
    .unwrap()
}

/// [`base`] with `kv` (keys and JSON texts) set on spring `i`, as text.
fn with(i: usize, kv: &[(&str, &str)]) -> String {
    let mut d = base();
    let Some(Json::Array(springs)) = (match &mut d {
        Json::Object(o) => o.iter_mut().find(|(k, _)| k == "springs").map(|(_, v)| v),
        _ => None,
    }) else {
        panic!("the springs")
    };
    let Json::Object(o) = &mut springs[i] else {
        panic!("a spring")
    };
    for (k, v) in kv {
        o.retain(|(x, _)| x != k);
        o.push(((*k).to_string(), json::loads(v).unwrap()));
    }
    json::dumps(&d, &DumpOptions::scene())
}

/// Fields set on a spring: each key and its JSON text.
type Fields = &'static [(&'static str, &'static str)];

/// Each form, on the spring it is drawn on, and what it reads as.
const READ: [(usize, Fields, Option<SpringForm>); 8] = [
    (
        1,
        &[
            ("form", "\"helical\""),
            ("diameter", "0.01"),
            ("wire_diameter", "0.001"),
            ("turns", "4"),
            ("length", "0.012"),
        ],
        Some(SpringForm::Helical),
    ),
    (
        1,
        &[
            ("form", "\"spiral\""),
            ("diameter", "0.04"),
            ("wire_diameter", "0.001"),
            ("turns", "5"),
        ],
        Some(SpringForm::Spiral),
    ),
    (
        1,
        &[
            ("form", "\"leaf\""),
            ("length", "0.03"),
            ("width", "0.004"),
            ("wire_diameter", "0.0005"),
        ],
        Some(SpringForm::Leaf),
    ),
    (
        1,
        &[
            ("form", "\"strut\""),
            ("diameter", "0.02"),
            ("rod", "0.008"),
            ("length", "0.06"),
        ],
        Some(SpringForm::Strut),
    ),
    (
        2,
        &[("diameter", "0.02"), ("rod", "0.008"), ("length", "0.06")],
        None,
    ),
    (
        0,
        &[
            ("form", "\"leaf\""),
            ("width", "0.005"),
            ("wire_diameter", "0.0005"),
        ],
        Some(SpringForm::Leaf),
    ),
    (
        0,
        &[
            ("form", "\"strut\""),
            ("diameter", "0.02"),
            ("rod", "0.008"),
            ("length", "0.1"),
        ],
        Some(SpringForm::Strut),
    ),
    (
        0,
        &[("form", "\"helical\""), ("diameter", "0.01")],
        Some(SpringForm::Helical),
    ),
];

/// Stands for [`involve_scene::validate::DISPLAY_LENGTH`]'s words in
/// [`REFUSED`] (derived, not transcribed).
const DISPLAY_LENGTH_WORDS: &str = "DISPLAY_LENGTH";

/// Each misuse, the field it is refused at and the words it says.
const REFUSED: [(usize, Fields, &str, &str); 8] = [
    (
        1,
        &[("form", "\"coil\"")],
        "springs[1](torsion).form",
        "one of \"helical\", \"spiral\", \"leaf\", \"strut\"",
    ),
    (
        0,
        &[("form", "\"spiral\"")],
        "springs[0](pull).form",
        "a spiral on a joint spring only",
    ),
    (
        2,
        &[("form", "\"leaf\"")],
        "springs[2](damper).form",
        "a pure damper (stiffness 0) is drawn as a damper",
    ),
    (
        0,
        &[("length", "0.05")],
        "springs[0](pull).length",
        "no length here",
    ),
    (
        1,
        &[("width", "0.004")],
        "springs[1](torsion).width",
        "no width here",
    ),
    (
        1,
        &[("form", "\"spiral\""), ("rod", "0.004")],
        "springs[1](torsion).rod",
        "no rod here",
    ),
    (
        1,
        &[("length", "2000")],
        "springs[1](torsion).length",
        DISPLAY_LENGTH_WORDS,
    ),
    (
        2,
        &[("diameter", "0.02"), ("rod", "0.02")],
        "springs[2](damper).rod",
        "a rod's diameter under the barrel's `diameter`",
    ),
];

/// The spring `i` of `s` as read: its form's fields.
fn shape(s: &Scene, i: usize) -> involve_scene::tendons::SpringShape {
    let t = s.tendons.as_ref().unwrap();
    t.joint_springs
        .iter()
        .find(|x| x.index == i)
        .map_or_else(|| t.springs[0].shape.clone(), |x| x.shape.clone())
}

#[test]
fn each_form_reads_in_version_19_and_is_written_as_given() {
    let s = Scene::parse(&json::dumps(&base(), &DumpOptions::scene()), None).unwrap();
    s.validate().unwrap();
    for i in 0..3 {
        assert_eq!(
            shape(&s, i),
            involve_scene::tendons::SpringShape::default(),
            "spring {i}: no form given"
        );
    }
    for (i, kv, form) in READ {
        let t = with(i, kv);
        let s = Scene::parse(&t, None).unwrap_or_else(|e| panic!("{kv:?}: {e}"));
        s.validate().unwrap_or_else(|e| panic!("{kv:?}: {e}"));
        assert_eq!(s.read_version, FORMAT_VERSION);
        let x = shape(&s, i);
        let given = |k: &str| {
            kv.iter()
                .find(|(y, _)| *y == k)
                .map(|(_, v)| v.parse::<f64>().unwrap())
        };
        assert_eq!(x.form, form, "{kv:?}");
        assert_eq!(
            (x.length, x.width, x.rod),
            (given("length"), given("width"), given("rod")),
            "{kv:?}"
        );
        // written with the reader's defaults filled in (a body's material and pose), the form's
        // fields as given, and read back to the same bytes and the same form
        let w = s.to_json();
        let back = Scene::parse(&w, None).unwrap();
        assert_eq!(back.to_json(), w, "{kv:?}");
        assert_eq!(shape(&back, i), x, "{kv:?}: written as given");
    }
}

#[test]
fn each_misuse_is_refused_by_name_in_version_19() {
    for (i, kv, field, says) in REFUSED {
        let bound = involve_scene::validate::DISPLAY_LENGTH.expected();
        let says = if says == DISPLAY_LENGTH_WORDS {
            bound.as_str()
        } else {
            says
        };
        let t = with(i, kv);
        let e = match Scene::parse(&t, None) {
            Err(e) => e,
            Ok(s) => s.validate().expect_err("refused"),
        };
        assert_eq!(e.field, field, "{kv:?}: {e}");
        assert!(
            e.to_string().contains(says),
            "{kv:?}: {e} does not say {says:?}"
        );
    }
}

/// Every text of [`READ`] and [`REFUSED`] is a seed of the scene reader's
/// fuzz corpus, byte for byte.
#[test]
fn each_form_and_misuse_is_in_the_corpus() {
    let write = std::env::var_os("INVOLVE_WRITE_CORPUS").is_some();
    let texts: Vec<String> = READ
        .iter()
        .map(|(i, kv, _)| with(*i, kv))
        .chain(REFUSED.iter().map(|(i, kv, _, _)| with(*i, kv)))
        .collect();
    let missing: Vec<String> = texts
        .iter()
        .filter_map(|t| common::in_corpus(t, write, |_| false).err())
        .collect();
    assert!(missing.is_empty(), "{}", missing.join("\n"));
    println!("{} seeds of the springs' forms in the corpus", texts.len());
}
