"""Level 5 scenes: the saber, mk2 itself, in the tendon mode
(involve/tendon.py; INVOLVE-GOAL.md "Level 5 - the saber (restated for the
tendon mode, 2026-11-08)").

Rung 5.1 - mk2 collapsed, tier 1, the drum's angle prescribed: the
cascade emerges.  Written by mk2's exporter (radiant-strike-mk2/src/
scene.py, export(layout="mk2", tendons=True)): its six sections A - F (A
on the foot, B - F+tip on slides), the drum on its hinge, per column the
drive and chain A-C-E as one route ACE_i (A's top anchor and C's base
anchor vias with mechanics' capstan wraps), chain B-D-F BDF_i (D's base
anchor likewise), the blade strings S_i; each run laid at its
frictionless static tension at f 0, the strings snug; the stops as face
pairs.  No particle lay.

    mk2_stroke(...)      the drum turned from routes.drum_angle(L, 0) to
                         (L, 1) - L.turns - on routes.stroke over
                         L.extension_time after the exporter's 20 ms
                         settle; then the lock: the angle table ends and
                         the motor (mechanics' line at full duty, capped
                         at L.lock_drum_torque) takes the drum for
                         LOCK_HOLD s, as the firmware drives the collars
                         onto their lands

    mk2_cycle(...)       rung 5.2: mk2 at home driven by its own motor
                         (export(drive="motor"): mechanics' torque-speed
                         line, the driver's limit, the firmware's ramp and
                         slow-down by the encoder's count, the joints' and
                         the no-back's friction, the tip's home stop):
                         extend onto the lands, power cut, the button
                         pressed, retract onto the home stops, power cut;
                         the power-offs from the time windows only, never
                         from where anything stops

    mk2_lay(f)           mk2's routes laid at extension f (no stroke)
    drum_path(path, c)   A.2's reference: the design's own winding
                         geometry in an exported scene - the helix from a
                         drum node's anchor to its take-off and the free
                         path round the fairlead to the next fixed node -
                         worked from the nodes and poses, not by the solver

Every number below is a scene input or a numerical setting with its
reason; nothing in a scene is an expected answer, and nothing says how
far anything moves: the one input is the drum's angle (then the motor's
torque line) - in 5.2 the motor alone, with its duty schedule.
"""

import json
import math
import os

import numpy as np

from involve.scene import Scene

OUT = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "out", "level5")

# The tendon solver's step for mk2: rung T.2's for r4 (2e-4 s: r4's stroke at 1e-4 and 2e-4
# agreed on every answer to 1e-4 relative).  mk2's sections move at most at F's ~0.43 m/s at the
# cruise (5 x B's), r4's D at ~0.27 m/s: the same order, the same step.
STEP = 2e-4
# The spans against the meshes every 20 ms of the run (rung T.2's reason: a route through resin
# is a fault of a pose and lasts as long as it; F, the fastest, moves ~9 mm between two checks
# of mk2's 2.2 s stroke; the design check, G.1, holds the geometry at f 0, 0.5 and 1 besides).
ROUTE_INTERVAL = 0.02
# The lock: how long the motor drives after the angle table ends.  Long enough for the collars to
# be pulled onto their stops and the drum to come to rest stalled at its torque limit (the test
# checks it has: every coordinate's speed at the end under SETTLED_SPEED); short against the
# stroke.
LOCK_HOLD = 0.05


def _mk2():
    import level4
    return level4.exporter()


def mk2_stroke(step=STEP, route_interval=ROUTE_INTERVAL, hold=LOCK_HOLD, variant=None, name=None):
    """Rung 5.1's scene (module docstring): mk2 (or its `variant`) at
    f 0, stroked to f 1 with the drum's angle prescribed, then locked by
    the motor for `hold` s.  Returns (Scene, answer): the exporter's
    expected (the routes' statics, each segment's role, the nodes'
    places, the stroke) with the layout L."""
    ex = _mk2()
    L = ex.layout("mk2", variant)
    name = name or "L5_mk2_stroke" + (f"_{variant}" if variant else "")
    path, expected = ex.export("mk2", f0=0.0, f1=1.0, hold=hold, tendons=True, step=step, name=name, lock=True,
                               variant=variant)
    sc = Scene.load(path)
    sc.tendons["settings"]["route_interval"] = float(route_interval)
    sc.save(path)
    return sc, dict(expected, layout=L)


