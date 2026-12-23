//! The mesh oracle: the mesh queries equal the oracle's on every distinct
//! mesh of the reference set's T2 and L5 scenes (mk2 as exported for its
//! runs, the 218 k-face drum included) and T1's boxes, on 10^4 random
//! points and 10^4 random segments of each kind: the build (winding,
//! `r_small`, the small / big split, the pseudo-normals), `query` at two
//! reaches (the face equal; the signed distance, closest point and
//! direction within 1e-12), the route monitor's inside test and `contains`
//! (equal), and the crossings of short segments (`segment_hits`) and long
//! ones (`segment_hits_chunked`): the same (segment, face) pairs, in the
//! same order, t within 1e-12.
//!
//! Provenance: the answers (`reference/oracles/geom/meshes`, frozen) were
//! made by the first engine's mesh queries on 2026-11-10, with a fixed
//! seed, beside the geometry oracle (`oracle.rs`); the index names the
//! tool, commit, seed and date.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

mod common;

use common::{REL, Worst, arr, b, f, g, i, index, raw_f64, raw_i64, rel, rows3, sha256, v3, vecf};
use involve_geom::MeshQuery;
use involve_geom::consts::ROUTE_REACH;
use involve_scene::load_stl;

#[expect(
    clippy::many_single_char_names,
    reason = "a test's quantities, named as in its derivation"
)]
#[expect(
    clippy::cast_possible_wrap,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
fn hits_equal(
    w: &mut Worst,
    what: &str,
    rust: &[(usize, u32, f64)],
    si: &[i64],
    fi: &[i64],
    t: &[f64],
    case: &str,
) {
    let r: Vec<(i64, i64)> = rust.iter().map(|h| (h.0 as i64, i64::from(h.1))).collect();
    let p: Vec<(i64, i64)> = si.iter().zip(fi).map(|(a, b)| (*a, *b)).collect();
    if r != p {
        let first = r
            .iter()
            .zip(&p)
            .position(|(a, b)| a != b)
            .unwrap_or(r.len().min(p.len()));
        w.exact(
            &format!("{what} pairs"),
            r.get(first).copied(),
            p.get(first).copied(),
            &format!("{case} (involve {} hits, oracle {})", r.len(), p.len()),
        );
        return;
    }
    w.exact(&format!("{what} pairs"), r.len(), p.len(), case);
    // t in [0, 1] along the segment: relative to the segment, i.e. to 1
    for (h, &tp) in rust.iter().zip(t) {
        let e = w
            .rows
            .entry(format!("{what} t"))
            .or_insert((0.0, 0, String::new()));
        e.1 += 1;
        let d = (h.2 - tp).abs();
        if d > e.0 {
            e.0 = d;
            e.2 = format!(
                "{case}: segment {} face {} involve {} oracle {}",
                h.0, h.1, h.2, tp
            );
        }
    }
}

#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "a test's quantities, named as in its derivation"
)]
#[expect(
    clippy::too_many_lines,
    reason = "one procedure in the order of the original it ports; split, its parts would pass most of its locals between them"
)]
#[expect(
    clippy::cast_possible_wrap,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
