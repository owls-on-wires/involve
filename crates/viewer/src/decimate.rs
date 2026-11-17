//! Quadric edge-collapse decimation to a face budget: the server's levels
//! of detail (`ui/server/meshes.py`'s `decimate`, which calls VTK's
//! `vtkQuadricDecimation` with volume preservation on).  Written in-tree
//! (phase R's plan, 0.2.0: no runtime dependencies; quadric decimation is small).
//!
//! **What it must do.**  The meshes it meets are CAD tessellations, up to
//! 0.3 M faces, made largely of slivers: a 1024-section cylinder's cap
//! fan, a revolved section's walls.  A collapse rule that refuses any move
//! leaving a triangle with near-parallel edges (`fast_simplification`'s, tried
//! first in Python) removes almost nothing from such a mesh.  So nothing
//! here looks at a triangle's shape: a collapse is refused only if it
//! would fold a face, or pinch the surface (the link condition), and
//! even those refusals give way, last, rather than leave the mesh over its
//! budget (the budget is the contract: rung R.7, 0.2.0, "within the same
//! face budget").
//!
//! **The method** (Garland and Heckbert 1997, with Lindstrom's placement,
//! and an error bound measured against the mesh as written):
//! - Each vertex carries a quadric: the sum over its faces of the squared
//!   distance to each face's plane, weighted by the square root of the
//!   face's area (`AREA_POWER`), so a sliver's ill-defined plane counts for
//!   little and a few large faces do not drown many small ones.  A boundary
//!   edge (one face) adds a plane through it, perpendicular to its face,
//!   weighted by its length squared, so an open rim is held.
//! - An edge's collapse puts the merged vertex where the summed quadric is
//!   least.  The 3 x 3 system is solved through its eigen-decomposition,
//!   from the edge's midpoint, dropping directions whose eigenvalue is under
//!   `EIGEN_FLOOR` of the largest (Lindstrom's rule): on a plane or along a
//!   crease the minimum is a plane or a line, and the point chosen is the
//!   one nearest the midpoint, not wherever roundoff puts it.  One of the
//!   two vertices is kept instead when it is as good (`VERTEX_SNAP`), and
//!   the point is rounded to the float32 lattice point the quadric likes
//!   best (the output is float32).  VTK's volume step is here
//!   (`VOLUME_PRESERVATION`) but off: it measured worse.
//! - The cheapest edge goes first (a binary heap; ties broken by the
//!   vertex indices, so the result is the same run to run).  An entry is
//!   stale once either vertex has changed (a stamp per vertex); its cost is
//!   recomputed when popped and pushed back if it rose past the next entry.
//! - A collapse is refused if a surviving face's normal would turn by more
//!   than about 37 degrees (`FOLD_COS`; a fold) or if the two vertices
//!   share a neighbour that is not the third corner of a face on the edge
//!   (the link condition: a pinch to a non-manifold point).  Refused edges
//!   are retried after the heap runs dry; if the mesh is still over budget,
//!   the retries skip the checks.
//! - **The error bound.**  The quadric is a proxy: it sums squared
//!   distances to planes, and a CAD mesh's quadrics let a collapse cut
//!   across a thin wall or a fillet cheaply.  What the rung measures is the
//!   Hausdorff distance, so each collapse is also measured against it,
//!   locally: the mesh as written is tracked as points (its vertices and
//!   face centroids), each assigned to the current face nearest it of
//!   those around it, and a collapse is made only if every point of the
//!   faces it changes stays within the bound of a face it leaves, and the
//!   merged vertex and each new face's centroid are within the bound of the
//!   mesh as written (a box tree, [`crate::hausdorff::Surface`]).  The
//!   bound starts at a sixteenth of a float32 step (the output's own
//!   rounding) and doubles (`BOUND_GROWTH`), or jumps to the least error
//!   waiting, each time no collapse is left within it; so the collapses
//!   are made in rounds of rising error, cheapest quadric first within a
//!   round.  This is what makes the result's Hausdorff distance no worse
//!   than VTK's on the V reference (the numbers: rung R.7, 0.2.0); its
//!   cost is time, the error measurements dominating (47 s for the largest
//!   reference mesh, 0.3 M faces, the server caching the result).  Rung
//!   M.4a profiled it: the tracked points' reassignment after each
//!   collapse was most of it (every moved point measured against every
//!   face around the merged vertex), and it now skips the faces a box
//!   shows cannot be the nearest, for the same answer (`nearest_face`);
//!   mk2's drum to 50,000 faces went from 41 s to 18-20 s.
//!   [`decimate_counted`] gives the work done ([`Work`]), which a test
//!   reads where a clock would be load-dependent.
//!
//! The arithmetic is f64 on the float32 input; the output is rounded to
//! float32, the wire's precision, as VTK's output is by `astype(float32)`.

use std::cell::Cell;
use std::cmp::Ordering;
use std::collections::BinaryHeap;

use involve_geom::mesh::closest_on_triangle;

type V = [f64; 3];

/// Eigenvalues of the quadric below this fraction of the largest are
/// treated as zero (the direction is unconstrained): Lindstrom's
/// threshold.  Small enough that a crease of two planes meeting at a few
/// degrees is still found; large enough that a sliver's plane does not.
pub const EIGEN_FLOOR: f64 = 1e-3;
/// The ridge on the quadric's metric for the volume step, as a fraction of
/// its largest eigenvalue: the step moves along well-constrained
/// directions only as a last resort.
pub const VOLUME_RIDGE: f64 = 1e-3;
/// The weight of a boundary edge's constraint plane, per length squared
/// (an area, as the faces' planes are weighted).
pub const BOUNDARY_WEIGHT: f64 = 1.0;
/// Whether the volume is preserved.  VTK's `VolumePreservationOn` (as
/// `meshes.py` sets it) is here, but off: measured over the V reference's
/// 23 decimations it made the worst Hausdorff ratio to Python's worse, the
/// error bound holding the surface better than the volume step does.
pub const VOLUME_PRESERVATION: bool = false;
/// A collapse keeps one of its two vertices where it is when that costs
/// no more than the optimal point plus the error of a move of this
/// fraction of the edge's length (or of a float32 step).
pub const VERTEX_SNAP: f64 = 1e-6;
/// See [`Options::area_power`]: 0.5, the square root of the area, so a
/// CAD mesh's few large faces do not drown its many small ones (by area,
/// 1.0, the V reference's worst ratio was larger).
pub const AREA_POWER: f64 = 0.5;
/// See [`Options::fold_cos`]: a face may turn by up to about 37 degrees
/// (cos 0.8).  A wider allowance (90 degrees) let the coarse levels fold
/// thin walls into each other, which the Hausdorff distance sees.
pub const FOLD_COS: f64 = 0.8;
/// See [`Options::bound_growth`]: doubling.  A finer growth (1.1, 1.25)
/// made some meshes better and others worse, and was slower: 1.25 took
/// the largest mesh 69 s against 47 s here.
pub const BOUND_GROWTH: f64 = 2.0;

