//! The checks a scene must pass before a run starts
//! (the Python engine's `involve/check.py`): `path_invalid` (a particle cable laid
//! through a body, rung P.2) and `guides_on_mesh` (a body's guides off its
//! mesh, rung G.1), in that order, each on the CPU; the first that finds
//! events refuses the start.  Before them, each stop's faces are held to
//! face each other ([`stops_opposed`], rung AF.7), so a flipped stop
//! normal is refused by the stop's rule, not as a guide off its mesh.  The design check (`design_check`) is
//! another crate's (`involve-design`, rung V.7, 1.0.0), run after these
//! by the command line.
//!
//! Frames: `path_invalid` works in the world (each body's mesh posed where
//! the scene places it at t = 0: `position + R vertices`); `guides_on_mesh`
//! in each body's own frame (guides and mesh file are both written there),
//! so its verdict does not depend on the pose.  Distances in metres; a
//! signed distance is positive outside the mesh.
//!
//! Rung V.F of 1.0.0 changed `guides_on_mesh` from Python's rule (every
//! sample within twice the scene's declared `mesh_deflection`, which
//! refused every scene whose meshes are coarser than it declares: the
//! reference set's level 5 scenes reference tessellations of sag 8 - 9 um
//! and declare 0.5 um) to a judgement against the mesh the body references: the
//! deflection derived from its own facets, the declared value a floor, and
//! a coverage rule for a face that spans a notch or a hole of its part
//! ([`guide_verdicts`] states the rule, 1.0.0's record the
//! numbers).  A passing guide with uncovered samples is a warning, never a
//! refusal; the run's files do not carry it.
//!
//! Python caches a body's `guides_on_mesh` verdict beside its mesh
//! (`.guides-<mesh>-<hash>.json`) because its queries cost minutes on a
//! grooved drum.  The port computes the verdict each time, through the
//! mesh's hierarchy, and neither reads nor writes that cache: the answer is
//! the same by construction, and a cache the Rust trusted would be one
//! more thing to keep in step.

use std::f64::consts::PI;

use involve_geom::mesh::MeshQuery;
use involve_geom::num::{
    V3, add, cross, dot, norm, np_linspace, pairwise_sum, py_max, py_min, py_round, scale, sub,
};
use involve_scene::error::Path;
use involve_scene::json::Json;
use involve_scene::{Scene, SceneError};
use involve_tendon::interp::interp;

use crate::event::{Event, Value};
use crate::guides::{Code, Compiled, SampleError, compile, curvature_radius, sample, sample_count};
use involve_scene::guides::{Guide, HUGE};
use involve_scene::stl::Cause;

/// Why the checks could not be made (Python raises there and the run
/// never starts): a mesh missing or unreadable, a guide that cannot be
/// sampled.  The cause
/// says whose fault: a mesh file the system would not read is
/// [`Cause::Io`], everything else (the scene's fields, a mesh's bytes)
/// [`Cause::Data`] (the command line's 74 and 65, rung V.2).
#[derive(Clone, Debug, PartialEq)]
pub struct CheckError(pub String, pub Cause);

impl CheckError {
    /// A check that the scene's own content stops ([`Cause::Data`]).
    #[must_use]
    pub fn data(message: String) -> Self {
        CheckError(message, Cause::Data)
    }

    /// The refusal of the scene's field at `path` (rung AK.10, 1.25.0's item 8, part 2) in the
    /// reader's own form, `path: expected X; found Y; adjust: Z` (`SceneError`'s `Display`, so
    /// the two never differ), with its cause.  Every message this module makes is made here.
    #[must_use]
    pub fn refuse(
        path: &Path,
        found: impl Into<String>,
        expected: impl Into<String>,
        adjust: impl Into<String>,
        cause: Cause,
    ) -> Self {
        CheckError(
            SceneError::new(path, found, expected, adjust).to_string(),
            cause,
        )
    }
}

/// `bodies[i](name)`, body `b`'s path as the reader writes it: its index
/// in `scene` found by identity, else by its name (a body cloned from the
/// scene's, as a caller of the public [`load_body_mesh`] may pass; names
/// are unique in a valid scene).  A body that is not the scene's by
/// either is named without an index (`bodies(name)`), never given another
/// body's (AK.10's verifier's note 3: it fell back to index 0).
fn body_at(scene: &Scene, b: &involve_scene::Body) -> Path {
    let i = scene
        .bodies
        .iter()
        .position(|x| std::ptr::eq(x, b))
        .or_else(|| scene.bodies.iter().position(|x| x.name == b.name));
    match i {
        Some(i) => Path::root().key("bodies").item(i, Some(&b.name)),
        None => Path::root().key(&format!("bodies({})", b.name)),
    }
}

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

/// A body's mesh read (its file, or its container's member: rung V.1),
/// the error naming it; None for a body without a mesh.
fn load_mesh(
    scene: &Scene,
    b: &involve_scene::Body,
) -> Option<Result<involve_scene::stl::Mesh, CheckError>> {
    let label = scene.mesh_label(b)?;
    Some(
        scene
            .load_mesh(b)?
            // the error names its file already (the path or the
            // container's member); the label only when it has none
            .map_err(|e| {
                let cause = e.cause;
                let found = if e.file.is_some() {
                    e.to_string()
                } else {
                    format!("{label}: {e}")
                };
                // rung AK.10: the body's `mesh` named, and what to do by whose fault it is
                let adjust = match cause {
                    Cause::Io => {
                        "point `mesh` at an STL file this user can read (a path relative to the \
                         scene's folder), or make the file readable"
                    }
                    Cause::Data => {
                        "export the part again as an STL (binary or ASCII), in metres and the \
                         body's frame, or point `mesh` at one that reads"
                    }
                };
                CheckError::refuse(
                    &body_at(scene, b).key("mesh"),
                    found,
                    "an STL mesh that reads",
                    adjust,
                    cause,
                )
            }),
    )
}

/// A body's mesh read as the start checks read it (its file, or its
/// container's member), the error naming it with its cause; None for a
/// body without a mesh.  The design check's (rung V.7) way in.
#[must_use]
pub fn load_body_mesh(
    scene: &Scene,
    b: &involve_scene::Body,
) -> Option<Result<involve_scene::stl::Mesh, CheckError>> {
    load_mesh(scene, b)
}

/// `proximity.rotate_rows(q, V)`: each row rotated by the quaternion
/// (x, y, z, w) as written, `V + 2 u x (u x V + w V)`.
#[must_use]
pub fn rotate_rows(q: [f64; 4], v: &[V3]) -> Vec<V3> {
    let u = [q[0], q[1], q[2]];
    let w = q[3];
    v.iter()
        .map(|&x| add(x, scale(2.0, cross(u, add(cross(u, x), scale(w, x))))))
        .collect()
}

/// What the start checks found ([`start_checks`]).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Checked {
    /// The events of the first check that refuses the start, and which
    /// check it was; none when the scene may start.
    pub refusal: Option<(Vec<Event>, Refusal)>,
    /// Findings that do not refuse a start (`guide_uncovered`: a guide
    /// spanning a gap in its part, rung V.F).  A run prints them; they are
    /// not written into its files, which are the physics' alone.
    pub warnings: Vec<Event>,
}

