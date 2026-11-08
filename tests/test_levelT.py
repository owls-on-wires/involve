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

Rung T.2 - r4 in the tendon mode, written by mk2's exporter (levelT.
r4_stroke: export(tendons=True), the drum's angle turned through the
stroke as rung 4.4 turns it; one run shared by the tests, r4_run):

    test_T_2_cascade    B, C, D in step within 1 mm at every frame; the
                        final travels L.travel less the routes' take-up
                        and the cords' stretch
    test_T_2_windings   the hub's intake and the barrel's payout against
                        mechanics.windings_at within 0.5 mm; the strings
                        slack through the extension
    test_T_2_tensions   the cruise's tensions against mechanics.
                        _solve_cascade within 4 %
    test_T_2_particle   the first 98 ms against rung 4.4a's particle
                        stroke (recorded; a gap over 5 % of the travel
                        fails, the threshold the rung investigates at)
    test_T_2_pin        A's top anchor: the ratio across it against
                        mechanics' running ratio, under its capstan's
                        capacity e^(mu theta) at every frame
    test_T_2_routes     the route events silent on r4; a hole moved into
                        resin fires route_through_body there and only there
    test_T_2_runtime    the stroke in under a minute of CPU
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



# == rung T.2: r4 from mk2's exporter ===============================================================
T2_IN_STEP = 1e-3        # m: A.1 / rung 4.4 - every section in step within 1 mm at every output
T2_WINDING_TOL = 0.5e-3  # m: rung 4.4's payout / intake tolerance
T2_TENSION_TOL = 0.04    # the cruise's tensions against _solve_cascade (rung T.2's bound)
T2_PARTICLE_GAP = 0.05   # of L.travel: a gap to 4.4a's particle stroke past this is investigated (fails)
T2_STRING_SLACK = 0.01   # of L.run_hub_tension: rung 4.4's 'strings slack during the extension'
T2_CPU = 60.0            # s: the stroke's solve, the rung's 'a stroke in under a minute'
PARTICLE_FRAMES = os.path.join(os.path.dirname(os.path.abspath(__file__)), "data", "rung4.4a_frames.json")


@pytest.fixture(scope="module")
def r4_run():
    """levelT.r4_stroke run once in the tendon mode: the scene, its
    answer, the run's tendon arrays and timing (CPU of the whole run, of
    the span checks and of the solve)."""
    import time
    from involve.tendon import run_tendon
    import contextlib
    sc, ans = levelT.r4_stroke()
    out = os.path.join(OUT, "T2_r4_stroke")
    # BLAS held at one thread (threadpoolctl, where installed; rung 5.1): process_time counts
    # every thread, and an idle OpenBLAS pool spinning on a loaded machine is not the solve's
    try:
        from threadpoolctl import threadpool_limits
        limit = threadpool_limits(limits=1)
    except ImportError:
        limit = contextlib.nullcontext()
    with limit:
        c0, w0 = time.process_time(), time.time()
        r = run_tendon(sc, out, quiet=True)
        cpu, wall = time.process_time() - c0, time.time() - w0
    meta, d = load_tendon(r["tendon"])
    return dict(sc=sc, ans=ans, r=r, meta=meta, d=d, cpu=cpu, wall=wall)


def _t2_z(run):
    """{section: its rise along z from the start (m), per frame}."""
    meta, d = run["meta"], run["d"]
    return {k: d["q"][:, meta["dofs"].index(k)] - d["q"][0, meta["dofs"].index(k)] for k in ("B", "C", "D")}


def _t2_cruise(run):
    """The frames of the stroke's constant-speed part (routes.stroke:
    past the acceleration, before the deceleration)."""
    L, st = run["ans"]["layout"], run["ans"]["stroke"]
    t, a = run["d"]["t"], L.p.accel_time
    return (t >= st["t0"] + a) & (t <= st["t0"] + st["T"] - a)


def _t2_lengths(ans, f):
    """{cable: {role: span length (m)}} of the exporter's routes laid at
    extension f (a scene written at f and its spans measured at t = 0)."""
    ex = levelT._mk2()
    path, e = ex.export("r4", f0=f, f1=max(f, 1.0), tendons=True, name=f"T2_r4_lay_f{f:g}")
    sol = TendonSolver(Scene.load(path))
    ell = sol.tstate()["length"]
    return {cab: {r: float(ell[sol.seg_index(cab, j)]) for j, r in enumerate(roles)} for cab, roles in e["roles"].items()}


