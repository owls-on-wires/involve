"""Level 2: a cable and a moving body (INVOLVE-GOAL.md, test ladder)."""

import numpy as np

import level2
from involve.solver import Solver


def test_2_1_atwood(tmp_path):
    """Rung 2.1: the Atwood machine.  Point masses m1 > m2 on the ends of a
    cord over rung 1.1's frictionless fixed cylinder; nothing holds or
    moves either end.  The first rung where the cord's motion over the body
    is driven by the loads, not prescribed: the whole cord accelerates
    together.  Pass: acceleration within 1 % and tension within 1 % of the
    derived values.

    The derived values (level2.atwood) are the ladder's a = g (m1 - m2) /
    (m1 + m2) and T = 2 m1 m2 g / (m1 + m2) with the cord's own mass and
    weight kept: it adds lam L to the moving mass, pulls the heavier side by
    lam g (L1 - L2), so that a grows with the travel, and hangs below the
    point the tension is read at.  Those corrections are 0.2 - 0.4 % here,
    a third of the tolerance; they are derived, not assumed away, and the
    test prints the comparison with the massless-cord formulae too.

    Acceleration: each mass's height over the run, from 20 ms after the
    settle (the damping switches off; nothing in the cord changes when it
    does, see level2.atwood) to the end, fitted with a quadratic; twice its
    t^2 coefficient is the acceleration the run measured.  The derived
    trajectory (level2.atwood_travel: the cord-weight term makes it a
    cosh, not a parabola) starts from the measured hanging lengths and
    speed at the fit's first instant and is fitted the same way, so both
    are the same weighted mean of a varying acceleration.  Both masses are
    checked: m1 falling and m2 rising at the same rate is the cord moving
    as one over the cylinder.

    Tension: read on each side's straight run at the same height, one
    cylinder radius below the axis (as rung 1.1), every substep, and
    compared with the derived tension of that side at that instant (from
    the measured hanging lengths: T1 = (m1 + lam h1)(g - a), T2 = (m2 + lam
    h2)(g + a), h the cord hanging below the read point).  Two readings,
    both held to 1 %: the load cell's, through a window of eight periods of
    the masses' axial mode on the cord (~85 Hz; window ~94 ms, as rung 1.1
    reads its tensions and for the same reason, INVOLVE-GOAL.md known
    limitations), and the raw single-substep value.  The raw value rings
    at that mode by up to ~0.6 %: each particle reaching the cylinder with
    its share of the turn gives the cord a small axial kick, at v / spacing
    a second, and as the machine speeds up that rate sweeps through the
    mode's ~85 Hz (at 85 mm/s, ~85 ms into the run) and leaves it ringing.
    That is the discrete cord's dynamics, not the pulley's: it is the same
    on both sides and centred on the derived tension."""
    sc, ans = level2.atwood(str(tmp_path))
    check_atwood(sc, ans)


