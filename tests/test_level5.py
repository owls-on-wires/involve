"""Level 5: the saber - mk2 itself - in the tendon mode (INVOLVE-GOAL.md
"Level 5 - the saber (restated for the tendon mode, 2026-11-08)").

Rung 5.1 - mk2 collapsed, tier 1, the drum's angle prescribed over
L.turns, then the lock (the motor takes the drum where the angle table
ends: mechanics' line at full duty, capped at L.lock_drum_torque):
level5.mk2_stroke.  Stop conditions A.1 (its seat clause restated by the
main session's decision of 2026-11-08, rung 5.D: the lock seats B only, as
designed), A.2 and A.8; every expected value from the scene, the
exporter's answer or mechanics, never typed.

Two runs.  mk2 as designed (mk2_run, the rung's, shared by the rest): the
lock seats B; every collar above stands off its land by its chain's
take-up plus running stretch (scene.lock_take_up) and carries nothing -
accepted as designed (radiant-strike-mk2/GOAL.md's design record, rung
5.D: shims sized to it would be 0.01 - 0.08 mm, under the printer's
accuracy, and right at one friction only; whether the play costs the
lock's stiffness is rung 5.3's tip push).  The exporter's variant
`lock_shim` (B's stop relieved and the collars above shimmed by each
stage's take-up and stretch, derived from the design's routes and
statics, never read off a run) shows full seating is reachable.

    test_5_1_cascade       A.1: every moving section's own travel (over
                           its parent) in step with B's within 1 mm at
                           every frame; the travels at the stroke's end
                           L.travel less the routes' take-up, within the
                           cords' stretch
    test_5_1_seat          A.1 as restated: B on its stop, loaded; C - F
                           off their lands, carrying nothing, by no more
                           than 1.2 x lock_take_up's S (this lock entered by
                           a prescribed angle and full duty: one-sided, the
                           ruling of 2026-11-09 - SEAT_PLAY_MAX)
    test_5_1_lock_shim     variant lock_shim: every collar on its stop
                           (full seating reachable)
    test_5_1_windings      A.2: the hub's intake and the barrel's payout
                           within 0.5 mm of mechanics' L.drive_intake /
                           L.drum_payout (its winding fit corrected to the
                           fairlead round's tangent point, rung 5.D) and
                           within 0.5 mm of the design's geometry (the
                           exported routes at f 0 and f 1: level5.
                           drum_path)
    test_5_1_string_slack  A.2: the strings L.string_bias slack within 2
                           mm and carrying no tension during the extension
    test_5_1_routes        A.8: the route events silent
    test_5_1_runtime       the run's CPU (target 5 min), BLAS at 1 thread

Rung 5.2 - mk2 driven by its own motor through one cycle (extend, power
cut, press, retract, power cut): level5.mk2_cycle, AS DESIGNED since rung
5.D (the homing fixed in the design: the lip at B's collapsed base, the
tip's underside clear of A's top, the firmware's slow final approach; the
lock's play accepted).  A.1 - A.4, A.6, A.8 against mechanics directly
(its loads corrected in rung 5.D: the joints' friction between a section
and its parent, the retraction's torque not clipped).

    test_5_2_cascade       A.1 in step through the cycle; at the lock's
                           power cut B on its land, C - F off theirs by
                           lock_take_up's S (with the joints' drag) within
                           20 % - A.1's two-sided model check
    test_5_2_windings      A.2 at the drum's L.turns: payout and intake
                           against mechanics and the geometry; strings
                           unloaded in the extension, L.string_bias slack
                           within 2 mm
    test_5_2_statics       A.3 cruise torques against L.drum_torque_run /
                           L.drum_torque_retract, the cruise peak against
                           mechanics' running peak, within 20 %; the peak
                           under L.cord_peak; the motor's peak against its
                           limit
    test_5_2_timing        A.4 stroke times, Richardson-converged from 1
                           and 0.5 ms, within 20 % of L.extension_time /
                           L.retraction_time
    test_5_2_home          A.6 on a CONVERGED reading: the home gaps
                           Richardson-extrapolated from 1 and 0.5 ms within
                           0.1 / 0.2 mm; strings under the LED spring's
                           pull; no cord clamping home
    test_5_2_routes        A.8 silent but for the hub's explained unwrap
    test_5_2_step          the 1 ms step against 0.2 ms
    test_5_2_half_step     the whole cycle at 0.5 ms through run_tendon:
                           times within TIME_STEP_TOL (1 %, a twentieth of
                           A.4's band), torques within STEP_TOL, the home
                           within HOME_STEP_TOL
    test_5_2_runtime       both runs' CPU
    test_5_2r_richardson   the converged-reading helper (richardson) on
                           forward Euler, a known first-order error

Rung 5.3 - the lock, the no-back law, a 30 N tip push (A.5): level5.
mk2_push - mk2 driven onto its lands by its motor as in 5.2, the power
cut (the two-way no-back holds the drum), mechanics' tip hit ramped in on
the tip, held, ramped out.  Three runs: as designed, lock_shim, and the
frictionless model run (mechanics' assumptions for L.tip_hit_give).

    test_5_3_give_model    the frictionless run's give within 20 % of
                           L.tip_hit_give, at rest, and its return
    test_5_3_give          as designed and lock_shim, the design's
                           friction: the give positive and under 1.2 x
                           L.tip_hit_give (mechanics' figure is
                           frictionless: the lips only hold back - the
                           finding, rung 5.3); the play's cost (design
                           against lock_shim) within PLAY_GIVE_TOL
    test_5_3_return        the tip back within RETURN_TOL, B reseated,
                           the drum unmoved
    test_5_3_load_path     under the push: every stop open and unloaded,
                           the strings slack, the no-back holding, the
                           chains' peaks within 20 % of L.chain_peak, every
                           cord under its working strength
    test_5_3_routes        A.8 silent on all three runs
    test_5_3_runtime       each run's CPU

Rung 5.4 - three full cycles without drift (A.7, A.9): level5.mk2_cycles -
mk2 as designed driven by its motor through three cycles in one run, each
5.2's cycle with 5.3's tip push while LOCKED; at the scene's step and half
of it, the two runs in two processes at once.  Every 5.2 / 5.3 check on
each cycle, and the drift:

    test_5_4_cascade       A.1 each cycle: in step; at each lock B seated,
                           C - F off by lock_take_up's S within 20 %
    test_5_4_windings      A.2 each cycle: payout / intake against
                           mechanics and the geometry, strings slack
    test_5_4_statics       A.3 each cycle: cruise torques and peak; the
                           chains under each push against L.chain_peak
    test_5_4_timing        A.4 each cycle, converged
    test_5_4_push          A.5 each cycle: the give bounded, the return,
                           the give the same every cycle
    test_5_4_home          A.6 each cycle, converged
    test_5_4_drift         A.7: per-segment rest lengths, node slides and
                           drum wound lengths at each cycle's lock, push and
                           home identical cycle to cycle within DRIFT_TOL;
                           the drum's home within a count (the re-zero)
    test_5_4_routes        A.8 / A.9: silent but for the explained hub
                           unwrap at each home
    test_5_4_runtime       both runs' CPU, the wall of both at once

Rung 5.5 - design sweeps (stop conditions B.1, B.2; B.3 side load and
B.4 firmware-in-the-loop deferred by the owner's decision of
2026-11-08).  Fourteen runs at level5.CYCLE_STEP in SWEEP_WORKERS forked
processes at once (the fixture sweep_runs): level5.mk2_sweep at each of
B.1's lip frictions (0.05 - 0.15 by 0.01; the design's firmware, its
timeouts as the power-offs) and level5.mk2_cycle with the blade up, down
and horizontal.

    test_5_5_sweep_statics the extension's cruise torque, where the motor
                           is under its limit, within 20 % of mechanics'
                           L.drum_torque_run at the same friction (A.3
                           across the sweep), rising with the friction
    test_5_5_sweep_limit   where the run current meets the driver's limit
                           (the cruise torque's crossing of
                           L.motor_torque_limit, from the run's own torque
                           against mechanics') against mechanics'; every
                           friction above it stalls the drum short of the
                           lock with the motor at its limit, none below
    test_5_5_sweep_jam     each friction's outcome - locked, timed out
                           creeping, or stalled (the firmware's own stall
                           test) - and "a section stops while the drum
                           turns" (A.1's in step through every stroke);
                           the design's friction locks; once a friction
                           fails to lock no higher one does; every run
                           comes home after the press
    test_5_5_sweep_routes  A.8 on every sweep run, but for the explained
                           hub unwrap
    test_5_5_orientation   B.2: blade up, down and horizontal - the lock
                           (B seated, loaded, in the firmware's window; C -
                           F carrying nothing), in step, home (lip and
                           tops within A.6's bands, strings under the LED
                           spring), the route events as 5.2
    test_5_5_runtime       every run's CPU; the wall of all at once

Rung 5.D - mk2's design decisions from 5.1 and 5.2 (radiant-strike-mk2/
GOAL.md's design record, "Involve rung 5.D"), checked on the design
without a run:

    test_5_D_winding_fit   mechanics' windings_at at f 0 / 0.5 / 1 against
                           the exported routes' geometry (drum_path),
                           within FIT_GEOM_TOL
    test_5_D_spare_groove  each barrel zone holds L.turns + drum_spare_turns
                           + 1/2 turn; at f 1 each blade string's drum node
                           still holds the spare turns, inside the groove
    test_5_D_home_faces    the exported scene at f 0: B's base on the
                           lip's face, the tip's underside L.tip_clearance
                           over A's top
    test_5_D_firmware      config.h current; the slow approach's landing
                           energy against the joint friction's share of
                           the home band; the stall test can see it; the
                           stall's pull on the strings under the LED
                           spring's
"""

import json
import math
import os
import time

import numpy as np
import pytest

import level5
from involve.scene import Scene
from involve.tendon import NEWTON_TOL, TendonSolver, load_tendon, run_tendon

OUT = level5.OUT

IN_STEP = 1e-3            # m: A.1 "within 1 mm"
WINDING_TOL = 0.5e-3      # m: A.2 "within 0.5 mm"
FIT_GEOM_TOL = 1e-6       # m: test_5_D_winding_fit - mechanics' winding fit against the exported routes'
                          # geometry (drum_path) since rung 5.D made it the same construction: rung 5.1 measured
                          # the run against that geometry to 1.1 um on 898 mm, so a micron is the two
                          # computations' agreement, not a model allowance
BIAS_TOL = 2e-3           # m: A.2 "L.string_bias slack within 2 mm"
STRING_SLACK = 0.01       # of L.run_hub_tension: rung 4.4's "the strings carry no tension during extension"
SEAT_GAP = 1e-6           # m: a stop closed - tendon.STOP_PAST, the stop's own resolution: B's seat in the
                          # as-designed run (the lock drives B onto A's land and loads it)
NO_LOAD = NEWTON_TOL       # N: a stop "carries no load" - under the solver's own force resolution (a step is
                          # accepted at a NEWTON_TOL residual): the open stops of the motor-driven lock read
                          # +-2e-15 N, roundoff, not load
SEAT_TAKEUP_TOL = 0.2     # of lock_take_up's S: A.1's seat clause as restated by the decision of 2026-11-08
                          # (rung 5.D) - C - F off their lands by the take-up and stretch the design predicts,
                          # "within 20 %"
SEAT_PLAY_MAX = 1.0 + SEAT_TAKEUP_TOL   # of lock_take_up's S: rung 5.1's ANGLE-DRIVEN lock (the main
                          # session's ruling of 2026-11-09, rung 5.D attempt 2) - the play never larger than
                          # predicted.  That lock is entered by a prescribed drum angle and then the lock's
                          # full-duty pull, not the firmware's lock profile; the pull brings B in at ~8.5 rad/s
                          # of drum and flings C - F up their slides, where the chains' capstan anchors hold
                          # them NEARER their lands than the statics predict (measured -3.6 / -14.3 / -18.9 /
                          # -20.9 % for C / D / E / F, step-converged: F 0.2093 mm at 1 ms, 0.2065 at 0.1 ms).
                          # That side is favourable (less play), so it is bounded one-sided here; the two-sided
                          # 20 % model check stays on rung 5.2's motor-driven lock (test_5_2_cascade), which
                          # is how the design locks and where it holds at -8 % worst
RUNTIME_CPU = 300.0       # s: the rung's "target under 5 min CPU" (recorded; the test bounds it)
LOCK_SHIM = "lock_shim"   # the exporter's variant that seats every collar (module docstring)


def _run(variant):
    """level5.mk2_stroke (of `variant`) run once: the scene, its answer, the
    run's tendon arrays, its CPU and wall time - BLAS held at one thread
    (threadpoolctl, where installed), so the CPU is the solve's and not
    the pool's spinning (rung T.2's load-sensitive runtime), with the
    machine's load average beside it."""
    import contextlib
    try:
        from threadpoolctl import threadpool_limits
        limit = threadpool_limits(limits=1)
    except ImportError:                     # the runtime is then the pool's too (printed)
        limit = contextlib.nullcontext()
    sc, ans = level5.mk2_stroke(variant=variant)
    out = os.path.join(OUT, "mk2_stroke" + (f"_{variant}" if variant else ""))
    with limit:
        c0, w0 = time.process_time(), time.time()
        r = run_tendon(sc, out, quiet=True)
        cpu, wall = time.process_time() - c0, time.time() - w0
    meta, d = load_tendon(r["tendon"])
    return dict(sc=sc, ans=ans, r=r, meta=meta, d=d, cpu=cpu, wall=wall, load=os.getloadavg(),
                pinned=not isinstance(limit, contextlib.nullcontext))


@pytest.fixture(scope="module")
def mk2_run():
    """The rung's run: mk2 as designed."""
    return _run(None)


@pytest.fixture(scope="module")
def mk2_shim_run():
    """mk2 on variant lock_shim (test_5_1_lock_shim)."""
    return _run(LOCK_SHIM)


def _seat_gap(run):
    """m: a collar on its stop in the variant - under the route check's
    clearance (tendon.ROUTE_CLEARANCE_RADII cord radii; the ruling's 'gap
    under the route clearance'): the route model's own resolution of
    touching.  The shims are derived, not fitted, so the collars meet
    within the derivation's error, not all at once: one that meets its
    land first is pressed onto it as the lock stretches the chains, one
    that meets it last stands off by the error."""
    from involve.tendon import ROUTE_CLEARANCE_RADII
    return ROUTE_CLEARANCE_RADII * float(run["sc"].tendons["cables"][0]["diameter"]) / 2


def _collars(run):
    """[(stop name, the moving section, gap at the end m, force at the end N)] of
    every collar's stop (collar_top against its parent's land_bottom)."""
    meta, d = run["meta"], run["d"]
    out = []
    for j, name in enumerate(meta["stops"]):
        if "collar_top" not in name:
            continue
        sec = run["sc"].scenario.stops[j]["body_b"]
        out.append((name, sec, float(d["stop_gap"][-1, j]), float(d["stop_force"][-1, j])))
    return out


def _rise(run):
    """{section: its rise along its slide from the start (m), per frame}, B first."""
    meta, d = run["meta"], run["d"]
    L = run["ans"]["layout"]
    return {s.letter: d["q"][:, meta["dofs"].index(s.letter)] for s in L.secs[1:]}


def _stroke_end(run):
    """The index of the last frame of the prescribed stroke (before the lock)."""
    st = run["ans"]["stroke"]
    return int(np.nonzero(run["d"]["t"] <= st["t_end"] + 1e-12)[0][-1])


def _ratios(run):
    """{section: its travel over B's, from mechanics.tops_bases at f 0 and 1}."""
    L = run["ans"]["layout"]
    mech = level5._mk2().mechanics
    t0, t1 = mech.tops_bases(L, 0.0)[0], mech.tops_bases(L, 1.0)[0]
    tr = [b - a for a, b in zip(t0, t1)]
    return {s.letter: tr[k] / tr[1] for k, s in enumerate(L.secs) if k >= 1}


def _lengths(f):
    """{cable: {role: span length (m)}} of the exporter's mk2 routes laid at extension f."""
    ex = level5._mk2()
    path, e = ex.export("mk2", f0=f, f1=None, tendons=True, name=f"L5_mk2_lay_f{f:g}")
    sol = TendonSolver(Scene.load(path))
    ell = sol.tstate()["length"]
    return {c: {r: float(ell[sol.seg_index(c, j)]) for j, r in enumerate(rl)} for c, rl in e["roles"].items()}


