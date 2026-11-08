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
    lip_tensions(...)    rung 4.2: the cascade on three columns at
                         mechanics' lip friction, with the window its
                         tensions are read over and the wrap angles at the
                         two top holes, from the exporter's taut lay
    tackle(...)          rung 4.3: the drive and chain A-C as one cable
                         round B's collar (the tackle), three columns, the
                         drive's end drawn; `as_built` for mk2's merged
                         drive slots (F3), on the foot's lip, cut short
    saddle(...)          rung 4.3b's calibration: the tackle's U alone,
                         round mk2's filleted web on B (fixed), both ends
                         moved equal and opposite so the cord slides
                         through it at constant length
    extend(...)          rungs 4.4a / 4.4b: the whole of r4, collapsed, the
                         drum turned through the stroke - both windings
    bead_seat(...)       rung 4.4a: a snug string's knot seated on a
                         sharp-rimmed hole under wraps (the is_bead fix)
    snug_hold(...)       rung 4.4a: extend()'s first millisecond, the
                         blade strings' tensions against snug(L)
"""

import importlib
import math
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
            name="ABC_cascade", mu=None, variant=None, columns=1, guides=False):
    """Rung 4.1's scene: the exporter's A-B-C subset (A fixed, B and C on
    rigid slides, one column: the direct drive cord from its fixed end on
    A's groove line, in over A's 0 deg top hole and down A's chamber to a
    pin in B's 0 deg collar slot; chain A-C from A's top pin over B's top
    hole to C's base pin; a column's share of the spring and sheath on C),
    collapsed (f0 = 0), at mechanics' friction (`mu` None: the exporter's
    default, lip_friction cord on section - not mu 0: the laid drive slides
    sideways off a facet vertex in A's chamber frictionless; INVOLVE-GOAL.md,
    design record, rung 4.1), solver.adaptive at omega dt `adaptive`, tier 1,
    SolverSettings.wrap (`wrap`).  `guides` (rung G.3, the fast path):
    every body carries the exporter's guides (export(guides=True), without
    the design check, as level4.tackle's), the scene named `<name>_g`; the
    taut lays the answer is derived from are the same either way.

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
                  wrap=wrap, columns=columns)
    taut_name = name
    if guides:
        common.update(guides=True, design=False)
        name += "_g"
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
    K = np.zeros((2, 2))
    for c in sc0.cables:
        s = float(np.linalg.norm(np.diff(np.asarray(c.points), axis=0), axis=1).sum())
        r = "drive" if c.name.startswith("drive") else "AC"
        lens[r] = (s, c.EA)            # a column's run (the columns are alike)
        j = np.array(J[r])
        K += c.EA / s * np.outer(j, j)  # every column's cord adds its spring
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
                           hold=ex.SETTLE, name=f"{taut_name}_taut_{tag}")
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


# ---------------------------------------------------------------------------
# Rung 4.2: three columns with lip friction - the tensions
# ---------------------------------------------------------------------------
def turn(P, i0, i1):
    """The total turning (rad) of polyline P between its points i0 and i1:
    the sum of the angles between consecutive segments - the wrap a taut
    cord makes there, whether or not the path is planar (a capstan's
    exponent is mu x the integral of the curvature)."""
    import numpy as np
    u = np.diff(np.asarray(P, float)[i0:i1 + 1], axis=0)
    u = u[np.linalg.norm(u, axis=1) > 0]
    u /= np.linalg.norm(u, axis=1)[:, None]
    return float(np.arccos(np.clip(np.einsum("ij,ij->i", u[:-1], u[1:]), -1.0, 1.0)).sum())


def axial_runs(P, cos_axial=None):
    """[(i0, i1)]: the maximal stretches of polyline P (points i0 .. i1)
    whose segments run along the axis (|u . z| over cos 45 deg) - a chain's
    or a drive's straight runs, between the radial passages through the
    holes."""
    import numpy as np
    c = math.cos(math.radians(45.0)) if cos_axial is None else cos_axial
    P = np.asarray(P, float)
    u = np.diff(P, axis=0)
    ax = np.abs(u[:, 2]) > c * np.linalg.norm(u, axis=1)
    out, k = [], 0
    while k < len(ax):
        if not ax[k]:
            k += 1
            continue
        j = k
        while j + 1 < len(ax) and ax[j + 1]:
            j += 1
        out.append((k, j + 1))
        k = j + 1
    return out


def hole_wrap(P):
    """The wrap (rad) a cord's taut polyline P makes through the first
    radial passage between two axial runs - a chain up B's outside, in
    through B's top hole and down B's bore; a drive up A's groove, in
    through A's top hole and down A's chamber - measured from the middle
    of the run before it to the middle of the run after it (the runs are
    straight, so where in them does not matter).  Returns (wrap, (i0,
    i1))."""
    runs = [r for r in axial_runs(P) if r[1] - r[0] >= 2]
    (a0, a1), (b0, b1) = runs[0], runs[1]
    i0, i1 = (a0 + a1) // 2, (b0 + b1) // 2
    return turn(P, i0, i1), (i0, i1)


