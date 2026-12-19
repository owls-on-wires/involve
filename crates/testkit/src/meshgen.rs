//! The fit ladder's meshes (rung AK.1, 1.25.0's item 4): binary STL files
//! of seven CAD-like parts written from their parameters, so the patches a
//! fitter should find in them are known exactly and nothing is
//! transcribed.  `crates/involve/tests/fit_ladder.rs` reads each case's
//! `tests/fixtures/fit/<case>/params.json`, builds a [`Shape`] and a [`Pose`] from
//! it, writes the mesh with [`generate`] and [`GenMesh::stl`], and derives
//! the expected patches from the same parameters by its own arithmetic
//! (never from this module's surfaces).
//!
//! Every facet carries the analytic [`Surface`] it was cut from (a plane, a
//! cylinder, a torus or a screw surface), and [`GenMesh::check_on_surfaces`] holds every
//! vertex of every facet, as the STL stores it (f32), to that surface
//! within [`f32_bound`], and every facet's winding to the surface's
//! outward side: a generator that wrote a vertex off its surface, or a
//! facet inside out, fails there before a fitter is judged on it.
//!
//! The tessellation rule, which the harness's facet and edge counts are
//! derived from:
//!
//! - **Revolved** parts ([`Shape::Prism`], [`Shape::Tube`],
//!   [`Shape::RoundedRing`]): a profile in the (r, z) half-plane, counter-
//!   clockwise (the material on its left), turned about z in `n` equal
//!   steps starting at +x.  A profile point off the axis is a ring of `n`
//!   vertices, a point on it (r = 0) one vertex.  A profile segment between
//!   two rings is `n` quads, two facets each (2 n facets); a segment with an
//!   end on the axis is `n` facets (a fan about the axis vertex).  So a
//!   prism's caps are fans about their centres and a quarter-turn rounding
//!   of `m` steps is `2 n m` facets.
//! - **Extruded** ([`Shape::FilletedBlock`], [`Shape::Block`]): a profile in the (x, z)
//!   plane swept along y from 0 to the block's depth; each profile segment
//!   is one quad (two facets), and each end a fan about the profile's first
//!   point (the profile's point count less two facets).  The block's profile
//!   is its corners with the fillet's quarter circle in `m` steps between
//!   the side and the top: `m + 4` points.
//! - **The holed plate** ([`Shape::HoledPlate`]): a square of half-width
//!   `w` about the z axis from z = 0 to the thickness, a round hole of `n`
//!   steps through it.  Each hole vertex at angle `2 pi k / n` is joined to
//!   the point where its ray meets the square (`n` a multiple of 8, so the
//!   corners are rays' points); each face is the quad strip between the two
//!   rings (2 n facets), the bore 2 n facets, and each side the quads
//!   between its `n / 4 + 1` points top and bottom (2 n facets in all).
//!
//! - **The grooved coil** ([`Shape::DrumGroove`], rung AK.6): its axial
//!   section's `segments + 5` nodes swept by the screw in `stations` steps
//!   a turn over `turns` turns, each section segment between two stations
//!   a quad (2 facets: `2 (segments + 5) stations turns` in all), each cap
//!   a fan of `segments + 5` facets about the section's centre.
//!
//! Every part is built in its own frame and then posed (a rotation, then
//! a translation) in f64 before it is written, so a fitter that assumed
//! world axes fails on it.

#![expect(
    clippy::many_single_char_names,
    reason = "the geometry's symbols as its formulas name them (points a b c d, radii r, heights h z)"
)]

use std::f64::consts::PI;

/// A point or a direction (m).
pub type V3 = [f64; 3];

/// f32's unit roundoff: writing a coordinate `x` as f32 (round to nearest)
/// moves it by at most `U32 |x|`, `f32::EPSILON / 2` = 2^-24.
pub const U32: f64 = f32::EPSILON as f64 / 2.0;

/// How far a vertex `p`, written as f32, may lie from a surface of size
/// `size` (its largest radius, 0 for a plane) that the f64 vertex was on:
/// [`U32`] `|p|` for the rounding (each coordinate moves at most `U32 |x|`,
/// so the point at most `U32 |p|`, and a distance to a plane, a cylinder or
/// a torus is 1-Lipschitz in the point), plus `16 f64::EPSILON (|p| +
/// size)` for the f64 arithmetic of the pose and of the distance itself (a
/// rotation, a translation, a hypot and a subtraction, a few roundings of
/// numbers no larger than those).
#[must_use]
pub fn f32_bound(p: V3, size: f64) -> f64 {
    let n = norm(p);
    U32 * n + 16.0 * f64::EPSILON * (n + size)
}

/// A rigid placement: the part's frame turned by `quaternion` (x, y, z, w;
/// normalised here) and then moved by `position`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    /// Where the part's origin goes (m).
    pub position: V3,
    /// Its orientation, x y z w.
    pub quaternion: [f64; 4],
}

impl Pose {
    /// No motion.
    pub const IDENTITY: Self = Self {
        position: [0.0; 3],
        quaternion: [0.0, 0.0, 0.0, 1.0],
    };

    /// A direction turned by the pose.
    #[must_use]
    pub fn turn(&self, v: V3) -> V3 {
        let [x, y, z, w] = self.quaternion;
        let n = (x * x + y * y + z * z + w * w).sqrt();
        let (q, w) = ([x / n, y / n, z / n], w / n);
        // v + 2 w (q x v) + 2 q x (q x v)
        let t = cross(q, v);
        let u = cross(q, t);
        [
            v[0] + 2.0 * (w * t[0] + u[0]),
            v[1] + 2.0 * (w * t[1] + u[1]),
            v[2] + 2.0 * (w * t[2] + u[2]),
        ]
    }

    /// A point placed by the pose.
    #[must_use]
    pub fn place(&self, p: V3) -> V3 {
        add(self.turn(p), self.position)
    }
}

