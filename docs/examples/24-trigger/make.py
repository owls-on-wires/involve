"""Writes the five parts of this example as binary STL files (metres, each
in its body's frame) and prints what scene.json carries from them: each
moving part's mass, centre of mass and inertia about it, read back from
its own STL at the density of steel, and each coil spring's turns, solid
height and free length from its stiffness by the coil formula.  Python's
standard library only, nothing imported from outside this folder:

    python3 -I make.py [OUT]     (OUT: default this script's folder)

The script is report 0052's scene 101 generator (`make_meshes_101.py`,
with the outline and solid helpers of its `shapes.py` and the cylinder of
its `meshes.py`), re-made here whole (rung AN.15, 2.0.0's item 6): the
same geometry and the same arithmetic in the same order, so the meshes
are that generator's bytes.  What it no longer writes: the `Anchor` block
and the slack stay to it (a scene needs no cord since 2.0.0), the scene
itself (scene.json is the hand-edited source; crates/involve/tests/docs.rs
holds its numbers to these meshes and to the coil formula), and the
clearance table and side-view drawing (`involve check --design`'s
interference rows say where two parts pass into each other).

The parts lie in the x-z plane (x toward the muzzle, z up), every hinge
on an axis along +y, so a positive turn takes +z toward +x.  The hammer's
pivot is the world origin.  Steel, 7850 kg/m^3, throughout.

- frame.stl, the receiver (the fixed body, the housing): two side walls
  joined by the floor (with the trigger's slot) and the breech block (the
  pin's bore and the primer's recess); across the slot the three pivot
  pins (with heads outside the walls), the trigger's stop (a post at the
  slot's front edge), the sear's overtravel stop (a lug over the sear's
  tail), the pin's retainer (a fork above and below the pin's shaft,
  behind its collar), and the seats of the mainspring, the sear spring
  and the trigger's return.
- hammer.stl (a 6 mm plate): a hub on its pin, the tail whose rear face
  is the hook (a radial plane through the pivot), a lobe in front of the
  tail with the strut's seat (a round notch), an arm up to a head with a
  flat strike face and a rounded top, and a spur at the head's rear.
- sear.stl (a 5 mm plate): a hub, a nose arm forward to the hook (its
  front face holds the hook at its top corner), and a tail rearward that
  the trigger's bar lifts and its spring presses down.
- trigger.stl (a 5 mm plate): a hub, a bar rearward and up to a crowned
  pad under the sear's tail, and a blade that runs straight down past the
  stop and the return spring's seat and then curves forward (the finger's
  face).
- pin.stl, the firing pin (a solid of revolution about x): a domed rear
  struck by the hammer, a shaft, a collar with chamfers (its rear on the
  retainer, its front the return spring's seat), and a tapered tip that
  meets the primer.

Each plate is an outline (straight edges, arcs and fillets) extruded
across y with its pivot's bore cut through; the pin is its profile turned
about its axis.  The springs are coils between points (scene.json's
`springs`): the mainspring pushes the hammer's lobe rearward from a seat
in front of and below the pivot, so it turns the hammer forward; the sear
spring presses the sear's tail down from a lug above it; the trigger's
return pushes the blade forward from a lug behind it; the pin's return
lies round the pin between the collar and the breech block.  Each is
steel spring wire, G 79.3 GPa (Shigley's table A-5, carbon steel), its active turns n = G d^4 / (8 D^3 k), D the
mean diameter (the outer less the wire), its solid height (n + 2) d.
"""

import json
import math
import os
import struct
import sys

STEEL = 7850.0
G_WIRE = 79.3e9
MM = 1e-3

