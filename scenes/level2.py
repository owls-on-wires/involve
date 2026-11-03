"""Level 2 of the test ladder: a cable and a moving body.  Each generator
writes its meshes and the scene JSON into `folder` (meshes are generated
with trimesh, never typed) and returns (scene, answer): the answer is
computed from the scene's own parameters."""

import math
import os

import numpy as np

from involve import Scene
from involve.solver import COUPLING_LIMIT
from level1 import G, _rotation_between, pulley_cylinder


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


def revolve(profile, sections):
    """A solid of revolution about z, in its own frame: `profile` a closed
    loop of (r, z) points, every r > 0 (the solid has a bore on its axis),
    swept as a regular `sections`-gon whose FLAT sides are at each r (its
    apothem is r, as level1.holed_plate's hole: a bead resting on a bore's
    rim rests on its flats, at the radius the scene names).  Built face by
    face - each profile edge a strip of quads round the axis - so it needs no
    polygon or boolean library; returned as a trimesh with its winding fixed
    (the caller checks it is watertight)."""
    import trimesh
    prof = np.asarray(profile, float)
    m = len(prof)
    a = (np.arange(sections) + 0.5) * 2 * math.pi / sections
    scale = 1.0 / math.cos(math.pi / sections)           # circumradius from the apothem
    V = np.concatenate([np.stack([r * scale * np.cos(a), r * scale * np.sin(a), np.full(sections, z)], axis=1)
                        for r, z in prof])
    F = []
    for k in range(m):
        k2 = (k + 1) % m
        for j in range(sections):
            j2 = (j + 1) % sections
            p, q, s, t = k * sections + j, k2 * sections + j, k2 * sections + j2, k * sections + j2
            F += [[p, q, s], [p, s, t]]
    tm = trimesh.Trimesh(vertices=V, faces=np.array(F), process=True)
    trimesh.repair.fix_normals(tm)
    return tm


def bobbin(radius_out, height, radius_neck, neck, radius_bore, sections):
    """Rung 2.3's body: a round block with a stepped through-hole on its
    axis - a narrow NECK of radius `radius_neck` down `neck` from the top
    face (z = 0), then a wide counterbore of `radius_bore` down to the
    bottom face (z = -height).  A cord threaded down the neck with a knot
    bead below it hangs the block by the neck's bottom rim (the shoulder):
    the bead sits in the counterbore, so the block's centre of mass, near
    its middle, hangs BELOW the bead.  Why not a plain plate with a hole:
    hung by a bead under its bottom face, a plate's centre of mass is above
    the point it hangs from - an inverted pendulum about the bead, which
    the cord in the hole would have to hold upright."""
    prof = [(radius_neck, 0.0), (radius_out, 0.0), (radius_out, -height), (radius_bore, -height),
            (radius_bore, -neck), (radius_neck, -neck)]
    return revolve(prof, sections)


