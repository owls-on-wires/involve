"""Level 1: a cable and a fixed body (INVOLVE-GOAL.md, test ladder)."""

import math

import numpy as np
import pytest

import level1
from involve.monitors import Monitors
from involve.solver import Solver


def test_1_1_pulley(tmp_path):
    """Rung 1.1, calibration case 2 (check_pulley says what and why)."""
    check_pulley(str(tmp_path))


def check_pulley(folder, make=level1.pulley):
    """Rung 1.1, calibration case 2, on the scene `make` builds (level1.pulley;
    rung G.2 runs it on a cylinder guide, levelG.pulley): a cable over a frictionless fixed
    cylinder, one end pulled by a prescribed displacement, a mass on the
    other.  Motion out equals motion in within 0.1 %; tension is equal on
    both sides within 0.1 %.

    Motion is compared between two settled states (before the pull, and
    after it, averaged over the second half of the hold: undamped, the
    cord-and-mass spring keeps whatever ringing the pull left, and the mean
    over many periods is where it is centred).  The expected rise is the
    pull less the change in the cord's stretch, derived in the generator.

    Tension is compared throughout the pull and the hold, at the same
    height on both sides (one cylinder radius below the axis, on the
    straight runs), so the cord's own weight cancels.  What is compared is
    each side's tension as a load cell would read it: the segment's tension
    averaged over a window of eight periods of the cord's lowest axial mode
    (c / 4L, ~1.4 kHz here; window ~6 ms), centred on each instant.  Why not
    the raw single-substep value: that carries the cord's own axial waves,
    which a discrete particle chain excites every time a particle meets the
    curve with its share of the turn (v h / R normal velocity, ~300 entries
    a second at 0.3 m/s), and which are at the two sides in different
    phases.  They are 5e-4 of the tension rms per segment per substep and
    real dynamics of the elastic cord, not friction; the window is far
    shorter than anything the pull or the mass does (the ramp is 0.6 s, the
    mass rings at ~60 Hz and does so on both sides at once).  The raw
    maximum is printed for the record.  The tolerance is the ladder's,
    0.1 %, at every window."""
    sc, ans = make(folder)
    sol = Solver(sc)
    sol.advance(ans["settle"])
    z_ref = -ans["radius"]
    dt = ans["substep"]
    ts, zm, Tp, Tm = [], [], [], []
    n = int(round((ans["ramp"] + ans["hold"]) / dt))
    for _ in range(n + 1):
        x = sol.x.numpy()
        T = sol.tension.numpy()
        mid = 0.5 * (x[:-1] + x[1:])
        side_p = np.where(mid[:, 0] < 0)[0]
        side_m = np.where(mid[:, 0] > 0)[0]
        ip = side_p[np.argmin(np.abs(mid[side_p, 2] - z_ref))]
        im = side_m[np.argmin(np.abs(mid[side_m, 2] - z_ref))]
        ts.append(sol.time)
        zm.append(x[-1, 2])
        Tp.append(T[ip])
        Tm.append(T[im])
        sol.substep()
    ts, zm, Tp, Tm = map(np.array, (ts, zm, Tp, Tm))
    assert np.all(np.isfinite(sol.x.numpy()))

    # Motion: the mass's rise between settled states.
    z0 = zm[0]
    hold = ts >= ans["settle"] + ans["ramp"] + ans["hold"] / 2
    rise = zm[hold].mean() - z0
    print(f"rise {rise:.7f} m, expected {ans['rise']:.7f} m (pull {ans['pull']}): "
          f"error {(rise - ans['rise']) / ans['rise']:.2e}")
    assert abs(rise - ans["rise"]) < 1e-3 * ans["rise"], (rise, ans["rise"])

    # Tension: equal both sides, as read through the window, at every instant.
    w = int(round(8 / ans["f_axial"] / dt))
    k = np.ones(w) / w
    Tp_w = np.convolve(Tp, k, mode="valid")
    Tm_w = np.convolve(Tm, k, mode="valid")
    tw = np.convolve(ts, k, mode="valid")
    rel = np.abs(Tp_w - Tm_w) / (0.5 * (Tp_w + Tm_w))
    raw = np.abs(Tp - Tm) / (0.5 * (Tp + Tm))
    j = int(np.argmax(rel))
    print(f"tension: pulled {Tp.mean():.6f} N, mass side {Tm.mean():.6f} N, m g {ans['T']:.6f} N; "
          f"mean (pulled - mass) / T {np.mean((Tp - Tm) / Tm):+.2e}; window {w * dt * 1e3:.2f} ms: "
          f"worst |dT|/T {rel.max():.2e} at t = {tw[j]:.4f} ({Tp_w[j]:.6f} vs {Tm_w[j]:.6f}); "
          f"raw per substep: rms {np.sqrt(np.mean(raw ** 2)):.2e}, max {raw.max():.2e}")
    assert rel.max() < 1e-3, (rel.max(), tw[j], Tp_w[j], Tm_w[j])


# Rung 1.2: every wrap with every friction coefficient the ladder names.
CAPSTAN = [(w, mu) for w in (90.0, 180.0, 540.0) for mu in (0.05, 0.10, 0.30)]


@pytest.mark.parametrize("wrap,mu", CAPSTAN, ids=[f"{w:.0f}deg-mu{mu:.2f}" for w, mu in CAPSTAN])
def test_1_2_capstan(tmp_path, wrap, mu):
    """Rung 1.2, calibration case 1 (check_capstan says what and why)."""
    check_capstan(str(tmp_path), wrap, mu)