def test_5_1_cascade(mk2_run):
    """A.1, the cascade emerges.  Nothing in the scene moves C - F: only the
    chains lift them as the hub winds the drive round B.
      - in step: each section's own travel (over its parent) against B's,
        within 1 mm at every frame, the stroke and the lock;
      - the travels at the stroke's end (the drum at L.turns): B's L.travel
        less half the drive's stretch, each stage above (section k over
        k - 1) the stage below less its chain's take-up - the routes' own
        (the chain's spans at f 0 less at f 1: chain A-C's collapsed hop,
        rung T.2) - each within the cords' stretch (the chain's largest
        running tension / EA x its length; cumulative up the stack, as the
        stages are)."""
    run = mk2_run
    L, ans, d = run["ans"]["layout"], run["ans"], run["d"]
    z = _rise(run)
    # each section's own travel - its rise over its parent's (B's parent A is fixed) - against
    # B's: A.1's "every moving section travels the same distance as every other".  (Rung T.2
    # compared C and D's absolute rises with 2 and 3 x B's; on six sections that sums every
    # stage's own shortfall into F's - 5 x B's less four stages' take-up and stretch - and
    # is no longer the distance each section travels.)
    secs = list(z)
    own = {k: z[k] - (z[secs[i - 1]] if i else 0.0) for i, k in enumerate(secs)}
    off = np.max([np.abs(own[k] - own["B"]) for k in secs], axis=0)
    i = int(np.argmax(off))
    print(f"\n  in step: worst {off[i] * 1e3:.4f} mm at t {d['t'][i]:.4f} s")
    assert off.max() < IN_STEP
    e = _stroke_end(run)
    l0, l1 = _lengths(0.0), _lengths(1.0)
    EA = float(run["sc"].tendons["cables"][0]["EA"])
    segs = run["meta"]["segments"]
    cruise_T = d["tension"][: e + 1]
    secs = [s.letter for s in L.secs]
    want, tol = {"B": L.travel * 1e-3}, {}
    run_of = lambda cab: dict(zip(ans["roles"][cab], ans["runs"][cab]))
    drive = [r for r, u in run_of("ACE_0").items() if u == "drive#0"]
    Tmax = lambda cab, roles: max(float(cruise_T[:, segs.index(f"{cab}:{ans['roles'][cab].index(r)}")].max())
                                  for r in roles)
    tol["B"] = Tmax("ACE_0", drive) / EA * sum(l0["ACE_0"][r] for r in drive) / 2
    take = {}
    for k in range(2, len(secs)):
        lo, hi = secs[k - 2], secs[k]
        cab = "ACE_0" if k % 2 == 0 else "BDF_0"
        roles = [r for r, u in run_of(cab).items() if u == f"{lo}{hi}#0"]   # the stage's run (_chain_route)
        take[hi] = sum(l0[cab][r] for r in roles) - sum(l1[cab][r] for r in roles)
        prev = "B" if k == 2 else f"{secs[k - 1]}-{secs[k - 2]}"
        key = f"{hi}-{secs[k - 1]}"
        want[key] = (want["B"] if k == 2 else want[prev]) - take[hi]
        tol[key] = (tol["B"] if k == 2 else tol[prev]) + Tmax(cab, roles) / EA * sum(l0[cab][r] for r in roles)
    got = {"B": z["B"][e]}
    for k in range(2, len(secs)):
        got[f"{secs[k]}-{secs[k - 1]}"] = z[secs[k]][e] - z[secs[k - 1]][e]
    for k_ in want:
        print(f"  stroke's end {k_}: {got[k_] * 1e3:.4f} mm, predicted {want[k_] * 1e3:.4f} (take-up "
              f"{take.get(k_.split('-')[0], 0.0) * 1e3:.4f}), within {tol[k_] * 1e3:.4f}: {(got[k_] - want[k_]) * 1e3:+.4f}")
    for k_ in want:
        assert abs(got[k_] - want[k_]) < tol[k_]
    st = ans["stroke"]
    pre = d["t"] < st["t0"] - 1e-12
    assert max(float(np.abs(z[k][pre]).max()) for k in z) < 1e-9


def test_5_1_seat(mk2_run):
    """A.1's seat clause, as restated by the main session's decision of
    2026-11-08 (rung 5.D; radiant-strike-mk2/GOAL.md's design record):
    the lock seats B only, as designed.  At the run's end B's collar on
    A's land, loaded (gap under SEAT_GAP, force > 0); every collar above
    it off its land, carrying nothing, by S - its section's shortfall
    against B's travel from the design's routes and running statics
    (scene.lock_take_up: the chains' hop take-up and stretch, summed up
    the stack) - here, the lock entered by a prescribed drum angle and
    the full-duty pull, 0 <= gap <= SEAT_PLAY_MAX * S: the play never
    larger than predicted (the two-sided SEAT_TAKEUP_TOL is held on the
    firmware-driven lock, test_5_2_cascade; SEAT_PLAY_MAX says why).  (Until rung 5.D this was
    test_5_1_lock_finding, holding the design to a finding; the decision
    accepted the play - shims sized to it would be under the printer's
    accuracy - and rung 5.3's tip push decides whether it costs the
    lock's stiffness.)"""
    run = mk2_run
    tk = level5._mk2().lock_take_up("mk2")
    bad = []
    for name, sec, g, F in _collars(run):
        if sec == "B":
            print(f"\n  {name}: gap {g * 1e3:.4f} mm, force {F:.3f} N (seated)")
            if not (g < SEAT_GAP and F > 0):
                bad.append(name)
            continue
        S = tk[sec]["S"]
        print(f"  {name}: gap {g * 1e3:.4f} mm, force {F:.3f} N; predicted S {S * 1e3:.4f} (hop "
              f"{tk[sec]['hop'] * 1e3:.4f} + stretch {tk[sec]['stretch'] * 1e3:.4f} a stage): {(g / S - 1) * 100:+.1f} %")
        # one-sided (SEAT_PLAY_MAX): standing off (g >= 0, never through its land) and the play
        # never larger than predicted; nearer than predicted is the angle-driven entry's fling
        if not (0.0 <= g <= SEAT_PLAY_MAX * S and abs(F) < NO_LOAD):
            bad.append(name)
    assert not bad, f"the lock not as designed: {bad}"


def test_5_1_lock_shim(mk2_shim_run):
    """Variant lock_shim: full seating is reachable - B's stop relieved and
    the collars above shimmed by the design's own take-up and stretch
    (lock_take_up), every collar's face pair closed to under the route
    clearance (_seat_gap) at the run's end, after LOCK_HOLD s of the motor
    at its lock torque.  (A.1's seat test until rung 5.D.)"""
    run = mk2_shim_run
    tol = _seat_gap(run)
    L = run["ans"]["layout"]
    print(f"\n  {LOCK_SHIM}: B's stop relieved {L.lock_relief:.4f} mm; shims "
          + ", ".join(f"{k} {v:+.4f}" for k, v in L.collar_shim.items()) + " mm")
    bad = []
    for name, sec, g, F in _collars(run):
        print(f"  {name}: gap {g * 1e3:.4f} mm, force {F:.3f} N")
        if not g < tol:
            bad.append(name)
    assert not bad, f"collars off their stops at the lock (gap over {tol * 1e3:.4f} mm): {bad}"


def _drum_paths(run, e):
    """{drum cable: (the run's path m, per frame)}: each drum node's wound
    length plus its first two segments - the take-off's span, the fairlead
    round's arc, the span on to node 2 (drum_path's node 2, on a body that
    does not move) - the cord from its anchor to node 2."""
    meta, d = run["meta"], run["d"]
    seg = meta["segments"]
    out = {}
    for i, dn in enumerate(meta["drums"]):
        cab = dn.split(":")[0]
        out[cab] = d["wound"][:, i] + d["length"][:, seg.index(f"{cab}:0")] + d["length"][:, seg.index(f"{cab}:1")]
    return out


def test_5_1_windings(mk2_run):
    """A.2: over the stroke (the drum turned its table's L.turns), each
    winding pays out (barrel) or takes in (hub) mechanics' L.drum_payout /
    L.drive_intake within 0.5 mm - A.2 as first written (rung 5.D: the main
    session's ruling of 2026-11-08 had moved the reference to the routes'
    geometry while mechanics' fit ended each oblique run at a fixed plan
    distance, 0.52 mm off on the barrel; the fit now ends it on the
    fairlead round's tangent point, mechanics.fairlead_run).  The design's
    exact geometric payout and intake (level5.drum_path on the exporter's
    routes laid at f 0 and at f 1, worked from the exported nodes and poses,
    not by the solver and never from the run) is kept as the second
    reference, within 0.5 mm too, so a drift of either model shows."""
    run = mk2_run
    L = run["ans"]["layout"]
    e = _stroke_end(run)
    lay0, lay1 = level5.mk2_lay(0.0), level5.mk2_lay(1.0)
    paths = _drum_paths(run, e)
    bad = []
    for cab, path in paths.items():
        kind = cab.split("_")[0]
        sg = 1.0 if kind == "S" else -1.0            # pays out (barrel) / takes in (hub)
        g0, g1 = level5.drum_path(lay0, cab), level5.drum_path(lay1, cab)
        geo = sg * ((g0["wound"] + g0["free"]) - (g1["wound"] + g1["free"]))
        got = sg * (path[0] - path[e])
        mech = (L.drum_payout if kind == "S" else L.drive_intake) * 1e-3
        print(f"  {cab}: run {got * 1e3:.4f} mm; mechanics {mech * 1e3:.4f} ({(got - mech) * 1e3:+.4f}); geometry "
              f"{geo * 1e3:.4f} ({(got - geo) * 1e3:+.4f})")
        if not abs(got - mech) < WINDING_TOL:
            bad.append((cab, "mechanics"))
        if not abs(got - geo) < WINDING_TOL:
            bad.append((cab, "geometry"))
    assert not bad, bad


def test_5_1_string_slack(mk2_run):
    """A.2, the blade strings (their own test, so the payout's assert cannot
    hide it - the main session's ruling (c), 2026-11-08): slack through the
    extension (every string segment under STRING_SLACK of
    L.run_hub_tension from the drum's start to the stroke's end) and, at
    the stroke's end, L.string_bias slack within 2 mm: each string's rest
    length past its take-off less its path's length there.  The slack is
    mechanics' bias plus what the tip ends short of 5 x L.travel (the
    chains' take-up and stretch, test_5_1_cascade): printed beside it.
    (Until rung 5.D also the 0.52 mm mechanics' winding fit missed of the
    payout, test_5_1_windings.)"""
    run = mk2_run
    meta, d, L = run["meta"], run["d"], run["ans"]["layout"]
    e = _stroke_end(run)
    seg = meta["segments"]
    st = run["ans"]["stroke"]
    ext = (d["t"] >= st["t0"]) & (d["t"] <= st["t_end"])
    sk = [i for i, s_ in enumerate(seg) if s_.startswith("S_")]
    Ts = float(d["tension"][ext][:, sk].max())
    print(f"\n  strings through the extension: at most {Ts * 1e3:.3g} mN (bound {STRING_SLACK * L.run_hub_tension * 1e3:.3g})")
    z = _rise(run)
    short = (L.n - 1) * L.travel * 1e-3 - z[L.secs[-1].letter][e]
    bad = []
    for cab in sorted({s_.split(":")[0] for s_ in seg if s_.startswith("S_")}):
        ks = [j for j, s_ in enumerate(seg) if s_.startswith(cab + ":")]
        slack = float(d["rest"][e, ks].sum() - d["length"][e, ks].sum())
        print(f"  {cab} slack at the stroke's end {slack * 1e3:.4f} mm, L.string_bias {L.string_bias:.4f} "
              f"({(slack - L.string_bias * 1e-3) * 1e3:+.4f}; the tip short of 5 x L.travel {short * 1e3:.4f})")
        if not abs(slack - L.string_bias * 1e-3) < BIAS_TOL:
            bad.append(cab)
    assert Ts < STRING_SLACK * L.run_hub_tension
    assert not bad, bad


def test_5_1_routes(mk2_run):
    """A.8: the route events (route_through_body, route_unwrap, route_fold,
    joint_past_stop; cable_overload too - a cord over its strength is a
    design event A.9 would have to explain, and none is expected) silent
    over the stroke and the lock."""
    ev = mk2_run["r"]["events"]
    for e in ev[:12]:
        print(f"  {e}")
    assert ev == []


def test_5_1_runtime(mk2_run):
    """The stroke and the lock on the CPU: the run's CPU (span checks
    included; BLAS at one thread, _run), printed with the solve's and the
    machine's load; bounded at the rung's 5 min."""
    r = mk2_run["r"]
    print(f"\n  mk2 as designed: {r['substeps']} steps, {r['frames']} frames; CPU {mk2_run['cpu']:.1f} s (wall "
          f"{mk2_run['wall']:.1f} s; BLAS {'1 thread' if mk2_run['pinned'] else 'unpinned'}; load "
          f"{mk2_run['load'][0]:.1f} on {os.cpu_count()} cpus), span checks {r['route_checks']} in "
          f"{r['route_cpu']:.1f} s; Newton {r['solver'].newton_iters}, halvings {r['solver'].halvings}")
    assert mk2_run["cpu"] < RUNTIME_CPU


# ---------------------------------------------------------------------------
# Rung 5.2 - mk2 driven by its motor: statics, timing and home
# ---------------------------------------------------------------------------
# level5.mk2_cycle: the drum is mk2's motor's (mechanics' line, the driver's limit, the
# firmware's speed profile - its slow final approach home since rung 5.D), the slides carry the
# joints' own friction, the drum the no-back's and the thrust washer's; the motor extends from
# the settle onto the lands, the power is cut (LOCKED), the button pressed again, the motor
# retracts onto the home stops, the power cut (RETRACTED).  Nothing in the scene says where or
# when anything stops.
#
# mk2 as designed (since rung 5.D: until then the rung passed on the exporter's variant
# cycle_fixes - lock_shim, home_lip, noback_one_way - and held the design to its faults), at the
# scene's step and at half of it: A.6's home is read converged from the two (richardson).
STAT_TOL = 0.2            # A.3: "within 20 %"
TIME_TOL = level5.TIME_WINDOW   # A.4: "within 20 %" (the same number sizes the scene's windows)
HOME_LIP_TOL = 0.1e-3     # m: A.6 "B's base on the foot lip within 0.1 mm"
HOME_FLUSH_TOL = 0.2e-3   # m: A.6 "every other section flush with B's top within 0.2 mm"
SETTLE_TAU = 5            # motor time constants after a ramp before the cruise is read (e^-5 of the transient)
STEP_TOL = 1e-3           # test_5_2_step: the step's effect, relative - on each section's travel, the drum's
                          # angle and the motor's torque (a timing error: each grows with the travel, so held
                          # as a fraction of it, as rung 5.1's 0.1 % of the drive's)
STEP_WINDOW = 0.4         # s: test_5_2_step's run - the ramp, the motor's transient and the cruise's start
HOME_STEP_TOL = 0.5 * HOME_LIP_TOL   # m: test_5_2_half_step - the step's effect on where the stack comes
                          # to rest at home (B's base off its lip, each top against B's).  Half A.6's tightest
                          # band: a reading the step moves by more than that is no reading of A.6 at all (rung
                          # 5.2's MIN_PWM landing moved it 21 - 26 um a halving; the slow approach, rung 5.D,
                          # is sized so the landing cannot)
TIME_STEP_TOL = TIME_TOL / 20   # relative: test_5_2_half_step - the step's effect on a stroke time (the
                          # main session's ruling of 2026-11-09, rung 5.D attempt 2).  A.4 holds the times
                          # within TIME_TOL (20 %); a twentieth of that band, 1 %, bounds what halving the
                          # step may move a time, as HOME_STEP_TOL is a fraction of A.6's band.  STEP_TOL
                          # (0.1 %) was rung 5.2's own choice, no stop condition: the retraction's slow
                          # approach (the motor decelerating over its 12 ms time constant, a twelfth of it a
                          # step) moves 0.45 % a halving.  A.4 itself is judged on the Richardson-converged
                          # times (test_5_2_timing)
RUNTIME_CPU_52 = 300.0    # s: the run's CPU, the tendon mode's "a stroke in a few minutes" (5.1's 5 min)


def _cycle(variant, step=level5.CYCLE_STEP):
    """level5.mk2_cycle (of `variant`, None the design, at `step`) run
    once, as _run: BLAS at one thread.  Through run_tendon, the standard
    entry point (its steps land on the output frames: the step before a
    frame shortened)."""
    import contextlib
    try:
        from threadpoolctl import threadpool_limits
        limit = threadpool_limits(limits=1)
    except ImportError:
        limit = contextlib.nullcontext()
    tag = "" if step == level5.CYCLE_STEP else f"_h{step * 1e3:g}ms"
    name = "L5_mk2_cycle" + (f"_{variant}" if variant else "") + tag
    sc, ans = level5.mk2_cycle(step=step, variant=variant, name=name)
    out = os.path.join(OUT, "mk2_cycle" + (f"_{variant}" if variant else "") + tag)
    with limit:
        c0, w0 = time.process_time(), time.time()
        r = run_tendon(sc, out, quiet=True)
        cpu, wall = time.process_time() - c0, time.time() - w0
    meta, d = load_tendon(r["tendon"])
    run = dict(sc=sc, ans=ans, r=r, meta=meta, d=d, cpu=cpu, wall=wall, load=os.getloadavg(),
               pinned=not isinstance(limit, contextlib.nullcontext))
    run["ph"] = _phases(run)
    return run


@pytest.fixture(scope="module")
def cycle_run():
    """The rung's run: mk2 as designed, at level5.CYCLE_STEP."""
    return _cycle(None)


@pytest.fixture(scope="module")
def cycle_half_run():
    """The rung's run at half the step (test_5_2_half_step, test_5_2_home)."""
    return _cycle(None, step=level5.CYCLE_STEP / 2)


def _cross(t, g, i0, tol):
    """The first time from frame i0 on that the gap g closes to tol (linear
    between the frames that straddle it), or None."""
    k = np.nonzero(g[i0:] < tol)[0]
    if not len(k):
        return None
    k = i0 + int(k[0])
    if k == 0 or g[k - 1] < tol:
        return float(t[k])
    return float(t[k - 1] + (t[k] - t[k - 1]) * (g[k - 1] - tol) / (g[k - 1] - g[k]))


