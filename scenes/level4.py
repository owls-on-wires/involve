"""Level 4 scenes: mk2's own assembly, exported by its exporter.

Involve knows nothing about the design (INVOLVE-GOAL.md, boundaries): these
scenes are written by radiant-strike-mk2/src/scene.py (the exporter, which
reads mk2's mechanics and CAD) into radiant-strike-mk2/output/involve/, and
read back here as any scene is.  This module only calls the exporter and
returns the scene with the numbers it is held to (scene.expected: statics,
the coupling estimate - from the scene's own particles and mk2's layout).

    rest(f0, sections)   rung P.6: the exported r4 (or its A-B-C subset) at
                         extension f0, the drum held, settling at rest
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