/// `check.start_checks(scene)`: `path_invalid`, then `guides_on_mesh`;
/// the events of the first that finds any refuse the start.  Before
/// both, [`stops_opposed`] (rung AF.7): a stop whose faces do not face
/// each other is the scene's error, not an event.  The
/// warnings are `guides_on_mesh`'s (none when `path_invalid` refused).
///
/// # Errors
///
/// A mesh that is missing or does not read, or a guide that cannot be compiled.
pub fn start_checks(scene: &Scene) -> Result<Checked, CheckError> {
    stops_opposed(scene)?;
    let ev = path_invalid(scene)?;
    if !ev.is_empty() {
        return Ok(Checked {
            refusal: Some((ev, Refusal::PathInvalid)),
            warnings: Vec::new(),
        });
    }
    let (ev, warnings) = guides_on_mesh_warned(scene)?;
    if !ev.is_empty() {
        return Ok(Checked {
            refusal: Some((ev, Refusal::GuideOffMesh)),
            warnings,
        });
    }
    Ok(Checked {
        refusal: None,
        warnings,
    })
}

/// Each stop's two faces facing each other at the scene's pose, judged
/// before the guides are held to their meshes (rung AF.7, 1.21.1: the
/// owner's ruling Q5 (a)).  A stop's face whose normal is written flipped
/// points into its part, so `guides_on_mesh` refused it first as
/// `guide_off_mesh`, its numbers saying the guide lies on the mesh to the
/// nanometre and only its `facing_wrong` count naming the cause; the
/// stop's own rule, the tendon model's refusal (`STOP_OPPOSED`, the dot of
/// the two normals in the world at most -0.999), names the field.  The
/// same words and status as the model's (65, `Cause::Data`), so `check`
/// and `run` refuse such a scene alike whichever finds it first.  A stop
/// whose body or face is not there, or whose normal is zero, is left to
/// the model, which refuses it by its own name; a scene of the particle
/// mode, which builds no tendon model and reads no stop, is not judged.
///
/// # Errors
///
/// The first stop whose faces' normals are not opposed.
pub fn stops_opposed(scene: &Scene) -> Result<(), CheckError> {
    let normal = |body: &str, face: &str| {
        let b = scene.body(body)?;
        let g = b
            .guides
            .iter()
            .find(|g| g.name.as_deref() == Some(face) && g.is_face())?;
        let n = involve_geom::pose::unit(g.face_normal()?)?;
        Some(involve_geom::num::matvec(
            &involve_geom::pose::quat_mat(b.quaternion),
            n,
        ))
    };
    if scene.solver.mode != involve_scene::Mode::Tendon {
        return Ok(());
    }
    for (i, s) in scene.scenario.stops.iter().enumerate() {
        if let (Some(na), Some(nb)) = (normal(&s.body_a, &s.face_a), normal(&s.body_b, &s.face_b))
            && dot(na, nb) > involve_geom::consts::STOP_OPPOSED
        {
            // the model's own refusal, path and adjustment (rung AK.10): one text, two places
            return Err(CheckError::data(
                involve_tendon::model::stop_not_opposed(scene, i).to_string(),
            ));
        }
    }
    Ok(())
}

/// A cable's particles ([`particles`]): their positions, arc positions
/// and radii.
pub type Particles = (Vec<V3>, Vec<f64>, Vec<f64>);

/// The particles the particle solver lays a cable as (`check.particles`):
/// its points resampled at the scene's spacing (or its points themselves,
/// `particles`), their arc positions, and each one's radius (the cord's, a
/// knot's bead on the particle nearest its s).
///
/// # Errors
///
/// The cable is more than [`crate::guides::MAX_COUNT`] spacings long.
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
)]
pub fn particles(scene: &Scene, c: &involve_scene::Cable) -> Result<Particles, CheckError> {
    let (x, s) = if c.particles {
        let mut s = vec![0.0];
        let mut acc = 0.0;
        for w in c.points.windows(2) {
            acc += norm(sub(w[1], w[0]));
            s.push(acc);
        }
        (c.points.clone(), s)
    } else {
        resample(&c.points, scene.solver.spacing).ok_or_else(|| {
            // the spacing the cable's length needs to stay within the count (rung AK.10)
            let length: f64 = c.points.windows(2).map(|w| norm(sub(w[1], w[0]))).sum();
            #[expect(
                clippy::cast_precision_loss,
                reason = "MAX_COUNT, a count far below 2^52"
            )]
            let least = length / crate::guides::MAX_COUNT as f64;
            CheckError::refuse(
                &Path::root().key("solver").key("spacing"),
                format!(
                    "cable {}'s points at solver.spacing {:e} m are more than {} particles",
                    c.name,
                    scene.solver.spacing,
                    crate::guides::MAX_COUNT
                ),
                format!(
                    "a spacing that lays each cable in at most {} particles",
                    crate::guides::MAX_COUNT
                ),
                format!(
                    "raise `spacing` to {least:e} m or more (cable {}'s length {length:e} m over \
                     {}), or shorten the cable",
                    c.name,
                    crate::guides::MAX_COUNT
                ),
                Cause::Data,
            )
        })?
    };
    let mut r = vec![c.diameter / 2.0; x.len()];
    if let Json::Array(fs) = &c.features {
        for f in fs {
            if f.get("type").and_then(Json::as_str) != Some("knot") {
                continue;
            }
            let (Some(fs_), Some(d)) = (
                f.get("s").and_then(Json::as_f64),
                f.get("diameter").and_then(Json::as_f64),
            ) else {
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
    Ok((x, s, r))
}

/// `lay.resample(points, spacing)`: particles along a polyline, evenly
/// spaced, the ends kept; `None` when the polyline is more than
/// [`crate::guides::MAX_COUNT`] spacings long (a spacing of 1e-300, a
/// point at 1e308: no count of particles to lay, rung V.2).
#[must_use]
#[expect(
    clippy::cast_sign_loss,
    reason = "the rounded count is in [1, 2^32] here: exact in usize"
)]
#[expect(
    clippy::cast_possible_truncation,
    reason = "the rounded count is in [1, 2^32] here: exact in usize"
)]
#[expect(clippy::cast_precision_loss, reason = "2^32 is exact in f64")]
pub fn resample(points: &[V3], spacing: f64) -> Option<(Vec<V3>, Vec<f64>)> {
    let seg: Vec<f64> = points.windows(2).map(|w| norm(sub(w[1], w[0]))).collect();
    let l = pairwise_sum(&seg);
    // (NaN.max(1.0) is 1, as the saturating cast of before had it)
    let n = py_round(l / spacing).max(1.0);
    if n > crate::guides::MAX_COUNT as f64 {
        return None;
    }
    let n = n as usize;
    let s = np_linspace(0.0, l, n + 1);
    let mut cum = vec![0.0];
    let mut acc = 0.0;
    for v in &seg {
        acc += v;
        cum.push(acc);
    }
    let col = |k: usize| points.iter().map(|p| p[k]).collect::<Vec<f64>>();
    let (c0, c1, c2) = (col(0), col(1), col(2));
    let out = s
        .iter()
        .map(|&si| {
            [
                interp(si, &cum, &c0),
                interp(si, &cum, &c1),
                interp(si, &cum, &c2),
            ]
        })
        .collect();
    Some((out, s))
}

