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

    mk2_push(...)        rung 5.3: mk2 at home driven by its motor out onto
                         the lands as in mk2_cycle, the power cut (LOCKED:
                         the no-back holds the drum), then mechanics' tip
                         hit (load_scenarios' Tip_hit, 30 N) pushed down
                         the blade's axis on the tip: ramped in over
                         PUSH_RAMP, held PUSH_HOLD, ramped out, and the run
                         held PUSH_HOLD after - the lock's give and its
                         return (stop condition A.5)

    mk2_cycles(n)        rung 5.4: n full cycles of mk2 driven by its motor -
                         each extend onto the lands, power cut (LOCKED),
                         5.3's tip push in and out, the button, retract
                         onto the home stops, power cut (RETRACTED), the
                         button again - one scene, the schedule
                         mk2_cycle's and mk2_push's repeated; the power-offs
                         and presses from the time windows only

    mk2_sweep(mu)        rung 5.5, stop condition B.1: mk2_cycle's motor
                         cycle with the cords' friction over the section
                         lips and the fairleads at `mu` (the design's
                         lip_friction swept; the firmware, the motor, the
                         joints' drag and the anchors' wraps the
                         design's) and the firmware's own timeouts as
                         the power-offs (EXTEND_ / RETRACT_TIMEOUT_MS:
                         at a friction where the stroke runs long or
                         jams, the controller cuts the power when it
                         times out, not at the design's stroke time)

    mk2_cycle(blade=)    rung 5.5, stop condition B.2: rung 5.2's cycle
                         with the saber turned - blade up (the design's
                         case), down or horizontal: the exporter's
                         gravity (scene.BLADE), the routes laid under it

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


def mk2_cycle(step=CYCLE_STEP, route_interval=ROUTE_INTERVAL, variant=None, name=None, blade="up"):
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
    STALL_MS after that.  `blade` (rung 5.5, B.2): the saber's orientation,
    the exporter's (scene.BLADE: gravity's direction; the routes laid
    under it) - the schedule is the same in each, the firmware's windows
    knowing nothing of how the saber is held.  Returns (Scene,
    answer) as mk2_stroke."""
    ex = _mk2()
    L = ex.layout("mk2", variant)
    stall = L.p.stall_ms * 1e-3
    off1 = ex.SETTLE + (1 + TIME_WINDOW) * L.extension_time
    press = off1 + stall
    off2 = press + (1 + TIME_WINDOW) * L.retraction_time
    duration = off2 + stall
    name = name or "L5_mk2_cycle" + (f"_{variant}" if variant else "") + (f"_{blade}" if blade != "up" else "")
    path, expected = ex.export("mk2", f0=0.0, tendons=True, step=step, name=name, drive="motor", press=press,
                               duration=duration, power_off=[off1, off2], variant=variant, blade=blade)
    sc = Scene.load(path)
    sc.tendons["settings"]["route_interval"] = float(route_interval)
    sc.save(path)
    return sc, dict(expected, layout=L)


# Rung 5.3's push (stop condition A.5: "a 30 N push on the tip moves it by L.tip_hit_give", a
# static give).  The push is a load table on the tip, not an impact: it is ramped in over
# PUSH_RAMP and held PUSH_HOLD, so the give is read on a stack at rest; the same out.  The
# ramp is long against the locked stack's ringing (the frictionless run, damped by nothing but
# the cords' own damping, is at rest to 2e-6 m/s 0.1 s into its hold; the design's lips and
# joints damp it sooner), and the test checks the stack is at rest where it reads (every
# coordinate's speed under test_level5.SETTLED_SPEED): these numbers set when, never what.
# PUSH_WAIT after the power cut lets the no-back take the lock's torque before the push (the cut
# is a duty step: the drum is held from the next step).
PUSH_RAMP = 0.2
PUSH_HOLD = 0.3
PUSH_WAIT = 0.05


def tip_hit_force():
    """N: mechanics' tip hit (load_scenarios' Tip_hit) - A.5's '30 N', the
    load mechanics' L.tip_hit_give is worked for."""
    mech = _mk2().mechanics
    return float(next(s for s in mech.load_scenarios() if s.name == "Tip_hit").force)


def mk2_push(step=CYCLE_STEP, route_interval=ROUTE_INTERVAL, variant=None, name=None, frictionless=False):
    """Rung 5.3's scene: mk2 (or its `variant`) at home, extended by its
    motor onto the lands as rung 5.2's cycle extends it (export(drive=
    "motor"): the firmware's profile, its power cut at the settle + (1 +
    TIME_WINDOW) x L.extension_time, by when it has called the lock's
    stall - LOCKED, the no-back holding the drum), no press; then, from
    PUSH_WAIT after the cut, the tip hit (tip_hit_force) pushed on the
    tip down the blade's axis - the exporter's own tip load's body, point
    and direction (scenario: the LED spring and the sheath, down the axis
    with the blade up) - ramped in over PUSH_RAMP, held PUSH_HOLD, ramped
    out over PUSH_RAMP and the run held PUSH_HOLD more.  Nothing in the
    scene says how far the tip gives or what carries the push.
    `frictionless`: mechanics' own model of the give (its unit-load
    method, _solve_cascade at mu 0: every cord's tension uniform between
    its anchors, nothing held back by a lip) - the lips' and fairleads'
    friction (the scene's friction table but the anchors') and the
    slides' drag set to 0, and the stack
    not driven out but laid extended (the exporter's tendon export at f
    1: every run at its frictionless static tension) with the drum held
    at its f 1 angle, as the no-back holds it; the push from PUSH_WAIT
    after the exporter's settle.  (Driven out by the motor with nothing
    to damp the sections' motion but the cords' own damping, the
    frictionless stack rang through the stroke and the lock: over 10 min
    of CPU, the stroke's ringing no part of the question.)  Returns
    (Scene, answer) as mk2_stroke, the answer's "push" the schedule
    {t_on, t_full, t_off, t_free, t_end, force (N), body}."""
    ex = _mk2()
    L = ex.layout("mk2", variant)
    off1 = ex.SETTLE if frictionless else ex.SETTLE + (1 + TIME_WINDOW) * L.extension_time
    t_on = off1 + PUSH_WAIT
    t_full = t_on + PUSH_RAMP
    t_off = t_full + PUSH_HOLD
    t_free = t_off + PUSH_RAMP
    duration = t_free + PUSH_HOLD
    name = name or "L5_mk2_push" + (f"_{variant}" if variant else "") + ("_mu0" if frictionless else "")
    if frictionless:
        path, expected = ex.export("mk2", f0=1.0, f1=None, tendons=True, step=step, name=name, hold=duration,
                                   variant=variant)
    else:
        path, expected = ex.export("mk2", f0=0.0, tendons=True, step=step, name=name, drive="motor",
                                   duration=duration, power_off=[off1], variant=variant)
    sc = Scene.load(path)
    sc.tendons["settings"]["route_interval"] = float(route_interval)
    if frictionless:
        # the lips' and fairleads' friction off; the anchors' (material `capstan`: the wraps round
        # a section's wall that pin a chain there) kept - mechanics' chains end at their anchors
        # (each stage's own spans in its unit load), and an anchor at mu 0 is no anchor at all:
        # the chains would run through them as one cord and the cascade come apart
        sc.friction = [[a, b, (m if "capstan" in (a, b) else 0.0)] for a, b, m in sc.friction]
        for j in sc.tendons.get("joints", []):    # (the angle-driven export writes none: no drag)
            if "parent" in j:                       # a slide on its parent (not the drum's hinge)
                j["mu"], j["drag"] = 0.0, 0.0
    tip = sc.scenario.loads[0]                  # the exporter's tip load (scenario): body, point, direction
    assert tip["body"] == L.secs[-1].letter, tip
    u = np.asarray(tip["force"][0][1:4], float)
    u = u / np.linalg.norm(u)
    P = tip_hit_force()
    tab = [[0.0, 0.0, 0.0, 0.0], [t_on, 0.0, 0.0, 0.0], [t_full, *(P * u)], [t_off, *(P * u)],
           [t_free, 0.0, 0.0, 0.0], [duration, 0.0, 0.0, 0.0]]
    sc.scenario.loads.append({"body": tip["body"], "point": list(tip["point"]), "force": tab})
    sc.save(path)
    push = dict(t_on=t_on, t_full=t_full, t_off=t_off, t_free=t_free, t_end=duration, force=P,
                body=tip["body"], power_off=off1)
    return sc, dict(expected, layout=L, push=push)


# Rung 5.4: three full cycles (stop condition A.7, "steps 1 - 6 repeated three times").
CYCLES = 3


def mk2_cycles(n=CYCLES, step=CYCLE_STEP, route_interval=ROUTE_INTERVAL, variant=None, name=None, push=True):
    """Rung 5.4's scene: mk2 (or its `variant`) at home, driven by its motor
    through `n` full cycles, each exactly as rungs 5.2 and 5.3 drive one:
    the extension from the settle (cycle 1) or the press (cycles 2 on),
    the power cut (1 + TIME_WINDOW) x L.extension_time after its start
    (LOCKED: the no-back holds); with `push`, 5.3's tip hit from
    PUSH_WAIT after the cut - ramped in over PUSH_RAMP, held PUSH_HOLD,
    ramped out, held PUSH_HOLD more; the button pressed when that is over
    (STALL_MS after the cut without the push, as mk2_cycle); the
    retraction onto the home stops, the power cut (1 + TIME_WINDOW) x
    L.retraction_time after the press (RETRACTED); the button pressed
    STALL_MS after that to start the next cycle; the run ends STALL_MS
    after the last cut.  The schedule is times only - the firmware's
    windows and the user's button - never where anything stops or how far
    it moves; every cycle's numbers are the first's.  Returns (Scene,
    answer) as mk2_cycle, the answer's "cycles" a list of one dict a
    cycle: {t_on (the stroke's start), off1, push (mk2_push's schedule,
    or None), press, off2}."""
    ex = _mk2()
    L = ex.layout("mk2", variant)
    stall = L.p.stall_ms * 1e-3
    P = tip_hit_force() if push else None
    cyc, presses, offs = [], [], []
    t_on = ex.SETTLE
    for k in range(int(n)):
        off1 = t_on + (1 + TIME_WINDOW) * L.extension_time
        if push:
            p_on = off1 + PUSH_WAIT
            pz = dict(t_on=p_on, t_full=p_on + PUSH_RAMP, t_off=p_on + PUSH_RAMP + PUSH_HOLD,
                      t_free=p_on + 2 * PUSH_RAMP + PUSH_HOLD, t_end=p_on + 2 * PUSH_RAMP + 2 * PUSH_HOLD,
                      force=P, power_off=off1)
            press = max(off1 + stall, pz["t_end"])
        else:
            pz, press = None, off1 + stall
        off2 = press + (1 + TIME_WINDOW) * L.retraction_time
        cyc.append(dict(t_on=t_on, off1=off1, push=pz, press=press, off2=off2))
        offs += [off1, off2]
        presses.append(press)
        t_on = off2 + stall
        if k < n - 1:
            presses.append(t_on)                # the button again: RETRACTED -> EXTENDING
    duration = offs[-1] + stall
    name = name or (f"L5_mk2_cycles{n}" + ("" if push else "_nopush") + (f"_{variant}" if variant else ""))
    path, expected = ex.export("mk2", f0=0.0, tendons=True, step=step, name=name, drive="motor", press=presses,
                               duration=duration, power_off=offs, variant=variant)
    sc = Scene.load(path)
    sc.tendons["settings"]["route_interval"] = float(route_interval)
    if push:
        tip = sc.scenario.loads[0]              # the exporter's tip load (as mk2_push)
        assert tip["body"] == L.secs[-1].letter, tip
        u = np.asarray(tip["force"][0][1:4], float)
        u = u / np.linalg.norm(u)
        tab = [[0.0, 0.0, 0.0, 0.0]]
        for c in cyc:
            pz = c["push"]
            pz["body"] = tip["body"]
            tab += [[pz["t_on"], 0.0, 0.0, 0.0], [pz["t_full"], *(P * u)], [pz["t_off"], *(P * u)],
                    [pz["t_free"], 0.0, 0.0, 0.0]]
        tab.append([duration, 0.0, 0.0, 0.0])
        sc.scenario.loads.append({"body": tip["body"], "point": list(tip["point"]), "force": tab})
    sc.save(path)
    return sc, dict(expected, layout=L, cycles=cyc)


# Rung 5.5, stop condition B.1: "lip friction 0.05 -> 0.15 in steps of 0.01".  The swept
# coefficient is the design's lip_friction (params.csv: braid over a radiused section lip, "resin is
# higher - measure"): the scene's cord-section and cord-fairlead pairs, the two mechanics' statics
# take it at (e^(mu pi) over a lip, e^(mu pi / 2) round a fairlead; GOAL.md's open "Friction" item).
# The anchors' wraps (material capstan, string_friction) and the drum's grooves keep theirs - a
# separate coefficient, UHMWPE wrapped on itself and the drum, and the one that pins each chain to
# its anchor (rung 5.3: at mu 0 an anchor is no anchor) - and the joints' drag, a force
# (joint_friction, N, the fit's), is the design's: B.1 asks what the CORDS' friction does.  The
# grid's ends and step are B.1's own.
SWEEP_MU = (0.05, 0.15)
SWEEP_STEP = 0.01
SWEEP_PAIRS = ("section", "fairlead")    # the friction table's materials the cord meets at a lip


def sweep_mus():
    """B.1's grid: SWEEP_MU's ends in SWEEP_STEPs, rounded to the step's
    own digits (0.05, 0.06, ..., 0.15)."""
    n = int(round((SWEEP_MU[1] - SWEEP_MU[0]) / SWEEP_STEP))
    return [round(SWEEP_MU[0] + k * SWEEP_STEP, 10) for k in range(n + 1)]


def mk2_sweep(mu, step=CYCLE_STEP, route_interval=ROUTE_INTERVAL, name=None):
    """Rung 5.5's B.1 scene: mk2 as designed at home, driven through one
    cycle by its motor as mk2_cycle drives it, with the cords' friction
    over every section lip and fairlead at `mu` (SWEEP_PAIRS; the scene's
    friction table, the rest of it the design's).  The firmware is the
    design's (built for the design's lip_friction: MIN_PWM, the profile,
    the timeouts) - a prototype whose lips turn out rougher runs the same
    controller.  The power-offs are the firmware's own timeouts
    (firmware_config's EXTEND_TIMEOUT_MS / RETRACT_TIMEOUT_MS): the
    controller cuts the power at the stall it calls at each end, and at
    the latest when the stroke times out - a stroke that jams is stalled
    by then, one that runs long has its time; the windows of mk2_cycle
    (1.2 x the design's stroke times) would cut a slower stroke short and
    call it a jam.  The motor held stalled at its end until the timeout
    pulls as the firmware's lock does (the driver's limit) or creeps home
    at HOME_PWM, so the ends' statics are the firmware's.  Nothing in the
    scene says whether, or where, the stack stops.  Returns (Scene,
    answer) as mk2_cycle, the answer's "mu" the swept value."""
    ex = _mk2()                     # (puts mk2's src/ on the path: firmware_config is there)
    import firmware_config as fw
    L = ex.layout("mk2")
    stall = L.p.stall_ms * 1e-3
    off1 = ex.SETTLE + fw.value(L, "EXTEND_TIMEOUT_MS") * 1e-3
    press = off1 + stall
    off2 = press + fw.value(L, "RETRACT_TIMEOUT_MS") * 1e-3
    duration = off2 + stall
    name = name or f"L5_mk2_sweep_mu{mu:g}"
    path, expected = ex.export("mk2", f0=0.0, tendons=True, step=step, name=name, drive="motor", press=press,
                               duration=duration, power_off=[off1, off2])
    sc = Scene.load(path)
    sc.tendons["settings"]["route_interval"] = float(route_interval)
    hit = 0
    for row in sc.friction:
        if "cord" in row[:2] and any(m in row[:2] for m in SWEEP_PAIRS):
            row[2] = float(mu)
            hit += 1
    if hit != len(SWEEP_PAIRS):
        raise ValueError(f"the friction table {sc.friction}: not one cord pair for each of {SWEEP_PAIRS}")
    sc.save(path)
    return sc, dict(expected, layout=L, mu=float(mu))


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
