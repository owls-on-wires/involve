"""Analytic contact primitives on bodies: the fast path's guides (rung G.1).

A guide is a patch of a body's surface given by its dimensions instead of
its triangles: the lateral face of a cylinder (contact from outside), of a
bore (from inside), a rounded convex rim (a torus patch, or a straight
fillet), a drum's helical groove, a plane with a round hole (a knot's
aperture) and a plane patch (a groove's floor, a land's face).  The scene
format (scene.py, `Body.guides`) gives the fields of each; the design's
exporter derives every number from its own dimensions, and
check.guides_on_mesh proves each guide lies on the body's mesh, so a guide
is never geometry nobody drew.

WHY.  The dynamic level-4 rungs spent 90 ms a substep on particle-against-
mesh queries (a 274k-face drum, WRAP_K candidates a segment, five passes)
and their retries on the artefacts of tessellation: faceted rims, crests
narrower than a particle, phantom wraps (fast-path-plan.md).  A guide's
query is exact and costs a few dozen flops: signed distance, closest point
and outward normal in closed form, the helix by a short Newton solve.

What every query returns, for a point x in the body's frame:
- `sd`: the signed distance to the patch (+ in free space): the distance
  to the patch's closest point, signed by the side of the patch's outward
  normal there (MeshQuery's convention, proximity.py, at a boundary of the
  patch too);
- `cp`: that closest point;
- `n`: the outward unit direction there - from the closest point toward x
  when x is in free space, away from it when x is inside (MeshQuery's `u`),
  the patch's normal when x is on it.
Several guides on one body are one surface: the query takes the guide
whose patch is NEAREST (least |sd|) and its sign - as MeshQuery takes the
nearest face with its pseudo-normal's sign.  Patches meant to meet (a bore
running into a rim's fillet) are written by the exporter to meet
tangentially, where either side gives the same answer.

The geometry of each kind (body frame; a angles about `axis` from `ref`,
e_r(a) = cos a ref + sin a (axis x ref)):
- cylinder / bore: q = point + h axis + R e_r(a), h in [z0, z1], a in
  [a0, a1].  The closest point clamps h and a (the distance from x to the
  circle's point at angle a grows with |a - a_x|, so the nearer end of the
  range is the closest): exact.  Outward normal e_r (cylinder) or -e_r
  (bore).  R = 0 is a segment (a sharp straight edge), signed +.
- edge, radius_major R > 0: the tube of radius rho round the circle
  point + R e_r(a), its points c(a) + rho (cos b e_r(a) + sin b axis), a
  in [a0, a1], b in [b0, b1]; convex (the material on the tube's centre
  side: a rounded rim), outward normal cos b e_r + sin b axis.  Closest
  point: a clamped as for a cylinder, then the circle of the cross-section
  at a (projection on its plane, b clamped): exact.  radius_major 0: a
  straight fillet, the cylinder code with b for a.
- helix: the inside of the tube of radius rho (groove_radius) round the
  cutter's centre line c(z) = point + z axis + R e_r(theta(z)), theta(z) =
  phase + hand 2 pi (z - z0) / pitch, z in [z0, z1]; the patch is the part
  of the tube within `extent` of the inward radial -e_r, measured round
  the centre line in its normal plane (n1 = -e_r, n2 = axis less its
  tangential part).  The centre line's closest point by Newton on z from
  the turn nearest x at x's angle (HELIX_NEWTON steps; the residual on a
  cord within reach of the groove is under 1e-15 m after 3); the tube's
  closest point on that cross-section, its angle clamped to the extent.
  Exact inside the extent; at the boundary (the crest corner) the
  cross-section's end at the centre line's foot, which differs from the
  boundary curve's own closest point by second order in the helix's lead
  (documented, not used for contact by a cord in its groove).  Free
  space is inside the tube: outward normal toward the centre line.
  With `crest` (rung G.2: the drum's outside radius Rc, its land between
  the turns and beyond the groove's ends over [crest_z0, crest_z1]) the
  guide is the whole grooved barrel, which a cord climbing out of its
  groove (rung 2.5) or led off over the ridges (a steep fleet) bears on:
  the tube up to its extent, then - where the extent ends below the crest
  (a groove cut to its equator, mk2's: Rc = Rg + depth - d/2 above the
  cutter's centre) - the groove's straight walls up to Rc, then the land.
  Walls and land are reckoned in the axial section at the point's angle
  (the profile meshing.grooved_revolve sweeps): the land's radial
  distance is exact, a wall's is its axial distance, the helicoid's normal
  distance over cos(lead) - 6e-6 of it at mk2's 0.36 deg lead.  The
  nearest turn at the point's angle, if the groove has it there (its
  centre line within [z0, z1]), contributes its tube and walls; the land
  is clamped out of that turn's opening (|zeta| >= the opening's half
  width).  The answer is the nearest of them, signed by the section's own
  inside test (inside the material iff the point's radius is below the
  profile's at its zeta), so the convex crest corners sign right.
- aperture: the plane through point with normal n, less the disc of
  `radius` (the hole), out to radius_out.  Free space is the normal's side
  and the hole's cylinder (a bead passes through only if it fits; a
  particle in the hole is in free space).
- face: an annulus (radius_in, radius_out) or a rectangle (u in [u0, u1],
  v in [v0, v1], v = normal x u) of a plane; outward along the normal.
- rim: the sharp rim where a round hole (point, axis, radius) comes out
  through a surface - a plane {type "plane", point, normal} (a circle, or
  an ellipse where the hole is slanted) or a cylinder {type "cylinder",
  point, axis, radius} (a radial hole through a tube's wall: a saddle
  curve) - over the hole's angles [a0, a1]: q(a) = point + radius e_r(a)
  + h(a) axis, h(a) the surface's (the plane's crossing, or the
  cylinder's root nearer `point`).  The curve has no closed-form nearest
  point: RIM_SAMPLES angles, then RIM_ROUNDS rounds of 9 angles a
  quarter-step apart about the best (a resolution of the first step /
  4^RIM_ROUNDS: under 1e-11 m on a 0.4 mm hole).  A sharp convex edge:
  the distance is unsigned (+), the direction from the curve to the
  point, as an edge of radius_minor 0.

Two implementations of the same arithmetic: `query` (NumPy, float64, for
the CPU checks - guides_on_mesh, the design check, the tests) and the
Warp functions `guide_query` / kernel `k_guides_nearest` (float64, for the
solver from rung G.2), compiled from the same `compile_guide` record.
"""