/// One of the six parts, by its parameters (m; counts of steps).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    /// A regular `sides`-gon of circumradius `radius` about z, from z = 0
    /// to `height`; a vertex at +x.
    Prism {
        /// The polygon's sides (at least 3).
        sides: u32,
        /// Its circumradius.
        radius: f64,
        /// The extrusion's length along z.
        height: f64,
    },
    /// A tube about z from z = 0 to `height`, its bore `radius_in`, its
    /// outside `radius_out`, both in `segments` steps.
    Tube {
        /// The steps about the axis (at least 3).
        segments: u32,
        /// The bore's radius.
        radius_in: f64,
        /// The outside's radius.
        radius_out: f64,
        /// Its length along z.
        height: f64,
    },
    /// A [`Shape::Tube`] whose outer top edge is rounded with radius
    /// `rounding`, a quarter turn in `rounding_segments` steps: a torus of
    /// major radius `radius_out - rounding` about z, its circle at z =
    /// `height - rounding`.
    RoundedRing {
        /// The steps about the axis (at least 3).
        segments: u32,
        /// The steps across the rounding's quarter turn (at least 1).
        rounding_segments: u32,
        /// The bore's radius.
        radius_in: f64,
        /// The outside's radius.
        radius_out: f64,
        /// Its length along z.
        height: f64,
        /// The rounding's radius, under `radius_out - radius_in` and
        /// `height`.
        rounding: f64,
    },
    /// The box from the origin to `size` (x, y, z) whose edge at x =
    /// `size[0]`, z = `size[2]` (along y) is a fillet of radius `fillet` in
    /// `segments` steps.
    FilletedBlock {
        /// The box's sides along x, y and z.
        size: V3,
        /// The fillet's radius, under the x and z sides.
        fillet: f64,
        /// The steps across the fillet's quarter turn (at least 1).
        segments: u32,
    },
    /// The plain box from the origin to `size` (x, y, z) (rung AK.7: a mesh
    /// that is one box, so the fitter offers a body's `shape`).
    Block {
        /// The box's sides along x, y and z.
        size: V3,
    },
    /// A square plate of half-width `half_width` about z, from z = 0 to
    /// `thickness`, with a round hole of `hole_radius` about z in `segments`
    /// steps (a multiple of 8).
    HoledPlate {
        /// Half the square's side.
        half_width: f64,
        /// Its thickness along z.
        thickness: f64,
        /// The hole's radius, under `half_width`.
        hole_radius: f64,
        /// The hole's steps (a multiple of 8, at least 8).
        segments: u32,
    },
    /// A coil with a drum's groove on its outer face (rung AK.6): the
    /// axial section from `radius_in` to the land, `width` along z about
    /// zeta = 0, whose outer side is cut by the groove's circle of
    /// `groove_radius` about (`radius`, 0) over `extent` either side of the
    /// inward radial (the land at `radius - groove_radius cos(extent)`),
    /// swept about z by the screw `z = zeta + k theta`, `k = hand pitch /
    /// (2 pi)`, from theta = 0 for `turns` turns in `stations` steps a turn,
    /// and capped by its two meridian sections (theta from `phase`).
    DrumGroove {
        /// The groove's centre line's radius.
        radius: f64,
        /// The groove's radius.
        groove_radius: f64,
        /// The groove's half-angle about the inward radial (rad), where it
        /// meets the land.
        extent: f64,
        /// The axial advance a turn.
        pitch: f64,
        /// The hand: +1 right, -1 left.
        hand: f64,
        /// The angle about z (from +x) of the first station, where the
        /// groove's centre line is at z = `k phase`.
        phase: f64,
        /// The whole turns swept (at least 1).
        turns: u32,
        /// The steps a turn (at least 3).
        stations: u32,
        /// The chords across the groove (at least 1).
        segments: u32,
        /// The coil's inner radius.
        radius_in: f64,
        /// The section's axial width, under the pitch.
        width: f64,
    },
}

/// An analytic surface a facet was cut from, in the posed frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Surface {
    /// A plane through `point`, `normal` (unit) pointing out of the part.
    Plane {
        /// A point of it.
        point: V3,
        /// Its outward unit normal.
        normal: V3,
    },
    /// A cylinder about the line through `point` along `axis` (unit);
    /// `inward` when the part is outside it (a bore).
    Cylinder {
        /// A point of its axis.
        point: V3,
        /// Its unit axis.
        axis: V3,
        /// Its radius.
        radius: f64,
        /// A bore: the outward side faces the axis.
        inward: bool,
    },
    /// A torus: the tube of radius `minor` about the circle of radius
    /// `major` about `axis` (unit) through `centre`; the part inside the
    /// tube.
    Torus {
        /// The circle's centre.
        centre: V3,
        /// Its unit axis.
        axis: V3,
        /// The circle's radius.
        major: f64,
        /// The tube's radius.
        minor: f64,
    },
    /// A screw surface (rung AK.6): the section `curve`, given in the axial
    /// half-plane's `(rho, zeta)` (the distance from `axis` through `point`
    /// and `zeta = z - k theta`, theta about `axis` from `reference`), swept
    /// by the screw of `k` (m a radian).
    Helical {
        /// A point of the axis (z and theta 0).
        point: V3,
        /// Its unit axis.
        axis: V3,
        /// Where theta is measured from (unit, across the axis).
        reference: V3,
        /// The advance a radian (`hand pitch / (2 pi)`).
        k: f64,
        /// The section.
        curve: Section,
    },
}

/// A screw surface's section in its axial half-plane `(rho, zeta)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Section {
    /// The circle of `radius` about `(rho, zeta)`; the part outside it (a
    /// groove: the outward side faces the centre).
    Groove {
        /// The centre.
        centre: [f64; 2],
        /// The radius.
        radius: f64,
    },
    /// The line through `point` whose outward unit normal is `normal`.
    Line {
        /// A point of it.
        point: [f64; 2],
        /// Its outward unit normal.
        normal: [f64; 2],
    },
}

impl Surface {
    /// The distance from `p` to the surface (m, unsigned).
    #[must_use]
    pub fn distance(&self, p: V3) -> f64 {
        match *self {
            Self::Plane { point, normal } => dot(sub(p, point), normal).abs(),
            Self::Cylinder {
                point,
                axis,
                radius,
                ..
            } => (norm(radial(sub(p, point), axis)) - radius).abs(),
            Self::Torus {
                centre,
                axis,
                major,
                minor,
            } => {
                let d = sub(p, centre);
                let z = dot(d, axis);
                (norm(radial(d, axis)) - major).hypot(z) - minor
            }
            .abs(),
            Self::Helical {
                point,
                axis,
                reference,
                k,
                curve,
            } => {
                // the section's distance over the map's Lipschitz constant
                // at p: d rho = e_rho . dx and d zeta = (e_z - (k / rho)
                // e_theta) . dx, orthogonal rows of norms 1 and sqrt(1 +
                // (k / rho)^2), so a point within D of the surface maps
                // within D sqrt(1 + (k / rho)^2) of the section (to first
                // order), and this is at most the 3-D distance
                let (q, _, _) = screw_map(p, point, axis, reference, k, curve.zeta());
                let lip = (1.0 + (k / q[0]).powi(2)).sqrt();
                curve.distance(q) / lip
            }
        }
    }

