//! The Hausdorff distance between two triangle meshes, measured: how a
//! decimated level of detail is judged against the mesh as written
//! (since 0.2.0 its Hausdorff distance to the full mesh is to be no worse
//! than that of VTK's decimation, which the first engine's server used).
//!
//! Each direction is the largest distance from a point of one surface to
//! the other surface.  The points are a lattice on every face of the first
//! (corners, edge points and interior, finer on larger faces: about
//! `samples` in all, at least the six corner and mid-edge points of every
//! face); the distance is exact to the second surface (the closest point on
//! each candidate triangle, `involve_geom::mesh::closest_on_triangle`,
//! through a bounding-volume hierarchy).  The same sampling measures
//! VTK's result and this one's, so the comparison is fair even
//! where the sampling misses a maximum.  Measurement only: the server never
//! calls this.

use involve_geom::mesh::closest_on_triangle;

type V = [f64; 3];

struct Node {
    lo: V,
    hi: V,
    /// leaf: first index into `order`; inner: the left child
    a: u32,
    /// leaf: the count; inner: 0
    n: u32,
    /// inner: the right child
    b: u32,
}

/// A triangle mesh with a box tree, for the closest point.
pub struct Surface {
    tri: Vec<[V; 3]>,
    nodes: Vec<Node>,
    order: Vec<u32>,
}

fn f64v(p: &[f32; 3]) -> V {
    [f64::from(p[0]), f64::from(p[1]), f64::from(p[2])]
}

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

impl Surface {
    /// The surface of a mesh.
    #[must_use]
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a mesh's face, vertex and node indices fit u32 below the reader's size cap (1.0.0; 4 G faces is 200 GB of STL)"
    )]
    pub fn new(verts: &[[f32; 3]], faces: &[[u32; 3]]) -> Surface {
        let tri: Vec<[V; 3]> = faces
            .iter()
            .map(|f| {
                [
                    f64v(&verts[f[0] as usize]),
                    f64v(&verts[f[1] as usize]),
                    f64v(&verts[f[2] as usize]),
                ]
            })
            .collect();
        let mut s = Surface {
            tri,
            nodes: Vec::new(),
            order: (0..faces.len() as u32).collect(),
        };
        if !s.tri.is_empty() {
            let n = s.order.len();
            s.build(0, n);
        }
        s
    }

    fn bounds(&self, lo_i: usize, hi_i: usize) -> (V, V) {
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        for &f in &self.order[lo_i..hi_i] {
            for p in &self.tri[f as usize] {
                for k in 0..3 {
                    lo[k] = lo[k].min(p[k]);
                    hi[k] = hi[k].max(p[k]);
                }
            }
        }
        (lo, hi)
    }

    #[expect(
        clippy::cast_possible_truncation,
        reason = "a mesh's face, vertex and node indices fit u32 below the reader's size cap (1.0.0; 4 G faces is 200 GB of STL)"
    )]
    fn build(&mut self, lo_i: usize, hi_i: usize) -> u32 {
        let (lo, hi) = self.bounds(lo_i, hi_i);
        let id = self.nodes.len() as u32;
        self.nodes.push(Node {
            lo,
            hi,
            a: lo_i as u32,
            n: (hi_i - lo_i) as u32,
            b: 0,
        });
        if hi_i - lo_i <= 4 {
            return id;
        }
        let ext = [hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]];
        let ax = if ext[0] >= ext[1] && ext[0] >= ext[2] {
            0
        } else if ext[1] >= ext[2] {
            1
        } else {
            2
        };
        let tri = &self.tri;
        let c = |f: u32| {
            let t = &tri[f as usize];
            t[0][ax] + t[1][ax] + t[2][ax]
        };
        let mid = usize::midpoint(lo_i, hi_i);
        self.order[lo_i..hi_i].select_nth_unstable_by(mid - lo_i, |&x, &y| c(x).total_cmp(&c(y)));
        let a = self.build(lo_i, mid);
        let b = self.build(mid, hi_i);
        let nd = &mut self.nodes[id as usize];
        nd.a = a;
        nd.b = b;
        nd.n = 0;
        id
    }

    /// The distance from `p` to the surface.
    #[must_use]
    #[expect(
        clippy::many_single_char_names,
        reason = "the symbols of the method it implements (points, vectors, indices as its formulas name them)"
    )]
    pub fn distance(&self, p: V) -> f64 {
        if self.nodes.is_empty() {
            return f64::INFINITY;
        }
        let mut best = f64::INFINITY;
        // a fixed stack: the tree's depth is under 64 for any mesh that
        // fits in memory (median splits halve it)
        let mut stack = [0u32; 128];
        let mut top = 1usize;
        while top > 0 {
            top -= 1;
            let i = stack[top];
            let nd = &self.nodes[i as usize];
            if box_dist2(p, nd.lo, nd.hi) >= best {
                continue;
            }
            if nd.n > 0 {
                for &f in &self.order[nd.a as usize..(nd.a + nd.n) as usize] {
                    let t = &self.tri[f as usize];
                    let (q, _) = closest_on_triangle(p, t[0], t[1], t[2]);
                    let d = (q[0] - p[0]).powi(2) + (q[1] - p[1]).powi(2) + (q[2] - p[2]).powi(2);
                    if d < best {
                        best = d;
                    }
                }
            } else {
                let (l, r) = (nd.a, nd.b);
                let dl = box_dist2(p, self.nodes[l as usize].lo, self.nodes[l as usize].hi);
                let dr = box_dist2(p, self.nodes[r as usize].lo, self.nodes[r as usize].hi);
                // the nearer child is searched first (pushed last)
                let (first, second) = if dl < dr { (l, r) } else { (r, l) };
                stack[top] = second;
                stack[top + 1] = first;
                top += 2;
            }
        }
        best.sqrt()
    }
}

