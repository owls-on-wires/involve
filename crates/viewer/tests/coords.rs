//! The coordinates of a body of more than one in the viewer (rung AC.8,
//! 1.19.0's item 5, its server half): `/api/run`'s `joint` on such a body,
//! `/api/turns?coords=1`, and `joints=1` (with `rates=1` and `laws=1`)
//! reading a `meta.dofs` that repeats a body's name once a coordinate.
//!
//! The runs are the ladder's packed ones (`<case>.isim`, run from the case
//! into a temp folder since rung AN.2, `common::case_isim`; AC.7's
//! files), served from their containers: `gimbal` (a universal on the
//! world, both its angles driven by tables), `conical_pendulum` (a ball on
//! a driven spindle: a body of one coordinate before one of three) and
//! `dropped_part` (a free part on a cord, six coordinates); a run whose
//! bodies have one coordinate each is the ladder's `pin_friction` and the
//! smoke subset's spring run.
//!
//! - `/api/turns?coords=1` adds a last field `coords` (after `reactions`
//!   and every field asked): each body of more than one coordinate's `q`
//!   and `v`, an n-vector a frame, `tendon.npz`'s `q` and `v` number for
//!   number (bit for bit), named by `meta.coords`;
//! - without it, or with `=0`, each answer is what it was, byte for byte;
//!   a run with no such body answers `coords: []`;
//! - it is read as `springs` is: `-1`, `x`, empty or a fraction is 422
//!   naming it;
//! - it is bounded: 2 n values a body a frame count toward the turns' cap
//!   (`TURNS_VALUES_MAX`), `q` and `v` within `VIEW_FIELDS_MAX` bytes (at
//!   its edge);
//! - `joints=1` accepts a body repeated n times exactly when `meta.coords`
//!   is present: the same file with its `meta.coords` taken off is refused
//!   naming it, as is one whose `meta.coords` is not the scene's.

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
use involve_scene::json::{DumpOptions, Json, dumps, loads};
use involve_viewer::app::{App, KIND_COLOURS, TURNS_VALUES_MAX};
use involve_viewer::config::QUERY_PARAMS_MAX;
use involve_viewer::turns::{Coords, Src};

/// The ladder's packed runs with a body of more than one coordinate, and
/// that body's kind.
const CASES: [(&str, &str); 3] = [
    ("gimbal", "universal"),
    ("conical_pendulum", "ball"),
    ("dropped_part", "free"),
];

/// A root of its own holding a packed ladder run, with its members
/// tendon.npz and trajectory.npz and its scene written beside it for the
/// test's own reading (not under a name the listing serves).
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

/// An edit of a tendon.npz's meta (its object's entries).
type MetaEdit = dyn Fn(&mut Vec<(String, Json)>);

/// A member of a tendon.npz held to be written again: float64 or int64,
/// with its shape.
enum Held {
    F(Vec<usize>, Vec<f64>),
    I(Vec<usize>, Vec<i64>),
}

/// A packed run unpacked into a folder of its own (its scene, trajectory
/// and events as the container holds them), its `tendon.npz` rewritten
/// with its meta edited by `edit`, served as a folder run.
/// The folder is a temp one (rung AN.2), removed when the returned `Temp`
/// drops, and the packed run is made beside it from the case.
fn unpacked_with_meta(case: &str, name: &str, edit: &MetaEdit) -> common::Temp {
    let packed = common::Temp::new(&format!("{name}-packed"));
    let c = involve_container::Container::open(common::case_isim(case, packed.path())).unwrap();
    let tmp = common::Temp::new(name);
    let run = tmp.path().join("run");
    std::fs::create_dir_all(&run).unwrap();
    for m in ["scene.json", "trajectory.npz", "events.csv", "summary.md"] {
        if let Ok(b) = c.read(m) {
            std::fs::write(run.join(m), b).unwrap();
        }
    }
    let tendon = run.join("tendon.npz");
    std::fs::write(&tendon, c.read("tendon.npz").unwrap()).unwrap();
    rewrite_meta(&tendon, edit);
    tmp
}

