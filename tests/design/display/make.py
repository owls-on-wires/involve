"""Make the display fields' fixture pairs under tests/design/display/ (rung
AH.4, 1.23.0).

Run ONCE, by hand, from the repository's root (the standard library only):

    python3 -I tests/design/display/make.py

It writes twelve scenes, a pair for each WARN of `crates/design/src/displays.rs`
(the display fields a solver field contradicts), and puts their five pairs
into `tests/design/fixtures.json` (its `display/` entries replaced, every
other entry kept as it is), which `crates/involve/tests/design.rs` reads.
Then, so each file is Involve's own written form (ground rule 5: a file a
test compares bytes against was written by Involve; AH.4's verifier's note
6, rung AH.8), rewrite them through the scene crate's writer:

    INVOLVE_WRITE_FIXTURES=1 cargo test -p involve-scene --test shapes \
        the_display_fixtures_are_the_writers_bytes
No test runs this script or any Python; the files are committed, and
`crates/design/src/displays.rs`'s `each_display_pair_straddles_its_threshold`
re-derives each pair's numbers from `DISPLAY_FIT`.

Each pair is a ladder scene (`tests/cases/`) with the display fields
added, the warned one past the threshold and the clean one a step on the
safe side of it: twice `DISPLAY_FIT` and half of it for the relative rules,
10 um either side of twice the thread's radius for the screw.
"""

import copy
import json
import math
import os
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
ROOT = os.path.normpath(os.path.join(HERE, "..", "..", ".."))
LIST = os.path.join(HERE, "..", "fixtures.json")

# Each fixture is a scene file named scene.display, not scene.json: these are
# the only committed scenes that give display fields, and
# crates/scene/tests/looks.rs's looks_leave_every_scene_before_them_byte_identical
# holds every *.json scene under tests/design to giving none (ground rule 2 for
# the scenes written before the fields). The reader takes any file name
# (Scene::load, `involve check`); displays.rs's SCENE names the same file.
SCENE = "scene.display"

# crates/design/src/displays.rs: DISPLAY_FIT
DISPLAY_FIT = 0.005
OVER = 1.0 + 2.0 * DISPLAY_FIT
UNDER = 1.0 + DISPLAY_FIT / 2.0
# the screw's step either side of 2 r (the design fixtures' 10 um)
STEP = 1e-5


def ladder(case):
    with open(os.path.join(ROOT, "tests", "cases", case, "scene.json")) as f:
        return json.load(f)


FIXTURES = []


def write(rel, sc, cls, want, why):
    d = os.path.join(HERE, rel)
    os.makedirs(d, exist_ok=True)
    with open(os.path.join(d, SCENE), "w") as f:
        json.dump(sc, f, indent=1)
        f.write("\n")
    FIXTURES.append({"scene": "display/" + rel + "/" + SCENE, "class": cls,
                     "want": want, "why": why})


def teeth():
    """coupling_backlash's mesh (ratio 0.5 typed) with 20 and 40 teeth: the
    teeth make 20 / 40 = 0.5, the ratio typed twice the fit and half of it
    over that."""
    for rel, f, want, why in [
        ("teeth_off", OVER, "WARN", "a ratio twice DISPLAY_FIT over teeth_a / teeth_b"),
        ("teeth_fit", UNDER, "none", "a ratio half DISPLAY_FIT over teeth_a / teeth_b"),
    ]:
        sc = ladder("coupling_backlash")
        c = sc["tendons"]["couplings"][0]
        c["ratio"] = 0.5 * f
        c["teeth_a"] = 20
        c["teeth_b"] = 40
        write(rel, sc, "coupling", want, why)


def module():
    """coupling_arm's mesh (pitch radii 10 and 20 mm derive its ratio) with
    20 and 40 teeth: one module at 20 mm; Gear's radius and place moved
    so its module is twice the fit and half of it over Pinion's (the centre
    distance r_a + r_b kept, as the model holds it)."""
    for rel, f, want, why in [
        ("module_off", OVER, "WARN", "body_b's module (2 r / z) twice DISPLAY_FIT over body_a's"),
        ("module_fit", UNDER, "none", "body_b's module half DISPLAY_FIT over body_a's"),
    ]:
        sc = ladder("coupling_arm")
        c = sc["tendons"]["couplings"][0]
        rb = 0.02 * f
        c["pitch_radius_b"] = rb
        c["teeth_a"] = 20
        c["teeth_b"] = 40
        for b in sc["bodies"]:
            if b["name"] == "Gear":
                b["position"][0] = 0.05 + 0.01 + rb
        write(rel, sc, "coupling", want, why)


def radii():
    """coupling_backlash's mesh (ratio 0.5 typed) with pitch radii drawn
    beside it, r_a 10 mm and r_b the radius whose r_a / r_b is the ratio
    twice the fit and half of it over."""
    for rel, f, want, why in [
        ("radii_off", OVER, "WARN", "r_a / r_b drawn beside the ratio, twice DISPLAY_FIT over it"),
        ("radii_fit", UNDER, "none", "r_a / r_b drawn beside the ratio, half DISPLAY_FIT over it"),
    ]:
        sc = ladder("coupling_backlash")
        c = sc["tendons"]["couplings"][0]
        c["pitch_radius_a"] = 0.01
        c["pitch_radius_b"] = 0.01 / (0.5 * f)
        write(rel, sc, "coupling", want, why)