# Rung 5.2: how long the run waits for each stroke - A.4's own window (the stroke within 20 % of
# mechanics' time) plus the firmware's stall test (STALL_MS: the time it takes to call the stall at
# each end).  The user presses the button again at the first window's end.  A stroke that takes
# longer than its window fails A.4 anyway; the window says nothing of how the stroke goes.
TIME_WINDOW = 0.2
# Rung 5.2's step: 1 ms.  The motor-driven run is 4.7 s, 23 k steps at 5.1's 0.2 ms (~9 min of CPU
# in the tendon solver's Python); its first 0.4 s - the ramp, the motor's 12 ms time constant
# (rotor inertia over the line's slope), the cruise - at 1 ms and 0.2 ms agree to 0.05 mm on every
# section and 0.03 % on the drum's angle, the motor's torque to 1e-4 relative (test_5_2_step holds
# it).  Backward Euler's statics are independent of the step, but where a landing leaves the stack is
# not: the whole cycle at CYCLE_STEP / 2 (test_5_2_half_step, through run_tendon) moves the stroke times
# by 2e-4 and the cruise torques by < 1e-5, but the home's rest by 20 - 26 um - the landing is an
# impact, and friction holds the stack wherever the impact leaves it (the design record, rung 5.2
# attempt 3; tests/level5_steps.py takes it to 0.25 ms).
CYCLE_STEP = 1e-3


def mk2_cycle(step=CYCLE_STEP, route_interval=ROUTE_INTERVAL, variant=None, name=None):
    """Rung 5.2's scene: mk2 (or its `variant`) at home, driven by its motor
    (export(drive="motor"): mechanics' torque-speed line and the driver's
    limit, the firmware's speed profile, the joints' friction, the stops
    as face pairs, the tip's home stop): the motor extends from the
    settle until the collars stall it on their lands; the firmware cuts
    the power (LOCKED: the no-back holds) at the settle + (1 +
    TIME_WINDOW) x L.extension_time, by when it has called the stall;
    the button is pressed again STALL_MS later (`press`) and the motor
    retracts until the stack stalls it at home; the power is cut (1 +
    TIME_WINDOW) x L.retraction_time after the press and the run ends
    STALL_MS after that.  Returns (Scene,
    answer) as mk2_stroke."""
    ex = _mk2()
    L = ex.layout("mk2", variant)
    stall = L.p.stall_ms * 1e-3
    off1 = ex.SETTLE + (1 + TIME_WINDOW) * L.extension_time
    press = off1 + stall
    off2 = press + (1 + TIME_WINDOW) * L.retraction_time
    duration = off2 + stall
    name = name or "L5_mk2_cycle" + (f"_{variant}" if variant else "")
    path, expected = ex.export("mk2", f0=0.0, tendons=True, step=step, name=name, drive="motor", press=press,
                               duration=duration, power_off=[off1, off2], variant=variant)
    sc = Scene.load(path)
    sc.tendons["settings"]["route_interval"] = float(route_interval)
    sc.save(path)
    return sc, dict(expected, layout=L)


def mk2_lay(f):
    """mk2's routes laid at extension f (the exporter's tendon export at f,
    no stroke): the scene's path."""
    ex = _mk2()
    path, _ = ex.export("mk2", f0=f, f1=None, tendons=True, name=f"L5_mk2_lay_f{f:g}")
    return path


