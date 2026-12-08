"""The force laws' fixtures (rung AD.5, 1.20.0; goal-v1.20.0's item 4), in
the spring class, each a step either side of its threshold:

- a magnet that cannot hold at rest (WARN): the ladder's `magnet_latch`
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
  verify), which the run's lay builds (`bumper_touching`, none).

    python3 -I tests/design/force/make.py

writes the scenes beside it and `fixtures.json`; no test runs it.
"""
import copy
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(HERE)))
F0, G0, GAP = 12.5, 0.004, 0.001
HOLD = F0 * (G0 / (G0 + GAP)) ** 2
M, C, A, REST, G = 0.1, 0.08, 0.1, 1.2, 9.81
K_STAR = (HOLD * A + M * G * C) / REST


def ladder(case):
    with open(os.path.join(ROOT, "tests", "ladders", case, "scene.json")) as f:
        return json.load(f)


def latch(load):
    """magnet_latch under a constant load; its seat's guides and stop taken
    off (they have no mesh, which the start checks refuse, and the check
    leaves a stop out of the magnet's load: it takes the closing push)."""
    sc = ladder("magnet_latch")
    sc["scenario"]["loads"] = [{"body": "Door", "force": [[0, load, 0, 0], [1, load, 0, 0]]}]
    del sc["scenario"]["stops"]
    for b in sc["bodies"]:
        b.pop("guides", None)
    return sc


def lid(k):
    return {
        "involve_scene": 3,
        "bodies": [
            {"name": "Frame", "kind": "fixed"},
            {"name": "Anchor", "kind": "fixed", "position": [0, 0.5, 0]},
            {"name": "Lid", "kind": "hinge", "axis": [0, -1, 0], "mass": M, "com": [C, 0, 0],
             "inertia": [[1e-5, 0, 0], [0, 1e-4, 0], [0, 0, 1e-4]]},
        ],
        "scenario": {"gravity": [0, 0, -G], "duration": 1, "output_rate": 100},
        "solver": {"mode": "tendon"},
        "tendons": {
            "cables": [{"name": "tie", "EA": 2000, "diameter": 0.001, "damping": 0.002, "slack": 0.05,
                        "nodes": [{"type": "end", "body": "Frame", "point": [0, 0, 0.1]},
                                  {"type": "end", "body": "Anchor", "point": [0, 0, 0.1]}]}],
            "springs": [{"name": "torsion", "joint": "Lid", "stiffness": k, "damping": 0.02, "rest": REST}],
            "forces": [{"kind": "magnet", "name": "catch", "body_a": "Lid", "point_a": [A, 0, 0],
                        "body_b": "Frame", "point_b": [A, 0, -GAP], "F0": F0, "g0": G0}],
            "settings": {"step": 0.0005},
        },
    }


def bumper(rest_length, z=None):
    sc = ladder("bumper_settle")
    pad = sc["tendons"]["forces"][0]
    pad["rest_length"] = rest_length
    if z is not None:
        sc["bodies"][2]["position"] = [0, 0, z[0]]
        pad["point_b"] = [0, 0, z[1]]
    return sc


FIXTURES = [
    ("magnet_weak", latch(1.01 * HOLD), "WARN",
     "the latch's door under a constant opening load of 1.01 F(L_s): its magnet cannot hold it at rest"),
    ("magnet_holds", latch(0.99 * HOLD), "none", "the same at 0.99 F(L_s): it holds"),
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
    os.makedirs(d, exist_ok=True)
    with open(os.path.join(d, "scene.json"), "w") as f:
        json.dump(sc, f, indent=1)
        f.write("\n")
    out.append({"scene": f"force/{name}/scene.json", "class": "spring", "want": want, "why": why})
with open(os.path.join(HERE, "fixtures.json"), "w") as f:
    json.dump(out, f, indent=1)
    f.write("\n")
print(f"F(L_s) = {HOLD!r} N, k* = {K_STAR!r} N m/rad")