    /// The outward direction at (or nearest) `p`, not unit.
    #[must_use]
    pub fn outward(&self, p: V3) -> V3 {
        match *self {
            Self::Plane { normal, .. } => normal,
            Self::Cylinder {
                point,
                axis,
                inward,
                ..
            } => {
                let r = radial(sub(p, point), axis);
                if inward { scale(-1.0, r) } else { r }
            }
            Self::Torus {
                centre,
                axis,
                major,
                ..
            } => {
                let d = sub(p, centre);
                let r = radial(d, axis);
                let n = norm(r);
                let c = if n > 0.0 { scale(major / n, r) } else { r };
                sub(d, c)
            }
            Self::Helical {
                point,
                axis,
                reference,
                k,
                curve,
            } => {
                // the section's outward normal (n_rho, n_zeta) is the
                // surface's along e_rho and (e_z - (k / rho) e_theta), the
                // gradients of rho and zeta
                let (q, e_rho, e_theta) = screw_map(p, point, axis, reference, k, curve.zeta());
                let [nr, nz] = curve.outward(q);
                add(
                    scale(nr, e_rho),
                    scale(nz, sub(axis, scale(k / q[0], e_theta))),
                )
            }
        }
    }

    /// The surface's size: its largest radius (0 for a plane).
    #[must_use]
    pub const fn size(&self) -> f64 {
        match *self {
            Self::Plane { .. } => 0.0,
            Self::Cylinder { radius, .. } => radius,
            Self::Torus { major, minor, .. } => major + minor,
            Self::Helical { curve, .. } => curve.reach(),
        }
    }

    fn posed(&self, pose: &Pose) -> Self {
        match *self {
            Self::Plane { point, normal } => Self::Plane {
                point: pose.place(point),
                normal: pose.turn(normal),
            },
            Self::Cylinder {
                point,
                axis,
                radius,
                inward,
            } => Self::Cylinder {
                point: pose.place(point),
                axis: pose.turn(axis),
                radius,
                inward,
            },
            Self::Torus {
                centre,
                axis,
                major,
                minor,
            } => Self::Torus {
                centre: pose.place(centre),
                axis: pose.turn(axis),
                major,
                minor,
            },
            Self::Helical {
                point,
                axis,
                reference,
                k,
                curve,
            } => Self::Helical {
                point: pose.place(point),
                axis: pose.turn(axis),
                reference: pose.turn(reference),
                k,
                curve,
            },
        }
    }
}

impl Section {
    /// The zeta about which a point's zeta is wrapped (within half a pitch).
    const fn zeta(&self) -> f64 {
        match *self {
            Self::Groove { centre, .. } => centre[1],
            Self::Line { point, .. } => point[1],
        }
    }

    fn distance(&self, q: [f64; 2]) -> f64 {
        match *self {
            Self::Groove { centre, radius } => {
                ((q[0] - centre[0]).hypot(q[1] - centre[1]) - radius).abs()
            }
            Self::Line { point, normal } => {
                ((q[0] - point[0]) * normal[0] + (q[1] - point[1]) * normal[1]).abs()
            }
        }
    }

    fn outward(&self, q: [f64; 2]) -> [f64; 2] {
        match *self {
            Self::Groove { centre, .. } => [centre[0] - q[0], centre[1] - q[1]],
            Self::Line { normal, .. } => normal,
        }
    }

    /// Its size for [`f32_bound`]: the farthest it reaches from the axis.
    const fn reach(&self) -> f64 {
        match *self {
            Self::Groove { centre, radius } => centre[0] + radius,
            Self::Line { point, .. } => point[0],
        }
    }
}

/// `p` in a screw's axial half-plane: `(rho, zeta)`, zeta wrapped within
/// half a pitch (`2 pi |k|`) of `zeta_ref`, and the radial and tangential
/// unit directions at p.
fn screw_map(
    p: V3,
    point: V3,
    axis: V3,
    reference: V3,
    k: f64,
    zeta_ref: f64,
) -> ([f64; 2], V3, V3) {
    let d = sub(p, point);
    let z = dot(d, axis);
    let r = radial(d, axis);
    let rho = norm(r);
    let e2 = cross(axis, reference);
    let theta = dot(r, e2).atan2(dot(r, reference));
    let pitch = 2.0 * PI * k.abs();
    let zeta = z - k * theta;
    let zeta = zeta_ref + (zeta - zeta_ref + pitch / 2.0).rem_euclid(pitch) - pitch / 2.0;
    let e_rho = scale(1.0 / rho, r);
    ([rho, zeta], e_rho, cross(axis, e_rho))
}

/// A generated mesh: its vertices (f64, posed, before the STL's f32), its
/// facets (counter-clockwise seen from outside) and the surface each facet
/// was cut from.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GenMesh {
    /// The vertices, posed.
    pub vertices: Vec<V3>,
    /// The facets, three indices into `vertices` each.
    pub faces: Vec<[u32; 3]>,
    /// The facet `k`'s surface: an index into `surfaces`.
    pub surface_of: Vec<usize>,
    /// The analytic surfaces, posed.
    pub surfaces: Vec<Surface>,
}

/// What [`GenMesh::check_on_surfaces`] measured: the worst vertex's
/// distance to its facet's surface as a share of its [`f32_bound`]
/// (at most 1 when it passes), and the facet count.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OnSurfaces {
    /// The largest distance over bound, over every facet's vertices.
    pub worst: f64,
    /// The facets checked.
    pub facets: usize,
}

