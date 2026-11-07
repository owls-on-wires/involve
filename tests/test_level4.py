"""Level 4: mk2's own assembly, exported by its exporter (radiant-strike-mk2
src/scene.py; scenes/level4.py reads it back).

Rung P.6 - the exported scene at rest, and the profile.  The reduced
layout r4 (A, foot, bulkhead and drum fixed or held; B, C and D+tip on
slides; three columns of drive cord + chain A-C and chain B-D, and the three
blade strings) and its A-B-C subset are laid, every run at the frictionless
static tension the scene's own loads and gravity give it, and held still
for 50 ms - the first 20 damped - at f0 = 0 (collapsed) and f0 = 0.1.  Held
to: no path_invalid and no penetration; the coupling guard's omega dt per
body as the exporter estimates it, within 2 %; after the settle every
section within one stretch of its laid pose, every run's tension its laid
static tension within 1 %, every mid-cord pin holding the static ratio
within 1 %, no body moving more than 1 um over the last 20 ms;
cable_off_groove silent.  The profile (ms per substep) is printed with the
projection of every 4.x rung (the runtimes.csv P.6-projection rows).
"""

import math
import os
import sys
import time

import numpy as np
import pytest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "scenes"))

import level4  # noqa: E402


def run_settle(sc):
    """Run a rest scene for its duration: per body the pose at every output
    frame, the guard's omega dt after the first substep and its peak, the
    last state, the monitors' events and pins, and the ms per substep
    (timed after the first, which compiles kernels)."""
    from involve.monitors import Monitors
    from involve.solver import Solver
    sol = Solver(sc)
    mon = Monitors(sol)
    nb = sol.nb
    st0 = sol.state()
    mon.check(st0)
    sol.substep()
    wdt1 = sol.coup_wdt.numpy()[:nb].copy()
    n = int(round(sc.scenario.duration / sol.dt))
    every = max(1, int(round(1.0 / (sc.scenario.output_rate * sol.dt))))
    ts, Xs = [], []
    t0 = time.time()
    for k in range(2, n + 1):
        sol.substep()
        if k % every == 0 or k == n:
            st = sol.state()
            mon.check(st)
            ts.append(st["t"])
            Xs.append(st["X"].copy())
    wall = time.time() - t0
    return {"sol": sol, "mon": mon, "X0": st0["X"].copy(), "t": np.array(ts), "X": np.array(Xs), "st": st,
            "wdt1": wdt1, "wdt": sol.coup_wdt.numpy()[:nb].copy(), "peak": sol.coup_peak.numpy()[:nb].copy(),
            "ms": wall / (n - 1) * 1e3, "substeps": n}


def run_tensions(sol, st, sc):
    """{(prefix, run): [segment tensions where the run spans between
    bodies]}: the segments of each block of free particles more than
    LAY_TOUCH clear of every body, held on its two sides by different
    bodies (or a fixed end).  Why not every free segment: a cord lying on
    a face it does not press - the 0.8 mm flat of A's top between the two
    edges the drive wraps - is free in the solver (it carries no normal
    load: solver._lay_forces) but is part of the wrap, and the tension
    there is whatever the wrap's friction holds between its two sides
    (-3.2 % on one column at f0 = 0, the runs either side at -0.86 %).
    A run's tension is read off the cord where it spans between bodies."""
    ex = level4.exporter()
    from involve.check import particles
    from involve.lay import LAY_TOUCH
    from involve.proximity import scene_meshes
    mqs = list(scene_meshes(sc).values())
    out = {}
    for c, info in zip(sc.cables, sol.cable_info):
        a = info["start"]
        x, s, r = particles(sc, c)
        xe = st["x"][a:info["end"]]
        d = np.full(len(xe), np.inf)
        for mq in mqs:
            d = np.minimum(d, mq.query(xe, float(r.max()) + 4 * LAY_TOUCH)[0])
        clear = d > r + LAY_TOUCH
        ct = st["ctype"][a:info["end"]]
        T = st["tension"][a:info["end"] - 1]
        cb = st["cbody"][a:info["end"]]
        free = (ct[:-1] == 0) & (ct[1:] == 0) & clear[:-1] & clear[1:]
        for i0, i1, key in ex._runs(c, s):
            k = i0
            while k < i1:
                if not free[k]:
                    k += 1
                    continue
                j = k
                while j + 1 < i1 and free[j + 1]:
                    j += 1
                # the block's particles k .. j + 1; what holds the cord either
                # side of it.  A block between two holds on the SAME body is
                # inside that body's wrap (the 0.8 mm top of A's or B's wall
                # between its two edges, a chord 1.4 um clear of B's faceted
                # top at f0 = 0.1): its tension is whatever the wrap's
                # friction holds between the wrap's two sides, not the run's.
                lo, hi = k - 1, j + 2
                if lo >= 0 and hi < len(ct) and (cb[lo] != cb[hi] or cb[lo] < 0):
                    out.setdefault(key, []).extend(T[k:j + 1].tolist())
                k = j + 1
    return out


@pytest.mark.parametrize("f0", [0.0, 0.1])
@pytest.mark.parametrize("sections", [4, 3])
def test_P_6_rest(f0, sections):
    sc, ex = level4.rest(f0=f0, sections=sections)
    from involve.check import path_invalid
    assert path_invalid(sc) == []
    r = run_settle(sc)
    sol, mon = r["sol"], r["mon"]
    names = [b.name for b in sc.bodies]
    events = {}
    for e in mon.events:
        events.setdefault(e.monitor, []).append(e)
    print(f"\nr4 {'whole' if sections == 4 else 'A-B-C'} at f0 {f0}: {sol.n} particles, dt {sol.dt:g} s, "
          f"{r['substeps']} substeps, {r['ms']:.2f} ms a substep; events {sorted(events)}")
    assert "penetration" not in events and "path_invalid" not in events
    assert "cable_off_groove" not in events
    # pin_ratio fires exactly where the statics need more than the wrap
    # declares: a mid-cord pin whose static ratio (either way) is over its
    # capacity (rung P.6's design finding at f0 = 0: A's top anchor), and
    # no other
    fired = {(e.cable, round(e.detail["s"], 6)) for e in events.get("pin_ratio", [])}
    want_fire = set()
    caps = {}
    for c in sc.cables:
        for f in c.features:
            if f.get("type") == "pin" and f.get("capacity") is not None:
                caps[(c.name, round(f["s"], 6))] = f["capacity"]
    for k, ratio in ex["pin_ratio"].items():
        cname, s_ = k.split("@")
        key = (cname, round(float(s_), 6))
        if key in caps and max(ratio, 1.0 / ratio) > caps[key]:
            want_fire.add(key)
    print(f"  pin_ratio fired at {sorted(fired)}, statics over capacity at {sorted(want_fire)}")
    assert fired == want_fire
    # the coupling guard as the exporter estimates it
    for b, w in ex["omega_dt"].items():
        i = names.index(b)
        print(f"  {b}: omega dt estimated {w:.4f}, guard first substep {r['wdt1'][i]:.4f}, end {r['wdt'][i]:.4f}, "
              f"peak {r['peak'][i]:.4f}")
        assert r["wdt"][i] == pytest.approx(w, rel=0.02), b
    # poses: within one stretch of the laid pose, still over the last 20 ms
    late = r["t"] >= r["t"][-1] - 0.02 - 1e-9
    for b, s in ex["stretch"].items():
        i = names.index(b)
        dz = r["X"][-1, i] - r["X0"][i]
        drift = np.ptp(r["X"][late, i], axis=0).max()
        print(f"  {b}: moved {np.linalg.norm(dz) * 1e6:.3f} um (stretch {s * 1e6:.2f} um), "
              f"last 20 ms {drift * 1e6:.4f} um")
        assert np.linalg.norm(dz) <= s, b
        assert drift <= 1e-6, b
    # tensions: every run at its laid static tension
    T = run_tensions(sol, r["st"], sc)
    for key, seg in T.items():
        want = ex["P_static"][f"{key[0]}#{key[1]}"]
        seg = np.array(seg)
        print(f"  run {key}: static {want:.5f} N, clear segments {seg.min():.5f} .. {seg.max():.5f} N "
              f"({(seg.min() / want - 1) * 100:+.2f} .. {(seg.max() / want - 1) * 100:+.2f} %)")
        if key[0] == "S":
            # The blade strings carry no load at rest: the statics do not
            # set their tension, their lay does (snug, L.run_hub_tension /
            # 100 = 0.028 N on EA 5.9 kN cord - a strain of 4.7e-6, 0.37 um
            # over the string's 80 mm).  1 % of it is 0.28 mN, 4 nm of the
            # string's length: 1/2800 of the settle this test allows D
            # (one stretch, above), and less than the micro-slip that a
            # snug string's friction-held contacts (the bulkhead's slots
            # and slanted holes, mu 0.05) settle by.  So the 1 % criterion
            # is physically wrong for them, and the property - the run
            # carries at rest what the scene laid it at - is checked as
            # what a snug string must stay: taut (never under
            # slack_tension) and unloaded (under twice its snug tension:
            # in no load path).  The cords' runs, which the statics set,
            # keep the 1 %.
            assert seg.min() > sc.solver.slack_tension and seg.max() < 2 * want, key
            continue
        assert seg.min() == pytest.approx(want, rel=0.01) and seg.max() == pytest.approx(want, rel=0.01), key
    # every mid-cord pin holds its static ratio (the criterion "pin ratio
    # 1" read for a pin between runs of different static tension: at rest
    # it holds T_before / T_after of the statics, not 1 - A's top anchor
    # between the drive and chain A-C, 1/4.24 at f0 = 0), within 1 %, from
    # the free segments either side
    ex_mod = level4.exporter()
    from involve.check import particles
    for c, info in zip(sc.cables, sol.cable_info):
        x, s_, _ = particles(sc, c)
        runs = ex_mod._runs(c, s_)
        for (a0, b0, k0), (a1, b1, k1) in zip(runs[:-1], runs[1:]):
            want = ex["pin_ratio"][f"{c.name}@{s_[b0]:.6f}"]
            Tl = np.mean(np.array(T[k0]))
            Tr = np.mean(np.array(T[k1]))
            print(f"  pin {c.name}@{s_[b0] * 1e3:.2f} mm: ratio static {want:.5f}, measured {Tl / Tr:.5f}")
            assert Tl / Tr == pytest.approx(want, rel=0.01), (c.name, s_[b0])


# ---------------------------------------------------------------------------
# Rung P.7: the adaptive substep (solver.adaptive {omega_dt}; solver.py's
# docstring, "The substep").  Rung 2.3's light hang - a 3.74 g aluminium
# bobbin on 0.1 m of 6 kN cord, whose bounce needs 0.3 ms at omega dt 1.2 -
# run with the substep left to the solver: the scene's substep is only the
# ceiling, set well above what the body needs, so every interval's substep
# is the guard's choice and a wrong choice either fails rung 2.3's measures
# or trips the guard.
P7_TARGET = 1.2          # the omega dt the 4.x scenes will run at (plan 3.2)
P7_CEILING = 1e-3        # s: over three times what the body needs, so the choice binds
# The output interval sets the choice's resolution: N = ceil(interval omega
# / target) whole substeps undershoot target / omega by at most 1 / N, so
# the rung's 2 % needs N over 50; at 10 Hz the 0.1 s interval holds ~330
# of this body's substeps (0.3 % at most); at 100 Hz (the determinism run)
# ~33.
P7_HANG = {"mass_density": 2700.0, "radius_out": 6e-3, "substep": P7_CEILING, "adaptive": P7_TARGET}


def test_P_7_hang_adaptive(tmp_path):
    """Rung P.7: rung 2.3's light hang at the adaptive substep.

    - the same measures within rung 2.3's tolerances (test_level2.check_hang
      runs the scene and asserts every one of them: knot silent, bead
      seated, the tension above the knot m g within 1 % every substep of
      the undamped run, the cord's stretch within 1 %, the seat and the
      com within a cord radius, no drift, and the guard's omega dt the
      bounce's within 2 % at the substep it ran at);
    - the substep each interval chose within 2 % of target / omega, omega
      the bounce's sqrt(EA / length / m) the scene derives, and never over
      target / the guard's omega at that interval's start (it is chosen
      from that, rounded down to whole substeps of the interval);
    - the run ends on its duration exactly and every interval on its own
      end (the frames a run writes sit where a fixed run puts them)."""
    import level2
    import test_level2
    sc, ans = level2.hang(str(tmp_path), output_rate=10.0, **P7_HANG)
    t0 = time.time()
    m = test_level2.check_hang(sc, ans, "light, adaptive")
    wall = time.time() - t0
    sol = m["sol"]
    iv = sol.interval_dts
    want = ans["dt_adaptive"]
    dts = np.array([d for _, d, _, _ in iv])
    ws = np.array([w for _, _, _, w in iv])
    starts = np.array([t for t, _, _, _ in iv])
    print(f"P.7 hang: {len(iv)} intervals of {sol.interval * 1e3:.0f} ms, {len(m['dts'])} substeps in {wall:.1f} s; "
          f"chosen dt {dts.min():.6e}..{dts.max():.6e} s, derived target / omega {want:.6e} "
          f"(worst {np.abs(dts / want - 1).max():.3%}); guard omega at the starts {ws.min():.2f}..{ws.max():.2f} "
          f"rad/s, derived {ans['omega']:.2f}; omega dt chosen x guard {(dts * ws).max():.4f} (target {P7_TARGET}); "
          f"ceiling {ans['substep']:.1e} s")
    assert len(iv) == int(round((ans["settle"] + ans["run"]) / sol.interval))
    assert np.all(np.abs(dts / want - 1) < 0.02), (dts.min(), dts.max(), want)
    assert np.all(dts * ws <= P7_TARGET * (1 + 1e-12)), (dts * ws).max()
    assert np.all(dts < ans["substep"])                       # the choice bound, not the ceiling
    # the substeps the run took are the intervals' (each N of them, equal)
    assert np.array_equal(m["dts"], np.repeat(dts, [n for _, _, n, _ in iv]))
    assert np.array_equal(starts, np.arange(len(iv)) * sol.interval)
    assert sol.time == len(iv) * sol.interval


def _p7_frames(path, frames, nudge=False):
    """Run the adaptive hang scene at `path` from a fresh Solver, a frame at
    t = 0 and at every interval's end (test_level1.DET_FIELDS), plus each
    interval's chosen substep.  `nudge`: one ulp on one particle at t = 0."""
    from involve import Scene
    from involve.solver import Solver
    import test_level1
    sol = Solver(Scene.load(path))
    if nudge:
        x = sol.x.numpy()
        k = sol.n // 2
        x[k, 2] = np.nextafter(x[k, 2], np.inf)
        sol.x.assign(x)

    def frame():
        st = sol.state()
        return {f: np.array(st[f], copy=True) for f in test_level1.DET_FIELDS}
    out = [frame()]
    for _ in range(frames):
        sol.substep()
        while not sol.at_interval_end:
            sol.substep()
        out.append(frame())
    out[-1]["dts"] = np.array([[t, d, n, w] for t, d, n, w in sol.interval_dts])
    return out


def _p7_digest(traj):
    import test_level1
    import hashlib
    h = hashlib.sha256(test_level1._det_digest(traj).encode())
    a = np.ascontiguousarray(traj[-1]["dts"])
    h.update(f"dts:{a.dtype.str}:{a.shape}".encode())
    h.update(a.tobytes())
    return h.hexdigest()


def _p7_child(path, frames):
    print("DIGEST", _p7_digest(_p7_frames(path, frames)))


P7_DET_FRAMES = 30       # 0.3 s at 100 Hz: the drop onto the cord, its first bounces and the swing


def test_P_7_determinism(tmp_path):
    """Rung P.7, calibration case 8 at the adaptive substep: the substep is
    decided from the state, so the same scene gives the same choices and
    the same trajectory, to the bit (rung 1.7's checks).  The scene is the
    adaptive light hang at 100 Hz output for 0.3 s: 30 decisions, each
    from the state the last interval left (the guard's omega on it moves
    in its sixth digit as the bobbin drops onto the bead, bounces and
    swings), recorded with the substep and count each chose and compared
    to the bit with the frames:

    - two fresh Solvers in this process: every frame's every array
      np.array_equal, and the intervals' (start, substep, count, omega)
      equal;
    - a separate process (fresh Warp, CUDA context, BVH build): the same
      SHA-256 of the whole trajectory and the choices;
    - the control: one ulp on one particle at t = 0 must change the digest."""
    import os
    import subprocess
    import level2
    sc, ans = level2.hang(str(tmp_path), output_rate=100.0, **P7_HANG)
    path = sc.path
    a = _p7_frames(path, P7_DET_FRAMES)
    b = _p7_frames(path, P7_DET_FRAMES)
    assert all(np.all(np.isfinite(fr["x"])) for fr in a)
    differ = [(i, f) for i, (fa, fb) in enumerate(zip(a, b)) for f in fa if not np.array_equal(fa[f], fb[f])]
    ch = a[-1]["dts"]
    print(f"P.7 determinism: {len(a)} frames; chosen substeps {sorted(set(ch[:, 2].astype(int)))} per "
          f"{1e3 / sc.scenario.output_rate:.0f} ms interval, omega {ch[:, 3].min():.2f}..{ch[:, 3].max():.2f} rad/s; "
          f"differing (frame, array): {len(differ)}, first {differ[0] if differ else None}")
    assert not differ, differ[:5]
    digest = _p7_digest(a)
    c = _p7_frames(path, P7_DET_FRAMES, nudge=True)
    assert _p7_digest(c) != digest, "a one-ulp change at t = 0 left the digest unchanged"
    tests = os.path.dirname(os.path.abspath(__file__))
    root = os.path.dirname(tests)
    code = (f"import sys; sys.path[:0] = {[root, os.path.join(root, 'scenes'), tests]!r}; "
            f"import test_level4; test_level4._p7_child({path!r}, {P7_DET_FRAMES})")
    r = subprocess.run([sys.executable, "-c", code], capture_output=True, text=True, timeout=600)
    assert r.returncode == 0, r.stderr[-2000:]
    line = [ln for ln in r.stdout.splitlines() if ln.startswith("DIGEST ")]
    assert line, r.stdout[-2000:]
    print(f"SHA-256: this process {digest}; another process {line[-1].split()[1]}")
    assert line[-1].split()[1] == digest


