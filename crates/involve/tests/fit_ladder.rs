//! The fit ladder (rung AK.1, 1.25.0's item 4; the owner's Q1 (a)): meshes
//! generated from their parameters, whose analytic patches are therefore
//! known exactly, against `involve guides MESH --json`, the fitter that
//! turns a facetted CAD export into ready `guides[]` entries.  Committed red
//! before the fitter exists, as ground rule 3 says a capability enters.
//!
//! **A case** is a folder `tests/fixtures/fit/<name>/` holding `params.json` (the
//! part's parameters and its pose) and a value in [`CASES`]: its `runs`
//! derive, from `params.json` alone, each run's [`Shape`] for
//! `involve-testkit`'s `meshgen` and the patches the fitter must return:
//! each one's kind, its fields as the scene format names them, and its
//! count (`facets` for a surface patch, `edges` for a curve: a sharp edge's
//! or a rim's mesh edges), with tolerances derived from the parameters.
//! `fit_folders_and_cases_match_one_for_one` holds the folders and
//! [`CASES`] equal.
//!
//! **The rules the derivations state** (`.external`-free: the batch's
//! decisions, the owner's rulings Q3 to Q5 on 1.25.0's plan):
//!
//! - a run of facets turning by less than [`CURVE_DIHEDRAL`] (0.5 rad,
//!   OCCT `BRepMesh`'s default angular deflection) from one to the next is a
//!   curve's chords; more is a sharp edge, unless a `--deflection` is given,
//!   which then is the tolerance: chords whose sagitta passes it are faces
//!   (the prism's second run: 6 sides at half their sagitta);
//! - every sharp edge is printed (`edge`, `radius_minor` 0: straight with
//!   `radius_major` 0, or round about its circle's axis), except where a
//!   bore meets a face: that exit is a `rim`, and only that;
//! - a face whose boundary is round is a `face` annulus; any other is a
//!   `face` rectangle, the least-area rectangle about the face (compared by
//!   containing the face's hull and by its area, so any of several equally
//!   small ones passes); a round hole in a non-round face is an `aperture`
//!   (`radius_out` the nearest outer boundary) beside that rectangle, on
//!   the same facets;
//! - a helical sweep's section arc of at least `MIN_ARC_CHORDS` chords,
//!   each turning under the start check's tessellation bound (pi / 3, even
//!   past [`CURVE_DIHEDRAL`]: a helicoid strip is no face), concave and
//!   straddling the inward radial, is a `helix` (rung AK.6, the owner's Q10
//!   (a): the groove's tube, its extent the arc's half-angle, no crest).
//!
//! **The comparison** is geometric, never the numbers one writer chose: an
//! axis up to its sign, a cylinder's `point` anywhere on its axis and its
//! two end circles as a set, an angle range by the 3-D directions of its
//! ends and middle (so neither `ref` nor the axis's sign matters).  Lengths
//! are held within `tol_len`: the largest chord sagitta of the run's curved
//! features (`r (1 - cos(phi / 2))`, phi the step: a facetted radius is
//! anywhere from `r cos(phi / 2)` to `r`) plus `2 U32 |p|max` (each stored
//! vertex is within `U32 |p|` of its surface, `meshgen::f32_bound`, and a
//! fitted number differences two of them); directions within `tol_len /
//! L_min`, `L_min` the run's shortest mesh edge.
//!
//! **The fitter's document** (the contract AK.3's command implements):
//! `involve guides MESH --json [--deflection D]` prints one JSON object,
//! `guides` (the entries), `mesh_deflection` (inferred, or the one given)
//! and `patches` (one a guide, in its order: `name`, `kind`, `facets` or
//! `edges`, `residual`).
//!
//! **Red.**  A case on [`RED`] is compared but its patch rows do not fail:
//! they say `red`, and the test prints whether they would all hold (`red
//! (holds)`: the case may leave RED at its rung).  The command itself must
//! run on it (exit 0, a document): that row keeps its state, so a fitter
//! that crashes on a red case fails.  Until rung AK.2 the command did not
//! exist and a red case was held by its refusal (`unknown command
//! "guides"`, exit 64); since then the fitter runs on every case, and a
//! case leaves RED only by its rung, when its rows hold.  Since rung AK.3
//! RED is empty between rungs (the grooved coil entered on it at AK.6 and
//! left in the same rung): every case's rows must hold, and
//! `each_fit_case_prints_the_same_bytes_twice` holds each run's output to
//! the same bytes on a second run.
//!
//! **The oracle's own check**: every derived patch, written as a guide of a
//! fixed body whose mesh is the run's STL, passes `involve check`'s
//! `guides_on_mesh` (`every_derived_patch_is_on_its_mesh`), so a
//! derivation that put a patch off the part fails before any fitter is
//! judged against it.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    reason = "a test crate: a failed test is a panic (clippy.toml exempts #[test] functions, this its helpers)"
)]
#![expect(
    clippy::too_many_lines,
    reason = "a match a patch form (seven) or a case's derivation, side by side so each reads against the others"
)]
#![expect(
    clippy::many_single_char_names,
    reason = "the geometry's symbols as its derivations name them (radii r, heights h, counts n m k)"
)]

use std::f64::consts::{PI, TAU};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use involve_geom::consts::REF_FALLBACK_X;
use involve_scene::json::{DumpOptions, Json, dumps, loads};
use involve_testkit::meshgen::{self, GenMesh, Pose, Shape, U32};

type V3 = [f64; 3];

const TWO_PI: f64 = 2.0 * PI;
/// An angle range at least this wide is the whole turn (the guides' `FULL`).
const FULL: f64 = TWO_PI - 1e-12;

/// The dihedral under which neighbouring facets are a curve's chords
/// without a `--deflection` (the owner's Q3 (a)): OCCT `BRepMesh`'s default
/// angular deflection, 0.5 rad.  A hexagonal prism's 60 degrees (1.047 rad)
/// is above it: six faces.
const CURVE_DIHEDRAL: f64 = 0.5;

/// The cases committed red, and what each waits for in 1.25.0's plan.
/// Emptied as the fitter passes them: the prism left at rung AK.2 (faces,
/// cylinders, sharp edges and the deflection), the other four at AK.3 (the
/// tube's rims, the fillet as a straight edge, the aperture, the torus),
/// the grooved coil at AK.6 (the helix), which entered on it red, and the
/// prism and the plain block at AK.7 (the body's `shape`), which entered
/// on it red for their shape rows.
const RED: &[(&str, &str)] = &[];

/// A case: its folder's name and its derivation.
struct Case {
    name: &'static str,
    runs: fn(&Json) -> Result<Vec<Run>, String>,
}

const CASES: &[Case] = &[
    Case {
        name: "prism",
        runs: prism,
    },
    Case {
        name: "tube",
        runs: tube,
    },
    Case {
        name: "filleted_block",
        runs: filleted_block,
    },
    Case {
        name: "holed_plate",
        runs: holed_plate,
    },
    Case {
        name: "rounded_ring",
        runs: rounded_ring,
    },
    Case {
        name: "drum_groove",
        runs: drum_groove,
    },
    Case {
        name: "block",
        runs: block,
    },
];

/// One invocation of the fitter: the mesh's parameters and pose, the
/// deflection given (or none), and what it must return.
struct Run {
    label: String,
    shape: Shape,
    pose: Pose,
    deflection: Option<f64>,
    /// `--kinds`, when the run asks only for some (rung AK.6: the grooved
    /// coil's helix; its land and sides are the other cases' kinds).
    kinds: Option<&'static str>,
    /// The body's `shape` the whole mesh is (rung AK.7): a cylinder (the
    /// prism of fine sides) or a box (the plain block); none for every
    /// other run, which `involve guides` must not offer one on.
    body: Option<Body>,
    want: Vec<Want>,
    /// The `mesh_deflection` it must report: the largest sagitta of the
    /// curved patches (inferred), or the one given.
    mesh_deflection: f64,
    tol_deflection: f64,
    tol_len: f64,
    tol_ang: f64,
}

/// A patch the fitter must return.
#[derive(Clone, Debug)]
struct Want {
    patch: Patch,
    count: Count,
    /// A rectangle's face: its hull's corners (the rectangle must hold
    /// them) and the least rectangle's area.
    hull: Option<(Vec<V3>, f64)>,
}

/// A body's `shape` the whole mesh is (rung AK.7), placed: a cylinder by
/// its centre and axis (either sign), a box by its centre and its three
/// sides' directions (either sign, any order).
#[derive(Clone, Copy, Debug)]
enum Body {
    Cylinder {
        centre: V3,
        axis: V3,
        radius: f64,
        length: f64,
    },
    Box {
        centre: V3,
        axes: [V3; 3],
        size: V3,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Count {
    Facets(usize),
    Edges(usize),
}

/// An angle range about an axis: `e1` its zero, `e2 = axis x e1`.
#[derive(Clone, Copy, Debug)]
struct Arc {
    e1: V3,
    e2: V3,
    a0: f64,
    a1: f64,
}

impl Arc {
    fn full(axis: V3, reference: Option<V3>) -> Self {
        Self::new(axis, reference, 0.0, TWO_PI)
    }

    fn new(axis: V3, reference: Option<V3>, a0: f64, a1: f64) -> Self {
        let ax = unit(axis);
        let e1 = reference.map_or_else(|| default_ref(ax), |r| unit(radial(r, ax)));
        Self {
            e1,
            e2: cross(ax, e1),
            a0,
            a1,
        }
    }

    fn is_full(&self) -> bool {
        self.a1 - self.a0 >= FULL
    }

    fn at(&self, a: f64) -> V3 {
        add(scale(a.cos(), self.e1), scale(a.sin(), self.e2))
    }

    /// Its ends and middle as directions.
    fn ends(&self) -> [V3; 3] {
        [
            self.at(self.a0),
            self.at(self.a1),
            self.at(f64::midpoint(self.a0, self.a1)),
        ]
    }
}

/// A guide as geometry (the format's kinds; `Line` a straight `edge`,
/// `Torus` a round one).
#[derive(Clone, Debug)]
enum Patch {
    Cylinder {
        bore: bool,
        point: V3,
        axis: V3,
        radius: f64,
        z: (f64, f64),
        arc: Arc,
    },
    Torus {
        point: V3,
        axis: V3,
        major: f64,
        minor: f64,
        arc: Arc,
        /// round the tube, from the outward radial toward +axis
        b: (f64, f64),
    },
    Line {
        point: V3,
        axis: V3,
        minor: f64,
        z: (f64, f64),
        b: Arc,
    },
    Annulus {
        point: V3,
        normal: V3,
        radius_in: f64,
        radius_out: f64,
        arc: Arc,
    },
    Rect {
        point: V3,
        normal: V3,
        u: V3,
        us: (f64, f64),
        vs: (f64, f64),
    },
    Aperture {
        point: V3,
        normal: V3,
        radius: f64,
        radius_out: f64,
    },
    Rim {
        point: V3,
        axis: V3,
        radius: f64,
        arc: Arc,
        plane: (V3, V3),
    },
    /// A groove's tube (rung AK.6): the centre line of `radius` about `axis`
    /// through `point`, at `phase` from `e1` when `z` is `z.0`, advancing
    /// `pitch` a turn of `hand`.
    Helix {
        point: V3,
        axis: V3,
        e1: V3,
        radius: f64,
        groove_radius: f64,
        pitch: f64,
        hand: f64,
        phase: f64,
        extent: f64,
        z: (f64, f64),
    },
}

impl Patch {
    /// The format's `kind`.
    const fn kind(&self) -> &'static str {
        match self {
            Self::Cylinder { bore: false, .. } => "cylinder",
            Self::Cylinder { bore: true, .. } => "bore",
            Self::Torus { .. } | Self::Line { .. } => "edge",
            Self::Annulus { .. } | Self::Rect { .. } => "face",
            Self::Aperture { .. } => "aperture",
            Self::Rim { .. } => "rim",
            Self::Helix { .. } => "helix",
        }
    }

    /// A helix's centre line at `z` along its axis (from its point).
    fn centre_at(&self, at: f64) -> V3 {
        match *self {
            Self::Helix {
                point,
                axis,
                e1,
                radius,
                pitch,
                hand,
                phase,
                z,
                ..
            } => {
                let th = phase + hand * TWO_PI / pitch * (at - z.0);
                let e2 = cross(axis, e1);
                add(
                    add(point, scale(at, axis)),
                    scale(radius, add(scale(th.cos(), e1), scale(th.sin(), e2))),
                )
            }
            _ => [f64::NAN; 3],
        }
    }

    /// The kind and its form, the matcher's key.
    const fn form(&self) -> &'static str {
        match self {
            Self::Cylinder { bore: false, .. } => "cylinder",
            Self::Cylinder { bore: true, .. } => "bore",
            Self::Torus { .. } => "edge (round)",
            Self::Line { .. } => "edge (straight)",
            Self::Annulus { .. } => "face (annulus)",
            Self::Rect { .. } => "face (rectangle)",
            Self::Aperture { .. } => "aperture",
            Self::Rim { .. } => "rim",
            Self::Helix { .. } => "helix",
        }
    }

    /// A short description for the table.
    fn brief(&self) -> String {
        match self {
            Self::Cylinder { radius, z, .. } => {
                format!("{} r {radius:.6} len {:.6}", self.form(), z.1 - z.0)
            }
            Self::Torus { major, minor, .. } => {
                format!("{} R {major:.6} r {minor:.6}", self.form())
            }
            Self::Line { minor, z, .. } => {
                format!("{} r {minor:.6} len {:.6}", self.form(), z.1 - z.0)
            }
            Self::Annulus {
                radius_in,
                radius_out,
                ..
            } => format!("{} {radius_in:.6}-{radius_out:.6}", self.form()),
            Self::Rect { us, vs, .. } => {
                format!("{} {:.6} x {:.6}", self.form(), us.1 - us.0, vs.1 - vs.0)
            }
            Self::Aperture {
                radius, radius_out, ..
            } => format!("{} r {radius:.6} out {radius_out:.6}", self.form()),
            Self::Rim { radius, .. } => format!("{} r {radius:.6}", self.form()),
            Self::Helix {
                radius,
                groove_radius,
                pitch,
                hand,
                extent,
                z,
                ..
            } => format!(
                "{} r {radius:.6} g {groove_radius:.6} pitch {pitch:.6} hand {hand} extent \
                 {extent:.4} len {:.6}",
                self.form(),
                z.1 - z.0
            ),
        }
    }

