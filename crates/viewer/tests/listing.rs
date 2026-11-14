//! The run listing on a scene that opening it would refuse (GOAL.md, rung
//! M.6, walk 3's finding 2): the stranger's `typo3.json`, whose joint has
//! a field the format does not have (`muu`), was listed as "a scene alone,
//! 2 bodies, 1 cable" and refused only once opened.  The listing now reads
//! a scene alone as opening it reads it, a folder's file and an
//! `.iscene`'s, and lists one it refuses with the refusal as its `error`
//! (the field, what was found and what was expected; not the file's
//! absolute path), which the tree greys with the reason on hover.  A scene
//! that reads is listed as before, and opening the refused one answers 422
//! with the same refusal.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    clippy::many_single_char_names,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

use involve_scene::json::{Json, loads};
use involve_viewer::app::App;

/// The stranger's scene that ran (its joint names its parent), as written.
const GOOD: &str = r#"{"involve_scene": 3, "bodies": [{"name": "Anchor", "kind": "fixed"}, {"name": "Block", "kind": "slide", "position": [0.173205, 0.0, -0.1], "axis": [0.866025, 0.0, -0.5], "mass": 0.5}], "scenario": {"duration": 0.5, "output_rate": 400}, "solver": {"mode": "tendon"}, "tendons": {"cables": [{"name": "tether", "EA": 100.0, "diameter": 0.001, "slack": 0.005, "break_load": 3.0, "nodes": [{"type": "end", "body": "Anchor", "point": [0, 0, 0]}, {"type": "end", "body": "Block", "point": [0, 0, 0]}]}], "joints": [{"body": "Block", "parent": "Anchor", "mu": 0.3}]}}"#;

fn entry<'a>(runs: &'a [Json], id: &str) -> &'a Json {
    runs.iter()
        .find(|r| r.get("id").and_then(Json::as_str) == Some(id))
        .unwrap_or_else(|| panic!("{id} not listed"))
}

#[test]
fn a_scene_opening_would_refuse_is_listed_with_the_refusal() {
    let root = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "listing_refused");
    // the stranger's typo3.json: the same scene with "muu" beside "mu"
    let typo = GOOD.replace("\"mu\": 0.3}", "\"mu\": 0.3, \"muu\": 0.3}");
    assert_ne!(typo, GOOD);
    for (folder, text) in [("good", GOOD), ("typo", typo.as_str())] {
        std::fs::create_dir_all(root.join(folder)).unwrap();
        std::fs::write(root.join(folder).join("scene.json"), text).unwrap();
    }
    // the same two as .iscene containers
    for (name, text) in [("good", GOOD), ("typo", typo.as_str())] {
        let members = involve_container::scene_container_members(
            name,
            vec![(
                involve_container::SCENE.to_string(),
                text.as_bytes().to_vec(),
            )],
        );
        involve_container::write(&root.join(format!("{name}.iscene")), &members).unwrap();
    }
    let app = App::new(std::slice::from_ref(&root), None);
    let r = app.handle("GET", "/api/runs", "");
    assert_eq!(r.status, 200);
    let doc = loads(std::str::from_utf8(&r.body).unwrap()).unwrap();
    let Some(Json::Array(runs)) = doc.get("runs") else {
        panic!("no runs")
    };
    let shown = root.to_string_lossy().into_owned();
    for (good, typo) in [
        ("0/good/scene.json", "0/typo/scene.json"),
        ("0/good.iscene", "0/typo.iscene"),
    ] {
        let g = entry(runs, good);
        assert_eq!(g.get("error"), None, "{good}");
        assert_eq!(g.get("kind").and_then(Json::as_str), Some("scene"));
        assert_eq!(g.get("bodies"), Some(&Json::Int(2)));
        let t = entry(runs, typo);
        assert_eq!(t.get("kind").and_then(Json::as_str), Some("scene"));
        let e = t
            .get("error")
            .and_then(Json::as_str)
            .unwrap_or_else(|| panic!("{typo}: listed with no error"));
        assert!(
            e.starts_with("SceneError: tendons.joints[0](Block)") && e.contains("muu"),
            "{typo}: {e}"
        );
        assert!(
            !e.contains(&shown),
            "{typo}: the reason names the file's path: {e}"
        );
        // opening it: 422, the same refusal
        let q = format!("run={}", typo.replace('/', "%2F"));
        let o = app.handle("GET", "/api/run", &q);
        assert_eq!(o.status, 422, "{typo}");
        let body = String::from_utf8_lossy(&o.body).into_owned();
        let said = e.trim_start_matches("SceneError: ");
        assert!(
            body.contains(&said.replace('"', "\\\"")),
            "{typo}: opening says {body}, the listing {e}"
        );
    }
    let _ = std::fs::remove_dir_all(&root);
}
