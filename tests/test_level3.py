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


def run_free(sc, folder, ans):
    """Run rung 3.2's scene substep by substep, recording the inner tube's
    pose and velocities, its kinetic energy, and every substep's deepest
    body-body contact two ways: at the END of the substep (bb_depth_end:
    the poses after the contact solve, queried afresh against the mesh)
    and in the trial (bb_depth: the predicted poses the solve starts
    from)."""
    from involve.solver import quat_rotate_inv
    sc.save(str(folder / "tube.json"))
    sol = Solver(sc)
    i = sol.body_index["inner"]
    m, I = ans["mass"], ans["inertia"]
    rec = {k: [] for k in ("t", "X", "Q", "ke", "depth_end", "depth_trial", "lam")}
    k = i * sol.nb + sol.body_index["outer"]
    for _ in range(int(round(sc.scenario.duration / sc.solver.substep))):
        sol.substep()
        X, Q = sol.X.numpy()[i].copy(), sol.Q.numpy()[i].copy()
        V, W = sol.V.numpy()[i], sol.W.numpy()[i]
        wb = quat_rotate_inv(Q, W)
        rec["t"].append(sol.time)
        rec["X"].append(X)
        rec["Q"].append(Q)
        rec["ke"].append(0.5 * m * V @ V + 0.5 * wb @ I @ wb)
        rec["depth_end"].append(float(sol.c_depth_end.numpy()[:sol.ns].max()))
        rec["depth_trial"].append(float(sol.c_depth.numpy()[:sol.ns].max()))
        rec["lam"].append(float(sol.p_lam.numpy()[k]))
    return sol, {key: np.array(v) for key, v in rec.items()}


@pytest.mark.parametrize("clearance", [0.05e-3, 0.2e-3])
def test_3_2_play(tmp_path, clearance):
    """Rung 3.2 (calibration case 4, play and penetration): rung 3.1's pair
    with the inner tube FREE (6 dof, no joint) and gravity across the axis.
    Two runs, gravity along -y and along +y; each starts the tube coaxial
    at rest, and it falls across the clearance onto the bore and settles
    (level3.free_tube).  Clearance 0.05 and 0.2 mm (the ladder's range
    for mk2's resin fits, and four times wider), mu 0.1.

    Sample density (GOAL, 'Body-body contact': set by the clearance to
    resolve; level3.sample_columns): the samples are the outside's
    vertices, `columns` round by 21 rings.  The clearance needs only 16
    columns at 50 um and 32 at 0.2 mm (two near-conforming surfaces part
    by c dphi^2 / 8 between samples dphi apart; within the 1 um target);
    the mesh's own faceting of the round tube needs 180 (its flats' sagitta
    within the target), so 180 x 21 = 3780 samples.  Cost: the trial
    query and the end-of-substep query are one mesh query per sample each
    (in parallel); the sweeps visit only the ~40 touching.

    Pass:
    - PLAY: half the travel between the two rests (each the mean of the
      tube's y over the last 0.05 s) equals c within 10 % (the ladder's);
      also each rest equals the mesh-exact one (level3.mesh_rest: where
      these two meshes touch, c + 11 / 37 nm) within the resolution target
      - the contact depth's accuracy itself;
    - PENETRATION: no contact deeper than solver.penetration_target at
      the end of any substep - the deepest sample, queried against the
      bore's mesh after the contact solve (bb_depth_end).  The trial depth
      (bb_depth, the predicted poses before the solve) is not the measure:
      landing at sqrt(2 g c) = 31 / 63 mm/s it overshoots by v dt = 1.8 /
      4 um, which the same substep's solve removes; it is printed, and
      held to the target once the tube has landed (from 10 substeps after
      the first contact on), when it is the g dt^2 of one substep's fall;
    - NO SPURIOUS ROTATION about the axis: the tube's rest turn about z,
      times r_out, is within the resolution target (its surface has not
      been turned round by more than that), and at no substep has it
      turned more than rolling accounts for (rolling without slip in the
      bore turns it by its lateral excursion / r_out; the landing rocks
      it), plus the target.  The other two rotations likewise;
    - AT REST: kinetic energy below 1e-9 J over the last 0.05 s (the
      ladder's bound; it lands with m g c = 0.7 / 2.8 uJ), and no chatter:
      over that window the axis moves by less than the resolution target.
    """
    target = None
    rests = {}
    for side in (-1.0, 1.0):
        sc, ans = level3.free_tube(str(tmp_path / f"side{side:+.0f}"), clearance=clearance, side=side, mu=0.1)
        target = sc.solver.penetration_target
        sol, r = run_free(sc, tmp_path / f"side{side:+.0f}", ans)
        t, X, Q = r["t"], r["X"], r["Q"]
        print(f"c {clearance * 1e3} mm, side {side:+.0f}: {ans['columns']} columns (clearance's {ans['n_clear']}, "
              f"mesh's {ans['n_mesh']}), {sol.ns} samples, m {ans['mass'] * 1e3:.4f} g")
        last = t > t[-1] - 0.05
        y_rest = X[last, 1].mean()
        rests[side] = y_rest
        # Penetration: every substep, at its end.
        print(f"  deepest contact: end of substep {r['depth_end'].max():.3e} m, trial {r['depth_trial'].max():.3e} m "
              f"(target {target:.1e})")
        assert r["depth_end"].max() < target, r["depth_end"].max()
        first = int(np.argmax(r["lam"] > 0.0))
        assert r["lam"][first] > 0.0
        assert r["depth_trial"][first + 10:].max() < target, r["depth_trial"][first + 10:].max()
        # The rest against the mesh-exact one, and on gravity's side.
        print(f"  rest |y| - c = {side * y_rest - clearance:+.4e} m, mesh-exact {ans['rest'] - clearance:+.4e} m "
              f"(diff {side * y_rest - ans['rest']:+.2e}); x {X[last, 0].mean():+.2e} m")
        assert abs(side * y_rest - ans["rest"]) < target, (side * y_rest, ans["rest"])
        # Rotation: the rotation vector of each pose (from the identity).
        rot = np.array([2.0 * q[:3] * (1.0 if q[3] >= 0 else -1.0) for q in Q])   # small angles: 2 x vector part
        lat = np.abs(X[:, 0]).max()
        print(f"  turn about the axis: rest {rot[-1, 2]:+.3e} rad (x r_out {rot[-1, 2] * ans['r_out']:+.2e} m), "
              f"max {np.abs(rot[:, 2]).max():.3e} rad (x r_out {np.abs(rot[:, 2]).max() * ans['r_out']:.2e} m, "
              f"lateral excursion {lat:.2e} m); tilt max {np.abs(rot[:, :2]).max():.2e} rad")
        assert abs(rot[-1, 2]) * ans["r_out"] < target
        assert np.abs(rot[:, 2]).max() * ans["r_out"] < lat + target
        assert np.abs(rot[:, :2]).max() * 0.5 * 20e-3 < target       # tilt x half the tube's length
        # At rest: no kinetic energy, no chatter.
        print(f"  KE: max over the last 0.05 s {r['ke'][last].max():.3e} J, final {r['ke'][-1]:.3e} J; "
              f"axis moved {np.ptp(X[last, :2], axis=0).max():.2e} m over it")
        assert r["ke"][last].max() < 1e-9
        assert np.ptp(X[last, :2], axis=0).max() < target
    play = 0.5 * (rests[1.0] - rests[-1.0])
    print(f"play {play:.6e} m against c = {clearance:.6e} m ({play / clearance - 1:+.2e})")
    assert abs(play - clearance) < 0.1 * clearance, (play, clearance)
