"""The interference class's made fixtures (rung AN.12, goal-v2.0.0's item 5),
each with a depth derived here from the parts' own numbers:

- `shaft_through_wall` (WARN): a 10 mm wall on the frame and a shaft of
  radius 4 mm (a 16-sided prism along x, its vertices in rings at x = -20,
  0 and 20 mm) on a hinge about its own axis, driven half a turn, passing
  through the wall.  The ring at x = 0 is on the wall's mid-plane, so its
  vertices are WALL_T / 2 = 5 mm inside the wall (the wall's edges are 26 mm
  further off): the depth is WALL_T / 2 at every pose.
- `shaft_short` (none): the same shaft ending 10 um short of the wall's
  face (its rings at x = -40, -22.5 and -5.01 mm).
- `pin_missing_bore` (WARN): a round boss on the frame (a 16-sided washer,
  bore radius 3 mm, outer 20 mm, 4 mm thick about z = 0) and a pin of radius
  2.9 mm (16-sided, rings at z = -6, 0 and 6 mm) on a hinge about z, driven
  half a turn, its axis 9 mm off the bore's: the pin misses its bore and
  passes through the boss's solid, its mid ring BOSS_T / 2 = 2 mm inside it
  (its nearest side face is 9 - 2.9 - 3 = 3.1 mm off, more).
- `pin_in_bore` (none): the same pin on the bore's axis: its vertices at
  2.9 mm, the bore's flats at 3 cos(pi / 16) = 2.942 mm, 42 um clear.

- `arm_into_block` (WARN at the stroke's last pose): an arm, a 4 mm square
  bar ARM_L = 40 mm long from its hinge on z, turned a quarter turn over
  the run from along x to along y, into a block on the frame whose face is
  at y = BLOCK_Y = 30 mm (the block 40 mm wide and tall, so its other faces
  are 18 mm from the arm's end): clear at rest, its end ARM_L - BLOCK_Y =
  10 mm inside at t = 1 s, the deepest of the stroke.

- `block_flush_first_on_face` (WARN): the shaft's wall and, held still on
  a hinge, a block FLUSH_W = 5 mm by 10 by 10 buried in it with its -x face
  flush with the wall's -x face; the STL's first vertex is the block's least
  corner, on that flush face.  Its inner face is on the wall's mid-plane, so
  its four inner corners are WALL_T / 2 = 5 mm deep.
- `block_flush_first_inside` (WARN): the same block flush with the wall's
  +x face instead, its first vertex (its least corner) now an inner one,
  5 mm deep: the two differ only in which vertex the STL lists first (rung
  AN.12's third attempt: the verifier found the first of these missed).
- `parts_coincident` (WARN, the depth unmeasured): a part drawn in the
  wall's place, its mesh the wall's, held still: every vertex of each on
  the other's surface, found by the flush faces with both parts on the
  same side.

Two more are report scenes, not made here (README.md): `trigger_0052`
and `cordless_0051`.

    python3 -I tests/design/interference/make.py

writes the scenes, their meshes and `fixtures.json`; no test runs it.
"""
import json
import math
import os
import struct

HERE = os.path.dirname(os.path.abspath(__file__))
MM = 1e-3
N = 16
WALL_T, WALL_H = 10.0, 30.0
SHAFT_R = 4.0
BORE_R, BOSS_R, BOSS_T = 3.0, 20.0, 4.0
PIN_R, PIN_OFF = 2.9, 9.0
STEEL = 7850.0
ARM_L, ARM_H, BLOCK_Y = 40.0, 2.0, 30.0
FLUSH_W, FLUSH_H = 5.0, 5.0
QUAT = [0.0, 0.0, 0.0, 1.0]


def sub(a, b):
    return [a[k] - b[k] for k in range(3)]


def cross(a, b):
    return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]


def dot(a, b):
    return sum(a[k] * b[k] for k in range(3))


def oriented(tri, out):
    """tri wound so its normal points along `out`."""
    n = cross(sub(tri[1], tri[0]), sub(tri[2], tri[0]))
    return tri if dot(n, out) > 0 else [tri[0], tri[2], tri[1]]


def stl(tris, what):
    data = ("involve design fixture: " + what).encode().ljust(80, b" ")
    data += struct.pack("<I", len(tris))
    for t in tris:
        n = cross(sub(t[1], t[0]), sub(t[2], t[0]))
        ln = math.sqrt(dot(n, n))
        data += struct.pack("<12fH", *[x / ln for x in n], *t[0], *t[1], *t[2], 0)
    return data


