"""Level 2: a cable and a moving body (INVOLVE-GOAL.md, test ladder)."""

import math
import os

import numpy as np

import pytest

import level2
from involve.monitors import Monitors, write_events_csv
from involve.solver import C_SLIP, C_STICK, COUPLING_LIMIT, CouplingUnstable, Solver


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
    check_hang(sc, ans, case)


def check_hang(sc, ans, case):
    """Run a hang scene (level2.hang) for its settle and run and hold it to
    rung 2.3's pass (test_2_3_hang says what and why).  Returns the
    measures, with every substep's length `dts` (rung P.7 runs the same
    scene at the adaptive substep, where the substep is the solver's
    choice: the run is then measured by time, and the guard's omega dt is
    compared with the bounce's omega times the substep it ran at)."""
    sol = Solver(sc)
    mon = Monitors(sol)
    (kn,) = mon.knots
    kb = kn["particle"]
    top = sol.x.numpy()[0].copy()                 # the fixed end (particle 0)
    T_end = ans["settle"] + ans["run"]
    X0 = sol.X.numpy()[0].copy()
    ts, Xs, Qs, Ta, Tb, Tmax, cts, beads, dts = [], [], [], [], [], [], [], [], []
    # Until the time the scene runs for: at a fixed substep this is the
    # round(T / dt) substeps the rung always ran (time is a sum of dt, so
    # it stops half a substep short of T at the last of them).
    while sol.time < T_end - 0.5 * sol.dt:
        sol.substep()
        dts.append(sol.dt)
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
    # the bounce's omega dt at the substep the last substep ran at: the
    # scene's own figure at a fixed substep, omega x the chosen substep at
    # the adaptive one (rung P.7)
    wdt_derived = ans["omega_dt"] if sol.adaptive is None else ans["omega"] * sol.dt
    print(f"hang ({case}): m = {ans['m_body'] * 1e3:.3f} g, W = {W:.6f} N; start {off0 * 1e3:.2f} mm off the vertical; "
          f"events {[e.as_dict() for e in mon.events]}")
    print(f"  coupling: omega dt {wdt:.4f} (guard, last substep; peak {float(sol.coup_peak.numpy()[0]):.4f}), "
          f"derived {wdt_derived:.4f}, limit {COUPLING_LIMIT}")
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
    assert abs(wdt / wdt_derived - 1) < 0.02, (wdt, wdt_derived)
    return {"ts": ts, "dts": np.array(dts), "wdt": wdt, "wdt_derived": wdt_derived, "Ta": Ta, "Tb": Tb,
            "stretched": stretched, "seat_err": seat_err, "below": below, "height_err": height_err,
            "move": move, "turn": turn, "Tmax": Tmax, "events": list(mon.events), "sol": sol}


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


def check_drum(sc, ans, every=5, stop=None):
    """Run a drum scene (level2.drum) to its end and measure it
    (test_2_4_drum says what and why); returns the measures.  `stop`
    (monitor, seconds): end the run that long after that monitor's first
    event instead (rung 2.5); the payout is then the payout so far, and
    `expected` the helix's for the angle turned so far."""
    sol = Solver(sc)
    mon = Monitors(sol)
    (gr,) = mon.grooves
    l0 = sol.l0.numpy()
    sigma = np.r_[0.0, np.cumsum(l0[:-1])]              # rest-length material coordinate along the cable
    th_m = ans["th_T"] + math.pi / 2                    # the marker: a quarter turn back into the wound cord
    dt = ans["substep"]
    n = int(round(sc.scenario.duration / dt))
    rec = {k: [] for k in ("t", "angle", "sig_m", "T_m", "x_end", "T_pin", "T_off", "T_max", "k_off")}

    def marker(st):
        """Where the cord crosses the marker's half-plane (the crossing
        nearest the take-off, in the groove): its material coordinate, by
        linear interpolation in angle, and the tension there."""
        x = st["x"]
        on = (st["cbody"] == gr["b"]) & np.isin(st["ctype"], (C_STICK, C_SLIP))
        k_off = int(np.nonzero(on)[0].max())             # the last particle on the drum: the take-off
        dth = np.angle(np.exp(1j * (np.arctan2(x[:, 1], x[:, 0]) - th_m)))
        cross = np.nonzero((dth[:-1] > 0) & (dth[1:] <= 0) & (dth[:-1] < 0.5))[0]
        i = int(cross[cross < k_off].max())
        f = dth[i] / (dth[i] - dth[i + 1])
        return sigma[i] + f * l0[i], st["tension"][i], k_off

    t_stop = None
    for k in range(n):
        sol.substep()
        last = k == n - 1 or (t_stop is not None and sol.time >= t_stop - 1e-12)
        if k % every != every - 1 and not last:
            continue
        st = sol.state()
        ev = mon.check(st)
        if stop and t_stop is None and any(e.monitor == stop[0] for e in ev):
            t_stop = st["t"] + stop[1]
        sm, tm, k_off = marker(st)
        T = st["tension"]
        rec["t"].append(st["t"])
        rec["angle"].append(float(st["angle"][gr["b"]]))
        rec["sig_m"].append(sm)
        rec["T_m"].append(tm)
        rec["x_end"].append(st["x"][-1].copy())
        rec["T_pin"].append(T[0])
        rec["T_off"].append(T[k_off])
        rec["T_max"].append(float(np.max(T[:-1])) if np.all(np.isfinite(T)) else np.inf)
        rec["k_off"].append(k_off)
        if last:
            break
    rec = {k: np.array(v) for k, v in rec.items()}
    assert np.all(np.isfinite(sol.x.numpy()))
    t = rec["t"]
    i0 = int(np.searchsorted(t, ans["settle"]))         # the last record before the drum starts turning
    run = t >= ans["settle"]
    # the groove's length that passed the marker: the rest length that
    # passed it, stretched by the tension it passed at (8e-5 here)
    payout = (rec["sig_m"][i0] - rec["sig_m"][-1]) * (1.0 + rec["T_m"][run].mean() / ans["EA"])
    descent = float(np.dot(rec["x_end"][-1] - rec["x_end"][i0], ans["u0"]))
    turned = rec["angle"][i0] - rec["angle"][-1]
    rec.update(payout=payout, descent=descent, events=list(mon.events), groove_worst=mon.groove_worst,
               turned=turned, expected=turned / (2 * math.pi) * ans["L_turn"],
               climb_closest=mon.climb_closest, climb_lag_worst=mon.climb_lag_worst)
    return rec


