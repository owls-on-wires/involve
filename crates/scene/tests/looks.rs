//! The display fields (rung AH.3, 1.23.0, goal-v1.23.0's item 2, the
//! owner's rulings Q2, Q4, Q6 and Q7 of 2026-12-10): how a scene says a
//! part is drawn, flat on each element, read by no solver, check or output.
//!
//! - each field is read typed into its element's `looks`, written back as
//!   given, and raises the version written to `DISPLAY_SCENE_VERSION`
//!   (the one after goal-v1.22.0's newest, `FORCE_SCENE_VERSION`), and the
//!   written form reads back as a fixed point;
//! - each is refused by name: past `DISPLAY_LENGTH` or `TEETH` (their
//!   bounds' words), not a number, null, on an element of a kind that does
//!   not draw it;
//! - every committed scene, none of which gives one, is written as it was:
//!   no `looks` set, its version under the display version, a fixed point,
//!   and the written forms Involve wrote (the golden runs, the smoke
//!   subset) their own bytes;
//! - no file under `crates/tendon/src` or `crates/output/src` names `looks`
//!   or `Looks`, so no solver or output reads one.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    clippy::many_single_char_names,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers); \
              s, t, c, l, w, p and n are a scene, its tendons, a case, its looks, which element, a path and a count"
)]

use std::path::{Path, PathBuf};

use involve_scene::json::{self, DumpOptions, Json};
use involve_scene::tendons::Looks;
use involve_scene::validate::{DISPLAY_LENGTH, PITCH_RADIUS, TEETH};
use involve_scene::{DISPLAY_SCENE_VERSION, FORCE_SCENE_VERSION, Scene};

/// The repository's root.
fn root() -> PathBuf {
    involve_testkit::repo_root()
}

/// A scene of the repository, parsed as JSON (`rel` from the root).
fn doc(rel: &str) -> Json {
    let p = root().join(rel);
    let text = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    json::loads(&text).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// The value at `path` in `d` (object keys, or list indices as numbers).
fn at<'a>(d: &'a mut Json, path: &[&str]) -> &'a mut Json {
    let mut v = d;
    for k in path {
        v = match v {
            Json::Object(kv) => {
                &mut kv
                    .iter_mut()
                    .find(|(x, _)| x == k)
                    .unwrap_or_else(|| panic!("no key {k}"))
                    .1
            }
            Json::Array(a) => &mut a[k.parse::<usize>().unwrap()],
            _ => panic!("{k}: not a list or an object"),
        };
    }
    v
}

/// `d` with `key` set to the JSON text `value` on the object at `path`.
fn with(d: &Json, path: &[&str], key: &str, value: &str) -> Json {
    let mut d = d.clone();
    let Json::Object(kv) = at(&mut d, path) else {
        panic!("{path:?}: not an object")
    };
    let v = json::loads(value).unwrap();
    match kv.iter_mut().find(|(k, _)| k == key) {
        Some((_, x)) => *x = v,
        None => kv.push((key.to_string(), v)),
    }
    d
}

/// `d` read and held to the input rules (a ladder's or a fixture's meshes
/// are not loaded: the rules this file holds need none).
fn read(d: &Json) -> Result<Scene, involve_scene::SceneError> {
    let s = Scene::parse(&json::dumps(d, &DumpOptions::scene()), None)?;
    s.validate()?;
    Ok(s)
}

/// Where an element is in a scene, to find its `looks`.
#[derive(Clone, Copy, Debug)]
enum Which {
    Coupling(usize),
    Cable(usize),
    Node(usize, usize),
    Joint(usize),
    Pin(usize),
    Slot(usize),
    Force(usize),
    Stop(usize),
    Contact(usize),
}

