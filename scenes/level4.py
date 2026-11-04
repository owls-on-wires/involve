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