def test_2_4_drum(tmp_path):
    """Rung 2.4, calibration case 3: a grooved drum (mk2's groove: 0.5 mm
    pitch, 0.2 mm deep, on a 12.5 mm winding radius; level2.drum) turned
    three turns by its angle drive at the saber's speed (the groove's helix
    passes the take-off at 0.44 m/s), paying out mk2's 0.36 mm Spectra-like
    cord, pinned in the groove at its far end, through a fixed fairlead ring
    20 mm along the tangent to a 50 g mass on the run.  Nothing holds the
    cord in the groove but its contact with the drum.

    Pass (the ladder's): payout = n sqrt((2 pi r)^2 + p^2) within 0.1 %
    and `cable_off_groove` silent.  Measured two ways:

    - at the groove: the cord's material coordinate where it crosses a
      fixed half-plane through the axis a quarter turn back from the
      take-off (in the wound cord, in the groove), from the start of the
      turning to the end of the dwell, times the strain it passed at -
      the length of groove the drum unwound past that line;
    - at the load: the mass's descent along the run, which is the payout
      less the run's lengthening as the take-off walks n pitches up the
      drum, away from the fairlead (level2.drum's run_change, 0.2 mm).
      The rest of what the mass sees - the cord paid out at the run's
      strain instead of the groove's, the cord bending through the ring -
      is under 1e-5 of the payout here, and left in the residual.

    r in the ladder's formula is the resting cord centre's radius in the
    meshed groove (r_rest: the faceted bottom holds it 0.9 um outside the
    12.5 mm the groove is cut for), so the test is of the payout, not of
    the mesh's facets.

    The FLEET ANGLE.  The ladder runs this rung at the saber's 38 deg; this
    test runs it at 10 deg (mk2's max_fleet_lock_deg, the fleet its drive
    cords may have under load), the steepest the run reaches, and
    test_2_4_fleet_sweep takes the fleet on up to 38 deg.  At 38 deg the
    ladder's 'cable_off_groove silent' is physically wrong for this groove:
    a cord led off at a fleet steeper than ~12 deg (frictionless) leaves a
    0.2 mm groove on a 12.5 mm drum over its ridge - the taut cord's
    shortest path climbs straight out and runs over the crests - and with
    mu = 0.1 the simulated cord does so at ~14.5 deg (INVOLVE-GOAL.md, design
    record, rung 2.4).  The property kept is the same: the cable stays in
    its groove where it can, and the monitor says when it cannot.

    The pin (the one non-emergent attachment) reports its tension ratio,
    the tension it holds over the tension leaving the drum, at the end:
    it must lie within e^(+-mu theta) for the half turn still wound (a
    stuck wrap's every particle holds at most mu N).  Also: the drum
    turned exactly n turns, and no segment ever carried more than 4 W."""
    sc, ans = level2.drum(str(tmp_path))
    check_drum_payout(sc, ans)


def check_drum_payout(sc, ans):
    """test_2_4_drum's run and pass on a drum scene (level2.drum; rung G.2's
    levelG.drum on a helix guide).  Returns check_drum's record."""
    m = check_drum(sc, ans)
    exp = ans["payout"]
    exp_descent = exp - ans["run_change"]
    W = ans["W"]
    ratio = m["T_pin"][-1] / m["T_off"][-1]
    cap = math.exp(ans["mu"] * 2 * math.pi * ans["wound_turns_end"])
    print(f"drum: r_rest {ans['r_rest'] * 1e3:.6f} mm, L_turn {ans['L_turn'] * 1e3:.4f} mm, fleet "
          f"{ans['fleet0_deg']:.2f} -> {ans['fleet1_deg']:.2f} deg (run from the take-off; "
          f"{ans['fleet_at'](0.0):.2f} -> {ans['fleet_at'](2 * math.pi * ans['turns']):.2f} from the tangent point), "
          f"the lay's furthest touch from the groove {ans['off_groove_lay'] * 1e6:.1f} um; "
          f"turned {m['turned'] / (2 * math.pi):.9f} turns")
    print(f"  payout at the groove {m['payout'] * 1e3:.4f} mm, derived {exp * 1e3:.4f} (error {m['payout'] / exp - 1:+.2e}); "
          f"mass descent {m['descent'] * 1e3:.4f} mm, derived payout - run change {exp_descent * 1e3:.4f} "
          f"(error {(m['descent'] - exp_descent) / exp:+.2e} of the payout)")
    print(f"  pin ratio T_pin / T_takeoff at the end {ratio:.4f} (capacity of the {ans['wound_turns_end']} turn left: "
          f"{1 / cap:.4f}..{cap:.4f}); T_pin {m['T_pin'].min():.4f}..{m['T_pin'].max():.4f} N, take-off "
          f"{m['T_off'].min():.4f}..{m['T_off'].max():.4f} N, peak segment {m['T_max'].max():.4f} N (W {W:.4f})")
    print(f"  cable_off_groove: worst touch {m['groove_worst'] * 1e6:.1f} um from the groove's centre line (half pitch "
          f"{ans['pitch'] / 2 * 1e6:.0f}); cable_climb: closest approach of wraps half a turn apart "
          f"{m['climb_closest'] * 1e6:.1f} um (diameter {ans['diameter'] * 1e6:.0f}), take-off's worst lag "
          f"{m['climb_lag_worst'] * 1e6:.1f} um (half pitch {ans['pitch'] / 2 * 1e6:.0f}); "
          f"events {[e.as_dict() for e in m['events']]}")
    assert abs(m["turned"] / (2 * math.pi * ans["turns"]) - 1) < 1e-9
    # rung 2.5: cable_climb (like every monitor) silent in the correct drum
    assert not [e for e in m["events"] if e.monitor == "cable_climb"]
    assert m["events"] == []
    assert abs(m["payout"] / exp - 1) < 1e-3, (m["payout"], exp)
    assert abs(m["descent"] - exp_descent) < 1e-3 * exp, (m["descent"], exp_descent)
    assert 1 / cap <= ratio <= cap, ratio
    assert m["T_max"].max() < 4 * W, m["T_max"].max()
    return m


def test_2_4_fleet_sweep(tmp_path):
    """Rung 2.4 at the saber's fleet angle: rung 2.4's drum and cord, the
    fairlead ring on an arm swung down (a driven body, its angle prescribed
    in step with the drum's, level2.drum sweep_to_deg) so that the fleet
    rises from 10 deg at the start to the saber's 38 deg at the end of the
    three turns, at the saber's 0.44 m/s.

    What must happen, derived from the groove's geometry: the generator
    finds the fleet at which the taut (frictionless) cord's shortest path
    from its groove to a fairlead first leaves the groove over the ridge
    below (fleet_critical, by bisection on the lay, ~11.6 deg).  Under it
    the cord is held in its groove with no friction needed; with friction
    it can be held a little further, never to 38 deg (at the take-off the
    corner of the ridge is an edge along the groove, and a cord turned
    over a frictionless edge keeps its angle to it: leaving the groove's
    direction for one 38 deg off it takes a tangential force of ~0.2 T
    there against mu N ~ 0.06 T at mu = 0.1).  So:

    - cable_off_groove is silent while the fleet is under fleet_critical;
    - it fires before the fleet reaches 38 deg;
    - and the cord does not blow up getting there: no segment over 4 W up
      to 20 ms after the event.

    This is the property the ladder's 2.4 pass names ('cable_off_groove
    silent' at 38 deg), checked as the physics has it: the monitor reports
    the cord in its groove where the groove can hold it, and off it where
    it cannot.  The run stops 20 ms after the first event (the cord then
    rides the crests toward the drum's end; nothing more is measured)."""
    check_fleet_sweep(str(tmp_path))


def check_fleet_sweep(folder, make=level2.drum):
    """test_2_4_fleet_sweep's run and pass on the scene `make` builds
    (level2.drum; rung G.2's levelG.drum on a helix guide)."""
    sc, ans = make(folder, sweep_to_deg=38.0, critical=True)
    assert ans["fleet_deg"] < ans["fleet_critical"] < ans["sweep_to_deg"], ans["fleet_critical"]
    sol = Solver(sc)
    mon = Monitors(sol)
    W = ans["W"]
    dt = ans["substep"]
    n = int(round(sc.scenario.duration / dt))
    first, T_max, fleet_silent = None, 0.0, ans["fleet_deg"]
    for k in range(n):
        sol.substep()
        st = sol.state()
        T_max = max(T_max, float(np.max(st["tension"][:-1])))
        turned = -float(st["angle"][0])
        ev = mon.check(st)
        if ev and first is None:
            first = (st["t"], ans["fleet_at"](turned), ev[0])
        if first is None:
            fleet_silent = ans["fleet_at"](turned)
        if first is not None and st["t"] > first[0] + 0.02:
            break
    assert np.all(np.isfinite(sol.x.numpy()))
    print(f"fleet sweep: {ans['fleet_deg']:.1f} -> {ans['sweep_to_deg']:.1f} deg (arm {math.degrees(ans['beta_end']):.2f} deg); "
          f"derived frictionless critical {ans['fleet_critical']:.2f} deg; silent up to {fleet_silent:.2f} deg; first "
          f"event {first[2].as_dict() if first else None} at t {first[0] if first else None}, fleet "
          f"{first[1] if first else float('nan'):.2f} deg; events {len(mon.events)}; peak segment {T_max:.4f} N (W {W:.4f})")
    assert first is not None, "cable_off_groove never fired on the way to 38 deg"
    assert first[1] >= ans["fleet_critical"], first[1]
    assert first[1] < ans["sweep_to_deg"], first[1]
    assert first[2].monitor == "cable_off_groove" and abs(first[2].detail["zeta"]) > ans["pitch"] / 2
    assert T_max < 4 * W, T_max