/// The `looks` of the element `w` of `s`.
fn looks(s: &Scene, w: Which) -> &Looks {
    let t = || s.tendons.as_ref().unwrap();
    match w {
        Which::Coupling(i) => &t().couplings[i].looks,
        Which::Cable(i) => &t().cables[i].looks,
        Which::Node(i, k) => &t().cables[i].nodes[k].looks,
        Which::Joint(i) => &t().joints[i].looks,
        Which::Pin(i) => &t().pins[i].looks,
        Which::Slot(i) => &t().slots[i].looks,
        Which::Force(i) => &t().forces[i].looks,
        Which::Stop(i) => &s.scenario.stops[i].looks,
        Which::Contact(i) => &s.scenario.contacts[i].looks,
    }
}

/// A field of `l` by its key, as JSON text (`None`: not given).
fn field(l: &Looks, key: &str) -> Option<String> {
    let n = |x: Option<f64>| x.map(|v| json::dumps(&Json::Float(v), &DumpOptions::compact()));
    match key {
        "color" => l.color.as_ref().map(|c| format!("{c:?}")),
        "width" => n(l.width),
        "length" => n(l.length),
        "diameter" => n(l.diameter),
        "depth" => n(l.depth),
        "size" => n(l.size),
        "face_width" => n(l.face_width),
        "teeth_a" => l.teeth_a.map(|x| x.to_string()),
        "teeth_b" => l.teeth_b.map(|x| x.to_string()),
        "pitch_radius_a" => n(l.pitch_radius_a),
        "pitch_radius_b" => n(l.pitch_radius_b),
        _ => panic!("{key}: not a display field"),
    }
}

/// Whether any field of `l` is given.
fn any(l: &Looks) -> bool {
    *l != Looks::default()
}

/// One display field given on one element: the scene (from the root), the
/// element's path in it, where its `looks` is, the field and a value.
struct Case {
    scene: &'static str,
    path: &'static [&'static str],
    which: Which,
    key: &'static str,
    value: &'static str,
}

const TRAIN: &str = "tests/ladders/coupling_train/scene.json";
const BELT: &str = "crates/scene/tests/fixtures/belt_scene.json";
const LOOP: &str = "crates/scene/tests/fixtures/loop_scene.json";
const SCREW: &str = "tests/ladders/screw_lift/scene.json";
const STOP: &str = "crates/scene/tests/fixtures/stop_scene.json";
const FORCES: &str = "crates/scene/tests/fixtures/forces_scene.json";
const LATCH: &str = "tests/ladders/contact_latch/scene.json";
const RACK: &str = "tests/ladders/coupling_worm/scene.json";

