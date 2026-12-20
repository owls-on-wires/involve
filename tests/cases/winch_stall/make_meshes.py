"""Derives the winch's drum radius and the cord's end in scene.json, and
writes its two boxes as binary STL files under meshes/ (metres, each in
its body's frame; meshes/ is where `involve pack` puts a scene's meshes,
so the case and its packed example name them alike), rung AF.7 (1.21.1).
Python's standard library only: python3 make_meshes.py.

The scene (rung AF.7, attempt 2): the drum is wound at a `pitch` of the
cord's `diameter`, so its turns lie side by side as the design check's
`drum_capacity` asks.  The model's helix (docs/model.md, "drum") pays rest
length at the helix's radius xs = hypot(r, p / 2 pi) a radian and walks the
take-off p / 2 pi along the axis a radian; the case keeps 1.21.0's answer
(its stall tension, T = EA (sqrt(1 + 2 M / (xs EA)) - 1), from a lever of
R = 8 mm) because both are taken up in the geometry, as a winch's drawing
would: the lever is the cord's centreline radius, so the barrel's `radius`
is r = sqrt(R^2 - (p / 2 pi)^2); and the load hangs plumb under the
take-off at the stall (a zero fleet angle at the working point), so the
end's place along the axis is the take-off's there, found here from the
model's static law (a fixed point: the lay's span depends on it).  Its
height across the axis is -r, the drum's tangent, which the ladder's
`Winch::of` asserts; it asserts the lean's share at the stall too.

The boxes: frame.stl, the pad the load stops under, its underside the
Frame's `stop` face; load.stl, the load, its top the Load's `top` face.
Each lies GAP beside the cord's line (y = -r), not on it, so the cord runs
through neither (docs/model.md, "Stops"); the faces' points, written into
scene.json, are each box's middle."""

import json
import math
import os
import re
import sys

# Rung AN.6 (2.0.0): the scenes this script wrote or read were rewritten by
# `involve migrate` as the scene format's version 19 in the one rewrite of the
# repository's scenes, and this script still speaks the layout of versions 1
# to 18 (`tendons`, `scenario.stops`, `solver.mode`).  It refuses to run until
# it is ported to version 19 (the record's deferred list), rather than write
# scenes the binary refuses or fail half-way on one it can no longer read.
sys.exit(f"{__file__}: written for the scene format's versions 1 to 18; since rung AN.6 its "
         "scenes are version 19, so port it to version 19 before running it")


DIR = os.path.dirname(os.path.abspath(__file__))
SCENE = os.path.join(DIR, "scene.json")
HERE = os.path.join(DIR, "meshes")

# the lever: the cord's centreline radius on the drum, 1.21.0's `radius`
R = 0.008
# each box starts GAP beside the cord's line, WIDE across, 20 mm along x
GAP, WIDE, HALF_X = 0.004, 0.02, 0.01

with open(SCENE) as f:
    text = f.read()
scene = json.loads(text)
bodies = {b["name"]: b for b in scene["bodies"]}
cable = scene["tendons"]["cables"][0]
drum, end = cable["nodes"]
ea = cable["EA"]
pitch = drum["pitch"]
assert pitch >= cable["diameter"], "the turns side by side"
motor = scene["drives"][0]
torque = motor["stall_torque"] * abs(motor["duty"][0][1])
assert all(row[1] == motor["duty"][0][1] for row in motor["duty"]), "a constant duty"
assert drum["axis"] == [1, 0, 0] and drum["ref"] == [0, 0, 1] and drum["point"] == [0, 0, 0]
assert "anchor" not in drum and "z" not in drum
assert bodies["Load"]["axis"] == [0, 0, 1] and "position" not in bodies["Load"]

