"""The force laws' fixtures (rung AD.5, 1.20.0; goal-v1.20.0's item 4), in
the spring class, each a step either side of its threshold:

- a magnet that does not alone hold its part at rest (WARN): the ladder's `magnet_latch`
  door (F0 12.5 N, g0 4 mm, seated at a 1 mm gap, so its pull there is
  F(L_s) = F0 (g0 / (g0 + L_s))^2 = 8 N) under a constant opening load of
  1.01 and 0.99 times F(L_s) (`magnet_weak`, `magnet_holds`); and a lid on
  a hinge, the same magnet at its tip a = 0.1 m out over a plate 1 mm
  below, its torsion spring wound open (rest 1.2 rad) against its weight
  m g c: the spring's moment at rest k 1.2 less m g c over the tip's lever
  a is the pull it needs, so k* = (F(L_s) a + m g c) / 1.2, at 1.01 and
  0.99 times k* (`lid_weak`, `lid_holds`);
- a bumper laid compressed without preload (REFUSE): the ladder's
  `bumper_settle` with a rest_length of 12 mm where it is laid at 11 mm
  (`bumper_compressed`), and laid touching where its laid length rounds a
  few eps short of its rest_length, the part at z 0.036 m and the frame's
  point at 0.025 m (0.036 - 0.025 = 0.010999999999999996 < 0.011, AD.4's
  verify), which the run's lay builds (`bumper_touching`, none);
- a magnet laid touching (rung AD.5's attempt 2, its verify's defect 1:
  the line's derivative read as a difference of its length gave L / h
  under the difference's step, so a need 1000 times the load at 1e-9 m):
  the latch's plate 1e-9 m behind the door's point under 1.01 and 0.99 of
  its pull there (`magnet_touching_weak`, WARN, `magnet_touching_holds`,
  none), and the door at x 0.011 with its point at 0.025 over a plate at
  0.036, a gap of the sum's rounding alone, under 0.99 of its F0
  (`magnet_rounded_holds`, none);
- the magnet's relative tolerance (rung AJ.6, GitHub #30): the WARN only
  when the need is over the pull by more than `MAGNET_HOLD_RTOL` of it
  (`crates/design/src/forces.rs`; RTOL below is a copy, which
  `crates/involve/tests/design.rs` holds to the source): the latch's door
  under 1 + RTOL / 2 (`magnet_balance`, none: a seat laid at the balance
  to the digits a maker writes) and 1 + 2 RTOL (`magnet_past_balance`,
  WARN) times F(L_s);
- #30's minimal scene (rung AJ.6; triage 0034), written by hand from the
  report's `minimal.iscene` (unpacked: its meshes under `meshes/`) and
  listed here as it is (`gate_on_rest`, WARN): a 10 g gate on a hinge,
  its nose resting on a world face (a contact), its magnet weaker than
  the weight along its line.  The contact is not counted, so it is
  warned, and the WARN says so; the run holds it on the face.

    python3 -I tests/design/force/make.py

writes the scenes beside it and `fixtures.json`; no test runs it.  Since
rung AN.7 (2.0.0) it reads the cases and writes its scenes in the scene
format's version 19 (the springs, forces, loads and stops at the top
level), each as Involve's writer writes it (a body's defaults written out
in the format's order, indented by one, no newline at the end): the bytes
`involve migrate` made in rung AN.6 of the layout it wrote before.  The
lid's tie (a cord between the frame and a fixed anchor, so that a tendon
scene had one) was a stay, which the migration dropped with the anchor;
version 19 needs no cord.
"""
import json
import os
import struct

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(HERE)))
F0, G0, GAP = 12.5, 0.004, 0.001
HOLD = F0 * (G0 / (G0 + GAP)) ** 2
TOUCH = 1e-9
M, C, A, REST, G = 0.1, 0.08, 0.1, 1.2, 9.81
K_STAR = (HOLD * A + M * G * C) / REST
# crates/design/src/forces.rs: MAGNET_HOLD_RTOL (design.rs reads the source and holds this to it)
RTOL = 1e-4


def ladder(case):
    with open(os.path.join(ROOT, "tests", "cases", case, "scene.json")) as f:
        return json.load(f)


