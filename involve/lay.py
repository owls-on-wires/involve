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

`taut_particles` (rung P.6) lays the particles from a taut route, refined
at its contacts; `even_particles` (rung 4.3b) at one spacing all along,
for a cord that will slide through its contacts.

`held` points are kept where they are (pins, fixed ends, beads on their
seats): the route is relaxed run by run between them, each run's ends
held.  A point is projected only against the faces near it - every face
within `radius` + a skin at its last rebuild, rebuilt for a point once it
has moved half the skin (a Verlet list), so the passes cost what the
faces near the cord cost, not the meshes.
"""

import numpy as np

from .proximity import MeshQuery

# solver.k_lay_contacts: a particle of a pretensioned cable laid within this of
# touching a body starts in contact with it.  A laid route is resampled at
# the particle spacing and lies within (step^2 / 8 R) of the curve it was
# drawn on, and a mesh's facets stand inside the round surface they stand
# for by (facet^2 / 8 R): 0.06 - 0.12 um on rung 2.4's drum.  1 um is
# above both and far below any clearance a route is laid with off a
# surface it should not touch (a cord radius: 180 um for mk2's cord).
# (Moved here from solver.py at rung P.6, unchanged: an exporter laying
# cables reads it without importing Warp.)
LAY_TOUCH = 1e-6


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


def cable_points(cable, spacing):
    """The particles the solver lays `cable` as, and their arc positions:
    its points resampled at `spacing` (resample), or - Cable.particles
    (rung P.6) - its points themselves, the route having been laid at the
    particles already (taut_particles)."""
    if getattr(cable, "particles", False):
        P = np.asarray(cable.points, float)
        return P.copy(), np.r_[0.0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    return resample(cable.points, spacing)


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
    `coarse` None relaxes at the route's own resolution only (no coarse
    stage: for routes through thin walls, see _taut_run).  Returns an array of the same shape as `points`.  See the module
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
    # coarse None: no coarse stage (rung P.6) - relaxed at the route's own
    # resolution from the start, so no point moves more than a fraction of
    # its segment a pass and none can be pulled through a wall thinner than
    # a coarse segment (a cord laid through holes in nested tubes).
    n = n_final if coarse is None else min(coarse, n_final)
    X = _resampled(X, n)
    while True:
        X = _relax(X, proj, iters, step)
        if n == n_final:
            return X
        n = min(2 * n, n_final)
        X = _resampled(X, n)
        X[1:-1] = proj.clear(X[1:-1], passes=50)


def _relax(X, proj, iters, step, frac=None):
    """taut's passes at one resolution (level2._relax's).  `frac` (rung
    P.6): the points' arc positions, as fractions of the length, that the
    spacing is evened to (default: equal spacing)."""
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
        want = np.linspace(0.0, cum[-1], len(X)) if frac is None else frac * cum[-1]
        for k in range(3):
            X[1:-1, k] = np.interp(want[1:-1], cum, X[:, k])
        X[1:-1] = proj.clear(X[1:-1], passes=4)
    return X


# ---------------------------------------------------------------------------
# Rung P.6: placing laid points ON the surfaces they rest on, and refining a
# taut route where it wraps an edge.
# ---------------------------------------------------------------------------
def seat(points, meshes, radius, passes=50, tol=1e-9):
    """Move each point to exactly `radius` from the nearest of `meshes` -
    in or out along the direction to its closest surface point - a few
    passes, so a point in a V (a faceted groove's bottom) settles where it
    rests on both facets.  For points that are MEANT to touch (a cord wound
    in a groove, a knot bead on its seat): laid from an analytic surface,
    they sit off the meshed one by its facets' sag, and the solver starts a
    pretensioned particle as a contact only within LAY_TOUCH (1 um) of it
    (solver.k_lay_contacts), while path_invalid refuses one deeper than
    the penetration target.  Returns the moved points."""
    P = np.array(points, float)
    mqs = [m if isinstance(m, MeshQuery) else MeshQuery(m.vertices, m.faces) for m in meshes]
    reach = 4.0 * radius
    for _ in range(passes):
        best = np.full(len(P), np.inf)
        cp = np.zeros_like(P)
        u = np.zeros_like(P)
        for mq in mqs:
            sd, c, uu, _ = mq.query(P, reach)
            better = sd < best
            best[better] = sd[better]
            cp[better] = c[better]
            u[better] = uu[better]
        if not np.all(np.isfinite(best)):
            raise ValueError(f"seat: {int((~np.isfinite(best)).sum())} points are not within {reach} of any mesh")
        if np.abs(best - radius).max() < tol:
            break
        P = cp + u * radius
    return P


def refine_near(points, meshes, radius, max_seg, near, held=None, passes=50, rounds=8, bend=None):
    """Split every segment of the route `points` that has an end within
    radius + `near` of a mesh into pieces no longer than `max_seg`, and push
    the new points `radius` clear (Clearance), until no such segment is
    longer (`rounds` at most: pushing a chord's points out onto the arc
    round an edge spreads them, the middle ones most).  A taut route laid
    at a coarse spacing chords the arc it makes round an edge: its points
    are a radius clear, the segments between them dip inside by up to
    seg^2 / (8 radius) (28 um for 0.2 mm round a 0.18 mm cord's edge), and
    the solver, resampling the route at its own spacing, would put
    particles there - laid into the body.  Refined to max_seg, the route is
    the arc itself to max_seg^2 / (8 radius) (0.5 um at 27 um).  Free runs
    are left as they are.  `bend` (rung P.6, radians): only the segments
    of the route as given with an end where it turns by more than this are
    split (and their pieces after them) - an edge, not a smooth wrap: a
    coil on a drum of radius R at spacing h turns h / R a point and sags
    h^2 / 8 R, under LAY_TOUCH at mk2's drum.  Returns (points, held) with
    `held` (indices) mapped to the refined route."""
    P = np.asarray(points, float)
    mqs = [m if isinstance(m, MeshQuery) else MeshQuery(m.vertices, m.faces) for m in meshes]
    proj = Clearance(mqs, radius)
    held = list(held or [])
    sharp = np.ones(len(P) - 1, bool)
    if bend is not None:
        turn = np.zeros(len(P))
        if len(P) >= 3:
            u = np.diff(P, axis=0)
            u /= np.linalg.norm(u, axis=1)[:, None]
            turn[1:-1] = np.arccos(np.clip((u[:-1] * u[1:]).sum(1), -1.0, 1.0))
        sharp = (turn[:-1] > bend) | (turn[1:] > bend)
    for _ in range(rounds):
        best = np.full(len(P), np.inf)
        for mq in mqs:
            best = np.minimum(best, mq.query(P, radius + near)[0])
        close = best < radius + near
        seg = np.linalg.norm(np.diff(P, axis=0), axis=1)
        split = (close[:-1] | close[1:]) & (seg > max_seg * (1 + 1e-9)) & sharp
        if not split.any():
            return P, held
        out, new_idx, is_new, sh = [P[0]], [0], [False], []
        for i in range(len(P) - 1):
            a, b = P[i], P[i + 1]
            if split[i]:
                k = int(np.ceil(seg[i] / max_seg))
                for t in np.arange(1, k) / k:
                    out.append(a + t * (b - a))
                    is_new.append(True)
                    sh.append(True)
            out.append(b)
            is_new.append(False)
            sh.append(bool(sharp[i]))
            new_idx.append(len(out) - 1)
        sharp = np.array(sh)
        P = np.array(out)
        m = np.array(is_new)
        proj.anchor = None                 # the route changed: re-find each point's faces
        P[m] = _clear_subset(proj, P, m, passes)
        held = [new_idx[h] for h in held]
    raise ValueError(f"refine_near: segments over {max_seg} m left at contacts after {rounds} rounds")


def _clear_subset(proj, P, mask, passes):
    """Clearance.clear on the points of P where mask is set."""
    Q = P.copy()
    Q[mask] = proj.clear(P[mask], passes=passes)
    return Q[mask]


# ---------------------------------------------------------------------------
# Rung P.6: the lay AT the particles
# ---------------------------------------------------------------------------
def taut_particles(points, meshes, radius, spacing, fine, held=None, tol=1e-10, rounds=200, passes=20,
                   touch=1e-8, near=5e-6, bend=0.1):
    """The route `points` (a taut lay, e.g. taut()'s) laid as the solver's
    particles, in three steps.  (1) Each run between `held` points (the
    ends always) is relaxed by taut's passes at its own resolution, each
    round also putting every maximal block of free points (more than
    `radius` + `touch` from every mesh) on the straight line between the
    points either side of it, where that line keeps the cord `radius`
    clear (a taut cord's free run IS that line; the passes alone need ~n^2
    of them to straighten a run of n points, and the coarse stage taut()
    uses can pull a run through a thin wall), until no point moves more
    than `tol` in a round or `rounds` are done.  (2) Every segment with an
    end within `near` of touching is split to `fine` and the new points
    pushed clear (refine_near): round an edge the route is then the arc
    the cord makes, not a chord across it.  (3) Every free block is
    re-laid on its straight line at `spacing`.  Returns (particles, held
    indices into them, residual - see residual()).

    Why (rung P.6): a route resampled by the solver at its spacing puts
    its particles wherever the spacing falls, and round a sharp edge (a
    0.18 mm cord radius against 0.3 mm) one particle takes the whole turn
    at an arbitrary point of the arc: its pull is not along its contact's
    normal, and the laid tension is no equilibrium.  On mk2's exported r4
    the contacts slipped in the first substep, the tension jumped by 40 %
    across the 0.7 mm top of a section's wall (a particle on each corner
    is what the uniform spacing cannot give), and the cords were thrown
    to 1 - 2 m/s.  Laid here, the bend is resolved at `fine` and the free
    runs are straight; the solver takes the particles as they are
    (Cable.particles)."""
    X = np.asarray(points, float)
    held = sorted(set([0, len(X) - 1] + [int(h) for h in (held or [])]))
    mqs = [m if isinstance(m, MeshQuery) else MeshQuery(m.vertices, m.faces) for m in meshes]
    proj = Clearance(mqs, radius)
    X, held = refine_near(X, mqs, radius, fine, near, held=held, bend=bend)
    for a, b in zip(held[:-1], held[1:]):
        if b - a < 2:
            continue
        R = X[a:b + 1]
        cum = np.r_[0.0, np.cumsum(np.linalg.norm(np.diff(R, axis=0), axis=1))]
        frac = cum / cum[-1]
        proj.anchor = None
        for _ in range(rounds):
            R0 = R.copy()
            R = _relax(R, proj, passes, 0.5, frac)
            R = _straighten(R, mqs, radius, touch)
            if np.abs(R - R0).max() < tol:
                break
        X[a:b + 1] = R
    X, held = _coarsen_free(X, held, mqs, radius, touch, spacing)
    return X, held, residual(X, mqs, radius, touch, held)


def even_particles(points, meshes, radius, spacing, tol=1e-13, rounds=400, passes=10):
    """A route (a taut lay, e.g. taut()'s, its two ends held) laid as
    particles at ONE spacing all along it: resampled at `spacing`, then
    relaxed by taut's passes, each round shifting the points' arc
    positions (their `frac`) by the chord error accumulated before them, so
    the chords converge to equal lengths, until no point moves more than
    `tol` and the chords are equal to `tol`, or `rounds` are done.  Returns
    (particles, residual - see residual()).

    Why (rung 4.3b), against taut_particles: that lays a contact at a third
    of the spacing (refine_near) and the free runs at the spacing, right
    for a cord that stays where it is laid; but a cord that SLIDES through
    its contacts carries its segments - their rest lengths - with it, and
    the free runs' longer segments, drawn into a turn, cut its corner by
    more (a chord's sag goes as its length squared).  On mk2's tackle U
    (0.2 mm segments laid round the 0.72 mm offset of the web's fillet, 0.3
    mm strands) the U lost 7.6 um of length as the strands' segments slid
    in, and the cord's tension fell 15 % over 25 ms of slide.  Laid at one
    spacing, every segment is the same material length, so a steady slide
    is periodic in the spacing.  The evening is on the chords themselves:
    _relax's own (equal arc along the polyline, then pushed clear) leaves
    the chords round a turn ~10 % longer than the straight runs', since
    each push outward lengthens the chords either side."""
    P0 = np.asarray(points, float)
    mqs = [m if isinstance(m, MeshQuery) else MeshQuery(m.vertices, m.faces) for m in meshes]
    proj = Clearance(mqs, radius)
    P, _ = resample(P0, spacing)
    n = len(P) - 1
    if n >= 2:
        P[1:-1] = proj.clear(P[1:-1], 20)
    frac = np.linspace(0.0, 1.0, n + 1)
    for _ in range(rounds if n >= 2 else 0):
        Q = P.copy()
        P = _relax(P, proj, passes, 0.5, frac)
        seg = np.linalg.norm(np.diff(P, axis=0), axis=1)
        err = seg / seg.mean() - 1.0
        frac = frac - 0.5 * np.r_[0.0, np.cumsum(err)] / n
        frac = (frac - frac[0]) / (frac[-1] - frac[0])
        if np.abs(P - Q).max() < tol and np.ptp(seg) < tol:
            break
    return P, residual(P, mqs, radius)


def _free(R, mqs, radius, touch):
    d, _ = _nearest(R, mqs, radius + 10 * touch + 1e-6)
    return d > radius + touch


def _coarsen_free(X, held, mqs, radius, touch, spacing):
    """Every block of free, unheld points re-laid evenly on the straight
    line between the points either side of it, at round(length / spacing)
    segments (at least one)."""
    free = _free(X, mqs, radius, touch)
    hs = set(held)
    for h in hs:
        free[h] = False
    free[0] = free[-1] = False
    out, idx = [X[0]], {0: 0}
    i, n = 1, len(X)
    while i < n:
        if not free[i]:
            out.append(X[i])
            idx[i] = len(out) - 1
            i += 1
            continue
        j = i
        while free[j + 1]:
            j += 1
        a, b = i - 1, j + 1
        m = max(1, int(round(np.linalg.norm(X[b] - X[a]) / spacing)))
        line = X[a] + (np.arange(1, m) / m)[:, None] * (X[b] - X[a])
        # only a block that IS straight (the passes left it on its line)
        # is re-laid on it, and only where the line stays clear
        ab = (X[b] - X[a]) / np.linalg.norm(X[b] - X[a])
        off = X[a + 1:b] - X[a]
        dev = np.linalg.norm(off - (off @ ab)[:, None] * ab, axis=1).max()
        mids = np.vstack([X[a], line, X[b]])
        mids = 0.5 * (mids[:-1] + mids[1:])
        if dev < 1e-9 and (m < 2 or _nearest(np.vstack([line, mids]), mqs, 2 * radius)[0].min() >= radius - 2e-7):
            out.extend(line)
        else:
            out.extend(X[a + 1:b])
        i = b
    return np.array(out), [idx[h] for h in held]


def _nearest(P, mqs, reach, outward=False):
    """(signed distance, closest point) of each point to the nearest mesh
    (and with `outward` the outward direction there)."""
    best = np.full(len(P), np.inf)
    cp = np.zeros_like(P)
    uo = np.zeros_like(P)
    for mq in mqs:
        sd, c, u, _ = mq.query(P, reach)
        better = sd < best
        best[better] = sd[better]
        cp[better] = c[better]
        uo[better] = u[better]
    return (best, cp, uo) if outward else (best, cp)


def _straighten(R, mqs, radius, touch, graze=2e-7, depth=12):
    """Every maximal block of free interior particles (more than `radius`
    + `touch` from every mesh) put on the straight line between the
    particles either side of it, each at its own share of the block's arc
    length (the passes' spacing is kept; only the bends go).  Where that
    line comes within `radius` - `graze` of a mesh, the taut cord must
    touch there: the particle nearest the line's deepest point is put on
    the surface below that point (`radius` out along its normal) and the
    two halves are straightened the same way, `depth` levels at most - a
    string pulled taut round what it meets.  (`graze`, 0.2 um: a line that
    grazes a surface by less is let stand, and the next pass pushes the
    grazing particles onto it, where they touch and split the block.)"""
    d, _ = _nearest(R, mqs, radius + 10 * touch + 1e-6)
    free = d > radius + touch
    free[0] = free[-1] = False
    i, n = 1, len(R)
    out = R.copy()
    while i < n - 1:
        if not free[i]:
            i += 1
            continue
        j = i
        while j + 1 < n - 1 and free[j + 1]:
            j += 1
        _pull(out, R, i - 1, j + 1, mqs, radius, graze, depth)
        i = j + 1
    return out


def _pull(out, R, a, b, mqs, radius, graze, depth):
    """_straighten's step on the particles a..b (a, b kept): see there."""
    if b - a < 2:
        return
    cum = np.r_[0.0, np.cumsum(np.linalg.norm(np.diff(R[a:b + 1], axis=0), axis=1))]
    t = cum / cum[-1]
    line = out[a] + t[:, None] * (out[b] - out[a])
    mids = 0.5 * (line[:-1] + line[1:])
    test = np.vstack([line[1:-1], mids])
    sd, cp, u = _nearest(test, mqs, 2 * radius, outward=True)
    k = int(np.argmin(sd))
    if sd[k] >= radius - graze:
        out[a + 1:b] = line[1:-1]
        return
    if depth <= 0:
        return
    # the deepest point of the line, as a parameter along it, and the
    # particle there
    tk = t[1 + k] if k < len(line) - 2 else 0.5 * (t[k - (len(line) - 2)] + t[k - (len(line) - 2) + 1])
    m = a + int(np.clip(np.argmin(np.abs(t - tk)), 1, b - a - 1))
    out[m] = cp[k] + u[k] * radius
    _pull(out, R, a, m, mqs, radius, graze, depth - 1)
    _pull(out, R, m, b, mqs, radius, graze, depth - 1)


def residual(R, mqs, radius, touch=1e-8, held=(), detail=False):
    """The discrete equilibrium's residual of the particles R (see
    taut_particles), per unit tension: (free) the largest net pull of a
    free interior particle and (contact) the largest ratio of the part
    across its contact normal to the part along it - the friction
    coefficient a touching particle needs to stay put - held points
    excluded.  Returns max(free, contact), or with detail the pair and
    the per-particle arrays."""
    n = len(R)
    g = np.zeros((n, 3))
    if n >= 3:
        u1 = R[:-2] - R[1:-1]
        u2 = R[2:] - R[1:-1]
        g[1:-1] = u1 / np.linalg.norm(u1, axis=1)[:, None] + u2 / np.linalg.norm(u2, axis=1)[:, None]
    d, cp = _nearest(R, mqs, radius + 1e-6)
    on = d <= radius + touch
    nrm = R - np.where(np.isfinite(cp), cp, R)
    nrm /= np.maximum(np.linalg.norm(nrm, axis=1), 1e-300)[:, None]
    gn = (g * nrm).sum(1)
    gt = np.linalg.norm(g - gn[:, None] * nrm, axis=1)
    inner = np.ones(n, bool)
    inner[[0, n - 1] + [int(h) for h in held]] = False
    free_r = np.where(inner & ~on, np.linalg.norm(g, axis=1), 0.0)
    # a touching particle the cord pulls on by less than 1e-3 of its
    # tension is in line: its friction ratio is noise, its pull is free_r's
    loaded = inner & on & (-gn > 1e-3)
    free_r = np.where(inner & on & ~loaded, np.linalg.norm(g, axis=1), free_r)
    cont_r = np.where(loaded, gt / np.maximum(-gn, 1e-300), 0.0)
    if detail:
        return float(free_r.max()), float(cont_r.max()), free_r, cont_r
    return float(max(free_r.max(), cont_r.max()))
