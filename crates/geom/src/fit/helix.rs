//! A drum's groove (rung AK.6 of 1.25.0, item 5): the regions the earlier
//! steps left unfitted that are one helical sweep, and the arc of its
//! axial section that is a groove's tube, as a `helix`.
//!
//! **The screw.**  A surface swept by a screw motion (turning about an
//! axis `a` through `p` while advancing `k` along it a radian) has every
//! normal perpendicular to the motion's velocity `v(x) = a x (x - p) + k a`:
//! `n . v = 0`, linear in the Plücker pair `(a, (p - o) x a + k a)` (o any
//! origin), so the least-squares screw of a region's facets is the
//! least eigenvector of a 6 x 6 form, with the moment eliminated the
//! 3 x 3 the profile's `revolution_axis` already solves, and `k` the
//! pair's dot (Pottmann and Randrup 1998; a surface of revolution is `k =
//! 0`).  That estimate is facet-level (a triangle of a ruled strip is not
//! tangent at its centroid), so it is refined: the mesh edges that run
//! along the sweep (their direction within [`ALONG`] of the velocity) join
//! two vertices of one ring of the sweep, which must map to one point of
//! the section `(rho, zeta)` (the distance from the axis, and `zeta = z -
//! k theta`); a Gauss-Newton on the axis's tilt and shift and `k` makes
//! them meet, and the screw is kept only when every such edge closes
//! within the vertex tolerance.
//!
//! **The groove.**  Regions sharing one screw and a mesh edge are one
//! sweep (the example kit's drums cut their groove's section into four
//! chords turning by 30 degrees, over `CURVE_DIHEDRAL`, so the groove is
//! four regions, each a helicoid strip no guide names).  Its vertices,
//! welded in the section within the tolerance, are the profile's nodes; a
//! facet joining two nodes is a segment; the chains' arcs (the profile's
//! own rule, at least `MIN_ARC_CHORDS` chords on one circle, each chord
//! under [`HELIX_CHORD_TURN`](super::HELIX_CHORD_TURN)) that are concave,
//! straddle the inward radial and sit farther from the axis than their
//! radius are grooves: the `helix` guide's tube about the centre line of
//! the arc's centre, `extent` the smaller of the arc's half-angles about
//! the inward radial, `z0`-`z1` the centre line's axial range over the
//! arc's vertices.
//!
//! **The surface.**  The sweep is a screw surface of its axial section's
//! circle, which is how the kit's drums measure (the rings of L5's hub
//! groove sit on one axial circle to the STL's precision); the format's
//! `helix` is the pipe about the centre line, which differs from it by at
//! most `groove_radius (sec(alpha) - 1)` (`tan(alpha) = |k| / R`, 2.7e-8 m
//! on L5's hub: 0.00021 m times 1.282e-4; AK.6's verifier's minor note
//! 4, the groove's radius, not the drum's).  The residual printed is the
//! vertices' distance from the pipe.

use super::profile::{Chain, arcs};
use super::{
    HELIX_CHORD_TURN, MIN_ARC_CHORDS, Mesh, Region, Surface, default_ref, jacobi,
    least_eigenvector, radial, solve_n, unit,
};
use crate::num::{V3, add, cross, dot, norm, scale, sub};
use std::f64::consts::{PI, TAU};

/// The most a mesh edge's direction may turn from the screw's velocity at
/// its middle and still be read as running along the sweep (rad): a
/// helix's chord over a station of angle `phi` turns from the velocity at
/// its middle by about `(|k| / R) phi^2 / 12`, far under it (2e-5 rad on
/// T2's hub), and a quad's diagonal by `atan(across / along)`, its sides'
/// ratio: 0.02 takes a quad 50 times longer along the sweep than across it
/// for a ring (rung AK.6: at 0.1, a coil of 16 stations a turn, whose
/// diagonals turn by 0.106 rad, and T2's hub, by 0.15, were near enough
/// to be misread).  The edges are read again on the refined screw.
pub(super) const ALONG: f64 = 0.02;

/// How tightly a region's facets must hold the screw's complex to be a
/// candidate sweep: the area-weighted rms of `n . v / |v|` (rad).  A
/// sweep's triangles stray from the velocity's plane by a fraction of the
/// section's turn across them (0.011 rad measured on L5's hub strips);
/// this is a cost filter only, the refinement and the arc decide.
pub(super) const SWEEP_RMS: f64 = 0.1;

/// How far two neighbouring regions' screws may differ and still be one
/// sweep's (relative: the axes' angle in rad, their lines' distance over
/// the region's radius, the advance's difference over the larger): the
/// per-strip estimates on L5 differ by 3e-5 rad and 4e-4 of the advance;
/// the arc test decides, so the bound is loose.
pub(super) const SCREW_AGREE: f64 = 0.05;

/// A helix found: its facets and its fields (the scene format's).
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Helix {
    /// The axis's point at the centre line's lower end (`z0` 0).
    pub point: V3,
    pub axis: V3,
    pub reference: V3,
    /// The centre line's radius.
    pub radius: f64,
    pub groove_radius: f64,
    pub pitch: f64,
    /// +1 or -1.
    pub hand: f64,
    /// The centre line's angle at `point` from `reference` (rad, [0, 2 pi)).
    pub phase: f64,
    /// The half-angle about the inward radial (rad).
    pub extent: f64,
    /// `z1`.
    pub length: f64,
    /// The largest vertex distance from the pipe (m).
    pub residual: f64,
    /// Its chordal sagitta: the larger of its section's chords' and its
    /// rings' (m).
    pub sag: f64,
}

