//! A scene's laws in the viewer (rung Z.6, 1.16.0, goal-v1.16.0's item 5,
//! its server half): `/api/nodes?laws=1` and `/api/turns?laws=1`, as
//! `contacts.rs` holds the contacts (the law's peer).
//!
//! The runs are the ladder's packed ones (`<case>.isim`, run from the case
//! into a temp folder since rung AN.2, `common::case_isim`; Z.5's
//! files), served from their containers: `cam_lift` (a spline cam under a
//! slide follower), `cam_liftoff` (two cams, frictionless: the run writes no
//! `law_friction`), `ratchet_clicks_mu` (a periodic sawtooth with friction
//! at the pawl's tip) and `law_wedge` (a slide on a slide, with friction);
//! the scenes alone are the ladder's (`tests/cases/`).
//!
//! - `/api/nodes?laws=1` adds a last field `laws`: each law's name, bodies
//!   by name and index, `body_a`'s axis and a point of it in its frame,
//!   sense, interp, period, the follower's point, mu as the run reads it,
//!   and its profile as drawn: the locus of the follower's point in
//!   `body_a`'s frame, checked here against the cam's closed form (the
//!   point's distance from the axis is the follower's laid distance plus
//!   f, at the angle `q_a` back) and the ratchet's (the tooth closes: its
//!   last point is its first turned by the period about the axis);
//! - `/api/turns?laws=1` adds `laws`, each one's `force`, `gap`,
//!   `friction` and wrapped `q_a`: tendon.npz's own arrays number for number
//!   (bit for bit), the friction 0 where the run writes none, `q_a` the
//!   file's `q` of `body_a` wrapped by the table's span;
//! - without it, or with `=0`, each answer is what it was, byte for byte,
//!   and the answer with it is that answer with the field added; a scene
//!   or run with none answers `laws: []`;
//! - it is read as `springs` is: `-1`, `x`, empty or a fraction is 422
//!   naming it, on both endpoints;
//! - it is bounded: the scene's answer within 1,048,576 values (at its
//!   edge, on the lay's function, and a hinge table too long to draw a
//!   degree a chord refused by the endpoint naming `laws`), the series'
//!   arrays within `VIEW_FIELDS_MAX` bytes (at its edge); a scene whose laws
//!   are not the file's is refused naming the file.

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
use involve_viewer::app::{App, TURNS_VALUES_MAX};
use involve_viewer::lay::{LAW_DRAW_TURN, laws_json};
use involve_viewer::turns::{Laws, Src};

/// A ladder case's scene text (`tests/cases/<name>/scene.json`).
fn ladder(name: &str) -> String {
    let p = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/cases")
        .join(name)
        .join("scene.json");
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// A root holding the scene (`scene.json`) alone.
fn root(name: &str, text: &str) -> PathBuf {
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), name);
    std::fs::write(dir.join("scene.json"), text).unwrap();
    dir
}

/// The packed runs this file serves.
const RUNS: [&str; 4] = ["cam_lift", "cam_liftoff", "ratchet_clicks_mu", "law_wedge"];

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

fn points(j: &Json) -> Vec<[f64; 3]> {
    let Some(Json::Array(p)) = j.get("profile") else {
        panic!("profile: {j:?}")
    };
    p.iter().map(|x| v3(Some(x))).collect()
}

/// The protocol's fields of a law in `/api/nodes`, in order.
const LAW_KEYS: [&str; 13] = [
    "name",
    "body_a",
    "body_a_index",
    "body_b",
    "body_b_index",
    "axis",
    "axis_point",
    "sense",
    "interp",
    "period",
    "point",
    "mu",
    "profile",
];

/// A unit vector (the scene's axis made unit, written out here).
fn unit(v: [f64; 3]) -> [f64; 3] {
    let n = v.iter().map(|x| x * x).sum::<f64>().sqrt();
    v.map(|x| x / n)
}

