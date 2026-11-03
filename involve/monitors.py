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
- `cable_off_groove` (rung 2.4): a body's `grooves` (Body.grooves: each a
  helix of `pitch` and `hand` about `axis` through `axis_origin`, starting
  at angle `phase`, its zone from z0 to z1 along the axis, in the body's
  scene frame).  Every particle TOUCHING the body (stuck or slipping on it)
  inside the zone (z0 - p / 2 to z1 + p / 2) is put in the helix's
  coordinates: w = (z - z0) / p - hand x angle / 2 pi, the angle unwrapped
  along the cable from the first to the last particle on the body, so a
  cord that follows its groove keeps w constant and one that rides into
  the next turn changes it by 1.  The reference turn is the pin's, where
  the cable is pinned to the body (else the touching particles' most
  common one).  It fires when a touching particle is further than half a
  pitch from that turn's centre line along the axis, |w - ref| p > p / 2:
  on its ridge's crest or past it, or riding in another turn.  Radius is
  not checked: a particle touching the body within half a pitch of its
  groove is in the groove or on its own ridge's flank (the take-off over
  the ridge's corner, rung 2.4: up to 0.13 mm off at a 10 deg fleet), and
  a coil riding on a coil is cable_climb's to report (rung 2.5).  Particles
  not touching the body are not in the groove's business: a cord lifted
  off it is slack or paid out.  The detail carries the arc position, the
  particle, its axial offset zeta, its radius from the axis and how many
  particles are off; `groove_worst` keeps the largest |zeta| any touching
  particle has had, the margin a silent run had.
"""

import csv
import math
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


def _rotate_rows(q, V):
    """Rotate each row of V by the unit quaternion q = (x, y, z, w)."""
    u = np.asarray(q[:3], float)
    w = float(q[3])
    return V + 2.0 * np.cross(u, np.cross(u, V) + w * V)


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
        # Grooved bodies (cable_off_groove): one entry per (cable, body, groove).
        from .solver import C_PIN, C_SLIP, C_STICK   # noqa: deferred, the solver imports warp
        self._touch = (C_STICK, C_SLIP)
        self._pin = C_PIN
        self.grooves = []
        for bi, body in enumerate(solver.scene.bodies):
            for gi, g in enumerate(body.grooves or []):
                a = np.asarray(g.get("axis", [0.0, 0.0, 1.0]), float)
                a = a / np.linalg.norm(a)
                e1 = np.array([1.0, 0.0, 0.0]) - a * a[0]
                if np.linalg.norm(e1) < 1e-6:
                    e1 = np.array([0.0, 1.0, 0.0]) - a * a[1]
                e1 = e1 / np.linalg.norm(e1)
                e2 = np.cross(a, e1)
                for info in solver.cable_info:
                    self.grooves.append({"cable": info["name"], "body": body.name, "b": bi, "groove": gi,
                                         "start": info["start"], "end": info["end"], "s": info["s"],
                                         "origin": np.asarray(g.get("axis_origin", [0.0, 0.0, 0.0]), float),
                                         "a": a, "e1": e1, "e2": e2, "pitch": float(g["pitch"]),
                                         "z0": float(g["z0"]), "z1": float(g["z1"]), "hand": float(g.get("hand", 1)),
                                         "phase": float(g.get("phase", 0.0)), "off": False})
        self.groove_checked = 0
        self.groove_worst = 0.0         # the furthest any touching particle has been from its groove (m)

    def check(self, state):
        """Run every monitor on one state (Solver.state()); append and return
        the events new in it."""
        new = []
        new += self._knot_through(state)
        new += self._off_groove(state)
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


    def _off_groove(self, state):
        out = []
        checked = 0
        com = self.solver.body_com
        for gr in self.grooves:
            b = gr["b"]
            sl = slice(gr["start"], gr["end"])
            ct = state["ctype"][sl]
            cb = state["cbody"][sl]
            on = (cb == b) & np.isin(ct, self._touch)
            pinned = (cb == b) & (ct == self._pin)
            if not on.any():
                if gr["off"]:
                    gr["off"] = False
                continue
            idx = np.nonzero(on | pinned)[0]
            i0, i1 = idx[0], idx[-1] + 1
            # body scene frame: R^T (x - X) + com
            X, Q = state["X"][b], state["Q"][b]
            q_inv = np.array([-Q[0], -Q[1], -Q[2], Q[3]])
            x = state["x"][sl][i0:i1]
            loc = _rotate_rows(q_inv, x - X) + com[b] - gr["origin"]
            z = loc @ gr["a"]
            ang = np.unwrap(np.arctan2(loc @ gr["e2"], loc @ gr["e1"]))
            p = gr["pitch"]
            w = (z - gr["z0"]) / p - gr["hand"] * (ang - gr["phase"]) / (2 * math.pi)
            touch = on[i0:i1]
            zlo, zhi = min(gr["z0"], gr["z1"]) - p / 2, max(gr["z0"], gr["z1"]) + p / 2
            touch = touch & (z >= zlo) & (z <= zhi)
            pin_here = pinned[i0:i1]
            if pin_here.any():
                ref = round(float(w[np.nonzero(pin_here)[0][0]]))
            elif touch.any():
                k, cnt = np.unique(np.round(w[touch]).astype(int), return_counts=True)
                ref = int(k[np.argmax(cnt)])
            else:
                continue
            zeta = (w - ref) * p
            bad = touch & (np.abs(zeta) > p / 2)
            checked += int(touch.sum())
            if touch.any():
                self.groove_worst = max(self.groove_worst, float(np.abs(zeta[touch]).max()))
            off = bool(bad.any())
            if off and not gr["off"]:
                j = int(np.argmax(np.where(bad, np.abs(zeta), -1.0)))
                rad = float(np.linalg.norm(loc[j] - gr["a"] * z[j]))
                out.append(Event(t=float(state["t"]), monitor="cable_off_groove", cable=gr["cable"], body=gr["body"],
                                 detail={"s": float(gr["s"][i0 + j]), "particle": int(gr["start"] + i0 + j),
                                         "zeta": float(zeta[j]), "radius": rad, "count": int(bad.sum()),
                                         "groove": gr["groove"]}))
            gr["off"] = off
        self.groove_checked = checked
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