def check_capstan(folder, wrap, mu, make=level1.capstan):
    """Rung 1.2, calibration case 1: the capstan (on the scene `make`
    builds: level1.capstan; rung G.2's levelG.capstan on a guide).  A cord round a fixed
    cylinder with friction mu, wrap theta; a mass holds one side, the other
    end is pulled away along its run at a steady speed until the cord slips
    and lifts the mass.  The holding ratio T_pull / T_hold must equal
    e^(mu theta) (for the 540 deg helix, its lead included: derived in the
    generator) within 5 %, in both of the senses "at slip" has:

    - holding: up to the moment the mass starts to rise, the ratio the wrap
      held, at its largest, is the capstan's.  Too low means it let go
      early, too high that it held more than friction can.
    - slipping: through the slide that follows, the ratio stays the
      capstan's at every instant (the mass is accelerated and rings on its
      cord, so T_hold moves; the ratio across the wrap must not).

    Tensions are read on the straight runs five diameters off each tangent
    point (the cord's own weight between there and the wrap is ~1e-5 of the
    hold), through a window eight periods of the cord's lowest axial mode
    long, as in rung 1.1 and for the same reason: the single-substep tension
    carries the cord's axial waves - except the holding ratio, which is read
    per substep (see below).

    The slip is detected from the mass, not from the contact states: it has
    moved once it has risen more than 1 nm above where it settled.  Held, it
    does not move (the hold end of the wrap is stuck and the hold run's
    tension is the mass's weight; sampled every 2.5 ms it moved less than
    0.01 nm); once the wrap lets go it rises by up to microns per substep,
    so the threshold places the slip within a substep or two."""
    m = _capstan_run(folder, wrap, mu, make=make)
    expect, tol = m["expect"], 0.05
    hold_ratio, slide = m["hold_ratio"], m["slide"]
    j = int(np.argmax(np.abs(slide / expect - 1)))
    print(f"wrap {wrap:.0f} deg mu {mu:.2f}: e^(mu theta) {expect:.5f}; slip at t = {m['t_slip']:.4f} s "
          f"(still before it: |dz| {m['still']:.1e} m); held up to {hold_ratio:.5f} "
          f"({hold_ratio / expect - 1:+.2%}); sliding mean {slide.mean():.5f} ({slide.mean() / expect - 1:+.2%}), "
          f"worst {slide[j]:.5f} ({slide[j] / expect - 1:+.2%}) over {m['slide_time']:.3f} s, "
          f"mass rose {m['rose'] * 1e3:.2f} mm; T_hold {m['T_hold'][0]:.4f}..{m['T_hold'][1]:.4f} N")
    assert m["slide_time"] > 0.1, "too little of the run was a slide to judge"
    assert abs(hold_ratio / expect - 1) < tol, (hold_ratio, expect)
    assert np.all(np.abs(slide / expect - 1) < tol), (slide[j], expect)


def _capstan_run(folder, wrap, mu, make=level1.capstan, **resolution):
    """Rung 1.2's run (level1.capstan; `resolution` is passed through to it:
    spacing, substep), and its measures: the holding ratio up to the slip
    (per substep) and the sliding ratio in every window from one window
    after it (test_1_2_capstan says why each is read as it is)."""
    sc, ans = make(folder, wrap_deg=wrap, mu=mu, **resolution)
    sol = Solver(sc)
    sol.advance(ans["settle"])
    dt = ans["substep"]
    ts, zm, Tp, Th = [], [], [], []
    n = int(round((ans["ramp"] + ans["run"]) / dt))
    for _ in range(n + 1):
        x = sol.x.numpy()
        T = sol.tension.numpy()
        mid = 0.5 * (x[:-1] + x[1:])
        ip = int(np.argmin(np.linalg.norm(mid - ans["probe_pull"], axis=1)))
        ih = int(np.argmin(np.linalg.norm(mid - ans["probe_hold"], axis=1)))
        ts.append(sol.time)
        zm.append(x[-1, 2])
        Tp.append(T[ip])
        Th.append(T[ih])
        sol.substep()
    ts, zm, Tp, Th = map(np.array, (ts, zm, Tp, Th))
    assert np.all(np.isfinite(sol.x.numpy()))

    w = int(round(8 / ans["f_axial"] / dt))
    k = np.ones(w) / w
    Tp_w = np.convolve(Tp, k, mode="valid")
    Th_w = np.convolve(Th, k, mode="valid")
    ratio = Tp_w / Th_w
    tw = np.convolve(ts, k, mode="valid")

    rise = zm - zm[0]
    moved = np.where(rise > 1e-9)[0]
    assert len(moved), "the cord never slipped: the mass did not rise"
    t_slip = ts[moved[0]]
    # Holding: the largest ratio before the slip, per substep, not through
    # the window - while it holds, the pulled run's tension climbs at
    # EA / L x the pull speed (~1 kN/s here), and a 4 ms window centred
    # 2 ms before the slip read 6 % low on a load it had in fact held.  The
    # per-substep values carry the axial-wave noise (~1e-3, rung 1.1),
    # far inside the tolerance.
    hold_ratio = (Tp[:moved[0]] / Th[:moved[0]]).max()
    # the slide: windows from one window after the slip, through the end
    sliding = tw >= t_slip + w * dt
    return {"expect": ans["ratio"], "hold_ratio": hold_ratio, "slide": ratio[sliding], "t_slip": t_slip,
            "still": np.abs(rise[:moved[0]]).max(), "slide_time": sliding.sum() * dt, "rose": rise[-1],
            "T_hold": (Th_w[sliding].min(), Th_w[sliding].max()), "particles": sol.x.shape[0],
            "substep": dt, "spacing": ans["spacing"]}