/// `/api/nodes`' laws checked against the scene's own fields, every number
/// but the profile's taken from the scene; the profile a polyline of more
/// points than the table has rows.
fn check_against_scene(scene: &str, body: &str) {
    let sc = Scene::parse(scene, None).unwrap();
    let got = list(body, "laws");
    let want = &sc.tendons.as_ref().unwrap().laws;
    assert_eq!(got.len(), want.len());
    for (g, l) in got.iter().zip(want) {
        assert_eq!(keys(g), LAW_KEYS);
        assert_eq!(text(g, "name"), l.name);
        for (side, b) in [("a", &l.body_a), ("b", &l.body_b)] {
            assert_eq!(text(g, &format!("body_{side}")), b);
            let at = sc.bodies.iter().position(|x| x.name == *b).unwrap();
            assert_eq!(int(g, &format!("body_{side}_index")), at);
        }
        // every law's body_a in the ladder sits at the identity: its axis in
        // its own frame is the scene's, made unit
        let a = sc.body(&l.body_a).unwrap();
        assert_eq!(a.quaternion, [0.0, 0.0, 0.0, 1.0], "[x, y, z, w]");
        assert_eq!(v3(g.get("axis")), unit(a.axis.unwrap()));
        assert_eq!(v3(g.get("axis_point")), [0.0; 3]);
        assert_eq!(text(g, "sense"), l.sense.word());
        assert_eq!(text(g, "interp"), l.interp.word());
        match l.period {
            Some(p) => assert_eq!(num(g, "period"), p),
            None => assert_eq!(g.get("period"), Some(&Json::Null)),
        }
        match l.point {
            Some(p) => assert_eq!(v3(g.get("point")), p),
            None => assert_eq!(g.get("point"), Some(&Json::Null)),
        }
        assert_eq!(num(g, "mu"), sc.law_mu(l));
        // a polyline through the rows, split between them where a hinge
        // turns or a spline bends (a slide on a slide's straight table,
        // law_wedge's, is its rows)
        let bends = sc.body(&l.body_a).unwrap().kind != involve_scene::Kind::Slide
            || sc.body(&l.body_b).unwrap().kind != involve_scene::Kind::Slide
            || l.interp == involve_scene::tendons::LawInterp::Spline;
        let n = points(g).len();
        assert!(
            if bends {
                n > l.profile.len()
            } else {
                n == l.profile.len()
            },
            "{}: {n} points of {} rows",
            l.name,
            l.profile.len()
        );
    }
}

/// `/api/nodes?laws=1` on each case, the scene alone and its packed run:
/// the same answer, the scene's fields, the laws the last field.
#[test]
fn a_law_scene_alone_and_its_run_answer_the_same_laws() {
    for case in RUNS {
        let alone = root(&format!("laws-{case}-alone"), &ladder(case));
        let app = App::new(std::slice::from_ref(&alone), None);
        let sid = id_of(&app, "scene");
        let one = ok(&app, "/api/nodes", &format!("run={sid}&contacts=1&laws=1"));
        let run = packed(case, &format!("laws-{case}-nodes"));
        let app = App::new(std::slice::from_ref(&run.dir), None);
        let two = ok(
            &app,
            "/api/nodes",
            &format!("run={}&contacts=1&laws=1", run.id),
        );
        assert_eq!(one, two, "{case}: the scene alone and its run");
        check_against_scene(&run.scene, &two);
        let order = keys(&loads(&two).unwrap());
        assert_eq!(order.last().map(String::as_str), Some("laws"));
        let laws = list(&two, "laws");
        println!(
            "{case}: {} laws, profiles of {:?} points",
            laws.len(),
            laws.iter().map(|l| points(l).len()).collect::<Vec<_>>()
        );
    }
}