    /// The patch placed by `pose`.
    fn posed(&self, pose: &Pose) -> Self {
        let p = |x: V3| pose.place(x);
        let t = |x: V3| pose.turn(x);
        let arc = |a: &Arc| Arc {
            e1: t(a.e1),
            e2: t(a.e2),
            ..*a
        };
        match self {
            Self::Cylinder {
                bore,
                point,
                axis,
                radius,
                z,
                arc: a,
            } => Self::Cylinder {
                bore: *bore,
                point: p(*point),
                axis: t(*axis),
                radius: *radius,
                z: *z,
                arc: arc(a),
            },
            Self::Torus {
                point,
                axis,
                major,
                minor,
                arc: a,
                b,
            } => Self::Torus {
                point: p(*point),
                axis: t(*axis),
                major: *major,
                minor: *minor,
                arc: arc(a),
                b: *b,
            },
            Self::Line {
                point,
                axis,
                minor,
                z,
                b,
            } => Self::Line {
                point: p(*point),
                axis: t(*axis),
                minor: *minor,
                z: *z,
                b: arc(b),
            },
            Self::Annulus {
                point,
                normal,
                radius_in,
                radius_out,
                arc: a,
            } => Self::Annulus {
                point: p(*point),
                normal: t(*normal),
                radius_in: *radius_in,
                radius_out: *radius_out,
                arc: arc(a),
            },
            Self::Rect {
                point,
                normal,
                u,
                us,
                vs,
            } => Self::Rect {
                point: p(*point),
                normal: t(*normal),
                u: t(*u),
                us: *us,
                vs: *vs,
            },
            Self::Aperture {
                point,
                normal,
                radius,
                radius_out,
            } => Self::Aperture {
                point: p(*point),
                normal: t(*normal),
                radius: *radius,
                radius_out: *radius_out,
            },
            Self::Rim {
                point,
                axis,
                radius,
                arc: a,
                plane,
            } => Self::Rim {
                point: p(*point),
                axis: t(*axis),
                radius: *radius,
                arc: arc(a),
                plane: (p(plane.0), t(plane.1)),
            },
            Self::Helix {
                point,
                axis,
                e1,
                radius,
                groove_radius,
                pitch,
                hand,
                phase,
                extent,
                z,
            } => Self::Helix {
                point: p(*point),
                axis: t(*axis),
                e1: t(*e1),
                radius: *radius,
                groove_radius: *groove_radius,
                pitch: *pitch,
                hand: *hand,
                phase: *phase,
                extent: *extent,
                z: *z,
            },
        }
    }

    /// The patch as a `guides[]` entry (JSON text), named `name`.
    fn guide(&self, name: &str) -> String {
        let mut s = format!("{{\"kind\": \"{}\", \"name\": \"{name}\"", self.kind());
        let mut put = |k: &str, v: String| {
            let _ = write!(s, ", \"{k}\": {v}");
        };
        let arc = |put: &mut dyn FnMut(&str, String), a: &Arc, k0: &str, k1: &str| {
            put("ref", vec3(a.e1));
            if !a.is_full() {
                put(k0, num(a.a0));
                put(k1, num(a.a1));
            }
        };
        match self {
            Self::Cylinder {
                point,
                axis,
                radius,
                z,
                arc: a,
                ..
            } => {
                put("point", vec3(*point));
                put("axis", vec3(*axis));
                put("radius", num(*radius));
                put("z0", num(z.0));
                put("z1", num(z.1));
                arc(&mut put, a, "a0", "a1");
            }
            Self::Torus {
                point,
                axis,
                major,
                minor,
                arc: a,
                b,
            } => {
                put("point", vec3(*point));
                put("axis", vec3(*axis));
                put("radius_major", num(*major));
                put("radius_minor", num(*minor));
                arc(&mut put, a, "a0", "a1");
                if b.1 - b.0 < FULL {
                    put("b0", num(b.0));
                    put("b1", num(b.1));
                }
            }
            Self::Line {
                point,
                axis,
                minor,
                z,
                b,
            } => {
                put("point", vec3(*point));
                put("axis", vec3(*axis));
                put("radius_major", num(0.0));
                put("radius_minor", num(*minor));
                put("z0", num(z.0));
                put("z1", num(z.1));
                arc(&mut put, b, "b0", "b1");
            }
            Self::Annulus {
                point,
                normal,
                radius_in,
                radius_out,
                arc: a,
            } => {
                put("point", vec3(*point));
                put("normal", vec3(*normal));
                put("radius_in", num(*radius_in));
                put("radius_out", num(*radius_out));
                arc(&mut put, a, "a0", "a1");
            }
            Self::Rect {
                point,
                normal,
                u,
                us,
                vs,
            } => {
                put("point", vec3(*point));
                put("normal", vec3(*normal));
                put("u", vec3(*u));
                put("u0", num(us.0));
                put("u1", num(us.1));
                put("v0", num(vs.0));
                put("v1", num(vs.1));
            }
            Self::Aperture {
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
            Self::Rim {
                point,
                axis,
                radius,
                arc: a,
                plane,
            } => {
                put("point", vec3(*point));
                put("axis", vec3(*axis));
                put("radius", num(*radius));
                arc(&mut put, a, "a0", "a1");
                put(
                    "surface",
                    format!(
                        "{{\"type\": \"plane\", \"point\": {}, \"normal\": {}}}",
                        vec3(plane.0),
                        vec3(plane.1)
                    ),
                );
            }
            Self::Helix {
                point,
                axis,
                e1,
                radius,
                groove_radius,
                pitch,
                hand,
                phase,
                extent,
                z,
            } => {
                put("point", vec3(*point));
                put("axis", vec3(*axis));
                put("ref", vec3(*e1));
                put("radius", num(*radius));
                put("groove_radius", num(*groove_radius));
                put("z0", num(z.0));
                put("z1", num(z.1));
                put("pitch", num(*pitch));
                put("hand", num(*hand));
                put("phase", num(*phase));
                put("extent", num(*extent));
            }
        }
        s.push('}');
        s
    }

    /// A fitted `guides[]` entry read back as geometry, the format's
    /// defaults applied.
    fn from_guide(g: &Json) -> Result<Self, String> {
        let kind = g
            .get("kind")
            .and_then(Json::as_str)
            .ok_or("a guide without a kind")?;
        let f = |k: &str| -> Result<f64, String> {
            g.get(k)
                .and_then(Json::as_f64)
                .ok_or_else(|| format!("a {kind} guide without {k}"))
        };
        let fd = |k: &str, d: f64| g.get(k).and_then(Json::as_f64).unwrap_or(d);
        let v = |k: &str| -> Result<V3, String> {
            vec_of(
                g.get(k)
                    .ok_or_else(|| format!("a {kind} guide without {k}"))?,
            )
        };
        let point = g.get("point").map_or(Ok([0.0; 3]), vec_of)?;
        let reference = match g.get("ref") {
            None | Some(Json::Null) => None,
            Some(r) => Some(vec_of(r)?),
        };
        let arc =
            |axis: V3, k0: &str, k1: &str| Arc::new(axis, reference, fd(k0, 0.0), fd(k1, TWO_PI));
        let out = |k: &str| match g.get(k) {
            None | Some(Json::Null) => f64::INFINITY,
            Some(x) => x.as_f64().filter(|r| *r > 0.0).unwrap_or(f64::INFINITY),
        };
        Ok(match kind {
            "cylinder" | "bore" => {
                let axis = v("axis")?;
                Self::Cylinder {
                    bore: kind == "bore",
                    point,
                    axis: unit(axis),
                    radius: f("radius")?,
                    z: (f("z0")?, f("z1")?),
                    arc: arc(axis, "a0", "a1"),
                }
            }
            "edge" if f("radius_major")? == 0.0 => {
                let axis = v("axis")?;
                Self::Line {
                    point,
                    axis: unit(axis),
                    minor: f("radius_minor")?,
                    z: (f("z0")?, f("z1")?),
                    b: arc(axis, "b0", "b1"),
                }
            }
            "edge" => {
                let axis = v("axis")?;
                Self::Torus {
                    point,
                    axis: unit(axis),
                    major: f("radius_major")?,
                    minor: f("radius_minor")?,
                    arc: arc(axis, "a0", "a1"),
                    b: (fd("b0", 0.0), fd("b1", TWO_PI)),
                }
            }
            "face" if g.get("u").is_some_and(|u| !matches!(u, Json::Null)) => {
                let normal = unit(v("normal")?);
                Self::Rect {
                    point,
                    normal,
                    u: unit(radial(v("u")?, normal)),
                    us: (f("u0")?, f("u1")?),
                    vs: (f("v0")?, f("v1")?),
                }
            }
            "face" => {
                let normal = v("normal")?;
                Self::Annulus {
                    point,
                    normal: unit(normal),
                    radius_in: fd("radius_in", 0.0),
                    radius_out: out("radius_out"),
                    arc: arc(normal, "a0", "a1"),
                }
            }
            "aperture" => Self::Aperture {
                point,
                normal: unit(v("normal")?),
                radius: f("radius")?,
                radius_out: out("radius_out"),
            },
            "rim" => {
                let axis = v("axis")?;
                let s = g.get("surface").ok_or("a rim without its surface")?;
                if s.get("type").and_then(Json::as_str) != Some("plane") {
                    return Err("a rim whose surface is not a plane (the ladder's are)".into());
                }
                let sp = vec_of(s.get("point").ok_or("a rim's surface without a point")?)?;
                let sn = vec_of(s.get("normal").ok_or("a rim's surface without a normal")?)?;
                Self::Rim {
                    point,
                    axis: unit(axis),
                    radius: f("radius")?,
                    arc: arc(axis, "a0", "a1"),
                    plane: (sp, unit(sn)),
                }
            }
            "helix" => {
                let axis = unit(v("axis")?);
                Self::Helix {
                    point,
                    axis,
                    e1: reference.map_or_else(|| default_ref(axis), |r| unit(radial(r, axis))),
                    radius: f("radius")?,
                    groove_radius: f("groove_radius")?,
                    pitch: f("pitch")?,
                    // the format's sign of `hand` (0 counts as +1)
                    hand: if fd("hand", 1.0) < 0.0 { -1.0 } else { 1.0 },
                    phase: fd("phase", 0.0),
                    extent: f("extent")?,
                    z: (f("z0")?, f("z1")?),
                }
            }
            other => return Err(format!("a guide of kind {other:?}, not one the ladder has")),
        })
    }
}

/// How far a fitted patch is from the one wanted: the worst of its
/// quantities' errors over their tolerances, and which.
struct Judge {
    tol_len: f64,
    tol_ang: f64,
    worst: f64,
    what: &'static str,
}

impl Judge {
    const fn new(tol_len: f64, tol_ang: f64) -> Self {
        Self {
            tol_len,
            tol_ang,
            worst: 0.0,
            what: "",
        }
    }

    fn put(&mut self, what: &'static str, ratio: f64) {
        let ratio = if ratio.is_nan() { f64::INFINITY } else { ratio };
        if ratio > self.worst || self.what.is_empty() {
            self.worst = self.worst.max(ratio);
            self.what = what;
        }
    }

    fn len(&mut self, what: &'static str, err: f64) {
        self.put(what, err / self.tol_len);
    }

    fn ang(&mut self, what: &'static str, err: f64) {
        self.put(what, err / self.tol_ang);
    }

    /// Two directions up to sign.
    fn parallel(&mut self, what: &'static str, a: V3, b: V3) {
        self.ang(what, norm(cross(unit(a), unit(b))));
    }

    /// Two directions, signed.
    fn same(&mut self, what: &'static str, a: V3, b: V3) {
        self.ang(what, norm(sub(unit(a), unit(b))));
    }

    fn arc(&mut self, what: &'static str, want: &Arc, got: &Arc) {
        match (want.is_full(), got.is_full()) {
            (true, true) => self.ang(what, 0.0),
            (false, false) => {
                let (w, g) = (want.ends(), got.ends());
                self.ang(
                    what,
                    pair([w[0], w[1]], [g[0], g[1]]).max(norm(sub(w[2], g[2]))),
                );
            }
            _ => self.put(what, f64::INFINITY),
        }
    }

    fn radius_out(&mut self, what: &'static str, want: f64, got: f64) {
        if want.is_infinite() && got.is_infinite() {
            self.len(what, 0.0);
        } else {
            self.len(what, (want - got).abs());
        }
    }

