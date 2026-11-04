"""Laying a cable's route: resampling, and relaxing a hand-laid route to a
taut cord's path clear of the bodies it bears on (rung P.2).

`resample` is the solver's own (moved here from solver.py so that the CPU
tools - check.path_invalid, a design's exporter - place particles exactly
where the solver will, without importing Warp).

`taut` generalises rung 2.4's level2.taut_lay from one grooved drum's
analytic cross-section to any set of meshes.  Why a route must be taut
(Cable.pretension, scene.py): a cord laid at a tension is in equilibrium
only along a path a taut cord would take - a straight run, a wrap, a taut
path over an edge.  On rung 2.4 a hand-laid climb out of a groove (round
the floor, over the crest's corner) straightened by 4 um in the first
substep, the run to the load lost 90 % of the tension it was laid at, and
the cord blew up within 5 ms.  The relaxed route is the shortest path
between the held points that keeps the cord's centre `radius` clear of
every mesh: in equilibrium under any uniform tension with no friction
needed.

The scheme is taut_lay's, pass for pass: each pass moves every interior
point along the gradient of the polyline's length (the sum of the unit
vectors to its neighbours, the net pull a uniformly tensioned cord puts on
it) by `step` of its shorter segment, evens the spacing along the cord
(a move along the cord changes no length; without it the points bunch
where the cord turns), then pushes every point `radius` clear of the
meshes - straight away from its closest point by what it lacks, a few
times, so a point in a V (a faceted groove's bottom) settles where it is
clear of both facets.  Coarse to fine: a string of n points relaxed point
by point needs ~n^2 passes to lose its long bends, so the cord is relaxed
at 24 points, then at twice as many each time until it has its own count,
each refinement only having its short bends left to lose.  Where the
drum's lay projected in the groove's analytic cross-section, this one
projects onto the meshes themselves (proximity.MeshQuery, exact closest
points in float64): on rung 2.4's hand-laid climb the two agree within
1 um (tests/test_tools.py), the difference being the mesh's facets (0.06
um of chord sag on the 1024-column drum).

`held` points are kept where they are (pins, fixed ends, beads on their
seats): the route is relaxed run by run between them, each run's ends
held.  A point is projected only against the faces near it - every face
within `radius` + a skin at its last rebuild, rebuilt for a point once it
has moved half the skin (a Verlet list), so the passes cost what the
faces near the cord cost, not the meshes.
"""

import numpy as np

from .proximity import MeshQuery


def resample(points, spacing):
    """Particles along a polyline, evenly spaced, the ends kept."""
    P = np.asarray(points, float)
    seg = np.linalg.norm(np.diff(P, axis=0), axis=1)
    L = seg.sum()
    n = max(1, int(round(L / spacing)))
    s = np.linspace(0.0, L, n + 1)
    cum = np.concatenate([[0.0], np.cumsum(seg)])
    out = np.empty((n + 1, 3))
    for k in range(3):
        out[:, k] = np.interp(s, cum, P[:, k])
    return out, s