def _at(rec, t, key="angle"):
    """A record's value at time t (linear in the records)."""
    return float(np.interp(t, rec["t"], rec[key]))


def _report_climb(folder, case, ans, m):
    """Rung 2.5's report, as the trajectory's events.csv and summary.md
    (INVOLVE-GOAL.md, the boundary): every event, and the payout measured
    against the one the drum's helix would have paid for the angle turned."""
    write_events_csv(m["events"], os.path.join(folder, "events.csv"))
    err = m["payout"] / m["expected"] - 1
    lines = [f"# rung 2.5 ({case})", "",
             f"- drum turned {m['turned'] / (2 * math.pi):.4f} turns to t = {m['t'][-1]:.4f} s",
             f"- payout measured {m['payout'] * 1e3:.4f} mm; the helix's for that angle "
             f"(turns x sqrt((2 pi r)^2 + p^2), r {ans['r_rest'] * 1e3:.6f} mm) {m['expected'] * 1e3:.4f} mm; "
             f"error {err:+.3e} ({(m['payout'] - m['expected']) * 1e6:+.1f} um)",
             f"- closest approach of wraps half a turn apart {m['climb_closest'] * 1e6:.1f} um "
             f"(diameter {ans['diameter'] * 1e6:.0f}); take-off's worst lag {m['climb_lag_worst'] * 1e6:.1f} um "
             f"(half pitch {ans['pitch'] / 2 * 1e6:.0f})", "", "## events", ""]
    lines += [f"- t {e.t:.4f} {e.monitor} {e.cable}/{e.body} {e.detail}" for e in m["events"]]
    with open(os.path.join(folder, "summary.md"), "w") as f:
        f.write("\n".join(lines) + "\n")
    print("\n".join(lines))
    return err


def test_2_5_climb_short(tmp_path):
    """Rung 2.5 (negative), the first wrong drum: rung 2.4's drum with its
    groove zone cut too short for its turns (level2.drum cut_turns).  The
    zone needs n_groove turns (the turns paid, the half turn left wound,
    the empty turns below and the pin's 30 deg); only 3 are cut, from the
    lower end, and the rest of the barrel is plain at the crest's radius.
    The cord is wound as the full zone would have held it, the turns
    above the cut on the plain barrel at the same pitch, and led off as in
    rung 2.4 (fixed fairlead, 10 deg at the steepest, 0.44 m/s).

    What must happen: paying out walks the take-off up the groove; after
    (psi_e - psi_T) / 2 pi turns (the groove's end less the take-off's
    tangent point) it reaches the end of the helix, and the cord comes off
    the plain barrel, which holds it axially by friction alone.  The run
    pulls the take-off down the axis with ~T sin(fleet) (10 deg against a
    friction angle of atan(mu) = 5.7 deg), so it slides back across the
    helix, against the groove's pitch, into the empty turn below: the
    cable_climb monitor's second clause (a take-off lagging its walk by
    more than half a pitch).  So:

    - cable_climb fires, clause 'lag', and not before the drum has turned
      the take-off to the end of the helix (the transition's tangent point
      on the groove floor, psi_e - acos((r_rest - r) / Rc), less the
      take-off's tangent point - the earliest the cord can be on the
      barrel), and within a quarter turn after it: the barrel cannot hold
      the take-off at a fleet steeper than atan(mu), so it slides as soon
      as it is on the barrel (the quarter turn is margin, not physics);
    - the payout error is reported (summary.md, printed): the payout
      measured at the groove (rung 2.4's marker) against the helix's for
      the angle turned.

    The run stops 10 ms after the first cable_climb.  What follows is the
    slack-snap regime the solver is known not to run (known limitations,
    rung 2.3 and 2.5): the wrap dropping a pitch into the groove falls
    from the barrel's radius to the groove's, which frees 2 pi (R_out -
    r_rest) = 1.4 mm of cord a turn, the 50 g load falls free on it and
    snaps the cord taut ~16 ms after the event (58 N), bouncing the whole
    cord slack.  The substep is half rung 2.4's: at 0.1 ms the slack cord,
    sliding down across the 0.08 mm crests at ~1 m/s, put a particle
    193 um into the next ridge 12 ms after the event and the push-out flung
    the tail to 13 m/s; at 50 us it slides cleanly."""
    check_climb_short(str(tmp_path))


def check_climb_short(folder, make=level2.drum):
    """test_2_5_climb_short's run and pass on the scene `make` builds
    (level2.drum; rung G.2's levelG.drum on a helix guide)."""
    sc, ans = make(folder, cut_turns=3, substep=5e-5)
    assert ans["n_cut"] < ans["n_groove"]
    m = check_drum(sc, ans, stop=("cable_climb", 0.010))
    climbs = [e for e in m["events"] if e.monitor == "cable_climb"]
    psi_t = ans["psi_e"] - math.acos((ans["r_rest"] - ans["diameter"] / 2) / ans["Rc"])
    turn_reach = (psi_t - ans["psi_T"]) / (2 * math.pi)
    i0 = int(np.searchsorted(m["t"], ans["settle"]))
    turned_at = [(m["angle"][i0] - _at(m, e.t)) / (2 * math.pi) for e in climbs]
    err = _report_climb(folder, "groove zone cut short", ans, m)
    print(f"short zone: {ans['n_cut']} of the {ans['n_groove']} turns cut; the take-off reaches the helix's end "
          f"after {turn_reach:.4f} turns; cable_climb at {[f'{x:.4f}' for x in turned_at]} turns; "
          f"payout error {err:+.3e}")
    assert climbs, "cable_climb never fired"
    assert climbs[0].detail["clause"] == "lag", climbs[0].detail
    assert math.degrees(math.atan(ans["mu"])) < ans["fleet_deg"]
    assert turn_reach <= turned_at[0] < turn_reach + 0.25, (turned_at[0], turn_reach)
    assert np.isfinite(err)