/// A screw: its axis through `point` along the unit `axis`, `k` its
/// advance a radian.
#[derive(Clone, Copy, Debug)]
struct Screw {
    point: V3,
    axis: V3,
    k: f64,
}

impl Screw {
    fn velocity(&self, x: V3) -> V3 {
        add(
            cross(self.axis, sub(x, self.point)),
            scale(self.k, self.axis),
        )
    }

    /// `x` in the section: its distance from the axis and its `zeta` (not
    /// wrapped), theta measured from `e1` toward `e2 = axis x e1`.
    fn section(&self, x: V3, e1: V3, e2: V3) -> [f64; 2] {
        let d = sub(x, self.point);
        let r = radial(d, self.axis);
        let theta = dot(r, e2).atan2(dot(r, e1));
        [norm(r), dot(d, self.axis) - self.k * theta]
    }
}

/// The helices among the unfitted regions (`Surface::None`), each with
/// the facets it takes (ascending); `tol` the vertex tolerance a sweep's
/// rings close within and its section's nodes weld within.
pub(super) fn find(
    m: &Mesh,
    edges: &[super::Edge],
    regions: &[Region],
    region_of: &[u32],
    tol: f64,
) -> Vec<(Vec<u32>, Helix)> {
    // 1. each candidate region's screw
    let mut screws: Vec<Option<(Screw, f64)>> = vec![None; regions.len()];
    for (ri, r) in regions.iter().enumerate() {
        if matches!(r.surface, Surface::None) && r.facets.len() >= 2 * MIN_ARC_CHORDS {
            screws[ri] = complex(m, &r.facets).filter(|(s, _)| TAU * s.k.abs() > tol);
        }
    }
    if screws.iter().all(Option::is_none) {
        return Vec::new();
    }
    // 2. neighbours whose screws agree: one sweep
    let mut sets = super::Sets::new(regions.len());
    for e in edges {
        if e.facets.len() != 2 {
            continue;
        }
        let (a, b) = (
            region_of[e.facets[0] as usize] as usize,
            region_of[e.facets[1] as usize] as usize,
        );
        if a == b {
            continue;
        }
        if let (Some((sa, ra)), Some((sb, _))) = (screws[a], screws[b])
            && agree(&sa, &sb, ra)
        {
            sets.join(
                u32::try_from(a).unwrap_or(u32::MAX),
                u32::try_from(b).unwrap_or(u32::MAX),
            );
        }
    }
    // a fitted cylinder's band beside a sweep and coaxial with it joins it:
    // a section's chord across the axis's direction is a cylinder band (a
    // groove cut in an odd count of chords has one at its bottom), which
    // the earlier steps fitted as one, and it joins the chords either side
    let mut band = vec![false; regions.len()];
    for e in edges {
        if e.facets.len() != 2 {
            continue;
        }
        let (a, b) = (
            region_of[e.facets[0] as usize] as usize,
            region_of[e.facets[1] as usize] as usize,
        );
        for (c, d) in [(a, b), (b, a)] {
            let Some((sc, rc)) = screws[c] else { continue };
            if let Surface::Cylinder {
                axis_point, axis, ..
            } = regions[d].surface
            {
                let tilt = norm(cross(sc.axis, axis));
                let apart = norm(radial(sub(axis_point, sc.point), sc.axis));
                if tilt <= SCREW_AGREE && apart <= SCREW_AGREE * rc {
                    band[d] = true;
                    sets.join(
                        u32::try_from(c).unwrap_or(u32::MAX),
                        u32::try_from(d).unwrap_or(u32::MAX),
                    );
                }
            }
        }
    }
    // (root, the regions with a screw, the bands)
    let mut groups: Vec<(u32, Vec<usize>, Vec<usize>)> = Vec::new();
    for ri in 0..regions.len() {
        let screw = screws[ri].is_some();
        if !screw && !band[ri] {
            continue;
        }
        let root = sets.find(u32::try_from(ri).unwrap_or(u32::MAX));
        let g = if let Some(i) = groups.iter().position(|g| g.0 == root) {
            &mut groups[i]
        } else {
            groups.push((root, Vec::new(), Vec::new()));
            let last = groups.len() - 1;
            &mut groups[last]
        };
        if screw { g.1.push(ri) } else { g.2.push(ri) }
    }
    let mut out = Vec::new();
    // a region one sweep has grown over is no other's
    let mut claimed = vec![false; regions.len()];
    for (_, members, bands) in &groups {
        if members.is_empty() || members.iter().chain(bands).any(|&r| claimed[r]) {
            continue;
        }
        let group = Group {
            regions,
            region_of,
            members: members.clone(),
            bands: bands.clone(),
        };
        out.extend(sweep(m, edges, group, &mut claimed, tol));
    }
    out.sort_by_key(|(f, _)| f.first().copied());
    out
}

/// Two regions' screws as one sweep's ([`SCREW_AGREE`]); `radius` the
/// first region's distance from its axis.
fn agree(a: &Screw, b: &Screw, radius: f64) -> bool {
    // an axis's sign is free and flips nothing else of a screw (k keeps
    // its sign: z and theta both turn over), so the axes are compared as
    // lines
    let tilt = norm(cross(a.axis, b.axis));
    let apart = norm(radial(sub(b.point, a.point), a.axis));
    let k = (a.k - b.k).abs() / a.k.abs().max(b.k.abs());
    tilt <= SCREW_AGREE && apart <= SCREW_AGREE * radius && k <= SCREW_AGREE
}

