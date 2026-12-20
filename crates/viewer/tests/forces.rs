//! A scene's force laws in the viewer (rung AD.6, 1.20.0, goal-v1.20.0's
//! item 5, its server half): `/api/nodes?forces=1` and
//! `/api/turns?forces=1`, as `springs.rs` and `laws.rs` hold theirs (the
//! spring is the force laws' peer).
//!
//! The runs are the ladder's packed ones (`<case>.isim`, run from the case
//! into a temp folder since rung AN.2, `common::case_isim`; AD.5's
//! files), served from their containers: `magnet_latch` (a magnet in its
//! closed form holding a door), `damper_terminal` (a damper under a falling
//! part) and `bumper_settle` (a part dropped onto a bumper given its
//! `rest_length`); the scenes alone are the ladder's (`tests/cases/`),
//! and a few are varied here (a magnet by a table, a bumper by a preload, a
//! bumper laid compressed, which the model refuses).
//!
//! - `/api/nodes?forces=1` adds a last field `forces`: each force law's
//!   name, kind, ends, its kind's law parameters (a magnet's `F0` and `g0`
//!   or its `table`, a damper's `damping`, a bumper's `stiffness`,
//!   `damping` and `rest_length` at the lay, null where the model refuses
//!   the scene) and, with `looks=1`, its colour; a scene alone and its run
//!   answer the same;
//! - `/api/turns?forces=1` adds `forces`, each one's `force` and `length`:
//!   tendon.npz's own `force_law_force` and `force_law_length` number for
//!   number (bit for bit), matched by `meta.forces`' names and kinds;
//! - without it, or with `=0`, each answer is what it was, byte for byte,
//!   and the answer with it is that answer with the field added; a scene or
//!   run with none answers `forces: []`;
//! - it is read as `bends` is: `-1`, `x`, empty or a fraction is 422 naming
//!   it, on both endpoints;
//! - it is bounded: the scene's answer within `TURNS_VALUES_MAX` values (at
//!   its edge on the lay's function, and through the endpoint a scene of
//!   magnets with the format's longest tables, one more than the cap holds,
//!   refused naming `forces`), the series' arrays within `VIEW_FIELDS_MAX`
//!   bytes (at its edge) and `count` clamped so the answer holds at most
//!   `TURNS_VALUES_MAX` values; a scene whose force laws are not the file's,
//!   by name or by kind, is refused naming the file.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::float_cmp,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

mod common;

use std::path::{Path, PathBuf};

use involve_scene::Scene;
use involve_scene::json::{Json, loads};
use involve_scene::tendons::{BumperLay, FORCE_KINDS, ForceLaw, MagnetLaw};
use involve_viewer::app::{App, TURNS_VALUES_MAX};
use involve_viewer::lay::{FORCE_COLOURS, forces_json};
use involve_viewer::turns::{Forces, Src};

/// The ladder's force-law cases, each with a packed run.
const RUNS: [&str; 3] = ["magnet_latch", "damper_terminal", "bumper_settle"];

/// A ladder case's scene text (`tests/cases/<name>/scene.json`).
fn ladder(name: &str) -> String {
    let p = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/cases")
        .join(name)
        .join("scene.json");
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// The magnet latch's scene with its magnet's closed form (`F0`, `g0`)
/// swapped for the table `rows`, in its document (rung AN.6: the scene is
/// version 19, written one item a line).
fn by_table(text: &str, rows: &str) -> String {
    common::edited(text, |doc| {
        let law = "forces.catch";
        assert_eq!(common::take(doc, law, "F0"), common::json("12.5"));
        assert_eq!(common::take(doc, law, "g0"), common::json("0.004"));
        common::put(doc, law, "table", common::json(rows));
    })
}

/// A root holding the scene (`scene.json`) alone.
fn root(name: &str, text: &str) -> PathBuf {
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), name);
    std::fs::write(dir.join("scene.json"), text).unwrap();
    dir
}

/// A root of its own holding a packed ladder run, with its member
/// tendon.npz and scene written beside it for the test's own reading (not
/// under a name the listing serves).
struct Packed {
    /// The run's folder and the members' beside it, removed when this drops.
    _temps: [common::Temp; 2],
    dir: PathBuf,
    id: String,
    tendon: PathBuf,
    scene: String,
}

fn packed(case: &str, name: &str) -> Packed {
    let file = format!("{case}.isim");
    let tmp = common::Temp::new(name);
    let dir = tmp.path().to_path_buf();
    common::case_isim(case, &dir);
    let c = involve_container::Container::open(dir.join(&file)).unwrap();
    let side_tmp = common::Temp::new(&format!("{name}-members"));
    let side = side_tmp.path().to_path_buf();
    let tendon = side.join("tendon.npz");
    std::fs::write(&tendon, c.read("tendon.npz").unwrap()).unwrap();
    let scene = String::from_utf8(c.read("scene.json").unwrap()).unwrap();
    Packed {
        _temps: [tmp, side_tmp],
        dir,
        id: format!("0%2F{file}"),
        tendon,
        scene,
    }
}

