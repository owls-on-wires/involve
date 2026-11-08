"""Level T: the tendon mode (involve/tendon.py; INVOLVE-GOAL.md "Tendon
mode", level T).

Rung T.1 - the tendon mode's calibrations, analytic, CPU only.  Every
expected value is derived here from the scene the test builds (its
masses, geometry, stiffness, the friction table), never typed; every
tolerance is a named constant with its reason.

    test_T_1_hang       the static stretch m g L / EA, gravity three ways
    test_T_1_capstan    a cord over a fixed cylinder: holds below
                        e^(mu theta), slips above it with the ratio at
                        e^(mu theta) and the masses' acceleration the
                        capstan Atwood's; theta from the geometry
    test_T_1_tackle     a 2:1 tackle: rate 2; force ratio 2 frictionless,
                        1 + e^(-mu theta) with friction
    test_T_1_drum       payout = turns x sqrt((2 pi r)^2 + p^2); the drive
                        torque the tension's moment about the axis
    test_T_1_stop       a slide falls onto its face pair: settles at the
                        face, the stop carrying the load
    test_T_1_work       energy in = friction + kinetic + elastic
    test_T_1_step       every answer above at half and double the step
    test_T_1_route_events   each route monitor fires on its fault
    test_T_1_format     scene format 3: the tendons section round-trips; a
                        scene without it is written as version 2
"""

import json
import math
import os

import numpy as np
import pytest

import levelT
from involve import measure
from involve.scene import Scene, SceneError
from involve.tendon import NEWTON_TOL, TendonSolver, load_tendon

OUT = levelT.OUT

# -- tolerances (each with its reason) ------------------------------------------------------------
STATIC_STRETCHES = 10.0  # a static answer within 10 Newton residuals' worth of stretch: "exact"
SLIP_RATIO_TOL = 1e-6    # the tension ratio across a slipping node: the bound itself, to the residual
ACC_TOL = 1e-3           # the capstan Atwood's acceleration (0.1 %, the ladder's analytic-case tolerance)
RATE_TOL = 1e-3          # 0.1 %: rung 1.1 / calibration 2's motion tolerance
FORCE_TOL = 1e-3         # 0.1 %: calibration 2's tension tolerance
PAYOUT_TOL = 1e-3        # 0.1 %: calibration 3's payout tolerance
WORK_TOL = 1e-3          # 0.1 % of the energy put in
STEP_TOL = 1e-3          # 0.1 %: an answer between half and double the step
STOP_SETTLE = 1e-9       # m: the stop's face to the step's resolution (NEWTON_TOL over the stop's scale)


def simulate(sc, step=None):
    """Run a scene in the solver, a tendon state every output frame:
    (solver, {field: [F, ...] arrays})."""
    sol = TendonSolver(sc, step=step)
    dt = 1.0 / sc.scenario.output_rate
    n = int(round(sc.scenario.duration / dt))
    fr = [sol.tstate()]
    for f in range(1, n + 1):
        sol.advance(f * dt)
        fr.append(sol.tstate())
    return sol, {k: np.array([x[k] for x in fr]) for k in fr[0]}


def dof(sol, name):
    return [b.name for b in sol.dofs].index(name)


def seg(sol, cable, j):
    return sol.seg_index(cable, j)


def tangent_turn(C, axis, R, P_in, P_out):
    """The turn (rad) a cord makes round the cylinder (centre C, unit axis,
    radius R) coming from P_in and leaving for P_out, turning positively
    about the axis: each point's tangent direction, then the angle from
    the arriving direction to the leaving one about the axis (in [0, 2 pi)).
    Written here from the construction, for the test's own theta."""
    a = np.asarray(axis, float)
    a = a / np.linalg.norm(a)

    def tangent(P, arriving):
        d = np.asarray(P, float) - np.asarray(C, float)
        d = d - a * (d @ a)
        rho = np.linalg.norm(d)
        for sgn in (1.0, -1.0):
            ang = sgn * math.acos(R / rho)
            # rotate d / rho by ang about a, scale to R: a candidate tangent point
            dh = d / rho
            T = R * (dh * math.cos(ang) + np.cross(a, dh) * math.sin(ang))
            u = (T - d) if arriving else (d - T)
            u = u / np.linalg.norm(u)
            if np.cross(a, T) @ u > 0:          # moving positively about the axis there
                return u
        raise AssertionError("no tangent")
    ui, uo = tangent(P_in, True), tangent(P_out, False)
    ang = math.atan2(np.cross(ui, uo) @ a, ui @ uo)
    return ang % (2 * math.pi)


