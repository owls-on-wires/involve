//! The fitter's verdict (rung AK.2 of 1.25.0): the patches
//! `involve_geom::fit` proposes for a mesh, each written as the `guides[]`
//! entry a user would paste, read back by the scene's own reader, and
//! judged on the mesh it came from by the start check's own rule
//! ([`MeshJudge::verdict`], `guide_verdicts`' per-mesh core).  A guide that
//! rule does not pass is withheld, never printed: what `involve guides`
//! prints is what `involve check` takes.
//!
//! The judgement is the one a scene holding the printed guides would get:
//! its `mesh_deflection` the deflection printed beside them (inferred, or
//! given), its particle spacing the format's default (read from the
//! reader, not restated here).

use std::fmt::Write as _;

use involve_geom::V3;
use involve_geom::fit::{Count, Cover, Fit, HelixLine, Patch, Range, Shape, Unfitted, fit};
use involve_geom::num::{dot, norm, scale, sub};
use involve_scene::Scene;
use involve_scene::guides::Guide;
use involve_scene::stl::Mesh;
use involve_scene::validate::DEFLECTION;

use crate::check::{GuideVerdict, MeshJudge};
use crate::event::{Event, Value};
use crate::guides::{Code, Compiled, compile, sample, sample_count};

/// A patch that passed: its name, its `guides[]` entry and its verdict.
#[derive(Clone, Debug)]
pub struct Kept {
    /// Its generated name (`<kind>-<k>`, k its 1-based place in the list).
    pub name: String,
    /// The patch.
    pub patch: Patch,
    /// The `guides[]` entry, JSON text on one line.
    pub entry: String,
    /// The start check's verdict on it.
    pub verdict: GuideVerdict,
}

/// A patch the start check's rule did not pass, and why.
#[derive(Clone, Debug)]
pub struct Withheld {
    /// The patch.
    pub patch: Patch,
    /// The entry it would have printed as (named `withheld-<k>`).
    pub entry: String,
    /// Why: the verdict's numbers, or the reader's refusal.
    pub why: String,
}

/// What the fitter gives for a mesh, judged.
#[derive(Clone, Debug)]
pub struct Guides {
    /// The guides that pass, in the printed order.
    pub kept: Vec<Kept>,
    /// The candidates withheld.
    pub withheld: Vec<Withheld>,
    /// The `mesh_deflection` the guides were judged at (m).
    pub deflection: f64,
    /// Whether it was inferred from the mesh (not given).
    pub inferred: bool,
    /// Whether an inferred deflection is a curved patch's sagitta (false: a
    /// mesh of flats alone, and it is the float32 term or the format's
    /// least bound).
    pub curved: bool,
    /// What the fitter found no kind for.
    pub unfitted: Vec<Unfitted>,
    /// Every patch the fitter found, whatever `--kinds` keeps (rung AK.7):
    /// `involve guides` asks of them whether the whole mesh is one body
    /// `shape`.  That question is the command's (`involve_cli::guides`),
    /// not this crate's: no start check, solver or output names a body's
    /// shape (`crates/scene/tests/shapes.rs` holds it).
    pub patches: Vec<Patch>,
    /// The mesh's facet count, which the patches must cover whole, and
    /// whether the facets close (rung AK.7, attempt 3: a shape is offered
    /// for a closed mesh only).  Closedness is found only where a shape
    /// could be offered at all (no unfitted region, three or six surface
    /// patches), so the largest mesh's budget pays no sort of its edges;
    /// elsewhere it reads `false`.
    pub cover: Cover,
}

/// A number as JSON: Rust's shortest form that reads back to the same
/// double.
fn num(x: f64) -> String {
    if x.is_finite() {
        format!("{x:?}")
    } else {
        "null".into()
    }
}

fn vec3(v: V3) -> String {
    format!("[{}, {}, {}]", num(v[0]), num(v[1]), num(v[2]))
}