/// Rewrites the npz at `p` with its meta edited by `edit`, every other
/// member as it was (float64 and int64 arrays; a tendon.npz holds no
/// other).
fn rewrite_meta(path: &Path, edit: &MetaEdit) {
    let mut z = involve_viewer::npz::Npz::open(path).unwrap();
    let mut meta = loads(&z.array("meta").unwrap().to_str().unwrap()).unwrap();
    let Json::Object(o) = &mut meta else { panic!() };
    edit(o);
    let text = dumps(&meta, &DumpOptions::compact());
    let mut held = Vec::new();
    for f in z.files() {
        if f == "meta" {
            continue;
        }
        let a = z.array(&f).unwrap();
        let h = if let Some(v) = a.to_f64() {
            Held::F(a.shape.clone(), v)
        } else {
            Held::I(a.shape.clone(), a.to_i64().unwrap())
        };
        held.push((f, h));
    }
    let mut arrays = vec![("meta", involve_output::npy::Array::Str(&text))];
    for (f, h) in &held {
        arrays.push((
            f.as_str(),
            match h {
                Held::F(shape, data) => involve_output::npy::Array::F64 {
                    shape: shape.clone(),
                    data,
                },
                Held::I(shape, data) => involve_output::npy::Array::I64 {
                    shape: shape.clone(),
                    data,
                },
            },
        ));
    }
    involve_output::npz::write(path, &arrays).unwrap();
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

fn keys(j: &Json) -> Vec<String> {
    let Json::Object(o) = j else { panic!("{j:?}") };
    o.iter().map(|(k, _)| k.clone()).collect()
}

fn int(j: &Json, k: &str) -> usize {
    match j.get(k) {
        Some(Json::Int(n)) => usize::try_from(*n).unwrap(),
        other => panic!("{k}: {other:?}"),
    }
}

fn strings(j: Option<&Json>) -> Vec<String> {
    let Some(Json::Array(a)) = j else {
        panic!("{j:?}")
    };
    a.iter().map(|s| s.as_str().unwrap().to_string()).collect()
}

/// An array of a `.npz` as float64 values in C order, and its shape.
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

/// The answer's `coords` list.
fn coords(body: &str) -> Vec<Json> {
    match loads(body).unwrap().get("coords") {
        Some(Json::Array(s)) => s.clone(),
        other => panic!("no coords list: {other:?}"),
    }
}

/// Every value of an answer's `coords` compared with the file's `q` and
/// `v` bit for bit, frames `first ..` of the file: each entry a body of
/// more than one coordinate in the scene's order, its `names` the
/// `meta.coords` entries of its columns (found by `meta.dofs` repeating its
/// name), each frame's vector its columns of `q` and `v`.  The count of
/// numbers compared.
fn compare(entries: &[Json], tendon: &Path, scene: &str, first: usize, label: &str) -> usize {
    let sc = Scene::parse(scene, None).unwrap();
    let meta = npz_meta(tendon);
    let dofs = strings(meta.get("dofs"));
    let names = strings(meta.get("coords"));
    assert_eq!(dofs.len(), names.len(), "{label}");
    let several: Vec<_> = sc
        .bodies
        .iter()
        .filter(|b| b.kind.coordinates().len() > 1)
        .collect();
    assert_eq!(entries.len(), several.len(), "{label}: a body of several");
    let (q, qs) = npz_f64(tendon, "q");
    let (v, vs) = npz_f64(tendon, "v");
    let nq = dofs.len();
    assert_eq!((qs[1], vs[1]), (nq, nq), "{label}");
    let mut compared = 0;
    for (e, b) in entries.iter().zip(several) {
        assert_eq!(keys(e), ["body", "kind", "names", "q", "v"], "{label}");
        assert_eq!(e.get("body").and_then(Json::as_str), Some(b.name.as_str()));
        assert_eq!(e.get("kind").and_then(Json::as_str), Some(b.kind.name()));
        let cols: Vec<usize> = (0..nq).filter(|&k| dofs[k] == b.name).collect();
        let n = b.kind.coordinates().len();
        assert_eq!(cols.len(), n, "{label}: {} columns", b.name);
        assert!(cols.windows(2).all(|w| w[1] == w[0] + 1), "adjacent");
        let want: Vec<String> = cols.iter().map(|&k| names[k].clone()).collect();
        assert_eq!(strings(e.get("names")), want, "{label}: meta.coords");
        for (field, a) in [("q", &q), ("v", &v)] {
            let Some(Json::Array(frames)) = e.get(field) else {
                panic!("{label}: {field}")
            };
            for (i, f) in frames.iter().enumerate() {
                let Json::Array(xs) = f else { panic!("{f:?}") };
                assert_eq!(xs.len(), n, "{label}");
                for (c, x) in xs.iter().enumerate() {
                    let w = a[(first + i) * nq + cols[c]];
                    assert_eq!(
                        x.as_f64().unwrap().to_bits(),
                        w.to_bits(),
                        "{label}: {} {field} frame {} column {}",
                        b.name,
                        first + i,
                        names[cols[c]]
                    );
                    compared += 1;
                }
            }
        }
    }
    compared
}

/// The series against the file, number for number: the whole run of each
/// case in one answer and a window of five frames from the middle; the
/// answer's numbers are the file's bit for bit, its names `meta.coords`',
/// and the cap counts 2 n values a body a frame.
#[test]
fn the_series_is_the_files_number_for_number() {
    for (case, kind) in CASES {
        let run = packed(case, &format!("coords-series-{case}"));
        let app = App::new(std::slice::from_ref(&run.dir), None);
        let (ts, _) = npz_f64(&run.tendon, "t");
        let frames = ts.len();
        let body = ok(&app, "/api/turns", &format!("run={}&coords=1", run.id));
        let all = loads(&body).unwrap();
        assert_eq!(int(&all, "count"), frames, "{case}: the whole run");
        let entries = coords(&body);
        assert_eq!(entries.len(), 1, "{case}");
        assert_eq!(entries[0].get("kind").and_then(Json::as_str), Some(kind));
        let n = compare(&entries, &run.tendon, &run.scene, 0, case);
        let sc = Scene::parse(&run.scene, None).unwrap();
        let c = Coords::read(Src::File(&run.tendon), &run.tendon, &sc, frames).unwrap();
        assert_eq!(n, frames * c.per_frame(), "{case}");
        println!(
            "{case}: {} ({kind}) {} coordinates x {frames} frames, {n} numbers of q and v equal \
             to tendon.npz's bit for bit",
            entries[0].get("body").and_then(Json::as_str).unwrap(),
            c.per_frame() / 2
        );
        // a window
        let first = frames / 2;
        let w = coords(&ok(
            &app,
            "/api/turns",
            &format!("run={}&start={first}&count=5&coords=1", run.id),
        ));
        assert_eq!(
            compare(&w, &run.tendon, &run.scene, first, case),
            5 * c.per_frame()
        );
        // the cap counts the values a frame
        let huge = loads(&ok(
            &app,
            "/api/turns",
            &format!("run={}&count=1000000000&coords=1", run.id),
        ))
        .unwrap();
        let plain = loads(&ok(
            &app,
            "/api/turns",
            &format!("run={}&count=1000000000", run.id),
        ))
        .unwrap();
        assert!(int(&huge, "count") <= int(&plain, "count"));
        assert!(int(&huge, "count") * c.per_frame() <= TURNS_VALUES_MAX);
    }
}

/// The field added at the end, and nothing else moved: for each base query,
/// `=0` and no parameter answer the same bytes, `=7` the same as `=1`, and
/// that answer is the plain one with its last field `coords` added; beside
/// `reactions`, `coords` is the key right after it.  A query of every
/// `/api/turns` parameter is within the request's bound on parameters
/// (`QUERY_PARAMS_MAX`) and answers.
#[test]
fn without_it_the_answer_is_what_it_was_and_with_it_the_field_is_added() {
    let run = packed("conical_pendulum", "coords-bytes");
    let app = App::new(std::slice::from_ref(&run.dir), None);
    let id = &run.id;
    let every = "&joints=1&rates=1&springs=1&twists=1&runners=1&couplings=1&pins=1&screws=1\
                 &joint_springs=1&contacts=1&laws=1&reactions=1";
    for base in [
        "",
        "&start=3&count=4",
        "&joints=1&rates=1",
        "&reactions=1",
        every,
    ] {
        let q = format!("run={id}{base}");
        let plain = ok(&app, "/api/turns", &q);
        assert_eq!(plain, ok(&app, "/api/turns", &format!("{q}&coords=0")));
        assert!(!plain.contains("\"coords\""), "{plain}");
        let with = ok(&app, "/api/turns", &format!("{q}&coords=1"));
        assert_eq!(with, ok(&app, "/api/turns", &format!("{q}&coords=7")));
        let open = plain.trim_end().strip_suffix('}').unwrap();
        assert!(with.starts_with(open), "{plain}\n{with}");
        let o = keys(&loads(&with).unwrap());
        assert_eq!(o.last().map(String::as_str), Some("coords"), "last");
        assert_eq!(o.len(), keys(&loads(&plain).unwrap()).len() + 1);
        if base == "&reactions=1" {
            let at = o.iter().position(|k| k == "reactions").unwrap();
            assert_eq!(o[at + 1], "coords", "{o:?}");
        }
    }
    let full = format!("run={id}&start=0&count=2{every}&coords=1");
    let pieces = full.split('&').count();
    assert!(pieces <= QUERY_PARAMS_MAX, "{pieces} > {QUERY_PARAMS_MAX}");
    ok(&app, "/api/turns", &full);
}

/// Read as `springs` is: a value that is not a whole number 0 or more is
/// 422 naming `coords`, in the same words as `springs`' refusal; a value
/// past i64 reads as 1.
#[test]
fn coords_is_refused_by_name_as_springs_is() {
    let run = packed("gimbal", "coords-refused");
    let app = App::new(std::slice::from_ref(&run.dir), None);
    let id = &run.id;
    for bad in ["-1", "x", "", "1.5"] {
        let (status, body) = answer(&app, "/api/turns", &format!("run={id}&coords={bad}"));
        assert_eq!(status, 422, "coords={bad}: {body}");
        assert!(body.contains("\"coords\""), "coords={bad}: {body}");
        let (s2, b2) = answer(&app, "/api/turns", &format!("run={id}&springs={bad}"));
        assert_eq!(s2, 422);
        assert_eq!(body, b2.replace("springs", "coords"), "{bad}");
    }
    let past = ok(
        &app,
        "/api/turns",
        &format!("run={id}&coords=99999999999999999999"),
    );
    assert_eq!(past, ok(&app, "/api/turns", &format!("run={id}&coords=1")));
}

/// A run whose bodies have one coordinate each (the smoke subset's spring
/// run, and the ladder's `pin_friction`, a hinge): no `meta.coords`, and
/// asked, it answers `coords: []` as the last field, its answer without it
/// with that field added.
#[test]
fn a_run_without_a_body_of_several_answers_an_empty_list() {
    let src = involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1/spring");
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "coords-none");
    for e in std::fs::read_dir(&src).unwrap().flatten() {
        std::fs::copy(e.path(), dir.join(e.file_name())).unwrap();
    }
    assert!(npz_meta(&dir.join("tendon.npz")).get("coords").is_none());
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "trajectory");
    let plain = ok(&app, "/api/turns", &format!("run={id}&springs=1"));
    let with = ok(&app, "/api/turns", &format!("run={id}&springs=1&coords=1"));
    let open = plain.trim_end().strip_suffix('}').unwrap();
    assert_eq!(with, format!("{open},\"coords\":[]}}"));
    let run = packed("pin_friction", "coords-none-hinge");
    assert!(npz_meta(&run.tendon).get("coords").is_none());
    let app = App::new(std::slice::from_ref(&run.dir), None);
    let plain = ok(&app, "/api/turns", &format!("run={}&joints=1", run.id));
    let with = ok(
        &app,
        "/api/turns",
        &format!("run={}&joints=1&coords=1", run.id),
    );
    let open = plain.trim_end().strip_suffix('}').unwrap();
    assert_eq!(with, format!("{open},\"coords\":[]}}"));
    // a one-coordinate run's joints carry no `coord`: N.6's answer
    assert!(!plain.contains("\"coord\""), "{plain}");
}

