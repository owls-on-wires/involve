//! The joints' reactions in the viewer (rung AA.6, 1.17.0, goal-v1.17.0's
//! item 6, its server half): `/api/turns?reactions=1`, as `contacts.rs`
//! and `laws.rs` hold their series (the reactions are world vectors a
//! frame, as a contact's friction and point are).
//!
//! The runs are the ladder's packed ones (`<case>.isim`, run from the case
//! into a temp folder since rung AN.2, `common::case_isim`; AA.3's
//! and AA.4's files), served from their containers: `chain_reactions` (a
//! two-link chain, Link2 on Link1, held by cords) and `pin_friction` (a
//! world hinge with a pin and friction); a run with neither a chain nor a
//! pin is the smoke subset's spring run.
//!
//! - `/api/turns?reactions=1` adds a last field `reactions` (after
//!   `runners` and every field asked): each body's `force` and `moment`, an
//!   `[x, y, z]` a frame, `tendon.npz`'s `reaction_force` and
//!   `reaction_moment` number for number (bit for bit), named by
//!   `meta.reactions`;
//! - without it, or with `=0`, each answer is what it was, byte for byte,
//!   and the answer with it is that answer with the field added; a run that
//!   wrote no reactions answers `reactions: []`;
//! - it is read as `springs` is: `-1`, `x`, empty or a fraction is 422
//!   naming it;
//! - it is bounded: six values a body a frame count toward the turns' cap
//!   (`TURNS_VALUES_MAX`), the two arrays within `VIEW_FIELDS_MAX` bytes (at
//!   its edge); a scene whose bodies are not the file's `meta.reactions`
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

use involve_scene::Scene;
use involve_scene::json::{DumpOptions, Json, dumps, loads};
use involve_viewer::app::{App, TURNS_VALUES_MAX};
use involve_viewer::config::QUERY_PARAMS_MAX;
use involve_viewer::turns::{Reactions, Src};

