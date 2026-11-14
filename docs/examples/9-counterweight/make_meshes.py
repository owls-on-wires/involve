"""Writes the four boxes of this example as STL files (metres, each in its
body's frame): car.stl and counterweight.stl, the two weights, each with
its origin at its middle; buffer.stl, the buffer under the car, its top
face at its origin; and bracket.stl, the top stop over the
counterweight, its underside at its origin.  Python's standard library
only: python3 make_meshes.py."""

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


# the car and the counterweight: 30 x 30 x 80 mm, each origin at its middle
box("car.stl", (-0.015, -0.015, -0.04), (0.015, 0.015, 0.04))
box("counterweight.stl", (-0.015, -0.015, -0.04), (0.015, 0.015, 0.04))
# the buffer: 30 x 30 x 20 mm under the car, its top face at its origin
box("buffer.stl", (-0.015, -0.015, -0.02), (0.015, 0.015, 0.0))
# the top stop: a bracket 30 x 10 x 20 mm, its underside at its origin; the scene
# places it beside the cord's line, not on it, so the cord does not run through it
box("bracket.stl", (-0.015, -0.005, 0.0), (0.015, 0.005, 0.02))
print("car.stl, counterweight.stl, buffer.stl, bracket.stl written")
