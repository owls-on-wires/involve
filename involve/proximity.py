"""Exact point-to-mesh and segment-to-mesh queries on the CPU, in float64,
with numpy and scipy only (rung P.2: the tools that check and lay routes
before a run - check.path_invalid, lay.taut - must run where there is no
GPU, e.g. in a design project's unit tests).

The solver's own queries are Warp BVH queries on the GPU (mesh_query_point
in float32 to find the face, then face_distance in float64).  These answer
the same question - the closest point of a watertight mesh, and which side
of it a point is on - without Warp:

- candidates: every face whose bounding sphere comes within the query's
  reach of the point.  Faces are split into SMALL ones (bounding radius up
  to a few times the median), found through a k-d tree of their centres
  with the reach widened by the largest small radius, and BIG ones (a drum's
  end fans, a plate's faces), tested against every point by their bounding
  boxes.  So no face that could be within reach is missed, however the
  mesh is cut.
- the closest point on each candidate triangle (Ericson's regions), which
  also says which feature it is on: a vertex, an edge or the face.
- the side: the sign of (p - closest point) against that feature's
  angle-weighted pseudo-normal (Baerentzen & Aanaes 2005, as
  solver.pseudo_normals), the inside / outside test that holds at the edges
  and corners of a watertight mesh, where one face's normal does not.

A point with no face within reach is reported at distance inf; whether it
is inside the mesh is then a separate question (`contains`, by ray parity).
"""

import numpy as np
from scipy.spatial import cKDTree


def _face_normals(V, F):
    n = np.cross(V[F[:, 1]] - V[F[:, 0]], V[F[:, 2]] - V[F[:, 0]])
    return n / np.maximum(np.linalg.norm(n, axis=1), 1e-300)[:, None]


def pseudo_normals(V, F):
    """Each face's seven feature normals [F, 7, 3]: its vertices a b c and
    edges ab ac bc (angle-weighted pseudo-normals, as solver.pseudo_normals
    orders them), then the face's own normal."""
    fn = _face_normals(V, F)
    A, B, C = V[F[:, 0]], V[F[:, 1]], V[F[:, 2]]

    def angle(p, q, r):                   # the angle at p of triangle p q r
        u, v = q - p, r - p
        c = np.einsum("ij,ij->i", u, v) / np.maximum(np.linalg.norm(u, axis=1) * np.linalg.norm(v, axis=1), 1e-300)
        return np.arccos(np.clip(c, -1.0, 1.0))
    ang = np.stack([angle(A, B, C), angle(B, C, A), angle(C, A, B)], axis=1)
    vn = np.zeros_like(V)
    for k in range(3):
        np.add.at(vn, F[:, k], fn * ang[:, k:k + 1])
    E = np.concatenate([F[:, [0, 1]], F[:, [0, 2]], F[:, [1, 2]]])          # [3F, 2]: ab, ac, bc
    key = np.sort(E, axis=1)
    _, inv = np.unique(key, axis=0, return_inverse=True)
    inv = inv.reshape(-1)
    en = np.zeros((inv.max() + 1, 3))
    np.add.at(en, inv, np.concatenate([fn, fn, fn]))
    nf = len(F)
    out = np.empty((nf, 7, 3))
    for k in range(3):
        out[:, k] = vn[F[:, k]]
        out[:, 3 + k] = en[inv[k * nf:(k + 1) * nf]]
    out[:, 6] = fn
    return out / np.maximum(np.linalg.norm(out, axis=2), 1e-300)[:, :, None]


def closest_on_triangles(P, A, B, C):
    """Closest points on triangles (A, B, C) to points P, row by row
    (Ericson, Real-Time Collision Detection 5.1.5).  Returns (points,
    feature) with feature 0 1 2 the vertices a b c, 3 4 5 the edges ab ac
    bc, 6 the face - the pseudo-normal index of pseudo_normals."""
    ab, ac, ap = B - A, C - A, P - A
    d1 = np.einsum("ij,ij->i", ab, ap)
    d2 = np.einsum("ij,ij->i", ac, ap)
    bp = P - B
    d3 = np.einsum("ij,ij->i", ab, bp)
    d4 = np.einsum("ij,ij->i", ac, bp)
    cp = P - C
    d5 = np.einsum("ij,ij->i", ab, cp)
    d6 = np.einsum("ij,ij->i", ac, cp)
    va = d3 * d6 - d5 * d4
    vb = d5 * d2 - d1 * d6
    vc = d1 * d4 - d3 * d2
    n = len(P)
    out = np.empty((n, 3))
    feat = np.full(n, -1, np.int64)
    done = np.zeros(n, bool)

    def put(mask, pts, f):
        m = mask & ~done
        out[m] = pts[m] if pts.ndim == 2 else pts
        feat[m] = f
        done[m] = True
    put((d1 <= 0) & (d2 <= 0), A, 0)
    put((d3 >= 0) & (d4 <= d3), B, 1)
    with np.errstate(divide="ignore", invalid="ignore"):
        t = d1 / (d1 - d3)
        put((vc <= 0) & (d1 >= 0) & (d3 <= 0), A + t[:, None] * ab, 3)
        put((d6 >= 0) & (d5 <= d6), C, 2)
        t = d2 / (d2 - d6)
        put((vb <= 0) & (d2 >= 0) & (d6 <= 0), A + t[:, None] * ac, 4)
        t = (d4 - d3) / ((d4 - d3) + (d5 - d6))
        put((va <= 0) & ((d4 - d3) >= 0) & ((d5 - d6) >= 0), B + t[:, None] * (C - B), 5)
        den = 1.0 / (va + vb + vc)
        v, w = vb * den, vc * den
        put(np.ones(n, bool), A + v[:, None] * ab + w[:, None] * ac, 6)
    return out, feat