/// The cam's profile in its closed form (`cam_lift`: the cam turns about y
/// through the world's origin, its follower slides on z with its point at
/// its origin, laid at z = `LAID`): each drawn point, in the cam's frame,
/// is `LAID + f(q_a)` from the axis at the angle `-q_a` (the world's +z
/// turned back by the cam's turn), f the table's own (`Law::at`, the
/// solver's); the first and last points the table's rows; no chord turning
/// the cam by more than `LAW_DRAW_TURN`.
#[test]
fn the_cams_profile_is_its_polar_plot_in_the_cams_frame() {
    const LAID: f64 = 0.03;
    let scene = ladder("cam_lift");
    let sc = Scene::parse(&scene, None).unwrap();
    let l = &sc.tendons.as_ref().unwrap().laws[0];
    assert_eq!(sc.body(&l.body_b).unwrap().position, [0.0, 0.0, LAID]);
    let law = involve_tendon::law::Law::new(l, "cam", 0, 0).unwrap();
    let got = laws_json(&sc, usize::MAX).unwrap();
    let pts = points(&got[0].1.clone().into_first());
    let mut worst = 0.0f64;
    let mut prev: Option<f64> = None;
    for p in &pts {
        assert_eq!(p[1], 0.0, "in the plane of the cam's turn: {p:?}");
        let r = p[0].hypot(p[2]);
        // the angle from +z, turned back: the cam turns +q about +y, which
        // takes +z toward +x, so the world's +z is at -q_a in its frame
        let qa = -p[0].atan2(p[2]);
        let want = LAID + law.at(qa, 0.0).at.f;
        worst = worst.max((r - want).abs());
        if let Some(q) = prev {
            let turn = qa - q;
            assert!(
                turn > 0.0 && turn <= LAW_DRAW_TURN * (1.0 + 1e-12),
                "a chord of {turn} rad"
            );
        }
        prev = Some(qa);
    }
    assert!(worst <= 1e-15, "worst |r - (laid + f)| {worst:e} m");
    let (first, last) = (pts[0], pts[pts.len() - 1]);
    assert_eq!(first, [0.0, 0.0, LAID + l.profile[0][1]]);
    let end = l.profile[l.profile.len() - 1];
    assert!(
        (-last[0].atan2(last[2]) - end[0]).abs() <= 1e-15,
        "{last:?}"
    );
    println!(
        "cam_lift: {} points, worst |r - (laid + f(q_a))| {worst:e} m, from {first:?} to {last:?}",
        pts.len()
    );
}

/// The ratchet's tooth (`ratchet_clicks_mu`: the wheel turns about -y
/// through its origin, the pawl's tip on its own hinge): the drawn tooth
/// closes, its last point its first turned by the period about the wheel's
/// axis (the table's ends are equal, and `q_a` one period on is the same
/// world point seen from a wheel turned a period further); its first point
/// the pawl's tip at the pose, in the wheel's frame.
#[test]
fn the_ratchets_tooth_closes_over_its_period() {
    let scene = ladder("ratchet_clicks_mu");
    let sc = Scene::parse(&scene, None).unwrap();
    let l = &sc.tendons.as_ref().unwrap().laws[0];
    let period = l.period.unwrap();
    let got = laws_json(&sc, usize::MAX).unwrap();
    let pts = points(&got[0].1.clone().into_first());
    let (wheel, pawl) = (sc.body(&l.body_a).unwrap(), sc.body(&l.body_b).unwrap());
    assert_eq!(wheel.axis, Some([0.0, -1.0, 0.0]));
    let tip = l.point.unwrap();
    // the pose: q = 0 for both (the wheel's drive starts at 0); the tip in
    // the world, then in the wheel's frame (both at the identity)
    let world = [
        pawl.position[0] + tip[0],
        pawl.position[1] + tip[1],
        pawl.position[2] + tip[2],
    ];
    let first = [
        world[0] - wheel.position[0],
        world[1] - wheel.position[1],
        world[2] - wheel.position[2],
    ];
    let close = |a: [f64; 3], b: [f64; 3], what: &str| {
        for (x, y) in a.iter().zip(&b) {
            assert!((x - y).abs() <= 1e-15, "{what}: {a:?} != {b:?}");
        }
    };
    close(pts[0], first, "the first point");
    // the same world point seen from the wheel turned P further about -y
    // (the wheel's axis): its frame's point turned by -P about -y, that is
    // by +P about +y, (x, z) -> (x cos P + z sin P, -x sin P + z cos P)
    let (s, c) = period.sin_cos();
    let turned = [
        first[0] * c + first[2] * s,
        first[1],
        -first[0] * s + first[2] * c,
    ];
    let last = pts[pts.len() - 1];
    let near = last
        .iter()
        .zip(&turned)
        .map(|(x, y)| (x - y).abs())
        .fold(0.0, f64::max);
    assert!(
        near <= 1e-15,
        "the tooth closes: {last:?} against {turned:?}"
    );
    // each piece at a degree a chord at most, on the wheel's turn or the
    // pawl's: the face's 0.2 rad over 5 mrad of the wheel is the pawl's
    let chords: usize = l
        .profile
        .windows(2)
        .map(|w| {
            let turn = (w[1][0] - w[0][0]).abs().max((w[1][1] - w[0][1]).abs());
            (0..10_000)
                .find(|k| f64::from(*k) * LAW_DRAW_TURN >= turn)
                .unwrap()
        })
        .map(|k: u32| usize::try_from(k).unwrap())
        .sum();
    assert_eq!(pts.len(), chords + 1);
    println!(
        "ratchet_clicks_mu: {} points over a period of {period} rad, closes to {near:e}",
        pts.len()
    );
}