def test_T_2_cascade(r4_run):
    """Rung T.2 (1): the cascade emerges.  Nothing in the scene moves C
    or D: only the chains lift them as the hub winds the drive round B.
      - in step: C's own travel (over B) and D's (over C) against B's,
        within 1 mm at every output frame (rung 4.4; rung 5.1's reading);
      - the final travels against L.travel less what the routes predict:
        the rung's first wording, 'L.travel less the predicted stretch',
        omits the routes' own take-up, which is larger.  Collapsed, chain
        A-C runs from A's top anchor (at the tackle's strand radius) to
        B's top-hole mouth (at B's wall) level with it - a 0.14 mm hop
        across; extended the hop is one leg of a 30 mm vertical run, so
        the same rest length lifts C 0.14 mm less over B than B rose
        (mechanics' hop, the collapsed anchor ratio's slope).  Predicted:
        each chain's take-up from the exporter's own routes laid at f 0
        and f 1 (sum of its spans' lengths, f 0 less f 1), B's rise by
        the drive exactly L.travel; each within the cord's largest
        stretch over the run it acts through (the cruise's largest
        tension / EA x that run's length) - a bound, the stretch changing
        by less."""
    run = r4_run
    L, ans = run["ans"]["layout"], run["ans"]
    z = _t2_z(run)
    tr = L.travel * 1e-3
    t0b = run["ans"]["stroke"]["t0"]
    # (a) in step: each section's own travel (over its parent) against B's - A.1's "every
    # moving section travels the same distance as every other" (the main session's ruling of
    # 2026-11-08, rung 5.1: comparing C and D's absolute rises with 2 and 3 x B's sums every
    # stage's own shortfall into the top section's, which on mk2's six sections is no longer
    # the distance any one section travels)
    off = np.maximum(np.abs((z["C"] - z["B"]) - z["B"]), np.abs((z["D"] - z["C"]) - z["B"]))
    k = int(np.argmax(off))
    print(f"\n  in step: worst {off[k] * 1e3:.4f} mm at t {run['d']['t'][k] * 1e3:.1f} ms (B {z['B'][k] * 1e3:.4f} "
          f"C {z['C'][k] * 1e3:.4f} D {z['D'][k] * 1e3:.4f} mm)")
    assert off.max() < T2_IN_STEP
    # (b) the final travels
    l0, l1 = _t2_lengths(ans, 0.0), _t2_lengths(ans, 1.0)
    take = {cab: sum(l0[cab].values()) - sum(l1[cab].values()) for cab in ("ACE_0", "BD_0")}
    # chain A-C: the ACE route from A's anchor on (its last three spans); chain B-D the whole of BD
    ac = ("AC_A_side", "B_top_hole", "AC_C_side")
    take["ACE_0"] = sum(l0["ACE_0"][r] for r in ac) - sum(l1["ACE_0"][r] for r in ac)
    drive = [r for r in ans["roles"]["ACE_0"] if r not in ac]
    T_max = float(run["d"]["tension"][_t2_cruise(run)].max())
    EA = float(run["sc"].tendons["cables"][0]["EA"])
    s_drive = T_max / EA * sum(l0["ACE_0"][r] for r in drive) / 2   # B moves half the drive's change
    s_ac = T_max / EA * sum(l0["ACE_0"][r] for r in ac)
    s_bd = T_max / EA * sum(l0["BD_0"].values())
    want = {"B": tr, "C-B": tr - take["ACE_0"], "D-C": (tr - take["ACE_0"]) - take["BD_0"]}
    # D - C: chain B-D holds D - C = C - B less its own take-up (none: its runs are vertical)
    got = {"B": z["B"][-1], "C-B": z["C"][-1] - z["B"][-1], "D-C": z["D"][-1] - z["C"][-1]}
    tol = {"B": s_drive, "C-B": s_ac, "D-C": s_bd + s_ac}
    for k_ in want:
        print(f"  final {k_}: {got[k_] * 1e3:.4f} mm, predicted {want[k_] * 1e3:.4f} (take-up A-C "
              f"{take['ACE_0'] * 1e3:.4f}, B-D {take['BD_0'] * 1e3:.4f} mm), within {tol[k_] * 1e3:.4f} mm stretch: "
              f"{(got[k_] - want[k_]) * 1e3:+.4f}")
    for k_ in want:
        assert abs(got[k_] - want[k_]) < tol[k_]
    # the drum turned from t0; nothing moved before it
    pre = run["d"]["t"] < t0b - 1e-12
    assert max(float(np.abs(z[k_][pre]).max()) for k_ in z) < 1e-9


