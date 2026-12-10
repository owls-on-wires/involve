"""Writes the winch's two boxes as binary STL files under meshes/ (metres,
each in its body's frame; meshes/ is where `involve pack` puts a scene's
meshes, so the case and its packed example name them alike), rung AF.7
(1.21.1): frame.stl, the pad the load stops
under, its underside the Frame's `stop` face at z = 0.12; and load.stl,
the load, its top the Load's `top` face at z = 0.02.  Each lies beside the
cord's line (y = -0.008, the drum's tangent), not on it, so the cord runs
through neither (docs/model.md, "Stops"); the faces' points are each box's
middle.  Python's standard library only: python3 make_meshes.py."""

import os
import struct

HERE = os.path.join(os.path.dirname(os.path.abspath(__file__)), "meshes")

# the cord's line is y = -R; each box starts GAP beside it, WIDE across
R, GAP, WIDE = 0.008, 0.004, 0.02
Y0 = -R + GAP


def box(path, lo, hi):
    """An axis-aligned box from corner `lo` to corner `hi` (x, y, z), as a
    binary STL of 12 facets, each wound counter-clockwise seen from
    outside (docs/examples/9-counterweight/make_meshes.py's)."""
    x = (lo[0], hi[0])
    y = (lo[1], hi[1])
    z = (lo[2], hi[2])
    c = [(x[i], y[j], z[k]) for i in (0, 1) for j in (0, 1) for k in (0, 1)]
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


# the pad: 20 x 20 x 20 mm over the load, its underside at z = 0.12
box(os.path.join(HERE, "frame.stl"), (-0.01, Y0, 0.12), (0.01, Y0 + WIDE, 0.14))
# the load: 20 x 20 x 40 mm, its top at z = 0.02
box(os.path.join(HERE, "load.stl"), (-0.01, Y0, -0.02), (0.01, Y0 + WIDE, 0.02))
print("meshes/frame.stl, meshes/load.stl written; the faces' middles at y =", Y0 + WIDE / 2)
