"""Make the design check's fixtures under tests/design/ (rung V.7, 1.0.0).

Run ONCE, by hand, from the repository's root (the standard library only):

    python3 -I tests/design/make.py

The files it writes are committed; no test runs this script or any Python.
For each class of the design check, a scene that triggers it and the same
scene a step on the safe side of the threshold (1.0.0's V.7 scope:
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

Since rung AN.7 (2.0.0) it writes the scene format's version 19 directly
(the elements and the scenario's `stops` and `contacts` at the top level,
the step in `solver`, no particle field), each scene as Involve's writer
writes it: a body's or a drive's fields in the format's order, an unset
one and an empty section left out, indented by one, no newline at the end.
It reads the ladder's cases, which are version 19 too.  Its scenes are
byte for byte the ones `involve migrate` made of the layout it wrote
before (versions 1 to 18) in rung AN.6.  The listings it writes
(`fixtures.json`, `singular/fixtures.json`, `contact/fixtures.json`) have
had entries added since by the later classes' scripts and by hand; a run
replaces its own entries in place and keeps those (`merge_listing`).
"""

import copy
import json
import math
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))

# the cord every fixture uses: 0.5 mm, so r = 0.25 mm
DIAMETER = 0.0005
R = DIAMETER / 2
# crates/design: CORD_CLEARANCE (m), ANGLE_NEAR (deg), the capstan's ln 1e4
CORD_CLEARANCE = 1e-4
ANGLE_NEAR = 5.0
CAPSTAN = math.log(1e4)

# a body's fields in the order Involve writes them (version 19's, the
# particle solver's gone); an unset one (None, or an empty list) is left out
# as the writer leaves it out (`written`), so a field set after the body is
# made (a `parent`) still stands in its place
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
    "axis": None,
    "parent": None,
    "guides": [],
}

# the step's settings, version 19's `solver`
SOLVER = {"step": 0.001}
# a drive's default the writer writes (crates/scene's DRIVE table)
STALL_FRACTION = 0.05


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


def drive(body, kind, **kw):
    """A drive as Involve writes it: its fields, then the stall fraction's
    default."""
    d = {"body": body, "type": kind}
    d.update(kw)
    d["stall_fraction"] = STALL_FRACTION
    return d


def cable(nodes, name="cord", **kw):
    c = {"name": name, "EA": 2000.0, "diameter": DIAMETER,
         "material": "cord", "nodes": nodes}
    c.update(kw)
    return c


def end(b, p):
    return {"type": "end", "body": b, "point": list(p)}


SCENE_VERSION = 19


def scene(bodies, cables, drives=(), stops=(), gravity=(0.0, 0.0, 0.0),
          duration=0.02, friction=(), acknowledged=()):
    """A scene in version 19's layout, its top level in the writer's order
    (`written` leaves the empty sections out)."""
    return {
        "involve_scene": SCENE_VERSION,
        "friction": list(friction),
        "bodies": bodies,
        "drives": list(drives),
        "cords": cables,
        "stops": list(stops),
        "contacts": [],
        "scenario": {
            "gravity": list(gravity),
            "duration": duration,
            "output_rate": 200.0,
        },
        "solver": dict(SOLVER),
        "mesh_deflection": 1e-06,
        "acknowledged": list(acknowledged),
    }


def unset(v):
    return v is None or v == []


def written(sc):
    """`sc` as Involve's writer writes it: an empty top-level list left out,
    and each body's unset fields."""
    out = {k: v for k, v in sc.items() if not (isinstance(v, list) and not v)}
    out["bodies"] = [{k: v for k, v in b.items() if not unset(v)}
                     for b in sc["bodies"]]
    return out


def dump(path, sc):
    """The scene's text as the writer writes it: indented by one, no newline
    at the end."""
    with open(path, "w") as f:
        json.dump(written(sc), f, indent=1)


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
    dump(os.path.join(d, "scene.json"), sc)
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
    drv = drive("Drum", "angle", angle=[[0.0, 0.0], [0.02, turn_to]])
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
    sc["drives"] = [drive("C", "angle", angle=[[0.0, carrier], [1.0, carrier]])]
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


# Rung W.5 (1.13.0): the closed loops' classes, `pin` and `singular`, made
# from the ladder's loop cases (tests/cases/), each listed beside its
# scenes (`pin/fixtures.json`, `singular/fixtures.json`, as twist's):
#
#     python3 -I tests/design/make.py loops
#
# writes those alone; the default run above is the 1.0.0 one, unchanged.

LADDERS = os.path.join(HERE, "..", "cases")
# crates/scene: PIN_GAP's top, eps_p (m), the scene's precision for a pin
# drawn closed (the owner's ruling 4 (a)); the singular bound is
# sqrt(eps_p / L) (ruling 3 (a))
EPS_P = 1e-6