/// The least-squares screw of the facets' normals (the module's complex,
/// about their area-weighted centroid), and their mean distance from its
/// axis; None when the normals do not span space (a plane, a cylinder or
/// an extrusion: no screw is determined), the complex is not tight
/// ([`SWEEP_RMS`]), or a number is not finite.
fn complex(m: &Mesh, facets: &[u32]) -> Option<(Screw, f64)> {
    let mut w = 0.0;
    let mut o = [0.0; 3];
    let cen = |f: u32| {
        let t = m.f[f as usize];
        scale(1.0 / 3.0, add(add(m.vtx(t[0]), m.vtx(t[1])), m.vtx(t[2])))
    };
    for &f in facets {
        let a = m.a2[f as usize];
        w += a;
        o = add(o, scale(a, cen(f)));
    }
    if w.is_nan() || w <= 0.0 {
        return None;
    }
    o = scale(1.0 / w, o);
    let (mut a, mut b, mut c) = ([[0.0; 3]; 3], [[0.0; 3]; 3], [[0.0; 3]; 3]);
    for &f in facets {
        let wt = m.a2[f as usize];
        let n = m.n[f as usize];
        let u = cross(sub(cen(f), o), n);
        for i in 0..3 {
            for j in 0..3 {
                a[i][j] += wt * u[i] * u[j];
                b[i][j] += wt * u[i] * n[j];
                c[i][j] += wt * n[i] * n[j];
            }
        }
    }
    let (lc, vc) = jacobi(c);
    let lmax = lc.iter().copied().fold(0.0, f64::max);
    let lmin = lc.iter().copied().fold(f64::INFINITY, f64::min);
    // normals in one plane (or one line) fix no screw
    if lmax.is_nan() || lmax <= 0.0 || lmin <= 1e-6 * lmax {
        return None;
    }
    let mut cinv = [[0.0; 3]; 3];
    for k in 0..3 {
        for i in 0..3 {
            for j in 0..3 {
                cinv[i][j] += vc[i][k] * vc[j][k] / lc[k];
            }
        }
    }
    let mut s = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            let mut bcb = 0.0;
            for p in 0..3 {
                for q in 0..3 {
                    bcb += b[i][p] * cinv[p][q] * b[j][q];
                }
            }
            s[i][j] = a[i][j] - bcb;
        }
    }
    let t = s;
    for (i, row) in s.iter_mut().enumerate() {
        for (j, x) in row.iter_mut().enumerate() {
            *x = 0.5 * (t[i][j] + t[j][i]);
        }
    }
    let axis = least_eigenvector(s);
    let bta: V3 = [0, 1, 2].map(|j| (0..3).map(|i| b[i][j] * axis[i]).sum::<f64>());
    let mom: V3 = [0, 1, 2].map(|i| -(0..3).map(|q| cinv[i][q] * bta[q]).sum::<f64>());
    let screw = Screw {
        point: add(o, cross(axis, mom)),
        axis,
        k: dot(axis, mom),
    };
    let (rms, radius) = tightness(m, facets, &screw);
    let finite = screw.point.iter().chain(&screw.axis).all(|x| x.is_finite())
        && screw.k.is_finite()
        && radius.is_finite();
    (finite && rms <= SWEEP_RMS && radius > 0.0).then_some((screw, radius))
}

/// How tightly the facets hold a screw: the area-weighted rms of `n . v /
/// |v|` over them (rad), and their mean distance from its axis (NaN for
/// facets of no area).
fn tightness(m: &Mesh, facets: &[u32], screw: &Screw) -> (f64, f64) {
    let (mut w, mut e2, mut rsum) = (0.0, 0.0, 0.0);
    for &f in facets {
        let wt = m.a2[f as usize];
        let t = m.f[f as usize];
        let x = scale(1.0 / 3.0, add(add(m.vtx(t[0]), m.vtx(t[1])), m.vtx(t[2])));
        let v = screw.velocity(x);
        let vn = norm(v);
        if vn > 0.0 {
            e2 += wt * (dot(m.n[f as usize], v) / vn).powi(2);
        }
        rsum += wt * norm(radial(sub(x, screw.point), screw.axis));
        w += wt;
    }
    ((e2 / w).sqrt(), rsum / w)
}

/// The mesh edges among `facets` that run along the screw (their
/// direction within [`ALONG`] of its velocity at their middle).
fn along_edges(
    m: &Mesh,
    edges: &[super::Edge],
    inside: &dyn Fn(u32) -> bool,
    s: &Screw,
) -> Vec<(u32, u32)> {
    let mut out = Vec::new();
    for e in edges {
        if !e.facets.iter().any(|&f| inside(f)) {
            continue;
        }
        let (a, b) = (m.vtx(e.a), m.vtx(e.b));
        let d = sub(b, a);
        let v = s.velocity(scale(0.5, add(a, b)));
        let (dn, vn) = (norm(d), norm(v));
        if dn > 0.0 && vn > 0.0 && norm(cross(d, v)) <= ALONG.sin() * dn * vn {
            out.push((e.a, e.b));
        }
    }
    out
}