impl Surface {
    /// Whether the surface comes within `r` of `p` (a search that stops at
    /// the first face found so near: the decimation's error bound asks
    /// only this).
    #[must_use]
    pub fn within(&self, p: V, r: f64) -> bool {
        if self.nodes.is_empty() {
            return false;
        }
        let r2 = r * r;
        let mut stack = [0u32; 128];
        let mut top = 1usize;
        while top > 0 {
            top -= 1;
            let nd = &self.nodes[stack[top] as usize];
            if box_dist2(p, nd.lo, nd.hi) > r2 {
                continue;
            }
            if nd.n > 0 {
                for &f in &self.order[nd.a as usize..(nd.a + nd.n) as usize] {
                    let t = &self.tri[f as usize];
                    let (q, _) = closest_on_triangle(p, t[0], t[1], t[2]);
                    if (q[0] - p[0]).powi(2) + (q[1] - p[1]).powi(2) + (q[2] - p[2]).powi(2) <= r2 {
                        return true;
                    }
                }
            } else {
                // the nearer child first (pushed last)
                let (l, r) = (nd.a, nd.b);
                let dl = box_dist2(p, self.nodes[l as usize].lo, self.nodes[l as usize].hi);
                let dr = box_dist2(p, self.nodes[r as usize].lo, self.nodes[r as usize].hi);
                let (first, second) = if dl < dr { (l, r) } else { (r, l) };
                stack[top] = second;
                stack[top + 1] = first;
                top += 2;
            }
        }
        false
    }
}

