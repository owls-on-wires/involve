//! Rung R.2's second criterion (phase R, 0.2.0): "Jacobians against finite
//! differences".  Every analytic derivative the geometry hands the solver
//! is compared with a central difference of the quantity it differentiates
//! (Richardson-extrapolated over h and h / 2, so the comparison resolves the
//! derivative to ~1e-7 even on a 0.15 mm span):
//!
//! - a body point's velocity column (`Frame::jac_col`, `vel`) against the
//!   point carried by the pose at q +- h;
//! - each segment's row of G = d(ell)/dq against the lengths at q +- h, the
//!   tangent iteration re-run each time with the committed branch;
//! - a drum's d(psi)/dq, and d(wound)/dq = -dL0, likewise; its grad psi
//!   against psi at the neighbour moved along each axis;
//! - the rest lengths' derivatives in q (`rest_length_dq`) and in the node
//!   slides (`rest_length_ds`) against L0 = `diff(s_nodes)`.
//!
//! The states are every evaluation of the oracle's routes - Python's random
//! ones, and every cable of the reference set's T1, T2 and L5 scenes along
//! its reference trajectory - when the oracle is there, and always the
//! test's own random routes (so CI, which has no oracle, still checks every
//! derivative).
//!
//! **Where Python's derivative is not the derivative.**  G and a drum's
//! dpsi take each curved node's tangent point as fixed on its body (a
//! span's `u . (J_b(B) - J_a(A))`; `grad psi . (J_P(P) - J_drum(P))` with P
//! the neighbour's tangent point).  That is exact when the tangent point's
//! own slide does not change the quantity to first order: a wrap whose
//! walk is planar (its arc plus span is stationary in the tangent point:
//! the envelope theorem), and a drum whose neighbouring tangent point
//! slides along the take-off span.  It is not exact around a HELICAL wrap
//! (neighbours at different axial places: the marker splitting its arc is
//! fixed in angle on the body but its axial place moves with the unrolled
//! line through the tangent points), nor for a drum feeding a wrap whose
//! tangent point slides out of the take-off span's line.  There the port
//! still equals Python bit for bit (tests/oracle.rs); what this test asserts
//! is (1) every derivative over every state of the reference set - every
//! T1, T2 and L5 route the ladder runs - and (2) on random routes, every
//! derivative outside those two configurations, plus the sum of a helical
//! wrap's two segments between fixed neighbours (its total length is
//! stationary, so the sum is exact).  The rest is measured and printed as
//! "(approximate)", not asserted: it is Python's model (a finding of rung
//! R.2, 0.2.0, which this paragraph states), and no reference scene
//! reaches it.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]

mod common;

use common::{Rng, arr, b, f, frames, g, geometry, i, index, node, vecf};
use involve_geom::num::{V3, add, scale, sub};
use involve_geom::pose::{Frame, Joint, Pose};
use involve_geom::route::{
    self, Branch, CableGeometry, Circle, NodeGeom, NodeWorld, Refs, RouteNode, Warm,
};

/// The central difference's larger step: m on a slide, rad on a hinge (the
/// Richardson pair is H and H / 2).
const H: f64 = 2e-6;

/// What the Richardson difference resolves here, as a fraction of the
/// derivative's scale: its truncation, O(h^4 f^(5)), is under 1e-7 on the
/// shortest span the routes have (mk2's 0.15 mm via-to-via span: the plain
/// central difference's h^2 term was 7e-6 there at h = 1e-6), and the
/// lengths' own noise over 2h is ~1e-7 (the tangent iteration stops at
/// `TANGENT_TOL` = 1e-13 m, and a drum's take-off span is first order in its
/// neighbouring tangent point).  An analytic derivative that is wrong is
/// wrong by its own size (a missing term, a sign), far over 1e-5.
const FD_TOL: f64 = 1e-5;

struct Fd {
    worst: std::collections::BTreeMap<String, (f64, usize, String, bool)>,
    skipped: Vec<String>,
}

impl Fd {
    fn new() -> Fd {
        Fd {
            worst: std::collections::BTreeMap::new(),
            skipped: Vec::new(),
        }
    }

    /// An analytic derivative `a` against its difference `fd`, at the scale
    /// `s` of the quantity's derivatives (the row's size, at least the
    /// coordinate's own unit: 1 on a slide, the lever arm's 0.1 m on a
    /// hinge); `asserted` false for the approximate class (printed only).
    fn see(&mut self, what: &str, asserted: bool, a: f64, fd: f64, s: f64, case: &str) {
        let what = if asserted {
            what.to_string()
        } else {
            format!("{what} (approximate)")
        };
        let e = (a - fd).abs() / s;
        let e = if e.is_nan() { f64::INFINITY } else { e };
        let row = self
            .worst
            .entry(what)
            .or_insert((0.0, 0, String::new(), asserted));
        row.1 += 1;
        if e > row.0 {
            row.0 = e;
            row.2 = format!("{case}: analytic {a:e} difference {fd:e} scale {s:e}");
        }
    }