/// `check.path_invalid(scene)`: one event per (cable, body) whose route,
/// as the particle solver will lay it, has a particle closer to the body's
/// surface than its radius by more than the scene's penetration target (or
/// inside it), or a segment crossing the surface.  A scene with no
/// particle cables (every tendon scene) has none.
///
/// # Errors
///
/// A body's mesh that is missing or does not read (the message names it).
///
/// # Panics
///
/// Never: a crossing segment always has its hit (the `expect` says why).
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
)]
#[expect(
    clippy::too_many_lines,
    reason = "one procedure in the order of the original it ports; split, its parts would pass most of its locals between them"
)]
#[expect(
    clippy::cast_sign_loss,
    reason = "counts and indices written into an event or a reply: far below i64::MAX"
)]
#[expect(
    clippy::cast_possible_wrap,
    reason = "counts and indices written into an event or a reply: far below i64::MAX"
)]
#[expect(
    clippy::cast_possible_truncation,
    reason = "counts and indices written into an event or a reply: far below i64::MAX"
)]
pub fn path_invalid(scene: &Scene) -> Result<Vec<Event>, CheckError> {
    // Python loads every body's mesh first (scene_meshes): a mesh that is missing or does
    // not read stops the check there, cables or none
    let mut paths = Vec::new();
    for b in &scene.bodies {
        if let Some(label) = scene.mesh_label(b) {
            if !scene.mesh_exists(b) {
                return Err(CheckError::refuse(
                    &body_at(scene, b).key("mesh"),
                    format!("body {}: its mesh {label} does not exist", b.name),
                    "a mesh file that exists",
                    "point `mesh` at the body's STL (a path relative to the scene's folder, or a \
                     member of its container), or remove `mesh`",
                    Cause::Data,
                ));
            }
            paths.push(b);
        }
    }
    let mut events = Vec::new();
    if scene.cables.is_empty() {
        return Ok(events);
    }
    let tol = scene.solver.penetration_target;
    let mut meshes = Vec::new();
    for b in paths {
        let Some(m) = load_mesh(scene, b) else {
            continue;
        };
        let m = m?;
        let v: Vec<V3> = rotate_rows(b.quaternion, &m.vertices)
            .into_iter()
            .map(|x| add(x, b.position))
            .collect();
        meshes.push((b.name.clone(), MeshQuery::new(v, m.faces)));
    }
    for c in &scene.cables {
        let (x, s, r) = particles(scene, c)?;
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
                .map(|p| {
                    (0..3).all(|k| p[k] >= lo[k] - reach - span && p[k] <= hi[k] + reach + span)
                })
                .collect();
            if !near.iter().any(|&b| b) {
                continue;
            }
            let mut sd: Vec<f64> = mq.query(&x, reach + tol).iter().map(|n| n.sd).collect();
            let mut deep: Vec<bool> = sd.iter().zip(&r).map(|(&d, &ri)| d < ri - tol).collect();
            let seg: Vec<usize> = (0..x.len().saturating_sub(1))
                .filter(|&i| near[i] || near[i + 1])
                .collect();
            let p0: Vec<V3> = seg.iter().map(|&i| x[i]).collect();
            let p1: Vec<V3> = seg.iter().map(|&i| x[i + 1]).collect();
            let hits = mq.segment_hits(&p0, &p1);
            let mut crossing: Vec<usize> = hits.iter().map(|h| seg[h.0]).collect();
            crossing.sort_unstable();
            crossing.dedup();
            if !deep.iter().any(|&d| d) && crossing.is_empty() && near[0] && mq.contains(&x[..1])[0]
            {
                // the whole cable laid inside the body
                deep.fill(true);
                for d in &mut sd {
                    if !d.is_finite() {
                        *d = f64::NEG_INFINITY;
                    }
                }
            }
            let any_deep = deep.iter().any(|&d| d);
            if !any_deep && crossing.is_empty() {
                continue;
            }
            // the first offending segment along the cable: one that crosses, or one ending at
            // a particle that is too deep
            let mut cand: Vec<i64> = crossing
                .first()
                .map(|&c| vec![c as i64])
                .unwrap_or_default();
            if let Some(first) = deep.iter().position(|&d| d) {
                cand.push((first as i64).min(x.len() as i64 - 2));
            }
            let k = cand.iter().copied().min().unwrap_or(0).max(0) as usize;
            let mut detail = vec![
                ("segment".to_string(), Value::Int(k as i64)),
                ("s".into(), Value::Float(s[k])),
                ("s_end".into(), Value::Float(s[(k + 1).min(s.len() - 1)])),
                (
                    "segments_crossing".into(),
                    Value::Int(crossing.len() as i64),
                ),
                (
                    "particles_deep".into(),
                    Value::Int(deep.iter().filter(|&&d| d).count() as i64),
                ),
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
                #[expect(
                    clippy::expect_used,
                    reason = "`crossing` holds the segments of `hits`, so f0's hit is among them"
                )]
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

/// A guide's sample spacing for a deflection `deflection`: the chord whose
/// sag on the guide's least radius of curvature is that deflection,
/// `sqrt(8 R deflection)`, never coarser than the particle spacing
/// (`check.guide_step`; a flat guide is sampled at the particle spacing).
fn guide_step(spacing: f64, deflection: f64, g: &Compiled) -> f64 {
    let r = curvature_radius(g);
    if r.is_finite() {
        py_min(spacing, (8.0 * r * deflection).powf(0.5))
    } else {
        spacing
    }
}

/// `check.helix_along(scene, G)`: a helix's spacing along its groove, the
/// chord whose sag on the helix's own radius is the deflection, never
/// coarser than the particle spacing; None for any other guide.
fn helix_along(spacing: f64, deflection: f64, g: &Compiled) -> Option<f64> {
    (g.code == Code::Helix).then(|| py_min(spacing, (8.0 * g.r * deflection).powf(0.5)))
}

/// How far (as a fraction) the radius a facet pair implies may differ from
/// the guide's circle it is taken to tessellate.  A pair that tessellates
/// a circle of radius r implies exactly r (its chord `h` and its turn
/// `delta` satisfy `h = 2 r sin(delta / 2)`); 20 % leaves room for an
/// uneven division and the STL's float32 vertices, and is far tighter than
/// the factor a crease between unrelated faces lands at.
const RADIUS_MATCH: f64 = 0.2;

/// The largest turn between two facets that is still read as the
/// tessellation of a curved surface (rad): a polygon turning more than 60
/// degrees per side is a hexagon, not an approximation of its circle, so
/// such a pair is a crease of the part (a face meeting a wall) whose
/// "sag" says nothing about the tessellation.
const MAX_TESSELLATION_TURN: f64 = PI / 3.0;

/// One circle a guide's surface is made of, which a mesh tessellates by
/// chords: a radius range (m) and whether the circle is about the guide's
/// own axis (a revolution: its facets' normals keep their component along
/// the axis from one facet to the next) or about a curve (a torus's or a
/// groove's tube, whose facets turn about the tube's centre line).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Circle {
    lo: f64,
    hi: f64,
    about_axis: bool,
}

