"""Level 1: a cable and a fixed body (INVOLVE-GOAL.md, test ladder)."""

import numpy as np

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
