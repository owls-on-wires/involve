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
"""

import json
import os
import struct
import sys

# Rung AN.6 (2.0.0): the scenes this script wrote or read were rewritten by
# `involve migrate` as the scene format's version 19 in the one rewrite of the
# repository's scenes, and this script still speaks the layout of versions 1
# to 18 (`tendons`, `scenario.stops`, `solver.mode`).  It refuses to run until
# it is ported to version 19 (the record's deferred list), rather than write
# scenes the binary refuses or fail half-way on one it can no longer read.
sys.exit(f"{__file__}: written for the scene format's versions 1 to 18; since rung AN.6 its "
         "scenes are version 19, so port it to version 19 before running it")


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
    return {
        "involve_scene": 16,
        "mesh_deflection": 1e-06,
        "bodies": [
            {"name": "Anchor", "kind": "fixed", "position": [0, 0.5, 0]},
            {"name": "Frame", "kind": "fixed", "mesh": "meshes/frame.stl",
             "guides": [face("seat", [L, 0, -gap], [0, 0, 1], 0.005)]},
            {"name": "Cam", "kind": "driven", "position": [0, 0, 0.1], "axis": [0, 1, 0],
             "mass": 0.05, "inertia": [[1e-5, 0, 0], [0, 1e-5, 0], [0, 0, 1e-5]]},
            {"name": "Gate", "kind": "hinge", "axis": [0, 1, 0], "mesh": "meshes/gate.stl",
             "mass": 0.5, "com": [0.025, 0, 0],
             "inertia": [[1e-6, 0, 0], [0, 1e-5, 0], [0, 0, 1e-5]],
             "guides": [face("nose", [L, 0, 0], [0, 0, -1], 0.001)]},
        ],
        "drives": [{"body": "Cam", "type": "angle", "angle": [[0, 0], [0.3, 1.0]]}],
        "scenario": {
            "gravity": [0, 0, -9.81], "duration": 0.3, "output_rate": 100,
            "contacts": [{"name": "seated", "body_a": "Gate", "guide_a": "nose",
                          "body_b": "Frame", "guide_b": "seat", "mu": 0.3}],
        },
        "solver": {"mode": "tendon"},
        "tendons": {
            "cables": [{"name": "tie", "EA": 2000, "diameter": 0.001, "slack": 0.05,
                        "nodes": [{"type": "end", "body": "Frame", "point": [0, 0, 0.1]},
                                  {"type": "end", "body": "Anchor", "point": [0, 0, 0.1]}]}],
            "laws": [{"name": "cam", "body_a": "Cam", "body_b": "Gate", "sense": "<=",
                      "interp": "linear", "point": [0.02, 0, 0], "mu": 0.5,
                      "profile": [[0, 0], [0.5, 0], [1.0, -0.1], [1.5, -0.2]]}],
            "settings": {"step": 0.0005},
        },
    }


def write(name, gap):
    d = os.path.join(HERE, name)
    os.makedirs(os.path.join(d, "meshes"), exist_ok=True)
    with open(os.path.join(d, "scene.json"), "w") as f:
        json.dump(scene(gap), f, indent=1)
        f.write("\n")
    with open(os.path.join(d, "meshes", "gate.stl"), "wb") as f:
        f.write(box_stl((-0.002, -0.002, 0.0), (L + 0.001, 0.002, 0.004)))
    with open(os.path.join(d, "meshes", "frame.stl"), "wb") as f:
        f.write(box_stl((L - 0.005, -0.005, -0.01 - gap), (L + 0.005, 0.005, -gap)))


write("closed_beside", 0.0)
write("closed_beside_open", 2 * STOP_PAST)
