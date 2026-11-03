"""Level 1 of the test ladder: a cable and a fixed body.  Each generator
writes its meshes and the scene JSON into `folder` (meshes are generated
here with trimesh, never typed) and returns (scene, answer): the answer is
computed from the scene's own parameters."""

import math
import os

import numpy as np
from scipy.optimize import brentq

from involve import Scene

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