impl GenMesh {
    /// The vertices as the STL stores them: each coordinate rounded to f32
    /// and widened back.
    #[must_use]
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the STL's own rounding to f32, the point of the function"
    )]
    pub fn written_vertices(&self) -> Vec<V3> {
        self.vertices
            .iter()
            .map(|p| p.map(|x| f64::from(x as f32)))
            .collect()
    }

    /// The binary STL: an 80-byte header, the facet count, and each facet's
    /// normal, three vertices (f32, little-endian) and a zero attribute.
    #[must_use]
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the STL's format is f32 and a u32 count; the ladder's meshes have hundreds of facets"
    )]
    pub fn stl(&self) -> Vec<u8> {
        let w = self.written_vertices();
        let mut out = Vec::with_capacity(84 + 50 * self.faces.len());
        let mut header = [b' '; 80];
        let name = b"involve-testkit meshgen";
        header[..name.len()].copy_from_slice(name);
        out.extend_from_slice(&header);
        out.extend_from_slice(&(self.faces.len() as u32).to_le_bytes());
        for f in &self.faces {
            let [a, b, c] = f.map(|i| w[i as usize]);
            let n = cross(sub(b, a), sub(c, a));
            let l = norm(n);
            let n = if l > 0.0 { scale(1.0 / l, n) } else { n };
            for x in n.iter().chain(&a).chain(&b).chain(&c) {
                out.extend_from_slice(&(*x as f32).to_le_bytes());
            }
            out.extend_from_slice(&[0, 0]);
        }
        out
    }

    /// Holds every facet's three vertices, as written ([`Self::written_vertices`]),
    /// to the facet's surface within [`f32_bound`], and every facet's winding
    /// to the surface's outward side at its centroid (a positive dot of its
    /// normal with [`Surface::outward`]).
    ///
    /// # Errors
    ///
    /// The first facet off its surface or inside out, named, or a facet
    /// without a surface.
    pub fn check_on_surfaces(&self) -> Result<OnSurfaces, String> {
        let w = self.written_vertices();
        let mut worst: f64 = 0.0;
        if self.surface_of.len() != self.faces.len() {
            return Err(format!(
                "{} facets and {} surfaces of facets",
                self.faces.len(),
                self.surface_of.len()
            ));
        }
        for (k, (f, &s)) in self.faces.iter().zip(&self.surface_of).enumerate() {
            let Some(surface) = self.surfaces.get(s) else {
                return Err(format!("facet {k}: no surface {s}"));
            };
            let [a, b, c] = f.map(|i| w[i as usize]);
            for p in [a, b, c] {
                let d = surface.distance(p);
                let bound = f32_bound(p, surface.size());
                if d > bound {
                    return Err(format!(
                        "facet {k}: vertex {p:?} is {d:e} m off its surface {surface:?}, past the \
                         f32 bound {bound:e} m"
                    ));
                }
                worst = worst.max(d / bound);
            }
            let centroid = scale(1.0 / 3.0, add(add(a, b), c));
            let n = cross(sub(b, a), sub(c, a));
            if dot(n, surface.outward(centroid)) <= 0.0 {
                return Err(format!(
                    "facet {k} ({a:?}, {b:?}, {c:?}) faces into its part (surface {surface:?})"
                ));
            }
        }
        Ok(OnSurfaces {
            worst,
            facets: self.faces.len(),
        })
    }
}

/// The part `shape` placed by `pose`.
///
/// # Errors
///
/// Parameters that do not make the part: a count under its least, a
/// length not positive and finite, a radius past its room, a plate whose
/// hole's steps are not a multiple of 8.
#[expect(
    clippy::too_many_lines,
    reason = "one profile a shape, side by side so each reads against the others"
)]
pub fn generate(shape: &Shape, pose: &Pose) -> Result<GenMesh, String> {
    validate(shape)?;
    let mut b = Builder::default();
    match *shape {
        Shape::Prism {
            sides,
            radius,
            height,
        } => {
            let side = cylinder([0.0; 3], radius, false);
            b.revolve(
                sides,
                &[(0.0, 0.0), (radius, 0.0), (radius, height), (0.0, height)],
                &[
                    plane([0.0; 3], [0.0, 0.0, -1.0]),
                    side,
                    plane([0.0, 0.0, height], [0.0, 0.0, 1.0]),
                ],
            );
        }
        Shape::Tube {
            segments,
            radius_in,
            radius_out,
            height,
        } => b.revolve(
            segments,
            &[
                (radius_out, 0.0),
                (radius_out, height),
                (radius_in, height),
                (radius_in, 0.0),
                (radius_out, 0.0),
            ],
            &[
                cylinder([0.0; 3], radius_out, false),
                plane([0.0, 0.0, height], [0.0, 0.0, 1.0]),
                cylinder([0.0; 3], radius_in, true),
                plane([0.0; 3], [0.0, 0.0, -1.0]),
            ],
        ),
        Shape::RoundedRing {
            segments,
            rounding_segments: m,
            radius_in,
            radius_out,
            height,
            rounding,
        } => {
            let (rc, zc) = (radius_out - rounding, height - rounding);
            let mut profile = vec![(radius_out, 0.0)];
            let mut surfaces = vec![cylinder([0.0; 3], radius_out, false)];
            let torus = Surface::Torus {
                centre: [0.0, 0.0, zc],
                axis: [0.0, 0.0, 1.0],
                major: rc,
                minor: rounding,
            };
            for i in 0..=m {
                let (s, c) = quarter(i, m);
                profile.push((rc + rounding * c, zc + rounding * s));
                surfaces.push(torus);
            }
            // the last arc point's segment is the top face's, not the torus's
            surfaces.pop();
            surfaces.push(plane([0.0, 0.0, height], [0.0, 0.0, 1.0]));
            profile.extend([(radius_in, height), (radius_in, 0.0), (radius_out, 0.0)]);
            surfaces.extend([
                cylinder([0.0; 3], radius_in, true),
                plane([0.0; 3], [0.0, 0.0, -1.0]),
            ]);
            b.revolve(segments, &profile, &surfaces);
        }
        Shape::FilletedBlock {
            size: [a, depth, c],
            fillet,
            segments: m,
        } => {
            let (xc, zc) = (a - fillet, c - fillet);
            let mut profile = vec![(0.0, 0.0), (a, 0.0)];
            let mut surfaces = vec![
                plane([0.0; 3], [0.0, 0.0, -1.0]),
                plane([a, 0.0, 0.0], [1.0, 0.0, 0.0]),
            ];
            let round = Surface::Cylinder {
                point: [xc, 0.0, zc],
                axis: [0.0, 1.0, 0.0],
                radius: fillet,
                inward: false,
            };
            for i in 0..=m {
                let (s, co) = quarter(i, m);
                profile.push((xc + fillet * co, zc + fillet * s));
                surfaces.push(round);
            }
            surfaces.pop();
            surfaces.push(plane([0.0, 0.0, c], [0.0, 0.0, 1.0]));
            profile.push((0.0, c));
            surfaces.push(plane([0.0; 3], [-1.0, 0.0, 0.0]));
            b.extrude(
                &profile,
                &surfaces,
                depth,
                plane([0.0; 3], [0.0, -1.0, 0.0]),
                plane([0.0, depth, 0.0], [0.0, 1.0, 0.0]),
            );
        }
        Shape::Block {
            size: [a, depth, c],
        } => b.extrude(
            &[(0.0, 0.0), (a, 0.0), (a, c), (0.0, c)],
            &[
                plane([0.0; 3], [0.0, 0.0, -1.0]),
                plane([a, 0.0, 0.0], [1.0, 0.0, 0.0]),
                plane([0.0, 0.0, c], [0.0, 0.0, 1.0]),
                plane([0.0; 3], [-1.0, 0.0, 0.0]),
            ],
            depth,
            plane([0.0; 3], [0.0, -1.0, 0.0]),
            plane([0.0, depth, 0.0], [0.0, 1.0, 0.0]),
        ),
        Shape::HoledPlate {
            half_width,
            thickness,
            hole_radius,
            segments,
        } => b.plate(half_width, thickness, hole_radius, segments),
        Shape::DrumGroove { .. } => b.drum_groove(shape),
    }
    Ok(b.posed(pose))
}

