//! `cord_clearance`: every straight span of every route against every
//! body's mesh, at rest and at each pose of the stroke (1.0.0's V.7
//! scope, class 1).
//!
//! A span is taken into each body's own frame by the body's pose (`(P -
//! p) R`, as `route_through_body` takes it) and compared with the mesh
//! exactly, face by face: the distance from a straight line to a triangle
//! is convex along the line, so the stretch of the span within a threshold
//! of one face is one interval, found from the segment-triangle minimum and
//! two bisections; the stretch within the threshold of the part is the
//! union of those intervals.  The stretch inside the part comes from the
//! span's crossings with the mesh and its start's side, by parity, as
//! `route_through_body` finds it.  Their union, split into runs, is what
//! the rule judges:
//!
//! - the run at a span's own end on the body it starts or ends on is the
//!   node's contact by design (the hole it leaves, the pin it wraps, the
//!   knot) and is excepted, as `route_through_body` excepts the stretch
//!   inside that reaches the node - but not a stretch inside that does not
//!   reach it (a span between two nodes on one part that dips into it is
//!   inside the part however near its ends sit to the surface);
//! - any other run is a finding: REFUSE when the cord touches the part (its
//!   centre line nearer than its radius r) or runs inside it, WARN when it
//!   passes within r + [`CORD_CLEARANCE`].
//!
//! **A cord touching nothing** (rung AN.13, 2.0.0's item 5): a NOTED row
//! (`crate::Finding::note`), `<cord>/touches nothing` ([`TOUCHES_NOTHING`]),
//! for a cord every node of which is on a fixed body and, at rest, outside
//! every body's mesh by more than the touch tolerance (a wrap's or a drum's
//! node judged at its centre, the point the scene gives).  Such a cord pulls
//! nothing (no end of it can move) and is drawn in space: the old stay a
//! scene of the particle solver's needed, if a migrated scene kept one
//! (`involve migrate` drops one whose nodes are all on fixed bodies and
//! says so).  A note and not a WARN: the run is not wrong.  A body with no
//! mesh is not a part the cord can touch, so in a scene of no mesh every
//! cord on fixed bodies alone is noted.
//!
//! Distances in metres; a mesh is in its body's frame, positive outside.

use std::collections::HashSet;

use involve_geom::consts::{ROUTE_CLEARANCE_RADII, ROUTE_REACH};
use involve_geom::mesh::{MeshQuery, closest_on_triangle, segment_triangle};
use involve_geom::num::{V3, add, dot, norm, np_round15, rowmat, scale, sub};

use involve_scene::{Kind, Scene};

use crate::stroke::Stroke;
use crate::{Class, Finding, Findings, Level, at_mm, mm};

/// The NOTED row's reason for a cord touching nothing (module doc; rung
/// AN.13).
pub const TOUCHES_NOTHING: &str = "every node is on a fixed body and outside every mesh: the \
                                   cord pulls nothing and touches no part";

/// The cords touching nothing (module doc; rung AN.13): a NOTED row each,
/// judged at rest (the stroke's first pose; nothing of such a cord moves).
pub fn touching_nothing(
    scene: &Scene,
    st: &Stroke,
    meshes: &[Option<MeshQuery>],
    tol: f64,
    found: &mut Findings,
) {
    let md = &st.model;
    let (Some(t), Some(rest)) = (&scene.tendons, st.poses.first()) else {
        return;
    };
    let index = |name: &str| md.bodies.iter().position(|b| b.name == name);
    for c in &t.cables {
        let mut on: Vec<usize> = Vec::with_capacity(c.nodes.len());
        for n in &c.nodes {
            match index(&n.body) {
                Some(b) if md.bodies[b].kind == Kind::Fixed => on.push(b),
                _ => break,
            }
        }
        if c.nodes.is_empty() || on.len() != c.nodes.len() {
            continue;
        }
        let touches = c.nodes.iter().zip(&on).any(|(n, &b)| {
            let Some(pb) = rest.poses.get(b) else {
                return true;
            };
            let x = pb.point(n.point);
            meshes.iter().zip(&rest.poses).any(|(mq, pj)| {
                mq.as_ref().is_some_and(|mq| {
                    let sd = mq.nearest(rowmat(sub(x, pj.p), &pj.r), f64::INFINITY).sd;
                    sd.is_finite() && sd <= tol
                })
            })
        });
        if !touches {
            found.add(
                Finding::new(
                    Level::Warn,
                    Class::CordClearance,
                    format!("{}/touches nothing", c.name),
                    TOUCHES_NOTHING.into(),
                )
                .cable(&c.name)
                .adjust("remove the cord, or end it on the part it is meant to hold or wrap".into())
                .note(),
            );
        }
    }
}