/// The decimation's choices (see the module docs); [`Options::default`] is
/// what the server uses.
#[derive(Clone, Copy, Debug)]
pub struct Options {
    /// Each face's plane weighted by its area to this power (1: by area,
    /// 0.5: by its square root, 0: each face's plane once).
    pub area_power: f64,
    /// The volume constraint.
    pub volume: bool,
    /// Prefer a vertex where it is (`VERTEX_SNAP`); 0 never does.
    pub vertex_snap: f64,
    /// `EIGEN_FLOOR`.
    pub eigen_floor: f64,
    /// A collapse is refused if a surviving face's normal turns so that
    /// the cosine of the turn is at or below this (`FOLD_COS`).
    pub fold_cos: f64,
    /// The error bound (see the module docs): each collapse's local
    /// distance to the mesh as written is measured, and only collapses
    /// within the current bound are made, the bound growing by this factor
    /// when none is left (at most 1: no bound, the quadric order alone).
    pub bound_growth: f64,
}

impl Default for Options {
    fn default() -> Options {
        Options {
            area_power: AREA_POWER,
            volume: VOLUME_PRESERVATION,
            vertex_snap: VERTEX_SNAP,
            eigen_floor: EIGEN_FLOOR,
            fold_cos: FOLD_COS,
            bound_growth: BOUND_GROWTH,
        }
    }
}

fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn scale(a: V, s: f64) -> V {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V, b: V) -> V {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn norm(a: V) -> f64 {
    dot(a, a).sqrt()
}

/// A quadric `x^T A x + 2 b . x + c`, A symmetric: a11 a12 a13 a22 a23
/// a33, then b1 b2 b3, then c.
#[derive(Clone, Copy, Debug, Default)]
struct Quadric([f64; 10]);

impl Quadric {
    /// `w` times the squared distance to the plane `n . x + d = 0` (n unit).
    fn plane(n: V, d: f64, w: f64) -> Quadric {
        Quadric([
            w * n[0] * n[0],
            w * n[0] * n[1],
            w * n[0] * n[2],
            w * n[1] * n[1],
            w * n[1] * n[2],
            w * n[2] * n[2],
            w * n[0] * d,
            w * n[1] * d,
            w * n[2] * d,
            w * d * d,
        ])
    }

    fn add(&mut self, o: &Quadric) {
        for k in 0..10 {
            self.0[k] += o.0[k];
        }
    }

    fn sum(a: &Quadric, b: &Quadric) -> Quadric {
        let mut q = *a;
        q.add(b);
        q
    }

    fn a(&self) -> [[f64; 3]; 3] {
        let q = &self.0;
        [[q[0], q[1], q[2]], [q[1], q[3], q[4]], [q[2], q[4], q[5]]]
    }

    fn b(&self) -> V {
        [self.0[6], self.0[7], self.0[8]]
    }

    fn eval(&self, x: V) -> f64 {
        let a = self.a();
        let ax = [dot(a[0], x), dot(a[1], x), dot(a[2], x)];
        (dot(x, ax) + 2.0 * dot(self.b(), x) + self.0[9]).max(0.0)
    }
}

/// The eigen-decomposition of a symmetric 3 x 3 matrix by cyclic Jacobi
/// rotations: (eigenvalues, eigenvectors as rows).  A fixed sweep count
/// and order, so it is deterministic; 3 x 3 converges in a few sweeps.
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
)]
fn eigen_sym(m: [[f64; 3]; 3]) -> ([f64; 3], [V; 3]) {
    let mut a = m;
    let mut v = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for _ in 0..16 {
        // converged when the off-diagonal is roundoff against the diagonal
        // (a fixed rule, so the result is the same run to run)
        let off = a[0][1].abs() + a[0][2].abs() + a[1][2].abs();
        let diag = a[0][0].abs() + a[1][1].abs() + a[2][2].abs();
        if off <= 1e-15 * diag || off == 0.0 {
            break;
        }
        for (p, q) in [(0usize, 1usize), (0, 2), (1, 2)] {
            if a[p][q] == 0.0 {
                continue;
            }
            let theta = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
            let t = theta.signum() / (theta.abs() + (theta * theta + 1.0).sqrt());
            let t = if theta == 0.0 { 1.0 } else { t };
            let c = 1.0 / (t * t + 1.0).sqrt();
            let s = t * c;
            // A <- J^T A J with J the rotation in the (p, q) plane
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
            // eigenvectors: V <- V J (kept as rows of V^T)
            for row in &mut v {
                let vp = row[p];
                let vq = row[q];
                row[p] = c * vp - s * vq;
                row[q] = s * vp + c * vq;
            }
        }
    }
    // columns of V are the eigenvectors; return them as rows
    let vecs = [
        [v[0][0], v[1][0], v[2][0]],
        [v[0][1], v[1][1], v[2][1]],
        [v[0][2], v[1][2], v[2][2]],
    ];
    ([a[0][0], a[1][1], a[2][2]], vecs)
}

/// How far a triangle's box is grown, as a fraction of its largest
/// coordinate, so that the closest point `closest_on_triangle` computes
/// (whose rounding can put it a few float64 steps outside the triangle's
/// corners' box: a corner plus a fraction of an edge, each to the nearest
/// float64) is inside it.  1e-12 is thousands of those steps (a float64
/// step is 2.2e-16 of the coordinate); the box only prunes, so the
/// generosity costs a few more triangles asked, never a different answer.
const GUARD: f64 = 1e-12;
/// How much a box's distance is taken down before it prunes, against its
/// own rounding and the rounding of the distance it stands for (each a few
/// float64 steps of relative error, 1e-16 each; 1e-9 is ample).
const PRUNE_SLACK: f64 = 1e-9;

/// A triangle's box, grown by [`GUARD`]: every closest point
/// `closest_on_triangle` gives on it is inside (rung M.4a).
fn guard_box(t: &[V; 3]) -> (V, V) {
    let mut lo = t[0];
    let mut hi = t[0];
    let mut m = 0.0f64;
    for p in t {
        for k in 0..3 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
            m = m.max(p[k].abs());
        }
    }
    let g = GUARD * m;
    (
        [lo[0] - g, lo[1] - g, lo[2] - g],
        [hi[0] + g, hi[1] + g, hi[2] + g],
    )
}

/// The squared distance from `p` to the box `lo`-`hi` (0 inside it): a
/// lower bound on the squared distance to anything in the box.
fn box_dist2(p: V, lo: V, hi: V) -> f64 {
    let mut d = 0.0;
    for k in 0..3 {
        let e = if p[k] < lo[k] {
            lo[k] - p[k]
        } else if p[k] > hi[k] {
            p[k] - hi[k]
        } else {
            0.0
        };
        d += e * e;
    }
    d
}

/// The squared distance from `p` to `closest_on_triangle`'s point on `t`:
/// the measure the tracked points' reassignment has always used.
fn tri_dist2(p: V, t: &[V; 3]) -> f64 {
    let (c, _) = closest_on_triangle(p, t[0], t[1], t[2]);
    dot(sub(c, p), sub(c, p))
}