cz = pitch / (2 * math.pi)
r = math.sqrt(R * R - cz * cz)
# the span along the slide: the drum's tangent at the drum's height, the end at the load's
span = bodies["Drum"]["position"][2] - end["point"][2]
faces = {b: g for b in ("Frame", "Load") for g in bodies[b]["guides"]}
lift = faces["Frame"]["point"][2] - faces["Load"]["point"][2]
# the take-off's angle at the lay: the tangent foot (0, -r, 0) is a quarter turn from
# `ref` toward axis x ref = (0, -1, 0), on the turn nearest `wound`
at = math.pi / 2
psi = at + 2 * math.pi * round((drum["wound"] - at) / (2 * math.pi))
# the stall, plumb: M = xs (T + T^2 / (2 EA)), the span Y = span - lift, its rest length
# l0 = Y / (1 + T / EA), wound phi = (l_lay - l0) / xs since the lay, the end at the
# take-off's place cz (psi + phi), the lay's span l_lay = hypot(cz psi - x, span)
xs = math.hypot(r, cz)
tension = ea * (math.sqrt(1 + 2 * torque / (xs * ea)) - 1)
rest = (span - lift) / (1 + tension / ea)
x = 0.0
for _ in range(100):
    phi = (math.hypot(cz * psi - x, span) - rest) / xs
    x, was = cz * (psi + phi), x
    if x == was:
        break
else:
    raise SystemExit("the end's place did not settle")


def put(pattern, value, text):
    out, n = re.subn(pattern, value, text)
    assert n == 1, pattern
    return out


text = put(r'"radius": [-0-9.e]+', f'"radius": {r!r}', text)
text = put(
    r'("type": "end", "body": "Load", "point": )\[[^]]*\]',
    rf"\g<1>[{x!r}, {-r!r}, 0]",
    text,
)
Y0 = -r + GAP
for body in ("Frame", "Load"):
    g = faces[body]
    text = put(
        rf'("name": "{g["name"]}", "point": )\[[^]]*\]',
        rf"\g<1>[0, {Y0 + WIDE / 2!r}, {g['point'][2]!r}]",
        text,
    )
with open(SCENE, "w") as f:
    f.write(text)


def box(path, lo, hi):
    """An axis-aligned box from corner `lo` to corner `hi` (x, y, z), as a
    binary STL of 12 facets, each wound counter-clockwise seen from
    outside (docs/examples/9-counterweight/make_meshes.py's)."""
    import struct

    xx = (lo[0], hi[0])
    yy = (lo[1], hi[1])
    zz = (lo[2], hi[2])
    c = [(xx[i], yy[j], zz[k]) for i in (0, 1) for j in (0, 1) for k in (0, 1)]
    sides = [
        ((-1, 0, 0), (0b000, 0b001, 0b011, 0b010)),
        ((1, 0, 0), (0b100, 0b110, 0b111, 0b101)),
        ((0, -1, 0), (0b000, 0b100, 0b101, 0b001)),
        ((0, 1, 0), (0b010, 0b011, 0b111, 0b110)),
        ((0, 0, -1), (0b000, 0b010, 0b110, 0b100)),
        ((0, 0, 1), (0b001, 0b101, 0b111, 0b011)),
    ]
    out = bytearray(b"box".ljust(80, b" "))
    out += struct.pack("<I", 2 * len(sides))
    for n, (a, b, cc, d) in sides:
        for tri in ((a, b, cc), (a, cc, d)):
            out += struct.pack("<3f", *n)
            for v in tri:
                out += struct.pack("<3f", *c[v])
            out += struct.pack("<H", 0)
    with open(path, "wb") as f:
        f.write(out)


stop = faces["Frame"]["point"][2]
top = faces["Load"]["point"][2]
# the pad: 20 mm tall over the load, its underside the stop face
box(os.path.join(HERE, "frame.stl"), (-HALF_X, Y0, stop), (HALF_X, Y0 + WIDE, stop + 0.02))
# the load: 40 mm tall, its top the top face
box(os.path.join(HERE, "load.stl"), (-HALF_X, Y0, top - 0.04), (HALF_X, Y0 + WIDE, top))
print(f"scene.json: radius {r!r}, the end at x = {x!r}; meshes/frame.stl, meshes/load.stl written")