/// The clearance a cord needs beyond its own radius (m): a printed part
/// is within about 0.1 mm of its model (resin and FDM alike), so a cord
/// nearer than that to the model may rub the real part; the meshes' own
/// facet sag (at most 9 um in the reference set) is well inside it.
pub const CORD_CLEARANCE: f64 = 1e-4;

/// How far inside the cord's radius a centre line must pass before it is
/// judged touching, when the scene declares no `mesh_deflection` (m): a
/// micrometre.  A mesh's facets sit within its deflection of the true
/// surface, so a cord laid tangent to a part (its centre exactly its radius
/// from the surface, as an exporter lays a cord along a wall) reads a
/// rounding either side of its radius; nearer than the radius by more than
/// the mesh's own accuracy, it touches.
pub const TOUCH_TOL: f64 = 1e-6;

/// Bisection steps for an interval's end: 2^-48 of a span, far below a
/// micrometre on any span a validated scene can hold.
pub const BISECT: usize = 48;

/// Two intervals closer than this fraction of the span are one run.
pub const JOIN: f64 = 1e-12;

/// One face's stretch within the threshold: [t0, t1] along the span, its
/// least distance and where.
#[derive(Clone, Copy, Debug)]
struct Near {
    t0: f64,
    t1: f64,
    d: f64,
    ts: f64,
}

