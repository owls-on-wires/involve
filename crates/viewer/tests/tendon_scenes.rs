//! A tendon scene in the viewer (rung N.4, 1.1.0, fault 1): a scene
//! alone lists its tendon cords and draws each as laid, and `/api/nodes`
//! gives every cord's nodes in their bodies' frames.
//!
//! The scenes are the five 1.27.0 shipped (`examples/*.iscene`, the golden
//! T1 scenes packed; since rung AN.2 packed here into a temp folder, served
//! as a root of containers) and the smoke subset's T1 runs (`tests/golden/smoke/T1`, scenes
//! as folders with their runs; their number is the folders', counted from
//! the disk since E.5 added the spring run, not written here).  For each:
//!
//! - `/api/runs` counts the scene's `tendons.cables` (the top-level list
//!   it counted before N.4 is empty in a tendon scene);
//! - `/api/run` of the scene alone lists those cords, by name and in the
//!   order a run's meta lists them, with their diameters, and each cord's
//!   `route` is the polyline a run's first frame holds: the trajectory's
//!   points of the tendon mode at the lay (`Solver::traj_frame` of the
//!   prepared run, which is what `trajectory.npz` writes at frame 0), to
//!   1e-12 m - the same geometry at the same coordinates, so equal but for
//!   the tangent iteration's warm start;
//! - `/api/nodes`, for the scene alone and for its run, gives each node's
//!   type, body and point as the scene writes them, a wrap's and a drum's
//!   axis, basis and radius, and a drum's take-off angle at the lay, which
//!   is the scene's `wound` to within a turn (the take-off is the angle
//!   nearest `anchor + wound`, route.rs);
//! - a run's own answers keep their protocol-1 shape: a run's cords carry
//!   no `route` (their frames do the drawing), as before N.4.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    clippy::float_cmp,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    clippy::many_single_char_names,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

mod common;

use std::path::{Path, PathBuf};

use involve_scene::Scene;
use involve_scene::json::{Json, loads};
use involve_scene::tendons::NodeKind;
use involve_viewer::app::App;

/// The polyline's agreement with a run's first frame (m): the same
/// geometry, so only the last bits of the tangent iteration may differ.
const LAID_TOL: f64 = 1e-12;

fn repo() -> PathBuf {
    involve_testkit::repo_root()
}

fn get(app: &App, path: &str, query: &str) -> Json {
    let r = app.handle("GET", path, query);
    assert_eq!(
        r.status,
        200,
        "{path}?{query}: {}",
        String::from_utf8_lossy(&r.body)
    );
    loads(std::str::from_utf8(&r.body).unwrap()).unwrap()
}

fn arr(j: &Json) -> &[Json] {
    match j {
        Json::Array(a) => a,
        other => panic!("not an array: {other:?}"),
    }
}

fn f(j: &Json) -> f64 {
    j.as_f64().unwrap_or_else(|| panic!("not a number: {j:?}"))
}

fn enc(id: &str) -> String {
    id.replace('/', "%2F")
}

/// Each cord's polyline at a run's first frame, split by the meta's ranges.
fn first_frame(sc: &Scene) -> Vec<Vec<[f64; 3]>> {
    let p = involve_tendon::prepare(sc, None, None).unwrap();
    let fr = p.solver().traj_frame();
    let meta = p.solver().traj_meta();
    let cables = &meta.iter().find(|(k, _)| k == "cables").unwrap().1;
    arr(cables)
        .iter()
        .map(|c| {
            let s = c.get("start").unwrap().as_f64().unwrap() as usize;
            let e = c.get("end").unwrap().as_f64().unwrap() as usize;
            fr.x[s..e].to_vec()
        })
        .collect()
}