/// Every display field, once each, on a scene of the repository that has
/// the element (the belt fixture's second cord: an `end`, a `wrap`, a `via`
/// and a `drum`, checked below; its first, the belt, gives the cord's
/// `width`).
const CASES: &[Case] = &[
    Case {
        scene: TRAIN,
        path: &["tendons", "couplings", "0"],
        which: Which::Coupling(0),
        key: "face_width",
        value: "0.004",
    },
    Case {
        scene: TRAIN,
        path: &["tendons", "couplings", "0"],
        which: Which::Coupling(0),
        key: "teeth_a",
        value: "36",
    },
    Case {
        scene: TRAIN,
        path: &["tendons", "couplings", "0"],
        which: Which::Coupling(0),
        key: "teeth_b",
        value: "18",
    },
    Case {
        scene: TRAIN,
        path: &["tendons", "couplings", "0"],
        which: Which::Coupling(0),
        key: "color",
        value: "\"#aa5500\"",
    },
    // beside the typed ratio 0.5 (the owner's ruling Q2 (a))
    Case {
        scene: TRAIN,
        path: &["tendons", "couplings", "0"],
        which: Which::Coupling(0),
        key: "pitch_radius_a",
        value: "0.02",
    },
    Case {
        scene: TRAIN,
        path: &["tendons", "couplings", "0"],
        which: Which::Coupling(0),
        key: "pitch_radius_b",
        value: "0.01",
    },
    Case {
        scene: BELT,
        path: &["tendons", "cables", "0"],
        which: Which::Cable(0),
        key: "width",
        value: "0.006",
    },
    Case {
        scene: BELT,
        path: &["tendons", "cables", "1", "nodes", "1"],
        which: Which::Node(1, 1),
        key: "width",
        value: "0.008",
    },
    Case {
        scene: BELT,
        path: &["tendons", "cables", "1", "nodes", "1"],
        which: Which::Node(1, 1),
        key: "color",
        value: "\"#778899\"",
    },
    Case {
        scene: BELT,
        path: &["tendons", "cables", "1", "nodes", "3"],
        which: Which::Node(1, 3),
        key: "length",
        value: "0.03",
    },
    Case {
        scene: BELT,
        path: &["tendons", "cables", "1", "nodes", "3"],
        which: Which::Node(1, 3),
        key: "color",
        value: "\"#445566\"",
    },
    Case {
        scene: LOOP,
        path: &["tendons", "pins", "0"],
        which: Which::Pin(0),
        key: "diameter",
        value: "0.004",
    },
    Case {
        scene: LOOP,
        path: &["tendons", "slots", "0"],
        which: Which::Slot(0),
        key: "diameter",
        value: "0.003",
    },
    Case {
        scene: SCREW,
        path: &["tendons", "joints", "0"],
        which: Which::Joint(0),
        key: "diameter",
        value: "0.01",
    },
    Case {
        scene: STOP,
        path: &["scenario", "stops", "0"],
        which: Which::Stop(0),
        key: "depth",
        value: "0.002",
    },
    Case {
        scene: STOP,
        path: &["scenario", "stops", "0"],
        which: Which::Stop(0),
        key: "color",
        value: "\"#ff0000\"",
    },
    Case {
        scene: FORCES,
        path: &["tendons", "forces", "0"],
        which: Which::Force(0),
        key: "size",
        value: "0.01",
    },
    Case {
        scene: FORCES,
        path: &["tendons", "forces", "0"],
        which: Which::Force(0),
        key: "color",
        value: "\"#cc3333\"",
    },
    Case {
        scene: LATCH,
        path: &["scenario", "contacts", "0"],
        which: Which::Contact(0),
        key: "color",
        value: "\"#00aa00\"",
    },
];

/// The belt fixture's second cord is what [`CASES`] says it is, so its
/// node cases name a `wrap` and a `drum`.
#[test]
fn the_cases_name_the_nodes_they_mean() {
    let d = doc(BELT);
    let types: Vec<String> = match d
        .get("tendons")
        .and_then(|t| t.get("cables"))
        .and_then(|c| match c {
            Json::Array(a) => a.get(1),
            _ => None,
        })
        .and_then(|c| c.get("nodes"))
    {
        Some(Json::Array(nodes)) => nodes
            .iter()
            .map(|n| match n.get("type") {
                Some(Json::Str(t)) => t.clone(),
                _ => String::new(),
            })
            .collect(),
        _ => panic!("the belt fixture's second cord"),
    };
    assert_eq!(types, ["end", "wrap", "via", "drum"]);
    // every field of the format's display rows is among the cases
    let keys: std::collections::BTreeSet<&str> = CASES.iter().map(|c| c.key).collect();
    for (_, fields) in involve_scene::DISPLAY_FIELDS {
        for k in *fields {
            assert!(keys.contains(k), "{k}: no case");
        }
    }
    for k in involve_scene::DISPLAY_NODE_FIELDS {
        assert!(keys.contains(k), "{k}: no case");
    }
}