/// A patch as a `guides[]` entry named `name`: the format's fields, a
/// range written only when it is not the whole turn.
#[must_use]
#[expect(
    clippy::too_many_lines,
    reason = "one arm a kind, each its fields in the format's order"
)]
pub fn entry(p: &Patch, name: &str) -> String {
    let mut s = format!(
        "{{\"kind\": \"{}\", \"name\": \"{}\"",
        p.shape.kind(),
        name.replace('\\', "\\\\").replace('"', "\\\"")
    );
    let mut put = |k: &str, v: String| {
        let _ = write!(s, ", \"{k}\": {v}");
    };
    let range = |put: &mut dyn FnMut(&str, String), a: Range| {
        if let Some((a0, a1)) = a {
            put("a0", num(a0));
            put("a1", num(a1));
        }
    };
    match &p.shape {
        Shape::Cylinder {
            point,
            axis,
            reference,
            radius,
            length,
            a,
            ..
        } => {
            put("point", vec3(*point));
            put("axis", vec3(*axis));
            put("ref", vec3(*reference));
            put("radius", num(*radius));
            put("z0", num(0.0));
            put("z1", num(*length));
            range(&mut put, *a);
        }
        Shape::Annulus {
            point,
            normal,
            reference,
            radius_in,
            radius_out,
        } => {
            put("point", vec3(*point));
            put("normal", vec3(*normal));
            put("ref", vec3(*reference));
            put("radius_in", num(*radius_in));
            put("radius_out", num(*radius_out));
        }
        Shape::Rectangle {
            point,
            normal,
            u,
            u1,
            v1,
        } => {
            put("point", vec3(*point));
            put("normal", vec3(*normal));
            put("u", vec3(*u));
            put("u0", num(0.0));
            put("u1", num(*u1));
            put("v0", num(0.0));
            put("v1", num(*v1));
        }
        Shape::Circle {
            point,
            axis,
            reference,
            radius,
            a,
        } => {
            put("point", vec3(*point));
            put("axis", vec3(*axis));
            put("ref", vec3(*reference));
            put("radius_major", num(*radius));
            put("radius_minor", num(0.0));
            range(&mut put, *a);
        }
        Shape::Line {
            point,
            axis,
            length,
        } => {
            put("point", vec3(*point));
            put("axis", vec3(*axis));
            put("radius_major", num(0.0));
            put("radius_minor", num(0.0));
            put("z0", num(0.0));
            put("z1", num(*length));
        }
        Shape::Fillet {
            point,
            axis,
            reference,
            radius,
            length,
            b,
        } => {
            put("point", vec3(*point));
            put("axis", vec3(*axis));
            put("ref", vec3(*reference));
            put("radius_major", num(0.0));
            put("radius_minor", num(*radius));
            put("z0", num(0.0));
            put("z1", num(*length));
            if let Some((b0, b1)) = b {
                put("b0", num(*b0));
                put("b1", num(*b1));
            }
        }
        Shape::Torus {
            point,
            axis,
            reference,
            radius_major,
            radius_minor,
            a,
            b,
        } => {
            put("point", vec3(*point));
            put("axis", vec3(*axis));
            put("ref", vec3(*reference));
            put("radius_major", num(*radius_major));
            put("radius_minor", num(*radius_minor));
            range(&mut put, *a);
            if let Some((b0, b1)) = b {
                put("b0", num(*b0));
                put("b1", num(*b1));
            }
        }
        Shape::Aperture {
            point,
            normal,
            radius,
            radius_out,
        } => {
            put("point", vec3(*point));
            put("normal", vec3(*normal));
            put("radius", num(*radius));
            put("radius_out", num(*radius_out));
        }
        Shape::Rim {
            point,
            axis,
            reference,
            radius,
            a,
            plane_point,
            plane_normal,
        } => {
            put("point", vec3(*point));
            put("axis", vec3(*axis));
            put("ref", vec3(*reference));
            put("radius", num(*radius));
            range(&mut put, *a);
            put(
                "surface",
                format!(
                    "{{\"type\": \"plane\", \"point\": {}, \"normal\": {}}}",
                    vec3(*plane_point),
                    vec3(*plane_normal)
                ),
            );
        }
        Shape::Helix {
            point,
            axis,
            reference,
            radius,
            groove_radius,
            pitch,
            hand,
            phase,
            extent,
            length,
        } => {
            put("point", vec3(*point));
            put("axis", vec3(*axis));
            put("ref", vec3(*reference));
            put("radius", num(*radius));
            put("groove_radius", num(*groove_radius));
            put("z0", num(0.0));
            put("z1", num(*length));
            put("pitch", num(*pitch));
            put("hand", num(*hand));
            put("phase", num(*phase));
            put("extent", num(*extent));
        }
    }
    s.push('}');
    s
}

/// A scene holding `entries` as its one body's guides, at `deflection`:
/// what a user pasting them gets, read by the scene's reader and held to
/// the format's rules by its validator, as `involve check` holds it before
/// any guide is judged on a mesh (rung AK.4, attempt 2: a guide's numbers
/// are bounded by `validate::GUIDE` while the STL reader takes vertices
/// far past it, so a patch of a mesh that straddles the bound read back
/// whole, was judged on its mesh, printed, and `check` then refused it).
/// The scene is the format's own version (rung AN.7; through AN.6 version
/// 3, read by the old reader, the new one having refused bodies alone).
///
/// # Errors
///
/// The reader's or the validator's refusal, in its words (the field's
/// path, the bound, the value found).
pub fn scene_with(entries: &[&str], deflection: f64) -> Result<Scene, String> {
    let text = format!(
        "{{\"involve_scene\": {}, \"mesh_deflection\": {}, \"bodies\": [{{\"name\": \"Part\", \
         \"kind\": \"fixed\", \"guides\": [{}]}}]}}",
        involve_scene::FORMAT_VERSION,
        num(deflection),
        entries.join(", ")
    );
    let sc = Scene::parse(&text, None).map_err(|e| format!("the scene reader refuses it: {e}"))?;
    sc.validate()
        .map_err(|e| format!("the scene format refuses it: {e}"))?;
    Ok(sc)
}

/// The guide `entry` is, as the reader reads it, and the scene's spacing.
fn read_guide(entry: &str, deflection: f64) -> Result<(Guide, f64), String> {
    let sc = scene_with(&[entry], deflection)?;
    let spacing = sc.solver.spacing;
    sc.bodies
        .into_iter()
        .next()
        .and_then(|b| b.guides.into_iter().next())
        .map(|g| (g, spacing))
        .ok_or_else(|| "the scene reader read no guide".into())
}

