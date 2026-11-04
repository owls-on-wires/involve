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


def band_gaps(V, com, X, Q, r_bore, bore_sections):
    """Rung 3.3: how near each band is to bearing at the pose (X, Q): for
    the band vertices V (scene body frame) at z < 0 and at z > 0, the
    largest of (their world position . each bore flat's normal - the
    bore's apothem) - 0 where the band touches the bore's flats, negative
    clear of them, positive in them (tube_mesh's bore: flats centred on
    2 pi k / bore_sections, the fixed outer tube at the origin)."""
    from involve.solver import quat_rotate
    a = 2.0 * math.pi * np.arange(bore_sections) / bore_sections
    nrm = np.stack([np.cos(a), np.sin(a)], axis=1)
    out = []
    for sel in (V[:, 2] < 0.0, V[:, 2] > 0.0):
        P = np.array([X + quat_rotate(Q, v - com) for v in V[sel]])
        out.append(float((P[:, :2] @ nrm.T).max() - r_bore))
    return out


@pytest.mark.parametrize("span", [20e-3, 40e-3])
def test_3_3_tilt(tmp_path, span):
    """Rung 3.3 (calibration case 5, tilt): rung 3.2's free tube in its bore
    (mk2's 13.2 mm relief, 50 um radial clearance, mu 0.1, gravity across
    the axis), now carried on TWO bearing bands - 3 mm collars at its ends,
    the tube between them relieved by mk2's 0.5 mm chamber gap - and
    pushed sideways (scenario.loads: 0.2 N along -y, raised over 0.1 s and
    held) at a point on its axis one span beyond the +z band
    (level3.tilt_tube).  Two band spacings: 20 mm (mk2's overlap) and 40 mm.
    Which surfaces are sampled is decided by proximity at t = 0
    (Body.sample_margin): the test checks the solver sampled the bands
    and nothing else.

    Pass:
    - TILT (the ladder's): the tube's axis, from its quaternion, tilted by
      2 c / L within 10 %, c the radial clearance at the bands and L the
      spacing of the band edges that bear (the bands' outer edges), both
      from the meshes as written; the +z end toward the load (-y).  Also
      printed: the meshes' exact limit (level3.mesh_tilt), and checked
      sharper than the ladder asks - at the final pose BOTH bands bear on
      the bore (each band's nearest vertex within the resolution target of
      the bore's flats, level with them or in them by less than the
      target): the tilt is the geometric limit, not short of it;
    - PENETRATION: no contact deeper than solver.penetration_target at the
      end of any substep (bb_depth_end, as rung 3.2);
    - STABLE: over the last 0.5 s, neither band's centre on the axis
      moves by more than the resolution target (no drift, no creep round
      the bore).
    Also, the load sharing the tilt rests on: the bands' normal loads, from
    the contact patches' impulses (one patch per band, opposite normals).
    Across the axis they balance the load and the weight, near - far =
    F + m g, within 1 %.  Their moment is NOT determined by statics alone:
    with friction the two bands' axial friction forces (opposite, at
    opposite sides of the bore, 2 r apart) form a couple about the tilt
    axis that can carry part of the load's moment, up to 2 r mu x the
    lighter band's load - a beam on two frictional supports is statically
    indeterminate.  So the far band's load is checked to lie within that
    couple's reach of the frictionless statics R0 = (F a - m g L / 2) / L
    (the moment about the near band's edge), not equal to it; how much of
    the reach the run uses is the solver's (known limitations)."""
    sc, ans = level3.tilt_tube(str(tmp_path), span=span)
    target = sc.solver.penetration_target
    sc.save(str(tmp_path / "tube.json"))
    sol = Solver(sc)
    from involve.solver import PATCH_MAX, quat_rotate
    i, o = sol.body_index["inner"], sol.body_index["outer"]
    k = i * sol.nb + o
    dt = sc.solver.substep
    print(f"span {span * 1e3:.0f} mm: c {ans['c'] * 1e6:.3f} um, L {ans['L'] * 1e3:.3f} mm, {ans['columns']} columns, "
          f"{sol.ns} samples, m {ans['mass'] * 1e3:.4f} g")
    # Proximity chose the bands: every sample stands on a band's outside
    # (at the band radius), and every band vertex is a sample.
    S = sol.s_local.numpy()[:sol.ns] + sol.body_com[i]
    assert np.all(np.abs(np.hypot(S[:, 0], S[:, 1]) - ans["r_band"]) < 1e-9)
    assert sol.ns == ans["n_band_vertices"]
    X, Q, depth = [], [], []
    for _ in range(int(round(sc.scenario.duration / dt))):
        sol.substep()
        X.append(sol.X.numpy()[i].copy())
        Q.append(sol.Q.numpy()[i].copy())
        depth.append(float(sol.c_depth_end.numpy()[:sol.ns].max()))
    X, Q, depth = np.array(X), np.array(Q), np.array(depth)
    t = (np.arange(len(X)) + 1) * dt
    # Tilt: the angle of the tube's axis from the bore's.
    ax = np.array([quat_rotate(q, np.array([0.0, 0.0, 1.0])) for q in Q])
    tilt = np.arctan2(np.hypot(ax[:, 0], ax[:, 1]), ax[:, 2])
    plane = math.degrees(math.atan2(ax[-1, 0], -ax[-1, 1]))
    print(f"  tilt {tilt[-1]:.6e} rad against 2c/L = {ans['tilt']:.6e} ({tilt[-1] / ans['tilt'] - 1:+.2e}); "
          f"mesh-exact {ans['exact']:.6e} ({tilt[-1] / ans['exact'] - 1:+.2e}); plane {plane:+.2f} deg from -y")
    assert abs(tilt[-1] - ans["tilt"]) < 0.1 * ans["tilt"], (tilt[-1], ans["tilt"])
    assert ax[-1, 1] < 0.0
    V = np.asarray(sol.trimeshes[i].vertices, float) + sol.body_com[i]
    V = V[np.hypot(V[:, 0], V[:, 1]) > ans["r_band"] - 1e-9]
    gaps = band_gaps(V, sol.body_com[i], X[-1], Q[-1], ans["r_bore"], ans["bore_sections"])
    print(f"  bands' nearest approach to the bore at the end: far {gaps[0]:+.3e} m, near {gaps[1]:+.3e} m")
    assert all(abs(g) < target for g in gaps), gaps
    # Penetration, every substep's end.
    print(f"  deepest contact at a substep's end {depth.max():.3e} m (target {target:.1e})")
    assert depth.max() < target, depth.max()
    # Stable: the bands' centres on the axis over the last 0.5 s.
    last = t > t[-1] - 0.5
    drift = 0.0
    for z in (-span / 2 + ans["band"] / 2, span / 2 - ans["band"] / 2):
        P = np.array([x + quat_rotate(q, np.array([0.0, 0.0, z])) for x, q in zip(X[last], Q[last])])
        drift = max(drift, float(np.ptp(P, axis=0).max()))
    print(f"  over the last 0.5 s: bands moved {drift:.2e} m, tilt changed {np.ptp(tilt[last]):.2e} rad")
    assert drift < target, drift
    # Load sharing: the two patches' normal loads.
    npk = int(sol.p_np.numpy()[k])
    ql = sol.q_lam.numpy()[k * PATCH_MAX:k * PATCH_MAX + npk] / dt ** 2
    qc = sol.q_cen.numpy()[k * PATCH_MAX:k * PATCH_MAX + npk]
    assert npk == 2, npk
    m, g, F, a, L = ans["mass"], level3.G, ans["load"], ans["lever"], ans["L"]
    R0 = (F * a - m * g * L / 2) / L
    RL = F + m * g + R0
    far, near = (ql[0], ql[1]) if qc[0, 2] < qc[1, 2] else (ql[1], ql[0])
    reach = 2.0 * ans["r_band"] * ans["mu"] * min(far, near) / L
    print(f"  band loads: far {far:.5f} N, near {near:.5f} N; near - far {near - far:.5f} N against F + m g = "
          f"{F + m * g:.5f} ({(near - far) / (F + m * g) - 1:+.2e}); far against the frictionless {R0:.5f} "
          f"({far - R0:+.5f} N, the friction couple's reach +-{reach:.5f} N)")
    assert abs((near - far) - (F + m * g)) < 0.01 * (F + m * g)
    assert abs(far - R0) <= reach, (far, R0, reach)



