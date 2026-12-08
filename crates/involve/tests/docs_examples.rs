//! `docs/building-scenes.md` and its examples (rung D.4 of 1.2.1), in
//! the fast tier.  Every folder `docs/examples/<n>-<name>/` holds a
//! `scene.json` (and the meshes it names) and a `claims.json`; for each:
//!
//! - `involve check --json` passes it with no REFUSE finding, and its WARN
//!   and NOTED findings (`class:region`) are exactly the ones `claims.json`
//!   lists (the page says each);
//! - `involve run` writes its four files, and its events are the ones
//!   `claims.json` lists;
//! - each claim holds from the outputs: `of` is read from `tendon.npz` and
//!   `trajectory.npz` (below) and is `expect` within `tol`, both written in
//!   `claims.json` as the page writes them;
//! - each variant (the scene edited by text replacements, each a pair of
//!   the text and its replacement, or none) gives the exit status and the
//!   words `claims.json` says, and its own events and claims, if any, are
//!   read from the outputs of its first command that writes them (`OUT`);
//! - the page holds each claim's and variant's `says` word for word, with
//!   the claim's `expect` and `tol` in it, and every scene it quotes in a
//!   ```` ```json ```` block under a line naming its file is that file, byte
//!   for byte, and every example's scene is quoted whole.
//!
//! The quantities a claim reads, `ARRAY[NAME]@FRAME`: `tendon.npz`'s arrays
//! by the names its `meta` gives their columns (`tension[cord:0]`,
//! `q[Weight]`, `stop_force[Frame.pad|Lever.tip]`, `friction[Block|]`,
//! and in a run with a spring `spring_force[return]`, `spring_length[return]`);
//! `trajectory.npz`'s `angle[BODY]` and `motor_torque[BODY]`, `X`, `V`,
//! `W`, `Q` as `X[BODY.x]`, and the cords' points `x[CORD:K.y]` (the K-th
//! point of that cord).  FRAME is `first`, `last` or `t=SECONDS` (a frame's
//! time); `max(ARRAY[NAME])` and `min(...)` are over every frame, and
//! `max(ARRAY[NAME] from SECONDS)` over the frames from that time on.  In a
//! run with a twisted segment (rung J.8, 1.9.0) `twist_angle[CORD:K]` and
//! `twist_length[CORD:K]` too, and three reads of a time: `at_min(ARRAY[NAME])`,
//! the time of the column's least, at the vertex of the parabola through the
//! least frame and its two neighbours; `first_below(ARRAY[NAME], X)` and
//! `last_below(ARRAY[NAME], X)`, the times where the column first falls under X
//! and last comes back over it, each linear between the two frames either side
//! (a slack window's edges, read between frames, not at them).  In a run
//! with a runner (rung K.9, 1.10.0) `runner_z[CORD:K:BODY:GUIDE]`,
//! `runner_friction[...]` and `runner_normal[...]`, named by `meta.runners`.
//! In a run with a coupling (rung U.8, 1.12.0) `coupling_force[NAME]`,
//! `coupling_d[NAME]` and `coupling_loss[NAME]`, named by `meta.couplings`.
//! In a run with a pin or a slot (rung W.8, 1.13.0) `pin_force[NAME.x]` (`.y`,
//! `.z`: the force on its `body_a`, in the world) and `pin_force[NAME]`, that
//! force's size, the root of the sum of its three components' squares (a
//! loop's peak reaction is a size, and the grammar has no root); a pin's
//! `pin_reaction[NAME:0]` and `pin_reaction[NAME:1]` (along its two normals)
//! and a slot's `slot_reaction[NAME]`, every name read from `meta.pins` and
//! `meta.slots`, whose entries are objects (`{name, normals}`).
//! In a run with a screw (rung X.8, 1.14.0) `screw_turn[BODY]` and
//! `screw_torque[BODY]`, named by `meta.screws`, and with a joint spring
//! `joint_spring_moment[NAME]` and `joint_spring_q[NAME]`, named by
//! `meta.joint_springs`.
//! In a run with a force law (rung AD.8, 1.20.0) `force_law_force[NAME]`
//! (N, positive a pull) and `force_law_length[NAME]` (m, a magnet's gap),
//! every name read from `meta.forces`, whose entries are objects
//! (`{name, kind}`).
//! In a run with a contact (rung Y.9, 1.15.0) `contact_normal[NAME]` and
//! `contact_gap[NAME]`, `contact_friction[NAME.x]` (`.y`, `.z`: the friction
//! on its `body_a`, in the world) and `contact_friction[NAME]`, that
//! vector's size, and `contact_point[NAME.x]` (`.y`, `.z`), every name read
//! from `meta.contacts`; and a read of a column at a time,
//! `at(ARRAY[NAME], SECONDS)`, linear between the frames either side (a
//! motor's torque where another column crosses a value, the time any of the
//! reads above gives).
//! In a run with a law (rung Z.8, 1.16.0) `law_force[NAME]`,
//! `law_reaction[NAME]`, `law_gap[NAME]`, `law_opens[NAME]` and
//! `law_closes[NAME]`, and `law_friction[NAME]` where one of its laws has
//! friction, every name read from `meta.laws`.
//! In a run with a chained body or a joint's pin (rung AA.8, 1.17.0)
//! `reaction_force[BODY.x]` (`.y`, `.z`: what its parent or the world
//! exerts on the body through its joint, in the world) and
//! `reaction_force[BODY]`, that force's size, and `reaction_moment[...]`
//! alike, every name read from `meta.reactions`.
//! In a run with a joint of more than one coordinate (rung AC.10, 1.19.0)
//! `q`, `v` and `drive` by each coordinate's name in `meta.coords` too,
//! `q[Gimbal:a]` (`meta.dofs` repeats the body's name once a coordinate);
//! and in every run `tilt[BODY]`, the angle between the body's z axis and
//! the world's from its `Q` (rad), `2 asin(sqrt(x^2 + y^2))`.
//! These combine with numbers, `+ - * /`, brackets and `sqrt(...)` (rung
//! Z.8: a speed read from a force that goes as its square, the cam's
//! lift-off speed).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::float_cmp,
    reason = "a test crate: a failed test is a panic, and the guard's numbers are exact"
)]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use involve_scene::json::{Json, loads};
use involve_viewer::npz::Npz;

const BIN: &str = env!("CARGO_BIN_EXE_involve");

fn root() -> PathBuf {
    involve_testkit::repo_root()
}

fn examples_dir() -> PathBuf {
    root().join("docs/examples")
}

fn page() -> String {
    std::fs::read_to_string(root().join("docs/building-scenes.md")).unwrap()
}

/// The examples' folders, in their order (`1-hang`, `2-incline`, ...).
fn examples() -> Vec<String> {
    let mut out: Vec<(u32, String)> = std::fs::read_dir(examples_dir())
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .map(|n| {
            let k = n
                .split_once('-')
                .and_then(|(k, _)| k.parse().ok())
                .unwrap_or_else(|| panic!("docs/examples/{n}: a folder is named <n>-<name>"));
            (k, n)
        })
        .collect();
    out.sort();
    let ks: Vec<u32> = out.iter().map(|(k, _)| *k).collect();
    let want: Vec<u32> = (1..=u32::try_from(ks.len()).unwrap()).collect();
    assert_eq!(
        ks, want,
        "docs/examples/: the steps are numbered 1, 2, ... once each"
    );
    out.into_iter().map(|(_, n)| n).collect()
}

fn run(args: &[&dyn AsRef<std::ffi::OsStr>]) -> Output {
    let mut c = Command::new(BIN);
    c.env("INVOLVE_NO_BROWSER", "1");
    for a in args {
        c.arg(a);
    }
    c.output().expect("the binary runs")
}

fn text(o: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

fn strings(v: Option<&Json>) -> Vec<String> {
    match v {
        Some(Json::Array(xs)) => xs.iter().map(|x| x.as_str().unwrap().to_string()).collect(),
        None => Vec::new(),
        Some(other) => panic!("expected a list of strings, found {}", other.brief()),
    }
}

/// A number as `claims.json` writes it (a string, as the page does).
fn number(c: &Json, key: &str) -> (String, f64) {
    let s = c
        .get(key)
        .and_then(Json::as_str)
        .unwrap_or_else(|| panic!("a claim's {key} is a string: {}", c.brief()))
        .to_string();
    let x = s.parse().unwrap_or_else(|e| panic!("{key} {s:?}: {e}"));
    (s, x)
}

/// A run's outputs: every array of both files by name (as f64, its shape),
/// and the column names their metas give; `alias`, a second name for an
/// array's columns (rung AC.10: `q`, `v` and `drive` by `meta.coords`, in a
/// run that writes it), read where the first names none.
struct Outputs {
    arrays: BTreeMap<String, (Vec<usize>, Vec<f64>)>,
    columns: BTreeMap<String, Vec<String>>,
    alias: BTreeMap<String, Vec<String>>,
    t: Vec<f64>,
}

/// The arrays a body of more than one coordinate shares with every body,
/// a column a coordinate, named by `meta.coords` (`Gimbal:a`) beside
/// `meta.dofs`, which repeats the body's name once a coordinate (rung
/// AC.7's layout; rung AC.10, the gimbal's claims).
const COORD_ARRAYS: [&str; 3] = ["q", "v", "drive"];

/// `q`, `v` and `drive` by `meta.coords` (rung AC.10), in a run that writes
/// it; none otherwise.
fn coord_alias(meta: &Json) -> BTreeMap<String, Vec<String>> {
    let mut alias = BTreeMap::new();
    if meta.get("coords").is_some() {
        for a in COORD_ARRAYS {
            alias.insert(a.to_string(), names(meta, "coords"));
        }
    }
    alias
}

/// Each body's tilt, a frame each, from `Q` (rung AC.10), as the array
/// `tilt` with a column a body.
fn tilts(
    arrays: &mut BTreeMap<String, (Vec<usize>, Vec<f64>)>,
    columns: &mut BTreeMap<String, Vec<String>>,
    bodies: &[String],
) {
    let (shape, q) = &arrays["Q"];
    let tilt: Vec<f64> = q.chunks(4).map(tilt_of).collect();
    let shape = shape[..2].to_vec();
    arrays.insert("tilt".into(), (shape, tilt));
    columns.insert("tilt".into(), bodies.to_vec());
}

/// A body's tilt (rad) from its orientation quaternion (x, y, z, w): the
/// angle between its frame's z axis and the world's, `2 asin(sqrt(x^2 +
/// y^2))`, since the z axis' z component is `1 - 2 (x^2 + y^2)` (rung
/// AC.10: the gimbal's level camera).
fn tilt_of(q: &[f64]) -> f64 {
    2.0 * (q[0] * q[0] + q[1] * q[1]).sqrt().min(1.0).asin()
}

/// `tendon.npz`'s arrays and the meta list that names their columns.
const TENDON_COLUMNS: [(&str, &str); 14] = [
    ("q", "dofs"),
    ("v", "dofs"),
    ("drive", "dofs"),
    ("tension", "segments"),
    ("length", "segments"),
    ("rest", "segments"),
    ("theta", "nodes"),
    ("s", "inner_nodes"),
    ("slide", "inner_nodes"),
    ("wound", "drums"),
    ("stop_gap", "stops"),
    ("stop_force", "stops"),
    ("friction", "friction"),
    ("energy", "energy"),
];

/// `tendon.npz`'s springs' arrays (rung E.3, 1.6.0), written only by a run
/// with a spring, and the meta list that names their columns.
const SPRING_COLUMNS: [(&str, &str); 2] =
    [("spring_force", "springs"), ("spring_length", "springs")];

/// `tendon.npz`'s force laws' arrays (rung AD.4, 1.20.0), written only by a
/// run with a force law (`tendons.forces[]`), and the meta list that names
/// their columns, each entry its `name` and `kind` (rung AD.8: the example 22
/// reads them).
const FORCE_COLUMNS: [(&str, &str); 2] = [
    ("force_law_force", "forces"),
    ("force_law_length", "forces"),
];

/// `tendon.npz`'s twisted segments' arrays (rung J.4, 1.9.0), written only by
/// a run with a twisted segment, and the meta list that names their columns
/// (rung J.8: the examples 11 and 12 read them).
const TWIST_COLUMNS: [(&str, &str); 2] = [("twist_angle", "twists"), ("twist_length", "twists")];

/// `tendon.npz`'s runners' arrays (rung K.6, 1.10.0), written only by a run
/// with a runner, and the meta list that names their columns (rung K.9: the
/// example 13 reads them).
const RUNNER_COLUMNS: [(&str, &str); 3] = [
    ("runner_z", "runners"),
    ("runner_friction", "runners"),
    ("runner_normal", "runners"),
];

/// `tendon.npz`'s couplings' arrays (rung U.5, 1.12.0), written only by a
/// run with a coupling, and the meta list that names their columns (rung
/// U.8: the example 14 reads them).
const COUPLING_COLUMNS: [(&str, &str); 3] = [
    ("coupling_force", "couplings"),
    ("coupling_d", "couplings"),
    ("coupling_loss", "couplings"),
];

/// `tendon.npz`'s screws' and joint springs' arrays (rung X.5, 1.14.0), each
/// pair written only by a run with a screw or a joint spring, and the meta
/// list that names their columns (rung X.8: the example 16 reads them).
const SCREW_COLUMNS: [(&str, &str); 4] = [
    ("screw_turn", "screws"),
    ("screw_torque", "screws"),
    ("joint_spring_moment", "joint_springs"),
    ("joint_spring_q", "joint_springs"),
];

/// `tendon.npz`'s laws' arrays (rung Z.4, 1.16.0), written only by a run
/// with a law (`law_friction` only where one of its laws has friction), and
/// the meta list that names their columns (rung Z.8: the example 18 reads
/// them).
const LAW_COLUMNS: [(&str, &str); 6] = [
    ("law_force", "laws"),
    ("law_reaction", "laws"),
    ("law_gap", "laws"),
    ("law_opens", "laws"),
    ("law_closes", "laws"),
    ("law_friction", "laws"),
];

/// The laws' arrays ([`LAW_COLUMNS`]), read only in a run whose meta names
/// a law: every one but `law_friction` is there, and none is in a run
/// without one.
fn laws(
    z: &mut Npz,
    meta: &Json,
    arrays: &mut BTreeMap<String, (Vec<usize>, Vec<f64>)>,
    columns: &mut BTreeMap<String, Vec<String>>,
) {
    let named = meta.get("laws").is_some();
    for (a, key) in LAW_COLUMNS {
        let Ok(arr) = z.array(a) else {
            assert!(
                !named || a == "law_friction",
                "tendon.npz names laws and has no {a}"
            );
            continue;
        };
        assert!(named, "tendon.npz has {a} and its meta names no laws");
        arrays.insert(a.to_string(), (arr.shape.clone(), arr.to_f64().unwrap()));
        columns.insert(a.to_string(), names(meta, key));
    }
}

/// `tendon.npz`'s contacts' arrays (rung Y.6, 1.15.0), written only by a run
/// with a contact, and read only in a run whose meta names one (rung Y.9:
/// the example 17 reads them): `contact_normal` and `contact_gap` (F x
/// contacts) as `NAME`, `contact_friction` (F x contacts x 3) as `NAME.x`,
/// `.y`, `.z` with each one's size `NAME` after them, as `pin_force`'s, and
/// `contact_point` (F x contacts x 3) as `NAME.x`, `.y`, `.z`.
fn contacts(
    z: &mut Npz,
    meta: &Json,
    arrays: &mut BTreeMap<String, (Vec<usize>, Vec<f64>)>,
    columns: &mut BTreeMap<String, Vec<String>>,
) {
    let named = meta.get("contacts").is_some();
    let list = names(meta, "contacts");
    for a in [
        "contact_normal",
        "contact_gap",
        "contact_friction",
        "contact_point",
    ] {
        let Ok(arr) = z.array(a) else {
            assert!(!named, "tendon.npz names contacts and has no {a}");
            continue;
        };
        assert!(named, "tendon.npz has {a} and its meta names no contacts");
        let data = arr.to_f64().unwrap();
        let frames = arr.shape[0];
        let per = arr.shape.iter().skip(2).product::<usize>();
        assert_eq!(
            arr.shape.get(1).copied().unwrap_or(0),
            list.len(),
            "{a} has a column a contact"
        );
        if per == 1 {
            arrays.insert(a.to_string(), (arr.shape.clone(), data));
            columns.insert(a.to_string(), list.clone());
            continue;
        }
        assert_eq!(per, 3, "{a} is F x contacts x 3");
        let mut cols: Vec<String> = list
            .iter()
            .flat_map(|n| ["x", "y", "z"].map(|c| format!("{n}.{c}")))
            .collect();
        let width = 3 * list.len();
        if a == "contact_friction" {
            // each frame's components, then each contact's size
            let mut wide = Vec::with_capacity(frames * 4 * list.len());
            for row in data.chunks(width) {
                wide.extend_from_slice(row);
                wide.extend(
                    row.chunks(3)
                        .map(|f| f.iter().map(|x| x * x).sum::<f64>().sqrt()),
                );
            }
            cols.extend(list.iter().cloned());
            arrays.insert(a.to_string(), (vec![frames, 4 * list.len()], wide));
        } else {
            arrays.insert(a.to_string(), (vec![frames, width], data));
        }
        columns.insert(a.to_string(), cols);
    }
}

/// `tendon.npz`'s joints' reactions (rung AA.3, 1.17.0), written only by a
/// run whose scene has a chained body or a joint's pin (the owner's ruling
/// 5 (a)), and read only in a run whose meta names them (rung AA.8: the
/// example 19 reads them): `reaction_force` (N) and `reaction_moment` (N m),
/// each F x bodies x 3, what the parent (or the world) exerts on each body
/// through its joint, in the world, by the body names `meta.reactions`
/// gives, as `BODY.x`, `.y`, `.z` with each body's size `BODY` after them,
/// as `contact_friction`'s: a hinge whose axis is across every force on the
/// chain carries all of it across its pin, so the size is its pin's load.
fn reactions(
    z: &mut Npz,
    meta: &Json,
    arrays: &mut BTreeMap<String, (Vec<usize>, Vec<f64>)>,
    columns: &mut BTreeMap<String, Vec<String>>,
) {
    let named = meta.get("reactions").is_some();
    let list = names(meta, "reactions");
    for a in ["reaction_force", "reaction_moment"] {
        let Ok(arr) = z.array(a) else {
            assert!(!named, "tendon.npz names reactions and has no {a}");
            continue;
        };
        assert!(named, "tendon.npz has {a} and its meta names no reactions");
        assert_eq!(
            arr.shape.get(1..),
            Some(&[list.len(), 3][..]),
            "{a} is F x bodies x 3, a body each name of meta.reactions"
        );
        let data = arr.to_f64().unwrap();
        let frames = arr.shape[0];
        let width = 3 * list.len();
        // each frame's components, then each body's size
        let mut wide = Vec::with_capacity(frames * 4 * list.len());
        for row in data.chunks(width) {
            wide.extend_from_slice(row);
            wide.extend(
                row.chunks(3)
                    .map(|f| f.iter().map(|x| x * x).sum::<f64>().sqrt()),
            );
        }
        let mut cols: Vec<String> = list
            .iter()
            .flat_map(|n| ["x", "y", "z"].map(|c| format!("{n}.{c}")))
            .collect();
        cols.extend(list.iter().cloned());
        arrays.insert(a.to_string(), (vec![frames, 4 * list.len()], wide));
        columns.insert(a.to_string(), cols);
    }
}

/// The names of `meta`'s loop list `key` (`pins` or `slots`), whose entries
/// are objects `{name, normals}` (rung W.4), not strings.
fn loop_names(meta: &Json, key: &str) -> Vec<String> {
    match meta.get(key) {
        Some(Json::Array(xs)) => xs
            .iter()
            .map(|x| {
                x.get("name")
                    .and_then(Json::as_str)
                    .unwrap_or_else(|| panic!("meta.{key}: an entry with no name"))
                    .to_string()
            })
            .collect(),
        None => Vec::new(),
        Some(other) => panic!("meta.{key} is a list, found {}", other.brief()),
    }
}

/// `tendon.npz`'s loop arrays (rung W.8, 1.13.0), read only in a run whose
/// meta names a pin or a slot, every one or none (`docs/outputs.md`):
/// `pin_force` (F x 3 loops, the pins then the slots) as `NAME.x`, `.y`,
/// `.z`, with each loop's size `NAME` after them, `pin_reaction` (F x 2
/// pins) as `NAME:0`, `NAME:1`, and `slot_reaction` (F x slots) as `NAME`.
fn loops(
    z: &mut Npz,
    meta: &Json,
    arrays: &mut BTreeMap<String, (Vec<usize>, Vec<f64>)>,
    columns: &mut BTreeMap<String, Vec<String>>,
) {
    let (pins, slots) = (loop_names(meta, "pins"), loop_names(meta, "slots"));
    let present = |a: &str, z: &mut Npz| z.array(a).ok();
    let force = present("pin_force", z);
    assert_eq!(
        force.is_some(),
        !pins.is_empty() || !slots.is_empty(),
        "tendon.npz has pin_force exactly when its meta names a pin or a slot"
    );
    let Some(force) = force else { return };
    let named: Vec<&String> = pins.iter().chain(&slots).collect();
    let data = force.to_f64().unwrap();
    let frames = force.shape[0];
    let width = 3 * named.len();
    assert_eq!(
        force.shape.iter().skip(1).product::<usize>(),
        width,
        "pin_force is F x 3 loops"
    );
    // each frame's components, then each loop's size
    let mut wide = Vec::with_capacity(frames * 4 * named.len());
    for row in data.chunks(width) {
        wide.extend_from_slice(row);
        wide.extend(
            row.chunks(3)
                .map(|f| f.iter().map(|x| x * x).sum::<f64>().sqrt()),
        );
    }
    let mut cols: Vec<String> = named
        .iter()
        .flat_map(|n| ["x", "y", "z"].map(|c| format!("{n}.{c}")))
        .collect();
    cols.extend(named.iter().map(|n| (*n).clone()));
    arrays.insert("pin_force".into(), (vec![frames, 4 * named.len()], wide));
    columns.insert("pin_force".into(), cols);
    for (a, list, per) in [("pin_reaction", &pins, 2), ("slot_reaction", &slots, 1)] {
        let arr = present(a, z);
        assert_eq!(
            arr.is_some(),
            !list.is_empty(),
            "tendon.npz has {a} exactly when its meta names one of its kind"
        );
        let Some(arr) = arr else { continue };
        let cols: Vec<String> = if per == 1 {
            list.clone()
        } else {
            list.iter()
                .flat_map(|n| (0..per).map(move |k| format!("{n}:{k}")))
                .collect()
        };
        assert_eq!(
            arr.shape.iter().skip(1).product::<usize>(),
            cols.len(),
            "{a}'s width is its columns'"
        );
        arrays.insert(a.to_string(), (arr.shape.clone(), arr.to_f64().unwrap()));
        columns.insert(a.to_string(), cols);
    }
}

/// `trajectory.npz`'s arrays a claim may read, besides `x`.
const TRAJECTORY: [&str; 6] = ["X", "V", "W", "Q", "angle", "motor_torque"];

/// The screws' and joint springs' arrays (rung X.8), each pair only in a run
/// with one: both of a pair or neither, as its meta names it.
fn screws(
    z: &mut Npz,
    meta: &Json,
    arrays: &mut BTreeMap<String, (Vec<usize>, Vec<f64>)>,
    columns: &mut BTreeMap<String, Vec<String>>,
) {
    for (a, key) in SCREW_COLUMNS {
        let named = meta.get(key).is_some();
        let Ok(arr) = z.array(a) else {
            assert!(!named, "tendon.npz names {key} and has no {a}");
            continue;
        };
        assert!(named, "tendon.npz has {a} and its meta names no {key}");
        arrays.insert(a.to_string(), (arr.shape.clone(), arr.to_f64().unwrap()));
        columns.insert(a.to_string(), names(meta, key));
    }
}

fn names(meta: &Json, key: &str) -> Vec<String> {
    strings(meta.get(key))
}

impl Outputs {
    #[expect(
        clippy::too_many_lines,
        reason = "one read of both files, array family by array family, each a few lines"
    )]
    fn read(out: &Path) -> Outputs {
        let mut arrays = BTreeMap::new();
        let mut columns = BTreeMap::new();
        let mut z = Npz::open(&out.join("tendon.npz")).unwrap();
        let meta = loads(&z.array("meta").unwrap().to_str().unwrap()).unwrap();
        for (a, key) in TENDON_COLUMNS {
            let arr = z.array(a).unwrap();
            arrays.insert(a.to_string(), (arr.shape.clone(), arr.to_f64().unwrap()));
            columns.insert(a.to_string(), names(&meta, key));
        }
        // a body of more than one coordinate's columns by their coordinates' names (rung AC.10)
        let alias = coord_alias(&meta);
        // the springs' arrays (rung E.3), only in a run with a spring: both or neither
        let sprung = meta.get("springs").is_some();
        for (a, key) in SPRING_COLUMNS {
            let Ok(arr) = z.array(a) else {
                assert!(!sprung, "tendon.npz names springs and has no {a}");
                continue;
            };
            assert!(sprung, "tendon.npz has {a} and its meta names no springs");
            arrays.insert(a.to_string(), (arr.shape.clone(), arr.to_f64().unwrap()));
            columns.insert(a.to_string(), names(&meta, key));
        }
        // the twisted segments' arrays (rung J.8), only in a run with one: both or neither
        let twisted = meta.get("twists").is_some();
        for (a, key) in TWIST_COLUMNS {
            let Ok(arr) = z.array(a) else {
                assert!(!twisted, "tendon.npz names twists and has no {a}");
                continue;
            };
            assert!(twisted, "tendon.npz has {a} and its meta names no twists");
            arrays.insert(a.to_string(), (arr.shape.clone(), arr.to_f64().unwrap()));
            columns.insert(a.to_string(), names(&meta, key));
        }
        // the runners' arrays (rung K.9), only in a run with one: all three or none
        let runners = meta.get("runners").is_some();
        for (a, key) in RUNNER_COLUMNS {
            let Ok(arr) = z.array(a) else {
                assert!(!runners, "tendon.npz names runners and has no {a}");
                continue;
            };
            assert!(runners, "tendon.npz has {a} and its meta names no runners");
            arrays.insert(a.to_string(), (arr.shape.clone(), arr.to_f64().unwrap()));
            columns.insert(a.to_string(), names(&meta, key));
        }
        // the couplings' arrays (rung U.8), only in a run with one: all three or none
        let coupled = meta.get("couplings").is_some();
        for (a, key) in COUPLING_COLUMNS {
            let Ok(arr) = z.array(a) else {
                assert!(!coupled, "tendon.npz names couplings and has no {a}");
                continue;
            };
            assert!(
                coupled,
                "tendon.npz has {a} and its meta names no couplings"
            );
            arrays.insert(a.to_string(), (arr.shape.clone(), arr.to_f64().unwrap()));
            columns.insert(a.to_string(), names(&meta, key));
        }
        // the screws' and joint springs' arrays (rung X.8)
        screws(&mut z, &meta, &mut arrays, &mut columns);
        // the loops' arrays (rung W.8), only in a run with a pin or a slot
        loops(&mut z, &meta, &mut arrays, &mut columns);
        // the contacts' arrays (rung Y.9), only in a run with a contact
        contacts(&mut z, &meta, &mut arrays, &mut columns);
        // the laws' arrays (rung Z.8), only in a run with a law
        laws(&mut z, &meta, &mut arrays, &mut columns);
        // the joints' reactions (rung AA.8), only in a run with a chain or a pin
        reactions(&mut z, &meta, &mut arrays, &mut columns);
        // the force laws' arrays (rung AD.8), only in a run with one: both or neither
        let forced = meta.get("forces").is_some();
        for (a, key) in FORCE_COLUMNS {
            let Ok(arr) = z.array(a) else {
                assert!(!forced, "tendon.npz names force laws and has no {a}");
                continue;
            };
            assert!(
                forced,
                "tendon.npz has {a} and its meta names no force laws"
            );
            arrays.insert(a.to_string(), (arr.shape.clone(), arr.to_f64().unwrap()));
            columns.insert(a.to_string(), loop_names(&meta, key));
        }
        let t = z.array("t").unwrap().to_f64().unwrap();
        let mut z = Npz::open(&out.join("trajectory.npz")).unwrap();
        let meta = loads(&z.array("meta").unwrap().to_str().unwrap()).unwrap();
        let bodies = names(&meta, "bodies");
        for a in TRAJECTORY {
            let arr = z.array(a).unwrap();
            arrays.insert(a.to_string(), (arr.shape.clone(), arr.to_f64().unwrap()));
            let per = arr.shape.get(2).copied().unwrap_or(1);
            let cols = if per == 1 {
                bodies.clone()
            } else {
                bodies
                    .iter()
                    .flat_map(|b| "xyzw"[..per].chars().map(move |c| format!("{b}.{c}")))
                    .collect()
            };
            columns.insert(a.to_string(), cols);
        }
        // the cords' points: `CORD:K.c`, K counted from the cord's own first point
        let arr = z.array("x").unwrap();
        let mut cols = vec![String::new(); arr.shape[1] * 3];
        if let Some(Json::Array(cables)) = meta.get("cables") {
            for c in cables {
                let name = c.get("name").and_then(Json::as_str).unwrap();
                let start = c.get("start").and_then(Json::as_f64).unwrap();
                let end = c.get("end").and_then(Json::as_f64).unwrap();
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "a point's index in the file, a small count"
                )]
                let (start, end) = (start as usize, end as usize);
                for p in start..end {
                    for (k, axis) in ["x", "y", "z"].iter().enumerate() {
                        cols[p * 3 + k] = format!("{name}:{}.{axis}", p - start);
                    }
                }
            }
        }
        arrays.insert("x".into(), (arr.shape.clone(), arr.to_f64().unwrap()));
        columns.insert("x".into(), cols);
        tilts(&mut arrays, &mut columns, &bodies);
        Outputs {
            arrays,
            columns,
            alias,
            t,
        }
    }

    /// The array's column `name`, every frame.
    fn series(&self, array: &str, name: &str) -> Vec<f64> {
        let (shape, data) = self
            .arrays
            .get(array)
            .unwrap_or_else(|| panic!("no array {array} a claim can read"));
        let cols = &self.columns[array];
        let also = self.alias.get(array);
        let i = cols
            .iter()
            .position(|c| c == name)
            .or_else(|| also.and_then(|a| a.iter().position(|c| c == name)))
            .unwrap_or_else(|| panic!("{array} has no column {name:?}: {cols:?} {also:?}"));
        let width: usize = shape[1..].iter().product();
        (0..shape[0]).map(|f| data[f * width + i]).collect()
    }

    /// The frame `spec` names: `first`, `last` or `t=SECONDS`.
    fn frame(&self, spec: &str) -> usize {
        match spec {
            "first" => 0,
            "last" => self.t.len() - 1,
            _ => {
                let s: f64 = spec
                    .strip_prefix("t=")
                    .and_then(|s| s.parse().ok())
                    .unwrap_or_else(|| panic!("a frame is first, last or t=SECONDS: {spec:?}"));
                self.t
                    .iter()
                    .position(|t| (t - s).abs() < 1e-9)
                    .unwrap_or_else(|| panic!("no frame at t = {s}"))
            }
        }
    }
}

