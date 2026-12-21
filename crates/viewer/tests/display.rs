//! The scene's display fields in the viewer (rung AH.4, 1.23.0,
//! goal-v1.23.0's item 2, its transport; the owner's ruling Q1 (a)): one
//! new parameter, `display=1`, on `/api/run` and `/api/nodes`, as `looks`
//! (rung F.4) and `stops` (rung AH.1) were added.
//!
//! The scenes are the ladder's (`tests/cases/`), each served alone, as
//! the ladder writes it and with rung AH.3's display fields given on each
//! kind (`with_display`): `tackle`'s wraps and cord, `chain_catch`'s drum,
//! `coupling_train`'s two couplings (one a typed ratio with a pitch radius
//! drawn beside it, one whose radii derive it), `crank_slider`'s pin and its
//! variant with the pin made a slot, `screw_lift`'s screw, `contact_latch`'s
//! contact and stop, and `magnet_latch`'s force law.
//!
//! - without it, or with `display=0`, every answer is what it was, byte
//!   for byte;
//! - with it, each entry of each kind asked gains its display fields after
//!   every other field, each null where the scene gives none and the
//!   scene's value where it does, and nothing else of the answer moves;
//! - it is read as `looks` is: `-1`, `x`, empty or a fraction is 422 naming
//!   it, the words `looks`' with the name swapped;
//! - its fields count in each kind's cap.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::float_cmp,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::path::{Path, PathBuf};

use involve_scene::Scene;
use involve_scene::json::{DumpOptions, Json, dumps, loads};
use involve_viewer::app::App;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A ladder case's scene text (`tests/cases/<name>/scene.json`).
fn ladder(name: &str) -> String {
    let p = repo().join("tests/cases").join(name).join("scene.json");
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// A root holding the scene alone, and the app over it with the scene's id.
fn served(name: &str, text: &str) -> (App, String) {
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), name);
    std::fs::write(dir.join("scene.json"), text).unwrap();
    let app = App::new(std::slice::from_ref(&dir), None);
    (app, "0%2Fscene.json".to_string())
}

fn answer(app: &App, path: &str, query: &str) -> (u16, String) {
    let r = app.handle("GET", path, query);
    (r.status, String::from_utf8_lossy(&r.body).into_owned())
}

fn ok(app: &App, path: &str, query: &str) -> String {
    let (status, body) = answer(app, path, query);
    assert_eq!(status, 200, "{path}?{query}: {body}");
    body
}

/// One step of a path into a JSON document.
enum Step<'a> {
    Key(&'a str),
    At(usize),
}

fn at_mut<'a>(j: &'a mut Json, path: &[Step]) -> &'a mut Json {
    let mut j = j;
    for s in path {
        j = match (s, j) {
            (Step::Key(k), Json::Object(o)) => {
                &mut o
                    .iter_mut()
                    .find(|(kk, _)| kk == k)
                    .unwrap_or_else(|| panic!("no {k}"))
                    .1
            }
            (Step::At(i), Json::Array(a)) => &mut a[*i],
            _ => panic!("not a container"),
        };
    }
    j
}

/// The scene text with `fields` added to the object at `path`.
fn give(text: &str, path: &[Step], fields: &[(&str, Json)]) -> String {
    let mut j = loads(text).unwrap();
    let Json::Object(o) = at_mut(&mut j, path) else {
        panic!("not an object")
    };
    for (k, v) in fields {
        o.push(((*k).to_string(), v.clone()));
    }
    dumps(&j, &DumpOptions::compact())
}

fn colour(c: &str) -> Json {
    Json::Str(c.to_string())
}