import math

import numpy as np

from .proximity import MeshQuery, rotate_rows

# Patch codes (compile_guide)
CYL, TORUS, HELIX, ANNULUS, RECT, RIM = 0, 1, 2, 3, 4, 5
KINDS = ("cylinder", "bore", "edge", "helix", "aperture", "face", "rim")
RIM_SAMPLES = 64          # first pass round a rim (its nearest point has no closed form)
RIM_ROUNDS = 5            # refinements, each 9 angles a quarter of the last step apart
HELIX_NEWTON = 4          # Newton steps on the centre line (quadratic; a cord within reach needs 3)
TWO_PI = 2.0 * math.pi
FULL = TWO_PI - 1e-12     # an angle range at least this wide is the whole turn
HUGE = 1e30               # an unbounded radius_out


def _unit(v, what):
    v = np.asarray(v, float).reshape(3)
    n = float(np.linalg.norm(v))
    if not n > 0:
        raise ValueError(f"{what} is zero")
    return v / n


def default_ref(axis):
    """The direction angles about `axis` are measured from when a guide
    gives no `ref`: world x made perpendicular to the axis (world y for an
    axis within 26 deg of x)."""
    axis = _unit(axis, "axis")
    w = np.array([1.0, 0.0, 0.0]) if abs(axis[0]) < 0.9 else np.array([0.0, 1.0, 0.0])
    w = w - (w @ axis) * axis
    return w / np.linalg.norm(w)


def _frame(g, axis_key="axis"):
    ax = _unit(g[axis_key], axis_key)
    ref = g.get("ref")
    if ref is None:
        e1 = default_ref(ax)
    else:
        e1 = np.asarray(ref, float) - (np.asarray(ref, float) @ ax) * ax
        e1 = _unit(e1, "ref (its part perpendicular to the axis)")
    return ax, e1, np.cross(ax, e1)


def _span(a0, a1, what):
    a0, a1 = float(a0), float(a1)
    if a1 < a0:
        raise ValueError(f"{what}: the range [{a0}, {a1}] runs backwards")
    return a0, min(a1 - a0, TWO_PI)


def compile_guide(g):
    """A guide dict (scene.py, Body.guides) as the flat record both
    implementations read: {code, p, ax, e1, e2, r, rm, z0, z1, a0, aspan,
    b0, bspan, pitch, hand, phase, ext, side, rin, rout, u0, u1, v0, v1}.
    Raises KeyError / ValueError on a malformed guide."""
    kind = g["kind"]
    if kind not in KINDS:
        raise ValueError(f"kind {kind!r} is not one of {KINDS}")
    out = dict(code=CYL, p=np.asarray(g.get("point", [0.0, 0.0, 0.0]), float).reshape(3), ax=np.zeros(3),
               e1=np.zeros(3), e2=np.zeros(3), r=0.0, rm=0.0, z0=0.0, z1=0.0, a0=0.0, aspan=TWO_PI, b0=0.0,
               bspan=TWO_PI, pitch=0.0, hand=1.0, phase=0.0, ext=0.0, side=1.0, rin=0.0, rout=HUGE, u0=0.0, u1=0.0,
               v0=0.0, v1=0.0, stype=0, sp=np.zeros(3), sn=np.zeros(3), sr=0.0, kind=kind, name=g.get("name"))
    if kind in ("cylinder", "bore"):
        out["ax"], out["e1"], out["e2"] = _frame(g)
        out.update(code=CYL, r=float(g["radius"]), z0=float(g["z0"]), z1=float(g["z1"]),
                   side=1.0 if kind == "cylinder" else -1.0)
        out["a0"], out["aspan"] = _span(g.get("a0", 0.0), g.get("a1", TWO_PI), "a")
    elif kind == "edge":
        out["ax"], out["e1"], out["e2"] = _frame(g)
        R, rho = float(g["radius_major"]), float(g["radius_minor"])
        if R < 0 or rho < 0:
            raise ValueError("edge radii are >= 0")
        if R == 0.0:
            # a straight fillet: the cylinder of rho round the line, b about it
            out.update(code=CYL, r=rho, z0=float(g["z0"]), z1=float(g["z1"]), side=1.0)
            out["a0"], out["aspan"] = _span(g.get("b0", 0.0), g.get("b1", TWO_PI), "b")
        else:
            out.update(code=TORUS, r=R, rm=rho)
            out["a0"], out["aspan"] = _span(g.get("a0", 0.0), g.get("a1", TWO_PI), "a")
            out["b0"], out["bspan"] = _span(g.get("b0", 0.0), g.get("b1", TWO_PI), "b")
    elif kind == "helix":
        out["ax"], out["e1"], out["e2"] = _frame(g)
        out.update(code=HELIX, r=float(g["radius"]), rm=float(g["groove_radius"]), z0=float(g["z0"]),
                   z1=float(g["z1"]), pitch=float(g["pitch"]), hand=float(np.sign(g.get("hand", 1)) or 1.0),
                   phase=float(g.get("phase", 0.0)), ext=float(g["extent"]))
        if not (out["pitch"] > 0 and out["rm"] > 0 and out["r"] > out["rm"] and 0 < out["ext"] <= math.pi):
            raise ValueError("helix: pitch > 0, 0 < groove_radius < radius, 0 < extent <= pi")
        if g.get("crest"):
            # rung G.2: the barrel's land (rin) over [u0, u1] (module docstring)
            out.update(rin=float(g["crest"]), u0=float(g.get("crest_z0", out["z0"] - out["pitch"] / 2)),
                       u1=float(g.get("crest_z1", out["z1"] + out["pitch"] / 2)))
            r_e = out["r"] - out["rm"] * math.cos(out["ext"])
            w_e = out["rm"] * math.sin(out["ext"])
            if not (out["rin"] >= r_e - 1e-12 and 2 * w_e < out["pitch"] and out["u1"] > out["u0"]):
                raise ValueError("helix crest: at or above the tube's extent, the openings narrower than the pitch")
    elif kind == "aperture":
        out["ax"], out["e1"], out["e2"] = _frame(g, "normal")
        out.update(code=ANNULUS, rin=float(g["radius"]), rout=float(g.get("radius_out") or HUGE), side=-1.0)
    elif kind == "face":
        if "u" in g:
            ax = _unit(g["normal"], "normal")
            u = np.asarray(g["u"], float)
            u = _unit(u - (u @ ax) * ax, "u (its part in the plane)")
            out.update(code=RECT, ax=ax, e1=u, e2=np.cross(ax, u), u0=float(g["u0"]), u1=float(g["u1"]),
                       v0=float(g["v0"]), v1=float(g["v1"]))
        else:
            out["ax"], out["e1"], out["e2"] = _frame(g, "normal")
            out.update(code=ANNULUS, rin=float(g.get("radius_in", 0.0)), rout=float(g.get("radius_out") or HUGE))
            out["a0"], out["aspan"] = _span(g.get("a0", 0.0), g.get("a1", TWO_PI), "a")
    elif kind == "rim":
        out["ax"], out["e1"], out["e2"] = _frame(g)
        out.update(code=RIM, r=float(g["radius"]))
        out["a0"], out["aspan"] = _span(g.get("a0", 0.0), g.get("a1", TWO_PI), "a")
        su = g["surface"]
        if su["type"] == "plane":
            out.update(stype=0, sp=np.asarray(su["point"], float).reshape(3), sn=_unit(su["normal"], "normal"))
            if abs(float(out["sn"] @ out["ax"])) < 1e-6:
                raise ValueError("rim: the hole runs along its plane")
        elif su["type"] == "cylinder":
            out.update(stype=1, sp=np.asarray(su["point"], float).reshape(3), sn=_unit(su["axis"], "axis"),
                       sr=float(su["radius"]))
            if not out["sr"] > out["r"]:
                raise ValueError("rim: the hole is wider than the cylinder it crosses")
        else:
            raise ValueError(f"rim: surface type {su['type']!r} is not plane or cylinder")
        if not out["r"] > 0:
            raise ValueError("rim: radius > 0")
    if out["code"] == ANNULUS and not 0 <= out["rin"] < out["rout"]:
        raise ValueError("an annulus needs 0 <= radius (in) < radius_out")
    return out