/// A claim's `of`, evaluated: a small recursive descent over the grammar
/// in this file's header.
struct Expr<'a> {
    s: &'a [u8],
    i: usize,
    out: &'a Outputs,
}

impl Expr<'_> {
    fn eval(text: &str, out: &Outputs) -> f64 {
        let mut e = Expr {
            s: text.as_bytes(),
            i: 0,
            out,
        };
        let x = e.sum();
        e.space();
        assert_eq!(e.i, e.s.len(), "{text:?}: stray text at {}", e.i);
        x
    }

    fn space(&mut self) {
        while self.i < self.s.len() && self.s[self.i] == b' ' {
            self.i += 1;
        }
    }

    fn peek(&mut self) -> Option<u8> {
        self.space();
        self.s.get(self.i).copied()
    }

    fn eat(&mut self, c: u8) {
        assert_eq!(
            self.peek(),
            Some(c),
            "expected {:?} at {}",
            c as char,
            self.i
        );
        self.i += 1;
    }

    fn sum(&mut self) -> f64 {
        let mut x = self.product();
        while let Some(c @ (b'+' | b'-')) = self.peek() {
            self.i += 1;
            let y = self.product();
            x = if c == b'+' { x + y } else { x - y };
        }
        x
    }

    fn product(&mut self) -> f64 {
        let mut x = self.unary();
        while let Some(c @ (b'*' | b'/')) = self.peek() {
            self.i += 1;
            let y = self.unary();
            x = if c == b'*' { x * y } else { x / y };
        }
        x
    }

    fn unary(&mut self) -> f64 {
        match self.peek() {
            Some(b'-') => {
                self.i += 1;
                -self.unary()
            }
            Some(b'(') => {
                self.i += 1;
                let x = self.sum();
                self.eat(b')');
                x
            }
            Some(c) if c.is_ascii_digit() => self.number(),
            _ => self.quantity(),
        }
    }

    fn number(&mut self) -> f64 {
        let start = self.i;
        while self.i < self.s.len() {
            let c = self.s[self.i];
            let signed = b"+-".contains(&c) && self.s[self.i - 1] == b'e';
            if !(c.is_ascii_digit() || b".e".contains(&c) || signed) {
                break;
            }
            self.i += 1;
        }
        std::str::from_utf8(&self.s[start..self.i])
            .unwrap()
            .parse()
            .unwrap()
    }

    fn word(&mut self) -> String {
        self.space();
        let start = self.i;
        while self.i < self.s.len()
            && (self.s[self.i].is_ascii_alphanumeric() || self.s[self.i] == b'_')
        {
            self.i += 1;
        }
        String::from_utf8(self.s[start..self.i].to_vec()).unwrap()
    }

    /// `ARRAY[NAME]`: the array and the column's name.
    fn column(&mut self) -> (String, String) {
        let array = self.word();
        self.eat(b'[');
        let start = self.i;
        while self.s[self.i] != b']' {
            self.i += 1;
        }
        let name = String::from_utf8(self.s[start..self.i].to_vec()).unwrap();
        self.i += 1;
        (array, name)
    }

    fn quantity(&mut self) -> f64 {
        let save = self.i;
        let w = self.word();
        if matches!(w.as_str(), "at_min" | "first_below" | "last_below")
            && self.peek() == Some(b'(')
        {
            self.i += 1;
            let (array, name) = self.column();
            let xs = self.out.series(&array, &name);
            let t = &self.out.t;
            let at = if w == "at_min" {
                self.eat(b')');
                at_min(&xs, t)
            } else {
                self.eat(b',');
                let x = self.sum();
                self.eat(b')');
                crossing(&xs, t, x, w == "first_below")
            };
            return at;
        }
        // `sqrt(EXPR)` (rung Z.8): a speed from a force that goes as its square
        if w == "sqrt" && self.peek() == Some(b'(') {
            self.i += 1;
            let x = self.sum();
            self.eat(b')');
            assert!(x >= 0.0, "sqrt of {x}, under zero");
            return x.sqrt();
        }
        // `at(ARRAY[NAME], SECONDS)` (rung Y.9): the column at a time, linear between frames
        if w == "at" && self.peek() == Some(b'(') {
            self.i += 1;
            let (array, name) = self.column();
            self.eat(b',');
            let time = self.sum();
            self.eat(b')');
            return value_at(&self.out.series(&array, &name), &self.out.t, time);
        }
        if (w == "max" || w == "min") && self.peek() == Some(b'(') {
            self.i += 1;
            let (array, name) = self.column();
            // `from SECONDS`: only the frames from that time on (a settling read late)
            let save = self.i;
            let from = if self.word() == "from" {
                self.space();
                Some(self.number())
            } else {
                self.i = save;
                None
            };
            self.eat(b')');
            let xs: Vec<f64> = self
                .out
                .series(&array, &name)
                .into_iter()
                .zip(&self.out.t)
                .filter(|(_, t)| from.is_none_or(|f| **t >= f - 1e-9))
                .map(|(x, _)| x)
                .collect();
            let fold = if w == "max" { f64::max } else { f64::min };
            return xs.into_iter().reduce(fold).unwrap();
        }
        self.i = save;
        let (array, name) = self.column();
        self.eat(b'@');
        let start = self.i;
        while self.i < self.s.len()
            && (self.s[self.i].is_ascii_alphanumeric() || b"=.".contains(&self.s[self.i]))
        {
            self.i += 1;
        }
        let spec = std::str::from_utf8(&self.s[start..self.i]).unwrap();
        self.out.series(&array, &name)[self.out.frame(spec)]
    }
}

/// The time of `xs`' least (rung J.8): the vertex of the parabola through
/// its least frame and the frames either side, frames evenly spaced; at a
/// first or last frame, that frame's time.
fn at_min(xs: &[f64], t: &[f64]) -> f64 {
    let least = (0..xs.len())
        .min_by(|i, j| xs[*i].total_cmp(&xs[*j]))
        .unwrap();
    if least == 0 || least + 1 == xs.len() {
        return t[least];
    }
    let (before, at, after) = (xs[least - 1], xs[least], xs[least + 1]);
    let curve = before - 2.0 * at + after;
    assert!(
        curve > 0.0,
        "at_min: the least at {} s is not a vertex",
        t[least]
    );
    t[least] + (t[least + 1] - t[least]) * (before - after) / (2.0 * curve)
}

/// `xs` at the time `time`, linear between the frame before and the frame
/// after it (rung Y.9); a time on a frame is that frame's value.
fn value_at(xs: &[f64], t: &[f64], time: f64) -> f64 {
    assert!(
        time >= t[0] && time <= t[t.len() - 1],
        "at: {time} s is outside the run's {} to {} s",
        t[0],
        t[t.len() - 1]
    );
    let b = t.partition_point(|x| *x < time).max(1);
    let a = b - 1;
    xs[a] + (xs[b] - xs[a]) * (time - t[a]) / (t[b] - t[a])
}

/// The time where `xs` first falls under `x` (`first`) or last comes back
/// over it, linear between the frame before and the frame after (rung J.8).
fn crossing(xs: &[f64], t: &[f64], x: f64, first: bool) -> f64 {
    let under: Vec<usize> = (0..xs.len()).filter(|k| xs[*k] < x).collect();
    let (Some(&lo), Some(&hi)) = (under.first(), under.last()) else {
        panic!("the column never falls under {x}")
    };
    let (a, b) = if first {
        assert!(lo > 0, "the column is under {x} from the first frame");
        (lo - 1, lo)
    } else {
        assert!(
            hi + 1 < xs.len(),
            "the column is under {x} at the last frame"
        );
        (hi, hi + 1)
    };
    t[a] + (t[b] - t[a]) * (xs[a] - x) / (xs[a] - xs[b])
}

/// `text` with every run of white space one space: the page wraps its
/// lines where `claims.json` does not.
fn flat(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// `involve check --json`'s findings at `level`, as `class:region`: a
/// finding an `acknowledged` pattern matches is NOTED (its `noted` names the
/// pattern) whatever its level, and is neither a REFUSE nor a WARN.
fn findings(report: &Json, level: &str) -> Vec<String> {
    let Some(Json::Array(fs)) = report.get("findings") else {
        panic!("check --json has no findings list")
    };
    fs.iter()
        .filter(|f| {
            let noted = f.get("noted").is_some_and(|n| !matches!(n, Json::Null));
            if level == "NOTED" {
                noted
            } else {
                !noted && f.get("level").and_then(Json::as_str) == Some(level)
            }
        })
        .map(|f| {
            format!(
                "{}:{}",
                f.get("class").and_then(Json::as_str).unwrap(),
                f.get("region").and_then(Json::as_str).unwrap()
            )
        })
        .collect()
}

/// What the page must say about an example: each claim's and variant's
/// words, and the lines of output it shows.
#[derive(Default)]
struct Said {
    words: Vec<String>,
    printed: Vec<String>,
}

/// `involve check --json` on the example: no REFUSE, and its WARN and
/// NOTED findings the ones `claims.json` lists.
fn check(name: &str, scene: &Path, claims: &Json, design: bool) {
    let mut args: Vec<&dyn AsRef<std::ffi::OsStr>> = vec![&"check", &scene, &"--json"];
    if design {
        args.push(&"--design");
    }
    let o = run(&args);
    assert_eq!(
        o.status.code(),
        Some(0),
        "{name}: involve check: {}",
        text(&o)
    );
    let report = loads(&String::from_utf8(o.stdout).unwrap()).unwrap();
    assert!(
        findings(&report, "REFUSE").is_empty(),
        "{name}: a REFUSE finding"
    );
    assert_eq!(
        report.get("refuse").and_then(Json::as_f64),
        Some(0.0),
        "{name}: check --json counts a REFUSE"
    );
    let want = claims.get("check").unwrap();
    for level in ["WARN", "NOTED"] {
        assert_eq!(
            findings(&report, level),
            strings(want.get(&level.to_lowercase())),
            "{name}: involve check's {level} findings are not the ones claims.json (and the page) say"
        );
    }
}

/// `involve run` on the example into `to`: its four files, its events.
fn run_into(name: &str, scene: &Path, claims: &Json, design: bool, to: &Path) {
    let mut args: Vec<&dyn AsRef<std::ffi::OsStr>> = vec![&"run", &scene, &"--out", &to, &"-q"];
    if design {
        args.push(&"--design");
    }
    let o = run(&args);
    assert_eq!(
        o.status.code(),
        Some(0),
        "{name}: involve run: {}",
        text(&o)
    );
    for f in ["trajectory.npz", "tendon.npz", "events.csv", "summary.md"] {
        assert!(to.join(f).is_file(), "{name}: involve run wrote no {f}");
    }
    assert_eq!(
        events_of(to),
        strings(claims.get("events")),
        "{name}: the run's events"
    );
}

/// A run's events, `kind where` each, from its events.csv in `to`.
fn events_of(to: &Path) -> Vec<String> {
    std::fs::read_to_string(to.join("events.csv"))
        .unwrap()
        .lines()
        .skip(1)
        .map(|l| {
            let f: Vec<&str> = l.splitn(4, ',').collect();
            format!("{} {}", f[1], f[2])
        })
        .collect()
}

/// Each claim of `claims`' list held from the run's outputs in `to`.
fn claims_hold(name: &str, claims: &Json, to: &Path, said: &mut Said) {
    let outputs = Outputs::read(to);
    let Some(Json::Array(cs)) = claims.get("claims") else {
        panic!("{name}: claims.json has no claims")
    };
    assert!(!cs.is_empty(), "{name}: no claim");
    for c in cs {
        let of = c.get("of").and_then(Json::as_str).unwrap();
        let says = c.get("says").and_then(Json::as_str).unwrap();
        let (expect_s, expect) = number(c, "expect");
        let (tol_s, tol) = number(c, "tol");
        assert!(tol > 0.0, "{name}: {of}: a tolerance is > 0");
        for (what, s) in [("expect", &expect_s), ("tol", &tol_s)] {
            assert!(
                says.contains(s.as_str()),
                "{name}: the words {says:?} do not state the claim's {what} {s}"
            );
        }
        let got = Expr::eval(of, &outputs);
        assert!(
            (got - expect).abs() <= tol,
            "docs/examples/{name}: {of} is {got}, not {expect} within {tol} ({says})"
        );
        said.words.push(says.to_string());
    }
}

/// Each variant: the example's folder copied into `scratch`, its scene
/// edited by the text replacement, and each command's exit status and
/// output, run in the copy's folder on `scene.json`.  A command's `printed`
/// lines are in its output word for word, and the page shows them as one
/// block (the whole of what it printed, where the page says so).
fn variants_hold(name: &str, dir: &Path, claims: &Json, scratch: &Path, said: &mut Said) {
    let Some(Json::Array(vs)) = claims.get("variants") else {
        return;
    };
    for (k, v) in vs.iter().enumerate() {
        let rep = strings(v.get("replace"));
        assert!(
            rep.len().is_multiple_of(2),
            "{name}: variant {k}'s replace is pairs"
        );
        let d = scratch.join(format!("variant{k}"));
        std::fs::create_dir_all(&d).unwrap();
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            std::fs::copy(&p, d.join(p.file_name().unwrap())).unwrap();
        }
        let mut scene = std::fs::read_to_string(dir.join("scene.json")).unwrap();
        for pair in rep.chunks(2) {
            assert_eq!(
                scene.matches(&pair[0]).count(),
                1,
                "{name}: variant {k}'s text {:?}",
                pair[0]
            );
            scene = scene.replace(&pair[0], &pair[1]);
        }
        std::fs::write(d.join("scene.json"), scene).unwrap();
        let mut wrote = None;
        let want = v.get("exit").and_then(Json::as_f64).unwrap();
        let Some(Json::Array(commands)) = v.get("commands") else {
            panic!("{name}: variant {k} has no commands")
        };
        for (j, cmd) in commands.iter().enumerate() {
            let words = strings(cmd.get("args"));
            // run in the variant's folder on `scene.json`, as a reader in a copy of the
            // example's folder would, so what it prints names the file as the page does
            let mut c = Command::new(BIN);
            c.current_dir(&d).arg(&words[0]).arg("scene.json");
            for w in &words[1..] {
                if w == "OUT" {
                    c.arg(d.join(format!("out{j}")));
                    wrote.get_or_insert(d.join(format!("out{j}")));
                } else {
                    c.arg(w);
                }
            }
            let o = c.output().unwrap();
            let all = text(&o);
            assert_eq!(
                o.status.code().map(f64::from),
                Some(want),
                "{name}: variant {k}, involve {words:?}: {all}"
            );
            let printed = strings(cmd.get("printed"));
            for w in strings(cmd.get("output")).iter().chain(&printed) {
                assert!(
                    all.contains(w.as_str()),
                    "{name}: variant {k}, involve {words:?} lacks {w:?}: {all}"
                );
            }
            if cmd.get("whole").is_some_and(Json::truthy) {
                assert_eq!(
                    all.trim_end(),
                    printed.join("\n"),
                    "{name}: variant {k}, involve {words:?} printed more or less than the page shows"
                );
            }
            if !printed.is_empty() {
                said.printed.push(printed.join("\n"));
            }
        }
        // the variant's own events and claims, read from its first command's outputs (a
        // stopped run writes its files too)
        if v.get("claims").is_some() || v.get("events").is_some() {
            let to = wrote.unwrap_or_else(|| panic!("{name}: variant {k} has claims and no OUT"));
            if v.get("events").is_some() {
                assert_eq!(
                    events_of(&to),
                    strings(v.get("events")),
                    "{name}: variant {k}'s events"
                );
            }
            if v.get("claims").is_some() {
                claims_hold(&format!("{name} variant {k}"), v, &to, said);
            }
        }
        said.words
            .push(v.get("says").and_then(Json::as_str).unwrap().to_string());
    }
}

/// One example checked, run and its claims and variants held; what the
/// page must say about it is returned.
fn hold(name: &str) -> Said {
    let dir = examples_dir().join(name);
    let scene = dir.join("scene.json");
    let claims = loads(&std::fs::read_to_string(dir.join("claims.json")).unwrap())
        .unwrap_or_else(|e| panic!("docs/examples/{name}/claims.json: {e}"));
    let design = claims.get("design").is_some_and(Json::truthy);
    check(name, &scene, &claims, design);
    let scratch = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), &format!("docs-ex-{name}"));
    let to = scratch.join("out");
    run_into(name, &scene, &claims, design, &to);
    let mut said = Said::default();
    claims_hold(name, &claims, &to, &mut said);
    variants_hold(name, &dir, &claims, &scratch, &mut said);
    let _ = std::fs::remove_dir_all(&scratch);
    said
}

/// The ```` ```json ```` blocks of the page, each with the file the line
/// above it names (`examples/<n>-<name>/scene.json`).
fn quoted(page: &str) -> Vec<(String, String)> {
    let lines: Vec<&str> = page.lines().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        if lines[i].trim_end() == "```json" {
            let above = lines[..i]
                .iter()
                .rev()
                .find(|l| !l.trim().is_empty())
                .unwrap_or_else(|| panic!("a json block with nothing above it"));
            let file = above
                .split('`')
                .skip(1)
                .step_by(2)
                .find(|w| {
                    w.starts_with("examples/")
                        && Path::new(w).extension().is_some_and(|x| x == "json")
                })
                .unwrap_or_else(|| {
                    panic!("building-scenes.md: the json block at line {} names no file of examples/ on the line above it: {above:?}", i + 1)
                });
            let end = i
                + 1
                + lines[i + 1..]
                    .iter()
                    .position(|l| l.trim_end() == "```")
                    .unwrap();
            out.push((file.to_string(), lines[i + 1..end].join("\n")));
            i = end;
        }
        i += 1;
    }
    out
}

