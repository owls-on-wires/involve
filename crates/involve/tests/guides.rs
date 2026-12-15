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
const MESH_FOLDERS: [&str; 5] = [
    "docs/examples",
    "tests/golden",
    "tests/smoke",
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
/// (a JSON number's text) beside the mesh `stl` writes.
fn scene_with(stl: &Path, guides: &str, deflection: &str) -> String {
    format!(
        "{{\"involve_scene\": 3, \"mesh_deflection\": {deflection},\n\
         \"bodies\": [\n\
         {{\"name\": \"Part\", \"kind\": \"fixed\", \"mesh\": {},\n\
         \"guides\": {guides}}},\n\
         {{\"name\": \"A\", \"kind\": \"slide\", \"position\": [1, 0, 0], \"axis\": [0, 0, -1], \"mass\": 0.1}},\n\
         {{\"name\": \"B\", \"kind\": \"slide\", \"position\": [1.1, 0, 0], \"axis\": [0, 0, -1], \"mass\": 0.1}}],\n\
         \"scenario\": {{\"duration\": 0.01, \"output_rate\": 100}},\n\
         \"solver\": {{\"mode\": \"tendon\"}},\n\
         \"tendons\": {{\"cables\": [{{\"name\": \"c\", \"EA\": 2000, \"diameter\": 0.001,\n\
         \"nodes\": [{{\"type\": \"end\", \"body\": \"A\", \"point\": [0, 0, 0]}},\n\
         {{\"type\": \"end\", \"body\": \"B\", \"point\": [0, 0, 0]}}]}}]}}}}\n",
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
                    "{rel}: {} printed, {} withheld, {} unfitted, mesh_deflection {}: check exit 0",
                    t.printed,
                    t.withheld,
                    t.unfitted,
                    t.doc
                        .get("mesh_deflection")
                        .map(Json::brief)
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
// Recall of the reference scenes' guides (the full tier)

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
