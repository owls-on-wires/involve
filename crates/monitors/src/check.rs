//! The checks a scene must pass before a run starts
//! (`involve-py/involve/check.py`): `path_invalid` (a particle cable laid
//! through a body, rung P.2) and `guides_on_mesh` (a body's guides off its
//! mesh, rung G.1), in that order, each on the CPU; the first that finds
//! events refuses the start.  The design check (`design_check`, rung G.1)
//! is phase R.D: a scene that asks for it is refused by name here rather
//! than started unchecked.
//!
//! Frames: `path_invalid` works in the world (each body's mesh posed where
//! the scene places it at t = 0: `position + R vertices`); `guides_on_mesh`
//! in each body's own frame (guides and mesh file are both written there),
//! so its verdict does not depend on the pose.  Distances in metres; a
//! signed distance is positive outside the mesh.
//!
//! Python caches a body's `guides_on_mesh` verdict beside its mesh
//! (`.guides-<mesh>-<hash>.json`) because its queries cost minutes on a
//! grooved drum.  The port computes the verdict each time, through the
//! mesh's hierarchy, and neither reads nor writes that cache: the answer is
//! the same by construction, and a cache the Rust trusted would be one
//! more thing to keep in step.

use std::path::PathBuf;

use involve_geom::mesh::MeshQuery;
use involve_geom::num::{V3, add, cross, dot, norm, np_linspace, pairwise_sum, py_max, py_min, py_round, scale, sub};
use involve_scene::Scene;
use involve_scene::json::Json;
use involve_tendon::interp::interp;

use crate::event::{Event, Value};
use crate::guides::{Code, compile, curvature_radius, sample};

/// Why the checks could not be made (Python raises there and the run
/// never starts): a mesh missing or unreadable, a guide that cannot be
/// sampled, a scene asking for the design check (phase R.D).
#[derive(Clone, Debug, PartialEq)]
pub struct CheckError(pub String);

impl std::fmt::Display for CheckError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for CheckError {}

/// Which check refused a start (the Python's exception class).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// `PathInvalid`.
    PathInvalid,
    /// `GuideOffMesh`.
    GuideOffMesh,
}

fn load_mesh(path: &PathBuf) -> Result<involve_scene::stl::Mesh, CheckError> {
    involve_scene::stl::load_stl(path).map_err(|e| CheckError(format!("{}: {e}", path.display())))
}

/// `proximity.rotate_rows(q, V)`: each row rotated by the quaternion
/// (x, y, z, w) as written, `V + 2 u x (u x V + w V)`.
pub fn rotate_rows(q: [f64; 4], v: &[V3]) -> Vec<V3> {
    let u = [q[0], q[1], q[2]];
    let w = q[3];
    v.iter().map(|&x| add(x, scale(2.0, cross(u, add(cross(u, x), scale(w, x)))))).collect()
}

/// `check.start_checks(scene)`: the events of the first start check that
/// finds any, and which check it was; none when the scene may start.
pub fn start_checks(scene: &Scene) -> Result<Option<(Vec<Event>, Refusal)>, CheckError> {
    let ev = path_invalid(scene)?;
    if !ev.is_empty() {
        return Ok(Some((ev, Refusal::PathInvalid)));
    }
    let ev = guides_on_mesh(scene)?;
    if !ev.is_empty() {
        return Ok(Some((ev, Refusal::GuideOffMesh)));
    }
    if scene.design_check {
        return Err(CheckError(
            "the scene asks for the design check (design_check: true), which is phase R.D of \
             involve-py/RUST-GOAL.md and not in the Rust engine: check it with the Python engine \
             (cd involve-py && python3 -m involve.run scene.json --out DIR), or start without the \
             checks (--no-check)"
                .into(),
        ));
    }
    Ok(None)
}