/// The id `/api/runs` lists of a kind ("scene" or "trajectory"), escaped.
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
    assert_eq!(
        status,
        200,
        "{path}?{query}: {}",
        &body[..body.len().min(400)]
    );
    body
}

fn list(body: &str, key: &str) -> Vec<Json> {
    match loads(body).unwrap().get(key) {
        Some(Json::Array(s)) => s.clone(),
        other => panic!("no {key} list: {other:?}"),
    }
}

fn v3(j: Option<&Json>) -> [f64; 3] {
    let Some(Json::Array(a)) = j else {
        panic!("{j:?}")
    };
    assert_eq!(a.len(), 3, "{a:?}");
    [0, 1, 2].map(|k| a[k].as_f64().unwrap())
}

fn num(j: &Json, k: &str) -> f64 {
    j.get(k)
        .and_then(Json::as_f64)
        .unwrap_or_else(|| panic!("{k}: {j:?}"))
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

/// The protocol's fields every force law has first, in order.
const ENDS: [&str; 8] = [
    "name",
    "kind",
    "body_a",
    "body_a_index",
    "point_a",
    "body_b",
    "body_b_index",
    "point_b",
];

/// Each kind's own fields after them, in order: the scene format's names.
fn own(kind: &str) -> &'static [&'static str] {
    match kind {
        "magnet" => &["F0", "g0", "table"],
        "damper" => &["damping"],
        "bumper" => &["stiffness", "damping", "rest_length"],
        k => panic!("{k}"),
    }
}

/// `/api/nodes`' force laws checked against the scene's own fields, every
/// number the scene's but a bumper's rest length, which is checked against
/// `rest` (a law's at the lay, or `None`: null).
fn check_against_scene(scene: &str, body: &str, looks: bool, rest: &[Option<f64>]) {
    let sc = Scene::parse(scene, None).unwrap();
    let got = list(body, "forces");
    let want = &sc.tendons.as_ref().unwrap().forces;
    assert_eq!(got.len(), want.len());
    for ((g, f), l0) in got.iter().zip(want).zip(rest) {
        let mut order: Vec<&str> = ENDS.to_vec();
        order.extend(own(f.law.kind()));
        if looks {
            order.push("color");
        }
        assert_eq!(keys(g), order, "{}", f.name);
        assert_eq!(text(g, "name"), f.name);
        assert_eq!(text(g, "kind"), f.law.kind());
        assert_eq!(text(g, "body_a"), f.body_a);
        let at = |b: &str| sc.bodies.iter().position(|x| x.name == b).unwrap();
        assert_eq!(int(g, "body_a_index"), at(&f.body_a));
        assert_eq!(v3(g.get("point_a")), f.point_a);
        if let Some(b) = &f.body_b {
            assert_eq!(text(g, "body_b"), b);
            assert_eq!(int(g, "body_b_index"), at(b));
        } else {
            assert_eq!(g.get("body_b"), Some(&Json::Null));
            assert_eq!(g.get("body_b_index"), Some(&Json::Null));
        }
        assert_eq!(v3(g.get("point_b")), f.point_b);
        match &f.law {
            ForceLaw::Magnet(MagnetLaw::Closed { f0, g0 }) => {
                assert_eq!(num(g, "F0"), *f0);
                assert_eq!(num(g, "g0"), *g0);
                assert_eq!(g.get("table"), Some(&Json::Null));
            }
            ForceLaw::Magnet(MagnetLaw::Table(rows)) => {
                assert_eq!(g.get("F0"), Some(&Json::Null));
                assert_eq!(g.get("g0"), Some(&Json::Null));
                let Some(Json::Array(t)) = g.get("table") else {
                    panic!("{g:?}")
                };
                let t: Vec<[f64; 2]> = t
                    .iter()
                    .map(|r| match r {
                        Json::Array(p) if p.len() == 2 => {
                            [p[0].as_f64().unwrap(), p[1].as_f64().unwrap()]
                        }
                        _ => panic!("{r:?}"),
                    })
                    .collect();
                assert_eq!(&t, rows);
            }
            ForceLaw::Damper { damping } => assert_eq!(num(g, "damping"), *damping),
            ForceLaw::Bumper {
                stiffness, damping, ..
            } => {
                assert_eq!(num(g, "stiffness"), *stiffness);
                assert_eq!(num(g, "damping"), *damping);
            }
        }
        if let ForceLaw::Bumper { .. } = f.law {
            match l0 {
                Some(l0) => assert_eq!(num(g, "rest_length"), *l0, "{}", f.name),
                None => assert_eq!(g.get("rest_length"), Some(&Json::Null)),
            }
        }
        if looks {
            let c = FORCE_COLOURS
                .iter()
                .find(|(k, _)| *k == f.law.kind())
                .unwrap()
                .1;
            assert_eq!(text(g, "color"), c);
        }
    }
}

/// The bumper's laid length in `bumper_settle` (m): its `point_a` at the
/// part's origin, which a run starts at (a slide at 0), `point_b` on the
/// fixed frame at the world's origin, both at the identity: the distance
/// between the scene's two points.
fn bumper_laid(sc: &Scene) -> f64 {
    let f = &sc.tendons.as_ref().unwrap().forces[0];
    let pa = sc.body(&f.body_a).unwrap().position;
    let pb = sc.body(f.body_b.as_deref().unwrap()).unwrap().position;
    let d: Vec<f64> = (0..3)
        .map(|k| (pb[k] + f.point_b[k]) - (pa[k] + f.point_a[k]))
        .collect();
    d.iter().map(|x| x * x).sum::<f64>().sqrt()
}

