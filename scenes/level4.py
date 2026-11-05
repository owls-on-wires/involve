"""Level 4 scenes: mk2's own assembly, exported by its exporter.

Involve knows nothing about the design (INVOLVE-GOAL.md, boundaries): these
scenes are written by radiant-strike-mk2/src/scene.py (the exporter, which
reads mk2's mechanics and CAD) into radiant-strike-mk2/output/involve/, and
read back here as any scene is.  This module only calls the exporter and
returns the scene with the numbers it is held to (scene.expected: statics,
the coupling estimate - from the scene's own particles and mk2's layout).

    rest(f0, sections)   rung P.6: the exported r4 (or its A-B-C subset) at
                         extension f0, the drum held, settling at rest
    seat(...)            rung P.8: r4's A, foot and B, B on its slide let
                         down onto the foot's lip and pulled onto A's land
                         by the direct drive cord's end
    corner(...)          rung 4.1's calibration: a cord under a constant end
                         tension (a hanging mass) drawn over a sharp edge at
                         0.44 m/s at mk2's particle spacing, frictionless
    cascade(...)         rung 4.1: the A-B-C subset collapsed, its direct
                         drive cord's end drawn 0.8 x travel, then held
"""

import importlib
import os
import sys

MK2_SRC = os.path.join(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))),
                       "radiant-strike-mk2", "src")


def exporter():
    """mk2's exporter module (radiant-strike-mk2/src/scene.py)."""
    if MK2_SRC not in sys.path:
        sys.path.insert(0, MK2_SRC)
    return importlib.import_module("scene")


# The variant P.6 runs: mk2 as built cannot rest (its two drive slots in B's
# collar merge, and the tackle's U has nothing to bear on: GOAL.md design
# record, F3 / Q1), so the exporter's `drive_web` variant opens the return
# angle to the least that keeps the web.  The exporter proves on the CPU that
# the as-built route raises (radiant-strike-mk2/tests/test_scene.py).
VARIANT = "drive_web"


def rest(f0=0.0, sections=4, hold=0.05):
    """Rung P.6's scene: r4 (sections 4: A, foot, bulkhead and drum fixed or
    held, B, C, D+tip sliding; three columns of drive + chains and the three
    blade strings) or its A-B-C subset (sections 3: one column, a direct
    drive cord's end held), at extension f0, held for `hold` s - the first
    SETTLE of it damped.  Returns (Scene, expected)."""
    from involve import Scene
    ex = exporter()
    path, expected = ex.export("r4", sections=sections, f0=f0, tier=1, drive="angle", hold=hold, variant=VARIANT)
    return Scene.load(path), expected


# ---------------------------------------------------------------------------
# Rung P.8: the axial seats on a rigid slide (tier-1 stops)
# ---------------------------------------------------------------------------
def minimum_jerk(a, b, t0, T, n=201):
    """[[t, z]]: z from a to b on the minimum-jerk profile over [t0, t0 + T]
    (zero speed and acceleration at both ends)."""
    import numpy as np
    s = np.linspace(0.0, 1.0, n)
    return [[t0 + T * float(u), a + (b - a) * float(10 * u ** 3 - 15 * u ** 4 + 6 * u ** 5)] for u in s]


