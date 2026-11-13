"""Make the design check's fixtures under tests/design/ (GOAL.md, rung V.7).

Run ONCE, by hand, from the repository's root (the standard library only):

    python3 -I tests/design/make.py

The files it writes are committed; no test runs this script or any Python.
For each class of the design check, a scene that triggers it and the same
scene a step on the safe side of the threshold (GOAL.md's V.7 scope:
"each class with a scene that triggers it and a scene that just does
not").  `fixtures.json` lists each scene with the class and the level the
check must give it (`REFUSE`, `WARN`, or `none`: no finding of that class);
the test is `crates/involve/tests/design.rs`.

Every scene is small: a cord of 0.5 mm from a fixed body to a slide (a
"Load" that the cord's last span points along, so the route is the same at
every pose of the stroke unless a drive moves it), the parts as boxes, no
gravity unless the fixture is about gravity.  Each threshold the fixture
straddles is the check's own (crates/design): a number here is the
threshold plus or less a step, the step stated beside it.
"""

import copy
import json
import math
import os
import struct

HERE = os.path.dirname(os.path.abspath(__file__))

# the cord every fixture uses: 0.5 mm, so r = 0.25 mm
DIAMETER = 0.0005
R = DIAMETER / 2
# crates/design: CORD_CLEARANCE (m), ANGLE_NEAR (deg), the capstan's ln 1e4
CORD_CLEARANCE = 1e-4
ANGLE_NEAR = 5.0
CAPSTAN = math.log(1e4)

BODY = {
    "name": None,
    "kind": "fixed",
    "mesh": None,
    "material": "default",
    "position": [0.0, 0.0, 0.0],
    "quaternion": [0.0, 0.0, 0.0, 1.0],
    "mass": None,
    "com": None,
    "inertia": None,
    "density": None,
    "axis": None,
    "samples": None,
    "grooves": [],
    "sample_subset": None,
    "sample_margin": None,
    "play": 0.0,
    "joint_point": None,
    "tilt": None,
    "wrap": True,
    "guides": [],
}

SOLVER = {"mode": "tendon"}


def body(name, kind="fixed", **kw):
    b = copy.deepcopy(BODY)
    b["name"] = name
    b["kind"] = kind
    b.update(kw)
    return b


def load(position, axis, mass=0.1):
    """The slide the cord ends on, its axis along the cord's last span."""
    n = math.sqrt(sum(a * a for a in axis))
    return body("Load", "slide", position=list(position),
                axis=[a / n for a in axis], mass=mass)


def cable(nodes, name="cord", **kw):
    c = {"name": name, "EA": 2000.0, "diameter": DIAMETER,
         "material": "cord", "nodes": nodes}
    c.update(kw)
    return c


def end(b, p):
    return {"type": "end", "body": b, "point": list(p)}


def scene(bodies, cables, drives=(), stops=(), gravity=(0.0, 0.0, 0.0),
          duration=0.02, friction=(), acknowledged=()):
    return {
        "involve_scene": 3,
        "friction": list(friction),
        "bodies": bodies,
        "cables": [],
        "drives": list(drives),
        "scenario": {
            "gravity": list(gravity),
            "duration": duration,
            "output_rate": 200.0,
            "loads": [],
            "expect": [],
            "taut": [],
            "stops": list(stops),
        },
        "solver": SOLVER,
        "mesh_deflection": 1e-06,
        "min_wall": None,
        "design_check": False,
        "acknowledged": list(acknowledged),
        "tendons": {"cables": cables, "settings": {"step": 0.001}},
    }


def box_stl(lo, hi):
    """A box's binary STL, outward-wound (12 facets)."""
    x = (lo[0], hi[0])
    y = (lo[1], hi[1])
    z = (lo[2], hi[2])
    v = [(x[i], y[j], z[k]) for i in (0, 1) for j in (0, 1) for k in (0, 1)]
    # the vertex index of (i, j, k) is 4 i + 2 j + k
    quads = [
        (0, 1, 3, 2),  # x = lo
        (4, 6, 7, 5),  # x = hi
        (0, 4, 5, 1),  # y = lo
        (2, 3, 7, 6),  # y = hi
        (0, 2, 6, 4),  # z = lo
        (1, 5, 7, 3),  # z = hi
    ]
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


FIXTURES = []


def write(rel, sc, cls, want, why, meshes=None):
    d = os.path.join(HERE, rel)
    os.makedirs(d, exist_ok=True)
    with open(os.path.join(d, "scene.json"), "w") as f:
        json.dump(sc, f, indent=1)
        f.write("\n")
    for name, data in (meshes or {}).items():
        with open(os.path.join(d, name), "wb") as f:
            f.write(data)
    FIXTURES.append({"scene": rel + "/scene.json", "class": cls,
                     "want": want, "why": why})