/// The least distance between segments p0 p1 and q0 q1, and the parameter
/// on the first where it is (Ericson 5.1.9, clamped).
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the method it implements (Ericson's names)"
)]
fn seg_seg(p0: V3, p1: V3, q0: V3, q1: V3) -> (f64, f64) {
    let d1 = sub(p1, p0);
    let d2 = sub(q1, q0);
    let r = sub(p0, q0);
    let a = dot(d1, d1);
    let e = dot(d2, d2);
    let f = dot(d2, r);
    let (s, t);
    if a <= f64::MIN_POSITIVE && e <= f64::MIN_POSITIVE {
        return (norm(r), 0.0);
    }
    if a <= f64::MIN_POSITIVE {
        s = 0.0;
        t = (f / e).clamp(0.0, 1.0);
    } else {
        let c = dot(d1, r);
        if e <= f64::MIN_POSITIVE {
            t = 0.0;
            s = (-c / a).clamp(0.0, 1.0);
        } else {
            let b = dot(d1, d2);
            let den = a * e - b * b;
            let mut ss = if den > 0.0 {
                ((b * f - c * e) / den).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let mut tt = (b * ss + f) / e;
            if tt < 0.0 {
                tt = 0.0;
                ss = (-c / a).clamp(0.0, 1.0);
            } else if tt > 1.0 {
                tt = 1.0;
                ss = ((b - c) / a).clamp(0.0, 1.0);
            }
            s = ss;
            t = tt;
        }
    }
    let c1 = add(p0, scale(s, d1));
    let c2 = add(q0, scale(t, d2));
    (norm(sub(c1, c2)), s)
}

/// The distance from point p to triangle tri.
fn point_tri(p: V3, tri: &[V3; 3]) -> f64 {
    let (c, _) = closest_on_triangle(p, tri[0], tri[1], tri[2]);
    norm(sub(p, c))
}

/// The least distance from segment a b to triangle tri, and the parameter
/// along the segment where it is.
fn seg_tri(a: V3, b: V3, tri: &[V3; 3]) -> (f64, f64) {
    let d = sub(b, a);
    if let Some(t) = segment_triangle(a, d, tri, 1e-12) {
        return (0.0, t);
    }
    let mut best = (point_tri(a, tri), 0.0);
    let pb = point_tri(b, tri);
    if pb < best.0 {
        best = (pb, 1.0);
    }
    for (u, v) in [(0, 1), (0, 2), (1, 2)] {
        let (dd, s) = seg_seg(a, b, tri[u], tri[v]);
        if dd < best.0 {
            best = (dd, s);
        }
    }
    best
}

/// The stretch of segment a b within `thr` of triangle tri, if any.
fn near_face(a: V3, b: V3, tri: &[V3; 3], thr: f64) -> Option<Near> {
    let (dmin, ts) = seg_tri(a, b, tri);
    if dmin.is_nan() || dmin >= thr {
        return None;
    }
    let d = sub(b, a);
    let dist = |t: f64| point_tri(add(a, scale(t, d)), tri);
    // convex along the line: below thr on one interval round ts
    let end = |mut inside: f64, mut outside: f64| {
        for _ in 0..BISECT {
            let m = 0.5 * (inside + outside);
            if dist(m) < thr {
                inside = m;
            } else {
                outside = m;
            }
        }
        inside
    };
    let t0 = if dist(0.0) < thr { 0.0 } else { end(ts, 0.0) };
    let t1 = if dist(1.0) < thr { 1.0 } else { end(ts, 1.0) };
    Some(Near {
        t0: t0.min(ts),
        t1: t1.max(ts),
        d: dmin,
        ts,
    })
}

/// A run of a span near or in a part: [t0, t1], its least distance and
/// where, and the stretches of it inside the part.
#[derive(Clone, Debug)]
pub struct Run {
    /// Where it starts along the span (0..1).
    pub t0: f64,
    /// Where it ends.
    pub t1: f64,
    /// Its least distance from the part's surface (m).
    pub d: f64,
    /// Where that is along the span.
    pub ts: f64,
    /// The stretches of it inside the part ([f0, f1] along the span, in
    /// order).
    pub ins: Vec<(f64, f64)>,
    /// Whether it is a run at the span's own end on its own body: then the
    /// near band is the node's contact, and only its stretches inside past
    /// the node's own (left in `ins`) are judged.
    pub at_node: bool,
    /// How deep its centre line goes inside the part at most (m; 0 when
    /// it is not inside; infinite past the reach the mesh is searched to).
    pub depth: f64,
}

impl Run {
    /// The share of the span inside the part.
    #[must_use]
    pub fn inside(&self) -> f64 {
        self.ins.iter().map(|(x, y)| y - x).sum()
    }

    /// Except the run at the span's start (`start`) or end on the body it
    /// starts or ends on, as `route_through_body` excepts it: the stretch
    /// inside that reaches the node is the node's own (the hole it leaves,
    /// the pin it wraps), and so is the near band round it.  A stretch
    /// inside that does not reach the node - the span leaves the part and
    /// enters it again, or lies in it between two nodes on it - stays.
    fn except_node(&mut self, start: bool) {
        self.at_node = true;
        if start {
            if self.ins.first().is_some_and(|x| x.0 <= 0.0) {
                self.ins.remove(0);
            }
        } else if self.ins.last().is_some_and(|x| x.1 >= 1.0) {
            self.ins.pop();
        }
    }
}

/// The runs of segment a b (in the mesh's frame) within `thr` of the
/// part or inside it, in order along the span.
#[must_use]
pub fn runs(mq: &MeshQuery, a: V3, b: V3, thr: f64) -> Vec<Run> {
    let (lo, hi) = mq.bbox;
    let blo: V3 = std::array::from_fn(|k| a[k].min(b[k]) - thr);
    let bhi: V3 = std::array::from_fn(|k| a[k].max(b[k]) + thr);
    if (0..3).any(|k| bhi[k] < lo[k] || blo[k] > hi[k]) {
        return Vec::new();
    }
    let mut near = Vec::new();
    let mut hits = Vec::new();
    let d = sub(b, a);
    for f in 0..mq.tri.len() {
        let (flo, fhi) = (mq.lo[f], mq.hi[f]);
        if (0..3).any(|k| bhi[k] < flo[k] || blo[k] > fhi[k]) {
            continue;
        }
        let tri = &mq.tri[f];
        if let Some(t) = segment_triangle(a, d, tri, 1e-12) {
            hits.push(np_round15(t));
        }
        if let Some(n) = near_face(a, b, tri, thr) {
            near.push(n);
        }
    }
    // inside by parity from the start's side, as route_through_body
    hits.sort_by(f64::total_cmp);
    hits.dedup();
    let start_in = mq.inside(&[a], ROUTE_REACH)[0];
    let mut edges = vec![0.0];
    edges.extend_from_slice(&hits);
    edges.push(1.0);
    let ins: Vec<(f64, f64)> = (0..edges.len() - 1)
        .filter(|q| (q % 2 == 0) == start_in)
        .map(|q| (edges[q], edges[q + 1]))
        .filter(|(x, y)| y > x)
        .collect();
    let mut iv: Vec<(f64, f64, f64, f64, bool)> = near
        .iter()
        .map(|n| (n.t0, n.t1, n.d, n.ts, false))
        .chain(ins.iter().map(|&(x, y)| (x, y, 0.0, 0.5 * (x + y), true)))
        .collect();
    iv.sort_by(|x, y| x.0.total_cmp(&y.0));
    let mut out: Vec<Run> = Vec::new();
    for (t0, t1, dd, ts, inside) in iv {
        if let Some(r) = out.last_mut()
            && t0 <= r.t1 + JOIN
        {
            r.t1 = r.t1.max(t1);
            if dd < r.d {
                r.d = dd;
                r.ts = ts;
            }
            if inside {
                r.ins.push((t0, t1));
            }
            continue;
        }
        out.push(Run {
            t0,
            t1,
            d: dd,
            ts,
            ins: if inside { vec![(t0, t1)] } else { Vec::new() },
            at_node: false,
            depth: 0.0,
        });
    }
    // the stretches inside in order along the span (they never overlap:
    // parity alternates them)
    for r in &mut out {
        r.ins.sort_by(|x, y| x.0.total_cmp(&y.0));
    }
    out
}

/// The deepest the centre line of segment a b goes inside the part over
/// the stretches `ins` (m), sampled every half cord radius as
/// `route_through_body` samples it; a point with no face within four
/// radii is deeper than that (infinite).
fn depth(mq: &MeshQuery, a: V3, b: V3, ins: &[(f64, f64)], r: f64) -> f64 {
    let d = sub(b, a);
    let len = norm(d);
    let mut deepest: f64 = 0.0;
    for &(f0, f1) in ins {
        let Some(ns) = involve_monitors::guides::count((f1 - f0) * len / (0.5 * r), 3) else {
            return f64::INFINITY;
        };
        for fk in involve_geom::num::np_linspace(f0, f1, ns) {
            let sd = mq.nearest(add(a, scale(fk, d)), 4.0 * r).sd;
            let below = if sd.is_finite() && sd.abs() <= 4.0 * r {
                -sd
            } else {
                f64::INFINITY
            };
            deepest = deepest.max(below);
        }
    }
    deepest
}

/// `cord_clearance` over the stroke's poses; `tol` how far inside the
/// cord's radius counts as touching (the scene's declared
/// `mesh_deflection`, else [`TOUCH_TOL`]).
pub fn check(st: &Stroke, meshes: &[Option<MeshQuery>], tol: f64, found: &mut Findings) {
    let md = &st.model;
    let mut seen: HashSet<(usize, usize, usize, [u64; 6])> = HashSet::new();
    for pose in &st.poses {
        for (ci, (c, geo)) in md.cables.iter().zip(&pose.geo).enumerate() {
            let r = c.r;
            let thr = r + CORD_CLEARANCE;
            for sp in &geo.spans {
                if sp.len.is_nan() || sp.len <= 0.0 {
                    continue;
                }
                for (bi, mq) in meshes.iter().enumerate() {
                    let Some(mq) = mq else { continue };
                    let p = &pose.poses[bi];
                    let a = rowmat(sub(sp.a, p.p), &p.r);
                    let b = rowmat(sub(sp.b, p.p), &p.r);
                    let key = (
                        ci,
                        sp.j,
                        bi,
                        [
                            a[0].to_bits(),
                            a[1].to_bits(),
                            a[2].to_bits(),
                            b[0].to_bits(),
                            b[1].to_bits(),
                            b[2].to_bits(),
                        ],
                    );
                    if !seen.insert(key) {
                        continue;
                    }
                    let mut rs = runs(mq, a, b, thr);
                    // the runs at the span's own ends on its own bodies
                    if sp.body_a == bi
                        && let Some(x) = rs.first_mut()
                        && x.t0 <= 0.0
                    {
                        x.except_node(true);
                    }
                    if sp.body_b == bi
                        && let Some(x) = rs.last_mut()
                        && x.t1 >= 1.0
                    {
                        x.except_node(false);
                    }
                    rs.retain(|x| !x.at_node || !x.ins.is_empty());
                    for x in &mut rs {
                        if !x.ins.is_empty() {
                            x.depth = depth(mq, a, b, &x.ins, r);
                        }
                    }
                    let body = md.bodies[bi].name.as_str();
                    for run in rs {
                        found.add(finding(
                            &c.name,
                            sp.j,
                            body,
                            (r, tol),
                            sp.len,
                            a,
                            b,
                            &run,
                            pose.t,
                        ));
                    }
                }
            }
        }
    }
}

/// The finding for one run of a span near a part.
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the geometry it computes (points, radii, coordinates as the formulas name them)"
)]
#[expect(
    clippy::too_many_arguments,
    reason = "a finding's place (cable, segment, body), the cord, the span and the run"
)]
fn finding(
    cable: &str,
    j: usize,
    body: &str,
    (r, tol): (f64, f64),
    len: f64,
    a: V3,
    b: V3,
    run: &Run,
    t: f64,
) -> Finding {
    let thr = r + CORD_CLEARANCE;
    let at = add(a, scale(run.ts, sub(b, a)));
    let region = format!("{cable}/segment {j}/{body}");
    let inside = run.inside();
    let f = if inside > 0.0 && run.at_node && run.depth <= ROUTE_CLEARANCE_RADII * r {
        // near the node, on its own part: the cord leaving a groove or a
        // hole at an angle bears on the part's edge there (by design, as the
        // node's contact is), its centre line dipping in less than the
        // radius the run's route_through_body allows
        let from = run.ins.first().map_or(run.t0, |x| x.0);
        Finding::new(
            Level::Warn,
            Class::CordClearance,
            region,
            format!(
                "the span dips into {body}, the part its node is on, {} from the node: its \
                 centre line {} deep over {} (under the radius {}), so the cord bears on the \
                 part's edge there",
                mm(from * len),
                mm(run.depth),
                mm(inside * len),
                mm(r)
            ),
        )
        .adjust(format!(
            "ease the edge {body}'s node leaves by, or bring the span off the node square to it"
        ))
        .severity(run.depth)
    } else if inside > 0.0 {
        let from = run.ins.first().map_or(run.t0, |x| x.0);
        Finding::new(
            Level::Refuse,
            Class::CordClearance,
            region,
            format!(
                "the span runs through {body} over {} (from {} along its {}), its centre line {} \
                 deep",
                mm(inside * len),
                mm(from * len),
                mm(len),
                if run.depth.is_finite() {
                    mm(run.depth)
                } else {
                    format!("more than {}", mm(4.0 * r))
                }
            ),
        )
        .adjust(format!(
            "re-route the span clear of {body}, or open a passage of radius {} round it",
            mm(thr)
        ))
        .severity(1.0 + inside * len)
    } else if run.d < r - tol {
        Finding::new(
            Level::Refuse,
            Class::CordClearance,
            region,
            format!(
                "the cord touches {body}: its centre line passes {} from the part at {} in \
                 {body}'s frame, under its radius {} (by more than the mesh's {}), along {} of \
                 the span",
                mm(run.d),
                at_mm(at),
                mm(r),
                mm(tol),
                mm((run.t1 - run.t0) * len)
            ),
        )
        .adjust(format!(
            "move the span {} further from {body} there",
            mm(thr - run.d)
        ))
        .severity(thr - run.d)
    } else {
        Finding::new(
            Level::Warn,
            Class::CordClearance,
            region,
            format!(
                "the span passes {} from {body} at {} in {body}'s frame, within the cord's \
                 radius {} + the clearance {} along {} of it",
                mm(run.d),
                at_mm(at),
                mm(r),
                mm(CORD_CLEARANCE),
                mm((run.t1 - run.t0) * len)
            ),
        )
        .adjust(format!(
            "move the span {} further from {body} there",
            mm(thr - run.d)
        ))
        .severity(thr - run.d)
    };
    f.cable(cable).body(body).at(t)
}