/// Every example checks, runs and holds its claims; the page says each
/// claim in its words and quotes each scene as its file is.
#[test]
fn every_example_runs_and_holds_what_the_page_claims() {
    let page = page();
    let flat_page = flat(&page);
    let names = examples();
    assert!(names.len() >= 8, "{} examples", names.len());
    for name in &names {
        let said = hold(name);
        for says in &said.words {
            assert!(
                flat_page.contains(&flat(says)),
                "docs/building-scenes.md does not say, word for word, {says:?} (docs/examples/{name}/claims.json)"
            );
        }
        for block in &said.printed {
            assert!(
                page.contains(&format!("```\n{block}\n```")),
                "docs/building-scenes.md does not show the output {block:?} as one block (docs/examples/{name}/claims.json)"
            );
        }
    }
    let blocks = quoted(&page);
    for (file, block) in &blocks {
        let have = std::fs::read_to_string(root().join("docs").join(file))
            .unwrap_or_else(|e| panic!("building-scenes.md quotes {file}: {e}"));
        assert_eq!(
            block.trim_end(),
            have.trim_end(),
            "building-scenes.md's quotation of {file} is not the file"
        );
    }
    for name in &names {
        let f = format!("examples/{name}/scene.json");
        assert!(
            blocks.iter().any(|(q, _)| *q == f),
            "building-scenes.md does not show {f}"
        );
    }
    println!(
        "docs/examples: {} examples checked, run and held; {} files quoted",
        names.len(),
        blocks.len()
    );
}

/// The claims' little language reads what it says (a guard on this file).
#[test]
fn a_claims_quantity_is_read_as_written() {
    let mut arrays = BTreeMap::new();
    let mut columns = BTreeMap::new();
    arrays.insert(
        "q".to_string(),
        (vec![3, 2], vec![0.0, 1.0, 2.0, 3.0, 4.0, 5.0]),
    );
    columns.insert("q".to_string(), vec!["A".to_string(), "B|".to_string()]);
    let out = Outputs {
        arrays,
        columns,
        alias: BTreeMap::from([("q".to_string(), vec!["A:x".to_string(), "B:y".to_string()])]),
        t: vec![0.0, 0.5, 1.0],
    };
    let e = |s: &str| Expr::eval(s, &out);
    assert_eq!(e("q[A]@last"), 4.0);
    assert_eq!(e("q[B|]@t=0.5"), 3.0);
    assert_eq!(e("(q[B|]@last - q[B|]@first) / 2"), 2.0);
    assert_eq!(e("-q[A]@t=0.5 * 2 + 1"), -3.0);
    assert_eq!(e("max(q[B|]) - min(q[A])"), 5.0);
    assert_eq!(e("1e-3 * 1000"), 1.0);
    assert_eq!(e("max(q[A] from 0.5) - min(q[A] from 0.5)"), 2.0);
    assert_eq!(e("min(q[B|] from 1)"), 5.0);
    // rung Z.8: a root, of a sum and inside one
    assert_eq!(e("sqrt(q[B|]@last + 4)"), 3.0);
    assert_eq!(e("2 * sqrt(9) - 1"), 5.0);
    // rung AC.10: a column by its coordinate's name, where meta.dofs names it otherwise
    assert_eq!(e("q[B:y]@last - q[A:x]@first"), 5.0);
    assert_eq!(e("q[B|]@last"), e("q[B:y]@last"));
    // a body's tilt: a turn of 0.3 rad about x, then about a level axis between x and y,
    // tilts it by 0.3; one about z by none
    let (h, c) = ((0.15_f64).sin(), (0.15_f64).cos());
    let r = std::f64::consts::FRAC_1_SQRT_2;
    assert!((tilt_of(&[h, 0.0, 0.0, c]) - 0.3).abs() < 1e-15);
    assert!((tilt_of(&[h * r, h * r, 0.0, c]) - 0.3).abs() < 1e-15);
    assert_eq!(tilt_of(&[0.0, 0.0, h, c]), 0.0);
    // rung J.8: the times a column crosses a value and has its least
    let mut arrays = BTreeMap::new();
    let mut columns = BTreeMap::new();
    // y = (t - 0.3)^2 - 0.01 over t = 0, 0.1, ..., 0.6: under 0 between 0.2 and 0.4
    let ts: Vec<f64> = (0..7).map(|k| f64::from(k) / 10.0).collect();
    let ys: Vec<f64> = ts.iter().map(|t| (t - 0.3) * (t - 0.3) - 0.01).collect();
    arrays.insert("rest".to_string(), (vec![7, 1], ys));
    columns.insert("rest".to_string(), vec!["c:0".to_string()]);
    let out = Outputs {
        arrays,
        columns,
        alias: BTreeMap::new(),
        t: ts,
    };
    let e = |s: &str| Expr::eval(s, &out);
    let near = |a: f64, b: f64| (a - b).abs() < 1e-12;
    // under -0.005: from (0.2, 0) to (0.3, -0.01) it crosses at 0.25, back at 0.35
    assert!(near(e("first_below(rest[c:0], -0.005)"), 0.25));
    assert!(near(e("last_below(rest[c:0], 0 - 0.005)"), 0.35));
    // the parabola's vertex, on a frame and off the frames' grid
    assert!(near(e("at_min(rest[c:0])"), 0.3));
    let ts: Vec<f64> = (0..7).map(|k| f64::from(k) / 10.0).collect();
    let ys: Vec<f64> = ts.iter().map(|t| (t - 0.33) * (t - 0.33)).collect();
    let out = Outputs {
        arrays: BTreeMap::from([("rest".to_string(), (vec![7, 1], ys))]),
        columns: BTreeMap::from([("rest".to_string(), vec!["c:0".to_string()])]),
        alias: BTreeMap::new(),
        t: ts,
    };
    assert!(near(Expr::eval("at_min(rest[c:0])", &out), 0.33));
}

/// The sections of `docs/scene-format.md` whose required fields a maker
/// writes in a tendon scene; the particle solver's `cables[]` and a
/// motor's `current` line (read for monitors the tendon mode has not) are
/// left out.
const MAKERS_SECTIONS: [&str; 17] = [
    "The document",
    "acknowledged[]",
    "bodies[]",
    "bodies[].guides[]",
    "bodies[].guides[].surface",
    "drives[]",
    "scenario.loads[]",
    "scenario.stops[]",
    "tendons",
    "tendons.cables[]",
    "tendons.cables[].nodes[]",
    "tendons.cables[].nodes[].twist",
    "tendons.joints[]",
    // rung U.8 (1.12.0): the gearbox's meshes
    "tendons.couplings[]",
    // rung W.8 (1.13.0): the linkage's pin, and its peer the slot
    "tendons.pins[]",
    "tendons.slots[]",
    // rung Z.8 (1.16.0): the cam's and the ratchet's laws
    "tendons.laws[]",
];

/// Fields with no default a scene needs all the same (a moving body's
/// `mass`, a slide's `axis`, a drive's table), and the ones the fix round
/// after D.4's verification (F14) found missing: each named in "From a
/// sketch to the fields".
const MAKERS_FIELDS: [&str; 16] = [
    "mass",
    "axis",
    "angle",
    "velocity",
    "stall_torque",
    "noload_speed",
    "duty",
    "mode",
    "wound",
    "pitch",
    "anchor",
    "z",
    "ref",
    "quaternion",
    "friction",
    "design_check",
];

/// "From a sketch to the fields" names every field the scene format
/// requires in the sections a maker writes, the fields a scene needs with
/// no default, and the design check's refusal of a pitch under the cord's
/// diameter (F14).
#[test]
fn the_sketch_to_fields_names_every_field_a_maker_must_set() {
    let page = page();
    let at = page
        .find("## From a sketch to the fields")
        .expect("building-scenes.md has its sketch-to-fields section");
    let rest = &page[at + 3..];
    let section = &rest[..rest.find("\n## ").unwrap_or(rest.len())];
    let named: Vec<&str> = section.split('`').skip(1).step_by(2).collect();
    let format = std::fs::read_to_string(root().join("docs/scene-format.md")).unwrap();
    let mut required = Vec::new();
    for sec in format.split("\n## ").skip(1) {
        let title = sec.lines().next().unwrap();
        let head = title.split(':').next().unwrap().trim();
        if !MAKERS_SECTIONS.contains(&head) {
            continue;
        }
        for line in sec.lines().filter(|l| l.starts_with("| `")) {
            let cells: Vec<&str> = line.split('|').map(str::trim).collect();
            // ["", `field`, type, left out, bounds, what, ""]
            if cells[3].starts_with("required") {
                required.push((head, cells[1].trim_matches('`').to_string()));
            }
        }
    }
    assert!(required.len() >= 40, "{} required fields", required.len());
    // a field named in a code span, alone or as a JSON key (`"design_check": true`)
    let says = |field: &str| {
        named.iter().any(|n| {
            let n = n.trim_start_matches('"');
            n.starts_with(field)
                && n[field.len()..]
                    .chars()
                    .next()
                    .is_none_or(|c| !c.is_ascii_alphanumeric() && c != '_')
        })
    };
    for (head, field) in &required {
        assert!(
            says(field),
            "building-scenes.md's \"From a sketch to the fields\" does not name {head}'s required `{field}`"
        );
    }
    for field in MAKERS_FIELDS {
        assert!(
            says(field),
            "building-scenes.md's \"From a sketch to the fields\" does not name `{field}`"
        );
    }
    assert!(
        section.contains("drum_capacity") && section.contains("`diameter`"),
        "the sketch-to-fields section does not say a pitch under the diameter is refused"
    );
    println!(
        "From a sketch to the fields: {} required fields and {} more named",
        required.len(),
        MAKERS_FIELDS.len()
    );
}

// -- rung J.8 (1.9.0): the twisted segment's examples, derived from their scenes ------------------

/// `v`'s member at `path` (object keys, or list indices as numbers).
fn at<'a>(v: &'a Json, path: &[&str]) -> &'a Json {
    path.iter().fold(v, |v, k| match (v, k.parse::<usize>()) {
        (Json::Array(xs), Ok(i)) => &xs[i],
        _ => v
            .get(k)
            .unwrap_or_else(|| panic!("no {k} in {}", v.brief())),
    })
}

fn f(v: &Json, path: &[&str]) -> f64 {
    at(v, path)
        .as_f64()
        .unwrap_or_else(|| panic!("{path:?} is not a number"))
}

/// An example's scene and its claims' `expect`s, in order.
fn scene_and_expects(name: &str) -> (Json, Vec<String>) {
    let dir = examples_dir().join(name);
    let scene = loads(&std::fs::read_to_string(dir.join("scene.json")).unwrap()).unwrap();
    let claims = loads(&std::fs::read_to_string(dir.join("claims.json")).unwrap()).unwrap();
    let Some(Json::Array(cs)) = claims.get("claims") else {
        panic!("{name}: no claims")
    };
    let expects = cs.iter().map(|c| number(c, "expect").0).collect();
    (scene, expects)
}

/// `x` as `s` writes it: to `s`'s decimals, the same digits (a derived
/// number the page and `claims.json` round, never one they transcribe).
fn rounds_to(what: &str, x: f64, s: &str) {
    let d = s.split_once('.').map_or(0, |(_, frac)| frac.len());
    assert_eq!(
        format!("{x:.d$}"),
        s,
        "{what}: derived {x}, written {s} (to {d} decimals)"
    );
}

/// docs/examples/11-twisted-string: the motor stalls where its stall
/// torque meets the pair's torque law, tau = m g r^2 theta / S (the
/// twisted string actuator's statics, Palli et al. 2013, with the load
/// still: the two strings' axial pulls, 2 T S / P, carry m g).  So
/// k = r theta / S = tau / (m g r), each string's tension
/// T = m g sqrt(1 + k^2) / 2, its helix P = L0 (1 + T / EA) (L0 the rest
/// length the pretension leaves of the laid L), S = P / sqrt(1 + k^2),
/// theta = k S / r and the lift L - S, every number from the scene; and
/// the stiff pair's lift at that theta, L - sqrt(L^2 - (r theta)^2), off the
/// run's by the stretch, L0 (T - T0) / EA x P / S, under the claim's
/// tolerance.
#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "the actuator's closed form in its symbols, as the page writes it"
)]
fn the_twisted_strings_lift_and_torque_are_derived_from_its_scene() {
    let (sc, ex) = scene_and_expects("11-twisted-string");
    let tau = f(&sc, &["drives", "0", "stall_torque"]);
    let m = f(&sc, &["bodies", "1", "mass"]);
    let g = -f(&sc, &["scenario", "gravity", "2"]);
    let cord = at(&sc, &["tendons", "cables", "0"]);
    let (ea, t0) = (f(cord, &["EA"]), f(cord, &["pretension"]));
    let r = f(cord, &["nodes", "0", "twist", "radius"]);
    // the laid length: the load's tie point straight below the motor's
    let l = -f(&sc, &["bodies", "1", "position", "2"]);
    // both strands alike: the second is the first across the axis
    let other = at(&sc, &["tendons", "cables", "1"]);
    assert_eq!(f(other, &["nodes", "0", "twist", "radius"]), r);
    assert_eq!(
        f(other, &["nodes", "0", "point", "0"]),
        -f(cord, &["nodes", "0", "point", "0"])
    );
    assert_eq!((f(other, &["EA"]), f(other, &["pretension"])), (ea, t0));
    assert!(
        (2.0 * t0 - m * g).abs() < 1e-12,
        "the pair is laid carrying the load"
    );
    let l0 = l / (1.0 + t0 / ea);
    let k = tau / (m * g * r);
    let c = k.hypot(1.0);
    let t = m * g * c / 2.0;
    let p = l0 * (1.0 + t / ea);
    let s = p / c;
    let theta = k * s / r;
    let lift = l - s;
    // the claims, in claims.json's order
    rounds_to("theta", theta, &ex[0]);
    rounds_to("the lift", lift, &ex[1]);
    let theta_said: f64 = ex[0].parse().unwrap();
    let stiff = l - (l * l - (r * theta_said).powi(2)).sqrt();
    rounds_to("the stiff pair's lift", stiff, &ex[2]);
    let stretch = l0 * (t - t0) / ea * p / s;
    let tol: f64 = "0.0005".parse().unwrap();
    assert!(
        (stiff - lift).abs() <= tol && (stiff - lift - stretch).abs() < 1e-5,
        "the stiff lift {stiff} is off the run's {lift} by {}, the stretch {stretch}",
        stiff - lift
    );
    rounds_to("each string's tension", t, &ex[3]);
    rounds_to("the motor's torque", tau, &ex[4]);
    rounds_to("m g r^2", m * g * r * r, &ex[5]);
    let page = flat(&page());
    for said in [
        format!("k S / r = {k:.6} x {s:.7} / {r}"),
        format!("({:.2} turns)", theta / std::f64::consts::TAU),
        format!("L0 = {l} / (1 + {t0} / {ea}) = {l0:.7} m"),
    ] {
        assert!(
            page.contains(&said),
            "building-scenes.md does not say {said:?}"
        );
    }
    println!(
        "11-twisted-string: k {k:.6}, T {t:.5} N, P {p:.7} m, S {s:.7} m, theta {theta:.3} rad \
         ({:.2} turns), lift {lift:.7} m (stiff {stiff:.7} m, the stretch {stretch:.6} m), \
         m g r^2 {:.4e} N m",
        theta / std::f64::consts::TAU,
        m * g * r * r
    );
}

/// docs/examples/12-sheath: the ring's turn and the tip's reach are each
/// linear in the stroke's share u (two-row tables over the run's whole
/// duration, so u is t), so the helix's square P(u)^2 = (S0 + a u)^2 +
/// r^2 (theta0 + b u)^2 is a quadratic A u^2 + B u + C: the slack window's
/// edges are its roots against L0^2, its deepest point its vertex -B / 2 A,
/// in closed form from the scene's numbers (goal-v1.9.0's sheath: r 13.67
/// mm, slack from 0.196 to 0.674 of the stroke, 59.1 mm deep at 0.435).
#[test]
fn the_sheaths_slack_window_is_derived_from_its_scene() {
    let (sc, ex) = scene_and_expects("12-sheath");
    let cord = at(&sc, &["tendons", "cables", "0"]);
    let (ea, t0) = (f(cord, &["EA"]), f(cord, &["pretension"]));
    let tw = at(cord, &["nodes", "0", "twist"]);
    let (r, n0) = (f(tw, &["radius"]), f(tw, &["turns"]));
    // the two tie points at one place across the axis z, the tip's along it
    assert_eq!(
        common_point(cord, 0),
        common_point(cord, 1),
        "the ends are tied at one place across the axis"
    );
    let s0 = f(&sc, &["bodies", "1", "position", "2"]);
    let duration = f(&sc, &["scenario", "duration"]);
    let table = |k: &str| {
        let rows = at(&sc, &["drives", k, "angle"]);
        let Json::Array(rows) = rows else {
            panic!("a table")
        };
        assert_eq!(rows.len(), 2, "a two-row table: linear in u");
        let (a, b) = (&rows[0], &rows[1]);
        assert_eq!((f(a, &["0"]), f(a, &["1"])), (0.0, 0.0));
        assert_eq!(f(b, &["0"]), duration, "the table spans the run: u is t");
        f(b, &["1"])
    };
    let (turn, reach) = (table("0"), table("1"));
    let theta0 = std::f64::consts::TAU * n0;
    assert!(
        (theta0 + turn).abs() < 1e-6,
        "the ring untwists the sleeve whole: {theta0} + {turn}"
    );
    let stretch0 = 1.0 + t0 / ea;
    let p0 = s0.hypot(r * theta0);
    let l0 = p0 / stretch0;
    let (a, b) = (reach, turn);
    let qa = a * a + r * r * b * b;
    let qb = 2.0 * (s0 * a + r * r * theta0 * b);
    let qc = s0 * s0 + r * r * theta0 * theta0;
    let disc = (qb * qb - 4.0 * qa * (qc - l0 * l0)).sqrt();
    let (u1, u2) = ((-qb - disc) / (2.0 * qa), (-qb + disc) / (2.0 * qa));
    let us = -qb / (2.0 * qa);
    let depth = l0 - (qc - qb * qb / (4.0 * qa)).sqrt();
    let s1 = s0 + reach;
    // the claims, in claims.json's order
    rounds_to("the stowed helix", p0, &ex[0]);
    rounds_to("the rest length", l0, &ex[1]);
    rounds_to("the window's start", u1, &ex[2]);
    rounds_to("the window's end", u2, &ex[3]);
    rounds_to("the slackest share", us, &ex[4]);
    rounds_to("the depth", depth, &ex[5]);
    rounds_to("the end's tension", ea * (s1 / l0 - 1.0), &ex[6]);
    // the batch's numbers, as the page states them, each from the scene
    rounds_to("the stowed stretch", stretch0, "1.15");
    rounds_to("the extended stretch", s1 / l0, "1.28");
    let page = flat(&page());
    let at_recipe = page
        .find("### A twisted sleeve, whole")
        .expect("building-scenes.md has the recipe \"A twisted sleeve, whole\"");
    let recipe = &page[at_recipe..];
    let recipe = &recipe[..recipe[4..].find("## ").map_or(recipe.len(), |e| e + 4)];
    for said in [
        "`examples/12-sheath/`".to_string(),
        format!("r = {:.2} mm", r * 1000.0),
        format!("{u1:.3} to {u2:.3} of the stroke"),
        format!("{:.1} mm deep at {us:.3}", depth * 1000.0),
        // the ring's holding torque stowed, T r^2 theta / P
        format!("= {:.4} N m", t0 * r * r * theta0 / p0),
    ] {
        assert!(
            recipe.contains(&said),
            "building-scenes.md's \"A twisted sleeve, whole\" does not say {said:?}"
        );
    }
    println!(
        "12-sheath: r {:.2} mm, P0 {p0:.7} m, L0 {l0:.7} m, slack from {u1:.4} to {u2:.4} of the \
         stroke, {:.2} mm deep at {us:.4}; the end's stretch {:.4}",
        r * 1000.0,
        depth * 1000.0,
        s1 / l0
    );
}

/// The `point` of the cord's node `k`, as numbers.
fn common_point(cord: &Json, k: usize) -> Vec<f64> {
    let Json::Array(xs) = at(cord, &["nodes", &k.to_string(), "point"]) else {
        panic!("a point")
    };
    xs.iter().map(|x| x.as_f64().unwrap()).collect()
}

// -- rung K.9 (1.10.0): the sheath on its core, derived from its scene ---------------------------

/// The scene's cord `name`.
fn cord<'a>(sc: &'a Json, name: &str) -> &'a Json {
    let Json::Array(cs) = at(sc, &["tendons", "cables"]) else {
        panic!("a list of cables")
    };
    cs.iter()
        .find(|c| c.get("name").and_then(Json::as_str) == Some(name))
        .unwrap_or_else(|| panic!("no cable {name}"))
}

/// The friction table's mu for a pair of materials.
fn table_mu(sc: &Json, a: &str, b: &str) -> f64 {
    let Json::Array(rows) = at(sc, &["friction"]) else {
        panic!("a friction table")
    };
    rows.iter()
        .find_map(|r| {
            let (x, y) = (at(r, &["0"]).as_str()?, at(r, &["1"]).as_str()?);
            ((x, y) == (a, b) || (x, y) == (b, a)).then(|| f(r, &["2"]))
        })
        .unwrap_or_else(|| panic!("no friction row for {a} and {b}"))
}

/// docs/examples/13-sheath-core: each runner at rest presses on the stack
/// by the half segment either side of it, `T0 r phi^2 / (2 P)` twice
/// (rung K.0 section 4: a fibre of tension T at helix angle a presses by
/// `T sin^2(a) / r` a unit length, `T r phi^2 / P` over a segment), so the
/// bearing runner adds `mu N` to the strings' via, mu the via's own pair's;
/// the bunch's middle is half runner 1's laid place (it never moves); and
/// the README's runner count is the smallest M of its table whose centroid
/// moves less than the place claim's tolerance from 2M's (the pass line's
/// rule, draft question 4), M the scene's segment count.
#[test]
#[expect(
    clippy::many_single_char_names,
    clippy::too_many_lines,
    clippy::cast_precision_loss,
    reason = "the pressure's closed form in its symbols, as the page writes it; one example's \
              derivation read whole; a runner's index (under 100) as a count of spacings"
)]
fn the_sheath_cores_pressure_bunch_and_runner_count_are_derived_from_its_scene() {
    let name = "13-sheath-core";
    let (sc, ex) = scene_and_expects(name);
    let sleeve = cord(&sc, "sleeve");
    let Json::Array(nodes) = at(sleeve, &["nodes"]) else {
        panic!("nodes")
    };
    let m = nodes.len() - 1;
    let tw = at(sleeve, &["nodes", "0", "twist"]);
    let (r, n) = (f(tw, &["radius"]), f(tw, &["turns"]));
    let t0 = f(sleeve, &["pretension"]);
    let ea = f(sleeve, &["EA"]);
    // every segment laid alike: the same turns, runners evenly spaced along the guide's axis
    let s = f(sleeve, &["nodes", "1", "point", "2"]);
    for (k, nd) in nodes.iter().enumerate().take(m).skip(1) {
        assert_eq!(f(nd, &["twist", "turns"]), n, "runner {k}'s turns");
        assert!(
            (f(nd, &["point", "2"]) - s * k as f64).abs() < 1e-12,
            "runner {k} laid at k S"
        );
    }
    let phi = std::f64::consts::TAU * n;
    let p = s.hypot(r * phi);
    let normal = t0 * r * phi * phi / p;
    // the bearing runner and the via it bears on, its mu the strings' pair's with the stack
    let (k, bearer) = nodes
        .iter()
        .enumerate()
        .find(|(_, nd)| nd.get("bears_on").is_some())
        .expect("a runner bears on the strings");
    assert_eq!(
        at(bearer, &["bears_on", "0", "cable"]).as_str(),
        Some("strings")
    );
    let strings = cord(&sc, "strings");
    let via = at(strings, &["nodes", "1"]);
    assert_eq!(at(via, &["type"]).as_str(), Some("via"));
    let body = at(via, &["body"]).as_str().unwrap();
    let material = |b: &str| {
        let Json::Array(bs) = at(&sc, &["bodies"]) else {
            panic!("bodies")
        };
        bs.iter()
            .find(|x| x.get("name").and_then(Json::as_str) == Some(b))
            .and_then(|x| x.get("material").and_then(Json::as_str))
            .unwrap()
            .to_string()
    };
    let mu = table_mu(
        &sc,
        at(strings, &["material"]).as_str().unwrap(),
        &material(body),
    );
    // the claims, in claims.json's order
    rounds_to("a runner's pressure at rest", normal, &ex[0]);
    rounds_to("the friction added to the via", mu * normal, &ex[1]);
    rounds_to("the bunch's middle", s / 2.0, &ex[3]);
    let claims = std::fs::read_to_string(examples_dir().join(name).join("claims.json")).unwrap();
    for said in [
        format!("{t0} x {r} x {phi:.6}^2 / {p:.7}"),
        format!("runner {k}, which bears"),
        format!("{mu} x {normal:.5}"),
        format!("rest length of {:.6} m", p / (1.0 + t0 / ea)),
        format!("from its lay at {s} m"),
        format!("runner {}, laid at {:.5} m", m - 1, s * (m - 1) as f64),
    ] {
        assert!(
            claims.contains(&said),
            "{name}/claims.json does not say {said:?}"
        );
    }
    // the runner count: the README's table and the place claim's tolerance
    let tol: f64 = {
        let c = loads(&claims).unwrap();
        let Some(Json::Array(cs)) = c.get("claims") else {
            panic!("claims")
        };
        number(&cs[3], "tol").1
    };
    let readme = std::fs::read_to_string(examples_dir().join(name).join("README.md")).unwrap();
    let rows: Vec<(usize, Option<f64>)> = readme
        .lines()
        .filter_map(|l| {
            let cells: Vec<&str> = l.split('|').map(str::trim).collect();
            let mm: usize = cells.get(1)?.parse().ok()?;
            Some((mm, cells.get(4)?.parse().ok()))
        })
        .collect();
    let ms: Vec<usize> = rows.iter().map(|r| r.0).collect();
    assert_eq!(ms, [4, 8, 16, 32, 64], "the README's runner-count table");
    let chosen = rows
        .iter()
        .find(|(_, d)| d.is_some_and(|d| d < tol))
        .map(|r| r.0)
        .expect("an M whose centroid settles within the tolerance");
    assert_eq!(chosen, m, "the scene's segment count is the rule's M");
    assert!(
        readme.contains(&format!("**The example uses M = {m}.**"))
            && readme.contains(&format!("{} mm", tol * 1000.0)),
        "the README states the M and the tolerance"
    );
    println!(
        "13-sheath-core: M {m}, S {s} m, phi {phi:.6} rad, P {p:.7} m, N {normal:.5} N, mu N \
         {:.5} N (runner {k}), the bunch's middle {} m within {tol} m",
        mu * normal,
        s / 2.0
    );
}