def straight(block_gap):
    """A vertical cord at x = 0 beside a 10 mm block whose near face is
    `block_gap` from the cord's centre line."""
    bodies = [
        body("Top"),
        body("Block", mesh="Block.stl"),
        load([0.0, 0.0, -0.05], [0, 0, -1]),
    ]
    c = cable([end("Top", [0, 0, 0.05]), end("Load", [0, 0, 0])])
    m = {"Block.stl": box_stl((block_gap, -0.005, -0.005),
                              (block_gap + 0.01, 0.005, 0.005))}
    return scene(bodies, [c]), m


def cord_clearance():
    step = 1e-5  # 10 um either side of each threshold
    sc, m = straight(R - 2 * step)
    write("cord_clearance/touch", sc, "cord_clearance", "REFUSE",
          "the centre line 20 um nearer the block than the cord's radius", m)
    sc, m = straight(R + CORD_CLEARANCE - step)
    write("cord_clearance/near", sc, "cord_clearance", "WARN",
          "10 um inside the radius + the 0.1 mm clearance", m)
    sc, m = straight(R + CORD_CLEARANCE + step)
    write("cord_clearance/clear", sc, "cord_clearance", "none",
          "10 um outside the radius + the clearance", m)
    # the same, acknowledged: NOTED, never refused
    sc, m = straight(R - 2 * step)
    sc["acknowledged"] = [{"region": "cord_clearance:cord/segment 0/Bl?ck",
                           "reason": "the block is a fixture's"}]
    write("cord_clearance/acknowledged", sc, "cord_clearance", "NOTED",
          "the touch, its finding acknowledged by a pattern", m)


def pulley(radius, arc_deg=180.0, mu=None, turns=None, anchor=None, **cab):
    """A cord over a wrap of `radius` on a fixed post (axis y, at the
    origin), coming up at x = -radius (from `anchor`, x-z, when given) and
    leaving after `arc_deg` of arc."""
    th = math.radians(arc_deg)
    # the circle in x-z: the tangent point at angle phi over the top from
    # -x, the cord's direction there (sin phi, 0, cos phi)
    tp = (-radius * math.cos(th), 0.0, radius * math.sin(th))
    d = (math.sin(th), 0.0, math.cos(th))
    far = [tp[i] + 0.05 * d[i] for i in range(3)]
    w = {"type": "wrap", "body": "Post", "point": [0, 0, 0],
         "axis": [0.0, 1.0, 0.0], "radius": radius}
    if turns is not None:
        w["turns"] = turns
    bodies = [body("Anchor"), body("Post", material="post"), load(far, d)]
    a = anchor or (-radius, -0.05)
    c = cable([end("Anchor", [a[0], 0, a[1]]), w, end("Load", [0, 0, 0])],
              **cab)
    # the wrap's mu is the friction table's, cord on post
    friction = [] if mu is None else [["cord", "post", mu]]
    return scene(bodies, [c], friction=friction)


def bend_radius():
    # the default minimum: 2 x diameter = 1 mm; 10 um either side
    write("bend_radius/below_default", pulley(2 * DIAMETER - 1e-5),
          "bend_radius", "WARN", "a wrap 10 um under the default 2 x diameter")
    write("bend_radius/at_default", pulley(2 * DIAMETER + 1e-5),
          "bend_radius", "none", "a wrap 10 um over the default")
    # a declared minimum of 1.5 mm
    write("bend_radius/below_declared",
          pulley(1.5e-3 - 1e-5, min_bend_radius=1.5e-3), "bend_radius",
          "REFUSE", "a wrap 10 um under the cable's declared minimum")
    write("bend_radius/at_declared",
          pulley(1.5e-3 + 1e-5, min_bend_radius=1.5e-3), "bend_radius",
          "none", "a wrap 10 um over the declared minimum")


def wrap_angle():
    # the cord's fixed end beside the post, 1 % inside its circle and 1 %
    # outside it
    write("wrap_angle/inside", pulley(0.002, anchor=(-0.99 * 0.002, 0.0)),
          "wrap_angle", "REFUSE", "the cord's end 1 % inside the wrap's circle")
    write("wrap_angle/outside", pulley(0.002, anchor=(-1.01 * 0.002, 0.0)),
          "wrap_angle", "none", "the cord's end 1 % outside the wrap's circle")
    write("wrap_angle/small", pulley(0.002, arc_deg=ANGLE_NEAR - 0.5),
          "wrap_angle", "WARN", "an arc half a degree under 5 deg")
    write("wrap_angle/enough", pulley(0.002, arc_deg=ANGLE_NEAR + 0.5),
          "wrap_angle", "none", "an arc half a degree over 5 deg")