/// `joints=1` (and `rates=1`) on a run whose `meta.dofs` repeats a body
/// once a coordinate: answered, a `joints.dofs` entry a column, each its
/// body as `meta.dofs` names it, its `coord` the column's coordinate (its
/// `meta.coords` entry after the body), `driven` by the drive that names
/// it (`on`), `drive` and `rate` the file's columns bit for bit.  The same
/// file with its `meta.coords` taken off is refused naming it (a body
/// repeated without `meta.coords`), as is one whose `meta.coords` is not
/// the scene's; `coords=1` refuses both too, and the turns alone answer.
#[test]
fn joints_accepts_a_body_repeated_exactly_when_meta_coords_is_present() {
    // case, the driven flag of each column
    for (case, driven) in [
        ("gimbal", &[true, true][..]),
        ("conical_pendulum", &[true, false, false, false][..]),
        ("dropped_part", &[false; 6][..]),
    ] {
        let run = packed(case, &format!("coords-joints-{case}"));
        let app = App::new(std::slice::from_ref(&run.dir), None);
        let meta = npz_meta(&run.tendon);
        let dofs = strings(meta.get("dofs"));
        let names = strings(meta.get("coords"));
        let nq = dofs.len();
        assert_eq!(driven.len(), nq, "{case}");
        assert!(
            (1..nq).any(|k| dofs[k] == dofs[k - 1]),
            "{case}: a body repeated"
        );
        let body = loads(&ok(
            &app,
            "/api/turns",
            &format!("run={}&joints=1&rates=1", run.id),
        ))
        .unwrap();
        let Some(Json::Array(entries)) = body.get("joints").and_then(|j| j.get("dofs")) else {
            panic!("{case}: joints.dofs")
        };
        assert_eq!(entries.len(), nq, "{case}: an entry a column");
        let (drive, _) = npz_f64(&run.tendon, "drive");
        let (v, _) = npz_f64(&run.tendon, "v");
        for (k, e) in entries.iter().enumerate() {
            assert_eq!(keys(e), ["body", "coord", "driven", "drive", "rate"]);
            assert_eq!(e.get("body").and_then(Json::as_str), Some(dofs[k].as_str()));
            let coord = e.get("coord").and_then(Json::as_str).unwrap();
            assert_eq!(names[k], format!("{}:{coord}", dofs[k]), "{case}");
            assert_eq!(e.get("driven"), Some(&Json::Bool(driven[k])), "{case} {k}");
            for (field, a) in [("drive", &drive), ("rate", &v)] {
                let Some(Json::Array(xs)) = e.get(field) else {
                    panic!()
                };
                for (f, x) in xs.iter().enumerate() {
                    assert_eq!(
                        x.as_f64().unwrap().to_bits(),
                        a[f * nq + k].to_bits(),
                        "{case}: {} {field} frame {f}",
                        names[k]
                    );
                }
            }
        }
        println!(
            "{case}: joints=1 answers {nq} columns, {}",
            names.join(", ")
        );
        // the laws' series reads the same check (a run with none answers [])
        let laws = loads(&ok(&app, "/api/turns", &format!("run={}&laws=1", run.id))).unwrap();
        assert_eq!(laws.get("laws"), Some(&Json::Array(Vec::new())));
    }
    // the same file without `meta.coords`, and with it not the scene's
    let edits: [(&str, &MetaEdit, &str); 2] = [
        (
            "off",
            &|o: &mut Vec<(String, Json)>| o.retain(|(k, _)| k != "coords"),
            "meta.dofs and meta.stops are not the scene's joints",
        ),
        (
            "swapped",
            &|o: &mut Vec<(String, Json)>| {
                if let Some((_, Json::Array(a))) = o.iter_mut().find(|(k, _)| k == "coords") {
                    a.swap(1, 2);
                }
            },
            "meta.coords is not the scene's coordinates (4 columns against the scene's 4)",
        ),
    ];
    for (label, edit, words) in edits {
        let tmp = unpacked_with_meta("conical_pendulum", &format!("coords-meta-{label}"), edit);
        let dir = tmp.path().to_path_buf();
        let app = App::new(std::slice::from_ref(&dir), None);
        let id = id_of(&app, "trajectory");
        let turns = ok(&app, "/api/turns", &format!("run={id}"));
        assert!(turns.contains("\"cables\""));
        for q in ["joints=1", "joints=1&rates=1", "coords=1"] {
            let (status, body) = answer(&app, "/api/turns", &format!("run={id}&{q}"));
            assert_eq!(status, 422, "{label} {q}: {body}");
            assert!(body.contains("tendon.npz"), "{label} {q}: {body}");
            let want = if q == "coords=1" && label == "off" {
                "the file has no meta.coords, and the scene's body \"Bob\" has 3 coordinates"
            } else {
                words
            };
            let detail = loads(&body).unwrap();
            let detail = detail.get("detail").and_then(Json::as_str).unwrap();
            assert!(detail.contains(want), "{label} {q}: {detail}");
            println!("{label} {q}: {body}");
        }
    }
}