/// A tendon.npz's float64 array, with its shape.
fn npz_f64(p: &Path, k: &str) -> (Vec<f64>, Vec<usize>) {
    let mut z = involve_viewer::npz::Npz::open(p).unwrap();
    let a = z.array(k).unwrap();
    (a.to_f64().unwrap(), a.shape.clone())
}

fn npz_has(p: &Path, k: &str) -> bool {
    involve_viewer::npz::Npz::open(p).unwrap().has(k)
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

/// Every value of an answer's `laws` compared with the file's arrays bit
/// for bit, frames `first ..` of the file: `force`, `gap` and `friction`
/// its own columns (`friction` 0 where the file has none), `q_a` its `q`'s
/// column of `body_a` (by `meta.dofs`) wrapped here by the table's span,
/// `q - floor((q - x_0) / P) P`.  The count compared.
fn compare(entries: &[Json], tendon: &Path, scene: &str, first: usize, label: &str) -> usize {
    let sc = Scene::parse(scene, None).unwrap();
    let laws = &sc.tendons.as_ref().unwrap().laws;
    let meta = npz_meta(tendon);
    let Some(Json::Array(names)) = meta.get("laws") else {
        panic!("{label}: meta.laws")
    };
    let Some(Json::Array(dofs)) = meta.get("dofs") else {
        panic!("{label}: meta.dofs")
    };
    assert_eq!(entries.len(), names.len());
    let n = names.len();
    let (q, qs) = npz_f64(tendon, "q");
    let nq = qs[1];
    let mut compared = 0;
    for (j, ((e, name), l)) in entries.iter().zip(names).zip(laws).enumerate() {
        assert_eq!(
            keys(e),
            ["name", "force", "gap", "friction", "q_a"],
            "{label}"
        );
        assert_eq!(e.get("name"), Some(name), "meta.laws' name");
        for (field, array) in [
            ("force", "law_force"),
            ("gap", "law_gap"),
            ("friction", "law_friction"),
        ] {
            let got = series(e.get(field));
            let file = if npz_has(tendon, array) {
                let (v, shape) = npz_f64(tendon, array);
                assert_eq!(shape[1], n, "{array}");
                v
            } else {
                assert_eq!(
                    field, "friction",
                    "{label}: only law_friction may be absent"
                );
                vec![0.0; (first + got.len()) * n]
            };
            for (f, x) in got.iter().enumerate() {
                assert_eq!(
                    x.to_bits(),
                    file[(first + f) * n + j].to_bits(),
                    "{label} laws[{j}].{field} frame {}",
                    first + f
                );
                compared += 1;
            }
        }
        let col = dofs
            .iter()
            .position(|d| d.as_str() == Some(l.body_a.as_str()))
            .unwrap();
        let x0 = l.profile[0][0];
        let span = l.profile[l.profile.len() - 1][0] - x0;
        for (f, x) in series(e.get("q_a")).iter().enumerate() {
            let raw = q[(first + f) * nq + col];
            let want = if l.period.is_some() {
                raw - ((raw - x0) / span).floor() * span
            } else {
                raw
            };
            assert_eq!(
                x.to_bits(),
                want.to_bits(),
                "{label} laws[{j}].q_a frame {}",
                first + f
            );
            compared += 1;
        }
    }
    compared
}

/// `/api/turns?laws=1` on each packed run: each law by its meta name, each
/// field the file's own array number for number (bit for bit), the laws the
/// last field after every other series asked; a window of the run its
/// frames; the cap counting their four values a law a frame.
#[test]
fn the_laws_series_are_the_files_arrays_number_for_number() {
    for case in RUNS {
        let run = packed(case, &format!("laws-{case}-series"));
        let app = App::new(std::slice::from_ref(&run.dir), None);
        let body = loads(&ok(
            &app,
            "/api/turns",
            &format!("run={}&joints=1&springs=1&contacts=1&laws=1", run.id),
        ))
        .unwrap();
        let order = keys(&body);
        assert_eq!(order.last().map(String::as_str), Some("laws"));
        let frames = int(&body, "count");
        assert_eq!(npz_f64(&run.tendon, "t").1, [frames], "the whole run");
        let Some(Json::Array(entries)) = body.get("laws") else {
            panic!("{case}")
        };
        let compared = compare(entries, &run.tendon, &run.scene, 0, case);
        assert_eq!(compared, frames * entries.len() * 4);
        let rubbed = npz_has(&run.tendon, "law_friction");
        let force = series(entries[0].get("force"));
        let gap = series(entries[0].get("gap"));
        let pressed = force.iter().filter(|f| f.abs() > 0.0).count();
        assert!(pressed > 0, "{case}: the law holds in the run");
        let qa = series(entries[0].get("q_a"));
        println!(
            "{case}: {frames} frames x {} laws x 4 values, {compared} bit for bit \
             (law_friction {}); pressed in {pressed} frames, the last force {} and gap {}, \
             q_a from {} to {}",
            entries.len(),
            if rubbed { "read" } else { "absent: 0" },
            force[frames - 1],
            gap[frames - 1],
            qa.iter().copied().fold(f64::INFINITY, f64::min),
            qa.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        );
        // a window of the run: the file's frames from `first`
        let first = 3;
        let win = loads(&ok(
            &app,
            "/api/turns",
            &format!("run={}&start={first}&count=5&laws=1", run.id),
        ))
        .unwrap();
        let Some(Json::Array(w)) = win.get("laws") else {
            panic!()
        };
        assert_eq!(series(w[0].get("q_a")).len(), 5);
        assert_eq!(
            compare(w, &run.tendon, &run.scene, first, case),
            5 * 4 * w.len()
        );
        // the cap counts the values a frame
        let sc = Scene::parse(&run.scene, None).unwrap();
        let per = Laws::read(Src::File(&run.tendon), &run.tendon, &sc, frames)
            .unwrap()
            .per_frame();
        assert_eq!(per, 4 * entries.len());
        let all = loads(&ok(
            &app,
            "/api/turns",
            &format!("run={}&count=1000000000&laws=1", run.id),
        ))
        .unwrap();
        let clamped = int(&all, "count");
        assert!(clamped == frames && clamped * per <= TURNS_VALUES_MAX);
    }
    // a periodic table's q_a stays inside its table while the wheel turns
    // on past it (ratchet_clicks_mu: over three teeth)
    let run = packed("ratchet_clicks_mu", "laws-wrapped");
    let app = App::new(std::slice::from_ref(&run.dir), None);
    let body = loads(&ok(&app, "/api/turns", &format!("run={}&laws=1", run.id))).unwrap();
    let Some(Json::Array(wrapped)) = body.get("laws") else {
        panic!()
    };
    let qa = series(wrapped[0].get("q_a"));
    let sc = Scene::parse(&run.scene, None).unwrap();
    let pitch = sc.tendons.as_ref().unwrap().laws[0].period.unwrap();
    assert!(qa.iter().all(|&x| (0.0..=pitch).contains(&x)), "{qa:?}");
    let (q, qs) = npz_f64(&run.tendon, "q");
    let turned = (0..qs[0]).map(|f| q[f * qs[1]]).fold(0.0, f64::max);
    assert!(
        turned > 2.0 * pitch,
        "the wheel turns past two teeth: {turned}"
    );
    let alone = root("laws-series-alone", &ladder("cam_lift"));
    let app = App::new(std::slice::from_ref(&alone), None);
    let sid = id_of(&app, "scene");
    let (s, b) = answer(&app, "/api/turns", &format!("run={sid}&laws=1"));
    assert_eq!(s, 404, "{b}");
}

/// The field added at the end, and nothing else moved: for each base query
/// of both endpoints, `=0` and no parameter answer the same bytes, `=7` the
/// same as `=1`, and that answer is the plain one with its last field added.
#[test]
fn without_it_the_answer_is_what_it_was_and_with_it_the_field_is_added() {
    let run = packed("ratchet_clicks_mu", "laws-bytes");
    let app = App::new(std::slice::from_ref(&run.dir), None);
    let id = &run.id;
    let cases = [
        ("/api/turns", ""),
        ("/api/turns", "&joints=1&rates=1"),
        (
            "/api/turns",
            "&springs=1&twists=1&runners=1&couplings=1&pins=1&screws=1&joint_springs=1&contacts=1",
        ),
        ("/api/nodes", ""),
        ("/api/nodes", "&bends=1"),
        (
            "/api/nodes",
            "&springs=1&looks=1&twists=1&couplings=1&pins=1&screws=1&joint_springs=1&contacts=1",
        ),
    ];
    for (path, base) in cases {
        let q = format!("run={id}{base}");
        let plain = ok(&app, path, &q);
        assert_eq!(plain, ok(&app, path, &format!("{q}&laws=0")), "{path}?{q}");
        assert!(!plain.contains("\"laws\""), "{plain}");
        let with = ok(&app, path, &format!("{q}&laws=1"));
        assert_eq!(with, ok(&app, path, &format!("{q}&laws=7")), "{path}?{q}");
        let open = plain.trim_end().strip_suffix('}').unwrap();
        assert!(with.starts_with(open), "{plain}\n{with}");
        let o = keys(&loads(&with).unwrap());
        assert_eq!(o.last().map(String::as_str), Some("laws"), "last");
        assert_eq!(o.len(), keys(&loads(&plain).unwrap()).len() + 1);
    }
}

#[test]
fn laws_is_refused_by_name_as_springs_is() {
    let run = packed("cam_lift", "laws-refused");
    let app = App::new(std::slice::from_ref(&run.dir), None);
    let id = &run.id;
    for path in ["/api/nodes", "/api/turns"] {
        for bad in ["-1", "x", "", "1.5"] {
            let (status, body) = answer(&app, path, &format!("run={id}&laws={bad}"));
            assert_eq!(status, 422, "{path} laws={bad}: {body}");
            assert!(body.contains("\"laws\""), "{path} laws={bad}: {body}");
            let (s2, b2) = answer(&app, path, &format!("run={id}&springs={bad}"));
            assert_eq!(s2, 422);
            assert_eq!(body, b2.replace("springs", "laws"), "{path} {bad}");
        }
    }
}

/// A scene and a run with none (the smoke subset's spring run): asked, both
/// answer `laws: []` as the last field, the answer without it with that
/// field added; unasked, what they did.
#[test]
fn a_scene_and_a_run_without_a_law_answer_an_empty_list() {
    let src = involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1/spring");
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "laws-none");
    for e in std::fs::read_dir(&src).unwrap().flatten() {
        std::fs::copy(e.path(), dir.join(e.file_name())).unwrap();
    }
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "trajectory");
    for path in ["/api/turns", "/api/nodes"] {
        let plain = ok(&app, path, &format!("run={id}&springs=1"));
        let with = ok(&app, path, &format!("run={id}&springs=1&laws=1"));
        let open = plain.trim_end().strip_suffix('}').unwrap();
        assert_eq!(with, format!("{open},\"laws\":[]}}"), "{path}");
    }
}