/// Each field is read into its element's `looks` as given, and nothing
/// else of the element's `looks` is set; the scene is written with the
/// field as given, as `DISPLAY_SCENE_VERSION` (the one after
/// `FORCE_SCENE_VERSION`, derived from the writer's table), and the
/// written form reads back to itself.  Without it the same scene's
/// `looks` is empty and it is written as it was.
#[test]
fn each_display_field_is_read_written_and_raises_the_version() {
    assert_eq!(DISPLAY_SCENE_VERSION, FORCE_SCENE_VERSION + 1);
    // (the newest read the strict setting's since rung AI.3, the one after it)
    assert_eq!(
        involve_scene::READ_VERSIONS.iter().max(),
        Some(&(DISPLAY_SCENE_VERSION + 1))
    );
    for c in CASES {
        let name = format!("{} {:?}.{}", c.scene, c.path, c.key);
        let plain = read(&doc(c.scene)).unwrap_or_else(|e| panic!("{name}: plain: {e}"));
        assert!(!any(looks(&plain, c.which)), "{name}: looks without it");
        let before = plain.to_json();
        assert!(
            json::loads(&before)
                .unwrap()
                .get("involve_scene")
                .is_some_and(|v| matches!(v, Json::Int(v) if *v < DISPLAY_SCENE_VERSION)),
            "{name}: the plain scene written as the display version"
        );
        let given = with(&doc(c.scene), c.path, c.key, c.value);
        let s = read(&given).unwrap_or_else(|e| panic!("{name}: {e}"));
        let l = looks(&s, c.which);
        assert_eq!(
            field(l, c.key).as_deref(),
            Some(c.value),
            "{name}: read as given"
        );
        let mut only = l.clone();
        let mut none = Looks::default();
        // the one field compared, every other one none
        match c.key {
            "color" => none.color.clone_from(&only.color),
            "width" => none.width = only.width,
            "length" => none.length = only.length,
            "diameter" => none.diameter = only.diameter,
            "depth" => none.depth = only.depth,
            "size" => none.size = only.size,
            "face_width" => none.face_width = only.face_width,
            "teeth_a" => none.teeth_a = only.teeth_a,
            "teeth_b" => none.teeth_b = only.teeth_b,
            "pitch_radius_a" => none.pitch_radius_a = only.pitch_radius_a,
            "pitch_radius_b" => none.pitch_radius_b = only.pitch_radius_b,
            _ => unreachable!(),
        }
        only.clone_from(&none);
        assert_eq!(l, &only, "{name}: only its own field set");
        let w = s.to_json();
        let wd = json::loads(&w).unwrap();
        assert_eq!(
            wd.get("involve_scene"),
            Some(&Json::Int(DISPLAY_SCENE_VERSION)),
            "{name}: the version written"
        );
        let mut back = wd.clone();
        let Json::Object(kv) = at(&mut back, c.path) else {
            panic!("{name}: written without its element")
        };
        let written = kv.iter().find(|(k, _)| k == c.key).map(|(_, v)| v.clone());
        assert_eq!(
            written,
            Some(json::loads(c.value).unwrap()),
            "{name}: written as given"
        );
        let again = Scene::parse(&w, None).unwrap();
        assert_eq!(again.to_json(), w, "{name}: a fixed point");
        assert_eq!(looks(&again, c.which), l, "{name}: read back");
    }
    // the coupling's ratio is still the typed one beside its radii (ruling Q2 (a))
    let both = with(
        &with(
            &doc(TRAIN),
            &["tendons", "couplings", "0"],
            "pitch_radius_a",
            "0.02",
        ),
        &["tendons", "couplings", "0"],
        "pitch_radius_b",
        "0.01",
    );
    let s = read(&both).unwrap();
    let c = &s.tendons.as_ref().unwrap().couplings[0];
    assert_eq!(
        c.ratio,
        involve_scene::tendons::CouplingRatio::Given(0.5),
        "the ratio rules the solver"
    );
}

/// `d` read, and its refusal's field and text (panics when it reads).
fn refused(d: &Json, name: &str) -> (String, String) {
    match read(d) {
        Ok(_) => panic!("{name}: read"),
        Err(e) => (e.field.clone(), e.to_string()),
    }
}

