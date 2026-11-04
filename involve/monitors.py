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

- `body_jam` (rung 3.6): a driven body's drive at its limit while the
  stroke's expected motion is absent.  The scene declares the motion it
  expects in `scenario.expect`: {body, axis, travel, tol, drive, window,
  follow} - over the stroke the `drive` carries `body` `travel` metres
  along `axis` (world).  The drive is what moves it:

  - {"cable": name} - a cable's prescribed end (a `fixed` feature with a
    `motion` table; with several, {"cable", "s"} picks one by arc
    position).  A prescribed displacement has no force limit: its limit is
    reached when it is ADVANCING and the body is not following.  Its
    progress is the moved particle's displacement along `axis`, its stroke
    the table's largest;
  - {"body": name} of an `angle` or `velocity` drive - the same, its
    progress the driven body's angle, its stroke the table's range (or
    velocity x duration);
  - {"body": name} of a `motor` drive - its limit is its STALL: the
    motor's speed under `stall` (default 0.05) of its no-load speed at the
    duty it is given, i.e. its torque within that of the stall torque.

  Judged over the trailing `window` seconds of checks (the caller checks
  often enough to have several in a window).  A prescribed drive: the
  motion its advance there should have carried the body, e = (drive
  advance) x travel / (drive stroke), is over `tol` and the body advanced
  along `axis` by less than `follow` (default 0.5) of it.  The ratio
  travel / stroke is the scene's own end-state declaration (what the
  stroke should do), not a law the solver is told: a cord's stretch, a
  tackle's 2 : 1, a winding's ratio are all inside it, and a body that
  lags its drive by its cord's stretch follows at ~1.  A motor: stalled
  through the window while the body advanced less than `tol` and is short
  of `travel` by more than `tol`.  `tol` is the smallest motion judged
  (well above the contacts' and the cord's noise; a scene sets it).  The
  detail carries the drive's advance in its own units, the motion it
  should have made, the body's advance and its progress so far, and for a
  cable drive the tension at the moved end (the force the drive is
  applying); `jam_worst` keeps, per entry, the least follow ratio judged
  (body / expected advance over a window), the margin a silent run had.
  Only entries carrying `tol` (with `drive` and `window`) are judged by
  body_jam (rung P.3: an entry may declare only its end state).

Batch 1 (rung P.3; each method's docstring has the full semantics; each
keeps the margin a silent run had, listed by `report()`, which
involve.run writes into summary.md):

- `penetration`: a contact deeper than solver.penetration_target - a body
  sample at the substep's end (bb_depth_end), per (sampled body, other
  body); a cable particle found inside a body before the push-out
  (contact_depth), per (cable, body).
- `pin_ratio`: the tension ratio across a pin and the cable's contact with
  the pinned body around it, against the pin feature's `capacity`.  Every
  pin's largest tension is reported.
- `cable_overload`: a segment over Cable.break_load / safety_factor.
- `cable_slack`: a scenario.taut run all under slack_tension for its
  window while its ends do not close; names what the slack touches.
- `stroke_short` / `stroke_over`: an expect entry's body short of / past
  `travel` by more than `end_tol`, judged once after the stroke's end.
- `body_tilt`: a body's axis more than Body.tilt's limit from its t = 0
  direction carried with the reference body.

Rung P.5 (the motor; Drive's torque_limit / current / stall_window):

- `motor_stall`: a motor drive's hinge turning slower than its
  stall_fraction (default 0.05) of no-load x |duty|, with the duty not 0,
  continuously for the drive's `stall_window` - the firmware's own stall
  (mk2: no encoder progress for stall_ms while driven).  Fires at the
  first check a window after the speed fell under the threshold.
- `motor_current`: a motor's current (state "motor_current", from its
  current line) above the drive's declared `current.limit`.

A monitor sees only the states it is given: an event shorter than the
interval between checks (a one-substep penetration, a slack spell under
the window) is caught only if a check falls in it, so a run that must
time an event finely checks often (involve.run checks at the output
rate).