def test_2_5_climb_hand(tmp_path):
    """Rung 2.5 (negative), the second wrong drum: rung 2.4's fleet sweep
    with the groove's hand reversed relative to the drum's rotation
    (level2.drum hand -1).  The cord is wound in its (left-handed) groove
    from the pin with the sense the rotation pays out, so the pin is at the
    zone's lower end and the wraps climb the helix to the take-off; the
    fairlead stays where the design puts it, below the take-off - now on
    the wraps' side.  The arm swings the fleet from 6 deg (rung 2.4's
    start) to the saber's 38 deg during the three turns.

    What must happen, derived from the lay (level2.drum touch): the run
    leaves the take-off tangentially and rises off the drum as s^2 / 2r,
    so it reaches the wrap a pitch below at s = p / tan(fleet), and lies on
    it - centre lines within a diameter - above fleet_touch (the lay's
    run_clearance = d, by bisection; ~atan(p / sqrt(2 r d)) = 9.5 deg).
    That is below the fleet at which the taut cord leaves its groove
    (fleet_critical), so the run touches the wrap before the cord climbs
    out over the ridge.  So:

    - cable_climb is silent while the fleet is under fleet_touch, and fires
      (clause 'wrap') before the fleet reaches 38 deg, and before
      cable_off_groove;
    - the payout error is reported (summary.md, printed).

    The run stops 20 ms after the first cable_climb, as rung 2.4's sweep
    stops after its first event."""
    sc, ans = level2.drum(str(tmp_path), hand=-1, fleet_deg=6.0, sweep_to_deg=38.0, critical=True, touch=True)
    assert ans["fleet_touch"] is not None and ans["fleet_deg"] < ans["fleet_touch"] < ans["fleet_critical"], \
        (ans["fleet_touch"], ans["fleet_critical"])
    m = check_drum(sc, ans, every=1, stop=("cable_climb", 0.020))
    i0 = int(np.searchsorted(m["t"], ans["settle"]))
    climbs = [e for e in m["events"] if e.monitor == "cable_climb"]
    off = [e for e in m["events"] if e.monitor == "cable_off_groove"]
    fleet = lambda t: ans["fleet_at"](m["angle"][i0] - _at(m, t)) if t >= m["t"][i0] else ans["fleet_deg"]
    err = _report_climb(str(tmp_path), "hand reversed", ans, m)
    print(f"reversed hand: fleet {ans['fleet_deg']:.1f} -> {ans['sweep_to_deg']:.1f} deg; derived touch "
          f"{ans['fleet_touch']:.2f} deg, frictionless critical {ans['fleet_critical']:.2f} deg; first cable_climb at "
          f"{fleet(climbs[0].t) if climbs else float('nan'):.2f} deg; first cable_off_groove at "
          f"{fleet(off[0].t) if off else float('nan'):.2f} deg; payout error {err:+.3e}")
    assert climbs, "cable_climb never fired"
    assert climbs[0].detail["clause"] == "wrap", climbs[0].detail
    assert fleet(climbs[0].t) >= ans["fleet_touch"], fleet(climbs[0].t)
    assert fleet(climbs[0].t) < ans["sweep_to_deg"]
    assert not off or off[0].t >= climbs[0].t, (off[0].t, climbs[0].t)
    assert np.isfinite(err)


def test_2_6_stick_slip(tmp_path):
    """Rung 2.6: a block on a plane pulled by a cable from a drum - stick
    and slip.  Level 0's 50 mm cube on its plane (mu 0.3, the body-body
    patch friction rung 0.4 calibrated), holed along the pull for a knot
    (level2.holed_block); mk2's Spectra-like cord from a pin on a driven
    drum, half a turn round it, 0.1 m level to the block's neck and a 2d
    bead in its counterbore (level2.stick_slip: the bead, not a pin,
    because the cable's force reaches a body only through particles
    attached to or touching it, and the ladder allows a pin only at the
    drum's anchor).  The drum's angle ramps up to a slow, steady wind-in
    (25 um/s: level2.stick_slip says why so slow); the cord stretches, its
    tension rises through mu N, and the block slides after the drum.

    The ladder's pass, both against mu N, N = (m + the bead + half the free
    run) g (level2.stick_slip derives it; 2e-5 over m g):

    - it starts moving when T > mu N, within 2 %: the FIRST substep at
      which the block slips on the plane, and the tension then, both the
      cord's segment into the bead and the force the block takes from the
      cable (F_cable, what the solver applies).  Motion is detected at the
      contact - the material point of the block's bottom face under its
      centre (the friction patch's centroid), moved more than 1 nm along
      the pull from where it was at the end of the settle - not at the
      centre of mass: stuck, the cube pitches forward on its bottom face
      by ~5e-6 rad per newton of pull (the normal sweeps' finite
      stiffness: the front edge ~40 nm down at 0.16 N), which moves the
      centre of mass ~40 nm along the pull before it breaks away while the
      bottom stays put to tens of picometres.  That tilt is not sliding;
      1 nm is ~50 x the bottom's stuck motion and under half of one
      substep's slide at the drum's speed.  Checked from below too: while
      the pull is 2 % or more short of mu N the bottom moves under 1 nm.
    - the steady sliding tension is mu N, within 2 %: every substep from
      ten periods of the block's bounce on the cord after the break-away
      to the end (raw), and the mean over whole periods (the load cell's
      reading).  The raw value carries the slide's ripple, at most v
      sqrt(k m) = 0.6 % of mu N undamped (level2.stick_slip: the
      position-level Coulomb law has
      no static / dynamic difference, so the block breaks away with no
      excess force and then oscillates on the cord, its velocity touching
      zero once a period).  That it is a steady SLIDE: the bottom's mean
      velocity over those periods is the drum's wind-in speed within 2 %.

    And on the way: knot_through is silent, the bead stays stuck in its
    seat from t = 0 (the cord is laid at a quarter of mu N), and no segment
    ever carries more than 2 mu N.  The coupling guard's
    omega dt is the scene's derived sqrt(EA / free run / m) x substep
    within 2 %; the ratio across the drum's pin (the pinned segment's
    tension over the take-off's) is reported and lies inside the half
    turn's capstan bounds e^(-+mu theta)."""
    import time
    sc, ans = level2.stick_slip(str(tmp_path))
    sol = Solver(sc)
    mon = Monitors(sol)
    (kn,) = mon.knots
    kb = kn["particle"]
    bi = [b.name for b in sc.bodies].index("block")
    di = [b.name for b in sc.bodies].index("drum")
    dt = ans["substep"]
    n = int(round(ans["duration"] / dt))
    a = sc.bodies[bi].position[2]                       # the cube's half edge: its centre's height
    bottom_local = np.array([0.0, 0.0, -a]) - ans["com"]     # bottom centre, from the com (solver X)
    ts, P, Ta, Fx, Tmax, cts, Tpin, Toff, wdt = [], [], [], [], [], [], [], [], []
    t0 = time.time()
    for k in range(n):
        sol.substep()
        st = sol.state()
        mon.check(st)
        T = st["tension"]
        ts.append(st["t"])
        P.append(st["X"][bi] + _rot(st["Q"][bi]) @ bottom_local)
        Ta.append(T[kb - 1])
        Fx.append(-st["F_cable"][bi][0])
        Tmax.append(float(np.max(T)) if np.all(np.isfinite(T)) else np.inf)
        cts.append(st["ctype"][kb])
        on_drum = np.nonzero(st["cbody"][:kb] == di)[0]
        Tpin.append(T[0])
        Toff.append(T[on_drum.max()] if len(on_drum) else np.nan)
        wdt.append(float(sol.coup_wdt.numpy()[bi]))
    wall = time.time() - t0
    ts, P, Ta, Fx, Tmax, cts, Tpin, Toff, wdt = map(np.array, (ts, P, Ta, Fx, Tmax, cts, Tpin, Toff, wdt))
    assert np.all(np.isfinite(sol.x.numpy()))
    muN = ans["T_break"]
    ref = np.argmax(ts >= ans["settle"])
    slide = P[ref, 0] - P[:, 0]                          # along the pull (-x), from the end of the settle
    moved = np.nonzero((slide > 1e-9) & (ts > ans["settle"]))[0]
    assert len(moved), "the block never moved"
    kbrk = int(moved[0])
    below = (ts > ans["settle"]) & (Ta < 0.98 * muN)      # the pull 2 % short of mu N: must stick
    still = np.abs(slide[below]).max()
    t_b = ts[kbrk]
    steady = ts >= t_b + 10 * ans["period"]
    nper = int((ts[-1] - (t_b + 10 * ans["period"])) / ans["period"])
    win = ts > ts[-1] - nper * ans["period"]
    v_mean = (P[win][0, 0] - P[win][-1, 0]) / (ts[win][-1] - ts[win][0])
    k_end = np.argmax(ts >= ts[-1] - nper * ans["period"])
    ratio = Tpin[steady] / Toff[steady]
    cap = math.exp(ans["mu_cord"] * ans["wrap"])
    print(f"stick-slip: m = {ans['m_block'] * 1e3:.3f} g, N = {ans['N']:.6f} N, mu N = {muN:.6f} N; "
          f"{n} substeps, {wall:.1f} s; events {[e.as_dict() for e in mon.events]}")
    print(f"  stuck: while T < 0.98 mu N the bottom moved at most {still * 1e12:.3f} pm (threshold 1 nm)")
    print(f"  break-away at t = {t_b:.4f} s (the drum's speed ramped up by {ans['settle'] + ans['ramp']:.2f} s; "
          f"the free run alone would stretch from the laid tension to mu N in {ans['rise']:.3f} s at that speed, "
          f"the wrap creeping round the drum as the pull grows adds to it): T into the bead {Ta[kbrk]:.6f} N ({Ta[kbrk] / muN - 1:+.3e}), F_cable {Fx[kbrk]:.6f} N "
          f"({Fx[kbrk] / muN - 1:+.3e}); one substep before: T {Ta[kbrk - 1] / muN - 1:+.3e}")
    print(f"  steady ({steady.sum()} substeps from t = {ts[steady][0]:.3f}): T {Ta[steady].min():.6f}..{Ta[steady].max():.6f} N "
          f"(worst {np.abs(Ta[steady] / muN - 1).max():.3e}, derived ripple {ans['ripple'] / muN:.2e}); F_cable worst "
          f"{np.abs(Fx[steady] / muN - 1).max():.3e}; mean over {nper} periods {Ta[win].mean():.6f} "
          f"({Ta[win].mean() / muN - 1:+.3e})")
    print(f"  slide: mean speed {v_mean * 1e6:.4f} um/s, drum {ans['speed'] * 1e6:.4f} ({v_mean / ans['speed'] - 1:+.2e})")
    print(f"  pin ratio (pinned / take-off) {ratio.min():.4f}..{ratio.max():.4f}, capstan bounds "
          f"{1 / cap:.4f}..{cap:.4f}; peak segment {Tmax.max():.6f} N; coupling omega dt {wdt[-1]:.5f}, derived "
          f"{ans['omega_dt']:.5f}; bead stuck throughout: {bool(np.all(cts == C_STICK))}")
    assert mon.events == []
    assert np.all(cts == C_STICK), "the bead left its seat"
    assert Tmax.max() < 2 * muN, Tmax.max()
    assert still < 1e-9
    assert abs(Ta[kbrk] / muN - 1) < 0.02, (Ta[kbrk], muN)
    assert abs(Fx[kbrk] / muN - 1) < 0.02, (Fx[kbrk], muN)
    assert nper >= 10, nper
    assert np.all(np.abs(Ta[steady] / muN - 1) < 0.02), np.abs(Ta[steady] / muN - 1).max()
    assert np.all(np.abs(Fx[steady] / muN - 1) < 0.02), np.abs(Fx[steady] / muN - 1).max()
    assert abs(Ta[win].mean() / muN - 1) < 0.02, Ta[win].mean()
    assert abs(v_mean / ans["speed"] - 1) < 0.02, v_mean
    assert np.all((ratio > 1 / cap) & (ratio < cap)), (ratio.min(), ratio.max())
    assert abs(wdt[-1] / ans["omega_dt"] - 1) < 0.02, (wdt[-1], ans["omega_dt"])