/// `/api/nodes?forces=1` on each case, the scene alone and its packed run,
/// with and without `looks`: the same answer, the scene's fields, the force
/// laws the last field; the bumper's rest length its `rest_length` as the
/// lay keeps it (laid open: the laid length is longer).
#[test]
fn a_force_scene_alone_and_its_run_answer_the_same_forces() {
    for case in RUNS {
        let alone = root(&format!("forces-{case}-alone"), &ladder(case));
        let app = App::new(std::slice::from_ref(&alone), None);
        let sid = id_of(&app, "scene");
        let run = packed(case, &format!("forces-{case}-nodes"));
        let rapp = App::new(std::slice::from_ref(&run.dir), None);
        let sc = Scene::parse(&run.scene, None).unwrap();
        let rest: Vec<Option<f64>> = sc
            .tendons
            .as_ref()
            .unwrap()
            .forces
            .iter()
            .map(|f| match f.law {
                ForceLaw::Bumper {
                    lay: BumperLay::RestLength(r),
                    ..
                } => {
                    assert!(bumper_laid(&sc) > r, "laid open");
                    Some(r)
                }
                _ => None,
            })
            .collect();
        for looks in ["", "&looks=1"] {
            let one = ok(
                &app,
                "/api/nodes",
                &format!("run={sid}&laws=1&forces=1{looks}"),
            );
            let two = ok(
                &rapp,
                "/api/nodes",
                &format!("run={}&laws=1&forces=1{looks}", run.id),
            );
            assert_eq!(one, two, "{case}{looks}: the scene alone and its run");
            check_against_scene(&run.scene, &two, !looks.is_empty(), &rest);
            let order = keys(&loads(&two).unwrap());
            assert_eq!(order.last().map(String::as_str), Some("forces"));
        }
        println!(
            "{case}: {}",
            involve_scene::json::dumps(
                &Json::Array(list(
                    &ok(
                        &rapp,
                        "/api/nodes",
                        &format!("run={}&forces=1&looks=1", run.id)
                    ),
                    "forces"
                )),
                &involve_scene::json::DumpOptions::compact()
            )
        );
    }
}

/// The kinds' colours are the scene format's kinds, in its order, each a
/// `#rrggbb` the app reads, no two alike.
#[test]
fn each_kind_has_one_colour() {
    assert_eq!(FORCE_COLOURS.map(|(k, _)| k), FORCE_KINDS);
    for (i, (_, c)) in FORCE_COLOURS.iter().enumerate() {
        assert!(involve_scene::is_color(c), "{c}");
        assert!(FORCE_COLOURS[..i].iter().all(|(_, d)| d != c), "{c}");
    }
}

/// The variations the ladder does not hold: a magnet by a table (`F0` and
/// `g0` null, the table's rows as the scene gives them); a bumper by a
/// preload (its rest length at the lay its laid length plus `preload / k`,
/// the run's own reading, against that closed form); a bumper laid
/// compressed without a preload (the model refuses the scene: the bumper
/// still listed, its rest length null).
#[test]
fn a_table_a_preload_and_a_refused_lay() {
    let table = by_table(
        &ladder("magnet_latch"),
        "[[0, 12.5], [0.002, 6], [0.004, 3.125], [0.02, 0]]",
    );
    let dir = root("forces-table", &table);
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "scene");
    let body = ok(&app, "/api/nodes", &format!("run={id}&forces=1"));
    check_against_scene(&table, &body, false, &[None]);
    println!("a table: {}", &body[body.find("\"forces\"").unwrap()..]);

    let bumper = ladder("bumper_settle");
    let given = "\"rest_length\": 0.01";
    assert_eq!(bumper.matches(given).count(), 1);
    let preload = 2.5;
    let pre = bumper.replace(given, &format!("\"preload\": {preload}"));
    let sc = Scene::parse(&pre, None).unwrap();
    let ForceLaw::Bumper { stiffness, .. } = sc.tendons.as_ref().unwrap().forces[0].law else {
        panic!()
    };
    let laid = bumper_laid(&sc);
    let want = laid + preload / stiffness;
    let dir = root("forces-preload", &pre);
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "scene");
    let body = ok(&app, "/api/nodes", &format!("run={id}&forces=1"));
    let got = num(&list(&body, "forces")[0], "rest_length");
    // the run's laid length is a difference of two world points, each `p +
    // R x`, rounded to an eps or two of their sizes (0.011 m here)
    assert!(
        (got - want).abs() <= 4.0 * f64::EPSILON * laid,
        "{got} against L + p / k = {laid} + {preload} / {stiffness} = {want}"
    );
    check_against_scene(&pre, &body, false, &[Some(got)]);
    println!(
        "a preload of {preload} N: rest_length {got} m, L + p / k = {want} m, off by {:e}",
        (got - want).abs()
    );

    let squeezed = bumper.replace(given, "\"rest_length\": 0.02");
    let sc = Scene::parse(&squeezed, None).unwrap();
    assert!(bumper_laid(&sc) < 0.02, "laid compressed");
    let refusal = involve_tendon::Model::new(&sc, None)
        .ok()
        .and_then(|md| involve_tendon::Solver::new(md).err())
        .map(|e| e.to_string())
        .unwrap_or_default();
    assert!(refusal.contains("laid compressed"), "{refusal}");
    let dir = root("forces-squeezed", &squeezed);
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "scene");
    let body = ok(&app, "/api/nodes", &format!("run={id}&forces=1&looks=1"));
    check_against_scene(&squeezed, &body, true, &[None]);
    println!("laid compressed ({refusal}): rest_length null");
}

