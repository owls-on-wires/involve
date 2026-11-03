"""Monitors: named checks that turn solver states into events
(INVOLVE-GOAL.md, "Monitors and events").

An event is data, not a verdict: a record of when, which monitor, where
(the cable and / or body it concerns) and a detail dict with the values that
made it fire.  The summary lists every event; nothing here filters them.

Use:

    mon = Monitors(solver)
    for ...:
        solver.substep()
        mon.check(solver.state())      # returns the events new in this state
    mon.events                         # every event so far, in order
    write_events_csv(mon.events, path) # the trajectory's events.csv

Monitors read only what `Solver.state()` returns, plus the scene and the
solver's layout of particles (which particle a feature landed on), so they
run on the host at whatever rate the caller checks.  A monitor is edge-
triggered: it fires when its condition becomes true, not on every state in
which it stays true, and fires again if the condition clears and recurs.

Implemented so far:

- `knot_through` (rung 1.5): a knot feature that names the `hole` it must
  stay outside of ({body, point, normal}, point and normal in that body's
  scene frame, the normal toward the side the knot belongs on).  It fires
  when the bead's centre crosses the hole's plane to the far side, i.e.
  its signed distance (x - p) . n goes below zero.  Why the plane and not
  the bead's arc position against the cord's crossing of the plate: once a
  bead is through, the cord near it may not cross the plate at all (its
  tail followed it through), so the arc-position test has nothing to
  compare with exactly when it matters; and a bead can reach the far side
  of a holed plate's plane only through the hole (or round the plate's
  edge, which is also a failure to hold).  The point is put where 'through'
  begins - for a plate, its mid-plane: a bead whose centre is past it is
  more than half way through.  The detail carries the arc position of the
  bead, its signed distance and its distance from the hole's axis (a bead
  that went round the plate shows a large one).
"""

import csv
from dataclasses import dataclass, field

import numpy as np


@dataclass
class Event:
    t: float
    monitor: str
    cable: str | None = None
    body: str | None = None
    detail: dict = field(default_factory=dict)

    def as_dict(self):
        return {"t": self.t, "monitor": self.monitor, "cable": self.cable, "body": self.body,
                "detail": dict(self.detail)}


def _rotate(q, v):
    """Rotate v by the unit quaternion q = (x, y, z, w)."""
    u = np.asarray(q[:3], float)
    w = float(q[3])
    v = np.asarray(v, float)
    return v + 2.0 * np.cross(u, np.cross(u, v) + w * v)


class Monitors:
    def __init__(self, solver):
        self.solver = solver
        self.events = []
        self.knots = []
        for info in solver.cable_info:
            for f, k in info["features"]:
                if f.get("type") != "knot" or not f.get("hole"):
                    continue
                hole = f["hole"]
                b = solver.body_index[hole["body"]]
                n = np.asarray(hole["normal"], float)
                self.knots.append({"cable": info["name"], "body": hole["body"], "b": b,
                                    "particle": info["start"] + k, "s": float(info["s"][k]),
                                    "point": np.asarray(hole["point"], float), "normal": n / np.linalg.norm(n),
                                    "through": False})

    def check(self, state):
        """Run every monitor on one state (Solver.state()); append and return
        the events new in it."""
        new = []
        new += self._knot_through(state)
        self.events += new
        return new

    def _knot_through(self, state):
        out = []
        com = self.solver.body_com
        for kn in self.knots:
            b = kn["b"]
            X, Q = state["X"][b], state["Q"][b]
            p = X + _rotate(Q, kn["point"] - com[b])
            n = _rotate(Q, kn["normal"])
            x = state["x"][kn["particle"]]
            side = float(np.dot(x - p, n))
            through = side < 0.0
            if through and not kn["through"]:
                rel = x - p
                out.append(Event(t=float(state["t"]), monitor="knot_through", cable=kn["cable"], body=kn["body"],
                                 detail={"s": kn["s"], "particle": kn["particle"], "side": side,
                                         "off_axis": float(np.linalg.norm(rel - n * np.dot(rel, n)))}))
            kn["through"] = through
        return out


def write_events_csv(events, path):
    """events.csv as INVOLVE-GOAL.md's trajectory boundary names it: time,
    kind, where, value (the detail, as key=value pairs)."""
    with open(path, "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["time", "kind", "where", "value"])
        for e in events:
            where = "/".join(x for x in (e.cable, e.body) if x)
            w.writerow([f"{e.t:.6f}", e.monitor, where,
                        " ".join(f"{k}={v:.6g}" if isinstance(v, float) else f"{k}={v}" for k, v in e.detail.items())])
