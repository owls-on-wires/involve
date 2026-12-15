//! `involve check --lay` (rung AK.11 of 1.25.0, the batch's item 9): the
//! laid scene as text, held to what a run and the viewer lay.
//!
//! For every docs example with a `tendons` section, `involve check SCENE
//! --lay --json`'s document against
//!
//! - **the run's frame 0** (the owner's Q9 (a): the tension at rest is the
//!   run's first frame, no static solve): each segment's `length`, `rest`
//!   and `tension` are `tendon.npz`'s `length`, `rest` and `tension` at
//!   frame 0, column for column in `meta.segments`' order, and each
//!   contact's `gap` its `contact_gap` there, in `meta.contacts`' order;
//!   bit for bit, as the document writes each float in its shortest form
//!   that reads back to the same number;
//! - **the viewer's lay** (`involve_viewer::lay::laid`, what the viewer
//!   draws for the scene alone): each cord's nodes' places, in route order
//!   (a closed cord's first place again at its end, as its polyline
//!   closes), are `laid`'s polyline, bit for bit.
//!
//! The runs are one output interval long (`--duration` of the scene's
//! output interval): frame 0 is laid before the first step, whatever the
//! duration (`involve_tendon::prepare` sets `span` after `Solver::new`),
//! and each run's frame 0 is checked to be at t = 0.
//!
//! And a scene with no `tendons` section: `--lay` says so and exits 0, as
//! a line and as a document.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

mod common;

use std::path::{Path, PathBuf};
use std::process::Command;

use involve_scene::json::{Json, loads};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The binary's exit status, stdout and stderr.
fn involve(args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_involve"))
        .args(args)
        .output()
        .expect("the binary runs");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

/// Every docs example whose scene has a `tendons` section.
fn tendon_examples() -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(root().join("docs/examples"))
        .unwrap()
        .map(|e| e.unwrap().path().join("scene.json"))
        .filter(|p| p.is_file())
        .filter(|p| {
            let doc = common::read_json(p);
            !matches!(doc.get("tendons"), None | Some(Json::Null))
        })
        .collect();
    v.sort();
    v
}

fn arr(v: &Json) -> &[Json] {
    match v {
        Json::Array(a) => a,
        _ => panic!("not an array: {v:?}"),
    }
}

fn f(v: &Json) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("not a number: {v:?}"))
}

/// `check --lay --json` on `scene`: its document, after exit 0.
fn lay_doc(scene: &Path) -> Json {
    let s = scene.to_str().unwrap();
    let (code, out, err) = involve(&["check", s, "--lay", "--json"]);
    assert_eq!(code, 0, "{s}: check --lay --json exit {code}\n{out}\n{err}");
    loads(&out).unwrap_or_else(|e| panic!("{s}: not one JSON document ({e:?}):\n{out}"))
}

/// Each cord's nodes' places in route order (a closed cord's first again
/// at its end) are the viewer's polyline for the scene alone, bit for bit;
/// the count of places.
fn places_are_the_viewers(name: &str, scene: &Path, doc: &Json) -> usize {
    let sc = involve_scene::Scene::load(scene).unwrap();
    let laid = involve_viewer::lay::laid(&sc).expect("a tendons section");
    assert!(
        laid.exact,
        "{name}: the viewer sketched a scene the run lays"
    );
    let cables = arr(doc.get("cables").unwrap());
    assert_eq!(cables.len(), laid.routes.len(), "{name}: cords");
    let mut places = 0;
    for (c, route) in cables.iter().zip(&laid.routes) {
        let mut pts: Vec<[f64; 3]> = arr(c.get("nodes").unwrap())
            .iter()
            .flat_map(|n| arr(n.get("places").unwrap()).iter().map(common::v3))
            .collect();
        if c.get("closed") == Some(&Json::Bool(true))
            && let Some(&p0) = pts.first()
        {
            pts.push(p0);
        }
        let bits = |v: &[[f64; 3]]| -> Vec<[u64; 3]> {
            v.iter()
                .map(|p| [p[0].to_bits(), p[1].to_bits(), p[2].to_bits()])
                .collect()
        };
        assert_eq!(
            bits(&pts),
            bits(route),
            "{name}: cord {:?}'s places are not the viewer's lay:\n{pts:?}\n{route:?}",
            c.get("name")
        );
        places += pts.len();
    }
    places
}

