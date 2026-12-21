"""Writes drum.stl, the loads fixture's modelled drum (rung AN.11): a solid
of revolution about the y axis, its middle at the origin of its body's
frame (metres, a binary STL).  Its profile is a core of CORE radius between
two flanges of FLANGE radius, the flanges' inner faces at +-INNER and their
outer at +-OUTER, so the barrel the scene's drum node draws (radius 10 mm
less half the cord, `length` 30 mm) sits on the core between the flanges,
where a modelled drum's winding is.  Python's standard library only:
python3 make_drum.py, from this folder."""

import math
import struct

CORE = 0.008
FLANGE = 0.016
INNER = 0.018
OUTER = 0.021
SIDES = 64

# (y, r) from one end to the other: the profile turned about +y
PROFILE = [(-OUTER, FLANGE), (-INNER, FLANGE), (-INNER, CORE), (INNER, CORE), (INNER, FLANGE), (OUTER, FLANGE)]


def facet(a, b, c):
    """One facet a, b, c with its normal, wound counter-clockwise from outside."""
    u = [b[i] - a[i] for i in range(3)]
    v = [c[i] - a[i] for i in range(3)]
    n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]
    size = math.sqrt(sum(x * x for x in n))
    out = struct.pack("<3f", *(x / size for x in n))
    for p in (a, b, c):
        out += struct.pack("<3f", *p)
    return out + struct.pack("<H", 0)


def ring(y, r):
    """The corners at height y and radius r, turning positively about +y."""
    return [(r * math.sin(2 * math.pi * k / SIDES), y, r * math.cos(2 * math.pi * k / SIDES)) for k in range(SIDES)]


facets = []
rings = [ring(y, r) for y, r in PROFILE]
for lo, hi in zip(rings, rings[1:]):
    for k in range(SIDES):
        j = (k + 1) % SIDES
        # outward: from the axis, and toward -y at a face where r grows with y
        facets.append(facet(lo[k], hi[j], hi[k]))
        facets.append(facet(lo[k], lo[j], hi[j]))
for y, rg, sign in ((PROFILE[0][0], rings[0], -1), (PROFILE[-1][0], rings[-1], 1)):
    c = (0.0, y, 0.0)
    for k in range(SIDES):
        j = (k + 1) % SIDES
        facets.append(facet(c, rg[k], rg[j]) if sign > 0 else facet(c, rg[j], rg[k]))
with open("drum.stl", "wb") as f:
    f.write(b"involve e2e loads fixture: drum".ljust(80, b" "))
    f.write(struct.pack("<I", len(facets)))
    f.write(b"".join(facets))
print(f"drum.stl: {len(facets)} facets, chordal deflection {FLANGE * (1 - math.cos(math.pi / SIDES)):.3g} m")