def _q_mat(q):
    x, y, z, w = q
    return np.array([[1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
                     [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
                     [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)]])


def drum_path(path, cable):
    """The design's own geometry of a winding (A.2's reference; rung 5.1,
    the main session's ruling of 2026-11-08): in the scene at `path` (an
    export at one extension, the bodies where the exporter put them), the
    cord's length from its drum node's anchor to the route's node 2 - the
    first node past the fairlead round, on a body that does not move (the
    Bulkhead's string hole for a blade string, A's top for a drive cord).
    Worked here from the exported nodes and poses alone, not through the
    solver: the take-off on the helix (the anchor's helix of radius r and
    pitch p, its length sqrt(r^2 + (p / 2 pi)^2) a radian - the groove's),
    the free span to the fairlead round's tangent point, the round's arc
    (the span-arc-span path unrolled straight across the cylinder: the
    shortest), the span on to node 2; the two tangent points found
    together by alternating them to 1e-12 m.  Returns {wound, free, xs}
    (m, m, m a radian): the helix from the anchor to the take-off, the
    rest to node 2, the helix's length a radian."""
    sc = json.load(open(path))
    poses = {b["name"]: (_q_mat(b["quaternion"]), np.asarray(b["position"], float)) for b in sc["bodies"]}
    nodes = next(c for c in sc["tendons"]["cables"] if c["name"] == cable)["nodes"]
    dn, wn, n2 = nodes[0], nodes[1], nodes[2]
    assert dn["type"] == "drum" and wn["type"] == "wrap" and n2["type"] in ("via", "end"), cable
    Rd, pd = poses[dn["body"]]
    a = Rd @ np.asarray(dn["axis"], float)
    e1 = Rd @ np.asarray(dn["ref"], float)
    e2 = np.cross(a, e1)
    C = pd + Rd @ np.asarray(dn["point"], float)
    r, cz = dn["radius"], dn["pitch"] / (2 * math.pi)
    xs = math.hypot(r, cz)
    Rw, pw = poses[wn["body"]]
    Cw, aw, R = pw + Rw @ np.asarray(wn["point"], float), Rw @ np.asarray(wn["axis"], float), wn["radius"]
    f1 = np.cross(aw, [0.0, 0.0, 1.0] if abs(aw[2]) < 0.9 else [1.0, 0.0, 0.0])
    f1 /= np.linalg.norm(f1)
    f2 = np.cross(aw, f1)
    R2, p2 = poses[n2["body"]]
    B = p2 + R2 @ np.asarray(n2["point"], float)

    def takeoff(P):
        d = P - C
        x, y = d @ e1, d @ e2
        rho = math.hypot(x, y)
        psi = math.atan2(y, x) - math.acos(r / rho)      # the span leaves along +d/dpsi
        # the turn: the one nearest the exporter's wound hint (the format's `wound`)
        k = round((dn["anchor"] + dn["wound"] - psi) / (2 * math.pi))
        psi += 2 * math.pi * k
        X = C + r * (math.cos(psi) * e1 + math.sin(psi) * e2) + (dn["z"] + cz * (psi - dn["anchor"])) * a
        return psi, X

    def wrap(A):
        dA, dB = A - Cw, B - Cw
        xa, ya, za = dA @ f1, dA @ f2, dA @ aw
        xb, yb, zb = dB @ f1, dB @ f2, dB @ aw
        ra, rb = math.hypot(xa, ya), math.hypot(xb, yb)
        tin = math.atan2(ya, xa) + math.acos(R / ra)
        tout = math.atan2(yb, xb) - math.acos(R / rb)
        dth = (tout - tin) % (2 * math.pi)
        ha, hb = math.sqrt(ra * ra - R * R), math.sqrt(rb * rb - R * R)
        flat = ha + R * dth + hb
        zi = za + (zb - za) * ha / flat
        T = Cw + R * (math.cos(tin) * f1 + math.sin(tin) * f2) + zi * aw
        return T, math.hypot(flat, zb - za)

    P = Cw
    for _ in range(200):
        psi, X = takeoff(P)
        T, rest = wrap(X)
        done = np.linalg.norm(T - P) < 1e-12
        P = T
        if done:
            break
    else:
        raise RuntimeError(f"{cable}: the tangent points did not converge")
    return {"wound": xs * (psi - dn["anchor"]), "free": rest, "xs": xs}
