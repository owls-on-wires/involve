"""Rung P.3: monitors batch 1 - penetration, pin_ratio, cable_overload,
cable_slack, stroke_short / stroke_over, body_tilt (INVOLVE-GOAL.md,
"Monitors and events"; involve/monitors.py).

Each monitor is made to fire in a NEGATIVE VARIANT of an existing ladder
scene - the rung's own scene with a declaration set wrong against what the
rung derives or measures - at the time and with the value that rung's own
answer gives, and is checked silent in the unmodified rung (declared as
the rung says it should be).  Rungs reused, at shortened durations where
the property shows early: 0.5 (the hung mass: overload, and a slack-laid
variant for cable_slack), 2.4 (the drum's anchor pin), 3.3 (the tilting
tube), 3.5 (the telescope's strokes, the whole stroke: it ends at the end)
and 3.6 (the interference fit's depth).

Declarations no solver kernel reads (a pin's capacity, a cable's break
load, scenario.taut and expect, a body's tilt) are judged on ONE run by
several Monitors objects, each reading its own variant of the scene
(Monitors(solver, scene=variant)): the variant's own run would be the same
run to the bit (the solver never reads them; runs are deterministic, rung
1.7), and the test checks each variant differs from the run's scene in
those fields only.  The penetration target IS read by the solver (the
redetect threshold, REDETECT_FRACTION of it), so rung 3.6's variant is run
on its own.  test_P3_read_only checks that monitors only read: a run
checked every substep by every monitor, armed, is bit-identical to the
same run unchecked.

Rung P.4 (test_P4_*, at the end): the solver's own path_invalid refusal
(PathInvalid) on rung 1.3's plate, the `cut` feature on rung 2.7's
tackle (level2.tackle_cut) judged by cable_slack, and Cable.slack on a
cord hung between two fixed points (level0.slack_cord).
"""

import copy
import json
import math
import os
import time

import numpy as np
import pytest

import level0
import level2
import level3
from involve.monitors import Monitors, write_summary
from involve.scene import Scene, SolverSettings
from involve.solver import C_SLIP, C_STICK, Solver, quat_rotate

# The declarations the monitors read and no solver kernel does (rung P.3);
# a variant may differ from its run's scene in these only.
DECLARED = {"cable": ("break_load", "safety_factor"), "feature": ("capacity",), "body": ("tilt",),
            "scenario": ("expect", "taut")}


def _strip(d):
    d = copy.deepcopy(d)
    for c in d["cables"]:
        for k in DECLARED["cable"]:
            c.pop(k, None)
        for f in c["features"]:
            for k in DECLARED["feature"]:
                f.pop(k, None)
    for b in d["bodies"]:
        for k in DECLARED["body"]:
            b.pop(k, None)
    for k in DECLARED["scenario"]:
        d["scenario"].pop(k, None)
    return json.dumps(d, sort_keys=True, default=str)


def variant(sc, edit, path):
    """A copy of scene `sc` changed by `edit(copy)`, saved at `path` (next to
    the meshes), checked to differ from `sc` in declarations only."""
    v = Scene.load(sc.path)
    edit(v)
    v.save(path)
    assert _strip(Scene.load(path).to_dict()) == _strip(Scene.load(sc.path).to_dict()), \
        "the variant changes more than declarations"
    return v


def run(sol, monitors, duration, every, each=None):
    """Advance `sol` by `duration`, checking every Monitors in `monitors` on
    the state at t = 0 and every `every` substeps; `each(state)` records
    what the test reads at the same checks."""
    st = sol.state()
    for m in monitors:
        m.check(st)
    if each:
        each(st)
    for k in range(int(round(duration / sol.dt))):
        sol.substep()
        if k % every == every - 1:
            st = sol.state()
            for m in monitors:
                m.check(st)
            if each:
                each(st)


def named(mon, monitor):
    return [e for e in mon.events if e.monitor == monitor]


def test_P3_penetration(tmp_path):
    """penetration on rung 3.6's interference (level3.jam_tube, clearance -
    target / 2): the inner tube 0.5 um larger than its bore, so every
    contact is the interference deep, under the 1 um target - the rung's
    point (the measure cannot see it; body_jam reports it).  The negative
    variant sets the target to half the interference: the first check
    after the first substep must fire, on (inner, outer), with the depth
    the scene was built with, -clearance, within 1 % (measured: the tube
    centred in the bore, every sample at the interference).  The
    unmodified scene, run alike: silent, its deepest contact under the
    target.  Shortened to the settle's first 3 ms (the depth is there from
    the first substep); checked every 10 substeps as rung 3.6 does."""
    target = SolverSettings().penetration_target
    c = -0.5 * target                                   # rung 3.6's interference case
    res = {}
    for case in ("unmodified", "variant"):
        folder = tmp_path / case
        sc, ans = level3.jam_tube(str(folder), clearance=c)
        if case == "variant":
            sc.solver.penetration_target = 0.5 * abs(c)
            sc.save(str(folder / "jam_tube.json"))
        sol = Solver(sc)
        mon = Monitors(sol)
        rec = []
        run(sol, [mon], 3e-3, 10, lambda st: rec.append((st["t"], float(st["bb_depth_end"].max()))))
        res[case] = (sc, mon, rec)
        print(f"{case}: target {sc.solver.penetration_target * 1e9:.0f} nm, deepest {mon.pen_worst_bb * 1e9:.3f} nm "
              f"(interference {abs(c) * 1e9:.0f} nm); events {[e.as_dict() for e in mon.events]}")
    sc, mon, rec = res["unmodified"]
    assert not mon.events
    assert mon.pen_worst_bb < sc.solver.penetration_target
    sc, mon, rec = res["variant"]
    ev = named(mon, "penetration")
    assert len(ev) == 1, ev
    e = ev[0]
    first = next((t, d) for t, d in rec if d > sc.solver.penetration_target)
    assert first[0] == rec[1][0]                         # the first check after a substep
    assert e.t == first[0] and e.detail["depth"] == first[1]
    assert e.body == "inner" and e.detail["other"] == "outer" and e.detail["kind"] == "body"
    assert abs(e.detail["depth"] - abs(c)) < 0.01 * abs(c), e.detail
    assert not [x for x in mon.events if x.monitor != "penetration"]


