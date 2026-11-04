"""Level 0 of the test ladder: the integrator and the primitives.  Each
function returns a Scene and the analytic answer the test compares with."""

import math

import numpy as np
from scipy.optimize import brentq

from involve import Scene

G = 9.81


def catenary(span=1.0, length=1.2, diameter=1e-3, density=1000.0, EA=1e5, spacing=5e-3):
    """Rung 0.1: a cable hung between two points.  Returns (scene, answer)
    with the catenary parameter a, the sag and the horizontal tension."""
    sc = Scene()
    sc.scenario.gravity = [0.0, 0.0, -G]
    sc.scenario.duration = 6.0
    sc.solver.spacing = spacing
    sc.solver.substep = 2e-4
    sc.solver.damping = 4.0
    # Start as a shallow V so the solver has to find the shape.
    xs = np.linspace(0.0, span, 41)
    sag0 = math.sqrt((length / 2) ** 2 - (span / 2) ** 2)
    zs = -sag0 * (1 - np.abs(xs - span / 2) / (span / 2))
    pts = [[float(x), 0.0, float(z)] for x, z in zip(xs, zs)]
    sc.add_cable(name="cable", points=pts, diameter=diameter, EA=EA, density=density, material="cord",
                 features=[{"type": "fixed", "s": 0.0}, {"type": "fixed", "s": length}])
    a = brentq(lambda a: 2 * a * math.sinh(span / (2 * a)) - length, 1e-3, 100.0)
    w = density * math.pi * diameter ** 2 / 4 * G           # weight per length
    answer = {"a": a, "sag": a * (math.cosh(span / (2 * a)) - 1), "H": w * a,
              "shape": lambda x: a * (math.cosh((x - span / 2) / a) - math.cosh(span / (2 * a)))}
    return sc, answer


def pendulum(length=0.5, mass=0.1, theta0_deg=5.0, swings=20):
    """Rung 0.2: a mass on a light cable.  Period with the amplitude correction."""
    sc = Scene()
    sc.scenario.gravity = [0.0, 0.0, -G]
    T = 2 * math.pi * math.sqrt(length / G) * (1 + math.radians(theta0_deg) ** 2 / 16)
    sc.scenario.duration = swings * T
    sc.solver.spacing = 0.05
    sc.solver.substep = 1e-4
    th = math.radians(theta0_deg)
    tip = [length * math.sin(th), 0.0, -length * math.cos(th)]
    sc.add_cable(name="cable", points=[[0.0, 0.0, 0.0], tip], diameter=5e-4, EA=1e4, density=10.0, material="cord",
                 features=[{"type": "fixed", "s": 0.0}, {"type": "mass", "s": length, "mass": mass}])
    return sc, {"period": T, "theta0": th, "length": length}


def tumble(duration=10.0):
    """Rung 0.3: a free body spun about its intermediate axis, no gravity."""
    sc = Scene()
    sc.scenario.gravity = [0.0, 0.0, 0.0]
    sc.scenario.duration = duration
    sc.solver.substep = 1e-4
    I = [[1e-3, 0, 0], [0, 2e-3, 0], [0, 0, 3e-3]]
    sc.add_body(name="body", kind="free", mass=0.5, com=[0, 0, 0], inertia=I)
    return sc, {"I": np.diag([1e-3, 2e-3, 3e-3]), "w0": np.array([0.01, 5.0, 0.01])}


def incline(theta_deg, mu=0.3, duration=1.0, size=0.05):
    """Rung 0.4: a block on a plane tilted by theta (gravity is tilted
    instead).  Returns (scene, sliding acceleration or 0)."""
    sc = Scene()
    th = math.radians(theta_deg)
    sc.scenario.gravity = [G * math.sin(th), 0.0, -G * math.cos(th)]
    sc.scenario.duration = duration
    sc.solver.substep = 1e-4
    # Normal Gauss-Seidel sweeps over the block's samples.  Friction is solved
    # once per substep per body pair after them (the solver's patch friction),
    # so its limit mu x N is the face's whole normal load however the sweeps
    # shared it: the threshold is sharp, not a matter of more iterations.
    sc.solver.iterations = 8
    sc.set_friction("plane", "block", mu)
    sc.add_body(name="plane", kind="fixed", mesh="plane.stl", material="plane", position=[0, 0, -0.025])
    sc.add_body(name="block", kind="free", mesh="block.stl", material="block", density=1000.0,
                position=[0, 0, size / 2], samples=size / 4)
    slides = math.tan(th) > mu
    a = G * (math.sin(th) - mu * math.cos(th)) if slides else 0.0
    return sc, {"slides": slides, "a": a}