# --- geometry (mm, world at the lay) ---
H = (0.0, 0.0)                 # hammer pivot (x, z)
R_PIN = 2.0                    # pivot pins
R_BORE = 2.05                  # the levers' bores on them
R_HUB_H = 5.0
R_HOOK = 10.0                  # the sear's corner C on the hook, below the pivot
R_TIP = 10.6                   # the hook's lower edge: engagement 0.6 mm
STRIKE_ANGLE = 0.6             # rad: the hammer meets the pin's rear here
Z_PIN = 24.0                   # pin axis above the pivot
X_FACE = 4.0                   # strike face's distance in front of the pivot at the strike
FACE_TOP = 30.5                # strike face's top (strike pose), the head's rounded top above it
LOBE_FACE = 3.8               # the lobe's front face, either side of the seat
SEAT_H = (8.2, -5.2)           # the strut's seat (notch centre) on the lobe's front face
R_NOTCH = 0.9
S = (-11.8, -12.1)             # sear pivot: C - S = (11.8, 2.1), 10.09 deg above the hook's normal
R_HUB_S = 4.0
SEAR_ARM = 3.5                 # nose arm depth below C
TAIL_HALF = 2.5
TAIL_LEN = 12.5
BAR_AT = -9.0                  # bar contact on the tail, from the sear pivot (x)
SEAR_STOP_AT = -11.9
SEAR_STOP_GAP = 1.0            # the overtravel lug above the tail's top
SEAR_SPRING_AT = -6.0          # the sear spring's seat on the tail's top
BAR_B = 14.0                   # trigger's bar arm (horizontal, pivot to contact)
BAR_RISE = 8.0                 # contact above the trigger pivot
T = (S[0] + BAR_AT + BAR_B, S[1] - TAIL_HALF - BAR_RISE)
R_HUB_T = 4.0
BLADE_HALF = 3.0
BLADE_STRAIGHT = 16.0          # straight part of the blade below the pivot
BLADE_R = 45.0                 # the blade's curve (centre line), centre forward
BLADE_TURN = math.radians(20)  # the curve's sweep
FINGER = 22.0                  # finger's point below the trigger pivot
TSTOP_Z = -8.0                 # trigger's forward stop on the blade's front
TRET_Z = -10.0                 # return spring's seat on the blade's rear
PAD_CROWN = 4.0                # the bar pad's crown radius
DOME = 3.0                     # the pin's rear: a dome of this radius
PIN_R = 1.5
COLLAR = (8.0, 11.0, 3.0)      # from, to, radius
CHAMFER = 0.3
TIP = (30.5, 32.0, 0.8)        # taper from, tip face at, tip radius
PRIMER_L = 3.0                 # primer's height: the pad's free length
PRIMER_D = 4.45                # small rifle primer's diameter
POCKET_R = 2.35
BORE_R = 1.7
SLOT_W = 9.0                   # between the side walls
WALL_T = 3.0
FLOOR = (-39.0, -36.0)         # floor bottom and top
Y_HAM, Y_SEAR, Y_TRIG = 3.0, 2.5, 2.5   # half thicknesses

# --- springs (steel spring wire, G_WIRE) ---
MAIN = dict(k=3000.0, F=50.0, d=1.1, OD=7.5, L=25.0, tilt=math.radians(30))  # N/m, N, mm, mm, mm
SEARSP = dict(k=800.0, F=4.0, d=0.45, OD=4.0, L=8.0)
TRET = dict(k=1000.0, F=10.0, d=0.6, OD=6.0, L=10.0)
PINRET = dict(k=600.0, F=2.4, d=0.45, OD=4.4)

# ---------------------------------------------------------------- outlines

def arc(c, r, a0, a1, seg=math.radians(6)):
    n = max(1, int(math.ceil(abs(a1 - a0) / seg - 1e-9)))
    return [(c[0] + r * math.cos(a0 + (a1 - a0) * k / n), c[1] + r * math.sin(a0 + (a1 - a0) * k / n))
            for k in range(n + 1)]


def circle(c, r, n=48):
    return [(c[0] + r * math.cos(2 * math.pi * k / n), c[1] + r * math.sin(2 * math.pi * k / n)) for k in range(n)]


def area2(poly):
    return sum(poly[i][0] * poly[(i + 1) % len(poly)][1] - poly[(i + 1) % len(poly)][0] * poly[i][1]
               for i in range(len(poly)))


def ccw(poly):
    return poly if area2(poly) > 0 else poly[::-1]


def fillet(poly, radii, seg=math.radians(6)):
    """Round each corner i of poly with radius radii[i] (a number for all).
    The arc is tangent to both edges; it must fit within half of each edge."""
    n = len(poly)
    if not isinstance(radii, (list, tuple)):
        radii = [radii] * n
    out = []
    for i in range(n):
        p0, p, p1 = poly[i - 1], poly[i], poly[(i + 1) % n]
        r = radii[i]
        if r <= 0:
            out.append(p)
            continue
        d0 = (p0[0] - p[0], p0[1] - p[1])
        d1 = (p1[0] - p[0], p1[1] - p[1])
        l0, l1 = math.hypot(*d0), math.hypot(*d1)
        u0, u1 = (d0[0] / l0, d0[1] / l0), (d1[0] / l1, d1[1] / l1)
        cosang = max(-1.0, min(1.0, u0[0] * u1[0] + u0[1] * u1[1]))
        th = math.acos(cosang)                     # the corner's interior angle between the edges
        t = r / math.tan(th / 2)                   # tangent length from the corner
        if t > 0.5 * min(l0, l1) + 1e-12:
            raise ValueError("fillet %g at corner %d does not fit (tangent %g, edges %g, %g)" % (r, i, t, l0, l1))
        bis = (u0[0] + u1[0], u0[1] + u1[1])
        lb = math.hypot(*bis)
        bis = (bis[0] / lb, bis[1] / lb)
        h = r / math.sin(th / 2)
        c = (p[0] + bis[0] * h, p[1] + bis[1] * h)
        a = (p[0] + u0[0] * t, p[1] + u0[1] * t)
        b = (p[0] + u1[0] * t, p[1] + u1[1] * t)
        aa = math.atan2(a[1] - c[1], a[0] - c[0])
        ab = math.atan2(b[1] - c[1], b[0] - c[0])
        # the short way round from a to b
        da = (ab - aa + math.pi) % (2 * math.pi) - math.pi
        out += arc(c, r, aa, aa + da, seg)
    # drop points that coincide with their neighbour
    clean = []
    for q in out:
        if not clean or math.hypot(q[0] - clean[-1][0], q[1] - clean[-1][1]) > 1e-12:
            clean.append(q)
    if math.hypot(clean[0][0] - clean[-1][0], clean[0][1] - clean[-1][1]) <= 1e-12:
        clean.pop()
    return clean


