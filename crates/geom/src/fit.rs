//! The fitter (rung AK.2 of 1.25.0, item 1's first part): a facetted CAD
//! mesh segmented into the analytic patches the scene format's guides
//! name, each with its fields, its facet (or mesh edge) count and its fit
//! residual, and the mesh's chordal deflection inferred from its own
//! dihedral angles.
//!
//! **The method** (`.external`-free: 1.25.0's plan and its record state
//! the rules and their prior art).  The meshes Involve reads are
//! tessellations of CAD solids: their vertices lie on the true surfaces (to
//! the STL's float32), and a curved surface is cut into chords whose
//! neighbouring facets turn by a small angle.  So, as surface-mesh tools
//! find feature edges by a dihedral angle (OCCT `BRepMesh`'s angular
//! deflection, 0.5 rad by default; VTK's feature angle), and unlike the
//! RANSAC family built for noisy point clouds (Schnabel, Wahl and Klein
//! 2007; CGAL's shape detection), whose primitive kinds and residual test
//! are borrowed here, no sampling is needed:
//!
//! 1. a mesh edge is **smooth** when its two facets turn by less than
//!    [`CURVE_DIHEDRAL`] and, given a deflection D, the chord's sagitta it
//!    implies is at most D; any other mesh edge with two facets is
//!    **sharp**;
//! 2. the facets connected across smooth edges are a **region**;
//! 3. a region whose vertices lie on one plane is a **face** (an annulus
//!    when its outer boundary is round and any hole is round and
//!    concentric, else the least-area rectangle about it, a side on a hull
//!    edge: Freeman and Shapira 1975); one whose vertices lie on one
//!    cylinder (its axis the normals' least eigenvector, its section
//!    Kasa's algebraic circle) and on at least [`MIN_ARC_CHORDS`] flats
//!    (facets grown across coplanar smooth edges, each on its flat's
//!    seed's plane, so a fine curve's chords do not chain into one) is a
//!    **cylinder**, or a **bore** when its normals point at the axis; a
//!    face that is no annulus also gives each round hole in it as an
//!    **aperture** on the same facets, out to the nearest other boundary
//!    (rung AK.3, the owner's Q5 (a));
//! 4. a region that is neither (rung AK.3) is reduced to its 2-D profile,
//!    an extrusion's section or a surface of revolution's meridian (the
//!    `profile` module: Benkő and Várady 2004; the axis of revolution by
//!    Pottmann and Randrup 1998), whose arcs of at least
//!    [`MIN_ARC_CHORDS`] chords are a straight **edge** (a fillet,
//!    `radius_major` 0, when convex: a band tangent to a face is an edge,
//!    not a cylinder) or a torus **edge**, and whose lines are fitted as
//!    any region (faces, cylinders, bores); a bend of fewer than
//!    [`MIN_ARC_CHORDS`] chords between two lines is no curve and its
//!    lines are faces;
//! 5. the sharp mesh edges between two regions, chained, are an **edge**
//!    (straight, or a circle about its axis: `radius_minor` 0, the owner's
//!    Q4 (a): every one printed), or a **rim** where a bore meets a face,
//!    its plane the face's (Q5 (a));
//! 6. a curved region's chordal **deflection** is the sagitta of its
//!    fitted radius R over its widest chord c, `R (1 - cos(theta / 2))`
//!    with `c = 2 R sin(theta / 2)`, c measured across the axis between
//!    two stored vertices (rung AK.4: a dihedral between thin facets is
//!    float32 noise, and the inferred value was neither bounded nor
//!    monotone in the sides; a torus's the larger of its arc's and its
//!    rings' chords'); the mesh's is the largest, at least the float32
//!    floor `2 U32 |p|max` (or the one given).  A cylinder is accepted
//!    against a tolerance the mesh fixes, never its own sagitta: its
//!    vertices within [`VERTEX_ULPS`] `U32 |p|max` of it after a geometric
//!    (Gauss-Newton) refinement, or within the deflection given.
//!
//! A region that is none of these (a groove, a cone, a sphere, a freeform
//! curve's chords) is returned as [`Unfitted`], not guessed at.  The
//! fitter only proposes: `involve-monitors`' `fit` judges every patch with
//! the start check's own rule before it is printed.
//!
//! **Tolerances, derived.**  A float32 coordinate is within `U32 |x|` of
//! the double it was rounded from (`U32 = 2^-24`, the unit roundoff), so a
//! stored vertex is within `U32 |p|` of its surface; a fit differences a
//! few of them, so a vertex is held within [`VERTEX_ULPS`] `U32 |p|max` of
//! a fitted plane, line or circle, floored at a quarter of the deflection
//! for a curved fit (the check's reach is twice the deflection, so a
//! vertex a quarter off leaves seven quarters of it).

#![expect(
    clippy::many_single_char_names,
    reason = "the geometry's symbols as its formulas name them (a mesh m, a point o, a normal n, radii r, heights h)"
)]

use std::f64::consts::TAU;

use crate::consts::REF_FALLBACK_X;
use crate::num::{V3, add, cross, dot, norm, scale, sub};

/// The dihedral under which two facets are a curve's chords (rad): OCCT
/// `BRepMesh`'s default angular deflection, 0.5 rad (the owner's Q3 (a) of
/// 1.25.0's plan).  A hexagonal prism's sides turn by 60 degrees (1.047
/// rad) and stay six faces; a circle cut into 13 or more chords is a curve.
pub const CURVE_DIHEDRAL: f64 = 0.5;

/// The float32 unit roundoff, `2^-24` (`f32::EPSILON / 2`): an STL's
/// coordinate is within this share of the double it was rounded from.
pub const U32: f64 = f32::EPSILON as f64 / 2.0;

/// How many `U32 |p|max` a vertex may stand off a fitted plane, line or
/// circle: each vertex is within one of its surface, and a fit's centre,
/// normal or radius is a few vertices' difference (8 leaves a factor of
/// two over the four a centre and a radius can each carry).
pub const VERTEX_ULPS: f64 = 8.0;

/// The fewest chords an arc of a smooth region's profile is made of (rung
/// AK.3): three points always lie on some circle, so a bend of two chords
/// is no evidence of a curve and stays two faces; OCCT's 0.5 rad angular
/// deflection ([`CURVE_DIHEDRAL`]) cuts a quarter round into at least four.
/// A cylinder or a bore needs as many flats (AK.3's second attempt: a
/// face and the chord beside it, or a crease, had been fitted as a
/// cylinder through its three profile points), so the inferred deflection
/// is a sagitta of such curves only.
pub const MIN_ARC_CHORDS: usize = 3;

mod body;
mod helix;
mod profile;

pub use body::{BodyShape, Cover, Solid, body_shape};
pub use helix::HelixLine;

/// The most a helical sweep's section chord may turn and still be a
/// groove's chord (rad, rung AK.6): the start check's own bound for a
/// facet pair read as a curve's tessellation (`check.rs`'s
/// `MAX_TESSELLATION_TURN`, pi / 3, held equal by a test there).  A
/// helicoid strip is no face any guide names, so [`CURVE_DIHEDRAL`]'s
/// work (faces against chords) does not arise: the example kit's drums
/// cut their groove into chords of 30 degrees, a hexagon's 60 is not a
/// curve.
pub const HELIX_CHORD_TURN: f64 = std::f64::consts::PI / 3.0;

/// A patch's count: the facets fitted to a surface, or the mesh edges along
/// a curve (a sharp edge or a rim).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Count {
    /// Facets.
    Facets(usize),
    /// Mesh edges.
    Edges(usize),
}

/// An angle range about an axis (rad, from the patch's `reference` toward
/// `axis x reference`); `None` where a patch spans the whole turn.
pub type Range = Option<(f64, f64)>;