#[test]
fn the_lay_is_the_runs_frame_0_and_the_viewers_lay() {
    let scenes = tendon_examples();
    assert!(!scenes.is_empty(), "no docs example with tendons");
    let mut contacts_seen = 0;
    let mut rows = Vec::new();
    for scene in &scenes {
        let name = scene
            .parent()
            .unwrap()
            .file_name()
            .unwrap()
            .to_string_lossy();
        let doc = lay_doc(scene);
        assert_eq!(doc.get("tendons"), Some(&Json::Bool(true)), "{name}");
        // one output interval: frame 0 and the next
        let rate = common::num(common::path(
            &common::read_json(scene),
            &["scenario", "output_rate"],
        ));
        let dur = format!("{}", 1.0 / rate);
        let run = common::run_once(scene, &["--duration", &dur]);
        assert_eq!(
            run.t.first().copied(),
            Some(0.0),
            "{name}: frame 0 at t = 0"
        );

        // the segments: length, rest and tension at frame 0, in meta.segments' order
        let segs = run.names("segments");
        let mut k = 0;
        for c in arr(doc.get("cables").unwrap()) {
            let cname = c.get("name").unwrap().as_str().unwrap();
            for (j, s) in arr(c.get("segments").unwrap()).iter().enumerate() {
                assert_eq!(segs[k], format!("{cname}:{j}"), "{name}: segment order");
                for (key, array) in [
                    ("length", "length"),
                    ("rest", "rest"),
                    ("tension", "tension"),
                ] {
                    let want = run.a(array).at(0, k);
                    let got = f(s.get(key).unwrap());
                    assert!(
                        got.to_bits() == want.to_bits(),
                        "{name}: {cname}:{j} {key} {got:e} but tendon.npz's {array} at frame 0 is {want:e}"
                    );
                }
                k += 1;
            }
        }
        assert_eq!(
            k,
            segs.len(),
            "{name}: the document's segments and meta.segments"
        );

        // the contacts: each gap is contact_gap at frame 0
        let contacts = arr(doc.get("contacts").unwrap());
        // AK.11's verifier's minor note 2 (rung AK.12): the count held whatever it
        // is, so a document that dropped every contact of a run that has some fails
        // (a run with none writes no `contacts` list in its meta)
        let in_run = match run.meta.get("contacts") {
            Some(Json::Array(a)) => a.len(),
            _ => 0,
        };
        assert_eq!(contacts.len(), in_run, "{name}: contacts, document and run");
        if !contacts.is_empty() {
            let names = run.names("contacts");
            assert_eq!(names.len(), contacts.len(), "{name}: contacts");
            for (i, c) in contacts.iter().enumerate() {
                assert_eq!(c.get("name").unwrap().as_str(), Some(names[i].as_str()));
                let want = run.a("contact_gap").at(0, i);
                let got = f(c.get("gap").unwrap());
                assert!(
                    got.to_bits() == want.to_bits(),
                    "{name}: contact {} gap {got:e} but contact_gap at frame 0 is {want:e}",
                    names[i]
                );
                contacts_seen += 1;
            }
        }

        let places = places_are_the_viewers(&name, scene, &doc);
        let cables = arr(doc.get("cables").unwrap());
        rows.push(format!(
            "{name}: {} cords, {k} segments, {places} places, {} contacts: equal",
            cables.len(),
            contacts.len()
        ));
    }
    println!("{}", rows.join("\n"));
    // the gaps' equality is tested on at least one example (17-latch's)
    assert!(contacts_seen > 0, "no docs example with a contact");
}