def screw():
    """screw_lift's nut (its thread's mean radius 4 mm) with a thread
    diameter 10 um under and over twice it."""
    for rel, d, want, why in [
        ("screw_inside", -STEP, "WARN", "a thread diameter 10 um under twice its mean radius"),
        ("screw_outside", STEP, "none", "a thread diameter 10 um over twice its mean radius"),
    ]:
        sc = ladder("screw_lift")
        j = sc["tendons"]["joints"][0]
        j["diameter"] = 2.0 * j["radius"] + d
        write(rel, sc, "screw", want, why)


def inertia(m, r):
    i = m * r * r / 3.0
    return [[i, 0, 0], [0, i, 0], [0, 0, i]]


def pin():
    """Three parts on one pin, no drive: a crank on the frame at O, a rod
    hinged on the crank at its tip P (its joint pin of 2 mm radius), and a
    rocker on the frame at Q whose tip is pinned to the rod at P (a loop pin
    on the rod's own hinge axis: the crank and the rocker make a triangle
    with the frame, and the rod turns about P).  The loop pin's diameter
    twice the fit and half of it over twice the joint pin's radius."""
    o, p, q = [0.0, 0.0, 0.1], [0.0, 0.0, 0.14], [0.03, 0.0, 0.1]
    axis = [0, -1, 0]
    base = {
        "involve_scene": 3,
        "bodies": [
            {"name": "Frame", "kind": "fixed"},
            {"name": "Anchor", "kind": "fixed", "position": [0, 0.5, 0]},
            {"name": "Crank", "kind": "hinge", "position": o, "axis": axis,
             "mass": 0.01, "com": [0, 0, 0.02], "inertia": inertia(0.01, 0.02)},
            {"name": "Rod", "kind": "hinge", "parent": "Crank", "position": p,
             "axis": axis, "mass": 0.01, "com": [0.02, 0, 0],
             "inertia": inertia(0.01, 0.02)},
            {"name": "Rocker", "kind": "hinge", "position": q, "axis": axis,
             "mass": 0.01, "com": [-0.015, 0, 0.02],
             "inertia": inertia(0.01, 0.025)},
        ],
        "scenario": {"gravity": [0, 0, 0], "duration": 0.1, "output_rate": 100},
        "solver": {"mode": "tendon"},
        "tendons": {
            "cables": [
                {"name": "tie", "EA": 2000, "diameter": 0.001, "damping": 0.002,
                 "slack": 0.05,
                 "nodes": [
                     {"type": "end", "body": "Frame", "point": [0, 0, 0.1]},
                     {"type": "end", "body": "Anchor", "point": [0, 0, 0.1]},
                 ]}
            ],
            "joints": [{"body": "Rod", "pin": {"radius": 0.002}}],
            "pins": [
                {"name": "knuckle", "body_a": "Rod", "point_a": [0, 0, 0],
                 "body_b": "Rocker",
                 "point_b": [p[0] - q[0], p[1] - q[1], p[2] - q[2]],
                 "axis": axis}
            ],
            "settings": {"step": 0.0005},
        },
    }
    for rel, f, want, why in [
        ("pin_off", OVER, "WARN", "a loop pin's diameter twice DISPLAY_FIT over twice its joint pin's radius"),
        ("pin_fit", UNDER, "none", "a loop pin's diameter half DISPLAY_FIT over twice its joint pin's radius"),
    ]:
        sc = copy.deepcopy(base)
        sc["tendons"]["pins"][0]["diameter"] = 2.0 * 0.002 * f
        write(rel, sc, "pin", want, why)


# crates/design/src/displays.rs: SHAPE_INERTIA_FACTOR (rung AH.8), and the step
# either side of it the shape's pair takes (a factor, as the rule is one)
SHAPE_INERTIA_FACTOR = 2.0
SHAPE_STEP = 1.05


def shape():
    """counterweight_lid's Lid (0.4 kg, its inertia given) with a box shape
    (rung AH.8) solved from its own diagonals (a^2 = 6 (Iyy + Izz - Ixx) / m
    and its cyclic siblings: the solid box whose inertia is the one given),
    centred on its com, its sides scaled by the square root of
    SHAPE_INERTIA_FACTOR times SHAPE_STEP and over it, so the shape's inertia
    is that factor of the given one on every axis."""
    for rel, k, want, why in [
        ("shape_off", SHAPE_INERTIA_FACTOR * SHAPE_STEP, "WARN",
         "a box whose solid inertia is SHAPE_INERTIA_FACTOR x 1.05 the inertia given"),
        ("shape_fit", SHAPE_INERTIA_FACTOR / SHAPE_STEP, "none",
         "a box whose solid inertia is SHAPE_INERTIA_FACTOR / 1.05 the inertia given"),
    ]:
        sc = ladder("counterweight_lid")
        b = next(x for x in sc["bodies"] if x["name"] == "Lid")
        m = b["mass"]
        i = [b["inertia"][n][n] for n in range(3)]
        sides = [math.sqrt(6.0 * (i[(n + 1) % 3] + i[(n + 2) % 3] - i[n]) / m)
                 for n in range(3)]
        b["shape"] = {"type": "box", "size": [x * math.sqrt(k) for x in sides],
                      "offset": {"position": list(b["com"])}}
        write(rel, sc, "plausible", want, why)


def main():
    teeth()
    module()
    radii()
    screw()
    pin()
    shape()
    with open(LIST) as f:
        listed = json.load(f)
    listed = [e for e in listed if not e["scene"].startswith("display/")]
    with open(LIST, "w") as f:
        json.dump(listed + FIXTURES, f, indent=1)
        f.write("\n")


if __name__ == "__main__":
    main()