/// A fitted patch's geometry, by the scene format's guide kinds (every
/// point and direction in the mesh's frame, lengths in metres).
#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    /// `cylinder`, or `bore` (`inside`): `point + z axis + radius (cos a
    /// reference + sin a (axis x reference))`, z in `[0, length]`.
    Cylinder {
        /// True for a bore: its outward normals point at the axis.
        inside: bool,
        /// A point of the axis, at the patch's lower end (`z0` 0).
        point: V3,
        /// The axis (unit).
        axis: V3,
        /// Where angles are measured from (unit, perpendicular to the axis).
        reference: V3,
        /// The radius.
        radius: f64,
        /// The patch's length along the axis (`z1`).
        length: f64,
        /// The angle range, or the whole turn.
        a: Range,
    },
    /// `face` as an annulus about `point` in the plane of `normal`.
    Annulus {
        /// The centre.
        point: V3,
        /// The outward normal (unit).
        normal: V3,
        /// Where angles are measured from.
        reference: V3,
        /// The inner radius (0: a disc).
        radius_in: f64,
        /// The outer radius.
        radius_out: f64,
    },
    /// `face` as a rectangle: `point + s u + t (normal x u)`, s in `[0,
    /// u1]`, t in `[0, v1]`.
    Rectangle {
        /// A corner.
        point: V3,
        /// The outward normal (unit).
        normal: V3,
        /// The first side's direction (unit, in the plane).
        u: V3,
        /// The first side's length.
        u1: f64,
        /// The second side's length.
        v1: f64,
    },
    /// `edge`, sharp and round: the circle of `radius` about `axis` through
    /// `point` (a torus with `radius_minor` 0).
    Circle {
        /// The centre.
        point: V3,
        /// The circle's axis (unit).
        axis: V3,
        /// Where angles are measured from.
        reference: V3,
        /// The radius (`radius_major`).
        radius: f64,
        /// The angle range, or the whole turn.
        a: Range,
    },
    /// `edge`, sharp and straight: `point + z axis`, z in `[0, length]`
    /// (`radius_major` 0, `radius_minor` 0).
    Line {
        /// One end.
        point: V3,
        /// The direction (unit).
        axis: V3,
        /// The length (`z1`).
        length: f64,
    },
    /// `edge`, straight and round (rung AK.3): a fillet, the cylinder of
    /// `radius` round `point + z axis`, z in `[0, length]`, over `b` about
    /// it from `reference` (`radius_major` 0, `radius_minor` the radius): a
    /// band of a smooth region's profile tangent to a face.
    Fillet {
        /// A point of its axis, at its lower end (`z0` 0).
        point: V3,
        /// The axis (unit).
        axis: V3,
        /// Where `b` is measured from (unit, perpendicular to the axis).
        reference: V3,
        /// The radius (`radius_minor`).
        radius: f64,
        /// The length along the axis (`z1`).
        length: f64,
        /// The range about the axis, or the whole turn.
        b: Range,
    },
    /// `edge`, a torus (rung AK.3): the tube of `radius_minor` round the
    /// circle of `radius_major` about `axis` through `point`, over `a` about
    /// the axis and `b` round the tube (from the outward radial toward
    /// +axis).
    Torus {
        /// The centre.
        point: V3,
        /// The axis (unit).
        axis: V3,
        /// Where `a` is measured from.
        reference: V3,
        /// The circle's radius.
        radius_major: f64,
        /// The tube's radius.
        radius_minor: f64,
        /// The range about the axis, or the whole turn.
        a: Range,
        /// The range round the tube, or the whole tube.
        b: Range,
    },
    /// `aperture` (rung AK.3, the owner's Q5 (a)): a round hole in a face
    /// that is no annulus, the face's points between `radius` and
    /// `radius_out` of `point`.
    Aperture {
        /// The hole's centre.
        point: V3,
        /// The face's outward normal (unit).
        normal: V3,
        /// The hole's radius.
        radius: f64,
        /// The nearest other boundary of the face from the centre.
        radius_out: f64,
    },
    /// `helix` (rung AK.6): a drum's groove, the tube of `groove_radius`
    /// about the centre line of `radius` about `axis`, at `phase` from
    /// `reference` (toward `axis x reference`) at `point` (`z0` 0),
    /// advancing `pitch` a turn of `hand`, to `length` along the axis, over
    /// `extent` either side of the inward radial (no crest).
    Helix {
        /// The axis's point at the centre line's lower end.
        point: V3,
        /// The axis (unit).
        axis: V3,
        /// Where the phase is measured from.
        reference: V3,
        /// The centre line's radius.
        radius: f64,
        /// The groove's radius.
        groove_radius: f64,
        /// The advance a turn.
        pitch: f64,
        /// +1 (right) or -1 (left).
        hand: f64,
        /// The centre line's angle at `point` (rad).
        phase: f64,
        /// The half-angle about the inward radial (rad).
        extent: f64,
        /// The axial length (`z1`).
        length: f64,
    },
    /// `rim`: a bore's sharp exit through a plane.
    Rim {
        /// The circle's centre.
        point: V3,
        /// The bore's axis (unit).
        axis: V3,
        /// Where angles are measured from.
        reference: V3,
        /// The hole's radius.
        radius: f64,
        /// The angle range, or the whole turn.
        a: Range,
        /// The plane it exits through: a point of it.
        plane_point: V3,
        /// And its outward normal.
        plane_normal: V3,
    },
}

impl Shape {
    /// The guide kind the scene format names it by.
    #[must_use]
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Cylinder { inside: false, .. } => "cylinder",
            Self::Cylinder { inside: true, .. } => "bore",
            Self::Annulus { .. } | Self::Rectangle { .. } => "face",
            Self::Circle { .. } | Self::Line { .. } | Self::Fillet { .. } | Self::Torus { .. } => {
                "edge"
            }
            Self::Aperture { .. } => "aperture",
            Self::Rim { .. } => "rim",
            Self::Helix { .. } => "helix",
        }
    }
}

/// A fitted patch.
#[derive(Clone, Debug, PartialEq)]
pub struct Patch {
    /// Its geometry.
    pub shape: Shape,
    /// Its facets or mesh edges.
    pub count: Count,
    /// The largest distance of its vertices from its surface (m).
    pub residual: f64,
}

/// A region the fitter found no kind for (a groove, a cone, a sphere, a
/// freeform curve's chords), or a chain of sharp edges on no line or
/// circle.
#[derive(Clone, Debug, PartialEq)]
pub struct Unfitted {
    /// Facets or mesh edges.
    pub count: Count,
    /// What it was tried as and why it failed.
    pub why: String,
}

/// What [`fit`] returns.
#[derive(Clone, Debug, PartialEq)]
pub struct Fit {
    /// The patches, in the printed order: cylinders, bores, helices (by
    /// their first facet), faces (each
    /// with its apertures after it), round edges (fillets and tori, by
    /// their first facet), sharp edges, rims (by their first mesh edge).
    pub patches: Vec<Patch>,
    /// The mesh's chordal deflection: the one given, else the largest
    /// curved region's sagitta, else the float32 term `2 U32 |p|max` (a
    /// mesh of flats alone).
    pub deflection: f64,
    /// Whether `deflection` was inferred (not given).
    pub inferred: bool,
    /// Whether an inferred `deflection` is a curved patch's sagitta (false:
    /// no curve was found, and it is the float32 term).
    pub curved: bool,
    /// What found no kind.
    pub unfitted: Vec<Unfitted>,
}

/// Which surface a region is.
#[derive(Clone, Debug)]
enum Surface {
    Plane {
        point: V3,
        normal: V3,
    },
    Cylinder {
        axis_point: V3,
        axis: V3,
        radius: f64,
    },
    /// A piece of a decomposed region's profile (rung AK.3).
    Torus(profile::Torus),
    /// A groove of a helical sweep (rung AK.6).
    Helix(helix::Helix),
    None,
}

/// A region: its facets (ascending) and what it was fitted to.
struct Region {
    facets: Vec<u32>,
    surface: Surface,
    residual: f64,
    /// The largest dihedral across its smooth edges (rad): a cylinder's
    /// angle range's gap (since rung AK.4 no longer its sagitta).
    delta: f64,
    /// An arc of an extrusion's profile (rung AK.3): a cylinder printed as
    /// a straight `edge` when convex.
    blend: bool,
    /// A piece of a decomposed region's profile.
    piece: bool,
    /// Why it is unfitted, when a decomposition said.
    why: Option<String>,
}

impl Region {
    const fn new(facets: Vec<u32>) -> Self {
        Self {
            facets,
            surface: Surface::None,
            residual: f64::INFINITY,
            delta: 0.0,
            blend: false,
            piece: false,
            why: None,
        }
    }
}

/// The mesh as the fitter reads it: vertices welded by their exact
/// coordinates, each facet's unit normal (as wound) and twice its area.
struct Mesh {
    v: Vec<V3>,
    f: Vec<[u32; 3]>,
    n: Vec<V3>,
    a2: Vec<f64>,
    p_max: f64,
}

/// One undirected mesh edge and the facets on it.
struct Edge {
    a: u32,
    b: u32,
    facets: Vec<u32>,
}

/// Union-find with path halving.
struct Sets(Vec<u32>);

impl Sets {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a mesh's facet and vertex indices are u32 (the scene's Mesh)"
    )]
    fn new(n: usize) -> Self {
        Self((0..n as u32).collect())
    }

    fn find(&mut self, mut x: u32) -> u32 {
        while self.0[x as usize] != x {
            let up = self.0[self.0[x as usize] as usize];
            self.0[x as usize] = up;
            x = up;
        }
        x
    }

    fn join(&mut self, a: u32, b: u32) {
        let (ra, rb) = (self.find(a), self.find(b));
        if ra != rb {
            let (lo, hi) = if ra < rb { (ra, rb) } else { (rb, ra) };
            self.0[hi as usize] = lo;
        }
    }
}

/// The unit normal of a facet's corners as wound, and twice its area.
fn facet_normal(t: [V3; 3]) -> (V3, f64) {
    let c = cross(sub(t[1], t[0]), sub(t[2], t[0]));
    let a2 = norm(c);
    (scale(1.0 / a2, c), a2)
}

/// The angle between two unit normals (rad), well conditioned near 0.
fn turn(n1: V3, n2: V3) -> f64 {
    norm(cross(n1, n2)).atan2(dot(n1, n2))
}

/// A unit vector, or NaNs for a zero one.
fn unit(a: V3) -> V3 {
    scale(1.0 / norm(a), a)
}

/// `d` with its part along the unit `axis` removed.
fn radial(d: V3, axis: V3) -> V3 {
    sub(d, scale(dot(d, axis), axis))
}

/// The guides' default `ref` for an axis (`guides.default_ref`): world x
/// made perpendicular to it, or world y when its x part is
/// [`REF_FALLBACK_X`] or more.  The fitter's patches measure their angles
/// from it, so a printed guide needs no `ref` of its own to mean them.
#[must_use]
pub fn default_ref(axis: V3) -> V3 {
    let ax = unit(axis);
    let w = if ax[0].abs() < REF_FALLBACK_X {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    unit(radial(w, ax))
}

/// A symmetric 3 x 3's eigenvalues and eigenvectors (the columns of the
/// second), by cyclic Jacobi rotations: the matrix is small and the method
/// needs no pivoting rule.
fn jacobi(m: [[f64; 3]; 3]) -> ([f64; 3], [[f64; 3]; 3]) {
    let mut a = m;
    let mut v = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for _ in 0..64 {
        let off = a[0][1].abs() + a[0][2].abs() + a[1][2].abs();
        if off <= f64::MIN_POSITIVE {
            break;
        }
        for (p, q) in [(0, 1), (0, 2), (1, 2)] {
            if a[p][q] == 0.0 {
                continue;
            }
            let theta = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
            let t = theta.signum() / (theta.abs() + theta.hypot(1.0));
            let c = 1.0 / t.hypot(1.0);
            let s = t * c;
            for row in &mut a {
                let (akp, akq) = (row[p], row[q]);
                row[p] = c * akp - s * akq;
                row[q] = s * akp + c * akq;
            }
            let (rp, rq) = (a[p], a[q]);
            for k in 0..3 {
                a[p][k] = c * rp[k] - s * rq[k];
                a[q][k] = s * rp[k] + c * rq[k];
            }
            for row in &mut v {
                let (vp, vq) = (row[p], row[q]);
                row[p] = c * vp - s * vq;
                row[q] = s * vp + c * vq;
            }
        }
    }
    ([a[0][0], a[1][1], a[2][2]], v)
}

/// The eigenvector of a symmetric 3 x 3's least eigenvalue.
fn least_eigenvector(m: [[f64; 3]; 3]) -> V3 {
    let (l, v) = jacobi(m);
    let k = (0..3).min_by(|&i, &j| l[i].total_cmp(&l[j])).unwrap_or(0);
    unit([v[0][k], v[1][k], v[2][k]])
}

/// Kasa's algebraic circle through 2-D points (centred on their mean for
/// conditioning): its centre and radius, or None for fewer than three or
/// collinear points.
#[expect(
    clippy::cast_precision_loss,
    reason = "a count of points, far below 2^53"
)]
fn circle_2d(pts: &[[f64; 2]]) -> Option<([f64; 2], f64)> {
    if pts.len() < 3 {
        return None;
    }
    let k = pts.len() as f64;
    let mx = pts.iter().map(|p| p[0]).sum::<f64>() / k;
    let my = pts.iter().map(|p| p[1]).sum::<f64>() / k;
    // x^2 + y^2 + D x + E y + F = 0, least squares: the normal equations
    let mut m = [[0.0; 3]; 3];
    let mut r = [0.0; 3];
    for p in pts {
        let (x, y) = (p[0] - mx, p[1] - my);
        let row = [x, y, 1.0];
        let z = -(x * x + y * y);
        for i in 0..3 {
            for j in 0..3 {
                m[i][j] += row[i] * row[j];
            }
            r[i] += row[i] * z;
        }
    }
    let s = solve3(m, r)?;
    let (cx, cy) = (-s[0] / 2.0, -s[1] / 2.0);
    let rr = cx * cx + cy * cy - s[2];
    if rr.is_nan() || rr <= 0.0 {
        return None;
    }
    let c = [cx + mx, cy + my];
    // the radius as the mean distance (exact for points on the circle)
    let radius = pts
        .iter()
        .map(|p| (p[0] - c[0]).hypot(p[1] - c[1]))
        .sum::<f64>()
        / k;
    Some((c, radius))
}