    /// `got` against `want`, both of one form.
    fn patch(&mut self, want: &Want, got: &Patch) {
        match (&want.patch, got) {
            (
                Patch::Cylinder {
                    point: wp,
                    axis: wa,
                    radius: wr,
                    z: wz,
                    arc: wc,
                    ..
                },
                Patch::Cylinder {
                    point: gp,
                    axis: ga,
                    radius: gr,
                    z: gz,
                    arc: gc,
                    ..
                },
            ) => {
                self.parallel("axis", *wa, *ga);
                self.len("axis line", norm(radial(sub(*gp, *wp), *wa)));
                self.len("radius", (wr - gr).abs());
                self.len("ends", ends(*wp, *wa, *wz, *gp, *ga, *gz));
                self.arc("a range", wc, gc);
            }
            (
                Patch::Torus {
                    point: wp,
                    axis: wa,
                    major: wr,
                    minor: wm,
                    arc: wc,
                    b: wb,
                },
                Patch::Torus {
                    point: gp,
                    axis: ga,
                    major: gr,
                    minor: gm,
                    arc: gc,
                    b: gb,
                },
            ) => {
                self.len("centre", norm(sub(*gp, *wp)));
                self.parallel("axis", *wa, *ga);
                self.len("radius_major", (wr - gr).abs());
                self.len("radius_minor", (wm - gm).abs());
                self.arc("a range", wc, gc);
                if *wm > 0.0 {
                    // round the tube at the wanted range's middle: each b's
                    // direction from its own axis, so the axis's sign is free
                    let rho = if wc.is_full() { wc.e1 } else { wc.ends()[2] };
                    let tube = |axis: V3, b: (f64, f64)| -> Arc {
                        Arc {
                            e1: rho,
                            e2: unit(axis),
                            a0: b.0,
                            a1: b.1,
                        }
                    };
                    self.arc("b range", &tube(*wa, *wb), &tube(*ga, *gb));
                }
            }
            (
                Patch::Line {
                    point: wp,
                    axis: wa,
                    minor: wm,
                    z: wz,
                    b: wb,
                },
                Patch::Line {
                    point: gp,
                    axis: ga,
                    minor: gm,
                    z: gz,
                    b: gb,
                },
            ) => {
                self.parallel("axis", *wa, *ga);
                self.len("ends", ends(*wp, *wa, *wz, *gp, *ga, *gz));
                self.len("radius_minor", (wm - gm).abs());
                if *wm > 0.0 {
                    self.arc("b range", wb, gb);
                }
            }
            (
                Patch::Annulus {
                    point: wp,
                    normal: wn,
                    radius_in: wi,
                    radius_out: wo,
                    arc: wc,
                },
                Patch::Annulus {
                    point: gp,
                    normal: gn,
                    radius_in: gi,
                    radius_out: go,
                    arc: gc,
                },
            ) => {
                self.same("normal", *wn, *gn);
                self.len("centre", norm(sub(*gp, *wp)));
                self.len("radius_in", (wi - gi).abs());
                self.radius_out("radius_out", *wo, *go);
                self.arc("a range", wc, gc);
            }
            (
                Patch::Rect {
                    point: wp,
                    normal: wn,
                    ..
                },
                Patch::Rect {
                    point: gp,
                    normal: gn,
                    u: gu,
                    us,
                    vs,
                },
            ) => {
                self.same("normal", *wn, *gn);
                self.len("plane", dot(sub(*gp, *wp), *wn).abs());
                let gv = cross(*gn, *gu);
                if let Some((hull, area)) = &want.hull {
                    let outside = hull
                        .iter()
                        .map(|h| {
                            let d = sub(*h, *gp);
                            let (s, t) = (dot(d, *gu), dot(d, gv));
                            (us.0 - s)
                                .max(s - us.1)
                                .max(vs.0 - t)
                                .max(t - vs.1)
                                .max(0.0)
                        })
                        .fold(0.0, f64::max);
                    self.len("hull inside", outside);
                    let perimeter: f64 = hull
                        .iter()
                        .zip(hull.iter().cycle().skip(1))
                        .map(|(a, b)| norm(sub(*b, *a)))
                        .sum();
                    let got_area = (us.1 - us.0) * (vs.1 - vs.0);
                    self.len("least area", (got_area - area).max(0.0) / perimeter);
                }
            }
            (
                Patch::Aperture {
                    point: wp,
                    normal: wn,
                    radius: wr,
                    radius_out: wo,
                },
                Patch::Aperture {
                    point: gp,
                    normal: gn,
                    radius: gr,
                    radius_out: go,
                },
            ) => {
                self.same("normal", *wn, *gn);
                self.len("centre", norm(sub(*gp, *wp)));
                self.len("radius", (wr - gr).abs());
                self.radius_out("radius_out", *wo, *go);
            }
            (
                Patch::Rim {
                    point: wp,
                    axis: wa,
                    radius: wr,
                    arc: wc,
                    plane: wq,
                },
                Patch::Rim {
                    point: gp,
                    axis: ga,
                    radius: gr,
                    arc: gc,
                    plane: gq,
                },
            ) => {
                self.parallel("axis", *wa, *ga);
                self.len("axis line", norm(radial(sub(*gp, *wp), *wa)));
                self.len("radius", (wr - gr).abs());
                self.arc("a range", wc, gc);
                self.same("surface normal", wq.1, gq.1);
                self.len("surface plane", dot(sub(gq.0, wq.0), wq.1).abs());
            }
            (
                w @ Patch::Helix {
                    axis: wa,
                    radius: wr,
                    groove_radius: wg,
                    pitch: wp,
                    hand: wh,
                    extent: we,
                    z: wz,
                    ..
                },
                g @ Patch::Helix {
                    axis: ga,
                    radius: gr,
                    groove_radius: gg,
                    pitch: gp,
                    hand: gh,
                    extent: ge,
                    z: gz,
                    ..
                },
            ) => {
                // the hand is the axis's sign free (z and theta both turn
                // over), so it is compared as given; the centre line's two
                // ends as a set and its middle place the phase and the z
                // range whichever way the axis points
                self.parallel("axis", *wa, *ga);
                self.len("radius", (wr - gr).abs());
                self.len("groove_radius", (wg - gg).abs());
                self.len("pitch", (wp - gp).abs());
                let same_hand = (*wh < 0.0) == (*gh < 0.0);
                self.put("hand", if same_hand { 0.0 } else { f64::INFINITY });
                self.ang("extent", (we - ge).abs());
                self.len(
                    "centre line ends",
                    pair(
                        [w.centre_at(wz.0), w.centre_at(wz.1)],
                        [g.centre_at(gz.0), g.centre_at(gz.1)],
                    ),
                );
                self.len(
                    "centre line middle",
                    norm(sub(
                        w.centre_at(f64::midpoint(wz.0, wz.1)),
                        g.centre_at(f64::midpoint(gz.0, gz.1)),
                    )),
                );
            }
            _ => self.put("form", f64::INFINITY),
        }
    }
}

/// Two segments' ends (`point + z axis` at each `z`) as sets.
fn ends(wp: V3, wa: V3, wz: (f64, f64), gp: V3, ga: V3, gz: (f64, f64)) -> f64 {
    let at = |p: V3, a: V3, z: f64| add(p, scale(z, unit(a)));
    pair(
        [at(wp, wa, wz.0), at(wp, wa, wz.1)],
        [at(gp, ga, gz.0), at(gp, ga, gz.1)],
    )
}

/// Two pairs of points (or directions) matched either way round: the
/// larger distance of the better matching.
fn pair(w: [V3; 2], g: [V3; 2]) -> f64 {
    let d = |a: V3, b: V3| norm(sub(a, b));
    d(w[0], g[0])
        .max(d(w[1], g[1]))
        .min(d(w[0], g[1]).max(d(w[1], g[0])))
}

// ---------------------------------------------------------------- the cases

/// A number of `params.json`.
fn param(p: &Json, k: &str) -> Result<f64, String> {
    p.get(k)
        .and_then(Json::as_f64)
        .ok_or_else(|| format!("params.json: no number {k}"))
}

/// A count of `params.json`.
fn count(p: &Json, k: &str) -> Result<u32, String> {
    let x = param(p, k)?;
    if x.fract() == 0.0 && (0.0..=f64::from(u32::MAX)).contains(&x) {
        // a whole number in range: exact
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "checked whole and within u32 on the line above"
        )]
        Ok(x as u32)
    } else {
        Err(format!("params.json: {k} {x} is not a count"))
    }
}

/// `params.json`'s `pose`.
fn pose(p: &Json) -> Result<Pose, String> {
    let q = p.get("pose").ok_or("params.json: no pose")?;
    let position = vec_of(q.get("position").ok_or("params.json: no pose.position")?)?;
    let quaternion = match q.get("quaternion") {
        Some(Json::Array(a)) if a.len() == 4 => {
            let v: Vec<f64> = a.iter().filter_map(Json::as_f64).collect();
            [v[0], v[1], v[2], v[3]]
        }
        _ => return Err("params.json: pose.quaternion is not 4 numbers".into()),
    };
    Ok(Pose {
        position,
        quaternion,
    })
}

/// The sagitta of a chord of `r` over the angle `phi`.
fn sagitta(r: f64, phi: f64) -> f64 {
    r * (1.0 - (phi / 2.0).cos())
}

/// A chord of `r` over the angle `phi`.
fn chord(r: f64, phi: f64) -> f64 {
    2.0 * r * (phi / 2.0).sin()
}

/// The tolerances of a run (the module's docs): `sag` the largest
/// sagitta, `extent` the part's reach from its origin, `l_min` its
/// shortest mesh edge, `r_max` its largest curved radius and `phi` that
/// curve's step.
struct Tol {
    len: f64,
    ang: f64,
    deflection: f64,
}

fn tolerances(pose: &Pose, sag: f64, extent: f64, l_min: f64, r_max: f64, phi: f64) -> Tol {
    let p_max = norm(pose.position) + extent;
    let f32_term = 2.0 * U32 * p_max;
    let len = sag + f32_term;
    let ang = len / l_min;
    // the inferred deflection r' (1 - cos(phi' / 2)): r' within the
    // sagitta of r (a share 1 - cos(phi / 2) of it), phi' within the
    // directions' f32 term over the shortest edge
    let deflection = sag * (1.0 - (phi / 2.0).cos()) + r_max * f32_term / l_min;
    Tol {
        len,
        ang,
        deflection,
    }
}

const Z: V3 = [0.0, 0.0, 1.0];
const NZ: V3 = [0.0, 0.0, -1.0];
const X: V3 = [1.0, 0.0, 0.0];

/// A full-turn cylinder about z from z = 0 (local).
fn z_cylinder(bore: bool, radius: f64, len: f64, n: u32) -> Want {
    Want {
        patch: Patch::Cylinder {
            bore,
            point: [0.0; 3],
            axis: Z,
            radius,
            z: (0.0, len),
            arc: Arc::full(Z, Some(X)),
        },
        count: Count::Facets(2 * n as usize),
        hull: None,
    }
}

/// A full-turn sharp circle about z at height `z`.
fn z_circle(radius: f64, z: f64, n: u32) -> Want {
    Want {
        patch: Patch::Torus {
            point: [0.0, 0.0, z],
            axis: Z,
            major: radius,
            minor: 0.0,
            arc: Arc::full(Z, Some(X)),
            b: (0.0, TWO_PI),
        },
        count: Count::Edges(n as usize),
        hull: None,
    }
}

/// A full annulus about z at height `z`, its normal `normal`.
fn z_annulus(z: f64, normal: V3, radius_in: f64, radius_out: f64, facets: u32) -> Want {
    Want {
        patch: Patch::Annulus {
            point: [0.0, 0.0, z],
            normal,
            radius_in,
            radius_out,
            arc: Arc::full(normal, Some(X)),
        },
        count: Count::Facets(facets as usize),
        hull: None,
    }
}

/// A bore's exit at height `z` through the face of normal `normal`.
fn z_rim(radius: f64, z: f64, normal: V3, n: u32) -> Want {
    Want {
        patch: Patch::Rim {
            point: [0.0, 0.0, z],
            axis: Z,
            radius,
            arc: Arc::full(Z, Some(X)),
            plane: ([0.0, 0.0, z], normal),
        },
        count: Count::Edges(n as usize),
        hull: None,
    }
}

/// A sharp straight edge from `a` to `b`, `edges` mesh edges long.
fn line(a: V3, b: V3, edges: usize) -> Want {
    let d = sub(b, a);
    Want {
        patch: Patch::Line {
            point: a,
            axis: unit(d),
            minor: 0.0,
            z: (0.0, norm(d)),
            b: Arc::full(d, None),
        },
        count: Count::Edges(edges),
        hull: None,
    }
}

/// The least-area rectangle about a convex face's hull (in order) of
/// outward normal `normal`: a side along one of the hull's edges (Freeman
/// and Shapira 1975), its origin the hull's first corner.
fn least_rect(hull: &[V3], normal: V3, facets: usize) -> Want {
    // (area, u, u range, v range)
    type Best = (f64, V3, (f64, f64), (f64, f64));
    let mut best: Option<Best> = None;
    for (a, b) in hull.iter().zip(hull.iter().cycle().skip(1)) {
        let u = unit(radial(sub(*b, *a), normal));
        let v = cross(normal, u);
        let (mut us, mut vs) = (
            (f64::INFINITY, f64::NEG_INFINITY),
            (f64::INFINITY, f64::NEG_INFINITY),
        );
        for h in hull {
            let d = sub(*h, hull[0]);
            let (s, t) = (dot(d, u), dot(d, v));
            us = (us.0.min(s), us.1.max(s));
            vs = (vs.0.min(t), vs.1.max(t));
        }
        let area = (us.1 - us.0) * (vs.1 - vs.0);
        if best.is_none_or(|(b, ..)| area < b) {
            best = Some((area, u, us, vs));
        }
    }
    let (area, u, us, vs) = best.unwrap_or((0.0, X, (0.0, 0.0), (0.0, 0.0)));
    Want {
        patch: Patch::Rect {
            point: hull[0],
            normal,
            u,
            us,
            vs,
        },
        count: Count::Facets(facets),
        hull: Some((hull.to_vec(), area)),
    }
}

/// Every wanted patch (and a rectangle's hull) placed by `pose`.
fn posed(want: Vec<Want>, pose: &Pose) -> Vec<Want> {
    want.into_iter()
        .map(|w| Want {
            patch: w.patch.posed(pose),
            count: w.count,
            hull: w
                .hull
                .map(|(h, a)| (h.iter().map(|p| pose.place(*p)).collect(), a)),
        })
        .collect()
}

/// The prism: `sides` (a curve: a cylinder, two disc faces, two sharp
/// circles) and `facetted_sides` with `--deflection` half its sides'
/// sagitta (each side a rectangle, each cap the least rectangle about its
/// polygon, every corner line a sharp edge).
fn prism(p: &Json) -> Result<Vec<Run>, String> {
    let (n, r, h) = (count(p, "sides")?, param(p, "radius")?, param(p, "height")?);
    let k = count(p, "facetted_sides")?;
    let pose = pose(p)?;
    let phi = TWO_PI / f64::from(n);
    if phi >= CURVE_DIHEDRAL {
        return Err(format!("{n} sides turn {phi} rad a side: not a curve"));
    }
    let want = vec![
        z_cylinder(false, r, h, n),
        z_annulus(h, Z, 0.0, r, n),
        z_annulus(0.0, NZ, 0.0, r, n),
        z_circle(r, h, n),
        z_circle(r, 0.0, n),
    ];
    let extent = r.hypot(h);
    let sag = sagitta(r, phi);
    let t = tolerances(&pose, sag, extent, chord(r, phi).min(h), r, phi);
    let curve = Run {
        label: format!("{n} sides"),
        shape: Shape::Prism {
            sides: n,
            radius: r,
            height: h,
        },
        pose,
        deflection: None,
        kinds: None,
        // the whole prism is its cylinder: about its axis, centred half its
        // height up (AK.7)
        body: Some(Body::Cylinder {
            centre: pose.place([0.0, 0.0, h / 2.0]),
            axis: pose.turn(Z),
            radius: r,
            length: h,
        }),
        want: posed(want, &pose),
        mesh_deflection: sag,
        tol_deflection: t.deflection,
        tol_len: t.len,
        tol_ang: t.ang,
    };
    // the facetted run: given half its sides' sagitta, the sides are faces
    let psi = TWO_PI / f64::from(k);
    let given = sagitta(r, psi) / 2.0;
    let corner = |i: u32, z: f64| {
        let a = psi * f64::from(i % k);
        [r * a.cos(), r * a.sin(), z]
    };
    let mut want = Vec::new();
    for i in 0..k {
        let (a0, a1, b1) = (corner(i, 0.0), corner(i + 1, 0.0), corner(i + 1, h));
        let b0 = corner(i, h);
        let normal = unit(cross(sub(a1, a0), sub(b0, a0)));
        want.push(least_rect(&[a0, a1, b1, b0], normal, 2));
    }
    let top: Vec<V3> = (0..k).map(|i| corner(i, h)).collect();
    let bottom: Vec<V3> = (0..k).rev().map(|i| corner(i, 0.0)).collect();
    want.push(least_rect(&top, Z, k as usize));
    want.push(least_rect(&bottom, NZ, k as usize));
    for i in 0..k {
        want.push(line(corner(i, 0.0), corner(i, h), 1));
        want.push(line(corner(i, 0.0), corner(i + 1, 0.0), 1));
        want.push(line(corner(i, h), corner(i + 1, h), 1));
    }
    let t = tolerances(&pose, 0.0, extent, chord(r, psi).min(h), r, psi);
    Ok(vec![
        curve,
        Run {
            label: format!("{k} sides, --deflection {given:.4e}"),
            shape: Shape::Prism {
                sides: k,
                radius: r,
                height: h,
            },
            pose,
            deflection: Some(given),
            kinds: None,
            body: None,
            want: posed(want, &pose),
            mesh_deflection: given,
            tol_deflection: 0.0,
            tol_len: t.len,
            tol_ang: t.ang,
        },
    ])
}

