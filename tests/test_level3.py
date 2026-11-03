"""Level 3: rigid bodies in contact (INVOLVE-GOAL.md, test ladder)."""

import math

import numpy as np
import pytest

import level3
from involve.solver import Solver


def run_tube(sc, folder):
    """Run rung 3.1's scene substep by substep, recording what the test
    reads: the inner tube's com, the contact patch's summed normal impulse
    and its friction impulse on the inner tube (inner, outer pair), and the
    slide joint's limit move."""
    sc.save(str(folder / "tube.json"))
    sol = Solver(sc)
    i, o = sol.body_index["inner"], sol.body_index["outer"]
    k = i * sol.nb + o
    dt = sc.solver.substep
    rec = {"t": [0.0], "X": [sol.X.numpy()[i].copy()], "lam": [0.0], "ft": [np.zeros(3)], "clamp": [0.0]}
    for _ in range(int(round(sc.scenario.duration / dt))):
        sol.substep()
        rec["t"].append(sol.time)
        rec["X"].append(sol.X.numpy()[i].copy())
        rec["lam"].append(float(sol.p_lam.numpy()[k]))
        rec["ft"].append(sol.p_ft.numpy()[k].copy())
        rec["clamp"].append(float(sol.joint_clamp.numpy()[i]))
    return sol, {key: np.array(v) for key, v in rec.items()}


def test_3_1_axial(tmp_path):
    """Rung 3.1 (a): gravity along the axis.  The inner tube, coaxial in
    the bore at 50 um radial clearance on its slide joint, falls freely:
    nothing presses it on the bore, so no contact carries anything and
    nothing holds it back.  Pass: the acceleration, the t^2 coefficient of
    a quadratic fit to its height over the run, within 1 % of g; and no
    contact impulse, no move by the joint's limit and no lateral motion at
    any substep."""
    sc, ans = level3.sliding_tube(str(tmp_path), phi_deg=0.0, mu=0.3)
    sol, r = run_tube(sc, tmp_path)
    a = -2.0 * np.polyfit(r["t"], r["X"][:, 2], 2)[0]
    print(f"axial: a = {a:.6f} against g = {level3.G} ({(a - level3.G) / level3.G:+.2e})")
    assert abs(a - level3.G) < 0.01 * level3.G, (a, level3.G)
    assert np.all(r["lam"] == 0.0), r["lam"].max()
    assert np.all(r["clamp"] == 0.0)
    assert np.abs(r["X"][:, :2] - r["X"][0, :2]).max() == 0.0


def check_tilted(sc, ans, r, target, settle=5e-3):
    """Rung 3.1 (b)'s checks on a run (test_3_1_tilted): see there."""
    dt = sc.solver.substep
    t, X = r["t"], r["X"]
    m, g = ans["mass"], level3.G
    w = t > settle
    # The joint never takes the lateral load: its limit (the play, twice the
    # clearance) is never reached, so the bore alone holds the tube across
    # the axis ...
    assert np.all(r["clamp"] == 0.0), r["clamp"].max()
    # ... at the clearance: every substep the tube's axis is the clearance
    # from the bore's, to the resolution target (no contact deeper than it,
    # and the tube resting on the bore, not floating off it), on the side the
    # across-axis gravity presses it to (-x).
    off = np.hypot(X[:, 0], X[:, 1])
    gap = off - ans["clearance"]
    print(f"  radial offset - clearance: {gap.min():+.3e} .. {gap.max():+.3e} m (target {target:.1e})")
    assert np.abs(gap).max() < target, (gap.min(), gap.max())
    assert np.all(X[1:, 0] < 0.0)
    # ... and stays on the contact line under the across-axis gravity: the
    # tube is not walked round the bore (y, along the bore's surface there)
    # by more than the resolution target.  Nothing pushes it that way; the
    # normal sweeps did, before they were projected (design record, rung 3.1).
    print(f"  sideways (round the bore): {np.abs(X[:, 1] - X[0, 1]).max():.3e} m")
    assert np.abs(X[:, 1] - X[0, 1]).max() < target
    # The normal load, from the contact impulses: the patch's summed
    # normal impulse / dt^2 each substep, its mean over the window against
    # N = m g sin(phi), within 5 %.
    N = r["lam"][w].mean() / dt ** 2
    # The friction, two ways.  From the contact impulses: the patch's
    # friction impulse along the axis / dt^2, its mean over the window,
    # against mu x the measured N (it opposes the slide down -z, so it is
    # along +z).  From the motion: a quadratic fit to the height over the
    # window gives the acceleration a, and the friction that leaves it is
    # m (g cos(phi) - a), against mu m g sin(phi).  Each within 5 %.
    Ff = r["ft"][w][:, 2].mean() / dt ** 2
    a = -2.0 * np.polyfit(t[w], X[w, 2], 2)[0]
    F_kin = m * (g * math.cos(ans["phi"]) - a)
    muN = ans["mu"] * ans["N"]
    print(f"  N = {N:.6e} against m g sin(phi) = {ans['N']:.6e} ({N / ans['N'] - 1:+.2e})")
    print(f"  friction (impulses) = {Ff:.6e} against mu N(measured) = {ans['mu'] * N:.6e} "
          f"({Ff / (ans['mu'] * N) - 1:+.2e})")
    print(f"  a = {a:.6f} against {ans['a']:.6f}; friction (motion) = {F_kin:.6e} against mu m g sin(phi) = "
          f"{muN:.6e} ({F_kin / muN - 1:+.2e})")
    assert abs(N - ans["N"]) < 0.05 * ans["N"], (N, ans["N"])
    assert abs(Ff - ans["mu"] * N) < 0.05 * ans["mu"] * N, (Ff, ans["mu"] * N)
    assert abs(F_kin - muN) < 0.05 * muN, (F_kin, muN)


