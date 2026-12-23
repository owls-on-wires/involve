//! The geometry oracle for the tendon geometry: unit cases on random
//! inputs, each within `REL` (1e-12) relative of the oracle's answer, and
//! every cable of the reference set's T1, T2 and L5 scenes driven through
//! its reference trajectory (2000 random cases a function).
//!
//! Provenance: the answers (`reference/oracles/geom`, frozen) were made by
//! the first engine's geometry functions on 2026-11-10, with a fixed seed;
//! the index names the tool, commit, seed and date.  The test reads them
//! and never runs the first engine.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

mod common;

use common::{Worst, arr, b, f, frames, g, geometry, i, index, mat, node, opt, v3, vecf};
use involve_geom::num::M3;

use involve_geom::pose::{self, Pose};
use involve_geom::route::{self, Branch, NodeGeom, NodeWorld, Refs, Warm};
use involve_scene::json::Json;

fn flat(m: &M3) -> Vec<f64> {
    m.iter().flatten().copied().collect()
}

fn flat_rows(m: &[Vec<f64>]) -> Vec<f64> {
    m.iter().flatten().copied().collect()
}

#[test]
fn small_functions() {
    let Some(_) = index() else { return };
    let geo = geometry();
    let mut w = Worst::default();
    for (n, c) in arr(g(&geo, "unit")).iter().enumerate() {
        let v = v3(g(c, "v"));
        let out = pose::unit(v).expect("nonzero");
        w.see3("unit", out, v3(g(c, "out")), &format!("unit {n}"));
    }
    for (n, c) in arr(g(&geo, "quat_mat")).iter().enumerate() {
        let q = vecf(g(c, "q"));
        let out = pose::quat_mat([q[0], q[1], q[2], q[3]]);
        w.see(
            "quat_mat",
            &flat(&out),
            &flat_rows(&mat(g(c, "out"))),
            &format!("quat_mat {n}"),
        );
    }
    for (n, c) in arr(g(&geo, "rot")).iter().enumerate() {
        let out = pose::rot(v3(g(c, "a")), f(g(c, "ang")));
        w.see(
            "rot",
            &flat(&out),
            &flat_rows(&mat(g(c, "out"))),
            &format!("rot {n}"),
        );
    }
    for (n, c) in arr(g(&geo, "quat_mul")).iter().enumerate() {
        let (p, q) = (vecf(g(c, "p")), vecf(g(c, "q")));
        let out = pose::quat_mul([p[0], p[1], p[2], p[3]], [q[0], q[1], q[2], q[3]]);
        w.see(
            "quat_mul",
            &out,
            &vecf(g(c, "out")),
            &format!("quat_mul {n}"),
        );
    }
    for (n, c) in arr(g(&geo, "perp")).iter().enumerate() {
        w.see3(
            "perp",
            pose::perp(v3(g(c, "a"))),
            v3(g(c, "out")),
            &format!("perp {n}"),
        );
    }
    for (n, c) in arr(g(&geo, "near")).iter().enumerate() {
        w.see1(
            "near",
            pose::near(f(g(c, "x")), f(g(c, "ref"))),
            f(g(c, "out")),
            &format!("near {n}"),
        );
    }
    w.check("small functions");
}

#[test]
#[expect(
    clippy::many_single_char_names,
    reason = "a test's quantities, named as in its derivation"
)]
#[expect(
    clippy::cast_possible_truncation,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
#[expect(
    clippy::cast_sign_loss,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
fn poses_and_point_jacobians() {
    let Some(_) = index() else { return };
    let geo = geometry();
    let mut w = Worst::default();
    for (n, c) in arr(g(&geo, "frames")).iter().enumerate() {
        let (fr, _, nq) = frames(g(c, "bodies"));
        let q = vecf(g(c, "q"));
        assert_eq!(q.len(), nq);
        let b = &fr[i(g(c, "body")) as usize];
        let ps = b.pose(&q);
        let case = format!("frame {n}");
        w.see("pose R", &flat(&ps.r), &flat_rows(&mat(g(c, "R"))), &case);
        w.see3("pose p", ps.p, v3(g(c, "p")), &case);
        let x = v3(g(c, "x"));
        let j = b.jac(x, nq);
        w.see("jac", &j.concat(), &flat_rows(&mat(g(c, "jac"))), &case);
        if let Some(v) = opt(c, "vel") {
            w.see1("vel", b.vel(x, v3(g(c, "u"))), f(v), &case);
        }
    }
    w.check("poses and point Jacobians");
}