# ---------------------------------------------------------------- triangulation

def _cross(o, a, b):
    return (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])


def _seg_hit(p1, p2, q1, q2):
    """Proper intersection of two segments (touching at ends does not count)."""
    d1, d2 = _cross(q1, q2, p1), _cross(q1, q2, p2)
    d3, d4 = _cross(p1, p2, q1), _cross(p1, p2, q2)
    return ((d1 > 1e-18 and d2 < -1e-18) or (d1 < -1e-18 and d2 > 1e-18)) and \
           ((d3 > 1e-18 and d4 < -1e-18) or (d3 < -1e-18 and d4 > 1e-18))


def _bridge(outer, hole, others):
    """Join a hole (clockwise) into the outer loop (counter-clockwise) by a
    bridge from the hole's rightmost vertex to the nearest outer vertex it
    sees; returns the merged loop (bridge vertices duplicated)."""
    j = max(range(len(hole)), key=lambda k: (hole[k][0], hole[k][1]))
    hp = hole[j]
    edges = [(outer[k], outer[(k + 1) % len(outer)]) for k in range(len(outer))]
    for h in [hole] + others:
        edges += [(h[k], h[(k + 1) % len(h)]) for k in range(len(h))]
    cands = sorted(range(len(outer)), key=lambda k: math.hypot(outer[k][0] - hp[0], outer[k][1] - hp[1]))
    for i in cands:
        op = outer[i]
        if any(_seg_hit(hp, op, a, b) for a, b in edges):
            continue
        # the bridge must leave op into the polygon's inside (between its two edges)
        prev, nxt = outer[i - 1], outer[(i + 1) % len(outer)]
        convex = _cross(prev, op, nxt) > 0
        s1, s2 = _cross(prev, op, hp) > 0, _cross(op, nxt, hp) > 0
        if (convex and not (s1 and s2)) or (not convex and not (s1 or s2)):
            continue
        return outer[:i + 1] + hole[j:] + hole[:j + 1] + outer[i:]
    raise ValueError("no bridge from the hole to the outline")


def triangulate(outer, holes=()):
    """Ear clipping of a simple polygon (counter-clockwise) with holes; returns
    (points, triangles) with triangles as index triples into points."""
    loop = list(outer)
    hs = [h[::-1] if area2(h) > 0 else list(h) for h in holes]       # holes clockwise
    hs.sort(key=lambda h: -max(p[0] for p in h))
    for k, h in enumerate(hs):
        loop = _bridge(loop, h, hs[k + 1:])
    pts = loop
    idx = list(range(len(pts)))
    tris = []

    def same(p, q):
        return abs(p[0] - q[0]) < 1e-15 and abs(p[1] - q[1]) < 1e-15

    def inside(p, a, b, c):
        if same(p, a) or same(p, b) or same(p, c):
            return False
        return _cross(a, b, p) >= -1e-18 and _cross(b, c, p) >= -1e-18 and _cross(c, a, p) >= -1e-18

    guard = 0
    while len(idx) > 3:
        guard += 1
        if guard > 200000:
            raise ValueError("triangulation failed")
        best = None
        for k in range(len(idx)):
            i0, i1, i2 = idx[k - 1], idx[k], idx[(k + 1) % len(idx)]
            a, b, c = pts[i0], pts[i1], pts[i2]
            cr = _cross(a, b, c)
            if cr <= 1e-18:
                continue
            if any(inside(pts[j], a, b, c) for j in idx if j not in (i0, i1, i2)):
                continue
            # prefer the fattest ear (fewer slivers)
            q = cr / ((b[0] - a[0]) ** 2 + (b[1] - a[1]) ** 2 + (c[0] - b[0]) ** 2 + (c[1] - b[1]) ** 2
                      + (a[0] - c[0]) ** 2 + (a[1] - c[1]) ** 2)
            if best is None or q > best[0]:
                best = (q, k, (i0, i1, i2))
        if best is None:
            raise ValueError("triangulation failed: no ear among %d vertices" % len(idx))
        tris.append(best[2])
        idx.pop(best[1])
    tris.append(tuple(idx))
    return pts, tris


# ---------------------------------------------------------------- solids

def _normal(a, b, c):
    ux, uy, uz = b[0] - a[0], b[1] - a[1], b[2] - a[2]
    vx, vy, vz = c[0] - a[0], c[1] - a[1], c[2] - a[2]
    n = (uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx)
    s = math.sqrt(sum(k * k for k in n)) or 1.0
    return tuple(k / s for k in n)


def _tri(a, b, c):
    return (_normal(a, b, c), (a, b, c))


def _orient(facets):
    """Wind the shell outward (positive volume)."""
    if volume(facets) < 0:
        return [_tri(t[0], t[2], t[1]) for _, t in facets]
    return facets