def check_atwood(sc, ans):
    """Run an Atwood scene (level2.atwood) and hold its acceleration and
    tension to 1 % of the derived values (test_2_1_atwood says how each is
    read and why)."""
    sol = Solver(sc)
    sol.advance(ans["settle"])
    dt = ans["substep"]
    z_ref = -ans["radius"]
    ts, z1, z2, T1, T2 = [], [], [], [], []
    n = int(round(ans["run"] / dt))
    for _ in range(n + 1):
        x = sol.x.numpy()
        T = sol.tension.numpy()
        mid = 0.5 * (x[:-1] + x[1:])
        side1 = np.where(mid[:, 0] < 0)[0]        # m1 hangs on -x (the cable's first point)
        side2 = np.where(mid[:, 0] > 0)[0]
        i1 = side1[np.argmin(np.abs(mid[side1, 2] - z_ref))]
        i2 = side2[np.argmin(np.abs(mid[side2, 2] - z_ref))]
        ts.append(sol.time)
        z1.append(x[0, 2])
        z2.append(x[-1, 2])
        T1.append(T[i1])
        T2.append(T[i2])
        sol.substep()
    ts, z1, z2, T1, T2 = map(np.array, (ts, z1, z2, T1, T2))
    assert np.all(np.isfinite(sol.x.numpy()))

    # Acceleration.
    fit = ts >= ans["settle"] + 0.02
    tf = ts[fit] - ts[fit][0]
    p1 = np.polyfit(tf, z1[fit], 2)
    p2 = np.polyfit(tf, z2[fit], 2)
    a1, a2 = -2 * p1[0], 2 * p2[0]                 # m1 down, m2 up
    v0 = -p1[1]                                    # m1's speed at the fit's start (down)
    x_exp = level2.atwood_travel(ans, -z1[fit][0], -z2[fit][0], v0, tf)
    a_exp = 2 * np.polyfit(tf, x_exp, 2)[0]
    print(f"acceleration: m1 {a1:.6f}, m2 {a2:.6f} m/s^2; derived {a_exp:.6f} "
          f"(errors {a1 / a_exp - 1:+.2e}, {a2 / a_exp - 1:+.2e}); massless-cord g(m1-m2)/(m1+m2) "
          f"{ans['a_ideal']:.6f} ({a1 / ans['a_ideal'] - 1:+.2e}); start speed {v0 * 1e3:.2f} mm/s, "
          f"travel {(z1[fit][0] - z1[-1]) * 1e3:.1f} mm over {tf[-1]:.3f} s")
    assert abs(a1 / a_exp - 1) < 0.01, (a1, a_exp)
    assert abs(a2 / a_exp - 1) < 0.01, (a2, a_exp)

    # Tension, derived per instant from the measured hanging lengths.
    a_t = level2.atwood_accel(ans, -z1, -z2)
    g, lam = ans["g"], ans["lam"]
    T1_exp = (ans["m1"] + lam * (z_ref - z1)) * (g - a_t)
    T2_exp = (ans["m2"] + lam * (z_ref - z2)) * (g + a_t)
    w = int(round(8 / ans["f_axial"] / dt))
    k = np.ones(w) / w

    def win(y):
        return np.convolve(y[fit], k, mode="valid")
    r1w, r2w = win(T1) / win(T1_exp) - 1, win(T2) / win(T2_exp) - 1
    r1, r2 = T1[fit] / T1_exp[fit] - 1, T2[fit] / T2_exp[fit] - 1
    print(f"tension at z = {z_ref} m: m1 side {T1[fit].mean():.6f} N, m2 side {T2[fit].mean():.6f} N, "
          f"derived {T1_exp[fit].mean():.6f} / {T2_exp[fit].mean():.6f} N, massless-cord "
          f"2 m1 m2 g/(m1+m2) {ans['T_ideal']:.6f} N; window {w * dt * 1e3:.1f} ms: worst "
          f"{np.abs(r1w).max():.2e} / {np.abs(r2w).max():.2e}; raw per substep: worst "
          f"{np.abs(r1).max():.2e} / {np.abs(r2).max():.2e}, mean {r1.mean():+.2e} / {r2.mean():+.2e}")
    assert np.abs(r1w).max() < 0.01 and np.abs(r2w).max() < 0.01, (np.abs(r1w).max(), np.abs(r2w).max())
    assert np.abs(r1).max() < 0.01 and np.abs(r2).max() < 0.01, (np.abs(r1).max(), np.abs(r2).max())


def test_2_2_atwood_light(tmp_path):
    """Rung 2.2: rung 2.1 at the 1e6 mass ratio - m1 = 100 g, m2 = 90 g on a
    Spectra-like cord of 15 ug particles (rung 0.5's EA 6 kN, 0.36 mm,
    0.3 mm spacing; level2.atwood_light).  The ladder's question is whether
    the implicit cable solve converges with ends 6.7e6 times heavier than
    the particles between them; the measures and the tolerances are rung
    2.1's, read the same way (check_atwood): acceleration of both masses
    within 1 % of the derived value, tension at equal heights on both sides
    within 1 % through the load-cell window (eight periods of the masses'
    axial mode, here ~70 Hz) and raw per substep.  The cord's own mass is
    1.7e-4 of the masses', so the derived values sit within 2e-4 of the
    massless-cord formulae, which the test prints too."""
    sc, ans = level2.atwood_light(str(tmp_path))
    check_atwood(sc, ans)