/// The particles the particle solver lays a cable as (`check.particles`):
/// its points resampled at the scene's spacing (or its points themselves,
/// `particles`), their arc positions, and each one's radius (the cord's, a
/// knot's bead on the particle nearest its s).
pub fn particles(scene: &Scene, c: &involve_scene::Cable) -> (Vec<V3>, Vec<f64>, Vec<f64>) {
    let (x, s) = if c.particles {
        let mut s = vec![0.0];
        let mut acc = 0.0;
        for w in c.points.windows(2) {
            acc += norm(sub(w[1], w[0]));
            s.push(acc);
        }
        (c.points.clone(), s)
    } else {
        resample(&c.points, scene.solver.spacing)
    };
    let mut r = vec![c.diameter / 2.0; x.len()];
    if let Json::Array(fs) = &c.features {
        for f in fs {
            if f.get("type").and_then(Json::as_str) != Some("knot") {
                continue;
            }
            let (Some(fs_), Some(d)) = (f.get("s").and_then(Json::as_f64), f.get("diameter").and_then(Json::as_f64))
            else {
                continue;
            };
            // np.argmin(np.abs(s - f["s"])): the first nearest
            let mut best = 0;
            for (i, si) in s.iter().enumerate() {
                if (si - fs_).abs() < (s[best] - fs_).abs() {
                    best = i;
                }
            }
            if !r.is_empty() {
                r[best] = d / 2.0;
            }
        }
    }
    (x, s, r)
}

/// `lay.resample(points, spacing)`: particles along a polyline, evenly
/// spaced, the ends kept.
pub fn resample(points: &[V3], spacing: f64) -> (Vec<V3>, Vec<f64>) {
    let seg: Vec<f64> = points.windows(2).map(|w| norm(sub(w[1], w[0]))).collect();
    let l = pairwise_sum(&seg);
    let n = py_round(l / spacing).max(1.0) as usize;
    let s = np_linspace(0.0, l, n + 1);
    let mut cum = vec![0.0];
    let mut acc = 0.0;
    for v in &seg {
        acc += v;
        cum.push(acc);
    }
    let col = |k: usize| points.iter().map(|p| p[k]).collect::<Vec<f64>>();
    let (c0, c1, c2) = (col(0), col(1), col(2));
    let out = s.iter().map(|&si| [interp(si, &cum, &c0), interp(si, &cum, &c1), interp(si, &cum, &c2)]).collect();
    (out, s)
}