/// The tube: its outside (a cylinder) and bore, two annular faces, a rim
/// where the bore leaves each face, and the outside's two sharp circles.
fn tube(p: &Json) -> Result<Vec<Run>, String> {
    let n = count(p, "segments")?;
    let (ri, ro, h) = (
        param(p, "radius_in")?,
        param(p, "radius_out")?,
        param(p, "height")?,
    );
    let pose = pose(p)?;
    let phi = TWO_PI / f64::from(n);
    let want = vec![
        z_cylinder(false, ro, h, n),
        z_cylinder(true, ri, h, n),
        z_annulus(h, Z, ri, ro, 2 * n),
        z_annulus(0.0, NZ, ri, ro, 2 * n),
        z_rim(ri, h, Z, n),
        z_rim(ri, 0.0, NZ, n),
        z_circle(ro, h, n),
        z_circle(ro, 0.0, n),
    ];
    let sag = sagitta(ro, phi);
    let l_min = chord(ri, phi).min(ro - ri).min(h);
    let t = tolerances(&pose, sag, ro.hypot(h), l_min, ro, phi);
    Ok(vec![Run {
        label: format!("{n} segments"),
        shape: Shape::Tube {
            segments: n,
            radius_in: ri,
            radius_out: ro,
            height: h,
        },
        pose,
        deflection: None,
        kinds: None,
        body: None,
        want: posed(want, &pose),
        mesh_deflection: sag,
        tol_deflection: t.deflection,
        tol_len: t.len,
        tol_ang: t.ang,
    }])
}

/// The ring with a rounded rim: [`tube`]'s, its outer top circle rounded
/// (a torus edge from the outward radial to +axis, met tangentially by
/// the outside and the top face, so no sharp edge there).
fn rounded_ring(p: &Json) -> Result<Vec<Run>, String> {
    let (n, m) = (count(p, "segments")?, count(p, "rounding_segments")?);
    let (ri, ro, h, rho) = (
        param(p, "radius_in")?,
        param(p, "radius_out")?,
        param(p, "height")?,
        param(p, "rounding")?,
    );
    let pose = pose(p)?;
    let (phi, chi) = (TWO_PI / f64::from(n), PI / 2.0 / f64::from(m));
    let want = vec![
        z_cylinder(false, ro, h - rho, n),
        z_cylinder(true, ri, h, n),
        Want {
            patch: Patch::Torus {
                point: [0.0, 0.0, h - rho],
                axis: Z,
                major: ro - rho,
                minor: rho,
                arc: Arc::full(Z, Some(X)),
                b: (0.0, PI / 2.0),
            },
            count: Count::Facets(2 * (n * m) as usize),
            hull: None,
        },
        z_annulus(h, Z, ri, ro - rho, 2 * n),
        z_annulus(0.0, NZ, ri, ro, 2 * n),
        z_rim(ri, h, Z, n),
        z_rim(ri, 0.0, NZ, n),
        z_circle(ro, 0.0, n),
    ];
    let sag = sagitta(ro, phi).max(sagitta(rho, chi));
    let l_min = chord(ri, phi).min(chord(rho, chi)).min(h - rho);
    let t = tolerances(&pose, sag, ro.hypot(h), l_min, ro, phi);
    Ok(vec![Run {
        label: format!("{n} by {m} segments"),
        shape: Shape::RoundedRing {
            segments: n,
            rounding_segments: m,
            radius_in: ri,
            radius_out: ro,
            height: h,
            rounding: rho,
        },
        pose,
        deflection: None,
        kinds: None,
        body: None,
        want: posed(want, &pose),
        mesh_deflection: sag,
        tol_deflection: t.deflection,
        tol_len: t.len,
        tol_ang: t.ang,
    }])
}

/// The block with a fillet: six rectangle faces (the two beside the fillet
/// narrowed, the two ends the least rectangles about their rounded
/// outlines), the fillet (a straight edge from +x to +z), eleven sharp
/// straight edges and the two quarter circles where the ends meet the
/// fillet.
fn filleted_block(p: &Json) -> Result<Vec<Run>, String> {
    let size = vec_of(p.get("size").ok_or("params.json: no size")?)?;
    let (rho, m) = (param(p, "fillet")?, count(p, "segments")?);
    let pose = pose(p)?;
    let [a, b, c] = size;
    let (xc, zc) = (a - rho, c - rho);
    let chi = PI / 2.0 / f64::from(m);
    let rect = |corners: [V3; 4], normal: V3| least_rect(&corners, normal, 2);
    // an end's outline in (x, z): its corners and the fillet's quarter
    let outline = |y: f64| -> Vec<V3> {
        let mut o = vec![[0.0, y, 0.0], [a, y, 0.0]];
        for i in 0..=m {
            let t = chi * f64::from(i);
            o.push([xc + rho * t.cos(), y, zc + rho * t.sin()]);
        }
        o.push([0.0, y, c]);
        o
    };
    let near = outline(0.0);
    let far: Vec<V3> = outline(b).into_iter().rev().collect();
    let ends = (m + 2) as usize;
    let mut want = vec![
        rect([[0.0; 3], [0.0, b, 0.0], [a, b, 0.0], [a, 0.0, 0.0]], NZ),
        rect([[a, 0.0, 0.0], [a, b, 0.0], [a, b, zc], [a, 0.0, zc]], X),
        rect([[0.0, 0.0, c], [xc, 0.0, c], [xc, b, c], [0.0, b, c]], Z),
        rect(
            [[0.0; 3], [0.0, 0.0, c], [0.0, b, c], [0.0, b, 0.0]],
            [-1.0, 0.0, 0.0],
        ),
        least_rect(&near, [0.0, -1.0, 0.0], ends),
        least_rect(&far, [0.0, 1.0, 0.0], ends),
        // the fillet along +y: e1 = +x, e2 = y x x = -z, so +z is -pi/2
        Want {
            patch: Patch::Line {
                point: [xc, 0.0, zc],
                axis: [0.0, 1.0, 0.0],
                minor: rho,
                z: (0.0, b),
                b: Arc::new([0.0, 1.0, 0.0], Some(X), -PI / 2.0, 0.0),
            },
            count: Count::Facets(2 * m as usize),
            hull: None,
        },
    ];
    for (s, e) in [
        ([0.0, 0.0, 0.0], [a, 0.0, 0.0]),
        ([0.0, b, 0.0], [a, b, 0.0]),
        ([0.0, 0.0, c], [xc, 0.0, c]),
        ([0.0, b, c], [xc, b, c]),
        ([0.0, 0.0, 0.0], [0.0, b, 0.0]),
        ([a, 0.0, 0.0], [a, b, 0.0]),
        ([0.0, 0.0, c], [0.0, b, c]),
        ([0.0, 0.0, 0.0], [0.0, 0.0, c]),
        ([0.0, b, 0.0], [0.0, b, c]),
        ([a, 0.0, 0.0], [a, 0.0, zc]),
        ([a, b, 0.0], [a, b, zc]),
    ] {
        want.push(line(s, e, 1));
    }
    // the quarter circles: about -y, e1 = +x, e2 = -y x x = +z
    for y in [0.0, b] {
        want.push(Want {
            patch: Patch::Torus {
                point: [xc, y, zc],
                axis: [0.0, -1.0, 0.0],
                major: rho,
                minor: 0.0,
                arc: Arc::new([0.0, -1.0, 0.0], Some(X), 0.0, PI / 2.0),
                b: (0.0, TWO_PI),
            },
            count: Count::Edges(m as usize),
            hull: None,
        });
    }
    let sag = sagitta(rho, chi);
    let l_min = chord(rho, chi).min(xc).min(zc).min(b);
    let t = tolerances(&pose, sag, norm(size), l_min, rho, chi);
    Ok(vec![Run {
        label: format!("fillet in {m} segments"),
        shape: Shape::FilletedBlock {
            size,
            fillet: rho,
            segments: m,
        },
        pose,
        deflection: None,
        kinds: None,
        body: None,
        want: posed(want, &pose),
        mesh_deflection: sag,
        tol_deflection: t.deflection,
        tol_len: t.len,
        tol_ang: t.ang,
    }])
}

/// The plate with a hole: top and bottom each a rectangle and an aperture
/// on the same facets (`radius_out` the half-width, the nearest outer
/// boundary), four side rectangles, the bore, its two rims and the
/// square's twelve sharp edges (each top and bottom edge `n / 4` mesh edges).
fn holed_plate(p: &Json) -> Result<Vec<Run>, String> {
    let (w, t, r, n) = (
        param(p, "half_width")?,
        param(p, "thickness")?,
        param(p, "hole_radius")?,
        count(p, "segments")?,
    );
    let pose = pose(p)?;
    let phi = TWO_PI / f64::from(n);
    let q = (n / 4) as usize;
    let sq = |x: f64, y: f64, z: f64| [x * w, y * w, z];
    let mut want = vec![
        least_rect(
            &[
                sq(-1.0, -1.0, t),
                sq(1.0, -1.0, t),
                sq(1.0, 1.0, t),
                sq(-1.0, 1.0, t),
            ],
            Z,
            2 * n as usize,
        ),
        Want {
            patch: Patch::Aperture {
                point: [0.0, 0.0, t],
                normal: Z,
                radius: r,
                radius_out: w,
            },
            count: Count::Facets(2 * n as usize),
            hull: None,
        },
        least_rect(
            &[
                sq(-1.0, 1.0, 0.0),
                sq(1.0, 1.0, 0.0),
                sq(1.0, -1.0, 0.0),
                sq(-1.0, -1.0, 0.0),
            ],
            NZ,
            2 * n as usize,
        ),
        Want {
            patch: Patch::Aperture {
                point: [0.0; 3],
                normal: NZ,
                radius: r,
                radius_out: w,
            },
            count: Count::Facets(2 * n as usize),
            hull: None,
        },
        z_cylinder(true, r, t, n),
        z_rim(r, t, Z, n),
        z_rim(r, 0.0, NZ, n),
    ];
    // the sides, counter-clockwise about z from +x, and their edges
    let corners = [(1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0)];
    for i in 0..4 {
        let (x0, y0) = corners[i];
        let (x1, y1) = corners[(i + 1) % 4];
        let normal = unit([x0 + x1, y0 + y1, 0.0]);
        want.push(least_rect(
            &[
                sq(x0, y0, 0.0),
                sq(x1, y1, 0.0),
                sq(x1, y1, t),
                sq(x0, y0, t),
            ],
            normal,
            n as usize / 2,
        ));
        want.push(line(sq(x0, y0, 0.0), sq(x1, y1, 0.0), q));
        want.push(line(sq(x0, y0, t), sq(x1, y1, t), q));
        want.push(line(sq(x0, y0, 0.0), sq(x0, y0, t), 1));
    }
    let sag = sagitta(r, phi);
    // the shortest edges: the hole's chord, the thickness, and the
    // square's step nearest a side's middle, w tan(phi)
    let l_min = chord(r, phi).min(t).min(w * phi.tan());
    let tl = tolerances(&pose, sag, (2.0 * w * w + t * t).sqrt(), l_min, r, phi);
    Ok(vec![Run {
        label: format!("{n} segments"),
        shape: Shape::HoledPlate {
            half_width: w,
            thickness: t,
            hole_radius: r,
            segments: n,
        },
        pose,
        deflection: None,
        kinds: None,
        body: None,
        want: posed(want, &pose),
        mesh_deflection: sag,
        tol_deflection: tl.deflection,
        tol_len: tl.len,
        tol_ang: tl.ang,
    }])
}

/// The grooved coil (rung AK.6, 1.25.0's item 5): its groove's tube, a
/// `helix` (no crest: the land is not asked for), in three runs: `segments`
/// chords across the groove, each turning under [`CURVE_DIHEDRAL`] (one
/// smooth region), and `segments_coarse`, each turning by more but under
/// the start check's `MAX_TESSELLATION_TURN` (pi / 3), as the example
/// kit's drums are cut (T2's and L5's: four chords of 30 degrees), with the
/// other hand; and those coarse chords over `turns_short` turns of
/// `stations_short` (one of 16: each chord's strip 32 facets, whose own
/// screw is ill-conditioned, so the sweep grows over it on the screw of
/// its neighbours).  The coil's section is the meshgen's: the land at `radius -
/// groove_radius cos(extent)`, swept from `phase` for `turns` turns of the
/// screw `z = zeta + k theta`, `k = hand pitch / (2 pi)`, so the centre line
/// runs from z = `k phase` to `k (phase + 2 pi turns)` and is at `phase`
/// about z (from +x) at its lower end either way (whole turns).  The
/// deflection is the larger of the land's chord over a station step and
/// the groove's over a chord (the land, a cylinder's band, is fitted and
/// is the largest radius; the inner side's is smaller).
fn drum_groove(p: &Json) -> Result<Vec<Run>, String> {
    let (r, g, e) = (
        param(p, "radius")?,
        param(p, "groove_radius")?,
        param(p, "extent")?,
    );
    let (pitch, hand0, phase) = (param(p, "pitch")?, param(p, "hand")?, param(p, "phase")?);
    let (turns, n) = (count(p, "turns")?, count(p, "stations")?);
    let (m_fine, m_coarse) = (count(p, "segments")?, count(p, "segments_coarse")?);
    let (radius_in, width) = (param(p, "radius_in")?, param(p, "width")?);
    let pose = pose(p)?;
    let land = r - g * e.cos();
    // the most a groove's chord may turn and still read as a curve's
    // tessellation (the start check's MAX_TESSELLATION_TURN)
    let tessellation = involve_geom::fit::HELIX_CHORD_TURN;
    let mut out = Vec::new();
    let (turns_short, n_short) = (count(p, "turns_short")?, count(p, "stations_short")?);
    for (m, hand, turns, n) in [
        (m_fine, hand0, turns, n),
        (m_coarse, -hand0, turns, n),
        (m_coarse, hand0, turns_short, n_short),
    ] {
        let phi = TWO_PI / f64::from(n);
        if phi >= CURVE_DIHEDRAL {
            return Err(format!(
                "{n} stations a turn: the sweep's own chords are not a curve's"
            ));
        }
        let db = 2.0 * e / f64::from(m);
        let fine = m == m_fine;
        if fine && db >= CURVE_DIHEDRAL {
            return Err(format!(
                "segments {m}: chords of {db} rad are not one smooth region"
            ));
        }
        if !fine && !(CURVE_DIHEDRAL..tessellation).contains(&db) {
            return Err(format!(
                "segments_coarse {m}: chords of {db} rad are not the drums' sharp chords"
            ));
        }
        if (m as usize) < involve_geom::fit::MIN_ARC_CHORDS {
            return Err(format!("segments {m}: fewer chords than an arc needs"));
        }
        let k = hand * pitch / TWO_PI;
        let sweep = TWO_PI * f64::from(turns);
        let (za, zb) = (k * phase, k * (phase + sweep));
        let z = (za.min(zb), za.max(zb));
        let want = vec![Want {
            patch: Patch::Helix {
                point: [0.0; 3],
                axis: Z,
                e1: X,
                radius: r,
                groove_radius: g,
                pitch,
                hand,
                phase: phase.rem_euclid(TWO_PI),
                extent: e,
                z,
            },
            count: Count::Facets(2 * (m * n * turns) as usize),
            hull: None,
        }];
        let (sag_land, sag_groove) = (sagitta(land, phi), sagitta(g, db));
        let (sag, r_max, step) = if sag_land >= sag_groove {
            (sag_land, land, phi)
        } else {
            (sag_groove, g, db)
        };
        // the shortest mesh edge: a groove chord, a land band's width, a
        // station's chord on the inner side, the cap's fan to the groove's
        // bottom
        let l_min = chord(g, db)
            .min(width / 2.0 - g * e.sin())
            .min(chord(radius_in, phi))
            .min((r - g - radius_in) / 2.0)
            .min(land - radius_in);
        let reach = land.hypot(za.abs().max(zb.abs()) + width / 2.0);
        let t = tolerances(&pose, sag, reach, l_min, r_max, step);
        out.push(Run {
            label: format!("{m} chords, hand {hand}, {turns} x {n}"),
            shape: Shape::DrumGroove {
                radius: r,
                groove_radius: g,
                extent: e,
                pitch,
                hand,
                phase,
                turns,
                stations: n,
                segments: m,
                radius_in,
                width,
            },
            pose,
            deflection: None,
            kinds: Some("helix"),
            body: None,
            want: posed(want, &pose),
            mesh_deflection: sag,
            tol_deflection: t.deflection,
            tol_len: t.len,
            tol_ang: t.ang,
        });
    }
    Ok(out)
}