fn mesh_queries_equal_meshquery() {
    let Some(idx) = index() else { return };
    let meshes = arr(g(&idx, "meshes"));
    assert!(
        !meshes.is_empty(),
        "the oracle has no meshes (made with --no-meshes?)"
    );
    let reaches = vecf(g(&idx, "reaches"));
    let mut w = Worst::default();
    let mut ties = 0usize;
    let mut total_q = 0usize;
    let mut timing = Vec::new();
    for m in meshes {
        let name = g(m, "name").as_str().unwrap();
        // relative to the reference set's root (1.0.0)
        let src = involve_testkit::reference_dir().join(g(m, "source").as_str().unwrap());
        let data = std::fs::read(&src).unwrap_or_else(|e| panic!("{}: {e}", src.display()));
        assert_eq!(
            sha256(&data),
            g(m, "sha256").as_str().unwrap(),
            "{} changed since the oracle was made",
            src.display()
        );
        let mesh = load_stl(&src).expect("the STL loads");
        let t0 = std::time::Instant::now();
        let mq = MeshQuery::from_arrays(&mesh.vertices, &mesh.faces);
        let t_build = t0.elapsed().as_secs_f64();
        let dir = common::oracle_dir().join("meshes").join(name);
        let a = g(m, "arrays");
        let case = name.to_string();
        // the build
        w.exact("faces", mq.faces.len() as i64, i(g(m, "faces")), &case);
        w.exact("flipped", mq.flipped, b(g(m, "flipped")), &case);
        w.see1("r_small", mq.r_small, f(g(m, "r_small")), &case);
        w.exact("n_small", mq.small.len() as i64, i(g(m, "n_small")), &case);
        let big: Vec<i64> = raw_i64(&dir, g(a, "big"));
        w.exact(
            "big faces",
            mq.big.iter().map(|&x| i64::from(x)).collect::<Vec<_>>(),
            big,
            &case,
        );
        let bb = arr(g(m, "bbox"));
        w.see3("bbox lo", mq.bbox.0, v3(&bb[0]), &case);
        w.see3("bbox hi", mq.bbox.1, v3(&bb[1]), &case);
        let pn = raw_f64(&dir, g(a, "pn"));
        let mine: Vec<f64> = mq.pn.iter().flatten().flatten().copied().collect();
        // unit vectors: their 1e-12 is absolute
        w.see("pseudo-normals", &mine, &pn, &case);
        // queries
        let pts = rows3(&raw_f64(&dir, g(a, "P")));
        let t1 = std::time::Instant::now();
        for &reach in &reaches {
            let tag = format!("q{}", py_g(reach));
            let sd = raw_f64(&dir, g(a, &format!("{tag}_sd")));
            let cp = rows3(&raw_f64(&dir, g(a, &format!("{tag}_cp"))));
            let u = rows3(&raw_f64(&dir, g(a, &format!("{tag}_u"))));
            let face = raw_i64(&dir, g(a, &format!("{tag}_face")));
            for (k, &p) in pts.iter().enumerate() {
                let r = mq.nearest(p, reach);
                total_q += 1;
                let c = format!("{case} reach {reach} point {k} {p:?}");
                if r.face != face[k] {
                    // equal only as a tie: the same distance and closest
                    // point from two faces sharing the feature
                    let tie = r.face >= 0
                        && face[k] >= 0
                        && rel(&[r.sd], &[sd[k]]) <= REL
                        && rel(&r.cp, &cp[k]) <= REL;
                    if tie {
                        ties += 1;
                    }
                    w.exact("query face (not a tie)", tie, true, &c);
                }
                w.see1("query signed distance", r.sd, sd[k], &c);
                if face[k] >= 0 {
                    w.see3("query closest point", r.cp, cp[k], &c);
                    w.see3("query direction", r.u, u[k], &c);
                }
            }
        }
        let t_query = t1.elapsed().as_secs_f64();
        // the route monitor's inside test, and contains
        let t2 = std::time::Instant::now();
        let ins = mq.inside(&pts, ROUTE_REACH);
        let py_ins = raw_i64(&dir, g(a, "inside"));
        let bad = ins
            .iter()
            .zip(&py_ins)
            .filter(|(r, p)| i64::from(**r) != **p)
            .count();
        w.exact("inside (route monitor)", bad, 0, &case);
        let py_c = raw_i64(&dir, g(a, "contains"));
        let cont = mq.contains(&pts[..py_c.len()]);
        let bad = cont
            .iter()
            .zip(&py_c)
            .filter(|(r, p)| i64::from(**r) != **p)
            .count();
        w.exact("contains", bad, 0, &case);
        let t_inside = t2.elapsed().as_secs_f64();
        // crossings
        let t3 = std::time::Instant::now();
        let (s0, s1) = (
            rows3(&raw_f64(&dir, g(a, "s0"))),
            rows3(&raw_f64(&dir, g(a, "s1"))),
        );
        let hits = mq.segment_hits(&s0, &s1);
        hits_equal(
            &mut w,
            "segment_hits",
            &hits,
            &raw_i64(&dir, g(a, "h_si")),
            &raw_i64(&dir, g(a, "h_fi")),
            &raw_f64(&dir, g(a, "h_t")),
            &case,
        );
        let (c0, c1) = (
            rows3(&raw_f64(&dir, g(a, "c0"))),
            rows3(&raw_f64(&dir, g(a, "c1"))),
        );
        let hits = mq.segment_hits_chunked(&c0, &c1);
        hits_equal(
            &mut w,
            "segment_hits_chunked",
            &hits,
            &raw_i64(&dir, g(a, "c_si")),
            &raw_i64(&dir, g(a, "c_fi")),
            &raw_f64(&dir, g(a, "c_t")),
            &case,
        );
        let t_hits = t3.elapsed().as_secs_f64();
        timing.push(format!(
            "  {name:36} {:7} faces: build {t_build:.3} s, {} queries {t_query:.3} s, inside + {} contains {t_inside:.3} s, 2 x {} segments {t_hits:.3} s (the oracle's tool {:.1} s for all)",
            mq.faces.len(),
            pts.len() * reaches.len(),
            py_c.len(),
            s0.len(),
            f(g(m, "seconds"))
        ));
    }
    for t in &timing {
        println!("{t}");
    }
    println!("{total_q} queries, {ties} answered by another face at an exact tie");
    w.check("mesh queries");
}

/// A reach as the oracle names its files by it (`%g`: `0.002`, `0.0001`).
#[expect(
    clippy::float_cmp,
    reason = "a value read back or computed by the same arithmetic must equal its expectation to the bit"
)]
fn py_g(x: f64) -> String {
    if x == 0.002 {
        "0.002".into()
    } else if x == 1e-4 {
        "0.0001".into()
    } else {
        panic!("reach {x}: add its name")
    }
}