def test_3_4_collar_seat(tmp_path):
    """Rung 3.4: a collar pulled by a cable until it seats on its parent's
    land - the first scene coupling a cable-driven body to a body-body hard
    stop (level3.collar_seat: mk2's B as the fixed parent, its 13.2 mm
    relief stepping in to a 10 mm land at the mouth; mk2's C as a FREE
    child, its 10 mm collar starting 0.5 mm below the land, 50 um radial
    clearance at both fits; mk2's 0.36 mm Spectra-like cord from a fixed
    end on the axis above, down into the child's neck to a knot bead under
    its cap; gravity along -z).  The fixed end rises on a minimum-jerk
    profile by the travel plus the stretch that brings the cord to the
    8 N pull once seated, then holds.  Nothing in the scene names the land:
    the collar's face, sampled because it is near the parent at t = 0,
    meets the parent's mesh.

    Pass (the ladder's, each from the scene's parameters and meshes):
    - THE STOP: at the end the collar's face stands within one particle
      spacing of the land's face (gap from the child's pose and the land's
      height in the parent's mesh) - and, sharper, within the penetration
      target of it on either side: seated, neither short of the land nor in
      it;
    - NO LAUNCH: from the first contact on, the face never drops back from
      the land by more than a particle spacing (printed: by how much it
      did);
    - THE PULL: once seated, the tension in the free run (the segment above
      the bead, read raw every substep) is EA (l / L0 - 1), l the fixed
      end's height (its motion table) less the bead's height with the child
      seated (derived: the land's height less the face's height in the
      child's frame plus the seat's), L0 the run's rest length.  It must
      climb to that value: every substep of the hold within 2 %, and the
      climb's slope against the end's rise after the seat (least squares)
      EA / L0 within 2 %;
    - PENETRATION: no contact deeper than solver.penetration_target at the
      end of any substep (bb_depth_end).
    Also, how the stop and the cord share the load: through the hold the
    land's normal load (the contact impulses / dt^2) is the cord's pull on
    the child less its weight, within 2 %; the bead stays stuck on its seat
    on the child (within a cord radius of rung 1.5's rest position, as rung
    2.3), knot_through silent; the coupling guard reads the derived omega
    dt within 2 %; over the hold the child moves less than the target; and
    before the seat the cord carries the child's weight (it is lifted, not
    thrown: the mean tension over the approach within 2 % of (m + bead) g;
    the start's bounce is printed, see there)."""
    from involve.monitors import Monitors
    from involve.solver import C_STICK, quat_rotate, quat_rotate_inv
    from involve.scene import piecewise
    sc, ans = level3.collar_seat(str(tmp_path))
    target = sc.solver.penetration_target
    spacing = ans["spacing"]
    dt = sc.solver.substep
    sol = Solver(sc)
    mon = Monitors(sol)
    i, o = sol.body_index["child"], sol.body_index["parent"]
    k = i * sol.nb + o
    kb = sol.n - 1                                   # the bead: the cord's last particle
    com = sol.body_com[i]
    print(f"m {ans['mass'] * 1e3:.4f} g, {sol.ns} samples, {sol.n} particles; arrival {ans['arrival'] * 1e3:.3f} mm/s, "
          f"seated push {ans['push'] * 1e6:.1f} um a substep, omega dt {ans['omega_dt']:.4f}")
    rec = {key: [] for key in ("t", "gap", "T", "lam", "depth", "ct", "cb", "bead", "X", "Q", "wdt")}
    for s in range(int(round(sc.scenario.duration / dt))):
        sol.substep()
        X, Q = sol.X.numpy()[i].copy(), sol.Q.numpy()[i].copy()
        face = X + quat_rotate(Q, np.array([0.0, 0.0, ans["face_local"]]) - com)
        rec["t"].append(sol.time)
        rec["gap"].append(ans["z_land"] - face[2])
        rec["T"].append(float(sol.tension.numpy()[kb - 1]))
        rec["lam"].append(float(sol.p_lam.numpy()[k]))
        rec["depth"].append(float(sol.c_depth_end.numpy()[:sol.ns].max()))
        rec["ct"].append(int(sol.ctype.numpy()[kb]))
        rec["cb"].append(int(sol.cbody.numpy()[kb]))
        rec["bead"].append(sol.x.numpy()[kb].copy())
        rec["X"].append(X)
        rec["Q"].append(Q)
        rec["wdt"].append(float(sol.coup_wdt.numpy()[i]))
        if s % 10 == 9:
            mon.check(sol.state())
    r = {key: np.array(v) for key, v in rec.items()}
    t, gap, T = r["t"], r["gap"], r["T"]
    assert np.all(np.isfinite(T))
    m, g, EA, L0 = ans["mass"], level3.G, ans["EA"], ans["L0"]
    W = (m + ans["m_bead"]) * g
    # The derived tension once seated, from the end's prescribed height.
    top = np.array([ans["top0"][2] + piecewise(ans["table"], tt)[2] for tt in t])
    T_seat = EA * ((top - ans["bead_seated_z"]) / L0 - 1.0)
    first = int(np.argmax(r["lam"] > 0.0))
    assert r["lam"][first] > 0.0, "the collar never reached the land"
    print(f"first contact at t = {t[first]:.4f} s, gap then {gap[first] * 1e9:+.2f} nm")

    # The stop.
    print(f"  gap at the end {gap[-1] * 1e9:+.3f} nm (spacing {spacing * 1e6:.0f} um, target {target * 1e9:.0f} nm)")
    assert gap[-1] < spacing
    assert abs(gap[-1]) < target, gap[-1]
    # No launch: the face never drops back from the land after the contact.
    back = gap[first:].max()
    print(f"  after the contact the face dropped back from the land by at most {back * 1e9:+.3f} nm")
    assert back < spacing
    # Penetration.
    print(f"  deepest contact at a substep's end {r['depth'].max() * 1e9:.3f} nm")
    assert r["depth"].max() < target, r["depth"].max()

    # The pull.
    hold = t > ans["move"]
    climb = (t > t[first]) & ~hold
    err_hold = T[hold] / T_seat[hold] - 1.0
    slope = np.polyfit(top[climb], T[climb], 1)[0]
    print(f"  hold: tension {T[hold].min():.6f}..{T[hold].max():.6f} N against {T_seat[hold].min():.6f} N "
          f"(worst {np.abs(err_hold).max():.2e}); the pull {ans['pull']} N")
    print(f"  climb: slope {slope:.6e} N/m against EA / L0 = {EA / L0:.6e} ({slope * L0 / EA - 1:+.2e}); worst "
          f"substep where the derived exceeds a tenth of the pull "
          f"{np.abs(T / T_seat - 1)[climb & (T_seat > 0.1 * ans['pull'])].max():.2e}")
    assert np.abs(err_hold).max() < 0.02
    assert abs(slope * L0 / EA - 1.0) < 0.02
    # Before the seat: the cord lifts the child's weight - on average over
    # the approach.  Not every substep: the child starts without a cable
    # force (step 5 is explicit, so its first predict has none), falls
    # g dt^2 = 0.1 um onto a cord laid at its weight and bounces on it at
    # omega dt 0.69; the stretch of 0.1 um is 0.5 W on this cord, and the
    # bounce rings down through the approach (known limitations).  Printed.
    pre = t < t[first]
    late = pre & (t > t[first] - 0.05)
    print(f"  before the seat: tension mean {T[pre].mean():.6f} N against (m + bead) g = {W:.6f} N "
          f"({T[pre].mean() / W - 1:+.2e}); range {T[pre].min():.6f}..{T[pre].max():.6f} N, over the last 50 ms "
          f"{T[late].min():.6f}..{T[late].max():.6f} N")
    assert abs(T[pre].mean() / W - 1.0) < 0.02

    # Load sharing: the land carries the cord's pull less the weight.
    N = r["lam"][hold] / dt ** 2
    N_exp = T[hold] - W
    print(f"  land's load {N.min():.6f}..{N.max():.6f} N against the cord's pull less the weight "
          f"{N_exp.min():.6f}..{N_exp.max():.6f} N (worst {np.abs(N / N_exp - 1).max():.2e})")
    assert np.abs(N / N_exp - 1.0).max() < 0.02
    # The bead holds the child: stuck on it, on its seat, knot_through silent.
    assert np.all(r["ct"] == C_STICK) and np.all(r["cb"] == i)
    bead_loc = np.array([quat_rotate_inv(q, b - X) + com for q, X, b in zip(r["Q"], r["X"], r["bead"])])
    seat_err = np.linalg.norm(bead_loc - ans["seat"], axis=1)
    print(f"  bead off its seat at most {seat_err.max() * 1e9:.2f} nm; events {[e.as_dict() for e in mon.events]}")
    assert seat_err.max() < sc.cables[0].diameter / 2
    assert not [e for e in mon.events if e.monitor == "knot_through"]
    # The coupling guard measures the derived omega dt.
    print(f"  coupling guard omega dt {r['wdt'].max():.4f} against the derived {ans['omega_dt']:.4f}")
    assert abs(r["wdt"].max() / ans["omega_dt"] - 1.0) < 0.02
    # At rest through the hold.
    still = np.ptp(r["X"][hold], axis=0).max()
    print(f"  over the hold the child moved {still * 1e9:.3f} nm")
    assert still < target