def ring(r, ax, s):
    """N points of radius r about axis `ax` (0 x, 2 z) at station s, in metres."""
    pts = []
    for i in range(N):
        a = 2 * math.pi * i / N
        u, v = r * math.cos(a), r * math.sin(a)
        p = [u, v, s] if ax == 2 else [s, u, v]
        pts.append([x * MM for x in p])
    return pts


def axial(ax, sign):
    return [sign * (ax == 0), 0.0, sign * (ax == 2)]


def prism(r, ax, stations):
    """A closed N-sided prism of radius r along axis `ax`, its vertices in a
    ring at each station (mm), its ends fans: wound outward."""
    rings = [ring(r, ax, s) for s in stations]
    tris = []
    for a, b in zip(rings, rings[1:]):
        for i in range(N):
            j = (i + 1) % N
            mid = [(a[i][k] + a[j][k]) / 2 for k in range(3)]
            out = [0.0 if k == ax else mid[k] for k in range(3)]
            tris.append(oriented([a[i], a[j], b[j]], out))
            tris.append(oriented([a[i], b[j], b[i]], out))
    for rg, sign in ((rings[0], -1.0), (rings[-1], 1.0)):
        for i in range(1, N - 1):
            tris.append(oriented([rg[0], rg[i], rg[i + 1]], axial(ax, sign)))
    return tris


def washer(r_in, r_out, t):
    """A closed N-sided washer about z, bore r_in, outside r_out, t thick
    about z = 0 (mm), wound outward."""
    lo_i, hi_i = ring(r_in, 2, -t / 2), ring(r_in, 2, t / 2)
    lo_o, hi_o = ring(r_out, 2, -t / 2), ring(r_out, 2, t / 2)
    tris = []
    for i in range(N):
        j = (i + 1) % N
        mid = [(lo_o[i][k] + lo_o[j][k]) / 2 for k in range(3)]
        radial = [mid[0], mid[1], 0.0]
        inward = [-mid[0], -mid[1], 0.0]
        tris += [oriented([lo_o[i], lo_o[j], hi_o[j]], radial), oriented([lo_o[i], hi_o[j], hi_o[i]], radial)]
        tris += [oriented([lo_i[i], lo_i[j], hi_i[j]], inward), oriented([lo_i[i], hi_i[j], hi_i[i]], inward)]
        up, down = [0, 0, 1.0], [0, 0, -1.0]
        tris += [oriented([hi_i[i], hi_o[i], hi_o[j]], up), oriented([hi_i[i], hi_o[j], hi_i[j]], up)]
        tris += [oriented([lo_i[i], lo_o[i], lo_o[j]], down), oriented([lo_i[i], lo_o[j], lo_i[j]], down)]
    return tris


def box(lo, hi):
    """A closed box from lo to hi (mm), wound outward."""
    lo, hi = [x * MM for x in lo], [x * MM for x in hi]
    c = [[(hi if (n >> k) & 1 else lo)[k] for k in range(3)] for n in range(8)]
    cen = [(lo[k] + hi[k]) / 2 for k in range(3)]
    tris = []
    for ax in range(3):
        for bit in (0, 1):
            face = [p for n, p in enumerate(c) if (n >> ax) & 1 == bit]
            out = [0.0, 0.0, 0.0]
            out[ax] = 1.0 if bit else -1.0
            # the face's four corners in order round it
            a, b, d, e = face
            for t in ([a, b, e], [a, e, d]):
                tris.append(oriented(t, out))
    assert all(dot(cross(sub(t[1], t[0]), sub(t[2], t[0])), sub(t[0], cen)) > 0 for t in tris)
    return tris


def solid(r, length):
    """A steel N-sided prism's mass (kg) and its inertia (kg m^2, a diagonal
    from its radius of gyration about its middle, (r^2 / 4 + L^2 / 12) and
    r^2 / 2 taken alike, the plausibility check's bound kept)."""
    area = N / 2 * r * r * math.sin(2 * math.pi / N) * MM * MM
    m = STEEL * area * length * MM
    i = m * ((r * MM) ** 2 / 4 + (length * MM) ** 2 / 12)
    return round(m, 9), round(i, 15)


def bar(length, h):
    """A steel square bar's mass, centre of mass and inertia about it (its
    long axis x, from 0 to `length`, half-width h; mm)."""
    m = STEEL * (2 * h * MM) ** 2 * length * MM
    i_long = m * (2 * h * MM) ** 2 / 6
    i_across = m * ((length * MM) ** 2 + (2 * h * MM) ** 2) / 12
    return round(m, 9), [length / 2 * MM, 0, 0], [round(i_long, 15), round(i_across, 15)]


