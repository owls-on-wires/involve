//! Sizes from the scene (rung AN.10, 2.0.0's item 4), in version 19's
//! layout: a slot's drawn `length`, a contact's and a law's mark `size`, a
//! damper's barrel `length`, and a coupling's `kind`, its gears' plane (`z`
//! or `point`) and a rack's or a worm's `length`.
//!
//! - each field reads where it is drawn, as given, and is written back as
//!   given (the version-19 writer keeps the document);
//! - each misuse is refused by name at its version-19 path;
//! - every text here is a seed of the scene reader's fuzz corpus
//!   (`INVOLVE_WRITE_CORPUS=1` writes a missing one), so the fuzzer starts
//!   from a scene of each field and from each refusal.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test crate: a failed test is a panic"
)]

mod common;

use involve_scene::json::{self, DumpOptions, Json};
use involve_scene::tendons::{CouplingKind, CouplingPlace, Looks};
use involve_scene::{FORMAT_VERSION, Scene};

/// A version-19 scene with no cord and one element of each kind this rung
/// sizes: a gear pair (`mesh`, the pinion to the wheel), a worm on the
/// wheel (`worm`, its axis across the wheel's), a rack on the pinion
/// (`rack`), a slot (the rack's origin on the wheel's line), a law (the
/// pinion lifting a follower), a damper and a bumper on the follower, and a
/// contact (a pin in a bore, `contact_pin_slot`'s pair).  Each case below
/// sets fields on one of them.
fn base() -> Json {
    json::loads(&format!(
        r#"{{"involve_scene": {FORMAT_VERSION},
 "bodies": [
  {{"name": "Frame", "kind": "fixed"}},
  {{"name": "Pinion", "kind": "hinge", "position": [0, 0, 0], "axis": [0, 0, 1], "mass": 0.01}},
  {{"name": "Wheel", "kind": "hinge", "position": [0.05, 0, 0], "axis": [0, 0, 1],
   "mass": 0.03}},
  {{"name": "Worm", "kind": "hinge", "position": [0.05, 0.04, 0], "axis": [1, 0, 0],
   "mass": 0.01}},
  {{"name": "Rack", "kind": "slide", "position": [0, 0.02, 0], "axis": [1, 0, 0],
   "mass": 0.02}},
  {{"name": "Follower", "kind": "slide", "position": [0, -0.05, 0], "axis": [0, 1, 0],
   "mass": 0.02}},
  {{"name": "Pin", "kind": "slide", "position": [0, 0, 0.1], "axis": [1, 0, 0], "mass": 0.01,
   "guides": [{{"kind": "cylinder", "name": "pin", "point": [0, 0, 0], "axis": [0, 0, 1],
    "radius": 0.0025, "z0": -0.003, "z1": 0.003}}]}},
  {{"name": "Eye", "kind": "slide", "position": [-0.0005, 0, 0.1], "axis": [1, 0, 0],
   "mass": 0.005,
   "guides": [{{"kind": "bore", "name": "slot", "point": [0, 0, 0], "axis": [0, 0, 1],
    "radius": 0.003, "z0": -0.003, "z1": 0.003}}]}}
 ],
 "couplings": [
  {{"name": "mesh", "body_a": "Pinion", "body_b": "Wheel", "ratio": -0.5}},
  {{"name": "worm", "body_a": "Worm", "body_b": "Wheel", "ratio": 0.05}},
  {{"name": "rack", "body_a": "Pinion", "body_b": "Rack", "pitch_radius_a": 0.02}}
 ],
 "slots": [
  {{"name": "guide", "body_a": "Rack", "point_a": [0, 0, 0], "body_b": "Wheel",
   "line_point": [-0.05, 0.02, 0], "line_dir": [1, 0, 0], "axis": [0, 0, 1]}}
 ],
 "laws": [
  {{"name": "lift", "body_a": "Pinion", "body_b": "Follower", "sense": ">=",
   "profile": [[0, 0], [1, 0.01]], "point": [0, 0, 0]}}
 ],
 "forces": [
  {{"name": "air", "kind": "damper", "body_a": "Follower", "point_a": [0, 0, 0],
   "point_b": [0, -0.1, 0], "damping": 0.5}},
  {{"name": "pad", "kind": "bumper", "body_a": "Follower", "point_a": [0, 0, 0],
   "point_b": [0, -0.2, 0], "stiffness": 100}}
 ],
 "contacts": [
  {{"name": "touch", "body_a": "Pin", "guide_a": "pin", "body_b": "Eye", "guide_b": "slot"}}
 ],
 "scenario": {{"gravity": [0, 0, -9.81], "duration": 0.1, "output_rate": 100}},
 "solver": {{"step": 0.001}},
 "mesh_deflection": 1e-06
}}"#
    ))
    .unwrap()
}