# ---------------------------------------------------------------------------
# NumPy (the CPU mirror)
# ---------------------------------------------------------------------------
def _clamp_angle(th, a0, span):
    """th (any) into the range [a0, a0 + span]: itself if inside, else the
    nearer end (around the circle)."""
    if span >= FULL:
        return th
    d = np.mod(th - a0, TWO_PI)
    inside = d <= span
    to_end = d - span
    to_start = TWO_PI - d
    return np.where(inside, a0 + d, np.where(to_end <= to_start, a0 + span, a0))


def _finish(P, q, n, signed=True, free=None):
    v = P - q
    dist = np.linalg.norm(v, axis=1)
    s = np.where(np.einsum("ij,ij->i", v, n) >= 0.0, 1.0, -1.0) if signed else np.ones(len(P))
    if free is not None:
        s = np.where(free, 1.0, s)
    ok = dist > 1e-15
    u = np.where(ok[:, None], v / np.where(ok, dist, 1.0)[:, None] * s[:, None], n)
    return s * dist, q, u


def rim_curve(G, a):
    """Points of rim G at hole angles a (array): (points [N, 3], valid) -
    invalid where the hole's line misses the cylinder."""
    a = np.asarray(a, float)
    c = G["p"] + G["r"] * (np.cos(a)[..., None] * G["e1"] + np.sin(a)[..., None] * G["e2"])
    ax, sn, sp = G["ax"], G["sn"], G["sp"]
    if G["stype"] == 0:
        h = ((sp - c) @ sn) / float(ax @ sn)
        ok = np.ones(a.shape, bool)
    else:
        w = c - sp
        wp_ = w - (w @ sn)[..., None] * sn
        up = ax - float(ax @ sn) * sn
        A = float(up @ up)
        B = 2.0 * (wp_ @ up)
        C = (wp_ * wp_).sum(-1) - G["sr"] ** 2
        disc = B * B - 4.0 * A * C
        ok = disc >= 0.0
        sq = np.sqrt(np.where(ok, disc, 0.0))
        h1, h2 = (-B + sq) / (2.0 * A), (-B - sq) / (2.0 * A)
        h = np.where(np.abs(h1) <= np.abs(h2), h1, h2)
    return c + h[..., None] * ax, ok


def _rim_angles(G, k, n):
    """The k-th of the first pass's n angles round rim G."""
    if G["aspan"] >= FULL:
        return G["a0"] + k * (TWO_PI / n)
    return G["a0"] + k * (G["aspan"] / (n - 1))


