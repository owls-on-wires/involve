"""Rung 5.2's cycle at several steps, through run_tendon (the standard
entry point): the readings a step can move (test_level5._reading - the
stroke times, the cruise torques, the home gaps, the landings' peak cord
tensions), one line per step.  Not a test (no test_ prefix): the step
study behind the design record's rung 5.2 entry (finding 9, the
landings' impacts, and the home margins' step dependence); the test
suite's own half-step check is test_5_2_half_step.

    cd involve && python3 tests/level5_steps.py 1 0.5 0.25     # steps in ms
    INVOLVE_L5_VARIANT=cycle_fixes python3 tests/level5_steps.py ...   # a variant

mk2 as designed since rung 5.D (rung 5.2's study ran variant cycle_fixes).
Each run writes out/level5/mk2_cycle[_<variant>]_h<step>ms/ (the 1 ms run
mk2_cycle[_<variant>]/)."""

import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE, os.path.join(os.path.dirname(HERE), "scenes"), os.path.dirname(HERE)]

import test_level5 as T  # noqa: E402

VARIANT = os.environ.get("INVOLVE_L5_VARIANT") or None

if __name__ == "__main__":
    for a in sys.argv[1:]:
        h = float(a) * 1e-3
        run = T._cycle(VARIANT, step=h)
        r = T._reading(run)
        print(f"step {a} ms: {run['r']['substeps']} steps, CPU {run['cpu']:.0f} s, halvings "
              f"{run['r']['solver'].halvings}, events {len(run['r']['events'])}", flush=True)
        print("  " + ", ".join(f"{k} {v * (1e3 if k.startswith(('lip', 'flush')) else 1):.5g}"
                               for k, v in r.items()) + "  (gaps in mm, times s, torques N m, forces N)", flush=True)