/// One kind's case: its ladder scene, the scene with display fields given,
/// the `/api/nodes` query that asks the kind, the answer's list and the
/// entry's display fields as `display=1` adds them, with their values in
/// the scene given them (`Json::Null` for the ladder's own, which gives
/// none).
struct Case {
    name: &'static str,
    plain: String,
    given: String,
    query: &'static str,
    /// The path to the entry in the answer, and its display fields as the
    /// given scene answers them.
    entries: Vec<(Vec<Step<'static>>, Vec<Field>)>,
}

/// A display field as an answer gives it: its name, its value for the
/// scene given display fields and for the ladder's own (null, but for the
/// pitch radii that derive a ratio, drawn either way).
type Field = (&'static str, Json, Json);

/// A field the ladder's own scene answers null.
fn g(k: &'static str, v: Json) -> Field {
    (k, v, Json::Null)
}

fn f(x: f64) -> Json {
    Json::Float(x)
}

/// The crank-slider with its pin made a slot, as `pins.rs` makes it: the
/// slider's origin held on the rod's line through the rod's end.  Since
/// rung AN.6 the ladder's scene is version 19 (`pins` a top-level section,
/// the file as `Scene::to_json` writes it), so the pin is swapped for the
/// slot in the document, in the section's own place, not in the text.
fn slotted() -> String {
    let mut doc = loads(&ladder("crank_slider")).unwrap();
    let slot = loads(
        "{\"name\": \"rod_slot\", \"body_a\": \"Slider\", \"point_a\": [0, 0, 0], \
         \"body_b\": \"Rod\", \"line_point\": [0.05, 0, 0], \"line_dir\": [1, 0, 0], \
         \"axis\": [0, -1, 0]}",
    )
    .unwrap();
    let Json::Object(top) = &mut doc else {
        panic!("a scene is an object")
    };
    let pins = top.iter_mut().find(|(k, _)| k == "pins").unwrap();
    assert!(matches!(&pins.1, Json::Array(a) if a.len() == 1), "one pin");
    *pins = ("slots".to_string(), Json::Array(vec![slot]));
    let out = dumps(&doc, &DumpOptions::scene());
    assert!(
        out.contains("rod_slot") && !out.contains("rod_slider"),
        "{out}"
    );
    out
}

/// Each kind's case (module doc).
#[expect(
    clippy::too_many_lines,
    reason = "a table of the kinds' cases, one entry each, read top to bottom"
)]
fn cases() -> Vec<Case> {
    use Step::{At, Key};
    let tackle = ladder("tackle");
    // the first node of its type on a scene's first cord
    let node_at = |text: &str, kind: &str| {
        let doc = loads(text).unwrap();
        let Some(Json::Array(cords)) = doc.get("cords").cloned() else {
            panic!()
        };
        let Some(Json::Array(nodes)) = cords[0].get("nodes").cloned() else {
            panic!()
        };
        nodes
            .iter()
            .position(|n| n.get("type").and_then(Json::as_str) == Some(kind))
            .unwrap()
    };
    let w = node_at(&tackle, "wrap");
    let drum = ladder("chain_catch");
    let d = 0;
    let drum_node = node_at(&drum, "drum");
    let train = ladder("coupling_train");
    let pin = ladder("crank_slider");
    let slot = slotted();
    let screw = ladder("screw_lift");
    let latch = ladder("contact_latch");
    let magnet = ladder("magnet_latch");
    vec![
        Case {
            name: "wrap",
            given: give(
                &tackle,
                &[Key("cords"), At(0), Key("nodes"), At(w)],
                &[("width", f(0.004)), ("color", colour("#123456"))],
            ),
            plain: tackle,
            query: "",
            entries: vec![(
                vec![Key("cables"), At(0), Key("nodes"), At(w)],
                vec![g("width", f(0.004)), g("color", colour("#123456"))],
            )],
        },
        Case {
            name: "drum",
            given: give(
                &drum,
                &[Key("cords"), At(d), Key("nodes"), At(drum_node)],
                &[("length", f(0.02)), ("color", colour("#abcdef"))],
            ),
            plain: drum,
            query: "",
            entries: vec![(
                vec![Key("cables"), At(d), Key("nodes"), At(drum_node)],
                vec![g("length", f(0.02)), g("color", colour("#abcdef"))],
            )],
        },
        Case {
            name: "coupling",
            given: give(
                &give(
                    &train,
                    &[Key("couplings"), At(0)],
                    &[
                        ("face_width", f(0.005)),
                        ("teeth_a", Json::Int(20)),
                        ("teeth_b", Json::Int(40)),
                        ("pitch_radius_a", f(0.01)),
                        ("color", colour("#00ff00")),
                    ],
                ),
                &[Key("couplings"), At(1)],
                &[("face_width", f(0.006))],
            ),
            plain: train,
            query: "&couplings=1",
            entries: vec![
                (
                    vec![Key("couplings"), At(0)],
                    vec![
                        g("face_width", f(0.005)),
                        g("teeth_a", Json::Int(20)),
                        g("teeth_b", Json::Int(40)),
                        g("drawn_radius_a", f(0.01)),
                        g("drawn_radius_b", Json::Null),
                        g("color", colour("#00ff00")),
                    ],
                ),
                (
                    // the radii that derive its ratio are the ones drawn
                    vec![Key("couplings"), At(1)],
                    vec![
                        g("face_width", f(0.006)),
                        g("teeth_a", Json::Null),
                        g("teeth_b", Json::Null),
                        ("drawn_radius_a", f(0.01), f(0.01)),
                        ("drawn_radius_b", f(0.025), f(0.025)),
                        g("color", Json::Null),
                    ],
                ),
            ],
        },
        Case {
            name: "pin",
            given: give(&pin, &[Key("pins"), At(0)], &[("diameter", f(0.003))]),
            plain: pin,
            query: "&pins=1",
            entries: vec![(vec![Key("pins"), At(0)], vec![g("diameter", f(0.003))])],
        },
        Case {
            name: "slot",
            given: give(&slot, &[Key("slots"), At(0)], &[("diameter", f(0.002))]),
            plain: slot,
            query: "&pins=1",
            entries: vec![(vec![Key("slots"), At(0)], vec![g("diameter", f(0.002))])],
        },
        Case {
            name: "screw",
            given: give(&screw, &[Key("joints"), At(0)], &[("diameter", f(0.01))]),
            plain: screw,
            query: "&screws=1",
            entries: vec![(vec![Key("screws"), At(0)], vec![g("diameter", f(0.01))])],
        },
        Case {
            name: "contact_stop",
            given: give(
                &give(
                    &latch,
                    &[Key("contacts"), At(0)],
                    &[("color", colour("#ff8800"))],
                ),
                &[Key("stops"), At(0)],
                &[("depth", f(0.003)), ("color", colour("#0088ff"))],
            ),
            plain: latch,
            query: "&contacts=1&stops=1",
            entries: vec![
                (
                    vec![Key("contacts"), At(0)],
                    vec![g("color", colour("#ff8800"))],
                ),
                (
                    vec![Key("stops"), At(0)],
                    vec![g("depth", f(0.003)), g("color", colour("#0088ff"))],
                ),
            ],
        },
        Case {
            name: "force",
            given: give(
                &magnet,
                &[Key("forces"), At(0)],
                &[("size", f(0.012)), ("color", colour("#ff0000"))],
            ),
            plain: magnet,
            query: "&forces=1&looks=1",
            entries: vec![(
                vec![Key("forces"), At(0)],
                vec![g("size", f(0.012)), g("scene_color", colour("#ff0000"))],
            )],
        },
    ]
}