// -- rung U.8 (1.12.0): the gearbox's example, derived from its scene ---------------------------

/// `docs/examples/14-gearbox/README.md`, read once.
fn gearbox_readme() -> String {
    std::fs::read_to_string(examples_dir().join("14-gearbox").join("README.md")).unwrap()
}

/// The pitch radii's ratio of a coupling named `name` of the scene, two
/// hinges meshing outside on parallel axes laid the radii's sum apart (the
/// reader's rule, `model.md`'s "Couplings": `-(r_a / r_b)`), with its
/// efficiency.
fn stage(sc: &Json, index: usize, name: &str, from: &str, to: &str) -> (f64, f64) {
    let mesh = at(sc, &["tendons", "couplings", &index.to_string()]);
    assert_eq!(at(mesh, &["name"]).as_str(), Some(name));
    assert_eq!(
        (
            at(mesh, &["body_a"]).as_str(),
            at(mesh, &["body_b"]).as_str()
        ),
        (Some(from), Some(to)),
        "{name}: its bodies"
    );
    let (ra, rb) = (f(mesh, &["pitch_radius_a"]), f(mesh, &["pitch_radius_b"]));
    let body = |n: &str| {
        let Json::Array(bs) = at(sc, &["bodies"]) else {
            panic!("no bodies")
        };
        bs.iter()
            .find(|x| x.get("name").and_then(Json::as_str) == Some(n))
            .unwrap_or_else(|| panic!("no body {n}"))
            .clone()
    };
    let (pa, pb) = (body(from), body(to));
    assert_eq!(
        at(&pa, &["axis"]),
        at(&pb, &["axis"]),
        "{name}: parallel axes"
    );
    let dist = (0..3)
        .map(|axis: usize| {
            let axis = axis.to_string();
            f(&pb, &["position", &axis]) - f(&pa, &["position", &axis])
        })
        .map(|d| d * d)
        .sum::<f64>()
        .sqrt();
    assert!(
        (dist - (ra + rb)).abs() < 1e-12,
        "{name}: laid at the radii's sum (outside), {dist} m"
    );
    (-(ra / rb), f(mesh, &["efficiency"]))
}

/// docs/examples/14-gearbox: at the steady speed every mesh slips forward,
/// each stage's loss row at its bound (`model.md`, "Couplings"), so from
/// the load back to the motor the drum's torque is m g `r_d`, the motor's
/// `T_m` = m g `r_d` / (G `eta_1` `eta_2`), its speed where its line meets
/// that, `w_m` = `w_0` (1 - `T_m` / `T_s`), the load's v = `r_d` `w_m` / G, and the
/// meshes' loss (1 / (`eta_1` `eta_2`) - 1) m g v, every number from the
/// scene and held to `claims.json` as written and to the README.  The
/// start's transient: the motor line's slope k = `T_s` / `w_0` against the
/// train's inertia carried to the motor, I = `I_m` + `rho_1`^2 (`I_l` + `rho_2`^2
/// (`I_d` + m `r_d`^2) / `eta_2`) / `eta_1`, decays under backward Euler as (1 + h
/// / tau)^-N, tau = I / k; what it leaves at 1 s and at 0.9 s (the loss's
/// window) is held at a tenth of each claim's tolerance or under (a guard:
/// a heavier drum or a later window would fail here, not drift).  The held
/// variant's two thresholds (lifting and back-driving) are derived too.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "the gearbox's derivation in the README's order, one number after another"
)]
fn the_gearboxs_operating_point_is_derived_from_its_scene() {
    let name = "14-gearbox";
    let (sc, ex) = scene_and_expects(name);
    let readme = flat(&gearbox_readme());
    let page = flat(&page());
    let drive = at(&sc, &["drives", "0"]);
    assert_eq!(at(drive, &["body"]).as_str(), Some("Motor"));
    let (ts, w0) = (f(drive, &["stall_torque"]), f(drive, &["noload_speed"]));
    let (rho1, eta1) = stage(&sc, 0, "first", "Motor", "Layshaft");
    let (rho2, eta2) = stage(&sc, 1, "second", "Layshaft", "Drum");
    let rope = at(&sc, &["tendons", "couplings", "2"]);
    assert_eq!(
        (
            at(rope, &["body_a"]).as_str(),
            at(rope, &["body_b"]).as_str()
        ),
        (Some("Drum"), Some("Load"))
    );
    assert!(
        rope.get("efficiency").is_none(),
        "the rope is an ideal mesh"
    );
    let rd = f(rope, &["pitch_radius_a"]);
    let m = f(&sc, &["bodies", "5", "mass"]);
    let g = -f(&sc, &["scenario", "gravity", "2"]);
    let inertia = |k: &str| f(&sc, &["bodies", k, "inertia", "0", "0"]);
    let (im, il, id) = (inertia("2"), inertia("3"), inertia("4"));
    let t_end = f(&sc, &["scenario", "duration"]);
    assert!(
        at(&sc, &["tendons"]).get("settings").is_none(),
        "the step is the default"
    );
    let h = involve_geom::consts::STEP;
    // the operating point
    let gr = 1.0 / (rho1 * rho2);
    assert!(
        gr > 0.0,
        "the two reversals cancel: the drum turns the motor's way"
    );
    let eta = eta1 * eta2;
    let t_out = m * g * rd;
    let t_m = t_out / (gr * eta);
    assert!(t_m < ts, "the motor lifts the load");
    let w_m = w0 * (1.0 - t_m / ts);
    let v = rd * w_m / gr;
    let p_out = m * g * v;
    let p_in = t_m * w_m;
    let loss = (1.0 / eta - 1.0) * p_out;
    assert!(
        (p_in - p_out - loss).abs() < 1e-12,
        "the loss is what the motor gives less what the load gets"
    );
    // the claims, in claims.json's order
    rounds_to("the output torque", t_out, &ex[0]);
    rounds_to("the motor's torque", t_m, &ex[1]);
    rounds_to("the motor's speed", w_m, &ex[2]);
    rounds_to("the load's speed", v, &ex[3]);
    rounds_to("the meshes' loss", loss, &ex[4]);
    rounds_to("the efficiency", eta, &ex[5]);
    // the start's transient, at the end and at the loss's window
    let tau =
        (im + rho1 * rho1 * (il + rho2 * rho2 * (id + m * rd * rd) / eta2) / eta1) / (ts / w0);
    let left = |t: f64| (1.0 + h / tau).powf(-(t / h).round());
    let claims_json =
        loads(&std::fs::read_to_string(examples_dir().join(name).join("claims.json")).unwrap())
            .unwrap();
    let Some(Json::Array(cs)) = claims_json.get("claims") else {
        panic!("{name}: no claims")
    };
    // the loss's window opens where its claim reads `slide` (rung U.9, U.8's verifier's note 7:
    // read from claims.json, not typed)
    let window: f64 = {
        let of = at(&cs[4], &["of"]).as_str().unwrap();
        let (_, rest) = of.split_once("@t=").unwrap();
        rest.split(')').next().unwrap().parse().unwrap()
    };
    let tols: Vec<f64> = cs.iter().map(|c| number(c, "tol").1).collect();
    let values = [t_out, t_m, w_m, v, loss, eta];
    for (k, (x, tol)) in values.iter().zip(&tols).enumerate() {
        // the loss is read from the window's start on, the rest at the end
        let share = if k == 4 { left(window) } else { left(t_end) };
        assert!(
            x.abs() * share * 10.0 <= *tol,
            "{name}: claim {k}'s transient leaves {} of its {x}, over a tenth of its tolerance {tol}",
            x.abs() * share
        );
        let written: f64 = ex[k].parse().unwrap();
        assert!(
            (written - x).abs() < *tol,
            "{name}: claim {k} written {written} for {x}, its rounding over its tolerance {tol}"
        );
    }
    // the held variant: too weak to lift through the locking stage, and back-driven at 0.9 the
    // gearbox would bring the motor more than its stall
    // the variant's two numbers as it writes them into the scene (rung U.9, U.8's verifier's
    // note 7): the weak motor's stall torque and the locking stage's efficiency
    let Some(Json::Array(variants)) = claims_json.get("variants") else {
        panic!("{name}: no variants")
    };
    let replaced = |k: &str| {
        let Some(Json::Array(rs)) = variants[0].get("replace") else {
            panic!("{name}: the held variant replaces nothing")
        };
        let mut new = rs.iter().skip(1).step_by(2).map(|r| r.as_str().unwrap());
        let found = new
            .find_map(|r| r.strip_prefix(&format!("\"{k}\": ")))
            .unwrap_or_else(|| panic!("{name}: the held variant sets no {k}"));
        found
            .split(|ch: char| ch != '.' && !ch.is_ascii_digit())
            .next()
            .unwrap()
            .parse::<f64>()
            .unwrap()
    };
    let (weak, locking) = (replaced("stall_torque"), replaced("efficiency"));
    let back = |e: f64| 2.0 - 1.0 / e;
    assert!(
        back(locking) < 0.0 && back(eta2) > 0.0,
        "{locking} locks, {eta2} does not"
    );
    // the README squares the back-driven share: both stages at one efficiency
    assert!(
        (eta1 - eta2).abs() < f64::EPSILON,
        "{eta1} and {eta2}: the README's ^2"
    );
    let lift_needs = t_out / (gr * eta1 * locking);
    let brought = t_out * back(eta1) * back(eta2) / gr;
    assert!(
        lift_needs > weak && brought > weak,
        "the weak motor neither lifts nor holds at 0.9"
    );
    // Rust writes an exponent bare (e-6); the README as a reader expects it (e-06)
    let two = |x: String| {
        let (mant, exp) = x.split_once("e-").unwrap();
        format!("{mant}e-{exp:0>2}")
    };
    let inertia = tau * ts / w0;
    let (left_end, left_window, back) = (left(t_end), left(window), back(eta1));
    for said in [
        format!("m g r_d = {m} x {g} x {rd} = {t_out:.4} N m"),
        format!("{t_out:.4} / ({gr} x {eta:.2}) = {t_m:.8} N m"),
        format!("{w0} x (1 - {t_m:.8} / {ts}) = {w_m:.4} rad/s"),
        format!("The drum turns w_m / G = {:.5} rad/s", w_m / gr),
        format!("{rd} x {w_m:.4} / {gr} = {v:.7} m/s"),
        format!("m g v = {p_out:.6} W"),
        format!("T_m w_m = {p_in:.6} W"),
        format!("(1 / (eta_1 eta_2) - 1) m g v = {loss:.6} W"),
        format!("= {} kg m^2", two(format!("{inertia:.6e}"))),
        format!("tau = I / k = {tau:.5} s"),
        format!("{} of it", two(format!("{left_end:.1e}"))),
        format!(
            "at 0.9 s, where the loss's window opens, {}",
            two(format!("{left_window:.1e}"))
        ),
        format!("{t_out:.4} x {back:.6}^2 / {gr} = {brought:.8} N m"),
        format!("{t_out:.4} / ({gr} x {eta1} x {locking}) = {lift_needs:.7} N m"),
    ] {
        assert!(
            readme.contains(&said),
            "{name}/README.md does not say {said:?}"
        );
    }
    for said in [
        format!("2 - 1 / {eta1} = {back:.6}"),
        format!("{t_out:.4} x {back:.6}^2 / {gr} = {brought:.8} N m"),
    ] {
        assert!(
            page.contains(&said),
            "building-scenes.md does not say {said:?}"
        );
    }
    println!(
        "14-gearbox: G {gr}, eta {eta}, T_out {t_out} N m, T_m {t_m:.10} N m, w_m {w_m:.6} rad/s, \
         v {v:.9} m/s, loss {loss:.9} W; tau {tau:.6} s, left at T {:.2e}, at the window {:.2e}; \
         the weak motor {weak} N m against lifting {lift_needs:.7} and back-driven {brought:.8}",
        left(t_end),
        left(window)
    );
}

// -- rung W.8 (1.13.0): the linkage's example, derived from its scene ----------------------------

/// The scene's body named `name`.
fn body_of<'a>(sc: &'a Json, name: &str) -> &'a Json {
    let Json::Array(bs) = at(sc, &["bodies"]) else {
        panic!("no bodies")
    };
    bs.iter()
        .find(|x| x.get("name").and_then(Json::as_str) == Some(name))
        .unwrap_or_else(|| panic!("no body {name}"))
}

/// A body's in-plane triple `key` (`position`, `com`) as x, y, with its z
/// held to zero: the linkage lies in the plane z = 0.
fn planar(b: &Json, key: &str) -> [f64; 2] {
    let Some(Json::Array(xs)) = b.get(key) else {
        return [0.0, 0.0];
    };
    let v: Vec<f64> = xs.iter().map(|x| x.as_f64().unwrap()).collect();
    assert_eq!(v[2], 0.0, "{key} lies in the plane z = 0");
    [v[0], v[1]]
}

fn cross2(u: [f64; 2], v: [f64; 2]) -> f64 {
    u[0] * v[1] - u[1] * v[0]
}

fn sub2(u: [f64; 2], v: [f64; 2]) -> [f64; 2] {
    [u[0] - v[0], u[1] - v[1]]
}

fn norm2(u: [f64; 2]) -> f64 {
    u[0].hypot(u[1])
}

fn turn2(u: [f64; 2], t: f64) -> [f64; 2] {
    let (s, c) = t.sin_cos();
    [u[0] * c - u[1] * s, u[0] * s + u[1] * c]
}

/// The crank-rocker of `docs/examples/15-linkage`, read from its scene: the
/// crank's pivot at the origin, its tip A (the coupler's hinge), the pin B
/// joining the coupler to the rocker, the rocker's pivot `o4`; each moving
/// link's mass, its inertia about the hinges' axis z and its centre of mass
/// in its own frame; the load `p` at B; the motor's line.
struct FourBar {
    a: f64,
    b: f64,
    c: f64,
    d: f64,
    /// the crank's angle at the lay, and the sign of the pin's branch
    lay: f64,
    branch: f64,
    o4: [f64; 2],
    p: [f64; 2],
    crank: (f64, f64, [f64; 2]),
    coupler: (f64, f64, [f64; 2]),
    rocker: (f64, f64, [f64; 2]),
    /// the coupler's angle at the lay
    phi0: f64,
    ts: f64,
    w0: f64,
}

/// A step of the second differences in the crank's angle (rad): their
/// truncation, h^2 times the fourth derivative, and their rounding, eps
/// over h^2 of a number near one, both far under the claims' tolerances.
const KIN_H: f64 = 1e-4;

impl FourBar {
    fn read(sc: &Json) -> FourBar {
        for n in ["Crank", "Coupler", "Rocker"] {
            let b = body_of(sc, n);
            assert_eq!(at(b, &["kind"]).as_str(), Some("hinge"), "{n} is a hinge");
            assert_eq!(
                (0..3)
                    .map(|k| f(b, &["axis", &k.to_string()]))
                    .collect::<Vec<_>>(),
                vec![0.0, 0.0, 1.0],
                "{n} turns about z"
            );
        }
        // gravity along the hinges' axes: it does no work on the loop, the hinges hold it
        assert_eq!(f(sc, &["scenario", "gravity", "0"]), 0.0);
        assert_eq!(f(sc, &["scenario", "gravity", "1"]), 0.0);
        let (crank, coupler, rocker) = (
            body_of(sc, "Crank"),
            body_of(sc, "Coupler"),
            body_of(sc, "Rocker"),
        );
        assert_eq!(at(coupler, &["parent"]).as_str(), Some("Crank"));
        assert_eq!(planar(crank, "position"), [0.0, 0.0], "the crank's pivot");
        let tip = planar(coupler, "position");
        let o4 = planar(rocker, "position");
        let pin = at(sc, &["tendons", "pins", "0"]);
        assert_eq!(
            (at(pin, &["body_a"]).as_str(), at(pin, &["body_b"]).as_str()),
            (Some("Coupler"), Some("Rocker"))
        );
        let (pa, pb) = (planar(pin, "point_a"), planar(pin, "point_b"));
        let pin_at = [tip[0] + pa[0], tip[1] + pa[1]];
        assert!(
            norm2(sub2(pin_at, [o4[0] + pb[0], o4[1] + pb[1]])) < 1e-15,
            "the scene is drawn closed: the pin's two points meet"
        );
        // the load: a constant force in the world at the pin's point on the rocker
        let load = at(sc, &["scenario", "loads", "0"]);
        assert_eq!(at(load, &["body"]).as_str(), Some("Rocker"));
        assert_eq!(planar(load, "point"), pb, "the load acts at the pin");
        let Json::Array(rows) = at(load, &["force"]) else {
            panic!("the load's table")
        };
        let row = |r: &Json| (1..4).map(|k| f(r, &[&k.to_string()])).collect::<Vec<_>>();
        assert!(
            rows.iter().all(|r| row(r) == row(&rows[0])),
            "the load is constant"
        );
        let p = row(&rows[0]);
        assert_eq!(p[2], 0.0, "the load lies in the plane");
        let link = |b: &Json| {
            (
                f(b, &["mass"]),
                f(b, &["inertia", "2", "2"]),
                planar(b, "com"),
            )
        };
        let drive = at(sc, &["drives", "0"]);
        assert_eq!(
            (at(drive, &["body"]).as_str(), at(drive, &["type"]).as_str()),
            (Some("Crank"), Some("motor"))
        );
        let mut fb = FourBar {
            a: norm2(tip),
            b: norm2(pa),
            c: norm2(pb),
            d: norm2(o4),
            lay: tip[1].atan2(tip[0]),
            branch: 1.0,
            o4,
            p: [p[0], p[1]],
            crank: link(crank),
            coupler: link(coupler),
            rocker: link(rocker),
            phi0: pa[1].atan2(pa[0]),
            ts: f(drive, &["stall_torque"]),
            w0: f(drive, &["noload_speed"]),
        };
        assert_eq!(o4[1], 0.0, "the frame's line is x");
        // the branch the scene is drawn on
        if norm2(sub2(fb.kin(0.0).1, pin_at)) > 1e-12 {
            fb.branch = -1.0;
        }
        assert!(
            norm2(sub2(fb.kin(0.0).1, pin_at)) < 1e-12,
            "the lay is on a branch"
        );
        fb
    }

    /// At the crank's turn `th` from the lay: A, B, the coupler's angle and
    /// the rocker's (each B's direction from its link's hinge).
    #[expect(
        clippy::many_single_char_names,
        reason = "the four-bar's points and lengths, named as on the README's figure"
    )]
    fn kin(&self, th: f64) -> ([f64; 2], [f64; 2], f64, f64) {
        let (s, c) = (th + self.lay).sin_cos();
        let a = [self.a * c, self.a * s];
        let to = sub2(self.o4, a);
        let l = norm2(to);
        let gam = ((self.b * self.b + l * l - self.c * self.c) / (2.0 * self.b * l)).acos();
        let ang = to[1].atan2(to[0]) + self.branch * gam;
        let b = [a[0] + self.b * ang.cos(), a[1] + self.b * ang.sin()];
        let r = sub2(b, self.o4);
        (a, b, ang, r[1].atan2(r[0]))
    }

    /// The coupler's centre of mass in the world at `th`.
    fn coupler_com(&self, th: f64) -> [f64; 2] {
        let (a, _, phi, _) = self.kin(th);
        let g = turn2(self.coupler.2, phi - self.phi0);
        [a[0] + g[0], a[1] + g[1]]
    }

    /// The force on the coupler at the pin and the motor's torque, the
    /// crank turning at `w` and speeding up at `al`: the rocker's moment
    /// about its pivot, `(B - O4) x (P - F) = I_O4 alpha_r`, and the
    /// coupler's about its moving hinge A, `(B - A) x F = I_c alpha_c + (G -
    /// A) x m_c a_G` (each link's accelerations its positions' derivatives in
    /// the crank's angle times `w^2`, and their first times `al`); the
    /// crank's, `T = I_O2 al + A x (m_c a_G - F)`.
    fn reaction(&self, th: f64, w: f64, al: f64) -> ([f64; 2], f64) {
        let h = KIN_H;
        let acc = |g: &dyn Fn(f64) -> f64| {
            let (lo, mid, hi) = (g(th - h), g(th), g(th + h));
            (hi - 2.0 * mid + lo) / (h * h) * w * w + (hi - lo) / (2.0 * h) * al
        };
        let (a, b, _, _) = self.kin(th);
        let al_c = acc(&|t| self.kin(t).2);
        let al_r = acc(&|t| self.kin(t).3);
        let ag = [
            acc(&|t| self.coupler_com(t)[0]),
            acc(&|t| self.coupler_com(t)[1]),
        ];
        let (mc, ic, _) = self.coupler;
        let (mr, ir, gr) = self.rocker;
        let (mk, ik, gk) = self.crank;
        let i_o4 = ir + mr * (gr[0] * gr[0] + gr[1] * gr[1]);
        let i_o2 = ik + mk * (gk[0] * gk[0] + gk[1] * gk[1]);
        let (rb, rab, rag) = (sub2(b, self.o4), sub2(b, a), sub2(self.coupler_com(th), a));
        // rb x F = rb x P - I_O4 al_r ; rab x F = I_c al_c + m_c rag x a_G
        let (a11, a12, r1) = (-rb[1], rb[0], cross2(rb, self.p) - i_o4 * al_r);
        let (a21, a22, r2) = (-rab[1], rab[0], ic * al_c + mc * cross2(rag, ag));
        let det = a11 * a22 - a12 * a21;
        let force = [(r1 * a22 - a12 * r2) / det, (a11 * r2 - a21 * r1) / det];
        let fa = [mc * ag[0] - force[0], mc * ag[1] - force[1]];
        (force, i_o2 * al + cross2(a, fa))
    }

    /// The linkage's inertia at the crank at `th`: its kinetic energy at a
    /// unit speed of the crank, twice over, `I_O2 + I_c phi'^2 + m_c |G'|^2 +
    /// I_O4 psi'^2` (each `'` a derivative in the crank's angle).
    fn inertia(&self, th: f64) -> f64 {
        let h = KIN_H;
        let d1 = |g: &dyn Fn(f64) -> f64| (g(th + h) - g(th - h)) / (2.0 * h);
        let (mk, ik, gk) = self.crank;
        let (mc, ic, _) = self.coupler;
        let (mr, ir, gr) = self.rocker;
        let phi = d1(&|t| self.kin(t).2);
        let psi = d1(&|t| self.kin(t).3);
        let gx = d1(&|t| self.coupler_com(t)[0]);
        let gy = d1(&|t| self.coupler_com(t)[1]);
        ik + mk * (gk[0] * gk[0] + gk[1] * gk[1])
            + ic * phi * phi
            + mc * (gx * gx + gy * gy)
            + (ir + mr * (gr[0] * gr[0] + gr[1] * gr[1])) * psi * psi
    }

    /// The crank's speed at `th` where the motor's line meets the torque
    /// the linkage asks at that speed (its acceleration's share left out:
    /// a second order here), a fixed point reached in a few rounds: the
    /// motor's line is steep against the load's torque.
    fn speed(&self, th: f64) -> f64 {
        let mut w = self.w0;
        for _ in 0..16 {
            w = self.w0 * (1.0 - self.reaction(th, w, 0.0).1 / self.ts);
        }
        w
    }

    /// The pin's reaction's size at `th`: quasi-static (no link's inertia)
    /// or with the crank's speed and acceleration on the motor's line.
    fn force(&self, th: f64, dynamic: bool) -> f64 {
        if !dynamic {
            return norm2(self.reaction(th, 0.0, 0.0).0);
        }
        let h = KIN_H;
        let w = self.speed(th);
        let al = w * (self.speed(th + h) - self.speed(th - h)) / (2.0 * h);
        norm2(self.reaction(th, w, al).0)
    }
}