/// `check.path_invalid(scene)`: one event per (cable, body) whose route,
/// as the particle solver will lay it, has a particle closer to the body's
/// surface than its radius by more than the scene's penetration target (or
/// inside it), or a segment crossing the surface.  A scene with no
/// particle cables (every tendon scene) has none.
pub fn path_invalid(scene: &Scene) -> Result<Vec<Event>, CheckError> {
    // Python loads every body's mesh first (scene_meshes): a mesh that is missing or does
    // not read stops the check there, cables or none
    let mut paths = Vec::new();
    for b in &scene.bodies {
        if let Some(p) = scene.mesh_path(b) {
            if !p.exists() {
                return Err(CheckError(format!("body {}: its mesh {} does not exist", b.name, p.display())));
            }
            paths.push((b, p));
        }
    }
    let mut events = Vec::new();
    if scene.cables.is_empty() {
        return Ok(events);
    }
    let tol = scene.solver.penetration_target;
    let mut meshes = Vec::new();
    for (b, p) in paths {
        let m = load_mesh(&p)?;
        let v: Vec<V3> = rotate_rows(b.quaternion, &m.vertices).into_iter().map(|x| add(x, b.position)).collect();
        meshes.push((b.name.clone(), MeshQuery::new(v, m.faces)));
    }
    for c in &scene.cables {
        let (x, s, r) = particles(scene, c);
        if x.is_empty() {
            continue;
        }
        let reach = r.iter().skip(1).fold(r[0], |m, &v| np_max(m, v));
        for (name, mq) in &meshes {
            let (lo, hi) = mq.bbox;
            let span = if x.len() > 1 {
                let d: Vec<f64> = x.windows(2).map(|w| norm(sub(w[1], w[0]))).collect();
                d.iter().skip(1).fold(d[0], |m, &v| np_max(m, v))
            } else {
                0.0
            };
            let near: Vec<bool> = x
                .iter()
                .map(|p| (0..3).all(|k| p[k] >= lo[k] - reach - span && p[k] <= hi[k] + reach + span))
                .collect();
            if !near.iter().any(|&b| b) {
                continue;
            }
            let mut sd: Vec<f64> = mq.query(&x, reach + tol).iter().map(|n| n.sd).collect();
            let mut deep: Vec<bool> = sd.iter().zip(&r).map(|(&d, &ri)| d < ri - tol).collect();
            let seg: Vec<usize> = (0..x.len().saturating_sub(1)).filter(|&i| near[i] || near[i + 1]).collect();
            let p0: Vec<V3> = seg.iter().map(|&i| x[i]).collect();
            let p1: Vec<V3> = seg.iter().map(|&i| x[i + 1]).collect();
            let hits = mq.segment_hits(&p0, &p1);
            let mut crossing: Vec<usize> = hits.iter().map(|h| seg[h.0]).collect();
            crossing.sort_unstable();
            crossing.dedup();
            if !deep.iter().any(|&d| d) && crossing.is_empty() && near[0] && mq.contains(&x[..1])[0] {
                // the whole cable laid inside the body
                deep.iter_mut().for_each(|d| *d = true);
                sd.iter_mut().for_each(|d| {
                    if !d.is_finite() {
                        *d = f64::NEG_INFINITY
                    }
                });
            }
            let any_deep = deep.iter().any(|&d| d);
            if !any_deep && crossing.is_empty() {
                continue;
            }
            // the first offending segment along the cable: one that crosses, or one ending at
            // a particle that is too deep
            let mut cand: Vec<i64> = crossing.first().map(|&c| vec![c as i64]).unwrap_or_default();
            if any_deep {
                let first = deep.iter().position(|&d| d).expect("a deep particle") as i64;
                cand.push(first.min(x.len() as i64 - 2));
            }
            let k = cand.iter().copied().min().unwrap_or(0).max(0) as usize;
            let mut detail = vec![
                ("segment".to_string(), Value::Int(k as i64)),
                ("s".into(), Value::Float(s[k])),
                ("s_end".into(), Value::Float(s[(k + 1).min(s.len() - 1)])),
                ("segments_crossing".into(), Value::Int(crossing.len() as i64)),
                ("particles_deep".into(), Value::Int(deep.iter().filter(|&&d| d).count() as i64)),
            ];
            if any_deep {
                // np.argmin(np.where(deep, sd - r, inf)): the first least
                let key = |i: usize| if deep[i] { sd[i] - r[i] } else { f64::INFINITY };
                let mut j = 0;
                for i in 1..x.len() {
                    if key(i) < key(j) {
                        j = i;
                    }
                }
                detail.push(("deepest".into(), Value::Float(r[j] - sd[j])));
                detail.push(("deepest_particle".into(), Value::Int(j as i64)));
                detail.push(("deepest_s".into(), Value::Float(s[j])));
                detail.push(("inside".into(), Value::Bool(sd[j] < 0.0)));
            }
            if let Some(&f0) = crossing.first() {
                let mut best: Option<f64> = None;
                for h in &hits {
                    if seg[h.0] == f0 && best.is_none_or(|b| h.2 < b) {
                        best = Some(h.2);
                    }
                }
                let t = best.expect("a crossing of the first crossing segment");
                let p = add(x[f0], scale(t, sub(x[f0 + 1], x[f0])));
                detail.push(("crossing_segment".into(), Value::Int(f0 as i64)));
                detail.push(("crossing_x".into(), Value::Float(p[0])));
                detail.push(("crossing_y".into(), Value::Float(p[1])));
                detail.push(("crossing_z".into(), Value::Float(p[2])));
            }
            events.push(Event {
                t: 0.0,
                monitor: "path_invalid".into(),
                cable: Some(c.name.clone()),
                body: Some(name.clone()),
                detail,
            });
        }
    }
    Ok(events)
}

/// `np.maximum` reduced (`x.max()`): NaN wins.
fn np_max(a: f64, b: f64) -> f64 {
    involve_geom::num::np_maximum(a, b)
}

/// `check.guide_step(scene, G)`: a guide's sample spacing, the chord whose
/// sag on its least radius of curvature is the mesh deflection,
/// `sqrt(8 R delta)`, never coarser than the particle spacing.
fn guide_step(spacing: f64, deflection: f64, g: &crate::guides::Compiled) -> f64 {
    let r = curvature_radius(g);
    if r.is_finite() { py_min(spacing, (8.0 * r * deflection).powf(0.5)) } else { spacing }
}