#[expect(
    clippy::too_many_lines,
    reason = "one arm a shape, each its parameters' rules, side by side"
)]
fn validate(shape: &Shape) -> Result<(), String> {
    let positive = |name: &str, x: f64| {
        if x.is_finite() && x > 0.0 {
            Ok(())
        } else {
            Err(format!("{name} must be positive and finite, not {x}"))
        }
    };
    let least = |name: &str, n: u32, m: u32| {
        if n >= m {
            Ok(())
        } else {
            Err(format!("{name} must be at least {m}, not {n}"))
        }
    };
    let under = |name: &str, x: f64, room: f64| {
        if x < room {
            Ok(())
        } else {
            Err(format!("{name} {x} must be under {room}"))
        }
    };
    match *shape {
        Shape::Prism {
            sides,
            radius,
            height,
        } => {
            least("sides", sides, 3)?;
            positive("radius", radius)?;
            positive("height", height)
        }
        Shape::Tube {
            segments,
            radius_in,
            radius_out,
            height,
        } => {
            least("segments", segments, 3)?;
            positive("radius_in", radius_in)?;
            positive("height", height)?;
            under("radius_in", radius_in, radius_out)
        }
        Shape::RoundedRing {
            segments,
            rounding_segments,
            radius_in,
            radius_out,
            height,
            rounding,
        } => {
            least("segments", segments, 3)?;
            least("rounding_segments", rounding_segments, 1)?;
            positive("radius_in", radius_in)?;
            positive("height", height)?;
            positive("rounding", rounding)?;
            under("radius_in", radius_in, radius_out)?;
            under("rounding", rounding, radius_out - radius_in)?;
            under("rounding", rounding, height)
        }
        Shape::FilletedBlock {
            size,
            fillet,
            segments,
        } => {
            least("segments", segments, 1)?;
            for x in size {
                positive("size", x)?;
            }
            positive("fillet", fillet)?;
            under("fillet", fillet, size[0])?;
            under("fillet", fillet, size[2])
        }
        Shape::Block { size } => {
            for x in size {
                positive("size", x)?;
            }
            Ok(())
        }
        Shape::HoledPlate {
            half_width,
            thickness,
            hole_radius,
            segments,
        } => {
            least("segments", segments, 8)?;
            if !segments.is_multiple_of(8) {
                return Err(format!("segments must be a multiple of 8, not {segments}"));
            }
            positive("thickness", thickness)?;
            positive("hole_radius", hole_radius)?;
            under("hole_radius", hole_radius, half_width)
        }
        Shape::DrumGroove {
            radius,
            groove_radius,
            extent,
            pitch,
            hand,
            phase,
            turns,
            stations,
            segments,
            radius_in,
            width,
        } => {
            if !phase.is_finite() {
                return Err(format!("phase must be finite, not {phase}"));
            }
            least("turns", turns, 1)?;
            least("stations", stations, 3)?;
            least("segments", segments, 1)?;
            positive("groove_radius", groove_radius)?;
            positive("pitch", pitch)?;
            positive("radius_in", radius_in)?;
            positive("extent", extent)?;
            if !matches!(hand.abs().total_cmp(&1.0), std::cmp::Ordering::Equal) {
                return Err(format!("hand must be 1 or -1, not {hand}"));
            }
            under("extent", extent, PI / 2.0)?;
            let land = radius - groove_radius * extent.cos();
            under("radius_in", radius_in, radius - groove_radius)?;
            under(
                "the groove's width",
                2.0 * groove_radius * extent.sin(),
                width,
            )?;
            under("width", width, pitch)?;
            // the caps are fans about the point midway between the inner
            // side and the groove's bottom: every section node must be in
            // its sight (a groove node's segment reaches its circle from
            // outside it, any other's stays off the circle)
            let (c, nodes) = groove_section(shape);
            for q in nodes {
                if !in_sight(c, q, [radius, 0.0], groove_radius) {
                    return Err(format!(
                        "the section's node {q:?} is not in sight of the cap's centre {c:?}: the \
                         groove {groove_radius} at {radius} cuts the fan (land {land})"
                    ));
                }
            }
            Ok(())
        }
    }
}

/// [`Shape::DrumGroove`]'s axial section `(rho, zeta)`: the caps' fan
/// centre and the section's nodes counter-clockwise (the material on
/// their left) from the inner bottom corner: the bottom's outer corner,
/// the land below the groove, the groove's `segments + 1` nodes from
/// `-extent` to `extent` about the inward radial, the land above, and
/// the top's two corners.
fn groove_section(shape: &Shape) -> ([f64; 2], Vec<[f64; 2]>) {
    let Shape::DrumGroove {
        radius,
        groove_radius: g,
        extent,
        segments: m,
        radius_in,
        width,
        ..
    } = *shape
    else {
        return ([0.0; 2], Vec::new());
    };
    let h = width / 2.0;
    let land = radius - g * extent.cos();
    let mut nodes = vec![[radius_in, -h], [land, -h]];
    for i in 0..=m {
        // b from -extent to extent, the ends exact on the land
        let b = extent * (2.0 * f64::from(i) / f64::from(m) - 1.0);
        nodes.push(if i == 0 {
            [land, -g * extent.sin()]
        } else if i == m {
            [land, g * extent.sin()]
        } else {
            [radius - g * b.cos(), g * b.sin()]
        });
    }
    nodes.extend([[land, h], [radius_in, h]]);
    ([f64::midpoint(radius_in, radius - g), 0.0], nodes)
}

