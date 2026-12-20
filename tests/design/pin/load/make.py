"""Make the design check's pin_load fixtures under tests/design/pin/load/
(rung AA.5, 1.17.0).

Run ONCE, by hand, from the repository's root (the standard library only):

    python3 -I tests/design/pin/load/make.py

The files it writes are committed; no test runs this script or any Python.
Each scene is an arm on a world hinge whose axis is level (y), its mass
0.1 kg at 50 mm out (x), gravity 9.81 m/s^2 down, no drive: the design
check holds it at its scene pose at every pose of the stroke, and its pin
carries its weight across its axis, m g, exactly.  The arm is the scene's
one body and its joint the one element: version 19 needs no cord (rung
AN.7: the cord this script wrote before, between two fixed bodies so that
a tendon scene had one, was a stay, which `involve migrate` dropped with
its two bodies in rung AN.6).
The pin's `break_load` puts its limit, break_load / safety_factor, 1 %
either side of m g and of m g over PIN_LOAD_SHARE
(crates/design/src/pin_loads.rs), so:

- past (REFUSE): the load 1 % past the limit;
- within (WARN): 1 % within the limit, past its share;
- share (WARN): 1 % past the share of the limit;
- under_share (none): 1 % under the share.

`fixtures.json` lists each with the class and the level the check gives.
Since rung AN.7 (2.0.0) it writes the scene format's version 19, each scene
as Involve's writer writes it (the body's defaults written out, indented by
one, no newline at the end): the bytes `involve migrate` made in rung AN.6
of the layout it wrote before.
"""

import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))

# crates/design/src/pin_loads.rs: PIN_LOAD_SHARE
PIN_LOAD_SHARE = 0.5
MASS = 0.1
G = 9.81
SAFETY_FACTOR = 2.0


def scene(break_load):
    return {
        "involve_scene": 19,
        "bodies": [
            {"name": "Arm", "kind": "hinge", "material": "default",
             "position": [0.0, 0.0, 0.0], "quaternion": [0.0, 0.0, 0.0, 1.0], "mass": MASS,
             "com": [0.05, 0.0, 0.0],
             "inertia": [[1e-6, 0.0, 0.0], [0.0, 3.4e-4, 0.0], [0.0, 0.0, 3.4e-4]],
             "axis": [0.0, 1.0, 0.0]},
        ],
        "joints": [{"body": "Arm", "pin": {"radius": 0.0015, "break_load": break_load,
                                           "safety_factor": SAFETY_FACTOR}}],
        "scenario": {"gravity": [0.0, 0.0, -G], "duration": 0.02, "output_rate": 200.0},
        "solver": {"step": 0.001},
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
        listing.append({"scene": "pin/load/" + name + "/scene.json", "class": "pin_load",
                        "want": want, "why": why})
    with open(os.path.join(HERE, "fixtures.json"), "w") as f:
        json.dump(listing, f, indent=1)
        f.write("\n")


if __name__ == "__main__":
    main()
