"""The solver's cord contacts against a body's guides (rung G.2).

Where a body has guides (Body.guides; guides.py has their geometry), every
contact query the solver makes for a cord particle - the refresh, the
speculative entry and the push-out (k_particle_contacts), the catch
between passes (k_contact_catch), the slip planes (k_cable_known), the
creases, the seats (contact_query / seat_holds), the adaptive substep's
prospective holds and the construction's lay (k_lay_contacts) - asks the
guides instead of the mesh: the nearest guide (least |sd|, guides.py's
union rule) answers with an exact float64 signed distance, closest point
and outward direction, where the mesh's float32 BVH pick and float64
recompute answered with a facet's.  The functions here are those queries,
in the same shape the mesh path gives its answers, so each kernel branches
once per body (`gofs[2 b + 1] > 0`: the body has guides) and a body with
no guides runs exactly the arithmetic it ran before.

The `face` a contact carries (the mesh's triangle index) is, on a guided
body, the index of the guide that answered, within the body's guides.

Seats on guides (the mesh path's contact_query / seat_holds, solver.py's
docstring "Seats").  A particle touching several features at once from
different directions - a knot's bead on a hole's rim, a cord in a V
between two guides - is seated: its contact normal the weighted mean of
the directions to the features it touches (within SEAT_TOUCH r of the
closest, at most SEAT_BAND of it), its depth the move along that mean
that clears all of them, and it is HELD while its reaction lies in their
cone widened by friction.  What counts as a feature on guides:
- a guide's own answer where it is in the patch's interior - the
  direction from the closest point is the patch's normal there (Hit.pn;
  an answer clamped to the patch's boundary is a point of whatever the
  part has beyond it, which another guide or the next item stands for);
- a round hole's sharp edge - an `aperture`'s or an annular `face`'s
  inner circle, and a `rim` curve - which has no single closest point to
  a bead centred on it: RING_N points round it, each counted where the
  direction to the particle lies in the edge's cone of normals (between
  the plane's normal and the hole wall's, which points at the axis; a
  rim's cone is not known, so all of its points count).  That is the
  mesh path's 64-gon hole, exact at its points.
The weighting, the gate (two directions more than SEAT_ANGLE_DEG apart,
their mean at least SEAT_SPAN long) and the cone test are the mesh path's,
in float64 (the mesh path's gathering was float32 because a BVH box query
over a 274k-face drum costs; a body's guides are a few dozen).

Cost.  Every one of these searches skips a guide whose bounding sphere
(guides.bound_sphere, in GuideW) lies further from the particle than what
the search keeps - the nearest so far, a seat's band, a crease's reach:
a patch's |sd| is the distance to one of its points, so at least the
distance to a sphere holding them, and the skipped query could not have
been kept.  The answers are those of asking every guide; what is saved is
the query of most of them (r4's B has 100 guides, a seat 128 ring points
round each rim and hole).  Without it the attempt-1 guided substep cost
more than the mesh's BVH query (rung G.2: 4.3b's saddle 93 ms a substep
against 12.6 ms on meshes).

Wraps on guided bodies (solver.guided_turns): none where a rounded guide
lies (an edge's tube, a fillet, a cylinder, a bore, a helix - the
particles rest on it, so the chord-cutting of its facets does not arise);
the wrap model of rung 4.1 kept on the part's SHARP edges (a hole's rim, a
square corner), which a cord's particles alone cannot turn over without
cutting the corner on their chords (rung G.2, attempt 1: r4's top holes).
A particle a wrap carries is not a guide contact (solver.
guided_wrap_owned)."""

import math

from . import gpu
from ._guides_warp import G_ANNULUS, G_FULL, G_RIM, G_TWO_PI, GuideW, Hit, _rim_point, guide_far, guide_query

wp = gpu.warp()
f64 = wp.float64
vec3d = wp.vec3d

# Points round a round hole's sharp edge (or a rim curve) that the seat
# gathering takes as its features (module docstring).  128: the mesh
# ladder's holes were 64-gons; at 128 the seat's mean normal and the
# cone's support differ from the exact circle's by under 0.03 % (the
# support of a regular n-gon inscribed in the circle is cos(pi / n) of it).
RING_N = 128
# A guide's answer is in its patch's interior where the direction from its
# closest point is the patch's normal there to this (cosine): 1e-6 is
# 1.4 mrad, far above the arithmetic's error (1e-15 for the closed forms,
# the helix's Newton residual under 1e-15 m over the ~1e-4 m from a cord
# particle to its groove) and below any boundary a cord bears on.
INTERIOR_COS = 1.0 - 1e-6
# seat_holds' directions (solver.SEAT_DIRS; asserted equal there)
SEAT_DIRS = 32
vec_dirs64 = wp.types.vector(length=SEAT_DIRS, dtype=f64)
G_RING_N = wp.constant(RING_N)
G_INTERIOR_COS = wp.constant(f64(INTERIOR_COS))