def write_incline_meshes(folder, size=0.05):
    import trimesh
    trimesh.creation.box((2.0, 2.0, 0.05)).export(f"{folder}/plane.stl")
    trimesh.creation.box((size, size, size)).export(f"{folder}/block.stl")


def hanging_mass(length=1.0, mass=1.0, EA=6000.0, diameter=0.36e-3, density=485.0, spacing=3e-4):
    """Rung 0.5: a cable hung with a mass; strain = F / EA.  At the defaults
    the particles weigh 15 ug (Spectra at 0.3 mm) against a 1 kg load."""
    sc = Scene()
    sc.scenario.gravity = [0.0, 0.0, -G]
    sc.scenario.duration = 0.5
    sc.solver.spacing = spacing
    sc.solver.substep = 1e-4
    sc.solver.damping = 20.0
    sc.add_cable(name="cable", points=[[0.0, 0.0, 0.0], [0.0, 0.0, -length]], diameter=diameter, EA=EA,
                 density=density, material="cord",
                 features=[{"type": "fixed", "s": 0.0}, {"type": "mass", "s": length, "mass": mass}])
    cord_weight = density * math.pi * diameter ** 2 / 4 * length * G
    return sc, {"strain": mass * G / EA, "length": length, "F": mass * G, "cord_weight": cord_weight}


def slack_cord(length=0.1, slack=1e-3, EA=6000.0, diameter=0.36e-3, density=485.0, spacing=3e-4, speed=0.02,
               hold=5e-3, pull=1.5, substep=1e-4, output_rate=1000.0):
    """Rung P.4: a cord laid SLACK (Cable.slack) hung between two fixed
    points.  Laid straight down from a fixed top end to a fixed bottom end
    `length` below it, its rest length `slack` longer than that.  The
    bottom end is held still for `hold`, then moved straight down at
    `speed` (a prescribed motion table) until the ends have separated by
    `pull` x slack more than laid.

    The answer.  The cord can carry nothing while it is longer than the
    distance between its ends, so every segment is under slack_tension
    until the ends have separated by `slack` (the bottom end has moved
    that far, at t_taut = hold + slack / speed).  After that, quasi-static
    (the cord's axial wave crosses it in length / sqrt(EA / lam) = 12 us,
    a tenth of a substep): with the ends `sep` apart and the rest length
    L = length + slack, sum l0_i (1 + T_i / EA) = sep, and the cord's own
    weight adds lam0 g (z_i - z_bottom) up it (lam0 its mass per rest
    length), so T_i = T_b + lam0 g h_i with T_b = (EA (sep - L) - lam0 g
    sum l0_i h_i) / L - the mean tension (weighted by rest length) is
    EA (sep - L) / L, the strain's, exactly.  The weight's share either side
    of the mean is lam0 g length / 2 (2.4e-5 N at the defaults, against
    the 30 N the cord ends at).  Gravity along the cord (-z)."""
    sc = Scene()
    sc.scenario.gravity = [0.0, 0.0, -G]
    T_end = hold + pull * slack / speed
    sc.scenario.duration = T_end
    sc.scenario.output_rate = output_rate
    sc.solver.spacing = spacing
    sc.solver.substep = substep
    # Implicit Euler: in the substep the cord comes taut its last
    # nanometres of slack are not taken up evenly along it (some segments
    # still slack, the rest carrying 8 % over the mean), and the cord's
    # axial modes (24 us, a quarter of the substep) are not resolved; the
    # trapezoidal rule (0.5), undamped, rang with that unevenness for ~50
    # substeps, implicit Euler settles it within one (rung P.4).
    sc.solver.theta = 1.0
    table = [[0.0, 0.0, 0.0, 0.0], [hold, 0.0, 0.0, 0.0], [T_end, 0.0, 0.0, -speed * (T_end - hold)],
             [T_end + 1.0, 0.0, 0.0, -speed * (T_end - hold)]]
    sc.add_cable(name="cable", points=[[0.0, 0.0, 0.0], [0.0, 0.0, -length]], diameter=diameter, EA=EA,
                 density=density, material="cord", slack=slack,
                 features=[{"type": "fixed", "s": 0.0}, {"type": "fixed", "s": length, "motion": table}])
    lam0 = density * math.pi * diameter ** 2 / 4
    return sc, {"length": length, "slack": slack, "rest": length + slack, "EA": EA, "lam0": lam0, "g": G,
                "speed": speed, "hold": hold, "t_taut": hold + slack / speed, "T_end": T_end, "table": table,
                "spacing": spacing, "substep": substep}