@pytest.mark.parametrize("mu", [0.0, 0.1])
def test_2_7_tackle(tmp_path, mu):
    """Rung 2.7: a 2:1 tackle on a free pulley block.  The cord's dead end
    fixed to the world, down and round a pulley block hanging in its bight
    - rung 1.1's 4096-gon cylinder as a SLIDE body on a vertical axis,
    carrying its weight W (level2.tackle: a sheave that cannot turn, so the
    cord slides round it) - and up to a pulled end that a prescribed
    motion lifts at a steady speed (the ladder's "or a prescribed pulled
    end").  The block is held by nothing but the cord: its height, speed
    and the tensions are all the cord's.

    The ladder's pass, both cases (mu 0 and 0.1):
    - the block moves at half the cable's speed within 1 %: the slope of
      the block's height against the pulled end's over the steady run (a
      least-squares line through every substep), against the derived (1 +
      e_d) / (2 + e_d + e_p) - a half, moved by the strands' strain
      difference (-4e-6 at mu 0.1; level2.tackle).
    - frictionless, T = W / 2 within 1 % on both strands; with friction the
      strands differ by e^(mu pi) within 5 % (calibration case 1's
      tolerance).  Each strand's tension is read one segment at a time 5
      cord diameters above the block's tangent points (moving with the
      block), less the cord's weight between there and the tangent point
      (lam g h), through a load-cell window of eight periods of the block's
      bounce on the two strands (~92 Hz: ~87 ms; INVOLVE-GOAL.md known
      limitations, the arrival kicks), at every window of the steady run.
      The derived values keep the half wrap of cord the block carries
      (lam pi Rc, 2.4e-4 of the block's mass): T = (m + lam pi Rc) g / 2
      each, frictionless; with friction T_dead = (m + lam pi Rc) g /
      (1 + e^(mu pi)) and T_pull e^(mu pi) times that.  Printed against the
      ladder's plain W / 2 as well.  With friction the strands' SUM is also
      held to the carried weight within 1 % (the block's weight is borne
      by the cord, split by the capstan).

    The steady run starts ten bounce periods after the pull's ramp ends
    (the ramp's ringing on the cord has decayed by then through the
    implicit cable solve) and lasts to the end.  The raw per-substep
    tensions are printed.  Also: no segment ever over 2 W, the coupling
    guard's omega dt at the first substep the derived sqrt(2 EA / drop /
    m) dt within 2 %, and the block's horizontal position unmoved (the
    slide joint)."""
    sc, ans = level2.tackle(str(tmp_path), mu=mu)
    check_tackle(sc, ans, mu)