def seat(lift=1e-3, lower=0.1, pull_time=0.3, hold=0.05, unload=0.5, adaptive=None, substep=None):
    """Rung P.8's scene: the exporter's r4 A and foot (fixed) and B on a
    rigid slide (play 0), B started `lift` above home (extension f0 =
    lift / travel), a column's share of the tip's load on it, held by a
    test cord straight down the axis from an end above A's top to a pin
    on B's axis at its collar's mid-height (the exporter's "AB" subset),
    laid at the static tension that holds B there.

    Why a test cord and not the drive cord (plan P.8 says "a cord end"):
    the drive cord's way in over A's top hole, moving, is rung 4.1's
    subject, and on this short, stiff cord it does not yet run - drawn
    round the hole's two corners at the 0.3 mm spacing its polyline
    gains and loses tens of microns as particles pass them, 1 N of
    ripple on 69 mm of 5.9 kN cord, which threw the 2.7 g B off the cord
    in the pull (slack, then non-finite at 0.25 s) and, on the let-down,
    left the cord slack on the lip whatever the end's schedule (its laid
    stretch is 9 um); a slack cord in A's 0.07 mm chamber touches A and
    B a particle apart and the coupling guard then needs ~1e-5 s
    substeps (INVOLVE-GOAL.md design record, rung P.8).  The rung's
    subject is the stops; the axis cord pulls B along its slide through
    nothing.

    The end's motion (the one input): after the settle it is let down
    on a minimum-jerk profile over `lower` s by the drop to the lip -
    lift plus home_overtravel, from mechanics' poses - and the stretch
    that takes the cord to `unload` of its laid tension once B stands on
    the lip (EA over the cord's rest length), held `hold` s; then pulled
    up over `pull_time` s by that and B's travel from its start to the
    extended pose (tops_bases at f = 1, where the collar meets the land)
    plus the stretch to mechanics' lock_hub_tension (the drive cord's
    tension at the lock), held `hold` s.  The motion's size is the
    stroke's: nothing in the scene says where either stop is - B stops
    because its sampled faces meet the foot's and A's meshes, and with no
    stop there B would run on by the stretch (microns at the lip, 23 um
    at the land) and the cord would carry only B's loads.

    The exporter writes it twice: first as laid (for the laid tension and
    the cord's length), then with the motion.  Returns (Scene, answer):
    the answer is the exporter's expected() plus the layout and the
    schedule's numbers; the stops themselves the test derives."""
    import numpy as np
    from involve import Scene
    ex = exporter()
    mech = ex.mechanics
    L = ex.layout("r4", VARIANT)
    f0 = lift * 1e3 / L.travel
    travel = (L.travel * (1.0 - f0) + lift * 1e3 + L.home_overtravel) * 1e-3  # lip to land: the travel allowed
    common = dict(sections=2, f0=f0, tier=1, drive="pull", variant=VARIANT, stops={"B": travel}, adaptive=adaptive,
                  substep=substep)
    path0, ex0 = ex.export("r4", hold=ex.SETTLE, name="AB_seat_laid", **common)
    sc0 = Scene.load(path0)
    c = sc0.cables[0]
    T0 = float(ex0["P_static"]["pull#0"])
    s = np.r_[0.0, np.cumsum(np.linalg.norm(np.diff(np.asarray(c.points), axis=0), axis=1))]
    L0 = float(s[-1]) / (1.0 + T0 / c.EA)          # the cord's rest length, end to pin
    _, bs0 = mech.tops_bases(L, f0)
    _, bs1 = mech.tops_bases(L, 1.0)
    drop = (bs0[1] - (L.x_foot[1] - L.home_overtravel)) * 1e-3
    rise = (bs1[1] - bs0[1]) * 1e-3
    P = float(L.lock_hub_tension)
    # the end's displacement along +z (the cord runs down from it to B)
    down = drop + L0 * (1.0 - unload) * T0 / c.EA   # let down: B onto the lip, the cord to unload x T0
    up = rise + L0 * (P - T0) / c.EA                # from where it was laid: B onto the land, the cord to P
    t1 = ex.SETTLE
    t2 = t1 + lower
    t3 = t2 + hold
    t4 = t3 + pull_time
    t5 = t4 + hold
    table = [[0.0, 0.0]] + minimum_jerk(0.0, -down, t1, lower) + minimum_jerk(-down, up, t3, pull_time)
    table.append([t5 + 1.0, up])
    path, expected = ex.export("r4", hold=t5, name="AB_seat", motion=table, **common)
    sc = Scene.load(path)
    expected.update(layout=L, f0=f0, T0=T0, L0=L0, EA=c.EA, drop=drop, rise=rise, pull=P, up=up, down=down,
                    unload=unload, times=(t1, t2, t3, t4, t5), table=table, travel=travel)
    return sc, expected


