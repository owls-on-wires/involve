//! `involve guides MESH` against `involve check` (rung AK.4 of 1.25.0, item
//! 2's guarantees): what the fitter prints, pasted into a scene with the
//! mesh it came from at the deflection it printed, is what the start check
//! takes, on every valid mesh the repository ships and on the verifiers'
//! probe meshes; and, in the full tier, how many of the reference scenes'
//! own guides (the `CadQuery` kits', each from its part's parameters) the
//! fitter finds, by kind and by mesh.
//!
//! **The round trip** is the user's: `involve guides MESH --json`, its
//! `guides` and `mesh_deflection` written into a scene whose one fixed body
//! has the mesh (two slide bodies and a cord between them, as a scene needs
//! a cable), then `involve check SCENE`: exit 0 and no `guide_off_mesh`. A
//! mesh `read_stl_valid` refuses is refused by `involve guides` too (65)
//! and is not "valid"; every other must round-trip.
//!
//! **Recall** (full tier): an oracle guide is found when a printed guide of
//! its kind passes through the oracle's middle point (the middle of its
//! ranges), with the same radius where the kind has one, both within twice
//! the larger of the scene's declared and the printed deflection (the
//! start check's own reach, `TOLERANCE_DEFLECTIONS` deflections) plus the
//! fitter's vertex tolerance, `VERTEX_ULPS U32 |p|max`.  Printed twice: the
//! deflection inferred, and the scene's declared one given with
//! `--deflection`, as a user who knows their export's tolerance runs it.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]
#![expect(
    clippy::many_single_char_names,
    reason = "the geometry's symbols as the format names them (a point p, an axis's reference r, a normal n, vectors u and v, a distance d)"
)]

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use involve_geom::V3;
use involve_geom::fit::{U32, VERTEX_ULPS};
use involve_scene::json::{DumpOptions, Json, dumps, loads};
use involve_scene::read_stl_valid;
use involve_scene::validate::DEFLECTION;
use involve_testkit::meshgen::{Pose, Shape, generate};

/// The binary's exit status, stdout and stderr.
fn involve(args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_involve"))
        .args(args)
        .env("INVOLVE_NO_BROWSER", "1")
        .output()
        .expect("the binary runs");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

/// The folders whose meshes the round trip covers (the pass line's: the
/// docs' examples, the golden and smoke runs, the design check's fixtures
/// and the scene crate's).
const MESH_FOLDERS: [&str; 4] = [
    "docs/examples",
    "tests/golden",
    "tests/design",
    "crates/scene/tests/fixtures",
];

/// Every `.stl` under `dirs` (relative to the repository), one of each
/// content, in path order.
fn meshes_under(dirs: &[&str]) -> Vec<PathBuf> {
    fn walk(d: &Path, out: &mut Vec<PathBuf>) {
        let Ok(rd) = std::fs::read_dir(d) else { return };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|x| x == "stl") {
                out.push(p);
            }
        }
    }
    let root = involve_testkit::repo_root();
    let mut all = Vec::new();
    for d in dirs {
        walk(&root.join(d), &mut all);
    }
    all.sort();
    let mut seen: HashSet<Vec<u8>> = HashSet::new();
    all.into_iter()
        .filter(|p| seen.insert(std::fs::read(p).unwrap()))
        .collect()
}

/// A JSON string.
fn text(s: &str) -> String {
    dumps(&Json::Str(s.to_string()), &DumpOptions::compact())
}

/// The scene a user pasting `guides` (a JSON array's text) at `deflection`
/// (a JSON number's text) beside the mesh `stl` writes: in version 19's
/// layout (rung AN.6: `involve check` refuses an earlier version), the cord
/// far from the part in `cords`.
fn scene_with(stl: &Path, guides: &str, deflection: &str) -> String {
    format!(
        "{{\"involve_scene\": 19, \"mesh_deflection\": {deflection},\n\
         \"bodies\": [\n\
         {{\"name\": \"Part\", \"kind\": \"fixed\", \"mesh\": {},\n\
         \"guides\": {guides}}},\n\
         {{\"name\": \"A\", \"kind\": \"slide\", \"position\": [1, 0, 0], \"axis\": [0, 0, -1], \"mass\": 0.1}},\n\
         {{\"name\": \"B\", \"kind\": \"slide\", \"position\": [1.1, 0, 0], \"axis\": [0, 0, -1], \"mass\": 0.1}}],\n\
         \"scenario\": {{\"duration\": 0.01, \"output_rate\": 100}},\n\
         \"cords\": [{{\"name\": \"c\", \"EA\": 2000, \"diameter\": 0.001,\n\
         \"nodes\": [{{\"type\": \"end\", \"body\": \"A\", \"point\": [0, 0, 0]}},\n\
         {{\"type\": \"end\", \"body\": \"B\", \"point\": [0, 0, 0]}}]}}]}}\n",
        text(&stl.display().to_string())
    )
}

/// What one mesh's round trip gave.
struct Trip {
    /// The printed document.
    doc: Json,
    /// The printed guides' count.
    printed: usize,
    /// The withheld candidates' count.
    withheld: usize,
    /// The unfitted regions' count.
    unfitted: usize,
}

/// `involve guides MESH --json`, then `involve check` on the scene of what
/// it printed: the document, or why the round trip failed.
fn round_trip(stl: &Path, dir: &Path, tag: &str) -> Result<Trip, String> {
    round_trip_given(stl, dir, tag, &[])
}

/// [`round_trip`], `involve guides` given the flags `flags` too.
fn round_trip_given(stl: &Path, dir: &Path, tag: &str, flags: &[&str]) -> Result<Trip, String> {
    let path = stl.display().to_string();
    let mut args = vec!["guides", path.as_str(), "--json"];
    args.extend_from_slice(flags);
    let (code, out, err) = involve(&args);
    if code != 0 {
        return Err(format!("involve guides exits {code}: {err}"));
    }
    let doc = loads(&out).map_err(|e| format!("the document does not read: {e:?}"))?;
    let count = |k: &str| match doc.get(k) {
        Some(Json::Array(v)) => v.len(),
        _ => 0,
    };
    let guides = doc.get("guides").ok_or("no guides")?;
    let d = doc.get("mesh_deflection").ok_or("no mesh_deflection")?;
    let scene = scene_with(
        stl,
        &dumps(guides, &DumpOptions::compact()),
        &dumps(d, &DumpOptions::compact()),
    );
    let path = dir.join(format!("{tag}.json"));
    std::fs::write(&path, &scene).unwrap();
    let (status, check_out, check_err) = involve(&["check", &path.display().to_string()]);
    if status != 0 || check_out.contains("guide_off_mesh") || check_err.contains("guide_off_mesh") {
        return Err(format!(
            "involve check refuses the printed guides (exit {status}):\n{check_out}{check_err}"
        ));
    }
    // rung AK.7: a body's shape, where offered, draws the part with the mesh
    // removed: the same scene, `"shape"` for `"mesh"` and no guides, is one
    // `involve check` reads and validates
    if let Some(shape) = doc.get("shape") {
        let mesh = format!("\"mesh\": {},", text(&stl.display().to_string()));
        let no_mesh = scene_with(stl, "[]", &dumps(d, &DumpOptions::compact())).replacen(
            &mesh,
            &format!("\"shape\": {},", dumps(shape, &DumpOptions::compact())),
            1,
        );
        if no_mesh.contains("\"mesh\"") {
            return Err(format!("the scene still names its mesh: {no_mesh}"));
        }
        let path = dir.join(format!("{tag}-shape.json"));
        std::fs::write(&path, &no_mesh).unwrap();
        let (status, out, err) = involve(&["check", &path.display().to_string()]);
        if status != 0 {
            return Err(format!(
                "involve check refuses the offered shape with the mesh removed (exit \
                 {status}):\n{out}{err}"
            ));
        }
    }
    Ok(Trip {
        printed: count("guides"),
        withheld: count("withheld"),
        unfitted: count("unfitted"),
        doc,
    })
}

/// `f` on each item, on a few threads at once (the round trips are
/// independent processes): each item's result, in the items' order.
fn each_parallel<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let n = std::thread::available_parallelism()
        .map_or(1, std::num::NonZero::get)
        .min(4);
    let next = std::sync::atomic::AtomicUsize::new(0);
    let results: Vec<std::sync::Mutex<Option<R>>> =
        items.iter().map(|_| std::sync::Mutex::new(None)).collect();
    std::thread::scope(|s| {
        for _ in 0..n {
            s.spawn(|| {
                loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if i >= items.len() {
                        break;
                    }
                    let r = f(&items[i]);
                    *results[i].lock().unwrap() = Some(r);
                }
            });
        }
    });
    results
        .into_iter()
        .map(|m| m.into_inner().unwrap().unwrap())
        .collect()
}

#[test]
fn every_valid_mesh_gives_guides_involve_check_takes() {
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "guides-every-mesh");
    let meshes = meshes_under(&MESH_FOLDERS);
    let root = involve_testkit::repo_root();
    let rows = each_parallel(&meshes, |stl| {
        let rel = stl.strip_prefix(&root).unwrap_or(stl).display().to_string();
        let valid = read_stl_valid(&std::fs::read(stl).unwrap()).is_ok();
        if !valid {
            // refused by the reader a scene's mesh is read by: so by the
            // command, 65, and not a mesh guides are fitted to
            let (code, _, err) = involve(&["guides", &stl.display().to_string()]);
            return (
                rel,
                false,
                (code == 65)
                    .then_some(None)
                    .ok_or(format!("exit {code}: {err}")),
            );
        }
        let tag = rel.replace(['/', '.'], "_");
        (rel, true, round_trip(stl, &dir, &tag).map(Some))
    });
    let (mut ok, mut invalid, mut failed) = (0, 0, Vec::new());
    for (rel, valid, r) in &rows {
        match r {
            Ok(Some(t)) => {
                ok += 1;
                println!(
                    "{rel}: {} printed, {} withheld, {} unfitted, mesh_deflection {}{}: check exit 0",
                    t.printed,
                    t.withheld,
                    t.unfitted,
                    t.doc
                        .get("mesh_deflection")
                        .map(Json::brief)
                        .unwrap_or_default(),
                    t.doc
                        .get("shape")
                        .and_then(|s| s.get("type"))
                        .and_then(Json::as_str)
                        .map(|k| format!(", shape {k} (checked without the mesh)"))
                        .unwrap_or_default()
                );
            }
            Ok(None) => {
                invalid += 1;
                println!(
                    "{rel}: not a valid mesh (read_stl_valid refuses it): involve guides exits 65"
                );
            }
            Err(why) => failed.push(format!("{rel} (valid {valid}): {why}")),
        }
    }
    println!(
        "{} meshes (one of each content) under {}: {ok} round-trip, {invalid} not valid",
        meshes.len(),
        MESH_FOLDERS.join(", ")
    );
    assert!(failed.is_empty(), "{}", failed.join("\n"));
    assert!(ok > 0 && ok + invalid == meshes.len());
    let _ = std::fs::remove_dir_all(&dir);
}