def test_3_5_telescope(tmp_path):
    """Rung 3.5: three nested tubes with hard stops only, pulled from the
    innermost - the dumb telescope (level3.telescope: mk2's A fixed, B and
    C free, each child's base collar 50 um inside its parent's relief and
    its tube 50 um inside the parent's mouth land; gravity ACROSS the axis,
    so each section rests on its parent's low side and friction - mu 0.1
    at every fit - holds or drags it; a 2 N load on C against the pull, a
    stand-in for a blade's LED and sheath; mk2's 0.36 mm Spectra-like cord
    from a prescribed-displacement end on C's axis into C's neck to a knot
    bead under its cap).  The end moves on ONE minimum-jerk curve by the
    two strokes plus the stretch to a 6 N pull, then holds.  Nothing in
    the scene says which section moves when, or where any land is.

    Why C seats first (the scene's reasoning, checked there): sliding, C
    drags B forward by mu m_C g; A holds B back by up to mu (m_B + m_C) g,
    since B carries C's weight onto A - (m_B + m_C) / m_C, ~2.5 x the
    drag with one mu.  So B
    stays put until C's collar is on B's land and the cord pulls B through
    it.

    Pass (the ladder's, every reference from the scene's parameters and
    meshes):
    - THE ORDER: C's collar reaches B's land (its face within the
      penetration target of the land's face) before B's reaches A's; and B
      does not move before C's collar reaches B's land - B's axial travel
      until then under the penetration target, 1 um.  Why that tolerance:
      a B that friction failed to hold would travel with C, millimetres;
      a held B moves only by what a stuck contact gives (rung 2.6: tens of
      nanometres of pitch on its contact face), and 1 um is the scale the
      solver claims positions to (the resolution target).  C's travel when
      it gets there is its stroke within one particle spacing.
    - THEN TOGETHER: from C's arrival on, C's face never stands off B's
      land by more than a particle spacing (B is kicked ahead by the
      arrival - the collision is inelastic, the cord then accelerates the
      pair past the end's speed and the load pulls C back while B coasts
      on A's friction; printed - and C catches it up), and when B's collar
      reaches A's land, C is on B's.
    - THE FINAL LENGTHS: at the end B's travel is its stroke (A's land face
      less B's collar face, from the meshes and the start poses) and C's
      travel relative to B is its stroke, each within one particle spacing
      - and, sharper, each face within the penetration target of its land
      (seated: neither short of it nor in it).
    Also checked: no contact deeper than the penetration target at the end
    of any substep (the `penetration` measure); before C arrives the cord
    carries the load plus C's friction on average (C pulled, not thrown);
    and printed, how the stops share the pull at the end: the cord's
    tension against EA (l / L0 - 1) for the seated bead, and each land's
    load (the contact impulses / dt^2) against the cord's pull less the
    load (both lands carry it: C presses B's land, B presses A's)."""
    from involve.monitors import Monitors
    from involve.scene import piecewise
    from involve.solver import quat_rotate
    import time
    sc, ans = level3.telescope(str(tmp_path))
    target = sc.solver.penetration_target
    spacing = ans["spacing"]
    dt = sc.solver.substep
    sol = Solver(sc)
    mon = Monitors(sol)
    ia, ib, ic = sol.body_index["A"], sol.body_index["B"], sol.body_index["C"]
    nb = sol.nb
    com_b, com_c = sol.body_com[ib], sol.body_com[ic]
    print(f"m_B {ans['m_b'] * 1e3:.4f} g, m_C {ans['m_c'] * 1e3:.4f} g, {sol.ns} samples, {sol.n} particles; strokes "
          f"B {ans['stroke_b'] * 1e3:.4f} mm, C {ans['stroke_c'] * 1e3:.4f} mm; A holds B at {ans['hold_ratio']:.3f} x "
          f"C's drag; C arrives at {ans['arrive_c'] * 1e3:.1f} mm/s, B at {ans['arrive_b'] * 1e3:.2f} mm/s; the ring "
          f"{ans['ring']:.3f} N under the {ans['load']} N load")
    X0 = sol.X.numpy().copy()
    rec = {key: [] for key in ("t", "gcb", "gba", "zb", "zc", "T", "depth", "lcb", "lba")}
    t_start = time.time()
    for s in range(int(round(sc.scenario.duration / dt))):
        sol.substep()
        X, Q = sol.X.numpy(), sol.Q.numpy()
        fc = X[ic] + quat_rotate(Q[ic], np.array([0.0, 0.0, ans["face_c"]]) - com_c)
        lb = X[ib] + quat_rotate(Q[ib], np.array([0.0, 0.0, ans["land_b"]]) - com_b)
        fb = X[ib] + quat_rotate(Q[ib], np.array([0.0, 0.0, ans["face_b"]]) - com_b)
        pl = sol.p_lam.numpy()
        rec["t"].append(sol.time)
        rec["gcb"].append(lb[2] - fc[2])
        rec["gba"].append(ans["land_a"] - fb[2])
        rec["zb"].append(X[ib][2] - X0[ib][2])
        rec["zc"].append(X[ic][2] - X0[ic][2])
        rec["T"].append(float(sol.tension.numpy()[sol.n - 2]))
        rec["depth"].append(float(sol.c_depth_end.numpy()[:sol.ns].max()))
        rec["lcb"].append(float(pl[ic * nb + ib] + pl[ib * nb + ic]))
        rec["lba"].append(float(pl[ib * nb + ia]))
        if s % 10 == 9:
            mon.check(sol.state())
    r = {key: np.array(v) for key, v in rec.items()}
    t, gcb, gba, zb, zc, T = r["t"], r["gcb"], r["gba"], r["zb"], r["zc"], r["T"]
    print(f"  {time.time() - t_start:.1f} s for {len(t)} substeps")
    assert np.all(np.isfinite(T))

    # The order.
    seated_c = np.flatnonzero(gcb < target)
    seated_b = np.flatnonzero(gba < target)
    assert len(seated_c), "C never reached B's land"
    assert len(seated_b), "B never reached A's land"
    kc, kb = seated_c[0], seated_b[0]
    print(f"  C reaches B's land at t = {t[kc]:.4f} s, having travelled {zc[kc] * 1e3:.6f} mm (stroke "
          f"{ans['stroke_c'] * 1e3:.6f}); B then {zb[kc] * 1e9:+.2f} nm (most before {np.abs(zb[:kc]).max() * 1e9:.2f} nm)")
    print(f"  B reaches A's land at t = {t[kb]:.4f} s; C's face then {gcb[kb] * 1e9:+.2f} nm off B's land")
    assert kc < kb
    assert np.abs(zb[:kc]).max() < target
    assert abs(zc[kc] - ans["stroke_c"]) < spacing
    # Then together.
    back = gcb[kc:].max()
    kback = kc + int(np.argmax(gcb[kc:]))
    print(f"  after C's arrival its face stood off B's land by at most {back * 1e6:.3f} um (t = {t[kback]:.4f} s)")
    assert back < spacing
    assert abs(gcb[kb]) < spacing
    # The final lengths.
    print(f"  final: B travelled {zb[-1] * 1e3:.6f} mm (stroke {ans['stroke_b'] * 1e3:.6f}), C relative to B "
          f"{(zc[-1] - zb[-1]) * 1e3:.6f} mm (stroke {ans['stroke_c'] * 1e3:.6f}); faces off their lands "
          f"C {gcb[-1] * 1e9:+.2f} nm, B {gba[-1] * 1e9:+.2f} nm")
    assert abs(zb[-1] - ans["stroke_b"]) < spacing
    assert abs((zc[-1] - zb[-1]) - ans["stroke_c"]) < spacing
    assert abs(gcb[-1]) < target and abs(gba[-1]) < target
    # Penetration.
    print(f"  deepest contact at a substep's end {r['depth'].max() * 1e9:.2f} nm (t = {t[np.argmax(r['depth'])]:.4f})")
    assert r["depth"].max() < target
    # Before C's arrival the cord carries the load and C's friction (mean).
    f_c = ans["mu"] * ans["m_c"] * level3.G
    moving = (t > ans["settle"]) & (np.arange(len(t)) < kc)
    print(f"  before C's arrival: tension mean {T[moving].mean():.6f} N against load + mu m_C g = "
          f"{ans['load'] + f_c:.6f} N; range {T[moving].min():.6f}..{T[moving].max():.6f}")
    assert abs(T[moving].mean() / (ans["load"] + f_c) - 1.0) < 0.02
    # How the stops share the pull at the end (printed).
    top = np.array([ans["top0"][2] + piecewise(ans["table"], tt)[2] for tt in t])
    T_seat = ans["EA"] * ((top - ans["bead_seated_z"]) / ans["L0"] - 1.0)
    hold = t > ans["settle"] + ans["move"]
    print(f"  hold: tension {T[hold].min():.5f}..{T[hold].max():.5f} N against the seated {T_seat[hold].min():.5f} N; "
          f"B's land {r['lcb'][hold].min() / dt ** 2:.4f}..{r['lcb'][hold].max() / dt ** 2:.4f} N, A's land "
          f"{r['lba'][hold].min() / dt ** 2:.4f}..{r['lba'][hold].max() / dt ** 2:.4f} N, against T - load "
          f"{(T[hold] - ans['load']).mean():.4f} N")
    print(f"  events {[e.as_dict() for e in mon.events]}")
    assert not [e for e in mon.events if e.monitor == "knot_through"]


