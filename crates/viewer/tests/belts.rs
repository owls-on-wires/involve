//! The belt in the viewer (rung AB.6, 1.18.0, goal-v1.18.0's item 5, its
//! server half): what the protocol says of a closed cord and a toothed wrap.
//!
//! The runs are the ladder's packed belt runs (`<case>.isim`, run from the
//! case into a temp folder since rung AN.2, `common::case_isim`;
//! AB.5's files): `belt_slip` (two belts over two pulleys each, one held and
//! one slipping on its small pulley) and `belt_tensioner` (the same with an
//! idler on a loaded carriage, three wraps a belt).  The toothed wrap is the
//! design check's `tests/design/belt/toothed` scene, served alone.
//!
//! - `/api/nodes` gives a closed cord's entry a last key `closed: true` and a
//!   toothed wrap `teeth: true` after its `turns`; a cord or wrap without has
//!   no key, so a run with no belt answers as it did (its answer carries
//!   neither word);
//! - `/api/run` gives a closed cord's cable `closed: true` after its
//!   `tension_max` (before `looks=1`'s `color`), for a run from its
//!   trajectory's meta and for a scene alone from the scene; its route (a
//!   scene alone's) and its points close the loop;
//! - the tensions `/api/frames` carries for a belt (IVF1's float32 a point)
//!   are `tendon.npz`'s `tension` columns cast to float32, every frame,
//!   every point, each point's segment as the closed route lays it; the
//!   wraps' angles `/api/turns` carries are its `theta` columns bit for bit;
//! - a trajectory's meta whose `closed` is not a bool, or is not what the
//!   scene beside it says, is refused by name (422, the file named).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::float_cmp,
    clippy::cast_possible_truncation,
    clippy::many_single_char_names,
    clippy::similar_names,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

mod common;

use std::io::Write;
use std::path::{Path, PathBuf};

use involve_scene::Scene;
use involve_scene::json::{DumpOptions, Json, dumps, loads};
use involve_scene::tendons::NodeKind;
use involve_viewer::app::App;
use involve_viewer::npz::Npz;

/// The repository's root.
fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A root of its own holding the packed ladder run `case`, and the run's
/// members, unpacked beside it for the test's own reading.
struct Packed {
    /// The run's folder and the members' beside it, removed when this drops.
    _temps: [common::Temp; 2],
    dir: PathBuf,
    id: String,
    tendon: PathBuf,
    scene: String,
    members: Vec<(String, Vec<u8>)>,
}

fn packed(case: &str, name: &str) -> Packed {
    let file = format!("{case}.isim");
    let tmp = common::Temp::new(name);
    let dir = tmp.path().to_path_buf();
    common::case_isim(case, &dir);
    let c = involve_container::Container::open(dir.join(&file)).unwrap();
    let members: Vec<(String, Vec<u8>)> = c
        .members()
        .iter()
        .map(|m| (m.clone(), c.read(m).unwrap()))
        .collect();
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
        members,
    }
}

/// A scene file served alone, from a root of its own: the app and the id.
fn alone(scene: &Path, name: &str) -> (App, String) {
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), name);
    std::fs::create_dir_all(dir.join("s")).unwrap();
    std::fs::copy(scene, dir.join("s/scene.json")).unwrap();
    (
        App::new(std::slice::from_ref(&dir), None),
        "0%2Fs%2Fscene.json".into(),
    )
}

fn answer(app: &App, path: &str, query: &str) -> (u16, Vec<u8>) {
    let r = app.handle("GET", path, query);
    (r.status, r.body.to_vec())
}

fn ok(app: &App, path: &str, query: &str) -> String {
    let (status, body) = answer(app, path, query);
    let body = String::from_utf8_lossy(&body).into_owned();
    assert_eq!(
        status,
        200,
        "{path}?{query}: {}",
        &body[..body.len().min(400)]
    );
    body
}

fn keys(j: &Json) -> Vec<String> {
    let Json::Object(o) = j else { panic!("{j:?}") };
    o.iter().map(|(k, _)| k.clone()).collect()
}

fn arr(j: Option<&Json>) -> &[Json] {
    match j {
        Some(Json::Array(a)) => a,
        other => panic!("not an array: {other:?}"),
    }
}