/// The triangles of `tris` that may be the nearest to some point of
/// `points` (a group: the points of one face before a collapse), with each
/// point's squared distance to `start` (the triangle that face became, if
/// it survived; asked first).  A triangle is left out when its box
/// ([`guard_box`]) is farther from the group's box than the farthest any
/// point is from `start`: for every point of the group its computed
/// distance would then be larger than the start's, so it could neither win
/// nor tie ([`nearest_face`]).  Without a start, or with a distance that
/// does not measure (NaN), every triangle stays.
fn group_candidates(
    points: &[V],
    tris: &[[V; 3]],
    boxes: &[(V, V)],
    start: Option<usize>,
) -> (Vec<usize>, Vec<f64>) {
    let Some(s) = start else {
        return ((0..tris.len()).collect(), Vec::new());
    };
    let d_start: Vec<f64> = points.iter().map(|&p| tri_dist2(p, &tris[s])).collect();
    // the farthest any point is from the start; NaN keeps every triangle
    let mut far = 0.0f64;
    for &d in &d_start {
        far = if d.is_nan() || far.is_nan() {
            f64::NAN
        } else {
            far.max(d)
        };
    }
    if far.is_nan() || points.is_empty() {
        return ((0..tris.len()).collect(), d_start);
    }
    let mut glo = points[0];
    let mut ghi = points[0];
    for p in points {
        for k in 0..3 {
            glo[k] = glo[k].min(p[k]);
            ghi[k] = ghi[k].max(p[k]);
        }
    }
    let cands = boxes
        .iter()
        .enumerate()
        .filter(|&(_, &(lo, hi))| {
            // the gap between the two boxes: no point of the group is nearer
            let mut d = 0.0;
            for k in 0..3 {
                let e = (lo[k] - ghi[k]).max(glo[k] - hi[k]).max(0.0);
                d += e * e;
            }
            // a box that does not measure (NaN) is kept
            d.is_nan() || d * (1.0 - PRUNE_SLACK) <= far
        })
        .map(|(j, _)| j)
        .collect();
    (cands, d_start)
}

/// The index of the triangle of `tris` nearest `p` (the squared distance to
/// `closest_on_triangle`'s point, the least; of equals, the first; 0 when
/// none measures finite), and how many closest points it computed.  Only
/// the triangles `cands` are asked ([`group_candidates`]: the others cannot
/// be nearest); `start` is a triangle already asked and its distance.
/// `boxes` are the triangles' [`guard_box`]es.
///
/// Rung M.4a, "Decimation time": this is the tracked points' reassignment
/// after each collapse, which was the decimation's cost (2.36 G of its
/// 3.73 G closest points on mk2's drum to 50,000 faces: 20.5 M points
/// moved, each measured against every face around the merged vertex, 115
/// on average, a thousand at a cap's centre).  It gives the face the loop
/// it replaces gave, `for` each triangle in order, `if dd < best`, from
/// `(inf, first)`: the least distance and, of equal distances, the first
/// index.  Asked first, the point's own face makes the best distance small
/// at once, and a triangle whose box is farther than it is skipped: its
/// computed distance would be larger (the box holds its computed closest
/// point, [`GUARD`], and the comparison allows for rounding,
/// [`PRUNE_SLACK`]), so it could neither win nor tie.  The order the
/// triangles are asked in decides nothing: of equal distances the lower
/// index wins whichever came first.
#[expect(
    clippy::float_cmp,
    reason = "a tie is two equal distances, exactly: the loop it replaces kept the first of them"
)]
fn nearest_face(
    p: V,
    tris: &[[V; 3]],
    boxes: &[(V, V)],
    cands: &[usize],
    start: Option<(usize, f64)>,
) -> (usize, u64) {
    let mut best = (f64::INFINITY, 0usize);
    let mut skip = usize::MAX;
    if let Some((s, dd)) = start {
        skip = s;
        if dd < best.0 {
            best = (dd, s);
        }
    }
    let mut asked = 0u64;
    for &j in cands {
        let (lo, hi) = boxes[j];
        if j == skip || box_dist2(p, lo, hi) * (1.0 - PRUNE_SLACK) > best.0 {
            continue;
        }
        asked += 1;
        let dd = tri_dist2(p, &tris[j]);
        if dd < best.0 || (dd == best.0 && j < best.1) {
            best = (dd, j);
        }
    }
    (best.1, asked)
}

/// A heap entry: an edge's collapse cost and the stamps of its two
/// vertices when it was computed.  Ordered so the `BinaryHeap` (a max-heap)
/// pops the least cost first, ties to the lower vertex pair.
#[derive(Clone, Copy, Debug)]
struct Entry {
    cost: f64,
    a: u32,
    b: u32,
    sa: u32,
    sb: u32,
}

impl PartialEq for Entry {
    fn eq(&self, o: &Self) -> bool {
        self.cmp(o) == Ordering::Equal
    }
}
impl Eq for Entry {}
impl PartialOrd for Entry {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Entry {
    fn cmp(&self, o: &Self) -> Ordering {
        o.cost
            .total_cmp(&self.cost)
            .then_with(|| (o.a, o.b, o.sa, o.sb).cmp(&(self.a, self.b, self.sa, self.sb)))
    }
}

/// What a decimation did, counted (rung M.4a, "Decimation time"): a
/// measure of its work that does not depend on the host's load, so a test
/// can pin a speed-up where a wall-clock bound would be flaky (the host is
/// shared at load 15-40).  Counting changes no step: the counters are
/// written beside the work, never read by it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Work {
    /// Entries popped from the heap.
    pub pops: u64,
    /// Collapses made.
    pub collapses: u64,
    /// Merged-vertex placements computed (`place`: an eigen-decomposition
    /// and up to eight quadric evaluations each).
    pub placements: u64,
    /// Collapses measured against the error bound.
    pub bound_checks: u64,
    /// Closest points on a triangle computed by the bound's checks and the
    /// tracked points' reassignment (the box tree's own not counted).
    pub closest: u64,
    /// Points asked of the mesh as written's box tree.
    pub surface_queries: u64,
    /// Bound checks refused by a tracked point (no new face near it).
    pub point_refusals: u64,
    /// Of `closest`, those spent reassigning the tracked points after a
    /// collapse.
    pub closest_tracked: u64,
    /// Tracked points reassigned after a collapse.
    pub moved: u64,
    /// Boxes measured in those reassignments: each face around the merged
    /// vertex against each group of points (the points of one face before
    /// the collapse), and each point against the faces its group kept.
    pub boxes: u64,
}

/// [`Work`]'s counters, written through a shared reference (the
/// placements and checks borrow the mesh).
#[derive(Default)]
struct Counters {
    pops: Cell<u64>,
    collapses: Cell<u64>,
    placements: Cell<u64>,
    bound_checks: Cell<u64>,
    closest: Cell<u64>,
    surface_queries: Cell<u64>,
    point_refusals: Cell<u64>,
    closest_tracked: Cell<u64>,
    moved: Cell<u64>,
    boxes: Cell<u64>,
}

impl Counters {
    fn bump(c: &Cell<u64>, n: u64) {
        c.set(c.get() + n);
    }

    fn work(&self) -> Work {
        Work {
            pops: self.pops.get(),
            collapses: self.collapses.get(),
            placements: self.placements.get(),
            bound_checks: self.bound_checks.get(),
            closest: self.closest.get(),
            surface_queries: self.surface_queries.get(),
            point_refusals: self.point_refusals.get(),
            closest_tracked: self.closest_tracked.get(),
            moved: self.moved.get(),
            boxes: self.boxes.get(),
        }
    }
}