def run_jam(sc, folder, ans):
    """Run rung 3.6's scene substep by substep with the monitors checked
    every 10 substeps (1 ms; the body_jam window holds 10 checks),
    recording the inner tube's com and speed, every substep's deepest
    body-body contact at its end, the cord's tension at the moved end (the
    drive's force) and the cord's fastest particle."""
    from involve.monitors import Monitors
    sc.save(str(folder / "jam_tube.json"))
    sol = Solver(sc)
    mon = Monitors(sol)
    i = sol.body_index["inner"]
    rec = {k: [] for k in ("t", "X", "speed", "depth", "T", "vcord")}
    for s in range(int(round(sc.scenario.duration / sc.solver.substep))):
        sol.substep()
        rec["t"].append(sol.time)
        rec["X"].append(sol.X.numpy()[i].copy())
        rec["speed"].append(float(np.linalg.norm(sol.V.numpy()[i])))
        rec["depth"].append(float(sol.c_depth_end.numpy()[:sol.ns].max()))
        rec["T"].append(float(sol.tension.numpy()[0]))
        rec["vcord"].append(float(np.linalg.norm(sol.v.numpy()[:sol.n], axis=1).max()))
        if s % 10 == 9:
            mon.check(sol.state())
    return sol, mon, {key: np.array(v) for key, v in rec.items()}


