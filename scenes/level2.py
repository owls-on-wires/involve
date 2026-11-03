"""Level 2 of the test ladder: a cable and a moving body.  Each generator
writes its meshes and the scene JSON into `folder` (meshes are generated
with trimesh, never typed) and returns (scene, answer): the answer is
computed from the scene's own parameters."""

import math
import os

import numpy as np

from involve import Scene
from level1 import G, pulley_cylinder


def atwood(folder, m1=0.12, m2=0.10, radius=0.02, drop=0.3, diameter=1e-3, EA=1e4, density=970.0,
           spacing=1e-3, sections=4096, settle=0.3, run=0.4, substep=1e-4, theta=None):
    """Rung 2.1: the Atwood machine.  Rung 1.1's frictionless FIXED cylinder
    (axis along y, centre at the origin; pulley_cylinder), the cord laid over
    its top half and hanging straight down both sides from the horizontal
    tangent points, `drop` below the axis on each: point masses m1 on the -x
    end, m2 on the +x end (cable `mass` features).  Nothing is held: no
    fixed particle, no pin, no motion table.  The cord is kept on the
    cylinder by its own tension and moves over it because m1 > m2.

    Timeline: `settle` s with velocity damping (the cord starts at rest
    length, so both masses would otherwise bounce on it for the whole run),
    then `run` s undamped.  The damping is a velocity decay, c m v on every
    particle; with it the machine runs at the terminal speed a / c with the
    masses' tension exactly the Atwood one (m1 (g - c v) = T = m2 (g + c v)
    gives c v = a), so switching it off changes no force in the cord and
    starts nothing ringing: the machine just begins to accelerate.

    The answer, derived for this cord.  The ladder's a = g (m1 - m2) /
    (m1 + m2) and T = 2 m1 m2 g / (m1 + m2) are for a massless cord; this
    one weighs lam = density x area per metre (7.6e-4 kg/m at the defaults,
    0.5 g over the route), and both its inertia and its weight are kept:
    with L1, L2 the hanging lengths below the axis (the tangent height),

        M a = g (m1 - m2) + lam g (L1 - L2),    M = m1 + m2 + lam L_cord,

    (the weight of any piece of cord pulls it along itself by lam g times
    the drop between its ends; over the whole cord that is lam g (z2 - z1),
    and the frictionless wrap passes it on), so a is not constant: L1 - L2
    grows by twice the travel and a with it, ~0.4 % over the run here.  The
    tension at height z on the straight runs is the weight less the inertia
    of what hangs below:

        T1(z) = (m1 + lam (z - z1)) (g - a),   T2(z) = (m2 + lam (z - z2)) (g + a).

    Both reduce to the ladder's formulae at lam = 0; the test computes them
    from the measured hanging lengths.  The cord's stretch under the
    tension, ~1e-4, is left out of the kinematics: it changes with the
    travel only through lam (as in rung 1.1, ~1e-7 of the travel)."""
    os.makedirs(folder, exist_ok=True)
    r = diameter / 2
    Rc = radius + r                         # particle centres ride at the cylinder radius plus the cable's
    q = pulley_cylinder(folder, radius, diameter, sections)

    sc = Scene()
    sc.scenario.gravity = [0.0, 0.0, -G]
    sc.scenario.duration = settle + run
    sc.solver.spacing = spacing
    sc.solver.substep = substep
    if theta is not None:               # None: the solver's default (0.5, trapezoidal)
        sc.solver.theta = theta
    # Settle damping as rung 1.1's (100 /s damps the cord-and-masses axial
    # mode, ~85 Hz here, by e^-15 in 0.3 s).  It also damps the rigid
    # motion, which is why the machine leaves the settle at the terminal
    # speed a / c (9 mm/s) rather than at rest; the fit takes that start
    # speed as a free parameter.
    sc.solver.damping = 100.0
    sc.solver.damping_until = settle
    sc.add_body(name="cylinder", kind="fixed", mesh="cylinder.stl", material="cylinder", quaternion=q)
    # no friction pair: cord on cylinder is mu = 0

    arc = [[-Rc * math.cos(a), 0.0, Rc * math.sin(a)] for a in np.linspace(0.0, math.pi, 721)]
    pts = [[-Rc, 0.0, -drop]] + arc + [[Rc, 0.0, -drop]]
    length = 2 * drop + math.pi * Rc
    sc.add_cable(name="cable", points=pts, diameter=diameter, EA=EA, density=density, material="cord",
                 features=[{"type": "mass", "s": 0.0, "mass": m1},
                           {"type": "mass", "s": length, "mass": m2}])
    sc.save(os.path.join(folder, "atwood.json"))

    lam = density * math.pi * r ** 2
    M = m1 + m2 + lam * length
    # The cord-and-masses axial mode: the two masses on the cord as a
    # spring EA / length (the cord's own mass is 0.2 % of theirs).
    f_axial = math.sqrt(EA / length * (m1 + m2) / (m1 * m2)) / (2 * math.pi)
    return sc, {"m1": m1, "m2": m2, "lam": lam, "M": M, "g": G, "length": length,
                "a_ideal": G * (m1 - m2) / (m1 + m2), "T_ideal": 2 * m1 * m2 * G / (m1 + m2),
                "settle": settle, "run": run, "substep": substep, "radius": radius, "Rc": Rc,
                "f_axial": f_axial}



