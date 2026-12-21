//! The scene's `draw` switches in the viewer (rung AN.8, 2.0.0's item 4,
//! its transport): one new parameter, `draw=1`, on `/api/nodes`, as
//! `display` (rung AH.4) was added.
//!
//! The scene is the fuzz root that gives every display field
//! (`fuzz/scenes/every_display/scene.json`, the scene crate's every-field
//! scene as Involve writes it), which gives `draw` on every kind, `true` on
//! some and `false` on others, and leaves it out on the rest.
//!
//! - without it, or with `draw=0`, every answer is what it was, byte for
//!   byte;
//! - with it, each entry of each kind asked gains `draw` as its last field:
//!   the scene's value where it gives one, null where it does not; a node
//!   gains it only where it is a `wrap` or a `drum`; a twisted segment
//!   never; and nothing else of the answer moves;
//! - it is read as `display` is: `-1`, `x`, empty or a fraction is 422
//!   naming it, the words `display`'s with the name swapped;
//! - it counts in each kind's cap;
//! - the app's fixture (`ui/src/fixtures/draws.json`) is this answer.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use std::path::{Path, PathBuf};

use involve_scene::Scene;
use involve_scene::json::{DumpOptions, Json, dumps, loads};
use involve_viewer::app::App;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The fuzz root's every-display scene's text.
fn every_display() -> String {
    let p = repo().join("fuzz/scenes/every_display/scene.json");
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

/// Every kind `/api/nodes` answers, asked at once (with the display
/// fields, so `draw` is seen after them).
const EVERY_KIND: &str = "&bends=1&springs=1&looks=1&twists=1&couplings=1&pins=1&screws=1\
                          &joint_springs=1&contacts=1&laws=1&forces=1&stops=1&display=1";

/// The answer with every `draw` taken off, each only where it is an
/// entry's last field (so a `draw` anywhere else would stay and differ).
fn stripped(j: &Json) -> Json {
    match j {
        Json::Object(o) => {
            let mut o: Vec<(String, Json)> =
                o.iter().map(|(k, v)| (k.clone(), stripped(v))).collect();
            if o.last().is_some_and(|(k, _)| k == "draw") {
                o.pop();
            }
            Json::Object(o)
        }
        Json::Array(a) => Json::Array(a.iter().map(stripped).collect()),
        x => x.clone(),
    }
}

/// Without `draw`, or with `draw=0`, the answer is what it was; with it,
/// the answer less each entry's last `draw` is that answer.
#[test]
fn without_it_every_answer_is_what_it_was() {
    let (app, id) = served("draws-without", &every_display());
    let plain = ok(&app, "/api/nodes", &format!("run={id}{EVERY_KIND}"));
    let zero = ok(&app, "/api/nodes", &format!("run={id}{EVERY_KIND}&draw=0"));
    assert_eq!(plain, zero);
    let with = loads(&ok(
        &app,
        "/api/nodes",
        &format!("run={id}{EVERY_KIND}&draw=1"),
    ))
    .unwrap();
    let plain = loads(&plain).unwrap();
    assert_ne!(with, plain);
    assert_eq!(stripped(&with), plain);
    // the bare answer, no kind asked, keeps its two fields and gains only the cords'
    let bare = loads(&ok(&app, "/api/nodes", &format!("run={id}&draw=1"))).unwrap();
    let Json::Object(o) = &bare else {
        panic!("an object")
    };
    let keys: Vec<&str> = o.iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(keys, ["cables", "exact"]);
    println!(
        "{} bytes with draw, the same less it",
        dumps(&with, &DumpOptions::compact()).len()
    );
}

/// Each entry's `draw`, by its list and name (a stop by its place).
fn draws_of(j: &Json) -> Vec<(String, Json)> {
    let mut out = Vec::new();
    let Json::Object(o) = j else {
        panic!("an object")
    };
    for (key, v) in o {
        let Json::Array(items) = v else { continue };
        for (i, item) in items.iter().enumerate() {
            let name = item
                .get("name")
                .and_then(Json::as_str)
                .map_or_else(|| i.to_string(), str::to_string);
            if let Some(d) = item.get("draw") {
                out.push((format!("{key} {name}"), d.clone()));
            }
            if let Some(Json::Array(nodes)) = item.get("nodes") {
                for (k, n) in nodes.iter().enumerate() {
                    if let Some(d) = n.get("draw") {
                        let t = n.get("type").and_then(Json::as_str).unwrap_or("?");
                        out.push((format!("{key} {name} node {k} {t}"), d.clone()));
                    }
                }
            }
        }
    }
    out
}

/// With it, each entry of each kind asked ends with its `draw`: the
/// scene's value (both values among them) or null; a wrap and a drum node
/// gain it and no other node does; a twisted segment never.
#[test]
fn with_it_each_entry_ends_with_its_scenes_draw() {
    let (app, id) = served("draws-with", &every_display());
    let with = loads(&ok(
        &app,
        "/api/nodes",
        &format!("run={id}{EVERY_KIND}&draw=1"),
    ))
    .unwrap();
    let got = draws_of(&with);
    let given: Vec<(&str, bool)> = got
        .iter()
        .filter_map(|(k, d)| match d {
            Json::Bool(b) => Some((k.as_str(), *b)),
            _ => None,
        })
        .collect();
    assert_eq!(
        given,
        [
            ("cables rope", true),
            ("cables rope node 2 wrap", false),
            ("cables rope node 3 drum", true),
            ("springs return", true),
            ("couplings mesh", false),
            ("pins knuckle", true),
            ("slots slot", false),
            ("screws Lead", true),
            ("joint_springs lid", false),
            ("contacts touch", true),
            ("laws lift", false),
            ("forces catch", true),
            ("stops Frame.seat|Slider.stop_face", true),
        ]
    );
    let nulls = got.iter().filter(|(_, d)| *d == Json::Null).count();
    assert!(nulls >= 10, "{nulls} entries without a draw given");
    for (k, d) in &got {
        assert!(matches!(d, Json::Bool(_) | Json::Null), "{k}: {d:?}");
        // every node that gains one is a wrap or a drum
        if k.contains(" node ") {
            assert!(k.ends_with(" wrap") || k.ends_with(" drum"), "{k}");
        }
    }
    if let Some(Json::Array(tw)) = with.get("twists") {
        assert!(!tw.is_empty() && tw.iter().all(|t| t.get("draw").is_none()));
    } else {
        panic!("the twists asked")
    }
    for (k, d) in &given {
        println!("{k}: draw {d}");
    }
    println!("{nulls} entries draw null (the scene gives none)");
}

/// Read as `display` is: `-1`, `x`, empty and a fraction are 422 naming
/// `draw`, the words `display`'s with the name swapped.
#[test]
fn draw_is_refused_by_name_as_display_is() {
    let (app, id) = served("draws-refused", &every_display());
    for bad in ["-1", "x", "", "1.5", "99999999999999999999"] {
        let (status, body) = answer(&app, "/api/nodes", &format!("run={id}&draw={bad}"));
        let (s2, b2) = answer(&app, "/api/nodes", &format!("run={id}&display={bad}"));
        assert_eq!(status, s2, "draw={bad}: {body}");
        if status == 422 {
            assert!(body.contains("\"draw\""), "{bad}: {body}");
            assert_eq!(body, b2.replace("display", "draw"), "{bad}");
        }
        println!("draw={bad:?}: {status} {body}");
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

/// `draw` counts in each kind's cap: the answer with it, at a cap of its
/// largest list's count, answers; one under, it is refused naming the list.
#[test]
fn draw_counts_in_each_kinds_cap() {
    use involve_viewer::lay;
    let sc = Scene::parse(&every_display(), None).unwrap();
    let (app, id) = served("draws-cap", &every_display());
    let with = loads(&ok(
        &app,
        "/api/nodes",
        &format!("run={id}{EVERY_KIND}&draw=1"),
    ))
    .unwrap();
    let plain = loads(&ok(&app, "/api/nodes", &format!("run={id}{EVERY_KIND}"))).unwrap();
    let Json::Object(o) = &plain else {
        panic!("an object")
    };
    let largest = o
        .iter()
        .filter(|(_, v)| matches!(v, Json::Array(_)))
        .map(|(k, _)| (k.clone(), leaves(with.get(k).unwrap())))
        .max_by_key(|(_, n)| *n)
        .unwrap();
    let mut j = plain.clone();
    lay::with_draws(&mut j, &sc, largest.1).unwrap();
    assert_eq!(j, with);
    let mut j = plain.clone();
    let (key, e) = lay::with_draws(&mut j, &sc, largest.1 - 1).unwrap_err();
    assert_eq!(
        (key.as_str(), e.values, e.cap),
        (largest.0.as_str(), largest.1, largest.1 - 1)
    );
    println!(
        "{}: {} values with draw, refused at a cap of {}",
        key, e.values, e.cap
    );
}

/// The protocol's words are the reader's (ground rule 4: the parameter is
/// written into `ui/PROTOCOL.md` in the same commit).
#[test]
fn the_protocol_names_the_parameter() {
    let page = std::fs::read_to_string(repo().join("ui/PROTOCOL.md")).unwrap();
    for word in [
        "[&display=1][&draw=1]`",
        "`draw=1` (rung AN.8, 2.0.0",
        "422 naming `draw`",
        "### The draw switches (`draw=1`, rung AN.8)",
    ] {
        assert!(page.contains(word), "{word}");
    }
}

/// The app's fixture (`ui/src/fixtures/draws.json`, which
/// `ui/src/symbols.test.ts` decodes) is this server's own answer, so the
/// two sides cannot drift.  `INVOLVE_WRITE_DOCS=1` writes it.
#[test]
fn the_apps_fixture_is_the_servers_answer() {
    let (app, id) = served("draws-fixture", &every_display());
    let with = loads(&ok(
        &app,
        "/api/nodes",
        &format!("run={id}{EVERY_KIND}&draw=1"),
    ))
    .unwrap();
    let mut opts = DumpOptions::compact();
    opts.indent = Some(1);
    opts.item_sep = ",".into();
    let text = format!("{}\n", dumps(&with, &opts));
    let path = repo().join("ui/src/fixtures/draws.json");
    if std::env::var_os("INVOLVE_WRITE_DOCS").is_some() {
        std::fs::write(&path, &text).unwrap();
    }
    assert_eq!(
        std::fs::read_to_string(&path).unwrap_or_default(),
        text,
        "ui/src/fixtures/draws.json is not the server's answer: INVOLVE_WRITE_DOCS=1 cargo test \
         -p involve-viewer --test draws the_apps_fixture_is_the_servers_answer"
    );
}
