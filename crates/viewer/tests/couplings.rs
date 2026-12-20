//! A scene's couplings in the viewer (rung U.6, 1.12.0, goal-v1.12.0's item
//! 5, its server half): `/api/nodes?couplings=1` and
//! `/api/turns?couplings=1`, as `runners.rs` holds the runners.
//!
//! The scenes are the ladder's coupling cases (`tests/cases/`, U.1):
//! `coupling_hoist` (a spur pair given by its `ratio`, then a rack given by
//! its pinion's `pitch_radius_a`), `coupling_train` (a pair by its `ratio`,
//! then a pair by both pitch radii, each lossy) and `coupling_worm` (a worm
//! by its `ratio` on crossed axes).  The test runs them with the tendon mode
//! and writes their trajectory.npz and tendon.npz with the run's own
//! writers beside a copy of the scene (U.5's `coupling_force`, `coupling_d`
//! and `coupling_loss`, named by `meta.couplings`); a second root holds the
//! scene alone.
//!
//! - `/api/nodes?couplings=1` adds a last field, `couplings`: each coupling
//!   by name in the scene's order, its bodies by name and index and their
//!   joints, its `ratio` as the run reads it (the model's own `rho`: a rack's
//!   signed radius from the pose, two radii's quotient with its sign), its
//!   `efficiency` and `backlash`, its pitch radii as the scene gives them
//!   and each side's pitch geometry in its body's frame, the same for the
//!   scene alone and its run; a scene without one answers `couplings: []`;
//! - `/api/turns?couplings=1` adds a last field, `couplings`: each
//!   coupling's `force`, `d` and `loss` a frame, tendon.npz's own columns
//!   number for number (and the run's own values as the solver kept them);
//! - without it, or with `couplings=0`, each answer is what it was, byte for
//!   byte, and the answer with it is that answer with the field added;
//! - `couplings` is read as `springs` is: `-1`, `x`, empty or a fraction is
//!   422 naming it, on both endpoints;
//! - both are bounded: the scene's answer within 1,048,576 values (at its
//!   edge; past it 422 naming `couplings` and the count), the series' three
//!   arrays within `VIEW_FIELDS_MAX` bytes (at its edge) and its values
//!   counted in the turns' cap; a scene whose couplings are not the file's
//!   is refused naming the file.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::float_cmp,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

mod common;

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use involve_scene::Scene;
use involve_scene::json::{Json, loads};
use involve_viewer::app::{App, TURNS_VALUES_MAX};
use involve_viewer::turns::{Couplings, Src};

/// A ladder case's scene text (`tests/cases/<name>/scene.json`).
fn ladder(name: &str) -> String {
    let p = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/cases")
        .join(name)
        .join("scene.json");
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// A root holding the scene (`scene.json`) and, with `run`, its
/// trajectory.npz and tendon.npz beside it, by the run's own writers.
fn root(name: &str, text: &str, run: bool) -> PathBuf {
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), name);
    std::fs::write(dir.join("scene.json"), text).unwrap();
    if run {
        let sc = Scene::load(dir.join("scene.json")).unwrap();
        let r = involve_tendon::run(&sc, None, None).unwrap();
        assert!(r.error.is_none(), "{:?}", r.error);
        involve_output::trajectory::write_trajectory_npz(&dir.join("trajectory.npz"), &r).unwrap();
        involve_output::tendon::write_tendon_npz(&dir.join("tendon.npz"), &r).unwrap();
    }
    dir
}

/// A ladder case's run, made once a case for the file's tests, and the
/// couplings' values the run kept (`Run::couplings`, a frame each: force,
/// d, loss), which `write_tendon_npz` wrote.
type Kept = (PathBuf, Vec<involve_tendon::run::CouplingFrame>);

fn case_run(case: &'static str) -> &'static Kept {
    static TRAIN: OnceLock<Kept> = OnceLock::new();
    static HOIST: OnceLock<Kept> = OnceLock::new();
    let cell = match case {
        "coupling_train" => &TRAIN,
        "coupling_hoist" => &HOIST,
        other => panic!("{other}: not a case of this file's runs"),
    };
    cell.get_or_init(|| {
        let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), &format!("{case}-run"));
        std::fs::write(dir.join("scene.json"), ladder(case)).unwrap();
        let sc = Scene::load(dir.join("scene.json")).unwrap();
        let r = involve_tendon::run(&sc, None, None).unwrap();
        assert!(r.error.is_none(), "{:?}", r.error);
        involve_output::trajectory::write_trajectory_npz(&dir.join("trajectory.npz"), &r).unwrap();
        involve_output::tendon::write_tendon_npz(&dir.join("tendon.npz"), &r).unwrap();
        (dir, r.couplings.clone())
    })
}

