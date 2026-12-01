"""Writes core.stl, this example's core: the stack the sheath lies on, a
round bar of the guide's radius, 13.6743 mm, from z = 0 to the tip's
reach at the stroke's last pose, 432.48 mm, on the z axis of its body's
frame, drawn as a prism of SIDES flat sides (metres, a binary STL).
Python's standard library only: python3 make_core.py.  It prints the
chordal deflection the sides make, the most the true circle stands off a
flat side, which the scene's mesh_deflection must be at least."""

import math
import struct

RADIUS = 0.0136743
Z0 = 0.0
# the tip's reach at the last pose: 0.168 + 0.3 x 0.8816 (scene.json's Tip and its table)
Z1 = 0.168 + 0.3 * 0.8816
SIDES = 256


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


def ring(z):
    """The prism's corners at height z along the axis, turning positively about +z."""
    out = []
    for k in range(SIDES):
        a = 2 * math.pi * k / SIDES
        out.append((RADIUS * math.cos(a), RADIUS * math.sin(a), z))
    return out


lo, hi = ring(Z0), ring(Z1)
facets = []
for k in range(SIDES):
    j = (k + 1) % SIDES
    # a side: seen from outside, lo[k] -> lo[j] -> hi[j] runs counter-clockwise
    facets.append(facet(lo[k], lo[j], hi[j]))
    facets.append(facet(lo[k], hi[j], hi[k]))
    # the two ends, fanned from their centres
    facets.append(facet((0.0, 0.0, Z0), lo[j], lo[k]))
    facets.append(facet((0.0, 0.0, Z1), hi[k], hi[j]))
with open("core.stl", "wb") as f:
    f.write(b"core".ljust(80, b" ") + struct.pack("<I", len(facets)) + b"".join(facets))
deflection = RADIUS * (1 - math.cos(math.pi / SIDES))
print(f"core.stl written: {len(facets)} facets; the sides stand {deflection:.3e} m inside the circle")
