"""Level 3 of the test ladder: rigid bodies in contact (INVOLVE-GOAL.md).

Each function returns (scene, answer): the scene a test runs and the
answer derived from the scene's own parameters and meshes.  Meshes are
written next to the scene JSON by the caller's `folder`.

Proportions are mk2's (radiant-strike-mk2/src/mechanics.py derive()):
section B's relief bore is 13.2 mm (radius 6.6 mm) in a 0.9 mm wall;
section C's wall is 0.7 mm; a collar and a land are 10 mm each and the
overlap 20 mm.  The ladder's clearances (0.05 - 0.1 mm radial) are those
of a resin prototype's sliding fit (mk2's resin_fit_clearance 0.12 mm,
the machined fit_clearance 0.02 mm).
"""

import math
import os

import numpy as np

from involve import Scene

G = 9.81


def tube_mesh(r_in, r_out, length, sections, rows=1, out_on_circle=False, phase=0.0):
    """A plain tube about z, mid-length at z = 0, as a watertight trimesh.

    `sections` columns round the axis; the outside is cut into `rows` rings
    along its length (so its vertices - which are a sampled body's contact
    samples, solver.sample_surface - lie on a grid of sections x (rows + 1),
    and no face is long enough to be sampled inside: n1 < 2).  The bore's
    flats are at r_in (its apothem), centred on the angles 2 pi k /
    sections, as level2.revolve's: the closest wall a point in the bore can
    reach is at r_in, where the scene says the bore is.  The outside is
    either the same (flats at r_out, the default: a fixed outer tube's
    outside touches nothing) or, with out_on_circle, its VERTICES on the
    circle r_out at the angles 2 pi k / sections: a sampled inner tube's
    samples then stand exactly at r_out, so the radial clearance between its
    samples and a bore's flats is r_bore - r_out, the clearance the scene
    names, not that less a facet's sagitta (0.5 um at 256 sections on a
    13 mm tube, 1 % of a 50 um clearance).  `phase` (out_on_circle only)
    turns those vertices by that fraction of a column: at 0.5 a FLAT's
    centre, not a vertex, faces each of +-x and +-y (rung 3.2)."""
    import trimesh
    hl = length / 2
    zs = np.linspace(-hl, hl, rows + 1)
    # The profile, a closed loop: bore bottom -> outside bottom -> up the
    # outside -> bore top.  Each point carries the radius its ring is drawn at.
    flat = 1.0 / math.cos(math.pi / sections)           # circumradius from the apothem
    prof = [(r_in * flat, -hl)] + [(r_out * (1.0 if out_on_circle else flat), z) for z in zs] + [(r_in * flat, hl)]
    if out_on_circle:
        # Vertices at 2 pi k / sections (one angle set per mesh): the
        # sampled outside's points stand on the circle there, one of them
        # at angle pi, where a tilted scene rests it on the bore's flat.
        # The bore's flats are then centred half a column round; its
        # apothem is still r_in, and nothing touches a sampled tube's bore.
        a = (np.arange(sections) + phase) * 2 * math.pi / sections
    else:
        a = (np.arange(sections) + 0.5) * 2 * math.pi / sections
    m = len(prof)
    V = np.concatenate([np.stack([r * np.cos(a), r * np.sin(a), np.full(sections, z)], axis=1) for r, z in prof])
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