struct Mesh {
    pos: Vec<V>,
    q: Vec<Quadric>,
    tri: Vec<[u32; 3]>,
    face_alive: Vec<bool>,
    vf: Vec<Vec<u32>>,
    vert_alive: Vec<bool>,
    stamp: Vec<u32>,
    faces_left: usize,
    opt: Options,
    /// The mesh as written: its vertices and face centroids (the points
    /// whose distance to the current surface is tracked) ...
    pts: Vec<V>,
    /// ... each assigned to the current face it is nearest of those it
    /// has been compared with ...
    face_pts: Vec<Vec<u32>>,
    /// ... and its surface, for a merged vertex's distance to it.
    orig: Option<crate::hausdorff::Surface>,
    /// A float32 step at the largest coordinate: the output's resolution.
    f32_step: f64,
    /// The work done so far.
    count: Counters,
}

impl Mesh {
    fn neighbours(&self, v: u32) -> Vec<u32> {
        let mut n: Vec<u32> = Vec::with_capacity(8);
        for &f in &self.vf[v as usize] {
            for &w in &self.tri[f as usize] {
                if w != v {
                    n.push(w);
                }
            }
        }
        n.sort_unstable();
        n.dedup();
        n
    }

    /// The merged vertex's position and the collapse's quadric error.
    #[expect(
        clippy::many_single_char_names,
        reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
    )]
    #[expect(
        clippy::cast_possible_truncation,
        reason = "IVM1 stores f32: the position rounded to nearest, as NumPy's astype(float32)"
    )]
    fn place(&self, a: u32, b: u32) -> (f64, V) {
        Counters::bump(&self.count.placements, 1);
        let q = Quadric::sum(&self.q[a as usize], &self.q[b as usize]);
        let pa = self.pos[a as usize];
        let pb = self.pos[b as usize];
        let m = scale(add(pa, pb), 0.5);
        let am = q.a();
        let (lam, vecs) = eigen_sym(am);
        let lmax = lam.iter().fold(0.0f64, |s, &l| s.max(l.abs()));
        // the residual of the normal equations at the midpoint: -(A m + b)
        let r = scale(
            add([dot(am[0], m), dot(am[1], m), dot(am[2], m)], q.b()),
            -1.0,
        );
        let mut x = m;
        if lmax > 0.0 {
            for k in 0..3 {
                if lam[k] > self.opt.eigen_floor * lmax {
                    x = add(x, scale(vecs[k], dot(vecs[k], r) / lam[k]));
                }
            }
        }
        if self.opt.volume {
            // g . x = d keeps the faces' enclosed volume
            let (g, d) = self.volume_plane(a, b);
            let gg = dot(g, g);
            if gg > 0.0 {
                let mu = VOLUME_RIDGE * lmax + f64::MIN_POSITIVE;
                // M^-1 g with M = A + mu I, through the eigen-decomposition
                let mut mg = [0.0; 3];
                for k in 0..3 {
                    mg = add(mg, scale(vecs[k], dot(vecs[k], g) / (lam[k].max(0.0) + mu)));
                }
                let den = dot(g, mg);
                if den > 0.0 && den.is_finite() {
                    let step = (d - dot(g, x)) / den;
                    let y = add(x, scale(mg, step));
                    if y.iter().all(|c| c.is_finite()) {
                        x = y;
                    }
                }
            }
        }
        let l2 = dot(sub(pa, pb), sub(pa, pb));
        let cost = q.eval(x);
        if self.opt.vertex_snap > 0.0 {
            // a vertex kept where it is, when that is as good: no new
            // coordinate (no rounding to float32 on the way out), and on a
            // plane or a crease the exact surface.  "As good": within the
            // error of a move of a float32 step (the optimum's own rounding
            // on output would cost as much) or the fraction of the edge.
            let step = (self.opt.vertex_snap * self.opt.vertex_snap * l2)
                .max(self.f32_step * self.f32_step);
            let tol = (am[0][0] + am[1][1] + am[2][2]) * step;
            let (ca, cb) = (q.eval(pa), q.eval(pb));
            let (cv, pv) = if cb < ca { (cb, pb) } else { (ca, pa) };
            if cv <= cost + tol {
                return (cv, pv);
            }
        }
        // the output is float32: of the float32 points around x (each
        // coordinate rounded down or up), the one the quadric likes best,
        // so the rounding on the way out costs nothing more
        let mut best = (f64::INFINITY, x);
        for k in 0..8 {
            let mut y = [0.0; 3];
            for (j, c) in y.iter_mut().enumerate() {
                let f = x[j] as f32;
                let (lo, hi) = if f64::from(f) <= x[j] {
                    (f, f.next_up())
                } else {
                    (f.next_down(), f)
                };
                *c = if k >> j & 1 == 0 {
                    f64::from(lo)
                } else {
                    f64::from(hi)
                };
            }
            let c = q.eval(y);
            if c < best.0 {
                best = (c, y);
            }
        }
        best
    }

    /// The plane `g . x = d` of positions of the merged vertex that keep
    /// the signed volume (6x, about the origin) of the faces around the edge.
    #[expect(
        clippy::many_single_char_names,
        reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
    )]
    fn volume_plane(&self, a: u32, b: u32) -> (V, f64) {
        let mut g = [0.0; 3];
        let mut d = 0.0;
        let mut seen: Vec<u32> = Vec::with_capacity(16);
        for &v in &[a, b] {
            for &f in &self.vf[v as usize] {
                if seen.contains(&f) {
                    continue;
                }
                seen.push(f);
                let t = self.tri[f as usize];
                let p = [
                    self.pos[t[0] as usize],
                    self.pos[t[1] as usize],
                    self.pos[t[2] as usize],
                ];
                d += dot(p[0], cross(p[1], p[2]));
                let has_a = t.contains(&a);
                let has_b = t.contains(&b);
                if has_a && has_b {
                    continue; // vanishes: contributes nothing after
                }
                // the corner that moves, and the other two in winding order
                // every face visited here has a or b as a corner
                let Some(k) = t.iter().position(|&w| w == a || w == b) else {
                    continue;
                };
                let p1 = p[(k + 1) % 3];
                let p2 = p[(k + 2) % 3];
                g = add(g, cross(p1, p2));
            }
        }
        (g, d)
    }

    /// Whether collapsing a-b to x keeps every surviving face the right
    /// way up and the surface manifold.
    #[expect(
        clippy::many_single_char_names,
        reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
    )]
    fn valid(&self, a: u32, b: u32, x: V) -> bool {
        // the link condition
        let na = self.neighbours(a);
        let nb = self.neighbours(b);
        let mut opposite: Vec<u32> = Vec::new();
        for &f in &self.vf[a as usize] {
            let t = self.tri[f as usize];
            if t.contains(&b) {
                opposite.extend(t.iter().copied().filter(|&w| w != a && w != b));
            }
        }
        opposite.sort_unstable();
        opposite.dedup();
        let mut common = 0;
        for w in &na {
            if nb.binary_search(w).is_ok() {
                if opposite.binary_search(w).is_err() {
                    return false;
                }
                common += 1;
            }
        }
        if common != opposite.len() {
            return false;
        }
        // no face turned over
        for &v in &[a, b] {
            for &f in &self.vf[v as usize] {
                let t = self.tri[f as usize];
                if t.contains(&a) && t.contains(&b) {
                    continue;
                }
                let p = [
                    self.pos[t[0] as usize],
                    self.pos[t[1] as usize],
                    self.pos[t[2] as usize],
                ];
                let n_old = cross(sub(p[1], p[0]), sub(p[2], p[0]));
                let mut p2 = p;
                for k in 0..3 {
                    if t[k] == a || t[k] == b {
                        p2[k] = x;
                    }
                }
                let n_new = cross(sub(p2[1], p2[0]), sub(p2[2], p2[0]));
                // a face of no area has no way up to keep; one made of no
                // area is refused (it would be a hole in the display)
                if norm(n_old) > 0.0
                    && dot(n_old, n_new) <= self.opt.fold_cos * norm(n_old) * norm(n_new)
                {
                    return false;
                }
            }
        }
        true
    }

    /// The faces around a or b (each once).
    fn region(&self, a: u32, b: u32) -> Vec<u32> {
        let mut r: Vec<u32> = self.vf[a as usize].clone();
        for &f in &self.vf[b as usize] {
            if !self.tri[f as usize].contains(&a) {
                r.push(f);
            }
        }
        r
    }

    /// Whether the collapse keeps the surface within `limit` of the mesh as
    /// written, as far as it is tracked: every tracked point of the faces
    /// around the edge within `limit` of a face the collapse leaves, and the
    /// merged vertex and the new faces' centroids within `limit` of the mesh
    /// as written.
    #[expect(
        clippy::many_single_char_names,
        reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
    )]
    fn within_bound(&self, a: u32, b: u32, x: V, limit: f64) -> bool {
        Counters::bump(&self.count.bound_checks, 1);
        let region = self.region(a, b);
        let mut new: Vec<[V; 3]> = Vec::with_capacity(region.len());
        // each region face's new triangle (its index in `new`), or none
        // for the two faces on the edge, which the collapse removes
        let mut own: Vec<Option<usize>> = Vec::with_capacity(region.len());
        for &f in &region {
            let t = self.tri[f as usize];
            if t.contains(&a) && t.contains(&b) {
                own.push(None);
                continue;
            }
            let mut p = [
                self.pos[t[0] as usize],
                self.pos[t[1] as usize],
                self.pos[t[2] as usize],
            ];
            for k in 0..3 {
                if t[k] == a || t[k] == b {
                    p[k] = x;
                }
            }
            own.push(Some(new.len()));
            new.push(p);
        }
        if new.is_empty() {
            return false;
        }
        let l2 = limit * limit;
        let near_tri = |p: V, t: &[V; 3]| {
            Counters::bump(&self.count.closest, 1);
            let (c, _) = closest_on_triangle(p, t[0], t[1], t[2]);
            dot(sub(c, p), sub(c, p)) <= l2
        };
        for (&f, &mine) in region.iter().zip(&own) {
            for &pi in &self.face_pts[f as usize] {
                let p = self.pts[pi as usize];
                // A point is asked first of the new triangle its own face
                // becomes, where it most often is (rung M.4a, "Decimation
                // time"): the answer is an "any" over the new triangles, so
                // the order they are asked in changes no decision and no
                // byte, only how many are asked before the one that says
                // yes.  On mk2's drum to 50,000 faces the checks took
                // 1.37 G closest points before and 0.12 G with this.
                let near = match mine {
                    Some(k) => {
                        near_tri(p, &new[k])
                            || new
                                .iter()
                                .enumerate()
                                .any(|(j, t)| j != k && near_tri(p, t))
                    }
                    None => new.iter().any(|t| near_tri(p, t)),
                };
                if !near {
                    Counters::bump(&self.count.point_refusals, 1);
                    return false;
                }
            }
        }
        if !self.near_original(x, limit) {
            return false;
        }
        new.iter()
            .all(|t| self.near_original(scale(add(add(t[0], t[1]), t[2]), 1.0 / 3.0), limit))
    }

    /// Whether `q` is within `limit` of the mesh as written.
    fn near_original(&self, q: V, limit: f64) -> bool {
        Counters::bump(&self.count.surface_queries, 1);
        self.orig.as_ref().is_some_and(|s| s.within(q, limit))
    }

    /// Collapses b into a at x, the tracked points of the faces around the
    /// edge reassigned to the nearest face around the merged vertex.
    fn collapse_tracked(&mut self, a: u32, b: u32, x: V) {
        // the points, each with the face it was on (asked first below)
        let mut moved: Vec<(u32, u32)> = Vec::new();
        for f in self.region(a, b) {
            moved.extend(
                std::mem::take(&mut self.face_pts[f as usize])
                    .into_iter()
                    .map(|pi| (pi, f)),
            );
        }
        self.collapse(a, b, x);
        let around = self.vf[a as usize].clone();
        if around.is_empty() {
            return;
        }
        let tris: Vec<[V; 3]> = around
            .iter()
            .map(|&f| {
                let t = self.tri[f as usize];
                [
                    self.pos[t[0] as usize],
                    self.pos[t[1] as usize],
                    self.pos[t[2] as usize],
                ]
            })
            .collect();
        let boxes: Vec<(V, V)> = tris.iter().map(guard_box).collect();
        // Each point goes to the face nearest it, as it always has; rung
        // M.4a ("Decimation time") only stops measuring the faces that
        // cannot be that face (`group_candidates`, `nearest_face`).  On
        // mk2's drum to 50,000 faces this loop measured 2.36 G closest
        // points (20.5 M points moved against 115 faces each, on average)
        // and now 0.54 G; the result's bytes are the same (the test
        // `decimate_work`).  The moved points come grouped by the face they
        // were on, and a group shares one pruning.
        for group in moved.chunk_by(|x, y| x.1 == y.1) {
            let start = around.iter().position(|&g| g == group[0].1);
            let points: Vec<V> = group.iter().map(|&(pi, _)| self.pts[pi as usize]).collect();
            let (cands, d_start) = group_candidates(&points, &tris, &boxes, start);
            let asked_start = d_start.len() as u64;
            Counters::bump(&self.count.closest, asked_start);
            Counters::bump(&self.count.closest_tracked, asked_start);
            Counters::bump(&self.count.boxes, tris.len() as u64);
            for (i, (&(pi, _), &p)) in group.iter().zip(&points).enumerate() {
                let asked_first = start.map(|j| (j, d_start[i]));
                let (k, asked) = nearest_face(p, &tris, &boxes, &cands, asked_first);
                Counters::bump(&self.count.closest, asked);
                Counters::bump(&self.count.closest_tracked, asked);
                Counters::bump(&self.count.moved, 1);
                Counters::bump(&self.count.boxes, cands.len() as u64);
                self.face_pts[around[k] as usize].push(pi);
            }
        }
    }

    /// Collapses b into a at x.
    fn collapse(&mut self, a: u32, b: u32, x: V) {
        Counters::bump(&self.count.collapses, 1);
        let (au, bu) = (a as usize, b as usize);
        self.pos[au] = x;
        let qb = self.q[bu];
        self.q[au].add(&qb);
        let fb = std::mem::take(&mut self.vf[bu]);
        for f in fb {
            let fu = f as usize;
            if !self.face_alive[fu] {
                continue;
            }
            if self.tri[fu].contains(&a) {
                self.face_alive[fu] = false;
                self.faces_left -= 1;
                for &w in &self.tri[fu] {
                    if w != b {
                        self.vf[w as usize].retain(|&g| g != f);
                    }
                }
            } else {
                for w in &mut self.tri[fu] {
                    if *w == b {
                        *w = a;
                    }
                }
                self.vf[au].push(f);
            }
        }
        self.vert_alive[bu] = false;
        self.stamp[au] = self.stamp[au].wrapping_add(1);
        self.stamp[bu] = self.stamp[bu].wrapping_add(1);
    }

    fn entry(&self, a: u32, b: u32) -> (Entry, V) {
        let (a, b) = if a < b { (a, b) } else { (b, a) };
        let (cost, x) = self.place(a, b);
        (
            Entry {
                cost,
                a,
                b,
                sa: self.stamp[a as usize],
                sb: self.stamp[b as usize],
            },
            x,
        )
    }

    fn current(&self, e: &Entry) -> bool {
        self.vert_alive[e.a as usize]
            && self.vert_alive[e.b as usize]
            && self.stamp[e.a as usize] == e.sa
            && self.stamp[e.b as usize] == e.sb
    }
}

