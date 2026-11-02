"""Involve: a mechanism simulator (rigid bodies + cables + friction).  See
INVOLVE-GOAL.md.  `from involve import Scene, Solver, run`."""

from .scene import Scene, Scenario, SolverSettings, piecewise  # noqa: F401

__version__ = "0.1.0"


def __getattr__(name):
    # The solver imports Warp (and starts the GPU); keep that lazy so reading a
    # scene file costs nothing.
    if name in ("Solver",):
        from .solver import Solver
        return Solver
    if name in ("run",):
        from .run import run
        return run
    raise AttributeError(name)