# -- (1) hang ---------------------------------------------------------------------------------------
HANG_DIRS = {"down": (0, 0, -1), "sideways": (1, 0, 0), "oblique": (1, -2, 0.5)}


def hang_answer(sc, step=None):
    sol, fr = simulate(sc, step)
    return sol, fr, float(fr["q"][-1, dof(sol, "Load")])


@pytest.mark.parametrize("gname", list(HANG_DIRS))
def test_T_1_hang(gname):
    """A mass on a cord from a fixed end settles at the static stretch m g
    L / EA (L the laid length, from the scene's points), gravity along any
    direction: to the Newton residual's stretch."""
    sc = levelT.hang(HANG_DIRS[gname])
    load = sc.body("Load")
    cab = sc.tendons["cables"][0]
    L = float(np.linalg.norm(np.asarray(load.position) - np.asarray(cab["nodes"][0]["point"])))
    g = float(np.linalg.norm(sc.scenario.gravity))
    expect = load.mass * g * L / cab["EA"]
    sol, fr, q = hang_answer(sc)
    tol = STATIC_STRETCHES * NEWTON_TOL * L / cab["EA"]
    print(f"hang {gname}: stretch {q:.12e} m, expected {expect:.12e}, err {q - expect:.3e} (tol {tol:.1e})")
    assert abs(q - expect) <= tol
    assert abs(fr["tension"][-1, 0] - load.mass * g) <= STATIC_STRETCHES * NEWTON_TOL


# -- (2) capstan -----------------------------------------------------------------------------------
def capstan_theta(sc):
    """The wrap angle from the scene's geometry: the post's centre, axis and
    radius, the masses' cord ends, the extra turns."""
    nodes = sc.tendons["cables"][0]["nodes"]
    w = nodes[1]
    P1 = np.asarray(sc.body("M1").position) + np.asarray(nodes[0]["point"])
    P2 = np.asarray(sc.body("M2").position) + np.asarray(nodes[2]["point"])
    return tangent_turn(w["point"], w["axis"], w["radius"], P1, P2) + 2 * math.pi * w.get("turns", 0)


def capstan_expect(sc):
    """(theta, e^(mu theta), mass 1's acceleration while it slips).

    The acceleration is the capstan Atwood's for an EXTENSIBLE cord (the
    scene's EA): slipping, the strands carry T1 = e T2 at constant strains
    eps_i = T_i / EA, and the rest length w passing the post moves mass i
    at w (1 + eps_i) - the strand under more tension is longer per unit of
    rest length.  So m1 (1 + eps1) w' = m1 g - e T2 and m2 (1 + eps2) w' =
    T2 - m2 g_s, solved here by fixed point from the inextensible answer.
    (The inextensible a = (m1 g - e m2 g_s) / (m1 + e m2) is off by about
    (eps1 - eps2) / 2: 0.39 % at mu 0.3 over 540 deg, where T1 = 16.9 T2 -
    a property of the cord, not an error of the solver; first run of the
    test, 2026-11-08.)"""
    th = capstan_theta(sc)
    mu = sc.mu(levelT.CORD, sc.body("Post").material)
    e = math.exp(mu * th)
    m1, m2 = sc.body("M1").mass, sc.body("M2").mass
    EA = sc.tendons["cables"][0]["EA"]
    g = -sc.scenario.gravity[2]
    gs = g * float(np.dot(sc.body("M2").axis, [0, 0, -1]))      # gravity along M2's slide
    e1 = e2 = 0.0
    for _ in range(100):
        w = (m1 * g - e * m2 * gs) / (m1 * (1 + e1) + e * m2 * (1 + e2))
        T2 = m2 * (gs + (1 + e2) * w)
        e1, e2 = e * T2 / EA, T2 / EA
    return th, e, w * (1 + e1)