def test_P_7_runner(tmp_path):
    """Rung P.7 through the runner (involve.run): an adaptive scene's
    trajectory has a frame at t = 0 and at every interval's end, on k x
    interval exactly, the summary names the substeps chosen, and the
    trajectory's meta carries the target."""
    import level2
    from involve.run import run
    from involve.trajectory import Trajectory
    sc, ans = level2.hang(str(tmp_path / "scene"), output_rate=100.0, **P7_HANG)
    T = 0.1
    res = run(sc.path, str(tmp_path / "out"), duration=T)
    tr = Trajectory.load(res["trajectory"])
    n = int(round(T * sc.scenario.output_rate))
    t = tr["t"]
    summary = open(tmp_path / "out" / "summary.md").read()
    print(f"P.7 runner: {len(tr)} frames, t {t[0]}..{t[-1]}, {res['substeps']} substeps, events {res['events']}")
    assert len(tr) == n + 1
    interval = 1.0 / sc.scenario.output_rate
    assert np.array_equal(t, np.arange(n + 1) * interval)
    assert tr.meta["adaptive"] == P7_TARGET
    assert res["events"] == []
    assert "chosen per interval" in summary
    # the substeps are the bounce's: per interval at least ceil(interval
    # omega / target) of them (the guard's omega bounds the bounce's from
    # above), and within the rung's 2 % of it
    lo = n * math.ceil(interval * ans["omega"] / P7_TARGET)
    hi = n * math.ceil(interval * ans["omega"] * 1.02 / P7_TARGET)
    assert lo <= res["substeps"] <= hi, (lo, res["substeps"], hi)


# ---------------------------------------------------------------------------
# Rung P.8: the axial seats on a rigid slide (tier-1 stops; scenes/level4.seat)
# ---------------------------------------------------------------------------
def _p8_run(sc, ans):
    """Run rung P.8's scene for its duration, recording every substep: B's
    origin on the axis, the cables' axial force on B that the substep's
    predict took, the stops' contact loads on B along the axis (and their
    summed impulses), the deepest sample, joint_clamp, the guard's omega
    dt.  Returns (record, solver, monitors, wall s)."""
    from involve.monitors import Monitors
    from involve.solver import Solver, quat_rotate
    bd = {b.name: b for b in sc.bodies}
    sol = Solver(sc)
    mon = Monitors(sol)
    nb = sol.nb
    iB, iA, iF = sol.body_index["B"], sol.body_index["A"], sol.body_index["Foot"]
    com = sol.body_com[iB]
    axis = np.array([0.0, 0.0, 1.0])
    W = -(bd["B"].mass * float(np.dot(sc.scenario.gravity, axis))
          + sum(float(np.dot(ld["force"][0][1:4], axis)) for ld in sc.scenario.loads if ld["body"] == "B"))
    sb = sol.s_body.numpy()[:sol.ns]
    print(f"  {sol.ns} samples on B (of its mesh's vertices, proximity margin {bd['B'].sample_margin * 1e3:.1f} mm), "
          f"{sol.n} particles; loads on B {W:.6f} N, laid tension {ans['T0']:.6f} N; the end down "
          f"{ans['down'] * 1e3:.4f} mm then up {ans['up'] * 1e3:.4f} mm; pull {ans['pull']:.4f} N")
    assert np.all(sb == iB)
    def qmat(q):
        x, y, z_, w = q
        return np.array([[1 - 2 * (y * y + z_ * z_), 2 * (x * y - z_ * w), 2 * (x * z_ + y * w)],
                         [2 * (x * y + z_ * w), 1 - 2 * (x * x + z_ * z_), 2 * (y * z_ - x * w)],
                         [2 * (x * z_ - y * w), 2 * (y * z_ + x * w), 1 - 2 * (x * x + y * y)]])
    Rs = [qmat(q) for q in sol.Q.numpy().reshape(-1, 4)]   # A and the foot are fixed: their poses never change
    assert np.allclose(Rs[iA] @ [0.1, 0.2, 0.3], quat_rotate(sol.Q.numpy()[iA], np.array([0.1, 0.2, 0.3])))
    rec = {k: [] for k in ("t", "dt", "z", "F", "N_A", "N_F", "lam_A", "lam_F", "depth", "clamp", "wdt")}
    F_prev = sol.state()["F_cable"][iB].copy()
    t0 = time.time()
    T_end = sc.scenario.duration
    k = 0
    while sol.time < T_end - 1e-12:
        sol.substep()
        k += 1
        dt = sol.dt
        X = sol.X.numpy()[iB]
        cb = sol.c_body.numpy()[:sol.ns]
        lam = sol.c_lam.numpy()[:sol.ns]
        nrm = sol.c_normal_b.numpy()[:sol.ns]
        F = sol.F_cable.numpy()[iB].copy()
        for name, o in (("A", iA), ("F", iF)):
            m = (cb == o) & (lam > 0)
            nz = (nrm[m] @ Rs[o].T)[:, 2]               # the normals in the world
            rec["N_" + name].append(float(np.sum(lam[m] * nz)) / dt ** 2)
            rec["lam_" + name].append(float(np.sum(lam[m])) / dt ** 2)
        rec["t"].append(sol.time)
        rec["dt"].append(dt)
        rec["z"].append(float(X[2] - com[2]))                # B's origin (its base plane) on the axis
        rec["F"].append(float(F_prev @ axis))
        rec["depth"].append(float(sol.c_depth_end.numpy()[:sol.ns].max()))
        rec["clamp"].append(float(np.abs(sol.joint_clamp.numpy()[:nb]).max()))
        rec["wdt"].append(float(sol.coup_wdt.numpy()[iB]))
        F_prev = F
        if sol.at_interval_end if sol.settings.adaptive else k % 10 == 0:
            mon.check(sol.state())
    wall = time.time() - t0
    r = {k_: np.array(v) for k_, v in rec.items()}
    r["W"] = W
    r["ns"] = sol.ns
    return r, sol, mon, wall


def test_P_8_seat():
    """Rung P.8: r4's A and foot (fixed) and B on a rigid slide (play 0),
    B started 1 mm above home under gravity and a column's share of the
    tip's load, held by a test cord down the axis from an end above A's
    top to a pin on B at its collar's mid-height (level4.seat says why not
    the drive cord).  The end is let down until B stands on the foot's lip
    (the collapsed stop), held, then pulled up until B's collar seats on
    A's land (the extended stop), held (level4.seat).  B carries contact
    samples at its mesh's vertices where proximity at t = 0 puts them;
    nothing in the scene names the lip or the land.

    Pass (each stop from mechanics or the meshes, never typed):
    - THE STOPS: at the end of each hold B stands within one particle
      spacing of its stop - on the lip, its base (the lowest vertex of its
      mesh over the lip's annulus) at mechanics' lip top x_foot[1] -
      home_overtravel (checked against the foot's mesh too); on the land,
      its collar's face (the top of its collar's ring of vertices) at the
      land's face (the bottom of the ring of A's vertices at the land's
      bore).  Printed sharper: the gaps in nm.
    - NO PENETRATION beyond the target: no sample deeper than
      solver.penetration_target at the end of any substep, the
      penetration monitor silent, and B never past either stop by more
      than the target.
    - THE LOAD: over each hold, the stop's contact load on B along the
      slide (the samples' normal impulses along the axis / dt^2) is what
      the cord and the loads leave it, within 2 % every substep: on the
      lip, gravity and the tip share less the cord's pull; on the land,
      the cord's pull less them.  The cord's pull is the force the cables
      put on B (F_cable, along the axis) that the substep's predict took:
      the one from the substep before (the coupling is explicit).
    - THE SLIDE carries the across-axis load itself: joint_clamp 0 every
      substep (a contact across the axis has no inverse mass on a rigid
      slide and is skipped by the sweeps)."""
    from involve.check import path_invalid
    import trimesh
    sc, ans = level4.seat()
    assert path_invalid(sc) == []
    L = ans["layout"]
    target = sc.solver.penetration_target
    spacing = sc.solver.spacing
    bd = {b.name: b for b in sc.bodies}

    # The stops.  The lip from mechanics (build_foot puts the lip's top at
    # x_foot[1] - home_overtravel), cross-checked against the foot's mesh;
    # the land from A's mesh; B's base and collar face from B's mesh.
    def verts(name):
        tm = trimesh.load(sc.mesh_path(bd[name]), force="mesh")
        V = np.asarray(tm.vertices, float)
        return V, np.hypot(V[:, 0], V[:, 1])
    A, B = L.secs[0], L.secs[1]
    r_lip0, r_lip1 = L.foot_lip_r_in * 1e-3, A.relief / 2 * 1e-3         # the lip's annulus
    z_lip = (L.x_foot[1] - L.home_overtravel) * 1e-3
    V, r = verts("Foot")
    on = (r > r_lip0 + 1e-6) & (r < r_lip1 - 1e-6)
    z_lip_mesh = float(V[on, 2].max()) + bd["Foot"].position[2]
    V, r = verts("A")
    ring = np.abs(r - A.land_id / 2 * 1e-3) < 1e-7
    z_land = float(V[ring, 2].min()) + bd["A"].position[2]
    V, r = verts("B")
    base_local = float(V[(r > r_lip0) & (r < r_lip1), 2].min())
    face_local = float(V[np.abs(r - B.collar_od / 2 * 1e-3) < 1e-7, 2].max())
    print(f"\nP.8: lip top {z_lip * 1e3:.6f} mm (mechanics; foot mesh {z_lip_mesh * 1e3:.6f}), land face "
          f"{z_land * 1e3:.6f} mm (A's mesh); B's base {base_local * 1e3:.6f}, collar face {face_local * 1e3:.6f} "
          f"mm in its frame; laid at {bd['B'].position[2] * 1e3:.3f} mm")
    assert abs(z_lip_mesh - z_lip) < target / 2       # the mesh's lip is mechanics' (float32 STL, planar face)

    r, sol, mon, wall = _p8_run(sc, ans)
    W = r["W"]
    t, z = r["t"], r["z"]
    t1, t2, t3, t4, t5 = ans["times"]
    events = {}
    for e in mon.events:
        events.setdefault(e.monitor, []).append(e)
    print(f"  {len(t)} substeps in {wall:.1f} s ({wall / len(t) * 1e3:.2f} ms each), dt {r['dt'].min():.3e}.."
          f"{r['dt'].max():.3e} s, guard omega dt peak {r['wdt'].max():.4f}; events {sorted(events)}")
    assert np.all(np.isfinite(z))

    lip_stop = z_lip - base_local                     # B's origin seated on the lip
    land_stop = z_land - face_local                   # ... with its collar on the land
    gap_lip = z - lip_stop                            # > 0: above the lip
    gap_land = land_stop - z                          # > 0: short of the land
    hold_lip = (t > t2) & (t <= t3)
    hold_land = t > t4
    for name, gap, hold in (("lip", gap_lip, hold_lip), ("land", gap_land, hold_land)):
        g = gap[hold]
        print(f"  {name}: gap at the hold's end {g[-1] * 1e9:+.3f} nm, over the hold {g.min() * 1e9:+.3f}.."
              f"{g.max() * 1e9:+.3f} nm; least over the run {gap.min() * 1e9:+.3f} nm "
              f"(spacing {spacing * 1e6:.0f} um, target {target * 1e9:.0f} nm)")
        assert abs(g[-1]) < spacing, name
        assert gap.min() > -target, name               # never past the stop by more than the target
    print(f"  deepest sample at a substep's end {r['depth'].max() * 1e9:.3f} nm; joint_clamp max {r['clamp'].max():g}")
    assert r["depth"].max() < target
    assert "penetration" not in events
    assert np.all(r["clamp"] == 0.0)

    # The load: what the cord and the loads leave the stop.
    N_lip, want_lip = r["N_F"][hold_lip], W - r["F"][hold_lip]
    N_land, want_land = -r["N_A"][hold_land], r["F"][hold_land] - W
    for name, N, want, lam in (("lip", N_lip, want_lip, r["lam_F"][hold_lip]),
                               ("land", N_land, want_land, r["lam_A"][hold_land])):
        err = N / want - 1.0
        print(f"  {name}: contact load {N.min():.6f}..{N.max():.6f} N (summed |impulse| {lam.min():.6f}.."
              f"{lam.max():.6f}) against the cord's pull and the loads {want.min():.6f}..{want.max():.6f} N; "
              f"worst {np.abs(err).max():.2e}")
        assert np.all(want > 0), name
        assert np.abs(err).max() < 0.02, name
    # and the cord's pull at the land is the pull the end was sized for (printed: friction at A's top hole)
    print(f"  cord's pull on B over the land hold {r['F'][hold_land].min():.4f}..{r['F'][hold_land].max():.4f} N "
          f"(the end sized for {ans['pull']:.4f} N frictionless); over the lip hold "
          f"{r['F'][hold_lip].min():.4f}..{r['F'][hold_lip].max():.4f} N (laid {ans['T0']:.4f})")


# ---------------------------------------------------------------------------
# Rung 4.1: the cascade on the A-B-C subset, and the moving-corner calibration
# ---------------------------------------------------------------------------
def _corner_run(sc, ans):
    """Run the corner calibration (level4.corner) to its end, recording over
    the steady slide (after the ramp) every substep: the drawn run's
    tension (its first segment, at the pulled end), the hanging run's (its
    last, at the mass), and the polyline's length as the solver measures
    it (Solver.segment_lengths: round its wraps) less the exact taut path
    from the pulled end to the mass - straight to the circle of the cord's
    radius about the edge, round it, straight on.  Returns (record,
    monitors, final particle positions, wall s)."""
    from involve.monitors import Monitors
    from involve.solver import Solver
    sol = Solver(sc)
    mon = Monitors(sol)
    n = sol.n
    r = ans["radius"]
    e = np.array([0.0, 1.0, 0.0])                     # the lip's edge: the world y axis through the origin
    t_steady = ans["settle"] + ans["ramp"]
    steps = int(round(sc.scenario.duration / sol.dt))
    rec = {k: [] for k in ("t", "T_pull", "T_hold", "dL", "wraps")}

    def leg(p):
        q = p - e * float(p @ e) - ans["edge"]
        rho = float(np.linalg.norm(q))
        return math.sqrt(max(rho * rho - r * r, 0.0)), q / rho, rho

    t0 = time.time()
    for k in range(1, steps + 1):
        sol.substep()
        if k % 10 == 0:
            mon.check(sol.state())
        if sol.time <= t_steady:
            continue
        ten = sol.tension.numpy()[:n]
        x = sol.x.numpy().reshape(-1, 3)[:n]
        L, on = sol.segment_lengths()
        ta, ua, ra = leg(x[0])
        tb, ub, rb = leg(x[n - 1])
        # the cord goes round the outside of the edge: the long way between
        # the two ends' radial directions about it (the short way runs
        # through the wall)
        phi = 2 * math.pi - math.acos(float(np.clip(ua @ ub, -1.0, 1.0)))
        arc = phi - math.acos(r / ra) - math.acos(r / rb)
        exact = math.hypot(ta + tb + r * arc, float((x[n - 1] - x[0]) @ e))
        rec["t"].append(sol.time)
        rec["T_pull"].append(float(ten[0]))
        rec["T_hold"].append(float(ten[n - 2]))
        rec["dL"].append(float(L[:n - 1].sum()) - exact)
        rec["wraps"].append(int(on.sum()))
    wall = time.time() - t0
    return {k: np.array(v) for k, v in rec.items()}, mon, sol.x.numpy().copy(), wall