    #[expect(
        clippy::neg_cmp_op_on_partial_ord,
        reason = "a negated comparison fails NaN too, as the Python rule (not x > y) does"
    )]
    fn check(&self, title: &str) {
        println!("{title}: worst |analytic - Richardson difference| / scale (limit {FD_TOL:e})");
        println!(
            "  {} states skipped as unwrapped (route_unwrap): {:?}",
            self.skipped.len(),
            &self.skipped[..self.skipped.len().min(4)]
        );
        for (k, (e, n, c, asserted)) in &self.worst {
            println!("  {k:58} {e:10.3e} over {n}");
            if (*asserted && *e > FD_TOL) || std::env::var_os("FD_VERBOSE").is_some() {
                println!("      worst: {c}");
            }
        }
        let bad: Vec<&String> = self
            .worst
            .iter()
            .filter(|(_, (e, _, _, asserted))| *asserted && !(*e <= FD_TOL))
            .map(|(k, _)| k)
            .collect();
        assert!(
            bad.is_empty(),
            "{title}: derivatives off their differences: {bad:?}"
        );
    }
}

/// Richardson's extrapolation of central differences f(h) and f(h / 2):
/// (4 D(h/2) - D(h)) / 3.
fn richardson(d_h: f64, d_h2: f64) -> f64 {
    (4.0 * d_h2 - d_h) / 3.0
}

fn poses(fr: &[Frame], q: &[f64]) -> Vec<Pose> {
    fr.iter().map(|b| b.pose(q)).collect()
}

fn unit_of(fr: &[Frame], i: usize) -> f64 {
    let b = fr.iter().find(|b| b.dof == Some(i)).unwrap();
    if b.joint == Joint::Slide { 1.0 } else { 0.1 }
}

/// Whether wrap node k walks a helix (cap = dth / sf differs from dth).
#[expect(
    clippy::float_cmp,
    reason = "a value read back or computed by the same arithmetic must equal its expectation to the bit"
)]
fn helical(cg: &CableGeometry, nodes: &[RouteNode], k: usize) -> bool {
    matches!(nodes[k].geom, NodeGeom::Wrap { .. }) && cg.w[k].cap != cg.w[k].dth
}

/// The route's lengths, wound lengths and take-off angles at q, the
/// committed branch and the base state's warm start.
fn at(
    fr: &[Frame],
    nodes: &[RouteNode],
    nq: usize,
    q: &[f64],
    refs: &Refs,
    warm: &Warm,
) -> CableGeometry {
    route::cable_geometry(nodes, fr, &poses(fr, q), nq, Some(refs), Some(warm))
}

/// Every derivative at one state of a route (q, the committed branch, the
/// warm start).  `strict`: assert every derivative (the reference set's
/// states); otherwise the approximate class is printed only.
#[allow(
    clippy::too_many_arguments,
    reason = "one state's inputs, each a different array of the oracle"
)]
#[expect(
    clippy::needless_range_loop,
    reason = "the index addresses several parallel arrays, as the Python it ports does"
)]
#[expect(
    clippy::many_single_char_names,
    reason = "a test's quantities, named as in its derivation"
)]
#[expect(
    clippy::too_many_lines,
    reason = "one procedure in the order of the original it ports; split, its parts would pass most of its locals between them"
)]
#[expect(
    clippy::cast_precision_loss,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