#[cfg(test)]
mod tests {
    use super::runs;
    use involve_geom::mesh::MeshQuery;

    /// A box [0, 1] x [-1, 1] x [-1, 1], outward-wound.
    fn block() -> MeshQuery {
        let v: Vec<[f64; 3]> = (0..8)
            .map(|i| {
                [
                    f64::from(i >> 2 & 1),
                    2.0 * f64::from(i >> 1 & 1) - 1.0,
                    2.0 * f64::from(i & 1) - 1.0,
                ]
            })
            .collect();
        let quads = [
            [0, 1, 3, 2],
            [4, 6, 7, 5],
            [0, 4, 5, 1],
            [2, 3, 7, 6],
            [0, 2, 6, 4],
            [1, 5, 7, 3],
        ];
        let f: Vec<[u32; 3]> = quads
            .iter()
            .flat_map(|q| [[q[0], q[1], q[2]], [q[0], q[2], q[3]]])
            .collect();
        MeshQuery::from_arrays(&v, &f)
    }

    #[test]
    fn a_span_beside_the_block_is_measured_exactly() {
        let mq = block();
        // parallel to the face x = 0, 0.3 away, over z in [-2, 2]
        let rs = runs(&mq, [-0.3, 0.0, -2.0], [-0.3, 0.0, 2.0], 0.4);
        assert_eq!(rs.len(), 1);
        let r = &rs[0];
        assert!((r.d - 0.3).abs() < 1e-12, "{r:?}");
        assert!(r.ins.is_empty());
        // within 0.4 of the box: z from -1 - sqrt(0.4^2 - 0.3^2) to its mirror
        let half = (0.4f64.powi(2) - 0.3f64.powi(2)).sqrt();
        let (z0, z1) = (-2.0 + 4.0 * r.t0, -2.0 + 4.0 * r.t1);
        assert!(
            (z0 + 1.0 + half).abs() < 1e-9 && (z1 - 1.0 - half).abs() < 1e-9,
            "{z0} {z1}"
        );
        // past the threshold: nothing
        assert!(runs(&mq, [-0.5, 0.0, -2.0], [-0.5, 0.0, 2.0], 0.4).is_empty());
    }

    #[test]
    fn a_span_through_the_block_is_inside_over_its_crossing() {
        let mq = block();
        let rs = runs(&mq, [-1.0, 0.0, 0.0], [2.0, 0.0, 0.0], 0.1);
        assert_eq!(rs.len(), 1);
        let r = &rs[0];
        assert_eq!(r.ins.len(), 1);
        // inside from x = 0 to 1 of the 3 the span runs
        assert!((r.inside() - 1.0 / 3.0).abs() < 1e-12, "{r:?}");
    }
}