/// The plain block (rung AK.7): six rectangles, each its whole face (two
/// facets), and twelve sharp straight edges of one mesh edge each; no
/// curve, so the deflection inferred is the float32 floor `2 U32 |p|max`,
/// `|p|max` the farthest posed corner; and the whole mesh is one box, the
/// body's `shape` centred at the box's middle along the posed x, y and z.
fn block(p: &Json) -> Result<Vec<Run>, String> {
    let size = vec_of(p.get("size").ok_or("params.json: no size")?)?;
    let pose = pose(p)?;
    let [a, b, c] = size;
    let rect = |corners: [V3; 4], normal: V3| least_rect(&corners, normal, 2);
    let mut want = vec![
        rect([[0.0; 3], [0.0, b, 0.0], [a, b, 0.0], [a, 0.0, 0.0]], NZ),
        rect([[0.0, 0.0, c], [a, 0.0, c], [a, b, c], [0.0, b, c]], Z),
        rect([[a, 0.0, 0.0], [a, b, 0.0], [a, b, c], [a, 0.0, c]], X),
        rect(
            [[0.0; 3], [0.0, 0.0, c], [0.0, b, c], [0.0, b, 0.0]],
            [-1.0, 0.0, 0.0],
        ),
        rect(
            [[0.0; 3], [a, 0.0, 0.0], [a, 0.0, c], [0.0, 0.0, c]],
            [0.0, -1.0, 0.0],
        ),
        rect(
            [[0.0, b, 0.0], [0.0, b, c], [a, b, c], [a, b, 0.0]],
            [0.0, 1.0, 0.0],
        ),
    ];
    let corners: Vec<V3> = (0..8)
        .map(|k| {
            let on = |bit: u32, x: f64| if k >> bit & 1 == 1 { x } else { 0.0 };
            [on(0, a), on(1, b), on(2, c)]
        })
        .collect();
    // the twelve edges: each pair of corners one bit apart
    for (i, &s) in corners.iter().enumerate() {
        for bit in 0..3 {
            if i >> bit & 1 == 0 {
                want.push(line(s, corners[i | 1 << bit], 1));
            }
        }
    }
    let p_max = corners
        .iter()
        .map(|&q| norm(pose.place(q)))
        .fold(0.0, f64::max);
    let floor = 2.0 * U32 * p_max;
    let t = tolerances(&pose, 0.0, norm(size), a.min(b).min(c), 0.0, 0.0);
    Ok(vec![Run {
        label: "plain".into(),
        shape: Shape::Block { size },
        pose,
        deflection: None,
        kinds: None,
        body: Some(Body::Box {
            centre: pose.place(scale(0.5, size)),
            axes: [pose.turn(X), pose.turn([0.0, 1.0, 0.0]), pose.turn(Z)],
            size,
        }),
        want: posed(want, &pose),
        mesh_deflection: floor,
        // each stored coordinate within U32 of its double, so |p|max within
        // U32 |p|max of the posed corner's, and the floor within twice that
        tol_deflection: 2.0 * U32 * (2.0 * U32 * p_max),
        tol_len: t.len,
        tol_ang: t.ang,
    }])
}

// ------------------------------------------------------------- the harness

fn fit_dir() -> PathBuf {
    involve_testkit::repo_root().join("tests/fixtures/fit")
}

fn params(case: &Case) -> Json {
    let path = fit_dir().join(case.name).join("params.json");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let p = loads(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    // the case is chosen by its folder's name; the file's `shape` names it
    // too, held equal so the two never drift (AK.1's verifier's minor note)
    assert_eq!(
        p.get("shape").and_then(Json::as_str),
        Some(case.name),
        "{}: its shape is its folder's name",
        path.display()
    );
    p
}

fn runs(case: &Case) -> Vec<Run> {
    (case.runs)(&params(case)).unwrap_or_else(|e| panic!("{}: {e}", case.name))
}

/// The run's mesh, generated, held on its surfaces, written as STL under
/// `dir` and read back by the scene's reader.
fn write_mesh(case: &str, run: &Run, dir: &Path) -> (PathBuf, GenMesh) {
    let mesh = meshgen::generate(&run.shape, &run.pose)
        .unwrap_or_else(|e| panic!("{case} ({}): {e}", run.label));
    let on = mesh.check_on_surfaces();
    assert!(on.is_ok(), "{case} ({}): {on:?}", run.label);
    let path = dir.join(format!("{case}.stl"));
    std::fs::write(&path, mesh.stl()).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let read = involve_scene::stl::load_stl_valid(&path);
    assert!(
        read.as_ref().is_ok_and(
            |m| m.faces.len() == mesh.faces.len() && m.vertices.len() == mesh.vertices.len()
        ),
        "{case} ({}): the reader takes the STL with its facets and vertices: {:?}",
        run.label,
        read.map(|m| (m.faces.len(), m.vertices.len()))
    );
    (path, mesh)
}

fn involve(args: &[&str]) -> (i32, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_involve"))
        .args(args)
        .output()
        .unwrap_or_else(|e| panic!("involve {args:?}: {e}"));
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// A table row.
struct Row {
    case: String,
    run: String,
    what: String,
    want: String,
    got: String,
    /// error over tolerance (NaN: not compared)
    ratio: f64,
    state: &'static str,
}

/// The fitter on a run: the rows of its patches and its deflection; a case
/// on [`RED`] has its patch rows marked `red` (`red (holds)` when every row
/// holds), the command's own row kept.
fn judge_run(case: &str, run: &Run, stl: &Path) -> Vec<Row> {
    let mut rows = compare_run(case, run, stl);
    if RED.iter().any(|(n, _)| *n == case) {
        let holds = rows.iter().all(|r| r.state == "yes");
        for r in &mut rows {
            if r.what != "the command" && r.what != "its JSON" {
                r.state = if holds { "red (holds)" } else { "red" };
            }
        }
    }
    rows
}

/// The fitter's document on a run against the run's patches.
fn compare_run(case: &str, run: &Run, stl: &Path) -> Vec<Row> {
    let mut words = vec![
        "guides".to_string(),
        stl.display().to_string(),
        "--json".into(),
    ];
    if let Some(d) = run.deflection {
        words.push("--deflection".into());
        words.push(format!("{d:e}"));
    }
    if let Some(k) = run.kinds {
        words.push("--kinds".into());
        words.push(k.into());
    }
    let argv: Vec<&str> = words.iter().map(String::as_str).collect();
    let (code, stdout, stderr) = involve(&argv);
    let row = |what: String, want: String, got: String, ratio: f64, state| Row {
        case: case.into(),
        run: run.label.clone(),
        what,
        want,
        got,
        ratio,
        state,
    };
    let mut rows = Vec::new();
    if code != 0 {
        rows.push(row(
            "the command".into(),
            "exit 0".into(),
            format!("exit {code}: {}", stderr.lines().next().unwrap_or("")),
            f64::INFINITY,
            "NO",
        ));
        return rows;
    }
    match loads(&stdout) {
        Ok(doc) => judge_doc(case, run, &doc),
        Err(e) => {
            rows.push(row(
                "its JSON".into(),
                "a document".into(),
                e.to_string(),
                f64::INFINITY,
                "NO",
            ));
            rows
        }
    }
}

/// The fitter's document against a run's patches: a row each wanted patch
/// (the closest fitted one of its form, not taken by another), a row each
/// fitted patch nothing wanted, and the deflection's row.
fn judge_doc(case: &str, run: &Run, doc: &Json) -> Vec<Row> {
    let row = |what: String, want: String, got: String, ratio: f64, state| Row {
        case: case.into(),
        run: run.label.clone(),
        what,
        want,
        got,
        ratio,
        state,
    };
    let mut rows = Vec::new();
    let guides = match doc.get("guides") {
        Some(Json::Array(a)) => a.clone(),
        _ => Vec::new(),
    };
    let patches = match doc.get("patches") {
        Some(Json::Array(a)) => a.clone(),
        _ => Vec::new(),
    };
    let mut got: Vec<Option<(Patch, Option<Count>)>> = guides
        .iter()
        .enumerate()
        .map(|(i, g)| {
            let c = patches.get(i).and_then(|p| {
                p.get("facets")
                    .and_then(Json::as_f64)
                    .map(|x| Count::Facets(whole(x)))
                    .or_else(|| {
                        p.get("edges")
                            .and_then(Json::as_f64)
                            .map(|x| Count::Edges(whole(x)))
                    })
            });
            Patch::from_guide(g).ok().map(|p| (p, c))
        })
        .collect();
    for w in &run.want {
        // the closest fitted patch of the same form, not taken yet
        let mut best: Option<(usize, f64, &'static str)> = None;
        for (i, g) in got.iter().enumerate() {
            let Some((gp, _)) = g else { continue };
            if gp.form() != w.patch.form() {
                continue;
            }
            let mut j = Judge::new(run.tol_len, run.tol_ang);
            j.patch(w, gp);
            if best.is_none_or(|(_, r, _)| j.worst < r) {
                best = Some((i, j.worst, j.what));
            }
        }
        match best {
            Some((i, ratio, what)) => {
                let (gp, gc) = got[i].take().unwrap_or_else(|| unreachable!());
                let counted = gc == Some(w.count);
                let pass = ratio <= 1.0 && counted;
                rows.push(row(
                    w.patch.brief(),
                    count_text(w.count),
                    format!(
                        "{} {} (worst: {what})",
                        gp.brief(),
                        gc.map_or_else(|| "no count".into(), count_text)
                    ),
                    ratio,
                    if pass { "yes" } else { "NO" },
                ));
            }
            None => rows.push(row(
                w.patch.brief(),
                count_text(w.count),
                "none fitted".into(),
                f64::INFINITY,
                "NO",
            )),
        }
    }
    for (gp, gc) in got.into_iter().flatten() {
        rows.push(row(
            "(not wanted)".into(),
            "-".into(),
            format!(
                "{} {}",
                gp.brief(),
                gc.map_or_else(|| "no count".into(), count_text)
            ),
            f64::INFINITY,
            "NO",
        ));
    }
    rows.push(shape_row(case, run, doc.get("shape")));
    let d = doc
        .get("mesh_deflection")
        .and_then(Json::as_f64)
        .unwrap_or(f64::NAN);
    let err = (d - run.mesh_deflection).abs();
    let ratio = if run.tol_deflection > 0.0 {
        err / run.tol_deflection
    } else if err == 0.0 {
        0.0
    } else {
        f64::INFINITY
    };
    rows.push(row(
        "mesh_deflection".into(),
        format!("{:.6e}", run.mesh_deflection),
        format!("{d:.6e}"),
        ratio,
        if ratio <= 1.0 { "yes" } else { "NO" },
    ));
    rows
}

/// The rotation of the unit quaternion `q` (x y z w) applied to `v`.
fn quat_turn(q: [f64; 4], v: V3) -> V3 {
    let n = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    let (u, w) = ([q[0] / n, q[1] / n, q[2] / n], q[3] / n);
    // v + 2 w (u x v) + 2 u x (u x v)
    let t = scale(2.0, cross(u, v));
    add(add(v, scale(w, t)), cross(u, t))
}

/// The document's `shape` (rung AK.7) against the run's body: its type,
/// sizes, centre and axes within the run's tolerances, or absent where the
/// run has none.
fn shape_row(case: &str, run: &Run, got: Option<&Json>) -> Row {
    let row = |want: String, got: String, ratio: f64| Row {
        case: case.into(),
        run: run.label.clone(),
        what: "shape".into(),
        want,
        got,
        ratio,
        state: if ratio <= 1.0 { "yes" } else { "NO" },
    };
    let Some(want) = run.body else {
        return match got {
            None => row("none".into(), "none".into(), 0.0),
            Some(g) => row("none".into(), format!("{g:?}"), f64::INFINITY),
        };
    };
    let wtext = match want {
        Body::Cylinder { radius, length, .. } => {
            format!("cylinder r {radius:.4e} l {length:.4e}")
        }
        Body::Box { size, .. } => format!("box {:.4e} {:.4e} {:.4e}", size[0], size[1], size[2]),
    };
    let Some(g) = got else {
        return row(wtext, "none".into(), f64::INFINITY);
    };
    let ty = g.get("type").and_then(Json::as_str).unwrap_or("");
    let off = g.get("offset");
    let position = off
        .and_then(|o| o.get("position"))
        .and_then(|v| vec_of(v).ok())
        .unwrap_or([f64::NAN; 3]);
    let q: [f64; 4] = match off.and_then(|o| o.get("quaternion")) {
        Some(Json::Array(a)) if a.len() == 4 => {
            let c = |k: usize| a[k].as_f64().unwrap_or(f64::NAN);
            [c(0), c(1), c(2), c(3)]
        }
        _ => [f64::NAN; 4],
    };
    let (tl, ta) = (run.tol_len, run.tol_ang);
    // a direction up to its sign
    let along = |w: V3, g: V3| norm(sub(w, g)).min(norm(add(w, g)));
    let (ratio, text) = match want {
        Body::Cylinder {
            centre,
            axis,
            radius,
            length,
        } if ty == "cylinder" => {
            let num = |k: &str| g.get(k).and_then(Json::as_f64).unwrap_or(f64::NAN);
            let (r, l) = (num("radius"), num("length"));
            let worst = [
                (r - radius).abs() / tl,
                (l - length).abs() / tl,
                norm(sub(position, centre)) / tl,
                along(axis, quat_turn(q, Z)) / ta,
            ]
            .into_iter()
            .fold(0.0, f64::max);
            (worst, format!("cylinder r {r:.6e} l {l:.6e}"))
        }
        Body::Box { centre, axes, size } if ty == "box" => {
            let s = g
                .get("size")
                .and_then(|v| vec_of(v).ok())
                .unwrap_or([f64::NAN; 3]);
            let mine = [X, [0.0, 1.0, 0.0], Z].map(|e| quat_turn(q, e));
            let mut worst = norm(sub(position, centre)) / tl;
            for k in 0..3 {
                // the printed side along the wanted one's direction
                let best = (0..3)
                    .map(|j| (along(axes[k], mine[j]) / ta).max((s[j] - size[k]).abs() / tl))
                    .fold(f64::INFINITY, f64::min);
                worst = worst.max(best);
            }
            (worst, format!("box {:.6e} {:.6e} {:.6e}", s[0], s[1], s[2]))
        }
        _ => (f64::INFINITY, format!("{g:?}")),
    };
    row(
        wtext,
        text,
        if ratio.is_nan() { f64::INFINITY } else { ratio },
    )
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a count the fitter printed: a small whole number, and a wrong one fails its row"
)]
fn whole(x: f64) -> usize {
    x.max(0.0) as usize
}

fn count_text(c: Count) -> String {
    match c {
        Count::Facets(n) => format!("{n} facets"),
        Count::Edges(n) => format!("{n} edges"),
    }
}

fn table(rows: &[Row]) -> String {
    let mut t = String::new();
    let _ = writeln!(
        t,
        "{:<15} {:<34} {:<44} {:>12} {:>10}  {:<7} got",
        "case", "run", "patch", "want", "err/tol", "pass"
    );
    for r in rows {
        let _ = writeln!(
            t,
            "{:<15} {:<34} {:<44} {:>12} {:>10.3e}  {:<7} {}",
            r.case, r.run, r.what, r.want, r.ratio, r.state, r.got
        );
    }
    let _ = writeln!(t, "{} rows", rows.len());
    t
}

#[test]
fn fit_folders_and_cases_match_one_for_one() {
    let mut folders: Vec<String> = std::fs::read_dir(fit_dir())
        .unwrap_or_else(|e| panic!("tests/fixtures/fit: {e}"))
        .filter_map(Result::ok)
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    folders.sort();
    let mut cases: Vec<String> = CASES.iter().map(|c| c.name.to_string()).collect();
    cases.sort();
    assert_eq!(folders, cases, "tests/fixtures/fit's folders against CASES");
    for (name, _) in RED {
        assert!(
            cases.iter().any(|c| c == name),
            "RED names {name}, not a case"
        );
    }
    for case in CASES {
        let files: Vec<String> = std::fs::read_dir(fit_dir().join(case.name))
            .unwrap_or_else(|e| panic!("{}: {e}", case.name))
            .filter_map(Result::ok)
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(files, ["params.json"], "{}: params.json alone", case.name);
    }
}

/// A scene whose fixed body `Part` has the run's STL as its mesh and
/// `guides` as its guides, beside the least a tendon scene needed before
/// 2.0.0 (two slides and a cord between them, far from the part; rung AN.4
/// lets a scene go without the cord), for `involve check`; in version 19's
/// layout (rung AN.6: the check refuses an earlier version), the cord in
/// `cords`.
fn oracle_scene(run: &Run, stl: &Path, guides: &[String]) -> String {
    format!(
        "{{\"involve_scene\": 19, \"mesh_deflection\": {},\n\
                 \"bodies\": [\n\
                 {{\"name\": \"Part\", \"kind\": \"fixed\", \"mesh\": {:?},\n\
                 \"guides\": [\n{}\n]}},\n\
                 {{\"name\": \"A\", \"kind\": \"slide\", \"position\": [1, 0, 0], \"axis\": [0, 0, -1], \"mass\": 0.1}},\n\
                 {{\"name\": \"B\", \"kind\": \"slide\", \"position\": [1.1, 0, 0], \"axis\": [0, 0, -1], \"mass\": 0.1}}],\n\
                 \"scenario\": {{\"duration\": 0.01, \"output_rate\": 100}},\n\
                 \"cords\": [{{\"name\": \"c\", \"EA\": 2000, \"diameter\": 0.001,\n\
                 \"nodes\": [{{\"type\": \"end\", \"body\": \"A\", \"point\": [0, 0, 0]}},\n\
                 {{\"type\": \"end\", \"body\": \"B\", \"point\": [0, 0, 0]}}]}}]}}\n",
        num(run.mesh_deflection),
        stl.file_name()
            .map(|f| f.to_string_lossy().into_owned())
            .unwrap_or_default(),
        guides.join(",\n")
    )
}

#[test]
fn every_derived_patch_is_on_its_mesh() {
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "fit-oracle");
    for case in CASES {
        for (k, run) in runs(case).iter().enumerate() {
            let (stl, _) = write_mesh(case.name, run, &dir);
            let guides: Vec<String> = run
                .want
                .iter()
                .enumerate()
                .map(|(i, w)| w.patch.guide(&format!("{}-{}", w.patch.kind(), i + 1)))
                .collect();
            let scene = oracle_scene(run, &stl, &guides);
            let path = dir.join(format!("{}-{k}.json", case.name));
            std::fs::write(&path, &scene).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            let (code, stdout, stderr) = involve(&["check", &path.display().to_string()]);
            println!(
                "{} ({}): exit {code}\n{stdout}{stderr}",
                case.name, run.label
            );
            assert!(
                code == 0
                    && !stdout.contains("guide_off_mesh")
                    && !stderr.contains("guide_off_mesh"),
                "{} ({}): the derived patches as guides are refused by involve check (exit \
                 {code}):\n{stdout}\n{stderr}\nthe scene:\n{scene}",
                case.name,
                run.label
            );
        }
    }
}

#[test]
fn every_fit_case_holds() {
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "fit-ladder");
    let mut rows = Vec::new();
    for case in CASES {
        for run in runs(case) {
            let (stl, _) = write_mesh(case.name, &run, &dir);
            rows.extend(judge_run(case.name, &run, &stl));
        }
    }
    println!("{}", table(&rows));
    for (name, awaits) in RED {
        println!("red: {name} waits for {awaits}");
    }
    let failed: Vec<String> = rows
        .iter()
        .filter(|r| !matches!(r.state, "yes" | "red" | "red (holds)"))
        .map(|r| format!("{} ({}): {} [{}]", r.case, r.run, r.what, r.state))
        .collect();
    assert!(
        failed.is_empty(),
        "fit ladder rows that do not hold: {failed:#?}"
    );
}