def pull(gap):
    return F0 * (G0 / (G0 + gap)) ** 2


def box_stl(lo, hi):
    """A binary STL of the box from corner lo to hi, its normals outward."""
    tris = []
    for ax in range(3):
        u, v = (ax + 1) % 3, (ax + 2) % 3
        for side, w in ((-1.0, lo[ax]), (1.0, hi[ax])):
            n = [0.0, 0.0, 0.0]
            n[ax] = side

            def pt(a, b):
                p = [0.0, 0.0, 0.0]
                p[ax], p[u], p[v] = w, a, b
                return p
            c = [pt(lo[u], lo[v]), pt(hi[u], lo[v]), pt(hi[u], hi[v]), pt(lo[u], hi[v])]
            # counter-clockwise seen from outside: u x v is +ax, so the high side keeps the order
            order = [(0, 1, 2), (0, 2, 3)] if side > 0 else [(0, 2, 1), (0, 3, 2)]
            for i, j, k in order:
                tris.append((n, c[i], c[j], c[k]))
    out = b"involve design fixture: a box".ljust(80, b" ") + struct.pack("<I", len(tris))
    for n, a, b, c in tris:
        out += struct.pack("<12fH", *n, *a, *b, *c, 0)
    return out


def named(sc, name):
    return next(b for b in sc["bodies"] if b["name"] == name)


def with_mesh(b, mesh):
    """b with its `mesh` set, in its place in the format's order (after
    `kind`), as the writer writes it."""
    out = {}
    for k, v in b.items():
        out[k] = v
        if k == "kind":
            out["mesh"] = mesh
    b.clear()
    b.update(out)


def latch(load, gap=GAP, door=None, seat=False):
    """magnet_latch under a constant load.  Without `seat`, its seat's guides
    and stop taken off (they have no mesh, which the start checks refuse, and
    the check leaves a stop out of the magnet's load: it takes the closing
    push).  With it (a magnet laid touching, which the seat must hold off its
    plate for the run to run), the seat kept as the ladder has it, the frame
    a 10 mm box and the door a 20 mm one (0.1 kg in 8e-6 m^3, a plausible
    density), each with a face the seat's guide lies on."""
    sc = ladder("magnet_latch")
    catch = sc["forces"][0]
    catch["point_b"] = [-gap, 0, 0]
    if door is not None:
        # the door laid at x door[0], its point at door[1], the plate at door[2], their sum as
        # written (0.1 + 0.2 rounds to 0.30000000000000004, so the gap is that rounding alone)
        named(sc, "Door")["position"] = [door[0], 0, 0]
        catch["point_a"] = [door[1], 0, 0]
        catch["point_b"] = [door[2], 0, 0]
        assert 0 < door[0] + door[1] - door[2] < 1e-15
    sc["loads"] = [{"body": "Door", "force": [[0, load, 0, 0], [1, load, 0, 0]]}]
    if not seat:
        del sc["stops"]
        for b in sc["bodies"]:
            b.pop("guides", None)
        return sc
    # the seat where the ladder has it, the frame's face at x 0 meeting the door's back at its
    # origin, so the plate lies `gap` inside the frame's face and the run holds the door there
    with_mesh(named(sc, "Frame"), "frame.stl")
    with_mesh(named(sc, "Door"), "door.stl")
    sc["meshes"] = {"frame.stl": box_stl([-0.01, -0.01, -0.01], [0, 0.01, 0.01]),
                    "door.stl": box_stl([0, -0.01, -0.01], [0.02, 0.01, 0.01])}
    return sc


def lid(k):
    # each body's defaults written out, as the writer writes them
    at = {"material": "default", "position": [0.0, 0.0, 0.0],
          "quaternion": [0.0, 0.0, 0.0, 1.0]}
    return {
        "involve_scene": 19,
        "bodies": [
            {"name": "Frame", "kind": "fixed", **at},
            {"name": "Lid", "kind": "hinge", **at, "mass": M, "com": [C, 0, 0],
             "inertia": [[1e-5, 0, 0], [0, 1e-4, 0], [0, 0, 1e-4]], "axis": [0, -1, 0]},
        ],
        "springs": [{"name": "torsion", "joint": "Lid", "stiffness": k, "damping": 0.02, "rest": REST}],
        "forces": [{"kind": "magnet", "name": "catch", "body_a": "Lid", "point_a": [A, 0, 0],
                    "body_b": "Frame", "point_b": [A, 0, -GAP], "F0": F0, "g0": G0}],
        "scenario": {"gravity": [0, 0, -G], "duration": 1, "output_rate": 100},
        "solver": {"step": 0.0005},
    }