/// The table names every cord and its counts, and a wrap's three places.
#[test]
fn the_table_names_each_cord_and_a_wraps_three_places() {
    let scene = root().join("docs/examples/3-capstan/scene.json");
    let (code, out, err) = involve(&["check", scene.to_str().unwrap(), "--lay"]);
    assert_eq!(code, 0, "{out}\n{err}");
    print!("{out}");
    assert!(err.contains("the start checks pass"), "{err}");
    for want in [
        "the lay (a run's frame 0): 2 cords, 0 contacts",
        "cord holds: 3 nodes, 2 segments",
        "cord slips: 3 nodes, 2 segments",
        " in ",
        " marker ",
        " out ",
        "tension (N)",
    ] {
        assert!(out.contains(want), "the table lacks {want:?}:\n{out}");
    }
}

/// A scene with no `tendons` section: said, exit 0, as a line and as a
/// document with `tendons` false.
#[test]
fn a_scene_with_no_tendons_says_so_and_exits_0() {
    let scene = root().join("crates/scene/tests/fixtures/scene_v2_body.json");
    let s = scene.to_str().unwrap();
    assert!(
        common::read_json(&scene).get("tendons").is_none(),
        "the fixture has no tendons section"
    );
    let (code, out, err) = involve(&["check", s, "--lay"]);
    assert_eq!(code, 0, "{out}\n{err}");
    assert_eq!(out, format!("{s}: no tendons section: nothing is laid\n"));
    let (code, out, err) = involve(&["check", s, "--lay", "--json"]);
    assert_eq!(code, 0, "{out}\n{err}");
    let doc = loads(&out).unwrap();
    assert_eq!(doc.get("tendons"), Some(&Json::Bool(false)));
    assert_eq!(doc.get("cables"), Some(&Json::Array(Vec::new())));
    assert_eq!(doc.get("contacts"), Some(&Json::Array(Vec::new())));
}