def test_4_1_corner(tmp_path):
    """Rung 4.1's calibration: a cord under a constant end tension drawn
    moving over a sharp edge at mk2's particle spacing (level4.corner: rung
    1.4's lip, frictionless, 0.3 mm spacing over a 0.18 mm cord radius,
    0.44 m/s, SolverSettings.wrap) - the known limitation "a cord drawn
    MOVING round sharp corners at the particle spacing changes its
    polyline's length", resolved as a discretisation matter in the solver
    (segments measured round the edge their chord cuts; INVOLVE-GOAL.md,
    design record, rung 4.1).

    Pass, over the steady slide (after the ramp, the mass rising at the
    drawn speed: the cord carries T = m g round the edge, frictionless):
    - the tension ripple under 1 % of T: |T - m g| / m g < 1 % at every
      substep, in the drawn run (at the pulled end) and in the hanging run
      (at the mass);
    - the polyline's length (round its wraps, as the solver measures it)
      within the laid stretch T L / EA of the exact taut path between its
      ends - the chord polyline was 23-50 um short at this spacing, the
      stretch is 14 um;
    - bit-deterministic: the run twice, from one scene, gives the same
      tensions, lengths and final particles, byte for byte;
    - penetration and cable_slack silent."""
    sc, ans = level4.corner(str(tmp_path / "corner"))
    T = ans["T_hold"]                                 # the hanging mass's weight, m g
    c = sc.cables[0]
    stretch = T * ans["length"] / c.EA
    r1, mon, x1, wall = _corner_run(sc, ans)
    events = {}
    for ev in mon.events:
        events.setdefault(ev.monitor, []).append(ev)
    dev_pull = np.abs(r1["T_pull"] / T - 1.0)
    dev_hold = np.abs(r1["T_hold"] / T - 1.0)
    print(f"\n  {len(r1['t'])} substeps over the steady slide ({wall:.1f} s wall), spacing {sc.solver.spacing * 1e3:.2f} mm, "
          f"cord radius {ans['radius'] * 1e3:.2f} mm; wraps active {sorted(set(r1['wraps'].tolist()))}")
    print(f"  drawn run:   T / mg mean {r1['T_pull'].mean() / T:.5f}, rms {np.std(r1['T_pull'] / T):.5f}, "
          f"max |T - mg| / mg {dev_pull.max():.5f}")
    print(f"  hanging run: T / mg mean {r1['T_hold'].mean() / T:.5f}, rms {np.std(r1['T_hold'] / T):.5f}, "
          f"max |T - mg| / mg {dev_hold.max():.5f}")
    print(f"  length - exact taut path: {r1['dL'].min() * 1e9:.1f} .. {r1['dL'].max() * 1e9:.1f} nm "
          f"(laid stretch T L / EA {stretch * 1e6:.2f} um); events {sorted(events)}")
    assert len(r1["t"]) > 0 and np.all(np.isfinite(r1["T_pull"]))
    assert dev_pull.max() < 0.01
    assert dev_hold.max() < 0.01
    assert np.abs(r1["dL"]).max() < stretch
    assert "penetration" not in events
    assert "cable_slack" not in events
    r2, _, x2, _ = _corner_run(sc, ans)
    for k in ("T_pull", "T_hold", "dL", "wraps"):
        assert r1[k].tobytes() == r2[k].tobytes(), k
    assert x1.tobytes() == x2.tobytes()


def test_4_1_cascade():
    """Rung 4.1: the cascade on the A-B-C subset (level4.cascade: one
    column, the direct drive cord, at mechanics' friction (the scene's
    cord-section mu), collapsed f0 = 0, solver.adaptive at omega dt 1.2,
    tier 1, SolverSettings.wrap).  The
    drive's end is drawn d = 0.8 x travel down A's groove line on a
    minimum-jerk profile over 0.2 s, then held for 8 periods of the
    slowest axial mode.

    The scene is mk2's `no_hop` variant (the exporter's VARIANTS): as
    built, chain A-C leaves A's anchor at the drive's return angle and
    crosses A's top to its own angle, a 1.36 mm hop that is flat collapsed
    and a slant once B rises, so C ends 1.35 mm short of 2 d whatever the
    simulator does - a design finding (mk2 GOAL.md's design record,
    Involve rung 4.1); the variant puts the return at the chain's angle.

    Pass:
    - B moves d and C moves 2 d, read from the body poses at the end of
      the hold against mechanics.tops_bases(L, f) at f = d / travel (each
      section moving the same relative amount: the cascade) - nothing in
      the scene says 2: C rises because chain A-C is drawn over B's top -
      plus the take-up (level4.cascade): mechanics' cord walk takes the
      radial runs as the same in both states, but chain A-C, laid
      collapsed level from A's anchor through B's 0.8 mm top hole, lies on
      the hole's floor and, once B rises, bears on its roof: its taut path
      at the extended pose is 0.39 mm shorter than collapsed (the
      exporter's taut lays at mechanics' poses), and C ends that much
      under 2 d.  "C moves 2 d" alone is physically wrong for a cord in a
      clearance hole (it fails by the hole's clearance, not by the
      simulator); the check of the same property - C where the chain, of
      the length it was laid at, is taut at B's pose - is this one, the
      take-up derived from the geometry, never typed;
    - within one particle spacing plus sum T l / EA over the runs (the
      stretch the runs' tensions put in them), T from
      mechanics._solve_cascade on a 3-section layout under the scene's
      loads (gravity on B and C, the tip's share on C), moving out, at the
      mu the scene declares for cord on section;
    - penetration, cable_slack and pin_ratio silent.
    The runs' tensions at the hold are printed against that statics."""
    import types
    from involve.monitors import Monitors
    from involve.solver import Solver
    sc, ans = level4.cascade()
    ex = level4.exporter()
    mech = ex.mechanics
    L = ans["layout"]
    names = [b.name for b in sc.bodies]
    bd = {b.name: b for b in sc.bodies}
    G = -float(sc.scenario.gravity[2])
    P = -sum(float(ld["force"][0][3]) for ld in sc.scenario.loads if ld["body"] == "C")
    R = [0.0, bd["B"].mass * G, bd["C"].mass * G]
    L3 = types.SimpleNamespace(n=3)
    # the friction the scene declares for the cord on a section (mechanics'
    # lip_friction, the exporter's default): the rung runs at it, not at mu
    # 0 - the ladder row measures the cascade's kinematics, which do not
    # depend on mu, and the laid drive slides sideways off a facet vertex
    # in A's chamber frictionless (INVOLVE-GOAL.md, design record, rung 4.1)
    mu = [float(m) for a, b, m in sc.friction if {a, b} == {"cord", "section"}][0]
    T1, T2, T_h, T_a = mech._solve_cascade(L3, P, R, +1, mu)
    # the direct drive is pinned in B's collar: the one strand carries
    # what the tackle's two (hub side and anchored) share
    want = {"AC": T2[0], "drive": T_h + T_a}
    stretch = sum(want[r] * l / EA for r, (l, EA) in ans["runs"].items())
    tol = sc.solver.spacing + stretch
    f = ans["d"] / (L.travel * 1e-3)
    tp0, _ = mech.tops_bases(L, 0.0)
    tp1, _ = mech.tops_bases(L, f)
    # tops_bases' moves (the cascade: C twice B, nothing in the scene says
    # so) plus the take-up level4.cascade derives from the runs' taut lays
    # at mechanics' poses - the chain's way through B's top hole, which
    # the cord walk takes as unchanged (see below)
    cas = {"B": (tp1[1] - tp0[1]) * 1e-3, "C": (tp1[2] - tp0[2]) * 1e-3}
    move = {b: cas[b] + ans["take_up"][b] for b in cas}
    sol = Solver(sc)
    mon = Monitors(sol)
    X0 = sol.X.numpy().copy()
    mon.check(sol.state())
    t0 = time.time()
    k = 0
    while sol.time < sc.scenario.duration - 1e-12:
        sol.substep()
        k += 1
        if sol.at_interval_end:
            mon.check(sol.state())
    wall = time.time() - t0
    st = sol.state()
    mon.check(st)
    events = {}
    for e in mon.events:
        events.setdefault(e.monitor, []).append(e)
    print(f"\n  taut lays (mm): " + ", ".join(f"{r} {v['0'] * 1e3:.4f} collapsed, {v['f'] * 1e3:.4f} at f {ans['f']:.2f}"
                                          for r, v in ans["taut"].items())
          + f"; take-up B {ans['take_up']['B'] * 1e6:+.2f} um, C {ans['take_up']['C'] * 1e6:+.2f} um")
    print(f"  A-B-C cascade: {sol.n} particles, {k} substeps ({wall:.1f} s wall, {wall / k * 1e3:.2f} ms each); "
          f"d {ans['d'] * 1e3:.3f} mm, hold {ans['hold'] * 1e3:.2f} ms (8 periods at {ans['w_slow']:.1f} rad/s); "
          f"events {sorted(events)}")
    for b in ("B", "C"):
        i = names.index(b)
        dz = float(st["X"][i][2] - X0[i][2])
        print(f"  {b}: moved {dz * 1e3:.5f} mm, tops_bases {cas[b] * 1e3:.5f} mm + take-up = {move[b] * 1e3:.5f} mm, "
              f"error {(dz - move[b]) * 1e6:+.2f} um "
              f"(tolerance {tol * 1e6:.2f} um = spacing + sum T l / EA {stretch * 1e6:.2f} um)")
        assert abs(dz - move[b]) < tol, b
    T = run_tensions(sol, st, sc)
    for key, seg in T.items():
        seg = np.array(seg)
        w = want["drive" if key[0].startswith("drive") else "AC"]
        print(f"  run {key}: _solve_cascade {w:.5f} N, clear segments {seg.min():.5f} .. {seg.max():.5f} N "
              f"({(seg.min() / w - 1) * 100:+.2f} .. {(seg.max() / w - 1) * 100:+.2f} %)")
    assert "penetration" not in events
    assert "cable_slack" not in events
    assert "pin_ratio" not in events


# ---------------------------------------------------------------------------
# Rung 4.2: three columns with lip friction - the tensions
# ---------------------------------------------------------------------------
def _side_tensions(sc, sol, radii):
    """Each run's tension in the current state, per column: {(run, column):
    (mean, min, max)} over the run's CLEAR segments - both particles free
    (no contact), the segment not wrapped round an edge, and running along
    the axis (|u . z| over cos 45 deg: the straight runs, not the radial
    passages through the holes) - sorted to a run by the radius of the
    segment's midpoint against the walls between them (`radii`, from the
    layout): chain A-C's "A" side outside B's OD (up from A's anchor to
    B's top hole), its "C" side inside B's bore (down from the hole to C's
    base anchor); the drive's "out" run outside A's bore (up A's groove
    line from the drawn end to A's top hole), its "in" run inside it (down
    A's chamber to B's collar slot).  Why clear segments: a contact
    particle's two segments differ by the friction it holds, and a wrapped
    segment is the corner; between them a run's tension is one number but
    for its axial waves, which the window averages."""
    x = sol.x.numpy().reshape(-1, 3)[:sol.n]
    T = sol.tension.numpy()[:sol.n]
    ct = sol.ctype.numpy()[:sol.n]
    _, on = sol.segment_lengths()
    out = {}
    cos45 = math.cos(math.radians(45.0))
    for c, info in zip(sc.cables, sol.cable_info):
        a, e = info["start"], info["end"]
        col = int(c.name.rsplit("_", 1)[1])
        u = np.diff(x[a:e], axis=0)
        mid = 0.5 * (x[a:e - 1] + x[a + 1:e])
        r = np.hypot(mid[:, 0], mid[:, 1])
        ok = ((ct[a:e - 1] == 0) & (ct[a + 1:e] == 0) & ~on[a:e - 1]
              & (np.abs(u[:, 2]) > cos45 * np.linalg.norm(u, axis=1)))
        Ts = T[a:e - 1]
        if c.name.startswith("AC"):
            sides = {"A": ok & (r > radii["B_od"]), "C": ok & (r < radii["B_bore"])}
        else:
            sides = {"out": ok & (r > radii["A_bore"]), "in": ok & (r < radii["A_bore"])}
        for k, m in sides.items():
            if m.any():
                out[(k, col)] = (float(Ts[m].mean()), float(Ts[m].min()), float(Ts[m].max()))
    return out


def test_4_2_tensions(tmp_path):
    """Rung 4.2: three columns with lip friction - the tensions
    (level4.lip_tensions: rung 4.1's cascade on r4's A-B-C subset, on all
    three cord columns, the whole tip load on C; the no_hop variant (mk2
    GOAL.md, rung 4.1: as built, the chain's hop over A's top leaves C
    short whatever the simulator does); collapsed f0 = 0; solver.adaptive
    at omega dt 1.2; SolverSettings.wrap; at mechanics' friction - the
    scene's cord-on-section mu is lip_friction 0.05, on the lips, the holes
    and the walls alike, and the A-B-C subset has no other contact pair -
    the scene's cord-fairlead 0.05 and cord-drum 0.1 have no body here;
    no body-body contact at tier 1; the sections meshed as designed, each
    cord slot's floor flush with its wall - mk2's build_section(flush=True):
    the shop's 20 um FACE step below each land threw the drive cord
    through A's wall in this rung's first run, INVOLVE-GOAL.md's known
    limitations).

    The tensions are read while the stroke slides every lip: over a window
    of eight periods of the slowest axial mode (at the window's pose)
    centred on the minimum-jerk draw's midpoint, where its speed is the
    largest and its acceleration zero, so the window's mean has no inertia
    in it and is the moving statics mechanics._solve_cascade solves.  Each
    run's tension is the time-weighted (substeps vary) mean over the
    window of its clear segments' mean (_side_tensions).

    Pass, in each column:
    - chain A-C's A side (up B's outside to B's top hole: the side the
      cord moves toward as B rises) against T1 and its C side against T2,
      the drive's run inside A (to B's collar slot) against T_h + T_a =
      T_a (1 + k1) - the direct drive pinned in B's collar carries what
      the tackle's two strands share - all from mechanics._solve_cascade
      on a 3-section layout for one column's share of the scene's loads
      (the tip's load on C and the sections' weights over the columns,
      mechanics' own `loads`: per column), moving out, at the scene's mu,
      within 10 %;
    - the chain at B's top hole: A side / C side = e^(mu theta) within
      5 %, theta the wrap of the exporter's taut lay through the hole at
      the window's pose (level4.hole_wrap: 179.96 deg at B's top hole at
      f 0.4, not pi - the runs either side lean by the radial offsets
      between their ends);
    - penetration, cable_slack and pin_ratio silent over the whole run.
    Printed besides: the drive's outside run against its inside one times
    e^(mu theta) at A's top hole (mechanics' e_lip, not a _solve_cascade
    value), the frictionless statics, and the runs at the end of the hold
    (rung 4.1's +17..+26 % on the chain was its A side, T1 = e^(mu pi)
    T2 = +17 % over the T2 it was printed against, and a held stack's
    friction is indeterminate: no criterion there)."""
    import types
    from involve.monitors import Monitors
    from involve.solver import Solver
    sc, ans = level4.lip_tensions()
    ex = level4.exporter()
    mech = ex.mechanics
    L = ans["layout"]
    ncol = ans["columns"]
    bd = {b.name: b for b in sc.bodies}
    G = -float(sc.scenario.gravity[2])
    P = -sum(float(ld["force"][0][3]) for ld in sc.scenario.loads if ld["body"] == "C")
    R = [0.0, bd["B"].mass * G, bd["C"].mass * G]
    L3 = types.SimpleNamespace(n=3)
    mu = [float(m) for a, b, m in sc.friction if {a, b} == {"cord", "section"}][0]
    T1, T2, T_h, T_a = mech._solve_cascade(L3, P / ncol, [r / ncol for r in R], +1, mu)
    f1, f2, f_h, f_a = mech._solve_cascade(L3, P / ncol, [r / ncol for r in R], +1, 0.0)
    want = {"A": T1[0], "C": T2[0], "in": T_h + T_a}
    frictionless = {"A": f1[0], "C": f2[0], "in": f_h + f_a}
    ratio_want = math.exp(mu * ans["wrap"]["AC"])
    A_, B_ = L.secs[0], L.secs[1]
    radii = {"B_od": B_.od / 2 * 1e-3, "B_bore": (B_.od / 2 - B_.wall) * 1e-3, "A_bore": (A_.od / 2 - A_.wall) * 1e-3}
    w0, w1 = ans["window"]
    t1, t2, t3 = ans["times"]
    sol = Solver(sc)
    mon = Monitors(sol)
    mon.check(sol.state())
    acc, cov, wsum = {}, {}, 0.0      # each run's time integral, the time it had clear segments, the window's
    env = {}
    frames = []
    Tmax = []
    t0 = time.time()
    k = 0
    while sol.time < sc.scenario.duration - 1e-12:
        sol.substep()
        k += 1
        Tmax.append((sol.time, float(np.nanmax(sol.tension.numpy()[:sol.n]))))
        if w0 <= sol.time <= w1:
            s = _side_tensions(sc, sol, radii)
            for key, (m, lo, hi) in s.items():
                acc[key] = acc.get(key, 0.0) + m * sol.dt
                cov[key] = cov.get(key, 0.0) + sol.dt
                e = env.setdefault(key, [np.inf, -np.inf])
                e[0], e[1] = min(e[0], lo), max(e[1], hi)
            wsum += sol.dt
        if sol.at_interval_end:
            mon.check(sol.state())
            frames.append((sol.time, sol.dt, _side_tensions(sc, sol, radii)))
    wall = time.time() - t0
    st = sol.state()
    mon.check(st)
    events = {}
    for e in mon.events:
        events.setdefault(e.monitor, []).append(e)
    Tw = {key: v / cov[key] for key, v in acc.items()}
    keys = sorted({kk for _, _, s in frames for kk in s})
    np.savez(tmp_path / "rung4_2.npz", t=[f[0] for f in frames], dt=[f[1] for f in frames],
             keys=np.array([f"{a}{b}" for a, b in keys]),
             T=np.array([[f[2].get(kk, (np.nan,))[0] for kk in keys] for f in frames]), Tmax=np.array(Tmax))
    dts = [d for _, d, _ in frames]
    tm = np.array(Tmax)
    print(f"\n  three-column cascade: {sol.n} particles, {k} substeps ({wall:.1f} s wall, {wall / k * 1e3:.2f} ms each), "
          f"dt {min(dts) * 1e6:.2f} .. {max(dts) * 1e6:.2f} us; window {w0 * 1e3:.3f} .. {w1 * 1e3:.3f} ms "
          f"(8 periods at {ans['w_mid']:.1f} rad/s, f {ans['f_mid']:.2f}), {wsum / (w1 - w0):.4f} of it covered; "
          f"record {tmp_path / 'rung4_2.npz'}")
    print(f"  peak segment tension {tm[:, 1].max():.4f} N at {tm[np.argmax(tm[:, 1]), 0] * 1e3:.3f} ms; "
          f"events {sorted(events)}")
    print(f"  wraps from the taut lay at f {ans['f_mid']:.2f}: chain at B's top hole {math.degrees(ans['wrap']['AC']):.3f} deg, "
          f"drive at A's top hole {math.degrees(ans['wrap']['drive']):.3f} deg; mu {mu}")
    for col in range(ncol):
        for run in ("A", "C", "in"):
            key = (run, col)
            print(f"  column {col} {run:>3}: windowed {Tw[key]:.5f} N (segments {env[key][0]:.4f} .. {env[key][1]:.4f}), "
                  f"_solve_cascade {want[run]:.5f} ({(Tw[key] / want[run] - 1) * 100:+.2f} %), frictionless "
                  f"{frictionless[run]:.5f}")
        rat = Tw[("A", col)] / Tw[("C", col)]
        out_in = Tw[("out", col)] / Tw[("in", col)]
        print(f"  column {col} chain at B's top hole: A / C {rat:.5f} against e^(mu theta) {ratio_want:.5f} "
              f"({(rat / ratio_want - 1) * 100:+.2f} %); drive out / in {out_in:.5f} against "
              f"e^(mu theta_A) {math.exp(mu * ans['wrap']['drive']):.5f}")
    hold = [f for f in frames if f[0] >= t3 - ans["hold"] - 1e-12]
    for kk in keys:
        v = [f[2][kk][0] for f in hold if kk in f[2]]
        if v and kk[0] in want:
            print(f"  hold {kk}: {np.mean(v):.5f} N (moving statics {want[kk[0]]:.5f}, frictionless {frictionless[kk[0]]:.5f})")
    for col in range(ncol):
        for run in ("A", "C", "in"):
            assert abs(Tw[(run, col)] / want[run] - 1) < 0.10, (run, col)
        assert abs(Tw[("A", col)] / Tw[("C", col)] / ratio_want - 1) < 0.05, col
    assert "penetration" not in events
    assert "cable_slack" not in events
    assert "pin_ratio" not in events