fn int(j: &Json, k: &str) -> usize {
    match j.get(k) {
        Some(Json::Int(n)) => usize::try_from(*n).unwrap(),
        other => panic!("{k}: {other:?}"),
    }
}

/// An array of a `.npz` as float64 values in C order, and its shape.
fn npz_f64(p: &Path, k: &str) -> (Vec<f64>, Vec<usize>) {
    let mut z = Npz::open(p).unwrap();
    let a = z.array(k).unwrap();
    (a.to_f64().unwrap(), a.shape.clone())
}

/// A `.npz`'s meta.
fn npz_meta(p: &Path) -> Json {
    let mut z = Npz::open(p).unwrap();
    loads(&z.array("meta").unwrap().to_str().unwrap()).unwrap()
}

/// The column of `name` in the meta's list `k`.
fn column(meta: &Json, k: &str, name: &str) -> usize {
    arr(meta.get(k))
        .iter()
        .position(|n| n.as_str() == Some(name))
        .unwrap_or_else(|| panic!("meta.{k} has no {name}"))
}

/// One decoded IVF1 record: its frame and, a cable each, its points' count
/// and its m - 1 segment tensions.
struct Record {
    frame: u32,
    cables: Vec<(usize, Vec<f32>)>,
}

fn u32_at(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes(b[o..o + 4].try_into().unwrap())
}

/// An IVF1 chunk (`ui/PROTOCOL.md`, "Frames") decoded: its records, each
/// cable's points skipped and its tensions kept.
fn decode(b: &[u8]) -> Vec<Record> {
    assert_eq!(&b[..4], b"IVF1");
    let h = u32_at(b, 4) as usize;
    let head = loads(std::str::from_utf8(&b[8..8 + h]).unwrap().trim_end()).unwrap();
    let (count, nb, nc) = (
        int(&head, "count"),
        int(&head, "bodies"),
        int(&head, "cables"),
    );
    let base = 8 + h + 4 * (count + 1);
    (0..count)
        .map(|r| {
            let mut o = base + u32_at(b, 8 + h + 4 * r) as usize;
            let frame = u32_at(b, o);
            o += 8 + 4 * nb * (3 + 4 + 1);
            let cables = (0..nc)
                .map(|_| {
                    let m = u32_at(b, o) as usize;
                    o += 4 + 12 * m;
                    let t = (0..m.saturating_sub(1))
                        .map(|i| {
                            f32::from_le_bytes(b[o + 4 * i..o + 4 * i + 4].try_into().unwrap())
                        })
                        .collect();
                    o += 4 * m.saturating_sub(1) + m;
                    o += (4 - o % 4) % 4;
                    (m, t)
                })
                .collect();
            Record { frame, cables }
        })
        .collect()
}

/// Each drawn point's segment on a closed route, as
/// `route::closed_cable_geometry` lays it: a wrap's in-tangent point the
/// segment before it, its marker and out-tangent point its own; a via's
/// point its own; and the closing point (the first's place again) the last
/// segment's.  A segment is named by the node it starts from.
fn closed_point_segments(kinds: &[&NodeKind]) -> Vec<usize> {
    let n = kinds.len();
    let prev = |k: usize| (k + n - 1) % n;
    let mut seg = Vec::new();
    for (k, kind) in kinds.iter().enumerate() {
        match kind {
            NodeKind::Wrap { .. } => seg.extend([prev(k), k, k]),
            _ => seg.push(k),
        }
    }
    seg.push(prev(0));
    seg
}