class Clearance:
    """Pushes points `dist` clear of a set of meshes (MeshQuery, or
    trimesh meshes already in the frame of the points), each point moved
    straight away from its closest surface point by what it lacks, `passes`
    times at most.  Keeps a per-point list of the faces near it (see the
    module docstring)."""

    def __init__(self, meshes, dist, skin=None):
        self.meshes = [m if isinstance(m, MeshQuery) else MeshQuery(m.vertices, m.faces) for m in meshes]
        self.dist = float(dist)
        self.skin = float(skin) if skin is not None else 0.05 * self.dist
        self.anchor = None
        self.pairs = None

    def _near(self, mq, P, idx):
        """(point index, face) pairs of the faces within dist + skin of
        P[idx], indices into the full P."""
        reach = self.dist + self.skin
        pi, fi = mq.candidates(P[idx], reach)
        if len(pi):
            d = mq.closest_pairs(P[idx], pi, fi)[1]
            keep = d < reach
            pi, fi = pi[keep], fi[keep]
        return idx[pi], fi

    def _refresh(self, P):
        n = len(P)
        if self.anchor is None or len(self.anchor) != n:
            idx = np.arange(n)
            self.pairs = [self._near(mq, P, idx) for mq in self.meshes]
            self.anchor = P.copy()
            return
        moved = np.nonzero(np.linalg.norm(P - self.anchor, axis=1) > 0.5 * self.skin)[0]
        if not len(moved):
            return
        for m, mq in enumerate(self.meshes):
            pi, fi = self.pairs[m]
            keep = ~np.isin(pi, moved)
            npi, nfi = self._near(mq, P, moved)
            pi, fi = np.concatenate([pi[keep], npi]), np.concatenate([fi[keep], nfi])
            o = np.lexsort((fi, pi))
            self.pairs[m] = (pi[o], fi[o])
        self.anchor[moved] = P[moved]

    def clear(self, P, passes):
        P = np.array(P, float)
        target = self.dist * (1 - 1e-12)
        for _ in range(passes):
            self._refresh(P)
            best = np.full(len(P), np.inf)
            cp = np.zeros_like(P)
            u = np.zeros_like(P)
            for mq, pairs in zip(self.meshes, self.pairs):
                sd, c, uu, _ = mq.query(P, None, pairs=pairs)
                better = sd < best
                best[better] = sd[better]
                cp[better] = c[better]
                u[better] = uu[better]
            lack = best < target
            if not lack.any():
                break
            P[lack] = cp[lack] + u[lack] * self.dist
        return P


def taut(points, meshes, radius, held=None, iters=2000, step=0.5, coarse=24, skin=None):
    """Relax the route `points` to a taut cord's path whose centre is
    `radius` clear of every one of `meshes` (in the points' frame), the
    `held` points (indices; the two ends always) kept where they are.
    Returns an array of the same shape as `points`.  See the module
    docstring for the scheme; `iters` passes at each resolution, `step` the
    fraction of a point's shorter segment it moves a pass."""
    X = np.array(points, float)
    held = sorted(set([0, len(X) - 1] + [int(h) for h in (held or [])]))
    proj = Clearance(meshes, radius, skin)
    out = X.copy()
    for a, b in zip(held[:-1], held[1:]):
        if b - a >= 2:
            out[a:b + 1] = _taut_run(X[a:b + 1], proj, iters, step, coarse)
    return out


def _resampled(X, n):
    cum = np.r_[0.0, np.cumsum(np.linalg.norm(np.diff(X, axis=0), axis=1))]
    return np.stack([np.interp(np.linspace(0, cum[-1], n), cum, X[:, k]) for k in range(3)], axis=1)


def _taut_run(X, proj, iters, step, coarse):
    """One run between held points, its ends held (level2.taut_lay's
    coarse-to-fine loop)."""
    n_final = len(X)
    n = coarse
    X = _resampled(X, n)
    while True:
        X = _relax(X, proj, iters, step)
        if n == n_final:
            return X
        n = min(2 * n, n_final)
        X = _resampled(X, n)
        X[1:-1] = proj.clear(X[1:-1], passes=50)


def _relax(X, proj, iters, step):
    """taut's passes at one resolution (level2._relax's)."""
    X = X.copy()
    for _ in range(iters):
        d_next = X[2:] - X[1:-1]
        d_prev = X[:-2] - X[1:-1]
        l_next = np.linalg.norm(d_next, axis=1)
        l_prev = np.linalg.norm(d_prev, axis=1)
        g = d_next / l_next[:, None] + d_prev / l_prev[:, None]
        X[1:-1] += step * np.minimum(l_next, l_prev)[:, None] * g
        # even out the spacing along the cord, or the points bunch where
        # the cord turns (a move along the cord changes no length)
        cum = np.r_[0.0, np.cumsum(np.linalg.norm(np.diff(X, axis=0), axis=1))]
        want = np.linspace(0.0, cum[-1], len(X))
        for k in range(3):
            X[1:-1, k] = np.interp(want[1:-1], cum, X[:, k])
        X[1:-1] = proj.clear(X[1:-1], passes=4)
    return X