def _run_directions(x, near_lo, near_hi):
    """The bend the cord makes over the edge (the world y axis, through the
    origin), measured from the particles: the straight runs either side,
    each the principal direction of its particles between near_lo and
    near_hi from the edge line, and the angle between the cord's direction
    of travel along one and along the other."""
    dist = np.hypot(x[:, 0], x[:, 2])
    k0 = int(np.argmin(dist))                   # the particle nearest the edge splits the runs
    idx = np.arange(len(x))
    sel = (dist > near_lo) & (dist < near_hi)

    def outward(P):
        c = P.mean(axis=0)
        v = np.linalg.svd(P - c)[2][0]
        return v if np.dot(v, c) > 0 else -v
    o_pull = outward(x[sel & (idx < k0)])       # the pulled run (particle 0 is its end)
    o_hold = outward(x[sel & (idx > k0)])
    # travelling up the hold run (-o_hold) and then out along the pulled run (o_pull)
    return math.acos(np.clip(np.dot(-o_hold, o_pull), -1.0, 1.0))


# Rung 1.3: two bends, two friction coefficients.
HOLE = [(b, mu) for b in (30.0, 60.0) for mu in (0.10, 0.30)]


@pytest.mark.parametrize("bend,mu", HOLE, ids=[f"{b:.0f}deg-mu{mu:.2f}" for b, mu in HOLE])
def test_1_3_hole(tmp_path, bend, mu):
    """Rung 1.3: a cable through a hole in a fixed plate, pulled through at
    an angle so it bends over the hole's top edge (a sharp 90 deg edge; the
    cord's centre wraps it at the cord's radius).  A mass hangs from the
    cord below the plate; the pulled end is drawn away along its run at a
    steady speed.  Two properties:

    - It slides freely: once sliding, the mass rises at the pull's speed.
      Read from a straight-line fit of the mass's height over the second half
      of the run (the stretch is steady there, so the mass moves exactly as
      the pulled end does); tolerance 0.1 %, calibration case 2's for
      'motion in equals motion out'.
    - The friction at the hole's edge is the capstan's for the bend the cord
      actually makes, theta, measured every substep from the particle
      positions (_run_directions), not taken from the scene.

    Why the second is tested as T_pull / T_hold = e^(mu theta) within 5 %,
    and not as the ladder's 'T_pull / T_hold <= e^(mu theta)'.  For a cord
    without bending stiffness sliding steadily over an edge, the ratio is not
    bounded by the capstan, it EQUALS it: the cord's centreline wraps the
    edge on a circle of the cord's radius and dT/ds = mu T kappa along it,
    so the bound is attained.  A strict inequality on a computed value that
    should equal its bound is not a test - it passes or fails on rounding
    (and an edge that held no friction at all would pass it).  The property
    the ladder asks about - the hole's edges hold no more than the capstan
    allows for the bend, i.e. the hole does not grab the cord - is checked
    the way calibration case 1 checks the capstan: within its 5 %, both
    sides.  The strict comparison is printed for the record.  (Before the
    solver work this rung brought, the edge's 'friction' was 30 kN against
    a 1 N hold: a particle on the wall's side of the edge was signed inside
    the plate and thrown through it.)

    Tensions are read on the straight runs five diameters off the edge,
    through a window of eight periods of the cord's lowest axial mode, as
    in rungs 1.1 and 1.2; the cord's weight between each probe and the edge
    (w x height, ~3e-5 of the hold) is taken off.  The slip is found from
    the mass as in rung 1.2 (risen more than 1 nm); the slide is judged from
    one window after it to the end."""
    sc, ans = level1.hole(str(tmp_path), mu=mu, bend_deg=bend)
    sol = Solver(sc)
    sol.advance(ans["settle"])
    dt = ans["substep"]
    d = ans["diameter"]
    probe_p = ans["edge"] + ans["u_pull"] * 5 * d
    probe_h = ans["edge"] + ans["u_hold"] * 5 * d
    ts, zm, Tp, Th, th = [], [], [], [], []
    n = int(round((ans["ramp"] + ans["run"]) / dt))
    for _ in range(n + 1):
        x = sol.x.numpy()
        T = sol.tension.numpy()
        mid = 0.5 * (x[:-1] + x[1:])
        ip = int(np.argmin(np.linalg.norm(mid - probe_p, axis=1)))
        ih = int(np.argmin(np.linalg.norm(mid - probe_h, axis=1)))
        ts.append(sol.time)
        zm.append(x[-1, 2])
        # tension at the edge from each probe: the cord between is straight,
        # dT = w dz along it (the pulled probe is above the edge, the hold
        # probe below)
        Tp.append(T[ip] - ans["w"] * (mid[ip, 2] - ans["edge"][2]))
        Th.append(T[ih] + ans["w"] * (ans["edge"][2] - mid[ih, 2]))
        th.append(_run_directions(x, 4 * d, 20 * d))
        sol.substep()
    ts, zm, Tp, Th, th = map(np.array, (ts, zm, Tp, Th, th))
    assert np.all(np.isfinite(sol.x.numpy()))

    # Slides freely: the mass's speed over the second half of the run.
    rise = zm - zm[0]
    moved = np.where(rise > 1e-9)[0]
    assert len(moved), "the cord never slid: the mass did not rise"
    t_slip = ts[moved[0]]
    late = ts >= ans["settle"] + ans["ramp"] + ans["run"] / 2
    speed = np.polyfit(ts[late], zm[late], 1)[0]

    # Friction at the edge, through the window, against the bend measured
    # in the same window.
    w = int(round(8 / ans["f_axial"] / dt))
    k = np.ones(w) / w
    ratio = np.convolve(Tp, k, mode="valid") / np.convolve(Th, k, mode="valid")
    theta = np.convolve(th, k, mode="valid")
    tw = np.convolve(ts, k, mode="valid")
    cap = np.exp(mu * theta)
    sliding = tw >= t_slip + w * dt
    rel = ratio[sliding] / cap[sliding] - 1
    j = int(np.argmax(np.abs(rel)))
    print(f"bend {bend:.0f} deg mu {mu:.2f}: slip at t = {t_slip:.4f} s; measured bend "
          f"{math.degrees(theta[sliding].min()):.3f}..{math.degrees(theta[sliding].max()):.3f} deg; "
          f"ratio / e^(mu theta): mean {rel.mean():+.3%}, worst {rel[j]:+.3%} (ratio {ratio[sliding][j]:.5f} vs "
          f"{cap[sliding][j]:.5f}); strictly <= e^(mu theta) in {np.mean(rel <= 0):.0%} of windows (largest excess {rel.max():+.3%}); "
          f"mass speed {speed:.6f} m/s vs pull {ans['speed']} ({speed / ans['speed'] - 1:+.2e}); "
          f"mass rose {rise[-1] * 1e3:.2f} mm")
    assert sliding.sum() * dt > 0.1, "too little of the run was a slide to judge"
    assert abs(speed / ans["speed"] - 1) < 1e-3, (speed, ans["speed"])
    assert np.all(np.abs(rel) < 0.05), (ratio[sliding][j], cap[sliding][j])