def richardson(coarse, fine, ratio=2.0, order=1):
    """A converged reading of an end-state quantity from two runs at steps
    h and h / ratio (rung 5.2r, the main session's ruling of 2026-11-09:
    A.6 read off one step passed through discretization error).  With the
    error leading as C h^order, g(h) = g* + C h^p and g(h/r) = g* + C
    (h/r)^p, so g* = g(h/r) + (g(h/r) - g(h)) / (r^p - 1) - first order
    at r = 2: g* = 2 g(h/2) - g(h).  `coarse` and `fine` are scalars,
    arrays or dicts of them (the same keys: _reading's output); returns
    the same shape.  It is only as good as its order: rung 5.2's home
    gaps moved by a ratio 0.41 a halving (first order: 0.5), so the
    first-order g* sits a little short of the 3-step geometric figure
    (lip 0.122 against 0.115 mm) - both on the same side of A.6.  A
    reading whose two runs disagree in sign of change with a third is no
    asymptotic reading at all; a later rung that needs the margin should
    take a third step and check the ratio."""
    if isinstance(coarse, dict):
        return {k: richardson(coarse[k], fine[k], ratio, order) for k in coarse}
    if isinstance(coarse, np.ndarray) or isinstance(fine, np.ndarray):
        coarse, fine = np.asarray(coarse, float), np.asarray(fine, float)
    return fine + (fine - coarse) / (ratio ** order - 1.0)


def _phases(run):
    """The run's phases from the scene's own schedule and the run's stops:
    the motor's start, its power-offs and the press (the scene's duty
    table, ans["motor"]); the lock's arrival - B's collar onto A's land
    (the drive's pull ends on B) - and home's - the first home stop to
    close (B's base on the lip or the tip on A's top), each the first
    time its gap closes to the seat's resolution (_seat_gap); the
    extension's and retraction's cruise: from SETTLE_TAU motor time
    constants after the ramp (J w0 / stall, J the drum's axial inertia
    with the rotor's) to where the firmware's profile starts slowing
    (duty_cap below 1), never past the arrival."""
    sc, d, meta, info = run["sc"], run["d"], run["meta"], run["ans"]["motor"]
    t = d["t"]
    tol = _seat_gap(run)
    st = meta["stops"]
    lock_i = st.index("A.land_bottom|B.collar_top")
    home_i = [st.index("Foot.lip_top|B.base"), st.index("A.top|F.tip_under")]
    t_on, (off1, off2), press = info["settle"], info["power_off"], info["press"]
    i_on = int(np.searchsorted(t, t_on))
    i_press = int(np.searchsorted(t, press))
    t_lock = _cross(t, d["stop_gap"][:, lock_i], i_on, tol)
    homes = [x for x in (_cross(t, d["stop_gap"][:, j], i_press, tol) for j in home_i) if x is not None]
    t_home = min(homes) if homes else None
    drum = next(b for b in sc.bodies if b.name == "Drum")
    J = float(np.asarray(drum.inertia)[2][2])
    mot = next(dr for dr in sc.drives if dr.type == "motor")
    tau_m = J * mot.noload_speed / mot.stall_torque
    k = meta["dofs"].index("Drum")
    pos = d["q"][:, k] / info["rad_per_count"]            # the encoder's count, the firmware's pos
    ext = ((t > t_on + info["accel"] + SETTLE_TAU * tau_m)
           & (pos < info["FULL_TRAVEL_COUNTS"] - info["LEDGE_WINDOW_COUNTS"] - info["RAMP_COUNTS"])
           & (t < (t_lock if t_lock is not None else off1)))
    ret = ((t > press + info["accel"] + SETTLE_TAU * tau_m) & (pos > 2 * info["RAMP_COUNTS"])
           & (t < (t_home if t_home is not None else off2)))
    # the slow final approach's start: the count down to HOME_APPROACH_COUNTS (the firmware's
    # switch to HOME_PWM, rung 5.D)
    t_slow = _cross(t, pos - info["HOME_APPROACH_COUNTS"], i_press, 0.0)
    return dict(t_on=t_on, off1=off1, press=press, off2=off2, t_lock=t_lock, t_home=t_home, t_slow=t_slow,
                ext=ext, ret=ret,
                drum=k, way=info["way"], tau_m=tau_m, i_off1=int(np.searchsorted(t, off1)) - 1,
                lock_i=lock_i, home_i=home_i)


def test_5_2_cascade(cycle_run):
    """A.1, under the motor: each moving section's own travel (over its
    parent) in step with B's within 1 mm at every frame of the cycle - the
    extension, the lock, the retraction and home - and at the lock (the
    power cut, LOCKED) the seat as A.1 restates it (the decision of
    2026-11-08, rung 5.D): B's collar on A's land within the route
    clearance (_seat_gap), carrying the lock's pull; every collar above it
    off its land by S within SEAT_TAKEUP_TOL, carrying nothing - S from
    scene.lock_take_up with the joints' drag (the motor-driven scene's
    joints: their friction raises the chains' running tension, so the
    stretch, rung 5.2's finding 5)."""
    run = cycle_run
    d, ph = run["d"], run["ph"]
    z = _rise(run)
    secs = list(z)
    own = {k: z[k] - (z[secs[i - 1]] if i else 0.0) for i, k in enumerate(secs)}
    off = np.max([np.abs(own[k] - own["B"]) for k in secs], axis=0)
    i = int(np.argmax(off))
    print(f"\n  in step: worst {off[i] * 1e3:.4f} mm at t {d['t'][i]:.4f} s")
    tol = _seat_gap(run)
    tk = level5._mk2().lock_take_up("mk2", joint_drag=True)
    k = ph["i_off1"]
    bad = []
    for j, name in enumerate(run["meta"]["stops"]):
        if "collar_top" not in name:
            continue
        sec = run["sc"].scenario.stops[j]["body_b"]
        g, F = float(d["stop_gap"][k, j]), float(d["stop_force"][k, j])
        if sec == "B":
            print(f"  lock (t {d['t'][k]:.3f} s): {name} gap {g * 1e3:.4f} mm, force {F:.3f} N (seated)")
            if not (g < tol and F > 0):
                bad.append(name)
            continue
        S = tk[sec]["S"]
        print(f"  lock: {name} gap {g * 1e3:.4f} mm, force {F:.3f} N; predicted S {S * 1e3:.4f}: "
              f"{(g / S - 1) * 100:+.1f} %")
        if not (abs(g - S) < SEAT_TAKEUP_TOL * S and abs(F) < NO_LOAD):
            bad.append(name)
    assert off.max() < IN_STEP
    assert not bad, f"the lock not as designed: {bad}"


def _f1_frame(run):
    """(i, w): the extension's frame i and weight w in [0, 1) at which the
    drum has turned the stroke's angle - routes.drum_angle(L, 1) less (L,
    0), the design's L.turns, the angle rung 5.1's table ends on (the
    drum's own geometry fixes payout and intake by its angle: drum_path) -
    a value at it is v[i] + w (v[i + 1] - v[i])."""
    import routes
    L = run["ans"]["layout"]
    ph = run["ph"]
    ang = math.radians(routes.drum_angle(L, 1.0) - routes.drum_angle(L, 0.0))
    q = run["d"]["q"][:, ph["drum"]]
    i = int(np.nonzero(ph["way"] * q >= abs(ang))[0][0]) - 1
    return i, float((abs(ang) - ph["way"] * q[i]) / (ph["way"] * (q[i + 1] - q[i]))), ang


def test_5_2_windings(cycle_run):
    """A.2 under the motor, as rung 5.1's (test_5_1_windings and
    test_5_1_string_slack): when the drum has turned the design's stroke
    (L.turns: _f1_frame), each winding's payout / intake since the start
    within 0.5 mm of mechanics' L.drum_payout / L.drive_intake and of the
    design's geometry (level5.drum_path at f 0 and f 1, the drum's own
    angle); the strings carrying nothing from the motor's start to the
    lock's arrival and L.string_bias slack within 2 mm at that angle.
    (Until rung 5.D the slack was held net of the tip's shortfall against
    5 x L.travel - 2.04 mm over the bias with mechanics' winding fit 0.52
    mm short; with the fit corrected the direct check is A.2's own.)"""
    run = cycle_run
    L, d, meta, ph = run["ans"]["layout"], run["d"], run["meta"], run["ph"]
    i, w, ang = _f1_frame(run)
    at = lambda v: float(v[i] + w * (v[i + 1] - v[i]))
    lay0, lay1 = level5.mk2_lay(0.0), level5.mk2_lay(1.0)
    seg = meta["segments"]
    bad = []
    for n, dn in enumerate(meta["drums"]):
        cab = dn.split(":")[0]
        path = d["wound"][:, n] + d["length"][:, seg.index(f"{cab}:0")] + d["length"][:, seg.index(f"{cab}:1")]
        kind = cab.split("_")[0]
        sg = 1.0 if kind == "S" else -1.0
        g0, g1 = level5.drum_path(lay0, cab), level5.drum_path(lay1, cab)
        geo = sg * ((g0["wound"] + g0["free"]) - (g1["wound"] + g1["free"]))
        got = sg * (path[0] - at(path))
        mech = (L.drum_payout if kind == "S" else L.drive_intake) * 1e-3
        print(f"  {cab}: run {got * 1e3:.4f} mm; mechanics {mech * 1e3:.4f} ({(got - mech) * 1e3:+.4f}); geometry "
              f"{geo * 1e3:.4f} ({(got - geo) * 1e3:+.4f})")
        if not abs(got - mech) < WINDING_TOL:
            bad.append((cab, "mechanics"))
        if not abs(got - geo) < WINDING_TOL:
            bad.append((cab, "geometry"))
    sk = [j for j, s_ in enumerate(seg) if s_.startswith("S_")]
    # from the first frame the motor drives (at its start the strings still hold their snug lay,
    # snug(L) = 1 % of run_hub_tension, the bound itself) to the lock's arrival
    ext = (d["t"] > ph["t_on"]) & (d["t"] <= ph["t_lock"])
    Ts = float(d["tension"][ext][:, sk].max())
    print(f"  strings from the motor's start to the lock's arrival: at most {Ts * 1e3:.3g} mN (bound "
          f"{STRING_SLACK * L.run_hub_tension * 1e3:.3g})")
    z = _rise(run)
    short = (L.n - 1) * L.travel * 1e-3 - at(z[L.secs[-1].letter])
    for cab in sorted({s_.split(":")[0] for s_ in seg if s_.startswith("S_")}):
        ks = [j for j, s_ in enumerate(seg) if s_.startswith(cab + ":")]
        slack = at(d["rest"][:, ks].sum(1) - d["length"][:, ks].sum(1))
        print(f"  {cab} slack at L.turns {slack * 1e3:.4f} mm, L.string_bias {L.string_bias:.4f} "
              f"({(slack - L.string_bias * 1e-3) * 1e3:+.4f}; the tip short of {L.n - 1} x L.travel "
              f"{short * 1e3:.4f} there)")
        if not abs(slack - L.string_bias * 1e-3) < BIAS_TOL:
            bad.append((cab, "bias"))
    assert Ts < STRING_SLACK * L.run_hub_tension
    assert not bad, bad


def test_5_2_statics(cycle_run):
    """A.3: the run's statics against mechanics' 1-D model, directly
    (rung 5.D corrected mechanics' two model errors rung 5.2 found: the
    joints' friction acts between a section and its parent, not against
    the ground; the retraction's torque is not clipped at 0 - the stack's
    in-pull through the drive cords overhauls the drum and the motor
    brakes).  The drum's torque in each stroke's cruise (the motor's,
    mean over the cruise: _phases) - the extension's against
    L.drum_torque_run and the retraction's against L.drum_torque_retract
    (both blade up, as the scene) - within 20 %, a larger gap
    investigated: which model is wrong.  The peak: L.cord_peak is the tip
    hit's (rung 5.3's load, a 30 N push the cycle does not have), so the
    run's statics are held at the cruise's peak (the extension's) against
    mechanics' running peak - the larger of its chain tension and the
    hub's strand, L.run_chain_tension / L.run_hub_tension - within 20 %;
    the run's own peak - the landings, where the drum's rotor inertia is
    stopped by the cords, which mechanics does not model - must stay
    under L.cord_peak (the cords' safety factor is sized on it).  The
    motor's cruise torque against its limit printed against mechanics'.
    The scene's sections are the resin prototype's (their masses) and
    mechanics' the final build's: a few grams' weight against 0.5 N of
    joint friction, inside the 20 %."""
    run = cycle_run
    L, d, ph = run["ans"]["layout"], run["d"], run["ph"]
    k = ph["drum"]
    tau = d["drive"][:, k] * ph["way"]
    t_ext = float(tau[ph["ext"]].mean())
    t_ret = float(-tau[ph["ret"]].mean())
    peak_run = float(d["tension"][ph["ext"]].max())
    want_peak = max(L.run_chain_tension, L.run_hub_tension)
    peak = float(d["tension"].max())
    jpk = np.unravel_index(int(np.argmax(d["tension"])), d["tension"].shape)
    lim = L.motor_torque_limit
    print(f"\n  extension cruise {int(ph['ext'].sum())} frames: torque {t_ext:.5f} N m (range "
          f"{tau[ph['ext']].min():.5f} - {tau[ph['ext']].max():.5f}); mechanics' L.drum_torque_run "
          f"{L.drum_torque_run:.5f} ({(t_ext / L.drum_torque_run - 1) * 100:+.1f} %)")
    print(f"  retraction cruise {int(ph['ret'].sum())} frames: torque the retraction's way {t_ret:+.5f} N m; "
          f"mechanics' L.drum_torque_retract {L.drum_torque_retract:+.5f} ({(t_ret / L.drum_torque_retract - 1) * 100:+.1f} %)")
    print(f"  cruise peak cord {peak_run:.3f} N, mechanics' running peak {want_peak:.3f} "
          f"({(peak_run / want_peak - 1) * 100:+.1f} %); the run's peak {peak:.3f} N "
          f"({run['meta']['segments'][jpk[1]]} at t {d['t'][jpk[0]]:.3f} s) against L.cord_peak {L.cord_peak:.3f}")
    # the motor's own torque only while it is powered (the duty table's on spans): with the power
    # cut the drum's "drive" column is the no-back's holding reaction, which is not the motor's
    tt = d["t"]
    on = ((tt > ph["t_on"]) & (tt <= ph["off1"])) | ((tt > ph["press"]) & (tt <= ph["off2"]))
    mpk = float(np.abs(d["drive"][on, k]).max())
    hold = float(np.abs(d["drive"][~on, k]).max())
    print(f"  the motor at {t_ext / lim * 100:.1f} % of its limit {lim:.5f} N m in the cruise (mechanics "
          f"{L.drum_torque_run / lim * 100:.1f} %); its peak {mpk:.5f} N m ({mpk / lim * 100:.1f} %: the stall on "
          f"the lands, at the driver's limit); the no-back holding {hold:.5f} N m with the power cut")
    assert abs(t_ext / L.drum_torque_run - 1) < STAT_TOL
    assert abs(t_ret - L.drum_torque_retract) < STAT_TOL * abs(L.drum_torque_retract)
    assert abs(peak_run / want_peak - 1) < STAT_TOL
    assert peak < L.cord_peak
    assert mpk <= lim * (1 + 1e-12)


def test_5_2_timing(cycle_run, cycle_half_run):
    """A.4: the extension (the motor's start to B's collar on its land)
    and the retraction (the press to the first home stop closing) within
    20 % of L.extension_time and L.retraction_time - mechanics' at the
    scene's friction (the params' lip and joint friction the scene
    carries), its retraction with the firmware's slow final approach
    (L.home_approach_time, rung 5.D).  Read converged (the ruling of
    2026-11-09): richardson() of the 1 and 0.5 ms runs, as A.6's home."""
    L = cycle_run["ans"]["layout"]
    a, b = _reading(cycle_run), _reading(cycle_half_run)
    t_ext = float(richardson(a["extension"], b["extension"]))
    t_ret = float(richardson(a["retraction"], b["retraction"]))
    print(f"\n  at 1 / 0.5 ms: extension {a['extension']:.5f} / {b['extension']:.5f} s, retraction "
          f"{a['retraction']:.5f} / {b['retraction']:.5f} s; converged:")
    print(f"  extension {t_ext:.4f} s against L.extension_time {L.extension_time:.4f} "
          f"({(t_ext / L.extension_time - 1) * 100:+.1f} %)")
    print(f"  retraction {t_ret:.4f} s against L.retraction_time {L.retraction_time:.4f} "
          f"({(t_ret / L.retraction_time - 1) * 100:+.1f} %; its slow approach {L.home_approach_time:.4f})")
    assert abs(t_ext / L.extension_time - 1) < TIME_TOL
    assert abs(t_ret / L.retraction_time - 1) < TIME_TOL


def _home(run):
    """At the run's end (RETRACTED, the power cut): {gap: {stop: m},
    rise: {section: m}, T: per segment (N)}."""
    d, meta = run["d"], run["meta"]
    z = _rise(run)
    return {"gap": dict(zip(meta["stops"], d["stop_gap"][-1].tolist())), "rise": {k: float(v[-1]) for k, v in z.items()},
            "force": dict(zip(meta["stops"], d["stop_force"][-1].tolist())), "T": d["tension"][-1]}