fn check_state(
    fd: &mut Fd,
    fr: &[Frame],
    nodes: &[RouteNode],
    nq: usize,
    q: &[f64],
    refs: &Refs,
    warm: &Warm,
    eps_w: &[(usize, f64)],
    tag: &str,
    strict: bool,
    case: &str,
) {
    let base = at(fr, nodes, nq, q, refs, warm);
    let k = base.ell.len();
    // a node pinned at its circle or a wrap gone negative: the route is
    // unwrapped (route_unwrap's fault: T1's fault scene draws a cord over a
    // post's top on purpose) and the tangent's derivative singular there;
    // not a state to differentiate, and counted as skipped
    let unwrapped = base.w.iter().any(|w| w.inside)
        || nodes
            .iter()
            .zip(&base.w)
            .any(|(n, w)| matches!(n.geom, NodeGeom::Wrap { .. }) && w.dth <= 1e-6);
    if unwrapped {
        fd.skipped.push(case.to_string());
        return;
    }
    // the approximate class: segments beside a helical wrap, and a drum
    // whose free neighbour is a wrap (its take-off follows that wrap's
    // tangent point), with the drum's segment
    let mut approx_seg = vec![false; k];
    for kk in 0..nodes.len() {
        if helical(&base, nodes, kk) {
            approx_seg[kk - 1] = true;
            approx_seg[kk] = true;
        }
    }
    let drum_by_wrap = |kd: usize| {
        matches!(
            nodes[if kd == 0 { 1 } else { k - 1 }].geom,
            NodeGeom::Wrap { .. }
        )
    };
    for d in &base.drums {
        if drum_by_wrap(d.k) {
            approx_seg[d.j] = true;
        }
    }
    let fixed = |n: usize| matches!(nodes[n].geom, NodeGeom::End { .. } | NodeGeom::Via { .. });
    let inner: Vec<f64> = (1..k).map(|x| 0.01 * x as f64 + 0.003).collect();
    let l0 = |g: &CableGeometry| {
        let wound = |kn: usize| g.drums.iter().find(|d| d.k == kn).map(|d| d.wound);
        let ew = |kn: usize| {
            eps_w
                .iter()
                .find(|(x, _)| *x == kn)
                .map_or(0.0, |(_, e)| *e)
        };
        route::rest_lengths(&route::s_nodes(
            &inner,
            wound(0).map(|w| (w, ew(0))),
            wound(k).map(|w| (w, ew(k), 1.5)),
            0.9,
        ))
    };
    let dq = route::rest_length_dq(&base, eps_w);
    for i in 0..nq {
        // the four evaluations of the Richardson pair
        let mut g4 = Vec::with_capacity(4);
        for step in [H, -H, H / 2.0, -H / 2.0] {
            let mut qq = q.to_vec();
            qq[i] += step;
            g4.push(at(fr, nodes, nq, &qq, refs, &base.warm));
        }
        let diff = |f: &dyn Fn(&CableGeometry) -> f64| {
            richardson(
                (f(&g4[0]) - f(&g4[1])) / (2.0 * H),
                (f(&g4[2]) - f(&g4[3])) / H,
            )
        };
        let u = unit_of(fr, i);
        for j in 0..k {
            let d = diff(&|g: &CableGeometry| g.ell[j]);
            let s = base.g_row(j).iter().fold(u, |m, x| m.max(x.abs()));
            fd.see(
                &format!("{tag}: G = d(ell)/dq"),
                strict || !approx_seg[j],
                base.g_row(j)[i],
                d,
                s,
                &format!("{case} dof {i} segment {j}"),
            );
        }
        // over each helical wrap, the sum of its two segments: its total
        // length is stationary in its tangent points
        for kk in 0..nodes.len() {
            if helical(&base, nodes, kk) {
                let a = base.g_row(kk - 1)[i] + base.g_row(kk)[i];
                let d = diff(&|g: &CableGeometry| g.ell[kk - 1] + g.ell[kk]);
                let exact = fixed(kk - 1) && fixed(kk + 1);
                fd.see(
                    &format!("{tag}: G summed over a helical wrap"),
                    strict || exact,
                    a,
                    d,
                    u.max(a.abs()),
                    &format!("{case} dof {i} wrap {kk}"),
                );
            }
        }
        for (n, d) in base.drums.iter().enumerate() {
            let exact = strict || !drum_by_wrap(d.k);
            let s = d.dpsi.iter().fold(u / 0.01, |m, x| m.max(x.abs()));
            let dp = diff(&|g: &CableGeometry| g.w[d.k].psi);
            fd.see(
                &format!("{tag}: drum dpsi/dq"),
                exact,
                d.dpsi[i],
                dp,
                s,
                &format!("{case} dof {i}"),
            );
            let dw = diff(&|g: &CableGeometry| g.drums[n].wound);
            let row = base.dl0_row(d.j);
            let s = row.iter().fold(u, |m, x| m.max(x.abs()));
            fd.see(
                &format!("{tag}: drum dL0 = -d(wound)/dq"),
                exact,
                -row[i],
                dw,
                s,
                &format!("{case} dof {i}"),
            );
        }
        // rest lengths: the drum ends' material coordinates move with q
        for j in 0..k {
            let d = diff(&|g: &CableGeometry| l0(g)[j]);
            let s = (0..nq).fold(u, |m, c| m.max(dq[j * nq + c].abs()));
            fd.see(
                &format!("{tag}: rest length dL0/dq"),
                strict || !approx_seg[j],
                dq[j * nq + i],
                d,
                s,
                case,
            );
        }
    }
    // the rest lengths in the node slides (linear: exact to rounding)
    for i in 0..inner.len() {
        let (mut sp, mut sm) = (inner.clone(), inner.clone());
        sp[i] += H;
        sm[i] -= H;
        let lp = route::rest_lengths(&route::s_nodes(&sp, None, None, 0.9));
        let lm = route::rest_lengths(&route::s_nodes(&sm, None, None, 0.9));
        for j in 0..k {
            fd.see(
                &format!("{tag}: rest length dL0/ds"),
                true,
                route::rest_length_ds(j, i),
                (lp[j] - lm[j]) / (2.0 * H),
                1.0,
                case,
            );
        }
    }
    // grad psi in the neighbour's position
    for (n, d) in base.drums.iter().enumerate() {
        let nw = &base.w[d.k];
        let NodeGeom::Drum { circle, winding } = &nodes[d.k].geom else {
            unreachable!()
        };
        let p0 = if d.k == 0 {
            base.w[1].inp
        } else {
            base.w[k - 1].out
        };
        let psi_at = |p: V3| {
            let mut w = NodeWorld {
                c: nw.c,
                a: nw.a,
                e1: nw.e1,
                e2: nw.e2,
                ..Default::default()
            };
            let mut r = Some(Branch::Drum(nw.psi));
            route::drum(circle.r, winding, &mut w, p, &mut r, false);
            w.psi
        };
        let s = nw
            .gpsi
            .iter()
            .fold(1.0 / circle.r, |m: f64, x| m.max(x.abs()));
        let h = 1e-2 * H;
        for ax in 0..3 {
            let mut e = [0.0; 3];
            e[ax] = h;
            let e2 = scale(0.5, e);
            let dd = richardson(
                (psi_at(add(p0, e)) - psi_at(sub(p0, e))) / (2.0 * h),
                (psi_at(add(p0, e2)) - psi_at(sub(p0, e2))) / h,
            );
            fd.see(
                &format!("{tag}: drum grad psi"),
                true,
                nw.gpsi[ax],
                dd,
                s,
                &format!("{case} drum {n} axis {ax}"),
            );
        }
    }
}