/// [`base`] with `kv` (keys and JSON texts) set on entry `i` of `list`, as
/// text.
fn with(list: &str, i: usize, kv: &[(&str, &str)]) -> String {
    let mut d = base();
    let Some(Json::Array(items)) = (match &mut d {
        Json::Object(o) => o.iter_mut().find(|(k, _)| k == list).map(|(_, v)| v),
        _ => None,
    }) else {
        panic!("{list}")
    };
    let Json::Object(o) = &mut items[i] else {
        panic!("an entry of {list}")
    };
    for (k, v) in kv {
        o.retain(|(x, _)| x != k);
        o.push(((*k).to_string(), json::loads(v).unwrap()));
    }
    json::dumps(&d, &DumpOptions::scene())
}

/// Fields set on an entry: each key and its JSON text.
type Fields = &'static [(&'static str, &'static str)];

/// Each case that reads: the list, the entry, its fields.
const READ: [(&str, usize, Fields); 9] = [
    ("couplings", 0, &[("kind", "\"gear\""), ("z", "0.01")]),
    (
        "couplings",
        0,
        &[("kind", "\"belt\""), ("point", "[0.01, 0, 0.005]")],
    ),
    (
        "couplings",
        1,
        &[("kind", "\"worm\""), ("length", "0.03"), ("z", "-0.004")],
    ),
    ("couplings", 1, &[("kind", "\"bevel\"")]),
    (
        "couplings",
        2,
        &[("kind", "\"rack\""), ("length", "0.1"), ("z", "-0.002")],
    ),
    ("slots", 0, &[("length", "0.06")]),
    ("contacts", 0, &[("size", "0.004")]),
    ("laws", 0, &[("size", "0.003")]),
    ("forces", 0, &[("length", "0.05")]),
];

/// Stand for the validator's bounds' words in [`REFUSED`] (derived, not
/// transcribed).
const DISPLAY_LENGTH_WORDS: &str = "DISPLAY_LENGTH";
const LENGTH_WORDS: &str = "LENGTH";

/// Each misuse: the list, the entry, its fields, the field it is refused
/// at and the words it says.
const REFUSED: [(&str, usize, Fields, &str, &str); 11] = [
    (
        "couplings",
        0,
        &[("kind", "\"spur\"")],
        "couplings[0](mesh).kind",
        "one of \"gear\", \"rack\", \"worm\", \"bevel\", \"belt\"",
    ),
    (
        "couplings",
        0,
        &[("kind", "\"rack\"")],
        "couplings[0](mesh).kind",
        "a rack on a hinge and a slide",
    ),
    (
        "couplings",
        2,
        &[("kind", "\"gear\"")],
        "couplings[2](rack).kind",
        "\"rack\" on a hinge and a slide",
    ),
    (
        "couplings",
        0,
        &[("length", "0.05")],
        "couplings[0](mesh).length",
        "a length on a rack (its line) or a worm",
    ),
    (
        "couplings",
        0,
        &[("z", "0.01"), ("point", "[0, 0, 0.01]")],
        "couplings[0](mesh).point",
        "by `z` or by `point`, not both",
    ),
    (
        "couplings",
        0,
        &[("z", "1e9")],
        "couplings[0](mesh).z",
        LENGTH_WORDS,
    ),
    (
        "forces",
        1,
        &[("length", "0.05")],
        "forces[1](pad).length",
        "no length on a bumper",
    ),
    (
        "slots",
        0,
        &[("length", "0")],
        "slots[0](guide).length",
        DISPLAY_LENGTH_WORDS,
    ),
    (
        "contacts",
        0,
        &[("size", "-0.004")],
        "contacts[0](touch).size",
        DISPLAY_LENGTH_WORDS,
    ),
    (
        "laws",
        0,
        &[("size", "5000")],
        "laws[0](lift).size",
        DISPLAY_LENGTH_WORDS,
    ),
    (
        "forces",
        0,
        &[("length", "1e9")],
        "forces[0](air).length",
        DISPLAY_LENGTH_WORDS,
    ),
];