def extrude(outline, y0, y1, holes=(), frame=None):
    """The outline (x, z) swept along y from y0 to y1, holes cut through.
    frame(x, y, z) -> (X, Y, Z) places it (a rotation or a permutation)."""
    f = frame or (lambda x, y, z: (x, y, z))
    outer = ccw(list(outline))
    pts, tris = triangulate(outer, holes)
    out = []
    for i0, i1, i2 in tris:
        a, b, c = pts[i0], pts[i1], pts[i2]
        # counter-clockwise in (x, z) faces -y: the y0 cap as is, the y1 cap reversed
        out.append(_tri(f(a[0], y0, a[1]), f(b[0], y0, b[1]), f(c[0], y0, c[1])))
        out.append(_tri(f(a[0], y1, a[1]), f(c[0], y1, c[1]), f(b[0], y1, b[1])))
    loops = [outer] + [h[::-1] if area2(h) > 0 else list(h) for h in holes]
    for lp in loops:
        for i in range(len(lp)):
            p, q = lp[i], lp[(i + 1) % len(lp)]
            p0, p1 = f(p[0], y0, p[1]), f(p[0], y1, p[1])
            q0, q1 = f(q[0], y0, q[1]), f(q[0], y1, q[1])
            out.append(_tri(p0, p1, q1))
            out.append(_tri(p0, q1, q0))
    return _orient(out)


def revolve(profile, n=48, axis="x", centre=(0.0, 0.0, 0.0)):
    """A solid of revolution: profile [(h, r)], h along the axis, r its
    distance from it, its first and last points on the axis."""
    if axis == "x":
        def P(h, r, t):
            return (centre[0] + h, centre[1] + r * math.cos(t), centre[2] + r * math.sin(t))
    elif axis == "y":
        def P(h, r, t):
            return (centre[0] + r * math.sin(t), centre[1] + h, centre[2] + r * math.cos(t))
    else:
        def P(h, r, t):
            return (centre[0] + r * math.cos(t), centre[1] + r * math.sin(t), centre[2] + h)
    ts = [2 * math.pi * k / n for k in range(n)]
    out = []
    for (h0, r0), (h1, r1) in zip(profile, profile[1:]):
        for k in range(n):
            t0, t1 = ts[k], ts[(k + 1) % n]
            a, b = P(h0, r0, t0), P(h0, r0, t1)
            c, d = P(h1, r1, t1), P(h1, r1, t0)
            if r0 > 0 and r1 > 0:
                out += [_tri(a, b, c), _tri(a, c, d)]
            elif r0 > 0:
                out.append(_tri(a, b, c))
            elif r1 > 0:
                out.append(_tri(a, c, d))
    return _orient(out)


def _frame(axis):
    axis = axis.lower()
    if axis == "z":
        return (1, 0, 0), (0, 1, 0), (0, 0, 1)
    if axis == "y":
        return (0, 0, 1), (1, 0, 0), (0, 1, 0)
    if axis == "x":
        return (0, 1, 0), (0, 0, 1), (1, 0, 0)
    raise ValueError("axis x, y or z")


def quad(a, b, c, d):
    return [(_normal(a, b, c), (a, b, c)), (_normal(a, c, d), (a, c, d))]


def _pt(c, u, v, w, a, b, h):
    return tuple(c[i] + a * u[i] + b * v[i] + h * w[i] for i in range(3))


def cylinder(axis, centre, r, h0, h1, n=32):
    u, v, w = _frame(axis)
    out = []
    ring = [(r * math.cos(2 * math.pi * k / n), r * math.sin(2 * math.pi * k / n)) for k in range(n)]
    c0 = _pt(centre, u, v, w, 0, 0, h0)
    c1 = _pt(centre, u, v, w, 0, 0, h1)
    for k in range(n):
        a0, b0 = ring[k]
        a1, b1 = ring[(k + 1) % n]
        p00 = _pt(centre, u, v, w, a0, b0, h0)
        p10 = _pt(centre, u, v, w, a1, b1, h0)
        p01 = _pt(centre, u, v, w, a0, b0, h1)
        p11 = _pt(centre, u, v, w, a1, b1, h1)
        out += quad(p00, p10, p11, p01)
        out.append((_normal(c0, p10, p00), (c0, p10, p00)))
        out.append((_normal(c1, p01, p11), (c1, p01, p11)))
    return out


# ---------------------------------------------------------------- mass properties

def volume(facets):
    v = 0.0
    for _, (a, b, c) in facets:
        v += (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0])
              + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6.0
    return v