def atwood_light(folder, m1=0.1, m2=0.09):
    """Rung 2.2: rung 2.1 at the 1e6 mass ratio.  The same machine (the
    same cylinder, drop, settle and run) with m1 = 100 g, m2 = 90 g (a =
    g / 19, 0.52 m/s^2: about 0.2 m/s by the end of the run) on a
    Spectra-like cord at rung 0.5's parameters: 0.36 mm diameter, density
    485 kg/m^3, EA 6 kN, at 0.3 mm spacing - 15 ug a particle (lam x
    spacing), 6.7e6 times lighter than m1, 2212 particles over the route.

    theta = 1 (implicit Euler), as the frictional rungs 1.2 - 1.4 run.  At
    the solver's default trapezoidal 0.5 this cord blows up during the
    settle, frictionless as it is: the particle at the tangent point where
    the cord leaves the cylinder (the cylinder falls away from a vertical
    run as z^2 / 2R, 4 nm at 0.4 mm below the tangent) is released and
    caught again every few substeps with almost no reaction either way, and
    each switch kicks it sideways; the trapezoidal rule does not damp the
    15 ug particle's transverse mode on its 3 kN/m of geometric stiffness
    (omega dt ~ 60), the kicks grew (0.05 -> 0.12 m/s at that particle by
    90 ms), and at 0.1 s the cord blew up (1e5 N).  Rung 2.1's 0.76 mg
    particles, 50 times heavier, do not.  Implicit Euler's damping takes
    nothing from the measures here: a uniformly accelerated machine is
    integrated exactly, and only the axial ringing is damped (INVOLVE-GOAL.md,
    known limitations).  At 0.75 the run was stable over the 0.2 s tried."""
    return atwood(folder, m1=m1, m2=m2, diameter=0.36e-3, density=485.0, EA=6000.0, spacing=3e-4,
                  theta=1.0)

def atwood_accel(ans, L1, L2):
    """The derived acceleration (m1's side down) for hanging lengths L1, L2
    below the axis (atwood's docstring)."""
    return (ans["g"] * (ans["m1"] - ans["m2"]) + ans["lam"] * ans["g"] * (L1 - L2)) / ans["M"]


def atwood_travel(ans, L1_0, L2_0, v0, t):
    """The derived travel of m1 downward from hanging lengths L1_0, L2_0 and
    speed v0 at t = 0: M x'' = g (m1 - m2) + lam g (L1_0 - L2_0 + 2 x) is
    linear, x = -A / w^2 + (A / w^2) cosh(w t) + (v0 / w) sinh(w t), with
    A the acceleration at x = 0 and w^2 = 2 lam g / M."""
    A = atwood_accel(ans, L1_0, L2_0)
    w = math.sqrt(2 * ans["lam"] * ans["g"] / ans["M"])
    t = np.asarray(t, float)
    return (A / w ** 2) * (np.cosh(w * t) - 1.0) + (v0 / w) * np.sinh(w * t)