/// The along-edges' misfits under a screw: each edge's ends' section
/// points' differences (2 per edge).
fn misfits(m: &Mesh, along: &[(u32, u32)], s: &Screw, out: &mut Vec<f64>) {
    out.clear();
    for &(a, b) in along {
        let (xa, xb) = (m.vtx(a), m.vtx(b));
        let (ra, rb) = (
            radial(sub(xa, s.point), s.axis),
            radial(sub(xb, s.point), s.axis),
        );
        let dtheta = dot(cross(rb, ra), s.axis).atan2(dot(rb, ra));
        out.push(norm(ra) - norm(rb));
        out.push(dot(sub(xa, xb), s.axis) - s.k * dtheta);
    }
}

/// The screw perturbed by `d`: the axis tilted by `d[0..2]` (rad) about two
/// directions across it, its point moved by `d[2..4]` (m) across it, `k`
/// moved by `d[4]` (m a radian).
fn moved(s: &Screw, u1: V3, u2: V3, d: [f64; 5]) -> Screw {
    Screw {
        point: add(s.point, add(scale(d[2], u1), scale(d[3], u2))),
        axis: unit(add(s.axis, add(scale(d[0], u1), scale(d[1], u2)))),
        k: s.k + d[4],
    }
}

/// [`REFINE`]'s steps at most.
const REFINE: usize = 12;

/// The screw refined on its along-edges (the module's method), or None
/// when they do not all close within `tol` (or there are fewer than the
/// unknowns).
///
/// It stops when the edges close within `tol / 4` *and* the last step
/// has settled the screw (rung AL.13): the edges' misfits alone are the
/// wrong measure of the screw's error for the section that follows.  An
/// along-edge spans one station, so an error `dk` in the advance shows in
/// its misfit as `dk` times the station's angle (2 pi / 48 = 0.13 rad on
/// the ladder's coil), while the section's `zeta = z - k theta` takes it
/// times the vertex's own `theta`, up to pi (`atan2`'s range): 24 times
/// more there, so a screw whose edges close within `tol / 4` after one
/// Gauss-Newton step can still split one node of the section into two
/// beyond the weld's `tol`.  That is what printed no helix, at random
/// leads, on a coil steeper than about 0.2 of a turn a circumference
/// (`dk` grows with `k`: the ladder's coil of 48 stations at a lead of
/// 0.0165 m welded 10 nodes for 8, two of them 3.8e-8 m apart on a `tol`
/// of 3.7e-8; the fit ladder's steep sweep).  Gauss-Newton converges
/// quadratically from there, so the step after the edges close is the
/// last that moves the screw: it is settled when that step moved `theta
/// k` by at most `tol / 4` over the half-turn (`|dk| pi`), the axis's
/// point by at most `tol / 4`, and a point at `radius` by its tilt by at
/// most `tol / 4` (Dennis and Schnabel's stopping test on the step as
/// well as the residual, measured in the section the weld reads).
fn refine(m: &Mesh, along: &[(u32, u32)], start: Screw, radius: f64, tol: f64) -> Option<Screw> {
    if along.len() < 5 {
        return None;
    }
    let mut s = start;
    let mut r0 = Vec::new();
    let mut r1 = Vec::new();
    let mut settled = false;
    for _ in 0..REFINE {
        let u1 = default_ref(s.axis);
        let u2 = cross(s.axis, u1);
        misfits(m, along, &s, &mut r0);
        let worst = r0.iter().fold(0.0f64, |w, x| w.max(x.abs()));
        if worst <= tol / 4.0 && settled {
            break;
        }
        // forward differences, each step a millionth of its scale
        let h = [1e-6, 1e-6, 1e-6 * radius, 1e-6 * radius, 1e-6 * s.k.abs()];
        let mut jt: Vec<Vec<f64>> = Vec::with_capacity(5);
        for (q, &hq) in h.iter().enumerate() {
            let mut d = [0.0; 5];
            d[q] = hq;
            misfits(m, along, &moved(&s, u1, u2, d), &mut r1);
            jt.push(r1.iter().zip(&r0).map(|(a, b)| (a - b) / hq).collect());
        }
        let mut n = [[0.0; 5]; 5];
        let mut g = [0.0; 5];
        for i in 0..5 {
            for j in 0..5 {
                n[i][j] = jt[i].iter().zip(&jt[j]).map(|(a, b)| a * b).sum();
            }
            g[i] = -jt[i].iter().zip(&r0).map(|(a, b)| a * b).sum::<f64>();
        }
        let d = solve_n(n, g)?;
        s = moved(&s, u1, u2, d);
        settled = d[4].abs() * PI <= tol / 4.0
            && d[2].hypot(d[3]) <= tol / 4.0
            && d[0].hypot(d[1]) * radius <= tol / 4.0;
    }
    misfits(m, along, &s, &mut r0);
    let worst = r0.iter().fold(0.0f64, |w, x| w.max(x.abs()));
    (worst <= tol && s.k.is_finite() && s.point.iter().chain(&s.axis).all(|x| x.is_finite()))
        .then_some(s)
}

/// A sweep's regions: the ones with a screw of their own or grown over
/// (`members`, whose along-edges refine it) and the cylinder bands beside
/// them.
struct Group<'a> {
    regions: &'a [Region],
    region_of: &'a [u32],
    members: Vec<usize>,
    bands: Vec<usize>,
}