/// A root of its own holding a packed ladder run, with its members
/// tendon.npz and trajectory.npz and its scene written beside it for the
/// test's own reading (not under a name the listing serves).
struct Packed {
    /// The run's folder and the members' beside it, removed when this drops.
    _temps: [common::Temp; 2],
    dir: PathBuf,
    id: String,
    tendon: PathBuf,
    trajectory: PathBuf,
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
    let trajectory = side.join("trajectory.npz");
    std::fs::write(&trajectory, c.read("trajectory.npz").unwrap()).unwrap();
    let scene = String::from_utf8(c.read("scene.json").unwrap()).unwrap();
    Packed {
        _temps: [tmp, side_tmp],
        dir,
        id: format!("0%2F{file}"),
        tendon,
        trajectory,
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

/// The answer's `reactions` list.
fn reactions(body: &str) -> Vec<Json> {
    match loads(body).unwrap().get("reactions") {
        Some(Json::Array(s)) => s.clone(),
        other => panic!("no reactions list: {other:?}"),
    }
}

/// Every value of an answer's `reactions` compared with the file's
/// `reaction_force` and `reaction_moment` bit for bit, frames `first ..`
/// of the file, each entry named as `meta.reactions` names its row and
/// that list the scene's bodies in order.  The count of numbers compared.
fn compare(entries: &[Json], tendon: &Path, scene: &str, first: usize, label: &str) -> usize {
    let sc = Scene::parse(scene, None).unwrap();
    let meta = npz_meta(tendon);
    let Some(Json::Array(names)) = meta.get("reactions") else {
        panic!("{label}: meta.reactions")
    };
    let bodies: Vec<Json> = sc
        .bodies
        .iter()
        .map(|b| Json::Str(b.name.clone()))
        .collect();
    assert_eq!(
        names, &bodies,
        "{label}: meta.reactions is the scene's bodies"
    );
    assert_eq!(entries.len(), names.len(), "{label}");
    let mut compared = 0;
    for (field, array) in [("force", "reaction_force"), ("moment", "reaction_moment")] {
        let (v, shape) = npz_f64(tendon, array);
        assert_eq!(shape[1..], [names.len(), 3], "{label}: {array}");
        for (k, (e, name)) in entries.iter().zip(names).enumerate() {
            assert_eq!(keys(e), ["name", "force", "moment"], "{label}");
            assert_eq!(e.get("name"), Some(name), "{label}: meta.reactions' name");
            let Some(Json::Array(frames)) = e.get(field) else {
                panic!("{label}: {field}")
            };
            for (i, f) in frames.iter().enumerate() {
                let Json::Array(xyz) = f else { panic!("{f:?}") };
                assert_eq!(xyz.len(), 3, "{label}");
                for (c, x) in xyz.iter().enumerate() {
                    let want = v[((first + i) * names.len() + k) * 3 + c];
                    assert_eq!(
                        x.as_f64().unwrap().to_bits(),
                        want.to_bits(),
                        "{label}: {name:?} {field} frame {} component {c}",
                        first + i
                    );
                    compared += 1;
                }
            }
        }
    }
    compared
}

/// The series against the file, number for number: the whole run of
/// `chain_reactions` (Frame, Link1 and Link2, the chain) and of
/// `pin_friction` (a world hinge with a pin) in one answer, and a window of
/// five frames from the middle; the answer's numbers are the file's bit for
/// bit, its bodies `meta.reactions`' (the scene's), and the cap counts six
/// values a body a frame.  A scene alone (no run) is 404, as every series.
#[test]
fn the_series_is_the_files_number_for_number() {
    for case in ["chain_reactions", "pin_friction"] {
        let run = packed(case, &format!("reactions-series-{case}"));
        let app = App::new(std::slice::from_ref(&run.dir), None);
        let (_, ts) = npz_f64(&run.tendon, "t");
        let frames = ts[0];
        let body = ok(&app, "/api/turns", &format!("run={}&reactions=1", run.id));
        let all = loads(&body).unwrap();
        assert_eq!(int(&all, "count"), frames, "{case}: the whole run");
        let entries = reactions(&body);
        let n = compare(&entries, &run.tendon, &run.scene, 0, case);
        assert_eq!(n, frames * entries.len() * 6, "{case}");
        println!(
            "{case}: {} bodies x {frames} frames, {n} numbers equal to tendon.npz's bit for bit",
            entries.len()
        );
        // a window
        let first = frames / 2;
        let w = reactions(&ok(
            &app,
            "/api/turns",
            &format!("run={}&start={first}&count=5&reactions=1", run.id),
        ));
        assert_eq!(
            compare(&w, &run.tendon, &run.scene, first, case),
            5 * 6 * w.len()
        );
        // the cap counts the values a frame
        let sc = Scene::parse(&run.scene, None).unwrap();
        let r = Reactions::read(Src::File(&run.tendon), &run.tendon, &sc, frames).unwrap();
        assert_eq!(r.per_frame(), 6 * sc.bodies.len());
        let huge = loads(&ok(
            &app,
            "/api/turns",
            &format!("run={}&count=1000000000&reactions=1", run.id),
        ))
        .unwrap();
        let plain = loads(&ok(
            &app,
            "/api/turns",
            &format!("run={}&count=1000000000", run.id),
        ))
        .unwrap();
        assert!(int(&huge, "count") <= int(&plain, "count"));
        assert!(int(&huge, "count") * r.per_frame() <= TURNS_VALUES_MAX);
    }
    // the chain's reaction is not trivial: Link2's at frame 0 holds its
    // weight at least (m g, the scene's mass and the run's gravity, 9.81)
    let run = packed("chain_reactions", "reactions-weight");
    let (f, _) = npz_f64(&run.tendon, "reaction_force");
    let sc = Scene::parse(&run.scene, None).unwrap();
    let link2 = sc.bodies.iter().position(|b| b.name == "Link2").unwrap();
    let r = &f[link2 * 3..link2 * 3 + 3];
    assert!(r.iter().map(|x| x * x).sum::<f64>() > 0.0, "{r:?}");
}

/// The field added at the end, and nothing else moved: for each base query,
/// `=0` and no parameter answer the same bytes, `=7` the same as `=1`, and
/// that answer is the plain one with its last field `reactions` added; with
/// `runners=1` alone beside it, `reactions` is the key right after
/// `runners`.  A query of every `/api/turns` parameter is within the
/// request's bound on parameters (`QUERY_PARAMS_MAX`) and answers.
#[test]
fn without_it_the_answer_is_what_it_was_and_with_it_the_field_is_added() {
    let run = packed("chain_reactions", "reactions-bytes");
    let app = App::new(std::slice::from_ref(&run.dir), None);
    let id = &run.id;
    let every = "&joints=1&rates=1&springs=1&twists=1&runners=1&couplings=1&pins=1&screws=1\
                 &joint_springs=1&contacts=1&laws=1";
    for base in [
        "",
        "&start=3&count=4",
        "&joints=1&rates=1",
        "&runners=1",
        every,
    ] {
        let q = format!("run={id}{base}");
        let plain = ok(&app, "/api/turns", &q);
        assert_eq!(plain, ok(&app, "/api/turns", &format!("{q}&reactions=0")));
        assert!(!plain.contains("\"reactions\""), "{plain}");
        let with = ok(&app, "/api/turns", &format!("{q}&reactions=1"));
        assert_eq!(with, ok(&app, "/api/turns", &format!("{q}&reactions=7")));
        let open = plain.trim_end().strip_suffix('}').unwrap();
        assert!(with.starts_with(open), "{plain}\n{with}");
        let o = keys(&loads(&with).unwrap());
        assert_eq!(o.last().map(String::as_str), Some("reactions"), "last");
        assert_eq!(o.len(), keys(&loads(&plain).unwrap()).len() + 1);
        if base == "&runners=1" {
            let at = o.iter().position(|k| k == "runners").unwrap();
            assert_eq!(o[at + 1], "reactions", "{o:?}");
        }
    }
    // every parameter at once: the run, the window and each flag
    let full = format!("run={id}&start=0&count=2{every}&reactions=1");
    let pieces = full.split('&').count();
    assert!(pieces <= QUERY_PARAMS_MAX, "{pieces} > {QUERY_PARAMS_MAX}");
    ok(&app, "/api/turns", &full);
}

/// Read as `springs` is: a value that is not a whole number 0 or more is
/// 422 naming `reactions`, in the same words as `springs`' refusal.
#[test]
fn reactions_is_refused_by_name_as_springs_is() {
    let run = packed("chain_reactions", "reactions-refused");
    let app = App::new(std::slice::from_ref(&run.dir), None);
    let id = &run.id;
    for bad in ["-1", "x", "", "1.5"] {
        let (status, body) = answer(&app, "/api/turns", &format!("run={id}&reactions={bad}"));
        assert_eq!(status, 422, "reactions={bad}: {body}");
        assert!(body.contains("\"reactions\""), "reactions={bad}: {body}");
        let (s2, b2) = answer(&app, "/api/turns", &format!("run={id}&springs={bad}"));
        assert_eq!(s2, 422);
        assert_eq!(body, b2.replace("springs", "reactions"), "{bad}");
    }
    // a value past i64 reads as 1, as every such flag
    let past = ok(
        &app,
        "/api/turns",
        &format!("run={id}&reactions=99999999999999999999"),
    );
    assert_eq!(
        past,
        ok(&app, "/api/turns", &format!("run={id}&reactions=1"))
    );
}

/// A run that wrote no reactions (the smoke subset's spring run: no chain,
/// no pin, so no `meta.reactions` under ruling 5 (a)): asked, it answers
/// `reactions: []` as the last field, its answer without it with that
/// field added; unasked, what it did.
#[test]
fn a_run_without_reactions_answers_an_empty_list() {
    let src = involve_testkit::smoke_tree(env!("CARGO_TARGET_TMPDIR")).join("T1/spring");
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "reactions-none");
    for e in std::fs::read_dir(&src).unwrap().flatten() {
        std::fs::copy(e.path(), dir.join(e.file_name())).unwrap();
    }
    assert!(npz_meta(&dir.join("tendon.npz")).get("reactions").is_none());
    let app = App::new(std::slice::from_ref(&dir), None);
    let id = id_of(&app, "trajectory");
    let plain = ok(&app, "/api/turns", &format!("run={id}&springs=1"));
    let with = ok(
        &app,
        "/api/turns",
        &format!("run={id}&springs=1&reactions=1"),
    );
    let open = plain.trim_end().strip_suffix('}').unwrap();
    assert_eq!(with, format!("{open},\"reactions\":[]}}"));
}

/// The series' bound at its edge: `chain_reactions`' run reads within the
/// bytes its two arrays take (six values a body a frame) and is refused
/// one byte under them, naming the file, the frames, the bodies and the
/// bytes; a frame count not the file's is refused by its header.
#[test]
fn the_series_holds_to_its_bound_at_its_edge() {
    let run = packed("chain_reactions", "reactions-bound");
    let sc = Scene::parse(&run.scene, None).unwrap();
    let path = &run.tendon;
    let (_, ts) = npz_f64(path, "t");
    let frames = ts[0];
    let nb = sc.bodies.len();
    let bytes = (frames * 6 * nb * 8) as u64;
    let r = Reactions::read_within(Src::File(path), path, &sc, frames, bytes).unwrap();
    assert_eq!(r.names, ["Frame", "Link1", "Link2"]);
    assert_eq!(
        (r.force.len(), r.moment.len()),
        (frames * nb * 3, frames * nb * 3)
    );
    let e = Reactions::read_within(Src::File(path), path, &sc, frames, bytes - 1).unwrap_err();
    for word in [
        path.display().to_string(),
        format!("{frames} frames of {nb} bodies' reaction force and moment"),
        format!("{bytes} bytes"),
        format!("viewer's {}", bytes - 1),
    ] {
        assert!(e.0.contains(&word), "{word} in {}", e.0);
    }
    println!("reactions: refused at {}: {}", bytes - 1, e.0);
    assert_eq!(
        Reactions::read(Src::File(path), path, &sc, frames).unwrap(),
        r
    );
    let e = Reactions::read(Src::File(path), path, &sc, frames + 1).unwrap_err();
    assert!(e.0.contains("float64"), "{}", e.0);
}

/// A scene whose bodies are not the file's `meta.reactions`, refused naming
/// the file and the list: a fixed body added to the scene beside the run,
/// and its fixed `Frame` moved after the links (the same names, another
/// order); the turns alone still answer.
#[test]
fn a_mismatch_with_the_file_is_refused_naming_it() {
    let base = packed("chain_reactions", "reactions-mismatch-src");
    // the scene's document, its bodies edited (Scene::to_json writes the
    // document as read)
    let edit = |f: &dyn Fn(&mut Vec<Json>)| {
        let mut doc = loads(&base.scene).unwrap();
        let Json::Object(o) = &mut doc else { panic!() };
        let Some((_, Json::Array(bodies))) = o.iter_mut().find(|(k, _)| k == "bodies") else {
            panic!("bodies")
        };
        f(bodies);
        let text = dumps(&doc, &DumpOptions::scene());
        Scene::parse(&text, None).unwrap();
        text
    };
    let added = edit(&|b| {
        b.push(loads(r#"{"name": "Extra", "kind": "fixed"}"#).unwrap());
    });
    let moved = edit(&|b| {
        let frame = b.remove(0);
        b.push(frame);
    });
    for (name, scene, word) in [
        (
            "added",
            added,
            "meta.reactions is not the scene's bodies (3 bodies against the scene's 4)",
        ),
        (
            "moved",
            moved,
            "meta.reactions is not the scene's bodies (3 bodies against the scene's 3)",
        ),
    ] {
        let dir =
            involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), &format!("reactions-mm-{name}"));
        std::fs::write(dir.join("scene.json"), scene).unwrap();
        std::fs::copy(&base.trajectory, dir.join("trajectory.npz")).unwrap();
        std::fs::copy(&base.tendon, dir.join("tendon.npz")).unwrap();
        let app = App::new(std::slice::from_ref(&dir), None);
        let id = id_of(&app, "trajectory");
        ok(&app, "/api/turns", &format!("run={id}"));
        let (s, b) = answer(&app, "/api/turns", &format!("run={id}&reactions=1"));
        assert_eq!(s, 422, "{b}");
        assert!(
            b.contains("tendon.npz") && b.contains(word) && b.contains("reactions"),
            "{word} in {b}"
        );
        println!("{name}: {b}");
    }
}

/// The protocol's words are the reader's (ground rule 4: the parameter is
/// written into `ui/PROTOCOL.md`): the page names the parameter on the
/// turns endpoint's line, its two arrays and `meta.reactions`.
#[test]
fn the_protocol_names_the_parameter() {
    let page =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../ui/PROTOCOL.md"))
            .unwrap();
    for word in [
        "[&laws=1][&reactions=1]",
        "### The joints' reactions (`/api/turns?reactions=1`, rung AA.6)",
        "`reaction_force`",
        "`reaction_moment`",
        "`meta.reactions`",
        "`reactions: []`",
    ] {
        assert!(page.contains(word), "{word}");
    }
}
