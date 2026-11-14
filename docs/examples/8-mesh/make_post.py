"""Writes post.stl, this example's post: a round bar 30 mm across and
30 mm long on the y axis, its middle at the origin of its body's frame,
drawn as a prism of SIDES flat sides (metres, a binary STL).  Python's
standard library only: python3 make_post.py.  It prints the chordal
deflection the sides make, the most the true circle stands off a flat
side, which the scene's mesh_deflection must be at least."""

import math
import struct

RADIUS = 0.015
HALF_LENGTH = 0.015
SIDES = 128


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


def ring(y):
    """The prism's corners at height y along the axis, turning positively about +y."""
    out = []
    for k in range(SIDES):
        a = 2 * math.pi * k / SIDES
        # a positive turn about +y takes +z toward +x
        out.append((RADIUS * math.sin(a), y, RADIUS * math.cos(a)))
    return out


lo, hi = ring(-HALF_LENGTH), ring(HALF_LENGTH)
facets = []
for k in range(SIDES):
    j = (k + 1) % SIDES
    # a side: seen from outside, lo[k] -> lo[j] -> hi[j] runs counter-clockwise
    facets.append(facet(lo[k], lo[j], hi[j]))
    facets.append(facet(lo[k], hi[j], hi[k]))
    # the two ends, fanned from their centres
    facets.append(facet((0.0, -HALF_LENGTH, 0.0), lo[j], lo[k]))
    facets.append(facet((0.0, HALF_LENGTH, 0.0), hi[k], hi[j]))
with open("post.stl", "wb") as f:
    f.write(b"post".ljust(80, b" ") + struct.pack("<I", len(facets)) + b"".join(facets))
deflection = RADIUS * (1 - math.cos(math.pi / SIDES))
print(f"post.stl written: {len(facets)} facets; the sides stand {deflection:.3e} m inside the circle")