/// What entry `i` of `list` reads as: its looks and, a coupling's, its
/// place.
fn drawn(s: &Scene, list: &str, i: usize) -> (Looks, CouplingPlace) {
    let t = s.tendons.as_ref().unwrap();
    let none = CouplingPlace::default();
    match list {
        "couplings" => (t.couplings[i].looks.clone(), t.couplings[i].place.clone()),
        "slots" => (t.slots[i].looks.clone(), none),
        "laws" => (t.law_looks[i].clone(), none),
        "forces" => (t.forces[i].looks.clone(), none),
        _ => (s.scenario.contacts[i].looks.clone(), none),
    }
}

#[test]
fn each_size_reads_in_version_19_and_is_written_as_given() {
    let s = Scene::parse(&json::dumps(&base(), &DumpOptions::scene()), None).unwrap();
    s.validate().unwrap();
    for (list, i, _) in READ {
        let (l, p) = drawn(&s, list, i);
        assert_eq!((l.length, l.size), (None, None), "{list}[{i}]: none given");
        assert_eq!(p, CouplingPlace::default(), "{list}[{i}]: none given");
    }
    for (list, i, kv) in READ {
        let t = with(list, i, kv);
        let s = Scene::parse(&t, None).unwrap_or_else(|e| panic!("{kv:?}: {e}"));
        s.validate().unwrap_or_else(|e| panic!("{kv:?}: {e}"));
        assert_eq!(s.read_version, FORMAT_VERSION);
        let given = |k: &str| {
            kv.iter()
                .find(|(y, _)| *y == k)
                .map(|(_, v)| json::loads(v).unwrap())
        };
        let num = |k: &str| given(k).and_then(|v| v.as_f64());
        let (looks, place) = drawn(&s, list, i);
        assert_eq!(
            (looks.length, looks.size),
            (num("length"), num("size")),
            "{kv:?}"
        );
        let kind = given("kind").map(|k| match k.as_str() {
            Some("gear") => CouplingKind::Gear,
            Some("rack") => CouplingKind::Rack,
            Some("worm") => CouplingKind::Worm,
            Some("bevel") => CouplingKind::Bevel,
            _ => CouplingKind::Belt,
        });
        let point = given("point").map(|v| {
            let Json::Array(a) = v else { panic!("{kv:?}") };
            [0, 1, 2].map(|k| a[k].as_f64().unwrap())
        });
        assert_eq!(
            place,
            CouplingPlace {
                kind,
                z: num("z"),
                point
            },
            "{kv:?}"
        );
        if let Some(k) = kind {
            assert_eq!(given("kind").unwrap().as_str(), Some(k.name()), "{kv:?}");
        }
        // written with the reader's defaults filled in, the fields as given, and read back to
        // the same bytes and the same drawing
        let written = s.to_json();
        let back = Scene::parse(&written, None).unwrap();
        assert_eq!(back.to_json(), written, "{kv:?}");
        assert_eq!(
            drawn(&back, list, i),
            (looks, place),
            "{kv:?}: written as given"
        );
    }
}

#[test]
fn each_misuse_is_refused_by_name_in_version_19() {
    for (list, i, kv, field, says) in REFUSED {
        let display = involve_scene::validate::DISPLAY_LENGTH.expected();
        let length = involve_scene::validate::LENGTH.expected();
        let says = match says {
            DISPLAY_LENGTH_WORDS => display.as_str(),
            LENGTH_WORDS => length.as_str(),
            s => s,
        };
        let t = with(list, i, kv);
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
fn each_size_and_misuse_is_in_the_corpus() {
    let write = std::env::var_os("INVOLVE_WRITE_CORPUS").is_some();
    let texts: Vec<String> = READ
        .iter()
        .map(|(l, i, kv)| with(l, *i, kv))
        .chain(REFUSED.iter().map(|(l, i, kv, _, _)| with(l, *i, kv)))
        .collect();
    let missing: Vec<String> = texts
        .iter()
        .filter_map(|t| common::in_corpus(t, write, |_| false).err())
        .collect();
    assert!(missing.is_empty(), "{}", missing.join("\n"));
    println!("{} seeds of the scene's sizes in the corpus", texts.len());
}