class MeshQuery:
    """A watertight triangle mesh, in the frame its vertices are given in
    (world, once the caller has posed it), ready for exact queries."""

    def __init__(self, vertices, faces, name=None):
        self.name = name
        self.V = np.asarray(vertices, float)
        self.F = np.asarray(faces, np.int64)
        # outward winding (every sign here is read against it): a watertight
        # mesh wound inside out has a negative signed volume
        a, b, c = self.V[self.F[:, 0]], self.V[self.F[:, 1]], self.V[self.F[:, 2]]
        if np.einsum("ij,ij->i", a, np.cross(b, c)).sum() < 0.0:
            self.F = self.F[:, ::-1].copy()
        self.pn = pseudo_normals(self.V, self.F)
        T = self.V[self.F]                                   # [F, 3, 3]
        self.T = T
        self.lo, self.hi = T.min(axis=1), T.max(axis=1)
        self.centre = 0.5 * (self.lo + self.hi)
        self.rad = np.linalg.norm(self.hi - self.lo, axis=1) / 2   # the box's bounding sphere
        med = float(np.median(self.rad))
        small = self.rad <= 4.0 * med
        self.small = np.nonzero(small)[0]
        self.big = np.nonzero(~small)[0]
        self.r_small = float(self.rad[self.small].max()) if len(self.small) else 0.0
        self.tree = cKDTree(self.centre[self.small]) if len(self.small) else None
        self.bbox = (self.V.min(axis=0), self.V.max(axis=0))

    @classmethod
    def from_trimesh(cls, tm, position=None, quaternion=None, name=None):
        """The mesh `tm` (its own frame) posed at position, quaternion (x y
        z w): world vertices = position + R vertices, as a scene places a
        body."""
        V = np.asarray(tm.vertices, float)
        if quaternion is not None:
            V = rotate_rows(quaternion, V)
        if position is not None:
            V = V + np.asarray(position, float)
        return cls(V, np.asarray(tm.faces, np.int64), name=name)

    # -- candidates -----------------------------------------------------------
    def candidates(self, P, reach):
        """(point index, face index) pairs, every face whose bounding sphere
        comes within `reach` of a point (reach per point or one for all)."""
        P = np.asarray(P, float)
        reach = np.broadcast_to(np.asarray(reach, float), (len(P),))
        pi, fi = [], []
        if self.tree is not None and len(P):
            lists = self.tree.query_ball_point(P, reach + self.r_small)
            for i, lst in enumerate(lists):
                if lst:
                    pi.append(np.full(len(lst), i, np.int64))
                    fi.append(self.small[np.asarray(lst, np.int64)])
        if len(self.big) and len(P):
            lo, hi = self.lo[self.big], self.hi[self.big]
            for c0 in range(0, len(P), 256):
                Pc, rc = P[c0:c0 + 256], reach[c0:c0 + 256]
                ok = np.all((Pc[:, None, :] >= lo[None] - rc[:, None, None]) &
                            (Pc[:, None, :] <= hi[None] + rc[:, None, None]), axis=2)
                a, b = np.nonzero(ok)
                pi.append(a + c0)
                fi.append(self.big[b])
        if not pi:
            return np.zeros(0, np.int64), np.zeros(0, np.int64)
        pi, fi = np.concatenate(pi), np.concatenate(fi)
        o = np.lexsort((fi, pi))
        return pi[o], fi[o]

    def closest_pairs(self, P, pi, fi):
        """For each pair, the closest point of face fi to point P[pi], its
        distance and its signed distance (+ outside)."""
        T = self.T[fi]
        c, feat = closest_on_triangles(P[pi], T[:, 0], T[:, 1], T[:, 2])
        dv = P[pi] - c
        d = np.linalg.norm(dv, axis=1)
        nrm = self.pn[fi, feat]
        side = np.where(np.einsum("ij,ij->i", dv, nrm) >= 0.0, 1.0, -1.0)
        return c, d, side, nrm

    def query(self, P, reach, pairs=None):
        """For each point: (signed distance, closest point, the outward unit
        direction there - from the closest point toward a point outside, or
        away from a point inside - and the face).  Points with no face
        within `reach` get distance +inf and face -1.  `pairs` (pi, fi)
        reuses a candidate list (lay.taut's cache)."""
        P = np.asarray(P, float)
        n = len(P)
        sd = np.full(n, np.inf)
        cp = np.full((n, 3), np.nan)
        u = np.full((n, 3), np.nan)
        face = np.full(n, -1, np.int64)
        pi, fi = self.candidates(P, reach) if pairs is None else pairs
        if len(pi) == 0:
            return sd, cp, u, face
        c, d, side, nrm = self.closest_pairs(P, pi, fi)
        # per point, the pair of least distance (pairs sorted by point)
        o = np.lexsort((d, pi))
        pi_o = pi[o]
        first = np.r_[True, pi_o[1:] != pi_o[:-1]]
        k = o[first]
        i = pi[k]
        sd[i] = d[k] * side[k]
        cp[i] = c[k]
        face[i] = fi[k]
        dv = P[i] - c[k]
        dn = np.linalg.norm(dv, axis=1)
        # outward: along p - c for a point outside, against it for one
        # inside, the feature's pseudo-normal for a point on the surface
        ok = dn > 1e-15
        uu = np.where(ok[:, None], dv / np.where(ok, dn, 1.0)[:, None] * side[k][:, None], nrm[k])
        u[i] = uu
        return sd, cp, u, face

    def signed_distance(self, P, reach):
        """Signed distance (+ outside) of each point within `reach`; points
        further than that get +inf if outside and -inf if inside
        (`contains`)."""
        sd = self.query(P, reach)[0]
        far = ~np.isfinite(sd)
        if far.any():
            sd[far] = np.where(self.contains(np.asarray(P, float)[far]), -np.inf, np.inf)
        return sd

    def contains(self, P):
        """Inside test by ray parity along +x (a slightly skewed ray, so it
        does not run along the mesh's own rows of edges): the number of
        faces the ray from the point crosses is odd inside a watertight
        mesh."""
        P = np.asarray(P, float)
        d = np.array([1.0, 1.234567e-3, 2.345678e-3])
        d /= np.linalg.norm(d)
        far = float(np.linalg.norm(self.bbox[1] - self.bbox[0])) * 2 + 1.0
        Q = P + d * far
        hits = self.segment_hits(P, Q)
        cnt = np.bincount(hits[0], minlength=len(P)) if len(hits[0]) else np.zeros(len(P), np.int64)
        return cnt % 2 == 1

    # -- segments ------------------------------------------------------------
    def segment_hits(self, P0, P1, eps=1e-12):
        """Every (segment, face, t) where segment P0 -> P1 crosses a face
        (Moller-Trumbore, t in [0, 1] along the segment; a crossing exactly
        on an edge may count for both faces sharing it)."""
        P0, P1 = np.asarray(P0, float), np.asarray(P1, float)
        mid = 0.5 * (P0 + P1)
        half = 0.5 * np.linalg.norm(P1 - P0, axis=1)
        si, fi = self.candidates(mid, half)
        if len(si) == 0:
            return si, fi, np.zeros(0)
        T = self.T[fi]
        o, dirn = P0[si], (P1 - P0)[si]
        e1, e2 = T[:, 1] - T[:, 0], T[:, 2] - T[:, 0]
        h = np.cross(dirn, e2)
        a = np.einsum("ij,ij->i", e1, h)
        ok = np.abs(a) > eps * np.linalg.norm(e1, axis=1) * np.linalg.norm(e2, axis=1) * np.maximum(
            np.linalg.norm(dirn, axis=1), 1e-300)
        f = np.where(ok, 1.0 / np.where(ok, a, 1.0), 0.0)
        s = o - T[:, 0]
        uu = f * np.einsum("ij,ij->i", s, h)
        q = np.cross(s, e1)
        vv = f * np.einsum("ij,ij->i", dirn, q)
        t = f * np.einsum("ij,ij->i", e2, q)
        hit = ok & (uu >= 0.0) & (vv >= 0.0) & (uu + vv <= 1.0) & (t >= 0.0) & (t <= 1.0)
        return si[hit], fi[hit], t[hit]


def rotate_rows(q, V):
    """Rotate each row of V by the unit quaternion q = (x, y, z, w)."""
    u = np.asarray(q[:3], float)
    w = float(q[3])
    V = np.asarray(V, float)
    return V + 2.0 * np.cross(u, np.cross(u, V) + w * V)


def scene_meshes(scene):
    """{body name: MeshQuery} for every body of `scene` with a mesh, posed
    where the scene places it at t = 0 (position + R vertices)."""
    import trimesh
    out = {}
    for b in scene.bodies:
        path = scene.mesh_path(b)
        if path is None:
            continue
        tm = trimesh.load(path, force="mesh")
        out[b.name] = MeshQuery.from_trimesh(tm, b.position, b.quaternion, name=b.name)
    return out


__all__ = ["MeshQuery", "closest_on_triangles", "pseudo_normals", "rotate_rows", "scene_meshes"]