/// A reader's refusal of a withheld candidate with its one-guide scene's
/// path (`bodies[0](Part).guides[0](withheld-3).point[2]`) said as the
/// patch it is, by kind and facet count (`the face of 2 facets, its
/// point[2]`): the scene is the judge's own, not the user's, so its body
/// and its provisional name are nothing the user can find (AK.4's third
/// verifier's note 5, rung AK.13b: the name repeated across withheld lines
/// and could read as a printed guide's).
fn unnamed(why: &str, provisional: &str, p: &Patch) -> String {
    let at = format!("bodies[0](Part).guides[0]({provisional})");
    let patch = format!("the {} of {}", p.shape.kind(), count_words(p.count));
    why.replace(&format!("{at}."), &format!("{patch}, its "))
        .replace(&at, &patch)
}

/// Why a verdict refuses, in its own numbers.
fn why(v: &GuideVerdict) -> String {
    format!(
        "the start check's rule refuses it: least distance {:.3e} m, {} of {} samples within {:.3e} \
         m, {} inside the part, {} facing the wrong way",
        v.least, v.samples_on, v.samples, v.tolerance, v.samples_inside, v.facing_wrong
    )
}

/// The deflection the guides are judged at: the fitter's, held inside the
/// format's bound (`DEFLECTION`'s open least value: a mesh of flats alone
/// near its origin infers a float32 term that can fall under it).
fn declared(d: f64) -> f64 {
    if d > DEFLECTION.lo {
        d
    } else {
        2.0 * DEFLECTION.lo
    }
}

/// The most samples the start check's first pass may make of one candidate
/// before the fitter withholds it unjudged (rung AK.4): four times the
/// check's own [`DENSE_MAX`](crate::check::DENSE_MAX), so a cylinder of
/// 65536 sides judged at its float32 floor (about 5.8 M samples, 2.5 GB
/// and 43 s in release, measured at AK.4) is judged, and a facet a
/// kilometre wide at that deflection, which the STL reader takes (1e12
/// samples), is withheld and said.  Measured at AK.4, a sample costs 130
/// B (a face 2 m square, 44 M samples, 5.8 GB) to 430 B (that cylinder),
/// so one judgement at the bound takes some 2 to 7 GB; the face 2 m
/// square is past it and withheld (a reference mesh's, `r26`'s plane).
pub const FIT_SAMPLES_MAX: usize = 1 << 24;

/// Every candidate judged on the mesh by the start check's rule at the
/// deflection `deflection`: the ones that pass, named in their order, and
/// the ones withheld ([`judge_at_most`] at [`FIT_SAMPLES_MAX`]).
#[must_use]
pub fn judge(mesh: &Mesh, candidates: &[Patch], deflection: f64) -> (Vec<Kept>, Vec<Withheld>) {
    judge_at_most(mesh, candidates, deflection, FIT_SAMPLES_MAX)
}

/// [`judge`], a candidate whose first sampling passes `most` samples
/// withheld before any is made (the `guides` fuzz target passes a bound
/// libFuzzer's time and memory limits hold).
#[must_use]
pub fn judge_at_most(
    mesh: &Mesh,
    candidates: &[Patch],
    deflection: f64,
    most: usize,
) -> (Vec<Kept>, Vec<Withheld>) {
    let mj = MeshJudge::new(&mesh.vertices, &mesh.faces);
    let d = declared(deflection);
    let (mut kept, mut withheld): (Vec<Kept>, Vec<Withheld>) = (Vec::new(), Vec::new());
    for p in candidates {
        // judged under the name its entry prints with if withheld, never a
        // kept guide's name it would have taken (AK.4's verifier's note 5,
        // ruled for AK.7), and a refusal's path names the patch by kind
        // and facet count, not by that provisional name (rung AK.13b,
        // [`unnamed`]); a kept one is written again under its own (the
        // verdict does not read the name)
        let provisional = format!("withheld-{}", withheld.len() + 1);
        let e = entry(p, &provisional);
        let verdict = read_guide(&e, d).and_then(|(g, spacing)| {
            // a candidate whose first pass alone passes `most` samples is
            // withheld before any is made (rung AK.4: a facet a kilometre
            // wide, which the STL reader takes, at a float32 deflection
            // asked for 1e12 of them; the fuzz target `guides`)
            match MeshJudge::first_samples(&g, spacing, d) {
                Some(k) if k <= most => {}
                k => {
                    return Err(format!(
                        "its first sampling would make {} samples, past the {most} the fitter \
                         judges (involve limits: fit.patch_samples_most): a patch too large for its \
                         deflection",
                        k.map_or_else(|| "more than usize's".to_string(), |k| k.to_string())
                    ));
                }
            }
            mj.verdict(&g, spacing, d)
                .map_err(|e| format!("its samples cannot be made: {}", e.0))
        });
        match verdict {
            Ok(v) if v.on_mesh => {
                let name = format!("{}-{}", p.shape.kind(), kept.len() + 1);
                kept.push(Kept {
                    entry: entry(p, &name),
                    name,
                    patch: p.clone(),
                    verdict: v,
                });
            }
            Ok(v) => withheld.push(Withheld {
                patch: p.clone(),
                entry: e,
                why: why(&v),
            }),
            Err(w) => withheld.push(Withheld {
                patch: p.clone(),
                entry: e,
                why: unnamed(&w, &provisional, p),
            }),
        }
    }
    (kept, withheld)
}

