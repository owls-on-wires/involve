"""Make the design check's law fixtures under tests/design/law/ (rung Z.5, 1.16.0).

Run ONCE, by hand, from the repository's root (the standard library only):

    python3 -I tests/design/law/make.py

The files it writes are committed; no test runs this script or any Python.
Each scene is a ladder case (tests/cases/<case>/scene.json, read here, not
copied by hand) with one thing changed, a step on either side of the `law`
class's threshold (crates/design/src/laws.rs):

- jam / jam_clear: law_wedge (two orthogonal slides, the wedge driven
  forward and back, mu 0.2, so the jam angle 90 deg - atan(0.2) is reached
  at a slope of 1 / mu = 5) with its incline's slope 10 % over (5.5) and
  10 % under (4.5) it;
- liftoff / liftoff_under: cam_liftoff with one of its two pairs, the fast
  (1.02 omega*) and the slow (0.97 omega*);
- overshoot / overshoot_linear: cam_lift with a dwell, a rise and a dwell
  for its table, a spline (which swells past the rows) and linear (which
  does not);
- holding: ratchet_clicks_mu as it is (its tooth's face held, a note);
- past / past_seated (rung Z.5, attempt 2): law_wedge with its table raised
  2 mm at rest (the follower laid into it: the stop's past at rest) and
  raised half of STOP_PAST (1e-6 m), within it;
- jam_down: jam mirrored through the wedge's plane: its sense "<=", its
  table, gravity and load negated (the drive pushes the follower down its
  table, and the follower is held up against it).

`fixtures.json` lists each with the class and the level the check gives.
"""

import copy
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
ROOT = os.path.normpath(os.path.join(HERE, "..", "..", ".."))


def case(name):
    with open(os.path.join(ROOT, "tests", "cases", name, "scene.json")) as f:
        return json.load(f)


def write(name, scene):
    d = os.path.join(HERE, name)
    os.makedirs(d, exist_ok=True)
    with open(os.path.join(d, "scene.json"), "w") as f:
        json.dump(scene, f, indent=1)
        f.write("\n")


def wedge(slope):
    sc = case("law_wedge")
    law = sc["tendons"]["laws"][0]
    (x0, _), (x1, _) = law["profile"]
    law["profile"] = [[x0, 0], [x1, slope * (x1 - x0)]]
    return sc


def raised(dy):
    """law_wedge with its table raised dy (m) along its whole length."""
    sc = case("law_wedge")
    law = sc["tendons"]["laws"][0]
    law["profile"] = [[x, y + dy] for x, y in law["profile"]]
    return sc


def mirrored(slope):
    """wedge(slope) mirrored: its sense "<=", its table, gravity and load negated."""
    sc = wedge(slope)
    law = sc["tendons"]["laws"][0]
    law["sense"] = "<="
    law["profile"] = [[x, -y] for x, y in law["profile"]]
    scn = sc["scenario"]
    scn["gravity"] = [-g for g in scn["gravity"]]
    for ld in scn["loads"]:
        ld["force"] = [[r[0]] + [-v for v in r[1:]] for r in ld["force"]]
    return sc


def one_pair(keep):
    """cam_liftoff with its `keep` pair alone ("slow" or "fast")."""
    sc = case("cam_liftoff")
    cam = "Cam" + keep.capitalize()
    follower = keep.capitalize()
    gone = {"CamSlow", "Slow", "CamFast", "Fast"} - {cam, follower}
    sc["bodies"] = [b for b in sc["bodies"] if b["name"] not in gone]
    sc["drives"] = [d for d in sc["drives"] if d["body"] == cam]
    t = sc["tendons"]
    t["springs"] = [s for s in t["springs"] if s["body_a"] == follower]
    t["laws"] = [l for l in t["laws"] if l["name"] == keep]
    return sc


def dwell(interp):
    sc = case("cam_lift")
    law = sc["tendons"]["laws"][0]
    (x0, _), (x1, top) = law["profile"][0], law["profile"][-1]
    xs = [x0 + (x1 - x0) * k / 4 for k in range(5)]
    law["profile"] = [[xs[0], 0], [xs[1], 0], [xs[2], top / 2], [xs[3], top], [xs[4], top]]
    law["interp"] = interp
    return sc


def main():
    fixtures = []

    def add(name, scene, want, why):
        write(name, scene)
        fixtures.append({"scene": "law/%s/scene.json" % name, "class": "law",
                         "want": want, "why": why})

    add("jam", wedge(5.5), "REFUSE",
        "a wedge's slope 5.5 driven forward at mu 0.2: atan(5.5) is past 90 deg - atan(0.2)")
    add("jam_clear", wedge(4.5), "none",
        "the same at a slope of 4.5: atan(4.5) is under the jam angle")
    add("liftoff", one_pair("fast"), "WARN",
        "the cam turned at 1.02 omega*: the follower leaves the rise's top")
    add("liftoff_under", one_pair("slow"), "none",
        "the cam turned at 0.97 omega*: the return holds it on")
    add("overshoot", dwell("spline"), "WARN",
        "a dwell, a rise and a dwell as a spline: it swells past the rows")
    add("overshoot_linear", dwell("linear"), "none",
        "the same rows linear: no overshoot")
    add("holding", copy.deepcopy(case("ratchet_clicks_mu")), "none",
        "a ratchet driven forward, its tooth's face held (a note, no finding)")
    # STOP_PAST (crates/geom/src/consts.rs), the stop's past, read in b's unit (m on this slide)
    stop_past = 1e-6
    add("past", raised(0.002), "REFUSE",
        "the wedge's table raised 2 mm at rest: the follower laid 2 mm into it")
    add("past_seated", raised(stop_past / 2), "none",
        "the table raised half of STOP_PAST: within it, seated")
    add("jam_down", mirrored(5.5), "REFUSE",
        "jam mirrored: sense <= and its table negated, the follower pushed down past the jam angle")
    with open(os.path.join(HERE, "fixtures.json"), "w") as f:
        json.dump(fixtures, f, indent=1)
        f.write("\n")


if __name__ == "__main__":
    main()