# ---------------------------------------------------------------------------
# Rung 4.1: a cord drawn moving round sharp corners (the calibration)
# ---------------------------------------------------------------------------
def corner(folder, wrap=True, spacing=None, run=0.1, ramp=0.3, settle=0.03, speed=0.44):
    """Rung 4.1's calibration: rung 1.4's lip (level1.lip: a 0.36 mm cord
    over the sharp edge of a 0.5 mm wall, bent 90 deg, a 0.1 kg mass hanging
    from it on the edge's outer side, the other end drawn away along the
    wall's top at `speed`), frictionless, at mk2's particle spacing (the
    exporter's SPACING, 0.3 mm - over the cord's 0.18 mm radius, so the
    chord between two particles either side of the edge cuts the corner:
    the limitation this rung removes) and with SolverSettings.wrap.

    Why this scene: frictionless, the cord carries the hanging mass's
    weight m g round the edge unchanged once the mass rises at a steady
    speed - a constant end tension - so any ripple in the drawn run's
    tension, and any error in the polyline's length, is the discretisation
    of the corner, not the physics.  The edge is the lip's wedge (its faces
    5 deg clear of the two runs, so the edge alone carries the cord: rung
    1.4's geometry); a square edge with the runs lying on its faces is a
    known limitation (INVOLVE-GOAL.md).  The ramp is minimum-jerk over
    `ramp` s (the mass's acceleration peaks at 1.875 x speed / ramp, 2.75
    m/s^2 at 0.3 s, under g, so the cord stays taut), then `run` s at speed
    - 44 mm, 147 particles drawn over the edge.  The mass's bounce mode is
    excited by the ramp and damped by nothing; it is at f_mass (the
    answer), far from the measured window's content.

    Returns (Scene, answer): level1.lip's answer."""
    import level1
    if spacing is None:
        spacing = exporter().SPACING
    sc, ans = level1.lip(folder, mu=0.0, spacing=spacing, run=run, settle=settle, ramp=ramp, speed=speed,
                         margin_below=0.01)
    sc.solver.wrap = bool(wrap)
    sc.save(os.path.join(folder, "lip.json"))
    return sc, ans


# ---------------------------------------------------------------------------
# Rung 4.1: the cascade on the A-B-C subset
# ---------------------------------------------------------------------------
CASCADE_FRACTION = 0.8      # of the travel: the drive's end is drawn this far
CASCADE_RAMP = 0.2          # s: the minimum-jerk draw
CASCADE_PERIODS = 8         # the hold: this many periods of the slowest axial mode


CASCADE_VARIANT = "no_hop"  # the exporter's drive_web with no hop over A's top (mk2 GOAL.md, rung 4.1)