#[test]
fn node_frames() {
    let Some(_) = index() else { return };
    let geo = geometry();
    let mut w = Worst::default();
    let names = vec!["W".to_string()];
    for (n, c) in arr(g(&geo, "nodes")).iter().enumerate() {
        let node = node(g(c, "node"), &names);
        let out = g(c, "out");
        let case = format!("node {n}");
        let circle = node.circle().unwrap();
        w.see3("node a", circle.a, v3(g(out, "a")), &case);
        w.see3("node e1", circle.e1, v3(g(out, "e1")), &case);
        w.see3("node e2", circle.e2, v3(g(out, "e2")), &case);
        w.see3("node c", circle.c, v3(g(out, "c")), &case);
        w.see1("node r", circle.r, f(g(out, "r")), &case);
        match &node.geom {
            NodeGeom::Wrap { turns, .. } => {
                w.exact("wrap turns", *turns, i(g(out, "turns")), &case);
            }
            NodeGeom::Drum { winding, .. } => {
                w.see1("drum cz", winding.cz, f(g(out, "cz")), &case);
                w.see1("drum xs", winding.xs, f(g(out, "xs")), &case);
                w.see1("drum psi_a", winding.psi_a, f(g(out, "psi_a")), &case);
                w.see1("drum z_a", winding.z_a, f(g(out, "z_a")), &case);
                w.see1("drum wound0", winding.wound0, f(g(out, "wound0")), &case);
            }
            _ => unreachable!(),
        }
    }
    w.check("node frames");
}

fn world_of(circle: &route::Circle) -> NodeWorld {
    NodeWorld {
        c: circle.c,
        a: circle.a,
        e1: circle.e1,
        e2: circle.e2,
        ..Default::default()
    }
}

#[test]
fn wrap_and_drum_constructions() {
    let Some(_) = index() else { return };
    let geo = geometry();
    let mut w = Worst::default();
    let names = vec!["W".to_string()];
    for (n, c) in arr(g(&geo, "wrap")).iter().enumerate() {
        let node = node(g(c, "node"), &names);
        let NodeGeom::Wrap { circle, turns } = node.geom else {
            unreachable!()
        };
        let mut nw = world_of(&circle);
        let init = b(g(c, "init"));
        let mut nref = opt(c, "ref").map(|r| {
            let r = vecf(r);
            Branch::Wrap {
                t: r[0],
                d: r[1],
                tm: r[2],
            }
        });
        route::wrap(
            circle.r,
            turns,
            &mut nw,
            v3(g(c, "A")),
            v3(g(c, "B")),
            &mut nref,
            init,
        );
        let out = g(c, "out");
        let case = format!("wrap {n} (init {init})");
        w.see3("wrap in", nw.inp, v3(g(out, "in")), &case);
        w.see3("wrap out", nw.out, v3(g(out, "out")), &case);
        w.see3("wrap M", nw.m, v3(g(out, "M")), &case);
        w.see1("wrap arc_in", nw.arc_in, f(g(out, "arc_in")), &case);
        w.see1("wrap arc_out", nw.arc_out, f(g(out, "arc_out")), &case);
        w.see1("wrap cap", nw.cap, f(g(out, "cap")), &case);
        w.see1("wrap dth", nw.dth, f(g(out, "dth")), &case);
        w.see1("wrap tin", nw.tin, f(g(out, "tin")), &case);
        w.exact("wrap inside", nw.inside, b(g(out, "inside")), &case);
        let r = vecf(g(out, "_ref"));
        w.see("wrap _ref", &[nw.wref.0, nw.wref.1, nw.wref.2], &r, &case);
        let Some(Branch::Wrap { t, d, tm }) = nref else {
            panic!()
        };
        w.see("wrap nref", &[t, d, tm], &vecf(g(c, "nref")), &case);
    }
    for (n, c) in arr(g(&geo, "drum")).iter().enumerate() {
        let node = node(g(c, "node"), &names);
        let NodeGeom::Drum { circle, winding } = node.geom else {
            unreachable!()
        };
        let mut nw = world_of(&circle);
        let init = b(g(c, "init"));
        let mut nref = opt(c, "ref").map(|r| Branch::Drum(f(r)));
        route::drum(circle.r, &winding, &mut nw, v3(g(c, "P")), &mut nref, init);
        let out = g(c, "out");
        let case = format!("drum {n} (init {init})");
        w.see3("drum in", nw.inp, v3(g(out, "in")), &case);
        w.see3("drum Xp", nw.xp, v3(g(out, "Xp")), &case);
        w.see3("drum gpsi", nw.gpsi, v3(g(out, "gpsi")), &case);
        w.see1("drum psi", nw.psi, f(g(out, "psi")), &case);
        w.exact("drum inside", nw.inside, b(g(out, "inside")), &case);
        let Some(Branch::Drum(p)) = nref else {
            panic!()
        };
        w.see1("drum nref", p, f(g(c, "nref")), &case);
    }
    w.check("wrap and drum constructions");
}