def sliding_tube(folder, phi_deg=0.0, mu=0.1, clearance=0.05e-3, r_bore=6.6e-3, outer_wall=0.9e-3,
                 inner_wall=0.7e-3, outer_length=80e-3, inner_length=20e-3, density=2700.0,
                 outer_sections=1024, inner_sections=256, inner_row=1e-3, duration=0.06, substep=1e-4,
                 iterations=8, start_z=20e-3, play_factor=2.0):
    """Rung 3.1: a tube inside a tube at radial clearance `clearance`, the
    inner one on a slide joint along the common axis, the outer fixed.

    Geometry (mk2 proportions, module docstring): the outer tube's bore is
    `r_bore` (B's 13.2 mm relief) in a `outer_wall` wall, `outer_length`
    long so the inner can travel; the inner tube's outside radius is r_bore
    - clearance, its wall C's 0.7 mm, `inner_length` (mk2's 20 mm overlap)
    long, of `density` (aluminium: mk2's machined sections).  Both are
    watertight revolves (tube_mesh); the inner one's outside is SAMPLED
    (Body.samples: its outside's vertices, a grid of inner_sections round
    by inner_length / inner_row along; sample_subset keeps the outside, the
    bore and the end faces' inner rims cannot touch anything).

    The axis is z in both bodies' frames and in the world; the tilt is put
    in gravity, as rung 0.4 tilts its plane: gravity is g at `phi_deg` from
    -z, its across-axis part along -x.  So m g cos(phi) pulls the inner
    tube along the axis and m g sin(phi) presses it across.

    The joint (tier 1, INVOLVE-GOAL.md): a SLIDE along z with lateral play
    (Body.play = play_factor x clearance about the bore's axis): it holds
    the tube's rotation and nothing across the axis while the tube is
    within the play of the bore's axis, so the load across the axis is the
    tube-tube contact's to carry - a rigid slide joint would carry it
    itself, and the contact would never see a normal load (the design
    record, 2026-11-03 rung 3.1).  The play is larger than the clearance,
    so the bore stops the tube before the joint's limit could; the test
    checks the limit never acts.

    Start: tilted, the inner tube starts resting on the bore's low side
    (its com offset by the clearance along -x, the across-axis gravity's
    direction; its sample at angle pi stands on the bore's flat there) at
    rest; on the axis (phi 0), coaxial.  Dropped from coaxial, a tilted
    tube would fall freely along the axis for the few ms it takes to cross
    the clearance and land sliding, which is not the start of the steady
    slide (or the stick) the rung measures.  Where it starts says nothing
    about how it moves: that is gravity, the contact and its friction.

    Answer: a = g cos(phi) - mu g sin(phi) if that is positive (sliding;
    N = m g sin(phi), friction mu N), else 0 (held: friction m g cos(phi) <
    mu N); m is the inner tube's mesh mass at `density` - the same number
    the solver takes."""
    sc = Scene()
    phi = math.radians(phi_deg)
    sc.scenario.gravity = [-G * math.sin(phi), 0.0, -G * math.cos(phi)]
    sc.scenario.duration = duration
    sc.solver.substep = substep
    # Normal Gauss-Seidel sweeps over the samples, as rung 0.4; the patch
    # friction's limit is mu x the sweeps' summed impulse, however they
    # shared it.
    sc.solver.iterations = iterations
    sc.set_friction("bore", "tube", mu)
    r_out = r_bore - clearance
    outer = tube_mesh(r_bore, r_bore + outer_wall, outer_length, outer_sections)
    inner = tube_mesh(r_out - inner_wall, r_out, inner_length, inner_sections,
                      rows=int(round(inner_length / inner_row)), out_on_circle=True)
    for name, tm in (("outer", outer), ("inner", inner)):
        if not tm.is_watertight:
            raise ValueError(f"{name} tube mesh is not watertight")
    os.makedirs(folder, exist_ok=True)
    outer.export(os.path.join(folder, "outer_tube.stl"))
    inner.export(os.path.join(folder, "inner_tube.stl"))
    sc.add_body(name="outer", kind="fixed", mesh="outer_tube.stl", material="bore")
    off = clearance if phi_deg != 0.0 else 0.0
    # Samples: the outside's vertices only (inner_row is coarser than the
    # columns' 2 pi r / inner_sections, and every face of the grid is under
    # two sample spacings, so sample_surface adds nothing inside the faces).
    spacing = 2 * max(inner_row, 2 * math.pi * r_out / inner_sections)
    sc.add_body(name="inner", kind="slide", mesh="inner_tube.stl", material="tube", density=density,
                position=[-off, 0.0, start_z], axis=[0.0, 0.0, 1.0], samples=spacing,
                sample_subset={"radius_min": r_out - 0.25 * inner_wall},
                play=play_factor * clearance, joint_point=[0.0, 0.0, start_z])
    inner.density = density
    m = float(inner.mass)
    across = m * G * math.sin(phi)
    along = m * G * math.cos(phi)
    slides = along > mu * across
    a = G * math.cos(phi) - mu * G * math.sin(phi) if slides else 0.0
    return sc, {"mass": m, "N": across, "friction": mu * across if slides else along, "a": a,
                "slides": slides, "mu": mu, "phi": phi, "clearance": clearance, "play": play_factor * clearance,
                "r_bore": r_bore, "r_out": r_out}