def block_mass(lo, hi):
    """A steel box's mass, centre of mass and inertia about it (mm)."""
    d = [(hi[k] - lo[k]) * MM for k in range(3)]
    m = STEEL * d[0] * d[1] * d[2]
    i = [m * (d[(k + 1) % 3] ** 2 + d[(k + 2) % 3] ** 2) / 12 for k in range(3)]
    com = [(lo[k] + hi[k]) / 2 * MM for k in range(3)]
    return round(m, 9), com, [[round(i[0], 15), 0, 0], [0, round(i[1], 15), 0], [0, 0, round(i[2], 15)]]


def still(sc):
    """The scene's moving part held still: its drive's angle 0 over the run."""
    sc["drives"][0]["angle"] = [[0, 0], [1, 0]]
    return sc


def scene(moving, axis, position, mesh, frame_mesh, mass, com=None):
    """Frame (fixed, its mesh) and one moving part on a hinge about `axis`
    through `position` (mm), driven half a turn over the run; `mass` its
    (mass, inertia) from `solid`, `com` its centre of mass if not the origin.
    Each body's and the drive's fields are the writer's, in its order, with
    the defaults it writes (`material`, `quaternion`, the drive's
    `stall_fraction`): the scene is byte for byte what `involve migrate`
    writes of it (rung AN.12, attempt 2: the scene crate's
    `migrating_twice_is_migrating_once_to_the_byte` holds every committed
    version-19 scene to that)."""
    m, i = mass
    if not isinstance(i, list):
        i = [[i, 0, 0], [0, i, 0], [0, 0, i]]
    body = {
        "name": moving,
        "kind": "hinge",
        "mesh": mesh,
        "material": "default",
        "position": [x * MM for x in position],
        "quaternion": QUAT,
        "mass": m,
    }
    if com is not None:
        body["com"] = com
    body["inertia"] = i
    body["axis"] = axis
    return {
        "involve_scene": 19,
        "bodies": [
            {"name": "Frame", "kind": "fixed", "mesh": frame_mesh, "material": "default",
             "position": [0.0, 0.0, 0.0], "quaternion": QUAT},
            body,
        ],
        "drives": [{"body": moving, "type": "angle", "angle": [[0, 0], [1, 3.14]],
                    "stall_fraction": 0.05}],
        "scenario": {"gravity": [0, 0, 0], "duration": 1, "output_rate": 100},
        "solver": {"step": 0.001},
    }


def write(name, sc, meshes):
    d = os.path.join(HERE, name)
    os.makedirs(d, exist_ok=True)
    for f, data in meshes.items():
        with open(os.path.join(d, f), "wb") as fh:
            fh.write(data)
    with open(os.path.join(d, "scene.json"), "w") as fh:
        fh.write(json.dumps(sc, indent=1))