/// The mesh at no more than `budget` faces (see the module docs).  Faces
/// of no area in the input (a repeated corner) are dropped first.
#[must_use]
pub fn decimate(
    verts: &[[f32; 3]],
    faces: &[[u32; 3]],
    budget: usize,
) -> (Vec<[f32; 3]>, Vec<[u32; 3]>) {
    decimate_with(verts, faces, budget, &Options::default())
}

/// [`decimate`] with its choices given.
#[must_use]
pub fn decimate_with(
    verts: &[[f32; 3]],
    faces: &[[u32; 3]],
    budget: usize,
    opt: &Options,
) -> (Vec<[f32; 3]>, Vec<[u32; 3]>) {
    // `never` never stops it, so the result is always there; the fallback
    // (the mesh as written) is the type's, not a path taken
    decimate_until(verts, faces, budget, opt, &|| false)
        .unwrap_or_else(|| (verts.to_vec(), faces.to_vec()))
}

/// How many collapses [`decimate_until`] makes between two asks of `stop`
/// (an `Instant::now()` a thousand collapses costs nothing measurable).
const STOP_EVERY: usize = 1024;

/// A decimated mesh: its vertices and faces.
pub type Decimated = (Vec<[f32; 3]>, Vec<[u32; 3]>);

/// [`decimate_with`], asking `stop` before the first collapse and every
/// `STOP_EVERY` steps after: `None` when it said stop (rung V.5: the
/// server's bound on one decimation's time).  The steps it takes are
/// [`decimate_with`]'s, so a decimation that finishes gives the same mesh,
/// stopped or not before.
#[must_use]
pub fn decimate_until(
    verts: &[[f32; 3]],
    faces: &[[u32; 3]],
    budget: usize,
    opt: &Options,
    stop: &dyn Fn() -> bool,
) -> Option<Decimated> {
    decimate_work(verts, faces, budget, opt, stop).map(|(d, _)| d)
}