# Rung 1.4: the saber's speed over a lip, two friction coefficients.
LIP = (0.10, 0.30)


@pytest.mark.parametrize("mu", LIP)
def test_1_4_lip(tmp_path, mu):
    """Rung 1.4 (check_lip says what and why)."""
    check_lip(str(tmp_path), mu)


def check_lip(folder, mu, make=level1.lip):
    """Rung 1.4 on the scene `make` builds (level1.lip; rung G.2's
    levelG.lip on edge guides): a cable over a 0.5 mm wall's lip (a sharp edge, the cord's
    centre wrapping it at the cord's 0.18 mm radius), bent 90 deg, sliding
    at the saber's 440 mm/s for 2 s (level1.lip).  A mass hangs from the
    cord on the wall's outer side; the pulled end is drawn away over the
    wall.  Two properties, both as the ladder states them:

    - No particle is ever on the wrong side of the wall.  Checked after
      every substep from the first (settle, ramp and run), which is finer
      than any output rate: no particle centre lies in the wall's quarter
      behind both the lip's faces (x . n_out < 0 and x . n_top < 0, the
      planes of the outer and top faces through the edge).  A particle that
      tunnelled through the 0.5 mm wall, or sat inside it, is there.
    - The tension ratio across the lip is e^(mu pi / 2) within 5 %
      (calibration case 1's tolerance), in every window of the 2 s run at
      full speed.  Tensions are read on the straight runs five diameters off
      the edge (the hold side's corrected by the weight of the cord between
      probe and edge), through a window of eight periods of the slowest
      load-cell mode, the mass bouncing on the hanging run at its longest
      (the windows of rungs 1.1 - 1.3 are eight periods of the cord's axial
      mode, which here is far faster).  The bend the cord makes is measured
      from the particles (_run_directions) and must be the scene's 90 deg
      within 1 deg, so the ladder's e^(mu pi / 2) is the capstan for the
      bend the cord actually makes."""
    m = _lip_run(folder, mu, make=make)
    rel, th = m["rel"], m["bend"]
    j = int(np.argmax(np.abs(rel)))
    print(f"mu {mu:.2f}: {m['run_time']:.2f} s at full speed, {len(rel)} windows of {m['window'] * 1e3:.0f} ms; "
          f"ratio / e^(mu pi/2) ({m['expect']:.5f}): mean {rel.mean():+.3%}, worst {rel[j]:+.3%}; "
          f"bend {math.degrees(th.min()):.3f}..{math.degrees(th.max()):.3f} deg; "
          f"hold {m['T_hold']:.4f} N (m g {m['mg']:.4f}); peak segment tension {m['peak']:.3f} N; "
          f"particles on the wrong side, summed over every substep: {m['wrong']}")
    assert m["wrong"] == 0
    assert np.all(np.abs(th - m["bend_scene"]) < math.radians(1.0)), (math.degrees(th.min()), math.degrees(th.max()))
    assert m["run_time"] >= m["run"] - m["substep"]
    assert np.all(np.abs(rel) < 0.05), (m["ratio"][j], m["expect"])


def _lip_run(folder, mu, make=level1.lip, **kw):
    """Rung 1.4's run (level1.lip; `kw` is passed through to it: spacing,
    substep, run), and its measures: the particles on the wrong side of the
    wall summed over every substep, and, at full speed, the tension ratio
    across the lip in every window and the bend measured from the particles
    (test_1_4_lip says why each is read as it is)."""
    sc, ans = make(folder, mu=mu, **kw)
    sol = Solver(sc)
    dt = ans["substep"]
    d = ans["diameter"]
    probe_p = ans["edge"] + ans["u_pull"] * 5 * d
    probe_h = ans["edge"] + ans["u_hold"] * 5 * d
    n_out, n_top = ans["n_out"], ans["n_top"]
    t_run = ans["settle"] + ans["ramp"]
    ts, Tp, Th, th, worst = [], [], [], [], []
    wrong = 0
    n = int(round((ans["settle"] + ans["ramp"] + ans["run"]) / dt))
    for _ in range(n):
        sol.substep()
        x = sol.x.numpy()
        bad = (x @ n_out < 0) & (x @ n_top < 0)
        wrong += int(bad.sum())
        if sol.time < t_run - 1e-9:
            continue
        T = sol.tension.numpy()
        mid = 0.5 * (x[:-1] + x[1:])
        ip = int(np.argmin(np.linalg.norm(mid - probe_p, axis=1)))
        ih = int(np.argmin(np.linalg.norm(mid - probe_h, axis=1)))
        ts.append(sol.time)
        Tp.append(T[ip])
        Th.append(T[ih] + ans["w"] * (ans["edge"][2] - mid[ih, 2]))
        th.append(_run_directions(x, 4 * d, 20 * d))
        worst.append(T.max())
    ts, Tp, Th, th, worst = map(np.array, (ts, Tp, Th, th, worst))
    assert np.all(np.isfinite(sol.x.numpy()))

    w = int(round(8 / ans["f_mass"] / dt))
    k = np.ones(w) / w
    ratio = np.convolve(Tp, k, mode="valid") / np.convolve(Th, k, mode="valid")
    return {"expect": ans["ratio"], "ratio": ratio, "rel": ratio / ans["ratio"] - 1, "bend": th,
            "bend_scene": ans["bend"], "wrong": wrong, "run_time": len(ts) * dt, "run": ans["run"],
            "window": w * dt, "T_hold": Th.mean(), "mg": ans["T_hold"], "peak": worst.max(),
            "substep": dt, "spacing": ans["spacing"], "particles": sol.x.shape[0]}