def test_T_2_windings(r4_run):
    """Rung T.2 (2): the hub's intake and the barrel's payout - the change
    of each drum node's wound length plus its first span (the oblique run
    to the fairlead: windings_at counts it) - against mechanics.
    windings_at(L, 1) less (L, 0) within 0.5 mm (rung 4.4); and the
    strings slack through the extension: every string segment under 1 %
    of L.run_hub_tension from the drum's start to the stroke's end
    (rung 4.4)."""
    run = r4_run
    meta, d, L = run["meta"], run["d"], run["ans"]["layout"]
    mech = levelT._mk2().mechanics
    w0, w1 = mech.windings_at(L, 0.0), mech.windings_at(L, 1.0)
    want = {"S": (w1.payout - w0.payout) * 1e-3, "ACE": (w1.intake - w0.intake) * 1e-3}
    seg = meta["segments"]
    worst = 0.0
    for i, dn in enumerate(meta["drums"]):
        cab = dn.split(":")[0]
        path = d["wound"][:, i] + d["length"][:, seg.index(f"{cab}:0")]
        got = abs(path[-1] - path[0])
        w = want[cab.split("_")[0]]
        print(f"  {cab}: {got * 1e3:.4f} mm through its fairlead, windings_at {w * 1e3:.4f} ({(got - w) * 1e3:+.4f})")
        worst = max(worst, abs(got - w))
    assert worst < T2_WINDING_TOL
    st = run["ans"]["stroke"]
    ext = (d["t"] >= st["t0"]) & (d["t"] <= st["t0"] + st["T"])
    sk = [i for i, s_ in enumerate(seg) if s_.startswith("S_")]
    Ts = float(d["tension"][ext][:, sk].max())
    print(f"  strings through the extension: at most {Ts * 1e3:.3g} mN (bound {T2_STRING_SLACK * L.run_hub_tension * 1e3:.3g} mN)")
    assert Ts < T2_STRING_SLACK * L.run_hub_tension


def _t2_cascade_want(run):
    """mechanics._solve_cascade on r4's four sections, one column's share of
    the scene's loads (P / 3, the weights / 3), running, at the scene's
    cord-on-section mu: {role: tension}."""
    sc, L = run["sc"], run["ans"]["layout"]
    mech = levelT._mk2().mechanics
    cols = sum(1 for c in sc.tendons["cables"] if c["name"].startswith("ACE"))
    bd = {b.name: b for b in sc.bodies}
    G = -float(sc.scenario.gravity[2])
    P = -sum(float(ld["force"][0][3]) for ld in sc.scenario.loads if ld["body"] == "D")
    R = [0.0] + [bd[k].mass * G / cols for k in ("B", "C", "D")]
    mu = [float(m) for a, b, m in sc.friction if {a, b} == {"cord", "section"}][0]
    T1, T2, T_h, T_a = mech._solve_cascade(L, P / cols, R, +1, mu)
    return {"drive_hub_side": T_h, "drive_anchored": T_a, "AC_A_side": T1[0], "AC_C_side": T2[0],
            "BD_B_side": T1[1], "BD_D_side": T2[1]}


def test_T_2_tensions(r4_run):
    """Rung T.2 (3): each column's tensions, mean over the cruise (no
    inertia in the mean: constant drum speed), against mechanics.
    _solve_cascade within 4 %: the drive's two tackle strands, chain A-C's
    sides, chain B-D's sides.  (Against the particle runs: rung 4.2's
    three-section stack read -1.1 .. -2.7 % on its chain and +3.8 % on
    its drive against the same expression - INVOLVE-GOAL.md's record.)"""
    run = r4_run
    meta, d, ans = run["meta"], run["d"], run["ans"]
    want = _t2_cascade_want(run)
    cr = _t2_cruise(run)
    worst = 0.0
    for cab, roles in ans["roles"].items():
        for j, r in enumerate(roles):
            if r in want:
                m = float(d["tension"][cr, meta["segments"].index(f"{cab}:{j}")].mean())
                e = m / want[r] - 1
                worst = max(worst, abs(e))
                print(f"  {cab} {r:15s} {m:.5f} N against {want[r]:.5f} ({e * 100:+.2f} %)")
    assert worst < T2_TENSION_TOL


def test_T_2_particle(r4_run):
    """Rung T.2 (4): the first 98 ms against rung 4.4a's particle stroke
    (tests/data/rung4.4a_frames.json: G.4's attempt 4, the same r4, the
    same drum angle on the same time axis).  Printed frame by frame; the
    largest gap of any section over those frames must stay under 5 % of
    L.travel, where the rung investigates it."""
    run = r4_run
    z, t = _t2_z(run), run["d"]["t"]
    fr = json.load(open(PARTICLE_FRAMES))["frames"]
    gap = 0.0
    for f in fr:
        k = int(np.argmin(np.abs(t - f["t"])))
        g = max(abs(z[s][k] * 1e3 - f["z"][s]) for s in ("B", "C", "D"))
        gap = max(gap, g)
        if int(round(f["t"] * 1e3)) % 7 == 1:
            print(f"  {f['t'] * 1e3:5.1f} ms  particle B {f['z']['B']:.4f} C {f['z']['C']:.4f} D {f['z']['D']:.4f}"
                  f" | tendon B {z['B'][k] * 1e3:.4f} C {z['C'][k] * 1e3:.4f} D {z['D'][k] * 1e3:.4f} mm")
    L = run["ans"]["layout"]
    print(f"  largest gap {gap:.4f} mm ({gap / L.travel * 100:.2f} % of the travel)")
    assert gap < T2_PARTICLE_GAP * L.travel