/// A tendon.npz's float64 array, with its shape.
fn npz_f64(p: &Path, k: &str) -> (Vec<f64>, Vec<usize>) {
    let mut z = involve_viewer::npz::Npz::open(p).unwrap();
    let a = z.array(k).unwrap();
    (a.to_f64().unwrap(), a.shape.clone())
}

/// A tendon.npz's meta.
fn npz_meta(p: &Path) -> Json {
    let mut z = involve_viewer::npz::Npz::open(p).unwrap();
    loads(&z.array("meta").unwrap().to_str().unwrap()).unwrap()
}

fn series(j: Option<&Json>) -> Vec<f64> {
    let Some(Json::Array(v)) = j else {
        panic!("{j:?}")
    };
    v.iter().map(|x| x.as_f64().unwrap()).collect()
}

/// Every value of an answer's `forces` compared with the file's arrays bit
/// for bit, frames `first ..` of the file, each entry named as
/// `meta.forces` names its column.  The count compared.
fn compare(entries: &[Json], tendon: &Path, first: usize, label: &str) -> usize {
    let meta = npz_meta(tendon);
    let Some(Json::Array(named)) = meta.get("forces") else {
        panic!("{label}: meta.forces")
    };
    assert_eq!(entries.len(), named.len());
    let n = named.len();
    let mut compared = 0;
    for (j, (e, m)) in entries.iter().zip(named).enumerate() {
        assert_eq!(keys(e), ["name", "force", "length"], "{label}");
        assert_eq!(e.get("name"), m.get("name"), "meta.forces' name");
        for (field, array) in [("force", "force_law_force"), ("length", "force_law_length")] {
            let (file, shape) = npz_f64(tendon, array);
            assert_eq!(shape[1], n, "{array}");
            for (f, x) in series(e.get(field)).iter().enumerate() {
                assert_eq!(
                    x.to_bits(),
                    file[(first + f) * n + j].to_bits(),
                    "{label} forces[{j}].{field} frame {}",
                    first + f
                );
                compared += 1;
            }
        }
    }
    compared
}

/// `/api/turns?forces=1` on each packed run: each force law by its meta
/// name, its force and length the file's own arrays number for number (bit
/// for bit), the force laws the last field after every other series asked;
/// a window of the run its frames; the cap counting two values a law a
/// frame.
#[test]
fn the_forces_series_are_the_files_arrays_number_for_number() {
    for case in RUNS {
        let run = packed(case, &format!("forces-{case}-series"));
        let app = App::new(std::slice::from_ref(&run.dir), None);
        let body = loads(&ok(
            &app,
            "/api/turns",
            &format!("run={}&joints=1&springs=1&laws=1&coords=1&forces=1", run.id),
        ))
        .unwrap();
        let order = keys(&body);
        assert_eq!(order.last().map(String::as_str), Some("forces"));
        let frames = int(&body, "count");
        assert_eq!(npz_f64(&run.tendon, "t").1, [frames], "the whole run");
        let Some(Json::Array(entries)) = body.get("forces") else {
            panic!("{case}")
        };
        let compared = compare(entries, &run.tendon, 0, case);
        assert_eq!(compared, frames * entries.len() * 2);
        let force = series(entries[0].get("force"));
        let length = series(entries[0].get("length"));
        println!(
            "{case}: {frames} frames x {} force laws x 2 values, {compared} bit for bit; \
             force from {} to {} N, length from {} to {} m",
            entries.len(),
            force[0],
            force[frames - 1],
            length[0],
            length[frames - 1],
        );
        // a window of the run: the file's frames from `first`
        let first = 3;
        let win = loads(&ok(
            &app,
            "/api/turns",
            &format!("run={}&start={first}&count=5&forces=1", run.id),
        ))
        .unwrap();
        let Some(Json::Array(w)) = win.get("forces") else {
            panic!()
        };
        assert_eq!(series(w[0].get("force")).len(), 5);
        assert_eq!(compare(w, &run.tendon, first, case), 5 * 2 * w.len());
        // the cap counts the values a frame: the turns' own and the force laws'
        let sc = Scene::parse(&run.scene, None).unwrap();
        let fo = Forces::read(Src::File(&run.tendon), &run.tendon, &sc, frames).unwrap();
        assert_eq!(fo.per_frame(), 2 * entries.len());
        let all = loads(&ok(
            &app,
            "/api/turns",
            &format!("run={}&count=1000000000&forces=1", run.id),
        ))
        .unwrap();
        let clamped = int(&all, "count");
        assert!(clamped == frames && clamped * fo.per_frame() <= TURNS_VALUES_MAX);
    }
    // a scene alone has no frames
    let alone = root("forces-series-alone", &ladder("magnet_latch"));
    let app = App::new(std::slice::from_ref(&alone), None);
    let sid = id_of(&app, "scene");
    let (s, b) = answer(&app, "/api/turns", &format!("run={sid}&forces=1"));
    assert_eq!(s, 404, "{b}");
}