impl Group<'_> {
    fn facets(&self) -> Vec<u32> {
        let mut f: Vec<u32> = self
            .members
            .iter()
            .chain(&self.bands)
            .flat_map(|&ri| self.regions[ri].facets.iter().copied())
            .collect();
        f.sort_unstable();
        f
    }

    /// The screw refined on the members' along-edges from `start`, the
    /// edges read again on the refined screw and the screw refined on them
    /// when they differ.
    fn refine(
        &self,
        m: &Mesh,
        edges: &[super::Edge],
        start: Screw,
        radius: f64,
        tol: f64,
    ) -> Option<Screw> {
        let mut member = vec![false; self.regions.len()];
        for &r in &self.members {
            member[r] = true;
        }
        let inside = |f: u32| member[self.region_of[f as usize] as usize];
        let along = along_edges(m, edges, &inside, &start);
        let first = refine(m, &along, start, radius, tol)?;
        let again = along_edges(m, edges, &inside, &first);
        if again == along {
            Some(first)
        } else {
            refine(m, &again, first, radius, tol)
        }
    }

    /// The group grown over its neighbours as region growing grows a
    /// region, by the model and not by the neighbour reached (Rabbani et
    /// al. 2006): an unfitted region whose facets hold the screw (within
    /// [`SWEEP_RMS`]) and whose along-edges close within `tol` (a chord
    /// strip whose own complex is ill-conditioned: a coarse groove's
    /// strip over one turn, 32 facets, measured at AK.6 off by a right
    /// angle), and a cylinder band coaxial with it; until none joins.
    /// Whether any did.
    fn grow(
        &mut self,
        m: &Mesh,
        edges: &[super::Edge],
        s: &Screw,
        claimed: &[bool],
        tol: f64,
    ) -> bool {
        let n = self.regions.len();
        let mut inside = vec![false; n];
        for &r in self.members.iter().chain(&self.bands) {
            inside[r] = true;
        }
        let mut tried = vec![false; n];
        let mut grew = false;
        loop {
            let mut added = false;
            for e in edges {
                if e.facets.len() != 2 {
                    continue;
                }
                let (a, b) = (
                    self.region_of[e.facets[0] as usize] as usize,
                    self.region_of[e.facets[1] as usize] as usize,
                );
                if inside[a] == inside[b] {
                    continue;
                }
                let q = if inside[a] { b } else { a };
                if tried[q] || claimed[q] {
                    continue;
                }
                tried[q] = true;
                let r = &self.regions[q];
                match r.surface {
                    Surface::None => {
                        let (rms, _) = tightness(m, &r.facets, s);
                        let own = |f: u32| self.region_of[f as usize] as usize == q;
                        let along = along_edges(m, edges, &own, s);
                        let mut mis = Vec::new();
                        misfits(m, &along, s, &mut mis);
                        if rms <= SWEEP_RMS
                            && !along.is_empty()
                            && mis.iter().all(|x| x.abs() <= tol)
                        {
                            inside[q] = true;
                            self.members.push(q);
                            added = true;
                        }
                    }
                    Surface::Cylinder {
                        axis_point, axis, ..
                    } => {
                        let (_, radius) = tightness(m, &r.facets, s);
                        let tilt = norm(cross(s.axis, axis));
                        let apart = norm(radial(sub(axis_point, s.point), s.axis));
                        if tilt <= SCREW_AGREE && apart <= SCREW_AGREE * radius {
                            inside[q] = true;
                            self.bands.push(q);
                            added = true;
                        }
                    }
                    _ => {}
                }
            }
            if !added {
                break;
            }
            grew = true;
            // a region tried before the group reached its other side may
            // join now
            tried.fill(false);
        }
        grew
    }
}