/// Each field refused by name at its path: a length past `DISPLAY_LENGTH`
/// either way (0 and a negative too), a count past `TEETH` and not whole, a
/// radius beside a ratio past `PITCH_RADIUS`, a length not a number, a
/// colour not `#rrggbb`, and null (left out is the way to say none).
#[test]
fn each_display_field_is_refused_by_name() {
    let show = |x: f64| json::dumps(&Json::Float(x), &DumpOptions::compact());
    for c in CASES {
        let name = format!("{} {:?}.{}", c.scene, c.path, c.key);
        let base = doc(c.scene);
        let bad: Vec<(String, String)> = match c.key {
            "color" => vec![
                ("\"red\"".into(), "#rrggbb".into()),
                ("\"#ff880\"".into(), "#rrggbb".into()),
                ("7".into(), "#rrggbb".into()),
            ],
            "teeth_a" | "teeth_b" => vec![
                ("0".into(), TEETH.expected()),
                (show(TEETH.hi * 10.0), TEETH.expected()),
                ("12.5".into(), "an integer".into()),
                ("\"12\"".into(), "an integer".into()),
            ],
            "pitch_radius_a" | "pitch_radius_b" => vec![
                (show(PITCH_RADIUS.hi * 10.0), PITCH_RADIUS.expected()),
                (show(PITCH_RADIUS.lo / 10.0), PITCH_RADIUS.expected()),
                ("\"2 cm\"".into(), "a number".into()),
            ],
            _ => vec![
                ("0".into(), DISPLAY_LENGTH.expected()),
                ("-0.001".into(), DISPLAY_LENGTH.expected()),
                (show(DISPLAY_LENGTH.lo / 10.0), DISPLAY_LENGTH.expected()),
                (show(DISPLAY_LENGTH.hi * 10.0), DISPLAY_LENGTH.expected()),
                ("\"6 mm\"".into(), "a number".into()),
            ],
        };
        for (value, says) in bad.iter().chain(std::iter::once(&(
            "null".to_string(),
            "left out".to_string(),
        ))) {
            let (field, msg) = refused(&with(&base, c.path, c.key, value), &name);
            assert!(
                field.ends_with(&format!(".{}", c.key)),
                "{name} = {value}: refused at {field}: {msg}"
            );
            assert!(msg.contains(says.as_str()), "{name} = {value}: {msg}");
        }
    }
}