def check_tackle(sc, ans, mu, each=None, label="tackle"):
    """Run a tackle scene (level2.tackle, level2.collar_tackle) and hold it
    to rung 2.7's pass (test_2_7_tackle's docstring).  `each(sol, x, X)`, if
    given, is called every substep with the particles' and the block's
    positions (rung 2.8's slot check)."""
    import time
    sol = Solver(sc)
    dt = ans["substep"]
    n = int(round(sc.scenario.duration / dt))
    h = 5 * ans["diameter"]                          # read height above the tangent points
    lamg = ans["lam"] * ans["g"]
    ts, zb, zp, Td, Tp, Tmax, wdt = [], [], [], [], [], [], []
    t0 = time.time()
    for k in range(n):
        sol.substep()
        X = sol.X.numpy().reshape(-1, 3)[0]
        x = sol.x.numpy()
        T = sol.tension.numpy()
        mid = 0.5 * (x[:-1] + x[1:])
        dead = np.nonzero(mid[:, 0] < -ans["radius"] / 2)[0]
        pull = np.nonzero(mid[:, 0] > ans["radius"] / 2)[0]
        zr = X[2] + h
        i_d = dead[np.argmin(np.abs(mid[dead, 2] - zr))]
        i_p = pull[np.argmin(np.abs(mid[pull, 2] - zr))]
        ts.append(sol.time)
        zb.append(X[2])
        zp.append(x[-1, 2])
        # back to the tangent point: the cord's weight between it and the read point
        Td.append(T[i_d] - lamg * (mid[i_d, 2] - X[2]))
        Tp.append(T[i_p] - lamg * (mid[i_p, 2] - X[2]))
        Tmax.append(float(np.max(T)) if np.all(np.isfinite(T)) else np.inf)
        if k == 0:
            wdt.append(float(sol.coup_wdt.numpy()[0]))
        if each is not None:
            each(sol, x, X)
    wall = time.time() - t0
    ts, zb, zp, Td, Tp, Tmax = map(np.array, (ts, zb, zp, Td, Tp, Tmax))
    assert np.all(np.isfinite(sol.x.numpy()))
    Xend = sol.X.numpy().reshape(-1, 3)[0]
    period = 1.0 / ans["f_bounce"]
    t_s = ans["settle"] + ans["ramp"] + 10 * period
    st = ts >= t_s
    slope = np.polyfit(zp[st], zb[st], 1)[0]
    w = int(round(8 * period / dt))
    ker = np.ones(w) / w
    Tdw = np.convolve(Td[st], ker, mode="valid")
    Tpw = np.convolve(Tp[st], ker, mode="valid")
    e = ans["e"]
    print(f"{label} mu {mu}: m = {ans['mass'] * 1e3:.1f} g, W = {ans['W']:.6f} N, carried {ans['carried']:.6f} N; "
          f"{n} substeps, {wall:.1f} s; steady from {t_s:.3f} s ({st.sum()} substeps, window {w * dt * 1e3:.1f} ms)")
    print(f"  speed: block / pulled end {slope:.7f}, derived {ans['ratio']:.7f} ({slope / ans['ratio'] - 1:+.2e}); "
          f"pulled {zp[-1] - zp[0]:.6f} m, block rose {zb[-1] - zb[0]:.6f} m")
    print(f"  dead strand: windowed {Tdw.min():.6f}..{Tdw.max():.6f} N, derived {ans['T_dead']:.6f} "
          f"(worst {np.abs(Tdw / ans['T_dead'] - 1).max():.2e}; raw worst {np.abs(Td[st] / ans['T_dead'] - 1).max():.2e}; "
          f"vs W/2 {Tdw.mean() / (ans['W'] / 2) - 1:+.2e})")
    print(f"  pulled strand: windowed {Tpw.min():.6f}..{Tpw.max():.6f} N, derived {ans['T_pull']:.6f} "
          f"(worst {np.abs(Tpw / ans['T_pull'] - 1).max():.2e}; raw worst {np.abs(Tp[st] / ans['T_pull'] - 1).max():.2e}; "
          f"vs W/2 {Tpw.mean() / (ans['W'] / 2) - 1:+.2e})")
    rat = Tpw / Tdw
    print(f"  ratio pulled / dead windowed {rat.min():.5f}..{rat.max():.5f}, e^(mu pi) {e:.5f} "
          f"(worst {np.abs(rat / e - 1).max():.2e}); sum worst {np.abs((Tdw + Tpw) / ans['carried'] - 1).max():.2e}; "
          f"peak segment {Tmax.max():.4f} N; omega dt {wdt[0]:.5f}, derived {ans['omega_dt']:.5f}; "
          f"block x, y {Xend[0]:.2e}, {Xend[1]:.2e}")
    assert Tmax.max() < 2 * ans["W"], Tmax.max()
    assert abs(slope / ans["ratio"] - 1) < 0.01, slope
    if mu == 0:
        assert np.all(np.abs(Tdw / ans["T_dead"] - 1) < 0.01), np.abs(Tdw / ans["T_dead"] - 1).max()
        assert np.all(np.abs(Tpw / ans["T_pull"] - 1) < 0.01), np.abs(Tpw / ans["T_pull"] - 1).max()
    else:
        assert np.all(np.abs(rat / e - 1) < 0.05), np.abs(rat / e - 1).max()
        assert np.all(np.abs((Tdw + Tpw) / ans["carried"] - 1) < 0.01)
    assert abs(wdt[0] / ans["omega_dt"] - 1) < 0.02, (wdt[0], ans["omega_dt"])
    assert abs(Xend[0]) < 1e-9 and abs(Xend[1]) < 1e-9
    return wall




# Rung 2.8's lean: the pulled end swung this far beyond the slot's band
# along the collar's axis (10 mm in the 0.3 m strand, 33 mrad), enough to
# draw the wrap onto the slot's wall within the settle frictionless and
# early in the stroke at mu 0.1 (at 3 mm the mu 0.1 wrap reached the wall
# only 0.25 s into the stroke).  The strand's turn over the rim's edge,
# e^(mu a), is in the derived tensions (level2.collar_tackle).
COLLAR_LEAN = 10e-3


@pytest.mark.parametrize("lay,mu", [("centred", 0.0), ("centred", 0.1), ("lean", 0.0), ("lean", 0.1)])
def test_2_8_collar_tackle(tmp_path, lay, mu):
    """Rung 2.8: rung 2.7's tackle as the saber does it.  The "pulley" is a
    tube's collar (level2.collar_tackle: a 10 mm collar on a short tube,
    mk2's proportions) with a slot two cord diameters wide and two deep cut
    round it; mk2's 0.36 mm cord turns 180 deg round the slot's floor.  The
    tube is a SLIDE body on a vertical axis, held by nothing but the cord.
    Two lays: "centred", rung 2.7's (both strands vertical in the slot's
    mid-plane, so nothing pushes the cord toward a wall), and "lean": the
    pulled end swung COLLAR_LEAN beyond the slot's band during the settle,
    so the pulled strand draws the cord sideways for the whole stroke and
    only the wall keeps the loop in the slot.

    The ladder's pass, every case:
    - the loop stays: the cable stays round the collar for the full stroke.
      Asserted from the particles' positions every substep, in the collar's
      frame (its axis along world y through the block's position):
      (1) no particle leaves the slot's band: every particle centre inside
          the collar's radius (closer to its axis than the rim, that is,
          down in the slot) within slot_width / 2 - r of the slot's
          mid-plane - a centre touching a wall is at that limit - plus the
          penetration target.  Centred, the strands' particles too (above
          the slot they hang in its plane); leaning, the pulled strand
          leaves the band above the rim by design, so it is held to the
          band only down in the slot.  Leaning, the wall must be doing the
          holding: the pulled strand drawn more than a cord diameter past
          the band above the rim, and the cord in the slot on the wall
          (its furthest particle within 1 um of the band's edge) at some
          substep of the stroke;
      (2) nothing below the floor: every particle in the slot at least the
          floor's radius + r from the axis, less the penetration target;
      (3) the wrap is there: every particle below the axis is on the floor
          (its radius within 1 um of floor + r: pressed onto it, not lifted
          toward the rim), and their number is the half wrap's, pi Rc /
          spacing, within two particles.
    - the same ratios as 2.7 (check_tackle, test_2_7_tackle's docstring):
      the block's speed half the pulled end's within 1 % (against the
      derived ratio, which carries the strands' strain difference and,
      leaning, the pulled strand's cos a); frictionless both strands at
      their derived tension (leaning, the carried weight on T_dead +
      e^(mu a) T_pull cos a: the strand's turn over the rim) within 1 % in
      every load-cell window (eight periods of the block's
      ~71 Hz bounce on the two strands); with friction the strands' ratio
      e^(mu pi) within 5 % and the sum the carried weight within 1 %
      (check_tackle's sum is T_dead + T_pull against carried; leaning,
      the rim's e^(mu a) cos a moves it by 2e-3, inside the tolerance and
      printed)."""
    sc, ans = level2.collar_tackle(str(tmp_path), mu=mu, lean=COLLAR_LEAN if lay == "lean" else None)
    check_collar(sc, ans, lay, mu)