/// The circles of a guide's patch whose chords make its tessellation's
/// sag (frames: the guide's own, `ax` its axis or normal): a cylinder's
/// radius; a torus's tube and its revolution's radii; a groove's tube,
/// its centre line's revolution and its crest; a plane annulus's bounding
/// circles (the patch reaches the circles where its face meets a bore or a
/// wall, and the mesh's boundary there is that wall's chords); a rim's
/// hole and the cylinder it exits; none for a rectangle, whose plane and
/// straight edges a mesh holds exactly.
fn guide_circles(g: &Compiled) -> Vec<Circle> {
    let mut out = Vec::new();
    let mut push = |lo: f64, hi: f64, about_axis: bool| {
        if lo > 0.0 && hi.is_finite() && hi < HUGE {
            out.push(Circle { lo, hi, about_axis });
        }
    };
    match g.code {
        Code::Cyl => push(g.r, g.r, true),
        Code::Torus => {
            push(g.rm, g.rm, false);
            push(g.r - g.rm, g.r + g.rm, true);
        }
        Code::Helix => {
            push(g.rm, g.rm, false);
            push(g.r - g.rm, g.r + g.rm, true);
            push(g.rin, g.rin, true);
        }
        Code::Annulus => {
            push(g.rin, g.rin, true);
            push(g.rout, g.rout, true);
        }
        Code::Rect => {}
        Code::Rim => {
            push(g.r, g.r, true);
            if g.stype == 1 {
                push(g.sr, g.sr, false);
            }
        }
    }
    out
}

/// Each vertex's faces (compressed rows: vertex v's are
/// `faces[start[v]..start[v + 1]]`, in increasing order): a mesh's
/// adjacency, from which a face's neighbours across its edges are found.
struct VertexFaces {
    start: Vec<usize>,
    faces: Vec<u32>,
}

impl VertexFaces {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a mesh's face, vertex and node indices fit u32 below V.4's size cap (4 G faces is 200 GB of STL)"
    )]
    fn new(n_vertices: usize, faces: &[[u32; 3]]) -> VertexFaces {
        let mut start = vec![0usize; n_vertices + 1];
        for t in faces {
            for &v in t {
                start[v as usize + 1] += 1;
            }
        }
        for i in 0..n_vertices {
            start[i + 1] += start[i];
        }
        let mut fill = start.clone();
        let mut out = vec![0u32; start[n_vertices]];
        for (f, t) in faces.iter().enumerate() {
            for &v in t {
                out[fill[v as usize]] = f as u32;
                fill[v as usize] += 1;
            }
        }
        VertexFaces { start, faces: out }
    }

    fn of(&self, v: u32) -> &[u32] {
        &self.faces[self.start[v as usize]..self.start[v as usize + 1]]
    }
}

/// A face's unit normal from its corners as wound (outward on a mesh that
/// `MeshQuery` has oriented), and twice its area; NaN for a degenerate face.
fn face_normal(t: &[V3; 3]) -> (V3, f64) {
    let c = cross(sub(t[1], t[0]), sub(t[2], t[0]));
    let a2 = norm(c);
    (scale(1.0 / a2, c), a2)
}

/// The chordal deflection of a mesh around a guide, derived from the
/// mesh's own facets (m; 0 where no facet pair tessellates one of the
/// guide's circles): over the faces the guide's samples are nearest
/// to and every face sharing a vertex with one of them (the nearest point
/// of a sample beside a face's boundary is on an edge or a vertex, and
/// the faces across it are as near), every pair of faces across an edge
/// that tessellates one of the guide's circles gives the sag of its
/// chord, and the largest is the patch's deflection (the caller floors it
/// at the scene's declared `mesh_deflection`).
///
/// A pair across an edge turning by `delta` (the angle between the two
/// outward normals), the face `h` high over that edge, implies the circle
/// `R = h / (2 sin(delta / 2))` and the sag `R (1 - cos(delta / 2))`
/// (`2 R sin^2(delta / 4)`, which keeps its digits for a small turn): on
/// a cylinder tessellated in strips, h is the chord between two
/// generators and R is the cylinder's radius exactly.  The pair counts
/// when R is within [`RADIUS_MATCH`] of one of the guide's circles
/// ([`guide_circles`]), the turn is at most [`MAX_TESSELLATION_TURN`],
/// and, for a circle about the guide's axis, both normals have the same
/// component along the axis (within a quarter of the turn: a revolution
/// keeps it, a crease between a face and a wall does not).  Any other pair
/// is the part's own shape, not its tessellation, and is left out: leaving
/// a pair out can only make the deflection smaller and the check stricter.
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
)]
fn facet_deflection(
    mq: &MeshQuery,
    vf: &VertexFaces,
    hit: &[u32],
    circles: &[Circle],
    ax: V3,
) -> f64 {
    let mut faces: Vec<u32> = Vec::with_capacity(hit.len() * 12);
    for &f in hit {
        for &v in &mq.faces[f as usize] {
            faces.extend_from_slice(vf.of(v));
        }
    }
    faces.sort_unstable();
    faces.dedup();
    let mut d = 0.0;
    if circles.is_empty() {
        return d;
    }
    for &f in &faces {
        let fi = f as usize;
        let t = &mq.tri[fi];
        let (nf, a2) = face_normal(t);
        for e in 0..3 {
            let (va, vb) = (mq.faces[fi][e], mq.faces[fi][(e + 1) % 3]);
            let len = norm(sub(t[(e + 1) % 3], t[e]));
            let h = a2 / len;
            for &g in vf.of(va) {
                if g == f || !mq.faces[g as usize].contains(&vb) {
                    continue;
                }
                let (ng, _) = face_normal(&mq.tri[g as usize]);
                let delta = norm(cross(nf, ng)).atan2(dot(nf, ng));
                if !(delta > 0.0 && delta <= MAX_TESSELLATION_TURN && h.is_finite()) {
                    continue;
                }
                let r = h / (2.0 * (delta / 2.0).sin());
                let axial = (dot(nf, ax) - dot(ng, ax)).abs();
                let matches = circles.iter().any(|c| {
                    r >= (1.0 - RADIUS_MATCH) * c.lo
                        && r <= (1.0 + RADIUS_MATCH) * c.hi
                        && (!c.about_axis || axial <= 0.25 * delta)
                });
                if matches {
                    let s = (delta / 4.0).sin();
                    d = py_max(d, 2.0 * r * s * s);
                }
            }
        }
    }
    d
}

