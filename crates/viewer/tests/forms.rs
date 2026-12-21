//! The springs' drawn form in the viewer (rung AN.9, 2.0.0's item 4, its
//! transport): one new parameter, `form=1`, on `/api/nodes`, as `draw`
//! (rung AN.8) was added.
//!
//! The scenes are the fuzz root that gives every display field
//! (`fuzz/scenes/every_display/scene.json`: its spring `return` a strut, its
//! joint spring `lid` a leaf, the rest with no form) and a scene of every
//! form (`forms_scene`, the one the app's e2e spec draws).
//!
//! - without it, or with `form=0`, every answer is what it was, byte for
//!   byte;
//! - with it, each spring and joint spring gains `form`, `length`, `width`
//!   and `rod` as its last four fields (after `draw` when both are asked):
//!   the scene's values, null where it gives none; nothing else moves;
//! - it is read as `draw` is: `-1`, `x`, empty or a fraction is 422 naming
//!   it, the words `draw`'s with the name swapped;
//! - it counts in each list's cap;
//! - the app's fixture (`ui/src/fixtures/forms.json`) is the answer for the
//!   scene of every form.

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

/// Every kind `/api/nodes` answers, asked at once (with the display fields
/// and the draws, so `form` is seen after them).
const EVERY_KIND: &str = "&bends=1&springs=1&looks=1&twists=1&couplings=1&pins=1&screws=1\
                          &joint_springs=1&contacts=1&laws=1&forces=1&stops=1&display=1&draw=1";

/// The four fields `form=1` adds, in their order.
const FORM_FIELDS: [&str; 4] = ["form", "length", "width", "rod"];

/// A scene of every form (rung AN.9): a hinged lid and a slider on a fixed
/// frame, with a joint spring of each form on the lid (a helical coil given
/// its `length`, a spiral, a leaf and a strut), a pure damper on the slider,
/// and three springs between two points (a helical coil, a leaf and a
/// strut).  The app's e2e spec (`ui/e2e/spring.spec.ts`) draws this file.
const FORMS_SCENE: &str = "ui/e2e/fixtures/forms.json";