def check_collar(sc, ans, lay, mu):
    """test_2_8_collar_tackle's run and pass on a collar tackle scene
    (level2.collar_tackle; rung G.2's levelG.collar_tackle on guides)."""
    r = ans["diameter"] / 2
    tol = sc.solver.penetration_target
    Rc, band, R_o = ans["Rc"], ans["band"], ans["radius_collar"]
    n_wrap = math.pi * Rc / ans["spacing"]
    worst = {"band_all": 0.0, "band": 0.0, "wall_gap": np.inf, "floor": np.inf, "wrap_dev": 0.0, "n_min": 10 ** 9,
             "n_max": 0}

    def each(sol, x, X):
        off = np.abs(x[:, 1] - X[1])                    # from the slot's mid-plane (the collar's axis is world y)
        rho = np.hypot(x[:, 0] - X[0], x[:, 2] - X[2])  # from the collar's axis
        worst["band_all"] = max(worst["band_all"], float(off.max()))
        inside = rho < R_o
        worst["band"] = max(worst["band"], float(off[inside].max()))
        if sol.time > ans["settle"]:
            worst["wall_gap"] = min(worst["wall_gap"], band - float(off[inside].max()))
        worst["floor"] = min(worst["floor"], float(rho[inside].min()))
        below = x[:, 2] < X[2]
        nb = int(below.sum())
        worst["n_min"], worst["n_max"] = min(worst["n_min"], nb), max(worst["n_max"], nb)
        if nb:
            worst["wrap_dev"] = max(worst["wrap_dev"], float(np.abs(rho[below] - Rc).max()))

    wall = check_tackle(sc, ans, mu, each=each, label=f"collar tackle ({lay})")
    print(f"  slot: band {band * 1e6:.1f} um; furthest off the mid-plane in the slot {worst['band'] * 1e6:.4f} um, "
          f"anywhere {worst['band_all'] * 1e6:.2f} um; closest to the wall in the stroke {worst['wall_gap'] * 1e6:.4f} um; "
          f"closest to the axis {worst['floor'] * 1e6:.4f} um vs floor + r {Rc * 1e6:.4f} um; below the axis "
          f"{worst['n_min']}..{worst['n_max']} particles (half wrap {n_wrap:.1f}), off the floor by at most "
          f"{worst['wrap_dev'] * 1e9:.2f} nm; lean {math.degrees(ans['lean']):.3f} deg; {wall:.1f} s")
    assert worst["band"] <= band + tol, worst["band"]
    if lay == "centred":
        assert worst["band_all"] <= band + tol, worst["band_all"]
    else:
        assert worst["band_all"] > band + ans["diameter"], worst["band_all"]
        assert worst["wall_gap"] < 1e-6, worst["wall_gap"]
    assert worst["floor"] >= Rc - tol, worst["floor"]
    assert worst["wrap_dev"] < 1e-6, worst["wrap_dev"]
    assert abs(worst["n_min"] - n_wrap) <= 2 and abs(worst["n_max"] - n_wrap) <= 2, (worst["n_min"], worst["n_max"])


def _run_motor(sc, ans):
    """Run a level2.motor_drum scene, the monitors checked at its output
    rate; the per-output trace the motor tests judge."""
    import time
    from involve.scene import piecewise
    sol = Solver(sc)
    mon = Monitors(sol)
    di, li = sol.body_index["drum"], sol.body_index["load"]
    (dr,) = sc.drives
    ax = np.asarray(sc.bodies[di].axis, float)
    per = int(round(1.0 / sc.scenario.output_rate / sc.solver.substep))
    nout = int(round(sc.scenario.duration * sc.scenario.output_rate))
    keys = ("t", "angle", "speed", "tau", "cur", "duty", "T_run", "bead_z", "wdt_drum", "wdt_load", "bead_ct",
            "T_max", "n_off")
    tr = {k: [] for k in keys}
    t0 = time.time()
    for _ in range(nout):
        for _ in range(per):
            sol.substep()
        st = sol.state()
        mon.check(st)
        n = sol.n
        on = np.nonzero(st["cbody"] == di)[0]
        ko = int(on.max())                                     # the take-off: the last particle on the drum
        T = st["tension"]
        wdt = sol.coup_wdt.numpy()
        for k, v in (("t", st["t"]), ("angle", st["angle"][di]), ("speed", float(st["W"][di] @ ax)),
                     ("tau", st["motor_torque"][di]), ("cur", st["motor_current"][di]),
                     ("duty", float(piecewise(dr.duty, st["t"])[0])), ("T_run", float(T[ko:n - 1].mean())),
                     ("bead_z", st["x"][n - 1][2]), ("wdt_drum", wdt[di]), ("wdt_load", wdt[li]),
                     ("bead_ct", st["ctype"][n - 1]), ("T_max", float(T.max())),
                     ("n_off", int(np.sum(st["cbody"][ko + 1:n - 1] >= 0)))):
            tr[k].append(v)
    wall = time.time() - t0
    assert np.all(np.isfinite(sol.x.numpy()))
    return {k: np.asarray(v) for k, v in tr.items()}, mon, wall


def _upward_crossings(t, y, level):
    """Times of the samples at which y goes from <= level to > level (the
    first sample counts if it starts over)."""
    over = y > level
    prev = np.concatenate([[False], over[:-1]])
    return list(t[over & ~prev])