/// Every body's point velocity column against its pose at q +- h.
#[expect(
    clippy::many_single_char_names,
    reason = "a test's quantities, named as in its derivation"
)]
fn check_points(fd: &mut Fd, fr: &[Frame], q: &[f64], rng: &mut Rng, tag: &str) {
    for b in fr {
        let Some(i) = b.dof else { continue };
        let ps = b.pose(q);
        let x = [
            rng.range(-0.1, 0.1),
            rng.range(-0.1, 0.1),
            rng.range(-0.1, 0.1),
        ];
        // the body point now at x, in the body frame
        let local = involve_geom::num::matvec(&involve_geom::num::transpose(&ps.r), sub(x, ps.p));
        let (mut qp, mut qm) = (q.to_vec(), q.to_vec());
        qp[i] += H;
        qm[i] -= H;
        let fdv = scale(
            1.0 / (2.0 * H),
            sub(b.pose(&qp).point(local), b.pose(&qm).point(local)),
        );
        let col = b.jac_col(x);
        for ax in 0..3 {
            fd.see(
                &format!("{tag}: point velocity column"),
                true,
                col[ax],
                fdv[ax],
                1.0,
                "point",
            );
        }
        let u = rng.unit();
        let v = fdv[0] * u[0] + fdv[1] * u[1] + fdv[2] * u[2];
        fd.see(
            &format!("{tag}: point velocity along u"),
            true,
            b.vel(x, u),
            v,
            1.0,
            "vel",
        );
    }
}

#[test]
#[expect(
    clippy::cast_possible_truncation,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
#[expect(
    clippy::cast_sign_loss,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
fn oracle_routes() {
    let Some(_) = index() else { return };
    let geo = geometry();
    let mut fd = Fd::new();
    let mut rng = Rng(7);
    let t0 = std::time::Instant::now();
    let mut states = 0;
    for (n, c) in arr(g(&geo, "cables")).iter().enumerate() {
        let src = g(c, "source").as_str().unwrap();
        let tag = if src == "random" {
            "random"
        } else {
            "reference"
        };
        let (fr, names, nq) = frames(g(c, "bodies"));
        let nodes: Vec<RouteNode> = arr(g(g(c, "cable"), "nodes"))
            .iter()
            .map(|x| node(x, &names))
            .collect();
        let eps_w: Vec<(usize, f64)> = arr(g(g(c, "lay"), "eps_w"))
            .iter()
            .map(|e| (i(&arr(e)[0]) as usize, f(&arr(e)[1])))
            .collect();
        let mut refs: Option<Refs> = None;
        let mut warm: Option<Warm> = None;
        for (e, ev) in arr(g(c, "evals")).iter().enumerate() {
            let q = vecf(g(ev, "q"));
            let cg = route::cable_geometry(
                &nodes,
                &fr,
                &poses(&fr, &q),
                nq,
                refs.as_deref(),
                warm.as_deref(),
            );
            if b(g(ev, "commit")) {
                refs = Some(cg.commit_refs(&nodes));
            } else if refs.is_none() {
                refs = Some(cg.refs.clone());
            }
            warm = Some(cg.warm.clone());
            if e > 0 {
                check_state(
                    &mut fd,
                    &fr,
                    &nodes,
                    nq,
                    &q,
                    refs.as_ref().unwrap(),
                    warm.as_ref().unwrap(),
                    &eps_w,
                    tag,
                    tag == "reference",
                    &format!("cable {n} ({src}) eval {e}"),
                );
                states += 1;
            }
        }
        if n % 10 == 0 {
            check_points(
                &mut fd,
                &fr,
                &vecf(g(&arr(g(c, "evals"))[0], "q")),
                &mut rng,
                tag,
            );
        }
    }
    println!("{states} states in {:.2} s", t0.elapsed().as_secs_f64());
    fd.check("oracle routes");
}