/// The turns' cap at its edge with the force laws counted: a run whose
/// frames' values (the turns' own and two a force law) take more than
/// `TURNS_VALUES_MAX` in all is clamped to the frames that fit,
/// `TURNS_VALUES_MAX / per` (rounded down), and its last frame's values
/// end at or under the cap; one frame more would pass it.
#[test]
fn the_turns_count_is_clamped_at_the_cap_with_the_forces_counted() {
    let run = packed("damper_terminal", "forces-cap");
    let app = App::new(std::slice::from_ref(&run.dir), None);
    let plain = loads(&ok(&app, "/api/turns", &format!("run={}&count=1", run.id))).unwrap();
    let with = loads(&ok(
        &app,
        "/api/turns",
        &format!("run={}&count=1&forces=1", run.id),
    ))
    .unwrap();
    let leaves_of = |j: &Json, skip: &[&str]| -> usize {
        let Json::Object(o) = j else { panic!() };
        o.iter()
            .filter(|(k, _)| !skip.contains(&k.as_str()))
            .map(|(_, v)| leaves(v))
            .sum()
    };
    // a frame's values: the forces' own series' values (a name is not one a
    // frame) less nothing else, since the plain answer's are the turns'
    let Some(Json::Array(f)) = with.get("forces") else {
        panic!()
    };
    let per_forces = 2 * f.len();
    assert_eq!(
        leaves_of(&with, &[]) - leaves_of(&plain, &[]),
        per_forces + f.len(),
        "two values a law a frame, and its name"
    );
    let sc = Scene::parse(&run.scene, None).unwrap();
    let frames = npz_f64(&run.tendon, "t").1[0];
    let turns =
        involve_viewer::turns::Turns::read(Src::File(&run.tendon), &run.tendon, &sc, frames)
            .unwrap();
    let per = turns.per_frame() + per_forces;
    let cap = (TURNS_VALUES_MAX / per).max(1);
    let all = loads(&ok(&app, "/api/turns", &format!("run={}&forces=1", run.id))).unwrap();
    assert_eq!(int(&all, "count"), cap.min(frames));
    assert!(cap.min(frames) * per <= TURNS_VALUES_MAX);
    println!(
        "damper_terminal: {per} values a frame ({} the turns', {per_forces} the force laws'), \
         {frames} frames, the cap's {cap}",
        turns.per_frame()
    );
}

/// The field added at the end, and nothing else moved: for each base query
/// of both endpoints, `=0` and no parameter answer the same bytes, `=7` the
/// same as `=1`, and that answer is the plain one with its last field added.
#[test]
fn without_it_the_answer_is_what_it_was_and_with_it_the_field_is_added() {
    for case in ["magnet_latch", "bumper_settle"] {
        let run = packed(case, &format!("forces-{case}-bytes"));
        let app = App::new(std::slice::from_ref(&run.dir), None);
        let id = &run.id;
        let cases = [
            ("/api/turns", ""),
            ("/api/turns", "&joints=1&rates=1"),
            (
                "/api/turns",
                "&springs=1&twists=1&runners=1&couplings=1&pins=1&screws=1&joint_springs=1&contacts=1&laws=1&reactions=1&coords=1",
            ),
            ("/api/nodes", ""),
            ("/api/nodes", "&bends=1"),
            ("/api/nodes", "&looks=1"),
            (
                "/api/nodes",
                "&springs=1&looks=1&twists=1&couplings=1&pins=1&screws=1&joint_springs=1&contacts=1&laws=1",
            ),
        ];
        for (path, base) in cases {
            let q = format!("run={id}{base}");
            let plain = ok(&app, path, &q);
            assert_eq!(
                plain,
                ok(&app, path, &format!("{q}&forces=0")),
                "{path}?{q}"
            );
            assert!(!plain.contains("\"forces\""), "{plain}");
            let with = ok(&app, path, &format!("{q}&forces=1"));
            assert_eq!(with, ok(&app, path, &format!("{q}&forces=7")), "{path}?{q}");
            let open = plain.trim_end().strip_suffix('}').unwrap();
            assert!(with.starts_with(open), "{plain}\n{with}");
            let o = keys(&loads(&with).unwrap());
            assert_eq!(o.last().map(String::as_str), Some("forces"), "last");
            assert_eq!(o.len(), keys(&loads(&plain).unwrap()).len() + 1);
        }
        // /api/run takes no forces parameter: its answer is what it was
        let plain = ok(&app, "/api/run", &format!("run={id}&looks=1"));
        assert_eq!(
            plain,
            ok(&app, "/api/run", &format!("run={id}&looks=1&forces=1"))
        );
    }
}