def _rim_query(G, P):
    n0 = RIM_SAMPLES
    ks = np.arange(n0)
    A = _rim_angles(G, ks, n0)                                  # [n0]
    Q, ok = rim_curve(G, A)
    D = np.linalg.norm(P[:, None, :] - Q[None], axis=2)
    D = np.where(ok[None], D, np.inf)
    best = A[np.argmin(D, axis=1)]
    step = (TWO_PI / n0) if G["aspan"] >= FULL else G["aspan"] / (n0 - 1)
    lo, hi = G["a0"], G["a0"] + G["aspan"]
    for _ in range(RIM_ROUNDS):
        step = step / 4.0
        cand = best[:, None] + step * np.arange(-4, 5)[None, :]
        if G["aspan"] < FULL:
            cand = np.clip(cand, lo, hi)
        Q, ok = rim_curve(G, cand)
        D = np.where(ok, np.linalg.norm(P[:, None, :] - Q, axis=2), np.inf)
        best = cand[np.arange(len(P)), np.argmin(D, axis=1)]
    q, _ = rim_curve(G, best)
    v = P - q
    dist = np.linalg.norm(v, axis=1)
    ok = dist > 1e-15
    er = np.cos(best)[:, None] * G["e1"] + np.sin(best)[:, None] * G["e2"]
    u = np.where(ok[:, None], v / np.where(ok, dist, 1.0)[:, None], er)
    return dist, q, u


def _helix_crest(G, P, d, h, thx, q_t, n_t):
    """A helix guide with its crest (module docstring): the nearest of the
    tube's answer (q_t, its normal n_t; where the groove has the nearest
    turn at the point's angle), the walls' and the land's, in the axial
    section at the point's angle, signed by the section's inside test."""
    p, ax, e1, e2 = G["p"], G["ax"], G["e1"], G["e2"]
    R, rho, pitch, hand, ph, z0, z1 = G["r"], G["rm"], G["pitch"], G["hand"], G["phase"], G["z0"], G["z1"]
    Rc, cz0, cz1 = G["rin"], G["u0"], G["u1"]
    r_e = R - rho * math.cos(G["ext"])                   # the tube's extent, radius and half width
    w_e = rho * math.sin(G["ext"])
    er = np.cos(thx)[:, None] * e1 + np.sin(thx)[:, None] * e2
    rx = np.einsum("ij,ij->i", d, er)                    # radius (the point's own angle: rx >= 0)
    u = np.mod(hand * (thx - ph) / TWO_PI, 1.0)
    zc = z0 + pitch * (u + np.round((h - z0) / pitch - u))   # the nearest turn's centre at this angle
    zeta = h - zc
    has = (zc >= z0 - 1e-15) & (zc <= z1 + 1e-15)
    # the land: radius Rc, out of the opening, within the barrel
    zl = np.where(has, np.sign(zeta) * np.maximum(np.abs(zeta), w_e), zeta)
    zl = np.where(has & (zeta == 0.0), w_e, zl)
    hl = np.clip(zc + zl, cz0, cz1)
    q_l = p + hl[:, None] * ax + Rc * er
    d_l = np.linalg.norm(P - q_l, axis=1)
    # the walls: at zeta = +-w_e, radius r_e .. Rc
    sg = np.where(zeta >= 0.0, 1.0, -1.0)
    rw = np.clip(rx, r_e, Rc)
    q_w = p + (zc + sg * w_e)[:, None] * ax + rw[:, None] * er
    d_w = np.where(has & (Rc > r_e), np.linalg.norm(P - q_w, axis=1), np.inf)
    d_t = np.where(has, np.linalg.norm(P - q_t, axis=1), np.inf)
    k = np.argmin(np.stack([d_t, d_w, d_l], axis=1), axis=1)
    q = np.where((k == 0)[:, None], q_t, np.where((k == 1)[:, None], q_w, q_l))
    n = np.where((k == 0)[:, None], n_t, np.where((k == 1)[:, None], -sg[:, None] * ax, er))
    # inside: below the profile's radius at zeta (the floor, the walls, the land)
    az = np.abs(zeta)
    floor = np.where(az < rho, R - np.sqrt(np.maximum(rho * rho - az * az, 0.0)), Rc)
    prof = np.where(has & (az < w_e), floor, Rc)
    inside = rx < prof
    v = P - q
    dist = np.linalg.norm(v, axis=1)
    s = np.where(inside, -1.0, 1.0)
    ok = dist > 1e-15
    uu = np.where(ok[:, None], v / np.where(ok, dist, 1.0)[:, None] * s[:, None], n)
    return s * dist, q, uu