/// A golden scene's drum nodes on its body `Drum` (rung AK.6): each
/// node's axis and the point its winding starts at (body frame), the
/// cord's radius about the axis and its pitch.
struct DrumNode {
    axis: V3,
    at: V3,
    radius: f64,
    pitch: f64,
}

fn vec3_of(j: &Json) -> V3 {
    let v: Vec<f64> = match j {
        Json::Array(a) => a.iter().filter_map(Json::as_f64).collect(),
        _ => Vec::new(),
    };
    assert_eq!(v.len(), 3, "a vector of three numbers: {}", j.brief());
    [v[0], v[1], v[2]]
}

/// The scene's drum nodes on `Drum`, and that body's mesh's path.
fn drum_nodes(scene: &Path) -> (PathBuf, Vec<DrumNode>) {
    let sc = loads(&std::fs::read_to_string(scene).unwrap()).unwrap();
    let Some(Json::Array(bodies)) = sc.get("bodies") else {
        panic!("{}: no bodies", scene.display())
    };
    let drum = bodies
        .iter()
        .find(|b| b.get("name").and_then(Json::as_str) == Some("Drum"))
        .expect("a body Drum");
    let mesh = scene
        .parent()
        .unwrap()
        .join(drum.get("mesh").and_then(Json::as_str).unwrap());
    let mut nodes = Vec::new();
    // version 19's `cords` (rung AN.6: the golden scene is written so)
    let Some(Json::Array(cables)) = sc.get("cords") else {
        panic!("{}: no cords", scene.display())
    };
    for c in cables {
        let Some(Json::Array(ns)) = c.get("nodes") else {
            continue;
        };
        for n in ns {
            if n.get("type").and_then(Json::as_str) != Some("drum")
                || n.get("body").and_then(Json::as_str) != Some("Drum")
            {
                continue;
            }
            let (p, a) = (
                vec3_of(n.get("point").unwrap()),
                vec3_of(n.get("axis").unwrap()),
            );
            let l = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
            let axis = [a[0] / l, a[1] / l, a[2] / l];
            let z = n.get("z").and_then(Json::as_f64).unwrap();
            nodes.push(DrumNode {
                axis,
                at: [p[0] + z * axis[0], p[1] + z * axis[1], p[2] + z * axis[2]],
                radius: n.get("radius").and_then(Json::as_f64).unwrap(),
                pitch: n.get("pitch").and_then(Json::as_f64).unwrap().abs(),
            });
        }
    }
    (mesh, nodes)
}

/// Whether a printed helix holds a drum node: coaxial, of its pitch, the
/// cord's radius within the groove's, the node's start within its axial
/// range; `tol` the printed deflection.
fn holds(h: &Json, n: &DrumNode, tol: f64) -> bool {
    let f = |k: &str| h.get(k).and_then(Json::as_f64).unwrap();
    let (p, a) = (
        vec3_of(h.get("point").unwrap()),
        vec3_of(h.get("axis").unwrap()),
    );
    let cross = [
        a[1] * n.axis[2] - a[2] * n.axis[1],
        a[2] * n.axis[0] - a[0] * n.axis[2],
        a[0] * n.axis[1] - a[1] * n.axis[0],
    ];
    let tilt = (cross[0] * cross[0] + cross[1] * cross[1] + cross[2] * cross[2]).sqrt();
    let d = [n.at[0] - p[0], n.at[1] - p[1], n.at[2] - p[2]];
    let along = d[0] * a[0] + d[1] * a[1] + d[2] * a[2];
    let off = [
        d[0] - along * a[0],
        d[1] - along * a[1],
        d[2] - along * a[2],
    ];
    let off = (off[0] * off[0] + off[1] * off[1] + off[2] * off[2]).sqrt();
    tilt <= tol / f("radius")
        && off <= tol
        && (f("pitch") - n.pitch).abs() <= tol
        && (f("radius") - n.radius).abs() <= f("groove_radius")
        && (f("z0") - tol..=f("z1") + tol).contains(&along)
}