def capstan_answer(sc, step=None):
    sol, fr = simulate(sc, step)
    t = np.arange(len(fr["t"])) / sc.scenario.output_rate
    k = t >= 0.5 * sc.scenario.duration
    q1 = fr["q"][:, dof(sol, "M1")]
    acc = 2.0 * np.polyfit(t[k], q1[k], 2)[0]
    return sol, fr, acc


CAP_RUNS = [(c, mu) for c in ("120", "180", "540") for mu in (0.1, 0.3)]


@pytest.mark.parametrize("case,mu", CAP_RUNS, ids=[f"{c}-{m}" for c, m in CAP_RUNS])
def test_T_1_capstan(case, mu):
    """Masses either side of a fixed post at 1 % under the capstan's
    holding ratio e^(mu theta) (theta from the geometry: 120, 180 and 540
    deg) hold - the cord never slides at the post - and at 1 % over it
    slip: the tension ratio at e^(mu theta) and the masses' acceleration
    a = (m1 g - e m2 g_s) / (m1 + e m2)."""
    for factor in (0.99, 1.01):
        sc = levelT.capstan(case, mu, factor)
        th, e, a = capstan_expect(sc)
        sol, fr, acc = capstan_answer(sc)
        T1, T2 = fr["tension"][:, 0], fr["tension"][:, 1]
        slide = fr["slide"][:, 0]
        print(f"capstan {case} mu {mu} x{factor}: theta {math.degrees(th):.6f} deg (solver "
              f"{math.degrees(fr['theta'][-1, 1]):.6f}), e {e:.6f}, ratio end {T1[-1] / T2[-1]:.8f}, "
              f"slide {slide[-1]:.3e} m, acc {acc:.6f}" + (f" expected {a:.6f}" if factor > 1 else " (holds)"))
        assert abs(fr["theta"][-1, 1] - th) < 1e-9
        if factor < 1:
            assert np.abs(slide).max() < 1e-12
            assert np.all(T1 <= e * T2 * (1 + SLIP_RATIO_TOL))
        else:
            assert slide[-1] > 1e-3
            assert abs(T1[-1] / T2[-1] / e - 1) < SLIP_RATIO_TOL
            assert abs(acc / a - 1) < ACC_TOL


# -- (3) tackle ---------------------------------------------------------------------------------------
def tackle_window(sc, fr):
    t = np.arange(len(fr["t"])) / sc.scenario.output_rate
    return t >= levelT.TK_RAMP + 0.1


def tackle_answer(sc, step=None):
    sol, fr = simulate(sc, step)
    k = tackle_window(sc, fr)
    qb = fr["q"][k, dof(sol, "Block")]
    taken = fr["wound"][k, 0]
    rate = measure.least_squares_ratio(qb, taken)
    Tf, Td = fr["tension"][k, 0].mean(), fr["tension"][k, 1].mean()
    return sol, fr, rate, Tf, Td


@pytest.mark.parametrize("mu", [0.0, 0.2])
def test_T_1_tackle(mu):
    """A 2:1 tackle on a drum: the drum takes in twice the block's rise;
    the block's weight over the drum strand's tension is 2 frictionless
    and 1 + e^(-mu theta) with friction (theta from the strands'
    geometry), the strands' ratio e^(mu theta)."""
    sc = levelT.tackle(mu)
    nodes = sc.tendons["cables"][0]["nodes"]
    w = nodes[1]
    take = np.asarray(sc.body("Drum").position) + np.array([-nodes[2]["radius"], 0, 0])   # the drum's side, over
    th = tangent_turn(w["point"], w["axis"], w["radius"], nodes[0]["point"], take)
    e = math.exp(sc.mu(levelT.CORD, sc.body("Block").material) * th)
    W = sc.body("Block").mass * -sc.scenario.gravity[2]
    sol, fr, rate, Tf, Td = tackle_answer(sc)
    # rate 2 for an inextensible cord; this one's strands are at eps = T / EA, the drum's winding at the
    # strain it was laid at (the drum strand's): rest length w a second taken in moves the block
    # at w (1 + eps_f) / ... - exactly rate = 2 + (eps_d - eps_f) / (1 + eps_f) (as test_T_1_capstan)
    EA = sc.tendons["cables"][0]["EA"]
    ef, ed = W / (1 + e) / EA, W * e / (1 + e) / EA
    rate_x = 2 + (ed - ef) / (1 + ef)
    print(f"tackle mu {mu}: theta {math.degrees(th):.6f} deg, rate {rate:.7f} expected {rate_x:.7f}, "
          f"W / T_drum {W / Td:.7f} expected {1 + 1 / e:.7f}, T_drum / T_fixed {Td / Tf:.7f} expected {e:.7f}")
    assert abs(rate / rate_x - 1) < RATE_TOL
    assert abs((W / Td) / (1 + 1 / e) - 1) < FORCE_TOL
    assert abs((Td / Tf) / e - 1) < FORCE_TOL