def _knot_run(folder, hole_d, make=level1.knot):
    """Rung 1.5's run: the scene (level1.knot), every substep's state
    through the monitors, and the record the test reads - the time, the
    bead's centre, its side of the hole's plane, the pulled run's tension
    at its middle segment, and the largest tension of any segment."""
    sc, ans = make(folder, hole_d=hole_d)
    sol = Solver(sc)
    mon = Monitors(sol)
    (kn,) = mon.knots
    kb = kn["particle"]
    mid = kb // 2                     # the pulled run is particles 0 .. kb (particle 0 its end)
    n = int(round((ans["settle"] + ans["ramp"] + ans["dwell"]) / ans["substep"]))
    ts, xb, side, Tm, Tall = [], [], [], [], []
    for _ in range(n):
        sol.substep()
        st = sol.state()
        mon.check(st)
        ts.append(st["t"])
        xb.append(st["x"][kb])
        side.append(float(np.dot(st["x"][kb] - ans["hole_point"], ans["hole_normal"])))
        Tm.append(st["tension"][mid])
        # NaN-safe: a NaN anywhere makes the run's peak NaN, which fails the bound
        Tall.append(float(np.max(st["tension"])) if np.all(np.isfinite(st["tension"])) else math.nan)
    assert np.all(np.isfinite(sol.x.numpy()))
    return sc, ans, mon, np.array(ts), np.array(xb), np.array(side), np.array(Tm), np.array(Tall)


# Hole diameters, in cord diameters, against the 2d bead: three it does not
# fit (rung 1.5's 1.2d, and two whose rims meet the bead at 49 and 64 deg
# from the axis rather than 37, the seat's half-angle asin(R_h / R_b)), and
# the ladder's 3d, which it does.
KNOT = [1.2, 1.5, 1.8, 3.0]


@pytest.mark.parametrize("hole_d", KNOT, ids=[f"hole{h:.1f}d" for h in KNOT])
def test_1_5_knot(tmp_path, hole_d):
    """Rung 1.5, calibration case 6 (check_knot says what and why)."""
    check_knot(str(tmp_path / f"hole{hole_d}"), hole_d)


def check_knot(folder, hole_d, make=level1.knot, body="plate"):
    """Rung 1.5, calibration case 6, and the knot_through monitor's negative
    test, on the scene `make` builds (level1.knot; rung G.2's levelG.knot on
    an aperture guide): a bead of 2d on a cord of d, pulled against a hole in a fixed
    plate (level1.knot: the bead under the plate, the cord pulled up
    through the hole by a prescribed displacement that would load it to
    1.2 x 100 N if the bead holds, the pulled run leaning 1 deg).  The same
    scene at every hole size, only the hole changed; whether the bead fits
    is the generator's R_b < R_h, never the run's:

    - a hole it does not fit (1.2 d, the ladder's; and 1.5 d, 1.8 d): the
      bead HOLDS 100 N, because it does not fit - at any size, not one.
      knot_through is silent for the whole run; the pulled run's tension
      reaches the 100 N and stays at or above it for the whole dwell (the
      pull has stopped; nothing else holds the cord); through the dwell
      the bead stays seated on the rim - its centre within one cord radius
      of the rest height the generator derives from the bead's and the
      hole's radii, sqrt(R_b^2 - R_h^2) under the bottom face, and within
      the hole's radius of its axis: not wedged into the hole, not thrown
      off the seat.
    - 3 d: the bead PASSES.  knot_through fires, exactly once, at the
      substep in which the bead's centre crossed the hole's plane; the bead
      ends with its whole sphere past the plate's far face; and the pulled
      run never carried more than 1 % of the 100 N (the hole never took
      the load: the pull slid the cord through it).

    At every size no segment of the cord ever carries more than twice the
    tension the pull alone would put in it (2 x 1.2 x 100 N): a blow-up -
    as the review of the first version of this rung found at 1.5 d and
    1.8 d, 35 kN on a segment beside the bead - cannot pass for a hold,
    nor a cord thrown through the hole for a pass.

    The 3 d run is the monitor's negative test (INVOLVE-GOAL.md: a monitor
    that has never fired is untested); the others are its silence where it
    must be silent.  The tension is read raw per substep: the hold is a
    static load at the end of a slow pull, and the windowed reads of rungs
    1.1 - 1.4 are about comparing two sides to 0.1 % - 5 %, not about a
    load reaching a bound."""
    sc, ans, mon, ts, xb, side, Tm, Tall = _knot_run(folder, hole_d, make=make)
    r = sc.cables[0].diameter / 2
    h = ans["thickness"] / 2
    bound = 2 * ans["overload"] * ans["hold"]
    peak = np.nanmax(Tall) if np.all(np.isfinite(Tall)) else math.inf
    off = np.hypot(xb[:, 0], xb[:, 1])
    if not ans["fits"]:
        dwell = ts >= ans["settle"] + ans["ramp"]
        print(f"hole {hole_d} d (does not fit): events {[e.as_dict() for e in mon.events]}; pulled run at the "
              f"dwell {Tm[dwell].min():.3f}..{Tm[dwell].max():.3f} N (hold {ans['hold']} N, the pull's stretch "
              f"alone {ans['T_held']:.3f} N); bead centre at the dwell z {xb[dwell, 2].min() * 1e3:.4f}.."
              f"{xb[dwell, 2].max() * 1e3:.4f} mm, rest {ans['z_rest'] * 1e3:.4f} mm, up to "
              f"{off[dwell].max() * 1e6:.2f} um off the axis (hole radius {ans['R_h'] * 1e6:.1f} um); nearest the "
              f"plane {side.min() * 1e3:.4f} mm; peak segment tension {peak:.3f} N (bound {bound:.0f} N)")
        assert mon.events == []
        assert np.all(Tm[dwell] >= ans["hold"]), Tm[dwell].min()
        assert np.all(np.abs(xb[dwell, 2] - ans["z_rest"]) < r), (xb[dwell, 2].min(), xb[dwell, 2].max(), ans["z_rest"])
        assert np.all(off[dwell] < ans["R_h"]), off[dwell].max()
        assert peak < bound, peak
        return
    crossed = np.where(side < 0)[0]
    print(f"hole {hole_d} d (fits): events {[e.as_dict() for e in mon.events]}; bead crossed the plane at "
          f"t = {ts[crossed[0]] if len(crossed) else None}; bead ends z {xb[-1, 2] * 1e3:.4f} mm "
          f"(its bottom {(xb[-1, 2] - ans['R_b']) * 1e3:.4f} mm, far face {h * 1e3:.4f} mm); "
          f"pulled run peak {Tm.max():.5f} N; peak segment tension {peak:.5f} N")
    assert len(mon.events) == 1, mon.events
    (e,) = mon.events
    assert e.monitor == "knot_through" and e.cable == sc.cables[0].name and e.body == body
    assert len(crossed) and e.t == ts[crossed[0]], (e.t, ts[crossed[0]] if len(crossed) else None)
    assert xb[-1, 2] - ans["R_b"] > h
    assert Tm.max() < 0.01 * ans["hold"], Tm.max()
    assert peak < bound, peak