def lip_tensions(adaptive=1.2, periods=CASCADE_PERIODS, name="ABC3_tensions", guides=False):
    """Rung 4.2's scene: rung 4.1's cascade (level4.cascade) on all three
    of the layout's cord columns - a drive cord and a chain A-C at each
    column's angle, the whole tip load on C - at mechanics' friction (the
    exporter's default: lip_friction for cord on section, the only pair
    the A-B-C subset has).

    The tensions are read while the stroke slides every lip, at the
    minimum-jerk draw's midpoint (t1 + ramp / 2): its speed is the
    largest and its acceleration zero there, and over a window centred on
    it the acceleration is odd, so the bodies' and the cord's inertia
    average out of the window's mean and the tensions are the moving
    statics mechanics._solve_cascade has.  The window is `periods`
    periods of the slowest axial mode AT that pose (level4.cascade's
    mode, from the runs' lengths in the exporter's taut lay at the
    midpoint's extension, every column's cords as springs).

    The wraps the friction acts over are the taut lay's too: chain A-C's
    at B's top hole and the drive's at A's top hole (hole_wrap) - not
    pi: the runs either side lean by the radial offsets between their
    ends, so each is a little under.

    `guides` (rung G.3): the scene on the exporter's guides
    (level4.cascade's `guides`); the taut lays are the same either way.

    Returns (Scene, answer): level4.cascade's answer plus the window
    (t_mid, W), the mode there, the lay's lengths and polylines at the
    midpoint, and the wraps."""
    import numpy as np
    from involve import Scene
    ex = exporter()
    sc, ans = cascade(adaptive=adaptive, periods=periods, name=name, columns=3, guides=guides)
    L = ans["layout"]
    t1, t2, _ = ans["times"]
    ramp = t2 - t1
    t_mid = t1 + ramp / 2
    f_mid = 0.5 * ans["d"] / (L.travel * 1e-3)       # minimum jerk: half the draw at half the time
    pth, _ = ex.export("r4", sections=3, f0=f_mid, tier=1, drive="pull", mu=0.0, variant=CASCADE_VARIANT,
                       hold=ex.SETTLE, name=f"{name}_taut_mid")
    lay = {}
    for c in Scene.load(pth).cables:
        lay["drive" if c.name.startswith("drive") else "AC"] = np.asarray(c.points, float)
    lens = {r: float(np.linalg.norm(np.diff(P, axis=0), axis=1).sum()) for r, P in lay.items()}
    ncol = sum(1 for c in sc.cables if c.name.startswith("AC"))
    EA = sc.cables[0].EA
    K = np.zeros((2, 2))
    for r, l in lens.items():
        j = np.array(ans["J"][r])
        K += ncol * EA / l * np.outer(j, j)
    m = {b.name: b.mass for b in sc.bodies}
    w2 = np.linalg.eigvals(np.linalg.solve(np.diag([m["B"], m["C"]]), K)).real
    w_mid = float(np.sqrt(w2.min()))
    W = periods * 2 * np.pi / w_mid
    wraps = {r: hole_wrap(P) for r, P in lay.items()}
    ans.update(t_mid=t_mid, f_mid=f_mid, window=(t_mid - W / 2, t_mid + W / 2), w_mid=w_mid, lay_mid=lay,
               lens_mid=lens, wrap={r: w[0] for r, w in wraps.items()}, wrap_at={r: w[1] for r, w in wraps.items()},
               columns=ncol)
    return sc, ans


# ---------------------------------------------------------------------------
# Rung 4.3: the tackle round B's collar - the ACE cable as built
# ---------------------------------------------------------------------------
TACKLE_FRACTION = 0.4       # of the travel: B's (the end is drawn what mechanics' walk says that takes)
TACKLE_RAMP = 0.1           # s: the minimum-jerk draw
TACKLE_PERIODS = 8          # the window (and the hold): periods of the slowest axial mode
# mk2 as built now (the exporter's variant None): F3 fixed (rung 4.3b, mk2
# GOAL.md "the tackle's web squared to the loop") - B's two drive slots cut
# parallel to the web's mid-line, the web's base corners filleted 0.54 mm,
# so the U lies on the web's fillets alone.  Rungs 4.3a/4.3b ran the
# exporter's `drive_web` variant (the least return angle that keeps a
# resin web, its corners square): its U turned round a SADDLE - a slot's
# floor-and-wall corner meeting B's base - which the solver does not carry
# (INVOLVE-GOAL.md, known limitations: the saddle corner); the filleted
# part needs no variant.  Wraps on: the drive turns over the rims of A's
# top hole and chain A-C over B's, sharp edges at a spacing over the cord's
# radius (solver docstring, "Wraps"); those rims are tessellated curves,
# measured round their C1 interpolant (solver docstring, "The tessellated
# rim", rung 4.3c).
TACKLE_VARIANT = None
TACKLE_WRAP = True
# The adaptive substep's target omega dt (solver.adaptive): rung 4.2's 1.2.
# Rung 4.3 on the square web ran at 0.6 (at 1.2 the cords at the U's
# saddle corners threw the coupling guard at 42.4 ms); on the filleted web
# with the rims smoothed, 1.2 runs the stroke (rung 4.3c; 0.6 doubled the
# substeps and the run's 45 min budget).
TACKLE_ADAPTIVE = 1.2
# The as-built run (F3): nothing holds B up, so from the first substep the
# cords pull B and C down from home toward the foot's lip; the finding is
# established within the first millisecond, and the fall itself - the
# stack at ~0.3 m/s past cords in 0.07 mm chambers - caught ACE_1 between
# B and C at 1.3 ms (penetration, 21.6 kN; INVOLVE-GOAL.md, rung 4.3).
AS_BUILT_CUT = 1e-3         # s
AS_BUILT_RATE = 1e5         # Hz: the adaptive substep decided every 10 us (at 1 kHz: CouplingUnstable at 0.13 ms)
AS_BUILT_ADAPTIVE = 0.6     # its omega dt, as rung 4.3a ran it (TACKLE_ADAPTIVE was 0.6 then)