def main():
    wall = stl(box((-WALL_T / 2, -WALL_H, -WALL_H), (WALL_T / 2, WALL_H, WALL_H)), "a wall")
    write("shaft_through_wall",
          scene("Shaft", [1, 0, 0], [0, 0, 0], "shaft.stl", "wall.stl", solid(SHAFT_R, 40.0)),
          {"wall.stl": wall, "shaft.stl": stl(prism(SHAFT_R, 0, [-20.0, 0.0, 20.0]), "a shaft")})
    short = [-40.0, -22.5, -WALL_T / 2 - 0.01]
    write("shaft_short",
          scene("Shaft", [1, 0, 0], [0, 0, 0], "shaft.stl", "wall.stl", solid(SHAFT_R, short[-1] - short[0])),
          {"wall.stl": wall, "shaft.stl": stl(prism(SHAFT_R, 0, short), "a short shaft")})
    boss = stl(washer(BORE_R, BOSS_R, BOSS_T), "a boss and its bore")
    pin = stl(prism(PIN_R, 2, [-6.0, 0.0, 6.0]), "a pin")
    write("pin_missing_bore",
          scene("Pin", [0, 0, 1], [PIN_OFF, 0, 0], "pin.stl", "boss.stl", solid(PIN_R, 12.0)),
          {"boss.stl": boss, "pin.stl": pin})
    write("pin_in_bore",
          scene("Pin", [0, 0, 1], [0, 0, 0], "pin.stl", "boss.stl", solid(PIN_R, 12.0)),
          {"boss.stl": boss, "pin.stl": pin})
    m, com, (il, ia) = bar(ARM_L, ARM_H)
    arm = scene("Arm", [0, 0, 1], [0, 0, 0], "arm.stl", "block.stl",
                (m, [[il, 0, 0], [0, ia, 0], [0, 0, ia]]), com)
    arm["drives"][0]["angle"] = [[0, 0], [1, round(math.pi / 2, 12)]]
    write("arm_into_block", arm, {
        "block.stl": stl(box((-20.0, BLOCK_Y, -20.0), (20.0, BLOCK_Y + 20.0, 20.0)), "a block"),
        "arm.stl": stl(box((0.0, -ARM_H, -ARM_H), (ARM_L, ARM_H, ARM_H)), "an arm"),
    })
    for name, x0 in (("block_flush_first_on_face", -WALL_T / 2),
                     ("block_flush_first_inside", WALL_T / 2 - FLUSH_W)):
        lo, hi = (x0, -FLUSH_H, -FLUSH_H), (x0 + FLUSH_W, FLUSH_H, FLUSH_H)
        m, com, i = block_mass(lo, hi)
        write(name, still(scene("Block", [1, 0, 0], [0, 0, 0], "block.stl", "wall.stl", (m, i), com)),
              {"wall.stl": wall, "block.stl": stl(box(lo, hi), "a block flush in the wall")})
    m, com, i = block_mass((-WALL_T / 2, -WALL_H, -WALL_H), (WALL_T / 2, WALL_H, WALL_H))
    write("parts_coincident",
          still(scene("Part", [1, 0, 0], [0, 0, 0], "part.stl", "wall.stl", (m, i), com)),
          {"wall.stl": wall, "part.stl": wall})
    assert FLUSH_W == WALL_T / 2 and FLUSH_H < WALL_H
    assert PIN_R < BORE_R * math.cos(math.pi / N)
    assert PIN_OFF - PIN_R - BORE_R > BOSS_T / 2
    fixtures = [
        {"scene": "interference/shaft_through_wall/scene.json", "class": "interference",
         "want": "WARN", "region": "Frame|Shaft",
         "why": "the shaft through the 10 mm wall: its mid ring %g mm deep" % (WALL_T / 2)},
        {"scene": "interference/shaft_short/scene.json", "class": "interference", "want": "none",
         "why": "the shaft ending 10 um short of the wall's face"},
        {"scene": "interference/pin_missing_bore/scene.json", "class": "interference",
         "want": "WARN", "region": "Frame|Pin",
         "why": "the pin 9 mm off its bore, through the boss: its mid ring %g mm deep" % (BOSS_T / 2)},
        {"scene": "interference/pin_in_bore/scene.json", "class": "interference", "want": "none",
         "why": "the pin in its bore, 42 um inside the bore's flats"},
        {"scene": "interference/arm_into_block/scene.json", "class": "interference",
         "want": "WARN", "region": "Frame|Arm",
         "why": "the arm turned into the block: clear at rest, its end %g mm deep at t = 1 s"
                % (ARM_L - BLOCK_Y)},
        {"scene": "interference/block_flush_first_on_face/scene.json", "class": "interference",
         "want": "WARN", "region": "Frame|Block",
         "why": "a block buried flush in the wall, its first vertex on the flush face: its inner "
                "corners %g mm deep" % (WALL_T / 2)},
        {"scene": "interference/block_flush_first_inside/scene.json", "class": "interference",
         "want": "WARN", "region": "Frame|Block",
         "why": "the same block flush with the other face, its first vertex inside: %g mm deep"
                % (WALL_T / 2)},
        {"scene": "interference/parts_coincident/scene.json", "class": "interference",
         "want": "WARN", "region": "Frame|Part",
         "why": "a part drawn in the wall's place: their faces flush, the depth unmeasured"},
        {"scene": "interference/trigger_0052/scene.json", "class": "interference", "want": "WARN",
         "region": "Frame|Anchor",
         "why": "report 0052's scene 101: its Anchor, a 1.6 mm cube, buried in the 3 mm left wall, "
                "0.7 mm deep"},
        {"scene": "interference/cordless_0051/scene.json", "class": "interference", "want": "none",
         "why": "report 0051's scene: its Anchor cube 67 mm clear of the frame's box, nothing overlaps"},
    ]
    with open(os.path.join(HERE, "fixtures.json"), "w") as fh:
        fh.write(json.dumps(fixtures, indent=1) + "\n")


main()