/// The share of a guide's samples that must lie on its mesh (within twice
/// the derived deflection) for the guide to pass (the owner's ruling of
/// 2026-11-11, 1.0.0's record): a stop face or a land legitimately spans a notch,
/// a hole or a chamfer of the part, and whether a cord can catch there is
/// the design check's question, not the start check's.  Three 20 degree
/// notches under a full-turn face are 17 % uncovered and pass; a guide
/// moved off its mesh has no sample on it and is refused.  A choice,
/// recorded there; a scene cannot lower it.
pub const MIN_COVERAGE: f64 = 0.75;

/// How near a guide's sample must lie to the mesh to be on it, in
/// deflections: within this many times the deflection derived from the
/// mesh's facets around the guide (at least the scene's declared
/// `mesh_deflection`), and the guide touches its mesh when its nearest
/// sample is within this many declared deflections ([`guide_verdicts`]
/// states the rule and its reason).  The literal of rung V.F, named for
/// `involve limits` (rung D.3 of 1.2.1: `docs/model.md` quotes it);
/// the same value, so no verdict moves.
pub const TOLERANCE_DEFLECTIONS: f64 = 2.0;

/// One guide judged against its body's mesh at one sampling.
#[derive(Clone, Debug)]
struct Judgement {
    /// The samples (body frame).
    x: Vec<V3>,
    /// Each sample's signed distance to the mesh (m; positive outside the
    /// part; NaN with no face).
    sd: Vec<f64>,
    /// Each sample's distance to the mesh (m; +inf with no face).
    off: Vec<f64>,
    /// Whether the sample, moved out along its patch's normal by the
    /// tolerance, lands inside the part (the patch faces the wrong way).
    wrong: Vec<bool>,
    /// The facets' deflection ([`facet_deflection`]).
    facets: f64,
    /// It floored at the declared deflection: the deflection the
    /// tolerance is twice.
    deflection: f64,
}

impl Judgement {
    /// The least sample distance (+inf with no sample).
    fn least(&self) -> f64 {
        self.off.iter().fold(f64::INFINITY, |m, &v| py_min(m, v))
    }
}

/// Samples a guide at the step for `step_deflection` and queries every
/// sample against the mesh: its exact nearest face (no reach: the
/// distance reported is the mesh's, however far), the derived deflection
/// over the faces hit, and the facing test at twice that deflection.
#[expect(
    clippy::cast_sign_loss,
    reason = "a face index of a u32-indexed mesh, from its own nearest query"
)]
#[expect(
    clippy::cast_possible_truncation,
    reason = "a face index of a u32-indexed mesh, from its own nearest query"
)]
fn judge(
    mq: &MeshQuery,
    vf: &VertexFaces,
    g: &Compiled,
    spacing: f64,
    declared: f64,
    step_deflection: f64,
) -> Result<Judgement, SampleError> {
    let (x, n) = sample(
        g,
        guide_step(spacing, step_deflection, g),
        helix_along(spacing, step_deflection, g),
    )?;
    let near: Vec<_> = x.iter().map(|&p| mq.nearest(p, f64::INFINITY)).collect();
    let sd: Vec<f64> = near
        .iter()
        .map(|q| if q.sd.is_finite() { q.sd } else { f64::NAN })
        .collect();
    let off: Vec<f64> = sd
        .iter()
        .map(|d| {
            if d.is_finite() {
                d.abs()
            } else {
                f64::INFINITY
            }
        })
        .collect();
    let mut hit: Vec<u32> = near
        .iter()
        .filter(|q| q.face >= 0)
        .map(|q| q.face as u32)
        .collect();
    hit.sort_unstable();
    hit.dedup();
    let facets = facet_deflection(mq, vf, &hit, &guide_circles(g), g.ax);
    let deflection = py_max(facets, declared);
    let tol = TOLERANCE_DEFLECTIONS * deflection;
    let wrong = n
        .iter()
        .enumerate()
        .map(|(k, nk)| {
            // (at a concave corner the moved sample stays on the wall: ~0)
            nk.iter().all(|v| v.is_finite())
                && off[k] <= tol
                && mq
                    .nearest(add(x[k], scale(2.0 * tol, *nk)), f64::INFINITY)
                    .sd
                    < -tol
        })
        .collect();
    Ok(Judgement {
        x,
        sd,
        off,
        wrong,
        facets,
        deflection,
    })
}

/// Where a guide's uncovered samples are, as a person reads it: for a
/// round guide (a cylinder, a torus, an annulus, a rim: their samples lie
/// on circles about the guide's axis) the arcs of azimuth they span, in
/// degrees from the guide's reference direction `e1` toward `e2`
/// (right-handed about its axis), an arc being a run of the patch's
/// sampled azimuths each with an uncovered sample; for a helix (whose turns
/// share azimuths) and a rectangle, the share of the patch.
#[expect(
    clippy::cast_precision_loss,
    reason = "an angle in microradians (|a| < 7e6) and sample counts: exact both ways"
)]
#[expect(
    clippy::cast_possible_truncation,
    reason = "an angle in microradians (|a| < 7e6) and sample counts: exact both ways"
)]
fn uncovered_extent(g: &Compiled, x: &[V3], uncovered: &[bool]) -> String {
    let n_unc = uncovered.iter().filter(|&&u| u).count();
    let share = format!(
        "{:.1} % of the patch",
        100.0 * n_unc as f64 / x.len().max(1) as f64
    );
    if !matches!(g.code, Code::Cyl | Code::Torus | Code::Annulus | Code::Rim) {
        return share;
    }
    // each sample's azimuth, quantised to a microradian so that the samples
    // of one angle (an annulus's rings, a cylinder's rows) share it whatever
    // their rounding
    let q = |p: V3| {
        let d = sub(p, g.p);
        let a = dot(d, g.e2).atan2(dot(d, g.e1));
        let a = if a < 0.0 { a + 2.0 * PI } else { a };
        (a * 1e6).round() as i64
    };
    let mut az: Vec<(i64, bool)> = x.iter().zip(uncovered).map(|(&p, &u)| (q(p), u)).collect();
    az.sort_unstable();
    // one entry per azimuth: uncovered when any of its samples is
    let mut cols: Vec<(i64, bool)> = Vec::with_capacity(az.len());
    for (a, u) in az {
        match cols.last_mut() {
            Some(last) if last.0 == a => last.1 |= u,
            _ => cols.push((a, u)),
        }
    }
    if g.aspan >= crate::guides::FULL && cols.iter().all(|c| c.1) {
        return format!("the whole turn ({share})");
    }
    let mut runs: Vec<(i64, i64)> = Vec::new();
    let mut open: Option<i64> = None;
    for (k, &(a, u)) in cols.iter().enumerate() {
        match (u, open) {
            (true, None) => open = Some(a),
            (false, Some(s)) => {
                runs.push((s, cols[k - 1].0));
                open = None;
            }
            _ => {}
        }
    }
    if let (Some(s), Some(&(last, _))) = (open, cols.last()) {
        runs.push((s, last));
    }
    // a full-turn patch's runs at 0 and 360 degrees are one arc across 0
    let wraps = cols.first().is_some_and(|c| c.1) && cols.last().is_some_and(|c| c.1);
    if g.aspan >= crate::guides::FULL
        && runs.len() > 1
        && wraps
        && let (Some(first), Some(last)) = (runs.first().copied(), runs.pop())
    {
        runs[0] = (last.0, first.1);
    }
    let deg = |a: i64| a as f64 * 1e-6 * 180.0 / PI;
    let arcs: Vec<String> = runs
        .iter()
        .map(|&(s, e)| format!("{:.1}-{:.1} deg", deg(s), deg(e)))
        .collect();
    format!("{} ({share})", arcs.join(", "))
}