/// One sweep's grooves: its screw refined, the group grown over its
/// neighbours on it, its section's arcs that are grooves as helices; the
/// group's regions marked `claimed`.
#[expect(
    clippy::too_many_lines,
    reason = "the screw, the section, its chains and each arc's helix in their order, each reading the one before"
)]
fn sweep(
    m: &Mesh,
    edges: &[super::Edge],
    mut group: Group<'_>,
    claimed: &mut [bool],
    tol: f64,
) -> Vec<(Vec<u32>, Helix)> {
    let Some((start, radius)) = complex(m, &group.facets()) else {
        return Vec::new();
    };
    let Some(mut s) = group.refine(m, edges, start, radius, tol) else {
        return Vec::new();
    };
    if group.grow(m, edges, &s, claimed, tol) {
        let Some(again) = group.refine(m, edges, s, radius, tol) else {
            return Vec::new();
        };
        s = again;
    }
    for &r in group.members.iter().chain(&group.bands) {
        claimed[r] = true;
    }
    let facets = group.facets();
    let facets = facets.as_slice();
    let pitch = TAU * s.k.abs();
    if pitch.is_nan() || pitch <= tol {
        return Vec::new();
    }
    let e1 = default_ref(s.axis);
    let e2 = cross(s.axis, e1);
    // the section: zeta wrapped into the pitch-long window that starts
    // in the widest gap of the vertices' zeta about the pitch (a sweep's
    // section is narrower than its pitch, or its turns would meet), at
    // its middle (rung AM.18): the gap is reckoned on `z mod pitch` and
    // the wrap is `zref + (z - zref) mod pitch`, which round differently,
    // so a window opened *at* the first vertex past the gap put a hair
    // under it a vertex of that node whose raw zeta lies a period away,
    // and wrapped it a whole pitch from its siblings: the node split in
    // two and the groove's arc was lost (the fit ladder's one-turn coil of
    // 16 stations, at leads scattered from about 0.05 m: 0.0516 m welded 7
    // nodes for 6, one of a single vertex).  At the gap's middle every
    // vertex is half the gap from the opening, as a circular sample is
    // cut at the middle of its widest empty arc (Fisher 1993, 2.3.1), and
    // no vertex's wrapped zeta moves but the ones the rounding threw
    let vs = m.vertices_of(facets);
    let raw: Vec<[f64; 2]> = vs.iter().map(|&v| s.section(m.vtx(v), e1, e2)).collect();
    let mut zm: Vec<f64> = raw.iter().map(|q| q[1].rem_euclid(pitch)).collect();
    zm.sort_by(f64::total_cmp);
    let (Some(&first), Some(&last)) = (zm.first(), zm.last()) else {
        return Vec::new();
    };
    let mut gap = (first + pitch - last, first);
    for w in zm.windows(2) {
        if w[1] - w[0] > gap.0 {
            gap = (w[1] - w[0], w[1]);
        }
    }
    let zref = gap.1 - gap.0 / 2.0;
    let wrap = |z: f64| zref + (z - zref).rem_euclid(pitch);
    let pts: Vec<[f64; 2]> = raw.iter().map(|q| [q[0], wrap(q[1])]).collect();
    // nodes: welded within tol through a grid of tol-wide cells
    let cell = |p: [f64; 2]| {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a cell index: the cast saturates (and a NaN is 0)"
        )]
        let c = |x: f64| (x / tol).floor() as i64;
        (c(p[0]), c(p[1]))
    };
    let mut grid: std::collections::HashMap<(i64, i64), Vec<usize>> =
        std::collections::HashMap::new();
    let mut reps: Vec<[f64; 2]> = Vec::new();
    let mut node_of = vec![0usize; pts.len()];
    for (i, &q) in pts.iter().enumerate() {
        let (cx, cy) = cell(q);
        let mut found = None;
        'look: for dx in -1..=1 {
            for dy in -1..=1 {
                for &k in grid
                    .get(&(cx.saturating_add(dx), cy.saturating_add(dy)))
                    .into_iter()
                    .flatten()
                {
                    if (reps[k][0] - q[0]).hypot(reps[k][1] - q[1]) <= tol {
                        found = Some(k);
                        break 'look;
                    }
                }
            }
        }
        node_of[i] = found.unwrap_or_else(|| {
            reps.push(q);
            grid.entry((cx, cy)).or_default().push(reps.len() - 1);
            reps.len() - 1
        });
    }
    let node = |v: u32| vs.binary_search(&v).ok().map(|i| node_of[i]);
    // segments: a facet whose corners are two nodes
    let mut pairs: Vec<(usize, usize, u32)> = Vec::new();
    for &f in facets {
        let mut ns: Vec<usize> = m.f[f as usize].iter().filter_map(|&v| node(v)).collect();
        ns.sort_unstable();
        ns.dedup();
        if let [a, b] = ns[..] {
            pairs.push((a, b, f));
        }
    }
    pairs.sort_unstable();
    let mut segs: Vec<((usize, usize), Vec<u32>)> = Vec::new();
    for (a, b, f) in pairs {
        match segs.last_mut() {
            Some(sg) if sg.0 == (a, b) => sg.1.push(f),
            _ => segs.push(((a, b), vec![f])),
        }
    }
    // chains through the nodes of two segments
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); reps.len()];
    for (k, sg) in segs.iter().enumerate() {
        adj[sg.0.0].push(k);
        adj[sg.0.1].push(k);
    }
    let mut used = vec![false; segs.len()];
    let mut chains: Vec<Chain> = Vec::new();
    let walk = |from: usize, first: usize, used: &mut Vec<bool>| -> Chain {
        let mut ns = vec![from];
        let mut ss = Vec::new();
        let (mut at, mut k) = (from, first);
        loop {
            used[k] = true;
            ss.push(k);
            let (a, b) = segs[k].0;
            at = if a == at { b } else { a };
            if at == from {
                return Chain {
                    nodes: ns,
                    segs: ss,
                    closed: true,
                };
            }
            ns.push(at);
            if adj[at].len() != 2 {
                break;
            }
            match adj[at].iter().find(|&&q| !used[q]) {
                Some(&q) => k = q,
                None => break,
            }
        }
        Chain {
            nodes: ns,
            segs: ss,
            closed: false,
        }
    };
    let ends: Vec<(usize, usize)> = adj
        .iter()
        .enumerate()
        .filter(|(_, a)| a.len() != 2)
        .flat_map(|(n, a)| a.iter().map(move |&k| (n, k)))
        .collect();
    for (n, k) in ends {
        if !used[k] {
            chains.push(walk(n, k, &mut used));
        }
    }
    for k in 0..segs.len() {
        if !used[k] {
            chains.push(walk(segs[k].0.0, k, &mut used));
        }
    }
    let mut out = Vec::new();
    for ch in &chains {
        for arc in arcs(ch, &reps, tol, HELIX_CHORD_TURN) {
            let k_segs = ch.segs.len();
            let seg_ids: Vec<usize> = (0..arc.len)
                .map(|q| ch.segs[(arc.start + q) % k_segs])
                .collect();
            let node_ids: Vec<usize> = (0..=arc.len)
                .map(|q| ch.nodes[(arc.start + q) % ch.nodes.len()])
                .collect();
            if arc.len < MIN_ARC_CHORDS {
                continue;
            }
            let mut fs: Vec<u32> = seg_ids
                .iter()
                .flat_map(|&k| segs[k].1.iter().copied())
                .collect();
            fs.sort_unstable();
            fs.dedup();
            let (c, rho) = (arc.centre, arc.radius);
            // a groove: its facets' section normals point at the centre
            let mut toward = 0.0;
            for &f in &fs {
                let t = m.f[f as usize];
                let x = scale(1.0 / 3.0, add(add(m.vtx(t[0]), m.vtx(t[1])), m.vtx(t[2])));
                let q = s.section(x, e1, e2);
                let q = [q[0], wrap(q[1])];
                let er = unit(radial(sub(x, s.point), s.axis));
                let n = m.n[f as usize];
                toward += m.a2[f as usize]
                    * (dot(n, er) * (q[0] - c[0]) + dot(n, s.axis) * (q[1] - c[1]));
            }
            if toward.is_nan() || toward >= 0.0 || c[0].is_nan() || rho.is_nan() || c[0] <= rho {
                continue;
            }
            // straddling the inward radial: each node's angle from it
            let gam: Vec<f64> = node_ids
                .iter()
                .map(|&n| {
                    let b = (reps[n][1] - c[1]).atan2(reps[n][0] - c[0]);
                    (b - PI + PI).rem_euclid(TAU) - PI
                })
                .collect();
            let lo = gam.iter().copied().fold(f64::INFINITY, f64::min);
            let hi = gam.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            if !(lo < 0.0 && hi > 0.0) {
                continue;
            }
            let extent = (-lo).min(hi);
            // the centre line's axial range over the arc's vertices
            let fv = m.vertices_of(&fs);
            let mut z0 = f64::INFINITY;
            let mut z1 = f64::NEG_INFINITY;
            for &v in &fv {
                let x = m.vtx(v);
                let q = s.section(x, e1, e2);
                let t = dot(sub(x, s.point), s.axis);
                let zc = t - (wrap(q[1]) - c[1]);
                z0 = z0.min(zc);
                z1 = z1.max(zc);
            }
            if z0.is_nan() || z1.is_nan() || z1 <= z0 {
                continue;
            }
            let phase = ((z0 - c[1]) / s.k).rem_euclid(TAU);
            // a phase within the vertex tolerance's angle of a whole turn is
            // the turn's start (AK.6's verifier's minor note 3: a coil swept
            // from 0 printed 2 pi - 5e-11): turning the centre line by
            // delta moves it |k| delta along the axis, so a snap of delta
            // with |k| delta <= tol moves it within the vertices' rounding
            // (the residual below is the snapped line's)
            let phase = if phase.min(TAU - phase) * s.k.abs() <= tol {
                0.0
            } else {
                phase
            };
            // its sagitta: the section's chords, and the rings' chords
            let mut sag: f64 = 0.0;
            for w in node_ids.windows(2) {
                let (a, b) = (reps[w[0]], reps[w[1]]);
                let chord = (a[0] - b[0]).hypot(a[1] - b[1]);
                let db = 2.0 * (chord / (2.0 * rho)).min(1.0).asin();
                sag = sag.max(rho * (1.0 - (db / 2.0).cos()));
            }
            for &f in &fs {
                let t = m.f[f as usize];
                for q in 0..3 {
                    let (u, v) = (t[q], t[(q + 1) % 3]);
                    if node(u).is_some() && node(u) == node(v) {
                        let (du, dv) = (
                            radial(sub(m.vtx(u), s.point), s.axis),
                            radial(sub(m.vtx(v), s.point), s.axis),
                        );
                        let phi = norm(cross(du, dv)).atan2(dot(du, dv));
                        sag = sag.max(norm(du).max(norm(dv)) * (1.0 - (phi / 2.0).cos()));
                    }
                }
            }
            let line = HelixLine {
                point: add(s.point, scale(z0, s.axis)),
                axis: s.axis,
                e1,
                radius: c[0],
                k: s.k,
                phase,
                z: (0.0, z1 - z0),
            };
            let residual = fv
                .iter()
                .map(|&v| (line.distance(m.vtx(v), false) - rho).abs())
                .fold(0.0, f64::max);
            if !residual.is_finite() {
                continue;
            }
            out.push((
                fs,
                Helix {
                    point: line.point,
                    axis: s.axis,
                    reference: e1,
                    radius: c[0],
                    groove_radius: rho,
                    pitch,
                    hand: s.k.signum(),
                    phase,
                    extent,
                    length: z1 - z0,
                    residual,
                    sag,
                },
            ));
        }
    }
    out
}