/// Why a mesh's guides are not printed (rung AK.4, the owner's ruling 1
/// on AK.2's verifier's note 1): the deflection inferred for it is past
/// the format's bound, so no scene could hold the guides it would print.
#[derive(Clone, Debug, PartialEq)]
pub struct Unbounded {
    /// The deflection inferred (m).
    pub deflection: f64,
    /// Whether it is the float32 floor `2 U32 |p|max` (no curved patch's
    /// sagitta above it).
    pub floor: bool,
}

impl std::fmt::Display for Unbounded {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // only the remedy that moves the source (AK.4 attempt 1's
        // verifier, note 2: a coarse curve's sagitta is no nearer the
        // bound for a mesh moved to its origin)
        let (source, remedy) = if self.floor {
            (
                "the float32 floor 2 U32 |p|max, the mesh's farthest vertex being that far from \
                 its origin",
                "give one with --deflection D, or export the mesh nearer its body's origin",
            )
        } else {
            (
                "a curved patch's chordal sagitta",
                "give one with --deflection D (its coarse curves then print as faces), or export \
                 the mesh with a finer chordal tolerance",
            )
        };
        write!(
            f,
            "the inferred mesh_deflection {:e} m ({source}) is past the format's bound of {:e} m \
             (involve limits: DEFLECTION); {remedy}",
            self.deflection, DEFLECTION.hi
        )
    }
}

/// The mesh fitted (`involve_geom::fit`) and every patch of a kind in
/// `kinds` (all of them when empty) judged ([`judge`]), so the names count
/// the printed guides only; `deflection`, when given, is the tolerance.
///
/// # Errors
///
/// An inferred deflection past [`DEFLECTION`]'s bound ([`Unbounded`]): a
/// mesh far from its origin infers the float32 floor, `2 U32 |p|max`, and
/// at 100 km that is 2e-2 m (AK.2's verifier's note 1).
pub fn guides(mesh: &Mesh, deflection: Option<f64>, kinds: &[&str]) -> Result<Guides, Unbounded> {
    guides_at_most(mesh, deflection, kinds, FIT_SAMPLES_MAX)
}

/// [`guides`], each candidate judged by [`judge_at_most`] with `most`.
///
/// # Errors
///
/// As [`guides`].
pub fn guides_at_most(
    mesh: &Mesh,
    deflection: Option<f64>,
    kinds: &[&str],
    most: usize,
) -> Result<Guides, Unbounded> {
    let Fit {
        patches,
        deflection: d,
        inferred,
        curved,
        unfitted,
    } = fit(&mesh.vertices, &mesh.faces, deflection);
    if inferred && (d.is_nan() || d > DEFLECTION.hi) {
        return Err(Unbounded {
            deflection: d,
            floor: !curved,
        });
    }
    let chosen: Vec<Patch> = patches
        .iter()
        .filter(|p| kinds.is_empty() || kinds.contains(&p.shape.kind()))
        .cloned()
        .collect();
    let (kept, withheld) = judge_at_most(mesh, &chosen, d, most);
    let surfaces = patches
        .iter()
        .filter(|p| matches!(p.count, Count::Facets(_)))
        .count();
    let cover = if unfitted.is_empty() && matches!(surfaces, 3 | 6) {
        Cover::of(&mesh.faces)
    } else {
        Cover {
            facets: mesh.faces.len(),
            closed: false,
        }
    };
    Ok(Guides {
        kept,
        withheld,
        deflection: declared(d),
        inferred,
        curved,
        unfitted,
        cover,
        patches,
    })
}

/// A patch's count as `involve guides` prints it: `96 facets`, `48 edges`,
/// `1 facet`.
#[must_use]
pub fn count_words(c: Count) -> String {
    match c {
        // one facet, one edge (AK.4 attempt 1's verifier, note 3)
        Count::Facets(1) => "1 facet".into(),
        Count::Edges(1) => "1 edge".into(),
        Count::Facets(n) => format!("{n} facets"),
        Count::Edges(n) => format!("{n} edges"),
    }
}

/// The most samples of a refused guide [`hints`] measures against each
/// fitted patch (rung AK.5): the guide resampled at the particle spacing,
/// the step doubled until its count is at most this, so a face a metre
/// square is not measured at millions of points against every face the
/// mesh has.  4096 = 2^12 points bound a patch's misplacement to well
/// under its own size, which is the distance printed to one figure.
pub const HINT_SAMPLES: usize = 1 << 12;