def mass_props(facets, rho):
    """Mass, centre of mass and inertia tensor about it of the solid the
    closed, outward-wound mesh bounds, at density rho: each facet with the
    origin is a signed tetrahedron (the divergence theorem), its moments
    exact for a linear tetrahedron."""
    V = 0.0
    m1 = [0.0, 0.0, 0.0]
    m2 = [[0.0] * 3 for _ in range(3)]          # int x_i x_j dV
    for _, (a, b, c) in facets:
        v = (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0])
             + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6.0
        V += v
        for i in range(3):
            m1[i] += v * (a[i] + b[i] + c[i]) / 4.0
        for i in range(3):
            for j in range(3):
                s = (2 * (a[i] * a[j] + b[i] * b[j] + c[i] * c[j])
                     + a[i] * b[j] + a[i] * c[j] + b[i] * a[j] + b[i] * c[j] + c[i] * a[j] + c[i] * b[j])
                m2[i][j] += v * s / 20.0
    com = [m1[i] / V for i in range(3)]
    mass = rho * V
    # second moments about the com
    S = [[rho * (m2[i][j] - V * com[i] * com[j]) for j in range(3)] for i in range(3)]
    tr = S[0][0] + S[1][1] + S[2][2]
    inertia = [[(tr - S[i][i]) if i == j else -S[i][j] for j in range(3)] for i in range(3)]
    return mass, com, inertia


def about_axis(mass, com, inertia, point, axis):
    """Moment of inertia about a line (point, unit axis)."""
    n = math.sqrt(sum(a * a for a in axis))
    u = [a / n for a in axis]
    i_c = sum(u[i] * inertia[i][j] * u[j] for i in range(3) for j in range(3))
    d = [com[i] - point[i] for i in range(3)]
    dd = sum(x * x for x in d) - sum(d[i] * u[i] for i in range(3)) ** 2
    return i_c + mass * dd


def read_stl(path):
    with open(path, "rb") as f:
        data = f.read()
    n = struct.unpack_from("<I", data, 80)[0]
    out = []
    for k in range(n):
        vals = struct.unpack_from("<12f", data, 84 + 50 * k)
        out.append((tuple(vals[0:3]), (tuple(vals[3:6]), tuple(vals[6:9]), tuple(vals[9:12]))))
    return out


def edge_check(facets):
    """(edges in one facet only, edges in more than two) over directed edges:
    a closed, consistently wound shell has each edge once each way."""
    from collections import Counter
    cnt = Counter()
    for _, (a, b, c) in facets:
        for p, q in ((a, b), (b, c), (c, a)):
            cnt[(p, q)] += 1
    open_, multi = 0, 0
    for (p, q), k in cnt.items():
        if cnt.get((q, p), 0) != k:
            open_ += 1
        if k > 1:
            multi += 1
    return open_, multi


def write_stl(path, facets, name=b"part"):
    out = bytearray(name.ljust(80, b" "))
    out += struct.pack("<I", len(facets))
    for n, (a, b, c) in facets:
        out += struct.pack("<3f", *n)
        for p in (a, b, c):
            out += struct.pack("<3f", *p)
        out += struct.pack("<H", 0)
    with open(path, "wb") as f:
        f.write(out)



# ---------------------------------------------------------------- the parts

def rot(p, th):
    """A body point (x, z) turned by th about +y."""
    return (p[0] * math.cos(th) + p[1] * math.sin(th), -p[0] * math.sin(th) + p[1] * math.cos(th))


def ang(p, c=(0.0, 0.0)):
    return math.atan2(p[1] - c[1], p[0] - c[0])


def line_circle(p, d, r):
    """The far root t of |p + t d| = r (circle at the origin)."""
    a = d[0] ** 2 + d[1] ** 2
    b = 2 * (p[0] * d[0] + p[1] * d[1])
    c = p[0] ** 2 + p[1] ** 2 - r * r
    t = (-b - math.sqrt(b * b - 4 * a * c)) / (2 * a)
    return (p[0] + t * d[0], p[1] + t * d[1])


class Outline:
    """Points with a fillet radius each; arcs enter as points of radius 0."""
    def __init__(self):
        self.p, self.r = [], []

    def pt(self, p, r=0.0):
        if self.p and math.hypot(p[0] - self.p[-1][0], p[1] - self.p[-1][1]) < 1e-9:
            self.r[-1] = max(self.r[-1], r)
            return
        self.p.append(tuple(p))
        self.r.append(r)

    def arc(self, c, rad, a0, a1, seg=math.radians(5)):
        for q in arc(c, rad, a0, a1, seg):
            self.pt(q)

    def hub(self, c, rad, p0, p1, cw):
        a0, a1 = ang(p0, c), ang(p1, c)
        if cw:
            while a1 > a0:
                a1 -= 2 * math.pi
        else:
            while a1 < a0:
                a1 += 2 * math.pi
        self.arc(c, rad, a0, a1)

    def done(self):
        if math.hypot(self.p[0][0] - self.p[-1][0], self.p[0][1] - self.p[-1][1]) < 1e-9:
            self.p.pop()
            r = self.r.pop()
            self.r[0] = max(self.r[0], r)
        return fillet(self.p, self.r, math.radians(10))