/// A random route of the test's own, laid out in the world (a walk of 8 -
/// 60 mm steps, wraps and drums with their neighbours outside their
/// circles) and written in its bodies' frames at q0.
#[expect(
    clippy::too_many_lines,
    reason = "one procedure in the order of the original it ports; split, its parts would pass most of its locals between them"
)]
#[expect(
    clippy::cast_possible_truncation,
    reason = "a test's counts, indices and rounded values, well inside each type's range"
)]
fn random_route(rng: &mut Rng) -> (Vec<Frame>, Vec<RouteNode>, usize, Vec<f64>) {
    let nb = 2 + (rng.next() % 4) as usize;
    let mut fr =
        vec![Frame::new(Joint::Fixed, [0.0; 3], [0.0, 0.0, 0.0, 1.0], None, None).unwrap()];
    let mut nq = 0;
    for _ in 1..nb {
        let r = rng.unif();
        let joint = if r < 0.25 {
            Joint::Fixed
        } else if r < 0.6 {
            Joint::Slide
        } else {
            Joint::Hinge
        };
        let qv = [rng.normal(), rng.normal(), rng.normal(), rng.normal()];
        let dof = if joint == Joint::Fixed {
            None
        } else {
            Some(nq)
        };
        if dof.is_some() {
            nq += 1;
        }
        let pos = [
            rng.range(-0.1, 0.1),
            rng.range(-0.1, 0.1),
            rng.range(-0.1, 0.1),
        ];
        fr.push(Frame::new(joint, pos, qv, Some(rng.unit()), dof).unwrap());
    }
    let q0: Vec<f64> = fr
        .iter()
        .filter_map(|b| {
            b.dof.map(|_| {
                if b.joint == Joint::Slide {
                    rng.range(-1e-3, 1e-3)
                } else {
                    rng.range(-0.1, 0.1)
                }
            })
        })
        .collect();
    let ps = poses(&fr, &q0);
    let k = 1 + (rng.next() % 5) as usize;
    let mut pts = vec![[
        rng.range(-0.05, 0.05),
        rng.range(-0.05, 0.05),
        rng.range(-0.05, 0.05),
    ]];
    for _ in 0..k {
        let last = *pts.last().unwrap();
        pts.push(add(last, scale(rng.range(0.008, 0.06), rng.unit())));
    }
    let local = |b: usize, x: V3| {
        let p = &ps[b];
        involve_geom::num::matvec(&involve_geom::num::transpose(&p.r), sub(x, p.p))
    };
    let ldir =
        |b: usize, v: V3| involve_geom::num::matvec(&involve_geom::num::transpose(&ps[b].r), v);
    let mut nodes = Vec::new();
    for (kk, &x) in pts.iter().enumerate() {
        let body = (rng.next() % nb as u64) as usize;
        let end = kk == 0 || kk == k;
        let curved = if end {
            rng.unif() < 0.25
                && !(kk == k
                    && nodes
                        .iter()
                        .any(|n: &RouteNode| matches!(n.geom, NodeGeom::Drum { .. }))
                    && k == 1)
        } else {
            rng.unif() < 0.5
        };
        if !curved {
            let p = local(body, x);
            nodes.push(RouteNode {
                body,
                geom: if end {
                    NodeGeom::End { p, normal: None }
                } else {
                    NodeGeom::Via {
                        p,
                        normal: None,
                        turns: 0,
                    }
                },
            });
            continue;
        }
        let nbrs: Vec<V3> = [kk.wrapping_sub(1), kk + 1]
            .iter()
            .filter(|&&j| j <= k)
            .map(|&j| pts[j])
            .collect();
        let ax = rng.unit();
        let dmin = nbrs
            .iter()
            .map(|p| {
                let d = sub(*p, x);
                let a = d[0] * ax[0] + d[1] * ax[1] + d[2] * ax[2];
                involve_geom::num::norm(sub(d, scale(a, ax)))
            })
            .fold(f64::INFINITY, f64::min);
        let r = (10f64.powf(rng.range(-3.3, -1.9))).min(dmin / rng.range(1.3, 4.0));
        let circle = Circle::new(local(body, x), ldir(body, ax), None, r).unwrap();
        let geom = if end {
            let pitch = if rng.unif() < 0.5 {
                0.0
            } else {
                rng.range(-1.2e-3, 1.2e-3)
            };
            NodeGeom::Drum {
                circle,
                winding: route::winding(
                    r,
                    pitch,
                    rng.range(-4.0, 4.0),
                    rng.range(-3e-3, 3e-3),
                    rng.range(0.0, 80.0),
                ),
            }
        } else {
            NodeGeom::Wrap {
                circle,
                turns: i64::from(rng.unif() < 0.2),
            }
        };
        nodes.push(RouteNode { body, geom });
    }
    (fr, nodes, nq, q0)
}