/// What `involve check` says after a `guide_off_mesh` event (rung AK.5 of
/// 1.25.0, the batch's item 3): the patch of the guide's kind the fitter
/// finds nearest it on its body's mesh, or that none is near.
#[derive(Clone, Debug)]
pub struct Hint {
    /// The body.
    pub body: String,
    /// The guide's index in the body's list.
    pub guide: usize,
    /// The guide's name, if it has one.
    pub name: Option<String>,
    /// The guide's kind.
    pub kind: String,
    /// How far off the guide is (m): its samples' largest distance to the
    /// fitted patch when one is near, else the event's `distance` (where
    /// the start check's refusal points).
    pub off: f64,
    /// The reach of "near" (m): half the diagonal of the guide's samples'
    /// bounding box, the guide's own size; a patch farther than that is
    /// another feature, not the one the guide was meant for.
    pub near: f64,
    /// The nearest fitted patch within `near`, its entry named as the
    /// guide.
    pub fitted: Option<Kept>,
    /// Why no patch of the kind was fitted on the mesh at all (the
    /// fitter's refusal), when it gave none.
    pub unfitted: Option<String>,
    /// Whether the guide lies on the fitted patch's surface and its range
    /// runs past the patch (rung AK.13b, AK.5's verifier's note 3: 8-mesh's
    /// `bar` with `z1` 0.05 runs past the post's end): then `off` is how
    /// far, and the line says the range overruns rather than the place.
    pub overrun: bool,
}

/// `x` to `dec` decimals with its trailing zeros (and a bare point)
/// trimmed, `-0` as `0`: `0.015000` is `0.015`, `1.0000` is `1`.
fn fixed(x: f64, dec: usize) -> String {
    let mut s = format!("{x:.dec$}");
    if s.contains('.') {
        while s.ends_with('0') {
            s.pop();
        }
        if s.ends_with('.') {
            s.pop();
        }
    }
    if s == "-0" { "0".into() } else { s }
}

/// The decimals that resolve `step`: `ceil(-log10(step))`, held in 0 to
/// 17 (a double's digits).
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "clamped to 0..=17 first"
)]
fn decimals(step: f64) -> usize {
    let d = -step.log10();
    if d.is_finite() {
        d.ceil().clamp(0.0, 17.0) as usize
    } else {
        6
    }
}

/// A shape's words after "has": the fields that place it, lengths and
/// points at `dl` decimals, directions at `dd`.  A cylinder's or a bore's
/// point is left to the entry printed after the line (the batch's own
/// example names its radius and axis only); a circle's, a torus's, an
/// aperture's and a rim's centre is said, being what tells one apart
/// from its twin on the part's other side.
#[expect(
    clippy::too_many_lines,
    reason = "one arm a kind, each its placing fields, side by side"
)]
fn shape_words(s: &Shape, dl: usize, dd: usize) -> String {
    let l = |x: f64| fixed(x, dl);
    let v = |x: V3, d: usize| {
        format!(
            "({}, {}, {})",
            fixed(x[0], d),
            fixed(x[1], d),
            fixed(x[2], d)
        )
    };
    match s {
        Shape::Cylinder { radius, axis, .. } => {
            format!("radius {} about {}", l(*radius), v(*axis, dd))
        }
        Shape::Annulus {
            point,
            normal,
            radius_in,
            radius_out,
            ..
        } => format!(
            "radius_in {} and radius_out {} about {} through {}",
            l(*radius_in),
            l(*radius_out),
            v(*normal, dd),
            v(*point, dl)
        ),
        Shape::Rectangle { point, normal, .. } => {
            format!("normal {} through {}", v(*normal, dd), v(*point, dl))
        }
        Shape::Circle {
            point,
            radius,
            axis,
            ..
        } => format!(
            "radius_major {} about {} at {}",
            l(*radius),
            v(*axis, dd),
            v(*point, dl)
        ),
        Shape::Line { point, axis, .. } => {
            format!("direction {} through {}", v(*axis, dd), v(*point, dl))
        }
        Shape::Fillet {
            point,
            radius,
            axis,
            ..
        } => format!(
            "radius_minor {} along {} through {}",
            l(*radius),
            v(*axis, dd),
            v(*point, dl)
        ),
        Shape::Torus {
            point,
            radius_major,
            radius_minor,
            axis,
            ..
        } => format!(
            "radius_major {} and radius_minor {} about {} at {}",
            l(*radius_major),
            l(*radius_minor),
            v(*axis, dd),
            v(*point, dl)
        ),
        Shape::Aperture {
            point,
            radius,
            normal,
            ..
        } => format!(
            "radius {} about {} at {}",
            l(*radius),
            v(*normal, dd),
            v(*point, dl)
        ),
        Shape::Rim {
            point,
            radius,
            axis,
            ..
        } => format!(
            "radius {} about {} at {}",
            l(*radius),
            v(*axis, dd),
            v(*point, dl)
        ),
        Shape::Helix {
            point,
            radius,
            groove_radius,
            pitch,
            axis,
            ..
        } => format!(
            "radius {}, groove_radius {} and pitch {} about {} through {}",
            l(*radius),
            l(*groove_radius),
            l(*pitch),
            v(*axis, dd),
            v(*point, dl)
        ),
    }
}

/// A shape's size: its largest length field (m), the scale its
/// directions are resolved against.
fn shape_size(s: &Shape) -> f64 {
    match s {
        Shape::Cylinder { radius, length, .. } | Shape::Fillet { radius, length, .. } => {
            radius.max(*length)
        }
        Shape::Annulus { radius_out, .. } | Shape::Aperture { radius_out, .. } => *radius_out,
        Shape::Rectangle { u1, v1, .. } => u1.max(*v1),
        Shape::Circle { radius, .. } | Shape::Rim { radius, .. } => *radius,
        Shape::Line { length, .. } => *length,
        Shape::Torus {
            radius_major,
            radius_minor,
            ..
        } => radius_major + radius_minor,
        Shape::Helix {
            radius,
            groove_radius,
            length,
            ..
        } => (radius + groove_radius).max(*length),
    }
}