/// A field on an element that does not draw it is refused by name: a
/// node's `width` off a `wrap`, `length` off a `drum`, `color` on an `end`
/// or a `via`; a joint's `diameter` off a screw; a coupling's teeth on a
/// slide's side (a rack); a field a section does not list at all (a
/// stop's keys are kept unread, as the Python engine kept them, so a stop
/// is not among these).
#[test]
fn a_display_field_on_the_wrong_element_is_refused_by_name() {
    let cord = ["tendons", "cables", "1", "nodes"];
    let node = |k: &'static str| -> Vec<&'static str> {
        let mut p = cord.to_vec();
        p.push(k);
        p
    };
    for (path, key, value, says) in [
        (
            node("0"),
            "width",
            "0.006",
            "no width on an end node: a wrap node's only",
        ),
        (
            node("2"),
            "width",
            "0.006",
            "no width on a via node: a wrap node's only",
        ),
        (
            node("3"),
            "width",
            "0.006",
            "no width on a drum node: a wrap node's only",
        ),
        (
            node("1"),
            "length",
            "0.03",
            "no length on a wrap node: a drum node's only",
        ),
        (
            node("0"),
            "color",
            "\"#123456\"",
            "no color on an end node: a wrap or a drum node's only",
        ),
        (
            node("2"),
            "color",
            "\"#123456\"",
            "no color on a via node: a wrap or a drum node's only",
        ),
    ] {
        let (field, msg) = refused(&with(&doc(BELT), &path, key, value), key);
        assert!(field.ends_with(&format!(".{key}")), "{field}: {msg}");
        assert!(msg.contains(says), "{msg}");
    }
    // a joint's diameter on a hinge (the train's C)
    let (field, msg) = refused(
        &with(&doc(TRAIN), &["tendons", "joints", "0"], "diameter", "0.01"),
        "a hinge's diameter",
    );
    assert_eq!(field, "tendons.joints[0](C).diameter", "{msg}");
    assert!(msg.contains("no diameter: a screw's thread only"), "{msg}");
    // a rack's teeth on its slide's side; on its hinge's side they are read
    let rack = ["tendons", "couplings", "1"];
    let (field, msg) = refused(&with(&doc(RACK), &rack, "teeth_b", "40"), "a rack's teeth");
    assert_eq!(field, "tendons.couplings[1](rack).teeth_b", "{msg}");
    assert!(msg.contains("teeth on a hinge's side only"), "{msg}");
    let s = read(&with(&doc(RACK), &rack, "teeth_a", "20")).unwrap();
    assert_eq!(
        s.tendons.as_ref().unwrap().couplings[1].looks.teeth_a,
        Some(20)
    );
    // a pitch radius beside a ratio on a rack is still refused by its ratio (a rack has none)
    // and a field no section lists is refused as before
    for (path, key) in [
        (&["tendons", "couplings", "0"][..], "depth"),
        (&["tendons", "pins", "0"][..], "color"),
        (&["tendons", "forces", "0"][..], "width"),
        (&["scenario", "contacts", "0"][..], "size"),
    ] {
        let scene = match path[1] {
            "couplings" => TRAIN,
            "pins" => LOOP,
            "forces" => FORCES,
            _ => LATCH,
        };
        let (field, msg) = refused(&with(&doc(scene), path, key, "0.01"), key);
        assert!(field.ends_with(&format!(".{key}")), "{field}: {msg}");
        assert!(msg.contains("fields"), "{msg}");
    }
}

/// The scene files under `dir`, recursively (`*.json` holding `bodies`).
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