/// `g`'s greatest over a turn: a grid of `n`, then a golden-section search
/// about its best, to a nanoradian. Returns (where, the value).
fn turn_max(g: &dyn Fn(f64) -> f64, n: u32) -> (f64, f64) {
    let step = std::f64::consts::TAU / f64::from(n);
    let best = (0..n)
        .map(|k| f64::from(k) * step)
        .max_by(|x, y| g(*x).total_cmp(&g(*y)))
        .unwrap();
    let (mut lo, mut hi) = (best - step, best + step);
    let r = (5f64.sqrt() - 1.0) / 2.0;
    while hi - lo > 1e-9 {
        let (x1, x2) = (hi - r * (hi - lo), lo + r * (hi - lo));
        if g(x1) < g(x2) {
            lo = x1;
        } else {
            hi = x2;
        }
    }
    let x = f64::midpoint(lo, hi);
    (x, g(x))
}

/// `g`'s second derivative at `x`.
fn second(g: &dyn Fn(f64) -> f64, x: f64) -> f64 {
    let h = 1e-3;
    (g(x + h) - 2.0 * g(x) + g(x - h)) / (h * h)
}

/// docs/examples/15-linkage: a crank-rocker four-bar (Grashof's s + l <=
/// p + q, the crank the shortest), driven by a motor, a constant load at
/// the rocker's pin. The rocker's sweep is the law of cosines at the two
/// poses where crank and coupler lie in one line; the pin's peak reaction
/// is the coupler's and the rocker's moment balance at each pose (Norton,
/// "Design of Machinery", the four-bar's force analysis), with each link's
/// inertia at the speed the motor's line gives there, maximised over a
/// turn. Every number from the scene, held to `claims.json` as written and
/// to the README; each claim's tolerance over the frames' sampling of its
/// extreme (half its curvature times half a frame's turn, squared) and
/// the written number's rounding.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "the linkage's derivation in the README's order, one number after another"
)]
fn the_linkages_sweep_and_peak_reaction_are_derived_from_its_scene() {
    let name = "15-linkage";
    let (sc, ex) = scene_and_expects(name);
    let readme =
        flat(&std::fs::read_to_string(examples_dir().join(name).join("README.md")).unwrap());
    let fb = FourBar::read(&sc);
    let (a, b, c, d) = (fb.a, fb.b, fb.c, fb.d);
    // Grashof: the shortest and the longest no longer than the other two, the crank the shortest
    let mut ls = [a, b, c, d];
    ls.sort_by(f64::total_cmp);
    assert!(ls[0] + ls[3] < ls[1] + ls[2], "Grashof's condition");
    assert_eq!(ls[0], a, "the crank is the shortest: a crank-rocker");
    // the sweep
    let ext = |r: f64| ((d * d + c * c - r * r) / (2.0 * d * c)).acos();
    let (open, folded) = (ext(b + a), ext(b - a));
    let sweep = open - folded;
    let psi = |t: f64| fb.kin(t).3;
    let (at_max, psi_max) = turn_max(&psi, 3600);
    let (at_min, neg_min) = turn_max(&|t| -psi(t), 3600);
    assert!(
        (psi_max + neg_min - sweep).abs() < 1e-9,
        "the turn's sweep {} is the closed form's {sweep}",
        psi_max + neg_min
    );
    // the peak, quasi-static and with the links' inertia
    let (qs_at, qs_peak) = turn_max(&|t| fb.force(t, false), 3600);
    let (peak_at, peak) = turn_max(&|t| fb.force(t, true), 3600);
    let speeds: Vec<f64> = (0..360)
        .map(|k| fb.speed(f64::from(k).to_radians()))
        .collect();
    let w_lo = speeds.iter().copied().fold(f64::INFINITY, f64::min);
    let w_hi = speeds.iter().copied().fold(0.0, f64::max);
    // the claims, in claims.json's order
    rounds_to("the rocker's sweep", sweep, &ex[0]);
    rounds_to("the pin's peak reaction", peak, &ex[1]);
    // each tolerance over the sampling of its extreme and the written rounding
    let rate = f(&sc, &["scenario", "output_rate"]);
    let half = w_hi / rate / 2.0;
    let claims_json =
        loads(&std::fs::read_to_string(examples_dir().join(name).join("claims.json")).unwrap())
            .unwrap();
    let Some(Json::Array(cs)) = claims_json.get("claims") else {
        panic!("{name}: no claims")
    };
    let tols: Vec<f64> = cs.iter().map(|c| number(c, "tol").1).collect();
    let sampled = [
        0.5 * (second(&psi, at_max).abs() + second(&psi, at_min).abs()) * half * half,
        0.5 * second(&|t| fb.force(t, true), peak_at).abs() * half * half,
    ];
    for (k, (x, bound)) in [sweep, peak].iter().zip(sampled).enumerate() {
        let written: f64 = ex[k].parse().unwrap();
        let off = (written - x).abs() + bound;
        assert!(
            2.0 * off <= tols[k],
            "{name}: claim {k}: rounding {} and sampling {bound} over half its tolerance {}",
            (written - x).abs(),
            tols[k]
        );
    }
    // the run covers a whole turn after the start: the least speed over the duration
    let t_end = f(&sc, &["scenario", "duration"]);
    assert!(
        w_lo * t_end > 2.0 * std::f64::consts::TAU,
        "{name}: two turns in the run"
    );
    // the start: the motor's line against the linkage's greatest inertia at the crank, its time
    // constant a small share of the time the crank takes to reach the peak's pose
    let i_most = (0..360)
        .map(|k| fb.inertia(f64::from(k).to_radians()))
        .fold(0.0, f64::max);
    let tau = i_most / (fb.ts / fb.w0);
    assert!(
        100.0 * tau < peak_at / w_hi,
        "{name}: the start's time constant {tau} s against the {} s to the peak's pose",
        peak_at / w_hi
    );
    // the transmission angle at the crank on the frame's line: mu_near with the crank pointing
    // at the rocker's pivot (A then d - a from O4), mu_far pointing away from it (d + a)
    let mu = |l: f64| {
        ((b * b + c * c - l * l) / (2.0 * b * c))
            .acos()
            .to_degrees()
    };
    let (mu_near, mu_far) = (mu(d - a), mu(d + a));
    let (s0, c0) = (fb.p[1], fb.p[0]);

    assert_eq!(s0, 0.0, "the load is along the frame's line");
    let deg = |x: f64| x.to_degrees();
    // which way the crank points at the peak, from A's distance to O4 there: the words the claim
    // and the README say it in are held to the pose, not written beside it (W.8, attempt 2's
    // pages said "away from" where the crank points at the pivot)
    let a_o4 = norm2(sub2(fb.o4, fb.kin(peak_at).0));
    let toward = if (a_o4 - (d - a)).abs() < (a_o4 - (d + a)).abs() {
        "at"
    } else {
        "away from"
    };
    let says = cs[1].get("says").and_then(Json::as_str).unwrap();
    let pose = format!(
        "{:.1} degrees past pointing straight {toward} the rocker's pivot",
        deg(peak_at)
    );
    assert!(
        says.contains(&pose),
        "{name}: claim 1 does not say {pose:?}"
    );
    // Rust writes an exponent bare (e-6); the README as a reader expects it (e-06)
    let two = |x: String| {
        let (mant, exp) = x.split_once("e-").unwrap();
        format!("{mant}e-{exp:0>2}")
    };
    println!(
        "15-linkage: a {a} b {b} c {c} d {d}; sweep {sweep:.9} rad ({:.4} deg) from {open:.7} and \
         {folded:.7}, sampled within {:.2e}; peak quasi-static {qs_peak:.7} N at {:.4} deg, with \
         the inertia {peak:.7} N at {:.4} deg, sampled within {:.2e}; speed {w_lo:.5} to {w_hi:.5} \
         rad/s; transmission {mu_near:.3} and {mu_far:.3} deg; inertia at the crank at most \
         {i_most:.3e} kg m^2, tau {tau:.2e} s",
        deg(sweep),
        sampled[0],
        deg(qs_at),
        deg(peak_at),
        sampled[1]
    );
    for said in [
        format!("d = {d} m"),
        format!("a = {a} m"),
        format!("b = {b} m"),
        format!("c = {c} m"),
        format!("s + l = {a} + {d} = {} m", a + d),
        format!("p + q = {b} + {c} = {} m", b + c),
        format!("{open:.7} rad ({:.3} degrees)", deg(open)),
        format!("{folded:.7} rad ({:.3} degrees)", deg(folded)),
        format!("{sweep:.7} rad, {:.3} degrees", deg(sweep)),
        format!("{} N", -c0),
        format!(
            "pointing at the rocker's pivot (A then d - a = {:.2} m from O4): {mu_near:.2} degrees",
            d - a
        ),
        format!(
            "{mu_far:.2} degrees with the crank pointing away from it (A then d + a = {:.2} m from \
             O4)",
            d + a
        ),
        format!("{qs_peak:.4} N at {:.3} degrees", deg(qs_at)),
        format!("{peak:.6} N at {:.3} degrees", deg(peak_at)),
        format!("{w_lo:.4} to {w_hi:.4} rad/s"),
        format!("{:.4} N", qs_peak - peak),
        format!(
            "{:.0} times the claim's tolerance",
            (qs_peak - peak) / tols[1]
        ),
        format!(
            "{} rad, the two extremes together",
            two(format!("{:.1e}", sampled[0]))
        ),
        format!("leaves {} N", two(format!("{:.1e}", sampled[1]))),
        format!(
            "rounded by {} N",
            two(format!(
                "{:.1e}",
                (ex[1].parse::<f64>().unwrap() - peak).abs()
            ))
        ),
        format!("{:.1} N m s", fb.ts / fb.w0),
        format!("{} kg m^2", two(format!("{i_most:.2e}"))),
        format!("tau = I / (T_s / w_0) = {} s", two(format!("{tau:.1e}"))),
        format!("{:.1} ms", 1000.0 * peak_at / w_hi),
    ] {
        assert!(
            readme.contains(&said),
            "{name}/README.md does not say {said:?}"
        );
    }
}

// -- rung X.8 (1.14.0): the lead screw's example, derived from its scene --------------------------

/// The claims of a variant `k` of an example, their `expect`s in order.
fn variant_expects(name: &str, k: usize) -> Vec<String> {
    let dir = examples_dir().join(name);
    let claims = loads(&std::fs::read_to_string(dir.join("claims.json")).unwrap()).unwrap();
    let Some(Json::Array(cs)) = at(&claims, &["variants", &k.to_string()]).get("claims") else {
        panic!("{name}: variant {k} has no claims")
    };
    cs.iter().map(|c| number(c, "expect").0).collect()
}

/// A lead screw's numbers, from its body and its thread's entry (the
/// square thread of Shigley's "the mechanics of power screws", the
/// ladder's `Screw` in `ladders.rs`, X.0-derive section d).
struct LeadScrew {
    /// The lead, m a turn.
    p: f64,
    /// The thread's mean radius, m.
    r: f64,
    /// The thread's coefficient (no flank angle: a square thread).
    mu: f64,
    /// The mass, kg, and the inertia about the axis, kg m^2.
    m: f64,
    i: f64,
    /// The weight, N.
    w: f64,
}

impl LeadScrew {
    /// The platform's screw from the scene, with the lead `p` (the scene's,
    /// or the variant's).
    fn read(sc: &Json, p: f64) -> LeadScrew {
        let body = body_of(sc, "Platform");
        assert_eq!(at(body, &["kind"]).as_str(), Some("screw"));
        assert_eq!(
            at(body, &["hand"]).as_str(),
            Some("right"),
            "a right hand: it rises turning +"
        );
        assert_eq!(
            [
                f(body, &["axis", "0"]),
                f(body, &["axis", "1"]),
                f(body, &["axis", "2"])
            ],
            [0.0, 0.0, 1.0],
            "its axis up"
        );
        let gravity = -f(sc, &["scenario", "gravity", "2"]);
        let thread = at(sc, &["tendons", "joints", "0"]);
        assert_eq!(at(thread, &["body"]).as_str(), Some("Platform"));
        assert!(thread.get("flank_angle").is_none(), "a square thread");
        let m = f(body, &["mass"]);
        LeadScrew {
            p,
            r: f(thread, &["radius"]),
            mu: f(thread, &["mu"]),
            m,
            i: f(body, &["inertia", "2", "2"]),
            w: m * gravity,
        }
    }

    fn lambda(&self) -> f64 {
        (self.p / (2.0 * std::f64::consts::PI * self.r)).atan()
    }

    fn phi(&self) -> f64 {
        self.mu.atan()
    }

    /// The generalised mass on the travel, m + I (2 pi / p)^2.
    fn gmass(&self) -> f64 {
        self.m + self.i * (2.0 * std::f64::consts::PI / self.p).powi(2)
    }

    /// The motor's slope on the travel, (`T_s` / w0) / (r tan(lambda))^2.
    fn slope(&self, ts: f64, w0: f64) -> f64 {
        ts / w0 / (self.r * self.lambda().tan()).powi(2)
    }

    /// The thread's share of the acceleration in its bound, `mu` cot(lambda)
    /// (m - I / r^2), added raising (the friction against +q) and taken off
    /// lowering.
    fn share(&self) -> f64 {
        self.mu / self.lambda().tan() * (self.m - self.i / (self.r * self.r))
    }
}

/// docs/examples/16-lead-screw: a motor lifts a platform on a lead screw
/// and the screw holds it when the duty drops, and a lid rests on its
/// torsion spring. The lift's torque, speed and time from rest (the
/// steady lift's time plus backward Euler's lag, 1 / kappa exactly), the
/// hold's friction torque, a coarser lead's fall, and the lid's rest
/// angle and moment, every number from the scene, held to `claims.json`
/// as written and to the README; each claim's transient asserted gone by
/// the frame it reads, at the default step.
#[test]
#[expect(
    clippy::too_many_lines,
    clippy::many_single_char_names,
    reason = "the example's derivation in the README's order, one number after another, its \
              quantities named as the README names them"
)]
fn the_lead_screws_lift_hold_and_lid_are_derived_from_its_scene() {
    use std::f64::consts::PI;
    let name = "16-lead-screw";
    let (sc, ex) = scene_and_expects(name);
    let readme =
        flat(&std::fs::read_to_string(examples_dir().join(name).join("README.md")).unwrap());
    let h = involve_geom::consts::STEP;
    assert!(
        sc.get("tendons").unwrap().get("settings").is_none(),
        "the default step"
    );
    let s = LeadScrew::read(&sc, f(body_of(&sc, "Platform"), &["pitch"]));
    let d = at(&sc, &["drives", "0"]);
    let (ts, w0) = (f(d, &["stall_torque"]), f(d, &["noload_speed"]));
    let duty: Vec<[f64; 2]> = (0..3)
        .map(|k| {
            let k = k.to_string();
            [f(d, &["duty", &k, "0"]), f(d, &["duty", &k, "1"])]
        })
        .collect();
    assert_eq!(
        (duty[0][1], duty[1][1], duty[2][1]),
        (1.0, 1.0, 0.0),
        "full duty, then none"
    );
    let (on_until, off_at) = (duty[1][0], duty[2][0]);
    let (l, ph) = (s.lambda(), s.phi());
    assert!(l < ph, "a self-locking thread");
    // the thread's Painleve bound: the slip unique (model.md, "Friction at a joint")
    let rho = s.i / (s.m * s.r * s.r);
    assert!(rho > l.tan() * (ph - l).tan() && rho < 1.0);
    // the lift
    let tau = s.w * s.r * (l + ph).tan();
    let eta = l.tan() / (l + ph).tan();
    let w = w0 * (1.0 - tau / ts);
    let v = s.p * w / (2.0 * PI);
    let b = s.slope(ts, w0);
    let m_up = s.gmass() + s.share();
    let kappa = b * (1.0 - s.mu * l.tan()) / m_up;
    let height = 0.01;
    let t_h = height / v + 1.0 / kappa;
    assert!(t_h < on_until, "the platform passes H while the duty is on");
    // the transient left at the speed's first read (1 s) and at the crossing
    let left = |t: f64, k: f64| (1.0 + h * k).powf(-t / h);
    assert!(left(1.0, kappa) < 1e-200, "the lift has settled by 1 s");
    assert!(left(t_h, kappa) * v / kappa < 1e-12, "and long before H");
    // the hold
    let hold = s.w * s.p / (2.0 * PI);
    let lower = s.w * s.r * (ph - l).tan();
    assert!(lower > 0.0, "lowering takes a torque: it holds");
    // the coarser lead's fall
    let ex_v = variant_expects(name, 0);
    let coarse = LeadScrew::read(&sc, 0.008);
    let (l2, m_down) = (coarse.lambda(), coarse.gmass() - coarse.share());
    assert!(l2 > ph, "the coarser lead back-drives");
    let drive = coarse.w * coarse.r * (l2 - ph).tan();
    let w_down = w0 * drive / ts;
    let v_down = coarse.p * w_down / (2.0 * PI);
    let kappa_down = coarse.slope(ts, w0) * (1.0 + coarse.mu * l2.tan()) / m_down;
    assert!(m_down > 0.0 && kappa_down > 0.0);
    assert!(
        left(3.0 - off_at, kappa_down) < 1e-100,
        "the fall is steady by 3 s"
    );
    // the lid
    let lid = body_of(&sc, "Lid");
    assert_eq!(
        [
            f(lid, &["axis", "0"]),
            f(lid, &["axis", "1"]),
            f(lid, &["axis", "2"])
        ],
        [0.0, -1.0, 0.0],
        "a positive q lifts its free end"
    );
    let sp = at(&sc, &["tendons", "springs", "0"]);
    assert_eq!(at(sp, &["joint"]).as_str(), Some("Lid"));
    let (k, c, rest) = (f(sp, &["stiffness"]), f(sp, &["damping"]), f(sp, &["rest"]));
    let (ml, dl) = (f(lid, &["mass"]), f(lid, &["com", "0"]));
    let g = -f(&sc, &["scenario", "gravity", "2"]);
    let mut th = rest;
    for _ in 0..50 {
        let fx = k * (rest - th) - ml * g * dl * th.cos();
        th -= fx / (-k + ml * g * dl * th.sin());
    }
    assert!((k * (rest - th) - ml * g * dl * th.cos()).abs() < 1e-15);
    let moment = k * (th - rest);
    let il = f(lid, &["inertia", "1", "1"]) + ml * dl * dl;
    let duration = f(&sc, &["scenario", "duration"]);
    assert!(
        (-c / (2.0 * il) * duration).exp() < 1e-20,
        "the lid has settled by the end"
    );
    // the claims, in claims.json's order
    rounds_to("the lift speed", v, &ex[0]);
    rounds_to("the time to H", t_h, &ex[1]);
    assert_eq!(ex[2], "0", "the hold: no drift");
    rounds_to("the hold's friction torque", hold, &ex[3]);
    rounds_to("the lid's rest angle", th, &ex[4]);
    rounds_to("the lid spring's moment", moment, &ex[5]);
    rounds_to("the coarser lead's fall", v_down, &ex_v[0]);
    let deg = f64::to_degrees;
    for said in [
        format!("p = {} m", s.p),
        format!("I = {:e} kg m^2", s.i),
        format!("mu = {}", s.mu),
        format!("r = {} m", s.r),
        format!(
            "lambda = atan(p / (2 pi r)) = {l:.7} rad ({:.3} degrees)",
            deg(l)
        ),
        format!("phi = atan(mu) = {ph:.7} rad ({:.3} degrees)", deg(ph)),
        format!("T_s = {ts} N m"),
        format!("w0 = {w0} rad/s"),
        format!("1 to {on_until} s, falls to 0 by {off_at} s"),
        format!("theta_rest = {rest} rad"),
        format!("W = m g = {} N", s.w),
        format!("W r tan(lambda + phi) = {tau:.7} N m"),
        format!("W p / (2 pi) = {hold:.8} N m lifts"),
        format!("tan(lambda) / tan(lambda + phi) is {eta:.6}"),
        format!("w = w0 (1 - tau / T_s) = {w:.5} rad/s"),
        format!("v = p w / (2 pi) = {v:.8} m/s"),
        format!("M = m + I (2 pi / p)^2 = {:.3} kg", s.gmass()),
        format!("(r tan(lambda))^2 = {b:.1} N s/m"),
        format!("M' = M + mu cot(lambda) (m - I / r^2) = {m_up:.3} kg"),
        format!("kappa = b (1 - mu tan(lambda)) / M' = {kappa:.3} /s"),
        format!("1 / kappa = {:.7} s", 1.0 / kappa),
        format!("H = {height} m at H / v + 1 / kappa = {t_h:.6} s"),
        format!("W r tan(phi - lambda) = {lower:.8} N m"),
        format!("W p / (2 pi) = {hold:.8} N m, and the platform"),
        format!("rho = I / (m r^2) = {rho:.3}"),
        format!(
            "tan(lambda) tan(phi - lambda) = {:.5}",
            l.tan() * (ph - l).tan()
        ),
        format!("(`pitch` {} m, the variant)", coarse.p),
        format!("= {l2:.7} rad ({:.3} degrees)", deg(l2)),
        format!("W r tan(lambda - phi) = {drive:.8} N m"),
        format!("p w / (2 pi) = {v_down:.8} m/s"),
        format!("b (1 + mu tan(lambda)) / M'' = {kappa_down:.3} /s"),
        format!("theta = {th:.6} rad ({:.2} degrees)", deg(th)),
        format!("k (theta - theta_rest) = {moment:.7} N m"),
        format!("k (0 - theta_rest) = {} N m", -k * rest),
        format!("I_l = {il:.5} kg m^2"),
    ] {
        assert!(
            readme.contains(&said),
            "{name}/README.md does not say {said:?}"
        );
    }
    // building-scenes.md's sketch and the design check's efficiency, from the same numbers
    let page = flat(&page());
    for said in [
        format!("({ts} N m at stall, {w0} rad/s with no load)"),
        format!(
            "turns an {} mm lead screw with a {} mm lead",
            2000.0 * s.r,
            1000.0 * s.p
        ),
        format!("carries a {} kg platform up. After {on_until} s", s.m),
        format!("the inertia about the axis (here {:e} kg m^2)", s.i),
        format!("pitch diameter, {} m)", s.r),
        format!("its raising efficiency, {:.1} %", 100.0 * eta),
    ] {
        assert!(
            page.contains(&said),
            "building-scenes.md (\"A lead screw, whole\") does not say {said:?}"
        );
    }
    println!(
        "{name}: lambda {l:.7} phi {ph:.7}; tau {tau:.7} N m, eta {eta:.6}, w {w:.5} rad/s, v \
         {v:.8} m/s; kappa {kappa:.3} /s, H at {t_h:.6} s; hold {hold:.8} N m, lowering {lower:.8} \
         N m; coarse fall {v_down:.8} m/s (kappa {kappa_down:.3}); lid {th:.6} rad, {moment:.7} N m"
    );
}

/// `body`'s guide `name`.
fn guide<'a>(sc: &'a Json, body: &str, name: &str) -> &'a Json {
    let Json::Array(gs) = at(body_of(sc, body), &["guides"]) else {
        panic!("{body} has no guides")
    };
    gs.iter()
        .find(|g| g.get("name").and_then(Json::as_str) == Some(name))
        .unwrap_or_else(|| panic!("{body} has no guide {name}"))
}

/// A guide's `key` triple (`point`, `normal`, `u`) of `body`'s guide `name`.
fn guide_of(sc: &Json, body: &str, name: &str, key: &str) -> [f64; 3] {
    let g = guide(sc, body, name);
    [0, 1, 2].map(|k| f(g, &[key, &k.to_string()]))
}

/// A body's triple `key` (`position`, `com`, `axis`), zero where left out.
fn triple(b: &Json, key: &str) -> [f64; 3] {
    if b.get(key).is_none() {
        return [0.0; 3];
    }
    [0, 1, 2].map(|k| f(b, &[key, &k.to_string()]))
}