def tackle_walk(L):
    """mechanics' cord walk (mechanics._cords) for rung 4.3's two runs a
    column, as functions of B's and C's rise (zB, zC, mm) from the
    collapsed pose: the drive from A's top round B's collar and back to
    A's anchor - tackle_ratio strands between A's top and B's base - and
    chain A-C, A's top to B's top and down to C's base.  The drive's run
    outside A (from the drawn end to A's top) is not in it: the end
    moves, and what it is drawn is the input.  Returns runs(zB, zC) ->
    {run: mm} and J {run: [d/dzB, d/dzC]} (central differences: the walk
    is linear in the poses)."""
    mech = exporter().mechanics
    tp, bs = mech.tops_bases(L, 0.0)
    k = L.p.tackle_ratio

    def runs(zB, zC):
        tB, bB, bC = tp[1] + zB, bs[1] + zB, bs[2] + zC
        return {"drive": k * (tp[0] - bB), "AC": (tB - tp[0]) + (tB - bC)}
    h = 1e-3
    J = {}
    for i, (dB, dC) in enumerate(((h, 0.0), (0.0, h))):
        a, b = runs(dB, dC), runs(-dB, -dC)
        for r in a:
            J.setdefault(r, [0.0, 0.0])[i] = (a[r] - b[r]) / (2 * h)
    return runs, J