def test_P3_pin_ratio(tmp_path):
    """pin_ratio on rung 2.4's drum (level2.drum): the cord is pinned in
    the groove at its far end, and the pin's anchorage is the pin plus the
    wound turns between it and the take-off; rung 2.4 reads its ratio as
    T_pin / T_takeoff (check_drum: T[0] against the tension leaving the
    last particle on the drum).  Unmodified - the pin declares the
    capacity of the wrap it holds at the start, e^(mu theta) for the
    psi_A - psi_T the cord is wound through (3.5 turns): silent.  Variant -
    capacity 1.02, under what the turning drum puts on the wrap: fires at
    the first check whose rung-2.4 ratio (max / min of T_pin and
    T_takeoff, read by the test from the same state) exceeds 1.02, with
    that ratio.  Both declarations judge one run (they are not read by the
    solver).  Shortened to the 0.1 s settle plus 30 ms of the turning (the
    ratio passes 1.02 within ~15 ms of the start); checked every 5
    substeps as check_drum does."""
    sc, ans = level2.drum(str(tmp_path))
    cap_ok = math.exp(ans["mu"] * (ans["psi_A"] - ans["psi_T"]))
    cap_bad = 1.02

    def declare(cap):
        def edit(v):
            (pin,) = [f for f in v.cables[0].features if f["type"] == "pin"]
            pin["capacity"] = cap
        return edit

    ok = variant(sc, declare(cap_ok), str(tmp_path / "drum_ok.json"))
    bad = variant(sc, declare(cap_bad), str(tmp_path / "drum_bad.json"))
    sol = Solver(sc)
    m_ok, m_bad = Monitors(sol, ok), Monitors(sol, bad)
    (gr,) = m_ok.grooves
    rec = []

    def each(st):
        on = (st["cbody"] == gr["b"]) & np.isin(st["ctype"], (C_STICK, C_SLIP))
        k_off = int(np.nonzero(on)[0].max())             # rung 2.4's take-off
        T = st["tension"]
        if st["t"] > 0.0:                                # (at t = 0 no substep has made a tension yet)
            rec.append((st["t"], max(T[0], T[k_off]) / min(T[0], T[k_off]), max(T[0], T[k_off])))

    run(sol, [m_ok, m_bad], ans["settle"] + 0.03, 5, each)
    t, ratio, T_hi = np.array(rec).T
    print(f"capacity declared {cap_ok:.4f} (e^(mu {(ans['psi_A'] - ans['psi_T']) / (2 * math.pi):.2f} turns)) and "
          f"{cap_bad}; rung 2.4's ratio over the run {ratio.min():.5f}..{ratio.max():.5f}, at the settle's end "
          f"{ratio[t <= ans['settle']][-1]:.5f}")
    print(f"  {m_ok.report()[1]}; events: ok {[e.as_dict() for e in m_ok.events]}, "
          f"bad {[e.as_dict() for e in m_bad.events]}")
    assert m_ok.events == []
    # Edge-triggered: an event each time the ratio rises through the
    # capacity (the take-off's tension rings as the drum accelerates, so it
    # may dip back under and cross again) - every one at a check where the
    # rung's ratio crosses upward, the first at the first check over it.
    ev = named(m_bad, "pin_ratio")
    over = ratio > cap_bad
    ups = np.nonzero(over & ~np.r_[False, over[:-1]])[0]
    assert len(ev) == len(ups) >= 1, (m_bad.events, t[ups])
    k = int(ups[0])
    assert np.all(ratio[:k] <= cap_bad)
    assert t[k] > ans["settle"]                          # the turning, not the lay, loads the wrap
    for e, kk in zip(ev, ups):
        assert e.t == t[kk] and e.cable == "cable" and e.body == "drum"
        assert abs(e.detail["ratio"] - ratio[kk]) < 1e-12 * ratio[kk], (e.detail, ratio[kk])
        assert e.detail["capacity"] == cap_bad
    print(f"  first over the capacity at t = {t[k]:.4f} s ({(t[k] - ans['settle']) * 1e3:.1f} ms into the turning), "
          f"ratio {ratio[k]:.5f}; {len(ev)} crossing(s)")
    # the pin's tension is reported (the larger of its anchorage's two)
    assert m_ok.pins[0]["T_max"] == T_hi.max()
    assert {x.monitor for x in m_bad.events} == {"pin_ratio"}