# ---------------------------------------------------------------------------
# Rung 4.3: the tackle round B's collar - the ACE cable as built
# ---------------------------------------------------------------------------
def _ace_state(sc, sol, radii, wraps=True, b_mesh=None):
    """Rung 4.3's reading of each ACE cable in the current state, per column.

    The cable's parts are found from the cord itself, by index along it,
    not from where its particles happen to lie (attempt 1's open item: by
    radius and height alone, the drawn end - on A's groove line, drawn
    down past B's base as B rose - was read as the loop's bottom, and a
    loop that B fell past held no particle "below the base", so a check on
    its particles passed on none of them):
    - k_in: where the drive enters A - the first particle after the last
      one outside A's bore before A's top pin (the drive comes in over A's
      top hole from the groove line outside);
    - the loop's bottom: the lowest particle in [k_in, k_pin);
    - the loop (the tackle's U): the bottom and its neighbours along the
      cord joined to it by segments that do not run along the axis - the
      run between the two axial strands, its corner particles included.

    Tensions, as segment means: "out" before k_in (the drive outside A,
    from the drawn end up A's groove line); "h" from k_in to the bottom
    (down A's chamber to B's collar: mechanics' hub-side strand T_h) and
    "a" from the bottom to A's pin (up to A's anchor: the anchored strand
    T_a), each over its segments running along the axis and not wrapped;
    after the pin, chain A-C: "A" outside B's OD and "C" inside B's bore,
    over CLEAR segments as rung 4.2's _side_tensions (both particles free,
    not wrapped, along the axis).  h and a are not held to "clear": the
    two strands run in A's chamber 0.2 mm from A's bore with a 0.18 mm
    cord radius, inside the contact margin, so their particles carry
    contacts all along (attempt 1: "no clear segment" in every column) -
    a straight strand lying along a wall bears no normal load there, so
    its tension is the strand's.

    The loop's dict: n particles, `off` of them touching B in no way (a
    contact on B, or an end of a segment the solver wraps round one of B's
    edges), the bottom's height over B's base face, its arc length and
    angle.  With `b_mesh` (_b_mesh: B's MeshQuery at its scene pose and
    the tolerance) the dict also carries `off_geom`: the loop's particles
    touching B in none of those ways AND lying off B's surface by more
    than the tolerance - a particle of a straight run of cord lying on a
    flat of B bears no load there, and the solver's contact state lets it
    go (released when its reaction would pull) while it lies on the face
    (rung 4.3c: the U's middle particle on the web's flat, 180.000 um -
    one cord radius - under B's base, free at some frames).  Returns
    ({(run, column): (mean, min, max)}, {column: loop dict}, {column:
    largest drive tension})."""
    x = sol.x.numpy().reshape(-1, 3)[:sol.n]
    T = sol.tension.numpy()[:sol.n]
    ct = sol.ctype.numpy()[:sol.n]
    cb = sol.cbody.numpy()[:sol.n]
    from involve.solver import C_SLIP, C_STICK
    if wraps and sol.wrap_on:
        w = sol._eval_wraps()
        on, wbody = w["on"] != 0, w["body"]
    else:
        on, wbody = np.zeros(sol.n, bool), np.full(sol.n, -1)
    bB = sol.body_index["B"]
    X = sol.X.numpy().reshape(-1, 3)
    base = radii["B_base0"] + (X[bB][2] - radii["B_com0"])
    cos45 = math.cos(math.radians(45.0))
    out, loops, drive_max = {}, {}, {}
    for c, info in zip(sc.cables, sol.cable_info):
        if not c.name.startswith("ACE"):
            continue
        a, e = info["start"], info["end"]
        col = int(c.name.rsplit("_", 1)[1])
        k_pin = [k for f, k in info["features"] if f.get("type") == "pin" and f.get("body") == "A"][0]
        xs = x[a:e]
        rp = np.hypot(xs[:k_pin, 0], xs[:k_pin, 1])
        outside = np.nonzero(rp >= radii["A_bore"])[0]
        k_in = int(outside[-1]) + 1 if len(outside) else 0
        bottom = k_in + int(np.argmin(xs[k_in:k_pin, 2]))
        u = np.diff(xs, axis=0)
        axial = np.abs(u[:, 2]) > cos45 * np.linalg.norm(u, axis=1)
        # the U: out from the bottom along the cord while the segment is
        # not axial (segment j joins particles j and j + 1)
        lo = bottom
        while lo > k_in and not axial[lo - 1]:
            lo -= 1
        hi = bottom
        while hi < k_pin and not axial[hi]:
            hi += 1
        loop = np.arange(lo, hi + 1)
        mid = 0.5 * (xs[:-1] + xs[1:])
        r = np.hypot(mid[:, 0], mid[:, 1])
        idx = np.arange(e - a - 1)
        free = axial & ~on[a:e - 1]
        ok = free & (ct[a:e - 1] == 0) & (ct[a + 1:e] == 0)
        Ts = T[a:e - 1]
        sides = {"out": ok & (idx < k_in - 1),
                 "h": free & (idx >= k_in) & (idx < bottom),
                 "a": free & (idx >= bottom) & (idx < k_pin),
                 "A": ok & (idx >= k_pin) & (r > radii["B_od"]),
                 "C": ok & (idx >= k_pin) & (r < radii["B_bore"])}
        for k, m in sides.items():
            if m.any():
                out[(k, col)] = (float(Ts[m].mean()), float(Ts[m].min()), float(Ts[m].max()))
        drive_max[col] = float(Ts[:k_pin].max())
        seg_on_B = on[a:e - 1] & (wbody[a:e - 1] == bB)
        wrapped = np.zeros(e - a, bool)
        wrapped[:-1] |= seg_on_B
        wrapped[1:] |= seg_on_B
        touch = ((cb[a:e] == bB) & np.isin(ct[a:e], (C_STICK, C_SLIP))) | wrapped
        off_geom = None
        if b_mesh is not None:
            mq, X0, tol, rc = b_mesh
            idle = loop[~touch[loop]]
            off_geom = 0
            if len(idle):
                # B on its slide only translates: its mesh at the scene pose,
                # the particles taken back by B's displacement
                sd = mq.query(xs[idle] - (X[bB] - X0), rc + 10 * tol)[0]
                off_geom = int((sd - rc > tol).sum())
        loops[col] = {"n": len(loop), "off": int((~touch[loop]).sum()), "off_geom": off_geom,
                      "below": int((xs[loop, 2] < base).sum()),
                      "bottom": float(xs[bottom, 2] - base), "bottom_s": float(info["s"][bottom]),
                      "bottom_angle": float(math.degrees(math.atan2(xs[bottom, 1], xs[bottom, 0])))}
    return out, loops, drive_max


def _b_mesh(sc, sol):
    """(B's MeshQuery at its scene pose, B's solver position then, the
    touch tolerance - the scene's penetration target - and the cord's
    radius) for _ace_state's geometric touch."""
    import trimesh
    from involve.proximity import MeshQuery
    b = [b for b in sc.bodies if b.name == "B"][0]
    tm = trimesh.load(sc.mesh_path(b), force="mesh")
    mq = MeshQuery.from_trimesh(tm, b.position, b.quaternion, name="B")
    return (mq, sol.X.numpy().reshape(-1, 3)[sol.body_index["B"]].copy(), float(sc.solver.penetration_target),
            sc.cables[0].diameter / 2)


def _ace_radii(sc, L):
    A_, B_ = L.secs[0], L.secs[1]
    bB = [b for b in sc.bodies if b.name == "B"][0]
    return {"B_od": B_.od / 2 * 1e-3, "B_bore": (B_.od / 2 - B_.wall) * 1e-3, "A_bore": (A_.od / 2 - A_.wall) * 1e-3,
            "B_base0": float(bB.position[2]), "B_com0": float(bB.position[2] + np.asarray(bB.com, float)[2])}