fn at<'a>(j: &'a Json, path: &[Step]) -> &'a Json {
    let mut j = j;
    for s in path {
        j = match s {
            Step::Key(k) => j.get(k).unwrap_or_else(|| panic!("no {k} in {j:?}")),
            Step::At(i) => match j {
                Json::Array(a) => &a[*i],
                _ => panic!("not an array"),
            },
        };
    }
    j
}

fn keys(j: &Json) -> Vec<String> {
    let Json::Object(o) = j else { panic!("{j:?}") };
    o.iter().map(|(k, _)| k.clone()).collect()
}

/// Each kind's display fields in `/api/nodes`, in the answer's order: a
/// list's entries, or a node's type.
const NODE_FIELDS: [(&str, &[&str]); 9] = [
    ("wrap", &["width", "color"]),
    ("drum", &["length", "color"]),
    (
        "couplings",
        &[
            "face_width",
            "teeth_a",
            "teeth_b",
            "drawn_radius_a",
            "drawn_radius_b",
            "color",
        ],
    ),
    ("pins", &["diameter"]),
    ("slots", &["diameter"]),
    ("screws", &["diameter"]),
    ("contacts", &["color"]),
    ("forces", &["size", "scene_color"]),
    ("stops", &["depth", "color"]),
];

/// Takes `names` off the end of an entry, each checked by name.
fn pop_named(e: &mut Json, names: &[&str]) {
    let Json::Object(o) = e else { panic!() };
    for k in names.iter().rev() {
        let last = o.pop().unwrap();
        assert_eq!(&last.0, k, "the display fields are the entry's last");
    }
}