/// Ground rule 2 for the display fields: every scene committed (the golden
/// runs, the smoke subset, the ladders, the examples, the scene crate's
/// fixtures and the format's every-field file) and in the full tier every
/// scene of the reference set gives none, reads with every `looks` empty,
/// is written under the display version as a fixed point, and each one
/// whose file is Involve's written form (the golden runs, the smoke
/// subset) is written to its own bytes.  The digest of every written form
/// is printed: the same before the rung and after it (AH.3's report).
#[test]
fn looks_leave_every_scene_before_them_byte_identical() {
    let root = root();
    let mut dirs = vec![
        root.join("tests/golden"),
        root.join("tests/smoke"),
        root.join("tests/ladders"),
        root.join("tests/design"),
        root.join("tests/format"),
        root.join("docs/examples"),
        root.join("crates/scene/tests/fixtures"),
    ];
    if let Some(r) = involve_testkit::reference("every reference scene written as before") {
        dirs.push(r);
    }
    let (mut n, mut own) = (0, 0);
    let mut all = involve_testkit::Sha256::default();
    for p in dirs.iter().flat_map(|d| scenes_under(d)) {
        let text = std::fs::read_to_string(&p).unwrap();
        let Ok(d) = json::loads(&text) else {
            continue;
        };
        if !matches!(d.get("bodies"), Some(Json::Array(_))) {
            continue;
        }
        let Ok(s) = Scene::parse(&text, Some(p.clone())) else {
            continue;
        };
        // rung AH.9: a scene that gives a body's shape is after the display
        // fields, not before them: `shapes.rs` holds that the one committed
        // (`docs/examples/23-shapes`) is the only one, and its own round trip
        // at the display version
        if s.bodies.iter().any(|b| b.shape.is_some()) {
            continue;
        }
        let t = s.tendons.as_ref();
        let mut every: Vec<&Looks> = Vec::new();
        every.extend(s.scenario.stops.iter().map(|x| &x.looks));
        every.extend(s.scenario.contacts.iter().map(|x| &x.looks));
        if let Some(t) = t {
            every.extend(t.cables.iter().map(|x| &x.looks));
            every.extend(
                t.cables
                    .iter()
                    .flat_map(|c| c.nodes.iter().map(|x| &x.looks)),
            );
            every.extend(t.joints.iter().map(|x| &x.looks));
            every.extend(t.couplings.iter().map(|x| &x.looks));
            every.extend(t.pins.iter().map(|x| &x.looks));
            every.extend(t.slots.iter().map(|x| &x.looks));
            every.extend(t.forces.iter().map(|x| &x.looks));
        }
        assert!(
            !every.into_iter().any(any),
            "{}: gives a display field",
            p.display()
        );
        let written = s.to_json();
        let v = json::loads(&written).unwrap().get("involve_scene").cloned();
        assert!(
            matches!(v, Some(Json::Int(v)) if v < DISPLAY_SCENE_VERSION),
            "{}: written as {v:?}",
            p.display()
        );
        let again = Scene::parse(&written, None).unwrap();
        assert_eq!(again.to_json(), written, "{}: a fixed point", p.display());
        if p.starts_with(root.join("tests/golden")) || p.starts_with(root.join("tests/smoke")) {
            assert_eq!(written, text, "{}: read and written", p.display());
            own += 1;
        }
        all.update(
            p.strip_prefix(&root)
                .unwrap_or(&p)
                .to_string_lossy()
                .as_bytes(),
        );
        all.update(written.as_bytes());
        n += 1;
    }
    println!(
        "{n} scenes with no display field written as before, {own} of them to their own bytes; \
         the written forms' digest {}",
        all.hex()
    );
    assert!(
        own >= 58 && n > own,
        "{n} scenes, {own} in the written form"
    );
}

/// The pass line's grep: no solver and no output reads a display field.
/// The tendon crate's sources (the solver, its model) and the output
/// crate's never name `looks` or `Looks`, the one name every display field
/// is read under ([`Looks`]); a file that did would be reading how a part
/// is drawn.  (The design check may, a later rung's WARN; the viewer does.)
#[test]
fn looks_are_read_by_no_solver_or_output() {
    let mut files = 0;
    for dir in ["crates/tendon/src", "crates/output/src"] {
        let d = root().join(dir);
        let mut stack = vec![d.clone()];
        assert!(d.is_dir(), "{}", d.display());
        while let Some(x) = stack.pop() {
            for e in std::fs::read_dir(&x).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    stack.push(p);
                } else if p.extension().is_some_and(|x| x == "rs") {
                    let text = std::fs::read_to_string(&p).unwrap();
                    for word in ["looks", "Looks"] {
                        assert!(
                            !text.contains(word),
                            "{} names {word}: a solver or an output reads a display field",
                            p.display()
                        );
                    }
                    files += 1;
                }
            }
        }
    }
    assert!(files > 10, "{files} files read");
    println!("{files} files under crates/tendon/src and crates/output/src name no `looks`");
}

/// The fuzz corpus's folder for the scene reader's target.
fn corpus() -> PathBuf {
    root().join("fuzz/corpus/scene_json")
}