/// Whether the segment from `c` to `q` keeps out of the circle of `r`
/// about `o` (`q` itself may lie on it, reached from outside).
fn in_sight(c: [f64; 2], q: [f64; 2], o: [f64; 2], r: f64) -> bool {
    let d = [q[0] - c[0], q[1] - c[1]];
    let w = [o[0] - c[0], o[1] - c[1]];
    let qo = [q[0] - o[0], q[1] - o[1]];
    let on = (qo[0].hypot(qo[1]) - r).abs() <= 1e-12 * r;
    if on {
        // the segment arrives from outside: (q - o) . (c - o) >= r^2
        return -qo[0] * w[0] - qo[1] * w[1] >= r * r;
    }
    let t = ((w[0] * d[0] + w[1] * d[1]) / (d[0] * d[0] + d[1] * d[1])).clamp(0.0, 1.0);
    (c[0] + t * d[0] - o[0]).hypot(c[1] + t * d[1] - o[1]) > r
}

/// (sin, cos) of the `i`-th of `m` steps over a quarter turn, the ends
/// exact (0 and 1) so the rounding meets its flat faces on their planes.
fn quarter(i: u32, m: u32) -> (f64, f64) {
    if i == 0 {
        (0.0, 1.0)
    } else if i == m {
        (1.0, 0.0)
    } else {
        let phi = PI / 2.0 * f64::from(i) / f64::from(m);
        (phi.sin(), phi.cos())
    }
}

/// (cos, sin) of `2 pi k / n`, exact at the four quarter turns.
fn turn(k: u32, n: u32) -> (f64, f64) {
    let q = 4 * u64::from(k);
    let n64 = u64::from(n);
    if q.is_multiple_of(n64) {
        match (q / n64) % 4 {
            0 => (1.0, 0.0),
            1 => (0.0, 1.0),
            2 => (-1.0, 0.0),
            _ => (0.0, -1.0),
        }
    } else {
        let a = 2.0 * PI * f64::from(k) / f64::from(n);
        (a.cos(), a.sin())
    }
}

const fn plane(point: V3, normal: V3) -> Surface {
    Surface::Plane { point, normal }
}

const fn cylinder(point: V3, radius: f64, inward: bool) -> Surface {
    Surface::Cylinder {
        point,
        axis: [0.0, 0.0, 1.0],
        radius,
        inward,
    }
}

#[derive(Default)]
struct Builder {
    vertices: Vec<V3>,
    faces: Vec<[u32; 3]>,
    surface_of: Vec<usize>,
    surfaces: Vec<Surface>,
}