/// The series' bound at its edge: `cam_liftoff`'s run (two frictionless
/// laws, no `law_friction`) reads within the bytes its arrays take (its
/// force and gap two values a law a frame, and `q`'s columns) and is
/// refused one byte under them, naming the file, the frames, the laws and
/// the bytes; a frame count not the file's is refused by its header.
#[test]
fn the_series_hold_to_their_bound_at_its_edge() {
    let run = packed("cam_liftoff", "laws-bound");
    let sc = Scene::parse(&run.scene, None).unwrap();
    let path = &run.tendon;
    assert!(!npz_has(path, "law_friction"));
    let (_, qs) = npz_f64(path, "q");
    let frames = qs[0];
    let bytes = (frames * (2 * 2 + qs[1]) * 8) as u64;
    let l = Laws::read_within(Src::File(path), path, &sc, frames, bytes).unwrap();
    assert_eq!(
        (l.names.clone(), l.per_frame()),
        (vec!["slow".to_string(), "fast".to_string()], 8)
    );
    assert!(l.friction.iter().all(|&f| f == 0.0));
    let e = Laws::read_within(Src::File(path), path, &sc, frames, bytes - 1).unwrap_err();
    for word in [
        path.display().to_string(),
        format!("{frames} frames of 2 laws' force, gap, friction and q_a"),
        format!("{bytes} bytes"),
        format!("viewer's {}", bytes - 1),
    ] {
        assert!(e.0.contains(&word), "{word} in {}", e.0);
    }
    println!("laws: refused at {}: {}", bytes - 1, e.0);
    assert_eq!(Laws::read(Src::File(path), path, &sc, frames).unwrap(), l);
    let e = Laws::read(Src::File(path), path, &sc, frames + 1).unwrap_err();
    assert!(e.0.contains("float64"), "{}", e.0);
}