/// A 3 x 3 linear system by Gaussian elimination with partial pivoting;
/// None when singular.
fn solve3(mut m: [[f64; 3]; 3], mut r: [f64; 3]) -> Option<[f64; 3]> {
    for c in 0..3 {
        let p = (c..3).max_by(|&i, &j| m[i][c].abs().total_cmp(&m[j][c].abs()))?;
        if m[p][c].abs() <= f64::MIN_POSITIVE {
            return None;
        }
        m.swap(c, p);
        r.swap(c, p);
        for i in c + 1..3 {
            let f = m[i][c] / m[c][c];
            let pivot = m[c];
            for (mij, pj) in m[i].iter_mut().zip(pivot).skip(c) {
                *mij -= f * pj;
            }
            r[i] -= f * r[c];
        }
    }
    let mut x = [0.0; 3];
    for c in (0..3).rev() {
        let s: f64 = (c + 1..3).map(|j| m[c][j] * x[j]).sum();
        x[c] = (r[c] - s) / m[c][c];
    }
    x.iter().all(|v| v.is_finite()).then_some(x)
}

/// The angle range the azimuths `az` (rad) span: the whole turn when no gap
/// between neighbours passes `full_gap`, else from the end of the largest
/// gap round to its start.
fn range_of(az: &mut [f64], full_gap: f64) -> Range {
    if az.is_empty() {
        return None;
    }
    az.sort_by(f64::total_cmp);
    let mut gap = (az[0] + TAU - az[az.len() - 1], 0);
    for i in 1..az.len() {
        let g = az[i] - az[i - 1];
        if g > gap.0 {
            gap = (g, i);
        }
    }
    if gap.0 <= full_gap {
        return None;
    }
    let a0 = az[gap.1];
    Some((a0, a0 + TAU - gap.0))
}

impl Mesh {
    /// The mesh welded by exact coordinates (an STL's facets carry their
    /// own corners; a reader that merged them changes nothing here).
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a mesh's vertex indices are u32 (the scene's Mesh)"
    )]
    fn new(vertices: &[V3], faces: &[[u32; 3]]) -> Self {
        let mut order: Vec<u32> = (0..vertices.len() as u32).collect();
        let key = |i: u32| vertices[i as usize].map(f64::to_bits);
        order.sort_by_key(|&i| (key(i), i));
        let mut map = vec![0u32; vertices.len()];
        let mut v: Vec<V3> = Vec::new();
        let mut last: Option<[u64; 3]> = None;
        let mut slot = vec![0u32; vertices.len()];
        for &i in &order {
            if last != Some(key(i)) {
                last = Some(key(i));
                v.push(vertices[i as usize]);
            }
            slot[i as usize] = (v.len() - 1) as u32;
        }
        // keep the welded vertices in their first index's order
        let mut first = vec![u32::MAX; v.len()];
        for (i, &s) in slot.iter().enumerate() {
            if first[s as usize] == u32::MAX {
                first[s as usize] = i as u32;
            }
        }
        let mut by_first: Vec<u32> = (0..v.len() as u32).collect();
        by_first.sort_by_key(|&s| first[s as usize]);
        let mut renum = vec![0u32; v.len()];
        let mut vv = Vec::with_capacity(v.len());
        for (k, &s) in by_first.iter().enumerate() {
            renum[s as usize] = k as u32;
            vv.push(v[s as usize]);
        }
        for (i, &s) in slot.iter().enumerate() {
            map[i] = renum[s as usize];
        }
        let f: Vec<[u32; 3]> = faces.iter().map(|t| t.map(|i| map[i as usize])).collect();
        let (mut n, mut a2) = (Vec::with_capacity(f.len()), Vec::with_capacity(f.len()));
        for t in &f {
            let (nn, aa) = facet_normal(t.map(|i| vv[i as usize]));
            n.push(nn);
            a2.push(aa);
        }
        let p_max = vv.iter().map(|p| norm(*p)).fold(0.0, f64::max);
        Self {
            v: vv,
            f,
            n,
            a2,
            p_max,
        }
    }

    /// The undirected edges, sorted by their vertices, each with its facets.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a mesh's facet indices are u32 (the scene's Mesh)"
    )]
    fn edges(&self) -> Vec<Edge> {
        let mut e: Vec<(u32, u32, u32)> = Vec::with_capacity(3 * self.f.len());
        for (fi, t) in self.f.iter().enumerate() {
            for k in 0..3 {
                let (a, b) = (t[k], t[(k + 1) % 3]);
                if a != b {
                    e.push((a.min(b), a.max(b), fi as u32));
                }
            }
        }
        e.sort_unstable();
        let mut out: Vec<Edge> = Vec::new();
        for (a, b, f) in e {
            match out.last_mut() {
                Some(l) if l.a == a && l.b == b => l.facets.push(f),
                _ => out.push(Edge {
                    a,
                    b,
                    facets: vec![f],
                }),
            }
        }
        out
    }

    fn vtx(&self, i: u32) -> V3 {
        self.v[i as usize]
    }

    /// A facet's height over its edge `a b`.
    fn height(&self, f: u32, a: u32, b: u32) -> f64 {
        self.a2[f as usize] / norm(sub(self.vtx(b), self.vtx(a)))
    }

    /// The facets' vertices, ascending, without repeats.
    fn vertices_of(&self, facets: &[u32]) -> Vec<u32> {
        let mut vs: Vec<u32> = facets.iter().flat_map(|&f| self.f[f as usize]).collect();
        vs.sort_unstable();
        vs.dedup();
        vs
    }
}

/// The dihedral across an edge with two facets, and the sagitta its chord
/// implies (`(h / 2) tan(delta / 4)`: `R = h / (2 sin(delta / 2))` and
/// `R (1 - cos(delta / 2))`, h the lower facet's height over the edge).
fn dihedral(m: &Mesh, e: &Edge) -> (f64, f64) {
    let (f, g) = (e.facets[0], e.facets[1]);
    let delta = turn(m.n[f as usize], m.n[g as usize]);
    let h = m.height(f, e.a, e.b).min(m.height(g, e.a, e.b));
    (delta, h / 2.0 * (delta / 4.0).tan())
}

/// A plane through the vertices: its centroid, the facets' area-weighted
/// normal, and the largest vertex distance from it.
#[expect(clippy::cast_precision_loss, reason = "a vertex count, below 2^53")]
fn fit_plane(m: &Mesh, facets: &[u32], vs: &[u32]) -> (V3, V3, f64) {
    let mut s = [0.0; 3];
    for &f in facets {
        s = add(s, scale(m.a2[f as usize], m.n[f as usize]));
    }
    let normal = unit(s);
    let k = vs.len() as f64;
    let c = scale(
        1.0 / k,
        vs.iter().fold([0.0; 3], |acc, &i| add(acc, m.vtx(i))),
    );
    let res = vs
        .iter()
        .map(|&i| dot(sub(m.vtx(i), c), normal).abs())
        .fold(0.0, f64::max);
    // a normal of no direction (a closed tube's normals sum to nothing)
    // fits no plane; f64::max would drop its NaN distances
    let fits = normal.iter().all(|x| x.is_finite());
    (c, normal, if fits { res } else { f64::INFINITY })
}

/// A cylinder through the vertices: a point of its axis, the axis, the
/// radius and the largest vertex distance from it; None when no circle
/// fits the section.
#[expect(clippy::cast_precision_loss, reason = "a vertex count, below 2^53")]
fn fit_cylinder(m: &Mesh, facets: &[u32], vs: &[u32]) -> Option<(V3, V3, f64, f64)> {
    let mut mm = [[0.0; 3]; 3];
    for &f in facets {
        let (n, a) = (m.n[f as usize], m.a2[f as usize]);
        for i in 0..3 {
            for j in 0..3 {
                mm[i][j] += a * n[i] * n[j];
            }
        }
    }
    let axis = least_eigenvector(mm);
    let e1 = default_ref(axis);
    let e2 = cross(axis, e1);
    let k = vs.len() as f64;
    let o = scale(
        1.0 / k,
        vs.iter().fold([0.0; 3], |acc, &i| add(acc, m.vtx(i))),
    );
    let pts: Vec<[f64; 2]> = vs
        .iter()
        .map(|&i| {
            let d = sub(m.vtx(i), o);
            [dot(d, e1), dot(d, e2)]
        })
        .collect();
    let (c, radius) = circle_2d(&pts)?;
    let axis_point = add(o, add(scale(c[0], e1), scale(c[1], e2)));
    let (axis_point, axis, radius) = refine_cylinder(m, vs, (axis_point, axis, radius));
    let res = vs
        .iter()
        .map(|&i| (norm(radial(sub(m.vtx(i), axis_point), axis)) - radius).abs())
        .fold(0.0, f64::max);
    (res.is_finite()).then_some((axis_point, axis, radius, res))
}

