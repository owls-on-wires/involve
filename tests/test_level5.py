"""Level 5: the saber - mk2 itself - in the tendon mode (INVOLVE-GOAL.md
"Level 5 - the saber (restated for the tendon mode, 2026-11-08)").

Rung 5.1 - mk2 collapsed, tier 1, the drum's angle prescribed over
L.turns, then the lock (the motor takes the drum where the angle table
ends: mechanics' line at full duty, capped at L.lock_drum_torque):
level5.mk2_stroke.  Stop conditions A.1, A.2 and A.8; every expected
value from the scene, the exporter's answer or mechanics, never typed.

Two runs.  mk2 as designed shows a design fault (the lock seats B only:
radiant-strike-mk2/GOAL.md's design record, "mk2 run in Involve's tendon
mode"), which the simulator shows correctly - test_5_1_lock_finding holds
the as-designed run to it, so a design change shows up.  The rung passes
on the variant that corrects it, `lock_shim` (the exporter's: B's stop
relieved and the collars above shimmed by each stage's take-up and
running stretch, derived from the design's routes and statics -
scene.lock_take_up - never read off a run): mk2_run, shared by the rest.

    test_5_1_cascade       A.1: every moving section's own travel (over
                           its parent) in step with B's within 1 mm at
                           every frame; the travels at the stroke's end
                           L.travel less the routes' take-up, within the
                           cords' stretch
    test_5_1_seat          A.1: at the end of the lock every collar on its
                           stop (lock_shim)
    test_5_1_lock_finding  the design as it is: B seats, C - F stand off
                           their lands by lock_take_up's S within 20 %
    test_5_1_windings      A.2: the hub's intake and the barrel's payout
                           within 0.5 mm of the design's geometry (the
                           exported routes at f 0 and f 1: level5.
                           drum_path); the run less mechanics' L.drum_payout
                           / L.drive_intake equal to the fit's error the
                           geometry derives, within 10 %
    test_5_1_string_slack  A.2: the strings L.string_bias slack within 2
                           mm and carrying no tension during the extension
    test_5_1_routes        A.8: the route events silent
    test_5_1_runtime       the run's CPU (target 5 min), BLAS at 1 thread
"""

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
FIT_TOL = 0.1             # of the derived fit error: the main session's ruling (a), 2026-11-08 - the run's
                          # payout less mechanics' L.drum_payout must be the error the geometry derives
BIAS_TOL = 2e-3           # m: A.2 "L.string_bias slack within 2 mm"
STRING_SLACK = 0.01       # of L.run_hub_tension: rung 4.4's "the strings carry no tension during extension"
SEAT_GAP = 1e-6           # m: a stop closed - tendon.STOP_PAST, the stop's own resolution: B's seat in the
                          # as-designed run (the lock drives B onto A's land and loads it)
FINDING_TOL = 0.2         # of lock_take_up's S: the main session's ruling (2026-11-08) for the as-designed
                          # run - C - F off their lands by the take-up and stretch the design predicts
RUNTIME_CPU = 300.0       # s: the rung's "target under 5 min CPU" (recorded; the test bounds it)
VARIANT = "lock_shim"     # the exporter's variant that corrects the as-designed lock (module docstring)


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
    """The rung's run: mk2 on variant lock_shim."""
    return _run(VARIANT)


@pytest.fixture(scope="module")
def mk2_design_run():
    """mk2 as designed (test_5_1_lock_finding)."""
    return _run(None)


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
    """A.1 (restated for the tendon mode, 2026-11-08): at the lock, every
    collar on its stop - on variant lock_shim, every collar's face pair
    closed to under the route clearance (_seat_gap) at the run's end,
    after LOCK_HOLD s of the motor at its lock torque."""
    run = mk2_run
    tol = _seat_gap(run)
    L = run["ans"]["layout"]
    print(f"\n  {VARIANT}: B's stop relieved {L.lock_relief:.4f} mm; shims "
          + ", ".join(f"{k} {v:+.4f}" for k, v in L.collar_shim.items()) + " mm")
    bad = []
    for name, sec, g, F in _collars(run):
        print(f"  {name}: gap {g * 1e3:.4f} mm, force {F:.3f} N")
        if not g < tol:
            bad.append(name)
    assert not bad, f"collars off their stops at the lock (gap over {tol * 1e3:.4f} mm): {bad}"