def hammer_outline():
    o = Outline()
    o.pt((0.0, -R_TIP))
    # the lobe's underside stays near the hook edge's radius, so it passes over the sear's nose;
    # its front face is square to the mainspring's line, the strut's notch in it
    md = (math.cos(MAIN["tilt"]), math.sin(MAIN["tilt"]))
    fd = (-md[1], md[0])
    lobe_bot = (R_TIP * math.cos(math.radians(-45)), R_TIP * math.sin(math.radians(-45)))
    o.arc((0, 0), R_TIP, -math.pi / 2, ang(lobe_bot), math.radians(4))
    o.pt(lobe_bot, 0.5)
    o.pt((SEAT_H[0] - LOBE_FACE * fd[0], SEAT_H[1] - LOBE_FACE * fd[1]), 0.4)
    o.pt((SEAT_H[0] - R_NOTCH * fd[0], SEAT_H[1] - R_NOTCH * fd[1]))
    a_n = ang(fd)
    o.arc(SEAT_H, R_NOTCH, a_n + math.pi, a_n, math.radians(10))       # the strut's notch, cut in
    o.pt((SEAT_H[0] + LOBE_FACE * fd[0], SEAT_H[1] + LOBE_FACE * fd[1]), 0.4)
    hub0 = (R_HUB_H * math.cos(math.radians(-5)), R_HUB_H * math.sin(math.radians(-5)))
    o.pt(hub0)
    # arm, head and spur drawn at the strike pose, turned back to the lay
    zf = math.sqrt(R_HUB_H ** 2 - 9.0)
    head = [((3.0, zf), 0), ((3.0, 14.5), 1.2), ((X_FACE, 16.0), 0.4), ((X_FACE, FACE_TOP), 0)]
    top = [(q, 0) for q in arc((X_FACE - 5.0, FACE_TOP), 5.0, 0.0, math.pi, math.radians(5))[1:]]
    spur = [((-11.5, FACE_TOP - 0.7), 0.8), ((-13.4, FACE_TOP - 2.4), 1.0), ((-12.3, FACE_TOP - 4.0), 0.8),
            ((-8.0, FACE_TOP - 5.0), 0), ((-6.0, FACE_TOP - 7.5), 1.5), ((-6.0, 17.5), 0), ((-3.0, 14.0), 1.5),
            ((-3.0, zf), 0)]
    seq = [(rot(q, -STRIKE_ANGLE), r) for q, r in head + top + spur]
    o.hub((0, 0), R_HUB_H, hub0, seq[0][0], False)
    for q, r in seq:
        o.pt(q, r)
    o.hub((0, 0), R_HUB_H, seq[-1][0], (0.0, -R_HUB_H), False)
    o.pt((0.0, -R_HUB_H))
    return o.done()


def sear_outline():
    C = (H[0] - S[0], -R_HOOK - S[1])            # C in the sear's frame
    nd = math.hypot(*C)
    top_hit = (R_HUB_S * C[0] / nd, R_HUB_S * C[1] / nd)
    bot0 = (C[0], C[1] - SEAR_ARM)
    bot_hit = line_circle(bot0, (-C[0], -C[1]), R_HUB_S)
    tx = -math.sqrt(R_HUB_S ** 2 - TAIL_HALF ** 2)
    o = Outline()
    o.pt(C)
    o.pt(bot0, 0.4)
    o.pt(bot_hit)
    o.hub((0, 0), R_HUB_S, bot_hit, (tx, -TAIL_HALF), True)
    o.pt((tx, -TAIL_HALF))
    o.pt((-TAIL_LEN, -TAIL_HALF), 0.6)
    o.pt((-TAIL_LEN, TAIL_HALF), 0.6)
    o.pt((tx, TAIL_HALF))
    o.hub((0, 0), R_HUB_S, (tx, TAIL_HALF), top_hit, True)
    o.pt(top_hit)
    return o.done(), C


def trigger_outline():
    bx = math.sqrt(R_HUB_T ** 2 - BLADE_HALF ** 2)
    cc = (BLADE_R, -BLADE_STRAIGHT)                   # the curve's centre
    o = Outline()
    o.pt((BLADE_HALF, -bx))
    o.arc(cc, BLADE_R - BLADE_HALF, math.pi, math.pi + BLADE_TURN, math.radians(2))
    end_c = (cc[0] + BLADE_R * math.cos(math.pi + BLADE_TURN), cc[1] + BLADE_R * math.sin(math.pi + BLADE_TURN))
    a_front = BLADE_TURN
    o.arc(end_c, BLADE_HALF, a_front, a_front - math.pi, math.radians(10))
    o.arc(cc, BLADE_R + BLADE_HALF, math.pi + BLADE_TURN, math.pi, math.radians(2))
    o.pt((-BLADE_HALF, -bx))
    d = (10.0, -5.0)
    # the pad's top is crowned (radius PAD_CROWN, its apex at the contact point) so the bar
    # touches the sear's tail there as the two levers turn at their different rates
    cc_pad = (-BAR_B, BAR_RISE - PAD_CROWN)
    a_front = math.acos((-12.0 - cc_pad[0]) / PAD_CROWN)
    a_rear = math.acos((-14.4 - cc_pad[0]) / PAD_CROWN)
    pad_front = (-12.0, cc_pad[1] + PAD_CROWN * math.sin(a_front))
    lo_hit = line_circle((-12.0, 5.5), d, R_HUB_T)
    up_hit = line_circle(pad_front, d, R_HUB_T)
    o.hub((0, 0), R_HUB_T, (-BLADE_HALF, -bx), lo_hit, True)
    o.pt(lo_hit)
    o.pt((-12.0, 5.5), 0.5)
    o.pt((-14.4, 5.5), 0.5)
    o.arc(cc_pad, PAD_CROWN, a_rear, a_front, math.radians(3))
    o.pt(up_hit)
    o.hub((0, 0), R_HUB_T, up_hit, (BLADE_HALF, -bx), True)
    tip = (-BAR_B, BAR_RISE)
    # the finger's point on the blade's front face, FINGER below the pivot
    zc = -FINGER - cc[1]
    finger = (cc[0] - math.sqrt((BLADE_R - BLADE_HALF) ** 2 - zc ** 2), -FINGER)
    return o.done(), tip, finger