def test_P3_cable_overload(tmp_path):
    """cable_overload on rung 0.5's hung mass (level0.hanging_mass: 1 kg on
    1 m of cord, laid at rest length, released at t = 0).  The load is
    applied suddenly, so the cord's tension overshoots its static m g; a
    step load on a spring from rest peaks at twice the static value
    undamped, less with the scene's damping.  Unmodified - break_load /
    safety factor declared at that bound, 2 m g (break_load = 2 m g SF,
    SF 2): silent.  Variant - break_load = 0.9 m g x SF, below m g x SF:
    fires at the first check where the most loaded segment exceeds 0.9 m
    g, with that tension.  One run judged by both.  Shortened to 50 ms
    (the overshoot peaks at ~41 ms); checked every 10 substeps."""
    sc, ans = level0.hanging_mass()
    sc.save(str(tmp_path / "hang.json"))
    F, SF = ans["F"], 2.0

    def declare(limit):
        def edit(v):
            v.cables[0].break_load = limit * SF
            v.cables[0].safety_factor = SF
        return edit

    ok = variant(sc, declare(2.0 * F), str(tmp_path / "hang_ok.json"))
    bad = variant(sc, declare(0.9 * F), str(tmp_path / "hang_bad.json"))
    sol = Solver(sc)
    m_ok, m_bad = Monitors(sol, ok), Monitors(sol, bad)
    rec = []
    run(sol, [m_ok, m_bad], 0.05, 10, lambda st: rec.append((st["t"], float(st["tension"][:-1].max()))))
    t, T = np.array(rec).T
    print(f"m g {F:.4f} N; peak {T.max():.4f} N ({T.max() / F:.4f} m g) at t = {t[T.argmax()]:.4f} s; "
          f"{m_ok.report()[1]}; events: ok {[e.as_dict() for e in m_ok.events]}, "
          f"bad {[e.as_dict() for e in m_bad.events]}")
    assert m_ok.events == []
    assert T.max() > F                                   # the peak is inside the shortened run
    ev = named(m_bad, "cable_overload")
    assert len(ev) == 1, m_bad.events
    e = ev[0]
    k = int(np.argmax(T > 0.9 * F))
    assert T[k] > 0.9 * F and np.all(T[:k] <= 0.9 * F)
    assert e.t == t[k] and e.cable == "cable"
    assert e.detail["tension"] == T[k] and abs(e.detail["limit"] - 0.9 * F) < 1e-12 * F
    assert [x.monitor for x in m_bad.events] == ["cable_overload"]


def test_P3_cable_slack(tmp_path):
    """cable_slack on a hung slack cord: rung 0.5's hang with the cord laid
    `slack` (2 mm) short of its rest length - laid straight down to the
    mass at length - slack, its rest length the rung's `length`: the lay's
    strain is -slack / (length - slack), a NEGATIVE Cable.pretension of EA
    times that, the only way format v1 says 'laid slack' (rung P.4's
    Cable.slack will say it directly) - and the whole cord declared taut
    (scenario.taut, s 0 .. its end, a 10 ms window).  A cord with no
    compressive stiffness carries nothing, so it and the mass fall freely
    (under the scene's velocity damping c, rung 0.5's 20 /s) while the
    distance between the cord's ends opens, until the mass has fallen the
    slack: (g / c) (t - (1 - e^(-c t)) / c) = slack, t_taut = 21.7 ms
    (20.2 undamped).  So cable_slack fires at the first check a window
    after the run is first seen slack (t = 0: it starts slack), 10 ms <
    t_taut, the detail saying the ends opened and the run touches nothing;
    and the run first carries slack_tension at t_taut within a check
    interval.  The ladder's other candidate, rung 2.7's tackle with the
    pulled end moved the wrong way, does not make a run slack while its
    ends part: lowering the pulled end lets the block down on a taut cord
    (the block's weight keeps both strands at T), unless the end drops
    faster than the block can fall, and then the pulled strand's ends come
    together - not an event.  A cord laid slack in a V (its rest length
    the route's, the mass `slack` closer than the cord is long) is not
    slack either: the V's upper leg is taut from the first substep, and
    the 1 kg mass whips the V straight through its microgram kink (that
    run blew up within 3 ms; INVOLVE-GOAL.md known limitations).
    Unmodified - rung 0.5 as it stands, laid straight at rest length, with
    the same declaration: silent (the cord takes up the load within a
    substep).  Shortened to 30 ms; checked every 10 substeps."""
    slack, window = 2e-3, 10e-3
    res = {}
    for case in ("unmodified", "variant"):
        sc, ans = level0.hanging_mass()
        L = ans["length"]
        cab = sc.cables[0]
        if case == "variant":
            laid = L - slack
            cab.points = [[0.0, 0.0, 0.0], [0.0, 0.0, -laid]]
            (mass,) = [f for f in cab.features if f["type"] == "mass"]
            mass["s"] = laid
            cab.pretension = cab.EA * (laid / L - 1.0)    # rest = laid / (1 + T / EA) = L
        end = max(f["s"] for f in cab.features)
        sc.scenario.taut = [{"cable": "cable", "s0": 0.0, "s1": end, "window": window}]
        sc.save(str(tmp_path / f"hang_{case}.json"))
        sol = Solver(sc)
        if case == "variant":
            rest = float(sol.l0.numpy()[:sol.n - 1].sum())
            assert abs(rest - L) < 1e-9 * L, rest          # the cord's rest length is the rung's
        mon = Monitors(sol)
        rec = []
        run(sol, [mon], 0.03, 10, lambda st: rec.append((st["t"], float(st["tension"][:-1].max()),
                                                          float(np.linalg.norm(st["x"][-1] - st["x"][0])))))
        res[case] = (sc, mon, np.array(rec))
        print(f"{case}: {mon.report()[-1]}; events {[e.as_dict() for e in mon.events]}")
    sc, mon, rec = res["unmodified"]
    assert mon.events == []
    sc, mon, rec = res["variant"]
    t, Tm, dist = rec.T
    g, c = -sc.scenario.gravity[2], sc.solver.damping
    from scipy.optimize import brentq
    t_taut = brentq(lambda tt: g / c * (tt - (1 - math.exp(-c * tt)) / c) - slack, 1e-4, 1.0)
    k_taut = int(np.argmax(Tm >= sc.solver.slack_tension))
    print(f"variant: t_taut derived {t_taut * 1e3:.3f} ms, the run first carries slack_tension at "
          f"{t[k_taut] * 1e3:.3f} ms; largest tension before {Tm[:k_taut].max():.3e} N; the ends opened "
          f"{(dist[k_taut - 1] - dist[0]) * 1e3:.4f} mm by the check before")
    ev = named(mon, "cable_slack")
    assert len(ev) == 1, mon.events
    e = ev[0]
    k = int(np.argmax(t >= window - 1e-12))              # the first check a window after t = 0
    assert e.t == t[k] and e.t < t_taut
    assert np.all(Tm[:k + 1] < sc.solver.slack_tension)
    assert e.detail["since"] == 0.0 and e.detail["opened"] > 0.0 and e.detail["touches"] == "nothing"
    assert abs(e.detail["opened"] - (dist[k] - dist[0])) < 1e-15
    assert t[k_taut - 1] < t_taut <= t[k_taut], (t[k_taut], t_taut)
    assert [x.monitor for x in mon.events] == ["cable_slack"]


