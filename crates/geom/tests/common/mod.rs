//! What the geometry crate's integration tests share: where Python's
//! answers are (`involve-py/tools/geom_oracle.py` writes them into
//! `involve-py/out/rust/geom-oracle`, git-ignored), reading them, building
//! the crate's frames and nodes from the scene fields they record, and the
//! comparison at RUST-GOAL.md's 1e-12 relative.

#![allow(dead_code)]
// `!(e <= limit)` fails a NaN as well as a large difference, which `e > limit`
// would let through; and the loops index several parallel arrays at once, as
// the Python they mirror does.
#![allow(clippy::neg_cmp_op_on_partial_ord, clippy::needless_range_loop)]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use involve_geom::num::V3;
use involve_geom::pose::{Frame, Joint};
use involve_geom::route::{Circle, NodeGeom, RouteNode, winding};
use involve_scene::json::{self, Json};

#[path = "../../../scene/tests/common/mod.rs"]
mod scene_common;
pub use scene_common::sha256;

/// RUST-GOAL.md, rung R.2: "Rust matches within 1e-12 relative".
pub const REL: f64 = 1e-12;

/// `/workspace/involve-py`.
pub fn involve_py() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../involve-py")
}

/// The oracle's folder (INVOLVE_GEOM_ORACLE overrides).
pub fn oracle_dir() -> PathBuf {
    std::env::var_os("INVOLVE_GEOM_ORACLE")
        .map(PathBuf::from)
        .unwrap_or_else(|| involve_py().join("out/rust/geom-oracle"))
}

/// The oracle's index, checked current: the Python files its answers come
/// from and every mesh it read must still have the digests it recorded.
/// Missing, it fails with how to make it, unless INVOLVE_NO_ORACLE is set
/// (CI: neither Python nor the git-ignored reference set is there), when
/// the caller skips.
pub fn index() -> Option<Json> {
    let p = oracle_dir().join("index.json");
    let text = match std::fs::read_to_string(&p) {
        Ok(t) => t,
        Err(e) if std::env::var_os("INVOLVE_NO_ORACLE").is_some() => {
            println!("SKIPPED: no geometry oracle at {} ({e}) and INVOLVE_NO_ORACLE is set", p.display());
            return None;
        }
        Err(e) => panic!(
            "no geometry oracle at {} ({e}).  Make it with\n    cd involve-py && python3 tools/geom_oracle.py\n\
             (Python's tendon geometry and MeshQuery on random inputs; ~4 min), or set INVOLVE_NO_ORACLE=1 \
             where there is no Python reference (CI)",
            p.display()
        ),
    };
    let idx = json::loads(&text).expect("the oracle's index is JSON");
    let src = idx.get("sources").expect("index: sources");
    if let Json::Object(kv) = src {
        for (f, h) in kv {
            let data = std::fs::read(involve_py().join(f)).unwrap_or_else(|e| panic!("{f}: {e}"));
            assert_eq!(
                sha256(&data),
                h.as_str().unwrap(),
                "the geometry oracle is stale: {f} changed since it was made (re-run \
                 `cd involve-py && python3 tools/geom_oracle.py`)"
            );
        }
    }
    Some(idx)
}

/// `geometry.json`, parsed.
pub fn geometry() -> Json {
    let p = oracle_dir().join("geometry.json");
    let text = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    json::loads(&text).expect("geometry.json is JSON")
}

// -- JSON helpers ---------------------------------------------------------------------------------------
pub fn arr(v: &Json) -> &[Json] {
    match v {
        Json::Array(a) => a,
        _ => panic!("expected an array, got {}", v.brief()),
    }
}

pub fn f(v: &Json) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("expected a number, got {}", v.brief()))
}

pub fn b(v: &Json) -> bool {
    match v {
        Json::Bool(b) => *b,
        _ => panic!("expected a bool, got {}", v.brief()),
    }
}

pub fn i(v: &Json) -> i64 {
    match v {
        Json::Int(i) => *i,
        _ => panic!("expected an int, got {}", v.brief()),
    }
}

pub fn g<'a>(v: &'a Json, k: &str) -> &'a Json {
    v.get(k).unwrap_or_else(|| panic!("missing field {k}"))
}