def ace_runs(sc):
    """{"drive": [m], "AC": [m]} - each ACE cable's length from its drawn
    end to its anchor pin on A (the drive) and from there to C (the
    chain), from the scene's particles."""
    import numpy as np
    out = {"drive": [], "AC": []}
    for c in sc.cables:
        if not c.name.startswith("ACE"):
            continue
        P = np.asarray(c.points, float)
        s = np.r_[0.0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
        sp = [f["s"] for f in c.features if f["type"] == "pin" and f["body"] == "A"][0]
        out["drive"].append(float(sp))
        out["AC"].append(float(s[-1] - sp))
    return out


def tackle_mode(sc, L, runs_len):
    """The slowest axial mode (rad/s) of B and C on the scene's cords:
    each column's drive and chain a spring EA / l (l from `runs_len`, one
    tension end to end) acting through the cord walk's rates
    (tackle_walk's J; the drawn end held)."""
    import numpy as np
    _, J = tackle_walk(L)
    EA = sc.cables[0].EA
    K = np.zeros((2, 2))
    for r, ls in runs_len.items():
        j = np.array(J[r])
        for l in ls:
            K += EA / l * np.outer(j, j)
    m = {b.name: b.mass for b in sc.bodies}
    w2 = np.linalg.eigvals(np.linalg.solve(np.diag([m["B"], m["C"]]), K)).real
    return float(np.sqrt(w2.min()))


def tackle(adaptive=None, fraction=TACKLE_FRACTION, ramp=TACKLE_RAMP, periods=TACKLE_PERIODS, variant=TACKLE_VARIANT,
           as_built=False, cut=None, name=None, jam_window=5e-3, output_rate=None, wrap=None, guides=False):
    """Rung 4.3's scene: the exporter's A-B-C subset with the ACE cable as
    mk2 has it (export(tackle=True)): on each of the layout's three cord
    columns one cable from a drawn end on A's groove line, in over A's top
    hole, down A's chamber and through B's collar slot, under B's base,
    up the return slot (build.drive_return_deg), round A's top anchor (a
    mid-cord pin declaring its wrap's capacity, e^(2 pi string_friction
    anchor_wraps['A'])) and on as chain A-C over B's top hole to C's base;
    the whole tip load on C; collapsed (f0 = 0); mechanics' friction;
    solver.adaptive at omega dt `adaptive` (TACKLE_ADAPTIVE; AS_BUILT_ADAPTIVE
    as built); tier 1;
    SolverSettings.wrap.

    The one input is the ends: after the settle each is drawn down its
    groove line on a minimum-jerk profile over `ramp` s by what mechanics'
    cord walk says moves B by `fraction` x travel (the drive's run between
    A's top and B's base, tackle_walk: D = -J_drive,B x d) - then held for
    `periods` periods of the slowest axial mode.  Nothing in the scene
    says B moves D over the tackle ratio: B rises only as far as the
    loop, drawn round B's collar, lifts it.  scenario.expect declares B's
    end state (d along z, mechanics' tops_bases) for body_jam and
    stroke_short - read by the monitors only.

    `as_built`: mk2 as built until 2026-11-05 (the exporter's variant
    `f3`: the return at 8 deg, B's two drive slots merged - F3; mk2 has
    since fixed it with a filleted web, rung 4.3b), the loop laid where the guide threads it
    and held there through the lay (a free lay pulls it up the merged
    slot and is refused), A's foot added and B sampled where it stands
    near another body (`stops`, rung P.8's device), B left out of the
    statics (it stands on the foot's lip: as built the cords hold
    nothing of it up) and the drive laid snug.  `cut`: the run's
    duration in s (the as-built run is stopped once its finding is
    established).  `guides` (rung G.2): every body carries the exporter's
    guides (export(guides=True), without the design check: rung G.1's
    verdict on r4 is its own test) - the cords meet A, B and C's guides,
    not their facets; the scenes are named `<name>_g`.

    Returns (Scene, answer): the exporter's expected() plus d, D, the
    times, the window, the walk's J, the layout and the mode."""
    import numpy as np
    from involve import Scene
    ex = exporter()
    mech = ex.mechanics
    variant = "f3" if as_built else variant
    if adaptive is None:
        adaptive = AS_BUILT_ADAPTIVE if as_built else TACKLE_ADAPTIVE
    L = ex.layout("r4", variant)
    name = name or ("ABC3_tackle_as_built" if as_built else f"ABC3_tackle_{variant}")
    d = fraction * L.travel * 1e-3
    _, J = tackle_walk(L)
    D = -J["drive"][0] * d                         # what the end is drawn: the walk's, not a typed ratio
    wrap = TACKLE_WRAP if wrap is None else wrap
    common = dict(sections=3, f0=0.0, tier=1, drive="pull", variant=variant, adaptive=adaptive, wrap=wrap,
                  columns=3, tackle=True)
    if guides:
        common.update(guides=True, design=False)
        name += "_g"
    if as_built:
        # B's travel the scene allows: down to the foot's lip (home_overtravel
        # below home) and up the stroke (the sample margin is 1.2 x this)
        common.update(held_loop=True, foot=True, rest_on=("B",),
                      stops={"B": (L.home_overtravel + fraction * L.travel) * 1e-3})
    path0, ex0 = ex.export("r4", hold=ex.SETTLE, name=name + "_laid", **common)
    sc0 = Scene.load(path0)
    runs0 = ace_runs(sc0)
    w_slow = tackle_mode(sc0, L, runs0)
    hold = periods * 2 * np.pi / w_slow
    t1 = ex.SETTLE
    t2 = t1 + ramp
    t3 = t2 + hold
    table = [[0.0, 0.0]] + minimum_jerk(0.0, -D, t1, ramp)
    table.append([t3 + 1.0, -D])
    tol = sc0.solver.spacing
    expect = [{"body": "B", "axis": [0.0, 0.0, 1.0], "travel": d, "tol": tol, "drive": {"cable": "ACE_0"},
               "window": jam_window, "end_tol": tol}]
    duration = t3 if cut is None else cut
    path, expected = ex.export("r4", hold=duration, name=name, motion=table, expect=expect, output_rate=output_rate,
                               **common)
    sc = Scene.load(path)
    ans = dict(expected, layout=L, d=d, D=D, J=J, times=(t1, t2, t3), w_slow=w_slow, hold=hold, table=table,
               runs=runs0, variant=variant, as_built=as_built)
    if as_built:
        return sc, ans
    # the window: `periods` periods of the slowest mode at the draw's
    # midpoint (rung 4.2's reading), the runs' lengths from the exporter's
    # taut lay at that pose
    t_mid = t1 + ramp / 2
    f_mid = 0.5 * d / (L.travel * 1e-3)
    pth, _ = ex.export("r4", sections=3, f0=f_mid, tier=1, drive="pull", mu=0.0, variant=variant, hold=ex.SETTLE,
                       name=f"{name}_taut_mid", columns=3, tackle=True)
    sm = Scene.load(pth)
    w_mid = tackle_mode(sm, L, ace_runs(sm))
    W = periods * 2 * np.pi / w_mid
    lay = {c.name: np.asarray(c.points, float) for c in sm.cables}
    ans.update(t_mid=t_mid, f_mid=f_mid, window=(t_mid - W / 2, t_mid + W / 2), w_mid=w_mid, lay_mid=lay)
    return sc, ans


# ---------------------------------------------------------------------------
# Rung 4.3b: the U round B's filleted web (the calibration)
# ---------------------------------------------------------------------------
def speed_ramp(v, t0, T, t1, n=400):
    """[[t, x]]: a displacement that reaches speed v on a minimum-jerk
    speed profile over [t0, t0 + T] (zero acceleration and jerk at both
    ends) and runs on at v to t1 - x = v T (5/2 u^4 - 3 u^5 + u^6), the
    integral of v (10 u^3 - 15 u^4 + 6 u^5), then x(t0 + T) + v (t - t0 -
    T).  Piecewise linear between n points (the table a feature's
    `motion` takes)."""
    import numpy as np
    out = [[0.0, 0.0], [t0, 0.0]]
    for t in np.linspace(t0, t1, n)[1:]:
        u = min((t - t0) / T, 1.0)
        x = v * T * (2.5 * u ** 4 - 3 * u ** 5 + u ** 6) + v * max(t - t0 - T, 0.0)
        out.append([float(t), float(x)])
    return out


SADDLE_SPEED = 0.1          # m/s: both ends, equal and opposite (the drive's end peaks at ~0.2 m/s in rung 4.3's draw)
SADDLE_SETTLE = 0.005       # s: damped rest at the laid tension
SADDLE_RAMP = 0.01          # s: the minimum-jerk speed ramp
SADDLE_STEADY = 0.025       # s of steady slide: 2.5 mm, over 8 particle spacings through each turn


def saddle_substep(sc, speed):
    """The calibration's substep: a particle sliding at `speed` moves under
    half the penetration target in one (v dt <= target / 2), so it crosses
    the fillet's facets no faster than the contact resolves them.  B is
    fixed, so no coupling guard bounds it."""
    return sc.solver.penetration_target / (2.0 * speed)


def saddle(folder, mu=None, speed=SADDLE_SPEED, settle=SADDLE_SETTLE, ramp=SADDLE_RAMP, steady=SADDLE_STEADY,
           substep=None, guides=False):
    """Rung 4.3b's calibration: the tackle's U - the drive cord down B's
    drive slot, round the web's filleted base corner, along under the web
    and up the return slot round the other - alone, as the exporter writes
    it (scene.saddle: mk2's B as now built - its two drive slots
    parallel-walled, the web between them filleted at its base corners,
    mechanics._tackle - its own mesh, fixed; the cord laid by the
    exporter's lay() at the solver's spacing all along, at mechanics'
    running hub tension, its ends where the strands leave A's top holes a
    strand's length above B's base).  Here the ends are moved: after
    `settle` s of damped rest, the end at s = 0 (the drive's) drawn up and
    the return end fed down, equal and opposite, reaching `speed` on a
    minimum-jerk speed ramp over `ramp` s and then running `steady` s at
    it - the cord's length between them constant, so it slides through the
    U at the tension it was laid at, the two runs differing by the turns'
    friction alone (the capstan ratio e^(mu Theta)).  `mu` replaces the
    scene's cord-section friction (None: mechanics' lip friction).
    `substep`: saddle_substep's unless given.  `guides` (rung G.2): B
    carries its guides (the exporter's saddle(guides=True)).

    Why this scene: the U's turns are where rung 4.3's tackle threw
    multi-newton single-substep spikes on square corners (a saddle: the
    slot wall's and the slot floor's edges with B's base, crossing), and
    rung 4.3b's first two attempts on the filleted radial-walled web (the
    loop walking into the slot's floor-and-wall corner: INVOLVE-GOAL.md,
    known limitations).  Here every other cause is gone: B is fixed, the
    cord's length between the ends is constant, nothing else loads it.

    Returns (Scene, answer): answer = the exporter's info (mu, radius,
    spacing, fillet, return_deg, run, B_base, turn: the laid particles'
    turning angles) and "T0" (the laid tension), "laid" (the laid points,
    m), "t_steady", "settle", "ramp", "steady", "speed"."""
    import numpy as np
    from involve import Scene
    ex = exporter()
    path, info = ex.saddle(name="U_saddle_g" if guides else None, guides=guides)
    sc = Scene.load(path)
    for b in sc.bodies:
        b.mesh = os.path.abspath(sc.mesh_path(b))
    m = info["mu"] if mu is None else float(mu)
    sc.friction = [[a, b, m if {a, b} == {"cord", "section"} else f] for a, b, f in sc.friction]
    t1 = settle + ramp + steady
    tab = speed_ramp(speed, settle, ramp, t1)
    c = sc.cables[0]
    ends = sorted(c.features, key=lambda f: f["s"])
    ends[0]["motion"] = [[t, 0.0, 0.0, x] for t, x in tab]
    ends[-1]["motion"] = [[t, 0.0, 0.0, -x] for t, x in tab]
    sc.scenario.duration = t1
    sc.solver.substep = saddle_substep(sc, speed) if substep is None else substep
    sc.solver.damping_until = settle
    sc.solver.adaptive = None
    os.makedirs(folder, exist_ok=True)
    sc.path = os.path.join(folder, "saddle.json")
    sc.save(sc.path)
    sc = Scene.load(sc.path)
    ans = dict(info, mu=m, T0=info["tension"], laid=np.asarray(c.points, float), t_steady=settle + ramp,
               settle=settle, ramp=ramp, steady=steady, speed=speed)
    return sc, ans


# ---------------------------------------------------------------------------
# Rung 4.4: r4 whole, drum-driven - both windings
# ---------------------------------------------------------------------------
EXTEND_ADAPTIVE = 1.2       # the adaptive substep's omega dt target: rungs 4.2 - 4.3c's
EXTEND_HOLD = 0.005         # s held at the stroke's end: stroke_short / _over judge the stack there
EXTEND_JAM_WINDOW = 5e-3    # s: body_jam's trailing window (rung 4.3's)
# The design itself since mk2's rung G.1b (2026-11-07): the squared
# fairleads, their rounds whole, the wide string holes - what the exporter's
# variant `fairleads` carried until then (rung 4.4a ran it) - are mk2's
# geometry, and the old sharp fairleads survive only as fault variants
# (sharp_foot, sharp_skirt, short_round, narrow_holes, as_built).
EXTEND_VARIANT = None
# The cable-body coupling is the explicit one (the solver's step 5) at the
# adaptive substep: on collapsed r4 B is tied to A's top anchor by the
# shortest run of chain A-C in each column, and the guard reads omega up to
# ~214,000 rad/s there (rung 4.4a: its over-count, the known limitations),
# a 5 - 9 us substep.  Three implicit couplings were tried at rung 4.4 and
# diverged (INVOLVE-GOAL.md, known limitations).


def extend(adaptive=None, hold=EXTEND_HOLD, variant=EXTEND_VARIANT, name=None, f0=0.0, f1=1.0, duration=None):
    """Rung 4.4's scene (4.4a measures it, 4.4b runs it to a pass): the
    whole of r4 as the exporter writes it
    (export(sections=4): A, the foot and the bulkhead fixed, the drum
    driven, B, C and D+tip on rigid slides; on each of the three cord
    columns the drive and chain A-C as one cable ACE_i - from its pin on
    the drum's hub, round the A foot's finger, up A's groove, in over A's
    top hole, down A's chamber, round B's collar (the tackle), up to A's
    top anchor (a mid-cord pin with its wrap's capacity) and on over B's
    top hole to C's base - chain B-D BD_i from B's base anchor over C's
    top to D; and the three blade strings S_i from their pins on the
    barrel, round the skirt's fairleads, through the bulkhead to their
    knots on the tip), mk2 as designed - the A foot's fingers' fairleads
    and the bulkhead skirt's squared to their cords (`variant`
    EXTEND_VARIANT, None; until mk2's rung G.1b this was the exporter's
    variant `fairleads`: as first built each drive cord turned in its
    finger groove's floor-and-wall corner and each blade string in its
    skirt groove's, saddles - mk2 GOAL.md, Involve rung 4.4a; the fault
    variant as_built runs it so), the cords relaxed in
    the solver's model before t = 0 (the exporter's solver.lay_settle),
    collapsed (f0 = 0), tier 1, mechanics' friction,
    the strings laid snug, SolverSettings.wrap (the cords drawn over
    sharp hole rims at the 0.3 mm spacing: rung 4.1; none on the drum,
    Body.wrap), the explicit coupling at the exporter's adaptive substep,
    omega dt `adaptive` (EXTEND_ADAPTIVE).

    The one input is the drum's angle (the exporter's stroke_angle): at
    rest through the settle, then turned from routes.drum_angle(L, f0)
    to drum_angle(L, f1) on routes.stroke's trapezoidal profile over L.
    extension_time, then held `hold` s.  Nothing in the scene says how
    far any section goes: B rises only as the hub winds in the drive
    round B's collar, C and D only as the chains lift them, and the
    strings pay out only as the barrel unwinds.  scenario.expect declares
    each section's end state (tops_bases at f1 against f0, along z),
    with the drum as the drive, for body_jam and stroke_short / _over -
    read by the monitors only (tol and end_tol one particle spacing).

    `duration` cuts the run short (a probe).  Returns (Scene, answer):
    the exporter's expected() plus the layout, the stroke (table, f(t),
    times) and the expected travels."""
    from involve import Scene
    ex = exporter()
    mech = ex.mechanics
    L = ex.layout("r4", variant)
    tp0, _ = mech.tops_bases(L, f0)
    tp1, _ = mech.tops_bases(L, f1)
    st = ex.stroke_angle(L, f0, f1, ex.SETTLE)
    travel = {k: (tp1[i] - tp0[i]) * 1e-3 for i, k in ((1, "B"), (2, "C"), (3, "D"))}
    tol = ex.SPACING
    expect = [{"body": k, "axis": [0.0, 0.0, 1.0], "travel": v, "tol": tol, "drive": {"body": "Drum"},
               "window": EXTEND_JAM_WINDOW, "end_tol": tol} for k, v in travel.items()]
    name = name or f"r4_extend_f{f0:g}_{f1:g}" + (f"_{variant}" if variant else "")
    path, expected = ex.export("r4", sections=4, f0=f0, f1=f1, tier=1, drive="angle", hold=hold, variant=variant,
                               adaptive=EXTEND_ADAPTIVE if adaptive is None else adaptive, wrap=True, name=name, expect=expect)
    sc = Scene.load(path)
    if duration is not None:
        sc.scenario.duration = float(duration)
    ans = dict(expected, layout=L, stroke=st, travel=travel, f0=f0, f1=f1, hold=hold, variant=variant)
    return sc, ans


def takeoffs(L, sc):
    """{cable: (theta, radius, fairlead)} for each cord the drum winds in
    or pays out: the world angle (rad) of its take-off - where routes.
    windings has it leave the drum, tangent toward its fairlead (the hub's
    drive cords toward A's grooves, the barrel's strings toward the
    skirt's slots: build.tangent_angle, *_DEPARTS) - the winding radius
    the cord's centre rests at (the hub's or the barrel's, L.r_hub / L.r_w,
    mm -> m), and the fairlead's body.  A half-plane through the drum's
    axis at the take-off is fixed in the world; the material crossing it
    is what the winding has taken in or paid out (rung 2.4's measure)."""
    exporter()
    import build
    out = {}
    a_h = build.tangent_angle(L.r_hub, L.r_groove)
    a_b = build.tangent_angle(L.r_w, L.r_skirt_cord)
    for i, c in enumerate(build.column_angles(L)):
        out[f"ACE_{i}"] = (math.radians(c - build.HUB_DEPARTS * a_h), L.r_hub * 1e-3, "Foot")
    for i, a in enumerate(build.blade_string_angles(L)):
        out[f"S_{i}"] = (math.radians(a - build.BLADE_DEPARTS * a_b), L.r_w * 1e-3, "Bulkhead")
    return {k: v for k, v in out.items() if any(c.name == k for c in sc.cables)}


SNUG_DURATION = 1e-3        # s: the rest the strings must hold their laid tension through (300 substeps)


def snug_hold(duration=SNUG_DURATION, variant=EXTEND_VARIANT, hold=True):
    """Rung 4.4a's check that the whole r4 starts at rest under wraps:
    extend()'s scene (the drum at rest through the settle, wraps on, the
    cords relaxed by solver.lay_settle) run for `duration`, every substep
    the blade strings' segments read against the exporter's snug(L).
    `hold`: B, C and D+tip held where they are laid (kind fixed after the
    solver is built, at the substep the free scene's first interval
    chooses) - the scene at rest, nothing else changed; else free on their
    slides, as the stroke runs them.  Returns {cable: (min T, max T)} N, the snug tension,
    the substeps, the settle's last pass's largest move (m), the largest
    string particle speed (m/s) and each moving body's largest excursion
    along z (m).  The solver runs on whatever backend this process has
    (the test runs it in a child on the CPU: INVOLVE_CPU)."""
    import numpy as np
    from involve.solver import Solver
    ex = exporter()
    sc, ans = extend(variant=variant, duration=duration)
    T0 = ex.snug(ans["layout"])
    moving = [b.name for b in sc.bodies if b.kind == "slide"]
    sol = Solver(sc)
    bi = sol.body_index
    if hold:
        # held at the substep the free scene's first interval takes (the
        # adaptive decision on this state), not the ceiling a scene with
        # nothing moving would run at: the same substeps the stroke starts
        # with, the sections' kind fixed from here on
        from involve.solver import K_FIXED
        sol._choose_dt()
        dt = sol.dt
        sol.adaptive = None
        sol._set_dt(dt)
        kind = sol.kind.numpy()
        for k in moving:
            kind[bi[k]] = K_FIXED
        sol.kind.assign(kind)
        sol.has_moving = False
    z0 = {k: float(sol.X.numpy().reshape(-1, 3)[bi[k]][2]) for k in moving}
    dz = {k: 0.0 for k in moving}
    info = {i["name"]: i for i in sol.cable_info}
    S = sorted(k for k in info if k.startswith("S_"))
    lo = {k: math.inf for k in S}
    hi = {k: -math.inf for k in S}
    vmax = 0.0
    while sol.time < duration - 1e-12:
        sol.substep()
        T = sol.tension.numpy()
        v = sol.v.numpy().reshape(-1, 3)
        for k in S:
            a, b = info[k]["start"], info[k]["end"]
            lo[k] = min(lo[k], float(T[a:b - 1].min()))
            hi[k] = max(hi[k], float(T[a:b - 1].max()))
            vmax = max(vmax, float(np.linalg.norm(v[a:b], axis=1).max()))
        X = sol.X.numpy().reshape(-1, 3)
        for k in moving:
            dz[k] = max(dz[k], abs(float(X[bi[k]][2]) - z0[k]))
    moves = getattr(sol, "settle_moves", [])
    return {"T": {k: (lo[k], hi[k]) for k in S}, "snug": T0, "substeps": sol.step_count,
            "settle_passes": len(moves), "settle_last_move": moves[-1] if moves else None, "vmax": vmax,
            "dt": sol.dt, "dz": dz}


# ---------------------------------------------------------------------------
# Rung 4.4a: a snug string's knot seated on a sharp rim, under wraps
# ---------------------------------------------------------------------------
BEAD_SECTIONS = 64          # the hole's polygon: tessellated, its rim a ring of sharp edges
BEAD_RUN = 3e-3             # m of string from the bead down to its held end
BEAD_SUBSTEP = 5e-6         # s: r4's adaptive substep is 5 - 9 us
BEAD_DURATION = 0.01        # s: the fault lost the whole tension within 15 us


def bead_seat(folder, wrap=True, run=BEAD_RUN, substep=BEAD_SUBSTEP, duration=BEAD_DURATION,
              sections=BEAD_SECTIONS):
    """Rung 4.4a's bead regression: one of r4's blade strings at its knot,
    alone.  A fixed plate the tip's thickness (L.p.tip_thickness) with a
    round hole of mk2's cord_hole_diameter (level1.holed_plate, a
    `sections`-gon: its rims are rings of sharp edges, 90 deg turns, which
    SolverSettings.wrap makes wrap features); the knot's bead - the
    exporter's own knot feature on S_0, its diameter read from
    intended_routes - seated on the hole's top rim, its centre
    sqrt(R_b^2 - R_h^2) above the top face (R_h the polygon's apothem, the
    rim's edges); the string straight down the hole's axis, `run` m, to a
    fixed end.  The cord is mk2's (scene.cord: d, EA, density), laid at
    the exporter's snug tension (scene.snug, the strings' 1 % of the hub's
    running tension) with mechanics' cord-on-section friction.  No gravity,
    nothing moves: the answer is the lay itself - every segment carries the
    pretension and the bead stays on its seat.

    The fault it guards (solver.is_bead): to rung 4.3c the bead, whose
    nearest feature is the rim's sharp edge and whose depth was inside
    wrap_owned's band, was left to the wraps, which hold only the cord's
    radius - so nothing held it, and the tension went within 15 us.
    Returns (Scene, answer)."""
    from involve import Scene
    import level1
    import numpy as np
    ex = exporter()
    L = ex.layout("r4", None)
    p = L.p
    cd = ex.cord(L)
    d = float(cd["diameter"])
    _, feats = ex.intended_routes(L, 0.0, "r4", 1)["S_0"]
    (kn,) = [f for f in feats.values() if f["type"] == "knot"]
    R_b = float(kn["diameter"]) / 2
    R_h = p.cord_hole_diameter * 1e-3 / 2
    h = p.tip_thickness * 1e-3 / 2
    if not d / 2 < R_h < R_b:
        raise ValueError("the bead must not fit the hole, and the cord must")
    os.makedirs(folder, exist_ok=True)
    tm = level1.holed_plate(R_h, 4 * R_b, 2 * h, sections)
    assert tm.is_watertight and tm.is_volume
    tm.export(os.path.join(folder, "plate.stl"))
    z_bead = h + math.sqrt(R_b ** 2 - R_h ** 2)
    run = round(run / ex.SPACING) * ex.SPACING
    T0 = float(ex.snug(L))
    mu = p.lip_friction                 # export()'s cord-on-section friction
    sc = Scene()
    sc.scenario.gravity = [0.0, 0.0, 0.0]
    sc.scenario.duration = duration
    sc.solver.spacing = ex.SPACING
    sc.solver.substep = substep
    sc.solver.theta = 1.0
    sc.solver.friction_iterations = 8   # export()'s
    sc.solver.crease = True
    sc.solver.wrap = bool(wrap)
    sc.add_body(name="plate", kind="fixed", mesh="plate.stl", material="section")
    sc.set_friction("cord", "section", mu)
    hole = {"body": "plate", "point": [0.0, 0.0, 0.0], "normal": [0.0, 0.0, 1.0]}
    sc.add_cable(name="S", points=[[0.0, 0.0, z_bead - run], [0.0, 0.0, z_bead]], diameter=d, EA=float(cd["EA"]),
                 density=float(cd["density"]), material="cord", pretension=T0,
                 features=[{"type": "fixed", "s": 0.0},
                           {"type": "knot", "s": run, "diameter": 2 * R_b, "hole": hole}])
    sc.save(os.path.join(folder, "bead.json"))
    return sc, {"T0": T0, "z_bead": z_bead, "R_b": R_b, "R_h": R_h, "run": run, "mu": mu, "EA": float(cd["EA"]),
                "bead_point": np.array([0.0, 0.0, z_bead])}