def query(G, P):
    """(sd, cp, n) of points P [N, 3] (the guide's frame) against one
    compiled guide G (compile_guide)."""
    P = np.asarray(P, float).reshape(-1, 3)
    if G["code"] == RIM:
        return _rim_query(G, P)
    p, ax, e1, e2 = G["p"], G["ax"], G["e1"], G["e2"]
    d = P - p
    h = d @ ax
    code = G["code"]
    if code in (CYL, TORUS):
        perp = d - h[:, None] * ax
        th = np.arctan2(perp @ e2, perp @ e1)
        a = _clamp_angle(th, G["a0"], G["aspan"])
        er = np.cos(a)[:, None] * e1 + np.sin(a)[:, None] * e2
        if code == CYL:
            hc = np.clip(h, G["z0"], G["z1"])
            q = p + hc[:, None] * ax + G["r"] * er
            return _finish(P, q, G["side"] * er, signed=G["r"] > 0)
        ct = p + G["r"] * er
        w = P - ct
        b = _clamp_angle(np.arctan2(w @ ax, np.einsum("ij,ij->i", w, er)), G["b0"], G["bspan"])
        m = np.cos(b)[:, None] * er + np.sin(b)[:, None] * ax
        return _finish(P, ct + G["rm"] * m, m, signed=G["rm"] > 0)
    if code == HELIX:
        R, pitch, hand, ph, z0, z1 = G["r"], G["pitch"], G["hand"], G["phase"], G["z0"], G["z1"]
        perp = d - h[:, None] * ax
        thx = np.arctan2(perp @ e2, perp @ e1)
        u = np.mod(hand * (thx - ph) / TWO_PI, 1.0)
        k = np.round((h - z0) / pitch - u)
        z = np.clip(z0 + pitch * (u + k), z0, z1)
        tp = hand * TWO_PI / pitch                         # theta'(z)
        for _ in range(HELIX_NEWTON):
            th = ph + tp * (z - z0)
            er = np.cos(th)[:, None] * e1 + np.sin(th)[:, None] * e2
            et = -np.sin(th)[:, None] * e1 + np.cos(th)[:, None] * e2
            c = p + z[:, None] * ax + R * er
            c1 = ax + R * tp * et
            c2 = -R * tp * tp * er
            dc = c - P
            g = np.einsum("ij,ij->i", dc, c1)
            gp = np.einsum("ij,ij->i", c1, c1) + np.einsum("ij,ij->i", dc, c2)
            z = np.clip(z - g / gp, z0, z1)
        th = ph + tp * (z - z0)
        er = np.cos(th)[:, None] * e1 + np.sin(th)[:, None] * e2
        et = -np.sin(th)[:, None] * e1 + np.cos(th)[:, None] * e2
        c = p + z[:, None] * ax + R * er
        t = ax + R * tp * et
        t /= np.linalg.norm(t, axis=1)[:, None]
        n1 = -er
        n2 = ax - (t @ ax)[:, None] * t
        n2 /= np.linalg.norm(n2, axis=1)[:, None]
        w = P - c
        beta = np.clip(np.arctan2(np.einsum("ij,ij->i", w, n2), np.einsum("ij,ij->i", w, n1)), -G["ext"], G["ext"])
        m = np.cos(beta)[:, None] * n1 + np.sin(beta)[:, None] * n2
        if not G["rin"] > 0:
            return _finish(P, c + G["rm"] * m, -m)
        return _helix_crest(G, P, d, h, thx, c + G["rm"] * m, -m)
    if code == ANNULUS:
        inpl = d - h[:, None] * ax
        rho = np.linalg.norm(inpl, axis=1)
        ok = rho > 1e-15
        dirn = np.where(ok[:, None], inpl / np.where(ok, rho, 1.0)[:, None], e1)
        rc = np.clip(rho, G["rin"], G["rout"])
        if G["aspan"] < FULL:
            # a sector: outside its angles the closest point is on the
            # nearer radial edge, the projection on that ray clamped
            th = np.arctan2(inpl @ e2, inpl @ e1)
            a = _clamp_angle(th, G["a0"], G["aspan"])
            er = np.cos(a)[:, None] * e1 + np.sin(a)[:, None] * e2
            inside = np.abs(np.mod(th - a + math.pi, TWO_PI) - math.pi) < 1e-15
            t = np.clip(np.einsum("ij,ij->i", inpl, er), G["rin"], G["rout"])
            rc = np.where(inside, rc, t)
            dirn = np.where(inside[:, None], dirn, er)
        q = p + rc[:, None] * dirn
        n = np.broadcast_to(ax, P.shape)
        # an aperture (side -1): the hole's cylinder is free space
        free = (rho < G["rin"]) if G["side"] < 0 else None
        return _finish(P, q, n, free=free)
    if code == RECT:
        uc = np.clip(d @ e1, G["u0"], G["u1"])
        vc = np.clip(d @ e2, G["v0"], G["v1"])
        q = p + uc[:, None] * e1 + vc[:, None] * e2
        return _finish(P, q, np.broadcast_to(ax, P.shape))
    raise ValueError(f"unknown guide code {code}")


def query_many(Gs, P):
    """(sd, cp, n, which) of points P against a body's compiled guides Gs:
    the nearest patch (least |sd|) for each point, its sign (module
    docstring); which = the guide's index (-1 with no guides)."""
    P = np.asarray(P, float).reshape(-1, 3)
    best = np.full(len(P), np.inf)
    sd = np.full(len(P), np.inf)
    cp = np.full((len(P), 3), np.nan)
    nn = np.full((len(P), 3), np.nan)
    which = np.full(len(P), -1, np.int64)
    for i, G in enumerate(Gs):
        s, q, n = query(G, P)
        m = np.abs(s) < best
        best[m] = np.abs(s[m])
        sd[m], cp[m], nn[m], which[m] = s[m], q[m], n[m], i
    return sd, cp, nn, which


def interior(g, m):
    """The guide dict `g` with its patch pulled in by `m` (m of surface)
    from every boundary it has - its ranges along z, round its axis, about
    its tube, in u and v, and between its radii - or None when nothing is
    left.  The patch's interior: within `m` of a boundary the part's next
    face is near (the cut that ends the patch), and a measure made there
    reads that face rather than this one (the design check's class 7: a
    ray into the resin from beside a convex corner leaves through the
    corner's other face).  A range narrower than 2 m is pulled in to its
    middle half (a groove's floor between its two walls: the walls meet
    it in concave corners, which no ray leaves through, and the floor's
    middle is what a cord bears on).  A helix keeps its ends' turns out (whole turns),
    and its wall above the floor by m / groove_radius less; a rim (a
    curve) its arc."""
    g = dict(g)
    k = g["kind"]

    def cut(lo, hi, d):
        d = min(d, (g[hi] - g[lo]) / 4)
        a, b = g[lo] + d, g[hi] - d
        if not b > a:
            return False
        g[lo], g[hi] = a, b
        return True
    if k in ("cylinder", "bore") or (k == "edge" and not g.get("radius_major")):
        if not cut("z0", "z1", m):
            return None
    R = {"cylinder": g.get("radius"), "bore": g.get("radius"), "rim": g.get("radius"),
         "edge": (g.get("radius_major") or 0) + (g.get("radius_minor") or 0),
         "face": g.get("radius_out")}.get(k)
    if "a0" in g and "a1" in g and R:
        if not cut("a0", "a1", m / R):
            return None
    if k == "edge" and g.get("radius_minor") and "b0" in g and "b1" in g:
        if not cut("b0", "b1", m / g["radius_minor"]):
            return None
    if k == "face":
        if "u0" in g:
            if not (cut("u0", "u1", m) and cut("v0", "v1", m)):
                return None
        else:
            if g.get("radius_out") is not None:
                g.setdefault("radius_in", 0.0)
                if not cut("radius_in", "radius_out", m):
                    return None
            else:
                g["radius_in"] = float(g.get("radius_in", 0.0)) + m
    if k == "aperture":
        if g.get("radius_out") is not None:
            if not cut("radius", "radius_out", m):
                return None
        else:
            g["radius"] = g["radius"] + m
    if k == "helix":
        # whole turns (a helix's phase is reckoned from z0: the groove
        # stays where it is only if z0 moves by pitches)
        k = math.ceil((m + g["groove_radius"]) / g["pitch"])
        if not g["z1"] - g["z0"] > 2 * k * g["pitch"]:
            return None
        g["z0"], g["z1"] = g["z0"] + k * g["pitch"], g["z1"] - k * g["pitch"]
        g["extent"] = g["extent"] - min(m / g["groove_radius"], g["extent"] / 2)
    return g