/// `guides_on_mesh(scene)` (rung V.F): one `guide_off_mesh` event per
/// guide not on the mesh its body references, judged against that mesh's
/// own tessellation (the rule is [`guide_verdicts`]').  The detail: the
/// guide's index, name and kind, where the event points (body frame,
/// rounded to the nanometre; [`GuideVerdict::at`]) and that sample's
/// distance, the least distance, how many samples there are, how many are
/// on the mesh, how many are inside the part beyond the tolerance, how
/// many face the wrong way, the derived deflection and the tolerance
/// (twice it).
///
/// # Errors
///
/// As [`guide_verdicts`].
pub fn guides_on_mesh(scene: &Scene) -> Result<Vec<Event>, CheckError> {
    Ok(guides_on_mesh_warned(scene)?.0)
}

/// [`guides_on_mesh`]'s refusals, and its warnings: one `guide_uncovered`
/// event per guide that passes with samples off its mesh (a notch, a hole
/// or a chamfer the patch spans), naming the guide, how many samples are
/// uncovered and where (`uncovered_extent`); one `guide_not_resampled`
/// per guide whose dense resampling would pass [`DENSE_MAX`] (rung V.4),
/// naming the count.  A warning never refuses a start.
///
/// # Errors
///
/// As [`guide_verdicts`].
#[expect(
    clippy::cast_possible_wrap,
    reason = "counts and indices written into an event or a reply: far below i64::MAX"
)]
pub fn guides_on_mesh_warned(scene: &Scene) -> Result<(Vec<Event>, Vec<Event>), CheckError> {
    let (mut refused, mut warned) = (Vec::new(), Vec::new());
    for v in guide_verdicts(scene)? {
        let head = |v: &GuideVerdict| -> Vec<(String, Value)> {
            vec![
                ("guide".into(), Value::Int(v.guide as i64)),
                (
                    "name".into(),
                    v.name.clone().map_or(Value::None, Value::Str),
                ),
                ("kind".into(), Value::Str(v.kind.clone())),
            ]
        };
        if let Some(k) = v.not_resampled {
            let mut detail = head(&v);
            detail.extend([
                (
                    "samples".into(),
                    if k == usize::MAX {
                        Value::Str("more than usize".into())
                    } else {
                        Value::Int(k as i64)
                    },
                ),
                ("most".into(), Value::Int(DENSE_MAX as i64)),
            ]);
            warned.push(Event {
                t: 0.0,
                monitor: "guide_not_resampled".into(),
                cable: None,
                body: Some(v.body.clone()),
                detail,
            });
        }
        if !v.on_mesh {
            let mut detail = head(&v);
            detail.extend([
                ("distance".into(), Value::Float(v.distance)),
                ("at".into(), Value::Floats(v.at.map(round9).to_vec())),
                ("least".into(), Value::Float(v.least)),
                ("samples".into(), Value::Int(v.samples as i64)),
                ("samples_on".into(), Value::Int(v.samples_on as i64)),
                ("samples_inside".into(), Value::Int(v.samples_inside as i64)),
                ("facing_wrong".into(), Value::Int(v.facing_wrong as i64)),
                ("deflection".into(), Value::Float(v.deflection)),
                ("tolerance".into(), Value::Float(v.tolerance)),
            ]);
            refused.push(Event {
                t: 0.0,
                monitor: "guide_off_mesh".into(),
                cable: None,
                body: Some(v.body.clone()),
                detail,
            });
        } else if let Some(extent) = &v.uncovered {
            let mut detail = head(&v);
            detail.extend([
                (
                    "uncovered".into(),
                    Value::Int((v.samples - v.samples_on) as i64),
                ),
                ("samples".into(), Value::Int(v.samples as i64)),
                ("where".into(), Value::Str(extent.clone())),
                ("tolerance".into(), Value::Float(v.tolerance)),
            ]);
            warned.push(Event {
                t: 0.0,
                monitor: "guide_uncovered".into(),
                cable: None,
                body: Some(v.body.clone()),
                detail,
            });
        }
    }
    Ok((refused, warned))
}

/// One guide's verdict from [`guide_verdicts`] (distances in metres, the
/// body's frame).
#[derive(Clone, Debug, PartialEq)]
pub struct GuideVerdict {
    /// The body.
    pub body: String,
    /// The guide's index in the body's list.
    pub guide: usize,
    /// The guide's name, if it has one.
    pub name: Option<String>,
    /// The guide's kind as the scene writes it.
    pub kind: String,
    /// How many samples were judged (the dense resampling's, when made).
    pub samples: usize,
    /// How many are on the mesh: within the tolerance of it.
    pub samples_on: usize,
    /// How many are inside the part by more than the tolerance (material
    /// in front of the guide: a cord there would meet it first).
    pub samples_inside: usize,
    /// The least sample distance to the mesh (+inf with no face).
    pub least: f64,
    /// The greatest (+inf with no face).
    pub worst: f64,
    /// Where a refusal points: the deepest sample inside the part when one
    /// is beyond the tolerance, else the farthest sample when too few are
    /// on the mesh or none touches it, else the first sample facing the
    /// wrong way.
    pub at: V3,
    /// That sample's distance to the mesh.
    pub distance: f64,
    /// Samples facing the wrong way.
    pub facing_wrong: usize,
    /// The largest chordal sag of the facet pairs around the guide that
    /// tessellate one of its circles (0 when none does: a flat patch with
    /// straight edges, or a mesh finer than its sampling can see).
    pub facets: f64,
    /// The deflection derived from the mesh's facets around the guide:
    /// `facets` floored at the scene's declared `mesh_deflection`.
    pub deflection: f64,
    /// Twice the derived deflection: the reach of "on the mesh" (the least
    /// distance is held within twice the declared deflection).
    pub tolerance: f64,
    /// Where the samples off the mesh (outside the part) are, when some are
    /// (`uncovered_extent`).
    pub uncovered: Option<String>,
    /// Whether the guide passes.
    pub on_mesh: bool,
    /// The samples the dense resampling would have taken, when it was not
    /// made because they pass [`DENSE_MAX`] (rung V.4; `usize::MAX` for a
    /// count past `usize`): the guide is judged at its first step.
    pub not_resampled: Option<usize>,
}

