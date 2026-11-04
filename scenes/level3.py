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


def ring_revolve(rings):
    """A watertight solid of revolution about z from a closed loop of RINGS,
    each (r, z, sections, phase, on_circle): `sections` vertices at the
    angles (k + phase) 2 pi / sections, on the circle of radius r if
    on_circle, else at r / cos(pi / sections) so the ring's FLATS are at r
    (its apothem, as level2.revolve and tube_mesh's bore).  Consecutive
    rings (the last back to the first) are joined by a strip: quads where
    the two rings have the same vertex angles, else a zip - triangles
    marched round both rings in order of angle, so a 64-gon neck can meet a
    180-column tube in one face (rung 3.4: a knot's seat costs per rim
    feature, rung 2.3, and a sampled outside needs the columns its
    clearance and faceting set, sample_columns).  Returned as a trimesh
    with its winding fixed (the caller checks it is watertight)."""
    import trimesh
    V, start, ang = [], [], []
    for r, z, n, phase, on_circle in rings:
        a = (np.arange(n) + phase) * 2 * math.pi / n
        rv = r if on_circle else r / math.cos(math.pi / n)
        start.append(sum(len(v) for v in V))
        ang.append(a)
        V.append(np.stack([rv * np.cos(a), rv * np.sin(a), np.full(n, z)], axis=1))
    F = []
    m = len(rings)
    for k in range(m):
        k2 = (k + 1) % m
        A, B = ang[k], ang[k2]
        na, nb = len(A), len(B)
        oa, ob = start[k], start[k2]
        if na == nb and np.allclose(A, B):
            for j in range(na):
                j2 = (j + 1) % na
                F += [[oa + j, ob + j, ob + j2], [oa + j, ob + j2, oa + j2]]
            continue
        # The zip: from A's vertex 0 and the last of B's at or before its
        # angle, advance whichever ring's next vertex comes first round the
        # axis, one triangle a step, until both are back where they began.
        j0 = int(np.searchsorted(B, A[0], side="right")) - 1   # -1: B's last, a turn back
        a_un = np.concatenate([A, [A[0] + 2 * math.pi]])
        b_idx = [(j0 + s) % nb for s in range(nb + 1)]
        b_un = np.array([B[j] + 2 * math.pi * ((j0 + s) // nb) for s, j in zip(range(nb + 1), b_idx)])
        i = j = 0
        while i < na or j < nb:
            adv_a = j >= nb or (i < na and a_un[i + 1] <= b_un[j + 1])
            ai, bj = oa + i % na, ob + b_idx[j]
            if adv_a:
                F.append([ai, bj, oa + (i + 1) % na])
                i += 1
            else:
                F.append([ai, bj, ob + b_idx[j + 1]])
                j += 1
    tm = trimesh.Trimesh(vertices=np.concatenate(V), faces=np.array(F), process=True)
    trimesh.repair.fix_normals(tm)
    return tm


def land_tube(r_bore, r_land, r_out, bore_length, land_length, sections):
    """Rung 3.4's parent: a fixed tube about z whose bore (`r_bore`, from
    z = -bore_length up to 0) steps in to the LAND (`r_land`, from 0 up to
    land_length, the mouth): the land's face is the annulus r_land .. r_bore
    at z = 0, facing -z, down the bore - the step a child's collar seats on.
    Its outside is r_out.  Every ring's flats at its radius (apothem),
    centred on the angles 2 pi k / sections as tube_mesh's bore: the bore
    and the land's bore stand where the scene says they are."""
    rings = [(r_bore, -bore_length), (r_out, -bore_length), (r_out, land_length), (r_land, land_length),
             (r_land, 0.0), (r_bore, 0.0)]
    return ring_revolve([(r, z, sections, 0.5, False) for r, z in rings])


def collar_tube(r_in, r_tube, r_collar, collar_length, length, cap, r_neck, sections, neck_sections, row,
                face_row, phase=0.5):
    """Rung 3.4's child: a tube about z from its base (z = 0) to its top (z =
    length), outside radius r_tube, carrying a COLLAR of r_collar from the
    base up to collar_length - the collar's top face (r_tube .. r_collar at
    z = collar_length, facing +z) is what seats on the parent's land.  The
    top is closed by a cap `cap` thick with a NECK of r_neck on the axis: a
    cord led down the neck into the tube's bore (r_in) with a knot bead
    under the cap hangs the tube from the cap's underside (rung 2.3's
    bobbin, the bead above the centre of mass, so the tube hangs from it,
    not balanced on it).

    The outside (tube, collar face, collar) is cut into rings - every `row`
    along the tube and the collar, every `face_row` across the collar's
    face - whose vertices, ON the circle of their radius at (k + phase) 2 pi
    / `sections`, are the body's contact samples (tilt_tube's way: the
    clearance between samples and the parent's flats is the named one).
    The neck is a `neck_sections`-gon with its flats at r_neck (the hole
    size a knot is judged against, rung 1.5), zipped to the cap's top and
    underside (ring_revolve)."""
    def span(a, b, step):
        n = max(1, int(math.ceil(abs(b - a) / step - 1e-9)))
        return list(np.linspace(a, b, n + 1))
    out = [(r_tube, z) for z in span(length, collar_length, row)]
    out += [(r, collar_length) for r in span(r_tube, r_collar, face_row)[1:]]
    out += [(r_collar, z) for z in span(collar_length, 0.0, row)[1:]]
    rings = [(r_neck, length, neck_sections, 0.5, False)]
    rings += [(r, z, sections, phase, True) for r, z in out]
    rings += [(r_in, 0.0, sections, phase, True), (r_in, length - cap, sections, phase, True),
              (r_neck, length - cap, neck_sections, 0.5, False)]
    return ring_revolve(rings)


def collar_seat(folder, clearance=0.05e-3, travel=0.5e-3, pull=8.0, move=0.2, hold=0.05, mu=0.1, mu_cord=0.1,
                r_bore=6.6e-3, outer_wall=0.9e-3, r_tube=6.1e-3, inner_wall=0.7e-3, collar_length=10e-3,
                land_length=10e-3, tube_length=10e-3, bore_length=30e-3, cap=1e-3, hole_d=1.2, bead_d=2.0,
                diameter=0.36e-3, EA=6000.0, cord_density=485.0, run=60e-3, density=2700.0,
                outer_sections=1024, neck_sections=64, row=1e-3, face_row=0.1e-3, spacing=0.3e-3,
                substep=1e-4, iterations=16, penetration_target=1e-6, sample_margin=None, check_coupling=True):
    """Rung 3.4: a collar pulled by a cable until it seats on its parent's
    land - the first scene coupling a cable-driven body to a body-body hard
    stop.

    Geometry (mk2 proportions, module docstring; mechanics.derive()'s
    sections B and C): the PARENT (fixed, land_tube) is B - its relief bore
    r_bore (13.2 mm) in a 0.9 mm wall, stepping in at its mouth to the land
    (land_length, mk2's 10 mm), whose bore is the child's tube plus the
    radial clearance, r_land = r_tube + clearance (mk2's land_id = the
    child's OD + 2 fit).  The CHILD (free, collar_tube) is C - a tube of
    r_tube (12.2 mm OD) in C's 0.7 mm wall, tube_length above a collar of
    collar_length (mk2's 10 mm) whose radius fills B's relief less the
    clearance, r_collar = r_bore - clearance (mk2's collar_od); its top
    capped (`cap`) with a neck of hole_d cord diameters for the cord.  So
    the collar's face (r_tube .. r_collar) meets the land's face (r_land ..
    r_bore) on the annulus r_land .. r_collar.  Aluminium (`density`), the
    mesh's mass properties.  Radial clearance `clearance` at both fits
    (the ladder's 50 um; mk2's resin fits are 0.12 mm).

    The cable: mk2's 0.36 mm Spectra-like cord (EA 6 kN, rungs 2.2 - 2.6),
    0.3 mm spacing, `run` of it from a FIXED particle on the axis above the
    parent's mouth straight down the land's bore, into the child's neck, to
    a knot bead of bead_d diameters under the cap - the last particle, at
    rung 1.5's rest position on the neck's underside rim.  The bead holds
    the tube (no pin: rung 2.6's reasoning), the cord pulls it along the
    axis, through its centre of mass, so it pulls it neither sideways nor
    over.  Laid at the weight it carries (pretension: the tube, the bead's
    particle), so it starts in equilibrium and the bead starts stuck on its
    seat.  Gravity along -z: the pull lifts the child into the land.

    The pull (a prescribed input, the ladder's "fixed-feature motion table
    on the far end", like rung 2.7's): the fixed end rises by D on a
    minimum-jerk profile over `move` seconds, then holds for `hold`.
    D = travel + L0 (pull - pretension) / EA: the collar starts `travel`
    below the land, the end lifts the child that far (the cord's stretch
    unchanged while the cord carries only the weight), and once the collar
    is seated every further metre of the end's rise stretches the free run
    L0 (its rest length) by a metre: the tension climbs at EA / L0 per
    metre, to `pull` when the end stops (8 N, near mk2's lock_hub_tension
    of 8.5 N a drive cord).  Nothing in the scene says where the land is:
    the collar stops because its sampled face meets the parent's mesh.

    Why that profile: the collar meets the land at the speed the profile
    has when the end has risen `travel` (the 'arrival' in the answer, a
    few mm/s at the defaults: the controlled stop the ladder asks for);
    the contact takes that momentum out in one substep (position-level
    contact has no restitution), and the cord, still at the weight, has
    nothing stored to throw the tube back with.

    Samples (Body.sample_margin, default 1.2 x `travel`): kept where the
    child is within the margin of the parent at t = 0 - the collar's face
    (`travel` below the land), the collar's outside (the clearance from
    the bore) and the tube's outside where it stands in the land's bore;
    the scene names none of them.  Columns: sample_columns at the collar's
    radius (the mesh's faceting sets 180 at 50 um); rings every `row`, and
    every `face_row` across the collar's face so the annulus that bears
    carries several rings of samples.

    Sweeps (`iterations`, 16, not rung 3.2's 8): seated, the child is
    predicted pull dt^2 / m (38 um) into the land every substep by the
    cord's explicit pull, and the cold normal sweeps share that over the
    face's 900 touching samples from nothing each substep.  At 8 they stop
    at a tilted fixed point - 2.8e-5 rad, the face's axis 168 nm under the
    land, the cord +0.21 % over the derived pull, the child sliding sideways
    on the land at 73 nm/s; at 16, 5e-7 rad, +3.5e-5, ~10 nm/s (known
    limitations).  Fewer face samples converge worse, not better (two rings
    over the land: 2.4e-4 rad, 2 um deep).

    The coupling guard (rung 2.3, COUPLING_LIMIT): the child's bounce on the
    run, omega dt = sqrt(EA / run / m) x substep, refused over the limit as
    level2.hang does.  And the contact's reach: the explicit coupling puts
    the cord's pull into the child's predicted pose, pull / m x substep^2
    into the land each substep once seated, which the body-body detect must
    find inside the solver's contact_margin; refused if over half of it.

    Answer (from the parameters and the meshes as written): z_land, the
    land face's height (the parent's vertices on the annulus' inner ring);
    face_local, the collar face's height in the child's frame; the bead's
    seat in the child's frame (on the axis, sqrt(R_b^2 - R_h^2) under the
    cap's underside); L0; the motion table; and the derived seated pose -
    the child's origin at z_land - face_local, so the bead seated at
    z_land - face_local + seat_z.  The tension in the free run is then EA
    (l / L0 - 1), l the fixed end's height (table) less the seated bead's,
    once seated."""
    import trimesh  # noqa: F401
    from involve.solver import COUPLING_LIMIT
    os.makedirs(folder, exist_ok=True)
    d = diameter
    R_h, R_b = hole_d * d / 2, bead_d * d / 2
    if R_b <= R_h:
        raise ValueError("the bead fits the neck: nothing would hold the child")
    r_land = r_tube + clearance
    r_collar = r_bore - clearance
    if not r_land < r_collar:
        raise ValueError("the collar does not reach over the land")
    r_in = r_tube - inner_wall
    length = collar_length + tube_length
    cols, n_clear, n_mesh = sample_columns(r_collar, clearance, penetration_target)
    outer = land_tube(r_bore, r_land, r_bore + outer_wall, bore_length, land_length, outer_sections)
    inner = collar_tube(r_in, r_tube, r_collar, collar_length, length, cap, R_h, cols, neck_sections, row,
                        face_row)
    for name, tm in (("parent", outer), ("child", inner)):
        if not (tm.is_watertight and tm.is_volume):
            raise ValueError(f"{name} mesh is not watertight")
    outer.export(os.path.join(folder, "parent.stl"))
    inner.export(os.path.join(folder, "child.stl"))
    inner.density = density
    m = float(inner.mass)
    com = np.asarray(inner.center_mass, float)

    # The answer's geometry, from the meshes as written.
    Vo = np.asarray(outer.vertices, float)
    ro = np.hypot(Vo[:, 0], Vo[:, 1])
    on_land = np.abs(ro - r_land / math.cos(math.pi / outer_sections)) < 1e-9
    z_land = float(Vo[on_land, 2].min())                  # the land's face: its inner ring's lower end
    Vi = np.asarray(inner.vertices, float)
    ri = np.hypot(Vi[:, 0], Vi[:, 1])
    face_local = float(Vi[np.abs(ri - r_collar) < 1e-9, 2].max())   # the collar's top face
    seat = np.array([0.0, 0.0, length - cap - math.sqrt(R_b ** 2 - R_h ** 2)])

    # World: the land's face at z_land (0); the child's origin `travel` below
    # its seated height; the cord from the bead straight up the axis.
    z0 = z_land - face_local - travel
    bead0 = np.array([0.0, 0.0, z0]) + seat
    run = round(run / spacing) * spacing
    top0 = bead0 + np.array([0.0, 0.0, run])
    lam = cord_density * math.pi * (d / 2) ** 2
    m_bead = lam * spacing / 2
    pre = (m + m_bead) * G
    L0 = run / (1.0 + pre / EA)
    D = travel + L0 * (pull - pre) / EA

    omega_dt = math.sqrt(EA / L0 / m) * substep
    if check_coupling and omega_dt >= COUPLING_LIMIT:
        raise ValueError(f"omega dt = {omega_dt:.3f} of the {m * 1e3:.2f} g child on its cord is not under the "
                         f"coupling limit {COUPLING_LIMIT}")
    sc = Scene()
    push = pull / m * substep ** 2
    if push > 0.5 * sc.solver.contact_margin:
        raise ValueError(f"the seated pull moves the child {push * 1e6:.1f} um into the land each substep, over half "
                         f"the contact margin {sc.solver.contact_margin * 1e6:.0f} um")

    # The motion: minimum jerk 0 -> D over `move`, then held.
    s_ = np.linspace(0.0, 1.0, 401)
    table = [[float(move * s), 0.0, 0.0, float(D * (10 * s ** 3 - 15 * s ** 4 + 6 * s ** 5))] for s in s_]
    table.append([move + hold + 1.0, 0.0, 0.0, D])
    # The arrival: the profile's speed where it has risen `travel`.
    sa = float(s_[np.searchsorted(10 * s_ ** 3 - 15 * s_ ** 4 + 6 * s_ ** 5, travel / D)])
    arrival = D / move * 30 * sa ** 2 * (1 - sa) ** 2

    sc.scenario.gravity = [0.0, 0.0, -G]
    sc.scenario.duration = move + hold
    sc.solver.spacing = spacing
    sc.solver.substep = substep
    sc.solver.theta = 1.0                # a cord in a seat: implicit Euler (known limitations)
    sc.solver.iterations = iterations
    sc.solver.penetration_target = penetration_target
    sc.set_friction("bore", "tube", mu)
    sc.set_friction("cord", "tube", mu_cord)
    sc.set_friction("cord", "bore", mu_cord)
    sc.add_body(name="parent", kind="fixed", mesh="parent.stl", material="bore")
    margin = 1.2 * travel if sample_margin is None else sample_margin
    # Proximity cannot see that the child's own wall shields its bore: the
    # bore (r_in) stands inner_wall + clearance from the land's bore through
    # it, and inside the margin it would be sampled (10800 samples at a 1 mm
    # margin, every one a mesh query twice a substep, none able to touch).
    if margin >= r_land - r_in:
        raise ValueError(f"sample margin {margin * 1e3:.3f} mm reaches the child's bore through its wall "
                         f"({(r_land - r_in) * 1e3:.3f} mm)")
    if margin <= travel:
        raise ValueError("the sample margin does not reach the land from the collar's start")
    sc.add_body(name="child", kind="free", mesh="child.stl", material="tube", density=density,
                position=[0.0, 0.0, z0], samples=2 * max(row, 2 * math.pi * r_collar / cols),
                sample_margin=margin)
    hole = {"body": "child", "point": [0.0, 0.0, length - cap / 2], "normal": [0.0, 0.0, -1.0]}
    sc.add_cable(name="cord", points=[top0.tolist(), bead0.tolist()], diameter=d, EA=EA, density=cord_density,
                 material="cord", pretension=pre,
                 features=[{"type": "fixed", "s": 0.0, "motion": table},
                           {"type": "knot", "s": run, "diameter": 2 * R_b, "hole": hole}])
    sc.save(os.path.join(folder, "collar_seat.json"))
    return sc, {"mass": m, "com": com, "z_land": z_land, "face_local": face_local, "seat": seat, "z0": z0,
                "bead0": bead0, "top0": top0, "L0": L0, "EA": EA, "D": D, "pull": pull, "pre": pre,
                "travel": travel, "table": table, "move": move, "hold": hold, "arrival": arrival,
                "omega_dt": omega_dt, "push": push, "spacing": spacing, "lam": lam, "m_bead": m_bead,
                "columns": cols, "r_land": r_land, "r_collar": r_collar, "clearance": clearance,
                "bead_seated_z": z_land - face_local + seat[2]}