/// `/api/nodes` says a closed cord and a toothed wrap only where they are:
/// each belt of the two runs ends with `closed: true` and no node of theirs
/// is an `end` or says `teeth`; the toothed design scene's wraps each say
/// `teeth: true` after `turns`; a run without a belt (the smoke capstan's,
/// a wrap on an open cord) says neither word anywhere.
#[test]
fn nodes_say_closed_and_teeth_only_where_they_hold() {
    for case in ["belt_slip", "belt_tensioner"] {
        let run = packed(case, &format!("belts-nodes-{case}"));
        let app = App::new(std::slice::from_ref(&run.dir), None);
        let body = ok(&app, "/api/nodes", &format!("run={}", run.id));
        let doc = loads(&body).unwrap();
        let cables = arr(doc.get("cables"));
        assert_eq!(cables.len(), 2, "{case}");
        for c in cables {
            assert_eq!(keys(c), ["name", "diameter", "nodes", "closed"], "{case}");
            assert_eq!(c.get("closed"), Some(&Json::Bool(true)), "{case}");
            for n in arr(c.get("nodes")) {
                assert_eq!(n.get("type").and_then(Json::as_str), Some("wrap"), "{case}");
                assert!(n.get("teeth").is_none(), "{case}: a smooth pulley: {n:?}");
            }
        }
        assert!(!body.contains("teeth"), "{case}");
        println!(
            "{case}: {} belts, each closed: true, no teeth",
            cables.len()
        );
    }
    // a toothed belt, its scene alone
    let (app, id) = alone(
        &repo().join("tests/design/belt/toothed/scene.json"),
        "belts-toothed",
    );
    let doc = loads(&ok(&app, "/api/nodes", &format!("run={id}"))).unwrap();
    let c = &arr(doc.get("cables"))[0];
    assert_eq!(c.get("closed"), Some(&Json::Bool(true)));
    let nodes = arr(c.get("nodes"));
    for n in nodes {
        let k = keys(n);
        assert_eq!(&k[k.len() - 2..], ["turns", "teeth"], "{n:?}");
        assert_eq!(n.get("teeth"), Some(&Json::Bool(true)));
    }
    println!("toothed: {} wraps, each teeth: true", nodes.len());
    // no belt: neither word
    let smoke = involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1");
    let app = App::new(std::slice::from_ref(&smoke), None);
    let id = "0%2Fcapstan_180_mu0.3_x1.01%2Ftrajectory.npz";
    for (path, q) in [
        ("/api/nodes", format!("run={id}")),
        ("/api/run", format!("run={id}&looks=1")),
    ] {
        let body = ok(&app, path, &q);
        assert!(body.contains("\"wrap\"") || path == "/api/run", "{body}");
        assert!(
            !body.contains("closed") && !body.contains("teeth"),
            "{path}: {body}"
        );
    }
}

/// `/api/run` says a closed cord for a run (from its trajectory's meta) and
/// for a scene alone (from the scene), right after `tension_max`, with
/// `looks=1`'s `color` still the last key; a run's points and a scene
/// alone's route close the loop.
#[test]
fn the_summary_says_closed_for_a_run_and_a_scene_alone() {
    let run = packed("belt_slip", "belts-summary");
    let app = App::new(std::slice::from_ref(&run.dir), None);
    let plain = loads(&ok(&app, "/api/run", &format!("run={}", run.id))).unwrap();
    let looks = loads(&ok(&app, "/api/run", &format!("run={}&looks=1", run.id))).unwrap();
    for (c, l) in arr(plain.get("cables"))
        .iter()
        .zip(arr(looks.get("cables")))
    {
        let k = keys(c);
        assert_eq!(&k[k.len() - 2..], ["tension_max", "closed"], "{c:?}");
        assert_eq!(c.get("closed"), Some(&Json::Bool(true)));
        let mut kl = k.clone();
        kl.push("color".into());
        assert_eq!(keys(l), kl);
        // two wraps, three points each, and the closing point
        assert_eq!(int(c, "points"), 7);
    }
    // the run's points close: the first frame's last point is its first
    let x = {
        let z = involve_viewer::traj::TrajectoryView::open_bytes(
            std::sync::Arc::new(
                run.members
                    .iter()
                    .find(|(m, _)| m == "trajectory.npz")
                    .unwrap()
                    .1
                    .clone(),
            ),
            Path::new("trajectory.npz"),
        )
        .unwrap();
        assert_eq!(z.closed, [true, true]);
        let (s, e) = z.cables[0];
        let x = z.field("x").unwrap();
        let x = x.f32();
        (x[3 * s..3 * s + 3].to_vec(), x[3 * (e - 1)..3 * e].to_vec())
    };
    assert_eq!(x.0, x.1, "the loop closes");
    // a scene alone
    let (app, id) = alone(
        &repo().join("tests/cases/belt_slip/scene.json"),
        "belts-alone",
    );
    let doc = loads(&ok(&app, "/api/run", &format!("run={id}"))).unwrap();
    for c in arr(doc.get("cables")) {
        assert_eq!(c.get("closed"), Some(&Json::Bool(true)));
        let route = arr(c.get("route"));
        assert_eq!(route.first(), route.last(), "the laid loop closes");
        assert_eq!(route.len(), 7);
    }
    println!("belt_slip: /api/run closed: true on both belts, a run and the scene alone");
}