/// The scene alone's summary and nodes against the scene and its run.
fn check_scene(app: &App, id: &str, sc: &Scene, what: &str) {
    let td = sc.tendons.as_ref().expect("a tendon scene");
    let s = get(app, "/api/run", &format!("run={}", enc(id)));
    assert_eq!(s.get("kind").unwrap().as_str(), Some("scene"), "{what}");
    let cables = arr(s.get("cables").unwrap());
    assert_eq!(cables.len(), td.cables.len(), "{what}: the cords listed");
    let want = first_frame(sc);
    for ((c, tc), w) in cables.iter().zip(&td.cables).zip(&want) {
        assert_eq!(
            c.get("name").unwrap().as_str(),
            Some(tc.name.as_str()),
            "{what}"
        );
        assert_eq!(
            f(c.get("diameter").unwrap()),
            tc.diameter,
            "{what}: {}",
            tc.name
        );
        let route = arr(c.get("route").unwrap());
        assert!(route.len() >= 2, "{what}: {} has no route", tc.name);
        assert_eq!(route.len(), w.len(), "{what}: {}'s points", tc.name);
        for (p, q) in route.iter().zip(w) {
            let p = arr(p);
            for k in 0..3 {
                assert!(
                    (f(&p[k]) - q[k]).abs() <= LAID_TOL,
                    "{what}: {}: {} against the run's {}",
                    tc.name,
                    f(&p[k]),
                    q[k]
                );
            }
        }
    }
    check_nodes(app, id, sc, what);
}

/// `/api/nodes` against the scene's own nodes.
fn check_nodes(app: &App, id: &str, sc: &Scene, what: &str) {
    let td = sc.tendons.as_ref().expect("a tendon scene");
    let n = get(app, "/api/nodes", &format!("run={}", enc(id)));
    assert_eq!(n.get("exact"), Some(&Json::Bool(true)), "{what}: exact");
    let cables = arr(n.get("cables").unwrap());
    assert_eq!(cables.len(), td.cables.len(), "{what}");
    for (c, tc) in cables.iter().zip(&td.cables) {
        assert_eq!(c.get("name").unwrap().as_str(), Some(tc.name.as_str()));
        let nodes = arr(c.get("nodes").unwrap());
        assert_eq!(nodes.len(), tc.nodes.len(), "{what}: {}", tc.name);
        for (j, tn) in nodes.iter().zip(&tc.nodes) {
            let at = format!("{what}: {} {}", tc.name, tn.kind.name());
            assert_eq!(
                j.get("type").unwrap().as_str(),
                Some(tn.kind.name()),
                "{at}"
            );
            assert_eq!(
                j.get("body").unwrap().as_str(),
                Some(tn.body.as_str()),
                "{at}"
            );
            let bi = sc.bodies.iter().position(|b| b.name == tn.body).unwrap();
            assert_eq!(
                j.get("body_index").unwrap().as_f64(),
                Some(bi as f64),
                "{at}"
            );
            let p: Vec<f64> = arr(j.get("point").unwrap()).iter().map(f).collect();
            assert_eq!(p, tn.point.to_vec(), "{at}");
            match &tn.kind {
                NodeKind::Wrap { radius, .. } | NodeKind::Drum { radius, .. } => {
                    assert_eq!(f(j.get("radius").unwrap()), *radius, "{at}");
                    let a: Vec<f64> = arr(j.get("axis").unwrap()).iter().map(f).collect();
                    let e1: Vec<f64> = arr(j.get("e1").unwrap()).iter().map(f).collect();
                    let dot: f64 = a.iter().zip(&e1).map(|(x, y)| x * y).sum();
                    let na: f64 = a.iter().map(|x| x * x).sum::<f64>().sqrt();
                    let ne: f64 = e1.iter().map(|x| x * x).sum::<f64>().sqrt();
                    assert!(
                        dot.abs() < 1e-12 && (na - 1.0).abs() < 1e-12 && (ne - 1.0).abs() < 1e-12,
                        "{at}: basis"
                    );
                }
                _ => {}
            }
            if let NodeKind::Drum { wound, .. } = &tn.kind {
                let psi = f(j.get("psi").unwrap());
                assert!(
                    (psi - wound).abs() <= std::f64::consts::PI,
                    "{at}: the take-off at {psi} rad from the anchor, wound {wound}"
                );
            }
        }
    }
}