@wp.func
def g_nearest(pl: vec3d, b: int, gofs: wp.array(dtype=int), guides: wp.array(dtype=GuideW)):
    """Body b's nearest guide to body-frame point pl (least |sd|, the
    lowest index on a tie): (its index within the body's guides, its Hit)."""
    s0 = gofs[2 * b]
    best = f64(1.0e300)
    bj = int(-1)
    bh = Hit()
    for j in range(gofs[2 * b + 1]):
        # culled where its bounding sphere is further than the best so far
        # (exact: |sd| is at least that far; module docstring, "Cost")
        if guide_far(guides[s0 + j], pl, best):
            continue
        h = guide_query(guides[s0 + j], pl)
        if wp.abs(h.sd) < best:
            best = wp.abs(h.sd)
            bh = h
            bj = j
    return bj, bh


@wp.func
def g_one(pl: vec3d, b: int, face: int, gofs: wp.array(dtype=int), guides: wp.array(dtype=GuideW)):
    """Guide `face` of body b at body-frame point pl (the mesh path's
    face_distance for a picked face)."""
    return guide_query(guides[gofs[2 * b] + face], pl)


@wp.func
def g_nsub(g: GuideW):
    """How many features the seat gathering takes from guide g: RING_N
    points round a round hole's edge (and the plane's own answer, for an
    annulus with a hole), a rim's RING_N points, else the guide's answer."""
    if g.code == G_ANNULUS and g.rin > f64(0.0) and g.aspan >= G_FULL:
        return G_RING_N + 1
    if g.code == G_RIM:
        return G_RING_N
    return 1


@wp.func
def g_sub(g: GuideW, pl: vec3d, k: int, h: Hit):
    """Feature k of guide g for the seat gathering (g_nsub): (touches,
    unsigned distance, unit direction from the feature to pl).  h is the
    guide's own answer at pl."""
    if g.code == G_ANNULUS and g.rin > f64(0.0) and g.aspan >= G_FULL and k < G_RING_N:
        a = G_TWO_PI * f64(k) / f64(G_RING_N)
        er = g.e1 * wp.cos(a) + g.e2 * wp.sin(a)
        q = g.p + er * g.rin
        v = pl - q
        dist = wp.length(v)
        if dist <= f64(1e-15):
            return 0, dist, g.ax
        dn = v / dist
        # the edge's cone: between the plane's normal (ax) and the hole
        # wall's (-er), the 90 deg a bead on the edge can lean through
        tc = int(1)
        if wp.dot(dn, g.ax) < f64(-1e-9) or wp.dot(dn, er) > f64(1e-9):
            tc = 0
        return tc, dist, dn
    if g.code == G_RIM:
        a = g.a0 + g.aspan * f64(k) / f64(G_RING_N - 1)
        if g.aspan >= G_FULL:
            a = g.a0 + G_TWO_PI * f64(k) / f64(G_RING_N)
        q4 = _rim_point(g, a)
        if q4[3] == f64(0.0):
            return 0, f64(1.0e300), g.ax
        v = pl - vec3d(q4[0], q4[1], q4[2])
        dist = wp.length(v)
        if dist <= f64(1e-15):
            return 0, dist, g.ax
        return 1, dist, v / dist
    tc = int(0)
    if h.sd > f64(0.0) and wp.dot(h.n, h.pn) >= G_INTERIOR_COS:
        tc = 1
    return tc, h.sd, h.n


@wp.func
def g_contact_query(pl: vec3d, b: int, face: int, r: f64, gofs: wp.array(dtype=int),
                    guides: wp.array(dtype=GuideW), seat_band: f64, seat_touch: f64, seat_cos: f64,
                    seat_span: f64):
    """solver.contact_query on a guided body: (signed distance, outward
    unit normal, closest point, seated) of a particle of radius r at pl,
    guide `face` its nearest.  The nearest guide's answer, or a seat's
    (module docstring): the gathering, the gate, the mean and the depth
    are contact_query's, in float64."""
    s0 = gofs[2 * b]
    h0 = guide_query(guides[s0 + face], pl)
    sd0 = h0.sd
    if sd0 <= f64(0.0):
        return sd0, h0.n, h0.cp, 0
    band = wp.min(seat_band * sd0, seat_touch * r)
    lim = sd0 + band
    acc = vec3d()
    wsum = f64(0.0)
    mind = f64(1.0)
    for j in range(gofs[2 * b + 1]):
        g = guides[s0 + j]
        if guide_far(g, pl, lim):
            continue
        h = guide_query(g, pl)
        if h.sd > lim:
            continue
        for k in range(g_nsub(g)):
            tc, dist, dn = g_sub(g, pl, k, h)
            if tc == 1 and dist <= lim:
                mind = wp.min(mind, wp.dot(dn, h0.n))
                w = f64(1.0) - (dist - sd0) / band
                acc = acc + dn * w
                wsum = wsum + w
    if mind >= seat_cos or wp.length(acc) < seat_span * wsum:
        return sd0, h0.n, h0.cp, 0
    nb = wp.normalize(acc)
    s = f64(-1.0e30)
    for j in range(gofs[2 * b + 1]):
        g = guides[s0 + j]
        if guide_far(g, pl, lim):
            continue
        h = guide_query(g, pl)
        if h.sd > lim:
            continue
        for k in range(g_nsub(g)):
            tc, dist, dn = g_sub(g, pl, k, h)
            if tc == 1 and dist <= lim:
                cs = wp.dot(nb, dn)
                if cs > f64(0.1):
                    s = wp.max(s, (r - dist) / cs)
    if s < f64(-1.0e29):
        return sd0, h0.n, h0.cp, 0
    land = pl + nb * s
    return r - s, nb, land - nb * r, 1