def test_P3_body_tilt(tmp_path):
    """body_tilt on rung 3.3's tube (level3.tilt_tube, span 20 mm): pushed
    sideways on its two bearing bands, it tilts to 2 c / L (the rung's
    derived tilt; measured within 0.5 %).  Unmodified - Body.tilt declared
    at rung 4.7's law, 1.1 x 2 c / L relative to the bore: silent.
    Variant - 0.9 x 2 c / L: fires at the first check whose tilt (the
    angle of the tube's axis from the bore's, from the quaternions, read
    by the test as rung 3.3 does) exceeds it, with that tilt.  One run
    judged by both.  Shortened to 0.1 s (the tilt is reached ~25 ms in, as
    the load comes on); checked every 10 substeps."""
    sc, ans = level3.tilt_tube(str(tmp_path), span=20e-3)
    sc.save(str(tmp_path / "tube.json"))

    def declare(f):
        def edit(v):
            v.body("inner").tilt = {"limit": f * ans["tilt"], "relative_to": "outer"}
        return edit

    ok = variant(sc, declare(1.1), str(tmp_path / "tube_ok.json"))
    bad = variant(sc, declare(0.9), str(tmp_path / "tube_bad.json"))
    sol = Solver(sc)
    m_ok, m_bad = Monitors(sol, ok), Monitors(sol, bad)
    i = sol.body_index["inner"]
    rec = []

    def each(st):
        ax = quat_rotate(st["Q"][i], np.array([0.0, 0.0, 1.0]))
        rec.append((st["t"], math.atan2(math.hypot(ax[0], ax[1]), ax[2])))

    run(sol, [m_ok, m_bad], 0.1, 10, each)
    t, tilt = np.array(rec).T
    print(f"2c/L {ans['tilt']:.6e} rad; tilt at the end {tilt[-1]:.6e} ({tilt[-1] / ans['tilt'] - 1:+.2e}), worst "
          f"{tilt.max() / ans['tilt']:.5f} x; events: ok {[e.as_dict() for e in m_ok.events]}, "
          f"bad {[e.as_dict() for e in m_bad.events]}")
    assert m_ok.events == []
    ev = named(m_bad, "body_tilt")
    assert len(ev) == 1, m_bad.events
    e = ev[0]
    lim = 0.9 * ans["tilt"]
    k = int(np.argmax(tilt > lim))
    assert tilt[k] > lim and np.all(tilt[:k] <= lim)
    assert e.t == t[k] and e.body == "inner" and e.detail["relative_to"] == "outer"
    assert abs(e.detail["tilt"] - tilt[k]) < 1e-9 * tilt[k], (e.detail, tilt[k])
    assert [x.monitor for x in m_bad.events] == ["body_tilt"]