def test_T_2_pin(r4_run):
    """Rung T.2 (5): A's top anchor (ACE_i's node at['A_anchor'], a via
    with mechanics' anchor wraps as turns, on the capstan material): the
    ratio across it (max / min of the anchored strand and chain A-C's A
    side), mean over the cruise, against mechanics' running ratio for r4
    (max(T_a, T1[0]) / min from _solve_cascade, as rung 4.3c) within
    4 %; and under its capacity e^(mu theta) - mu the scene's cord-on-
    capstan friction, theta the node's wrap as the run reads it - at
    every frame, the node not slipping."""
    run = r4_run
    meta, d, ans, sc = run["meta"], run["d"], run["ans"], run["sc"]
    want = _t2_cascade_want(run)
    r_want = max(want["drive_anchored"], want["AC_A_side"]) / min(want["drive_anchored"], want["AC_A_side"])
    mu = [float(m) for a, b, m in sc.friction if {a, b} == {"cord", "capstan"}][0]
    cr = _t2_cruise(run)
    names = meta["nodes"]
    for cab in [c["name"] for c in sc.tendons["cables"] if c["name"].startswith("ACE")]:
        k = ans["at"][cab]["A_anchor"]
        Ta = d["tension"][:, meta["segments"].index(f"{cab}:{k - 1}")]
        T1 = d["tension"][:, meta["segments"].index(f"{cab}:{k}")]
        ratio = np.maximum(Ta, T1) / np.minimum(Ta, T1)
        ni = [i for i, n in enumerate(names) if n.startswith(f"{cab}:{k}:")][0]
        cap = np.exp(mu * d["theta"][:, ni])
        slide = d["slide"][:, meta["inner_nodes"].index(f"{cab}:{k}")]
        rc = float(ratio[cr].mean())
        print(f"  {cab}: cruise ratio {rc:.4f} against {r_want:.4f} ({(rc / r_want - 1) * 100:+.2f} %); at rest "
              f"{ratio[0]:.4f} (mechanics' collapsed anchor ratio {L_ratio(run):.4f}); largest {ratio.max():.4f}, "
              f"capacity {cap.min():.1f} (theta {d['theta'][0, ni] / (2 * math.pi):.3f} turns); slide "
              f"{np.abs(slide).max() * 1e6:.3f} um")
        assert abs(rc / r_want - 1) < T2_TENSION_TOL
        assert np.all(ratio < cap)
        assert np.abs(slide).max() < 1e-6


def L_ratio(run):
    """mechanics' anchor ratio for A, collapsed (L.anchor_ratio_collapsed: chain A-C's A side over the
    anchored strand, the hop's slope), printed beside the run's ratio at rest."""
    return float(run["ans"]["layout"].anchor_ratio_collapsed)


def test_T_2_routes(r4_run):
    """Rung T.2 (6): the route events (route_through_body, route_unwrap,
    route_fold, cable_overload, joint_past_stop) silent over r4's stroke;
    and levelT.r4_broken - BD_0's way through C's top hole moved a hole's
    diameter down into C's wall - fires route_through_body on BD_0 in C,
    at its first frame, and nothing else."""
    from involve.tendon import run_tendon
    ev = r4_run["r"]["events"]
    for e in ev[:10]:
        print(f"  r4: {e}")
    assert ev == []
    sc, ans = levelT.r4_broken()
    r = run_tendon(sc, os.path.join(OUT, "T2_r4_broken"), quiet=True)
    for e in r["events"]:
        print(f"  broken: {e}")
    assert r["events"]
    assert {(e.monitor, e.cable, e.body) for e in r["events"]} == {("route_through_body", "BD_0", "C")}
    assert min(e.t for e in r["events"]) == 0.0


def test_T_2_runtime(r4_run):
    """Rung T.2 (7): the stroke in under a minute of CPU - the solve (the
    run's CPU less the span checks against the meshes, which run every
    R4_ROUTE_INTERVAL and are the monitor's, not the stroke's); the whole
    run's CPU and wall printed (tests/runtimes.csv takes the rung's)."""
    run = r4_run
    r = run["r"]
    solve = run["cpu"] - r["route_cpu"]
    print(f"  r4 stroke: {r['substeps']} steps, {r['frames']} frames; CPU {run['cpu']:.1f} s (wall {run['wall']:.1f} s), "
          f"span checks {r['route_checks']} in {r['route_cpu']:.1f} s CPU, solve {solve:.1f} s; BLAS 1 thread, "
          f"load {os.getloadavg()[0]:.1f} on {os.cpu_count()} cpus")
    assert solve < T2_CPU