/// The oracle's refs (`[kind, k, value]`) as the crate's.
#[expect(
    clippy::many_single_char_names,
    reason = "a test's quantities, named as in its derivation"
)]
#[expect(
    clippy::cast_possible_truncation,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
#[expect(
    clippy::cast_sign_loss,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
fn refs_of(v: &Json, k_nodes: usize) -> Refs {
    let mut r: Refs = vec![None; k_nodes];
    for e in arr(v) {
        let e = arr(e);
        let k = i(&e[1]) as usize;
        r[k] = Some(match e[0].as_str().unwrap() {
            "w" => {
                let x = vecf(&e[2]);
                Branch::Wrap {
                    t: x[0],
                    d: x[1],
                    tm: x[2],
                }
            }
            _ => Branch::Drum(f(&e[2])),
        });
    }
    r
}

fn refs_flat(r: &Refs) -> Vec<f64> {
    r.iter()
        .flatten()
        .flat_map(|b| match *b {
            Branch::Wrap { t, d, tm } => vec![t, d, tm],
            Branch::Drum(p) => vec![p],
        })
        .collect()
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
#[expect(
    clippy::cast_sign_loss,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
fn warm_of(v: &Json, k_nodes: usize) -> Warm {
    let mut out: Warm = vec![None; k_nodes];
    for e in arr(v) {
        let e = arr(e);
        out[i(&e[0]) as usize] = Some((v3(&e[1]), v3(&e[2])));
    }
    out
}

/// One evaluation's outputs against the oracle's.
#[expect(
    clippy::many_single_char_names,
    reason = "a test's quantities, named as in its derivation"
)]
#[expect(
    clippy::too_many_lines,
    reason = "one procedure in the order of the original it ports; split, its parts would pass most of its locals between them"
)]
#[expect(
    clippy::cast_possible_truncation,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
#[expect(
    clippy::cast_possible_wrap,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
#[expect(
    clippy::cast_sign_loss,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