/// 4-lever made a scene whose design check refuses and is enforced: the
/// lever driven through an angle (attempt 1's verifier's finding 1).  With
/// `force`, a magnet laid with its two ends at one point, which the tendon
/// model refuses as it lays (`involve_tendon::lay_refusals`).  The folder
/// is the test's own under the temporary directory, the meshes copied.
fn refused_lever(tag: &str, force: bool) -> PathBuf {
    let src = root().join("docs/examples/4-lever");
    let dir = std::env::temp_dir().join(format!("involve-lay-{tag}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for m in ["frame.stl", "lever.stl"] {
        std::fs::copy(src.join(m), dir.join(m)).unwrap();
    }
    let text = std::fs::read_to_string(src.join("scene.json")).unwrap();
    let mut edits = vec![
        (
            "\"involve_scene\": 3,",
            "\"involve_scene\": 3, \"design_check\": true,",
        ),
        (
            "{\"name\": \"Lever\", \"kind\": \"hinge\",",
            "{\"name\": \"Lever\", \"kind\": \"driven\",",
        ),
        (
            "{\"body\": \"Lever\", \"type\": \"motor\", \"stall_torque\": 1.5,\n     \"noload_speed\": 6, \"duty\": [[0, -1], [1, -1]]}",
            "{\"body\": \"Lever\", \"type\": \"angle\", \"angle\": [[0, 0], [1, -1.0]]}",
        ),
    ];
    if force {
        edits.push((
            "  \"tendons\": {\n",
            "  \"tendons\": {\n    \"forces\": [{\"kind\": \"magnet\", \"name\": \"catch\", \
             \"body_a\": \"Weight\", \"point_a\": [0, 0, 0], \"body_b\": \"Frame\", \
             \"point_b\": [0.173205, 0, -0.1], \"F0\": 1, \"g0\": 0.004}],\n",
        ));
    }
    let mut text = text;
    for (from, to) in edits {
        assert_eq!(
            text.matches(from).count(),
            1,
            "4-lever's scene lacks {from:?}"
        );
        text = text.replace(from, to);
    }
    let scene = dir.join("scene.json");
    std::fs::write(&scene, text).unwrap();
    scene
}

/// Under `--lay` the design check is not run, refused or not, and stdout
/// holds the lay or nothing (attempt 1's verifier's defect 1): a lay the
/// tendon model refuses is its refusal on stderr and 65, though the design
/// check, enforced, would refuse the scene (2) without `--lay`; and
/// `--design` beside `--lay` is refused by name (64), not dropped.
#[test]
fn under_lay_the_design_check_is_not_run_and_stdout_is_the_lay_or_nothing() {
    // the design check refuses the driven lever, enforced; --lay lays it
    let scene = refused_lever("design", false);
    let s = scene.to_str().unwrap();
    let (code, out, err) = involve(&["check", s, "--json"]);
    assert_eq!(code, 2, "the design check refuses:\n{out}\n{err}");
    assert!(out.contains("\"enforced\""), "{out}");
    let (code, out, err) = involve(&["check", s, "--lay", "--json"]);
    assert_eq!(code, 0, "{out}\n{err}");
    assert_eq!(loads(&out).unwrap().get("tendons"), Some(&Json::Bool(true)));
    let (code, out, err) = involve(&["check", s, "--lay", "--design"]);
    assert_eq!(code, 64, "{out}\n{err}");
    assert!(out.is_empty(), "{out}");
    assert!(err.contains("--lay does not run the design check"), "{err}");
    std::fs::remove_dir_all(scene.parent().unwrap()).unwrap();

    // and with a force laid at one point: the lay's refusal, not the design's
    let scene = refused_lever("lay", true);
    let s = scene.to_str().unwrap();
    let (code, out, err) = involve(&["check", s, "--json"]);
    assert_eq!(
        code, 2,
        "without --lay the design check speaks:\n{out}\n{err}"
    );
    for args in [
        vec!["check", s, "--lay", "--json"],
        vec!["check", s, "--lay"],
    ] {
        let (code, out, err) = involve(&args);
        println!("{args:?}: {code}\n{err}");
        assert_eq!(code, 65, "{out}\n{err}");
        assert!(out.is_empty(), "stdout is the lay or nothing:\n{out}");
        assert!(err.contains("catch"), "the refusal names the force:\n{err}");
        assert!(!err.contains("design check"), "{err}");
    }
    std::fs::remove_dir_all(scene.parent().unwrap()).unwrap();
}

/// Under `--lay --json` a start check's refusal is said on stderr only:
/// stdout is the lay or nothing.  4-lever's pad moved a millimetre off the
/// frame's mesh is refused by `guides_on_mesh` (2).
#[test]
fn under_lay_a_start_checks_refusal_is_on_stderr_only() {
    let src = root().join("docs/examples/4-lever");
    let dir = std::env::temp_dir().join(format!("involve-lay-start-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for m in ["frame.stl", "lever.stl"] {
        std::fs::copy(src.join(m), dir.join(m)).unwrap();
    }
    let text = std::fs::read_to_string(src.join("scene.json")).unwrap();
    let from = "\"point\": [0.175, 0, 0.1086603]";
    assert_eq!(text.matches(from).count(), 1);
    let scene = dir.join("scene.json");
    std::fs::write(
        &scene,
        text.replace(from, "\"point\": [0.175, 0, 0.1096603]"),
    )
    .unwrap();
    let s = scene.to_str().unwrap();
    let (code, out, _) = involve(&["check", s, "--json"]);
    assert_eq!(code, 2, "{out}");
    assert!(
        out.contains("\"refused\""),
        "without --lay the refusal's document:\n{out}"
    );
    let (code, out, err) = involve(&["check", s, "--lay", "--json"]);
    println!("{err}");
    assert_eq!(code, 2, "{out}\n{err}");
    assert!(out.is_empty(), "stdout is the lay or nothing:\n{out}");
    assert!(err.contains("guide_off_mesh"), "{err}");
    std::fs::remove_dir_all(&dir).unwrap();
}