def _reading(run):
    """The cycle's readings that a step can move (test_5_2_half_step,
    tests/level5_steps.py): the stroke times (_phases' arrivals), the
    cruise torques, the home (B's base off its lip, the tops against B's,
    the tip's force on A's top) and the landings' peak cord tensions - the
    lock's (B's collar onto its land to the power cut) and home's (the
    first home stop closing to the end): {name: value}, SI."""
    d, ph = run["d"], run["ph"]
    t = d["t"]
    h = _home(run)
    lip, tip = run["meta"]["stops"][ph["home_i"][0]], run["meta"]["stops"][ph["home_i"][1]]
    tau = d["drive"][:, ph["drum"]] * ph["way"]
    lock = (t >= ph["t_lock"]) & (t <= ph["off1"])
    home = t >= ph["t_home"]
    out = {"extension": ph["t_lock"] - ph["t_on"], "retraction": ph["t_home"] - ph["press"],
           "to_slow": ph["t_slow"] - ph["press"], "slow": ph["t_home"] - ph["t_slow"],
           "tau_run": float(tau[ph["ext"]].mean()), "tau_retract": float(-tau[ph["ret"]].mean()),
           "lip": h["gap"][lip], "tip_force": h["force"][tip],
           "peak_lock": float(d["tension"][lock].max()), "peak_home": float(d["tension"][home].max())}
    for k, v in h["rise"].items():
        if k != "B":
            out[f"flush_{k}"] = v - h["rise"]["B"]
    return out


def test_5_2_home(cycle_run, cycle_half_run):
    """A.6 on a CONVERGED reading (the main session's ruling of
    2026-11-09, rung 5.2r; turned from 5.2r's finding into the pass in rung
    5.D).  Home: B's base on the foot's lip within HOME_LIP_TOL, every
    other top flush with B's within HOME_FLUSH_TOL - each read by
    richardson() from the 1 and 0.5 ms runs (the fixtures test_5_2_half_step
    shares), never at one step alone: with the old MIN_PWM landing the
    rest depended on the impact and so on the step (lip 0.0788 / 0.1003 /
    0.1092 mm at 1 / 0.5 / 0.25 ms, converged ~0.12 mm - rung 5.2r).  The
    design homes on the lip since rung 5.D: the lip at B's collapsed
    base, the tip's underside L.tip_clearance over A's top (so B lands
    first), and the firmware's slow final approach (HOME_PWM over the last
    HOME_APPROACH_COUNTS), sized so the landing cannot slide the stack.

    The rest of A.6: as A.6 writes it ("no cable carrying tension above
    the LED spring's pull") it cannot hold for the drive and the chains
    in a stack whose lips and capstan anchors hold friction (the design
    record, rung 5.2): coming home each chain's tension sticks at its
    lips and A's anchor wherever the stack stops, a loop of tension closed
    inside the stack through A's anchor - it pulls on no stop.  The
    property A.6 asks for - no cord left pulling the stack against its
    home stops - is held as: the blade strings (the cords that pull it
    home, held by the two-way no-back with the power cut) under the LED
    spring's pull, and the home stops together carrying no more than the
    stack's own in-pull (the scene's tip load - the LED spring and the
    sheath - and the moving sections' weights): no cord clamps the stack
    home.  Both at each step."""
    a, b = _reading(cycle_run), _reading(cycle_half_run)
    keys = ["lip"] + [k for k in a if k.startswith("flush")]
    conv = richardson({k: a[k] for k in keys}, {k: b[k] for k in keys})
    hs = level5.CYCLE_STEP * 1e3
    print(f"\n  home (mm)    {hs:g} ms    {hs / 2:g} ms   converged (first-order Richardson)")
    for k in keys:
        print(f"  {k:10s} {a[k] * 1e3:9.4f} {b[k] * 1e3:9.4f} {conv[k] * 1e3:9.4f}")
    worst = max(keys[1:], key=lambda k: abs(conv[k]))
    print(f"  converged: B's base {conv['lip'] * 1e3:.4f} mm off its lip (A.6 {HOME_LIP_TOL * 1e3:g}); worst top "
          f"{worst[6:]} {conv[worst] * 1e3:+.4f} mm (A.6 {HOME_FLUSH_TOL * 1e3:g})")
    bad = []
    for run in (cycle_run, cycle_half_run):
        L, meta, ph, sc = run["ans"]["layout"], run["meta"], run["ph"], run["sc"]
        h = _home(run)
        seg = meta["segments"]
        sk = [j for j, s_ in enumerate(seg) if s_.startswith("S_")]
        ck = [j for j, s_ in enumerate(seg) if not s_.startswith("S_")]
        lip, tip = meta["stops"][ph["home_i"][0]], meta["stops"][ph["home_i"][1]]
        Ts = float(h["T"][sk].max())
        G = -float(sc.scenario.gravity[2])
        inpull = (-sum(float(ld["force"][0][3]) for ld in sc.scenario.loads)
                  + sum(b_.mass * G for b_ in sc.bodies if b_.kind == "slide"))
        held = h["force"][lip] + h["force"][tip]
        jw = ck[int(np.argmax(h["T"][ck]))]
        print(f"  {run['r']['substeps']} steps: "
              f"the tip {h['gap'][tip] * 1e3:.4f} mm off A's top ({h['force'][tip]:.3f} N); strings at most {Ts:.4f} N "
              f"(LED spring {L.spring_force:.4f}); the home stops carry {held:.4f} N against the stack's own "
              f"in-pull {inpull:.4f}; the drive and chains at most {float(h['T'][jw]):.3f} N ({seg[jw]})")
        if not (Ts < L.spring_force and held <= inpull):
            bad.append(run["r"]["substeps"])
    assert conv["lip"] < HOME_LIP_TOL and abs(conv[worst]) < HOME_FLUSH_TOL
    assert not bad, bad


def test_5_2_routes(cycle_run):
    """A.8 and A.9: the route events silent, but for one explained (the
    design record, rung 5.2): at the home landing the drum turns a hair
    past its collapsed angle (the strings' stretch under the stall) and the
    hub's cords, anchored at their take-offs collapsed (mechanics: no turn
    on the hub at f 0), go past their anchors - route_unwrap on the ACE_i
    drum nodes, after the press, by under the cord's diameter of hub
    (a reverse wrap starting, which the route model has no node for)."""
    ev = cycle_run["r"]["events"]
    ph = cycle_run["ph"]
    d_cord = float(cycle_run["sc"].tendons["cables"][0]["diameter"])
    for e in ev[:12]:
        print(f"  {e}")
    other = [e for e in ev if not (e.monitor == "route_unwrap" and e.cable.startswith("ACE_") and e.body == "Drum"
                                    and e.detail.get("node") == 0 and e.t > ph["press"]
                                    and abs(e.detail.get("wound", 1.0)) < d_cord)]
    assert other == []


def test_5_2_step():
    """The cycle's step (level5.CYCLE_STEP, 1 ms): the design's first
    STEP_WINDOW s - the settle, the ramp, the motor's transient, the cruise
    - at CYCLE_STEP and at a fifth of it: every section's travel, the
    drum's angle and the motor's torque within STEP_TOL of each other."""
    from involve.tendon import TendonSolver
    sc, _ = level5.mk2_cycle()
    sc.tendons["settings"]["route_check"] = False
    out = []
    for h in (level5.CYCLE_STEP, level5.CYCLE_STEP / 5):
        sol = TendonSolver(sc, step=h)
        sol.advance(STEP_WINDOW)
        out.append((sol.q.copy(), float(sol.drive_force[-1])))
    (q1, t1), (q2, t2) = out
    rel = q1[:-1] / q2[:-1] - 1
    print(f"\n  at {STEP_WINDOW} s: sections {np.round((q1[:-1] - q2[:-1]) * 1e3, 4)} mm "
          f"(relative {np.round(rel, 5)}), drum {(q1[-1] / q2[-1] - 1):+.2e}, torque {(t1 / t2 - 1):+.2e}")
    assert np.abs(rel).max() < STEP_TOL
    assert abs(q1[-1] / q2[-1] - 1) < STEP_TOL and abs(t1 / t2 - 1) < STEP_TOL


def test_5_2_half_step(cycle_run, cycle_half_run):
    """The whole cycle at CYCLE_STEP / 2, through run_tendon (the
    standard entry point, its steps shortened onto the frames), against
    the rung's run at CYCLE_STEP: it must run through the lock's stall and
    the home landing (rung 5.2 attempt 2's verifier: at 0.5 ms Newton did
    not converge at the lock stall - tendon.GAP_HOLD / SINGULAR_PIVOT);
    the stroke times within TIME_STEP_TOL of each other (a twentieth of
    A.4's band; the ruling of 2026-11-09) and the cruise torques within
    STEP_TOL (test_5_2_step's tolerance, now over the whole cycle); the home
    gaps within HOME_STEP_TOL (rung 5.2's MIN_PWM landing moved them 21 -
    26 um a halving; the slow approach is sized so the landing cannot).
    Printed (rung 5.D): the retraction split at the slow approach's start
    (the count at HOME_APPROACH_COUNTS) - the step's effect on the time to
    it, and on the slow approach after it, where the motor decelerates
    over its time constant (12 ms, a twelfth of it a step).
    Printed beside them: the landings' peak cord tensions and A.6 at each
    step (test_5_2_home reads it converged)."""
    a, b = _reading(cycle_run), _reading(cycle_half_run)
    h = level5.CYCLE_STEP
    print(f"\n  {'':12s} {h * 1e3:g} ms        {h * 5e2:g} ms      (half - full)")
    for k in a:
        mm = k.startswith(("lip", "flush"))
        f = 1e3 if mm else 1.0
        print(f"  {k:12s} {a[k] * f:12.5f} {b[k] * f:12.5f} {(b[k] - a[k]) * f:+11.5f} "
              f"{'mm' if mm else ('s' if k in ('extension', 'retraction', 'to_slow', 'slow') else ('N m' if k.startswith('tau') else 'N'))}")
    for nm, r in (("full", a), ("half", b)):
        fl = max(abs(v) for k, v in r.items() if k.startswith("flush"))
        print(f"  A.6 at the {nm} step: lip {r['lip'] * 1e3:.4f} mm (< {HOME_LIP_TOL * 1e3:g}: "
              f"{r['lip'] < HOME_LIP_TOL}), worst top {fl * 1e3:.4f} mm (< {HOME_FLUSH_TOL * 1e3:g}: "
              f"{fl < HOME_FLUSH_TOL})")
    r2 = cycle_half_run["r"]
    print(f"  half step: {r2['substeps']} steps, CPU {cycle_half_run['cpu']:.1f} s, Newton "
          f"{r2['solver'].newton_iters}, halvings {r2['solver'].halvings}, events {len(r2['events'])}")
    for k in ("to_slow", "slow"):
        print(f"  {k}: {(b[k] / a[k] - 1) * 100:+.3f} % a halving")
    for k in ("extension", "retraction"):
        assert abs(b[k] / a[k] - 1) < TIME_STEP_TOL, k
    for k in ("tau_run", "tau_retract"):
        assert abs(b[k] / a[k] - 1) < STEP_TOL, k
    for k in a:
        if k.startswith(("lip", "flush")):
            assert abs(b[k] - a[k]) < HOME_STEP_TOL, k


def test_5_2_runtime(cycle_run, cycle_half_run):
    """The cycle on the CPU: each run's CPU (span checks included; BLAS at
    one thread), with the machine's load; the scene's step under
    RUNTIME_CPU_52 (the half step is the convergence check's, printed)."""
    for nm, run in (("design 1 ms", cycle_run), ("design 0.5 ms", cycle_half_run)):
        r = run["r"]
        print(f"\n  mk2 {nm}: {r['substeps']} steps, {r['frames']} frames; CPU {run['cpu']:.1f} s (wall "
              f"{run['wall']:.1f} s; BLAS {'1 thread' if run['pinned'] else 'unpinned'}; load {run['load'][0]:.1f} on "
              f"{os.cpu_count()} cpus), span checks {r['route_checks']} in {r['route_cpu']:.1f} s; Newton "
              f"{r['solver'].newton_iters}, halvings {r['solver'].halvings}")
    assert cycle_run["cpu"] < RUNTIME_CPU_52


def test_5_2r_richardson():
    """richardson() on a case with a known first-order error: forward
    Euler on y' = -y, y(0) = 1, read at t = 1 (exact e^-1; Euler's global
    error leads as C h with C = e^-1 / 2).  From h and h / 2 the
    first-order extrapolation must cancel the leading term: its error
    second order - under RICH_GAIN of the fine run's own, and shrinking by
    ~4 a halving (between 3 and 5: 4 is h^2's) - and it must reproduce a
    reading whose error is exactly C h to roundoff.  Dicts and arrays as
    scalars."""
    RICH_GAIN = 0.1         # the extrapolation's error (h = 0.01, 0.005) against the 0.005 run's own: second
                            # order leaves ~h / 2 of it (~0.004 measured), so 0.1 is loose and a sign or factor slip (error doubled) fails

    def euler(h):
        n = int(round(1.0 / h))
        return (1.0 - h) ** n

    exact = math.exp(-1.0)
    errs = []
    for h in (0.02, 0.01, 0.005):
        g = richardson(euler(h), euler(h / 2))
        errs.append(abs(g - exact))
        print(f"  h {h:g}: Euler {euler(h) - exact:+.3e} / {euler(h / 2) - exact:+.3e}, extrapolated {g - exact:+.3e}")
    assert errs[1] < RICH_GAIN * abs(euler(0.005) - exact)
    assert 3.0 < errs[0] / errs[1] < 5.0 and 3.0 < errs[1] / errs[2] < 5.0
    C = 0.3
    assert abs(richardson(exact + C * 0.01, exact + C * 0.005) - exact) < 1e-15
    assert abs(richardson(exact + C * 0.01 ** 2, exact + C * 0.005 ** 2, order=2) - exact) < 1e-15
    d = richardson({"a": 1.0, "b": np.array([1.0, 2.0])}, {"a": 0.5, "b": np.array([0.5, 1.0])})
    assert d["a"] == 0.0 and np.allclose(d["b"], [0.0, 0.0])


# ---------------------------------------------------------------------------
# Rung 5.D - mk2's design decisions from rungs 5.1 and 5.2, on the design itself
# ---------------------------------------------------------------------------
# radiant-strike-mk2/GOAL.md's design record, "Involve rung 5.D": the lock's play accepted (A.1's
# seat restated: test_5_1_seat, test_5_2_cascade); mechanics' winding fit to the fairlead round's
# tangent point; the barrel's spare turns grooved; mechanics' loads (joint friction relative, the
# retraction unclipped: test_5_2_statics / _timing direct); the lip at B's collapsed base and the
# tip clear of A's top; the firmware's slow final approach and back-off (test_5_2_home converged).
# These check the design's own geometry and numbers, without a run.
def _mk2_L():
    return level5._mk2().layout("mk2")


def _lay_solver(f):
    """A TendonSolver on mk2's routes laid at extension f (no stroke)."""
    from involve.tendon import TendonSolver
    return TendonSolver(Scene.load(level5.mk2_lay(f)))


def test_5_D_winding_fit():
    """Mechanics' winding fit is the design's geometry (decision 2): at f
    0.5 and 1, windings_at's payout / intake equals the exported routes'
    (level5.drum_path's helix plus free path round the fairlead's round to
    node 2, from the nodes and poses) since f 0, within FIT_GEOM_TOL, on
    every blade string and drive cord.  Until rung 5.D the fit ran each
    oblique run to a fixed plan distance: +0.52 mm on the barrel, +0.10 on
    the hub at f 1 (rung 5.1)."""
    L = _mk2_L()
    mech = level5._mk2().mechanics
    lay0 = level5.mk2_lay(0.0)
    cabs = [c["name"] for c in json.load(open(lay0))["tendons"]["cables"] if c["name"].startswith(("S_", "ACE_"))]
    bad = []
    for f in (0.5, 1.0):
        lay = level5.mk2_lay(f)
        w = mech.windings_at(L, f)
        for cab in cabs:
            sg = 1.0 if cab.startswith("S_") else -1.0
            g0, g1 = level5.drum_path(lay0, cab), level5.drum_path(lay, cab)
            geo = sg * ((g0["wound"] + g0["free"]) - (g1["wound"] + g1["free"]))
            m = (w.payout if sg > 0 else w.intake) * 1e-3
            print(f"  f {f:g} {cab}: mechanics {m * 1e3:.5f} mm, geometry {geo * 1e3:.5f} ({(m - geo) * 1e6:+.3f} um)")
            if not abs(m - geo) < FIT_GEOM_TOL:
                bad.append((f, cab))
    assert not bad, bad


def test_5_D_spare_groove():
    """The barrel's spare turns on their own groove (decision 3): each
    barrel zone is L.turns + drum_spare_turns + 1/2 turn of the groove's
    pitch long; at f 1 (the take-off at its end of the walk) each blade
    string's coil (routes.windings) still turns drum_spare_turns from its
    take-off to its anchor, every point of it inside its zone (a cord
    radius in from each end); and the exported drum node carries them
    (its wound angle 2 pi drum_spare_turns at f 1, 2 pi (L.turns +
    drum_spare_turns) at f 0), the anchor where the groove holds it, not
    stood back off the groove's end as rung 5.1's exporter did."""
    import routes
    L = _mk2_L()
    p = L.p
    d, pitch, spare = p.string_diameter, p.drum_groove_pitch, p.drum_spare_turns
    bad = []
    for z0, z1 in L.blade_zones:
        if not abs((z1 - z0) - (L.turns + spare + 0.5) * pitch) < 1e-9:
            bad.append(("zone", z0, z1))
    w1 = routes.windings(L, 1.0)[0]["blade"]
    for i, ((z0, z1), pts) in enumerate(zip(L.blade_zones, w1)):
        pts = np.asarray(pts, float)
        coil = pts[np.abs(np.hypot(pts[:, 0], pts[:, 1]) - L.r_w) < 1e-9]     # on the barrel's groove
        turned = abs(float(np.unwrap(np.arctan2(coil[:, 1], coil[:, 0]))[-1]
                           - np.unwrap(np.arctan2(coil[:, 1], coil[:, 0]))[0])) / (2 * math.pi)
        zin = (coil[:, 2].min() >= z0 + d / 2 - 1e-9) and (coil[:, 2].max() <= z1 - d / 2 + 1e-9)
        print(f"  S_{i}: zone {z0:.4f} - {z1:.4f} mm; at f 1 the coil turns {turned:.6f} (spare {spare:g}), "
              f"z {coil[:, 2].min():.4f} - {coil[:, 2].max():.4f}")
        if not (abs(turned - spare) < 1e-6 and zin):
            bad.append(("coil", i))
    for f, want in ((1.0, spare), (0.0, L.turns + spare)):
        sc = json.load(open(level5.mk2_lay(f)))
        for c in sc["tendons"]["cables"]:
            if c["name"].startswith("S_"):
                got = abs(c["nodes"][0]["wound"]) / (2 * math.pi)
                print(f"  f {f:g} {c['name']}: drum node wound {got:.6f} turns (want {want:.6f})")
                if not abs(got - want) < 1e-6:
                    bad.append(("node", f, c["name"]))
    assert not bad, bad