/// A root of its own holding a copy of a case's run (its scene,
/// trajectory and tendon file), the scene's text replaced by `text` when
/// given.
fn case_root(case: &'static str, name: &str, text: Option<&str>) -> PathBuf {
    let (src, _) = case_run(case);
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), name);
    for f in ["scene.json", "trajectory.npz", "tendon.npz"] {
        std::fs::copy(src.join(f), dir.join(f)).unwrap();
    }
    if let Some(t) = text {
        std::fs::write(dir.join("scene.json"), t).unwrap();
    }
    dir
}

/// The ids `/api/runs` lists of a kind ("scene" or "trajectory"), escaped
/// for a query.
fn id_of(app: &App, kind: &str) -> String {
    let r = app.handle("GET", "/api/runs", "");
    let runs = loads(&String::from_utf8_lossy(&r.body)).unwrap();
    let Some(Json::Array(list)) = runs.get("runs") else {
        panic!("{runs:?}")
    };
    list.iter()
        .filter(|r| r.get("kind").and_then(Json::as_str) == Some(kind))
        .find_map(|r| r.get("id").and_then(Json::as_str))
        .unwrap_or_else(|| panic!("no {kind} in {runs:?}"))
        .replace('/', "%2F")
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

fn list(body: &str, key: &str) -> Vec<Json> {
    match loads(body).unwrap().get(key) {
        Some(Json::Array(s)) => s.clone(),
        other => panic!("no {key} list: {other:?} in {body}"),
    }
}

fn v3(j: Option<&Json>) -> [f64; 3] {
    let Some(Json::Array(a)) = j else {
        panic!("{j:?}")
    };
    [0, 1, 2].map(|k| a[k].as_f64().unwrap())
}

fn num(s: &Json, k: &str) -> Option<f64> {
    match s.get(k) {
        Some(Json::Null) => None,
        Some(v) => Some(v.as_f64().unwrap_or_else(|| panic!("{k}: {v:?}"))),
        None => panic!("no {k} in {s:?}"),
    }
}

fn int(j: &Json, k: &str) -> usize {
    match j.get(k) {
        Some(Json::Int(n)) => usize::try_from(*n).unwrap(),
        other => panic!("{k}: {other:?}"),
    }
}

fn text<'a>(j: &'a Json, k: &str) -> &'a str {
    j.get(k)
        .and_then(Json::as_str)
        .unwrap_or_else(|| panic!("{k}: {j:?}"))
}

fn keys(j: &Json) -> Vec<String> {
    let Json::Object(o) = j else { panic!("{j:?}") };
    o.iter().map(|(k, _)| k.clone()).collect()
}

/// The protocol's fields of a coupling in `/api/nodes`, in order.
const NODE_KEYS: [&str; 14] = [
    "name",
    "body_a",
    "body_a_index",
    "joint_a",
    "body_b",
    "body_b_index",
    "joint_b",
    "ratio",
    "efficiency",
    "backlash",
    "pitch_radius_a",
    "pitch_radius_b",
    "pitch_a",
    "pitch_b",
];

/// A body's position in the scene (every coupled body of these cases has
/// no quaternion: its frame is the world's turned by none, so a point of
/// its frame is the world's less its position).
fn position(sc: &Scene, name: &str) -> [f64; 3] {
    sc.body(name).unwrap().position
}

/// A side's pitch point in the world: its body's position plus its
/// `point` (the frame turned by none).
fn world(sc: &Scene, c: &Json, side: &str) -> [f64; 3] {
    let p = v3(c.get(&format!("pitch_{side}")).and_then(|g| g.get("point")));
    let b = position(sc, text(c, &format!("body_{side}")));
    [b[0] + p[0], b[1] + p[1], b[2] + p[2]]
}