/// `-1`, `x`, empty and `1.5` refused by name on both endpoints, in the
/// same words as `springs` is.
#[test]
fn forces_is_refused_by_name_as_bends_is() {
    let run = packed("bumper_settle", "forces-refused");
    let app = App::new(std::slice::from_ref(&run.dir), None);
    let id = &run.id;
    for path in ["/api/nodes", "/api/turns"] {
        for bad in ["-1", "x", "", "1.5"] {
            let (status, body) = answer(&app, path, &format!("run={id}&forces={bad}"));
            assert_eq!(status, 422, "{path} forces={bad}: {body}");
            assert!(body.contains("\"forces\""), "{path} forces={bad}: {body}");
            let (s2, b2) = answer(&app, path, &format!("run={id}&bends={bad}"));
            if path == "/api/nodes" {
                assert_eq!(s2, 422);
                assert_eq!(body, b2.replace("bends", "forces"), "{path} {bad}");
            }
            let (s3, b3) = answer(&app, path, &format!("run={id}&springs={bad}"));
            assert_eq!(s3, 422);
            assert_eq!(body, b3.replace("springs", "forces"), "{path} {bad}");
        }
    }
}

/// A scene and a run with none (the smoke subset's spring run): asked, both
/// answer `forces: []` as the last field, the answer without it with that
/// field added; unasked, what they did.
#[test]
fn a_scene_and_a_run_without_a_force_law_answer_an_empty_list() {
    let src = involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1/spring");
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "forces-none");
    for e in std::fs::read_dir(&src).unwrap().flatten() {
        std::fs::copy(e.path(), dir.join(e.file_name())).unwrap();
    }
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "trajectory");
    for path in ["/api/turns", "/api/nodes"] {
        let plain = ok(&app, path, &format!("run={id}&springs=1"));
        let with = ok(&app, path, &format!("run={id}&springs=1&forces=1"));
        let open = plain.trim_end().strip_suffix('}').unwrap();
        assert_eq!(with, format!("{open},\"forces\":[]}}"), "{path}");
    }
}

/// The series' bound at its edge: `bumper_settle`'s run (one bumper) reads
/// within the bytes its two arrays take and is refused one byte under them,
/// naming the file, the frames, the force laws and the bytes; a frame count
/// not the file's is refused by its header.
#[test]
fn the_series_hold_to_their_bound_at_its_edge() {
    let run = packed("bumper_settle", "forces-bound");
    let sc = Scene::parse(&run.scene, None).unwrap();
    let path = &run.tendon;
    let frames = npz_f64(path, "t").1[0];
    let n = sc.tendons.as_ref().unwrap().forces.len();
    let bytes = (frames * 2 * n * 8) as u64;
    let f = Forces::read_within(Src::File(path), path, &sc, frames, bytes).unwrap();
    assert_eq!(
        (f.names.clone(), f.per_frame()),
        (vec!["pad".to_string()], 2)
    );
    let e = Forces::read_within(Src::File(path), path, &sc, frames, bytes - 1).unwrap_err();
    for word in [
        path.display().to_string(),
        format!("{frames} frames of {n} force laws' force and length"),
        format!("{bytes} bytes"),
        format!("viewer's {}", bytes - 1),
    ] {
        assert!(e.0.contains(&word), "{word} in {}", e.0);
    }
    println!("forces: refused at {}: {}", bytes - 1, e.0);
    assert_eq!(Forces::read(Src::File(path), path, &sc, frames).unwrap(), f);
    let e = Forces::read(Src::File(path), path, &sc, frames + 1).unwrap_err();
    assert!(e.0.contains("float64"), "{}", e.0);
}