def bent_via(bend_deg):
    """A cord through a via at the origin on a fixed plate, turned by
    `bend_deg` (0 straight on, 180 straight back) in the x-z plane."""
    b = math.radians(bend_deg)
    d = (math.cos(b), 0.0, math.sin(b))
    far = [0.05 * x for x in d]
    bodies = [body("Anchor"), body("Plate"), load(far, d)]
    c = cable([end("Anchor", [-0.05, 0, 0]),
               {"type": "via", "body": "Plate", "point": [0, 0, 0]},
               end("Load", [0, 0, 0])])
    return scene(bodies, [c])


def via_angle():
    write("via_angle/fold", bent_via(180.0 - 0.5), "via_angle", "REFUSE",
          "a via that turns the cord back on itself: half a degree from 180")
    write("via_angle/hairpin", bent_via(180.0 - 1.5), "via_angle", "WARN",
          "1.5 deg from 180: outside the fold, inside the 5 deg hairpin band")
    write("via_angle/slight", bent_via(ANGLE_NEAR - 0.5), "via_angle",
          "WARN", "a via that turns the cord half a degree under 5 deg")
    write("via_angle/turning", bent_via(ANGLE_NEAR + 0.5), "via_angle",
          "none", "half a degree over 5 deg")


def capstan():
    # 180 deg of arc and 2 whole turns: theta = 5 pi; mu theta straddles
    # ln 1e4 by 1 %
    th = 5 * math.pi
    write("capstan/high", pulley(0.002, mu=1.01 * CAPSTAN / th, turns=2),
          "capstan", "WARN", "mu theta 1 % over ln 1e4")
    write("capstan/within", pulley(0.002, mu=0.99 * CAPSTAN / th, turns=2),
          "capstan", "none", "mu theta 1 % under ln 1e4")


def drum(turn_to, wound=4 * 2 * math.pi):
    """A cord paid off a drum (radius 6 mm, pitch 1.2 mm, `wound` rad on
    it, anchored at 0) by a drive that turns the drum to `turn_to` rad
    over the run (positive pays out)."""
    radius, pitch = 0.006, 0.0012
    drum_node = {"type": "drum", "body": "Drum", "point": [0, 0, 0],
                 "axis": [0.0, -1.0, 0.0], "ref": [-1, 0, 0],
                 "radius": radius, "pitch": pitch, "anchor": 0.0,
                 "z": 0.0, "wound": wound}
    bodies = [
        body("Drum", "driven", axis=[0.0, -1.0, 0.0], mass=0.02,
             inertia=[[2e-6, 0, 0], [0, 2e-6, 0], [0, 0, 2e-6]]),
        load([-radius, -pitch * wound / (2 * math.pi), -0.15], [0, 0, -1]),
    ]
    drv = {"body": "Drum", "type": "angle",
           "angle": [[0.0, 0.0], [0.02, turn_to]]}
    c = cable([drum_node, end("Load", [0, 0, 0])])
    return scene(bodies, [c], drives=[drv])


def drum_capacity():
    wound = 4 * 2 * math.pi
    write("drum_capacity/past_anchor", drum(wound + 0.2), "drum_capacity",
          "REFUSE", "the drive pays out 0.2 rad past the anchor")
    write("drum_capacity/to_anchor", drum(wound - 0.2), "drum_capacity",
          "none", "the drive stops 0.2 rad short of the anchor")


def stop_scene(offset, shift=0.0):
    """A slide collar (B) over a fixed land (A), the gap `offset` (negative
    past), B moved `shift` along x."""
    face = {"kind": "face", "point": [0, 0, 0], "u": [1, 0, 0]}
    land = dict(face, name="land", normal=[0, 0, 1], u0=-0.01, u1=0.01,
                v0=-0.01, v1=0.01)
    collar = dict(face, name="collar", normal=[0, 0, -1], u0=-0.005,
                  u1=0.005, v0=-0.005, v1=0.005)
    bodies = [
        body("A", mesh="A.stl", guides=[land]),
        body("B", "slide", mesh="B.stl", position=[shift, 0, offset],
             axis=[0, 0, 1], mass=0.001, guides=[collar]),
    ]
    m = {"A.stl": box_stl((-0.01, -0.01, -0.005), (0.01, 0.01, 0.0)),
         "B.stl": box_stl((-0.005, -0.005, 0.0), (0.005, 0.005, 0.002))}
    # a cord holds the collar up from a fixed hook, so that the scene has
    # its tendon section
    c = cable([end("Hook", [shift, 0, 0.05]), end("B", [0, 0, 0.002])])
    sc = scene(bodies + [body("Hook")], [c],
               stops=[{"body_a": "A", "face_a": "land", "body_b": "B",
                       "face_b": "collar"}])
    return sc, m