/// The most Gauss-Newton steps [`refine_cylinder`] takes: each about
/// doubles the correct digits once near, and the start is within a few
/// ulp-scale tilts of the answer.
const REFINE_STEPS: usize = 8;

/// A cylinder through vertices refined by Gauss-Newton on their orthogonal
/// distances (rung AK.4): the axis's direction (two parameters), its point
/// across it (two) and the radius, from a start `(point, axis, radius)`;
/// the start itself where a step does not lower the sum of squares.
///
/// Why (rung AK.4, the owner's ruling 1 held a cylinder to the vertex
/// tolerance, not to its own sagitta): the start's axis is the facets'
/// normals' least eigenvector, and a long cylinder's facets are thin, so
/// their float32 corners tilt it, and a true cylinder of the reference set
/// (mk2's 9 mm outside, 0.197 m long) stood 1.86e-7 m off its vertices
/// against a vertex tolerance of 9.4e-8.  The geometric fit is the
/// reference one (Lukács, Marshall and Martin 1998; ISO 10360-6); the
/// acceptance stays the largest distance against a fixed tolerance.
fn refine_cylinder(m: &Mesh, vs: &[u32], start: (V3, V3, f64)) -> (V3, V3, f64) {
    let (mut point, mut axis, mut radius) = start;
    // the vertices about their centroid, for conditioning
    #[expect(clippy::cast_precision_loss, reason = "a vertex count, below 2^53")]
    let k = vs.len() as f64;
    let o = scale(
        1.0 / k,
        vs.iter().fold([0.0; 3], |acc, &i| add(acc, m.vtx(i))),
    );
    let sum_sq = |point: V3, axis: V3, radius: f64| -> f64 {
        vs.iter()
            .map(|&i| (norm(radial(sub(m.vtx(i), point), axis)) - radius).powi(2))
            .sum()
    };
    // the axis's point nearest the centroid
    point = add(point, scale(dot(sub(o, point), axis), axis));
    let mut best = sum_sq(point, axis, radius);
    for _ in 0..REFINE_STEPS {
        let e1 = default_ref(axis);
        let e2 = cross(axis, e1);
        // J^T J and J^T r over (alpha, beta, gamma, delta, rho): the axis
        // turned toward e1 and e2, the point moved along them, the radius
        let mut jtj = [[0.0; 5]; 5];
        let mut jtr = [0.0; 5];
        for &i in vs {
            let d = sub(m.vtx(i), point);
            let q = radial(d, axis);
            let rho = norm(q);
            if rho.is_nan() || rho <= 0.0 {
                continue;
            }
            let n = scale(1.0 / rho, q);
            let h = dot(d, axis);
            let (n1, n2) = (dot(n, e1), dot(n, e2));
            let j = [-h * n1, -h * n2, -n1, -n2, -1.0];
            let r = rho - radius;
            for a in 0..5 {
                for b in 0..5 {
                    jtj[a][b] += j[a] * j[b];
                }
                jtr[a] += j[a] * r;
            }
        }
        let Some(step) = solve_n(jtj, jtr.map(|x| -x)) else {
            break;
        };
        let axis2 = unit(add(axis, add(scale(step[0], e1), scale(step[1], e2))));
        let point2 = add(point, add(scale(step[2], e1), scale(step[3], e2)));
        let radius2 = radius + step[4];
        let s2 = sum_sq(point2, axis2, radius2);
        if s2.is_nan() || s2 >= best {
            break;
        }
        (point, axis, radius, best) = (point2, axis2, radius2, s2);
    }
    (point, axis, radius)
}

/// An N x N linear system by Gaussian elimination with partial pivoting;
/// None when singular or not finite.
fn solve_n<const N: usize>(mut m: [[f64; N]; N], mut r: [f64; N]) -> Option<[f64; N]> {
    for c in 0..N {
        let p = (c..N).max_by(|&i, &j| m[i][c].abs().total_cmp(&m[j][c].abs()))?;
        if m[p][c].abs() <= f64::MIN_POSITIVE || m[p][c].is_nan() {
            return None;
        }
        m.swap(c, p);
        r.swap(c, p);
        for i in c + 1..N {
            let f = m[i][c] / m[c][c];
            let pivot = m[c];
            for (mij, pj) in m[i].iter_mut().zip(pivot).skip(c) {
                *mij -= f * pj;
            }
            r[i] -= f * r[c];
        }
    }
    let mut x = [0.0; N];
    for c in (0..N).rev() {
        let s: f64 = (c + 1..N).map(|j| m[c][j] * x[j]).sum();
        x[c] = (r[c] - s) / m[c][c];
    }
    x.iter().all(|v| v.is_finite()).then_some(x)
}

/// A boundary loop of a plane region as a circle: its centre (3-D), its
/// radius and its largest step's turn, or None when it is not round
/// (rule 7 of the module's method: on one circle, every step turning by
/// less than [`CURVE_DIHEDRAL`], and its sagitta at most a given
/// deflection).
fn round_loop(
    m: &Mesh,
    lp: &[u32],
    plane: (V3, V3),
    tol: f64,
    given: Option<f64>,
) -> Option<(V3, f64)> {
    let (o, normal) = plane;
    let e1 = default_ref(normal);
    let e2 = cross(normal, e1);
    let pts: Vec<[f64; 2]> = lp
        .iter()
        .map(|&i| {
            let d = sub(m.vtx(i), o);
            [dot(d, e1), dot(d, e2)]
        })
        .collect();
    let (c, r) = circle_2d(&pts)?;
    let res = pts
        .iter()
        .map(|p| ((p[0] - c[0]).hypot(p[1] - c[1]) - r).abs())
        .fold(0.0, f64::max);
    if res.is_nan() || res > tol {
        return None;
    }
    let k = pts.len();
    for i in 0..k {
        let (p0, p1, p2) = (pts[i], pts[(i + 1) % k], pts[(i + 2) % k]);
        let d1 = [p1[0] - p0[0], p1[1] - p0[1]];
        let d2 = [p2[0] - p1[0], p2[1] - p1[1]];
        let t = (d1[0] * d2[1] - d1[1] * d2[0])
            .abs()
            .atan2(d1[0] * d2[0] + d1[1] * d2[1]);
        if t.is_nan() || t >= CURVE_DIHEDRAL {
            return None;
        }
        if let Some(d) = given
            && r * (1.0 - (t / 2.0).cos()) > d + tol
        {
            return None;
        }
    }
    Some((add(o, add(scale(c[0], e1), scale(c[1], e2))), r))
}

/// Each region's boundary edges, from one pass over the mesh's edges: an
/// edge with exactly one facet of a region on it, and that facet (rung
/// AK.4: each plane region's loops had walked every edge of the mesh, a
/// cost of regions times edges, half the largest reference mesh's 85.6 G
/// instructions under callgrind).
#[expect(
    clippy::cast_possible_truncation,
    reason = "a mesh's edge indices are below 3 times its facets', u32 (the scene's Mesh)"
)]
fn boundaries(edges: &[Edge], region_of: &[u32], regions: usize) -> Vec<Vec<(u32, u32)>> {
    let mut out: Vec<Vec<(u32, u32)>> = vec![Vec::new(); regions];
    for (k, e) in edges.iter().enumerate() {
        for &f in &e.facets {
            let r = region_of[f as usize];
            let mine = e
                .facets
                .iter()
                .filter(|&&g| region_of[g as usize] == r)
                .count();
            if mine == 1
                && let Some(b) = out.get_mut(r as usize)
            {
                b.push((k as u32, f));
            }
        }
    }
    out
}

/// The boundary loops of a set of facets from its boundary edges
/// (`boundary`: each an edge with one facet of the set on it, and that
/// facet, [`boundaries`]): those edges directed as their facets wind them,
/// chained head to tail.
fn loops(m: &Mesh, boundary: &[(u32, u32)], edges: &[Edge]) -> Vec<Vec<u32>> {
    let mut directed: Vec<(u32, u32)> = Vec::with_capacity(boundary.len());
    for &(k, f) in boundary {
        let e = &edges[k as usize];
        let t = m.f[f as usize];
        let fwd = (0..3).any(|k| t[k] == e.a && t[(k + 1) % 3] == e.b);
        directed.push(if fwd { (e.a, e.b) } else { (e.b, e.a) });
    }
    directed.sort_unstable();
    let mut used = vec![false; directed.len()];
    let mut out = Vec::new();
    for s in 0..directed.len() {
        if used[s] {
            continue;
        }
        used[s] = true;
        let start = directed[s].0;
        let mut lp = vec![start];
        let mut at = directed[s].1;
        while at != start {
            lp.push(at);
            let lo = directed.partition_point(|&(a, _)| a < at);
            let next = (lo..directed.len())
                .take_while(|&i| directed[i].0 == at)
                .find(|&i| !used[i]);
            let Some(i) = next else { break };
            used[i] = true;
            at = directed[i].1;
        }
        out.push(lp);
    }
    out
}