# -- (4) drum -----------------------------------------------------------------------------------------
def drum_answer(sc, step=None):
    """(solver, frames, payout (rest length off the drum, from the mass's
    place and the groove's walk), the torque window's drive torque and
    the tension's moment)."""
    sol, fr = simulate(sc, step)
    cab = sc.tendons["cables"][0]
    dn = cab["nodes"][0]
    a = np.asarray(dn["axis"], float)
    c = dn["pitch"] / (2 * math.pi)
    r = dn["radius"]
    mass = sc.body("Mass")
    phi = fr["q"][:, dof(sol, "Drum")]
    # the take-off: where the mass's vertical line touches the drum's circle, walked along the axis
    # by the groove as the drum pays out (the wound helix's axial place falls by c per radian)
    X0 = np.asarray(sc.body("Drum").position) + r * np.asarray(dn["ref"]) + a * (dn["z"] + c * dn["wound"])
    Xt = X0[None, :] - np.outer(c * phi, a)
    P = np.asarray(mass.position)[None, :] + np.outer(fr["q"][:, dof(sol, "Mass")], mass.axis)
    span = P - Xt
    ell = np.linalg.norm(span, axis=1)
    T = fr["tension"][:, 0]
    L0 = ell / (1 + T / cab["EA"])
    payout = L0[-1] - L0[0]
    t = np.arange(len(fr["t"])) / sc.scenario.output_rate
    k = (t > levelT.DR_RAMP + 0.05) & (t < sc.scenario.duration - levelT.DR_SETTLE - levelT.DR_RAMP - 0.02)
    u = span[k] / ell[k, None]
    # the tension's moment about the drum's axis: (X_t - C) x T u, along the axis
    lever = Xt[k] - np.asarray(sc.body("Drum").position)
    moment = np.einsum("ij,j->i", np.cross(lever, T[k, None] * u), a)
    return sol, fr, payout, fr["drive"][k, dof(sol, "Drum")], moment


@pytest.mark.parametrize("pitch", [0.0, 1.2e-3])
def test_T_1_drum(pitch):
    """A drum paying out n turns of a helix of pitch p: the cord off it is
    n sqrt((2 pi r)^2 + p^2) (at the strain it was wound at), read from
    the mass's place and the groove's walk; the drive's torque is the
    tension's moment about the axis (T r cos(fleet))."""
    sc = levelT.drum(pitch)
    cab = sc.tendons["cables"][0]
    dn = cab["nodes"][0]
    tab = np.asarray(sc.drives[0].angle)
    n = (tab[-1, 1] - tab[0, 1]) / (2 * math.pi)
    expect = n * math.hypot(2 * math.pi * dn["radius"], dn["pitch"]) / (1 + cab["pretension"] / cab["EA"])
    sol, fr, payout, tau, moment = drum_answer(sc)
    print(f"drum pitch {pitch}: payout {payout:.9f} m, expected {expect:.9f} ({payout / expect - 1:.2e}); "
          f"torque {tau.mean():.9f} N m, moment {moment.mean():.9f} ({np.abs(tau / -moment - 1).max():.2e})")
    assert abs(payout / expect - 1) < PAYOUT_TOL
    # the drive holds the cord: its torque is minus the moment the tension makes
    assert np.abs(tau / -moment - 1).max() < FORCE_TOL


# -- (5) stop -------------------------------------------------------------------------------------------
def stop_gap0(sc):
    """The gap between the stop's faces at t = 0, from the faces' geometry:
    face a's normal dotted with face b's point less face a's (world)."""
    st = sc.scenario.stops[0]
    fa = next(g for g in sc.body(st["body_a"]).guides if g["name"] == st["face_a"])
    fb = next(g for g in sc.body(st["body_b"]).guides if g["name"] == st["face_b"])
    pa = np.asarray(sc.body(st["body_a"]).position) + np.asarray(fa["point"])
    pb = np.asarray(sc.body(st["body_b"]).position) + np.asarray(fb["point"])
    return float(np.dot(fa["normal"], pb - pa))