/// The five scenes 1.27.0 shipped packed as `examples/<name>.iscene`, each
/// the golden run's scene of its name (`tests/golden/<run>/scene.json`):
/// (the name it is packed under, the run).
const SHIPPED: [(&str, &str); 5] = [
    ("capstan", "T1/capstan_180_mu0.3_x1.01"),
    ("hang", "T1/hang_down"),
    ("drum", "T1/drum_p1.2mm"),
    ("stop", "T1/stop"),
    ("faults", "T1/faults"),
];

/// `SHIPPED`'s `name` packed into `dir` as `involve pack <scene> -o
/// <name>.iscene --name <name>` packs it (rung AN.2: the packed copies left
/// the repository with `examples/`, so the test packs its own).
fn pack(name: &str, dir: &Path) {
    let run = SHIPPED.iter().find(|(n, _)| *n == name).unwrap().1;
    let scene = repo().join("tests/golden").join(run).join("scene.json");
    let members = involve_container::scene_container_members(
        name,
        involve_container::scene_members_of_file(&scene).unwrap(),
    );
    involve_container::write(&dir.join(format!("{name}.iscene")), &members).unwrap();
}

#[test]
fn shipped_examples_alone() {
    let tmp = common::Temp::new("tendon-scenes-shipped");
    let ex = tmp.path().to_path_buf();
    for (name, _) in SHIPPED {
        pack(name, &ex);
    }
    let app = App::new(std::slice::from_ref(&ex), None);
    let runs = get(&app, "/api/runs", "");
    let listed = arr(runs.get("runs").unwrap());
    let mut seen = 0;
    for (name, _) in SHIPPED {
        let file = ex.join(format!("{name}.iscene"));
        let sc = involve_container::Container::open(&file)
            .unwrap()
            .scene()
            .unwrap();
        let id = format!("0/{name}.iscene");
        let e = listed
            .iter()
            .find(|r| r.get("id").and_then(Json::as_str) == Some(id.as_str()))
            .unwrap_or_else(|| panic!("{id} not listed"));
        assert_eq!(
            e.get("cables").unwrap().as_f64(),
            Some(sc.tendons.as_ref().unwrap().cables.len() as f64),
            "{id}: the listing's count"
        );
        check_scene(&app, &id, &sc, &id);
        seen += 1;
    }
    assert_eq!(seen, SHIPPED.len());
}