def curvature_radius(G):
    """The guide's least radius of curvature (m; inf for a plane or a
    straight sharp edge) - what its sampling density is set by."""
    code = G["code"]
    if code == CYL:
        return G["r"] if G["r"] > 0 else math.inf
    if code in (TORUS, HELIX):
        return G["rm"] if G["rm"] > 0 else G["r"]
    if code == RIM:
        return G["r"]
    return math.inf


def sample(G, step, along=None):
    """Points on the guide's patch, no further apart than `step` along
    either of its directions, and the patch's outward normal at each (nan
    on a sharp edge, where it has none): (points [N, 3], normals [N, 3]).
    `along` (a helix): the spacing along the groove instead of `step` -
    the groove curves along its length on the drum's radius, not the
    cutter's (check.guides_on_mesh)."""
    code = G["code"]
    p, ax, e1, e2 = G["p"], G["ax"], G["e1"], G["e2"]

    def lin(a, b, length):
        return np.linspace(a, b, max(2, int(math.ceil(abs(length) / step)) + 1))
    if code == CYL:
        R = G["r"]
        hs = lin(G["z0"], G["z1"], G["z1"] - G["z0"])
        span = G["aspan"]
        n_a = max(1 if R == 0 else 2, int(math.ceil(R * span / step)) + 1)
        As = G["a0"] + (np.arange(n_a) * span / n_a if span >= FULL else np.linspace(0, span, n_a))
        H, A = np.meshgrid(hs, As, indexing="ij")
        H, A = H.ravel(), A.ravel()
        er = np.cos(A)[:, None] * e1 + np.sin(A)[:, None] * e2
        X = p + H[:, None] * ax + R * er
        N = G["side"] * er if R > 0 else np.full_like(X, np.nan)
        return X, N
    if code == TORUS:
        R, rho = G["r"], G["rm"]
        n_a = max(2, int(math.ceil((R + rho) * G["aspan"] / step)) + 1)
        As = G["a0"] + (np.arange(n_a) * G["aspan"] / n_a if G["aspan"] >= FULL else np.linspace(0, G["aspan"], n_a))
        Bs = G["b0"] + np.linspace(0, G["bspan"], max(1 if rho == 0 else 2, int(math.ceil(rho * G["bspan"] / step)) + 1))
        A, B = np.meshgrid(As, Bs, indexing="ij")
        A, B = A.ravel(), B.ravel()
        er = np.cos(A)[:, None] * e1 + np.sin(A)[:, None] * e2
        m = np.cos(B)[:, None] * er + np.sin(B)[:, None] * ax
        X = p + R * er + rho * m
        return X, (m if rho > 0 else np.full_like(X, np.nan))
    if code == HELIX:
        R, rho, pitch = G["r"], G["rm"], G["pitch"]
        tp = G["hand"] * TWO_PI / pitch
        length = (G["z1"] - G["z0"]) * math.hypot(1.0, R * tp)
        zs = np.linspace(G["z0"], G["z1"], max(2, int(math.ceil(length / (along or step))) + 1))
        bs = np.linspace(-G["ext"], G["ext"], max(2, int(math.ceil(2 * G["ext"] * rho / step)) + 1))
        Z, Bt = np.meshgrid(zs, bs, indexing="ij")
        Z, Bt = Z.ravel(), Bt.ravel()
        th = G["phase"] + tp * (Z - G["z0"])
        er = np.cos(th)[:, None] * e1 + np.sin(th)[:, None] * e2
        et = -np.sin(th)[:, None] * e1 + np.cos(th)[:, None] * e2
        c = p + Z[:, None] * ax + R * er
        t = ax + R * tp * et
        t /= np.linalg.norm(t, axis=1)[:, None]
        n2 = ax - (t @ ax)[:, None] * t
        n2 /= np.linalg.norm(n2, axis=1)[:, None]
        m = np.cos(Bt)[:, None] * (-er) + np.sin(Bt)[:, None] * n2
        X, N = c + rho * m, -m
        if G["rin"] > 0:
            # the crest (rung G.2): the land midway between turns, and the
            # straight walls from the tube's extent up to it (in the axial
            # section, as the query reckons them)
            Rc, r_e, w_e = G["rin"], R - rho * math.cos(G["ext"]), rho * math.sin(G["ext"])
            th1 = G["phase"] + tp * (zs - G["z0"])
            er1 = np.cos(th1)[:, None] * e1 + np.sin(th1)[:, None] * e2
            mid = zs + pitch / 2 <= G["z1"]
            Xs, Ns = [X, p + (zs[mid] + pitch / 2)[:, None] * ax + Rc * er1[mid]], [N, er1[mid]]
            if Rc > r_e:
                for rr in lin(r_e, Rc, Rc - r_e):
                    for sgn in (-1.0, 1.0):
                        Xs.append(p + (zs + sgn * w_e)[:, None] * ax + rr * er1)
                        Ns.append(np.broadcast_to(-sgn * ax, (len(zs), 3)))
            X, N = np.concatenate(Xs), np.concatenate(Ns)
        return X, N
    if code == ANNULUS:
        rout = G["rout"]
        if rout >= HUGE:
            raise ValueError("an unbounded aperture cannot be sampled: give radius_out")
        rs = lin(G["rin"], rout, rout - G["rin"])
        span = G["aspan"]
        n_a = max(8, int(math.ceil(span * rout / step)))
        As = G["a0"] + (np.arange(n_a) * TWO_PI / n_a if span >= FULL else np.linspace(0, span, n_a + 1))
        Rr, A = np.meshgrid(rs, As, indexing="ij")
        Rr, A = Rr.ravel(), A.ravel()
        X = p + Rr[:, None] * (np.cos(A)[:, None] * e1 + np.sin(A)[:, None] * e2)
        return X, np.broadcast_to(ax, X.shape).copy()
    if code == RIM:
        n_a = max(8, int(math.ceil(G["r"] * G["aspan"] / step)) + 1)
        As = G["a0"] + (np.arange(n_a) * TWO_PI / n_a if G["aspan"] >= FULL else np.linspace(0, G["aspan"], n_a))
        X, ok = rim_curve(G, As)
        X = X[ok]
        return X, np.full_like(X, np.nan)
    if code == RECT:
        us = lin(G["u0"], G["u1"], G["u1"] - G["u0"])
        vs = lin(G["v0"], G["v1"], G["v1"] - G["v0"])
        U, V = np.meshgrid(us, vs, indexing="ij")
        X = p + U.ravel()[:, None] * e1 + V.ravel()[:, None] * e2
        return X, np.broadcast_to(ax, X.shape).copy()
    raise ValueError(f"unknown guide code {code}")