/// The most samples the dense resampling of one guide takes (2^22, about
/// 4.2 million: some 0.55 GB at the 131 bytes a judged sample holds, as
/// V.F's verifier measured).  A guide on its mesh never needs it: the
/// golden set's largest guide is judged on 312,000 samples at its first
/// step, and a guide that needs the dense step touches nowhere at the
/// first; past it, the guide is judged at the first step (refused: it
/// touches nowhere) with a `guide_not_resampled` warning naming the count.
pub const DENSE_MAX: usize = 1 << 22;

/// Every guide of the scene judged against the mesh its body references,
/// in the scene's order (bodies, then guides).  Each guide's patch is
/// sampled and every sample's exact signed distance to the mesh found
/// (body frame: guides and mesh file are both written there, so the
/// verdict does not depend on the pose).  A tessellation's vertices lie on
/// the true surface and its facets stray from it by at most its chordal
/// deflection, so with D the deflection derived from the facets the
/// samples are nearest to (`facet_deflection`, floored at the scene's
/// declared `mesh_deflection` d) a sample is ON the mesh within 2 D of
/// it, and a guide passes when
///
/// - it touches the mesh: its LEAST sample distance is within 2 d (a guide
///   moved off its face touches nowhere);
/// - it is covered: at least [`MIN_COVERAGE`] of its samples are on;
/// - nothing is in front of it: no sample is inside the part by more than
///   2 D;
/// - it faces the right way: where the patch has a normal, a sample moved
///   out along it by twice the tolerance is not inside the part.
///
/// The samples off the mesh outside the part are the patch spanning a gap
/// in the part, reported by [`guides_on_mesh_warned`] as a warning.
///
/// The sampling: the guide's step for d (`sqrt(8 R d)` on its least radius
/// of curvature R, the particle spacing at most).  On a mesh coarser than
/// declared (D > d) a curved patch's samples can all fall between the
/// vertices, so a guide that touches nowhere at that step is sampled again
/// at the step for `d^2 / (4 D)`: a sample then lies within half a step of
/// a vertex row in each direction, where a chord of sag D is within d of
/// its circle, so a guide truly on its mesh has a sample within 2 d of it.
///
/// # Errors
///
/// A body's mesh that is missing or does not read, or a guide that cannot be compiled.
pub fn guide_verdicts(scene: &Scene) -> Result<Vec<GuideVerdict>, CheckError> {
    if !scene.bodies.iter().any(|b| !b.guides.is_empty()) {
        return Ok(Vec::new());
    }
    let declared = scene.mesh_deflection.ok_or_else(|| {
        CheckError::refuse(
            &Path::root().key("mesh_deflection"),
            "nothing (the field is missing): guides_on_mesh: the scene has guides but no \
             mesh_deflection (Python: float(None))",
            "the meshes' chordal deflection (m), the floor guides_on_mesh judges a guide's \
             distance to its mesh against",
            "add the field `mesh_deflection`: the deflection the meshes were exported at (m); \
             `involve guides MESH` prints the one it infers from a mesh",
            Cause::Data,
        )
    })?;
    let sp = scene.solver.spacing;
    let mut out = Vec::new();
    for (bi, b) in scene.bodies.iter().enumerate() {
        if b.guides.is_empty() {
            continue;
        }
        let m = load_mesh(scene, b).ok_or_else(|| {
            CheckError::refuse(
                &body_at(scene, b).key("mesh"),
                format!(
                    "nothing: guides_on_mesh: bodies[{bi}]({}) has guides but no mesh",
                    b.name
                ),
                "a mesh for a body with guides (guides_on_mesh holds each guide to it)",
                "add `mesh`: the body's STL, in metres and its frame, or remove its `guides`",
                Cause::Data,
            )
        })??;
        let mj = MeshJudge::new(&m.vertices, &m.faces);
        for (i, g) in b.guides.iter().enumerate() {
            let mut v = mj.verdict(g, sp, declared).map_err(|e| {
                // the guide as the scene reader names a field
                // (`bodies[2](drum).guides[0](top)`); the sampler's two refusals, an aperture with
                // no outer radius and a guide out of all proportion to the step, each its fix
                // (rung AK.10)
                let at = body_at(scene, b).key("guides").item(i, g.name.as_deref());
                let (at, adjust) = if e.0.contains("radius_out") {
                    (
                        at.key("radius_out"),
                        "add the field `radius_out`: the outer radius of the face the hole is in \
                         (m)",
                    )
                } else {
                    (
                        at,
                        "bring the guide's extent, radius or angle span to its part's size (m and \
                         rad: a millimetre written as a metre is 1000 times it), or raise \
                         `solver.spacing`",
                    )
                };
                CheckError::refuse(
                    &at,
                    e.0,
                    "a guide the start check can sample at the scene's spacing",
                    adjust,
                    Cause::Data,
                )
            })?;
            v.body.clone_from(&b.name);
            v.guide = i;
            out.push(v);
        }
    }
    Ok(out)
}

/// A mesh ready to judge guides on (rung AK.2 of 1.25.0): its hierarchy
/// and each vertex's facets, built once.  [`MeshJudge::verdict`] is
/// [`guide_verdicts`]' per-mesh core, the one rule the start check and the
/// fitter (`crate::fit`) both judge a guide by.
pub struct MeshJudge {
    mq: MeshQuery,
    vf: VertexFaces,
}

impl MeshJudge {
    /// The mesh's query structures, from its vertices and facets (the
    /// body's frame).
    #[must_use]
    pub fn new(vertices: &[V3], faces: &[[u32; 3]]) -> Self {
        let mq = MeshQuery::from_arrays(vertices, faces);
        let vf = VertexFaces::new(mq.vertices.len(), &mq.faces);
        Self { mq, vf }
    }

    /// How many samples the first pass of [`MeshJudge::verdict`] makes of
    /// `g` at the particle spacing `sp` and the declared deflection
    /// `declared`, reckoned without making them (`None` when the guide
    /// cannot be sampled, or the count passes `usize`): the fitter
    /// (`crate::fit`, rung AK.4) withholds a candidate past [`DENSE_MAX`]
    /// before it is judged, so a mesh's patch the size of a field, at a
    /// float32 deflection, is said rather than sampled out of memory.
    #[must_use]
    pub fn first_samples(g: &Guide, sp: f64, declared: f64) -> Option<usize> {
        let cg = compile(g);
        sample_count(
            &cg,
            guide_step(sp, declared, &cg),
            helix_along(sp, declared, &cg),
        )
    }