/// The convex hull of 2-D points (Andrew's monotone chain), counter-
/// clockwise, without collinear points.
fn hull(mut p: Vec<[f64; 2]>) -> Vec<[f64; 2]> {
    p.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    p.dedup();
    if p.len() < 3 {
        return p;
    }
    let cross2 = |o: [f64; 2], a: [f64; 2], b: [f64; 2]| {
        (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
    };
    let mut h: Vec<[f64; 2]> = Vec::with_capacity(2 * p.len());
    for pass in 0..2 {
        let start = h.len();
        let it: Box<dyn Iterator<Item = &[f64; 2]>> = if pass == 0 {
            Box::new(p.iter())
        } else {
            Box::new(p.iter().rev())
        };
        for &q in it {
            while h.len() >= start + 2 && cross2(h[h.len() - 2], h[h.len() - 1], q) <= 0.0 {
                h.pop();
            }
            h.push(q);
        }
        h.pop();
    }
    h
}

/// A caliper's rectangle: its area, its side's direction and its two
/// ranges (2-D, in the plane's frame).
type Caliper = (f64, [f64; 2], [f64; 2], [f64; 2]);

/// The least-area rectangle about a plane region's vertices (a side on a
/// hull edge: Freeman and Shapira 1975): its corner, side direction and
/// side lengths.
fn least_rectangle(m: &Mesh, vs: &[u32], o: V3, normal: V3) -> Option<(V3, V3, f64, f64)> {
    let e1 = default_ref(normal);
    let e2 = cross(normal, e1);
    let h = hull(
        vs.iter()
            .map(|&i| {
                let d = sub(m.vtx(i), o);
                [dot(d, e1), dot(d, e2)]
            })
            .collect(),
    );
    let mut best: Option<Caliper> = None;
    for i in 0..h.len() {
        let (a, b) = (h[i], h[(i + 1) % h.len()]);
        let l = (b[0] - a[0]).hypot(b[1] - a[1]);
        if l.is_nan() || l <= 0.0 {
            continue;
        }
        let u = [(b[0] - a[0]) / l, (b[1] - a[1]) / l];
        let v = [-u[1], u[0]];
        let (mut us, mut vs2) = (
            (f64::INFINITY, f64::NEG_INFINITY),
            (f64::INFINITY, f64::NEG_INFINITY),
        );
        for q in &h {
            let (s, t) = (q[0] * u[0] + q[1] * u[1], q[0] * v[0] + q[1] * v[1]);
            us = (us.0.min(s), us.1.max(s));
            vs2 = (vs2.0.min(t), vs2.1.max(t));
        }
        let area = (us.1 - us.0) * (vs2.1 - vs2.0);
        if best.is_none_or(|(ba, ..)| area < ba) {
            best = Some((area, u, [us.0, us.1], [vs2.0, vs2.1]));
        }
    }
    let (_, u, us, vs2) = best?;
    let u3 = add(scale(u[0], e1), scale(u[1], e2));
    // v = normal x u, the format's second side
    let v3 = cross(normal, u3);
    let v2 = [dot(v3, e1), dot(v3, e2)];
    // t along v2: v2 is +-[-u1, u0]
    let sgn = if v2[0] * -u[1] + v2[1] * u[0] >= 0.0 {
        1.0
    } else {
        -1.0
    };
    let t0 = if sgn > 0.0 { vs2[0] } else { -vs2[1] };
    let corner = add(o, add(scale(us[0], u3), scale(t0, v3)));
    Some((corner, u3, us[1] - us[0], vs2[1] - vs2[0]))
}

/// The mesh's tolerances: `tol_v` (a vertex on a fitted plane, line or
/// circle) and the float32 floor of a deflection.
struct Tol {
    v: f64,
    f32_term: f64,
}

/// Segments a mesh (its vertices and facets, the scene's `Mesh`, in the
/// body's frame and metres) into analytic patches; `deflection`, when
/// given, is the chordal tolerance (the module's method, rules 1 and 5).
#[must_use]
#[expect(
    clippy::too_many_lines,
    reason = "the method's five steps in their order, each reading the one before"
)]
pub fn fit(vertices: &[V3], faces: &[[u32; 3]], deflection: Option<f64>) -> Fit {
    let m = Mesh::new(vertices, faces);
    let tol = Tol {
        v: VERTEX_ULPS * U32 * m.p_max,
        f32_term: 2.0 * U32 * m.p_max,
    };
    let edges = m.edges();
    // 1. smooth or sharp
    let mut sets = Sets::new(m.f.len());
    let mut smooth = vec![false; edges.len()];
    let mut turns = vec![0.0; edges.len()];
    for (k, e) in edges.iter().enumerate() {
        if e.facets.len() != 2 {
            continue;
        }
        let (delta, sag) = dihedral(&m, e);
        turns[k] = delta;
        let ok = delta < CURVE_DIHEDRAL && deflection.is_none_or(|d| sag.is_nan() || sag <= d);
        if ok {
            smooth[k] = true;
            sets.join(e.facets[0], e.facets[1]);
        }
    }
    // 2. regions, by their least facet
    let mut region_of = vec![u32::MAX; m.f.len()];
    let mut regions: Vec<Region> = Vec::new();
    for f in 0..m.f.len() {
        let r = sets.find(u32::try_from(f).unwrap_or(u32::MAX)) as usize;
        if region_of[r] == u32::MAX {
            region_of[r] = u32::try_from(regions.len()).unwrap_or(u32::MAX);
            regions.push(Region::new(Vec::new()));
        }
        let id = region_of[r];
        regions[id as usize]
            .facets
            .push(u32::try_from(f).unwrap_or(u32::MAX));
        region_of[f] = id;
    }
    set_deltas(&edges, &smooth, &turns, &region_of, &mut regions);
    // 3. planes and cylinders, a region's flats its facets grown across
    // coplanar smooth edges on their seed's plane (a cylinder needs
    // MIN_ARC_CHORDS of them)
    let flat_of = flats_of(&m, &edges, &smooth, tol.v);
    let mut sags: Vec<f64> = Vec::new();
    // a cylinder's acceptance: fixed by the mesh, never by the candidate
    // (rung AK.4, the owner's ruling 1): the vertex tolerance, or the
    // deflection given (an export whose vertices stand off their surface
    // by up to it: mk2's, by 5e-7 m on its declared 5e-7, measured at
    // AK.4)
    let tol_fit = deflection.map_or(tol.v, |d| tol.v.max(d));
    for r in &mut regions {
        plane_or_cylinder(&m, r, &flat_of, (tol.v, tol_fit), &mut sags);
    }
    // 3b. a region neither is decomposed by its profile (rung AK.3): its
    // flats, then lines and arcs
    if regions.iter().any(|r| matches!(r.surface, Surface::None)) {
        let mut next: Vec<Region> = Vec::with_capacity(regions.len());
        for r in regions {
            if !matches!(r.surface, Surface::None) {
                next.push(r);
                continue;
            }
            let Some(pieces) = profile::decompose(&m, &r.facets, &flat_of, tol.v) else {
                next.push(r);
                continue;
            };
            for pc in pieces {
                let mut piece = Region::new(pc.facets);
                piece.piece = true;
                match pc.kind {
                    profile::Kind::Line => {}
                    profile::Kind::Arc => piece.blend = true,
                    profile::Kind::Torus(t) => {
                        piece.residual = t.residual;
                        sags.push(t.sag);
                        piece.surface = Surface::Torus(t);
                    }
                    profile::Kind::Unfit(why) => piece.why = Some(why),
                }
                next.push(piece);
            }
        }
        next.sort_by_key(|r| r.facets.first().copied());
        regions = next;
        for (id, r) in regions.iter().enumerate() {
            for &f in &r.facets {
                region_of[f as usize] = u32::try_from(id).unwrap_or(u32::MAX);
            }
        }
        set_deltas(&edges, &smooth, &turns, &region_of, &mut regions);
        for r in &mut regions {
            if matches!(r.surface, Surface::None) && r.why.is_none() {
                plane_or_cylinder(&m, r, &flat_of, (tol.v, tol_fit), &mut sags);
            }
        }
    }
    // 3c. a helical sweep's grooves (rung AK.6): the unfitted regions
    // sharing one screw, their section's concave arcs (the `helix`
    // module); the facets a helix takes leave their regions, whose rest
    // keeps what it was
    let found = helix::find(&m, &edges, &regions, &region_of, tol_fit);
    if !found.is_empty() {
        let mut taken = vec![false; m.f.len()];
        let mut next: Vec<Region> = Vec::with_capacity(regions.len() + found.len());
        for (fs, h) in found {
            for &f in &fs {
                taken[f as usize] = true;
            }
            sags.push(h.sag);
            let mut r = Region::new(fs);
            r.residual = h.residual;
            r.surface = Surface::Helix(h);
            next.push(r);
        }
        for r in regions {
            if r.facets.iter().any(|&f| taken[f as usize]) {
                let rest: Vec<u32> = r
                    .facets
                    .iter()
                    .copied()
                    .filter(|&f| !taken[f as usize])
                    .collect();
                if !rest.is_empty() {
                    next.push(Region { facets: rest, ..r });
                }
            } else {
                next.push(r);
            }
        }
        next.sort_by_key(|r| r.facets.first().copied());
        regions = next;
        for (id, r) in regions.iter().enumerate() {
            for &f in &r.facets {
                region_of[f as usize] = u32::try_from(id).unwrap_or(u32::MAX);
            }
        }
        set_deltas(&edges, &smooth, &turns, &region_of, &mut regions);
    }
    let inferred = deflection.is_none();
    let any_curve = sags.iter().any(|&s| s > tol.f32_term);
    let d = deflection.unwrap_or_else(|| sags.iter().copied().fold(tol.f32_term, f64::max));
    let tol_curved = tol.v.max(d / 4.0);
    for r in &mut regions {
        if matches!(r.surface, Surface::None) && r.why.is_none() {
            let vs = m.vertices_of(&r.facets);
            let (o, normal, res) = fit_plane(&m, &r.facets, &vs);
            if res <= tol_curved {
                r.surface = Surface::Plane { point: o, normal };
                r.residual = res;
            }
        }
    }
    let boundary = boundaries(&edges, &region_of, regions.len());
    let mut cylinders = Vec::new();
    let mut helices = Vec::new();
    let mut faces_out = Vec::new();
    let mut blends: Vec<(u32, Patch)> = Vec::new();
    let mut unfitted = Vec::new();
    for (ri, r) in regions.iter().enumerate() {
        let vs = m.vertices_of(&r.facets);
        let count = Count::Facets(r.facets.len());
        match &r.surface {
            Surface::None => unfitted.push(Unfitted {
                count,
                why: r.why.clone().unwrap_or_else(|| {
                    if r.piece {
                        "a piece of a profile on no plane or cylinder (a cone: no guide kind \
                         names one)"
                    } else {
                        "on no plane or cylinder, and no extrusion's or revolution's profile of \
                         lines and arcs (a groove, a sweep or a freeform surface)"
                    }
                    .into()
                }),
            }),
            Surface::Helix(h) => helices.push(Patch {
                shape: Shape::Helix {
                    point: h.point,
                    axis: h.axis,
                    reference: h.reference,
                    radius: h.radius,
                    groove_radius: h.groove_radius,
                    pitch: h.pitch,
                    hand: h.hand,
                    phase: h.phase,
                    extent: h.extent,
                    length: h.length,
                },
                count,
                residual: r.residual,
            }),
            Surface::Torus(t) => {
                let reference = default_ref(t.axis);
                let e2 = cross(t.axis, reference);
                let mut az: Vec<f64> = vs
                    .iter()
                    .map(|&i| {
                        let dv = sub(m.vtx(i), t.point);
                        dot(dv, e2).atan2(dot(dv, reference))
                    })
                    .collect();
                let a = range_of(&mut az, 1.5 * t.ring_step);
                blends.push((
                    r.facets[0],
                    Patch {
                        shape: Shape::Torus {
                            point: t.point,
                            axis: t.axis,
                            reference,
                            radius_major: t.radius_major,
                            radius_minor: t.radius_minor,
                            a,
                            b: t.b,
                        },
                        count,
                        residual: r.residual,
                    },
                ));
            }
            &Surface::Cylinder {
                axis_point,
                axis,
                radius,
            } => {
                // outward normals away from the axis: a cylinder
                let inside = cylinder_inside(&m, &r.facets, axis_point, axis);
                let reference = default_ref(axis);
                let e2 = cross(axis, reference);
                let zs = vs.iter().map(|&i| dot(sub(m.vtx(i), axis_point), axis));
                let (z0, z1) = zs.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), z| {
                    (a.min(z), b.max(z))
                });
                let mut az: Vec<f64> = vs
                    .iter()
                    .map(|&i| {
                        let dv = sub(m.vtx(i), axis_point);
                        dot(dv, e2).atan2(dot(dv, reference))
                    })
                    .collect();
                let a = range_of(&mut az, 1.5 * r.delta);
                let point = add(axis_point, scale(z0, axis));
                if r.blend && !inside {
                    // a convex band of an extrusion's profile, tangent to a
                    // face: a straight edge, not a cylinder (rung AK.3)
                    blends.push((
                        r.facets[0],
                        Patch {
                            shape: Shape::Fillet {
                                point,
                                axis,
                                reference,
                                radius,
                                length: z1 - z0,
                                b: a,
                            },
                            count,
                            residual: r.residual,
                        },
                    ));
                    continue;
                }
                cylinders.push((
                    inside,
                    ri,
                    Patch {
                        shape: Shape::Cylinder {
                            inside,
                            point,
                            axis,
                            reference,
                            radius,
                            length: z1 - z0,
                            a,
                        },
                        count,
                        residual: r.residual,
                    },
                ));
            }
            &Surface::Plane { point, normal } => {
                let lps = loops(&m, &boundary[ri], &edges);
                let round: Vec<Option<(V3, f64)>> = lps
                    .iter()
                    .map(|lp| round_loop(&m, lp, (point, normal), tol_curved, deflection))
                    .collect();
                // the outer loop: the farthest reach from the centroid
                let reach = |lp: &Vec<u32>| {
                    lp.iter()
                        .map(|&i| norm(sub(m.vtx(i), point)))
                        .fold(0.0, f64::max)
                };
                let outer =
                    (0..lps.len()).max_by(|&i, &j| reach(&lps[i]).total_cmp(&reach(&lps[j])));
                let annulus = outer.and_then(|o| {
                    let (c, ro) = round[o]?;
                    let inner: Vec<usize> = (0..lps.len()).filter(|&i| i != o).collect();
                    match inner.as_slice() {
                        [] => Some((c, 0.0, ro)),
                        [i] => {
                            let (ci, ri2) = round[*i]?;
                            (norm(sub(ci, c)) <= tol_curved && ri2 < ro).then_some((c, ri2, ro))
                        }
                        _ => None,
                    }
                });
                if let Some((c, ri2, ro)) = annulus {
                    faces_out.push(Patch {
                        shape: Shape::Annulus {
                            point: c,
                            normal,
                            reference: default_ref(normal),
                            radius_in: ri2,
                            radius_out: ro,
                        },
                        count,
                        residual: r.residual,
                    });
                    continue;
                }
                let Some((corner, u, u1, v1)) = least_rectangle(&m, &vs, point, normal) else {
                    unfitted.push(Unfitted {
                        count,
                        why: "a plane with no rectangle about it".into(),
                    });
                    continue;
                };
                faces_out.push(Patch {
                    shape: Shape::Rectangle {
                        point: corner,
                        normal,
                        u,
                        u1,
                        v1,
                    },
                    count,
                    residual: r.residual,
                });
                // a round hole in a face that is no annulus: an aperture
                // on the same facets, out to the nearest other boundary
                // (rung AK.3, the owner's Q5 (a))
                for (i, rd) in round.iter().enumerate() {
                    let Some((c, rr)) = *rd else { continue };
                    if Some(i) == outer {
                        continue;
                    }
                    let radius_out = lps
                        .iter()
                        .enumerate()
                        .filter(|&(j, _)| j != i)
                        .map(|(_, lp)| loop_distance(&m, lp, c))
                        .fold(f64::INFINITY, f64::min);
                    if radius_out.is_finite() && radius_out > rr {
                        faces_out.push(Patch {
                            shape: Shape::Aperture {
                                point: c,
                                normal,
                                radius: rr,
                                radius_out,
                            },
                            count,
                            residual: r.residual,
                        });
                    }
                }
            }
        }
    }
    // 4. sharp edges, by the pair of regions beside them, chained
    let mut sharp: Vec<(u32, u32, usize)> = Vec::new();
    for (k, e) in edges.iter().enumerate() {
        if e.facets.len() == 2 && !smooth[k] {
            let (r1, r2) = (
                region_of[e.facets[0] as usize],
                region_of[e.facets[1] as usize],
            );
            if r1 != r2 {
                sharp.push((r1.min(r2), r1.max(r2), k));
            }
        }
    }
    sharp.sort_unstable();
    let mut curves: Vec<(usize, Patch)> = Vec::new();
    let mut vsets = Sets::new(m.v.len());
    let mut i = 0;
    while i < sharp.len() {
        let (r1, r2) = (sharp[i].0, sharp[i].1);
        let j = i + sharp[i..].partition_point(|s| (s.0, s.1) == (r1, r2));
        for s in &sharp[i..j] {
            let e = &edges[s.2];
            vsets.join(e.a, e.b);
        }
        // the chains: by their least vertex's set
        let mut chains: Vec<(u32, Vec<usize>)> = Vec::new();
        for s in &sharp[i..j] {
            let root = vsets.find(edges[s.2].a);
            match chains.iter_mut().find(|c| c.0 == root) {
                Some(c) => c.1.push(s.2),
                None => chains.push((root, vec![s.2])),
            }
        }
        for (_, chain) in chains {
            let first = chain.iter().copied().min().unwrap_or(0);
            let pair = (&regions[r1 as usize], &regions[r2 as usize]);
            match fit_curve(&m, &edges, &chain, pair, tol.v, tol_curved) {
                Ok(p) => curves.push((first, p)),
                Err(why) => unfitted.push(Unfitted {
                    count: Count::Edges(chain.len()),
                    why,
                }),
            }
        }
        i = j;
    }
    // 5. the order: cylinders, bores, helices, faces, edges, rims
    let mut patches: Vec<Patch> = Vec::new();
    for bore in [false, true] {
        patches.extend(
            cylinders
                .iter()
                .filter(|c| c.0 == bore)
                .map(|c| c.2.clone()),
        );
    }
    patches.extend(helices);
    patches.extend(faces_out);
    // the round edges (fillets and tori, by their first facet), then the
    // sharp ones (by their first mesh edge)
    blends.sort_by_key(|b| b.0);
    patches.extend(blends.into_iter().map(|b| b.1));
    curves.sort_by_key(|c| c.0);
    for rim in [false, true] {
        patches.extend(
            curves
                .iter()
                .filter(|c| matches!(c.1.shape, Shape::Rim { .. }) == rim)
                .map(|c| c.1.clone()),
        );
    }
    Fit {
        patches,
        deflection: d,
        inferred,
        curved: any_curve,
        unfitted,
    }
}