impl Builder {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the ladder's meshes have hundreds of vertices, far below u32::MAX"
    )]
    fn vertex(&mut self, p: V3) -> u32 {
        self.vertices.push(p);
        (self.vertices.len() - 1) as u32
    }

    fn surface(&mut self, s: Surface) -> usize {
        if let Some(k) = self.surfaces.iter().position(|x| *x == s) {
            return k;
        }
        self.surfaces.push(s);
        self.surfaces.len() - 1
    }

    fn tri(&mut self, f: [u32; 3], s: usize) {
        self.faces.push(f);
        self.surface_of.push(s);
    }

    /// The quad a b c d (counter-clockwise from outside) as two facets.
    fn quad(&mut self, [a, b, c, d]: [u32; 4], s: usize) {
        self.tri([a, b, c], s);
        self.tri([a, c, d], s);
    }

    /// The profile `(r, z)` turned about z in `n` steps; segment `j` (from
    /// point `j` to `j + 1`) cut from `surfaces[j]`.  A closed profile
    /// repeats its first point last.
    fn revolve(&mut self, n: u32, profile: &[(f64, f64)], surfaces: &[Surface]) {
        let trig: Vec<(f64, f64)> = (0..n).map(|k| turn(k, n)).collect();
        let closed = profile.first() == profile.last();
        let points = if closed {
            &profile[..profile.len() - 1]
        } else {
            profile
        };
        // each point's ring (n vertices) or its axis vertex (one, repeated)
        let rings: Vec<Vec<u32>> = points
            .iter()
            .map(|&(r, z)| {
                if r == 0.0 {
                    let v = self.vertex([0.0, 0.0, z]);
                    vec![v; trig.len()]
                } else {
                    trig.iter()
                        .map(|&(c, s)| self.vertex([r * c, r * s, z]))
                        .collect()
                }
            })
            .collect();
        for (j, &surface) in surfaces.iter().enumerate() {
            let s = self.surface(surface);
            let (p, q) = (&rings[j], &rings[(j + 1) % rings.len()]);
            let (p_axis, q_axis) = (points[j].0 == 0.0, points[(j + 1) % points.len()].0 == 0.0);
            for k in 0..trig.len() {
                let k1 = (k + 1) % trig.len();
                let (a, b, c, d) = (p[k], p[k1], q[k1], q[k]);
                if p_axis {
                    self.tri([a, c, d], s);
                } else if q_axis {
                    self.tri([a, b, c], s);
                } else {
                    self.quad([a, b, c, d], s);
                }
            }
        }
    }

    /// The (x, z) profile (counter-clockwise with x right and z up) swept
    /// along y from 0 to `depth`; segment `j` cut from `surfaces[j]`, the
    /// last closing the profile; the ends fans about point 0.
    fn extrude(
        &mut self,
        profile: &[(f64, f64)],
        surfaces: &[Surface],
        depth: f64,
        near: Surface,
        far: Surface,
    ) {
        let front: Vec<u32> = profile
            .iter()
            .map(|&(x, z)| self.vertex([x, 0.0, z]))
            .collect();
        let back: Vec<u32> = profile
            .iter()
            .map(|&(x, z)| self.vertex([x, depth, z]))
            .collect();
        let len = profile.len();
        for (j, &surface) in surfaces.iter().enumerate() {
            let s = self.surface(surface);
            let j1 = (j + 1) % len;
            self.quad([front[j], back[j], back[j1], front[j1]], s);
        }
        let (sn, sf) = (self.surface(near), self.surface(far));
        for i in 1..len - 1 {
            self.tri([front[0], front[i], front[i + 1]], sn);
            self.tri([back[0], back[i + 1], back[i]], sf);
        }
    }

    /// [`Shape::HoledPlate`]'s faces (the module's docs).
    fn plate(&mut self, w: f64, t: f64, r: f64, n: u32) {
        let trig: Vec<(f64, f64)> = (0..n).map(|k| turn(k, n)).collect();
        // the ray at angle 2 pi k / n meets the square: on the side whose
        // axis its larger component points along, exactly on that side's
        // plane; a corner exactly at the eighth turns' odd multiples
        let outer: Vec<(f64, f64)> = (0..n)
            .map(|k| {
                let e = 8 * u64::from(k);
                let n64 = u64::from(n);
                let (c, s) = trig[k as usize];
                if e.is_multiple_of(n64) && (e / n64) % 2 == 1 {
                    (w.copysign(c), w.copysign(s))
                } else if c.abs() >= s.abs() {
                    (w.copysign(c), w * s / c.abs())
                } else {
                    (w * c / s.abs(), w.copysign(s))
                }
            })
            .collect();
        let ring = |b: &mut Self, pts: &[(f64, f64)], z: f64| -> Vec<u32> {
            pts.iter().map(|&(x, y)| b.vertex([x, y, z])).collect()
        };
        let hole: Vec<(f64, f64)> = trig.iter().map(|&(c, s)| (r * c, r * s)).collect();
        let (bo, to) = (ring(self, &outer, 0.0), ring(self, &outer, t));
        let (bi, ti) = (ring(self, &hole, 0.0), ring(self, &hole, t));
        let top = self.surface(plane([0.0, 0.0, t], [0.0, 0.0, 1.0]));
        let bottom = self.surface(plane([0.0; 3], [0.0, 0.0, -1.0]));
        let bore = self.surface(cylinder([0.0; 3], r, true));
        let len = outer.len();
        for k in 0..len {
            let k1 = (k + 1) % len;
            self.quad([to[k], to[k1], ti[k1], ti[k]], top);
            self.quad([bo[k], bi[k], bi[k1], bo[k1]], bottom);
            self.quad([bi[k1], bi[k], ti[k], ti[k1]], bore);
            // the side this outer step lies on: its midpoint's larger
            // component's axis and sign
            let (x0, y0) = outer[k];
            let (x1, y1) = outer[k1];
            let (mx, my) = (x0 + x1, y0 + y1);
            let normal = if mx.abs() >= my.abs() {
                [1.0f64.copysign(mx), 0.0, 0.0]
            } else {
                [0.0, 1.0f64.copysign(my), 0.0]
            };
            let side = self.surface(plane(scale(w, normal), normal));
            self.quad([bo[k], bo[k1], to[k1], to[k]], side);
        }
    }

    /// [`Shape::DrumGroove`]: its section ([`groove_section`]) swept by
    /// the screw, each section segment between two stations a quad cut
    /// from its screw surface (the land a cylinder), the two caps fans
    /// about the section's centre in their meridian planes.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a station's index, below the turns times the stations, far below u32::MAX"
    )]
    fn drum_groove(&mut self, shape: &Shape) {
        let Shape::DrumGroove {
            radius,
            groove_radius,
            pitch,
            hand,
            phase,
            turns,
            stations: n,
            radius_in,
            ..
        } = *shape
        else {
            return;
        };
        let k = hand * pitch / (2.0 * PI);
        let (centre, nodes) = groove_section(shape);
        let land = nodes[1][0];
        let z = [0.0, 0.0, 1.0];
        let x = [1.0, 0.0, 0.0];
        let helical = |curve: Section| Surface::Helical {
            point: [0.0; 3],
            axis: z,
            reference: x,
            k,
            curve,
        };
        let line = |point: [f64; 2], normal: [f64; 2]| helical(Section::Line { point, normal });
        let groove = helical(Section::Groove {
            centre: [radius, 0.0],
            radius: groove_radius,
        });
        let last = nodes.len() - 1;
        let m = last - 4;
        // segment j joins node j to j + 1, the last back to node 0
        let mut surfaces = vec![line(nodes[0], [0.0, -1.0]), cylinder([0.0; 3], land, false)];
        surfaces.extend(std::iter::repeat_n(groove, m));
        surfaces.extend([
            cylinder([0.0; 3], land, false),
            line(nodes[last], [0.0, 1.0]),
            cylinder([0.0; 3], radius_in, true),
        ]);
        let count = (turns * n + 1) as usize;
        let station = |i: usize| {
            #[expect(
                clippy::cast_precision_loss,
                reason = "a station's index, far below 2^53"
            )]
            let theta = phase + 2.0 * PI * i as f64 / f64::from(n);
            // exact at the quarter turns when the sweep starts at +x
            let (c, s) = if phase == 0.0 {
                turn((i % n as usize) as u32, n)
            } else {
                (theta.cos(), theta.sin())
            };
            (c, s, k * theta)
        };
        let place = |q: [f64; 2], (c, s, dz): (f64, f64, f64)| [q[0] * c, q[0] * s, q[1] + dz];
        let rings: Vec<Vec<u32>> = (0..count)
            .map(|i| {
                let st = station(i);
                nodes.iter().map(|&q| self.vertex(place(q, st))).collect()
            })
            .collect();
        for (j, &surface) in surfaces.iter().enumerate() {
            let s = self.surface(surface);
            let j1 = (j + 1) % nodes.len();
            for i in 0..count - 1 {
                let (p, q) = (&rings[i], &rings[i + 1]);
                self.quad([p[j], q[j], q[j1], p[j1]], s);
            }
        }
        for (i, outward) in [(0, -1.0), (count - 1, 1.0)] {
            let st = station(i);
            let c = self.vertex(place(centre, st));
            let normal = [-st.1 * outward, st.0 * outward, 0.0];
            let s = self.surface(plane([0.0; 3], normal));
            let ring = rings[i].clone();
            for j in 0..ring.len() {
                let j1 = (j + 1) % ring.len();
                if outward < 0.0 {
                    self.tri([c, ring[j], ring[j1]], s);
                } else {
                    self.tri([c, ring[j1], ring[j]], s);
                }
            }
        }
    }

    fn posed(self, pose: &Pose) -> GenMesh {
        GenMesh {
            vertices: self.vertices.iter().map(|&p| pose.place(p)).collect(),
            faces: self.faces,
            surface_of: self.surface_of,
            surfaces: self.surfaces.iter().map(|s| s.posed(pose)).collect(),
        }
    }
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

/// `d`'s part across the unit `axis`.
fn radial(d: V3, axis: V3) -> V3 {
    sub(d, scale(dot(d, axis), axis))
}

#[cfg(test)]
#[expect(
    clippy::unreachable,
    reason = "a test: a shape the tests chose valid that does not generate fails it"
)]
mod tests {
    use super::*;