/// [`decimate_with`] and the work it did ([`Work`]): what a test reads to
/// pin the decimation's cost without a clock (rung M.4a).
#[must_use]
pub fn decimate_counted(
    verts: &[[f32; 3]],
    faces: &[[u32; 3]],
    budget: usize,
    opt: &Options,
) -> (Decimated, Work) {
    decimate_work(verts, faces, budget, opt, &|| false)
        .unwrap_or_else(|| ((verts.to_vec(), faces.to_vec()), Work::default()))
}

/// [`decimate_until`] with its [`Work`].
#[expect(
    clippy::many_single_char_names,
    reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
)]
#[expect(
    clippy::too_many_lines,
    reason = "one procedure in the order of the original it ports; split, its parts would pass most of its locals between them"
)]
#[expect(
    clippy::cast_possible_truncation,
    reason = "a mesh's face, vertex and node indices fit u32 below V.4's size cap (4 G faces is 200 GB of STL)"
)]
fn decimate_work(
    verts: &[[f32; 3]],
    faces: &[[u32; 3]],
    budget: usize,
    opt: &Options,
    stop: &dyn Fn() -> bool,
) -> Option<(Decimated, Work)> {
    if stop() {
        return None;
    }
    let nv = verts.len();
    let pos: Vec<V> = verts
        .iter()
        .map(|v| [f64::from(v[0]), f64::from(v[1]), f64::from(v[2])])
        .collect();
    let mut m = Mesh {
        pos,
        q: vec![Quadric::default(); nv],
        tri: faces.to_vec(),
        face_alive: faces
            .iter()
            .map(|t| t[0] != t[1] && t[1] != t[2] && t[0] != t[2])
            .collect(),
        vf: vec![Vec::new(); nv],
        vert_alive: vec![true; nv],
        stamp: vec![0; nv],
        faces_left: 0,
        opt: *opt,
        pts: Vec::new(),
        face_pts: Vec::new(),
        orig: None,
        f32_step: verts
            .iter()
            .flat_map(|v| v.iter())
            .fold(0.0f64, |m, c| m.max(f64::from(*c).abs()))
            * f64::from(f32::EPSILON),
        count: Counters::default(),
    };
    m.faces_left = m.face_alive.iter().filter(|&&a| a).count();
    // planes, area-weighted; edges and their face counts for the boundary
    let mut edges: Vec<(u32, u32, u32)> = Vec::with_capacity(3 * faces.len());
    let mut unit = vec![[0.0; 3]; faces.len()];
    for (f, t) in m.tri.iter().enumerate() {
        if !m.face_alive[f] {
            continue;
        }
        let p = [
            m.pos[t[0] as usize],
            m.pos[t[1] as usize],
            m.pos[t[2] as usize],
        ];
        let n = cross(sub(p[1], p[0]), sub(p[2], p[0]));
        let len = norm(n);
        for k in 0..3 {
            m.vf[t[k] as usize].push(f as u32);
            let (u, w) = (t[k], t[(k + 1) % 3]);
            edges.push((u.min(w), u.max(w), f as u32));
        }
        if len > 0.0 {
            let un = scale(n, 1.0 / len);
            unit[f] = un;
            let pq = Quadric::plane(un, -dot(un, p[0]), (0.5 * len).powf(opt.area_power));
            for &v in t {
                m.q[v as usize].add(&pq);
            }
        }
    }
    edges.sort_unstable();
    let mut i = 0;
    let mut unique: Vec<(u32, u32)> = Vec::new();
    while i < edges.len() {
        let mut j = i + 1;
        while j < edges.len() && edges[j].0 == edges[i].0 && edges[j].1 == edges[i].1 {
            j += 1;
        }
        let (u, w, f) = edges[i];
        if j - i == 1 && norm(unit[f as usize]) > 0.0 {
            // a boundary edge: a plane through it, perpendicular to its face
            let e = sub(m.pos[w as usize], m.pos[u as usize]);
            let bn = cross(e, unit[f as usize]);
            let l = norm(bn);
            if l > 0.0 {
                let bn = scale(bn, 1.0 / l);
                let pq =
                    Quadric::plane(bn, -dot(bn, m.pos[u as usize]), BOUNDARY_WEIGHT * dot(e, e));
                m.q[u as usize].add(&pq);
                m.q[w as usize].add(&pq);
            }
        }
        unique.push((u, w));
        i = j;
    }
    let bounded = opt.bound_growth > 1.0;
    if bounded {
        // the vertices, each on a face of its own, and each face's centroid
        // on its face (the mesh as written between its vertices)
        m.pts = m.pos.clone();
        m.face_pts = vec![Vec::new(); faces.len()];
        for v in 0..nv {
            if let Some(&f) = m.vf[v].first() {
                m.face_pts[f as usize].push(v as u32);
            }
        }
        for (f, t) in faces.iter().enumerate() {
            if m.face_alive[f] {
                let c = scale(
                    add(
                        add(m.pos[t[0] as usize], m.pos[t[1] as usize]),
                        m.pos[t[2] as usize],
                    ),
                    1.0 / 3.0,
                );
                m.face_pts[f].push(m.pts.len() as u32);
                m.pts.push(c);
            }
        }
        m.orig = Some(crate::hausdorff::Surface::new(verts, faces));
    }
    let mut heap: BinaryHeap<Entry> = unique.iter().map(|&(u, w)| m.entry(u, w).0).collect();
    // collapses over the error bound, keyed by their error
    let mut over: BinaryHeap<Entry> = BinaryHeap::new();
    // below a float32 step of the largest coordinate, an error is the
    // output's own rounding: the bound starts there
    let mut bound = m.f32_step / 16.0;
    let mut refused: Vec<(u32, u32)> = Vec::new();
    let mut checks = true;
    let mut collapsed_since_retry = true;
    let mut collapsed_since_growth = true;
    let mut steps = 0usize;
    while m.faces_left > budget {
        steps += 1;
        if steps.is_multiple_of(STOP_EVERY) && stop() {
            return None;
        }
        let popped = heap.pop();
        if popped.is_some() {
            Counters::bump(&m.count.pops, 1);
        }
        let Some(e) = popped else {
            // The heap is dry with the mesh still over budget.  First the
            // bound grows to the least error waiting (and by its factor at
            // least), and what it now admits comes back with what the
            // checks refused (their neighbourhood may have changed since).
            if let Some(least) = over.peek().map(|o| o.cost) {
                // A bound grown to infinity with no collapse since the last
                // growth admits nothing more: what waits measures NaN or
                // infinity (a collapse that leaves no surface, as the last
                // two faces of a closed mesh asked for one face).  The
                // state no longer changes, so another round would be the
                // same round for ever (rung V.3's fuzzing: a budget of 1
                // face on a 12-face box never returned).  The mesh stays
                // over its budget; a finite error is always reached first.
                if !bound.is_finite() && !collapsed_since_growth {
                    break;
                }
                collapsed_since_growth = false;
                bound = (bound * opt.bound_growth).max(least);
                while let Some(top) = over.peek_mut() {
                    if top.cost > bound {
                        break;
                    }
                    let o = std::collections::binary_heap::PeekMut::pop(top);

                    if m.vert_alive[o.a as usize] && m.vert_alive[o.b as usize] {
                        heap.push(m.entry(o.a, o.b).0);
                    }
                }
                for (u, w) in std::mem::take(&mut refused) {
                    if m.vert_alive[u as usize] && m.vert_alive[w as usize] {
                        heap.push(m.entry(u, w).0);
                    }
                }
                collapsed_since_retry = true;
                continue;
            }
            // Then what the checks refused.  A retry round that collapsed
            // nothing means the checks are what hold the mesh over budget:
            // they go, the budget is the contract.
            if refused.is_empty() {
                break;
            }
            if !collapsed_since_retry {
                if !checks {
                    break;
                }
                checks = false;
            }
            collapsed_since_retry = false;
            let again = std::mem::take(&mut refused);
            for (u, w) in again {
                if m.vert_alive[u as usize] && m.vert_alive[w as usize] {
                    heap.push(m.entry(u, w).0);
                }
            }
            continue;
        };
        if !m.current(&e) {
            continue;
        }
        // recomputed: a neighbour's move since may have changed the volume
        // plane; pushed back if it is no longer the cheapest
        let (fresh, x) = m.entry(e.a, e.b);
        if fresh.cost > e.cost && heap.peek().is_some_and(|n| n.cost < fresh.cost) {
            heap.push(fresh);
            continue;
        }
        if checks && !m.valid(e.a, e.b, x) {
            refused.push((e.a, e.b));
            continue;
        }
        if bounded {
            if !m.within_bound(e.a, e.b, x, bound) {
                // waits for the next growth of the bound (keyed by the
                // bound it failed: the least it could need)
                over.push(Entry {
                    cost: bound * opt.bound_growth,
                    ..fresh
                });
                continue;
            }
            m.collapse_tracked(e.a, e.b, x);
        } else {
            m.collapse(e.a, e.b, x);
        }
        collapsed_since_retry = true;
        collapsed_since_growth = true;
        for w in m.neighbours(e.a) {
            heap.push(m.entry(e.a, w).0);
        }
    }
    // compact: the surviving faces in their order, the vertices they use
    // in index order
    let mut used = vec![u32::MAX; nv];
    for (f, t) in m.tri.iter().enumerate() {
        if m.face_alive[f] {
            for &v in t {
                used[v as usize] = 0;
            }
        }
    }
    let mut out_v = Vec::new();
    for (u, p) in used.iter_mut().zip(&m.pos) {
        if *u == 0 {
            *u = out_v.len() as u32;
            out_v.push([p[0] as f32, p[1] as f32, p[2] as f32]);
        }
    }
    let out_f = m
        .tri
        .iter()
        .enumerate()
        .filter(|(f, _)| m.face_alive[*f])
        .map(|(_, t)| {
            [
                used[t[0] as usize],
                used[t[1] as usize],
                used[t[2] as usize],
            ]
        })
        .collect();
    Some(((out_v, out_f), m.count.work()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A closed cylinder of `n` sections: two cap fans of slivers and a wall
    /// of long thin quads (the capstan sample's kind of mesh).
    #[expect(
        clippy::many_single_char_names,
        reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
    )]
    #[expect(
        clippy::cast_precision_loss,
        reason = "a test mesh of a few hundred sides"
    )]
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a test mesh of a few hundred sides"
    )]
    fn cylinder(n: usize, r: f32, h: f32) -> (Vec<[f32; 3]>, Vec<[u32; 3]>) {
        let mut v = vec![[0.0, 0.0, 0.0], [0.0, 0.0, h]];
        for k in 0..n {
            let a = std::f32::consts::TAU * k as f32 / n as f32;
            v.push([r * a.cos(), r * a.sin(), 0.0]);
            v.push([r * a.cos(), r * a.sin(), h]);
        }
        let mut f = Vec::new();
        for k in 0..n {
            let (b0, t0) = (2 + 2 * k as u32, 3 + 2 * k as u32);
            let (b1, t1) = (2 + 2 * ((k + 1) % n) as u32, 3 + 2 * ((k + 1) % n) as u32);
            f.push([0, b1, b0]);
            f.push([1, t0, t1]);
            f.push([b0, b1, t1]);
            f.push([b0, t1, t0]);
        }
        (v, f)
    }

    /// Rung V.3 (found by probing `/api/mesh?faces=1`): a budget no
    /// collapse can reach - one face of a closed box, or none - returns
    /// with the mesh over it, where it looped for ever.
    #[test]
    fn a_budget_below_what_a_mesh_can_reach_returns() {
        let v: Vec<[f32; 3]> = (0..8u8)
            .map(|k| {
                [
                    f32::from(k & 1),
                    f32::from((k >> 1) & 1),
                    f32::from((k >> 2) & 1),
                ]
            })
            .collect();
        let f: Vec<[u32; 3]> = vec![
            [0, 2, 1],
            [1, 2, 3],
            [4, 5, 6],
            [5, 7, 6],
            [0, 1, 4],
            [1, 5, 4],
            [2, 6, 3],
            [3, 6, 7],
            [0, 4, 2],
            [2, 4, 6],
            [1, 3, 5],
            [3, 7, 5],
        ];
        for budget in [1, 0] {
            let t = std::time::Instant::now();
            let (_, of) = decimate(&v, &f, budget);
            assert!(
                t.elapsed().as_secs() < 5,
                "budget {budget}: {:?}",
                t.elapsed()
            );
            assert!(of.len() <= 2, "budget {budget}: {} faces", of.len());
        }
    }

    #[test]
    fn eigen_of_a_symmetric_matrix() {
        let m = [[4.0, 1.0, 0.5], [1.0, 3.0, 0.2], [0.5, 0.2, 1.0]];
        let (l, v) = eigen_sym(m);
        for k in 0..3 {
            let mv = [dot(m[0], v[k]), dot(m[1], v[k]), dot(m[2], v[k])];
            for j in 0..3 {
                assert!((mv[j] - l[k] * v[k][j]).abs() < 1e-12);
            }
        }
    }

    #[test]
    fn a_slivered_cylinder_decimates_to_its_budget() {
        let (v, f) = cylinder(1024, 0.01, 0.02);
        assert_eq!(f.len(), 4096);
        for budget in [2000, 500, 100] {
            let (dv, df) = decimate(&v, &f, budget);
            assert!(
                df.len() <= budget && df.len() + 4 >= budget,
                "{budget}: {}",
                df.len()
            );
            // still a cylinder: every vertex within a few percent of the surface
            for p in &dv {
                let rr = (p[0] * p[0] + p[1] * p[1]).sqrt();
                let on_wall = (rr - 0.01).abs() < 5e-4;
                let on_cap = p[2].abs() < 1e-6 || (p[2] - 0.02).abs() < 1e-6;
                assert!(on_wall || on_cap, "{p:?}");
            }
            // deterministic
            assert_eq!(decimate(&v, &f, budget), (dv, df));
        }
    }

    #[test]
    fn under_budget_is_untouched_by_the_caller() {
        let (v, f) = cylinder(16, 1.0, 1.0);
        let (dv, df) = crate::meshes::at_budget(v.clone(), f.clone(), 1000);
        assert_eq!((dv, df), (v, f));
    }

    /// The loop `nearest_face` replaced (rung M.4a): every triangle in
    /// order, the first of the least distances, from `(inf, 0)`.
    fn nearest_by_every_face(p: V, tris: &[[V; 3]]) -> usize {
        let mut best = (f64::INFINITY, 0);
        for (j, t) in tris.iter().enumerate() {
            let (c, _) = closest_on_triangle(p, t[0], t[1], t[2]);
            let dd = dot(sub(c, p), sub(c, p));
            if dd < best.0 {
                best = (dd, j);
            }
        }
        best.1
    }

    /// What `collapse_tracked` does for one face's points: the candidates,
    /// then each point's nearest face and the closest points it asked.
    fn search(
        points: &[V],
        tris: &[[V; 3]],
        boxes: &[(V, V)],
        start: Option<usize>,
    ) -> Vec<(usize, u64)> {
        let (cands, d_start) = group_candidates(points, tris, boxes, start);
        points
            .iter()
            .enumerate()
            .map(|(i, &p)| {
                let (k, a) = nearest_face(p, tris, boxes, &cands, start.map(|s| (s, d_start[i])));
                (k, a + u64::from(start.is_some()))
            })
            .collect()
    }

    /// Rung M.4a: the pruned search gives the face the full loop gave,
    /// from every start, on a fan of slivers around a hub (a cap's centre:
    /// the case it was written for), with repeated triangles (ties, the
    /// first must win), a triangle of no area, one far off at a large
    /// coordinate (the guard's scale) and points on, near, between and far
    /// from the faces; and it prunes (asks fewer than all, on the whole).
    #[test]
    #[expect(
        clippy::cast_precision_loss,
        reason = "a test fan of a few dozen sections"
    )]
    #[expect(
        clippy::many_single_char_names,
        reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
    )]
    fn the_pruned_nearest_face_is_the_full_loops() {
        let n = 48;
        let hub = [0.1, -0.2, 0.3];
        let rim = |k: usize| {
            let a = std::f64::consts::TAU * k as f64 / n as f64;
            [hub[0] + 0.05 * a.cos(), hub[1] + 0.05 * a.sin(), hub[2]]
        };
        let mut tris: Vec<[V; 3]> = (0..n).map(|k| [hub, rim(k), rim(k + 1)]).collect();
        tris.push(tris[5]);
        tris.insert(2, tris[7]);
        tris.push([hub, hub, rim(3)]);
        tris.push([
            [1e6, 1e6, 1e6],
            [1e6 + 1.0, 1e6, 1e6],
            [1e6, 1e6 + 1.0, 1e6],
        ]);
        let boxes: Vec<(V, V)> = tris.iter().map(guard_box).collect();
        // a fixed LCG: the same points every run
        let mut s: u64 = 0x2545_f491_4f6c_dd1d;
        let mut unit = || {
            s = s
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (s >> 11) as f64 / (1u64 << 53) as f64 - 0.5
        };
        let mut points: Vec<V> = vec![hub, rim(7), rim(0), tris[n + 3][1]];
        for _ in 0..400 {
            let r = if points.len().is_multiple_of(3) {
                0.2
            } else {
                1e-3
            };
            let k = points.len() % n;
            let c = scale(add(add(tris[k][0], tris[k][1]), tris[k][2]), 1.0 / 3.0);
            points.push(add(c, [r * unit(), r * unit(), r * unit() * 0.01]));
        }
        let (mut asked, mut all) = (0, 0);
        // groups of eight points, as a face's points come, from every start
        for group in points.chunks(8) {
            for start in std::iter::once(None).chain((0..tris.len()).map(Some)) {
                for (p, (got, a)) in group.iter().zip(search(group, &tris, &boxes, start)) {
                    assert_eq!(
                        got,
                        nearest_by_every_face(*p, &tris),
                        "{p:?} from {start:?}"
                    );
                    asked += a;
                    all += tris.len() as u64;
                }
            }
        }
        assert!(asked < all / 2, "asked {asked} of {all}");
    }

    /// Rung M.4a: a point the closest-point arithmetic cannot measure
    /// (NaN) is never pruned to a different answer: the full loop's first
    /// face.
    #[test]
    fn a_point_that_measures_nan_takes_the_first_face() {
        let tris = [
            [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            [[0.0, 0.0, 1.0], [1.0, 0.0, 1.0], [0.0, 1.0, 1.0]],
        ];
        let boxes: Vec<(V, V)> = tris.iter().map(guard_box).collect();
        let p = [f64::NAN, 0.0, 0.0];
        for start in [None, Some(0), Some(1)] {
            assert_eq!(search(&[p, [0.2, 0.2, 0.0]], &tris, &boxes, start)[0].0, 0);
        }
        assert_eq!(nearest_by_every_face(p, &tris), 0);
    }
}