/// A scene whose force laws are not the file's, refused naming the file:
/// the law renamed in the scene beside its run, its kind changed under the
/// same name (a damper where the file's is a magnet), and taken out; the
/// turns alone still answer.
#[test]
fn a_mismatch_with_the_file_is_refused_naming_it() {
    let base = packed("magnet_latch", "forces-mismatch-src");
    let text = ladder("magnet_latch");
    let name = "\"name\": \"catch\"";
    assert_eq!(text.matches(name).count(), 1);
    let renamed = text.replace(name, "\"name\": \"other\"");
    // the law's kind and the section edited in the document (rung AN.6:
    // `forces` is a top-level section of version 19, written one item a
    // line)
    let damper = common::edited(&text, |doc| {
        let law = "forces.catch";
        common::put(doc, law, "kind", common::json("\"damper\""));
        assert_eq!(common::take(doc, law, "F0"), common::json("12.5"));
        assert_eq!(common::take(doc, law, "g0"), common::json("0.004"));
        common::put(doc, law, "damping", common::json("0.5"));
    });
    let none = common::edited(&text, |doc| {
        common::take(doc, "", "forces");
    });
    assert!(
        Scene::parse(&none, None)
            .unwrap()
            .tendons
            .unwrap()
            .forces
            .is_empty()
    );
    for (label, scene, word) in [
        (
            "renamed",
            renamed,
            "meta.forces is not the scene's force laws (forces[0] is \"catch\", a magnet, the \
             scene's \"other\", a magnet)",
        ),
        (
            "kind",
            damper,
            "meta.forces is not the scene's force laws (forces[0] is \"catch\", a magnet, the \
             scene's \"catch\", a damper)",
        ),
        (
            "none",
            none,
            "meta.forces is not the scene's force laws (1 force laws against the scene's 0)",
        ),
    ] {
        let dir =
            involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), &format!("forces-mm-{label}"));
        std::fs::write(dir.join("scene.json"), &scene).unwrap();
        let c = involve_container::Container::open(base.dir.join("magnet_latch.isim")).unwrap();
        std::fs::write(
            dir.join("trajectory.npz"),
            c.read("trajectory.npz").unwrap(),
        )
        .unwrap();
        std::fs::copy(&base.tendon, dir.join("tendon.npz")).unwrap();
        let app = App::new(std::slice::from_ref(&dir), None);
        let id = id_of(&app, "trajectory");
        ok(&app, "/api/turns", &format!("run={id}"));
        let (s, b) = answer(&app, "/api/turns", &format!("run={id}&forces=1"));
        assert_eq!(s, 422, "{b}");
        let detail = loads(&b).unwrap();
        let detail = detail.get("detail").and_then(Json::as_str).unwrap();
        assert!(
            detail.contains("tendon.npz") && detail.contains(word),
            "{word} in {detail}"
        );
        println!("{label}: {detail}");
    }
}

/// A 0-d `<U` npy holding `text` (as the writer writes a tendon.npz's meta).
fn unicode_npy(text: &str) -> Vec<u8> {
    let units: Vec<u32> = text.chars().map(u32::from).collect();
    let mut h = format!(
        "{{'descr': '<U{}', 'fortran_order': False, 'shape': (), }}",
        units.len()
    );
    while (10 + h.len() + 1) % 64 != 0 {
        h.push(' ');
    }
    h.push('\n');
    let mut b = b"\x93NUMPY\x01\x00".to_vec();
    b.extend(u16::try_from(h.len()).unwrap().to_le_bytes());
    b.extend(h.as_bytes());
    for u in units {
        b.extend(u.to_le_bytes());
    }
    b
}

/// `damper_terminal`'s tendon.npz with its `meta.forces` replaced by
/// `forces`, its other members copied as they are.
fn forged(src: &Path, dst: &Path, forces: &str) {
    use std::io::Write;
    let f = std::fs::File::open(src).unwrap();
    let mut z = zip::ZipArchive::new(f).unwrap();
    let mut out = zip::ZipWriter::new(std::fs::File::create(dst).unwrap());
    for i in 0..z.len() {
        let m = z.by_index(i).unwrap();
        if m.name().unwrap() == "meta.npy" {
            drop(m);
            let Json::Object(mut meta) = npz_meta(src) else {
                panic!()
            };
            for (k, v) in &mut meta {
                if k == "forces" {
                    *v = loads(forces).unwrap();
                }
            }
            out.start_file("meta.npy", zip::write::SimpleFileOptions::default())
                .unwrap();
            out.write_all(&unicode_npy(&involve_scene::json::dumps(
                &Json::Object(meta),
                &involve_scene::json::DumpOptions::compact(),
            )))
            .unwrap();
        } else {
            out.raw_copy_file(m).unwrap();
        }
    }
    out.finish().unwrap();
}

/// A forged `meta.forces`, refused naming the file and the entry, never a
/// panic: a list of names (every series' list before AD.5's objects), an
/// entry without its kind, a kind not a string, and the list not a list.
#[test]
fn a_forged_meta_entry_is_refused_naming_the_file() {
    let run = packed("damper_terminal", "forces-forged-src");
    assert_eq!(
        npz_meta(&run.tendon).get("forces"),
        Some(&loads("[{\"name\": \"air\", \"kind\": \"damper\"}]").unwrap())
    );
    for (k, (forgery, word)) in [
        (
            "[\"air\"]",
            "meta.forces[0] is not an object with a string name and a string kind (a string)",
        ),
        (
            "[{\"name\": \"air\"}]",
            "meta.forces[0] is not an object with a string name and a string kind (an object)",
        ),
        (
            "[{\"name\": \"air\", \"kind\": 1}]",
            "meta.forces[0] is not an object with a string name and a string kind (an object)",
        ),
        ("{\"air\": \"damper\"}", "meta has no list forces"),
    ]
    .into_iter()
    .enumerate()
    {
        let dir =
            involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), &format!("forces-forged-{k}"));
        let c = involve_container::Container::open(run.dir.join("damper_terminal.isim")).unwrap();
        for m in ["scene.json", "trajectory.npz"] {
            std::fs::write(dir.join(m), c.read(m).unwrap()).unwrap();
        }
        forged(&run.tendon, &dir.join("tendon.npz"), forgery);
        let app = App::new(std::slice::from_ref(&dir), None);
        let id = id_of(&app, "trajectory");
        ok(&app, "/api/turns", &format!("run={id}"));
        let (s, b) = answer(&app, "/api/turns", &format!("run={id}&forces=1"));
        assert_eq!(s, 422, "{forgery}: {b}");
        assert!(
            b.contains("tendon.npz") && b.contains(word),
            "{word} in {b}"
        );
        println!("{forgery}: {b}");
    }
}