pub fn opt<'a>(v: &'a Json, k: &str) -> Option<&'a Json> {
    match v.get(k) {
        None | Some(Json::Null) => None,
        Some(x) => Some(x),
    }
}

pub fn v3(v: &Json) -> V3 {
    let a = arr(v);
    assert_eq!(a.len(), 3, "a 3-vector");
    [f(&a[0]), f(&a[1]), f(&a[2])]
}

pub fn vecf(v: &Json) -> Vec<f64> {
    arr(v).iter().map(f).collect()
}

pub fn mat(v: &Json) -> Vec<Vec<f64>> {
    arr(v).iter().map(vecf).collect()
}

// -- building the crate's inputs from the scene fields ------------------------------------------------
/// The bodies' frames, coordinates numbered in body order (as
/// TendonSolver numbers them), and their names.
pub fn frames(bodies: &Json) -> (Vec<Frame>, Vec<String>, usize) {
    let mut out = Vec::new();
    let mut names = Vec::new();
    let mut nq = 0;
    for b in arr(bodies) {
        let kind = g(b, "kind").as_str().unwrap();
        let joint = match kind {
            "fixed" => Joint::Fixed,
            "slide" => Joint::Slide,
            "hinge" | "driven" => Joint::Hinge,
            k => panic!("body kind {k}"),
        };
        let dof = if joint == Joint::Fixed {
            None
        } else {
            nq += 1;
            Some(nq - 1)
        };
        let q = vecf(g(b, "quaternion"));
        let fr = Frame::new(joint, v3(g(b, "position")), [q[0], q[1], q[2], q[3]], opt(b, "axis").map(v3), dof)
            .expect("a frame");
        out.push(fr);
        names.push(g(b, "name").as_str().unwrap().to_string());
    }
    (out, names, nq)
}

/// A node from its scene dict (`_compile`'s reading of it).
pub fn node(n: &Json, names: &[String]) -> RouteNode {
    let body = names.iter().position(|x| x == g(n, "body").as_str().unwrap()).expect("node body");
    let t = g(n, "type").as_str().unwrap();
    let turns = opt(n, "turns").map(i).unwrap_or(0);
    let geom = match t {
        "end" => NodeGeom::End { p: v3(g(n, "point")), normal: opt(n, "normal").map(|x| unit(v3(x))) },
        "via" => NodeGeom::Via { p: v3(g(n, "point")), normal: opt(n, "normal").map(|x| unit(v3(x))), turns },
        "wrap" | "drum" => {
            let r = f(g(n, "radius"));
            let circle = Circle::new(v3(g(n, "point")), v3(g(n, "axis")), opt(n, "ref").map(v3), r).expect("circle");
            if t == "wrap" {
                NodeGeom::Wrap { circle, turns }
            } else {
                let w = winding(
                    r,
                    opt(n, "pitch").map(f).unwrap_or(0.0),
                    opt(n, "anchor").map(f).unwrap_or(0.0),
                    opt(n, "z").map(f).unwrap_or(0.0),
                    f(g(n, "wound")),
                );
                NodeGeom::Drum { circle, winding: w }
            }
        }
        _ => panic!("node type {t}"),
    };
    RouteNode { body, geom }
}

fn unit(v: V3) -> V3 {
    involve_geom::pose::unit(v).expect("a unit normal")
}

// -- the comparison --------------------------------------------------------------------------------------
/// The worst relative difference seen for each named quantity, and the
/// count of comparisons; a test asserts every one at `REL` after printing
/// the table (so a failure shows the whole picture, not the first case).
#[derive(Default)]
pub struct Worst {
    pub rows: BTreeMap<String, (f64, usize, String)>,
    pub exact_fail: Vec<String>,
}