    /// A turned and moved pose, the ladder's kind.
    const POSE: Pose = Pose {
        position: [0.1, -0.05, 0.02],
        quaternion: [0.2, -0.3, 0.4, 0.84],
    };

    fn shapes() -> [Shape; 7] {
        [
            Shape::Prism {
                sides: 48,
                radius: 0.015,
                height: 0.01,
            },
            Shape::Tube {
                segments: 48,
                radius_in: 0.006,
                radius_out: 0.01,
                height: 0.012,
            },
            Shape::RoundedRing {
                segments: 48,
                rounding_segments: 8,
                radius_in: 0.008,
                radius_out: 0.015,
                height: 0.006,
                rounding: 0.002,
            },
            Shape::FilletedBlock {
                size: [0.03, 0.02, 0.015],
                fillet: 0.004,
                segments: 8,
            },
            Shape::HoledPlate {
                half_width: 0.02,
                thickness: 0.003,
                hole_radius: 0.005,
                segments: 48,
            },
            Shape::Block {
                size: [0.03, 0.02, 0.015],
            },
            Shape::DrumGroove {
                radius: 0.012,
                groove_radius: 0.0008,
                extent: 0.9,
                pitch: 0.003,
                hand: -1.0,
                phase: 0.7,
                turns: 3,
                stations: 48,
                segments: 4,
                radius_in: 0.006,
                width: 0.0024,
            },
        ]
    }

    /// Each edge of the mesh (by vertex pair) used once each way: closed
    /// and consistently wound.
    fn watertight(m: &GenMesh) -> Result<(), String> {
        let mut edges = std::collections::BTreeMap::new();
        for f in &m.faces {
            for (a, b) in [(f[0], f[1]), (f[1], f[2]), (f[2], f[0])] {
                *edges.entry((a, b)).or_insert(0) += 1;
            }
        }
        for (&(a, b), &k) in &edges {
            if k != 1 || edges.get(&(b, a)) != Some(&1) {
                return Err(format!(
                    "edge {a}-{b}: {k} times, its twin {:?}",
                    edges.get(&(b, a))
                ));
            }
        }
        Ok(())
    }

    #[test]
    fn every_shape_is_on_its_surfaces_closed_and_outward_as_laid_and_posed() {
        for shape in shapes() {
            for pose in [Pose::IDENTITY, POSE] {
                let m = generate(&shape, &pose);
                assert!(m.is_ok(), "{shape:?}: {m:?}");
                let m = m.unwrap_or_default();
                let on = m.check_on_surfaces();
                assert!(on.is_ok(), "{shape:?} at {pose:?}: {on:?}");
                let w = watertight(&m);
                assert!(w.is_ok(), "{shape:?}: {w:?}");
                println!("{shape:?}: {on:?}");
            }
        }
    }

    #[test]
    fn the_facet_counts_are_the_tessellation_rule() {
        let counts: Vec<usize> = shapes()
            .iter()
            .map(|s| generate(s, &Pose::IDENTITY).map_or(0, |m| m.faces.len()))
            .collect();
        // prism: 2 caps of n + sides 2 n; tube: 4 segments of 2 n; ring:
        // 4 segments of 2 n and the rounding's 2 n m; block: 4 flat sides'
        // quads, the fillet's m quads, two fans of (m + 4) - 2; plate: top,
        // bottom, bore and sides, 2 n each; the plain block: 4 sides' quads
        // and two fans of 4 - 2; the grooved coil: its section's
        // g + 5 segments of 2 n a turn over t turns, two fans of g + 5
        let (n, m) = (48, 8);
        let (g, t) = (4, 3);
        assert_eq!(
            counts,
            [
                4 * n,
                8 * n,
                8 * n + 2 * n * m,
                2 * (4 + m) + 2 * (m + 2),
                8 * n,
                2 * 4 + 2 * (4 - 2),
                2 * (g + 5) * n * t + 2 * (g + 5)
            ]
        );
    }

    #[test]
    fn a_vertex_moved_off_its_surface_is_found() {
        let shape = shapes()[0];
        let Ok(mut m) = generate(&shape, &POSE) else {
            unreachable!("the prism generates")
        };
        // one f32 step and more along the first vertex's x: past the bound
        m.vertices[1][0] += 1e-6;
        assert!(m.check_on_surfaces().is_err());
        let Ok(mut m) = generate(&shape, &POSE) else {
            unreachable!("the prism generates")
        };
        m.faces[0].swap(1, 2);
        assert!(m.check_on_surfaces().is_err(), "a facet inside out");
    }

    #[test]
    fn the_stl_is_the_binary_format_of_its_size() {
        let Ok(m) = generate(&shapes()[1], &POSE) else {
            unreachable!("the tube generates")
        };
        let bytes = m.stl();
        assert_eq!(bytes.len(), 84 + 50 * m.faces.len());
        assert_eq!(
            u32::from_le_bytes([bytes[80], bytes[81], bytes[82], bytes[83]]) as usize,
            m.faces.len()
        );
    }

    #[test]
    fn parameters_that_make_no_part_are_refused() {
        let bad = [
            Shape::Prism {
                sides: 2,
                radius: 0.01,
                height: 0.01,
            },
            Shape::Tube {
                segments: 8,
                radius_in: 0.01,
                radius_out: 0.01,
                height: 0.01,
            },
            Shape::HoledPlate {
                half_width: 0.02,
                thickness: 0.003,
                hole_radius: 0.005,
                segments: 44,
            },
            Shape::FilletedBlock {
                size: [0.01, 0.01, 0.01],
                fillet: 0.01,
                segments: 4,
            },
            // a groove wider than the coil, and one whose cap fan would cut it
            Shape::DrumGroove {
                radius: 0.012,
                groove_radius: 0.002,
                extent: 0.9,
                pitch: 0.003,
                hand: 1.0,
                phase: 0.0,
                turns: 1,
                stations: 48,
                segments: 4,
                radius_in: 0.006,
                width: 0.0024,
            },
            Shape::DrumGroove {
                radius: 0.012,
                groove_radius: 0.0008,
                extent: 1.5,
                pitch: 0.03,
                hand: 1.0,
                phase: 0.0,
                turns: 1,
                stations: 48,
                segments: 4,
                radius_in: 0.0108,
                width: 0.024,
            },
        ];
        for s in bad {
            assert!(generate(&s, &Pose::IDENTITY).is_err(), "{s:?}");
        }
    }
}