fn dist(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// The couplings of a case as `/api/nodes?couplings=1` answers them: every
/// field in the protocol's order, each as the scene gives it, the bodies'
/// indices the scene's, and the ratio the model's own `rho` bit for bit
/// (`Model::new`, U.3).  Returns the list.
fn check_against_scene(case: &str, list: &[Json]) -> Vec<Json> {
    let sc = Scene::parse(&ladder(case), None).unwrap();
    let td = sc.tendons.as_ref().unwrap();
    let md = involve_tendon::Model::new(&sc, None).unwrap();
    assert_eq!(list.len(), td.couplings.len(), "{case}");
    for (k, (c, s)) in list.iter().zip(&td.couplings).enumerate() {
        assert_eq!(keys(c), NODE_KEYS, "{case}: the fields in order");
        assert_eq!(text(c, "name"), s.name);
        assert_eq!(text(c, "body_a"), s.body_a);
        assert_eq!(text(c, "body_b"), s.body_b);
        for side in ["a", "b"] {
            let name = text(c, &format!("body_{side}"));
            let i = sc.bodies.iter().position(|b| b.name == name).unwrap();
            assert_eq!(int(c, &format!("body_{side}_index")), i);
            let kind = sc.bodies[i].kind.name();
            let joint = if kind == "slide" { "slide" } else { "hinge" };
            assert_eq!(text(c, &format!("joint_{side}")), joint, "{case} {name}");
        }
        assert_eq!(md.couplings[k].name, s.name);
        let rho = num(c, "ratio").unwrap();
        assert_eq!(
            rho.to_bits(),
            md.couplings[k].rho.to_bits(),
            "the model's rho"
        );
        assert_eq!(num(c, "efficiency"), Some(s.efficiency));
        assert_eq!(num(c, "backlash"), Some(s.backlash));
    }
    list.to_vec()
}

/// The ladder's ratios, from the scene's own numbers (the closed forms its
/// cases are built on, U.0): the hoist's spur as typed and its rack by the
/// Gear's pitch radius, its sign from the pose (the pitch line at -y of the
/// Gear's x axis, n = x cross z = -y: rho = -sign(off) r = +r); the train's
/// first pair as typed and its second by its radii, an external mesh on
/// parallel axes (`-(r_a / r_b)`); and each side's pitch geometry: a pinion's
/// circle meets the rack's pitch line at the radius, two circles meet at
/// the centre distance `r_a + r_b`.
#[test]
fn a_coupling_scene_alone_and_its_run_answer_the_same_couplings() {
    for case in ["coupling_hoist", "coupling_train"] {
        let mut answers = Vec::new();
        for kind in ["scene", "trajectory"] {
            let dir = if kind == "scene" {
                root(&format!("{case}-nodes-alone"), &ladder(case), false)
            } else {
                case_root(case, &format!("{case}-nodes-run"), None)
            };
            let app = App::new(std::slice::from_ref(&dir), None);
            let id = id_of(&app, kind);
            let body = ok(&app, "/api/nodes", &format!("run={id}&couplings=1"));
            answers.push(body.clone());
            check_against_scene(case, &list(&body, "couplings"));
        }
        assert_eq!(
            answers[0], answers[1],
            "{case}: the scene alone and its run"
        );
        let sc = Scene::parse(&ladder(case), None).unwrap();
        let cs = list(&answers[0], "couplings");
        let tol = 1e-15;
        if case == "coupling_hoist" {
            let (spur, rack) = (&cs[0], &cs[1]);
            assert_eq!(num(spur, "ratio"), Some(0.25), "as typed");
            assert_eq!(
                (num(spur, "pitch_radius_a"), num(spur, "pitch_radius_b")),
                (None, None)
            );
            let r = num(rack, "pitch_radius_a").unwrap();
            assert_eq!(r, 0.01);
            assert_eq!(num(rack, "pitch_radius_b"), None);
            assert!(
                (num(rack, "ratio").unwrap() - r).abs() <= tol * r,
                "{rack:?}"
            );
            assert_eq!(text(rack, "joint_b"), "slide");
            // the Gear's axis x, the rack's slide z, in their own frames
            let pa = rack.get("pitch_a").unwrap();
            let pb = rack.get("pitch_b").unwrap();
            assert_eq!(keys(pa), ["axis", "point"]);
            assert_eq!(v3(pa.get("axis")), [1.0, 0.0, 0.0]);
            assert_eq!(v3(pb.get("axis")), [0.0, 0.0, 1.0]);
            // the pinion's centre to the pitch line's nearest point: the radius
            let gap = dist(world(&sc, rack, "a"), world(&sc, rack, "b"));
            assert!((gap - r).abs() <= tol, "{gap} against {r}");
            println!(
                "coupling_hoist: spur ratio {:?}, rack ratio {:?} m/rad (pitch radius {r} m), \
                 centre to pitch line {gap} m",
                num(spur, "ratio"),
                num(rack, "ratio")
            );
        } else {
            let (first, second) = (&cs[0], &cs[1]);
            assert_eq!(num(first, "ratio"), Some(0.5), "as typed");
            let ra = num(second, "pitch_radius_a").unwrap();
            let rb = num(second, "pitch_radius_b").unwrap();
            assert_eq!((ra, rb), (0.01, 0.025));
            let want = -(ra / rb);
            let rho = num(second, "ratio").unwrap();
            assert!((rho - want).abs() <= tol, "{rho} against {want}");
            assert_eq!(text(second, "joint_a"), "hinge");
            assert_eq!(text(second, "joint_b"), "hinge");
            let gap = dist(world(&sc, second, "a"), world(&sc, second, "b"));
            assert!((gap - (ra + rb)).abs() <= tol, "{gap} against {}", ra + rb);
            println!(
                "coupling_train: first ratio {:?}, second ratio {rho} (-(r_a / r_b) = {want}), \
                 centres {gap} m apart (r_a + r_b = {})",
                num(first, "ratio"),
                ra + rb
            );
        }
    }
}

/// A scene the tendon model refuses (a coupled body with no mass) still
/// answers its couplings: a typed ratio as written, one the radii give
/// null (its sign is the model's reading of the pose); the worm's crossed
/// axes answer its typed ratio and no pitch radius.
#[test]
fn a_scene_the_model_refuses_answers_its_typed_ratios_only() {
    // the load's mass taken out (until rung AN.6 swapped for a `density`,
    // the particle solver's, which version 19 no longer has)
    let text_ = common::edited(&ladder("coupling_hoist"), |doc| {
        assert_eq!(
            common::take(doc, "bodies.Load", "mass"),
            common::json("0.5")
        );
    });
    let sc = Scene::parse(&text_, None).unwrap();
    assert!(involve_tendon::Model::new(&sc, None).is_err());
    let dir = root("couplings-refused-model", &text_, false);
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "scene");
    let cs = list(
        &ok(&app, "/api/nodes", &format!("run={id}&couplings=1")),
        "couplings",
    );
    assert_eq!(num(&cs[0], "ratio"), Some(0.25));
    assert_eq!(num(&cs[1], "ratio"), None);
    assert_eq!(num(&cs[1], "pitch_radius_a"), Some(0.01));
    // the worm: a typed ratio, crossed axes, no radius
    let dir = root("couplings-worm", &ladder("coupling_worm"), false);
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "scene");
    let cs = list(
        &ok(&app, "/api/nodes", &format!("run={id}&couplings=1")),
        "couplings",
    );
    check_against_scene("coupling_worm", &cs);
    assert_eq!(num(&cs[0], "ratio"), Some(0.03125));
    assert_eq!(num(&cs[0], "efficiency"), Some(0.4));
    assert_eq!(num(&cs[0], "pitch_radius_a"), None);
}