/// A chain of sharp mesh edges between two regions as a straight `edge`,
/// a round one, or a `rim` (a bore beside a plane).
#[expect(
    clippy::too_many_lines,
    reason = "a line tried, then a circle and its kind, in the order the method states"
)]
fn fit_curve(
    m: &Mesh,
    edges: &[Edge],
    chain: &[usize],
    pair: (&Region, &Region),
    tol_line: f64,
    tol_circle: f64,
) -> Result<Patch, String> {
    let mut vs: Vec<u32> = chain
        .iter()
        .flat_map(|&k| [edges[k].a, edges[k].b])
        .collect();
    vs.sort_unstable();
    vs.dedup();
    let count = Count::Edges(chain.len());
    let p0 = m.vtx(vs[0]);
    let far = vs
        .iter()
        .map(|&i| m.vtx(i))
        .max_by(|a, b| norm(sub(*a, p0)).total_cmp(&norm(sub(*b, p0))))
        .unwrap_or(p0);
    let dir = unit(sub(far, p0));
    let line_res = vs
        .iter()
        .map(|&i| norm(radial(sub(m.vtx(i), p0), dir)))
        .fold(0.0, f64::max);
    if line_res <= tol_line {
        let zs = vs.iter().map(|&i| dot(sub(m.vtx(i), p0), dir));
        let (z0, z1) = zs.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), z| {
            (a.min(z), b.max(z))
        });
        return Ok(Patch {
            shape: Shape::Line {
                point: add(p0, scale(z0, dir)),
                axis: dir,
                length: z1 - z0,
            },
            count,
            residual: line_res,
        });
    }
    // a circle: its plane from the vertices' spread, its section by Kasa
    #[expect(clippy::cast_precision_loss, reason = "a vertex count, below 2^53")]
    let k = vs.len() as f64;
    let c0 = scale(
        1.0 / k,
        vs.iter().fold([0.0; 3], |acc, &i| add(acc, m.vtx(i))),
    );
    let mut cov = [[0.0; 3]; 3];
    for &i in &vs {
        let d = sub(m.vtx(i), c0);
        for a in 0..3 {
            for b in 0..3 {
                cov[a][b] += d[a] * d[b];
            }
        }
    }
    let mut axis = least_eigenvector(cov);
    // a bore's exit: the bore's axis, the plane its surface
    let (bore, plane) = match (&pair.0.surface, &pair.1.surface) {
        (Surface::Cylinder { axis: a, .. }, Surface::Plane { point, normal })
        | (Surface::Plane { point, normal }, Surface::Cylinder { axis: a, .. }) => {
            (Some(*a), Some((*point, *normal)))
        }
        _ => (None, None),
    };
    if let Some(a) = bore {
        axis = if dot(a, axis) < 0.0 {
            scale(-1.0, a)
        } else {
            a
        };
    }
    let reference = default_ref(axis);
    let e2 = cross(axis, reference);
    let pts: Vec<[f64; 2]> = vs
        .iter()
        .map(|&i| {
            let d = sub(m.vtx(i), c0);
            [dot(d, reference), dot(d, e2)]
        })
        .collect();
    let (c, radius) = circle_2d(&pts).ok_or("on no line or circle")?;
    let centre = add(c0, add(scale(c[0], reference), scale(c[1], e2)));
    let res = vs
        .iter()
        .map(|&i| {
            let d = sub(m.vtx(i), centre);
            let h = dot(d, axis);
            h.hypot(norm(radial(d, axis)) - radius)
        })
        .fold(0.0, f64::max);
    if res.is_nan() || res > tol_circle {
        return Err(format!(
            "a chain of sharp edges on no line or circle (off a circle by {res:.3e} m)"
        ));
    }
    // the angle range: the whole turn for a closed chain
    let closed = chain.len() == vs.len();
    let a = if closed {
        None
    } else {
        let mut az: Vec<f64> = vs
            .iter()
            .map(|&i| {
                let d = sub(m.vtx(i), centre);
                dot(d, e2).atan2(dot(d, reference))
            })
            .collect();
        // an open chain: its gap is the one the chain does not cover
        range_of(&mut az, 0.0)
    };
    let is_bore = matches!(
        (&pair.0.surface, &pair.1.surface),
        (Surface::Cylinder { .. }, Surface::Plane { .. })
            | (Surface::Plane { .. }, Surface::Cylinder { .. })
    ) && bore_inside(m, pair);
    let shape = match (is_bore, plane) {
        (true, Some((pp, pn))) => Shape::Rim {
            point: centre,
            axis,
            reference,
            radius,
            a,
            plane_point: pp,
            plane_normal: pn,
        },
        _ => Shape::Circle {
            point: centre,
            axis,
            reference,
            radius,
            a,
        },
    };
    Ok(Patch {
        shape,
        count,
        residual: res,
    })
}