/// The leaves of an answer, as the cap counts them.
fn leaves(j: &Json) -> usize {
    match j {
        Json::Array(a) => a.iter().map(leaves).sum(),
        Json::Object(o) => o.iter().map(|(_, v)| leaves(v)).sum(),
        _ => 1,
    }
}

/// The nodes' cap at its edge, on the lay's function: the bumper answers
/// within a cap of its own values and is refused one value under it, naming
/// its count, its values and the cap; a scene with none answers
/// `forces: []` at a cap of 0.
#[test]
fn the_nodes_answer_holds_to_its_cap_at_its_edge() {
    assert_eq!(TURNS_VALUES_MAX, 1 << 20);
    for looks in [false, true] {
        let sc = Scene::parse(&ladder("bumper_settle"), None).unwrap();
        let all = forces_json(&sc, usize::MAX, looks).unwrap();
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].0, "forces");
        let held = leaves(&all[0].1);
        // a bumper: its name, kind, two bodies by name and index, two points
        // of three, stiffness, damping, rest length, and a colour with looks
        assert_eq!(held, 2 + 2 * 2 + 2 * 3 + 3 + usize::from(looks));
        assert_eq!(forces_json(&sc, held, looks), Ok(all));
        let e = forces_json(&sc, held - 1, looks).unwrap_err();
        assert_eq!((e.items, e.values, e.cap), (1, held, held - 1));
        println!(
            "a bumper (looks {looks}): {held} values, refused at a cap of {}",
            held - 1
        );
    }
    let plain = Scene::load(
        involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1/spring/scene.json"),
    )
    .unwrap();
    assert_eq!(
        forces_json(&plain, 0, true),
        Ok(vec![("forces".to_string(), Json::Array(Vec::new()))])
    );
}

/// The real path, through `App::handle` at the viewer's cap: a scene of
/// magnets each with the format's longest table (`FORCE_TABLE_ROWS`' most,
/// 1024 rows), one magnet more than `TURNS_VALUES_MAX` holds, refused naming
/// `forces`, its count, its values and the cap; the same scene asked
/// without `forces` answers.
#[test]
fn magnets_past_the_answers_cap_are_refused_by_name() {
    let most = involve_scene::validate::FORCE_TABLE_ROWS.hi;
    let last = (1..=4096u32).find(|&r| f64::from(r) == most).unwrap();
    let rows = usize::try_from(last).unwrap();
    // a table of `rows` rows, gaps 0.1 mm apart, the force falling to 0
    let table: Vec<String> = (0..last)
        .map(|k| {
            format!(
                "[{}, {}]",
                f64::from(k) * 1e-4,
                f64::from(last - 1 - k) * 0.01
            )
        })
        .collect();
    let one = by_table(&ladder("magnet_latch"), &format!("[{}]", table.join(", ")));
    let sc = Scene::parse(&one, None).unwrap();
    let per = leaves(&forces_json(&sc, usize::MAX, false).unwrap()[0].1);
    // its name, kind, ends (2 names, 2 indices, 6 numbers), F0 and g0 null,
    // and two numbers a row
    assert_eq!(per, 2 + 4 + 6 + 2 + 2 * rows);
    let n = TURNS_VALUES_MAX / per + 1;
    // the one law made `n`, each named for its place, in the document
    // (rung AN.6: version 19's top-level `forces`)
    let many = common::edited(&one, |doc| {
        let Json::Array(laws) = common::at(doc, "forces") else {
            panic!("forces")
        };
        assert_eq!(laws.len(), 1);
        let law = laws.pop().unwrap();
        for i in 0..n {
            let mut l = law.clone();
            l.set("name", Json::Str(format!("m{i}")));
            laws.push(l);
        }
    });
    let dir = root("forces-many", &many);
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "scene");
    let (status, body) = answer(&app, "/api/nodes", &format!("run={id}&forces=1"));
    assert_eq!(status, 422, "{n} magnets: {}", &body[..body.len().min(400)]);
    let words = format!(
        "forces: its {n} force laws take {} values to answer, more than the viewer's \
         {TURNS_VALUES_MAX} (ask without forces)",
        n * per
    );
    assert!(body.contains(&words), "{words} in {body}");
    ok(&app, "/api/nodes", &format!("run={id}"));
    println!("{n} magnets of {rows} rows, {per} values each: {body}");
}

/// The protocol's words for the kinds' colours are the code's table
/// (ground rule 9): `ui/PROTOCOL.md` names each kind with its colour as
/// `FORCE_COLOURS` holds it, in its order.
#[test]
fn the_protocols_colours_are_the_codes() {
    let page =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../ui/PROTOCOL.md"))
            .unwrap()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
    let [(m, mc), (d, dc), (b, bc)] = FORCE_COLOURS;
    let words = format!("(`FORCE_COLOURS`: a {m} `{mc}`, a {d} `{dc}`, a {b} `{bc}`)");
    assert!(page.contains(&words), "{words}");
}