/// The answer with every display field taken out of every entry (each
/// checked to be its entry's last, by name), as the server writes it.
fn stripped(body: &str) -> String {
    let mut j = loads(body).unwrap();
    let field = |t: &str| NODE_FIELDS.iter().find(|(k, _)| *k == t).map(|(_, f)| *f);
    if let Json::Object(top) = &mut j {
        for (key, v) in top.iter_mut() {
            let Json::Array(list) = v else { continue };
            if key == "cables" {
                for c in list.iter_mut() {
                    let Some(Json::Array(nodes)) = (match c {
                        Json::Object(o) => o.iter_mut().find(|(k, _)| k == "nodes").map(|(_, n)| n),
                        _ => None,
                    }) else {
                        continue;
                    };
                    for n in nodes.iter_mut() {
                        let t = n
                            .get("type")
                            .and_then(Json::as_str)
                            .unwrap_or("")
                            .to_string();
                        if let Some(names) = field(&t) {
                            pop_named(n, names);
                        }
                    }
                }
            } else if let Some(names) = field(key) {
                for e in list.iter_mut() {
                    pop_named(e, names);
                }
            }
        }
    }
    dumps(&j, &DumpOptions::fastapi())
}

/// Every answer without it, and with `display=0`, is what it was, byte for
/// byte; and the server's bytes are the reader's form written again, so a
/// stripped answer compares by its bytes.
#[test]
fn without_it_every_answer_is_what_it_was() {
    for c in cases() {
        for text in [&c.plain, &c.given] {
            let (app, id) = served(&format!("display-plain-{}", c.name), text);
            for (path, q) in [
                ("/api/nodes", format!("run={id}{}", c.query)),
                ("/api/nodes", format!("run={id}&bends=1")),
                ("/api/run", format!("run={id}")),
                ("/api/run", format!("run={id}&chain=1&looks=1")),
            ] {
                let plain = ok(&app, path, &q);
                assert_eq!(plain, ok(&app, path, &format!("{q}&display=0")), "{q}");
                assert_eq!(
                    plain,
                    dumps(&loads(&plain).unwrap(), &DumpOptions::fastapi()),
                    "{q}: written again"
                );
            }
        }
    }
}

/// With it each entry of each kind asked gains its display fields last,
/// the scene's where it gives them and null where it does not (the ladder's
/// own scene, every one null), and nothing else of the answer moves.
#[test]
fn with_it_each_kind_gains_its_fields_last_null_where_not_given() {
    let mut count = 0;
    for c in cases() {
        for (given, text) in [(false, &c.plain), (true, &c.given)] {
            let (app, id) = served(&format!("display-with-{}-{given}", c.name), text);
            let q = format!("run={id}{}", c.query);
            let plain = ok(&app, "/api/nodes", &q);
            let with = ok(&app, "/api/nodes", &format!("{q}&display=1"));
            assert_eq!(with, ok(&app, "/api/nodes", &format!("{q}&display=7")));
            let j = loads(&with).unwrap();
            for (path, fields) in &c.entries {
                let e = at(&j, path);
                let k = keys(e);
                let tail: Vec<&str> = k[k.len() - fields.len()..]
                    .iter()
                    .map(String::as_str)
                    .collect();
                let names: Vec<&str> = fields.iter().map(|(k, _, _)| *k).collect();
                assert_eq!(tail, names, "{}: the display fields last", c.name);
                for (k, v, own) in fields {
                    let want = if given { v.clone() } else { own.clone() };
                    assert_eq!(e.get(k), Some(&want), "{} {k} (given {given})", c.name);
                }
                count += 1;
            }
            assert_eq!(stripped(&with), plain, "{}", c.name);
        }
    }
    println!("{count} entries: each its display fields last, the scene's or null");
}