#[test]
fn own_random_routes() {
    let mut fd = Fd::new();
    let mut rng = Rng(20_261_110);
    let mut states = 0;
    for n in 0..1500 {
        let (fr, nodes, nq, q0) = random_route(&mut rng);
        let lay = route::cable_geometry(&nodes, &fr, &poses(&fr, &q0), nq, None, None);
        let refs = lay.commit_refs(&nodes);
        let q: Vec<f64> = q0
            .iter()
            .zip(fr.iter().filter(|b| b.dof.is_some()))
            .map(|(x, b)| {
                x + if b.joint == Joint::Slide {
                    rng.range(-2e-4, 2e-4)
                } else {
                    rng.range(-0.02, 0.02)
                }
            })
            .collect();
        let eps_w = vec![(0usize, 1.5e-3), (nodes.len() - 1, 2.5e-3)];
        check_state(
            &mut fd,
            &fr,
            &nodes,
            nq,
            &q,
            &refs,
            &lay.warm,
            &eps_w,
            "own",
            false,
            &format!("route {n}"),
        );
        check_points(&mut fd, &fr, &q, &mut rng, "own");
        states += 1;
    }
    println!("{states} states");
    fd.check("own random routes");
}

// -- the twisted segment (rung J.3, 1.9.0) ------------------------------------------------------

/// A twisted segment's three bodies, its surface and its lay, built in a
/// frame the test turns by `mv` and shifts by `dx` (the "moved" pose):
/// node A on a hinge about the twist's axis u, node B on a hinge about u
/// carried by a slide along an oblique v (serial joints: B's tie point
/// moves along u by the slide, turns about u by its own hinge), the tie
/// points and the surface's point off the axis in their bodies' frames,
/// each body at its own rotation.  The axes are made from the rotation, so
/// they stay parallel to the bit the way a scene's are.
struct TwistRig {
    tree: involve_geom::chain::Tree,
    tw: involve_geom::twist::Twist,
    surface: involve_geom::twist::Cylinder,
}

fn twist_rig(n0: f64, mv: &involve_geom::M3, dx: V3, q_lay: &[f64]) -> TwistRig {
    use involve_geom::num::{matmul, matvec, transpose};
    use involve_geom::pose::rot;
    let carry = |p: V3| add(matvec(mv, p), dx);
    let u0 = [0.36, -0.48, 0.8]; // unit: 0.36^2 + 0.48^2 + 0.8^2 = 1
    let u = matvec(mv, u0);
    let r_a = matmul(mv, &rot([0.0, 0.6, 0.8], 0.7));
    let r_s = matmul(mv, &rot([1.0, 0.0, 0.0], -0.4));
    let r_b = matmul(mv, &rot([0.8, 0.0, -0.6], 1.9));
    let frames = vec![
        Frame {
            joint: Joint::Hinge,
            dof: Some(0),
            r0: r_a,
            p0: carry([0.01, -0.02, 0.005]),
            axis: u,
            coords: 0..1,
            point: carry([0.01, -0.02, 0.005]),
            axis_b: [0.0; 3],
        },
        Frame {
            joint: Joint::Slide,
            dof: Some(1),
            r0: r_s,
            p0: carry([0.03, 0.01, 0.2]),
            axis: matvec(mv, [0.6, 0.0, 0.8]),
            coords: 1..2,
            point: carry([0.03, 0.01, 0.2]),
            axis_b: [0.0; 3],
        },
        Frame {
            joint: Joint::Hinge,
            dof: Some(2),
            r0: r_b,
            p0: carry([0.025, 0.012, 0.21]),
            axis: u,
            coords: 2..3,
            point: carry([0.025, 0.012, 0.21]),
            axis_b: [0.0; 3],
        },
    ];
    let tree = involve_geom::chain::Tree::new(frames, vec![None, None, Some(1)]).unwrap();
    // the surface's axis and point in A's body frame (R_A^T u: the world's u)
    let surface = involve_geom::twist::Cylinder::new(
        [0.004, 0.001, -0.002],
        matvec(&transpose(&r_a), u),
        0.0137,
    )
    .unwrap();
    let shares = [0, 2].map(|b| involve_geom::twist::shares(&tree, b, u).unwrap());
    let mut tw = involve_geom::twist::Twist {
        theta0: 2.0 * std::f64::consts::PI * n0,
        bodies: [0, 2],
        points: [[0.0137, 0.0, 0.003], [-0.002, 0.0137, 0.001]],
        shares,
        lay: 0.0,
    };
    tw.set_lay(q_lay);
    TwistRig { tree, tw, surface }
}