def bound_sphere(G):
    """A sphere (centre, radius) holding every point of compiled guide G's
    patch (rung G.2): the solver's culling (_guide_contact) skips a guide
    whose sphere lies further from a particle than the answer it already
    has (the nearest so far, a seat's band, a crease's reach), since |sd|
    is the distance to a point of the patch and so at least the distance
    to the sphere - the same answer as asking every guide, without the
    query of most of them.  Closed form for every kind but a rim round a
    cylinder (the saddle curve), which takes its curve's samples padded by
    twice their largest spacing (a point of the curve is within half a
    spacing of a sample, the curve's speed between samples within a few
    per cent of its chords'); an unbounded annulus gets an infinite one.
    Padded by 1e-9 of the radius plus a picometre against the float64
    rounding of the test."""
    code, p, ax = G["code"], np.asarray(G["p"], float), np.asarray(G["ax"], float)
    if code == CYL:
        c, R = p + ax * 0.5 * (G["z0"] + G["z1"]), math.hypot(G["r"], 0.5 * (G["z1"] - G["z0"]))
    elif code == TORUS:
        c, R = p, G["r"] + G["rm"]
    elif code == HELIX:
        lo, hi = G["z0"] - G["rm"], G["z1"] + G["rm"]
        rr = G["r"] + G["rm"]
        if G["rin"] > 0.0:
            lo, hi, rr = min(lo, G["u0"]), max(hi, G["u1"]), max(rr, G["rin"])
        c, R = p + ax * 0.5 * (lo + hi), math.hypot(rr, 0.5 * (hi - lo))
    elif code == ANNULUS:
        c, R = p, (math.inf if G["rout"] >= HUGE else G["rout"])
    elif code == RECT:
        e1, e2 = np.asarray(G["e1"], float), np.asarray(G["e2"], float)
        c = p + e1 * 0.5 * (G["u0"] + G["u1"]) + e2 * 0.5 * (G["v0"] + G["v1"])
        R = 0.5 * math.hypot(G["u1"] - G["u0"], G["v1"] - G["v0"])
    elif code == RIM and G["stype"] == 0:
        sn = np.asarray(G["sn"], float)
        cs = float(ax @ sn)
        h0 = float((np.asarray(G["sp"], float) - p) @ sn) / cs
        dh = G["r"] * math.sqrt(max(0.0, 1.0 - cs * cs)) / abs(cs)
        c, R = p + ax * h0, math.hypot(G["r"], dh)
    elif code == RIM:
        a = G["a0"] + np.linspace(0.0, G["aspan"], 4097)
        q, ok = rim_curve(G, a)
        if not ok.any():
            return np.asarray(p, float), 0.0
        step = float(np.linalg.norm(np.diff(q, axis=0), axis=1).max())
        q = q[ok]
        c = 0.5 * (q.min(0) + q.max(0))
        R = float(np.linalg.norm(q - c, axis=1).max()) + 2.0 * step
    else:
        raise ValueError(f"unknown guide code {code}")
    return np.asarray(c, float), (R * (1.0 + 1e-9) + 1e-12 if math.isfinite(R) else math.inf)


# ---------------------------------------------------------------------------
# Warp (float64; for the solver, rung G.2 on)
# ---------------------------------------------------------------------------
_W = None


def warp_impl():
    """The Warp side, built on first use (so importing guides needs no
    Warp): a namespace with GuideW (the record), Hit, guide_query (a
    wp.func), k_guides_nearest (a kernel: points against a body's guides,
    the nearest patch) and to_warp(compiled guides, device) -> array."""
    global _W
    if _W is None:
        from . import _guides_warp
        _W = _guides_warp
    return _W


__all__ = ["compile_guide", "query", "query_many", "sample", "curvature_radius", "default_ref", "warp_impl",
           "rim_curve", "bound_sphere", "CYL", "TORUS", "HELIX", "ANNULUS", "RECT", "RIM", "KINDS", "HELIX_NEWTON", "RIM_SAMPLES",
           "RIM_ROUNDS"]