fn forms_scene() -> String {
    let p = repo().join(FORMS_SCENE);
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// The answer with the four form fields taken off each entry that ends
/// with them (so a field anywhere else would stay and differ).
fn stripped(j: &Json) -> Json {
    match j {
        Json::Object(o) => {
            let mut o: Vec<(String, Json)> =
                o.iter().map(|(k, v)| (k.clone(), stripped(v))).collect();
            let n = o.len();
            if n >= 4 && o[n - 4..].iter().map(|(k, _)| k.as_str()).eq(FORM_FIELDS) {
                o.truncate(n - 4);
            }
            Json::Object(o)
        }
        Json::Array(a) => Json::Array(a.iter().map(stripped).collect()),
        x => x.clone(),
    }
}

#[test]
fn without_it_every_answer_is_what_it_was() {
    for (name, text) in [("every_display", every_display()), ("forms", forms_scene())] {
        let (app, id) = served(&format!("forms-without-{name}"), &text);
        let plain = ok(&app, "/api/nodes", &format!("run={id}{EVERY_KIND}"));
        let zero = ok(&app, "/api/nodes", &format!("run={id}{EVERY_KIND}&form=0"));
        assert_eq!(plain, zero, "{name}");
        let with = loads(&ok(
            &app,
            "/api/nodes",
            &format!("run={id}{EVERY_KIND}&form=1"),
        ))
        .unwrap();
        let plain = loads(&plain).unwrap();
        assert_ne!(with, plain, "{name}");
        assert_eq!(stripped(&with), plain, "{name}");
        // no kind asked: the bare answer is what it was
        let bare = ok(&app, "/api/nodes", &format!("run={id}"));
        assert_eq!(
            ok(&app, "/api/nodes", &format!("run={id}&form=1")),
            bare,
            "{name}"
        );
        println!(
            "{name}: {} bytes with form, the same less it",
            dumps(&with, &DumpOptions::compact()).len()
        );
    }
}

/// Each spring's and joint spring's four form fields, by list and name.
fn forms_of(j: &Json) -> Vec<(String, Vec<Json>)> {
    let mut out = Vec::new();
    for key in ["springs", "joint_springs"] {
        let Some(Json::Array(items)) = j.get(key) else {
            continue;
        };
        for item in items {
            let Json::Object(o) = item else {
                panic!("an entry")
            };
            let n = o.len();
            let keys: Vec<&str> = o[n - 4..].iter().map(|(k, _)| k.as_str()).collect();
            assert_eq!(keys, FORM_FIELDS, "{key}: the form's fields last");
            // after `draw`
            assert_eq!(o[n - 5].0, "draw", "{key}: after draw");
            let name = item.get("name").and_then(Json::as_str).unwrap_or("?");
            out.push((
                format!("{key} {name}"),
                o[n - 4..].iter().map(|(_, v)| v.clone()).collect(),
            ));
        }
    }
    out
}

/// With it, each spring and joint spring ends with the scene's form and
/// sizes, null where it gives none.
#[test]
fn with_it_each_spring_ends_with_its_form() {
    let (app, id) = served("forms-with", &forms_scene());
    let with = loads(&ok(
        &app,
        "/api/nodes",
        &format!("run={id}{EVERY_KIND}&form=1"),
    ))
    .unwrap();
    let got = forms_of(&with);
    let sc = Scene::parse(&forms_scene(), None).unwrap();
    let td = sc.tendons.as_ref().unwrap();
    assert_eq!(got.len(), td.springs.len() + td.joint_springs.len());
    let num = |v: Option<f64>| v.map_or(Json::Null, Json::Float);
    for (k, v) in &got {
        let (list, name) = k.split_once(' ').unwrap();
        let x = if list == "springs" {
            &td.springs.iter().find(|s| s.name == name).unwrap().shape
        } else {
            &td.joint_springs
                .iter()
                .find(|s| s.name == name)
                .unwrap()
                .shape
        };
        let want = vec![
            x.form.map_or(Json::Null, |f| Json::Str(f.name().into())),
            num(x.length),
            num(x.width),
            num(x.rod),
        ];
        assert_eq!(v, &want, "{k}");
        println!(
            "{k}: {}",
            dumps(&Json::Array(v.clone()), &DumpOptions::compact())
        );
    }
    // every form is among them, and a spring with none
    for f in ["helical", "spiral", "leaf", "strut"] {
        assert!(got.iter().any(|(_, v)| v[0] == Json::Str(f.into())), "{f}");
    }
    assert!(
        got.iter().any(|(_, v)| v[0] == Json::Null),
        "a spring with no form"
    );
    // the every-display scene's two
    let (app, id) = served("forms-with-every", &every_display());
    let with = loads(&ok(
        &app,
        "/api/nodes",
        &format!("run={id}{EVERY_KIND}&form=1"),
    ))
    .unwrap();
    let got = forms_of(&with);
    let given: Vec<&str> = got
        .iter()
        .filter(|(_, v)| v[0] != Json::Null)
        .map(|(k, _)| k.as_str())
        .collect();
    assert_eq!(given, ["springs return", "joint_springs lid"]);
}

/// Read as `draw` is: `-1`, `x`, empty and a fraction are 422 naming
/// `form`, the words `draw`'s with the name swapped.
#[test]
fn form_is_refused_by_name_as_draw_is() {
    let (app, id) = served("forms-refused", &forms_scene());
    for bad in ["-1", "x", "", "1.5", "99999999999999999999"] {
        let (status, body) = answer(&app, "/api/nodes", &format!("run={id}&form={bad}"));
        let (s2, b2) = answer(&app, "/api/nodes", &format!("run={id}&draw={bad}"));
        assert_eq!(status, s2, "form={bad}: {body}");
        if status == 422 {
            assert!(body.contains("\"form\""), "{bad}: {body}");
            assert_eq!(body, b2.replace("draw", "form"), "{bad}");
        }
        println!("form={bad:?}: {status} {body}");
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

/// `form` counts in each list's cap: the answer with it, at a cap of the
/// largest list's count, answers; one under, it is refused naming the list.
#[test]
fn form_counts_in_each_lists_cap() {
    use involve_viewer::lay;
    let sc = Scene::parse(&forms_scene(), None).unwrap();
    let (app, id) = served("forms-cap", &forms_scene());
    let q = format!("run={id}&springs=1&joint_springs=1");
    let with = loads(&ok(&app, "/api/nodes", &format!("{q}&form=1"))).unwrap();
    let plain = loads(&ok(&app, "/api/nodes", &q)).unwrap();
    let largest = ["springs", "joint_springs", "cables"]
        .iter()
        .map(|k| ((*k).to_string(), leaves(with.get(k).unwrap())))
        .max_by_key(|(_, n)| *n)
        .unwrap();
    let mut j = plain.clone();
    lay::with_forms(&mut j, &sc, largest.1).unwrap();
    assert_eq!(j, with);
    let mut j = plain.clone();
    let (key, e) = lay::with_forms(&mut j, &sc, largest.1 - 1).unwrap_err();
    assert_eq!(
        (key.as_str(), e.values, e.cap),
        (largest.0.as_str(), largest.1, largest.1 - 1)
    );
    println!(
        "{}: {} values with form, refused at a cap of {}",
        key, e.values, e.cap
    );
}

/// The protocol's words are the reader's (ground rule 4: the parameter is
/// written into `ui/PROTOCOL.md` in the same commit).
#[test]
fn the_protocol_names_the_parameter() {
    let page = std::fs::read_to_string(repo().join("ui/PROTOCOL.md")).unwrap();
    for word in [
        // rung AN.10: `[&sizes=1]` after it; rung AN.11: `[&loads=1]` last
        "[&draw=1][&form=1][&sizes=1][&loads=1]`",
        "`form=1` (rung AN.9, 2.0.0",
        "422 naming `form`",
        "### The springs' forms (`form=1`, rung AN.9)",
    ] {
        assert!(page.contains(word), "{word}");
    }
}

/// The app's fixture (`ui/src/fixtures/forms.json`, which
/// `ui/src/spring.test.ts` decodes) is this server's own answer for the
/// scene of every form, so the two sides cannot drift.
/// `INVOLVE_WRITE_DOCS=1` writes it.
#[test]
fn the_apps_fixture_is_the_servers_answer() {
    let (app, id) = served("forms-fixture", &forms_scene());
    let with = loads(&ok(
        &app,
        "/api/nodes",
        &format!("run={id}&springs=1&looks=1&joint_springs=1&draw=1&form=1"),
    ))
    .unwrap();
    let mut opts = DumpOptions::compact();
    opts.indent = Some(1);
    opts.item_sep = ",".into();
    let text = format!("{}\n", dumps(&with, &opts));
    let path = repo().join("ui/src/fixtures/forms.json");
    if std::env::var_os("INVOLVE_WRITE_DOCS").is_some() {
        std::fs::write(&path, &text).unwrap();
    }
    assert_eq!(
        std::fs::read_to_string(&path).unwrap_or_default(),
        text,
        "ui/src/fixtures/forms.json is not the server's answer: INVOLVE_WRITE_DOCS=1 cargo test \
         -p involve-viewer --test forms the_apps_fixture_is_the_servers_answer"
    );
}