/// A helix's centre line (the scene format's `helix` guide's): about
/// `axis` (unit) through `point`, of `radius`, advancing `k` a radian (the
/// hand its sign), at `phase` from `e1` (toward `axis x e1`) where it is
/// `z.0` along the axis, from `z.0` to `z.1`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HelixLine {
    /// A point of the axis (z 0).
    pub point: V3,
    /// The unit axis.
    pub axis: V3,
    /// Where angles are measured from (unit, across the axis).
    pub e1: V3,
    /// The centre line's radius.
    pub radius: f64,
    /// The advance a radian, `hand pitch / (2 pi)` (not 0).
    pub k: f64,
    /// The angle at `z.0`.
    pub phase: f64,
    /// The axial range.
    pub z: (f64, f64),
}

impl HelixLine {
    /// The centre line at the angle `th` (rad, unwrapped from `phase` at
    /// `z.0`).
    fn at(&self, th: f64) -> (V3, V3, V3) {
        let e2 = cross(self.axis, self.e1);
        let er = add(scale(th.cos(), self.e1), scale(th.sin(), e2));
        let et = add(scale(-th.sin(), self.e1), scale(th.cos(), e2));
        let z = self.z.0 + self.k * (th - self.phase);
        let c = add(add(self.point, scale(z, self.axis)), scale(self.radius, er));
        let d1 = add(scale(self.k, self.axis), scale(self.radius, et));
        let d2 = scale(-self.radius, er);
        (c, d1, d2)
    }