def test_5_1_lock_finding(mk2_design_run):
    """mk2 as designed: the lock seats B only (radiant-strike-mk2/GOAL.md's
    design record, "mk2 run in Involve's tendon mode", OPEN for the
    owner).  At the run's end B's collar on A's land, loaded (gap under
    SEAT_GAP, force > 0); every collar above it off its land, carrying
    nothing, by S - its section's shortfall against B's travel from the
    design's routes and running statics (scene.lock_take_up: the chains'
    hop take-up and stretch, summed up the stack) - within FINDING_TOL of
    S.  A design change that seats them, or moves the gaps, fails this
    test on purpose."""
    run = mk2_design_run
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
        if not (abs(g - S) < FINDING_TOL * S and F == 0.0):
            bad.append(name)
    assert not bad, f"the as-designed lock no longer as recorded: {bad}"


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
    winding pays out (barrel) or takes in (hub) what the design's geometry
    pays out or takes in, within 0.5 mm.

    The reference (the main session's ruling of 2026-11-08 on attempt 2):
    the design's exact geometric payout and intake, level5.drum_path on the
    exporter's routes laid at f 0 and at f 1 - the helix from each anchor
    to its take-off plus the free path round the fairlead to node 2,
    worked from the exported nodes and poses, not by the solver and never
    from the run.  Until then the reference was mechanics' L.drum_payout /
    L.drive_intake, and the barrel missed it by 0.522 mm: mechanics' 1-D
    winding fit runs each oblique run as hypot(D, wound) to a fixed plan
    distance (windings_at), where the geometry ends it on the fairlead
    round's tangent point, which moves - a known approximation of the same
    geometry (radiant-strike-mk2/GOAL.md's design record, mk2 in the
    tendon mode, item 3), so the physically wrong reference for a 0.5 mm
    check of "the drum pays out what the design pays out".

    The comparison with mechanics stays, as a second assertion guarding
    that explanation: the run's payout less mechanics' must be the fit's
    error the geometry derives - (the free path's change from drum_path
    less the fit's oblique-run change) less the take-off-angle term (what
    the take-off's own walk round the drum gives back of the turned helix)
    plus the turned helix less mechanics' per-turn x L.turns - within
    FIT_TOL of it, so that if either model drifts the test fails."""
    run = mk2_run
    L = run["ans"]["layout"]
    e = _stroke_end(run)
    mech = level5._mk2().mechanics
    w1 = mech.windings_at(L, 1.0)
    fit = L.winding_fit
    table = next(dr for dr in run["sc"].drives if dr.body == "Drum").angle
    turned_angle = abs(table[-1][1] - table[0][1])       # the scene's one input: the drum's stroke
    lay0, lay1 = level5.mk2_lay(0.0), level5.mk2_lay(1.0)
    paths = _drum_paths(run, e)
    bad = []
    for cab, path in paths.items():
        kind = cab.split("_")[0]
        sg = 1.0 if kind == "S" else -1.0            # pays out (barrel) / takes in (hub)
        g0, g1 = level5.drum_path(lay0, cab), level5.drum_path(lay1, cab)
        geo = sg * ((g0["wound"] + g0["free"]) - (g1["wound"] + g1["free"]))
        got = sg * (path[0] - path[e])
        # mechanics' fit, term by term (mm -> m)
        per_turn = fit.per_turn_barrel if kind == "S" else fit.per_turn_hub
        mech_total = (w1.payout if kind == "S" else w1.intake) * 1e-3
        short_fit = sg * (mech_total - per_turn * L.turns * 1e-3)        # the fit's oblique-run change
        turned = g0["xs"] * turned_angle                                 # the helix the drum turns
        back = turned - sg * (g0["wound"] - g1["wound"])                 # the take-off's walk gives back
        short_geo = g0["free"] - g1["free"]                              # the geometry's free path change
        fit_err = sg * (short_geo - short_fit) - back + (turned - per_turn * L.turns * 1e-3)
        print(f"  {cab}: run {got * 1e3:.4f} mm, geometry {geo * 1e3:.4f} ({(got - geo) * 1e3:+.4f}); mechanics "
              f"{mech_total * 1e3:.4f}: run - mechanics {(got - mech_total) * 1e3:+.4f}, the fit's error "
              f"{fit_err * 1e3:+.4f} (free path {short_geo * 1e3:.4f} vs the fit's {short_fit * 1e3:.4f}, "
              f"take-off gives back {back * 1e3:.4f}, turned helix - per-turn x turns "
              f"{(turned - per_turn * L.turns * 1e-3) * 1e3:+.2e})")
        if not abs(got - geo) < WINDING_TOL:
            bad.append((cab, "geometry"))
        if not abs((got - mech_total) - fit_err) < FIT_TOL * abs(fit_err):
            bad.append((cab, "mechanics' fit"))
    assert not bad, bad


def test_5_1_string_slack(mk2_run):
    """A.2, the blade strings (their own test, so the payout's assert cannot
    hide it - the main session's ruling (c), 2026-11-08): slack through the
    extension (every string segment under STRING_SLACK of
    L.run_hub_tension from the drum's start to the stroke's end) and, at
    the stroke's end, L.string_bias slack within 2 mm: each string's rest
    length past its take-off less its path's length there.  The slack is
    mechanics' bias plus what mechanics' fit misses of the payout
    (test_5_1_windings) plus what the tip ends short of 5 x L.travel (the
    chains' take-up and stretch, test_5_1_cascade): printed beside it."""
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
    print(f"\n  mk2 {VARIANT}: {r['substeps']} steps, {r['frames']} frames; CPU {mk2_run['cpu']:.1f} s (wall "
          f"{mk2_run['wall']:.1f} s; BLAS {'1 thread' if mk2_run['pinned'] else 'unpinned'}; load "
          f"{mk2_run['load'][0]:.1f} on {os.cpu_count()} cpus), span checks {r['route_checks']} in "
          f"{r['route_cpu']:.1f} s; Newton {r['solver'].newton_iters}, halvings {r['solver'].halvings}")
    assert mk2_run["cpu"] < RUNTIME_CPU