# Rung 1.6, calibration case 9: resolution convergence.  The ladder names
# rungs 1.2 and 1.4; one representative case of each (the ladder's "Rung 1.2
# and 1.4 at half spacing and half substep", not every wrap and mu again).
CONVERGE_CAPSTAN = (180.0, 0.10)
CONVERGE_LIP_MU = 0.10
# The lip's slide for this rung, shorter than rung 1.4's 2 s (see
# test_1_6_lip_convergence).
CONVERGE_LIP_RUN = 0.5
TOL = 0.05                      # the tolerance of each measure, rungs 1.2 and 1.4 (calibration case 1)


def _moved(fine, base):
    return fine / base - 1


def test_1_6_capstan_convergence(tmp_path):
    """Rung 1.6, calibration case 9, rung 1.2's half
    (check_capstan_convergence says what and why)."""
    check_capstan_convergence(tmp_path)


def check_capstan_convergence(tmp_path, make=level1.capstan):
    """Rung 1.6, calibration case 9, rung 1.2's half (on the scene `make`
    builds; rung G.2 runs it on a guide): the capstan at 180 deg,
    mu 0.10, run at the generator's resolution (level1.capstan's spacing
    and substep) and again at half of each - twice the particles, twice the
    substeps.  Each of rung 1.2's measures must move by less than its own
    tolerance (5 %) from the full-resolution value:

    - the holding ratio (largest per-substep T_pull / T_hold before the
      slip);
    - the sliding ratio - its mean over the slide, the answer the windows
      sample, and each end of its range (the worst windows below and above,
      the values rung 1.2 judges every window by).

    The refined run is also judged by rung 1.2 itself (both measures within
    5 % of e^(mu theta)): an answer that converged onto the wrong value
    would not pass a rung, it would only have stopped moving.  Both
    resolutions are read from the run (the generator's own defaults, then
    half of each), not typed here."""
    wrap, mu = CONVERGE_CAPSTAN
    base = _capstan_run(str(tmp_path / "full"), wrap, mu, make=make)
    fine = _capstan_run(str(tmp_path / "half"), wrap, mu, make=make, spacing=base["spacing"] / 2,
                        substep=base["substep"] / 2)
    assert fine["particles"] > 1.8 * base["particles"]          # the halving reached the scene
    expect = base["expect"]
    measures = {
        "holding ratio": (base["hold_ratio"], fine["hold_ratio"]),
        "sliding ratio, mean": (base["slide"].mean(), fine["slide"].mean()),
        "sliding ratio, lowest window": (base["slide"].min(), fine["slide"].min()),
        "sliding ratio, highest window": (base["slide"].max(), fine["slide"].max()),
    }
    print(f"capstan {wrap:.0f} deg mu {mu:.2f}, e^(mu theta) {expect:.5f}: spacing {base['spacing'] * 1e3:.3f} -> "
          f"{fine['spacing'] * 1e3:.3f} mm, substep {base['substep'] * 1e6:.0f} -> {fine['substep'] * 1e6:.0f} us, "
          f"{base['particles']} -> {fine['particles']} particles; slip at {base['t_slip']:.4f} -> {fine['t_slip']:.4f} s")
    for name, (b, f) in measures.items():
        print(f"  {name}: {b:.5f} -> {f:.5f} (moved {_moved(f, b):+.3%}; vs e^(mu theta) {b / expect - 1:+.3%} -> "
              f"{f / expect - 1:+.3%})")
    for name, (b, f) in measures.items():
        assert abs(_moved(f, b)) < TOL, (name, b, f)
    assert fine["slide_time"] > 0.1, "too little of the refined run was a slide to judge"
    assert abs(fine["hold_ratio"] / expect - 1) < TOL, (fine["hold_ratio"], expect)
    assert np.all(np.abs(fine["slide"] / expect - 1) < TOL), (fine["slide"].min(), fine["slide"].max(), expect)