/// docs/examples/17-latch: a spring-loaded hook holds a lid its spring
/// pushes open, and a motor ramping its torque from zero releases it. In
/// the plane y = 0, both hinges about -y (a positive turn opens each), the
/// opening moment of a force F at r from a hinge is `r_x F_z - r_z F_x`:
///
/// - the hold: the nose's friction line (along x) runs through the lid's
///   hinge (the nose at its height), so the lid's balance alone gives the
///   normal force, `N L = k theta_rest - m g d` (the lid spring's moment at
///   the closed pose less the weight's), whatever the stuck friction and
///   the seat share on the hook;
/// - the release: the hook leaves its seat where the motor's torque meets
///   the nose's closing moment N b, the tooth's friction mu N a (the
///   tooth slides along x as the hook opens, a below the pivot), the
///   spring's preload `k_h (0 - theta_h)` and the weight's `m_h g x_h`; the
///   motor at stall (the hook still) gives `T_s` times its duty, so the
///   read's tolerance is the ramp's torque over one output frame;
/// - the open lid: `k (theta_rest - theta) = m g (d cos(theta) + e sin(theta))`,
///   e the lid's centre of mass below its hinge's line, settled by the end
///   (the slower root of its overdamped swing from the duty's plateau on).
///
/// Every number from the scene, held to `claims.json` as written and to
/// the README.
#[test]
#[expect(
    clippy::too_many_lines,
    clippy::many_single_char_names,
    reason = "the example's derivation in the README's order, one number after another, its \
              quantities named as the README names them"
)]
fn the_latchs_hold_release_and_open_lid_are_derived_from_its_scene() {
    let name = "17-latch";
    let (sc, ex) = scene_and_expects(name);
    let dir = examples_dir().join(name);
    let readme = flat(&std::fs::read_to_string(dir.join("README.md")).unwrap());
    let claims = loads(&std::fs::read_to_string(dir.join("claims.json")).unwrap()).unwrap();
    assert!(
        sc.get("tendons").unwrap().get("settings").is_none(),
        "the default step"
    );
    let g = -f(&sc, &["scenario", "gravity", "2"]);
    assert_eq!(
        [
            f(&sc, &["scenario", "gravity", "0"]),
            f(&sc, &["scenario", "gravity", "1"])
        ],
        [0.0, 0.0],
        "gravity down z"
    );
    let (hook, lid) = (body_of(&sc, "Hook"), body_of(&sc, "Lid"));
    for b in [hook, lid] {
        assert_eq!(triple(b, "axis"), [0.0, -1.0, 0.0], "about -y");
        assert!(b.get("quaternion").is_none(), "laid in the world's frame");
    }
    // the contact: the lid's nose, a point, on the hook's tooth
    let c = at(&sc, &["scenario", "contacts", "0"]);
    assert_eq!(
        [
            at(c, &["body_a"]).as_str(),
            at(c, &["guide_a"]).as_str(),
            at(c, &["body_b"]).as_str(),
            at(c, &["guide_b"]).as_str()
        ],
        [Some("Lid"), Some("nose"), Some("Hook"), Some("tooth")]
    );
    let mu = f(c, &["mu"]);
    let (pl, ph) = (triple(lid, "position"), triple(hook, "position"));
    let nose = guide_of(&sc, "Lid", "nose", "point");
    let nose = [pl[0] + nose[0], pl[1] + nose[1], pl[2] + nose[2]];
    let tooth = guide_of(&sc, "Hook", "tooth", "point");
    let tooth_z = ph[2] + tooth[2];
    assert_eq!(nose[1], 0.0, "in the plane y = 0");
    assert!(
        (nose[2] - tooth_z).abs() < 1e-15,
        "the nose seated on the tooth"
    );
    assert_eq!(
        guide_of(&sc, "Hook", "tooth", "normal"),
        [0.0, 0.0, -1.0],
        "the tooth faces down onto the nose: N pushes the lid down, the hook up"
    );
    assert_eq!(
        guide_of(&sc, "Hook", "tooth", "u"),
        [1.0, 0.0, 0.0],
        "the tooth's friction along x (its frame's first direction; the second, y, moves nothing)"
    );
    // the hold: the lid's balance about its hinge
    assert_eq!(
        nose[2], pl[2],
        "the nose at the lid hinge's height: the friction's line through the hinge"
    );
    let l = nose[0] - pl[0];
    let sp = |k: usize| at(&sc, &["tendons", "springs", &k.to_string()]);
    let (hs, ls) = (sp(0), sp(1));
    assert_eq!(at(hs, &["joint"]).as_str(), Some("Hook"));
    assert_eq!(at(ls, &["joint"]).as_str(), Some("Lid"));
    let (k, c_l, rest) = (f(ls, &["stiffness"]), f(ls, &["damping"]), f(ls, &["rest"]));
    let (m, d, e) = (
        f(lid, &["mass"]),
        f(lid, &["com", "0"]),
        -f(lid, &["com", "2"]),
    );
    let n = (k * rest - m * g * d) / l;
    assert!(n > 0.0, "the spring lifts the lid against its weight");
    // the release: the hook's balance about its pivot as it starts to open
    let r = [nose[0] - ph[0], nose[2] - ph[2]];
    let moment = |rx: f64, rz: f64, fx: f64, fz: f64| rx * fz - rz * fx;
    let normal = moment(r[0], r[1], 0.0, n);
    assert!(normal < 0.0, "the nose's push closes the hook: it holds");
    // opening, the tooth at the nose moves (-r_z, r_x) a radian: along x by -r_z
    let slip = -r[1];
    assert!(
        slip > 0.0,
        "opening slides the tooth along +x past the nose"
    );
    let friction = moment(r[0], r[1], -mu * n, 0.0);
    let (a, b) = (-r[1], -r[0]);
    let (kh, th_h) = (f(hs, &["stiffness"]), f(hs, &["rest"]));
    assert!(th_h < 0.0, "the hook's spring preloaded onto its seat");
    let (mh, xh) = (f(hook, &["mass"]), f(hook, &["com", "0"]));
    let weight = moment(xh, f(hook, &["com", "2"]), 0.0, -mh * g);
    let release = -(normal + friction + kh * th_h + weight);
    assert!(
        (release - (n * (mu * a + b) - kh * th_h + mh * g * xh)).abs() < 1e-15,
        "the README's form"
    );
    let stops = at(&sc, &["scenario", "stops", "0"]);
    assert_eq!(at(stops, &["body_b"]).as_str(), Some("Hook"), "its seat");
    // the motor's ramp: T_s times a duty rising linearly from zero
    let dr = at(&sc, &["drives", "0"]);
    let ts = f(dr, &["stall_torque"]);
    let duty = |k: usize, j: usize| f(dr, &["duty", &k.to_string(), &j.to_string()]);
    assert_eq!((duty(0, 0), duty(0, 1)), (0.0, 0.0), "from zero");
    let (t_plateau, u_plateau) = (duty(1, 0), duty(1, 1));
    assert_eq!(duty(2, 1), u_plateau, "then held");
    let rate = ts * u_plateau / t_plateau;
    let t_release = release / rate;
    assert!(
        t_release > 0.35 && t_release < t_plateau,
        "released on the ramp, after the hold's reads (0.2 s, 0.35 s)"
    );
    let frame = 1.0 / f(&sc, &["scenario", "output_rate"]);
    let tol = number(at(&claims, &["claims", "2"]), "tol").1;
    assert!(
        (tol - rate * frame).abs() < 1e-18,
        "the release's tolerance is the ramp's torque over one frame"
    );
    // the hook clears the nose by the plateau: the tooth's end past it
    let lip = ph[0] + tooth[0] + f(guide(&sc, "Hook", "tooth"), &["u0"]) - nose[0];
    let clear_angle = -lip / a;
    assert!(clear_angle > 0.0, "the tooth's lip over the nose");
    let clear_torque = n * (mu * a + b) + kh * (clear_angle - th_h) + mh * g * xh;
    assert!(
        clear_torque < ts * u_plateau,
        "the plateau's torque turns the hook past the lip"
    );
    // the open lid
    let mut th = rest;
    for _ in 0..50 {
        let fx = k * (rest - th) - m * g * (d * th.cos() + e * th.sin());
        th -= fx / (-k + m * g * (d * th.sin() - e * th.cos()));
    }
    assert!((k * (rest - th) - m * g * (d * th.cos() + e * th.sin())).abs() < 1e-15);
    let i_l = f(lid, &["inertia", "1", "1"]) + m * (d * d + e * e);
    let k_eff = k - m * g * (d * th.sin() - e * th.cos());
    let disc = c_l * c_l - 4.0 * k_eff * i_l;
    assert!(
        disc > 0.0,
        "overdamped: the lid does not swing past its rest"
    );
    let slow = (-c_l + disc.sqrt()) / (2.0 * i_l);
    let duration = f(&sc, &["scenario", "duration"]);
    assert!(
        (slow * (duration - t_plateau)).exp() * rest < 1e-9,
        "the lid has settled by the end"
    );
    // the claims, in claims.json's order
    rounds_to("the holding force", n, &ex[0]);
    assert_eq!(ex[1], "0", "the hold: no drift");
    rounds_to("the release torque", release, &ex[2]);
    rounds_to("the lid's open angle", th, &ex[3]);
    for said in [
        format!("L = {l} m"),
        format!("d = {d} m"),
        format!("e = {e} m"),
        format!("m = {m} kg"),
        format!("k = {k} N m/rad"),
        format!("theta_rest = {rest} rad"),
        format!("N = (k theta_rest - m g d) / L = {n:.6} N"),
        format!("mu = {mu}"),
        format!("a = {a} m"),
        format!("b = {b} m"),
        format!("k_h = {kh} N m/rad"),
        format!("theta_h = {th_h} rad"),
        format!("m_h = {mh} kg"),
        format!("x_h = {xh} m"),
        format!("mu N a = {:.7} N m", mu * n * a),
        format!("N b = {:.7} N m", n * b),
        format!("k_h (0 - theta_h) = {:.3} N m", -kh * th_h),
        format!("m_h g x_h = {:.3e} N m", mh * g * xh),
        format!("= {release:.7} N m"),
        format!("T_s = {ts} N m"),
        format!("{rate:.1} N m/s"),
        format!("at {t_release:.6} s"),
        format!("{:.4} N m over one", rate * frame),
        format!("theta = {th:.6} rad ({:.2} degrees)", th.to_degrees()),
        format!("I_l = {i_l:.4e} kg m^2"),
        format!("{slow:.1} /s"),
    ] {
        assert!(
            readme.contains(&said),
            "{name}/README.md does not say {said:?}"
        );
    }
    println!(
        "{name}: N {n:.6} N; release {release:.7} N m at {t_release:.6} s (tol {} N m); clear \
         at {clear_angle:.4} rad, {clear_torque:.5} N m; lid open {th:.6} rad, slow root {slow:.1} /s",
        rate * frame
    );
}

/// The moments of the periodic cubic spline through `x`, `y` (rows, the
/// last row's `y` the first's), `m[i]` its second derivative at row i and
/// `m[n] = m[0]`, solved densely (rung Z.8: the test's own arithmetic, not
/// the solver's Sherman and Morrison, for the same unique spline).
#[expect(
    clippy::many_single_char_names,
    reason = "the spline's symbols as the README and Z.0-derive's section 5 name them"
)]
fn periodic_moments(x: &[f64], y: &[f64]) -> Vec<f64> {
    let n = x.len() - 1;
    let h: Vec<f64> = x.windows(2).map(|w| w[1] - w[0]).collect();
    let mut a = vec![vec![0.0; n]; n];
    let mut b = vec![0.0; n];
    for i in 0..n {
        let (p, hp) = ((i + n - 1) % n, h[(i + n - 1) % n]);
        a[i][p] += hp;
        a[i][i] += 2.0 * (hp + h[i]);
        a[i][(i + 1) % n] += h[i];
        b[i] = 6.0 * ((y[i + 1] - y[i]) / h[i] - (y[i] - y[p]) / hp);
    }
    for c in 0..n {
        let p = (c..n)
            .max_by(|&r, &s| a[r][c].abs().total_cmp(&a[s][c].abs()))
            .unwrap();
        a.swap(c, p);
        b.swap(c, p);
        let pivot = a[c].clone();
        for r in c + 1..n {
            let k = a[r][c] / pivot[c];
            for (x, p) in a[r].iter_mut().zip(&pivot).skip(c) {
                *x -= k * p;
            }
            b[r] -= k * b[c];
        }
    }
    let mut m = vec![0.0; n + 1];
    for c in (0..n).rev() {
        let s: f64 = (c + 1..n).map(|j| a[c][j] * m[j]).sum();
        m[c] = (b[c] - s) / a[c][c];
    }
    m[n] = m[0];
    m
}

/// The spline through `x`, `y` with moments `m` at `q` (wrapped into the
/// table's span): (f, f', f'').
#[expect(
    clippy::many_single_char_names,
    reason = "the spline's symbols as the README and Z.0-derive's section 5 name them"
)]
fn spline_at(x: &[f64], y: &[f64], m: &[f64], q: f64) -> (f64, f64, f64) {
    let span = x[x.len() - 1] - x[0];
    let q = x[0] + (q - x[0]).rem_euclid(span);
    let i = x.partition_point(|v| *v <= q).clamp(1, x.len() - 1) - 1;
    let h = x[i + 1] - x[i];
    let (a, b) = (x[i + 1] - q, q - x[i]);
    let (c0, c1) = (y[i] / h - m[i] * h / 6.0, y[i + 1] / h - m[i + 1] * h / 6.0);
    let f = m[i] * a.powi(3) / (6.0 * h) + m[i + 1] * b.powi(3) / (6.0 * h) + c0 * a + c1 * b;
    let fp = -m[i] * a * a / (2.0 * h) + m[i + 1] * b * b / (2.0 * h) - c0 + c1;
    (f, fp, (m[i] * a + m[i + 1] * b) / h)
}

/// A law's `profile` rows as (`q_a`, f).
fn law_rows(law: &Json) -> (Vec<f64>, Vec<f64>) {
    let Json::Array(rows) = at(law, &["profile"]) else {
        panic!("a law's profile is rows")
    };
    rows.iter().map(|r| (f(r, &["0"]), f(r, &["1"]))).unzip()
}

/// docs/examples/18-cam (rung Z.8, 1.16.0's item 6): a motor turns a shaft
/// carrying an eccentric's table (`lift`, a spline, periodic in a turn)
/// under a follower on a slide, pressed down by its compression spring and
/// its weight, and a one-tooth ratchet (`hold`, a sawtooth whose face is on
/// the cam's rise) under a pawl pressed by its weight.  Every claim from the
/// scene:
///
/// - the lift: at a row's angle the spline is the row's `f`, read where the
///   cam's `q` crosses it on the first turn, linear between frames: within
///   `(w dt)^2 max|f''| / 8`, w under w*;
/// - w*: the follower's push at the nose (f' = 0, so the cam's own
///   acceleration drops out) is `F_n - m |f''| w^2`, zero at `w* = sqrt(F_n /
///   (m |f''|))`, f'' the spline's moment at the nose's row (not the
///   eccentric's -e), the least over the turn (a scan agrees); the read's
///   bound is the frames' linear read across the nose's knot, where the
///   spline's f''' turns: `w*^2 |df'''| dt / (8 |f''|)`;
/// - the motor's top speed: the fall's push adds to the motor's line,
///   `w0 (1 + T_max / T_s)`, under w*: the follower never leaves the cam;
/// - the hold: at the plateau's duty the motor's stall torque `u2 T_s` lies
///   between the follower's push through the slope at the pawl's face and
///   its greatest on the rise, so the cam crawls past the face and stops on
///   the rise; as the duty falls it follows the balance back onto the face,
///   whose reaction is then `F(f(th_f)) f'(th_f)`; the pawl, seated at the
///   tooth's foot, presses with its weight's moment `m_p g c cos(q_p)`, and
///   the face's slope keeps it down while `T < s1 W`.
#[test]
#[expect(
    clippy::too_many_lines,
    clippy::many_single_char_names,
    reason = "the example's derivation in the README's order, one number after another, its \
              quantities named as the README names them"
)]
fn the_cams_lift_lift_off_speed_and_hold_are_derived_from_its_scene() {
    let name = "18-cam";
    let (sc, ex) = scene_and_expects(name);
    let dir = examples_dir().join(name);
    let readme = flat(&std::fs::read_to_string(dir.join("README.md")).unwrap());
    let claims = loads(&std::fs::read_to_string(dir.join("claims.json")).unwrap()).unwrap();
    let claim = |k: usize| at(&claims, &["claims", &k.to_string()]);
    let of = |k: usize| at(claim(k), &["of"]).as_str().unwrap().to_string();
    let tol = |k: usize| number(claim(k), "tol").1;
    let g = -f(&sc, &["scenario", "gravity", "2"]);
    let (cam, follower, pawl) = (
        body_of(&sc, "Cam"),
        body_of(&sc, "Follower"),
        body_of(&sc, "Pawl"),
    );
    assert_eq!(at(cam, &["kind"]).as_str(), Some("hinge"));
    assert_eq!(at(follower, &["kind"]).as_str(), Some("slide"));
    assert_eq!(
        triple(follower, "axis"),
        [0.0, 0.0, 1.0],
        "the follower rises up z, against gravity"
    );
    // the laws: the cam's lift and the ratchet's hold, both on the cam's shaft
    let law = |k: usize| at(&sc, &["tendons", "laws", &k.to_string()]);
    let (lift, hold) = (law(0), law(1));
    for (l, n, b, interp) in [
        (lift, "lift", "Follower", Some("spline")),
        (hold, "hold", "Pawl", None),
    ] {
        assert_eq!(at(l, &["name"]).as_str(), Some(n));
        assert_eq!(at(l, &["body_a"]).as_str(), Some("Cam"));
        assert_eq!(at(l, &["body_b"]).as_str(), Some(b));
        assert_eq!(at(l, &["sense"]).as_str(), Some(">="));
        assert_eq!(l.get("interp").and_then(Json::as_str), interp);
        assert!(l.get("mu").is_none(), "{n}: frictionless");
        assert_eq!(f(l, &["period"]), std::f64::consts::TAU, "{n}: a turn");
    }
    // the cam's table: an eccentric's rows, e (1 - cos), its nose at half a turn
    let (x, y) = law_rows(lift);
    let n = x.len() - 1;
    let e = y[n / 2] / 2.0;
    for (q, v) in x.iter().zip(&y) {
        assert!(
            (v - e * (1.0 - q.cos())).abs() <= 5e-10,
            "the row at {q} is e (1 - cos) to the nanometre"
        );
    }
    assert_eq!(x[n / 2], std::f64::consts::PI, "the nose's row");
    let mm = periodic_moments(&x, &y);
    // the return: the spring (laid compressed above the follower) and the weight
    let sp = at(&sc, &["tendons", "springs", "0"]);
    assert_eq!(at(sp, &["body_a"]).as_str(), Some("Follower"));
    assert_eq!(at(sp, &["body_b"]).as_str(), Some("Frame"));
    let above = f(sp, &["point_b", "2"]) - triple(follower, "position")[2];
    assert!(above > 0.0, "the spring's far end above the follower");
    let (k, pre, m) = (
        f(sp, &["stiffness"]),
        f(sp, &["preload"]),
        f(follower, &["mass"]),
    );
    assert!(pre < 0.0, "laid compressed: it pushes the follower down");
    let return_at = |q: f64| -pre + k * q + m * g;
    // 1. the lift at three rows, read on the first turn
    let dt = 1.0 / f(&sc, &["scenario", "output_rate"]);
    let fpp_max = mm.iter().fold(0.0_f64, |a, v| a.max(v.abs()));
    for (c, row) in [(0, n / 4), (1, n / 2), (2, 3 * n / 4)] {
        rounds_to("the lift", y[row], &ex[c]);
        assert_eq!(
            of(c),
            format!("at(q[Follower], last_below(q[Cam], {}))", x[row]),
            "claim {c} reads the follower where the cam crosses the row's angle"
        );
        assert_eq!(
            spline_at(&x, &y, &mm, x[row]).0,
            y[row],
            "the spline at its row"
        );
    }
    // 2. w*: the push at the nose, F_n - m |f''| w^2, zero at w*
    let nose = mm[n / 2];
    assert!(nose < 0.0, "the nose curves down");
    let f_n = return_at(y[n / 2]);
    let w_star = (f_n / (m * -nose)).sqrt();
    // the least over the turn: a scan of each piece
    let mut least = f64::INFINITY;
    for i in 0..n {
        for j in 0..=200_u32 {
            let q = x[i] + (x[i + 1] - x[i]) * f64::from(j) / 200.0;
            let (fq, _, fpp) = spline_at(&x, &y, &mm, q);
            if fpp < 0.0 {
                least = least.min((return_at(fq) / (m * -fpp)).sqrt());
            }
        }
    }
    assert!(
        (least - w_star).abs() <= 1e-12 * w_star,
        "w* is the nose's, the least over the turn ({least} against {w_star})"
    );
    rounds_to("w*", w_star, &ex[3]);
    assert_eq!(format!("{f_n:.3}"), "1.381");
    assert!((f_n - 1.381).abs() <= 1e-12, "F_n as the claim writes it");
    let pi = std::f64::consts::PI;
    let nose_at = format!("last_below(q[Cam], 3 * {pi})");
    assert_eq!(
        of(3),
        format!("at(v[Cam], {nose_at}) / sqrt(1 - at(law_force[lift], {nose_at}) / 1.381)"),
        "claim 3 reads w and the law's force at the second nose"
    );
    let h = x[1] - x[0];
    let jump = ((mm[n / 2 + 1] - nose) / h - (nose - mm[n / 2 - 1]) / h).abs();
    let bound = w_star * w_star * jump * dt / (8.0 * -nose);
    assert!(
        tol(3) >= bound && tol(3) <= 2.0 * bound,
        "w*'s tolerance {} covers the read across the knot, {bound}",
        tol(3)
    );
    let lift_bound = (w_star * dt).powi(2) * fpp_max / 8.0;
    for c in 0..3 {
        assert!(
            tol(c) >= 2.0 * lift_bound,
            "the lift's tolerance over the frames' read, {lift_bound}"
        );
    }
    // 3. the motor's top speed: its line, plus the fall's greatest push
    let dr = at(&sc, &["drives", "0"]);
    assert_eq!(at(dr, &["body"]).as_str(), Some("Cam"));
    let (ts, w0) = (f(dr, &["stall_torque"]), f(dr, &["noload_speed"]));
    let duty = |r: usize, c: usize| f(dr, &["duty", &r.to_string(), &c.to_string()]);
    assert_eq!((duty(0, 1), duty(1, 1)), (1.0, 1.0), "full, first");
    let push = |q: f64| {
        let (fq, fp, _) = spline_at(&x, &y, &mm, q);
        return_at(fq) * fp
    };
    let t_max = (0..=4000_u32)
        .map(|j| push(2.0 * pi * f64::from(j) / 4000.0))
        .fold(0.0_f64, f64::max);
    let top = w0 * (1.0 + t_max / ts);
    assert!(top < w_star, "the cam never reaches w*");
    // 4. the hold: the pawl's face on the rise, its tooth's foot the table's first row
    let (hx, hy) = law_rows(hold);
    assert_eq!(
        hx.len(),
        3,
        "one tooth: its foot, its crest, its foot again"
    );
    let (th_f, foot) = (hx[0], hy[0]);
    assert_eq!(th_f, pi / 4.0, "the face at an eighth of a turn");
    assert_eq!(x[n / 8], th_f, "a row of the cam's table");
    let (lift_f, slope_f, _) = spline_at(&x, &y, &mm, th_f);
    assert_eq!(lift_f, y[n / 8]);
    assert!(
        slope_f > 0.0,
        "the face on the rise: the follower pushes the cam back there"
    );
    let f_hold = return_at(lift_f);
    let t_hold = f_hold * slope_f;
    rounds_to("the hold's torque", t_hold, &ex[4]);
    // the pawl starts on its ramp, touching (q_p = 0 at q_a = 0)
    let s0 = (hy[1] - hy[0]) / (hx[1] - hx[0]);
    assert!(
        (foot + s0 * (2.0 * pi - th_f)).abs() <= 1e-15,
        "the ramp reaches 0 at the cam's 0"
    );
    let s1 = (hy[1] - hy[2]) / (hx[2] - hx[1]);
    let (mp, c) = (f(pawl, &["mass"]), f(pawl, &["com", "0"]));
    assert_eq!(
        triple(pawl, "axis"),
        [0.0, -1.0, 0.0],
        "a positive turn lifts it"
    );
    let w_p = mp * g * c * foot.cos();
    rounds_to("the pawl's push", w_p, &ex[5]);
    assert!(t_hold < s1 * w_p, "the face's slope keeps the pawl down");
    assert_eq!(ex[6], "0", "held: no drift");
    // the plateau's duty traps the cam on the rise, past the face
    let u2 = duty(2, 1);
    assert_eq!(duty(3, 1), u2, "a plateau");
    assert_eq!(duty(4, 1), 0.0, "then the ramp to zero");
    let ramp_ratchet = w_p * s0;
    assert!(
        u2 * ts > t_hold + ramp_ratchet && u2 * ts < t_max,
        "the plateau's stall torque between the face's push and the rise's greatest"
    );
    // the duty's zero and the read of the held cam after it
    assert!(duty(4, 0) < 3.5 && f(&sc, &["scenario", "duration"]) > 3.5);
    let missing = [
        format!("e = {e} m"),
        format!("m = {m} kg"),
        format!("k = {k} N/m"),
        format!("preload {pre} N"),
        format!("F(y) = {} + {k} y + m g", -pre),
        format!("F_n = F(2 e) = {f_n:.3} N"),
        format!("f''(pi) = {nose:.9} m/rad^2"),
        format!("w* = sqrt(F_n / (m |f''(pi)|)) = {w_star:.4} rad/s"),
        format!("{jump:.6} m/rad^3"),
        format!("w*^2 |df'''| dt / (8 |f''(pi)|) = {bound:.3} rad/s"),
        format!("(w* dt)^2 max|f''| / 8 = {lift_bound:.1e} m"),
        format!("T_s = {ts} N m"),
        format!("w0 = {w0} rad/s"),
        format!("T_max = {t_max:.6} N m"),
        format!("w0 (1 + T_max / T_s) = {top:.1} rad/s"),
        format!("f(pi/4) = {lift_f} m"),
        format!("f'(pi/4) = {slope_f:.9} m/rad"),
        format!("F(f(pi/4)) = {f_hold:.6} N"),
        format!("T = {t_hold:.9} N m"),
        format!("u2 T_s = {:.3} N m", u2 * ts),
        format!("s1 = {s1:.1}"),
        format!("m_p g c cos(q_p) = {w_p:.8} N m"),
        format!("s1 W = {:.4} N m", s1 * w_p),
    ]
    .into_iter()
    .filter(|said| !readme.contains(&flat(said)))
    .collect::<Vec<_>>();
    assert!(
        missing.is_empty(),
        "{name}/README.md does not say {missing:#?}"
    );
    println!(
        "{name}: e {e} m; F_n {f_n} N, f''(pi) {nose:.12e}, w* {w_star:.6} rad/s (read's bound \
         {bound:.4}, lift's {lift_bound:.2e} m); top speed {top:.3} rad/s; hold {t_hold:.12} N m \
         at f {lift_f} f' {slope_f:.12}; pawl {w_p:.10} N m; plateau {} N m in ({}, {t_max:.6})",
        u2 * ts,
        t_hold + ramp_ratchet
    );
}