def test_P3_stroke(tmp_path):
    """stroke_short / stroke_over on rung 3.5's telescope (level3.telescope),
    the whole run: the stroke ends when the pull's table does (settle +
    move), and the monitor judges C's progress (its com along the axis
    from its start) half the hold later.  The rung derives C's stroke from
    the meshes, stroke_b + stroke_c (B seated on A's land, C on B's).
    Three declarations of C's travel on one run, end_tol ten times the
    penetration target (rung 3.6's smallest motion judged):

    - as derived: silent (the rung puts each face within the target of its
      land);
    - 1 mm longer: stroke_short, its shortfall = declared - derived within
      1 um;
    - 1 mm shorter: stroke_over, its excess = derived - declared within
      1 um.

    Each event at the first check at or after the table's end + half the
    hold (the end read from the scene's own table)."""
    sc, ans = level3.telescope(str(tmp_path))
    if not sc.path:
        sc.save(str(tmp_path / "telescope.json"))
    derived = ans["stroke_b"] + ans["stroke_c"]
    tol = 10 * sc.solver.penetration_target
    end_window = 0.5 * ans["hold"]

    def declare(d):
        def edit(v):
            v.scenario.expect = [{"body": "C", "axis": [0.0, 0.0, 1.0], "travel": derived + d, "end_tol": tol,
                                  "end_window": end_window, "drive": {"cable": v.cables[0].name}}]
        return edit

    decl = {d: variant(sc, declare(d), str(tmp_path / f"telescope_{d * 1e3:+.0f}mm.json"))
            for d in (0.0, 1e-3, -1e-3)}
    sol = Solver(sc)
    mons = {d: Monitors(sol, v) for d, v in decl.items()}
    ic, ib = sol.body_index["C"], sol.body_index["B"]
    X0 = sol.X.numpy()[ic].copy()
    com_b, com_c = sol.body_com[ib], sol.body_com[ic]
    rec = []

    def each(st):
        # also rung 3.5's own reading: each face's gap to its land (from
        # the poses and the meshes' heights), for the printout
        X, Q = st["X"], st["Q"]
        fc = X[ic] + quat_rotate(Q[ic], np.array([0.0, 0.0, ans["face_c"]]) - com_c)
        lb = X[ib] + quat_rotate(Q[ib], np.array([0.0, 0.0, ans["land_b"]]) - com_b)
        fb = X[ib] + quat_rotate(Q[ib], np.array([0.0, 0.0, ans["face_b"]]) - com_b)
        rec.append((st["t"], float(X[ic][2] - X0[2]), lb[2] - fc[2], ans["land_a"] - fb[2]))

    t0 = time.time()
    run(sol, list(mons.values()), sc.scenario.duration, 10, each)
    t, prog, gcb, gba = np.array(rec).T
    end = ans["settle"] + ans["move"]                     # the table's last change (level3.telescope)
    k = int(np.argmax(t >= end + end_window - 1e-12))
    print(f"{time.time() - t0:.1f} s; C's derived stroke {derived * 1e3:.6f} mm, progress at t = {t[k]:.4f} s "
          f"{prog[k] * 1e3:.6f} mm ({(prog[k] - derived) * 1e9:+.2f} nm); faces off their lands then: C on B "
          f"{gcb[k] * 1e9:+.2f} nm, B on A {gba[k] * 1e9:+.2f} nm; C's com moved {prog[1] * 1e9:+.2f} nm by the first "
          f"check, {prog[t <= ans['settle']][-1] * 1e9:+.2f} nm over the settle")
    for d, m in mons.items():
        print(f"  declared {d * 1e3:+.0f} mm: {m.report()[-1]}; events {[e.as_dict() for e in m.events]}")
    assert abs(prog[k] - derived) < sc.solver.penetration_target
    assert mons[0.0].events == []
    assert mons[0.0].strokes[0]["end"] == end
    (e,) = mons[1e-3].events
    assert e.monitor == "stroke_short" and e.body == "C" and e.t == t[k]
    assert abs(e.detail["shortfall"] - 1e-3) < 1e-6, e.detail
    assert e.detail["progress"] == prog[k]
    (e,) = mons[-1e-3].events
    assert e.monitor == "stroke_over" and e.body == "C" and e.t == t[k]
    assert abs(e.detail["excess"] - 1e-3) < 1e-6, e.detail


def test_P3_read_only(tmp_path):
    """Monitors only read: rung 3.3's tube (bodies, body-body contact, a
    load) and rung 0.5's hang (a cable), each run 200 substeps twice from
    the same scene - once checked after every substep by every monitor,
    each armed (a tilt limit, a break load, a taut run, a stroke; the
    penetration target is always armed) - once unchecked; every state
    field bit-identical at the end."""
    def armed(sc, kind):
        if kind == "tube":
            sc.body("inner").tilt = {"limit": 1e-6, "relative_to": "outer"}
            sc.scenario.expect = [{"body": "inner", "axis": [0.0, 0.0, 1.0], "travel": 1.0, "end_tol": 1e-6,
                                   "end": 0.0}]
        else:
            sc.cables[0].break_load = 1.0
            sc.scenario.taut = [{"cable": "cable", "s0": 0.0, "s1": 0.5, "window": 1e-4}]

    for kind in ("tube", "hang"):
        finals = []
        for checked in (True, False):
            folder = tmp_path / f"{kind}_{checked}"
            if kind == "tube":
                sc, _ = level3.tilt_tube(str(folder), span=20e-3)
            else:
                sc, _ = level0.hanging_mass()
                folder.mkdir()
            armed(sc, kind)
            sc.save(str(folder / "scene.json"))
            sol = Solver(sc)
            mon = Monitors(sol) if checked else None
            for _ in range(200):
                sol.substep()
                if mon:
                    mon.check(sol.state())
            finals.append(sol.state())
            if mon:
                print(f"{kind}: {len(mon.events)} events while checked ({sorted({e.monitor for e in mon.events})})")
                assert mon.events                       # armed to fire: the checks did run
        a, b = finals
        for key in a:
            assert np.array_equal(np.asarray(a[key]), np.asarray(b[key])), (kind, key)