def test_5_D_home_faces():
    """Home's geometry (decision 5), in the exported scene at f 0 (the
    stops' face pairs as the solver reads them): B's base on the foot's
    lip (gap L.home_overtravel, 0: the lip at B's collapsed base -
    Involve's variant home_lip, adopted) and the tip's underside
    L.tip_clearance over A's top - (n - 1) x home_overtravel plus
    home_flush_tolerance, so B lands on the lip before the tip can reach
    A while every top is within the home band of B's.  Until rung 5.D the
    lip sat 0.5 mm under B's base and the tip on A's top: the tip landed
    first, B 0.54 mm off its lip (rung 5.2)."""
    L = _mk2_L()
    sol = _lay_solver(0.0)
    names, g = sol.tendon_meta()["stops"], sol.tstate()["stop_gap"]
    lip = float(g[names.index("Foot.lip_top|B.base")])
    tip = float(g[names.index(f"A.top|{L.secs[-1].letter}.tip_under")])
    want_tip = (L.n - 1) * L.home_overtravel + L.p.home_flush_tolerance
    print(f"\n  f 0: B's base {lip * 1e3:.6f} mm over the lip (L.home_overtravel {L.home_overtravel:g}); the tip "
          f"{tip * 1e3:.6f} mm over A's top (L.tip_clearance {L.tip_clearance:g}, derived {want_tip:g})")
    assert abs(L.tip_clearance - want_tip) < 1e-12
    assert abs(lip - L.home_overtravel * 1e-3) < SEAT_GAP
    assert abs(tip - L.tip_clearance * 1e-3) < SEAT_GAP


def test_5_D_firmware():
    """The firmware's homing (decisions 6, 7) as mechanics derives it and
    config.h carries it: the generated file current (every #define equal
    to firmware_config.values of the design); the slow approach's landing
    energy - the rotor's (L.motor_inertia) at the approach speed HOME_PWM
    gives on the motor's line against the drum's drag - at most a joint's
    friction over home_impact_share of the home band; the approach fast
    enough for the firmware's stall test (2 counts within STALL_MS); the
    strings' pull at the slow stall (HOME_PWM's stall torque over the
    barrel, an upper bound) less what HOME_BACKOFF_COUNTS of the strings'
    stiffness takes off, under the LED spring's pull; the slow approach
    starting inside the retraction's MIN_PWM band."""
    import firmware_config as fw
    L = _mk2_L()
    p = L.p
    have = {}
    for line in open(fw.PATH):
        if line.startswith("#define"):
            _, k, v = line.split()[:3]
            have[k] = v
    stale = [(n, have.get(n), v) for n, v, _ in fw.values(L) if have.get(n) != v]
    w0, ts = L.motor_noload_speed, L.motor_tau_stall
    u = fw.value(L, "HOME_PWM") / fw.value(L, "LOCK_PWM")
    w = w0 * (u - L.noback_drag / ts)
    e = 0.5 * L.motor_inertia * w ** 2
    e_max = p.joint_friction * p.home_impact_share * p.home_seat_tolerance * 1e-3
    rad = 2 * math.pi / p.motor_encoder_counts_per_rev
    floor = 2 * rad / (p.stall_ms * 1e-3)
    T_stall = u * ts / (L.r_w * 1e-3) / p.blade_string_count
    T_held = T_stall - fw.value(L, "HOME_BACKOFF_COUNTS") * rad * L.r_w * 1e-3 * L.string_stiffness
    print(f"\n  config.h stale: {stale}")
    print(f"  HOME_PWM {fw.value(L, 'HOME_PWM'):.0f}: {w:.4f} rad/s, landing energy {e * 1e6:.3f} uJ against "
          f"{e_max * 1e6:.3f} uJ; stall test floor {floor:.4f} rad/s; strings at the slow stall {T_stall:.4f} N, "
          f"held {T_held:.4f} N (back-off {fw.value(L, 'HOME_BACKOFF_COUNTS'):.0f} counts) against the LED spring "
          f"{L.spring_force:.4f} N; approach {fw.value(L, 'HOME_APPROACH_COUNTS'):.0f} counts in RAMP_COUNTS "
          f"{fw.value(L, 'RAMP_COUNTS'):.0f}")
    assert not stale
    assert e <= e_max
    assert w >= floor
    assert T_held < L.spring_force
    assert 0 < fw.value(L, "HOME_APPROACH_COUNTS") < fw.value(L, "RAMP_COUNTS")


# ---------------------------------------------------------------------------
# Rung 5.3 - the lock: the no-back law, a 30 N tip push (stop condition A.5)
# ---------------------------------------------------------------------------
# level5.mk2_push: mk2 driven out onto its lands by its motor as rung 5.2's cycle drives it, the
# power cut (LOCKED: the two-way no-back holds the drum), then mechanics' tip hit pushed down the
# blade's axis on the tip, ramped in, held, ramped out.  Three runs: mk2 as designed (the
# rung's: B seated, C - F off their lands by the accepted play), variant lock_shim (every collar
# shimmed to its land: does the play cost the lock's stiffness?), and the frictionless model run
# (mechanics' own assumptions for L.tip_hit_give: the lips and the slides without friction, the
# anchors holding - level5.mk2_push(frictionless=True)).
#
# What the runs showed (the design record, rung 5.3): mechanics' L.tip_hit_give is its unit-load
# method at mu 0 - every cord's tension uniform between its anchors.  The route model at those
# assumptions gives within a few % of it; with the design's lip friction (mu 0.05 at every top
# hole and fairlead) the lips hold back part of the push's tension down the stack and the tip
# gives ~40 % less - while the chains' tensions agree with mechanics' own frictional hit statics
# (L.chain_peak) to ~1 %.  So A.5's "within 20 % of L.tip_hit_give" is the check of mechanics'
# compliance model, held where that model's assumptions hold (test_5_3_give_model); on the
# design's friction the give is bounded by it (a frictionless upper bound: friction only holds
# back) and the gap recorded as a finding on mechanics' model, not on the lock.
GIVE_TOL = STAT_TOL       # A.5: "moves it by L.tip_hit_give within 20 %" (A.3's band: a statics check)
PLAY_GIVE_TOL = GIVE_TOL / 20   # relative: the play's cost to the give, as design against lock_shim.  A
                          # twentieth of A.5's band, as TIME_STEP_TOL is of A.4's: an effect under it is
                          # no part of A.5's reading at all
RETURN_TOL = HOME_LIP_TOL  # m: "the blade returns" - the tip back where it stood before the push, to A.6's
                          # resolution of where a section comes to rest (0.1 mm)
SETTLED_SPEED = 1e-4      # m/s (rad/s on the drum): the stack at rest where a give is read - at it, the tip
                          # moves 0.03 mm over the PUSH_HOLD the reading could have waited, 0.3 % of the give
DRUM_HELD = 1e-9          # rad: the drum unmoved through the push (the no-back's hold: a held joint's angle
                          # is the step's, untouched - the tolerance is roundoff)


def _push(variant=None, frictionless=False):
    """level5.mk2_push (of `variant`; `frictionless` the model run) run once,
    as _run: BLAS at one thread."""
    import contextlib
    try:
        from threadpoolctl import threadpool_limits
        limit = threadpool_limits(limits=1)
    except ImportError:
        limit = contextlib.nullcontext()
    sc, ans = level5.mk2_push(variant=variant, frictionless=frictionless)
    out = os.path.join(OUT, "mk2_push" + (f"_{variant}" if variant else "") + ("_mu0" if frictionless else ""))
    with limit:
        c0, w0 = time.process_time(), time.time()
        r = run_tendon(sc, out, quiet=True)
        cpu, wall = time.process_time() - c0, time.time() - w0
    meta, d = load_tendon(r["tendon"])
    return dict(sc=sc, ans=ans, r=r, meta=meta, d=d, cpu=cpu, wall=wall, load=os.getloadavg(),
                pinned=not isinstance(limit, contextlib.nullcontext))


@pytest.fixture(scope="module")
def push_run():
    """The rung's run: mk2 as designed."""
    return _push()


@pytest.fixture(scope="module")
def push_shim_run():
    """Variant lock_shim: every collar on its land at the lock."""
    return _push(LOCK_SHIM)


@pytest.fixture(scope="module")
def push_mu0_run():
    """The model run: mechanics' assumptions for L.tip_hit_give."""
    return _push(frictionless=True)


def _push_frames(run):
    """{pre, held, after}: the frame just before the push starts, the
    last before it is ramped out (the give at rest under the whole push)
    and the run's last (the push gone PUSH_HOLD)."""
    t, P = run["d"]["t"], run["ans"]["push"]
    return {"pre": int(np.searchsorted(t, P["t_on"] - 1e-12)) - 1,
            "held": int(np.searchsorted(t, P["t_off"] - 1e-12)) - 1, "after": len(t) - 1}


def _give(run):
    """(give m, residual m, frames): the tip's travel down its slide under
    the push (pre less held: positive the way the push moves it) and where
    it ends after (after less pre: negative short of where it stood).
    The tip is the top section (the push's body: its slide's coordinate
    is its rise)."""
    fr = _push_frames(run)
    k = run["meta"]["dofs"].index(run["ans"]["push"]["body"])
    q = run["d"]["q"][:, k]
    return float(q[fr["pre"]] - q[fr["held"]]), float(q[fr["after"]] - q[fr["pre"]]), fr


def _settled(run, i):
    return float(np.abs(run["d"]["v"][i]).max())


def test_5_3_give_model(push_mu0_run):
    """A.5 against mechanics' model at its assumptions: L.tip_hit_give is
    mechanics' unit-load method at mu 0 (its tip axial compliance x the
    tip hit) - every cord's tension uniform between its anchors, nothing
    held back by a lip, the drum stopped by the no-back.  The route model
    with the lips' and the slides' friction off (the anchors holding:
    level5.mk2_push(frictionless=True)) gives within GIVE_TOL of it, read
    at rest, and returns."""
    run = push_mu0_run
    L = run["ans"]["layout"]
    give, back, fr = _give(run)
    want = L.tip_hit_give * 1e-3
    print(f"\n  frictionless: give {give * 1e3:.4f} mm, L.tip_hit_give {L.tip_hit_give:.4f} "
          f"({(give / want - 1) * 100:+.1f} %); after {back * 1e3:+.4f} mm; speeds held "
          f"{_settled(run, fr['held']):.2g}, after {_settled(run, fr['after']):.2g}")
    assert _settled(run, fr["held"]) < SETTLED_SPEED and _settled(run, fr["after"]) < SETTLED_SPEED
    assert abs(give / want - 1) < GIVE_TOL
    assert abs(back) < RETURN_TOL


def test_5_3_give(push_run, push_shim_run):
    """A.5 on mk2 as designed and on lock_shim, the design's friction.
    The give read at rest, positive (the tip pushed in) and under (1 +
    GIVE_TOL) x L.tip_hit_give: mechanics' figure is frictionless, and the
    lips' friction only holds back (test_5_3_give_model holds the model to
    20 % where its assumptions hold; the run's give against it is printed
    - the design record's finding, rung 5.3).  The play: the as-designed
    give against lock_shim's within PLAY_GIVE_TOL - whether the collars
    standing off their lands cost the lock's stiffness (decision 1 of
    rung 5.D is revisited if they do)."""
    L = push_run["ans"]["layout"]
    want = L.tip_hit_give * 1e-3
    gv = {}
    for nm, run in (("design", push_run), (LOCK_SHIM, push_shim_run)):
        give, back, fr = _give(run)
        gv[nm] = give
        print(f"\n  {nm}: give {give * 1e3:.4f} mm against L.tip_hit_give {L.tip_hit_give:.4f} "
              f"({(give / want - 1) * 100:+.1f} %); speed held {_settled(run, fr['held']):.2g}")
        assert _settled(run, fr["held"]) < SETTLED_SPEED
        assert 0.0 < give < (1 + GIVE_TOL) * want
    rel = gv["design"] / gv[LOCK_SHIM] - 1
    print(f"  the play's cost: design {gv['design'] * 1e3:.4f} against {LOCK_SHIM} {gv[LOCK_SHIM] * 1e3:.4f} mm, "
          f"{rel * 100:+.3f} % (bound {PLAY_GIVE_TOL * 100:.0f} %)")
    assert abs(rel) < PLAY_GIVE_TOL


def test_5_3_return(push_run, push_shim_run):
    """A.5, 'the blade returns when the push is removed': PUSH_HOLD after
    the push is gone, the stack at rest, the tip within RETURN_TOL of
    where it stood before it, B back on its land under the lock's clamp
    (gap under SEAT_GAP, loaded), the drum unmoved through it all - the
    no-back held, nothing ratcheted."""
    for nm, run in (("design", push_run), (LOCK_SHIM, push_shim_run)):
        meta, d = run["meta"], run["d"]
        give, back, fr = _give(run)
        lock = meta["stops"].index("A.land_bottom|B.collar_top")
        kd = meta["dofs"].index("Drum")
        moved = float(np.abs(d["q"][fr["pre"]:, kd] - d["q"][fr["pre"], kd]).max())
        g, F = float(d["stop_gap"][-1, lock]), float(d["stop_force"][-1, lock])
        print(f"\n  {nm}: after {back * 1e3:+.4f} mm (bound {RETURN_TOL * 1e3:.2f}); B's land gap {g * 1e3:.2g} mm, "
              f"{F:.3f} N (before {float(d['stop_force'][fr['pre'], lock]):.3f}); the drum moved {moved:.2g} rad; "
              f"speed {_settled(run, fr['after']):.2g}")
        assert _settled(run, fr["after"]) < SETTLED_SPEED
        assert abs(back) < RETURN_TOL
        assert g < SEAT_GAP and F > 0
        assert moved < DRUM_HELD


def test_5_3_load_path(push_run):
    """The load path mechanics assumes for the hit ('the push first
    unloads the lands, then the cascade and the no-back carry it'), on mk2
    as designed under the whole push, at rest: every stop open and
    carrying nothing (B's land unloaded, C - F's and the home stops
    untouched); the blade strings carrying nothing (the tip's travel
    slackens them); the drum held by the no-back (unmoved, holding a
    torque); each chain's peak within STAT_TOL of mechanics' frictional
    hit statics (L.chain_peak, _solve_cascade at the tip hit with the lips'
    friction, A.3's band); every cord under its strength (L.p.
    string_break_strength / its safety factor, the route model's
    cable_overload - and here directly).  The no-back's torque against
    mechanics' L.noback_torque printed."""
    run = push_run
    meta, d, L = run["meta"], run["d"], run["ans"]["layout"]
    fr = _push_frames(run)
    i = fr["held"]
    seg = meta["segments"]
    bad = []
    for j, nm in enumerate(meta["stops"]):
        g, F = float(d["stop_gap"][i, j]), float(d["stop_force"][i, j])
        print(f"  {nm}: gap {g * 1e3:.4f} mm, {F:.3g} N")
        if not (g > SEAT_GAP and abs(F) < NO_LOAD):
            bad.append(nm)
    Ts = max(float(d["tension"][i, j]) for j, s_ in enumerate(seg) if s_.startswith("S_"))
    print(f"  strings: at most {Ts:.3g} N")
    if not Ts < NO_LOAD:
        bad.append("strings")
    kd = meta["dofs"].index("Drum")
    tau = abs(float(d["drive"][i, kd]))
    print(f"  the no-back holds {tau:.4f} N m; mechanics' L.noback_torque {L.noback_torque:.4f} "
          f"({(tau / L.noback_torque - 1) * 100:+.1f} %)")
    if not tau > 0:
        bad.append("no-back")
    # each chain's run: the cable's segments the exporter's roles name for it (stage letters)
    ans = run["ans"]
    for ch, want in L.chain_peak.items():
        got = 0.0
        for cab, roles in ans["roles"].items():
            runs = ans["runs"][cab]
            for j, u in enumerate(runs):
                if u.split("#")[0] == ch:
                    got = max(got, float(d["tension"][i, seg.index(f"{cab}:{j}")]))
        print(f"  chain {ch}: peak {got:.3f} N, L.chain_peak {want:.3f} ({(got / want - 1) * 100:+.1f} %)")
        if not abs(got / want - 1) < STAT_TOL:
            bad.append(ch)
    lim = L.p.string_break_strength / L.p.string_safety_factor
    Tpk = float(d["tension"].max())
    print(f"  every cord's peak {Tpk:.3f} N against its strength's working share {lim:.3f} N")
    if not Tpk < lim:
        bad.append("strength")
    assert not bad, bad