/// The pass line of rung AK.6: the drums of the golden T2 and L5 runs (the
/// example kit's, a hub and a blade, three grooves each, a cord wound in
/// each) print their hub's three grooves as helices that `involve check`
/// takes (the round trip of the every-mesh test), each holding the golden
/// scene's drum node wound in it (coaxial, of its pitch, the cord's radius
/// within the groove's); every helix printed holds a node.  The blade's
/// grooves are not fitted: their facets each have a vertex at a ring
/// chord's middle, 1.3e-5 m inside the groove (T2's blade; L5's alike),
/// so no facet is a sweep's two-node segment (the record's documented
/// limit); their nodes are listed.
#[test]
fn the_drums_hub_grooves_print_as_helices_check_takes() {
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "guides-drums");
    let root = involve_testkit::repo_root();
    for scene in [
        "tests/golden/T2/r4_stroke/scene.json",
        "tests/golden/L5/push/scene.json",
    ] {
        let (mesh, nodes) = drum_nodes(&root.join(scene));
        let trip = round_trip(&mesh, &dir, &scene.replace(['/', '.'], "_")).unwrap();
        let tol = trip
            .doc
            .get("mesh_deflection")
            .and_then(Json::as_f64)
            .unwrap();
        let Some(Json::Array(guides)) = trip.doc.get("guides") else {
            panic!("{scene}: no guides")
        };
        let helices: Vec<&Json> = guides
            .iter()
            .filter(|g| g.get("kind").and_then(Json::as_str) == Some("helix"))
            .collect();
        let hub = nodes.iter().map(|n| n.radius).fold(f64::INFINITY, f64::min);
        let (on_hub, on_blade): (Vec<&DrumNode>, Vec<&DrumNode>) =
            nodes.iter().partition(|n| (n.radius - hub).abs() <= tol);
        assert!(
            !on_hub.is_empty() && !on_blade.is_empty(),
            "{scene}: a hub and a blade"
        );
        let mut taken = vec![false; helices.len()];
        for n in &on_hub {
            let i = (0..helices.len())
                .find(|&i| !taken[i] && holds(helices[i], n, tol))
                .unwrap_or_else(|| {
                    panic!(
                        "{scene}: the hub's node at {:?} (radius {}, pitch {}) holds no printed \
                         helix of {}",
                        n.at,
                        n.radius,
                        n.pitch,
                        helices.len()
                    )
                });
            taken[i] = true;
            println!(
                "{scene}: hub node at z {:.6} m held by {}",
                n.at[2],
                helices[i].get("name").and_then(Json::as_str).unwrap()
            );
        }
        for (i, h) in helices.iter().enumerate() {
            assert!(
                taken[i] || nodes.iter().any(|n| holds(h, n, tol)),
                "{scene}: a printed helix holds no drum node: {}",
                h.brief()
            );
        }
        for n in &on_blade {
            println!(
                "{scene}: blade node at z {:.6} m, radius {}: {}",
                n.at[2],
                n.radius,
                if helices.iter().any(|h| holds(h, n, tol)) {
                    "held"
                } else {
                    "not fitted (the documented limit)"
                }
            );
        }
        println!(
            "{scene}: {} helices printed of {} drum nodes, mesh_deflection {tol:e}, {} printed in \
             all, check exit 0",
            helices.len(),
            nodes.len(),
            trip.printed
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// A helix moved off its groove names the helix fitted there (rung AK.6,
/// on AK.5's hint: a helix had no distance before, and its hint said none
/// was fitted): L5's drum's first fitted groove with its radius 0.3 mm
/// larger is refused, the line after the event names the helix of its
/// groove's radius and pitch, and the entry it prints, pasted back, passes.
#[test]
fn a_helix_off_its_drum_names_the_helix_fitted_there() {
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "guides-hint-drum");
    let mesh = involve_testkit::repo_root().join("tests/golden/L5/meshes/Drum-t7e9579f9aaa6.stl");
    let (code, out, err) = involve(&[
        "guides",
        &mesh.display().to_string(),
        "--kinds",
        "helix",
        "--json",
    ]);
    assert_eq!(code, 0, "{err}");
    let doc = loads(&out).unwrap();
    let d = dumps(doc.get("mesh_deflection").unwrap(), &DumpOptions::compact());
    let Some(Json::Array(helices)) = doc.get("guides") else {
        panic!("no guides")
    };
    let fitted = helices[0].clone();
    let radius = fitted.get("radius").and_then(Json::as_f64).unwrap();
    let Json::Object(kv) = fitted.clone() else {
        panic!("an entry")
    };
    let moved = Json::Object(
        kv.into_iter()
            .map(|(k, v)| match k.as_str() {
                "radius" => (k, Json::Float(radius + 3e-4)),
                "name" => (k, Json::Str("groove".into())),
                _ => (k, v),
            })
            .collect(),
    );
    let moved = dumps(&moved, &DumpOptions::compact());
    let scene = dir.join("off.json");
    std::fs::write(&scene, scene_with(&mesh, &format!("[{moved}]"), &d)).unwrap();
    let (code, _, err) = involve(&["check", &scene.display().to_string()]);
    assert_eq!(code, 2, "{err}");
    let lines: Vec<&str> = err.lines().collect();
    let at = lines
        .iter()
        .position(|l| l.starts_with("guide_off_mesh: None / Part: guide=0 name=groove kind=helix "))
        .unwrap_or_else(|| panic!("the event line: {err}"));
    println!("{}\n{}\n{}", lines[at], lines[at + 1], lines[at + 2]);
    let hint = lines[at + 1];
    // "...; the helix fitted there has radius R, groove_radius G and pitch
    // P about (X, Y, Z) through (...)": each number the fitted one, rounded
    // at the decimals it is printed with
    let Some((head, said)) = hint.split_once("; the helix fitted there has radius ") else {
        panic!("{hint}")
    };
    assert!(head.starts_with("guide `groove` is "), "{hint}");
    let words: Vec<String> = said
        .replace([',', '(', ')'], " ")
        .split_whitespace()
        .map(str::to_string)
        .collect();
    let at_word = |w: &str| {
        words
            .iter()
            .position(|x| x == w)
            .unwrap_or_else(|| panic!("{hint}"))
    };
    let rounds_from = |printed: &str, value: f64| {
        let decimals = printed.split_once('.').map_or(0, |(_, d)| d.len());
        let x: f64 = printed
            .parse()
            .unwrap_or_else(|_| panic!("{printed} in {hint}"));
        (x - value).abs() <= 0.5 * 10f64.powi(-i32::try_from(decimals).unwrap()) * (1.0 + 1e-9)
    };
    let field = |k: &str| fitted.get(k).and_then(Json::as_f64).unwrap();
    assert!(rounds_from(&words[0], radius), "radius: {hint}");
    assert!(
        rounds_from(&words[at_word("groove_radius") + 1], field("groove_radius")),
        "{hint}"
    );
    assert!(
        rounds_from(&words[at_word("pitch") + 1], field("pitch")),
        "{hint}"
    );
    let axis = vec3_of(fitted.get("axis").unwrap());
    let about = at_word("about");
    for (k, a) in axis.iter().enumerate() {
        assert!(rounds_from(&words[about + 1 + k], *a), "axis: {hint}");
    }
    let entry = lines[at + 2]
        .strip_prefix("  as a guide: ")
        .unwrap_or_else(|| panic!("the entry follows: {err}"));
    std::fs::write(&scene, scene_with(&mesh, &format!("[{entry}]"), &d)).unwrap();
    let (code, out, err) = involve(&["check", &scene.display().to_string()]);
    assert!(
        code == 0 && !format!("{out}{err}").contains("guide_off_mesh"),
        "{out}{err}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// A probe mesh of the verifiers' (AK.3's third verifier, kept by the
/// owner's ruling 2 for AK.4's every-mesh test): its part, its pose, its
/// true chordal sagitta and the kinds it must print.
struct Probe {
    name: &'static str,
    shape: Shape,
    at: V3,
    sagitta: f64,
    kinds: &'static [&'static str],
}

/// `r (1 - cos(phi / 2))`.
fn sagitta(r: f64, phi: f64) -> f64 {
    r * (1.0 - (phi / 2.0).cos())
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "the four probes' parts written out, then each judged"
)]
fn the_verifiers_probe_meshes_round_trip_and_infer_their_own_sagitta_or_the_floor() {
    use std::f64::consts::{PI, TAU};
    let probes = [
        Probe {
            name: "cylinder of 65536 sides",
            shape: Shape::Prism {
                sides: 65_536,
                radius: 0.01,
                height: 0.02,
            },
            at: [0.0; 3],
            sagitta: sagitta(0.01, TAU / 65_536.0),
            kinds: &["cylinder"],
        },
        Probe {
            name: "1 mm pin at 1 m in 16384 sides",
            shape: Shape::Prism {
                sides: 16_384,
                radius: 0.001,
                height: 0.002,
            },
            at: [1.0, 0.0, 0.0],
            sagitta: sagitta(0.001, TAU / 16_384.0),
            kinds: &["cylinder"],
        },
        Probe {
            name: "tube of 4096 segments at 0.3 m",
            shape: Shape::Tube {
                segments: 4096,
                radius_in: 0.006,
                radius_out: 0.01,
                height: 0.012,
            },
            at: [0.3, 0.0, 0.0],
            sagitta: sagitta(0.01, TAU / 4096.0),
            kinds: &["cylinder", "bore", "rim"],
        },
        Probe {
            name: "4 mm fillet of 512 chords",
            shape: Shape::FilletedBlock {
                size: [0.03, 0.02, 0.015],
                fillet: 0.004,
                segments: 512,
            },
            at: [0.0; 3],
            sagitta: sagitta(0.004, PI / 2.0 / 512.0),
            kinds: &["edge"],
        },
    ];
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "guides-probes");
    let rows = each_parallel(&probes, |p| {
        let pose = Pose {
            position: p.at,
            quaternion: [0.0, 0.0, 0.0, 1.0],
        };
        let g = generate(&p.shape, &pose).unwrap();
        let p_max = g
            .written_vertices()
            .iter()
            .map(|v| v.iter().map(|x| x * x).sum::<f64>().sqrt())
            .fold(0.0, f64::max);
        let stl = dir.join(format!("{}.stl", p.name.replace(' ', "_")));
        std::fs::write(&stl, g.stl()).unwrap();
        (round_trip(&stl, &dir, &p.name.replace(' ', "_")), p_max)
    });
    for (p, (r, p_max)) in probes.iter().zip(rows) {
        let t = r.unwrap_or_else(|e| panic!("{}: {e}", p.name));
        let d = t.doc.get("mesh_deflection").and_then(Json::as_f64).unwrap();
        let floor = 2.0 * U32 * p_max;
        // within 4 times the true sagitta, or the float32 floor (held at
        // the format's least bound, as involve guides prints it)
        let hi = (4.0 * p.sagitta).max(floor).max(2.0 * DEFLECTION.lo) * (1.0 + 1e-12);
        let kinds: Vec<String> = match t.doc.get("guides") {
            Some(Json::Array(v)) => v
                .iter()
                .filter_map(|g| g.get("kind").and_then(Json::as_str).map(str::to_string))
                .collect(),
            _ => Vec::new(),
        };
        println!(
            "{}: {} printed ({} withheld, {} unfitted), mesh_deflection {d:.3e} m (true sagitta \
             {:.3e}, float32 floor {floor:.3e}): check exit 0",
            p.name, t.printed, t.withheld, t.unfitted, p.sagitta
        );
        assert!(d <= hi, "{}: deflection {d:.3e} over {hi:.3e}", p.name);
        for k in p.kinds {
            assert!(
                kinds.iter().any(|x| x == k),
                "{}: no {k} in {kinds:?}",
                p.name
            );
        }
        if p.kinds == ["edge"] {
            // one fillet, no run of short ones (AK.3's third verifier,
            // note 4)
            let fillets = match t.doc.get("guides") {
                Some(Json::Array(v)) => v
                    .iter()
                    .filter(|g| g.get("radius_minor").and_then(Json::as_f64).unwrap_or(0.0) > 0.0)
                    .count(),
                _ => 0,
            };
            assert_eq!(fillets, 1, "{}: {fillets} fillets", p.name);
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Rung AK.4, attempt 2 (its first attempt's verifier, defect 1, the three
/// reproductions): a mesh the STL reader takes past the format's bound on
/// a guide's numbers (`validate::GUIDE`, ±1000 m) prints only guides
/// `involve check` takes, the rest withheld by the validator's words; a
/// box from 999 to 1001 m, a 16-sided 5 mm pin at 3000 m, and a 10 mm box
/// at 1e5 m given `--deflection 1e-2` (the remedy the refusal of its
/// inferred deflection names) each round-trip, exit 0.
#[test]
fn a_mesh_past_the_formats_bound_prints_only_guides_check_takes() {
    use involve_scene::validate::GUIDE;
    let far = 100.0 * GUIDE.hi;
    let coarse = format!("{:e}", DEFLECTION.hi);
    let cases: [(&str, Shape, V3, Vec<&str>); 3] = [
        (
            "box_999_to_1001",
            Shape::Prism {
                sides: 4,
                radius: 0.007,
                height: 2.0,
            },
            [0.0, 0.0, GUIDE.hi - 1.0],
            vec![],
        ),
        (
            "pin_at_3000",
            Shape::Prism {
                sides: 16,
                radius: 0.005,
                height: 0.01,
            },
            [3.0 * GUIDE.hi, 0.0, 0.0],
            vec![],
        ),
        (
            "box_at_1e5_given",
            Shape::Prism {
                sides: 4,
                radius: 0.007,
                height: 0.01,
            },
            [far, far, far],
            vec!["--deflection", coarse.as_str()],
        ),
    ];
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "guides-far");
    for (tag, shape, at, flags) in &cases {
        let pose = Pose {
            position: *at,
            quaternion: [0.0, 0.0, 0.0, 1.0],
        };
        let stl = dir.join(format!("{tag}.stl"));
        std::fs::write(&stl, generate(shape, &pose).unwrap().stl()).unwrap();
        let t = round_trip_given(&stl, &dir, tag, flags).unwrap_or_else(|e| panic!("{tag}: {e}"));
        let why: Vec<&str> = match t.doc.get("withheld") {
            Some(Json::Array(v)) => v
                .iter()
                .filter_map(|w| w.get("why").and_then(Json::as_str))
                .collect(),
            _ => Vec::new(),
        };
        println!(
            "{tag}: {} printed, {} withheld ({} by the format's bound): check exit 0",
            t.printed,
            t.withheld,
            why.iter()
                .filter(|w| w.contains("the scene format refuses it"))
                .count()
        );
        assert!(
            why.iter()
                .any(|w| w.contains("the scene format refuses it")),
            "{tag}: nothing withheld by the format's bound"
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}

// ---------------------------------------------------------------------
// `guide_off_mesh` names the fix (rung AK.5 of 1.25.0, the batch's item 3)

/// `docs/examples/8-mesh` copied into `dir` with each of `edits` (text
/// replaced) applied to its scene: the scene's path.  The edits are made
/// on the scene's compact form (rung AN.6: the file is written by version
/// 19's writer, one item a line; the compact form is one line, `", "` and
/// `": "` as the old file and the example's claims write a field), which is
/// the copy written.
fn eight_mesh_edited(dir: &Path, edits: &[(String, String)]) -> PathBuf {
    let ex = involve_testkit::repo_root().join("docs/examples/8-mesh");
    std::fs::create_dir_all(dir).unwrap();
    std::fs::copy(ex.join("post.stl"), dir.join("post.stl")).unwrap();
    let doc = loads(&std::fs::read_to_string(ex.join("scene.json")).unwrap()).unwrap();
    let mut scene = dumps(&doc, &DumpOptions::compact());
    for (from, to) in edits {
        assert!(scene.contains(from.as_str()), "the example holds {from:?}");
        scene = scene.replacen(from.as_str(), to, 1);
    }
    let p = dir.join("scene.json");
    std::fs::write(&p, scene).unwrap();
    p
}

/// The example's own variant: its claims' first `replace` pair (the
/// guide's `radius` 0.015 made 0.016, a millimetre off the bar).
fn eight_mesh_variant() -> (String, String) {
    let claims = std::fs::read_to_string(
        involve_testkit::repo_root().join("docs/examples/8-mesh/claims.json"),
    )
    .unwrap();
    let doc = loads(&claims).unwrap();
    let Some(Json::Array(pair)) = doc
        .get("variants")
        .and_then(|v| match v {
            Json::Array(v) => v.first(),
            _ => None,
        })
        .and_then(|v| v.get("replace"))
    else {
        panic!("8-mesh's claims have a variant with a replace pair")
    };
    (
        pair[0].as_str().unwrap().to_string(),
        pair[1].as_str().unwrap().to_string(),
    )
}

/// `x` at `dec` decimals, trailing zeros trimmed, `-0` as `0`.
fn trimmed(x: f64, dec: usize) -> String {
    let s = format!("{x:.dec$}");
    let s = if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        s
    };
    if s == "-0" { "0".into() } else { s }
}

/// The decimals that resolve `step`, `ceil(-log10(step))`.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a step between 1e-17 and 1: 0 to 17 decimals"
)]
fn decimals_of(step: f64) -> usize {
    (-step.log10()).ceil().clamp(0.0, 17.0) as usize
}

/// The batch's own example: 8-mesh's guide `bar` made 0.016 in radius is
/// refused, and the line after the unchanged event line names the cylinder
/// the fitter finds on `post.stl`.  Every number in it is derived here
/// from the scene and the mesh: the fitter run on the mesh read as the
/// reader reads it (`involve_geom::fit`, the deflection inferred, as
/// `involve guides` infers it) gives the cylinder's radius `r`, axis and
/// length and the mesh's deflection `d`; the guide is `0.016 - r` off it
/// (its samples all lie on its own radius about the same axis); the radius
/// is printed at the decimals that resolve the tolerance it is judged at
/// (`start.guide_tolerance_deflections` times `d`, read from `involve
/// limits --json`), the axis at that tolerance over the patch's size.  The
/// help's quoted example is the same line, as is `docs/model.md`'s and the block
/// `docs/building-scenes.md`'s step 8 shows (rung AK.13), and the entry printed after it,
/// pasted over the guide, passes `involve check`.  Under `--json` the
/// refusal's document holds the same in `guide_off_mesh`.
#[test]
#[expect(
    clippy::too_many_lines,
    clippy::float_cmp,
    reason = "one example's line, help, page, paste and document, in the order a user meets them; \
              the fitter's radius is compared bit for bit, as printed"
)]
fn a_guide_off_its_mesh_names_the_cylinder_fitted_there() {
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "guides-hint-8mesh");
    let (from, to) = eight_mesh_variant();
    let scene = eight_mesh_edited(&dir, &[(from, to)]);
    let doc = loads(&std::fs::read_to_string(&scene).unwrap()).unwrap();
    let Some(Json::Array(bodies)) = doc.get("bodies") else {
        panic!("bodies")
    };
    let guide = match bodies[0].get("guides") {
        Some(Json::Array(g)) => g[0].clone(),
        _ => panic!("a guide"),
    };
    let radius_given = f(&guide, "radius", f64::NAN);
    let mesh = read_stl_valid(&std::fs::read(dir.join("post.stl")).unwrap()).unwrap();
    let fitted = involve_geom::fit::fit(&mesh.vertices, &mesh.faces, None);
    let cylinders: Vec<_> = fitted
        .patches
        .iter()
        .filter_map(|p| match &p.shape {
            involve_geom::fit::Shape::Cylinder {
                inside: false,
                axis,
                radius,
                length,
                ..
            } => Some((*axis, *radius, *length)),
            _ => None,
        })
        .collect();
    assert_eq!(cylinders.len(), 1, "post.stl is one cylinder");
    let (axis, r, length) = cylinders[0];
    let (code, out, _) = involve(&["limits", "--json"]);
    assert_eq!(code, 0);
    let k = loads(&out)
        .unwrap()
        .get("start")
        .and_then(|s| s.get("guide_tolerance_deflections"))
        .and_then(|g| g.get("value"))
        .and_then(Json::as_f64)
        .unwrap();
    let tol = k * fitted.deflection;
    let dir_dec = decimals_of(tol / r.max(length));
    let want = format!(
        "guide `bar` is {:.1e} m off its mesh; the cylinder fitted there has radius {} about ({}, \
         {}, {})",
        radius_given - r,
        trimmed(r, decimals_of(tol)),
        trimmed(axis[0], dir_dec),
        trimmed(axis[1], dir_dec),
        trimmed(axis[2], dir_dec)
    );
    let path = scene.display().to_string();
    let (code, _, err) = involve(&["check", &path]);
    assert_eq!(code, 2, "{err}");
    let lines: Vec<&str> = err.lines().collect();
    let at = lines
        .iter()
        .position(|l| l.starts_with("guide_off_mesh: None / Post: guide=0 name=bar kind=cylinder "))
        .unwrap_or_else(|| panic!("the event line, unchanged: {err}"));
    println!("{}\n{}\n{}", lines[at], lines[at + 1], lines[at + 2]);
    assert_eq!(lines[at + 1], want, "{err}");
    // the help's example is this line
    let (_, help, _) = involve(&["help", "check"]);
    let flat = help.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        flat.contains(&format!("(\"{want}\")")),
        "involve help check quotes {want:?}"
    );
    // and so is docs/model.md's, in its start checks' section
    let model =
        std::fs::read_to_string(involve_testkit::repo_root().join("docs/model.md")).unwrap();
    let model = model.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        model.contains(&format!("\"{want}\"")),
        "docs/model.md quotes {want:?}"
    );
    // and the manual's step 8 shows it as the line after the event's, a block of its own in
    // the 'a millimetre off' paragraph (rung AK.13), the block inside step 8's lines and the
    // sentence after it naming the `as a guide:` entry that follows (rung AK.13b, AK.13's
    // verifier's note 4: the block was held anywhere on the page)
    let manual =
        std::fs::read_to_string(involve_testkit::repo_root().join("docs/building-scenes.md"))
            .unwrap();
    let step8: Vec<&str> = manual
        .lines()
        .skip_while(|l| !l.starts_with("## Step 8:"))
        .skip(1)
        .take_while(|l| !l.starts_with("## "))
        .collect();
    let off = step8
        .iter()
        .position(|l| l.contains("(a millimetre"))
        .unwrap_or_else(|| panic!("step 8 has its 'a millimetre off' paragraph"));
    let block = (off..step8.len().saturating_sub(2))
        .find(|&i| step8[i] == "```" && step8[i + 1] == want && step8[i + 2] == "```")
        .unwrap_or_else(|| panic!("step 8 shows {want:?} as a block after 'a millimetre off'"));
    // the paragraph runs on to the line before the block's blank one
    assert!(
        block > off + 1
            && step8[block - 1].is_empty()
            && step8[off..block - 1].iter().all(|l| !l.is_empty()),
        "the block follows the 'a millimetre off' paragraph, no paragraph between"
    );
    // the entry after it: `  as a guide: ` and the guide's own name, as the page says
    let entry = lines[at + 2]
        .strip_prefix("  as a guide: ")
        .unwrap_or_else(|| panic!("the entry follows: {err}"));
    let entry_json = loads(entry).unwrap();
    let named = entry_json.get("name").and_then(Json::as_str).unwrap();
    let after = step8[block + 3..]
        .iter()
        .find(|l| !l.is_empty())
        .unwrap_or_else(|| panic!("step 8 goes on after the block"));
    let said = format!("and the line after it is that cylinder as a guide named `{named}`");
    assert!(
        after.starts_with(&said),
        "step 8's line after the block says {said:?}: {after:?}"
    );
    assert_eq!(
        f(&entry_json, "radius", f64::NAN),
        r,
        "the fitter's radius, every bit"
    );
    assert_eq!(entry_json.get("name").and_then(Json::as_str), Some("bar"));
    let original = std::fs::read_to_string(&scene).unwrap();
    let start = original
        .find("{\"kind\": \"cylinder\", \"name\": \"bar\"")
        .unwrap();
    let end = start + original[start..].find('}').unwrap() + 1;
    let pasted = dir.join("pasted.json");
    std::fs::write(
        &pasted,
        format!("{}{entry}{}", &original[..start], &original[end..]),
    )
    .unwrap();
    let (code, _, err2) = involve(&["check", &pasted.display().to_string()]);
    assert_eq!(
        code, 0,
        "the fitted entry pasted over the guide passes: {err2}"
    );
    // --json: the refusal's document
    let (code, out, err3) = involve(&["check", &path, "--json"]);
    assert_eq!(code, 2, "{err3}");
    assert!(err3.contains(&want), "{err3}");
    let doc =
        loads(&out).unwrap_or_else(|e| panic!("check --json's refusal is JSON: {e:?}\n{out}"));
    assert_eq!(doc.get("refused").and_then(Json::as_f64), Some(1.0));
    let Some(Json::Array(hints)) = doc.get("guide_off_mesh") else {
        panic!("guide_off_mesh: {out}")
    };
    assert_eq!(hints.len(), 1, "{out}");
    let h = &hints[0];
    assert_eq!(h.get("body").and_then(Json::as_str), Some("Post"));
    assert_eq!(h.get("name").and_then(Json::as_str), Some("bar"));
    assert_eq!(h.get("kind").and_then(Json::as_str), Some("cylinder"));
    assert_eq!(h.get("says").and_then(Json::as_str), Some(want.as_str()));
    let off = f(h, "off", f64::NAN);
    assert!(
        (off - (radius_given - r)).abs() <= tol,
        "off {off} against {}",
        radius_given - r
    );
    let fit_r = h
        .get("fitted")
        .map_or(f64::NAN, |e| f(e, "radius", f64::NAN));
    assert_eq!(fit_r, r, "{out}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A kind with no fitted patch near says so (rung AK.5): on 8-mesh's
/// post, a `bore` where the bar is (no bore is fitted on a solid post: it
/// is refused facing the wrong way), and the bar's cylinder moved 0.2 m
/// along x, farther from the post's one cylinder than its own size (half
/// its samples' bounding-box diagonal, the reach of "near"), each says
/// that none of its kind is kept within that reach, and prints no
/// entry.  The scene's other numbers, and so the events' lines, are the
/// example's.
#[test]
fn a_guide_with_no_patch_of_its_kind_near_says_so() {
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "guides-hint-none");
    for (tag, from, to, kind) in [
        (
            "bore",
            "\"kind\": \"cylinder\", \"name\": \"bar\"",
            "\"kind\": \"bore\", \"name\": \"bar\"",
            "bore",
        ),
        (
            "far",
            "\"name\": \"bar\", \"point\": [0, 0, 0]",
            "\"name\": \"bar\", \"point\": [0.2, 0, 0]",
            "cylinder",
        ),
    ] {
        let scene = eight_mesh_edited(&dir.join(tag), &[(from.into(), to.into())]);
        let (code, _, err) = involve(&["check", &scene.display().to_string()]);
        assert_eq!(code, 2, "{tag}: {err}");
        let lines: Vec<&str> = err.lines().collect();
        let at = lines
            .iter()
            .position(|l| {
                l.starts_with(&format!(
                    "guide_off_mesh: None / Post: guide=0 name=bar kind={kind} "
                ))
            })
            .unwrap_or_else(|| panic!("{tag}: the event line: {err}"));
        println!("{tag}: {}", lines[at + 1]);
        assert!(
            lines[at + 1].starts_with("guide `bar` is ")
                && lines[at + 1].contains(&format!(" m off its mesh; no {kind} is kept within "))
                && lines[at + 1].ends_with(" m of it (the guide's own size)"),
            "{tag}: {err}"
        );
        assert!(!err.contains("  as a guide: "), "{tag}: no entry: {err}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

// ---------------------------------------------------------------------
// Recall of the reference scenes' guides (the full tier)

/// A guide on its patch's surface whose range runs past the patch is told
/// the overrun (rung AK.13b, AK.5's verifier's note 3): 8-mesh's `bar`
/// with `z1` 0.05 lies on the post's cylinder and runs past its end, which
/// "no cylinder is fitted within" its own size misread.  The overrun is
/// derived from the entry printed after the line: the guide's end
/// (`point + z1 axis`) along the fitted axis from the fitted point, less
/// the fitted `z1`; the radius and the axis are the entry's at the
/// decimals the tolerance resolves, as the radius-0.016 line prints them.
#[test]
fn a_guide_whose_range_overruns_its_cylinder_is_told_by_how_much() {
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "guides-hint-overrun");
    let (from, to) = (
        "\"z0\": -0.005, \"z1\": 0.005".to_string(),
        "\"z0\": -0.005, \"z1\": 0.05".to_string(),
    );
    let scene = eight_mesh_edited(&dir, &[(from, to)]);
    let doc = loads(&std::fs::read_to_string(&scene).unwrap()).unwrap();
    let Some(Json::Array(bodies)) = doc.get("bodies") else {
        panic!("bodies")
    };
    let guide = match bodies[0].get("guides") {
        Some(Json::Array(g)) => g[0].clone(),
        _ => panic!("a guide"),
    };
    let (gp, ga, gz1) = (
        v3(&guide, "point").unwrap(),
        v3(&guide, "axis").unwrap(),
        f(&guide, "z1", f64::NAN),
    );
    let (code, _, err) = involve(&["check", &scene.display().to_string()]);
    assert_eq!(code, 2, "{err}");
    let lines: Vec<&str> = err.lines().collect();
    let at = lines
        .iter()
        .position(|l| l.starts_with("guide_off_mesh: None / Post: guide=0 name=bar kind=cylinder "))
        .unwrap_or_else(|| panic!("the event line: {err}"));
    println!("{}\n{}", lines[at + 1], lines[at + 2]);
    let entry = loads(
        lines[at + 2]
            .strip_prefix("  as a guide: ")
            .unwrap_or_else(|| panic!("the entry follows: {err}")),
    )
    .unwrap();
    let (fp, fa, fz1, r) = (
        v3(&entry, "point").unwrap(),
        v3(&entry, "axis").unwrap(),
        f(&entry, "z1", f64::NAN),
        f(&entry, "radius", f64::NAN),
    );
    let end: V3 = std::array::from_fn(|i| gp[i] + gz1 * ga[i] - fp[i]);
    let over = end[0] * fa[0] + end[1] * fa[1] + end[2] * fa[2] - fz1;
    assert!(over > 0.0, "the guide's end is past the patch's: {over}");
    let (code, out, _) = involve(&["limits", "--json"]);
    assert_eq!(code, 0);
    let k = loads(&out)
        .unwrap()
        .get("start")
        .and_then(|s| s.get("guide_tolerance_deflections"))
        .and_then(|g| g.get("value"))
        .and_then(Json::as_f64)
        .unwrap();
    let mesh = read_stl_valid(&std::fs::read(dir.join("post.stl")).unwrap()).unwrap();
    let tol = k * involve_geom::fit::fit(&mesh.vertices, &mesh.faces, None).deflection;
    let dir_dec = decimals_of(tol / r.max(fz1));
    let want = format!(
        "guide `bar` is {over:.1e} m off its mesh; the guide's range runs {over:.1e} m past the \
         cylinder fitted there, which has radius {} about ({}, {}, {})",
        trimmed(r, decimals_of(tol)),
        trimmed(fa[0], dir_dec),
        trimmed(fa[1], dir_dec),
        trimmed(fa[2], dir_dec)
    );
    assert_eq!(lines[at + 1], want, "{err}");
    assert_eq!(entry.get("name").and_then(Json::as_str), Some("bar"));
    // docs/model.md quotes this line in its start checks' section, and the
    // overrun beside it as the post's cylinder ending that far before the
    // guide's z1 (rung AL.13, 1.25.0's carried note: the quote had no test)
    let model =
        std::fs::read_to_string(involve_testkit::repo_root().join("docs/model.md")).unwrap();
    let model = model.split_whitespace().collect::<Vec<_>>().join(" ");
    let ending = format!("the post's cylinder ending {over:.1e} m before the guide's `z1`");
    println!("docs/model.md: {want:?}; {ending:?}");
    assert!(
        model.contains(&format!("\"{want}\"")) && model.contains(&ending),
        "docs/model.md quotes neither {want:?} nor {ending:?} as the binary prints them"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// A guide where the fitter fits a patch of its kind and the start check's
/// rule withholds it is told that none is kept, not that none is fitted
/// (rung AK.13b, AK.5's verifier's note 5): L5's part A carries its face
/// `top` (the annulus at z 0.197 about +z), whose fitted rectangles at
/// that plane `involve guides --kinds face` withholds; the guide moved 0.3
/// mm along its normal reads "no face is kept within".  The scene is one
/// body on the golden mesh, named by its path in the tree.
#[test]
fn a_guide_on_a_withheld_patch_says_none_is_kept() {
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "guides-hint-kept");
    let mesh = involve_testkit::repo_root().join("tests/golden/L5/meshes/A-t7e9579f9aaa6.stl");
    let golden = loads(
        &std::fs::read_to_string(
            involve_testkit::repo_root().join("tests/golden/L5/push/scene.json"),
        )
        .unwrap(),
    )
    .unwrap();
    let Some(Json::Array(bodies)) = golden.get("bodies") else {
        panic!("bodies")
    };
    let Some(Json::Array(guides)) = bodies[0].get("guides") else {
        panic!("A's guides")
    };
    let top = guides
        .iter()
        .find(|g| g.get("name").and_then(Json::as_str) == Some("top"))
        .unwrap();
    let (p, n) = (v3(top, "point").unwrap(), v3(top, "normal").unwrap());
    let moved = 3e-4;
    // the face's plane carries fitted faces, every one withheld
    let (code, out, err) = guides_at(&[&mesh.display().to_string(), "--kinds", "face", "--json"]);
    assert_eq!(code, 0, "{err}");
    let doc = loads(&out).unwrap();
    let on_plane = |list: &str| -> usize {
        let Some(Json::Array(v)) = doc.get(list) else {
            panic!("{list}: {out}")
        };
        v.iter()
            .map(|w| w.get("entry").unwrap_or(w))
            .filter(|e| {
                let (q, m) = (v3(e, "point").unwrap(), v3(e, "normal").unwrap());
                let h = (q[0] - p[0]) * n[0] + (q[1] - p[1]) * n[1] + (q[2] - p[2]) * n[2];
                h.abs() < 1e-6 && m[0] * n[0] + m[1] * n[1] + m[2] * n[2] > 1.0 - 1e-9
            })
            .count()
    };
    let (withheld, kept) = (on_plane("withheld"), on_plane("guides"));
    println!("on top's plane: {withheld} withheld, {kept} kept");
    assert!(withheld > 0 && kept == 0, "{out}");
    let scene = dir.join("scene.json");
    // version 19 (rung AN.6: `involve check` refuses an earlier version),
    // which refuses a scene of bodies alone: two slides far from the part
    // and a cord between them, as `scene_with` lays them
    std::fs::write(
        &scene,
        format!(
            "{{\"involve_scene\": 19, \"mesh_deflection\": {}, \"bodies\": [{{\"name\": \"A\", \
             \"kind\": \"fixed\", \"mesh\": {:?}, \"guides\": [{{\"kind\": \"face\", \"name\": \
             \"top\", \"point\": [{}, {}, {}], \"normal\": [{}, {}, {}], \"ref\": [1, 0, 0], \
             \"radius_in\": {}, \"radius_out\": {}}}]}}, \
             {{\"name\": \"S\", \"kind\": \"slide\", \"position\": [1, 0, 0], \"axis\": [0, 0, -1], \
             \"mass\": 0.1}}, \
             {{\"name\": \"T\", \"kind\": \"slide\", \"position\": [1.1, 0, 0], \"axis\": [0, 0, -1], \
             \"mass\": 0.1}}], \
             \"scenario\": {{\"duration\": 0.01, \"output_rate\": 100}}, \
             \"cords\": [{{\"name\": \"c\", \"EA\": 2000, \"diameter\": 0.001, \"nodes\": [\
             {{\"type\": \"end\", \"body\": \"S\", \"point\": [0, 0, 0]}}, \
             {{\"type\": \"end\", \"body\": \"T\", \"point\": [0, 0, 0]}}]}}]}}",
            f(&golden, "mesh_deflection", f64::NAN),
            mesh.display().to_string(),
            p[0] + moved * n[0],
            p[1] + moved * n[1],
            p[2] + moved * n[2],
            n[0],
            n[1],
            n[2],
            f(top, "radius_in", f64::NAN),
            f(top, "radius_out", f64::NAN),
        ),
    )
    .unwrap();
    let (code, _, err) = involve(&["check", &scene.display().to_string()]);
    assert_eq!(code, 2, "{err}");
    let line = err
        .lines()
        .find(|l| l.starts_with("guide `top` is "))
        .unwrap_or_else(|| panic!("the hint: {err}"));
    println!("{line}");
    assert!(
        line.contains(" m off its mesh; no face is kept within ")
            && line.ends_with(" m of it (the guide's own size)"),
        "{line}"
    );
    assert!(!err.contains("fitted within"), "{err}");
    let _ = std::fs::remove_dir_all(&dir);
}

fn f(g: &Json, k: &str, default: f64) -> f64 {
    g.get(k).and_then(Json::as_f64).unwrap_or(default)
}

fn v3(g: &Json, k: &str) -> Option<V3> {
    match g.get(k) {
        Some(Json::Array(v)) if v.len() == 3 => {
            Some([v[0].as_f64()?, v[1].as_f64()?, v[2].as_f64()?])
        }
        _ => None,
    }
}

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn scale(s: f64, a: V3) -> V3 {
    [s * a[0], s * a[1], s * a[2]]
}
fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn norm(a: V3) -> f64 {
    dot(a, a).sqrt()
}
fn unit(a: V3) -> V3 {
    scale(1.0 / norm(a), a)
}
/// `d` with its part along the unit `n` removed.
fn across(d: V3, n: V3) -> V3 {
    sub(d, scale(dot(d, n), n))
}

/// A guide's `ref`, or the format's default for its axis.
fn reference_of(g: &Json, axis: V3) -> V3 {
    v3(g, "ref").map_or_else(|| involve_geom::fit::default_ref(axis), unit)
}

/// The point at angle `a` round `axis` from `r` at distance `rho`.
fn round(axis: V3, r: V3, a: f64, rho: f64) -> V3 {
    scale(rho, add(scale(a.cos(), r), scale(a.sin(), cross(axis, r))))
}

/// An oracle guide's middle point (the middle of its ranges).
fn middle(g: &Json) -> Option<V3> {
    let kind = g.get("kind")?.as_str()?;
    let p = v3(g, "point")?;
    let mid = |k0: &str, k1: &str| f64::midpoint(f(g, k0, 0.0), f(g, k1, 0.0));
    Some(match kind {
        "face" => {
            let n = unit(v3(g, "normal")?);
            if g.get("u1").is_some() {
                let u = unit(v3(g, "u").unwrap_or([1.0, 0.0, 0.0]));
                let v = cross(n, u);
                add(p, add(scale(mid("u0", "u1"), u), scale(mid("v0", "v1"), v)))
            } else {
                let rho = mid("radius_in", "radius_out");
                add(p, round(n, reference_of(g, n), mid("a0", "a1"), rho))
            }
        }
        "cylinder" | "bore" => {
            let ax = unit(v3(g, "axis")?);
            add(
                add(p, scale(mid("z0", "z1"), ax)),
                round(
                    ax,
                    reference_of(g, ax),
                    mid("a0", "a1"),
                    f(g, "radius", 0.0),
                ),
            )
        }
        "rim" => {
            let ax = unit(v3(g, "axis")?);
            add(
                p,
                round(
                    ax,
                    reference_of(g, ax),
                    mid("a0", "a1"),
                    f(g, "radius", 0.0),
                ),
            )
        }
        "aperture" => {
            let n = unit(v3(g, "normal")?);
            let rho = mid("radius", "radius_out");
            add(p, scale(rho, involve_geom::fit::default_ref(n)))
        }
        "edge" => {
            let ax = unit(v3(g, "axis")?);
            let r = reference_of(g, ax);
            let (big, small) = (f(g, "radius_major", 0.0), f(g, "radius_minor", 0.0));
            let b = mid("b0", "b1");
            if big == 0.0 {
                add(add(p, scale(mid("z0", "z1"), ax)), round(ax, r, b, small))
            } else {
                let a = mid("a0", "a1");
                let out = round(ax, r, a, 1.0);
                add(
                    add(p, scale(big, out)),
                    scale(small, add(scale(b.cos(), out), scale(b.sin(), ax))),
                )
            }
        }
        _ => return None,
    })
}

/// Whether `x` lies on the printed guide `p` within `tol` (its ranges
/// as printed: a printed patch starts at 0 along its axis or side).
fn on(p: &Json, x: V3, tol: f64) -> bool {
    let (Some(kind), Some(o)) = (p.get("kind").and_then(Json::as_str), v3(p, "point")) else {
        return false;
    };
    let d = sub(x, o);
    let within = |z: f64, z1: f64| -tol <= z && z <= z1 + tol;
    match kind {
        "face" => {
            let Some(n) = v3(p, "normal").map(unit) else {
                return false;
            };
            if dot(d, n).abs() > tol {
                return false;
            }
            if let Some(u) = v3(p, "u").map(unit) {
                let v = cross(n, u);
                within(dot(d, u), f(p, "u1", 0.0)) && within(dot(d, v), f(p, "v1", 0.0))
            } else {
                let rho = norm(across(d, n));
                f(p, "radius_in", 0.0) - tol <= rho && rho <= f(p, "radius_out", 0.0) + tol
            }
        }
        "cylinder" | "bore" => {
            let Some(ax) = v3(p, "axis").map(unit) else {
                return false;
            };
            (norm(across(d, ax)) - f(p, "radius", 0.0)).abs() <= tol
                && within(dot(d, ax), f(p, "z1", 0.0))
        }
        "rim" => {
            let Some(ax) = v3(p, "axis").map(unit) else {
                return false;
            };
            dot(d, ax).abs() <= tol && (norm(across(d, ax)) - f(p, "radius", 0.0)).abs() <= tol
        }
        "aperture" => {
            let Some(n) = v3(p, "normal").map(unit) else {
                return false;
            };
            let rho = norm(across(d, n));
            dot(d, n).abs() <= tol
                && f(p, "radius", 0.0) - tol <= rho
                && rho <= f(p, "radius_out", 0.0) + tol
        }
        "edge" => {
            let Some(ax) = v3(p, "axis").map(unit) else {
                return false;
            };
            let (big, small) = (f(p, "radius_major", 0.0), f(p, "radius_minor", 0.0));
            let z = dot(d, ax);
            let rho = norm(across(d, ax));
            if big == 0.0 {
                (rho - small).abs() <= tol && within(z, f(p, "z1", 0.0))
            } else {
                ((rho - big).hypot(z) - small).abs() <= tol
            }
        }
        _ => false,
    }
}

/// Whether the printed `p` has the oracle `g`'s radii within `tol`.
fn same_size(g: &Json, p: &Json, tol: f64) -> bool {
    let close = |k: &str| (f(g, k, 0.0) - f(p, k, 0.0)).abs() <= tol;
    match g.get("kind").and_then(Json::as_str) {
        Some("cylinder" | "bore" | "rim" | "aperture") => close("radius"),
        Some("edge") => close("radius_major") && close("radius_minor"),
        Some("face") => {
            // the same side of the face
            matches!((v3(g, "normal"), v3(p, "normal")), (Some(a), Some(b)) if dot(a, b) > 0.0)
        }
        _ => true,
    }
}

/// An oracle: a reference scene's body's guides on its mesh.
struct Oracle {
    mesh: PathBuf,
    declared: f64,
    guides: Vec<Json>,
}

/// Every reference scene's bodies with guides and a mesh, one of each
/// (mesh content, guides).
fn oracles(root: &Path) -> Vec<Oracle> {
    fn walk(d: &Path, out: &mut Vec<PathBuf>) {
        let Ok(rd) = std::fs::read_dir(d) else { return };
        let mut es: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
        es.sort();
        for p in es {
            if p.is_dir() {
                walk(&p, out);
            } else if p.file_name().is_some_and(|n| n == "scene.json") {
                out.push(p);
            }
        }
    }
    let mut scenes = Vec::new();
    walk(root, &mut scenes);
    let mut seen: HashSet<(Vec<u8>, String)> = HashSet::new();
    let mut out = Vec::new();
    for sc in scenes {
        let Ok(doc) = loads(&std::fs::read_to_string(&sc).unwrap_or_default()) else {
            continue;
        };
        let declared = f(&doc, "mesh_deflection", 0.0);
        let Some(Json::Array(bodies)) = doc.get("bodies") else {
            continue;
        };
        for b in bodies {
            let (Some(Json::Array(guides)), Some(mesh)) =
                (b.get("guides"), b.get("mesh").and_then(Json::as_str))
            else {
                continue;
            };
            let path = sc.parent().unwrap().join(mesh);
            let Ok(bytes) = std::fs::read(&path) else {
                continue;
            };
            if guides.is_empty() || declared <= 0.0 {
                continue;
            }
            let key = (
                bytes,
                dumps(&Json::Array(guides.clone()), &DumpOptions::compact()),
            );
            if seen.insert(key) {
                out.push(Oracle {
                    mesh: path,
                    declared,
                    guides: guides.clone(),
                });
            }
        }
    }
    out
}

/// `involve guides MESH --json [--deflection D]`'s guides and deflection.
fn printed(mesh: &Path, given: Option<f64>) -> (Vec<Json>, f64) {
    let m = mesh.display().to_string();
    let d = given.map(|d| format!("{d:?}"));
    let mut args = vec!["guides", m.as_str(), "--json"];
    if let Some(d) = &d {
        args.extend(["--deflection", d.as_str()]);
    }
    let (code, out, err) = involve(&args);
    assert_eq!(code, 0, "{m}: {err}");
    let doc = loads(&out).unwrap();
    let guides = match doc.get("guides") {
        Some(Json::Array(v)) => v.clone(),
        _ => Vec::new(),
    };
    (guides, f(&doc, "mesh_deflection", 0.0))
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "the meshes fitted, each oracle matched, then the tables, in their order"
)]
fn the_reference_scenes_guides_recall_by_kind() {
    let Some(root) = involve_testkit::reference("the reference scenes' guides and meshes") else {
        return;
    };
    let all = oracles(&root);
    // each mesh fitted once a mode (inferred, and each declared deflection
    // given)
    let mut runs: Vec<(PathBuf, Option<f64>)> = Vec::new();
    for o in &all {
        for given in [None, Some(o.declared)] {
            if !runs.iter().any(|(m, g)| *m == o.mesh && *g == given) {
                runs.push((o.mesh.clone(), given));
            }
        }
    }
    let fitted = each_parallel(&runs, |(m, g)| printed(m, *g));
    let by_run: HashMap<(PathBuf, Option<u64>), (Vec<Json>, f64)> = runs
        .iter()
        .map(|(m, g)| (m.clone(), g.map(f64::to_bits)))
        .zip(fitted)
        .collect();
    // kind -> (oracles, found inferred, found given)
    let mut table: BTreeMap<String, [usize; 3]> = BTreeMap::new();
    let mut rows = String::new();
    for o in &all {
        let p_max = read_stl_valid(&std::fs::read(&o.mesh).unwrap())
            .unwrap()
            .vertices
            .iter()
            .map(|v| norm(*v))
            .fold(0.0, f64::max);
        let mut per: BTreeMap<String, [usize; 3]> = BTreeMap::new();
        for (mode, given) in [(1, None), (2, Some(o.declared.to_bits()))] {
            let (guides, dp) = &by_run[&(o.mesh.clone(), given)];
            let tol = 2.0 * o.declared.max(*dp) + VERTEX_ULPS * U32 * p_max;
            for g in &o.guides {
                let kind = g
                    .get("kind")
                    .and_then(Json::as_str)
                    .unwrap_or("?")
                    .to_string();
                if mode == 1 {
                    table.entry(kind.clone()).or_default()[0] += 1;
                    per.entry(kind.clone()).or_default()[0] += 1;
                }
                let found = middle(g).is_some_and(|x| {
                    guides.iter().any(|p| {
                        p.get("kind").and_then(Json::as_str) == Some(kind.as_str())
                            && same_size(g, p, tol)
                            && on(p, x, tol)
                    })
                });
                if found {
                    table.entry(kind.clone()).or_default()[mode] += 1;
                    per.entry(kind).or_default()[mode] += 1;
                }
            }
        }
        let rel = o
            .mesh
            .strip_prefix(&root)
            .unwrap_or(&o.mesh)
            .display()
            .to_string();
        let cells: Vec<String> = per
            .iter()
            .map(|(k, [n, a, b])| format!("{k} {a}/{b} of {n}"))
            .collect();
        let _ = writeln!(rows, "{rel:<70} {}", cells.join(", "));
    }
    println!(
        "recall of the reference scenes' guides ({} bodies' guides on {} meshes), found \
         inferred / with the scene's declared deflection given:\n{rows}",
        all.len(),
        all.iter().map(|o| &o.mesh).collect::<HashSet<_>>().len()
    );
    println!(
        "{:<10} {:>8} {:>18} {:>18}",
        "kind", "oracles", "found (inferred)", "found (given)"
    );
    let pct = |a: usize, n: usize| {
        #[expect(clippy::cast_precision_loss, reason = "counts far below 2^53")]
        let p = 100.0 * a as f64 / n as f64;
        p
    };
    let mut tot = [0; 3];
    for (k, [n, a, b]) in &table {
        println!(
            "{k:<10} {n:>8} {a:>10} ({:5.1} %) {b:>10} ({:5.1} %)",
            pct(*a, *n),
            pct(*b, *n)
        );
        tot = [tot[0] + n, tot[1] + a, tot[2] + b];
    }
    println!(
        "{:<10} {:>8} {:>10} ({:5.1} %) {:>10} ({:5.1} %)",
        "all",
        tot[0],
        tot[1],
        pct(tot[1], tot[0]),
        tot[2],
        pct(tot[2], tot[0])
    );
    assert!(tot[0] > 0, "no oracle guides under {}", root.display());
    // the recall measured at rung AK.4 (its record, .external's report:
    // 99 found inferred and 171 given of 1082), a floor so a fitter change
    // that loses guides fails here rather than going unseen; a change that
    // finds more raises it in its own record
    assert!(
        tot[1] >= RECALL_AK4[0] && tot[2] >= RECALL_AK4[1],
        "recall fell below rung AK.4's: {} inferred and {} given, against {RECALL_AK4:?}",
        tot[1],
        tot[2]
    );
}

/// The reference scenes' guides found at rung AK.4, inferred and with the
/// declared deflection given (the floor
/// `the_reference_scenes_guides_recall_by_kind` holds).
const RECALL_AK4: [usize; 2] = [99, 171];

// ---------------------------------------------------------------------
// A body's `shape` from the fitter, and the command's flags (rung AK.7)

/// `involve guides` with `args`, from the repository's root.
fn guides_at(args: &[&str]) -> (i32, String, String) {
    let mut a = vec!["guides"];
    a.extend_from_slice(args);
    involve(&a)
}

/// The pass line of rung AK.7 on the docs' own meshes: the manual's post
/// (step 8's prism of 256 sides, radius 0.015 m, 0.03 m long about y) is
/// one cylinder, the latch's frame one box, and its hook (a box with a
/// notch) none; under `--json` the document has `shape` only where there
/// is one, and text mode says it on stderr with stdout the guides alone.
/// A cube 0.5 m on a side at 1.5 times `LENGTH`'s bound (its float32
/// floor 2e-4 m, in bounds) is recognised but its centre is past `LENGTH`:
/// the shape is withheld, said so, and not printed.
#[test]
fn the_whole_mesh_is_offered_as_a_shape_only_where_it_is_one() {
    let root = involve_testkit::repo_root();
    let at = |rel: &str| root.join(rel).display().to_string();
    let doc = |path: &str| {
        let (code, out, err) = guides_at(&[path, "--json"]);
        assert_eq!(code, 0, "{path}: {err}");
        loads(&out).unwrap()
    };
    let the_post = doc(&at("docs/examples/8-mesh/post.stl"));
    let s = the_post.get("shape").expect("the post is one cylinder");
    println!("post: {}", dumps(s, &DumpOptions::compact()));
    let f = |k: &str| s.get(k).and_then(Json::as_f64).unwrap();
    // the post's numbers within its printed deflection (step 8: radius
    // 0.015, length 0.03 in float32, centred on the body's origin)
    let d = the_post
        .get("mesh_deflection")
        .and_then(Json::as_f64)
        .unwrap();
    assert_eq!(s.get("type").and_then(Json::as_str), Some("cylinder"));
    assert!((f("radius") - 0.015).abs() <= d, "{s:?}");
    assert!((f("length") - 0.03).abs() <= d, "{s:?}");
    let off = s.get("offset").unwrap();
    let p = vec3_of(off.get("position").unwrap());
    assert!(p.iter().all(|c| c.abs() <= d), "{p:?}");
    // its axis, the shape's z turned by the quaternion, is y
    let q: Vec<f64> = match off.get("quaternion") {
        Some(Json::Array(a)) => a.iter().filter_map(Json::as_f64).collect(),
        _ => Vec::new(),
    };
    let (x, y, z, w) = (q[0], q[1], q[2], q[3]);
    let axis = [
        2.0 * (x * z + w * y),
        2.0 * (y * z - w * x),
        1.0 - 2.0 * (x * x + y * y),
    ];
    assert!((axis[1].abs() - 1.0).abs() < 1e-12, "{axis:?}");
    let frame = doc(&at("docs/examples/17-latch/frame.stl"));
    let s = frame.get("shape").expect("the latch's frame is one box");
    println!("frame: {}", dumps(s, &DumpOptions::compact()));
    assert_eq!(s.get("type").and_then(Json::as_str), Some("box"));
    let hook = doc(&at("docs/examples/17-latch/hook.stl"));
    assert!(hook.get("shape").is_none(), "{hook:?}");
    // text mode: stderr says it, stdout is the guides' array alone
    let (code, out, err) = guides_at(&[&at("docs/examples/8-mesh/post.stl")]);
    assert_eq!(code, 0);
    assert!(
        loads(&out).is_ok_and(|j| matches!(j, Json::Array(_))),
        "{out}"
    );
    let line = err.lines().find(|l| l.starts_with("shape: ")).unwrap();
    println!("{line}");
    assert!(
        line.contains("one cylinder closed by two discs of its radius"),
        "{line}"
    );
    let (_, _, err) = guides_at(&[&at("docs/examples/17-latch/hook.stl")]);
    assert!(!err.contains("shape"), "{err}");
    // recognised, but past the format's bound on its centre: withheld
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "guides-shape-far");
    let far = 1.5 * involve_scene::validate::LENGTH.hi;
    let stl = dir.join("cube_far.stl");
    let pose = Pose {
        position: [far, 0.0, 0.0],
        quaternion: [0.0, 0.0, 0.0, 1.0],
    };
    let cube = Shape::Block {
        size: [0.5, 0.5, 0.5],
    };
    std::fs::write(&stl, generate(&cube, &pose).unwrap().stl()).unwrap();
    let stl = stl.display().to_string();
    let (code, out, err) = guides_at(&[&stl, "--json"]);
    assert_eq!(code, 0, "{err}");
    assert!(loads(&out).unwrap().get("shape").is_none(), "{out}");
    let line = err
        .lines()
        .find(|l| l.starts_with("shape withheld: "))
        .unwrap_or_else(|| panic!("no withheld shape said: {err}"));
    println!("{line}");
    assert!(line.contains("the scene format refuses it"), "{line}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A flag given twice is refused by name, 64 (AK.4's first verifier's
/// note, ruled for AK.7), not the last one taken.
#[test]
fn a_flag_given_twice_is_refused_by_name() {
    let post = involve_testkit::repo_root()
        .join("docs/examples/8-mesh/post.stl")
        .display()
        .to_string();
    for twice in [
        vec!["--deflection", "1e-3", "--deflection", "2e-3"],
        vec!["--json", "--json"],
        vec!["--kinds", "face", "--kinds", "edge"],
    ] {
        let mut args = vec![post.as_str()];
        args.extend_from_slice(&twice);
        let (code, out, err) = guides_at(&args);
        println!(
            "{twice:?}: exit {code}: {}",
            err.lines().next().unwrap_or("")
        );
        assert_eq!(code, 64, "{twice:?}: {err}");
        assert!(err.contains(&format!("{} given twice", twice[0])), "{err}");
        assert!(out.is_empty(), "{out}");
    }
}

/// An inferred deflection past the format's bound names the remedy that
/// fits its source (AK.4's first verifier's note, ruled for AK.7): a
/// coarse curve's sagitta (a 24-sided prism 2 m in radius near its origin:
/// `2 (1 - cos(pi / 24))` m, past `DEFLECTION`'s bound) is told a finer
/// chordal tolerance and `--deflection`, never to move the mesh, which
/// cannot help; the float32 floor (a 10 mm box at 1e5 m) is told to move
/// it nearer its origin, never a finer tolerance.
#[test]
fn an_unbounded_deflection_names_the_remedy_of_its_source() {
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "guides-unbounded");
    let far = 100.0 * involve_scene::validate::GUIDE.hi;
    let sagitta_of =
        |sides: u32, r: f64| r * (1.0 - (std::f64::consts::PI / f64::from(sides)).cos());
    assert!(sagitta_of(24, 2.0) > DEFLECTION.hi);
    let cases = [
        (
            "coarse",
            Shape::Prism {
                sides: 24,
                radius: 2.0,
                height: 0.1,
            },
            [0.0; 3],
            "finer chordal tolerance",
            "nearer its body's origin",
        ),
        (
            "far",
            Shape::Block {
                size: [0.01, 0.01, 0.01],
            },
            [far, far, far],
            "nearer its body's origin",
            "finer chordal tolerance",
        ),
    ];
    for (tag, shape, at, says, not) in cases {
        let pose = Pose {
            position: at,
            quaternion: [0.0, 0.0, 0.0, 1.0],
        };
        let stl = dir.join(format!("{tag}.stl"));
        std::fs::write(&stl, generate(&shape, &pose).unwrap().stl()).unwrap();
        let (code, out, err) = guides_at(&[&stl.display().to_string()]);
        println!("{tag}: exit {code}: {}", err.trim());
        assert_eq!(code, 65, "{tag}: {err}");
        assert!(out.is_empty());
        assert!(
            err.contains(says) && err.contains("--deflection D"),
            "{tag}: {err}"
        );
        assert!(!err.contains(not), "{tag}: {err}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// A withheld patch's reason names the patch by its kind and facet count,
/// never by the one-guide scene's path the judge read it in (AK.4's third
/// verifier's note 5: `guides[0](edge-11)` repeated across withheld lines
/// and equalled a printed guide's name; AK.7 named it `withheld-K`, rung
/// AK.13b drops the provisional name): on a box from 999 to 1001 m some
/// patches are withheld by the format's bound on a guide's numbers, whose
/// refusal gives the field, and others print.  No withheld reason, in the
/// document or on stderr, contains a printed guide's name; each entry is
/// still the document's `withheld-K`.
#[test]
fn a_withheld_patchs_reason_names_it_by_kind_and_facets() {
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "guides-withheld-name");
    let pose = Pose {
        position: [0.0, 0.0, involve_scene::validate::GUIDE.hi - 1.0],
        quaternion: [0.0, 0.0, 0.0, 1.0],
    };
    let shape = Shape::Prism {
        sides: 4,
        radius: 0.007,
        height: 2.0,
    };
    let stl = dir.join("box_999_to_1001.stl");
    std::fs::write(&stl, generate(&shape, &pose).unwrap().stl()).unwrap();
    let path = stl.display().to_string();
    let (code, out, err) = guides_at(&[&path, "--json"]);
    assert_eq!(code, 0, "{err}");
    let doc = loads(&out).unwrap();
    let Some(Json::Array(withheld)) = doc.get("withheld") else {
        panic!("{out}")
    };
    let Some(Json::Array(printed)) = doc.get("guides") else {
        panic!("{out}")
    };
    let printed_names: Vec<&str> = printed
        .iter()
        .filter_map(|g| g.get("name").and_then(Json::as_str))
        .collect();
    assert!(!printed_names.is_empty() && !withheld.is_empty(), "{out}");
    let (_, _, text_err) = guides_at(&[&path]);
    let lines: Vec<&str> = text_err
        .lines()
        .filter(|l| l.starts_with("withheld: "))
        .collect();
    assert_eq!(lines.len(), withheld.len(), "{text_err}");
    let mut fields = 0;
    for (k, w) in withheld.iter().enumerate() {
        let why = w.get("why").and_then(Json::as_str).unwrap_or_default();
        let own = format!("withheld-{}", k + 1);
        assert_eq!(
            w.get("entry")
                .and_then(|e| e.get("name"))
                .and_then(Json::as_str),
            Some(own.as_str())
        );
        let kind = w.get("kind").and_then(Json::as_str).unwrap_or_default();
        let count = match (
            w.get("facets").and_then(Json::as_f64),
            w.get("edges").and_then(Json::as_f64),
        ) {
            (Some(1.0), _) => "1 facet".to_string(),
            (Some(n), _) => format!("{n} facets"),
            (_, Some(1.0)) => "1 edge".to_string(),
            (_, Some(n)) => format!("{n} edges"),
            _ => panic!("no count: {w:?}"),
        };
        println!("{own}: {why}");
        assert!(!why.contains("guides[0]") && !why.contains(&own), "{why}");
        for n in &printed_names {
            assert!(!why.contains(n), "{n} in {why}");
            assert!(!lines[k].contains(n), "{n} in {}", lines[k]);
        }
        if why.starts_with("the scene format refuses it: ") {
            let said = format!("the {kind} of {count}, its ");
            assert!(why.contains(&said), "{said} not in {why}");
            fields += 1;
        }
        assert!(lines[k].ends_with(why), "{} against {why}", lines[k]);
    }
    assert!(fields > 0, "no withheld reason gives a field: {out}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A helix's printed `phase` is in `[0, 2 pi)` and reads 0, not 2 pi, for
/// a coil swept from phase 0 (AK.6's verifier's minor note 3: a coil of
/// one turn in 13 stations printed 6.2831853): a phase within the vertex
/// tolerance's angle (`tol / |k|`) of a whole turn is the turn's start.
#[test]
fn a_helix_swept_from_phase_zero_prints_phase_zero() {
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "guides-phase-zero");
    let mut seen = 0;
    for (stations, hand) in [(13, 1.0), (13, -1.0), (16, 1.0), (24, -1.0)] {
        let coil = Shape::DrumGroove {
            radius: 0.01,
            groove_radius: 0.0005,
            extent: 0.9,
            pitch: 0.002,
            hand,
            phase: 0.0,
            turns: 1,
            stations,
            segments: 4,
            radius_in: 0.006,
            width: 0.0016,
        };
        let stl = dir.join(format!("coil_{stations}_{hand}.stl"));
        std::fs::write(&stl, generate(&coil, &Pose::IDENTITY).unwrap().stl()).unwrap();
        let (code, out, err) =
            guides_at(&[&stl.display().to_string(), "--kinds", "helix", "--json"]);
        assert_eq!(code, 0, "{err}");
        let doc = loads(&out).unwrap();
        let Some(Json::Array(g)) = doc.get("guides") else {
            panic!("{out}")
        };
        for h in g {
            let phase = h.get("phase").and_then(Json::as_f64).unwrap_or(0.0);
            println!("{stations} stations, hand {hand}: phase {phase:?}");
            assert!(
                (0.0..std::f64::consts::TAU).contains(&phase),
                "phase {phase} not in [0, 2 pi)"
            );
            // a coil swept from 0 starts at 0, not a hair either side
            assert!(phase.to_bits() == 0, "phase {phase:?}, not 0");
            seen += 1;
        }
    }
    assert!(seen > 0, "no helix fitted on the coils");
    let _ = std::fs::remove_dir_all(&dir);
}

/// An open mesh is offered no shape (AK.7 attempt 2's verifier's defect):
/// a box 0.03 x 0.02 x 0.01 m missing any one of its twelve triangles,
/// and a 64-sided prism (the ladder's cylinder) missing one side facet or
/// the two of one quad, each gives no `shape` key under `--json` and no
/// shape line on stderr, though every facet left is in a patch whose
/// numbers name the whole solid (a lone triangle's least rectangle is its
/// whole face).  The closed meshes they were cut from are offered theirs.
#[test]
fn an_open_mesh_is_offered_no_shape() {
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "guides-shape-open");
    let pose = Pose {
        position: [0.0; 3],
        quaternion: [0.0, 0.0, 0.0, 1.0],
    };
    let offered = |tag: &str, mesh: &involve_testkit::meshgen::GenMesh| {
        let stl = dir.join(format!("{tag}.stl"));
        std::fs::write(&stl, mesh.stl()).unwrap();
        let stl = stl.display().to_string();
        let (code, out, err) = guides_at(&[&stl, "--json"]);
        assert_eq!(code, 0, "{tag}: {err}");
        let kind = loads(&out)
            .unwrap()
            .get("shape")
            .and_then(|s| s.get("type").and_then(Json::as_str).map(str::to_string));
        let (code, _, err) = guides_at(&[&stl]);
        assert_eq!(code, 0, "{tag}: {err}");
        let said = err.lines().any(|l| l.starts_with("shape"));
        assert_eq!(
            said,
            kind.is_some(),
            "{tag}: stderr and --json differ: {err}"
        );
        kind
    };
    let block = generate(
        &Shape::Block {
            size: [0.03, 0.02, 0.01],
        },
        &pose,
    )
    .unwrap();
    assert_eq!(offered("box", &block).as_deref(), Some("box"));
    for k in 0..block.faces.len() {
        let mut open = block.clone();
        open.faces.remove(k);
        open.surface_of.remove(k);
        let got = offered(&format!("box-without-{k}"), &open);
        println!("box without facet {k}: shape {got:?}");
        assert_eq!(got, None, "a box missing facet {k}");
    }
    let prism = generate(
        &Shape::Prism {
            sides: 64,
            radius: 0.01,
            height: 0.02,
        },
        &pose,
    )
    .unwrap();
    assert_eq!(offered("cylinder", &prism).as_deref(), Some("cylinder"));
    // the side's facets: those whose normal has no z (the caps' are +-z)
    let side: Vec<usize> = (0..prism.faces.len())
        .filter(|&k| {
            let [a, b, c] = prism.faces[k].map(|i| prism.vertices[i as usize]);
            let (u, v) = (sub(b, a), sub(c, a));
            unit(cross(u, v))[2].abs() < 1e-9
        })
        .collect();
    assert_eq!(side.len(), 2 * 64);
    // one quad's two triangles share an edge
    let (q0, q1) = (side[0], side[1]);
    let shared = prism.faces[q0]
        .iter()
        .filter(|i| prism.faces[q1].contains(i))
        .count();
    assert_eq!(shared, 2, "facets {q0} and {q1} are not one quad");
    for (tag, gone) in [("one", vec![q0]), ("quad", vec![q1, q0])] {
        let mut open = prism.clone();
        for k in gone {
            open.faces.remove(k);
            open.surface_of.remove(k);
        }
        let got = offered(&format!("cylinder-without-{tag}"), &open);
        println!("cylinder without {tag} side facet(s): shape {got:?}");
        assert_eq!(got, None, "a cylinder missing {tag}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Rung AM.15 (GitHub #44's item 5, triage 0050): a rectangle `involve guides` prints is
/// written from a corner, its `u0` and `v0` zero, so its `point` is that corner and not its
/// centre, as `docs/cli.md` (the help) and the format's `guide_a` row say.  On a box (the
/// design fixture `law/closed_beside`'s gate, its six faces whole rectangles) each printed
/// rectangle's `point` and its far corner, `point + u1 u + v1 (normal x u)`, are vertices of
/// the box.
#[test]
fn a_printed_rectangles_point_is_its_corner() {
    let mesh = involve_testkit::repo_root().join("tests/design/law/closed_beside/meshes/gate.stl");
    let (code, out, err) = involve(&["guides", mesh.to_str().unwrap()]);
    assert_eq!(code, 0, "{err}");
    let doc = loads(&out).unwrap();
    let Json::Array(entries) = doc else {
        panic!("not an array: {out}")
    };
    let (lo, hi) = ([-0.002, -0.002, 0.0], [0.051, 0.002, 0.004]);
    let vertex = |p: V3| {
        (0..3).all(|k| {
            let tol = 1e-6;
            (p[k] - lo[k]).abs() <= tol || (p[k] - hi[k]).abs() <= tol
        })
    };
    let mut faces = 0;
    for g in &entries {
        if g.get("kind").and_then(Json::as_str) != Some("face") || g.get("u1").is_none() {
            continue;
        }
        assert_eq!(
            (f(g, "u0", f64::NAN), f(g, "v0", f64::NAN)),
            (0.0, 0.0),
            "{g:?}"
        );
        let p = v3(g, "point").unwrap();
        let n = unit(v3(g, "normal").unwrap());
        let u = unit(v3(g, "u").unwrap());
        let far = add(
            p,
            add(
                scale(f(g, "u1", 0.0), u),
                scale(f(g, "v1", 0.0), cross(n, u)),
            ),
        );
        assert!(vertex(p) && vertex(far), "{g:?}: {p:?} and {far:?}");
        faces += 1;
    }
    assert_eq!(faces, 6, "{out}");
}