/// An npz's float64 array, with its shape (the viewer's npz reader, which
/// the series' reader shares, read here array by array by its name).
fn npz_f64(p: &Path, k: &str) -> (Vec<f64>, Vec<usize>) {
    let mut z = involve_viewer::npz::Npz::open(p).unwrap();
    let a = z.array(k).unwrap();
    (a.to_f64().unwrap(), a.shape.clone())
}

/// A field's values of a coupling's series.
fn series(r: &Json, k: &str) -> Vec<f64> {
    let Some(Json::Array(v)) = r.get(k) else {
        panic!("{k}: {r:?}")
    };
    v.iter().map(|x| x.as_f64().unwrap()).collect()
}

/// `/api/turns?couplings=1` on the train's and the hoist's runs: each
/// coupling by its `meta.couplings` name, its `force`, `d` and `loss` a
/// frame, the file's own `coupling_force`, `coupling_d` and
/// `coupling_loss` number for number (bit for bit), and the run's own
/// values as the solver kept them; after the runners' series when both
/// are asked; a window of the run its frames; the values counted in the
/// answer's cap; the scene alone has no frames (404).
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one test, its checks in the order the protocol states them"
)]
fn the_couplings_series_is_the_files_columns_number_for_number() {
    for case in ["coupling_train", "coupling_hoist"] {
        let (_, kept) = case_run(case);
        let dir = case_root(case, &format!("{case}-series"), None);
        let app = App::new(std::slice::from_ref(&dir), None);
        let id = id_of(&app, "trajectory");
        let tendon = dir.join("tendon.npz");
        let (force, fsh) = npz_f64(&tendon, "coupling_force");
        let (d, dsh) = npz_f64(&tendon, "coupling_d");
        let (loss, lsh) = npz_f64(&tendon, "coupling_loss");
        assert_eq!((fsh.clone(), dsh), (lsh.clone(), lsh));
        let (frames, n) = (fsh[0], fsh[1]);
        assert_eq!(n, 2, "{case}");
        assert_eq!(kept.len(), frames, "a frame of the run's own a frame");
        let body = loads(&ok(
            &app,
            "/api/turns",
            &format!("run={id}&runners=1&couplings=1"),
        ))
        .unwrap();
        let Json::Object(items) = &body else { panic!() };
        let order: Vec<&str> = items.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(&order[order.len() - 2..], ["runners", "couplings"]);
        assert_eq!(body.get("runners"), Some(&Json::Array(Vec::new())));
        assert_eq!(int(&body, "first"), 0);
        let count = int(&body, "count");
        assert_eq!(count, frames, "the whole run within the cap");
        let Some(Json::Array(cl)) = body.get("couplings") else {
            panic!()
        };
        let sc = Scene::parse(&ladder(case), None).unwrap();
        let names: Vec<&str> = cl.iter().map(|r| text(r, "name")).collect();
        let want: Vec<&str> = sc
            .tendons
            .as_ref()
            .unwrap()
            .couplings
            .iter()
            .map(|c| c.name.as_str())
            .collect();
        assert_eq!(names, want, "meta.couplings, the scene's order");
        let mut compared = 0;
        for (k, r) in cl.iter().enumerate() {
            assert_eq!(keys(r), ["name", "force", "d", "loss"]);
            for (key, file) in [("force", &force), ("d", &d), ("loss", &loss)] {
                let got = series(r, key);
                assert_eq!(got.len(), frames, "{key}");
                for (f, x) in got.iter().enumerate() {
                    let want = file[f * n + k];
                    assert_eq!(
                        x.to_bits(),
                        want.to_bits(),
                        "{case} {key} coupling {k} frame {f}"
                    );
                    let run = match key {
                        "force" => kept[f].force[k],
                        "d" => kept[f].d[k],
                        _ => kept[f].loss[k],
                    };
                    assert_eq!(x.to_bits(), run.to_bits(), "{key} the run's own");
                    compared += 1;
                }
            }
        }
        let at_end = |key: &str| -> Vec<f64> {
            cl.iter().map(|r| *series(r, key).last().unwrap()).collect()
        };
        println!(
            "{case}: {frames} frames x {n} couplings, {compared} values bit for bit; at the \
             end force {:?}, d {:?}, loss {:?} J",
            at_end("force"),
            at_end("d"),
            at_end("loss")
        );
        // the train's lossy meshes have taken energy by the end
        assert!(at_end("loss").iter().all(|&l| l >= 0.0));
        // a window of the run: the file's frames from `first`
        let first = 3;
        let win = loads(&ok(
            &app,
            "/api/turns",
            &format!("run={id}&start={first}&count=5&couplings=1"),
        ))
        .unwrap();
        let Some(Json::Array(window)) = win.get("couplings") else {
            panic!()
        };
        let got = series(&window[1], "force");
        assert_eq!(got.len(), 5);
        for (i, x) in got.iter().enumerate() {
            assert_eq!(x.to_bits(), force[(first + i) * n + 1].to_bits());
        }
        // the cap counts the couplings' three values a frame: a count past
        // it is clamped to as many frames as fit
        let all = loads(&ok(
            &app,
            "/api/turns",
            &format!("run={id}&count=1000000000&couplings=1"),
        ))
        .unwrap();
        let clamped = int(&all, "count");
        assert!(
            clamped * 3 * n <= TURNS_VALUES_MAX && clamped == frames,
            "{clamped}"
        );
    }
    // the scene alone, in a root of its own
    let alone = root("couplings-series-alone", &ladder("coupling_train"), false);
    let app = App::new(std::slice::from_ref(&alone), None);
    let sid = id_of(&app, "scene");
    let (s, b) = answer(&app, "/api/turns", &format!("run={sid}&couplings=1"));
    assert_eq!(s, 404, "{b}");
}