def test_1_6_lip_convergence(tmp_path):
    """Rung 1.6, calibration case 9, rung 1.4's half
    (check_lip_convergence says what and why)."""
    check_lip_convergence(tmp_path)


def check_lip_convergence(tmp_path, make=level1.lip):
    """Rung 1.6, calibration case 9, rung 1.4's half (on the scene `make`
    builds; rung G.2 runs it on edge guides): the cord over the
    0.5 mm lip at 440 mm/s, mu 0.10, run at the generator's resolution
    (level1.lip: spacing the cord's radius, 0.1 ms) and again at half of
    each.  Each of rung 1.4's measures must move by less than its own
    tolerance from the full-resolution value:

    - never on the wrong side of the wall: a check, not a number, so it
      "moves" only by failing - both runs must count zero particles behind
      the lip's faces, summed over every substep (the refined run has twice
      the particles and twice the substeps in which to tunnel);
    - the tension ratio across the lip: its mean over the slide and each end
      of its range (the lowest and highest window), each within 5 % of the
      full-resolution value.  The bend measured from the particles is
      printed beside it, and the refined run is also judged by rung 1.4
      itself (every window within 5 % of e^(mu pi / 2), the bend 90 deg
      within 1 deg): converging onto a wrong answer would not pass.

    The slide is CONVERGE_LIP_RUN (0.5 s), not rung 1.4's 2 s, at BOTH
    resolutions, so the two runs see the same scene (the mass's drop, and
    with it the slowest load-cell mode and the window, follow the run's
    length) - rung 1.4 at full length takes 240 s per mu, and the refined
    run about three times that.  What is compared is a ratio of tensions
    in a steady slide, which needs a slide several windows long, not 2 s
    of it: the window here is eight periods of the mass's bounce, ~86 ms,
    so the 0.5 s slide is about six independent windows (thousands of
    overlapping ones), and the ratio does not drift along the slide (rung
    1.4 read every window of its 2 s within +2.1 % of e^(mu pi/2) at mu
    0.1; this rung's 0.5 s, +2.04 % .. +2.10 %).  Tunnelling is checked over the whole run at both
    resolutions, as in rung 1.4: the settle, the ramp up to full speed and
    the slide.

    What does move with the resolution (measured when this rung was built):
    the ratio reads +2.07 % over e^(mu pi/2) at 0.1 ms and +0.44 % at
    0.05 ms.  That is the drag of the cable's stiffness-proportional
    damping where the cord's curvature jumps at the lip (INVOLVE-GOAL.md,
    known limitations): its coefficient is beta_damping x the substep, so
    it halves - and more - with the substep.  It converges toward the
    capstan, and is a third of the tolerance at the full resolution."""
    mu = CONVERGE_LIP_MU
    base = _lip_run(str(tmp_path / "full"), mu, make=make, run=CONVERGE_LIP_RUN)
    fine = _lip_run(str(tmp_path / "half"), mu, make=make, run=CONVERGE_LIP_RUN,
                    spacing=base["spacing"] / 2, substep=base["substep"] / 2)
    assert fine["particles"] > 1.8 * base["particles"]          # the halving reached the scene
    assert abs(fine["window"] - base["window"]) < base["substep"]  # the same window at both: the same scene
    expect = base["expect"]
    measures = {
        "tension ratio, mean": (base["ratio"].mean(), fine["ratio"].mean()),
        "tension ratio, lowest window": (base["ratio"].min(), fine["ratio"].min()),
        "tension ratio, highest window": (base["ratio"].max(), fine["ratio"].max()),
    }
    print(f"lip mu {mu:.2f}, e^(mu pi/2) {expect:.5f}, {CONVERGE_LIP_RUN} s slide: spacing "
          f"{base['spacing'] * 1e3:.3f} -> {fine['spacing'] * 1e3:.3f} mm, substep {base['substep'] * 1e6:.0f} -> "
          f"{fine['substep'] * 1e6:.0f} us, {base['particles']} -> {fine['particles']} particles; windows of "
          f"{base['window'] * 1e3:.0f} ms; on the wrong side, summed over every substep: {base['wrong']} -> "
          f"{fine['wrong']}; bend {math.degrees(base['bend'].min()):.3f}..{math.degrees(base['bend'].max()):.3f} -> "
          f"{math.degrees(fine['bend'].min()):.3f}..{math.degrees(fine['bend'].max()):.3f} deg; peak segment "
          f"tension {base['peak']:.3f} -> {fine['peak']:.3f} N")
    for name, (b, f) in measures.items():
        print(f"  {name}: {b:.5f} -> {f:.5f} (moved {_moved(f, b):+.3%}; vs e^(mu pi/2) {b / expect - 1:+.3%} -> "
              f"{f / expect - 1:+.3%})")
    assert base["wrong"] == 0 and fine["wrong"] == 0, (base["wrong"], fine["wrong"])
    for name, (b, f) in measures.items():
        assert abs(_moved(f, b)) < TOL, (name, b, f)
    assert fine["run_time"] >= fine["run"] - fine["substep"]
    assert np.all(np.abs(fine["bend"] - fine["bend_scene"]) < math.radians(1.0))
    assert np.all(np.abs(fine["rel"]) < TOL), (fine["rel"].min(), fine["rel"].max())