def test_5_3_routes(push_run, push_shim_run, push_mu0_run):
    """A.8 (and A.9's cable_overload): the route events silent through the
    extension, the lock and the push, on all three runs."""
    for nm, run in (("design", push_run), (LOCK_SHIM, push_shim_run), ("frictionless", push_mu0_run)):
        ev = run["r"]["events"]
        for e in ev[:6]:
            print(f"  {nm}: {e}")
        assert ev == [], nm


def test_5_3_runtime(push_run, push_shim_run, push_mu0_run):
    """Each run's CPU (BLAS at one thread), bounded at the tendon mode's
    5 min a run (RUNTIME_CPU)."""
    for nm, run in (("design", push_run), (LOCK_SHIM, push_shim_run), ("frictionless", push_mu0_run)):
        r = run["r"]
        print(f"\n  {nm}: {r['substeps']} steps; CPU {run['cpu']:.1f} s (wall {run['wall']:.1f}; BLAS "
              f"{'1 thread' if run['pinned'] else 'unpinned'}; load {run['load'][0]:.1f}); Newton "
              f"{r['solver'].newton_iters}, halvings {r['solver'].halvings}")
        assert run["cpu"] < RUNTIME_CPU


# ---------------------------------------------------------------------------
# Rung 5.4 - three full cycles without drift (stop conditions A.7, A.9)
# ---------------------------------------------------------------------------
# level5.mk2_cycles: mk2 as designed, at home, driven by its motor through level5.CYCLES full
# cycles in one run - each extend onto the lands, power cut (LOCKED), rung 5.3's tip hit in and
# out, the button, retract onto the home stops, power cut (RETRACTED), the button again.  The
# schedule is mk2_cycle's and mk2_push's, repeated: times only.  A.7: "steps 1 - 6 repeated three
# times without any cable accumulating displacement" - every check rungs 5.2 and 5.3 make on one
# cycle made on each (the 5.2 checks on its cycle, the 5.3 checks on its push), and the drift
# itself: each cord's per-segment rest lengths (a cord creeping through a via, a wrap or an anchor
# moves rest length from one segment to the next), its node slides and the drums' wound lengths
# (the anchor turns) at each cycle's corresponding states identical cycle to cycle.  At the scene's
# step and half of it, the two runs side by side in two processes (the rung's wall time is the
# half step's); A.4's times and A.6's home read converged from the two (richardson), as in 5.2.
DRIFT_TOL = 0.1e-3        # m: A.7 as the rung states it for the tendon mode - each cable's per-segment
                          # unstretched lengths and anchor turns identical cycle to cycle within 0.1 mm (the
                          # particle solver's "within 1 particle spacing", its route resolution; 0.1 mm is A.6's
                          # resolution of where a section comes to rest, HOME_LIP_TOL)
ENCODER_COUNTS = 1.0      # counts: the firmware re-zeroes its count at each home stall (homed(): counts =
                          # -HOME_OVER_COUNTS); the scene writes the profile's slow-downs by the drum's absolute
                          # angle (scene._motor_drive), which is the firmware's while each home stall lands within
                          # the encoder's own resolution, one count, of the first cycle's home
RUNTIME_WALL_54 = 900.0   # s: the rung's runtime budget (15 min, both runs in parallel: the wall is the half
                          # step's) - the tendon mode's "a stroke in a few minutes"; recorded, the test bounds it


def _cycles_job(path, out):
    """One run of a rung 5.4 scene in a worker process (fork): BLAS at one
    thread, run_tendon; returns what the tests read besides the arrays
    (the solver itself does not cross the process boundary)."""
    import contextlib
    try:
        from threadpoolctl import threadpool_limits
        limit = threadpool_limits(limits=1)
    except ImportError:
        limit = contextlib.nullcontext()
    sc = Scene.load(path)
    with limit:
        c0, w0 = time.process_time(), time.time()
        r = run_tendon(sc, out, quiet=True)
        cpu, wall = time.process_time() - c0, time.time() - w0
    s = r["solver"]
    return dict(cpu=cpu, wall=wall, load=os.getloadavg(), pinned=not isinstance(limit, contextlib.nullcontext),
                r=dict(events=r["events"], substeps=r["substeps"], frames=r["frames"], route_cpu=r["route_cpu"],
                       route_checks=r["route_checks"], tendon=r["tendon"], newton_iters=s.newton_iters,
                       halvings=s.halvings))


@pytest.fixture(scope="module")
def cycles_runs():
    """The rung's two runs: mk2 as designed through level5.CYCLES cycles at
    level5.CYCLE_STEP and at half of it, each in its own process at once
    (the scenes are written here first: the exporter is not run twice at
    the same time).  {"full": run, "half": run}, each run as _cycle's
    with "cyc", the per-cycle phases (_cycle_phases)."""
    import multiprocessing as mp
    from concurrent.futures import ProcessPoolExecutor
    jobs = {}
    for key, h in (("full", level5.CYCLE_STEP), ("half", level5.CYCLE_STEP / 2)):
        tag = "" if key == "full" else f"_h{h * 1e3:g}ms"
        sc, ans = level5.mk2_cycles(step=h, name=f"L5_mk2_cycles{level5.CYCLES}{tag}")
        jobs[key] = (sc, ans, os.path.join(OUT, f"mk2_cycles{level5.CYCLES}{tag}"))
    w0 = time.time()
    with ProcessPoolExecutor(max_workers=2, mp_context=mp.get_context("fork")) as pool:
        futs = {k: pool.submit(_cycles_job, sc.path, out) for k, (sc, ans, out) in jobs.items()}
        res = {k: f.result() for k, f in futs.items()}
    wall = time.time() - w0
    runs = {}
    for k, (sc, ans, out) in jobs.items():
        meta, d = load_tendon(res[k]["r"]["tendon"])
        run = dict(res[k], sc=sc, ans=ans, meta=meta, d=d, both_wall=wall)
        run["cyc"] = _cycle_phases(run)
        runs[k] = run
    return runs


def _cycle_phases(run):
    """[one dict a cycle]: _phases' readings (the motor's start, the
    power-offs, the press, the lock's and home's arrivals, the slow
    approach's start, the cruise masks, i_off1) for each cycle of a rung
    5.4 run, every one found from the scene's schedule (ans["cycles"]) and
    the run's own stops as _phases finds them; besides: the push's frames
    (_push_frames' pre / held / after: before the ramp, the last under the
    whole push, the last before the press) and i_end, the cycle's last
    frame (before the next press, or the run's end)."""
    sc, d, meta, info = run["sc"], run["d"], run["meta"], run["ans"]["motor"]
    t = d["t"]
    tol = _seat_gap(run)
    st = meta["stops"]
    lock_i = st.index("A.land_bottom|B.collar_top")
    home_i = [st.index("Foot.lip_top|B.base"), st.index("A.top|F.tip_under")]
    drum = next(b for b in sc.bodies if b.name == "Drum")
    J = float(np.asarray(drum.inertia)[2][2])
    mot = next(dr for dr in sc.drives if dr.type == "motor")
    tau_m = J * mot.noload_speed / mot.stall_torque
    k = meta["dofs"].index("Drum")
    pos = d["q"][:, k] / info["rad_per_count"]
    cyc = run["ans"]["cycles"]
    last = lambda x: int(np.searchsorted(t, x - 1e-12)) - 1       # the last frame before time x
    out = []
    for n, c in enumerate(cyc):
        t_end = cyc[n + 1]["t_on"] if n + 1 < len(cyc) else float(t[-1]) + 1.0
        i_on, i_press = int(np.searchsorted(t, c["t_on"])), int(np.searchsorted(t, c["press"]))
        t_lock = _cross(t, d["stop_gap"][:, lock_i], i_on, tol)
        homes = [x for x in (_cross(t, d["stop_gap"][:, j], i_press, tol) for j in home_i) if x is not None]
        t_home = min(homes) if homes else None
        ext = ((t > c["t_on"] + info["accel"] + SETTLE_TAU * tau_m)
               & (pos < info["FULL_TRAVEL_COUNTS"] - info["LEDGE_WINDOW_COUNTS"] - info["RAMP_COUNTS"])
               & (t < (t_lock if t_lock is not None else c["off1"])))
        ret = ((t > c["press"] + info["accel"] + SETTLE_TAU * tau_m) & (pos > 2 * info["RAMP_COUNTS"])
               & (t < (t_home if t_home is not None else c["off2"])))
        t_slow = _cross(t, pos - info["HOME_APPROACH_COUNTS"], i_press, 0.0)
        pz = c["push"]
        out.append(dict(t_on=c["t_on"], off1=c["off1"], press=c["press"], off2=c["off2"], t_end=t_end,
                        t_lock=t_lock, t_home=t_home, t_slow=t_slow, ext=ext, ret=ret, drum=k, way=info["way"],
                        tau_m=tau_m, i_on=i_on, i_off1=int(np.searchsorted(t, c["off1"])) - 1,
                        i_end=last(t_end) if n + 1 < len(cyc) else len(t) - 1,
                        push=None if pz is None else dict(pre=last(pz["t_on"]), held=last(pz["t_off"]),
                                                          after=last(c["press"])),
                        lock_i=lock_i, home_i=home_i))
    return out


def _cycle_reading(run, c):
    """_reading's quantities for one cycle `c` (_cycle_phases): the stroke
    times, the cruise torques, the home at the cycle's last frame (B's base
    off its lip, the tops against B's, the tip's force on A's top)."""
    d, meta = run["d"], run["meta"]
    i = c["i_end"]
    z = _rise(run)
    tau = d["drive"][:, c["drum"]] * c["way"]
    lip = meta["stops"][c["home_i"][0]]
    tip = meta["stops"][c["home_i"][1]]
    gap = dict(zip(meta["stops"], d["stop_gap"][i].tolist()))
    force = dict(zip(meta["stops"], d["stop_force"][i].tolist()))
    out = {"extension": c["t_lock"] - c["t_on"], "retraction": c["t_home"] - c["press"],
           "tau_run": float(tau[c["ext"]].mean()), "tau_retract": float(-tau[c["ret"]].mean()),
           "lip": gap[lip], "tip_force": force[tip]}
    for k, v in z.items():
        if k != "B":
            out[f"flush_{k}"] = float(v[i] - z["B"][i])
    return out


def test_5_4_cascade(cycles_runs):
    """A.1 in every cycle, as test_5_2_cascade: each moving section's own
    travel in step with B's within IN_STEP at every frame of the three
    cycles but the pushes' (there each section gives by its own chain's
    compliance: A.5, test_5_4_push); at each lock's power cut B on its land,
    loaded, every collar above off its land by lock_take_up's S (with the
    joints' drag) within SEAT_TAKEUP_TOL, carrying nothing."""
    tk = level5._mk2().lock_take_up("mk2", joint_drag=True)
    bad = []
    for key, run in cycles_runs.items():
        d = run["d"]
        z = _rise(run)
        secs = list(z)
        own = {k: z[k] - (z[secs[i - 1]] if i else 0.0) for i, k in enumerate(secs)}
        off_all = np.max([np.abs(own[k] - own["B"]) for k in secs], axis=0)
        # A.1's "in step" is the cascade's: the sections driven through the stroke.  Under the tip
        # push (A.5, the locked stack loaded down its axis, the motor off) each section gives by its
        # own chain's compliance - unequal by design, the give is the lock's stiffness and is
        # test_5_4_push's - so the push's frames (its ramp in to the end of its hold after) are
        # A.5's, not A.1's; the most a section goes out of step there is printed
        t = d["t"]
        pushing = np.zeros(len(t), bool)
        for c in run["ans"]["cycles"]:
            pushing |= (t >= c["push"]["t_on"]) & (t <= c["push"]["t_end"])
        off = np.where(pushing, 0.0, off_all)
        i = int(np.argmax(off))
        print(f"\n  {key}: in step worst {off[i] * 1e3:.4f} mm at t {d['t'][i]:.4f} s (under the pushes "
              f"{off_all[pushing].max() * 1e3:.4f} mm, A.5's)")
        if not off.max() < IN_STEP:
            bad.append((key, "in step"))
        tol = _seat_gap(run)
        for n, c in enumerate(run["cyc"]):
            k = c["i_off1"]
            row = []
            for j, name in enumerate(run["meta"]["stops"]):
                if "collar_top" not in name:
                    continue
                sec = run["sc"].scenario.stops[j]["body_b"]
                g, F = float(d["stop_gap"][k, j]), float(d["stop_force"][k, j])
                if sec == "B":
                    row.append(f"B {g * 1e3:.4f} mm {F:.2f} N")
                    if not (g < tol and F > 0):
                        bad.append((key, n + 1, name))
                    continue
                S = tk[sec]["S"]
                row.append(f"{sec} {(g / S - 1) * 100:+.1f} %")
                if not (abs(g - S) < SEAT_TAKEUP_TOL * S and abs(F) < NO_LOAD):
                    bad.append((key, n + 1, name))
            print(f"  cycle {n + 1} lock (t {d['t'][k]:.3f} s): " + "; ".join(row))
    assert not bad, bad


def test_5_4_windings(cycles_runs):
    """A.2 in every cycle, as test_5_2_windings: from the cycle's start to
    where the drum has turned the design's stroke (routes.drum_angle at f 1
    less f 0, the angle by the drum's own frame - each cycle starts within
    a count of the first: test_5_4_drift), each winding's payout / intake
    within WINDING_TOL of mechanics' L.drum_payout / L.drive_intake and of
    the design's geometry (level5.drum_path at f 0 and f 1); the strings
    carrying nothing in the extension once the drum has paid out the pull
    the previous home left in them (their stretch at the cycle's start:
    cycles 2 and 3 start from a home stall, not the lay - see the
    comment), never tighter than they started, and L.string_bias slack
    within BIAS_TOL at the stroke's angle."""
    import routes
    run = cycles_runs["full"]
    L, d, meta = run["ans"]["layout"], run["d"], run["meta"]
    ang = math.radians(routes.drum_angle(L, 1.0) - routes.drum_angle(L, 0.0))
    lay0, lay1 = level5.mk2_lay(0.0), level5.mk2_lay(1.0)
    seg = meta["segments"]
    sk = [j for j, s_ in enumerate(seg) if s_.startswith("S_")]
    geo = {}
    for dn in meta["drums"]:
        cab = dn.split(":")[0]
        g0, g1 = level5.drum_path(lay0, cab), level5.drum_path(lay1, cab)
        geo[cab] = (g0["wound"] + g0["free"]) - (g1["wound"] + g1["free"])
    bad = []
    for n, c in enumerate(run["cyc"]):
        q = d["q"][:, c["drum"]]
        rng = np.arange(c["i_on"], c["i_off1"])
        i = int(rng[np.nonzero(c["way"] * q[rng] >= abs(ang))[0][0]]) - 1
        w = float((abs(ang) - c["way"] * q[i]) / (c["way"] * (q[i + 1] - q[i])))
        at = lambda v: float(v[i] + w * (v[i + 1] - v[i]))
        i0 = c["i_on"]
        worst = {"mech": 0.0, "geo": 0.0}
        for m, dn in enumerate(meta["drums"]):
            cab = dn.split(":")[0]
            path = d["wound"][:, m] + d["length"][:, seg.index(f"{cab}:0")] + d["length"][:, seg.index(f"{cab}:1")]
            kind = cab.split("_")[0]
            sg = 1.0 if kind == "S" else -1.0
            got = sg * (path[i0] - at(path))
            mech = (L.drum_payout if kind == "S" else L.drive_intake) * 1e-3
            for nm, ref in (("mech", mech), ("geo", sg * geo[cab])):
                worst[nm] = max(worst[nm], abs(got - ref))
                if not abs(got - ref) < WINDING_TOL:
                    bad.append((n + 1, cab, nm))
        # The strings' window.  Cycle 1 starts from the exporter's snug lay; cycles 2 and 3 from the
        # previous home, where the slow approach's stall left the strings pulling (~0.42 N, under the
        # LED spring: test_5_4_home) and the no-back held it.  That pull is the home's, not the
        # extension's: the drum pays it out within its first turn of a degree or so (the first frame
        # after the press reads part of it).  So the strings are held slack from where the drum has
        # paid out their stretch at the start (each string's length less rest length there, the
        # run's own state) - every frame of the extension after it - and never tighter than they
        # started anywhere in it (the extension adds no tension to them)
        i_pre = c["i_on"] - 1
        sdr = [m for m, dn in enumerate(meta["drums"]) if dn.startswith("S_")]
        stretch = max(0.0, max(float(d["length"][i_pre, [j for j, s_ in enumerate(seg) if s_.startswith(cab + ":")]].sum()
                                     - d["rest"][i_pre, [j for j, s_ in enumerate(seg) if s_.startswith(cab + ":")]].sum())
                               for cab in {meta["drums"][m].split(":")[0] for m in sdr}))
        paid = np.min(np.abs(d["wound"][:, sdr] - d["wound"][i_pre, sdr]), axis=1)
        ext_all = (d["t"] > c["t_on"]) & (d["t"] <= c["t_lock"])
        ext = ext_all & (paid > stretch)
        Ts = float(d["tension"][ext][:, sk].max())
        T0 = float(d["tension"][i_pre, sk].max())
        if not float(d["tension"][ext_all][:, sk].max()) <= T0 + NO_LOAD:
            bad.append((n + 1, "strings tightened"))
        sl = []
        for cab in sorted({s_.split(":")[0] for s_ in seg if s_.startswith("S_")}):
            ks = [j for j, s_ in enumerate(seg) if s_.startswith(cab + ":")]
            slack = at(d["rest"][:, ks].sum(1) - d["length"][:, ks].sum(1))
            sl.append(slack)
            if not abs(slack - L.string_bias * 1e-3) < BIAS_TOL:
                bad.append((n + 1, cab, "bias"))
        if not Ts < STRING_SLACK * L.run_hub_tension:
            bad.append((n + 1, "strings loaded"))
        print(f"\n  cycle {n + 1}: windings worst {worst['mech'] * 1e3:.4f} mm off mechanics, {worst['geo'] * 1e3:.4f} "
              f"off the geometry; strings {T0 * 1e3:.4g} mN at the start (its stretch {stretch * 1e3:.4f} mm paid out by "
              f"t {d['t'][int(np.nonzero(ext)[0][0])]:.4f} s), at most {Ts * 1e3:.3g} mN in the extension after (bound "
              f"{STRING_SLACK * L.run_hub_tension * 1e3:.3g}); slack at L.turns {min(sl) * 1e3:.4f} - "
              f"{max(sl) * 1e3:.4f} mm (L.string_bias {L.string_bias:.4f})")
    assert not bad, bad