/// The field added at the end, and nothing else moved: for each base query
/// of both endpoints, `couplings=0` and no parameter answer the same bytes,
/// `couplings=7` the same as `couplings=1`, and that answer is the plain
/// one with a last field `couplings`.
#[test]
fn without_couplings_the_answer_is_what_it_was_and_with_it_the_field_is_added() {
    let dir = case_root("coupling_train", "couplings-bytes", None);
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "trajectory");
    let cases = [
        ("/api/turns", ""),
        ("/api/turns", "&joints=1&rates=1"),
        ("/api/turns", "&springs=1&twists=1&runners=1"),
        ("/api/nodes", ""),
        ("/api/nodes", "&bends=1"),
        ("/api/nodes", "&springs=1&looks=1&twists=1"),
    ];
    for (path, base) in cases {
        let q = format!("run={id}{base}");
        let plain = ok(&app, path, &q);
        assert_eq!(
            plain,
            ok(&app, path, &format!("{q}&couplings=0")),
            "{path}?{q}"
        );
        assert!(!plain.contains("\"couplings\""), "{plain}");
        let with = ok(&app, path, &format!("{q}&couplings=1"));
        // any value above 0 is 1, as springs reads it
        assert_eq!(
            with,
            ok(&app, path, &format!("{q}&couplings=7")),
            "{path}?{q}"
        );
        let open = plain.trim_end().strip_suffix('}').unwrap();
        assert!(with.starts_with(open), "{plain}\n{with}");
        let Json::Object(o) = loads(&with).unwrap() else {
            panic!()
        };
        assert_eq!(o.last().map(|(k, _)| k.as_str()), Some("couplings"), "last");
    }
}