/// `check.helix_along(scene, G)`: a helix's spacing along its groove, the
/// chord whose sag on the helix's own radius is the mesh deflection, never
/// coarser than the particle spacing; None for any other guide.
fn helix_along(spacing: f64, deflection: f64, g: &crate::guides::Compiled) -> Option<f64> {
    (g.code == Code::Helix).then(|| py_min(spacing, (8.0 * g.r * deflection).powf(0.5)))
}

/// `check._FacePoints`: points on every face of a mesh at a spacing, so
/// that every point of a face is within `pad` of one of its points; a face
/// is a candidate for a point at `reach` when one of its points is within
/// `reach + pad` (cKDTree's `query_ball_point`, its squared distance summed
/// in order against the squared radius).  The points are not stored: a
/// face's are found by their index windows along its edges and over its
/// grid, and made with the Python's arithmetic, so the candidate set is the
/// Python's.
struct FacePoints<'a> {
    mq: &'a MeshQuery,
    /// Each face's edge point counts (ab, bc, ca) and its grid's size (0:
    /// none).
    k: Vec<([usize; 3], usize)>,
    pad: f64,
}

impl<'a> FacePoints<'a> {
    fn new(mq: &'a MeshQuery, step: f64) -> FacePoints<'a> {
        let mut k = Vec::with_capacity(mq.tri.len());
        let mut small_max: Option<f64> = None;
        for t in &mq.tri {
            let (a, b, c) = (t[0], t[1], t[2]);
            let mut ks = [0usize; 3];
            for (e, (p0, p1)) in [(a, b), (b, c), (c, a)].into_iter().enumerate() {
                let l = norm(sub(p1, p0));
                ks[e] = ((l / step).ceil() as i64).max(1) as usize;
            }
            let ea = norm(sub(b, c));
            let eb = norm(sub(c, a));
            let ec = norm(sub(a, b));
            let area = 0.5 * norm(cross(sub(b, a), sub(c, a)));
            let rin = 2.0 * area / involve_geom::num::np_maximum(ea + eb + ec, 1e-300);
            let n = if rin > step {
                // max(a[f], b[f], c[f]): Python's max, the first largest
                let m = py_max(py_max(ea, eb), ec);
                (m / step).ceil() as usize
            } else {
                small_max = Some(small_max.map_or(rin, |s| np_max(s, rin)));
                0
            };
            k.push((ks, n));
        }
        let pad = py_max(small_max.unwrap_or(0.0), step) + step;
        FacePoints { mq, k, pad }
    }

    /// Whether some point of face f is within `rr` of p (`d^2 <= rr^2`).
    fn within(&self, f: u32, p: V3, rr: f64) -> bool {
        let t = &self.mq.tri[f as usize];
        let r2 = rr * rr;
        let close = |q: V3| {
            let (dx, dy, dz) = (p[0] - q[0], p[1] - q[1], p[2] - q[2]);
            ((0.0 + dx * dx) + dy * dy) + dz * dz <= r2
        };
        let (ks, n) = self.k[f as usize];
        for (e, (p0, p1)) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])].into_iter().enumerate() {
            let kk = ks[e];
            let d = sub(p1, p0);
            let l2 = dot(d, d);
            // the window of indices whose points can be within rr: the projection's
            // parameter +- rr / L, widened by two points for the rounding
            let (lo, hi) = if l2 > 0.0 {
                let tp = dot(sub(p, p0), d) / l2;
                let w = rr / l2.sqrt();
                let lo = ((tp - w) * kk as f64).floor() - 2.0;
                let hi = ((tp + w) * kk as f64).ceil() + 2.0;
                (lo.max(0.0), hi.min(kk as f64 - 1.0))
            } else {
                (0.0, kk as f64 - 1.0)
            };
            if lo > hi {
                continue;
            }
            for j in lo as usize..=hi as usize {
                let tj = j as f64 / kk as f64;
                if close(add(p0, scale(tj, d))) {
                    return true;
                }
            }
        }
        if n > 0 {
            // the grid A + u (B - A) + v (C - A), u = j / n, v = i / n, u + v <= 1
            let (a, e1, e2) = (t[0], sub(t[1], t[0]), sub(t[2], t[0]));
            let (g11, g12, g22) = (dot(e1, e1), dot(e1, e2), dot(e2, e2));
            let det = g11 * g22 - g12 * g12;
            let w = sub(p, a);
            let (r1, r2_) = (dot(w, e1), dot(w, e2));
            let (u0, v0) = ((g22 * r1 - g12 * r2_) / det, (g11 * r2_ - g12 * r1) / det);
            // the disc of radius rr in the plane, in (u, v): half-widths rr sqrt of the
            // inverse Gram matrix's diagonal
            let (du, dv) = (rr * (g22 / det).sqrt(), rr * (g11 / det).sqrt());
            let nf = n as f64;
            let ju = (((u0 - du) * nf).floor() - 2.0).max(0.0);
            let jhi = (((u0 + du) * nf).ceil() + 2.0).min(nf);
            let iv = (((v0 - dv) * nf).floor() - 2.0).max(0.0);
            let ihi = (((v0 + dv) * nf).ceil() + 2.0).min(nf);
            if det > 0.0 && ju <= jhi && iv <= ihi {
                for i in iv as usize..=ihi as usize {
                    let v = i as f64 / nf;
                    for j in ju as usize..=jhi as usize {
                        let u = j as f64 / nf;
                        if u + v <= 1.0 && close(add(add(a, scale(u, e1)), scale(v, e2))) {
                            return true;
                        }
                    }
                }
            } else if det <= 0.0 || det.is_nan() {
                for i in 0..=n {
                    let v = i as f64 / nf;
                    for j in 0..=n {
                        let u = j as f64 / nf;
                        if u + v <= 1.0 && close(add(add(a, scale(u, e1)), scale(v, e2))) {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }

    /// The candidate faces of p at `reach`, in increasing order.
    fn candidates(&self, p: V3, reach: f64) -> Vec<u32> {
        let rr = reach + self.pad;
        self.mq.faces_within(p, rr).into_iter().filter(|&f| self.within(f, p, rr)).collect()
    }
}

/// `check.guides_on_mesh(scene)`: one `guide_off_mesh` event per guide not
/// on its body's mesh.  Each guide's patch is sampled (at `guide_step`, a
/// helix along its groove at `helix_along`) and every sample queried
/// against the body's mesh in the body's frame: the mesh must be within
/// twice the scene's `mesh_deflection` of every sample, and where the patch
/// has a normal, the sample moved out along it by that tolerance must be
/// outside the mesh.  The detail: the guide's index, name and kind, the
/// worst sample's distance (the nearest candidate face's, which past the
/// query's reach of ten tolerances is the candidates' nearest, not the
/// mesh's: Python's candidate rule, reproduced) and where it is (body
/// frame, rounded to the nanometre), how many samples there are, how many
/// are off, how many face the wrong way, and the tolerance.
pub fn guides_on_mesh(scene: &Scene) -> Result<Vec<Event>, CheckError> {
    if !scene.bodies.iter().any(|b| !b.guides.is_empty()) {
        return Ok(Vec::new());
    }
    let deflection = scene.mesh_deflection.ok_or_else(|| {
        CheckError("guides_on_mesh: the scene has guides but no mesh_deflection (Python: float(None))".into())
    })?;
    let tol = 2.0 * deflection;
    let sp = scene.solver.spacing;
    let mut events = Vec::new();
    for b in &scene.bodies {
        if b.guides.is_empty() {
            continue;
        }
        let path = scene
            .mesh_path(b)
            .ok_or_else(|| CheckError(format!("guides_on_mesh: body {} has guides but no mesh", b.name)))?;
        let m = load_mesh(&path)?;
        let mq = MeshQuery::from_arrays(&m.vertices, &m.faces);
        // long faces (MeshQuery's candidate radius over the particle spacing): the
        // candidates by points on the faces at twice the faces' median width (their shortest
        // edge), so a sample's candidates are the few faces beside it
        let fp = if mq.r_small > sp {
            let short: Vec<f64> = mq
                .tri
                .iter()
                .map(|t| {
                    let l = [norm(sub(t[1], t[0])), norm(sub(t[2], t[1])), norm(sub(t[0], t[2]))];
                    // np.min over the three: NaN wins
                    l.iter().skip(1).fold(l[0], |m, &v| np_min(m, v))
                })
                .collect();
            Some(FacePoints::new(&mq, 2.0 * median(&short)))
        } else {
            None
        };
        let reach = 10.0 * tol;
        let sd_of = |x: V3| match &fp {
            Some(fp) => mq.nearest_of(x, &fp.candidates(x, reach)).sd,
            None => mq.nearest(x, reach).sd,
        };
        for (i, g) in b.guides.iter().enumerate() {
            let cg = compile(g);
            let (x, n) = sample(&cg, guide_step(sp, deflection, &cg), helix_along(sp, deflection, &cg))
                .map_err(|e| CheckError(format!("body {} guide {i}: {}", b.name, e.0)))?;
            // the identity pose (Python's rotate_rows by (0, 0, 0, 1) plus the origin)
            let xw: Vec<V3> = rotate_rows([0.0, 0.0, 0.0, 1.0], &x).into_iter().map(|p| add(p, [0.0; 3])).collect();
            let off: Vec<f64> =
                xw.iter().map(|&p| sd_of(p)).map(|d| if d.is_finite() { d.abs() } else { f64::INFINITY }).collect();
            let mut wrong = vec![false; x.len()];
            for (k, nk) in n.iter().enumerate() {
                let has_n = nk.iter().all(|v| v.is_finite()) && off[k] <= tol;
                if has_n {
                    let nw = rotate_rows([0.0, 0.0, 0.0, 1.0], &[*nk])[0];
                    let so = sd_of(add(xw[k], scale(2.0 * tol, nw)));
                    // (at a concave corner it stays on the wall: ~0)
                    wrong[k] = so < -tol;
                }
            }
            // np.argmax(np.where(np.isfinite(off), off, 1e300)): the first largest
            let key = |v: f64| if v.is_finite() { v } else { 1e300 };
            let mut k = 0;
            for j in 1..off.len() {
                if key(off[j]) > key(off[k]) {
                    k = j;
                }
            }
            let any_wrong = wrong.iter().any(|&w| w);
            if off.is_empty() || (off[k] <= tol && !any_wrong) {
                continue;
            }
            let j = if off[k] <= tol && any_wrong { wrong.iter().position(|&w| w).expect("a wrong sample") } else { k };
            let at = x[j].map(round9);
            events.push(Event {
                t: 0.0,
                monitor: "guide_off_mesh".into(),
                cable: None,
                body: Some(b.name.clone()),
                detail: vec![
                    ("guide".into(), Value::Int(i as i64)),
                    ("name".into(), g.name.clone().map_or(Value::None, Value::Str)),
                    ("kind".into(), Value::Str(g.kind().into())),
                    ("worst".into(), Value::Float(off[k])),
                    ("at".into(), Value::Floats(at.to_vec())),
                    ("samples".into(), Value::Int(x.len() as i64)),
                    ("samples_off".into(), Value::Int(off.iter().filter(|&&o| o > tol).count() as i64)),
                    ("facing_wrong".into(), Value::Int(wrong.iter().filter(|&&w| w).count() as i64)),
                    ("tolerance".into(), Value::Float(tol)),
                ],
            });
        }
    }
    Ok(events)
}

/// `np.minimum` of two floats (NaN wins).
fn np_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a <= b {
        a
    } else {
        b
    }
}

/// `np.median` (NaN if any is NaN; the mean of the middle two of an even
/// count, `(a + b) / 2`).
fn median(x: &[f64]) -> f64 {
    if x.is_empty() || x.iter().any(|v| v.is_nan()) {
        return f64::NAN;
    }
    let mut s = x.to_vec();
    s.sort_by(f64::total_cmp);
    let n = s.len();
    if n % 2 == 1 { s[n / 2] } else { (s[n / 2 - 1] + s[n / 2]) / 2.0 }
}

/// Python's `round(x, 9)`: the double nearest the decimal rounded to nine
/// places (correctly rounded both ways; a tie at nine places cannot occur
/// for a binary fraction, so the rounding rule never decides).
pub fn round9(x: f64) -> f64 {
    if !x.is_finite() {
        return x;
    }
    format!("{x:.9}").parse().unwrap_or(x)
}