/// Whether the cylinder of a (cylinder, plane) pair is a bore: its facets'
/// normals point at its axis.
fn bore_inside(m: &Mesh, pair: (&Region, &Region)) -> bool {
    let r = match (&pair.0.surface, &pair.1.surface) {
        (Surface::Cylinder { .. }, _) => pair.0,
        _ => pair.1,
    };
    let Surface::Cylinder {
        axis_point, axis, ..
    } = r.surface
    else {
        return false;
    };
    cylinder_inside(m, &r.facets, axis_point, axis)
}

/// Whether facets fitted to a cylinder face its axis (a bore): their
/// area-weighted normals point at it.
fn cylinder_inside(m: &Mesh, facets: &[u32], axis_point: V3, axis: V3) -> bool {
    let mut out = 0.0;
    for &f in facets {
        let t = m.f[f as usize];
        let c = scale(1.0 / 3.0, add(add(m.vtx(t[0]), m.vtx(t[1])), m.vtx(t[2])));
        out += m.a2[f as usize] * dot(m.n[f as usize], radial(sub(c, axis_point), axis));
    }
    out < 0.0
}

/// Each region's largest dihedral across its own smooth edges.
fn set_deltas(
    edges: &[Edge],
    smooth: &[bool],
    turns: &[f64],
    region_of: &[u32],
    regions: &mut [Region],
) {
    for r in regions.iter_mut() {
        r.delta = 0.0;
    }
    for (k, e) in edges.iter().enumerate() {
        if smooth[k] {
            let (a, b) = (
                region_of[e.facets[0] as usize],
                region_of[e.facets[1] as usize],
            );
            if a == b {
                let r = &mut regions[a as usize];
                r.delta = r.delta.max(turns[k]);
            }
        }
    }
}

/// A region fitted as a plane, else a cylinder of at least
/// [`MIN_ARC_CHORDS`] flats (`flat_of`: each facet's flat; rules 3 and 4
/// of the module's method), its sagitta kept when curved; `(tol_v,
/// tol_fit)`: the vertex tolerance a plane is held to, and the one a
/// cylinder is (the vertex tolerance, or a given deflection).
fn plane_or_cylinder(
    m: &Mesh,
    r: &mut Region,
    flat_of: &[u32],
    (tol_v, tol_fit): (f64, f64),
    sags: &mut Vec<f64>,
) {
    let vs = m.vertices_of(&r.facets);
    let (o, normal, res) = fit_plane(m, &r.facets, &vs);
    if res <= tol_v {
        r.surface = Surface::Plane { point: o, normal };
        r.residual = res;
        return;
    }
    // a cylinder is a curve's evidence only from MIN_ARC_CHORDS flats on
    // it (rung AK.3's second attempt, attempt 1's verifier's defect 1):
    // one or two flats' profile is three points, which always lie on some
    // circle, so a face and the chord beside it, or a crease, came out a
    // cylinder of any radius, and its sagitta the mesh's deflection; such
    // a region goes on to its profile, where a bend under MIN_ARC_CHORDS
    // chords stays faces
    if flats(r, flat_of) < MIN_ARC_CHORDS {
        return;
    }
    // held to a tolerance the candidate does not set (rung AK.4, the
    // owner's ruling 1): until AK.4 it was `tol_v.max(sag / 4)`, the sag
    // the very radius being judged gave, so four flats on no circle passed
    // as a cylinder of a wrong radius whose sagitta then loosened every
    // guide's tolerance
    if let Some((axis_point, axis, radius, res)) = fit_cylinder(m, &r.facets, &vs)
        && res <= tol_fit
    {
        r.surface = Surface::Cylinder {
            axis_point,
            axis,
            radius,
        };
        r.residual = res;
        sags.push(sagitta(radius, chord(m, &r.facets, axis)));
    }
}

/// The sagitta of a chord `c` of a circle of radius `r`, `r - sqrt(r^2 -
/// (c / 2)^2)` (`r (1 - cos(theta / 2))`, theta the angle the chord spans),
/// in the form that does not cancel: `(c / 2)^2 / (r + sqrt(r^2 - (c /
/// 2)^2))`; a chord past the diameter is the radius's.
fn sagitta(r: f64, c: f64) -> f64 {
    let h2 = (c / 2.0).powi(2);
    h2 / (r + (r * r - h2).max(0.0).sqrt())
}

/// A curved region's chord: the largest extent of a facet's corners across
/// the `axis` (in its section's plane), each a difference of two stored
/// vertices.
///
/// Rung AK.4 (AK.3's third verifier, note 5; the owner's ruling 3): the
/// sagitta had been `R (1 - cos(delta / 2))`, delta the region's largest
/// dihedral, and a dihedral between thin facets carries `U32 |p| / h` of
/// float32 noise, h the facet's height over the edge: a cylinder of 32768
/// sides at 0.5 m inferred 1.21e-6 m against its true 4.6e-11, and the
/// value was not monotone in the sides.  A chord's length carries `U32 |p|
/// / c` of its own, so the sagitta from the fitted radius and the measured
/// chord is the tessellation's, as OCCT's `BRepMesh` states its own
/// deflection from the radius and the chord it cut.
fn chord(m: &Mesh, facets: &[u32], axis: V3) -> f64 {
    let mut c: f64 = 0.0;
    for &f in facets {
        let t = m.f[f as usize].map(|i| m.vtx(i));
        for (a, b) in [(0, 1), (1, 2), (2, 0)] {
            c = c.max(norm(radial(sub(t[b], t[a]), axis)));
        }
    }
    c
}

/// Each facet's flat, labelled by the flat's least facet: facets grown
/// across smooth edges whose two facets are coplanar (`coplanar`, within
/// `tol`), a facet joining only when its corners lie within `tol` of the
/// flat's seed's plane, the seeds taken largest facet first.
///
/// Rung AK.3's third attempt (attempt 2's verifier's defect 1): joined
/// edge by edge alone (a union-find of the coplanar edges), the flats
/// chained along a fine curve, whose neighbouring chords are offset by
/// about `r δ²`, under `tol` once δ is small, so a cylinder of thousands
/// of sides (or a small pin far from the origin) was one flat and refused
/// as no curve. Testing a candidate against the region's model and not the
/// neighbour it is reached from is region growing's remedy for that
/// leakage (Rabbani et al. 2006; CGAL's Shape Detection); the largest
/// facet is the seed whose normal its float32 corners disturb least.
fn flats_of(m: &Mesh, edges: &[Edge], smooth: &[bool], tol: f64) -> Vec<u32> {
    let n = m.f.len();
    // each facet's neighbours across a smooth, coplanar edge, as offsets
    // into one list (a CSR adjacency)
    let pairs: Vec<[u32; 2]> = edges
        .iter()
        .enumerate()
        .filter(|&(k, e)| smooth[k] && coplanar(m, e, tol))
        .map(|(_, e)| [e.facets[0], e.facets[1]])
        .collect();
    let mut start = vec![0_usize; n + 1];
    for p in &pairs {
        start[p[0] as usize + 1] += 1;
        start[p[1] as usize + 1] += 1;
    }
    for i in 0..n {
        start[i + 1] += start[i];
    }
    let mut next = start.clone();
    let mut adj = vec![0_u32; start[n]];
    for p in &pairs {
        for (a, b) in [(p[0], p[1]), (p[1], p[0])] {
            adj[next[a as usize]] = b;
            next[a as usize] += 1;
        }
    }
    let mut order: Vec<u32> = (0..n)
        .map(|f| u32::try_from(f).unwrap_or(u32::MAX))
        .collect();
    order.sort_by(|&a, &b| {
        m.a2[b as usize]
            .total_cmp(&m.a2[a as usize])
            .then(a.cmp(&b))
    });
    let mut flat_of = vec![u32::MAX; n];
    let mut stack: Vec<u32> = Vec::new();
    let mut members: Vec<u32> = Vec::new();
    for &seed in &order {
        if flat_of[seed as usize] != u32::MAX {
            continue;
        }
        let (p0, nrm) = (m.vtx(m.f[seed as usize][0]), m.n[seed as usize]);
        let on = |g: u32| {
            m.f[g as usize]
                .into_iter()
                .all(|v| dot(sub(m.vtx(v), p0), nrm).abs() <= tol)
        };
        members.clear();
        flat_of[seed as usize] = seed;
        members.push(seed);
        stack.push(seed);
        while let Some(f) = stack.pop() {
            for &g in &adj[start[f as usize]..start[f as usize + 1]] {
                if flat_of[g as usize] == u32::MAX && on(g) {
                    flat_of[g as usize] = seed;
                    members.push(g);
                    stack.push(g);
                }
            }
        }
        let least = members.iter().copied().min().unwrap_or(seed);
        for &g in &members {
            flat_of[g as usize] = least;
        }
    }
    flat_of
}

