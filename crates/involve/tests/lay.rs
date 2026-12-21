//! `involve check --lay` (rung AK.11 of 1.25.0, the batch's item 9): the
//! laid scene as text, held to what a run and the viewer lay.
//!
//! For every docs example with a `tendons` section (since rung AN.6 every
//! one: version 19 has the tendon model alone), `involve check SCENE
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
//! And a scene with no `tendons` section: `--lay` said so and exited 0, as
//! a line and as a document; since rung AN.6 (version 19: one mode, no
//! `tendons` section, an earlier version refused by name) a scene with no
//! element lays nothing and exits 0.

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

/// Every docs example whose scene has a `tendons` section: since rung AN.6
/// (version 19, which has no `tendons` section and one mode) every scene the
/// reader takes has the tendon model, so it is every example whose read
/// scene has one (`Scene::tendons`), each of them as the files stand.
fn tendon_examples() -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(root().join("docs/examples"))
        .unwrap()
        .map(|e| e.unwrap().path().join("scene.json"))
        .filter(|p| p.is_file())
        .filter(|p| {
            involve_scene::Scene::load(p)
                .unwrap_or_else(|e| panic!("{}: {e}", p.display()))
                .tendons
                .is_some()
        })
        .collect();
    v.sort();
    v
}

/// The scene file at `p` as one line (rung AN.6: the repository's scenes
/// are written by version 19's writer, one item a line; a test's text edit
/// is made on the compact form, `", "` and `": "` as the old files wrote
/// them).
fn compact_text(p: &Path) -> String {
    involve_scene::json::dumps(
        &common::read_json(p),
        &involve_scene::json::DumpOptions::compact(),
    )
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
    let cables = arr(doc.get("cords").unwrap());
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
    let mut springs_seen = [0; 2];
    let mut rows = Vec::new();
    for scene in &scenes {
        let name = scene
            .parent()
            .unwrap()
            .file_name()
            .unwrap()
            .to_string_lossy();
        let doc = lay_doc(scene);
        // no `tendons` key since rung AN.7: every version-19 scene has the model
        assert_eq!(doc.get("tendons"), None, "{name}");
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
        for c in arr(doc.get("cords").unwrap()) {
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
        // (rung AK.13b: the count is run.names("contacts")' itself, held before
        // any contact is read, none where the meta has no list)
        let names = match run.meta.get("contacts") {
            Some(Json::Array(_)) => run.names("contacts"),
            _ => Vec::new(),
        };
        assert_eq!(
            contacts.len(),
            names.len(),
            "{name}: contacts, document and run"
        );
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

        let [point, bumpers] = springs_are_frame_0(&name, scene, &run, &doc);
        springs_seen[0] += point;
        springs_seen[1] += bumpers;

        let places = places_are_the_viewers(&name, scene, &doc);
        let cables = arr(doc.get("cords").unwrap());
        rows.push(format!(
            "{name}: {} cords, {k} segments, {places} places, {} contacts: equal",
            cables.len(),
            contacts.len()
        ));
    }
    println!("{}", rows.join("\n"));
    // the gaps' equality is tested on at least one example (17-latch's)
    assert!(contacts_seen > 0, "no docs example with a contact");
    // rung AM.17: a point spring (10-spring's) and a bumper (22-lid's) at least
    assert!(
        springs_seen[0] > 0 && springs_seen[1] > 0,
        "no docs example with a point spring and one with a bumper: {springs_seen:?}"
    );
}

/// Rung AM.17: a bumper pushing at the lay.  22-lid's `pad` is laid open
/// (its tension 0, which any reading of the lay would give), so the scene
/// is copied with the pad's `rest_length` replaced by a `preload` P (its
/// push at the lay, N): the lay's tension is then -P (a push, negative),
/// to the rounding of L0 = L + P / k, and it is `force_law_force`'s frame 0
/// within `newton_tol`, bit for bit.  The copy lives under the temporary
/// directory, never beside the example.
#[test]
fn a_bumper_pushing_at_the_lay_is_its_preload_and_frame_0() {
    let src = root().join("docs/examples/22-lid/scene.json");
    let text = std::fs::read_to_string(&src).unwrap();
    let preload = 0.5;
    let from = "\"rest_length\": 0.005";
    assert_eq!(
        text.matches(from).count(),
        1,
        "22-lid's pad is laid by rest_length"
    );
    let dir = std::env::temp_dir().join(format!("involve-lay-bumper-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let scene = dir.join("scene.json");
    std::fs::write(
        &scene,
        text.replace(from, &format!("\"preload\": {preload}")),
    )
    .unwrap();
    let doc = lay_doc(&scene);
    let pad = arr(doc.get("springs").unwrap())
        .iter()
        .find(|s| s.get("name").and_then(Json::as_str) == Some("pad"))
        .unwrap();
    let (p, l, rest) = (
        f(pad.get("tension").unwrap()),
        f(pad.get("length").unwrap()),
        f(pad.get("rest").unwrap()),
    );
    let sc = common::read_json(&scene);
    let k = arr(common::path(&sc, &["tendons", "forces"]))
        .iter()
        .find(|s| s.get("name").and_then(Json::as_str) == Some("pad"))
        .map(|s| common::num(s.get("stiffness").unwrap()))
        .unwrap();
    println!(
        "pad pushed: tension {p:e} N (preload {preload}), length {l:e} m, rest {rest:e} m, k {k}"
    );
    // P = k (L - L0) with L0 = L + preload / k: -preload to L's rounding times k
    assert!(
        (p + preload).abs() <= 4.0 * f64::EPSILON * k * rest.max(l),
        "the pushed pad's tension {p:e} is not -{preload}"
    );
    assert!(rest > l, "a pushed bumper is shorter than its rest");
    let dur = format!(
        "{}",
        1.0 / common::num(common::path(&sc, &["scenario", "output_rate"]))
    );
    let run = common::run_once(&scene, &["--duration", &dur]);
    let [_, bumpers] = springs_are_frame_0("22-lid pushed", &scene, &run, &doc);
    assert_eq!(bumpers, 1);
    let _ = std::fs::remove_dir_all(&dir);
}

/// The scene's `newton_tol` (N), or the engine's default: in version 19's
/// `solver` (rung AN.6; the old layout's `tendons.settings`).
fn newton_tol(scene: &Path) -> f64 {
    common::read_json(scene)
        .get("solver")
        .and_then(|s| s.get("newton_tol"))
        .and_then(Json::as_f64)
        .unwrap_or(involve_geom::consts::NEWTON_TOL)
}

/// Rung AM.17 (the pass line): the document's `springs` are tendon.npz's
/// point springs (`meta.springs`, kind `spring`, `spring_force` and
/// `spring_length`) then its force laws (`meta.forces`, each its kind,
/// `force_law_force` and `force_law_length`), in that order, each one's
/// `tension` and `length` its arrays' frame 0 within the scene's
/// `newton_tol` (and bit for bit, as both are one evaluation's, printed);
/// its `length` the distance between its two `places`; its `rest` a
/// spring's or a bumper's (null for a magnet or a damper).  The count of
/// point springs and of bumpers checked.
fn springs_are_frame_0(name: &str, scene: &Path, run: &common::Run, doc: &Json) -> [usize; 2] {
    let tol = newton_tol(scene);
    let mut want: Vec<(String, String, f64, f64)> = Vec::new();
    if let Some(Json::Array(_)) = run.meta.get("springs") {
        for (i, n) in run.names("springs").into_iter().enumerate() {
            let (p, l) = (
                run.a("spring_force").at(0, i),
                run.a("spring_length").at(0, i),
            );
            want.push((n, "spring".into(), p, l));
        }
    }
    if let Some(Json::Array(forces)) = run.meta.get("forces") {
        for (i, f) in forces.iter().enumerate() {
            let s = |k: &str| f.get(k).and_then(Json::as_str).unwrap().to_string();
            let p = run.a("force_law_force").at(0, i);
            let l = run.a("force_law_length").at(0, i);
            want.push((s("name"), s("kind"), p, l));
        }
    }
    let got = arr(doc.get("springs").unwrap());
    assert_eq!(got.len(), want.len(), "{name}: springs, document and run");
    let mut seen = [0; 2];
    for (sp, (wname, wkind, wp, wl)) in got.iter().zip(&want) {
        let str_of = |k: &str| sp.get(k).and_then(Json::as_str).unwrap();
        assert_eq!(str_of("name"), wname, "{name}: spring order");
        assert_eq!(str_of("kind"), wkind, "{name}: {wname}'s kind");
        let (tension, length) = (f(sp.get("tension").unwrap()), f(sp.get("length").unwrap()));
        println!(
            "{name}: {wkind} {wname}: tension {tension:e} N, npz frame 0 {wp:e} N (diff {:e}, \
             newton_tol {tol:e}); length {length:e} m, npz {wl:e} m",
            (tension - wp).abs()
        );
        assert!(
            (tension - wp).abs() <= tol,
            "{name}: {wname}'s tension {tension:e} but npz {wp:e}"
        );
        assert!(
            tension.to_bits() == wp.to_bits() && length.to_bits() == wl.to_bits(),
            "{name}: {wname} is not frame 0's evaluation bit for bit"
        );
        let ends: Vec<[f64; 3]> = arr(sp.get("places").unwrap())
            .iter()
            .map(common::v3)
            .collect();
        let [from, to] = ends[..] else {
            panic!("{name}: {wname} has not two ends")
        };
        let apart = (0..3)
            .map(|k| (to[k] - from[k]).powi(2))
            .sum::<f64>()
            .sqrt();
        assert!(
            (apart - length).abs() <= 4.0 * f64::EPSILON * length.max(1.0),
            "{name}: {wname}'s ends are {apart:e} m apart but its length is {length:e}"
        );
        let rest = sp.get("rest").unwrap();
        match wkind.as_str() {
            "magnet" | "damper" => assert_eq!(rest, &Json::Null, "{name}: {wname}'s rest"),
            _ => assert!(f(rest) > 0.0, "{name}: {wname}'s rest {rest:?}"),
        }
        match wkind.as_str() {
            "spring" => seen[0] += 1,
            "bumper" => seen[1] += 1,
            _ => {}
        }
    }
    seen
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
        "the lay (a run's frame 0): 2 cords, 0 contacts, 0 springs",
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

/// Rung AM.17 (the pass line's springs section): on every docs example
/// with a point spring or a force law, the table's springs section has a
/// row a spring in `--lay --json`'s order, with its name, its kind, its
/// bodies (the world's written `(world)`), its length, rest (`-` for none)
/// and tension in the table's digits, and its two ends' rows; and the
/// header counts them.  10-spring's and 22-lid's (a bumper) printed.
#[test]
fn the_table_has_a_springs_section_with_each_springs_rest_length_and_tension() {
    let mut kinds = std::collections::BTreeSet::new();
    for scene in tendon_examples() {
        let doc = lay_doc(&scene);
        let springs = arr(doc.get("springs").unwrap());
        let s = scene.to_str().unwrap();
        let (code, out, err) = involve(&["check", s, "--lay"]);
        assert_eq!(code, 0, "{out}\n{err}");
        let n = springs.len();
        let counted = if n == 1 {
            "1 spring".to_string()
        } else {
            format!("{n} springs")
        };
        assert!(
            out.lines().next().unwrap().ends_with(&counted),
            "{s}: {out}"
        );
        if springs.is_empty() {
            assert!(!out.contains("tension (N)\n  spring"), "{s}: {out}");
            continue;
        }
        if s.contains("10-spring") || s.contains("22-lid") {
            print!("{out}");
        }
        let section = &out[out
            .find("\n  spring ")
            .unwrap_or_else(|| panic!("{s}: no springs section:\n{out}"))..];
        let rows: Vec<&str> = section.lines().skip(2).take(n).collect();
        for (sp, row) in springs.iter().zip(&rows) {
            let word = |k: &str| sp.get(k).and_then(Json::as_str).unwrap().to_string();
            let bodies = arr(sp.get("bodies").unwrap());
            let b = bodies[1].as_str().unwrap_or("(world)");
            let rest = match sp.get("rest").unwrap() {
                Json::Null => "-".to_string(),
                r => format!("{:.6e}", f(r)),
            };
            let cells: Vec<&str> = row.split_whitespace().collect();
            let want = [
                word("name"),
                word("kind"),
                bodies[0].as_str().unwrap().to_string(),
                b.to_string(),
                format!("{:.6e}", f(sp.get("length").unwrap())),
                rest,
                format!("{:.6e}", f(sp.get("tension").unwrap())),
            ];
            assert_eq!(cells, want, "{s}: the row {row:?}");
            kinds.insert(word("kind"));
            for (end, p) in ["a", "b"].iter().zip(arr(sp.get("places").unwrap())) {
                let p = common::v3(p);
                let line = format!(
                    "{} {end} {:.6e} {:.6e} {:.6e}",
                    word("name"),
                    p[0],
                    p[1],
                    p[2]
                );
                assert!(
                    section
                        .lines()
                        .any(|l| l.split_whitespace().collect::<Vec<_>>().join(" ") == line),
                    "{s}: no end row {line:?}:\n{section}"
                );
            }
        }
    }
    for k in ["spring", "bumper"] {
        assert!(
            kinds.contains(k),
            "no docs example's table has a {k}: {kinds:?}"
        );
    }
}

/// A scene of version 19 with nothing the tendon model lays: a hinge and
/// its drive, no element (what an old scene with no `tendons` section and a
/// drive migrates to), written as `dir/scene.json`.
fn bare_scene(dir: &Path) -> PathBuf {
    std::fs::create_dir_all(dir).unwrap();
    let scene = dir.join("scene.json");
    std::fs::write(
        &scene,
        r#"{"involve_scene": 19,
 "bodies": [{"name": "Frame", "kind": "fixed"},
  {"name": "Arm", "kind": "hinge", "parent": "Frame", "axis": [0, 0, 1],
   "position": [0, 0, 0], "mass": 1, "inertia": [1, 0, 0, 0, 1, 0, 0, 0, 1]}],
 "drives": [{"body": "Arm", "type": "angle", "angle": [[0, 0], [1, 1]]}],
 "scenario": {"duration": 0.1}}
"#,
    )
    .unwrap();
    scene
}

/// A scene with no `tendons` section was said, exit 0, as a line and as a
/// document with `tendons` false.  Since rung AN.6 there is no such input:
/// version 19 has one mode and no `tendons` section, and the commands
/// refuse a scene of versions 1 to 18 (the fixture, version 2 with bodies
/// alone) by name with the remedy `involve migrate`, 65; a version-19 scene
/// with no element (a hinge and its drive, [`bare_scene`]) has the tendon
/// model and lays nothing: no cord, contact or spring, exit 0, as a line and
/// as a document with its lists empty (rung AN.7: `cords`, no `tendons` key).
#[test]
fn a_scene_with_no_tendons_says_so_and_exits_0() {
    let scene = root().join("crates/scene/tests/fixtures/scene_v2_body.json");
    let s = scene.to_str().unwrap();
    assert!(
        common::read_json(&scene).get("tendons").is_none(),
        "the fixture has no tendons section"
    );
    for args in [
        vec!["check", s, "--lay"],
        vec!["check", s, "--lay", "--json"],
    ] {
        let (code, out, err) = involve(&args);
        assert_eq!(code, 65, "{out}\n{err}");
        assert!(out.is_empty(), "{out}");
        assert!(
            err.contains("involve_scene") && err.contains(&format!("involve migrate {s}")),
            "{err}"
        );
    }
    let dir = std::env::temp_dir().join(format!("involve-lay-bare-{}", std::process::id()));
    let scene = bare_scene(&dir);
    let s = scene.to_str().unwrap();
    let (code, out, err) = involve(&["check", s, "--lay"]);
    assert_eq!(code, 0, "{out}\n{err}");
    assert!(
        out.ends_with(&format!(
            "{s}: the lay (a run's frame 0): 0 cords, 0 contacts, 0 springs\n"
        )),
        "{out}"
    );
    let (code, out, err) = involve(&["check", s, "--lay", "--json"]);
    assert_eq!(code, 0, "{out}\n{err}");
    let doc = loads(&out).unwrap();
    assert_eq!(doc.get("tendons"), None);
    assert_eq!(doc.get("cords"), Some(&Json::Array(Vec::new())));
    assert_eq!(doc.get("contacts"), Some(&Json::Array(Vec::new())));
    assert_eq!(doc.get("springs"), Some(&Json::Array(Vec::new())));
    let _ = std::fs::remove_dir_all(&dir);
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
    // version 19's layout (rung AN.6), edited on the scene's compact form:
    // the force list at the top level, the drive as the writer writes it
    // (its `stall_fraction` written out)
    let text = compact_text(&src.join("scene.json"));
    let mut edits = vec![
        (
            "\"involve_scene\": 19,",
            "\"involve_scene\": 19, \"design_check\": true,",
        ),
        (
            "{\"name\": \"Lever\", \"kind\": \"hinge\",",
            "{\"name\": \"Lever\", \"kind\": \"driven\",",
        ),
        (
            "{\"body\": \"Lever\", \"type\": \"motor\", \"stall_torque\": 1.5, \
             \"noload_speed\": 6, \"duty\": [[0, -1], [1, -1]], \"stall_fraction\": 0.05}",
            "{\"body\": \"Lever\", \"type\": \"angle\", \"angle\": [[0, 0], [1, -1.0]]}",
        ),
    ];
    if force {
        edits.push((
            "\"cords\": [",
            "\"forces\": [{\"kind\": \"magnet\", \"name\": \"catch\", \
             \"body_a\": \"Weight\", \"point_a\": [0, 0, 0], \"body_b\": \"Frame\", \
             \"point_b\": [0.173205, 0, -0.1], \"F0\": 1, \"g0\": 0.004}], \"cords\": [",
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
    assert!(matches!(
        loads(&out).unwrap().get("cords"),
        Some(Json::Array(_))
    ));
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
    // the scene's compact form (rung AN.6: the file is written one item a line)
    let text = compact_text(&src.join("scene.json"));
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

// ---- rung AK.12: `--lay-svg FILE`, the lay drawn ----

/// One element of the picture: its tag name, the view it is in (its
/// `data-view`, `data-across` and `data-up`), and the tag's text.
struct Element {
    name: String,
    view: Option<(String, usize, usize)>,
    tag: String,
}

/// An attribute's value in one tag's text.
fn attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let key = format!(" {name}=\"");
    let i = tag.find(&key)? + key.len();
    let j = tag[i..].find('"')? + i;
    Some(&tag[i..j])
}

fn axis(name: &str) -> usize {
    ["x", "y", "z"]
        .iter()
        .position(|a| *a == name)
        .unwrap_or_else(|| panic!("not an axis: {name}"))
}

/// The picture's elements in order, each with the view it sits in.
fn elements(svg: &str) -> Vec<Element> {
    let mut view = None;
    let mut v = Vec::new();
    for piece in svg.split('<').skip(1) {
        let tag = piece.split('>').next().unwrap().to_string();
        let name = tag
            .split(|c: char| c.is_whitespace() || c == '/')
            .next()
            .unwrap()
            .to_string();
        if name == "g"
            && let Some(n) = attr(&tag, "data-view")
        {
            view = Some((
                n.to_string(),
                axis(attr(&tag, "data-across").unwrap()),
                axis(attr(&tag, "data-up").unwrap()),
            ));
        }
        v.push(Element {
            name,
            view: view.clone(),
            tag,
        });
    }
    v
}

fn nums(s: &str) -> Vec<f64> {
    s.split([' ', ','])
        .filter(|x| !x.is_empty())
        .map(|x| x.parse::<f64>().unwrap_or_else(|e| panic!("{x:?}: {e}")))
        .collect()
}

/// The three views the help names, in its words: front (x across, z up),
/// top (x, y), side (y, z).
const VIEWS: [(&str, usize, usize); 3] = [("front", 0, 2), ("top", 0, 1), ("side", 1, 2)];

/// `--lay-svg`'s picture against `--lay --json`'s document (the pass line):
/// three views, as the help names them; in each, a cord's `<polyline>`
/// points are its places (a closed cord's first again at its end) under
/// the view's projection, bit for bit; each curved node (a wrap's three
/// places, or a drum) has its circle, and its places mapped back through
/// the circle's matrix are on the unit circle (seen edge-on, on its
/// segment); each spring and force law (rung AM.17) a `<line>` between its
/// two ends projected, bit for bit; no raster.  The count of polyline
/// points, circles and spring lines checked.
fn the_picture_is_the_documents(name: &str, svg: &str, doc: &Json) -> (usize, usize, usize) {
    assert!(svg.starts_with("<?xml"), "{name}: not an SVG document");
    for raster in ["<image", "data:", "base64", "<foreignObject"] {
        assert!(!svg.contains(raster), "{name}: the picture holds {raster}");
    }
    let els = elements(svg);
    let views: Vec<(String, usize, usize)> = els
        .iter()
        .filter(|e| e.name == "g" && attr(&e.tag, "data-view").is_some())
        .map(|e| e.view.clone().unwrap())
        .collect();
    let want: Vec<(String, usize, usize)> = VIEWS
        .iter()
        .map(|(n, h, v)| ((*n).to_string(), *h, *v))
        .collect();
    assert_eq!(views, want, "{name}: the views");
    let cables = arr(doc.get("cords").unwrap());
    let springs: &[Json] = doc.get("springs").map_or(&[], arr);
    let (mut points, mut circles, mut spring_lines) = (0, 0, 0);
    for (view, h, v) in &want {
        let here = |kind: &str| -> Vec<&Element> {
            els.iter()
                .filter(|e| e.name == kind && e.view.as_ref().is_some_and(|w| &w.0 == view))
                .collect()
        };
        let lines = here("polyline");
        assert_eq!(
            lines.len(),
            cables.len(),
            "{name} {view}: one polyline a cord"
        );
        for (ci, (c, el)) in cables.iter().zip(&lines).enumerate() {
            assert_eq!(attr(&el.tag, "data-cord"), Some(ci.to_string().as_str()));
            let mut want: Vec<[u64; 2]> = arr(c.get("nodes").unwrap())
                .iter()
                .flat_map(|n| arr(n.get("places").unwrap()).iter().map(common::v3))
                .map(|p| [p[*h].to_bits(), p[*v].to_bits()])
                .collect();
            if c.get("closed") == Some(&Json::Bool(true))
                && let Some(&p0) = want.first()
            {
                want.push(p0);
            }
            let got: Vec<[u64; 2]> = nums(attr(&el.tag, "points").unwrap())
                .chunks(2)
                .map(|p| [p[0].to_bits(), p[1].to_bits()])
                .collect();
            assert_eq!(
                got, want,
                "{name} {view}: cord {ci}'s polyline is not its places projected"
            );
            points += got.len();
        }
        // the curved nodes' circles
        // (rung AM.17: a spring's `<line>` is not a circle; the circles' carry `data-cord`)
        let mut drawn: Vec<&Element> = here("circle");
        drawn.extend(
            here("line")
                .into_iter()
                .filter(|e| attr(&e.tag, "data-cord").is_some()),
        );
        let mut curved = 0;
        for (ci, c) in cables.iter().enumerate() {
            for (k, n) in arr(c.get("nodes").unwrap()).iter().enumerate() {
                let places: Vec<[f64; 2]> = arr(n.get("places").unwrap())
                    .iter()
                    .map(common::v3)
                    .map(|p| [p[*h], p[*v]])
                    .collect();
                if places.len() != 3 && n.get("type").and_then(Json::as_str) != Some("drum") {
                    continue;
                }
                curved += 1;
                let (cs, ks) = (ci.to_string(), k.to_string());
                let el = drawn
                    .iter()
                    .find(|e| {
                        attr(&e.tag, "data-cord") == Some(cs.as_str())
                            && attr(&e.tag, "data-node") == Some(ks.as_str())
                    })
                    .unwrap_or_else(|| panic!("{name} {view}: cord {ci} node {k}: no circle"));
                for p in &places {
                    on_circle(name, view, el, *p);
                }
                circles += 1;
            }
        }
        assert_eq!(
            drawn.len(),
            curved,
            "{name} {view}: one circle a curved node"
        );
        spring_lines += spring_lines_are_their_ends(name, (view, *h, *v), &here("line"), springs);
    }
    (points, circles, spring_lines)
}

/// Rung AM.17: in one view (its name, across and up axes), each spring's
/// and force law's `<line>` (`data-spring`, in the document's `springs`
/// order, its `data-kind` the document's) runs between its two ends
/// projected, bit for bit; the count of lines.
fn spring_lines_are_their_ends(
    name: &str,
    (view, h, v): (&str, usize, usize),
    lines: &[&Element],
    springs: &[Json],
) -> usize {
    let drawn: Vec<&Element> = lines
        .iter()
        .filter(|e| attr(&e.tag, "data-spring").is_some())
        .copied()
        .collect();
    assert_eq!(
        drawn.len(),
        springs.len(),
        "{name} {view}: one line a spring"
    );
    for (i, (sp, el)) in springs.iter().zip(&drawn).enumerate() {
        assert_eq!(attr(&el.tag, "data-spring"), Some(i.to_string().as_str()));
        assert_eq!(
            attr(&el.tag, "data-kind"),
            sp.get("kind").and_then(Json::as_str)
        );
        let ends: Vec<[f64; 3]> = arr(sp.get("places").unwrap())
            .iter()
            .map(common::v3)
            .collect();
        let want: Vec<u64> = ends
            .iter()
            .flat_map(|p| [p[h].to_bits(), p[v].to_bits()])
            .collect();
        let got: Vec<u64> = ["x1", "y1", "x2", "y2"]
            .iter()
            .map(|k| attr(&el.tag, k).unwrap().parse::<f64>().unwrap().to_bits())
            .collect();
        assert_eq!(
            got, want,
            "{name} {view}: spring {i}'s line is not its ends projected"
        );
    }
    drawn.len()
}

/// `p` (a place, projected) lies on the circle `el` draws: through the
/// inverse of a `<circle>`'s matrix at unit distance from its centre, or
/// on a `<line>`'s segment; to 1e-9 of the circle's size (a few roundings
/// of the matrix's arithmetic).
#[expect(
    clippy::many_single_char_names,
    reason = "an SVG matrix's six entries by SVG's own names, a to f"
)]
fn on_circle(name: &str, view: &str, el: &Element, p: [f64; 2]) {
    if el.name == "circle" {
        let t = attr(&el.tag, "transform").unwrap();
        let m = nums(t.trim_start_matches("matrix(").trim_end_matches(')'));
        let [a, b, c, d, e, f] = m[..] else {
            panic!("{name} {view}: matrix {t}")
        };
        let det = a * d - b * c;
        assert!(det != 0.0, "{name} {view}: a singular circle {t}");
        let (x, y) = (p[0] - e, p[1] - f);
        let (u, w) = ((d * x - c * y) / det, (a * y - b * x) / det);
        let off = (u.hypot(w) - 1.0).abs();
        assert!(
            off < 1e-9,
            "{name} {view}: {p:?} is {off:e} off its circle {t}"
        );
    } else {
        let g = |k| attr(&el.tag, k).unwrap().parse::<f64>().unwrap();
        let (x1, y1, x2, y2) = (g("x1"), g("y1"), g("x2"), g("y2"));
        let len = (x2 - x1).hypot(y2 - y1);
        let cross = ((x2 - x1) * (p[1] - y1) - (y2 - y1) * (p[0] - x1)).abs() / len;
        let along = ((x2 - x1) * (p[0] - x1) + (y2 - y1) * (p[1] - y1)) / (len * len);
        assert!(
            cross < 1e-9 * len && (-1e-9..=1.0 + 1e-9).contains(&along),
            "{name} {view}: {p:?} is off its edge-on circle {}",
            el.tag
        );
    }
}

/// The pass line: for every docs example with tendons, `check --lay-svg
/// FILE` writes the picture of `--lay --json`'s places under each view's
/// projection, with stdout `--lay --json`'s own; two runs write the same
/// bytes.
#[test]
fn the_svg_is_the_lays_places_projected_and_the_same_bytes_twice() {
    let dir = std::env::temp_dir().join(format!("involve-lay-svg-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (mut circles_seen, mut lines_seen) = (0, 0);
    for scene in tendon_examples() {
        let s = scene.to_str().unwrap();
        let name = scene
            .parent()
            .unwrap()
            .file_name()
            .unwrap()
            .to_string_lossy();
        let (code, json, err) = involve(&["check", s, "--lay", "--json"]);
        assert_eq!(code, 0, "{err}");
        let doc = loads(&json).unwrap();
        let mut bytes = Vec::new();
        for run in ["a", "b"] {
            let file = dir.join(format!("{name}-{run}.svg"));
            let f = file.to_str().unwrap();
            let (code, out, err) = involve(&["check", s, "--json", "--lay-svg", f]);
            assert_eq!(code, 0, "{name}: --lay-svg exit {code}\n{err}");
            assert_eq!(
                out, json,
                "{name}: --lay-svg's stdout is not --lay --json's"
            );
            bytes.push(std::fs::read(&file).unwrap());
        }
        assert!(
            bytes[0] == bytes[1],
            "{name}: two runs wrote different pictures"
        );
        let svg = String::from_utf8(bytes.swap_remove(0)).unwrap();
        let (points, circles, lines) = the_picture_is_the_documents(&name, &svg, &doc);
        println!(
            "{name}: 3 views, {points} polyline points, {circles} circles, {lines} spring lines: \
             equal"
        );
        circles_seen += circles;
        lines_seen += lines;
    }
    assert!(circles_seen > 0, "no docs example with a wrap or a drum");
    assert!(lines_seen > 0, "no docs example with a spring");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A scene with nothing laid writes the three views, empty, and exits 0 (a
/// scene with no tendons section until rung AN.6; since, version 19's scene
/// with no element, [`bare_scene`]); a picture not written is 74 with stdout
/// empty; `--lay-svg` with no file, or beside `--design`, is usage (64).
#[test]
fn the_svg_of_no_tendons_is_three_empty_views_and_a_file_not_written_is_74() {
    let dir = std::env::temp_dir().join(format!("involve-lay-svg-no-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let scene = bare_scene(&dir.join("bare"));
    let s = scene.to_str().unwrap();
    let file = dir.join("none.svg");
    let (code, out, err) = involve(&["check", s, "--lay-svg", file.to_str().unwrap()]);
    assert_eq!(code, 0, "{out}\n{err}");
    assert!(
        out.ends_with(&format!(
            "{s}: the lay (a run's frame 0): 0 cords, 0 contacts, 0 springs\n"
        )),
        "{out}"
    );
    let svg = std::fs::read_to_string(&file).unwrap();
    let doc = loads(r#"{"cords": []}"#).unwrap();
    assert_eq!(
        the_picture_is_the_documents("no tendons", &svg, &doc),
        (0, 0, 0)
    );

    let three = root().join("docs/examples/3-capstan/scene.json");
    let t = three.to_str().unwrap();
    let missing = dir.join("no-such-folder/x.svg");
    let (code, out, err) = involve(&["check", t, "--lay-svg", missing.to_str().unwrap()]);
    assert_eq!(code, 74, "{out}\n{err}");
    assert_eq!(
        out, "",
        "stdout holds nothing when the picture is not written"
    );
    assert!(err.contains("involve check: --lay-svg: "), "{err}");

    let (code, out, _) = involve(&["check", t, "--lay-svg"]);
    assert_eq!((code, out.as_str()), (64, ""));
    let (code, out, _) = involve(&["check", t, "--design", "--lay-svg", file.to_str().unwrap()]);
    assert_eq!((code, out.as_str()), (64, ""));
    let _ = std::fs::remove_dir_all(&dir);
}

/// A file or folder that starts with `-` is the next option, refused by
/// name with 64 (AK.12's verifier's note 2: `check S --lay-svg --json`
/// exited 0 and wrote a file named `--json`; `--out --json` did the same):
/// `check`'s `--lay-svg` and `--out`, and `run`'s `--out`, say which
/// option they were given, and nothing is written in the working folder.
#[test]
fn an_option_given_as_a_file_is_refused_by_name() {
    let scene = involve_testkit::repo_root().join("docs/examples/1-hang/scene.json");
    let scene = scene.display().to_string();
    for (args, flag, what) in [
        (
            vec!["check", &scene, "--lay-svg", "--json"],
            "--lay-svg",
            "a file",
        ),
        (
            vec!["check", &scene, "--out", "--json"],
            "--out",
            "a folder",
        ),
        (
            vec!["check", &scene, "--lay", "--out", "-x"],
            "--out",
            "a folder",
        ),
        (vec!["run", &scene, "--out", "--quiet"], "--out", "a folder"),
    ] {
        let (code, out, err) = involve(&args);
        println!("{args:?}: {code}: {}", err.lines().next().unwrap_or(""));
        assert_eq!(code, 64, "{args:?}: {err}");
        assert!(out.is_empty(), "{args:?}: {out}");
        let given = args.last().unwrap();
        assert!(
            err.contains(&format!("{flag} needs {what}, not the option {given:?}")),
            "{args:?}: {err}"
        );
        assert!(!std::path::Path::new(given).exists(), "{given} written");
    }
}

/// Each view's label fits its own view (rung AK.13b, AK.12's verifier's
/// note 1: on 5-drum the front's label ran over the side's and the top's
/// off the page, its size the whole lay's): for every docs example with
/// tendons, each `<text>` is written `textLength` long (so every renderer
/// draws it that long), and that run, from the label's `x`, ends inside
/// the box drawn after it (its view's) and inside the page; its baseline
/// sits above the box and its font's em inside the page.  Two labels in
/// one row (the front's and the side's) then cannot meet, their views
/// being apart by the band.  The picture was looked at, rendered by
/// headless Chromium, for 5-drum and 20-belt.
///
/// And each label's font, in the picture's own pixels as shown at its
/// `width` and `height`, is at least `LABEL_FLOOR_PX` (rung AL.13: sized
/// to its view alone, 5-drum's side label was about 7 px), its text one of
/// its view's `labels` (a view too narrow for the long one at the floor
/// written a shorter one, not smaller).  5-drum looked at again under
/// headless Chromium at its own 321 by 960: the side's label reads.
#[test]
fn each_views_label_fits_its_view() {
    let dir = std::env::temp_dir().join(format!("involve-lay-labels-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut labels = 0;
    for scene in tendon_examples() {
        let name = scene
            .parent()
            .unwrap()
            .file_name()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        let file = dir.join(format!("{name}.svg"));
        let (code, _, err) = involve(&[
            "check",
            scene.to_str().unwrap(),
            "--lay-svg",
            file.to_str().unwrap(),
        ]);
        assert_eq!(code, 0, "{name}: {err}");
        let svg = std::fs::read_to_string(&file).unwrap();
        let num = |tag: &str, k: &str| -> f64 {
            attr(tag, k)
                .unwrap_or_else(|| panic!("{name}: no {k} in {tag}"))
                .parse()
                .unwrap()
        };
        let svg_tag = svg[svg.find("<svg ").unwrap()..].split('>').next().unwrap();
        let view_box: Vec<f64> = attr(svg_tag, "viewBox")
            .unwrap()
            .split(' ')
            .map(|x| x.parse().unwrap())
            .collect();
        let (page_w, page_h) = (view_box[2], view_box[3]);
        // pixels a metre as shown: SVG's default xMidYMid meet
        let shown = (num(svg_tag, "width") / page_w).min(num(svg_tag, "height") / page_h);
        let mut seen = 0;
        for (at, _) in svg.match_indices("<text ") {
            let text = svg[at..].split('>').next().unwrap();
            let words = svg[at..][text.len() + 1..].split('<').next().unwrap();
            let group = &svg[svg[..at].rfind("<g data-view=").unwrap()..at];
            let view = involve_cli::lay::VIEWS
                .into_iter()
                .find(|(v, h, u)| {
                    attr(group, "data-view") == Some(v)
                        && attr(group, "data-across") == Some(["x", "y", "z"][*h])
                        && attr(group, "data-up") == Some(["x", "y", "z"][*u])
                })
                .unwrap_or_else(|| panic!("{name}: {group}"));
            assert!(
                involve_cli::lay::labels(view.0, view.1, view.2).contains(&words.to_string()),
                "{name}: {words:?} is not one of {view:?}'s labels"
            );
            let after = &svg[at..];
            let rect = after[after.find("<rect ").unwrap()..]
                .split('>')
                .next()
                .unwrap();
            let (x, y, size, run) = (
                num(text, "x"),
                num(text, "y"),
                num(text, "font-size"),
                num(text, "textLength"),
            );
            let (left, top, width) = (num(rect, "x"), num(rect, "y"), num(rect, "width"));
            assert_eq!(attr(text, "lengthAdjust"), Some("spacingAndGlyphs"));
            println!(
                "{name}: {words:?} at {x:.4} runs {run:.4} m in a view {width:.4} m wide, \
                 font {size:.4} m, {:.2} px shown",
                size * shown
            );
            assert!(
                size * shown >= involve_cli::lay::LABEL_FLOOR_PX,
                "{name}: {text} below the floor at {shown} px a metre"
            );
            assert!(
                x >= left && x + run <= left + width,
                "{name}: {text} past {rect}"
            );
            assert!(x + run <= page_w, "{name}: {text} off the page");
            assert!(y <= top && y - size >= 0.0 && y <= page_h, "{name}: {text}");
            assert!(size > 0.0, "{name}: {text}");
            seen += 1;
        }
        assert_eq!(seen, 3, "{name}: three labels");
        labels += seen;
    }
    assert!(labels > 0);
    let _ = std::fs::remove_dir_all(&dir);
}