impl Hint {
    /// The line `involve check` prints after the event: "guide `bar` is
    /// 1.0e-3 m off its mesh; the cylinder fitted there has radius 0.015
    /// about (0, 1, 0)".  The patch's lengths are rounded at the decimal
    /// of the tolerance it was judged at, its directions at that tolerance
    /// over its size, trailing zeros trimmed.
    #[must_use]
    pub fn line(&self) -> String {
        let who = self.name.as_ref().map_or_else(
            || format!("guide {}", self.guide),
            |n| format!("guide `{n}`"),
        );
        let head = format!("{who} is {:.1e} m off its mesh", self.off);
        let kind = &self.kind;
        match (&self.fitted, &self.unfitted) {
            (Some(k), _) if self.overrun => {
                let tol = k.verdict.tolerance;
                let dl = decimals(tol);
                let dd = decimals(tol / shape_size(&k.patch.shape));
                format!(
                    "{head}; the guide's range runs {:.1e} m past the {} fitted there, which has \
                     {}",
                    self.off,
                    k.patch.shape.kind(),
                    shape_words(&k.patch.shape, dl, dd)
                )
            }
            (Some(k), _) => {
                let tol = k.verdict.tolerance;
                let dl = decimals(tol);
                let dd = decimals(tol / shape_size(&k.patch.shape));
                format!(
                    "{head}; the {} fitted there has {}",
                    k.patch.shape.kind(),
                    shape_words(&k.patch.shape, dl, dd)
                )
            }
            (None, Some(why)) => format!("{head}; no {kind} is fitted on its mesh: {why}"),
            // "kept", not "fitted" (AK.5's verifier's note 5, rung AK.13b): a
            // patch the fitter found there and the start check's rule withheld
            // (L5's face `top`) is fitted all the same, and not offered
            (None, None) if self.near.is_finite() => format!(
                "{head}; no {kind} is kept within {:.1e} m of it (the guide's own size)",
                self.near
            ),
            (None, None) => format!("{head}; no {kind} is kept on its mesh"),
        }
    }

    /// The hint as a JSON object (`involve check --json`'s
    /// `guide_off_mesh` list): the body, the guide's index, name and
    /// kind, `off` and `near` (m), `fitted` the entry (or null) and
    /// `says` the line.
    #[must_use]
    pub fn json(&self) -> String {
        format!(
            "{{\"body\": {}, \"guide\": {}, \"name\": {}, \"kind\": {}, \"off\": {}, \"near\": {}, \
             \"fitted\": {}, \"says\": {}}}",
            jstr(&self.body),
            self.guide,
            self.name.as_deref().map_or_else(|| "null".into(), jstr),
            jstr(&self.kind),
            num(self.off),
            num(self.near),
            self.fitted
                .as_ref()
                .map_or_else(|| "null".into(), |k| k.entry.clone()),
            jstr(&self.line())
        )
    }
}

/// A JSON string literal.
fn jstr(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            c if (c as u32) < 0x20 => {
                let _ = write!(o, "\\u{:04x}", c as u32);
            }
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

/// `x`'s distance to a compiled patch's surface (m): its axial and
/// in-plane extents clamped when `clamp` (else its whole unbounded
/// surface, rung AK.13b), its angle ranges never (a patch is measured as
/// the whole turn of its surface); a helix's the distance from its
/// groove's tube about its centre line over its z range (rung AK.6), its
/// extent not clamped.
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the geometry (a point x, its offset d, height h, in-plane s and t)"
)]
fn surface_distance(g: &Compiled, x: V3, clamp: bool) -> f64 {
    let d = sub(x, g.p);
    let h = dot(d, g.ax);
    let rho = norm(sub(d, scale(h, g.ax)));
    // with `clamp` false the extents are not clamped either: the distance
    // to the patch's whole surface, of which an overrun is told (rung
    // AK.13b)
    let out = |v: f64, lo: f64, hi: f64| {
        if clamp {
            (lo - v).max(v - hi).max(0.0)
        } else {
            0.0
        }
    };
    match g.code {
        Code::Cyl => (rho - g.r).hypot(out(h, g.z0, g.z1)),
        Code::Torus => ((rho - g.r).hypot(h) - g.rm).abs(),
        Code::Annulus => h.hypot(out(rho, g.rin, g.rout)),
        Code::Rect => {
            let (s, t) = (dot(d, g.e1), dot(d, g.e2));
            h.hypot(out(s, g.u0, g.u1)).hypot(out(t, g.v0, g.v1))
        }
        Code::Rim => {
            let across = if g.stype == 0 {
                dot(sub(x, g.sp), g.sn)
            } else {
                let e = sub(x, g.sp);
                norm(sub(e, scale(dot(e, g.sn), g.sn))) - g.sr
            };
            (rho - g.r).hypot(across)
        }
        Code::Helix => {
            let line = HelixLine {
                point: g.p,
                axis: g.ax,
                e1: g.e1,
                radius: g.r,
                k: g.hand * g.pitch / std::f64::consts::TAU,
                phase: g.phase,
                z: (g.z0, g.z1),
            };
            (line.distance(x, clamp) - g.rm).abs()
        }
    }
}