/// The fitter's output is a function of the mesh alone (rung AK.3's pass
/// line): each run of each case, fitted twice, prints the same bytes on
/// stdout and on stderr.
#[test]
fn each_fit_case_prints_the_same_bytes_twice() {
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "fit-twice");
    let mut n = 0;
    for case in CASES {
        for run in runs(case) {
            let (stl, _) = write_mesh(case.name, &run, &dir);
            let mut words = vec!["guides".to_string(), stl.display().to_string()];
            if let Some(d) = run.deflection {
                words.push("--deflection".into());
                words.push(format!("{d:e}"));
            }
            for json in [false, true] {
                let mut w = words.clone();
                if json {
                    w.push("--json".into());
                }
                let argv: Vec<&str> = w.iter().map(String::as_str).collect();
                let first = involve(&argv);
                let second = involve(&argv);
                assert_eq!(first.0, 0, "{} ({}): {}", case.name, run.label, first.2);
                assert!(
                    first == second,
                    "{} ({}), --json {json}: two runs differ",
                    case.name,
                    run.label
                );
                println!(
                    "{:<15} {:<34} --json {json:<5}  {} + {} bytes, twice the same",
                    case.name,
                    run.label,
                    first.1.len(),
                    first.2.len()
                );
                n += 1;
            }
        }
    }
    let runs_n: usize = CASES.iter().map(|c| runs(c).len()).sum();
    assert_eq!(n, 2 * runs_n, "every run, with and without --json");
}

/// The oracle's check is not vacuous: the tube's outside a millimetre
/// larger than the mesh's is refused by `involve check` with
/// `guide_off_mesh` (the batch's own example of a guide off its mesh).
#[test]
fn a_patch_off_its_mesh_is_refused_by_the_oracle_check() {
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "fit-oracle-off");
    let case = CASES
        .iter()
        .find(|c| c.name == "tube")
        .unwrap_or_else(|| unreachable!());
    let runs = runs(case);
    let run = &runs[0];
    let (stl, _) = write_mesh(case.name, run, &dir);
    let mut moved = run.want[0].patch.clone();
    if let Patch::Cylinder { radius, .. } = &mut moved {
        *radius += 1e-3;
    }
    let scene = oracle_scene(run, &stl, &[moved.guide("bar")]);
    let path = dir.join("off.json");
    std::fs::write(&path, &scene).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let (code, stdout, stderr) = involve(&["check", &path.display().to_string()]);
    assert!(
        code != 0 && format!("{stdout}{stderr}").contains("guide_off_mesh"),
        "a cylinder 1 mm off the tube passed involve check (exit {code}):\n{stdout}{stderr}"
    );
}

/// The fitter's document a run's own derivation would make: its patches as
/// guides, each with its count, and its deflection; `shift` moves every
/// patch by that vector first.
fn derived_doc(run: &Run, shift: V3) -> Json {
    let by = Pose {
        position: shift,
        quaternion: [0.0, 0.0, 0.0, 1.0],
    };
    let (mut guides, mut patches) = (Vec::new(), Vec::new());
    // the order reversed, so the matcher cannot lean on it
    for (i, w) in run.want.iter().enumerate().rev() {
        let name = format!("{}-{}", w.patch.kind(), i + 1);
        guides.push(w.patch.posed(&by).guide(&name));
        let (key, n) = match w.count {
            Count::Facets(n) => ("facets", n),
            Count::Edges(n) => ("edges", n),
        };
        patches.push(format!(
            "{{\"name\": \"{name}\", \"kind\": \"{}\", \"{key}\": {n}, \"residual\": 0}}",
            w.patch.kind()
        ));
    }
    // the body's shape as the format writes it: both bodies are the part's
    // own z (a cylinder's axis) or x, y, z (a box's sides) turned by the
    // run's pose, so its quaternion is the pose's
    let q = run.pose.quaternion;
    let offset = |c: V3| {
        let c = add(c, shift);
        format!(
            "\"offset\": {{\"position\": [{}, {}, {}], \"quaternion\": [{}, {}, {}, {}]}}",
            num(c[0]),
            num(c[1]),
            num(c[2]),
            num(q[0]),
            num(q[1]),
            num(q[2]),
            num(q[3])
        )
    };
    let shape = match run.body {
        None => String::new(),
        Some(Body::Cylinder {
            centre,
            radius,
            length,
            ..
        }) => format!(
            ", \"shape\": {{\"type\": \"cylinder\", \"radius\": {}, \"length\": {}, {}}}",
            num(radius),
            num(length),
            offset(centre)
        ),
        Some(Body::Box { centre, size, .. }) => format!(
            ", \"shape\": {{\"type\": \"box\", \"size\": [{}, {}, {}], {}}}",
            num(size[0]),
            num(size[1]),
            num(size[2]),
            offset(centre)
        ),
    };
    let text = format!(
        "{{\"guides\": [{}], \"mesh_deflection\": {}, \"patches\": [{}]{shape}}}",
        guides.join(", "),
        num(run.mesh_deflection),
        patches.join(", ")
    );
    loads(&text).unwrap_or_else(|e| panic!("{e}: {text}"))
}

/// The shape `involve guides` offers (rung AK.7's pass line), put in the
/// part's place with its mesh removed, is a scene `involve check` reads
/// and validates: the oracle's scene with `"shape"` for `"mesh"` and no
/// guides.  Every run with a body offers one (the prism's cylinder and the
/// block's box), and no other run does; text mode says it on stderr, its
/// stdout the guides alone.
#[test]
fn each_offered_shape_draws_its_part_without_the_mesh() {
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "fit-shape");
    let mut offered = Vec::new();
    for case in CASES {
        for (k, run) in runs(case).iter().enumerate() {
            let (stl, _) = write_mesh(case.name, run, &dir);
            let mut words = vec!["guides".to_string(), stl.display().to_string()];
            if let Some(d) = run.deflection {
                words.push("--deflection".into());
                words.push(format!("{d:e}"));
            }
            let text_argv: Vec<&str> = words.iter().map(String::as_str).collect();
            let mut json_argv = text_argv.clone();
            json_argv.push("--json");
            let (code, stdout, stderr) = involve(&json_argv);
            assert_eq!(code, 0, "{} ({}): {stderr}", case.name, run.label);
            let doc = loads(&stdout).unwrap_or_else(|e| panic!("{e}: {stdout}"));
            let (code, text_out, text_err) = involve(&text_argv);
            assert_eq!(code, 0, "{text_err}");
            assert!(!text_out.contains("\"shape\""), "{text_out}");
            let Some(shape) = doc.get("shape") else {
                assert!(
                    run.body.is_none(),
                    "{} ({}): no shape offered",
                    case.name,
                    run.label
                );
                assert!(!text_err.contains("shape"), "{text_err}");
                continue;
            };
            assert!(
                run.body.is_some(),
                "{} ({}): a shape offered on a part that is none: {shape:?}",
                case.name,
                run.label
            );
            let text = dumps(shape, &DumpOptions::compact());
            assert!(
                text_err
                    .lines()
                    .any(|l| l.starts_with("shape: ") && l.ends_with(&format!("\"shape\": {text}"))),
                "{} ({}): stderr does not give the shape {text}:\n{text_err}",
                case.name,
                run.label
            );
            let mesh = format!(
                "\"mesh\": {:?},",
                stl.file_name()
                    .map(|f| f.to_string_lossy().into_owned())
                    .unwrap_or_default()
            );
            let scene =
                oracle_scene(run, &stl, &[]).replacen(&mesh, &format!("\"shape\": {text},"), 1);
            assert!(!scene.contains("\"mesh\""), "{scene}");
            let path = dir.join(format!("{}-{k}-shape.json", case.name));
            std::fs::write(&path, &scene).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            let (code, out, err) = involve(&["check", &path.display().to_string()]);
            println!(
                "{} ({}): {text}\n  involve check, no mesh: exit {code} {}",
                case.name,
                run.label,
                out.trim()
            );
            assert_eq!(code, 0, "{scene}\n{out}\n{err}");
            offered.push(case.name);
        }
    }
    assert_eq!(offered, ["prism", "block"], "the runs that offer a shape");
}

/// The matcher takes each run's derivation, written as the fitter's
/// document, as a fit that holds (every row `yes`, the order and every
/// guide's `ref` and form as `guide()` writes them), and refuses it moved by
/// ten times its length tolerance along a direction no axis or normal of
/// the ladder's has (every patch row `NO`), with a count off by one, or
/// with a patch missing.
#[test]
fn the_matcher_holds_the_derivation_and_refuses_it_moved() {
    for case in CASES {
        for run in runs(case) {
            let rows = judge_doc(case.name, &run, &derived_doc(&run, [0.0; 3]));
            let bad: Vec<&Row> = rows.iter().filter(|r| r.state != "yes").collect();
            assert!(
                bad.is_empty(),
                "{} ({}): {}",
                case.name,
                run.label,
                table(&rows)
            );
            let d = scale(10.0 * run.tol_len, unit([0.6, -0.48, 0.64]));
            let rows = judge_doc(case.name, &run, &derived_doc(&run, d));
            let passed: Vec<&Row> = rows
                .iter()
                // a run with no body has none moved: its shape row stays `none`
                .filter(|r| {
                    r.state == "yes"
                        && r.what != "mesh_deflection"
                        && (r.what != "shape" || run.body.is_some())
                })
                .collect();
            assert!(
                passed.is_empty(),
                "{} ({}) moved: {}",
                case.name,
                run.label,
                table(&rows)
            );
            // one count off, one patch missing
            let mut doc = derived_doc(&run, [0.0; 3]);
            if let Some(Json::Array(p)) = doc.get("patches").cloned() {
                let mut p = p;
                if let Some(first) = p.first_mut() {
                    let key = if first.get("facets").is_some() {
                        "facets"
                    } else {
                        "edges"
                    };
                    let n = first.get(key).and_then(Json::as_f64).unwrap_or(0.0);
                    first.set(key, Json::Float(n + 1.0));
                }
                doc.set("patches", Json::Array(p));
            }
            let rows = judge_doc(case.name, &run, &doc);
            assert_eq!(
                rows.iter().filter(|r| r.state == "NO").count(),
                1,
                "{}",
                table(&rows)
            );
            let mut doc = derived_doc(&run, [0.0; 3]);
            if let Some(Json::Array(g)) = doc.get("guides").cloned() {
                doc.set("guides", Json::Array(g[1..].to_vec()));
            }
            let rows = judge_doc(case.name, &run, &doc);
            assert!(
                rows.iter().any(|r| r.got == "none fitted"),
                "{}",
                table(&rows)
            );
        }
    }
}