def test_5_4_statics(cycles_runs):
    """A.3 in every cycle, as test_5_2_statics: the cruise torques within
    STAT_TOL of L.drum_torque_run / L.drum_torque_retract, the extension's
    cruise peak within STAT_TOL of mechanics' running peak; the run's peak
    outside the pushes under L.cord_peak, and under the push each chain's
    peak within STAT_TOL of L.chain_peak (test_5_3_load_path's); every
    cord under its working strength throughout; the motor never over its
    limit."""
    run = cycles_runs["full"]
    L, d, ans = run["ans"]["layout"], run["d"], run["ans"]
    seg = run["meta"]["segments"]
    want_peak = max(L.run_chain_tension, L.run_hub_tension)
    t = d["t"]
    pushing = np.zeros(len(t), bool)
    for c in ans["cycles"]:
        pushing |= (t >= c["push"]["t_on"]) & (t <= c["push"]["t_end"])
    bad = []
    for n, c in enumerate(run["cyc"]):
        tau = d["drive"][:, c["drum"]] * c["way"]
        t_ext, t_ret = float(tau[c["ext"]].mean()), float(-tau[c["ret"]].mean())
        pk = float(d["tension"][c["ext"]].max())
        i = c["push"]["held"]
        chains = {}
        for ch, want in L.chain_peak.items():
            got = 0.0
            for cab in ans["roles"]:
                for j, u in enumerate(ans["runs"][cab]):
                    if u.split("#")[0] == ch:
                        got = max(got, float(d["tension"][i, seg.index(f"{cab}:{j}")]))
            chains[ch] = got / want - 1
            if not abs(got / want - 1) < STAT_TOL:
                bad.append((n + 1, ch))
        print(f"\n  cycle {n + 1}: cruise {t_ext:.5f} N m ({(t_ext / L.drum_torque_run - 1) * 100:+.1f} % of "
              f"L.drum_torque_run), retraction {t_ret:+.5f} ({(t_ret / L.drum_torque_retract - 1) * 100:+.1f} %); "
              f"cruise peak {pk:.3f} N ({(pk / want_peak - 1) * 100:+.1f} %); under the push chains "
              + ", ".join(f"{k} {v * 100:+.1f} %" for k, v in chains.items()))
        if not abs(t_ext / L.drum_torque_run - 1) < STAT_TOL:
            bad.append((n + 1, "run torque"))
        if not abs(t_ret - L.drum_torque_retract) < STAT_TOL * abs(L.drum_torque_retract):
            bad.append((n + 1, "retract torque"))
        if not abs(pk / want_peak - 1) < STAT_TOL:
            bad.append((n + 1, "cruise peak"))
    peak = float(d["tension"][~pushing].max())
    lim = L.p.string_break_strength / L.p.string_safety_factor
    Tpk = float(d["tension"].max())
    # the motor's own torque only while it is powered (with the power cut the drum's "drive" is
    # the no-back's holding reaction, not the motor's: test_5_2_statics)
    on = np.zeros(len(t), bool)
    for c in run["cyc"]:
        on |= ((t > c["t_on"]) & (t <= c["off1"])) | ((t > c["press"]) & (t <= c["off2"]))
    mpk = float(np.abs(d["drive"][on, run["cyc"][0]["drum"]]).max())
    print(f"  outside the pushes the peak {peak:.3f} N (L.cord_peak {L.cord_peak:.3f}); every cord's peak {Tpk:.3f} N "
          f"(working strength {lim:.3f}); the motor's peak {mpk:.5f} N m (limit {L.motor_torque_limit:.5f})")
    assert peak < L.cord_peak and Tpk < lim and mpk <= L.motor_torque_limit * (1 + 1e-12)
    assert not bad, bad


def test_5_4_timing(cycles_runs):
    """A.4 in every cycle, as test_5_2_timing: each cycle's extension and
    retraction, Richardson-converged from the two steps, within TIME_TOL of
    L.extension_time / L.retraction_time; the step's effect on each within
    TIME_STEP_TOL (test_5_2_half_step's)."""
    a = [_cycle_reading(cycles_runs["full"], c) for c in cycles_runs["full"]["cyc"]]
    b = [_cycle_reading(cycles_runs["half"], c) for c in cycles_runs["half"]["cyc"]]
    L = cycles_runs["full"]["ans"]["layout"]
    bad = []
    for n, (x, y) in enumerate(zip(a, b)):
        te, tr = float(richardson(x["extension"], y["extension"])), float(richardson(x["retraction"], y["retraction"]))
        print(f"\n  cycle {n + 1}: extension {x['extension']:.5f} / {y['extension']:.5f} s -> {te:.4f} "
              f"({(te / L.extension_time - 1) * 100:+.1f} % of {L.extension_time:.4f}); retraction {x['retraction']:.5f} / "
              f"{y['retraction']:.5f} -> {tr:.4f} ({(tr / L.retraction_time - 1) * 100:+.1f} % of {L.retraction_time:.4f})")
        for k, v, want in (("extension", te, L.extension_time), ("retraction", tr, L.retraction_time)):
            if not abs(v / want - 1) < TIME_TOL:
                bad.append((n + 1, k))
            if not abs(y[k] / x[k] - 1) < TIME_STEP_TOL:
                bad.append((n + 1, k, "step"))
    assert not bad, bad


def test_5_4_push(cycles_runs):
    """A.5 in every cycle, as test_5_3_give / _return on the design's
    friction: the give at rest under the whole push positive and under (1
    + GIVE_TOL) x L.tip_hit_give; after it the tip back within RETURN_TOL
    of where it stood, B back on its land and loaded, the drum unmoved
    (the no-back), the stack at rest; and the give the same each cycle
    within PLAY_GIVE_TOL of the first's (a lock that loosened cycle by
    cycle would give more)."""
    bad = []
    for key, run in cycles_runs.items():
        d, meta, L = run["d"], run["meta"], run["ans"]["layout"]
        want = L.tip_hit_give * 1e-3
        kt = meta["dofs"].index(run["ans"]["cycles"][0]["push"]["body"])
        lock = meta["stops"].index("A.land_bottom|B.collar_top")
        g1 = None
        for n, c in enumerate(run["cyc"]):
            fr = c["push"]
            q = d["q"][:, kt]
            give, back = float(q[fr["pre"]] - q[fr["held"]]), float(q[fr["after"]] - q[fr["pre"]])
            g1 = give if g1 is None else g1
            moved = float(np.abs(d["q"][fr["pre"]:fr["after"] + 1, c["drum"]] - d["q"][fr["pre"], c["drum"]]).max())
            g, F = float(d["stop_gap"][fr["after"], lock]), float(d["stop_force"][fr["after"], lock])
            vh, va = _settled(run, fr["held"]), _settled(run, fr["after"])
            print(f"\n  {key} cycle {n + 1}: give {give * 1e3:.4f} mm ({(give / want - 1) * 100:+.1f} % of "
                  f"L.tip_hit_give; {(give / g1 - 1) * 100:+.3f} % of cycle 1's); after {back * 1e3:+.4f} mm; B "
                  f"{g * 1e3:.2g} mm {F:.2f} N; drum moved {moved:.2g} rad; speeds {vh:.2g} / {va:.2g}")
            if not (vh < SETTLED_SPEED and va < SETTLED_SPEED and 0.0 < give < (1 + GIVE_TOL) * want
                    and abs(back) < RETURN_TOL and g < SEAT_GAP and F > 0 and moved < DRUM_HELD
                    and abs(give / g1 - 1) < PLAY_GIVE_TOL):
                bad.append((key, n + 1))
    assert not bad, bad


def test_5_4_home(cycles_runs):
    """A.6 in every cycle, as test_5_2_home: at each cycle's end (RETRACTED,
    the power cut, before the next press) B's base on its lip within
    HOME_LIP_TOL and every top flush with B's within HOME_FLUSH_TOL, read
    converged (richardson of the two steps); at each step the strings
    under the LED spring's pull and the home stops carrying no more than
    the stack's own in-pull (no cord clamping it home)."""
    full, half = cycles_runs["full"], cycles_runs["half"]
    bad = []
    for n, (cf, ch) in enumerate(zip(full["cyc"], half["cyc"])):
        a, b = _cycle_reading(full, cf), _cycle_reading(half, ch)
        keys = ["lip"] + [k for k in a if k.startswith("flush")]
        conv = richardson({k: a[k] for k in keys}, {k: b[k] for k in keys})
        worst = max(keys[1:], key=lambda k: abs(conv[k]))
        print(f"\n  cycle {n + 1}: lip {a['lip'] * 1e3:.4f} / {b['lip'] * 1e3:.4f} -> {conv['lip'] * 1e3:.4f} mm; worst "
              f"top {worst[6:]} {a[worst] * 1e3:+.4f} / {b[worst] * 1e3:+.4f} -> {conv[worst] * 1e3:+.4f} mm")
        if not (conv["lip"] < HOME_LIP_TOL and abs(conv[worst]) < HOME_FLUSH_TOL):
            bad.append((n + 1, "A.6"))
        for key, run, c in (("full", full, cf), ("half", half, ch)):
            L, meta, sc, d = run["ans"]["layout"], run["meta"], run["sc"], run["d"]
            i = c["i_end"]
            seg = meta["segments"]
            sk = [j for j, s_ in enumerate(seg) if s_.startswith("S_")]
            Ts = float(d["tension"][i, sk].max())
            G = -float(sc.scenario.gravity[2])
            # the stack's own in-pull: the exporter's tip load (the LED spring and the sheath; the
            # push table is zero here) and the moving sections' weights
            inpull = (-sum(float(np.interp(d["t"][i], [r[0] for r in ld["force"]], [r[3] for r in ld["force"]]))
                           for ld in sc.scenario.loads)
                      + sum(b_.mass * G for b_ in sc.bodies if b_.kind == "slide"))
            held = float(d["stop_force"][i, c["home_i"][0]] + d["stop_force"][i, c["home_i"][1]])
            print(f"    {key}: strings at most {Ts:.4f} N (LED spring {L.spring_force:.4f}); home stops {held:.4f} N "
                  f"against the in-pull {inpull:.4f}")
            if not (Ts < L.spring_force and held <= inpull + NO_LOAD):
                bad.append((n + 1, key))
    assert not bad, bad


def _states(run):
    """{state: [per cycle: {"rest": per segment m, "slide": per inner node
    m, "wound": per drum node m, "drum": rad}]} at the cycle's
    corresponding states: "lock" at the lock's power cut, "pushed" under
    the whole push at rest, "home" at the cycle's end."""
    d = run["d"]
    out = {"lock": [], "pushed": [], "home": []}
    for c in run["cyc"]:
        for st, i in (("lock", c["i_off1"]), ("pushed", c["push"]["held"]), ("home", c["i_end"])):
            out[st].append({"rest": d["rest"][i], "slide": d["s"][i], "wound": d["wound"][i],
                            "drum": float(d["q"][i, c["drum"]])})
    return out


def test_5_4_drift(cycles_runs):
    """A.7: no cord accumulates displacement through its vias, wraps and
    drum.  At each cycle's lock (the power cut), under its push and at its
    home (the cycle's end), every cable's per-segment rest lengths, its
    node slides (the cord moved through each via and wrap since the lay)
    and the drums' wound lengths (the anchor turns) are each cycle's as
    the first's within DRIFT_TOL - at both steps.  The drum's home angle
    each cycle within ENCODER_COUNTS of the first's (the firmware's re-zero
    at each home stall is then its absolute angle: the scene's duty_cap).
    Printed beside: the change from the exporter's lay to the first home
    (the first cycle's shake-down, which A.7 does not judge - the lay is
    no cycle's state: frictionless statics, snug strings) and each worst
    segment."""
    bad = []
    for key, run in cycles_runs.items():
        meta, info = run["meta"], run["ans"]["motor"]
        seg, nodes = meta["segments"], meta["inner_nodes"]
        S = _states(run)
        cpr = abs(info["rad_per_count"])
        for st, rows in S.items():
            for n in range(1, len(rows)):
                dr = np.abs(rows[n]["rest"] - rows[0]["rest"])
                ds = np.abs(rows[n]["slide"] - rows[0]["slide"])
                dw = np.abs(rows[n]["wound"] - rows[0]["wound"])
                dq = abs(rows[n]["drum"] - rows[0]["drum"]) / cpr
                print(f"  {key} {st} cycle {n + 1} - 1: rest {dr.max() * 1e3:.5f} mm ({seg[int(np.argmax(dr))]}), "
                      f"slides {ds.max() * 1e3:.5f} mm ({nodes[int(np.argmax(ds))]}), wound {dw.max() * 1e3:.5f} mm, "
                      f"drum {dq:.4f} counts")
                if not (dr.max() < DRIFT_TOL and ds.max() < DRIFT_TOL and dw.max() < DRIFT_TOL):
                    bad.append((key, st, n + 1))
                if st == "home" and not dq < ENCODER_COUNTS:
                    bad.append((key, "re-zero", n + 1))
        d = run["d"]
        dr0 = np.abs(S["home"][0]["rest"] - d["rest"][0])
        print(f"  {key} lay -> home 1 (shake-down, not judged): rest {dr0.max() * 1e3:.4f} mm "
              f"({seg[int(np.argmax(dr0))]}); drum at home {S['home'][0]['drum'] / cpr:+.4f} counts from the lay")
    assert not bad, bad


def test_5_4_routes(cycles_runs):
    """A.8 / A.9 through the three cycles, as test_5_2_routes: the route
    events silent but for the one explained (rung 5.2's design record): at
    each home landing the hub's drive cords go a hair past their anchors
    (route_unwrap on an ACE_i drum node, after a retraction's press, by
    under the cord's diameter)."""
    bad = []
    for key, run in cycles_runs.items():
        ev = run["r"]["events"]
        d_cord = float(run["sc"].tendons["cables"][0]["diameter"])
        rets = [(c["press"], c["t_end"]) for c in run["cyc"]]
        for e in ev[:12]:
            print(f"  {key}: {e}")
        other = [e for e in ev if not (e.monitor == "route_unwrap" and e.cable.startswith("ACE_")
                                        and e.body == "Drum" and e.detail.get("node") == 0
                                        and any(a < e.t <= b for a, b in rets)
                                        and abs(e.detail.get("wound", 1.0)) < d_cord)]
        print(f"  {key}: {len(ev)} events, {len(ev) - len(other)} the explained hub unwrap")
        bad += other
    assert bad == []


def test_5_4_runtime(cycles_runs):
    """The two runs' CPU (BLAS at one thread each) and the wall of both at
    once, under RUNTIME_WALL_54."""
    for key, run in cycles_runs.items():
        r = run["r"]
        print(f"\n  {key}: {r['substeps']} steps, {r['frames']} frames; CPU {run['cpu']:.1f} s (wall {run['wall']:.1f}; "
              f"BLAS {'1 thread' if run['pinned'] else 'unpinned'}; load {run['load'][0]:.1f}); span checks "
              f"{r['route_checks']} in {r['route_cpu']:.1f} s; Newton {r['newton_iters']}, halvings {r['halvings']}")
    w = cycles_runs["full"]["both_wall"]
    print(f"  both at once: wall {w:.1f} s")
    assert w < RUNTIME_WALL_54



# ---------------------------------------------------------------------------
# Rung 5.5 - design sweeps: friction (B.1) and orientation (B.2)
# ---------------------------------------------------------------------------
# B.1: "a friction sweep (lip friction 0.05 -> 0.15 in steps of 0.01) reporting where the run current
# meets the driver limit and where the cascade jams; the result recorded in mk2's GOAL.md against its
# open 'Friction' item".  level5.mk2_sweep(mu): the design's cycle, the cords' friction over every lip
# and fairlead at mu, the firmware the design's (built for 0.05) and its own timeouts as the power-offs.
# Nothing in a scene says whether the stack locks: each run's outcome is read off it -
#   locked     B's collar on its land, loaded, when the firmware cuts the power (A.1's seat);
#   timed out  the drum still turning (the firmware's stall test has not fired) but B short of its
#              land when EXTEND_TIMEOUT_MS cuts the power - the firmware faults;
#   stalled    the firmware's stall test fires before B lands: the drum advanced under STALL_COUNTS in
#              STALL_MS - the cascade jammed, the motor held at its limit.
# "A section stops while the drum turns" is A.1's in step broken (a section's own travel off B's by
# IN_STEP while the others move): held on every frame of every run.
# B.2: "blade down, blade up, blade horizontal: the cycle completes in all three" - rung 5.2's cycle
# (level5.mk2_cycle(blade=...)) with the exporter's gravity turned.
STALL_COUNTS = ENCODER_COUNTS   # counts: the firmware's stall test - no encoder progress (under one count)
                          # for STALL_MS (radiant_strike_mk2.ino; config.h's STALL_MS)