/// A scene whose laws are not the file's, refused naming the file: the law
/// renamed in the scene beside its run, and taken out (the cam's spring and
/// cord left); the turns alone still answer.
#[test]
fn a_mismatch_with_the_file_is_refused_naming_it() {
    let base = packed("cam_lift", "laws-mismatch-src");
    let text = ladder("cam_lift");
    // the law renamed and the section taken out in the document (rung AN.6:
    // `laws` is a top-level section of version 19, written one item a line)
    let renamed = common::edited(&text, |doc| {
        common::put(doc, "laws.profile", "name", common::json("\"other\""));
    });
    let none = common::edited(&text, |doc| {
        common::take(doc, "", "laws");
    });
    assert!(
        Scene::parse(&none, None)
            .unwrap()
            .tendons
            .unwrap()
            .laws
            .is_empty()
    );
    for (name, scene, word) in [
        (
            "renamed",
            renamed,
            "meta.laws is not the scene's laws (1 laws against the scene's 1)",
        ),
        (
            "none",
            none,
            "meta.laws is not the scene's laws (1 laws against the scene's 0)",
        ),
    ] {
        let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), &format!("laws-mm-{name}"));
        std::fs::write(dir.join("scene.json"), &scene).unwrap();
        let c = involve_container::Container::open(base.dir.join("cam_lift.isim")).unwrap();
        std::fs::write(
            dir.join("trajectory.npz"),
            c.read("trajectory.npz").unwrap(),
        )
        .unwrap();
        std::fs::copy(&base.tendon, dir.join("tendon.npz")).unwrap();
        let app = App::new(std::slice::from_ref(&dir), None);
        let id = id_of(&app, "trajectory");
        ok(&app, "/api/turns", &format!("run={id}"));
        let (s, b) = answer(&app, "/api/turns", &format!("run={id}&laws=1"));
        assert_eq!(s, 422, "{b}");
        assert!(
            b.contains("tendon.npz") && b.contains(word),
            "{word} in {b}"
        );
        println!("{name}: {b}");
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

