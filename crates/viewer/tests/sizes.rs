//! The sizes from the scene in the viewer (rung AN.10, 2.0.0's item 4, its
//! transport): one new parameter, `sizes=1`, on `/api/nodes`, as `form`
//! (rung AN.9) was added.
//!
//! The scenes are the fuzz root that gives every display field
//! (`fuzz/scenes/every_display/scene.json`, which since AN.10 gives each
//! size too) and the scene of every size (`sizes_scene`, the one the app's
//! e2e spec draws).
//!
//! - without it, or with `sizes=0`, every answer is what it was, byte for
//!   byte;
//! - with it, each slot, contact, law, force law and coupling gains its
//!   sizes as its last fields (after `draw` when both are asked): the
//!   scene's values, null where it gives none; nothing else moves;
//! - it is read as `form` is: `-1`, `x`, empty or a fraction is 422 naming
//!   it, the words `form`'s with the name swapped;
//! - it counts in each list's cap;
//! - the app's fixture (`ui/src/fixtures/sizes.json`) is the answer for the
//!   scene of every size.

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

fn read(rel: &str) -> String {
    let p = repo().join(rel);
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// The fuzz root's every-display scene's text.
fn every_display() -> String {
    read("fuzz/scenes/every_display/scene.json")
}

/// The scene of every size (rung AN.10): a compound arbor's two gear pairs
/// (the second at its `z`), a belt, a worm, a bevel pair placed by a
/// `point`, a rack of a given `length`, a coaxial typed ratio, a slot, a
/// law, a damper and a contact, each given its size.  The app's e2e spec
/// (`ui/e2e/coupling.spec.ts`) draws this file.
fn sizes_scene() -> String {
    read("ui/e2e/fixtures/sizes.json")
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

/// Every kind `/api/nodes` answers but the twisted segments, asked
/// at once (with the display fields, the draws and the forms, so `sizes` is
/// seen after them): with `run` and `sizes`, `QUERY_PARAMS_MAX` parameters,
/// the request's bound (`config.rs`), which this test does not move.
const EVERY_KIND: &str = "&bends=1&springs=1&looks=1&couplings=1&pins=1&screws=1&joint_springs=1\
                          &contacts=1&laws=1&forces=1&stops=1&display=1&draw=1&form=1";

/// The fields `sizes=1` adds to each list's entries, in their order.
const SIZE_FIELDS: [(&str, &[&str]); 5] = [
    ("slots", &["length"]),
    ("contacts", &["size"]),
    ("laws", &["size"]),
    ("forces", &["length"]),
    ("couplings", &["kind", "length", "z", "point"]),
];

fn fields_of(list: &str) -> &'static [&'static str] {
    SIZE_FIELDS
        .iter()
        .find(|(k, _)| *k == list)
        .map_or(&[][..], |(_, f)| *f)
}

/// The answer with the size fields taken off each entry of the lists that
/// take them (so a field anywhere else would stay and differ).
fn stripped(answer: &Json) -> Json {
    let Json::Object(lists) = answer else {
        return answer.clone();
    };
    let strip = |key: &str, entry: &Json| -> Json {
        let fields = fields_of(key);
        let Json::Object(kv) = entry else {
            return entry.clone();
        };
        let n = kv.len();
        let last: Vec<&str> = kv[n - fields.len()..]
            .iter()
            .map(|(k, _)| k.as_str())
            .collect();
        assert_eq!(last, fields, "{key}: the sizes last");
        Json::Object(kv[..n - fields.len()].to_vec())
    };
    Json::Object(
        lists
            .iter()
            .map(|(key, value)| match value {
                Json::Array(items) if !fields_of(key).is_empty() => (
                    key.clone(),
                    Json::Array(items.iter().map(|e| strip(key, e)).collect()),
                ),
                other => (key.clone(), other.clone()),
            })
            .collect(),
    )
}

#[test]
fn without_it_every_answer_is_what_it_was() {
    // the most parameters this test asks: its kinds, `run` and `sizes`
    assert_eq!(
        EVERY_KIND.matches('&').count() + 2,
        involve_viewer::config::QUERY_PARAMS_MAX
    );
    for (name, text) in [("every_display", every_display()), ("sizes", sizes_scene())] {
        let (app, id) = served(&format!("sizes-without-{name}"), &text);
        let plain = ok(&app, "/api/nodes", &format!("run={id}{EVERY_KIND}"));
        let zero = ok(&app, "/api/nodes", &format!("run={id}{EVERY_KIND}&sizes=0"));
        assert_eq!(plain, zero, "{name}");
        let with = loads(&ok(
            &app,
            "/api/nodes",
            &format!("run={id}{EVERY_KIND}&sizes=1"),
        ))
        .unwrap();
        let plain = loads(&plain).unwrap();
        assert_ne!(with, plain, "{name}");
        assert_eq!(stripped(&with), plain, "{name}");
        // no kind asked: the bare answer is what it was
        let bare = ok(&app, "/api/nodes", &format!("run={id}"));
        assert_eq!(
            ok(&app, "/api/nodes", &format!("run={id}&sizes=1")),
            bare,
            "{name}"
        );
        println!(
            "{name}: {} bytes with sizes, the same less them",
            dumps(&with, &DumpOptions::compact()).len()
        );
    }
}

/// Each entry's size fields, by list and name, each after `draw`.
fn sizes_of(j: &Json) -> Vec<(String, Vec<Json>)> {
    let mut out = Vec::new();
    for (key, f) in SIZE_FIELDS {
        let Some(Json::Array(items)) = j.get(key) else {
            continue;
        };
        for item in items {
            let Json::Object(o) = item else {
                panic!("an entry")
            };
            let n = o.len();
            assert_eq!(o[n - f.len() - 1].0, "draw", "{key}: after draw");
            let name = item.get("name").and_then(Json::as_str).unwrap_or("?");
            out.push((
                format!("{key} {name}"),
                o[n - f.len()..].iter().map(|(_, v)| v.clone()).collect(),
            ));
        }
    }
    out
}

/// What the scene gives entry `name` of `list`, as `sizes=1` answers it.
fn scene_sizes(sc: &Scene, list: &str, name: &str) -> Vec<Json> {
    let td = sc.tendons.as_ref().unwrap();
    let num = |v: Option<f64>| v.map_or(Json::Null, Json::Float);
    match list {
        "slots" => vec![num(td
            .slots
            .iter()
            .find(|x| x.name == name)
            .unwrap()
            .looks
            .length)],
        "contacts" => vec![num(sc
            .scenario
            .contacts
            .iter()
            .find(|x| x.name == name)
            .unwrap()
            .looks
            .size)],
        "laws" => {
            let k = td.laws.iter().position(|x| x.name == name).unwrap();
            vec![num(td.law_looks[k].size)]
        }
        "forces" => vec![num(td
            .forces
            .iter()
            .find(|x| x.name == name)
            .unwrap()
            .looks
            .length)],
        _ => {
            let c = td.couplings.iter().find(|x| x.name == name).unwrap();
            vec![
                c.place
                    .kind
                    .map_or(Json::Null, |k| Json::Str(k.name().into())),
                num(c.looks.length),
                num(c.place.z),
                c.place.point.map_or(Json::Null, |p| {
                    Json::Array(p.iter().map(|x| Json::Float(*x)).collect())
                }),
            ]
        }
    }
}

/// With it, each entry ends with the scene's sizes, null where it gives
/// none.
#[test]
fn with_it_each_entry_ends_with_its_sizes() {
    for (name, text) in [("sizes", sizes_scene()), ("every_display", every_display())] {
        let (app, id) = served(&format!("sizes-with-{name}"), &text);
        let with = loads(&ok(
            &app,
            "/api/nodes",
            &format!("run={id}{EVERY_KIND}&sizes=1"),
        ))
        .unwrap();
        let got = sizes_of(&with);
        let sc = Scene::parse(&text, None).unwrap();
        for (k, v) in &got {
            let (list, n) = k.split_once(' ').unwrap();
            assert_eq!(v, &scene_sizes(&sc, list, n), "{name}: {k}");
            println!(
                "{name}: {k}: {}",
                dumps(&Json::Array(v.clone()), &DumpOptions::compact())
            );
        }
        // every list that takes sizes answered, and every size given is among them
        for (list, _) in SIZE_FIELDS {
            assert!(
                got.iter().any(|(k, v)| k.starts_with(&format!("{list} "))
                    && v.iter().any(|x| *x != Json::Null)),
                "{name}: a {list} entry with a size"
            );
        }
    }
    // every kind of coupling is among the scene of every size's, and one with none
    let sc = Scene::parse(&sizes_scene(), None).unwrap();
    let kinds: Vec<Option<&str>> = sc
        .tendons
        .as_ref()
        .unwrap()
        .couplings
        .iter()
        .map(|c| c.place.kind.map(involve_scene::tendons::CouplingKind::name))
        .collect();
    for (k, _) in involve_scene::tendons::COUPLING_KINDS {
        assert!(kinds.contains(&Some(k)), "{k}");
    }
    assert!(kinds.contains(&None), "a coupling of no kind");
}

/// Read as `form` is: `-1`, `x`, empty and a fraction are 422 naming
/// `sizes`, the words `form`'s with the name swapped.
#[test]
fn sizes_is_refused_by_name_as_form_is() {
    let (app, id) = served("sizes-refused", &sizes_scene());
    for bad in ["-1", "x", "", "1.5", "99999999999999999999"] {
        let (status, body) = answer(&app, "/api/nodes", &format!("run={id}&sizes={bad}"));
        let (s2, b2) = answer(&app, "/api/nodes", &format!("run={id}&form={bad}"));
        assert_eq!(status, s2, "sizes={bad}: {body}");
        if status == 422 {
            assert!(body.contains("\"sizes\""), "{bad}: {body}");
            assert_eq!(body, b2.replace("form", "sizes"), "{bad}");
        }
        println!("sizes={bad:?}: {status} {body}");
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

/// `sizes` counts in each list's cap: the answer with it, at a cap of the
/// largest list's count, answers; one under, it is refused naming the list.
#[test]
fn sizes_counts_in_each_lists_cap() {
    use involve_viewer::lay;
    let sc = Scene::parse(&sizes_scene(), None).unwrap();
    let (app, id) = served("sizes-cap", &sizes_scene());
    let q = format!("run={id}&couplings=1&pins=1&contacts=1&laws=1&forces=1");
    let with = loads(&ok(&app, "/api/nodes", &format!("{q}&sizes=1"))).unwrap();
    let plain = loads(&ok(&app, "/api/nodes", &q)).unwrap();
    let Json::Object(o) = &with else {
        panic!("an object")
    };
    let largest = o
        .iter()
        .filter(|(_, v)| matches!(v, Json::Array(_)))
        .map(|(k, v)| (k.clone(), leaves(v)))
        .max_by_key(|(_, n)| *n)
        .unwrap();
    let mut j = plain.clone();
    lay::with_sizes(&mut j, &sc, largest.1).unwrap();
    assert_eq!(j, with);
    let mut j = plain.clone();
    let (key, e) = lay::with_sizes(&mut j, &sc, largest.1 - 1).unwrap_err();
    assert_eq!(
        (key.as_str(), e.values, e.cap),
        (largest.0.as_str(), largest.1, largest.1 - 1)
    );
    println!(
        "{}: {} values with sizes, refused at a cap of {}",
        key, e.values, e.cap
    );
}

/// The protocol's words are the reader's (ground rule 4: the parameter is
/// written into `ui/PROTOCOL.md` in the same commit).
#[test]
fn the_protocol_names_the_parameter() {
    let page = read("ui/PROTOCOL.md");
    for word in [
        // rung AN.11: `[&loads=1]` after it
        "[&draw=1][&form=1][&sizes=1][&loads=1]`",
        "`sizes=1` (since 2.0.0, an addition within protocol 1)",
        "422 naming `sizes`",
        "### The sizes from the scene (`sizes=1`, since 2.0.0)",
    ] {
        assert!(page.contains(word), "{word}");
    }
}

/// The app's fixture (`ui/src/fixtures/sizes.json`, which
/// `ui/src/coupling.test.ts` decodes) is this server's own answer for the
/// scene of every size, so the two sides cannot drift.
/// `INVOLVE_WRITE_DOCS=1` writes it.
#[test]
fn the_apps_fixture_is_the_servers_answer() {
    let (app, id) = served("sizes-fixture", &sizes_scene());
    let with = loads(&ok(
        &app,
        "/api/nodes",
        &format!(
            "run={id}&couplings=1&pins=1&contacts=1&laws=1&forces=1&looks=1&display=1&draw=1\
             &form=1&sizes=1"
        ),
    ))
    .unwrap();
    let mut opts = DumpOptions::compact();
    opts.indent = Some(1);
    opts.item_sep = ",".into();
    let text = format!("{}\n", dumps(&with, &opts));
    let path = repo().join("ui/src/fixtures/sizes.json");
    if std::env::var_os("INVOLVE_WRITE_DOCS").is_some() {
        std::fs::write(&path, &text).unwrap();
    }
    assert_eq!(
        std::fs::read_to_string(&path).unwrap_or_default(),
        text,
        "ui/src/fixtures/sizes.json is not the server's answer: INVOLVE_WRITE_DOCS=1 cargo test \
         -p involve-viewer --test sizes the_apps_fixture_is_the_servers_answer"
    );
}