    /// The distance from `x` to the centre line (m), its axial range
    /// clamped when `clamp` (else the whole helix): Newton on the angle from
    /// `x`'s own on the turn nearest it along the axis and its two
    /// neighbours (and, clamped, the range's ends and its first and last
    /// turns), the least.  NaN for a line that is not one (`k` 0 or not finite).
    #[must_use]
    pub fn distance(&self, x: V3, clamp: bool) -> f64 {
        if !(self.k.is_finite() && self.k != 0.0) {
            return f64::NAN;
        }
        let e2 = cross(self.axis, self.e1);
        let d = sub(x, self.point);
        let theta = dot(d, e2).atan2(dot(d, self.e1));
        let zx = dot(d, self.axis);
        // the angle on the line at x's height, then x's own angle on the
        // nearest turn
        let th_z = self.phase + (zx - self.z.0) / self.k;
        let turns = ((th_z - theta) / TAU).round();
        let (lo, hi) = {
            let a = self.phase;
            let b = self.phase + (self.z.1 - self.z.0) / self.k;
            (a.min(b), a.max(b))
        };
        // the starts: x's angle on the turn nearest it along the axis and
        // its two neighbours; clamped, also on the first and last turns
        // within the range and the range's ends (x past an end is nearest
        // either an end or the turn beside it)
        let mut starts: Vec<f64> = [-1.0, 0.0, 1.0]
            .iter()
            .map(|j| theta + (turns + j) * TAU)
            .collect();
        if clamp {
            starts.extend([
                lo,
                hi,
                theta + ((lo - theta) / TAU).ceil() * TAU,
                theta + ((hi - theta) / TAU).floor() * TAU,
            ]);
        }
        let mut best = f64::INFINITY;
        for start in starts {
            let mut th = start;
            if clamp {
                th = th.clamp(lo, hi);
            }
            for _ in 0..16 {
                let (c, d1, d2) = self.at(th);
                let r = sub(x, c);
                let g = -dot(r, d1);
                let h = dot(d1, d1) - dot(r, d2);
                if h.is_nan() || h <= 0.0 {
                    break;
                }
                let next = th - g / h;
                let next = if clamp { next.clamp(lo, hi) } else { next };
                let done = (next - th).abs() <= 1e-15 * (1.0 + th.abs());
                th = next;
                if done {
                    break;
                }
            }
            best = best.min(norm(sub(x, self.at(th).0)));
        }
        best
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A helix's distance by Newton against the least over a dense sweep
    /// of its centre line: points about it at several angles and offsets,
    /// a left hand and a turned axis, whole and clamped.
    #[test]
    fn a_points_distance_to_a_helix_is_the_least_over_its_centre_line() {
        let axis = unit([0.3, -0.2, 0.9]);
        let e1 = default_ref(axis);
        let line = HelixLine {
            point: [0.01, -0.02, 0.005],
            axis,
            e1,
            radius: 0.012,
            k: -0.003 / TAU,
            phase: 0.7,
            z: (0.0, 0.009),
        };
        let e2 = cross(axis, e1);
        let mut worst: f64 = 0.0;
        for i in 0..40 {
            let f = f64::from(i);
            // a point within a groove's reach of the line, and some far
            // off past its ends
            let th = 0.7 + 0.37 * f;
            let z = -0.002 + 0.00031 * f;
            let r = 0.012 + 0.0004 * (f * 1.3).sin();
            let x = add(
                add(line.point, scale(z, axis)),
                scale(r, add(scale(th.cos(), e1), scale(th.sin(), e2))),
            );
            for clamp in [false, true] {
                // the brute force: the line sampled every 2e-5 rad
                let (lo, hi) = if clamp {
                    (0.7 + 0.009 / line.k, 0.7)
                } else {
                    // the points' heights, -2 to 10 mm, are angles -20.3
                    // to 4.9 rad on the line: its turns beside them
                    (-27.0, 11.0)
                };
                let (lo, hi) = (lo.min(hi), lo.max(hi));
                // (both ends sampled: a clamped least is often an end)
                let mut best = norm(sub(x, line.at(hi).0));
                let mut t = lo;
                while t <= hi {
                    best = best.min(norm(sub(x, line.at(t).0)));
                    t += 2e-5;
                }
                let d = line.distance(x, clamp);
                // the sweep's step, an arc s = |c'| 2e-5 long, leaves the
                // nearest sample at most (1 + d kappa) (s / 2)^2 / (2 d)
                // above the least (kappa the line's curvature, R / (R^2 +
                // k^2): d kappa is under 1 for these points), and Newton
                // lands on it to rounding
                let s = line.radius.hypot(line.k) * 2e-5;
                let slack = (s / 2.0).powi(2) / d + 1e-15;
                assert!(d <= best + 1e-15, "{x:?} clamp {clamp}: {d} over {best}");
                assert!(
                    best - d <= slack,
                    "{x:?} clamp {clamp}: {d} under {best} by more than {slack}"
                );
                worst = worst.max(best - d);
            }
        }
        println!("Newton under the sweep's least by at most {worst:e} m");
    }
}