@pytest.mark.parametrize("case", ["hang", "stall_limit", "stall_duty"])
def test_2_9_motor(tmp_path, case):
    """Calibration case for the motor drive (rung P.5 of the level-4 prep;
    a calibration case, not a ladder rung: the ladder's own motor is rung
    4.5's).  Rung 2.6's plain drum as a `hinge` turned by a `motor` drive
    with mk2's figures - stall torque, no-load speed, current line, the
    DRV8874 limit as a torque limit, the rotor's inertia at the drum, the
    firmware's stall window, the stroke's duty ramp - all read from
    mechanics.derive() (level2.mk2_motor), winding mk2's cord at radius
    rho to rung 2.3's steel bobbin on its knot (level2.motor_drum).

    - "hang": the bobbin a vertical slide body, its weight W chosen at
      half the driver's torque limit over rho.  Pass: the steady speed (the
      angle's advance over the last `window`) is on the line, omega0 duty
      - W rho / k (k = tau_s / omega0), within 1 %, with W the bobbin, the
      bead and the hanging cord (its length from the bead's height); the
      mean current there is i(W rho) = i0 + (i_stall - i0) W rho / tau_s
      within 1 %.  motor_stall and body_jam silent.
    - "stall_limit" (duty 1) and "stall_duty" (duty half the limit's share
      of the stall torque, derived): the bobbin FIXED - the cord's far end
      held.  Pass: it stalls at tau = min(tau_s duty, torque_limit) within
      1 % - the run's tension x rho, and the applied motor torque, each the
      mean over whole periods of the drum's torsional oscillation on the
      run after the stall (at the limit the motor is a current regulator,
      a torque with no speed term, so nothing but the cord's numerical
      damping takes that oscillation out; at duty < 1 the line's damping
      does); motor_stall fires once, stall_window after the speed fell
      (for good) under 5 % of no-load x duty (judged from the trace the
      monitor saw: exactly the first check a window after); body_jam's
      motor branch fires (the bobbin, expected to rise, has not moved and
      the drive is stalled).
    - all: motor_current fires exactly at the trace's upward crossings of
      the declared limit (the carrier's continuous rating, under its
      chopping limit) - at the limit's stall it must cross (i(torque_limit)
      is the driver limit), at the duty's it must not, nor at the hang's
      steady current.  The coupling guard's measure for the hinge, the
      rotational EA rho^2 / l / I, equals the derived value within 2 %
      (l the run's rest length, from the scene's lay and the drum's angle;
      I the drum's with the rotor's), and the bobbin's EA / l / m on the
      hang.  knot_through silent and the bead stuck in its seat throughout."""
    mot = level2.mk2_motor()
    if case == "hang":
        sc, ans = level2.motor_drum(str(tmp_path), end="hang", duty=1.0)
    elif case == "stall_limit":
        sc, ans = level2.motor_drum(str(tmp_path), end="fixed", duty=1.0)
    else:
        duty = 0.5 * mot["torque_limit"] / mot["stall_torque"]
        sc, ans = level2.motor_drum(str(tmp_path), end="fixed", duty=duty)
    tr, mon, wall = _run_motor(sc, ans)
    t = tr["t"]
    ev = [e for e in mon.events]
    by = {m: [e for e in ev if e.monitor == m] for m in ("motor_stall", "motor_current", "body_jam", "knot_through")}
    others = [e for e in ev if e.monitor not in by]
    tau_s, w0, k_m, rho, duty = ans["tau_s"], ans["w0"], ans["k_m"], ans["rho"], ans["duty"]
    i0, isl = ans["current"]["i0"], ans["current"]["i_stall"]
    i_limit = ans["current"]["limit"]
    EA, dt = ans["EA"], ans["substep"]

    def amps(tau):
        return i0 + (isl - i0) * tau / tau_s

    print(f"motor {case}: duty {duty:.6f}, tau_s {tau_s:.6f} N m, omega0 {w0:.4f} rad/s, torque limit "
          f"{ans['torque_limit']:.6f} N m (driver {mot['driver_limit']:.4f} A), I {ans['I_axis']:.4e} kg m^2; "
          f"{len(t)} outputs, {wall:.1f} s; events {[e.as_dict() for e in ev]}")
    # the coupling guard, at the last output: the drum's rotational measure
    # on the run to the bead (and the bobbin's when it slides)
    h_end = float(ans["tangent"][2] - tr["bead_z"][-1])        # the run's stretched length now
    T_end = float(tr["T_run"][-1])
    l_end = h_end / (1 + T_end / EA)                           # its rest length
    wdt_drum = math.sqrt(EA / l_end * rho ** 2 / ans["I_axis"]) * dt
    print(f"  coupling: drum omega dt {tr['wdt_drum'][-1]:.6f}, derived {wdt_drum:.6f} "
          f"({tr['wdt_drum'][-1] / wdt_drum - 1:+.2e}); run {h_end * 1e3:.3f} mm at {T_end:.4f} N")
    assert abs(tr["wdt_drum"][-1] / wdt_drum - 1) < 0.02, (tr["wdt_drum"][-1], wdt_drum)
    assert by["knot_through"] == [] and np.all(tr["bead_ct"] == C_STICK), "the bead left its seat"
    assert others == [], others
    # motor_current: exactly at the trace's upward crossings of the limit
    cross = _upward_crossings(t, tr["cur"], i_limit)
    print(f"  current: largest {tr['cur'].max():.5f} A, limit declared {i_limit} A; crossings {cross}, events "
          f"{[e.t for e in by['motor_current']]}")
    assert [e.t for e in by["motor_current"]] == cross

    if case == "hang":
        w = t >= t[-1] - ans["window"] - 1e-12
        tw = t[w]
        omega = (tr["angle"][w][-1] - tr["angle"][w][0]) / (tw[-1] - tw[0])
        h_mid = float(ans["tangent"][2] - np.interp(0.5 * (tw[0] + tw[-1]), t, tr["bead_z"]))
        W = (ans["m_load"] + ans["m_bead"]) * level2.G + ans["lam"] * level2.G * h_mid
        tau_load = W * rho
        omega_line = w0 * duty - tau_load / k_m
        i_line = amps(tau_load)
        i_mean = float(tr["cur"][w].mean())
        print(f"  steady over {tw[0]:.3f}..{tw[-1]:.3f} s: omega {omega:.5f} rad/s, line {omega_line:.5f} "
              f"({omega / omega_line - 1:+.3e}); current {i_mean:.5f} A, i(W rho) {i_line:.5f} "
              f"({i_mean / i_line - 1:+.3e}); motor torque {tr['tau'][w].mean():.6f}, W rho {tau_load:.6f}; "
              f"run tension {tr['T_run'][w].mean():.5f} N, W {W:.5f}; peak segment {tr['T_max'].max():.4f} N")
        wdt_load = math.sqrt(EA / l_end / ans["m_load"]) * dt
        print(f"  coupling: bobbin omega dt {tr['wdt_load'][-1]:.6f}, derived {wdt_load:.6f}")
        assert abs(omega / omega_line - 1) < 0.01, (omega, omega_line)
        assert abs(i_mean / i_line - 1) < 0.01, (i_mean, i_line)
        assert i_line < i_limit and np.all(tr["cur"][w] <= i_limit)
        assert abs(tr["wdt_load"][-1] / wdt_load - 1) < 0.02, (tr["wdt_load"][-1], wdt_load)
        assert by["motor_stall"] == [] and by["body_jam"] == []
        return

    # stalled: the drum's torsional oscillation's whole periods, after the
    # ramp and a stall window
    tau_stall = min(tau_s * duty, ans["torque_limit"])
    hold = t >= ans["accel"] + ans["stall_window"]
    th, Th, qh = t[hold], tr["T_run"][hold], tr["tau"][hold]
    up = np.nonzero((Th[1:] > Th.mean()) & (Th[:-1] <= Th.mean()))[0] + 1
    if len(up) >= 2 and np.ptp(Th) > 1e-3 * Th.mean():
        sl = slice(int(up[0]), int(up[-1]))                    # whole periods
    else:
        sl = slice(0, len(th))                                 # settled: no oscillation left to average out
    T_mean = float(Th[sl].mean())
    tau_mean = float(qh[sl].mean())
    print(f"  stall over {th[sl][0]:.3f}..{th[sl][-1]:.3f} s ({max(len(up) - 1, 0)} periods): run tension "
          f"{T_mean:.5f} N (ripple {np.ptp(Th):.4f} N), x rho {T_mean * rho:.6f} N m, motor torque {tau_mean:.6f}; "
          f"expected min(tau_s duty, limit) = {tau_stall:.6f} N m, tension {tau_stall / rho:.5f} N "
          f"({T_mean * rho / tau_stall - 1:+.3e}, motor {tau_mean / tau_stall - 1:+.3e})")
    assert abs(T_mean * rho / tau_stall - 1) < 0.01, (T_mean * rho, tau_stall)
    assert abs(tau_mean / tau_stall - 1) < 0.01, (tau_mean, tau_stall)
    # motor_stall: once, a stall window after the speed fell under 5 % for good
    thr = 0.05 * w0 * np.abs(tr["duty"])
    stalled = (tr["duty"] != 0) & (np.abs(tr["speed"]) < thr)
    assert stalled[-1]
    k = len(stalled) - 1
    while k > 0 and stalled[k - 1]:
        k -= 1
    t_under = t[k]
    expect_t = t[np.argmax(t >= t_under + ans["stall_window"] - 1e-12)]
    print(f"  motor_stall: speed under 5 % of no-load x duty from {t_under:.4f} s; event at "
          f"{[e.t for e in by['motor_stall']]}, expected {expect_t:.4f} ({ans['stall_window']} s later)")
    assert len(by["motor_stall"]) == 1 and by["motor_stall"][0].t == expect_t
    assert by["motor_stall"][0].detail["since"] == t_under
    # body_jam's motor branch
    print(f"  body_jam: {[e.as_dict() for e in by['body_jam']]}")
    assert len(by["body_jam"]) == 1 and by["body_jam"][0].detail["body_advance"] == 0.0
    assert by["body_jam"][0].t >= ans["stall_window"] - 1e-12
    # the current: at the limit's stall it is the driver's limit, over the
    # continuous rating, so it crossed; at the duty's it stays under
    i_stall_run = amps(tau_stall)
    if case == "stall_limit":
        assert abs(i_stall_run / mot["driver_limit"] - 1) < 1e-9
        assert i_stall_run > i_limit and len(cross) >= 1
        assert abs(tr["cur"][hold].mean() / i_stall_run - 1) < 0.01
    else:
        assert i_stall_run < i_limit and by["motor_current"] == []