fn compare_geometry(
    w: &mut Worst,
    cg: &route::CableGeometry,
    nodes: &[route::RouteNode],
    py: &Json,
    case: &str,
) {
    let pw = arr(g(py, "W"));
    for (k, (n, nw)) in nodes.iter().zip(&cg.w).enumerate() {
        let p = &pw[k];
        let c = format!("{case} node {k}");
        w.see3("W in", nw.inp, v3(g(p, "in")), &c);
        w.see3("W out", nw.out, v3(g(p, "out")), &c);
        match &n.geom {
            NodeGeom::End { .. } | NodeGeom::Via { .. } => {
                w.see3("W x", nw.x, v3(g(p, "x")), &c);
                match (nw.normal, opt(p, "normal")) {
                    (Some(a), Some(b)) => w.see3("W normal", a, v3(b), &c),
                    (a, b) => w.exact("W normal present", a.is_some(), b.is_some(), &c),
                }
                if let NodeGeom::Via { .. } = n.geom {
                    w.see1("via bend", nw.bend, f(g(p, "bend")), &c);
                    w.see3("via ui", nw.ui, v3(g(p, "ui")), &c);
                    w.see3("via uo", nw.uo, v3(g(p, "uo")), &c);
                }
            }
            NodeGeom::Wrap { .. } => {
                w.see3("W C", nw.c, v3(g(p, "C")), &c);
                w.see3("W a e1 e2", nw.a, v3(g(p, "a")), &c);
                w.see3("W a e1 e2", nw.e1, v3(g(p, "e1")), &c);
                w.see3("W a e1 e2", nw.e2, v3(g(p, "e2")), &c);
                w.see3("wrap M", nw.m, v3(g(p, "M")), &c);
                w.see1("wrap arc_in", nw.arc_in, f(g(p, "arc_in")), &c);
                w.see1("wrap arc_out", nw.arc_out, f(g(p, "arc_out")), &c);
                w.see1("wrap cap", nw.cap, f(g(p, "cap")), &c);
                w.see1("wrap dth", nw.dth, f(g(p, "dth")), &c);
                w.see1("wrap tin", nw.tin, f(g(p, "tin")), &c);
                w.exact("wrap inside", nw.inside, b(g(p, "inside")), &c);
                w.see(
                    "wrap _ref",
                    &[nw.wref.0, nw.wref.1, nw.wref.2],
                    &vecf(g(p, "_ref")),
                    &c,
                );
            }
            NodeGeom::Drum { .. } => {
                w.see3("W C", nw.c, v3(g(p, "C")), &c);
                w.see3("W a e1 e2", nw.a, v3(g(p, "a")), &c);
                w.see3("W a e1 e2", nw.e1, v3(g(p, "e1")), &c);
                w.see3("W a e1 e2", nw.e2, v3(g(p, "e2")), &c);
                w.see3("drum Xp", nw.xp, v3(g(p, "Xp")), &c);
                w.see3("drum gpsi", nw.gpsi, v3(g(p, "gpsi")), &c);
                w.see1("drum psi", nw.psi, f(g(p, "psi")), &c);
                w.exact("drum inside", nw.inside, b(g(p, "inside")), &c);
            }
        }
    }
    w.see("ell", &cg.ell, &vecf(g(py, "ell")), case);
    let k = cg.ell.len();
    let pg = mat(g(py, "G"));
    let pd = mat(g(py, "dL0"));
    for j in 0..k {
        w.see(
            "G (dl/dq)",
            cg.g_row(j),
            &pg[j],
            &format!("{case} segment {j}"),
        );
        w.see("dL0", cg.dl0_row(j), &pd[j], &format!("{case} segment {j}"));
    }
    w.see("theta", &cg.theta, &vecf(g(py, "theta")), case);
    let ps = arr(g(py, "spans"));
    w.exact("span count", cg.spans.len(), ps.len(), case);
    for (s, p) in cg.spans.iter().zip(ps) {
        let p = arr(p);
        let c = format!("{case} span {}", s.j);
        w.exact(
            "span bodies",
            (s.j, s.body_a, s.body_b),
            (i(&p[0]) as usize, i(&p[1]) as usize, i(&p[3]) as usize),
            &c,
        );
        w.see3("span A", s.a, v3(&p[2]), &c);
        w.see3("span B", s.b, v3(&p[4]), &c);
        w.see3("span u", s.u, v3(&p[5]), &c);
        w.see1("span L", s.len, f(&p[6]), &c);
    }
    let pdr = arr(g(py, "drum"));
    w.exact("drum count", cg.drums.len(), pdr.len(), case);
    for (d, p) in cg.drums.iter().zip(pdr) {
        let p = arr(p);
        let c = format!("{case} drum {}", d.k);
        w.exact(
            "drum k j",
            (d.k, d.j),
            (i(&p[0]) as usize, i(&p[1]) as usize),
            &c,
        );
        w.see("drum dpsi", &d.dpsi, &vecf(&p[2]), &c);
        w.see1("drum wound", d.wound, f(&p[3]), &c);
    }
    let pts: Vec<f64> = cg.pts.iter().flatten().copied().collect();
    w.see("pts", &pts, &flat_rows(&mat(g(py, "pts"))), case);
    let pseg: Vec<i64> = arr(g(py, "pseg")).iter().map(i).collect();
    w.exact(
        "pseg",
        cg.pseg.iter().map(|&x| x as i64).collect::<Vec<_>>(),
        pseg,
        case,
    );
}

#[test]
#[expect(
    clippy::needless_range_loop,
    reason = "the index addresses several parallel arrays at once"
)]
#[expect(
    clippy::too_many_lines,
    reason = "one procedure in the order of the original it ports; split, its parts would pass most of its locals between them"
)]
#[expect(
    clippy::cast_possible_truncation,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
#[expect(
    clippy::cast_sign_loss,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