def stop_answer(sc, step=None, out=None):
    if out is not None:
        from involve.run import run
        res = run(sc, out)
        meta, fr = load_tendon(res["tendon"])
        return res, fr, float(fr["q"][-1, meta["dofs"].index("B")])
    sol, fr = simulate(sc, step)
    return sol, fr, float(fr["q"][-1, dof(sol, "B")])


def test_T_1_stop():
    """B falls onto its stop (two face guides, the gap computed from them)
    pushed by gravity and a load: it settles at the face to the step's
    resolution, the stop carrying m g + F, the cord slack; run through
    run.run (the tendon mode's dispatch, guides_on_mesh at the start)."""
    sc = levelT.stop()
    g0 = stop_gap0(sc)
    B = sc.body("B")
    F = -sc.scenario.loads[0]["force"][0][3]
    load = B.mass * -sc.scenario.gravity[2] + F
    res, fr, q = stop_answer(sc, out=os.path.join(OUT, "stop", "run"))
    print(f"stop: gap {g0:.9f} m, travel {q:.12f} m, err {q + g0:.3e}; force {fr['stop_force'][-1, 0]:.9f} "
          f"expected {load:.9f}; events {[e.monitor for e in res['events']]}")
    assert abs(q + g0) < STOP_SETTLE
    assert abs(fr["stop_gap"][-1, 0]) < STOP_SETTLE
    assert abs(fr["stop_force"][-1, 0] / load - 1) < FORCE_TOL
    assert fr["tension"][-1, 0] == 0.0
    assert not [e for e in res["events"] if e.monitor.startswith(("route_", "joint_past"))]


# -- (6) work -------------------------------------------------------------------------------------------
def work_answer(sc, step=None, out=None):
    if out is not None:
        from involve.run import run
        res = run(sc, out)
        meta, fr = load_tendon(res["tendon"])
        E = dict(zip(meta["energy"], fr["energy"][-1]))
        return res, fr, E
    sol, fr = simulate(sc, step)
    return sol, fr, sol.energy()


def test_T_1_work():
    """A block pulled along a rail through a fairlead by a drum: the work
    the drive puts in equals the friction dissipated (at the fairlead, on
    the rail, in the cord's damping) plus the block's kinetic energy and
    the cord's elastic energy, within 0.1 %; the fairlead's friction is
    the capstan's (T_drum = e^(mu theta) T_block while sliding) and the
    rail's mu m g."""
    sc = levelT.work()
    folder = os.path.join(OUT, "work")
    sc.save(os.path.join(folder, "scene.json"))
    res, fr, E = work_answer(Scene.load(os.path.join(folder, "scene.json")), out=os.path.join(folder, "run"))
    diss = E["node"] + E["damp"] + E["slide"]
    out_ = diss + E["kinetic"] + E["elastic"] - E["start"]
    print("work: " + ", ".join(f"{k} {v:.9g}" for k, v in E.items()) + f"; out {out_:.9g}, "
          f"balance {E['balance'] / E['in']:.2e} of the input")
    assert E["in"] > 0 and E["node"] > 0 and E["slide"] > 0
    assert abs(E["in"] - out_) <= WORK_TOL * E["in"]
    # while it slides at steady speed: the fairlead's ratio and the rail's friction
    t = np.arange(len(fr["t"])) / sc.scenario.output_rate
    k = (t > levelT.WK_RAMP + 0.1) & (t < sc.scenario.duration - levelT.WK_RAMP - 0.05)
    mu_v = sc.mu(levelT.CORD, "fairlead")
    e = math.exp(mu_v * math.pi / 2)            # the cord turns 90 deg at the via (block, via, drum side)
    Tb, Td = fr["tension"][k, 0], fr["tension"][k, 1]
    assert np.abs(Td / Tb / e - 1).max() < SLIP_RATIO_TOL
    fN = sc.mu("slider", "rail") * sc.body("Block").mass * -sc.scenario.gravity[2]
    assert np.abs(np.abs(fr["friction"][k, 0]) / fN - 1).max() < FORCE_TOL
    assert not [e for e in res["events"] if e.monitor.startswith(("route_", "joint_past", "cable_over"))]