@pytest.mark.parametrize("phi,mu,clearance", [(30.0, 0.1, 0.05e-3), (30.0, 0.3, 0.05e-3),
                                              (60.0, 0.1, 0.05e-3), (60.0, 0.3, 0.05e-3),
                                              (60.0, 0.3, 0.1e-3)])
def test_3_1_tilted(tmp_path, phi, mu, clearance):
    """Rung 3.1 (b): the axis tilted by phi from gravity.  The inner tube's
    weight has m g sin(phi) across the axis, carried by TUBE-TUBE contact -
    the inner tube's sampled outside against the bore's mesh - since the
    slide joint has lateral play (level3.sliding_tube, design record) and
    holds only its rotation; along the axis it slides down with friction
    mu N.  Pass (the ladder's 5 %): the normal load the contact impulses
    carry equal to m g sin(phi); the friction they apply equal to mu x
    that N; and the friction the motion shows, m (g cos(phi) - a), equal
    to mu m g sin(phi).  Also: the joint's limit never acts, and the tube
    rests on the bore at the clearance to within the resolution target
    every substep.  Two tilts, two mu, and the larger clearance once (0.05
    and 0.1 mm, the ladder's range for mk2's resin fits).  The window
    starts 5 ms in (fifty substeps; the tube starts at rest on the bore,
    see the scene)."""
    sc, ans = level3.sliding_tube(str(tmp_path), phi_deg=phi, mu=mu, clearance=clearance)
    assert ans["slides"]
    sol, r = run_tube(sc, tmp_path)
    print(f"phi {phi} deg, mu {mu}, clearance {clearance * 1e3} mm, {sol.ns} samples, m {ans['mass'] * 1e3:.4f} g")
    check_tilted(sc, ans, r, sc.solver.penetration_target)


@pytest.mark.parametrize("factor", [0.98, 1.02])
def test_3_1_static(tmp_path, factor):
    """Rung 3.1, the static case (as rung 0.4): the axis at theta' =
    factor x atan(mu) above the horizontal (phi = 90 deg - theta'), 2 %
    either side of the friction angle.  Below it, tan(theta') < mu: the
    tube, starting at rest on the bore, must not move along the axis at all;
    above it, it must slide - the 0.1 s slide the derived acceleration
    gives, g (sin(theta') - mu cos(theta')), within 5 % (the acceleration
    there is 0.6 % of g, so that is the friction to 3e-4 of mu N)."""
    mu = 0.3
    theta = factor * math.degrees(math.atan(mu))
    sc, ans = level3.sliding_tube(str(tmp_path), phi_deg=90.0 - theta, mu=mu, duration=0.1)
    assert ans["slides"] == (math.tan(math.radians(theta)) > mu)
    sol, r = run_tube(sc, tmp_path)
    dz = r["X"][-1, 2] - r["X"][0, 2]
    expect = -0.5 * ans["a"] * sc.scenario.duration ** 2
    print(f"theta' {theta:.4f} deg: slid {dz:.4e} m, derived {expect:.4e} m")
    assert np.all(r["clamp"] == 0.0)
    assert np.abs(r["X"][:, 1] - r["X"][0, 1]).max() < sc.solver.penetration_target
    if ans["slides"]:
        assert abs(dz - expect) < 0.05 * abs(expect), (dz, expect)
    else:
        assert np.abs(r["X"][:, 2] - r["X"][0, 2]).max() == 0.0, dz