/// The segment with node A's body at `qa` and node B's at `qb`.
fn twist_at(rig: &TwistRig, qa: &[f64], qb: &[f64]) -> involve_geom::twist::TwistEval {
    let (ja, jb) = (rig.tree.at(qa), rig.tree.at(qb));
    let (ka, kb) = (rig.tree.kin(&ja), rig.tree.kin(&jb));
    let [a, b] = rig.tw.bodies;
    rig.tw.eval(
        &rig.surface,
        [&ka, &kb],
        [&ja.poses[a], &jb.poses[b]],
        [qa, qb],
        3,
    )
}

/// Rung J.3's pass line: dP/dq of a twisted segment, node by node, against
/// the Richardson difference of P with only that node's coordinates moved
/// (the other node's held where they were), at an untwisted lay (n0 = 0),
/// a mid one (1.5 turns) and the sheath's many turns (10.8), each at a
/// lay away from q = 0 ("since the lay") and at coordinates off it, and
/// each again with the whole rig turned and shifted ("moved"), whose
/// blocks must be the unmoved ones: P and its derivative in q do not
/// depend on where the world is.  The scale is the block's own size or 1
/// on a slide, 0.1 m on a hinge (`unit_of`'s), at `FD_TOL`.
#[test]
fn a_twisted_segments_dp_dq_holds_node_by_node_untwisted_mid_and_many_turns_moved() {
    use involve_geom::pose::rot;
    let mut fd = Fd::new();
    let q_lay = [0.3, -0.01, -1.1];
    let q = [0.3 + 2.7, -0.01 + 0.035, -1.1 - 0.9];
    let unit = [0.1, 1.0, 0.1];
    let moved = [
        (rot([0.0, 0.0, 1.0], 0.0), [0.0; 3], "as built"),
        (rot([0.48, 0.6, 0.64], 2.3), [0.4, -1.3, 2.2], "moved"),
    ];
    for n0 in [0.0, 1.5, 10.8] {
        let base = twist_at(&twist_rig(n0, &moved[0].0, moved[0].1, &q_lay), &q, &q);
        for (mv, dx, tag) in &moved {
            let rig = twist_rig(n0, mv, *dx, &q_lay);
            let ev = twist_at(&rig, &q, &q);
            let case = format!("n0 {n0} {tag}");
            fd.see(
                "P against the unmoved rig's",
                true,
                ev.len,
                base.len,
                base.len,
                &case,
            );
            for k in 0..2 {
                for i in 0..3 {
                    let at = |h: f64| {
                        let mut qk = q;
                        qk[i] += h;
                        let (qa, qb) = if k == 0 { (&qk, &q) } else { (&q, &qk) };
                        twist_at(&rig, qa, qb).len
                    };
                    let d = |h: f64| (at(h) - at(-h)) / (2.0 * h);
                    let fdv = richardson(d(H), d(H / 2.0));
                    let a = ev.blocks[k][i];
                    let s = ev.blocks[k]
                        .iter()
                        .fold(unit[i], |m: f64, x| m.max(x.abs()));
                    let what = format!("node {k}'s block of dP/dq");
                    fd.see(&what, true, a, fdv, s, &format!("{case} q{i}"));
                    fd.see(
                        &format!("{what} against the unmoved rig's"),
                        true,
                        a,
                        base.blocks[k][i],
                        s,
                        &format!("{case} q{i}"),
                    );
                }
            }
            // the lay: at q_lay the angle is the laid turns, 2 pi n0, whatever q_lay is
            let lay = twist_at(&rig, &q_lay, &q_lay);
            fd.see(
                "theta at the lay against 2 pi n0",
                true,
                lay.theta,
                2.0 * std::f64::consts::PI * n0,
                1.0,
                &case,
            );
        }
    }
    fd.check("the twisted segment's dP/dq per node");
}