@wp.func
def g_seat_holds(pl: vec3d, b: int, face: int, r: f64, F: vec3d, mu: f64, gofs: wp.array(dtype=int),
                 guides: wp.array(dtype=GuideW), seat_band: f64, seat_touch: f64):
    """solver.seat_holds on a guided body: 1 if the force F (body frame)
    the surface must supply lies in the cone of the features the seated
    particle touches, each widened by its friction angle; float64."""
    s0 = gofs[2 * b]
    h0 = guide_query(guides[s0 + face], pl)
    sd0 = h0.sd
    if sd0 <= f64(0.0):
        return 0
    lim = sd0 + wp.min(seat_band * sd0, seat_touch * r)
    acc = vec3d()
    for j in range(gofs[2 * b + 1]):
        g = guides[s0 + j]
        if guide_far(g, pl, lim):
            continue
        h = guide_query(g, pl)
        if h.sd > lim:
            continue
        for k in range(g_nsub(g)):
            tc, dist, dn = g_sub(g, pl, k, h)
            if tc == 1 and dist <= lim:
                acc = acc + dn
    if wp.length(acc) <= f64(0.0):
        return 0
    a = wp.normalize(acc)
    N = wp.dot(F, a)
    if N <= f64(0.0):
        return 0
    f = F / N - a
    e1 = wp.normalize(wp.cross(a, vec3d(f64(1.0), f64(0.0), f64(0.0))))
    if wp.abs(a[0]) > f64(0.9):
        e1 = wp.normalize(wp.cross(a, vec3d(f64(0.0), f64(1.0), f64(0.0))))
    e2 = wp.cross(a, e1)
    smax = vec_dirs64()
    dc = vec_dirs64()
    ds = vec_dirs64()
    for jd in range(SEAT_DIRS):
        smax[jd] = f64(-1.0e30)
        th = f64(2.0 * math.pi) * f64(jd) / f64(SEAT_DIRS)
        dc[jd] = wp.cos(th)
        ds[jd] = wp.sin(th)
    for j in range(gofs[2 * b + 1]):
        g = guides[s0 + j]
        if guide_far(g, pl, lim):
            continue
        h = guide_query(g, pl)
        if h.sd > lim:
            continue
        for k in range(g_nsub(g)):
            tc, dist, dn = g_sub(g, pl, k, h)
            if tc == 1 and dist <= lim:
                ca = wp.dot(dn, a)
                if ca > f64(0.1):
                    pk = dn / ca - a
                    x1 = wp.dot(pk, e1)
                    x2 = wp.dot(pk, e2)
                    rho = mu / (ca * ca)
                    for jd in range(SEAT_DIRS):
                        smax[jd] = wp.max(smax[jd], x1 * dc[jd] + x2 * ds[jd] + rho)
    f1 = wp.dot(f, e1)
    f2 = wp.dot(f, e2)
    for jd in range(SEAT_DIRS):
        if f1 * dc[jd] + f2 * ds[jd] > smax[jd]:
            return 0
    return 1


@wp.func
def g_crease(pl: vec3d, b: int, n1: vec3d, r: f64, gofs: wp.array(dtype=int), guides: wp.array(dtype=GuideW),
             seat_touch: f64, seat_cos: f64):
    """solver.crease_feature on a guided body: the guide the slipping
    particle at pl ALSO touches (within SEAT_TOUCH r) from more than the
    seat angle off n1 (its nearest's direction) - the other wall of a
    crease - in its interior; the nearest such.  (found, its outward
    direction, the point a particle of radius r rests at on it)."""
    h_lim = r * (f64(1.0) + seat_touch) + f64(1e-9)
    s0 = gofs[2 * b]
    bestd = h_lim
    found = int(0)
    bn = vec3d()
    bc = vec3d()
    for j in range(gofs[2 * b + 1]):
        if guide_far(guides[s0 + j], pl, bestd):
            continue
        h = guide_query(guides[s0 + j], pl)
        if h.sd > f64(1e-12) and h.sd < bestd and wp.dot(h.n, h.pn) >= G_INTERIOR_COS \
                and wp.dot(h.n, n1) < seat_cos:
            bestd = h.sd
            found = 1
            bn = h.n
            bc = h.cp
    if found == 0:
        return 0, vec3d(), vec3d()
    return 1, bn, bc + bn * wp.max(bestd, r)