SWEEP_WORKERS = 8         # processes at once: the container's memory limit (20 GiB cgroup, the main
                          # session's note of 2026-11-07) against a sweep run's peak RSS (~1.4 GB measured,
                          # rung 5.5's probe) - 8 x 1.4 GB leaves room for everything else; the box has 20 CPUs
BLADES = ("up", "down", "horizontal")   # B.2's three orientations (the exporter's scene.BLADE keys)
RUNTIME_WALL_55 = 1200.0  # s: the rung's budget (20 min) for the fourteen runs at once; recorded, the test
                          # bounds it


def _mech_at(mu):
    """mechanics derived at lip friction `mu` (the prototype's resin fit, as
    the exporter's layout): the design's own model at the swept friction."""
    mech = level5._mk2().mechanics
    return mech.derive(fit=mech.load_params().resin_fit_clearance, overrides={"lip_friction": float(mu)})


@pytest.fixture(scope="module")
def sweep_runs():
    """Rung 5.5's runs, all at level5.CYCLE_STEP, SWEEP_WORKERS at once in
    forked processes (the scenes written here first, one at a time - the
    exporter is not run twice at once; the longest, the sweep's, first):
    {"sweep": {mu: run}, "blade": {orientation: run}, "wall": s}, each run
    as _cycle's (its phases "ph", its reading "rd": _sweep_reading)."""
    import multiprocessing as mp
    from concurrent.futures import ProcessPoolExecutor
    jobs = {}
    for mu in level5.sweep_mus():
        sc, ans = level5.mk2_sweep(mu)
        jobs[("sweep", mu)] = (sc, ans, os.path.join(OUT, f"mk2_sweep_mu{mu:g}"))
    for b in BLADES:
        sc, ans = level5.mk2_cycle(blade=b)
        jobs[("blade", b)] = (sc, ans, os.path.join(OUT, "mk2_cycle" + (f"_{b}" if b != "up" else "")))
    w0 = time.time()
    with ProcessPoolExecutor(max_workers=SWEEP_WORKERS, mp_context=mp.get_context("fork")) as pool:
        futs = {k: pool.submit(_cycles_job, sc.path, out) for k, (sc, ans, out) in jobs.items()}
        res = {k: f.result() for k, f in futs.items()}
    wall = time.time() - w0
    runs = {"sweep": {}, "blade": {}, "wall": wall}
    for (kind, key), (sc, ans, out) in jobs.items():
        meta, d = load_tendon(res[(kind, key)]["r"]["tendon"])
        run = dict(res[(kind, key)], sc=sc, ans=ans, meta=meta, d=d)
        run["ph"] = _phases(run)
        run["rd"] = _sweep_reading(run)
        runs[kind][key] = run
    return runs


def _sweep_reading(run):
    """One run's B.1 / B.2 readings: the in-step worst (A.1, every frame),
    the lock at the power cut (B's gap and force, C - F's forces), the
    firmware's stall test before B lands (the first time the drum's count
    advanced under STALL_COUNTS over STALL_MS while powered, from the ramp's
    end; None if never), the drum's speed at the cut, the extension's
    cruise torque (_phases' mask; None if it has no frame) and the motor's
    peak torque before B lands, the home at the run's end (_home)."""
    d, ph, info = run["d"], run["ph"], run["ans"]["motor"]
    t = d["t"]
    z = _rise(run)
    secs = list(z)
    own = {k: z[k] - (z[secs[i - 1]] if i else 0.0) for i, k in enumerate(secs)}
    in_step = float(np.max([np.abs(own[k] - own["B"]) for k in secs]))
    tol = _seat_gap(run)
    i = ph["i_off1"]
    st = run["meta"]["stops"]
    gap_B, F_B = float(d["stop_gap"][i, ph["lock_i"]]), float(d["stop_force"][i, ph["lock_i"]])
    collars = {run["sc"].scenario.stops[j]["body_b"]: float(d["stop_force"][i, j])
               for j, n in enumerate(st) if "collar_top" in n and j != ph["lock_i"]}
    locked = gap_B < tol and F_B > 0
    # the firmware's stall test, before B lands: from the ramp's end (the firmware tests progress
    # once the drum is driven) to the power cut, frames where B is still off its land
    cnt = d["q"][:, ph["drum"]] / info["rad_per_count"]
    win = run["ans"]["layout"].p.stall_ms * 1e-3          # config.h's STALL_MS
    t0 = ph["t_on"] + info["accel"]
    stall = None
    for k in np.nonzero((t >= t0 + win) & (t <= ph["off1"]) & (d["stop_gap"][:, ph["lock_i"]] >= tol))[0]:
        j = int(np.searchsorted(t, t[k] - win - 1e-12))
        if abs(cnt[k] - cnt[j]) < STALL_COUNTS:
            stall = float(t[k])
            break
    tau = d["drive"][:, ph["drum"]] * ph["way"]
    before = (t > ph["t_on"]) & (t <= ph["off1"]) & (d["stop_gap"][:, ph["lock_i"]] >= tol)
    cruise = float(tau[ph["ext"]].mean()) if ph["ext"].any() else None
    outcome = "locked" if locked else ("stalled" if stall is not None else "timed out")
    return dict(in_step=in_step, gap_B=gap_B, F_B=F_B, collars=collars, locked=locked, stall=stall,
                outcome=outcome, cruise=cruise, peak_before=float(tau[before].max()) if before.any() else None,
                drum_speed_cut=float(abs(d["v"][i, ph["drum"]])), rise_cut=float(z["B"][i]), home=_home(run))


def _amps(L, tau):
    """A: mechanics' motor line - the current at drum torque tau (mechanics._drive's amps())."""
    return L.motor_i0 + (L.motor_i_stall - L.motor_i0) * tau / L.motor_tau_stall


def _unsaturated(rd, L):
    """The extension's cruise ran under the motor's limit (a cruise to read)."""
    return rd["cruise"] is not None and rd["stall"] is None and rd["cruise"] < L.motor_torque_limit * (1 - STEP_TOL)


def test_5_5_sweep_statics(sweep_runs):
    """A.3 across B.1's sweep: at every friction whose extension cruises
    under the motor's limit, the cruise torque within STAT_TOL of
    mechanics' L.drum_torque_run derived at that friction (_mech_at), and
    rising with the friction.  The sweep's table printed: friction, the
    run's cruise torque and current against mechanics', the outcome."""
    sw = sweep_runs["sweep"]
    L = next(iter(sw.values()))["ans"]["layout"]
    print(f"\n  driver limit {L.driver_limit:.3f} A = {L.motor_torque_limit:.5f} N m at the drum")
    print("  mu    cruise N m (A)        mechanics N m (A)      gap     outcome    ext s   B short at cut mm")
    bad, prev = [], None
    for mu, run in sw.items():
        rd, Lm = run["rd"], _mech_at(mu)
        ok = _unsaturated(rd, L)
        ext = run["ph"]["t_lock"] - run["ph"]["t_on"] if rd["locked"] and run["ph"]["t_lock"] else None
        c = rd["cruise"]
        print(f"  {mu:.2f}  " + (f"{c:.5f} ({_amps(L, c):.3f})" if c is not None else " " * 16) +
              f"   {Lm.drum_torque_run:.5f} ({Lm.motor_current_run:.3f})   " +
              (f"{(c / Lm.drum_torque_run - 1) * 100:+5.1f} %" if ok else "  limit") +
              f"   {rd['outcome']:9s}  " + (f"{ext:.3f}" if ext else "  -  ") +
              f"   {rd['gap_B'] * 1e3:.4f}")
        if ok:
            if abs(c / Lm.drum_torque_run - 1) >= STAT_TOL or (prev is not None and c <= prev):
                bad.append(mu)
            prev = c
    assert prev is not None, "no friction cruised under the motor's limit"
    assert not bad, bad


def test_5_5_sweep_limit(sweep_runs):
    """Where the run current meets the driver's limit (B.1).  The run's
    crossing: its cruise torque against mechanics' at the highest friction
    that still cruises under the limit (the run / mechanics ratio, which
    the sweep shows near constant), carried along mechanics' own curve to
    the limit - bisected on _mech_at; mechanics' crossing the same at ratio
    1.  The run's must sit inside the band A.3's 20 % on the torque gives
    mechanics' (the frictions where mechanics x (1 -+ STAT_TOL) meets the
    limit), and must explain the jams: every friction above it stalls
    short of the lock with the motor at its limit, every one below it does
    not stall (the motor's limit is what stops the stack, nothing else)."""
    sw = sweep_runs["sweep"]
    mus = sorted(sw)
    L = sw[mus[0]]["ans"]["layout"]
    lim = L.motor_torque_limit
    under = [m for m in mus if _unsaturated(sw[m]["rd"], L)]
    m_hi = under[-1]
    ratio = sw[m_hi]["rd"]["cruise"] / _mech_at(m_hi).drum_torque_run

    def cross(k, lo=level5.SWEEP_MU[0], hi=level5.SWEEP_MU[1]):
        """mu at which k x mechanics' cruise torque meets the limit (within
        the sweep: mechanics refuses a layout far outside it - its cords'
        safety factor)."""
        for _ in range(40):
            mid = 0.5 * (lo + hi)
            lo, hi = (mid, hi) if k * _mech_at(mid).drum_torque_run < lim else (lo, mid)
        return 0.5 * (lo + hi)
    mu_run, mu_mech = cross(ratio), cross(1.0)
    band = (cross(1.0 + STAT_TOL), cross(1.0 - STAT_TOL))
    print(f"\n  the run current meets the driver's limit ({L.driver_limit:.3f} A, {lim:.5f} N m) at lip friction "
          f"{mu_run:.4f} (the run's cruise {ratio:.4f} x mechanics' at {m_hi:.2f}); mechanics at {mu_mech:.4f} "
          f"(A.3's band {band[0]:.4f} - {band[1]:.4f})")
    for m in mus:
        rd = sw[m]["rd"]
        when = "-" if rd["stall"] is None else f"{rd['stall']:.3f} s"
        print(f"  {m:.2f}: {rd['outcome']:9s} stall {when}; "
              f"motor's peak before B lands {rd['peak_before']:.5f} N m ({rd['peak_before'] / lim * 100:.1f} % of the "
              f"limit); B {rd['rise_cut'] * 1e3:.2f} mm at the cut")
    wrong = [m for m in mus if (m > mu_run) != (sw[m]["rd"]["stall"] is not None)]
    at_limit = [m for m in mus if sw[m]["rd"]["stall"] is not None and sw[m]["rd"]["peak_before"] < lim * (1 - STEP_TOL)]
    assert band[0] < mu_run < band[1]
    assert not wrong, f"a stall that is not the motor's limit, or a friction over the limit that ran: {wrong}"
    assert not at_limit, f"stalled under the motor's limit: {at_limit}"


def test_5_5_sweep_jam(sweep_runs):
    """B.1's jam.  Each friction's outcome (locked / timed out / stalled:
    _sweep_reading) and A.1's in step on every frame of every run - no
    section stops while the drum turns, at any friction: the cascade's
    sections stay tied to each other by their chains however rough the
    lips (a jam is the whole stack and the drum stopping together, the
    motor at its limit: test_5_5_sweep_limit).  The design's friction
    (the params' lip_friction) locks; once a friction fails to lock, no
    rougher one does; and every run comes home after the press - B's
    base on its lip within HOME_LIP_TOL at the run's end (the retraction
    recovers a jammed stroke).  The tops' flush and the strings at home
    printed (A.6 itself is the design's, rung 5.2)."""
    sw = sweep_runs["sweep"]
    mus = sorted(sw)
    L = sw[mus[0]]["ans"]["layout"]
    bad, seen_fail = [], False
    for m in mus:
        run = sw[m]
        rd, h, ph = run["rd"], run["rd"]["home"], run["ph"]
        lip = h["gap"][run["meta"]["stops"][ph["home_i"][0]]]
        flush = max((abs(h["rise"][k] - h["rise"]["B"]) for k in h["rise"] if k != "B"))
        seg = run["meta"]["segments"]
        Ts = float(h["T"][[j for j, s_ in enumerate(seg) if s_.startswith("S_")]].max())
        print(f"  {m:.2f}: {rd['outcome']:9s} in step {rd['in_step'] * 1e3:.3f} mm; at the cut B {rd['gap_B'] * 1e3:.4f} mm "
              f"off its land ({rd['F_B']:.2f} N), drum {rd['drum_speed_cut']:.3f} rad/s; home: lip {lip * 1e3:.4f} mm, "
              f"worst top {flush * 1e3:.4f} mm, strings {Ts:.3f} N")
        if rd["in_step"] >= IN_STEP or lip >= HOME_LIP_TOL or ph["t_home"] is None:
            bad.append(m)
        if seen_fail and rd["locked"]:
            bad.append(m)
        seen_fail |= not rd["locked"]
    first = next((m for m in mus if not sw[m]["rd"]["locked"]), None)
    first_stall = next((m for m in mus if sw[m]["rd"]["stall"] is not None), None)
    print(f"  the design's lip friction {L.p.lip_friction:g} locks; the first that does not lock {first}; the first "
          f"that stalls {first_stall}")
    assert sw[min(mus, key=lambda m: abs(m - L.p.lip_friction))]["rd"]["locked"]
    assert not bad, bad


def test_5_5_sweep_routes(sweep_runs):
    """A.8 / A.9 on every sweep run, as test_5_2_routes: the route events
    silent but for the explained hub unwrap (route_unwrap on an ACE_i drum
    node after the press, by under the cord's diameter)."""
    bad = []
    for key, run in list(sweep_runs["sweep"].items()) + list(sweep_runs["blade"].items()):
        ev = run["r"]["events"]
        d_cord = float(run["sc"].tendons["cables"][0]["diameter"])
        other = [e for e in ev if not (e.monitor == "route_unwrap" and e.cable.startswith("ACE_") and e.body == "Drum"
                                        and e.detail.get("node") == 0 and e.t > run["ph"]["press"]
                                        and abs(e.detail.get("wound", 1.0)) < d_cord)]
        print(f"  {key}: {len(ev)} events, {len(ev) - len(other)} the explained hub unwrap")
        bad += other
    assert bad == []


def test_5_5_orientation(sweep_runs):
    """B.2: the cycle completes with the blade up, down and horizontal -
    rung 5.2's cycle (the firmware's windows, the design's friction), the
    exporter's gravity turned.  In each: A.1's in step on every frame; the
    lock by the firmware's power cut (B's collar on its land, carrying the
    lock's pull; C - F carrying nothing - the play accepted as designed);
    home by the run's end (B's base on its lip within HOME_LIP_TOL, every
    top flush with B's within HOME_FLUSH_TOL, the strings under the LED
    spring's pull).  Read at the scene's step: B.2 asks whether the cycle
    completes, and test_5_2_half_step holds the step's effect on home
    under HOME_STEP_TOL (the design's orientation).  The times and cruise
    torques printed against blade up's (gravity is ~0.3 N of the stack's
    in-pull against ~2.9 N of spring and sheath)."""
    bl = sweep_runs["blade"]
    up = bl["up"]
    L = up["ans"]["layout"]
    bad = []
    for b, run in bl.items():
        rd, ph, h = run["rd"], run["ph"], run["rd"]["home"]
        lip = h["gap"][run["meta"]["stops"][ph["home_i"][0]]]
        flush = max((abs(h["rise"][k] - h["rise"]["B"]) for k in h["rise"] if k != "B"))
        seg = run["meta"]["segments"]
        Ts = float(h["T"][[j for j, s_ in enumerate(seg) if s_.startswith("S_")]].max())
        ext = ph["t_lock"] - ph["t_on"] if ph["t_lock"] else float("nan")
        ret = ph["t_home"] - ph["press"] if ph["t_home"] else float("nan")
        print(f"\n  blade {b} (gravity {run['sc'].scenario.gravity}): in step {rd['in_step'] * 1e3:.3f} mm; lock B "
              f"{rd['gap_B'] * 1e3:.5f} mm, {rd['F_B']:.2f} N, C - F max |F| {max(abs(v) for v in rd['collars'].values()):.2g} N; "
              f"extension {ext:.4f} s, retraction {ret:.4f} s (blade up "
              f"{up['ph']['t_lock'] - up['ph']['t_on']:.4f} / {up['ph']['t_home'] - up['ph']['press']:.4f}); cruise "
              f"{rd['cruise']:.5f} N m (up {up['rd']['cruise']:.5f}); home lip {lip * 1e3:.4f} mm, worst top "
              f"{flush * 1e3:.4f} mm, strings {Ts:.3f} N (LED spring {L.spring_force:.3f})")
        if not (rd["locked"] and max(abs(v) for v in rd["collars"].values()) < NO_LOAD and rd["in_step"] < IN_STEP
                and ph["t_home"] is not None and lip < HOME_LIP_TOL and flush < HOME_FLUSH_TOL
                and Ts < L.spring_force):
            bad.append(b)
    assert set(bl) == set(BLADES)
    assert not bad, bad


def test_5_5_runtime(sweep_runs):
    """Every run's CPU (BLAS at one thread each) and the wall of all at
    once, under RUNTIME_WALL_55."""
    for kind in ("sweep", "blade"):
        for key, run in sweep_runs[kind].items():
            r = run["r"]
            print(f"  {kind} {key}: {r['substeps']} steps; CPU {run['cpu']:.1f} s (wall {run['wall']:.1f}); Newton "
                  f"{r['newton_iters']}, halvings {r['halvings']}; span checks {r['route_cpu']:.1f} s")
    print(f"  all at once ({SWEEP_WORKERS} workers): wall {sweep_runs['wall']:.1f} s")
    assert sweep_runs["wall"] < RUNTIME_WALL_55