def sample_columns(r, clearance, target):
    """Rung 3.2: how many columns of samples (and of mesh vertices) round a
    tube of outside radius r must carry to rest in a bore at radial
    clearance `clearance` without any contact deeper than `target` (the
    solver's penetration_target) and with its play resolved to 10 %.  The
    larger of two counts, each the least whose error is within bounds:

    - the CLEARANCE's (GOAL, 'Body-body contact': the density is set by the
      clearance to resolve).  Two surfaces of radii r and r + c touching
      along a line are apart by c (1 - cos phi) ~ c phi^2 / 2 at angle phi
      from it, so samples dphi apart that straddle the line let the tube
      sink c (1 - cos(dphi / 2)) ~ c dphi^2 / 8 past the clearance before
      both touch: that much contact between them is unseen, and the play
      reads that much long.  Within the target: dphi <= sqrt(8 target / c);
      within a tenth of the play: dphi <= sqrt(0.8) = 0.89 rad.  The
      smaller the clearance, the more nearly the surfaces conform and the
      fewer samples it needs (16 columns at 50 um, 32 at 0.2 mm, for a
      1 um target);
    - the MESH's: the tube's round outside as flats between vertices on the
      circle, each inside it by its sagitta r (1 - cos(pi / N)).  The mesh
      is the body (contact uses it exactly), but the round tube is what
      the scene stands for, and a flat sitting on the bore puts the true
      circle that far into it: within the target, N >= pi / acos(1 -
      target / r) (180 at r = 6.55 mm, 1 um).

    Rounded up to a multiple of 4, so a vertex (a sample) stands at each
    of +-x and +-y: the tube settling along +-y rests on one.  Returns
    (columns, the clearance's count, the mesh's count)."""
    dphi = min(math.sqrt(8.0 * target / clearance), math.sqrt(0.8))
    n_clear = int(math.ceil(2.0 * math.pi / dphi))
    n_mesh = int(math.ceil(math.pi / math.acos(1.0 - target / r)))
    n = max(n_clear, n_mesh)
    return 4 * int(math.ceil(n / 4)), n_clear, n_mesh


def free_tube(folder, clearance=0.05e-3, side=-1.0, mu=0.1, phase=0.5, r_bore=6.6e-3, outer_wall=0.9e-3,
              inner_wall=0.7e-3, outer_length=80e-3, inner_length=20e-3, density=2700.0,
              outer_sections=1024, inner_row=1e-3, duration=0.25, substep=1e-4, iterations=8,
              penetration_target=1e-6):
    """Rung 3.2 (calibration case 4, play and penetration): rung 3.1's pair
    with the inner tube a FREE body (6 dof, no joint at all) and gravity
    ACROSS the axis, along `side` x y.

    Geometry as sliding_tube (mk2 proportions: B's 13.2 mm relief bore in a
    0.9 mm wall, a C-wall 0.7 mm aluminium tube 20 mm long, radial
    clearance `clearance`).  The inner tube's outside carries
    sample_columns(...) columns of vertices round it, all of them samples
    (rows every `inner_row` along it): the count set by the clearance and
    the penetration target (see there), so the clearance between its
    samples and the bore's flats is the named one.

    Start: coaxial with the bore, at rest, mid-length in it.  Nothing in
    the scene says where it will come to rest: gravity carries it across
    the clearance, the contact stops it.  Answer: it rests with its axis
    the clearance from the bore's, on the side gravity points to - so the
    play (half the travel between the rests along +y and along -y) is c.
    Also "rest" (mesh_rest): where these two meshes, the inner one unturned
    and centred in x, touch - c plus what the faceting adds (11 nm at
    50 um, 37 nm at 0.2 mm: the two vertex rows either side of the low
    point stand ~c (1 - cos(pi / columns)) above it, and they meet the
    bore's flats off their centres) - the sharper answer,
    which the solver's contact depth must meet to its resolution target.

    `phase` 0.5 (default) puts the middle of a flat of the inner tube's
    outside at +-y, so it rests on the two rows of samples either side of
    the low point: a stable rest.  At phase 0 a vertex row is the low
    point and the tube balances on it, an inverted pendulum of r_out on a
    single line of samples, until it has pivoted onto the next row
    (c (2 pi / columns) / (2 r_out) about the axis, 1.3e-4 rad at 50 um),
    and it rocks between the two (measured: KE ~1e-13 - 1e-12 J for 0.2 s;
    the mesh's behaviour, not the round tube's)."""
    sc = Scene()
    sc.scenario.gravity = [0.0, side * G, 0.0]
    sc.scenario.duration = duration
    sc.solver.substep = substep
    sc.solver.iterations = iterations
    sc.solver.penetration_target = penetration_target
    sc.set_friction("bore", "tube", mu)
    r_out = r_bore - clearance
    cols, n_clear, n_mesh = sample_columns(r_out, clearance, penetration_target)
    outer = tube_mesh(r_bore, r_bore + outer_wall, outer_length, outer_sections)
    inner = tube_mesh(r_out - inner_wall, r_out, inner_length, cols,
                      rows=int(round(inner_length / inner_row)), out_on_circle=True, phase=phase)
    for name, tm in (("outer", outer), ("inner", inner)):
        if not tm.is_watertight:
            raise ValueError(f"{name} tube mesh is not watertight")
    os.makedirs(folder, exist_ok=True)
    outer.export(os.path.join(folder, "outer_tube.stl"))
    inner.export(os.path.join(folder, "inner_tube.stl"))
    sc.add_body(name="outer", kind="fixed", mesh="outer_tube.stl", material="bore")
    # The samples: the outside's vertices only (every face is under two
    # sample spacings, so sample_surface adds none inside them).
    spacing = 2 * max(inner_row, 2 * math.pi * r_out / cols)
    sc.add_body(name="inner", kind="free", mesh="inner_tube.stl", material="tube", density=density,
                position=[0.0, 0.0, 0.0], samples=spacing,
                sample_subset={"radius_min": r_out - 0.25 * inner_wall})
    inner.density = density
    rest = mesh_rest(np.asarray(inner.vertices, float), r_out, r_bore, outer_sections, side, clearance)
    return sc, {"rest": rest, "mass": float(inner.mass), "inertia": np.asarray(inner.moment_inertia, float),
                "clearance": clearance, "side": side, "mu": mu, "columns": cols, "n_clear": n_clear,
                "n_mesh": n_mesh, "r_out": r_out, "r_bore": r_bore,
                "n_samples": cols * (int(round(inner_length / inner_row)) + 1)}


