"""Write the clean twins of the dead point with friction on the loop (rung AJ.8, 1.23.1).

Run ONCE, by hand, from the repository's root (the standard library only):

    python3 -I tests/design/singular/dead.py

No test runs it or any Python; the files it writes are committed. The scene
rung AJ.8 warned (a WARN rung AI.7 retired: its run is rigid since the
determined-row rule), singular/dead_friction, is GitHub #22's minimal (issues/triage-2026-12-12,
0026/minimal.json) committed as its report wrote it, its meshes under its
`meshes/`: a crank-rocker (crank 20 mm, coupler 90 mm, rocker 50 mm, ground
80 mm) laid at its extended dead point, crank and coupler in line, an arm on
the rocker whose pad rests on a fixed plate with mu 0.6, the crank on a slow
motor. This script writes its two clean twins beside it, each with the one
change the report ran (each runs the full 0.5 s):

- singular/dead_friction_past: the crank laid 0.25 rad past the dead point,
  the report's three fields (the coupler's `position`, the pin's `point_a`
  and `point_b`) as it gives them;
- singular/dead_friction_mu0: the contact's mu 0.

Every number is the report's; crates/design/src/loops.rs's tests hold the
edits to these and the twin's pin to its closure.
"""

import json
import os
import shutil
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

# the report's 0.25 rad lay ("To reproduce", its last paragraph)
PAST_COUPLER = [0.01555523063016514, 0.01257118928512224, 0]
PAST_POINT_A = [0.08346454807816889, 0.033670004664493755, 0]
PAST_POINT_B = [0.01901977870833403, 0.046241193949616, 0]


def write(name, scene):
    d = os.path.join(HERE, name)
    os.makedirs(d, exist_ok=True)
    with open(os.path.join(d, "scene.json"), "w") as f:
        json.dump(scene, f, indent=1)
        f.write("\n")
    dst = os.path.join(d, "meshes")
    if os.path.isdir(dst):
        shutil.rmtree(dst)
    shutil.copytree(os.path.join(HERE, "dead_friction", "meshes"), dst)


def main():
    with open(os.path.join(HERE, "dead_friction", "scene.json")) as f:
        base = f.read()

    past = json.loads(base)
    for b in past["bodies"]:
        if b["name"] == "Coupler":
            b["position"] = PAST_COUPLER
    pin = past["tendons"]["pins"][0]
    pin["point_a"] = PAST_POINT_A
    pin["point_b"] = PAST_POINT_B
    write("dead_friction_past", past)

    mu0 = json.loads(base)
    mu0["scenario"]["contacts"][0]["mu"] = 0.0
    write("dead_friction_mu0", mu0)


if __name__ == "__main__":
    main()