# ---------------------------------------------------------------------------
# Rung P.4: solver additions without new physics - the solver's own
# path_invalid refusal (PathInvalid), the `cut` cable feature, Cable.slack,
# and the state() additions (each segment's l0 and EA, cuts_done).
# ---------------------------------------------------------------------------

def _hole_off(folder, off=1e-3):
    """Rung 1.3's scene (level1.hole, the 60 deg bend, mu 0.3) with its cord
    moved `off` beyond the hole's edge into the plate, as rung P.2's
    test_P2_path_invalid_hole_off routes it: the route is laid a cord
    radius inside the hole's +x edge, so it is shifted along +x by that
    radius plus `off`.  Returns (the scene, rung 1.3's unmodified scene)."""
    import level1
    sc0, ans = level1.hole(folder, mu=0.3, bend_deg=60.0)
    sc = Scene.load(sc0.path)
    shift = np.array([ans["diameter"] / 2 + off, 0.0, 0.0])
    sc.cables[0].points = [list(np.asarray(p) + shift) for p in sc.cables[0].points]
    sc.save(os.path.join(folder, "hole_off.json"))
    return sc, sc0


def test_P4_path_invalid_refuses(tmp_path):
    """The solver refuses to start on an invalid route (rung P.4): rung
    1.3's plate with the cord routed 1 mm off its hole, through the plate.
    Solver(scene) raises PathInvalid before it builds anything, carrying
    EXACTLY ONE path_invalid event at t = 0 naming the cable and the plate
    and the first offending segment - and that segment, between the
    particles the solver would lay (check.particles: the solver's own
    resampling), is the first along the cable that crosses the plate's
    surface (an exact segment-triangle test against the posed mesh) or
    ends at a particle laid deeper than its radius less the target - here
    a deep one: the cord's particles beside the crossing are within a
    radius of the plate's faces.  The events are written where the caller asks (events.csv with
    the one row, summary.md saying it refused).  `check_paths=False` (the
    escape) builds the same scene; rung 1.3's scene as it is builds
    with no events."""
    from involve.check import PathInvalid, particles
    from involve.proximity import scene_meshes
    sc, sc0 = _hole_off(str(tmp_path))
    out = str(tmp_path / "refused")
    with pytest.raises(PathInvalid) as ei:
        Solver(sc, events_out=out)
    ev = ei.value.events
    print(f"refused: {ei.value}")
    assert len(ev) == 1, [e.as_dict() for e in ev]
    e = ev[0]
    assert (e.t, e.monitor, e.cable, e.body) == (0.0, "path_invalid", "cable", "plate")
    k = e.detail["segment"]
    x, s, r = particles(sc, sc.cables[0])
    assert e.detail["s"] == float(s[k])
    mq = scene_meshes(sc)["plate"]
    si, _, _ = mq.segment_hits(x[:-1], x[1:])
    crossing = np.unique(si)
    sd = mq.query(x, r.max() + sc.solver.penetration_target)[0]
    deep = np.nonzero(sd < r - sc.solver.penetration_target)[0]
    cand = ([int(crossing[0])] if len(crossing) else []) + ([min(int(deep[0]), len(x) - 2)] if len(deep) else [])
    first = min(cand)
    print(f"named segment {k} (s {s[k] * 1e3:.3f} mm); segments crossing the plate {crossing.tolist()}, "
          f"particles too deep {deep.tolist()}")
    # the first offending segment along the cable: one crossing the plate, or
    # one ending at a particle laid too deep (closer to the plate than its
    # radius, less the target) - check.path_invalid's "first offending"
    assert k == first and (k in crossing or k + 1 in deep or k in deep)
    assert e.detail["segments_crossing"] == len(crossing) and e.detail["particles_deep"] == len(deep)
    with open(os.path.join(out, "events.csv")) as f:
        rows = f.read().strip().splitlines()
    assert len(rows) == 2 and rows[1].startswith("0.000000,path_invalid,cable/plate,"), rows
    with open(os.path.join(out, "summary.md")) as f:
        assert "REFUSED TO START" in f.read()
    sol = Solver(sc, check_paths=False)                  # the escape: built, unchecked
    assert sol.n == len(x) and sol.events == []
    sol0 = Solver(sc0)                                   # rung 1.3 as it is: valid
    assert sol0.events == []