#[test]
fn couplings_is_refused_by_name_as_springs_is() {
    let dir = case_root("coupling_train", "couplings-refused", None);
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "trajectory");
    for path in ["/api/nodes", "/api/turns"] {
        for bad in ["-1", "x", "", "1.5"] {
            let (status, body) = answer(&app, path, &format!("run={id}&couplings={bad}"));
            assert_eq!(status, 422, "{path} couplings={bad}: {body}");
            assert!(
                body.contains("\"couplings\""),
                "{path} couplings={bad}: {body}"
            );
            // the same refusal springs gets, its name in place
            let (s2, b2) = answer(&app, path, &format!("run={id}&springs={bad}"));
            assert_eq!(s2, 422);
            assert_eq!(body, b2.replace("springs", "couplings"), "{path} {bad}");
        }
    }
}

/// A scene and a run without a coupling (the smoke subset's spring run, a
/// tendon run with none, which writes no `meta.couplings`): both answer an
/// empty list.
#[test]
fn a_scene_and_a_run_without_a_coupling_answer_an_empty_list() {
    let src = involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1/spring");
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "couplings-none");
    for e in std::fs::read_dir(&src).unwrap().flatten() {
        std::fs::copy(e.path(), dir.join(e.file_name())).unwrap();
    }
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "trajectory");
    let b = ok(&app, "/api/turns", &format!("run={id}&couplings=1"));
    assert!(b.ends_with(",\"couplings\":[]}"), "{b}");
    let b = ok(&app, "/api/nodes", &format!("run={id}&couplings=1"));
    assert!(b.ends_with(",\"couplings\":[]}"), "{b}");
}