/// The series' bound at its edge: `conical_pendulum`'s run reads within the
/// bytes `q` and `v` take and is refused one byte under them, naming the
/// file, the frames, the columns and the bytes; a frame count not the
/// file's is refused by its header.
#[test]
fn the_series_holds_to_its_bound_at_its_edge() {
    let run = packed("conical_pendulum", "coords-bound");
    let sc = Scene::parse(&run.scene, None).unwrap();
    let path = &run.tendon;
    let (ts, _) = npz_f64(path, "t");
    let frames = ts.len();
    let nq = strings(npz_meta(path).get("dofs")).len();
    let bytes = (frames * 2 * nq * 8) as u64;
    let c = Coords::read_within(Src::File(path), path, &sc, frames, bytes).unwrap();
    assert_eq!(c.bodies.len(), 1);
    assert_eq!((c.q.len(), c.v.len()), (frames * nq, frames * nq));
    let e = Coords::read_within(Src::File(path), path, &sc, frames, bytes - 1).unwrap_err();
    for word in [
        path.display().to_string(),
        format!("{frames} frames of {nq} coordinates' q and v"),
        format!("{bytes} bytes"),
        format!("viewer's {}", bytes - 1),
    ] {
        assert!(e.0.contains(&word), "{word} in {}", e.0);
    }
    println!("coords: refused at {}: {}", bytes - 1, e.0);
    assert_eq!(Coords::read(Src::File(path), path, &sc, frames).unwrap(), c);
    let e = Coords::read(Src::File(path), path, &sc, frames + 1).unwrap_err();
    assert!(e.0.contains("float64"), "{}", e.0);
}