def test_P4_cut_tackle(tmp_path):
    """The `cut` cable feature on rung 2.7's tackle (level2.tackle_cut,
    frictionless): the dead strand cut at s = drop / 2 at t_cut, 20 ms into
    the steady pull, then 40 ms more.  Pass:

    - the block falls at g within 1 % from one substep after t_cut: a
      least-squares parabola through the block's height at every substep
      from t_cut + dt to the end, z = z0 + v t - a t^2 / 2, gives a within
      1 % of g.  (Per substep: the block feels the cord a substep late -
      explicit coupling - and in that first substep after the cut it felt
      what the cord still held at the end of the cut substep, a third of
      its tension; every substep's acceleration from the next one on is g
      within 1 %, also checked.)
    - cable_slack fires on the cut strand (the dead strand, declared taut
      s 0 .. drop from the settle's end) within its window: once, the
      spell starting within a tenth of the window after the cut (the
      cord's stretch released) and the event a window after the spell's
      start (checked every substep).  It is the
      only event.
    - the other (pulled) strand's tension drops below slack_tension within
      the window and stays there: every segment from the block's tangent
      point to the pulled end, and at rung 2.7's own read point (5 d above
      the tangent point).  The scene's slack_tension is what the cord
      takes to hold and move its own mass, 3 lam g length (level2.
      tackle_cut: rung 2.7's 1 mm cord hanging 0.3 m from an anchor
      carries 2.2 mN holding nothing, over the 1 mN default).
    - nothing but the cut segment's EA changes (state: l0 and EA at every
      check; cuts_done 0 before t_cut, 1 after).
    The control, the same scene without the cut (rung 2.7 run as long):
    cable_slack silent, the block rising at the pull's half speed."""
    res = {}
    for cut in (False, True):
        sc, ans = level2.tackle_cut(str(tmp_path / ("cut" if cut else "uncut")), cut=cut)
        sol = Solver(sc)
        mon = Monitors(sol)
        dt = sol.dt
        rec = {"t": [], "z": [], "Vz": [], "Tpull": [], "Tread": [], "EA": [], "l0": [], "cuts": []}
        h = 5 * ans["diameter"]
        t0 = time.time()

        def each(st):
            X = st["X"][0]
            x, T = st["x"], st["tension"]
            mid = 0.5 * (x[:-1] + x[1:])
            pull = np.nonzero(mid[:, 0] > ans["radius"] / 2)[0]
            i_p = pull[np.argmin(np.abs(mid[pull, 2] - (X[2] + h)))]
            rec["t"].append(st["t"])
            rec["z"].append(X[2])
            rec["Vz"].append(st["V"][0][2])
            rec["Tpull"].append(float(T[pull].max()))
            rec["Tread"].append(float(T[i_p]))
            rec["EA"].append(st["EA"].copy())
            rec["l0"].append(st["l0"].copy())
            rec["cuts"].append(st["cuts_done"])
        run(sol, [mon], sc.scenario.duration, 1, each)
        wall = time.time() - t0
        rec = {k: np.array(v) for k, v in rec.items()}
        res[cut] = (sc, ans, sol, mon, rec)
        print(f"{'cut' if cut else 'control'}: {len(rec['t'])} checks, {wall:.1f} s; events "
              f"{[e.as_dict() for e in mon.events]}")
    # the control: rung 2.7, silent
    sc, ans, sol, mon, rec = res[False]
    assert mon.events == []
    # the cut
    sc, ans, sol, mon, rec = res[True]
    t, z = rec["t"], rec["z"]
    dt, t_cut, g = sol.dt, ans["t_cut"], ans["g"]
    (cut,) = sol.cuts
    j = cut[1]
    n_cut = int(np.argmax(t >= t_cut - 1e-12))          # the check at t_cut (the cut acts in the substep from it)
    print(f"cut: segment {j} (s {ans['s_cut']:.4f} m) at t = {t_cut:.4f} s; slack_tension {ans['slack_tension']:.4e} N")
    # nothing but the cut segment's EA changes
    EA0, l00 = rec["EA"][0], rec["l0"][0]
    other = np.ones(len(EA0), bool)
    other[j] = False
    assert np.all(rec["EA"][:, other] == EA0[other]) and np.all(rec["l0"] == l00)
    assert np.all(rec["EA"][: n_cut + 1, j] == EA0[j]) and np.all(rec["EA"][n_cut + 1:, j] == 0.0)
    assert np.all(rec["cuts"][: n_cut + 1] == 0) and np.all(rec["cuts"][n_cut + 1:] == 1)
    # free fall from one substep after the cut
    m = t >= t_cut + dt - 1e-12
    a_fit = -2 * np.polyfit(t[m] - t_cut, z[m], 2)[0]
    acc = np.diff(rec["Vz"]) / dt                       # acc[i]: the substep from t[i] to t[i + 1]
    after = t[:-1] >= t_cut + 2 * dt - 1e-12            # substeps from the second after the cut's
    print(f"fall: a = {a_fit:.6f} m/s^2 fitted from t_cut + dt over {m.sum()} substeps, g {g} ({a_fit / g - 1:+.2e}); "
          f"per substep: the cut's {-acc[n_cut]:.4f}, the next {-acc[n_cut + 1]:.4f}, then {-acc[after].max():.5f} .. "
          f"{-acc[after].min():.5f}; fell {(z[n_cut] - z[-1]) * 1e3:.3f} mm")
    assert abs(a_fit / g - 1) < 0.01
    assert np.all(np.abs(-acc[after] / g - 1) < 0.01)
    # cable_slack on the cut strand, within its window
    ev = named(mon, "cable_slack")
    assert len(ev) == 1 and mon.events == ev, [x.as_dict() for x in mon.events]
    e = ev[0]
    print(f"cable_slack: {e.as_dict()}")
    # the run's ends as the monitor snaps them, to the particles nearest s0, s1
    assert e.cable == "cable" and e.detail["s0"] == 0.0 and abs(e.detail["s1"] - ans["drop"]) <= ans["spacing"] / 2
    # the spell starts as the cut cord's stretch is released (four substeps,
    # 0.98 N to under the threshold through the implicit solve), well
    # inside a tenth of the window; the event a window after it
    assert t_cut < e.detail["since"] <= t_cut + 0.1 * ans["window"] + 1e-12
    assert abs(e.t - (e.detail["since"] + ans["window"])) <= dt + 1e-12
    # the other strand: below slack_tension within the window, and stays there
    below = rec["Tpull"] < sc.solver.slack_tension
    k_below = int(np.argmax(below & (t > t_cut)))
    print(f"pulled strand: max {rec['Tpull'][n_cut]:.4f} N at the cut; below slack_tension from "
          f"{(t[k_below] - t_cut) * 1e3:.2f} ms after it; then at most {rec['Tpull'][k_below:].max():.3e} N "
          f"(the read point {rec['Tread'][k_below:].max():.3e} N)")
    assert t[k_below] - t_cut <= ans["window"] and np.all(below[k_below:])
    assert np.all(rec["Tread"][k_below:] < sc.solver.slack_tension)
    assert np.all(np.isfinite(sol.x.numpy()))