/// The share over its weights a pin's peak load is held within in
/// `docs/examples/19-arm` (rung AA.8): the claims read each pin's peak as
/// the band from its static load to this share over it, under what
/// `design.pin_load_share` (0.5) leaves a pin the check passes.
const ARM_PEAK_SHARE: f64 = 0.1;

/// The most a pin's load moves in a second anywhere in `19-arm`'s run, as
/// its README states it (the excess over the weights rises and falls over
/// tenths of a second): with the solver's step it bounds the lag's part of
/// the friction ratio's read.
const ARM_LOAD_RATE: f64 = 2.0;

/// The solver's default step (`solver.step`'s default, s), which `19-arm`
/// leaves as it is.
const DEFAULT_STEP: f64 = 1e-4;

/// The masses a joint carries in `sc` (its body and every body whose chain
/// of parents passes through it), each with its centre's distance from the
/// joint's pivot at the scene's pose and its inertia about its own centre
/// along y, the arm's axis.
fn carried(sc: &Json, joint: &str) -> Vec<(f64, f64, f64)> {
    let Some(Json::Array(bodies)) = sc.get("bodies") else {
        panic!("no bodies")
    };
    let pos = |b: &Json| -> [f64; 3] {
        b.get("position")
            .map_or([0.0; 3], |_| triple(b, "position"))
    };
    let pivot = pos(body_of(sc, joint));
    let mut out = Vec::new();
    for b in bodies {
        if is_carried(sc, at(b, &["name"]).as_str().unwrap(), joint) {
            let p = pos(b);
            let c = b.get("com").map_or([0.0; 3], |_| triple(b, "com"));
            let r: f64 = (0..3)
                .map(|i| (p[i] + c[i] - pivot[i]).powi(2))
                .sum::<f64>()
                .sqrt();
            out.push((f(b, &["mass"]), r, f(b, &["inertia", "1", "1"])));
        }
    }
    out
}

/// docs/examples/19-arm (rung AA.8, 1.17.0): a two-link printed arm lifted
/// by a motor at each joint, friction at both pins.  At rest a pin's load is
/// the weights its joint carries (`reaction_force` at the first frame and
/// the last); its peak over the lift within `ARM_PEAK_SHARE` over them;
/// while a joint turns its friction is `mu` x its pin's radius x that load,
/// read as their ratio; held, the forearm stands where its motor's stall
/// torque meets its weights' moment about the elbow, within its friction
/// band; the lag's gain under `solver.pin_lag_gain`; and the variant's
/// undersized pin refused with the adjustment the check prints.  Every
/// number from the scene, held to `claims.json` and the README.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "the arm's derivation in the README's order, one number after another"
)]
fn the_arms_pin_loads_friction_and_hold_are_derived_from_its_scene() {
    let name = "19-arm";
    let (sc, ex) = scene_and_expects(name);
    let dir = examples_dir().join(name);
    let readme = flat(&std::fs::read_to_string(dir.join("README.md")).unwrap());
    let claims = loads(&std::fs::read_to_string(dir.join("claims.json")).unwrap()).unwrap();
    let claim = |k: usize| at(&claims, &["claims", &k.to_string()]);
    let of = |k: usize| at(claim(k), &["of"]).as_str().unwrap().to_string();
    let tol = |k: usize| number(claim(k), "tol").1;
    let g = -f(&sc, &["scenario", "gravity", "2"]);
    for b in ["Upper", "Fore"] {
        assert_eq!(at(body_of(&sc, b), &["kind"]).as_str(), Some("hinge"));
        assert_eq!(
            triple(body_of(&sc, b), "axis"),
            [0.0, -1.0, 0.0],
            "{b}: across gravity, a positive turn lifts it"
        );
    }
    assert_eq!(
        at(body_of(&sc, "Fore"), &["parent"]).as_str(),
        Some("Upper")
    );
    assert_eq!(at(body_of(&sc, "Load"), &["parent"]).as_str(), Some("Fore"));
    // 1. at rest: each pin carries the weights beyond it
    let (cu, cf) = (carried(&sc, "Upper"), carried(&sc, "Fore"));
    assert_eq!((cu.len(), cf.len()), (3, 2), "the arm and its load");
    let w_u = cu.iter().map(|(m, _, _)| m * g).sum::<f64>();
    let w_f = cf.iter().map(|(m, _, _)| m * g).sum::<f64>();
    for (c, body, w, frame) in [
        (0, "Upper", w_u, "first"),
        (1, "Fore", w_f, "first"),
        (2, "Upper", w_u, "last"),
        (3, "Fore", w_f, "last"),
    ] {
        rounds_to("a pin's load at rest", w, &ex[c]);
        assert_eq!(of(c), format!("reaction_force[{body}]@{frame}"));
        assert!(tol(c) <= 1e-9, "the statics to the nanonewton");
    }
    // 2. the peak: from the weights to ARM_PEAK_SHARE over them
    for (c, body, w) in [(4, "Upper", w_u), (5, "Fore", w_f)] {
        rounds_to(
            "the peak band's middle",
            w * (1.0 + ARM_PEAK_SHARE / 2.0),
            &ex[c],
        );
        assert_eq!(
            format!("{:.6}", tol(c)),
            format!("{:.6}", w * ARM_PEAK_SHARE / 2.0)
        );
        assert_eq!(of(c), format!("max(reaction_force[{body}])"));
    }
    // 3. the friction: mu x the pin's radius, the load read a step before
    let joint = |b: &str| {
        let Some(Json::Array(js)) = sc.get("tendons").and_then(|t| t.get("joints")) else {
            panic!("no joints")
        };
        js.iter()
            .find(|j| at(j, &["body"]).as_str() == Some(b))
            .unwrap()
            .clone()
    };
    let (ju, jf) = (joint("Upper"), joint("Fore"));
    let (mu_u, r_u) = (f(&ju, &["mu"]), f(&ju, &["pin", "radius"]));
    let (mu_f, r_f) = (f(&jf, &["mu"]), f(&jf, &["pin", "radius"]));
    assert!(
        at(&sc, &["tendons"]).get("settings").is_none(),
        "the default step"
    );
    for (c, body, mu, r, w) in [(6, "Upper", mu_u, r_u, w_u), (7, "Fore", mu_f, r_f, w_f)] {
        rounds_to("the friction ratio", -mu * r, &ex[c]);
        assert_eq!(
            of(c),
            format!("friction[{body}|]@t=0.5 / reaction_force[{body}]@t=0.5")
        );
        let lag = mu * r * ARM_LOAD_RATE * DEFAULT_STEP / w;
        assert!(tol(c) >= lag, "{body}: the lag's part {lag}");
    }
    // 4. the hold: the elbow's stall torque against its weights' moment
    let motor = |b: &str| {
        let Some(Json::Array(ds)) = sc.get("drives") else {
            panic!("no drives")
        };
        let d = ds
            .iter()
            .find(|d| at(d, &["body"]).as_str() == Some(b))
            .unwrap();
        let Some(Json::Array(rows)) = d.get("duty") else {
            panic!("{b}: no duty")
        };
        let last = rows.len() - 1;
        assert_eq!(f(d, &["duty", "0", "1"]), 0.0, "{b}: from zero");
        (
            f(d, &["stall_torque"]),
            f(d, &["duty", &last.to_string(), "1"]),
        )
    };
    let (ts_u, u_u) = motor("Upper");
    let (ts_f, u_f) = motor("Fore");
    let moment_f = cf.iter().map(|(m, r, _)| m * r).sum::<f64>() * g;
    let theta = (u_f * ts_f / moment_f).asin();
    rounds_to("the forearm's rest", theta, &ex[8]);
    assert_eq!(of(8), "q[Upper]@last + q[Fore]@last");
    let band = mu_f * r_f * w_f;
    let wide = ((u_f * ts_f + band) / moment_f).asin() - theta;
    assert!(
        tol(8) >= wide && tol(8) <= 1.01 * wide,
        "the rest's tolerance {} is the band's wider side {wide}",
        tol(8)
    );
    // 5. the lag's gain, mu r_p M d / I_a at the scene's pose
    let gain = |j: &str, mu: f64, r: f64| {
        let by = carried(&sc, j);
        let md: f64 = by.iter().map(|(m, d, _)| m * d).sum();
        let ia: f64 = by.iter().map(|(m, d, i)| i + m * d * d).sum();
        mu * r * md / ia
    };
    let (g_u, g_f) = (gain("Upper", mu_u, r_u), gain("Fore", mu_f, r_f));
    // the limits the binary states, read rather than quoted (AA.8 attempt 1's verify, note 4)
    let limits = {
        let o = Command::new(BIN)
            .args(["limits", "--json"])
            .output()
            .unwrap();
        assert_eq!(o.status.code(), Some(0), "involve limits --json");
        loads(std::str::from_utf8(&o.stdout).unwrap()).unwrap()
    };
    let limit = |path: &[&str]| {
        let mut p = path.to_vec();
        p.push("value");
        at(&limits, &p).as_f64().unwrap()
    };
    let lag = limit(&["solver", "pin_lag_gain"]);
    let share = limit(&["design", "pin_load_share"]);
    assert!(g_u < lag && g_f < lag, "under solver.pin_lag_gain {lag}");
    // 6. the undersized pin: the check's limit and its adjustment, read from the variant
    let v = at(&claims, &["variants", "0", "replace"]);
    let with = at(v, &["1"]).as_str().unwrap();
    let field = |key: &str| -> f64 {
        let tail = &with[with.find(&format!("\"{key}\": ")).unwrap() + key.len() + 4..];
        tail[..tail.find(',').unwrap_or(tail.len())]
            .trim()
            .parse()
            .unwrap()
    };
    let (bl, sf) = (field("break_load"), field("safety_factor"));
    assert!(bl / sf < w_f, "the variant's pin is under its load");
    let clear = w_f * sf;
    let missing = [
        format!("(0.15 + 0.1 + 0.2) x 9.81 = {w_u:.4} N"),
        format!("(m_f + m_l) g = {w_f:.3} N"),
        format!(
            "{:.4} to {:.5} N at the shoulder",
            w_u,
            w_u * (1.0 + ARM_PEAK_SHARE)
        ),
        format!(
            "{:.3} to {:.4} N at the elbow",
            w_f,
            w_f * (1.0 + ARM_PEAK_SHARE)
        ),
        format!("is {g_u:.6} at the shoulder and {g_f:.6} at the elbow"),
        format!("= {theta:.6} rad"),
        format!("mu r_f (m_f + m_l) g = {band:.7} N m"),
        format!("= {wide:.7} rad of it"),
        format!("The shoulder's stall torque, {:.2} N m", u_u * ts_u),
        format!("over {w_f:.3} x {sf} = {clear:.4} N"),
        format!("over {:.4} N to clear", clear / share),
    ]
    .into_iter()
    .filter(|said| !readme.contains(&flat(said)))
    .collect::<Vec<_>>();
    assert!(
        missing.is_empty(),
        "{name}/README.md does not say {missing:#?}"
    );
    println!(
        "{name}: pins at rest {w_u:.12} and {w_f:.12} N; friction ratios {} and {}; rest \
         {theta:.9} rad within {wide:.9}; gains {g_u:.9} and {g_f:.9}",
        -mu_u * r_u,
        -mu_f * r_f
    );
}

/// Whether `body`'s chain of parents in `sc` passes through `joint`.
fn is_carried(sc: &Json, body: &str, joint: &str) -> bool {
    let mut name = body.to_string();
    loop {
        if name == joint {
            return true;
        }
        match body_of(sc, &name).get("parent").and_then(Json::as_str) {
            Some(p) => name = p.to_string(),
            None => return false,
        }
    }
}

/// docs/examples/20-belt (rung AB.8, 1.18.0): a turntable driven by a
/// gearmotor through a round belt, a sprung idler on a slide holding its
/// slack side, loaded until it slips.  The pulleys lie in the plane z = 0
/// on the x axis, the idler's two spans along its slide (+y), so:
///
/// - the ratio is r1 / r2 (a held node is a point of its pulley: no creep,
///   `model.md`, "Cords"), and the motor settles at u w0 (nothing loads it);
/// - the wrap angles are pi / 2 -+ beta, beta = asin((r2 - r1) / C), and the
///   belt slips on the motor's pulley (the smaller mu theta) at e = e^(mu
///   theta1);
/// - the slack side is the spring's pull over two (the carriage's balance);
/// - the grip is the design check's tensioner on the slack side (AB.5's
///   `belts.rs`), `dT = T0 (e - 1) / (1 + (e - 1) L_t / (L + kappa))`, T0
///   the spring's preload over c = 2, kappa = EA c^2 / k, `L_t` and L the
///   tight side's and the whole rest length from the lay (the spans and the
///   wraps' arcs, each segment holding half of each wrap's, over 1 + T0 /
///   EA), so the belt's torque at the turntable at the slip is r2 dT;
/// - the load's torque at the slip is that and what spins the turntable
///   up, I alpha, alpha = (r1 / r2)^2 (w0 / S) dQ/dt (the motor driven back
///   along its torque line), read to one frame of the load's ramp;
/// - the variant's full duty drives S past the grip at the motor's pulley,
///   r1 dT, and the check's adjustment is their ratio.
///
/// Every number from the scene, held to `claims.json` and the README.
#[test]
#[expect(
    clippy::many_single_char_names,
    clippy::too_many_lines,
    reason = "the belt's closed form in its symbols, as the README writes it, in its order"
)]
fn the_belts_ratio_and_slip_torque_are_derived_from_its_scene() {
    use std::f64::consts::PI;
    let name = "20-belt";
    let (sc, ex) = scene_and_expects(name);
    let dir = examples_dir().join(name);
    let readme = flat(&std::fs::read_to_string(dir.join("README.md")).unwrap());
    let claims = loads(&std::fs::read_to_string(dir.join("claims.json")).unwrap()).unwrap();
    let claim = |k: usize| at(&claims, &["claims", &k.to_string()]);
    let of = |k: usize| at(claim(k), &["of"]).as_str().unwrap().to_string();
    let says = |k: usize| at(claim(k), &["says"]).as_str().unwrap().to_string();
    let tol = |k: usize| number(claim(k), "tol").1;
    // the layout: the pulleys on the x axis, every axis +z, the idler's spans along its slide
    let belt = cord(&sc, "belt");
    assert_eq!(at(belt, &["closed"]), &Json::Bool(true), "a closed cord");
    let node = |k: usize, key: &str| f(belt, &["nodes", &k.to_string(), key]);
    let body = |k: usize| {
        at(belt, &["nodes", &k.to_string(), "body"])
            .as_str()
            .unwrap()
            .to_string()
    };
    assert_eq!(
        [body(0), body(1), body(2)],
        ["Motor", "Table", "Idler"].map(String::from)
    );
    for k in 0..3 {
        assert_eq!(
            triple(at(belt, &["nodes", &k.to_string()]), "axis"),
            [0.0, 0.0, 1.0]
        );
        assert_eq!(
            triple(at(belt, &["nodes", &k.to_string()]), "point"),
            [0.0; 3]
        );
        assert_eq!(triple(body_of(&sc, &body(k)), "axis"), [0.0, 0.0, 1.0]);
    }
    let (r1, r2, ri) = (node(0, "radius"), node(1, "radius"), node(2, "radius"));
    assert_eq!(triple(body_of(&sc, "Motor"), "position"), [0.0; 3]);
    let table = triple(body_of(&sc, "Table"), "position");
    assert_eq!(
        (table[1], table[2]),
        (0.0, 0.0),
        "the turntable on the x axis"
    );
    let c = table[0];
    let idler = triple(body_of(&sc, "Idler"), "position");
    assert_eq!(idler, triple(body_of(&sc, "Carriage"), "position"));
    assert_eq!(
        at(body_of(&sc, "Idler"), &["parent"]).as_str(),
        Some("Carriage")
    );
    assert_eq!(
        at(body_of(&sc, "Carriage"), &["kind"]).as_str(),
        Some("slide")
    );
    assert_eq!(triple(body_of(&sc, "Carriage"), "axis"), [0.0, 1.0, 0.0]);
    // both spans along the slide: the idler spans the far sides' width
    assert!((idler[0] - (c + r2 - r1) / 2.0).abs() < 1e-15, "midway");
    assert!((ri - (c + r2 + r1) / 2.0).abs() < 1e-15, "half the width");
    let y_i = idler[1];
    // the ratio, and the motor's speed with nothing on the turntable
    let Json::Array(drives) = at(&sc, &["drives"]) else {
        panic!("drives")
    };
    assert_eq!(drives.len(), 1);
    let d = &drives[0];
    assert_eq!(at(d, &["body"]).as_str(), Some("Motor"));
    let (s, w0) = (f(d, &["stall_torque"]), f(d, &["noload_speed"]));
    let Json::Array(duty) = at(d, &["duty"]) else {
        panic!("a duty")
    };
    let u = f(&duty[duty.len() - 1], &["1"]);
    assert!(
        u < 0.0,
        "the sense that makes the motor's span to the turntable the tight side"
    );
    rounds_to("the speed ratio", r1 / r2, &ex[0]);
    assert_eq!(of(0), "v[Table]@t=0.5 / v[Motor]@t=0.5");
    assert!(says(0).contains(&format!("r1 / r2 = {r1} / {r2} = {}", r1 / r2)));
    rounds_to("the motor's speed", u * w0, &ex[1]);
    assert_eq!(of(1), "v[Motor]@t=0.5");
    // the load: zero until it starts, then a ramp, along +y at an arm on the x axis
    let Json::Array(lds) = at(&sc, &["scenario", "loads"]) else {
        panic!("loads")
    };
    assert_eq!(lds.len(), 1);
    let load = &lds[0];
    assert_eq!(at(load, &["body"]).as_str(), Some("Table"));
    let arm = triple(load, "point");
    assert_eq!((arm[1], arm[2]), (0.0, 0.0));
    let Json::Array(rows) = at(load, &["force"]) else {
        panic!("a force table")
    };
    let row = |k: usize| [0, 1, 2, 3].map(|i| f(&rows[k], &[&i.to_string()]));
    assert_eq!(rows.len(), 3);
    let (start, end) = (row(1), row(2));
    assert_eq!(row(0)[1..], [0.0; 3]);
    assert_eq!(start[1..], [0.0; 3]);
    assert_eq!((end[1], end[3]), (0.0, 0.0), "along y");
    let rate = end[2] / (end[0] - start[0]);
    assert!(rate > 0.0, "against the drive");
    assert!(start[0] >= 0.5, "the ratio read before the load");
    // the slack side: the spring's pull over two
    let Json::Array(springs) = at(&sc, &["tendons", "springs"]) else {
        panic!("springs")
    };
    let sp = &springs[0];
    assert_eq!(at(sp, &["body_a"]).as_str(), Some("Carriage"));
    let pb = triple(sp, "point_b");
    assert_eq!((pb[0], pb[2]), (idler[0], 0.0), "along the slide");
    assert!(pb[1] > y_i, "pulling the carriage out");
    let (k, preload) = (f(sp, &["stiffness"]), f(sp, &["preload"]));
    let t0 = f(belt, &["pretension"]);
    let cc = 2.0;
    assert_eq!(t0, preload / cc, "the carriage in balance at the lay");
    assert_eq!(ex[2], "1");
    assert_eq!(
        of(2),
        "tension[belt:2]@t=1.1 * 2 / spring_force[tensioner]@t=1.1"
    );
    assert!(1.1 > start[0], "read in the load's rise");
    // the slip: the motor's pulley, the smaller mu theta
    let mu = table_mu(&sc, "belt", "pla");
    for b in ["Motor", "Table", "Idler"] {
        assert_eq!(at(body_of(&sc, b), &["material"]).as_str(), Some("pla"));
    }
    let beta = ((r2 - r1) / c).asin();
    let (th1, th2) = (PI / 2.0 - beta, PI / 2.0 + beta);
    assert!(mu * th1 < mu * th2);
    let e = (mu * th1).exp();
    rounds_to("e^(mu theta1)", e, &ex[3]);
    assert_eq!(of(3), "tension[belt:0]@last / tension[belt:2]@last");
    assert!(says(3).contains(&format!("e^({mu} x {th1:.6}) = {}", ex[3])));
    // the grip with the sprung tensioner on the slack side
    let ea = f(belt, &["EA"]);
    let stretch = 1.0 + t0 / ea;
    let span = (c * c - (r2 - r1).powi(2)).sqrt();
    let l_t = (span + r1 * th1 / 2.0 + r2 * th2 / 2.0) / stretch;
    let l = (span + 2.0 * y_i + r1 * th1 + r2 * th2 + ri * PI) / stretch;
    let kappa = ea * cc * cc / k;
    let dt = t0 * (e - 1.0) / (1.0 + (e - 1.0) * l_t / (l + kappa));
    rounds_to("the belt's torque at the slip", r2 * dt, &ex[4]);
    let slip = "first_below(slide[belt:0], -0.000000001)";
    assert_eq!(
        of(4),
        format!("(at(tension[belt:0], {slip}) - at(tension[belt:1], {slip})) * {r2}")
    );
    assert!(tol(4) <= r2 * dt / 900.0, "to about 0.1 %");
    // the load's torque at the slip: the grip and the turntable's I alpha
    let inertia = f(body_of(&sc, "Table"), &["inertia", "2", "2"]);
    let dq = rate * arm[0];
    let ia = inertia * (r1 / r2).powi(2) * (w0 / s) * dq;
    rounds_to("the load's torque at the slip", r2 * dt + ia, &ex[5]);
    assert_eq!(
        of(5),
        format!("{} * ({slip} - {}) * {}", end[2], start[0], arm[0])
    );
    let frame = 1.0 / f(&sc, &["scenario", "output_rate"]);
    let lag = frame * dq;
    assert!(
        tol(5) >= lag * (1.0 - 1e-9) && tol(5) <= lag * 1.01,
        "one frame of the ramp, {lag}"
    );
    // the design check: the drive at the duty under the grip, the variant's full duty past it
    let grip = r1 * dt;
    assert!(s * u.abs() < grip, "the check passes the scene");
    let v = at(&claims, &["variants", "0"]);
    let vsays = at(v, &["says"]).as_str().unwrap();
    assert!(vsays.contains(&format!("{s} N m, past the {grip:.9} N m")));
    assert!(s > grip, "full duty past the grip");
    let printed = at(v, &["commands", "0", "printed"]);
    let Json::Array(lines) = printed else {
        panic!("printed")
    };
    let factor = s / grip;
    assert!(
        lines.iter().any(|x| x.as_str().unwrap().contains(&format!(
            "drives backward up to {s:.9} N m and the belt grips Motor for {grip:.9} N m"
        ))),
        "the check's grip is the derivation's"
    );
    assert!(lines.iter().any(|x| {
        x.as_str()
            .unwrap()
            .contains(&format!("times at least {factor:.4}"))
    }));
    let missing = [
        format!("theta1 = pi / 2 - beta = {th1:.6} rad"),
        format!("r1 / r2 = {r1} / {r2} = {}", r1 / r2),
        format!("u w0 = {} rad/s", u * w0),
        format!(
            "(mu theta1 = {:.4} against the turntable's {:.4})",
            mu * th1,
            mu * th2
        ),
        format!("e = e^(mu theta1) = {e:.5}"),
        format!("L_t = {l_t:.6} m"),
        format!("L = {l:.6} m"),
        format!("kappa = {kappa} m"),
        format!("dT = {dt:.6} N"),
        format!("r2 dT = {:.6} N m", r2 * dt),
        format!("r1 dT = {grip:.9} N m"),
        format!("dQ/dt = {} x {} = {dq:.2} N m/s", end[2], arm[0]),
        format!("I alpha = {ia:.7} N m"),
        format!("the load's torque at the slip is {:.6} N m", r2 * dt + ia),
        format!("drives up to {:.4} N m", s * u.abs()),
        format!("{s} / {grip:.9} = {factor:.4}"),
    ]
    .into_iter()
    .filter(|said| !readme.contains(&flat(said)))
    .collect::<Vec<_>>();
    assert!(
        missing.is_empty(),
        "{name}/README.md does not say {missing:#?}"
    );
    println!(
        "{name}: ratio {}; theta1 {th1:.9} rad, e {e:.9}; L_t {l_t:.9} m, L {l:.9} m, kappa \
         {kappa}; dT {dt:.9} N, r2 dT {:.9} N m, r1 dT {grip:.9} N m; I alpha {ia:.9} N m",
        r1 / r2,
        r2 * dt
    );
}