/// The owner's ruling 1 (2026-11-25): a hinge on a twisted segment's chain
/// about another axis is refused, the hinge's body named (its index here,
/// the model's message its name: `crates/tendon`'s test) with the angle
/// it is off; one off by the rounding a scene's 7 digits carry is not.
#[test]
fn a_hinge_about_another_axis_is_refused_and_one_parallel_to_the_bit_is_not() {
    let hinge = |axis: V3| Frame {
        joint: Joint::Hinge,
        dof: Some(0),
        r0: involve_geom::pose::rot([0.0, 0.0, 1.0], 0.0),
        p0: [0.0; 3],
        axis,
        coords: 0..1,
        point: [0.0; 3],
        axis_b: [0.0; 3],
    };
    let tree = |axis: V3| involve_geom::chain::Tree::flat(vec![hinge(axis)]);
    let u = [0.0, 0.0, 1.0];
    let off = |a: f64| [a.sin(), 0.0, a.cos()];
    let Err((0, ang)) = involve_geom::twist::shares(&tree(off(1e-3)), 0, u) else {
        panic!("a hinge 1e-3 rad off is refused");
    };
    assert!((ang - 1e-3).abs() <= 1e-15, "{ang}");
    assert_eq!(
        involve_geom::twist::shares(&tree(off(1e-12)), 0, u),
        Ok(vec![(0, (1e-12f64).cos())])
    );
    assert_eq!(
        involve_geom::twist::shares(&tree(scale(-1.0, u)), 0, u),
        Ok(vec![(0, -1.0)])
    );
}

/// Rung J.3, attempt 3 (the verifier's defect 1): the parallel tolerance is
/// the scene's precision.  A ring tilted by a quaternion, its hinge's axis
/// and its twist's axis each written to 7 decimals (the verifier's
/// `tilt.json`: 30 degrees about x, `[0.2588190, 0, 0, 0.9659258]`, the
/// hinge `[0, -0.5, 0.8660254]`, the twist `[0, 0, 1]` in the ring's frame),
/// and a sweep of such rings tilted every way: the two axes, built as the
/// model builds them (the twist's turned by the rounded quaternion), are
/// never further apart than `TWIST_PARALLEL`'s derivation says (5.7e-7
/// rad), which is under it, and the hinge runs.
#[test]
fn the_parallel_tolerance_holds_a_scenes_seven_digits() {
    use involve_geom::pose::quat_mat;
    use involve_geom::twist::{TWIST_PARALLEL, off_axis};
    let r7 = |x: f64| (x * 1e7).round() / 1e7;
    let tilt = off_axis(
        [0.0, -0.5, 0.866_025_4],
        involve_geom::num::matvec(
            &quat_mat([0.258_819_0, 0.0, 0.0, 0.965_925_8]),
            [0.0, 0.0, 1.0],
        ),
    );
    assert!(tilt > 0.0 && tilt <= TWIST_PARALLEL, "{tilt}");
    // the derivation's bound: 5e-8 a component, a quaternion's 4 doubled,
    // an axis's 3, two such axes
    let half_digit = 0.5e-7;
    let bound = 2.0 * (2.0 * 4f64.sqrt() * half_digit + 3f64.sqrt() * half_digit);
    assert!(bound <= TWIST_PARALLEL, "{bound}");
    let mut worst = tilt;
    let steps = 24;
    for i in 0..steps {
        for j in 0..steps {
            for k in 1..steps {
                // a rotation by angle k/n pi about the axis (polar i, azimuth j)
                let (th, ph) = (
                    std::f64::consts::PI * f64::from(i) / f64::from(steps),
                    std::f64::consts::TAU * f64::from(j) / f64::from(steps),
                );
                let ax = [th.sin() * ph.cos(), th.sin() * ph.sin(), th.cos()];
                let ang0 = std::f64::consts::PI * f64::from(k) / f64::from(steps);
                let (sn, cs) = (0.5 * ang0).sin_cos();
                let quat = [sn * ax[0], sn * ax[1], sn * ax[2], cs];
                // the twist's axis in the ring's frame, and the hinge's in
                // the world it makes: both as a maker writes them
                let t = [ax[2], ax[0], ax[1]];
                let h = involve_geom::num::matvec(&quat_mat(quat), t);
                let ang = off_axis(
                    h.map(r7),
                    involve_geom::num::matvec(&quat_mat(quat.map(r7)), t.map(r7)),
                );
                worst = worst.max(ang);
            }
        }
    }
    assert!(worst <= bound, "{worst} over the derivation's {bound}");
}
