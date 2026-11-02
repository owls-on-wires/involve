"""Level 0: the integrator and the primitives (INVOLVE-GOAL.md, test ladder)."""

import math

import numpy as np
import pytest

import level0
from involve.solver import Solver


def frames(sc, rate=100.0, hook=None):
    """Run the scene, returning its states at `rate` Hz."""
    sol = Solver(sc)
    out = [sol.state()]
    n = int(round(sc.scenario.duration * rate))
    for _ in range(n):
        sol.advance(1.0 / rate)
        out.append(sol.state())
        if hook:
            hook(sol)
    return sol, out


def test_0_1_catenary():
    sc, ans = level0.catenary()
    sol, fr = frames(sc, rate=20)
    x = fr[-1]["x"]
    # the shape: every particle on the catenary within 1 % of the sag
    err = np.abs(x[:, 2] - np.array([ans["shape"](p) for p in x[:, 0]]))
    assert err.max() < 0.01 * ans["sag"], (err.max(), ans["sag"])
    # the horizontal tension: the lowest segment carries H, within 1 %
    k = int(np.argmin(x[:, 2]))
    H = fr[-1]["tension"][k]
    assert abs(H - ans["H"]) < 0.01 * ans["H"], (H, ans["H"])
    # and it settled (the last two frames agree)
    assert np.abs(fr[-1]["x"] - fr[-2]["x"]).max() < 1e-5


def test_0_2_pendulum():
    sc, ans = level0.pendulum()
    sol, fr = frames(sc, rate=200)
    t = np.array([f["t"] for f in fr])
    xs = np.array([f["x"][-1, 0] for f in fr])            # the bob's x
    # zero crossings, upward: one per period
    up = np.where((xs[:-1] < 0) & (xs[1:] >= 0))[0]
    tc = t[up] + (0 - xs[up]) / (xs[up + 1] - xs[up]) * (t[up + 1] - t[up])
    periods = np.diff(tc)
    T = periods.mean()
    assert abs(T - ans["period"]) < 0.005 * ans["period"], (T, ans["period"])
    # amplitude: the last swing's peak against the first, decay under 1 %
    peaks = [xs[a:b].max() for a, b in zip(up[:-1], up[1:])]
    assert peaks[-1] > 0.99 * peaks[0], (peaks[0], peaks[-1])


def test_0_3_tumble():
    sc, ans = level0.tumble()
    sol = Solver(sc)
    I = ans["I"]
    sol.W.assign(ans["w0"].reshape(1, 3))
    L0 = I @ ans["w0"]
    E0 = 0.5 * ans["w0"] @ I @ ans["w0"]
    flipped = False
    Ls, Es = [], []
    for _ in range(100):
        sol.advance(sc.scenario.duration / 100)
        st = sol.state()
        q = st["Q"][0]
        from involve.solver import quat_rotate_inv, quat_rotate
        wb = quat_rotate_inv(q, st["W"][0])
        Lw = quat_rotate(q, I @ wb)
        Ls.append(np.linalg.norm(Lw))
        Es.append(0.5 * wb @ I @ wb)
        if wb[1] < 0:
            flipped = True
    assert flipped, "no Dzhanibekov flip: the gyroscopic term is missing"
    assert abs(max(Ls) - np.linalg.norm(L0)) < 1e-3 * np.linalg.norm(L0)
    assert abs(min(Ls) - np.linalg.norm(L0)) < 1e-3 * np.linalg.norm(L0)
    assert abs(max(Es) - E0) < 1e-3 * E0 and abs(min(Es) - E0) < 1e-3 * E0, (min(Es), max(Es), E0)
    # the direction of L in the world is fixed too
    Lw_dir = quat_rotate(st["Q"][0], I @ wb) / Ls[-1]
    assert np.dot(Lw_dir, L0 / np.linalg.norm(L0)) > 1 - 1e-3


@pytest.mark.parametrize("theta,expect_slide", [(16.37, False), (17.03, True)])
def test_0_4_incline_threshold(tmp_path, theta, expect_slide):
    sc, ans = level0.incline(theta, mu=0.3)
    level0.write_incline_meshes(tmp_path)
    sc.save(tmp_path / "incline.json")
    sol, fr = frames(sc, rate=50)
    dx = fr[-1]["X"][0 if sc.bodies[0].name == "block" else 1][0] - fr[0]["X"][1][0]
    assert ans["slides"] == expect_slide
    if expect_slide:
        assert dx > 1e-3, dx
    else:
        assert abs(dx) < 1e-4, dx


def test_0_4_incline_acceleration(tmp_path):
    sc, ans = level0.incline(30.0, mu=0.3, duration=0.5)
    level0.write_incline_meshes(tmp_path)
    sc.save(tmp_path / "incline.json")
    sol, fr = frames(sc, rate=100)
    t = np.array([f["t"] for f in fr])
    x = np.array([f["X"][1][0] for f in fr])
    # fit x = x0 + a t^2 / 2 over the second half (after contact settles)
    m = t > 0.1
    a = np.polyfit(t[m], x[m], 2)[0] * 2
    assert abs(a - ans["a"]) < 0.02 * ans["a"], (a, ans["a"])


def test_0_5_stiffness():
    sc, ans = level0.hanging_mass()
    sol = Solver(sc)
    sol.advance(10 * sc.solver.substep)
    st = sol.state()
    # The load is felt along the whole cord at once (an explicit scheme would
    # need one substep per particle, 3333 here): top and bottom segments
    # agree to within the cord's own weight.
    T = st["tension"][:-1]
    assert T[-1] > 0.0
    assert abs(T[0] - T[-1]) < ans["cord_weight"] + 1e-3 * T[-1], (T[0], T[-1])
    sol.advance(sc.scenario.duration)
    st = sol.state()
    ext = -(st["x"][-1, 2] - st["x"][0, 2]) - ans["length"]
    strain = ext / ans["length"]
    assert abs(strain - ans["strain"]) < 0.01 * ans["strain"], (strain, ans["strain"])
    assert np.all(np.isfinite(st["x"]))
    assert abs(st["tension"][:-1].max() - ans["F"]) < 0.01 * ans["F"] + 1e-3
