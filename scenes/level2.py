"""Level 2 of the test ladder: a cable and a moving body.  Each generator
writes its meshes and the scene JSON into `folder` (meshes are generated
with trimesh, never typed) and returns (scene, answer): the answer is
computed from the scene's own parameters."""

import math
import os

import numpy as np

from involve import Scene
from involve.meshing import groove_profile, grooved_revolve, revolve  # noqa: F401 (moved there, rung P.2)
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
         check_coupling=True, adaptive=None, output_rate=None):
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

    `adaptive` (rung P.7): an omega dt target turns on the solver's adaptive
    substep (solver.adaptive {omega_dt}), and `substep` is then only its
    ceiling: each output interval (1 / `output_rate`, if given) runs at
    the substep the coupling guard's omega asks for at the interval's
    start.  The scene's check is then the target's (it must be under
    COUPLING_LIMIT), and the answer carries the bounce's omega and the
    substep that target asks of it, `dt_adaptive` = target / omega.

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
    omega = math.sqrt(EA / length / m_body)
    omega_dt = omega * substep
    if adaptive is not None and adaptive >= COUPLING_LIMIT:
        raise ValueError(f"the adaptive target omega dt {adaptive} is not under the coupling limit {COUPLING_LIMIT}")
    if check_coupling and adaptive is None and omega_dt >= COUPLING_LIMIT:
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
    if adaptive is not None:
        sc.solver.adaptive = {"omega_dt": adaptive}
    if output_rate is not None:
        sc.scenario.output_rate = output_rate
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
                "f_bounce": omega / (2 * math.pi), "omega_dt": omega_dt, "omega": omega,
                "adaptive": adaptive, "dt_adaptive": None if adaptive is None else adaptive / omega}