/// The guide's samples for [`hints`]: at the spacing `sp`, the step
/// doubled until there are at most [`HINT_SAMPLES`] (empty when it cannot
/// be sampled).
fn hint_samples(g: &Compiled, sp: f64) -> Vec<V3> {
    let mut step = sp;
    for _ in 0..64 {
        match sample_count(g, step, None) {
            Some(n) if n <= HINT_SAMPLES => {
                return sample(g, step, None).map(|(x, _)| x).unwrap_or_default();
            }
            Some(_) => step *= 2.0,
            None => return Vec::new(),
        }
    }
    Vec::new()
}

/// Half the diagonal of the points' bounding box (+inf with none).
fn half_diagonal(x: &[V3]) -> f64 {
    if x.is_empty() {
        return f64::INFINITY;
    }
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for p in x {
        for k in 0..3 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    0.5 * norm(sub(hi, lo))
}

/// One hint per event (rung AK.5), `None` for an event that is not a
/// `guide_off_mesh`: each refused guide's body's mesh fitted once, as
/// `involve guides MESH` fits it (its inferred deflection, the kinds
/// refused on that body), and the kept patch of the guide's kind whose
/// surface lies nearest the guide's samples (their largest distance to
/// it, [`HINT_SAMPLES`] at most) named when it is within the guide's own
/// size.  A mesh that does not read gives no hint (the start checks read
/// it already, so it does).
#[must_use]
pub fn hints(scene: &Scene, events: &[Event]) -> Vec<Option<Hint>> {
    let off: Vec<Option<(usize, usize, f64)>> = events
        .iter()
        .map(|e| {
            if e.monitor != "guide_off_mesh" {
                return None;
            }
            let bi = scene
                .bodies
                .iter()
                .position(|b| Some(&b.name) == e.body.as_ref())?;
            let gi = match e.get("guide")? {
                Value::Int(i) => usize::try_from(*i).ok()?,
                _ => return None,
            };
            scene.bodies[bi].guides.get(gi)?;
            // where the event points, the distance there: the least is no
            // measure of a guide half on its mesh and half inside the part
            // (L5's lock shims: 8.7e-12 m least, 1.9e-4 m where it points)
            let distance = e
                .get("distance")
                .and_then(Value::as_f64)
                .unwrap_or(f64::NAN);
            Some((bi, gi, distance))
        })
        .collect();
    let mut fitted: Vec<(usize, Option<Result<Guides, Unbounded>>)> = Vec::new();
    for &(bi, _, _) in off.iter().flatten() {
        if fitted.iter().any(|(b, _)| *b == bi) {
            continue;
        }
        let b = &scene.bodies[bi];
        let mut kinds: Vec<&str> = off
            .iter()
            .flatten()
            .filter(|(b2, _, _)| *b2 == bi)
            .map(|&(_, gi, _)| b.guides[gi].kind())
            .collect();
        kinds.sort_unstable();
        kinds.dedup();
        let g = crate::check::load_body_mesh(scene, b)
            .and_then(Result::ok)
            .map(|m| guides(&m, None, &kinds));
        fitted.push((bi, g));
    }
    off.iter()
        .map(|o| {
            let &(bi, gi, distance) = o.as_ref()?;
            let b = &scene.bodies[bi];
            let g = &b.guides[gi];
            let found = fitted.iter().find(|(b2, _)| *b2 == bi)?.1.as_ref()?;
            let cg = compile(g);
            let x = hint_samples(&cg, scene.solver.spacing);
            let near = half_diagonal(&x);
            let mut hint = Hint {
                body: b.name.clone(),
                guide: gi,
                name: g.name.clone(),
                kind: g.kind().into(),
                off: distance,
                near,
                fitted: None,
                unfitted: None,
                overrun: false,
            };
            let (kept, d0) = match found {
                Ok(f) => (&f.kept, f.deflection),
                Err(u) => {
                    hint.unfitted = Some(u.to_string());
                    return Some(hint);
                }
            };
            // the samples' largest distance to a point set, NaN as far
            let largest = |f: &dyn Fn(V3) -> f64| {
                x.iter().map(|&p| f(p)).fold(0.0_f64, |a, e| {
                    if e.is_nan() { f64::INFINITY } else { a.max(e) }
                })
            };
            let mut best: Option<(f64, bool, &Kept)> = None;
            for k in kept.iter().filter(|k| k.patch.shape.kind() == g.kind()) {
                let Ok((pg, _)) = read_guide(&k.entry, d0) else {
                    continue;
                };
                let pc = compile(&pg);
                let d = largest(&|p| surface_distance(&pc, p, true));
                // on the patch's surface, its extents not clamped, within
                // the tolerance it was judged at, and past it clamped: the
                // guide's range overruns the patch by `d` (rung AK.13b), a
                // patch offered however far the overrun reaches, since the
                // surface it lies on is the one it was meant for
                let on = largest(&|p| surface_distance(&pc, p, false)) <= k.verdict.tolerance;
                let over = on && d > k.verdict.tolerance;
                if !x.is_empty() && (d <= near || over) && best.is_none_or(|(bd, _, _)| d < bd) {
                    best = Some((d, over, k));
                }
            }
            if let Some((d, over, k)) = best {
                let name = g.name.clone().unwrap_or_else(|| k.name.clone());
                hint.off = d;
                hint.overrun = over;
                hint.fitted = Some(Kept {
                    name: name.clone(),
                    patch: k.patch.clone(),
                    entry: entry(&k.patch, &name),
                    verdict: k.verdict.clone(),
                });
            }
            Some(hint)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{Compiled, compile, decimals, fixed, read_guide, surface_distance};

    /// A guide entry compiled, as [`super::hints`] compiles a kept patch's.
    fn compiled(entry: &str) -> Option<Compiled> {
        read_guide(entry, 1e-6).ok().map(|(g, _)| compile(&g))
    }

    #[test]
    fn numbers_are_trimmed_at_the_decimals_their_step_resolves() {
        assert_eq!(decimals(9.0e-6), 6);
        assert_eq!(decimals(1e-3), 3);
        assert_eq!(decimals(3.0e-4), 4);
        assert_eq!(decimals(2.0), 0);
        assert_eq!(fixed(0.015_000_000_043_951_193, 6), "0.015");
        assert_eq!(fixed(1.0, 4), "1");
        assert_eq!(fixed(-1e-61, 4), "0");
        assert_eq!(fixed(-0.25, 4), "-0.25");
        assert_eq!(fixed(12.0, 0), "12");
    }

    /// Each kind's distance from points whose distance is known: on the
    /// surface 0, off it by the offset, past an axial or in-plane end by
    /// the hypotenuse.
    #[test]
    fn a_points_distance_to_each_kind_of_patch() {
        let near = |a: f64, b: f64| (a - b).abs() <= 1e-12;
        let cyl = compiled(
            r#"{"kind": "cylinder", "point": [0, 0, 0], "axis": [0, 0, 1], "radius": 0.01, "z0": 0, "z1": 0.02}"#,
       ).unwrap();
        assert!(near(surface_distance(&cyl, [0.01, 0.0, 0.01], true), 0.0));
        assert!(near(
            surface_distance(&cyl, [0.011, 0.0, 0.01], true),
            0.001
        ));
        assert!(near(
            surface_distance(&cyl, [0.0, 0.013, 0.024], true),
            0.005
        ));
        let ring = compiled(
            r#"{"kind": "face", "point": [0, 0, 0], "normal": [0, 0, 1], "radius_in": 0.01, "radius_out": 0.02}"#,
       ).unwrap();
        assert!(near(surface_distance(&ring, [0.0, 0.015, 0.0], true), 0.0));
        assert!(near(
            surface_distance(&ring, [0.0, 0.015, 0.002], true),
            0.002
        ));
        assert!(near(
            surface_distance(&ring, [0.0, 0.006, 0.003], true),
            0.005
        ));
        let rect = compiled(
            r#"{"kind": "face", "point": [0, 0, 0], "normal": [0, 0, 1], "u": [1, 0, 0], "u0": 0, "u1": 0.01, "v0": 0, "v1": 0.01}"#,
       ).unwrap();
        assert!(near(
            surface_distance(&rect, [0.005, 0.005, 0.001], true),
            0.001
        ));
        assert!(near(
            surface_distance(&rect, [0.013, 0.005, 0.004], true),
            0.005
        ));
        let torus = compiled(
            r#"{"kind": "edge", "point": [0, 0, 0], "axis": [0, 0, 1], "radius_major": 0.02, "radius_minor": 0.003}"#,
       ).unwrap();
        assert!(near(surface_distance(&torus, [0.023, 0.0, 0.0], true), 0.0));
        assert!(near(
            surface_distance(&torus, [0.0, 0.02, 0.005], true),
            0.002
        ));
        let rim = compiled(
            r#"{"kind": "rim", "point": [0, 0, 0], "axis": [0, 0, 1], "radius": 0.01, "surface": {"type": "plane", "point": [0, 0, 0.005], "normal": [0, 0, 1]}}"#,
       ).unwrap();
        assert!(near(surface_distance(&rim, [0.01, 0.0, 0.005], true), 0.0));
        assert!(near(
            surface_distance(&rim, [0.013, 0.0, 0.009], true),
            0.005
        ));
        // a helix (rung AK.6): its centre line at a quarter turn is (0,
        // 0.01, 0.001); along the inward radial from it the tube is 1 mm
        // off, then 3 mm off its centre (the next turn is 5 mm away); past
        // its lower end the end of its centre line is the nearest
        let helix = compiled(
            r#"{"kind": "helix", "point": [0, 0, 0], "axis": [0, 0, 1], "radius": 0.01, "groove_radius": 0.001, "z0": 0, "z1": 0.02, "pitch": 0.004, "hand": 1, "phase": 0, "extent": 1}"#,
       ).unwrap();
        assert!(near(
            surface_distance(&helix, [0.0, 0.009, 0.001], true),
            0.0
        ));
        assert!(near(
            surface_distance(&helix, [0.0, 0.007, 0.001], true),
            0.002
        ));
        assert!(near(
            surface_distance(&helix, [0.01, 0.0, -0.003], true),
            0.002
        ));
    }
}