Declarations are read from `Monitors(solver, scene)`'s scene (default the
solver's own): the same run can be judged against several variants of what
it declares (tests/test_monitors.py).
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
    def __init__(self, solver, scene=None):
        """`scene` (default: the solver's own) is where the monitors read
        their DECLARATIONS from - the fields no solver kernel reads (a pin's
        capacity, a cable's break load, scenario.taut and expect, a body's
        tilt, the penetration target): the same run can be judged against
        a variant of its scene that differs only in what it declares, which
        is the variant's own run to the bit (the solver never reads them,
        and runs are deterministic).  The variant must have the solver's
        bodies and cables, with the same features in the same order."""
        self.solver = solver
        self.scene = scene if scene is not None else solver.scene
        self.events = []
        self.knots = []
        self._features = self._declared_features()
        for info in solver.cable_info:
            for f, k in self._features[info["name"]]:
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
        from .solver import C_FIXED, C_PIN, C_SLIP, C_STICK   # noqa: deferred, the solver imports warp
        self._touch = (C_STICK, C_SLIP)
        self._pin = C_PIN
        self._fixed = C_FIXED
        self.grooves = []
        for bi, body in enumerate(self.scene.bodies):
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
            cab = next(c for c in self.scene.cables if c.name == gr["cable"])
            gr["d"] = float(cab.diameter)
            gr["radius"] = float(self.scene.bodies[gr["b"]].grooves[gr["groove"]]["radius"])
        # A body with several grooves (rung P.6: a drum with three zones on
        # a hub and three on a barrel round it, the two sets at the same
        # heights): a particle is judged only against the grooves of the
        # zone it is in - within half the gap to the next groove radius of
        # the body, and within the groove's z range +- half a pitch - so a
        # cord in one zone is not read against another zone's helix.  A
        # body with one groove judges every particle touching it, as before.
        for gr in self.grooves:
            radii = sorted({float(g["radius"]) for g in self.scene.bodies[gr["b"]].grooves})
            gaps = [abs(r - gr["radius"]) for r in radii if abs(r - gr["radius"]) > 0]
            gr["multi"] = len(self.scene.bodies[gr["b"]].grooves) > 1
            gr["band"] = 0.5 * min(gaps) if gaps else math.inf
        self._l0 = None
        self.climb_closest = math.inf   # closest approach of two parts of a cable half a turn apart (m)
        self.climb_lag_worst = -math.inf  # the furthest a take-off has lagged its walk (m)
        # body_jam: one entry per scenario.expect entry that names a drive.
        self.jams = []
        X0 = solver.X.numpy().reshape(-1, 3)[:solver.nb]
        x0 = solver.x.numpy().reshape(-1, 3)[:solver.n] if solver.n else np.zeros((0, 3))
        for ex in self.scene.scenario.expect or []:
            dr = ex.get("drive")
            if not dr or "tol" not in ex:
                continue                # not a body_jam entry (a stroke_short / _over one only: rung P.3)
            ax = np.asarray(ex["axis"], float)
            ax = ax / np.linalg.norm(ax)
            b = solver.body_index[ex["body"]]
            j = {"body": ex["body"], "b": b, "axis": ax, "travel": float(ex["travel"]), "tol": float(ex["tol"]),
                 "window": float(ex["window"]), "follow": float(ex.get("follow", 0.5)),
                 "stall": float(ex.get("stall", 0.05)), "X0": X0[b].copy(), "hist": [], "jam": False,
                 "cable": None, "particle": None, "seg": None, "drive_b": None, "kind": None}
            if "cable" in dr:
                info = next(i for i in solver.cable_info if i["name"] == dr["cable"])
                moved = [(f, k) for f, k in info["features"] if f.get("type") == "fixed" and f.get("motion")]
                if "s" in dr:
                    moved = [(f, k) for f, k in moved if abs(f["s"] - dr["s"]) < 1e-12]
                if len(moved) != 1:
                    raise ValueError(f"body_jam: cable {dr['cable']!r} has {len(moved)} moved ends matching {dr}")
                f, k = moved[0]
                tab = np.asarray(f["motion"], float)
                p = info["start"] + k
                j.update(kind="prescribed", cable=info["name"], particle=p,
                         seg=p if p < info["end"] - 1 else p - 1, x0=x0[p].copy(),
                         stroke=float(np.abs(tab[:, 1:] @ ax).max()))
            else:
                d = next(x for x in solver.scene.drives if x.body == dr["body"])
                j["drive_b"] = solver.body_index[d.body]
                if d.type == "angle":
                    a = np.asarray(d.angle, float)[:, 1]
                    j.update(kind="prescribed", stroke=float(np.abs(a - a[0]).max()))
                elif d.type == "velocity":
                    j.update(kind="prescribed", stroke=abs(float(d.velocity)) * solver.scene.scenario.duration)
                elif d.type == "motor":
                    j.update(kind="motor", noload=float(d.noload_speed), duty=d.duty)
                else:
                    raise ValueError(f"body_jam: drive type {d.type!r}")
            if j["kind"] == "prescribed" and not j["stroke"] > 0.0:
                raise ValueError(f"body_jam: the drive on {ex['body']!r} has no stroke")
            self.jams.append(j)
        self.jam_worst = [math.inf for _ in self.jams]
        self._init_batch1(X0)
        self._init_motors()

    def _init_motors(self):
        """Rung P.5's monitors, one entry per motor drive: motor_stall
        (drives with a stall_window), motor_current (drives with a
        current limit).  Every motor's slowest stalled spell and largest
        current are kept for the report."""
        sol, sc = self.solver, self.scene
        self.motors = []
        for d in sc.drives:
            if d.type != "motor":
                continue
            b = sol.body_index[d.body]
            ax = np.asarray(sol.scene.bodies[b].axis, float)
            ax = ax / np.linalg.norm(ax)
            cur = d.current or {}
            self.motors.append({"body": d.body, "b": b, "axis": ax, "noload": float(d.noload_speed),
                                "duty": d.duty, "window": None if d.stall_window is None else float(d.stall_window),
                                "fraction": float(d.stall_fraction), "since": None, "stalled": False,
                                "longest": 0.0, "limit": None if cur.get("limit") is None else float(cur["limit"]),
                                "over": False, "i_max": 0.0, "tau_max": 0.0})

    def _declared_features(self):
        """{cable name: [(feature dict from self.scene, particle k)]}: the
        solver's features (where each landed) with the declaring scene's
        dicts, which may carry fields the solver's do not (a capacity, a
        hole)."""
        out = {}
        for info in self.solver.cable_info:
            try:
                cab = next(c for c in self.scene.cables if c.name == info["name"])
            except StopIteration:
                raise ValueError(f"monitors: the declaring scene has no cable {info['name']!r}") from None
            if len(cab.features) != len(info["features"]) or any(
                    f.get("type") != g.get("type") or abs(float(f.get("s", 0.0)) - float(g.get("s", 0.0))) > 1e-12
                    for f, (g, _) in zip(cab.features, info["features"])):
                raise ValueError(f"monitors: cable {info['name']!r}'s features differ from the solver's")
            out[info["name"]] = [(f, k) for f, (_, k) in zip(cab.features, info["features"])]
        return out

    def _init_batch1(self, X0):
        """Rung P.3's monitors: penetration, pin_ratio, cable_overload,
        cable_slack, stroke_short / stroke_over, body_tilt (module
        docstring)."""
        sol, sc = self.solver, self.scene
        # penetration: one flag per (sampled body, other body) pair and per
        # cable; the deepest seen of each kind (the margin a silent run had)
        self.pen_target = float(sc.solver.penetration_target)
        self._s_body = sol.s_body.numpy()[:sol.ns].copy() if sol.ns else np.zeros(0, np.int32)
        self._pen_bb = {}
        self._pen_cable = {}
        self.pen_worst_bb = 0.0
        self.pen_worst_cable = 0.0
        self._bodies = [b.name for b in sol.scene.bodies]
        # pin_ratio: every pin is followed (its tension reported); those that
        # declare a `capacity` are judged
        self.pins = []
        for info in sol.cable_info:
            for f, k in self._features[info["name"]]:
                if f.get("type") != "pin":
                    continue
                cap = f.get("capacity")
                self.pins.append({"cable": info["name"], "body": f["body"], "b": sol.body_index[f["body"]],
                                  "start": info["start"], "end": info["end"], "p": info["start"] + k,
                                  "s": float(info["s"][k]), "capacity": None if cap is None else float(cap),
                                  "over": False, "ratio_worst": 1.0, "T_max": 0.0})
        # cable_overload: cables that declare a break load
        self.overloads = []
        for info in sol.cable_info:
            cab = next(c for c in sc.cables if c.name == info["name"])
            if cab.break_load is None:
                continue
            limit = float(cab.break_load) / float(cab.safety_factor)
            self.overloads.append({"cable": info["name"], "start": info["start"], "end": info["end"],
                                   "s": info["s"], "limit": limit, "break_load": float(cab.break_load),
                                   "safety_factor": float(cab.safety_factor), "over": False, "worst": 0.0})
        # cable_slack: scenario.taut runs
        self.tauts = []
        for tr in sc.scenario.taut or []:
            info = next(i for i in sol.cable_info if i["name"] == tr["cable"])
            s = info["s"]
            k0 = int(np.argmin(np.abs(s - float(tr["s0"]))))
            k1 = int(np.argmin(np.abs(s - float(tr["s1"]))))
            k0, k1 = min(k0, k1), max(k0, k1)
            if k1 == k0:
                raise ValueError(f"cable_slack: run {tr} of cable {tr['cable']!r} spans no segment")
            self.tauts.append({"cable": info["name"], "a": info["start"] + k0, "b": info["start"] + k1,
                               "s0": float(s[k0]), "s1": float(s[k1]), "after": float(tr.get("after", 0.0)),
                               "window": float(tr["window"]), "since": None, "d_since": None, "slack": False,
                               "longest": 0.0})
        self.slack_tension = float(sc.solver.slack_tension)
        # stroke_short / stroke_over: scenario.expect entries with end_tol
        self.strokes = []
        for ex in sc.scenario.expect or []:
            if "end_tol" not in ex:
                continue
            ax = np.asarray(ex["axis"], float)
            ax = ax / np.linalg.norm(ax)
            b = sol.body_index[ex["body"]]
            end = float(ex["end"]) if ex.get("end") is not None else self._stroke_end(ex.get("drive"))
            self.strokes.append({"body": ex["body"], "b": b, "axis": ax, "travel": float(ex["travel"]),
                                 "end_tol": float(ex["end_tol"]), "end": end,
                                 "judge_at": end + float(ex.get("end_window", 0.0)), "X0": X0[b].copy(),
                                 "judged": False, "progress": None})
        # body_tilt: bodies that declare a tilt limit
        self.tilts = []
        for bi, body in enumerate(sc.bodies):
            if not body.tilt:
                continue
            a = np.asarray(body.tilt.get("axis", [0.0, 0.0, 1.0]), float)
            a = a / np.linalg.norm(a)
            q0 = np.asarray(sol.scene.bodies[bi].quaternion, float)
            a0 = _rotate(q0, a)                              # the axis at t = 0, world
            ref = body.tilt.get("relative_to")
            r = None
            if ref is not None:
                r = sol.body_index[ref]
                qr = np.asarray(sol.scene.bodies[r].quaternion, float)
                a0 = _rotate(np.array([-qr[0], -qr[1], -qr[2], qr[3]]), a0)   # ... in the reference's frame
            self.tilts.append({"body": body.name, "b": bi, "axis": a, "ref": ref, "r": r, "a_ref": a0,
                               "limit": float(body.tilt["limit"]), "over": False, "worst": 0.0})

    def _stroke_end(self, dr):
        """When the stroke a scenario.expect entry declares has ended, from
        its drive: a prescribed table's end (the first time from which the
        table holds its last value - tables often carry a clamp row beyond
        the scenario's end), a motor's when its duty returns to 0 for good,
        and the scenario's end for a velocity drive, a motor whose duty
        never returns to 0, or no drive."""
        sol = self.solver
        T = float(sol.scene.scenario.duration)

        def table_end(tab):
            tab = np.asarray(tab, float)
            k = len(tab) - 1
            while k > 0 and np.array_equal(tab[k - 1, 1:], tab[-1, 1:]):
                k -= 1
            return float(tab[k, 0])

        if not dr:
            return T
        if "cable" in dr:
            info = next(i for i in sol.cable_info if i["name"] == dr["cable"])
            moved = [f for f, _ in info["features"] if f.get("type") == "fixed" and f.get("motion")]
            if "s" in dr:
                moved = [f for f in moved if abs(f["s"] - dr["s"]) < 1e-12]
            if len(moved) != 1:
                raise ValueError(f"stroke: cable {dr['cable']!r} has {len(moved)} moved ends matching {dr}")
            return table_end(moved[0]["motion"])
        d = next(x for x in sol.scene.drives if x.body == dr["body"])
        if d.type == "angle":
            return table_end(d.angle)
        if d.type == "motor" and d.duty:
            tab = np.asarray(d.duty, float)
            if tab[-1, 1] == 0.0:
                return table_end(tab)
        return T

    def check(self, state):
        """Run every monitor on one state (Solver.state()); append and return
        the events new in it."""
        new = []
        new += self._knot_through(state)
        new += self._off_groove(state)
        new += self._climb(state)
        new += self._body_jam(state)
        new += self._penetration(state)
        new += self._pin_ratio(state)
        new += self._overload(state)
        new += self._slack(state)
        new += self._stroke(state)
        new += self._tilt(state)
        new += self._motors(state)
        self.events += new
        return new

    def report(self):
        """Lines for summary.md (write_summary's notes): what the silent
        monitors measured - the margin a run had - and every pin's tension
        (INVOLVE-GOAL.md: every pin reports the tension ratio across it;
        an end pin's tension is the load its anchorage carries)."""
        lines = [f"penetration: deepest body-body contact {self.pen_worst_bb:.3e} m, deepest cable entry "
                 f"{self.pen_worst_cable:.3e} m (target {self.pen_target:.1e} m)"]
        for p in self.pins:
            cap = "no capacity declared" if p["capacity"] is None else f"capacity {p['capacity']:.4g}"
            lines.append(f"pin {p['cable']}@{p['s']:.6g} on {p['body']}: largest tension {p['T_max']:.6g} N, "
                         f"worst ratio {p['ratio_worst']:.6g} ({cap})")
        for o in self.overloads:
            lines.append(f"cable {o['cable']}: largest tension {o['worst']:.6g} N against break load / SF "
                         f"{o['limit']:.6g} N")
        for tr in self.tauts:
            lines.append(f"taut run {tr['cable']} {tr['s0']:.6g}..{tr['s1']:.6g}: longest slack spell "
                         f"{tr['longest']:.6g} s (window {tr['window']:g} s)")
        for st in self.strokes:
            prog = "not judged" if st["progress"] is None else f"{st['progress']:.9g} m"
            lines.append(f"stroke {st['body']}: progress {prog} against travel {st['travel']:.9g} +- "
                         f"{st['end_tol']:.3g} m at t = {st['judge_at']:.6g} s")
        for tl in self.tilts:
            lines.append(f"tilt {tl['body']}: worst {tl['worst']:.6e} rad (limit {tl['limit']:.6e})")
        for m in self.motors:
            lim = "no limit declared" if m["limit"] is None else f"limit {m['limit']:.6g} A"
            win = "not judged" if m["window"] is None else f"window {m['window']:g} s"
            lines.append(f"motor {m['body']}: largest torque {m['tau_max']:.6g} N m, largest current "
                         f"{m['i_max']:.6g} A ({lim}); longest stalled spell {m['longest']:.6g} s ({win})")
        return lines

    def _motors(self, state):
        """motor_stall and motor_current (module docstring).

        motor_stall: stalled at a check = the duty (the drive's table at the
        check's time) is not 0 and the hinge's speed |W . axis| is under
        stall_fraction x noload x |duty|.  The spell starts at the first
        stalled check; the monitor fires at the first check at least
        stall_window after that, once a spell (a check not stalled ends
        it and re-arms the monitor).  The detail carries the speed, the
        threshold, when the spell began, the duty, the applied torque and
        the current.

        motor_current: fires when state motor_current goes above the
        drive's current.limit (strictly: a driver chopping at exactly its
        limit holds the current AT it, so a limit declared at the driver's
        own is never crossed - declare the rating the run is judged
        against, e.g. the driver's continuous current), re-arms when it
        falls back to or under it."""
        from .scene import piecewise
        out = []
        t = float(state["t"])
        tau_all = state.get("motor_torque")
        cur_all = state.get("motor_current")
        for m in self.motors:
            b = m["b"]
            duty = float(piecewise(m["duty"], t)[0]) if m["duty"] else 1.0
            speed = abs(float(np.asarray(state["W"][b], float) @ m["axis"]))
            tau = float(tau_all[b]) if tau_all is not None else math.nan
            cur = float(cur_all[b]) if cur_all is not None else math.nan
            m["tau_max"] = max(m["tau_max"], abs(tau)) if math.isfinite(tau) else m["tau_max"]
            m["i_max"] = max(m["i_max"], cur) if math.isfinite(cur) else m["i_max"]
            thresh = m["fraction"] * m["noload"] * abs(duty)
            stalled = duty != 0.0 and speed < thresh
            if m["window"] is not None:
                if stalled:
                    if m["since"] is None:
                        m["since"] = t
                    spell = t - m["since"]
                    m["longest"] = max(m["longest"], spell)
                    if spell >= m["window"] - 1e-12 and not m["stalled"]:
                        m["stalled"] = True
                        out.append(Event(t=t, monitor="motor_stall", body=m["body"],
                                         detail={"speed": speed, "threshold": thresh, "noload": m["noload"],
                                                 "duty": duty, "since": m["since"], "window": m["window"],
                                                 "torque": tau, "current": cur}))
                else:
                    m["since"] = None
                    m["stalled"] = False
            if m["limit"] is not None and math.isfinite(cur):
                over = cur > m["limit"]
                if over and not m["over"]:
                    out.append(Event(t=t, monitor="motor_current", body=m["body"],
                                     detail={"current": cur, "limit": m["limit"], "torque": tau, "duty": duty,
                                             "speed": speed}))
                m["over"] = over
        return out

    def _penetration(self, state):
        """Any contact deeper than solver.penetration_target: a sample of a
        body inside another body at the END of the substep (bb_depth_end,
        rung 3.2: after the contact solve - the trial depth bb_depth holds a
        landing body's v dt, which the same substep removes), one event per
        (sampled body, other body); and a cable particle that a substep's
        contact refresh found inside a body deeper than the target before it
        pushed it out (contact_depth - how far into the surface the cable
        got, measured past its radius, the particle's own contact
        distance), one event per (cable, body)."""
        out = []
        t = float(state["t"])
        tgt = self.pen_target
        d = state["bb_depth_end"]
        if len(d):
            self.pen_worst_bb = max(self.pen_worst_bb, float(d.max()))
            other = state.get("bb_other", np.full(len(d), -1))
            deep = d > tgt
            now = {}
            for i in np.nonzero(deep)[0]:
                key = (int(self._s_body[i]), int(other[i]))
                if key not in now or d[i] > d[now[key]]:
                    now[key] = int(i)
            for key, i in now.items():
                if not self._pen_bb.get(key):
                    a, o = key
                    out.append(Event(t=t, monitor="penetration", body=self._bodies[a],
                                     detail={"kind": "body", "other": self._bodies[o] if o >= 0 else "?",
                                             "depth": float(d[i]), "target": tgt, "sample": i,
                                             "count": int(np.sum(deep & (self._s_body == a) & (other == o)))}))
            self._pen_bb = {k: k in now for k in set(self._pen_bb) | set(now)}
        cd = state["contact_depth"]
        if len(cd):
            self.pen_worst_cable = max(self.pen_worst_cable, float(cd.max()))
            now = {}
            for info in self.solver.cable_info:
                sl = slice(info["start"], info["end"])
                deep = np.nonzero(cd[sl] > tgt)[0]
                for j in deep:
                    key = (info["name"], int(state["cbody"][info["start"] + j]))
                    if key not in now or cd[info["start"] + j] > cd[info["start"] + now[key]]:
                        now[key] = int(j)
                for key, j in list(now.items()):
                    if key[0] != info["name"] or self._pen_cable.get(key):
                        continue
                    p = info["start"] + j
                    b = key[1]
                    out.append(Event(t=t, monitor="penetration", cable=info["name"],
                                     body=self._bodies[b] if b >= 0 else None,
                                     detail={"kind": "cable", "depth": float(cd[p]), "target": tgt,
                                             "s": float(info["s"][j]), "particle": p}))
            self._pen_cable = {k: k in now for k in set(self._pen_cable) | set(now)}
        return out

    def _pin_ratio(self, state):
        """A pin's tension ratio against the capacity it declares.  The
        ratio is taken across the pin AND the cable's contact with the
        pinned body around it: on each side, out to the last particle that
        touches the same body (stuck or slipping) before the cable touches
        another body, reaches a held particle (fixed or pinned) or ends,
        the span with the pin is its anchorage, and the tensions compared
        are those of the segments leaving that span.  A gap of free
        particles inside the span is bridged: rung 2.4's cord leaves the
        groove's bottom three particles before it last touches the ridge's
        corner, and that corner is part of the wrap (rung 2.4's own reading
        takes the take-off as the last particle on the drum).  Why the span: a pin stands in for a wrap the
        scene does not model, and whatever of the cable it does model lying
        on the same body (a drum's dead turns, rung 2.4; a cord through
        the hole beside a capstan) is part of the same anchorage - judged
        alone, the pin's share would depend on how much of the wrap the
        scene happens to resolve.  With nothing touching beside it the span
        is the pin, and the ratio is that of its two segments, tension[p -
        1] against tension[p].  An END pin (the span reaches the cable's
        end) holds its own segment's tension against the tension leaving
        the span: rung 2.4's T_pin / T_takeoff over the wound turns, which
        a stuck wrap holds within e^(mu theta) of its turns.  max / min of
        the two; a side at or under slack_tension against a loaded one is
        an infinite ratio (no wrap holds a load against nothing); both
        slack, nothing is held and nothing judged.  Fires when the ratio
        exceeds the declared capacity; every pin's largest tension and
        worst ratio are kept for the summary."""
        out = []
        t = float(state["t"])
        T, ct, cb = state["tension"], state["ctype"], state["cbody"]
        for p in self.pins:
            i, b = p["p"], p["b"]
            a0, a1 = p["start"], p["end"]

            on = (cb[a0:a1] == b) & np.isin(ct[a0:a1], self._touch)
            stop = ((cb[a0:a1] >= 0) & (cb[a0:a1] != b)) | np.isin(ct[a0:a1], (self._fixed, self._pin))
            j = i - a0
            r_on, r_stop = on[j + 1:], stop[j + 1:]           # beyond the pin, toward the cable's end
            n_r = int(np.argmax(r_stop)) if r_stop.any() else len(r_on)
            hit = np.nonzero(r_on[:n_r])[0]
            i1 = i + 1 + int(hit[-1]) if len(hit) else i
            l_on, l_stop = on[:j][::-1], stop[:j][::-1]       # before it, toward the start
            n_l = int(np.argmax(l_stop)) if l_stop.any() else len(l_on)
            hit = np.nonzero(l_on[:n_l])[0]
            i0 = i - 1 - int(hit[-1]) if len(hit) else i
            left = T[i0 - 1] if i0 > a0 else (T[i - 1] if i > a0 else T[i])
            right = T[i1] if i1 < a1 - 1 else (T[i] if i < a1 - 1 else T[i - 1])
            hi, lo = max(left, right), min(left, right)
            p["T_max"] = max(p["T_max"], float(hi))
            if hi <= self.slack_tension:
                ratio = 1.0
            elif lo <= self.slack_tension:
                ratio = math.inf
            else:
                ratio = float(hi / lo)
            p["ratio_worst"] = max(p["ratio_worst"], ratio)
            over = p["capacity"] is not None and ratio > p["capacity"]
            if over and not p["over"]:
                out.append(Event(t=t, monitor="pin_ratio", cable=p["cable"], body=p["body"],
                                 detail={"s": p["s"], "particle": i, "ratio": ratio, "capacity": p["capacity"],
                                         "T_left": float(left), "T_right": float(right), "span": i1 - i0 + 1}))
            p["over"] = over
        return out

    def _overload(self, state):
        """A segment's tension over the cable's break load / safety factor
        (Cable.break_load, Cable.safety_factor).  One event per crossing,
        at the most loaded segment."""
        out = []
        t = float(state["t"])
        for o in self.overloads:
            T = state["tension"][o["start"]:o["end"] - 1]
            k = int(np.argmax(T))
            o["worst"] = max(o["worst"], float(T[k]))
            over = bool(T[k] > o["limit"])
            if over and not o["over"]:
                out.append(Event(t=t, monitor="cable_overload", cable=o["cable"],
                                 detail={"tension": float(T[k]), "limit": o["limit"], "break_load": o["break_load"],
                                         "safety_factor": o["safety_factor"], "s": float(o["s"][k]),
                                         "particle": o["start"] + k,
                                         "count": int(np.sum(T > o["limit"]))}))
            o["over"] = over
        return out

    def _slack(self, state):
        """A run the scene declares should be taut (scenario.taut: {cable,
        s0, s1, after, window}) carrying zero tension - every segment from
        s0 to s1 under solver.slack_tension - continuously for `window`
        seconds while its two ends (the particles at s0 and s1) are not
        coming together: the distance between them at the check is at
        least what it was when the slack spell began.  A run whose ends
        close is slackening because it is being let out, which is not a
        fault; one whose ends hold or part at zero tension is not pulling
        what it should (a cut, a cord that never took up, a loop off its
        collar).  Judged from `after` (default 0); the spell is timed from
        the first check it is seen in.  The detail names what the slack
        particles touch (the bodies they are in contact with)."""
        out = []
        t = float(state["t"])
        T, x = state["tension"], state["x"]
        for tr in self.tauts:
            if t < tr["after"] - 1e-12:
                continue
            a, b = tr["a"], tr["b"]
            slack = bool(np.all(T[a:b] < self.slack_tension))
            dist = float(np.linalg.norm(x[b] - x[a]))
            if not slack:
                tr["since"] = None
                tr["slack"] = False
                continue
            if tr["since"] is None:
                tr["since"], tr["d_since"] = t, dist
            dur = t - tr["since"]
            tr["longest"] = max(tr["longest"], dur)
            fire = dur >= tr["window"] - 1e-12 and dist >= tr["d_since"]
            if fire and not tr["slack"]:
                cbk = state["cbody"][a:b + 1]
                touch = sorted({self._bodies[int(k)] for k in cbk if k >= 0})
                out.append(Event(t=t, monitor="cable_slack", cable=tr["cable"],
                                 detail={"s0": tr["s0"], "s1": tr["s1"], "since": tr["since"], "duration": dur,
                                         "T_max": float(T[a:b].max()), "distance": dist,
                                         "opened": dist - tr["d_since"],
                                         "touches": ",".join(touch) if touch else "nothing"}))
            tr["slack"] = fire
        return out

    def _stroke(self, state):
        """A stroke that ends short of or past its declared end state
        (scenario.expect entries carrying `end_tol`): the body's progress
        along `axis` (its com from its start) against `travel`, judged
        ONCE, at the first check at or after `end` + `end_window` (end:
        the entry's `end`, else the drive's, Monitors._stroke_end).
        stroke_short when travel - progress > end_tol (the detail's
        shortfall), stroke_over when progress - travel > end_tol."""
        out = []
        t = float(state["t"])
        for st in self.strokes:
            if st["judged"] or t < st["judge_at"] - 1e-12:
                continue
            st["judged"] = True
            prog = float((state["X"][st["b"]] - st["X0"]) @ st["axis"])
            st["progress"] = prog
            short = st["travel"] - prog
            base = {"progress": prog, "travel": st["travel"], "end_tol": st["end_tol"], "end": st["end"]}
            if short > st["end_tol"]:
                out.append(Event(t=t, monitor="stroke_short", body=st["body"], detail={**base, "shortfall": short}))
            elif -short > st["end_tol"]:
                out.append(Event(t=t, monitor="stroke_over", body=st["body"], detail={**base, "excess": -short}))
        return out

    def _tilt(self, state):
        """A nominally coaxial body tilted beyond its declared angle
        (Body.tilt: {limit, relative_to, axis}): the angle between the
        body's `axis` (its own frame, default z) now and that axis as it
        was at t = 0, carried with the reference body (`relative_to`; none:
        the world).  So 'coaxial' is the scene's lay, and a reference that
        turns takes its child's nominal axis with it."""
        out = []
        t = float(state["t"])
        for tl in self.tilts:
            a = _rotate(state["Q"][tl["b"]], tl["axis"])
            ref = tl["a_ref"] if tl["r"] is None else _rotate(state["Q"][tl["r"]], tl["a_ref"])
            ang = float(math.atan2(np.linalg.norm(np.cross(a, ref)), float(np.dot(a, ref))))
            tl["worst"] = max(tl["worst"], ang)
            over = ang > tl["limit"]
            if over and not tl["over"]:
                out.append(Event(t=t, monitor="body_tilt", body=tl["body"],
                                 detail={"tilt": ang, "limit": tl["limit"],
                                         "relative_to": tl["ref"] or "world"}))
            tl["over"] = over
        return out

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


    def _in_zone(self, gr, state, on, pinned):
        """(on, pinned) of one groove entry's cable restricted to the
        particles in that groove's zone (a body with several grooves):
        radius within the entry's band, height within its z range +- half
        a pitch, in the body's scene frame."""
        b = gr["b"]
        sl = slice(gr["start"], gr["end"])
        X, Q = state["X"][b], state["Q"][b]
        q_inv = np.array([-Q[0], -Q[1], -Q[2], Q[3]])
        loc = _rotate_rows(q_inv, state["x"][sl] - X) + self.solver.body_com[b] - gr["origin"]
        z = loc @ gr["a"]
        rad = np.linalg.norm(loc - np.outer(z, gr["a"]), axis=1)
        p = gr["pitch"]
        zone = ((np.abs(rad - gr["radius"]) < gr["band"]) & (z >= min(gr["z0"], gr["z1"]) - p / 2)
                & (z <= max(gr["z0"], gr["z1"]) + p / 2))
        return on & zone, pinned & zone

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
            if gr["multi"] and (on | pinned).any():
                on, pinned = self._in_zone(gr, state, on, pinned)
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
            pinned = (cb == b) & (ct == self._pin)
            if gr["multi"]:
                on_z, pinned = self._in_zone(gr, state, on, pinned)
                idx = np.nonzero(on_z | pinned)[0]
            else:
                idx = np.nonzero(on | pinned)[0]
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


    def _body_jam(self, state):
        from .scene import piecewise
        out = []
        t = float(state["t"])
        for ji, j in enumerate(self.jams):
            b = j["b"]
            prog = float((state["X"][b] - j["X0"]) @ j["axis"])          # the body along its axis (m)
            if j["cable"] is not None:
                dprog = float((state["x"][j["particle"]] - j["x0"]) @ j["axis"])
            else:
                dprog = float(state["angle"][j["drive_b"]])
            j["hist"].append((t, dprog, prog))
            # the newest check at least a window old; older ones are not needed again
            k = None
            for i in range(len(j["hist"]) - 1, -1, -1):
                if j["hist"][i][0] <= t - j["window"] + 1e-12:
                    k = i
                    break
            if k is None:
                continue
            j["hist"] = j["hist"][k:]
            t_a, d_a, p_a = j["hist"][0]
            moved = prog - p_a
            if j["kind"] == "prescribed":
                expected = (dprog - d_a) * j["travel"] / j["stroke"]
                if expected <= j["tol"]:
                    jam = False
                else:
                    self.jam_worst[ji] = min(self.jam_worst[ji], moved / expected)
                    jam = moved < j["follow"] * expected
                limit = {"expected": expected}
            else:
                duty = piecewise(j["duty"], t)[0] if j["duty"] else 1.0
                speed = abs(dprog - d_a) / (t - t_a)                     # the motor's mean speed (rad/s)
                stalled = abs(duty) > 0.0 and speed < j["stall"] * j["noload"] * abs(duty)
                jam = stalled and abs(moved) < j["tol"] and prog < j["travel"] - j["tol"]
                limit = {"speed": speed, "noload": j["noload"] * abs(duty)}
            if jam and not j["jam"]:
                detail = {"drive_advance": dprog - d_a, **limit, "body_advance": moved, "progress": prog,
                          "travel": j["travel"], "window": t - t_a}
                if j["cable"] is not None:
                    detail["drive_tension"] = float(state["tension"][j["seg"]])
                out.append(Event(t=t, monitor="body_jam", cable=j["cable"], body=j["body"], detail=detail))
            j["jam"] = jam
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


def write_summary(events, path, title="Involve run", notes=None):
    """summary.md (INVOLVE-GOAL.md's trajectory boundary): every event,
    grouped by monitor, in time order within each - an event is data, the
    summary filters nothing.  `notes` (lines) are written above the
    events: what the run was, its duration, anything the caller measured."""
    by = {}
    for e in events:
        by.setdefault(e.monitor, []).append(e)
    lines = [f"# {title}", ""]
    for n in notes or []:
        lines.append(f"- {n}")
    if notes:
        lines.append("")
    if not events:
        lines.append("No events.")
    else:
        lines.append(f"{len(events)} event(s): " + ", ".join(f"{k} x {len(v)}" for k, v in by.items()))
    for k, v in by.items():
        lines += ["", f"## {k}", ""]
        for e in v:
            where = "/".join(x for x in (e.cable, e.body) if x)
            val = " ".join(f"{kk}={vv:.6g}" if isinstance(vv, float) else f"{kk}={vv}" for kk, vv in e.detail.items())
            lines.append(f"- t = {e.t:.6f} s, {where}: {val}")
    with open(path, "w") as f:
        f.write("\n".join(lines) + "\n")