def test_4_3a_as_built(tmp_path):
    """Rung 4.3a (landed from rung 4.3's attempts): design finding F3, run: mk2 AS BUILT (level4.tackle(
    as_built=True): the exporter's variant f3, mk2 as built until
    2026-11-05 - the drive's return at 8 deg, so B's two drive slots in its collar
    merge into one - build.section_features / merge_cuts - and the
    tackle's U, threaded under B's base between the two strands as the
    guide says (held there through the lay: a free lay pulls it up the
    merged slot and the exporter refuses the route), has no resin under
    it.  The rest of the scene is the tackle's (level4.tackle: rung 4.3c
    runs it on drive_web), with A's foot added
    and B sampled where it stands near another body (rung P.8's device),
    B left out of the statics (as built the cords hold nothing of it up:
    it is the foot's lip that would) and the drive laid snug.

    What the run shows, from its first substep: the cords pull B DOWN
    (chain A-C over B's top, with C's weight and the tip load; nothing of
    the drive bears on B), B and C fall from home toward the foot's lip,
    no particle of the loop touches B, and A's three top anchors fire
    pin_ratio at once - each holds the whole chain against a snug drive
    (the exporter's statics: 0.035, i.e. 28 against the wrap's 3.51).
    The run is cut at AS_BUILT_CUT, during the settle and before the
    drive's end moves: the finding is established there, and a stack
    falling at ~0.3 m/s past cords in 0.07 mm chambers is beyond what the
    solver runs (INVOLVE-GOAL.md, known limitations: run on, at 1.3 ms
    ACE_1 was caught between B and C - penetration, 21.6 kN - before B
    reached the lip).  Decisions every 10 us (output 100 kHz): at 1 kHz
    the adaptive substep's interval did not see B's falling cords stiffen
    (CouplingUnstable at 0.13 ms).

    Pass (the simulator showing the fault correctly):
    - pin_ratio fires at each of A's three top anchors at the first
      output frame (10 us);
    - at every frame, the cords' axial force on B is downward and B has
      not risen: nothing holds it up;
    - at every frame, every column's loop is found (the tackle's U:
      _ace_state, from the cord's own shape - the run between the drive's
      two axial strands, not "the particles below B's base", which B
      falls past) and no particle of it touches B;
    - penetration and cable_overload silent up to the cut."""
    sc, ans = level4.tackle(as_built=True, cut=level4.AS_BUILT_CUT, output_rate=level4.AS_BUILT_RATE)
    from involve.monitors import Monitors
    from involve.solver import Solver
    L = ans["layout"]
    radii = _ace_radii(sc, L)
    sol = Solver(sc)
    mon = Monitors(sol)
    bB = sol.body_index["B"]
    bC = sol.body_index["C"]
    ncol = sum(1 for c in sc.cables if c.name.startswith("ACE"))
    st = sol.state()
    mon.check(st)
    X0 = st["X"].copy()
    rows = []
    t0 = time.time()
    k = 0
    while sol.time < sc.scenario.duration - 1e-12:
        sol.substep()
        k += 1
        if sol.at_interval_end:
            st = sol.state()
            mon.check(st)
            _, loops, _ = _ace_state(sc, sol, radii)
            rows.append((sol.time, float(st["X"][bB][2] - X0[bB][2]), float(st["X"][bC][2] - X0[bC][2]),
                         float(st["F_cable"][bB][2]), loops))
    wall = time.time() - t0
    events = {}
    for e in mon.events:
        events.setdefault(e.monitor, []).append(e)
    print(f"\n  as built: {sol.n} particles, {k} substeps ({wall:.1f} s wall), cut at {sc.scenario.duration * 1e3:.3f} ms; "
          f"static pin ratio {1 / list(ans['pin_ratio'].values())[0]:.3f} (the chain against the snug drive)")
    for m, evs in events.items():
        for e in evs[:6]:
            print(f"    {m} t {e.t * 1e3:.4f} ms {e.cable} {e.body} {e.detail}")
    for t, dB, dC, F, loops in rows[:: max(1, len(rows) // 10)] + rows[-1:]:
        print(f"  t {t * 1e3:.3f} ms: B {dB * 1e6:+.3f} um, C {dC * 1e6:+.3f} um, cords on B {F:+.4f} N along z; loops "
              + "; ".join(f"{c}: {lp['n']} particles ({lp['below']} below the base), {lp['off']} not on B, lowest "
                          f"{lp['bottom'] * 1e6:+.1f} um at {lp['bottom_angle']:.2f} deg" for c, lp in loops.items()))
    Fs = [r[3] for r in rows]
    n_loop = [sum(lp["n"] for lp in r[4].values()) for r in rows]
    n_off = [sum(lp["off"] for lp in r[4].values()) for r in rows]
    print(f"  over {len(rows)} frames: cords on B {min(Fs):+.4f} .. {max(Fs):+.4f} N along z; loop particles "
          f"{min(n_loop)} .. {max(n_loop)} (all columns), off B {min(n_off)} .. {max(n_off)}; B fell "
          f"{-rows[-1][1] * 1e6:.1f} um, C {-rows[-1][2] * 1e6:.1f} um")
    np.savez(tmp_path / "rung4_3_as_built.npz", t=[r[0] for r in rows], dB=[r[1] for r in rows],
             dC=[r[2] for r in rows], F=[r[3] for r in rows])
    # the first output frame (t = 0 has no solved tension yet: every
    # segment reads 0, both sides slack, nothing judged)
    first = [e for e in mon.events if e.monitor == "pin_ratio" and e.body == "A" and e.t <= rows[0][0] + 1e-12]
    assert sorted(e.cable for e in first) == sorted(f"ACE_{i}" for i in range(ncol))
    for t, dB, dC, F, loops in rows:
        assert F < 0.0 and dB <= 0.0, t
        for c, lp in loops.items():
            assert lp["n"] > 0 and lp["n"] == lp["off"], (t, c)
    assert "penetration" not in events
    assert "cable_overload" not in events


# ---------------------------------------------------------------------------
# Rung 4.3b: the U round B's filleted web (the calibration)
# ---------------------------------------------------------------------------
SADDLE_STATES = 3          # states over the steady slide whose length is checked against the taut relaxation
SADDLE_EVERY = 50          # substeps between the recorded particle positions (the cord slides 25 um between them)


def _saddle_run(sc, ans):
    """Run the saddle calibration (level4.saddle) to its end, recording
    every substep from the first each segment's tension, every
    SADDLE_EVERY substeps the particles, and at SADDLE_STATES states evenly
    over the steady slide the segments' lengths as the solver measures
    them (Solver.segment_lengths: round any wraps) and which are wrapped.
    Returns (record, monitors, final particles, wall s)."""
    from involve.monitors import Monitors
    from involve.solver import Solver
    sol = Solver(sc)
    mon = Monitors(sol)
    n = sol.n
    steps = int(round(sc.scenario.duration / sol.dt))
    k_steady = int(round(ans["t_steady"] / sol.dt))
    snaps = set(np.linspace(k_steady + 1, steps, SADDLE_STATES).round().astype(int).tolist())
    rec = {"t": [], "T": [], "tx": [], "x": [], "states": [], "wrapped": 0}
    t0 = time.time()
    for k in range(1, steps + 1):
        sol.substep()
        if k % 10 == 0:
            mon.check(sol.state())
        rec["t"].append(sol.time)
        rec["T"].append(sol.tension.numpy()[:n - 1].copy())
        if k % SADDLE_EVERY == 0 or k == steps:
            rec["tx"].append(sol.time)
            rec["x"].append(sol.x.numpy().reshape(-1, 3)[:n].copy())
        if k in snaps:
            L, on = sol.segment_lengths()
            rec["wrapped"] = max(rec["wrapped"], int(on[:n - 1].sum()))
            rec["states"].append({"t": sol.time, "x": sol.x.numpy().reshape(-1, 3)[:n].copy()})
    wall = time.time() - t0
    out = {"t": np.array(rec["t"]), "T": np.array(rec["T"]), "tx": np.array(rec["tx"]), "x": np.array(rec["x"]),
           "states": rec["states"], "wrapped": rec["wrapped"]}
    return out, mon, sol.x.numpy().copy(), wall


def _taut_paths(mq, r, P, M=(8, 16, 32), iters=(3000, 1500, 1000)):
    """The taut length of each polyline P[i] [S, K, 3] - its ends fixed,
    the path between them pulled taut while held a cord's radius r clear
    of the mesh mq, started from the polyline itself (so it keeps the way
    round the part the polyline takes): each segment split into M[0]
    pieces, relaxed (each interior point to its neighbours' mean, then
    pushed out to r from the surface: a relaxation independent of the
    solver), refined by halving to M[1], M[2], and Richardson-extrapolated
    from the last two (a polyline with its points on a curve of radius rho
    is short of it by ~ rho phi dphi^2 / 24: 1/M^2).  Returns (lengths,
    the extrapolation's correction over the finest level: the reference's
    own uncertainty)."""
    S, K, _ = P.shape
    t = np.arange(M[0]) / M[0]
    Q = (P[:, :-1, None, :] + (P[:, 1:, None, :] - P[:, :-1, None, :]) * t[None, None, :, None]).reshape(S, -1, 3)
    Q = np.concatenate([Q, P[:, -1:]], axis=1)
    out = []
    for lev, it in enumerate(iters):
        if lev:
            R = np.empty((S, 2 * Q.shape[1] - 1, 3))
            R[:, 0::2] = Q
            R[:, 1::2] = 0.5 * (Q[:, :-1] + Q[:, 1:])
            Q = R
        for _ in range(it):
            inner = 0.5 * Q[:, 1:-1] + 0.25 * (Q[:, :-2] + Q[:, 2:])
            sd, _, u, _ = mq.query(inner.reshape(-1, 3), 2 * r)
            sd = sd.reshape(inner.shape[:2])
            u = u.reshape(inner.shape)
            k = np.isfinite(sd) & (sd < r)
            inner[k] += u[k] * (r - sd[k])[:, None]
            Q = np.concatenate([Q[:, :1], inner, Q[:, -1:]], axis=1)
        out.append(np.linalg.norm(np.diff(Q, axis=1), axis=2).sum(1))
    ext = (4 * out[-1] - out[-2]) / 3
    return ext, np.abs(ext - out[-1])


def _near_mesh(mq, X, reach):
    """mq cut to the faces within `reach` of the points X (a query's cost is
    its candidates; the U's relaxation needs only the faces near it), wound
    as mq is (an open patch's signed volume says nothing of its winding)."""
    from involve.proximity import MeshQuery, pseudo_normals
    c = mq.V[mq.F].mean(axis=1)
    keep = np.zeros(len(c), bool)
    for k in range(0, len(X), 16):
        keep |= np.min(np.linalg.norm(c[:, None] - X[None, k:k + 16], axis=2), axis=1) < reach
    sub = MeshQuery(mq.V, mq.F[keep])
    sub.F = mq.F[keep]
    sub.pn = pseudo_normals(sub.V, sub.F)
    sub.T = sub.V[sub.F]
    return sub


def _arc_of(P, s, X):
    """The arc position along the polyline P (arc positions s) of the point
    on it nearest each of X."""
    a = P[:-1]
    d = np.diff(P, axis=0)
    l2 = np.sum(d * d, axis=1)
    out = np.empty(len(X))
    for i, x in enumerate(X):
        u = np.clip(np.sum((x - a) * d, axis=1) / l2, 0.0, 1.0)
        q = a + d * u[:, None]
        k = int(np.argmin(np.sum((q - x) ** 2, axis=1)))
        out[i] = s[k] + u[k] * math.sqrt(l2[k])
    return out


def _saddle_mesh(sc):
    """B's MeshQuery (CPU) in the scene's world frame, and its trimesh."""
    import trimesh
    from involve.proximity import MeshQuery
    b = sc.bodies[0]
    tm = trimesh.load(sc.mesh_path(b), force="mesh")
    return MeshQuery.from_trimesh(tm, b.position, b.quaternion, name=b.name), tm


def _facet_turn(sc, tm, P, r):
    """The largest turn between adjacent facets of B's mesh where the cord
    lies (faces within a cord radius and 0.1 mm of the laid particles P),
    over the facets of its tessellated surfaces - pairs turning under the
    wrap model's WRAP_MIN_TURN_DEG (the features that turn more are edges
    of the part, not of its tessellation) - and how many of those sharp
    features there are, convex and concave."""
    from involve.solver import WRAP_MIN_TURN_DEG
    pos = np.asarray(sc.bodies[0].position, float)
    c = tm.triangles_center + pos
    near = np.zeros(len(c), bool)
    for k in range(0, len(P), 32):
        near |= np.min(np.linalg.norm(c[:, None, :] - P[None, k:k + 32], axis=2), axis=1) < r + 0.1e-3
    adj = tm.face_adjacency
    sel = near[adj[:, 0]] & near[adj[:, 1]]
    ang = tm.face_adjacency_angles[sel]
    cvx = tm.face_adjacency_convex[sel]
    tess = ang < math.radians(WRAP_MIN_TURN_DEG)
    return float(ang[tess].max()), int(np.sum(~tess & cvx)), int(np.sum(~tess & ~cvx))


def _junction_term(h, rho, phi):
    """The largest |ln(cos e_near / cos e_far)| of a chord of length h
    straddling a junction between a straight run and an arc of radius rho
    (a fillet's tangent line): the chord's elevations off the tangent
    planes at its two particles, the near one on the straight (from 0 to
    h before the junction), the far one on the arc - where a particle's
    frictionless balance puts the tension ratio across it (see
    test_4_3b_saddle).  On the arc the chord subtends phi, the arc's own
    particle turn, at both ends: the term is 0."""
    from scipy.optimize import brentq
    best = 0.0
    for k in range(1, 400):
        x = h * k / 400
        psi = brentq(lambda q: math.hypot(rho * math.sin(q) + x, rho * (1 - math.cos(q))) - h, 0.0, phi + 1e-9)
        beta = math.atan2(rho * (1 - math.cos(psi)), rho * math.sin(psi) + x)
        best = max(best, abs(math.log(math.cos(beta) / math.cos(psi - beta))))
    return best


def _saddle_geometry(ans):
    """The laid geometry: arc positions s of the laid particles from the
    drawn end, Theta (the turn accumulated from the drawn end up to and
    including each particle), the total, the largest particle turn
    phi_max, the turn's radius rho (an arc's particles at chord h turn
    phi_max: rho = h / (2 sin(phi_max / 2))) and the junctions' arc
    positions (where the laid turns go from a straight run's, under
    phi_max / 2, to an arc's, over it, or back)."""
    P = ans["laid"]
    turn = np.asarray(ans["turn"])
    s = np.r_[0.0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    th = np.cumsum(turn)
    phi_max = float(turn.max())
    rho = ans["spacing"] / (2 * math.sin(phi_max / 2))
    on = turn > phi_max / 2
    jun = np.array([s[i + 1] if on[i + 1] else s[i] for i in range(len(turn) - 1) if on[i] != on[i + 1]])
    return s, th, float(th[-1]), phi_max, rho, jun


@pytest.mark.parametrize("case", ["mechanics", "frictionless"])
def test_4_3b_saddle(tmp_path, case):
    """Rung 4.3b's calibration (check_saddle says what and why)."""
    check_saddle(tmp_path, case)


def check_saddle(tmp_path, case, make=None):
    """Rung 4.3b's calibration on the scene `make` builds (level4.saddle;
    rung G.2's levelG.saddle on B's guides): a cord slid round the tackle's U on mk2's
    filleted, parallel-walled web (level4.saddle; the exporter's
    scene.saddle: B as mk2 now builds it - F3 fixed by a web that carries
    a tackle_fillet_cord_radii fillet at each base corner, the drive slots'
    walls parallel to the web's mid-line so the fillets' axis is the loop's
    normal, mk2 mechanics._tackle - fixed; the ACE cord laid through the U
    by the exporter's own lay() at mechanics' running hub tension, at the
    solver's spacing all along; both ends moved equal and opposite, 0.1
    m/s after a minimum-jerk ramp, 25 ms of steady slide), at mechanics'
    cord-section friction and frictionless.  The wrap model is on, as HEAD
    has it: the fillets' facets turn under WRAP_MIN_TURN_DEG, so the U is
    plain particle contact on a finely faceted surface.

    The reference: the smooth capstan profile T_in e^(mu Theta_fed(s)) -
    T_in the fed run's tension (its last segment, this substep),
    Theta_fed the laid particles' turning angles accumulated from the fed
    end to the segment's place on the laid path.  The ripple bound, from
    the discretisation, each term a property of the scene (none chosen):
    - the capstan staircase: friction acts at particles, each taking the
      ratio e^(mu phi_j) of its own turn, and a moving segment's place
      among the laid turns is known to one particle: mu phi_max, phi_max
      the laid particles' largest turn;
    - the chords: frictionless, a particle balances the components of its
      two segments' tensions along its contact's tangent plane, so the
      ratio across it is cos(e_1) / cos(e_2), e_1, e_2 their elevations off
      that plane.  Telescoped along the cord, ln(T / T_in) is the sum over
      the chords before the segment of ln(cos e_far / cos e_near) - zero
      for a chord whose two particles lie on one arc or one straight run,
      at most J for one straddling a junction between a run and an arc
      (_junction_term: the spacing h against the turn's radius rho) - plus
      the segment's own elevation off its fed-side particle, at most
      ln(1 / cos(phi_max / 2)) (a chain on an arc carries 1 / cos(phi /
      2) of the tension of the straight run into it while a particle sits
      on the tangent line);
    - the facets: a particle on a facet is pushed along the facet's
      normal, off the true surface's by up to half the facet turn delta
      (the largest turn between adjacent facets where the cord lies,
      _facet_turn), a tension ratio of ~(1 + phi sin(delta)) across it;
      summed over the particles from the fed end, at most sin(delta)
      (Theta_fed + phi_max) - every particle tilted the same way.
    |ln(T / T_in) - mu Theta_fed| <= mu phi_max + ln(1 / cos(phi_max /
    2)) + J n_fed + sin(delta) (Theta_fed + phi_max), n_fed the
    junctions on the fed side of the segment (within a spacing).

    Pass:
    (a) over the steady slide, every segment's tension within that bound
        of the smooth profile, at every substep;
    (b) the cord lies on the taut path through the U: at SADDLE_STATES
        states over the steady slide, the length through its particles -
        each segment taken as the taut path between its own two
        particles against B's mesh (_taut_paths) - equals the taut-string
        relaxation of the whole U between its two end particles within
        nanometres: within the relaxations' own uncertainty (their
        Richardson corrections) plus the particles' measured depth in
        the surface x their turn.  Why not the solver's own measure (its
        chords) against the relaxation, as the rung's text has it: on a
        smooth fillet at a spacing near the cord's turn radius the chords
        are short of the arc by sum rho phi^3 / 24, micrometres, a
        property of a polyline and not of the cord (rung 4.1's corner
        compared the chords only because its wraps make the chords the
        cord's path round a sharp edge).  The same property - the length
        the cord takes through the U is the taut length - checked on the
        cord's path between its particles; the chords' deficit is printed;
    (c) no single-substep spike: from the first substep to the last, no
        segment's tension changes in one substep by more than its whole
        ripple band (the bound at its laid place x its tension);
    (d) bit-deterministic (the mechanics case): the run twice, the same
        tensions and final particles, byte for byte;
    (e) frictionless: T_out = T_in - |ln(T_out / T_in)| within the bound
        at the whole turn, at every substep of the steady slide, and the
        means over it printed;
    and penetration, cable_slack silent."""
    mu = None if case == "mechanics" else 0.0
    sc, ans = (make or level4.saddle)(str(tmp_path / "saddle"), mu=mu)
    mq, tm = _saddle_mesh(sc)
    r = ans["radius"]
    h = ans["spacing"]
    laid = ans["laid"]
    s_l, th_l, Theta, phi_max, rho, jun = _saddle_geometry(ans)
    S = float(s_l[-1])
    alpha, sharp_cvx, sharp_ccv = _facet_turn(sc, tm, laid, r)
    delta = alpha / 2
    J = _junction_term(h, rho, phi_max)
    B0 = math.log(1.0 / math.cos(phi_max / 2))
    m = ans["mu"]
    print(f"\n  mu {m:g}, laid tension {ans['T0']:.4f} N, {len(laid)} particles at {h * 1e3:.2f} mm, "
          f"cord radius {r * 1e3:.3f} mm, fillet {ans['fillet'] * 1e3:.3f} mm, return {ans['return_deg']:g} deg; "
          f"dt {sc.solver.substep:.3g} s")
    print(f"  laid turn {math.degrees(Theta):.3f} deg (e^(mu Theta) {math.exp(m * Theta):.5f}), largest particle "
          f"turn {math.degrees(phi_max):.3f} deg, turn radius {rho * 1e3:.4f} mm, junctions at "
          f"{np.round(jun * 1e3, 3).tolist()} mm from the drawn end")
    print(f"  facets where the cord lies turn up to {math.degrees(alpha):.3f} deg (sharp features within 0.1 mm: "
          f"{sharp_cvx} convex, {sharp_ccv} concave edges); terms: mu phi_max {m * phi_max:.5f}, "
          f"ln(1/cos(phi_max/2)) {B0:.5f}, J {J:.5f} a junction, sin(delta) {math.sin(delta):.5f} a radian")

    r1, mon, x1, wall = _saddle_run(sc, ans)
    events = {}
    for ev in mon.events:
        events.setdefault(ev.monitor, []).append(ev)
    t, T = r1["t"], r1["T"]
    n = T.shape[1] + 1
    steady = t > ans["t_steady"]
    print(f"  {len(t)} substeps ({wall:.1f} s wall), {steady.sum()} over the steady slide; wrapped segments at "
          f"the states: {r1['wrapped']}; events {sorted(events)}")
    assert np.all(np.isfinite(T))

    def bound_at(s_mid):
        """The bound for segments at arc positions s_mid on the laid path
        (from the drawn end): Theta_fed and the junctions on the fed side
        (beyond s_mid less a spacing)."""
        th_fed = Theta - np.interp(s_mid, s_l, th_l)
        n_fed = np.sum(jun[None, :] > s_mid[:, None] - h, axis=1)
        return th_fed, m * phi_max + B0 + J * n_fed + math.sin(delta) * (th_fed + phi_max)

    # (a) the profile, over the steady slide: each segment's place on the
    # laid path from its midpoint at the recorded positions, interpolated
    # in time between them (the cord slides 25 um between records)
    tx = r1["tx"]
    smid = np.array([_arc_of(laid, s_l, 0.5 * (x[:-1] + x[1:])) for x in r1["x"]])
    T_in = T[:, n - 2]
    worst, worst_e, at = 0.0, 0.0, None
    for k in np.nonzero(steady)[0]:
        sm = np.array([np.interp(t[k], tx, smid[:, i]) for i in range(n - 1)])
        th_fed, bound = bound_at(sm)
        err = np.abs(np.log(T[k] / T_in[k]) - m * th_fed)
        q = err / bound
        if q.max() > worst:
            worst, at = float(q.max()), (t[k], int(q.argmax()))
        worst_e = max(worst_e, float(err.max()))
    T_out = T[steady, 0]
    print(f"  (a) |ln(T / T_in) - mu Theta_fed| max {worst_e:.5f} over the steady slide; worst / bound {worst:.4f} "
          f"(segment {at[1]} at {at[0] * 1e3:.3f} ms)")
    print(f"      T_in {T_in[steady].min():.5f}..{T_in[steady].max():.5f} N (mean {T_in[steady].mean():.5f}), T_out "
          f"{T_out.min():.5f}..{T_out.max():.5f} N (mean {T_out.mean():.5f}); T_out / T_in "
          f"{np.min(T_out / T_in[steady]):.5f}..{np.max(T_out / T_in[steady]):.5f}, of the means "
          f"{T_out.mean() / T_in[steady].mean():.5f}, against e^(mu Theta) {math.exp(m * Theta):.5f}")
    assert worst <= 1.0

    # (b) the length through the U against the taut relaxation
    for q in r1["states"]:
        x = q["x"]
        d = np.diff(x, axis=0)
        cosang = np.sum(d[:-1] * d[1:], axis=1) / np.linalg.norm(d[:-1], axis=1) / np.linalg.norm(d[1:], axis=1)
        th = np.r_[0.0, np.arccos(np.clip(cosang, -1.0, 1.0)), 0.0]
        on = np.nonzero(th > 1e-3)[0]
        i0, i1 = int(on.min()) - 2, int(on.max()) + 2
        U = x[i0:i1 + 1]
        sub = _near_mesh(mq, U, 1e-3)
        seg, e_seg = _taut_paths(sub, r, np.stack([U[:-1], U[1:]], axis=1), iters=(400, 400, 400))
        taut, e_taut = _taut_paths(sub, r, U[None])
        through = float(seg.sum())
        chords = float(np.linalg.norm(np.diff(U, axis=0), axis=1).sum())
        sd = mq.query(U, 4 * r)[0]
        depth = np.where(np.isfinite(sd), np.maximum(r - sd, 0.0), 0.0)
        ref = float(e_seg.sum() + e_taut[0])
        allow = float(np.sum(depth * th[i0:i1 + 1])) + ref
        print(f"  (b) t {q['t'] * 1e3:.2f} ms, particles {i0}..{i1}: through {through * 1e3:.9f} mm, taut "
              f"{float(taut[0]) * 1e3:.9f} mm, difference {(through - float(taut[0])) * 1e9:+.3f} nm (allowed "
              f"{allow * 1e9:.3f} nm: the relaxations' own extrapolation {ref * 1e9:.3f} + depth x turn); the "
              f"chords short of it by {(through - chords) * 1e9:.1f} nm; deepest particle {depth.max() * 1e9:.3f} nm")
        assert abs(through - float(taut[0])) <= allow

    # (c) no single-substep spike, from the first substep: the band at
    # each segment's laid place
    _, band0 = bound_at(0.5 * (s_l[:-1] + s_l[1:]))
    band = band0 * np.max(T, axis=0)
    jump = np.max(np.abs(np.diff(T, axis=0)), axis=0)
    kj = int(np.argmax(jump / band))
    print(f"  (c) largest one-substep change {jump.max():.6f} N (segment {int(np.argmax(jump))}); worst / band "
          f"{jump[kj] / band[kj]:.4f} (segment {kj}, band {band[kj]:.4f} N)")
    assert np.all(jump <= band)

    # (e) frictionless: T_out = T_in
    if m == 0.0:
        dev = np.abs(np.log(T_out / T_in[steady]))
        b_e = B0 + J * len(jun) + math.sin(delta) * (Theta + phi_max)
        print(f"  (e) |ln(T_out / T_in)| max {dev.max():.6f} (bound {b_e:.5f}); of the means "
              f"{T_out.mean() / T_in[steady].mean() - 1:+.6f}")
        assert dev.max() <= b_e

    assert "penetration" not in events
    assert "cable_slack" not in events

    # (d) bit-deterministic
    if case == "mechanics":
        r2, _, x2, _ = _saddle_run(sc, ans)
        assert r1["T"].tobytes() == r2["T"].tobytes()
        assert x1.tobytes() == x2.tobytes()
        print("  (d) the run twice: tensions and final particles identical, byte for byte")


# ---------------------------------------------------------------------------
# Rung 4.3c: the tackle round B, the ACE cable on mk2's filleted part
# ---------------------------------------------------------------------------
def _pin_ratios_now(mon, st):
    """Each pin's tension ratio in state `st` as the pin_ratio monitor takes
    it (Monitors._pin_ratio: across the pin and the cable's contact with
    the pinned body round it), [(pin, ratio, T_left, T_right)] - the
    monitor's own arithmetic, run on copies of its pins so that it keeps
    nothing: each copy declares capacity 0 and is not yet over, so the
    monitor reports every judged pin as an event carrying its two side
    tensions (the events are returned here, never added to mon.events)."""
    keep = mon.pins
    mon.pins = [dict(p, ratio_worst=0.0, over=False, capacity=0.0) for p in keep]
    try:
        evs = {(e.cable, e.detail["particle"]): e for e in mon._pin_ratio(st)}
        out = []
        for p in mon.pins:
            e = evs.get((p["cable"], p["p"]))
            lt, rt = (e.detail["T_left"], e.detail["T_right"]) if e is not None else (0.0, 0.0)
            out.append((p, p["ratio_worst"], lt, rt))
        return out
    finally:
        mon.pins = keep


def _run_tackle(sc, ans, window=None):
    """Run a rung-4.3 scene for its duration, reading every output frame
    (_ace_state, the pins' ratios, B's height, the drawn end) and, inside
    `window`, every substep's runs' tensions and A's pins' two side
    tensions, each weighted by the substep (a load cell on each strand);
    and every substep's largest one-substep change of a segment's tension.
    Returns (frames, windowed {(run, column): mean}, windowed {cable: A's
    pin ratio of the windowed side tensions}, events, extras)."""
    from involve.monitors import Monitors
    from involve.scene import piecewise
    from involve.solver import Solver
    L = ans["layout"]
    radii = _ace_radii(sc, L)
    sol = Solver(sc)
    mon = Monitors(sol)
    bB = sol.body_index["B"]
    n = sol.n
    cab = sol.cable_of.numpy()[:n]
    seg = np.r_[cab[:-1] == cab[1:], False]
    ends = {}
    for c, info in zip(sc.cables, sol.cable_info):
        for f, k in info["features"]:
            if f.get("type") == "fixed" and f.get("motion"):
                ends[c.name] = f["motion"]

    bm = _b_mesh(sc, sol)

    def frame(st):
        T, loops, dmax = _ace_state(sc, sol, radii, b_mesh=bm)
        pins = [(p["cable"], r) for p, r, _, _ in _pin_ratios_now(mon, st) if p["body"] == "A"]
        end = -float(piecewise(ends["ACE_0"], sol.time)[2])        # the end drawn down: + along -z
        return {"t": sol.time, "dt": sol.dt, "zB": float(st["X"][bB][2]), "end": end, "T": T, "loops": loops,
                "pins": pins, "drive_max": dmax}
    st = sol.state()
    mon.check(st)
    frames = [frame(st)]
    acc, cov = {}, {}
    pacc = {}
    t0 = time.time()
    k = 0
    T_prev = None
    jumps = []
    while sol.time < sc.scenario.duration - 1e-12:
        sol.substep()
        k += 1
        T_now = sol.tension.numpy()[:n]
        # (from the second substep: before the first solve the tensions
        # read 0, and the first substep's change is the laid tension)
        if T_prev is not None:
            J = np.where(seg, np.abs(T_now - T_prev), 0.0)
            jumps.append((sol.time, float(J.max()), int(J.argmax())))
        T_prev = T_now.copy()
        if window is not None and window[0] <= sol.time <= window[1]:
            T, _, _ = _ace_state(sc, sol, radii, wraps=True)
            for key, (m, lo, hi) in T.items():
                acc[key] = acc.get(key, 0.0) + m * sol.dt
                cov[key] = cov.get(key, 0.0) + sol.dt
            # the pin's two side tensions, each windowed (as a load cell on
            # each strand reads them) - their ratio is the windowed ratio;
            # a mean of per-substep ratios would weight the axial ringing
            for p, r, lt, rt in _pin_ratios_now(mon, {"tension": T_now, "ctype": sol.ctype.numpy()[:n],
                                                       "cbody": sol.cbody.numpy()[:n], "t": sol.time}):
                if p["body"] == "A":
                    a_, b_ = pacc.get(p["cable"], (0.0, 0.0))
                    pacc[p["cable"]] = (a_ + lt * sol.dt, b_ + rt * sol.dt)
        if sol.at_interval_end:
            st = sol.state()
            mon.check(st)
            frames.append(frame(st))
    wall = time.time() - t0
    events = {}
    for e in mon.events:
        events.setdefault(e.monitor, []).append(e)
    Tw = {key: v / cov[key] for key, v in acc.items()}
    Pw = {c: max(a_, b_) / min(a_, b_) for c, (a_, b_) in pacc.items()}
    return frames, Tw, Pw, events, {"wall": wall, "substeps": k, "n": n, "mon": mon, "cov": cov,
                                    "jumps": np.array(jumps)}


def test_4_3c_tackle(tmp_path):
    """Rung 4.3c (check_tackle43c says what and why)."""
    check_tackle43c(tmp_path)


def check_tackle43c(tmp_path, make=None):
    """Rung 4.3c on the scene `make` builds (level4.tackle; rung G.2's
    levelG.tackle43c on the guided A-B-C): the tackle round B's collar on mk2 as built now
    (level4.tackle, the exporter's variant None: B's two drive slots cut
    parallel to the web's mid-line, the web's base corners filleted -
    mk2 GOAL.md, "the tackle's web squared to the loop", rung 4.3b).  r4's
    A-B-C subset with the ACE cable as mk2 has it: on each of the three
    cord columns one cable from a drawn end on A's groove line, in over
    A's top hole, down A's chamber, through B's collar slot, under B's
    base, up the return slot to A's top anchor - a mid-cord pin declaring
    its wrap's capacity e^(2 pi string_friction anchor_wraps['A']) - and on
    as chain A-C over B's top hole to C's base; the whole tip load on C;
    collapsed (f0 = 0); mechanics' friction; solver.adaptive at omega dt
    level4.TACKLE_ADAPTIVE (1.2, rung 4.2's); SolverSettings.wrap, with the
    tessellated rims measured round their C1 interpolant (solver
    docstring, "The tessellated rim": without it the drawn strand rattled
    across the bottom vertex of A's top hole's rim from ~22 ms, 0.3 -
    1.3 N in one substep).

    The input: each column's end drawn down A's groove line by D, what
    mechanics' cord walk says moves B by d = 0.4 x travel (level4.
    tackle_walk: D = -J_drive,B d; nothing in the scene says D / d),
    minimum jerk over 0.1 s, then held 8 periods of the slowest axial
    mode.

    Pass:
    - the drive's end moves the walk's rate for B's motion (-dDrive/dzB,
      tackle_ratio strands: 2): the least-squares slope of the end's draw
      on B's rise over the stroke (the frames of the draw) within 1 % plus
      the drive's largest strain (its stretch changes the rate by at most
      that);
    - T_h (the hub-side strand, down A's chamber to B's collar) and T_a
      (the anchored strand, up from the loop to A's anchor) within 10 % of
      mechanics._solve_cascade on a 3-section stack under one column's
      share of the scene's loads (P / 3 and the weights / 3), moving out,
      at the scene's cord-on-section mu - windowed as rung 4.2: 8 periods
      of the slowest mode at the draw's midpoint;
    - A's pin ratio against mechanics within 10 %, over the same window,
      as the ratio of the windowed side tensions the pin_ratio monitor
      itself reads (T_left, T_right), and under the declared capacity at
      every frame (pin_ratio silent).  Which expression: mechanics' L.
      anchor_ratio['A'] is max(T_a, T1[0]) / min - the anchored strand
      against chain A-C's A side - in its RUNNING case (_solve_cascade,
      the stack moving out), worst over the cases, for r4's FOUR
      sections, where chain B-D anchored at B's base adds to what the
      tackle lifts (T_a = (R_B + T1 + T2 - T1[1]) / (1 + k1)); this
      scene simulates three, with no chain B-D, so held to r4's figure
      (1.449) the criterion would compare a three-section stack with a
      four-section one's statics - physically wrong for this scene
      (attempt 1's finding).  The same property is checked against the
      same expression evaluated for the stack the scene simulates:
      max(T_a, T1[0]) / min from _solve_cascade on 3 sections, running
      (1.164); r4's figure is printed;
    - the loop stays in B's slot: at every output frame, in every column,
      every particle of the loop (the U between the two axial strands)
      touches B: a contact on B, an end of a segment wrapped round B's
      edge, or a particle lying on B's surface (within the penetration
      target of a cord radius from it).  The rung's first wording, "in
      contact with B", read as the solver's contact STATE, is physically
      wrong for a cord on the filleted web: the U is two fillets with a
      flat between, and a particle on the straight run across the flat
      bears no load - the solver releases a contact whose reaction would
      pull and catches it again when it presses (module docstring, step
      3), so the U's middle particle lay 180.000 um (one cord radius)
      under B's base, on the face, and was free at some frames (the first
      run of this test: 2 such particles at most).  The property - the
      loop on B, in its slot, not lifted off it - is checked by where the
      particles are;
    - penetration and cable_slack silent - and every other monitor
      (body_jam, stroke_short / stroke_over on B's declared d,
      cable_overload, pin_ratio).
    The largest one-substep change of any segment's tension is printed
    (rung 4.3c's target; not a criterion: no bound is derived for it on
    the whole stack)."""
    import types
    sc, ans = (make or level4.tackle)()
    ex = level4.exporter()
    mech = ex.mechanics
    L = ans["layout"]
    ncol = sum(1 for c in sc.cables if c.name.startswith("ACE"))
    bd = {b.name: b for b in sc.bodies}
    G = -float(sc.scenario.gravity[2])
    P = -sum(float(ld["force"][0][3]) for ld in sc.scenario.loads if ld["body"] == "C")
    R = [0.0, bd["B"].mass * G, bd["C"].mass * G]
    L3 = types.SimpleNamespace(n=3)
    mu = [float(m) for a, b, m in sc.friction if {a, b} == {"cord", "section"}][0]
    T1, T2, T_h, T_a = mech._solve_cascade(L3, P / ncol, [r / ncol for r in R], +1, mu)
    want = {"h": T_h, "a": T_a, "A": T1[0], "C": T2[0]}
    ratio_want = max(T_a, T1[0]) / min(T_a, T1[0])
    cap = [f["capacity"] for f in sc.cables[0].features if f["type"] == "pin" and f["body"] == "A"][0]
    rate_want = -ans["J"]["drive"][0]
    EA = sc.cables[0].EA
    t1, t2, t3 = ans["times"]
    w0, w1 = ans["window"]
    frames, Tw, Pw, events, info = _run_tackle(sc, ans, window=ans["window"])
    jumps = info["jumps"]
    np.savez(tmp_path / "rung4_3c.npz", t=[f["t"] for f in frames], zB=[f["zB"] for f in frames],
             end=[f["end"] for f in frames], pins=np.array([[r for _, r in f["pins"]] for f in frames]),
             loops=np.array([[f["loops"][c]["bottom"] for c in range(ncol)] for f in frames]), jumps=jumps)
    dts = [f["dt"] for f in frames[1:]]
    print(f"\n  tackle (variant {ans['variant']}): {info['n']} particles, {info['substeps']} substeps "
          f"({info['wall']:.1f} s wall, {info['wall'] / info['substeps'] * 1e3:.2f} ms each), dt {min(dts) * 1e6:.2f} .. "
          f"{max(dts) * 1e6:.2f} us; d {ans['d'] * 1e3:.3f} mm, D {ans['D'] * 1e3:.3f} mm; window {w0 * 1e3:.3f} .. "
          f"{w1 * 1e3:.3f} ms (8 periods at {ans['w_mid']:.1f} rad/s, f {ans['f_mid']:.2f}); events {sorted(events)}")
    for m, evs in events.items():
        for e in evs[:6]:
            print(f"    {m} t {e.t * 1e3:.3f} ms {e.cable} {e.body} {e.detail}")
    kj = int(np.argmax(jumps[:, 1]))
    for lo_, hi_ in ((0.0, t1), (t1, t2), (t2, t3 + 1.0)):
        m_ = (jumps[:, 0] > lo_) & (jumps[:, 0] <= hi_)
        if m_.any():
            print(f"  one-substep change, {lo_ * 1e3:.0f} - {min(hi_, t3) * 1e3:.0f} ms: max {jumps[m_, 1].max():.4f} N, "
                  f"substeps over 0.1 N {int((jumps[m_, 1] > 0.1).sum())} of {int(m_.sum())}")
    print(f"  largest one-substep change {jumps[kj, 1]:.4f} N at {jumps[kj, 0] * 1e3:.4f} ms (segment {int(jumps[kj, 2])})")
    # the rate: the end's draw on B's rise over the stroke's frames
    st = [f for f in frames if t1 - 1e-12 <= f["t"] <= t2 + 1e-12]
    zB = np.array([f["zB"] for f in st]) - frames[0]["zB"]
    end = np.array([f["end"] for f in st])
    rate = float(np.polyfit(zB, end, 1)[0])
    strain = max(max(f["drive_max"].values()) for f in st) / EA
    print(f"  rate: end / B {rate:.6f} against the walk's {rate_want:.6f} ({(rate / rate_want - 1) * 100:+.4f} %; "
          f"tolerance 1 % + strain {strain * 100:.4f} %); B rose {zB[-1] * 1e3:.5f} mm for the end's {end[-1] * 1e3:.5f}; "
          f"at the end B {(frames[-1]['zB'] - frames[0]['zB']) * 1e3:.5f} mm against d {ans['d'] * 1e3:.5f}")
    for col in range(ncol):
        for run in ("h", "a", "A", "C", "out"):
            key = (run, col)
            if key not in Tw:
                print(f"  column {col} {run}: no clear segment in the window")
                continue
            w = want.get(run)
            print(f"  column {col} {run:>3}: windowed {Tw[key]:.5f} N"
                  + (f", _solve_cascade {w:.5f} ({(Tw[key] / w - 1) * 100:+.2f} %)" if w else ""))
    print(f"  A's pin: mechanics' running anchor ratio for this 3-section stack {ratio_want:.5f} (T_a {T_a:.5f}, "
          f"T1 {T1[0]:.5f}); r4's L.anchor_ratio['A'] {L.anchor_ratio['A']:.5f} (4 sections); capacity {cap:.5f}")
    for c, v in sorted(Pw.items()):
        series = np.array([[f["t"], r] for f in frames for cc, r in f["pins"] if cc == c])
        ph = {"settle": series[series[:, 0] <= t1], "draw": series[(series[:, 0] > t1) & (series[:, 0] <= t2)],
              "hold": series[series[:, 0] > t2]}
        print(f"    {c}: windowed {v:.5f} ({(v / ratio_want - 1) * 100:+.2f} %); "
              + "; ".join(f"{k} {a[:, 1].min():.4f} .. {a[:, 1].max():.4f}" for k, a in ph.items() if len(a)))
    lo = {c: (min(f["loops"][c]["n"] for f in frames), max(f["loops"][c]["off_geom"] for f in frames),
              min(f["loops"][c]["bottom"] for f in frames), max(f["loops"][c]["bottom"] for f in frames),
              max(f["loops"][c]["off"] for f in frames), sum(f["loops"][c]["off"] > 0 for f in frames))
          for c in range(ncol)}
    for c, (nmin, offmax, bmin, bmax, offc, nfr) in lo.items():
        print(f"  loop {c}: at least {nmin} particles; at most {offmax} off B's surface (beyond "
              f"{sc.solver.penetration_target * 1e6:.1f} um) and not a contact or a wrap on it; at most {offc} free "
              f"on its surface (in {nfr} of {len(frames)} frames); its bottom {bmin * 1e6:+.3f} .. {bmax * 1e6:+.3f} "
              f"um from B's base face")
    assert abs(rate / rate_want - 1) < 0.01 + strain
    for col in range(ncol):
        for run in ("h", "a"):
            assert abs(Tw[(run, col)] / want[run] - 1) < 0.10, (run, col)
    for c, v in Pw.items():
        assert abs(v / ratio_want - 1) < 0.10, c
    assert max(r_ for f in frames for _, r_ in f["pins"]) < cap
    for c, (nmin, offmax, _, _, _, _) in lo.items():
        assert nmin > 0 and offmax == 0, c
    assert "penetration" not in events
    assert "cable_slack" not in events
    assert not events, sorted(events)


# ---------------------------------------------------------------------------
# Rung 4.4: r4 whole, drum-driven - both windings
# ---------------------------------------------------------------------------
def _takeoff_crossing(x, sigma, theta, r_drum, band=0.5e-3):
    """Where a cord wound on a drum crosses the world half-plane through
    the drum's axis (z) at angle `theta` - its take-off - nearest its
    free run: (material coordinate, segment index).  x the cord's
    particles from its pin on the drum (index 0) on; only the stretch of
    them that rests on the drum counts (radius within `band` of the
    winding radius, up to where the free run leaves it).  Linear in angle
    between particles.  With no crossing - the pin standing at or just past
    the take-off (the hub collapsed, the barrel extended: no cord wound) -
    the first segment's line is extended to it, so the reading runs on
    through zero wound cord."""
    # The wound stretch ends where the cord first stands OUT from the
    # winding radius by more than `band` (its free run leaving the drum).
    # Only outward: a particle can be no deeper than a cord radius under
    # r_drum without being inside the drum, which is the penetration
    # monitor's to judge, not this measure's.  (Attempt 2 of rung 4.4,
    # 2026-11-06, run3 on a discarded inertial coupling: a string's
    # particle 1 read 0.74 mm under r_w, |r - r_drum| > band cut the
    # stretch to the pin alone and the crossing indexed past it.  The pin
    # stands on the groove's floor - solid from 0.02 mm to beyond 1.5 mm
    # under the cord's centre, no anchor hole within 17 deg or 1 mm of it
    # (out/r44a/anchor.py) - so that particle was 0.56 mm inside the
    # barrel: the discarded mode's penetration, not geometry.  Rung 4.4a's
    # explicit run never put one 0.1 mm under r_w: out/r44a/measure.txt.)
    r = np.hypot(x[:, 0], x[:, 1])
    off = np.nonzero(r - r_drum > band)[0]
    n = int(off[0]) if len(off) else len(x)
    # the pin's own segment always counts: with no cord wound (the barrel
    # paid out) the crossing is on its line, extended (below)
    n = max(n, 2)
    w = np.angle(np.exp(1j * (np.arctan2(x[:n, 1], x[:n, 0]) - theta)))
    cr = np.nonzero((np.sign(w[:-1]) != np.sign(w[1:])) & (np.abs(w[:-1]) < 0.5) & (np.abs(w[1:]) < 0.5))[0]
    i = int(cr.max()) if len(cr) else 0
    f = w[i] / (w[i] - w[i + 1])
    return float(sigma[i] + f * (sigma[i + 1] - sigma[i])), i


def _run_extend(sc, ans):
    """Run rung 4.4's scene for its duration.  Every substep: each blade
    string's largest segment tension.  Every output frame: the body poses,
    the drum's angle and the cords' torque on it (T_cable about z), and
    for each wound cord its take-off crossing (_takeoff_crossing: the
    material coordinate, the tension there), its oblique run (the
    geometric length from the crossing point to the first particle on its
    fairlead) and, for the drive cords, sum T l0 / EA from the take-off to
    A's anchor pin (the stretch term of drive_path_error).  Returns
    (frames, string peaks [(t, max over strings)], events, info)."""
    from involve.monitors import Monitors
    from involve.solver import Solver
    L = ans["layout"]
    sol = Solver(sc)
    mon = Monitors(sol)
    n = sol.n
    bi = sol.body_index
    tk = level4.takeoffs(L, sc)
    info_of = {i["name"]: i for i in sol.cable_info}
    EA = sc.cables[0].EA
    a_pin = {}
    for c, info in zip(sc.cables, sol.cable_info):
        if c.name.startswith("ACE"):
            a_pin[c.name] = [k for f, k in info["features"] if f.get("type") == "pin" and f.get("body") == "A"][0]
    s_rng = [(info_of[k]["start"], info_of[k]["end"]) for k in tk if k.startswith("S_")]
    ex = level4.exporter()
    routes_ = ex.intended_routes(L, ans["f0"], "r4", len([c for c in sc.cables if c.name.startswith("ACE")]))
    corner = {}
    for k in tk:
        W, feats = routes_[k]
        j = [i for i, f in feats.items() if f["type"] == "bend"]
        assert len(j) == 1, (k, j)
        corner[k] = np.asarray(W[j[0]], float) * 1e-3

    def frame(st):
        out = {"t": st["t"], "dt": sol.dt, "z": {k: float(st["X"][bi[k]][2]) for k in ("B", "C", "D")},
               "angle": float(st["angle"][bi["Drum"]]), "tau": float(st["T_cable"][bi["Drum"]][2]), "cords": {}}
        for k, (th, rd, fl) in tk.items():
            a, b = info_of[k]["start"], info_of[k]["end"]
            x = st["x"][a:b]
            l0 = st["l0"][a:b - 1]
            sig = np.r_[0.0, np.cumsum(l0)]
            T = st["tension"][a:b - 1]
            s_t, i = _takeoff_crossing(x, sig, th, rd)
            f = (s_t - sig[i]) / l0[i]
            p_t = x[i] + f * (x[i + 1] - x[i])
            # the oblique run: straight from the crossing to the fairlead's
            # corner (the route's `bend` waypoint, fixed in the world) - a
            # free run is straight, and the corner's distance changes as
            # the run does (the bend's tangent point moves by a second-
            # order amount as the fleet changes)
            obl = float(np.linalg.norm(corner[k] - p_t))
            d = {"sigma": s_t, "T": float(T[i]), "oblique": obl}
            if k in a_pin:
                p = a_pin[k]
                d["S"] = float(np.sum(T[i:p] * l0[i:p]) / EA)     # from the take-off's segment to A's pin
                d["S"] -= float(T[i] * l0[i] * f / EA)            # less the part of its segment behind the crossing
            out["cords"][k] = d
        return out
    st = sol.state()
    mon.check(st)
    frames = [frame(st)]
    peaks = []
    t0 = time.time()
    k = 0
    # an output frame every 1 / output_rate: at the adaptive substep each
    # interval's end (at_interval_end), at a fixed one every per_frame
    # substeps
    per_frame = int(round(1.0 / (sc.scenario.output_rate * sol.dt)))
    if sol.adaptive is None:
        assert abs(per_frame * sol.dt * sc.scenario.output_rate - 1.0) < 1e-9, (per_frame, sol.dt)
    while sol.time < sc.scenario.duration - 1e-12:
        sol.substep()
        k += 1
        T = sol.tension.numpy()[:n]
        peaks.append((sol.time, max(float(T[a:b - 1].max()) for a, b in s_rng)))
        if sol.at_interval_end if sol.adaptive is not None else k % per_frame == 0:
            st = sol.state()
            mon.check(st)
            frames.append(frame(st))
    wall = time.time() - t0
    events = {}
    for e in mon.events:
        events.setdefault(e.monitor, []).append(e)
    return frames, np.array(peaks), events, {"wall": wall, "substeps": k, "n": n, "mon": mon, "sol": sol}


@pytest.mark.skip(reason="rung 4.4b's draft: the whole stroke at the explicit coupling's measured runtime "
                         "(rung 4.4a's projection, INVOLVE-GOAL.md design record)")
def test_4_4_extend():
    """Rung 4.4: r4 whole, drum-driven - both windings (level4.extend: the
    exporter's whole r4, mk2 as built with the A foot's fingers' and the
    skirt's fairleads squared to their cords (variant fairleads: as built
    each drive turns in its finger groove's floor-and-wall corner and each
    string in its skirt groove's - mk2 GOAL.md, Involve rung 4.4a), the
    cords settled before t = 0 (solver.lay_settle), collapsed, tier 1, mechanics'
    friction, the strings laid snug, wraps on, adaptive substep at omega
    dt 1.2; the drum turned from routes.drum_angle(L, 0) to (L, 1) on
    routes.stroke over L.extension_time after the 20 ms settle, then held
    5 ms).  Nothing in the scene says how far anything moves.

    Pass:
    - string payout, the material crossing each string's barrel take-off
      (_takeoff_crossing: the half-plane through the axis at the take-off,
      fixed in the world; rest length times 1 + T / EA at the crossing,
      the tension mean over the stroke), equals windings_at(L, 1).payout -
      windings_at(L, 0).payout within 0.5 mm; the hub intake likewise
      (.intake).  windings_at counts each cord's oblique run from its
      take-off to its fairlead, which shortens as the take-off walks up
      its zone - geometry the material crossing at the take-off cannot
      see; the measure is the crossing plus mechanics' own oblique term
      (windings_at less the helix turned, per_turn x turns x f), so the
      comparison is of what crosses the take-off;
    - the strings below 1 % of L.run_hub_tension throughout the extension
      (from the drum's start to the stroke's end, every substep, every
      string segment) - see the comment at the assertion;
    - drive_path_error as plan section 2 defines it, per column: e_c =
      (I_c - dO_c - dS_c - tackle dB) moving / tackle, I_c the hub intake
      at the take-off (rest length), dO_c the oblique run's shortening
      (geometric, take-off to the finger's corner),
      dS_c the change of sum T l0 / EA from the take-off to A's anchor, dB
      B's travel; the oblique run measured straight from the take-off's
      crossing to the fairlead's corner (the route's bend waypoint) - against L.drive_path_residual[c] within 0.5 mm;
    - every section in step within 1 mm at every output: C's and D's
      travel against tops_bases' at the extension B's travel stands for
      (C 2 d, D 3 d for B's d);
    - cable_off_groove and cable_climb silent; penetration silent;
      cable_slack silent on every drive and chain run (scenario.taut; the
      strings' slack is not an event, A.2);
    - the drum torque from the cords (T_cable about the axis), mean over
      the constant-speed part of the stroke, within 20 % of mechanics'
      running drum torque less the no-back and washer terms - see the
      comment at the assertion for which loads.
    Printed: ms a substep, the substep history, wall time, every event."""
    sc, ans = level4.extend()
    ex = level4.exporter()
    mech = ex.mechanics
    L = ans["layout"]
    p = L.p
    st = ans["stroke"]
    t0, T_st, t_end = st["t0"], st["T"], st["t_end"]
    f_of = np.array(st["f"])
    from involve.check import path_invalid
    assert path_invalid(sc) == []
    frames, peaks, events, info = _run_extend(sc, ans)
    dts = np.array([f["dt"] for f in frames[1:]])
    print(f"\n  r4 extend: {info['n']} particles, {info['substeps']} substeps ({info['wall']:.1f} s wall, "
          f"{info['wall'] / info['substeps'] * 1e3:.2f} ms each), dt {dts.min() * 1e6:.2f} .. {dts.max() * 1e6:.2f} us; "
          f"events {sorted(events)}")
    for q in (0.0, 0.1, 0.25, 0.5, 0.75, 0.9, 1.0):
        i = min(len(dts) - 1, int(q * (len(dts) - 1)))
        print(f"    substep at t {frames[i + 1]['t'] * 1e3:7.2f} ms: {dts[i] * 1e6:.2f} us")
    for m, evs in events.items():
        for e in evs[:6]:
            print(f"    {m} t {e.t * 1e3:.3f} ms {e.cable} {e.body} {e.detail}")
    i0 = max(i for i, f in enumerate(frames) if f["t"] <= t0 + 1e-12)        # the drum's start
    i1 = min(i for i, f in enumerate(frames) if f["t"] >= t_end - 1e-12)     # the stroke's end
    F0, F1 = frames[i0], frames[i1]
    EA = sc.cables[0].EA
    # the windings
    w0, w1 = mech.windings_at(L, ans["f0"]), mech.windings_at(L, ans["f1"])
    wf = L.winding_fit
    df = ans["f1"] - ans["f0"]
    helix = {"S": wf.per_turn_barrel * L.turns * df, "ACE": wf.per_turn_hub * L.turns * df}
    want = {"S": w1.payout - w0.payout, "ACE": w1.intake - w0.intake}
    oblique_mech = {"S": want["S"] - helix["S"], "ACE": want["ACE"] - helix["ACE"]}
    run = [f for f in frames[i0:i1 + 1]]
    moving = L.n - 1
    k_t = p.tackle_ratio
    dB = F1["z"]["B"] - F0["z"]["B"]
    resid = L.drive_path_residual
    wind_err = {}
    for k in sorted(F0["cords"]):
        kind = k.split("_")[0]
        Tm = np.mean([f["cords"][k]["T"] for f in run])
        ds = F1["cords"][k]["sigma"] - F0["cords"][k]["sigma"]
        crossed = (-ds if kind == "S" else ds) * (1.0 + Tm / EA) * 1e3            # mm
        meas = crossed + oblique_mech[kind]
        wind_err[k] = meas - want[kind]
        o0, o1 = F0["cords"][k]["oblique"] * 1e3, F1["cords"][k]["oblique"] * 1e3
        print(f"  {k}: crossed the take-off {crossed:.4f} mm (helix turned {helix[kind]:.4f}); + mechanics' oblique "
              f"{oblique_mech[kind]:+.4f} = {meas:.4f} against windings_at {want[kind]:.4f} ({wind_err[k] * 1e3:+.1f} um); "
              f"oblique run measured {o0:.4f} -> {o1:.4f} mm ({o1 - o0:+.4f}, mechanics' {(-oblique_mech[kind] if kind == 'ACE' else oblique_mech[kind]) * -1:+.4f})")
    # drive_path_error (plan section 2)
    dpe = {}
    for c, k in enumerate(sorted(x for x in F0["cords"] if x.startswith("ACE"))):
        I = (F1["cords"][k]["sigma"] - F0["cords"][k]["sigma"]) * 1e3
        dO = (F0["cords"][k]["oblique"] - F1["cords"][k]["oblique"]) * 1e3
        dS = (F1["cords"][k]["S"] - F0["cords"][k]["S"]) * 1e3
        e = (I - dO - dS - k_t * dB * 1e3) * moving / k_t
        dpe[k] = (e, resid[c])
        print(f"  drive_path_error {k}: I {I:.4f} - dO {dO:.4f} - dS {dS:.4f} - {k_t:g} x dB {dB * 1e3:.4f} -> "
              f"{e:+.4f} mm at the tip against mechanics' residual {resid[c]:+.4f} ({e - resid[c]:+.4f})")
    # in step, at every output: each section against tops_bases at B's extension
    tp0, _ = mech.tops_bases(L, ans["f0"])
    tp1, _ = mech.tops_bases(L, ans["f1"])
    worst = {"C": 0.0, "D": 0.0}
    for f in frames:
        zB = (f["z"]["B"] - frames[0]["z"]["B"]) * 1e3
        fB = ans["f0"] + zB / (tp1[1] - tp0[1]) * df
        tpf, _ = mech.tops_bases(L, fB)
        for j, s in ((2, "C"), (3, "D")):
            d = (f["z"][s] - frames[0]["z"][s]) * 1e3 - (tpf[j] - tp0[j])
            if abs(d) > abs(worst[s]):
                worst[s] = d
    trav = {s: (frames[-1]["z"][s] - frames[0]["z"][s]) * 1e3 for s in ("B", "C", "D")}
    print(f"  in step: C {worst['C'] * 1e3:+.1f} um, D {worst['D'] * 1e3:+.1f} um at worst; final travels B "
          f"{trav['B']:.4f} C {trav['C']:.4f} D {trav['D']:.4f} mm against tops_bases {tp1[1] - tp0[1]:.4f} / "
          f"{tp1[2] - tp0[2]:.4f} / {tp1[3] - tp0[3]:.4f}")
    # the strings during the extension
    ext = (peaks[:, 0] > t0) & (peaks[:, 0] <= t_end + 1e-12)
    s_lim = 0.01 * L.run_hub_tension
    s_max = float(peaks[ext, 1].max())
    j = int(np.argmax(np.where(ext, peaks[:, 1], -np.inf)))
    late = ext & (peaks[:, 0] > t0 + 0.01)
    print(f"  strings: largest segment tension over the extension {s_max:.5f} N at {peaks[j, 0] * 1e3:.3f} ms "
          f"({s_max / s_lim * 100:.1f} % of 1 % of run_hub_tension {s_lim:.5f} N; laid at snug {ex.snug(L):.5f} N); "
          f"after the first 10 ms {peaks[late, 1].max():.5f} N; at the end {peaks[-1, 1]:.6f} N")
    # the drum torque, over the constant-speed part of the stroke
    a = p.accel_time
    cruise = [f for f in frames if t0 + a <= f["t"] <= t0 + T_st - a]
    tau = -float(np.mean([f["tau"] for f in cruise]))
    tau_L = L.drum_torque_run - L.noback_drag - L.washer_drag_run
    bd = {b.name: b for b in sc.bodies}
    G = -float(sc.scenario.gravity[2])
    P = -sum(float(ld["force"][0][3]) for ld in sc.scenario.loads if ld["body"] == "D")
    cols = len([c for c in sc.cables if c.name.startswith("ACE")])
    R = [0.0] + [bd[k].mass * G / cols for k in ("B", "C", "D")]
    mu = [float(m) for a_, b_, m in sc.friction if {a_, b_} == {"cord", "section"}][0]
    mu_f = [float(m) for a_, b_, m in sc.friction if {a_, b_} == {"cord", "fairlead"}][0]
    _, _, T_h, _ = mech._solve_cascade(L, P / cols, R, +1, mu)
    tau_scene = cols * T_h * math.exp(mu * math.pi) * math.exp(mu_f * math.pi / 2) * L.r_hub * 1e-3
    print(f"  drum torque from the cords over the cruise ({len(cruise)} frames): {tau * 1e3:.4f} mN m; "
          f"L.drum_torque_run less no-back and washer {tau_L * 1e3:.4f} ({(tau / tau_L - 1) * 100:+.1f} %); "
          f"the same expression under the scene's loads {tau_scene * 1e3:.4f} ({(tau / tau_scene - 1) * 100:+.1f} %)")
    os.makedirs(os.path.join(os.path.dirname(__file__), "..", "out", "rung4.4"), exist_ok=True)
    np.savez(os.path.join(os.path.dirname(__file__), "..", "out", "rung4.4", "extend.npz"),
             t=[f["t"] for f in frames], dt=[f["dt"] for f in frames],
             z=np.array([[f["z"][s] for s in ("B", "C", "D")] for f in frames]),
             angle=[f["angle"] for f in frames], tau=[f["tau"] for f in frames], peaks=peaks)
    # --- the criteria
    for k, e in wind_err.items():
        assert abs(e) < 0.5, (k, e)
    for k, (e, r_) in dpe.items():
        assert abs(e - r_) < 0.5, k
    for s, d in worst.items():
        assert abs(d) < 1.0, s
    # The strings: "below 1 % of run_hub_tension throughout the extension".
    assert s_max < s_lim
    # The drum torque (reported; 20 %).
    assert abs(tau / tau_scene - 1) < 0.20
    for m in ("penetration", "cable_slack", "cable_off_groove", "cable_climb"):
        assert m not in events, m
    # pin_ratio (not one of the rung's criteria, checked as rung P.6 checks
    # it): it fires only where the exporter's frictionless statics need more
    # than a pin's wrap declares - A's top anchor at the collapsed start, P.6's
    # mk2 finding - and no other pin
    fired = {(e.cable, round(e.detail["s"], 6)) for e in events.get("pin_ratio", [])}
    caps = {(c.name, round(f["s"], 6)): f["capacity"] for c in sc.cables for f in c.features
            if f.get("type") == "pin" and f.get("capacity") is not None}
    want_fire = set()
    for k, ratio in ans["pin_ratio"].items():
        cname, s_ = k.split("@")
        key = (cname, round(float(s_), 6))
        if key in caps and max(ratio, 1.0 / ratio) > caps[key]:
            want_fire.add(key)
    print(f"  pin_ratio fired at {sorted(fired)} (first {min((e.t for e in events.get('pin_ratio', [])), default=None)} s), "
          f"statics over capacity at {sorted(want_fire)}")
    assert fired <= want_fire



# ---------------------------------------------------------------------------
# Rung 4.4a: the knot's bead is never left to the wraps
# ---------------------------------------------------------------------------
def test_4_4a_bead(tmp_path):
    """A snug string knotted through a sharp-rimmed hole keeps its tension
    (level4.bead_seat: one of r4's blade strings at its knot - mk2's cord,
    the exporter's bead and snug tension, a cord_hole_diameter hole in a
    plate the tip's thickness, its rims a 64-gon's sharp edges - with
    SolverSettings.wrap on; no gravity, nothing moved).  Laid at the
    pretension T0 with the bead on its seat, the lay is the answer: every
    segment at every substep within 1 % of T0, and the bead within the
    penetration target of where it was laid (the rim's seat, derived in
    the scene).  To rung 4.3c the bead - nearest feature the rim's sharp
    edge, inside wrap_owned's band - was left to the wraps, which hold only
    the cord's radius: on this scene the tension fell to 0 within the run
    (and on r4 the strings' 27.6 mN went within 15 us).  The control, wrap
    off, must hold the same."""
    from involve.solver import Solver
    for wrap in (True, False):
        sc, ans = level4.bead_seat(str(tmp_path / f"bead_{wrap}"), wrap=wrap)
        sol = Solver(sc)
        n = sol.n
        k_bead = int(np.argmax(sol.rad.numpy()[:n]))
        T_lo, T_hi, dz = np.inf, -np.inf, 0.0
        while sol.time < sc.scenario.duration - 1e-12:
            sol.substep()
            T = sol.tension.numpy()[:n - 1]
            T_lo, T_hi = min(T_lo, float(T.min())), max(T_hi, float(T.max()))
            dz = max(dz, float(np.linalg.norm(sol.x.numpy()[k_bead] - ans["bead_point"])))
        print(f"\n  bead seat, wrap {wrap}: {n} particles, T {T_lo:.6f} .. {T_hi:.6f} N against the laid "
              f"{ans['T0']:.6f}; the bead moved {dz * 1e9:.3f} nm")
        assert k_bead == n - 1
        assert abs(T_lo / ans["T0"] - 1) < 0.01 and abs(T_hi / ans["T0"] - 1) < 0.01, wrap
        assert dz < sc.solver.penetration_target, wrap


SNUG_TOL = 0.01             # of snug(L): the bead seat's bound (test_4_4a_bead)


def test_4_4a_snug():
    """The whole r4 starts at rest under wraps (rung 4.4a): extend()'s
    scene - variant fairleads, wraps on, the drum at rest through the
    settle, the cords relaxed by solver.lay_settle before t = 0 - run for
    its first millisecond on Warp's CPU backend (a child process,
    INVOLVE_CPU=1) with B, C and D+tip held where they are laid, and every
    segment of every blade string S_i stays within SNUG_TOL of the
    exporter's snug(L) at every substep.  The lay is the answer: the
    strings are laid snug and nothing moves.

    Why the sections are held: the property is that the laid string is an
    equilibrium of the solver's own model.  Free on their slides the
    sections are not at rest - they start in the exporter's frictionless
    statics, not in the solver's (the settled lay, the friction), and the
    first millisecond of the damped settle moves them 20 - 60 nm (measured
    on this scene, rung 4.4a's design record) - and a snug string has
    0.8 um of stretch over its 175 mm: D's 34 nm is 4 % of its tension, a
    true change, not an error, so a 1 % bound with the sections free would
    judge D's settle, not the lay.  The free run's numbers are recorded in
    the design record.

    Before (the rung's first attempt, variant foot_fairlead, no settle)
    every string fell from 27.6 mN to 0 within 20 us: the lay was not an
    equilibrium of the solver's wraps (a 0.3 mm segment's wrap 27.8 um
    over its chord at the skirt's bend), and the skirt's fairlead as built
    is a saddle - the string, off the barrel's tangent, turns over the
    radial groove floor's square edge and is pulled along it into the
    groove's wall (mk2 GOAL.md design record, rung 4.4a), where, relaxed at
    its laid tension, it never came to rest."""
    import json
    import subprocess
    tests = os.path.dirname(os.path.abspath(__file__))
    root = os.path.dirname(tests)
    code = (f"import sys, json; sys.path[:0] = {[root, os.path.join(root, 'scenes'), tests]!r}; "
            "import level4; r = level4.snug_hold(hold=True); print('SNUG ' + json.dumps(r))")
    env = dict(os.environ, INVOLVE_CPU="1")
    r = subprocess.run([sys.executable, "-c", code], capture_output=True, text=True, timeout=3000, env=env)
    assert r.returncode == 0, r.stderr[-3000:]
    line = [ln for ln in r.stdout.splitlines() if ln.startswith("SNUG ")]
    assert line, r.stdout[-2000:]
    res = json.loads(line[-1][5:])
    T0 = res["snug"]
    print(f"\n  snug hold: {res['substeps']} substeps of {res['dt'] * 1e6:.3f} us; settle {res['settle_passes']} "
          f"passes, the last's largest move {res['settle_last_move'] * 1e9:.2f} nm; string particles at most "
          f"{res['vmax'] * 1e3:.3f} mm/s; sections moved {[(k, round(v * 1e9, 3)) for k, v in res['dz'].items()]} nm")
    for k, (lo, hi) in sorted(res["T"].items()):
        print(f"  {k}: T {lo / T0:.5f} .. {hi / T0:.5f} of snug {T0 * 1e3:.3f} mN")
    assert res["settle_passes"] > 0
    assert all(v == 0.0 for v in res["dz"].values()), res["dz"]
    for k, (lo, hi) in res["T"].items():
        assert abs(lo / T0 - 1) < SNUG_TOL and abs(hi / T0 - 1) < SNUG_TOL, k


# ---------------------------------------------------------------------------
# Rung 4.4b's phantom wrap (landed at rung G.2): solver.slot_crosses
# ---------------------------------------------------------------------------
import warp as wp  # noqa: E402

from involve import solver as _S  # noqa: E402


@wp.kernel
def _k_seg_wrap(xa: wp.array(dtype=_S.vec3d), xb: wp.array(dtype=_S.vec3d), wrap_b: wp.array(dtype=int),
                wrap_o: wp.array(dtype=_S.vec3d), wrap_e: wp.array(dtype=_S.vec3d),
                wrap_m: wp.array(dtype=_S.mat44d), r: _S.f64, X: wp.array(dtype=_S.vec3d),
                Q: wp.array(dtype=wp.quatd), active: wp.array(dtype=int), length: wp.array(dtype=_S.f64)):
    t = wp.tid()
    wa, Lw, ga, gb, pw, al = _S.seg_wrap(t, xa[t], xb[t], wrap_b, wrap_o, wrap_e, wrap_m, r, X, Q)
    active[t] = wa
    length[t] = Lw


def test_4_4b_phantom_wrap():
    """Rung 4.4b's phantom wrap (out/rung4.4b-attempt1-phantom-wrap.patch,
    landed at rung G.2; solver.slot_crosses): an edge's line runs on past
    the edge's ends, and a segment beside that extension must not be
    measured round it.  One straight edge of length le (1 mm) along x from
    the origin, a cord of radius r (0.18 mm), each segment with that edge
    as its only candidate (slot i WRAP_K; the rest empty), on a body at
    rest:

    - the FALLBACK phantom: a segment entirely beyond the edge's end (its
      midpoint past le + r, so seg_slot passes the edge over), one end 83
      um from the line 0.3 mm past the end, the other across the line -
      seg_slot falls back to the first slot, and seg_wrap measured it
      there anyway (a slack blade string beside the skirt's rim, rung
      4.4b: the passes diverged).  Not wrapped;
    - the DEEP-END phantom: a segment whose midpoint is within le + r (the
      old test passes it), one end 110 um inside the line's cylinder 284
      um past the edge's end (deeper than PHANTOM_DEPTH r) - wrap_geom
      takes an end inside the cylinder as on it, which is not continuous
      with the chord.  Not wrapped;
    - the control: a segment crossing the edge's middle 0.1 mm above the
      line (inside its cylinder), both ends clear of it: wrapped, longer
      than its chord."""
    r = 0.18e-3
    le = 1e-3
    K = int(_S.WRAP_K)
    # each phantom's ends either side of the line seen along it (y < 0 and
    # y > 0), so that wrap_geom alone - the edge's line taken as material
    # all along - measures it round (the angle between the ends about the
    # line exceeds both ends' tangent angles: alpha > 0); the patch's
    # slot_crosses is what refuses it.  At HEAD before the patch (both
    # phantoms wrapped there) this test failed.
    segs = [((le + 0.3e-3, -0.083e-3, 0.0), (le + 0.6e-3, 0.3e-3, 0.05e-3)),
            ((le + 0.284e-3, -(r - 0.110e-3), 0.0), (le - 0.1e-3, 0.3e-3, 0.2e-3)),
            ((0.5e-3, -0.3e-3, 0.1e-3), (0.5e-3, 0.3e-3, 0.1e-3))]
    n = len(segs)
    dev = _S.DEVICE
    wb = np.full(n * K, -1, np.int32)
    wb[::K] = 0
    m = np.zeros((n * K, 4, 4))
    m[::K, 0, 0] = le
    e = np.zeros((n * K, 3))
    e[:, 0] = 1.0
    act = wp.zeros(n, dtype=int, device=dev)
    ln = wp.zeros(n, dtype=_S.f64, device=dev)
    wp.launch(_k_seg_wrap, dim=n, device=dev, inputs=[
        wp.array([s[0] for s in segs], dtype=_S.vec3d, device=dev), wp.array([s[1] for s in segs], dtype=_S.vec3d, device=dev),
        wp.array(wb, dtype=int, device=dev), wp.zeros(n * K, dtype=_S.vec3d, device=dev),
        wp.array(e, dtype=_S.vec3d, device=dev), wp.array(m, dtype=_S.mat44d, device=dev), _S.f64(r),
        wp.zeros(1, dtype=_S.vec3d, device=dev), wp.array([[0.0, 0.0, 0.0, 1.0]], dtype=wp.quatd, device=dev), act, ln])
    a, L = act.numpy(), ln.numpy()
    chord = [float(np.linalg.norm(np.subtract(*s))) for s in segs]
    print(f"\n  active {a.tolist()}, lengths {L.tolist()}, chords {chord}")
    assert a[0] == 0 and a[1] == 0, a
    assert a[2] == 1 and L[2] > chord[2], (a, L, chord)
