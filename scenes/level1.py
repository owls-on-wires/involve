"""Level 1 of the test ladder: a cable and a fixed body.  Each generator
writes its meshes and the scene JSON into `folder` (meshes are generated
here with trimesh, never typed) and returns (scene, answer): the answer is
computed from the scene's own parameters."""

import math
import os

import numpy as np
from scipy.optimize import brentq

from involve import Scene
from involve.solver import quat_mul, quat_rotate

G = 9.81


def smooth_ramp(d, t0, T, n=401):
    """A displacement table [[t, d(t)], ...] rising from 0 to d between t0
    and t0 + T along a minimum-jerk curve (zero velocity and acceleration at
    both ends), so the pull starts and stops without a jolt that would ring
    the cord-and-mass spring.  Sampled finely enough that the table's
    piecewise-linear velocity steps are small (d / n per knot)."""
    u = np.linspace(0.0, 1.0, n)
    return [[t0 + T * a, d * (10 * a ** 3 - 15 * a ** 4 + 6 * a ** 5)] for a in u]


def pulley(folder, radius=0.02, drop_pull=0.3, drop_mass=0.3, pull=0.1, mass=0.1, diameter=1e-3,
           EA=1e4, density=970.0, spacing=1e-3, sections=4096, settle=0.4, ramp=0.6, hold=0.4):
    """Rung 1.1: a cable over a frictionless FIXED cylinder (axis along y,
    centre at the origin).  The cable hangs straight down both sides from the
    cylinder's horizontal tangent points: on -x its end (drop_pull below the
    axis) is a fixed particle that a `motion` table pulls down by `pull`; on
    +x a point mass hangs drop_mass below the axis.

    Timeline: `settle` s with velocity damping (the cable starts at rest
    length, so the mass would otherwise bounce between zero and 2 m g for
    the whole run), then undamped: the pull along a minimum-jerk ramp of
    `ramp` s, then `hold` s.

    The answer: the mass rises by the pull less the change in the cord's
    total stretch.  Over a frictionless cylinder the tension at height z is
    the same on both sides, T(z) = m g + w (z - z_mass) on the straight runs
    (w the cord's weight per length) and continuing round the wrap by the
    same law; moving length from the mass side to the pulled side changes
    the stretch only through w, which the answer includes (it is ~1e-7 of
    the pull at the defaults, but it is derived, not assumed zero)."""
    import trimesh
    os.makedirs(folder, exist_ok=True)
    r = diameter / 2
    Rc = radius + r                         # particle centres ride at the cylinder radius plus the cable's
    # The mesh's facets lie inside the circle by radius (1 - cos(pi / sections));
    # the route is laid on the circle, so the cable starts that far clear and
    # tension draws it on.
    #
    # Why 4096 sections.  A particle on a facet is held to that facet's
    # plane, whose normal is tilted from the bisector of the particle's two
    # segments by up to pi / sections; the frictionless balance then leaves
    # a tension ratio of ~(tilt x turn per particle) across it, and where the
    # particle spacing aliases with the facet width these add up over the
    # wrap instead of cancelling.  Measured, settled, tension on the pulled
    # side over the mass side: 256 sections 2.5e-3, 1024: 5.4e-4, 4096: 2e-5.
    # A 256-gon is not a cylinder to 0.1 %; a 4096-gon is.  (Recorded in
    # INVOLVE-GOAL.md's known limitations: the mesh must be fine enough for
    # the tension accuracy a run needs.)
    cyl = trimesh.creation.cylinder(radius=radius, height=10 * diameter, sections=sections)
    assert cyl.is_watertight
    cyl.export(os.path.join(folder, "cylinder.stl"))

    sc = Scene()
    sc.scenario.gravity = [0.0, 0.0, -G]
    sc.scenario.duration = settle + ramp + hold
    sc.solver.spacing = spacing
    sc.solver.substep = 1e-4
    # The settle damping: velocity decay at c damps the cord-and-mass axial
    # mode (~60 Hz at the defaults) at c / 2, so 100 /s takes the start's
    # bounce (0.03 m/s) down by e^-20 in 0.4 s.  At 30 /s it was still
    # ringing at 6e-5 m/s, +-0.25 % in tension, when the pull began.
    sc.solver.damping = 100.0
    sc.solver.damping_until = settle
    # Mesh axis z -> world y: a quarter turn about x.
    q = [math.sin(math.pi / 4), 0.0, 0.0, math.cos(math.pi / 4)]
    sc.add_body(name="cylinder", kind="fixed", mesh="cylinder.stl", material="cylinder", quaternion=q)
    # no friction pair: cord on cylinder is mu = 0

    # Route: down-run on -x (from the pulled end up), the top half circle,
    # down-run on +x to the mass.
    arc = [[-Rc * math.cos(a), 0.0, Rc * math.sin(a)] for a in np.linspace(0.0, math.pi, 721)]
    pts = [[-Rc, 0.0, -drop_pull]] + arc + [[Rc, 0.0, -drop_mass]]
    length = drop_pull + math.pi * Rc + drop_mass
    table = [[t, 0.0, 0.0, -dz] for t, dz in smooth_ramp(pull, settle, ramp)]
    sc.add_cable(name="cable", points=pts, diameter=diameter, EA=EA, density=density, material="cord",
                 features=[{"type": "fixed", "s": 0.0, "motion": table},
                           {"type": "mass", "s": length, "mass": mass}])
    sc.save(os.path.join(folder, "pulley.json"))

    w = density * math.pi * r ** 2 * G

    def stretch(Lp, Lm):
        """Total cord extension with Lp hanging on the pulled side and Lm on
        the mass side (lengths below the axis), tension from the mass up."""
        T0 = mass * G + w * Lm                                    # at the tangent height, both sides
        s_m = mass * G * Lm + w * Lm ** 2 / 2
        # wrap: z = Rc sin(a), T = T0 + w z, length element Rc da
        s_w = T0 * math.pi * Rc + w * Rc * 2 * Rc
        s_p = T0 * Lp - w * Lp ** 2 / 2
        return (s_m + s_w + s_p) / EA

    # The pulled side lengthens by `pull`; the mass rises by `rise` such that
    # the unstretched length is unchanged.  Both the start and the end are
    # settled states with the mass hanging at its static stretch.
    S0 = stretch(drop_pull, drop_mass)
    rise = brentq(lambda h: (pull - h) - (stretch(drop_pull + pull, drop_mass - h) - S0), 0.0, 2 * pull)
    # The cord's lowest axial mode with a heavy mass at one end and the
    # pulled end held: a quarter wave, c / (4 length), c = sqrt(EA / rho A).
    c_axial = math.sqrt(EA / (density * math.pi * r ** 2))
    return sc, {"pull": pull, "rise": rise, "T": mass * G, "w": w, "settle": settle, "ramp": ramp,
                "hold": hold, "radius": radius, "Rc": Rc, "mass": mass,
                "f_axial": c_axial / (4 * length), "substep": sc.solver.substep}