// ------------------------------------------------------------ the least lead

/// The axial span of a groove's widest chord: the meshgen's section nodes
/// at `b_i = extent (2 i / m - 1)` about the inward radial, at `g sin(b_i)`
/// along the axis, so its largest step, the chord at the inward radial (2
/// g sin(extent / m) for an odd m, g sin(2 extent / m) for an even).
fn widest_chord_span(g: f64, extent: f64, m: u32) -> f64 {
    let b = |i: u32| extent * (2.0 * f64::from(i) / f64::from(m) - 1.0);
    (0..m)
        .map(|i| g * (b(i + 1).sin() - b(i).sin()))
        .fold(0.0, f64::max)
}

/// The helices printed and the regions unfitted, or the generator's refusal.
type Fitted = Result<(usize, usize), String>;

/// What `involve guides --kinds helix --json` gave for a coil at a lead:
/// the helices printed and the regions unfitted, or the generator's
/// refusal (no valid coil at that lead: its section wider than its width).
fn helices_at(shape: &Shape, pose: &Pose, dir: &Path) -> Fitted {
    let mesh = meshgen::generate(shape, pose)?;
    let stl = dir.join("coil.stl");
    std::fs::write(&stl, mesh.stl()).unwrap();
    let (code, out, err) = involve(&[
        "guides",
        &stl.display().to_string(),
        "--kinds",
        "helix",
        "--json",
    ]);
    assert_eq!(code, 0, "{err}");
    let doc = loads(&out).unwrap();
    let len = |k: &str| match doc.get(k) {
        Some(Json::Array(a)) => a.len(),
        _ => panic!("{k}: {out}"),
    };
    Ok((len("guides"), len("unfitted")))
}