class GuideQuery(MeshQuery):
    """A body's guides answering proximity.MeshQuery's queries (rung G.2):
    `candidates`, `closest_pairs` and `query` with MeshQuery's meaning, a
    "face" here a guide's index - what a particle on a guided body meets
    in the solver, for the CPU tools and tests that ask it (which
    particles touch a drum's helix: test_G_2_ripple_on_helix).  The guides
    are in the body's frame (as a scene writes them), posed at `position`,
    `quaternion` (x y z w), as MeshQuery.from_trimesh poses a mesh.

    Not for laying a cord (tried at rung G.2, mk2's exporter): a guide is a
    patch of the surface a cord RUNS on, not the part's boundary, and a
    taut relaxation crossing material where no patch is written (a slot's
    side walls, a part's end) is stopped there by nothing - r4's tackle
    laid a drive 0.63 mm into B and C, even with the mesh answering every
    point the guides put inside (`mesh`, kept: a point its guides call
    inside gets the mesh's faces as candidates too).

    A guide is a candidate for a point when the point is within `reach`
    of the guide's bounding box (its samples at `step`, padded by `step`:
    every point of a patch is within one step of a sample).  `contains`
    (MeshQuery's ray parity) has no meaning on open patches: not given.
    (A subclass of MeshQuery - none of its mesh state is built - so the
    tools that take "a MeshQuery, or a trimesh to make one of" take it as
    it is.)"""

    def __init__(self, guides, position=None, quaternion=None, name=None, step=5e-4, mesh=None):
        self.name = name
        self.mesh = mesh
        self.G = [g if isinstance(g, dict) and "code" in g else compile_guide(g) for g in guides]
        self.pos = np.zeros(3) if position is None else np.asarray(position, float)
        self.quat = (0.0, 0.0, 0.0, 1.0) if quaternion is None else tuple(float(v) for v in quaternion)
        self._rot = rotate_rows
        lo, hi = [], []
        for G in self.G:
            X, _ = sample(G, step, along=step if G["code"] == HELIX else None)
            lo.append(X.min(axis=0) - step)
            hi.append(X.max(axis=0) + step)
        self.lo, self.hi = np.array(lo).reshape(-1, 3), np.array(hi).reshape(-1, 3)
        # (world bounding box, as MeshQuery.bbox: the boxes' corners posed)
        lo, hi = (self.lo.min(axis=0), self.hi.max(axis=0)) if len(self.G) else (np.zeros(3), np.zeros(3))
        C = np.array([[a[0], b[1], c[2]] for a in (lo, hi) for b in (lo, hi) for c in (lo, hi)])
        Cw = rotate_rows(self.quat, C) + self.pos
        self.bbox = (Cw.min(axis=0), Cw.max(axis=0))

    def contains(self, P):
        raise NotImplementedError("GuideQuery: guides are open patches, there is no inside to test")

    def segment_hits(self, A, B):
        raise NotImplementedError("GuideQuery: no segment crossings on guides")

    def _body(self, P):
        """World points P in the body's frame."""
        q = self.quat
        return self._rot((-q[0], -q[1], -q[2], q[3]), np.asarray(P, float) - self.pos)

    def candidates(self, P, reach):
        """(point index, guide index) pairs: every guide whose box comes
        within `reach` of a point (reach per point, one for all, or None:
        every guide)."""
        Pb = self._body(np.asarray(P, float).reshape(-1, 3))
        n = len(Pb)
        if reach is None:
            reach = np.full(n, np.inf)
        reach = np.broadcast_to(np.asarray(reach, float), (n,))
        pi, fi = [], []
        for j in range(len(self.G)):
            ok = np.all((Pb >= self.lo[j] - reach[:, None]) & (Pb <= self.hi[j] + reach[:, None]), axis=1)
            k = np.nonzero(ok)[0]
            if len(k):
                pi.append(k)
                fi.append(np.full(len(k), j, np.int64))
        pi = np.concatenate(pi) if pi else np.zeros(0, np.int64)
        fi = np.concatenate(fi) if fi else np.zeros(0, np.int64)
        if self.mesh is not None and len(pi):
            # the points the nearest guide puts inside: the mesh's faces too
            # (offset by the guides' count)
            _, d, side, _ = self.closest_pairs(P, pi, fi)
            best = np.full(n, np.inf)
            sgn = np.ones(n)
            o = np.lexsort((d, pi))
            first = o[np.r_[True, pi[o][1:] != pi[o][:-1]]]
            best[pi[first]] = d[first]
            sgn[pi[first]] = side[first]
            inside = np.nonzero(np.isfinite(best) & (sgn < 0))[0]
            if len(inside):
                mpi, mfi = self.mesh.candidates(np.asarray(P, float).reshape(-1, 3)[inside], reach[inside])
                pi = np.concatenate([pi, inside[mpi]])
                fi = np.concatenate([fi, mfi + len(self.G)])
        if not len(pi):
            return np.zeros(0, np.int64), np.zeros(0, np.int64)
        o = np.lexsort((fi, pi))
        return pi[o], fi[o]

    def closest_pairs(self, P, pi, fi):
        """For each pair, guide fi's closest point to P[pi] (world), its
        distance, its side (+1 free space, -1 inside) and the outward
        direction there - MeshQuery.closest_pairs' (c, d, side, nrm)."""
        P = np.asarray(P, float).reshape(-1, 3)
        m = len(pi)
        c, nrm = np.zeros((m, 3)), np.zeros((m, 3))
        d, side = np.zeros(m), np.ones(m)
        Pb = self._body(P)
        nG = len(self.G)
        mk = np.nonzero(fi >= nG)[0]
        if len(mk):
            cm, dm, sm, nm = self.mesh.closest_pairs(P, pi[mk], fi[mk] - nG)
            cmb = self._body(cm)
            nmb = self._body(nm + self.pos)
            c[mk], d[mk], side[mk], nrm[mk] = cmb, dm, sm, nmb
        for j in np.unique(fi[fi < nG]):
            k = np.nonzero(fi == j)[0]
            s, q, u = query(self.G[j], Pb[pi[k]])
            c[k] = q
            d[k] = np.abs(s)
            side[k] = np.where(s >= 0.0, 1.0, -1.0)
            nrm[k] = u                 # (query's u: outward, whichever side the point is)
        return self._rot(self.quat, c) + self.pos, d, side, self._rot(self.quat, nrm)

    def query(self, P, reach, pairs=None):
        """MeshQuery.query's (signed distance, closest point, outward unit
        direction, guide index) of each point - the nearest guide's."""
        return MeshQuery.query(self, P, reach, pairs)