/// Every other entry of an answer gains its kind's fields too, null: a
/// wrap the case did not give them, a via (no display field) nothing.
#[test]
fn a_node_without_display_fields_gains_none() {
    let (app, id) = served("display-via", &ladder("tackle"));
    let plain = loads(&ok(&app, "/api/nodes", &format!("run={id}"))).unwrap();
    let with = loads(&ok(&app, "/api/nodes", &format!("run={id}&display=1"))).unwrap();
    let nodes = |j: &Json| match at(j, &[Step::Key("cables"), Step::At(0), Step::Key("nodes")]) {
        Json::Array(a) => a.clone(),
        _ => panic!(),
    };
    for (p, w) in nodes(&plain).iter().zip(nodes(&with)) {
        let extra: Vec<String> = keys(&w)[keys(p).len()..].to_vec();
        match p.get("type").and_then(Json::as_str) {
            Some("wrap") => assert_eq!(extra, ["width", "color"]),
            _ => assert!(extra.is_empty(), "{extra:?}"),
        }
    }
}

/// `/api/run?display=1`: each tendon cord's `width` last (after `looks`'
/// `color`), null where the scene gives none; a particle cable's, null.
#[test]
fn the_summary_gains_each_cords_width_last() {
    let tackle = ladder("tackle");
    let given = give(
        &tackle,
        &[Step::Key("cords"), Step::At(0)],
        &[("width", f(0.006))],
    );
    for (text, want) in [(&tackle, Json::Null), (&given, f(0.006))] {
        let (app, id) = served("display-run", text);
        for base in ["", "&chain=1&looks=1"] {
            let q = format!("run={id}{base}");
            let plain = ok(&app, "/api/run", &q);
            let with = ok(&app, "/api/run", &format!("{q}&display=1"));
            let j = loads(&with).unwrap();
            let Some(Json::Array(cables)) = j.get("cables") else {
                panic!()
            };
            let c = &cables[0];
            assert_eq!(keys(c).last().map(String::as_str), Some("width"));
            assert_eq!(c.get("width"), Some(&want));
            let mut stripped = j.clone();
            let Json::Object(o) = at_mut(&mut stripped, &[Step::Key("cables"), Step::At(0)]) else {
                panic!()
            };
            o.pop();
            // rung AH.8: and each body's shape, null here
            pop_shapes(&mut stripped, &Json::Null);
            assert_eq!(dumps(&stripped, &DumpOptions::fastapi()), plain, "{q}");
        }
    }
    // a particle run (the smoke subset's): each cable's width null
    let src = involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1/hang_down");
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "display-particle");
    for e in std::fs::read_dir(&src).unwrap().flatten() {
        std::fs::copy(e.path(), dir.join(e.file_name())).unwrap();
    }
    let app = App::new(std::slice::from_ref(&dir), None);
    let r = app.handle("GET", "/api/runs", "");
    let runs = loads(&String::from_utf8_lossy(&r.body)).unwrap();
    let Some(Json::Array(list)) = runs.get("runs") else {
        panic!()
    };
    let id = list
        .iter()
        .find_map(|r| r.get("id").and_then(Json::as_str))
        .unwrap()
        .replace('/', "%2F");
    let j = loads(&ok(&app, "/api/run", &format!("run={id}&display=1"))).unwrap();
    let Some(Json::Array(cables)) = j.get("cables") else {
        panic!()
    };
    for c in cables {
        assert_eq!(c.get("width"), Some(&Json::Null), "{c:?}");
    }
    println!("{} particle cables: width null", cables.len());
}

/// Takes each body's `shape` off the end of its entry in a summary,
/// checked to be its last; returns those that are not `none`, by name.
fn pop_shapes(j: &mut Json, none: &Json) -> Vec<(String, Json)> {
    let Some(Json::Array(bodies)) = (match j {
        Json::Object(o) => o.iter_mut().find(|(k, _)| k == "bodies").map(|(_, v)| v),
        _ => None,
    }) else {
        panic!("a summary's bodies")
    };
    let mut given = Vec::new();
    for b in bodies.iter_mut() {
        let name = b
            .get("name")
            .and_then(Json::as_str)
            .unwrap_or("")
            .to_string();
        let Json::Object(o) = b else { panic!() };
        let (k, v) = o.pop().unwrap();
        assert_eq!(k, "shape", "{name}: the shape is the body's last field");
        if &v != none {
            given.push((name, v));
        }
    }
    given
}