/// The least lead (rung AK.13b): each of `drum_groove`'s runs, its width a
/// fixed share of its pitch (`params.json`'s width over its pitch), has its
/// lead halved from `params.json`'s until the coil prints no helix (or
/// the generator refuses it: halved once, the section is wider than the
/// width at the ladder's share), then bisected between the last lead that
/// fitted and the first that did not to `pitch / 2^15` (about 1e-7 m on
/// the ladder's 3 mm), since the halving alone brackets the bound only
/// within a factor of two.  The bound is derived: the fitter wraps the
/// section's `zeta` into a pitch-long window that opens past the widest
/// gap of its vertices' `zeta` (`fit/helix.rs`'s sweep), taken to be the
/// clearance between turns, `pitch - width`; when the groove's widest
/// chord spans more along the axis ([`widest_chord_span`]), the window
/// opens inside the groove, its arc is cut in two of fewer than
/// `MIN_ARC_CHORDS` chords each, and no helix is printed.  So the least
/// lead is `span / (1 - width / pitch)`, held inside the bisection's
/// bracket for each run: the drums' three chords (the asked coil), the
/// four fine chords (an even count, one smooth region) and the short
/// coil of 16 stations.  Every lead that fits prints exactly one helix
/// (none fragments into several) and every lead under the bound prints
/// none.  The coarse run's bound is the sentence in `fit.helix_chord_turn`
/// (`involve limits --json`), held here to the number derived.
#[test]
fn the_coil_fits_down_to_its_least_lead_as_one_helix() {
    let case = CASES.iter().find(|c| c.name == "drum_groove").unwrap();
    let p = params(case);
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "fit-least-lead");
    let (pitch0, width0) = (param(&p, "pitch").unwrap(), param(&p, "width").unwrap());
    let share = width0 / pitch0;
    let resolution = pitch0 / 2f64.powi(15);
    let mut coarse_least = None;
    for run in runs(case) {
        let Shape::DrumGroove {
            groove_radius: g,
            extent,
            segments: m,
            stations,
            ..
        } = run.shape
        else {
            panic!("{}: not a coil", run.label)
        };
        let at = |lead: f64| {
            let mut s = run.shape;
            if let Shape::DrumGroove { pitch, width, .. } = &mut s {
                *pitch = lead;
                *width = share * lead;
            }
            helices_at(&s, &run.pose, &dir)
        };
        let span = widest_chord_span(g, extent, m);
        let least = span / (1.0 - share);
        // the bound is the fitter's, not the generator's: a coil at it is
        // valid (its groove's width 2 g sin(extent) under its width) ...
        assert!(
            2.0 * g * extent.sin() < share * least,
            "{}: the least lead {least} is the generator's",
            run.label
        );
        // ... and the land beside the groove spans less than the chord, so
        // the widest gap is the chord or the clearance, as derived
        assert!(share * least / 2.0 - g * extent.sin() < span);
        let mut rows: Vec<(f64, Fitted)> = Vec::new();
        let mut lead = pitch0;
        loop {
            let got = at(lead);
            let fitted = matches!(got, Ok((h, _)) if h > 0);
            rows.push((lead, got));
            if !fitted {
                break;
            }
            lead /= 2.0;
        }
        let halvings = rows.len();
        let (mut lo, mut hi) = (lead, 2.0 * lead);
        assert!(halvings > 1, "{}: the ladder's own lead fits", run.label);
        while hi - lo > resolution {
            let mid = f64::midpoint(lo, hi);
            let got = at(mid);
            if matches!(got, Ok((h, _)) if h > 0) {
                hi = mid;
            } else {
                lo = mid;
            }
            rows.push((mid, got));
        }
        println!(
            "{} (width {share:.3} of the pitch): halved, then bisected",
            run.label
        );
        println!("  {:>22}  {:>7}  unfitted", "pitch (m)", "helices");
        for (i, (lead, got)) in rows.iter().enumerate() {
            if i == halvings {
                println!("  -- bisection to {resolution:e} m");
            }
            match got {
                Ok((h, u)) => println!("  {lead:>22}  {h:>7}  {u}"),
                Err(e) => println!("  {lead:>22}  refused  {e}"),
            }
        }
        println!("  least lead fitted: in ({lo}, {hi}]; derived {span} / (1 - {share}) = {least}");
        assert!(
            lo < least && least <= hi,
            "{}: the derived least lead {least} outside the measured ({lo}, {hi}]",
            run.label
        );
        // one helix wherever the coil fits, none under the bound
        for (lead, got) in &rows {
            let want = usize::from(*lead >= hi);
            match got {
                Ok((h, _)) => assert_eq!(*h, want, "{} at {lead}", run.label),
                Err(e) => assert!(*lead < least, "{} at {lead}: {e}", run.label),
            }
        }
        if m == count(&p, "segments_coarse").unwrap() && stations == count(&p, "stations").unwrap()
        {
            coarse_least = Some((m, least));
        }
    }
    // the limits table's sentence: the drums' chords over the ladder's turns
    let (m, least) = coarse_least.expect("the coarse run of the ladder's stations");
    let (code, out, err) = involve(&["limits", "--json"]);
    assert_eq!(code, 0, "{err}");
    let doc = loads(&out).unwrap();
    let what = doc
        .get("fit")
        .and_then(|f| f.get("helix_chord_turn"))
        .and_then(|k| k.get("what"))
        .and_then(Json::as_str)
        .unwrap()
        .to_string();
    let said = format!(
        "drum_groove at its {m} coarse chords (groove_radius {} m, extent {} rad, its width \
         scaled with the pitch from {width0} m at {pitch0} m) is fitted down to a lead of \
         {least:.7} m",
        param(&p, "groove_radius").unwrap(),
        param(&p, "extent").unwrap(),
    );
    assert!(
        what.contains(&said),
        "fit.helix_chord_turn says\n{what}\nnot\n{said}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

// ---------------------------------------------------------- the steepest lead

/// The steep sweep's factor from one lead to the next (rung AL.13): fine
/// enough that a lead the coil does not fit between two it does is seen
/// (1.25.0's verifier saw leads above about 0.18 of a turn a
/// circumference print no helix at some leads and one at others; the
/// refinement's early stop, `fit/helix.rs`'s `refine`), and coarse enough
/// that the walk from the ladder's pitch to the bound is a hundred runs.
const STEEP_STEP: f64 = 1.025;

/// How many leads past the measured bound the sweep also runs, each
/// [`STEEP_STEP`] steeper than the last: none may print a helix.
const STEEP_PAST: i32 = 12;

/// A point of the section plane through the axis: its distance from the
/// groove's centre line toward the axis's side negative (the radial
/// offset, `rho - radius`), and its offset along the axis.
type Sec = [f64; 2];

/// The swept section's surface near the groove, in [`Sec`] coordinates:
/// the meshgen's groove nodes `g (-cos b_i, sin b_i)` at `b_i = extent (2
/// i / m - 1)` (the section's chords, which the mesh's facets hold exactly
/// at a station), and the land either side of the lips, run on along the
/// axis by one `g` (farther than any sample's nearest point: the land runs
/// on to the section's width, and a pipe's sample stands within `g` of
/// the lip).
fn groove_section(g: f64, extent: f64, m: u32) -> Vec<Sec> {
    let b = |i: u32| extent * (2.0 * f64::from(i) / f64::from(m) - 1.0);
    let mut pts: Vec<Sec> = (0..=m).map(|i| [-g * b(i).cos(), g * b(i).sin()]).collect();
    let (first, last) = (pts[0], pts[pts.len() - 1]);
    pts.insert(0, [first[0], first[1] - g]);
    pts.push([last[0], last[1] + g]);
    pts
}

/// Where the scene format's `helix` puts its sample at `phi` from the
/// inward radial, seen in the section plane at the sample's own angle
/// (`involve_monitors::guides::sample`): the pipe's circle lies in the
/// plane normal to the centre line, whose binormal is `cos(alpha)` along
/// the axis and `-sin(alpha)` along the turn (`tan(alpha) = k / radius`,
/// `k` the advance a radian), so its point at `phi` sits `g sin(phi)
/// sin(alpha)` round the turn from the centre-line point it was made at;
/// there the centre line is `k` times that angle lower, and the sample is
/// `g sin(phi) cos(alpha) + k atan(g sin(phi) sin(alpha) / (radius - g
/// cos(phi)))` along the axis from it (to first order `g sin(phi)
/// sec(alpha)`: the pipe's axial section is an ellipse that the swept
/// circle's `g` fits only at `phi` 0), at `hypot(radius - g cos(phi), g
/// sin(phi) sin(alpha))` from the axis.
fn pipe_sample(phi: f64, g: f64, radius: f64, k: f64) -> Sec {
    let alpha = (k / radius).atan();
    let (across, round) = (radius - g * phi.cos(), g * phi.sin() * alpha.sin());
    [
        across.hypot(round) - radius,
        g * phi.sin() * alpha.cos() + k * (round / across).atan(),
    ]
}

/// A point's distance from a polyline.
fn polyline_distance(p: Sec, pts: &[Sec]) -> f64 {
    pts.windows(2)
        .map(|w| {
            let (a, b) = (w[0], w[1]);
            let d = [b[0] - a[0], b[1] - a[1]];
            let t = (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / (d[0] * d[0] + d[1] * d[1]))
                .clamp(0.0, 1.0);
            (p[0] - a[0] - t * d[0]).hypot(p[1] - a[1] - t * d[1])
        })
        .fold(f64::INFINITY, f64::min)
}

/// The steep bound's derivation (rung AL.13): what the start check's rule
/// sees of a coil's printed helix, from the generator's parameters and
/// the judge's own rules.
struct Steep {
    /// The groove's section near its tube ([`groove_section`]).
    section: Vec<Sec>,
    /// The angles from the inward radial the judge samples the tube at:
    /// `linspace(-extent, extent, n)`, `n = ceil(2 extent g / step) + 1`
    /// (`guides::count`), its step the particle spacing or the chord whose
    /// sag on the tube is the deflection, the finer (`check::guide_step`).
    phis: Vec<f64>,
    groove_radius: f64,
    radius: f64,
    /// The deepest a sample may stand inside the part and pass: the
    /// judge's tolerance, `guide_tolerance_deflections` times the
    /// deflection (the fitter's inferred one, the largest chordal sagitta
    /// of the groove's chords and its rings').
    tolerance: f64,
    /// How far inside the sweep the mesh's rings' chords lie at most
    /// between two stations: the lip's ring, the groove's widest,
    /// `(radius - g cos(extent)) (1 - cos(pi / stations))`.
    ring_sag: f64,
}

impl Steep {
    /// The deepest of the pipe's samples inside the section's chords at a
    /// station, at `lead`: every sample there stands outside the swept
    /// circle (an ellipse about it), on the material's side.
    fn depth(&self, lead: f64) -> f64 {
        self.phis
            .iter()
            .map(|&phi| {
                let p = pipe_sample(phi, self.groove_radius, self.radius, lead / TAU);
                polyline_distance(p, &self.section)
            })
            .fold(0.0, f64::max)
    }

    /// The lead at which `depth - less` reaches the tolerance, by
    /// bisection in `(lo, hi)` (the depth grows with the lead).
    fn lead_where(&self, less: f64, mut lo: f64, mut hi: f64) -> f64 {
        assert!(self.depth(lo) - less < self.tolerance && self.depth(hi) - less > self.tolerance);
        while hi - lo > 1e-12 {
            let mid = f64::midpoint(lo, hi);
            if self.depth(mid) - less > self.tolerance {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        hi
    }
}

/// The steepest lead (rung AL.13, 1.25.0's carried note): each of
/// `drum_groove`'s runs of 48 stations a turn (the drums' coil, at its 3
/// coarse chords and its 4 fine), its width the ladder's share of its
/// pitch, has its lead raised from `params.json`'s by [`STEEP_STEP`] until
/// the coil prints no helix, then bisected to `pitch / 2^15` between the
/// last lead that fitted and the first that did not; every lead of the
/// walk under the bound prints exactly one helix (none is lost at random:
/// the refinement's early stop, which lost them from about 0.0150 m, is
/// gone), and [`STEEP_PAST`] leads past it print none, each withheld by
/// the start check's rule for samples inside the part.
///
/// The bound is derived ([`Steep`]): the scene format's `helix` is the
/// pipe about the groove's centre line, a circle in the plane normal to
/// it, while the mesh is the sweep of a circle in the plane through the
/// axis; the pipe's axial section is wider than the swept circle by
/// about `sec(alpha)`, so its samples off the inward radial stand inside
/// the part, deeper as the lead steepens.  At a station the mesh holds
/// the section's chords exactly ([`Steep::depth`]); between stations its
/// rings' chords lie inside the sweep by at most [`Steep::ring_sag`],
/// toward the axis, which makes a sample shallower.  The judge refuses a
/// sample deeper than its tolerance, so the coil is fitted at every lead
/// whose depth at the stations is within the tolerance and refused at
/// every lead whose depth less the rings' sag passes it: the measured
/// bound lies between those two leads, for each run.  The coarse run's
/// bound and the two derived leads are the sentence in
/// `fit.helix_chord_turn` (`involve limits --json`), held here.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "the walk, the bisection, the derivation and the sentence, each reading the one before"
)]
fn the_coil_fits_up_to_its_steepest_lead_as_one_helix() {
    let case = CASES.iter().find(|c| c.name == "drum_groove").unwrap();
    let p = params(case);
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "fit-steep-lead");
    let (pitch0, width0) = (param(&p, "pitch").unwrap(), param(&p, "width").unwrap());
    let share = width0 / pitch0;
    let resolution = pitch0 / 2f64.powi(15);
    let stations0 = count(&p, "stations").unwrap();
    // the judge's rules, from the binary and the scene reader
    let (code, out, err) = involve(&["limits", "--json"]);
    assert_eq!(code, 0, "{err}");
    let limits = loads(&out).unwrap();
    let start_key = |k: &str| {
        limits
            .get("start")
            .and_then(|s| s.get(k))
            .and_then(|v| v.get("value"))
            .and_then(Json::as_f64)
            .unwrap_or_else(|| panic!("start.{k}"))
    };
    let tolerance_deflections = start_key("guide_tolerance_deflections");
    let spacing = involve_scene::Scene::parse(r#"{"involve_scene": 3, "bodies": []}"#, None)
        .unwrap()
        .solver
        .spacing;
    let mut coarse = None;
    for run in runs(case) {
        let Shape::DrumGroove {
            radius,
            groove_radius: g,
            extent,
            segments: m,
            stations,
            ..
        } = run.shape
        else {
            panic!("{}: not a coil", run.label)
        };
        if stations != stations0 {
            continue;
        }
        let at = |lead: f64| {
            let mut s = run.shape;
            if let Shape::DrumGroove { pitch, width, .. } = &mut s {
                *pitch = lead;
                *width = share * lead;
            }
            let mesh = meshgen::generate(&s, &run.pose).unwrap();
            let stl = dir.join("coil.stl");
            std::fs::write(&stl, mesh.stl()).unwrap();
            let (code, out, err) = involve(&[
                "guides",
                &stl.display().to_string(),
                "--kinds",
                "helix",
                "--json",
            ]);
            assert_eq!(code, 0, "{err}");
            loads(&out).unwrap()
        };
        let helices = |doc: &Json| match doc.get("guides") {
            Some(Json::Array(a)) => a.len(),
            _ => panic!("no guides"),
        };
        // the derivation, from the generator's parameters
        let ring_sag = (radius - g * extent.cos()) * (1.0 - (PI / f64::from(stations)).cos());
        let chord_sag = g * (1.0 - (extent / f64::from(m)).cos());
        let deflection = ring_sag.max(chord_sag);
        let judged_at = spacing.min((8.0 * g * deflection).sqrt());
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a sample count of a few: the judge's own ceil + 1"
        )]
        let n = ((2.0 * extent * g / judged_at).ceil() as usize + 1).max(2);
        #[expect(clippy::cast_precision_loss, reason = "an index of a few")]
        let phis: Vec<f64> = (0..n)
            .map(|j| -extent + 2.0 * extent * j as f64 / (n - 1) as f64)
            .collect();
        let steep = Steep {
            section: groove_section(g, extent, m),
            phis,
            groove_radius: g,
            radius,
            tolerance: tolerance_deflections * deflection,
            ring_sag,
        };
        // the walk up
        let mut rows: Vec<(f64, usize, String)> = Vec::new();
        let mut lead = pitch0;
        let first = loop {
            let doc = at(lead);
            let mesh_deflection = doc.get("mesh_deflection").and_then(Json::as_f64).unwrap();
            assert!(
                // a sagitta of float32 vertices: each corner moved by at
                // most U32 |p| (the posed coil's corners within its pose's
                // offset and its reach), the sag a difference of two
                (mesh_deflection - deflection).abs()
                    <= 4.0 * U32 * (norm(run.pose.position) + radius + 3.0 * lead),
                "{} at {lead}: the inferred deflection {mesh_deflection} is not the derived \
                 {deflection}",
                run.label
            );
            let h = helices(&doc);
            rows.push((lead, h, String::new()));
            if h == 0 {
                break doc;
            }
            assert_eq!(h, 1, "{} at {lead}: one helix", run.label);
            lead *= STEEP_STEP;
        };
        let walked = rows.len();
        assert!(walked > 1, "{}: the ladder's own lead fits", run.label);
        let why = |doc: &Json| match doc.get("withheld") {
            Some(Json::Array(a)) => a
                .iter()
                .filter_map(|w| w.get("why").and_then(Json::as_str))
                .collect::<Vec<_>>()
                .join("; "),
            _ => String::new(),
        };
        rows.last_mut().unwrap().2 = why(&first);
        let (mut lo, mut hi) = (lead / STEEP_STEP, lead);
        while hi - lo > resolution {
            let mid = f64::midpoint(lo, hi);
            let doc = at(mid);
            let h = helices(&doc);
            if h == 0 {
                hi = mid;
            } else {
                assert_eq!(h, 1, "{} at {mid}: one helix", run.label);
                lo = mid;
            }
            rows.push((mid, h, why(&doc)));
        }
        for j in 1..=STEEP_PAST {
            let past = hi * STEEP_STEP.powi(j);
            let doc = at(past);
            rows.push((past, helices(&doc), why(&doc)));
        }
        let fits = steep.lead_where(0.0, pitch0, 4.0 * hi);
        let refused = steep.lead_where(steep.ring_sag, pitch0, 4.0 * hi);
        println!(
            "{} (width {share:.3} of the pitch): walked by {STEEP_STEP}, bisected, then past",
            run.label
        );
        println!("  {:>22}  {:>7}  withheld", "pitch (m)", "helices");
        for (i, (lead, h, w)) in rows.iter().enumerate() {
            if i == walked {
                println!("  -- bisection to {resolution:e} m");
            }
            println!("  {lead:>22}  {h:>7}  {w}");
        }
        println!(
            "  steepest lead fitted: in ({lo}, {hi}], {:.3} of a turn a circumference; derived: \
             fitted to {fits} (depth at the stations {:.4e} m within the tolerance {:.4e} m), \
             refused from {refused} (less the rings' sag {:.4e} m)",
            hi / (TAU * radius),
            steep.depth(fits),
            steep.tolerance,
            steep.ring_sag
        );
        assert!(
            fits < hi && lo < refused,
            "{}: the measured bound ({lo}, {hi}] outside the derived [{fits}, {refused}]",
            run.label
        );
        for (lead, h, w) in &rows {
            if *lead <= lo {
                assert_eq!(*h, 1, "{} at {lead}", run.label);
            } else {
                assert_eq!(*h, 0, "{} at {lead}", run.label);
                assert!(
                    w.contains("inside the part") && !w.contains(" 0 inside the part"),
                    "{} at {lead}: withheld for samples inside the part, not {w:?}",
                    run.label
                );
            }
        }
        if m == count(&p, "segments_coarse").unwrap() {
            coarse = Some((m, radius, hi, fits, refused));
        }
    }
    // the limits table's sentence, beside the least lead
    let (m, radius, hi, fits, refused) = coarse.expect("the coarse run of the drums' stations");
    let what = limits
        .get("fit")
        .and_then(|f| f.get("helix_chord_turn"))
        .and_then(|k| k.get("what"))
        .and_then(Json::as_str)
        .unwrap()
        .to_string();
    let said = format!(
        "drum_groove at its {m} coarse chords and {stations0} stations a turn (radius {radius} m) is \
         fitted up to a lead of {hi:.5} m, {:.2} of a turn a circumference, and withheld above it",
        hi / (TAU * radius),
    );
    let derived = format!("between a lead of {fits:.5} m and {refused:.5} m");
    assert!(
        what.contains(&said) && what.contains(&derived),
        "fit.helix_chord_turn says\n{what}\nnot\n{said}\nnor\n{derived}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

// ---------------------------------------------------------------- numbers

/// `guides.default_ref(axis)`: world x made perpendicular to the axis, or
/// world y within `acos(REF_FALLBACK_X)` of x.
fn default_ref(ax: V3) -> V3 {
    let w = if ax[0].abs() < REF_FALLBACK_X {
        X
    } else {
        [0.0, 1.0, 0.0]
    };
    unit(radial(w, ax))
}

fn vec_of(v: &Json) -> Result<V3, String> {
    match v {
        Json::Array(a) if a.len() == 3 => {
            let x: Vec<f64> = a.iter().filter_map(Json::as_f64).collect();
            if x.len() == 3 {
                Ok([x[0], x[1], x[2]])
            } else {
                Err(format!("not three numbers: {}", v.brief()))
            }
        }
        _ => Err(format!("not three numbers: {}", v.brief())),
    }
}

fn num(x: f64) -> String {
    // Rust's shortest round-trip form; a JSON number for every finite x
    let s = format!("{x:?}");
    if x.is_infinite() { "null".into() } else { s }
}

fn vec3(v: V3) -> String {
    format!("[{}, {}, {}]", num(v[0]), num(v[1]), num(v[2]))
}

fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn scale(s: f64, a: V3) -> V3 {
    [s * a[0], s * a[1], s * a[2]]
}

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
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

fn radial(d: V3, axis: V3) -> V3 {
    let a = unit(axis);
    sub(d, scale(dot(d, a), a))
}

/// The lead at which 1.26.0's record found the one-turn coil of 16
/// stations printing no helix (its CHANGELOG's known limit; rung AM.18
/// re-measured it on 1.26.0's fitter: that lead fits there, and leads
/// scattered about it do not, 5 of 251 between 0.050 and 0.075 m by 1e-4).
const SHORT_MISS: f64 = 0.0618;

/// The grid the short coil is walked on about [`SHORT_MISS`]: from
/// `SHORT_MISS / SHORT_BAND` to `SHORT_MISS * SHORT_BAND` in steps of
/// `SHORT_MISS / SHORT_STEPS` (6.18e-5 m, finer than the 1e-4 m grid that
/// found five misses).
const SHORT_BAND: f64 = 1.25;
const SHORT_STEPS: f64 = 1000.0;

/// The one-turn coil of 16 stations (rung AM.18, 1.26.0's carried note):
/// `drum_groove`'s short run (its 3 coarse chords, one turn of
/// `stations_short`, its width the ladder's share of its pitch) prints one
/// helix, every field of it within the ladder's tolerances
/// (`compare_run`), at [`SHORT_MISS`], at every lead of the walk by
/// [`STEEP_STEP`] from `params.json`'s up to the grid, and at every lead
/// of the grid.
///
/// What missed, traced at 0.0516 m: the screw refined (its along-edges
/// within 3.3e-9 m of a `tol` of 3.0e-8 m) and the group was the same as
/// at 0.0517 m, but the section had 7 nodes for 6, one of them a single
/// vertex exactly a pitch from its 16 siblings.  The section's window
/// opened *at* the first vertex past the widest gap of the vertices'
/// axial places, and the wrap (`zref + (z - zref) mod pitch`) and the
/// gap's reckoning (`z mod pitch`) round differently, so a vertex of the
/// node at the opening could land a hair under it and wrap a whole pitch
/// away; the node split, the groove's chain broke, and no arc of three
/// chords was left.  The window now opens at the gap's middle
/// (`fit/helix.rs`'s sweep), half the gap from every vertex, as a
/// circular sample is cut at the middle of its widest empty arc.
#[test]
fn the_short_coil_fits_at_every_lead_as_one_helix() {
    let case = CASES.iter().find(|c| c.name == "drum_groove").unwrap();
    let p = params(case);
    let dir = involve_testkit::scratch(env!("CARGO_TARGET_TMPDIR"), "fit-short-coil");
    let (pitch0, width0) = (param(&p, "pitch").unwrap(), param(&p, "width").unwrap());
    let share = width0 / pitch0;
    let short = (
        count(&p, "turns_short").unwrap(),
        count(&p, "stations_short").unwrap(),
    );
    let mut leads = vec![SHORT_MISS];
    let mut lead = pitch0;
    while lead < SHORT_MISS / SHORT_BAND {
        leads.push(lead);
        lead *= STEEP_STEP;
    }
    let (lo, hi, step) = (
        SHORT_MISS / SHORT_BAND,
        SHORT_MISS * SHORT_BAND,
        SHORT_MISS / SHORT_STEPS,
    );
    leads.extend(
        (0..)
            .map(|i| lo + f64::from(i) * step)
            .take_while(|&l| l <= hi),
    );
    let mut missed = Vec::new();
    for &lead in &leads {
        let mut q = p.clone();
        q.set("pitch", Json::Float(lead));
        q.set("width", Json::Float(share * lead));
        let run = (case.runs)(&q)
            .unwrap_or_else(|e| panic!("drum_groove at {lead}: {e}"))
            .into_iter()
            .find(|r| matches!(r.shape, Shape::DrumGroove { turns, stations, .. } if (turns, stations) == short))
            .expect("the short run");
        let (stl, _) = write_mesh(case.name, &run, &dir);
        let rows = compare_run(case.name, &run, &stl);
        if rows.iter().any(|r| r.state != "yes") {
            missed.push(format!("at {lead}:\n{}", table(&rows)));
        }
    }
    println!(
        "{} (width {share:.3} of the pitch): {} leads, {SHORT_MISS} among them, {} missed",
        case.name,
        leads.len(),
        missed.len()
    );
    assert!(missed.is_empty(), "{}", missed.join("\n"));
    // the limits table's sentence, from the walk's own ends
    let (code, out, err) = involve(&["limits", "--json"]);
    assert_eq!(code, 0, "{err}");
    let what = loads(&out)
        .unwrap()
        .get("fit")
        .and_then(|f| f.get("helix_chord_turn"))
        .and_then(|k| k.get("what"))
        .and_then(Json::as_str)
        .unwrap()
        .to_string();
    let said = format!(
        "A one-turn coil of {} stations at its {} coarse chords is fitted as one helix at every \
         lead from {pitch0} m to {:.5} m, where 1.26.0 printed none at scattered leads, its \
         record naming {SHORT_MISS} m (which fits there)",
        short.1,
        count(&p, "segments_coarse").unwrap(),
        SHORT_MISS * SHORT_BAND
    );
    assert!(
        short.0 == 1 && what.contains(&said),
        "fit.helix_chord_turn says\n{what}\nnot\n{said}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