def mesh_rest(V, r_out, r_bore, bore_sections, side, clearance):
    """Rung 3.2's mesh-exact answer: the offset d along `side` x y at which
    the inner tube's outside vertices V (its own frame, unturned, centred
    in x) first touch the bore - the polygon of `bore_sections` flats at
    apothem r_bore centred on the angles 2 pi k / bore_sections
    (tube_mesh) - found by bisection on d.  A vertex at (x, y + d) is in
    the bore while, for every flat k, its projection on the flat's normal
    is under r_bore; the flats are long along z, so z plays no part."""
    P = V[np.hypot(V[:, 0], V[:, 1]) > r_out - 1e-9][:, :2]
    a = 2.0 * math.pi * np.arange(bore_sections) / bore_sections
    nrm = np.stack([np.cos(a), np.sin(a)], axis=1)

    def depth(d):
        return ((P + np.array([0.0, side * d])) @ nrm.T).max() - r_bore
    lo, hi = 0.0, 2.0 * clearance
    for _ in range(200):
        mid = 0.5 * (lo + hi)
        if depth(mid) > 0.0:
            hi = mid
        else:
            lo = mid
    return lo


def banded_tube(r_in, r_band, r_relief, span, band, sections, row, phase=0.5):
    """Rung 3.3's inner tube: a tube about z, `span` long (z = -span/2 to
    +span/2, so its com is at the origin), carrying two BEARING BANDS - short
    collars of outside radius r_band, `band` long, one at each end - and
    relieved to r_relief between them, so only the bands can touch a bore
    of radius a little over r_band.  A watertight revolve, built as
    tube_mesh builds its sampled outside: every outside vertex ON the circle
    of its ring's radius (the bands' vertices stand at r_band, the radius
    the clearance is named from), at the angles (k + phase) 2 pi /
    `sections` - phase 0.5 puts a flat's centre at each of +-x and +-y
    (rung 3.2: a vertex row at the low point balances and rocks) - and the
    bands cut into rings at most `row` apart (their vertices are the
    samples).  The bore (r_in, its apothem) touches nothing."""
    import trimesh
    hl = span / 2
    nb = max(1, int(math.ceil(band / row - 1e-9)))
    z_lo = list(np.linspace(-hl, -hl + band, nb + 1))
    z_hi = list(np.linspace(hl - band, hl, nb + 1))
    flat = 1.0 / math.cos(math.pi / sections)
    # The profile, a closed loop: bore bottom -> out along the bottom end ->
    # up the low band -> in to the relief -> up the relief -> out to the
    # high band -> up it -> in along the top end to the bore.
    prof = ([(r_in * flat, -hl)] + [(r_band, z) for z in z_lo] + [(r_relief, -hl + band), (r_relief, hl - band)]
            + [(r_band, z) for z in z_hi] + [(r_in * flat, hl)])
    a = (np.arange(sections) + phase) * 2 * math.pi / sections
    m = len(prof)
    V = np.concatenate([np.stack([r * np.cos(a), r * np.sin(a), np.full(sections, z)], axis=1) for r, z in prof])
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