def hang(folder, mass_density=7850.0, radius_out=8e-3, height=16e-3, neck=1e-3, radius_bore=3e-3,
         hole_d=1.2, bead_d=2.0, mu=0.1, diameter=0.36e-3, EA=6000.0, density=485.0, length=0.1, tail=3e-3,
         lean_deg=2.0, gap=0.0, sections=64, spacing=0.3e-3, substep=5e-4, settle=1.5, run=10.0,
         check_coupling=True):
    """Rung 2.3: a FREE body hanging from a cable by a knot bead in its hole.
    The body is a steel `bobbin` (density `mass_density`: its mass, centre
    of mass and inertia come from the mesh): a round block with a neck of
    `hole_d` cord diameters down from its top face into a wide counterbore.
    The cord - rung 2.2's Spectra-like 0.36 mm, EA 6 kN, at the ladder's
    0.3 mm spacing - runs from a FIXED particle at its top (the world
    origin) `length` down through the neck to a knot bead of `bead_d` x d
    (rung 1.5's 2d bead against its 1.2d hole), with a short free `tail`
    below the bead hanging in the counterbore.  Nothing else: no pin, no
    joint, no body-body contact.  The body hangs because the bead does not
    fit the neck; the seat (solver.py, rung 1.5) is the only thing that can
    transmit the weight.

    Start.  The cord is laid straight at its rest length, leaning
    `lean_deg` from the vertical in the x-z plane, and the body is laid
    along it (its axis on the cord) `gap` above where its shoulder would
    rest on the bead - at the default 0, on the bead.  The cord then carries
    nothing, so the body starts its stretch (3.6 um) above where it hangs:
    the run starts with the body dropping onto the cord, bouncing on it,
    and the whole thing swinging from the fixed end as a pendulum, the body
    pivoting on the bead.  (A start below the rest height would need the
    cord laid stretched, and a scene's polyline is its rest length.  A gap
    drops the body onto a cord that its bounce takes slack again: 20 um
    survives, 50 - 100 um does not - INVOLVE-GOAL.md, known limitations.)

    The substep, 0.5 ms, keeps the explicit coupling of the body to the
    cord (solver.py step 5) inside its bound: the body's bounce on the
    cord's EA / length runs at omega dt = sqrt(EA / length / m) x substep,
    0.83 at the defaults, and the coupling diverges from ~1.75 (solver.py
    COUPLING_LIMIT: a 3.7 g aluminium body at 0.5 ms, omega dt 2.0, threw its
    cord to 1e4 N within 12 ms and fell - rung 2.3's review).  So the scene
    raises if omega dt is not under COUPLING_LIMIT (the solver raises
    CouplingUnstable at the same limit; `check_coupling` False builds the
    scene anyway, for the test that the solver's guard fires).  The swing
    moves a particle ~17 um a substep, a tenth of the cord's radius.  Velocity
    damping (`damping_until` = `settle`) brings it to rest; then it runs
    `run` s undamped.  The damping coefficient is twice the swing's angular
    frequency (critical for the slowest mode, the pendulum; the bounce, on
    the cord's ~1 kHz axial spring, is underdamped at the same rate and also
    damped by the implicit cable solve).

    Why the lean is small: the cord leaves the neck's top through 36 um of
    radial clearance (1.2d on d), so the cord and the body's axis may part
    by (R_h - r) / neck, ~2 deg, before the cord touches the neck's top edge.
    The swing starts with them aligned and the double pendulum's fast mode
    (the body rocking on the bead) carries only a fraction of the lean.

    The answer, derived (all from the parameters and the mesh):
    - the tension just above the knot is the weight of everything below
      it: the body (m g) plus the cord from the bead down - the bead's
      particle and the tail, lam (tail + spacing / 2) g, 1e-6 of m g here;
      just below the knot, the tail's weight less its first half segment,
      lam (tail - spacing / 2) g: ~0.
    - the cord from the fixed end to the bead, of rest length `length`,
      stretches to length + (T_b length + lam g length^2 / 2) / EA, T_b the
      tension just above the bead (the cord's own weight adds the second
      term: its tension grows by lam g per metre upward).
    - the body hangs with its centre of mass straight below the bead's
      centre, by the seat's depth sqrt(R_b^2 - R_h^2) under the shoulder
      plus the shoulder's height over the centre of mass (the bead touches
      the neck's rim: rung 1.5's rest position).
    So the body's centre of mass rests at z = -(stretched length) - that
    distance, straight below the fixed end."""
    import trimesh  # noqa: F401  (revolve builds with it)
    os.makedirs(folder, exist_ok=True)
    d = diameter
    r = d / 2
    R_h = hole_d * d / 2
    R_b = bead_d * d / 2
    if R_b <= R_h:
        raise ValueError("the bead fits the neck: nothing would hang the body")
    if radius_bore < R_b + r:
        raise ValueError("the counterbore must clear the bead")
    tm = bobbin(radius_out, height, R_h, neck, radius_bore, sections)
    assert tm.is_watertight and tm.is_volume
    tm.export(os.path.join(folder, "bobbin.stl"))
    tm.density = mass_density
    m_body = float(tm.mass)
    com = np.asarray(tm.center_mass, float)          # body frame: on the axis, below the top face
    # The bead's centre at rest, body frame: on the axis, the seat's depth
    # below the shoulder (z = -neck).
    seat = np.array([0.0, 0.0, -neck - math.sqrt(R_b ** 2 - R_h ** 2)])
    hang_arm = float(np.linalg.norm(seat - com))     # bead centre to centre of mass
    if com[2] >= seat[2]:
        raise ValueError("the centre of mass is above the bead: it would not hang")
    if seat[2] - tail < -height + r:
        raise ValueError("the tail would reach out of the counterbore")
    # whole spacings, so the bead is a particle exactly (resample keeps the ends)
    length = round(length / spacing) * spacing
    tail = round(tail / spacing) * spacing

    lean = math.radians(lean_deg)
    u = np.array([math.sin(lean), 0.0, -math.cos(lean)])      # down the cord
    p_top = np.zeros(3)
    p_bead = p_top + u * length
    p_tail = p_bead + u * tail
    # The body: its axis (+z) along -u, up the cord; the seat point `gap`
    # up the cord from the bead.
    q = list(_rotation_between([0.0, 0.0, 1.0], -u))
    Rq = _quat_matrix(q)
    position = p_bead - u * gap - Rq @ seat

    # The explicit coupling's bound (above): the body's bounce on the cord
    # from the fixed end to the bead.
    omega_dt = math.sqrt(EA / length / m_body) * substep
    if check_coupling and omega_dt >= COUPLING_LIMIT:
        raise ValueError(f"omega dt = {omega_dt:.3f} of the {m_body * 1e3:.2f} g body on its cord is not under the "
                         f"coupling limit {COUPLING_LIMIT}: a substep under {substep * COUPLING_LIMIT / omega_dt:.3e} s")

    lam = density * math.pi * r ** 2
    # the slowest mode: the pendulum, cord plus the body hung below the bead
    # (a point mass at the cord's end plus the arm: the simple pendulum of
    # the whole length is within a few % and only sets the damping)
    w_swing = math.sqrt(G / (length + hang_arm))
    damping = 2.0 * w_swing

    sc = Scene()
    sc.scenario.gravity = [0.0, 0.0, -G]
    sc.scenario.duration = settle + run
    sc.solver.spacing = spacing
    sc.solver.substep = substep
    sc.solver.theta = 1.0            # a cord that can touch a body: implicit Euler (known limitations)
    sc.solver.damping = damping
    sc.solver.damping_until = settle
    sc.add_body(name="bobbin", kind="free", mesh="bobbin.stl", material="steel", density=mass_density,
                position=list(position), quaternion=q)
    sc.set_friction("cord", "steel", mu)
    hole = {"body": "bobbin", "point": [0.0, 0.0, -neck / 2], "normal": [0.0, 0.0, -1.0]}
    sc.add_cable(name="cable", points=[list(p_top), list(p_bead), list(p_tail)], diameter=d, EA=EA,
                 density=density, material="cord",
                 features=[{"type": "fixed", "s": 0.0},
                           {"type": "knot", "s": length, "diameter": 2 * R_b, "hole": hole}])
    sc.save(os.path.join(folder, "hang.json"))

    T_above = (m_body + lam * (tail + spacing / 2)) * G
    T_below = lam * (tail - spacing / 2) * G
    stretched = length + (T_above * length + lam * G * length ** 2 / 2) / EA
    z_com = -stretched - hang_arm
    return sc, {"m_body": m_body, "W": m_body * G, "T_above": T_above, "T_below": T_below, "lam": lam,
                "length": length, "stretched": stretched, "stretch": stretched - length, "hang_arm": hang_arm,
                "com_rest": np.array([0.0, 0.0, z_com]), "seat": seat, "com": com, "R_b": R_b, "R_h": R_h,
                "neck": neck, "settle": settle, "run": run, "substep": substep, "spacing": spacing,
                "damping": damping, "w_swing": w_swing, "EA": EA, "gap": gap, "lean_deg": lean_deg,
                "f_bounce": math.sqrt(EA / length / m_body) / (2 * math.pi), "omega_dt": omega_dt}


def _quat_matrix(q):
    x, y, z, w = q
    return np.array([[1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
                     [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
                     [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)]])
