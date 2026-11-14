"""Writes the two boxes of this example as STL files (metres, each in its
body's frame): lever.stl, the lever from its hinge out along +x, and
frame.stl, the pad the lever's tip stops against.  Python's standard
library only: python3 make_meshes.py."""

import math
import struct


def box(path, lo, hi):
    """An axis-aligned box from corner `lo` to corner `hi` (x, y, z), as a
    binary STL of 12 facets, each wound counter-clockwise seen from
    outside."""
    x = (lo[0], hi[0])
    y = (lo[1], hi[1])
    z = (lo[2], hi[2])
    c = [(x[i], y[j], z[k]) for i in (0, 1) for j in (0, 1) for k in (0, 1)]
    # the corners by index ijk; each face as four corners counter-clockwise from outside
    faces = [
        ((-1, 0, 0), (0b000, 0b001, 0b011, 0b010)),
        ((1, 0, 0), (0b100, 0b110, 0b111, 0b101)),
        ((0, -1, 0), (0b000, 0b100, 0b101, 0b001)),
        ((0, 1, 0), (0b010, 0b011, 0b111, 0b110)),
        ((0, 0, -1), (0b000, 0b010, 0b110, 0b100)),
        ((0, 0, 1), (0b001, 0b101, 0b111, 0b011)),
    ]
    out = bytearray(b"box".ljust(80, b" "))
    out += struct.pack("<I", 2 * len(faces))
    for n, (a, b, cc, d) in faces:
        for tri in ((a, b, cc), (a, cc, d)):
            out += struct.pack("<3f", *n)
            for v in tri:
                out += struct.pack("<3f", *c[v])
            out += struct.pack("<H", 0)
    with open(path, "wb") as f:
        f.write(out)


# the lever: 200 mm long, 20 mm square, its hinge on the y axis through its near end's middle
box("lever.stl", (0.0, -0.01, -0.01), (0.2, 0.01, 0.01))
# the pad: its underside where the lever's top far corner is when the lever is 30 degrees up
q = math.radians(30)
under = 0.2 * math.sin(q) + 0.01 * math.cos(q)
box("frame.stl", (0.15, -0.015, under), (0.2, 0.015, 0.12))
print(f"lever.stl, frame.stl written; the pad's underside at z = {under:.7f} m")
