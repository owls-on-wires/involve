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


def pulley_cylinder(folder, radius, diameter, sections):
    """The pulley's cylinder (rung 1.1, reused by level 2's Atwood machine):
    radius `radius`, ten cord diameters long, `sections` facets, written to
    folder/cylinder.stl.  Returns the quaternion that lays its axis (the
    mesh's z) along the world's y: a quarter turn about x."""
    import trimesh
    cyl = trimesh.creation.cylinder(radius=radius, height=10 * diameter, sections=sections)
    assert cyl.is_watertight
    cyl.export(os.path.join(folder, "cylinder.stl"))
    return [math.sin(math.pi / 4), 0.0, 0.0, math.cos(math.pi / 4)]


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
    q = pulley_cylinder(folder, radius, diameter, sections)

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
            speed=0.02, settle=0.3, ramp=0.1, run=0.3, substep=1e-4):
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
    tangent points.

    `spacing` and `substep` are the resolution; rung 1.6 (calibration case
    9) halves both and checks the answer does not move."""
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
    sc.solver.substep = substep         # 0.1 ms; rung 1.6 halves it (and the spacing) to check convergence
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


def holed_plate(radius_hole, radius_out, thickness, sections):
    """A round plate with a round through-hole, both boundaries regular
    `sections`-gons, in its own frame: hole axis along z, faces at
    z = +-thickness / 2.  The polygons are turned half a section so a FLAT
    side of the hole faces +x (its apothem is `radius_hole`): a cord bent over
    the hole's +x top edge then lies across one straight edge, not in the
    reflex corner a vertex would make.  Built face by face (the annulus is a
    strip of quads between matching inner and outer vertices), so it needs
    no polygon or boolean library; returned as a trimesh, its winding fixed
    and its watertightness checked by the caller."""
    import trimesh
    a = (np.arange(sections) + 0.5) * 2 * math.pi / sections
    ri = radius_hole / math.cos(math.pi / sections)          # circumradius from the apothem
    ro = radius_out / math.cos(math.pi / sections)
    h = thickness / 2
    ring = lambda R, z: np.stack([R * np.cos(a), R * np.sin(a), np.full(sections, z)], axis=1)
    V = np.concatenate([ring(ri, h), ring(ro, h), ring(ri, -h), ring(ro, -h)])
    IT, OT, IB, OB = 0, sections, 2 * sections, 3 * sections
    F = []
    for k in range(sections):
        j = (k + 1) % sections
        # top annulus (normal +z), bottom annulus (-z), outer wall, hole wall
        F += [[IT + k, OT + k, OT + j], [IT + k, OT + j, IT + j]]
        F += [[IB + k, OB + j, OB + k], [IB + k, IB + j, OB + j]]
        F += [[OT + k, OB + k, OB + j], [OT + k, OB + j, OT + j]]
        F += [[IT + k, IT + j, IB + j], [IT + k, IB + j, IB + k]]
    tm = trimesh.Trimesh(vertices=V, faces=np.array(F), process=True)
    trimesh.repair.fix_normals(tm)
    return tm


def hole(folder, mu=0.3, bend_deg=60.0, tilt_deg=10.0, radius_hole=2e-3, radius_out=10e-3,
         thickness=3e-3, sections=64, mass=0.1, diameter=1e-3, drop_pull=0.03, drop_mass=0.03,
         EA=1e4, density=970.0, spacing=1.25e-4, speed=0.02, settle=0.2, ramp=0.1, run=0.3):
    """Rung 1.3: a cable through a hole in a FIXED plate, pulled through at an
    angle so that it bends over the hole's edge.  A mass hangs from the cord
    below the plate; the cord rises through the hole, turns over the hole's
    top edge and runs up at `bend_deg` from the vertical to its pulled end, a
    fixed particle that a `motion` table draws away along that run at
    `speed`.  Friction mu between cord and plate.  Nothing in the scene says
    where the cord touches, how far it bends or what it carries.

    Geometry (world frame: z up, the bend in the x-z plane, the hole's top
    +x edge along the world y axis through the origin).  The plate is a disc
    with a hole (holed_plate), tilted by `tilt_deg` about y so that its hole
    axis leans with its bottom toward +x.  Why the tilt: untilted, the
    hanging run - which leaves the edge vertically - would run down the
    hole's wall at exactly a cord radius from it, a contact with no load
    that flickers between touching and not along the whole wall.  Tilted,
    the wall falls away beneath the edge and the only contact is the bend.
    The pulled run must clear the top face, which rises toward +x at the
    tilt: bend + tilt < 90 deg.

    The cord's centreline is laid on the real route: up the hanging run at
    x = -r (a cord radius inside the edge), round an arc of radius r about
    the edge through the bend, and out along (sin bend, 0, cos bend).  An
    edge is a cylinder of radius zero, so the particle centres wrap it at
    the cord's radius; that is the 'capstan' here, and it sets the particle
    spacing (INVOLVE-GOAL.md: <= 0.3 mm against a surface of radius
    <= 1 mm): r / 4, a turn of 0.25 rad per particle, four or five
    particles on a 60 deg bend.

    The pull speed, 0.02 m/s (rung 1.2's), is slow on purpose: rung 1.4 is
    the fast one.  Two numerical drags grow with speed over an edge this
    tight and are recorded in INVOLVE-GOAL.md's known limitations: the
    stretch a segment gains by turning within a substep, which the
    once-linearised solve leaves out (EA (v dt / r)^2 / 2 of phantom tension
    in each wrapped segment), and the bending-rate damping, which acts where
    the cord's curvature jumps from 0 to 1 / r.  Frictionless, over this
    60 deg edge at r / 4, they cost 0.7 % of the tension at 0.05 m/s and
    0.1 % at 0.02 m/s.

    Timeline as rung 1.2: `settle` s damped with the pulled end still (the
    cord is laid at rest length; its pulled end first takes up the slack
    over 20 ms, by the stretch the hold's load puts in the pulled run), then
    undamped, a minimum-jerk velocity ramp over `ramp` s to `speed`, held
    for `run` s.  The pulled run stretches until the edge lets go; then the
    cord slides through the hole and the mass rises.

    The answer: sliding steadily, the mass rises at the pull's speed (the
    stretch is constant once the slide is steady), and the tension ratio
    across the plate is at most e^(mu theta), theta the bend the cord makes
    (measured by the test from the particles, not assumed): the capstan
    bound for any contact spread over the bend - a single point contact at
    the edge would give (1 + mu sin(theta/2)) / (1 - mu sin(theta/2)),
    which is below it for mu < 0.7."""
    os.makedirs(folder, exist_ok=True)
    r = diameter / 2
    bend = math.radians(bend_deg)
    tilt = math.radians(tilt_deg)
    if bend + tilt >= math.pi / 2:
        raise ValueError("the pulled run would lie on the plate's top face: bend + tilt must be < 90 deg")
    tm = holed_plate(radius_hole, radius_out, thickness, sections)
    assert tm.is_watertight and tm.is_volume
    tm.export(os.path.join(folder, "plate.stl"))

    # Rotation about y by -tilt: the hole axis (0, 0, 1) goes to (-sin, 0, cos).
    q_plate = np.array([0.0, math.sin(-tilt / 2), 0.0, math.cos(-tilt / 2)])
    edge_local = np.array([radius_hole, 0.0, thickness / 2])
    pos_plate = -quat_rotate(q_plate, edge_local)          # the edge's middle at the world origin

    u_pull = np.array([math.sin(bend), 0.0, math.cos(bend)])
    n_arc = max(int(math.ceil(bend * r / (spacing / 8))), 8)
    arc = [np.array([-r * math.cos(p), 0.0, r * math.sin(p)]) for p in np.linspace(bend, 0.0, n_arc + 1)]
    p_end = arc[0] + u_pull * drop_pull
    m_end = arc[-1] + np.array([0.0, 0.0, -drop_mass])
    pts = [p_end] + arc + [m_end]
    length = drop_pull + bend * r + drop_mass

    sc = Scene()
    sc.scenario.gravity = [0.0, 0.0, -G]
    sc.scenario.duration = settle + ramp + run
    sc.solver.spacing = spacing
    sc.solver.substep = 1e-4
    sc.solver.damping = 100.0           # as rungs 1.1, 1.2: the start's bounce damped out in the settle
    sc.solver.damping_until = settle
    sc.solver.theta = 1.0               # frictional contact: implicit Euler (rung 1.2, known limitations)
    sc.add_body(name="plate", kind="fixed", mesh="plate.stl", material="plate",
                quaternion=list(q_plate), position=list(pos_plate))
    sc.set_friction("cord", "plate", mu)

    # Pretension, as rung 1.2: the pulled end takes up the slack the hold's
    # load would stretch out of the pulled run and the bend.
    pre = 0.02
    if settle <= pre:
        raise ValueError("the settle must outlast the 20 ms pretension")
    d_pre = mass * G * (drop_pull + bend * r) / EA
    tp = np.linspace(0.0, pre, 41)
    x_ = tp / pre
    table = [[t, *(u_pull * d_pre * (10 * x ** 3 - 15 * x ** 4 + 6 * x ** 5))] for t, x in zip(tp, x_)]
    ts = np.linspace(0.0, ramp, 201)
    w_ = ts / ramp
    disp = d_pre + speed * ramp * (w_ ** 4 * (2.5 - 3 * w_ + w_ ** 2))     # integral of the min-jerk velocity
    table += [[settle + t, *(u_pull * d)] for t, d in zip(ts, disp)]
    table.append([settle + ramp + run, *(u_pull * (disp[-1] + speed * run))])
    sc.add_cable(name="cable", points=[list(p) for p in pts], diameter=diameter, EA=EA, density=density,
                 material="cord",
                 features=[{"type": "fixed", "s": 0.0, "motion": table},
                           {"type": "mass", "s": length, "mass": mass}])
    sc.save(os.path.join(folder, "hole.json"))

    c_axial = math.sqrt(EA / (density * math.pi * r ** 2))
    return sc, {"mu": mu, "bend": bend, "speed": speed, "settle": settle, "ramp": ramp, "run": run,
                "T_hold": mass * G, "w": density * math.pi * r ** 2 * G, "diameter": diameter,
                "edge": np.zeros(3), "u_pull": u_pull, "u_hold": np.array([0.0, 0.0, -1.0]),
                "f_axial": c_axial / (4 * length), "substep": sc.solver.substep, "spacing": spacing}


def wall_prism(thickness, clear, depth, length):
    """A wall section ending in a lip, in its own frame: the lip's edge is
    the y axis (through the origin), the wall hangs below it toward -z and
    -x, and it is `length` long along y (centred).  Its cross-section in the
    x-z plane is a parallelogram of `thickness` between its two long faces:

    - the outer face leaves the edge downward, leaning away from +x by
      `clear` (direction (-sin c, 0, -cos c)),
    - the top face leaves the edge toward -x, falling away by `clear`
      (direction (-cos c, 0, -sin c)), and meets the inner face, which is
      parallel to the outer one, `thickness` behind it,
    - and the wall is cut off square `depth` below the edge.

    So the edge is a wedge of 90 deg - 2 clear: a cord bent 90 deg over it,
    one run hanging straight down and one leaving horizontally, touches the
    lip only at the edge; with a square (90 deg) lip both runs would lie
    exactly along a face, a contact with no load that flickers between
    touching and not along its whole length (rung 1.3's reason for tilting
    its plate).  Built face by face; returned as a trimesh, its winding
    fixed, its watertightness checked by the caller."""
    import trimesh
    c = clear
    d_out = np.array([-math.sin(c), 0.0, -math.cos(c)])     # down the outer face
    d_top = np.array([-math.cos(c), 0.0, -math.sin(c)])     # along the top face
    n_out = np.array([math.cos(c), 0.0, -math.sin(c)])      # outer face's outward normal
    E = np.zeros(3)
    B = d_top * (thickness / math.cos(2 * c))                # top face meets the inner face (n_out . B = -t)
    A = d_out * depth                                        # outer face's bottom
    Ai = A - n_out * thickness                               # inner face's bottom
    sec = [E, A, Ai, B]                                      # x-z section, round the parallelogram
    h = length / 2
    V = np.array([p + [0.0, -h, 0.0] for p in sec] + [p + [0.0, h, 0.0] for p in sec])
    F = []
    for k in range(4):                                       # the four long faces
        j = (k + 1) % 4
        F += [[k, j, 4 + j], [k, 4 + j, 4 + k]]
    F += [[0, 2, 1], [0, 3, 2], [4, 5, 6], [4, 6, 7]]        # the two end caps
    tm = trimesh.Trimesh(vertices=V, faces=np.array(F), process=True)
    trimesh.repair.fix_normals(tm)
    return tm, n_out, np.array([-math.sin(c), 0.0, math.cos(c)])


def lip(folder, mu=0.1, thickness=0.5e-3, clear_deg=5.0, diameter=0.36e-3, mass=0.1, speed=0.44,
        run=2.0, drop_pull=0.02, margin_below=0.03, EA=1e4, density=970.0, spacing=None,
        substep=1e-4, settle=0.2, ramp=0.2, wall_depth=5e-3, wall_length=None):
    """Rung 1.4: a cable over a 0.5 mm wall's lip (a section's top edge),
    sliding at the saber's speed, 440 mm/s, for 2 s, bent 90 deg.  A mass
    hangs from the cord on the wall's outer side; the cord rises to the
    lip's edge, turns over it and runs off horizontally, over the wall, to
    its pulled end, a fixed particle that a `motion` table draws away along
    that run.  Friction mu between cord and wall.  Nothing in the scene
    says where the cord touches, how far it bends or what it carries.

    Geometry (world frame: z up, the bend in the x-z plane, the lip's edge
    along the world y axis through the origin): wall_prism, whose edge is a
    wedge of 90 deg - 2 x `clear_deg`, so the hanging run (straight down, a
    cord radius outside the edge) and the pulled run (toward -x, a cord
    radius above it) each leave their face of the lip by `clear_deg` and
    the only contact is the edge.  The cord's centre wraps the edge on a
    circle of the cord's radius; the route is laid on it.

    The cord: 0.36 mm, i.e. the 0.18 mm cable radius INVOLVE-GOAL.md's
    speed note sizes the substep by (a particle may move less than a cable
    radius per substep: 0.44 m/s x 0.1 ms = 0.044 mm, a quarter of it).
    Particle spacing: the cord's radius by default (0.18 mm, inside the
    ladder's 0.3 mm for a surface of radius under 1 mm).  The 90 deg wrap,
    an arc of pi r / 2, then carries one or two particles, each turning the
    cord by up to a radian (rung 1.3's friction scaling makes such a point
    contact hold the capstan's e^(mu delta) for its turn delta), and no
    segment can span the corner: a chord from the hanging run to the pulled
    run is at least sqrt(2) r long, longer than the spacing, so a particle
    is always on the arc.  Finer spacing costs particles (r / 2, tried
    first, needs 11000 over the 2 s slide) and contact events per substep in
    proportion; whether the answer moves with it is rung 1.6's question.

    Timeline: `settle` s damped with the pulled end still (the cord is laid
    at rest length; over the first 20 ms its pulled end takes up the
    stretch the hold's load puts in the pulled run and the bend, as in rung
    1.3), then undamped, a minimum-jerk velocity ramp over `ramp` s to
    `speed`, held for `run` s.  The mass hangs far enough below the lip to
    rise through the whole slide and end `margin_below` under it.

    The answer: sliding steadily, the tension ratio across the lip is the
    capstan's for the 90 deg bend the cord makes, e^(mu pi / 2) (the cord
    without bending stiffness wraps the edge on a circle of its own radius,
    dT/ds = mu T kappa along it; rung 1.3), and no particle is ever on the
    wrong side of the wall: in the lip's wedge, below its top face and
    behind its outer face."""
    os.makedirs(folder, exist_ok=True)
    r = diameter / 2
    if spacing is None:
        spacing = r
    clear = math.radians(clear_deg)
    if wall_length is None:
        wall_length = 40 * diameter
    tm, n_out, n_top = wall_prism(thickness, clear, wall_depth, wall_length)
    assert tm.is_watertight and tm.is_volume
    tm.export(os.path.join(folder, "wall.stl"))

    # travel of the pulled end during the slide: the ramp's mean speed is
    # half the final one (min-jerk velocity profile), then the run
    pre = 0.02
    if settle <= pre:
        raise ValueError("the settle must outlast the 20 ms pretension")
    travel = speed * (ramp / 2 + run)
    drop_mass = travel + margin_below
    u_pull = np.array([-1.0, 0.0, 0.0])
    u_hold = np.array([0.0, 0.0, -1.0])
    bend = math.pi / 2
    # arc about the edge, from the pulled run's tangent point (0, 0, r) to
    # the hanging run's (r, 0, 0)
    n_arc = max(int(math.ceil(bend * r / (spacing / 8))), 8)
    arc = [np.array([r * math.sin(p), 0.0, r * math.cos(p)]) for p in np.linspace(0.0, bend, n_arc + 1)]
    p_end = arc[0] + u_pull * drop_pull
    m_end = arc[-1] + u_hold * drop_mass
    pts = [p_end] + arc + [m_end]
    length = drop_pull + bend * r + drop_mass

    sc = Scene()
    sc.scenario.gravity = [0.0, 0.0, -G]
    sc.scenario.duration = settle + ramp + run
    sc.solver.spacing = spacing
    sc.solver.substep = substep
    sc.solver.damping = 100.0           # as rungs 1.1-1.3: the start's bounce damped out in the settle
    sc.solver.damping_until = settle
    sc.solver.theta = 1.0               # frictional contact: implicit Euler (rung 1.2, known limitations)
    # Passes per substep: two Newton steps before any contact decision, four
    # deciding, two settling on the final contacts (Solver.substep).  Over
    # an edge the cord turns a segment by a quarter radian a substep, and
    # the default four left the contacts deciding on unconverged iterates.
    sc.solver.friction_iterations = 8
    sc.add_body(name="wall", kind="fixed", mesh="wall.stl", material="wall")
    sc.set_friction("cord", "wall", mu)

    d_pre = mass * G * (drop_pull + bend * r) / EA
    tp = np.linspace(0.0, pre, 41)
    x_ = tp / pre
    table = [[t, *(u_pull * d_pre * (10 * x ** 3 - 15 * x ** 4 + 6 * x ** 5))] for t, x in zip(tp, x_)]
    ts = np.linspace(0.0, ramp, 201)
    w_ = ts / ramp
    disp = d_pre + speed * ramp * (w_ ** 4 * (2.5 - 3 * w_ + w_ ** 2))     # integral of the min-jerk velocity
    table += [[settle + t, *(u_pull * d)] for t, d in zip(ts, disp)]
    table.append([settle + ramp + run, *(u_pull * (disp[-1] + speed * run))])
    sc.add_cable(name="cable", points=[list(p) for p in pts], diameter=diameter, EA=EA, density=density,
                 material="cord",
                 features=[{"type": "fixed", "s": 0.0, "motion": table},
                           {"type": "mass", "s": length, "mass": mass}])
    sc.save(os.path.join(folder, "lip.json"))

    c_axial = math.sqrt(EA / (density * math.pi * r ** 2))
    return sc, {"mu": mu, "bend": bend, "ratio": math.exp(mu * bend), "speed": speed, "settle": settle,
                "ramp": ramp, "run": run, "T_hold": mass * G, "w": density * math.pi * r ** 2 * G,
                "diameter": diameter, "radius": r, "edge": np.zeros(3), "u_pull": u_pull, "u_hold": u_hold,
                "n_out": n_out, "n_top": n_top, "f_axial": c_axial / (4 * length),
                # the slowest load-cell mode: the mass bouncing on the hanging
                # run at its longest (the start), sqrt(EA / (L m)) / 2 pi
                "f_mass": math.sqrt(EA / (drop_mass * mass)) / (2 * math.pi),
                "substep": sc.solver.substep, "spacing": spacing, "length": length}


def knot(folder, hole_d=1.2, bead_d=2.0, mu=0.1, diameter=0.36e-3, thickness=1e-3, radius_out=5e-3,
         sections=64, hold=100.0, overload=1.2, above=0.2, tail=3e-3, gap=0.3e-3, EA=1e4, density=970.0,
         spacing=0.3e-3, substep=1e-4, settle=0.02, ramp=0.2, dwell=0.1, lean_deg=1.0):
    """Rung 1.5, calibration case 6: a knot bead against a hole.  A cord of
    `diameter` d runs up the axis of a round hole of diameter `hole_d` x d
    in a FIXED, horizontal plate (holed_plate, hole axis along world z, the
    plate's mid-plane at z = 0).  Under the plate the cord carries a knot:
    a bead of `bead_d` x d (a `knot` feature: one particle that collides as
    a sphere of that diameter), with a short free `tail` hanging below it.
    Above the plate the cord runs `above` straight up to its pulled end, a
    fixed particle that a `motion` table draws up by a displacement D along
    a minimum-jerk curve over `ramp` s, then holds for `dwell` s.  Friction
    mu between cord and plate.  Nothing in the scene says whether the bead
    holds: the same scene, with the hole the only change, must hold at
    1.2 d and pass at 3 d - and hold at any size the bead does not fit
    (rung 1.5's test also runs 1.5 d and 1.8 d).

    The pulled run leans `lean_deg` from the hole's axis (in the x-z plane),
    so the pull is not exactly along the seat's axis: perfectly symmetric,
    a centred bead's seat is never loaded off its axis and the run would
    test less than a real knot meets.  1 deg keeps the straight route
    through the hole clear of its wall (checked below): the cord touches
    the plate only through the bead.

    Why the bead hangs under the plate and is pulled up through it: every
    free run then hangs in tension under gravity - the cord from its pulled
    end, the tail from the bead, the bead and tail from the cord once
    through.  Laid the other way (bead on top, pulled down), the 3 mm tail
    stood on the bead as a column and buckled onto the plate, and the cord
    that passed stood on its pulled end and buckled the same way.

    The bead starts `gap` below where it would rest on the hole's rim, so
    the pull first slides the cord up through the hole (on the axis nothing
    touches it there) and then, if the bead does not fit, loads it.  D is
    that gap plus the stretch that puts `overload` x `hold` (120 N) into the
    pulled run if the bead holds - more than the 100 N the bead must hold,
    so 'holds 100 N' is decided by the run, not by where the pull stops -
    and the generator checks that the same D, unresisted, carries the
    bead's whole sphere past the plate's far (top) face with a cord radius
    to spare: if the bead fits, the run must show it go through.

    Where the bead rests: on the rim of the hole's bottom edge, its centre
    sqrt(R_b^2 - R_h^2) below the bottom face (R_b the bead's radius, R_h
    the hole's).  The hole is a `sections`-gon whose apothem is R_h (its
    flat sides are the hole's radius), so the rim's edges are at R_h and
    its corners slightly further out; the bead rests on the edges.  It
    touches the whole rim at once: a seat (contact_query in solver.py).

    The knot feature carries the hole it must stay outside of (scene
    format: `hole` {body, point, normal} in the body's frame): the hole's
    centre on the plate's mid-plane, normal toward the bead's side (-z).
    The knot_through monitor (involve/monitors.py) fires when the bead's
    centre crosses that plane.

    The cord is 0.36 mm, rung 1.4's (the saber's), at the ladder's 0.3 mm
    spacing; the bead's radius (0.36 mm) is larger than the spacing, so its
    neighbours lie inside its sphere: the cord's particles do not collide
    with each other, only with bodies, so nothing in the solver sees that.
    The cord in the 1.2 d hole has 0.1 d (36 um) of radial clearance; on
    the axis, under a pull along it, it touches nothing.

    The answer: at 1.2 d the bead holds (stays on its side; the pulled
    run's tension rises to EA (D - gap) / above = overload x hold, at least
    `hold`); at 3 d it passes and the pulled run carries only its weight."""
    os.makedirs(folder, exist_ok=True)
    d = diameter
    r = d / 2
    R_h = hole_d * d / 2
    R_b = bead_d * d / 2
    h = thickness / 2
    if R_h <= r:
        raise ValueError("the cord itself does not fit the hole")
    tm = holed_plate(R_h, radius_out, thickness, sections)
    assert tm.is_watertight and tm.is_volume
    tm.export(os.path.join(folder, "plate.stl"))

    # Rest height of the bead's centre on the rim (if it does not fit).
    z_rest = -(h + math.sqrt(max(R_b ** 2 - R_h ** 2, 0.0)))
    z_bead = z_rest - gap
    # Lengths as whole numbers of spacings, so the bead is a particle on
    # the route exactly (resample spaces particles evenly, ends kept).
    above = round(above / spacing) * spacing
    tail = round(tail / spacing) * spacing
    lean = math.radians(lean_deg)
    u_pull = np.array([math.sin(lean), 0.0, math.cos(lean)])
    p_bead = np.array([0.0, 0.0, z_bead])
    p_end = p_bead + u_pull * above
    p_tail = np.array([0.0, 0.0, z_bead - tail])
    # The route laid straight through the hole must clear its wall by the
    # cord's radius up to the far face (a leaning route through solid is a
    # path_invalid scene, not a test of the knot).
    if (h - z_bead) * math.tan(lean) > R_h - r:
        raise ValueError(f"a {lean_deg} deg lean puts the straight route through the hole's wall")
    stretch = overload * hold * above / EA
    D = gap + stretch
    # Unresisted, the bead's centre ends at z_bead + D; its sphere must
    # clear the far (top) face by a cord radius.
    through = (z_bead + D) - R_b
    if through < h + r:
        raise ValueError(f"the pull would not carry a bead that fits through the plate "
                         f"(its bottom would end at {through * 1e3:.3f} mm, the far face is at {h * 1e3:.3f} mm): "
                         f"lengthen `above`")

    sc = Scene()
    sc.scenario.gravity = [0.0, 0.0, -G]
    sc.scenario.duration = settle + ramp + dwell
    sc.solver.spacing = spacing
    sc.solver.substep = substep
    sc.solver.damping = 100.0           # the rest-length start's sag damped out, as rungs 1.1-1.4
    sc.solver.damping_until = settle
    sc.solver.theta = 1.0               # frictional contact: implicit Euler (rung 1.2, known limitations)
    sc.add_body(name="plate", kind="fixed", mesh="plate.stl", material="plate")
    sc.set_friction("cord", "plate", mu)
    table = [[0.0, 0.0, 0.0, 0.0]] + [[t, *(u_pull * dz)] for t, dz in smooth_ramp(D, settle, ramp)]
    hole = {"body": "plate", "point": [0.0, 0.0, 0.0], "normal": [0.0, 0.0, -1.0]}
    sc.add_cable(name="cable", points=[list(p_end), list(p_bead), list(p_tail)], diameter=d, EA=EA,
                 density=density, material="cord",
                 features=[{"type": "fixed", "s": 0.0, "motion": table},
                           {"type": "knot", "s": above, "diameter": 2 * R_b, "hole": hole}])
    sc.save(os.path.join(folder, "knot.json"))

    w = density * math.pi * r ** 2 * G
    return sc, {"hole_d": hole_d, "bead_d": bead_d, "fits": R_b < R_h, "hold": hold, "overload": overload,
                "T_held": EA * (D - gap) / above, "D": D, "gap": gap, "z_rest": z_rest, "z_bead": z_bead,
                "above": above, "tail": tail, "w": w, "R_b": R_b, "R_h": R_h, "thickness": thickness,
                "settle": settle, "ramp": ramp, "dwell": dwell, "substep": substep, "spacing": spacing,
                "hole_point": np.zeros(3), "hole_normal": np.array([0.0, 0.0, -1.0]), "u_pull": u_pull}


def determinism(folder, bend_deg=60.0, mu=0.3, run=0.1, output_rate=1000.0):
    """Rung 1.7, calibration case 8: the scene run twice.  Rung 1.3's hole
    (hole(): a cord bent over the sharp top edge of a hole in a fixed plate,
    a mass below, the pulled end drawn away) at its steepest bend and
    highest friction, with the steady run cut to `run` s: the cord settles
    on the edge (contacts caught, stuck), the pull loads it until the edge
    lets go (stick -> slip from the reaction), and it slides.  Every path
    that decides a particle's state from a computed value runs - the mesh
    query, speculative entry, the catch, the friction update, the Newton
    passes, the partitioned cable solve - and a fixed body takes the cord's
    reaction through the fixed-order reduction.  That is what makes it the
    case to run twice: a path that is not bit-reproducible flips a contact
    decision somewhere in its 4000 substeps and the trajectories part.

    The scene is written once, with the trajectory's frame rate in
    `scenario.output_rate`; every run, in this process or another, loads
    the same file (Scene.load), so they start from identical bits.

    The answer is not a number: the runs must agree to the bit.  It
    carries the frame layout (frames, substeps per frame) derived from the
    scene."""
    sc, ans = hole(folder, mu=mu, bend_deg=bend_deg, run=run)
    sc.scenario.output_rate = output_rate
    path = sc.save(os.path.join(folder, "determinism.json"))
    dt = sc.solver.substep
    every = int(round(1.0 / (output_rate * dt)))
    if abs(every * dt * output_rate - 1.0) > 1e-9:
        raise ValueError("the output interval must be a whole number of substeps")
    frames = int(round(sc.scenario.duration / (every * dt)))
    return sc, dict(ans, path=path, every=every, frames=frames)