def _quat_matrix(q):
    x, y, z, w = q
    return np.array([[1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
                     [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
                     [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)]])


def clear_of_profile(rows, pitch, c, dist, passes=50):
    """Move the cross-section point c = (radius, zeta) out of the groove
    profile `rows` (groove_profile: one period, repeated a period either
    side here, as polylines are in the mesh) until it is at least `dist`
    from every segment: each pass moves it straight away from the closest
    point by what it lacks.  In a V (the faceted groove's bottom: an even
    number of arc segments puts a vertex there) the passes converge on the
    point equidistant from both facets."""
    P = np.array([(rr, zz + k * pitch) for k in (-1, 0, 1) for rr, zz in rows] + [(rows[0][0], rows[0][1] + 2 * pitch)])
    A, B = P[:-1], P[1:]
    c = np.asarray(c, float).copy()
    for _ in range(passes):
        AB = B - A
        t = np.clip(np.einsum("ij,ij->i", c - A, AB) / np.maximum(np.einsum("ij,ij->i", AB, AB), 1e-30), 0.0, 1.0)
        Cp = A + AB * t[:, None]
        dv = c - Cp
        dd = np.linalg.norm(dv, axis=1)
        i = int(np.argmin(dd))
        if dd[i] >= dist * (1 - 1e-12):
            break
        c = c + dv[i] / dd[i] * (dist - dd[i])
    return c


def clear_of_profile_many(rows, pitch, C, dist, passes=50):
    """clear_of_profile for an (N, 2) array of cross-section points at once
    (the taut lay moves a few hundred points a few thousand times)."""
    P = np.array([(rr, zz + k * pitch) for k in (-1, 0, 1) for rr, zz in rows] + [(rows[0][0], rows[0][1] + 2 * pitch)])
    A, B = P[:-1], P[1:]
    AB = B - A
    ab2 = np.maximum(np.einsum("ij,ij->i", AB, AB), 1e-30)
    C = np.array(C, float)
    # A point inside the drum is not near the profile at all, so it would
    # pass as clear: first lift whatever is under the surface onto it
    # (the profile's radius is single-valued in zeta: a round groove
    # shallower than its radius).
    zs = P[:, 1]
    r_surf = np.interp(C[:, 1] - np.floor(C[:, 1] / pitch + 0.5) * pitch, zs, P[:, 0])
    C[:, 0] = np.maximum(C[:, 0], r_surf)
    for _ in range(passes):
        # each point's offset from its own period: the profile repeats every pitch
        sh = np.round(C[:, 1] / pitch) * pitch
        c = C - np.stack([np.zeros(len(C)), sh], axis=1)
        t = np.clip(np.einsum("nij,ij->ni", c[:, None, :] - A[None], AB) / ab2, 0.0, 1.0)
        dv = c[:, None, :] - (A[None] + AB[None] * t[..., None])
        dd = np.linalg.norm(dv, axis=2)
        i = np.argmin(dd, axis=1)
        dmin = dd[np.arange(len(C)), i]
        lack = dmin < dist * (1 - 1e-12)
        if not lack.any():
            break
        n = dv[np.arange(len(C)), i] / np.maximum(dmin, 1e-30)[:, None]
        C = C + np.where(lack[:, None], n * (dist - dmin)[:, None], 0.0)
    return C


def taut_lay(points, to_section, from_section, rows, pitch, dist, iters=2000, step=0.5):
    """Relax the polyline `points` (its two ends held) to a taut cord
    clear of the groove: each pass moves every interior point along the
    gradient of the polyline's length (the sum of the unit vectors to its
    neighbours, the net pull a uniformly tensioned cord puts on it), a
    fraction of its shorter segment, then pushes it `dist` clear of the
    profile in the helix's cross-section.  The result is the shortest
    path between its ends clear of the (periodic) grooved surface: a cord
    laid this way is in equilibrium under any uniform tension with no
    friction needed, so the first substep finds nothing to straighten
    (rung 2.4: the climb laid by hand, round the floor and over the
    crest's corner, straightened by 4 um in the first substep, the run to
    the load lost 90 % of the tension it was laid at, and the cord blew up
    within 5 ms).  The profile repeats along the helix without end, so the
    result means what it says only inside the drum's grooved zone: at a
    fleet the groove cannot hold, the path runs over crests past the
    zone (rung 2.4's fleet_critical asks only whether it leaves its
    groove)."""
    X = np.array(points, float)
    # Coarse to fine: a string of n points relaxed point by point needs ~n^2
    # passes to lose its long bends, so the cord is relaxed at 24 points,
    # then each refinement only has its short bends left to lose.
    n_final = len(X)
    cum = np.r_[0.0, np.cumsum(np.linalg.norm(np.diff(X, axis=0), axis=1))]
    n = 24
    X = np.stack([np.interp(np.linspace(0, cum[-1], n), cum, X[:, k]) for k in range(3)], axis=1)
    while True:
        X = _relax(X, to_section, from_section, rows, pitch, dist, iters, step)
        if n == n_final:
            return X
        n = min(2 * n, n_final)
        cum = np.r_[0.0, np.cumsum(np.linalg.norm(np.diff(X, axis=0), axis=1))]
        X = np.stack([np.interp(np.linspace(0, cum[-1], n), cum, X[:, k]) for k in range(3)], axis=1)
        X[1:-1] = from_section(X[1:-1], clear_of_profile_many(rows, pitch, to_section(X[1:-1]), dist))


def _relax(X, to_section, from_section, rows, pitch, dist, iters, step):
    """taut_lay's passes at one resolution."""
    X = X.copy()
    for _ in range(iters):
        d_next = X[2:] - X[1:-1]
        d_prev = X[:-2] - X[1:-1]
        l_next = np.linalg.norm(d_next, axis=1)
        l_prev = np.linalg.norm(d_prev, axis=1)
        g = d_next / l_next[:, None] + d_prev / l_prev[:, None]
        X[1:-1] += step * np.minimum(l_next, l_prev)[:, None] * g
        # even out the spacing along the cord, or the points bunch where
        # the cord turns (a move along the cord changes no length)
        cum = np.r_[0.0, np.cumsum(np.linalg.norm(np.diff(X, axis=0), axis=1))]
        want = np.linspace(0.0, cum[-1], len(X))
        for k in range(3):
            X[1:-1, k] = np.interp(want[1:-1], cum, X[:, k])
        X[1:-1] = from_section(X[1:-1], clear_of_profile_many(rows, pitch, to_section(X[1:-1]), dist, passes=4))
    return X


def grooved_drum(r_w, pitch, groove_radius, groove_depth, diameter, turns, sections=1024, arc_segments=16,
                 plain=2, plain_top=None):
    """(Now one call of involve.meshing.grooved_revolve, which it was
    generalised into at rung P.2: one zone, flat ends fanned to the axis.)
    A drum with one single-start, right-handed helical groove of `turns`
    whole turns (rung 2.4), as a watertight trimesh in its own frame: axis
    along z through the origin.  The groove's resting cord centre (the
    winding radius `r_w`) runs along

        H(psi) = (r_w cos psi, r_w sin psi, z0 + pitch psi / 2 pi),  psi in [0, 2 pi turns],

    with z0 = 0: the groove starts at angle 0 (the +x axis), z = 0, and ends
    a whole number of turns up at the same angle, both ends cut square
    across one facet.  Cross-section: groove_profile.

    Built face by face, without a boolean library.  The outer surface is a
    grid of `sections` columns (angle theta_j) by rows; row k is a point of
    the profile - (radius, zeta_k) - and lies at z = zeta_k + pitch theta_j /
    2 pi in column j: the grid is sheared along the helix, so every row is
    itself a helix and the groove's every profile point is one row, at every
    angle (a grid of plain z rows would sample the groove's walls at a
    phase that drifts with the angle).  The profile repeats every pitch with
    the same K rows, so going once round, column `sections` is column 0 K
    rows up: the grid closes on itself as one helical ribbon.  `plain`
    periods below and above the groove have the crest's radius in every
    row.  The drum's flat ends: every vertex below z_bot = -pitch (or above
    z_top = turns x pitch + pitch) is moved onto that plane, which only
    happens in the plain rows (radius the crest's), and is merged with the
    other moved vertices of its column into one point on the end's rim; the
    quads between merged points become degenerate and are dropped, and what
    remains of the ribbon ends in one rim edge per column, closed by a fan
    to the end's centre.  `plain_top` (default `plain`) is the number of
    plain periods above the groove instead (rung 2.5: a zone cut short of
    the turns its cord is wound for leaves the rest of the barrel plain,
    at the crest's radius).  Returns (trimesh, info) with the radii and the
    groove's helix."""
    tm, (info,) = grooved_revolve([{"r_w": r_w, "pitch": pitch, "groove_radius": groove_radius,
                                    "groove_depth": groove_depth, "diameter": diameter, "turns": turns,
                                    "plain": plain, "plain_top": plain_top}],
                                  sections=sections, arc_segments=arc_segments)
    keep = ("Rg", "Rc", "w", "z0", "z1", "z_bot", "z_top", "rows_per_pitch")
    return tm, {k: info[k] for k in keep}


def drum(folder, r_w=12.5e-3, pitch=0.5e-3, groove_radius=0.21e-3, groove_depth=0.20e-3, diameter=0.36e-3,
         EA=6000.0, density=485.0, mu=0.10, mass=0.05, turns=3, wound_extra=0.5, empty_turns=2.0,
         fleet_deg=10.0, sweep_to_deg=None, fairlead_dist=20e-3, hole_d=3.0, ring_radius=0.5e-3,
         ring_sections=256, hang=5e-3, speed=0.44, ramp=0.2, settle=0.1, dwell=0.1, spacing=0.3e-3,
         substep=1e-4, sections=1024, arc_segments=17, anchor_deg=30.0, friction_iterations=4, damping=100.0,
         relax_iters=2000, lay_step_deg=0.5, critical=False, hand=1, cut_turns=None, touch=False):
    """Rung 2.4, calibration case 3: a grooved drum paying a cable out at
    the saber's speed, led off to a fairlead at a fleet angle.

    The drum (grooved_drum, written to drum.stl) is a DRIVEN body turned by
    an angle drive about its axis (world z through the origin): the rung's
    input, like a calibration pull.  Its groove is mk2's (radiant-strike-mk2
    data/params.csv: drum_groove_pitch 0.5 mm, a drum_groove_radius 0.21 mm
    cutter, drum_groove_depth 0.20 mm, so the crest stands depth - d / 2 =
    0.02 mm over the cutter's centre and the ridges are 0.08 mm wide), on
    the blade-string barrel's 12.5 mm winding radius (the RESTING cord centre
    there, groove_profile), with mk2's 0.36 mm Spectra-like cord (EA 6 kN,
    rung 0.5's; 485 kg/m^3) and mk2's string_friction 0.10 on drum and
    fairlead.  The groove has turns + wound_extra + empty_turns + the
    anchor's anchor_deg, rounded up to whole turns.

    The cable.  Its first particle is PINNED to the drum in the groove,
    `anchor_deg` short of the groove's top end: the one non-emergent
    attachment (mk2 ties it off in a channel); the test reports the ratio of
    the tension it holds to the tension leaving the drum.  From the pin it
    lies in the groove, resting on its bottom, turns + wound_extra turns
    down the helix to the take-off, where it leaves the drum for the
    fairlead: a ring (a torus whose bore is hole_d cord diameters, rounded
    all round as mk2's fairlead corners are), its axis along the run, and
    through it on to a point mass `mass` that gravity pulls along the run
    (the cord's own weight sideways on the drum, 5e-4 N/m, is negligible
    against its tension).  The bore is wide (3d: the cord centred in it is
    0.36 mm from the ring, beyond the contact query's reach) because a cord
    centred in a narrow round bore is equidistant from all of its faces and
    every query visits them all: at 1.5d the ring took 20 ms of a 30 ms
    substep.  The cord still bears on the ring once the run turns there.

    The fleet angle is placed as mk2's mechanics._drum places it: from the
    groove's tangent point (the resting cord centre where the helix's
    tangent, in the plane of rotation, points at the fairlead) the fairlead
    is `fairlead_dist` along that tangent (mk2's fleet_D) and that times
    tan(fleet) down the axis, at the END of the payout - paying out walks
    the take-off a pitch a turn up the drum, away from the fairlead, so the
    fleet steepens to fleet_deg, the steepest the run sees, as mk2's
    fleet_max is its steepest.  The cord leaves DOWNWARD, over the empty
    grooves already paid out: leaving upward it would cross the next wound
    turn a pitch away before lifting 16 um off the drum (a tangent leaves a
    12.5 mm circle as s^2 / 2r), riding over its own cord.

    `sweep_to_deg` (the saber's 38 deg): the fairlead is instead a DRIVEN
    body, the ring on an arm `fairlead_dist` long pivoting about the
    horizontal axis through the start's tangent point, and its prescribed
    angle (a drive table run in step with the drum's) swings the ring down
    so that the fleet - from the tangent point as it walks to the ring -
    rises from fleet_deg at the start to sweep_to_deg at the end.  Like the
    drum's angle, the swing is the run's input; whether the cord stays in
    its groove as the fleet steepens is the output.

    The lay.  A cord carrying tension is in equilibrium only where it is
    laid as a taut cord lies, and the scene's cord is laid at the tension
    its load holds (Cable.pretension: a cord of 15 ug particles laid slack
    has no shape and the load falls until it snaps taut).  So from a radian
    of seated cord before the groove's tangent point to the fairlead the
    route is relaxed to the shortest path clear of the grooved surface by a
    cord radius (taut_lay: the frictionless equilibrium, which also holds
    under any friction), starting from a hand-laid climb out of the groove
    over the lower ridge's crest; where the relaxed path last touches the
    drum is the take-off T0, and from there the cord is laid straight to
    the fairlead's centre E.  Whether that path stays in the groove is the
    geometry's answer, not the scene's: below a critical fleet it leaves
    cleanly over the lower ridge's corner; above it the shortest path climbs
    out at once and runs diagonally over the crests of the empty grooves.
    With `critical` the generator finds that fleet (fleet_critical in the
    answer) by bisection on the lay, to 0.25 deg.  The particles laid
    touching the drum start as stuck contacts (solver.k_lay_contacts).

    Timeline: `settle` s with the drum still and velocity damping (the lay
    is an equilibrium to the relaxation's accuracy; this takes out what is
    left); then the drum turns `turns` turns clockwise seen from +z (the
    sense that pays out): a minimum-jerk velocity ramp over `ramp` s up to
    the turn rate at which the groove's helix moves past the take-off at
    `speed` (0.44 m/s, the saber's: omega = 2 pi speed / L_turn, 5.6 turns/s),
    held, and a mirrored ramp down to rest; then `dwell` s still.  The
    ramp's peak acceleration, 1.875 speed / ramp (4.1 m/s^2), is under g,
    so the cord stays taut while the mass is accelerated.

    Rung 2.5's wrong drums (drum_wrong says why each is wrong):

    `hand` -1 cuts the groove left-handed (the mesh mirrored along the
    axis) and lays the cord in it from its pin with the same sense of wrap,
    so the drum's rotation still pays it out: the pin is then at the
    BOTTOM of the zone (anchor_deg short of its lower end), the wound cord
    climbs the helix to a take-off at the top of the wraps, and the
    fairlead - where the design puts it, fleet_deg below the take-off's
    tangent point at its highest, now the START - is on the wraps' side:
    the run to it passes over the wrap below the take-off.

    `cut_turns` (less than the turns the zone needs) cuts only that many
    turns of groove from the zone's lower end; the rest of the barrel is
    plain, at the crest's radius (grooved_drum plain_top).  The cord is
    wound as it would be had the groove been cut: the pin and the wraps
    above the groove's end continue its helix at the same pitch, on the
    barrel, resting on the crest (centre at Rc + r); at the groove's square
    end the cord leaves the barrel over the end's corner and runs straight
    down into the groove, tangent to the groove floor (the taut cord's path
    over the step: a turn of acos((r_rest - r) / Rc), 11 deg, at the
    corner and a 2.4 mm chord).  Paying out walks the take-off up the
    groove to its end, and the last turns come off the plain barrel.

    With `touch` the generator finds, by bisection on the lay to 0.1 deg,
    the fleet at which the taut lay's free run first comes within one
    diameter of another wrap (fleet_touch in the answer; run_clearance),
    for a fairlead fairlead_dist along the tangent from the start's
    tangent point; None when it does not below fleet_critical (or 45 deg).
    With the hand right the run goes down over empty grooves and there is
    none; reversed, ~9.6 deg (~atan(p / sqrt(2 r d)), the run reaching the
    wrap a pitch below before it has risen a diameter off the drum).

    The answer, derived: the drum pays out the groove's helix, payout =
    turns x sqrt((2 pi r)^2 + pitch^2), r the resting cord centre's radius
    (r_rest, within 1 um of r_w: the faceted groove bottom).  With a fixed
    fairlead the mass descends by the payout less the lengthening of the run
    from the take-off to the fairlead as the take-off walks turns x pitch
    up the axis, |T1 - E| - |T0 - E| (T1 = T0 + turns pitch z)."""
    import trimesh
    os.makedirs(folder, exist_ok=True)
    d = diameter
    r = d / 2
    n_groove = int(math.ceil(turns + wound_extra + empty_turns + anchor_deg / 360.0 - 1e-9))
    n_cut = n_groove if cut_turns is None else int(cut_turns)
    if hand not in (1, -1):
        raise ValueError("hand is +1 (right) or -1 (left)")
    if n_cut != n_groove and (hand != 1 or sweep_to_deg is not None):
        raise ValueError("a short cut is built for the right-handed, fixed-fairlead drum only")
    tm, info = grooved_drum(r_w, pitch, groove_radius, groove_depth, d, n_cut,
                            sections=sections, arc_segments=arc_segments, plain_top=2 + n_groove - n_cut)
    if hand < 0:
        # the left-handed groove: the right-handed drum mirrored along its axis
        tm = trimesh.Trimesh(vertices=tm.vertices * [1.0, 1.0, -1.0], faces=tm.faces[:, ::-1], process=False)
        info = dict(info, z1=-info["z1"], z_bot=-info["z_top"], z_top=-info["z_bot"])
    assert tm.is_watertight and tm.is_volume
    tm.export(os.path.join(folder, "drum.stl"))
    Rg, Rc = info["Rg"], info["Rc"]
    rows1 = groove_profile(r_w, pitch, groove_radius, groove_depth, d, arc_segments)[0]
    # Where the cord rests in the groove AS MESHED: the arc is faceted (its
    # chords stand inside the circle), so a cord on the bottom facets rests
    # ~1 um outside r_w.  The route is laid there; the payout is computed
    # with this radius.
    seat = clear_of_profile(rows1, pitch, (r_w, 0.0), r)
    r_rest = float(seat[0])
    dr_seat = r_rest - r_w
    L_turn = math.hypot(2 * math.pi * r_rest, pitch)
    R_out = Rc + r                                                   # a cord centre on the plain barrel
    L_barrel = math.hypot(2 * math.pi * R_out, pitch)

    def H(psi, dr=0.0, dz=0.0):
        """A point dr outward and dz up from the groove's centre line (on r_w) at psi."""
        return np.array([(r_w + dr) * math.cos(psi), (r_w + dr) * math.sin(psi),
                         info["z0"] + hand * pitch * psi / (2 * math.pi) + dz])

    psi_A = 2 * math.pi * n_groove - math.radians(anchor_deg)        # the pin
    psi_T = psi_A - 2 * math.pi * (turns + wound_extra)              # the groove's tangent point, at the start
    th_T = psi_T % (2 * math.pi)
    t_hat = np.array([math.sin(th_T), -math.cos(th_T), 0.0])         # the cord's way there (psi falling)
    z_hat = np.array([0.0, 0.0, 1.0])
    n_arm = np.cross(z_hat, t_hat)                                   # turning t_hat toward -z
    Tg0 = H(psi_T, dr_seat)
    Tg1 = Tg0 + z_hat * hand * turns * pitch                         # the tangent point at the end of the payout
    Tg_hi = Tg1 if hand > 0 else Tg0                                 # ... at its highest, its steepest fleet

    def fleet_of(E, T):
        u = (E - T) / np.linalg.norm(E - T)
        return math.asin(-u[2])

    def arm_point(beta):
        """The swept fairlead's centre with its arm turned beta from the start."""
        v = E_start - Tg0
        return Tg0 + v * math.cos(beta) + np.cross(n_arm, v) * math.sin(beta) + n_arm * np.dot(n_arm, v) * (1 - math.cos(beta))

    if sweep_to_deg is None:
        E_start = Tg_hi + fairlead_dist * t_hat - z_hat * fairlead_dist * math.tan(math.radians(fleet_deg))
        beta_end = 0.0
    else:
        # the arm from the start's tangent point at the start's fleet; the
        # swing that puts the end's fleet (from the walked tangent point) at
        # sweep_to_deg, by bisection (the fleet rises monotonically with it)
        E_start = Tg0 + fairlead_dist * (math.cos(math.radians(fleet_deg)) * t_hat
                                         - math.sin(math.radians(fleet_deg)) * z_hat)
        lo, hi = 0.0, math.pi / 2
        for _ in range(60):
            mid = 0.5 * (lo + hi)
            if fleet_of(arm_point(mid), Tg1) < math.radians(sweep_to_deg):
                lo = mid
            else:
                hi = mid
        beta_end = 0.5 * (lo + hi)

    # The hand-laid climb, the relaxation's starting guess: in the groove's
    # cross-section (outward, up) from the resting centre, round the floor
    # on a circle of rho - r about the cutter's centre, up the wall, round
    # the crest's corner on a circle of r - each a cord radius clear.
    rho = groove_radius
    e = rho - r
    climb = [(e - e * math.cos(b), -e * math.sin(b)) for b in np.linspace(0.0, math.pi / 2, 9)]
    climb += [(e + (Rc - Rg), -e)]
    climb += [(e + (Rc - Rg) + r * math.sin(c), -rho + r * math.cos(c)) for c in np.linspace(0.0, math.pi / 2, 13)[1:]]
    climb = np.array([clear_of_profile(rows1, pitch, (r_rest + a, b), r) - (r_w, 0.0) for a, b in climb])
    c_len = float(np.sum(np.linalg.norm(np.diff(climb, axis=0), axis=1)))
    step = math.radians(lay_step_deg)

    def to_section(X):
        psi = psi_T + np.angle(np.exp(1j * (np.arctan2(X[:, 1], X[:, 0]) - th_T)))
        return np.stack([np.hypot(X[:, 0], X[:, 1]), X[:, 2] - info["z0"] - hand * pitch * psi / (2 * math.pi)], axis=1)

    def from_section(X, C):
        psi = psi_T + np.angle(np.exp(1j * (np.arctan2(X[:, 1], X[:, 0]) - th_T)))
        return np.stack([C[:, 0] * np.cos(psi), C[:, 0] * np.sin(psi),
                         info["z0"] + hand * pitch * psi / (2 * math.pi) + C[:, 1]], axis=1)

    # The wound cord from the pin, as (helix angle psi, point) pairs, psi
    # falling.  In the groove: on its resting centre.  With a short cut
    # (cut_turns), above the groove's end psi_e: on the plain barrel at
    # R_out, then round the end's corner K (the crest's edge at psi_e) on a
    # circle of r about it, and straight to the tangent point on the
    # groove's floor circle (r_rest) at psi_e - a_step, in the plane of
    # rotation; the axial position follows the helix throughout.
    psi_e = 2 * math.pi * n_cut
    a_step = math.acos((r_rest - r) / Rc)
    psi_t = psi_e - a_step

    def wound_points(psis):
        if n_cut == n_groove:
            return list(psis), [H(p_, dr_seat) for p_ in psis]
        out = []
        for p_ in psis:
            if p_ >= psi_e:
                out.append((p_, R_out * math.cos(p_), R_out * math.sin(p_)))
        K = Rc * np.array([math.cos(psi_e), math.sin(psi_e)])
        for b in np.linspace(psi_e, psi_t, 6)[1:]:
            q = K + r * np.array([math.cos(b), math.sin(b)])
            out.append((psi_e + float(np.angle(np.exp(1j * (math.atan2(q[1], q[0]) - psi_e)))), q[0], q[1]))
        for p_ in psis:
            if psi_t < p_ < out[-1][0]:
                rr = r_rest / math.cos(p_ - psi_t)
                out.append((p_, rr * math.cos(p_), rr * math.sin(p_)))
        for p_ in psis:
            if p_ <= psi_t:
                out.append((p_, r_rest * math.cos(p_), r_rest * math.sin(p_)))
        ps = [o[0] for o in out]
        assert np.all(np.diff(ps) < 0)
        return ps, [np.array([x_, y_, info["z0"] + hand * pitch * p_ / (2 * math.pi)]) for p_, x_, y_ in out]

    def lay(E, iters):
        """The wound cord and the relaxed take-off for a fairlead at E:
        (wound points kept as laid, relaxed points, index of the take-off in
        them, furthest touch from the groove's centre line in its axial
        section, the run's clearance from the other wraps)."""
        fl = fleet_of(E, Tg0)
        dpsi = c_len / math.tan(max(fl, math.radians(2.0))) / r_w   # the climb's slope matches the run's
        psis, wound = wound_points(np.arange(psi_A, psi_T + dpsi, -step))
        psis = np.asarray(psis)
        guess = wound + [H(psi_T + dpsi * (1 - f), *cz) for f, cz in zip(np.linspace(0.0, 1.0, len(climb)), climb)] + [E]
        k0 = int(np.searchsorted(-psis, -(psi_T + 1.0)))           # relaxed from a radian before the tangent point
        Xg = np.array(guess[k0:])
        cum = np.r_[0.0, np.cumsum(np.linalg.norm(np.diff(Xg, axis=0), axis=1))]
        n_relax = int(math.ceil(cum[-1] / (spacing / 3)))
        Xg = np.stack([np.interp(np.linspace(0, cum[-1], n_relax), cum, Xg[:, k]) for k in range(3)], axis=1)
        taut = taut_lay(Xg, to_section, from_section, rows1, pitch, r, iters=iters)
        # touching: within a nanometre of the clearance it was pushed to
        Csec = to_section(taut)
        moved = np.linalg.norm(clear_of_profile_many(rows1, pitch, Csec, r + 1e-9, passes=1) - Csec, axis=1)
        touch = np.nonzero(moved > 0)[0]
        kT_ = int(touch.max())
        return (wound[:k0], taut, kT_, float(np.abs(Csec[touch, 1]).max()),
                run_clearance(np.array(wound[:k0] + list(taut[:kT_ + 1])), taut[kT_], E), Xg)

    def run_clearance(W, T0_, E_):
        """How close the straight run from the take-off T0_ to the fairlead
        E_ comes to the wound cord W (pin to take-off) more than half a turn
        back along it: the centre lines' distance, which is under one
        diameter where the run lies on a wrap (rung 2.5's reversed hand:
        the fairlead on the wraps' side of the take-off).  The run leaves
        tangentially and rises off the drum as s^2 / 2r, so at a fleet phi
        it reaches the wrap a pitch away, p / tan(phi) along, about
        p^2 / (2 r tan^2 phi) off the drum: on it above ~atan(p / sqrt(2 r d))."""
        arc = np.r_[0.0, np.cumsum(np.linalg.norm(np.diff(W, axis=0), axis=1))]
        back = W[arc < arc[-1] - math.pi * r_w]
        u_ = (E_ - T0_) / np.linalg.norm(E_ - T0_)
        a_ = np.clip((back - T0_) @ u_, 0.0, np.linalg.norm(E_ - T0_))
        return float(np.min(np.linalg.norm(back - T0_ - a_[:, None] * u_, axis=1)))

    wound, taut, kT, off_groove_lay, clearance_lay, lay_guess = lay(E_start, relax_iters)
    lay_taut = taut.copy()          # the relaxation's own result (rung P.2 compares lay.taut with it)
    if off_groove_lay > pitch / 2:
        raise ValueError(f"at a fleet of {math.degrees(fleet_of(E_start, Tg0)):.1f} deg the taut cord leaves its "
                         f"groove over the ridges at the start ({off_groove_lay * 1e6:.0f} um from it)")
    fleet_critical = None
    if critical:
        # the fleet at which the taut lay first leaves its groove, for a
        # fixed fairlead fairlead_dist along the tangent from the start's
        # tangent point (as E_start's sweep places it)
        lo, hi = math.radians(fleet_deg), math.radians(sweep_to_deg or 45.0)
        while hi - lo > math.radians(0.25):
            mid = 0.5 * (lo + hi)
            Em = Tg0 + fairlead_dist * (math.cos(mid) * t_hat - math.sin(mid) * z_hat)
            if lay(Em, relax_iters // 2)[3] <= pitch / 2:
                lo = mid
            else:
                hi = mid
        fleet_critical = math.degrees(0.5 * (lo + hi))
    fleet_touch = None
    if touch:
        # the fleet at which the taut lay's run first comes within one
        # diameter of another wrap (the fairlead placed as for
        # fleet_critical), to 0.1 deg; None if it does not below 45 deg
        # (or before the lay leaves its groove)
        lo, hi = 1.0, min(45.0, fleet_critical or 45.0)
        fl_at = lambda f: Tg0 + fairlead_dist * (math.cos(math.radians(f)) * t_hat - math.sin(math.radians(f)) * z_hat)
        if lay(fl_at(hi), relax_iters // 2)[4] < d:
            while hi - lo > 0.1:
                mid = 0.5 * (lo + hi)
                if lay(fl_at(mid), relax_iters // 2)[4] >= d:
                    lo = mid
                else:
                    hi = mid
            fleet_touch = 0.5 * (lo + hi)
    E = E_start
    T0 = taut[kT].copy()
    # beyond the take-off the cord touches nothing: laid exactly straight
    # (what the relaxation converges to, without its last few nanometres)
    f_ = np.linspace(0.0, 1.0, len(taut) - kT)[:, None]
    taut[kT:] = T0 + f_ * (E - T0)
    T1 = T0 + z_hat * hand * turns * pitch
    u0 = (E - T0) / np.linalg.norm(E - T0)
    M0 = E + u0 * hang
    route = np.array(wound + list(taut) + [M0])
    seg = np.linalg.norm(np.diff(route, axis=0), axis=1)
    if np.any(seg < 1e-12):
        raise ValueError("repeated route point")
    length = float(seg.sum())

    # The fairlead: a ring (torus) whose bore is the hole, its axis along the
    # start's run, centred on E (built in millimetres and scaled: trimesh's
    # vertex merge, 1e-8, collapses a torus built at this size in metres).
    plate = trimesh.creation.torus(major_radius=(hole_d * d / 2 + ring_radius) * 1e3,
                                   minor_radius=ring_radius * 1e3, major_sections=ring_sections, minor_sections=64)
    plate.apply_scale(1e-3)
    assert plate.is_watertight and plate.is_volume
    plate.export(os.path.join(folder, "fairlead.stl"))
    q_plate = _rotation_between([0.0, 0.0, 1.0], u0)

    # The drive: clockwise about +z, minimum-jerk velocity ramps (as rung 1.4's pull).
    omega = 2 * math.pi * speed / L_turn
    total = 2 * math.pi * turns
    cruise = total / omega - ramp
    if cruise < 0:
        raise ValueError("the ramps alone turn the drum further than `turns`")
    w_ = np.linspace(0.0, 1.0, 201)
    up = omega * ramp * (w_ ** 4 * (2.5 - 3 * w_ + w_ ** 2))           # angle through the ramp up
    t1 = settle + ramp
    t2 = t1 + cruise
    table = [[0.0, 0.0]] + [[settle + ramp * a, -x] for a, x in zip(w_, up)]
    a1 = up[-1] + omega * cruise
    table += [[t2 + ramp * a, -(a1 + omega * ramp * a - omega * ramp * (a ** 4 * (2.5 - 3 * a + a ** 2)))]
              for a in w_[1:]]
    assert abs(-table[-1][1] - total) < 1e-9 * total
    t_end = t2 + ramp

    sc = Scene()
    sc.scenario.gravity = list(G * u0)
    sc.scenario.duration = t_end + dwell
    sc.solver.spacing = spacing
    sc.solver.substep = substep
    sc.solver.theta = 1.0                # frictional contact: implicit Euler (known limitations)
    sc.solver.damping = damping
    sc.solver.damping_until = settle
    sc.solver.friction_iterations = friction_iterations
    tm.density = 2700.0
    sc.add_body(name="drum", kind="driven", mesh="drum.stl", material="drum", axis=[0.0, 0.0, 1.0],
                mass=float(tm.mass), com=[0.0, 0.0, 0.0], inertia=np.asarray(tm.moment_inertia).tolist(),
                grooves=[{"radius": r_rest, "pitch": pitch, "z0": info["z0"], "z1": info["z1"], "hand": hand,
                          "phase": 0.0, "axis_origin": [0.0, 0.0, 0.0], "axis": [0.0, 0.0, 1.0]}])
    if sweep_to_deg is None:
        sc.add_body(name="fairlead", kind="fixed", mesh="fairlead.stl", material="fairlead",
                    position=list(E), quaternion=list(q_plate))
    else:
        # the arm: a driven body turning about the axis n_arm through the
        # pivot Tg0, which is its centre of mass (a driven body turns about
        # its own; mass and inertia play no part in a prescribed motion)
        pivot_local = _quat_matrix(q_plate).T @ (Tg0 - E)
        sc.add_body(name="fairlead", kind="driven", mesh="fairlead.stl", material="fairlead",
                    position=list(E), quaternion=list(q_plate), axis=list(n_arm), mass=1.0,
                    com=list(pivot_local), inertia=(np.eye(3) * 1e-6).tolist())
        # its angle in step with the drum's: beta_end x the drum's fraction turned
        sc.add_drive(body="fairlead", type="angle", angle=[[tt, beta_end * (-a) / total] for tt, a in table])
    sc.add_drive(body="drum", type="angle", angle=table)
    sc.set_friction("cord", "drum", mu)
    sc.set_friction("cord", "fairlead", mu)
    sc.add_cable(name="cable", points=route.tolist(), diameter=d, EA=EA, density=density, material="cord",
                 pretension=mass * G,
                 features=[{"type": "pin", "s": 0.0, "body": "drum"},
                           {"type": "mass", "s": length, "mass": mass}])
    sc.save(os.path.join(folder, "drum.json"))

    payout = turns * L_turn
    run_change = float(np.linalg.norm(T1 - E) - np.linalg.norm(T0 - E))
    u1 = (E - T1) / np.linalg.norm(E - T1)

    def fleet_at(turned):
        """The fleet (deg), from the groove's tangent point as it has walked
        to the fairlead's centre, once the drum has turned `turned` rad."""
        Et = arm_point(beta_end * turned / total) if sweep_to_deg is not None else E
        return math.degrees(fleet_of(Et, Tg0 + z_hat * hand * pitch * turned / (2 * math.pi)))

    return sc, {"payout": payout, "L_turn": L_turn, "turns": turns, "pitch": pitch, "r_w": r_w, "r_rest": r_rest,
                "run_change": run_change, "T0": T0, "T1": T1, "E": E, "u0": u0, "th_T": th_T,
                "fleet0_deg": math.degrees(math.asin(-u0[2])), "fleet1_deg": math.degrees(math.asin(-u1[2])),
                "fleet_at": fleet_at, "fleet_critical": fleet_critical, "fleet_touch": fleet_touch,
                "clearance_lay": clearance_lay, "sweep": sweep_to_deg is not None,
                "fleet_deg": fleet_deg, "sweep_to_deg": sweep_to_deg, "beta_end": beta_end,
                "off_groove_lay": off_groove_lay, "W": mass * G, "EA": EA, "mass": mass, "mu": mu,
                "omega": omega, "speed": speed, "settle": settle, "t_end": t_end, "dwell": dwell,
                "substep": substep, "spacing": spacing, "length": length, "Rg": Rg, "Rc": Rc,
                "psi_A": psi_A, "psi_T": psi_T, "diameter": d, "wound_turns_end": wound_extra,
                "hand": hand, "n_groove": n_groove, "n_cut": n_cut, "psi_e": psi_e, "R_out": R_out,
                "L_barrel": L_barrel, "lay_guess": lay_guess, "lay_taut": lay_taut, "relax_iters": relax_iters}


def holed_block(size, radius_neck, neck, radius_bore, sections):
    """Rung 2.6's block: level 0's cube (edge `size`, centred on its own
    origin) with a stepped through-hole along its x axis, through the
    centre - a NECK of radius `radius_neck` in from the -x face for `neck`,
    then a counterbore of `radius_bore` out to the +x face.  The cord comes
    in through the neck from the -x side and its knot bead sits in the
    counterbore against the neck's inner rim (the shoulder), as rung 2.3's
    bobbin is hung; turned on its side, a revolved bobbin would roll, so
    the outside is the cube's.

    Built face by face, as `revolve` builds its bores (no polygon or boolean
    library): both bores are regular `sections`-gons (a multiple of 4) whose
    FLAT sides are at the radius named (a bead rests on the flats, at the
    radius the scene names).  Each square end face is triangulated between
    its bore's polygon and the square's four corners only - each polygon
    edge to the corner whose quadrant it faces, each square side to the
    polygon vertex on its direction - so the four side faces, the bottom
    the block rests on among them, are plain rectangles of two triangles,
    exactly level 0's cube's.  Why that matters (found building this rung):
    an end face fanned out to points along the cube's edges (the rays
    through the polygon's vertices) makes the bottom a strip of 2 x 17
    slivers 50 mm by ~1.5 mm, and the body-body contact's samples on it
    (sample_surface: the vertices plus a grid on every face) held the
    block in a period-2 bounce on the plane that never decayed - 28 nm of
    lift and a roll of 2e-3 rad/s, the normal impulse alternating 0.4 and
    2.0 x m g a substep - so the patch friction's mu x (this substep's
    impulse) could hold only 0.4 mu m g every other substep and the block
    crept at 0.45 mu N (INVOLVE-GOAL.md, known limitations).  Each face is
    wound so its normal points out of the solid; the caller checks the
    mesh is watertight."""
    import trimesh
    a = size / 2
    n = sections
    if n % 4:
        raise ValueError("sections must be a multiple of 4 (a polygon vertex on each side's direction)")
    ang = np.arange(n) * 2 * math.pi / n                  # a vertex at 0, 90, 180, 270 deg
    scale = 1.0 / math.cos(math.pi / n)                  # circumradius from the apothem
    corners = [(a, a), (-a, a), (-a, -a), (a, -a)]       # at 45, 135, 225, 315 deg about the axis
    V, F = [], []

    def add(pts):
        base = len(V)
        V.extend(pts)
        return base

    def poly(x, R):
        return [(x, R * scale * math.cos(t), R * scale * math.sin(t)) for t in ang]

    x_sh = -a + neck
    i_nf = add(poly(-a, radius_neck))                    # neck at the -x face
    i_nb = add(poly(x_sh, radius_neck))                  # neck at the shoulder
    i_bf = add(poly(x_sh, radius_bore))                  # counterbore at the shoulder
    i_bb = add(poly(a, radius_bore))                     # counterbore at the +x face
    i_cf = add([(-a, y, z) for y, z in corners])         # the -x face's corners
    i_cb = add([(a, y, z) for y, z in corners])          # the +x face's corners

    def orient(faces, outward):
        """Append `faces` wound so their normals point out of the solid:
        `outward(centroid)` is the outward direction there."""
        P = np.array(V)
        for f in faces:
            A, B, Cc = P[f]
            nrm = np.cross(B - A, Cc - A)
            F.append(f if np.dot(nrm, outward((A + B + Cc) / 3)) > 0 else [f[0], f[2], f[1]])

    def strip(p, q, k):                                  # quads between two loops of k
        out = []
        for j in range(k):
            j2 = (j + 1) % k
            out += [[p + j, q + j, q + j2], [p + j, q + j2, p + j2]]
        return out

    to_axis = lambda c: np.array([0.0, -c[1], -c[2]])
    orient(strip(i_nf, i_nb, n), to_axis)                # neck wall: out of the solid is into the bore
    orient(strip(i_bf, i_bb, n), to_axis)                # counterbore wall
    orient(strip(i_nb, i_bf, n), lambda c: np.array([1.0, 0.0, 0.0]))   # shoulder: solid on its -x side

    def side_out(c):                                     # the four sides: away from the axis, square-wise
        return np.array([0.0, c[1], 0.0]) if abs(c[1]) > abs(c[2]) else np.array([0.0, 0.0, c[2]])
    orient(strip(i_cf, i_cb, 4), side_out)

    def end_face(inner, outer):
        out = []
        q = n // 4
        for j in range(n):                               # edge j -> j+1 faces corner j // q
            out.append([inner + j, inner + (j + 1) % n, outer + j // q])
        for k in range(4):                               # side k (corner k-1 to corner k) to the vertex on it
            out.append([outer + (k - 1) % 4, outer + k, inner + k * q])
        return out

    orient(end_face(i_nf, i_cf), lambda c: np.array([-1.0, 0.0, 0.0]))
    orient(end_face(i_bb, i_cb), lambda c: np.array([1.0, 0.0, 0.0]))
    tm = trimesh.Trimesh(vertices=np.array(V), faces=np.array(F), process=True)
    return tm


def stick_slip(folder, mu=0.3, size=0.05, block_density=1000.0, hole_d=1.2, bead_d=2.0, neck=1e-3,
               radius_bore=3e-3, block_sections=64, mu_cord=0.1, diameter=0.36e-3, EA=6000.0, density=485.0,
               run=0.1, drum_radius=10e-3, wrap_deg=180.0, drum_sections=1024, speed=25e-6, ramp=0.05,
               settle=0.1, periods=30, spacing=0.3e-3, substep=1e-4, damping=100.0, pretension=0.25,
               check_coupling=True):
    """Rung 2.6: a block on a plane pulled by a cable from a drum - stick-slip.

    Level 0's incline, flat: its 2 m plane (fixed, top face at z = 0) and its
    `size` cube of `block_density` (free, resting on its bottom face), with
    Coulomb friction `mu` between them - the body-body patch friction rung
    0.4 calibrated.  The cube carries a stepped hole along the pull, through
    its centre (holed_block): a neck of `hole_d` cord diameters in from the
    face toward the drum, a counterbore behind it.

    The cable: mk2's 0.36 mm Spectra-like cord (EA 6 kN, rungs 2.2 - 2.5) at
    the ladder's 0.3 mm spacing.  Its first particle is PINNED to a drum
    (the anchor, the ladder's one allowed pin: the test reports the ratio
    across it), from which it lies `wrap_deg` round the drum to the drum's
    bottom tangent point, runs `run` straight and level to the block's
    neck, through it, and ends in a knot bead of `bead_d` cord diameters in
    the counterbore, its centre where the bead rests on the neck's inner rim
    (rung 1.5's rest position, sqrt(R_b^2 - R_h^2) behind the shoulder).

    Why a knot and not a pin at the block: the cable's force reaches a body
    only through the particles attached to or touching it
    (k_particle_body_forces); a pin would carry it at a prescribed point,
    and the ladder allows a pin only at a drum's anchor.  The bead in the
    neck is the emergent attachment rung 2.3 proved on a moving body (its
    seat holds it while the reaction stays in the rim's friction cone), and
    here the body it holds SLIDES: the seat must carry the pull through the
    stick, the break-away and the slide.  The bead is the cable's last
    particle (no tail: a tail in a horizontal bore would lie on the
    counterbore's floor, a second contact on the block).

    The drum: a plain cylinder of `drum_radius` (1024 facets), its axis along
    world y, a DRIVEN body (rung 2.4's input, like a calibration pull) placed
    so that the run leaves its bottom tangent point level with the hole's
    axis, half the cube's height over the plane: the pull is horizontal and
    through the block's centre of mass (its height; the hole is symmetric
    about it in y and z), so it puts no pitching moment on the block about
    its centre and the cube is far from tipping (mu < 1).  The drum is above
    the line, clear of the plane.  Its angle ramps: still through `settle`,
    then a minimum-jerk velocity ramp over `ramp` s up to the turn rate
    that winds the cord's centre line in at `speed`, then that rate to the
    end.  The friction on the drum and in the neck is `mu_cord`.

    The start: the cord is laid at `pretension` x mu N (Cable.pretension,
    rung 2.4), along the taut path it lies on (the wrap's circle, the
    straight run, the bead on its rim), so the wrap and the bead start as
    stuck contacts and the only start transient is the run's ~6 um sag
    under its weight, which the settle's damping takes out.  Laid at rest
    length (tried first) the cord carried nothing, sagged, and the bead
    fell off its seat into the counterbore and was caught again ~10 ms in,
    a jump onto the seat's landing point that put 2.2 N (6 mu N) into the
    0.3 mm segment behind it for a substep; at a quarter of mu N the block
    is far from moving and the seat holds the bead from t = 0.

    Why so slow (25 um/s).  Pulled through a cord of stiffness k = EA /
    (the free run), the block, once it breaks away, slides with the
    drum's speed plus an undamped oscillation on that spring: the position-
    level Coulomb friction has no static / dynamic difference, so the
    block breaks away from rest with no excess force, and its velocity
    then runs v (1 - cos wt), w = sqrt(k / m) (touching 0 once a period:
    stick-slip at the edge of sticking), the tension mu N + v sqrt(k m)
    sin wt.  The steady tension's ripple is that amplitude, v sqrt(k m):
    at 25 um/s on 0.1 m of this cord with the 0.12 kg block, 0.6 % of mu N
    (measured: 0.2 %).
    The faster the pull the larger the ripple (at 1 mm/s it is 28 %); and
    the slower, the longer the cord takes to reach mu N ((1 - pretension)
    mu N / (k v), 0.18 s here).  The scene's duration covers the settle,
    the ramp, twice that rise, and `periods` periods of the oscillation for
    the steady window.

    The coupling guard (rung 2.3, COUPLING_LIMIT): the block's bounce on
    the run, omega dt = sqrt(k / m) x substep, is 0.07 at 0.1 ms; the scene
    refuses one over the limit as level2.hang does.

    The answer, derived: N, the plane's normal load on the block, is the
    block's weight plus what the cable hangs on it - the bead's particle
    and, the run's two ends being level, half the free run's weight (the
    cord's sag pulls each end down by half of it): N = (m + m_bead +
    lam run / 2) g, 2e-5 over m g.  The block breaks away when the
    cable's pull reaches mu N, and slides steadily at mu N (its velocity's
    mean is the drum's, so the mean of the inertial term over whole
    periods is zero)."""
    import trimesh
    os.makedirs(folder, exist_ok=True)
    from level0 import write_incline_meshes
    write_incline_meshes(folder, size)                  # level 0's plane.stl (and its plain block.stl)
    d = diameter
    r = d / 2
    R_h = hole_d * d / 2
    R_b = bead_d * d / 2
    if R_b <= R_h:
        raise ValueError("the bead fits the neck: nothing would hold the block")
    if radius_bore < R_b + r:
        raise ValueError("the counterbore must clear the bead")
    tm = holed_block(size, R_h, neck, radius_bore, block_sections)
    assert tm.is_watertight and tm.is_volume
    tm.export(os.path.join(folder, "block_holed.stl"))
    tm.density = block_density
    m_block = float(tm.mass)
    com = np.asarray(tm.center_mass, float)
    a = size / 2
    seat = np.array([-a + neck + math.sqrt(R_b ** 2 - R_h ** 2), 0.0, 0.0])   # bead centre at rest, body frame

    # World: the plane's top at z = 0; the block's centre at (x_b, 0, a);
    # the drum's bottom tangent point (the cord's centre line) at the origin
    # raised to the hole's height, so the run is level along +x.
    run = round(run / spacing) * spacing
    rho = drum_radius + r                                # the cord centre's radius on the drum
    zc = a                                               # the run's height: the hole's axis
    x_b = run + a                                        # block centre: its -x face `run` from the tangent point
    bead_w = np.array([x_b, 0.0, a]) + seat
    C = np.array([0.0, 0.0, zc + rho])                  # drum axis point
    # the wrap: from the pin, round the drum's -x side, down to the bottom
    # tangent point; phi in the x-z plane from +x toward +z
    th = math.radians(wrap_deg)
    # laid densely (spacing / 30), so the resampled particles, on the
    # polyline's chords, sit within 0.1 nm of the circle (at spacing / 3,
    # 0.12 um inside it), well inside LAY_TOUCH: every wrap particle starts
    # as a stuck contact on the drum (solver.k_lay_contacts)
    phis = np.linspace(-math.pi / 2 - th, -math.pi / 2, max(2, int(math.ceil(rho * th / (spacing / 30))) + 1))
    wrap = [C + rho * np.array([math.cos(p), 0.0, math.sin(p)]) for p in phis]
    route = np.array(wrap + [bead_w])
    seg = np.linalg.norm(np.diff(route, axis=0), axis=1)
    length = float(seg.sum())
    free_run = float(np.linalg.norm(bead_w - wrap[-1]))   # tangent point to the bead's centre

    drum = trimesh.creation.cylinder(radius=drum_radius, height=20 * d, sections=drum_sections)
    assert drum.is_watertight and drum.is_volume
    drum.export(os.path.join(folder, "drum.stl"))
    drum.density = 2700.0
    q_drum = [math.sin(math.pi / 4), 0.0, 0.0, math.cos(math.pi / 4)]   # its axis (mesh z) along world y

    # The coupling's bound: the block's bounce on the free run.
    k_run = EA / free_run
    omega = math.sqrt(k_run / m_block)
    omega_dt = omega * substep
    if check_coupling and omega_dt >= COUPLING_LIMIT:
        raise ValueError(f"omega dt = {omega_dt:.3f} of the {m_block * 1e3:.2f} g block on its cord is not under the "
                         f"coupling limit {COUPLING_LIMIT}")

    lam = density * math.pi * r ** 2
    m_bead = lam * spacing / 2                            # the last particle: half a segment of cord
    N = (m_block + m_bead + lam * free_run / 2) * G
    T_break = mu * N
    rise = (1 - pretension) * T_break / (k_run * speed)   # laid tension to mu N at the drum's speed
    period = 2 * math.pi / omega
    ripple = speed * math.sqrt(k_run * m_block)

    # The drive: positive about +y moves the drum's bottom toward -x, winding in.
    w_d = speed / rho
    w_ = np.linspace(0.0, 1.0, 201)
    table = [[0.0, 0.0]] + [[settle + ramp * s_, w_d * ramp * (s_ ** 4 * (2.5 - 3 * s_ + s_ ** 2))] for s_ in w_]
    duration = settle + ramp + 2 * rise + periods * period
    t1 = settle + ramp
    table.append([duration + 1.0, table[-1][1] + w_d * (duration + 1.0 - t1)])

    sc = Scene()
    sc.scenario.gravity = [0.0, 0.0, -G]
    sc.scenario.duration = duration
    sc.solver.spacing = spacing
    sc.solver.substep = substep
    sc.solver.theta = 1.0                # frictional contact: implicit Euler (known limitations)
    sc.solver.iterations = 8             # level 0's incline: the block's normal sweeps
    sc.solver.damping = damping
    sc.solver.damping_until = settle
    sc.set_friction("plane", "block", mu)
    sc.set_friction("cord", "block", mu_cord)
    sc.set_friction("cord", "drum", mu_cord)
    sc.add_body(name="plane", kind="fixed", mesh="plane.stl", material="plane", position=[0, 0, -0.025])
    sc.add_body(name="block", kind="free", mesh="block_holed.stl", material="block", density=block_density,
                position=[x_b, 0.0, a], samples=size / 4, sample_subset={"z_max": -a + 1e-3 * size})
    sc.add_body(name="drum", kind="driven", mesh="drum.stl", material="drum", axis=[0.0, 1.0, 0.0],
                position=list(C), quaternion=q_drum, mass=float(drum.mass), com=[0.0, 0.0, 0.0],
                inertia=np.asarray(drum.moment_inertia).tolist())
    sc.add_drive(body="drum", type="angle", angle=table)
    hole = {"body": "block", "point": [-a + neck / 2, 0.0, 0.0], "normal": [1.0, 0.0, 0.0]}
    sc.add_cable(name="cable", points=route.tolist(), diameter=d, EA=EA, density=density, material="cord",
                 pretension=pretension * T_break,
                 features=[{"type": "pin", "s": 0.0, "body": "drum"},
                           {"type": "knot", "s": length, "diameter": 2 * R_b, "hole": hole}])
    sc.save(os.path.join(folder, "stick_slip.json"))
    return sc, {"m_block": m_block, "com": com, "N": N, "W": m_block * G, "mu": mu, "T_break": T_break,
                "k_run": k_run, "omega": omega, "omega_dt": omega_dt, "period": period, "ripple": ripple,
                "rise": rise, "speed": speed, "settle": settle, "ramp": ramp, "duration": duration,
                "free_run": free_run, "length": length, "seat": seat, "R_b": R_b, "R_h": R_h, "lam": lam,
                "spacing": spacing, "substep": substep, "wrap": th, "mu_cord": mu_cord, "periods": periods,
                "bead_world0": bead_w}


def tackle(folder, mu=0.0, mass=0.2, radius=0.02, drop=0.3, diameter=1e-3, EA=1e4, density=970.0,
           spacing=1e-3, sections=4096, speed=0.02, settle=0.3, ramp=0.1, run=0.4, substep=1e-4,
           check_coupling=True):
    """Rung 2.7: a 2:1 tackle on a FREE pulley block.

    The block: rung 1.1's cylinder (pulley_cylinder: radius `radius`, 4096
    facets, axis along world y, centre at the origin) as a SLIDE body on a
    vertical axis, carrying its own weight W = `mass` g (mass, com and
    inertia given; the mesh is only its surface).  A slide body translates
    and never turns: it is a pulley block whose sheave cannot rotate, so a
    cord that moves round it SLIDES over it, and with friction mu the
    strands differ by the capstan's e^(mu pi).  (A sheave turning on its
    axle would carry the cord round without slip and equal tensions at any
    mu - not the property the ladder asks for.)  Nothing holds the block
    but the cord: the slide joint only keeps it from swinging sideways,
    the ladder's tier-1 joint.

    The cable: rung 1.1's cord (1 mm, EA 1e4, 0.76 mg particles at 1 mm),
    its first particle FIXED to the world `drop` above the block's centre
    on the -x side (the dead end), down the -x strand to the block's
    horizontal tangent point, under the bottom half of the cylinder, and up
    the +x strand to its last particle `drop` above the centre: the pulled
    end, a fixed particle whose `motion` table (a prescribed calibration
    pull, like rung 1.1's) is still through `settle`, then rises along a
    minimum-jerk velocity ramp over `ramp` s to `speed` and holds it for
    `run` s.  The strands are vertical, so the block hangs in the bight.
    Nothing in the scene says how far the block moves: that comes from the
    cord sliding round it.

    The start: the cord is laid at pretension W / 2 (Cable.pretension,
    rung 2.4) along the taut path it lies on (two straight strands and the
    half circle), so its particles on the cylinder start as contacts and
    the block starts at (nearly) its equilibrium; the settle's velocity
    damping (rung 1.1's 100 /s, which also damps the block: k_bodies_
    finalize) takes out the rest - the strands' own weight, 2e-3 of the
    tension, not in a uniform pretension.  At rest length the block would
    drop its stretch onto a cord with friction on it.

    The answer, derived from the parameters (lam the cord's mass per
    length, e = e^(mu pi)):
    - tension.  The block plus the cord on it (the half wrap, lam pi Rc)
      hang on the two strands' tensions at the tangent points, and at a
      steady speed nothing accelerates: T_dead + T_pull = (mass + lam pi
      Rc) g.  The frictionless wrap passes the tension on unchanged at
      equal heights, so each strand carries half of it; with friction the
      pulled strand (the cord slides round the block toward it) carries e
      times the dead strand's: T_dead = (mass + lam pi Rc) g / (1 + e),
      T_pull = e T_dead.  (The cord's own weight along the wrap changes the
      capstan's ratio by at most lam g 2 Rc / T, 1.5e-5 here, and is left
      out as rung 1.2 leaves it.)  A strand's tension at height h above the
      tangent point is that plus lam g h.  The ladder's W / 2 is the
      frictionless value without the wrap's weight (2.4e-4 of it).
    - speed.  The cord's unstretched length is conserved: with the dead
      strand at strain e_d = T_dead / EA and the pulled at e_p, the block
      rises by (1 + e_d) / (2 + e_d + e_p) of the pulled end's rise - a
      half, moved by (e_d - e_p) / 4 (-4e-6 at mu 0.1).  The wrap's strain
      does not change while the tensions are steady.

    The coupling guard (rung 2.3): the block's bounce on the two strands,
    k = 2 EA / drop, omega dt = sqrt(k / mass) x substep (0.058 at the
    defaults); the scene refuses one over COUPLING_LIMIT."""
    os.makedirs(folder, exist_ok=True)
    q = pulley_cylinder(folder, radius, diameter, sections)
    return _tackle(folder, "tackle.json", "cylinder.stl", q, radius, mu=mu, mass=mass, drop=drop,
                   diameter=diameter, EA=EA, density=density, spacing=spacing, speed=speed, settle=settle,
                   ramp=ramp, run=run, substep=substep, check_coupling=check_coupling)


def tackle_cut(folder, cut_frac=0.5, after=0.02, fall=0.04, window=5e-3, cut=True, **kw):
    """Rung P.4: rung 2.7's tackle (level2.tackle, frictionless unless `mu`
    is passed) with its DEAD strand cut mid-stroke - a cable feature `cut`
    {s, t} at arc position s = cut_frac x drop from the dead end (the
    strand runs from s = 0 at the dead end down to the block's tangent
    point at s = drop) at t_cut = settle + ramp + `after`, in the steady
    pull, then run `fall` more.  `cut=False` gives the same scene without
    the feature (the control: rung 2.7 itself, run as long).

    Declared (scenario.taut, for cable_slack): the dead strand, s 0 .. drop,
    should be taut from the settle's end on, judged over `window`.

    The slack threshold.  The solver's default slack_tension (1 mN) is
    below what rung 2.7's cord carries holding NOTHING: a 1 mm, 970 kg/m^3
    cord weighs lam g = 7.5 mN/m, so its 0.3 m strand hanging from its
    anchor carries 2.2 mN at the top, and the cut-off piece of the dead
    strand, hanging from the dead end, lam g s_cut = 1.1 mN.  A cord that
    holds no load carries what it takes to hold and move its own mass:
    its weight, and the force to draw its free tail down at twice the
    falling block's speed (the 2:1 the tackle imposes on the cord's
    material) - accelerations up to 2 g on top of g.  So this scene's
    slack_tension is 3 lam g length, the whole cord's mass at 3 g: 15 mN,
    1.5 % of the 0.98 N each strand carries holding the block.  (Measured:
    the pulled strand peaks at 4.4 mN in the 40 ms after the cut - its own
    weight, 2.3 mN, and the tail, which the cut's recoil throws down at
    0.25 m/s and the block's fall then overtakes, jerked after it.  At
    lam g length, 4.97 mN, a longer fall crossed it at 68 ms: 5.5 mN in
    one such jerk.)  No kernel reads slack_tension (it is the monitors'
    threshold), so the run is rung 2.7's to the bit.

    The answer.  From the substep after the cut the block hangs on nothing
    (explicit coupling: a body feels the cord's force a substep late, and
    the cord's 30 um of stretch is released within the cut substep), so it
    falls freely: z = z(t_cut + dt) + v (t - t_cut - dt) - g (t - t_cut -
    dt)^2 / 2, the cord round it running freely (mu 0) with the tail.  The
    tail's and wrap's inertia slow it by at most their mass over the
    block's, 2 lam length / mass = 0.5 %; measured 1e-5."""
    settle = kw.get("settle", 0.3)
    ramp = kw.get("ramp", 0.1)
    kw = dict(kw)
    kw["run"] = after + fall
    sc, ans = tackle(folder, **kw)
    t_cut = settle + ramp + after
    s_cut = cut_frac * ans["drop"]
    if cut:
        sc.cables[0].features.append({"type": "cut", "s": s_cut, "t": t_cut})
    sc.scenario.taut = [{"cable": "cable", "s0": 0.0, "s1": ans["drop"], "after": settle, "window": window}]
    sc.solver.slack_tension = 3.0 * ans["lam"] * ans["g"] * ans["length"]
    sc.save(os.path.join(folder, "tackle_cut.json" if cut else "tackle_uncut.json"))
    ans = dict(ans, t_cut=t_cut, s_cut=s_cut, window=window, after=after, fall=fall,
               slack_tension=sc.solver.slack_tension, cut=cut)
    return sc, ans


def _tackle(folder, name, mesh, q, radius, mu, mass, drop, diameter, EA, density, spacing, speed, settle,
            ramp, run, substep, check_coupling, swing=0.0, y_wrap=0.0):
    """The 2:1 tackle's scene round a slide body whose mesh `mesh` (already
    written to `folder`, its axis the mesh's z, laid along world y by `q`)
    carries the cord on a round of `radius` about that axis: rung 2.7's
    cylinder (tackle) and rung 2.8's slotted collar (collar_tackle).  See
    tackle for the scene and the answer.

    `swing` (rung 2.8's leaning case; 0 for rung 2.7): the pulled end is
    moved `swing` along world y (across the turn's plane) over the settle,
    on a minimum-jerk path, and held there; the cord is
    still laid in the plane.  The wrap is drawn sideways until something
    stops it (rung 2.8: the slot's wall, with the wrap's side at `y_wrap`),
    and the pulled strand then leans by a = atan((swing - y_wrap) / drop),
    turning through a across the plane where it leaves whatever stopped
    the wrap (the slot's rim): a capstan of e^(mu a) there, so the strand
    above carries e^(mu a) T_pull, T_pull being the tension in the turn's
    plane (where the tests read it, 5 d above the tangent point, inside the
    slot).  The answer then holds the carried weight on T_dead + e^(mu a)
    T_pull cos a (the dead strand is vertical; T_pull = e^(mu pi) T_dead
    round the wrap as before), and the block rises by db = cos a (dz - db) (1 + e_d) / (1 +
    e_p) for the pulled end's dz (the pulled strand's length changes by cos
    a of its vertical span's change): db / dz = cos a (1 + e_d) / ((1 + e_p)
    + cos a (1 + e_d)).  With a = 0 both are rung 2.7's.  The lean's own
    change over the stroke (the span grows by the block's rise, a few mm in
    0.3 m) moves cos a by under 1e-5 and is left out."""
    r = diameter / 2
    Rc = radius + r                         # particle centres ride at the round's radius plus the cable's
    drop = round(drop / spacing) * spacing

    lam = density * math.pi * r ** 2
    e = math.exp(mu * math.pi)
    W = mass * G
    carried = (mass + lam * math.pi * Rc) * G         # what the two strands hold at the tangent points
    lean = math.atan2(swing - y_wrap, drop) if swing else 0.0
    cos_a = math.cos(lean)
    T_dead = carried / (1 + e * math.exp(mu * lean) * cos_a)
    T_pull = e * T_dead
    eps_d, eps_p = T_dead / EA, T_pull / EA
    ratio = cos_a * (1 + eps_d) / ((1 + eps_p) + cos_a * (1 + eps_d))
    k = 2 * EA / drop
    omega = math.sqrt(k / mass)
    omega_dt = omega * substep
    if check_coupling and omega_dt >= COUPLING_LIMIT:
        raise ValueError(f"omega dt = {omega_dt:.3f} of the {mass * 1e3:.1f} g block on its cord is not under the "
                         f"coupling limit {COUPLING_LIMIT}")

    sc = Scene()
    sc.scenario.gravity = [0.0, 0.0, -G]
    sc.scenario.duration = settle + ramp + run
    sc.solver.spacing = spacing
    sc.solver.substep = substep
    # Implicit Euler for a cord in contact with a body (INVOLVE-GOAL.md,
    # known limitations): needed with friction (rung 1.2), and both cases
    # run the same integrator so they differ only in mu.  Its damping takes
    # nothing from a steady slide's tensions or speeds.
    sc.solver.theta = 1.0
    sc.solver.damping = 100.0
    sc.solver.damping_until = settle
    sc.add_body(name="block", kind="slide", mesh=mesh, material="block", quaternion=q,
                axis=[0.0, 0.0, 1.0], mass=mass, com=[0.0, 0.0, 0.0],
                inertia=(np.eye(3) * 0.5 * mass * radius ** 2).tolist())
    if mu > 0:
        sc.set_friction("cord", "block", mu)

    # Route: the dead end at the top of the -x strand, down, the bottom half
    # circle from -x through -z to +x (laid densely, so the resampled
    # particles sit on the circle to well inside LAY_TOUCH), up to the
    # pulled end.  Angles from +x toward +z: pi -> 2 pi.
    n_arc = int(math.ceil(math.pi * Rc / (spacing / 30)))
    arc = [[Rc * math.cos(a), 0.0, Rc * math.sin(a)] for a in np.linspace(math.pi, 2 * math.pi, n_arc + 1)]
    pts = [[-Rc, 0.0, drop]] + arc + [[Rc, 0.0, drop]]
    length = 2 * drop + math.pi * Rc
    # The pull: the minimum-jerk velocity ramp's integral, then constant speed.
    ts = np.linspace(0.0, ramp, 201)
    u = ts / ramp
    disp = speed * ramp * (u ** 4 * (2.5 - 3 * u + u ** 2))
    table = [[0.0, 0.0, 0.0, 0.0]] + [[settle + t, 0.0, swing, d] for t, d in zip(ts, disp)]
    table.append([settle + ramp + run, 0.0, swing, disp[-1] + speed * run])
    if swing:
        # The swing: a minimum-jerk move across over the whole settle.  Over
        # its first half (peak 40 mm/s at the pulled end), frictionless, the
        # wrap crossed the floor in ~25 ms and struck the wall: one substep
        # read 62 N on a segment of a 1 N cord (known limitations).
        us = np.linspace(0.0, 1.0, 101)[1:]
        table[1:1] = [[settle * u, 0.0, swing * (10 * u ** 3 - 15 * u ** 4 + 6 * u ** 5), 0.0] for u in us]
    sc.add_cable(name="cable", points=pts, diameter=diameter, EA=EA, density=density, material="cord",
                 pretension=W / 2,
                 features=[{"type": "fixed", "s": 0.0},
                           {"type": "fixed", "s": length, "motion": table}])
    sc.save(os.path.join(folder, name))
    return sc, {"mu": mu, "e": e, "mass": mass, "W": W, "carried": carried, "T_dead": T_dead,
                "T_pull": T_pull, "lam": lam, "g": G, "ratio": ratio, "Rc": Rc, "radius": radius,
                "drop": drop, "length": length, "speed": speed, "settle": settle, "ramp": ramp, "run": run,
                "substep": substep, "spacing": spacing, "diameter": diameter, "EA": EA, "k": k,
                "omega": omega, "omega_dt": omega_dt, "f_bounce": omega / (2 * math.pi), "lean": lean,
                "y_wrap": y_wrap, "swing": swing}


def slotted_collar(radius_floor, slot_width, slot_depth, radius_bore, length, sections):
    """Rung 2.8's body: a short tube whose collar has a slot cut round it.

    In its own frame (axis z, the tube's mid-length at z = 0): a tube of
    bore `radius_bore` and outside radius radius_floor + slot_depth (the
    collar), `length` long, with a rectangular slot `slot_width` wide
    (|z| < slot_width / 2) cut `slot_depth` into the collar all the way
    round: the slot's floor is the round of `radius_floor` the cord runs
    on, its walls the two flat faces either side.  A revolve (flats at
    every radius, so the floor's facets are tangent to radius_floor),
    watertight; the caller checks."""
    R_o = radius_floor + slot_depth
    hw, hl = slot_width / 2, length / 2
    prof = [(radius_bore, -hl), (R_o, -hl), (R_o, -hw), (radius_floor, -hw), (radius_floor, hw), (R_o, hw),
            (R_o, hl), (radius_bore, hl)]
    return revolve(prof, sections)


def collar_tackle(folder, mu=0.0, mass=0.2, radius_collar=10e-3, slot_d=2.0, depth_d=2.0, radius_bore=6.6e-3,
                  length=10e-3, drop=0.3, diameter=0.36e-3, EA=6000.0, density=485.0, spacing=0.3e-3,
                  sections=4096, speed=0.02, settle=0.3, ramp=0.1, run=0.4, substep=1e-4, check_coupling=True,
                  lean=None):
    """Rung 2.8: rung 2.7's 2:1 tackle as the saber does it - the "pulley"
    is a tube's collar, and the cord turns round it inside a slot.

    The body: a short tube (slotted_collar) as a SLIDE body on a vertical
    axis, its own axis horizontal along world y, carrying W = `mass` g as
    rung 2.7's block (mass, com and inertia given; the mesh is only the
    surface).  Its collar's outside radius is `radius_collar` (mk2's
    section B collar is 15.96 mm across, 10 mm long; mechanics.derive()),
    with a rectangular slot `slot_d` cord diameters wide and `depth_d`
    deep cut round it (mk2's cord slots: cord_hole_diameter 0.8 mm for a
    0.36 mm cord, as deep as a chamber).  The slot's floor, radius
    radius_collar - depth_d d, is the half-round the cord turns on; its
    walls keep the cord in the plane of the turn.  The bore (mk2's B: 13.2
    mm relief) and the 10 mm length (collar_length) make it a tube's
    collar, not a sheave; neither touches the cord.

    The cable: mk2's cord, rung 2.2's Spectra-like 0.36 mm (EA 6 kN, 485
    kg/m^3, 15 ug particles at the ladder's 0.3 mm spacing), laid as rung
    2.7's: the dead end fixed `drop` above the collar's axis on -x, down,
    under the slot's floor (the half wrap on the floor, centred in the
    slot's width, mesh z = 0), up to the pulled end on +x, a fixed particle
    a `motion` table lifts at `speed` after `settle` and a minimum-jerk
    ramp.  Laid at W / 2 so the wrap starts in its contacts.  The collar
    cannot turn (slide body), so the cord slides round the floor: with
    friction mu the strands differ by e^(mu pi).

    The answer is rung 2.7's (tackle) round the floor's radius, plus the
    slot's band: in the body's frame a particle centre inside the slot
    lies within |z| <= slot_width / 2 - r of its mid-plane (touching a wall
    at the limit) and, under the collar's rim, at a radius between the
    floor's radius + r and the rim's.  Nothing in the scene holds the cord
    in the slot but its walls and the tension pressing it to the floor.

    `lean` (None: both strands vertical in the slot's mid-plane, as rung
    2.7): the cord is laid the same, and over the settle the pulled end
    swings `lean` beyond the slot's band along y (_tackle's
    swing), so the pulled strand draws the wrap across the floor onto one
    wall and then leans across the turn's plane by atan(lean / drop) for
    the whole stroke (the saber's strands leave B's collar for A's top a
    little off its slot's plane).  The wall must hold it: the slot, not
    the laid route, keeps the loop round the collar.  (Laid already on the
    wall, a straight leaning strand would cut the slot's wall below the
    rim - the strand must stay in the slot for the ~3.8 mm it takes to
    clear the rim - and the scene would start inside the body; the swing
    lets the cord find its own path over the rim's corner.)  The
    answer's tensions and speed take the lean (_tackle): the strand turns
    through a over the rim's edge as it leaves the slot, a capstan of
    e^(mu a) on the cord sliding up over it (3.3e-3 at mu 0.1 and 10 mm in
    0.3 m), so the wall's edge carries part of the block's weight; the
    tensions are read below it, in the slot, where the wrap's e^(mu pi)
    holds.  The wall's friction along the wrap itself, where the cord lies
    on it with no turn across the plane, is nil."""
    import trimesh  # noqa: F401  (slotted_collar's revolve uses it)
    os.makedirs(folder, exist_ok=True)
    slot_width = slot_d * diameter
    slot_depth = depth_d * diameter
    radius_floor = radius_collar - slot_depth
    if not (radius_bore < radius_floor and slot_width < length):
        raise ValueError("the slot must be cut into the collar's wall, inside its length")
    tm = slotted_collar(radius_floor, slot_width, slot_depth, radius_bore, length, sections)
    assert tm.is_watertight, "slotted collar mesh is not watertight"
    tm.export(os.path.join(folder, "collar.stl"))
    q = [math.sin(math.pi / 4), 0.0, 0.0, math.cos(math.pi / 4)]     # mesh z along world y (pulley_cylinder's)
    band = slot_width / 2 - diameter / 2
    sc, ans = _tackle(folder, "collar_tackle.json", "collar.stl", q, radius_floor, mu=mu, mass=mass, drop=drop,
                      diameter=diameter, EA=EA, density=density, spacing=spacing, speed=speed, settle=settle,
                      ramp=ramp, run=run, substep=substep, check_coupling=check_coupling,
                      swing=0.0 if lean is None else band + lean, y_wrap=band)
    ans.update({"q": q, "radius_floor": radius_floor, "radius_collar": radius_collar, "slot_width": slot_width,
                "slot_depth": slot_depth, "radius_bore": radius_bore, "tube_length": length,
                "band": band})
    return sc, ans


def mk2_motor():
    """mk2's drive motor and driver, read from its mechanics (derive()):
    the torque-speed line's ends, the current line, the driver's torque
    limit, the rotor's inertia at the drum, the firmware's stall window and
    the stroke's duty ramp.  Read, never typed (CLAUDE.md: derive, never
    transcribe); the module is found beside involve (radiant-strike-mk2/src)
    or at $MK2_SRC."""
    import sys
    src = os.environ.get("MK2_SRC") or os.path.join(
        os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))), "radiant-strike-mk2", "src")
    if src not in sys.path:
        sys.path.insert(0, src)
    import mechanics
    L = mechanics.derive()
    p = L.p
    return {"stall_torque": L.motor_tau_stall, "noload_speed": L.motor_noload_speed,
            "i0": L.motor_i0, "i_stall": L.motor_i_stall, "driver_limit": L.driver_limit,
            "torque_limit": L.motor_torque_limit, "continuous": float(p.driver_continuous_current),
            "inertia": L.motor_inertia, "stall_window": float(p.stall_ms) * 1e-3,
            "accel_time": float(p.accel_time)}


def motor_drum(folder, end="hang", duty=1.0, load_share=0.5, drum_radius=10e-3, drum_sections=1024,
               wrap_deg=180.0, mu_cord=0.1, diameter=0.36e-3, EA=6000.0, density=485.0, load_density=7850.0,
               neck=1e-3, hole_d=1.2, bead_d=2.0, radius_bore=3e-3, load_sections=64, spacing=0.3e-3,
               substep=1e-4, n_tau=8.0, window=0.05, lay_share=0.02, stall_hold=0.15, output_rate=1000.0,
               check_coupling=True):
    """Calibration case for the motor (rung P.5; not a ladder rung): rung
    2.6's plain drum on a `hinge`, turned by a `motor` drive with mk2's
    figures (mk2_motor: stall torque, no-load speed, current line, the
    DRV8874's limit as a torque limit, the rotor's inertia at the drum,
    the firmware's stall window, the stroke's duty ramp), winding mk2's
    0.36 mm cord (EA 6 kN, rungs 2.2 - 2.6) onto it at radius rho (the
    drum's radius plus the cord's).

    The drum: 2.6's 10 mm cylinder, 1024 facets, axis along world y
    through the origin; its inertia about the axis is the aluminium
    cylinder's plus mk2's reflected rotor inertia (motor_rotor_inertia x
    gear ratio^2, which outweighs it ~200 x).  The cord starts at a PIN on
    the drum (the ladder's one allowed pin, the anchor), lies `wrap_deg`
    over the top of the drum (gravity holds that half of a wrap on it) to
    the drum's -x side, and hangs straight down from that tangent point to
    a knot bead seated in the neck of rung 2.3's steel `bobbin` (the
    emergent attachment rungs 2.3 and 2.6 proved; the bead is the cable's
    last particle).  A positive duty turns the drum about +y, which winds
    the cord in.  The motor works against nothing but the cord: no
    friction in the hinge, no no-back.

    `end`:
    - "hang": the bobbin is a vertical `slide` body of mass m = load_share
      x torque_limit / (rho g) less the bead (its density set so the mesh
      has that mass), so the load the motor lifts, W = (m + bead + the
      hanging cord) g, puts W rho = load_share x torque_limit on the drum
      (under the limit: the line, not the driver, sets the steady speed).
      Laid at W, the cord starts holding it.  The answer: the steady
      speed on the line, omega = omega0 (1 - W rho / tau_s) at duty 1
      (omega0 duty - W rho k at another: k = tau_s / omega0), and the
      current there, i0 + (i_stall - i0) W rho / tau_s.
    - "fixed": the same bobbin as a `fixed` body - the cord's far end held
      by the world through its bead.  Laid at lay_share of the stall
      tension (enough to keep the bead seated; at the load's W the drum,
      undriven at t = 0, would unwind the cord slack before the ramp's
      torque caught up).  The motor winds the cord until its pull balances
      the torque: it stalls at tau = min(tau_s duty, torque_limit), the
      run's tension tau / rho.

    The duty ramps 0 -> `duty` over mk2's accel_time and holds.  At duty 0
    nothing holds the drum (mk2's no-back is not modelled), so in "hang"
    the load at first turns it back and drops ~mm until the ramp's torque
    passes W rho; in "fixed" the ramp winds the cord up quasi-statically
    (the ramp is ~5 torsional periods long), so the drum arrives at its
    stall with little left of the torsional oscillation, which the
    clamped motor - a current regulator: a torque with no speed term -
    does not damp.  The stall's tension is judged as the mean over whole
    torsional periods.

    Duration: "hang", the ramp plus `n_tau` of the drum-and-load's
    mechanical time constant on the line, tau_m = I_total / k (I_total
    the drum's and the load's rho^2 m; the residual e^-n_tau of the
    spin-up), plus `window` for the speed's mean; the cord hangs long
    enough that the bobbin's top stays clear of the drum at the line's
    speed.  "fixed", the ramp plus the stall window plus `stall_hold`.

    Monitors declared: the drive's stall_window (motor_stall), its current
    limit at the carrier's CONTINUOUS rating (motor_current: mk2's driver
    chops at a higher current, so a stall at the chopping limit is over
    the continuous rating, and the clamp itself is never crossed), and an
    `expect` (body_jam's motor branch): the bobbin rises the hanging run's
    clearance with the drum's motor as its drive, judged over the stall
    window with tol 1 mm.

    The coupling guard (rung 2.3): the drum on the run to the bead, a
    rotational measure EA rho^2 / l / I (l the run's rest length, I the
    drum's about its axis), and the bobbin (when it slides) EA / l / m.
    The scene refuses either over the limit."""
    import trimesh
    if end not in ("hang", "fixed"):
        raise ValueError(f"end {end!r}: 'hang' or 'fixed'")
    os.makedirs(folder, exist_ok=True)
    mot = mk2_motor()
    tau_s, w0 = mot["stall_torque"], mot["noload_speed"]
    k_m = tau_s / w0
    lim = mot["torque_limit"]
    d = diameter
    r = d / 2
    rho = drum_radius + r
    lam = density * math.pi * r ** 2
    m_bead = lam * spacing / 2                        # the last particle: half a segment of cord
    R_h = hole_d * d / 2
    R_b = bead_d * d / 2
    if R_b <= R_h:
        raise ValueError("the bead fits the neck: nothing would hold the bobbin")
    if radius_bore < R_b + r:
        raise ValueError("the counterbore must clear the bead")

    # The drum, its inertia about its axis (mesh z) with the rotor's.
    drum = trimesh.creation.cylinder(radius=drum_radius, height=20 * d, sections=drum_sections)
    assert drum.is_watertight and drum.is_volume
    drum.export(os.path.join(folder, "drum.stl"))
    drum.density = 2700.0
    I_drum = np.asarray(drum.moment_inertia, float).copy()
    I_drum[2, 2] += mot["inertia"]
    I_axis = float(I_drum[2, 2])
    q_drum = [math.sin(math.pi / 4), 0.0, 0.0, math.cos(math.pi / 4)]   # mesh z along world y

    # The load: the bobbin, sized from a nominal steel density for the
    # mass the hang needs (height twice its radius), its density then set
    # so the mesh (with its bore) has exactly that mass.
    W_hang = load_share * lim / rho                   # N: what the hanging load puts on the cord at the drum
    m_load = W_hang / G - m_bead                      # the cord's hanging weight (~1e-5 of W) is the answer's, below
    R_o = (m_load / (2 * math.pi * load_density)) ** (1 / 3)
    height = 2 * R_o
    tm = bobbin(R_o, height, R_h, neck, radius_bore, load_sections)
    assert tm.is_watertight and tm.is_volume
    tm.export(os.path.join(folder, "bobbin.stl"))
    dens = m_load / float(tm.volume)
    tm.density = dens
    seat = np.array([0.0, 0.0, -neck - math.sqrt(R_b ** 2 - R_h ** 2)])   # bead centre at rest, bobbin frame

    # The line's speed and time constant (sizing; the test's answer is
    # computed from the same figures).
    I_total = I_axis + (m_load + m_bead) * rho ** 2
    tau_mech = I_total / k_m
    accel = mot["accel_time"]
    hang_time = accel + n_tau * tau_mech + window
    if end == "hang":
        if not W_hang * rho < min(tau_s * duty, lim):
            raise ValueError("the load is over what the motor can lift at this duty")
        duration = hang_time
    else:
        duration = accel + mot["stall_window"] + stall_hold
    # the hanging run: what the bobbin rises at duty 1 on the line, with
    # margin - the same in both ends, so "fixed" is the hang with its
    # bobbin held
    rise = 1.2 * (w0 - W_hang * rho / k_m) * rho * hang_time
    clearance = 5e-3
    # the bobbin's top (the neck's face) is neck + seat depth above the
    # bead; it must stay under the drum's bottom (-drum_radius)
    top_above_bead = -seat[2]
    h0 = round((rise + drum_radius + clearance + top_above_bead) / spacing) * spacing   # tangent point to bead

    # The route: the pin at phi0 = pi - wrap on the circle of radius rho
    # (phi from +x toward +z), over the top to phi = pi (the -x tangent
    # point), then straight down h0 to the bead.  Laid densely (spacing /
    # 30, as 2.6) so every wrap particle starts as a stuck contact.
    th = math.radians(wrap_deg)
    phis = np.linspace(math.pi - th, math.pi, max(2, int(math.ceil(rho * th / (spacing / 30))) + 1))
    wrap = [rho * np.array([math.cos(p), 0.0, math.sin(p)]) for p in phis]
    tangent = wrap[-1]
    bead_w = tangent + np.array([0.0, 0.0, -h0])
    route = np.array(wrap + [bead_w])
    length = float(np.linalg.norm(np.diff(route, axis=0), axis=1).sum())
    position = bead_w - seat                          # the bobbin upright (its axis +z), the bead on its seat

    T_stall = min(tau_s * duty, lim) / rho
    pretension = W_hang if end == "hang" else lay_share * T_stall

    # The coupling guard's measures (rung 2.3), at the start.
    l_rest = h0 / (1 + pretension / EA)
    k_run = EA / l_rest
    wdt_drum = math.sqrt(k_run * rho ** 2 / I_axis) * substep
    wdt_load = math.sqrt(k_run / m_load) * substep if end == "hang" else 0.0
    if check_coupling and max(wdt_drum, wdt_load) >= COUPLING_LIMIT:
        raise ValueError(f"omega dt {max(wdt_drum, wdt_load):.3f} is not under the coupling limit {COUPLING_LIMIT}")
    period_t = 2 * math.pi * math.sqrt(I_axis / (EA * rho ** 2 / l_rest))    # the drum's torsion on the run (fixed)

    sc = Scene()
    sc.scenario.gravity = [0.0, 0.0, -G]
    sc.scenario.duration = duration
    sc.scenario.output_rate = output_rate
    sc.solver.spacing = spacing
    sc.solver.substep = substep
    sc.solver.theta = 1.0                # frictional contact: implicit Euler (known limitations)
    sc.set_friction("cord", "drum", mu_cord)
    sc.set_friction("cord", "steel", mu_cord)
    sc.add_body(name="drum", kind="hinge", mesh="drum.stl", material="drum", axis=[0.0, 1.0, 0.0],
                position=[0.0, 0.0, 0.0], quaternion=q_drum, mass=float(drum.mass), com=[0.0, 0.0, 0.0],
                inertia=I_drum.tolist())
    sc.add_body(name="load", kind="slide" if end == "hang" else "fixed", mesh="bobbin.stl", material="steel",
                density=dens, position=list(position), axis=[0.0, 0.0, 1.0])
    ramp = [[0.0, 0.0], [accel, duty]]
    cur = {"i0": mot["i0"], "i_stall": mot["i_stall"], "limit": mot["continuous"]}
    sc.add_drive(body="drum", type="motor", stall_torque=tau_s, noload_speed=w0, duty=ramp, torque_limit=lim,
                 current=cur, stall_window=mot["stall_window"])
    travel = h0 - drum_radius - clearance - top_above_bead
    sc.scenario.expect = [{"body": "load", "axis": [0.0, 0.0, 1.0], "travel": travel, "tol": 1e-3,
                           "drive": {"body": "drum"}, "window": mot["stall_window"]}]
    hole = {"body": "load", "point": [0.0, 0.0, -neck / 2], "normal": [0.0, 0.0, -1.0]}
    sc.add_cable(name="cable", points=route.tolist(), diameter=d, EA=EA, density=density, material="cord",
                 pretension=pretension,
                 features=[{"type": "pin", "s": 0.0, "body": "drum"},
                           {"type": "knot", "s": length, "diameter": 2 * R_b, "hole": hole}])
    sc.save(os.path.join(folder, f"motor_drum_{end}.json"))
    return sc, {"motor": mot, "tau_s": tau_s, "w0": w0, "k_m": k_m, "torque_limit": lim, "duty": duty,
                "rho": rho, "lam": lam, "m_bead": m_bead, "m_load": m_load, "W_hang": W_hang, "I_axis": I_axis,
                "I_total": I_total, "tau_mech": tau_mech, "accel": accel, "duration": duration, "window": window,
                "h0": h0, "l_rest0": l_rest, "free_run0": h0, "pretension": pretension, "EA": EA,
                "T_stall": T_stall, "tau_stall": min(tau_s * duty, lim), "period_t": period_t,
                "wdt_drum0": wdt_drum, "wdt_load0": wdt_load, "substep": substep, "spacing": spacing,
                "travel": travel, "length": length, "tangent": tangent, "seat": seat, "end": end,
                "stall_window": mot["stall_window"], "current": cur, "output_rate": output_rate}