# -- (7) the step ----------------------------------------------------------------------------------------
def _answers(case, step):
    """Each case's answers at `step` (a tuple of numbers)."""
    if case == "hang":
        return (hang_answer(levelT.hang(HANG_DIRS["oblique"]), step)[2],)
    if case == "capstan":
        sc = levelT.capstan("180", 0.3, 1.01)
        sol, fr, acc = capstan_answer(sc, step)
        return (acc, fr["tension"][-1, 0])
    if case == "tackle":
        sol, fr, rate, Tf, Td = tackle_answer(levelT.tackle(0.2), step)
        return (rate, Td, Tf)
    if case == "drum":
        sol, fr, payout, tau, moment = drum_answer(levelT.drum(1.2e-3), step)
        return (payout, tau.mean())
    if case == "stop":
        sol, fr, q = stop_answer(levelT.stop(), step)
        return (q, fr["stop_force"][-1, 0])
    if case == "work":
        sol, fr, E = work_answer(levelT.work(), step)
        return (E["in"], E["node"], E["slide"])
    raise KeyError(case)


@pytest.mark.parametrize("case", ["hang", "capstan", "tackle", "drum", "stop", "work"])
def test_T_1_step(case):
    """Every calibration's answers at half and at double the step within
    0.1 % of the step's own: the step is set by accuracy, and these
    answers do not depend on it."""
    base = _answers(case, levelT.STEP)
    for f in (0.5, 2.0):
        other = _answers(case, levelT.STEP * f)
        rel = [abs(o / b - 1) for o, b in zip(other, base)]
        print(f"step x{f} {case}: {base} -> {other}, worst {max(rel):.2e}")
        assert max(rel) < STEP_TOL


# -- route monitors and the format ----------------------------------------------------------------------------
def test_T_1_route_events():
    """Each of the tendon mode's route monitors fires on the fault built
    for it (levelT.route_faults): route_through_body on the cord through
    the wall, route_unwrap on the post's wrap, route_fold on the via,
    cable_overload on the weak cord, joint_past_stop on B started past its
    stop - and on nothing else."""
    from involve.run import run
    sc = levelT.route_faults()
    res = run(sc, os.path.join(OUT, "faults", "run"))
    got = {(e.monitor, e.cable or e.body) for e in res["events"]}
    print(sorted(got))
    want = {("route_through_body", "through"), ("route_unwrap", "unwrap"), ("route_fold", "fold"),
            ("cable_overload", "strong"), ("joint_past_stop", "B")}
    assert got == want
    th = next(e for e in res["events"] if e.monitor == "route_through_body")
    assert th.body == "Wall" and th.t == 0.0 and th.detail["depth"] > 0.009


def test_T_1_format():
    """Format version 3: a scene with tendons is written as version 3 and
    loads back the same; a scene without them is written as version 2
    (unchanged); a route with an unknown node type, a via at an end, or a
    tendon scene not in mode 'tendon' is refused at load."""
    folder = os.path.join(OUT, "format")
    sc = levelT.tackle(0.2)
    p = sc.save(os.path.join(folder, "tackle.json"))
    d = json.load(open(p))
    assert d["involve_scene"] == 3 and d["tendons"] == json.loads(json.dumps(sc.tendons))
    s2 = Scene.load(p)
    s2.save(os.path.join(folder, "again.json"))
    assert json.load(open(os.path.join(folder, "again.json"))) == d
    plain = Scene()
    plain.add_body(name="A", kind="fixed")
    d0 = json.load(open(plain.save(os.path.join(folder, "plain.json"))))
    assert d0["involve_scene"] == 2 and "tendons" not in d0
    for bad in (lambda d: d["tendons"]["cables"][0]["nodes"][1].update(type="knot"),
                lambda d: d["tendons"]["cables"][0]["nodes"][0].update(type="via"),
                lambda d: d["solver"].update(mode="dynamic")):
        dd = json.loads(json.dumps(d))
        bad(dd)
        q = os.path.join(folder, "bad.json")
        json.dump(dd, open(q, "w"))
        with pytest.raises(SceneError):
            Scene.load(q)