/// The sample points on a mesh's faces (see the module docs).
#[must_use]
#[expect(
    clippy::cast_sign_loss,
    reason = "sample counts from a ceil of a share of a few thousand: exact both ways"
)]
#[expect(
    clippy::cast_precision_loss,
    reason = "sample counts from a ceil of a share of a few thousand: exact both ways"
)]
#[expect(
    clippy::cast_possible_truncation,
    reason = "sample counts from a ceil of a share of a few thousand: exact both ways"
)]
pub fn samples(verts: &[[f32; 3]], faces: &[[u32; 3]], samples: usize) -> Vec<V> {
    let tri: Vec<[V; 3]> = faces
        .iter()
        .map(|f| {
            [
                f64v(&verts[f[0] as usize]),
                f64v(&verts[f[1] as usize]),
                f64v(&verts[f[2] as usize]),
            ]
        })
        .collect();
    let area = |t: &[V; 3]| {
        let u = [t[1][0] - t[0][0], t[1][1] - t[0][1], t[1][2] - t[0][2]];
        let v = [t[2][0] - t[0][0], t[2][1] - t[0][1], t[2][2] - t[0][2]];
        let c = [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ];
        0.5 * (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]).sqrt()
    };
    let total: f64 = tri.iter().map(area).sum();
    let mut out = Vec::new();
    for t in &tri {
        let k = if total > 0.0 {
            (area(t) / total * samples as f64).ceil() as usize
        } else {
            1
        };
        // lattice resolution r: (r + 1)(r + 2) / 2 points, at least 2
        let mut r = 2usize;
        while (r + 1) * (r + 2) / 2 < k {
            r += 1;
        }
        for i in 0..=r {
            for j in 0..=(r - i) {
                let (s, u) = (i as f64 / r as f64, j as f64 / r as f64);
                out.push([
                    t[0][0] + s * (t[1][0] - t[0][0]) + u * (t[2][0] - t[0][0]),
                    t[0][1] + s * (t[1][1] - t[0][1]) + u * (t[2][1] - t[0][1]),
                    t[0][2] + s * (t[1][2] - t[0][2]) + u * (t[2][2] - t[0][2]),
                ]);
            }
        }
    }
    out
}

/// The largest distance from the points to the surface, over `threads`
/// threads.
#[must_use]
pub fn max_distance(points: &[V], to: &Surface, threads: usize) -> f64 {
    let threads = threads.max(1);
    let chunk = points.len().div_ceil(threads).max(1);
    std::thread::scope(|sc| {
        let hs: Vec<_> = points
            .chunks(chunk)
            .map(|c| sc.spawn(move || c.iter().map(|&p| to.distance(p)).fold(0.0f64, f64::max)))
            .collect();
        hs.into_iter()
            // a measuring thread that panicked passes its panic on, as an
            // unjoined scoped thread would
            .map(|h| h.join().unwrap_or_else(|p| std::panic::resume_unwind(p)))
            .fold(0.0f64, f64::max)
    })
}

/// The two one-sided distances (from `a` to `b`, from `b` to `a`); the
/// Hausdorff distance is their larger.
#[must_use]
pub fn hausdorff(
    a: (&[[f32; 3]], &[[u32; 3]]),
    b: (&[[f32; 3]], &[[u32; 3]]),
    samples_per_side: usize,
    threads: usize,
) -> (f64, f64) {
    let sa = Surface::new(a.0, a.1);
    let sb = Surface::new(b.0, b.1);
    let pa = samples(a.0, a.1, samples_per_side);
    let pb = samples(b.0, b.1, samples_per_side);
    (
        max_distance(&pa, &sb, threads),
        max_distance(&pb, &sa, threads),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distances_of_a_shifted_square() {
        let v = [
            [0.0f32, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
        ];
        let f = [[0u32, 1, 2], [0, 2, 3]];
        let w: Vec<[f32; 3]> = v.iter().map(|p| [p[0], p[1], 0.25]).collect();
        let (ab, ba) = hausdorff((&v, &f), (&w, &f), 1000, 2);
        assert!((ab - 0.25).abs() < 1e-7 && (ba - 0.25).abs() < 1e-7);
        // a point beyond a corner
        let s = Surface::new(&v, &f);
        assert!((s.distance([2.0, 2.0, 0.0]) - 2f64.sqrt()).abs() < 1e-12);
    }
}