#[test]
fn smoke_runs_and_their_scenes() {
    let t1 = involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1");
    // the T1 runs on disk (E.5: the spring run made six of them), so a
    // run added to the subset is checked, and one the listing misses fails
    let folders: Vec<PathBuf> = std::fs::read_dir(&t1)
        .unwrap()
        .map(|d| d.unwrap().path())
        .filter(|d| d.join("scene.json").is_file())
        .collect();
    let runs_on_disk = folders
        .iter()
        .filter(|d| d.join("trajectory.npz").is_file())
        .count();
    assert!(runs_on_disk > 0, "no T1 run under {}", t1.display());
    let app = App::new(std::slice::from_ref(&t1), None);
    let runs = get(&app, "/api/runs", "");
    let mut n = 0;
    for e in arr(runs.get("runs").unwrap()) {
        let id = e.get("id").and_then(Json::as_str).unwrap().to_string();
        let rel = id.strip_prefix("0/").unwrap();
        let folder = t1.join(Path::new(rel).parent().unwrap());
        let sc = Scene::load(folder.join("scene.json")).unwrap();
        if e.get("kind").and_then(Json::as_str) == Some("trajectory") {
            // the run: its cords as protocol 1 gives them (no route), and
            // the nodes as for the scene alone
            let s = get(&app, "/api/run", &format!("run={}", enc(&id)));
            for c in arr(s.get("cables").unwrap()) {
                assert_eq!(c.get("route"), Some(&Json::Null), "{id}");
            }
            check_nodes(&app, &id, &sc, &id);
            n += 1;
        }
    }
    assert_eq!(
        n, runs_on_disk,
        "the T1 runs, one per folder with a trajectory"
    );
    // each run's scene alone, served from a root that holds the scene only
    let tmp = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "tendon-scenes");
    for d in std::fs::read_dir(&t1).unwrap() {
        let d = d.unwrap().path();
        let name = d.file_name().unwrap().to_string_lossy().into_owned();
        let to = tmp.join(&name);
        std::fs::create_dir_all(&to).unwrap();
        for f in std::fs::read_dir(&d).unwrap() {
            let f = f.unwrap().path();
            let keep = f.extension().is_some_and(|x| x == "stl")
                || f.file_name().is_some_and(|x| x == "scene.json");
            if keep {
                std::fs::copy(&f, to.join(f.file_name().unwrap())).unwrap();
            }
        }
    }
    let app = App::new(std::slice::from_ref(&tmp), None);
    let runs = get(&app, "/api/runs", "");
    let mut m = 0;
    for e in arr(runs.get("runs").unwrap()) {
        let id = e.get("id").and_then(Json::as_str).unwrap().to_string();
        assert_eq!(e.get("kind").and_then(Json::as_str), Some("scene"), "{id}");
        let rel = id.strip_prefix("0/").unwrap();
        let sc = Scene::load(tmp.join(rel)).unwrap();
        assert_eq!(
            e.get("cables").unwrap().as_f64(),
            Some(sc.tendons.as_ref().unwrap().cables.len() as f64),
            "{id}"
        );
        check_scene(&app, &id, &sc, &id);
        m += 1;
    }
    assert_eq!(m, folders.len(), "the T1 scenes alone, one per folder");
    let _ = std::fs::remove_dir_all(&tmp);
}

/// A scene the tendon mode's model refuses (a moving body with no mass)
/// is still drawn: its cords through their nodes' points (`exact` false).
#[test]
fn a_scene_the_model_refuses_is_sketched() {
    let t1 =
        involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1/hang_down/scene.json");
    let mut d = loads(&std::fs::read_to_string(&t1).unwrap()).unwrap();
    let Json::Object(top) = &mut d else { panic!() };
    let bodies = &mut top.iter_mut().find(|(k, _)| k == "bodies").unwrap().1;
    let Json::Array(bs) = bodies else { panic!() };
    for b in bs.iter_mut() {
        if let Json::Object(o) = b {
            o.retain(|(k, _)| k != "mass");
        }
    }
    let tmp = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "tendon-sketch");
    std::fs::create_dir_all(tmp.join("massless")).unwrap();
    let text = involve_scene::json::dumps(&d, &involve_scene::json::DumpOptions::scene());
    std::fs::write(tmp.join("massless/scene.json"), text).unwrap();
    let sc = Scene::load(tmp.join("massless/scene.json")).unwrap();
    assert!(
        involve_tendon::Model::new(&sc, None).is_err(),
        "the model refuses it"
    );
    let app = App::new(std::slice::from_ref(&tmp), None);
    let s = get(&app, "/api/run", "run=0%2Fmassless%2Fscene.json");
    let c = &arr(s.get("cables").unwrap())[0];
    let route = arr(c.get("route").unwrap());
    // the hang: from Top's point to Load's, at the scene's poses
    assert_eq!(route.len(), 2);
    let z: Vec<f64> = route.iter().map(|p| f(&arr(p)[2])).collect();
    assert_eq!(z, vec![0.0, -0.4]);
    let n = get(&app, "/api/nodes", "run=0%2Fmassless%2Fscene.json");
    assert_eq!(n.get("exact"), Some(&Json::Bool(false)));
    let _ = std::fs::remove_dir_all(&tmp);
}