/// `/api/run`: a body of more than one coordinate carries a last field
/// `joint`, its kind, its coordinates' names (the run's `meta.coords` after
/// the body's name) and the scene's point and axes (null where the kind has
/// none); every other body has none; `kind_colours` lists a ball's, a
/// cylindrical's and a universal's colour only in a scene with one, and
/// each body's `colour` is its kind's.  With `chain=1` and `looks=1`,
/// `joint` stays the last field.
#[test]
fn a_body_of_several_carries_its_joint_in_the_summary() {
    for (case, kind) in CASES {
        let run = packed(case, &format!("coords-run-{case}"));
        let app = App::new(std::slice::from_ref(&run.dir), None);
        let meta = npz_meta(&run.tendon);
        let names = strings(meta.get("coords"));
        let doc = loads(&run.scene).unwrap();
        let Some(Json::Array(doc_bodies)) = doc.get("bodies") else {
            panic!()
        };
        for query in ["", "&chain=1&looks=1"] {
            let s = loads(&ok(&app, "/api/run", &format!("run={}{query}", run.id))).unwrap();
            let Some(Json::Array(bodies)) = s.get("bodies") else {
                panic!()
            };
            let kc = s.get("kind_colours").unwrap();
            let listed = keys(kc);
            for (b, d) in bodies.iter().zip(doc_bodies) {
                let k = b.get("kind").and_then(Json::as_str).unwrap();
                assert_eq!(
                    b.get("colour").and_then(Json::as_str),
                    kc.get(k).and_then(Json::as_str),
                    "{case}: {k}'s colour"
                );
                let name = b.get("name").and_then(Json::as_str).unwrap();
                let Some(j) = b.get("joint") else {
                    assert_ne!(k, kind, "{case}: {name} has its joint");
                    continue;
                };
                assert_eq!(k, kind, "{case}");
                assert_eq!(keys(b).last().map(String::as_str), Some("joint"));
                assert_eq!(
                    keys(j),
                    ["kind", "coords", "point", "axis", "axis_a", "axis_b"]
                );
                assert_eq!(j.get("kind").and_then(Json::as_str), Some(kind));
                let cs: Vec<String> = strings(j.get("coords"))
                    .iter()
                    .map(|c| format!("{name}:{c}"))
                    .collect();
                let mine: Vec<String> = names
                    .iter()
                    .filter(|n| n.starts_with(&format!("{name}:")))
                    .cloned()
                    .collect();
                assert_eq!(cs, mine, "{case}: meta.coords");
                for f in ["point", "axis", "axis_a", "axis_b"] {
                    assert_eq!(
                        j.get(f),
                        Some(d.get(f).unwrap_or(&Json::Null)),
                        "{case} {f}"
                    );
                }
                println!(
                    "{case}: {name}'s joint {}",
                    dumps(j, &DumpOptions::compact())
                );
            }
            for (i, (k, c)) in KIND_COLOURS.iter().enumerate() {
                let present = bodies
                    .iter()
                    .any(|b| b.get("kind").and_then(Json::as_str) == Some(k));
                assert_eq!(
                    listed.contains(&(*k).to_string()),
                    i < 5 || present,
                    "{case}: {k}"
                );
                if listed.contains(&(*k).to_string()) {
                    assert_eq!(kc.get(k).and_then(Json::as_str), Some(*c));
                }
            }
        }
    }
}

/// The protocol's words are the reader's (ground rule 4: the parameter is
/// written into `ui/PROTOCOL.md` in the same commit): the page names the
/// parameter on the turns endpoint's line, its section, the arrays and
/// meta it reads, its empty answer, `joints`' `coord` and the summary's
/// `joint`.
#[test]
fn the_protocol_names_the_parameter() {
    let page =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../ui/PROTOCOL.md"))
            .unwrap();
    for word in [
        // the header goes on past it since rung AD.6 (`[&forces=1]`)
        "[&reactions=1][&coords=1]",
        "### The coordinates (`/api/turns?coords=1`, rung AC.8)",
        "`meta.coords`",
        "`coords: []`",
        "joints: { dofs: [{body, coord?, driven, drive, rate?}...], stops: [...] }",
        // the body's list goes on past it since rung AH.8 (`shape?}],`, display=1's)
        "joint?,",
        "joint: {kind,",
        "axis_a, axis_b}",
    ] {
        assert!(page.contains(word), "{word}");
    }
}