/// The series' bound at its edge: the run reads within the bytes its
/// three arrays take, and is refused one byte under them, naming the file,
/// the frames, the couplings and the bytes, before any array is read.
#[test]
fn the_couplings_series_holds_to_its_bound_at_its_edge() {
    let (dir, _) = case_run("coupling_train");
    let sc = Scene::load(dir.join("scene.json")).unwrap();
    let path = dir.join("tendon.npz");
    let (_, shape) = npz_f64(&path, "t");
    let frames = shape[0];
    let n = 2;
    let bytes = (frames * 3 * n * 8) as u64;
    let r = Couplings::read_within(Src::File(&path), &path, &sc, frames, bytes).unwrap();
    assert_eq!(r.names.len(), n);
    assert_eq!(r.per_frame(), 3 * n);
    let e = Couplings::read_within(Src::File(&path), &path, &sc, frames, bytes - 1).unwrap_err();
    for word in [
        path.display().to_string(),
        format!("{frames} frames of {n} couplings"),
        format!("{bytes} bytes"),
        format!("viewer's {}", bytes - 1),
    ] {
        assert!(e.0.contains(&word), "{word} in {}", e.0);
    }
    println!(
        "{frames} frames: read within {bytes} bytes, refused at {}: {}",
        bytes - 1,
        e.0
    );
    assert_eq!(
        Couplings::read(Src::File(&path), &path, &sc, frames).unwrap(),
        r
    );
    let e = Couplings::read(Src::File(&path), &path, &sc, frames + 1).unwrap_err();
    assert!(e.0.contains("float64"), "{}", e.0);
}

/// A scene whose couplings are not the file's, refused naming the file:
/// the second coupling renamed in the scene beside the run.  The turns
/// alone still answer.
#[test]
fn a_mismatch_with_the_file_is_refused_naming_it() {
    let renamed = ladder("coupling_train").replace(r#""name": "second""#, r#""name": "other""#);
    assert!(renamed.contains(r#""name": "other""#));
    let dir = case_root("coupling_train", "couplings-mismatch", Some(&renamed));
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "trajectory");
    ok(&app, "/api/turns", &format!("run={id}"));
    let (s, b) = answer(&app, "/api/turns", &format!("run={id}&couplings=1"));
    assert_eq!(s, 422, "{b}");
    for word in ["tendon.npz", "meta.couplings is not the scene's couplings"] {
        assert!(b.contains(word), "{word} in {b}");
    }
    println!("{b}");
}

/// The leaves of an answer, as the cap counts them.
fn leaves(j: &Json) -> usize {
    match j {
        Json::Array(a) => a.iter().map(leaves).sum(),
        Json::Object(o) => o.iter().map(|(_, v)| leaves(v)).sum(),
        _ => 1,
    }
}

/// The cap at its edge, on `couplings_json` itself: the hoist's two
/// couplings answer within a cap of their own values and are refused one
/// value under it, naming their count, their values and the cap.
#[test]
fn the_couplings_answer_holds_to_its_cap_at_its_edge() {
    let sc = Scene::parse(&ladder("coupling_hoist"), None).unwrap();
    let all = involve_viewer::lay::couplings_json(&sc, usize::MAX).unwrap();
    let held = leaves(&all);
    assert_eq!(involve_viewer::lay::couplings_json(&sc, held), Ok(all));
    let e = involve_viewer::lay::couplings_json(&sc, held - 1).unwrap_err();
    assert_eq!((e.couplings, e.values, e.cap), (2, held, held - 1));
    println!(
        "2 couplings: {held} values, refused at a cap of {}",
        held - 1
    );
}

/// The real path, through `App::handle` at the viewer's cap: pairs of
/// hinges, each pair coupled by a typed ratio, one coupling more than the
/// cap holds (some 44,000; its reading takes a while here, so the full tier
/// runs it).  Pairs, not a chain: the scene reader's cycle check walks the
/// couplings before each one from its `body_a`, so a chain of n couplings
/// costs it n^3 steps (a 45,000-coupling chain had not been read after ten
/// minutes; the report's finding), disjoint pairs n^2.
#[test]
fn couplings_past_the_answers_cap_are_refused_by_name() {
    if !involve_testkit::full_tier() {
        println!("SKIPPED: a scene of 44,000 couplings: the full tier (`--features reference`)");
        return;
    }
    let scene = |n: usize| -> String {
        let bodies: Vec<String> = (0..2 * n)
            .map(|i| {
                format!(
                    r#"{{"name": "G{i}", "kind": "hinge", "position": [0, {i}e-2, 0], "axis": [1, 0, 0], "mass": 0.01, "inertia": [[1e-6, 0, 0], [0, 1e-6, 0], [0, 0, 1e-6]]}}"#
                )
            })
            .collect();
        let couplings: Vec<String> = (0..n)
            .map(|i| {
                format!(
                    r#"{{"name": "c{i}", "body_a": "G{}", "body_b": "G{}", "ratio": -1}}"#,
                    2 * i,
                    2 * i + 1
                )
            })
            .collect();
        format!(
            r#"{{"involve_scene": 8, "bodies": [{{"name": "Frame", "kind": "fixed"}}, {{"name": "Anchor", "kind": "fixed", "position": [0, 0.5, 0]}}, {}],
 "scenario": {{"duration": 0.1, "output_rate": 100}}, "solver": {{"mode": "tendon"}},
 "tendons": {{"cables": [{{"name": "tie", "EA": 2000, "diameter": 0.001,
   "nodes": [{{"type": "end", "body": "Frame", "point": [0, 0, 0]}}, {{"type": "end", "body": "Anchor", "point": [0, 0, 0]}}]}}],
  "couplings": [{}]}}}}"#,
            bodies.join(",\n"),
            couplings.join(",\n")
        )
    };
    let dir = root("couplings-one", &scene(1), false);
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "scene");
    let per = leaves(
        &list(
            &ok(&app, "/api/nodes", &format!("run={id}&couplings=1")),
            "couplings",
        )[0],
    );
    let cap = TURNS_VALUES_MAX;
    let n = cap / per + 1;
    let dir = root("couplings-many", &scene(n), false);
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "scene");
    let (status, body) = answer(&app, "/api/nodes", &format!("run={id}&couplings=1"));
    assert_eq!(
        status,
        422,
        "{n} couplings: {}",
        &body[..body.len().min(400)]
    );
    for word in [
        "couplings",
        &format!("its {n} couplings"),
        &(n * per).to_string(),
        &cap.to_string(),
    ] {
        assert!(body.contains(word), "{word} in {body}");
    }
    println!("{n} couplings of {per} values each: {body}");
    // without the couplings the answer is the cords', as before
    ok(&app, "/api/nodes", &format!("run={id}"));
}