def bumper(rest_length, z=None):
    sc = ladder("bumper_settle")
    pad = sc["forces"][0]
    pad["rest_length"] = rest_length
    if z is not None:
        named(sc, "Part")["position"] = [0, 0, z[0]]
        pad["point_b"] = [0, 0, z[1]]
    return sc


FIXTURES = [
    ("magnet_weak", latch(1.01 * HOLD), "WARN",
     "the latch's door under a constant opening load of 1.01 F(L_s): its magnet cannot hold it at rest"),
    ("magnet_holds", latch(0.99 * HOLD), "none", "the same at 0.99 F(L_s): it holds"),
    ("magnet_touching_weak", latch(1.01 * pull(TOUCH), TOUCH, seat=True), "WARN",
     "the latch's plate 1e-9 m behind the door's point, under 1.01 of its pull there: it cannot hold"),
    ("magnet_touching_holds", latch(0.99 * pull(TOUCH), TOUCH, seat=True), "none",
     "the same under 0.99 of its pull: it holds (a gap under the difference's step read rightly)"),
    ("magnet_rounded_holds", latch(0.99 * F0, door=(0.1, 0.2, 0.3)), "none",
     "the door at 0.1 m, its point at 0.2 m over a plate at 0.3 m, a gap of the sum's rounding alone, under 0.99 F0: it holds"),
    ("magnet_balance", latch((1 + RTOL / 2) * HOLD), "none",
     "the latch's door under (1 + MAGNET_HOLD_RTOL / 2) F(L_s): at the balance within the tolerance, no finding"),
    ("magnet_past_balance", latch((1 + 2 * RTOL) * HOLD), "WARN",
     "the same at (1 + 2 MAGNET_HOLD_RTOL) F(L_s): past the tolerance, warned"),
    ("gate_on_rest", None, "WARN",
     "#30's minimal scene: a gate resting on a world face, its magnet under the weight along its line; the contact is not counted, and the WARN says so"),
    ("lid_weak", lid(1.01 * K_STAR), "WARN",
     "a lid whose torsion spring, at 1.01 k*, lifts its tip harder than the magnet there pulls"),
    ("lid_holds", lid(0.99 * K_STAR), "none", "the same at 0.99 k*: the magnet holds it shut"),
    ("bumper_compressed", bumper(0.012), "REFUSE",
     "bumper_settle's pad given a rest_length of 12 mm, laid at 11 mm without preload"),
    ("bumper_touching", bumper(0.011, (0.036, 0.025)), "none",
     "the pad laid touching, its laid length 0.036 - 0.025 a few eps short of its 11 mm rest_length: the lay's rounding, which the run builds"),
]

out = []
for name, sc, want, why in FIXTURES:
    d = os.path.join(HERE, name)
    if sc is None:
        # written by hand, kept as it is (the docstring)
        assert os.path.exists(os.path.join(d, "scene.json")), name
        out.append({"scene": f"force/{name}/scene.json", "class": "spring", "want": want, "why": why})
        continue
    os.makedirs(d, exist_ok=True)
    for mesh, data in sc.pop("meshes", {}).items():
        with open(os.path.join(d, mesh), "wb") as f:
            f.write(data)
    with open(os.path.join(d, "scene.json"), "w") as f:
        json.dump(sc, f, indent=1)
    out.append({"scene": f"force/{name}/scene.json", "class": "spring", "want": want, "why": why})
with open(os.path.join(HERE, "fixtures.json"), "w") as f:
    json.dump(out, f, indent=1)
    f.write("\n")
print(f"F(L_s) = {HOLD!r} N, k* = {K_STAR!r} N m/rad")