// -- rung AC.10 (1.19.0): the gimbal, derived from its scene ---------------------------------------

/// A 3 x 3 matrix, rows first.
type M3 = [[f64; 3]; 3];

/// The turn by `th` about the unit `n` (Rodrigues).
fn rot(axis: [f64; 3], th: f64) -> M3 {
    let (sin, cos) = th.sin_cos();
    let [x, y, z] = axis;
    let cross = [[0.0, -z, y], [z, 0.0, -x], [-y, x, 0.0]];
    let twice = mul3(&cross, &cross);
    let mut out = [[0.0; 3]; 3];
    for (i, row) in out.iter_mut().enumerate() {
        for (j, v) in row.iter_mut().enumerate() {
            *v = f64::from(u8::from(i == j)) + sin * cross[i][j] + (1.0 - cos) * twice[i][j];
        }
    }
    out
}

fn mul3(a: &M3, b: &M3) -> M3 {
    let mut r = [[0.0; 3]; 3];
    for (i, row) in r.iter_mut().enumerate() {
        for (j, x) in row.iter_mut().enumerate() {
            *x = (0..3).map(|m| a[i][m] * b[m][j]).sum();
        }
    }
    r
}

/// A turn's tilt: the angle its z axis (the matrix's third column) makes
/// with the world's (the claims' `tilt`, from the matrix), by `atan2` of its
/// level part over its z part, which keeps a tilt near zero to its digits
/// (`acos` of a z part a rounding under one would read 1e-8 rad).
fn tilt3(r: &M3) -> f64 {
    r[0][2].hypot(r[1][2]).atan2(r[2][2])
}

/// An angle table's rows (time, angle) and its value at `t`, linear between
/// rows as a drive's table is read.
fn angle_table(sc: &Json, body: &str, on: &str) -> Vec<(f64, f64)> {
    let Json::Array(ds) = at(sc, &["drives"]) else {
        panic!("drives")
    };
    let d = ds
        .iter()
        .find(|d| {
            d.get("body").and_then(Json::as_str) == Some(body)
                && d.get("on").and_then(Json::as_str) == Some(on)
        })
        .unwrap_or_else(|| panic!("no drive on {body}'s {on}"));
    assert_eq!(at(d, &["type"]).as_str(), Some("angle"));
    let Json::Array(rows) = at(d, &["angle"]) else {
        panic!("an angle table")
    };
    rows.iter().map(|r| (f(r, &["0"]), f(r, &["1"]))).collect()
}

/// The table's value and slope at `t`, inside a row's span (not on a row).
fn table_at(rows: &[(f64, f64)], t: f64) -> (f64, f64) {
    let k = rows
        .iter()
        .position(|r| r.0 > t)
        .expect("t inside the table");
    let ((t0, x0), (t1, x1)) = (rows[k - 1], rows[k]);
    let slope = (x1 - x0) / (t1 - t0);
    (x0 + slope * (t - t0), slope)
}

/// docs/examples/21-gimbal: a camera on a two-axis gimbal (a universal on a
/// universal), the deck under it rolled and pitched by two angle tables and
/// the gimbal's two tables undoing them.
///
/// - The deck turns by `R_d = rot(x, a1) rot(y, b1)` (a universal's map:
///   `axis_a`, then `axis_b` turned by the first). The gimbal's axes are
///   the deck's in the other order (y, then x), carried by the deck, and
///   its tables are `a2 = -b1` and `b2 = -a1` at the same rows, so
///   `R_d rot(y, -b1) rot(x, -a1)` is the identity at every time: the
///   camera's tilt is the rounding's, under the claim's 1e-12 rad.
/// - The deck's tilt is `acos(cos a1 cos b1)`, largest at a row of both
///   tables; derived at every frame from the composed matrices.
/// - The drive on the gimbal's first coordinate holds the camera's weight
///   moment about the gimbal's point, `m g d` (d its centre of mass's reach
///   along x from the point), about the deck-carried y axis, which the
///   deck's roll tilts by a1: `-m g d cos a1`. The camera stays level and
///   does not turn, so its centre of mass accelerates as the gimbal's point
///   does, which swings on the deck at h above the deck's point; at rates
///   a1', b1' constant inside a row's span, the point's acceleration is
///   `|w|^2 = a1'^2 + b1'^2` times h toward the deck's point, which lightens
///   the weight: `-m d (g cos a1 - |w|^2 h)`. Left out: that acceleration's
///   level part, `|w|^2 h` times the point's reach off the vertical (under
///   `|a1| + |b1|`), on the camera's height e over the point, under the
///   claim's tolerance.
/// - The variant undoes the deck's turns in its own order: the camera turns
///   by the commutator `rot(x, a1) rot(y, b1) rot(x, -a1) rot(y, -b1)`, its
///   tilt derived at every frame.
#[test]
#[expect(
    clippy::many_single_char_names,
    clippy::too_many_lines,
    reason = "the gimbal's closed form in its symbols, as the README writes it, in its order"
)]
fn the_gimbals_level_tilt_and_holding_torque_are_derived_from_its_scene() {
    let name = "21-gimbal";
    let (sc, ex) = scene_and_expects(name);
    let dir = examples_dir().join(name);
    let readme = flat(&std::fs::read_to_string(dir.join("README.md")).unwrap());
    let claims = loads(&std::fs::read_to_string(dir.join("claims.json")).unwrap()).unwrap();
    let claim = |k: usize| at(&claims, &["claims", &k.to_string()]);
    let of = |k: usize| at(claim(k), &["of"]).as_str().unwrap().to_string();
    let says = |k: usize| at(claim(k), &["says"]).as_str().unwrap().to_string();
    let tol = |k: usize| number(claim(k), "tol").1;
    // the version: a scene with a universal is written as the joints' (rung AC.2)
    assert_eq!(
        at(&sc, &["involve_scene"]),
        &Json::Int(involve_scene::BALL_SCENE_VERSION)
    );
    // the layout: the deck a universal on the world, the gimbal one on the deck, the camera on it
    let deck = body_of(&sc, "Deck");
    let gimbal = body_of(&sc, "Gimbal");
    let camera = body_of(&sc, "Camera");
    for (b, parent) in [(deck, None), (gimbal, Some("Deck"))] {
        assert_eq!(at(b, &["kind"]).as_str(), Some("universal"));
        assert_eq!(b.get("parent").and_then(Json::as_str), parent);
    }
    assert_eq!(at(camera, &["kind"]).as_str(), Some("fixed"));
    assert_eq!(at(camera, &["parent"]).as_str(), Some("Gimbal"));
    assert!(
        camera.get("quaternion").is_none(),
        "the camera level at the scene's pose"
    );
    let (xa, xb) = (triple(deck, "axis_a"), triple(deck, "axis_b"));
    assert_eq!((xa, xb), ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]));
    assert_eq!(
        (triple(gimbal, "axis_a"), triple(gimbal, "axis_b")),
        (xb, xa),
        "the gimbal's axes the deck's in the other order"
    );
    let p0 = triple(deck, "point");
    let p1 = triple(gimbal, "point");
    assert_eq!(p0, [0.0; 3]);
    assert_eq!(
        (p1[0], p1[1]),
        (0.0, 0.0),
        "the gimbal's point over the deck's"
    );
    let h = p1[2] - p0[2];
    let cam = triple(camera, "position");
    let (d, e) = (cam[0] - p1[0], cam[2] - p1[2]);
    assert_eq!(cam[1], 0.0);
    assert!(
        camera.get("com").is_none(),
        "the camera's centre of mass at its position"
    );
    let m = f(camera, &["mass"]);
    // the gimbal's own centre of mass on its point: its weight has no moment there
    assert_eq!(triple(gimbal, "com"), p1);
    // the tables: the gimbal's each the negative of the deck's other, at the same rows
    let (a1, b1) = (angle_table(&sc, "Deck", "a"), angle_table(&sc, "Deck", "b"));
    let (a2, b2) = (
        angle_table(&sc, "Gimbal", "a"),
        angle_table(&sc, "Gimbal", "b"),
    );
    let neg = |t: &[(f64, f64)]| t.iter().map(|(t, x)| (*t, -x)).collect::<Vec<_>>();
    assert_eq!(a2, neg(&b1));
    assert_eq!(b2, neg(&a1));
    let lin = |rows: &[(f64, f64)], t: f64| {
        let k = rows.partition_point(|r| r.0 <= t).clamp(1, rows.len() - 1);
        let ((t0, x0), (t1, x1)) = (rows[k - 1], rows[k]);
        x0 + (x1 - x0) * (t - t0) / (t1 - t0)
    };
    // every frame: the camera level, the deck's largest tilt and the variant's
    let rate = f(&sc, &["scenario", "output_rate"]);
    let dur = f(&sc, &["scenario", "duration"]);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a frame count, small and whole"
    )]
    let frames = (dur * rate).round() as u32;
    let (mut cam_tilt, mut deck_max, mut at_max, mut swapped) = (0.0_f64, 0.0_f64, 0.0, 0.0_f64);
    for k in 0..=frames {
        let t = f64::from(k) / rate;
        let (x, y) = (lin(&a1, t), lin(&b1, t));
        let rd = mul3(&rot(xa, x), &rot(xb, y));
        let rc = mul3(&rd, &mul3(&rot(xb, lin(&a2, t)), &rot(xa, lin(&b2, t))));
        cam_tilt = cam_tilt.max(tilt3(&rc));
        if tilt3(&rd) > deck_max {
            (deck_max, at_max) = (tilt3(&rd), t);
        }
        // the variant: the gimbal about x then y, its a-table the old b's (-a1), its b the old a's
        let rv = mul3(&rd, &mul3(&rot(xa, lin(&b2, t)), &rot(xb, lin(&a2, t))));
        swapped = swapped.max(tilt3(&rv));
    }
    assert_eq!(ex[0], "0");
    assert_eq!(of(0), "max(tilt[Camera])");
    assert!(cam_tilt < tol(0) / 100.0, "the camera's tilt {cam_tilt:e}");
    // the deck's: at a row of both tables, its acos(cos a cos b)
    assert_eq!(of(1), "max(tilt[Deck])");
    rounds_to("the deck's largest tilt", deck_max, &ex[1]);
    let (am, bm) = (lin(&a1, at_max), lin(&b1, at_max));
    assert!((deck_max - (am.cos() * bm.cos()).acos()).abs() < 1e-15);
    // a number as the page writes it: the binary fraction's tail rounded off
    let short = |x: f64| format!("{}", (x * 1e12).round() / 1e12);
    assert!(says(1).contains(&format!(
        "acos(cos {} x cos {}) = {} rad, at {} s",
        short(am),
        short(bm),
        ex[1],
        short(at_max)
    )));
    // the holding torque at 3.5 s, inside a row's span
    let g = -f(&sc, &["scenario", "gravity", "2"]);
    let ts = 3.5;
    assert_eq!(of(2), format!("drive[Gimbal:a]@t={ts}"));
    let ((a, da), (b, db)) = (table_at(&a1, ts), table_at(&b1, ts));
    let w2 = da * da + db * db;
    let torque = -m * d * (g * a.cos() - w2 * h);
    rounds_to("the gimbal's holding torque", torque, &ex[2]);
    assert!(says(2).contains(&format!(
        "-{} x {} x ({} x cos {} - {} x {})",
        short(m),
        short(d),
        short(g),
        short(a),
        short(w2),
        short(h)
    )));
    // the centripetal share the claim needs, and the step's chord error on it (the README's)
    let share = m * d * w2 * h;
    assert!(readme.contains(&format!("is {share:.1e} N m of it")));
    assert!(
        (share / tol(2)).round() == 6.0 && readme.contains("six times its tolerance"),
        "the share {share:e} over the tolerance"
    );
    let hstep = f(&sc, &["tendons", "settings", "step"]);
    assert!(share * w2.sqrt() * hstep / 2.0 < 1e-9 && readme.contains("under 1e-9 N m"));
    let left = m * e * w2 * h * (a.abs() + b.abs());
    assert!(readme.contains(&format!("under {left:.1e} N m, inside the tolerance")));
    let rounding = (torque - ex[2].parse::<f64>().unwrap()).abs();
    assert!(
        left + rounding < tol(2),
        "what the closed form leaves out, {left:e} N m, and its rounding, {rounding:e}, under \
         the claim's tolerance"
    );
    // the lead: slack all the way
    assert_eq!(of(3), "max(tension[lead:0])");
    // the variant: the commutator's tilt
    let vx = variant_expects(name, 0);
    rounds_to("the variant's tilt", swapped, &vx[0]);
    for w in [
        "R_d = rot(x, a) rot(y, b)",
        "rot(y, -b) rot(x, -a)",
        "|w|^2 = a'^2 + b'^2",
        "rot(x, a) rot(y, b) rot(x, -a) rot(y, -b)",
    ] {
        assert!(readme.contains(w), "the README does not say {w:?}");
    }
    for x in [&ex[1], &ex[2], &vx[0]] {
        assert!(readme.contains(x.as_str()), "the README does not give {x}");
    }
    println!(
        "21-gimbal: the camera's tilt {cam_tilt:e} rad; the deck's {deck_max:.9} rad at \
         {at_max} s; the holding torque {torque:.9} N m ({left:e} left out); the variant's tilt \
         {swapped:.12} rad"
    );
}

// -- rung AD.8 (1.20.0): the lid's example, derived from its scene ------------------------------

/// The lid's force law `name` in `sc`: its lid point's x (the lever along
/// the lid, the point on the lid's frame line) and its world point's depth
/// under it at the seat (the scene lays each straight below its lid point),
/// with the entry itself.
fn lid_law<'a>(sc: &'a Json, name: &str) -> (f64, f64, &'a Json) {
    let Json::Array(xs) = at(sc, &["tendons", "forces"]) else {
        panic!("the lid's force laws are a list")
    };
    let e = xs
        .iter()
        .find(|x| x.get("name").and_then(Json::as_str) == Some(name))
        .unwrap_or_else(|| panic!("no force law {name}"));
    assert_eq!(
        at(e, &["body_a"]).as_str(),
        Some("Lid"),
        "{name} is on the lid"
    );
    assert!(
        e.get("body_b").is_none(),
        "{name}'s second end is the world's"
    );
    let x = f(e, &["point_a", "0"]);
    assert_eq!(
        (f(e, &["point_a", "1"]), f(e, &["point_a", "2"])),
        (0.0, 0.0),
        "{name}'s lid point is on the lid's frame line"
    );
    assert_eq!(
        (f(e, &["point_b", "0"]), f(e, &["point_b", "1"])),
        (x, 0.0),
        "{name}'s world point is straight below its lid point at the seat"
    );
    (x, -f(e, &["point_b", "2"]), e)
}

/// The lid's force law at lever `x` with its world point `depth` under the
/// seat, at the lid's angle `phi` over the seat: its length and that
/// length's rate per radian, dL/dphi (the lid point at
/// (x cos phi, 0, x sin phi), the world point at (x, 0, -depth)).
fn lid_line(x: f64, depth: f64, phi: f64) -> (f64, f64) {
    let (ux, uz) = (x * phi.cos() - x, x * phi.sin() + depth);
    let l = ux.hypot(uz);
    (l, (-ux * x * phi.sin() + uz * x * phi.cos()) / l)
}

/// docs/examples/22-lid: a lid on its torsion spring, let go open, closing
/// against its damper onto its bumper, where its magnet holds it until a
/// finger's ramped pull releases it.  Every number from the scene:
///
/// - the closing time, the bumper's strike (its length first under its
///   free length), from the lid's equation of motion about its hinge,
///   `J phi'' = -m g d cos phi + k (phi_r - phi) - sum P_i dL_i/dphi`,
///   `phi` the lid's angle over its seat (`phi_r` the spring's rest there,
///   its lay's angle plus its `rest`), each force law's P in its own law
///   (`model.md`, "Force laws"), integrated by fourth-order Runge-Kutta at
///   a step a hundredth of the run's from the lay at rest; the run's
///   backward Euler is first order, its error at the strike measured at
///   3.5e-5 s, under a tenth of the claim's tolerance (AD.8's record);
/// - the release force in closed form: at the seat every line is vertical
///   and the bumper's push has fallen to zero as the lid lifts off, so the
///   finger's pull P at the front edge r balances the weight's moment, the
///   magnet's holding force at the seat's gap on its lever and the torsion
///   spring's moment, `P = (m g d + F0 (g0 / (g0 + g))^2 a - k phi_r) / r`;
///   the run reads it as the ramp's rate times the time past its start at
///   which the bumper is back at its free length, late by the dampers' drag
///   as the pad relaxes under the ramp, `(c_b b^2 + c_d c_l^2) rate / (k_b
///   b^2)`, held here under the claim's tolerance.
#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "the lid's equation in its symbols, as the page writes it"
)]
#[expect(
    clippy::too_many_lines,
    reason = "one example's derivation, the scene read then each claim"
)]
fn the_lids_closing_time_and_release_force_are_derived_from_its_scene() {
    let name = "22-lid";
    let (sc, ex) = scene_and_expects(name);
    let lid = at(&sc, &["bodies", "2"]);
    assert_eq!(at(lid, &["name"]).as_str(), Some("Lid"));
    assert_eq!(at(lid, &["kind"]).as_str(), Some("hinge"));
    for (k, want) in [(0, 0.0), (1, -1.0), (2, 0.0)] {
        assert_eq!(
            f(lid, &["axis", &k.to_string()]),
            want,
            "the hinge is about -y"
        );
    }
    // the lay's angle over the seat: the pose's turn about -y
    let quat = |k: usize| f(lid, &["quaternion", &k.to_string()]);
    assert_eq!(
        (quat(0), quat(2)),
        (0.0, 0.0),
        "the lid is laid turned about y alone"
    );
    let phi0 = 2.0 * (-quat(1)).atan2(quat(3));
    let m = f(lid, &["mass"]);
    let d = f(lid, &["com", "0"]);
    let jj = f(lid, &["inertia", "1", "1"]) + m * d * d;
    let g = -f(&sc, &["scenario", "gravity", "2"]);
    let spring = at(&sc, &["tendons", "springs", "0"]);
    assert_eq!(at(spring, &["joint"]).as_str(), Some("Lid"));
    let kt = f(spring, &["stiffness"]);
    let phi_r = phi0 + f(spring, &["rest"]);
    let (cl, dd, damper) = lid_law(&sc, "soft");
    let cd = f(damper, &["damping"]);
    let (b, db, bumper) = lid_law(&sc, "pad");
    let (kb, cb, l0) = (
        f(bumper, &["stiffness"]),
        f(bumper, &["damping"]),
        f(bumper, &["rest_length"]),
    );
    assert_eq!(l0, db, "the pad just touches at the seat");
    let (a, gs, magnet) = lid_law(&sc, "catch");
    let (f0, g0) = (f(magnet, &["F0"]), f(magnet, &["g0"]));
    // the finger: a ramp at the front edge, straight up
    let load = at(&sc, &["scenario", "loads", "0"]);
    let r = f(load, &["point", "0"]);
    let row = |k: usize, c: usize| f(load, &["force", &k.to_string(), &c.to_string()]);
    assert_eq!(
        (row(1, 3), row(0, 3)),
        (0.0, 0.0),
        "nothing pulls before the ramp"
    );
    let t1 = row(1, 0);
    let rate = row(2, 3) / (row(2, 0) - t1);
    // the lid's angular acceleration at phi, w (before the strike the bumper is open)
    let accel = |phi: f64, w: f64| {
        let mut moment = -m * g * d * phi.cos() + kt * (phi_r - phi);
        let gd = lid_line(cl, dd, phi).1;
        moment -= cd * gd * w * gd;
        let (lb, gb) = lid_line(b, db, phi);
        if lb < l0 {
            moment -= (kb * (lb - l0) + cb * gb * w).min(0.0) * gb;
        }
        let (lm, gm) = lid_line(a, gs, phi);
        moment -= f0 * (g0 / (g0 + lm)).powi(2) * gm;
        moment / jj
    };
    let h = f(&sc, &["tendons", "settings", "step"]) / 100.0;
    let (mut phi, mut w, mut t) = (phi0, 0.0, 0.0);
    let closing = loop {
        let k1 = (w, accel(phi, w));
        let k2 = (
            w + h / 2.0 * k1.1,
            accel(phi + h / 2.0 * k1.0, w + h / 2.0 * k1.1),
        );
        let k3 = (
            w + h / 2.0 * k2.1,
            accel(phi + h / 2.0 * k2.0, w + h / 2.0 * k2.1),
        );
        let k4 = (w + h * k3.1, accel(phi + h * k3.0, w + h * k3.1));
        let next = phi + h / 6.0 * (k1.0 + 2.0 * k2.0 + 2.0 * k3.0 + k4.0);
        let (before, after) = (lid_line(b, db, phi).0, lid_line(b, db, next).0);
        if after < l0 {
            break t + h * (before - l0) / (before - after);
        }
        w += h / 6.0 * (k1.1 + 2.0 * k2.1 + 2.0 * k3.1 + k4.1);
        phi = next;
        t += h;
        assert!(t < 10.0, "the lid never closes");
    };
    let hold = f0 * (g0 / (g0 + gs)).powi(2);
    let release = (m * g * d + hold * a - kt * phi_r) / r;
    let drag = (cb * b * b + cd * cl * cl) * rate / (kb * b * b);
    // the claims, in claims.json's order
    rounds_to("the closing time", closing, &ex[0]);
    rounds_to("the release force", release, &ex[1]);
    let claims =
        loads(&std::fs::read_to_string(examples_dir().join(name).join("claims.json")).unwrap())
            .unwrap();
    let Some(Json::Array(cs)) = claims.get("claims") else {
        panic!("{name}: no claims")
    };
    let tol = |k: usize| number(&cs[k], "tol").1;
    let of = |k: usize| cs[k].get("of").and_then(Json::as_str).unwrap().to_string();
    assert_eq!(of(0), format!("first_below(force_law_length[pad], {l0})"));
    assert_eq!(
        of(1),
        format!("(last_below(force_law_length[pad], {l0}) - {t1}) * {rate}")
    );
    let rounding = (release - ex[1].parse::<f64>().unwrap()).abs();
    assert!(
        drag + rounding < tol(1),
        "the dampers' drag on the release, {drag} N, and the claim's rounding, {rounding} N, \
         are not under its tolerance"
    );
    let page = flat(&page());
    for said in [
        format!("phi0 = {phi0:.6} rad"),
        format!("phi_r = {phi_r:.6} rad"),
        format!("J = {jj:.3e} kg m^2"),
        format!("F0 (g0 / (g0 + g))^2 = {hold:.6} N"),
        format!("({m} x {g} x {d} + {hold:.6} x {a} - {kt} x {phi_r:.6}) / {r} = {release:.6} N"),
        format!("{drag:.5} N"),
    ] {
        assert!(
            page.contains(&said),
            "building-scenes.md does not say {said:?}"
        );
    }
    println!(
        "22-lid: phi0 {phi0:.9} rad, phi_r {phi_r:.9} rad, J {jj:e} kg m^2; closing at \
         {closing:.9} s; the magnet's hold {hold:.9} N, the release {release:.9} N (the dampers' \
         drag {drag:.6} N)"
    );
}