# Rung 1.7: calibration case 8, determinism.
# What a trajectory frame records (Solver.state), every array of it: the
# ladder names x, X, Q, tension and ctype; the rest (velocities, reactions,
# contact bodies and depths, the forces the cord puts on the plate) cost
# nothing more to compare and would show a difference first.
DET_FIELDS = ("x", "v", "X", "Q", "V", "W", "tension", "ctype", "cbody", "reaction", "contact_depth",
              "F_cable", "T_cable")


def _det_trajectory(path, nudge=False):
    """Run the scene at `path` (written by level1.determinism) from a fresh
    Solver and return its frames: one at t = 0 and one every output
    interval, each a dict of DET_FIELDS (host copies).  `nudge` moves one
    particle of the pulled run up by one ulp before the first substep (the
    test's control: the comparison must see that)."""
    from involve import Scene
    sc = Scene.load(path)
    dt = sc.solver.substep
    every = int(round(1.0 / (sc.scenario.output_rate * dt)))
    frames = int(round(sc.scenario.duration / (every * dt)))
    sol = Solver(sc)
    if nudge:
        x = sol.x.numpy()
        k = sol.n // 4
        x[k, 2] = np.nextafter(x[k, 2], np.inf)
        sol.x.assign(x)

    def frame():
        st = sol.state()
        return {f: np.array(st[f], copy=True) for f in DET_FIELDS}
    out = [frame()]
    for _ in range(frames):
        for _ in range(every):
            sol.substep()
        out.append(frame())
    return out


def _det_digest(traj):
    """SHA-256 of a trajectory: every frame's DET_FIELDS in that order, each
    as its dtype, shape and raw bytes (so a reshape or a dtype change cannot
    collide with the same bytes)."""
    import hashlib
    h = hashlib.sha256()
    for fr in traj:
        for f in DET_FIELDS:
            a = np.ascontiguousarray(fr[f])
            h.update(f"{f}:{a.dtype.str}:{a.shape}".encode())
            h.update(a.tobytes())
    return h.hexdigest()


def _det_child(path):
    """Entry point for the separate processes: print the digest of one run."""
    print("DIGEST", _det_digest(_det_trajectory(path)))


def test_1_7_determinism(tmp_path):
    """Rung 1.7, calibration case 8: the same scene on the same hardware
    produces the same trajectory, to the bit (INVOLVE-GOAL.md, physics
    model: determinism).  The scene is rung 1.3's hole at 60 deg and mu 0.3
    (level1.determinism): contact caught on a sharp edge, held by friction,
    let go when the reaction leaves the cone, sliding - every state decision
    the solver takes from a computed value.

    Two checks, as the ladder asks:
    - in this process, two fresh Solvers on the same scene file: every
      frame's every array np.array_equal (bits, not allclose; NaN would
      fail it, and the run is checked finite besides);
    - in two separate processes (subprocess, so a fresh Warp, CUDA context,
      module load and BVH build each): the SHA-256 of the whole trajectory,
      equal to each other and to this process's.
    The comparison could pass vacuously (a frame that recorded nothing that
    moves, a hash of the wrong thing), so: a third run with one particle
    moved by one ulp at t = 0 must differ - the check sees the smallest
    change a float64 can make - and the run must have had contacts both
    stuck and slipping."""
    import os
    import subprocess
    import sys
    import time
    from involve.solver import C_SLIP, C_STICK
    sc, ans = level1.determinism(str(tmp_path))
    path = ans["path"]

    t0 = time.time()
    a = _det_trajectory(path)
    b = _det_trajectory(path)
    t_run = (time.time() - t0) / 2
    assert len(a) == len(b) == ans["frames"] + 1
    assert all(np.all(np.isfinite(fr["x"])) for fr in a)
    ct = np.array([fr["ctype"] for fr in a])
    assert (ct == C_STICK).any() and (ct == C_SLIP).any(), "the run never both stuck and slipped"
    differ = [(i, f) for i, (fa, fb) in enumerate(zip(a, b)) for f in DET_FIELDS
              if not np.array_equal(fa[f], fb[f])]
    first = differ[0] if differ else None
    print(f"in process: {len(a)} frames x {len(DET_FIELDS)} arrays, {t_run:.1f} s a run; "
          f"stuck in {np.mean((ct == C_STICK).any(axis=1)):.0%} of frames, slipping in "
          f"{np.mean((ct == C_SLIP).any(axis=1)):.0%}; differing (frame, array): {len(differ)}, first {first}")
    assert not differ, f"two runs in one process differ, first at frame {first[0]} (t = {first[0] * ans['every'] * ans['substep']:.4f} s) in {first[1]}"
    digest = _det_digest(a)

    # The control: one ulp must show.
    c = _det_trajectory(path, nudge=True)
    assert _det_digest(c) != digest, "a one-ulp change at t = 0 left the trajectory's digest unchanged"
    n_moved = sum(not np.array_equal(fa["x"], fc["x"]) for fa, fc in zip(a, c))
    print(f"control: one ulp on one particle at t = 0 changes x in {n_moved} of {len(a)} frames")

    # Two separate processes.
    tests = os.path.dirname(os.path.abspath(__file__))
    root = os.path.dirname(tests)
    code = (f"import sys; sys.path[:0] = {[root, os.path.join(root, 'scenes'), tests]!r}; "
            f"import test_level1; test_level1._det_child({path!r})")
    digests = []
    for _ in range(2):
        r = subprocess.run([sys.executable, "-c", code], capture_output=True, text=True, timeout=600)
        assert r.returncode == 0, r.stderr[-2000:]
        line = [ln for ln in r.stdout.splitlines() if ln.startswith("DIGEST ")]
        assert line, r.stdout[-2000:]
        digests.append(line[-1].split()[1])
    print(f"SHA-256: this process {digest}; processes {digests[0]}, {digests[1]}")
    assert digests[0] == digests[1] == digest