def ladder(case):
    with open(os.path.join(LADDERS, case, "scene.json")) as f:
        return json.load(f)


def write_listed(rel, sc, cls, want, why, listing):
    d = os.path.join(HERE, rel)
    os.makedirs(d, exist_ok=True)
    dump(os.path.join(d, "scene.json"), sc)
    listing.append({"scene": rel + "/scene.json", "class": cls,
                    "want": want, "why": why})


def write_listing(cls, listing):
    merge_listing(os.path.join(HERE, cls, "fixtures.json"), listing)


def merge_listing(path, entries):
    """Write `entries` into the listing at `path`, keeping its other entries.

    An entry whose `scene` the listing has replaces that one in its place; a
    new one is appended.  The listing has entries the later classes' scripts
    and hand edits added (rung AN.7, the verifier's minor note: a run used to
    overwrite it, so it had to be restored from git after), and they stay.
    """
    try:
        with open(path) as f:
            have = json.load(f)
    except FileNotFoundError:
        have = []
    at = {e["scene"]: i for i, e in enumerate(have)}
    for e in entries:
        if e["scene"] in at:
            have[at[e["scene"]]] = e
        else:
            at[e["scene"]] = len(have)
            have.append(e)
    with open(path, "w") as f:
        json.dump(have, f, indent=1)
        f.write("\n")


def rotate(v, axis, th):
    """v turned by th about the unit `axis` (Rodrigues)."""
    n = math.sqrt(sum(a * a for a in axis))
    a = [x / n for x in axis]
    c, s = math.cos(th), math.sin(th)
    ad = sum(a[i] * v[i] for i in range(3))
    ax = [a[1] * v[2] - a[2] * v[1], a[2] * v[0] - a[0] * v[2],
          a[0] * v[1] - a[1] * v[0]]
    return [v[i] * c + ax[i] * s + a[i] * ad * (1 - c) for i in range(3)]


def bisect(f, lo, hi):
    """The root of f between lo and hi (f changing sign), to the double."""
    flo = f(lo)
    for _ in range(200):
        mid = (lo + hi) / 2
        if mid in (lo, hi):
            break
        fm = f(mid)
        if (fm > 0) == (flo > 0):
            lo, flo = mid, fm
        else:
            hi = mid
    return (lo + hi) / 2


def parallelogram_gap(sc, th, rocker):
    """The parallelogram's pin gap (m) with its crank at th and its rocker
    at `rocker` (both about their axes, from the scene's pose): the rocker
    end's distance from the circle the coupler's end sweeps about the crank
    end, | |P - B| - g |, the least-squares closure over the coupler's one
    free angle."""
    b = {x["name"]: x for x in sc["bodies"]}
    pin = sc["pins"][0]
    crank, coupler, rk = b["Crank"], b["Coupler"], b["Rocker"]
    bpos = coupler["position"]
    g = math.dist(pin["point_a"], [0, 0, 0])
    B = rotate(bpos, crank["axis"], th)
    G = rk["position"]
    P = [G[i] + x for i, x in enumerate(rotate(pin["point_b"], rk["axis"], rocker))]
    return abs(math.dist(P, B) - g)


def pin_scene(delta):
    """The parallelogram with its rocker driven too, by the crank's own
    table but its last angle `delta` further: two joints of a one-joint
    linkage driven, agreeing to t = 2 s and over-constraining it after."""
    sc = ladder("parallelogram")
    crank = sc["drives"][0]["angle"]
    rocker = [list(r) for r in crank]
    rocker[-1][1] += delta
    sc["drives"].append(drive("Rocker", "angle", angle=rocker))
    return sc


def pin_fixtures():
    listing = []
    sc = ladder("parallelogram")
    end = sc["drives"][0]["angle"][-1][1]
    # delta from the closed-form gap at the end pose: 2 eps_p (REFUSE) and
    # eps_p / 2 (none: the least-squares closure stays within eps_p)
    for rel, share, want, why in (
        ("pin/open", 2.0, "REFUSE",
         "the rocker driven past the crank's table: its pin left 2 eps_p open at the end pose"),
        ("pin/closed", 0.5, "none",
         "the rocker driven past the crank's table: its pin left eps_p / 2 open at the end pose"),
    ):
        delta = bisect(lambda d: parallelogram_gap(sc, end, end + d) - share * EPS_P,
                       0.0, 0.01)
        write_listed(rel, pin_scene(delta), "pin", want, why, listing)
    write_listing("pin", listing)