/// The relative difference of two arrays in the infinity norm,
/// `max|a - b| / max|b|` (exact equality when b is all zero), the measure
/// RUST-GOAL.md's 1e-12 is read as for a vector or matrix: its components
/// are compared against the quantity's own size, not each against itself
/// (a component that cancels to 1e-17 is not a quantity in its own right).
pub fn rel(a: &[f64], b: &[f64]) -> f64 {
    assert_eq!(a.len(), b.len(), "lengths");
    let scale = b.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    let mut diff = 0.0f64;
    for (x, y) in a.iter().zip(b) {
        if x.is_nan() && y.is_nan() {
            continue;
        }
        if x == y {
            continue;
        }
        let d = (x - y).abs();
        if d.is_nan() {
            return f64::INFINITY;
        }
        diff = diff.max(d);
    }
    if diff == 0.0 {
        0.0
    } else if scale == 0.0 || !scale.is_finite() {
        f64::INFINITY
    } else {
        diff / scale
    }
}

impl Worst {
    pub fn see(&mut self, what: &str, a: &[f64], b: &[f64], case: &str) {
        let r = rel(a, b);
        let e = self.rows.entry(what.to_string()).or_insert((0.0, 0, String::new()));
        e.1 += 1;
        if r > e.0 || (r.is_nan() && !e.0.is_nan()) {
            *e = (r, e.1, format!("{case}: rust {a:?} python {b:?}"));
        }
    }

    pub fn see1(&mut self, what: &str, a: f64, b: f64, case: &str) {
        self.see(what, &[a], &[b], case)
    }

    pub fn see3(&mut self, what: &str, a: V3, b: V3, case: &str) {
        self.see(what, &a, &b, case)
    }

    pub fn exact<T: PartialEq + std::fmt::Debug>(&mut self, what: &str, a: T, b: T, case: &str) {
        let e = self.rows.entry(what.to_string()).or_insert((0.0, 0, String::new()));
        e.1 += 1;
        if a != b {
            self.exact_fail.push(format!("{what} {case}: rust {a:?} python {b:?}"));
            e.0 = f64::INFINITY;
        }
    }

    /// Prints the table and fails if any quantity is over `REL` or any
    /// exact comparison differed.
    pub fn check(&self, title: &str) {
        println!("{title}: worst relative difference from Python, by quantity (limit {REL:e})");
        for (k, (r, n, case)) in &self.rows {
            println!("  {k:28} {r:10.3e}  over {n} comparisons");
            if *r > REL {
                println!("      worst: {case}");
            }
        }
        for e in self.exact_fail.iter().take(20) {
            println!("  EXACT: {e}");
        }
        let bad: Vec<&String> = self.rows.iter().filter(|(_, (r, ..))| !(*r <= REL)).map(|(k, _)| k).collect();
        assert!(bad.is_empty() && self.exact_fail.is_empty(), "{title}: over 1e-12 relative or inexact: {bad:?}");
    }
}

/// A small deterministic generator (splitmix64) for the tests' own random
/// inputs, so they run the same everywhere without a crate.
pub struct Rng(pub u64);

impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }

    /// Uniform in [0, 1).
    pub fn unif(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }

    pub fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.unif()
    }

    pub fn normal(&mut self) -> f64 {
        let (u, v) = (self.unif().max(1e-300), self.unif());
        (-2.0 * u.ln()).sqrt() * (2.0 * std::f64::consts::PI * v).cos()
    }

    pub fn unit(&mut self) -> V3 {
        loop {
            let v = [self.normal(), self.normal(), self.normal()];
            let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
            if n > 1e-3 {
                return [v[0] / n, v[1] / n, v[2] / n];
            }
        }
    }
}

/// Reads a raw little-endian array the oracle wrote (`.f64` / `.i64`).
pub fn raw_f64(dir: &Path, spec: &Json) -> Vec<f64> {
    let bytes = std::fs::read(dir.join(g(spec, "file").as_str().unwrap())).expect("array file");
    bytes.chunks_exact(8).map(|c| f64::from_le_bytes(c.try_into().unwrap())).collect()
}

pub fn raw_i64(dir: &Path, spec: &Json) -> Vec<i64> {
    let bytes = std::fs::read(dir.join(g(spec, "file").as_str().unwrap())).expect("array file");
    bytes.chunks_exact(8).map(|c| i64::from_le_bytes(c.try_into().unwrap())).collect()
}

pub fn rows3(x: &[f64]) -> Vec<V3> {
    x.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect()
}
