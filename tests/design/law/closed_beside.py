"""Make the law-and-contact fixtures under tests/design/law/ (rung AM.15, GitHub #44's item 7).

Run ONCE, by hand, from the repository's root (the standard library only):

    python3 -I tests/design/law/closed_beside.py

The files it writes are committed; no test runs this script or any Python.
#44's scene 27 (a cam dispenser whose cam's law and whose seat's contact both
hold its gate at the lay) is not in the report's attachments, so the pair is
written here from the configuration the report names:

- closed_beside: a gate on a hinge (0.5 kg, its centre of mass 25 mm out), its
  nose resting on a frame's seat (the contact `seated`, mu 0.3) and its cam
  (`Cam`, on an angle table) holding it there through the law `cam` (sense
  <=, mu 0.5), a dwell of 0.5 rad and then a rise that lifts the nose off the
  seat.  Both closed at the lay: the law's gap 0 and the contact's 0.
- closed_beside_open: the same with the seat laid 2 STOP_PAST (2e-6 m) below
  the nose, its one change: the contact open at the lay, by more than the
  rule's STOP_PAST.

Each body with guides has a box mesh its guides lie on (`meshes/`, binary STL,
12 facets), so the start checks pass.  `fixtures.json` (this folder's) lists
both, with the class `law` and the region the WARN names.

Since rung AN.7 (2.0.0) it writes the scene format's version 19, each scene
as Involve's writer writes it (a body's defaults and a drive's stall
fraction written out, indented by one, no newline at the end): the bytes
`involve migrate` made in rung AN.6 of the layout it wrote before.  That
layout's tie (a cord between the frame and a fixed anchor, so that a
tendon scene had one) was a stay, which the migration dropped with the
anchor; version 19 needs no cord.
"""

import json
import os
import struct

HERE = os.path.dirname(os.path.abspath(__file__))
STOP_PAST = 1e-6  # crates/geom/src/consts.rs
L = 0.05  # the nose's distance from the gate's hinge (m)


def box_stl(lo, hi):
    """A box's binary STL, outward-wound (12 facets): tests/design/make.py's."""
    x = (lo[0], hi[0])
    y = (lo[1], hi[1])
    z = (lo[2], hi[2])
    v = [(x[i], y[j], z[k]) for i in (0, 1) for j in (0, 1) for k in (0, 1)]
    quads = [(0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)]
    tris = []
    for a, b, c, d in quads:
        tris += [(a, b, c), (a, c, d)]
    out = bytearray(b"involve design fixture: a box".ljust(80, b" "))
    out += struct.pack("<I", len(tris))
    for t in tris:
        out += struct.pack("<3f", 0.0, 0.0, 0.0)
        for i in t:
            out += struct.pack("<3f", *v[i])
        out += struct.pack("<H", 0)
    return bytes(out)


def scene(gap):
    face = lambda name, p, n, h: {
        "kind": "face", "name": name, "point": p, "normal": n, "u": [0, 1, 0],
        "u0": -h, "u1": h, "v0": -h, "v1": h,
    }
    # each body's defaults written out, as the writer writes them
    at = {"material": "default", "position": [0.0, 0.0, 0.0],
          "quaternion": [0.0, 0.0, 0.0, 1.0]}
    return {
        "involve_scene": 19,
        "bodies": [
            {"name": "Frame", "kind": "fixed", "mesh": "meshes/frame.stl", **at,
             "guides": [face("seat", [L, 0, -gap], [0, 0, 1], 0.005)]},
            {"name": "Cam", "kind": "driven", **at, "position": [0, 0, 0.1],
             "mass": 0.05, "inertia": [[1e-5, 0, 0], [0, 1e-5, 0], [0, 0, 1e-5]],
             "axis": [0, 1, 0]},
            {"name": "Gate", "kind": "hinge", "mesh": "meshes/gate.stl", **at,
             "mass": 0.5, "com": [0.025, 0, 0],
             "inertia": [[1e-6, 0, 0], [0, 1e-5, 0], [0, 0, 1e-5]], "axis": [0, 1, 0],
             "guides": [face("nose", [L, 0, 0], [0, 0, -1], 0.001)]},
        ],
        "drives": [{"body": "Cam", "type": "angle", "angle": [[0, 0], [0.3, 1.0]],
                    "stall_fraction": 0.05}],
        "laws": [{"name": "cam", "body_a": "Cam", "body_b": "Gate", "sense": "<=",
                  "interp": "linear", "point": [0.02, 0, 0], "mu": 0.5,
                  "profile": [[0, 0], [0.5, 0], [1.0, -0.1], [1.5, -0.2]]}],
        "contacts": [{"name": "seated", "body_a": "Gate", "guide_a": "nose",
                      "body_b": "Frame", "guide_b": "seat", "mu": 0.3}],
        "scenario": {"gravity": [0, 0, -9.81], "duration": 0.3, "output_rate": 100},
        "solver": {"step": 0.0005},
        "mesh_deflection": 1e-06,
    }


def write(name, gap):
    d = os.path.join(HERE, name)
    os.makedirs(os.path.join(d, "meshes"), exist_ok=True)
    with open(os.path.join(d, "scene.json"), "w") as f:
        json.dump(scene(gap), f, indent=1)
    with open(os.path.join(d, "meshes", "gate.stl"), "wb") as f:
        f.write(box_stl((-0.002, -0.002, 0.0), (L + 0.001, 0.002, 0.004)))
    with open(os.path.join(d, "meshes", "frame.stl"), "wb") as f:
        f.write(box_stl((L - 0.005, -0.005, -0.01 - gap), (L + 0.005, 0.005, -gap)))


write("closed_beside", 0.0)
write("closed_beside_open", 2 * STOP_PAST)