def stop():
    # STOP_PAST = 1 um; 0.5 um either side
    sc, m = stop_scene(-1.5e-6)
    write("stop/past", sc, "stop", "REFUSE", "the collar 1.5 um past the land at rest", m)
    sc, m = stop_scene(-0.5e-6)
    write("stop/seated", sc, "stop", "none",
          "0.5 um into the land: within STOP_PAST", m)
    # the land 20 mm square, the collar 10 mm: their edges meet at a shift
    # of 15 mm; 0.1 mm either side
    sc, m = stop_scene(0.0, shift=0.0151)
    write("stop/beside", sc, "stop", "REFUSE",
          "the collar 0.1 mm beyond the land's edge: the faces do not meet", m)
    sc, m = stop_scene(0.0, shift=0.0149)
    write("stop/overlapping", sc, "stop", "none",
          "the collar 0.1 mm over the land's edge", m)


def stop_carried(carrier):
    """The stop of `stop_scene` with the collar on a carrier (rung M.4b,
    serial joints): B slides on C, a slide held by an angle table at
    `carrier` m along z at t = 0, so B rests `carrier` lower than its
    scene pose.  Its scene pose is 0.5 um clear of the land; carried, it is
    0.5 um clear plus the carrier's travel.  A check that read B's pose
    without its parent's would see 0.5 um clear in both."""
    sc, m = stop_scene(0.5e-6)
    b = sc["bodies"][1]
    b["parent"] = "C"
    sc["bodies"].append(body("C", "slide", axis=[0, 0, 1], mass=0.001))
    sc["drives"] = [{"body": "C", "type": "angle",
                     "angle": [[0.0, carrier], [1.0, carrier]]}]
    return sc, m


def stop_chain():
    # the land fixed, the collar carried: STOP_PAST = 1 um, 0.5 um either side, as stop()
    sc, m = stop_carried(-2.0e-6)
    write("stop/carried_past", sc, "stop", "REFUSE",
          "the collar carried 2 um down by its parent: 1.5 um past the land at rest", m)
    sc, m = stop_carried(-1.0e-6)
    write("stop/carried_seated", sc, "stop", "none",
          "the collar carried 1 um down by its parent: 0.5 um into the land", m)


def density_scene(mass):
    bodies = [body("Base"),
              body("Puck", "slide", mesh="Puck.stl", axis=[0, 0, 1],
                   mass=mass)]
    c = cable([end("Base", [0, 0, 0.05]), end("Puck", [0, 0, 0.005])])
    sc = scene(bodies, [c])
    # a 1 cm cube: 1e-6 m^3
    return sc, {"Puck.stl": box_stl((-0.005, -0.005, -0.005),
                                    (0.005, 0.005, 0.005))}


def plausible():
    # 25,000 kg/m^3 at most: 1 % either side
    sc, m = density_scene(0.0253)
    write("plausible/dense", sc, "plausible", "WARN",
          "25,300 kg/m^3: 1 % over the bound", m)
    sc, m = density_scene(0.0247)
    write("plausible/tungsten", sc, "plausible", "none",
          "24,700 kg/m^3: 1 % under the bound", m)


def units():
    # gravity within 5 % of 9.81: 1 % either side
    sc, m = density_scene(0.008)
    sc["scenario"]["gravity"] = [0.0, 0.0, -9.81 * 1.06]
    write("units/gravity", sc, "units", "WARN", "gravity 6 % over 9.81", m)
    sc, m = density_scene(0.008)
    sc["scenario"]["gravity"] = [0.0, 0.0, -9.81 * 1.04]
    write("units/gravity_near", sc, "units", "none", "gravity 4 % over 9.81", m)


def main():
    cord_clearance()
    bend_radius()
    wrap_angle()
    via_angle()
    capstan()
    drum_capacity()
    stop()
    stop_chain()
    plausible()
    units()
    with open(os.path.join(HERE, "fixtures.json"), "w") as f:
        json.dump(FIXTURES, f, indent=1)
        f.write("\n")


if __name__ == "__main__":
    main()
