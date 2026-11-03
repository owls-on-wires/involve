"""Level 2: a cable and a moving body (INVOLVE-GOAL.md, test ladder)."""

import math

import numpy as np

import pytest

import level2
from involve.monitors import Monitors
from involve.solver import COUPLING_LIMIT, CouplingUnstable, Solver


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


def _rot(q):
    """Rotation matrix of the unit quaternion q = (x, y, z, w)."""
    x, y, z, w = q
    return np.array([[1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
                     [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
                     [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)]])


# Rung 2.3's bodies: the ladder's 22 g steel bobbin at the scene's 0.5 ms,
# and (rung 2.3's review) a 3.7 g aluminium one of mk2's scale - grams of
# part on a short run of stiff cord - whose bounce on the cord at 0.5 ms
# (omega dt 2.0) diverged under the explicit body coupling; it runs at the
# 0.3 ms that puts it at omega dt 1.2, under the coupling limit.
HANG_CASES = {"steel": {},
              "light": {"mass_density": 2700.0, "radius_out": 6e-3, "substep": 3e-4}}


@pytest.mark.parametrize("case", list(HANG_CASES))
def test_2_3_hang(tmp_path, case):
    """Rung 2.3: a FREE rigid body hanging from a cable by a knot bead in its
    hole - no pin, no joint (level2.hang: a 22 g steel bobbin, its neck 1.2d
    on rung 2.2's 0.36 mm Spectra-like cord, the 2d bead below the neck in
    the counterbore, the cord's top end fixed 0.1 m above).  The first rung
    in which a moving body takes cable forces through a seat (rung 1.5
    validated seats on a fixed body only).  The cord is laid at rest length
    leaning 2 deg, the body along it with its shoulder on the bead: the run
    starts with the body dropping onto the cord's stretch and the whole
    thing swinging, damped to rest over the settle (`damping_until`), then
    10 s undamped.

    The ladder's pass, each property derived from the scene (level2.hang's
    docstring derives every number):

    - the body hangs: knot_through is silent and the bead stays stuck in
      its seat through the undamped run; and it hangs where the cord's
      stretch puts it.  Two checks make that height: (a) the cord from its
      fixed end to the bead is its rest length plus the stretch its
      tension makes (T_b L / EA + lam g L^2 / 2 EA), within 1 % of that
      stretch (the tolerance of the tension it comes from); (b) the body
      hangs from the bead - the bead's centre, in the body's frame, within
      a cord radius of the seat rung 1.5 derives (on the neck's rim,
      sqrt(R_b^2 - R_h^2) below the shoulder; the tolerance rung 1.5 holds
      its seat to) and the centre of mass straight below the bead (the
      horizontal offset within the same radius).  The body's height is (a)
      plus (b), and is printed against the derived figure.
    - the knot bears the full weight: the tension in the segment above the
      bead is m g (plus the 1e-6 of it the bead and tail weigh) within 1 %,
      raw, every substep of the undamped run; the segment below it carries
      the tail's weight (~0: 1.4e-6 N), within 1 % of m g.
    - nothing drifts over the 10 s: through the last second the centre of
      mass moves less than one particle spacing and the body turns less
      than 1 deg.

    And nothing blows up on the way: no segment of the cord ever carries
    more than twice the 2 m g a load dropped onto a spring peaks at.  The
    start is checked to be a real swing (the centre of mass starts several
    millimetres off the vertical through the fixed end), so the run tests
    a body brought to rest by the cord, not one laid there.

    Run for two bodies (HANG_CASES): the steel bobbin, and a 3.7 g
    aluminium one at the substep the coupling's bound asks for.  Both check
    that the solver's coupling guard (CouplingUnstable) reads the bounce's
    omega dt the scene derives, sqrt(EA / length / m) x substep, within 2 %
    (it measures the cord from the body's topmost contact, at most a neck
    shorter than the scene's length)."""
    sc, ans = level2.hang(str(tmp_path), **HANG_CASES[case])
    sol = Solver(sc)
    mon = Monitors(sol)
    (kn,) = mon.knots
    kb = kn["particle"]
    top = sol.x.numpy()[0].copy()                 # the fixed end (particle 0)
    dt = ans["substep"]
    n = int(round((ans["settle"] + ans["run"]) / dt))
    X0 = sol.X.numpy()[0].copy()
    ts, Xs, Qs, Ta, Tb, Tmax, cts, beads = [], [], [], [], [], [], [], []
    for k in range(n):
        sol.substep()
        st = sol.state()
        mon.check(st)
        T = st["tension"]
        ts.append(st["t"])
        Xs.append(st["X"][0])
        Qs.append(st["Q"][0])
        Ta.append(T[kb - 1])                      # the segment above the bead (particle kb - 1 to kb)
        Tb.append(T[kb])                          # the segment below it
        Tmax.append(float(np.max(T)) if np.all(np.isfinite(T)) else np.inf)
        cts.append(st["ctype"][kb])
        beads.append(st["x"][kb])
    ts, Xs, Qs, Ta, Tb, Tmax, cts, beads = map(np.array, (ts, Xs, Qs, Ta, Tb, Tmax, cts, beads))
    assert np.all(np.isfinite(sol.x.numpy()))
    W = ans["W"]
    r = sc.cables[0].diameter / 2
    run = ts > ans["settle"]
    last = ts > ts[-1] - 1.0
    com0 = ans["com"]                              # the scene frame's centre of mass (solver X is the com)

    # The start is a swing: the com starts off the vertical through the fixed end.
    off0 = np.hypot(*(X0[:2] - top[:2]))
    # Where it hangs.
    stretched = np.linalg.norm(beads - top, axis=1)
    bead_loc = np.array([_rot(q).T @ (b - X) + com0 for q, X, b in zip(Qs, Xs, beads)])
    seat_err = np.linalg.norm(bead_loc - ans["seat"], axis=1)
    below = np.hypot(*(Xs[:, :2] - beads[:, :2]).T)          # com's horizontal offset from the bead
    height_err = Xs[:, 2] - (top[2] + ans["com_rest"][2])
    # Drift over the last second.
    move = np.linalg.norm(Xs[last] - Xs[last][0], axis=1).max()
    R0 = _rot(Qs[last][0])
    turn = max(math.degrees(math.acos(np.clip((np.trace(R0.T @ _rot(q)) - 1) / 2, -1, 1))) for q in Qs[last])
    wdt = float(sol.coup_wdt.numpy()[0])
    print(f"hang ({case}): m = {ans['m_body'] * 1e3:.3f} g, W = {W:.6f} N; start {off0 * 1e3:.2f} mm off the vertical; "
          f"events {[e.as_dict() for e in mon.events]}")
    print(f"  coupling: omega dt {wdt:.4f} (guard, last substep; peak {float(sol.coup_peak.numpy()[0]):.4f}), "
          f"derived {ans['omega_dt']:.4f}, limit {COUPLING_LIMIT}")
    print(f"  tension above the knot (undamped run) {Ta[run].min():.6f}..{Ta[run].max():.6f} N, derived "
          f"{ans['T_above']:.6f} (worst {np.abs(Ta[run] / ans['T_above'] - 1).max():.2e}); below "
          f"{Tb[run].min():.3e}..{Tb[run].max():.3e} N, derived {ans['T_below']:.3e}; peak segment "
          f"{Tmax.max():.4f} N (bound {4 * W:.4f})")
    print(f"  cord top to bead {stretched[last].mean() * 1e3:.6f} mm, derived {ans['stretched'] * 1e3:.6f} (rest "
          f"{ans['length'] * 1e3:.4f}, stretch {ans['stretch'] * 1e6:.3f} um; error "
          f"{(stretched[last] - ans['stretched']).min() * 1e9:+.1f}..{(stretched[last] - ans['stretched']).max() * 1e9:+.1f} nm)")
    print(f"  bead off its seat up to {seat_err[run].max() * 1e6:.3f} um, com off the bead's vertical up to "
          f"{below[last].max() * 1e6:.3f} um (r = {r * 1e6:.0f} um); com height vs derived "
          f"{height_err[last].min() * 1e6:+.4f}..{height_err[last].max() * 1e6:+.4f} um")
    print(f"  last second: com moved {move * 1e9:.2f} nm (spacing {ans['spacing'] * 1e3:.2f} mm), turned "
          f"{turn:.2e} deg; bead stuck through the run: {bool(np.all(cts[run] == 3))}")
    assert off0 > 10 * ans["spacing"], off0
    assert mon.events == []
    assert np.all(cts[run] == 3), "the bead left its seat during the undamped run"
    assert Tmax.max() < 4 * W, Tmax.max()
    assert np.all(np.abs(Ta[run] / ans["T_above"] - 1) < 0.01), np.abs(Ta[run] / ans["T_above"] - 1).max()
    assert np.all(np.abs(Tb[run] - ans["T_below"]) < 0.01 * W), np.abs(Tb[run] - ans["T_below"]).max()
    assert np.all(np.abs(stretched[last] - ans["stretched"]) < 0.01 * ans["stretch"]), \
        (stretched[last].min(), stretched[last].max(), ans["stretched"])
    assert np.all(seat_err[run] < r), seat_err[run].max()
    assert np.all(below[last] < r), below[last].max()
    assert move < ans["spacing"], move
    assert turn < 1.0, turn
    assert abs(wdt / ans["omega_dt"] - 1) < 0.02, (wdt, ans["omega_dt"])


def test_2_3_coupling_guard(tmp_path):
    """Rung 2.3's review: a body too light for the cord it hangs on at the
    substep must be refused, not simulated into a blow-up.  Rung 2.3's
    bobbin in aluminium at 2000 kg/m^3 on a 6 mm radius (2.8 g) at 0.5 ms:
    its bounce on the cord runs at omega dt = sqrt(EA / length / m) x
    substep, derived here over 2, where the explicit body coupling (solver.py
    step 5) is unstable even in theory (unguarded, a body like it threw the
    cord to 2.8e4 N and knot_through fired at 9 ms).

    - level2.hang refuses to build it (its own check, ValueError);
    - built anyway (check_coupling False), the solver raises
      CouplingUnstable as soon as the bead takes the body's weight - before
      any segment carries more than the 4 m g bound rung 2.3 holds, i.e.
      before the divergence - with the guard's omega dt the derived one
      within 2 %."""
    kw = {"mass_density": 2000.0, "radius_out": 6e-3, "substep": 5e-4}
    with pytest.raises(ValueError, match="coupling limit"):
        level2.hang(str(tmp_path / "refused"), **kw)
    sc, ans = level2.hang(str(tmp_path / "built"), check_coupling=False, **kw)
    assert ans["omega_dt"] > 2.0, ans["omega_dt"]
    sol = Solver(sc)
    W = ans["W"]
    Tmax = 0.0
    raised = None
    for k in range(int(round(0.05 / ans["substep"]))):
        try:
            sol.substep()
        except CouplingUnstable as e:
            raised = (sol.time, str(e))
            break
        Tmax = max(Tmax, float(np.max(sol.tension.numpy())))
    wdt = float(sol.coup_wdt.numpy()[0])
    print(f"guard: m = {ans['m_body'] * 1e3:.3f} g, derived omega dt {ans['omega_dt']:.4f}, guard {wdt:.4f}; "
          f"raised {raised}; peak segment before it {Tmax:.4f} N (bound {4 * W:.4f})")
    assert raised is not None, "the coupling guard did not fire"
    assert Tmax < 4 * W, Tmax
    assert abs(wdt / ans["omega_dt"] - 1) < 0.02, (wdt, ans["omega_dt"])