def mesh_tilt(V, r_bore, bore_sections, iters=200):
    """Rung 3.3's mesh-exact answer: the largest tilt theta about x at which
    the points V (the inner tube's band vertices, its own com frame) still
    fit in the bore - the polygon of `bore_sections` flats at apothem
    r_bore centred on the angles 2 pi k / bore_sections (tube_mesh), long
    along z - for SOME offset y0 across it.  At a given theta each vertex
    and flat bound y0 from one side (n_y y0 <= r_bore - p.n); the tilt fits
    while the bounds leave an interval.  Bisection on theta; the offset at
    the limit is returned too.  (x stays 0: the load and the meshes are
    symmetric about the y-z plane.)"""
    a = 2.0 * math.pi * np.arange(bore_sections) / bore_sections
    nx, ny = np.cos(a), np.sin(a)

    def fit(th):
        c, s = math.cos(th), math.sin(th)
        x = V[:, 0]
        y = V[:, 1] * c - V[:, 2] * s
        room = r_bore - (np.outer(x, nx) + np.outer(y, ny))          # n_y y0 <= room
        up = np.where(ny > 1e-12, room / np.where(ny > 1e-12, ny, 1.0), np.inf).min()
        lo = np.where(ny < -1e-12, room / np.where(ny < -1e-12, ny, -1.0), -np.inf).max()
        ok0 = np.all(room[:, np.abs(ny) <= 1e-12] >= 0.0)
        return up - lo, 0.5 * (up + lo), ok0
    lo, hi = 0.0, 0.1
    for _ in range(iters):
        mid = 0.5 * (lo + hi)
        w, _, ok0 = fit(mid)
        if w >= 0.0 and ok0:
            lo = mid
        else:
            hi = mid
    return lo, fit(lo)[1]