def pin_profile():
    c0, c1, rc = COLLAR
    e = CHAMFER
    rd = PIN_R - 0.25
    hd = DOME - math.sqrt(DOME ** 2 - rd ** 2)
    dome = [(DOME - math.sqrt(DOME ** 2 - (rd * k / 6) ** 2), rd * k / 6) for k in range(7)]
    return dome + [(hd + 0.25, PIN_R), (c0, PIN_R), (c0, rc - e), (c0 + e, rc), (c1 - e, rc),
            (c1, rc - e), (c1, PIN_R), (TIP[0], PIN_R), (TIP[1], TIP[2]), (TIP[1], 0.0)]


def coil(spec):
    """Turns from the stiffness, the solid height, the stress at the largest force."""
    d, OD, k = spec["d"] * MM, spec["OD"] * MM, spec["k"]
    D = OD - d
    n = G_WIRE * d ** 4 / (8 * D ** 3 * k)
    C = D / d
    Kw = (4 * C - 1) / (4 * C - 4) + 0.615 / C
    return n, (n + 2) * d, D, C, Kw


def scale(poly):
    return [(x * MM, z * MM) for x, z in poly]


def rect(x0, z0, x1, z1):
    return [(x0, z0), (x1, z0), (x1, z1), (x0, z1)]


# ---------------------------------------------------------------- the receiver


def receiver():
    """The receiver's facets: the walls, the lugs, the breech block and the
    pivot pins, in that order (the order is the file's bytes)."""
    Sx, Sz = S
    Tx, Tz = T
    P0 = (X_FACE, Z_PIN)                                  # pin's rear at the lay (world, mm)
    yw = SLOT_W / 2
    main_dir = (math.cos(MAIN["tilt"]), math.sin(MAIN["tilt"]))
    main_b = (SEAT_H[0] + MAIN["L"] * main_dir[0], SEAT_H[1] + MAIN["L"] * main_dir[1])   # receiver seat
    ss_b = (Sx + SEAR_SPRING_AT, Sz + TAIL_HALF + SEARSP["L"])
    tr_b = (Tx - BLADE_HALF - TRET["L"], Tz + TRET_Z)
    wall = fillet([(-42.0, FLOOR[0]), (48.0, FLOOR[0]), (48.0, 31.0), (8.0, 31.0), (8.0, 8.0), (-42.0, 8.0)],
                  [2.0, 2.0, 2.0, 2.0, 3.0, 2.0])
    frame = []
    frame += extrude(scale(wall), yw * MM, (yw + WALL_T) * MM)
    frame += extrude(scale(wall), -(yw + WALL_T) * MM, -yw * MM)
    floor_rear = rect(-42.0, FLOOR[0], Tx - BLADE_HALF - 3.2, FLOOR[1])
    floor_front = rect(Tx + BLADE_HALF + 0.8, FLOOR[0], 48.0, FLOOR[1])
    tstop = rect(Tx + BLADE_HALF, FLOOR[1], Tx + BLADE_HALF + 3.0, Tz + TSTOP_Z + 1.6)
    sstop_z = Sz + TAIL_HALF + SEAR_STOP_GAP
    sstop = rect(Sx + SEAR_STOP_AT - 1.5, sstop_z, Sx + SEAR_STOP_AT + 1.5, sstop_z + 3.0)
    ss_lug = rect(ss_b[0] - 2.5, ss_b[1], ss_b[0] + 2.5, ss_b[1] + 3.0)
    tr_lug = rect(tr_b[0] - 3.0, FLOOR[1], tr_b[0], tr_b[1] + 3.0)
    nrm = (-main_dir[1], main_dir[0])
    main_lug = [(main_b[0] + a * main_dir[0] + b * nrm[0], main_b[1] + a * main_dir[1] + b * nrm[1])
                for a, b in ((0, -4.5), (3, -4.5), (3, 4.5), (0, 4.5))]
    ret_x = P0[0] + COLLAR[0]
    ret_up = rect(ret_x - 3.0, P0[1] + PIN_R + 0.3, ret_x, 30.0)
    ret_dn = rect(ret_x - 3.0, 18.0, ret_x, P0[1] - PIN_R - 0.3)
    for poly in (floor_rear, floor_front, tstop, sstop, ss_lug, tr_lug, main_lug, ret_up, ret_dn):
        frame += extrude(scale(poly), -yw * MM, yw * MM)
    # the breech block: a square section along x with the pin's bore, then the primer's recess, then solid
    bb_x = (30.0, 38.5, 41.5, 44.0)
    sq = [(-yw * MM, (Z_PIN - 7.0) * MM), (yw * MM, (Z_PIN - 7.0) * MM), (yw * MM, (Z_PIN + 7.0) * MM),
          (-yw * MM, (Z_PIN + 7.0) * MM)]

    def along_x(a, s, b):
        return (s, a, b)
    for (x0, x1), hole in (((bb_x[0], bb_x[1]), BORE_R), ((bb_x[1], bb_x[2]), POCKET_R), ((bb_x[2], bb_x[3]), None)):
        holes = [circle((0.0, Z_PIN * MM), hole * MM, 48)] if hole else []
        frame += extrude(sq, x0 * MM, x1 * MM, holes=holes, frame=along_x)
    for c in (H, S, T):                                                                  # pivot pins, heads outside
        frame += cylinder("y", (c[0] * MM, 0.0, c[1] * MM), R_PIN * MM, -yw * MM, yw * MM)
        frame += cylinder("y", (c[0] * MM, 0.0, c[1] * MM), 3.0 * MM, (yw + WALL_T) * MM, (yw + WALL_T + 1.0) * MM)
        frame += cylinder("y", (c[0] * MM, 0.0, c[1] * MM), 3.0 * MM, -(yw + WALL_T + 1.0) * MM, -(yw + WALL_T) * MM)
    return frame