/// The server's numbers for a belt against `tendon.npz`, number for number:
/// every frame of `belt_slip` and `belt_tensioner`, chunk by chunk, each
/// point's tension from `/api/frames` the float32 of its segment's `tension`
/// column (the segment the closed route gives it), and each wrap's angle
/// from `/api/turns` its `theta` column bit for bit.
#[test]
fn tensions_and_thetas_are_tendon_npzs_number_for_number() {
    for case in ["belt_slip", "belt_tensioner"] {
        let run = packed(case, &format!("belts-numbers-{case}"));
        let app = App::new(std::slice::from_ref(&run.dir), None);
        let sc = Scene::parse(&run.scene, None).unwrap();
        let td = sc.tendons.as_ref().unwrap();
        let meta = npz_meta(&run.tendon);
        let (tension, tsh) = npz_f64(&run.tendon, "tension");
        let (theta, thsh) = npz_f64(&run.tendon, "theta");
        let frames = tsh[0];
        let (ns, nn) = (tsh[1], thsh[1]);
        // tensions, every frame, through the frames' chunks
        let (mut seen, mut tensions) = (0usize, 0usize);
        while seen < frames {
            let (status, b) = answer(
                &app,
                "/api/frames",
                &format!("run={}&start={seen}&count=100000", run.id),
            );
            assert_eq!(status, 200, "{case}");
            let recs = decode(&b);
            assert!(!recs.is_empty());
            for r in &recs {
                let f = r.frame as usize;
                assert_eq!(f, seen, "{case}");
                for (c, (m, t)) in td.cables.iter().zip(&r.cables) {
                    assert!(c.closed, "{case}: {}", c.name);
                    let kinds: Vec<&NodeKind> = c.nodes.iter().map(|n| &n.kind).collect();
                    let seg = closed_point_segments(&kinds);
                    assert_eq!(*m, seg.len(), "{case} {} frame {f}: points", c.name);
                    for (i, (&ti, &j)) in t.iter().zip(&seg).enumerate() {
                        let col = column(&meta, "segments", &format!("{}:{j}", c.name));
                        let want = tension[f * ns + col] as f32;
                        assert_eq!(
                            ti.to_bits(),
                            want.to_bits(),
                            "{case} {} frame {f} point {i} (segment {j}): {ti} against {want}",
                            c.name
                        );
                        tensions += 1;
                    }
                }
                seen += 1;
            }
        }
        // the wraps' angles, every frame
        let (mut first, mut thetas) = (0usize, 0usize);
        while first < frames {
            let doc = loads(&ok(
                &app,
                "/api/turns",
                &format!("run={}&start={first}&count=100000", run.id),
            ))
            .unwrap();
            let count = int(&doc, "count");
            assert!(count > 0);
            for (c, e) in td.cables.iter().zip(arr(doc.get("cables"))) {
                let wraps: Vec<usize> = arr(e.get("wraps")).iter().map(int_of).collect();
                assert_eq!(wraps, (0..c.nodes.len()).collect::<Vec<_>>(), "{case}");
                for (i, row) in arr(e.get("theta")).iter().enumerate() {
                    let f = first + i;
                    for (&k, x) in wraps.iter().zip(arr(Some(row))) {
                        let n = &c.nodes[k];
                        let col = column(
                            &meta,
                            "nodes",
                            &format!("{}:{k}:{}:{}", c.name, n.type_name(), n.body),
                        );
                        let want = theta[f * nn + col];
                        assert_eq!(
                            x.as_f64().unwrap().to_bits(),
                            want.to_bits(),
                            "{case} {} frame {f} wrap {k}",
                            c.name
                        );
                        thetas += 1;
                    }
                }
            }
            first += count;
        }
        let per_frame: usize = td.cables.iter().map(|c| c.nodes.len()).sum();
        assert_eq!(thetas, frames * per_frame, "{case}");
        // the tight and slack sides differ somewhere: the comparison is not of a constant
        let distinct = (0..frames)
            .map(|f| (tension[f * ns] - tension[f * ns + 1]).abs())
            .fold(0.0, f64::max);
        assert!(
            distinct > 1.0,
            "{case}: the sides' tensions part ({distinct} N)"
        );
        println!(
            "{case}: {frames} frames, {tensions} tensions equal to tendon.npz's as float32 and \
             {thetas} wrap angles bit for bit; the sides part by up to {distinct:.3} N"
        );
    }
}