@pytest.mark.parametrize("case", ["fit", "sub_target", "interference"])
def test_3_6_jam(tmp_path, case):
    """Rung 3.6 (negative): rung 3.2's pair with the clearance set below
    the resolution target, the inner tube pulled along the axis by a cord
    whose end is a prescribed drive, the stroke's expected motion declared
    in scenario.expect (level3.jam_tube).  The ladder: body_jam fires;
    nothing explodes.

    The ladder's premise, checked and found physically wrong for a
    POSITIVE clearance: 'below the resolution target' was read as 'too
    tight for the solver to resolve, so it jams'.  A rigid tube with any
    positive radial clearance in a straight bore slides - nothing about a
    fit of 0.5 um stops it - and Involve resolves it: its contact depth is
    good to nanometres (rung 3.2: rests within 0.56 nm of the meshes'
    exact offset), two orders under the 1 um target.  Measured here: at c
    = target / 2 the tube rests 503.0 nm below the bore's axis (c + 3 nm),
    its deepest contact at any substep's end 12.9 nm, and it slides its
    200 um stroke behind the cord to the nanometre, following every window
    at 0.997 of the drive.  Asserting a
    jam there would assert a solver error.  So the property - a fit
    tighter than the solver's resolution is REPORTED as a jam, not passed
    silently or blown up - is checked where it is physically true: the
    clearance taken below zero by half the target, an INTERFERENCE of
    0.5 um.  A rigid tube larger than its bore cannot slide (a press fit),
    and since every contact is then within the target, the `penetration`
    measure cannot see it: body_jam is the only thing that reports it.
    Three cases, each from the penetration target:

    - "fit": rung 3.2's 50 um clearance (the correct scene) - body_jam
      SILENT (the rung's 'the monitor stays silent in the correct 3.2
      scene': rung 3.2 itself has no drive for it to judge);
    - "sub_target": c = + target / 2 - slides, body_jam silent (the
      premise above);
    - "interference": c = - target / 2 - body_jam FIRES.

    Pass, every case (nothing explodes): the run completes its duration;
    every position finite; the tube's speed never over 1.5 x the drive's
    peak speed (derived from the profile); no contact deeper than the
    target at any substep's end; the cord's tension never over the most a
    held tube can put in it, load + EA D / L0 (+2 %); knot_through silent.
    Sliding ("fit", "sub_target"): body_jam silent, and the tube makes the
    expected travel within the expectation's tol (the stroke happened).
    Jammed: body_jam fires once, on the tube and the cord, after the drive
    starts and before it stops, with the tube's advance under the tol and
    the drive's tension over the load (the drive pulling, the body not
    following); and summary.md (monitors.write_summary) names it."""
    from involve.monitors import write_summary
    from involve.scene import SolverSettings
    target = SolverSettings().penetration_target
    clearance = {"fit": 0.05e-3, "sub_target": 0.5 * target, "interference": -0.5 * target}[case]
    sc, ans = level3.jam_tube(str(tmp_path), clearance=clearance)
    assert sc.solver.penetration_target == target
    sol, mon, r = run_jam(sc, tmp_path, ans)
    t, X = r["t"], r["X"]
    prog = X[:, 2] - (ans["pos"][2] + ans["com"][2])        # the com along the axis from its start
    ev = [e.as_dict() for e in mon.events]
    jams = [e for e in mon.events if e.monitor == "body_jam"]
    print(f"{case}: c {clearance * 1e6:+.3f} um, m {ans['mass'] * 1e3:.4f} g, {sol.ns} samples, {sol.n} particles; "
          f"drive D {ans['D'] * 1e3:.6f} mm over {ans['move']} s (peak {ans['peak'] * 1e3:.2f} mm/s)")
    print(f"  travel {prog[-1] * 1e6:.3f} um (stroke {ans['stroke'] * 1e6:.1f} um, tol {ans['tol'] * 1e6:.1f} um); "
          f"rest across the axis y {X[r['t'] <= ans['settle'], 1][-1] * 1e9:+.2f} nm (-c {-max(clearance, 0) * 1e9:+.2f}); "
          f"cord fastest particle {r['vcord'].max() * 1e3:.3f} mm/s")
    print(f"  deepest contact at a substep's end {r['depth'].max() * 1e9:.2f} nm (target {target * 1e9:.0f} nm); "
          f"cord at the drive {r['T'].min():.4f}..{r['T'].max():.4f} N (bound {ans['T_bound']:.4f} N)")
    print(f"  body_jam least follow ratio judged {mon.jam_worst[0]:.4f} (fires under {ans['follow']}); events {ev}")
    # Nothing explodes.
    assert abs(t[-1] - sc.scenario.duration) < 0.5 * sc.solver.substep
    assert np.all(np.isfinite(X)) and np.all(np.isfinite(sol.x.numpy()))
    # The speed bound from the settle's end, when the drive can move; in
    # the settle the explicit coupling's first substep (known limitations:
    # the tube has no cord force yet) lets the load throw it at up to
    # load dt / m, which the settle's damping takes out - bounded by that.
    drive = t > ans["settle"]
    throw = ans["load"] / ans["mass"] * sc.solver.substep
    print(f"  settle: max speed {r['speed'][~drive].max() * 1e3:.4f} mm/s (load dt / m {throw * 1e3:.4f} mm/s); "
          f"after it {r['speed'][drive].max() * 1e3:.4f} mm/s")
    assert r["speed"][~drive].max() < 1.02 * throw
    assert r["speed"][drive].max() < 1.5 * ans["peak"], r["speed"][drive].max()
    assert r["depth"].max() < target, r["depth"].max()
    assert r["T"].max() < 1.02 * ans["T_bound"], r["T"].max()
    assert not [e for e in mon.events if e.monitor == "knot_through"]
    summary = tmp_path / "summary.md"
    write_summary(mon.events, summary, title=f"rung 3.6 {case}")
    text = summary.read_text()
    if clearance > 0:
        assert not jams, ev
        assert abs(prog[-1] - ans["stroke"]) < ans["tol"], prog[-1]
        assert "body_jam" not in text
    else:
        assert len(jams) == 1, ev
        e = jams[0]
        assert e.body == "inner" and e.cable == "cord"
        assert ans["settle"] < e.t < ans["settle"] + ans["move"]
        assert abs(e.detail["body_advance"]) < ans["tol"] and e.detail["expected"] > ans["tol"]
        assert e.detail["drive_tension"] > ans["load"]
        print(f"  jam at t = {e.t:.4f} s: {e.detail}")
        assert "## body_jam" in text and "inner" in text