/// `/api/run?display=1`: each body's `shape` last (rung AH.8, 1.23.0),
/// after its `joint` where it has one and after `looks`' `color` and
/// `chain`'s `parent` when asked, as the scene file gives it (a scene
/// Involve wrote: its written form), null where the scene gives none; the answer without it, and with
/// `display=0`, byte for byte what it was, and with it nothing else moves.
#[test]
fn the_summary_gains_each_bodys_shape_last() {
    let lid = ladder("counterweight_lid");
    let boxed = r#"{"type": "box", "size": [0.2, 0.012, 0.012], "offset": {"position": [0.1, 0, 0], "quaternion": [0, 0, 0, 1]}}"#;
    let tube = r#"{"type": "cylinder", "radius": 0.02, "length": 0.05}"#;
    let given = give(
        &give(
            &lid,
            &[Step::Key("bodies"), Step::At(1)],
            &[("shape", loads(boxed).unwrap())],
        ),
        &[Step::Key("bodies"), Step::At(2)],
        &[("shape", loads(tube).unwrap())],
    );
    let mut n = 0;
    for (text, want) in [
        (&lid, Vec::new()),
        (
            &given,
            vec![
                ("Lid".to_string(), loads(boxed).unwrap()),
                ("Weight".to_string(), loads(tube).unwrap()),
            ],
        ),
    ] {
        let (app, id) = served(&format!("display-shape-{}", want.len()), text);
        for base in ["", "&chain=1&looks=1"] {
            let q = format!("run={id}{base}");
            let plain = ok(&app, "/api/run", &q);
            assert_eq!(plain, ok(&app, "/api/run", &format!("{q}&display=0")));
            assert!(
                !plain.contains("\"shape\""),
                "{q}: no shape without display"
            );
            let mut j = loads(&ok(&app, "/api/run", &format!("{q}&display=1"))).unwrap();
            assert_eq!(pop_shapes(&mut j, &Json::Null), want, "{q}");
            let Some(Json::Array(cables)) = (match &mut j {
                Json::Object(o) => o.iter_mut().find(|(k, _)| k == "cables").map(|(_, v)| v),
                _ => None,
            }) else {
                panic!()
            };
            for c in cables.iter_mut() {
                let Json::Object(o) = c else { panic!() };
                assert_eq!(o.pop().map(|x| x.0).as_deref(), Some("width"));
            }
            assert_eq!(dumps(&j, &DumpOptions::fastapi()), plain, "{q}");
            n += 1;
        }
    }
    println!("{n} summaries: each body's shape last, as given or null");
}

/// Read as `looks` is, on both endpoints: `-1`, `x`, empty and a fraction
/// are 422 naming `display`, the words `looks`' with the name swapped.
#[test]
fn display_is_refused_by_name_as_looks_is() {
    let (app, id) = served("display-refused", &ladder("tackle"));
    for path in ["/api/run", "/api/nodes"] {
        for bad in ["-1", "x", "", "1.5", "99999999999999999999"] {
            let (status, body) = answer(&app, path, &format!("run={id}&display={bad}"));
            let (s2, b2) = answer(&app, path, &format!("run={id}&looks={bad}"));
            assert_eq!(status, s2, "{path} display={bad}: {body}");
            if status == 422 {
                assert!(body.contains("\"display\""), "{bad}: {body}");
                assert_eq!(body, b2.replace("looks", "display"), "{bad}");
            }
            println!("{path} display={bad:?}: {status} {body}");
        }
    }
}

/// The leaves of an answer, as the caps count them.
fn leaves(j: &Json) -> usize {
    match j {
        Json::Array(a) => a.iter().map(leaves).sum(),
        Json::Object(o) => o.iter().map(|(_, v)| leaves(v)).sum(),
        _ => 1,
    }
}