fn int_of(j: &Json) -> usize {
    match j {
        Json::Int(n) => usize::try_from(*n).unwrap(),
        other => panic!("{other:?}"),
    }
}

/// A 0-d `<U` npy holding `text` (as NumPy writes a trajectory's meta).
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

/// The run's members written into `dst` as a run's folder, its
/// trajectory's meta passed through `forge` and its scene through `scene`.
fn forged_run(
    run: &Packed,
    dst: &Path,
    forge: &dyn Fn(&mut Json),
    scene: &dyn Fn(String) -> String,
) {
    std::fs::create_dir_all(dst).unwrap();
    for (m, b) in &run.members {
        match m.as_str() {
            "trajectory.npz" => {
                let src = dst.join("original.npz.part");
                std::fs::write(&src, b).unwrap();
                let mut z = zip::ZipArchive::new(std::fs::File::open(&src).unwrap()).unwrap();
                let mut out =
                    zip::ZipWriter::new(std::fs::File::create(dst.join("trajectory.npz")).unwrap());
                for i in 0..z.len() {
                    let f = z.by_index(i).unwrap();
                    if f.name().unwrap() == "meta.npy" {
                        drop(f);
                        let mut meta = npz_meta(&src);
                        forge(&mut meta);
                        out.start_file("meta.npy", zip::write::SimpleFileOptions::default())
                            .unwrap();
                        out.write_all(&unicode_npy(&dumps(&meta, &DumpOptions::compact())))
                            .unwrap();
                    } else {
                        out.raw_copy_file(f).unwrap();
                    }
                }
                out.finish().unwrap();
                std::fs::remove_file(&src).unwrap();
            }
            "scene.json" => {
                std::fs::write(dst.join(m), scene(String::from_utf8(b.clone()).unwrap())).unwrap();
            }
            _ if !m.contains('/') => std::fs::write(dst.join(m), b).unwrap(),
            _ => {}
        }
    }
}

/// `meta.cables[k]`'s `closed` set to `v`, or taken off for `None`.
fn set_closed(meta: &mut Json, k: usize, v: Option<Json>) {
    let Json::Object(top) = meta else { panic!() };
    let Some((_, Json::Array(cs))) = top.iter_mut().find(|(n, _)| n == "cables") else {
        panic!("cables")
    };
    let Json::Object(c) = &mut cs[k] else {
        panic!()
    };
    c.retain(|(n, _)| n != "closed");
    if let Some(v) = v {
        c.push(("closed".into(), v));
    }
}

/// A forged run: what it is, its meta's forgery, its scene's, and the words
/// its refusal must hold.
type Forgery<'a> = (
    &'a str,
    &'a dyn Fn(&mut Json),
    &'a dyn Fn(String) -> String,
    &'a str,
);