/// The inputs rung AH.3 seeds `fuzz/corpus/scene_json` with: each case's
/// scene with its field as given and as Involve writes it (the display
/// version), and refused (past its bound, or not a colour, and null); and
/// each field on an element that does not draw it.  Each is (what it is,
/// its text).
fn corpus_inputs() -> Vec<(String, String)> {
    let text = |d: &Json| json::dumps(d, &DumpOptions::scene());
    let mut out = Vec::new();
    for c in CASES {
        let name = format!("{}.{}", c.path.join("."), c.key);
        let given = with(&doc(c.scene), c.path, c.key, c.value);
        out.push((format!("{name} as given"), text(&given)));
        out.push((
            format!("{name} as written"),
            read(&given).unwrap().to_json(),
        ));
        let past = match c.key {
            "color" => "\"#ff880\"".to_string(),
            "teeth_a" | "teeth_b" => "0".to_string(),
            "pitch_radius_a" | "pitch_radius_b" => "10.0".to_string(),
            _ => json::dumps(
                &Json::Float(DISPLAY_LENGTH.hi * 10.0),
                &DumpOptions::compact(),
            ),
        };
        for bad in [past.as_str(), "null"] {
            out.push((
                format!("{name} = {bad}"),
                text(&with(&doc(c.scene), c.path, c.key, bad)),
            ));
        }
    }
    let node = |k: &str| ["tendons", "cables", "1", "nodes", k].map(str::to_string);
    for (path, key, value) in [
        (node("0").to_vec(), "color", "\"#123456\""),
        (node("2").to_vec(), "width", "0.006"),
        (node("1").to_vec(), "length", "0.03"),
    ] {
        let p: Vec<&str> = path.iter().map(String::as_str).collect();
        out.push((
            format!("{}.{key} off its node", p.join(".")),
            text(&with(&doc(BELT), &p, key, value)),
        ));
    }
    out.push((
        "a hinge's joint's diameter".into(),
        text(&with(
            &doc(TRAIN),
            &["tendons", "joints", "0"],
            "diameter",
            "0.01",
        )),
    ));
    out.push((
        "a rack's slide's teeth".into(),
        text(&with(
            &doc(RACK),
            &["tendons", "couplings", "1"],
            "teeth_b",
            "40",
        )),
    ));
    out
}

/// A corpus file's name for `text`: its SHA-256's first 40 hex digits (a
/// libFuzzer corpus names a file by its content's hash; the length of the
/// SHA-1 names beside it).
fn corpus_name(text: &str) -> String {
    let mut h = involve_testkit::Sha256::default();
    h.update(text.as_bytes());
    h.hex()[..40].to_string()
}

/// The scene reader's fuzz corpus holds every input of [`corpus_inputs`]
/// (so a display field is fuzzed from a scene that gives it), and each
/// holds the target's own property here too: it reads or is refused, never
/// panics, and a scene the rules take is written to text that reads back
/// to itself (`fuzz/fuzz_targets/scene_json.rs`).  `INVOLVE_WRITE_CORPUS=1`
/// writes the missing ones.
#[test]
fn the_fuzz_corpus_holds_every_display_field() {
    let write = std::env::var_os("INVOLVE_WRITE_CORPUS").is_some();
    let inputs = corpus_inputs();
    let (mut valid, mut refused) = (0, 0);
    for (what, text) in &inputs {
        let p = corpus().join(corpus_name(text));
        if write && !p.exists() {
            std::fs::write(&p, text).unwrap();
        }
        let held = std::fs::read_to_string(&p).unwrap_or_default();
        assert_eq!(
            &held,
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
        "{} corpus inputs for the display fields: {valid} read, {refused} refused",
        inputs.len()
    );
    assert_eq!(valid, 2 * CASES.len(), "each case as given and as written");
}

/// `STABILITY.md` quotes this file's counts as they are (AH.3's verifier's
/// note 5, rung AH.8): its cases, twice, and its corpus inputs; a case or
/// an input added here fails until the page says so.
#[test]
fn stability_quotes_the_display_counts() {
    let page = std::fs::read_to_string(root().join("STABILITY.md")).unwrap();
    for want in [
        format!("each of the {} cases read into its element's", CASES.len()),
        format!("`scene/tests/looks.rs`'s {} cases as given", CASES.len()),
        format!(
            "{} inputs named by their content's hash",
            corpus_inputs().len()
        ),
    ] {
        assert!(page.contains(&want), "STABILITY.md says {want:?}");
    }
}