/// The ladder's run, a container (`coupling_backlash.isim`, packed and run
/// by `tools/run_examples.sh` at U.5; since rung AN.2 run here from its case
/// into a temp folder, `common::case_isim`): its member
/// `tendon.npz` answers the couplings' series as a loose file does, a
/// value a frame of the run, its `d` within the band (backlash / 2, to the
/// solve's tolerance), and its scene's coupling with its backlash.
#[test]
fn the_packed_backlash_run_answers_its_coupling() {
    let tmp = common::Temp::new("couplings-isim");
    let dir = tmp.path().to_path_buf();
    common::case_isim("coupling_backlash", &dir);
    let app = App::new(std::slice::from_ref(&dir), None);
    let r = app.handle("GET", "/api/runs", "");
    let runs = loads(&String::from_utf8_lossy(&r.body)).unwrap();
    let Some(Json::Array(listed)) = runs.get("runs") else {
        panic!("{runs:?}")
    };
    let id = listed[0]
        .get("id")
        .and_then(Json::as_str)
        .unwrap()
        .replace('/', "%2F");
    let nodes = list(
        &ok(&app, "/api/nodes", &format!("run={id}&couplings=1")),
        "couplings",
    );
    assert_eq!(nodes.len(), 1);
    let half = num(&nodes[0], "backlash").unwrap() / 2.0;
    assert_eq!(half, 0.025);
    let body = loads(&ok(&app, "/api/turns", &format!("run={id}&couplings=1"))).unwrap();
    let frames = int(&body, "frames");
    let Some(Json::Array(cl)) = body.get("couplings") else {
        panic!()
    };
    assert_eq!(cl.len(), 1);
    assert_eq!(text(&cl[0], "name"), "mesh");
    let d = series(&cl[0], "d");
    assert_eq!(d.len(), int(&body, "count"));
    let widest = d.iter().fold(0.0_f64, |m, x| m.max(x.abs()));
    // within the band to the solve's tolerance (docs/outputs.md's
    // coupling_d row): a part in a million of the half width
    assert!(widest <= half * (1.0 + 1e-6), "{widest} against {half}");
    println!("{id}: {frames} frames, |d| at most {widest} rad of the band's {half}");
}