/// A trajectory's `closed` that the reader cannot take is refused by name,
/// never drawn: a value that is not a bool (`1`, `"yes"`), the key taken off
/// a closed cord, and a scene beside the run whose cord of that name is
/// none (renamed); each 422 naming the file and the cable, on `/api/run`.
/// The honest folder answers as its container does.
#[test]
fn a_forged_closed_is_refused_by_name() {
    let run = packed("belt_slip", "belts-forged");
    let root = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "belts-forged-root");
    let same = |s: String| s;
    forged_run(&run, &root.join("honest"), &|_| {}, &same);
    let cases: [Forgery; 4] = [
        (
            "closed 1",
            &|m| set_closed(m, 1, Some(Json::Int(1))),
            &same,
            "cable 1's closed in the meta is an integer",
        ),
        (
            "closed \"yes\"",
            &|m| set_closed(m, 0, Some(Json::Str("yes".into()))),
            &same,
            "cable 0's closed in the meta is a string",
        ),
        (
            "closed taken off",
            &|m| set_closed(m, 1, None),
            &same,
            "cable \"slip\"'s closed in the meta is false, but the scene's cord of that name is closed",
        ),
        (
            "the scene's cord renamed",
            &|_| {},
            &|s: String| s.replace("\"name\": \"slip\"", "\"name\": \"slipped\""),
            "cable \"slip\"'s closed in the meta is true, but the scene's cord of that name is not closed",
        ),
    ];
    for (k, (_, forge, scene, _)) in cases.iter().enumerate() {
        forged_run(&run, &root.join(format!("case{k}")), forge, scene);
    }
    let app = App::new(std::slice::from_ref(&root), None);
    let honest = ok(&app, "/api/run", "run=0%2Fhonest%2Ftrajectory.npz");
    assert!(honest.contains("\"closed\":true"));
    for (k, (what, _, _, words)) in cases.iter().enumerate() {
        let (status, body) = answer(
            &app,
            "/api/run",
            &format!("run=0%2Fcase{k}%2Ftrajectory.npz"),
        );
        let body = String::from_utf8_lossy(&body);
        assert_eq!(status, 422, "{what}: {body}");
        assert!(
            body.contains("trajectory.npz"),
            "{what}: the file named: {body}"
        );
        let detail = loads(&body).unwrap();
        let detail = detail.get("detail").and_then(Json::as_str).unwrap();
        assert!(detail.contains(words), "{what}: {detail}");
        println!("{what}: {status} {body}");
    }
}

/// The lay's sketch (the model refuses the scene: here a pulley with no
/// mass) closes a belt as its exact lay does: `exact` false, the route's
/// last point its first's place, and the cord still `closed: true`.
#[test]
fn a_refused_belts_sketch_closes() {
    let text = std::fs::read_to_string(repo().join("tests/cases/belt_slip/scene.json")).unwrap();
    let mut doc = loads(&text).unwrap();
    // every body's mass taken off: a moving body with no mass, which the model refuses
    let Json::Object(top) = &mut doc else {
        panic!()
    };
    let Some((_, Json::Array(bodies))) = top.iter_mut().find(|(k, _)| k == "bodies") else {
        panic!("bodies")
    };
    for b in bodies.iter_mut() {
        if let Json::Object(o) = b {
            o.retain(|(k, _)| k != "mass" && k != "inertia" && k != "density");
        }
    }
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "belts-sketch-src");
    let path = dir.join("scene.json");
    std::fs::write(&path, dumps(&doc, &DumpOptions::compact())).unwrap();
    let sc = Scene::load(&path).unwrap();
    assert!(
        involve_tendon::Model::new(&sc, None).is_err(),
        "the model refuses a moving pulley with no mass"
    );
    let (app, id) = alone(&path, "belts-sketch");
    let nodes = loads(&ok(&app, "/api/nodes", &format!("run={id}"))).unwrap();
    assert_eq!(nodes.get("exact"), Some(&Json::Bool(false)));
    let run = loads(&ok(&app, "/api/run", &format!("run={id}"))).unwrap();
    for c in arr(run.get("cables")) {
        assert_eq!(c.get("closed"), Some(&Json::Bool(true)));
        let route = arr(c.get("route"));
        // the two pulleys' centres, and the first again
        assert_eq!(route.len(), 3, "{route:?}");
        assert_eq!(route.first(), route.last());
    }
    println!("a refused belt's sketch: exact false, each route of 3 points, closed");
}

/// The protocol's words are the server's (ground rule 4: the fields are
/// written into `ui/PROTOCOL.md`): the summary's and the nodes' shapes name
/// `closed?` and `teeth?`, and the page's paragraph names the refusals.
#[test]
fn the_protocol_names_the_fields() {
    let page = std::fs::read_to_string(repo().join("ui/PROTOCOL.md")).unwrap();
    for word in [
        "closed?,                           # true on a closed cord (a belt) only (rung AB.6)",
        "teeth?,                    # wrap: true on a toothed wrap only (rung AB.6)",
        "closed?}],                          # true on a closed cord (a belt) only (rung AB.6)",
        "**A belt** (rung AB.6, 1.18.0;",
        "`meta.cables[].closed`",
        "cable's `closed` that is not `true` or `false` is refused",
        "`/api/run` refuses a run\nwhose meta and scene disagree on a cable",
    ] {
        assert!(page.contains(word), "{word}");
    }
}