def cascade(adaptive=1.2, fraction=CASCADE_FRACTION, ramp=CASCADE_RAMP, periods=CASCADE_PERIODS, wrap=True,
            name="ABC_cascade", mu=None, variant=None):
    """Rung 4.1's scene: the exporter's A-B-C subset (A fixed, B and C on
    rigid slides, one column: the direct drive cord from its fixed end on
    A's groove line, in over A's 0 deg top hole and down A's chamber to a
    pin in B's 0 deg collar slot; chain A-C from A's top pin over B's top
    hole to C's base pin; a column's share of the spring and sheath on C),
    collapsed (f0 = 0), at mechanics' friction (`mu` None: the exporter's
    default, lip_friction cord on section - not mu 0: the laid drive slides
    sideways off a facet vertex in A's chamber frictionless; INVOLVE-GOAL.md,
    design record, rung 4.1), solver.adaptive at omega dt `adaptive`, tier 1,
    SolverSettings.wrap (`wrap`).

    The one input is the drive's end: after the settle it is drawn down
    its groove line by d = fraction x travel on a minimum-jerk profile over
    `ramp` s, then held.  Nothing in the scene says where B or C go - C
    rises 2 d only if chain A-C, drawn over B's top as B rises, lifts it
    (the cascade); the test reads both from the body poses.

    The hold: `periods` periods of the slowest axial mode, from the scene's
    own cords and masses - each run a spring EA / l (l its laid length,
    one tension end to end), acting on the bodies through
    the rate its length changes with each body's travel.  Those rates are
    mechanics' cord walk (mechanics._cords: a run's axial length is a sum
    of section tops and bases), differentiated here through tops_bases'
    parts - the drive (its end to B's collar) shortens as B's tops rise,
    chain A-C is A's top to B's top plus B's top to C's base - so the
    hold follows the layout, and no ratio is typed.

    Returns (Scene, answer): the exporter's expected() plus d, the times,
    the slowest mode and the layout."""
    import numpy as np
    from involve import Scene
    ex = exporter()
    mech = ex.mechanics
    variant = variant or CASCADE_VARIANT
    L = ex.layout("r4", variant)
    common = dict(sections=3, f0=0.0, tier=1, drive="pull", mu=mu, variant=variant, adaptive=adaptive,
                  wrap=wrap)
    path0, ex0 = ex.export("r4", hold=ex.SETTLE, name=name + "_laid", **common)
    sc0 = Scene.load(path0)
    d = fraction * L.travel * 1e-3
    # the slowest axial mode: K = sum_runs (EA / l) j j^T over (z_B, z_C),
    # j = d(run length) / d(z_body), from the cord walk's terms
    tp, bs = mech.tops_bases(L, 0.0)

    def runs(zB, zC):
        tB, bC = tp[1] + zB, bs[2] + zC
        return {"drive": tp[0] - (bs[1] + zB), "AC": (tB - tp[0]) + (tB - bC)}
    h = 1e-3
    J = {}
    for k, (dB, dC) in enumerate(((h, 0.0), (0.0, h))):
        a, b = runs(dB, dC), runs(-dB, -dC)
        for r in a:
            J.setdefault(r, [0.0, 0.0])[k] = (a[r] - b[r]) / (2 * h)
    lens = {}
    for c in sc0.cables:
        s = np.linalg.norm(np.diff(np.asarray(c.points), axis=0), axis=1).sum()
        lens["drive" if c.name.startswith("drive") else "AC"] = (float(s), c.EA)
    K = np.zeros((2, 2))
    for r, (l, EA) in lens.items():
        j = np.array(J[r])
        K += EA / l * np.outer(j, j)
    m = {b.name: b.mass for b in sc0.bodies}
    M = np.diag([m["B"], m["C"]])
    w2 = np.linalg.eigvals(np.linalg.solve(M, K)).real
    w_slow = float(np.sqrt(w2.min()))
    hold = periods * 2 * np.pi / w_slow
    t1 = ex.SETTLE
    t2 = t1 + ramp
    t3 = t2 + hold
    # the end runs down A's groove line from where it is laid: -z
    table = [[0.0, 0.0]] + minimum_jerk(0.0, -d, t1, ramp)
    table.append([t3 + 1.0, -d])
    path, expected = ex.export("r4", hold=t3, name=name, motion=table, **common)
    sc = Scene.load(path)
    # The take-up: what each run's taut path needs at mechanics' pose for
    # the drawn extension, against what it has (its taut length collapsed,
    # less d for the drive).  mechanics' cord walk takes the runs' radial
    # parts as "the same in both states"; they are not quite - chain A-C
    # passes B's top hole (0.8 mm for a 0.36 mm cord) level from A's anchor
    # when collapsed, on the hole's floor, and bears on its roof once B has
    # risen (mk2 GOAL.md, design record, Involve rung 4.1) - so the bodies
    # end where the runs' needs meet their lengths: need + J delta = have,
    # J the cord walk's derivatives above.  Both from taut lays (the
    # exporter's lay of the same routes, corners refined: wrap off, so the
    # polyline is the taut length to well under a micron), not from the
    # scene's particles.
    f = d / (L.travel * 1e-3)
    taut = {}
    for tag, ff in (("0", 0.0), ("f", f)):
        pth, _ = ex.export("r4", sections=3, f0=ff, tier=1, drive="pull", mu=0.0, variant=CASCADE_VARIANT,
                           hold=ex.SETTLE, name=f"{name}_taut_{tag}")
        for c in Scene.load(pth).cables:
            key = "drive" if c.name.startswith("drive") else "AC"
            taut.setdefault(key, {})[tag] = float(np.linalg.norm(np.diff(np.asarray(c.points), axis=0), axis=1).sum())
    have = {"drive": taut["drive"]["0"] - d, "AC": taut["AC"]["0"]}
    e = np.array([taut[r]["f"] - have[r] for r in ("drive", "AC")])
    Jm = np.array([J["drive"], J["AC"]])
    take_up = np.linalg.solve(Jm, -e)              # (delta z_B, delta z_C), m
    expected.update(layout=L, d=d, f=f, times=(t1, t2, t3), w_slow=w_slow, hold=hold, table=table, runs=lens, J=J,
                    taut=taut, take_up={"B": float(take_up[0]), "C": float(take_up[1])})
    return sc, expected