/// The display fields count in each kind's cap: with them the answer holds
/// more values, answers at a cap of its own count and is refused one under
/// it, a cap the answer without them meets.
#[test]
fn the_display_fields_count_in_each_kinds_cap() {
    use involve_viewer::lay;
    type Lay = fn(&Scene, usize, bool) -> Result<Vec<(String, Json)>, lay::TooManyItems>;
    let train = Scene::parse(&ladder("coupling_train"), None).unwrap();
    let all = lay::couplings_json_with(&train, usize::MAX, true).unwrap();
    let held = leaves(&all);
    let without = leaves(&lay::couplings_json(&train, usize::MAX).unwrap());
    // six fields a coupling, two couplings
    assert_eq!(held, without + 12);
    assert_eq!(lay::couplings_json_with(&train, held, true), Ok(all));
    let e = lay::couplings_json_with(&train, held - 1, true).unwrap_err();
    assert_eq!((e.couplings, e.values, e.cap), (2, held, held - 1));
    assert!(lay::couplings_json(&train, held - 1).is_ok());
    let items: [(&str, Lay, usize); 3] = [
        ("screw_lift", lay::screws_json_with, 1),
        ("contact_latch", lay::contacts_json_with, 1),
        ("contact_latch", lay::stops_json_with, 2),
    ];
    for (case, f, per) in items {
        let sc = Scene::parse(&ladder(case), None).unwrap();
        let all = f(&sc, usize::MAX, true).unwrap();
        let held: usize = all.iter().map(|(_, v)| leaves(v)).sum();
        let plain: usize = f(&sc, usize::MAX, false)
            .unwrap()
            .iter()
            .map(|(_, v)| leaves(v))
            .sum();
        assert_eq!(held, plain + per, "{case}");
        assert!(f(&sc, held - 1, true).is_err(), "{case}");
        assert!(f(&sc, held - 1, false).is_ok(), "{case}");
    }
    let magnet = Scene::parse(&ladder("magnet_latch"), None).unwrap();
    let all = lay::forces_json_with(&magnet, usize::MAX, true, true).unwrap();
    let held: usize = all.iter().map(|(_, v)| leaves(v)).sum();
    assert!(lay::forces_json_with(&magnet, held - 1, true, true).is_err());
    assert!(lay::forces_json(&magnet, held - 2, true).is_ok());
    let crank = Scene::parse(&ladder("crank_slider"), None).unwrap();
    let all = lay::pins_json_with(&crank, usize::MAX, true).unwrap();
    let held: usize = all.iter().map(|(_, v)| leaves(v)).sum();
    assert!(lay::pins_json_with(&crank, held - 1, true).is_err());
    assert!(lay::pins_json(&crank, held - 1).is_ok());
    println!(
        "couplings: {without} values, {held} with display",
        held = without + 12
    );
}

/// The protocol's words are the reader's (ground rule 4: the parameter is
/// written into `ui/PROTOCOL.md` in the same commit): the page names it on
/// both endpoints' lines, each kind's fields and its refusal.
#[test]
fn the_protocol_names_the_parameter() {
    let page = std::fs::read_to_string(repo().join("ui/PROTOCOL.md")).unwrap();
    for word in [
        "[&looks=1][&display=1]`",
        // rung AN.8: `[&draw=1]` follows it; rung AN.9: `[&form=1]` after that; rung AN.10:
        // `[&sizes=1]` after that; rung AN.11: `[&loads=1]` last
        "[&stops=1][&display=1][&draw=1][&form=1][&sizes=1][&loads=1]`",
        "`display=1` (rung AH.4, 1.23.0",
        "422 naming `display`",
        "### The display fields (`display=1`, rung AH.4)",
        "drawn_radius_a",
        "scene_color",
    ] {
        assert!(page.contains(word), "{word}");
    }
}