def test_P4_slack_cord(tmp_path):
    """Cable.slack on a cord hung between two fixed points (level0.
    slack_cord): 0.1 m of 0.36 mm cord, EA 6 kN, laid straight down
    between a fixed top end and a fixed bottom end, its rest length 1 mm
    longer; the bottom end held 5 ms, then moved down at 20 mm/s to 1.5 x
    the slack.  Pass, at every substep:

    - the rest length the solver builds is the laid length plus `slack`;
    - every segment under slack_tension while the ends are separated by
      less than the rest length (from the positions each substep's
      tension is formed at: the substep's start, as Solver.state's
      tension always is);
    - then every segment's tension EA x strain within 1 % - T_i = T_b +
      lam0 g h_i, T_b from sum l0_i (1 + T_i / EA) = sep (level0.slack_cord)
      - from the third substep formed at a separation of at least the rest
      length.  The first of those starts with the ends at the rest length
      to rounding (sep = L: the derived tension is the self-weight's
      +-2.4e-5 N either side of zero, and no ratio means anything; the
      cord read 0.012 N in its tautest segment, 0 in others); in the
      second (strain v dt / L = 2e-5, 0.12 N derived) the last nanometres
      of slack are still not taken up evenly along the cord - some
      segments slack, the tautest 7.7 % over - and implicit Euler evens
      them out within it (0.35 % in the third, 1e-5 in the fourth).  So
      the onset is two substeps of uneven take-up, ~0.01 N in a cord
      coming taut at 1.2 kN/s; the criterion holds from there on, every
      substep to the end.  At theta 0.5 (the trapezoidal rule, undamped)
      the same unevenness rang for ~50 substeps: the scene runs at 1
      (level0.slack_cord).
    """
    sc, ans = level0.slack_cord()
    sc.save(str(tmp_path / "slack_cord.json"))
    sol = Solver(sc)
    l0 = sol.l0.numpy()[:sol.n - 1]
    Lr = float(l0.sum())
    print(f"rest length {Lr:.9f} m, laid {ans['length']} + slack {ans['slack']}; {sol.n} particles")
    assert abs(Lr - ans["rest"]) < 1e-12
    lamg = ans["lam0"] * ans["g"]
    xp = sol.x.numpy().reshape(-1, 3).copy()
    slack_max, k_taut, n = 0.0, None, int(round(sc.scenario.duration / sol.dt))
    errs = []                                            # each taut substep's worst relative error
    for k in range(n):
        sol.substep()
        st = sol.state()
        T = st["tension"][:-1]
        sep = float(np.linalg.norm(xp[-1] - xp[0]))
        if sep < Lr:
            slack_max = max(slack_max, float(T.max()))
        else:
            if k_taut is None:
                k_taut = k
            h = 0.5 * (xp[:-1, 2] + xp[1:, 2]) - xp[-1, 2]
            Td = (ans["EA"] * (sep - Lr) - lamg * np.sum(l0 * h)) / Lr + lamg * h
            errs.append(float(np.abs(T / Td - 1).max()))
        xp = st["x"].copy()
    print(f"slack: largest tension before the ends separated by the rest length {slack_max:.3e} N "
          f"(slack_tension {sc.solver.slack_tension}); taut from t = {k_taut * sol.dt * 1e3:.2f} ms "
          f"(derived {ans['t_taut'] * 1e3:.2f}); EA x strain: the substeps from the ends at the rest length "
          f"{', '.join(f'{x:.2e}' for x in errs[:4])}, from the third on worst {max(errs[2:]):.2e} over "
          f"{len(errs) - 2} substeps; final {T.mean():.4f} N, derived {Td.mean():.4f}")
    assert slack_max < sc.solver.slack_tension
    assert abs(k_taut * sol.dt - ans["t_taut"]) <= sol.dt + 1e-12
    assert max(errs[2:]) < 0.01