def _rotation_between(a, b):
    """The quaternion [x, y, z, w] turning unit vector a onto unit vector b
    (the shorter way)."""
    a = np.asarray(a, float) / np.linalg.norm(a)
    b = np.asarray(b, float) / np.linalg.norm(b)
    c = np.cross(a, b)
    d = float(np.dot(a, b))
    if np.linalg.norm(c) < 1e-15:
        if d > 0:
            return np.array([0.0, 0.0, 0.0, 1.0])
        raise ValueError("antiparallel")
    q = np.array([c[0], c[1], c[2], 1.0 + d])
    return q / np.linalg.norm(q)


def capstan(folder, wrap_deg=180.0, mu=0.1, radius=0.02, mass=0.1, diameter=1e-3, pitch_per_d=3.0,
            drop_pull=0.1, drop_mass=0.2, EA=1e4, density=970.0, spacing=1e-3, sections=1024,
            speed=0.02, settle=0.3, ramp=0.1, run=0.3):
    """Rung 1.2, calibration case 1: the capstan.  A FIXED cylinder with
    friction mu against the cord; the cord wraps it by `wrap_deg`, a mass
    hangs from one side (the hold), and the other end is a fixed particle a
    `motion` table pulls away along its own run, slowly and steadily, until
    the cord slips round the cylinder and lifts the mass.  Nothing in the
    scene says when it slips or what the tension is.

    Geometry, built in the cylinder's frame (axis along y, centre at the
    origin) and then turned as a whole so the mass's run hangs straight down
    (gravity -z).  The cord's centreline is a helix of radius Rc = radius +
    diameter / 2 and lead c = pitch / (2 pi) per radian, starting at the hold
    side's tangent point (angle 0) and turning through the wrap; a wrap over
    one turn (540 deg) needs the lead so its coils do not lie on each other
    (no cord-cord contact yet): pitch = pitch_per_d x diameter, i.e. a gap of
    (pitch_per_d - 1) diameters between coils.  A wrap under one turn is laid
    flat (c = 0), as the mechanisms it calibrates lay theirs.  Both straight
    runs leave along the helix's own tangents, so there is no kink at either
    tangent point; with c > 0 the hanging run is then tilted from the
    cylinder's normal plane by the lead angle, which is why the whole set-up
    (cylinder included) is turned to bring that run vertical.

    Timeline: `settle` s with velocity damping (the cord starts at rest
    length; the mass's bounce is damped out) and the pulled end still; then,
    undamped, the pulled end accelerates along a minimum-jerk velocity ramp
    over `ramp` s to `speed` and holds it for `run` s.  The pull first
    stretches the pulled run until its tension reaches the holding limit,
    then the wrap slips and the mass rises at the pull speed.

    The answer: on a helix of radius Rc and lead c the cord's curvature is
    Rc / (Rc^2 + c^2), all of it along the inward surface normal; the normal
    load per length is T x curvature, so dT/ds = mu T kappa, and over the
    wrap's length theta sqrt(Rc^2 + c^2) the ratio is
        T_pull / T_hold = exp(mu theta Rc / sqrt(Rc^2 + c^2)),
    exp(mu theta) for a flat wrap (the lead changes it by 3e-4 at the 540 deg
    defaults; derived, not assumed away).  The cord's own weight over the
    wrap adds at most w x Rc x 2 to the pulled side, ~3e-4 of the hold here,
    and is left out; the tensions are read on the straight runs just off the
    tangent points."""
    import trimesh
    os.makedirs(folder, exist_ok=True)
    r = diameter / 2
    Rc = radius + r
    theta = math.radians(wrap_deg)
    c = pitch_per_d * diameter / (2 * math.pi) if theta > 2 * math.pi - 1e-9 else 0.0
    # Cylinder: long enough for the helix and ten diameters either side.
    height = c * theta + 20 * diameter
    cyl = trimesh.creation.cylinder(radius=radius, height=height, sections=sections)
    assert cyl.is_watertight
    cyl.export(os.path.join(folder, "cylinder.stl"))

    # Centreline in the cylinder frame (axis y): angle a from the hold side.
    def helix(a):
        return np.array([Rc * math.cos(a), c * a, Rc * math.sin(a)])

    def tangent(a):                     # unit, in the direction of increasing a
        t = np.array([-Rc * math.sin(a), c, Rc * math.cos(a)])
        return t / np.linalg.norm(t)

    # Turn everything so the hold run (leaving the tangent point at a = 0
    # backwards along the helix) points straight down.
    q_tilt = _rotation_between(-tangent(0.0), [0.0, 0.0, -1.0])
    # The mesh is built along z; a quarter turn about x takes it to y, then the tilt.
    q_mesh = np.array([math.sin(math.pi / 4), 0.0, 0.0, math.cos(math.pi / 4)])
    q_cyl = quat_mul(q_tilt, q_mesh)
    y_mid = c * theta / 2               # the mesh is centred on its origin; shift it to the helix's middle
    pos_cyl = quat_rotate(q_tilt, np.array([0.0, y_mid, 0.0]))

    def world(p):
        return quat_rotate(q_tilt, np.asarray(p, float))

    n_arc = max(int(math.ceil(theta * Rc / (spacing / 8))), 8)
    arc = [world(helix(a)) for a in np.linspace(theta, 0.0, n_arc + 1)]      # pulled side first
    t_pull = world(tangent(theta))      # the pulled run leaves the wrap along this
    t_hold = world(-tangent(0.0))       # = -z
    p_end = arc[0] + t_pull * drop_pull
    m_end = arc[-1] + t_hold * drop_mass
    pts = [p_end] + arc + [m_end]
    wrap_len = theta * math.hypot(Rc, c)
    length = drop_pull + wrap_len + drop_mass
    if settle <= 0.02:
        raise ValueError("the settle must outlast the 20 ms pretension")

    sc = Scene()
    sc.scenario.gravity = [0.0, 0.0, -G]
    T_total = settle + ramp + run
    sc.scenario.duration = T_total
    sc.solver.spacing = spacing
    sc.solver.substep = 1e-4
    sc.solver.damping = 100.0           # as rung 1.1: the start's bounce, e^-20 by the end of the settle
    sc.solver.damping_until = settle
    # Implicit Euler for the cable.  With friction, contact particles move
    # between stuck, slipping and free from substep to substep, and the
    # trapezoidal rule (theta = 0.5, no numerical damping) is unstable under
    # that switching: the cord blew up within 3 ms of the start at theta =
    # 0.5, and within 10 ms of the pull at 0.6 and 0.75 (rung 1.2; recorded
    # in INVOLVE-GOAL.md).  At theta = 1 it is stable, and its numerical
    # damping does not touch what is measured here, a ratio of tensions in a
    # steady slow slide.
    sc.solver.theta = 1.0
    sc.add_body(name="cylinder", kind="fixed", mesh="cylinder.stl", material="cylinder",
                quaternion=list(q_cyl), position=list(pos_cyl))
    sc.set_friction("cord", "cylinder", mu)

    # The pretension: the cord is laid at rest length, i.e. slack.  Slack,
    # nothing holds a coil's underside on the cylinder (only tension does,
    # T kappa against the cord's weight), and with friction the hold's
    # tension cannot reach round a long wrap to take up the slack: at
    # 540 deg and mu = 0.3 the free coils fell off the cylinder within
    # 0.1 s.  So, as anyone setting up a capstan test would, the pulled end
    # first takes up the slack: over `pre` s at the start of the settle it
    # moves out by the stretch that brings the pulled run and the wrap to
    # the hold's load (m g L / EA, the mass then stretches its own run).
    # That is a start inside the stick cone for any mu; the pull that
    # follows is what is measured.
    pre = 0.02
    d_pre = mass * G * (drop_pull + wrap_len) / EA
    tp = np.linspace(0.0, pre, 41)
    a = tp / pre
    table = [[t, *(t_pull * d_pre * (10 * x ** 3 - 15 * x ** 4 + 6 * x ** 5))] for t, x in zip(tp, a)]
    # The pull: displacement along t_pull, velocity rising from 0 to `speed`
    # along a minimum-jerk curve over `ramp` (its integral), then constant.
    ts = np.linspace(0.0, ramp, 201)
    u = ts / ramp
    disp = d_pre + speed * ramp * (u ** 4 * (2.5 - 3 * u + u ** 2))     # integral of 10u^3 - 15u^4 + 6u^5
    table += [[settle + t, *(t_pull * d)] for t, d in zip(ts, disp)]
    d_end = disp[-1] + speed * run
    table.append([settle + ramp + run, *(t_pull * d_end)])
    sc.add_cable(name="cable", points=[list(p) for p in pts], diameter=diameter, EA=EA, density=density,
                 material="cord",
                 features=[{"type": "fixed", "s": 0.0, "motion": table},
                           {"type": "mass", "s": length, "mass": mass}])
    sc.save(os.path.join(folder, "capstan.json"))

    ratio = math.exp(mu * theta * Rc / math.hypot(Rc, c))
    c_axial = math.sqrt(EA / (density * math.pi * r ** 2))
    return sc, {"ratio": ratio, "mu": mu, "theta": theta, "lead": c, "Rc": Rc, "T_hold": mass * G,
                "settle": settle, "ramp": ramp, "run": run, "speed": speed,
                # where to read each side's tension: on the straight run, 5 diameters off the tangent point
                "probe_pull": arc[0] + t_pull * 5 * diameter, "probe_hold": arc[-1] + t_hold * 5 * diameter,
                "f_axial": c_axial / (4 * length), "substep": sc.solver.substep, "spacing": spacing}