/// The app's fixture (`ui/src/fixtures/display.json`, which
/// `ui/src/decode.test.ts` decodes with `decodeDisplay`) is this server's
/// own answers, so the two sides cannot drift: `/api/nodes?...&display=1`
/// on each kind's case's scene given its display fields (the slot's too,
/// since rung AH.10),
/// and `/api/run?display=1` on the tackle's with its cord's `width`.
/// `INVOLVE_WRITE_DOCS=1` writes it (as the docs' generated pages are).
#[test]
fn the_apps_fixture_is_the_servers_answer() {
    let all = cases();
    let nodes = |name: &str| {
        let c = all.iter().find(|c| c.name == name).unwrap();
        let (app, id) = served(&format!("display-fixture-{name}"), &c.given);
        loads(&ok(
            &app,
            "/api/nodes",
            &format!("run={id}{}&display=1", c.query),
        ))
        .unwrap()
    };
    let tackle = give(
        &ladder("tackle"),
        &[Step::Key("cords"), Step::At(0)],
        &[("width", f(0.006))],
    );
    let (app, id) = served("display-fixture-run", &tackle);
    let run = loads(&ok(&app, "/api/run", &format!("run={id}&display=1"))).unwrap();
    let doc = Json::Object(vec![
        ("coupling".into(), nodes("coupling")),
        ("contact_stop".into(), nodes("contact_stop")),
        ("force".into(), nodes("force")),
        ("pin".into(), nodes("pin")),
        // the slot's own answer, so the app's decoder meets a slot's
        // `diameter` as the server writes it (rung AH.10, AH.4's verifier's
        // note 4: the fixture had no slot entry)
        ("slot".into(), nodes("slot")),
        ("screw".into(), nodes("screw")),
        ("wrap".into(), nodes("wrap")),
        ("drum".into(), nodes("drum")),
        ("run_cables".into(), run.get("cables").cloned().unwrap()),
    ]);
    let mut opts = DumpOptions::compact();
    opts.indent = Some(1);
    opts.item_sep = ",".into();
    let text = format!("{}\n", dumps(&doc, &opts));
    let path = repo().join("ui/src/fixtures/display.json");
    if std::env::var_os("INVOLVE_WRITE_DOCS").is_some() {
        std::fs::write(&path, &text).unwrap();
    }
    assert_eq!(
        std::fs::read_to_string(&path).unwrap_or_default(),
        text,
        "ui/src/fixtures/display.json is not the server's answer: INVOLVE_WRITE_DOCS=1 cargo test \
         -p involve-viewer --test display the_apps_fixture_is_the_servers_answer"
    );
}

/// The `api` fuzz target's display-bearing scene
/// (`fuzz/scenes/every_display/scene.json`, the scene crate's every-field
/// scene, rung AH.8 for AH.4's verifier's note 3) is answered with its
/// display fields given, not null, on both endpoints, so the target's
/// seeds over it reach the given branches: each kind's fields, each body's
/// shape and each cord's width.
#[test]
fn the_fuzz_roots_display_scene_answers_its_fields_given() {
    let p = repo().join("fuzz/scenes/every_display/scene.json");
    let (app, id) = served("display-fuzz-scene", &std::fs::read_to_string(&p).unwrap());
    let run = loads(&ok(&app, "/api/run", &format!("run={id}&display=1"))).unwrap();
    let given = |j: &Json, list: &str, key: &str| -> usize {
        match j.get(list) {
            Some(Json::Array(a)) => a
                .iter()
                .filter(|x| x.get(key).is_some_and(|v| *v != Json::Null))
                .count(),
            _ => 0,
        }
    };
    assert!(given(&run, "bodies", "shape") >= 2, "the shapes");
    assert!(given(&run, "cables", "width") >= 1, "a cord's width");
    let q = format!(
        "run={id}&bends=1&couplings=1&pins=1&screws=1&contacts=1&forces=1&stops=1&display=1"
    );
    let nodes = loads(&ok(&app, "/api/nodes", &q)).unwrap();
    for (list, key) in [
        ("couplings", "face_width"),
        ("couplings", "teeth_a"),
        ("couplings", "drawn_radius_a"),
        ("couplings", "color"),
        ("pins", "diameter"),
        ("slots", "diameter"),
        ("screws", "diameter"),
        ("contacts", "color"),
        ("forces", "size"),
        ("forces", "scene_color"),
        ("stops", "depth"),
        ("stops", "color"),
    ] {
        assert!(given(&nodes, list, key) >= 1, "{list}[].{key}: not given");
    }
    let wraps = match nodes.get("cables") {
        Some(Json::Array(c)) => c
            .iter()
            .filter_map(|c| match c.get("nodes") {
                Some(Json::Array(n)) => Some(n.clone()),
                _ => None,
            })
            .flatten()
            .filter(|n| {
                ["width", "length"]
                    .iter()
                    .any(|k| n.get(k).is_some_and(|v| *v != Json::Null))
            })
            .count(),
        _ => 0,
    };
    assert!(wraps >= 2, "a wrap's width and a drum's length");
    println!("the fuzz root's display scene: every kind's fields given on both endpoints");
}