def toggle_sigma(sc, alpha):
    """The toggle's scaled least singular value with both links at alpha
    from straight, Jaw's column removed: its rows over Link1 and Link2,
    (l / L) [[0, sin a], [2 cos a, cos a]], L the loop's span at the
    scene's pose (the jaw's point from Link1's hinge, the farthest joint)."""
    b = {x["name"]: x for x in sc["bodies"]}
    l = math.dist(b["Link2"]["position"], [0, 0, 0])
    span = math.dist(b["Jaw"]["position"], [0, 0, 0])
    k = l / span
    m = [[0.0, k * math.sin(alpha)], [2 * k * math.cos(alpha), k * math.cos(alpha)]]
    f2 = sum(x * x for r in m for x in r)
    det = abs(m[0][0] * m[1][1] - m[0][1] * m[1][0])
    smax = math.sqrt((f2 + math.sqrt(f2 * f2 - 4 * det * det)) / 2)
    return det / smax


def toggle_scene(u_end):
    """The toggle clamp's scene with its jaw driven on, one second past its
    last hold, to `u_end`."""
    sc = ladder("toggle_clamp")
    table = sc["drives"][0]["angle"]
    t_end = table[-1][0] + 1
    table.append([t_end, u_end])
    sc["scenario"]["duration"] = t_end
    return sc


def singular_fixtures():
    listing = []
    sc = ladder("toggle_clamp")
    b = {x["name"]: x for x in sc["bodies"]}
    l = math.dist(b["Link2"]["position"], [0, 0, 0])
    x0 = b["Jaw"]["position"][0]
    span = math.dist(b["Jaw"]["position"], [0, 0, 0])
    sigma_s = math.sqrt(EPS_P / span)
    # the jaw where both links lie straight: 2 l - x0
    write_listed("singular/toggle", toggle_scene(2 * l - x0), "singular", "WARN",
                 "the toggle clamp's jaw driven to its toggle, the links straight",
                 listing)
    # the jaw where sigma is 5 % under and over sigma_s (alpha by bisection
    # on the closed form)
    for rel, share, want in (("singular/near", 0.95, "WARN"),
                             ("singular/short", 1.05, "none")):
        alpha = bisect(lambda a: toggle_sigma(sc, a) - share * sigma_s, 0.0, 0.1)
        write_listed(rel, toggle_scene(2 * l * math.cos(alpha) - x0), "singular", want,
                     "the jaw driven to where the links' least singular value is %g sigma_s"
                     % share, listing)
    write_listing("singular", listing)


def loops():
    pin_fixtures()
    singular_fixtures()


# Rung Y.6 (1.15.0): the stop class extended to the contacts, made from the
# stop's scene above with its stop turned into a contact, the collar's
# `point` (its centre) on the land (a point on a face, the stop's twin),
# listed beside its scenes (`contact/fixtures.json`, as twist's):
#
#     python3 -I tests/design/make.py contacts
#
# writes those alone.


def contact_scene(offset, shift=0.0):
    sc, m = stop_scene(offset, shift)
    sc["stops"] = []
    sc["contacts"] = [{"name": "collar_on_land", "body_a": "B",
                                   "guide_a": "collar", "body_b": "A",
                                   "guide_b": "land"}]
    return sc, m


def write_meshes(rel, meshes):
    for name, data in meshes.items():
        with open(os.path.join(HERE, rel, name), "wb") as f:
            f.write(data)


def contacts():
    listing = []
    # STOP_PAST = 1 um; 0.5 um either side, as stop()
    for rel, (offset, shift), want, why in [
        ("contact/past", (-1.5e-6, 0.0), "REFUSE",
         "the collar's point 1.5 um past the land at rest"),
        ("contact/seated", (-0.5e-6, 0.0), "none",
         "0.5 um into the land: within STOP_PAST"),
        # the land 20 mm square: its edge at 10 mm; the point 10 um either
        # side, 0.5 um clear (beyond the edge its gap is the distance to it,
        # so the collar's slide still closes it)
        ("contact/beside", (0.5e-6, 0.01001), "REFUSE",
         "the collar's point 10 um beyond the land's edge: the patches do not meet"),
        ("contact/on_edge", (0.5e-6, 0.00999), "none",
         "the collar's point 10 um inside the land's edge"),
    ]:
        sc, m = contact_scene(offset, shift)
        write_listed(rel, sc, "stop", want, why, listing)
        write_meshes(rel, m)
    write_listing("contact", listing)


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
    merge_listing(os.path.join(HERE, "fixtures.json"), FIXTURES)


if __name__ == "__main__":
    if sys.argv[1:] == ["loops"]:
        loops()
    elif sys.argv[1:] == ["contacts"]:
        contacts()
    else:
        main()