    /// One guide judged on this mesh by [`guide_verdicts`]' rule, at the
    /// particle spacing `sp` and the declared deflection `declared`; its
    /// `body` is empty and its `guide` 0 (the caller's to set).
    ///
    /// # Errors
    ///
    /// A guide whose samples cannot be made.
    #[expect(
        clippy::many_single_char_names,
        reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
    )]
    #[expect(
        clippy::cast_precision_loss,
        reason = "counts, indices and whole turns far below 2^53: exact in f64"
    )]
    pub fn verdict(&self, g: &Guide, sp: f64, declared: f64) -> Result<GuideVerdict, SampleError> {
        let (mq, vf) = (&self.mq, &self.vf);
        let cg = compile(g);
        let mut j = judge(mq, vf, &cg, sp, declared, declared)?;
        let mut not_resampled = None;
        if j.least() > TOLERANCE_DEFLECTIONS * declared
            && j.deflection > declared
            && curvature_radius(&cg).is_finite()
        {
            let dense = declared * declared / (4.0 * j.deflection);
            // the dense sampling's size before it is made (rung V.4): a
            // guide far from a coarse mesh asks for millions of samples
            // (V.F's verifier: 20.6 M, 2.7 GB for one cylinder 0.1 mm
            // off); past DENSE_MAX it is judged at the first step, where
            // it touches nowhere and is refused, and a warning says so
            let wanted = sample_count(&cg, guide_step(sp, dense, &cg), helix_along(sp, dense, &cg));
            match wanted {
                Some(k) if k <= DENSE_MAX => {
                    j = judge(mq, vf, &cg, sp, declared, dense)?;
                }
                k => not_resampled = Some(k.unwrap_or(usize::MAX)),
            }
        }
        let n = j.x.len();
        let tol = TOLERANCE_DEFLECTIONS * j.deflection;
        let least = j.least();
        let on: Vec<bool> = j.off.iter().map(|&o| o <= tol).collect();
        let inside: Vec<bool> = j.sd.iter().map(|&d| d < -tol).collect();
        let uncovered: Vec<bool> = on.iter().zip(&inside).map(|(&o, &i)| !o && !i).collect();
        let samples_on = on.iter().filter(|&&o| o).count();
        let samples_inside = inside.iter().filter(|&&i| i).count();
        // the first largest, an infinite distance counting as the largest
        let key = |v: f64| if v.is_finite() { v } else { 1e300 };
        let mut k = 0;
        for q in 1..n {
            if key(j.off[q]) > key(j.off[k]) {
                k = q;
            }
        }
        let worst = j.off.get(k).copied().unwrap_or(0.0);
        let touches = least <= TOLERANCE_DEFLECTIONS * declared;
        let covered = samples_on as f64 >= MIN_COVERAGE * n as f64;
        let any_wrong = j.wrong.iter().any(|&w| w);
        let on_mesh = n == 0 || (touches && covered && samples_inside == 0 && !any_wrong);
        let w = if samples_inside > 0 {
            // the deepest: the first least signed distance
            let mut d = 0;
            for q in 1..n {
                if j.sd[q] < j.sd[d] || j.sd[d].is_nan() {
                    d = q;
                }
            }
            d
        } else if (!touches || !covered) || !any_wrong {
            k
        } else {
            j.wrong.iter().position(|&w| w).unwrap_or(k)
        };
        let any_uncovered = uncovered.iter().any(|&u| u);
        Ok(GuideVerdict {
            body: String::new(),
            guide: 0,
            name: g.name.clone(),
            kind: g.kind().into(),
            samples: n,
            samples_on,
            samples_inside,
            least,
            worst,
            at: j.x.get(w).copied().unwrap_or([f64::NAN; 3]),
            distance: j.off.get(w).copied().unwrap_or(0.0),
            facing_wrong: j.wrong.iter().filter(|&&w| w).count(),
            facets: j.facets,
            deflection: j.deflection,
            tolerance: tol,
            uncovered: any_uncovered.then(|| uncovered_extent(&cg, &j.x, &uncovered)),
            on_mesh,
            not_resampled,
        })
    }
}

/// Python's `round(x, 9)`: the double nearest the decimal rounded to nine
/// places (correctly rounded both ways; a tie at nine places cannot occur
/// for a binary fraction, so the rounding rule never decides).
#[must_use]
pub fn round9(x: f64) -> f64 {
    if !x.is_finite() {
        return x;
    }
    format!("{x:.9}").parse().unwrap_or(x)
}

#[cfg(test)]
mod tests {
    /// Rung AN.4 (2.0.0's item 3): the start checks of a scene with no cord
    /// (the ladder's two `cordless_*` cases) pass with no event: the route
    /// check has no cord to judge, and the guides' check runs as for any
    /// scene.
    #[test]
    fn a_scene_with_no_cord_passes_its_start_checks_with_no_cord_row() {
        for case in ["cordless_driven_arm", "cordless_spring_pendulum"] {
            let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../tests/cases")
                .join(case)
                .join("scene.json");
            let Ok(sc) = involve_scene::Scene::load(&p) else {
                panic!("{case}: does not read")
            };
            assert!(sc.tendons.as_ref().is_some_and(|t| t.cables.is_empty()));
            assert!(
                super::path_invalid(&sc).is_ok_and(|ev| ev.is_empty()),
                "{case}: path_invalid"
            );
            let Ok(c) = super::start_checks(&sc) else {
                panic!("{case}: the start checks")
            };
            assert!(c.refusal.is_none() && c.warnings.is_empty(), "{case}");
        }
    }

    /// `body_at` (AK.10's verifier's note 3, its test AK.11's verifier's
    /// note 4): the scene's own body at its index; a clone of it, not the
    /// same object, by its name at the same index; a body the scene does not
    /// hold, by its name and no index (never index 0).
    #[test]
    fn body_at_finds_by_identity_else_by_name_else_names_it_without_an_index() {
        let Ok(sc) = involve_scene::Scene::parse(
            // rung AN.7: version 19, which reads bodies alone (through AN.6 version 3, the
            // particle solver's, version 19's reader having refused them); a free body there
            // gives its inertia
            r#"{"involve_scene": 19, "bodies": [
                {"name": "Frame", "kind": "fixed"},
                {"name": "Arm", "kind": "free", "mass": 1,
                 "inertia": [[0.001, 0, 0], [0, 0.001, 0], [0, 0, 0.001]]}]}"#,
            None,
        ) else {
            panic!("the scene reads");
        };
        let own = &sc.bodies[1];
        assert_eq!(super::body_at(&sc, own).to_string(), "bodies[1](Arm)");
        let clone = own.clone();
        assert!(!std::ptr::eq(own, &raw const clone));
        assert_eq!(super::body_at(&sc, &clone).to_string(), "bodies[1](Arm)");
        let mut stranger = own.clone();
        stranger.name = "Ghost".to_string();
        assert_eq!(super::body_at(&sc, &stranger).to_string(), "bodies(Ghost)");
    }

    /// The fitter's bound on a groove's chord (rung AK.6) is this file's
    /// bound on a tessellation's turn, so a helix the fitter takes from a
    /// drum's sharp chords is one whose facets the start check reads as its
    /// tessellation (a change to either is a change to both).
    #[test]
    fn a_grooves_chord_bound_is_the_start_checks_tessellation_bound() {
        assert_eq!(
            involve_geom::fit::HELIX_CHORD_TURN.to_bits(),
            super::MAX_TESSELLATION_TURN.to_bits()
        );
    }
}