fn cable_geometry_sequences() {
    let Some(_) = index() else { return };
    let geo = geometry();
    let mut w = Worst::default();
    let mut evals = 0;
    let t0 = std::time::Instant::now();
    for (n, c) in arr(g(&geo, "cables")).iter().enumerate() {
        let src = g(c, "source").as_str().unwrap().to_string();
        let tag = if src == "random" {
            "random".to_string()
        } else {
            "reference".to_string()
        };
        let (fr, names, nq) = frames(g(c, "bodies"));
        let cable = g(c, "cable");
        let nodes: Vec<route::RouteNode> = arr(g(cable, "nodes"))
            .iter()
            .map(|x| node(x, &names))
            .collect();
        let kn = nodes.len();
        let lay = g(c, "lay");
        let eps_w: Vec<(usize, f64)> = arr(g(lay, "eps_w"))
            .iter()
            .map(|e| (i(&arr(e)[0]) as usize, f(&arr(e)[1])))
            .collect();
        let s_lay = vecf(g(lay, "s_lay"));
        let stot = opt(lay, "Stot").map(f);
        let mut refs: Option<Refs> = None;
        let mut warm: Option<Warm> = None;
        for (e, ev) in arr(g(c, "evals")).iter().enumerate() {
            let case = format!("cable {n} ({src}) eval {e}");
            let q = vecf(g(ev, "q"));
            assert_eq!(q.len(), nq);
            let init = b(g(ev, "init"));
            assert_eq!(init, refs.is_none());
            // the inputs the evaluation saw are the oracle's
            if let Some(r) = opt(ev, "refs_in") {
                w.see(
                    &format!("{tag}: refs carried"),
                    &refs_flat(refs.as_ref().unwrap()),
                    &refs_flat(&refs_of(r, kn)),
                    &case,
                );
            }
            let poses: Vec<Pose> = fr.iter().map(|b| b.pose(&q)).collect();
            let cg =
                route::cable_geometry(&nodes, &fr, &poses, nq, refs.as_deref(), warm.as_deref());
            evals += 1;
            let mut ww = Worst::default();
            compare_geometry(&mut ww, &cg, &nodes, g(ev, "out"), &case);
            for (k, v) in ww.rows {
                let key = format!("{tag}: {k}");
                let e = w.rows.entry(key).or_insert((0.0, 0, String::new()));
                e.1 += v.1;
                if v.0 > e.0 {
                    e.0 = v.0;
                    e.2 = v.2;
                }
            }
            w.exact_fail.extend(ww.exact_fail);
            w.see(
                &format!("{tag}: refs out"),
                &refs_flat(&cg.refs),
                &refs_flat(&refs_of(g(ev, "nref"), kn)),
                &case,
            );
            if let Some(t) = opt(ev, "tan") {
                let pt = warm_of(t, kn);
                for k in 0..kn {
                    if let (Some(a), Some(b)) = (cg.warm[k], pt[k]) {
                        w.see(
                            &format!("{tag}: warm"),
                            &[a.0, a.1].concat(),
                            &[b.0, b.1].concat(),
                            &case,
                        );
                    }
                }
            }
            // the material coordinates at the given unknowns
            let s = vecf(g(ev, "s"));
            let kk = kn - 1;
            let wound = |k: usize| cg.drums.iter().find(|d| d.k == k).map(|d| d.wound);
            let ew = |k: usize| {
                eps_w
                    .iter()
                    .find(|(x, _)| *x == k)
                    .map(|(_, e)| *e)
                    .unwrap()
            };
            let sn = route::s_nodes(
                &s,
                wound(0).map(|wd| (wd, ew(0))),
                wound(kk).map(|wd| (wd, ew(kk), stot.unwrap())),
                s_lay[kk],
            );
            w.see(
                &format!("{tag}: s_nodes"),
                &sn,
                &vecf(g(ev, "s_nodes")),
                &case,
            );
            if b(g(ev, "commit")) {
                let r = cg.commit_refs(&nodes);
                w.see(
                    &format!("{tag}: refs committed"),
                    &refs_flat(&r),
                    &refs_flat(&refs_of(g(ev, "committed"), kn)),
                    &case,
                );
                refs = Some(r);
            } else if init {
                refs = Some(cg.refs.clone());
            }
            warm = Some(cg.warm.clone());
        }
    }
    println!("{evals} evaluations in {:.2} s", t0.elapsed().as_secs_f64());
    w.check("cable geometry");
}