/// How many flats a region's facets lie on (`flat_of`: each facet's).
fn flats(r: &Region, flat_of: &[u32]) -> usize {
    let mut ids: Vec<u32> = r.facets.iter().map(|&f| flat_of[f as usize]).collect();
    ids.sort_unstable();
    ids.dedup();
    ids.len()
}

/// Whether an edge's two facets are one plane: each one's far vertex within
/// `tol` of the other's plane.
fn coplanar(m: &Mesh, e: &Edge, tol: f64) -> bool {
    let [f, g] = [e.facets[0], e.facets[1]];
    let far = |h: u32| {
        m.f[h as usize]
            .into_iter()
            .find(|&v| v != e.a && v != e.b)
            .unwrap_or(e.a)
    };
    let off = |h: u32, v: u32| dot(sub(m.vtx(v), m.vtx(e.a)), m.n[h as usize]).abs();
    off(f, far(g)) <= tol && off(g, far(f)) <= tol
}

/// The least distance from `c` to a boundary loop's edges.
fn loop_distance(m: &Mesh, lp: &[u32], c: V3) -> f64 {
    let k = lp.len();
    (0..k)
        .map(|i| {
            let (a, b) = (m.vtx(lp[i]), m.vtx(lp[(i + 1) % k]));
            let ab = sub(b, a);
            let l2 = dot(ab, ab);
            let t = if l2 > 0.0 {
                (dot(sub(c, a), ab) / l2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            norm(sub(c, add(a, scale(t, ab))))
        })
        .fold(f64::INFINITY, f64::min)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    /// A prism of `n` sides of radius `r` about z, `h` high, its caps
    /// fanned from their centres, wound outward.
    #[expect(clippy::cast_precision_loss, reason = "small counts")]
    #[expect(clippy::cast_possible_truncation, reason = "small counts")]
    fn prism(n: usize, r: f64, h: f64) -> (Vec<V3>, Vec<[u32; 3]>) {
        let mut v = Vec::new();
        for z in [0.0, h] {
            for k in 0..n {
                let a = TAU * k as f64 / n as f64;
                v.push([r * a.cos(), r * a.sin(), z]);
            }
        }
        v.push([0.0, 0.0, 0.0]);
        v.push([0.0, 0.0, h]);
        let (lo, hi) = ((2 * n) as u32, (2 * n + 1) as u32);
        let mut f = Vec::new();
        for k in 0..n {
            let j = (k + 1) % n;
            let (a, b, c, d) = (k as u32, j as u32, (n + j) as u32, (n + k) as u32);
            f.push([a, b, c]);
            f.push([a, c, d]);
            f.push([lo, b, a]);
            f.push([hi, d, c]);
        }
        (v, f)
    }

    #[test]
    fn a_fine_prism_is_a_cylinder_two_discs_and_two_circles() {
        let (n, r, h) = (64, 0.01, 0.02);
        let (v, f) = prism(n, r, h);
        let fit = fit(&v, &f, None);
        let kinds: Vec<&str> = fit.patches.iter().map(|p| p.shape.kind()).collect();
        assert_eq!(
            kinds,
            ["cylinder", "face", "face", "edge", "edge"],
            "{fit:#?}"
        );
        let Shape::Cylinder {
            radius, length, a, ..
        } = fit.patches[0].shape
        else {
            panic!("{fit:#?}")
        };
        assert!((radius - r).abs() < 1e-12 && (length - h).abs() < 1e-12 && a.is_none());
        assert_eq!(fit.patches[0].count, Count::Facets(2 * n));
        let want = r * (1.0 - (PI / f64::from(64_u8)).cos());
        assert!(
            (fit.deflection - want).abs() < 1e-12 * r,
            "{} {want}",
            fit.deflection
        );
        for p in &fit.patches[1..3] {
            assert!(matches!(p.shape, Shape::Annulus { radius_in, .. } if radius_in == 0.0));
            assert_eq!(p.count, Count::Facets(n));
        }
        for p in &fit.patches[3..] {
            assert!(matches!(p.shape, Shape::Circle { a: None, .. }));
            assert_eq!(p.count, Count::Edges(n));
        }
    }

    /// A fine cylinder is one, however small its chords' turn (rung AK.3's
    /// third attempt, attempt 2's verifier's defect 1): two neighbouring
    /// chords are offset by about `r δ²`, under the vertex tolerance once
    /// the sides are many or the part is far from the origin, so flats
    /// joined edge by edge chained round the whole circle into one flat
    /// and the cylinder, under `MIN_ARC_CHORDS` flats, was reported
    /// unfitted. Each case's sides are past where the chaining began: a
    /// 10 mm cylinder at the origin (about 9000 sides) and a 1 mm pin
    /// 0.2 m out (about 700).
    #[test]
    fn a_fine_cylinder_is_a_cylinder_near_or_far_from_the_origin() {
        for (n, r, h, x) in [
            (16_384, 0.01, 0.02, 0.0),
            (1024, 0.001, 0.002, 0.2),
            (2048, 0.001, 0.002, 0.2),
        ] {
            let (mut v, f) = prism(n, r, h);
            for p in &mut v {
                p[0] += x;
            }
            let fit = fit(&v, &f, None);
            let Some(Shape::Cylinder { radius, .. }) = fit.patches.first().map(|p| &p.shape) else {
                panic!(
                    "{n} sides of {r} m at x {x}: no cylinder: {:?}",
                    fit.unfitted
                );
            };
            assert!((radius - r).abs() < 1e-6 * r, "{n} sides: radius {radius}");
            // every side's sagitta, r (1 - cos(π / n)), is under the
            // float32 floor here, so the deflection is that floor and
            // `curved` is false: the cylinder is fitted all the same
            assert_eq!(fit.patches[0].count, Count::Facets(2 * n), "{n} sides");
        }
    }

    #[test]
    fn a_hexagonal_prism_is_eight_faces_and_eighteen_lines() {
        let (v, f) = prism(6, 0.01, 0.02);
        let fit = fit(&v, &f, None);
        let faces = fit
            .patches
            .iter()
            .filter(|p| p.shape.kind() == "face")
            .count();
        let lines = fit
            .patches
            .iter()
            .filter(|p| matches!(p.shape, Shape::Line { .. }))
            .count();
        assert_eq!((faces, lines, fit.patches.len()), (8, 18, 26), "{fit:#?}");
        assert!(fit.unfitted.is_empty());
    }

    #[test]
    fn a_given_deflection_under_the_sides_sagitta_makes_them_faces() {
        let (n, r) = (24, 0.01);
        let (v, f) = prism(n, r, 0.02);
        let sag = r * (1.0 - (PI / f64::from(24_u8)).cos());
        let coarse = fit(&v, &f, Some(sag / 2.0));
        assert!(coarse.patches.iter().all(|p| p.shape.kind() != "cylinder"));
        assert!((coarse.deflection - sag / 2.0).abs() <= f64::EPSILON * sag);
        assert!(!coarse.inferred);
        let fine = fit(&v, &f, Some(sag * 2.0));
        assert_eq!(fine.patches[0].shape.kind(), "cylinder");
        let _ = n;
    }

    #[test]
    fn the_eigenvector_and_the_circle_are_exact_on_exact_data() {
        let e = least_eigenvector([[2.0, 0.0, 0.0], [0.0, 3.0, 0.0], [0.0, 0.0, 1.0]]);
        assert!((e[2].abs() - 1.0).abs() < 1e-15);
        let pts: Vec<[f64; 2]> = (0..7)
            .map(|k| {
                let a = 0.3 * f64::from(k);
                [1.0 + 2.0 * a.cos(), -3.0 + 2.0 * a.sin()]
            })
            .collect();
        let (c, r) = circle_2d(&pts).unwrap();
        assert!(
            (c[0] - 1.0).abs() < 1e-12 && (c[1] + 3.0).abs() < 1e-12 && (r - 2.0).abs() < 1e-12
        );
        assert!(circle_2d(&[[0.0, 0.0], [1.0, 1.0], [2.0, 2.0]]).is_none());
    }

    #[test]
    fn a_partial_range_runs_from_its_gap() {
        let mut az = vec![0.1, 0.2, 0.3, 0.4];
        let (a0, a1) = range_of(&mut az, 0.15).unwrap();
        assert!((a0 - 0.1).abs() < 1e-15 && (a1 - 0.4).abs() < 1e-12);
        let mut full: Vec<f64> = (0..10).map(|k| -PI + 0.2 * PI * f64::from(k)).collect();
        assert!(range_of(&mut full, 0.3 * PI).is_none());
    }
}