/// The nodes' cap at its edge, on the lay's function: the ratchet's law
/// answers within a cap of its own values and is refused one value under
/// it, naming its count, its values and the cap; a scene with none answers
/// `laws: []` at a cap of 0.  The endpoint's own cap is `TURNS_VALUES_MAX`,
/// 2^20: a cam's table spanning the format's whole angle (two rows, -10000
/// to 10000 rad, so a degree a chord is more points than the cap holds) is
/// refused by the endpoint naming `laws`, before any point is laid.
#[test]
fn the_nodes_answer_holds_to_its_cap_at_its_edge() {
    assert_eq!(TURNS_VALUES_MAX, 1 << 20);
    let sc = Scene::parse(&ladder("ratchet_clicks_mu"), None).unwrap();
    let all = laws_json(&sc, usize::MAX).unwrap();
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].0, "laws");
    let held = leaves(&all[0].1);
    assert_eq!(laws_json(&sc, held), Ok(all));
    let e = laws_json(&sc, held - 1).unwrap_err();
    assert_eq!((e.items, e.values, e.cap), (1, held, held - 1));
    println!("laws: {held} values, refused at a cap of {}", held - 1);
    let plain = Scene::load(
        involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1/spring/scene.json"),
    )
    .unwrap();
    assert_eq!(
        laws_json(&plain, 0),
        Ok(vec![("laws".to_string(), Json::Array(Vec::new()))])
    );
    // the endpoint past its cap
    // the cam's table replaced in its document (rung AN.6: version 19's
    // top-level `laws`)
    let wide = common::edited(&ladder("cam_lift"), |doc| {
        common::put(
            doc,
            "laws.profile",
            "profile",
            common::json("[[-10000, 0], [10000, 0.01]]"),
        );
    });
    let wsc = Scene::parse(&wide, None).unwrap();
    let e = laws_json(&wsc, TURNS_VALUES_MAX).unwrap_err();
    let chords = (20000.0 / LAW_DRAW_TURN).ceil();
    assert!(
        f64::from(u32::try_from(e.values).unwrap()) > 3.0 * chords,
        "{e:?}"
    );
    let dir = root("laws-wide", &wide);
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "scene");
    let (s, b) = answer(&app, "/api/nodes", &format!("run={id}&laws=1"));
    assert_eq!(s, 422, "{}", &b[..b.len().min(400)]);
    assert!(
        b.contains(&format!("laws: its 1 laws take {} values", e.values))
            && b.contains(&format!("the viewer's {TURNS_VALUES_MAX}")),
        "{b}"
    );
    println!("a table of 20000 rad: {b}");
    ok(&app, "/api/nodes", &format!("run={id}"));
}

/// The first element of a one-item list: the `laws` list's only law.
trait First {
    fn into_first(self) -> Json;
}

impl First for Json {
    fn into_first(self) -> Json {
        match self {
            Json::Array(mut a) if !a.is_empty() => a.swap_remove(0),
            other => panic!("{other:?}"),
        }
    }
}

/// The protocol's words for the drawing's bounds are the code's constants
/// (ground rule 9): `ui/PROTOCOL.md` names each with its value as the code
/// holds it, a degree a chord and the spline's fewest chords.
#[test]
fn the_protocols_drawing_bounds_are_the_codes() {
    let page =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../ui/PROTOCOL.md"))
            .unwrap();
    assert_eq!(LAW_DRAW_TURN.to_degrees(), 1.0, "the page says a degree");
    assert!(
        page.contains("by more than a degree (`LAW_DRAW_TURN`, pi / 180 rad)"),
        "LAW_DRAW_TURN"
    );
    let spline = format!(
        "at least `LAW_SPLINE_CHORDS` ({}) chords",
        involve_viewer::lay::LAW_SPLINE_CHORDS
    );
    assert!(page.contains(&spline), "{spline}");
}