# ---------------------------------------------------------------- main


def main():
    out = sys.argv[1] if len(sys.argv) > 1 else os.path.dirname(os.path.abspath(__file__))
    os.makedirs(out, exist_ok=True)
    ham = hammer_outline()
    sear, _ = sear_outline()
    trig, _, _ = trigger_outline()
    hole = [circle((0.0, 0.0), R_BORE * MM, 40)]
    meshes = {
        "frame.stl": receiver(),
        "hammer.stl": extrude(scale(ham), -Y_HAM * MM, Y_HAM * MM, holes=hole),
        "sear.stl": extrude(scale(sear), -Y_SEAR * MM, Y_SEAR * MM, holes=hole),
        "trigger.stl": extrude(scale(trig), -Y_TRIG * MM, Y_TRIG * MM, holes=hole),
        "pin.stl": revolve([(h * MM, r * MM) for h, r in pin_profile()], 64, "x"),
    }
    props = {}
    for name, facets in meshes.items():
        path = os.path.join(out, name)
        write_stl(path, facets)
        back = read_stl(path)
        oe, _ = edge_check(back)
        print("%-12s %5d facets  volume %.6g m^3  open edges %d" % (name, len(back), volume(back), oe))
        props[name] = mass_props(back, STEEL)

    # each moving part as scene.json carries it: the mass and the centre to six figures, the
    # inertia about the centre to five, a product under 1e-14 kg m^2 (the mirror plane's) as 0
    print("the moving parts (steel, %g kg/m^3), as scene.json carries them:" % STEEL)
    for body, mesh in (("Hammer", "hammer.stl"), ("Sear", "sear.stl"), ("Trigger", "trigger.stl"),
                       ("FiringPin", "pin.stl")):
        m, c, i = props[mesh]
        fields = {"mass": float("%.6g" % m), "com": [float("%.6g" % x) if abs(x) > 1e-12 else 0.0 for x in c],
                  "inertia": [[float("%.5g" % x) if abs(x) > 1e-14 else 0.0 for x in row] for row in i]}
        print("  %-9s %s" % (body, json.dumps(fields)))
        if body != "FiringPin":
            print("            about its pivot (y): %.6g kg m^2" % about_axis(m, c, i, (0, 0, 0), (0, 1, 0)))

    # each coil from its stiffness: laid L at the force F, so free L + F / k; the pin's return
    # lies from the collar's front (the pin's x 11 mm) to the breech block's rear (x 30 mm)
    PINRET["L"] = 30.0 - (X_FACE + COLLAR[1])
    print("the springs (steel spring wire, G %.4g Pa), as scene.json carries them:" % G_WIRE)
    for name, spec in (("mainspring", MAIN), ("sear_spring", SEARSP), ("trigger_return", TRET),
                       ("pin_return", PINRET)):
        n, solid, D, C, Kw = coil(spec)
        L0 = spec["L"] * MM + spec["F"] / spec["k"]
        tau = 8 * spec["F"] * D * Kw / (math.pi * (spec["d"] * MM) ** 3)
        fields = {"stiffness": spec["k"], "rest_length": round(L0, 7),
                  "min_length": round(math.ceil(solid / MM * 100) / 100 * MM, 7), "max_length": round(L0, 7),
                  "diameter": round(spec["OD"] * MM, 9), "wire_diameter": round(spec["d"] * MM, 9), "turns": round(n, 2)}
        print("  %-15s D %.2f mm, C %.2f, n %.3f turns, solid %.3f mm, laid %.3f mm at %.3g N, stress %.0f MPa"
              % (name, D / MM, C, n, solid / MM, spec["L"], spec["F"], tau / 1e6))
        print("                  %s" % json.dumps(fields))


if __name__ == "__main__":
    main()
