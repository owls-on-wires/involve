"""Make the design check's pin_load fixtures under tests/design/pin/load/
(rung AA.5, 1.17.0).

Run ONCE, by hand, from the repository's root (the standard library only):

    python3 -I tests/design/pin/load/make.py

The files it writes are committed; no test runs this script or any Python.
Each scene is an arm on a world hinge whose axis is level (y), its mass
0.1 kg at 50 mm out (x), gravity 9.81 m/s^2 down, no drive: the design
check holds it at its scene pose at every pose of the stroke, and its pin
carries its weight across its axis, m g, exactly.  The cord runs between
two fixed bodies (a tendon scene has one) and carries nothing to the arm.
The pin's `break_load` puts its limit, break_load / safety_factor, 1 %
either side of m g and of m g over PIN_LOAD_SHARE
(crates/design/src/pin_loads.rs), so:

- past (REFUSE): the load 1 % past the limit;
- within (WARN): 1 % within the limit, past its share;
- share (WARN): 1 % past the share of the limit;
- under_share (none): 1 % under the share.

`fixtures.json` lists each with the class and the level the check gives.
"""

import json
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

# crates/design/src/pin_loads.rs: PIN_LOAD_SHARE
PIN_LOAD_SHARE = 0.5
MASS = 0.1
G = 9.81
SAFETY_FACTOR = 2.0


def scene(break_load):
    return {
        "involve_scene": 3,
        "bodies": [
            {"name": "Frame", "kind": "fixed"},
            {"name": "Arm", "kind": "hinge", "axis": [0.0, 1.0, 0.0], "mass": MASS,
             "com": [0.05, 0.0, 0.0],
             "inertia": [[1e-6, 0.0, 0.0], [0.0, 3.4e-4, 0.0], [0.0, 0.0, 3.4e-4]]},
            {"name": "Anchor", "kind": "fixed", "position": [0.0, 0.0, 0.1]},
        ],
        "scenario": {"gravity": [0.0, 0.0, -G], "duration": 0.02, "output_rate": 200.0,
                     "loads": []},
        "solver": {"mode": "tendon"},
        "tendons": {
            "cables": [{"name": "cord", "EA": 2000.0, "diameter": 0.0005, "nodes": [
                {"type": "end", "body": "Frame", "point": [0.0, 0.0, 0.0]},
                {"type": "end", "body": "Anchor", "point": [0.0, 0.0, 0.0]}]}],
            "joints": [{"body": "Arm", "pin": {"radius": 0.0015, "break_load": break_load,
                                               "safety_factor": SAFETY_FACTOR}}],
            "settings": {"step": 0.001},
        },
    }


def main():
    load = MASS * G
    listing = []
    for name, limit, want, why in [
        ("past", load / 1.01, "REFUSE",
         "the arm's weight across its pin 1 % past the pin's limit"),
        ("within", load / 0.99, "WARN",
         "1 % within the pin's limit, past the share of it"),
        ("share", load / (1.01 * PIN_LOAD_SHARE), "WARN",
         "1 % past PIN_LOAD_SHARE of the pin's limit"),
        ("under_share", load / (0.99 * PIN_LOAD_SHARE), "none",
         "1 % under PIN_LOAD_SHARE of the pin's limit"),
    ]:
        d = os.path.join(HERE, name)
        os.makedirs(d, exist_ok=True)
        with open(os.path.join(d, "scene.json"), "w") as f:
            json.dump(scene(limit * SAFETY_FACTOR), f, indent=1)
            f.write("\n")
        listing.append({"scene": "pin/load/" + name + "/scene.json", "class": "pin_load",
                        "want": want, "why": why})
    with open(os.path.join(HERE, "fixtures.json"), "w") as f:
        json.dump(listing, f, indent=1)
        f.write("\n")


if __name__ == "__main__":
    main()
