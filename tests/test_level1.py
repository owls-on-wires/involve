"""Level 1: a cable and a fixed body (INVOLVE-GOAL.md, test ladder)."""

import numpy as np
import pytest

import level1
from involve.solver import Solver


def test_1_1_pulley(tmp_path):
    """Rung 1.1, calibration case 2: a cable over a frictionless fixed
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
    sc, ans = level1.pulley(str(tmp_path))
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
    """Rung 1.2, calibration case 1: the capstan.  A cord round a fixed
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
    sc, ans = level1.capstan(str(tmp_path), wrap_deg=wrap, mu=mu)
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
    expect = ans["ratio"]
    tol = 0.05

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
    slide = ratio[sliding]
    j = int(np.argmax(np.abs(slide / expect - 1)))
    print(f"wrap {wrap:.0f} deg mu {mu:.2f}: e^(mu theta) {expect:.5f}; slip at t = {t_slip:.4f} s "
          f"(still before it: |dz| {np.abs(rise[:moved[0]]).max():.1e} m); held up to {hold_ratio:.5f} "
          f"({hold_ratio / expect - 1:+.2%}); sliding mean {slide.mean():.5f} ({slide.mean() / expect - 1:+.2%}), "
          f"worst {slide[j]:.5f} ({slide[j] / expect - 1:+.2%}) over {sliding.sum() * dt:.3f} s, "
          f"mass rose {rise[-1] * 1e3:.2f} mm; T_hold {Th_w[sliding].min():.4f}..{Th_w[sliding].max():.4f} N")
    assert sliding.sum() * dt > 0.1, "too little of the run was a slide to judge"
    assert abs(hold_ratio / expect - 1) < tol, (hold_ratio, expect)
    assert np.all(np.abs(slide / expect - 1) < tol), (slide[j], expect)