def tilt_tube(folder, span=20e-3, clearance=0.05e-3, band=3e-3, relief=0.5e-3, lever=None, load=0.2,
              ramp=0.1, mu=0.1, r_bore=6.6e-3, outer_wall=0.9e-3, inner_wall=0.7e-3, outer_length=80e-3,
              density=2700.0, outer_sections=1024, inner_row=1e-3, duration=0.7, substep=1e-4, iterations=8,
              penetration_target=1e-6, sample_margin=None):
    """Rung 3.3 (calibration case 5, tilt): rung 3.2's free tube in its
    bore, now guided by TWO bearing bands `span` apart, loaded sideways at
    a lever beyond them.

    Geometry (mk2 proportions, module docstring): the bore is rung 3.2's
    (B's 13.2 mm relief, 0.9 mm wall, 1024 flats, fixed, 80 mm long).  The
    inner tube (banded_tube) is `span` long with a `band` long collar at
    each end, outside radius r_bore - clearance; between them it is
    relieved by mk2's 0.5 mm chamber gap (`relief`), the room mk2's cords
    run in, so only the bands can touch.  Its wall is C's 0.7 mm under the
    relief, aluminium.  Two collars on one tube stand for mk2's joint,
    where the child's base collar and the parent's mouth land are the two
    bearing bands.  Columns of vertices round it as rung 3.2's
    (sample_columns: the mesh's sagitta sets 180 at 50 um).

    Samples: every vertex of the inner tube (and a grid on its long
    faces), kept only where it is within `sample_margin` of the bore at
    t = 0 (Body.sample_margin; default half the relief: the relief stands
    clearance + relief off the bore, the bands only the clearance).  The
    scene does not say which surfaces are the bands; proximity does.

    Load (scenario.loads): `load` newtons along -y at the point (0, 0,
    span / 2 + lever) of the tube's frame - on its axis, `lever` (default
    one span) beyond the +z band, as a blade beyond a joint - raised from
    0 over `ramp` seconds by a minimum-jerk profile and then held.
    Gravity along -y as rung 3.2's.  Start: coaxial, at rest.

    Answer: pushed at the lever, the tube pivots until the band nearer
    the load bears on the -y side of the bore and the far one on +y; it
    then tilts about x by 2 c / L, c the radial clearance at the bands and
    L the spacing of the two edges that bear - the bands' OUTER edges (a
    tilted collar touches with its edge furthest from the other band) - so
    L is the distance between the band vertices furthest apart along z,
    both taken from the inner mesh as written.  Also `exact` (mesh_tilt):
    the largest tilt at which these meshes' vertices fit the bore's flats.
    The far band must lift off: the load's moment about the near band's
    edge must beat the weight's, load x lever > m g span / 2 (checked)."""
    lever = span if lever is None else lever
    sample_margin = 0.5 * relief if sample_margin is None else sample_margin
    sc = Scene()
    sc.scenario.gravity = [0.0, -G, 0.0]
    sc.scenario.duration = duration
    sc.solver.substep = substep
    sc.solver.iterations = iterations
    sc.solver.penetration_target = penetration_target
    sc.set_friction("bore", "tube", mu)
    r_band = r_bore - clearance
    r_relief = r_band - relief
    cols, n_clear, n_mesh = sample_columns(r_band, clearance, penetration_target)
    outer = tube_mesh(r_bore, r_bore + outer_wall, outer_length, outer_sections)
    inner = banded_tube(r_relief - inner_wall, r_band, r_relief, span, band, cols, inner_row)
    for name, tm in (("outer", outer), ("inner", inner)):
        if not tm.is_watertight:
            raise ValueError(f"{name} tube mesh is not watertight")
    os.makedirs(folder, exist_ok=True)
    outer.export(os.path.join(folder, "outer_tube.stl"))
    inner.export(os.path.join(folder, "inner_tube.stl"))
    sc.add_body(name="outer", kind="fixed", mesh="outer_tube.stl", material="bore")
    spacing = 2 * max(inner_row, 2 * math.pi * r_band / cols)
    sc.add_body(name="inner", kind="free", mesh="inner_tube.stl", material="tube", density=density,
                position=[0.0, 0.0, 0.0], samples=spacing, sample_margin=sample_margin)
    # Minimum-jerk rise 0 -> load over `ramp`, sampled finely (the table is
    # piecewise linear), then held.
    ts = np.linspace(0.0, ramp, 101)
    u = ts / ramp
    f = load * (10 * u ** 3 - 15 * u ** 4 + 6 * u ** 5)
    table = [[float(t), 0.0, -float(v), 0.0] for t, v in zip(ts, f)] + [[duration, 0.0, -load, 0.0]]
    point = [0.0, 0.0, span / 2 + lever]
    sc.scenario.loads = [{"body": "inner", "point": point, "force": table}]
    inner.density = density
    m = float(inner.mass)
    if not load * lever > m * G * span / 2:
        raise ValueError("the load's moment does not lift the far band")
    # The answer, from the inner mesh as written: its band vertices (those
    # at the band radius), their radial clearance to the bore's apothem,
    # and the spacing of the furthest apart along z.
    V = np.asarray(inner.vertices, float)
    rv = np.hypot(V[:, 0], V[:, 1])
    Vb = V[rv > r_band - 1e-9]
    c_mesh = r_bore - float(rv.max())
    L = float(Vb[:, 2].max() - Vb[:, 2].min())
    exact, y0 = mesh_tilt(Vb, r_bore, outer_sections)
    return sc, {"tilt": 2.0 * c_mesh / L, "exact": exact, "y0": y0, "c": c_mesh, "L": L, "mass": m,
                "inertia": np.asarray(inner.moment_inertia, float), "span": span, "band": band,
                "lever": lever, "load": load, "ramp": ramp, "point": point, "columns": cols,
                "r_band": r_band, "r_bore": r_bore, "bore_sections": outer_sections, "mu": mu,
                "n_band_vertices": len(Vb)}
