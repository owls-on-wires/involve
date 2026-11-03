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
- `cable_climb` (rung 2.5): a cord on a grooved body (Body.grooves) that
  climbs - leaves the turn its groove carries it in for one it should not
  be in.  Two ways, each judged per (cable, body, groove):

  1. a wrap crossing onto a previous wrap: two parts of the cable near
     the body (touching it, or within `radius` + 2 d of its axis) more
     than half a turn apart along the cable (pi x radius of rest length)
     whose centre lines come closer than one diameter d (segment to
     segment).  Where a real cord would be lifted onto the other - a coil
     on a coil - Involve's cords pass through each other: the solver has
     no cable-cable contact, so the radius a climbing coil would ride at
     (INVOLVE-GOAL.md's first definition, the winding radius plus a
     diameter) is never reached, and the touch is the event, seen at the
     moment the lift would begin (design record, rung 2.5).  Rung 2.5's
     reversed hand: the fairlead on the wraps' side of the take-off, the
     run lies on the wrap below once the fleet passes ~atan(p / sqrt(2 r
     d)), 9.6 deg there.
  2. a take-off moving against the groove's pitch: the take-off (the end
     of the cable's span on the body away from the pin; without a pin, the
     last particle on it) put in the helix's coordinates as
     cable_off_groove puts every touching particle (w, turns counted along
     the cable from the pin's), its axial offset zeta from the pin's turn's
     centre line.  As the drum turns the take-off walks round the body,
     and the groove carries it along the axis by a pitch a turn, toward the
     pin when the cord pays out and away when it winds in; the walk's
     direction is the sign of the change in the wound angle between pin
     and take-off since the first check (judged once it has moved a
     quarter radian).  The monitor fires when zeta lags that axial walk by
     more than half a pitch: the cord is slipping back across the helix,
     the way the take-off came, instead of being carried on.  Rung 2.5's
     short zone: the take-off walks off the end of the helix onto the
     plain barrel, which cannot hold it against the fleet's axial pull,
     and it slides back a pitch into the empty turn it just left.  A
     take-off AHEAD of its walk (onto the wraps of a reversed hand) is
     clause 1's and cable_off_groove's.  A take-off leaving its groove
     over the ridge behind it - rung 2.4's sweep past 14.5 deg - lags,
     and fires this with cable_off_groove.

  The detail carries the clause ("wrap" / "lag"), arc positions, the
  distance or the offset.  `climb_closest` keeps the closest approach of
  two parts of a cable half a turn apart near a grooved body (the margin a
  silent run had; a pitch for wraps side by side in their grooves), and
  `climb_lag_worst` the furthest a take-off has lagged its walk.
"""

import csv
import math
from dataclasses import dataclass, field

import numpy as np
from scipy.spatial import cKDTree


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
        # cable_climb: per groove entry, whether it is climbing, and the
        # wound angle (pin to take-off) at the first check (the walk's origin)
        for gr in self.grooves:
            gr.update(climb_wrap=False, climb_lag=False, psi_first=None, walk=0)
            info = next(i for i in solver.cable_info if i["name"] == gr["cable"])
            k = [kk for f, kk in info["features"] if f.get("type") == "pin" and f.get("body") == gr["body"]]
            gr["pin_k"] = k[0] if k else None
            cab = next(c for c in solver.scene.cables if c.name == gr["cable"])
            gr["d"] = float(cab.diameter)
            gr["radius"] = float(solver.scene.bodies[gr["b"]].grooves[gr["groove"]]["radius"])
        self._l0 = None
        self.climb_closest = math.inf   # closest approach of two parts of a cable half a turn apart (m)
        self.climb_lag_worst = -math.inf  # the furthest a take-off has lagged its walk (m)

    def check(self, state):
        """Run every monitor on one state (Solver.state()); append and return
        the events new in it."""
        new = []
        new += self._knot_through(state)
        new += self._off_groove(state)
        new += self._climb(state)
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


    def _climb(self, state):
        out = []
        if not self.grooves:
            return out
        if self._l0 is None:
            self._l0 = self.solver.l0.numpy()
        com = self.solver.body_com
        for gr in self.grooves:
            b, p, d = gr["b"], gr["pitch"], gr["d"]
            a0, a1 = gr["start"], gr["end"]
            x = state["x"][a0:a1]
            ct, cb = state["ctype"][a0:a1], state["cbody"][a0:a1]
            sig = np.r_[0.0, np.cumsum(self._l0[a0:a1 - 1])]          # rest-length coordinate
            X, Q = state["X"][b], state["Q"][b]
            q_inv = np.array([-Q[0], -Q[1], -Q[2], Q[3]])
            loc = _rotate_rows(q_inv, x - X) + com[b] - gr["origin"]
            z = loc @ gr["a"]
            rad = np.linalg.norm(loc - np.outer(z, gr["a"]), axis=1)
            on = (cb == b) & np.isin(ct, self._touch)

            # 1. a wrap crossing onto a previous wrap
            near = on | (rad < gr["radius"] + 2 * d)
            seg = np.nonzero(near[:-1] & near[1:])[0]                 # segments (i, i + 1) near the body
            wrap, best = None, math.inf
            if len(seg) > 1:
                A, B = x[seg], x[seg + 1]
                L = float(np.max(np.linalg.norm(B - A, axis=1)))
                pairs = cKDTree(0.5 * (A + B)).query_pairs(d + L, output_type="ndarray")
                if len(pairs):
                    i, j = pairs[:, 0], pairs[:, 1]
                    far = np.abs(sig[seg[i]] - sig[seg[j]]) > math.pi * gr["radius"]
                    i, j = i[far], j[far]
                    if len(i):
                        dist = _segment_distance(A[i], B[i], A[j], B[j])
                        k = int(np.argmin(dist))
                        best = float(dist[k])
                        if best < d:
                            wrap = (int(seg[i[k]]), int(seg[j[k]]), best)
            self.climb_closest = min(self.climb_closest, best)
            if wrap and not gr["climb_wrap"]:
                i, j, dist = wrap
                out.append(Event(t=float(state["t"]), monitor="cable_climb", cable=gr["cable"], body=gr["body"],
                                 detail={"clause": "wrap", "s": float(gr["s"][i]), "s_other": float(gr["s"][j]),
                                         "particle": int(a0 + i), "other": int(a0 + j), "distance": dist,
                                         "radius": float(rad[i]), "groove": gr["groove"]}))
            gr["climb_wrap"] = wrap is not None

            # 2. a take-off moving against the groove's pitch
            lag_now = False
            idx = np.nonzero(on | ((cb == b) & (ct == self._pin)))[0]
            if len(idx) > 1:
                i0, i1 = idx[0], idx[-1]
                ang = np.unwrap(np.arctan2(loc[i0:i1 + 1] @ gr["e2"], loc[i0:i1 + 1] @ gr["e1"]))
                w = (z[i0:i1 + 1] - gr["z0"]) / p - gr["hand"] * (ang - gr["phase"]) / (2 * math.pi)
                pk = gr["pin_k"]
                if pk is not None and i0 <= pk <= i1:
                    ref = round(float(w[pk - i0]))
                    k_to = i1 if pk - i0 <= i1 - pk else i0           # the end away from the pin
                    psi_w = float(ang[k_to - i0] - ang[pk - i0])     # wound angle, pin to take-off
                else:
                    k_, cnt = np.unique(np.round(w).astype(int), return_counts=True)
                    ref = int(k_[np.argmax(cnt)])
                    k_to = i1
                    psi_w = float(ang[-1])
                if gr["psi_first"] is None:
                    gr["psi_first"] = psi_w
                dpsi = psi_w - gr["psi_first"]
                if abs(dpsi) > 0.25:
                    gr["walk"] = 1 if dpsi > 0 else -1
                if gr["walk"]:
                    zeta = (w[k_to - i0] - ref) * p
                    ax = 1.0 if gr["hand"] * gr["walk"] > 0 else -1.0  # the way the groove carries the take-off
                    lag = -zeta * ax
                    self.climb_lag_worst = max(self.climb_lag_worst, float(lag))
                    lag_now = lag > p / 2
                    if lag_now and not gr["climb_lag"]:
                        out.append(Event(t=float(state["t"]), monitor="cable_climb", cable=gr["cable"],
                                         body=gr["body"],
                                         detail={"clause": "lag", "s": float(gr["s"][k_to]), "particle": int(a0 + k_to),
                                                 "zeta": float(zeta), "lag": float(lag), "radius": float(rad[k_to]),
                                                 "walk": gr["walk"], "groove": gr["groove"]}))
            gr["climb_lag"] = lag_now
        return out


def _segment_distance(P0, P1, Q0, Q1):
    """Closest distance between segments P0-P1 and Q0-Q1, row by row
    (clamped closest points; parallel pairs fall back to an end)."""
    u, v, w0 = P1 - P0, Q1 - Q0, P0 - Q0
    a = np.einsum("ij,ij->i", u, u)
    b = np.einsum("ij,ij->i", u, v)
    c = np.einsum("ij,ij->i", v, v)
    dd = np.einsum("ij,ij->i", u, w0)
    e = np.einsum("ij,ij->i", v, w0)
    den = a * c - b * b
    ok = den > 1e-12 * a * c
    s = np.where(ok, np.clip((b * e - c * dd) / np.where(ok, den, 1.0), 0.0, 1.0), 0.0)
    t = (b * s + e) / np.maximum(c, 1e-300)
    tc = np.clip(t, 0.0, 1.0)
    s = np.where(t != tc, np.clip((tc * b - dd) / np.maximum(a, 1e-300), 0.0, 1.0), s)
    return np.linalg.norm(w0 + s[:, None] * u - tc[:, None] * v, axis=1)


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
